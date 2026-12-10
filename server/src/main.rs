mod banner;
mod bdlex;
mod netguard;
mod acoustics;
mod voicefx;
mod napi_host;
mod lineedit;
mod crashlog;
mod luawatch;
mod config;
mod matsys;
mod settings;
mod updater;
mod watchdog;
mod sampler;
mod content;
mod console;
mod rcon;
mod bans;
mod admin;
mod stockcmds;
mod engcmds;
mod gameevents;
mod luabundle;
mod clrefresh;
mod sentence;
mod hitbox;
mod fixture;
mod game;
mod mapents;
mod luasend;
mod mapio;
mod mapsim;
mod navblock;
mod mapsim_engine;
mod weapons;
mod trace;
mod anim;
mod lagcomp;
mod pvs;
mod voice;
mod staticprops;
mod sound;
mod phys;
mod pvphys;
mod ragdoll;
mod vehicle;
mod dispcol;
mod nextbot;
mod nbloco;
mod ainet;
mod session;
mod userinfo;
mod net;
mod query;
mod server;
mod steam;
mod workshop;
mod backdoor;
mod esp;

use anyhow::{Context, Result};
use parking_lot::RwLock;
use std::io::BufRead;
use std::net::SocketAddr;
use std::sync::Arc;

#[allow(deprecated)]
pub fn set_ftz_daz() {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
        _mm_setcsr(_mm_getcsr() | 0x8040);
    }
}

#[cfg(not(any(feature = "memprof", feature = "sysalloc")))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "memprof")]
mod memprof;
#[cfg(feature = "memprof")]
#[global_allocator]
static GLOBAL: memprof::Prof = memprof::Prof;

#[cfg(not(feature = "sysalloc"))]
extern "C" {
    fn mi_option_set(option: i32, value: std::ffi::c_long);
}

#[cfg(windows)]
fn enable_vt() {
    use windows_sys::Win32::System::Console::{GetConsoleMode, GetStdHandle, SetConsoleMode, ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_OUTPUT_HANDLE};
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(h, &mut mode) != 0 {
            SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
    }
}

#[cfg(not(windows))]
fn enable_vt() {}

fn main() -> Result<()> {
    #[cfg(not(feature = "sysalloc"))]
    if std::env::var_os("MIMALLOC_PURGE_DELAY").is_none() {
        unsafe { mi_option_set(15, 0) };
    }
    set_ftz_daz();
    #[cfg(feature = "memprof")]
    memprof::start();
    let lemni = settings::init(settings::Settings::load_or_create(&settings::root_dir()));
    physics::vehicle::set_smooth(lemni.smooth_vehicles);
    watchdog::run_if_enabled(lemni.auto_restart);
    watchdog::child_setup();
    crashlog::install();
    luawatch::install_panic_hook();
    let native_alias = gmod::native::preload_aliases();
    sampler::start();
    enable_vt();
    banner::set_color(lemni.console_colors);
    console::set_clock(lemni.console_clock);
    lineedit::set_mode(lemni.console_prompt);
    if lemni.console_banner {
        banner::print(lemni);
    }
    updater::pending_staged_at_startup(lemni);
    updater::startup_check(lemni);
    if std::env::var_os("LEMNI_GCPAUSE").is_none() {
        std::env::set_var("LEMNI_GCPAUSE", lemni.lua_gc_pause.to_string());
    }
    console::start_writer();
    tracing_subscriber::fmt()
        .with_writer(|| console::QueueWriter)
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            if lemni.console_verbose {
                "info".into()
            } else {
                "warn,lemni::steam=info,lemni::workshop=info,lemni::updater=info".into()
            }
        }))
        .with_ansi(false)
        .event_format(console::LogFmt)
        .init();
    if let Err(e) = native_alias {
        tracing::warn!("binary modules that look up lua_shared by path may fail: {e}");
    }
    tracing::info!("Lemni SRCDS {} build {} (built {})", updater::VERSION, env!("LEMNI_GIT"), env!("LEMNI_BUILD_TIME"));
    gmod::native::api::set_version(updater::VERSION);
    if let Some(msg) = settings::apply_main_affinity(lemni) {
        tracing::info!("{msg}");
    }
    if std::env::var_os("RAYON_NUM_THREADS").is_none() {
        let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 4);
        let _ = rayon::ThreadPoolBuilder::new().num_threads(n).start_handler(|i| settings::pin_helper(i + 1)).build_global();
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cfg = config::parse(&args);
    if lemni.p2p {
        cfg.p2p = true;
    }
    content::resolve(&mut cfg)?;
    content::ensure_steam_libs(&cfg);
    let cvars = cvar::Registry::new();
    stockcmds::install_stock_overrides(&cvars);
    server::register_core_cvars(&cvars, &cfg);
    steam::register(&cvars);
    workshop::register(&cvars);
    stockcmds::register_stock_cvars(&cvars);
    cvars.register("hostport", &cfg.port.to_string(), 0, "Host game server port");
    cvars.register("ip", &cfg.ip.to_string(), 0, "Overrides IP for multihomed hosts");
    cvars.set("hostport", &cfg.port.to_string());
    luasend::register_cvars(&cvars);
    cvars.set("sv_lua_bundle", if lemni.fast_join { "1" } else { "0" });
    cvars.set("lemni_bot_wander", if lemni.bot_wander { "1" } else { "0" });
    cvars.set("lemni_superadmin_host", if lemni.superadmin_host { "1" } else { "0" });
    cvars.set("lemni_entity_streaming", if lemni.entity_streaming { "1" } else { "0" });
    cvars.set("lemni_entity_streaming_distance", &lemni.entity_streaming_distance.to_string());
    cvars.set("lemni_auto_purge", &lemni.auto_purge_minutes.to_string());
    cvars.set("lemni_trim_memory", if lemni.trim_memory { "1" } else { "0" });
    cvars.set("lemni_lua_gc_pause", &lemni.lua_gc_pause.to_string());
    cvars.set("sv_lua_send_fragments", if lemni.fast_join { "16" } else { "0" });
    cvars.set("lemni_entity_hibernation", if lemni.entity_hibernation { "1" } else { "0" });
    cvars.set("lemni_entity_hibernation_distance", &lemni.entity_hibernation_distance.to_string());
    cvars.set("lemni_entity_hibernation_interval", &lemni.entity_hibernation_interval.to_string());
    cvars.set("anti_decompress_crash", if lemni.anti_decompress_crash { "1" } else { "0" });
    cvars.set("anti_esp", if lemni.anti_esp { "1" } else { "0" });
    cvars.set("anti_esp_bypass", &lemni.anti_esp_bypass);
    cvars.set("lemni_workshop_auto_download", if lemni.workshop_auto_download { "1" } else { "0" });
    cvars.set("anti_bhop", if lemni.anti_bhop { "1" } else { "0" });
    cvars.set("backdoor_guard", &lemni.backdoor_guard.to_string());
    cvars.set("net_ratelimit", &lemni.net_ratelimit.to_string());
    cvars.set("net_ratelimit_bytes", &lemni.net_ratelimit_bytes.to_string());
    cvars.set("net_ratelimit_overrides", &lemni.net_ratelimit_overrides);
    cvars.set("addon_permissions", &lemni.addon_permissions.to_string());
    cvars.set("lemni_acoustics", if lemni.acoustics { "1" } else { "0" });
    cvars.set("lemni_acoustics_range", &lemni.acoustics_range.to_string());
    if lemni.perf_report {
        cvars.set("lemni_perf", "1");
    }
    let query = Arc::new(RwLock::new(query::QueryState::default()));
    let addr = SocketAddr::new(cfg.ip, cfg.port);
    let sock = net::bind(addr).with_context(|| format!("binding {addr}"))?;
    if let std::net::IpAddr::V4(v4) = engcmds::host_ip(cfg.ip) {
        let n = u32::from(v4) as i32;
        cvars.register("hostip", &n.to_string(), 0, "Host game server ip");
        cvars.set("hostip", &n.to_string());
    }
    let (handle, inbound) = net::spawn(sock, query.clone());
    let (console_tx, console_rx) = crossbeam_channel::unbounded();
    std::thread::Builder::new()
        .name("console".into())
        .spawn(move || {
            if lineedit::interactive() && lineedit::run(console_tx.clone()) {
                return;
            }
            let stdin = std::io::stdin();
            for line in stdin.lock().lines().map_while(Result::ok) {
                if console_tx.send(line).is_err() {
                    break;
                }
            }
        })
        .unwrap();
    tracing::info!("Lemni SRCDS {} listening on {}", updater::VERSION, handle.local_addr());
    let cmds = cfg.console_commands.clone();
    let data_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .filter(|d| d.join("sendtables.json").exists())
        .unwrap_or_else(|| std::path::PathBuf::from("data"));
    let tables_json = std::fs::read_to_string(data_dir.join("sendtables.json")).unwrap_or_else(|_| include_str!("../../data/sendtables.json").to_string());
    let tables = Arc::new(sendtable::Registry::load_json(&tables_json).context("sendtables.json")?);
    tracing::info!("loaded {} server classes, sendtable crc {:08x}", tables.classes.len(), tables.crc());
    luawatch::configure(lemni.lua_loop_timeout, lemni.crash_quarantine, cfg.game_dir.join("data"));
    let vfs = Arc::new(vfs::Vfs::new());
    let t = std::time::Instant::now();
    let mounted = vfs::GameLayout { base: cfg.game_dir.clone() }.mount_standard(&vfs);
    tracing::info!("mounted {} content sources in {:?}", mounted.len(), t.elapsed());
    let rcon_addr = SocketAddr::new(cfg.ip, cfg.port);
    let mut srv = server::Server::new(cfg, cvars, handle, inbound, query, console_rx, tables, vfs);
    napi_host::install(srv.game.clone(), srv.cfg.max_players as usize);
    match rcon::spawn(rcon_addr, srv.cvars.clone()) {
        Ok(rx) => srv.rcon_rx = Some(rx),
        Err(e) => tracing::warn!("rcon listener failed on {rcon_addr}: {e}"),
    }
    let fx_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("signon_fixture.bin")))
        .filter(|p| p.exists())
        .unwrap_or_else(|| std::path::PathBuf::from("data/signon_fixture.bin"));
    let fx = if fx_path.exists() { fixture::SignonFixture::load(&fx_path) } else { fixture::SignonFixture::from_bytes(include_bytes!("../../data/signon_fixture.bin")) };
    match fx {
        Ok(f) => {
            tracing::info!("loaded signon fixture ({} blocks)", f.blocks.len());
            srv.fixture = Some(f);
            srv.load_fixture_tables();
            srv.load_player_template();
            srv.load_event_table();
        }
        Err(e) => tracing::warn!("no signon fixture: {e}"),
    }
    stockcmds::apply_engine_startup(&mut srv);
    let server_cfg = srv.cfg.game_dir.join("cfg").join("server.cfg");
    if let Ok(text) = std::fs::read_to_string(&server_cfg) {
        tracing::info!("executing {}", server_cfg.display());
        srv.guard_ini(|s| s.exec(&text));
    }
    let is_level_cmd = |c: &String| {
        let first = cvar::tokenize(c).first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
        matches!(first.as_str(), "map" | "changelevel" | "host_workshop_map")
    };
    let (level_cmds, other_cmds): (Vec<String>, Vec<String>) = cmds.into_iter().partition(is_level_cmd);
    for c in other_cmds {
        srv.exec(&c);
    }
    steam::init_now(&mut srv);
    workshop::startup(&mut srv);
    for c in level_cmds {
        srv.exec(&c);
    }
    if srv.map.is_empty() {
        srv.change_level("gm_flatgrass");
    }
    srv.boot_lua();
    if let Ok(text) = std::fs::read_to_string(&server_cfg) {
        srv.guard_ini(|s| s.exec(&text));
    }
    srv.refresh_query();
    updater::spawn_background(lemni);
    srv.run();
    srv.shutdown_lua();
    console::flush_output();
    steam::shutdown();
    let restart = updater::RESTART_FOR_UPDATE.load(std::sync::atomic::Ordering::Relaxed);
    console::flush_output();
    if restart {
        updater::apply_staged_and_relaunch();
    }
    watchdog::exit_now(0);
}

pub fn env_flag(name: &str) -> bool {
    match std::env::var(name) {
        Ok(v) => {
            let v = v.trim().to_ascii_lowercase();
            !(v.is_empty() || v == "0" || v == "false" || v == "no" || v == "off")
        }
        Err(_) => false,
    }
}
