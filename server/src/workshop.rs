use crate::server::Server;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use steam::{Event, GameServer, UgcDetails};
use tracing::{info, warn};

const DEPOT: u32 = steam::APP_ID;
const QUERY_TIMEOUT: Duration = Duration::from_secs(30);
const LOGON_TIMEOUT: Duration = Duration::from_secs(30);
const STALL_TIMEOUT: Duration = Duration::from_secs(180);

static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
static UGC_READY: Mutex<Option<(usize, PathBuf)>> = Mutex::new(None);

pub fn register(cvars: &cvar::Registry) {
    cvars.register("host_workshop_collection", "", 0, "Set to a Steam Workshop Collection ID, and the dedicated server will download Workshop items from given collection on start up.");
    cvars.register("host_workshop_autoupdate", "1", 0, "If set to above 0, will auto update addons from host_workshop_collection on server start.");
}

pub fn push_event(ev: Event) {
    EVENTS.lock().unwrap_or_else(|e| e.into_inner()).push(ev);
}

fn take_events() -> Vec<Event> {
    std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|e| e.into_inner()))
}

pub fn steam_cache_dir(srv: &Server) -> PathBuf {
    let game = std::path::absolute(&srv.cfg.game_dir).unwrap_or_else(|_| srv.cfg.game_dir.clone());
    game.parent().map(|p| p.join("steam_cache")).unwrap_or_else(|| game.join("steam_cache"))
}

fn cache_dir(srv: &Server) -> PathBuf {
    srv.cfg.game_dir.join("cache").join("workshop")
}

fn pump(srv: &mut Server) -> Vec<Event> {
    crate::steam::frame(srv);
    std::thread::sleep(Duration::from_millis(10));
    take_events()
}

fn ugc(srv: &mut Server) -> Option<std::sync::Arc<GameServer>> {
    if srv.cfg.no_workshop {
        return None;
    }
    crate::steam::init_now(srv);
    crate::steam::game_server()?;
    let t = Instant::now();
    if !crate::steam::logged_on() {
        info!("Workshop: waiting for the Steam logon...");
    }
    while !crate::steam::logged_on() && t.elapsed() < LOGON_TIMEOUT {
        pump(srv);
    }
    if !crate::steam::logged_on() {
        warn!("Workshop: not logged on to Steam after {:?}, using already downloaded content only", LOGON_TIMEOUT);
        return None;
    }
    let gs = crate::steam::game_server()?;
    if !gs.has_ugc() {
        warn!("Workshop: SteamGameServerUGC interface unavailable");
        return None;
    }
    let root = steam_cache_dir(srv);
    let mut ready = UGC_READY.lock().unwrap_or_else(|e| e.into_inner());
    let key = (std::sync::Arc::as_ptr(&gs) as usize, root.clone());
    if ready.as_ref() != Some(&key) {
        let _ = std::fs::create_dir_all(&root);
        if !gs.ugc_init_workshop(DEPOT, &root) {
            warn!("Workshop: BInitWorkshopForGameServer({DEPOT}, {}) failed", root.display());
            return None;
        }
        info!("Workshop: content folder {}", root.display());
        *ready = Some(key);
    }
    drop(ready);
    Some(gs)
}

fn query(srv: &mut Server, gs: &GameServer, ids: &[u64]) -> Vec<UgcDetails> {
    let mut out = Vec::new();
    for chunk in ids.chunks(50) {
        let Some((handle, call)) = gs.ugc_query_details(chunk) else {
            warn!("Workshop: could not send the item details query");
            continue;
        };
        let t = Instant::now();
        let mut done = None;
        while done.is_none() && t.elapsed() < QUERY_TIMEOUT {
            for ev in pump(srv) {
                match ev {
                    Event::CallResult { call: c, callback, failed, data } if c == call && callback == steam::CB_UGC_QUERY_COMPLETED => {
                        done = Some(if failed { None } else { steam::QueryCompleted::parse(&data) });
                    }
                    other => push_back(other),
                }
            }
        }
        match done.flatten() {
            Some(q) if q.result == 1 => {
                for i in 0..q.returned {
                    if let Some(d) = gs.ugc_query_result(handle, i) {
                        out.push(d);
                    }
                }
            }
            Some(q) => warn!("Workshop: details query failed ({})", steam::eresult_name(q.result)),
            None => warn!("Workshop: details query timed out or failed"),
        }
        gs.ugc_release_query(handle);
    }
    out
}

fn push_back(ev: Event) {
    if matches!(ev, Event::DownloadItemResult { .. } | Event::ItemInstalled { .. }) {
        push_event(ev);
    }
}

fn resolve(srv: &mut Server, gs: &GameServer, root_ids: &[u64]) -> Option<Vec<(u64, String)>> {
    let mut items: Vec<(u64, String)> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    let mut queue: VecDeque<u64> = root_ids.iter().copied().collect();
    let mut any = false;
    while !queue.is_empty() {
        let batch: Vec<u64> = queue.drain(..).filter(|id| seen.insert(*id)).collect();
        if batch.is_empty() {
            break;
        }
        let details = query(srv, gs, &batch);
        any |= !details.is_empty();
        let by_id: HashMap<u64, UgcDetails> = details.into_iter().map(|d| (d.file_id, d)).collect();
        for id in batch {
            match by_id.get(&id) {
                Some(d) if d.result != 1 => warn!("Workshop: item {id} unavailable ({})", steam::eresult_name(d.result)),
                Some(d) if d.file_type == steam::WORKSHOP_FILE_TYPE_COLLECTION => {
                    info!("Workshop: collection {id} \"{}\" with {} items", d.title, d.children.len());
                    queue.extend(d.children.iter().copied());
                }
                Some(d) => {
                    if d.banned {
                        warn!("Workshop: item {id} \"{}\" is banned", d.title);
                    }
                    items.push((id, d.title.clone()));
                }
                None => items.push((id, String::new())),
            }
        }
    }
    any.then_some(items)
}

fn collection_cache_file(srv: &Server, id: u64) -> PathBuf {
    steam_cache_dir(srv).join(format!("lemni_collection_{id}.txt"))
}

fn load_cached_collection(srv: &Server, id: u64) -> Vec<(u64, String)> {
    std::fs::read_to_string(collection_cache_file(srv, id))
        .map(|s| {
            s.lines()
                .filter_map(|l| {
                    let (a, b) = l.split_once('\t').unwrap_or((l, ""));
                    a.trim().parse().ok().map(|n| (n, b.to_string()))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_cached_collection(srv: &Server, id: u64, items: &[(u64, String)]) {
    let path = collection_cache_file(srv, id);
    let _ = std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")));
    let text: String = items.iter().map(|(i, t)| format!("{i}\t{}\n", t.replace(['\t', '\n', '\r'], " "))).collect();
    let _ = std::fs::write(path, text);
}

fn download(srv: &mut Server, gs: &GameServer, items: &[(u64, String)], update: bool) {
    let mut pending: HashMap<u64, String> = HashMap::new();
    for (id, title) in items {
        let st = gs.ugc_item_state(*id);
        let installed = st & steam::ITEM_STATE_INSTALLED != 0;
        let stale = st & steam::ITEM_STATE_NEEDS_UPDATE != 0;
        if installed && (!stale || !update) {
            continue;
        }
        if gs.ugc_download_item(*id, true) {
            info!("Workshop: downloading {id} \"{title}\"{}", if installed { " (update)" } else { "" });
            pending.insert(*id, title.clone());
        } else {
            warn!("Workshop: DownloadItem({id}) refused");
        }
    }
    if pending.is_empty() {
        return;
    }
    let total = pending.len();
    let mut last_progress = Instant::now();
    let mut last_bytes = 0u64;
    let mut last_log = Instant::now();
    while !pending.is_empty() {
        for ev in pump(srv) {
            if let Event::DownloadItemResult { app_id, file_id, result } = ev {
                if app_id != DEPOT {
                    continue;
                }
                if let Some(title) = pending.remove(&file_id) {
                    if result == 1 {
                        info!("Workshop: finished {file_id} \"{title}\" ({}/{total})", total - pending.len());
                    } else {
                        warn!("Workshop: download of {file_id} \"{title}\" failed ({})", steam::eresult_name(result));
                    }
                }
            }
        }
        let ids: Vec<u64> = pending.keys().copied().collect();
        for id in ids {
            let st = gs.ugc_item_state(id);
            if st & steam::ITEM_STATE_INSTALLED != 0 && st & (steam::ITEM_STATE_DOWNLOADING | steam::ITEM_STATE_DOWNLOAD_PENDING | steam::ITEM_STATE_NEEDS_UPDATE) == 0 {
                if let Some(title) = pending.remove(&id) {
                    info!("Workshop: finished {id} \"{title}\" ({}/{total})", total - pending.len());
                }
            }
        }
        let bytes: u64 = pending.keys().filter_map(|id| gs.ugc_download_info(*id)).map(|(d, _)| d).sum();
        if bytes != last_bytes {
            last_bytes = bytes;
            last_progress = Instant::now();
        }
        if last_log.elapsed() >= Duration::from_secs(5) && !pending.is_empty() {
            last_log = Instant::now();
            let (d, t) = pending.keys().filter_map(|id| gs.ugc_download_info(*id)).fold((0u64, 0u64), |a, b| (a.0 + b.0, a.1 + b.1));
            info!("Workshop: {} items left, {:.1}/{:.1} MB", pending.len(), d as f64 / 1048576.0, t as f64 / 1048576.0);
        }
        if last_progress.elapsed() > STALL_TIMEOUT {
            warn!("Workshop: no download progress for {:?}, giving up on {} items", STALL_TIMEOUT, pending.len());
            break;
        }
    }
}

fn find_content(folder: &Path) -> Option<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    files.sort();
    let ext = |p: &Path, e: &str| p.extension().is_some_and(|x| x.eq_ignore_ascii_case(e));
    files.iter().find(|p| ext(p, "gma")).or_else(|| files.iter().find(|p| ext(p, "bin"))).cloned()
}

fn decompress_legacy(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::io::Read;
    let data = std::fs::read(src)?;
    if data.starts_with(b"GMAD") {
        return std::fs::write(dst, &data);
    }
    let mut r = lzma_rust2::LzmaReader::new_mem_limit(&data[..], u32::MAX, None).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
    let mut out = Vec::new();
    r.read_to_end(&mut out)?;
    if !out.starts_with(b"GMAD") {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "decompressed data is not a GMA"));
    }
    if let Some(p) = dst.parent() {
        std::fs::create_dir_all(p)?;
    }
    let tmp = dst.with_extension("tmp");
    std::fs::write(&tmp, &out)?;
    std::fs::rename(&tmp, dst)
}

fn gma_for(srv: &Server, id: u64, folder: &Path) -> Option<PathBuf> {
    let f = find_content(folder)?;
    if f.extension().is_some_and(|x| x.eq_ignore_ascii_case("gma")) {
        return Some(f);
    }
    let dst = cache_dir(srv).join(format!("{id}.gma"));
    let fresh = |a: &Path, b: &Path| match (std::fs::metadata(a).and_then(|m| m.modified()), std::fs::metadata(b).and_then(|m| m.modified())) {
        (Ok(x), Ok(y)) => y >= x,
        _ => false,
    };
    if dst.is_file() && fresh(&f, &dst) {
        return Some(dst);
    }
    match decompress_legacy(&f, &dst) {
        Ok(()) => Some(dst),
        Err(e) => {
            warn!("Workshop: could not extract legacy item {id} ({}): {e}", f.display());
            None
        }
    }
}

const CONTENT_DIRS: &[&str] = &["materials/", "models/", "sound/", "resource/", "particles/", "maps/", "scenes/"];

fn has_client_content(gma: &Path) -> bool {
    match vfs::Gma::open(gma) {
        Ok(g) => g.order.iter().any(|n| {
            let l = n.to_ascii_lowercase();
            CONTENT_DIRS.iter().any(|d| l.starts_with(d))
        }),
        Err(_) => true,
    }
}

pub fn register_auto_downloads(srv: &Server) {
    if srv.cvars.int("lemni_workshop_auto_download") <= 0 || srv.auto_workshop.is_empty() {
        return;
    }
    let Some(rt) = &srv.lua else { return };
    let mut n = 0;
    for id in &srv.auto_workshop {
        if rt.add_workshop(&id.to_string()) {
            n += 1;
        }
    }
    if n > 0 {
        info!("Workshop: {n} mounted workshop addons with models, materials or sounds are sent to players automatically (lemni.ini workshop_auto_download)");
    }
}

fn mount(srv: &mut Server, gs: Option<&GameServer>, id: u64, title: &str) -> Option<String> {
    let folder = gs
        .and_then(|g| g.ugc_install_info(id))
        .map(|i| i.folder)
        .filter(|f| f.is_dir())
        .unwrap_or_else(|| steam_cache_dir(srv).join("content").join(DEPOT.to_string()).join(id.to_string()));
    if !folder.is_dir() {
        warn!("Workshop: {id} \"{title}\" is not installed");
        return None;
    }
    let Some(gma) = gma_for(srv, id, &folder) else {
        warn!("Workshop: no .gma found for {id} in {}", folder.display());
        return None;
    };
    match srv.vfs.mount_workshop_gma(&gma, id) {
        Ok(t) => {
            info!("Workshop: mounted {id} \"{t}\"");
            if has_client_content(&gma) && !srv.auto_workshop.contains(&id) {
                srv.auto_workshop.push(id);
            }
            Some(t)
        }
        Err(e) => {
            warn!("Workshop: failed to mount {} ({e})", gma.display());
            None
        }
    }
}

pub fn startup(srv: &mut Server) {
    let coll = srv.cvars.string("host_workshop_collection");
    let coll: u64 = coll.trim().parse().unwrap_or(0);
    if coll == 0 {
        return;
    }
    let t = Instant::now();
    info!("Workshop: preparing collection {coll}");
    let gs = ugc(srv);
    let mut items = Vec::new();
    if let Some(g) = gs.as_deref() {
        match resolve(srv, g, &[coll]) {
            Some(list) => {
                save_cached_collection(srv, coll, &list);
                items = list;
            }
            None => warn!("Workshop: could not fetch collection {coll} from Steam"),
        }
    }
    if items.is_empty() {
        items = load_cached_collection(srv, coll);
        if !items.is_empty() {
            info!("Workshop: using the cached item list of collection {coll} ({} items)", items.len());
        }
    }
    if let Some(g) = gs.as_deref() {
        let update = srv.cvars.int("host_workshop_autoupdate") > 0;
        download(srv, g, &items, update);
    }
    let mut mounted = 0;
    for (id, title) in &items {
        if mount(srv, gs.as_deref(), *id, title).is_some() {
            mounted += 1;
        }
    }
    *srv.gm_meta.lock() = None;
    info!("Workshop: {mounted}/{} items of collection {coll} mounted in {:?}", items.len(), t.elapsed());
}

pub fn host_map(srv: &mut Server, arg: &str) {
    let Ok(id) = arg.trim().parse::<u64>() else {
        warn!("host_workshop_map: invalid workshop id \"{arg}\"");
        return;
    };
    let gs = ugc(srv);
    let mut title = String::new();
    if let Some(g) = gs.as_deref() {
        if let Some(d) = query(srv, g, &[id]).into_iter().find(|d| d.file_id == id) {
            title = d.title.clone();
            if d.result != 1 {
                warn!("host_workshop_map: item {id} unavailable ({})", steam::eresult_name(d.result));
            }
        }
        download(srv, g, &[(id, title.clone())], true);
    }
    if mount(srv, gs.as_deref(), id, &title).is_none() {
        warn!("host_workshop_map: workshop map {id} could not be mounted");
        return;
    }
    let maps: Vec<String> = srv
        .vfs
        .mounts()
        .iter()
        .filter_map(|m| match &m.source {
            vfs::Source::Gma(g) if g.wsid == id => Some(g.order.clone()),
            _ => None,
        })
        .flatten()
        .filter_map(|f| f.strip_prefix("maps/").and_then(|r| r.strip_suffix(".bsp")).filter(|r| !r.contains('/')).map(str::to_string))
        .collect();
    let Some(map) = maps.first().cloned() else {
        warn!("host_workshop_map: workshop item {id} contains no map");
        return;
    };
    info!("host_workshop_map: {id} \"{title}\" -> {map}");
    srv.workshop_map = Some(id);
    srv.exec(&format!("map {map}"));
    srv.workshop_map = Some(id);
}
