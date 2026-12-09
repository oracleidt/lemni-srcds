use crate::server::{Server, PRODUCT_VERSION, PROTOCOL_VERSION};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::sync::LazyLock;
use std::time::Duration;

const STATIC_CMDS: &str = include_str!("../../data/stock_cmd_static.tsv");
const FACTORIES: &str = include_str!("../../data/stock_entity_factories.txt");

pub fn is_factory(class: &str) -> bool {
    static SET: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    SET.get_or_init(|| FACTORIES.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect()).contains(class)
}

static STATIC: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for l in STATIC_CMDS.lines() {
        let Some((k, v)) = l.split_once('\t') else { continue };
        let mut out = String::with_capacity(v.len());
        let mut it = v.chars();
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
        m.insert(k.to_ascii_lowercase(), out);
    }
    m
});

pub fn static_names() -> Vec<String> {
    STATIC_CMDS.lines().filter_map(|l| l.split_once('\t').map(|(k, _)| k.to_string())).collect()
}

#[derive(Default)]
pub struct EngineState {
    pub binds: Vec<(String, String)>,
    pub log_on: bool,
    pub log_file: Option<std::fs::File>,
    pub log_path: String,
    pub log_udp: Vec<SocketAddr>,
    pub log_sock: Option<UdpSocket>,
    pub map_changes: u32,
    pub connects: u32,
    pub busy: f64,
    pub air_density: f32,
    pub no_autokick: Vec<i32>,
    pub killed: bool,
    pub pure: i32,
    pub maps_loaded: u32,
    pub ticks: std::collections::VecDeque<(std::time::Instant, f32)>,
}

impl Server {
    pub fn log_printf(&mut self, text: &str) {
        let t = format!("{}\n", text.trim_end_matches('\n'));
        self.log_raw(&t);
    }

    pub fn log_raw(&mut self, text: &str) {
        if !self.eng.log_on {
            return;
        }
        let full = format!("L {}: {}", chrono::Local::now().format("%m/%d/%Y - %H:%M:%S"), text);
        let line = full.trim_end_matches('\n').to_string();
        if self.cvars.bool("sv_logecho") {
            crate::console::write(&full);
        }
        if self.cvars.bool("sv_logfile") {
            if let Some(f) = self.eng.log_file.as_mut() {
                let _ = write!(f, "{full}");
                if self.cvars.bool("sv_logflush") {
                    let _ = f.flush();
                }
            }
        }
        if !self.eng.log_udp.is_empty() {
            if self.eng.log_sock.is_none() {
                self.eng.log_sock = UdpSocket::bind("0.0.0.0:0").ok();
            }
            let secret = self.cvars.int("sv_logsecret");
            let mut pkt = vec![0xffu8; 4];
            if secret != 0 {
                pkt.push(b'S');
                pkt.extend_from_slice(secret.to_string().as_bytes());
            } else {
                pkt.push(b'R');
            }
            pkt.extend_from_slice(line.as_bytes());
            pkt.push(b'\n');
            pkt.push(0);
            if let Some(s) = &self.eng.log_sock {
                for a in &self.eng.log_udp {
                    let _ = s.send_to(&pkt, a);
                }
            }
        }
    }

    pub fn log_open(&mut self) {
        let dir = self.cvars.string("sv_logsdir");
        let dir = if dir.is_empty() { "logs".to_string() } else { dir };
        let abs = self.cfg.game_dir.join(&dir);
        let _ = std::fs::create_dir_all(&abs);
        let now = chrono::Local::now();
        let base = now.format("L-%Y-%m-%d-").to_string();
        let sep = if cfg!(windows) { "\\" } else { "/" };
        let mut n = 0;
        let rel = loop {
            let name = format!("{base}{n:03}.log");
            if !abs.join(&name).exists() || n >= 999 {
                break format!("{dir}{sep}{name}");
            }
            n += 1;
        };
        self.eng.log_file = std::fs::OpenOptions::new().create(true).append(true).open(self.cfg.game_dir.join(&rel)).ok();
        self.eng.log_path = rel.clone();
        self.eng.log_on = true;
        crate::conln!("Server logging data to file {rel}");
        let game = self.cfg.game_dir.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| "garrysmod".into());
        self.log_printf(&format!("Log file started (file \"{rel}\") (game \"{game}\") (version \"{}\")", crate::server::ENGINE_BUILD));
    }

    pub fn log_close(&mut self) {
        if self.eng.log_on {
            self.log_printf("Log file closed.");
        }
        self.eng.log_on = false;
        self.eng.log_file = None;
    }

    pub fn log_level_start(&mut self) {
        if !self.eng.log_on {
            if !self.cvars.bool("sv_log_onefile") || self.eng.log_file.is_none() {
                return;
            }
        } else if !self.cvars.bool("sv_log_onefile") {
            self.log_close();
            self.log_open();
        }
        let map = self.map.clone();
        self.log_printf(&format!("Loading map \"{map}\""));
        self.log_printf("server cvars start");
        let mut vars: Vec<cvar::ConVar> = self.cvars.with_flag(cvar::flags::NOTIFY);
        vars.sort_by_key(|v| v.name.to_ascii_lowercase());
        for v in vars {
            let val = if v.flags & cvar::flags::PROTECTED != 0 { "***PROTECTED***".to_string() } else { v.value.clone() };
            self.log_printf(&format!("\"{}\" = \"{}\"", v.name, val));
        }
        self.log_printf("server cvars end");
        let crc = u32::from_le_bytes([self.map_md5[0], self.map_md5[1], self.map_md5[2], self.map_md5[3]]);
        self.log_printf(&format!("Started map \"{map}\" (CRC \"{crc}\")"));
    }

    pub fn player_log_id(&self, slot: usize) -> String {
        match self.slot_info(slot) {
            Some((name, uid, sid, bot, _)) => format!("\"{}<{}><{}><>\"", name, uid, if bot { "BOT".to_string() } else { steam::render_steam2(sid) }),
            None => "\"<><><>\"".to_string(),
        }
    }

    pub fn engine_command(&mut self, cmd: &str, toks: &[String], stmt: &str) -> bool {
        let rest = {
            let t = stmt.trim_start();
            t[toks.first().map(|s| s.len()).unwrap_or(0).min(t.len())..].trim().to_string()
        };
        match cmd {
            "stats" => self.cmd_stats(),
            "tps" => self.cmd_tps(),
            "lemni_purge" => self.cmd_lemni_purge(),
            "lemni_profile" => self.cmd_lemni_profile(&rest),
            "lemni_netprofile" => self.cmd_lemni_netprofile(&rest),
            "lemni_leakprofile" => self.cmd_lemni_leakprofile(&rest),
            "lemni_acoustics_test" => self.cmd_acoustics_test(),
            "lemni_stringtables" => self.cmd_lemni_stringtables(&rest),
            "check_backdoors" => crate::backdoor::start(self.cfg.game_dir.clone(), crate::workshop::steam_cache_dir(self)),
            "version" => self.cmd_version(),
            "lemni" => self.cmd_lemni(&rest),
            "cls" | "clear" => crate::console::clear(),
            "net_status" => self.cmd_net_status(),
            "net_start" => {
                let a = self.net.local_addr();
                crate::conln!("Network: IP {}, mode MP, dedicated Yes, ports {} SV / 27005 CL", host_ip(a.ip()), a.port());
            }
            "path" => self.cmd_path(),
            "ping" => self.cmd_ping(),
            "server_game_time" => crate::conln!("Server game time: {:.6}", self.net_tick as f64 * self.cfg.interval() as f64),
            "stringtabletotals" => self.cmd_stringtabletotals(),
            "dumpstringtables" => self.cmd_dumpstringtables(),
            "dumpstringtables_new" => self.cmd_dumpstringtables_new(toks),
            "sv_precacheinfo" => self.cmd_precacheinfo(),
            "listmodels" => self.cmd_listmodels(),
            "memory" | "star_memory" | "mem_dump" => self.cmd_memory(cmd),
            "sv_querycache_stats" => crate::conln!("0 queries, 0 misses (1024 free) suc spec = 0 wasted spec=0"),
            "sv_pure" => self.cmd_sv_pure(toks),
            "maxplayers" => {
                if toks.len() > 1 {
                    crate::conln!("Cannot change maxplayers while the server is running.");
                } else {
                    crate::conln!("\"maxplayers\" is \"{}\"", self.cfg.max_players);
                }
            }
            "dumpentityfactories" => {
                for n in FACTORIES.lines().filter(|n| !n.is_empty()) {
                    crate::conln!("{n}");
                }
            }
            "dump_entity_sizes" => {
                for l in include_str!("../../data/stock_entity_sizes.txt").lines() {
                    if let Some((n, sz)) = l.split_once(char::from(9u8)) {
                        crate::conln!(" {n}: {sz}");
                    }
                }
            }
            "nav_check_file_consistency" => self.cmd_nav_consistency(),
            "nav_dump_selected_set_positions" => {
                let p = self.cfg.game_dir.join("maps").join(format!("{}_xyz.txt", self.map));
                let _ = std::fs::write(&p, "");
                let shown = if cfg!(windows) { p.display().to_string().replace('/', "\\") } else { p.display().to_string() };
                crate::conln!("Wrote 0 nav area center positions to '{}'.", shown);
            }
            "linefile" => crate::conln!("couldn't open maps/{}.lin", self.map),
            "air_density" => {
                if let Some(v) = toks.get(1) {
                    self.eng.air_density = cvar::parse_float(v);
                } else {
                    crate::conln!("air_density <value>");
                    crate::conln!("Current air density is {:.2}", self.eng.air_density);
                }
            }
            "log" => self.cmd_log(toks),
            "logaddress_add" => self.cmd_logaddress(toks, true),
            "logaddress_del" => self.cmd_logaddress(toks, false),
            "logaddress_delall" => {
                if self.eng.log_udp.is_empty() {
                    crate::conln!("logaddress_delall:  no addresses in the list");
                } else {
                    self.eng.log_udp.clear();
                    crate::conln!("logaddress_delall:  all addresses cleared");
                }
            }
            "logaddress_list" => {
                if self.eng.log_udp.is_empty() {
                    crate::conln!("logaddress_list:  no addresses in the list");
                } else {
                    crate::conln!("logaddress_list:");
                    for a in &self.eng.log_udp {
                        crate::conln!("{a}");
                    }
                }
            }
            "user" => self.cmd_user(toks),
            "toggle" => self.cmd_toggle(toks),
            "setinfo" => {
                if toks.len() != 3 {
                    crate::conln!("Syntax: setinfo <key> <value>");
                } else if self.cvars.get(&toks[1]).is_none() {
                    self.cvars.register(&toks[1], &toks[2], cvar::flags::USERINFO, "Custom user info value");
                } else {
                    self.cvars.set(&toks[1], &toks[2]);
                }
            }
            "bind" | "bind_mac" => self.cmd_bind(toks, cmd == "bind"),
            "unbind" | "unbind_mac" => {
                if toks.len() != 2 {
                    if cmd == "unbind" {
                        crate::conln!("unbind <key> : remove commands from a key");
                    }
                } else {
                    let k = toks[1].to_ascii_lowercase();
                    self.eng.binds.retain(|(kk, _)| *kk != k);
                }
            }
            "unbindall" => self.eng.binds.clear(),
            "bindtoggle" => {
                if toks.len() < 3 {
                    crate::conln!("BindToggle <key> <cvar>: invalid syntax specified");
                } else {
                    let k = toks[1].to_ascii_lowercase();
                    let v = format!("incrementvar {} 0 1 1", toks[2]);
                    self.eng.binds.retain(|(kk, _)| *kk != k);
                    self.eng.binds.push((k, v));
                }
            }
            "key_findbinding" => {
                if toks.len() != 2 {
                    crate::conln!("usage:  key_findbinding substring");
                } else {
                    let sub = toks[1].to_ascii_lowercase();
                    for (k, v) in &self.eng.binds {
                        if v.to_ascii_lowercase().contains(&sub) {
                            crate::conln!("\"{k}\" = \"{v}\"");
                        }
                    }
                }
            }
            "key_listboundkeys" => {
                for (k, v) in &self.eng.binds {
                    crate::conln!("\"{k}\" = \"{v}\"");
                }
            }
            "mp_disable_autokick" => {
                if toks.len() != 2 {
                    crate::conln!("Usage: mp_disable_autokick <userid>");
                } else if let Ok(uid) = toks[1].parse::<i32>() {
                    if self.slot_for_userid(uid).is_some() {
                        if !self.eng.no_autokick.contains(&uid) {
                            self.eng.no_autokick.push(uid);
                        }
                    } else {
                        crate::conln!("No player with userid {uid} found");
                    }
                }
            }
            "rcon" => self.cmd_rcon(&rest),
            "stuffcmds" => {}
            "heartbeat" => crate::steam::heartbeat_now(),
            "changelevel2" => {
                if let Some(m) = toks.get(1).cloned() {
                    self.exec(&format!("changelevel {m}"));
                } else {
                    crate::conln!("changelevel2 <levelname> : continue game on a new level in the unit");
                }
            }
            "killserver" => {
                let slots: Vec<usize> = self.clients.iter().flatten().map(|c| c.slot).collect();
                for s in slots {
                    self.kick_slot(s, "Server shutting down");
                }
                self.eng.killed = true;
                crate::conln!("Server shut down. Use 'map <name>' to start a new game.");
            }
            "_restart" => self.cmd_restart(),
            "host_writeconfig" => self.cmd_writeconfig(toks),
            "host_writeconfig_lua" => self.cmd_writeconfig_lua(),
            "say_team" => self.exec(&format!("say {rest}")),
            "cl_fullupdate" => {}
            "mem_vcollide" => crate::conln!("VCollides loaded: {}", self.game.lock().phys.as_ref().map(|p| p.shapes.values().filter(|v| v.is_some()).count()).unwrap_or(0)),
            "cache_print" | "cache_print_lru" | "cache_print_summary" => {
                let models: Vec<String> = self.game.lock().tables.tables.get(crate::game::TABLE_MODELPRECACHE).map(|t| t.entries.iter().map(|e| e.string.clone()).collect()).unwrap_or_default();
                let mut e = crate::matsys::cache_entries(&self.vfs, &models);
                if cmd != "cache_print_summary" {
                    let lru = cmd == "cache_print_lru";
                    let mut order: Vec<usize> = (0..e.len()).collect();
                    if !lru {
                        order.sort_by_key(|&i| e[i].size);
                    }
                    for i in order {
                        crate::conln!("{}", crate::matsys::cache_line(i, &e[i], lru));
                    }
                }
                if cmd != "cache_print_lru" {
                    for l in crate::matsys::cache_summary(&e) {
                        crate::conln!("{l}");
                    }
                }
                e.clear();
            }
            "mat_configcurrent" => {
                for l in ["width: 640", "height: 480", "m_nForceAnisotropicLevel: 1", "aasamples: 0", "aaquality: 0", "skipMipLevels: 0", "dxSupportLevel: 80", "monitorGamma: 2.200000", "MATSYS_VIDCFG_FLAGS_WINDOWED: false", "MATSYS_VIDCFG_FLAGS_FORCE_TRILINEAR: false", "MATSYS_VIDCFG_FLAGS_FORCE_HWSYNC: true", "MATSYS_VIDCFG_FLAGS_DISABLE_SPECULAR: false", "MATSYS_VIDCFG_FLAGS_ENABLE_PARALLAX_MAPPING: true", "MATSYS_VIDCFG_FLAGS_USE_Z_PREFILL: false", "MATSYS_VIDCFG_FLAGS_REDUCE_FILLRATE: false", "r_shadowrendertotexture: false", "motionblur: false", "shadowdepthtexture: false", "r_waterforceexpensive: false", "r_waterforcereflectentities: false"] {
                    crate::conln!("{l}");
                }
            }
            "loader_dump_table" => {
                for l in ["Queued Loader:", "", "0 Total Jobs", "0 Queued Jobs", "0 Active Jobs", "Peak IO Memory: 0.00 MB", "Peak Anonymous IO Memory: 0.00 MB", "  Total Anonymous Claimed: 0", "  Total Anonymous Unclaimed: 0"] {
                    crate::conln!("{l}");
                }
            }
            "mat_dumpmaterials" | "mat_dumptextures" | "mat_showtextures" => {
                let mats: Vec<String> = self.bsp.as_ref().and_then(|b| b.texdata_names().ok()).unwrap_or_default().into_iter().map(|m| m.replace('\\', "/").to_ascii_lowercase()).collect();
                if cmd == "mat_dumpmaterials" {
                    let mut n = 0;
                    for (m, r) in crate::matsys::BUILTIN_MATERIALS {
                        crate::conln!("Material: '{m}' RefCount: {r}");
                        n += 1;
                    }
                    let mut seen = std::collections::HashSet::new();
                    for m in &mats {
                        if seen.insert(m.clone()) {
                            crate::conln!("Material: '{m}' RefCount: 1");
                            n += 1;
                        }
                    }
                    crate::conln!("\tTotal materials: {n}, {n} are referenced");
                } else {
                    let mut t: std::collections::BTreeMap<String, u32> = crate::matsys::BUILTIN_TEXTURES.iter().map(|(k, v)| (k.to_string(), *v)).collect();
                    let mut seen = std::collections::HashSet::new();
                    for m in &mats {
                        if !seen.insert(m.clone()) {
                            continue;
                        }
                        for tx in crate::matsys::vmt_textures(&self.vfs, m) {
                            *t.entry(tx).or_insert(0) += 2;
                        }
                    }
                    for (k, v) in &t {
                        crate::conln!("Texture: '{k}' RefCount: {v}");
                    }
                    crate::conln!("\tTotal textures: {}", t.len());
                }
            }
            "hammer_update_safe_entities" => {
                crate::conln!("");
                crate::conln!("====================================================");
                crate::conln!("Performing Safe Entity Update");
                crate::conln!("Updated 0 entities.");
            }
            "ai_dump_hints" => {
                let g = self.game.lock();
                let n = g.ai.net.read();
                for h in &n.hints {
                    crate::conln!("({:.1}, {:.1}, {:.1}) -- Node ID: {}; WC id {}; type {}", h.pos[0], h.pos[1], h.pos[2], h.node, h.wc_id, h.hint_type);
                }
            }
            "sv_soundscape_printdebuginfo" => {
                crate::conln!("");
                crate::conln!("------- SERVER SOUNDSCAPES -------");
                let names = soundscape_names(&self.vfs);
                let mut order: Vec<(usize, &String)> = names.iter().enumerate().collect();
                order.sort_by(|a, b| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase()).then(a.0.cmp(&b.0)));
                for (i, n) in order {
                    crate::conln!("- {}: {}", i, n);
                }
                crate::conln!("-------- SOUNDSCAPE ENTITIES -----");
                if let Some(ms) = self.mapstate.as_ref() {
                    let g = self.game.lock();
                    let mut k = 0;
                    for me in ms.ents.iter().filter(|m| m.classname.eq_ignore_ascii_case("env_soundscape") || m.classname.eq_ignore_ascii_case("env_soundscape_triggerable")) {
                        let Some(idx) = me.index.filter(|i| g.world.ents.get(*i).is_some_and(|e| e.is_some())) else { continue };
                        let sc = me.kv.iter().find(|(key, _)| key.eq_ignore_ascii_case("soundscape")).map(|(_, v)| v.as_str()).unwrap_or("");
                        let o = crate::vehicle::abs_origin(&g.world, idx);
                        crate::conln!("- {}: {} x:{:.4} y:{:.4} z:{:.4}", k, sc, o[0], o[1], o[2]);
                        k += 1;
                    }
                }
                crate::conln!("----------------------------------");
                crate::conln!("");
            }
            _ => return false,
        }
        true
    }

    pub fn static_command(&mut self, cmd: &str) -> bool {
        match STATIC.get(cmd) {
            Some(text) => {
                if !text.is_empty() {
                    for l in text.split('\n') {
                        crate::conln!("{l}");
                    }
                }
                true
            }
            None => false,
        }
    }

    fn cmd_stats(&mut self) {
        let (mut bin, mut bout) = (0f64, 0f64);
        for c in self.clients.iter().flatten() {
            bin += c.chan.rate_in() as f64;
            bout += c.chan.rate_out() as f64;
        }
        let uptime = (self.start.elapsed().as_secs() / 60) as i64;
        let fps = self.cfg.tickrate as f64;
        crate::conln!("CPU    In_(KB/s)  Out_(KB/s)  Uptime  Map_changes  FPS      Players  Connects");
        crate::conln!("{:<6.2} {:<10.2} {:<11.2} {:<7} {:<12} {:<8.2} {:<8} {:<8}", self.eng.busy * 100.0, bin / 1024.0, bout / 1024.0, uptime, self.eng.map_changes, fps, self.player_count(), self.eng.connects);
    }

    fn cmd_tps(&mut self) {
        let now = std::time::Instant::now();
        let target = self.cfg.tickrate as f64;
        let rate = |secs: f64| -> Option<f64> {
            let first = self.eng.ticks.front()?.0;
            let span = now.duration_since(first).as_secs_f64().min(secs);
            if span < 0.5 {
                return None;
            }
            let n = self.eng.ticks.iter().rev().take_while(|(t, _)| now.duration_since(*t).as_secs_f64() <= secs).count();
            Some(n as f64 / span)
        };
        let fmt = |v: Option<f64>| v.map(|x| format!("{:.1}", x.min(target))).unwrap_or_else(|| "-".to_string());
        let recent: Vec<f32> = self.eng.ticks.iter().rev().take_while(|(t, _)| now.duration_since(*t).as_secs_f64() <= 10.0).map(|(_, w)| *w).collect();
        let avg = if recent.is_empty() { 0.0 } else { recent.iter().sum::<f32>() / recent.len() as f32 };
        let max = recent.iter().cloned().fold(0.0f32, f32::max);
        let budget = 1000.0 / target as f32;
        crate::conln!("Tick rate: {} / s over 1 s, {} / s over 10 s, {} / s over 60 s (target {:.1})", fmt(rate(1.0)), fmt(rate(10.0)), fmt(rate(60.0)), target);
        crate::conln!("Tick time: {:.2} ms average, {:.2} ms worst over 10 s ({:.0}% of the {:.1} ms budget), CPU {:.1}%", avg, max, avg / budget * 100.0, budget, self.eng.busy * 100.0);
    }

    fn cmd_lemni(&mut self, rest: &str) {
        let blue = |s: &str| gmod::colored((79, 163, 255), s);
        let white = |s: &str| gmod::colored((235, 240, 255), s);
        let gray = |s: &str| gmod::colored((130, 136, 150), s);
        let green = |s: &str| gmod::colored((110, 220, 140), s);
        let arg = rest.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
        match arg.as_str() {
            "-v" | "--version" | "v" | "version" => {
                let bt = env!("LEMNI_BUILD_TIME").parse::<i64>().ok().and_then(|t| chrono::DateTime::from_timestamp(t, 0)).map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default();
                let os = if cfg!(windows) { "Windows" } else { "Linux" };
                crate::conln!("{} {}  {}", blue("Lemni SRCDS"), white(crate::updater::VERSION), gray(&format!("({os} x64, build {}, {bt})", env!("LEMNI_GIT"))));
            }
            "website" | "web" | "site" => {
                crate::conln!("{} {}", blue("Lemni SRCDS website:"), white("https://lemnisrcds.com"));
            }
            "help" | "" | "-h" | "--help" | "?" => {
                let rule = gray(&"-".repeat(64));
                crate::conln!("");
                crate::conln!("  {}  {}  {}", blue("Lemni SRCDS"), white(crate::updater::VERSION), gray("|  lemnisrcds.com"));
                crate::conln!("  {rule}");
                crate::conln!("  {}", white("Commands"));
                let cmds: [(&str, &str); 11] = [
                    ("lemni -v", "Show the Lemni SRCDS version"),
                    ("lemni help", "Show this list"),
                    ("lemni website", "Show the Lemni SRCDS website"),
                    ("check_backdoors", "Scan addons, workshop and Lua for backdoors"),
                    ("lemni_profile on|off|report", "Lua profiler per addon, hook and timer"),
                    ("lemni_netprofile on|off|report", "Bandwidth per net message, addon and player"),
                    ("lemni_leakprofile on|off|report", "Find addons whose entities, hooks or tables keep growing"),
                    ("lemni_purge", "Free memory that is no longer used"),
                    ("lemni_stringtables [table]", "String table usage and precache limits"),
                    ("tps", "Real tick rate over 1, 10 and 60 s and tick time"),
                    ("cls", "Clear the console"),
                ];
                for (c, d) in cmds {
                    crate::conln!("    {}{}{}", blue(c), " ".repeat(30usize.saturating_sub(c.len())), d);
                }
                crate::conln!("");
                crate::conln!("  {}  {}", white("Options"), gray("(set in lemni.ini, change live in the console)"));
                let opts: [(&str, &str); 19] = [
                    ("backdoor_guard", "Runtime backdoor guard: 0 off, 1 log, 2 block"),
                    ("net_ratelimit", "Max net messages per player per second (0 off)"),
                    ("net_ratelimit_bytes", "Max net bytes per player per second (0 off)"),
                    ("addon_permissions", "Addon HTTP and file access: 0 off, 1 log, 2 enforce"),
                    ("anti_esp", "Hide players behind walls from cheats"),
                    ("anti_esp_bypass", "Usergroups that always see everyone"),
                    ("anti_bhop", "Bunny hopping does not build speed"),
                    ("anti_decompress_crash", "Protect util.Decompress against bombs"),
                    ("lemni_entity_streaming", "Do not send far entities to players"),
                    ("lemni_entity_streaming_distance", "Streaming distance in units"),
                    ("lemni_entity_hibernation", "Slow Lua Think of entities far from players"),
                    ("lemni_entity_hibernation_distance", "Hibernation distance in units"),
                    ("lemni_auto_purge", "Run lemni_purge every N minutes (0 off)"),
                    ("lemni_trim_memory", "Give unused memory back to the system"),
                    ("lemni_lua_gc_pause", "Lua garbage collector pause in percent"),
                    ("lemni_bot_wander", "Bots walk around on their own"),
                    ("lemni_acoustics", "Walls, doors and buildings muffle voice chat"),
                    ("lemni_workshop_auto_download", "Players download mounted workshop content automatically"),
                    ("lemni_perf", "Print a frame time breakdown every 10 s"),
                ];
                for (c, d) in opts {
                    let v = self.cvars.string(c);
                    let val = if v == "0" { gray(&format!("{v:<5}")) } else { green(&format!("{v:<5}")) };
                    crate::conln!("    {}{}{} {}", blue(c), " ".repeat(36usize.saturating_sub(c.len())), val, d);
                }
                crate::conln!("  {rule}");
                crate::conln!("");
            }
            other => {
                crate::conln!("Unknown lemni option \"{other}\". Try: lemni help");
            }
        }
    }

    fn cmd_version(&mut self) {
        crate::conln!("Protocol version {PROTOCOL_VERSION}");
        crate::conln!("Network version {PRODUCT_VERSION} (garrysmod)");
        crate::conln!("Exe build: 17:14:15 Nov 12 2026 ({}) (4000)", crate::server::ENGINE_BUILD);
        crate::conln!("GMod version {}, branch: x86-64", crate::server::GMOD_VERSION_STR);
        crate::conln!("{} 64-bit Dedicated Server", if cfg!(windows) { "Windows" } else { "Linux" });
    }

    fn cmd_net_status(&mut self) {
        let a = self.net.local_addr();
        let n = self.clients.iter().flatten().count();
        crate::conln!("Net status for host {}:", host_ip(a.ip()));
        crate::conln!("- Config: Multiplayer, dedicated, {n} connections");
        crate::conln!("- Ports: Client 27005, Server {}, HLTV 27020, Matchmaking 0, Systemlink 0", a.port());
        if n > 0 {
            let (mut lat_out, mut loss, mut rin, mut rout, mut pin, mut pout) = (0f32, 0f32, 0f64, 0f64, 0u64, 0u64);
            for c in self.clients.iter().flatten() {
                lat_out += c.chan.latency;
                loss += c.chan.loss;
                rin += c.chan.rate_in() as f64;
                rout += c.chan.rate_out() as f64;
                pin += c.chan.stats.packets_in;
                pout += c.chan.stats.packets_out;
            }
            let nf = n as f32;
            crate::conln!("- Latency: avg out {:.2}s, in {:.2}s", lat_out / nf, lat_out / nf);
            crate::conln!("- Loss:    avg out {:.1}, in {:.1}", loss / nf, loss / nf);
            crate::conln!("- Packets: net total out  {:.1}/s, in {:.1}/s", pout as f64, pin as f64);
            crate::conln!("- Data:    net total out  {:.1}, in {:.1} kB/s", rout / 1024.0, rin / 1024.0);
        }
    }

    fn cmd_path(&mut self) {
        crate::conln!("---------------");
        crate::conln!("Paths:");
        for m in self.vfs.mounts() {
            crate::conln!("\"{}\" \"{:?}\" ", m.name, m.tag);
        }
        crate::conln!("---------------");
    }

    fn cmd_ping(&mut self) {
        let list: Vec<(u32, String)> = {
            let g = self.game.lock();
            self.clients.iter().flatten().map(|c| (g.players.get(c.slot).and_then(|p| p.as_ref()).map(|p| p.data.ping).unwrap_or(0), c.name.clone())).collect()
        };
        if list.is_empty() {
            return;
        }
        crate::conln!("Client ping times:");
        for (p, n) in list {
            crate::conln!("{p:4} ms : {n}");
        }
    }

    fn cmd_stringtabletotals(&mut self) {
        let g = self.game.lock();
        let (mut strings, mut sbytes, mut dbytes) = (0usize, 0usize, 0usize);
        for t in &g.tables.tables {
            strings += t.entries.len();
            for e in &t.entries {
                sbytes += e.string.len() + 1;
                dbytes += e.userdata.as_ref().map(|d| d.len()).unwrap_or(0);
            }
        }
        crate::conln!("Num Tables: {}", g.tables.tables.len());
        crate::conln!("Total Strings: {strings}");
        crate::conln!("Total String Bytes: {sbytes}");
        crate::conln!("Total Data Bytes: {dbytes}");
        let total = sbytes + dbytes;
        crate::conln!("Total Combined: {}/96000 ({}%)", total, total * 100 / 96000);
    }

    fn cmd_dumpstringtables(&mut self) {
        let g = self.game.lock();
        for t in &g.tables.tables {
            crate::conln!("Table {}", t.name);
            crate::conln!("  {}/{} items", t.entries.len(), t.max_entries());
        }
    }

    fn cmd_dumpstringtables_new(&mut self, toks: &[String]) {
        let g = self.game.lock();
        if let Some(name) = toks.get(1) {
            match g.tables.by_name(name) {
                Some(t) => {
                    for (i, e) in t.entries.iter().enumerate() {
                        crate::conln!("{}: {}", i, e.string);
                    }
                }
                None => crate::conln!("Table '{name}' not found."),
            }
            return;
        }
        crate::conln!("Num Tables: {}", g.tables.tables.len());
        for (i, t) in g.tables.tables.iter().enumerate() {
            let sb: usize = t.entries.iter().map(|e| e.string.len() + 1).sum();
            let db: usize = t.entries.iter().filter(|e| e.userdata.is_some()).count();
            crate::conln!("{}: {}", i, t.name);
            crate::conln!("\tstrings: {}", t.entries.len());
            crate::conln!("\tstrdata: {sb}");
            crate::conln!("\tdatabts: {db}");
            crate::conln!("");
        }
    }

    fn cmd_precacheinfo(&mut self) {
        let g = self.game.lock();
        for name in ["genericprecache", "decalprecache", "modelprecache", "soundprecache"] {
            let Some(t) = g.tables.by_name(name) else { continue };
            crate::conln!("");
            crate::conln!("Precache table {}:  {} of {} slots used", name, t.entries.len(), t.max_entries());
            for (i, e) in t.entries.iter().enumerate() {
                if e.string.is_empty() {
                    crate::conln!("{:03}:   (None):    never used", i);
                } else {
                    crate::conln!("{:03}:  {} (RES_FATALIFMISSING):    never used", i, e.string);
                }
            }
            crate::conln!("");
        }
    }

    fn cmd_listmodels(&mut self) {
        let g = self.game.lock();
        crate::conln!("Models:");
        if let Some(t) = g.tables.by_name("modelprecache") {
            for (i, e) in t.entries.iter().enumerate().skip(1) {
                let n = i - 1;
                if e.string.ends_with(".bsp") || e.string.starts_with('*') {
                    crate::conln!("{:4}: Flags:0x00000003 {}", n, e.string);
                } else {
                    crate::conln!("{:4}: Flags:0x00000011 RefCount: 1 {}", n, e.string);
                }
            }
        }
    }

    fn cmd_memory(&mut self, cmd: &str) {
        let used = crate::engcmds::process_memory();
        match cmd {
            "star_memory" => crate::conln!("Available: {:.2} MB, Used: {:.2} MB, Free: {:.2} MB", 4096.0f64, used as f64 / 1048576.0, (4096.0 - used as f64 / 1048576.0).max(0.0)),
            "mem_dump" => {
                crate::conln!("Writing memory stats to file memstats.txt");
                let _ = std::fs::write(self.cfg.game_dir.join("memstats.txt"), format!("Total used memory: {used}\n"));
            }
            _ => {
                crate::conln!("Heap Used:");
                crate::conln!(" {:.2} MB ({} bytes)", used as f64 / 1048576.0, used);
                crate::conln!("");
                crate::conln!("Video Memory Used:");
                crate::conln!("------------------");
                crate::conln!(" 0.00 MB: total");
                crate::conln!("");
                crate::conln!("Hunk Memory Used:");
                crate::conln!("Total used memory:      {used}");
                crate::conln!("Total committed memory: {used}");
            }
        }
    }

    fn cmd_sv_pure(&mut self, toks: &[String]) {
        if let Some(v) = toks.get(1) {
            self.eng.pure = (cvar::parse_float(v) as i32).clamp(-1, 2);
            crate::conln!("sv_pure value will be changed to {} on the next map change.", self.eng.pure);
            return;
        }
        crate::conln!("--------------------------------------------------------");
        crate::conln!("sv_pure: Only allow client to use certain files.");
        crate::conln!("");
        crate::conln!("  -1 - Do not apply any rules or restrict which files the client may load.");
        crate::conln!("   0 - Apply rules in cfg/pure_server_minimal.txt only.");
        crate::conln!("   1 - Apply rules in cfg/pure_server_full.txt and then cfg/pure_server_whitelist.txt.");
        crate::conln!("   2 - Apply rules in cfg/pure_server_full.txt.");
        crate::conln!("");
        crate::conln!("   See cfg/pure_server_whitelist_example.txt for more details.");
        crate::conln!("");
        crate::conln!("Current sv_pure value is {}.", self.eng.pure);
        crate::conln!("--------------------------------------------------------");
    }

    fn cmd_nav_consistency(&mut self) {
        let dir = self.cfg.game_dir.join("maps");
        let mut maps: Vec<String> = std::fs::read_dir(&dir).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.to_ascii_lowercase().ends_with(".bsp")).collect()).unwrap_or_default();
        maps.sort_by_key(|m| m.to_ascii_uppercase());
        for m in maps {
            let stem = &m[..m.len() - 4];
            let nav = dir.join(format!("{stem}.nav"));
            let bsp_t = std::fs::metadata(dir.join(&m)).and_then(|x| x.modified()).ok();
            match std::fs::metadata(&nav).and_then(|x| x.modified()) {
                Err(_) => crate::conln!("Missing nav file for {m}"),
                Ok(t) => {
                    if bsp_t.is_some_and(|b| b > t) {
                        crate::conln!("The nav file for {m} is out-of-date");
                    } else {
                        crate::conln!("The nav file for {m} is up-to-date");
                    }
                }
            }
        }
    }

    fn cmd_log(&mut self, toks: &[String]) {
        if toks.len() != 2 {
            crate::conln!("Usage:  log < on | off >");
            if self.eng.log_on {
                let mut to = Vec::new();
                if self.cvars.bool("sv_logfile") {
                    to.push("file");
                }
                if self.cvars.bool("sv_logecho") {
                    to.push("console");
                }
                if !self.eng.log_udp.is_empty() {
                    to.push("udp");
                }
                crate::conln!("currently logging to: {}", to.join(", "));
            } else {
                crate::conln!("not currently logging");
            }
            return;
        }
        match toks[1].to_ascii_lowercase().as_str() {
            "on" | "1" => {
                if !self.eng.log_on {
                    crate::conln!("Server logging enabled.");
                    self.log_open();
                }
            }
            "off" | "0" => {
                if self.eng.log_on {
                    self.log_close();
                    crate::conln!("Server logging disabled.");
                }
            }
            _ => crate::conln!("log:  unknown parameter {}, 'on' and 'off' are valid", toks[1]),
        }
    }

    fn cmd_logaddress(&mut self, toks: &[String], add: bool) {
        let name = if add { "logaddress_add" } else { "logaddress_del" };
        let joined: String = toks[1..].join("");
        if joined.is_empty() {
            crate::conln!("Usage:  {name} ip:port");
            return;
        }
        let addr = joined.parse::<SocketAddr>().ok().or_else(|| {
            use std::net::ToSocketAddrs;
            joined.to_socket_addrs().ok().and_then(|mut i| i.next())
        });
        let Some(addr) = addr else {
            crate::conln!("{name}:  unable to resolve {joined}");
            return;
        };
        if add {
            if self.eng.log_udp.contains(&addr) {
                crate::conln!("logaddress_add:  {addr} is already in the list");
            } else {
                self.eng.log_udp.push(addr);
                crate::conln!("logaddress_add:  {addr}");
            }
        } else if self.eng.log_udp.contains(&addr) {
            self.eng.log_udp.retain(|a| *a != addr);
            crate::conln!("logaddress_del:  {addr}");
        } else {
            crate::conln!("logaddress_del:  address {addr} not found in the list");
        }
    }

    pub fn userinfo_pairs(&self, slot: usize) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = match self.clients.get(slot).and_then(|c| c.as_ref()) {
            Some(c) => c.userinfo.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            None => self.game.lock().players.get(slot).and_then(|p| p.as_ref()).map(|p| p.convars.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default(),
        };
        v.sort();
        v
    }

    fn cmd_user(&mut self, toks: &[String]) {
        if toks.len() != 2 {
            crate::conln!("Usage: user <username / userid>");
            return;
        }
        let slot = toks[1].trim_start_matches('#').parse::<i32>().ok().and_then(|u| self.slot_for_userid(u)).or_else(|| self.slot_for_name(&toks[1]));
        let Some(slot) = slot else {
            crate::conln!("User not in server.");
            return;
        };
        let info = self.userinfo_pairs(slot);
        for (k, v) in info {
            crate::conln!("{k:<20} {v}");
        }
    }

    fn cmd_toggle(&mut self, toks: &[String]) {
        if toks.len() < 2 {
            crate::conln!("Usage:  toggle <cvarname> [value1] [value2] [value3]...");
            return;
        }
        let Some(v) = self.cvars.get(&toks[1]) else {
            crate::conln!("toggle failed: unknown cvar \"{}\"", toks[1]);
            return;
        };
        if v.flags & cvar::flags::CHEAT != 0 && !self.cvars.bool("sv_cheats") {
            crate::conln!("Can't use cheat cvar {} in multiplayer, unless the server has sv_cheats set to 1.", v.name);
            return;
        }
        let next = if toks.len() == 2 {
            if cvar::parse_float(&v.value) != 0.0 { "0".to_string() } else { "1".to_string() }
        } else {
            let opts = &toks[2..];
            let cur = opts.iter().position(|o| *o == v.value || cvar::parse_float(o) == cvar::parse_float(&v.value) && !o.is_empty());
            match cur {
                Some(i) => opts[(i + 1) % opts.len()].clone(),
                None => opts[0].clone(),
            }
        };
        self.cvars.set(&v.name, &next);
    }

    fn cmd_bind(&mut self, toks: &[String], verbose: bool) {
        if toks.len() < 2 {
            if verbose {
                crate::conln!("bind <key> [command] : attach a command to a key");
            }
            return;
        }
        let k = toks[1].to_ascii_lowercase();
        if toks.len() == 2 {
            match self.eng.binds.iter().find(|(kk, _)| *kk == k) {
                Some((_, v)) => crate::conln!("\"{}\" = \"{}\"", toks[1], v),
                None => crate::conln!("\"{}\" is not bound", toks[1]),
            }
            return;
        }
        let v = toks[2..].join(" ");
        self.eng.binds.retain(|(kk, _)| *kk != k);
        self.eng.binds.push((k, v));
    }

    fn cmd_rcon(&mut self, rest: &str) {
        let addr_s = self.cvars.string("rcon_address");
        let addr = if addr_s.is_empty() { None } else { addr_s.parse::<SocketAddr>().ok() };
        let Some(addr) = addr else {
            crate::conln!("Socket connection failed (WSAEADDRNOTAVAIL)");
            crate::conln!("Unable to connect to remote server (0.0.0.0:0)");
            return;
        };
        let pw = self.cvars.string("rcon_password");
        let r = (|| -> std::io::Result<String> {
            let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
            s.set_read_timeout(Some(Duration::from_secs(10)))?;
            let send = |s: &mut TcpStream, id: i32, ty: i32, body: &str| -> std::io::Result<()> {
                let mut v = Vec::new();
                v.extend_from_slice(&((body.len() + 10) as i32).to_le_bytes());
                v.extend_from_slice(&id.to_le_bytes());
                v.extend_from_slice(&ty.to_le_bytes());
                v.extend_from_slice(body.as_bytes());
                v.extend_from_slice(&[0, 0]);
                s.write_all(&v)
            };
            let recv = |s: &mut TcpStream| -> std::io::Result<(i32, i32, String)> {
                let mut h = [0u8; 4];
                s.read_exact(&mut h)?;
                let n = i32::from_le_bytes(h).clamp(10, 1 << 20) as usize;
                let mut b = vec![0u8; n];
                s.read_exact(&mut b)?;
                let id = i32::from_le_bytes(b[0..4].try_into().unwrap());
                let ty = i32::from_le_bytes(b[4..8].try_into().unwrap());
                Ok((id, ty, String::from_utf8_lossy(&b[8..n - 2]).into_owned()))
            };
            send(&mut s, 1, 3, &pw)?;
            let mut authed = false;
            for _ in 0..2 {
                let (id, ty, _) = recv(&mut s)?;
                if ty == 2 {
                    authed = id != -1;
                }
            }
            if !authed {
                return Ok("Bad RCON password".to_string());
            }
            send(&mut s, 2, 2, rest)?;
            let (_, _, body) = recv(&mut s)?;
            Ok(body)
        })();
        match r {
            Ok(t) => {
                for l in t.trim_end_matches('\n').split('\n') {
                    crate::conln!("{l}");
                }
            }
            Err(_) => {
                crate::conln!("Socket connection failed");
                crate::conln!("Unable to connect to remote server ({addr})");
            }
        }
    }

    fn cmd_restart(&mut self) {
        let exe = std::env::current_exe();
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Ok(exe) = exe {
            let slots: Vec<usize> = self.clients.iter().flatten().map(|c| c.slot).collect();
            for s in slots {
                if let Some(c) = self.clients.get_mut(s).and_then(|c| c.as_mut()) {
                    c.queue_reliable(&[proto::msg::Msg::StringCmd("retry".to_string())]);
                    let net = self.net.clone();
                    c.transmit(&net, None);
                }
            }
            if std::process::Command::new(exe).args(args).spawn().is_ok() {
                self.quit = true;
            }
        }
    }

    fn cmd_writeconfig(&mut self, toks: &[String]) {
        let name = toks.get(1).cloned().unwrap_or_else(|| "config.cfg".to_string());
        let name = if name.to_ascii_lowercase().ends_with(".cfg") { name } else { format!("{name}.cfg") };
        if name.contains("..") || name.contains(':') || name.starts_with('/') {
            return;
        }
        let mut out = String::from("unbindall\n");
        for (k, v) in &self.eng.binds {
            out.push_str(&format!("bind \"{k}\" \"{v}\"\n"));
        }
        let mut vars = self.cvars.with_flag(cvar::flags::ARCHIVE);
        vars.sort_by_key(|v| v.name.to_ascii_lowercase());
        for v in vars {
            if v.flags & cvar::flags::LUA_SERVER == 0 {
                out.push_str(&format!("{} \"{}\"\n", v.name, v.value));
            }
        }
        let _ = std::fs::write(self.cfg.game_dir.join("cfg").join(&name), out);
    }

    fn cmd_writeconfig_lua(&mut self) {
        self.lua_archive_written = None;
        self.save_lua_archive();
    }
}

impl Server {
    pub fn cmd_lemni_profile(&mut self, arg: &str) {
        let Some(rt) = self.lua.as_ref() else {
            crate::conln!("lemni_profile: Lua is not running.");
            return;
        };
        let f: mlua::Result<mlua::Function> = match rt.lua.named_registry_value::<mlua::Function>("lemni_profile_fn") {
            Ok(f) => Ok(f),
            Err(_) => rt.lua.load(include_str!("profile.lua")).set_name("=lemni_profile").call::<mlua::Function>(()).inspect(|f| {
                let _ = rt.lua.set_named_registry_value("lemni_profile_fn", f.clone());
            }),
        };
        let r = f.and_then(|f| f.call::<(String, bool)>(arg.trim().to_string()));
        match r {
            Ok((text, save)) => {
                for l in text.lines() {
                    crate::conln!("{}", l);
                }
                if save {
                    let path = self.cfg.game_dir.join("data").join("lemni_profile.txt");
                    let _ = std::fs::create_dir_all(self.cfg.game_dir.join("data"));
                    if std::fs::write(&path, text.as_bytes()).is_ok() {
                        crate::conln!("lemni_profile: report written to garrysmod/data/lemni_profile.txt");
                    }
                }
            }
            Err(e) => crate::conln!("lemni_profile: {}", e),
        }
    }

    pub fn cmd_lemni_leakprofile(&mut self, arg: &str) {
        let Some(rt) = self.lua.as_ref() else {
            crate::conln!("lemni_leakprofile: Lua is not running.");
            return;
        };
        let f: mlua::Result<mlua::Function> = match rt.lua.named_registry_value::<mlua::Function>("lemni_leakprofile_fn") {
            Ok(f) => Ok(f),
            Err(_) => rt.lua.load(include_str!("leakprofile.lua")).set_name("=lemni_leakprofile").call::<mlua::Function>(()).inspect(|f| {
                let _ = rt.lua.set_named_registry_value("lemni_leakprofile_fn", f.clone());
            }),
        };
        match f.and_then(|f| f.call::<(String, bool)>(arg.trim().to_string())) {
            Ok((text, save)) => {
                for l in text.lines() {
                    crate::conln!("{}", l);
                }
                if save {
                    let path = self.cfg.game_dir.join("data").join("lemni_leakprofile.txt");
                    let _ = std::fs::create_dir_all(self.cfg.game_dir.join("data"));
                    if std::fs::write(&path, text.as_bytes()).is_ok() {
                        crate::conln!("lemni_leakprofile: report written to garrysmod/data/lemni_leakprofile.txt");
                    }
                }
            }
            Err(e) => crate::conln!("lemni_leakprofile: {}", e),
        }
    }

    pub fn cmd_lemni_netprofile(&mut self, arg: &str) {
        let Some(rt) = self.lua.as_ref() else {
            crate::conln!("lemni_netprofile: Lua is not running.");
            return;
        };
        let a = arg.trim().to_ascii_lowercase();
        if matches!(a.as_str(), "on" | "1" | "start") || (matches!(a.as_str(), "reset") && gmod::NETPROF.load(std::sync::atomic::Ordering::Relaxed)) {
            self.netprof_base = self.clients.iter().flatten().map(|c| (c.slot, c.traffic)).collect();
            self.netprof_t0 = std::time::Instant::now();
        }
        let wall = self.netprof_t0.elapsed().as_secs_f64().max(0.001);
        let mut rows: Vec<(u64, String)> = Vec::new();
        for c in self.clients.iter().flatten() {
            let base = self.netprof_base.get(&c.slot).copied().unwrap_or([0; 4]);
            let d: Vec<u64> = (0..4).map(|i| c.traffic[i].saturating_sub(base[i])).collect();
            let name = self.slot_info(c.slot).map(|(n, _, sid, bot, _)| format!("{} {}", n, if bot { "BOT".to_string() } else { steam::render_steam2(sid) })).unwrap_or_default();
            rows.push((d[0] + d[2], format!("{:>10.1} {:>8.1} {:>8} {:>10.1} {:>8.1} {:>8}  {}", d[0] as f64 / 1024.0, d[0] as f64 / 1024.0 / wall, d[1], d[2] as f64 / 1024.0, d[2] as f64 / 1024.0 / wall, d[3], name)));
        }
        rows.sort_by(|a, b| b.0.cmp(&a.0));
        let mut totals = format!("{:>10} {:>8} {:>8} {:>10} {:>8} {:>8}  {}
", "out KB", "KB/s", "packets", "in KB", "KB/s", "packets", "player");
        for (_, r) in rows {
            totals.push_str(&r);
            totals.push('\n');
        }
        let f: mlua::Result<mlua::Function> = match rt.lua.named_registry_value::<mlua::Function>("lemni_netprofile_fn") {
            Ok(f) => Ok(f),
            Err(_) => rt.lua.load(include_str!("netprofile.lua")).set_name("=lemni_netprofile").call::<mlua::Function>(()).inspect(|f| {
                let _ = rt.lua.set_named_registry_value("lemni_netprofile_fn", f.clone());
            }),
        };
        let r = f.and_then(|f| f.call::<(String, bool, bool)>((arg.trim().to_string(), totals)));
        match r {
            Ok((text, save, on)) => {
                gmod::NETPROF.store(on, std::sync::atomic::Ordering::Relaxed);
                for l in text.lines() {
                    crate::conln!("{}", l);
                }
                if save {
                    let path = self.cfg.game_dir.join("data").join("lemni_netprofile.txt");
                    let _ = std::fs::create_dir_all(self.cfg.game_dir.join("data"));
                    if std::fs::write(&path, text.as_bytes()).is_ok() {
                        crate::conln!("lemni_netprofile: report written to garrysmod/data/lemni_netprofile.txt");
                    }
                }
            }
            Err(e) => crate::conln!("lemni_netprofile: {}", e),
        }
    }

    pub fn cmd_lemni_stringtables(&mut self, arg: &str) {
        let g = self.game.lock();
        let mut it = arg.split_whitespace();
        let name = it.next();
        let filter = it.next().map(|f| f.to_ascii_lowercase());
        match name {
            None => {
                crate::conln!("{:<28} {:>7} {:>7} {:>6} {:>10}", "table", "used", "max", "%", "bytes");
                for t in &g.tables.tables {
                    let max = 1usize << t.max_entries_log2;
                    let bytes: usize = t.entries.iter().map(|e| e.string.len() + 1 + e.userdata.as_ref().map(|u| u.len()).unwrap_or(0)).sum();
                    let pct = t.len() as f64 / max as f64 * 100.0;
                    let warn = if pct >= 90.0 && !matches!(t.name.as_str(), "lightstyles" | "GameRulesCreation" | "server_query_info") { "  <- almost full" } else { "" };
                    crate::conln!("{:<28} {:>7} {:>7} {:>5.1}% {:>10}{}", t.name, t.len(), max, pct, bytes, warn);
                }
                crate::conln!("lemni_stringtables <table> [filter] lists the entries of one table (for example: lemni_stringtables modelprecache weapons).");
            }
            Some(n) => {
                let plain = n.eq_ignore_ascii_case("client_lua_files_plain");
                let Some(t) = (if plain { g.lua_plain.as_ref() } else { g.tables.tables.iter().find(|t| t.name.eq_ignore_ascii_case(n)) }) else {
                    crate::conln!("lemni_stringtables: no table named {}", n);
                    return;
                };
                let mut shown = 0usize;
                for (i, e) in t.entries.iter().enumerate() {
                    if filter.as_ref().is_some_and(|f| !e.string.to_ascii_lowercase().contains(f.as_str())) {
                        continue;
                    }
                    let ud = e.userdata.as_ref().map(|u| format!(" ({} bytes of data {})", u.len(), u.iter().take(8).map(|b| format!("{b:02x}")).collect::<String>())).unwrap_or_default();
                    crate::conln!("{:>5} {}{}", i, e.string, ud);
                    shown += 1;
                }
                crate::conln!("{}: {} of {} entries shown, max {}", t.name, shown, t.len(), 1usize << t.max_entries_log2);
            }
        }
    }

    pub fn cmd_lemni_purge(&mut self) {
        let t0 = std::time::Instant::now();
        let mem0 = process_memory();
        let lua0 = self.lua.as_ref().map(|rt| rt.lua.used_memory()).unwrap_or(0);
        if let Some(rt) = &self.lua {
            let _ = rt.lua.gc_collect();
            let _ = rt.lua.gc_collect();
        }
        let lua1 = self.lua.as_ref().map(|rt| rt.lua.used_memory()).unwrap_or(0);
        let st = self.game.lock().purge();
        self.table_cache.lock().clear();
        crate::server::trim_memory();
        let mem1 = process_memory();
        let mb = |b: u64| b as f64 / 1048576.0;
        crate::conln!("Lemni purge done in {:.0} ms:", t0.elapsed().as_secs_f64() * 1000.0);
        crate::conln!("  Lua memory        {:.1} MB -> {:.1} MB", mb(lua0 as u64), mb(lua1 as u64));
        crate::conln!("  cached models     {} -> {}", st.models.0, st.models.1);
        crate::conln!("  physics shapes    {} -> {}", st.shapes.0, st.shapes.1);
        crate::conln!("  stale entity data {} removed entities cleaned", st.stale);
        crate::conln!("  process memory    {:.1} MB -> {:.1} MB", mb(mem0), mb(mem1));
    }
}

pub fn process_memory() -> u64 {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        unsafe {
            let mut c: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            c.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            if GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) != 0 {
                return c.WorkingSetSize as u64;
            }
        }
        0
    }
    #[cfg(not(windows))]
    {
        std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split_whitespace().nth(1).and_then(|x| x.parse::<u64>().ok())).map(|p| p * 4096).unwrap_or(0)
    }
}

pub fn soundscape_names(vfs: &vfs::Vfs) -> Vec<String> {
    let mut out = Vec::new();
    let Some(man) = vfs.read("scripts/soundscapes_manifest.txt", vfs::PathId::Game) else { return out };
    let man = String::from_utf8_lossy(&man).into_owned();
    let mut files = Vec::new();
    let toks = kv_tokens(&man);
    let mut i = 0;
    while i + 1 < toks.len() {
        if toks[i].eq_ignore_ascii_case("file") {
            files.push(toks[i + 1].clone());
            i += 2;
        } else {
            i += 1;
        }
    }
    for f in files {
        let Some(d) = vfs.read(&f, vfs::PathId::Game) else { continue };
        let text = String::from_utf8_lossy(&d).into_owned();
        let toks = kv_tokens(&text);
        let mut depth = 0;
        let mut prev: Option<String> = None;
        for t in toks {
            match t.as_str() {
                "{" => {
                    if depth == 0 {
                        if let Some(p) = prev.take() {
                            out.push(p);
                        }
                    }
                    depth += 1;
                }
                "}" => depth -= 1,
                _ => {
                    if depth == 0 {
                        prev = Some(t);
                    }
                }
            }
        }
    }
    out
}

fn kv_tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '/' && i + 1 < b.len() && b[i + 1] == '/' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '{' || c == '}' {
            out.push(c.to_string());
            i += 1;
        } else if c == '"' {
            let mut t = String::new();
            i += 1;
            while i < b.len() && b[i] != '"' {
                t.push(b[i]);
                i += 1;
            }
            i += 1;
            out.push(t);
        } else {
            let mut t = String::new();
            while i < b.len() && !b[i].is_whitespace() && b[i] != '{' && b[i] != '}' && b[i] != '"' {
                t.push(b[i]);
                i += 1;
            }
            out.push(t);
        }
    }
    out
}

pub fn host_ip(bound: std::net::IpAddr) -> std::net::IpAddr {
    if !bound.is_unspecified() {
        return bound;
    }
    UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("8.8.8.8:53").and_then(|_| s.local_addr())).map(|a| a.ip()).unwrap_or(bound)
}
