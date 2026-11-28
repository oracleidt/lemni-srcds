use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

pub mod flags {
    pub const NONE: u32 = 0;
    pub const UNREGISTERED: u32 = 1 << 0;
    pub const DEVELOPMENTONLY: u32 = 1 << 1;
    pub const GAMEDLL: u32 = 1 << 2;
    pub const CLIENTDLL: u32 = 1 << 3;
    pub const HIDDEN: u32 = 1 << 4;
    pub const PROTECTED: u32 = 1 << 5;
    pub const SPONLY: u32 = 1 << 6;
    pub const ARCHIVE: u32 = 1 << 7;
    pub const NOTIFY: u32 = 1 << 8;
    pub const USERINFO: u32 = 1 << 9;
    pub const PRINTABLEONLY: u32 = 1 << 10;
    pub const UNLOGGED: u32 = 1 << 11;
    pub const NEVER_AS_STRING: u32 = 1 << 12;
    pub const REPLICATED: u32 = 1 << 13;
    pub const CHEAT: u32 = 1 << 14;
    pub const SS: u32 = 1 << 15;
    pub const DEMO: u32 = 1 << 16;
    pub const DONTRECORD: u32 = 1 << 17;
    pub const SS_ADDED: u32 = 1 << 18;
    pub const RELEASE: u32 = 1 << 19;
    pub const RELOAD_MATERIALS: u32 = 1 << 20;
    pub const RELOAD_TEXTURES: u32 = 1 << 21;
    pub const NOT_CONNECTED: u32 = 1 << 22;
    pub const MATERIAL_SYSTEM_THREAD: u32 = 1 << 23;
    pub const ARCHIVE_XBOX: u32 = 1 << 24;
    pub const ACCESSIBLE_FROM_THREADS: u32 = 1 << 25;
    pub const LUA_CLIENT: u32 = 1 << 26;
    pub const LUA_SERVER: u32 = 1 << 27;
    pub const LUA_ARCHIVE: u32 = 1 << 31;
    pub const SERVER_CAN_EXECUTE: u32 = 1 << 28;
    pub const SERVER_CANNOT_QUERY: u32 = 1 << 29;
    pub const CLIENTCMD_CAN_EXECUTE: u32 = 1 << 30;
}

pub type ChangeCallback = Arc<dyn Fn(&str, &str, &str) + Send + Sync>;
pub type CommandFn = Arc<dyn Fn(&CommandContext, &[String]) + Send + Sync>;

#[derive(Debug, Clone, Default)]
pub struct CommandContext {
    pub caller: Option<u32>,
    pub raw_args: String,
}

#[derive(Clone)]
pub struct ConVar {
    pub name: String,
    pub default: String,
    pub value: String,
    pub help: String,
    pub flags: u32,
    pub min: Option<f32>,
    pub max: Option<f32>,
}

impl ConVar {
    pub fn float(&self) -> f32 {
        parse_float(&self.value)
    }
    pub fn int(&self) -> i32 {
        parse_float(&self.value) as i32
    }
    pub fn bool(&self) -> bool {
        self.int() != 0
    }
}

pub fn parse_float(s: &str) -> f32 {
    let t = s.trim();
    let mut end = 0;
    let b = t.as_bytes();
    let mut seen_digit = false;
    let mut seen_dot = false;
    let mut seen_exp = false;
    while end < b.len() {
        let c = b[end];
        let ok = c.is_ascii_digit()
            || (c == b'.' && !seen_dot && !seen_exp)
            || ((c == b'-' || c == b'+') && (end == 0 || matches!(b[end - 1], b'e' | b'E')))
            || ((c == b'e' || c == b'E') && seen_digit && !seen_exp);
        if !ok {
            break;
        }
        seen_digit |= c.is_ascii_digit();
        seen_dot |= c == b'.';
        seen_exp |= c == b'e' || c == b'E';
        end += 1;
    }
    t[..end].parse::<f32>().unwrap_or(0.0)
}

#[derive(Clone)]
pub struct ConCommand {
    pub name: String,
    pub help: String,
    pub flags: u32,
    pub func: CommandFn,
}

struct Inner {
    vars: HashMap<String, ConVar>,
    cmds: HashMap<String, ConCommand>,
    callbacks: HashMap<String, Vec<(String, ChangeCallback)>>,
    global_callbacks: Vec<ChangeCallback>,
    overrides: HashMap<String, (String, u32, String, Option<f32>, Option<f32>)>,
    placeholders: std::collections::HashSet<String>,
}

#[derive(Clone)]
pub struct Registry {
    inner: Arc<RwLock<Inner>>,
    gen: Arc<std::sync::atomic::AtomicU64>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Inner {
                vars: HashMap::new(),
                cmds: HashMap::new(),
                callbacks: HashMap::new(),
                global_callbacks: Vec::new(),
                overrides: HashMap::new(),
                placeholders: Default::default(),
            })),
            gen: Arc::new(std::sync::atomic::AtomicU64::new(1)),
        }
    }
}

fn key(name: &str) -> String {
    name.to_ascii_lowercase()
}

pub enum Executed {
    Var(String),
    Cmd,
    Unknown,
    CheatVar(String),
    CheatCmd(String),
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, name: &str, default: &str, flags: u32, help: &str) -> bool {
        self.register_bounded(name, default, flags, help, None, None)
    }

    pub fn set_override(&self, name: &str, default: &str, flags: u32, help: &str, min: Option<f32>, max: Option<f32>) {
        self.w().overrides.insert(key(name), (default.to_string(), flags, help.to_string(), min, max));
    }

    pub fn command_override(&self, name: &str) -> Option<(u32, String)> {
        self.inner.read().overrides.get(&key(name)).map(|o| (o.1, o.2.clone()))
    }

    pub fn register_bounded(&self, name: &str, default: &str, flags: u32, help: &str, min: Option<f32>, max: Option<f32>) -> bool {
        let mut g = self.w();
        let k = key(name);
        if g.vars.contains_key(&k) || g.cmds.contains_key(&k) {
            return false;
        }
        let (default, flags, help, min, max) = match g.overrides.get(&k) {
            Some(o) if flags & flags::LUA_SERVER == 0 => (o.0.clone(), o.1 | (flags & flags::PROTECTED), if o.2.is_empty() { help.to_string() } else { o.2.clone() }, o.3, o.4),
            _ => (default.to_string(), flags, help.to_string(), min, max),
        };
        let (default, help) = (default.as_str(), help.as_str());
        g.vars.insert(
            k,
            ConVar { name: name.to_string(), default: default.to_string(), value: default.to_string(), help: help.to_string(), flags, min, max },
        );
        true
    }

    pub fn mark_placeholder(&self, name: &str) {
        self.w().placeholders.insert(key(name));
    }

    pub fn take_placeholder(&self, name: &str) -> bool {
        let k = key(name);
        if !self.inner.read().placeholders.contains(&k) {
            return false;
        }
        self.w().placeholders.remove(&k)
    }

    pub fn redefine(&self, name: &str, default: &str, flags: u32, help: &str, min: Option<f32>, max: Option<f32>) -> bool {
        let mut g = self.w();
        let Some(v) = g.vars.get_mut(&key(name)) else { return false };
        if v.value == v.default {
            v.value = default.to_string();
        }
        v.default = default.to_string();
        v.flags = flags;
        if !help.is_empty() {
            v.help = help.to_string();
        }
        v.min = min;
        v.max = max;
        true
    }

    pub fn set_command_meta(&self, name: &str, flags: u32, help: &str) -> bool {
        let mut g = self.w();
        let Some(c) = g.cmds.get_mut(&key(name)) else { return false };
        c.flags = flags;
        if !help.is_empty() {
            c.help = help.to_string();
        }
        true
    }

    pub fn register_command(&self, name: &str, flags: u32, help: &str, func: CommandFn) -> bool {
        let mut g = self.w();
        let k = key(name);
        if g.vars.contains_key(&k) {
            return false;
        }
        let (flags, help) = match g.overrides.get(&k) {
            Some(o) if flags & flags::LUA_SERVER == 0 => (o.1, if o.2.is_empty() { help.to_string() } else { o.2.clone() }),
            _ => (flags, help.to_string()),
        };
        g.cmds.insert(k, ConCommand { name: name.to_string(), help, flags, func });
        true
    }

    pub fn remove_command(&self, name: &str) {
        self.w().cmds.remove(&key(name));
    }

    fn w(&self) -> parking_lot::RwLockWriteGuard<'_, Inner> {
        let g = self.inner.write();
        self.gen.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        g
    }

    pub fn generation_ptr(&self) -> usize {
        self.gen.as_ptr() as usize
    }

    pub fn generation(&self) -> u64 {
        self.gen.load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn get(&self, name: &str) -> Option<ConVar> {
        self.with(name, |v| v.clone())
    }

    pub fn with<R>(&self, name: &str, f: impl FnOnce(&ConVar) -> R) -> Option<R> {
        let g = self.inner.read();
        if name.bytes().any(|c| c.is_ascii_uppercase()) {
            g.vars.get(&key(name)).map(f)
        } else {
            g.vars.get(name).map(f)
        }
    }

    pub fn string(&self, name: &str) -> String {
        self.with(name, |v| v.value.clone()).unwrap_or_default()
    }

    pub fn float(&self, name: &str) -> f32 {
        self.with(name, |v| v.float()).unwrap_or(0.0)
    }

    pub fn int(&self, name: &str) -> i32 {
        self.with(name, |v| v.int()).unwrap_or(0)
    }

    pub fn bool(&self, name: &str) -> bool {
        self.int(name) != 0
    }

    pub fn exists(&self, name: &str) -> bool {
        let g = self.inner.read();
        let k = key(name);
        g.vars.contains_key(&k) || g.cmds.contains_key(&k)
    }

    pub fn command(&self, name: &str) -> Option<ConCommand> {
        self.inner.read().cmds.get(&key(name)).cloned()
    }

    pub fn set(&self, name: &str, value: &str) -> bool {
        let (old, new, real, cbs, globals) = {
            let mut g = self.w();
            let k = key(name);
            let Some(v) = g.vars.get_mut(&k) else { return false };
            let mut value = value.to_string();
            if v.min.is_some() || v.max.is_some() {
                let mut f = parse_float(&value);
                if let Some(m) = v.min {
                    f = f.max(m);
                }
                if let Some(m) = v.max {
                    f = f.min(m);
                }
                if f != parse_float(&value) {
                    value = format_float(f);
                }
            }
            if v.value == value {
                return true;
            }
            let old = std::mem::replace(&mut v.value, value.clone());
            let real = v.name.clone();
            let cbs: Vec<ChangeCallback> = g.callbacks.get(&k).map(|l| l.iter().map(|(_, c)| c.clone()).collect()).unwrap_or_default();
            (old, value, real, cbs, g.global_callbacks.clone())
        };
        for cb in cbs.iter().chain(globals.iter()) {
            cb(&real, &old, &new);
        }
        true
    }

    pub fn revert(&self, name: &str) -> bool {
        match self.get(name) {
            Some(v) => self.set(name, &v.default),
            None => false,
        }
    }

    pub fn add_callback(&self, name: &str, id: &str, cb: ChangeCallback) {
        let mut g = self.w();
        let l = g.callbacks.entry(key(name)).or_default();
        if !id.is_empty() {
            l.retain(|(i, _)| i != id);
        }
        l.push((id.to_string(), cb));
    }

    pub fn remove_callback(&self, name: &str, id: &str) {
        if let Some(l) = self.w().callbacks.get_mut(&key(name)) {
            l.retain(|(i, _)| i != id);
        }
    }

    pub fn add_global_callback(&self, cb: ChangeCallback) {
        self.w().global_callbacks.push(cb);
    }

    pub fn with_flag(&self, flag: u32) -> Vec<ConVar> {
        self.inner.read().vars.values().filter(|v| v.flags & flag != 0).cloned().collect()
    }

    pub fn all_vars(&self) -> Vec<ConVar> {
        self.inner.read().vars.values().cloned().collect()
    }

    pub fn find_prefix(&self, prefix: &str) -> Vec<String> {
        let p = key(prefix);
        let g = self.inner.read();
        let mut v: Vec<String> = g
            .vars
            .values()
            .map(|v| v.name.clone())
            .chain(g.cmds.values().map(|c| c.name.clone()))
            .filter(|n| key(n).starts_with(&p))
            .collect();
        v.sort();
        v
    }

    pub fn execute(&self, line: &str, ctx: &CommandContext) -> Vec<Executed> {
        let mut out = Vec::new();
        for stmt in split_statements(line) {
            let args = tokenize(&stmt);
            if args.is_empty() {
                continue;
            }
            let name = &args[0];
            let cheats = self.bool("sv_cheats");
            if let Some(cmd) = self.command(name) {
                if cmd.flags & flags::CHEAT != 0 && !cheats {
                    out.push(Executed::CheatCmd(cmd.name.clone()));
                    continue;
                }
                let raw = stmt.trim_start()[name.len().min(stmt.trim_start().len())..].trim().to_string();
                let c = CommandContext { caller: ctx.caller, raw_args: raw };
                (cmd.func)(&c, &args[1..]);
                out.push(Executed::Cmd);
            } else if let Some(v) = self.get(name) {
                if args.len() >= 2 {
                    if v.flags & flags::CHEAT != 0 && !cheats {
                        out.push(Executed::CheatVar(v.name));
                        continue;
                    }
                    let value = if args.len() == 2 {
                        args[1].clone()
                    } else {
                        let t = stmt.trim_start();
                        t[name.len().min(t.len())..].trim().to_string()
                    };
                    self.set(name, &value);
                    out.push(Executed::Var(v.name));
                } else {
                    out.push(Executed::Var(v.name));
                }
            } else {
                out.push(Executed::Unknown);
            }
        }
        out
    }
}

pub fn format_float(f: f32) -> String {
    if f.fract() == 0.0 && f.abs() < 1e9 {
        format!("{}", f as i64)
    } else {
        let s = format!("{f:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn split_statements(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut commented = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            out.push(std::mem::take(&mut cur));
            quoted = false;
            commented = false;
            i += 1;
            continue;
        }
        if !commented {
            if c == '"' {
                quoted = !quoted;
                cur.push(c);
                i += 1;
                continue;
            }
            if !quoted && c == '/' && chars.get(i + 1) == Some(&'/') {
                commented = true;
                i += 1;
                continue;
            }
            if !quoted && c == ';' {
                out.push(std::mem::take(&mut cur));
                i += 1;
                continue;
            }
            cur.push(c);
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

pub const COMMAND_MAX_LENGTH: usize = 512;
pub const COMMAND_MAX_ARGC: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub enum TokenizeIssue {
    None,
    Overflow,
    ArgcClamped,
}

pub fn tokenize_engine(s: &str) -> (Vec<String>, TokenizeIssue) {
    let toks = tokenize(s);
    let mut used = 0usize;
    let mut out = Vec::new();
    let mut issue = TokenizeIssue::None;
    for t in toks {
        let size = t.len();
        let remaining = COMMAND_MAX_LENGTH.saturating_sub(used);
        if size + 1 >= remaining {
            return (Vec::new(), TokenizeIssue::Overflow);
        }
        used += size + 1;
        out.push(t);
        if out.len() >= COMMAND_MAX_ARGC {
            issue = TokenizeIssue::ArgcClamped;
            break;
        }
    }
    (out, issue)
}

pub fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    loop {
        while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
            chars.next();
        }
        let Some(&c) = chars.peek() else { break };
        if c == '/' {
            let mut it = chars.clone();
            it.next();
            if it.peek() == Some(&'/') {
                break;
            }
        }
        let mut tok = String::new();
        if c == '"' {
            chars.next();
            for c in chars.by_ref() {
                if c == '"' {
                    break;
                }
                tok.push(c);
            }
            out.push(tok);
            continue;
        }
        if matches!(c, '{' | '}' | '(' | ')' | '\'' | ':') {
            chars.next();
            out.push(c.to_string());
            continue;
        }
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || matches!(c, '"' | '{' | '}' | '(' | ')' | '\'' | ':') {
                break;
            }
            tok.push(c);
            chars.next();
        }
        out.push(tok);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn set_get_callbacks_bounds() {
        let r = Registry::new();
        r.register_bounded("sv_gravity", "600", flags::REPLICATED | flags::NOTIFY, "", Some(-1000.0), Some(1000.0));
        let hits = Arc::new(AtomicUsize::new(0));
        let h = hits.clone();
        r.add_callback("SV_Gravity", "t", Arc::new(move |n, o, v| {
            assert_eq!(n, "sv_gravity");
            assert_eq!(o, "600");
            assert_eq!(v, "1000");
            h.fetch_add(1, Ordering::SeqCst);
        }));
        r.execute("sv_gravity 5000; unknown_thing 1", &CommandContext::default());
        assert_eq!(r.int("sv_gravity"), 1000);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn tokenizer_matches_source_rules() {
        assert_eq!(tokenize(r#"say "hello world" x // comment"#), vec!["say", "hello world", "x"]);
        assert_eq!(tokenize("bind k:v"), vec!["bind", "k", ":", "v"]);
        assert_eq!(split_statements(r#"a "b;c"; d"#), vec![r#"a "b;c""#.to_string(), " d".to_string()]);
    }

    #[test]
    fn float_parse_like_atof() {
        assert_eq!(parse_float("12abc"), 12.0);
        assert_eq!(parse_float(" -3.5e2x"), -350.0);
        assert_eq!(parse_float("abc"), 0.0);
    }
}
