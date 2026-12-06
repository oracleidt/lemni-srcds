use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub static UPDATE_READY: AtomicBool = AtomicBool::new(false);
pub static RESTART_FOR_UPDATE: AtomicBool = AtomicBool::new(false);
static STAGED: Mutex<Option<(String, PathBuf)>> = Mutex::new(None);

pub fn platform_zip() -> &'static str {
    if cfg!(windows) {
        "windows.zip"
    } else {
        "linux.zip"
    }
}

pub fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let mut it = s.split('.').map(|p| p.trim().parse::<u32>());
    let a = it.next()?.ok()?;
    let b = it.next().unwrap_or(Ok(0)).ok()?;
    let c = it.next().unwrap_or(Ok(0)).ok()?;
    Some((a, b, c))
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(timeout)).user_agent(format!("LemniSRCDS/{VERSION}")).build().into()
}

fn fetch(url: &str, timeout: Duration, limit: u64) -> Result<Vec<u8>, String> {
    let mut resp = agent(timeout).get(url).call().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    resp.body_mut().as_reader().take(limit).read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn remote_version(base: &str) -> Result<String, String> {
    let body = fetch(&format!("{base}/version.txt"), Duration::from_secs(6), 64)?;
    let v = String::from_utf8_lossy(&body).trim().to_string();
    parse_version(&v).map(|_| v.clone()).ok_or_else(|| format!("bad version.txt contents {v:?}"))
}

pub fn is_newer(remote: &str) -> bool {
    match (parse_version(remote), parse_version(VERSION)) {
        (Some(r), Some(l)) => r > l,
        _ => false,
    }
}

const RELEASE_PUBLIC_KEY: &str = "9a43b03aa0e863d0a80787d2dd7440a4d286f91a6b93a7b3ec9abf21d6e122c4";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 || !s.is_ascii() {
        return Err("malformed hex".into());
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string())).collect()
}

pub fn release_message(version: &str, platform: &str, zip: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    format!("lemni-release
{version}
{platform}
{}
", hex(&Sha256::digest(zip))).into_bytes()
}

pub fn verify_release(version: &str, zip: &[u8], sig: &[u8]) -> Result<(), String> {
    use ed25519_dalek::{Signature, VerifyingKey};
    let key: [u8; 32] = unhex(RELEASE_PUBLIC_KEY)?.try_into().map_err(|_| "bad release key".to_string())?;
    let key = VerifyingKey::from_bytes(&key).map_err(|e| e.to_string())?;
    let sig = Signature::from_slice(&unhex(&String::from_utf8_lossy(sig))?).map_err(|_| "malformed signature".to_string())?;
    key.verify_strict(&release_message(version, platform_zip(), zip), &sig).map_err(|_| "signature check failed, the update was not published by Lemni SRCDS".to_string())
}

fn download_sig(base: &str) -> Result<Vec<u8>, String> {
    fetch(&format!("{base}/{}.sig", platform_zip()), Duration::from_secs(30), 1024).map_err(|e| format!("signature download failed: {e}"))
}

fn download_verified(base: &str, version: &str) -> Result<(Vec<u8>, Vec<u8>), String> {
    let zip = download_zip(base)?;
    let sig = download_sig(base)?;
    verify_release(version, &zip, &sig)?;
    Ok((zip, sig))
}

fn sig_path(zip: &Path) -> PathBuf {
    let mut p = zip.as_os_str().to_owned();
    p.push(".sig");
    PathBuf::from(p)
}

pub fn install_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}

pub fn zip_entries(d: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let eocd = (0..d.len().saturating_sub(21)).rev().take(70000).find(|&i| u32_at(d, i) == Some(0x0605_4b50)).ok_or("not a zip file")?;
    let count = u16_at(d, eocd + 10).ok_or("bad zip")? as usize;
    let mut cd = u32_at(d, eocd + 16).ok_or("bad zip")? as usize;
    let mut out = Vec::new();
    for _ in 0..count {
        if u32_at(d, cd) != Some(0x0201_4b50) {
            return Err("bad zip central directory".into());
        }
        let method = u16_at(d, cd + 10).ok_or("bad zip")?;
        let csize = u32_at(d, cd + 20).ok_or("bad zip")? as usize;
        let size = u32_at(d, cd + 24).ok_or("bad zip")? as usize;
        let nlen = u16_at(d, cd + 28).ok_or("bad zip")? as usize;
        let xlen = u16_at(d, cd + 30).ok_or("bad zip")? as usize;
        let clen = u16_at(d, cd + 32).ok_or("bad zip")? as usize;
        let local = u32_at(d, cd + 42).ok_or("bad zip")? as usize;
        let name = String::from_utf8_lossy(d.get(cd + 46..cd + 46 + nlen).ok_or("bad zip")?).replace('\\', "/");
        cd += 46 + nlen + xlen + clen;
        if name.ends_with('/') {
            continue;
        }
        if u32_at(d, local) != Some(0x0403_4b50) {
            return Err(format!("bad local header for {name}"));
        }
        let start = local + 30 + u16_at(d, local + 26).ok_or("bad zip")? as usize + u16_at(d, local + 28).ok_or("bad zip")? as usize;
        let raw = d.get(start..start + csize).ok_or_else(|| format!("truncated entry {name}"))?;
        let data = match method {
            0 => raw.to_vec(),
            8 => {
                let mut v = Vec::with_capacity(size);
                flate2::read::DeflateDecoder::new(raw).read_to_end(&mut v).map_err(|e| format!("{name}: {e}"))?;
                v
            }
            m => return Err(format!("{name}: unsupported zip compression method {m}")),
        };
        out.push((name, data));
    }
    let prefix = out.first().and_then(|(n, _)| n.split_once('/').map(|(p, _)| format!("{p}/")));
    if let Some(p) = prefix {
        if out.len() > 1 && out.iter().all(|(n, _)| n.starts_with(&p)) {
            for (n, _) in out.iter_mut() {
                *n = n[p.len()..].to_string();
            }
        }
    }
    Ok(out)
}

fn safe_rel(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if name.is_empty() || p.is_absolute() || p.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return None;
    }
    Some(p.to_path_buf())
}

fn place(target: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let tmp = target.with_extension("lemni_new");
    std::fs::write(&tmp, data).map_err(|e| format!("{}: {e}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
    if std::fs::rename(&tmp, target).is_ok() {
        return Ok(());
    }
    let old = target.with_extension("lemni_old");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(target, &old).map_err(|e| format!("{}: {e}", target.display()))?;
    std::fs::rename(&tmp, target).map_err(|e| format!("{}: {e}", target.display()))
}

pub fn install_zip(zip: &[u8], dir: &Path) -> Result<usize, String> {
    let entries = zip_entries(zip)?;
    let mut n = 0;
    for (name, data) in entries {
        let Some(rel) = safe_rel(&name) else { continue };
        if rel.file_name().is_some_and(|f| f.eq_ignore_ascii_case("lemni.ini")) {
            continue;
        }
        place(&dir.join(rel), &data)?;
        n += 1;
    }
    Ok(n)
}

pub fn cleanup_old(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "lemni_old" || x == "lemni_new") {
            let _ = std::fs::remove_file(p);
        }
    }
}

fn download_zip(base: &str) -> Result<Vec<u8>, String> {
    let name = platform_zip();
    let mut resp = agent(Duration::from_secs(900)).get(&format!("{base}/{name}")).call().map_err(|e| e.to_string())?;
    let total = resp.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0);
    let mut reader = resp.body_mut().as_reader().take(512 << 20);
    let mut out: Vec<u8> = Vec::with_capacity(total.min(512 << 20) as usize);
    let mut buf = vec![0u8; 64 * 1024];
    let start = std::time::Instant::now();
    let mut last = start;
    let mb = |b: u64| b as f64 / 1048576.0;
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        out.extend_from_slice(&buf[..n]);
        if last.elapsed() >= Duration::from_secs(2) {
            last = std::time::Instant::now();
            let got = out.len() as u64;
            let speed = got as f64 / 1024.0 / start.elapsed().as_secs_f64().max(0.001);
            if total > 0 {
                crate::banner::line(&format!("Downloading {name}: {:.1} / {:.1} MB ({:.0}%), {:.0} KB/s", mb(got), mb(total), got as f64 * 100.0 / total as f64, speed));
            } else {
                crate::banner::line(&format!("Downloading {name}: {:.1} MB, {:.0} KB/s", mb(got), speed));
            }
        }
    }
    crate::banner::line(&format!("Downloaded {name}: {:.1} MB in {:.0} s", mb(out.len() as u64), start.elapsed().as_secs_f64()));
    Ok(out)
}

pub fn relaunch(new_version: &str) -> ! {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from(std::env::args().next().unwrap_or_default()));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cmd = std::process::Command::new(&exe);
    cmd.args(&args).env("LEMNI_UPDATED_TO", new_version);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let e = cmd.exec();
        eprintln!("Lemni SRCDS: could not restart into the update: {e}");
        std::process::exit(1);
    }
    #[cfg(not(unix))]
    {
        match cmd.status() {
            Ok(s) => std::process::exit(s.code().unwrap_or(0)),
            Err(e) => {
                eprintln!("Lemni SRCDS: could not restart into the update: {e}");
                std::process::exit(1);
            }
        }
    }
}

pub fn startup_check(s: &crate::settings::Settings) {
    let dir = install_dir();
    cleanup_old(&dir);
    if !s.auto_update || crate::env_flag("LEMNI_NO_UPDATE") {
        return;
    }
    if let Ok(v) = std::env::var("LEMNI_UPDATED_TO") {
        if v == VERSION {
            crate::banner::line(&format!("Updated to Lemni SRCDS {VERSION}"));
        } else {
            crate::banner::line(&format!("Update package for {v} contains version {VERSION}, check version.txt on the update server"));
        }
        return;
    }
    crate::banner::line("Checking for updates...");
    let remote = match remote_version(&s.update_url) {
        Ok(v) => v,
        Err(e) => {
            crate::banner::line(&format!("Update check failed ({e}), starting {VERSION}"));
            return;
        }
    };
    if !is_newer(&remote) {
        crate::banner::line(&format!("Up to date ({VERSION})"));
        return;
    }
    crate::banner::line(&format!("New version {remote} available, downloading {}...", platform_zip()));
    match download_verified(&s.update_url, &remote).and_then(|(z, _)| install_zip(&z, &dir)) {
        Ok(n) => {
            crate::banner::line(&format!("Installed {n} files, restarting into {remote}"));
            relaunch(&remote);
        }
        Err(e) => crate::banner::line(&format!("Update failed ({e}), starting {VERSION}")),
    }
}

pub fn spawn_background(s: &crate::settings::Settings) {
    if !s.auto_update || s.update_check_minutes == 0 || crate::env_flag("LEMNI_NO_UPDATE") {
        return;
    }
    let base = s.update_url.clone();
    let every = Duration::from_secs(s.update_check_minutes * 60);
    let _ = std::thread::Builder::new().name("lemni-updater".into()).spawn(move || loop {
        std::thread::sleep(every);
        if UPDATE_READY.load(Ordering::Relaxed) {
            continue;
        }
        let Ok(remote) = remote_version(&base) else { continue };
        if !is_newer(&remote) || std::env::var("LEMNI_UPDATED_TO").ok().as_deref() == Some(remote.as_str()) {
            continue;
        }
        match download_verified(&base, &remote) {
            Ok((zip, sig)) if zip_entries(&zip).is_ok() => {
                let path = install_dir().join(format!("lemni_update_{remote}.zip"));
                if std::fs::write(&path, &zip).is_ok() && std::fs::write(sig_path(&path), &sig).is_ok() {
                    tracing::info!("Lemni SRCDS {remote} downloaded, it will be installed on the next restart or when the server is empty");
                    *STAGED.lock().unwrap_or_else(|e| e.into_inner()) = Some((remote, path));
                    UPDATE_READY.store(true, Ordering::Relaxed);
                }
            }
            Ok(_) => tracing::warn!("update {remote}: downloaded archive is not a valid zip"),
            Err(e) => tracing::warn!("update {remote}: download failed: {e}"),
        }
    });
}

pub fn apply_staged_and_relaunch() {
    let staged = STAGED.lock().unwrap_or_else(|e| e.into_inner()).take();
    let Some((ver, path)) = staged else { return };
    let dir = install_dir();
    let result = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|z| {
        let sig = std::fs::read(sig_path(&path)).map_err(|_| "the staged update has no signature".to_string())?;
        verify_release(&ver, &z, &sig)?;
        install_zip(&z, &dir)
    });
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(sig_path(&path));
    match result {
        Ok(n) => {
            crate::banner::line(&format!("Installed {n} files, restarting into {ver}"));
            relaunch(&ver);
        }
        Err(e) => crate::banner::line(&format!("Update {ver} failed: {e}")),
    }
}

pub fn pending_staged_at_startup(s: &crate::settings::Settings) {
    if !s.auto_update {
        return;
    }
    let dir = install_dir();
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    let mut best: Option<(String, PathBuf)> = None;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if let Some(v) = name.strip_prefix("lemni_update_").and_then(|r| r.strip_suffix(".zip")) {
            if is_newer(v) && best.as_ref().is_none_or(|(b, _)| parse_version(v) > parse_version(b)) {
                best = Some((v.to_string(), e.path()));
            } else {
                let _ = std::fs::remove_file(e.path());
                let _ = std::fs::remove_file(sig_path(&e.path()));
            }
        }
    }
    if let Some(b) = best {
        *STAGED.lock().unwrap_or_else(|e| e.into_inner()) = Some(b);
        apply_staged_and_relaunch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_signed_release() {
        let (Some(zip), Some(sig)) = (std::env::var_os("LEMNI_SIG_ZIP"), std::env::var_os("LEMNI_SIG_FILE")) else { return };
        let z = std::fs::read(zip).unwrap();
        let s = std::fs::read(sig).unwrap();
        let v = std::env::var("LEMNI_SIG_VERSION").unwrap_or_else(|_| "9.9.9".into());
        if v != "9.9.9" {
            assert!(verify_release(&v, &z, &s).is_ok());
            return;
        }
        assert!(verify_release("9.9.9", &z, &s).is_ok());
        assert!(verify_release("9.9.8", &z, &s).is_err());
        let mut bad = z.clone();
        bad[0] ^= 1;
        assert!(verify_release("9.9.9", &bad, &s).is_err());
        assert!(verify_release("9.9.9", &z, b"00").is_err());
    }

    #[test]
    fn versions_compare() {
        assert_eq!(parse_version("1.0.0"), Some((1, 0, 0)));
        assert_eq!(parse_version(" 1.0.2\n"), Some((1, 0, 2)));
        assert_eq!(parse_version("v2.1"), Some((2, 1, 0)));
        assert!(parse_version("abc").is_none());
        assert!(parse_version("1.0.10") > parse_version("1.0.9"));
    }

    #[test]
    fn rejects_path_escape() {
        assert!(safe_rel("../evil").is_none());
        assert!(safe_rel("/abs").is_none());
        assert!(safe_rel("bin/srcds").is_some());
    }

    #[test]
    fn reads_stored_and_deflated_zip() {
        use std::io::Write;
        let mut zip = Vec::new();
        let mut cd = Vec::new();
        let files: [(&str, &[u8], u16); 2] = [("pkg/a.txt", b"hello hello hello", 0), ("pkg/b.bin", b"world world world world", 8)];
        for (name, data, method) in files {
            let payload = if method == 8 {
                let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
                e.write_all(data).unwrap();
                e.finish().unwrap()
            } else {
                data.to_vec()
            };
            let off = zip.len() as u32;
            zip.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
            zip.extend_from_slice(&[20, 0, 0, 0]);
            zip.extend_from_slice(&method.to_le_bytes());
            zip.extend_from_slice(&[0; 8]);
            zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
            zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
            zip.extend_from_slice(&[0, 0]);
            zip.extend_from_slice(name.as_bytes());
            zip.extend_from_slice(&payload);
            cd.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            cd.extend_from_slice(&[20, 0, 20, 0, 0, 0]);
            cd.extend_from_slice(&method.to_le_bytes());
            cd.extend_from_slice(&[0; 8]);
            cd.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
            cd.extend_from_slice(&[0; 12]);
            cd.extend_from_slice(&off.to_le_bytes());
            cd.extend_from_slice(name.as_bytes());
        }
        let cdo = zip.len() as u32;
        zip.extend_from_slice(&cd);
        zip.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        zip.extend_from_slice(&[0, 0, 0, 0, 2, 0, 2, 0]);
        zip.extend_from_slice(&(cd.len() as u32).to_le_bytes());
        zip.extend_from_slice(&cdo.to_le_bytes());
        zip.extend_from_slice(&[0, 0]);
        let e = zip_entries(&zip).unwrap();
        assert_eq!(e[0].0, "a.txt");
        assert_eq!(e[0].1, b"hello hello hello");
        assert_eq!(e[1].0, "b.bin");
        assert_eq!(e[1].1, b"world world world world");
    }
}
