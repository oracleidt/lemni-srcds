use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct Settings {
    pub path: PathBuf,
    pub fast_join: bool,
    pub workshop_auto_download: bool,
    pub auto_restart: bool,
    pub lua_loop_timeout: u64,
    pub crash_quarantine: bool,
    pub p2p: bool,
    pub auto_update: bool,
    pub update_check_minutes: u64,
    pub update_restart_when_empty: bool,
    pub update_url: String,
    pub console_banner: bool,
    pub console_colors: bool,
    pub console_verbose: bool,
    pub console_show_ip: bool,
    pub console_clock: u8,
    pub console_prompt: u8,
    pub perf_report: bool,
    pub trim_memory: bool,
    pub lua_gc_pause: i32,
    pub cpu_cores: Vec<usize>,
    pub smooth_vehicles: bool,
    pub bot_wander: bool,
    pub superadmin_host: bool,
    pub entity_streaming: bool,
    pub entity_streaming_distance: i32,
    pub auto_purge_minutes: i32,
    pub entity_hibernation: bool,
    pub entity_hibernation_distance: i32,
    pub entity_hibernation_interval: f32,
    pub anti_decompress_crash: bool,
    pub anti_esp: bool,
    pub anti_esp_bypass: String,
    pub anti_bhop: bool,
    pub backdoor_guard: i32,
    pub net_ratelimit: i32,
    pub net_ratelimit_bytes: i32,
    pub net_ratelimit_overrides: String,
    pub addon_permissions: i32,
    pub acoustics: bool,
    pub acoustics_range: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            path: PathBuf::from("lemni.ini"),
            fast_join: true,
            workshop_auto_download: true,
            auto_restart: true,
            lua_loop_timeout: 10,
            crash_quarantine: true,
            p2p: false,
            auto_update: true,
            update_check_minutes: 30,
            update_restart_when_empty: true,
            update_url: "https://github.com/oracleidt/cdn-lemni-srcds/raw/HEAD".into(),
            console_banner: true,
            console_colors: true,
            console_verbose: false,
            console_show_ip: false,
            console_clock: 0,
            console_prompt: 0,
            perf_report: false,
            trim_memory: true,
            lua_gc_pause: 130,
            cpu_cores: Vec::new(),
            smooth_vehicles: true,
            bot_wander: true,
            superadmin_host: false,
            entity_streaming: false,
            entity_streaming_distance: 6000,
            auto_purge_minutes: 0,
            entity_hibernation: false,
            entity_hibernation_distance: 4000,
            entity_hibernation_interval: 1.0,
            anti_decompress_crash: true,
            anti_esp: false,
            anti_esp_bypass: "superadmin".into(),
            anti_bhop: false,
            backdoor_guard: 1,
            net_ratelimit: 0,
            net_ratelimit_bytes: 0,
            net_ratelimit_overrides: String::new(),
            addon_permissions: 0,
            acoustics: false,
            acoustics_range: 2000,
        }
    }
}

const TEMPLATE: &str = "; Lemni SRCDS configuration
; Lines starting with ; or # are comments. Restart the server after editing.
; Settings that map to console variables only change their default value,
; so server.cfg and the console can still override them.

[general]
; Faster first join: clientside Lua is sent as a few compressed bundles and
; more data is packed per packet while a player downloads it.
fast_join = true
; Players automatically download the workshop addons the server mounts from
; host_workshop_collection when those addons have models, materials, sounds or maps
; (no resource.AddWorkshop file needed). Lua only addons are skipped.
workshop_auto_download = true
; Anti-crash: restart the server automatically if it crashes or stops unexpectedly.
; Stopping it on purpose (quit, Ctrl+C, panel stop) is not restarted.
auto_restart = true
; Anti-freeze: Lua code (a hook, timer, command...) that runs this many seconds without
; returning, like an infinite loop in an addon, is stopped with a normal Lua error that names
; the file and line, instead of freezing the server. 0 = off.
lua_loop_timeout = 10
; If a hook or timer crashes or freezes the server, it is removed after recovering so it
; cannot take the server down again. The removed ones are listed in data/lemni_quarantine.txt,
; delete a line there to allow that hook or timer again.
crash_quarantine = true
; Peer to peer hosting through Steam (same as the -p2p launch option): players join with
; connect p2p:<server steam id>, printed at startup, without any port forwarding.
; Needs Steam (not sv_lan 1). Normal IP connections keep working.
p2p = false

[updates]
; Download and install new Lemni SRCDS versions automatically.
auto_update = true
; How often a running server checks for a new version, in minutes (0 = only at startup).
check_minutes = 30
; Restart into a downloaded update as soon as the server is empty.
restart_when_empty = true
; Where version.txt, windows.zip and linux.zip are downloaded from.
url = https://github.com/oracleidt/cdn-lemni-srcds/raw/HEAD

[console]
; Show the Lemni SRCDS banner at startup.
banner = true
; Colored console output. Turn off if your host panel shows odd characters.
colors = true
; Show detailed technical logs (performance stats, loading details, connection steps).
; Off keeps the console like a normal server: warnings, errors, Lua output, joins and leaves.
verbose = false
; Show the IP address of players when they connect.
show_ip = false
; Clock used for console timestamps (server local time): auto follows the
; regional settings of the machine, 12 = 12 hour clock with AM/PM, 24 = 24 hour clock.
clock = auto
; Interactive command prompt with line editing and history: auto turns it on in a real
; terminal and off on hosting panels (Pterodactyl and others) whose web console would show
; a stray > after every line. true = always on, false = always off (plain input).
prompt = auto

[gameplay]
; Smoother vehicle handling than stock Source: progressive steering, eased throttle
; and a stability assist that keeps the car following the steering. Off = stock feel.
smooth_vehicles = true
; Bots added with the bot command walk around on their own and turn at walls, like on a stock server.
; Off = they stand still.
bot_wander = true
; Superadmins count as the listen server host: IsListenServerHost() returns true for them
; and the host only options (NPCs menu: Disable Thinking, Ignore Players, Keep Corpses...)
; work for them. Off = stock dedicated server behaviour (nobody is the host).
superadmin_host = false
; Acoustic voice chat: walls, closed doors, windows, terrain and props between two players
; lower how loud they hear each other, and being inside or outside a building counts too.
; Computed in Rust a few times per second; players behind thick walls are not sent at all.
acoustics = false
; Maximum distance in units for acoustic voice calculations.
acoustics_range = 2000

[performance]
; Print a frame time breakdown every 10 seconds (console variable lemni_perf).
perf_report = false
; Give unused memory back to the system every 30 seconds (lemni_trim_memory).
trim_memory = true
; Lua garbage collector pause in percent, 50 to 1000. Lower uses less memory and more CPU (lemni_lua_gc_pause).
lua_gc_pause = 130
; Free unused cached data every N minutes, like the lemni_purge command. 0 = off (lemni_auto_purge).
auto_purge_minutes = 0
; Do not send entities that are farther than entity_streaming_distance from a player.
; Players, their vehicles and map brushes are always sent (lemni_entity_streaming).
entity_streaming = false
entity_streaming_distance = 6000
; Scripted entities farther than entity_hibernation_distance from every player run their
; Lua Think only every entity_hibernation_interval seconds (lemni_entity_hibernation).
entity_hibernation = false
entity_hibernation_distance = 4000
entity_hibernation_interval = 1
; CPU cores reserved for this server, empty = let the system decide.
; The first core is dedicated to the main game thread, the others are used by
; the network and helper threads. Examples: 2   or   2,3   or   4-7
; Useful when several servers share one machine (give each its own cores).
cpu_cores =

[security]
; Protect util.Decompress against decompression bombs (the decompress crash).
anti_decompress_crash = true
; Only send other players to a client when they are actually visible from its eyes,
; so wallhacks and ESP cannot show players behind walls and props.
anti_esp = false
; Usergroups that always see every player even with anti_esp on (staff tools, spectate,
; admin modes). Comma separated, groups that inherit one of them count too.
anti_esp_bypass = superadmin
; Bunny hopping does not build speed: horizontal speed is capped when jumping from the ground.
anti_bhop = false
; Runtime backdoor guard: watches strings that arrive from net messages and HTTP
; bodies and reports when RunString, CompileString, RunStringEx or a console command
; is given one of them (remote code execution). 0 off, 1 log to the console and
; data/lemni_backdoor_guard.txt, 2 log and block the call.
backdoor_guard = 1
; Per player limit of net messages a client may send each second (0 = off).
; Extra messages are dropped before any Lua receiver runs and the console names the player.
net_ratelimit = 0
; Per player limit of net message bytes each second (0 = off).
net_ratelimit_bytes = 0
; Limits for single messages, per player and second, used even when net_ratelimit is 0.
; Example: net_ratelimit_overrides = DarkRP_spawnProp:5, ulx_cmd:10
net_ratelimit_overrides =
; Addon permissions for HTTP and file writes: 0 off, 1 log what every addon does
; (data/lemni_permissions_log.txt), 2 enforce the allowlist in cfg/lemni_permissions.txt.
addon_permissions = 0
";

pub fn parse_cores(v: &str) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for part in v.split([',', ' ', ';']).map(str::trim).filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                if let (Ok(a), Ok(b)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                    if a <= b && b - a < 1024 {
                        out.extend(a..=b);
                    }
                }
            }
            None => {
                if let Ok(n) = part.parse::<usize>() {
                    out.push(n);
                }
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|c| seen.insert(*c));
    out
}

pub fn apply_main_affinity(s: &Settings) -> Option<String> {
    if s.cpu_cores.is_empty() {
        return None;
    }
    let avail: Vec<usize> = core_affinity::get_core_ids().unwrap_or_default().into_iter().map(|c| c.id).collect();
    let usable: Vec<usize> = s.cpu_cores.iter().copied().filter(|c| avail.is_empty() || avail.contains(c)).collect();
    let skipped: Vec<usize> = s.cpu_cores.iter().copied().filter(|c| !usable.contains(c)).collect();
    let Some(&main) = usable.first() else {
        return Some(format!("cpu_cores: none of {:?} are available on this machine, using all cores", s.cpu_cores));
    };
    let ok = core_affinity::set_for_current(core_affinity::CoreId { id: main });
    let rest: Vec<usize> = if usable.len() > 1 { usable[1..].to_vec() } else { vec![main] };
    let _ = SECONDARY.set(rest.clone());
    let mut msg = if ok { format!("Main thread pinned to core {main}, helper threads on {rest:?}") } else { format!("cpu_cores: could not pin the main thread to core {main}") };
    if !skipped.is_empty() {
        msg.push_str(&format!(" (ignored unavailable cores {skipped:?})"));
    }
    Some(msg)
}

static SECONDARY: OnceLock<Vec<usize>> = OnceLock::new();

pub fn pin_helper(n: usize) {
    if let Some(cores) = SECONDARY.get().filter(|c| !c.is_empty()) {
        core_affinity::set_for_current(core_affinity::CoreId { id: cores[n % cores.len()] });
    }
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" | "enabled" => Some(true),
        "0" | "false" | "no" | "off" | "disabled" => Some(false),
        _ => None,
    }
}

impl Settings {
    fn apply(&mut self, section: &str, key: &str, val: &str) {
        let b = parse_bool(val);
        let n = val.trim().parse::<i64>().ok();
        match (section, key) {
            ("general", "fast_join") => self.fast_join = b.unwrap_or(self.fast_join),
            ("general", "workshop_auto_download") => self.workshop_auto_download = b.unwrap_or(self.workshop_auto_download),
            ("general", "auto_restart") => self.auto_restart = b.unwrap_or(self.auto_restart),
            ("general", "lua_loop_timeout") => self.lua_loop_timeout = n.map(|v| v.clamp(0, 3600) as u64).unwrap_or(self.lua_loop_timeout),
            ("general", "crash_quarantine") => self.crash_quarantine = b.unwrap_or(self.crash_quarantine),
            ("general", "p2p") => self.p2p = b.unwrap_or(self.p2p),
            ("updates", "auto_update") => self.auto_update = b.unwrap_or(self.auto_update),
            ("updates", "check_minutes") => self.update_check_minutes = n.map(|v| v.max(0) as u64).unwrap_or(self.update_check_minutes),
            ("updates", "restart_when_empty") => self.update_restart_when_empty = b.unwrap_or(self.update_restart_when_empty),
            ("updates", "url") if !val.trim().is_empty() => self.update_url = val.trim().trim_end_matches('/').to_string(),
            ("console", "banner") => self.console_banner = b.unwrap_or(self.console_banner),
            ("console", "colors") => self.console_colors = b.unwrap_or(self.console_colors),
            ("console", "verbose") => self.console_verbose = b.unwrap_or(self.console_verbose),
            ("console", "show_ip") => self.console_show_ip = b.unwrap_or(self.console_show_ip),
            ("console", "prompt") => {
                self.console_prompt = match val.trim().to_ascii_lowercase().as_str() {
                    "true" | "1" | "on" | "yes" => 1,
                    "false" | "0" | "off" | "no" => 2,
                    _ => 0,
                }
            }
            ("console", "clock") => {
                self.console_clock = match val.trim().to_ascii_lowercase().as_str() {
                    "12" | "12h" => 12,
                    "24" | "24h" => 24,
                    _ => 0,
                }
            }
            ("performance", "perf_report") => self.perf_report = b.unwrap_or(self.perf_report),
            ("performance", "trim_memory") => self.trim_memory = b.unwrap_or(self.trim_memory),
            ("performance", "cpu_cores") => self.cpu_cores = parse_cores(val),
            ("performance", "entity_streaming") => self.entity_streaming = b.unwrap_or(self.entity_streaming),
            ("performance", "entity_streaming_distance") => self.entity_streaming_distance = n.map(|v| v.clamp(256, 100000) as i32).unwrap_or(self.entity_streaming_distance),
            ("performance", "auto_purge_minutes") => self.auto_purge_minutes = n.map(|v| v.clamp(0, 10080) as i32).unwrap_or(self.auto_purge_minutes),
            ("performance", "lua_gc_pause") => self.lua_gc_pause = n.map(|v| if v == 150 || v == 200 { 130 } else { v.clamp(50, 1000) as i32 }).unwrap_or(self.lua_gc_pause),
            ("gameplay", "smooth_vehicles") => self.smooth_vehicles = b.unwrap_or(self.smooth_vehicles),
            ("gameplay", "bot_wander") => self.bot_wander = b.unwrap_or(self.bot_wander),
            ("gameplay", "superadmin_host") => self.superadmin_host = b.unwrap_or(self.superadmin_host),
            ("performance", "entity_hibernation") => self.entity_hibernation = b.unwrap_or(self.entity_hibernation),
            ("performance", "entity_hibernation_distance") => self.entity_hibernation_distance = n.map(|v| v.clamp(256, 100000) as i32).unwrap_or(self.entity_hibernation_distance),
            ("performance", "entity_hibernation_interval") => self.entity_hibernation_interval = val.trim().parse::<f32>().ok().map(|v| v.clamp(0.1, 60.0)).unwrap_or(self.entity_hibernation_interval),
            ("security", "anti_decompress_crash") => self.anti_decompress_crash = b.unwrap_or(self.anti_decompress_crash),
            ("security", "anti_esp") => self.anti_esp = b.unwrap_or(self.anti_esp),
            ("security", "anti_esp_bypass") => self.anti_esp_bypass = val.trim().to_string(),
            ("security", "anti_bhop") => self.anti_bhop = b.unwrap_or(self.anti_bhop),
            ("gameplay", "acoustics") => self.acoustics = b.unwrap_or(self.acoustics),
            ("gameplay", "acoustics_range") => self.acoustics_range = n.map(|v| v.clamp(100, 100000) as i32).unwrap_or(self.acoustics_range),
            ("security", "net_ratelimit") => self.net_ratelimit = n.map(|v| v.clamp(0, 100000) as i32).unwrap_or(self.net_ratelimit),
            ("security", "net_ratelimit_bytes") => self.net_ratelimit_bytes = n.map(|v| v.clamp(0, 1 << 30) as i32).unwrap_or(self.net_ratelimit_bytes),
            ("security", "net_ratelimit_overrides") => self.net_ratelimit_overrides = val.trim().to_string(),
            ("security", "addon_permissions") => self.addon_permissions = n.map(|v| v.clamp(0, 2) as i32).unwrap_or(self.addon_permissions),
            ("security", "backdoor_guard") => self.backdoor_guard = n.map(|v| v.clamp(0, 2) as i32).unwrap_or(self.backdoor_guard),
            _ => {}
        }
    }

    pub fn parse(text: &str, path: PathBuf) -> Self {
        let mut s = Settings { path, ..Settings::default() };
        let mut section = String::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = match v.find(" ;").or_else(|| v.find(" #")) {
                Some(i) => &v[..i],
                None => v,
            };
            s.apply(&section, &k.trim().to_ascii_lowercase(), v.trim());
        }
        s
    }

    pub fn load_or_create(dir: &Path) -> Self {
        let path = dir.join("lemni.ini");
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let cleaned = upgrade_old(&text);
                let changed = cleaned != text;
                let text = cleaned;
                if let Some(merged) = merge_missing(&text) {
                    let _ = std::fs::write(&path, merged);
                } else if changed {
                    let _ = std::fs::write(&path, &text);
                }
                Self::parse(&text, path)
            }
            Err(_) => {
                let _ = std::fs::write(&path, TEMPLATE.replace('\n', if cfg!(windows) { "\r\n" } else { "\n" }));
                Settings { path, ..Settings::default() }
            }
        }
    }
}

fn upgrade_old(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        let key = t.split_once('=').map(|(k, _)| k.trim().to_ascii_lowercase());
        if key.as_deref() == Some("lua_obfuscate") || key.as_deref() == Some("lua_refresh") {
            continue;
        }
        if t.starts_with(';') {
            let l = t.to_ascii_lowercase();
            if l.contains("lua obfuscation")
                || l.starts_with("; 2 also rename locals")
                || l.starts_with("; scramble file names")
                || l.starts_with("; lua auto refresh:")
                || l.starts_with("; as soon as you save them.")
                || l.starts_with("; -luarefresh / -disableluarefresh")
            {
                continue;
            }
        }
        out.push_str(line);
    }
    out
}

fn ini_key(line: &str) -> Option<String> {
    let l = line.trim();
    if l.is_empty() || l.starts_with(';') || l.starts_with('#') || l.starts_with('[') {
        return None;
    }
    l.split_once('=').map(|(k, _)| k.trim().to_ascii_lowercase())
}

fn ini_section(line: &str) -> Option<String> {
    let l = line.trim();
    (l.starts_with('[') && l.ends_with(']')).then(|| l[1..l.len() - 1].trim().to_ascii_lowercase())
}

fn template_blocks() -> Vec<(String, Vec<(String, Vec<String>)>)> {
    let mut out: Vec<(String, Vec<(String, Vec<String>)>)> = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    for line in TEMPLATE.lines() {
        if let Some(sec) = ini_section(line) {
            out.push((sec, Vec::new()));
            pending.clear();
        } else if let Some(k) = ini_key(line) {
            pending.push(line.to_string());
            if let Some(last) = out.last_mut() {
                last.1.push((k, std::mem::take(&mut pending)));
            }
        } else if line.trim().starts_with(';') {
            pending.push(line.to_string());
        } else {
            pending.clear();
        }
    }
    out
}

pub fn merge_missing(text: &str) -> Option<String> {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = text.lines().collect();
    let mut have: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    let mut sections: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut cur = String::new();
    for l in &lines {
        if let Some(s) = ini_section(l) {
            sections.insert(s.clone());
            cur = s;
        } else if let Some(k) = ini_key(l) {
            have.insert((cur.clone(), k));
        }
    }
    let blocks = template_blocks();
    let missing = |sec: &str| -> Vec<String> {
        blocks
            .iter()
            .filter(|(s, _)| s == sec)
            .flat_map(|(_, ks)| ks.iter().filter(|(k, _)| !have.contains(&(sec.to_string(), k.clone()))).flat_map(|(_, b)| b.clone()))
            .collect()
    };
    let mut out: Vec<String> = Vec::new();
    let mut changed = false;
    let mut cur = String::new();
    let flush = |out: &mut Vec<String>, sec: &str, changed: &mut bool| {
        let add = missing(sec);
        if add.is_empty() {
            return;
        }
        let mut tail = 0;
        while out.last().is_some_and(|l| l.trim().is_empty()) {
            out.pop();
            tail += 1;
        }
        out.extend(add);
        out.extend(std::iter::repeat_n(String::new(), tail));
        *changed = true;
    };
    for l in &lines {
        if let Some(s) = ini_section(l) {
            flush(&mut out, &cur, &mut changed);
            cur = s;
        }
        out.push(l.to_string());
    }
    flush(&mut out, &cur, &mut changed);
    for (sec, _) in &blocks {
        if !sections.contains(sec) {
            let add = missing(sec);
            if !add.is_empty() {
                if out.last().is_some_and(|l| !l.trim().is_empty()) {
                    out.push(String::new());
                }
                out.push(format!("[{sec}]"));
                out.extend(add);
                changed = true;
            }
        }
    }
    if !changed {
        return None;
    }
    let mut s = out.join(nl);
    s.push_str(nl);
    Some(s)
}

static SETTINGS: OnceLock<Settings> = OnceLock::new();

pub fn init(s: Settings) -> &'static Settings {
    SETTINGS.get_or_init(|| s)
}

pub fn get() -> &'static Settings {
    SETTINGS.get_or_init(Settings::default)
}

pub fn root_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("lemni.ini").exists() {
        return cwd;
    }
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
    if let Some(d) = exe_dir.filter(|d| d.join("lemni.ini").exists()) {
        return d;
    }
    cwd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_round_trips_to_defaults() {
        let s = Settings::parse(TEMPLATE, PathBuf::from("x"));
        let d = Settings::default();
        assert_eq!(s.fast_join, d.fast_join);
        assert_eq!(s.auto_update, d.auto_update);
        assert_eq!(s.update_url, d.update_url);
        assert_eq!(s.lua_gc_pause, d.lua_gc_pause);
        assert!(!TEMPLATE.contains('\u{2014}'));
    }

    #[test]
    fn merges_missing_keys() {
        assert!(merge_missing(TEMPLATE).is_none());
        let old = TEMPLATE.replace("; Show the IP address of players when they connect.\nshow_ip = false\n", "").replace("colors = true", "colors = false");
        let m = merge_missing(&old).expect("merged");
        assert!(m.contains("show_ip = false"));
        assert!(m.contains("colors = false"));
        let s = Settings::parse(&m, PathBuf::from("x"));
        assert!(!s.console_show_ip && !s.console_colors);
        let i = m.find("show_ip").unwrap();
        assert!(m[..i].rfind("[console]").unwrap() > m[..i].rfind("[general]").unwrap());
        assert!(merge_missing(&m).is_none());
        let partial = merge_missing("[general]\nfast_join = false\n").expect("merged");
        assert!(partial.contains("[updates]") && partial.contains("fast_join = false"));
        assert_eq!(partial.matches("fast_join").count(), 1);
    }

    #[test]
    fn parses_overrides() {
        let s = Settings::parse("[general]\nfast_join=off ; comment\n[updates]\ncheck_minutes = 5\n", PathBuf::from("x"));
        assert!(!s.fast_join);
        assert_eq!(parse_cores("2"), vec![2]);
        assert_eq!(parse_cores("2,3"), vec![2, 3]);
        assert_eq!(parse_cores(" 4-7 "), vec![4, 5, 6, 7]);
        assert_eq!(parse_cores("1, 1, 3-2, x"), vec![1]);
        assert!(parse_cores("").is_empty());
        assert_eq!(s.update_check_minutes, 5);
    }
}
