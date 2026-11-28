use crate::kv;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Detected {
    pub appid: u32,
    pub root: PathBuf,
    pub game_dir: PathBuf,
    pub buildid: String,
}

#[cfg(windows)]
fn reg_string(hive: windows_sys::Win32::System::Registry::HKEY, key: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_SZ};
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let k = wide(key);
    let v = wide(value);
    let mut buf = vec![0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(hive, k.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut len)
    };
    if rc != 0 {
        return None;
    }
    let n = (len as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..n.min(buf.len())]).trim_end_matches('\0').to_string())
}

pub fn steam_roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        if let Some(p) = reg_string(HKEY_CURRENT_USER, "Software\\Valve\\Steam", "SteamPath") {
            out.push(PathBuf::from(p));
        }
        if let Some(p) = reg_string(HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\Valve\\Steam", "InstallPath") {
            out.push(PathBuf::from(p));
        }
        if let Some(p) = reg_string(HKEY_LOCAL_MACHINE, "SOFTWARE\\Valve\\Steam", "InstallPath") {
            out.push(PathBuf::from(p));
        }
        out.push(PathBuf::from("C:\\Program Files (x86)\\Steam"));
    }
    #[cfg(unix)]
    {
        if let Some(h) = std::env::var_os("HOME") {
            let h = PathBuf::from(h);
            out.push(h.join(".steam/steam"));
            out.push(h.join(".local/share/Steam"));
        }
    }
    let mut uniq: Vec<PathBuf> = Vec::new();
    for p in out {
        let canon = std::fs::canonicalize(&p).unwrap_or(p);
        if canon.is_dir() && !uniq.contains(&canon) {
            uniq.push(canon);
        }
    }
    uniq
}

pub fn library_folders(steam_root: &Path) -> Vec<PathBuf> {
    let mut out = vec![steam_root.to_path_buf()];
    if let Ok(text) = std::fs::read(steam_root.join("steamapps").join("libraryfolders.vdf")) {
        let kv = kv::parse(&text);
        let lf = kv.get("libraryfolders").or_else(|| kv.get("LibraryFolders"));
        if let Some(lf) = lf {
            for (k, v) in lf.children() {
                if k.parse::<u32>().is_err() {
                    continue;
                }
                let p = match v {
                    kv::Kv::Str(s) => Some(s.clone()),
                    kv::Kv::Obj(_) => v.get_str("path").map(|s| s.to_string()),
                };
                if let Some(p) = p {
                    let pb = PathBuf::from(p);
                    if !out.iter().any(|o| o == &pb) {
                        out.push(pb);
                    }
                }
            }
        }
    }
    out
}

pub fn check_library(lib: &Path, appid: u32) -> Option<Detected> {
    let acf = std::fs::read(lib.join("steamapps").join(format!("appmanifest_{appid}.acf"))).ok()?;
    let kv = kv::parse(&acf);
    let st = kv.get("AppState")?;
    let flags: u32 = st.get_str("StateFlags").and_then(|s| s.parse().ok()).unwrap_or(0);
    if flags & 4 == 0 {
        return None;
    }
    let dir = st.get_str("installdir")?;
    let root = lib.join("steamapps").join("common").join(dir);
    valid_root(&root).then(|| Detected {
        appid,
        game_dir: root.join("garrysmod"),
        root,
        buildid: st.get_str("buildid").unwrap_or("").to_string(),
    })
}

pub fn valid_root(root: &Path) -> bool {
    let gm = root.join("garrysmod");
    gm.join("garrysmod_dir.vpk").is_file() && gm.join("gamemodes").is_dir() && gm.join("lua").is_dir()
}

pub fn find_existing_installs() -> Vec<Detected> {
    let mut out = Vec::new();
    for root in steam_roots() {
        for lib in library_folders(&root) {
            for appid in [4020u32, 4000] {
                if let Some(d) = check_library(&lib, appid) {
                    if !out.iter().any(|o: &Detected| o.root == d.root) {
                        out.push(d);
                    }
                }
            }
        }
    }
    out.sort_by_key(|d| if d.appid == 4020 { 0 } else { 1 });
    out
}
