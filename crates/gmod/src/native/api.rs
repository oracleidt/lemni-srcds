use crate::engine::{EVal, TraceQuery};
use crate::Ctx;
use parking_lot::Mutex;
use std::cell::RefCell;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::OnceLock;

pub const API_VERSION: u32 = 1;

pub const OK: c_int = 0;
pub const ERR_ARG: c_int = -1;
pub const ERR_THREAD: c_int = -2;
pub const ERR_NOT_FOUND: c_int = -3;
pub const ERR_DENIED: c_int = -4;
pub const ERR_BUFFER: c_int = -5;
pub const ERR_UNAVAILABLE: c_int = -6;

pub const T_NIL: c_int = 0;
pub const T_BOOL: c_int = 1;
pub const T_INT: c_int = 2;
pub const T_FLOAT: c_int = 3;
pub const T_VECTOR: c_int = 4;
pub const T_STRING: c_int = 5;

#[repr(C)]
pub struct LemniValue {
    pub kind: c_int,
    pub i: i64,
    pub f: f64,
    pub v: [f32; 3],
    pub s: *mut c_char,
    pub s_len: c_int,
}

#[repr(C)]
pub struct LemniTrace {
    pub fraction: f32,
    pub endpos: [f32; 3],
    pub normal: [f32; 3],
    pub entity: c_int,
    pub startsolid: c_int,
    pub contents: c_int,
    pub surface_flags: c_int,
}

pub type TickFn = unsafe extern "C" fn(user: *mut c_void);
pub type CommandFn = unsafe extern "C" fn(argc: c_int, argv: *const *const c_char, user: *mut c_void);
pub type VoiceFn = unsafe extern "C" fn(talker: c_int, pcm: *mut f32, samples: c_int, rate: c_int, user: *mut c_void);

#[repr(C)]
pub struct LemniApi {
    pub size: u32,
    pub version: u32,
    pub version_string: unsafe extern "C" fn() -> *const c_char,
    pub print: unsafe extern "C" fn(text: *const c_char) -> c_int,
    pub server_info: unsafe extern "C" fn(out: *mut LemniServerInfo) -> c_int,
    pub cvar_get: unsafe extern "C" fn(name: *const c_char, buf: *mut c_char, len: c_int) -> c_int,
    pub cvar_set: unsafe extern "C" fn(name: *const c_char, value: *const c_char) -> c_int,
    pub ent_exists: unsafe extern "C" fn(index: c_int) -> c_int,
    pub ent_serial: unsafe extern "C" fn(index: c_int) -> c_int,
    pub ent_class: unsafe extern "C" fn(index: c_int, buf: *mut c_char, len: c_int) -> c_int,
    pub ent_get: unsafe extern "C" fn(index: c_int, key: *const c_char, out: *mut LemniValue) -> c_int,
    pub ent_set: unsafe extern "C" fn(index: c_int, key: *const c_char, value: *const LemniValue) -> c_int,
    pub ent_count: unsafe extern "C" fn() -> c_int,
    pub ent_list: unsafe extern "C" fn(out: *mut c_int, max: c_int) -> c_int,
    pub trace: unsafe extern "C" fn(start: *const f32, end: *const f32, mask: c_int, ignore: c_int, out: *mut LemniTrace) -> c_int,
    pub player_traffic: unsafe extern "C" fn(index: c_int, out: *mut u64) -> c_int,
    pub register_tick: unsafe extern "C" fn(f: TickFn, user: *mut c_void) -> c_int,
    pub unregister_tick: unsafe extern "C" fn(f: TickFn, user: *mut c_void) -> c_int,
    pub register_command: unsafe extern "C" fn(name: *const c_char, help: *const c_char, f: CommandFn, user: *mut c_void) -> c_int,
    pub set_stream_policy: unsafe extern "C" fn(index: c_int, distance: f32) -> c_int,
    pub set_hibernation: unsafe extern "C" fn(index: c_int, mode: c_int) -> c_int,
    pub acoustic_loss: unsafe extern "C" fn(a: *const f32, b: *const f32, out_db: *mut f32) -> c_int,
    pub voice_set_level: unsafe extern "C" fn(listener: c_int, talker: c_int, level: c_int) -> c_int,
    pub voice_get_level: unsafe extern "C" fn(listener: c_int, talker: c_int) -> c_int,
    pub voice_set_hook: unsafe extern "C" fn(f: Option<VoiceFn>, user: *mut c_void) -> c_int,
}

#[repr(C)]
pub struct LemniServerInfo {
    pub tick: u64,
    pub curtime: f64,
    pub tick_interval: f64,
    pub max_players: c_int,
    pub players: c_int,
    pub entities: c_int,
}

pub struct Host {
    pub traffic: fn(slot: usize) -> Option<[u64; 4]>,
    pub acoustic_loss: fn(a: [f32; 3], b: [f32; 3]) -> Option<f32>,
    pub voice_set_level: fn(listener: usize, talker: usize, level: i32) -> bool,
    pub voice_get_level: fn(listener: usize, talker: usize) -> i32,
    pub stream_policy: fn(index: usize, distance: f32) -> bool,
    pub max_players: fn() -> usize,
}

pub static HOST: OnceLock<Host> = OnceLock::new();

thread_local! {
    static CTX: RefCell<Option<(Ctx, mlua::Lua)>> = const { RefCell::new(None) };
}

pub struct VoiceHook {
    pub f: VoiceFn,
    pub user: usize,
}

pub static VOICE_HOOK: Mutex<Option<VoiceHook>> = Mutex::new(None);
pub static VOICE_HOOK_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static TICKS: Mutex<Vec<(TickFn, usize)>> = Mutex::new(Vec::new());
static COMMANDS: Mutex<Vec<(String, String, CommandFn, usize)>> = Mutex::new(Vec::new());
static VERSION: OnceLock<std::ffi::CString> = OnceLock::new();

pub fn bind(lua: &mlua::Lua) {
    let c = crate::ctx_owned(lua);
    CTX.with(|x| *x.borrow_mut() = Some((c, lua.clone())));
}

pub fn version() -> String {
    VERSION.get().map(|v| v.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn set_version(v: &str) {
    let _ = VERSION.set(std::ffi::CString::new(v).unwrap_or_default());
}

fn with_ctx<R>(f: impl FnOnce(&Ctx, &mlua::Lua) -> R) -> Option<R> {
    CTX.with(|x| x.borrow().as_ref().map(|(c, l)| f(c, l)))
}

unsafe fn cstr<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        return None;
    }
    CStr::from_ptr(p).to_str().ok()
}

unsafe fn write_str(s: &str, buf: *mut c_char, len: c_int) -> c_int {
    if buf.is_null() || len <= 0 {
        return s.len() as c_int;
    }
    let n = s.len().min(len as usize - 1);
    std::ptr::copy_nonoverlapping(s.as_ptr() as *const c_char, buf, n);
    *buf.add(n) = 0;
    if n < s.len() {
        ERR_BUFFER
    } else {
        n as c_int
    }
}

const PROTECTED_CVARS: &[&str] = &["rcon_password", "sv_password", "sv_setsteamaccount", "sv_rcon_whitelist_address"];

fn protected(name: &str) -> bool {
    PROTECTED_CVARS.iter().any(|p| p.eq_ignore_ascii_case(name))
}

unsafe extern "C" fn version_string() -> *const c_char {
    VERSION.get().map(|v| v.as_ptr()).unwrap_or(c"".as_ptr())
}

unsafe extern "C" fn print(text: *const c_char) -> c_int {
    let Some(t) = cstr(text) else { return ERR_ARG };
    with_ctx(|c, _| c.print(t)).map(|_| OK).unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn server_info(out: *mut LemniServerInfo) -> c_int {
    if out.is_null() {
        return ERR_ARG;
    }
    with_ctx(|c, _| {
        let (tick, curtime, ti) = {
            let s = c.shared.lock();
            (s.tick_count, s.curtime, s.tick_interval)
        };
        let e = c.engine.lock();
        let players = e.player_indices().len() as c_int;
        let ents = e.entities().len() as c_int;
        drop(e);
        let mp = HOST.get().map(|h| (h.max_players)()).unwrap_or(0) as c_int;
        *out = LemniServerInfo { tick, curtime, tick_interval: ti, max_players: mp, players, entities: ents };
        OK
    })
    .unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn cvar_get(name: *const c_char, buf: *mut c_char, len: c_int) -> c_int {
    let Some(n) = cstr(name) else { return ERR_ARG };
    if protected(n) {
        return ERR_DENIED;
    }
    with_ctx(|c, _| {
        let s = c.shared.lock();
        if !s.cvars.exists(n) {
            return ERR_NOT_FOUND;
        }
        let v = s.cvars.string(n);
        drop(s);
        write_str(&v, buf, len)
    })
    .unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn cvar_set(name: *const c_char, value: *const c_char) -> c_int {
    let (Some(n), Some(v)) = (cstr(name), cstr(value)) else { return ERR_ARG };
    if protected(n) {
        return ERR_DENIED;
    }
    with_ctx(|c, _| {
        let s = c.shared.lock();
        if !s.cvars.exists(n) {
            return ERR_NOT_FOUND;
        }
        s.cvars.set(n, v);
        OK
    })
    .unwrap_or(ERR_THREAD)
}

fn valid_index(i: c_int) -> Option<u32> {
    (0..=16384).contains(&i).then_some(i as u32)
}

unsafe extern "C" fn ent_exists(index: c_int) -> c_int {
    let Some(i) = valid_index(index) else { return 0 };
    with_ctx(|c, _| c.engine.lock().entity(i).is_some() as c_int).unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn ent_serial(index: c_int) -> c_int {
    let Some(i) = valid_index(index) else { return ERR_ARG };
    with_ctx(|c, _| c.engine.lock().serial(i).map(|s| s as c_int).unwrap_or(ERR_NOT_FOUND)).unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn ent_class(index: c_int, buf: *mut c_char, len: c_int) -> c_int {
    let Some(i) = valid_index(index) else { return ERR_ARG };
    with_ctx(|c, _| match c.engine.lock().entity(i) {
        Some((_, cls)) => write_str(&cls, buf, len),
        None => ERR_NOT_FOUND,
    })
    .unwrap_or(ERR_THREAD)
}

fn key_allowed(key: &str) -> bool {
    !key.is_empty() && key.len() < 128 && !key.contains("password") && !key.starts_with("physinit") && key != "physdestroy"
}

unsafe extern "C" fn ent_get(index: c_int, key: *const c_char, out: *mut LemniValue) -> c_int {
    let Some(i) = valid_index(index) else { return ERR_ARG };
    let Some(k) = cstr(key) else { return ERR_ARG };
    if out.is_null() || !key_allowed(k) {
        return ERR_ARG;
    }
    with_ctx(|c, _| {
        let e = c.engine.lock();
        if i != 0 && e.entity(i).is_none() {
            return ERR_NOT_FOUND;
        }
        let v = e.get(i, k);
        drop(e);
        let o = &mut *out;
        match v {
            EVal::Nil => o.kind = T_NIL,
            EVal::Bool(b) => {
                o.kind = T_BOOL;
                o.i = b as i64;
            }
            EVal::Int(x) => {
                o.kind = T_INT;
                o.i = x;
                o.f = x as f64;
            }
            EVal::Float(x) => {
                o.kind = T_FLOAT;
                o.f = x;
                o.i = x as i64;
            }
            EVal::Vec(x) => {
                o.kind = T_VECTOR;
                o.v = x;
            }
            EVal::Str(s) => {
                o.kind = T_STRING;
                let r = write_str(&s, o.s, o.s_len);
                if r < 0 {
                    return r;
                }
            }
        }
        OK
    })
    .unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn ent_set(index: c_int, key: *const c_char, value: *const LemniValue) -> c_int {
    let Some(i) = valid_index(index) else { return ERR_ARG };
    let Some(k) = cstr(key) else { return ERR_ARG };
    if value.is_null() || !key_allowed(k) {
        return ERR_ARG;
    }
    let v = &*value;
    let ev = match v.kind {
        T_NIL => EVal::Nil,
        T_BOOL => EVal::Bool(v.i != 0),
        T_INT => EVal::Int(v.i),
        T_FLOAT => EVal::Float(v.f),
        T_VECTOR => {
            if !v.v.iter().all(|x| x.is_finite()) {
                return ERR_ARG;
            }
            EVal::Vec(v.v)
        }
        T_STRING => match cstr(v.s) {
            Some(s) => EVal::Str(s.to_string()),
            None => return ERR_ARG,
        },
        _ => return ERR_ARG,
    };
    if let EVal::Float(f) = ev {
        if !f.is_finite() {
            return ERR_ARG;
        }
    }
    with_ctx(|c, _| {
        let mut e = c.engine.lock();
        if i != 0 && e.entity(i).is_none() {
            return ERR_NOT_FOUND;
        }
        if e.set(i, k, ev) {
            OK
        } else {
            ERR_NOT_FOUND
        }
    })
    .unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn ent_count() -> c_int {
    with_ctx(|c, _| c.engine.lock().entities().len() as c_int).unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn ent_list(out: *mut c_int, max: c_int) -> c_int {
    if out.is_null() || max <= 0 {
        return ERR_ARG;
    }
    with_ctx(|c, _| {
        let list = c.engine.lock().entities();
        let n = list.len().min(max as usize);
        for (k, (idx, _, _)) in list.iter().take(n).enumerate() {
            *out.add(k) = *idx as c_int;
        }
        n as c_int
    })
    .unwrap_or(ERR_THREAD)
}

unsafe fn vec3(p: *const f32) -> Option<[f32; 3]> {
    if p.is_null() {
        return None;
    }
    let v = [*p, *p.add(1), *p.add(2)];
    v.iter().all(|x| x.is_finite()).then_some(v)
}

unsafe extern "C" fn trace(start: *const f32, end: *const f32, mask: c_int, ignore: c_int, out: *mut LemniTrace) -> c_int {
    let (Some(a), Some(b)) = (vec3(start), vec3(end)) else { return ERR_ARG };
    if out.is_null() {
        return ERR_ARG;
    }
    with_ctx(|c, _| {
        let q = TraceQuery { start: a, end: b, mask: if mask == 0 { 0x4600400b } else { mask }, filter: if ignore > 0 { vec![ignore as u32] } else { Vec::new() }, ..Default::default() };
        let h = c.engine.lock().trace(&q);
        *out = LemniTrace { fraction: h.fraction, endpos: h.endpos, normal: h.normal, entity: h.entity, startsolid: h.startsolid as c_int, contents: h.contents, surface_flags: h.surface_flags };
        OK
    })
    .unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn player_traffic(index: c_int, out: *mut u64) -> c_int {
    if out.is_null() || index < 1 {
        return ERR_ARG;
    }
    if with_ctx(|_, _| ()).is_none() {
        return ERR_THREAD;
    }
    match HOST.get().and_then(|h| (h.traffic)(index as usize - 1)) {
        Some(t) => {
            for (k, v) in t.iter().enumerate() {
                *out.add(k) = *v;
            }
            OK
        }
        None => ERR_NOT_FOUND,
    }
}

unsafe extern "C" fn register_tick(f: TickFn, user: *mut c_void) -> c_int {
    if with_ctx(|_, _| ()).is_none() {
        return ERR_THREAD;
    }
    let mut t = TICKS.lock();
    if t.len() >= 256 {
        return ERR_DENIED;
    }
    if !t.iter().any(|(g, u)| *g as usize == f as usize && *u == user as usize) {
        t.push((f, user as usize));
    }
    OK
}

unsafe extern "C" fn unregister_tick(f: TickFn, user: *mut c_void) -> c_int {
    let mut t = TICKS.lock();
    let n = t.len();
    t.retain(|(g, u)| !(*g as usize == f as usize && *u == user as usize));
    if t.len() < n {
        OK
    } else {
        ERR_NOT_FOUND
    }
}

unsafe extern "C" fn register_command(name: *const c_char, help: *const c_char, f: CommandFn, user: *mut c_void) -> c_int {
    let Some(n) = cstr(name) else { return ERR_ARG };
    if n.is_empty() || n.len() > 64 || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return ERR_ARG;
    }
    let h = cstr(help).unwrap_or("").to_string();
    let ok = with_ctx(|c, _| {
        let s = c.shared.lock();
        if s.cvars.exists(n) {
            return false;
        }
        s.cvars.register_command(n, 0, &h, std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
        true
    });
    match ok {
        None => ERR_THREAD,
        Some(false) => ERR_DENIED,
        Some(true) => {
            let mut c = COMMANDS.lock();
            c.retain(|x| !x.0.eq_ignore_ascii_case(n));
            c.push((n.to_ascii_lowercase(), h, f, user as usize));
            OK
        }
    }
}

unsafe extern "C" fn set_stream_policy(index: c_int, distance: f32) -> c_int {
    let Some(i) = valid_index(index) else { return ERR_ARG };
    if !distance.is_finite() {
        return ERR_ARG;
    }
    if with_ctx(|_, _| ()).is_none() {
        return ERR_THREAD;
    }
    match HOST.get() {
        Some(h) if (h.stream_policy)(i as usize, distance) => OK,
        Some(_) => ERR_NOT_FOUND,
        None => ERR_UNAVAILABLE,
    }
}

unsafe extern "C" fn set_hibernation(index: c_int, mode: c_int) -> c_int {
    let Some(i) = valid_index(index) else { return ERR_ARG };
    if !(0..=2).contains(&mode) {
        return ERR_ARG;
    }
    with_ctx(|_, lua| {
        let f: mlua::Result<mlua::Function> = crate::ienv(lua).get("__lemni_set_hibernation");
        match f.and_then(|f| f.call::<bool>((i, mode))) {
            Ok(true) => OK,
            Ok(false) => ERR_NOT_FOUND,
            Err(_) => ERR_UNAVAILABLE,
        }
    })
    .unwrap_or(ERR_THREAD)
}

unsafe extern "C" fn acoustic_loss(a: *const f32, b: *const f32, out_db: *mut f32) -> c_int {
    let (Some(a), Some(b)) = (vec3(a), vec3(b)) else { return ERR_ARG };
    if out_db.is_null() {
        return ERR_ARG;
    }
    if with_ctx(|_, _| ()).is_none() {
        return ERR_THREAD;
    }
    match HOST.get().and_then(|h| (h.acoustic_loss)(a, b)) {
        Some(l) => {
            *out_db = l;
            OK
        }
        None => ERR_UNAVAILABLE,
    }
}

unsafe extern "C" fn voice_set_level(listener: c_int, talker: c_int, level: c_int) -> c_int {
    if listener < 1 || talker < 1 || !(-1..=6).contains(&level) {
        return ERR_ARG;
    }
    if with_ctx(|_, _| ()).is_none() {
        return ERR_THREAD;
    }
    match HOST.get() {
        Some(h) if (h.voice_set_level)(listener as usize - 1, talker as usize - 1, level) => OK,
        Some(_) => ERR_NOT_FOUND,
        None => ERR_UNAVAILABLE,
    }
}

unsafe extern "C" fn voice_get_level(listener: c_int, talker: c_int) -> c_int {
    if listener < 1 || talker < 1 {
        return ERR_ARG;
    }
    if with_ctx(|_, _| ()).is_none() {
        return ERR_THREAD;
    }
    HOST.get().map(|h| (h.voice_get_level)(listener as usize - 1, talker as usize - 1)).unwrap_or(ERR_UNAVAILABLE)
}

unsafe extern "C" fn voice_set_hook(f: Option<VoiceFn>, user: *mut c_void) -> c_int {
    if with_ctx(|_, _| ()).is_none() {
        return ERR_THREAD;
    }
    let mut h = VOICE_HOOK.lock();
    *h = f.map(|f| VoiceHook { f, user: user as usize });
    VOICE_HOOK_ON.store(h.is_some(), std::sync::atomic::Ordering::Release);
    OK
}

static API: LemniApi = LemniApi {
    size: std::mem::size_of::<LemniApi>() as u32,
    version: API_VERSION,
    version_string,
    print,
    server_info,
    cvar_get,
    cvar_set,
    ent_exists,
    ent_serial,
    ent_class,
    ent_get,
    ent_set,
    ent_count,
    ent_list,
    trace,
    player_traffic,
    register_tick,
    unregister_tick,
    register_command,
    set_stream_policy,
    set_hibernation,
    acoustic_loss,
    voice_set_level,
    voice_get_level,
    voice_set_hook,
};

pub fn api_ptr() -> *const LemniApi {
    &API as *const LemniApi
}

pub fn run_ticks() {
    let list: Vec<(TickFn, usize)> = TICKS.lock().clone();
    for (f, u) in list {
        let r = std::panic::catch_unwind(|| unsafe { f(u as *mut c_void) });
        if r.is_err() {
            TICKS.lock().retain(|(g, x)| !(*g as usize == f as usize && *x == u));
        }
    }
}

pub fn run_command(name: &str, args: &[String]) -> bool {
    let found = COMMANDS.lock().iter().find(|c| c.0.eq_ignore_ascii_case(name)).map(|c| (c.2, c.3));
    let Some((f, u)) = found else { return false };
    let owned: Vec<std::ffi::CString> = std::iter::once(name.to_string()).chain(args.iter().cloned()).filter_map(|s| std::ffi::CString::new(s).ok()).collect();
    let ptrs: Vec<*const c_char> = owned.iter().map(|s| s.as_ptr()).collect();
    let _ = std::panic::catch_unwind(|| unsafe { f(ptrs.len() as c_int, ptrs.as_ptr(), u as *mut c_void) });
    true
}

pub fn run_voice_hook(talker: usize, pcm: &mut [f32], rate: i32) {
    if !VOICE_HOOK_ON.load(std::sync::atomic::Ordering::Acquire) {
        return;
    }
    let h = VOICE_HOOK.lock();
    if let Some(v) = h.as_ref() {
        let (f, u) = (v.f, v.user);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { f(talker as c_int + 1, pcm.as_mut_ptr(), pcm.len() as c_int, rate, u as *mut c_void) }));
    }
}
