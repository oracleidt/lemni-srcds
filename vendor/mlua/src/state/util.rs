use std::os::raw::c_int;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::Arc;

use crate::error::{Error, Result};
use crate::state::{ExtraData, RawLua};
use crate::util::{self, get_internal_metatable, WrappedFailure};

struct StateGuard<'a>(&'a RawLua, *mut ffi::lua_State);

impl<'a> StateGuard<'a> {
    fn new(inner: &'a RawLua, mut state: *mut ffi::lua_State) -> Self {
        state = inner.state.replace(state);
        Self(inner, state)
    }
}

impl Drop for StateGuard<'_> {
    fn drop(&mut self) {
        self.0.state.set(self.1);
    }
}

// An optimized version of `callback_error` that does not allocate `WrappedFailure` userdata
// and instead reuses unused values from previous calls (or allocates new).
pub(super) unsafe fn callback_error_ext<F, R>(
    state: *mut ffi::lua_State,
    mut extra: *mut ExtraData,
    f: F,
) -> R
where
    F: FnOnce(*mut ExtraData, c_int) -> Result<R>,
{
    if extra.is_null() {
        extra = ExtraData::get(state);
    }

    let nargs = ffi::lua_gettop(state);

    enum PreallocatedFailure {
        New(*mut WrappedFailure),
        Reserved,
    }

    impl PreallocatedFailure {
        unsafe fn reserve(state: *mut ffi::lua_State, extra: *mut ExtraData) -> Self {
            if (*extra).wrapped_failure_top > 0 {
                (*extra).wrapped_failure_top -= 1;
                return PreallocatedFailure::Reserved;
            }

            // We need to check stack for Luau in case when callback is called from interrupt
            // See https://github.com/luau-lang/luau/issues/446 and mlua #142 and #153
            #[cfg(feature = "luau")]
            ffi::lua_rawcheckstack(state, 2);
            // Place it to the beginning of the stack
            let ud = WrappedFailure::new_userdata(state);
            ffi::lua_insert(state, 1);
            PreallocatedFailure::New(ud)
        }

        #[cold]
        unsafe fn r#use(&self, state: *mut ffi::lua_State, extra: *mut ExtraData) -> *mut WrappedFailure {
            let ref_thread = (*extra).ref_thread;
            match *self {
                PreallocatedFailure::New(ud) => {
                    ffi::lua_settop(state, 1);
                    ud
                }
                PreallocatedFailure::Reserved => {
                    let index = (*extra).wrapped_failure_pool.pop().unwrap();
                    ffi::lua_settop(state, 0);
                    #[cfg(feature = "luau")]
                    ffi::lua_rawcheckstack(state, 2);
                    ffi::lua_xpush(ref_thread, state, index);
                    ffi::lua_pushnil(ref_thread);
                    ffi::lua_replace(ref_thread, index);
                    (*extra).ref_free.push(index);
                    ffi::lua_touserdata(state, -1) as *mut WrappedFailure
                }
            }
        }

        unsafe fn release(self, state: *mut ffi::lua_State, extra: *mut ExtraData) {
            let ref_thread = (*extra).ref_thread;
            match self {
                PreallocatedFailure::New(_) => {
                    ffi::lua_rotate(state, 1, -1);
                    ffi::lua_xmove(state, ref_thread, 1);
                    let index = ref_stack_pop(extra);
                    (*extra).wrapped_failure_pool.push(index);
                    (*extra).wrapped_failure_top += 1;
                }
                PreallocatedFailure::Reserved => (*extra).wrapped_failure_top += 1,
            }
        }
    }

    // We cannot shadow Rust errors with Lua ones, so we need to reserve pre-allocated memory
    // to store a wrapped failure (error or panic) *before* we proceed.
    let prealloc_failure = PreallocatedFailure::reserve(state, extra);

    match catch_unwind(AssertUnwindSafe(|| {
        let rawlua = (*extra).raw_lua();
        let _guard = StateGuard::new(rawlua, state);
        f(extra, nargs)
    })) {
        Ok(Ok(r)) => {
            // Return unused `WrappedFailure` to the pool
            prealloc_failure.release(state, extra);
            r
        }
        Ok(Err(err)) => {
            if let Some(msg) = gmod_error_message(state, nargs, &err) {
                prealloc_failure.release(state, extra);
                drop(err);
                ffi::lua_settop(state, 0);
                ffi::lua_pushlstring(state, msg.as_ptr() as *const _, msg.len());
                ffi::lua_error(state)
            }
            let wrapped_error = prealloc_failure.r#use(state, extra);

            // Build `CallbackError` with traceback
            let traceback = if ffi::lua_checkstack(state, ffi::LUA_TRACEBACK_STACK) != 0 {
                ffi::luaL_traceback(state, state, ptr::null(), 0);
                let traceback = util::to_string(state, -1);
                ffi::lua_pop(state, 1);
                traceback
            } else {
                "<not enough stack space for traceback>".to_string()
            };
            let cause = Arc::new(err);
            ptr::write(
                wrapped_error,
                WrappedFailure::Error(Error::CallbackError { traceback, cause }),
            );
            get_internal_metatable::<WrappedFailure>(state);
            ffi::lua_setmetatable(state, -2);

            ffi::lua_error(state)
        }
        Err(p) => {
            let wrapped_panic = prealloc_failure.r#use(state, extra);
            ptr::write(wrapped_panic, WrappedFailure::Panic(Some(p)));
            get_internal_metatable::<WrappedFailure>(state);
            ffi::lua_setmetatable(state, -2);
            ffi::lua_error(state)
        }
    }
}

pub(super) unsafe fn ref_stack_pop(extra: *mut ExtraData) -> c_int {
    let extra = &mut *extra;
    if let Some(free) = extra.ref_free.pop() {
        ffi::lua_replace(extra.ref_thread, free);
        return free;
    }

    // Try to grow max stack size
    if extra.ref_stack_top >= extra.ref_stack_size {
        let mut inc = extra.ref_stack_size; // Try to double stack size
        while inc > 0 && ffi::lua_checkstack(extra.ref_thread, inc) == 0 {
            inc /= 2;
        }
        if inc == 0 {
            // Pop item on top of the stack to avoid stack leaking and successfully run destructors
            // during unwinding.
            ffi::lua_pop(extra.ref_thread, 1);
            let top = extra.ref_stack_top;
            // It is a user error to create enough references to exhaust the Lua max stack size for
            // the ref thread.
            panic!("cannot create a Lua reference, out of auxiliary stack space (used {top} slots)");
        }
        extra.ref_stack_size += inc;
    }
    extra.ref_stack_top += 1;
    extra.ref_stack_top
}


fn rust_type_to_lua(t: &str) -> String {
    let base = t.rsplit("::").next().unwrap_or(t);
    let base = base.trim_start_matches("Option<").trim_end_matches('>');
    match base {
        "String" | "string" | "str" | "BorrowedStr" | "BString" | "BStr" | "OsString" | "PathBuf" | "CString" => "string".into(),
        "i8" | "u8" | "i16" | "u16" | "i32" | "u32" | "i64" | "u64" | "i128" | "u128" | "isize" | "usize" | "f32" | "f64" | "Integer" | "Number" | "integer" | "number" => "number".into(),
        "bool" | "boolean" => "boolean".into(),
        "Table" | "table" => "table".into(),
        "Function" | "function" => "function".into(),
        "Thread" | "thread" => "thread".into(),
        "AnyUserData" | "UserData" | "userdata" | "LightUserData" => "userdata".into(),
        "nil" => "nil".into(),
        other => other.to_string(),
    }
}

unsafe fn arg_type_name(state: *mut ffi::lua_State, idx: c_int, nargs: c_int) -> String {
    if idx > nargs || idx < 1 {
        return "no value".into();
    }
    let t = ffi::lua_type(state, idx);
    if t == 10 {
        return "userdata".into();
    }
    let p = ffi::lua_typename(state, t);
    if p.is_null() {
        return "?".into();
    }
    std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
}

unsafe fn gmod_error_message(state: *mut ffi::lua_State, nargs: c_int, err: &Error) -> Option<String> {
    match err {
        Error::CallbackError { cause, .. } => gmod_error_message(state, nargs, cause),
        Error::BadArgument { pos, cause, .. } => {
            let expected = match cause.as_ref() {
                Error::FromLuaConversionError { to, .. } => format!("{} expected", rust_type_to_lua(to)),
                Error::RuntimeError(m) => return Some(m.split("\nstack traceback:").next().unwrap_or(m).to_string()),
                other => return Some(other.to_string()),
            };
            let mut narg = *pos as c_int;
            let got = arg_type_name(state, narg, nargs);
            let extramsg = format!("{expected}, got {got}");
            let mut ar: ffi::lua_Debug = std::mem::zeroed();
            if ffi::lua_getstack(state, 0, &mut ar) == 0 {
                return Some(format!("bad argument #{narg} ({extramsg})"));
            }
            ffi::lua_getinfo(state, b"n\0".as_ptr() as *const _, &mut ar);
            let namewhat = if ar.namewhat.is_null() { String::new() } else { std::ffi::CStr::from_ptr(ar.namewhat).to_string_lossy().into_owned() };
            let name = if ar.name.is_null() { None } else { Some(std::ffi::CStr::from_ptr(ar.name).to_string_lossy().into_owned()) };
            ffi::luaL_where(state, 1);
            let wh = util::to_string(state, -1);
            ffi::lua_pop(state, 1);
            if namewhat == "method" {
                narg -= 1;
                if narg == 0 {
                    return Some(format!("{wh}calling '{}' on bad self ({extramsg})", name.unwrap_or_else(|| "?".into())));
                }
            }
            Some(format!("{wh}bad argument #{narg} to '{}' ({extramsg})", name.unwrap_or_else(|| "?".into())))
        }
        Error::RuntimeError(m) => Some(m.split("\nstack traceback:").next().unwrap_or(m).to_string()),
        Error::SyntaxError { message, .. } => Some(message.clone()),
        Error::MemoryError(m) => Some(m.clone()),
        Error::FromLuaConversionError { from, to, .. } => Some(format!("{} expected, got {}", rust_type_to_lua(to), from)),
        Error::ExternalError(e) => Some(e.to_string()),
        Error::WithContext { cause, .. } => gmod_error_message(state, nargs, cause),
        _ => None,
    }
}
