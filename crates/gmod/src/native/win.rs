use std::ffi::c_void;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW, GetProcAddress, LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH};

fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

pub fn describe(code: u32) -> String {
    let hint = match code {
        126 => " (the module or one of its DLL dependencies was not found)",
        127 => " (the module imports a function that is not provided)",
        193 => " (not a valid x64 DLL)",
        _ => "",
    };
    format!("{}{hint}", std::io::Error::from_raw_os_error(code as i32))
}

pub fn load_library(path: &Path, altered: bool) -> Result<*mut c_void, String> {
    let w = wide(path.as_os_str());
    let h = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), if altered { LOAD_WITH_ALTERED_SEARCH_PATH } else { 0 }) };
    if h.is_null() {
        let code = unsafe { GetLastError() };
        return Err(format!("LoadLibrary({}) failed: {}", path.display(), describe(code)));
    }
    Ok(h as *mut c_void)
}

pub fn module_handle(name: &str) -> Option<*mut c_void> {
    let w = wide(std::ffi::OsStr::new(name));
    let h = unsafe { GetModuleHandleW(w.as_ptr()) };
    if h.is_null() {
        None
    } else {
        Some(h as *mut c_void)
    }
}

pub fn module_path(h: *mut c_void) -> Option<PathBuf> {
    let mut buf = vec![0u16; 32768];
    let n = unsafe { GetModuleFileNameW(h as HMODULE, buf.as_mut_ptr(), buf.len() as u32) };
    if n == 0 {
        return None;
    }
    buf.truncate(n as usize);
    Some(PathBuf::from(std::ffi::OsString::from_wide(&buf)))
}

pub fn proc_address(h: *mut c_void, name: &std::ffi::CStr) -> Option<usize> {
    unsafe { GetProcAddress(h as HMODULE, name.as_ptr() as *const u8).map(|f| f as usize) }
}

pub fn current_thread_id() -> u32 {
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }
}

pub fn free_library(h: usize) {
    unsafe {
        FreeLibrary(h as HMODULE);
    }
}
