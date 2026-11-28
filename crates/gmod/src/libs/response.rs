use crate::ctx;
use mlua::{Function, Lua, Table, Value};
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};

const RG_DELAYAFTERSPEAK: u32 = 1 << 0;
const RG_SPEAKONCE: u32 = 1 << 1;
const RG_ODDS: u32 = 1 << 2;
const RG_RESPEAKDELAY: u32 = 1 << 3;
const RG_SOUNDLEVEL: u32 = 1 << 4;
const RG_DONT_USE_SCENE: u32 = 1 << 5;
const RG_STOP_ON_NONIDLE: u32 = 1 << 6;
const RG_WEAPONDELAY: u32 = 1 << 7;
const RG_DELAYBEFORESPEAK: u32 = 1 << 8;
const AIS_DEF_MIN_DELAY: f32 = 2.8;
const AIS_DEF_MAX_DELAY: f32 = 3.2;

fn atof(s: &str) -> f32 {
    scene::text_atof(s)
}

fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let b = t.as_bytes();
    let mut e = 0;
    while e < b.len() && (b[e].is_ascii_digit() || (e == 0 && (b[e] == b'-' || b[e] == b'+'))) {
        e += 1;
    }
    t[..e].parse().unwrap_or(0)
}

fn f16(v: f32) -> f32 {
    let bits = v.to_bits();
    let exp = ((bits >> 23) & 0xff) as i32 - 127;
    if v == 0.0 || exp < -14 {
        return 0.0;
    }
    if exp > 15 {
        return if v < 0.0 { -65504.0 } else { 65504.0 };
    }
    f32::from_bits(bits & 0xffff_e000)
}

#[derive(Clone, Copy, Default)]
struct Interval {
    start: f32,
    range: f32,
}

fn read_interval(s: &str) -> Interval {
    match s.split_once(',') {
        Some((a, b)) => {
            let a = atof(a);
            let b = atof(b);
            Interval { start: a, range: b - a }
        }
        None => Interval { start: atof(s), range: 0.0 },
    }
}

#[derive(Clone, Default)]
struct Matcher {
    valid: bool,
    isnumeric: bool,
    notequal: bool,
    usemin: bool,
    minequals: bool,
    usemax: bool,
    maxequals: bool,
    minval: f32,
    maxval: f32,
    token: String,
}

#[derive(Clone)]
struct Criteria {
    name: Option<String>,
    value: Option<String>,
    weight: f32,
    required: bool,
    sub: Vec<usize>,
    matcher: Matcher,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RType {
    None,
    Speak,
    Sentence,
    Scene,
    Response,
    Print,
}

fn rtype(s: &str) -> RType {
    match s.to_ascii_lowercase().as_str() {
        "scene" => RType::Scene,
        "sentence" => RType::Sentence,
        "speak" => RType::Speak,
        "response" => RType::Response,
        "print" => RType::Print,
        _ => RType::None,
    }
}

fn rtype_name(t: RType) -> &'static str {
    match t {
        RType::Speak => "speak",
        RType::Sentence => "sentence",
        RType::Scene => "scene",
        RType::Response => "response",
        RType::Print => "print",
        RType::None => "none",
    }
}

#[derive(Clone)]
struct Response {
    value: String,
    weight: f32,
    depletion: u8,
    kind: RType,
    first: bool,
    last: bool,
}

#[derive(Clone, Default)]
struct Params {
    flags: u32,
    odds: i32,
    delay: Interval,
    predelay: Interval,
    respeakdelay: Interval,
    weapondelay: Interval,
    soundlevel: i32,
}

#[derive(Clone)]
struct Group {
    group: Vec<Response>,
    rp: Params,
    enabled: bool,
    current: u8,
    depletion: u8,
    deplete_before_repeat: bool,
    sequential: bool,
    norepeat: bool,
}

impl Group {
    fn new() -> Group {
        Group { group: Vec::new(), rp: Params { odds: 100, ..Default::default() }, enabled: true, current: 0, depletion: 1, deplete_before_repeat: true, sequential: false, norepeat: false }
    }
    fn has_undepleted(&self) -> bool {
        if !self.deplete_before_repeat {
            return true;
        }
        self.group.iter().any(|r| r.depletion != self.depletion)
    }
    fn mark_used(&mut self, i: usize) {
        if !self.deplete_before_repeat {
            return;
        }
        if let Some(r) = self.group.get_mut(i) {
            r.depletion = self.depletion;
        }
    }
    fn reset_depletion(&mut self) {
        if !self.deplete_before_repeat {
            return;
        }
        self.depletion = self.depletion.wrapping_add(1);
    }
    fn undepleted_first(&self) -> Option<usize> {
        if !self.deplete_before_repeat {
            return None;
        }
        self.group.iter().position(|r| r.depletion != self.depletion && r.first)
    }
    fn undepleted_last(&self) -> Option<usize> {
        if !self.deplete_before_repeat {
            return None;
        }
        self.group.iter().position(|r| r.depletion != self.depletion && r.last)
    }
}

#[derive(Clone)]
struct Rule {
    name: String,
    criteria: Vec<usize>,
    responses: Vec<usize>,
    enabled: bool,
    matchonce: bool,
    context: Option<String>,
    ctx_world: bool,
}

#[derive(Default)]
pub struct System {
    criteria: Vec<Criteria>,
    criteria_names: HashMap<String, usize>,
    groups: Vec<Group>,
    group_names: HashMap<String, usize>,
    rules: Vec<Rule>,
    enums: HashMap<String, f32>,
    instanced: u32,
}

struct Tok<'a> {
    s: &'a [u8],
    p: usize,
    token: String,
    unget: bool,
}

impl<'a> Tok<'a> {
    fn parse(&mut self) -> bool {
        if self.unget {
            self.unget = false;
            return true;
        }
        self.token.clear();
        loop {
            while self.p < self.s.len() && self.s[self.p] <= 32 {
                self.p += 1;
            }
            if self.p + 1 < self.s.len() && self.s[self.p] == b'/' && self.s[self.p + 1] == b'/' {
                while self.p < self.s.len() && self.s[self.p] != b'\n' {
                    self.p += 1;
                }
                continue;
            }
            break;
        }
        if self.p >= self.s.len() {
            return false;
        }
        let c = self.s[self.p];
        if c == b'"' {
            self.p += 1;
            let st = self.p;
            while self.p < self.s.len() && self.s[self.p] != b'"' {
                self.p += 1;
            }
            self.token = String::from_utf8_lossy(&self.s[st..self.p]).into_owned();
            if self.p < self.s.len() {
                self.p += 1;
            }
            return true;
        }
        if matches!(c, b'{' | b'}' | b'(' | b')' | b'\'' | b':') {
            self.p += 1;
            self.token.push(c as char);
            return true;
        }
        let st = self.p;
        while self.p < self.s.len() && self.s[self.p] > 32 && !matches!(self.s[self.p], b'{' | b'}' | b'(' | b')' | b'\'' | b':') {
            self.p += 1;
        }
        self.token = String::from_utf8_lossy(&self.s[st..self.p]).into_owned();
        true
    }

    fn waiting(&self) -> bool {
        let mut p = self.p;
        while p < self.s.len() && self.s[p] != b'\n' {
            if self.s[p] == b'/' && self.s.get(p + 1) == Some(&b'/') {
                return false;
            }
            let c = self.s[p];
            if !(c as char).is_ascii_whitespace() || (c as char).is_ascii_alphanumeric() {
                return true;
            }
            p += 1;
        }
        false
    }

    fn is(&self, s: &str) -> bool {
        self.token.eq_ignore_ascii_case(s)
    }

    fn is_root(&self) -> bool {
        ["#include", "response", "enumeration", "criteria", "criterion", "rule"].iter().any(|r| self.is(r))
    }
}

fn appears_number(t: &str) -> bool {
    if atof(t) != 0.0 {
        return true;
    }
    t.chars().all(|c| c == '0')
}

fn sound_level(t: &str) -> i32 {
    let u = t.trim().to_ascii_uppercase();
    if let Some(r) = u.strip_prefix("SNDLVL_") {
        return match r {
            "NONE" => 0,
            "IDLE" => 60,
            "STATIC" => 66,
            "NORM" => 75,
            "TALKING" => 80,
            "GUNFIRE" => 140,
            x => x.strip_suffix("DB").and_then(|v| v.parse().ok()).unwrap_or(75),
        };
    }
    if let Some(r) = u.strip_prefix("ATTN_") {
        let a: f32 = match r {
            "NONE" => 0.0,
            "NORM" => 0.8,
            "IDLE" => 2.0,
            "STATIC" => 1.25,
            "RICOCHET" => 1.5,
            "GUNFIRE" => 0.27,
            _ => 0.8,
        };
        return if a > 0.0 { (50.0 + 20.0 / a) as i32 } else { 0 };
    }
    atoi(t)
}

impl System {
    fn resolve_token(&self, raw: &str) -> String {
        if !raw.starts_with('[') {
            return raw.to_string();
        }
        match self.enums.get(&raw.to_ascii_lowercase()) {
            Some(v) => format!("{v:.6}"),
            None => raw.to_string(),
        }
    }

    fn compute_matcher(&self, value: &str) -> Matcher {
        let mut m = Matcher::default();
        let b = value.as_bytes();
        let mut raw = String::new();
        let mut token: String;
        let (mut gt, mut lt, mut eq, mut nt) = (false, false, false, false);
        let mut i = 0usize;
        loop {
            let c = if i < b.len() { b[i] } else { 0 };
            match c {
                b'>' => gt = true,
                b'<' => lt = true,
                b'=' => eq = true,
                b'!' => nt = true,
                b',' | 0 => {
                    token = self.resolve_token(&raw);
                    if gt {
                        m.usemin = true;
                        m.minequals = eq;
                        m.minval = atof(&token);
                        m.isnumeric = true;
                    } else if lt {
                        m.usemax = true;
                        m.maxequals = eq;
                        m.maxval = atof(&token);
                        m.isnumeric = true;
                    } else {
                        m.notequal = nt;
                        m.isnumeric = appears_number(&token);
                    }
                    gt = false;
                    lt = false;
                    eq = false;
                    nt = false;
                    if c == 0 {
                        break;
                    }
                    raw.clear();
                }
                _ => raw.push(c as char),
            }
            i += 1;
        }
        m.token = token;
        m.valid = true;
        m
    }

    fn lookup_enum(&self, s: &str) -> f32 {
        self.enums.get(&s.to_ascii_lowercase()).copied().unwrap_or(0.0)
    }

    fn compare(&self, set_value: &str, m: &Matcher) -> bool {
        if !m.valid {
            return false;
        }
        let mut v = atof(set_value);
        if set_value.starts_with('[') {
            v = self.lookup_enum(set_value);
        }
        let mut mm = 0;
        if m.usemin {
            if m.minequals {
                if v < m.minval {
                    return false;
                }
            } else if v <= m.minval {
                return false;
            }
            mm += 1;
        }
        if m.usemax {
            if m.maxequals {
                if v > m.maxval {
                    return false;
                }
            } else if v >= m.maxval {
                return false;
            }
            mm += 1;
        }
        if mm >= 1 {
            return true;
        }
        if m.notequal {
            if m.isnumeric {
                if v == atof(&m.token) {
                    return false;
                }
            } else if set_value.eq_ignore_ascii_case(&m.token) {
                return false;
            }
            return true;
        }
        if m.isnumeric {
            if set_value.is_empty() {
                return false;
            }
            return v == atof(&m.token);
        }
        set_value.eq_ignore_ascii_case(&m.token)
    }

    fn score_criterion(&self, set: &[(String, String, f32)], ic: usize, exclude: &mut bool) -> f32 {
        let c = &self.criteria[ic];
        if !c.sub.is_empty() {
            let mut score = 0.0;
            for &s in &c.sub {
                let mut ex = false;
                score += self.score_criterion(set, s, &mut ex);
            }
            *exclude = c.required && score == 0.0;
            return score * c.weight;
        }
        *exclude = false;
        let name = c.name.as_deref().unwrap_or("");
        let found = set.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(name));
        let actual = found.map(|(_, v, _)| v.as_str()).unwrap_or("");
        if self.compare(actual, &c.matcher) {
            let w = found.map(|(_, _, w)| *w).unwrap_or(1.0);
            return w * c.weight;
        }
        if c.required {
            *exclude = true;
        }
        0.0
    }

    fn score_rule(&self, set: &[(String, String, f32)], ir: usize) -> f32 {
        let r = &self.rules[ir];
        if !r.enabled {
            return 0.0;
        }
        let mut score = 0.0;
        for &ic in &r.criteria {
            let mut ex = false;
            score += self.score_criterion(set, ic, &mut ex);
            if ex {
                return 0.0;
            }
        }
        score
    }

    fn select_weighted(&mut self, gi: usize, filter: &mut dyn FnMut(RType, &str) -> bool) -> i32 {
        let c = self.groups[gi].group.len();
        if c == 0 {
            return -1;
        }
        let mut faked: Vec<usize> = Vec::new();
        let check = self.groups[gi].deplete_before_repeat;
        if check {
            for i in 0..c {
                let (dep, kind, val) = {
                    let g = &self.groups[gi];
                    (g.group[i].depletion != g.depletion, g.group[i].kind, g.group[i].value.clone())
                };
                if dep && !filter(kind, &val) {
                    faked.push(i);
                    self.groups[gi].mark_used(i);
                }
            }
        }
        if !self.groups[gi].has_undepleted() {
            self.groups[gi].reset_depletion();
            if check {
                faked.clear();
                for i in 0..c {
                    let (kind, val) = (self.groups[gi].group[i].kind, self.groups[gi].group[i].value.clone());
                    if !filter(kind, &val) {
                        faked.push(i);
                        self.groups[gi].mark_used(i);
                    }
                }
            }
            if !self.groups[gi].has_undepleted() {
                return -1;
            }
            if self.groups[gi].norepeat {
                self.groups[gi].enabled = false;
                return -1;
            }
        }
        let g = &self.groups[gi];
        let depletion = g.depletion;
        let mut slot: i32 = -1;
        if check {
            if let Some(f) = g.undepleted_first() {
                slot = f as i32;
            }
            if slot == -1 {
                if let Some(l) = g.undepleted_last() {
                    let mut i = 0;
                    while i < c {
                        let r = &g.group[i];
                        if r.depletion == depletion || r.last {
                            i += 1;
                            continue;
                        }
                        break;
                    }
                    if i >= c {
                        slot = l as i32;
                    }
                }
            }
        }
        if slot == -1 {
            let mut total = 0.0f32;
            for i in 0..c {
                let r = self.groups[gi].group[i].clone();
                if check && r.depletion == depletion {
                    continue;
                }
                if check && r.last {
                    continue;
                }
                let prev = slot;
                if total == 0.0 {
                    slot = i as i32;
                }
                total += r.weight;
                if total == 0.0 || rand::random::<f32>() * total < r.weight {
                    slot = i as i32;
                }
                if !check && slot != prev && !filter(r.kind, &r.value) {
                    slot = prev;
                    total -= r.weight;
                }
            }
        }
        if slot != -1 {
            self.groups[gi].mark_used(slot as usize);
        }
        if check {
            for f in faked {
                self.groups[gi].group[f].depletion = 0;
            }
        }
        slot
    }

    fn pick_in_group(&mut self, gi: usize, filter: &mut dyn FnMut(RType, &str) -> bool) -> Option<usize> {
        let g = &self.groups[gi];
        if !g.enabled || g.group.is_empty() {
            return None;
        }
        let c = g.group.len();
        if g.sequential {
            let initial = self.groups[gi].current;
            loop {
                let mut idx = self.groups[gi].current as usize;
                self.groups[gi].current = (idx + 1) as u8;
                if idx >= c {
                    if self.groups[gi].norepeat {
                        self.groups[gi].enabled = false;
                        return None;
                    }
                    idx = 0;
                    self.groups[gi].current = 0;
                }
                let (k, v) = (self.groups[gi].group[idx].kind, self.groups[gi].group[idx].value.clone());
                if filter(k, &v) {
                    return Some(idx);
                }
                if self.groups[gi].current == initial {
                    return None;
                }
            }
        }
        let s = self.select_weighted(gi, filter);
        if s < 0 {
            None
        } else {
            Some(s as usize)
        }
    }

    fn resolve(&mut self, gi: usize, depth: usize, filter: &mut dyn FnMut(RType, &str) -> bool) -> Option<(usize, usize)> {
        if depth > 16 {
            return None;
        }
        let idx = self.pick_in_group(gi, filter)?;
        let r = self.groups[gi].group[idx].clone();
        if r.kind == RType::Response {
            let sub = *self.group_names.get(&r.value.to_ascii_lowercase())?;
            return self.resolve(sub, depth + 1, filter);
        }
        Some((gi, idx))
    }

    fn find_best(&mut self, set: &[(String, String, f32)], filter: &mut dyn FnMut(RType, &str) -> bool) -> Option<(usize, Option<(usize, usize)>)> {
        let mut best: Vec<usize> = Vec::new();
        let mut bestscore = 0.001f32;
        for i in 0..self.rules.len() {
            let s = self.score_rule(set, i);
            if s >= bestscore {
                if s != bestscore {
                    bestscore = s;
                    best.clear();
                }
                best.push(i);
            }
        }
        if best.is_empty() {
            return None;
        }
        let ri = if best.len() == 1 { best[0] } else { best[rand::random::<usize>() % best.len()] };
        let rule = self.rules[ri].clone();
        let mut result = None;
        if !rule.responses.is_empty() {
            let gi = rule.responses[rand::random::<usize>() % rule.responses.len()];
            result = self.resolve(gi, 0, filter);
        }
        if rule.matchonce {
            self.rules[ri].enabled = false;
        }
        Some((ri, result))
    }

    fn parse_one_response(&mut self, t: &mut Tok, g: &mut Group) {
        let kind = rtype(&t.token);
        if kind == RType::None {
            return;
        }
        t.parse();
        let mut r = Response { value: t.token.clone(), weight: 1.0, depletion: 0, kind, first: false, last: false };
        while t.waiting() {
            t.parse();
            if t.is("weight") {
                t.parse();
                r.weight = f16(atof(&t.token));
            } else if t.is("displayfirst") {
                r.first = true;
            } else if t.is("displaylast") {
                r.last = true;
            } else {
                parse_param(t, &mut g.rp);
            }
        }
        g.group.push(r);
    }

    fn parse_response(&mut self, t: &mut Tok) {
        t.parse();
        let name = t.token.clone();
        let mut g = Group::new();
        loop {
            if !t.parse() {
                break;
            }
            if t.is_root() {
                t.unget = true;
                break;
            }
            if t.is("{") {
                loop {
                    if !t.parse() || t.is("}") {
                        break;
                    }
                    if t.is("permitrepeats") {
                        g.deplete_before_repeat = false;
                    } else if t.is("sequential") {
                        g.sequential = true;
                    } else if t.is("norepeat") {
                        g.norepeat = true;
                    } else {
                        self.parse_one_response(t, &mut g);
                    }
                }
                break;
            }
            if !parse_param(t, &mut g.rp) {
                self.parse_one_response(t, &mut g);
            }
        }
        let gi = self.groups.len();
        self.groups.push(g);
        self.group_names.entry(name.to_ascii_lowercase()).or_insert(gi);
    }

    fn parse_one_criterion(&mut self, t: &mut Tok, cname: &str) -> Option<usize> {
        let mut c = Criteria { name: None, value: None, weight: 1.0, required: false, sub: Vec::new(), matcher: Matcher::default() };
        let mut gotbody = false;
        while t.waiting() || !gotbody {
            if !t.parse() {
                break;
            }
            if t.is_root() {
                t.unget = true;
                break;
            }
            if t.is("{") {
                gotbody = true;
                loop {
                    if !t.parse() || t.is("}") {
                        break;
                    }
                    if let Some(&i) = self.criteria_names.get(&t.token.to_ascii_lowercase()) {
                        c.sub.push(i);
                    }
                }
                continue;
            } else if t.is("required") {
                c.required = true;
            } else if t.is("weight") {
                t.parse();
                c.weight = f16(atof(&t.token));
            } else {
                let key = t.token.clone();
                t.parse();
                c.name = Some(key);
                c.value = Some(t.token.clone());
                gotbody = true;
            }
        }
        if c.sub.is_empty() {
            c.matcher = match &c.value {
                Some(v) => self.compute_matcher(v),
                None => Matcher::default(),
            };
        }
        let key = cname.to_ascii_lowercase();
        if self.criteria_names.contains_key(&key) {
            return None;
        }
        let i = self.criteria.len();
        self.criteria.push(c);
        self.criteria_names.insert(key, i);
        Some(i)
    }

    fn parse_enum(&mut self, t: &mut Tok) {
        t.parse();
        let name = t.token.clone();
        t.parse();
        if !t.is("{") {
            return;
        }
        loop {
            if !t.parse() || t.is("}") || t.token.is_empty() {
                break;
            }
            let key = t.token.clone();
            t.parse();
            let v = atof(&t.token);
            let sz = format!("[{name}::{key}]").to_ascii_lowercase();
            self.enums.entry(sz).or_insert(v);
        }
    }

    fn parse_rule(&mut self, t: &mut Tok) {
        t.parse();
        let name = t.token.clone();
        t.parse();
        if !t.is("{") {
            return;
        }
        let mut rule = Rule { name: name.clone(), criteria: Vec::new(), responses: Vec::new(), enabled: true, matchonce: false, context: None, ctx_world: false };
        let mut valid = true;
        loop {
            if !t.parse() || t.is("}") || t.token.is_empty() {
                break;
            }
            if t.is("matchonce") {
                rule.matchonce = true;
                continue;
            }
            if t.is("applyContextToWorld") {
                rule.ctx_world = true;
                continue;
            }
            if t.is("applyContext") {
                t.parse();
                rule.context = Some(match rule.context.take() {
                    None => t.token.clone(),
                    Some(c) => format!("{c},{}", t.token),
                });
                continue;
            }
            if t.is("response") {
                while t.waiting() {
                    t.parse();
                    match self.group_names.get(&t.token.to_ascii_lowercase()) {
                        Some(&g) => rule.responses.push(g),
                        None => valid = false,
                    }
                }
                continue;
            }
            if t.is("criteria") || t.is("criterion") {
                while t.waiting() {
                    t.parse();
                    match self.criteria_names.get(&t.token.to_ascii_lowercase()) {
                        Some(&c) => rule.criteria.push(c),
                        None => valid = false,
                    }
                }
                continue;
            }
            self.instanced += 1;
            let sz = format!("[{}{:03}]", name, self.instanced);
            t.unget = true;
            if let Some(i) = self.parse_one_criterion(t, &sz) {
                rule.criteria.push(i);
            }
        }
        if valid {
            self.rules.push(rule);
        }
    }

    fn load_buffer(&mut self, read: &dyn Fn(&str) -> Option<Vec<u8>>, name: &str, data: &[u8], included: &mut HashSet<String>) {
        included.insert(name.to_ascii_lowercase());
        let mut t = Tok { s: data, p: 0, token: String::new(), unget: false };
        loop {
            if !t.parse() || t.token.is_empty() {
                break;
            }
            if t.is("#include") {
                t.parse();
                let f = format!("scripts/{}", t.token);
                if included.contains(&f.to_ascii_lowercase()) {
                    continue;
                }
                if let Some(d) = read(&f) {
                    self.load_buffer(read, &f, &d, included);
                }
            } else if t.is("response") {
                self.parse_response(&mut t);
            } else if t.is("criterion") || t.is("criteria") {
                t.parse();
                let n = t.token.clone();
                self.parse_one_criterion(&mut t, &n);
            } else if t.is("rule") {
                self.parse_rule(&mut t);
            } else if t.is("enumeration") {
                self.parse_enum(&mut t);
            } else {
                break;
            }
        }
    }

    pub fn load(read: &dyn Fn(&str) -> Option<Vec<u8>>, base: &str) -> System {
        let mut s = System::default();
        if let Some(d) = read(base) {
            let mut inc = HashSet::new();
            s.load_buffer(read, base, &d, &mut inc);
        }
        s
    }

    fn reset_groups(&mut self) {
        for g in &mut self.groups {
            g.reset_depletion();
            g.enabled = true;
            g.current = 0;
            g.depletion = 1;
            for r in &mut g.group {
                r.depletion = 0;
            }
        }
    }
}

fn parse_param(t: &mut Tok, rp: &mut Params) -> bool {
    if t.is("predelay") {
        t.parse();
        rp.flags |= RG_DELAYBEFORESPEAK;
        rp.predelay = read_interval(&t.token);
    } else if t.is("nodelay") {
        t.parse();
        rp.flags |= RG_DELAYAFTERSPEAK;
        rp.delay = Interval::default();
    } else if t.is("defaultdelay") {
        rp.flags |= RG_DELAYAFTERSPEAK;
        rp.delay = Interval { start: AIS_DEF_MIN_DELAY, range: AIS_DEF_MAX_DELAY - AIS_DEF_MIN_DELAY };
    } else if t.is("delay") {
        t.parse();
        rp.flags |= RG_DELAYAFTERSPEAK;
        rp.delay = read_interval(&t.token);
    } else if t.is("speakonce") {
        rp.flags |= RG_SPEAKONCE;
    } else if t.is("noscene") {
        rp.flags |= RG_DONT_USE_SCENE;
    } else if t.is("stop_on_nonidle") {
        rp.flags |= RG_STOP_ON_NONIDLE;
    } else if t.is("odds") {
        t.parse();
        rp.flags |= RG_ODDS;
        rp.odds = atoi(&t.token).clamp(0, 100);
    } else if t.is("respeakdelay") {
        t.parse();
        rp.flags |= RG_RESPEAKDELAY;
        rp.respeakdelay = read_interval(&t.token);
    } else if t.is("weapondelay") {
        t.parse();
        rp.flags |= RG_WEAPONDELAY;
        rp.weapondelay = read_interval(&t.token);
    } else if t.is("soundlevel") {
        t.parse();
        rp.flags |= RG_SOUNDLEVEL;
        rp.soundlevel = sound_level(&t.token);
    } else {
        return false;
    }
    true
}

fn system(lua: &Lua) -> mlua::AppDataRef<'_, Mutex<Option<System>>> {
    if lua.app_data_ref::<Mutex<Option<System>>>().is_none() {
        lua.set_app_data(Mutex::new(None::<System>));
    }
    lua.app_data_ref::<Mutex<Option<System>>>().unwrap()
}

fn ensure(lua: &Lua) {
    let s = system(lua);
    let mut g = s.lock();
    if g.is_none() {
        let vfs = ctx(lua).shared.lock().vfs.clone();
        let read = |p: &str| vfs.read(p, vfs::PathId::Game);
        let sys = System::load(&read, "scripts/talker/response_rules.txt");
        tracing::info!("response rules: {} rules, {} criteria, {} response groups", sys.rules.len(), sys.criteria.len(), sys.groups.len());
        *g = Some(sys);
    }
}

fn iv(lua: &Lua, i: Interval) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("start", i.start)?;
    t.set("range", i.range)?;
    Ok(t)
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    if lua.app_data_ref::<Mutex<Option<System>>>().is_none() {
        lua.set_app_data(Mutex::new(None::<System>));
    }
    let t = lua.create_table()?;
    t.set(
        "find",
        lua.create_function(|lua, (crit, filter): (Table, Option<Function>)| {
            ensure(lua);
            let mut set: Vec<(String, String, f32)> = Vec::new();
            for pair in crit.sequence_values::<Table>() {
                let p = pair?;
                let n: String = p.raw_get(1)?;
                let v: Value = p.raw_get(2)?;
                let vs = match v {
                    Value::String(s) => s.to_string_lossy().to_string(),
                    Value::Integer(i) => i.to_string(),
                    Value::Number(f) => format!("{f}"),
                    Value::Boolean(b) => if b { "1".into() } else { "0".into() },
                    _ => String::new(),
                };
                let w: Option<f32> = p.raw_get(3)?;
                if let Some(e) = set.iter_mut().find(|(k, _, _)| k.eq_ignore_ascii_case(&n)) {
                    e.1 = vs;
                    e.2 = w.unwrap_or(1.0);
                } else {
                    set.push((n, vs, w.unwrap_or(1.0)));
                }
            }
            let mut f = |k: RType, v: &str| -> bool {
                match &filter {
                    Some(func) => func.call::<bool>((rtype_name(k), v.to_string())).unwrap_or(true),
                    None => true,
                }
            };
            let s = system(lua);
            let mut g = s.lock();
            let Some(sys) = g.as_mut() else { return Ok(Value::Nil) };
            let Some((ri, res)) = sys.find_best(&set, &mut f) else { return Ok(Value::Nil) };
            let out = lua.create_table()?;
            let rule = &sys.rules[ri];
            out.set("rule", rule.name.as_str())?;
            if let Some(c) = &rule.context {
                out.set("context", c.as_str())?;
            }
            out.set("contexttoworld", rule.ctx_world)?;
            match res {
                Some((gi, ri2)) => {
                    let grp = &sys.groups[gi];
                    let r = &grp.group[ri2];
                    out.set("type", rtype_name(r.kind))?;
                    out.set("response", r.value.as_str())?;
                    let rp = &grp.rp;
                    out.set("flags", rp.flags)?;
                    out.set("odds", if rp.flags & RG_ODDS != 0 { rp.odds } else { 100 })?;
                    out.set("delay", iv(lua, rp.delay)?)?;
                    out.set("predelay", iv(lua, rp.predelay)?)?;
                    out.set("respeakdelay", iv(lua, rp.respeakdelay)?)?;
                    out.set("weapondelay", iv(lua, rp.weapondelay)?)?;
                    out.set("soundlevel", if rp.flags & RG_SOUNDLEVEL != 0 { rp.soundlevel } else { 80 })?;
                    out.set("speakonce", rp.flags & RG_SPEAKONCE != 0)?;
                    out.set("noscene", rp.flags & RG_DONT_USE_SCENE != 0)?;
                    out.set("stoponnonidle", rp.flags & RG_STOP_ON_NONIDLE != 0)?;
                    out.set("hasdelay", rp.flags & RG_DELAYAFTERSPEAK != 0)?;
                    out.set("haspredelay", rp.flags & RG_DELAYBEFORESPEAK != 0)?;
                }
                None => {
                    out.set("type", "none")?;
                    out.set("response", "")?;
                }
            }
            Ok(Value::Table(out))
        })?,
    )?;
    t.set(
        "reset",
        lua.create_function(|lua, ()| {
            ensure(lua);
            if let Some(s) = system(lua).lock().as_mut() {
                s.reset_groups();
                for r in &mut s.rules {
                    r.enabled = true;
                }
            }
            Ok(())
        })?,
    )?;
    t.set(
        "stats",
        lua.create_function(|lua, ()| {
            ensure(lua);
            let s = system(lua);
            let g = s.lock();
            let (a, b, c) = g.as_ref().map(|s| (s.rules.len(), s.criteria.len(), s.groups.len())).unwrap_or((0, 0, 0));
            Ok((a, b, c))
        })?,
    )?;
    crate::ienv(&lua).set("__lemni_rr", t)?;
    Ok(())
}
