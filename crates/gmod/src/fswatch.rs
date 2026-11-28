use notify::{RecursiveMode, Watcher as _};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Default)]
pub struct Watcher {
    dirty: Arc<AtomicBool>,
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
            let w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| match res {
                Ok(ev) => {
                    if ev.need_rescan() || ev.paths.iter().any(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lua"))) {
                        dirty.store(true, Ordering::Release);
                    }
                }
                Err(_) => dirty.store(true, Ordering::Release),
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

    pub fn mark(&self) {
        self.dirty.store(true, Ordering::Release);
    }
}
