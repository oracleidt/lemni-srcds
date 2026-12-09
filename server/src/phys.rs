use crate::game::{Game, TABLE_MODELPRECACHE};
use physics::{BodyId, BodyParams, CollisionShape, ConstraintId, ConstraintParams, ContactEvent, MotionType, PhyFile, PhysWorld, SurfaceProps};
use sendtable::Value;
type HashMap<K, V> = std::collections::HashMap<K, V, rustc_hash::FxBuildHasher>;
use std::sync::Arc;

pub(crate) struct PhysicsFields {
    parent: usize,
    owner: usize,
    life_state: usize,
    move_type: usize,
    solid_type: usize,
    solid_flags: usize,
    collision_group: usize,
}

impl PhysicsFields {
    pub(crate) fn new(class: &sendtable::ServerClassDef) -> Self {
        let slot = |name| class.index.get(name).copied().unwrap_or(usize::MAX);
        Self {
            parent: slot("moveparent"),
            owner: slot("m_hOwnerEntity"),
            life_state: slot("m_lifeState"),
            move_type: slot("movetype"),
            solid_type: slot("m_nSolidType"),
            solid_flags: slot("m_usSolidFlags"),
            collision_group: slot("m_CollisionGroup"),
        }
    }

    fn integer(entity: &world::Ent, slot: usize) -> Option<i32> {
        match entity.values.get(slot) {
            Some(Value::Int(value)) => Some(*value),
            _ => None,
        }
    }

    fn number(entity: &world::Ent, slot: usize) -> i32 {
        match entity.values.get(slot) {
            Some(Value::Int(value)) => *value,
            Some(Value::Float(value)) => *value as i32,
            _ => 0,
        }
    }

    pub(crate) fn collision(&self, entity: &world::Ent) -> [i32; 3] {
        [self.solid_type, self.solid_flags, self.collision_group].map(|slot| Self::number(entity, slot))
    }

    pub(crate) fn life_state(&self, entity: &world::Ent) -> i32 {
        Self::number(entity, self.life_state)
    }
}

#[derive(Clone)]
pub struct ShapeInfo {
    pub shape: Arc<CollisionShape>,
    pub surfaceprop: String,
    pub params: BodyParams,
    pub volume: f32,
    pub area: f32,
}

pub struct PhysState {
    pub world: PhysWorld,
    pub bodies: HashMap<usize, (BodyId, u32)>,
    pub shapes: HashMap<String, Option<ShapeInfo>>,
    pub constraints: HashMap<usize, (ConstraintId, u32)>,
    pub pending_offset: HashMap<usize, [f32; 3]>,
    pub pending_material: HashMap<usize, String>,
    pub contacts: Vec<ContactEvent>,
    pub broken: Vec<usize>,
    pub ragdolls: HashMap<usize, crate::ragdoll::Ragdoll>,
    pub volumes: HashMap<usize, f32>,
    pub areas: HashMap<usize, f32>,
    pub surface_data_seen: usize,
    pub last_sv_gravity: f32,
    pub psi_accum: f32,
    pub shadows: std::collections::HashSet<usize, rustc_hash::FxBuildHasher>,
    pub mshadows: std::collections::HashSet<usize, rustc_hash::FxBuildHasher>,
    pub lua_shadows: std::collections::HashSet<usize, rustc_hash::FxBuildHasher>,
    pub held: std::collections::HashSet<usize, rustc_hash::FxBuildHasher>,
    pub owner_nc: HashMap<usize, (usize, BodyId, BodyId)>,
    pub pre_key: (u64, u64, usize, usize, usize, usize, usize),
    pub pre_parented: std::collections::HashSet<usize, rustc_hash::FxBuildHasher>,
    pub(crate) player_collision: HashMap<usize, (u32, BodyId, bool, i32)>,
    pub user_off: std::collections::HashSet<usize, rustc_hash::FxBuildHasher>,
    pub ns_applied: std::collections::HashSet<usize, rustc_hash::FxBuildHasher>,
}

pub fn load_surface_props(vfs: Option<&vfs::Vfs>) -> SurfaceProps {
    let mut s = SurfaceProps::new();
    let Some(vfs) = vfs else { return s };
    let read = |p: &str| vfs.read(p, vfs::PathId::Game).map(|d| String::from_utf8_lossy(&d).into_owned());
    let mut files: Vec<String> = Vec::new();
    if let Some(m) = read("scripts/surfaceproperties_manifest.txt") {
        for b in physics::parse_kv(&m) {
            files.extend(b.pairs.iter().filter(|(k, _)| k.eq_ignore_ascii_case("file")).map(|(_, v)| v.replace('\\', "/")));
        }
    }
    if files.is_empty() {
        files.push("scripts/surfaceproperties.txt".into());
    }
    for f in files {
        if let Some(t) = read(&f) {
            s.parse(&t);
        }
    }
    s
}

fn unpatched_material(name: &str) -> Option<String> {
    let n = name.replace('\\', "/").to_ascii_lowercase();
    let n = n.strip_prefix("materials/").unwrap_or(&n);
    let rest = n.strip_prefix("maps/")?;
    let (_, mut base) = rest.split_once('/')?;
    if let Some(b) = base.strip_suffix("_wvt_patch") {
        return Some(b.to_string());
    }
    for _ in 0..3 {
        let (head, tail) = base.rsplit_once('_')?;
        if tail.trim_start_matches('-').parse::<i32>().is_err() {
            return None;
        }
        base = head;
    }
    Some(base.to_string())
}

fn vmt_surfaceprop(vfs: &vfs::Vfs, name: &str, depth: u32) -> Option<String> {
    vmt_key(vfs, name, depth, "$surfaceprop")
}

fn vmt_key(vfs: &vfs::Vfs, name: &str, depth: u32, key: &str) -> Option<String> {
    if depth > 4 {
        return None;
    }
    let mut path = name.replace('\\', "/").to_ascii_lowercase();
    if !path.starts_with("materials/") {
        path = format!("materials/{path}");
    }
    if !path.ends_with(".vmt") {
        path.push_str(".vmt");
    }
    let Some(data) = vfs.read(&path, vfs::PathId::Game) else {
        let base = unpatched_material(name)?;
        return vmt_key(vfs, &base, depth + 1, key);
    };
    let text = String::from_utf8_lossy(&data);
    let blocks = physics::parse_kv(&text);
    fn find(b: &physics::KvBlock, key: &str) -> Option<String> {
        if let Some(v) = b.get(key) {
            return Some(v.to_string());
        }
        b.children.iter().find_map(|c| find(c, key))
    }
    for b in &blocks {
        if let Some(v) = find(b, key) {
            return Some(v);
        }
    }
    let first = blocks.first()?;
    if first.name.eq_ignore_ascii_case("patch") {
        let inc = first.get("include")?.to_string();
        return vmt_key(vfs, &inc, depth + 1, key);
    }
    None
}

impl PhysState {
    pub fn new(b: &bsp::Bsp, gravity: f32, vfs: Option<&vfs::Vfs>) -> Self {
        let mut world = PhysWorld::new();
        world.set_gravity([0.0, 0.0, -gravity]);
        let t = std::time::Instant::now();
        world.set_surfaces(load_surface_props(vfs));
        match physics::BspCollision::build(b) {
            Ok(col) => {
                let mut cache: HashMap<String, u16> = HashMap::default();
                let table: Vec<u16> = col
                    .texinfo_names
                    .iter()
                    .map(|n| {
                        let key = n.to_ascii_lowercase();
                        if let Some(&s) = cache.get(&key) {
                            return s;
                        }
                        let s = vfs.and_then(|v| vmt_surfaceprop(v, &key, 0)).map(|sp| world.surfaces().index_of(&sp)).unwrap_or(0);
                        cache.insert(key, s);
                        s
                    })
                    .collect();
                let mut cache2: HashMap<String, u16> = HashMap::default();
                let table2: Vec<u16> = col
                    .texinfo_names
                    .iter()
                    .map(|n| {
                        let key = n.to_ascii_lowercase();
                        if let Some(&s) = cache2.get(&key) {
                            return s;
                        }
                        let s = vfs.and_then(|v| vmt_key(v, &key, 0, "$surfaceprop2")).map(|sp| world.surfaces().index_of(&sp)).unwrap_or(0);
                        cache2.insert(key, s);
                        s
                    })
                    .collect();
                tracing::info!("physics: {}/{} texinfos have a surfaceprop", table.iter().filter(|s| **s != 0).count(), table.len());
                world.load_bsp_collision_surfaces(col, table, table2);
            }
            Err(e) => tracing::warn!("physics: map collision failed: {e}"),
        }
        tracing::info!("physics world built in {:?} ({} surfaceprops, {} world colliders)", t.elapsed(), world.surfaces().len(), world.world_collider_count());
        Self {
            world,
            bodies: HashMap::default(),
            shapes: HashMap::default(),
            constraints: HashMap::default(),
            pending_offset: HashMap::default(),
            pending_material: HashMap::default(),
            contacts: Vec::new(),
            broken: Vec::new(),
            ragdolls: HashMap::default(),
            volumes: HashMap::default(),
            areas: HashMap::default(),
            surface_data_seen: 0,
            last_sv_gravity: f32::NAN,
            psi_accum: 0.0,
            shadows: Default::default(),
            mshadows: Default::default(),
            lua_shadows: Default::default(),
            held: Default::default(),
            owner_nc: HashMap::default(),
            pre_key: (u64::MAX, 0, 0, 0, 0, 0, 0),
            pre_parented: Default::default(),
            player_collision: HashMap::default(),
            user_off: Default::default(),
            ns_applied: Default::default(),
        }
    }
}

pub fn solid_body_params(p: Option<&physics::SolidParams>, solid: Option<&physics::PhySolid>, surfaces: &SurfaceProps, mass: f32) -> BodyParams {
    let mut bp = BodyParams { mass, ..Default::default() };
    if let Some(p) = p {
        bp.damping = p.damping;
        bp.rot_damping = p.rotdamping;
        bp.inertia_scale = if p.inertia > 0.0 { p.inertia } else { 1.0 };
        bp.rot_inertia_limit = p.rot_inertia_limit;
        bp.drag = p.drag;
        bp.surface = surfaces.index_of(&p.surfaceprop);
        bp.mass_center = p.mass_center_override;
    }
    if let Some(s) = solid {
        if s.rotation_inertia.iter().all(|v| *v > 0.0) {
            bp.unit_inertia = Some(s.rotation_inertia);
        }
        if bp.mass_center.is_none() && !s.convexes.is_empty() {
            bp.mass_center = Some(s.mass_center);
        }
        if s.drag_axis_areas.iter().all(|v| *v > 0.0 && *v <= 1.5) {
            bp.ortho_areas = s.drag_axis_areas;
        }
    }
    bp
}

fn getv(g: &Game, idx: usize, n: &str) -> [f32; 3] {
    match g.world.get(idx, n) {
        Some(Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

fn geti(g: &Game, idx: usize, n: &str) -> i32 {
    match g.world.get(idx, n) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

impl Game {
    pub fn model_name(&self, idx: usize) -> Option<String> {
        let mi = geti(self, idx, "m_nModelIndex");
        if mi <= 0 {
            return None;
        }
        self.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(mi as usize)).map(|e| e.string.clone())
    }

    pub fn phys_shape(&mut self, model: &str) -> Option<ShapeInfo> {
        let key = model.to_ascii_lowercase().replace('\\', "/");
        if let Some(s) = self.phys.as_ref().and_then(|p| p.shapes.get(&key)) {
            return s.clone();
        }
        let vfs = self.vfs.clone()?;
        let surfaces = self.phys.as_ref().map(|p| p.world.surfaces().clone()).unwrap_or_default();
        let info = (|| {
            let phy_path = format!("{}.phy", key.strip_suffix(".mdl").unwrap_or(&key));
            let data = vfs.read(&phy_path, vfs::PathId::Game)?;
            let phy = PhyFile::parse(&data).ok()?;
            if phy.solids.is_empty() {
                return None;
            }
            let single = phy.solids.len() == 1;
            let shape = if single { CollisionShape::from_phy_solid(&phy.solids[0]) } else { CollisionShape::convex_hulls(phy.solids.iter().flat_map(|s| s.convexes.iter().cloned()).collect()) };
            if !shape.is_valid() {
                return None;
            }
            let mass: f32 = phy.params.iter().map(|p| p.mass).sum::<f32>().max(0.0);
            let mass = if mass > 0.0 { mass } else { 50.0 };
            let first = phy.solid_params(0).or(phy.params.first());
            let surfaceprop = first.map(|p| p.surfaceprop.clone()).unwrap_or_else(|| "default".into());
            let params = solid_body_params(first, if single { phy.solids.first() } else { None }, &surfaces, mass);
            let used = if single { &phy.solids[..1] } else { &phy.solids[..] };
            let mut volume = 0.0f32;
            let mut area = 0.0f32;
            for solid in used {
                volume += solid.stock_volume();
                area += solid.stock_surface_area();
            }
            if volume <= 0.0 {
                volume = phy.params.iter().map(|p| p.volume).sum::<f32>();
            }
            Some(ShapeInfo { shape: Arc::new(shape), surfaceprop, params, volume, area })
        })();
        if let Some(p) = self.phys.as_mut() {
            p.shapes.insert(key, info.clone());
        }
        info
    }

    pub fn phys_model_trace_hull(&self, idx: usize, body: BodyId) -> Option<physics::BodyHull> {
        let model = self.model_name(idx)?.to_ascii_lowercase().replace('\\', "/");
        let p = self.phys.as_ref()?;
        let shape = &p.shapes.get(&model)?.as_ref()?.shape;
        p.world.body_hull_for_shape(body, shape)
    }

    pub fn phys_surface_index(&self, idx: usize) -> i32 {
        let Some(p) = self.phys.as_ref() else { return 0 };
        if let Some(b) = self.phys_body(idx) {
            return p.world.surface_of(b) as i32;
        }
        let m = self.model_name(idx).unwrap_or_default().to_ascii_lowercase();
        p.shapes.get(&m).and_then(|s| s.as_ref()).map(|s| p.world.surfaces().index_of(&s.surfaceprop) as i32).unwrap_or(0)
    }

    pub fn phys_state(&self, idx: usize) -> i32 {
        let Some(p) = self.phys.as_ref() else { return -1 };
        if self.is_ragdoll(idx) {
            return -1;
        }
        match self.phys_body(idx) {
            Some(_) if p.mshadows.contains(&idx) && p.lua_shadows.contains(&idx) => 3,
            Some(_) if p.mshadows.contains(&idx) => 15,
            Some(b) => 1 | if p.world.is_motion_enabled(b) { 2 } else { 0 } | if p.world.is_asleep(b) { 4 } else { 0 },
            None => 0,
        }
    }

    pub fn phys_body(&self, idx: usize) -> Option<BodyId> {
        let p = self.phys.as_ref()?;
        let (b, serial) = p.bodies.get(&idx)?;
        let e = self.world.ents.get(idx)?.as_ref()?;
        if e.serial != *serial {
            return None;
        }
        Some(*b)
    }

    pub fn phys_object_body(&self, idx: usize, bone: usize) -> Option<BodyId> {
        if bone > 0 {
            return self.phys_ragdoll_body(idx, bone);
        }
        if let Some(body) = self.phys_body(idx).or_else(|| self.phys_ragdoll_body(idx, 0)) {
            return Some(body);
        }
        let player = self.players.get(idx.checked_sub(1)?)?.as_ref()?;
        let entity = self.world.ents.get(idx)?.as_ref()?;
        if player.vphys.serial != entity.serial {
            return None;
        }
        let body = player.vphys.body?;
        self.phys.as_ref()?.world.is_valid(body).then_some(body)
    }

    fn noclip_player_shadow(&self, idx: usize, body: BodyId) -> Option<&crate::game::PlayerSlot> {
        let player = self.players.get(idx.checked_sub(1)?)?.as_ref()?;
        (player.vphys.body == Some(body) && player.mv.movetype == movement::MOVETYPE_NOCLIP).then_some(player)
    }

    pub fn phys_object_velocity(&self, idx: usize, body: BodyId) -> Option<[f32; 3]> {
        if let Some(player) = self.noclip_player_shadow(idx, body) {
            return Some(player.mv.velocity);
        }
        self.phys.as_ref()?.world.get_velocity(body)
    }

    pub fn phys_remove(&mut self, idx: usize) {
        self.phys_remove_ragdoll(idx);
        if let Some(p) = self.phys.as_mut() {
            if let Some((b, _)) = p.bodies.remove(&idx) {
                p.world.remove_body(b);
            }
            p.player_collision.remove(&idx);
            p.ns_applied.remove(&idx);
            p.user_off.remove(&idx);
            if let Some((c, _)) = p.constraints.remove(&idx) {
                p.world.remove_constraint(c);
            }
            p.volumes.remove(&idx);
            p.areas.remove(&idx);
            p.shadows.remove(&idx);
            p.mshadows.remove(&idx);
        }
    }

    fn model_surfaceprop(&mut self, idx: usize) -> Option<String> {
        let model = self.model_name(idx)?;
        self.phys_shape(&model).map(|s| s.surfaceprop)
    }

    pub fn phys_create(&mut self, idx: usize, kind: &str, arg: [f32; 3], motion: bool) -> bool {
        if self.phys.is_none() || self.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
            return false;
        }
        self.phys_remove(idx);
        let pos = getv(self, idx, "m_vecOrigin");
        let ang = self.get_angles(idx);
        let serial = self.world.ents[idx].as_ref().map(|e| e.serial).unwrap_or(0);
        let material = self.phys.as_mut().and_then(|p| p.pending_material.remove(&idx)).filter(|m| !m.is_empty());
        let density_mass = |g: &mut Game, volume_in3: f32, mat: &Option<String>| -> (f32, u16) {
            let sp = mat.clone().or_else(|| g.model_surfaceprop(idx)).unwrap_or_else(|| "default".into());
            let p = g.phys.as_ref().unwrap();
            let surf = p.world.surfaces().index_of(&sp);
            let d = p.world.surfaces().get(surf).density;
            let m3 = volume_in3 * physics::INCHES_TO_METERS.powi(3);
            let mass = if volume_in3 > 0.0 { (m3 * d).clamp(0.1, 50000.0) } else { 1.0 };
            (mass, surf)
        };
        let mut area = 0.0f32;
        let (shape, params, volume) = match kind {
            "model" => {
                let model = self.model_name(idx);
                match model.as_deref().and_then(|m| self.phys_shape(m)) {
                    Some(s) => {
                        let mut bp = s.params;
                        if let Some(m) = &material {
                            bp.surface = self.phys.as_ref().unwrap().world.surfaces().index_of(m);
                        }
                        area = s.area;
                        let vol = if s.volume > 0.0 {
                            s.volume
                        } else {
                            let (a, b) = s.shape.bounds();
                            (b[0] - a[0]) * (b[1] - a[1]) * (b[2] - a[2])
                        };
                        (s.shape.clone(), bp, vol)
                    }
                    None => return false,
                }
            }
            "box" => {
                let (a, b) = (getv(self, idx, "m_vecMins"), getv(self, idx, "m_vecMaxs"));
                if a == b {
                    return false;
                }
                let vol = ((b[0] - a[0]) * (b[1] - a[1]) * (b[2] - a[2])).abs();
                let (mass, surf) = density_mass(self, vol, &material);
                (Arc::new(CollisionShape::cuboid(a, b)), BodyParams { mass, surface: surf, ..Default::default() }, vol)
            }
            "sphere" => {
                if let Some(model) = self.model_name(idx) {
                    self.phys_shape(&model);
                }
                let r = arg[0].max(0.5);
                let vol = 4.0 / 3.0 * std::f32::consts::PI * r * r * r;
                let (mass, surf) = density_mass(self, vol, &material);
                (Arc::new(CollisionShape::sphere(r)), BodyParams { mass, surface: surf, ..Default::default() }, vol)
            }
            _ => return false,
        };
        let p = self.phys.as_mut().unwrap();
        let Some(b) = p.world.add_body_with(&shape, MotionType::Dynamic, &params, pos, ang, idx as u32) else { return false };
        if !motion {
            p.world.enable_motion(b, false);
        }
        p.bodies.insert(idx, (b, serial));
        p.volumes.insert(idx, volume);
        if area > 0.0 {
            p.areas.insert(idx, area);
        } else {
            p.areas.remove(&idx);
        }
        if kind == "model" {
            if let Some(m) = self.model_name(idx) {
                self.expand_bounds_to_phy(idx, &m);
            }
        }
        true
    }

    pub fn phys_create_solid(&mut self, idx: usize, model: &str, index: usize) -> bool {
        if self.phys.is_none() || self.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
            return false;
        }
        let Some(vfs) = self.vfs.clone() else { return false };
        let key = model.to_ascii_lowercase().replace('\\', "/");
        let phy_path = format!("{}.phy", key.strip_suffix(".mdl").unwrap_or(&key));
        let Some(data) = vfs.read(&phy_path, vfs::PathId::Game) else { return false };
        let Ok(phy) = PhyFile::parse(&data) else { return false };
        let Some(solid) = phy.solids.get(index) else { return false };
        let shape = CollisionShape::from_phy_solid(solid);
        if !shape.is_valid() {
            return false;
        }
        let surfaces = self.phys.as_ref().map(|p| p.world.surfaces().clone()).unwrap_or_default();
        let sp = phy.solid_params(index);
        let mass = sp.map(|p| p.mass).filter(|m| *m > 0.0).unwrap_or(10.0);
        let params = solid_body_params(sp, Some(solid), &surfaces, mass);
        self.phys_remove(idx);
        let pos = getv(self, idx, "m_vecOrigin");
        let ang = self.get_angles(idx);
        let serial = self.world.ents[idx].as_ref().map(|e| e.serial).unwrap_or(0);
        let p = self.phys.as_mut().unwrap();
        let Some(b) = p.world.add_body_with(&Arc::new(shape), MotionType::Kinematic, &params, pos, ang, idx as u32) else { return false };
        p.bodies.insert(idx, (b, serial));
        let v = solid.stock_volume();
        p.volumes.insert(idx, if v > 0.0 { v } else { sp.map(|x| x.volume).unwrap_or(0.0) });
        p.areas.insert(idx, solid.stock_surface_area());
        true
    }

    pub fn phys_add_brush(&mut self, idx: usize, model: usize, kinematic: bool) {
        self.phys_add_brush_motion(idx, model, if kinematic { MotionType::Kinematic } else { MotionType::Static });
    }

    pub fn phys_add_brush_motion(&mut self, idx: usize, model: usize, mt: MotionType) -> Option<BodyId> {
        let pos = getv(self, idx, "m_vecOrigin");
        let ang = self.get_angles(idx);
        let serial = self.world.ents[idx].as_ref().map(|e| e.serial).unwrap_or(0);
        let p = self.phys.as_mut()?;
        let b = p.world.add_brush_model(model, pos, ang, mt, idx as u32)?;
        p.bodies.insert(idx, (b, serial));
        Some(b)
    }

    pub fn phys_teleport(&mut self, idx: usize) {
        if self.ragdoll_teleport(idx) {
            return;
        }
        let Some(b) = self.phys_body(idx) else { return };
        if self.phys.as_ref().is_some_and(|p| p.mshadows.contains(&idx)) {
            let pos = crate::vehicle::abs_origin(&self.world, idx);
            let ang = self.abs_angles(idx);
            if let Some(p) = self.phys.as_mut() {
                p.world.reposition(b, pos, ang);
            }
            return;
        }
        let pos = getv(self, idx, "m_vecOrigin");
        let ang = self.get_angles(idx);
        let Some(p) = self.phys.as_mut() else { return };
        if p.shadows.contains(&idx) {
            p.world.set_kinematic_target(b, pos, [0.0; 3]);
            return;
        }
        let old = p.world.get_pos_ang(b);
        if !p.world.reposition(b, pos, ang) {
            return;
        }
        p.world.wake(b);
        if let (Some((op, oa)), Some(c)) = (old, self.vehicles.map.get_mut(&idx).and_then(|v| v.ctrl.as_mut())) {
            c.teleport(&mut p.world, op, oa, pos, ang);
        }
    }

    pub fn phys_create_model_shadow(&mut self, idx: usize) -> bool {
        if !self.phys_create(idx, "model", [0.0; 3], true) {
            return false;
        }
        let Some(b) = self.phys_body(idx) else { return false };
        let notsolid = matches!(self.world.get(idx, "m_usSolidFlags"), Some(Value::Int(f)) if f & 4 != 0);
        let pos = crate::vehicle::abs_origin(&self.world, idx);
        let ang = self.abs_angles(idx);
        let Some(p) = self.phys.as_mut() else { return false };
        p.world.set_motion_type(b, MotionType::Kinematic);
        p.world.set_gravity_scale(b, 0.0);
        p.world.set_pos_ang(b, pos, ang);
        if notsolid {
            p.world.enable_collisions(b, false);
        }
        p.mshadows.insert(idx);
        p.lua_shadows.remove(&idx);
        true
    }

    pub fn phys_create_shadow(&mut self, idx: usize) -> bool {
        if self.phys.is_none() || self.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
            return false;
        }
        self.phys_remove(idx);
        let (a, b) = (getv(self, idx, "m_vecMins"), getv(self, idx, "m_vecMaxs"));
        if a == b {
            return false;
        }
        let pos = getv(self, idx, "m_vecOrigin");
        let serial = self.world.ents[idx].as_ref().map(|e| e.serial).unwrap_or(0);
        let p = self.phys.as_mut().unwrap();
        let shape = Arc::new(CollisionShape::cuboid(a, b));
        let params = BodyParams { mass: 85.0, ..Default::default() };
        let Some(body) = p.world.add_body_with(&shape, MotionType::Kinematic, &params, pos, [0.0; 3], idx as u32) else { return false };
        p.bodies.insert(idx, (body, serial));
        p.shadows.insert(idx);
        true
    }

    fn phys_prestep_full(&mut self) {
        let Some(p) = self.phys.as_ref() else { return };
        let num_players = self.players.len();
        let owner_body = |idx: usize| -> Option<BodyId> {
            if idx >= 1 && idx <= num_players {
                return self.players[idx - 1].as_ref().and_then(|p| p.vphys.body);
            }
            p.bodies.get(&idx).map(|entry| entry.0)
        };
        let mut parented: std::collections::HashSet<usize, rustc_hash::FxBuildHasher> = Default::default();
        let mut nosolid: std::collections::HashSet<usize, rustc_hash::FxBuildHasher> = Default::default();
        let mut owners = HashMap::default();
        for &idx in p.bodies.keys() {
            let Some(entity) = self.world.ents.get(idx).and_then(Option::as_ref) else { continue };
            let fields = &self.physics_fields[entity.class];
            if PhysicsFields::integer(entity, fields.parent).and_then(|h| self.resolve_move_parent(idx, h)).is_some() {
                parented.insert(idx);
            }
            if let Some(owner) = PhysicsFields::integer(entity, fields.owner).and_then(crate::game::idx_of_handle).filter(|&owner| owner != idx) {
                if let Some(body) = owner_body(owner) {
                    owners.insert(idx, (owner, body));
                }
            }
            if PhysicsFields::integer(entity, fields.solid_flags).is_some_and(|flags| flags & 4 != 0) {
                nosolid.insert(idx);
            }
        }
        let Some(p) = self.phys.as_mut() else { return };
        let stale_nc: Vec<usize> = p.owner_nc.iter().filter(|(i, (o, b, ob))| owners.get(*i) != Some(&(*o, *ob)) || p.bodies.get(*i).map(|x| x.0) != Some(*b)).map(|(i, _)| *i).collect();
        for i in stale_nc {
            if let Some((_, b, ob)) = p.owner_nc.remove(&i) {
                p.world.remove_nocollide(b, ob);
            }
        }
        for (i, (o, ob)) in owners {
            if p.owner_nc.contains_key(&i) {
                continue;
            }
            if let Some(&(b, _)) = p.bodies.get(&i) {
                if !p.world.has_nocollide(b, ob) {
                    p.world.add_nocollide(b, ob);
                    p.owner_nc.insert(i, (o, b, ob));
                }
            }
        }
        let stale_r: Vec<usize> = p.ragdolls.iter().filter(|(i, r)| self.world.ents.get(**i).and_then(|e| e.as_ref()).map(|e| e.serial != r.serial).unwrap_or(true)).map(|(i, _)| *i).collect();
        for i in stale_r {
            if let Some(r) = p.ragdolls.remove(&i) {
                for c in r.constraints {
                    p.world.remove_constraint(c);
                }
                for b in r.bodies.iter().skip(1) {
                    p.world.remove_body(*b);
                }
            }
        }
        let stale: Vec<usize> = p.bodies.iter().filter(|(i, (_, s))| self.world.ents.get(**i).and_then(|e| e.as_ref()).map(|e| e.serial != *s).unwrap_or(true)).map(|(i, _)| *i).collect();
        for i in stale {
            p.player_collision.remove(&i);
            p.shadows.remove(&i);
            p.mshadows.remove(&i);
            p.held.remove(&i);
            if let Some((b, _)) = p.bodies.remove(&i) {
                p.world.remove_body(b);
            }
        }
        let stale_c: Vec<usize> = p.constraints.iter().filter(|(i, (_, s))| self.world.ents.get(**i).and_then(|e| e.as_ref()).map(|e| e.serial != *s).unwrap_or(true)).map(|(i, _)| *i).collect();
        for i in stale_c {
            if let Some((c, _)) = p.constraints.remove(&i) {
                p.world.remove_constraint(c);
            }
        }
        {
            let mut changes: Vec<(usize, BodyId, bool)> = Vec::new();
            let mut gone: Vec<usize> = Vec::new();
            for &i in nosolid.iter() {
                if p.ns_applied.contains(&i) || p.mshadows.contains(&i) || p.shadows.contains(&i) || p.ragdolls.contains_key(&i) {
                    continue;
                }
                if let Some(&(b, _)) = p.bodies.get(&i) {
                    changes.push((i, b, false));
                }
            }
            for &i in p.ns_applied.iter() {
                if nosolid.contains(&i) {
                    continue;
                }
                match p.bodies.get(&i) {
                    Some(&(b, _)) => changes.push((i, b, !p.user_off.contains(&i))),
                    None => gone.push(i),
                }
            }
            for i in gone {
                p.ns_applied.remove(&i);
                p.user_off.remove(&i);
            }
            for (i, b, on) in changes {
                if on || !nosolid.contains(&i) {
                    p.ns_applied.remove(&i);
                    p.world.enable_collisions(b, on);
                } else {
                    p.ns_applied.insert(i);
                    p.world.enable_collisions(b, false);
                }
            }
        }
        p.pre_parented = parented;
    }

    fn phys_prestep_follow(&mut self) {
        let Some(p) = self.phys.as_mut() else { return };
        if p.mshadows.is_empty() {
            return;
        }
        let nosolid: std::collections::HashSet<usize, rustc_hash::FxBuildHasher> = p.ns_applied.clone();
        let parented = p.pre_parented.clone();
        if !p.mshadows.is_empty() {
            let solid: Vec<(BodyId, bool)> = p
                .mshadows
                .iter()
                .filter_map(|i| {
                    let b = p.bodies.get(i)?.0;
                    let ns = nosolid.contains(i);
                    (p.world.is_collision_enabled(b) == ns).then_some((b, !ns))
                })
                .collect();
            for (b, on) in solid {
                p.world.enable_collisions(b, on);
            }
            let follow: Vec<(BodyId, usize)> = p.mshadows.iter().filter(|i| parented.contains(*i)).filter_map(|i| p.bodies.get(i).map(|x| (x.0, *i))).collect();
            if !follow.is_empty() {
                let targets: Vec<(BodyId, [f32; 3], [f32; 3])> = follow.into_iter().map(|(b, i)| (b, crate::vehicle::abs_origin(&self.world, i), self.abs_angles(i))).collect();
                if let Some(p) = self.phys.as_mut() {
                    for (b, pos, ang) in targets {
                        p.world.follow_target(b, pos, ang);
                    }
                }
            }
        }
    }

    pub fn phys_step(&mut self, dt: f32) {
        let Some(p) = self.phys.as_ref() else { return };
        let key = (self.world.spatial_gen, self.world.trace_gen, p.bodies.len(), p.ragdolls.len(), p.constraints.len(), self.players.iter().filter(|x| x.as_ref().and_then(|p| p.vphys.body).is_some()).count(), p.mshadows.len() + p.shadows.len() * 7919 + p.user_off.len() * 104729);
        if key != p.pre_key {
            self.phys_prestep_full();
            if let Some(p) = self.phys.as_mut() {
                p.pre_key = key;
            }
        }
        self.phys_prestep_follow();
        let Some(p) = self.phys.as_mut() else { return };
        p.world.step(dt);
        p.contacts.clear();
        p.contacts.extend_from_slice(p.world.contacts_started());
        let broken: Vec<ConstraintId> = p.world.broken_constraints().iter().map(|b| b.id).collect();
        p.broken = p.constraints.iter().filter(|(_, (c, _))| broken.contains(c)).map(|(i, _)| *i).collect();
        let any_active = p.world.any_active();
        let mut updates: Vec<(usize, [f32; 3], [f32; 3], [f32; 3])> = Vec::new();
        if any_active {
            let mut act: Vec<(usize, BodyId)> = p.world.active_bodies_with_data().filter_map(|(b, ud)| p.bodies.get(&(ud as usize)).filter(|e| e.0 == b).map(|_| (ud as usize, b))).collect();
            act.sort_unstable_by_key(|x| x.0);
            for (i, b) in act {
                if p.pre_parented.contains(&i)
                    || p.ragdolls.contains_key(&i)
                    || p.world.is_asleep(b)
                    || p.world.motion_type(b) != Some(MotionType::Dynamic)
                    || !self.world.ents.get(i).and_then(Option::as_ref).is_some_and(|entity| PhysicsFields::integer(entity, self.physics_fields[entity.class].move_type) != Some(0))
                {
                    continue;
                }
                let Some((pos, ang)) = p.world.get_pos_ang(b) else { continue };
                let vel = p.world.get_velocity(b).unwrap_or([0.0; 3]);
                updates.push((i, pos, ang, vel));
            }
        }
        self.phys_sync_ragdolls();
        for (i, pos, ang, vel) in updates {
            if pos.iter().chain(ang.iter()).any(|v| !v.is_finite()) {
                continue;
            }
            self.world.set(i, "m_vecOrigin", Value::Vector(pos));
            self.world.set(i, "m_angRotation", Value::Vector(ang));
            self.touch_simtime(i);
            if self.world.get(i, "m_vecVelocity[0]").is_some() {
                self.world.set(i, "m_vecVelocity[0]", Value::Float(vel[0]));
                self.world.set(i, "m_vecVelocity[1]", Value::Float(vel[1]));
                self.world.set(i, "m_vecVelocity[2]", Value::Float(vel[2]));
            }
        }
    }

    pub fn phys_constraint(&mut self, cidx: usize, kind: &str, a: usize, b: usize, params: &ConstraintArgs) -> bool {
        let ba = if a == 0 { self.phys.as_ref().map(|p| p.world.world_body()) } else { self.phys_ragdoll_body(a, params.bone_a).or_else(|| self.phys_body(a)) };
        let bb = if b == 0 { self.phys.as_ref().map(|p| p.world.world_body()) } else { self.phys_ragdoll_body(b, params.bone_b).or_else(|| self.phys_body(b)) };
        let (Some(ba), Some(bb)) = (ba, bb) else { return false };
        let serial = self.world.ents.get(cidx).and_then(|e| e.as_ref()).map(|e| e.serial).unwrap_or(0);
        let Some(p) = self.phys.as_mut() else { return false };
        let cp = ConstraintParams { force_limit: params.force_limit, torque_limit: params.torque_limit, nocollide: params.nocollide, user_data: cidx as u32 };
        let id = match kind {
            "weld" => p.world.add_source_weld(ba, bb, cp),
            "ballsocket" => p.world.add_ballsocket(ba, bb, params.local_a, params.local_b, cp),
            "rope" => p.world.add_rope(ba, bb, params.local_a, params.local_b, params.length, params.rigid, cp),
            "hinge" => p.world.add_hinge(ba, bb, params.world_a, params.axis, cp),
            "slider" => p.world.add_slider(ba, bb, params.world_a, params.world_b, cp),
            "ragdoll" => p.world.add_ragdoll_constraint(ba, bb, params.world_a, params.ang, params.limits, params.only_rotation, cp),
            "spring" => p.world.add_spring(ba, bb, params.local_a, params.local_b, physics::SpringParams {
                rest_length: params.length,
                stiffness: params.constant,
                damping: params.damping,
                relative_damping: params.relative_damping,
                stretch_only: params.rigid,
            }, cp),
            "nocollide" => {
                p.world.add_nocollide(ba, bb);
                None
            }
            _ => None,
        };
        p.world.wake(ba);
        p.world.wake(bb);
        if let Some(id) = id {
            p.constraints.insert(cidx, (id, serial));
            return true;
        }
        kind == "nocollide"
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConstraintArgs {
    pub force_limit: f32,
    pub torque_limit: f32,
    pub nocollide: bool,
    pub local_a: [f32; 3],
    pub local_b: [f32; 3],
    pub world_a: [f32; 3],
    pub world_b: [f32; 3],
    pub axis: [f32; 3],
    pub length: f32,
    pub rigid: bool,
    pub bone_a: usize,
    pub bone_b: usize,
    pub limits: [[f32; 2]; 3],
    pub only_rotation: bool,
    pub ang: [f32; 3],
    pub constant: f32,
    pub damping: f32,
    pub relative_damping: f32,
}

fn split_bone(key: &str) -> (Option<usize>, String) {
    if let Some(rest) = key.strip_prefix("physb") {
        if let Some((n, op)) = rest.split_once('_') {
            if let Ok(n) = n.parse::<usize>() {
                return (Some(n), format!("phys_{op}"));
            }
        }
    }
    (None, key.to_string())
}

pub fn phys_get(g: &Game, idx: usize, key: &str) -> Option<gmod::engine::EVal> {
    use gmod::engine::EVal;
    let p = g.phys.as_ref()?;
    if let Some(rest) = key.strip_prefix("phys_sp_") {
        return surface_get(p.world.surfaces(), rest);
    }
    let (bone, key) = split_bone(key);
    let key = key.as_str();
    if key == "phys_convexes" {
        let model = g.model_name(idx)?.to_ascii_lowercase().replace('\\', "/");
        let vfs = g.vfs.as_ref()?;
        let data = vfs.read(&format!("{}.phy", model.strip_suffix(".mdl").unwrap_or(&model)), vfs::PathId::Game)?;
        let phy = PhyFile::parse(&data).ok()?;
        let solids: Vec<&physics::PhySolid> = match bone {
            Some(n) if g.is_ragdoll(idx) => phy.solids.get(n).into_iter().collect(),
            _ if g.is_ragdoll(idx) => phy.solids.first().into_iter().collect(),
            _ => phy.solids.iter().collect(),
        };
        let mut out = String::new();
        for s in solids {
            for hull in &s.convexes {
                if hull.len() < 4 {
                    continue;
                }
                for t in physics::hull_triangles(hull) {
                    for v in t {
                        out.push_str(&format!("{} {} {} ", v[0], v[1], v[2]));
                    }
                }
                out.push(';');
            }
        }
        return Some(EVal::Str(out));
    }
    let body = g.phys_object_body(idx, bone.unwrap_or(0));
    Some(match key {
        "phys_aabb_min" => EVal::Vec(body.and_then(|b| p.world.body_world_aabb(b)).map(|a| a.0).unwrap_or([0.0; 3])),
        "phys_aabb_max" => EVal::Vec(body.and_then(|b| p.world.body_world_aabb(b)).map(|a| a.1).unwrap_or([0.0; 3])),
        "phys_valid" => EVal::Bool(body.is_some()),
        "phys_sphere" => EVal::Bool(body.is_some_and(|b| p.world.is_sphere_body(b))),
        "phys_penetrating" => EVal::Bool(body.is_some_and(|b| p.world.is_terrain_penetrating(b))),
        "phys_count" => EVal::Int(p.ragdolls.get(&idx).map(|r| r.bodies.len()).unwrap_or(if body.is_some() { 1 } else { 0 }) as i64),
        "phys_vel" => EVal::Vec(body.and_then(|b| g.phys_object_velocity(idx, b)).unwrap_or([0.0; 3])),
        "phys_angvel" => EVal::Vec(body.and_then(|b| p.world.get_local_angular_velocity(b)).unwrap_or([0.0; 3])),
        "phys_worldangvel" => EVal::Vec(body.and_then(|b| p.world.get_angular_velocity(b)).unwrap_or([0.0; 3])),
        "phys_inertia" => EVal::Vec(body.and_then(|b| p.world.get_inertia(b)).unwrap_or([1.0; 3])),
        "phys_masscenter" => EVal::Vec(body.and_then(|b| p.world.get_local_mass_center(b)).unwrap_or([0.0; 3])),
        "phys_damping" => {
            let (l, a) = body.and_then(|b| p.world.get_damping(b)).unwrap_or((0.0, 0.0));
            EVal::Vec([l, a, 0.0])
        }
        "phys_drag" => EVal::Bool(body.map(|b| p.world.is_drag_enabled(b)).unwrap_or(false)),
        "phys_dragcoef" => {
            let (l, a) = body.and_then(|b| p.world.drag_coefficients(b)).unwrap_or((0.0, 0.0));
            EVal::Vec([l, a, 0.0])
        }
        "phys_stress" => EVal::Float(body.map(|b| p.world.body_stress(b)).unwrap_or(0.0) as f64),
        "phys_energy" => EVal::Float(body.and_then(|b| p.world.get_energy(b)).unwrap_or(0.0) as f64),
        k if g.is_ragdoll(idx) && k != "phys_surfaceprop" && crate::ragdoll::rag_get(g, idx, bone, k).is_some() => return crate::ragdoll::rag_get(g, idx, bone, k),
        "phys_pos" => {
            let body = body?;
            EVal::Vec(if let Some(player) = g.noclip_player_shadow(idx, body) { player.mv.origin } else { p.world.get_pos(body)? })
        }
        "phys_ang" => EVal::Vec(p.world.get_ang(body?)?),
        "phys_volume" => EVal::Float(p.volumes.get(&idx).copied().unwrap_or(0.0) as f64),
        "phys_area" => EVal::Float(p.areas.get(&idx).copied().unwrap_or(0.0) as f64),
        "phys_surfaceindex" => EVal::Int(body.map(|b| p.world.surface_of(b) as i64).unwrap_or(0)),
        "phys_gravity" => EVal::Bool(body.is_some_and(|b| p.world.is_player_shadow(b) || p.world.is_gravity_enabled(b))),
        "phys_collide" => EVal::Bool(body.map(|b| p.mshadows.contains(&idx) || p.world.is_collision_enabled(b)).unwrap_or(false)),
        "phys_motion" => EVal::Bool(body.map(|b| p.mshadows.contains(&idx) || p.world.is_motion_enabled(b)).unwrap_or(false)),
        "phys_asleep" => EVal::Bool(body.map(|b| p.mshadows.contains(&idx) || p.world.is_asleep(b)).unwrap_or(true)),
        "phys_mass" => EVal::Float(body.and_then(|b| p.world.get_mass(b)).unwrap_or(0.0) as f64),
        "phys_surfaceprop" => match body {
            Some(b) => EVal::Str(p.world.surfaces().name(p.world.surface_of(b)).to_ascii_lowercase()),
            None => {
                let m = g.model_name(idx).unwrap_or_default().to_ascii_lowercase();
                EVal::Str(p.shapes.get(&m).and_then(|s| s.as_ref()).map(|s| s.surfaceprop.to_ascii_lowercase()).unwrap_or_else(|| "default".into()))
            }
        },
        _ => return None,
    })
}

fn surface_get(s: &physics::SurfaceProps, rest: &str) -> Option<gmod::engine::EVal> {
    use gmod::engine::EVal;
    if let Some(n) = rest.strip_prefix("name:") {
        let i: i64 = n.trim().parse().ok()?;
        if i < 0 || i as usize >= s.len() {
            return Some(EVal::Str(String::new()));
        }
        return Some(EVal::Str(s.name(i as u16).to_string()));
    }
    if let Some(n) = rest.strip_prefix("idx:") {
        return Some(EVal::Int(s.find(n).map(|i| i as i64).unwrap_or(-1)));
    }
    if rest == "count" {
        return Some(EVal::Int(s.len() as i64));
    }
    let r = rest.strip_prefix("data:")?;
    let (i, field) = r.split_once(':')?;
    let i: i64 = i.parse().ok()?;
    if i < 0 || i as usize >= s.len() {
        return Some(EVal::Nil);
    }
    let d = s.get(i as u16);
    let f = |v: f32| EVal::Float(v as f64);
    let st = |v: &str| EVal::Str(v.to_string());
    Some(match field {
        "friction" => f(d.friction),
        "elasticity" => f(d.elasticity),
        "density" => f(d.density),
        "thickness" => f(d.thickness),
        "dampening" => f(d.dampening),
        "reflectivity" => f(d.reflectivity),
        "hardnessFactor" => f(d.hardness_factor),
        "roughnessFactor" => f(d.roughness_factor),
        "roughThreshold" => f(d.rough_threshold),
        "hardThreshold" => f(d.hard_threshold),
        "hardVelocityThreshold" => f(d.hard_velocity_threshold),
        "jumpFactor" => f(d.jump_factor),
        "maxSpeedFactor" => f(d.max_speed_factor),
        "climbable" => EVal::Int(d.climbable as i64),
        "material" => EVal::Int(d.game_material as i64),
        "stepLeftSound" => st(&d.step_left),
        "stepRightSound" => st(&d.step_right),
        "impactSoftSound" => st(&d.impact_soft),
        "impactHardSound" => st(&d.impact_hard),
        "scrapeSmoothSound" => st(&d.scrape_smooth),
        "scrapeRoughSound" => st(&d.scrape_rough),
        "bulletImpactSound" => st(&d.bullet_impact),
        "rollingSound" => st(&d.rolling),
        "breakSound" => st(&d.break_sound),
        "strainSound" => st(&d.strain_sound),
        _ => EVal::Nil,
    })
}

pub fn phys_set(g: &mut Game, idx: usize, key: &str, v: gmod::engine::EVal) -> bool {
    use gmod::engine::EVal;
    let vec = |v: &EVal| match v {
        EVal::Vec(a) => Some(*a),
        _ => None,
    };
    let num = |v: &EVal| match v {
        EVal::Float(f) => *f as f32,
        EVal::Int(i) => *i as f32,
        EVal::Bool(b) => *b as i32 as f32,
        _ => 0.0,
    };
    let truthy = |v: &EVal| match v {
        EVal::Bool(b) => *b,
        EVal::Int(i) => *i != 0,
        EVal::Float(f) => *f != 0.0,
        _ => false,
    };
    match key {
        "physinit_model" => return g.phys_create(idx, "model", [0.0; 3], true),
        "physinit_ragdoll" => {
            let source = match v {
                EVal::Int(source) if source > 0 => usize::try_from(source).ok(),
                _ => None,
            };
            return g.phys_create_ragdoll(idx, source);
        },
        "physinit_box" => return g.phys_create(idx, "box", [0.0; 3], true),
        "physinit_shadow" => return g.phys_create_shadow(idx),
        "physinit_mshadow" => {
            let ok = g.phys_create_model_shadow(idx);
            if let Some(p) = g.phys.as_mut() {
                if ok {
                    p.lua_shadows.insert(idx);
                } else {
                    p.lua_shadows.remove(&idx);
                }
            }
            return ok;
        }
        "physshadow_remove" => {
            if g.phys.as_ref().is_some_and(|p| p.shadows.contains(&idx)) {
                g.phys_remove(idx);
            }
            return true;
        }
        "physinit_solid" => {
            let EVal::Str(spec) = &v else { return false };
            let Some((model, index)) = spec.rsplit_once('|') else { return false };
            let Ok(index) = index.parse::<usize>() else { return false };
            return g.phys_create_solid(idx, model, index);
        }
        "physinit_sphere" => return g.phys_create(idx, "sphere", [num(&v), 0.0, 0.0], true),
        "physmat_pending" => {
            if let (EVal::Str(m), Some(p)) = (&v, g.phys.as_mut()) {
                p.pending_material.insert(idx, m.clone());
                return true;
            }
            return false;
        }
        "physdestroy" => {
            g.phys_remove(idx);
            return true;
        }
        "cspring_length" | "cspring_constant" | "cspring_damping" => {
            let Some(p) = g.phys.as_mut() else { return false };
            let Some(&(id, _)) = p.constraints.get(&idx) else { return false };
            let x = num(&v);
            match key {
                "cspring_length" => p.world.set_spring_params(id, Some(x), None, None),
                "cspring_constant" => p.world.set_spring_params(id, None, Some(x), None),
                _ => p.world.set_spring_params(id, None, None, Some(x)),
            }
            return true;
        }
        _ => {}
    }
    let (bone, key2) = split_bone(key);
    let key = key2.as_str();
    if let Some(r) = crate::ragdoll::rag_set(g, idx, bone, key, &v) {
        return r;
    }
    let b = match bone {
        Some(n) => g.phys_ragdoll_body(idx, n).or(if n == 0 { g.phys_body(idx) } else { None }),
        None => g.phys_body(idx),
    };
    let Some(b) = b else { return false };
    let Some(p) = g.phys.as_mut() else { return false };
    match key {
        "phys_vel" => {
            if let Some(a) = vec(&v) {
                p.world.set_velocity(b, a);
                p.world.wake(b);
            }
        }
        "phys_angvel" => {
            if let Some(a) = vec(&v) {
                p.world.set_local_angular_velocity(b, a);
                p.world.wake(b);
            }
        }
        "phys_worldangvel" => {
            if let Some(a) = vec(&v) {
                p.world.set_angular_velocity(b, a);
                p.world.wake(b);
            }
        }
        "phys_material" => {
            if let EVal::Str(m) = &v {
                let surf = p.world.surfaces().find(m).unwrap_or(0);
                p.world.set_surface(b, surf);
            }
        }
        "phys_inertia" => {
            if let Some(a) = vec(&v) {
                p.world.set_inertia(b, a);
            }
        }
        "phys_drag" => p.world.set_drag_enabled(b, truthy(&v)),
        "phys_dragcoef" => p.world.set_drag_coefficient(b, Some(num(&v)), None),
        "phys_angdragcoef" => p.world.set_drag_coefficient(b, None, Some(num(&v))),
        "phys_impulse" => {
            if let Some(a) = vec(&v) {
                p.world.apply_force_center(b, a);
                p.world.wake(b);
            }
        }
        "phys_offset" => {
            if let Some(a) = vec(&v) {
                p.pending_offset.insert(idx, a);
            }
        }
        "phys_impulse_offset" => {
            if let Some(a) = vec(&v) {
                let at = p.pending_offset.remove(&idx).unwrap_or([0.0; 3]);
                p.world.apply_force_offset(b, a, at);
                p.world.wake(b);
            }
        }
        "phys_torque" => {
            if let Some(a) = vec(&v) {
                p.world.apply_torque(b, a);
                p.world.wake(b);
            }
        }
        "phys_motion" => {
            p.world.enable_motion(b, truthy(&v));
            if truthy(&v) {
                p.world.wake(b);
            }
        }
        "phys_gravity" => p.world.enable_gravity(b, truthy(&v)),
        "phys_buoyancy" => p.world.set_buoyancy_ratio(b, num(&v) as f32),
        "phys_motion_lin" => {
            if let Some(a) = vec(&v) {
                p.world.add_motion_accel(b, Some(a), None);
            }
        }
        "phys_motion_ang" => {
            if let Some(a) = vec(&v) {
                p.world.add_motion_accel(b, None, Some(a));
            }
        }
        "phys_collide" => {
            let on = truthy(&v);
            if on {
                p.user_off.remove(&idx);
            } else {
                p.user_off.insert(idx);
            }
            p.world.enable_collisions(b, on && !p.ns_applied.contains(&idx));
        }
        "phys_detach" => p.world.detach_collisions(b),
        "phys_mass" => p.world.set_mass(b, num(&v).clamp(0.001, 50000.0)),
        "phys_damping" => {
            if let Some(a) = vec(&v) {
                p.world.set_damping(b, a[0], a[1]);
            }
        }
        "phys_wake" => p.world.wake(b),
        "phys_sleep" => p.world.sleep(b),
        "phys_shadow_p1" | "phys_shadow_p2" | "phys_shadow_pos" => {
            if let Some(a) = vec(&v) {
                let slot = match key { "phys_shadow_p1" => 1, "phys_shadow_p2" => 2, _ => 3 };
                p.pending_offset.insert(usize::MAX - idx * 4 - slot, a);
            }
        }
        "phys_shadow_ang" => {
            if let Some(a) = vec(&v) {
                let p1 = p.pending_offset.remove(&(usize::MAX - idx * 4 - 1)).unwrap_or([0.05, 5000.0, 5000.0]);
                let p2 = p.pending_offset.remove(&(usize::MAX - idx * 4 - 2)).unwrap_or([10000.0, 10000.0, 0.8]);
                let pos = p.pending_offset.remove(&(usize::MAX - idx * 4 - 3)).unwrap_or([0.0; 3]);
                p.world.set_shadow(
                    b,
                    physics::ShadowParams { pos, ang: a, time_to_arrive: p1[0], max_speed: p1[1], max_angular: p1[2], max_damp_speed: p2[0], max_damp_angular: p2[1], damp_factor: p2[2], teleport_distance: 0.0 },
                );
            }
        }
        "phys_shadow_off" => p.world.clear_shadow(b),
        "phys_held" => {
            if truthy(&v) {
                p.held.insert(idx);
            } else {
                p.held.remove(&idx);
            }
        }
        _ => return false,
    }
    true
}
