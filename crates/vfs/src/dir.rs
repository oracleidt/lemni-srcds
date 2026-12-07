use crate::{frozen_path, normalize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

pub struct DirIndex {
    pub root: PathBuf,
    files: HashMap<String, (PathBuf, u64, u64)>,
    dirs: HashSet<String>,
    dir_names: HashMap<String, String>,
    children: OnceLock<HashMap<String, (Vec<String>, Vec<String>)>>,
    neg: parking_lot::Mutex<HashMap<String, (std::time::Instant, u64)>>,
    dneg: parking_lot::Mutex<HashMap<String, (bool, u64)>>,
    built_gen: u64,
}

impl DirIndex {
    pub fn build(root: &Path) -> std::io::Result<Self> {
        let mut files = HashMap::new();
        let mut dirs = HashSet::new();
        let mut dir_names = HashMap::new();
        dirs.insert(String::new());
        let mut stack = vec![(root.to_path_buf(), String::new())];
        while let Some((dir, rel)) = stack.pop() {
            let rd = match std::fs::read_dir(&dir) {
                Ok(r) => r,
                Err(e) if rel.is_empty() => return Err(e),
                Err(_) => continue,
            };
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
                let Ok(ft) = e.file_type() else { continue };
                let is_dir = ft.is_dir() || (ft.is_symlink() && e.path().is_dir());
                if is_dir {
                    if rel.is_empty() && (name.eq_ignore_ascii_case("addons") || name.eq_ignore_ascii_case("download") || name.eq_ignore_ascii_case("cache")) {
                        continue;
                    }
                    dir_names.insert(normalize(&r), name.clone());
                    dirs.insert(normalize(&r));
                    stack.push((e.path(), r));
                } else if let Ok(md) = e.metadata() {
                    let mtime = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                    files.insert(normalize(&r), (e.path(), md.len(), mtime));
                }
            }
        }
        Ok(Self { root: root.to_path_buf(), files, dirs, dir_names, children: OnceLock::new(), neg: parking_lot::Mutex::new(HashMap::new()), dneg: parking_lot::Mutex::new(HashMap::new()), built_gen: crate::generation() })
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    fn live(&self, p: &str) -> Option<(PathBuf, std::fs::Metadata)> {
        let n = normalize(p);
        if n.is_empty() || n.split('/').any(|c| c == "..") {
            return None;
        }
        let first = n.split('/').next().unwrap_or("");
        if first == "addons" || first == "download" || first == "cache" {
            let path = self.root.join(&n);
            return std::fs::metadata(&path).ok().map(|md| (path, md));
        }
        let (path, cacheable) = match self.files.get(&n) {
            Some(f) => (f.0.clone(), false),
            None if frozen_path(&n) => return None,
            None => {
                let content = first != "data" && first != "cfg" && first != "settings";
                if content && crate::generation() == self.built_gen {
                    return None;
                }
                let parent = n.rsplit_once('/').map(|x| x.0).unwrap_or("");
                if content && self.dir_absent(parent) {
                    return None;
                }
                (self.root.join(&n), first != "data")
            }
        };
        let content = first != "cfg" && first != "settings";
        if cacheable {
            if let Some((t, g)) = self.neg.lock().get(&n) {
                if if content { *g == crate::generation() } else { t.elapsed() < std::time::Duration::from_secs(1) } {
                    return None;
                }
            }
        }
        match std::fs::metadata(&path) {
            Ok(md) => Some((path, md)),
            Err(_) => {
                if cacheable {
                    let mut g = self.neg.lock();
                    if g.len() > 65536 {
                        g.clear();
                    }
                    g.insert(n, (std::time::Instant::now(), crate::generation()));
                }
                None
            }
        }
    }

    fn dir_absent(&self, dir: &str) -> bool {
        if dir.is_empty() || self.dirs.contains(dir) {
            return false;
        }
        let g = crate::generation();
        if g == self.built_gen {
            return true;
        }
        let mut neg = self.dneg.lock();
        if let Some((exists, at)) = neg.get(dir) {
            if *at == g {
                return !*exists;
            }
        }
        let exists = self.root.join(dir).is_dir();
        if neg.len() > 65536 {
            neg.clear();
        }
        neg.insert(dir.to_string(), (exists, g));
        !exists
    }

    pub fn contains(&self, p: &str) -> bool {
        if self.files.contains_key(p) {
            return true;
        }
        let first = p.split('/').next().unwrap_or("");
        if !matches!(first, "data" | "cfg" | "settings" | "addons" | "download" | "cache") {
            if frozen_path(p) || crate::generation() == self.built_gen || self.dir_absent(p.rsplit_once('/').map(|x| x.0).unwrap_or("")) {
                return false;
            }
        }
        self.live(p).is_some_and(|(_, m)| m.is_file())
    }

    pub fn is_dir(&self, p: &str) -> bool {
        self.dirs.contains(p) || self.live(p).is_some_and(|(_, m)| m.is_dir())
    }

    pub fn size(&self, p: &str) -> Option<u64> {
        match self.live(p) {
            Some((_, m)) if m.is_file() => Some(m.len()),
            _ => None,
        }
    }

    pub fn mtime(&self, p: &str) -> Option<u64> {
        match self.live(p) {
            Some((_, m)) if m.is_file() => Some(m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)),
            _ => None,
        }
    }

    pub fn real_path(&self, p: &str) -> Option<PathBuf> {
        match self.live(p) {
            Some((path, m)) if m.is_file() => Some(path),
            _ => None,
        }
    }

    pub fn read(&self, p: &str) -> Option<Vec<u8>> {
        if let Some(f) = self.files.get(&normalize(p)) {
            return std::fs::read(&f.0).ok();
        }
        let (path, m) = self.live(p)?;
        if !m.is_file() {
            return None;
        }
        std::fs::read(path).ok()
    }

    fn children(&self) -> &HashMap<String, (Vec<String>, Vec<String>)> {
        self.children.get_or_init(|| {
            let mut m: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
            let split = |k: &str| match k.rfind('/') {
                Some(i) => (k[..i].to_string(), k[i + 1..].to_string()),
                None => (String::new(), k.to_string()),
            };
            for (k, v) in self.files.iter() {
                let (d, n) = split(k);
                let orig = v.0.file_name().map(|f| f.to_string_lossy().to_string()).filter(|f| f.eq_ignore_ascii_case(&n)).unwrap_or(n);
                m.entry(d).or_default().0.push(orig);
            }
            for k in &self.dirs {
                if k.is_empty() {
                    continue;
                }
                let (d, n) = split(k);
                let orig = self.dir_names.get(k).filter(|f| f.eq_ignore_ascii_case(&n)).cloned().unwrap_or(n);
                m.entry(d).or_default().1.push(orig);
            }
            m
        })
    }

    pub fn list(&self, dir: &str, files: &mut BTreeSet<String>, dirs: &mut BTreeSet<String>) {
        let first = dir.split('/').next().unwrap_or("");
        let unindexed = first == "addons" || first == "download" || first == "cache";
        if frozen_path(dir) && !unindexed {
            if let Some((f, d)) = self.children().get(dir) {
                files.extend(f.iter().cloned());
                dirs.extend(d.iter().cloned());
            }
            if dir.is_empty() {
                for x in ["addons", "download", "cache"] {
                    if self.root.join(x).is_dir() {
                        dirs.insert(x.to_string());
                    }
                }
            }
            return;
        }
        let mutable = matches!(first, "data" | "cfg" | "settings" | "addons" | "download" | "cache");
        if !mutable && self.dir_absent(dir) {
            return;
        }
        let real = if dir.is_empty() { self.root.clone() } else { self.root.join(dir) };
        if let Ok(rd) = std::fs::read_dir(&real) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if e.file_type().map(|t| t.is_dir() || (t.is_symlink() && e.path().is_dir())).unwrap_or(false) {
                    dirs.insert(n);
                } else {
                    files.insert(n);
                }
            }
            return;
        }
        let prefix = if dir.is_empty() { String::new() } else { format!("{dir}/") };
        for k in self.files.keys() {
            if let Some(rest) = k.strip_prefix(&prefix) {
                if let Some(i) = rest.find('/') {
                    dirs.insert(rest[..i].to_string());
                } else {
                    files.insert(rest.to_string());
                }
            }
        }
    }

    pub fn insert_file(&mut self, rel: &str) {
        let real = self.root.join(rel);
        if let Ok(md) = std::fs::metadata(&real) {
            let mtime = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
            self.files.insert(normalize(rel), (real, md.len(), mtime));
        }
    }
}
