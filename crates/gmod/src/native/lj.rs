#![allow(non_camel_case_types, clashing_extern_declarations)]

use std::ffi::{c_char, c_int, c_void};

pub enum lua_State {}
pub type lua_CFunction = unsafe extern "C-unwind" fn(*mut lua_State) -> c_int;

pub const LUA_REGISTRYINDEX: c_int = -10000;
pub const LUA_ENVIRONINDEX: c_int = -10001;
pub const LUA_GLOBALSINDEX: c_int = -10002;
pub const LUA_MULTRET: c_int = -1;
pub const LUA_TNONE: c_int = -1;
pub const LUA_TNIL: c_int = 0;
pub const LUA_TNUMBER: c_int = 3;
pub const LUA_TSTRING: c_int = 4;
pub const LUA_TTABLE: c_int = 5;
pub const LUA_TUSERDATA: c_int = 7;
pub const LUA_TCDATA: c_int = 10;

extern "C-unwind" {
    pub fn lua_gettop(L: *mut lua_State) -> c_int;
    pub fn lua_settop(L: *mut lua_State, idx: c_int);
    pub fn lua_pushvalue(L: *mut lua_State, idx: c_int);
    pub fn lua_remove(L: *mut lua_State, idx: c_int);
    pub fn lua_insert(L: *mut lua_State, idx: c_int);
    pub fn lua_type(L: *mut lua_State, idx: c_int) -> c_int;
    pub fn lua_equal(L: *mut lua_State, a: c_int, b: c_int) -> c_int;
    pub fn lua_rawequal(L: *mut lua_State, a: c_int, b: c_int) -> c_int;
    pub fn lua_tonumber(L: *mut lua_State, idx: c_int) -> f64;
    pub fn lua_toboolean(L: *mut lua_State, idx: c_int) -> c_int;
    pub fn lua_tolstring(L: *mut lua_State, idx: c_int, len: *mut usize) -> *const c_char;
    pub fn lua_objlen(L: *mut lua_State, idx: c_int) -> usize;
    pub fn lua_tocfunction(L: *mut lua_State, idx: c_int) -> Option<lua_CFunction>;
    pub fn lua_touserdata(L: *mut lua_State, idx: c_int) -> *mut c_void;
    pub fn lua_topointer(L: *mut lua_State, idx: c_int) -> *const c_void;
    pub fn lua_pushnil(L: *mut lua_State);
    pub fn lua_pushnumber(L: *mut lua_State, n: f64);
    pub fn lua_pushinteger(L: *mut lua_State, n: isize);
    pub fn lua_pushlstring(L: *mut lua_State, s: *const c_char, len: usize);
    pub fn lua_pushstring(L: *mut lua_State, s: *const c_char);
    pub fn lua_pushcclosure(L: *mut lua_State, f: lua_CFunction, n: c_int);
    pub fn lua_pushboolean(L: *mut lua_State, b: c_int);
    pub fn lua_pushlightuserdata(L: *mut lua_State, p: *mut c_void);
    pub fn lua_gettable(L: *mut lua_State, idx: c_int);
    pub fn lua_getfield(L: *mut lua_State, idx: c_int, k: *const c_char);
    pub fn lua_rawget(L: *mut lua_State, idx: c_int);
    pub fn lua_rawgeti(L: *mut lua_State, idx: c_int, n: c_int);
    pub fn lua_createtable(L: *mut lua_State, narr: c_int, nrec: c_int);
    pub fn lua_newuserdata(L: *mut lua_State, sz: usize) -> *mut c_void;
    pub fn lua_getmetatable(L: *mut lua_State, idx: c_int) -> c_int;
    pub fn lua_settable(L: *mut lua_State, idx: c_int);
    pub fn lua_setfield(L: *mut lua_State, idx: c_int, k: *const c_char);
    pub fn lua_rawset(L: *mut lua_State, idx: c_int);
    pub fn lua_rawseti(L: *mut lua_State, idx: c_int, n: c_int);
    pub fn lua_setmetatable(L: *mut lua_State, idx: c_int) -> c_int;
    pub fn lua_call(L: *mut lua_State, nargs: c_int, nresults: c_int);
    pub fn lua_pcall(L: *mut lua_State, nargs: c_int, nresults: c_int, errfunc: c_int) -> c_int;
    pub fn lua_error(L: *mut lua_State) -> c_int;
    pub fn lua_next(L: *mut lua_State, idx: c_int) -> c_int;
    pub fn lua_resume(L: *mut lua_State, narg: c_int) -> c_int;
    pub fn luaL_typerror(L: *mut lua_State, narg: c_int, tname: *const c_char) -> c_int;
    pub fn luaL_argerror(L: *mut lua_State, narg: c_int, msg: *const c_char) -> c_int;
    pub fn luaL_checklstring(L: *mut lua_State, narg: c_int, len: *mut usize) -> *const c_char;
    pub fn luaL_checknumber(L: *mut lua_State, narg: c_int) -> f64;
    pub fn luaL_ref(L: *mut lua_State, t: c_int) -> c_int;
    pub fn luaL_unref(L: *mut lua_State, t: c_int, r: c_int);
    pub fn luaL_traceback(L: *mut lua_State, L1: *mut lua_State, msg: *const c_char, level: c_int);
    pub fn lua_lemni_setluabase(L: *mut lua_State, luabase: *mut c_void);
    pub fn lua_lemni_getluabase(L: *mut lua_State) -> *mut c_void;
    pub fn lua_lemni_mainthread(L: *mut lua_State) -> *mut lua_State;
    pub fn lua_lemni_cdatatype(L: *mut lua_State, idx: c_int) -> u32;
}

pub unsafe fn pop(L: *mut lua_State, n: c_int) {
    lua_settop(L, -n - 1);
}

pub unsafe fn to_string_lossy(L: *mut lua_State, idx: c_int) -> String {
    let mut len = 0usize;
    let p = lua_tolstring(L, idx, &mut len);
    if p.is_null() {
        return format!("({})", match lua_type(L, idx) {
            LUA_TNIL => "nil",
            LUA_TTABLE => "table",
            LUA_TUSERDATA => "userdata",
            _ => "non-string value",
        });
    }
    String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned()
}

macro_rules! api_exports {
    ($($name:ident),* $(,)?) => {
        mod raw {
            extern "C" {
                $(pub fn $name();)*
            }
        }
        pub fn api_exports() -> Vec<(&'static str, usize)> {
            let ov = super::glua_api::overrides();
            let mut v: Vec<(&'static str, usize)> = vec![$((stringify!($name), raw::$name as unsafe extern "C" fn() as usize)),*];
            for e in v.iter_mut() {
                if let Some(o) = ov.iter().find(|o| o.0 == e.0) {
                    e.1 = o.1;
                }
            }
            v
        }
    };
}

api_exports!(
    lua_atpanic, lua_call, lua_checkstack, lua_close, lua_concat, lua_copy, lua_cpcall, lua_createtable, lua_dump, lua_equal, lua_error, lua_gc,
    lua_getallocf, lua_getfenv, lua_getfield, lua_gethook, lua_gethookcount, lua_gethookmask, lua_getinfo, lua_getlocal, lua_getmetatable, lua_getstack,
    lua_gettable, lua_gettop, lua_getupvalue, lua_insert, lua_iscfunction, lua_isnumber, lua_isstring, lua_isuserdata, lua_isyieldable, lua_lessthan,
    lua_load, lua_loadx, lua_newstate, lua_newthread, lua_newuserdata, lua_next, lua_objlen, lua_pcall, lua_pushboolean, lua_pushcclosure,
    lua_pushfstring, lua_pushinteger, lua_pushlightuserdata, lua_pushlstring, lua_pushnil, lua_pushnumber, lua_pushstring, lua_pushthread,
    lua_pushvalue, lua_pushvfstring, lua_rawequal, lua_rawget, lua_rawgeti, lua_rawset, lua_rawseti, lua_remove, lua_replace, lua_resume,
    lua_setallocf, lua_setfenv, lua_setfield, lua_sethook, lua_setlocal, lua_setmetatable, lua_settable, lua_settop, lua_setupvalue, lua_status,
    lua_toboolean, lua_tocfunction, lua_tointeger, lua_tointegerx, lua_tolstring, lua_tonumber, lua_tonumberx, lua_topointer, lua_tothread,
    lua_touserdata, lua_type, lua_typename, lua_upvalueid, lua_upvaluejoin, lua_version, lua_xmove, lua_yield, luaL_addlstring, luaL_addstring,
    luaL_addvalue, luaL_argerror, luaL_buffinit, luaL_callmeta, luaL_checkany, luaL_checkinteger, luaL_checklstring, luaL_checknumber,
    luaL_checkoption, luaL_checkstack, luaL_checktype, luaL_checkudata, luaL_error, luaL_execresult, luaL_fileresult, luaL_findtable,
    luaL_getmetafield, luaL_gsub, luaL_loadbuffer, luaL_loadbufferx, luaL_loadfile, luaL_loadfilex, luaL_loadstring, luaL_newmetatable,
    luaL_newstate, luaL_openlib, luaL_openlibs, luaL_optinteger, luaL_optlstring, luaL_optnumber, luaL_prepbuffer, luaL_pushmodule, luaL_pushresult,
    luaL_ref, luaL_register, luaL_setfuncs, luaL_setmetatable, luaL_testudata, luaL_traceback, luaL_typerror, luaL_unref, luaL_where, luaopen_base,
    luaopen_bit, luaopen_debug, luaopen_jit, luaopen_math, luaopen_os, luaopen_package, luaopen_string, luaopen_table, luaopen_io, luaopen_ffi,
    luaJIT_setmode, luaJIT_profile_start, luaJIT_profile_stop, luaJIT_profile_dumpstack, luaJIT_version_2_1_ROLLING,
);
