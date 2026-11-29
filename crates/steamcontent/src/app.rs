use crate::cdn::{self, Cdn};
use crate::cm::CmClient;
use crate::install::{self, fmt_bytes, InstallCtx};
use crate::kv::{self, Kv};
use crate::manifest::Manifest;
use anyhow::{bail, Context, Result};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const GMOD_DS_APPID: u32 = 4020;
pub const STATE_DIR: &str = ".lemni_content";

#[derive(Debug, Clone)]
pub struct Options {
    pub appid: u32,
    pub branch: String,
    pub install_dir: PathBuf,
    pub validate: bool,
    pub workers: usize,
    pub os: String,
    pub arch: String,
}

impl Options {
    pub fn gmod_ds(install_dir: PathBuf) -> Self {
        Self {
            appid: GMOD_DS_APPID,
            branch: "x86-64".into(),
            install_dir,
            validate: false,
            workers: 16,
            os: if cfg!(windows) { "windows".into() } else { "linux".into() },
            arch: "64".into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub up_to_date: bool,
    pub branch: String,
    pub buildid: String,
    pub depots: Vec<(u32, u64)>,
    pub downloaded: u64,
    pub reused: u64,
    pub written: u64,
    pub files_changed: usize,
    pub files_deleted: usize,
    pub elapsed: Duration,
}

#[derive(Debug, Clone)]
struct DepotSel {
    depot: u32,
    owner: u32,
    gid: u64,
    branch: String,
    size: u64,
}

#[derive(Debug, Clone, Default)]
pub struct State {
    pub appid: u32,
    pub branch: String,
    pub buildid: String,
    pub depots: Vec<(u32, u64)>,
}

fn state_dir(root: &Path) -> PathBuf {
    root.join(STATE_DIR)
}

pub fn load_state(root: &Path) -> Option<State> {
    let text = std::fs::read(state_dir(root).join("state.vdf")).ok()?;
    let kv = kv::parse(&text);
    let s = kv.get("lemni_content")?;
    Some(State {
        appid: s.get_str("appid")?.parse().ok()?,
        branch: s.get_str("branch").unwrap_or("public").to_string(),
        buildid: s.get_str("buildid").unwrap_or("").to_string(),
        depots: s
            .get("depots")
            .map(|d| d.children().iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.str()?.parse().ok()?))).collect())
            .unwrap_or_default(),
    })
}

fn save_state(root: &Path, st: &State) -> Result<()> {
    let dir = state_dir(root);
    std::fs::create_dir_all(&dir)?;
    let depots = Kv::Obj(st.depots.iter().map(|(d, g)| (d.to_string(), Kv::Str(g.to_string()))).collect());
    let kv = Kv::Obj(vec![(
        "lemni_content".into(),
        Kv::Obj(vec![
            ("appid".into(), Kv::Str(st.appid.to_string())),
            ("branch".into(), Kv::Str(st.branch.clone())),
            ("buildid".into(), Kv::Str(st.buildid.clone())),
            ("depots".into(), depots),
        ]),
    )]);
    let tmp = dir.join("state.vdf.tmp");
    std::fs::write(&tmp, kv.to_text())?;
    std::fs::rename(&tmp, dir.join("state.vdf"))?;
    Ok(())
}

fn manifest_path(root: &Path, depot: u32) -> PathBuf {
    state_dir(root).join(format!("depot_{depot}.manifest"))
}

fn gid_of(m: &Kv) -> Option<(u64, u64)> {
    match m {
        Kv::Str(s) => Some((s.parse().ok()?, 0)),
        Kv::Obj(_) => Some((m.get_str("gid")?.parse().ok()?, m.get_str("size").and_then(|s| s.parse().ok()).unwrap_or(0))),
    }
}

fn select_depots(app: &Kv, opts: &Options, branch: &str) -> Vec<DepotSel> {
    let mut out = Vec::new();
    let Some(depots) = app.get("depots") else { return out };
    for (k, d) in depots.children() {
        let Ok(id) = k.parse::<u32>() else { continue };
        if !matches!(d, Kv::Obj(_)) {
            continue;
        }
        if let Some(cfg) = d.get("config") {
            if let Some(os) = cfg.get_str("oslist") {
                if !os.is_empty() && !os.split(',').any(|o| o.trim().eq_ignore_ascii_case(&opts.os)) {
                    continue;
                }
            }
            if let Some(arch) = cfg.get_str("osarch") {
                if !arch.is_empty() && arch != opts.arch {
                    continue;
                }
            }
            if let Some(lang) = cfg.get_str("language") {
                if !lang.is_empty() && !lang.eq_ignore_ascii_case("english") {
                    continue;
                }
            }
            if cfg.get_str("lowviolence") == Some("1") {
                continue;
            }
        }
        if d.get_str("dlcappid").is_some() {
            continue;
        }
        let Some(manifests) = d.get("manifests") else { continue };
        let (used_branch, entry) = match manifests.get(branch) {
            Some(e) => (branch.to_string(), e),
            None => match manifests.get("public") {
                Some(e) => ("public".to_string(), e),
                None => continue,
            },
        };
        let Some((gid, size)) = gid_of(entry) else { continue };
        let owner = d.get_str("depotfromapp").and_then(|s| s.parse().ok()).unwrap_or(opts.appid);
        out.push(DepotSel { depot: id, owner, gid, branch: used_branch, size });
    }
    out
}

fn fetch_manifest(cdn: &Cdn, depot: u32, gid: u64, code: u64, key: &[u8; 32]) -> Result<Manifest> {
    let path = if code != 0 { format!("/depot/{depot}/manifest/{gid}/5/{code}") } else { format!("/depot/{depot}/manifest/{gid}/5") };
    let raw = cdn.get(&path)?;
    let data = if raw.starts_with(b"PK\x03\x04") {
        crate::compress::decompress(&raw, 0)?
    } else {
        let mut out = Vec::new();
        if flate2::read::ZlibDecoder::new(&raw[..]).read_to_end(&mut out).is_ok() {
            out
        } else {
            raw
        }
    };
    let mut m = Manifest::parse(&data).with_context(|| format!("parsing manifest {depot}/{gid}"))?;
    m.decrypt_names(key)?;
    m.normalize();
    if m.gid == 0 {
        m.gid = gid;
    }
    if m.depot_id == 0 {
        m.depot_id = depot;
    }
    Ok(m)
}

fn with_owner_fallback<T>(sel: &DepotSel, appid: u32, mut f: impl FnMut(u32) -> Result<T>) -> Result<T> {
    match f(sel.owner) {
        Ok(v) => Ok(v),
        Err(e) if sel.owner != appid => f(appid).map_err(|e2| e.context(e2.to_string())),
        Err(e) => Err(e),
    }
}

pub fn has_content(root: &Path) -> bool {
    load_state(root).is_some_and(|s| !s.depots.is_empty() && !s.buildid.is_empty())
}

pub fn update_app(opts: &Options) -> Result<Report> {
    let t0 = Instant::now();
    let root = &opts.install_dir;
    std::fs::create_dir_all(root).with_context(|| format!("creating {}", root.display()))?;
    let prev = load_state(root).filter(|s| s.appid == opts.appid);
    let mut cm = CmClient::connect().context("connecting to Steam")?;
    cm.logon_anonymous()?;
    tracing::info!("steam: anonymous logon via {} (cell {}) in {:?}", cm.endpoint, cm.cell_id, t0.elapsed());
    let info = cm.app_info(opts.appid)?;
    let app = info.get("appinfo").context("PICS response missing appinfo")?;
    let branches = app.path(&["depots", "branches"]);
    let branch = if branches.and_then(|b| b.get(&opts.branch)).is_some() {
        opts.branch.clone()
    } else {
        tracing::warn!("steam: branch '{}' not found for app {}, using public", opts.branch, opts.appid);
        "public".to_string()
    };
    let buildid = branches.and_then(|b| b.path(&[&branch, "buildid"])).and_then(|v| v.str()).unwrap_or("").to_string();
    let sels = select_depots(app, opts, &branch);
    if sels.is_empty() {
        bail!("no installable depots for app {} ({} {})", opts.appid, opts.os, branch);
    }
    let mut report = Report { branch: branch.clone(), buildid: buildid.clone(), ..Default::default() };
    report.depots = sels.iter().map(|s| (s.depot, s.gid)).collect();
    let needed: Vec<&DepotSel> = sels
        .iter()
        .filter(|s| {
            opts.validate
                || !manifest_path(root, s.depot).is_file()
                || prev.as_ref().and_then(|p| p.depots.iter().find(|(d, _)| *d == s.depot)).map(|(_, g)| *g) != Some(s.gid)
        })
        .collect();
    if needed.is_empty() {
        cm.disconnect();
        if prev.as_ref().is_some_and(|p| p.buildid != buildid || p.branch != branch) {
            let st = State { appid: opts.appid, branch: branch.clone(), buildid: buildid.clone(), depots: report.depots.clone() };
            save_state(root, &st)?;
        }
        report.up_to_date = true;
        report.elapsed = t0.elapsed();
        return Ok(report);
    }
    let total: u64 = needed.iter().map(|s| s.size).sum();
    tracing::info!(
        "steam: app {} branch {} build {}: {} depot(s) to update ({} on disk)",
        opts.appid,
        branch,
        buildid,
        needed.len(),
        fmt_bytes(total)
    );
    let servers = match cdn::servers_from_cm(&mut cm, opts.appid) {
        Ok(s) if !s.is_empty() => s,
        _ => cdn::servers_from_webapi(cm.cell_id, opts.appid)?,
    };
    let cdn = Cdn::new(servers)?;
    let mut prepared = Vec::new();
    for s in &needed {
        let key = with_owner_fallback(s, opts.appid, |app| cm.depot_key(s.depot, app))?;
        let code = with_owner_fallback(s, opts.appid, |app| cm.manifest_request_code(app, s.depot, s.gid, &s.branch)).unwrap_or(0);
        let m = fetch_manifest(&cdn, s.depot, s.gid, code, &key)?;
        tracing::info!(
            "steam: depot {} manifest {}: {} files, {}",
            s.depot,
            s.gid,
            m.files.len(),
            fmt_bytes(m.total_size())
        );
        prepared.push(((*s).clone(), key, m));
    }
    cm.disconnect();
    let mut keep: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (_, _, m) in &prepared {
        keep.extend(m.files.iter().map(|f| f.name.to_ascii_lowercase()));
    }
    for s in sels.iter().filter(|s| !needed.iter().any(|n| n.depot == s.depot)) {
        if let Some(m) = std::fs::read(manifest_path(root, s.depot)).ok().and_then(|b| Manifest::parse(&b).ok()) {
            keep.extend(m.files.iter().map(|f| f.name.to_ascii_lowercase()));
        }
    }
    let mut state = prev.clone().unwrap_or(State { appid: opts.appid, ..Default::default() });
    state.appid = opts.appid;
    state.depots.retain(|(d, _)| sels.iter().any(|s| s.depot == *d));
    for (sel, key, m) in prepared {
        let old = std::fs::read(manifest_path(root, sel.depot)).ok().and_then(|b| Manifest::parse(&b).ok());
        let ctx = InstallCtx { cdn: &cdn, root, key, workers: opts.workers, validate: opts.validate, keep: &keep };
        let t = Instant::now();
        let st = install::install_depot(&ctx, &m, old.as_ref())?;
        tracing::info!(
            "steam: depot {} done in {:.1}s: downloaded {}, reused {}, wrote {}, {} files changed, {} deleted",
            sel.depot,
            t.elapsed().as_secs_f64(),
            fmt_bytes(st.downloaded),
            fmt_bytes(st.reused),
            fmt_bytes(st.written),
            st.files_changed,
            st.files_deleted
        );
        report.downloaded += st.downloaded;
        report.reused += st.reused;
        report.written += st.written;
        report.files_changed += st.files_changed;
        report.files_deleted += st.files_deleted;
        std::fs::create_dir_all(state_dir(root))?;
        let mp = manifest_path(root, sel.depot);
        std::fs::write(mp.with_extension("tmp"), m.serialize())?;
        std::fs::rename(mp.with_extension("tmp"), &mp)?;
        state.depots.retain(|(d, _)| *d != sel.depot);
        state.depots.push((sel.depot, sel.gid));
        state.branch = branch.clone();
        save_state(root, &state)?;
    }
    state.buildid = buildid;
    state.branch = branch;
    save_state(root, &state)?;
    report.elapsed = t0.elapsed();
    Ok(report)
}

pub fn fetch_files(opts: &Options, wanted: &dyn Fn(&str) -> bool, dest: &Path) -> Result<Vec<String>> {
    let mut cm = CmClient::connect().context("connecting to Steam")?;
    cm.logon_anonymous()?;
    let info = cm.app_info(opts.appid)?;
    let app = info.get("appinfo").context("PICS response missing appinfo")?;
    let branches = app.path(&["depots", "branches"]);
    let branch = if branches.and_then(|b| b.get(&opts.branch)).is_some() { opts.branch.clone() } else { "public".to_string() };
    let sels = select_depots(app, opts, &branch);
    if sels.is_empty() {
        bail!("no installable depots for app {} ({} {})", opts.appid, opts.os, branch);
    }
    let servers = match cdn::servers_from_cm(&mut cm, opts.appid) {
        Ok(s) if !s.is_empty() => s,
        _ => cdn::servers_from_webapi(cm.cell_id, opts.appid)?,
    };
    let cdn = Cdn::new(servers)?;
    let mut got = Vec::new();
    for s in &sels {
        let key = with_owner_fallback(s, opts.appid, |app| cm.depot_key(s.depot, app))?;
        let code = with_owner_fallback(s, opts.appid, |app| cm.manifest_request_code(app, s.depot, s.gid, &s.branch)).unwrap_or(0);
        let m = fetch_manifest(&cdn, s.depot, s.gid, code, &key)?;
        for f in &m.files {
            let name = f.name.replace(char::from(92u8), "/");
            if f.chunks.is_empty() || !wanted(&name.to_ascii_lowercase()) {
                continue;
            }
            let mut buf = vec![0u8; f.size as usize];
            for c in &f.chunks {
                let (data, _) = install::download_chunk(&cdn, s.depot, &key, c)?;
                let at = c.offset as usize;
                let end = (at + data.len()).min(buf.len());
                buf[at..end].copy_from_slice(&data[..end - at]);
            }
            let out = install::safe_join(dest, &name)?;
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p)?;
            }
            let tmp = out.with_extension("lemni_tmp");
            std::fs::write(&tmp, &buf)?;
            std::fs::rename(&tmp, &out)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o755));
            }
            got.push(name);
        }
    }
    cm.disconnect();
    Ok(got)
}
