use std::ffi::{c_char, c_int, c_void, CStr};

type State = c_void;
type Reader = unsafe extern "C" fn(*mut State, *mut c_void, *mut usize) -> *const c_char;

extern "C" {
    fn luaL_loadbufferx(l: *mut State, buf: *const c_char, sz: usize, name: *const c_char, mode: *const c_char) -> c_int;
    fn luaL_loadfilex(l: *mut State, filename: *const c_char, mode: *const c_char) -> c_int;
    fn lua_loadx(l: *mut State, reader: Reader, data: *mut c_void, chunkname: *const c_char, mode: *const c_char) -> c_int;
}

fn translated(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.first() == Some(&0x1b) {
        return None;
    }
    let s = std::str::from_utf8(bytes).ok()?;
    match glua::syntax::translate(s) {
        std::borrow::Cow::Borrowed(_) => None,
        std::borrow::Cow::Owned(t) => Some(t.into_bytes()),
    }
}

unsafe fn load_bytes(l: *mut State, bytes: &[u8], name: *const c_char, mode: *const c_char) -> c_int {
    match translated(bytes) {
        Some(t) => luaL_loadbufferx(l, t.as_ptr() as *const c_char, t.len(), name, mode),
        None => luaL_loadbufferx(l, bytes.as_ptr() as *const c_char, bytes.len(), name, mode),
    }
}

pub unsafe extern "C" fn g_luaL_loadbufferx(l: *mut State, buf: *const c_char, sz: usize, name: *const c_char, mode: *const c_char) -> c_int {
    if buf.is_null() {
        return luaL_loadbufferx(l, buf, sz, name, mode);
    }
    load_bytes(l, std::slice::from_raw_parts(buf as *const u8, sz), name, mode)
}

pub unsafe extern "C" fn g_luaL_loadbuffer(l: *mut State, buf: *const c_char, sz: usize, name: *const c_char) -> c_int {
    g_luaL_loadbufferx(l, buf, sz, name, std::ptr::null())
}

pub unsafe extern "C" fn g_luaL_loadstring(l: *mut State, s: *const c_char) -> c_int {
    if s.is_null() {
        return luaL_loadbufferx(l, s, 0, s, std::ptr::null());
    }
    let len = CStr::from_ptr(s).to_bytes().len();
    g_luaL_loadbufferx(l, s, len, s, std::ptr::null())
}

pub unsafe extern "C" fn g_luaL_loadfilex(l: *mut State, filename: *const c_char, mode: *const c_char) -> c_int {
    if filename.is_null() {
        return luaL_loadfilex(l, filename, mode);
    }
    let path = CStr::from_ptr(filename).to_string_lossy().into_owned();
    let Ok(data) = std::fs::read(&path) else { return luaL_loadfilex(l, filename, mode) };
    if translated(&data).is_none() {
        return luaL_loadfilex(l, filename, mode);
    }
    let mut name = Vec::with_capacity(path.len() + 2);
    name.push(b'@');
    name.extend_from_slice(CStr::from_ptr(filename).to_bytes());
    name.push(0);
    load_bytes(l, &data, name.as_ptr() as *const c_char, mode)
}

pub unsafe extern "C" fn g_luaL_loadfile(l: *mut State, filename: *const c_char) -> c_int {
    g_luaL_loadfilex(l, filename, std::ptr::null())
}

struct Once {
    data: Vec<u8>,
    done: bool,
}

unsafe extern "C" fn once_reader(_l: *mut State, ud: *mut c_void, size: *mut usize) -> *const c_char {
    let o = &mut *(ud as *mut Once);
    if o.done || o.data.is_empty() {
        *size = 0;
        return std::ptr::null();
    }
    o.done = true;
    *size = o.data.len();
    o.data.as_ptr() as *const c_char
}

pub unsafe extern "C" fn g_lua_loadx(l: *mut State, reader: Reader, data: *mut c_void, chunkname: *const c_char, mode: *const c_char) -> c_int {
    let mut buf: Vec<u8> = Vec::new();
    loop {
        let mut sz = 0usize;
        let p = reader(l, data, &mut sz);
        if p.is_null() || sz == 0 {
            break;
        }
        buf.extend_from_slice(std::slice::from_raw_parts(p as *const u8, sz));
    }
    let mut o = Once { data: translated(&buf).unwrap_or(buf), done: false };
    lua_loadx(l, once_reader, &mut o as *mut Once as *mut c_void, chunkname, mode)
}

pub unsafe extern "C" fn g_lua_load(l: *mut State, reader: Reader, data: *mut c_void, chunkname: *const c_char) -> c_int {
    g_lua_loadx(l, reader, data, chunkname, std::ptr::null())
}

pub fn overrides() -> Vec<(&'static str, usize)> {
    vec![
        ("luaL_loadbufferx", g_luaL_loadbufferx as unsafe extern "C" fn(*mut State, *const c_char, usize, *const c_char, *const c_char) -> c_int as usize),
        ("luaL_loadbuffer", g_luaL_loadbuffer as unsafe extern "C" fn(*mut State, *const c_char, usize, *const c_char) -> c_int as usize),
        ("luaL_loadstring", g_luaL_loadstring as unsafe extern "C" fn(*mut State, *const c_char) -> c_int as usize),
        ("luaL_loadfilex", g_luaL_loadfilex as unsafe extern "C" fn(*mut State, *const c_char, *const c_char) -> c_int as usize),
        ("luaL_loadfile", g_luaL_loadfile as unsafe extern "C" fn(*mut State, *const c_char) -> c_int as usize),
        ("lua_loadx", g_lua_loadx as unsafe extern "C" fn(*mut State, Reader, *mut c_void, *const c_char, *const c_char) -> c_int as usize),
        ("lua_load", g_lua_load as unsafe extern "C" fn(*mut State, Reader, *mut c_void, *const c_char) -> c_int as usize),
    ]
}
