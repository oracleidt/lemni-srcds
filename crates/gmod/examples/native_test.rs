use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;

fn main() {
    let exe = std::env::current_exe().expect("exe");
    let default_dll = exe.parent().and_then(|p| p.parent()).map(|p| p.join("gmsv_gmrstest_win64.dll")).unwrap_or_default();
    let dll = std::env::args().nth(1).filter(|s| !s.is_empty()).map(PathBuf::from).unwrap_or(default_dll);
    let base = std::env::args().nth(2).map(PathBuf::from);
    let root = std::env::var_os("LEMNI_NATIVE_TEST_DIR").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("lemni_native_test"));
    let game = root.join("garrysmod");
    let bin = game.join("lua").join("bin");
    std::fs::create_dir_all(&bin).expect("create test game dir");
    std::fs::copy(&dll, bin.join("gmsv_gmrstest_win64.dll")).unwrap_or_else(|e| panic!("copy {}: {e}", dll.display()));

    let vfs = Arc::new(vfs::Vfs::new());
    vfs.mount_dir("native_test", vfs::Tag::Base, &game).expect("mount");
    if let Some(b) = &base {
        vfs::GameLayout { base: b.clone() }.mount_standard(&vfs);
    }
    let cvars = cvar::Registry::new();
    cvars.register("gamemode", "sandbox", 0, "");
    cvars.register("hostname", "native test", 0, "");
    let log = Arc::new(Mutex::new(String::new()));
    let sink = log.clone();
    let out: gmod::Output = Arc::new(move |s: &str| {
        print!("{s}");
        sink.lock().push_str(s);
    });
    if let Ok(spec) = std::env::var("LEMNI_NATIVE_TEST_REQUIRE") {
        let (name, path) = spec.split_once('=').expect("LEMNI_NATIVE_TEST_REQUIRE=name=path");
        std::fs::copy(path, bin.join(format!("gmsv_{name}_win64.dll"))).expect("copy module");
        let rt = gmod::Runtime::new(vfs.clone(), cvars.clone(), out.clone(), root.join("data")).expect("runtime");
        if base.is_some() && !rt.boot_server("sandbox") {
            std::process::exit(2);
        }
        let code = format!(
            "local before = {{}} for k in pairs(_G) do before[k] = true end local ok, r = pcall(require, '{name}') print('REQUIRE', ok, r) for k, v in pairs(_G) do if not before[k] then print('NEW GLOBAL', k, type(v)) if type(v) == 'table' then for kk, vv in pairs(v) do print('  ', kk, type(vv)) end end end end"
        );
        if let Err(e) = rt.lua.load(code).exec() {
            rt.report_error(&e);
        }
        drop(rt);
        println!("=== require test done");
        return;
    }
    let rounds: usize = std::env::var("LEMNI_NATIVE_TEST_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
    let src = include_str!("../../../tools/testmodule/test.lua");
    let mut bad = false;
    for round in 0..rounds {
        let rt = gmod::Runtime::new(vfs.clone(), cvars.clone(), out.clone(), root.join("data")).expect("runtime");
        if base.is_some() && !rt.boot_server("sandbox") {
            eprintln!("boot failed");
            std::process::exit(2);
        }
        let failed: i64 = match rt.compile("test_native.lua", src.as_bytes()).and_then(|f| f.call::<i64>(())) {
            Ok(n) => n,
            Err(e) => {
                rt.report_error(&e);
                1
            }
        };
        for m in gmod::native::loaded_modules(&rt.lua) {
            println!("round {round}: loaded native module: {m}");
        }
        let before = log.lock().len();
        drop(rt);
        let text = log.lock()[before..].to_string();
        let close_line = text.lines().find(|l| l.starts_with("gmrstest closed after")).map(str::to_string);
        let close_ok = close_line.as_deref().is_some_and(|l| l.contains("luabase ok, 1.50   2.5|ab  |007|ff"));
        println!("round {round}: gmod13_close line: {close_line:?} -> {}", if close_ok { "ok" } else { "BAD" });
        bad |= failed != 0 || !close_ok;
    }
    if bad {
        println!("=== native test FAILED");
        std::process::exit(1);
    }
    println!("=== native test passed");
}
