use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static RUNNING: AtomicBool = AtomicBool::new(false);

const HIGH: u8 = 0;
const MEDIUM: u8 = 1;
const LOW: u8 = 2;

const MAX_FILE: u64 = 512 << 20;

const KNOWN_NETS: &[&str] = &[
    "Sandbox_Armdupe",
    "Sandbox_ArmDupe",
    "ULXQUERY2",
    "ULX_QUERY2",
    "Ulib_Message",
    "ULogs_Info",
    "Sbox_darkrp",
    "Sbox_itemstore",
    "Sbox_Message",
    "Sbox_gm_attackofnullday_key",
    "SDPMessage",
    "Fix_Keypads",
    "Remove_Exploiters",
    "noclipcloakaesp_chat_text",
    "_Defqon",
    "_CAC_ReadMemory",
    "nostrip",
    "nocheat",
    "LickMeOut",
    "MoonMan",
    "Im_SOCool",
    "ZimbaBackDoor",
    "ZimbaBackdoor",
    "jesuslebg",
    "zilnix",
    "enablevac",
    "elfamosabackdoormdr",
    "DefqonBackdoor",
    "OdiumBackDoor",
    "SessionBackdoor",
    "memeDoor",
    "DarkRP_AdminWeapons",
    "fellosnake",
    "NoOdium_ReadPing",
    "rcivluz",
    "pjHabrp9EY",
    "_Raze",
    "cucked",
    "NoNerks",
    "jeveuttonrconleul",
    "disablebackdoor",
    "killserver",
    "fuckserver",
    "cvaraccess",
    "rconadmin",
    "oldNetReadData",
    "BackDoor",
    "Backdoor",
    "backdoor",
];

const KNOWN_HOSTS: &[&str] = &["kvac.cz", "gvac.cz", "cipher-panel", "omega-project.cz", "g-backdoor", "backdoor.lua"];

const EXFIL_HOSTS: &[&str] = &["discord.com/api/webhooks", "discordapp.com/api/webhooks", "pastebin.com/raw", "hastebin.com/raw", "paste.ee/r/", "ngrok.io", "ngrok-free", "rentry.co/", "glitch.me"];

const HIDDEN_WORDS: &[&str] = &["RunString", "CompileString", "http", "Fetch", "net.Receive", "rcon", "getfenv", "setfenv", "debug.", "SetUserGroup", "superadmin", "ConsoleCommand", "_G"];

const ASSET_DIRS: &[&str] = &["materials/", "models/", "sound/", "resource/", "particles/", "scenes/", "maps/"];

struct Finding {
    sev: u8,
    rule: String,
    loc: String,
    line: usize,
    snip: String,
}

#[derive(Default)]
struct Scan {
    out: Vec<Finding>,
    files: usize,
    bytes: u64,
    gmas: usize,
    modules: Vec<String>,
}

enum Job {
    File(PathBuf, String, String),
    Gma(PathBuf, String),
}

pub fn start(game_dir: PathBuf, steam_cache: PathBuf) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        crate::conln!("check_backdoors: a scan is already running.");
        return;
    }
    crate::conln!("check_backdoors: scanning addons, workshop content, gamemodes, Lua and content files in the background...");
    let r = std::thread::Builder::new().name("check_backdoors".into()).spawn(move || {
        let t0 = std::time::Instant::now();
        let s = run(&game_dir, &steam_cache);
        report(&s, &game_dir, t0.elapsed().as_secs_f64());
        RUNNING.store(false, Ordering::SeqCst);
    });
    if r.is_err() {
        RUNNING.store(false, Ordering::SeqCst);
        crate::conln!("check_backdoors: could not start the scan thread.");
    }
}

fn run(game: &Path, steam_cache: &Path) -> Scan {
    let mut jobs = Vec::new();
    let mut seen = HashSet::new();
    let addons = game.join("addons");
    if let Ok(rd) = std::fs::read_dir(&addons) {
        let mut list: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        list.sort();
        for p in list {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if p.is_dir() {
                walk(&mut jobs, &mut seen, &p, &format!("addons/{name}"), "", 0);
            } else if name.to_ascii_lowercase().ends_with(".gma") {
                push_gma(&mut jobs, &mut seen, p.clone(), format!("addons/{name}"));
            }
        }
    }
    for d in ["lua", "gamemodes", "data", "cfg", "materials", "models", "sound", "resource", "particles", "scenes", "maps"] {
        let p = game.join(d);
        if p.is_dir() {
            walk(&mut jobs, &mut seen, &p, d, &format!("{d}/"), 0);
        }
    }
    for p in [game.join("cache").join("workshop"), steam_cache.to_path_buf()] {
        if p.is_dir() {
            walk_gmas(&mut jobs, &mut seen, &p, 0);
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let workers = (std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 4) / 2).max(1);
    let parts: Vec<Scan> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..workers)
            .map(|_| {
                sc.spawn(|| {
                    let mut s = Scan::default();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(j) = jobs.get(i) else { break };
                        match j {
                            Job::File(p, label, rel) => {
                                if let Ok(data) = std::fs::read(p) {
                                    scan_file(&mut s, label, rel, &data);
                                }
                            }
                            Job::Gma(p, label) => scan_gma(&mut s, p, label),
                        }
                    }
                    s
                })
            })
            .collect();
        hs.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let mut s = Scan::default();
    for p in parts {
        s.out.extend(p.out);
        s.files += p.files;
        s.bytes += p.bytes;
        s.gmas += p.gmas;
        s.modules.extend(p.modules);
    }
    if let Ok(rd) = std::fs::read_dir(game.join("lua").join("bin")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let l = n.to_ascii_lowercase();
            if l.ends_with(".dll") || l.ends_with(".so") {
                s.modules.push(format!("lua/bin/{n}"));
            }
        }
    }
    s.modules.sort();
    s.modules.dedup();
    s
}

fn push_gma(jobs: &mut Vec<Job>, seen: &mut HashSet<PathBuf>, p: PathBuf, label: String) {
    let canon = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
    if seen.insert(canon) {
        jobs.push(Job::Gma(p, label));
    }
}

fn walk(jobs: &mut Vec<Job>, seen: &mut HashSet<PathBuf>, dir: &Path, label: &str, rel: &str, depth: u32) {
    if depth > 24 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut list: Vec<_> = rd.flatten().collect();
    list.sort_by_key(|e| e.file_name());
    for e in list {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let p = e.path();
        if ft.is_dir() {
            walk(jobs, seen, &p, &format!("{label}/{name}"), &format!("{rel}{name}/"), depth + 1);
        } else if ft.is_file() {
            let l = name.to_ascii_lowercase();
            if l.ends_with(".gma") {
                push_gma(jobs, seen, p, format!("{label}/{name}"));
                continue;
            }
            if (l.ends_with(".dll") || l.ends_with(".so")) && rel.starts_with("lua/bin") {
                continue;
            }
            if e.metadata().map(|m| m.len()).unwrap_or(0) > MAX_FILE {
                continue;
            }
            if rel == "data/" && l == "lemni_backdoor_report.txt" {
                continue;
            }
            jobs.push(Job::File(p, format!("{label}/{name}"), format!("{rel}{name}").to_ascii_lowercase()));
        }
    }
}

fn walk_gmas(jobs: &mut Vec<Job>, seen: &mut HashSet<PathBuf>, dir: &Path, depth: u32) {
    if depth > 6 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut list: Vec<_> = rd.flatten().collect();
    list.sort_by_key(|e| e.file_name());
    for e in list {
        let Ok(ft) = e.file_type() else { continue };
        let p = e.path();
        if ft.is_dir() {
            walk_gmas(jobs, seen, &p, depth + 1);
        } else if ft.is_file() && e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".gma") {
            let id = p.parent().and_then(|d| d.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let stem = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let label = if id.chars().all(|c| c.is_ascii_digit()) && !id.is_empty() { format!("workshop/{id}/{stem}.gma") } else { format!("workshop/{stem}.gma") };
            push_gma(jobs, seen, p, label);
        }
    }
}

fn scan_gma(s: &mut Scan, path: &Path, label: &str) {
    let g = match vfs::Gma::open(path) {
        Ok(g) => g,
        Err(_) => {
            s.out.push(Finding { sev: LOW, rule: "Unreadable or corrupt .gma (could not be checked)".into(), loc: label.into(), line: 0, snip: String::new() });
            return;
        }
    };
    s.gmas += 1;
    let label = if g.name.is_empty() { label.to_string() } else { format!("{label} ({})", clean(g.name.as_bytes(), 60)) };
    for name in &g.order {
        let Some(e) = g.files.get(name) else { continue };
        if e.size > MAX_FILE {
            continue;
        }
        let Some(d) = g.read(name) else { continue };
        scan_file(s, &format!("{label}: {name}"), &name.to_ascii_lowercase(), d);
    }
}

fn scan_file(s: &mut Scan, loc: &str, rel: &str, d: &[u8]) {
    s.files += 1;
    s.bytes += d.len() as u64;
    if rel.ends_with(".lua") {
        if ASSET_DIRS.iter().any(|a| rel.starts_with(a)) {
            s.out.push(Finding { sev: MEDIUM, rule: "Lua file hidden in a content folder".into(), loc: loc.into(), line: 0, snip: String::new() });
        }
        scan_lua(s, loc, d);
        return;
    }
    if rel.ends_with(".dll") || rel.ends_with(".so") || rel.ends_with(".exe") {
        if !rel.starts_with("lua/bin") {
            s.out.push(Finding { sev: MEDIUM, rule: "Native binary outside lua/bin".into(), loc: loc.into(), line: 0, snip: String::new() });
        } else {
            s.modules.push(loc.to_string());
        }
        return;
    }
    let exec = first(d, b"RunString").or_else(|| first(d, b"CompileString"));
    if let Some(at) = exec {
        let lua_like = first(d, b"function").is_some() || first(d, b"http.Fetch").is_some() || first(d, b"net.Receive").is_some() || first(d, b"local ").is_some();
        if lua_like {
            let lines = LineIdx::new(d);
            s.out.push(Finding { sev: HIGH, rule: "Lua code that runs strings hidden in a non-Lua file".into(), loc: loc.into(), line: lines.line(at), snip: lines.snip(d, at) });
        }
    }
}

struct LineIdx(Vec<usize>);

impl LineIdx {
    fn new(d: &[u8]) -> Self {
        let mut v = vec![0usize];
        for (i, &c) in d.iter().enumerate() {
            if c == b'\n' {
                v.push(i + 1);
            }
        }
        LineIdx(v)
    }
    fn line(&self, at: usize) -> usize {
        match self.0.binary_search(&at) {
            Ok(i) => i + 1,
            Err(i) => i,
        }
    }
    fn snip(&self, d: &[u8], at: usize) -> String {
        let l = self.line(at);
        let a = self.0[l - 1];
        let b = self.0.get(l).copied().unwrap_or(d.len());
        let a2 = if at > a + 80 { at - 60 } else { a };
        clean(&d[a2..b.min(a2 + 200)], 160)
    }
}

fn clean(b: &[u8], max: usize) -> String {
    let s = String::from_utf8_lossy(b);
    let mut o = String::new();
    for c in s.chars() {
        if o.chars().count() >= max {
            o.push_str("...");
            break;
        }
        o.push(if c.is_control() { ' ' } else { c });
    }
    o.trim().to_string()
}

fn find_all(d: &[u8], pat: &[u8]) -> Vec<usize> {
    if pat.is_empty() {
        return Vec::new();
    }
    memchr::memmem::find_iter(d, pat).collect()
}

fn first(d: &[u8], pat: &[u8]) -> Option<usize> {
    if pat.is_empty() {
        return None;
    }
    memchr::memmem::find(d, pat)
}

fn has(d: &[u8], pat: &[u8]) -> bool {
    first(d, pat).is_some()
}

fn window(d: &[u8], at: usize, r: usize) -> &[u8] {
    &d[at.saturating_sub(r)..(at + r).min(d.len())]
}

fn ident_start(d: &[u8], at: usize) -> bool {
    at == 0 || !(d[at - 1].is_ascii_alphanumeric() || d[at - 1] == b'_')
}

fn scan_lua(s: &mut Scan, loc: &str, d: &[u8]) {
    let lines = LineIdx::new(d);
    let push = |s: &mut Scan, sev: u8, rule: &str, at: usize| {
        if in_comment(d, at) || s.out.iter().any(|f| f.loc == loc && f.rule == rule) {
            return;
        }
        s.out.push(Finding { sev, rule: rule.into(), loc: loc.into(), line: lines.line(at), snip: lines.snip(d, at) });
    };
    let mut exec = find_all(d, b"RunString");
    exec.extend(find_all(d, b"CompileString"));
    exec.retain(|&a| ident_start(d, a));
    exec.sort_unstable();
    for &at in &exec {
        let w = window(d, at, 800);
        if has(w, b"http.Fetch") || has(w, b"http.Post") || has(w, b"HTTP(") || has(w, b"HTTP (") {
            push(s, HIGH, "Runs code downloaded from the internet (http + RunString/CompileString)", at);
        } else if has(w, b"net.Read") {
            push(s, HIGH, "Runs code received from the network (net.Read* + RunString/CompileString)", at);
        } else if has(w, b"util.Base64Decode") || has(w, b"util.Decompress") {
            push(s, MEDIUM, "Runs decoded or decompressed code (Base64Decode/Decompress + RunString/CompileString)", at);
        } else if has(w, b"file.Read") {
            push(s, MEDIUM, "Runs code read from a file (file.Read + RunString/CompileString)", at);
        } else if has(w, b"string.char") || has(w, b"string.reverse") || has(w, b"\\x") {
            push(s, MEDIUM, "Runs a constructed string (string.char/reverse/escapes + RunString/CompileString)", at);
        }
    }
    let lname = loc.to_ascii_lowercase();
    let client_only = lname.contains("/client/") || lname.rsplit(['/', ' ']).next().is_some_and(|f| f.starts_with("cl_"));
    let mut cons = if client_only { Vec::new() } else { find_all(d, b"RunConsoleCommand") };
    if !client_only {
        cons.extend(find_all(d, b"game.ConsoleCommand"));
    }
    for &at in &cons {
        let w = window(d, at, 300);
        if has(w, b"net.Read") || has(w, b"http.Fetch") {
            push(s, MEDIUM, "Runs console commands taken from the network or the internet", at);
        }
        if has(w, b"sv_allowcslua") {
            push(s, MEDIUM, "Enables sv_allowcslua from Lua", at);
        }
    }
    if let Some(at) = first(d, b"rcon_password") {
        push(s, HIGH, "Reads or changes rcon_password", at);
    }
    if let Some(at) = first(d, b"server.cfg") {
        if has(d, b"file.Read") || has(d, b"file.Open") {
            push(s, HIGH, "Reads cfg/server.cfg (server passwords)", at);
        }
    }
    let mut i = 0usize;
    while i < d.len() {
        let q = d[i];
        if q == b'"' || q == b'\'' {
            let st = i + 1;
            let mut j = st;
            while j < d.len() && j < st + 48 && d[j] != q && d[j] != b'\n' && d[j] != b'\\' {
                j += 1;
            }
            if j < d.len() && d[j] == q && j > st {
                if let Some(n) = KNOWN_NETS.iter().find(|n| n.as_bytes() == &d[st..j]) {
                    push(s, HIGH, &format!("Known backdoor net message \"{n}\""), i);
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    for h in KNOWN_HOSTS {
        if let Some(at) = first(d, h.as_bytes()) {
            push(s, HIGH, &format!("Known backdoor host \"{h}\""), at);
        }
    }
    for h in EXFIL_HOSTS {
        if let Some(at) = first(d, h.as_bytes()) {
            push(s, MEDIUM, &format!("Sends or fetches data with {h}"), at);
        }
    }
    for at in find_all(d, b"SetUserGroup") {
        let arg: Vec<u8> = d[at + 12..(at + 40).min(d.len())].iter().copied().filter(|c| !c.is_ascii_whitespace() && *c != b'(' && *c != b'"' && *c != b'\'').collect();
        if !(arg.starts_with(b"superadmin") || arg.starts_with(b"owner")) {
            continue;
        }
        let w = window(d, at, 400);
        if (has(w, b"superadmin") || has(w, b"\"owner\"") || has(w, b"'owner'")) && (has(w, b"STEAM_0:") || has(w, b"STEAM_1:") || has(w, b"7656119")) {
            push(s, HIGH, "Hard-coded SteamID is given an admin rank", at);
        }
    }
    for at in find_all(d, b"_G[") {
        let rest = &d[at + 3..(at + 40).min(d.len())];
        let t: Vec<u8> = rest.iter().copied().skip_while(|c| c.is_ascii_whitespace()).collect();
        if t.starts_with(b"\"\\") || t.starts_with(b"'\\") || t.starts_with(b"string.char") || t.starts_with(b"string.reverse") || t.starts_with(b"(") {
            push(s, MEDIUM, "Global looked up through an encoded name (_G[...])", at);
        }
    }
    let mut ls = 0usize;
    let mut flagged_obf = false;
    let mut flagged_long = false;
    while ls < d.len() {
        let le = d[ls..].iter().position(|&c| c == b'\n').map(|p| ls + p).unwrap_or(d.len());
        let line = &d[ls..le];
        if !flagged_obf {
            let n = count_escapes(line);
            if n >= 12 {
                let dec = decode_escapes(line);
                if let Some(w) = HIDDEN_WORDS.iter().find(|w| has(&dec, w.as_bytes())) {
                    push(s, HIGH, &format!("Escaped string hides \"{w}\""), ls);
                } else {
                    push(s, MEDIUM, "Heavily escaped strings (obfuscated code)", ls);
                }
                flagged_obf = true;
            }
        }
        if !flagged_long && line.len() >= 5000 {
            let ws = line.iter().filter(|c| c.is_ascii_whitespace()).count();
            if ws * 50 < line.len() {
                push(s, LOW, "Very long packed line (minified or obfuscated code)", ls);
                flagged_long = true;
            }
        }
        ls = le + 1;
    }
    for at in find_all(d, b"string.char(") {
        let rest = &d[at + 12..(at + 4096).min(d.len())];
        let Some(close) = rest.iter().position(|&c| c == b')') else { continue };
        let args = &rest[..close];
        if args.iter().filter(|&&c| c == b',').count() < 15 {
            continue;
        }
        let bytes: Vec<u8> = String::from_utf8_lossy(args).split(',').filter_map(|x| x.trim().parse::<u32>().ok()).filter(|&v| v < 256).map(|v| v as u8).collect();
        if let Some(w) = HIDDEN_WORDS.iter().find(|w| has(&bytes, w.as_bytes())) {
            push(s, HIGH, &format!("string.char(...) hides \"{w}\""), at);
        } else {
            push(s, MEDIUM, "Long string.char(...) sequence (obfuscated code)", at);
        }
    }
}

fn in_comment(d: &[u8], at: usize) -> bool {
    let ls = memchr::memrchr(b'\n', &d[..at]).map(|p| p + 1).unwrap_or(0);
    if memchr::memmem::find(&d[ls..at], b"--").is_some() {
        return true;
    }
    let lo = at.saturating_sub(1 << 16);
    match memchr::memmem::rfind(&d[lo..at], b"--[[") {
        Some(o) => memchr::memmem::find(&d[lo + o + 4..at], b"]]").is_none(),
        None => false,
    }
}

fn count_escapes(l: &[u8]) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i + 1 < l.len() {
        if l[i] == b'\\' {
            let c = l[i + 1];
            if c == b'x' && i + 3 < l.len() && l[i + 2].is_ascii_hexdigit() && l[i + 3].is_ascii_hexdigit() {
                n += 1;
                i += 4;
                continue;
            }
            if c.is_ascii_digit() {
                n += 1;
                i += 2;
                continue;
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    n
}

fn decode_escapes(l: &[u8]) -> Vec<u8> {
    let mut o = Vec::with_capacity(l.len());
    let mut i = 0;
    while i < l.len() {
        if l[i] == b'\\' && i + 1 < l.len() {
            let c = l[i + 1];
            if c == b'x' && i + 3 < l.len() && l[i + 2].is_ascii_hexdigit() && l[i + 3].is_ascii_hexdigit() {
                let h = std::str::from_utf8(&l[i + 2..i + 4]).ok().and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(b'?');
                o.push(h);
                i += 4;
                continue;
            }
            if c.is_ascii_digit() {
                let mut j = i + 1;
                let mut v = 0u32;
                while j < l.len() && j < i + 4 && l[j].is_ascii_digit() {
                    v = v * 10 + (l[j] - b'0') as u32;
                    j += 1;
                }
                o.push(if v < 256 { v as u8 } else { b'?' });
                i = j;
                continue;
            }
        }
        o.push(l[i]);
        i += 1;
    }
    o
}

fn report(s: &Scan, game: &Path, secs: f64) {
    let mut sorted: Vec<&Finding> = s.out.iter().collect();
    sorted.sort_by(|a, b| a.sev.cmp(&b.sev).then_with(|| a.loc.cmp(&b.loc)).then_with(|| a.line.cmp(&b.line)));
    let count = |sev: u8| s.out.iter().filter(|f| f.sev == sev).count();
    let (h, m, l) = (count(HIGH), count(MEDIUM), count(LOW));
    let names = ["HIGH", "MEDIUM", "LOW"];
    let mut txt = String::new();
    let _ = writeln!(txt, "Lemni SRCDS backdoor scan");
    let _ = writeln!(txt, "Scanned {} files ({:.1} MB, {} .gma) in {:.1} s", s.files, s.bytes as f64 / 1048576.0, s.gmas, secs);
    let _ = writeln!(txt, "Findings: {h} high, {m} medium, {l} low");
    let _ = writeln!(txt, "High: very likely malicious or remote control code. Medium: suspicious, review the code. Low: informational.");
    let _ = writeln!(txt, "A finding is a pattern match, not proof: open the file and check what the code does before deleting anything.");
    for (sev, nm) in names.iter().enumerate() {
        let list: Vec<&&Finding> = sorted.iter().filter(|f| f.sev == sev as u8).collect();
        if list.is_empty() {
            continue;
        }
        let _ = writeln!(txt, "\n== {nm} ({}) ==", list.len());
        for f in list {
            if f.line > 0 {
                let _ = writeln!(txt, "[{}] {}:{}", f.rule, f.loc, f.line);
            } else {
                let _ = writeln!(txt, "[{}] {}", f.rule, f.loc);
            }
            if !f.snip.is_empty() {
                let _ = writeln!(txt, "    {}", f.snip);
            }
        }
    }
    if !s.modules.is_empty() {
        let _ = writeln!(txt, "\n== Binary modules (check that you trust each one) ==");
        for m in &s.modules {
            let _ = writeln!(txt, "{m}");
        }
    }
    let dir = game.join("data");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("lemni_backdoor_report.txt");
    let saved = std::fs::write(&path, &txt).is_ok();
    crate::conln!("check_backdoors: scanned {} files ({} .gma) in {:.1} s: {h} high, {m} medium, {l} low.", s.files, s.gmas, secs);
    let mut shown = 0;
    for f in sorted.iter().filter(|f| f.sev <= MEDIUM) {
        if shown >= 40 {
            crate::conln!("  ... {} more in the report", h + m - shown);
            break;
        }
        let at = if f.line > 0 { format!("{}:{}", f.loc, f.line) } else { f.loc.clone() };
        crate::conln!("  {} {} [{}]", names[f.sev as usize], at, f.rule);
        shown += 1;
    }
    if !s.modules.is_empty() {
        crate::conln!("  binary modules: {}", s.modules.join(", "));
    }
    if saved {
        crate::conln!("check_backdoors: full report written to garrysmod/data/lemni_backdoor_report.txt");
    } else {
        crate::conln!("check_backdoors: could not write {}", path.display());
    }
}
