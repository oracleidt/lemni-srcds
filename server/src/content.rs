use crate::config::LaunchConfig;
use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

pub const DEFAULT_CONTENT_DIR: &str = "garrysmod_content";

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

fn use_root(cfg: &mut LaunchConfig, root: &Path, why: &str) {
    cfg.game_dir = root.join("garrysmod");
    tracing::info!("content: {why}: {}", root.display());
}

pub fn resolve(cfg: &mut LaunchConfig) -> Result<()> {
    if cfg.game_dir_explicit {
        return Ok(());
    }
    if cfg.content_dir.is_none() {
        for base in [std::env::current_dir().ok(), exe_dir()].into_iter().flatten() {
            if steamcontent::valid_root(&base) && !steamcontent::app::has_content(&base) {
                use_root(cfg, &base, "using srcds-style install in");
                return Ok(());
            }
        }
    }
    let managed = match &cfg.content_dir {
        Some(d) => std::path::absolute(d).unwrap_or_else(|_| d.clone()),
        None => exe_dir().unwrap_or_else(|| PathBuf::from(".")).join(DEFAULT_CONTENT_DIR),
    };
    let have = steamcontent::app::has_content(&managed);
    if !have && cfg.content_dir.is_none() && !cfg.no_detect {
        if let Some(d) = steamcontent::find_existing_installs().into_iter().next() {
            let kind = if d.appid == 4020 { "Garry's Mod Dedicated Server" } else { "Garry's Mod" };
            use_root(cfg, &d.root, &format!("found existing {kind} install (build {}), not downloading", d.buildid));
            if d.appid != 4020 && cfg.data_dir.is_none() {
                let data = exe_dir().unwrap_or_else(|| PathBuf::from(".")).join("garrysmod_data").join("data");
                tracing::info!("content: keeping server data out of the game client install: {}", data.display());
                cfg.data_dir = Some(data);
            }
            return Ok(());
        }
    }
    if have && cfg.no_update {
        use_root(cfg, &managed, "-noupdate, using managed install");
        return Ok(());
    }
    if !have {
        tracing::info!("content: no Garry's Mod content found, downloading app 4020 into {}", managed.display());
    }
    let mut opts = steamcontent::Options::gmod_ds(managed.clone());
    opts.validate = cfg.validate;
    if let Some(b) = &cfg.branch {
        opts.branch = b.clone();
    }
    if let Some(w) = cfg.download_workers {
        opts.workers = w.clamp(1, 64);
    }
    match steamcontent::update_app(&opts) {
        Ok(r) if r.up_to_date => {
            tracing::info!("content: app 4020 up to date (branch {}, build {}), checked in {:?}", r.branch, r.buildid, r.elapsed)
        }
        Ok(r) => tracing::info!(
            "content: app 4020 updated to build {} (branch {}) in {:.1}s: downloaded {}, reused {}, {} files changed, {} removed",
            r.buildid,
            r.branch,
            r.elapsed.as_secs_f64(),
            steamcontent::install::fmt_bytes(r.downloaded),
            steamcontent::install::fmt_bytes(r.reused),
            r.files_changed,
            r.files_deleted
        ),
        Err(e) if have => tracing::warn!("content: update check failed ({e:#}), starting with the installed content"),
        Err(e) => bail!("content: downloading Garry's Mod Dedicated Server failed: {e:#}"),
    }
    for dll in ["steamclient64.dll", "tier0_s64.dll", "vstdlib_s64.dll", "bin/win64/steam_api64.dll"] {
        if cfg!(windows) && !managed.join(dll).is_file() {
            tracing::warn!("content: Steam redistributable {dll} missing from {}", managed.display());
        }
    }
    use_root(cfg, &managed, "using managed install");
    Ok(())
}

pub fn ensure_steam_libs(cfg: &LaunchConfig) {
    if cfg!(windows) {
        return;
    }
    let game = std::path::absolute(&cfg.game_dir).unwrap_or_else(|_| cfg.game_dir.clone());
    let Some(root) = game.parent().map(|p| p.to_path_buf()) else { return };
    let have_api = [root.join("bin/linux64/libsteam_api.so"), root.join("libsteam_api.so")].iter().any(|p| p.is_file()) || exe_dir().is_some_and(|d| d.join("libsteam_api.so").is_file());
    let have_client = [root.join("linux64/steamclient.so"), root.join("bin/linux64/steamclient.so")].iter().any(|p| p.is_file());
    if have_api && have_client {
        return;
    }
    tracing::warn!("content: the 64-bit Steam libraries are missing (server installed from the 32-bit branch?), downloading them from the x86-64 branch of app 4020");
    let opts = steamcontent::Options::gmod_ds(root.clone());
    let want = move |name: &str| (!have_api && name == "bin/linux64/libsteam_api.so") || (!have_client && (name == "linux64/steamclient.so" || name == "bin/linux64/steamclient.so"));
    match steamcontent::app::fetch_files(&opts, &want, &root) {
        Ok(got) if !got.is_empty() => tracing::info!("content: installed {}", got.join(", ")),
        Ok(_) => tracing::warn!("content: the x86-64 branch did not contain the Steam libraries"),
        Err(e) => tracing::warn!("content: could not download the 64-bit Steam libraries ({e:#}); switch app 4020 to the x86-64 branch (-beta x86-64)"),
    }
}
