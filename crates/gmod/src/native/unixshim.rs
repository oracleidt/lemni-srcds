use super::elf;
use super::lj::{self, lua_State};
use super::unix;
use std::collections::HashSet;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

unsafe extern "C" {
    fn lemni_native_set_emit(emit: extern "C" fn(*const c_char, c_int));
    fn lemni_t0_msg();
    fn lemni_t0_warning();
    fn lemni_t0_error();
    fn lemni_t0_color_msg();
    fn lemni_t0_dev_msg_level();
    fn lemni_t0_dev_warning_level();
    fn lemni_plat_float_time();
    fn lemni_plat_ms_time();
    fn lemni_plat_us_time();
    fn lemni_thread_get_current_id();
    fn lemni_thread_sleep();
}

static OUT: OnceLock<crate::Output> = OnceLock::new();
static LOADED: Mutex<Option<HashSet<String>>> = Mutex::new(None);

extern "C" fn emit(text: *const c_char, level: c_int) {
    if text.is_null() {
        return;
    }
    let s = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    let line = if level >= 2 { format!("[ERROR] {s}") } else { s.into_owned() };
    match OUT.get() {
        Some(o) => o(&line),
        None => eprint!("{line}"),
    }
}

pub fn set_output(out: crate::Output) {
    let _ = OUT.set(out);
    unsafe { lemni_native_set_emit(emit) };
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

unsafe extern "C-unwind" fn setlevel(_from: *mut lua_State, _to: *mut lua_State) {}

unsafe extern "C-unwind" fn advanced_error_reporter(L: *mut lua_State) -> c_int {
    let msg = lj::lua_tolstring(L, 1, std::ptr::null_mut());
    lj::luaL_traceback(L, L, msg, 1);
    1
}

pub fn exports() -> (Vec<(String, usize)>, Vec<String>) {
    let mut funcs: Vec<(String, usize)> = lj::api_exports().into_iter().map(|(n, a)| (n.to_string(), a)).collect();
    if let Some(v) = funcs.iter().find(|e| e.0 == "luaJIT_version_2_1_ROLLING").map(|e| e.1) {
        funcs.push(("luaJIT_version_2_1_0_beta3".into(), v));
        funcs.push(("luaJIT_version_2_0_4".into(), v));
    }
    funcs.push(("lua_setlevel".into(), setlevel as *const () as usize));
    let f = |n: &str, a: usize| (n.to_string(), a);
    funcs.extend([
        f("luaL_newmetatable_type", newmetatable_type as *const () as usize),
        f("lua_resume_real", resume_real as *const () as usize),
        f("CreateInterface", create_interface as *const () as usize),
        f("_Z23AdvancedLuaErrorReporterP9lua_State", advanced_error_reporter as *const () as usize),
        f("Msg", lemni_t0_msg as *const () as usize),
        f("Warning", lemni_t0_warning as *const () as usize),
        f("DevMsg", lemni_t0_msg as *const () as usize),
        f("DevWarning", lemni_t0_warning as *const () as usize),
        f("ConDMsg", lemni_t0_msg as *const () as usize),
        f("Error", lemni_t0_error as *const () as usize),
        f("_Z6ConMsgPKcz", lemni_t0_msg as *const () as usize),
        f("_Z7ConDMsgPKcz", lemni_t0_msg as *const () as usize),
        f("_Z10ConWarningPKcz", lemni_t0_warning as *const () as usize),
        f("_Z11ConColorMsgRK5ColorPKcz", lemni_t0_color_msg as *const () as usize),
        f("_Z6DevMsgiPKcz", lemni_t0_dev_msg_level as *const () as usize),
        f("_Z10DevWarningiPKcz", lemni_t0_dev_warning_level as *const () as usize),
        f("Plat_FloatTime", lemni_plat_float_time as *const () as usize),
        f("Plat_MSTime", lemni_plat_ms_time as *const () as usize),
        f("Plat_USTime", lemni_plat_us_time as *const () as usize),
        f("ThreadGetCurrentId", lemni_thread_get_current_id as *const () as usize),
        f("ThreadSleep", lemni_thread_sleep as *const () as usize),
    ]);
    let datas = vec!["g_pFullFileSystem".to_string(), "cvar".to_string()];
    (funcs, datas)
}

pub fn wants_stub(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("lua_shared") || n.starts_with("liblua_shared") || n.contains("tier0") || n.contains("vstdlib")
}

fn candidate_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = std::env::var_os("LEMNI_SHIM_DIR") {
        v.push(PathBuf::from(d));
    }
    v.push(std::env::temp_dir().join("lemni_native"));
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("lemni_native"))) {
        v.push(d);
    }
    v
}

fn place(name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let mut errs = Vec::new();
    for dir in candidate_dirs() {
        let path = dir.join(name);
        if std::fs::read(&path).map(|d| d == bytes).unwrap_or(false) {
            return Ok(path);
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

fn ensure_stub(soname: &str) -> Result<(), String> {
    let mut g = LOADED.lock().unwrap_or_else(|p| p.into_inner());
    let set = g.get_or_insert_with(HashSet::new);
    if set.contains(soname) {
        return Ok(());
    }
    let (funcs, datas) = exports();
    let names: Vec<String> = funcs.iter().map(|f| f.0.clone()).collect();
    let img = elf::build(soname, &names, &datas);
    let path = place(soname, &img.bytes).map_err(|e| format!("cannot write the {soname} stub: {e}"))?;
    let h = unix::open(&path, unix::RTLD_NOW | unix::RTLD_LOCAL).map_err(|e| format!("cannot load the {soname} stub: {e}"))?;
    let slots = unix::proc_address(h, c"lemni_slots").ok_or_else(|| format!("the {soname} stub has no slot table"))? as *mut usize;
    for (i, (_, addr)) in funcs.iter().enumerate() {
        unsafe { *slots.add(i) = *addr };
    }
    tracing::debug!("native stub {soname} at {}", path.display());
    set.insert(soname.to_string());
    Ok(())
}

const ALIASES: [&str; 6] = ["bin/linux64/lua_shared.so", "bin/linux64/lua_shared_client.so", "bin/lua_shared.so", "bin/lua_shared_srv.so", "garrysmod/bin/lua_shared.so", "garrysmod/bin/lua_shared_srv.so"];

pub fn preload_aliases() -> Result<(), String> {
    let (funcs, datas) = exports();
    let names: Vec<String> = funcs.iter().map(|f| f.0.clone()).collect();
    let img = elf::build("lua_shared.so", &names, &datas);
    let mut base = None;
    let mut errs = Vec::new();
    for dir in candidate_dirs() {
        let b = dir.join("alias");
        let mut ok = true;
        for rel in ALIASES {
            let path = b.join(rel);
            if std::fs::read(&path).map(|d| d == img.bytes).unwrap_or(false) {
                continue;
            }
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
            if let Err(e) = std::fs::write(&tmp, &img.bytes).and_then(|_| std::fs::rename(&tmp, &path)) {
                let _ = std::fs::remove_file(&tmp);
                errs.push(format!("{}: {e}", path.display()));
                ok = false;
                break;
            }
        }
        if ok {
            base = Some(b);
            break;
        }
    }
    let base = base.ok_or_else(|| format!("cannot write the lua_shared aliases: {}", errs.join("; ")))?;
    let old = std::env::current_dir().map_err(|e| format!("cannot read the working directory: {e}"))?;
    std::env::set_current_dir(&base).map_err(|e| format!("cannot enter {}: {e}", base.display()))?;
    let mut result = Ok(());
    for rel in ALIASES {
        match unix::open(Path::new(rel), unix::RTLD_NOW | unix::RTLD_LOCAL) {
            Ok(h) => match unix::proc_address(h, c"lemni_slots") {
                Some(slots) => {
                    let slots = slots as *mut usize;
                    for (i, (_, addr)) in funcs.iter().enumerate() {
                        unsafe { *slots.add(i) = *addr };
                    }
                }
                None => result = Err(format!("the {rel} alias has no slot table")),
            },
            Err(e) => result = Err(format!("cannot load the {rel} alias: {e}")),
        }
    }
    let _ = std::env::set_current_dir(&old);
    result
}

pub fn prepare_for(module: &Path) -> Result<(), String> {
    let data = std::fs::read(module).map_err(|e| format!("cannot read {}: {e}", module.display()))?;
    let needed = elf::needed(&data)?;
    for n in needed.iter().filter(|n| wants_stub(n)) {
        ensure_stub(n)?;
    }
    Ok(())
}
