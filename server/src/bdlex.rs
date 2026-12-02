use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum K {
    Name,
    Str,
    Num,
    Op,
}

pub struct Tok {
    pub k: K,
    pub a: usize,
    pub b: usize,
    pub v: Vec<u8>,
    pub esc: u32,
}

pub struct Lexed {
    pub toks: Vec<Tok>,
    pub comments: Vec<(usize, usize)>,
}

impl Lexed {
    pub fn in_comment(&self, at: usize) -> bool {
        let i = self.comments.partition_point(|&(a, _)| a <= at);
        i > 0 && at < self.comments[i - 1].1
    }
}

fn long_open(d: &[u8], i: usize) -> Option<(usize, usize)> {
    let mut j = i + 1;
    let mut lv = 0;
    while j < d.len() && d[j] == b'=' {
        lv += 1;
        j += 1;
    }
    if j < d.len() && d[j] == b'[' {
        Some((lv, j + 1))
    } else {
        None
    }
}

fn long_close(d: &[u8], from: usize, lv: usize) -> (usize, usize) {
    let mut j = from;
    while j < d.len() {
        let Some(o) = memchr::memchr(b']', &d[j..]) else { break };
        let p = j + o;
        let mut k = p + 1;
        let mut n = 0;
        while k < d.len() && d[k] == b'=' {
            n += 1;
            k += 1;
        }
        if n == lv && k < d.len() && d[k] == b']' {
            return (p, k + 1);
        }
        j = p + 1;
    }
    (d.len(), d.len())
}

fn push_utf8(v: &mut Vec<u8>, c: u32) {
    if let Some(ch) = char::from_u32(c) {
        let mut b = [0u8; 4];
        v.extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
    }
}

fn read_str(d: &[u8], st: usize) -> (Vec<u8>, u32, usize) {
    let q = d[st];
    let n = d.len();
    let mut i = st + 1;
    let mut v = Vec::new();
    let mut esc = 0u32;
    while i < n {
        let c = d[i];
        if c == q {
            return (v, esc, i + 1);
        }
        if c == b'\n' {
            return (v, esc, i);
        }
        if c == b'\\' && i + 1 < n {
            let e = d[i + 1];
            i += 2;
            match e {
                b'n' => v.push(b'\n'),
                b't' => v.push(b'\t'),
                b'r' => v.push(b'\r'),
                b'a' => v.push(7),
                b'b' => v.push(8),
                b'f' => v.push(12),
                b'v' => v.push(11),
                b'\n' => v.push(b'\n'),
                b'\r' => {
                    v.push(b'\n');
                    if i < n && d[i] == b'\n' {
                        i += 1;
                    }
                }
                b'x' => {
                    if i + 1 < n && d[i].is_ascii_hexdigit() && d[i + 1].is_ascii_hexdigit() {
                        let h = (hexv(d[i]) << 4) | hexv(d[i + 1]);
                        if h.is_ascii_alphanumeric() || h == b'_' || h == b'.' {
                            esc += 1;
                        }
                        v.push(h);
                        i += 2;
                    }
                }
                b'z' => {
                    while i < n && d[i].is_ascii_whitespace() {
                        i += 1;
                    }
                }
                b'u' => {
                    if i < n && d[i] == b'{' {
                        let mut j = i + 1;
                        let mut c = 0u32;
                        while j < n && d[j].is_ascii_hexdigit() && j < i + 9 {
                            c = (c << 4) | hexv(d[j]) as u32;
                            j += 1;
                        }
                        if j < n && d[j] == b'}' {
                            push_utf8(&mut v, c);
                            i = j + 1;
                        }
                    }
                }
                b'0'..=b'9' => {
                    let mut j = i - 1;
                    let mut c = 0u32;
                    while j < n && j < i + 2 && d[j].is_ascii_digit() {
                        c = c * 10 + (d[j] - b'0') as u32;
                        j += 1;
                    }
                    let h = (c & 0xff) as u8;
                    if h.is_ascii_alphanumeric() || h == b'_' || h == b'.' {
                        esc += 1;
                    }
                    v.push(h);
                    i = j;
                }
                o => v.push(o),
            }
            continue;
        }
        v.push(c);
        i += 1;
    }
    (v, esc, n)
}

fn hexv(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        _ => c - b'A' + 10,
    }
}

pub fn lex(d: &[u8]) -> Lexed {
    let mut toks = Vec::new();
    let mut comments = Vec::new();
    let n = d.len();
    let mut i = 0;
    while i < n {
        let c = d[i];
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'-' && i + 1 < n && d[i + 1] == b'-' {
            let st = i;
            i += 2;
            if i < n && d[i] == b'[' {
                if let Some((lv, cs)) = long_open(d, i) {
                    let (_, after) = long_close(d, cs, lv);
                    comments.push((st, after));
                    i = after;
                    continue;
                }
            }
            let e = memchr::memchr(b'\n', &d[i..]).map(|o| i + o).unwrap_or(n);
            comments.push((st, e));
            i = e;
            continue;
        }
        if c == b'/' && i + 1 < n && d[i + 1] == b'/' {
            let e = memchr::memchr(b'\n', &d[i..]).map(|o| i + o).unwrap_or(n);
            comments.push((i, e));
            i = e;
            continue;
        }
        if c == b'/' && i + 1 < n && d[i + 1] == b'*' {
            let e = memchr::memmem::find(&d[i + 2..], b"*/").map(|o| i + 2 + o + 2).unwrap_or(n);
            comments.push((i, e));
            i = e;
            continue;
        }
        if c == b'[' {
            if let Some((lv, cs)) = long_open(d, i) {
                let (ce, after) = long_close(d, cs, lv);
                let mut s = cs;
                if s < ce && d[s] == b'\r' {
                    s += 1;
                }
                if s < ce && d[s] == b'\n' {
                    s += 1;
                }
                toks.push(Tok { k: K::Str, a: i, b: after, v: d[s..ce.max(s)].to_vec(), esc: 0 });
                i = after;
                continue;
            }
        }
        if c == b'"' || c == b'\'' {
            let (v, esc, after) = read_str(d, i);
            toks.push(Tok { k: K::Str, a: i, b: after, v, esc });
            i = after;
            continue;
        }
        if c.is_ascii_digit() || (c == b'.' && i + 1 < n && d[i + 1].is_ascii_digit()) {
            let st = i;
            let hex = c == b'0' && i + 1 < n && (d[i + 1] == b'x' || d[i + 1] == b'X');
            i += 1;
            while i < n {
                let x = d[i];
                if x.is_ascii_alphanumeric() || x == b'.' || x == b'_' {
                    i += 1;
                } else if (x == b'+' || x == b'-') && (if hex { matches!(d[i - 1], b'p' | b'P') } else { matches!(d[i - 1], b'e' | b'E') }) {
                    i += 1;
                } else {
                    break;
                }
            }
            toks.push(Tok { k: K::Num, a: st, b: i, v: Vec::new(), esc: 0 });
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' || c >= 0x80 {
            let st = i;
            while i < n && (d[i].is_ascii_alphanumeric() || d[i] == b'_' || d[i] >= 0x80) {
                i += 1;
            }
            toks.push(Tok { k: K::Name, a: st, b: i, v: Vec::new(), esc: 0 });
            continue;
        }
        let len = if d[i..].starts_with(b"...") {
            3
        } else if i + 1 < n && matches!(&d[i..i + 2], b".." | b"==" | b"~=" | b"<=" | b">=" | b"!=" | b"&&" | b"||" | b"::" | b"<<" | b">>") {
            2
        } else {
            1
        };
        toks.push(Tok { k: K::Op, a: i, b: i + len, v: Vec::new(), esc: 0 });
        i += len;
    }
    Lexed { toks, comments }
}

pub struct Hit {
    pub sev: u8,
    pub rule: String,
    pub at: usize,
}

const HIGH: u8 = 0;
const MEDIUM: u8 = 1;

const KW: &[&[u8]] = &[b"and", b"break", b"do", b"else", b"elseif", b"end", b"false", b"for", b"function", b"goto", b"if", b"in", b"local", b"nil", b"not", b"or", b"repeat", b"return", b"then", b"true", b"until", b"while", b"continue"];
const STMT_KW: &[&[u8]] = &[b"local", b"return", b"if", b"end", b"for", b"while", b"do", b"then", b"else", b"elseif", b"until", b"repeat", b"break", b"goto", b"function", b"continue"];

pub const SINKS: &[&str] = &["RunString", "RunStringEx", "CompileString", "loadstring", "load"];
const SENS_GLOBALS: &[&str] = &["RunString", "RunStringEx", "CompileString", "CompileFile", "loadstring", "load", "http", "HTTP", "RunConsoleCommand", "game", "setfenv", "getfenv", "debug", "require", "net", "util", "file", "sql", "concommand", "rawget", "rawset", "include", "jit"];
const BUILT_WORDS: &[&str] = &["RunString", "CompileString", "ConsoleCommand", "getfenv", "setfenv", "SetUserGroup", "superadmin", "rcon_password", "net.Receive", "http.Fetch", "http.Post", "Base64Decode", "sv_allowcslua", "debug.getregistry", "debug.sethook", "Decompress"];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Taint {
    None,
    Decoded,
    File,
    Db,
    Http,
    Net,
}

#[derive(Clone)]
struct CV {
    v: Vec<u8>,
    hard: bool,
    pieces: usize,
    plain: Vec<Vec<u8>>,
}

pub struct Ctx<'a> {
    d: &'a [u8],
    t: &'a [Tok],
    end: Vec<usize>,
    close: Vec<usize>,
    consts: HashMap<Vec<u8>, CV>,
    pub payloads: Vec<(String, Vec<u8>)>,
    pub hits: Vec<Hit>,
    vars: HashMap<Vec<u8>, Vec<(Taint, usize, usize)>>,
    encl: Vec<(usize, usize)>,
    rets: HashMap<Vec<u8>, Taint>,
    sink_alias: HashSet<Vec<u8>>,
    src_alias: HashMap<Vec<u8>, Taint>,
    env_alias: HashSet<Vec<u8>>,
    cb_names: HashSet<Vec<u8>>,
}

fn contains(h: &[u8], n: &[u8]) -> bool {
    !n.is_empty() && memchr::memmem::find(h, n).is_some()
}

pub fn b64(s: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0;
    let mut n = 0;
    for &c in s {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        n += 1;
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    if n < 4 {
        return None;
    }
    Some(out)
}

pub fn printable(v: &[u8]) -> bool {
    if v.len() < 24 {
        return false;
    }
    let p = v.iter().filter(|&&c| (32..127).contains(&c) || c == b'\n' || c == b'\r' || c == b'\t').count();
    p * 100 >= v.len() * 90
}

fn num(d: &[u8], t: &Tok) -> Option<u32> {
    let s = std::str::from_utf8(&d[t.a..t.b]).ok()?;
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u32::from_str_radix(h, 16).ok();
    }
    s.parse::<u32>().ok().or_else(|| s.parse::<f64>().ok().filter(|f| f.fract() == 0.0 && *f >= 0.0 && *f < 4294967296.0).map(|f| f as u32))
}

impl<'a> Ctx<'a> {
    pub fn new(d: &'a [u8], lx: &'a Lexed) -> Self {
        let t = &lx.toks[..];
        let mut end = vec![usize::MAX; t.len()];
        let mut close = vec![usize::MAX; t.len()];
        let mut blk: Vec<usize> = Vec::new();
        let mut par: Vec<usize> = Vec::new();
        for (i, k) in t.iter().enumerate() {
            match k.k {
                K::Name => {
                    let w = &d[k.a..k.b];
                    if w == b"function" || w == b"if" || w == b"do" || w == b"repeat" {
                        blk.push(i);
                    } else if w == b"end" || w == b"until" {
                        if let Some(o) = blk.pop() {
                            end[o] = i;
                        }
                    }
                }
                K::Op => {
                    let w = &d[k.a..k.b];
                    if w == b"(" || w == b"[" || w == b"{" {
                        par.push(i);
                    } else if w == b")" || w == b"]" || w == b"}" {
                        if let Some(o) = par.pop() {
                            close[o] = i;
                        }
                    }
                }
                _ => {}
            }
        }
        let mut encl = vec![(0usize, t.len()); t.len()];
        let mut st: Vec<(usize, usize)> = Vec::new();
        for i in 0..t.len() {
            while st.last().is_some_and(|&(_, hi)| hi < i) {
                st.pop();
            }
            if let Some(&top) = st.last() {
                encl[i] = top;
            }
            if t[i].k == K::Name && &d[t[i].a..t[i].b] == b"function" && end[i] != usize::MAX {
                st.push((i, end[i]));
            }
        }
        Ctx {
            d,
            t,
            encl,
            end,
            close,
            consts: HashMap::new(),
            payloads: Vec::new(),
            hits: Vec::new(),
            vars: HashMap::new(),
            rets: HashMap::new(),
            sink_alias: HashSet::new(),
            src_alias: HashMap::new(),
            env_alias: HashSet::new(),
            cb_names: HashSet::new(),
        }
    }

    fn w(&self, i: usize) -> &'a [u8] {
        let k = &self.t[i];
        &self.d[k.a..k.b]
    }
    fn op(&self, i: usize, s: &str) -> bool {
        i < self.t.len() && self.t[i].k == K::Op && self.w(i) == s.as_bytes()
    }
    fn nm(&self, i: usize, s: &str) -> bool {
        i < self.t.len() && self.t[i].k == K::Name && self.w(i) == s.as_bytes()
    }
    fn is_name(&self, i: usize) -> bool {
        i < self.t.len() && self.t[i].k == K::Name && !KW.contains(&self.w(i))
    }
    fn after_dot(&self, i: usize) -> bool {
        i > 0 && (self.op(i - 1, ".") || self.op(i - 1, ":"))
    }
    fn closing(&self, i: usize) -> usize {
        let c = self.close.get(i).copied().unwrap_or(usize::MAX);
        if c == usize::MAX {
            self.t.len()
        } else {
            c
        }
    }

    fn dotted(&self, i: usize) -> Option<(Vec<u8>, usize)> {
        if !self.is_name(i) {
            return None;
        }
        let mut s = self.w(i).to_vec();
        let mut j = i + 1;
        loop {
            if self.op(j, ".") && self.is_name(j + 1) {
                s.push(b'.');
                s.extend_from_slice(self.w(j + 1));
                j += 2;
            } else if self.op(j, "[") && j + 2 < self.t.len() && self.t[j + 1].k == K::Str && self.op(j + 2, "]") {
                s.push(b'.');
                s.extend_from_slice(&self.t[j + 1].v);
                j += 3;
            } else {
                break;
            }
        }
        Some((s, j))
    }

    fn global_of(&self, s: &[u8]) -> Vec<u8> {
        if let Some(p) = memchr::memchr(b'.', s) {
            let head = &s[..p];
            if head == b"_G" || self.env_alias.contains(head) {
                return s[p + 1..].to_vec();
            }
        }
        s.to_vec()
    }

    fn eval(&mut self, i: usize, depth: u32) -> Option<(CV, usize)> {
        let (mut cv, mut j) = self.prim(i, depth)?;
        while self.op(j, "..") {
            let (c2, j2) = self.prim(j + 1, depth)?;
            cv.v.extend_from_slice(&c2.v);
            cv.hard |= c2.hard;
            cv.pieces += c2.pieces;
            cv.plain.extend(c2.plain);
            j = j2;
            if cv.v.len() > 1 << 22 {
                return None;
            }
        }
        Some((cv, j))
    }

    fn args(&mut self, open: usize, depth: u32) -> Option<(Vec<CV>, usize)> {
        let c = self.closing(open);
        if c >= self.t.len() {
            return None;
        }
        let mut out = Vec::new();
        let mut j = open + 1;
        if j == c {
            return Some((out, c + 1));
        }
        loop {
            let (cv, j2) = self.eval(j, depth + 1)?;
            out.push(cv);
            if j2 == c {
                return Some((out, c + 1));
            }
            if !(self.op(j2, ",") || self.op(j2, ";")) {
                return None;
            }
            j = j2 + 1;
            if j == c {
                return Some((out, c + 1));
            }
        }
    }

    fn prim(&mut self, i: usize, depth: u32) -> Option<(CV, usize)> {
        if depth > 12 || i >= self.t.len() {
            return None;
        }
        let tt = self.t;
        let tk = &tt[i];
        let (mut cv, mut j) = if tk.k == K::Str {
            (CV { v: tk.v.clone(), hard: tk.esc >= 3, pieces: 1, plain: if tk.esc >= 3 { Vec::new() } else { vec![tk.v.clone()] } }, i + 1)
        } else if self.op(i, "(") {
            let (cv, j) = self.eval(i + 1, depth + 1)?;
            if !self.op(j, ")") {
                return None;
            }
            (cv, j + 1)
        } else if self.is_name(i) {
            let (s, j) = self.dotted(i)?;
            if self.op(j, "(") {
                let f = self.global_of(&s);
                match &f[..] {
                    b"string.char" => {
                        let c = self.closing(j);
                        if c >= self.t.len() {
                            return None;
                        }
                        let mut v = Vec::new();
                        let mut k = j + 1;
                        while k < c {
                            if self.t[k].k == K::Num {
                                v.push(num(self.d, &self.t[k])? as u8);
                            } else if !self.op(k, ",") {
                                return None;
                            }
                            k += 1;
                        }
                        (CV { v, hard: true, pieces: 1, plain: Vec::new() }, c + 1)
                    }
                    b"string.reverse" | b"string.upper" | b"string.lower" | b"util.Base64Decode" | b"util.Decompress" => {
                        let (a, j2) = self.args(j, depth)?;
                        let a0 = a.into_iter().next()?;
                        let v = match &f[..] {
                            b"string.reverse" => a0.v.iter().rev().copied().collect(),
                            b"string.upper" => a0.v.to_ascii_uppercase(),
                            b"string.lower" => a0.v.to_ascii_lowercase(),
                            b"util.Base64Decode" => {
                                let v = b64(&a0.v)?;
                                if printable(&v) {
                                    self.payloads.push(("decoded Base64 payload".into(), v.clone()));
                                }
                                v
                            }
                            _ => {
                                let v = gmod::decompress(&a0.v, Some(16 << 20))?;
                                if printable(&v) {
                                    self.payloads.push(("decompressed payload".into(), v.clone()));
                                }
                                v
                            }
                        };
                        (CV { v, hard: true, pieces: 1, plain: Vec::new() }, j2)
                    }
                    b"table.concat" => {
                        if !self.op(j + 1, "{") {
                            return None;
                        }
                        let (items, j2) = self.args(j + 1, depth)?;
                        let mut sep = Vec::new();
                        let mut k = j2;
                        if self.op(k, ",") {
                            let (sv, k2) = self.eval(k + 1, depth + 1)?;
                            sep = sv.v;
                            k = k2;
                        }
                        if !self.op(k, ")") {
                            return None;
                        }
                        let mut cv = CV { v: Vec::new(), hard: false, pieces: 0, plain: Vec::new() };
                        for (n, it) in items.into_iter().enumerate() {
                            if n > 0 {
                                cv.v.extend_from_slice(&sep);
                            }
                            cv.v.extend_from_slice(&it.v);
                            cv.hard |= it.hard;
                            cv.pieces += it.pieces;
                            cv.plain.extend(it.plain);
                        }
                        (cv, k + 1)
                    }
                    b"string.format" => {
                        let (a, j2) = self.args(j, depth)?;
                        let mut it = a.into_iter();
                        let fmt = it.next()?;
                        let mut v = Vec::new();
                        let mut k = 0;
                        let mut pieces = 0;
                        while k < fmt.v.len() {
                            if fmt.v[k] == b'%' && k + 1 < fmt.v.len() {
                                match fmt.v[k + 1] {
                                    b'%' => v.push(b'%'),
                                    b's' => {
                                        let x = it.next()?;
                                        v.extend_from_slice(&x.v);
                                        pieces += 1;
                                    }
                                    _ => return None,
                                }
                                k += 2;
                            } else {
                                v.push(fmt.v[k]);
                                k += 1;
                            }
                        }
                        (CV { v, hard: true, pieces: pieces.max(1), plain: Vec::new() }, j2)
                    }
                    _ => return None,
                }
            } else if !s.contains(&b'.') {
                let c = self.consts.get(&s)?.clone();
                (c, j)
            } else {
                return None;
            }
        } else {
            return None;
        };
        while self.op(j, ":") && self.is_name(j + 1) && self.op(j + 2, "(") && self.op(j + 3, ")") {
            match self.w(j + 1) {
                b"reverse" => cv.v.reverse(),
                b"upper" => cv.v.make_ascii_uppercase(),
                b"lower" => cv.v.make_ascii_lowercase(),
                _ => return None,
            }
            cv.hard = true;
            cv.plain.clear();
            j += 4;
        }
        Some((cv, j))
    }

    fn ends_operand(&self, k: usize) -> bool {
        let t = &self.t[k];
        match t.k {
            K::Str | K::Num => true,
            K::Name => !KW.contains(&self.w(k)) || matches!(self.w(k), b"true" | b"false" | b"nil"),
            K::Op => matches!(self.w(k), b")" | b"]" | b"}" | b"..."),
        }
    }

    fn starts_stmt(&self, k: usize) -> bool {
        let t = &self.t[k];
        match t.k {
            K::Name => {
                let w = self.w(k);
                STMT_KW.contains(&w) || !KW.contains(&w)
            }
            K::Num => true,
            _ => self.op(k, "::"),
        }
    }

    fn rhs_end(&self, start: usize) -> usize {
        let mut j = start;
        while j < self.t.len() {
            let w = self.w(j);
            if self.t[j].k == K::Name && STMT_KW.contains(&w) && w != b"function" && j > start {
                break;
            }
            if self.t[j].k == K::Name && w == b"function" {
                if j == start {
                    break;
                }
                let e = self.end[j];
                if e == usize::MAX {
                    return self.t.len();
                }
                j = e + 1;
                continue;
            }
            if self.op(j, ";") {
                break;
            }
            if j > start && self.ends_operand(j - 1) && self.starts_stmt(j) && !(self.op(j - 1, ".") || self.op(j - 1, ":")) {
                break;
            }
            if self.op(j, "(") || self.op(j, "[") || self.op(j, "{") {
                let c = self.closing(j);
                if c >= self.t.len() {
                    return self.t.len();
                }
                j = c + 1;
                continue;
            }
            if self.op(j, ")") || self.op(j, "]") || self.op(j, "}") {
                break;
            }
            j += 1;
        }
        j
    }

    fn src_kind(&self, f: &[u8]) -> Taint {
        match f {
            b"net.ReadString" | b"net.ReadData" | b"net.ReadTable" | b"net.ReadType" => Taint::Net,
            b"sql.Query" | b"sql.QueryValue" | b"sql.QueryRow" | b"sql.QueryTyped" => Taint::Db,
            b"file.Read" => Taint::File,
            b"util.Base64Decode" | b"util.Decompress" => Taint::Decoded,
            _ => Taint::None,
        }
    }

    fn kind(&self, lo: usize, hi: usize) -> Taint {
        let mut best = Taint::None;
        let mut k = lo;
        while k < hi.min(self.t.len()) {
            if self.nm(k, "function") {
                let e = self.end[k];
                if e == usize::MAX {
                    break;
                }
                k = e + 1;
                continue;
            }
            if self.is_name(k) && !self.after_dot(k) {
                if let Some((s, j)) = self.dotted(k) {
                    let g = self.global_of(&s);
                    let call = self.op(j, "(") || (j < self.t.len() && self.t[j].k == K::Str);
                    if call {
                        best = best.max(self.src_kind(&g));
                        if let Some(&x) = self.rets.get(&s) {
                            best = best.max(x);
                        }
                        if let Some(&x) = self.src_alias.get(&s) {
                            best = best.max(x);
                        }
                    }
                    let mut p = s.clone();
                    loop {
                        if let Some(list) = self.vars.get(&p) {
                            for &(x, lo, hi) in list {
                                if lo <= k && k <= hi {
                                    best = best.max(x);
                                }
                            }
                            break;
                        }
                        match memchr::memrchr(b'.', &p) {
                            Some(q) => p.truncate(q),
                            None => break,
                        }
                    }
                    k = j;
                    continue;
                }
            }
            k += 1;
        }
        best
    }

    fn params(&self, fn_tok: usize) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        let mut k = fn_tok + 1;
        while k < self.t.len() && !self.op(k, "(") {
            k += 1;
            if k > fn_tok + 8 {
                return out;
            }
        }
        let c = self.closing(k);
        for j in k + 1..c.min(self.t.len()) {
            if self.is_name(j) {
                out.push(self.w(j).to_vec());
            }
        }
        out
    }

    fn set_var(&mut self, name: Vec<u8>, k: Taint, lo: usize, hi: usize) -> bool {
        if k == Taint::None {
            return false;
        }
        let list = self.vars.entry(name).or_default();
        if let Some(e) = list.iter_mut().find(|e| e.1 == lo && e.2 == hi) {
            if e.0 < k {
                e.0 = k;
                return true;
            }
            return false;
        }
        list.push((k, lo, hi));
        true
    }

    fn fn_range(&self, f: usize) -> (usize, usize) {
        let e = self.end.get(f).copied().unwrap_or(usize::MAX);
        (f, if e == usize::MAX { self.t.len() } else { e })
    }

    fn mark_callback(&mut self, open: usize, from_arg: usize) -> bool {
        let c = self.closing(open);
        let mut changed = false;
        let mut k = open + 1;
        let mut arg = 0;
        while k < c.min(self.t.len()) {
            if self.op(k, ",") {
                arg += 1;
            } else if arg >= from_arg && self.nm(k, "function") {
                let (lo, hi) = self.fn_range(k);
                for p in self.params(k) {
                    changed |= self.set_var(p, Taint::Http, lo, hi);
                }
                let e = self.end[k];
                if e == usize::MAX {
                    break;
                }
                k = e + 1;
                continue;
            } else if arg >= from_arg && self.is_name(k) && (self.op(k + 1, ",") || k + 1 == c) && !self.after_dot(k) {
                changed |= self.cb_names.insert(self.w(k).to_vec());
            } else if self.op(k, "(") || self.op(k, "{") || self.op(k, "[") {
                let cc = self.closing(k);
                k = cc.min(c);
                continue;
            }
            k += 1;
        }
        changed
    }

    fn resolve_index(&mut self, i: usize) -> Option<(Vec<u8>, bool, usize)> {
        let base_env = |s: &Self, k: usize| -> Option<usize> {
            if s.nm(k, "_G") && !s.after_dot(k) {
                return Some(k + 1);
            }
            if s.is_name(k) && !s.after_dot(k) && s.env_alias.contains(s.w(k)) {
                return Some(k + 1);
            }
            if (s.nm(k, "getfenv") || s.nm(k, "debug")) && !s.after_dot(k) {
                let mut j = k + 1;
                if s.nm(k, "debug") {
                    if !(s.op(j, ".") && s.nm(j + 1, "getfenv")) {
                        return None;
                    }
                    j += 2;
                }
                if s.op(j, "(") {
                    let c = s.closing(j);
                    if c < s.t.len() && c <= j + 4 {
                        return Some(c + 1);
                    }
                }
            }
            None
        };
        if let Some(j) = base_env(self, i) {
            if self.op(j, "[") {
                let (cv, j2) = self.eval(j + 1, 0)?;
                if !self.op(j2, "]") {
                    return None;
                }
                return Some((cv.v, cv.hard || cv.pieces > 1, j2 + 1));
            }
            return None;
        }
        if self.nm(i, "rawget") && !self.after_dot(i) && self.op(i + 1, "(") {
            let j = base_env(self, i + 2)?;
            if !self.op(j, ",") {
                return None;
            }
            let (cv, j2) = self.eval(j + 1, 0)?;
            if !self.op(j2, ")") {
                return None;
            }
            return Some((cv.v, cv.hard || cv.pieces > 1, j2 + 1));
        }
        None
    }

    fn assign_at(&self, i: usize) -> Option<(Vec<Vec<u8>>, usize)> {
        if self.nm(i, "local") {
            if self.nm(i + 1, "function") {
                return None;
            }
            let mut names = Vec::new();
            let mut j = i + 1;
            while self.is_name(j) {
                names.push(self.w(j).to_vec());
                j += 1;
                if self.op(j, "<") {
                    while j < self.t.len() && !self.op(j, ">") {
                        j += 1;
                    }
                    j += 1;
                }
                if self.op(j, ",") {
                    j += 1;
                } else {
                    break;
                }
            }
            if !names.is_empty() && self.op(j, "=") {
                return Some((names, j + 1));
            }
            return None;
        }
        if !self.is_name(i) || self.after_dot(i) || (i > 0 && (self.nm(i - 1, "local") || self.nm(i - 1, "function"))) {
            return None;
        }
        if i > 0 && !(self.ends_operand(i - 1) || self.op(i - 1, ";") || (self.t[i - 1].k == K::Name && STMT_KW.contains(&self.w(i - 1)))) {
            return None;
        }
        let mut names = Vec::new();
        let mut j = i;
        loop {
            let (s, j2) = self.dotted(j)?;
            names.push(s);
            j = j2;
            if self.op(j, ",") && self.is_name(j + 1) {
                j += 1;
            } else {
                break;
            }
        }
        if self.op(j, "=") {
            Some((names, j + 1))
        } else {
            None
        }
    }

    fn fn_name_at(&self, i: usize) -> Option<(Vec<u8>, usize)> {
        if !self.nm(i, "function") {
            return None;
        }
        if let Some((s, j)) = self.dotted(i + 1) {
            if self.op(j, "(") {
                return Some((s, i));
            }
            if self.op(j, ":") && self.is_name(j + 1) {
                let mut s2 = s.clone();
                s2.push(b'.');
                s2.extend_from_slice(self.w(j + 1));
                return Some((s2, i));
            }
        }
        if i >= 2 && self.op(i - 1, "=") && self.is_name(i - 2) {
            return Some((self.w(i - 2).to_vec(), i));
        }
        None
    }

    fn prepass(&mut self) {
        for i in 0..self.t.len() {
            let Some((names, rs)) = self.assign_at(i) else { continue };
            if names.len() != 1 {
                continue;
            }
            if let Some((cv, j)) = self.eval(rs, 0) {
                let next_ok = j >= self.t.len() || !(self.op(j, "(") || self.op(j, "[") || self.op(j, ".") || self.op(j, ":") || self.op(j, "+") || self.op(j, "-") || self.op(j, "*") || self.op(j, "/") || self.op(j, "%") || self.op(j, "^") || self.op(j, ","));
                if next_ok {
                    self.consts.insert(names[0].clone(), cv);
                }
            }
        }
    }

    fn flow(&mut self) {
        for _ in 0..4 {
            let mut changed = false;
            for i in 0..self.t.len() {
                if let Some((names, rs)) = self.assign_at(i) {
                    let e = self.rhs_end(rs);
                    let k = self.kind(rs, e);
                    if names.len() == 1 && !self.nm(rs, "function") {
                        let mut alias: Option<Vec<u8>> = None;
                        let mut env = false;
                        if let Some((g, _, j)) = self.resolve_index(rs) {
                            if j == e {
                                alias = Some(g);
                            }
                        } else if let Some((s, j)) = self.dotted(rs) {
                            if j == e {
                                let g = self.global_of(&s);
                                if g == b"_G" || self.env_alias.contains(&g) {
                                    env = true;
                                } else {
                                    alias = Some(g);
                                }
                            } else if (self.nm(rs, "getfenv") && self.op(rs + 1, "(") && self.closing(rs + 1) + 1 == e) || (self.nm(rs, "debug") && self.op(rs + 1, ".") && self.nm(rs + 2, "getfenv")) {
                                env = true;
                            }
                        }
                        let n = names[0].clone();
                        if env {
                            changed |= self.env_alias.insert(n.clone());
                        }
                        if let Some(g) = alias {
                            if SINKS.iter().any(|s| s.as_bytes() == &g[..]) || self.sink_alias.contains(&g) {
                                changed |= self.sink_alias.insert(n.clone());
                            }
                            let sk = self.src_kind(&g).max(self.src_alias.get(&g).copied().unwrap_or(Taint::None));
                            if sk != Taint::None && self.src_alias.get(&n).copied().unwrap_or(Taint::None) < sk {
                                self.src_alias.insert(n.clone(), sk);
                                changed = true;
                            }
                        }
                    }
                    let (lo, hi) = if self.nm(i, "local") { self.encl[i] } else { (0, self.t.len()) };
                    for n in names {
                        changed |= self.set_var(n, k, lo, hi);
                    }
                }
                if self.is_name(i) && !self.after_dot(i) {
                    if let Some((s, j)) = self.dotted(i) {
                        let g = self.global_of(&s);
                        if self.op(j, "(") {
                            match &g[..] {
                                b"http.Fetch" => changed |= self.mark_callback(j, 1),
                                b"http.Post" => changed |= self.mark_callback(j, 2),
                                b"HTTP" => {
                                    if self.op(j + 1, "{") {
                                        let c = self.closing(j + 1);
                                        let mut k = j + 2;
                                        while k + 2 < c.min(self.t.len()) {
                                            if self.nm(k, "success") && self.op(k + 1, "=") {
                                                if self.nm(k + 2, "function") {
                                                    let (lo, hi) = self.fn_range(k + 2);
                                                    for p in self.params(k + 2) {
                                                        changed |= self.set_var(p, Taint::Http, lo, hi);
                                                    }
                                                } else if self.is_name(k + 2) {
                                                    changed |= self.cb_names.insert(self.w(k + 2).to_vec());
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                if let Some((name, f)) = self.fn_name_at(i) {
                    if self.cb_names.contains(&name) {
                        let (lo, hi) = self.fn_range(f);
                        for p in self.params(f) {
                            changed |= self.set_var(p, Taint::Http, lo, hi);
                        }
                    }
                    let e = self.end[f];
                    if e != usize::MAX {
                        let mut k = f + 1;
                        let mut best = Taint::None;
                        while k < e {
                            if self.nm(k, "function") {
                                let ee = self.end[k];
                                if ee == usize::MAX || ee >= e {
                                    break;
                                }
                                k = ee + 1;
                                continue;
                            }
                            if self.nm(k, "return") {
                                let re = self.rhs_end(k + 1);
                                best = best.max(self.kind(k + 1, re));
                            }
                            k += 1;
                        }
                        if best != Taint::None && self.rets.get(&name).copied().unwrap_or(Taint::None) < best {
                            self.rets.insert(name, best);
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    fn hit(&mut self, sev: u8, rule: String, tok: usize) {
        let at = self.t.get(tok).map(|t| t.a).unwrap_or(0);
        self.hits.push(Hit { sev, rule, at });
    }

    fn exec_hit(&mut self, k: Taint, tok: usize) {
        match k {
            Taint::Net => self.hit(HIGH, "Runs code received from the network (net.Read* + RunString/CompileString)".into(), tok),
            Taint::Http => self.hit(HIGH, "Runs code downloaded from the internet (http + RunString/CompileString)".into(), tok),
            Taint::Db => self.hit(MEDIUM, "Runs code stored in the database (sql.Query + RunString/CompileString)".into(), tok),
            Taint::File => self.hit(MEDIUM, "Runs code read from a file (file.Read + RunString/CompileString)".into(), tok),
            Taint::Decoded => self.hit(MEDIUM, "Runs decoded or decompressed code (Base64Decode/Decompress + RunString/CompileString)".into(), tok),
            Taint::None => {}
        }
    }

    fn first_arg_end(&self, open: usize) -> usize {
        let c = self.closing(open);
        let mut k = open + 1;
        while k < c.min(self.t.len()) {
            if self.op(k, ",") {
                return k;
            }
            if self.op(k, "(") || self.op(k, "{") || self.op(k, "[") {
                k = self.closing(k).min(c);
            }
            if self.nm(k, "function") {
                let e = self.end[k];
                if e == usize::MAX {
                    return c;
                }
                k = e;
            }
            k += 1;
        }
        c
    }

    fn check_built(&mut self, cv: &CV, tok: usize, hidden: &[&str], nets: &[&str], hosts: &[&str], exfil: &[&str]) {
        if !(cv.hard || cv.pieces > 1) || cv.v.len() < 3 {
            return;
        }
        let in_plain = |w: &[u8]| cv.plain.iter().any(|p| contains(p, w));
        for w in BUILT_WORDS.iter().chain(if cv.hard { hidden.iter() } else { [].iter() }) {
            if contains(&cv.v, w.as_bytes()) && !in_plain(w.as_bytes()) {
                self.hit(HIGH, format!("Built string hides \"{w}\""), tok);
                break;
            }
        }
        let low = cv.v.to_ascii_lowercase();
        for h in hosts {
            if contains(&low, h.as_bytes()) && !in_plain(h.as_bytes()) {
                self.hit(HIGH, format!("Known backdoor host \"{h}\""), tok);
            }
        }
        for h in exfil {
            if contains(&low, h.as_bytes()) && !in_plain(h.as_bytes()) {
                self.hit(MEDIUM, format!("Sends or fetches data with {h}"), tok);
            }
        }
        if let Some(n) = nets.iter().find(|n| n.as_bytes().eq_ignore_ascii_case(&cv.v)) {
            self.hit(HIGH, format!("Known backdoor net message \"{n}\""), tok);
        }
    }

    pub fn run(&mut self, hidden: &[&str], nets: &[&str], hosts: &[&str], exfil: &[&str], has_exec: bool) {
        self.prepass();
        self.flow();
        let n = self.t.len();
        let t = self.t;
        for i in 0..n {
            let tk = &t[i];
            if tk.k == K::Str {
                let v = tk.v.clone();
                let esc = tk.esc;
                if let Some(nn) = nets.iter().find(|x| x.as_bytes() == &v[..]) {
                    self.hit(HIGH, format!("Known backdoor net message \"{nn}\""), i);
                }
                if esc >= 3 {
                    if let Some(w) = hidden.iter().chain(BUILT_WORDS.iter()).find(|w| contains(&v, w.as_bytes())) {
                        self.hit(HIGH, format!("Escaped string hides \"{w}\""), i);
                    }
                    let low = v.to_ascii_lowercase();
                    for h in hosts {
                        if contains(&low, h.as_bytes()) {
                            self.hit(HIGH, format!("Known backdoor host \"{h}\""), i);
                        }
                    }
                }
                if v.len() >= 64 && !v.contains(&b' ') {
                    if let Some(dec) = b64(&v) {
                        if printable(&dec) && (contains(&dec, b"function") || contains(&dec, b"RunString") || contains(&dec, b"CompileString") || contains(&dec, b"http") || contains(&dec, b"net.")) {
                            self.payloads.push(("decoded Base64 string".into(), dec));
                        }
                    }
                }
            }
            let starts = (tk.k == K::Str && (self.op(i + 1, "..") || self.op(i + 1, ":")))
                || self.op(i, "(")
                || (self.is_name(i) && !self.after_dot(i) && matches!(self.w(i), b"string" | b"util" | b"table") && self.op(i + 1, "."));
            if starts {
                if let Some((cv, _)) = self.eval(i, 0) {
                    self.check_built(&cv, i, hidden, nets, hosts, exfil);
                }
            }
            if self.op(i, "{") {
                let c = self.closing(i);
                if c < n && c > i + 48 {
                    let mut bytes = Vec::new();
                    let mut ok = true;
                    let mut k = i + 1;
                    while k < c {
                        if self.t[k].k == K::Num {
                            match num(self.d, &self.t[k]) {
                                Some(x) if x < 256 => bytes.push(x as u8),
                                _ => {
                                    ok = false;
                                    break;
                                }
                            }
                        } else if !(self.op(k, ",") || self.op(k, ";")) {
                            ok = false;
                            break;
                        }
                        k += 1;
                    }
                    if ok && bytes.len() >= 24 {
                        if let Some(w) = hidden.iter().chain(BUILT_WORDS.iter()).find(|w| contains(&bytes, w.as_bytes())) {
                            self.hit(HIGH, format!("Byte table hides \"{w}\""), i);
                        } else if bytes.len() >= 64 && has_exec {
                            self.hit(MEDIUM, "Large byte table next to code execution (possible encoded payload)".into(), i);
                        }
                        if printable(&bytes) {
                            self.payloads.push(("decoded byte table".into(), bytes));
                        }
                    }
                }
            }
            if let Some((g, built, j)) = self.resolve_index(i) {
                if let Some(sg) = SENS_GLOBALS.iter().find(|s| s.as_bytes() == &g[..]) {
                    if built {
                        self.hit(HIGH, format!("Global \"{sg}\" looked up through a built name"), i);
                    } else {
                        self.hit(MEDIUM, format!("Global \"{sg}\" looked up by a string"), i);
                    }
                }
                if SINKS.iter().any(|s| s.as_bytes() == &g[..]) && self.op(j, "(") {
                    let k = self.kind(j + 1, self.closing(j));
                    self.exec_hit(k, i);
                }
            }
            if !self.is_name(i) || self.after_dot(i) {
                continue;
            }
            let Some((s, j)) = self.dotted(i) else { continue };
            let g = self.global_of(&s);
            let is_sink = SINKS.iter().any(|x| x.as_bytes() == &g[..]) || self.sink_alias.contains(&s);
            if is_sink && self.op(j, "(") {
                let c = self.closing(j);
                let k = self.kind(j + 1, c);
                if k != Taint::None {
                    self.exec_hit(k, i);
                } else if let Some((cv, j2)) = self.eval(j + 1, 0) {
                    if cv.hard && (j2 == c || self.op(j2, ",")) {
                        self.hit(MEDIUM, "Runs a constructed string (string.char/reverse/escapes + RunString/CompileString)".into(), i);
                        if cv.v.len() >= 8 {
                            self.payloads.push(("string given to RunString/CompileString".into(), cv.v.clone()));
                        }
                    }
                }
            }
            if (g == b"pcall" || g == b"xpcall") && self.op(j, "(") {
                if let Some((s2, j2)) = self.dotted(j + 1) {
                    let g2 = self.global_of(&s2);
                    if (SINKS.iter().any(|x| x.as_bytes() == &g2[..]) || self.sink_alias.contains(&s2)) && self.op(j2, ",") {
                        let mut from = j2 + 1;
                        if g == b"xpcall" {
                            from = self.first_arg_end(j2 - 1).max(from);
                            let mut k = from;
                            while k < self.closing(j) && !self.op(k, ",") {
                                k += 1;
                            }
                            from = k + 1;
                        }
                        let k = self.kind(from, self.closing(j));
                        self.exec_hit(k, i);
                    }
                }
            }
            if self.op(j, "(") && (g == b"game.ConsoleCommand" || g == b"RunConsoleCommand") {
                let hi = if g == b"RunConsoleCommand" { self.first_arg_end(j) } else { self.closing(j) };
                let k = self.kind(j + 1, hi);
                if k >= Taint::Http {
                    self.hit(HIGH, "Runs a console command received from the network or the internet (game.ConsoleCommand/RunConsoleCommand)".into(), i);
                }
            }
            if self.op(j, "(") && matches!(&g[..], b"net.Receive" | b"util.AddNetworkString" | b"net.Start") {
                if let Some((cv, _)) = self.eval(j + 1, 0) {
                    if let Some(nn) = nets.iter().find(|x| x.as_bytes().eq_ignore_ascii_case(&cv.v)) {
                        self.hit(HIGH, format!("Known backdoor net message \"{nn}\""), i);
                    }
                }
            }
        }
    }
}
