use super::lj::{self, lua_State};
use super::pe::{self, Export, Kind};
use super::win;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

pub const MARKER: &str = "lemni_generated_shim";

pub enum Target {
    Addr(usize),
    Zero,
}

pub struct ShimDll {
    pub name: &'static str,
    pub exports: Vec<(String, Kind, Target)>,
}

static OUT: OnceLock<crate::Output> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();

pub fn set_output(out: crate::Output) {
    let _ = OUT.set(out);
    START.get_or_init(Instant::now);
}

fn emit(s: &str) {
    match OUT.get() {
        Some(o) => o(s),
        None => eprint!("{s}"),
    }
}

unsafe extern "C-unwind" fn newmetatable_type(L: *mut lua_State, name: *const c_char, ty: c_int) -> c_int {
    lj::lua_getfield(L, lj::LUA_REGISTRYINDEX, name);
    if lj::lua_type(L, -1) != lj::LUA_TNIL {
        return 0;
    }
    lj::pop(L, 1);
    lj::lua_createtable(L, 0, 2);
    lj::lua_pushstring(L, name);
    lj::lua_setfield(L, -2, c"MetaName".as_ptr());
    lj::lua_pushinteger(L, ty as isize);
    lj::lua_setfield(L, -2, c"MetaID".as_ptr());
    lj::lua_pushvalue(L, -1);
    lj::lua_setfield(L, lj::LUA_REGISTRYINDEX, name);
    super::luabase::register_meta_from_c(L, name, ty);
    1
}

unsafe extern "C-unwind" fn resume_real(L: *mut lua_State, narg: c_int) -> c_int {
    lj::lua_resume(L, narg)
}

unsafe extern "C" fn create_interface(_name: *const c_char, ret: *mut c_int) -> *mut c_void {
    if !ret.is_null() {
        *ret = 1;
    }
    std::ptr::null_mut()
}

unsafe extern "C-unwind" fn advanced_error_reporter(L: *mut lua_State) -> c_int {
    let msg = lj::lua_tolstring(L, 1, std::ptr::null_mut());
    lj::luaL_traceback(L, L, msg, 1);
    1
}

unsafe extern "C" fn tier0_msg(fmt: *const c_char, va: *const u64) {
    emit(&printf(fmt, va));
}

unsafe extern "C" fn tier0_warning(fmt: *const c_char, va: *const u64) {
    emit(&printf(fmt, va));
}

unsafe extern "C" fn tier0_error(fmt: *const c_char, va: *const u64) {
    emit(&format!("[ERROR] {}", printf(fmt, va)));
}

unsafe extern "C" fn tier0_color_msg(_color: *const u8, fmt: *const c_char, va: *const u64) {
    emit(&printf(fmt, va));
}

unsafe extern "C" fn tier0_dev_msg_level(_level: c_int, fmt: *const c_char, va: *const u64) {
    emit(&printf(fmt, va));
}

extern "C" fn plat_float_time() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

extern "C" fn plat_ms_time() -> u32 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u32
}

extern "C" fn plat_us_time() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_micros() as u64
}

extern "C" fn thread_get_current_id() -> u32 {
    win::current_thread_id()
}

extern "C" fn thread_sleep(ms: u32) {
    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
}

pub fn lua_shared() -> ShimDll {
    let mut exports: Vec<(String, Kind, Target)> = lj::api_exports().into_iter().map(|(n, a)| (n.to_string(), Kind::Jump, Target::Addr(a))).collect();
    let version = exports.iter().find(|e| e.0 == "luaJIT_version_2_1_ROLLING").map(|e| match e.2 {
        Target::Addr(a) => a,
        Target::Zero => 0,
    });
    if let Some(v) = version {
        exports.push(("luaJIT_version_2_1_0_beta3".into(), Kind::Jump, Target::Addr(v)));
    }
    exports.push(("luaL_newmetatable_type".into(), Kind::Jump, Target::Addr(newmetatable_type as *const () as usize)));
    exports.push(("lua_resume_real".into(), Kind::Jump, Target::Addr(resume_real as *const () as usize)));
    exports.push(("CreateInterface".into(), Kind::Jump, Target::Addr(create_interface as *const () as usize)));
    exports.push(("?AdvancedLuaErrorReporter@@YAHPEAUlua_State@@@Z".into(), Kind::Jump, Target::Addr(advanced_error_reporter as *const () as usize)));
    exports.push(("?g_pFullFileSystem@@3PEAVIFileSystem@@EA".into(), Kind::Data, Target::Zero));
    exports.push(("cvar".into(), Kind::Data, Target::Zero));
    exports.push((MARKER.into(), Kind::Data, Target::Zero));
    ShimDll { name: "lua_shared.dll", exports }
}

pub fn tier0() -> ShimDll {
    let v0 = |n: &str, f: usize| (n.to_string(), Kind::VarArgs(0), Target::Addr(f));
    let exports = vec![
        v0("Msg", tier0_msg as *const () as usize),
        v0("Warning", tier0_warning as *const () as usize),
        v0("DevMsg", tier0_msg as *const () as usize),
        v0("DevWarning", tier0_warning as *const () as usize),
        v0("ConDMsg", tier0_msg as *const () as usize),
        v0("Error", tier0_error as *const () as usize),
        v0("?ConMsg@@YAXPEBDZZ", tier0_msg as *const () as usize),
        v0("?ConDMsg@@YAXPEBDZZ", tier0_msg as *const () as usize),
        v0("?ConWarning@@YAXPEBDZZ", tier0_warning as *const () as usize),
        ("?ConColorMsg@@YAXAEBVColor@@PEBDZZ".into(), Kind::VarArgs(1), Target::Addr(tier0_color_msg as *const () as usize)),
        ("?DevMsg@@YAXHPEBDZZ".into(), Kind::VarArgs(1), Target::Addr(tier0_dev_msg_level as *const () as usize)),
        ("?DevWarning@@YAXHPEBDZZ".into(), Kind::VarArgs(1), Target::Addr(tier0_dev_msg_level as *const () as usize)),
        ("Plat_FloatTime".into(), Kind::Jump, Target::Addr(plat_float_time as *const () as usize)),
        ("Plat_MSTime".into(), Kind::Jump, Target::Addr(plat_ms_time as *const () as usize)),
        ("Plat_USTime".into(), Kind::Jump, Target::Addr(plat_us_time as *const () as usize)),
        ("ThreadGetCurrentId".into(), Kind::Jump, Target::Addr(thread_get_current_id as *const () as usize)),
        ("ThreadSleep".into(), Kind::Jump, Target::Addr(thread_sleep as *const () as usize)),
        (MARKER.into(), Kind::Data, Target::Zero),
    ];
    ShimDll { name: "tier0.dll", exports }
}

fn candidate_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = std::env::var_os("LEMNI_SHIM_DIR") {
        v.push(PathBuf::from(d));
    }
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        v.push(d);
    }
    v.push(std::env::temp_dir().join("lemni_native"));
    v
}

fn ours(data: &[u8]) -> bool {
    data.windows(MARKER.len()).any(|w| w == MARKER.as_bytes())
}

fn place(name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let mut errs = Vec::new();
    for dir in candidate_dirs() {
        let path = dir.join(name);
        match std::fs::read(&path) {
            Ok(existing) if existing == bytes => return Ok(path),
            Ok(existing) if !ours(&existing) => {
                errs.push(format!("{} exists and is not a lemni shim", path.display()));
                continue;
            }
            _ => {}
        }
        let _ = std::fs::create_dir_all(&dir);
        let tmp = dir.join(format!("{name}.{}.tmp", std::process::id()));
        match std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, &path)) {
            Ok(()) => return Ok(path),
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                errs.push(format!("{}: {e}", path.display()));
            }
        }
    }
    Err(errs.join("; "))
}

pub struct Loaded {
    pub path: PathBuf,
}

pub fn install(dll: &ShimDll) -> Result<Loaded, String> {
    let list: Vec<Export> = dll.exports.iter().map(|(n, k, _)| Export { name: n.clone(), kind: *k }).collect();
    let img = pe::build(dll.name, &list);
    let short = dll.name.trim_end_matches(".dll");
    if let Some(h) = win::module_handle(dll.name) {
        let path = win::module_path(h).unwrap_or_default();
        let data = std::fs::read(&path).unwrap_or_default();
        if !ours(&data) {
            return Err(format!("a foreign {} is already loaded from {}", dll.name, path.display()));
        }
        unsafe { fill(h, &img, dll) };
        return Ok(Loaded { path });
    }
    let path = place(dll.name, &img.bytes).map_err(|e| format!("cannot write {short} shim: {e}"))?;
    let h = win::load_library(&path, false)?;
    unsafe { fill(h, &img, dll) };
    Ok(Loaded { path })
}

unsafe fn fill(h: *mut c_void, img: &pe::Image, dll: &ShimDll) {
    let slots = (h as usize + img.slots_rva as usize) as *mut usize;
    for (i, (_, _, t)) in dll.exports.iter().enumerate().take(img.slot_count) {
        *slots.add(i) = match t {
            Target::Addr(a) => *a,
            Target::Zero => 0,
        };
    }
}

unsafe fn arg_u64(va: &mut *const u64) -> u64 {
    let v = **va;
    *va = va.add(1);
    v
}

pub unsafe fn printf(fmt: *const c_char, va: *const u64) -> String {
    if fmt.is_null() {
        return String::new();
    }
    let f = CStr::from_ptr(fmt).to_bytes();
    let mut va = va;
    let mut out = String::new();
    let mut i = 0;
    while i < f.len() {
        let c = f[i];
        if c != b'%' {
            let start = i;
            while i < f.len() && f[i] != b'%' {
                i += 1;
            }
            out.push_str(&String::from_utf8_lossy(&f[start..i]));
            continue;
        }
        i += 1;
        if i >= f.len() {
            break;
        }
        if f[i] == b'%' {
            out.push('%');
            i += 1;
            continue;
        }
        let (mut left, mut plus, mut space, mut zero, mut alt) = (false, false, false, false, false);
        while i < f.len() {
            match f[i] {
                b'-' => left = true,
                b'+' => plus = true,
                b' ' => space = true,
                b'0' => zero = true,
                b'#' => alt = true,
                _ => break,
            }
            i += 1;
        }
        let mut width: usize = 0;
        if i < f.len() && f[i] == b'*' {
            let w = arg_u64(&mut va) as i32;
            if w < 0 {
                left = true;
            }
            width = w.unsigned_abs() as usize;
            i += 1;
        } else {
            while i < f.len() && f[i].is_ascii_digit() {
                width = width * 10 + (f[i] - b'0') as usize;
                i += 1;
            }
        }
        let mut prec: Option<usize> = None;
        if i < f.len() && f[i] == b'.' {
            i += 1;
            let mut p = 0usize;
            if i < f.len() && f[i] == b'*' {
                let v = arg_u64(&mut va) as i32;
                p = v.max(0) as usize;
                i += 1;
            } else {
                while i < f.len() && f[i].is_ascii_digit() {
                    p = p * 10 + (f[i] - b'0') as usize;
                    i += 1;
                }
            }
            prec = Some(p);
        }
        let mut size = 4u8;
        while i < f.len() {
            match f[i] {
                b'h' => size = if size == 2 { 1 } else { 2 },
                b'l' | b'L' | b'q' | b'j' | b'z' | b't' => size = 8,
                b'I' => {
                    if f[i + 1..].starts_with(b"64") {
                        i += 2;
                        size = 8;
                    } else if f[i + 1..].starts_with(b"32") {
                        i += 2;
                        size = 4;
                    } else {
                        size = 8;
                    }
                }
                _ => break,
            }
            i += 1;
        }
        if i >= f.len() {
            break;
        }
        let conv = f[i];
        i += 1;
        let mut neg = false;
        let body: String = match conv {
            b'd' | b'i' => {
                let raw = arg_u64(&mut va);
                let v: i64 = match size {
                    1 => raw as i8 as i64,
                    2 => raw as i16 as i64,
                    4 => raw as i32 as i64,
                    _ => raw as i64,
                };
                neg = v < 0;
                let mut s = v.unsigned_abs().to_string();
                if let Some(p) = prec {
                    while s.len() < p {
                        s.insert(0, '0');
                    }
                }
                s
            }
            b'u' | b'x' | b'X' | b'o' => {
                let raw = arg_u64(&mut va);
                let v: u64 = match size {
                    1 => raw as u8 as u64,
                    2 => raw as u16 as u64,
                    4 => raw as u32 as u64,
                    _ => raw,
                };
                let mut s = match conv {
                    b'u' => v.to_string(),
                    b'x' => format!("{v:x}"),
                    b'X' => format!("{v:X}"),
                    _ => format!("{v:o}"),
                };
                if let Some(p) = prec {
                    while s.len() < p {
                        s.insert(0, '0');
                    }
                }
                if alt && v != 0 {
                    s = match conv {
                        b'x' => format!("0x{s}"),
                        b'X' => format!("0X{s}"),
                        b'o' => format!("0{s}"),
                        _ => s,
                    };
                }
                s
            }
            b'c' => ((arg_u64(&mut va) as u8) as char).to_string(),
            b's' => {
                let p = arg_u64(&mut va) as *const c_char;
                let s = if p.is_null() { "(null)".to_string() } else { CStr::from_ptr(p).to_string_lossy().into_owned() };
                match prec {
                    Some(n) => s.chars().take(n).collect(),
                    None => s,
                }
            }
            b'p' => format!("{:016X}", arg_u64(&mut va)),
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => {
                let v = f64::from_bits(arg_u64(&mut va));
                neg = v.is_sign_negative() && !v.is_nan();
                let a = v.abs();
                let p = prec.unwrap_or(6);
                match conv {
                    b'f' | b'F' => format!("{a:.p$}"),
                    b'e' => fmt_exp(a, p, false),
                    b'E' => fmt_exp(a, p, true),
                    _ => fmt_g(a, p.max(1), conv == b'G', alt),
                }
            }
            b'n' => {
                arg_u64(&mut va);
                String::new()
            }
            other => format!("%{}", other as char),
        };
        let sign = if neg {
            "-"
        } else if plus && matches!(conv, b'd' | b'i' | b'f' | b'F' | b'e' | b'E' | b'g' | b'G') {
            "+"
        } else if space && matches!(conv, b'd' | b'i' | b'f' | b'F' | b'e' | b'E' | b'g' | b'G') {
            " "
        } else {
            ""
        };
        let len = sign.len() + body.chars().count();
        if len >= width {
            out.push_str(sign);
            out.push_str(&body);
        } else if left {
            out.push_str(sign);
            out.push_str(&body);
            out.push_str(&" ".repeat(width - len));
        } else if zero && !matches!(conv, b's' | b'c') && !(prec.is_some() && matches!(conv, b'd' | b'i' | b'u' | b'x' | b'X' | b'o')) {
            out.push_str(sign);
            out.push_str(&"0".repeat(width - len));
            out.push_str(&body);
        } else {
            out.push_str(&" ".repeat(width - len));
            out.push_str(sign);
            out.push_str(&body);
        }
    }
    out
}

fn fmt_exp(v: f64, p: usize, upper: bool) -> String {
    let s = format!("{v:.p$e}");
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    let ev: i32 = e.parse().unwrap_or(0);
    let r = format!("{m}e{}{:02}", if ev < 0 { '-' } else { '+' }, ev.abs());
    if upper {
        r.to_uppercase()
    } else {
        r
    }
}

fn fmt_g(v: f64, p: usize, upper: bool, alt: bool) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if !v.is_finite() {
        let s = if v.is_nan() { "nan" } else { "inf" };
        return if upper { s.to_uppercase() } else { s.into() };
    }
    let exp = v.log10().floor() as i32;
    let mut s = if exp < -4 || exp >= p as i32 {
        let s = fmt_exp(v, p - 1, upper);
        if alt {
            s
        } else {
            let (m, e) = s.split_once(if upper { 'E' } else { 'e' }).map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((s.clone(), String::new()));
            let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.').to_string() } else { m };
            return format!("{m}{}{e}", if upper { 'E' } else { 'e' });
        }
    } else {
        let dec = (p as i32 - 1 - exp).max(0) as usize;
        format!("{v:.dec$}")
    };
    if !alt && s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    s
}
