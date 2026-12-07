mod dir;
mod gma;
mod vpk;
mod zip;

pub use dir::DirIndex;
pub use gma::Gma;
pub use vpk::Vpk;
pub use zip::Zip;

use parking_lot::RwLock;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

static FROZEN: AtomicBool = AtomicBool::new(false);
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn bump_generation() {
    GENERATION.fetch_add(1, Ordering::AcqRel);
}

pub(crate) fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}

pub fn set_frozen(on: bool) {
    FROZEN.store(on, Ordering::Relaxed);
}

pub(crate) fn frozen_path(n: &str) -> bool {
    if !FROZEN.load(Ordering::Relaxed) {
        return false;
    }
    let first = n.split('/').next().unwrap_or("");
    !matches!(first, "data" | "cfg" | "settings")
}

#[derive(Debug, thiserror::Error)]
pub enum VfsError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("corrupt archive: {0}")]
    Corrupt(&'static str),
}

pub fn normalize(p: &str) -> String {
    let mut out = String::with_capacity(p.len());
    let mut prev_slash = true;
    for c in p.chars() {
        let c = if c == '\\' { '/' } else { c.to_ascii_lowercase() };
        if c == '/' {
            if prev_slash {
                continue;
            }
            prev_slash = true;
        } else {
            prev_slash = false;
        }
        out.push(c);
    }
    while out.ends_with('/') {
        out.pop();
    }
    resolve_dots(&out)
}

fn resolve_dots(p: &str) -> String {
    if !p.contains("..") && !p.contains("./") && !p.starts_with('.') {
        return p.to_string();
    }
    let mut parts: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    Base,
    Addon,
    Workshop,
    Engine,
    Download,
    Data,
    Map,
    Fallback,
    Content,
}

pub const GAME_FOLDERS: &[&str] = &[
    "hl2", "cstrike", "tf", "dod", "hl2mp", "hl1", "hl1mp", "zeno_clash", "portal", "diprip", "zps", "pvkii", "dystopia", "insurgency", "ageofchivalry", "left4dead2", "left4dead", "portal2", "swarm", "nucleardawn", "dinodday", "csgo", "berimbau", "infra", "fof", "thestanleyparable", "gstringv2", "treason", "vietnam", "bms",
];

pub enum Source {
    Dir(Arc<DirIndex>),
    Vpk(Vpk),
    Gma(Gma),
    Zip(Zip),
}

pub struct Mount {
    pub name: String,
    pub tag: Tag,
    pub source: Source,
    adirs: OnceLock<HashMap<String, bool>>,
    alist: parking_lot::Mutex<HashMap<String, std::sync::Arc<(Vec<String>, Vec<String>)>>>,
}

impl Mount {
    pub fn new(name: String, tag: Tag, source: Source) -> Self {
        Self { name, tag, source, adirs: OnceLock::new(), alist: parking_lot::Mutex::new(HashMap::new()) }
    }

    fn archive_dirs(&self) -> &HashMap<String, bool> {
        self.adirs.get_or_init(|| {
            let mut m: HashMap<String, bool> = HashMap::new();
            let mut add = |k: &str| {
                let mut direct = true;
                let mut end = k.len();
                while let Some(i) = k[..end].rfind('/') {
                    let d = &k[..i];
                    match m.get_mut(d) {
                        Some(v) => {
                            if direct && !*v {
                                *v = true;
                            } else {
                                break;
                            }
                        }
                        None => {
                            m.insert(d.to_string(), direct);
                        }
                    }
                    direct = false;
                    end = i;
                }
            };
            match &self.source {
                Source::Dir(_) => {}
                Source::Vpk(v) => v.entries.keys().for_each(|k| add(k)),
                Source::Gma(g) => g.files.keys().for_each(|k| add(k)),
                Source::Zip(z) => z.entries.keys().for_each(|k| add(k)),
            }
            m
        })
    }
    pub fn read(&self, path: &str) -> Option<Vec<u8>> {
        match &self.source {
            Source::Dir(d) => d.read(path),
            Source::Vpk(v) => v.read(path).ok().flatten(),
            Source::Gma(g) => g.read(path).map(|s| s.to_vec()),
            Source::Zip(z) => z.read(path),
        }
    }

    pub fn read_range(&self, path: &str, off: u64, len: u64) -> Option<Vec<u8>> {
        match &self.source {
            Source::Vpk(v) => v.read_range(path, off, len).ok().flatten(),
            Source::Gma(g) => g.read(path).and_then(|s| s.get(off as usize..(off + len) as usize).map(|x| x.to_vec())),
            _ => self.read(path).and_then(|d| d.get(off as usize..(off + len) as usize).map(|x| x.to_vec())),
        }
    }

    pub fn exists(&self, path: &str) -> bool {
        self.exists_norm(&normalize(path))
    }

    pub fn exists_norm(&self, p: &str) -> bool {
        match &self.source {
            Source::Dir(d) => d.contains(p),
            Source::Vpk(v) => v.entries.contains_key(p),
            Source::Gma(g) => g.files.contains_key(p),
            Source::Zip(z) => z.entries.contains_key(p),
        }
    }

    pub fn is_dir(&self, path: &str) -> bool {
        let p = normalize(path);
        match &self.source {
            Source::Dir(d) => d.is_dir(&p),
            Source::Vpk(_) => self.archive_dirs().get(&p).copied().unwrap_or(false),
            Source::Gma(_) | Source::Zip(_) => self.archive_dirs().contains_key(&p),
        }
    }

    pub fn size(&self, path: &str) -> Option<u64> {
        let p = normalize(path);
        match &self.source {
            Source::Dir(d) => d.size(&p),
            Source::Vpk(v) => v.entries.get(&p).map(|e| e.size()),
            Source::Gma(g) => g.files.get(&p).map(|e| e.size),
            Source::Zip(z) => z.entries.get(&p).map(|e| e.size as u64),
        }
    }

    pub fn mtime(&self, path: &str) -> Option<u64> {
        match &self.source {
            Source::Dir(d) => d.mtime(&normalize(path)),
            Source::Gma(g) => if g.files.contains_key(&normalize(path)) { Some(g.timestamp) } else { None },
            Source::Vpk(_) | Source::Zip(_) => None,
        }
    }

    pub fn list(&self, dir: &str, files: &mut BTreeSet<String>, dirs: &mut BTreeSet<String>) {
        let d = normalize(dir);
        let prefix = if d.is_empty() { String::new() } else { format!("{d}/") };
        if let Source::Dir(di) = &self.source {
            di.list(&d, files, dirs);
            return;
        }
        if !d.is_empty() && !self.archive_dirs().contains_key(&d) {
            return;
        }
        let cached = self.alist.lock().get(&d).cloned();
        let entry = match cached {
            Some(e) => e,
            None => {
                let mut f = BTreeSet::new();
                let mut s = BTreeSet::new();
                let mut scan = |keys: &mut dyn Iterator<Item = &String>| {
                    for k in keys {
                        if let Some(rest) = k.strip_prefix(&prefix) {
                            match rest.find('/') {
                                Some(i) => {
                                    s.insert(rest[..i].to_string());
                                }
                                None => {
                                    f.insert(rest.to_string());
                                }
                            }
                        }
                    }
                };
                match &self.source {
                    Source::Vpk(v) => scan(&mut v.entries.keys()),
                    Source::Gma(g) => scan(&mut g.files.keys()),
                    Source::Zip(z) => scan(&mut z.entries.keys()),
                    Source::Dir(_) => {}
                }
                let e = std::sync::Arc::new((f.into_iter().collect::<Vec<_>>(), s.into_iter().collect::<Vec<_>>()));
                self.alist.lock().insert(d.clone(), e.clone());
                e
            }
        };
        files.extend(entry.0.iter().cloned());
        dirs.extend(entry.1.iter().cloned());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathId {
    Game,
    Mod,
    Lua,
    Data,
    Download,
    BasePath,
    Workshop,
    ThirdParty,
    Bsp,
    Write,
    GarrysMod,
    Content(&'static str),
    Nothing,
}

impl PathId {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.to_ascii_uppercase().as_str() {
            "GAME" => Self::Game,
            "MOD" => Self::Mod,
            "LUA" | "LSV" => Self::Lua,
            "LCL" => Self::Nothing,
            "DATA" => Self::Data,
            "DOWNLOAD" => Self::Download,
            "BASE_PATH" => Self::BasePath,
            "WORKSHOP" => Self::Workshop,
            "THIRDPARTY" => Self::ThirdParty,
            "BSP" => Self::Bsp,
            "MOD_WRITE" | "DEFAULT_WRITE_PATH" | "GAME_WRITE" => Self::Write,
            "GARRYSMOD" => Self::GarrysMod,
            other => {
                let l = other.to_ascii_lowercase();
                match GAME_FOLDERS.iter().find(|f| **f == l) {
                    Some(f) => Self::Content(f),
                    None => return None,
                }
            }
        })
    }

    fn accepts(&self, m: &Mount) -> bool {
        let tag = m.tag;
        match self {
            Self::Game | Self::Lua => tag != Tag::Data,
            Self::Mod => matches!(tag, Tag::Base | Tag::Fallback),
            Self::Data => tag == Tag::Data,
            Self::Download => tag == Tag::Download,
            Self::BasePath => false,
            Self::Workshop => tag == Tag::Workshop,
            Self::ThirdParty => tag == Tag::Addon,
            Self::Bsp => tag == Tag::Map,
            Self::Write => tag == Tag::Base && m.name == "garrysmod",
            Self::GarrysMod => tag == Tag::Base,
            Self::Content(n) => tag == Tag::Content && m.name == *n,
            Self::Nothing => false,
        }
    }

    fn prefixes(&self) -> &'static [&'static str] {
        match self {
            Self::Lua => &["lua/", "gamemodes/"],
            Self::Data => &["data/"],
            _ => &[""],
        }
    }
}

type Located = Option<(Arc<Mount>, String)>;

#[derive(Default)]
pub struct Vfs {
    mounts: RwLock<Arc<Vec<Arc<Mount>>>>,
    lcache: parking_lot::Mutex<HashMap<(PathId, String), (Located, std::time::Instant, u64)>>,
    dcache: parking_lot::Mutex<HashMap<(PathId, String), (bool, std::time::Instant, u64)>>,
    fcache: parking_lot::Mutex<HashMap<(PathId, String), (Arc<(Vec<String>, Vec<String>)>, std::time::Instant, u64)>>,
}

fn mutable_path(p: &str) -> bool {
    matches!(p.split('/').next().unwrap_or(""), "data" | "cfg" | "settings" | "addons" | "download" | "cache")
}

impl Vfs {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mount(&self, m: Mount) {
        Arc::make_mut(&mut *self.mounts.write()).push(Arc::new(m));
        self.lcache.lock().clear();
        self.dcache.lock().clear();
        self.fcache.lock().clear();
    }

    pub fn mount_front(&self, m: Mount) {
        Arc::make_mut(&mut *self.mounts.write()).insert(0, Arc::new(m));
        self.lcache.lock().clear();
        self.dcache.lock().clear();
        self.fcache.lock().clear();
    }

    pub fn unmount(&self, name: &str) {
        Arc::make_mut(&mut *self.mounts.write()).retain(|m| m.name != name);
        self.lcache.lock().clear();
        self.dcache.lock().clear();
        self.fcache.lock().clear();
    }

    pub fn mounts(&self) -> Vec<Arc<Mount>> {
        (**self.mounts.read()).clone()
    }

    pub fn mount_dir(&self, name: &str, tag: Tag, root: impl AsRef<Path>) -> std::io::Result<()> {
        let idx = DirIndex::build(root.as_ref())?;
        self.mount(Mount::new(name.to_string(), tag, Source::Dir(Arc::new(idx))));
        Ok(())
    }

    pub fn mount_vpk(&self, tag: Tag, path: impl AsRef<Path>) -> Result<(), VfsError> {
        let v = Vpk::open(path.as_ref())?;
        self.mount(Mount::new(path.as_ref().display().to_string(), tag, Source::Vpk(v)));
        Ok(())
    }

    pub fn mount_bsp_pak(&self, path: impl AsRef<Path>, offset: u64, len: u64) -> Result<usize, VfsError> {
        self.unmount("__bsp_pakfile");
        if len == 0 {
            return Ok(0);
        }
        let z = Zip::open_region(path.as_ref(), offset, len)?;
        let n = z.entries.len();
        self.mount_front(Mount::new("__bsp_pakfile".to_string(), Tag::Map, Source::Zip(z)));
        Ok(n)
    }

    pub fn mount_gma(&self, tag: Tag, path: impl AsRef<Path>) -> Result<String, VfsError> {
        let g = Gma::open(path.as_ref())?;
        let title = g.name.clone();
        self.mount(Mount::new(path.as_ref().display().to_string(), tag, Source::Gma(g)));
        Ok(title)
    }

    pub fn mount_workshop_gma(&self, path: impl AsRef<Path>, wsid: u64) -> Result<String, VfsError> {
        let name = path.as_ref().display().to_string();
        if let Some(m) = self.mounts.read().iter().find(|m| m.name == name) {
            if let Source::Gma(g) = &m.source {
                return Ok(g.name.clone());
            }
        }
        let mut g = Gma::open(path.as_ref())?;
        g.wsid = wsid;
        let title = g.name.clone();
        self.mount(Mount::new(name, Tag::Workshop, Source::Gma(g)));
        Ok(title)
    }

    pub fn gma_region(&self, path: &str, id: PathId) -> Option<(PathBuf, u64)> {
        let (m, cand) = self.locate(path, id)?;
        match &m.source {
            Source::Gma(g) => g.files.get(&cand).map(|e| (g.path.clone(), e.offset)),
            _ => None,
        }
    }

    pub fn workshop_id_of(&self, path: &str, id: PathId) -> Option<u64> {
        let (m, _) = self.locate(path, id)?;
        match &m.source {
            Source::Gma(g) if g.wsid != 0 => Some(g.wsid),
            _ => None,
        }
    }

    fn candidates(path: &str, id: PathId) -> Vec<String> {
        let p = normalize(path);
        id.prefixes().iter().map(|pre| format!("{pre}{p}")).collect()
    }

    pub fn read(&self, path: &str, id: PathId) -> Option<Vec<u8>> {
        let (m, cand) = self.locate(path, id)?;
        if let Some(d) = m.read(&cand) {
            return Some(d);
        }
        self.lcache.lock().clear();
        let ms = self.mounts.read().clone();
        for cand in Self::candidates(path, id) {
            for m in ms.iter().filter(|m| id.accepts(m)) {
                if let Some(d) = m.read(&cand) {
                    return Some(d);
                }
            }
        }
        None
    }

    pub fn read_range(&self, path: &str, id: PathId, off: u64, len: u64) -> Option<Vec<u8>> {
        let (m, cand) = self.locate(path, id)?;
        m.read_range(&cand, off, len)
    }

    pub fn locate(&self, path: &str, id: PathId) -> Option<(Arc<Mount>, String)> {
        let cands = Self::candidates(path, id);
        let cacheable = !matches!(id, PathId::Data | PathId::Write | PathId::Download) && !cands.iter().any(|c| mutable_path(c));
        let key = if cacheable { Some((id, normalize(path))) } else { None };
        if let Some(k) = &key {
            if let Some((r, t, g)) = self.lcache.lock().get(k) {
                if *g == generation() && t.elapsed() < std::time::Duration::from_secs(3) {
                    return r.clone();
                }
            }
        }
        let ms = self.mounts.read().clone();
        let mut found = None;
        'outer: for cand in cands {
            for m in ms.iter().filter(|m| id.accepts(m)) {
                if m.exists_norm(&cand) {
                    found = Some((m.clone(), cand));
                    break 'outer;
                }
            }
        }
        if let Some(k) = key {
            let mut c = self.lcache.lock();
            if c.len() > 200_000 {
                c.clear();
            }
            c.insert(k, (found.clone(), std::time::Instant::now(), generation()));
        }
        found
    }

    pub fn exists(&self, path: &str, id: PathId) -> bool {
        self.locate(path, id).is_some() || self.is_dir(path, id)
    }

    pub fn disk_path(&self, path: &str, id: PathId) -> Option<PathBuf> {
        let (m, p) = self.locate(path, id)?;
        match &m.source {
            Source::Dir(d) => d.real_path(&p).map(|x| x.to_path_buf()),
            _ => None,
        }
    }

    pub fn is_dir(&self, path: &str, id: PathId) -> bool {
        let cands = Self::candidates(path, id);
        let cacheable = !matches!(id, PathId::Data | PathId::Write | PathId::Download) && !cands.iter().any(|c| mutable_path(c));
        let key = if cacheable { Some((id, normalize(path))) } else { None };
        if let Some(k) = &key {
            if let Some((r, t, g)) = self.dcache.lock().get(k) {
                if *g == generation() && t.elapsed() < std::time::Duration::from_secs(3) {
                    return *r;
                }
            }
        }
        let ms = self.mounts.read().clone();
        let r = cands.iter().any(|c| ms.iter().filter(|m| id.accepts(m)).any(|m| m.is_dir(c)));
        if let Some(k) = key {
            let mut c = self.dcache.lock();
            if c.len() > 200_000 {
                c.clear();
            }
            c.insert(k, (r, std::time::Instant::now(), generation()));
        }
        r
    }

    pub fn size(&self, path: &str, id: PathId) -> Option<u64> {
        self.locate(path, id).and_then(|(m, p)| m.size(&p))
    }

    pub fn mtime(&self, path: &str, id: PathId) -> Option<u64> {
        self.locate(path, id).and_then(|(m, p)| m.mtime(&p))
    }

    pub fn find(&self, pattern: &str, id: PathId) -> (Vec<String>, Vec<String>) {
        let pat = normalize(pattern);
        let (dir, mask) = match pat.rfind('/') {
            Some(i) => (&pat[..i], &pat[i + 1..]),
            None => ("", pat.as_str()),
        };
        let prefixes: &[&str] = if id == PathId::Lua { &["lua/", "gamemodes/"] } else { id.prefixes() };
        let cacheable = !matches!(id, PathId::Data | PathId::Write | PathId::Download) && !prefixes.iter().any(|pre| mutable_path(&format!("{pre}{dir}")));
        let key = (id, pat.clone());
        if cacheable {
            if let Some((r, t, g)) = self.fcache.lock().get(&key) {
                if *g == generation() && t.elapsed() < std::time::Duration::from_secs(3) {
                    return (r.0.clone(), r.1.clone());
                }
            }
        }
        let mut files = BTreeSet::new();
        let mut dirs = BTreeSet::new();
        let ms = self.mounts.read().clone();
        for pre in prefixes {
            let full = format!("{pre}{dir}");
            let full = full.trim_end_matches('/');
            for m in ms.iter().filter(|m| id.accepts(m)) {
                m.list(full, &mut files, &mut dirs);
            }
        }
        let mut seen = std::collections::HashSet::new();
        let f: Vec<String> = files.into_iter().filter(|n| wildcard(mask, &n.to_ascii_lowercase()) && seen.insert(n.to_ascii_lowercase())).collect();
        let mut seen = std::collections::HashSet::new();
        let d: Vec<String> = dirs.into_iter().filter(|n| wildcard(mask, &n.to_ascii_lowercase()) && seen.insert(n.to_ascii_lowercase())).collect();
        if cacheable {
            let mut c = self.fcache.lock();
            if c.len() > 20_000 {
                c.clear();
            }
            c.insert(key, (Arc::new((f.clone(), d.clone())), std::time::Instant::now(), generation()));
        }
        (f, d)
    }
}

pub fn enabled_depots(gm: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(gm.join("cfg").join("mountdepots.txt")) else { return Vec::new() };
    let mut out = Vec::new();
    for line in text.lines() {
        let toks: Vec<&str> = line.split('"').map(|t| t.trim()).filter(|t| !t.is_empty()).collect();
        if toks.len() >= 2 && toks[1] == "1" {
            let f = toks[0].to_ascii_lowercase();
            if GAME_FOLDERS.contains(&f.as_str()) && !out.contains(&f) {
                out.push(f);
            }
        }
    }
    out
}

pub fn wildcard(pattern: &str, name: &str) -> bool {
    let p = pattern.as_bytes();
    let n = name.as_bytes();
    let (mut pi, mut ni) = (0usize, 0usize);
    let (mut star, mut mark) = (usize::MAX, 0usize);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi].eq_ignore_ascii_case(&n[ni])) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star = pi;
            mark = ni;
            pi += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

pub struct GameLayout {
    pub base: PathBuf,
}

impl GameLayout {
    pub fn mount_standard(&self, vfs: &Vfs) -> Vec<String> {
        let mut log = Vec::new();
        let gm = self.base.clone();
        let addons = gm.join("addons");
        let mut addon_dirs: Vec<PathBuf> = std::fs::read_dir(&addons)
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
            .unwrap_or_default();
        addon_dirs.sort();
        let built: Vec<(PathBuf, std::io::Result<DirIndex>)> = {
            use rayon::prelude::*;
            addon_dirs.par_iter().map(|p| (p.clone(), DirIndex::build(p))).collect()
        };
        for (p, idx) in built {
            if let Ok(idx) = idx {
                let name = p.file_name().unwrap().to_string_lossy().to_string();
                log.push(format!("addon {name} ({} files)", idx.len()));
                vfs.mount(Mount::new(name, Tag::Addon, Source::Dir(Arc::new(idx))));
            }
        }
        let mut gmas: Vec<PathBuf> = std::fs::read_dir(&addons)
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("gma"))).collect())
            .unwrap_or_default();
        gmas.sort();
        for g in gmas {
            match vfs.mount_gma(Tag::Workshop, &g) {
                Ok(t) => log.push(format!("gma {t}")),
                Err(e) => log.push(format!("gma {} failed: {e}", g.display())),
            }
        }
        if let Ok(()) = vfs.mount_vpk(Tag::Base, gm.join("garrysmod_dir.vpk")) {
            log.push("vpk garrysmod".into());
        }
        let base_dir = DirIndex::build(&gm).ok().map(Arc::new);
        if let Some(idx) = &base_dir {
            vfs.mount(Mount::new("garrysmod".into(), Tag::Base, Source::Dir(Arc::clone(idx))));
            log.push("dir garrysmod".into());
        }
        if let Some(root) = gm.parent() {
            let se = root.join("sourceengine");
            for v in ["hl2_textures_dir.vpk", "hl2_sound_vo_english_dir.vpk", "hl2_sound_misc_dir.vpk", "hl2_misc_dir.vpk"] {
                if vfs.mount_vpk(Tag::Engine, se.join(v)).is_ok() {
                    log.push(format!("vpk {v}"));
                }
            }
            let _ = vfs.mount_dir("sourceengine", Tag::Engine, &se);
            for folder in enabled_depots(&gm) {
                let vp = se.join(format!("content_{folder}_dir.vpk"));
                if vp.is_file() {
                    if let Ok(v) = Vpk::open(&vp) {
                        log.push(format!("content {folder}"));
                        vfs.mount(Mount::new(folder.clone(), Tag::Content, Source::Vpk(v)));
                    }
                }
            }
            let pf = root.join("platform");
            if vfs.mount_vpk(Tag::Engine, pf.join("platform_misc_dir.vpk")).is_ok() {
                log.push("vpk platform_misc".into());
            }
            let _ = vfs.mount_dir("platform", Tag::Engine, &pf);
        }
        if let Ok(v) = Vpk::open(&gm.join("fallbacks_dir.vpk")) {
            log.push("vpk fallbacks".into());
            vfs.mount(Mount::new("fallbacks".into(), Tag::Fallback, Source::Vpk(v)));
        }
        let dl = gm.join("download");
        if dl.is_dir() {
            let _ = vfs.mount_dir("download", Tag::Download, &dl);
        }
        if let Some(idx) = base_dir.filter(|_| gm.join("data").is_dir()) {
            vfs.mount(Mount::new("data".into(), Tag::Data, Source::Dir(idx)));
        }
        log
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_paths() {
        assert_eq!(normalize("Lua\\AutoRun//Server/../x.lua"), "lua/autorun/x.lua");
        assert_eq!(normalize("/materials/x.vmt/"), "materials/x.vmt");
    }

    #[test]
    fn wildcards() {
        assert!(wildcard("*.lua", "init.lua"));
        assert!(wildcard("*", "anything"));
        assert!(wildcard("sh_*.LUA", "sh_core.lua"));
        assert!(!wildcard("*.lua", "init.txt"));
        assert!(wildcard("a?c*", "abcdef"));
    }
}
