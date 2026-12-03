use super::lj::{self, lua_CFunction, lua_State};
use super::luabase::LuaBase;
#[cfg(windows)]
use super::{shim, win as sys};
#[cfg(target_os = "linux")]
use super::{unix as sys, unixshim};
use mlua::{Lua, MultiValue};
use std::ffi::c_int;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::sync::OnceLock;

struct Module {
    name: String,
    path: PathBuf,
    close: Option<lua_CFunction>,
}

struct Native {
    lb: *mut LuaBase,
    modules: Vec<Module>,
    handles: Vec<usize>,
}

unsafe impl Send for Native {}

impl Drop for Native {
    fn drop(&mut self) {
        if !crate::env_flag("LEMNI_NATIVE_KEEP_LOADED") {
            for h in self.handles.drain(..).rev() {
                sys::free_library(h);
            }
        }
        if !self.lb.is_null() {
            drop(unsafe { Box::from_raw(self.lb) });
            self.lb = std::ptr::null_mut();
        }
    }
}

#[cfg(windows)]
static SHIMS: OnceLock<Result<Vec<PathBuf>, String>> = OnceLock::new();

#[cfg(windows)]
fn install_shims(lua: &Lua, _module: &Path) -> Result<(), String> {
    let out = crate::ctx(lua).shared.lock().out.clone();
    shim::set_output(out);
    let r = SHIMS.get_or_init(|| {
        let mut paths = Vec::new();
        paths.push(shim::install(&shim::lua_shared())?.path);
        match shim::install(&shim::tier0()) {
            Ok(l) => paths.push(l.path),
            Err(e) => tracing::warn!("tier0 shim unavailable: {e}"),
        }
        Ok(paths)
    });
    match r {
        Ok(paths) => {
            tracing::debug!("native shims: {paths:?}");
            Ok(())
        }
        Err(e) => Err(e.clone()),
    }
}

#[cfg(target_os = "linux")]
fn install_shims(lua: &Lua, module: &Path) -> Result<(), String> {
    let out = crate::ctx(lua).shared.lock().out.clone();
    unixshim::set_output(out);
    unixshim::prepare_for(module)
}

pub fn prepare(lua: &Lua) {
    if lua.app_data_ref::<Native>().is_none() {
        lua.set_app_data(Native { lb: std::ptr::null_mut(), modules: Vec::new(), handles: Vec::new() });
    }
}

fn luabase(lua: &Lua) -> Result<*mut LuaBase, String> {
    if let Some(n) = lua.app_data_ref::<Native>() {
        if !n.lb.is_null() {
            return Ok(n.lb);
        }
    }
    let mut made: Result<*mut LuaBase, String> = Err("luabase init did not run".into());
    let r = unsafe {
        lua.exec_raw::<()>((), |L| {
            made = LuaBase::create(L as *mut lua_State).map(|b| Box::into_raw(b));
        })
    };
    if let Err(e) = r {
        return Err(format!("luabase init failed: {e}"));
    }
    let lb = made?;
    if let Some(mut n) = lua.app_data_mut::<Native>() {
        n.lb = lb;
    } else {
        lua.set_app_data(Native { lb, modules: Vec::new(), handles: Vec::new() });
    }
    Ok(lb)
}

unsafe extern "C-unwind" fn traceback_handler(L: *mut lua_State) -> c_int {
    let msg = lj::lua_tolstring(L, 1, std::ptr::null_mut());
    if msg.is_null() {
        lj::lua_pushvalue(L, 1);
        return 1;
    }
    lj::luaL_traceback(L, L, msg, 1);
    1
}

unsafe fn protected_call(L: *mut lua_State, lb: *mut LuaBase, f: lua_CFunction, nres: c_int) -> Result<(), String> {
    let prev = (*lb).state;
    (*lb).state = L;
    lj::lua_pushcclosure(L, traceback_handler, 0);
    let eh = lj::lua_gettop(L);
    lj::lua_pushcclosure(L, f, 0);
    let rc = lj::lua_pcall(L, 0, nres, eh);
    (*lb).state = prev;
    if rc != 0 {
        let msg = lj::to_string_lossy(L, -1);
        lj::lua_settop(L, eh - 1);
        return Err(msg);
    }
    lj::lua_remove(L, eh);
    Ok(())
}

pub fn require(lua: &Lua, name: &str, path: &Path) -> mlua::Result<MultiValue> {
    let fail = |why: String| mlua::Error::runtime(format!("Couldn't load module library! ({name}: {why})"));
    install_shims(lua, path).map_err(|e| fail(e))?;
    let lb = luabase(lua).map_err(|e| fail(e))?;
    let handle = sys::load_library(path, true).map_err(|e| fail(e))?;
    if let Some(n) = lua.app_data_mut::<Native>().as_deref_mut() {
        n.handles.push(handle as usize);
    }
    let open = sys::proc_address(handle, c"gmod13_open").ok_or_else(|| mlua::Error::runtime(format!("Couldn't find module function gmod13_open ({name})")))?;
    if let Some(lo) = sys::proc_address(handle, c"lemni_open") {
        super::api::bind(lua);
        let lo: unsafe extern "C" fn(*const super::api::LemniApi) -> std::ffi::c_int = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(*const super::api::LemniApi) -> std::ffi::c_int>(lo) };
        let rc = std::panic::catch_unwind(|| unsafe { lo(super::api::api_ptr()) }).unwrap_or(-1);
        if rc != 0 {
            return Err(fail(format!("lemni_open returned {rc}")));
        }
        tracing::info!("binary module {name} uses the Lemni native API v{}", super::api::API_VERSION);
    }
    let close = sys::proc_address(handle, c"gmod13_close");
    let open: lua_CFunction = unsafe { std::mem::transmute::<usize, lua_CFunction>(open) };
    let close: Option<lua_CFunction> = close.map(|c| unsafe { std::mem::transmute::<usize, lua_CFunction>(c) });
    let mut err: Option<String> = None;
    let res = unsafe {
        lua.exec_raw::<MultiValue>((), |L| {
            if let Err(e) = protected_call(L as *mut lua_State, lb, open, lj::LUA_MULTRET) {
                err = Some(e);
            }
        })
    }?;
    if let Some(e) = err {
        return Err(mlua::Error::runtime(e));
    }
    if let Some(n) = lua.app_data_mut::<Native>().as_deref_mut() {
        n.modules.push(Module { name: name.to_string(), path: path.to_path_buf(), close });
    }
    tracing::info!("loaded binary module {name} from {}", path.display());
    Ok(res)
}

pub fn loaded_modules(lua: &Lua) -> Vec<String> {
    lua.app_data_ref::<Native>().map(|n| n.modules.iter().map(|m| format!("{} ({})", m.name, m.path.display())).collect()).unwrap_or_default()
}

pub fn shutdown(lua: &Lua) {
    let (lb, mods) = match lua.app_data_mut::<Native>().as_deref_mut() {
        Some(n) => (n.lb, std::mem::take(&mut n.modules)),
        None => return,
    };
    for m in mods.iter().rev() {
        let Some(close) = m.close else { continue };
        let mut err: Option<String> = None;
        let r = unsafe {
            lua.exec_raw::<()>((), |L| {
                if let Err(e) = protected_call(L as *mut lua_State, lb, close, 0) {
                    err = Some(e);
                }
            })
        };
        let msg = match (r, err) {
            (Err(e), _) => Some(e.to_string()),
            (_, Some(e)) => Some(e),
            _ => None,
        };
        if let Some(e) = msg {
            crate::ctx(lua).print(&format!("\n[ERROR] gmod13_close of {} failed: {e}\n", m.name));
        }
    }
}
