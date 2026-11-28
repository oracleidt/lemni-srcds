use parking_lot::RwLock;
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

static IP_FILTER: LazyLock<RwLock<HashSet<IpAddr>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

static IP_WILD: LazyLock<RwLock<Vec<[u8; 4]>>> = LazyLock::new(|| RwLock::new(Vec::new()));

pub fn filter_matches(filter: &IpAddr, ip: &IpAddr) -> bool {
    match (filter, ip) {
        (IpAddr::V4(f), IpAddr::V4(i)) => f.octets().iter().zip(i.octets().iter()).all(|(a, b)| *a == 0 || a == b),
        _ => filter == ip,
    }
}

pub fn ip_filtered(ip: IpAddr) -> bool {
    {
        let f = IP_FILTER.read();
        if !f.is_empty() && f.contains(&ip) {
            return true;
        }
    }
    let w = IP_WILD.read();
    if w.is_empty() {
        return false;
    }
    let IpAddr::V4(v) = ip else { return false };
    let o = v.octets();
    w.iter().any(|f| f.iter().zip(o.iter()).all(|(a, b)| *a == 0 || a == b))
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Id,
    Ip,
}

#[derive(Clone, Debug)]
pub struct Group {
    pub kind: Kind,
    pub expires: u64,
    pub created: u64,
    pub by: String,
    pub reason: String,
}

impl Group {
    pub fn active(&self, t: u64) -> bool {
        self.expires == 0 || self.expires > t
    }
    pub fn minutes(&self) -> Option<f64> {
        if self.expires == 0 {
            None
        } else {
            Some(self.expires.saturating_sub(self.created) as f64 / 60.0)
        }
    }
    pub fn remaining_minutes(&self, t: u64) -> Option<f64> {
        if self.expires == 0 {
            None
        } else {
            Some(self.expires.saturating_sub(t) as f64 / 60.0)
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    Id(u64),
    Ip(IpAddr),
    Token(String),
}

#[derive(Clone, Default, Debug)]
pub struct Seen {
    pub owner: u64,
    pub last: u64,
    pub ips: Vec<IpAddr>,
    pub tokens: Vec<String>,
    pub name: String,
}

pub struct Evasion {
    pub group: u64,
    pub via: String,
}

#[derive(Default)]
pub struct BanStore {
    path: PathBuf,
    next_gid: u64,
    pub groups: HashMap<u64, Group>,
    keys: HashMap<Key, u64>,
    order: Vec<Key>,
    pub seen: HashMap<u64, Seen>,
    dirty: bool,
}

const MAX_SEEN_IPS: usize = 16;
const MAX_SEEN_TOKENS: usize = 8;
const MAX_SEEN: usize = 200_000;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "")
}

fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn valid_token(t: &str) -> bool {
    t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit())
}

impl BanStore {
    pub fn load(path: &Path) -> Self {
        let mut s = BanStore { path: path.to_path_buf(), next_gid: 1, ..Default::default() };
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                let f: Vec<&str> = line.split('\t').collect();
                match f.first().copied() {
                    Some("G") if f.len() >= 7 => {
                        let Ok(gid) = f[1].parse::<u64>() else { continue };
                        let kind = if f[4] == "ip" { Kind::Ip } else { Kind::Id };
                        s.groups.insert(gid, Group { kind, expires: f[2].parse().unwrap_or(0), created: f[3].parse().unwrap_or(0), by: unesc(f[5]), reason: unesc(f[6]) });
                        s.next_gid = s.next_gid.max(gid + 1);
                    }
                    Some("K") if f.len() >= 4 => {
                        let Ok(gid) = f[1].parse::<u64>() else { continue };
                        let key = match f[2] {
                            "id" => f[3].parse().ok().map(Key::Id),
                            "ip" => f[3].parse().ok().map(Key::Ip),
                            "tok" if valid_token(f[3]) => Some(Key::Token(f[3].to_string())),
                            _ => None,
                        };
                        if let Some(k) = key {
                            if !s.keys.contains_key(&k) {
                                s.order.push(k.clone());
                            }
                            s.keys.insert(k, gid);
                        }
                    }
                    Some("S") if f.len() >= 6 => {
                        let Ok(sid) = f[1].parse::<u64>() else { continue };
                        let ips = f[4].split(',').filter_map(|x| x.parse().ok()).collect();
                        let tokens = f[5].split(',').filter(|x| valid_token(x)).map(|x| x.to_string()).collect();
                        let name = f.get(6).map(|n| unesc(n)).unwrap_or_default();
                        s.seen.insert(sid, Seen { owner: f[2].parse().unwrap_or(0), last: f[3].parse().unwrap_or(0), ips, tokens, name });
                    }
                    _ => {}
                }
            }
        }
        s.keys.retain(|_, g| s.groups.contains_key(g));
        let keys = &s.keys;
        s.order.retain(|k| keys.contains_key(k));
        s.purge();
        s.refresh_filter();
        s
    }

    pub fn save_if_dirty(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let mut out = String::new();
        for (gid, g) in &self.groups {
            out.push_str(&format!("G\t{gid}\t{}\t{}\t{}\t{}\t{}\n", g.expires, g.created, if g.kind == Kind::Ip { "ip" } else { "id" }, esc(&g.by), esc(&g.reason)));
        }
        for k in &self.order {
            let Some(gid) = self.keys.get(k) else { continue };
            match k {
                Key::Id(s) => out.push_str(&format!("K\t{gid}\tid\t{s}\n")),
                Key::Ip(ip) => out.push_str(&format!("K\t{gid}\tip\t{ip}\n")),
                Key::Token(t) => out.push_str(&format!("K\t{gid}\ttok\t{t}\n")),
            }
        }
        for (sid, s) in &self.seen {
            let ips: Vec<String> = s.ips.iter().map(|i| i.to_string()).collect();
            out.push_str(&format!("S\t{sid}\t{}\t{}\t{}\t{}\t{}\n", s.owner, s.last, ips.join(","), s.tokens.join(","), esc(&s.name)));
        }
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let tmp = self.path.with_extension("tmp");
        if std::fs::write(&tmp, out).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }

    fn refresh_filter(&self) {
        let t = now();
        let mut f = IP_FILTER.write();
        let mut w = IP_WILD.write();
        f.clear();
        w.clear();
        for (k, gid) in &self.keys {
            if let Key::Ip(ip) = k {
                if let Some(g) = self.groups.get(gid) {
                    if g.kind == Kind::Ip && g.active(t) {
                        match ip {
                            IpAddr::V4(v) if v.octets().contains(&0) => w.push(v.octets()),
                            _ => {
                                f.insert(*ip);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn purge(&mut self) -> bool {
        let t = now();
        let dead: Vec<u64> = self.groups.iter().filter(|(_, g)| !g.active(t)).map(|(k, _)| *k).collect();
        if dead.is_empty() {
            return false;
        }
        for gid in &dead {
            self.groups.remove(gid);
        }
        self.keys.retain(|_, g| !dead.contains(g));
        let keys = &self.keys;
        self.order.retain(|k| keys.contains_key(k));
        self.dirty = true;
        self.refresh_filter();
        true
    }

    fn new_group(&mut self, kind: Kind, minutes: f64, by: &str, reason: &str) -> u64 {
        let gid = self.next_gid;
        self.next_gid += 1;
        let t = now();
        let expires = if minutes > 0.0 { t + (minutes * 60.0).round().max(1.0) as u64 } else { 0 };
        self.groups.insert(gid, Group { kind, expires, created: t, by: by.to_string(), reason: reason.to_string() });
        self.dirty = true;
        gid
    }

    fn attach(&mut self, key: Key, gid: u64) {
        if !self.keys.contains_key(&key) {
            self.order.push(key.clone());
        }
        self.keys.insert(key, gid);
        self.dirty = true;
    }

    fn group_of(&self, key: &Key) -> Option<u64> {
        let gid = *self.keys.get(key)?;
        let g = self.groups.get(&gid)?;
        if g.active(now()) {
            Some(gid)
        } else {
            None
        }
    }

    pub fn ban_id(&mut self, sid: u64, minutes: f64, by: &str, reason: &str, link: bool, link_ip: bool) -> u64 {
        if let Some(old) = self.keys.get(&Key::Id(sid)).copied() {
            if let Some(g) = self.groups.get_mut(&old) {
                if g.kind == Kind::Id {
                    let t = now();
                    g.expires = if minutes > 0.0 { t + (minutes * 60.0).round().max(1.0) as u64 } else { 0 };
                    g.created = t;
                    g.by = by.to_string();
                    if !reason.is_empty() {
                        g.reason = reason.to_string();
                    }
                    self.dirty = true;
                    if link {
                        self.link_known(sid, old, link_ip);
                    }
                    return old;
                }
            }
        }
        let gid = self.new_group(Kind::Id, minutes, by, reason);
        self.attach(Key::Id(sid), gid);
        if link {
            self.link_known(sid, gid, link_ip);
        }
        gid
    }

    fn link_known(&mut self, sid: u64, gid: u64, link_ip: bool) {
        let Some(s) = self.seen.get(&sid).cloned() else { return };
        if s.owner != 0 && s.owner != sid && !self.keys.contains_key(&Key::Id(s.owner)) {
            self.attach(Key::Id(s.owner), gid);
        }
        for tok in s.tokens {
            if !self.keys.contains_key(&Key::Token(tok.clone())) {
                self.attach(Key::Token(tok), gid);
            }
        }
        if link_ip {
            if let Some(ip) = s.ips.last().copied() {
                if !self.keys.contains_key(&Key::Ip(ip)) {
                    self.attach(Key::Ip(ip), gid);
                }
            }
        }
    }

    pub fn unban_id(&mut self, sid: u64) -> bool {
        let Some(gid) = self.keys.get(&Key::Id(sid)).copied() else { return false };
        let kind = self.groups.get(&gid).map(|g| g.kind);
        if kind == Some(Kind::Id) {
            self.groups.remove(&gid);
            self.keys.retain(|_, g| *g != gid);
        } else {
            self.keys.remove(&Key::Id(sid));
        }
        let keys = &self.keys;
        self.order.retain(|k| keys.contains_key(k));
        self.dirty = true;
        self.refresh_filter();
        true
    }

    pub fn ban_ip(&mut self, ip: IpAddr, minutes: f64, by: &str) -> u64 {
        if let Some(old) = self.keys.get(&Key::Ip(ip)).copied() {
            if self.groups.get(&old).map(|g| g.kind) == Some(Kind::Ip) {
                let t = now();
                if let Some(g) = self.groups.get_mut(&old) {
                    g.expires = if minutes > 0.0 { t + (minutes * 60.0).round().max(1.0) as u64 } else { 0 };
                    g.created = t;
                }
                self.dirty = true;
                self.refresh_filter();
                return old;
            }
        }
        let gid = self.new_group(Kind::Ip, minutes, by, "");
        self.keys.remove(&Key::Ip(ip));
        self.order.retain(|k| *k != Key::Ip(ip));
        self.attach(Key::Ip(ip), gid);
        self.refresh_filter();
        gid
    }

    pub fn unban_ip(&mut self, ip: IpAddr) -> bool {
        let Some(gid) = self.keys.get(&Key::Ip(ip)).copied() else { return false };
        if self.groups.get(&gid).map(|g| g.kind) == Some(Kind::Ip) {
            self.groups.remove(&gid);
        }
        self.keys.remove(&Key::Ip(ip));
        self.order.retain(|k| *k != Key::Ip(ip));
        self.dirty = true;
        self.refresh_filter();
        true
    }

    pub fn id_banned(&self, sid: u64) -> Option<&Group> {
        let gid = self.group_of(&Key::Id(sid))?;
        self.groups.get(&gid)
    }

    pub fn record(&mut self, sid: u64, ip: Option<IpAddr>, owner: u64, token: Option<&str>, name: &str) {
        if sid == 0 {
            return;
        }
        if self.seen.len() >= MAX_SEEN && !self.seen.contains_key(&sid) {
            if let Some(oldest) = self.seen.iter().min_by_key(|(_, s)| s.last).map(|(k, _)| *k) {
                self.seen.remove(&oldest);
            }
        }
        let e = self.seen.entry(sid).or_default();
        e.last = now();
        if !name.is_empty() {
            e.name = name.to_string();
        }
        if owner != 0 {
            e.owner = owner;
        }
        if let Some(ip) = ip {
            e.ips.retain(|x| *x != ip);
            e.ips.push(ip);
            if e.ips.len() > MAX_SEEN_IPS {
                e.ips.remove(0);
            }
        }
        if let Some(t) = token.filter(|t| valid_token(t)) {
            e.tokens.retain(|x| x != t);
            e.tokens.push(t.to_string());
            if e.tokens.len() > MAX_SEEN_TOKENS {
                e.tokens.remove(0);
            }
        }
        self.dirty = true;
    }

    pub fn evasion(&mut self, sid: u64, ip: Option<IpAddr>, owner: u64, token: Option<&str>, check_ip: bool) -> Option<Evasion> {
        if self.id_banned(sid).is_some() {
            return None;
        }
        let mut hit: Option<(u64, String)> = None;
        if owner != 0 && owner != sid {
            if let Some(gid) = self.group_of(&Key::Id(owner)) {
                hit = Some((gid, format!("family sharing owner {owner}")));
            }
        }
        if hit.is_none() {
            if let Some(t) = token.filter(|t| valid_token(t)) {
                if let Some(gid) = self.group_of(&Key::Token(t.to_string())) {
                    hit = Some((gid, "client fingerprint".to_string()));
                }
            }
        }
        if hit.is_none() && check_ip {
            if let Some(ip) = ip {
                if let Some(gid) = self.group_of(&Key::Ip(ip)) {
                    if self.groups.get(&gid).map(|g| g.kind) == Some(Kind::Id) {
                        hit = Some((gid, format!("address {ip}")));
                    }
                }
            }
        }
        let (gid, via) = hit?;
        self.attach(Key::Id(sid), gid);
        if let Some(t) = token.filter(|t| valid_token(t)) {
            if !self.keys.contains_key(&Key::Token(t.to_string())) {
                self.attach(Key::Token(t.to_string()), gid);
            }
        }
        Some(Evasion { group: gid, via })
    }

    pub fn id_list(&self) -> Vec<(u64, Option<f64>)> {
        let t = now();
        self.order
            .iter()
            .filter_map(|k| match k {
                Key::Id(s) => {
                    let g = self.groups.get(self.keys.get(k)?)?;
                    if g.active(t) {
                        Some((*s, g.minutes()))
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .collect()
    }

    pub fn ip_list(&self) -> Vec<(IpAddr, Option<f64>)> {
        let t = now();
        self.order
            .iter()
            .filter_map(|k| match k {
                Key::Ip(ip) => {
                    let g = self.groups.get(self.keys.get(k)?)?;
                    if g.kind == Kind::Ip && g.active(t) {
                        Some((*ip, g.minutes()))
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .collect()
    }

    pub fn group_keys(&self, gid: u64) -> Vec<Key> {
        self.order.iter().filter(|k| self.keys.get(*k) == Some(&gid)).cloned().collect()
    }
}
