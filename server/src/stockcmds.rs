use crate::server::Server;
use cvar::flags as f;

const MAX_ALIAS_NAME: usize = 32;
const MAX_EXEC_DEPTH: u32 = 16;

pub fn flag_names(fl: u32) -> String {
    let names = [(f::CLIENTDLL, "client"), (f::ARCHIVE, "archive"), (f::NOTIFY, "notify"), (f::SPONLY, "singleplayer"), (f::NOT_CONNECTED, "notconnected"), (f::CHEAT, "cheat"), (f::REPLICATED, "replicated"), (f::SERVER_CAN_EXECUTE, "server_can_execute"), (f::CLIENTCMD_CAN_EXECUTE, "clientcmd_can_execute"), (f::LUA_CLIENT, "lua_client"), (f::LUA_SERVER, "lua_server")];
    let mut out = String::new();
    if fl & f::CLIENTDLL == 0 && fl & f::GAMEDLL != 0 {
        out.push_str(" game");
    }
    for (bit, n) in names {
        if fl & bit != 0 {
            out.push(' ');
            out.push_str(n);
        }
    }
    out
}

impl Server {
    pub fn describe(&self, name: &str) -> bool {
        if let Some(v) = self.cvars.get(name) {
            let mut line = format!("\"{}\" = \"{}\"", v.name, v.value);
            if v.value != v.default {
                line.push_str(&format!(" ( def. \"{}\" )", v.default));
            }
            if let Some(m) = v.min {
                line.push_str(&format!(" min. {m:.6}"));
            }
            if let Some(m) = v.max {
                line.push_str(&format!(" max. {m:.6}"));
            }
            crate::conln!("{line}");
            let fl = flag_names(v.flags);
            if !fl.is_empty() {
                crate::conln!("{fl}");
            }
            if !v.help.is_empty() {
                crate::conln!(" - {}", v.help);
            }
            return true;
        }
        if let Some(c) = self.cvars.command(name) {
            crate::conln!("\"{}\"", c.name);
            let fl = flag_names(c.flags);
            if !fl.is_empty() {
                crate::conln!("{fl}");
            }
            if !c.help.is_empty() {
                crate::conln!(" - {}", c.help);
            }
            return true;
        }
        false
    }

    pub fn guard_ini<F: FnOnce(&mut Self)>(&mut self, f: F) {
        const INI_CVARS: &[&str] = &[
            "sv_lua_bundle",
            "sv_lua_send_fragments",
            "lemni_bot_wander",
            "lemni_superadmin_host",
            "lemni_perf",
            "lemni_trim_memory",
            "lemni_lua_gc_pause",
            "lemni_auto_purge",
            "lemni_entity_streaming",
            "lemni_entity_streaming_distance",
            "lemni_entity_hibernation",
            "lemni_entity_hibernation_distance",
            "lemni_entity_hibernation_interval",
            "anti_decompress_crash",
            "anti_esp",
            "anti_esp_bypass",
            "lemni_workshop_auto_download",
            "anti_bhop",
            "backdoor_guard",
            "net_ratelimit",
            "net_ratelimit_bytes",
            "net_ratelimit_overrides",
            "addon_permissions",
            "lemni_acoustics",
            "lemni_acoustics_range",
        ];
        let saved: Vec<(&str, String)> = INI_CVARS.iter().map(|k| (*k, self.cvars.string(k))).collect();
        f(self);
        for (k, v) in saved {
            if self.cvars.string(k) != v {
                self.cvars.set(k, &v);
            }
        }
    }

    pub fn exec_file(&mut self, name: &str) {
        let mut file = name.trim().trim_matches('"').replace('\\', "/");
        if file.contains("..") || file.starts_with('/') || file.contains(':') {
            crate::conln!("exec {file}: invalid path.");
            return;
        }
        if !file.to_ascii_lowercase().ends_with(".cfg") {
            file.push_str(".cfg");
        }
        let rel = format!("cfg/{file}");
        let text = std::fs::read(self.cfg.game_dir.join(&rel)).ok().or_else(|| self.vfs.read(&rel, vfs::PathId::Game));
        let Some(text) = text else {
            crate::conln!("exec: couldn't exec {file}");
            return;
        };
        if self.exec_depth >= MAX_EXEC_DEPTH {
            crate::conln!("exec: recursion limit reached executing {file}");
            return;
        }
        let text = String::from_utf8_lossy(&text).into_owned();
        self.exec_depth += 1;
        self.exec(&text);
        self.exec_depth -= 1;
    }

    pub fn run_alias(&mut self, name: &str) -> bool {
        let Some(body) = self.aliases.get(&name.to_ascii_lowercase()).cloned() else { return false };
        if self.exec_depth >= MAX_EXEC_DEPTH {
            crate::conln!("alias {name}: recursion limit reached");
            return true;
        }
        self.exec_depth += 1;
        self.exec(&body);
        self.exec_depth -= 1;
        true
    }

    pub fn stock_command(&mut self, cmd: &str, toks: &[String], stmt: &str) -> bool {
        let rest = {
            let t = stmt.trim_start();
            t[toks.first().map(|s| s.len()).unwrap_or(0).min(t.len())..].trim().to_string()
        };
        match cmd {
            "echo" => crate::conln!("{}", toks[1..].iter().map(|t| format!("{t} ")).collect::<String>()),
            "exec" => {
                if toks.len() < 2 {
                    crate::conln!("exec <filename>: execute a script file");
                } else {
                    self.exec_file(&toks[1]);
                }
            }
            "alias" => self.cmd_alias(toks, &rest),
            "find" => self.cmd_find(toks),
            "findflags" => self.cmd_findflags(toks),
            "differences" => self.cmd_differences(),
            "debug_dump" => {
                let mut vars = self.cvars.all_vars();
                vars.sort_by_key(|v| v.name.to_ascii_lowercase());
                let mut out = String::new();
                for v in vars {
                    if v.value != v.default && v.flags & f::PROTECTED == 0 {
                        out.push_str(&format!("{} \"{}\"\n", v.name, v.value));
                    }
                }
                let _ = std::fs::write(self.cfg.game_dir.join("debug_dump.txt"), out);
                crate::conln!("debug_dump.txt has been created in the game folder.");
                crate::conln!("It contains a list of all console variables with non-default values.");
            }
            "incrementvar" => self.cmd_incrementvar(toks, false),
            "multvar" => self.cmd_incrementvar(toks, true),
            "users" => self.cmd_users(),
            "maps" => self.cmd_maps(toks),
            _ => return false,
        }
        true
    }

    fn cmd_alias(&mut self, toks: &[String], rest: &str) {
        if toks.len() == 1 {
            crate::conln!("Current alias commands:");
            let mut names: Vec<(&String, &String)> = self.aliases.iter().collect();
            names.sort();
            for (n, v) in names {
                crate::conln!("{n} : {v}");
            }
            return;
        }
        let name = toks[1].clone();
        if name.len() >= MAX_ALIAS_NAME {
            crate::conln!("Alias name is too long");
            return;
        }
        if self.cvars.get(&name).is_some() || self.cvars.command(&name).is_some() {
            crate::conln!("Alias name is invalid");
            return;
        }
        let body = {
            let t = rest.trim_start();
            let after = &t[t.find(char::is_whitespace).unwrap_or(t.len())..];
            let b = after.trim();
            if b.len() >= 2 && b.starts_with('"') && b.ends_with('"') { b[1..b.len() - 1].to_string() } else { b.to_string() }
        };
        if toks.len() == 2 {
            match self.aliases.get(&name.to_ascii_lowercase()) {
                Some(v) => crate::conln!("{name} : {v}"),
                None => crate::conln!("Alias name not found"),
            }
            return;
        }
        self.aliases.insert(name.to_ascii_lowercase(), body);
    }

    fn cmd_find(&mut self, toks: &[String]) {
        if toks.len() != 2 {
            crate::conln!("Usage:  find <string>");
            return;
        }
        let needle = toks[1].to_ascii_lowercase();
        let mut names = self.cvars.find_prefix("");
        names.sort_by_key(|n| n.to_ascii_lowercase());
        for n in names {
            let help = self.cvars.get(&n).map(|v| v.help).or_else(|| self.cvars.command(&n).map(|c| c.help)).unwrap_or_default();
            if n.to_ascii_lowercase().contains(&needle) || help.to_ascii_lowercase().contains(&needle) {
                self.describe(&n);
            }
        }
    }

    fn cmd_findflags(&mut self, toks: &[String]) {
        if toks.len() < 2 {
            crate::conln!("Usage:  findflags <string>");
            crate::conln!("Available flags to search for: ");
            for n in ["game", "client", "archive", "notify", "singleplayer", "notconnected", "cheat", "replicated", "server_can_execute", "clientcmd_can_execute", "lua_client", "lua_server"] {
                crate::conln!("   - {n}");
            }
            return;
        }
        let needle = toks[1].to_ascii_lowercase();
        let mut names = self.cvars.find_prefix("");
        names.sort_by_key(|n| n.to_ascii_lowercase());
        for n in names {
            let fl = self.cvars.get(&n).map(|v| v.flags).or_else(|| self.cvars.command(&n).map(|c| c.flags)).unwrap_or(0);
            if flag_names(fl).split_whitespace().any(|x| x.contains(&needle)) {
                self.describe(&n);
            }
        }
    }

    fn cmd_differences(&mut self) {
        let mut vars = self.cvars.all_vars();
        vars.sort_by_key(|v| v.name.to_ascii_lowercase());
        for v in vars {
            if v.value != v.default && v.flags & f::PROTECTED == 0 {
                self.describe(&v.name);
            }
        }
    }

    fn cmd_incrementvar(&mut self, toks: &[String], mult: bool) {
        if toks.len() != 5 {
            if mult {
                crate::conln!("Usage: multvar varName minValue maxValue factor");
            } else {
                crate::conln!("Usage: incrementvar varName minValue maxValue delta");
            }
            return;
        }
        let Some(v) = self.cvars.get(&toks[1]) else {
            crate::conln!("{}: unable to find convar {}", if mult { "multvar" } else { "incrementvar" }, toks[1]);
            return;
        };
        let lo = cvar::parse_float(&toks[2]);
        let hi = cvar::parse_float(&toks[3]);
        let d = cvar::parse_float(&toks[4]);
        let cur = cvar::parse_float(&v.value);
        let mut n = if mult { cur * d } else { cur + d };
        if mult {
            n = n.clamp(lo.min(hi), hi.max(lo));
        } else if n > hi {
            n = lo;
        } else if n < lo {
            n = hi;
        }
        if v.flags & f::CHEAT != 0 && !self.cvars.bool("sv_cheats") {
            crate::conln!("Can't use cheat cvar {} in multiplayer, unless the server has sv_cheats set to 1.", v.name);
            return;
        }
        self.cvars.set(&v.name, &cvar::format_float(n));
    }

    fn cmd_users(&mut self) {
        crate::conln!("<slot:userid:\"name\">");
        let mut n = 0;
        let g = self.game.lock();
        for (slot, p) in g.players.iter().enumerate() {
            let Some(p) = p else { continue };
            crate::conln!("{}:{}:\"{}\"", slot, p.data.user_id, p.data.name);
            n += 1;
        }
        crate::conln!("{n} users");
    }

    fn cmd_maps(&mut self, toks: &[String]) {
        if toks.len() < 2 {
            crate::conln!("Usage:  maps <substring>");
            crate::conln!("maps * for full listing");
            return;
        }
        let sub = toks[1].to_ascii_lowercase();
        let sub = if sub == "*" { String::new() } else { sub };
        crate::conln!("-------------");
        let mut out: Vec<String> = Vec::new();
        for name in self.vfs.find("maps/*.bsp", vfs::PathId::Game).0 {
            let lower = name.to_ascii_lowercase();
            if let Some(stem) = lower.strip_suffix(".bsp") {
                if (sub.is_empty() || stem.contains(&sub)) && !out.iter().any(|o| o.eq_ignore_ascii_case(stem)) {
                    out.push(name[..stem.len()].to_string());
                }
            }
        }
        if let Ok(rd) = std::fs::read_dir(self.cfg.game_dir.join("maps")) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let lower = name.to_ascii_lowercase();
                if let Some(stem) = lower.strip_suffix(".bsp") {
                    if (sub.is_empty() || stem.contains(&sub)) && !out.iter().any(|o| o.eq_ignore_ascii_case(stem)) {
                        out.push(name[..stem.len()].to_string());
                    }
                }
            }
        }
        out.sort_by_key(|s| s.to_ascii_lowercase());
        for m in out {
            crate::conln!("PENDING:   (fs) {m}.bsp");
        }
    }
}

const STOCK_CVARS: &str = include_str!("../../data/stock_cvars.tsv");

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

pub struct StockEntry {
    pub name: String,
    pub is_cmd: bool,
    pub default: String,
    pub flags: u32,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub help: String,
}

pub fn stock_entries() -> Vec<StockEntry> {
    STOCK_CVARS
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            if p.len() < 7 {
                return None;
            }
            Some(StockEntry { name: p[0].to_string(), is_cmd: p[1] == "cmd", default: unesc(p[2]), flags: p[3].parse().unwrap_or(0), min: p[4].parse().ok(), max: p[5].parse().ok(), help: unesc(p[6]) })
        })
        .collect()
}

const KEEP_OURS: &[&str] = &["hostname", "sv_lan", "hostport", "hostip", "ip", "rcon_password", "sv_password"];

pub fn apply_engine_startup(srv: &mut Server) {
    srv.exec("sv_timeout 180");
    if srv.cfg.max_players > 1 {
        srv.cvars.set("deathmatch", "1");
    }
    if srv.cvars.int("sv_region") == -1 {
        srv.cvars.set("sv_region", "255");
    }
    srv.cvars.set("think_limit", "0");
    for (k, v) in [("datacachesize", "512"), ("joy_xcontroller_found", "0"), ("mat_hdr_manual_tonemap_rate", "0.200000"), ("mat_motion_blur_enabled", "0"), ("r_flashlightdepthtexture", "0"), ("sv_allow_voice_from_file", "0"), ("sv_client_predict", "1"), ("mat_requires_rt_alloc_first", "1")] {
        srv.cvars.set(k, v);
    }
    srv.exec_file("game.cfg");
}

pub fn install_stock_overrides(r: &cvar::Registry) {
    for e in stock_entries() {
        if e.flags & f::LUA_SERVER != 0 || KEEP_OURS.contains(&e.name.to_ascii_lowercase().as_str()) {
            continue;
        }
        r.set_override(&e.name, &e.default, e.flags, &e.help, e.min, e.max);
    }
}

pub fn register_stock_cvars(r: &cvar::Registry) {
    for e in stock_entries() {
        if !e.is_cmd && e.flags & f::LUA_SERVER != 0 && r.exists(&e.name) && r.get(&e.name).is_some_and(|v| v.flags & f::LUA_SERVER == 0) {
            r.mark_placeholder(&e.name);
        }
        if e.is_cmd && e.flags & f::LUA_SERVER == 0 && !r.exists(&e.name) {
            r.register_command(&e.name, e.flags, &e.help, std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
            continue;
        }
        if e.is_cmd || e.flags & f::LUA_SERVER != 0 {
            continue;
        }
        if r.get(&e.name).is_some() {
            if !KEEP_OURS.contains(&e.name.to_ascii_lowercase().as_str()) {
                let keep_flags = r.get(&e.name).map(|v| v.flags & f::PROTECTED).unwrap_or(0);
                r.redefine(&e.name, &e.default, e.flags | keep_flags, &e.help, e.min, e.max);
            }
            continue;
        }
        if r.exists(&e.name) {
            continue;
        }
        r.register_bounded(&e.name, &e.default, e.flags, &e.help, e.min, e.max);
    }
}
