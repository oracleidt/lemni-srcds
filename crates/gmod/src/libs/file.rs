use crate::{ctx, Runtime};
use mlua::{Lua, Value};
use std::path::PathBuf;
use vfs::PathId;

fn bad_path(p: &str) -> bool {
    let t = p.replace('\\', "/");
    t.starts_with('/') || t.split('/').any(|s| s == "..") || t.contains(':')
}

struct DataCache {
    map: std::collections::HashMap<PathBuf, (u64, u64, std::sync::Arc<Vec<u8>>)>,
    bytes: usize,
}

static DCACHE: parking_lot::Mutex<Option<DataCache>> = parking_lot::Mutex::new(None);

#[cfg(windows)]
fn file_stamp(p: &std::path::Path) -> Option<(u64, u64)> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{GetFileAttributesExW, GetFileExInfoStandard, FILE_ATTRIBUTE_DIRECTORY, WIN32_FILE_ATTRIBUTE_DATA};
    let w: Vec<u16> = p.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut d: WIN32_FILE_ATTRIBUTE_DATA = unsafe { std::mem::zeroed() };
    if unsafe { GetFileAttributesExW(w.as_ptr(), GetFileExInfoStandard, &mut d as *mut _ as *mut core::ffi::c_void) } == 0 {
        return None;
    }
    if d.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        return None;
    }
    let len = ((d.nFileSizeHigh as u64) << 32) | d.nFileSizeLow as u64;
    let mt = ((d.ftLastWriteTime.dwHighDateTime as u64) << 32) | d.ftLastWriteTime.dwLowDateTime as u64;
    Some((mt, len))
}

#[cfg(not(windows))]
fn file_stamp(p: &std::path::Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let md = std::fs::metadata(p).ok()?;
    if !md.is_file() {
        return None;
    }
    Some(((md.mtime() as u64).wrapping_mul(1_000_000_000).wrapping_add(md.mtime_nsec() as u64), md.len()))
}

pub(crate) fn data_invalidate(p: &std::path::Path) {
    if let Some(c) = DCACHE.lock().as_mut() {
        if let Some((_, _, d)) = c.map.remove(p) {
            c.bytes = c.bytes.saturating_sub(d.len());
        }
    }
}

fn data_read(p: &std::path::Path) -> Option<std::sync::Arc<Vec<u8>>> {
    let (mt, len) = file_stamp(p)?;
    if let Some(c) = DCACHE.lock().as_ref() {
        if let Some((m, l, d)) = c.map.get(p) {
            if *m == mt && *l == len {
                return Some(d.clone());
            }
        }
    }
    let d = std::sync::Arc::new(std::fs::read(p).ok()?);
    if d.len() as u64 == len && len <= 4 << 20 && file_stamp(p) == Some((mt, len)) {
        let mut g = DCACHE.lock();
        let c = g.get_or_insert_with(|| DataCache { map: Default::default(), bytes: 0 });
        if c.bytes + d.len() > 64 << 20 || c.map.len() >= 4096 {
            c.map.clear();
            c.bytes = 0;
        }
        if let Some((_, _, old)) = c.map.insert(p.to_path_buf(), (mt, len, d.clone())) {
            c.bytes = c.bytes.saturating_sub(old.len());
        }
        c.bytes += d.len();
    }
    Some(d)
}

fn data_path(lua: &Lua, p: &str) -> Option<PathBuf> {
    if bad_path(p) {
        return None;
    }
    let n = vfs::normalize(p);
    let base = ctx(lua).shared.lock().data_dir.clone();
    Some(base.join(n))
}

fn blocked(name: &str, id: PathId) -> bool {
    if !matches!(id, PathId::Game | PathId::Mod | PathId::BasePath) {
        return false;
    }
    let n = vfs::normalize(name);
    matches!(n.as_str(), "cfg/server.cfg" | "cfg/autoexec.cfg" | "cfg/listenserver.cfg")
}

fn root_path(lua: &Lua, name: &str, exe: bool) -> Option<PathBuf> {
    if !name.is_empty() && bad_path(name) {
        return None;
    }
    let data = ctx(lua).shared.lock().data_dir.clone();
    let data = std::path::absolute(&data).unwrap_or(data);
    let root = data.parent()?.parent()?.to_path_buf();
    let base = if exe { root.join("bin") } else { root };
    Some(base.join(vfs::normalize(name)))
}

fn shown_path(p: &std::path::Path) -> String {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    abs.to_string_lossy().replace('/', "\\").to_ascii_lowercase()
}

fn special_id(path: &Option<String>) -> Option<bool> {
    match path.as_deref().map(|s| s.to_ascii_uppercase()) {
        Some(ref s) if s == "BASE_PATH" => Some(false),
        Some(ref s) if s == "EXECUTABLE_PATH" || s == "GAMEBIN" => Some(true),
        _ => None,
    }
}

fn allowed_write_ext(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    [".txt", ".dat", ".json", ".xml", ".csv", ".jpg", ".jpeg", ".png", ".vtf", ".vmt", ".mp3", ".wav", ".ogg"].iter().any(|e| l.ends_with(e))
}

fn path_id(s: Option<String>) -> PathId {
    match s.as_deref() {
        None => PathId::Data,
        Some(x) => PathId::parse(x).unwrap_or(PathId::Nothing),
    }
}

fn redirect_data(name: String, id: PathId) -> (String, PathId) {
    if matches!(id, PathId::Game | PathId::Mod) {
        let n = vfs::normalize(&name);
        if let Some(rest) = n.strip_prefix("data/") {
            return (rest.to_string(), PathId::Data);
        }
    }
    (name, id)
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    let f = lua.create_table()?;

    f.set(
        "Read",
        lua.create_function(|lua, (name, path): (String, Option<String>)| {
            if let Some(exe) = special_id(&path) {
                let Some(p) = root_path(lua, &name, exe) else { return Ok(None) };
                return Ok(std::fs::read(p).ok().map(|d| lua.create_string(d)).transpose()?);
            }
            let id = if path.is_none() { PathId::Data } else { path_id(path) };
            let (name, id) = redirect_data(name, id);
            if bad_path(&name) || blocked(&name, id) {
                return Ok(None);
            }
            if id == PathId::Data {
                let Some(p) = data_path(lua, &name) else { return Ok(None) };
                return Ok(data_read(&p).map(|d| lua.create_string(&*d)).transpose()?);
            }
            let c = ctx(lua);
            let sh = c.shared.lock();
            let d = if id == PathId::Lua {
                sh.lua_paths.iter().find_map(|pre| sh.vfs.read(&format!("{pre}{name}"), PathId::Game))
            } else {
                sh.vfs.read(&name, id)
            };
            drop(sh);
            Ok(d.map(|d| lua.create_string(d)).transpose()?)
        })?,
    )?;

    f.set(
        "Write",
        lua.create_function(|lua, (name, content): (String, mlua::String)| {
            if !allowed_write_ext(&name) {
                return Ok(false);
            }
            let Some(p) = data_path(lua, &name.to_ascii_lowercase()) else { return Ok(false) };
            if !p.parent().is_some_and(|d| d.is_dir()) {
                return Ok(false);
            }
            data_invalidate(&p);
            let r = std::fs::write(&p, content.as_bytes()).is_ok();
            data_invalidate(&p);
            Ok(r)
        })?,
    )?;

    f.set(
        "Append",
        lua.create_function(|lua, (name, content): (String, mlua::String)| {
            if !allowed_write_ext(&name) {
                return Ok(false);
            }
            let Some(p) = data_path(lua, &name.to_ascii_lowercase()) else { return Ok(false) };
            if !p.parent().is_some_and(|d| d.is_dir()) {
                return Ok(false);
            }
            use std::io::Write;
            data_invalidate(&p);
            let r = match std::fs::OpenOptions::new().create(true).append(true).open(&p) {
                Ok(mut fh) => fh.write_all(&content.as_bytes()).is_ok(),
                Err(_) => false,
            };
            data_invalidate(&p);
            Ok(r)
        })?,
    )?;

    f.set(
        "Exists",
        lua.create_function(|lua, (name, path): (String, Option<String>)| {
            if let Some(exe) = special_id(&path) {
                return Ok(root_path(lua, &name, exe).is_some_and(|p| p.exists()));
            }
            let (name, id) = redirect_data(name, path_id(path));
            if bad_path(&name) || blocked(&name, id) {
                return Ok(false);
            }
            if id == PathId::Data {
                return Ok(data_path(lua, &name).is_some_and(|p| p.exists()));
            }
            let c = ctx(lua);
            let sh = c.shared.lock();
            if id == PathId::Lua {
                return Ok(sh.lua_paths.iter().any(|pre| sh.vfs.exists(&format!("{pre}{name}"), PathId::Game)));
            }
            if id == PathId::Bsp {
                return Ok(sh.vfs.exists(&name, id) && !sh.vfs.is_dir(&name, id));
            }
            Ok(sh.vfs.exists(&name, id))
        })?,
    )?;

    f.set(
        "IsDir",
        lua.create_function(|lua, (name, path): (String, Option<String>)| {
            if let Some(exe) = special_id(&path) {
                return Ok(root_path(lua, &name, exe).is_some_and(|p| p.is_dir()));
            }
            let (name, id) = redirect_data(name, path_id(path));
            if bad_path(&name) || id == PathId::Bsp {
                return Ok(false);
            }
            if id == PathId::Data {
                return Ok(data_path(lua, &name).is_some_and(|p| p.is_dir()));
            }
            Ok(ctx(lua).shared.lock().vfs.is_dir(&name, id))
        })?,
    )?;

    f.set(
        "CreateDir",
        lua.create_function(|lua, name: String| {
            if let Some(p) = data_path(lua, &name.to_ascii_lowercase()) {
                let _ = std::fs::create_dir_all(p);
            }
            Ok(())
        })?,
    )?;

    f.set(
        "Delete",
        lua.create_function(|lua, name: String| {
            let Some(p) = data_path(lua, &name) else { return Ok(false) };
            data_invalidate(&p);
            if p.is_dir() {
                Ok(std::fs::remove_dir(p).is_ok())
            } else {
                Ok(std::fs::remove_file(p).is_ok())
            }
        })?,
    )?;

    f.set(
        "Rename",
        lua.create_function(|lua, (a, b): (String, String)| {
            match (data_path(lua, &a), data_path(lua, &b.to_ascii_lowercase())) {
                (Some(x), Some(y)) => {
                    data_invalidate(&x);
                    data_invalidate(&y);
                    if x.exists() && !y.exists() && std::fs::rename(&x, &y).is_ok() {
                        return Ok(true);
                    }
                    let src = if x.exists() { shown_path(&x) } else { a.clone() };
                    ctx(lua).print(&format!("Unable to rename {src} to {}!\n", shown_path(&y)));
                    Ok(false)
                }
                _ => Ok(false),
            }
        })?,
    )?;

    f.set(
        "Size",
        lua.create_function(|lua, (name, path): (String, Option<String>)| {
            if let Some(exe) = special_id(&path) {
                return Ok(Some(root_path(lua, &name, exe).and_then(|p| std::fs::metadata(p).ok()).filter(|m| m.is_file()).map(|m| m.len() as i64).unwrap_or(0)));
            }
            let id = path_id(path);
            let (name, id) = redirect_data(name, id);
            if bad_path(&name) {
                return Ok(Some(0));
            }
            if blocked(&name, id) {
                return Ok(None);
            }
            if id == PathId::Data {
                return Ok(Some(data_path(lua, &name).and_then(|p| std::fs::metadata(p).ok()).filter(|m| m.is_file()).map(|m| m.len() as i64).unwrap_or(0)));
            }
            Ok(Some(ctx(lua).shared.lock().vfs.size(&name, id).map(|s| s as i64).unwrap_or(0)))
        })?,
    )?;

    f.set(
        "Time",
        lua.create_function(|lua, (name, path): (String, Option<String>)| {
            let id = path_id(path);
            if id == PathId::Data {
                return Ok(data_path(lua, &name)
                    .and_then(|p| std::fs::metadata(p).ok())
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0));
            }
            Ok(ctx(lua).shared.lock().vfs.mtime(&name, id).unwrap_or(0))
        })?,
    )?;

    f.set(
        "Find",
        lua.create_function(|lua, (pattern, path, sorting): (String, Option<String>, Option<String>)| {
            if pattern.contains('?') {
                return Ok((Value::Nil, Value::Nil));
            }
            if pattern.ends_with('/') || pattern.ends_with('\\') || bad_path(&pattern) {
                return Ok((Value::Table(lua.create_table()?), Value::Table(lua.create_table()?)));
            }
            let special = special_id(&path);
            let id = path_id(path);
            let (mut files, mut dirs) = if let Some(exe) = special {
                let n = vfs::normalize(&pattern);
                let (dir, mask) = match n.rfind('/') {
                    Some(i) => (n[..i].to_string(), n[i + 1..].to_string()),
                    None => (String::new(), n.clone()),
                };
                let mut files = Vec::new();
                let mut dirs = Vec::new();
                if let Some(base) = root_path(lua, &dir, exe) {
                    if let Ok(rd) = std::fs::read_dir(base) {
                        for e in rd.flatten() {
                            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                            if !vfs::wildcard(&mask, &name) {
                                continue;
                            }
                            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                                if !exe {
                                    dirs.push(name);
                                }
                            } else {
                                files.push(name);
                            }
                        }
                    }
                }
                (files, dirs)
            } else if id == PathId::Data {
                let n = vfs::normalize(&pattern);
                let (dir, mask) = match n.rfind('/') {
                    Some(i) => (n[..i].to_string(), n[i + 1..].to_string()),
                    None => (String::new(), n.clone()),
                };
                let mut files = Vec::new();
                let mut dirs = Vec::new();
                if let Some(base) = data_path(lua, &dir) {
                    if let Ok(rd) = std::fs::read_dir(base) {
                        for e in rd.flatten() {
                            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                            if !vfs::wildcard(&mask, &name) {
                                continue;
                            }
                            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                                dirs.push(name);
                            } else {
                                files.push(name);
                            }
                        }
                    }
                }
                (files, dirs)
            } else if id == PathId::Lua {
                let c = ctx(lua);
                let sh = c.shared.lock();
                let mut fs = std::collections::BTreeSet::new();
                let mut ds = std::collections::BTreeSet::new();
                for pre in sh.lua_paths.iter() {
                    let (f, d) = sh.vfs.find(&format!("{pre}{pattern}"), PathId::Game);
                    fs.extend(f);
                    ds.extend(d);
                }
                (fs.into_iter().collect(), ds.into_iter().collect())
            } else {
                ctx(lua).shared.lock().vfs.find(&pattern, id)
            };
            match sorting.as_deref() {
                Some("namedesc") => {
                    files.sort_by(|a, b| b.cmp(a));
                    dirs.sort_by(|a, b| b.cmp(a));
                }
                _ => {
                    files.sort();
                    dirs.sort();
                }
            }
            let ft = lua.create_sequence_from(files)?;
            let dt = lua.create_sequence_from(dirs)?;
            Ok((Value::Table(ft), Value::Table(dt)))
        })?,
    )?;

    f.set("AsyncRead", lua.create_function(|_, _: mlua::MultiValue| Ok(0))?)?;
    f.set(
        "Open",
        lua.create_function(|lua, (name, mode, path): (String, String, Option<String>)| {
            let reading = mode.contains('r');
            if let Some(exe) = special_id(&path) {
                if !reading {
                    return Ok(Value::Nil);
                }
                let Some(content) = root_path(lua, &name, exe).and_then(|p| std::fs::read(p).ok()) else { return Ok(Value::Nil) };
                let ctor: mlua::Function = crate::ienv(&lua).get("__lemni_file_object")?;
                return ctor.call::<Value>((lua.create_string(&content)?, mode, Value::Nil));
            }
            let id = if path.is_none() { PathId::Data } else { path_id(path) };
            let (name, id) = redirect_data(name, id);
            if bad_path(&name) || blocked(&name, id) {
                return Ok(Value::Nil);
            }
            let mut append_base: u64 = 0;
            let content: Option<std::sync::Arc<Vec<u8>>> = if reading {
                if id == PathId::Data {
                    data_path(lua, &name).and_then(|p| data_read(&p))
                } else {
                    let c = ctx(lua);
                    let sh = c.shared.lock();
                    if id == PathId::Lua {
                        sh.lua_paths.iter().find_map(|pre| sh.vfs.read(&format!("{pre}{name}"), PathId::Game))
                    } else {
                        sh.vfs.read(&name, id)
                    }
                    .map(std::sync::Arc::new)
                }
            } else {
                if id != PathId::Data || !allowed_write_ext(&name) {
                    return Ok(Value::Nil);
                }
                let Some(p) = data_path(lua, &name.to_ascii_lowercase()) else { return Ok(Value::Nil) };
                if !p.parent().is_some_and(|d| d.is_dir()) {
                    return Ok(Value::Nil);
                }
                data_invalidate(&p);
                if mode.contains('a') {
                    if std::fs::OpenOptions::new().create(true).append(true).open(&p).is_err() {
                        return Ok(Value::Nil);
                    }
                    append_base = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    Some(std::sync::Arc::new(Vec::new()))
                } else {
                    if std::fs::File::create(&p).is_err() {
                        return Ok(Value::Nil);
                    }
                    Some(std::sync::Arc::new(Vec::new()))
                }
            };
            let Some(content) = content else { return Ok(Value::Nil) };
            let ctor: mlua::Function = crate::ienv(&lua).get("__lemni_file_object")?;
            let write_path = if !reading { data_path(lua, &name.to_ascii_lowercase()).map(|p| p.to_string_lossy().into_owned()) } else { None };
            ctor.call::<Value>((lua.create_string(&*content)?, mode, write_path, append_base as f64))
        })?,
    )?;
    f.set(
        "__WriteRaw",
        lua.create_function(|_, (path, data, append): (String, mlua::String, bool)| {
            use std::io::Write;
            let pb = std::path::PathBuf::from(&path);
            data_invalidate(&pb);
            let fh = if append { std::fs::OpenOptions::new().create(true).append(true).open(&path) } else { std::fs::File::create(&path) };
            if let Ok(mut fh) = fh {
                let _ = fh.write_all(&data.as_bytes());
            }
            data_invalidate(&pb);
            Ok(())
        })?,
    )?;
    lua.globals().set("file", f)?;
    crate::iload(&lua, include_str!("file_object.lua"), "=lemni_file").exec()?;
    Ok(())
}
