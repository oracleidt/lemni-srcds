pub mod engine;
mod ffiapi;
pub use ffiapi::{set_direct_engine, set_in_world, set_point_contents, userinfo_changed, DirectEngine, InWorldFn, PointContentsFn};
mod fswatch;
pub use libs::game::{CleanupRequest, EventValue, ExtState, PhysEnv, PhysPerformance, PhysSim};
pub use libs::utilx::{decompress, DECOMPRESS_PROTECT};
pub use libs::cvars::set_lua_archive_saved;
pub mod kv;
mod libs;
pub mod native;
mod stubs;

use mlua::{Function, Lua, MultiValue, RegistryKey, Table, Value};
use parking_lot::Mutex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;
use vfs::{PathId, Vfs};

pub type Output = Arc<dyn Fn(&str) + Send + Sync>;

pub static DEFAULT_MAX_PLAYERS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(16);

pub fn set_default_max_players(n: u32) {
    DEFAULT_MAX_PLAYERS.store(n, std::sync::atomic::Ordering::Relaxed);
}

pub struct Shared {
    pub vfs: Arc<Vfs>,
    pub cvars: cvar::Registry,
    pub out: Output,
    pub start: Instant,
    pub curtime: f64,
    pub frametime: f64,
    pub tick_interval: f64,
    pub tick_count: u64,
    pub map: String,
    pub gamemode: String,
    pub max_players: u32,
    pub cs_files: Vec<String>,
    pub cs_set: HashSet<String>,
    pub include_stack: Vec<String>,
    pub checked_include: Option<(usize, bool)>,
    pub loaded_modules: HashSet<String>,
    pub net_strings: Vec<String>,
    pub net_lookup: HashMap<String, u16>,
    pub unimplemented: BTreeMap<String, u64>,
    pub errors: u64,
    pub data_dir: std::path::PathBuf,
    pub console_queue: Vec<String>,
    pub lua_paths: Vec<String>,
    pub included: HashMap<String, Option<std::time::SystemTime>>,
    pub refresh_handled: std::collections::HashSet<String>,
    pub ext: ExtState,
    pub watch: fswatch::Watcher,
    pub watch_n: usize,
    pub unwatched: Vec<String>,
    pub disk_of: HashMap<String, std::path::PathBuf>,
    pub by_disk: HashMap<String, String>,
}

impl Shared {
    pub fn peek_string(&self, name: &str) -> Option<u16> {
        self.net_lookup.get(&name.to_ascii_lowercase()).copied()
    }

    pub fn pool_string(&mut self, name: &str) -> u16 {
        let key = name.to_ascii_lowercase();
        if let Some(&id) = self.net_lookup.get(&key) {
            return id;
        }
        if self.net_strings.len() >= 4096 {
            return 0;
        }
        let id = self.net_strings.len() as u16;
        self.net_strings.push(name.to_string());
        self.net_lookup.insert(key, id);
        id
    }
}

pub struct Timer {
    pub id: Option<String>,
    pub delay: f64,
    pub reps: u32,
    pub done: u32,
    pub next: f64,
    pub paused_left: Option<f64>,
    pub func: Option<RegistryKey>,
    pub order: u64,
}

#[derive(Default)]
pub struct OrderHasher(u64);

impl std::hash::Hasher for OrderHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(8) ^ b as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = v.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

#[derive(Default)]
pub struct TimerStore {
    map: std::collections::HashMap<u64, Timer, std::hash::BuildHasherDefault<OrderHasher>>,
    top: u64,
    ids: HashMap<String, u64>,
    heap: std::collections::BinaryHeap<std::cmp::Reverse<(u64, u64)>>,
}

fn time_key(t: f64) -> u64 {
    let b = t.to_bits();
    if b >> 63 == 0 {
        b | (1 << 63)
    } else {
        !b
    }
}

impl TimerStore {
    fn compact(&mut self) {
        if self.heap.len() > 1024 && self.heap.len() > self.map.len() * 4 {
            let heap = self.map.values().filter(|t| t.paused_left.is_none()).map(|t| std::cmp::Reverse((time_key(t.next), t.order))).collect();
            self.heap = heap;
        }
    }

    pub fn insert(&mut self, t: Timer) -> Option<Timer> {
        self.compact();
        let old = t.id.as_ref().and_then(|id| self.ids.get(id).copied()).and_then(|o| self.map.remove(&o));
        if let Some(id) = &t.id {
            self.ids.insert(id.clone(), t.order);
        }
        if t.paused_left.is_none() {
            self.heap.push(std::cmp::Reverse((time_key(t.next), t.order)));
        }
        self.top = self.top.max(t.order);
        self.map.insert(t.order, t);
        old
    }

    pub fn remove_id(&mut self, id: &str) -> Option<Timer> {
        let o = self.ids.remove(id)?;
        self.map.remove(&o)
    }

    pub fn remove_order(&mut self, order: u64) -> Option<Timer> {
        let t = self.map.remove(&order)?;
        if let Some(id) = &t.id {
            if self.ids.get(id) == Some(&order) {
                self.ids.remove(id);
            }
        }
        Some(t)
    }

    pub fn get_id(&self, id: &str) -> Option<&Timer> {
        self.ids.get(id).and_then(|o| self.map.get(o))
    }

    pub fn get_id_mut(&mut self, id: &str) -> Option<&mut Timer> {
        let o = *self.ids.get(id)?;
        self.map.get_mut(&o)
    }

    pub fn get_order_mut(&mut self, order: u64) -> Option<&mut Timer> {
        self.map.get_mut(&order)
    }

    pub fn schedule(&mut self, order: u64) {
        self.compact();
        if let Some(t) = self.map.get(&order) {
            if t.paused_left.is_none() {
                self.heap.push(std::cmp::Reverse((time_key(t.next), t.order)));
            }
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Timer> {
        let mut v: Vec<&Timer> = self.map.values().collect();
        v.sort_by_key(|t| t.order);
        v.into_iter()
    }

    pub fn max_order(&self) -> Option<u64> {
        if self.map.is_empty() {
            None
        } else {
            Some(self.top)
        }
    }

    pub fn take_due(&mut self, now: f64, floor: Option<u64>, simple: bool) -> Vec<(u64, Option<String>)> {
        let lim = time_key(now);
        let mut out: Vec<(u64, Option<String>)> = Vec::new();
        let mut keep: Vec<(u64, u64)> = Vec::new();
        while let Some(std::cmp::Reverse((k, o))) = self.heap.peek().copied() {
            if k > lim {
                break;
            }
            self.heap.pop();
            let Some(t) = self.map.get(&o) else { continue };
            if t.paused_left.is_some() || time_key(t.next) != k {
                continue;
            }
            if floor.is_some_and(|f| o <= f) || t.id.is_none() != simple {
                keep.push((k, o));
                continue;
            }
            out.push((o, t.id.clone()));
        }
        for (k, o) in keep {
            self.heap.push(std::cmp::Reverse((k, o)));
        }
        out.sort_by_key(|d| d.0);
        out.dedup_by_key(|d| d.0);
        out
    }
}

#[derive(Clone)]
pub struct Ctx {
    pub engine: Arc<Mutex<Box<dyn engine::Engine>>>,
    pub shared: Arc<Mutex<Shared>>,
    pub timers: Arc<Mutex<TimerStore>>,
    pub timer_order: Arc<Mutex<u64>>,
}

pub fn ctx(lua: &Lua) -> mlua::AppDataRef<'_, Ctx> {
    lua.app_data_ref::<Ctx>().expect("lemni ctx")
}

pub fn ctx_owned(lua: &Lua) -> Ctx {
    lua.app_data_ref::<Ctx>().expect("lemni ctx").clone()
}

impl Ctx {
    pub fn print(&self, s: &str) {
        let out = self.shared.lock().out.clone();
        out(s);
    }

    pub fn print_color(&self, rgb: (u8, u8, u8), s: &str) {
        self.print(&colored(rgb, s));
    }

    pub fn print_error(&self, s: &str) {
        self.print_color(ERROR_COLOR, s);
    }

    pub fn report_error(&self, err: &mlua::Error) {
        let msg = format_error(err);
        self.shared.lock().errors += 1;
        self.print_error(&format!("\n{} {msg}\n", error_tag(&msg)));
    }

    pub fn report_error_caller(&self, lua: &Lua, err: &mlua::Error) {
        if let mlua::Error::SyntaxError { message, .. } = err {
            self.shared.lock().errors += 1;
            let st = lua_stack(lua, 1);
            self.print_error(&format!("\n{} {}\n{st}\n", error_tag(&st), message.trim_end()));
            return;
        }
        self.report_error(err);
    }

    pub fn resolve_lua_path(&self, path: &str) -> Option<(String, Vec<u8>)> {
        let sh = self.shared.lock();
        let p = vfs::normalize(path);
        if let Some(cur) = sh.include_stack.last() {
            if let Some(dir) = cur.rfind('/').map(|i| &cur[..i]) {
                let rel = format!("{dir}/{p}");
                if let Some(d) = sh.vfs.read(&rel, PathId::Game).filter(|d| !d.is_empty()) {
                    return Some((rel, d));
                }
            }
        }
        for pre in sh.lua_paths.iter().map(|s| s.as_str()).chain(std::iter::once("")) {
            let full = format!("{pre}{p}");
            if let Some(d) = sh.vfs.read(&full, PathId::Game).filter(|d| !d.is_empty()) {
                return Some((full, d));
            }
        }
        if let Some((root, ldir)) = sh.include_stack.last().and_then(|c| logical_dir(c)) {
            if !ldir.is_empty() {
                for pre in sh.lua_paths.iter().map(|s| s.as_str()).chain(std::iter::once(root.as_str())) {
                    let full = format!("{pre}{ldir}/{p}");
                    if let Some(d) = sh.vfs.read(&full, PathId::Game).filter(|d| !d.is_empty()) {
                        return Some((full, d));
                    }
                }
            }
        }
        None
    }

    pub fn chunk_name(&self, name: &str) -> String {
        let sh = self.shared.lock();
        let Some(disk) = sh.vfs.disk_path(name, PathId::Game) else { return name.to_string() };
        let root = sh.data_dir.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| sh.data_dir.clone());
        let r = root.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        let r = r.trim_end_matches('/');
        let d = disk.to_string_lossy().replace('\\', "/");
        if d.len() > r.len() + 1 && d.to_ascii_lowercase().starts_with(r) && d.as_bytes()[r.len()] == b'/' {
            let rel = &d[r.len() + 1..];
            if rel.starts_with("addons/") {
                return rel.to_ascii_lowercase();
            }
        }
        name.to_string()
    }

    pub fn compile(&self, lua: &Lua, name: &str, src: &[u8]) -> mlua::Result<Function> {
        let text = String::from_utf8_lossy(src);
        let tr = glua::syntax::translate(&text);
        let cn = self.chunk_name(name);
        lua.load(tr.as_ref()).set_name(format!("@{cn}")).set_mode(mlua::ChunkMode::Text).into_function()
    }

    pub fn print_include_missing(&self, lua: &Lua, shown: &str) {
        let shown = shown.replace('/', "\\");
        let internal = (1..6)
            .map_while(|l| lua.inspect_stack(l))
            .map(|d| d.source().source.as_deref().unwrap_or("").to_string())
            .find(|s| s != "=[C]")
            .is_some_and(|s| s.starts_with("=lemni"));
        if internal {
            self.print(&format!("\n[ERROR] Couldn't include file '{shown}' - File not found or is empty (<nowhere>)\n\n"));
            return;
        }
        let at = lua.inspect_stack(1).map(|d| format!("{} (line {})", d.source().source.as_deref().unwrap_or("?"), d.curr_line())).unwrap_or_default();
        let st = lua_stack(lua, 1);
        self.print_error(&format!("\n{} Couldn't include file '{shown}' - File not found or is empty ({at})\n{st}", error_tag(&st)));
    }

    pub fn include(&self, lua: &Lua, path: &str) -> mlua::Result<MultiValue> {
        let Some((full, data)) = self.resolve_lua_path(path) else {
            self.print_include_missing(lua, path);
            return Ok(MultiValue::new());
        };
        if crate::env_flag("LEMNI_TRACE_INCLUDE") {
            eprintln!("include {full}");
        }
        {
            let mut sh = self.shared.lock();
            if !sh.included.contains_key(&full) {
                let dp = sh.vfs.disk_path(&full, PathId::Game).map(|d| if d.is_relative() { std::env::current_dir().map(|c| c.join(&d)).unwrap_or(d) } else { d });
                let mt = dp.as_ref().and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok());
                if let Some(d) = dp {
                    sh.by_disk.insert(fswatch::norm(&d), full.clone());
                    sh.disk_of.insert(full.clone(), d);
                }
                sh.included.insert(full.clone(), mt);
            }
            if !sh.refresh_handled.contains(&full) {
                let rooted = |p: &str| p.starts_with("lua/autorun/") || p.starts_with("lua/entities/") || p.starts_with("lua/weapons/") || (p.starts_with("gamemodes/") && (p.contains("/gamemode/") || p.contains("/entities/")));
                if rooted(&full)
                    || sh.include_stack.iter().any(|p| rooted(p) || sh.refresh_handled.contains(p))
                    || has_refresh_caller(lua, &sh.refresh_handled)
                {
                    sh.refresh_handled.insert(full.clone());
                }
            }
        }
        let f = match self.compile(lua, &full, &data) {
            Ok(f) => f,
            Err(e) => {
                self.mark_include_failed();
                self.report_error_caller(lua, &e);
                return Ok(MultiValue::new());
            }
        };
        self.shared.lock().include_stack.push(full.clone());
        let r = f.call::<MultiValue>(());
        self.shared.lock().include_stack.pop();
        match r {
            Ok(v) => {
                if full.ends_with("includes/extensions/table.lua") {
                    if let Ok(accel) = crate::ienv(lua).get::<mlua::Function>("__lemni_table_accel") {
                        let mut h: u64 = 0xcbf29ce484222325;
                        for &b in data.iter().filter(|&&b| b != 13u8) {
                            h ^= b as u64;
                            h = h.wrapping_mul(0x100000001b3);
                        }
                        let _ = accel.call::<()>(format!("{h:016x}"));
                    }
                }
                if full.ends_with("includes/extensions/string.lua") {
                    if let Ok(accel) = crate::ienv(lua).get::<mlua::Function>("__lemni_string_accel") {
                        let mut h: u64 = 0xcbf29ce484222325;
                        for &b in data.iter().filter(|&&b| b != 13u8) {
                            h ^= b as u64;
                            h = h.wrapping_mul(0x100000001b3);
                        }
                        let _ = accel.call::<()>(format!("{h:016x}"));
                    }
                }
                if full.ends_with("/hook.lua") {
                    if let Ok(accel) = crate::ienv(lua).get::<mlua::Function>("__lemni_hook_accel") {
                        let mut h: u64 = 0xcbf29ce484222325;
                        for &b in data.iter().filter(|&&b| b != 13u8) {
                            h ^= b as u64;
                            h = h.wrapping_mul(0x100000001b3);
                        }
                        let _ = accel.call::<()>((full.as_str(), format!("{h:016x}"), lua.create_string(&data)?));
                    }
                }
                Ok(v)
            }
            Err(e) => {
                self.mark_include_failed();
                self.report_runtime(lua, &e);
                Ok(MultiValue::new())
            }
        }
    }

    fn mark_include_failed(&self) {
        let mut sh = self.shared.lock();
        let depth = sh.include_stack.len();
        if let Some((d, failed)) = sh.checked_include.as_mut() {
            if *d == depth {
                *failed = true;
            }
        }
    }

    pub fn include_checked(&self, lua: &Lua, path: &str) -> bool {
        let prev = {
            let mut sh = self.shared.lock();
            let depth = sh.include_stack.len();
            sh.checked_include.replace((depth, false))
        };
        let _ = self.include(lua, path);
        let mut sh = self.shared.lock();
        let failed = sh.checked_include.map(|c| c.1).unwrap_or(false);
        sh.checked_include = prev;
        !failed
    }

    pub fn report_runtime(&self, lua: &Lua, e: &mlua::Error) {
        self.shared.lock().errors += 1;
        let msg = error_text(e);
        let st = match innermost_traceback(e) {
            Some(tb) => gmod_stack(&tb),
            None => lua_stack(lua, 1),
        };
        self.print_error(&format!("\n{} {}\n{}\n", error_tag(&st), msg, st));
    }

    pub fn add_cs_lua_file(&self, path: Option<String>) -> Result<(), String> {
        let mut sh = self.shared.lock();
        let ok = |sh: &Shared, f: &str| sh.vfs.size(f, PathId::Game).is_some_and(|s| s > 0);
        let full = match path {
            Some(orig) => {
                let p = vfs::normalize(&orig);
                let mut found = None;
                if let Some(cur) = sh.include_stack.last() {
                    if let Some(dir) = cur.rfind('/').map(|i| &cur[..i]) {
                        let rel = format!("{dir}/{p}");
                        if ok(&sh, &rel) {
                            found = Some(rel);
                        }
                    }
                }
                if found.is_none() {
                    for pre in sh.lua_paths.iter() {
                        let f = format!("{pre}{p}");
                        if ok(&sh, &f) {
                            found = Some(f);
                            break;
                        }
                    }
                }
                if found.is_none() {
                    if let Some((root, ldir)) = sh.include_stack.last().and_then(|c| logical_dir(c)) {
                        if !ldir.is_empty() {
                            for pre in sh.lua_paths.iter().map(|s| s.as_str()).chain(std::iter::once(root.as_str())) {
                                let f = format!("{pre}{ldir}/{p}");
                                if ok(&sh, &f) {
                                    found = Some(f);
                                    break;
                                }
                            }
                        }
                    }
                }
                match found {
                    Some(f) => f,
                    None => return Err(orig),
                }
            }
            None => match sh.include_stack.last() {
                Some(c) => c.clone(),
                None => return Ok(()),
            },
        };
        if sh.cs_set.insert(full.clone()) {
            sh.cs_files.push(full);
        }
        Ok(())
    }

    pub fn next_timer_order(&self) -> u64 {
        let mut o = self.timer_order.lock();
        *o += 1;
        *o
    }
}

unsafe extern "C" {
    static mut lj_itern_nyi: i32;
}

pub static CLOCK: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

pub fn set_net_listeners(any: bool) {
    libs::net::set_net_listeners(any);
}

pub fn set_curtime(v: f64) {
    CLOCK[0].store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

fn set_clock(curtime: f64, frametime: f64, ticks: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    CLOCK[0].store(curtime.to_bits(), Relaxed);
    CLOCK[1].store(frametime.to_bits(), Relaxed);
    CLOCK[2].store((ticks as f64).to_bits(), Relaxed);
    CLOCK[3].store(((ffiapi::systime() as f32) as f64).to_bits(), Relaxed);
}

pub struct Runtime {
    pub net: Arc<Mutex<libs::net::NetState>>,
    pub engine: Arc<Mutex<Box<dyn engine::Engine>>>,
    pub lua: Lua,
    pub shared: Arc<Mutex<Shared>>,
    pub timers: Arc<Mutex<TimerStore>>,
    timer_order: Arc<Mutex<u64>>,
    hcall: std::sync::OnceLock<Option<Function>>,
}

impl Runtime {
    pub fn new(vfs: Arc<Vfs>, cvars: cvar::Registry, out: Output, data_dir: std::path::PathBuf) -> mlua::Result<Self> {
        let lua = unsafe { Lua::unsafe_new_with(mlua::StdLib::ALL_SAFE | mlua::StdLib::FFI | mlua::StdLib::JIT | mlua::StdLib::DEBUG, mlua::LuaOptions::default()) };
        {
            let ienv = lua.create_table()?;
            let mt = lua.create_table()?;
            mt.set("__index", lua.globals())?;
            let ni: Function = lua.load("local g = ... return function(t, k, v) if type(k) == 'string' and string.sub(k, 1, 8) == '__lemni_' then rawset(t, k, v) else g[k] = v end end").call(lua.globals())?;
            mt.set("__newindex", ni)?;
            ienv.set_metatable(Some(mt));
            lua.set_named_registry_value("lemni_ienv", ienv)?;
        }
        let shared = Arc::new(Mutex::new(Shared {
            vfs,
            cvars,
            out,
            start: Instant::now(),
            curtime: 0.0,
            frametime: 0.015,
            tick_interval: 0.015,
            tick_count: 0,
            map: String::new(),
            gamemode: "sandbox".into(),
            max_players: DEFAULT_MAX_PLAYERS.load(std::sync::atomic::Ordering::Relaxed),
            cs_files: Vec::new(),
            cs_set: HashSet::new(),
            include_stack: Vec::new(),
            checked_include: None,
            loaded_modules: HashSet::new(),
            net_strings: vec![String::new()],
            net_lookup: HashMap::new(),
            unimplemented: BTreeMap::new(),
            errors: 0,
            data_dir,
            console_queue: Vec::new(),
            included: HashMap::new(),
            refresh_handled: Default::default(),
            watch: Default::default(),
            watch_n: usize::MAX,
            unwatched: Vec::new(),
            disk_of: HashMap::new(),
            by_disk: HashMap::new(),
            lua_paths: vec!["lua/".into(), "gamemodes/".into()],
            ext: ExtState::default(),
        }));
        let engine: Arc<Mutex<Box<dyn engine::Engine>>> = Arc::new(Mutex::new(Box::new(engine::NullEngine)));
        let rt = Self { net: Arc::new(Mutex::new(libs::net::NetState::default())), engine: engine.clone(), lua, shared, timers: Arc::new(Mutex::new(TimerStore::default())), timer_order: Arc::new(Mutex::new(0)), hcall: std::sync::OnceLock::new() };
        ffiapi::bind(&engine);
        rt.lua.set_app_data(Ctx { engine, shared: rt.shared.clone(), timers: rt.timers.clone(), timer_order: rt.timer_order.clone() });
        native::prepare(&rt.lua);
        rt.install()?;
        Ok(rt)
    }

    fn install(&self) -> mlua::Result<()> {
        let lua = &self.lua;
        let g = lua.globals();
        g.set("SERVER", true)?;
        g.set("CLIENT", false)?;
        g.set("_VERSION", "Lua 5.1")?;
        let metas = lua.create_table()?;
        for name in stubs::META_NAMES {
            let t = lua.create_table()?;
            t.set("MetaName", *name)?;
            if let Some(id) = stubs::meta_id(name) {
                t.set("MetaID", id)?;
            }
            metas.set(*name, t)?;
        }
        crate::ienv(&lua).set("__lemni_metas", metas.clone())?;
        libs::base::install(self)?;
        libs::timer::install(self)?;
        libs::file::install(self)?;
        libs::util::install(self)?;
        libs::cvars::install(self)?;
        libs::sql::install(self)?;
        libs::net::install(self, self.net.clone())?;
        let ffi: Value = lua.load("return require('ffi')").eval()?;
        crate::ffiapi::set_start(self.shared.lock().start);
        CLOCK[3].store(((ffiapi::systime() as f32) as f64).to_bits(), std::sync::atomic::Ordering::Relaxed);
        if crate::env_flag("LEMNI_DEVPROF") {
            crate::iload(&lua, "local p = package.preload[\"jit.profile\"] if p then __lemni_jitprofile_early = p(\"jit.profile\") end", "=lemni_jp").exec()?;
        }
        crate::iload(&lua, include_str!("prelude.lua"), "=lemni_prelude").call::<()>((ffi, CLOCK.as_ptr() as usize as f64, crate::ffiapi::rotate_axis as extern "C" fn(*mut f32) as usize as f64, crate::ffiapi::angle_vectors as extern "C" fn(f32, f32, f32, *mut f32) as usize as f64))?;
        let pause: i32 = std::env::var("LEMNI_GCPAUSE").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
        if pause != 200 {
            lua.load(format!("collectgarbage('setpause', {pause})")).exec()?;
        }
        libs::model::install(self)?;
        libs::pose::install(self)?;
        libs::ents::install(self)?;
        libs::game::install(self)?;
        libs::http::install(self)?;
        libs::utilx::install(self)?;
        crate::iload(&lua, include_str!("libs/lib_api.lua"), "=lemni_lib_api").exec()?;
        stubs::install(self, &metas)?;
        crate::iload(&lua, include_str!("libs/argcheck.lua"), "=lemni_argcheck").exec()?;
        crate::iload(&lua, include_str!("libs/hookaccel.lua"), "=lemni_hookaccel").exec()?;
        if !crate::env_flag("LEMNI_NO_METHCHECK") {
            crate::iload(&lua, include_str!("libs/methcheck.lua"), "=lemni_methcheck").exec()?;
            crate::iload(&lua, include_str!("libs/methcheck_ent.lua"), "=lemni_methcheck_ent").exec()?;
        }
        if crate::env_flag("LEMNI_JIT_NOITERN") {
            unsafe { lj_itern_nyi = 1 };
        }
        let extra: String = std::env::var("LEMNI_JITOPT").unwrap_or_default().split_whitespace().map(|o| format!(", \"{o}\"")).collect();
        crate::iload(&lua, &format!("local o = package.loaded[\"jit.opt\"] or (jit and jit.opt) __lemni_jitflush = jit and jit.flush __lemni_jitoff = jit and jit.off __lemni_dgetinfo = debug.getinfo __lemni_dgetup = debug.getupvalue if o and o.start then o.start(\"maxmcode=65536\", \"maxtrace=16000\", \"maxrecord=8000\", \"maxirconst=2000\", \"sizemcode=64\", \"maxside=100\", \"maxsnap=500\", \"loopunroll=60\"{extra}) end"), "=lemni_jitopt").exec()?;
        if crate::env_flag("LEMNI_DEVPROF") {
            crate::iload(&lua, "__lemni_dbg_setupvalue = debug.setupvalue __lemni_dbg_jitattach = jit.attach __lemni_dbg_jitutil = jit.util LEMNI_DEVPROF = { jitattach = jit.attach, jitutil = jit.util, profile = __lemni_jitprofile_early }", "=lemni_devprof").exec()?;
        }
        crate::iload(&lua, include_str!("libs/apiparity.lua"), "=lemni_apiparity").exec()?;
        crate::iload(&lua, "package.loaded.ffi = nil; ffi = nil; package.preload.ffi = nil; if __lemni_cvar_bind then __lemni_cvar_bind(__lemni_u32ptr) end __lemni_cvar_bind = nil; if __lemni_net_ffibind then __lemni_net_ffibind(__lemni_cfunc, __lemni_sendbuf) end __lemni_net_ffibind = nil; if __lemni_timer_ffibind then __lemni_timer_ffibind(__lemni_cfunc) end __lemni_timer_ffibind = nil; __lemni_u32ptr = nil; __lemni_f32ptr = nil; __lemni_i32ptr = nil; __lemni_f64ptr = nil; __lemni_f64buf = nil; __lemni_cfunc = nil; __lemni_cfbuf = nil; __lemni_entbuf = nil; __lemni_entbufs = nil; __lemni_egetbuf = nil; __lemni_egetsp = nil; __lemni_sendbuf = nil; __lemni_ffistring = nil; __lemni_u8buf = nil; __lemni_ffinew = nil", "=lemni_ffi").exec()?;
        crate::iload(&lua, include_str!("libs/guard.lua"), "=lemni_guard").exec()?;
        crate::iload(&lua, include_str!("libs/perms.lua"), "=lemni_perms").exec()?;
        crate::iload(&lua, include_str!("libs/acoustics.lua"), "=lemni_acoustics").exec()?;
        crate::iload(&lua, include_str!("libs/lemniapi.lua"), "=lemni_api").exec()?;
        Ok(())
    }

    pub fn ctx(&self) -> Ctx {
        ctx_owned(&self.lua)
    }

    pub fn print(&self, s: &str) {
        self.ctx().print(s)
    }

    pub fn report_error(&self, err: &mlua::Error) {
        self.ctx().report_error(err)
    }

    pub fn include(&self, path: &str) -> mlua::Result<MultiValue> {
        self.ctx().include(&self.lua, path)
    }

    pub fn include_file(&self, path: &str) -> bool {
        match self.include(path) {
            Ok(_) => true,
            Err(e) => {
                self.report_error(&e);
                false
            }
        }
    }

    pub fn run_chunk(&self, name: &str, src: &str) {
        let c = self.ctx();
        match c.compile(&self.lua, name, src.as_bytes()) {
            Ok(f) => {
                if let Err(e) = f.call::<()>(()) {
                    c.report_error(&e);
                }
            }
            Err(e) => c.report_error(&e),
        }
    }

    pub fn compile(&self, name: &str, src: &[u8]) -> mlua::Result<Function> {
        self.ctx().compile(&self.lua, name, src)
    }

    pub fn boot_server(&self, gamemode: &str) -> bool {
        {
            let mut sh = self.shared.lock();
            sh.gamemode = gamemode.to_string();
        }
        let r = crate::iload(&self.lua, include_str!("boot.lua"), "=lemni_boot").call::<()>(gamemode.to_string());
        match r {
            Ok(()) => true,
            Err(e) => {
                self.report_error(&e);
                false
            }
        }
    }

    pub fn net_incoming(&self, player: u32, data: Vec<u8>, bits: usize) {
        if bits < 8 + 16 {
            return;
        }
        let id = if data.len() >= 3 { data[1] as u32 | (data[2] as u32) << 8 } else { 0 };
        self.net.lock().incoming = Some((data, 8, bits));
        let ply = self.entity_value(player);
        if NETPROF.load(std::sync::atomic::Ordering::Relaxed) {
            if let Ok(f) = self.lua.globals().get::<Function>("__lemni_netprof_in") {
                let _ = f.call::<()>((id, bits.div_ceil(8) as i64, ply.clone()));
            }
        }
        let f: Option<Function> = self.lua.globals().get::<Table>("net").ok().and_then(|n| n.get("Incoming").ok());
        if let Some(f) = f {
            if let Err(e) = f.call::<()>(((bits - 8) as i64, ply)) {
                self.report_error(&e);
            }
        }
        self.net.lock().incoming = None;
    }

    pub fn set_engine(&self, e: Box<dyn engine::Engine>) {
        *self.engine.lock() = e;
        self.refresh_serials();
    }

    pub fn refresh_serials(&self) {
        let ptr = self.engine.lock().serial_table();
        let _ = self.call_global("__lemni_set_serp", ptr as f64);
    }

    pub fn entity_value(&self, index: u32) -> Value {
        let f: Option<Function> = crate::ienv(&self.lua).get("__lemni_ent").ok();
        match f {
            Some(f) => f.call::<Value>(index).unwrap_or(Value::Nil),
            None => Value::Nil,
        }
    }

    pub fn call_global(&self, path: &str, args: impl mlua::IntoLuaMulti) -> mlua::Result<MultiValue> {
        let mut v: Value = Value::Table(if path.starts_with("__lemni_") { ienv(&self.lua) } else { self.lua.globals() });
        for part in path.split('.') {
            v = match v {
                Value::Table(t) => t.get(part)?,
                _ => return Ok(MultiValue::new()),
            };
        }
        match v {
            Value::Function(f) => f.call(args),
            _ => Ok(MultiValue::new()),
        }
    }

    pub fn hook_call(&self, name: &str, args: impl mlua::IntoLuaMulti) -> MultiValue {
        let f = self.hcall.get_or_init(|| crate::iload(&self.lua, "return function(name, ...) local h = hook if type(h) ~= 'table' then return end local c = h.Call if type(c) ~= 'function' then return end local gm = GAMEMODE local ih = __lemni_ihook_run if type(ih) == 'function' then pcall(ih, name, ...) end return c(name, gm, ...) end", "=lemni_hcall").eval::<Function>().ok());
        if let Some(f) = f {
            let mut mv = args.into_lua_multi(&self.lua).unwrap_or_default();
            mv.push_front(Value::String(self.lua.create_string(name).unwrap()));
            return match f.call::<MultiValue>(mv) {
                Ok(r) => r,
                Err(e) => {
                    self.report_error(&e);
                    MultiValue::new()
                }
            };
        }
        let g = self.lua.globals();
        let hook: Option<Table> = g.get("hook").ok();
        let Some(hook) = hook else { return MultiValue::new() };
        let call: Option<Function> = hook.get("Call").ok();
        let Some(call) = call else { return MultiValue::new() };
        let gm: Value = g.get("GAMEMODE").unwrap_or(Value::Nil);
        let mut mv = args.into_lua_multi(&self.lua).unwrap_or_default();
        if let Ok(ih) = crate::ienv(&self.lua).get::<Function>("__lemni_ihook_run") {
            let mut iv = mv.clone();
            iv.push_front(Value::String(self.lua.create_string(name).unwrap()));
            let _ = ih.call::<()>(iv);
        }
        mv.push_front(gm);
        mv.push_front(Value::String(self.lua.create_string(name).unwrap()));
        match call.call::<MultiValue>(mv) {
            Ok(r) => r,
            Err(e) => {
                self.report_error(&e);
                MultiValue::new()
            }
        }
    }

    pub fn think(&self, curtime: f64, frametime: f64) {
        let t = self.shared.lock().tick_count + 1;
        self.think_at(curtime, frametime, t);
    }

    pub fn think_at(&self, curtime: f64, frametime: f64, tick: u64) {
        let flush = {
            let mut sh = self.shared.lock();
            sh.curtime = curtime;
            sh.frametime = frametime;
            let first = sh.tick_count < 1000;
            sh.tick_count = tick;
            set_clock(curtime, frametime, sh.tick_count);
            first && sh.tick_count >= 1000
        };
        if flush {
            let _ = crate::iload(&self.lua, include_str!("libs/jitflush.lua"), "=lemni_jitflush").exec();
        }
        libs::http::pump(self);
    }

    pub fn run_timers(&self, curtime: f64) {
        libs::timer::run_due(self, curtime);
    }

    pub fn autorefresh(&self) -> Vec<String> {
        let vfs = self.shared.lock().vfs.clone();
        let n = self.shared.lock().included.len();
        if self.shared.lock().watch.take_refail() {
            self.shared.lock().watch_n = usize::MAX;
        }
        if n != self.shared.lock().watch_n {
            let mut sh = self.shared.lock();
            let paths: Vec<(String, Option<std::path::PathBuf>)> = sh.included.iter().filter(|(_, v)| v.is_some()).map(|(k, _)| (k.clone(), sh.disk_of.get(k).cloned())).collect();
            let mut roots: HashMap<std::path::PathBuf, Vec<String>> = HashMap::new();
            let mut unwatched = Vec::new();
            for (p, d) in paths {
                let depth = p.split('/').filter(|c| !c.is_empty()).count();
                let d = d.or_else(|| vfs.disk_path(&p, PathId::Game));
                match d.and_then(|d| d.ancestors().nth(depth).map(|r| r.to_path_buf())) {
                    Some(r) => roots.entry(r).or_default().push(p),
                    None => unwatched.push(p),
                }
            }
            for (r, files) in roots {
                if !sh.watch.watch(&r) {
                    unwatched.extend(files);
                }
            }
            sh.unwatched = unwatched;
            sh.watch_n = n;
        }
        let (dirty, unwatched) = {
            let sh = self.shared.lock();
            (sh.watch.take_changes(), if sh.unwatched.is_empty() { Vec::new() } else { sh.unwatched.clone() })
        };
        if dirty.is_none() && unwatched.is_empty() {
            return Vec::new();
        }
        let snapshot: Vec<(String, Option<std::time::SystemTime>)> = {
            let sh = self.shared.lock();
            let full = matches!(dirty, Some(None));
            let mut v: Vec<(String, Option<std::time::SystemTime>)> = match &dirty {
                Some(None) => sh.included.iter().map(|(k, v)| (k.clone(), *v)).collect(),
                Some(Some(list)) => list.iter().filter_map(|d| sh.by_disk.get(d)).filter_map(|k| sh.included.get(k).map(|v| (k.clone(), *v))).collect(),
                None => Vec::new(),
            };
            if !full {
                v.extend(unwatched.into_iter().filter_map(|k| sh.included.get(&k).map(|v| (k, *v))));
            }
            v
        };
        let mut changed = Vec::new();
        for (path, old) in snapshot {
            let Some(old) = old else { continue };
            let Some(now) = vfs.disk_path(&path, PathId::Game).and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok()) else { continue };
            if now != old {
                self.shared.lock().included.insert(path.clone(), Some(now));
                changed.push(path);
            }
        }
        for path in &changed {
            self.refresh_one(path, true);
        }
        changed
    }

    pub fn refresh_file(&self, path: &str) -> bool {
        let vfs = self.shared.lock().vfs.clone();
        if !vfs.exists(path, PathId::Game) {
            return false;
        }
        let included = self.shared.lock().included.contains_key(path);
        if included {
            if let Some(now) = vfs.disk_path(path, PathId::Game).and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok()) {
                self.shared.lock().included.insert(path.to_string(), Some(now));
            }
            self.refresh_one(path, false);
        }
        true
    }

    fn refresh_one(&self, path: &str, warn_unhandled: bool) {
        let f: Option<mlua::Function> = crate::ienv(&self.lua).get("__lemni_autorefresh").ok();
        let rooted = self.shared.lock().refresh_handled.contains(path);
        let handled = match f.map(|f| f.call::<Option<bool>>((path, rooted))) {
            Some(Ok(h)) => h.unwrap_or(false),
            Some(Err(e)) => {
                self.report_error(&e);
                true
            }
            None => false,
        };
        if warn_unhandled && !handled {
            let rel = path.strip_prefix("lua/").unwrap_or(path);
            self.print(&format!("Unhandled Lua Refresh: [NAME:{rel}] [TYPE:!UNKNOWN]\n"));
        }
    }

    pub fn take_console_queue(&self) -> Vec<String> {
        std::mem::take(&mut self.shared.lock().console_queue)
    }

    pub fn unimplemented_report(&self) -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = self.shared.lock().unimplemented.iter().map(|(k, v)| (k.clone(), *v)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v
    }

    pub fn next_timer_order(&self) -> u64 {
        let mut o = self.timer_order.lock();
        *o += 1;
        *o
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        native::shutdown(&self.lua);
    }
}

fn has_refresh_caller(lua: &Lua, registered: &HashSet<String>) -> bool {
    (1..=64).map_while(|level| lua.inspect_stack(level)).any(|frame| {
        let source = frame.source().source;
        let Some(path) = source.as_deref().and_then(|source| source.strip_prefix('@')) else { return false };
        let path = path.strip_prefix("addons/").and_then(|addon| addon.split_once('/')).map_or(path, |(_, relative)| relative);
        registered.contains(path) || registered.contains(&vfs::normalize(path))
    })
}

fn logical_dir(cur: &str) -> Option<(String, String)> {
    let dir = &cur[..cur.rfind('/')?];
    if let Some(rest) = dir.strip_prefix("lua/") {
        return Some(("lua/".into(), rest.to_string()));
    }
    if dir == "lua" {
        return Some(("lua/".into(), String::new()));
    }
    if let Some(rest) = dir.strip_prefix("gamemodes/") {
        if let Some(i) = rest.find("/entities/") {
            let root = format!("gamemodes/{}/entities/", &rest[..i]);
            return Some((root, rest[i + "/entities/".len()..].to_string()));
        }
        return Some(("gamemodes/".into(), rest.to_string()));
    }
    None
}

pub const STOCK_CC_BLOCKED: &[&str] = &[
    "alias", "bind", "bind_mac", "bindtoggle", "con_logfile", "connect", "debug_dump", "echo", "exec", "exit", "host_writeconfig", "host_writeconfig_lua", "incrementvar", "killserver", "log", "logaddress_add", "lua_open", "lua_openscript", "lua_openscript_cl", "lua_reloadents", "lua_run", "lua_run_cl", "multvar", "plugin_load", "quit", "rcon_address", "rcon_password", "setinfo", "sv_cheats", "sv_logsdir", "toggle", "unbind", "unbind_mac", "unbindall",
];

pub fn format_error(err: &mlua::Error) -> String {
    match err {
        mlua::Error::CallbackError { traceback, cause } => {
            let inner = format_error(cause);
            if inner.contains("\n  1. ") {
                inner
            } else {
                format!("{}\n{}", inner.trim_end(), gmod_stack(traceback))
            }
        }
        mlua::Error::RuntimeError(s) => match s.split_once("\nstack traceback:\n") {
            Some((msg, tb)) => format!("{}\n{}", msg, gmod_stack(&format!("stack traceback:\n{tb}"))),
            None => s.clone(),
        },
        mlua::Error::SyntaxError { message: s, .. } => s.clone(),
        other => other.to_string(),
    }
}

struct Frame {
    name: String,
    loc: String,
    native: bool,
}

pub(crate) fn is_internal_src(src: &str) -> bool {
    let s = src.trim_start_matches(['=', '@']);
    s.starts_with("lemni_")
}

fn render_frames(mut frames: Vec<Frame>) -> String {
    let mut collapsed: Vec<Frame> = Vec::with_capacity(frames.len());
    for f in frames.drain(..) {
        if f.native {
            if let Some(last) = collapsed.last_mut() {
                if last.native && last.loc == "internal" && f.loc == "internal" {
                    *last = f;
                    continue;
                }
            }
        }
        collapsed.push(f);
    }
    while collapsed.last().is_some_and(|f| f.native) {
        collapsed.pop();
    }
    let mut out = String::new();
    for (i, f) in collapsed.iter().take(16).enumerate() {
        let n = i + 1;
        let loc = if f.native { "[C]:-1" } else { f.loc.as_str() };
        out.push_str(&format!("{}{}. {} - {}\n", " ".repeat(n + 1), n, f.name, loc));
    }
    out
}

pub fn lua_stack(lua: &Lua, start: usize) -> String {
    let mut frames = Vec::new();
    let mut level = start;
    while let Some(d) = lua.inspect_stack(level) {
        level += 1;
        let src = d.source();
        let name = d.names().name.map(|s| s.to_string()).unwrap_or_else(|| "unknown".to_string());
        let source = src.source.as_deref().unwrap_or("").to_string();
        if src.what == "C" {
            frames.push(Frame { name, loc: "c".into(), native: true });
        } else if is_internal_src(&source) {
            frames.push(Frame { name, loc: "internal".into(), native: true });
        } else {
            frames.push(Frame { name, loc: format!("{}:{}", src.short_src.as_deref().unwrap_or("?"), d.curr_line()), native: false });
        }
        if level > 64 {
            break;
        }
    }
    render_frames(frames)
}

pub fn error_stack(lua: &Lua, v: &Value) -> String {
    let inner = match v {
        Value::Error(e) => innermost_traceback(e),
        Value::UserData(_) => lua.unpack::<mlua::Error>(v.clone()).ok().and_then(|e| innermost_traceback(&e)),
        _ => None,
    };
    match inner {
        Some(tb) => gmod_stack(&tb),
        None => lua_stack(lua, 1),
    }
}

fn innermost_traceback(e: &mlua::Error) -> Option<String> {
    match e {
        mlua::Error::CallbackError { traceback, cause } => innermost_traceback(cause).or_else(|| Some(traceback.clone())),
        mlua::Error::RuntimeError(s) => s.split_once("\nstack traceback:\n").map(|(_, tb)| format!("stack traceback:\n{tb}")),
        _ => None,
    }
}

pub fn error_message(lua: &Lua, v: &Value) -> String {
    if let Value::Error(e) = v {
        return error_text(e);
    }
    if let Value::UserData(_) = v {
        if let Ok(e) = lua.unpack::<mlua::Error>(v.clone()) {
            return error_text(&e);
        }
    }
    match v {
        Value::String(s) => s.to_string_lossy().to_string(),
        Value::Nil => "nil".to_string(),
        other => lua.coerce_string(other.clone()).ok().flatten().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| format!("{other:?}")),
    }
}

fn error_text(e: &mlua::Error) -> String {
    match e {
        mlua::Error::CallbackError { cause, .. } => error_text(cause),
        mlua::Error::RuntimeError(s) => s.split("\nstack traceback:").next().unwrap_or(s).to_string(),
        mlua::Error::SyntaxError { message, .. } => message.clone(),
        mlua::Error::ExternalError(x) => x.to_string(),
        other => other.to_string(),
    }
}

pub const ERROR_COLOR: (u8, u8, u8) = (136, 221, 255);
pub const SERVER_PRINT_COLOR: (u8, u8, u8) = (156, 241, 255);
pub static NETPROF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub const COLOR_START: char = '\u{2}';
pub const COLOR_END: char = '\u{3}';

pub fn colored(rgb: (u8, u8, u8), s: &str) -> String {
    format!("{COLOR_START}{:02x}{:02x}{:02x}{s}{COLOR_END}", rgb.0, rgb.1, rgb.2)
}

pub fn error_tag(stack: &str) -> String {
    for line in stack.lines() {
        if let Some(i) = line.find(" - addons/") {
            let rest = &line[i + 10..];
            if let Some(e) = rest.find('/') {
                return format!("[{}]", &rest[..e]);
            }
        }
    }
    "[ERROR]".to_string()
}

pub fn gmod_stack(tb: &str) -> String {
    let mut lines: Vec<&str> = tb.lines().map(|l| l.trim()).filter(|l| !(l.is_empty() || *l == "stack traceback:" || l.starts_with("(tail call)") || l.starts_with("..."))).collect();
    while lines.first().is_some_and(|l| *l == "[C]: in ?" || l.starts_with("[C]: in function '__") || l.starts_with("[C]: at 0x")) {
        lines.remove(0);
    }
    let quoted = |rest: &str| {
        rest.find('\'').and_then(|q| {
            let r = &rest[q + 1..];
            r.find('\'').map(|e| r[..e].rsplit(['.', ':']).next().unwrap_or("unknown").to_string())
        })
    };
    let mut frames = Vec::new();
    for l in lines {
        if let Some(rest) = l.strip_prefix("[C]:") {
            frames.push(Frame { name: quoted(rest).unwrap_or_else(|| "unknown".to_string()), loc: "c".into(), native: true });
            continue;
        }
        let Some((loc, rest)) = split_loc(l) else { continue };
        let name = quoted(rest).unwrap_or_else(|| "unknown".to_string());
        if is_internal_src(loc) {
            frames.push(Frame { name, loc: "internal".into(), native: true });
        } else {
            frames.push(Frame { name, loc: loc.to_string(), native: false });
        }
    }
    render_frames(frames)
}

fn split_loc(l: &str) -> Option<(&str, &str)> {
    let bytes = l.as_bytes();
    let mut i = 0;
    while let Some(p) = l[i..].find(':') {
        let at = i + p;
        let after = &l[at + 1..];
        let digits = after.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 && after.as_bytes().get(digits) == Some(&b':') {
            return Some((&l[..at + 1 + digits], after[digits + 1..].trim()));
        }
        i = at + 1;
        if i >= bytes.len() {
            break;
        }
    }
    None
}

pub fn ienv(lua: &Lua) -> Table {
    lua.named_registry_value::<Table>("lemni_ienv").unwrap_or_else(|_| lua.globals())
}

pub fn iload<'a>(lua: &'a Lua, src: &'a str, name: &str) -> mlua::Chunk<'a> {
    lua.load(src).set_name(name).set_environment(ienv(lua))
}

pub fn fmt_num(n: f64) -> String {
    if n.is_nan() {
        return "nan".into();
    }
    if n.is_infinite() {
        return if n < 0.0 { "-inf".into() } else { "inf".into() };
    }
    if n == 0.0 {
        return if n.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let neg = n < 0.0;
    let e = format!("{:.40e}", n.abs());
    let (mant, exp) = e.split_once('e').unwrap_or((&e, "0"));
    let mut x: i32 = exp.parse().unwrap_or(0);
    let all: Vec<u8> = mant.bytes().filter(|c| c.is_ascii_digit()).map(|c| c - b'0').collect();
    let mut d: Vec<u8> = all[..14].to_vec();
    if all[14] >= 5 {
        let mut k = 13;
        loop {
            if d[k] == 9 {
                d[k] = 0;
                if k == 0 {
                    d.insert(0, 1);
                    d.truncate(14);
                    x += 1;
                    break;
                }
                k -= 1;
            } else {
                d[k] += 1;
                break;
            }
        }
    }
    while d.len() > 1 && *d.last().unwrap() == 0 {
        d.pop();
    }
    let ds: String = d.iter().map(|c| (c + b'0') as char).collect();
    let body = if (-4..14).contains(&x) {
        if x < 0 {
            format!("0.{}{}", "0".repeat((-x - 1) as usize), ds)
        } else {
            let ip = (x + 1) as usize;
            if ds.len() <= ip {
                format!("{}{}", ds, "0".repeat(ip - ds.len()))
            } else {
                format!("{}.{}", &ds[..ip], &ds[ip..])
            }
        }
    } else {
        let m = if ds.len() > 1 { format!("{}.{}", &ds[..1], &ds[1..]) } else { ds.clone() };
        format!("{m}e{}{:02}", if x < 0 { '-' } else { '+' }, x.abs())
    };
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

pub fn lua_tostring(lua: &Lua, v: &Value) -> String {
    match v {
        Value::String(s) => s.to_string_lossy(),
        Value::Nil => "nil".into(),
        Value::Boolean(b) => b.to_string(),
        Value::Integer(_) | Value::Number(_) => match lua.coerce_string(v.clone()) {
            Ok(Some(s)) => s.to_string_lossy(),
            _ => match v {
                Value::Integer(i) => fmt_num(*i as f64),
                Value::Number(n) => fmt_num(*n),
                _ => String::new(),
            },
        },
        _ => {
            let ts: Option<Function> = lua.globals().get("tostring").ok();
            match ts.and_then(|f| f.call::<String>(v.clone()).ok()) {
                Some(s) => s,
                None => format!("{v:?}"),
            }
        }
    }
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
