use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[cfg_attr(target_os = "linux", link(name = "dl"))]
unsafe extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
    fn dlerror() -> *const c_char;
}

pub const RTLD_LAZY: c_int = 1;
pub const RTLD_NOW: c_int = 2;
pub const RTLD_LOCAL: c_int = 0;

fn last_error() -> String {
    let e = unsafe { dlerror() };
    if e.is_null() {
        "unknown error".into()
    } else {
        unsafe { CStr::from_ptr(e) }.to_string_lossy().into_owned()
    }
}

pub fn open(path: &Path, flags: c_int) -> Result<*mut c_void, String> {
    let c = CString::new(path.as_os_str().as_bytes()).map_err(|_| "path contains a NUL byte".to_string())?;
    let h = unsafe { dlopen(c.as_ptr(), flags) };
    if h.is_null() {
        Err(last_error())
    } else {
        Ok(h)
    }
}

pub fn load_library(path: &Path, _altered: bool) -> Result<*mut c_void, String> {
    match open(path, RTLD_NOW | RTLD_LOCAL) {
        Ok(h) => Ok(h),
        Err(e) if e.contains("undefined symbol") => match open(path, RTLD_LAZY | RTLD_LOCAL) {
            Ok(h) => {
                tracing::warn!("binary module {} references functions that are not provided ({e}), loaded anyway", path.display());
                Ok(h)
            }
            Err(e2) => Err(format!("dlopen({}) failed: {e2}", path.display())),
        },
        Err(e) => Err(format!("dlopen({}) failed: {e}", path.display())),
    }
}

pub fn proc_address(h: *mut c_void, name: &CStr) -> Option<usize> {
    let p = unsafe { dlsym(h, name.as_ptr()) };
    if p.is_null() {
        None
    } else {
        Some(p as usize)
    }
}

pub fn free_library(h: usize) {
    unsafe {
        dlclose(h as *mut c_void);
    }
}
