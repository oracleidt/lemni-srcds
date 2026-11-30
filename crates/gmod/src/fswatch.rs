use notify::{RecursiveMode, Watcher as _};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub fn norm(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").to_ascii_lowercase()
}

#[derive(Default)]
pub struct Watcher {
    dirty: Arc<AtomicBool>,
    rescan: Arc<AtomicBool>,
    changed: Arc<Mutex<HashSet<String>>>,
    inner: Option<notify::RecommendedWatcher>,
    roots: HashSet<PathBuf>,
    failed: HashSet<PathBuf>,
}

impl Watcher {
    pub fn watch(&mut self, root: &Path) -> bool {
        if self.roots.contains(root) {
            return true;
        }
        if self.failed.contains(root) {
            return false;
        }
        if self.inner.is_none() {
            let dirty = self.dirty.clone();
            let rescan = self.rescan.clone();
            let changed = self.changed.clone();
            let w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| match res {
                Ok(ev) => {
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
                    rescan.store(true, Ordering::Release);
                    dirty.store(true, Ordering::Release);
                }
            });
            match w {
                Ok(w) => self.inner = Some(w),
                Err(_) => {
                    self.failed.insert(root.to_path_buf());
                    return false;
                }
            }
        }
        let ok = self.inner.as_mut().is_some_and(|w| w.watch(root, RecursiveMode::Recursive).is_ok());
        if ok {
            self.roots.insert(root.to_path_buf());
        } else {
            self.failed.insert(root.to_path_buf());
        }
        ok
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
