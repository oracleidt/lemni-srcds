use crate::cdn::Cdn;
use crate::manifest::{Chunk, FileEntry, Manifest, FLAG_SYMLINK};
use anyhow::{bail, Context, Result};
use parking_lot::Mutex;
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Default, Clone)]
pub struct DepotStats {
    pub downloaded: u64,
    pub reused: u64,
    pub written: u64,
    pub files_changed: usize,
    pub files_deleted: usize,
    pub chunks_downloaded: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Fresh,
    InPlace,
    Rebuild,
}

struct FileWork {
    path: PathBuf,
    write_path: PathBuf,
    size: u64,
    mode: Mode,
    handle: Mutex<Option<Arc<File>>>,
    remaining: AtomicUsize,
}

struct Task {
    file: usize,
    chunk: Chunk,
    candidates: Vec<u64>,
}

pub fn safe_join(root: &Path, name: &str) -> Result<PathBuf> {
    let rel = Path::new(name);
    let mut out = root.to_path_buf();
    for c in rel.components() {
        match c {
            Component::Normal(s) => out.push(s),
            Component::CurDir => {}
            _ => bail!("unsafe path in manifest: {name}"),
        }
    }
    if out == root {
        bail!("empty path in manifest");
    }
    Ok(out)
}

#[cfg(windows)]
fn read_at(f: &File, buf: &mut [u8], off: u64) -> std::io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(f, buf, off)
}

#[cfg(unix)]
fn read_at(f: &File, buf: &mut [u8], off: u64) -> std::io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(f, buf, off)
}

#[cfg(windows)]
fn write_at(f: &File, buf: &[u8], off: u64) -> std::io::Result<usize> {
    std::os::windows::fs::FileExt::seek_write(f, buf, off)
}

#[cfg(unix)]
fn write_at(f: &File, buf: &[u8], off: u64) -> std::io::Result<usize> {
    std::os::unix::fs::FileExt::write_at(f, buf, off)
}

fn read_exact_at(f: &File, mut buf: &mut [u8], mut off: u64) -> std::io::Result<()> {
    while !buf.is_empty() {
        let n = read_at(f, buf, off)?;
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        buf = &mut buf[n..];
        off += n as u64;
    }
    Ok(())
}

fn write_all_at(f: &File, mut buf: &[u8], mut off: u64) -> std::io::Result<()> {
    while !buf.is_empty() {
        let n = write_at(f, buf, off)?;
        if n == 0 {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        buf = &buf[n..];
        off += n as u64;
    }
    Ok(())
}

fn clear_readonly(p: &Path) {
    if let Ok(m) = std::fs::metadata(p) {
        let mut perm = m.permissions();
        if perm.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(p, perm);
        }
    }
}

fn open_write(p: &Path, create: bool, size: u64) -> Result<File> {
    let open = || {
        let mut o = OpenOptions::new();
        o.read(true).write(true);
        if create {
            o.create(true).truncate(true);
        }
        o.open(p)
    };
    let f = match open() {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            clear_readonly(p);
            open().with_context(|| format!("opening {}", p.display()))?
        }
        Err(e) => return Err(e).with_context(|| format!("opening {}", p.display())),
    };
    if create {
        f.set_len(size)?;
    }
    Ok(f)
}

#[cfg(windows)]
pub fn free_space(p: &Path) -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut dir = p.to_path_buf();
    while !dir.exists() {
        dir = dir.parent()?.to_path_buf();
    }
    let wide: Vec<u16> = dir.as_os_str().to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
    let mut avail = 0u64;
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, std::ptr::null_mut(), std::ptr::null_mut()) };
    (ok != 0).then_some(avail)
}

#[cfg(not(windows))]
pub fn free_space(_p: &Path) -> Option<u64> {
    None
}

fn sha1(data: &[u8]) -> [u8; 20] {
    Sha1::digest(data).into()
}

fn tmp_path(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_os_string();
    s.push(".lemni_tmp");
    PathBuf::from(s)
}

impl FileWork {
    fn handle(&self) -> Result<Arc<File>> {
        let mut h = self.handle.lock();
        if let Some(f) = h.as_ref() {
            return Ok(f.clone());
        }
        let f = Arc::new(open_write(&self.write_path, self.mode != Mode::InPlace, self.size)?);
        *h = Some(f.clone());
        Ok(f)
    }

    fn finish_chunk(&self) -> Result<()> {
        if self.remaining.fetch_sub(1, Ordering::AcqRel) != 1 {
            return Ok(());
        }
        let f = self.handle.lock().take();
        if let Some(f) = f {
            if self.mode == Mode::Rebuild {
                f.sync_all().ok();
            }
            drop(f);
        }
        if self.mode == Mode::Rebuild {
            if !self.write_path.exists() {
                open_write(&self.write_path, true, self.size)?;
            }
            clear_readonly(&self.path);
            std::fs::rename(&self.write_path, &self.path)
                .with_context(|| format!("replacing {}", self.path.display()))?;
        }
        Ok(())
    }
}

pub fn download_chunk(cdn: &Cdn, depot: u32, key: &[u8; 32], c: &Chunk) -> Result<(Vec<u8>, u64)> {
    let path = format!("/depot/{depot}/chunk/{}", crate::cm::hex(&c.sha));
    let mut last = None;
    for _ in 0..3 {
        let raw = cdn.get(&path)?;
        let n = raw.len() as u64;
        let res = crate::crypto::symmetric_decrypt(key, &raw)
            .and_then(|d| crate::compress::decompress(&d, c.original as usize))
            .and_then(|d| {
                if d.len() != c.original as usize {
                    bail!("chunk size {} != {}", d.len(), c.original);
                }
                if sha1(&d) != c.sha {
                    bail!("chunk SHA1 mismatch");
                }
                Ok(d)
            });
        match res {
            Ok(d) => return Ok((d, n)),
            Err(e) => last = Some(e.context(format!("chunk {}", crate::cm::hex(&c.sha)))),
        }
    }
    Err(last.unwrap())
}

pub fn fmt_bytes(b: u64) -> String {
    let b = b as f64;
    if b >= 1e9 {
        format!("{:.2} GB", b / 1e9)
    } else if b >= 1e6 {
        format!("{:.1} MB", b / 1e6)
    } else if b >= 1e3 {
        format!("{:.1} KB", b / 1e3)
    } else {
        format!("{b} B")
    }
}

pub struct InstallCtx<'a> {
    pub cdn: &'a Cdn,
    pub root: &'a Path,
    pub key: [u8; 32],
    pub workers: usize,
    pub validate: bool,
    pub keep: &'a std::collections::HashSet<String>,
}

pub fn install_depot(ctx: &InstallCtx, new: &Manifest, old: Option<&Manifest>) -> Result<DepotStats> {
    let depot = new.depot_id;
    let root = ctx.root;
    let old_map: HashMap<String, &FileEntry> =
        old.map(|m| m.files.iter().map(|f| (f.name.to_ascii_lowercase(), f)).collect()).unwrap_or_default();
    let mut stats = DepotStats::default();
    let mut works: Vec<FileWork> = Vec::new();
    let mut tasks: Vec<Task> = Vec::new();
    let mut total_remote: u64 = 0;
    for f in &new.files {
        let path = safe_join(root, &f.name)?;
        if f.is_dir() {
            std::fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;
            continue;
        }
        if f.flags & FLAG_SYMLINK != 0 {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        let meta = std::fs::metadata(&path).ok().filter(|m| m.is_file());
        let old_entry = old_map.get(&f.name.to_ascii_lowercase()).copied();
        let local_len = meta.as_ref().map(|m| m.len());
        if !ctx.validate {
            if let Some(o) = old_entry {
                if o.sha_content == f.sha_content && local_len == Some(f.size) {
                    continue;
                }
            }
        }
        if f.chunks.is_empty() {
            if local_len != Some(f.size) {
                open_write(&path, true, f.size)?;
                stats.files_changed += 1;
            }
            continue;
        }
        let same_record = old_entry.is_some_and(|o| o.sha_content == f.sha_content);
        let mode = match local_len {
            None => Mode::Fresh,
            Some(n) if n == f.size && (old_entry.is_none() || same_record) => Mode::InPlace,
            Some(_) => Mode::Rebuild,
        };
        let idx = works.len();
        let write_path = if mode == Mode::Rebuild { tmp_path(&path) } else { path.clone() };
        let old_offsets: HashMap<[u8; 20], u64> =
            old_entry.map(|o| o.chunks.iter().map(|c| (c.sha, c.offset)).collect()).unwrap_or_default();
        for c in &f.chunks {
            let mut candidates = Vec::new();
            match mode {
                Mode::Fresh => {}
                Mode::InPlace => candidates.push(c.offset),
                Mode::Rebuild => {
                    if local_len == Some(f.size) {
                        candidates.push(c.offset);
                    }
                    if let Some(&o) = old_offsets.get(&c.sha) {
                        if !candidates.contains(&o) && local_len.is_some_and(|n| o + c.original as u64 <= n) {
                            candidates.push(o);
                        }
                    }
                }
            }
            if candidates.is_empty() {
                total_remote += c.compressed as u64;
            }
            tasks.push(Task { file: idx, chunk: c.clone(), candidates });
        }
        works.push(FileWork {
            path,
            write_path,
            size: f.size,
            mode,
            handle: Mutex::new(None),
            remaining: AtomicUsize::new(f.chunks.len()),
        });
    }
    let need_space: u64 = works
        .iter()
        .filter(|w| w.mode != Mode::InPlace)
        .map(|w| w.size.saturating_sub(std::fs::metadata(&w.write_path).map(|m| m.len()).unwrap_or(0)))
        .sum();
    if let Some(free) = free_space(root) {
        let margin = 512 << 20;
        if need_space + margin > free {
            bail!(
                "not enough disk space in {}: depot {depot} needs {} more, {} free",
                root.display(),
                fmt_bytes(need_space + margin),
                fmt_bytes(free)
            );
        }
    }
    let total_tasks = tasks.len();
    let to_check: u64 = tasks.iter().map(|t| t.chunk.original as u64).sum();
    tracing::info!(
        "depot {depot}: {} files to process, {} chunks ({} to verify/download, ~{} to download)",
        works.len(),
        total_tasks,
        fmt_bytes(to_check),
        fmt_bytes(total_remote)
    );
    if !works.is_empty() {
        let downloaded = AtomicU64::new(0);
        let reused = AtomicU64::new(0);
        let written = AtomicU64::new(0);
        let done = AtomicUsize::new(0);
        let chunks_dl = AtomicUsize::new(0);
        let abort = AtomicBool::new(false);
        let first_err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
        let changed: Vec<AtomicBool> = (0..works.len()).map(|_| AtomicBool::new(false)).collect();
        let (tx, rx) = crossbeam_channel::unbounded::<Task>();
        for t in tasks {
            tx.send(t).unwrap();
        }
        drop(tx);
        let start = Instant::now();
        let finished = AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(|| {
                let mut last = Instant::now();
                while !finished.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(250));
                    if last.elapsed() < Duration::from_secs(3) {
                        continue;
                    }
                    last = Instant::now();
                    let dl = downloaded.load(Ordering::Relaxed);
                    let d = done.load(Ordering::Relaxed);
                    let secs = start.elapsed().as_secs_f64().max(0.001);
                    let rate = dl as f64 / secs;
                    let eta = if rate > 1.0 && total_remote > dl { format!(", eta {:.0}s", (total_remote - dl) as f64 / rate) } else { String::new() };
                    tracing::info!(
                        "depot {depot}: {d}/{total_tasks} chunks, downloaded {} / ~{} ({}/s), reused {}{eta}",
                        fmt_bytes(dl),
                        fmt_bytes(total_remote),
                        fmt_bytes(rate as u64),
                        fmt_bytes(reused.load(Ordering::Relaxed))
                    );
                }
            });
            let mut handles = Vec::new();
            for _ in 0..ctx.workers.max(1) {
                let rx = rx.clone();
                let works = &works;
                let downloaded = &downloaded;
                let reused = &reused;
                let written = &written;
                let done = &done;
                let chunks_dl = &chunks_dl;
                let abort = &abort;
                let first_err = &first_err;
                let changed = &changed;
                handles.push(s.spawn(move || {
                    while let Ok(t) = rx.recv() {
                        if abort.load(Ordering::Relaxed) {
                            break;
                        }
                        let w = &works[t.file];
                        let res = (|| -> Result<()> {
                            let mut local: Option<Vec<u8>> = None;
                            if !t.candidates.is_empty() {
                                if let Ok(f) = File::open(&w.path) {
                                    let mut buf = vec![0u8; t.chunk.original as usize];
                                    for &off in &t.candidates {
                                        if read_exact_at(&f, &mut buf, off).is_ok() && sha1(&buf) == t.chunk.sha {
                                            local = Some(std::mem::take(&mut buf));
                                            break;
                                        }
                                    }
                                }
                            }
                            match local {
                                Some(data) => {
                                    reused.fetch_add(data.len() as u64, Ordering::Relaxed);
                                    if w.mode == Mode::Rebuild {
                                        let h = w.handle()?;
                                        write_all_at(&h, &data, t.chunk.offset)?;
                                        written.fetch_add(data.len() as u64, Ordering::Relaxed);
                                    }
                                }
                                None => {
                                    let (data, n) = download_chunk(ctx.cdn, depot, &ctx.key, &t.chunk)?;
                                    downloaded.fetch_add(n, Ordering::Relaxed);
                                    chunks_dl.fetch_add(1, Ordering::Relaxed);
                                    let h = w.handle()?;
                                    write_all_at(&h, &data, t.chunk.offset)?;
                                    written.fetch_add(data.len() as u64, Ordering::Relaxed);
                                    changed[t.file].store(true, Ordering::Relaxed);
                                }
                            }
                            if w.mode != Mode::InPlace {
                                changed[t.file].store(true, Ordering::Relaxed);
                            }
                            w.finish_chunk()
                        })();
                        done.fetch_add(1, Ordering::Relaxed);
                        if let Err(e) = res {
                            abort.store(true, Ordering::Relaxed);
                            let mut fe = first_err.lock();
                            if fe.is_none() {
                                *fe = Some(e.context(format!("writing {}", w.path.display())));
                            }
                            break;
                        }
                    }
                }));
            }
            for h in handles {
                let _ = h.join();
            }
            finished.store(true, Ordering::Relaxed);
        });
        for w in &works {
            w.handle.lock().take();
        }
        if let Some(e) = first_err.into_inner() {
            return Err(e);
        }
        stats.downloaded = downloaded.into_inner();
        stats.reused = reused.into_inner();
        stats.written = written.into_inner();
        stats.chunks_downloaded = chunks_dl.into_inner();
        stats.files_changed += changed.iter().filter(|c| c.load(Ordering::Relaxed)).count();
    }
    if let Some(old) = old {
        for f in &old.files {
            if f.is_dir() || ctx.keep.contains(&f.name.to_ascii_lowercase()) {
                continue;
            }
            if let Ok(p) = safe_join(root, &f.name) {
                if p.is_file() {
                    clear_readonly(&p);
                    if std::fs::remove_file(&p).is_ok() {
                        stats.files_deleted += 1;
                    }
                }
            }
        }
    }
    Ok(stats)
}
