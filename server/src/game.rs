use gmod::engine::{EVal, Engine, EngineCmd, PlayerData};
use parking_lot::Mutex;
use sendtable::{NwValue, Value};
use std::collections::HashMap;
use std::sync::Arc;
use world::World;

pub const TABLE_MODELPRECACHE: usize = 1;
pub const TABLE_SOUNDPRECACHE: usize = 3;
pub const TABLE_INSTANCEBASELINE: usize = 5;
pub const TABLE_USERINFO: usize = 7;
pub const TABLE_NETWORKSTRING: usize = 16;
pub const TABLE_CLIENT_LUA_FILES: usize = 18;
pub const EHANDLE_INVALID: i64 = 0x7f_ffff;

pub struct PlayerSlot {
    pub data: PlayerData,
    pub convars: HashMap<String, String>,
    pub buttons: i64,
    pub mv: movement::MoveState,
    pub speeds: movement::PlayerSpeeds,
    pub last_cmd: i32,
    pub viewangles: [f32; 3],
    pub frags: i32,
    pub deaths: i32,
    pub viewmodels: [usize; 3],
    pub weapons: Vec<usize>,
    pub active: Option<usize>,
    pub hands: Option<usize>,
    pub pending_select: Option<u32>,
    pub ragdoll: Option<usize>,
    pub damage_accum: f32,
    pub armor: i32,
    pub vphys: crate::pvphys::VPhys,
    pub engine_bot: bool,
    pub vel_impulse: bool,
    pub last_ucmd: Option<proto::usercmd::UserCmd>,
    pub fixangle: bool,
}

impl PlayerSlot {
    pub fn new(data: PlayerData) -> Self {
        Self {
            data,
            convars: HashMap::new(),
            buttons: 0,
            mv: movement::MoveState::default(),
            vphys: crate::pvphys::VPhys::default(),
            speeds: movement::PlayerSpeeds::default(),
            last_cmd: 0,
            viewangles: [0.0; 3],
            frags: 0,
            deaths: 0,
            viewmodels: [0; 3],
            weapons: Vec::new(),
            active: None,
            hands: None,
            pending_select: None,
            ragdoll: None,
            damage_accum: 0.0,
            fixangle: false,
            engine_bot: false,
            vel_impulse: false,
            last_ucmd: None,
            armor: 0,
        }
    }
}

pub struct Game {
    pub tcache: parking_lot::Mutex<(u64, usize, usize, std::sync::Arc<Vec<(u32, u32, f32)>>)>,
    pub tgrid: parking_lot::Mutex<(u64, usize, Option<std::sync::Arc<crate::trace::TraceGrid>>)>,
    pub world: World,
    pub players: Vec<Option<PlayerSlot>>,
    pub outbox: Vec<EngineCmd>,
    pub classnames: rustc_hash::FxHashMap<usize, String>,
    pub netstr_pending: Vec<&'static str>,
    pub pending_created: Vec<usize>,
    pub brush_solidity: HashMap<usize, i32>,
    pub navblock: crate::navblock::NavBlockState,
    pub tables: stringtable::Container,
    pub tick: u64,
    pub collision: Option<Arc<bsp::CollisionModel>>,
    pub spawns: Vec<([f32; 3], f32)>,
    pub stamp: u64,
    pub player_resource: Option<usize>,
    pub curtime: f64,
    pub creation_id: i32,
    pub next_user_id: i32,
    pub transmit_override: rustc_hash::FxHashMap<usize, u8>,
    pub prevent_transmit: rustc_hash::FxHashMap<usize, Vec<usize>>,
    pub find_cache: (u64, Vec<(u32, bool, [f64; 3], [f64; 3])>),
    pub find_grid: (rustc_hash::FxHashMap<(i32, i32), Vec<u32>>, Vec<u32>),
    pub human_cache: (u32, bool),
    pslots: Vec<Option<std::sync::Arc<Vec<Vec<usize>>>>>,
    pub player_template: Option<world::Ent>,
    pub bsp: Option<Arc<bsp::Bsp>>,
    pub brush_faces: HashMap<usize, Arc<Vec<gmod::engine::BrushFaceInfo>>>,
    pub cluster_cache: crate::pvs::ClusterCache,
    pub vis: Option<Arc<bsp::Visibility>>,
    pub sky_cluster: i32,
    pub stream_distance: f32,
    pub anti_esp: bool,
    pub esp_cache: crate::esp::EspCache,
    pub solid_cache: Option<(u32, Arc<Vec<movement::Solid>>)>,
    pub solid_ent_cache: std::sync::Mutex<Vec<Option<(u32, u32, u64, Option<movement::Solid>)>>>,
    pub touch_box_cache: Vec<Option<(u32, u32, Option<([f32; 3], [f32; 3])>)>>,
    pub(crate) touch_slots: Vec<[usize; crate::mapsim::TOUCH_PROPERTIES.len()]>,
    pub(crate) physics_fields: Vec<crate::phys::PhysicsFields>,
    pub lua_plain: Option<stringtable::StringTable>,
    pub hull_cache: std::sync::Mutex<HashMap<usize, (u64, [f32; 3], [f32; 3], Arc<dyn movement::SolidShape>)>>,
    pub map_entities: std::collections::HashSet<usize>,
    pub sounds: soundscript::SoundScripts,
    pub sentences: crate::sentence::Sentences,
    pub sound_durations: HashMap<String, f32>,
    pub wav_loops: HashMap<String, bool>,
    pub loop_sounds: HashMap<usize, Vec<(u32, u32)>>,
    pub patch_waves: HashMap<(i32, String), (String, i32, f32, f32)>,
    pub pending_sound_stops: Vec<(usize, u32, u32)>,
    pub actor_genders: HashMap<String, String>,
    pub hitboxes: crate::hitbox::HitboxCache,
    pub sound_seq: u32,
    pub decal_names: HashMap<String, String>,
    pub phys: Option<crate::phys::PhysState>,
    pub dispcol: Option<Arc<crate::dispcol::DispCollision>>,
    pub vfs: Option<Arc<vfs::Vfs>>,
    pub nav: Arc<parking_lot::RwLock<nav::NavMesh>>,
    pub nav_seeds: Vec<[f32; 3]>,
    pub nav_path: Option<std::path::PathBuf>,
    pub nav_bsp_size: u32,
    pub brush_bounds: Vec<([f32; 3], [f32; 3])>,
    pub nb_solids: Option<(u32, Vec<movement::Solid>)>,
    pub vehicles: crate::vehicle::Vehicles,
    pub ai: crate::ainet::AiState,

    pub touching: rustc_hash::FxHashMap<(usize, usize), (u32, u32)>,
    pub touch_gen: u64,
    pub touch_memo: Option<(u64, u64, u64, u64, Vec<(u32, u32)>)>,
    pub areas: Option<crate::mapsim::AreaPortals>,
    pub push_blocked: i32,
    pub touch_solids: std::collections::HashSet<usize>,
    pub last_precache: i32,
    pub anim: crate::anim::AnimStore,
    pub lag: crate::lagcomp::LagComp,
    pub ent_fields: rustc_hash::FxHashMap<usize, [i32; 3]>,
    pub ent_pos: rustc_hash::FxHashMap<usize, [[f32; 3]; 2]>,
}

impl Game {
    pub fn new(mut world: World, max_players: usize) -> Self {
        world.np_split = max_players;
        let touch_slots = world.reg.classes.iter().map(|class| {
            crate::mapsim::TOUCH_PROPERTIES.map(|name| class.index.get(name).copied().unwrap_or(usize::MAX))
        }).collect();
        let physics_fields = world.reg.classes.iter().map(crate::phys::PhysicsFields::new).collect();
        Self {
            tcache: parking_lot::Mutex::new((u64::MAX, 0, 0, std::sync::Arc::new(Vec::new()))),
            tgrid: parking_lot::Mutex::new((u64::MAX, 0, None)),
            world,
            players: (0..max_players).map(|_| None).collect(),
            outbox: Vec::new(),
            classnames: Default::default(),
            netstr_pending: Vec::new(),
            pending_created: Vec::new(),
            brush_solidity: HashMap::new(),
            navblock: Default::default(),
            tables: stringtable::Container::default(),
            tick: 1,
            collision: None,
            spawns: Vec::new(),
            stamp: 1,
            player_resource: None,
            curtime: 0.0,
            creation_id: 0,
            next_user_id: 2,
            transmit_override: Default::default(),
            prevent_transmit: Default::default(),
            find_cache: (0, Vec::new()),
            find_grid: (Default::default(), Vec::new()),
            human_cache: (u32::MAX, true),
            pslots: Vec::new(),
            player_template: None,
            bsp: None,
            brush_faces: HashMap::new(),
            cluster_cache: Default::default(),
            vis: None,
            sky_cluster: -1,
            stream_distance: 0.0,
            anti_esp: false,
            esp_cache: Default::default(),
            solid_cache: None,
            hull_cache: Default::default(),
            lua_plain: None,
            physics_fields,
            touch_box_cache: Vec::new(),
            touch_slots,
            solid_ent_cache: Default::default(),
            map_entities: std::collections::HashSet::new(),
            sounds: soundscript::SoundScripts::new(),
            sentences: crate::sentence::Sentences::default(),
            sound_durations: HashMap::new(),
            actor_genders: HashMap::new(),
            hitboxes: crate::hitbox::HitboxCache::default(),
            sound_seq: 0,
            wav_loops: HashMap::new(),
            loop_sounds: HashMap::new(),
            patch_waves: HashMap::new(),
            pending_sound_stops: Vec::new(),
            decal_names: crate::sound::decal_defaults().into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
            phys: None,
            dispcol: None,
            vfs: None,
            nav: Arc::new(parking_lot::RwLock::new(nav::NavMesh::new())),
            nav_seeds: Vec::new(),
            nav_path: None,
            nav_bsp_size: 0,
            brush_bounds: Vec::new(),
            nb_solids: None,
            vehicles: Default::default(),
            ai: Default::default(),

            touching: Default::default(),
            touch_gen: 0,
            touch_memo: None,
            areas: None,
            push_blocked: -1,
            touch_solids: std::collections::HashSet::new(),
            last_precache: 0,
            anim: Default::default(),
            lag: Default::default(),
            ent_fields: Default::default(),
            ent_pos: Default::default(),
        }
    }

    pub fn sync_player_resource(&mut self) {
        let Some(pr) = self.player_resource else { return };
        let Some(e) = self.world.ents.get(pr).and_then(|e| e.as_ref()) else { return };
        let def = &self.world.reg.classes[e.class];
        if def.name != "CPlayerResource" {
            return;
        }
        let stride = 129usize;
        let n = self.players.len().min(stride - 1);
        let mut updates: Vec<(usize, i32)> = Vec::with_capacity(n * 8);
        for slot in 0..n {
            let i = slot + 1;
            let (ping, frags, deaths, connected, armor) = match &self.players[slot] {
                Some(p) => (p.data.ping as i32, p.frags, p.deaths, p.data.signon >= 2, p.armor),
                None => (0, 0, 0, false, 0),
            };
            let geti = |name: &str| match self.world.get(i, name) {
                Some(Value::Int(v)) => *v,
                _ => 0,
            };
            let present = self.world.ents[i].is_some();
            let team = if present { geti("m_iTeamNum") } else { 0 };
            let health = if present { geti("m_iHealth") } else { 0 };
            let alive = present && geti("m_lifeState") == 0 && health > 0;
            updates.push((i, ping.min(4095)));
            updates.push((stride + i, frags));
            updates.push((stride * 2 + i, deaths));
            updates.push((stride * 3 + i, connected as i32));
            updates.push((stride * 4 + i, team));
            updates.push((stride * 5 + i, alive as i32));
            updates.push((stride * 6 + i, health.max(0)));
            updates.push((stride * 7 + i, armor));
        }
        for (prop, v) in updates {
            self.world.set_index(pr, prop, Value::Int(v));
        }
    }

    pub fn classname(&self, idx: usize) -> String {
        if let Some(c) = self.classnames.get(&idx) {
            return c.clone();
        }
        match self.world.ents.get(idx).and_then(|e| e.as_ref()) {
            Some(e) => server_class_to_classname(&self.world.reg.classes[e.class].name),
            None => String::new(),
        }
    }

    pub fn handle(&self, idx: usize) -> i64 {
        match self.world.ents.get(idx).and_then(|e| e.as_ref()) {
            Some(e) => (idx as i64) | ((e.serial as i64) << 13),
            None => EHANDLE_INVALID,
        }
    }

    fn player_slots(&mut self, idx: usize) -> Option<std::sync::Arc<Vec<Vec<usize>>>> {
        const NAMES: [&str; 20] = [
            "m_vecOrigin",
            "m_vecVelocity[0]",
            "m_vecVelocity[1]",
            "m_vecVelocity[2]",
            "m_fFlags",
            "m_flFallVelocity",
            "m_vecMaxs",
            "m_vecMaxsPreScaled",
            "m_vecMins",
            "m_vecMinsPreScaled",
            "movetype",
            "m_nTickBase",
            "m_angEyeAngles[0]",
            "m_angEyeAngles[1]",
            "m_vecViewOffset[2]",
            "m_bDucked",
            "m_bDucking",
            "m_flDucktime",
            "m_nWaterLevel",
            "m_hGroundEntity",
        ];
        let class = self.world.ents.get(idx)?.as_ref()?.class;
        if self.pslots.len() <= class {
            self.pslots.resize(class + 1, None);
        }
        if self.pslots[class].is_none() {
            let def = &self.world.reg.classes[class];
            let v: Vec<Vec<usize>> = NAMES.iter().map(|n| def.all_index.get(*n).cloned().unwrap_or_default()).collect();
            self.pslots[class] = Some(std::sync::Arc::new(v));
        }
        self.pslots[class].clone()
    }

    pub fn sync_player_props(&mut self, slot: usize) {
        let idx = slot + 1;
        let Some(Some(p)) = self.players.get(slot) else { return };
        let mut mv = p.mv;
        mv.flags |= 256 | if p.data.bot { 512 } else { 0 };
        let va = p.viewangles;
        let Some(sl) = self.player_slots(idx) else { return };
        let w = &mut self.world;
        let attached = matches!(w.get(idx, "m_iParentAttachment"), Some(Value::Int(a)) if *a > 0);
        let origin = match crate::vehicle::parent_of(w, idx) {
            Some(_) if attached => [0.0; 3],
            Some(pi) => {
                let pv = |n: &str| match w.get(pi, n) {
                    Some(Value::Vector(v)) => *v,
                    _ => [0.0; 3],
                };
                world_to_local(mv.origin, pv("m_vecOrigin"), pv("m_angRotation"))
            }
            None => mv.origin,
        };
        let mut put = |w: &mut world::World, k: usize, v: Value| {
            match sl[k].as_slice() {
                [] => {}
                [p] => w.set_index(idx, *p, v),
                ps => {
                    for &p in ps {
                        w.set_index(idx, p, v.clone());
                    }
                }
            }
        };
        put(w, 0, Value::Vector(origin));
        put(w, 1, Value::Float(mv.velocity[0]));
        put(w, 2, Value::Float(mv.velocity[1]));
        put(w, 3, Value::Float(mv.velocity[2]));
        put(w, 4, Value::Int(mv.flags));
        put(w, 5, Value::Float(mv.fall_velocity));
        w.hot_set(idx, world::HOT_WATER, mv.water_level);
        let (hmin, hmax) = if mv.flags & movement::FL_DUCKING != 0 { (mv.hulls[2], mv.hulls[3]) } else { (mv.hulls[0], mv.hulls[1]) };
        let maxs = Value::Vector(hmax);
        let mins = Value::Vector(hmin);
        let cur_maxs = sl[6].last().and_then(|&p| w.ents[idx].as_ref().and_then(|e| e.values.get(p)));
        let cur_mins = sl[8].last().and_then(|&p| w.ents[idx].as_ref().and_then(|e| e.values.get(p)));
        if cur_maxs != Some(&maxs) || cur_mins != Some(&mins) {
            put(w, 6, maxs.clone());
            put(w, 7, maxs);
            put(w, 8, mins.clone());
            put(w, 9, mins);
        }
        put(w, 10, Value::Int(mv.movetype));
        put(w, 11, Value::Int(mv.tick_base));
        put(w, 12, Value::Float(va[0]));
        put(w, 13, Value::Float(va[1]));
        put(w, 14, Value::Float(mv.view_height()));
        put(w, 15, Value::Int(mv.ducked() as i32));
        put(w, 16, Value::Int(mv.ducking as i32));
        put(w, 17, Value::Float(mv.ducktime));
        put(w, 18, Value::Int(mv.water_level.clamp(0, 3)));
        let ground = if mv.flags & movement::FL_ONGROUND != 0 {
            let ge = mv.ground_entity.max(0) as usize;
            if ge > 0 && self.world.ents.get(ge).map(|e| e.is_some()).unwrap_or(false) {
                self.handle(ge)
            } else {
                self.handle(0)
            }
        } else {
            EHANDLE_INVALID
        };
        for &p in sl[19].iter() {
            self.world.set_index(idx, p, Value::Int(ground as i32));
        }
        self.touch_simtime(idx);
    }

    pub fn next_stamp(&mut self) -> u64 {
        self.stamp += 1;
        self.stamp
    }

    pub fn sync_baselines(&mut self) {
        let Some(t) = self.tables.tables.get(TABLE_INSTANCEBASELINE) else { return };
        let stamp = t.last_changed ^ ((t.len() as u64) << 48);
        if stamp == self.world.baseline_stamp {
            return;
        }
        let entries: Vec<(u32, Vec<u8>)> = (0..t.len())
            .filter_map(|i| t.get(i))
            .filter_map(|e| Some((e.string.parse::<u32>().ok()?, e.userdata.clone()?)))
            .collect();
        self.world.set_baselines(stamp, &entries);
    }

    pub fn ensure_baseline(&mut self, idx: usize) {
        let Some(e) = self.world.ents.get(idx).and_then(|e| e.as_ref()).filter(|e| !e.dontsend) else { return };
        let def = &self.world.reg.classes[e.class];
        let key = def.class_id.to_string();
        let Some(t) = self.tables.tables.get(TABLE_INSTANCEBASELINE) else { return };
        if t.find(&key).is_some() {
            return;
        }
        let mut w = bitbuf::BitWriter::with_capacity(512);
        let mut d = sendtable::DeltaWriter::new(&mut w);
        for (i, v) in e.values.iter().enumerate() {
            if *v != Value::zero(&def.flat[i]) {
                d.write(i, &def.flat[i], v);
            }
        }
        d.finish();
        let data = w.into_bytes();
        let tick = self.next_stamp();
        if let Some(t) = self.tables.tables.get_mut(TABLE_INSTANCEBASELINE) {
            let r = t.add(&key, Some(data), tick);
            tracing::debug!("instance baseline for class {} -> {:?}", key, r.map(|_| ()));
        }
    }

    pub fn precache(&mut self, table: usize, path: &str) -> i32 {
        let norm = path.replace("\\", "/");
        if let Some(t) = self.tables.tables.get(table) {
            if let Some(i) = t.find(&norm) {
                return i as i32;
            }
            let low = norm.to_ascii_lowercase();
            if let Some(i) = t.entries.iter().position(|e| e.string.eq_ignore_ascii_case(&low)) {
                return i as i32;
            }
        }
        let tick = self.next_stamp();
        let Some(t) = self.tables.tables.get_mut(table) else { return 0 };
        match t.add(&norm, Some(vec![if table == TABLE_MODELPRECACHE { 3 } else { 1 }]), tick) {
            Ok(i) => i as i32,
            Err(_) => match t.add(&norm, None, tick) {
                Ok(i) => i as i32,
                Err(e) => {
                    tracing::warn!("string table {} rejected {norm:?}: {e:?}", t.name);
                    0
                }
            },
        }
    }
}

pub fn server_class_to_classname(sc: &str) -> String {
    let known = match sc {
        "CWorld" => "worldspawn",
        "CGMOD_Player" => "player",
        "CPlayerResource" => "player_manager",
        "CGMODGameRulesProxy" => "gmod_gamerules",
        "CEnvTonemapController" => "env_tonemap_controller",
        "CPredictedViewModel" => "predicted_viewmodel",
        "CFogController" => "env_fog_controller",
        "CShadowControl" => "shadow_control",
        "CSun" => "env_sun",
        "CPhysBeam" => "physgun_beam",
        "CPhysicsProp" => "prop_physics",
        "CDynamicProp" => "prop_dynamic",
        "CRagdollProp" => "prop_ragdoll",
        "CWeaponPhysCannon" => "weapon_physcannon",
        "CWeaponPhysGun" => "weapon_physgun",
        "CWeaponSWEP" => "weapon_swep",
        "CSENT_point" | "CSENT_anim" => "sent",
        "CBaseDoor" => "func_door",
        "CFuncBrush" => "func_brush",
        "CBeam" => "beam",
        "CSprite" => "env_sprite",
        "CTeam" => "team_manager",
        _ => "",
    };
    if !known.is_empty() {
        return known.to_string();
    }
    if let Some(rest) = sc.strip_prefix("CWeapon") {
        return format!("weapon_{}", rest.to_ascii_lowercase());
    }
    if let Some(rest) = sc.strip_prefix("CNPC_") {
        return format!("npc_{}", rest.to_ascii_lowercase());
    }
    sc.trim_start_matches('C').to_ascii_lowercase()
}

pub struct GameEngine(pub Arc<Mutex<Game>>);

impl GameEngine {
    fn set_inner(&self, index: u32, key: &str, v: EVal) -> bool {
        let mut g = self.0.lock();
        let idx = index as usize;
        if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
            return false;
        }
        if let Some(name) = key.strip_prefix("prop:") {
            return set_prop_ev(&mut g.world, idx, name, &v).unwrap_or(false);
        }
        if matches!(key, "color" | "rendermode" | "effects" | "skin" | "modelscale" | "health" | "maxhealth" | "team" | "collisiongroup" | "lifestate") {
            let mut ok = false;
            let mut has = false;
            for name in prop_name(false, key) {
                if let Some(r) = set_prop_ev(&mut g.world, idx, name, &v) {
                    has = true;
                    ok |= r;
                }
            }
            if has {
                return ok;
            }
        }
        if let Some((prop, kind)) = dt_prop(key) {
            let val = match (kind, &v) {
                ("entity", EVal::Int(i)) if *i >= 0 => Value::Int(g.handle(*i as usize) as i32),
                ("entity", _) => Value::Int(EHANDLE_INVALID as i32),
                ("bool", EVal::Bool(b)) => Value::Int(*b as i32),
                ("bool", EVal::Int(i)) => Value::Int((*i != 0) as i32),
                ("bool", EVal::Float(f)) => Value::Int((*f != 0.0) as i32),
                ("int", EVal::Int(i)) => Value::Int(*i as i32),
                ("int", EVal::Float(f)) => Value::Int(*f as i32),
                ("float", EVal::Float(f)) => Value::Float(*f as f32),
                ("float", EVal::Int(i)) => Value::Float(*i as f32),
                ("vector" | "angle", EVal::Vec(a)) => Value::Vector(*a),
                ("string", EVal::Str(s)) => Value::String(Box::new(s.as_bytes().to_vec())),
                _ => return false,
            };
            return g.world.set(idx, &prop, val);
        }
        if let Some(rest) = key.strip_prefix("nw2:") {
            return nw2_set(&mut g, idx, rest, v);
        }
        if let Some(name) = key.strip_prefix("arr:") {
            return arr_set(&mut g, idx, name, &v);
        }
        if let Some(p) = key.strip_prefix("prevent:").and_then(|p| p.parse::<usize>().ok()) {
            let on = matches!(v, EVal::Bool(true)) || matches!(v, EVal::Int(i) if i != 0);
            let list = g.prevent_transmit.entry(idx).or_default();
            list.retain(|&x| x != p);
            if on {
                list.push(p);
            } else if list.is_empty() {
                g.prevent_transmit.remove(&idx);
            }
            return true;
        }
        if let Some(h) = key.strip_prefix("hull:").and_then(|h| h.parse::<usize>().ok()) {
            if let (true, EVal::Vec(a)) = (h < 4 && idx >= 1, &v) {
                if a.iter().all(|x| x.is_finite()) {
                    if let Some(Some(p)) = g.players.get_mut(idx - 1) {
                        p.mv.hulls[h] = *a;
                        return true;
                    }
                }
            }
            return false;
        }
        if let Some(r) = crate::anim::engine_set(&mut g, idx, key, &v) {
            return r;
        }
        if let Some(r) = crate::mapsim_engine::engine_set(&mut g, idx, key, &v) {
            return r;
        }
        match key {
            "speed_walk" | "speed_run" | "speed_slowwalk" | "speed_crouch" | "jumppower" | "gravityscale" | "laggedmove" => {
                return matches!(player_move_prop(&mut g, idx, key, Some(v)), Some(EVal::Bool(true)));
            }
            k if k.starts_with("phys") => {
                return crate::phys::phys_set(&mut g, idx, k, v);
            }
            "animtime" => {
                g.touch_animtime(idx);
                return true;
            }
            k if k.starts_with("veh_") => {
                return crate::vehicle::veh_set(&mut g, idx, k, v);
            }
            "transmit" => {
                match v {
                    EVal::Int(m) if (0..=2).contains(&m) => {
                        g.transmit_override.insert(idx, m as u8);
                    }
                    _ => {
                        g.transmit_override.remove(&idx);
                    }
                }
                return true;
            }
            "die" | "respawn" | "ragdoll" | "fixangle" => {
                return player_life(&mut g, idx, key, v);
            }
            "clearragdoll" => {
                if let Some(Some(p)) = g.players.get_mut(idx.wrapping_sub(1)) {
                    p.ragdoll = None;
                }
                return g.world.set(idx, "m_hRagdoll", Value::Int(EHANDLE_INVALID as i32));
            }
            "enginebot" => {
                if let Some(Some(p)) = g.players.get_mut(idx.wrapping_sub(1)) {
                    p.engine_bot = matches!(v, EVal::Int(n) if n != 0);
                }
                return true;
            }
            "give" | "strip" | "activeweapon" | "hands" | "parent" | "weaponmodels" | "vmrest" => {
                return player_set(&mut g, idx, key, v);
            }
            k if k.starts_with("ammo:") || k.starts_with("prop:") || k.starts_with("handle:") => {
                return player_set(&mut g, idx, key, v);
            }
            "frags" | "deaths" | "armor" => {
                let n = match v {
                    EVal::Int(i) => i as i32,
                    EVal::Float(f) => f as i32,
                    _ => 0,
                };
                if idx >= 1 {
                    if let Some(Some(p)) = g.players.get_mut(idx - 1) {
                        match key {
                            "frags" => p.frags = n,
                            "deaths" => p.deaths = n,
                            _ => p.armor = n.clamp(0, 0x7fff_ffff),
                        }
                        return true;
                    }
                }
                return false;
            }
            "model" => {
                if let EVal::Str(s) = &v {
                    let mi = g.precache(TABLE_MODELPRECACHE, s);
                    let prev = g.world.get(idx, "m_nModelIndex").cloned();
                    let ok = g.world.set(idx, "m_nModelIndex", Value::Int(mi));
                    if prev != Some(Value::Int(mi)) {
                        if g.phys_body(idx).is_some_and(|b| g.phys.as_ref().is_some_and(|p| p.world.is_sphere_body(b))) {
                            g.phys_shape(s);
                        }
                        let n = g.studio_for(idx).map(|st| st.poses.len().min(mdl::studio::MAXSTUDIOPOSEPARAM)).unwrap_or(0);
                        if n > 0 {
                            g.anim_set_poses_n(idx, &vec![0.0f32; n]);
                        }
                    }
                    return ok;
                }
                return false;
            }
            "eyeangles" => {
                if let EVal::Vec(a) = v {
                    g.world.set(idx, "m_angEyeAngles[0]", Value::Float(a[0]));
                    g.world.set(idx, "m_angEyeAngles[1]", Value::Float(a[1]));
                    if idx >= 1 {
                        if let Some(Some(p)) = g.players.get_mut(idx - 1) {
                            p.viewangles = a;
                        }
                    }
                    return true;
                }
                return false;
            }
            "velocity" => {
                if let EVal::Vec(a) = v {
                    g.world.set(idx, "m_vecVelocity[0]", Value::Float(a[0]));
                    g.world.set(idx, "m_vecVelocity[1]", Value::Float(a[1]));
                    g.world.set(idx, "m_vecVelocity[2]", Value::Float(a[2]));
                    return true;
                }
                return false;
            }
            "owner" => {
                let target = match v {
                    EVal::Int(i) if i >= 0 => g.handle(i as usize),
                    _ => EHANDLE_INVALID,
                };
                return g.world.set(idx, "m_hOwnerEntity", Value::Int(target as i32));
            }
            _ => {}
        }
        let is_player = g.world.ents[idx].as_ref().map(|e| g.world.reg.classes[e.class].name == "CGMOD_Player").unwrap_or(false);
        let (key, v) = match (key, v) {
            ("angles", EVal::Vec(a)) if !is_player && g.move_parent(idx).is_some() => ("localangles", EVal::Vec(g.world_to_parent(idx, None, Some(a)).1)),
            ("origin", EVal::Vec(o)) if !is_player && g.move_parent(idx).is_some() => ("localorigin", EVal::Vec(g.world_to_parent(idx, Some(o), None).0)),
            (k, v) => (k, v),
        };
        let key = if key == "localangles" { "angles" } else { key };
        if is_player && (key == "angles" || key == "prop:m_angRotation") {
            if let EVal::Vec(a) = v {
                g.set_player_angles(idx, a);
                return true;
            }
        }
        if !is_player && key == "localorigin" {
            if let EVal::Vec(o) = v {
                let ok = g.set_origin(idx, o);
                g.phys_teleport(idx);
                g.touch_simtime(idx);
                return ok;
            }
            return false;
        }
        if !is_player && (key == "angles" || key == "prop:m_angRotation") {
            if let EVal::Vec(a) = v {
                g.set_angles(idx, a);
                g.phys_teleport(idx);
                g.touch_simtime(idx);
                return true;
            }
        }
        if is_player && idx >= 1 {
            if let Some(Some(p)) = g.players.get_mut(idx - 1) {
                match (key, &v) {
                    ("origin", EVal::Vec(o)) => {
                        p.mv.origin = *o;
                        p.mv.game_moved = true;
                    }
                    ("velocity", EVal::Vec(o)) => p.mv.velocity = *o,
                    ("movetype", EVal::Int(m)) => p.mv.movetype = *m as i32,
                    ("flags", EVal::Int(f)) => p.mv.flags = *f as i32,
                    _ => {}
                }
            }
        }
        let mut ok = false;
        let mut has_prop = false;
        for name in prop_name(is_player, key) {
            if let Some(val) = eval_for_prop(&g.world, idx, name, &v) {
                has_prop = true;
                ok |= g.world.set(idx, name, val);
            }
        }
        if !has_prop && !is_player && key == "origin" {
            if let EVal::Vec(o) = v {
                return g.set_origin(idx, o);
            }
        }
        if !has_prop {
            if let Some(slot) = crate::mapents::ent_field_slot(key) {
                let n = match v {
                    EVal::Int(i) => i as i32,
                    EVal::Float(f) => f as i32,
                    EVal::Bool(b) => b as i32,
                    _ => 0,
                };
                g.ent_fields.entry(idx).or_insert([0; 3])[slot] = n;
                return true;
            }
        }
        if ok && !is_player && (key == "origin" || key == "angles") {
            g.phys_teleport(idx);
            g.touch_simtime(idx);
        }
        ok
    }
}

fn dt_prop(key: &str) -> Option<(String, &'static str)> {
    let mut it = key.split(':');
    if it.next()? != "dt" {
        return None;
    }
    let kind = it.next()?;
    let slot: usize = it.next()?.parse().ok()?;
    let (table, k) = match kind {
        "bool" => ("m_GMOD_bool", "bool"),
        "float" => ("m_GMOD_float", "float"),
        "int" => ("m_GMOD_int", "int"),
        "vector" => ("m_GMOD_Vector", "vector"),
        "angle" => ("m_GMOD_QAngle", "angle"),
        "entity" => ("m_GMOD_EHANDLE", "entity"),
        "string" => {
            if slot > 3 {
                return None;
            }
            return Some((format!("m_GMOD_String{slot}"), "string"));
        }
        _ => return None,
    };
    if slot > 31 {
        return None;
    }
    Some((format!("{table}.{slot:03}"), k))
}

fn prop_name(player: bool, key: &str) -> &'static [&'static str] {
    match key {
        "origin" => &["m_vecOrigin"],
        "angles" => &["m_angRotation"],
        "health" => &["m_iHealth"],
        "maxhealth" => &["m_iMaxHealth"],
        "team" => &["m_iTeamNum"],
        "movetype" => &["movetype"],
        "flags" => &["m_fFlags"],
        "collisiongroup" => &["m_CollisionGroup"],
        "color" => &["m_clrRender"],
        "rendermode" => &["m_nRenderMode"],
        "effects" => &["m_fEffects"],
        "skin" => &["m_nSkin"],
        "modelscale" => &["m_flModelScale"],
        "armor" => &["m_ArmorValue"],
        "lifestate" => &["m_lifeState"],
        "owner" => &["m_hOwnerEntity"],
        _ => {
            let _ = player;
            &[]
        }
    }
}

pub fn time_to_xy(t: f64) -> [f32; 2] {
    let b = t.to_bits();
    [f32::from_bits(b as u32), f32::from_bits((b >> 32) as u32)]
}

pub fn xy_to_time(v: [f32; 2]) -> f64 {
    f64::from_bits(((v[1].to_bits() as u64) << 32) | v[0].to_bits() as u64)
}

fn value_to_eval(v: &Value) -> EVal {
    match v {
        Value::Int(i) => EVal::Int(*i as i64),
        Value::Float(f) => EVal::Float(*f as f64),
        Value::Vector(v) => EVal::Vec(*v),
        Value::VectorXY(v) => EVal::Float(xy_to_time(*v)),
        Value::String(s) => EVal::Str(String::from_utf8_lossy(s).into_owned()),
        Value::GmodTable(_) | Value::Array(_) => EVal::Nil,
    }
}

fn set_prop_ev(world: &mut World, idx: usize, name: &str, v: &EVal) -> Option<bool> {
    let (val, single) = {
        let e = world.ents[idx].as_ref()?;
        let def = &world.reg.classes[e.class];
        let p = *def.index.get(name)?;
        let val = prop_value(def.flat[p].kind, v)?;
        match def.all_index.get(name).map(|l| l.as_slice()) {
            Some([only]) => (val, Some(*only)),
            Some(_) => (val, None),
            None => return Some(false),
        }
    };
    if let Some(o) = single {
        world.set_index(idx, o, val);
        return Some(true);
    }
    Some(world.set(idx, name, val))
}

fn eval_for_prop(world: &World, idx: usize, name: &str, v: &EVal) -> Option<Value> {
    let e = world.ents[idx].as_ref()?;
    let p = world.reg.classes[e.class].index.get(name)?;
    prop_value(world.reg.classes[e.class].flat[*p].kind, v)
}

fn prop_value(kind: sendtable::PropType, v: &EVal) -> Option<Value> {
    Some(match (kind, v) {
        (sendtable::PropType::Int, EVal::Int(i)) => Value::Int(*i as i32),
        (sendtable::PropType::Int, EVal::Float(f)) => Value::Int(*f as i32),
        (sendtable::PropType::Int, EVal::Bool(b)) => Value::Int(*b as i32),
        (sendtable::PropType::Float, EVal::Float(f)) => Value::Float(*f as f32),
        (sendtable::PropType::Float, EVal::Int(i)) => Value::Float(*i as f32),
        (sendtable::PropType::Vector, EVal::Vec(v)) => Value::Vector(*v),
        (sendtable::PropType::VectorXY, EVal::Vec(v)) => Value::VectorXY(time_to_xy(v[1] as f64)),
        (sendtable::PropType::VectorXY, EVal::Float(f)) => Value::VectorXY(time_to_xy(*f)),
        (sendtable::PropType::VectorXY, EVal::Int(i)) => Value::VectorXY(time_to_xy(*i as f64)),
        (sendtable::PropType::String, EVal::Str(s)) => Value::String(Box::new(s.as_bytes().to_vec())),
        _ => return None,
    })
}

impl Engine for GameEngine {
    fn trace(&self, q: &gmod::engine::TraceQuery) -> gmod::engine::TraceHit {
        let g = self.0.lock();
        crate::trace::trace(&g, q)
    }

    fn point_contents(&self, p: [f32; 3]) -> i32 {
        let g = self.0.lock();
        match g.collision.as_ref() {
            Some(cm) => cm.point_contents(p),
            None => 0,
        }
    }

    fn entity_ids(&self, out: &mut [u32]) -> usize {
        let g = self.0.lock();
        let mut n = 0;
        for &i in &g.world.order {
            if n * 2 + 1 >= out.len() {
                break;
            }
            if let Some(Some(e)) = g.world.ents.get(i as usize) {
                out[n * 2] = i;
                out[n * 2 + 1] = e.serial;
                n += 1;
            }
        }
        n
    }

    fn entities(&self) -> Vec<(u32, u32, String)> {
        let g = self.0.lock();
        let mut out = Vec::with_capacity(g.world.order.len());
        for &i in &g.world.order {
            let i = i as usize;
            if let Some(Some(e)) = g.world.ents.get(i) {
                out.push((i as u32, e.serial, g.classname(i)));
            }
        }
        out
    }

    fn entity(&self, index: u32) -> Option<(u32, String)> {
        let g = self.0.lock();
        let e = g.world.ents.get(index as usize)?.as_ref()?;
        Some((e.serial, g.classname(index as usize)))
    }

    fn serial(&self, index: u32) -> Option<u32> {
        let g = self.0.lock();
        g.world.ents.get(index as usize)?.as_ref().map(|e| e.serial)
    }

    fn hot_table(&self) -> usize {
        self.0.lock().world.hot_ptr()
    }

    fn pos_table(&self) -> usize {
        self.0.lock().world.pos_ptr()
    }

    fn ang_table(&self) -> usize {
        self.0.lock().world.ang_ptr()
    }

    fn phys_valid(&self, idx: usize) -> bool {
        self.0.lock().phys_body(idx).is_some()
    }

    fn phys_state(&self, idx: usize) -> i32 {
        self.0.lock().phys_state(idx)
    }

    fn bone_xform(&self, idx: usize, bone: usize) -> Option<[f32; 6]> {
        let mut g = self.0.lock();
        if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
            return None;
        }
        let bones = g.setup_bones(idx)?;
        let m = bones.get(bone)?;
        let a = mdl::math::matrix_angles(m);
        Some([m[0][3], m[1][3], m[2][3], a[0], a[1], a[2]])
    }

    fn dyn_velocity(&self, idx: usize) -> Option<[f32; 3]> {
        let g = self.0.lock();
        if idx >= 1 && idx <= g.players.len() {
            return None;
        }
        let (b, p) = (g.phys_body(idx)?, g.phys.as_ref()?);
        if p.world.motion_type(b) == Some(physics::MotionType::Dynamic) {
            return Some(p.world.get_velocity(b).unwrap_or([0.0; 3]));
        }
        None
    }

    fn phys_vel(&self, idx: usize, bone: usize) -> [f32; 3] {
        let g = self.0.lock();
        g.phys_object_body(idx, bone).and_then(|b| g.phys_object_velocity(idx, b)).unwrap_or([0.0; 3])
    }

    fn hotf_table(&self) -> usize {
        self.0.lock().world.hotf_ptr()
    }

    fn serial_table(&self) -> usize {
        self.0.lock().world.live.as_ptr() as usize
    }

    fn ents_gen(&self) -> u64 {
        world::ENTS_GEN.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn ents_gen_ptr(&self) -> usize {
        &world::ENTS_GEN as *const std::sync::atomic::AtomicU64 as usize
    }

    fn get(&self, index: u32, key: &str) -> EVal {
        if key == "owner" {
            let g = self.0.lock();
            let idx = index as usize;
            if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
                return EVal::Nil;
            }
            if let Some(Value::Int(h)) = g.world.get(idx, "m_hOwnerEntity").or_else(|| g.world.get(idx, "m_hOwner")) {
                let h = *h as i64 & EHANDLE_INVALID;
                if h == EHANDLE_INVALID {
                    return EVal::Nil;
                }
                return EVal::Int(h & 0x1fff);
            }
            return EVal::Nil;
        }
        if let Some(name) = key.strip_prefix("prop:") {
            let g = self.0.lock();
            let idx = index as usize;
            if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
                return EVal::Nil;
            }
            if let Some(v) = g.world.get(idx, name) {
                return value_to_eval(v);
            }
            if name == "m_vecAbsOrigin" {
                if let Some(v) = g.world.get(idx, "m_vecOrigin") {
                    return value_to_eval(v);
                }
            }
            return EVal::Nil;
        }
        if matches!(key, "frags" | "deaths" | "armor") {
            let g = self.0.lock();
            let idx = index as usize;
            if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
                return EVal::Nil;
            }
            if idx >= 1 {
                if let Some(Some(p)) = g.players.get(idx - 1) {
                    return EVal::Int(match key {
                        "frags" => p.frags,
                        "deaths" => p.deaths,
                        _ => p.armor,
                    } as i64);
                }
            }
            return EVal::Int(0);
        }
        if matches!(key, "speed_walk" | "speed_run" | "speed_slowwalk" | "speed_crouch" | "jumppower" | "gravityscale" | "laggedmove") {
            let mut g = self.0.lock();
            let idx = index as usize;
            if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
                return EVal::Nil;
            }
            return player_move_prop(&mut g, idx, key, None).unwrap_or(EVal::Nil);
        }
        if let Some(n) = key.strip_prefix("ammo:").and_then(|n| n.parse::<usize>().ok()) {
            let g = self.0.lock();
            let idx = index as usize;
            if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
                return EVal::Nil;
            }
            let Some(name) = ammo_prop(n) else { return EVal::Int(0) };
            return match g.world.get(idx, name) {
                Some(Value::Int(v)) => EVal::Int(*v as i64),
                _ => EVal::Int(0),
            };
        }
        let plain = !key.contains(':');
        if !plain {
            if let Some(v) = crate::sound::sound_query(&mut self.0.lock(), key) {
                return v;
            }
        }
        if let Some(rest) = key.strip_prefix("hitbox_ray:") {
            let n: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            if n.len() < 6 {
                return EVal::Nil;
            }
            let mut g = self.0.lock();
            return match g.hitbox_trace(index as usize, [n[0], n[1], n[2]], [n[3], n[4], n[5]]) {
                Some(h) => EVal::Str(format!("{} {} {}", h.group, h.hitbox, h.fraction)),
                None => EVal::Nil,
            };
        }
        let mut g = self.0.lock();
        let idx = index as usize;
        if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
            return EVal::Nil;
        }
        if !plain && (key.starts_with("anim:") || key.starts_with("bone:") || key.starts_with("lag:")) {
            return crate::anim::engine_get(&mut g, idx, key).unwrap_or(EVal::Nil);
        }
        let Some(e) = g.world.ents.get(idx).and_then(|e| e.as_ref()) else { return EVal::Nil };
        let is_player = idx >= 1 && idx <= g.players.len() && g.world.reg.classes[e.class].name == "CGMOD_Player";
        if let Some((prop, kind)) = if plain { None } else { dt_prop(key) } {
            return match (g.world.get(idx, &prop), kind) {
                (Some(Value::Int(h)), "entity") => {
                    let h = *h as i64 & EHANDLE_INVALID;
                    let i = (h & 0x1fff) as usize;
                    if h == EHANDLE_INVALID || (g.handle(i) & EHANDLE_INVALID) != h {
                        EVal::Int(-1)
                    } else {
                        EVal::Int(i as i64)
                    }
                }
                (Some(Value::Int(b)), "bool") => EVal::Bool(*b != 0),
                (Some(v), _) => value_to_eval(v),
                (None, _) => EVal::Nil,
            };
        }
        if key == "velocity" && !is_player {
            if let (Some(b), Some(p)) = (g.phys_body(idx), g.phys.as_ref()) {
                if p.world.motion_type(b) == Some(physics::MotionType::Dynamic) {
                    return EVal::Vec(p.world.get_velocity(b).unwrap_or([0.0; 3]));
                }
            }
        }
        if let Some(r) = crate::mapsim_engine::engine_get(&g, idx, key) {
            return r;
        }
        match key {
            "activeweapon" | "hands" | "parent" | "weapons" => {
                return player_get(&g, idx, key);
            }
            "mapent" => {
                return EVal::Bool(g.map_entities.contains(&idx));
            }
            "pendingcreated" => {
                let mut g2 = g;
                let v: Vec<String> = g2.pending_created.drain(..).filter(|&i| i > 0).map(|i| i.to_string()).collect();
                return EVal::Str(v.join(","));
            }
            k if k.starts_with("phys") => {
                return crate::phys::phys_get(&g, idx, k).unwrap_or(EVal::Nil);
            }
            k if k.starts_with("veh_") => {
                return crate::vehicle::veh_get(&g, idx, k).unwrap_or(EVal::Nil);
            }
            "origin" if is_player && idx >= 1 => {
                if let Some(Some(p)) = g.players.get(idx - 1) {
                    return EVal::Vec(p.mv.origin);
                }
            }
            "speed_walk" | "speed_run" | "speed_slowwalk" | "speed_crouch" | "jumppower" | "gravityscale" | "laggedmove" => {
                let mut g2 = g;
                return player_move_prop(&mut g2, idx, key, None).unwrap_or(EVal::Nil);
            }
            "ragdoll" => {
                return EVal::Int(if idx >= 1 { g.players.get(idx - 1).and_then(|p| p.as_ref()).and_then(|p| p.ragdoll).filter(|&r| g.world.ents.get(r).map(|e| e.is_some()).unwrap_or(false)).map(|r| r as i64).unwrap_or(-1) } else { -1 });
            }
            "alive" => {
                let ls = match g.world.get(idx, "m_lifeState") {
                    Some(Value::Int(v)) => *v,
                    _ => 0,
                };
                return EVal::Bool(ls == 0);
            }
            "angles" if !is_player => {
                return EVal::Vec(g.abs_angles(idx));
            }
            "prop:m_angRotation" | "localangles" if !is_player => {
                return EVal::Vec(g.get_angles(idx));
            }
            "angles" | "prop:m_angRotation" | "localangles" if is_player => {
                return EVal::Vec(g.get_angles(idx));
            }
            "localorigin" if !is_player => {
                return EVal::Vec(g.get_origin_local(idx));
            }
            "origin" if !is_player => {
                let v = |i: usize, n: &str| match g.world.get(i, n) {
                    Some(Value::Vector(v)) => *v,
                    _ => [0.0; 3],
                };
                let mut p = g.get_origin_local(idx);
                let mut cur = idx;
                for _ in 0..8 {
                    let parent = match g.world.get(cur, "moveparent") {
                        Some(Value::Int(h)) if *h != 0 => idx_of_handle(*h).filter(|&i| g.world.ents.get(i).map(|e| e.is_some()).unwrap_or(false)),
                        _ => None,
                    };
                    let Some(pi) = parent else { break };
                    p = local_to_world(p, v(pi, "m_vecOrigin"), v(pi, "m_angRotation"));
                    cur = pi;
                }
                return EVal::Vec(p);
            }
            k if k.starts_with("viewmodel:") || k.starts_with("ammo:") => {
                return player_get(&g, idx, key);
            }
            "waterlevel" if is_player => {
                return EVal::Int(g.players.get(idx - 1).and_then(|p| p.as_ref()).map(|p| p.mv.water_level as i64).unwrap_or(0));
            }
            "frags" | "deaths" | "armor" => {
                if idx >= 1 {
                    if let Some(Some(p)) = g.players.get(idx - 1) {
                        return EVal::Int(match key {
                            "frags" => p.frags,
                            "deaths" => p.deaths,
                            _ => p.armor,
                        } as i64);
                    }
                }
                return EVal::Int(0);
            }
            "bmodel_mins" | "bmodel_maxs" => {
                let name = match g.world.get(idx, "m_nModelIndex") {
                    Some(Value::Int(i)) => g.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(*i as usize)).map(|e| e.string.clone()),
                    _ => None,
                };
                let n = if idx == 0 { Some(0usize) } else { name.as_deref().and_then(|s| s.strip_prefix('*')).and_then(|s| s.parse::<usize>().ok()) };
                return match n.and_then(|n| g.brush_bounds.get(n)) {
                    Some(&(mn, mx)) => EVal::Vec(if key == "bmodel_mins" { [mn[0] - 1.0, mn[1] - 1.0, mn[2] - 1.0] } else { [mx[0] + 1.0, mx[1] + 1.0, mx[2] + 1.0] }),
                    None => EVal::Nil,
                };
            }
            "model" => {
                let mi = match g.world.get(idx, "m_nModelIndex") {
                    Some(Value::Int(i)) => *i as usize,
                    _ => return EVal::Nil,
                };
                return g.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(mi)).map(|e| EVal::Str(e.string.clone())).unwrap_or(EVal::Nil);
            }
            "eyeangles" => {
                let p = match g.world.get(idx, "m_angEyeAngles[0]") {
                    Some(Value::Float(f)) => *f,
                    _ => 0.0,
                };
                let y = match g.world.get(idx, "m_angEyeAngles[1]") {
                    Some(Value::Float(f)) => *f,
                    _ => 0.0,
                };
                return EVal::Vec([p, y, 0.0]);
            }
            "velocity" if is_player => {
                let c = |n: &str| match g.world.get(idx, n) {
                    Some(Value::Float(f)) => *f,
                    _ => 0.0,
                };
                return EVal::Vec([c("m_vecVelocity[0]"), c("m_vecVelocity[1]"), c("m_vecVelocity[2]")]);
            }
            "viewoffset_z" => {
                return match g.world.get(idx, "m_vecViewOffset[2]") {
                    Some(Value::Float(f)) => EVal::Float(*f as f64),
                    _ => EVal::Float(if is_player { 64.0 } else { 0.0 }),
                };
            }
            "buttons" => {
                if is_player && idx >= 1 {
                    if let Some(Some(p)) = g.players.get(idx - 1) {
                        return EVal::Int(p.buttons);
                    }
                }
                return EVal::Int(0);
            }
            "owner" => {
                if let Some(Value::Int(h)) = g.world.get(idx, "m_hOwnerEntity").or_else(|| g.world.get(idx, "m_hOwner")) {
                    let h = *h as i64 & EHANDLE_INVALID;
                    if h == EHANDLE_INVALID {
                        return EVal::Nil;
                    }
                    return EVal::Int(h & 0x1fff);
                }
                return EVal::Nil;
            }
            _ => {}
        }
        for name in prop_name(is_player, key) {
            if let Some(v) = g.world.get(idx, name) {
                return value_to_eval(v);
            }
        }
        if let Some(name) = key.strip_prefix("arr:") {
            return match g.world.get(idx, name) {
                Some(Value::Array(items)) => EVal::Str(
                    items
                        .iter()
                        .map(|x| match x {
                            Value::Int(i) => i.to_string(),
                            Value::Float(f) => f.to_string(),
                            _ => "0".into(),
                        })
                        .collect::<Vec<_>>()
                        .join(","),
                ),
                _ => EVal::Nil,
            };
        }
        if let Some(slot) = crate::mapents::ent_field_slot(key) {
            return EVal::Int(g.ent_fields.get(&idx).map(|f| f[slot]).unwrap_or(0) as i64);
        }
        if let Some(name) = key.strip_prefix("prop:") {
            if let Some(v) = g.world.get(idx, name) {
                return value_to_eval(v);
            }
            if name == "m_vecAbsOrigin" {
                if let Some(v) = g.world.get(idx, "m_vecOrigin") {
                    return value_to_eval(v);
                }
            }
        }
        EVal::Nil
    }

    fn set_shared(&self, index: u32, key: &str, v: EVal) -> Option<bool> {
        Some(self.set_inner(index, key, v))
    }

    fn set(&mut self, index: u32, key: &str, v: EVal) -> bool {
        if key == "esp_bypass" {
            let on = matches!(v, EVal::Bool(true)) || matches!(v, EVal::Int(i) if i != 0);
            let mut g = self.0.lock();
            if on {
                g.esp_cache.bypass.insert(index as usize);
            } else {
                g.esp_cache.bypass.remove(&(index as usize));
            }
            return true;
        }
        self.set_inner(index, key, v)
    }

    fn create(&mut self, class: &str, server_class: Option<&str>, script: Option<&str>, name_id: u16) -> Option<(u32, u32)> {
        let mut g = self.0.lock();
        let min = g.players.len() + 1;
        if script.is_none() && server_class.is_none() {
            if !crate::engcmds::is_factory(class) {
                crate::conln!("Attempted to create unknown entity type {class}!");
                return None;
            }
            if crate::mapents::missing_class(class) {
                return None;
            }
        }
        let sc = server_class.filter(|s| g.world.class_index(s).is_some()).or_else(|| crate::mapents::engine_class(class));
        let idx = match sc {
            Some(sc) => {
                let idx = crate::mapents::spawn_with_template(&mut g, sc, min)?;
                if let Some(s) = script {
                    g.world.set(idx, "m_strScriptName", Value::String(Box::new(s.as_bytes().to_vec())));
                }
                if name_id > 0 {
                    g.world.set(idx, "m_RealClassName", Value::Int(name_id as i32));
                }
                g.creation_id += 1;
                let (cid, ct) = (g.creation_id, g.curtime as f32);
                g.world.set(idx, "m_iCreationID", Value::Int(cid));
                g.world.set(idx, "m_CreationTime", Value::Float(ct));
                g.world.set(idx, "m_iMapCreatedID", Value::Int(-1));
                idx
            }
            None => crate::mapents::spawn_server_only_for(&mut g, class, min)?,
        };
        g.map_entities.remove(&idx);
        g.classnames.insert(idx, crate::mapents::class_alias(class).unwrap_or(class).to_string());
        let serial = g.world.ents[idx].as_ref().map(|e| e.serial)?;
        Some((idx as u32, serial))
    }

    fn networked(&self, index: u32) -> bool {
        let g = self.0.lock();
        g.world.ents.get(index as usize).and_then(|e| e.as_ref()).is_some_and(|e| !e.dontsend)
    }

    fn remove(&mut self, index: u32) {
        let mut g = self.0.lock();
        let idx = index as usize;
        if idx == 0 || idx <= g.players.len() {
            return;
        }
        if let Some(slot) = g.owner_slot_of_weapon(idx) {
            g.strip_weapon(slot, idx);
        }
        for p in g.players.iter_mut().flatten() {
            if p.hands == Some(idx) {
                p.hands = None;
            }
        }
        g.phys_remove(idx);
        g.patch_waves.retain(|k, _| k.0 != idx as i32);
        if let Some(list) = g.loop_sounds.remove(&idx) {
            for (snd, ch) in list {
                g.pending_sound_stops.push((idx, ch, snd));
            }
        }
        g.world.remove(idx);
        g.classnames.remove(&idx);
        g.map_entities.remove(&idx);
        g.transmit_override.remove(&idx);
        g.prevent_transmit.remove(&idx);
        for v in g.prevent_transmit.values_mut() {
            v.retain(|&p| p != idx);
        }
        g.ent_fields.remove(&idx);
        g.ent_pos.remove(&idx);
        g.forget_entity_caches(idx);
    }

    fn player_indices(&self) -> Vec<u32> {
        let g = self.0.lock();
        g.players.iter().flatten().filter(|p| p.data.signon >= 5).map(|p| p.data.index).collect()
    }

    fn players(&self) -> Vec<PlayerData> {
        let g = self.0.lock();
        g.players.iter().flatten().filter(|p| p.data.signon >= 5).map(|p| p.data.clone()).collect()
    }

    fn with_player(&self, index: u32, f: &mut dyn FnMut(&PlayerData)) -> bool {
        if index == 0 {
            return false;
        }
        let g = self.0.lock();
        match g.players.get(index as usize - 1).and_then(|p| p.as_ref()) {
            Some(p) => {
                f(&p.data);
                true
            }
            None => false,
        }
    }

    fn player(&self, index: u32) -> Option<PlayerData> {
        let g = self.0.lock();
        if index == 0 {
            return None;
        }
        g.players.get(index as usize - 1)?.as_ref().map(|p| p.data.clone())
    }

    fn client_convar(&self, index: u32, name: &str) -> Option<String> {
        let g = self.0.lock();
        if index == 0 {
            return None;
        }
        let convars = &g.players.get(index as usize - 1)?.as_ref()?.convars;
        convars.get(name).or_else(|| convars.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value)).cloned()
    }

    fn precache_model(&mut self, path: &str) -> i32 {
        self.0.lock().precache(TABLE_MODELPRECACHE, path)
    }

    fn precache_sound(&mut self, path: &str) -> i32 {
        self.0.lock().precache(TABLE_SOUNDPRECACHE, path)
    }

    fn mirror_register(&self, name: &str) -> i32 {
        self.0.lock().world.mirror_register(name).map(|s| s as i32).unwrap_or(-1)
    }

    fn mirror_ptrs(&self) -> (usize, usize) {
        let g = self.0.lock();
        (g.world.mirror.as_ptr() as usize, g.world.mvalid.as_ptr() as usize)
    }

    fn push_net(&self, target: gmod::engine::Target, data: Vec<u8>, bits: usize, unreliable: bool) -> bool {
        let mut g = self.0.lock();
        let tick = g.world.tick as u32;
        if g.human_cache.0 != tick {
            let any = g.players.iter().flatten().any(|p| !p.data.bot);
            g.human_cache = (tick, any);
        }
        if !g.human_cache.1 || g.outbox.len() >= 1 << 20 {
            return true;
        }
        g.outbox.push(EngineCmd::Net { target, data, bits, unreliable });
        true
    }

    fn command(&mut self, cmd: EngineCmd) {
        let mut g = self.0.lock();
        match cmd {
            EngineCmd::SoundAdd(d) => {
                let e = crate::sound::def_to_entry(&d);
                g.sounds.add(e);
            }
            other => g.outbox.push(other),
        }
    }

    fn sound_props(&self, name: &str) -> Option<gmod::engine::SoundDef> {
        self.0.lock().sounds.lookup(name).map(crate::sound::entry_to_def)
    }

    fn constraint(&mut self, cidx: u32, kind: &str, a: u32, b: u32, args: &[f32]) -> bool {
        let f = |i: usize| args.get(i).copied().unwrap_or(0.0);
        let v = |i: usize| [f(i), f(i + 1), f(i + 2)];
        let ca = crate::phys::ConstraintArgs {
            force_limit: f(0),
            torque_limit: f(1),
            nocollide: f(2) != 0.0,
            local_a: v(3),
            local_b: v(6),
            world_a: v(9),
            world_b: v(12),
            axis: v(15),
            length: f(18),
            rigid: f(19) != 0.0,
            bone_a: f(20) as usize,
            bone_b: f(21) as usize,
            limits: [[f(22), f(23)], [f(24), f(25)], [f(26), f(27)]],
            only_rotation: f(28) != 0.0,
            ang: v(29),
            constant: f(32),
            damping: f(33),
            relative_damping: f(34),
        };
        self.0.lock().phys_constraint(cidx as usize, kind, a as usize, b as usize, &ca)
    }

    fn navmesh(&self) -> Option<Arc<parking_lot::RwLock<nav::NavMesh>>> {
        Some(self.0.lock().nav.clone())
    }

    fn ainet(&self) -> Option<Arc<parking_lot::RwLock<ainet::Network>>> {
        Some(self.0.lock().ai.net.clone())
    }

    fn ai_ent(&self, index: u32) -> Option<gmod::engine::AiEnt> {
        let g = self.0.lock();
        crate::ainet::ai_ent(&g, index as usize)
    }

    fn nav_command(&mut self, cmd: &str, args: &[f32]) -> Option<String> {
        let mut g = self.0.lock();
        crate::nextbot::nav_command(&mut g, cmd, args)
    }

    fn nextbot_move(&mut self, index: u32, input: &[f64]) -> Vec<f64> {
        let mut g = self.0.lock();
        crate::nextbot::nextbot_move(&mut g, index as usize, input)
    }

    fn sound_resolve(&self, name: &str, level: f32, pitch: f32, volume: f32, channel: i32) -> Option<(String, i32, f32, f32, f32)> {
        let g = self.0.lock();
        if name.starts_with('!') {
            return Some((name.to_string(), channel.max(0), volume, pitch, level));
        }
        match g.sounds.lookup(name) {
            Some(entry) => {
                let mut rng = soundscript::Rng::new(rand::random::<u32>());
                let r = entry.resolve(&mut rng)?;
                let ch = if channel >= 0 && entry.channel == 0 { channel } else { r.channel };
                let _ = volume;
                let vol = (r.volume * 2048.0).floor() / 2048.0;
                Some((r.wave.clone(), ch, vol, r.pitch as f32, r.soundlevel as f32))
            }
            None => Some((name.to_string(), channel.max(0), volume, pitch, level)),
        }
    }

    fn origin(&self, index: u32) -> Option<[f32; 3]> {
        let g = self.0.lock();
        let idx = index as usize;
        if idx >= 1 && idx <= g.players.len() {
            if let Some(p) = g.players[idx - 1].as_ref() {
                if g.world.ents.get(idx).is_some_and(|e| e.is_some()) {
                    return Some(p.mv.origin);
                }
            }
        }
        match g.world.origin_and_parent(idx) {
            Some((o, None)) if g.world.has_origin(idx) => Some(o),
            _ => None,
        }
    }

    fn find_ents(&self, kind: u32, a: &[f64]) -> Vec<u32> {
        let mut g = self.0.lock();
        let arg = |i: usize| a.get(i).copied().unwrap_or(0.0);
        if g.find_cache.0 != g.world.spatial_gen {
            let mut list = Vec::new();
            for idx in 1..g.world.high_water {
                let Some(e) = g.world.ents[idx].as_ref() else { continue };
                let is_player = idx >= 1 && idx <= g.players.len() && g.world.reg.classes[e.class].name == "CGMOD_Player";
                if is_player {
                    list.push((idx as u32, true, [0.0; 3], [0.0; 3]));
                    continue;
                }
                let Some(origin) = g.world.origin_raw(idx) else { continue };
                let o = [origin[0] as f64, origin[1] as f64, origin[2] as f64];
                let (wmn, wmx, wang) = g.world.mins_maxs_ang(idx);
                let (lo, hi) = match (wmn, wmx) {
                    (Some(mn), Some(mx)) => {
                        let ang = match wang {
                            Some(a) => a,
                            None => g.get_angles(idx),
                        };
                        let (mn, mx) = ([mn[0] as f64, mn[1] as f64, mn[2] as f64], [mx[0] as f64, mx[1] as f64, mx[2] as f64]);
                        rotated_aabb(o, mn, mx, ang)
                    }
                    _ => (o, o),
                };
                list.push((idx as u32, false, lo, hi));
            }
            let gen = g.world.spatial_gen;
            let mut cells: rustc_hash::FxHashMap<(i32, i32), Vec<u32>> = Default::default();
            let mut always: Vec<u32> = Vec::new();
            for (pos, &(_, is_player, lo, hi)) in list.iter().enumerate() {
                let finite = lo.iter().chain(hi.iter()).all(|v| v.is_finite() && v.abs() < 1.0e7);
                if is_player || !finite {
                    always.push(pos as u32);
                    continue;
                }
                let (x0, x1) = ((lo[0] / FIND_CELL).floor() as i32, (hi[0] / FIND_CELL).floor() as i32);
                let (y0, y1) = ((lo[1] / FIND_CELL).floor() as i32, (hi[1] / FIND_CELL).floor() as i32);
                if x1 - x0 > 16 || y1 - y0 > 16 {
                    always.push(pos as u32);
                    continue;
                }
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        cells.entry((x, y)).or_default().push(pos as u32);
                    }
                }
            }
            g.find_cache = (gen, list);
            g.find_grid = (cells, always);
        }
        let (qlo, qhi) = match kind {
            0 => ([arg(0), arg(1)], [arg(3), arg(4)]),
            _ => {
                let r = arg(3).max(0.0).sqrt();
                ([arg(0) - r, arg(1) - r], [arg(0) + r, arg(1) + r])
            }
        };
        let qfinite = qlo.iter().chain(qhi.iter()).all(|v| v.is_finite() && v.abs() < 1.0e7);
        let span = if qfinite { (((qhi[0] / FIND_CELL).floor() - (qlo[0] / FIND_CELL).floor() + 1.0) * ((qhi[1] / FIND_CELL).floor() - (qlo[1] / FIND_CELL).floor() + 1.0)).max(0.0) } else { f64::INFINITY };
        let total = g.find_cache.1.len();
        let cand: Vec<u32> = if span <= 256.0 {
            FIND_BITS.with(|b| {
                let mut bits = b.borrow_mut();
                let words = total.div_ceil(64);
                bits.clear();
                bits.resize(words, 0u64);
                let mut set = |p: u32| bits[(p >> 6) as usize] |= 1u64 << (p & 63);
                for &p in &g.find_grid.1 {
                    set(p);
                }
                for x in (qlo[0] / FIND_CELL).floor() as i32..=(qhi[0] / FIND_CELL).floor() as i32 {
                    for y in (qlo[1] / FIND_CELL).floor() as i32..=(qhi[1] / FIND_CELL).floor() as i32 {
                        if let Some(v) = g.find_grid.0.get(&(x, y)) {
                            for &p in v {
                                set(p);
                            }
                        }
                    }
                }
                let mut c = Vec::with_capacity(64);
                for (w, &word) in bits.iter().enumerate() {
                    let mut m = word;
                    while m != 0 {
                        let t = m.trailing_zeros();
                        c.push((w as u32) * 64 + t);
                        m &= m - 1;
                    }
                }
                c
            })
        } else {
            (0..total as u32).collect()
        };
        let mut out = Vec::with_capacity(cand.len());
        for &pos in cand.iter() {
            let (idx, is_player, clo, chi) = g.find_cache.1[pos as usize];
            let (lo, hi) = if is_player {
                let i = idx as usize;
                let origin = match g.players.get(i - 1).and_then(|p| p.as_ref()) {
                    Some(p) => p.mv.origin,
                    None => match g.world.get(i, "m_vecOrigin") {
                        Some(Value::Vector(v)) => *v,
                        _ => continue,
                    },
                };
                let o = [origin[0] as f64, origin[1] as f64, origin[2] as f64];
                let (wmn, wmx, wang) = g.world.mins_maxs_ang(i);
                match (wmn, wmx) {
                    (Some(mn), Some(mx)) => {
                        let ang = wang.unwrap_or([0.0; 3]);
                        let (mn, mx) = ([mn[0] as f64, mn[1] as f64, mn[2] as f64], [mx[0] as f64, mx[1] as f64, mx[2] as f64]);
                        rotated_aabb(o, mn, mx, ang)
                    }
                    _ => (o, o),
                }
            } else {
                (clo, chi)
            };
            let hit = match kind {
                0 => hi[0] >= arg(0) && lo[0] <= arg(3) && hi[1] >= arg(1) && lo[1] <= arg(4) && hi[2] >= arg(2) && lo[2] <= arg(5),
                _ => {
                    let c = [arg(0), arg(1), arg(2)];
                    let mut d2 = 0.0;
                    for k in 0..3 {
                        let d = if c[k] < lo[k] { lo[k] - c[k] } else if c[k] > hi[k] { c[k] - hi[k] } else { 0.0 };
                        d2 += d * d;
                    }
                    d2 <= arg(3)
                }
            };
            if !hit {
                continue;
            }
            if kind == 2 {
                match cone_center(&g, idx as usize) {
                    Some(c) => {
                        let f = |x: f64| x as f32 as f64;
                        let (dx, dy, dz) = (f(c[0] as f64 - arg(0)), f(c[1] as f64 - arg(1)), f(c[2] as f64 - arg(2)));
                        let l = (dx * dx + dy * dy + dz * dz).sqrt();
                        if l == 0.0 || (dx * arg(4) + dy * arg(5) + dz * arg(6)) / l >= arg(7) {
                            out.push(idx);
                        }
                    }
                    None => out.push(idx | 0x8000_0000),
                }
                continue;
            }
            out.push(idx);
        }
        out
    }

    fn anim_op(&mut self, index: u32, op: u32, input: &[f64]) -> Vec<f64> {
        let mut g = self.0.lock();
        crate::anim::anim_op(&mut g, index as usize, op, input)
    }

    fn sound_list(&self) -> Vec<String> {
        self.0.lock().sounds.iter().map(|e| e.name.clone()).collect()
    }

    fn precache_table(&mut self, table: &str, name: &str) -> i32 {
        let mut g = self.0.lock();
        let Some(ti) = g.tables.tables.iter().position(|t| t.name == table) else { return -1 };
        if let Some(i) = g.tables.tables[ti].find(name) {
            return i as i32;
        }
        if name.is_empty() {
            return -1;
        }
        let tick = g.next_stamp();
        match g.tables.tables[ti].add(name, None, tick) {
            Ok(i) => i as i32,
            Err(_) => -1,
        }
    }

    fn brush_faces(&self, index: u32) -> Vec<gmod::engine::BrushFaceInfo> {
        let mut g = self.0.lock();
        let Some(model) = (if index == 0 { Some(0) } else { g.brush_of(index as usize) }) else { return Vec::new() };
        if let Some(f) = g.brush_faces.get(&model) {
            return f.as_ref().clone();
        }
        let Some(b) = g.bsp.clone() else { return Vec::new() };
        let faces: Vec<gmod::engine::BrushFaceInfo> = b
            .model_faces(model)
            .unwrap_or_default()
            .into_iter()
            .filter(|f| !f.displacement)
            .map(|f| gmod::engine::BrushFaceInfo { normal: f.normal, dist: f.dist, verts: f.verts, flags: f.flags, material: f.material })
            .collect();
        let arc = Arc::new(faces);
        g.brush_faces.insert(model, arc.clone());
        arc.as_ref().clone()
    }

    fn create_bot(&mut self, name: &str) -> Option<u32> {
        let mut g = self.0.lock();
        let slot = g.players.iter().position(|p| p.is_none())?;
        let t = g.player_template.clone()?;
        g.creation_id += 1;
        let user_id = g.next_user_id;
        g.next_user_id += 1;
        let curtime = g.curtime;
        let pd = PlayerData { index: slot as u32 + 1, user_id, name: name.to_string(), steam_id64: 0, address: "BOT".into(), bot: true, ping: 0, connect_time: curtime, signon: 6, ..Default::default() };
        g.players[slot] = Some(PlayerSlot::new(pd));
        gmod::userinfo_changed(slot + 1);
        let tick = (curtime / 0.015) as i32;
        g.spawn_player_core(slot, &t, tick);
        let data = crate::userinfo::encode(&crate::userinfo::PlayerInfo { name, user_id, steam_id: 0, fake: true, hltv: false, custom_files: [0; 4] });
        let stamp = g.next_stamp();
        if let Some(tb) = g.tables.tables.get_mut(TABLE_USERINFO) {
            let _ = tb.set_userdata(slot, Some(data), stamp);
        }
        Some(slot as u32 + 1)
    }

    fn pvs_test(&self, a: [f32; 3], b: [f32; 3], pas: bool) -> bool {
        let g = self.0.lock();
        let (Some(vis), Some(cm)) = (g.vis.as_ref(), g.collision.as_ref()) else { return true };
        let Some(ca) = cm.leaf_at(a).map(|l| l.cluster as i32).filter(|&c| c >= 0) else { return true };
        let Some(cb) = cm.leaf_at(b).map(|l| l.cluster as i32).filter(|&c| c >= 0) else { return true };
        let row = if pas { vis.pas_row(ca as usize) } else { vis.pvs_row(ca as usize) };
        match row {
            Some(r) => r.get((cb / 8) as usize).is_some_and(|x| x & (1 << (cb % 8)) != 0),
            None => true,
        }
    }

    fn table_string(&self, table: &str, index: i32) -> Option<String> {
        let g = self.0.lock();
        let t = g.tables.tables.iter().find(|t| t.name == table)?;
        t.get(usize::try_from(index).ok()?).map(|e| e.string.clone())
    }
}

fn arr_set(g: &mut Game, idx: usize, name: &str, v: &EVal) -> bool {
    let Some(e) = g.world.ents.get(idx).and_then(|e| e.as_ref()) else { return false };
    let def = &g.world.reg.classes[e.class];
    let Some(&pi) = def.index.get(name) else { return false };
    let prop = &def.flat[pi];
    if prop.kind != sendtable::PropType::Array {
        return false;
    }
    let max = prop.elements as usize;
    let float = prop.array_elem.as_ref().map(|el| el.kind == sendtable::PropType::Float).unwrap_or(false);
    let text = match v {
        EVal::Str(s) => s.clone(),
        _ => String::new(),
    };
    let items: Vec<Value> = text
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .take(max)
        .map(|s| if float { Value::Float(s.trim().parse().unwrap_or(0.0)) } else { Value::Int(s.trim().parse().unwrap_or(0)) })
        .collect();
    g.world.set(idx, name, Value::Array(std::sync::Arc::new(items)))
}

fn nw2_set(g: &mut Game, idx: usize, rest: &str, v: EVal) -> bool {
    let Some((ty, name)) = rest.split_once(':') else { return false };
    if name.is_empty() {
        return false;
    }
    let Some(ti) = g.tables.tables.iter().position(|t| t.name == "networkvars") else { return false };
    let key = match g.tables.tables[ti].find(name) {
        Some(i) => i,
        None => {
            if matches!(v, EVal::Nil) || ty == "del" {
                return true;
            }
            let tick = g.next_stamp();
            match g.tables.tables[ti].add(name, None, tick) {
                Ok(i) => i,
                Err(_) => return false,
            }
        }
    };
    if key >= 4096 {
        return false;
    }
    let f = |v: &EVal| match v {
        EVal::Float(f) => *f as f32,
        EVal::Int(i) => *i as f32,
        EVal::Bool(b) => *b as i32 as f32,
        _ => 0.0,
    };
    let nv = match (ty, &v) {
        (_, EVal::Nil) | ("del", _) => None,
        ("float", x) => Some(NwValue::Float(f(x))),
        ("int", x) => Some(NwValue::Int(match x {
            EVal::Int(i) => *i as i32,
            other => f(other) as i32,
        })),
        ("bool", x) => Some(NwValue::Bool(match x {
            EVal::Bool(b) => *b,
            other => f(other) != 0.0,
        })),
        ("vector", EVal::Vec(a)) => Some(NwValue::Vector(*a)),
        ("angle", EVal::Vec(a)) => Some(NwValue::Angle(*a)),
        ("entity", EVal::Int(i)) if *i >= 0 && g.world.ents.get(*i as usize).map(|e| e.is_some()).unwrap_or(false) => Some(NwValue::Entity(g.handle(*i as usize) as u32 & 0x7f_ffff)),
        ("entity", _) => Some(NwValue::Entity(0x7f_ffff)),
        ("string", EVal::Str(s)) => Some(NwValue::String(s.as_bytes().iter().take(511).copied().collect())),
        _ => return false,
    };
    let mut entries = match g.world.get(idx, "m_GMOD_DataTable") {
        Some(Value::GmodTable(t)) => t.as_ref().clone(),
        Some(_) => Vec::new(),
        None => return false,
    };
    let k = key as u16;
    match nv {
        Some(val) => match entries.iter_mut().find(|(ek, _)| *ek == k) {
            Some(slot) => {
                if slot.1 == val {
                    return true;
                }
                slot.1 = val;
            }
            None => entries.push((k, val)),
        },
        None => {
            let before = entries.len();
            entries.retain(|(ek, _)| *ek != k);
            if entries.len() == before {
                return true;
            }
        }
    }
    g.world.set(idx, "m_GMOD_DataTable", Value::GmodTable(Box::new(entries)))
}

#[derive(Default, Debug)]
pub struct PurgeStats {
    pub models: (usize, usize),
    pub shapes: (usize, usize),
    pub stale: usize,
}

impl Game {
    pub fn forget_entity_caches(&mut self, idx: usize) {
        self.brush_solidity.remove(&idx);
        self.brush_faces.remove(&idx);
        self.hull_cache.lock().unwrap().remove(&idx);
        if let Some(e) = self.solid_ent_cache.lock().unwrap().get_mut(idx) {
            *e = None;
        }
        if let Some(e) = self.touch_box_cache.get_mut(idx) {
            *e = None;
        }
        if let Some(e) = self.cluster_cache.entries.get_mut(idx) {
            *e = None;
        }
        self.anim.bone_cache.lock().remove(&idx);
    }

    pub fn purge(&mut self) -> PurgeStats {
        let mut st = PurgeStats::default();
        let live = |g: &Game, i: usize| g.world.ents.get(i).is_some_and(|e| e.is_some());
        let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
        for i in 0..self.world.ents.len() {
            if !live(self, i) {
                continue;
            }
            if let Some(m) = self.model_name(i) {
                used.insert(m.to_ascii_lowercase().replace('\\', "/"));
            }
        }
        let stale: Vec<usize> = self
            .brush_solidity
            .keys()
            .chain(self.brush_faces.keys())
            .chain(self.anim.ents.keys())
            .chain(self.anim.pstate.keys())
            .chain(self.classnames.keys())
            .chain(self.ent_fields.keys())
            .chain(self.ent_pos.keys())
            .chain(self.loop_sounds.keys())
            .copied()
            .filter(|&i| !live(self, i))
            .collect::<std::collections::BTreeSet<usize>>()
            .into_iter()
            .collect();
        st.stale = stale.len();
        for i in stale {
            self.forget_entity_caches(i);
            self.anim.ents.remove(&i);
            self.anim.pstate.remove(&i);
            self.classnames.remove(&i);
            self.ent_fields.remove(&i);
            self.ent_pos.remove(&i);
            self.loop_sounds.remove(&i);
            self.patch_waves.retain(|k, _| k.0 != i as i32);
        }
        self.hull_cache.lock().unwrap().retain(|i, _| self.world.ents.get(*i).is_some_and(|e| e.is_some()));
        self.anim.bone_cache.lock().retain(|i, _| self.world.ents.get(*i).is_some_and(|e| e.is_some()));
        self.solid_ent_cache.lock().unwrap().shrink_to_fit();
        self.solid_cache = None;
        {
            let mut mc = self.anim.models.lock();
            let before = mc.len();
            mc.retain_used(&used);
            st.models = (before, mc.len());
        }
        self.anim.by_mi.lock().clear();
        if let Some(p) = self.phys.as_mut() {
            let before = p.shapes.len();
            p.shapes.retain(|k, _| used.contains(k));
            st.shapes = (before, p.shapes.len());
        }
        st
    }
}

pub fn nocache_k(k: &str) -> bool {
    static N: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    match N.get_or_init(|| std::env::var("LEMNI_NOCACHE").ok()) {
        Some(v) => v == "1" || v.split(',').any(|x| x == k),
        None => false,
    }
}

pub(crate) fn idx_of_handle(h: i32) -> Option<usize> {
    let h = h as i64 & EHANDLE_INVALID;
    if h == EHANDLE_INVALID {
        None
    } else {
        Some((h & 0x1fff) as usize)
    }
}

fn player_get(g: &Game, idx: usize, key: &str) -> EVal {
    let slot = idx.wrapping_sub(1);
    let pl = if idx >= 1 { g.players.get(slot).and_then(|p| p.as_ref()) } else { None };
    match key {
        "activeweapon" => EVal::Int(pl.and_then(|p| p.active).map(|i| i as i64).unwrap_or(-1)),
        "hands" => EVal::Int(pl.and_then(|p| p.hands).map(|i| i as i64).unwrap_or(-1)),
        "weapons" => EVal::Str(pl.map(|p| p.weapons.iter().map(|w| w.to_string()).collect::<Vec<_>>().join(",")).unwrap_or_default()),
        "parent" => match g.world.get(idx, "moveparent") {
            Some(Value::Int(h)) if *h != 0 => EVal::Int(idx_of_handle(*h).map(|i| i as i64).unwrap_or(-1)),
            _ => EVal::Int(-1),
        },
        k => {
            if let Some(n) = k.strip_prefix("viewmodel:").and_then(|n| n.parse::<usize>().ok()) {
                return EVal::Int(pl.and_then(|p| p.viewmodels.get(n).copied()).filter(|&i| i > 0).map(|i| i as i64).unwrap_or(-1));
            }
            if let Some(n) = k.strip_prefix("ammo:").and_then(|n| n.parse::<usize>().ok()) {
                return match ammo_prop(n).and_then(|name| g.world.get(idx, name)) {
                    Some(Value::Int(v)) => EVal::Int(*v as i64),
                    _ => EVal::Int(0),
                };
            }
            EVal::Nil
        }
    }
}

fn player_set(g: &mut Game, idx: usize, key: &str, v: EVal) -> bool {
    let slot = idx.wrapping_sub(1);
    let target = match &v {
        EVal::Int(i) if *i >= 0 => Some(*i as usize),
        EVal::Float(f) if *f >= 0.0 => Some(*f as usize),
        _ => None,
    };
    let is_player = idx >= 1 && idx <= g.players.len() && g.players[slot].is_some();
    match key {
        "vmrest" if is_player => {
            g.create_viewmodels_rest(slot);
            true
        }
        "give" if is_player => target.map(|w| g.equip(slot, w)).unwrap_or(false),
        "strip" if is_player => {
            if let Some(w) = target {
                g.strip_weapon(slot, w);
            }
            true
        }
        "activeweapon" if is_player => {
            g.set_active_weapon(slot, target);
            true
        }
        "hands" if is_player => {
            let h = target.filter(|&t| g.world.ents.get(t).map(|e| e.is_some()).unwrap_or(false));
            let hv = match h {
                Some(t) => g.handle(t) as i32,
                None => EHANDLE_INVALID as i32,
            };
            g.world.set(idx, "m_Hands", Value::Int(hv));
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.hands = h;
            }
            true
        }
        "parent" => {
            let parent = target.filter(|&t| t != idx && g.world.ents.get(t).map(|e| e.is_some()).unwrap_or(false));
            let vec = |g: &Game, i: usize, n: &str| match g.world.get(i, n) {
                Some(Value::Vector(v)) => *v,
                _ => [0.0; 3],
            };
            let old_parent = match g.world.get(idx, "moveparent") {
                Some(Value::Int(h)) => idx_of_handle(*h),
                _ => None,
            };
            let _ = (old_parent, vec);
            let am = g.abs_matrix(idx);
            let mut pos = [am[0][3], am[1][3], am[2][3]];
            let mut ang = crate::ragdoll::matrix_angles(&am);
            let hv = match parent {
                Some(t) => {
                    let fx = match g.world.get(idx, "m_fEffects") {
                        Some(Value::Int(f)) => *f,
                        _ => 0,
                    };
                    let is_vm = g.world.ents[t].as_ref().map(|e| g.world.reg.classes[e.class].name == "CPredictedViewModel").unwrap_or(false);
                    if fx & crate::weapons::EF_BONEMERGE != 0 || is_vm {
                        pos = [0.0; 3];
                        ang = [0.0; 3];
                    } else {
                        let inv = mat_invert(&g.abs_matrix(t));
                        let mut lp = [0.0f32; 3];
                        for i in 0..3 {
                            lp[i] = inv[i][0] * pos[0] + inv[i][1] * pos[1] + inv[i][2] * pos[2] + inv[i][3];
                        }
                        ang = crate::ragdoll::matrix_angles(&mdl::anim::concat(&inv, &crate::ragdoll::angle_matrix(ang, [0.0; 3])));
                        pos = lp;
                    }
                    g.handle(t) as i32
                }
                None => EHANDLE_INVALID as i32,
            };
            g.world.set(idx, "m_vecOrigin", Value::Vector(pos));
            g.world.set(idx, "m_angRotation", Value::Vector(ang));
            g.world.set(idx, "moveparent", Value::Int(hv))
        }
        "weaponmodels" => {
            if let EVal::Str(s) = v {
                let mut it = s.splitn(2, '|');
                let vm = it.next().unwrap_or("").trim().to_string();
                let wm = it.next().unwrap_or("").trim().to_string();
                if !vm.is_empty() {
                    let i = g.precache(TABLE_MODELPRECACHE, &vm);
                    g.world.set(idx, "m_iViewModelIndex", Value::Int(i));
                }
                if !wm.is_empty() {
                    let i = g.precache(TABLE_MODELPRECACHE, &wm);
                    g.world.set(idx, "m_iWorldModelIndex", Value::Int(i));
                }
                return true;
            }
            false
        }
        k => {
            if let Some(n) = k.strip_prefix("ammo:").and_then(|n| n.parse::<usize>().ok()) {
                let val = match v {
                    EVal::Int(i) => i as i32,
                    EVal::Float(f) => f as i32,
                    _ => 0,
                };
                return ammo_prop(n).is_some_and(|name| g.world.set(idx, name, Value::Int(val.clamp(0, 9999))));
            }
            if let Some(name) = k.strip_prefix("prop:") {
                if let Some(val) = eval_for_prop(&g.world, idx, name, &v) {
                    return g.world.set(idx, name, val);
                }
            }
            if let Some(name) = k.strip_prefix("handle:") {
                let h = match target.filter(|&t| g.world.ents.get(t).map(|e| e.is_some()).unwrap_or(false)) {
                    Some(t) => g.handle(t) as i32,
                    None => EHANDLE_INVALID as i32,
                };
                return g.world.set(idx, name, Value::Int(h));
            }
            false
        }
    }
}

pub(crate) fn basis(a: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (sp, cp) = movement::sincos_deg(a[0]);
    let (sy, cy) = movement::sincos_deg(a[1]);
    let (sr, cr) = movement::sincos_deg_roll(a[2]);
    let f = [cp * cy, cp * sy, -sp];
    let r = [-sr * sp * cy + cr * sy, -sr * sp * sy - cr * cy, -sr * cp];
    let u = [cr * sp * cy + sr * sy, cr * sp * sy - sr * cy, cr * cp];
    (f, r, u)
}

fn mat_invert(m: &mdl::anim::Mat34) -> mdl::anim::Mat34 {
    let mut o = [[0.0f32; 4]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = m[j][i];
        }
    }
    for i in 0..3 {
        o[i][3] = -(o[i][0] * m[0][3] + o[i][1] * m[1][3] + o[i][2] * m[2][3]);
    }
    o
}

pub fn world_to_local(p: [f32; 3], origin: [f32; 3], ang: [f32; 3]) -> [f32; 3] {
    let d = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
    let (f, r, u) = basis(ang);
    let dot = |a: [f32; 3]| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
    [dot(f), -dot(r), dot(u)]
}

pub fn local_to_world(p: [f32; 3], origin: [f32; 3], ang: [f32; 3]) -> [f32; 3] {
    let (f, r, u) = basis(ang);
    let mut o = origin;
    for i in 0..3 {
        o[i] += f[i] * p[0] - r[i] * p[1] + u[i] * p[2];
    }
    o
}

fn player_life(g: &mut Game, idx: usize, key: &str, v: EVal) -> bool {
    let slot = idx.wrapping_sub(1);
    if !(idx >= 1 && idx <= g.players.len() && g.players[slot].is_some() && g.world.ents[idx].is_some()) {
        return false;
    }
    let geti = |g: &Game, n: &str| match g.world.get(idx, n) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    match key {
        "die" => {
            let fx = geti(g, "m_fEffects");
            g.world.set(idx, "m_lifeState", Value::Int(2));
            g.world.set(idx, "m_fEffects", Value::Int(fx | 8));
            g.world.set(idx, "deadflag", Value::Int(1));
            let sf = geti(g, "m_usSolidFlags");
            g.world.set(idx, "m_usSolidFlags", Value::Int(sf | 4));
            let t = g.curtime as f32;
            g.world.set(idx, "m_flDeathTime", Value::Float(t));
            if geti(g, "m_iHealth") > 0 {
                g.world.set(idx, "m_iHealth", Value::Int(0));
            }
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.mv.dead = true;
                p.damage_accum = 0.0;
            }
            g.set_active_weapon(slot, None);
            true
        }
        "respawn" => {
            let fx = geti(g, "m_fEffects");
            g.world.set(idx, "m_lifeState", Value::Int(0));
            g.reset_player_health(idx);
            g.world.set(idx, "m_fEffects", Value::Int(fx & !(crate::weapons::EF_NODRAW | 8)));
            g.world.set(idx, "deadflag", Value::Int(0));
            let sf = geti(g, "m_usSolidFlags");
            g.world.set(idx, "m_usSolidFlags", Value::Int(sf & !4));
            g.world.set(idx, "m_hRagdoll", Value::Int(EHANDLE_INVALID as i32));
            g.world.set(idx, "m_flFallVelocity", Value::Float(0.0));
            g.world.set(idx, "m_bDucked", Value::Int(0));
            g.world.set(idx, "m_iObserverMode", Value::Int(0));
            g.world.set(idx, "m_hObserverTarget", Value::Int(EHANDLE_INVALID as i32));
            let sf = geti(g, "m_usSolidFlags");
            g.world.set(idx, "m_usSolidFlags", Value::Int(sf & !crate::mapsim::FSOLID_NOT_SOLID));
            g.world.set(idx, "m_takedamage", Value::Int(2));
            g.world.set(idx, "m_iHideHUD", Value::Int(0));
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.mv.dead = false;
                p.mv.fall_velocity = 0.0;
                p.mv.velocity = [0.0; 3];
                p.mv.base_velocity = [0.0; 3];
                p.mv.movetype = movement::MOVETYPE_WALK;
                p.mv.flags &= !(movement::FL_FROZEN | movement::FL_DUCKING | movement::FL_ANIMDUCKING);
                p.damage_accum = 0.0;
            }
            g.sync_player_props(slot);
            true
        }
        "ragdoll" => {
            let force = match v {
                EVal::Vec(f) => f,
                _ => [0.0; 3],
            };
            if let Some(old) = g.players[slot].as_ref().and_then(|p| p.ragdoll) {
                if g.world.ents.get(old).map(|e| e.is_some()).unwrap_or(false) && g.classname(old) == "hl2mp_ragdoll" {
                    g.world.remove(old);
                    g.classnames.remove(&old);
                }
            }
            let min = g.players.len() + 1;
            let Some(r) = crate::mapents::spawn_with_template(g, "CHL2MPRagdoll", min) else { return false };
            g.classnames.insert(r, "hl2mp_ragdoll".into());
            g.netstr_pending.push("hl2mp_ragdoll");
            let ph = g.handle(idx) as i32;
            let model = geti(g, "m_nModelIndex");
            let (origin, vel) = match &g.players[slot] {
                Some(p) => (p.mv.origin, p.mv.velocity),
                None => ([0.0; 3], [0.0; 3]),
            };
            g.world.set(r, "m_hPlayer", Value::Int(ph));
            g.world.set(r, "m_nModelIndex", Value::Int(model));
            g.world.set(r, "m_vecRagdollOrigin", Value::Vector(origin));
            g.set_origin(r, origin);
            g.world.set(r, "m_vecRagdollVelocity", Value::Vector(vel));
            g.world.set(r, "m_vecForce", Value::Vector(force));
            g.world.set(r, "m_nForceBone", Value::Int(0));
            let rh = g.handle(r) as i32;
            g.world.set(idx, "m_hRagdoll", Value::Int(rh));
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.ragdoll = Some(r);
            }
            true
        }
        "fixangle" => {
            if let EVal::Vec(a) = v {
                if let Some(Some(p)) = g.players.get_mut(slot) {
                    p.viewangles = a;
                    p.fixangle = true;
                }
                g.world.set(idx, "m_angEyeAngles[0]", Value::Float(a[0]));
                g.world.set(idx, "m_angEyeAngles[1]", Value::Float(a[1]));
                g.outbox.push(EngineCmd::FixAngle { index: idx as u32, angles: a });
                return true;
            }
            false
        }
        _ => false,
    }
}

pub fn player_move_prop(g: &mut Game, idx: usize, key: &str, v: Option<EVal>) -> Option<EVal> {
    let slot = idx.checked_sub(1)?;
    let p = g.players.get_mut(slot)?.as_mut()?;
    let f = |v: &EVal| match v {
        EVal::Float(f) => *f as f32,
        EVal::Int(i) => *i as f32,
        _ => 0.0,
    };
    let (prop, cur): (&[&str], f32) = match key {
        "speed_walk" => (&["m_fWalkSpeed"], p.speeds.walk),
        "speed_run" => (&["m_fSprintSpeed"], p.speeds.run),
        "speed_slowwalk" => (&["m_fSlowWalkSpeed"], p.speeds.slow_walk),
        "speed_crouch" => (&["m_fCrouchedWalkSpeed"], p.speeds.crouched_mul),
        "jumppower" => (&["m_JumpPower"], p.speeds.jump_power),
        "gravityscale" => (&["m_flGravity"], p.mv.gravity_scale),
        "laggedmove" => (&["m_flLaggedMovementValue"], 1.0),
        _ => return None,
    };
    let Some(v) = v else { return Some(EVal::Float(cur as f64)) };
    let x = f(&v);
    if !x.is_finite() {
        return Some(EVal::Bool(false));
    }
    match key {
        "speed_walk" => p.speeds.walk = x.max(0.0),
        "speed_run" => p.speeds.run = x.max(0.0),
        "speed_slowwalk" => p.speeds.slow_walk = x.max(0.0),
        "speed_crouch" => p.speeds.crouched_mul = x.clamp(0.0, 1.0),
        "jumppower" => p.speeds.jump_power = x.max(0.0),
        "gravityscale" => p.mv.gravity_scale = x,
        _ => {}
    }
    for name in prop {
        g.world.set(idx, name, Value::Float(x));
    }
    if key == "speed_run" || key == "speed_walk" {
        let ms = g.players[slot].as_ref().map(|p| p.speeds.run.max(p.speeds.walk)).unwrap_or(x);
        g.world.set(idx, "m_flMaxspeed", Value::Float(ms));
    }
    Some(EVal::Bool(true))
}

impl Game {
    pub fn reset_player_health(&mut self, idx: usize) {
        self.world.set(idx, "m_iMaxHealth", Value::Int(100));
        self.world.set(idx, "m_iHealth", Value::Int(100));
    }

    pub fn spawn_player_core(&mut self, slot: usize, t: &world::Ent, _tick: i32) {
        let idx = slot + 1;
        self.world.clone_entity(t, idx);
        self.world.set(idx, "m_iMaxHealth", Value::Int(0));
        self.world.set(idx, "m_iHealth", Value::Int(0));
        self.classnames.insert(idx, "player".into());
        let spawn = if self.spawns.is_empty() { ([0.0, 0.0, 64.0], 0.0) } else { self.spawns[(rand::random::<u32>() as usize) % self.spawns.len()] };
        if let Some(Some(p)) = self.players.get_mut(slot) {
            p.mv = movement::MoveState { origin: spawn.0, tick_base: 0, hulls: p.mv.hulls, ..Default::default() };
            p.viewangles = [0.0, spawn.1, 0.0];
            p.last_cmd = 0;
        }
        self.sync_player_props(slot);
        self.remove_player_children(slot);
        self.create_viewmodels(slot);
    }

    pub fn load_duck_params(&mut self, slot: usize) {
        let idx = slot + 1;
        let f = |w: &World, k: &str| match w.get(idx, k) {
            Some(Value::Float(v)) => Some(*v),
            _ => None,
        };
        let v = |w: &World, k: &str| match w.get(idx, k) {
            Some(Value::Vector(v)) => Some(v[2]),
            _ => None,
        };
        let ds = f(&self.world, "m_fDuckSpeed");
        let us = f(&self.world, "m_fUnDuckSpeed");
        let vs = v(&self.world, "m_ViewOffset");
        let vd = v(&self.world, "m_ViewOffsetDucked");
        if let Some(Some(p)) = self.players.get_mut(slot) {
            if let Some(x) = ds.filter(|x| *x > 0.0) {
                p.mv.duck_speed = x;
            }
            if let Some(x) = us.filter(|x| *x > 0.0) {
                p.mv.unduck_speed = x;
            }
            if let Some(x) = vs.filter(|x| *x > 0.0) {
                p.mv.view_stand = x;
            }
            if let Some(x) = vd.filter(|x| *x > 0.0) {
                p.mv.view_duck = x;
            }
            if !p.mv.ducking {
                p.mv.view_z = if p.mv.ducked() { p.mv.view_duck } else { p.mv.view_stand };
            }
        }
    }

    pub fn get_angles(&self, idx: usize) -> [f32; 3] {
        match self.world.get(idx, "m_angRotation") {
            Some(Value::Vector(v)) => *v,
            _ if self.world.get(idx, "m_angRotation[0]").is_none() => self.ent_pos.get(&idx).map(|p| p[1]).unwrap_or([0.0; 3]),
            _ => {
                let f = |n: &str| match self.world.get(idx, n) {
                    Some(Value::Float(x)) => *x,
                    _ => 0.0,
                };
                [f("m_angRotation[0]"), f("m_angRotation[1]"), f("m_angRotation[2]")]
            }
        }
    }

    pub fn set_player_angles(&mut self, idx: usize, a: [f32; 3]) {
        self.ent_pos.entry(idx).or_insert([[0.0; 3]; 2])[1] = a;
    }

    pub fn set_angles(&mut self, idx: usize, a: [f32; 3]) -> bool {
        if self.world.set(idx, "m_angRotation", Value::Vector(a)) {
            return true;
        }
        let mut ok = false;
        for (k, n) in ["m_angRotation[0]", "m_angRotation[1]", "m_angRotation[2]"].iter().enumerate() {
            ok |= self.world.set(idx, n, Value::Float(a[k]));
        }
        if !ok && self.world.ents.get(idx).map(|e| e.is_some()).unwrap_or(false) {
            self.ent_pos.entry(idx).or_insert([[0.0; 3]; 2])[1] = a;
            self.world.spatial_gen += 1;
            return true;
        }
        ok
    }

    pub fn move_parent(&self, idx: usize) -> Option<usize> {
        match self.world.get(idx, "moveparent") {
            Some(Value::Int(h)) => self.resolve_move_parent(idx, *h),
            _ => None,
        }
    }

    pub(crate) fn resolve_move_parent(&self, idx: usize, handle: i32) -> Option<usize> {
        if handle == 0 {
            return None;
        }
        idx_of_handle(handle).filter(|&p| p != idx && self.world.ents.get(p).is_some_and(Option::is_some))
    }

    fn local_origin_of(&self, idx: usize) -> [f32; 3] {
        if idx >= 1 && idx <= self.players.len() {
            if let Some(Some(p)) = self.players.get(idx - 1) {
                return p.mv.origin;
            }
        }
        self.get_origin_local(idx)
    }

    pub fn abs_matrix(&self, idx: usize) -> mdl::anim::Mat34 {
        let mut m = crate::ragdoll::angle_matrix(self.get_angles(idx), self.local_origin_of(idx));
        let mut cur = idx;
        for _ in 0..8 {
            let Some(p) = self.move_parent(cur) else { break };
            let pm = crate::ragdoll::angle_matrix(self.get_angles(p), self.local_origin_of(p));
            m = mdl::anim::concat(&pm, &m);
            cur = p;
        }
        m
    }

    pub fn abs_angles(&self, idx: usize) -> [f32; 3] {
        if self.move_parent(idx).is_none() {
            return self.get_angles(idx);
        }
        crate::ragdoll::matrix_angles(&self.abs_matrix(idx))
    }

    pub fn world_to_parent(&self, idx: usize, pos: Option<[f32; 3]>, ang: Option<[f32; 3]>) -> ([f32; 3], [f32; 3]) {
        let Some(p) = self.move_parent(idx) else { return (pos.unwrap_or([0.0; 3]), ang.unwrap_or([0.0; 3])) };
        let pm = self.abs_matrix(p);
        let inv = mat_invert(&pm);
        let lp = pos.map(|v| {
            let mut o = [0.0f32; 3];
            for i in 0..3 {
                o[i] = inv[i][0] * v[0] + inv[i][1] * v[1] + inv[i][2] * v[2] + inv[i][3];
            }
            o
        });
        let la = ang.map(|a| crate::ragdoll::matrix_angles(&mdl::anim::concat(&inv, &crate::ragdoll::angle_matrix(a, [0.0; 3]))));
        (lp.unwrap_or([0.0; 3]), la.unwrap_or([0.0; 3]))
    }

    pub fn set_origin(&mut self, idx: usize, o: [f32; 3]) -> bool {
        if self.world.set(idx, "m_vecOrigin", Value::Vector(o)) {
            return true;
        }
        if self.world.ents.get(idx).map(|e| e.is_some()).unwrap_or(false) {
            self.ent_pos.entry(idx).or_insert([[0.0; 3]; 2])[0] = o;
            return true;
        }
        false
    }

    pub fn get_origin_local(&self, idx: usize) -> [f32; 3] {
        match self.world.get(idx, "m_vecOrigin") {
            Some(Value::Vector(v)) => *v,
            Some(_) => [0.0; 3],
            None => self.ent_pos.get(&idx).map(|p| p[0]).unwrap_or([0.0; 3]),
        }
    }

    pub fn touch_simtime(&mut self, idx: usize) {
        let tick = self.world.tick as i64;
        let ent_mod = (idx as i64) % 32;
        let base = 100 * ((tick - ent_mod) / 100);
        let v = ((tick - base).max(0) & 0xff) as i32;
        self.world.set(idx, "m_flSimulationTime", Value::Int(v));
    }

    fn animtime_value(&self, idx: usize) -> i32 {
        let tick = self.world.tick as i64;
        let ent_mod = (idx as i64) % 32;
        let base = 100 * ((tick - ent_mod) / 100);
        ((tick - base).max(0) & 0xff) as i32
    }

    pub fn touch_animtime(&mut self, idx: usize) {
        let v = self.animtime_value(idx);
        self.world.set(idx, "m_flAnimTime", Value::Int(v));
        self.world.set(idx, "m_flSimulationTime", Value::Int(v));
    }

    pub fn touch_weapon_animtime(&mut self, idx: usize) {
        let v = self.animtime_value(idx);
        self.world.set(idx, "m_flAnimTime", Value::Int(v));
    }
}

const FIND_CELL: f64 = 256.0;

thread_local! {
    static FIND_BITS: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn cone_center(g: &Game, idx: usize) -> Option<[f32; 3]> {
    if idx == 0 || idx <= g.players.len() {
        return None;
    }
    let (o, parent) = g.world.origin_and_parent(idx)?;
    if parent.is_some() {
        return None;
    }
    let (mn, mx, ang) = g.world.mins_maxs_ang(idx);
    let (mn, mx, ang) = (mn?, mx?, ang?);
    let f = |x: f64| x as f32 as f64;
    let lx = f(mn[0] as f64 + mx[0] as f64) * 0.5;
    let ly = f(mn[1] as f64 + mx[1] as f64) * 0.5;
    let lz = f(mn[2] as f64 + mx[2] as f64) * 0.5;
    if lx == 0.0 && ly == 0.0 && lz == 0.0 {
        return Some(o);
    }
    const RAD: f64 = std::f64::consts::PI / 180.0;
    let (pa, ya, ra) = (ang[0] as f64 * RAD, ang[1] as f64 * RAD, ang[2] as f64 * RAD);
    let (sp, cp, sy, cy, sr, cr) = (pa.sin(), pa.cos(), ya.sin(), ya.cos(), ra.sin(), ra.cos());
    let c = [cp * cy, sp * sr * cy - cr * sy, sp * cr * cy + sr * sy, cp * sy, sp * sr * sy + cr * cy, sp * cr * sy - sr * cy, -sp, sr * cp, cr * cp];
    let (px, py, pz) = (o[0] as f64, o[1] as f64, o[2] as f64);
    Some([(px + c[0] * lx + c[1] * ly + c[2] * lz) as f32, (py + c[3] * lx + c[4] * ly + c[5] * lz) as f32, (pz + c[6] * lx + c[7] * ly + c[8] * lz) as f32])
}

fn rotated_aabb(o: [f64; 3], mn: [f64; 3], mx: [f64; 3], ang: [f32; 3]) -> ([f64; 3], [f64; 3]) {
    if ang == [0.0; 3] {
        return ([o[0] + mn[0], o[1] + mn[1], o[2] + mn[2]], [o[0] + mx[0], o[1] + mx[1], o[2] + mx[2]]);
    }
    let (sp, cp) = (ang[0] as f64).to_radians().sin_cos();
    let (sy, cy) = (ang[1] as f64).to_radians().sin_cos();
    let (sr, cr) = (ang[2] as f64).to_radians().sin_cos();
    let m = [
        [cp * cy, sr * sp * cy - cr * sy, cr * sp * cy + sr * sy],
        [cp * sy, sr * sp * sy + cr * cy, cr * sp * sy - sr * cy],
        [-sp, sr * cp, cr * cp],
    ];
    let c = [(mn[0] + mx[0]) * 0.5, (mn[1] + mx[1]) * 0.5, (mn[2] + mx[2]) * 0.5];
    let e = [(mx[0] - mn[0]) * 0.5, (mx[1] - mn[1]) * 0.5, (mx[2] - mn[2]) * 0.5];
    let mut lo = [0.0; 3];
    let mut hi = [0.0; 3];
    for i in 0..3 {
        let wc = o[i] + m[i][0] * c[0] + m[i][1] * c[1] + m[i][2] * c[2];
        let we = m[i][0].abs() * e[0] + m[i][1].abs() * e[1] + m[i][2].abs() * e[2];
        lo[i] = wc - we;
        hi[i] = wc + we;
    }
    (lo, hi)
}

fn ammo_prop(n: usize) -> Option<&'static str> {
    static NAMES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| (0..=u8::MAX).map(|i| format!("m_iAmmo.{i:03}")).collect()).get(n).map(|s| s.as_str())
}
