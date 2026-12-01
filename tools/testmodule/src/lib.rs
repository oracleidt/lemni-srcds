#![cfg(windows)]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::atomic::{AtomicI32, AtomicPtr, AtomicUsize, Ordering};

#[repr(C)]
pub struct LuaState {
    _ignore_this_common_lua_header_: [u8; 92 + 22],
    luabase: *mut ILuaBase,
}

pub type CFunc = unsafe extern "C-unwind" fn(*mut LuaState) -> c_int;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector {
    x: f32,
    y: f32,
    z: f32,
}

#[repr(C)]
pub struct UserData {
    data: *mut c_void,
    ty: u8,
}

#[repr(C)]
pub struct UserDataValue {
    data: *mut c_void,
    ty: u8,
    value: i64,
}

#[repr(C)]
pub struct ILuaBase {
    vt: *const ILuaBaseVtbl,
}

type T = *mut ILuaBase;

#[repr(C)]
pub struct ILuaBaseVtbl {
    Top: unsafe extern "C-unwind" fn(T) -> c_int,
    Push: unsafe extern "C-unwind" fn(T, c_int),
    Pop: unsafe extern "C-unwind" fn(T, c_int),
    GetTable: unsafe extern "C-unwind" fn(T, c_int),
    GetField: unsafe extern "C-unwind" fn(T, c_int, *const c_char),
    SetField: unsafe extern "C-unwind" fn(T, c_int, *const c_char),
    CreateTable: unsafe extern "C-unwind" fn(T),
    SetTable: unsafe extern "C-unwind" fn(T, c_int),
    SetMetaTable: unsafe extern "C-unwind" fn(T, c_int),
    GetMetaTable: unsafe extern "C-unwind" fn(T, c_int) -> bool,
    Call: unsafe extern "C-unwind" fn(T, c_int, c_int),
    PCall: unsafe extern "C-unwind" fn(T, c_int, c_int, c_int) -> c_int,
    Equal: unsafe extern "C-unwind" fn(T, c_int, c_int) -> c_int,
    RawEqual: unsafe extern "C-unwind" fn(T, c_int, c_int) -> c_int,
    Insert: unsafe extern "C-unwind" fn(T, c_int),
    Remove: unsafe extern "C-unwind" fn(T, c_int),
    Next: unsafe extern "C-unwind" fn(T, c_int) -> c_int,
    NewUserdata: unsafe extern "C-unwind" fn(T, u32) -> *mut c_void,
    ThrowError: unsafe extern "C-unwind" fn(T, *const c_char),
    CheckType: unsafe extern "C-unwind" fn(T, c_int, c_int),
    ArgError: unsafe extern "C-unwind" fn(T, c_int, *const c_char),
    RawGet: unsafe extern "C-unwind" fn(T, c_int),
    RawSet: unsafe extern "C-unwind" fn(T, c_int),
    GetString: unsafe extern "C-unwind" fn(T, c_int, *mut u32) -> *const c_char,
    GetNumber: unsafe extern "C-unwind" fn(T, c_int) -> f64,
    GetBool: unsafe extern "C-unwind" fn(T, c_int) -> bool,
    GetCFunction: unsafe extern "C-unwind" fn(T, c_int) -> Option<CFunc>,
    GetUserdata: unsafe extern "C-unwind" fn(T, c_int) -> *mut c_void,
    PushNil: unsafe extern "C-unwind" fn(T),
    PushString: unsafe extern "C-unwind" fn(T, *const c_char, u32),
    PushNumber: unsafe extern "C-unwind" fn(T, f64),
    PushBool: unsafe extern "C-unwind" fn(T, bool),
    PushCFunction: unsafe extern "C-unwind" fn(T, CFunc),
    PushCClosure: unsafe extern "C-unwind" fn(T, CFunc, c_int),
    PushUserdata: unsafe extern "C-unwind" fn(T, *mut c_void),
    ReferenceCreate: unsafe extern "C-unwind" fn(T) -> c_int,
    ReferenceFree: unsafe extern "C-unwind" fn(T, c_int),
    ReferencePush: unsafe extern "C-unwind" fn(T, c_int),
    PushSpecial: unsafe extern "C-unwind" fn(T, c_int),
    IsType: unsafe extern "C-unwind" fn(T, c_int, c_int) -> bool,
    GetType: unsafe extern "C-unwind" fn(T, c_int) -> c_int,
    GetTypeName: unsafe extern "C-unwind" fn(T, c_int) -> *const c_char,
    CreateMetaTableType: unsafe extern "C-unwind" fn(T, *const c_char, c_int),
    CheckString: unsafe extern "C-unwind" fn(T, c_int) -> *const c_char,
    CheckNumber: unsafe extern "C-unwind" fn(T, c_int) -> f64,
    ObjLen: unsafe extern "C-unwind" fn(T, c_int) -> c_int,
    GetAngle: unsafe extern "C-unwind" fn(T, c_int) -> *const Vector,
    GetVector: unsafe extern "C-unwind" fn(T, c_int) -> *const Vector,
    PushAngle: unsafe extern "C-unwind" fn(T, *const Vector),
    PushVector: unsafe extern "C-unwind" fn(T, *const Vector),
    SetState: unsafe extern "C-unwind" fn(T, *mut LuaState),
    CreateMetaTable: unsafe extern "C-unwind" fn(T, *const c_char) -> c_int,
    PushMetaTable: unsafe extern "C-unwind" fn(T, c_int) -> bool,
    PushUserType: unsafe extern "C-unwind" fn(T, *mut c_void, c_int),
    SetUserType: unsafe extern "C-unwind" fn(T, c_int, *mut c_void),
}

const NIL: c_int = 0;
const BOOL: c_int = 1;
const LIGHTUSERDATA: c_int = 2;
const NUMBER: c_int = 3;
const STRING: c_int = 4;
const TABLE: c_int = 5;
const FUNCTION: c_int = 6;
const VECTOR: c_int = 10;
const ANGLE: c_int = 11;
const SPECIAL_GLOB: c_int = 0;
const SPECIAL_ENV: c_int = 1;
const SPECIAL_REG: c_int = 2;
const GLOBALSINDEX: c_int = -10002;

#[link(name = "lua_shared", kind = "raw-dylib")]
extern "C-unwind" {
    fn lua_gettop(L: *mut LuaState) -> c_int;
    fn lua_settop(L: *mut LuaState, idx: c_int);
    fn lua_type(L: *mut LuaState, idx: c_int) -> c_int;
    fn lua_pushstring(L: *mut LuaState, s: *const c_char);
    fn lua_pushinteger(L: *mut LuaState, n: isize);
    fn lua_rawgeti(L: *mut LuaState, idx: c_int, n: c_int);
    fn lua_pcall(L: *mut LuaState, nargs: c_int, nres: c_int, errf: c_int) -> c_int;
    fn lua_tolstring(L: *mut LuaState, idx: c_int, len: *mut usize) -> *const c_char;
    fn luaL_checklstring(L: *mut LuaState, n: c_int, len: *mut usize) -> *const c_char;
    fn luaL_ref(L: *mut LuaState, t: c_int) -> c_int;
    fn luaL_unref(L: *mut LuaState, t: c_int, r: c_int);
    fn luaL_newmetatable_type(L: *mut LuaState, name: *const c_char, ty: c_int) -> c_int;
    fn luaL_loadstring(L: *mut LuaState, s: *const c_char) -> c_int;
    fn luaL_loadbufferx(L: *mut LuaState, buf: *const c_char, sz: usize, name: *const c_char, mode: *const c_char) -> c_int;
}

#[link(name = "lua_shared", kind = "raw-dylib")]
extern "C" {
    fn lua_pushfstring(L: *mut LuaState, fmt: *const c_char, ...) -> *const c_char;
}

#[link(name = "tier0", kind = "raw-dylib")]
extern "C" {
    fn Msg(fmt: *const c_char, ...);
    fn Plat_FloatTime() -> f64;
}

macro_rules! v {
    ($l:expr, $m:ident $(, $a:expr)*) => {
        ((*(*$l).vt).$m)($l $(, $a)*)
    };
}

macro_rules! lua_function {
    ($name:ident, |$lua:ident, $st:ident| $body:block) => {
        unsafe extern "C-unwind" fn $name($st: *mut LuaState) -> c_int {
            let $lua: T = (*$st).luabase;
            v!($lua, SetState, $st);
            CALLS.fetch_add(1, Ordering::Relaxed);
            $body
        }
    };
}

static CALLS: AtomicUsize = AtomicUsize::new(0);
static THING_TYPE: AtomicI32 = AtomicI32::new(-1);
static OPEN_LUABASE: AtomicPtr<ILuaBase> = AtomicPtr::new(std::ptr::null_mut());
static OPEN_STATE: AtomicPtr<LuaState> = AtomicPtr::new(std::ptr::null_mut());

unsafe fn cstr_eq(p: *const c_char, s: &str) -> bool {
    !p.is_null() && CStr::from_ptr(p).to_bytes() == s.as_bytes()
}

unsafe fn str_at(l: T, idx: c_int) -> String {
    let mut len = 0u32;
    let p = v!(l, GetString, idx, &mut len);
    if p.is_null() {
        return String::new();
    }
    String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len as usize)).into_owned()
}

unsafe fn get_user_type<U>(l: T, idx: c_int, ty: c_int) -> *mut U {
    let ud = v!(l, GetUserdata, idx) as *mut UserData;
    if ud.is_null() || (*ud).data.is_null() || (*ud).ty as c_int != ty {
        return std::ptr::null_mut();
    }
    (*ud).data as *mut U
}

lua_function!(add, |l, _s| {
    let a = v!(l, CheckNumber, 1);
    let b = v!(l, CheckNumber, 2);
    v!(l, PushNumber, a + b);
    1
});

lua_function!(thrower, |l, _s| {
    let msg = v!(l, CheckString, 1);
    v!(l, ThrowError, msg);
    0
});

lua_function!(arg_err, |l, _s| {
    v!(l, ArgError, 1, c"custom complaint".as_ptr());
    0
});

lua_function!(check_table, |l, _s| {
    v!(l, CheckType, 1, TABLE);
    v!(l, PushBool, true);
    1
});

lua_function!(vec_add, |l, _s| {
    let a = v!(l, GetVector, 1);
    let b = v!(l, GetVector, 2);
    if a == b {
        v!(l, ThrowError, c"GetVector returned aliased references".as_ptr());
    }
    let r = Vector { x: (*a).x + (*b).x, y: (*a).y + (*b).y, z: (*a).z + (*b).z };
    v!(l, PushVector, &r);
    1
});

lua_function!(ang_scale, |l, _s| {
    v!(l, CheckType, 1, ANGLE);
    let a = *v!(l, GetAngle, 1);
    let s = v!(l, CheckNumber, 2) as f32;
    let r = Vector { x: a.x * s, y: a.y * s, z: a.z * s };
    v!(l, PushAngle, &r);
    1
});

lua_function!(type_of, |l, _s| {
    let t = v!(l, GetType, 1);
    v!(l, PushNumber, t as f64);
    v!(l, PushString, v!(l, GetTypeName, t), 0);
    2
});

lua_function!(is_type, |l, _s| {
    let t = v!(l, CheckNumber, 2) as c_int;
    let r = v!(l, IsType, 1, t);
    v!(l, PushBool, r);
    1
});

lua_function!(new_thing, |l, _s| {
    let n = v!(l, CheckNumber, 1) as i64;
    let p = Box::into_raw(Box::new(n));
    v!(l, PushUserType, p as *mut c_void, THING_TYPE.load(Ordering::Relaxed));
    1
});

lua_function!(thing_value, |l, _s| {
    let p = get_user_type::<i64>(l, 1, THING_TYPE.load(Ordering::Relaxed));
    if p.is_null() {
        v!(l, PushNil);
    } else {
        v!(l, PushNumber, *p as f64);
    }
    1
});

lua_function!(kill_thing, |l, _s| {
    let p = get_user_type::<i64>(l, 1, THING_TYPE.load(Ordering::Relaxed));
    if !p.is_null() {
        drop(Box::from_raw(p));
        v!(l, SetUserType, 1, std::ptr::null_mut());
    }
    0
});

lua_function!(thing_gc, |l, _s| {
    let p = get_user_type::<i64>(l, 1, THING_TYPE.load(Ordering::Relaxed));
    if !p.is_null() {
        drop(Box::from_raw(p));
        v!(l, SetUserType, 1, std::ptr::null_mut());
    }
    0
});

lua_function!(thing_tostring, |l, _s| {
    let p = get_user_type::<i64>(l, 1, THING_TYPE.load(Ordering::Relaxed));
    let s = if p.is_null() { "LemniThing [NULL]\0".to_string() } else { format!("LemniThing [{}]\0", *p) };
    v!(l, PushString, s.as_ptr() as *const c_char, 0);
    1
});

lua_function!(entity_null, |l, _s| {
    let ud = v!(l, GetUserdata, 1) as *mut UserData;
    let p = get_user_type::<c_void>(l, 1, 9);
    v!(l, PushBool, !ud.is_null() && p.is_null());
    v!(l, PushNumber, if ud.is_null() { -1.0 } else { (*ud).ty as f64 });
    2
});

lua_function!(callback, |l, _s| {
    v!(l, CheckType, 1, FUNCTION);
    v!(l, Push, 1);
    let r = v!(l, ReferenceCreate);
    v!(l, ReferencePush, r);
    v!(l, Push, 2);
    let rc = v!(l, PCall, 1, 1, 0);
    v!(l, ReferenceFree, r);
    if rc != 0 {
        v!(l, ThrowError, v!(l, GetString, -1, std::ptr::null_mut()));
    }
    1
});

lua_function!(pcall_err, |l, _s| {
    v!(l, Push, 1);
    let rc = v!(l, PCall, 0, 0, 0);
    v!(l, PushNumber, rc as f64);
    v!(l, Insert, -2);
    2
});

lua_function!(iter, |l, _s| {
    v!(l, CheckType, 1, TABLE);
    let mut sum = 0.0;
    let mut count = 0;
    v!(l, PushNil);
    while v!(l, Next, 1) != 0 {
        if v!(l, IsType, -1, NUMBER) {
            sum += v!(l, GetNumber, -1);
        }
        count += 1;
        v!(l, Pop, 1);
    }
    v!(l, PushNumber, sum);
    v!(l, PushNumber, count as f64);
    2
});

lua_function!(str_len, |l, _s| {
    let mut len = 0u32;
    v!(l, GetString, 1, &mut len);
    v!(l, PushNumber, len as f64);
    v!(l, PushNumber, v!(l, ObjLen, 1) as f64);
    2
});

lua_function!(counter_body, |l, _s| {
    v!(l, Push, GLOBALSINDEX - 1);
    v!(l, GetField, -1, c"n".as_ptr());
    let n = v!(l, GetNumber, -1) + 1.0;
    v!(l, Pop, 1);
    v!(l, PushNumber, n);
    v!(l, SetField, -2, c"n".as_ptr());
    v!(l, Pop, 1);
    v!(l, PushNumber, n);
    1
});

lua_function!(make_counter, |l, _s| {
    v!(l, CreateTable);
    v!(l, PushCClosure, counter_body, 1);
    1
});

lua_function!(glua_load, |_l, s| {
    let base = lua_gettop(s);
    let mut len = 0usize;
    let p = luaL_checklstring(s, 1, &mut len);
    let rc = luaL_loadstring(s, p);
    let msg = if rc != 0 { lua_tolstring(s, -1, std::ptr::null_mut()) } else { std::ptr::null() };
    let res = if rc == 0 { if lua_pcall(s, 0, 1, 0) == 0 { lua_tolstring(s, -1, std::ptr::null_mut()) } else { lua_tolstring(s, -1, std::ptr::null_mut()) } } else { std::ptr::null() };
    let rc2 = luaL_loadbufferx(s, p, len, c"=gluatest".as_ptr(), std::ptr::null());
    lua_settop(s, base);
    lua_pushinteger(s, rc as isize);
    if msg.is_null() { lua_pushstring(s, c"".as_ptr()) } else { lua_pushstring(s, msg) }
    if res.is_null() { lua_pushstring(s, c"".as_ptr()) } else { lua_pushstring(s, res) }
    lua_pushinteger(s, rc2 as isize);
    4
});

lua_function!(shared_api, |_l, s| {
    let base = lua_gettop(s);
    let mut len = 0usize;
    let p = luaL_checklstring(s, 1, &mut len);
    lua_pushstring(s, p);
    let r = luaL_ref(s, -10000);
    lua_rawgeti(s, -10000, r);
    luaL_unref(s, -10000, r);
    let p2 = lua_tolstring(s, -1, std::ptr::null_mut());
    lua_settop(s, base);
    lua_pushfstring(s, c"%s:%d".as_ptr(), p2, len as c_int);
    if lua_type(s, -1) != STRING {
        lua_pushinteger(s, -1);
    }
    1
});

lua_function!(shared_meta, |l, s| {
    let created = luaL_newmetatable_type(s, c"LemniShared".as_ptr(), 201);
    v!(l, Pop, 1);
    v!(l, PushNumber, created as f64);
    1
});

lua_function!(shared_pcall, |_l, s| {
    let base = lua_gettop(s);
    let rc = lua_pcall(s, base - 1, 1, 0);
    lua_pushinteger(s, rc as isize);
    2
});

lua_function!(luabase_ok, |l, s| {
    let same = l == OPEN_LUABASE.load(Ordering::Relaxed) && !l.is_null();
    let thread = s != OPEN_STATE.load(Ordering::Relaxed);
    v!(l, PushBool, same);
    v!(l, PushBool, thread);
    2
});

struct Checker {
    ok: u32,
    fails: Vec<String>,
}

impl Checker {
    fn check(&mut self, cond: bool, what: &str) {
        if cond {
            self.ok += 1;
        } else {
            self.fails.push(what.to_string());
        }
    }
}

unsafe fn run_selftest(l: T, c: &mut Checker) {
    let base = v!(l, Top);

    v!(l, CreateTable);
    v!(l, PushNumber, 5.0);
    v!(l, SetField, -2, c"a".as_ptr());
    v!(l, GetField, -1, c"a".as_ptr());
    c.check(v!(l, GetNumber, -1) == 5.0, "SetField/GetField");
    v!(l, Pop, 1);
    v!(l, PushString, c"k".as_ptr(), 0);
    v!(l, PushString, c"v".as_ptr(), 0);
    v!(l, SetTable, -3);
    v!(l, PushString, c"k".as_ptr(), 0);
    v!(l, GetTable, -2);
    c.check(str_at(l, -1) == "v", "SetTable/GetTable");
    v!(l, Pop, 1);
    v!(l, PushString, c"rk".as_ptr(), 0);
    v!(l, PushBool, true);
    v!(l, RawSet, -3);
    v!(l, PushString, c"rk".as_ptr(), 0);
    v!(l, RawGet, -2);
    c.check(v!(l, GetBool, -1), "RawSet/RawGet/GetBool");
    v!(l, Pop, 1);
    for i in 1..=3 {
        v!(l, PushNumber, i as f64);
        v!(l, PushNumber, (i * 10) as f64);
        v!(l, RawSet, -3);
    }
    c.check(v!(l, ObjLen, -1) == 3, "ObjLen(table)");
    let mut keys = 0;
    v!(l, PushNil);
    while v!(l, Next, -2) != 0 {
        keys += 1;
        v!(l, Pop, 1);
    }
    c.check(keys == 6, "Next");
    v!(l, Pop, 1);

    v!(l, PushNumber, 1.0);
    v!(l, PushNumber, 2.0);
    v!(l, PushNumber, 3.0);
    v!(l, Insert, -3);
    c.check(v!(l, GetNumber, -3) == 3.0 && v!(l, GetNumber, -1) == 2.0, "Insert");
    v!(l, Remove, -3);
    c.check(v!(l, Top) == base + 2 && v!(l, GetNumber, -2) == 1.0, "Remove/Top");
    v!(l, Push, -2);
    c.check(v!(l, GetNumber, -1) == 1.0, "Push");
    v!(l, Pop, 3);
    c.check(v!(l, Top) == base, "Pop");

    v!(l, PushString, c"x".as_ptr(), 0);
    v!(l, PushString, c"x".as_ptr(), 0);
    c.check(v!(l, Equal, -1, -2) == 1 && v!(l, RawEqual, -1, -2) == 1, "Equal/RawEqual");
    v!(l, PushString, c"y".as_ptr(), 0);
    c.check(v!(l, Equal, -1, -2) == 0, "Equal false");
    v!(l, Pop, 3);

    v!(l, PushNil);
    c.check(v!(l, GetType, -1) == NIL && v!(l, IsType, -1, NIL), "nil type");
    v!(l, PushBool, false);
    c.check(v!(l, GetType, -1) == BOOL && !v!(l, GetBool, -1), "bool type");
    let marker = 0x1234usize as *mut c_void;
    v!(l, PushUserdata, marker);
    c.check(v!(l, GetType, -1) == LIGHTUSERDATA && v!(l, GetUserdata, -1) == marker, "lightuserdata");
    v!(l, PushNumber, 2.5);
    c.check(v!(l, GetType, -1) == NUMBER && v!(l, GetNumber, -1) == 2.5, "number type");
    v!(l, PushString, b"a\0b\0".as_ptr() as *const c_char, 3);
    let mut len = 0u32;
    let p = v!(l, GetString, -1, &mut len);
    c.check(v!(l, GetType, -1) == STRING && len == 3 && *p.add(2) == b'b' as c_char, "binary string");
    c.check(v!(l, ObjLen, -1) == 3, "ObjLen(string)");
    v!(l, PushCFunction, add);
    let f = v!(l, GetCFunction, -1);
    c.check(v!(l, GetType, -1) == FUNCTION && f.map(|f| f as usize) == Some(add as *const () as usize), "cfunction");
    v!(l, Pop, 6);
    c.check(cstr_eq(v!(l, GetTypeName, VECTOR), "vector") && cstr_eq(v!(l, GetTypeName, 9), "entity") && cstr_eq(v!(l, GetTypeName, TABLE), "table"), "GetTypeName");

    v!(l, PushSpecial, SPECIAL_GLOB);
    v!(l, GetField, -1, c"gmrstest".as_ptr());
    c.check(v!(l, IsType, -1, TABLE), "PushSpecial(GLOB)");
    v!(l, Pop, 2);
    v!(l, PushSpecial, SPECIAL_REG);
    c.check(v!(l, IsType, -1, TABLE), "PushSpecial(REG)");
    v!(l, PushSpecial, SPECIAL_ENV);
    c.check(v!(l, IsType, -1, TABLE), "PushSpecial(ENV)");
    v!(l, Pop, 2);

    v!(l, PushString, c"refval".as_ptr(), 0);
    let r = v!(l, ReferenceCreate);
    c.check(v!(l, Top) == base, "ReferenceCreate pops");
    v!(l, ReferencePush, r);
    c.check(str_at(l, -1) == "refval", "ReferencePush");
    v!(l, ReferenceFree, r);
    v!(l, Pop, 1);

    v!(l, PushCFunction, add);
    v!(l, PushNumber, 2.0);
    v!(l, PushNumber, 3.0);
    v!(l, Call, 2, 1);
    c.check(v!(l, GetNumber, -1) == 5.0, "Call");
    v!(l, Pop, 1);
    v!(l, PushCFunction, thrower);
    v!(l, PushString, c"boom".as_ptr(), 0);
    let rc = v!(l, PCall, 1, 1, 0);
    c.check(rc != 0 && str_at(l, -1).contains("boom"), "PCall error");
    v!(l, Pop, 1);

    let vin = Vector { x: 1.0, y: 2.0, z: 3.0 };
    v!(l, PushVector, &vin);
    c.check(v!(l, GetType, -1) == VECTOR && v!(l, IsType, -1, VECTOR), "PushVector type");
    let vv = *v!(l, GetVector, -1);
    c.check(vv.x == 1.0 && vv.y == 2.0 && vv.z == 3.0, "GetVector values");
    c.check(v!(l, GetMetaTable, -1), "GetMetaTable(vector)");
    v!(l, GetField, -1, c"MetaName".as_ptr());
    c.check(str_at(l, -1) == "Vector", "vector meta name");
    v!(l, Pop, 2);
    let ain = Vector { x: 10.0, y: 20.0, z: 30.0 };
    v!(l, PushAngle, &ain);
    c.check(v!(l, GetType, -1) == ANGLE && !v!(l, IsType, -1, VECTOR), "PushAngle type");
    let aa = *v!(l, GetAngle, -1);
    c.check(aa.x == 10.0 && aa.y == 20.0 && aa.z == 30.0, "GetAngle values");
    let wrong = *v!(l, GetVector, -1);
    c.check(wrong.x == 0.0 && wrong.y == 0.0 && wrong.z == 0.0, "GetVector on angle is zero");
    v!(l, Pop, 2);

    let tt = THING_TYPE.load(Ordering::Relaxed);
    c.check(tt >= 44 && tt < 256, "CreateMetaTable id range");
    c.check(v!(l, PushMetaTable, tt), "PushMetaTable");
    v!(l, GetField, -1, c"MetaName".as_ptr());
    c.check(str_at(l, -1) == "LemniThing", "meta MetaName");
    v!(l, Pop, 2);
    let again = v!(l, CreateMetaTable, c"LemniThing".as_ptr());
    c.check(again == tt, "CreateMetaTable idempotent");
    v!(l, Pop, 1);
    let boxed = Box::into_raw(Box::new(99i64));
    v!(l, PushUserType, boxed as *mut c_void, tt);
    c.check(v!(l, GetType, -1) == tt && v!(l, IsType, -1, tt), "PushUserType type");
    let ud = v!(l, GetUserdata, -1) as *mut UserData;
    c.check(!ud.is_null() && (*ud).data == boxed as *mut c_void && (*ud).ty as c_int == tt, "UserData layout");
    c.check(get_user_type::<i64>(l, -1, tt) == boxed, "GetUserType");
    c.check(get_user_type::<i64>(l, -1, tt + 1).is_null(), "GetUserType wrong type");
    c.check(v!(l, GetMetaTable, -1), "GetMetaTable(usertype)");
    v!(l, PushMetaTable, tt);
    c.check(v!(l, RawEqual, -1, -2) == 1, "usertype metatable identity");
    v!(l, Pop, 2);
    v!(l, SetUserType, -1, std::ptr::null_mut());
    c.check(get_user_type::<i64>(l, -1, tt).is_null(), "SetUserType(NULL)");
    drop(Box::from_raw(boxed));
    v!(l, Pop, 1);

    let raw = v!(l, NewUserdata, std::mem::size_of::<UserDataValue>() as u32) as *mut UserDataValue;
    (*raw).value = 1234;
    (*raw).data = &mut (*raw).value as *mut i64 as *mut c_void;
    (*raw).ty = tt as u8;
    if v!(l, PushMetaTable, tt) {
        v!(l, SetMetaTable, -2);
    }
    c.check(v!(l, GetType, -1) == tt, "NewUserdata + SetMetaTable type");
    let pv = get_user_type::<i64>(l, -1, tt);
    c.check(!pv.is_null() && *pv == 1234, "PushUserType_Value pattern");
    v!(l, SetUserType, -1, std::ptr::null_mut());
    v!(l, Pop, 1);

    v!(l, CreateMetaTableType, c"LemniLegacy".as_ptr(), 200);
    c.check(v!(l, IsType, -1, TABLE), "CreateMetaTableType pushes table");
    v!(l, Pop, 1);
    c.check(v!(l, PushMetaTable, 200), "PushMetaTable(200)");
    v!(l, Pop, 1);
    c.check(!v!(l, PushMetaTable, 250), "PushMetaTable(unknown)");

    c.check(v!(l, Top) == base, "stack balanced");
}

lua_function!(selftest, |l, _s| {
    let mut c = Checker { ok: 0, fails: Vec::new() };
    run_selftest(l, &mut c);
    let ok = c.ok;
    let nfail = c.fails.len();
    let msg = format!("{}\0", c.fails.join(", "));
    drop(c);
    v!(l, PushNumber, ok as f64);
    v!(l, PushNumber, nfail as f64);
    v!(l, PushString, msg.as_ptr() as *const c_char, 0);
    3
});

unsafe fn set_fn(l: T, name: &CStr, f: CFunc) {
    v!(l, PushCFunction, f);
    v!(l, SetField, -2, name.as_ptr());
}

#[no_mangle]
pub unsafe extern "C-unwind" fn gmod13_open(L: *mut LuaState) -> c_int {
    let l = (*L).luabase;
    if l.is_null() {
        return 0;
    }
    OPEN_LUABASE.store(l, Ordering::Relaxed);
    OPEN_STATE.store(L, Ordering::Relaxed);

    let tt = v!(l, CreateMetaTable, c"LemniThing".as_ptr());
    THING_TYPE.store(tt, Ordering::Relaxed);
    v!(l, Push, -1);
    v!(l, SetField, -2, c"__index".as_ptr());
    set_fn(l, c"__gc", thing_gc);
    set_fn(l, c"__tostring", thing_tostring);
    set_fn(l, c"Value", thing_value);
    v!(l, Pop, 1);

    v!(l, PushSpecial, SPECIAL_GLOB);
    v!(l, CreateTable);
    set_fn(l, c"selftest", selftest);
    set_fn(l, c"add", add);
    set_fn(l, c"throw", thrower);
    set_fn(l, c"argerr", arg_err);
    set_fn(l, c"checktable", check_table);
    set_fn(l, c"vecadd", vec_add);
    set_fn(l, c"angscale", ang_scale);
    set_fn(l, c"typeof", type_of);
    set_fn(l, c"istype", is_type);
    set_fn(l, c"newthing", new_thing);
    set_fn(l, c"thingvalue", thing_value);
    set_fn(l, c"killthing", kill_thing);
    set_fn(l, c"callback", callback);
    set_fn(l, c"entitynull", entity_null);
    set_fn(l, c"pcallerr", pcall_err);
    set_fn(l, c"iter", iter);
    set_fn(l, c"strlen", str_len);
    set_fn(l, c"counter", make_counter);
    set_fn(l, c"shared", shared_api);
    set_fn(l, c"gluaload", glua_load);
    set_fn(l, c"sharedmeta", shared_meta);
    set_fn(l, c"sharedpcall", shared_pcall);
    set_fn(l, c"luabase_ok", luabase_ok);
    v!(l, PushNumber, tt as f64);
    v!(l, SetField, -2, c"THING_TYPE".as_ptr());
    v!(l, PushNumber, Plat_FloatTime());
    v!(l, SetField, -2, c"opened_at".as_ptr());
    v!(l, SetField, -2, c"gmrstest".as_ptr());
    v!(l, Pop, 1);
    v!(l, PushString, c"gmrstest loaded".as_ptr(), 0);
    1
}

#[no_mangle]
pub unsafe extern "C-unwind" fn gmod13_close(L: *mut LuaState) -> c_int {
    let l = (*L).luabase;
    let ok = !l.is_null() && l == OPEN_LUABASE.load(Ordering::Relaxed);
    Msg(c"gmrstest closed after %d calls, luabase %s, %.2f %5.1f|%-4s|%03d|%x\n".as_ptr(), CALLS.load(Ordering::Relaxed) as c_int, if ok { c"ok".as_ptr() } else { c"BAD".as_ptr() }, 1.5f64, 2.5f64, c"ab".as_ptr(), 7 as c_int, 255 as c_int);
    0
}
