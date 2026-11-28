use std::sync::Arc;

fn main() {
    let base = std::env::args().nth(1).expect("garrysmod dir");
    let gm = std::env::args().nth(2).unwrap_or_else(|| "sandbox".into());
    let t = std::time::Instant::now();
    let vfs = Arc::new(vfs::Vfs::new());
    vfs::GameLayout { base: base.clone().into() }.mount_standard(&vfs);
    if let Ok(extra) = std::env::var("LEMNI_EXTRA_ADDONS") {
        fn walk(p: &std::path::Path, depth: u32, out: &mut Vec<std::path::PathBuf>) {
            if p.join("lua").is_dir() {
                out.push(p.to_path_buf());
                return;
            }
            if depth == 0 {
                return;
            }
            let mut subs: Vec<std::path::PathBuf> = std::fs::read_dir(p).map(|rd| rd.flatten().map(|e| e.path()).filter(|x| x.is_dir()).collect()).unwrap_or_default();
            subs.sort();
            for s in subs {
                walk(&s, depth - 1, out);
            }
        }
        let mut dirs = Vec::new();
        for root in extra.split(';').filter(|s| !s.is_empty()) {
            walk(std::path::Path::new(root), 4, &mut dirs);
        }
        for d in dirs {
            let name = d.display().to_string();
            if vfs.mount_dir(&name, vfs::Tag::Addon, &d).is_ok() {
                eprintln!("extra addon {name}");
            }
        }
    }
    let cvars = cvar::Registry::new();
    cvars.register("gamemode", &gm, 0, "");
    cvars.register("hostname", "boot test", 0, "");
    let out: gmod::Output = Arc::new(|s: &str| print!("{s}"));
    eprintln!("mounted in {:?}", t.elapsed());
    let rt = gmod::Runtime::new(vfs, cvars, out, std::path::PathBuf::from(&base).join("data")).expect("runtime");
    if std::env::var("LEMNI_WATCHDOG").is_ok() {
        rt.lua.load("jit.off() local n = 0 debug.sethook(function() n = n + 1 if n % 20 == 0 then print('WATCHDOG ' .. debug.traceback()) end end, '', 10000000)").exec().unwrap();
    }
    if std::env::var("LEMNI_CALLTRACE").is_ok() {
        rt.lua.load("jit.off() debug.sethook(function(ev) local i = debug.getinfo(2, 'Sn') if i then print(ev .. ' ' .. tostring(i.name) .. ' ' .. i.short_src .. ':' .. tostring(i.linedefined)) end end, 'cr')").exec().unwrap();
    }
    eprintln!("runtime created in {:?}", t.elapsed());
    let ok = rt.boot_server(&gm);
    let (errors, cs) = {
        let sh = rt.shared.lock();
        (sh.errors, sh.cs_files.len())
    };
    println!("\n=== boot {} in {:?}, errors {}, cs files {}", if ok { "ok" } else { "FAILED" }, t.elapsed(), errors, cs);
    eprintln!("ticking");
    let sleep_ms: u64 = std::env::var("LEMNI_TICK_SLEEP_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for i in 0..200 {
        if sleep_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(sleep_ms));
        }
        if i % 50 == 0 { eprintln!("tick {i}"); }
        let now = rt.shared.lock().curtime;
        rt.think(now + 0.015, 0.015);
        rt.hook_call("Think", ());
        rt.hook_call("Tick", ());
    }
    let rep = rt.unimplemented_report();
    println!("=== {} distinct unimplemented API functions called", rep.len());
    let lim: usize = std::env::var("LEMNI_REPORT_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
    for (n, c) in rep.iter().take(lim) {
        println!("  {c:>6}  {n}");
    }
}
