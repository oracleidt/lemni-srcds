use crate::{ctx, lua_tostring, Runtime};
use mlua::{Function, Lua, MultiValue, Table, Value, Variadic};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use vfs::PathId;

#[derive(Debug, Clone)]
pub struct PhysPerformance {
    pub look_ahead_time_objects_vs_object: f32,
    pub look_ahead_time_objects_vs_world: f32,
    pub max_angular_velocity: f32,
    pub max_collision_checks_per_timestep: f32,
    pub max_collisions_per_object_per_timestep: f32,
    pub max_friction_mass: f32,
    pub max_velocity: f32,
    pub min_friction_mass: f32,
}

impl Default for PhysPerformance {
    fn default() -> Self {
        Self {
            look_ahead_time_objects_vs_object: 0.5,
            look_ahead_time_objects_vs_world: 1.0,
            max_angular_velocity: 7_272.728_515_625,
            max_collision_checks_per_timestep: 50000.0,
            max_collisions_per_object_per_timestep: 10.0,
            max_friction_mass: 2500.0,
            max_velocity: 4000.0,
            min_friction_mass: 10.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PhysEnv {
    pub gravity: [f32; 3],
    pub air_density: f32,
    pub performance: PhysPerformance,
    pub timescale: f32,
    pub paused: bool,
    pub last_simulation_time: f32,
    pub surface_data: Vec<String>,
    pub gravity_set: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PhysSim {
    pub gravity: [f32; 3],
    pub gravity_set: bool,
    pub air_density: f32,
    pub timescale: f32,
    pub paused: bool,
    pub max_velocity: f32,
    pub max_angular_velocity: f32,
    pub surface_data: usize,
}

impl Default for PhysEnv {
    fn default() -> Self {
        Self { gravity: [0.0, 0.0, -600.0], air_density: 2.0, performance: PhysPerformance::default(), timescale: 1.0, paused: false, last_simulation_time: 0.0, surface_data: Vec::new(), gravity_set: false }
    }
}

#[derive(Debug, Clone)]
pub struct CleanupRequest {
    pub dont_send_to_clients: bool,
    pub extra_filters: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum EventValue {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
}

pub struct ExtState {
    pub model_ok: HashMap<String, bool>,
    pub phy_solids: HashMap<String, i32>,
    pub downloads: Vec<String>,
    pub download_set: HashSet<String>,
    pub workshop: Vec<String>,
    pub particle_files: Vec<String>,
    pub particle_systems: Vec<String>,
    pub decals: Vec<(String, Vec<String>)>,
    pub game_events: HashSet<String>,
    pub physenv: PhysEnv,
    pub timescale: f64,
    pub map_change_count: u32,
    pub map_load_type: String,
    pub start_spot: Option<String>,
    pub global_states: HashMap<String, i32>,
    pub global_counters: HashMap<String, i32>,
    pub cleanup_requests: Vec<CleanupRequest>,
    pub net_events: Vec<(String, Vec<(String, String)>)>,
    pub mounted_gmas: Vec<String>,
    pub prediction_seed: i32,
    pub timer_cycle: Option<Instant>,
    pub public_ip: Option<String>,
    pub voice_last: HashMap<u32, f64>,
}

impl Default for ExtState {
    fn default() -> Self {
        Self {
            model_ok: HashMap::new(),
            phy_solids: HashMap::new(),
            downloads: Vec::new(),
            download_set: HashSet::new(),
            workshop: Vec::new(),
            particle_files: Vec::new(),
            particle_systems: Vec::new(),
            decals: Vec::new(),
            game_events: HashSet::new(),
            physenv: PhysEnv::default(),
            timescale: 1.0,
            map_change_count: 0,
            map_load_type: "newgame".into(),
            start_spot: None,
            voice_last: HashMap::new(),
            global_states: HashMap::new(),
            global_counters: HashMap::new(),
            cleanup_requests: Vec::new(),
            net_events: Vec::new(),
            mounted_gmas: Vec::new(),
            prediction_seed: -1,
            public_ip: None,
            timer_cycle: None,
        }
    }
}

impl ExtState {
    pub fn add_download(&mut self, path: &str) -> bool {
        let p = vfs::normalize(path);
        if p.is_empty() {
            return false;
        }
        if self.download_set.insert(p.clone()) {
            self.downloads.push(p);
            return true;
        }
        false
    }
}

impl Runtime {
    pub fn downloadables(&self) -> Vec<String> {
        self.shared.lock().ext.downloads.clone()
    }

    pub fn add_workshop(&self, id: &str) -> bool {
        let mut sh = self.shared.lock();
        let entry = format!("{id}.gma");
        if sh.ext.download_set.insert(entry.clone()) {
            sh.ext.downloads.push(entry);
        }
        if sh.ext.workshop.iter().any(|w| w == id) {
            return false;
        }
        sh.ext.workshop.push(id.to_string());
        true
    }

    pub fn workshop_downloads(&self) -> Vec<String> {
        self.shared.lock().ext.workshop.clone()
    }

    pub fn precached_particle_systems(&self) -> Vec<String> {
        self.shared.lock().ext.particle_systems.clone()
    }

    pub fn particle_manifests(&self) -> Vec<String> {
        self.shared.lock().ext.particle_files.clone()
    }

    pub fn decal_list(&self) -> Vec<(String, Vec<String>)> {
        self.shared.lock().ext.decals.clone()
    }

    pub fn physenv(&self) -> PhysEnv {
        self.shared.lock().ext.physenv.clone()
    }

    pub fn physenv_sim(&self) -> PhysSim {
        let mut sh = self.shared.lock();
        let p = &mut sh.ext.physenv;
        let out = PhysSim {
            gravity: p.gravity,
            gravity_set: p.gravity_set,
            air_density: p.air_density,
            timescale: p.timescale,
            paused: p.paused,
            max_velocity: p.performance.max_velocity,
            max_angular_velocity: p.performance.max_angular_velocity,
            surface_data: p.surface_data.len(),
        };
        p.gravity_set = false;
        out
    }

    pub fn physenv_surface_data(&self, from: usize) -> Vec<String> {
        self.shared.lock().ext.physenv.surface_data.get(from..).map(|s| s.to_vec()).unwrap_or_default()
    }

    pub fn physenv_sync(&self, gravity: [f32; 3], sim_time: f32) {
        let mut sh = self.shared.lock();
        sh.ext.physenv.gravity = gravity;
        sh.ext.physenv.last_simulation_time = sim_time;
    }

    pub fn game_timescale(&self) -> f64 {
        self.shared.lock().ext.timescale
    }

    pub fn set_prediction_seed(&self, seed: i32) {
        self.shared.lock().ext.prediction_seed = seed;
    }

    pub fn set_map_load_info(&self, load_type: &str, change_count: u32, start_spot: Option<&str>) {
        let mut sh = self.shared.lock();
        sh.ext.map_load_type = load_type.to_string();
        sh.ext.map_change_count = change_count;
        sh.ext.start_spot = start_spot.map(|s| s.to_string());
    }

    pub fn take_net_events(&self) -> Vec<(String, Vec<(String, String)>)> {
        std::mem::take(&mut self.shared.lock().ext.net_events)
    }

    pub fn take_cleanup_requests(&self) -> Vec<CleanupRequest> {
        std::mem::take(&mut self.shared.lock().ext.cleanup_requests)
    }

    pub fn game_event_listened(&self, name: &str) -> bool {
        self.shared.lock().ext.game_events.contains(&name.to_ascii_lowercase())
    }

    pub fn fire_game_event(&self, name: &str, fields: &[(&str, EventValue)]) {
        self.fire_game_event_ex(name, fields, true)
    }

    pub fn fire_game_event_ex(&self, name: &str, fields: &[(&str, EventValue)], broadcast: bool) {
        if broadcast {
            let kv: Vec<(String, String)> = fields
                .iter()
                .map(|(k, v)| {
                    let s = match v {
                        EventValue::Int(i) => i.to_string(),
                        EventValue::Float(f) => f.to_string(),
                        EventValue::Str(s) => s.clone(),
                        EventValue::Bool(b) => (*b as i32).to_string(),
                    };
                    (k.to_string(), s)
                })
                .collect();
            let mut sh = self.shared.lock();
            if sh.ext.net_events.len() < 4096 {
                sh.ext.net_events.push((name.to_string(), kv));
            }
        }
        if !self.game_event_listened(name) {
            return;
        }
        let lua = &self.lua;
        let t = match lua.create_table() {
            Ok(t) => t,
            Err(_) => return,
        };
        for (k, v) in fields {
            let r = match v {
                EventValue::Int(i) => t.set(*k, *i),
                EventValue::Float(f) => t.set(*k, *f),
                EventValue::Str(s) => t.set(*k, s.as_str()),
                EventValue::Bool(b) => t.set(*k, *b),
            };
            if r.is_err() {
                return;
            }
        }
        let hook: Option<Table> = lua.globals().get("hook").ok();
        let call: Option<Function> = hook.and_then(|h| h.get("Call").ok());
        if let Some(call) = call {
            if let Err(e) = call.call::<MultiValue>((name, Value::Nil, t)) {
                self.report_error(&e);
            }
        }
    }
}

struct CvarQueue(std::sync::Arc<parking_lot::Mutex<Vec<(String, String, String)>>>);
pub static CVQ_PENDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn flush_cvar_changes(lua: &Lua) {
    if !CVQ_PENDING.swap(false, std::sync::atomic::Ordering::AcqRel) {
        return;
    }
    let items: Vec<(String, String, String)> = match lua.app_data_ref::<CvarQueue>() {
        Some(q) => std::mem::take(&mut *q.0.lock()),
        None => return,
    };
    if items.is_empty() {
        return;
    }
    let f: Option<Function> = lua.globals().get::<Table>("cvars").ok().and_then(|t| t.get("OnConVarChanged").ok());
    let Some(f) = f else { return };
    for (n, o, v) in items {
        if let Err(e) = f.call::<()>((n, o, v)) {
            ctx(lua).report_error(&e);
        }
    }
}

fn get_or_create(lua: &Lua, name: &str) -> mlua::Result<Table> {
    let g = lua.globals();
    match g.raw_get::<Value>(name)? {
        Value::Table(t) => Ok(t),
        _ => {
            let t = lua.create_table()?;
            g.raw_set(name, t.clone())?;
            Ok(t)
        }
    }
}

fn base_dir(lua: &Lua) -> std::path::PathBuf {
    let c = ctx(lua);
    let d = c.shared.lock().data_dir.clone();
    d.parent().map(|p| p.to_path_buf()).unwrap_or(d)
}

fn add_file_with_companions(lua: &Lua, path: &str) {
    let c = ctx(lua);
    let mut sh = c.shared.lock();
    let p = vfs::normalize(path);
    if p.is_empty() {
        return;
    }
    let vfs = sh.vfs.clone();
    let lower = p.to_ascii_lowercase();
    let mut extra: Vec<String> = Vec::new();
    if let Some(stem) = lower.strip_suffix(".mdl").map(|_| &p[..p.len() - 4]) {
        for ext in [".vvd", ".ani", ".dx80.vtx", ".dx90.vtx", ".sw.vtx", ".phy", ".jpg"] {
            let f = format!("{stem}{ext}");
            if vfs.exists(&f, PathId::Game) {
                extra.push(f);
            }
        }
    } else if let Some(stem) = lower.strip_suffix(".vmt").map(|_| &p[..p.len() - 4]) {
        let f = format!("{stem}.vtf");
        if vfs.exists(&f, PathId::Game) {
            extra.push(f);
        }
    }
    if !vfs.exists(&p, PathId::Game) {
        drop(sh);
        c.print(&format!("Warning: resource.AddFile( \"{path}\" ) - File doesn't exist!\n"));
        return;
    }
    sh.ext.add_download(&p);
    for e in extra {
        sh.ext.add_download(&e);
    }
}

fn ip_string(lua: &Lua) -> String {
    let reg = ctx(lua).shared.lock().cvars.clone();
    let ip = reg.string("ip");
    let ip = ip.trim();
    if !ip.is_empty() && ip != "localhost" && ip.parse::<std::net::Ipv4Addr>().is_ok_and(|a| !a.is_unspecified()) {
        return ip.to_string();
    }
    let host = reg.string("hostip");
    if let Ok(n) = host.trim().parse::<i64>() {
        if n != 0 {
            let n = n as u32;
            return format!("{}.{}.{}.{}", n >> 24, (n >> 16) & 255, (n >> 8) & 255, n & 255);
        }
    }
    "0.0.0.0".into()
}

fn map_cycle(lua: &Lua) -> Vec<String> {
    let c = ctx(lua);
    let sh = c.shared.lock();
    let file = sh.cvars.string("mapcyclefile");
    let file = if file.trim().is_empty() { "mapcycle.txt".to_string() } else { file };
    let data = sh.vfs.read(&format!("cfg/{file}"), PathId::Game).or_else(|| sh.vfs.read(&file, PathId::Game));
    drop(sh);
    let Some(d) = data else { return Vec::new() };
    String::from_utf8_lossy(&d)
        .lines()
        .map(|l| l.split("//").next().unwrap_or("").trim().to_string())
        .filter(|l| !l.is_empty())
        .map(|l| l.split_whitespace().next().unwrap_or("").to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

fn next_map(lua: &Lua) -> String {
    let cur = ctx(lua).shared.lock().map.clone();
    let cycle = map_cycle(lua);
    if cycle.is_empty() {
        return cur;
    }
    match cycle.iter().position(|m| m.eq_ignore_ascii_case(&cur)) {
        Some(i) => cycle[(i + 1) % cycle.len()].clone(),
        None => cycle[0].clone(),
    }
}

fn kv_find<'a>(items: &'a [(String, crate::kv::KvValue)], key: &str) -> Option<&'a crate::kv::KvValue> {
    items.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v)
}

fn kv_str(items: &[(String, crate::kv::KvValue)], key: &str) -> Option<String> {
    match kv_find(items, key) {
        Some(crate::kv::KvValue::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

fn wsid_from_name(name: &str) -> u64 {
    let stem = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = stem.strip_suffix(".gma").unwrap_or(stem);
    let digits: String = stem.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
    digits.parse().unwrap_or(0)
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    {
        let reg = rt.shared.lock().cvars.clone();
        let defs: &[(&str, &str, &str)] = &[
            ("hostip", "0", "Host game server ip"),
            ("hostport", "27015", "Host game server port"),
            ("ip", "localhost", "Overrides IP for multihomed hosts"),
            ("skill", "1", "Game skill level (1-3)."),
            ("mapcyclefile", "mapcycle.txt", "Name of the .txt file used to cycle the maps on multiplayer servers"),
            ("gmod_language", "en", ""),
            ("host_timescale", "1.0", "Prescale the clock by this amount."),
            ("phys_timescale", "1", "Scale time for physics"),
            ("phys_pushscale", "1", ""),
        ];
        for (n, d, h) in defs {
            if !reg.exists(n) {
                reg.register(n, d, 0, h);
            }
        }
        let q = std::sync::Arc::new(parking_lot::Mutex::new(Vec::new()));
        let w = std::sync::Arc::downgrade(&q);
        reg.add_global_callback(std::sync::Arc::new(move |n: &str, o: &str, v: &str| {
            if let Some(q) = w.upgrade() {
                let mut g = q.lock();
                if g.len() < 8192 {
                    g.push((n.to_string(), o.to_string(), v.to_string()));
                }
                CVQ_PENDING.store(true, std::sync::atomic::Ordering::Release);
            }
        }));
        lua.set_app_data(CvarQueue(q));
    }

    let game = get_or_create(lua, "game")?;
    game.set("GetIPAddress", lua.create_function(|lua, ()| {
        let port = ctx(lua).shared.lock().cvars.string("hostport");
        let port = port.trim().parse::<u16>().unwrap_or(27015);
        let public = ctx(lua).shared.lock().ext.public_ip.clone();
        Ok(format!("{}:{}", public.unwrap_or_else(|| ip_string(lua)), port))
    })?)?;
    game.set("AddDecal", lua.create_function(|lua, (name, mats): (String, Value)| {
        let list: Vec<String> = match mats {
            Value::Table(t) => t.sequence_values::<String>().flatten().collect(),
            Value::Nil => Vec::new(),
            other => vec![lua_tostring(lua, &other)],
        };
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        if let Some(e) = sh.ext.decals.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(&name)) {
            e.1 = list;
        } else {
            sh.ext.decals.push((name, list));
        }
        Ok(())
    })?)?;
    game.set("AddParticles", lua.create_function(|lua, path: String| {
        let p = vfs::normalize(&path);
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        if !sh.ext.particle_files.iter().any(|x| x.eq_ignore_ascii_case(&p)) {
            sh.ext.particle_files.push(p);
        }
        Ok(())
    })?)?;
    game.set("GetSkillLevel", lua.create_function(|lua, ()| {
        let v = ctx(lua).shared.lock().cvars.int("skill");
        Ok(v.clamp(1, 3))
    })?)?;
    game.set("SetSkillLevel", lua.create_function(|lua, level: f64| {
        let v = (level as i32).clamp(1, 3);
        let reg = ctx(lua).shared.lock().cvars.clone();
        reg.set("skill", &v.to_string());
        flush_cvar_changes(lua);
        Ok(())
    })?)?;
    game.set("GetTimeScale", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.timescale))?)?;
    game.set("SetTimeScale", lua.create_function(|lua, s: f64| {
        ctx(lua).shared.lock().ext.timescale = s.max(0.0);
        Ok(())
    })?)?;
    game.set("GetGlobalState", lua.create_function(|lua, name: String| Ok(ctx(lua).shared.lock().ext.global_states.get(&name).copied().unwrap_or(2)))?)?;
    game.set("SetGlobalState", lua.create_function(|lua, (name, state): (String, f64)| {
        ctx(lua).shared.lock().ext.global_states.insert(name, state as i32);
        Ok(())
    })?)?;
    crate::ienv(&lua).set("__lemni_global_states", lua.create_function(|lua, ()| {
        let list: Vec<(String, i32)> = ctx(lua).shared.lock().ext.global_states.iter().map(|(k, v)| (k.clone(), *v)).collect();
        let t = lua.create_table()?;
        for (k, v) in list {
            t.set(k, v)?;
        }
        Ok(t)
    })?)?;
    game.set("GetGlobalCounter", lua.create_function(|lua, name: String| Ok(ctx(lua).shared.lock().ext.global_counters.get(&name).copied().unwrap_or(0)))?)?;
    game.set("SetGlobalCounter", lua.create_function(|lua, (name, v): (String, f64)| {
        ctx(lua).shared.lock().ext.global_counters.insert(name, v as i32);
        Ok(())
    })?)?;
    game.set("GetMapChangeCount", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.map_change_count))?)?;
    game.set("MapLoadType", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.map_load_type.clone()))?)?;
    game.set("StartSpot", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.start_spot.clone().unwrap_or_default()))?)?;
    game.set("GetMapNext", lua.create_function(|lua, ()| Ok(next_map(lua)))?)?;
    game.set("LoadNextMap", lua.create_function(|lua, ()| {
        let m = next_map(lua);
        if !m.is_empty() {
            ctx(lua).shared.lock().console_queue.push(format!("changelevel {m}"));
        }
        Ok(())
    })?)?;
    game.set("GetMapVersion", lua.create_function(|lua, ()| {
        let c = ctx(lua);
        let sh = c.shared.lock();
        if sh.map.is_empty() {
            return Ok((0, 0));
        }
        let d = sh.vfs.read(&format!("maps/{}.bsp", sh.map), PathId::Game);
        let rd = |d: &Vec<u8>, o: usize| d.get(o..o + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        let rev = d.as_ref().and_then(|d| rd(d, 1032)).unwrap_or(0);
        let ver = d.as_ref().and_then(|d| rd(d, 4)).unwrap_or(0);
        Ok((rev, ver))
    })?)?;
    game.set("RemoveRagdolls", lua.create_function(|_, ()| Ok(()))?)?;
    game.set("KickID", lua.create_function(|lua, (id, reason): (Value, Option<String>)| {
        let id = lua_tostring(lua, &id);
        let line = format!("\u{1}kickid\u{1}{id}\u{1}{}", reason.unwrap_or_default());
        ctx(lua).shared.lock().console_queue.push(line);
        Ok(())
    })?)?;
    game.set("MountGMA", lua.create_function(|lua, path: String| {
        let p = std::path::PathBuf::from(&path);
        let real = if p.is_absolute() { p } else { base_dir(lua).join(vfs::normalize(&path)) };
        if !real.is_file() {
            return Ok((false, Value::Nil));
        }
        let c = ctx(lua);
        let vfs = c.shared.lock().vfs.clone();
        let name = real.display().to_string();
        if !vfs.mounts().iter().any(|m| m.name == name) && vfs.mount_gma(vfs::Tag::Workshop, &real).is_err() {
            return Ok((false, Value::Nil));
        }
        let files: Vec<String> = vfs
            .mounts()
            .iter()
            .find(|m| m.name == name)
            .map(|m| match &m.source {
                vfs::Source::Gma(g) => g.order.clone(),
                _ => Vec::new(),
            })
            .unwrap_or_default();
        c.shared.lock().ext.mounted_gmas.push(name);
        Ok((true, Value::Table(lua.create_sequence_from(files)?)))
    })?)?;
    crate::ienv(&lua).set("__lemni_netevent", lua.create_function(|lua, (name, t): (String, Option<Table>)| {
        let mut kv = Vec::new();
        if let Some(t) = t {
            for (k, v) in t.pairs::<String, Value>().flatten() {
                let s = match v {
                    Value::Boolean(b) => if b { "1".to_string() } else { "0".to_string() },
                    Value::Integer(i) => i.to_string(),
                    Value::Number(n) => n.to_string(),
                    Value::String(s) => s.to_string_lossy(),
                    _ => continue,
                };
                kv.push((k, s));
            }
        }
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        if sh.ext.net_events.len() < 4096 {
            sh.ext.net_events.push((name, kv));
        }
        Ok(())
    })?)?;
    game.set("CleanUpMap", lua.create_function(|lua, (dont_send, filters, callback): (Option<bool>, Option<Table>, Option<Function>)| {
        let g = lua.globals();
        let filters_v: Vec<String> = filters.as_ref().map(|t| t.clone().sequence_values::<String>().flatten().collect()).unwrap_or_default();
        let hook: Option<Table> = g.get("hook").ok();
        let run: Option<Function> = hook.and_then(|h| h.get("Run").ok());
        if let Some(r) = &run {
            r.call::<()>("PreCleanupMap")?;
        }
        let handler: Option<Function> = crate::ienv(lua).get("__lemni_cleanup_map").ok();
        match handler {
            Some(h) => {
                h.call::<()>((dont_send.unwrap_or(false), filters.clone()))?;
            }
            None => {
                ctx(lua).shared.lock().ext.cleanup_requests.push(CleanupRequest { dont_send_to_clients: dont_send.unwrap_or(false), extra_filters: filters_v });
            }
        }
        if let Some(r) = &run {
            r.call::<()>("PostCleanupMap")?;
        }
        if let Some(cb) = callback {
            cb.call::<()>(())?;
        }
        Ok(())
    })?)?;

    let res = get_or_create(lua, "resource")?;
    res.set("AddFile", lua.create_function(|lua, path: String| {
        add_file_with_companions(lua, &path);
        Ok(())
    })?)?;
    res.set("AddSingleFile", lua.create_function(|lua, path: String| {
        let c = ctx(lua);
        let p = vfs::normalize(&path);
        let exists = !p.is_empty() && c.shared.lock().vfs.exists(&p, PathId::Game);
        if !exists {
            c.print(&format!("Warning: resource.AddSingleFile( \"{path}\" ) - File doesn't exist!
"));
            return Ok(());
        }
        c.shared.lock().ext.add_download(&path);
        Ok(())
    })?)?;
    res.set("AddWorkshop", lua.create_function(|lua, id: Value| {
        let s = lua_tostring(lua, &id);
        if s.len() <= 2 {
            let f: Option<Function> = lua.globals().get("ErrorNoHalt").ok();
            if let Some(f) = f {
                f.call::<()>("Invalid input to resource.AddWorkshop\n")?;
            }
            return Ok(());
        }
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        let entry = format!("{s}.gma");
        if sh.ext.download_set.insert(entry.clone()) {
            sh.ext.downloads.push(entry);
        }
        if !sh.ext.workshop.contains(&s) {
            sh.ext.workshop.push(s);
        }
        Ok(())
    })?)?;

    lua.globals().set("PrecacheParticleSystem", lua.create_function(|lua, name: String| {
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        if !sh.ext.particle_systems.iter().any(|x| x == &name) {
            sh.ext.particle_systems.push(name);
        }
        Ok(())
    })?)?;

    let ge = get_or_create(lua, "gameevent")?;
    ge.set("Listen", lua.create_function(|lua, name: String| {
        ctx(lua).shared.lock().ext.game_events.insert(name.to_ascii_lowercase());
        Ok(())
    })?)?;

    let sys = get_or_create(lua, "system")?;
    sys.set("IsWindows", lua.create_function(|_, ()| Ok(cfg!(windows)))?)?;
    sys.set("IsLinux", lua.create_function(|_, ()| Ok(cfg!(target_os = "linux")))?)?;
    sys.set("IsOSX", lua.create_function(|_, ()| Ok(cfg!(target_os = "macos")))?)?;
    for name in ["AppTime", "BatteryPower", "GetCountry", "HasFocus", "SteamTime", "UpTime"] {
        sys.set(name, lua.create_function(|_, ()| Ok(()))?)?;
    }

    let engine = get_or_create(lua, "engine")?;
    engine.set("GetGamemodes", lua.create_function(|lua, ()| {
        let c = ctx(lua);
        let vfs = c.shared.lock().vfs.clone();
        let (_, dirs) = vfs.find("gamemodes/*", PathId::Game);
        let out = lua.create_table()?;
        let mut n = 0;
        for d in dirs {
            let Some(data) = vfs.read(&format!("gamemodes/{d}/{d}.txt"), PathId::Game) else { continue };
            let text = String::from_utf8_lossy(&data);
            let items = match crate::kv::parse(&text, false) {
                Some((_, crate::kv::KvValue::Block(b))) => b,
                _ => Vec::new(),
            };
            let t = lua.create_table()?;
            t.set("name", d.as_str())?;
            t.set("title", kv_str(&items, "title").unwrap_or_else(|| d.clone()))?;
            t.set("maps", kv_str(&items, "maps").unwrap_or_default())?;
            t.set("menusystem", kv_str(&items, "menusystem").map(|s| s.trim() == "1").unwrap_or(false))?;
            t.set("workshopid", kv_str(&items, "workshopid").unwrap_or_default())?;
            n += 1;
            out.raw_set(n, t)?;
        }
        Ok(out)
    })?)?;
    engine.set("GetAddons", lua.create_function(|lua, ()| {
        let c = ctx(lua);
        let vfs = c.shared.lock().vfs.clone();
        let out = lua.create_table()?;
        let mut n = 0;
        for m in vfs.mounts().iter() {
            if m.tag != vfs::Tag::Workshop {
                continue;
            }
            let vfs::Source::Gma(g) = &m.source else { continue };
            let meta = std::fs::metadata(&g.path).ok();
            let mtime = meta.as_ref().and_then(|x| x.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(g.timestamp);
            let fname = g.path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            let wsid = if g.wsid != 0 { g.wsid } else { wsid_from_name(&fname) };
            let t = lua.create_table()?;
            t.set("downloaded", true)?;
            t.set("models", g.files.keys().filter(|k| k.ends_with(".mdl")).count())?;
            t.set("title", g.name.as_str())?;
            t.set("file", format!("addons/{fname}"))?;
            t.set("mounted", true)?;
            t.set("wsid", wsid.to_string())?;
            t.set("size", meta.map(|x| x.len()).unwrap_or(0))?;
            t.set("updated", mtime)?;
            t.set("timeadded", mtime)?;
            t.set("tags", "")?;
            n += 1;
            out.raw_set(n, t)?;
        }
        Ok(out)
    })?)?;
    engine.set("GetGames", lua.create_function(|lua, ()| {
        let games: &[(u32, &str, &str)] = &[
            (220, "Half-Life 2 & Episodes", "hl2"),
            (240, "Counter-Strike: Source", "cstrike"),
            (440, "Team Fortress 2", "tf"),
            (300, "Day of Defeat: Source", "dod"),
            (320, "Half-Life 2: Deathmatch", "hl2mp"),
            (280, "Half-Life: Source", "hl1"),
            (360, "Half-Life Deathmatch: Source", "hl1mp"),
            (22208, "Zeno Clash (Model Pack)", "zeno_clash"),
            (400, "Portal", "portal"),
            (17530, "D.I.P.R.I.P.", "diprip"),
            (17500, "Zombie Panic! Source", "zps"),
            (17570, "Pirates, Vikings and Knights II", "pvkii"),
            (17580, "Dystopia", "dystopia"),
            (17700, "Insurgency (Source Mod)", "insurgency"),
            (222880, "Insurgency (Standalone)", "insurgency"),
            (17510, "Age of Chivalry", "ageofchivalry"),
            (550, "Left 4 Dead 2", "left4dead2"),
            (500, "Left 4 Dead", "left4dead"),
            (620, "Portal 2", "portal2"),
            (630, "Alien Swarm", "swarm"),
            (17710, "Nuclear Dawn", "nucleardawn"),
            (70000, "Dino D-Day", "dinodday"),
            (4465480, "Counter-Strike: GO", "csgo"),
            (225600, "Blade Symphony", "berimbau"),
            (251110, "INFRA", "infra"),
            (265630, "Fistful of Frags", "fof"),
            (221910, "The Stanley Parable", "thestanleyparable"),
            (1224600, "G String Game", "gstringv2"),
            (1786950, "Klaus Veen's Treason", "treason"),
            (1012110, "Military Conflict: Vietnam", "vietnam"),
            (362890, "Black Mesa", "bms"),
        ];
        let base = ctx(lua).shared.lock().data_dir.parent().map(|p| p.to_path_buf());
        let enabled = base.map(|b| vfs::enabled_depots(&b)).unwrap_or_default();
        let mut order: Vec<&(u32, &str, &str)> = games.iter().filter(|g| enabled.iter().any(|e| e == g.2) && g.0 != 222880).collect();
        order.extend(games.iter().filter(|g| !(enabled.iter().any(|e| e == g.2) && g.0 != 222880)));
        let out = lua.create_table()?;
        for (i, (depot, title, folder)) in order.into_iter().enumerate() {
            let t = lua.create_table()?;
            let on = enabled.iter().any(|e| e == folder) && *depot != 222880;
            t.set("depot", *depot)?;
            t.set("title", *title)?;
            t.set("folder", *folder)?;
            t.set("owned", true)?;
            t.set("mounted", on)?;
            t.set("installed", true)?;
            out.raw_set(i + 1, t)?;
        }
        Ok(out)
    })?)?;

    let phys = get_or_create(lua, "physenv")?;
    phys.set("GetGravity", lua.create_function(|lua, ()| {
        let g = ctx(lua).shared.lock().ext.physenv.gravity;
        let v: Function = lua.globals().get("Vector")?;
        v.call::<Value>((g[0], g[1], g[2]))
    })?)?;
    phys.set("SetGravity", lua.create_function(|lua, v: Value| {
        if let Some((x, y, z)) = vec3(lua, &v) {
            let c = ctx(lua);
            let mut sh = c.shared.lock();
            sh.ext.physenv.gravity = [x, y, z];
            sh.ext.physenv.gravity_set = true;
        }
        Ok(())
    })?)?;
    phys.set("GetAirDensity", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.physenv.air_density))?)?;
    phys.set("SetAirDensity", lua.create_function(|lua, d: f32| {
        ctx(lua).shared.lock().ext.physenv.air_density = d;
        Ok(())
    })?)?;
    phys.set("GetPhysicsPaused", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.physenv.paused))?)?;
    phys.set("SetPhysicsPaused", lua.create_function(|lua, p: Option<bool>| {
        ctx(lua).shared.lock().ext.physenv.paused = p.unwrap_or(false);
        Ok(())
    })?)?;
    phys.set("GetTimeScale", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.physenv.timescale))?)?;
    phys.set("SetTimeScale", lua.create_function(|lua, s: f32| {
        ctx(lua).shared.lock().ext.physenv.timescale = s.max(0.0);
        Ok(())
    })?)?;
    phys.set("GetLastSimulationTime", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().ext.physenv.last_simulation_time))?)?;
    phys.set("AddSurfaceData", lua.create_function(|lua, s: Value| {
        if let Value::String(s) = s {
            ctx(lua).shared.lock().ext.physenv.surface_data.push(s.to_string_lossy().to_string());
        }
        Ok(())
    })?)?;
    phys.set("GetPerformanceSettings", lua.create_function(|lua, ()| {
        let p = ctx(lua).shared.lock().ext.physenv.performance.clone();
        let t = lua.create_table()?;
        t.set("LookAheadTimeObjectsVsObject", p.look_ahead_time_objects_vs_object)?;
        t.set("LookAheadTimeObjectsVsWorld", p.look_ahead_time_objects_vs_world)?;
        t.set("MaxAngularVelocity", p.max_angular_velocity)?;
        t.set("MaxCollisionChecksPerTimestep", p.max_collision_checks_per_timestep)?;
        t.set("MaxCollisionsPerObjectPerTimestep", p.max_collisions_per_object_per_timestep)?;
        t.set("MaxFrictionMass", p.max_friction_mass)?;
        t.set("MaxVelocity", p.max_velocity)?;
        t.set("MinFrictionMass", p.min_friction_mass)?;
        Ok(t)
    })?)?;
    phys.set("SetPerformanceSettings", lua.create_function(|lua, t: Table| {
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        let p = &mut sh.ext.physenv.performance;
        let get = |k: &str, cur: f32| -> f32 { t.get::<Option<f32>>(k).ok().flatten().unwrap_or(cur) };
        p.look_ahead_time_objects_vs_object = get("LookAheadTimeObjectsVsObject", p.look_ahead_time_objects_vs_object);
        p.look_ahead_time_objects_vs_world = get("LookAheadTimeObjectsVsWorld", p.look_ahead_time_objects_vs_world);
        p.max_angular_velocity = get("MaxAngularVelocity", p.max_angular_velocity);
        p.max_collision_checks_per_timestep = get("MaxCollisionChecksPerTimestep", p.max_collision_checks_per_timestep);
        p.max_collisions_per_object_per_timestep = get("MaxCollisionsPerObjectPerTimestep", p.max_collisions_per_object_per_timestep);
        p.max_friction_mass = get("MaxFrictionMass", p.max_friction_mass);
        p.max_velocity = get("MaxVelocity", p.max_velocity);
        p.min_friction_mass = get("MinFrictionMass", p.min_friction_mass);
        Ok(())
    })?)?;

    let g = lua.globals();
    g.set("IsConCommandBlocked", lua.create_function(|_, name: String| {
        let n = name.trim().to_ascii_lowercase();
        Ok(crate::STOCK_CC_BLOCKED.contains(&n.as_str()))
    })?)?;
    g.set("DebugInfo", lua.create_function(|lua, (_slot, msg): (Value, Value)| {
        let _ = lua_tostring(lua, &msg);
        Ok(())
    })?)?;

    let hammer = get_or_create(lua, "hammer")?;
    hammer.set("SendCommand", lua.create_function(|_, _cmd: Variadic<Value>| Ok("badcommand"))?)?;

    let steamworks = get_or_create(lua, "steamworks")?;
    steamworks.set("FileInfo", lua.create_function(|lua, (_id, cb): (Value, Option<Function>)| {
        if let Some(cb) = cb {
            let defer: Option<Function> = crate::ienv(&lua).get("__lemni_defer").ok();
            if let Some(d) = defer {
                d.call::<()>((cb, Value::Nil))?;
            }
        }
        Ok(())
    })?)?;
    steamworks.set("GetList", lua.create_function(|lua, args: Variadic<Value>| {
        let cb = args.iter().find_map(|v| if let Value::Function(f) = v { Some(f.clone()) } else { None });
        if let Some(cb) = cb {
            let defer: Option<Function> = crate::ienv(&lua).get("__lemni_defer").ok();
            if let Some(d) = defer {
                let t = lua.create_table()?;
                t.set("numresults", 0)?;
                t.set("totalresults", 0)?;
                t.set("results", lua.create_table()?)?;
                d.call::<()>((cb, t))?;
            }
        }
        Ok(())
    })?)?;
    Ok(())
}

fn vec3(lua: &Lua, v: &Value) -> Option<(f32, f32, f32)> {
    let f: Function = lua.load("return function(v) return v.x, v.y, v.z end").eval().ok()?;
    let (x, y, z): (Option<f32>, Option<f32>, Option<f32>) = f.call(v.clone()).ok()?;
    Some((x?, y?, z?))
}

