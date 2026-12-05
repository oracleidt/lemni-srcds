use std::cell::Cell;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[repr(C)]
struct LuaDebug {
    event: c_int,
    name: *const c_char,
    namewhat: *const c_char,
    what: *const c_char,
    source: *const c_char,
    currentline: c_int,
    nups: c_int,
    linedefined: c_int,
    lastlinedefined: c_int,
    short_src: [c_char; 128],
    i_ci: c_int,
    pad: [u8; 256],
}

type Hook = unsafe extern "C-unwind" fn(*mut c_void, *mut LuaDebug);

extern "C-unwind" {
    fn lua_sethook(l: *mut c_void, f: Option<Hook>, mask: c_int, count: c_int) -> c_int;
    fn lua_getstack(l: *mut c_void, level: c_int, ar: *mut LuaDebug) -> c_int;
    fn lua_getinfo(l: *mut c_void, what: *const c_char, ar: *mut LuaDebug) -> c_int;
    fn luaL_where(l: *mut c_void, level: c_int);
    fn lua_pushlstring(l: *mut c_void, s: *const c_char, len: usize);
    fn lua_concat(l: *mut c_void, n: c_int);
    fn lua_error(l: *mut c_void) -> c_int;
}

const LUA_MASKCOUNT: c_int = 8;
const HOOK_COUNT: c_int = 1000;
const GRACE_MS: u64 = 1000;

static STATE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static BEAT: AtomicU64 = AtomicU64::new(0);
static ARMED: AtomicBool = AtomicBool::new(false);
static HOOKED: AtomicBool = AtomicBool::new(false);
static TRIP_BEAT: AtomicU64 = AtomicU64::new(0);
static TRIP_MS: AtomicU64 = AtomicU64::new(0);
static FIRST_FIRE: AtomicU64 = AtomicU64::new(0);
static TIMEOUT_MS: AtomicU64 = AtomicU64::new(0);
static QUARANTINE: AtomicBool = AtomicBool::new(false);
static LOCK: Mutex<()> = Mutex::new(());
static START: OnceLock<Instant> = OnceLock::new();
static QFILE: OnceLock<PathBuf> = OnceLock::new();
static PENDING: Mutex<Vec<Culprit>> = Mutex::new(Vec::new());
static LOADED: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static MAIN: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Debug)]
pub struct Culprit {
    pub source: String,
    pub first: i32,
    pub last: i32,
    pub at: String,
}

impl Culprit {
    fn line(&self) -> String {
        format!("{}\t{}\t{}", self.source, self.first, self.last)
    }
}

fn now_ms() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

pub fn configure(timeout_secs: u64, quarantine: bool, data_dir: PathBuf) {
    TIMEOUT_MS.store(timeout_secs.saturating_mul(1000), Ordering::Relaxed);
    QUARANTINE.store(quarantine, Ordering::Relaxed);
    let _ = QFILE.set(data_dir.join("lemni_quarantine.txt"));
    now_ms();
    if timeout_secs == 0 {
        return;
    }
    let _ = std::thread::Builder::new().name("lemni-luawatch".into()).spawn(monitor);
}

pub fn quarantine_enabled() -> bool {
    QUARANTINE.load(Ordering::Relaxed)
}

pub fn set_state(l: *mut c_void) {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ARMED.store(false, Ordering::SeqCst);
    let old = STATE.load(Ordering::SeqCst);
    if HOOKED.swap(false, Ordering::SeqCst) && !old.is_null() {
        unsafe { lua_sethook(old, None, 0, 0) };
    }
    STATE.store(l, Ordering::SeqCst);
    MAIN.with(|m| m.set(true));
}

pub fn disarm() {
    ARMED.store(false, Ordering::SeqCst);
}

pub fn beat() {
    BEAT.fetch_add(1, Ordering::Relaxed);
    if !ARMED.load(Ordering::Relaxed) {
        ARMED.store(true, Ordering::Relaxed);
    }
    if HOOKED.load(Ordering::Relaxed) {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let l = STATE.load(Ordering::SeqCst);
        if HOOKED.swap(false, Ordering::SeqCst) && !l.is_null() {
            unsafe { lua_sethook(l, None, 0, 0) };
        }
    }
}

pub fn take_pending() -> Vec<Culprit> {
    let mut p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *p)
}

fn monitor() {
    let mut last = BEAT.load(Ordering::Relaxed);
    let mut since = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let b = BEAT.load(Ordering::Relaxed);
        if b != last || !ARMED.load(Ordering::Relaxed) {
            last = b;
            since = Instant::now();
            continue;
        }
        if HOOKED.load(Ordering::Relaxed) {
            continue;
        }
        let limit = TIMEOUT_MS.load(Ordering::Relaxed);
        if limit == 0 || (since.elapsed().as_millis() as u64) < limit {
            continue;
        }
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let l = STATE.load(Ordering::SeqCst);
        if l.is_null() || !ARMED.load(Ordering::SeqCst) || BEAT.load(Ordering::SeqCst) != b {
            continue;
        }
        TRIP_BEAT.store(b, Ordering::SeqCst);
        TRIP_MS.store(now_ms().saturating_sub(since.elapsed().as_millis() as u64), Ordering::SeqCst);
        FIRST_FIRE.store(0, Ordering::SeqCst);
        HOOKED.store(true, Ordering::SeqCst);
        unsafe { lua_sethook(l, Some(on_hook), LUA_MASKCOUNT, HOOK_COUNT) };
    }
}

unsafe extern "C-unwind" fn on_hook(l: *mut c_void, _ar: *mut LuaDebug) {
    if BEAT.load(Ordering::SeqCst) != TRIP_BEAT.load(Ordering::SeqCst) || !ARMED.load(Ordering::SeqCst) {
        if HOOKED.swap(false, Ordering::SeqCst) {
            lua_sethook(l, None, 0, 0);
        }
        return;
    }
    let now = now_ms();
    let first = FIRST_FIRE.load(Ordering::SeqCst);
    if first == 0 {
        FIRST_FIRE.store(now, Ordering::SeqCst);
        return;
    }
    if now.saturating_sub(first) < GRACE_MS {
        return;
    }
    FIRST_FIRE.store(now, Ordering::SeqCst);
    let secs = now.saturating_sub(TRIP_MS.load(Ordering::SeqCst)) / 1000;
    if let Some(c) = culprit(l) {
        if quarantine_enabled() {
            record(&c);
            PENDING.lock().unwrap_or_else(|e| e.into_inner()).push(c);
        }
    }
    {
        let msg = format!("infinite loop: this Lua code ran for {secs} seconds without returning, Lemni stopped it so the server does not freeze");
        luaL_where(l, 0);
        lua_pushlstring(l, msg.as_ptr() as *const c_char, msg.len());
    }
    lua_concat(l, 2);
    lua_error(l);
}

fn cstr(p: *const c_char) -> &'static [u8] {
    if p.is_null() {
        return b"";
    }
    unsafe { CStr::from_ptr(p).to_bytes() }
}

struct Frame {
    what: Vec<u8>,
    source: Vec<u8>,
    short: Vec<u8>,
    line: i32,
    first: i32,
    last: i32,
}

unsafe fn frames(l: *mut c_void, max: usize) -> Vec<Frame> {
    let mut out = Vec::new();
    if l.is_null() {
        return out;
    }
    for level in 0..max as c_int {
        let mut ar: LuaDebug = std::mem::zeroed();
        if lua_getstack(l, level, &mut ar) == 0 {
            break;
        }
        if lua_getinfo(l, c"Sl".as_ptr(), &mut ar) == 0 {
            break;
        }
        out.push(Frame {
            what: cstr(ar.what).to_vec(),
            source: cstr(ar.source).to_vec(),
            short: cstr(ar.short_src.as_ptr()).to_vec(),
            line: ar.currentline,
            first: ar.linedefined,
            last: ar.lastlinedefined,
        });
    }
    out
}

fn dispatcher(f: &Frame) -> bool {
    if f.source.first() == Some(&b'=') {
        return true;
    }
    let s = String::from_utf8_lossy(&f.source).to_ascii_lowercase();
    s.ends_with("/hook.lua") || s.ends_with("\\hook.lua") || s == "@hook.lua"
}

fn culprit_of(fs: &[Frame]) -> Option<Culprit> {
    let lua_idx: Vec<usize> = (0..fs.len()).filter(|&i| fs[i].what.as_slice() != b"C").collect();
    let at = lua_idx.iter().map(|&i| &fs[i]).find(|f| f.line > 0).map(|f| format!("{}:{}", String::from_utf8_lossy(&f.short), f.line)).unwrap_or_default();
    for (k, &i) in lua_idx.iter().enumerate() {
        let f = &fs[i];
        if dispatcher(f) || f.what.as_slice() == b"main" {
            continue;
        }
        let outer = lua_idx.get(k + 1).map(|&j| &fs[j]);
        if outer.is_none_or(dispatcher) {
            let src = String::from_utf8_lossy(&f.source);
            let src = src.strip_prefix('@').unwrap_or(&src).to_string();
            if !src.to_ascii_lowercase().ends_with(".lua") {
                return None;
            }
            return Some(Culprit { source: src, first: f.first, last: f.last, at });
        }
    }
    None
}

unsafe fn culprit(l: *mut c_void) -> Option<Culprit> {
    culprit_of(&frames(l, 64))
}

fn record(c: &Culprit) {
    let Some(path) = QFILE.get() else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", c.line());
    }
}

pub fn load_quarantine() -> Vec<(String, i32, i32)> {
    let mut out = Vec::new();
    if !quarantine_enabled() {
        return out;
    }
    let Some(path) = QFILE.get() else { return out };
    let Ok(text) = std::fs::read_to_string(path) else { return out };
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        let mut it = line.split('\t');
        if let (Some(s), Some(a), Some(b)) = (it.next(), it.next(), it.next()) {
            if let (Ok(a), Ok(b)) = (a.trim().parse(), b.trim().parse()) {
                if !out.iter().any(|(x, y, z): &(String, i32, i32)| x == s && *y == a && *z == b) {
                    out.push((s.to_string(), a, b));
                }
            }
        }
    }
    LOADED.store(out.len() as u64, Ordering::Relaxed);
    out
}

pub fn quarantine_count() -> u64 {
    LOADED.load(Ordering::Relaxed)
}

pub fn note_added() {
    LOADED.fetch_add(1, Ordering::Relaxed);
}

pub fn crash_report(out: &mut dyn FnMut(&[u8])) {
    if !MAIN.with(|m| m.get()) {
        return;
    }
    let l = STATE.load(Ordering::SeqCst);
    if l.is_null() {
        return;
    }
    let fs = unsafe { frames(l, 24) };
    let all: Vec<&Frame> = fs.iter().filter(|f| f.what.as_slice() != b"C").collect();
    if all.is_empty() {
        return;
    }
    let user: Vec<&Frame> = all.iter().copied().filter(|f| f.source.first() != Some(&b'=')).collect();
    let lua = if user.is_empty() { all } else { user };
    out(b"\n[Lemni] Lua that was running when the server crashed:");
    for f in lua.iter().take(12) {
        out(b"\n[Lemni]   ");
        out(&f.short);
        if f.line > 0 {
            out(format!(":{}", f.line).as_bytes());
        }
    }
    if let Some(c) = culprit_of(&fs) {
        if quarantine_enabled() {
            record(&c);
            out(format!("\n[Lemni] the hook or timer defined at {}:{} was quarantined and will not run after the restart (crash_quarantine in lemni.ini, list in data/lemni_quarantine.txt)", c.source, c.first).as_bytes());
        }
    }
    out(b"\n");
}

pub fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        prev(info);
        let mut s = Vec::new();
        crash_report(&mut |b| s.extend_from_slice(b));
        if !s.is_empty() {
            let _ = std::io::stderr().write_all(&s);
        }
    }));
    #[cfg(windows)]
    win::install();
}

#[cfg(windows)]
mod win {
    use windows_sys::Win32::Foundation::HMODULE;
    use windows_sys::Win32::System::Diagnostics::Debug::{SetUnhandledExceptionFilter, EXCEPTION_POINTERS};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT};

    unsafe extern "system" fn filter(info: *const EXCEPTION_POINTERS) -> i32 {
        let mut s: Vec<u8> = Vec::new();
        if !info.is_null() && !(*info).ExceptionRecord.is_null() {
            let rec = &*(*info).ExceptionRecord;
            let addr = rec.ExceptionAddress as usize;
            s.extend_from_slice(format!("\n[Lemni] crash: exception {:#010x} at {:#x}", rec.ExceptionCode as u32, addr).as_bytes());
            let mut m: HMODULE = std::ptr::null_mut();
            if GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, addr as *const u16, &mut m) != 0 {
                let mut buf = [0u16; 260];
                let n = GetModuleFileNameW(m, buf.as_mut_ptr(), buf.len() as u32) as usize;
                let name = String::from_utf16_lossy(&buf[..n]);
                let short = name.rsplit(['\\', '/']).next().unwrap_or(&name).to_string();
                s.extend_from_slice(format!(" in {}+{:#x}", short, addr - m as usize).as_bytes());
            }
            if rec.ExceptionCode as u32 != 0xC00000FD {
                super::crash_report(&mut |b| s.extend_from_slice(b));
            }
        }
        s.push(b'\n');
        let _ = std::io::Write::write_all(&mut std::io::stderr(), &s);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("lemni_crash.log") {
            let _ = std::io::Write::write_all(&mut f, &s);
        }
        0
    }

    pub fn install() {
        unsafe {
            SetUnhandledExceptionFilter(Some(filter));
        }
    }
}
