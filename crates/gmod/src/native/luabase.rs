use super::lj::*;
use std::ffi::{c_char, c_int, c_void, CStr, CString};

type This = *mut LuaBase;
type CFn = Option<lua_CFunction>;

pub const TYPE_ENTITY: c_int = 9;
pub const TYPE_VECTOR: c_int = 10;
pub const TYPE_ANGLE: c_int = 11;
pub const TYPE_COUNT: c_int = 44;

const TYPE_NAMES: [&CStr; 44] = [
    c"nil", c"bool", c"lightuserdata", c"number", c"string", c"table", c"function", c"userdata", c"thread", c"entity", c"vector", c"angle",
    c"physobj", c"save", c"restore", c"damageinfo", c"effectdata", c"movedata", c"recipientfilter", c"usercmd", c"vehicle", c"material", c"panel",
    c"particle", c"particleemitter", c"texture", c"usermsg", c"convar", c"mesh", c"matrix", c"sound", c"pixelvishandle", c"dlight", c"video", c"file",
    c"locomotion", c"path", c"navarea", c"soundhandle", c"navladder", c"particlesystem", c"projectedtexture", c"physcollide", c"surfaceinfo",
];

#[repr(C)]
pub struct UserData {
    pub data: *mut c_void,
    pub ty: u8,
}

#[repr(C)]
pub struct VTable {
    pub top: unsafe extern "C-unwind" fn(This) -> c_int,
    pub push: unsafe extern "C-unwind" fn(This, c_int),
    pub pop: unsafe extern "C-unwind" fn(This, c_int),
    pub get_table: unsafe extern "C-unwind" fn(This, c_int),
    pub get_field: unsafe extern "C-unwind" fn(This, c_int, *const c_char),
    pub set_field: unsafe extern "C-unwind" fn(This, c_int, *const c_char),
    pub create_table: unsafe extern "C-unwind" fn(This),
    pub set_table: unsafe extern "C-unwind" fn(This, c_int),
    pub set_meta_table: unsafe extern "C-unwind" fn(This, c_int),
    pub get_meta_table: unsafe extern "C-unwind" fn(This, c_int) -> bool,
    pub call: unsafe extern "C-unwind" fn(This, c_int, c_int),
    pub pcall: unsafe extern "C-unwind" fn(This, c_int, c_int, c_int) -> c_int,
    pub equal: unsafe extern "C-unwind" fn(This, c_int, c_int) -> c_int,
    pub raw_equal: unsafe extern "C-unwind" fn(This, c_int, c_int) -> c_int,
    pub insert: unsafe extern "C-unwind" fn(This, c_int),
    pub remove: unsafe extern "C-unwind" fn(This, c_int),
    pub next: unsafe extern "C-unwind" fn(This, c_int) -> c_int,
    pub new_userdata: unsafe extern "C-unwind" fn(This, u32) -> *mut c_void,
    pub throw_error: unsafe extern "C-unwind" fn(This, *const c_char),
    pub check_type: unsafe extern "C-unwind" fn(This, c_int, c_int),
    pub arg_error: unsafe extern "C-unwind" fn(This, c_int, *const c_char),
    pub raw_get: unsafe extern "C-unwind" fn(This, c_int),
    pub raw_set: unsafe extern "C-unwind" fn(This, c_int),
    pub get_string: unsafe extern "C-unwind" fn(This, c_int, *mut u32) -> *const c_char,
    pub get_number: unsafe extern "C-unwind" fn(This, c_int) -> f64,
    pub get_bool: unsafe extern "C-unwind" fn(This, c_int) -> bool,
    pub get_cfunction: unsafe extern "C-unwind" fn(This, c_int) -> CFn,
    pub get_userdata: unsafe extern "C-unwind" fn(This, c_int) -> *mut c_void,
    pub push_nil: unsafe extern "C-unwind" fn(This),
    pub push_string: unsafe extern "C-unwind" fn(This, *const c_char, u32),
    pub push_number: unsafe extern "C-unwind" fn(This, f64),
    pub push_bool: unsafe extern "C-unwind" fn(This, usize),
    pub push_cfunction: unsafe extern "C-unwind" fn(This, CFn),
    pub push_cclosure: unsafe extern "C-unwind" fn(This, CFn, c_int),
    pub push_userdata: unsafe extern "C-unwind" fn(This, *mut c_void),
    pub reference_create: unsafe extern "C-unwind" fn(This) -> c_int,
    pub reference_free: unsafe extern "C-unwind" fn(This, c_int),
    pub reference_push: unsafe extern "C-unwind" fn(This, c_int),
    pub push_special: unsafe extern "C-unwind" fn(This, c_int),
    pub is_type: unsafe extern "C-unwind" fn(This, c_int, c_int) -> bool,
    pub get_type: unsafe extern "C-unwind" fn(This, c_int) -> c_int,
    pub get_type_name: unsafe extern "C-unwind" fn(This, c_int) -> *const c_char,
    pub create_meta_table_type: unsafe extern "C-unwind" fn(This, *const c_char, c_int),
    pub check_string: unsafe extern "C-unwind" fn(This, c_int) -> *const c_char,
    pub check_number: unsafe extern "C-unwind" fn(This, c_int) -> f64,
    pub obj_len: unsafe extern "C-unwind" fn(This, c_int) -> c_int,
    pub get_angle: unsafe extern "C-unwind" fn(This, c_int) -> *const [f32; 3],
    pub get_vector: unsafe extern "C-unwind" fn(This, c_int) -> *const [f32; 3],
    pub push_angle: unsafe extern "C-unwind" fn(This, *const [f32; 3]),
    pub push_vector: unsafe extern "C-unwind" fn(This, *const [f32; 3]),
    pub set_state: unsafe extern "C-unwind" fn(This, *mut lua_State),
    pub create_meta_table: unsafe extern "C-unwind" fn(This, *const c_char) -> c_int,
    pub push_meta_table: unsafe extern "C-unwind" fn(This, c_int) -> bool,
    pub push_user_type: unsafe extern "C-unwind" fn(This, *mut c_void, c_int),
    pub set_user_type: unsafe extern "C-unwind" fn(This, c_int, *mut c_void),
}

#[repr(C)]
pub struct LuaBase {
    vtbl: *const VTable,
    pub state: *mut lua_State,
    pub main: *mut lua_State,
    vec_ctype: u32,
    ang_ctype: u32,
    vec_ref: c_int,
    ang_ref: c_int,
    metas_ref: c_int,
    by_id_ref: c_int,
    next_type: c_int,
    zero: [f32; 3],
    proxy: UserData,
    custom_names: Vec<(c_int, CString)>,
}

#[inline]
unsafe fn st(t: This) -> *mut lua_State {
    (*t).state
}

unsafe fn type_of(t: This, L: *mut lua_State, idx: c_int) -> c_int {
    let ty = lua_type(L, idx);
    match ty {
        LUA_TCDATA => {
            let id = lua_lemni_cdatatype(L, idx);
            if id != 0 && id == (*t).vec_ctype {
                TYPE_VECTOR
            } else if id != 0 && id == (*t).ang_ctype {
                TYPE_ANGLE
            } else {
                -1
            }
        }
        LUA_TUSERDATA => {
            if lua_getmetatable(L, idx) == 0 {
                return LUA_TUSERDATA;
            }
            lua_pushstring(L, c"MetaID".as_ptr());
            lua_rawget(L, -2);
            let r = if lua_type(L, -1) == LUA_TNUMBER { lua_tonumber(L, -1) as c_int } else { LUA_TUSERDATA };
            pop(L, 2);
            r
        }
        _ => ty,
    }
}

unsafe fn push_by_id(t: This, L: *mut lua_State, id: c_int) -> bool {
    lua_rawgeti(L, LUA_REGISTRYINDEX, (*t).by_id_ref);
    lua_rawgeti(L, -1, id);
    lua_remove(L, -2);
    if lua_type(L, -1) == LUA_TNIL {
        pop(L, 1);
        return false;
    }
    true
}

unsafe fn id_used(t: This, L: *mut lua_State, id: c_int) -> bool {
    let used = push_by_id(t, L, id);
    if used {
        pop(L, 1);
    }
    used
}

unsafe fn alloc_id(t: This, L: *mut lua_State) -> c_int {
    loop {
        let id = (*t).next_type;
        (*t).next_type += 1;
        if !id_used(t, L, id) {
            return id;
        }
    }
}

unsafe fn register(t: This, L: *mut lua_State, name: *const c_char, id: c_int) {
    lua_rawgeti(L, LUA_REGISTRYINDEX, (*t).by_id_ref);
    lua_rawgeti(L, -1, id);
    if lua_type(L, -1) == LUA_TNIL {
        pop(L, 1);
        lua_pushvalue(L, -2);
        lua_rawseti(L, -2, id);
    } else {
        pop(L, 1);
    }
    pop(L, 1);
    lua_rawgeti(L, LUA_REGISTRYINDEX, (*t).metas_ref);
    lua_getfield(L, -1, name);
    let missing = lua_type(L, -1) == LUA_TNIL;
    pop(L, 1);
    if missing {
        lua_pushvalue(L, -2);
        lua_setfield(L, -2, name);
    }
    pop(L, 1);
    if id >= TYPE_COUNT && !(*t).custom_names.iter().any(|(i, _)| *i == id) {
        let n = CStr::from_ptr(name).to_owned();
        (*t).custom_names.push((id, n));
    }
}

unsafe fn meta_id_of_top(L: *mut lua_State) -> Option<c_int> {
    lua_pushstring(L, c"MetaID".as_ptr());
    lua_rawget(L, -2);
    let r = if lua_type(L, -1) == LUA_TNUMBER { Some(lua_tonumber(L, -1) as c_int) } else { None };
    pop(L, 1);
    r
}

unsafe fn ensure_meta(t: This, L: *mut lua_State, name: *const c_char, forced: Option<c_int>) -> c_int {
    lua_getfield(L, LUA_REGISTRYINDEX, name);
    if lua_type(L, -1) != LUA_TTABLE {
        pop(L, 1);
        lua_rawgeti(L, LUA_REGISTRYINDEX, (*t).metas_ref);
        lua_getfield(L, -1, name);
        lua_remove(L, -2);
        if lua_type(L, -1) != LUA_TTABLE {
            pop(L, 1);
            lua_createtable(L, 0, 4);
            lua_pushstring(L, name);
            lua_setfield(L, -2, c"MetaName".as_ptr());
        }
        lua_pushvalue(L, -1);
        lua_setfield(L, LUA_REGISTRYINDEX, name);
    }
    lua_pushstring(L, c"MetaName".as_ptr());
    lua_rawget(L, -2);
    let unnamed = lua_type(L, -1) == LUA_TNIL;
    pop(L, 1);
    if unnamed {
        lua_pushstring(L, name);
        lua_setfield(L, -2, c"MetaName".as_ptr());
    }
    let id = match meta_id_of_top(L) {
        Some(id) => id,
        None => {
            let id = forced.unwrap_or_else(|| alloc_id(t, L));
            lua_pushinteger(L, id as isize);
            lua_setfield(L, -2, c"MetaID".as_ptr());
            id
        }
    };
    register(t, L, name, id);
    id
}

pub unsafe fn register_meta_from_c(L: *mut lua_State, name: *const c_char, id: c_int) {
    let t = lua_lemni_getluabase(L) as This;
    if t.is_null() {
        return;
    }
    register(t, L, name, id);
}

unsafe extern "C-unwind" fn top(t: This) -> c_int {
    lua_gettop(st(t))
}

unsafe extern "C-unwind" fn push(t: This, idx: c_int) {
    lua_pushvalue(st(t), idx)
}

unsafe extern "C-unwind" fn pop_n(t: This, n: c_int) {
    lua_settop(st(t), -n - 1)
}

unsafe extern "C-unwind" fn get_table(t: This, idx: c_int) {
    lua_gettable(st(t), idx)
}

unsafe extern "C-unwind" fn get_field(t: This, idx: c_int, k: *const c_char) {
    lua_getfield(st(t), idx, k)
}

unsafe extern "C-unwind" fn set_field(t: This, idx: c_int, k: *const c_char) {
    lua_setfield(st(t), idx, k)
}

unsafe extern "C-unwind" fn create_table(t: This) {
    lua_createtable(st(t), 0, 0)
}

unsafe extern "C-unwind" fn set_table(t: This, idx: c_int) {
    lua_settable(st(t), idx)
}

unsafe extern "C-unwind" fn set_meta_table(t: This, idx: c_int) {
    lua_setmetatable(st(t), idx);
}

unsafe extern "C-unwind" fn get_meta_table(t: This, idx: c_int) -> bool {
    let L = st(t);
    if lua_type(L, idx) == LUA_TCDATA {
        let ty = type_of(t, L, idx);
        if ty == TYPE_VECTOR || ty == TYPE_ANGLE {
            return push_by_id(t, L, ty);
        }
    }
    lua_getmetatable(L, idx) != 0
}

unsafe extern "C-unwind" fn call(t: This, nargs: c_int, nres: c_int) {
    lua_call(st(t), nargs, nres)
}

unsafe extern "C-unwind" fn pcall(t: This, nargs: c_int, nres: c_int, errf: c_int) -> c_int {
    lua_pcall(st(t), nargs, nres, errf)
}

unsafe extern "C-unwind" fn equal(t: This, a: c_int, b: c_int) -> c_int {
    lua_equal(st(t), a, b)
}

unsafe extern "C-unwind" fn raw_equal(t: This, a: c_int, b: c_int) -> c_int {
    lua_rawequal(st(t), a, b)
}

unsafe extern "C-unwind" fn insert(t: This, idx: c_int) {
    lua_insert(st(t), idx)
}

unsafe extern "C-unwind" fn remove(t: This, idx: c_int) {
    lua_remove(st(t), idx)
}

unsafe extern "C-unwind" fn next(t: This, idx: c_int) -> c_int {
    lua_next(st(t), idx)
}

unsafe extern "C-unwind" fn new_userdata(t: This, size: u32) -> *mut c_void {
    lua_newuserdata(st(t), size as usize)
}

unsafe extern "C-unwind" fn throw_error(t: This, msg: *const c_char) {
    let L = st(t);
    lua_pushstring(L, msg);
    lua_error(L);
}

unsafe extern "C-unwind" fn check_type(t: This, idx: c_int, ty: c_int) {
    let L = st(t);
    if type_of(t, L, idx) != ty {
        luaL_typerror(L, idx, get_type_name(t, ty));
    }
}

unsafe extern "C-unwind" fn arg_error(t: This, n: c_int, msg: *const c_char) {
    luaL_argerror(st(t), n, msg);
}

unsafe extern "C-unwind" fn raw_get(t: This, idx: c_int) {
    lua_rawget(st(t), idx)
}

unsafe extern "C-unwind" fn raw_set(t: This, idx: c_int) {
    lua_rawset(st(t), idx)
}

unsafe extern "C-unwind" fn get_string(t: This, idx: c_int, out_len: *mut u32) -> *const c_char {
    let mut len = 0usize;
    let p = lua_tolstring(st(t), idx, &mut len);
    if !out_len.is_null() {
        *out_len = if p.is_null() { 0 } else { len as u32 };
    }
    p
}

unsafe extern "C-unwind" fn get_number(t: This, idx: c_int) -> f64 {
    lua_tonumber(st(t), idx)
}

unsafe extern "C-unwind" fn get_bool(t: This, idx: c_int) -> bool {
    lua_toboolean(st(t), idx) != 0
}

unsafe extern "C-unwind" fn get_cfunction(t: This, idx: c_int) -> CFn {
    lua_tocfunction(st(t), idx)
}

unsafe extern "C-unwind" fn get_userdata(t: This, idx: c_int) -> *mut c_void {
    let L = st(t);
    let p = lua_touserdata(L, idx);
    if !p.is_null() && lua_type(L, idx) == LUA_TUSERDATA && lua_objlen(L, idx) == 0 {
        (*t).proxy = UserData { data: std::ptr::null_mut(), ty: type_of(t, L, idx) as u8 };
        return &mut (*t).proxy as *mut UserData as *mut c_void;
    }
    p
}

unsafe extern "C-unwind" fn push_nil(t: This) {
    lua_pushnil(st(t))
}

unsafe extern "C-unwind" fn push_string(t: This, s: *const c_char, len: u32) {
    if len == 0 {
        lua_pushstring(st(t), s)
    } else {
        lua_pushlstring(st(t), s, len as usize)
    }
}

unsafe extern "C-unwind" fn push_number(t: This, n: f64) {
    lua_pushnumber(st(t), n)
}

unsafe extern "C-unwind" fn push_bool(t: This, b: usize) {
    lua_pushboolean(st(t), (b & 0xFF != 0) as c_int)
}

unsafe extern "C-unwind" fn push_cfunction(t: This, f: CFn) {
    match f {
        Some(f) => lua_pushcclosure(st(t), f, 0),
        None => lua_pushnil(st(t)),
    }
}

unsafe extern "C-unwind" fn push_cclosure(t: This, f: CFn, n: c_int) {
    match f {
        Some(f) => lua_pushcclosure(st(t), f, n),
        None => {
            pop(st(t), n);
            lua_pushnil(st(t))
        }
    }
}

unsafe extern "C-unwind" fn push_userdata(t: This, p: *mut c_void) {
    lua_pushlightuserdata(st(t), p)
}

unsafe extern "C-unwind" fn reference_create(t: This) -> c_int {
    luaL_ref(st(t), LUA_REGISTRYINDEX)
}

unsafe extern "C-unwind" fn reference_free(t: This, r: c_int) {
    luaL_unref(st(t), LUA_REGISTRYINDEX, r)
}

unsafe extern "C-unwind" fn reference_push(t: This, r: c_int) {
    lua_rawgeti(st(t), LUA_REGISTRYINDEX, r)
}

unsafe extern "C-unwind" fn push_special(t: This, which: c_int) {
    let L = st(t);
    match which {
        0 => lua_pushvalue(L, LUA_GLOBALSINDEX),
        1 => lua_pushvalue(L, LUA_ENVIRONINDEX),
        2 => lua_pushvalue(L, LUA_REGISTRYINDEX),
        _ => lua_pushnil(L),
    }
}

unsafe extern "C-unwind" fn is_type(t: This, idx: c_int, ty: c_int) -> bool {
    type_of(t, st(t), idx) == ty
}

unsafe extern "C-unwind" fn get_type(t: This, idx: c_int) -> c_int {
    type_of(t, st(t), idx)
}

unsafe extern "C-unwind" fn get_type_name(t: This, ty: c_int) -> *const c_char {
    if (0..TYPE_COUNT).contains(&ty) {
        return TYPE_NAMES[ty as usize].as_ptr();
    }
    if let Some((_, n)) = (*t).custom_names.iter().find(|(i, _)| *i == ty) {
        return n.as_ptr();
    }
    c"none".as_ptr()
}

unsafe extern "C-unwind" fn create_meta_table_type(t: This, name: *const c_char, ty: c_int) {
    ensure_meta(t, st(t), name, Some(ty));
}

unsafe extern "C-unwind" fn check_string(t: This, idx: c_int) -> *const c_char {
    luaL_checklstring(st(t), idx, std::ptr::null_mut())
}

unsafe extern "C-unwind" fn check_number(t: This, idx: c_int) -> f64 {
    luaL_checknumber(st(t), idx)
}

unsafe extern "C-unwind" fn obj_len(t: This, idx: c_int) -> c_int {
    lua_objlen(st(t), idx) as c_int
}

unsafe fn get_vec3(t: This, idx: c_int, want: c_int) -> *const [f32; 3] {
    let L = st(t);
    if lua_type(L, idx) == LUA_TCDATA && type_of(t, L, idx) == want {
        let p = lua_topointer(L, idx) as *const [f32; 3];
        if !p.is_null() {
            return p;
        }
    }
    (*t).zero = [0.0; 3];
    &(*t).zero
}

unsafe extern "C-unwind" fn get_angle(t: This, idx: c_int) -> *const [f32; 3] {
    get_vec3(t, idx, TYPE_ANGLE)
}

unsafe extern "C-unwind" fn get_vector(t: This, idx: c_int) -> *const [f32; 3] {
    get_vec3(t, idx, TYPE_VECTOR)
}

unsafe fn push_vec3(t: This, r: c_int, v: *const [f32; 3]) {
    let L = st(t);
    let v = if v.is_null() { [0.0; 3] } else { *v };
    lua_rawgeti(L, LUA_REGISTRYINDEX, r);
    lua_pushnumber(L, v[0] as f64);
    lua_pushnumber(L, v[1] as f64);
    lua_pushnumber(L, v[2] as f64);
    lua_call(L, 3, 1);
}

unsafe extern "C-unwind" fn push_angle(t: This, v: *const [f32; 3]) {
    push_vec3(t, (*t).ang_ref, v)
}

unsafe extern "C-unwind" fn push_vector(t: This, v: *const [f32; 3]) {
    push_vec3(t, (*t).vec_ref, v)
}

unsafe extern "C-unwind" fn set_state(t: This, L: *mut lua_State) {
    (*t).state = L;
}

unsafe extern "C-unwind" fn create_meta_table(t: This, name: *const c_char) -> c_int {
    ensure_meta(t, st(t), name, None)
}

unsafe extern "C-unwind" fn push_meta_table(t: This, ty: c_int) -> bool {
    push_by_id(t, st(t), ty)
}

unsafe extern "C-unwind" fn push_user_type(t: This, data: *mut c_void, ty: c_int) {
    let L = st(t);
    let ud = lua_newuserdata(L, std::mem::size_of::<UserData>()) as *mut UserData;
    (*ud).data = data;
    (*ud).ty = ty as u8;
    if push_by_id(t, L, ty) {
        lua_setmetatable(L, -2);
    }
}

unsafe extern "C-unwind" fn set_user_type(t: This, idx: c_int, data: *mut c_void) {
    let L = st(t);
    let ud = lua_touserdata(L, idx) as *mut UserData;
    if !ud.is_null() && lua_type(L, idx) == LUA_TUSERDATA && lua_objlen(L, idx) >= std::mem::size_of::<*mut c_void>() {
        (*ud).data = data;
    }
}

pub static VTABLE: VTable = VTable {
    top,
    push,
    pop: pop_n,
    get_table,
    get_field,
    set_field,
    create_table,
    set_table,
    set_meta_table,
    get_meta_table,
    call,
    pcall,
    equal,
    raw_equal,
    insert,
    remove,
    next,
    new_userdata,
    throw_error,
    check_type,
    arg_error,
    raw_get,
    raw_set,
    get_string,
    get_number,
    get_bool,
    get_cfunction,
    get_userdata,
    push_nil,
    push_string,
    push_number,
    push_bool,
    push_cfunction,
    push_cclosure,
    push_userdata,
    reference_create,
    reference_free,
    reference_push,
    push_special,
    is_type,
    get_type,
    get_type_name,
    create_meta_table_type,
    check_string,
    check_number,
    obj_len,
    get_angle,
    get_vector,
    push_angle,
    push_vector,
    set_state,
    create_meta_table,
    push_meta_table,
    push_user_type,
    set_user_type,
};

pub const VTABLE_SLOTS: usize = 55;
const _: () = assert!(std::mem::size_of::<VTable>() == VTABLE_SLOTS * 8);

unsafe fn ref_global_fn(L: *mut lua_State, name: &CStr) -> Result<c_int, String> {
    lua_getfield(L, LUA_REGISTRYINDEX, c"lemni_ienv".as_ptr());
    lua_getfield(L, -1, name.as_ptr());
    lua_remove(L, -2);
    if lua_type(L, -1) != 6 {
        pop(L, 1);
        return Err(format!("{} missing", name.to_string_lossy()));
    }
    Ok(luaL_ref(L, LUA_REGISTRYINDEX))
}

unsafe fn ctype_of(L: *mut lua_State, r: c_int) -> u32 {
    lua_rawgeti(L, LUA_REGISTRYINDEX, r);
    lua_call(L, 0, 1);
    let id = lua_lemni_cdatatype(L, -1);
    pop(L, 1);
    id
}

impl LuaBase {
    pub unsafe fn create(L: *mut lua_State) -> Result<Box<LuaBase>, String> {
        let main = lua_lemni_mainthread(L);
        let vec_ref = ref_global_fn(L, c"__lemni_vec")?;
        let ang_ref = ref_global_fn(L, c"__lemni_ang")?;
        let vec_ctype = ctype_of(L, vec_ref);
        let ang_ctype = ctype_of(L, ang_ref);
        lua_getfield(L, LUA_REGISTRYINDEX, c"lemni_ienv".as_ptr());
        lua_getfield(L, -1, c"__lemni_metas".as_ptr());
        lua_remove(L, -2);
        if lua_type(L, -1) != LUA_TTABLE {
            pop(L, 1);
            lua_createtable(L, 0, 0);
        }
        let metas_ref = luaL_ref(L, LUA_REGISTRYINDEX);
        lua_createtable(L, 64, 0);
        let by_id_ref = luaL_ref(L, LUA_REGISTRYINDEX);
        let mut lb = Box::new(LuaBase {
            vtbl: &VTABLE,
            state: main,
            main,
            vec_ctype,
            ang_ctype,
            vec_ref,
            ang_ref,
            metas_ref,
            by_id_ref,
            next_type: TYPE_COUNT,
            zero: [0.0; 3],
            proxy: UserData { data: std::ptr::null_mut(), ty: 0 },
            custom_names: Vec::new(),
        });
        let t: This = &mut *lb;
        for (name, id) in [(c"Entity", TYPE_ENTITY), (c"Vector", TYPE_VECTOR), (c"Angle", TYPE_ANGLE)] {
            lua_rawgeti(L, LUA_REGISTRYINDEX, metas_ref);
            lua_getfield(L, -1, name.as_ptr());
            if lua_type(L, -1) == LUA_TTABLE {
                lua_rawgeti(L, LUA_REGISTRYINDEX, by_id_ref);
                lua_pushvalue(L, -2);
                lua_rawseti(L, -2, id);
                pop(L, 1);
            }
            pop(L, 2);
        }
        lua_rawgeti(L, LUA_REGISTRYINDEX, metas_ref);
        lua_pushnil(L);
        while lua_next(L, -2) != 0 {
            if lua_type(L, -2) == LUA_TSTRING && lua_type(L, -1) == LUA_TTABLE {
                let name = lua_tolstring(L, -2, std::ptr::null_mut());
                lua_getfield(L, LUA_REGISTRYINDEX, name);
                let missing = lua_type(L, -1) == LUA_TNIL;
                pop(L, 1);
                if missing {
                    lua_pushvalue(L, -1);
                    lua_setfield(L, LUA_REGISTRYINDEX, name);
                }
                if let Some(id) = meta_id_of_top(L) {
                    if !id_used(t, L, id) {
                        lua_rawgeti(L, LUA_REGISTRYINDEX, by_id_ref);
                        lua_pushvalue(L, -2);
                        lua_rawseti(L, -2, id);
                        pop(L, 1);
                    }
                }
            }
            pop(L, 1);
        }
        pop(L, 1);
        lua_lemni_setluabase(L, t as *mut c_void);
        Ok(lb)
    }

    pub fn reset_state(&mut self) {
        self.state = self.main;
    }
}
