use std::ffi::c_void;
use std::path::{Path, PathBuf};

pub struct Library {
    handle: *mut c_void,
    pub path: PathBuf,
}

unsafe impl Send for Library {}
unsafe impl Sync for Library {}

#[cfg(windows)]
fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
impl Library {
    pub fn open(path: &Path) -> Result<Library, String> {
        use windows_sys::Win32::System::LibraryLoader::{LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH};
        let w = wide(path);
        let h = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
        if h.is_null() {
            return Err(format!("LoadLibrary {} failed: {}", path.display(), std::io::Error::last_os_error()));
        }
        Ok(Library { handle: h as *mut c_void, path: path.to_path_buf() })
    }

    pub fn symbol(&self, name: &str) -> Option<*const c_void> {
        use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
        let mut n = name.as_bytes().to_vec();
        n.push(0);
        let p = unsafe { GetProcAddress(self.handle as _, n.as_ptr()) };
        p.map(|f| f as *const c_void)
    }

    pub fn add_search_dir(dir: &Path) -> bool {
        use windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW;
        let w = wide(dir);
        unsafe { SetDllDirectoryW(w.as_ptr()) != 0 }
    }
}

#[cfg(not(windows))]
mod dl {
    use std::ffi::{c_char, c_int, c_void};
    #[cfg_attr(target_os = "linux", link(name = "dl"))]
    unsafe extern "C" {
        pub fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
        pub fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        pub fn dlerror() -> *const c_char;
    }
    pub const RTLD_NOW: c_int = 2;
    pub const RTLD_GLOBAL: c_int = 0x100;
}

#[cfg(not(windows))]
impl Library {
    pub fn open(path: &Path) -> Result<Library, String> {
        use std::os::unix::ffi::OsStrExt;
        let mut c = path.as_os_str().as_bytes().to_vec();
        c.push(0);
        let h = unsafe { dl::dlopen(c.as_ptr() as *const _, dl::RTLD_NOW | dl::RTLD_GLOBAL) };
        if h.is_null() {
            let e = unsafe { dl::dlerror() };
            let msg = if e.is_null() { "unknown error".to_string() } else { unsafe { std::ffi::CStr::from_ptr(e) }.to_string_lossy().into_owned() };
            return Err(format!("dlopen {} failed: {msg}", path.display()));
        }
        Ok(Library { handle: h, path: path.to_path_buf() })
    }

    pub fn symbol(&self, name: &str) -> Option<*const c_void> {
        let mut n = name.as_bytes().to_vec();
        n.push(0);
        let p = unsafe { dl::dlsym(self.handle, n.as_ptr() as *const _) };
        (!p.is_null()).then_some(p as *const c_void)
    }

    pub fn add_search_dir(_dir: &Path) -> bool {
        false
    }
}
