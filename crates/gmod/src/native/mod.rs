#![allow(non_snake_case)]

pub mod api;

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub mod elf;
#[cfg(any(windows, target_os = "linux"))]
mod imp;
#[cfg(any(windows, target_os = "linux"))]
pub mod glua_api;
#[cfg(any(windows, target_os = "linux"))]
pub mod lj;
#[cfg(any(windows, target_os = "linux"))]
pub mod luabase;
#[cfg(windows)]
pub mod pe;
#[cfg(windows)]
pub mod shim;
#[cfg(target_os = "linux")]
mod unix;
#[cfg(target_os = "linux")]
pub mod unixshim;
#[cfg(windows)]
mod win;

use mlua::{Lua, MultiValue};
use std::path::Path;

#[cfg(any(windows, target_os = "linux"))]
pub fn require(lua: &Lua, name: &str, path: &Path) -> mlua::Result<MultiValue> {
    imp::require(lua, name, path)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn require(_lua: &Lua, name: &str, _path: &Path) -> mlua::Result<MultiValue> {
    Err(mlua::Error::runtime(format!("Couldn't load module library! ({name}: binary modules are not supported on this platform)")))
}

#[cfg(any(windows, target_os = "linux"))]
pub fn prepare(lua: &Lua) {
    imp::prepare(lua)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn prepare(_lua: &Lua) {}

#[cfg(any(windows, target_os = "linux"))]
pub fn shutdown(lua: &Lua) {
    imp::shutdown(lua)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn shutdown(_lua: &Lua) {}

#[cfg(any(windows, target_os = "linux"))]
pub fn loaded_modules(lua: &Lua) -> Vec<String> {
    imp::loaded_modules(lua)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn loaded_modules(_lua: &Lua) -> Vec<String> {
    Vec::new()
}

#[cfg(target_os = "linux")]
pub fn preload_aliases() -> Result<(), String> {
    unixshim::preload_aliases()
}

#[cfg(not(target_os = "linux"))]
pub fn preload_aliases() -> Result<(), String> {
    Ok(())
}

pub fn binary_module_path(name: &str) -> String {
    if cfg!(windows) {
        format!("lua/bin/gmsv_{name}_win64.dll")
    } else {
        format!("lua/bin/gmsv_{name}_linux64.dll")
    }
}
