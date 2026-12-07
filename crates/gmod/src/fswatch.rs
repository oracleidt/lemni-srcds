use notify::{RecursiveMode, Watcher as _};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub fn norm(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").to_ascii_lowercase()
}

fn content_path(p: &str) -> bool {
    !(["/data/", "/cache/", "/download/", "/logs/", "/cfg/", "/settings/"].iter().any(|d| p.contains(d)) || [".db", "-journal", "-wal", "-shm", ".log", ".tmp"].iter().any(|e| p.ends_with(e)))
}

#[derive(Default)]
pub struct Watcher {
    dirty: Arc<AtomicBool>,
    rescan: Arc<AtomicBool>,
    changed: Arc<Mutex<HashSet<String>>>,
    tx: Option<std::sync::mpsc::Sender<PathBuf>>,
    roots: HashSet<PathBuf>,
    failed: Arc<Mutex<HashSet<PathBuf>>>,
    refail: Arc<AtomicBool>,
}

impl Watcher {
    fn start(&mut self) -> Option<std::sync::mpsc::Sender<PathBuf>> {
        let dirty = self.dirty.clone();
        let rescan = self.rescan.clone();
        let changed = self.changed.clone();
        let failed = self.failed.clone();
        let refail = self.refail.clone();
        let (tx, rx) = std::sync::mpsc::channel::<PathBuf>();
        std::thread::Builder::new()
            .name("lemni-fswatch".into())
            .spawn(move || {
                let w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| match res {
                    Ok(ev) => {
                        let structural = matches!(ev.kind, notify::EventKind::Create(_) | notify::EventKind::Remove(_) | notify::EventKind::Modify(notify::event::ModifyKind::Name(_)));
                        if ev.need_rescan() || (structural && ev.paths.iter().any(|p| content_path(&norm(p)))) {
                            vfs::bump_generation();
                        }
                        if ev.need_rescan() {
                            rescan.store(true, Ordering::Release);
                            dirty.store(true, Ordering::Release);
                        } else {
                            let lua: Vec<String> = ev.paths.iter().filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lua"))).map(|p| norm(p)).collect();
                            if !lua.is_empty() {
                                if let Ok(mut c) = changed.lock() {
                                    c.extend(lua);
                                }
                                dirty.store(true, Ordering::Release);
                            }
                        }
                    }
                    Err(_) => {
                        vfs::bump_generation();
                        rescan.store(true, Ordering::Release);
                        dirty.store(true, Ordering::Release);
                    }
                });
                let mut w = w.ok();
                while let Ok(root) = rx.recv() {
                    let ok = w.as_mut().is_some_and(|w| w.watch(&root, RecursiveMode::Recursive).is_ok());
                    if !ok {
                        if let Ok(mut f) = failed.lock() {
                            f.insert(root);
                        }
                        refail.store(true, Ordering::Release);
                    }
                }
            })
            .ok()?;
        Some(tx)
    }

    pub fn watch(&mut self, root: &Path) -> bool {
        if self.failed.lock().map(|f| f.contains(root)).unwrap_or(true) {
            return false;
        }
        if self.roots.contains(root) {
            return true;
        }
        if self.tx.is_none() {
            self.tx = self.start();
        }
        let sent = self.tx.as_ref().is_some_and(|tx| tx.send(root.to_path_buf()).is_ok());
        if !sent {
            if let Ok(mut f) = self.failed.lock() {
                f.insert(root.to_path_buf());
            }
            return false;
        }
        self.roots.insert(root.to_path_buf());
        true
    }

    pub fn take_refail(&self) -> bool {
        self.refail.swap(false, Ordering::AcqRel)
    }

    pub fn take(&self) -> bool {
        self.dirty.swap(false, Ordering::AcqRel)
    }

    pub fn take_changes(&self) -> Option<Option<Vec<String>>> {
        if !self.dirty.swap(false, Ordering::AcqRel) {
            return None;
        }
        let list: Vec<String> = self.changed.lock().map(|mut c| c.drain().collect()).unwrap_or_default();
        if self.rescan.swap(false, Ordering::AcqRel) {
            return Some(None);
        }
        Some(Some(list))
    }

    pub fn mark(&self) {
        self.dirty.store(true, Ordering::Release);
    }
}
