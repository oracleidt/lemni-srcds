use crate::game::TABLE_CLIENT_LUA_FILES;
use crate::server::Server;
use crate::session::{SIGNON_CONNECTED, SIGNON_PRESPAWN};
use parking_lot::Mutex;
use proto::gmod;
use proto::msg::{Bits, Msg};
use rayon::prelude::*;
use sha2::Digest;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, OnceLock};
use std::time::Instant;
use tracing::{debug, info, warn};

pub type Hash = [u8; 32];

const STOCK_GAMEMODES: &[&str] = &["base", "sandbox", "terrortown"];
const RESCUE_THRESHOLD: usize = 48 * 1024;

pub fn register_cvars(r: &cvar::Registry) {
    r.register_bounded("sv_lua_compress_level", "9", 0, "LZMA level used for clientside Lua sent to clients (stock server uses 5).", Some(0.0), Some(9.0));
    r.register_bounded("sv_lua_send_fragments", "0", 0, "Reliable fragments per packet while a client downloads clientside Lua. 0 keeps the netchannel default.", Some(0.0), Some(31.0));
    r.register("lemni_bot_wander", "0", 0, "Bots walk around on their own (lemni.ini gameplay bot_wander).");
    r.register("lemni_superadmin_host", "0", 0, "Superadmins count as the listen server host (lemni.ini gameplay superadmin_host).");
    r.register_command("lemni_purge", 0, "Free cached data that is no longer used (removed entities, unused models and physics shapes, Lua garbage, allocator pages) without restarting.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register_command("lemni_profile", 0, "Lua profiler: lemni_profile on | off | report | reset. Times hooks, timers, entity thinks and net receivers per addon; off prints the report and saves data/lemni_profile.txt.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register_command("lemni_stringtables", 0, "Show string table usage (precache limits). lemni_stringtables <table> [filter] lists entries.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register("lemni_trim_memory", "1", 0, "Give unused memory back to the system every 30 seconds.");
    r.register("lemni_lua_gc_pause", "130", 0, "Lua garbage collector pause in percent (50-1000). Lower = less memory, more CPU. Applied live.");
    r.register("lemni_auto_purge", "0", 0, "Run lemni_purge automatically every N minutes (0 = off, lemni.ini performance auto_purge_minutes).");
    r.register("lemni_entity_streaming", "0", 0, "Stop sending entities to a player when they are farther than lemni_entity_streaming_distance (lemni.ini performance entity_streaming).");
    r.register("lemni_entity_streaming_distance", "6000", 0, "Distance in units beyond which entities are not sent to a player when lemni_entity_streaming is 1.");
    r.register("anti_decompress_crash", "1", 0, "Protect util.Decompress against decompression bombs (the decompress crash): output is limited to 64 MB unless the caller passes a larger maximum, the LZMA dictionary memory is limited and nothing is allocated from the size the data claims. 0 = stock behaviour.");
    r.register("anti_esp", "0", 0, "Do not send other players to a client unless they are actually visible from its eyes (line of sight through world brushes and terrain, with movement prediction and a short grace period). Players in plain view are sent at any distance; players behind walls are not, so wallhacks cannot show them.");
    r.register("lemni_acoustics", "0", 0, "Acoustic voice chat: walls, closed doors, windows, terrain and props between players muffle and lower voices, done in Rust on the voice audio for each listener; inside and outside of buildings count (lemni.ini gameplay acoustics). Lua: ply:GetAcousticVolume(talker), ply:IsIndoors().");
    r.register_command("lemni_acoustics_test", 0, "Print the acoustic occlusion (loss in dB and resulting voice volume) between every pair of players in range, and who is indoors.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register("lemni_voice_capture", "0", 0, "Developer: append received voice packets to data/lemni_voice_capture.bin (up to 4 MB).");
    r.register("lemni_acoustics_range", "2000", 0, "Maximum distance in units for acoustic voice calculations.");
    r.register("net_ratelimit", "0", 0, "Maximum net messages a player may send each second (0 = off). Extra messages are dropped before Lua receivers run.");
    r.register("net_ratelimit_bytes", "0", 0, "Maximum net message bytes a player may send each second (0 = off).");
    r.register("net_ratelimit_overrides", "", 0, "Per message limits per player and second, e.g. \"DarkRP_spawnProp:5, ulx_cmd:10\". Used even when net_ratelimit is 0.");
    r.register("addon_permissions", "0", 0, "Addon permissions for HTTP and file writes: 0 off, 1 log (data/lemni_permissions_log.txt), 2 enforce cfg/lemni_permissions.txt.");
    r.register("backdoor_guard", "1", 0, "Runtime backdoor guard: 0 off, 1 report when RunString, CompileString, RunStringEx, RunConsoleCommand or game.ConsoleCommand receives a string that came from a net message or an HTTP body (console and data/lemni_backdoor_guard.txt), 2 report and block the call.");
    r.register("lemni_workshop_auto_download", "1", 0, "Players automatically download the mounted host_workshop_collection addons that contain models, materials, sounds or maps (applied at the next map load).");
    r.register("anti_esp_bypass", "superadmin", 0, "Usergroups that always see every player even with anti_esp on (comma separated, inherited groups count).");
    r.register("anti_bhop", "0", 0, "Bunny hopping does not build speed: when a player jumps from the ground, horizontal speed is capped to their current maximum speed (predicted on the client too).");
    r.register("lemni_entity_hibernation", "0", 0, "Scripted entities farther than lemni_entity_hibernation_distance from every player run their Lua Think only every lemni_entity_hibernation_interval seconds (entities keep their state, physics is not affected).");
    r.register("lemni_entity_hibernation_distance", "4000", 0, "Distance in units from the nearest player beyond which lemni_entity_hibernation slows entity Think.");
    r.register("lemni_entity_hibernation_interval", "1", 0, "Seconds between Think calls of hibernated entities.");
    r.register_command("tps", 0, "Show the server tick rate over the last 1, 10 and 60 seconds and how long ticks take.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register_command("lemni_netprofile", 0, "Network profiler: lemni_netprofile on | off | report | reset. Bandwidth per net message, addon and player plus all traffic per player; off prints the report and saves data/lemni_netprofile.txt.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register_command("lemni_leakprofile", 0, "Leak profiler: lemni_leakprofile on [seconds] | off | report | reset. Samples entities per creating addon, hooks, timers, net receivers, global tables and Lua memory over time and reports what keeps growing (data/lemni_leakprofile.txt).", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register_command("cls", 0, "Clear the server console.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register_command("lemni", 0, "Lemni SRCDS: lemni -v (version), lemni help (all Lemni commands and options), lemni website.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register_command("check_backdoors", 0, "Scan addons, workshop content, gamemodes and Lua for known backdoor patterns and write a report to data/lemni_backdoor_report.txt.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register("sv_lua_bundle", "1", 0, "Pack clientside Lua into a few shared-dictionary bundles (much smaller first join download, per-file caching kept). Applies at map start.");
}

struct Entry {
    path: String,
    hash: Hash,
    len: usize,
    data: Mutex<Option<Vec<u8>>>,
    blob: OnceLock<Option<Arc<Vec<u8>>>>,
}

impl Entry {
    fn new(path: String, hash: Hash, data: Vec<u8>) -> Self {
        Self { path, hash, len: data.len(), data: Mutex::new(Some(data)), blob: OnceLock::new() }
    }

    fn blob(&self, level: u32) -> Option<Arc<Vec<u8>>> {
        self.blob
            .get_or_init(|| {
                let mut d = self.data.lock();
                let b = build_blob(&self.hash, d.as_deref().unwrap_or(&[]), level);
                if b.is_some() {
                    *d = None;
                }
                b
            })
            .clone()
    }

    fn raw(&self) -> Option<Vec<u8>> {
        if let Some(d) = self.data.lock().as_ref() {
            return Some(d.clone());
        }
        let b = self.blob.wait().as_ref()?;
        gmod::lzma_decompress(&b[gmod::HASH_LEN..], self.len.max(1) * 2 + 64).ok()
    }
}

fn build_blob(hash: &Hash, data: &[u8], level: u32) -> Option<Arc<Vec<u8>>> {
    let lz = gmod::lzma_compress(data, level)?;
    let mut v = Vec::with_capacity(gmod::HASH_LEN + lz.len());
    v.extend_from_slice(hash);
    v.extend_from_slice(&lz);
    Some(Arc::new(v))
}

fn sha(data: &[u8]) -> Hash {
    sha2::Sha256::digest(data).into()
}

fn with_nul(mut v: Vec<u8>) -> Vec<u8> {
    v.push(0);
    v
}

#[derive(Default)]
struct Slot {
    epoch: Option<Instant>,
    allowance: u32,
    saved_frags: Option<u32>,
    served: HashSet<u16>,
}

#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub files: usize,
    pub raw_bytes: usize,
    pub sent_bytes: usize,
}

pub struct LuaSend {
    store: Arc<Mutex<HashMap<Hash, Arc<Entry>>>>,
    transformed: HashMap<Hash, Hash>,
    slots: Vec<Slot>,
    pub stats: Stats,
}

struct Prepared {
    raw_key: Hash,
    entry: Arc<Entry>,
}

impl LuaSend {
    pub fn new(max_clients: usize) -> Self {
        Self { store: Arc::new(Mutex::new(HashMap::new())), transformed: HashMap::new(), slots: (0..max_clients).map(|_| Slot::default()).collect(), stats: Stats::default() }
    }

    fn compress_level(cvars: &cvar::Registry) -> u32 {
        cvars.int("sv_lua_compress_level").clamp(0, 9) as u32
    }

    pub fn register_files(&mut self, vfs: &vfs::Vfs, cvars: &cvar::Registry, files: &[String]) -> Vec<Option<Hash>> {
        let level = Self::compress_level(cvars);
        let t0 = Instant::now();
        let store = self.store.clone();
        let transformed = &self.transformed;
        let prepared: Vec<Option<Prepared>> = files
            .par_iter()
            .map(|f| {
                let raw = vfs.read(f, vfs::PathId::Game)?;
                let raw_key = sha(&raw);
                if let Some(h) = transformed.get(&raw_key) {
                    if let Some(e) = store.lock().get(h).cloned() {
                        return Some(Prepared { raw_key, entry: e });
                    }
                }
                let data = prepare(f, &raw, level);
                let hash = sha(&data);
                let existing = store.lock().get(&hash).cloned();
                let entry = existing.unwrap_or_else(|| Arc::new(Entry::new(f.clone(), hash, data)));
                Some(Prepared { raw_key, entry })
            })
            .collect();
        let mut out = Vec::with_capacity(files.len());
        let mut fresh: Vec<Arc<Entry>> = Vec::new();
        {
            let mut st = self.store.lock();
            for (f, p) in files.iter().zip(prepared) {
                match p {
                    Some(p) => {
                        self.transformed.insert(p.raw_key, p.entry.hash);
                        if !st.contains_key(&p.entry.hash) {
                            st.insert(p.entry.hash, p.entry.clone());
                            fresh.push(p.entry.clone());
                        }
                        self.stats.files += 1;
                        self.stats.raw_bytes += p.entry.len;
                        out.push(Some(p.entry.hash));
                    }
                    None => {
                        warn!("clientside Lua file {f} could not be read");
                        out.push(None);
                    }
                }
            }
        }
        if !fresh.is_empty() {
            info!("registered {} clientside Lua files ({} new) in {:?}", files.len(), fresh.len(), t0.elapsed());
            let spawned = std::thread::Builder::new().name("luasend-compress".into()).spawn(move || {
                let t0 = Instant::now();
                let mut bytes = 0usize;
                for e in &fresh {
                    match e.blob(level) {
                        Some(b) => bytes += b.len(),
                        None => warn!("could not compress clientside Lua file {}", e.path),
                    }
                }
                info!("precompressed {} clientside Lua files ({:.1} KB) in {:?}", fresh.len(), bytes as f64 / 1024.0, t0.elapsed());
            });
            if let Err(e) = spawned {
                warn!("could not start the Lua precompression thread: {e}");
            }
        }
        out
    }

    fn sync_slot(&mut self, slot: usize, epoch: Instant) -> Option<&mut Slot> {
        let s = self.slots.get_mut(slot)?;
        if s.epoch != Some(epoch) {
            *s = Slot { epoch: Some(epoch), ..Slot::default() };
        }
        Some(s)
    }

    pub fn data_of(&self, hash: &Hash) -> Option<Vec<u8>> {
        let e = self.store.lock().get(hash).cloned()?;
        e.raw()
    }

    pub fn insert_synthetic_all(&mut self, table: Vec<(String, Vec<u8>)>, level: u32) -> Vec<(String, Hash)> {
        let mut rows = Vec::with_capacity(table.len());
        let mut fresh: Vec<Arc<Entry>> = Vec::new();
        {
            let mut st = self.store.lock();
            for (p, data) in table {
                let hash = sha(&data);
                let e = st.entry(hash).or_insert_with(|| Arc::new(Entry::new(p.clone(), hash, data))).clone();
                if e.blob.get().is_none() {
                    fresh.push(e);
                }
                rows.push((p, hash));
            }
        }
        if !fresh.is_empty() {
            let spawned = std::thread::Builder::new().name("luasend-bundle".into()).spawn(move || {
                use rayon::prelude::*;
                fresh.par_iter().for_each(|e| {
                    let _ = e.blob(level);
                });
            });
            if let Err(e) = spawned {
                warn!("could not start the bundle compression thread: {e}");
            }
        }
        rows
    }

    pub fn level(&self, cvars: &cvar::Registry) -> u32 {
        Self::compress_level(cvars)
    }

    fn lookup(&self, hash: &Hash) -> Option<Arc<Entry>> {
        self.store.lock().get(hash).cloned()
    }

    fn adopt(&self, path: &str, hash: &Hash, vfs: &vfs::Vfs) -> Option<Arc<Entry>> {
        let data = with_nul(vfs.read(path, vfs::PathId::Game)?);
        if sha(&data) != *hash {
            return None;
        }
        let e = Arc::new(Entry::new(path.to_string(), *hash, data));
        self.store.lock().insert(*hash, e.clone());
        Some(e)
    }
}

fn prepare(path: &str, raw: &[u8], level: u32) -> Vec<u8> {
    let plain = with_nul(raw.to_vec());
    if raw.len() <= RESCUE_THRESHOLD {
        return plain;
    }
    let fits = |d: &[u8]| gmod::lzma_compress(d, level).is_some_and(|c| c.len() + gmod::HASH_LEN <= gmod::STOCK_MAX_BLOB);
    if fits(&plain) {
        return plain;
    }
    if let Ok(t) = std::str::from_utf8(raw) {
        if let Some(m) = glua::minify::minify_checked(t, glua::minify::Level::Strip, 0) {
            if !m.trim().is_empty() {
                let d = with_nul(m.into_bytes());
                if fits(&d) {
                    info!("clientside Lua file {path} exceeds the 64 KB datapack limit, sending it with comments and whitespace removed");
                    return d;
                }
            }
        }
    }
    warn!("clientside Lua file {path} is larger than the 64 KB compressed datapack limit; clients will not receive it");
    plain
}

pub fn addon_chunk(vfs: &vfs::Vfs, path: &str) -> Option<String> {
    let (mount, rel) = vfs.locate(path, vfs::PathId::Game)?;
    if mount.tag != vfs::Tag::Addon || !matches!(mount.source, vfs::Source::Dir(_)) || mount.name.contains(':') {
        return None;
    }
    Some(format!("addons/{}/{}", mount.name, rel.replace('\\', "/")).to_ascii_lowercase())
}

pub fn is_custom(vfs: &vfs::Vfs, path: &str) -> bool {
    let Some((mount, _)) = vfs.locate(path, vfs::PathId::Game) else { return false };
    match mount.tag {
        vfs::Tag::Addon | vfs::Tag::Download => true,
        vfs::Tag::Base => {
            let p = path.replace('\\', "/").to_ascii_lowercase();
            match p.strip_prefix("gamemodes/") {
                Some(rest) => rest.split('/').next().is_some_and(|gm| !STOCK_GAMEMODES.contains(&gm)),
                None => false,
            }
        }
        _ => false,
    }
}

impl Server {
    pub fn luasend_signon(&mut self, slot: usize, state: u8) {
        let Some(epoch) = self.clients.get(slot).and_then(|c| c.as_ref()).map(|c| c.connected_at) else { return };
        let Some(s) = self.luasend.sync_slot(slot, epoch) else { return };
        if state == SIGNON_CONNECTED {
            s.allowance = s.allowance.saturating_add(1).min(4);
        }
        if state >= SIGNON_PRESPAWN {
            if let Some(f) = s.saved_frags.take() {
                if let Some(c) = self.clients[slot].as_mut() {
                    c.chan.max_fragments_per_packet = f;
                }
            }
        }
    }

    pub fn luasend_request(&mut self, slot: usize, b: &Bits) {
        let Some((epoch, name, nopack)) = self.clients.get(slot).and_then(|c| c.as_ref()).map(|c| (c.connected_at, c.name.clone(), c.nopack)) else { return };
        let level = self.luasend.level(&self.cvars);
        let Some(s) = self.luasend.sync_slot(slot, epoch) else { return };
        let mut indices = match gmod::decode_file_request(b) {
            Ok(v) => v,
            Err(e) => {
                debug!("{name}: bad Lua file request: {e}");
                return;
            }
        };
        if s.allowance > 0 {
            s.allowance -= 1;
        } else {
            indices.retain(|i| !s.served.contains(i));
            if indices.is_empty() {
                warn!("{name}: ignoring repeated Lua file request");
                return;
            }
        }
        let wanted: Vec<(u16, String, Option<Hash>)> = {
            let g = self.game.lock();
            let main = g.tables.tables.get(TABLE_CLIENT_LUA_FILES);
            let Some(t) = (if nopack { g.lua_plain.as_ref().or(main) } else { main }) else { return };
            if indices.len() > t.len() {
                warn!("{name}: Lua file request for {} files but the table has {}", indices.len(), t.len());
                return;
            }
            let set: BTreeSet<u16> = indices.into_iter().filter(|&i| i != 0 && (i as usize) < t.len()).collect();
            set.into_iter()
                .map(|i| {
                    let e = &t.entries[i as usize];
                    let h = e.userdata.as_ref().filter(|u| u.len() >= gmod::HASH_LEN).map(|u| u[..gmod::HASH_LEN].try_into().unwrap());
                    (i, e.string.clone(), h)
                })
                .collect()
        };
        if wanted.is_empty() {
            debug!("{name}: Lua cache is up to date");
            return;
        }
        let t0 = Instant::now();
        let entries: Vec<(u16, Option<Arc<Entry>>)> = wanted
            .iter()
            .map(|(i, path, h)| (*i, h.as_ref().and_then(|h| self.luasend.lookup(h).or_else(|| self.luasend.adopt(path, h, &self.vfs)))))
            .collect();
        let blobs: Vec<(u16, String, Option<Arc<Vec<u8>>>)> = entries
            .par_iter()
            .map(|(i, e)| match e {
                Some(e) => (*i, e.path.clone(), e.blob(level)),
                None => (*i, String::new(), None),
            })
            .collect();
        if let Some(s) = self.luasend.sync_slot(slot, epoch) {
            s.served.extend(blobs.iter().filter(|(_, _, b)| b.is_some()).map(|(i, _, _)| *i));
        }
        let mut msgs = Vec::with_capacity(blobs.len());
        let mut bytes = 0usize;
        for ((i, path, blob), (_, wpath, _)) in blobs.iter().zip(wanted.iter()) {
            match blob {
                Some(b) if b.len() <= gmod::STOCK_MAX_BLOB => {
                    bytes += b.len() + 3;
                    msgs.push(Msg::GModServerToClient(gmod::encode_file(*i, b)));
                }
                Some(b) => warn!("refusing to send {path} to {name}: {} bytes compressed (64 KB max)", b.len()),
                None => warn!("{name} requested {wpath} (#{i}) which is not available"),
            }
        }
        self.luasend.stats.sent_bytes += bytes;
        let frags = self.cvars.int("sv_lua_send_fragments").clamp(0, netchan::MAX_FRAGMENTS_PER_CHUNK as i32) as u32;
        let s = self.luasend.sync_slot(slot, epoch).unwrap();
        let Some(c) = self.clients[slot].as_mut() else { return };
        if frags > 0 && s.saved_frags.is_none() {
            s.saved_frags = Some(c.chan.max_fragments_per_packet);
            c.chan.max_fragments_per_packet = frags;
        }
        c.queue_reliable(&msgs);
        info!("{name}: sending {} clientside Lua files ({:.1} KB) in {:?}", msgs.len(), bytes as f64 / 1024.0, t0.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_matches_stock_layout() {
        let data = with_nul(b"print('hi')\n".to_vec());
        let hash = sha(&data);
        let blob = build_blob(&hash, &data, 5).unwrap();
        assert_eq!(&blob[..32], &hash);
        assert_eq!(blob[32], 0x5d);
        assert_eq!(&blob[33..37], &0x10000u32.to_le_bytes());
        assert_eq!(u64::from_le_bytes(blob[37..45].try_into().unwrap()), data.len() as u64);
        assert_eq!(gmod::lzma_decompress(&blob[32..], 1 << 20).unwrap(), data);
    }

    #[test]
    fn prepare_preserves_small_files() {
        let src = b"-- Addon comment\nlocal value = 42\nreturn value\n";
        assert_eq!(prepare("addons/x/lua/a.lua", src, 5), with_nul(src.to_vec()));
    }

    #[test]
    #[ignore]
    fn corpus_sizes() {
        let Ok(root) = std::env::var("GLUA_CORPUS") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().and_then(|x| x.to_str()) == Some("lua") {
                    files.push(p);
                }
            }
        }
        let sizes: Vec<[usize; 4]> = files
            .par_iter()
            .filter_map(|p| {
                let raw = std::fs::read(p).ok()?;
                let prepared = prepare(&p.to_string_lossy(), &raw, 9);
                let plain = with_nul(raw);
                let blob_size = |data: &[u8]| gmod::lzma_compress(data, 9).map(|d| d.len() + gmod::HASH_LEN);
                Some([plain.len(), prepared.len(), blob_size(&plain)?, blob_size(&prepared)?])
            })
            .collect();
        let mut totals = [0usize; 4];
        for s in &sizes {
            for (total, size) in totals.iter_mut().zip(s) {
                *total += size;
            }
        }
        let [plain, prepared, plain_blob, prepared_blob] = totals;
        println!("files {} plain {plain} prepared {prepared} | blob plain {plain_blob} prepared {prepared_blob}", sizes.len());
    }
}
