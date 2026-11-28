#![allow(non_snake_case)]

#[cfg(windows)]
mod imp;
#[cfg(windows)]
pub mod lj;
#[cfg(windows)]
pub mod luabase;
#[cfg(windows)]
pub mod pe;
#[cfg(windows)]
pub mod shim;
#[cfg(windows)]
mod win;

use mlua::{Lua, MultiValue};
use std::path::Path;

#[cfg(windows)]
pub fn require(lua: &Lua, name: &str, path: &Path) -> mlua::Result<MultiValue> {
    imp::require(lua, name, path)
}

#[cfg(not(windows))]
pub fn require(_lua: &Lua, name: &str, _path: &Path) -> mlua::Result<MultiValue> {
    Err(mlua::Error::runtime(format!("Couldn't load module library! ({name}: binary modules are only supported on Windows)")))
}

#[cfg(windows)]
pub fn prepare(lua: &Lua) {
    imp::prepare(lua)
}

#[cfg(not(windows))]
pub fn prepare(_lua: &Lua) {}

#[cfg(windows)]
pub fn shutdown(lua: &Lua) {
    imp::shutdown(lua)
}

#[cfg(not(windows))]
pub fn shutdown(_lua: &Lua) {}

#[cfg(windows)]
pub fn loaded_modules(lua: &Lua) -> Vec<String> {
    imp::loaded_modules(lua)
}

#[cfg(not(windows))]
pub fn loaded_modules(_lua: &Lua) -> Vec<String> {
    Vec::new()
}

pub fn binary_module_path(name: &str) -> String {
    if cfg!(windows) {
        format!("lua/bin/gmsv_{name}_win64.dll")
    } else {
        format!("lua/bin/gmsv_{name}_linux64.dll")
    }
}
