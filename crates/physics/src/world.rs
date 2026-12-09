type HashMap<K, V> = std::collections::HashMap<K, V, rustc_hash::FxBuildHasher>;
type HashSet<K> = std::collections::HashSet<K, rustc_hash::FxBuildHasher>;

use rapier3d::math::glamx::EulerRot;
use rapier3d::prelude::*;

use crate::bspcol::{hull_to_shape, BspCollision};
use crate::shape::{to_m, CollisionShape};
use crate::surface::SurfaceProps;
use crate::{INCHES_TO_METERS, METERS_TO_INCHES};

mod terrain_recovery;

const DEG: f32 = std::f32::consts::PI / 180.0;
const MAX_SUBSTEP: f32 = 1.0 / 60.0 + 1e-4;
const JOINT_EXTRA_ITERATIONS: usize = 4;
const WATER_DENSITY: f32 = 1000.0;
const WATER_LIN_DRAG: f32 = 1.0;
const WATER_ANG_DRAG: f32 = 2.0;
const JOINT_SUBSTEPS: usize = 3;
const CONTACT_SKIN: f32 = 0.25;
const PROP_SOFT_CCD: f32 = 48.0;
const DYNAMIC_CONTACT_FREQUENCY: f32 = 120.0;
const WELD_MASS_RATIO: f32 = 20.0;
const POUNDS_TO_KILOGRAMS: f32 = 0.45359237;
const SOURCE_PHYSICS_INTERVAL: f32 = 0.015;
const JOINT_SUBSTEPS_FAST: usize = 8;
const JOINT_FAST_SPEED: f32 = 500.0;
const VEHICLE_SUBSTEPS: usize = 3;
const SLICK_WALL_FRICTION: f32 = 0.2;
pub(crate) const WHEEL_GROUND_DOT: f32 = 0.5;
const VEHICLE_SUBSTEP_SPEED: f32 = 50.0;
const SETTLE_EVERY: u32 = 33;
const SETTLE_WINDOWS: u8 = 2;
const SETTLE_MAX_SPEED: f32 = 4.0;
const SETTLE_MAX_MOVE: f32 = 0.05;
const SETTLE_MAX_SPIN: f32 = 0.15;
const SETTLE_MAX_TURN: f32 = 0.004;
const MAX_SPRING_RELATIVE_DAMPING: f32 = 1000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyId(RigidBodyHandle);

impl BodyId {
    pub fn to_bits(self) -> u64 {
        let (i, g) = self.0.into_raw_parts();
        (g as u64) << 32 | i as u64
    }

    pub fn from_bits(bits: u64) -> Self {
        BodyId(RigidBodyHandle::from_raw_parts(bits as u32, (bits >> 32) as u32))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConstraintId(ImpulseJointHandle);

impl ConstraintId {
    pub fn to_bits(self) -> u64 {
        let (i, g) = self.0 .0.into_raw_parts();
        (g as u64) << 32 | i as u64
    }

    pub fn from_bits(bits: u64) -> Self {
        ConstraintId(ImpulseJointHandle(rapier3d::data::arena::Index::from_raw_parts(bits as u32, (bits >> 32) as u32)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionType {
    Dynamic,
    Kinematic,
    Static,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldMode {
    TriMesh,
    Convex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintKind {
    Weld,
    BallSocket,
    Rope,
    Hinge,
    Slider,
    Spring,
}

#[derive(Debug, Clone, Copy)]
pub struct ConstraintParams {
    pub force_limit: f32,
    pub torque_limit: f32,
    pub nocollide: bool,
    pub user_data: u32,
}

impl Default for ConstraintParams {
    fn default() -> Self {
        Self { force_limit: 0.0, torque_limit: 0.0, nocollide: false, user_data: 0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpringParams {
    pub rest_length: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub relative_damping: f32,
    pub stretch_only: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub friction: f32,
    pub elasticity: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self { friction: 0.8, elasticity: 0.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RayHit {
    pub body: BodyId,
    pub user_data: u32,
    pub is_world: bool,
    pub fraction: f32,
    pub pos: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct ContactEvent {
    pub a: BodyId,
    pub b: BodyId,
    pub user_a: u32,
    pub user_b: u32,
    pub speed: f32,
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub surface_a: u16,
    pub surface_b: u16,
    pub delta_time: f32,
    pub pre_vel_a: [f32; 3],
    pub pre_vel_b: [f32; 3],
    pub pre_angvel_a: [f32; 3],
    pub pre_angvel_b: [f32; 3],
    pub post_vel_a: [f32; 3],
    pub post_vel_b: [f32; 3],
    pub contact_speed: [f32; 3],
    pub pos_a: [f32; 3],
    pub pos_b: [f32; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct BodyContact {
    pub other: BodyId,
    pub point: [f32; 3],
    pub normal: [f32; 3],
    pub other_surface: u16,
    pub depth: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct BodyParams {
    pub mass: f32,
    pub inertia_scale: f32,
    pub rot_inertia_limit: f32,
    pub damping: f32,
    pub rot_damping: f32,
    pub drag: f32,
    pub surface: u16,
    pub mass_center: Option<[f32; 3]>,
    pub unit_inertia: Option<[f32; 3]>,
    pub ortho_areas: [f32; 3],
}

impl Default for BodyParams {
    fn default() -> Self {
        Self { mass: 1.0, inertia_scale: 1.0, rot_inertia_limit: 0.05, damping: 0.1, rot_damping: 0.1, drag: 1.0, surface: 0, mass_center: None, unit_inertia: None, ortho_areas: [1.0; 3] }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct BodyExtra {
    surface: u16,
    drag_enabled: bool,
    drag_coef: f32,
    ang_drag_coef: f32,
    area: [f32; 3],
    ang_basis: [f32; 3],
    radius: f32,
    pre_lin: Vector,
    pre_ang: Vector,
    pre_stamp: u32,
    terrain_penetration_until: f32,
    friction_scale: f32,
    motion_lin: Vector,
    motion_ang: Vector,
    motion_on: bool,
    volume: f32,
    buoyancy: f32,
    damp_set: bool,
    damp_lin: f32,
    damp_ang: f32,
}

#[derive(Debug, Clone, Copy)]
struct PairState {
    last_time: f32,
    last_step: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct BrokenConstraint {
    pub id: ConstraintId,
    pub kind: ConstraintKind,
    pub a: BodyId,
    pub b: BodyId,
    pub user_data: u32,
    pub force: f32,
    pub torque: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ConstraintInfo {
    pub kind: ConstraintKind,
    pub a: BodyId,
    pub b: BodyId,
    pub user_data: u32,
    pub force_limit: f32,
    pub torque_limit: f32,
    pub last_force: f32,
    pub last_torque: f32,
}

#[derive(Debug, Clone)]
struct BodyState {
    user_data: u32,
    motion: MotionType,
    motion_enabled: bool,
    collisions: bool,
    mass: f32,
    collision_events: bool,
}

struct ConstraintState {
    info: ConstraintInfo,
}

struct Hooks<'a> {
    pairs: &'a HashSet<(RigidBodyHandle, RigidBodyHandle)>,
    cgroup: &'a HashMap<RigidBodyHandle, i32>,
    players: &'a HashMap<RigidBodyHandle, PlayerCtl>,
    player_ignore: &'a HashSet<RigidBodyHandle>,
    player_pen: &'a HashSet<(RigidBodyHandle, RigidBodyHandle)>,
    wheels: &'a HashMap<RigidBodyHandle, RigidBodyHandle>,
    slick: &'a HashSet<RigidBodyHandle>,
    terrain_recovery: &'a terrain_recovery::TerrainRecovery,
    world_body: RigidBodyHandle,
    player_overlap_dt: f32,
}

impl PhysicsHooks for Hooks<'_> {
    fn filter_contact_pair(&self, ctx: &PairFilterContext) -> Option<SolverFlags> {
        if let (Some(a), Some(b)) = (ctx.rigid_body1, ctx.rigid_body2) {
            if self.pairs.contains(&ordered(a, b)) || self.terrain_recovery.filters(a, b, self.world_body) {
                return None;
            }
            let pa = self.players.get(&a);
            let pb = self.players.get(&b);
            if pa.is_none() && pb.is_none() {
                match (self.cgroup.get(&a), self.cgroup.get(&b)) {
                    (Some(10), _) | (_, Some(10)) => return None,
                    (Some(ga), Some(gb)) => {
                        if !crate::groups_collide(*ga, *gb) {
                            return None;
                        }
                    }
                    (Some(20), None) => {
                        if !ctx.bodies.get(b).is_some_and(|x| x.is_fixed()) {
                            return None;
                        }
                    }
                    (None, Some(20)) => {
                        if !ctx.bodies.get(a).is_some_and(|x| x.is_fixed()) {
                            return None;
                        }
                    }
                    _ => {}
                }
            }
            if pa.is_some() || pb.is_some() {
                if pa.is_some() && pb.is_some() {
                    return None;
                }
                let (pc, other) = if let Some(c) = pa { (c, b) } else { (pb.unwrap(), a) };
                if !pc.enabled || self.player_ignore.contains(&other) || self.player_pen.contains(&ordered(a, b)) {
                    return None;
                }
                if let Some(ob) = ctx.bodies.get(other) {
                    if ob.is_dynamic() && ob.mass() > pc.push_mass_limit && ob.linvel().length_squared() < 0.0254 * 0.0254 * 25.0 && ob.angvel().length_squared() < 0.01 {
                        return None;
                    }
                }
            }
        }
        Some(SolverFlags::default())
    }

    fn before_velocity_solve(&self, dt: f32, bodies: &mut RigidBodySet, colliders: &ColliderSet, narrow_phase: &NarrowPhase) {
        PhysWorld::apply_grounded_overlap_impulses(self.players, bodies, colliders, narrow_phase, dt / self.player_overlap_dt);
    }

    fn modify_solver_contacts(&self, ctx: &mut ContactModificationContext) {
        let wheel = ctx.rigid_body1.and_then(|h| self.wheels.get(&h)).or_else(|| ctx.rigid_body2.and_then(|h| self.wheels.get(&h))).copied();
        let slick = ctx.rigid_body1.is_some_and(|h| self.slick.contains(&h)) || ctx.rigid_body2.is_some_and(|h| self.slick.contains(&h));
        if let Some(m) = ctx.rigid_mut() {
            if wheel.is_some() {
                *m.friction = 0.0;
            } else if slick {
                if m.normal.z.abs() < 0.5 {
                    *m.friction *= SLICK_WALL_FRICTION;
                }
            }

            if *m.restitution > 1.0 {
                *m.restitution = 1.0;
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ShadowParams {
    pub pos: [f32; 3],
    pub ang: [f32; 3],
    pub time_to_arrive: f32,
    pub max_speed: f32,
    pub max_damp_speed: f32,
    pub max_angular: f32,
    pub max_damp_angular: f32,
    pub damp_factor: f32,
    pub teleport_distance: f32,
}

pub struct PhysWorld {
    shadows: HashMap<RigidBodyHandle, (ShadowParams, f32)>,
    players: HashMap<RigidBodyHandle, PlayerCtl>,
    player_ignore: HashSet<RigidBodyHandle>,
    player_pen: HashSet<(RigidBodyHandle, RigidBodyHandle)>,
    cgroup: HashMap<RigidBodyHandle, i32>,
    wheels: HashMap<RigidBodyHandle, RigidBodyHandle>,
    weld_boost: HashMap<ImpulseJointHandle, RigidBodyHandle>,
    source_welds: HashMap<ImpulseJointHandle, Vector>,
    slick: HashSet<RigidBodyHandle>,
    terrain_recovery: terrain_recovery::TerrainRecovery,
    motion_bodies: Vec<RigidBodyHandle>,
    world: PhysicsWorld,
    world_body: RigidBodyHandle,
    bodies: HashMap<RigidBodyHandle, BodyState>,
    constraints: HashMap<ImpulseJointHandle, ConstraintState>,
    breakable_constraints: HashSet<ImpulseJointHandle>,
    spring_damping: HashMap<ImpulseJointHandle, f32>,
    tension_springs: HashSet<ImpulseJointHandle>,
    nocollide: HashSet<(RigidBodyHandle, RigidBodyHandle)>,
    nocollide_count: HashMap<RigidBodyHandle, u32>,
    contacts: Vec<ContactEvent>,
    extra: Vec<BodyExtra>,
    pairs: HashMap<(u64, u64), PairState>,
    surfaces: SurfaceProps,
    air_density: f32,
    water: Vec<(Vector, Vector)>,
    sim_time: f32,
    step_id: u32,
    settle: HashMap<RigidBodyHandle, (Vector, Rotation, u8)>,
    settle_steps: u32,
    max_events: usize,
    min_event_speed: f32,
    broken: Vec<BrokenConstraint>,
    bsp: Option<BspCollision>,
    world_colliders: Vec<ColliderHandle>,
    brush_colliders: HashSet<ColliderHandle>,
    recovery_hulls: Vec<(Aabb, SharedShape)>,
    recovery_grid: HashMap<(i32, i32, i32), Vec<u32>>,
    max_linear_speed: f32,
    max_angular_speed: f32,
    substep_dt: f32,
    world_mode: WorldMode,
    texinfo_surface: Vec<u16>,
    texinfo_surface2: Vec<u16>,
}

impl Default for PhysWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysWorld {
    pub fn new() -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = to_m([0.0, 0.0, -600.0]);
        world.integration_parameters.dt = 1.0 / 66.0;
        world.integration_parameters.contact_softness = rapier3d::dynamics::SpringCoefficients::new(DYNAMIC_CONTACT_FREQUENCY, 10.0);
        let world_body = world.insert_body(RigidBodyBuilder::fixed().user_data(0).build());
        let mut bodies = HashMap::default();
        bodies.insert(
            world_body,
            BodyState { user_data: 0, motion: MotionType::Static, motion_enabled: false, collisions: true, mass: 0.0, collision_events: false },
        );
        Self {
            shadows: HashMap::default(),
            players: HashMap::default(),
            player_ignore: HashSet::default(),
            player_pen: HashSet::default(),
            cgroup: HashMap::default(),
            wheels: HashMap::default(),
            weld_boost: HashMap::default(),
            source_welds: HashMap::default(),
            slick: HashSet::default(),
            terrain_recovery: terrain_recovery::TerrainRecovery::default(),
            motion_bodies: Vec::new(),
            world,
            world_body,
            bodies,
            constraints: HashMap::default(),
            breakable_constraints: HashSet::default(),
            spring_damping: HashMap::default(),
            tension_springs: HashSet::default(),
            nocollide: HashSet::default(),
            nocollide_count: HashMap::default(),
            contacts: Vec::new(),
            extra: Vec::new(),
            pairs: HashMap::default(),
            surfaces: SurfaceProps::new(),
            air_density: 2.0,
            water: Vec::new(),
            sim_time: 0.0,
            step_id: 1,
            settle: HashMap::default(),
            settle_steps: 0,
            max_events: 512,
            min_event_speed: 5.0 * INCHES_TO_METERS,
            broken: Vec::new(),
            bsp: None,
            world_colliders: Vec::new(),
            brush_colliders: HashSet::default(),
            recovery_hulls: Vec::new(),
            recovery_grid: HashMap::default(),
            max_linear_speed: 4000.0,
            max_angular_speed: 7_272.728,
            substep_dt: 1.0 / 66.0,
            world_mode: WorldMode::TriMesh,
            texinfo_surface: Vec::new(),
            texinfo_surface2: Vec::new(),
        }
    }

    pub fn world_body(&self) -> BodyId {
        BodyId(self.world_body)
    }

    pub fn set_water(&mut self, vols: &[([f32; 3], [f32; 3])]) {
        self.water = vols.iter().map(|(a, b)| (to_m(*a), to_m(*b))).collect();
    }

    pub fn set_buoyancy_ratio(&mut self, id: BodyId, r: f32) {
        let i = hidx(id.0);
        if let Some(e) = self.extra.get_mut(i) {
            e.buoyancy = r.max(0.0);
        }
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.wake_up(true);
        }
    }

    pub fn buoyancy_ratio(&self, id: BodyId) -> f32 {
        self.extra.get(hidx(id.0)).map(|e| e.buoyancy).unwrap_or(0.0)
    }

    pub fn set_gravity(&mut self, g: [f32; 3]) {
        let ng = to_m(g);
        if (ng - self.world.gravity).length_squared() < 1e-10 {
            return;
        }
        self.world.gravity = ng;
        let handles: Vec<RigidBodyHandle> = self.world.bodies.iter().filter(|(_, b)| b.is_dynamic()).map(|(h, _)| h).collect();
        for h in handles {
            self.world.wake_up(h, true);
        }
    }

    pub fn gravity(&self) -> [f32; 3] {
        from_m(self.world.gravity)
    }

    pub fn set_solver_iterations(&mut self, n: usize) {
        self.world.integration_parameters.num_solver_iterations = n.max(1);
    }

    pub fn set_max_speeds(&mut self, linear: f32, angular_deg: f32) {
        self.max_linear_speed = linear;
        self.max_angular_speed = angular_deg;
    }

    pub fn body_count(&self) -> usize {
        self.world.bodies.len()
    }

    pub fn active_body_count(&self) -> usize {
        self.world.islands.active_bodies().count()
    }

    pub fn load_bsp(&mut self, b: &bsp::Bsp) -> Result<(), bsp::BspError> {
        let col = BspCollision::build(b)?;
        self.load_bsp_collision(col);
        Ok(())
    }

    pub fn load_bsp_collision(&mut self, col: BspCollision) {
        self.load_bsp_collision_surfaces(col, Vec::new(), Vec::new());
    }

    pub fn load_bsp_collision_surfaces(&mut self, col: BspCollision, texinfo_surface: Vec<u16>, texinfo_surface2: Vec<u16>) {
        self.texinfo_surface2 = texinfo_surface2;
        for h in std::mem::take(&mut self.world_colliders) {
            self.world.remove_collider(h);
        }
        self.texinfo_surface = texinfo_surface;
        let mut shapes: Vec<(SharedShape, u16)> = Vec::new();
        self.brush_colliders.clear();
        self.recovery_hulls.clear();
        self.recovery_grid.clear();
        if self.world_mode == WorldMode::TriMesh {
            if let Some(m) = col.models.first() {
                for hull in &m.hulls {
                    if let Some(s) = hull_to_shape(hull).shared() {
                        let aabb = s.compute_aabb(&Pose::IDENTITY);
                        let (lo, hi) = (recovery_cell(aabb.mins), recovery_cell(aabb.maxs));
                        let span = (hi.0 - lo.0 + 1) as i64 * (hi.1 - lo.1 + 1) as i64 * (hi.2 - lo.2 + 1) as i64;
                        let id = self.recovery_hulls.len() as u32;
                        if span <= 4096 {
                            for x in lo.0..=hi.0 {
                                for y in lo.1..=hi.1 {
                                    for z in lo.2..=hi.2 {
                                        self.recovery_grid.entry((x, y, z)).or_default().push(id);
                                    }
                                }
                            }
                        } else {
                            self.recovery_grid.entry((i32::MIN, 0, 0)).or_default().push(id);
                        }
                        self.recovery_hulls.push((aabb, s));
                    }
                }
            }
        }
        match self.world_mode {
            WorldMode::TriMesh => {
                if let Some(m) = col.models.first() {
                    let (mut v, i, t) = m.mesh_tex_culled();
                    let (i, t) = fix_tjunctions(&mut v, &i, &t);
                    for (surf, (bv, bi)) in self.split_by_surface(&v, &i, &t) {
                        if let Some(s) = mesh_shape(&bv, bi, TriMeshFlags::FIX_INTERNAL_EDGES) {
                            shapes.push((s, surf));
                        }
                    }
                }
            }
            WorldMode::Convex => {
                if let Some(m) = col.models.first() {
                    for (k, hull) in m.hulls.iter().enumerate() {
                        if let Some(s) = hull_to_shape(hull).shared() {
                            shapes.push((s, self.tex_surface(m.hull_tex.get(k).copied().unwrap_or(-1))));
                        }
                    }
                }
            }
        }
        let brush_count = shapes.len();
        let (dv, di, mut dt) = col.displacement_mesh_tex();
        for t in dt.iter_mut() {
            if *t >= 0 {
                *t &= !crate::bspcol::DISP_SURFPROP2;
            }
        }
        for (surf, (bv, bi)) in self.split_by_surface(&dv, &di, &dt) {
            match mesh_shape(&bv, bi.clone(), TriMeshFlags::FIX_INTERNAL_EDGES_TWO_SIDED) {
                Some(s) => shapes.push((s, surf)),
                None => {
                    eprintln!("displacement mesh for surface {} ({} tris) has no edge topology, using plain mesh", surf, bi.len());
                    if let Some(s) = mesh_shape(&bv, bi, TriMeshFlags::empty()) {
                        shapes.push((s, surf));
                    }
                }
            }
        }
        for (k, (s, surf)) in shapes.into_iter().enumerate() {
            let c = self.surface_collider(ColliderBuilder::new(s), surf)
                .restitution_combine_rule(CoefficientCombineRule::WorldGeometricMean)
                .collision_groups(InteractionGroups::new(Group::GROUP_31, Group::ALL, rapier3d::geometry::InteractionTestMode::And))
                .build();
            let h = self.insert_collider(c, self.world_body);
            self.world_colliders.push(h);
            if k < brush_count && !self.recovery_hulls.is_empty() {
                self.brush_colliders.insert(h);
            }
        }
        self.bsp = Some(col);
    }

    pub fn texinfo_surface(&self, texinfo: i32) -> u16 {
        self.tex_surface(texinfo)
    }

    fn tex_surface(&self, texinfo: i32) -> u16 {
        if texinfo < 0 {
            return 0;
        }
        let ti = (texinfo & !crate::bspcol::DISP_SURFPROP2) as usize;
        let first = self.texinfo_surface.get(ti).copied().unwrap_or(0);
        if texinfo & crate::bspcol::DISP_SURFPROP2 != 0 {
            let second = self.texinfo_surface2.get(ti).copied().unwrap_or(0);
            if second != 0 {
                return second;
            }
        }
        first
    }

    #[allow(clippy::type_complexity)]
    fn split_by_surface(&self, v: &[[f32; 3]], idx: &[[u32; 3]], tex: &[i32]) -> Vec<(u16, (Vec<[f32; 3]>, Vec<[u32; 3]>))> {
        let mut groups: HashMap<u16, (Vec<[f32; 3]>, Vec<[u32; 3]>, HashMap<[i64; 3], u32>)> = HashMap::default();
        for (k, tri) in idx.iter().enumerate() {
            let surf = self.tex_surface(tex.get(k).copied().unwrap_or(-1));
            let g = groups.entry(surf).or_default();
            let mut out = [0u32; 3];
            for (j, &vi) in tri.iter().enumerate() {
                let p = v[vi as usize];
                let key = [(p[0] as f64 * 64.0).round() as i64, (p[1] as f64 * 64.0).round() as i64, (p[2] as f64 * 64.0).round() as i64];
                out[j] = *g.2.entry(key).or_insert_with(|| {
                    g.0.push(v[vi as usize]);
                    (g.0.len() - 1) as u32
                });
            }
            if out[0] != out[1] && out[1] != out[2] && out[0] != out[2] {
                g.1.push(out);
            }
        }
        let mut out: Vec<(u16, (Vec<[f32; 3]>, Vec<[u32; 3]>))> = groups.into_iter().map(|(s, (a, b, _))| (s, (a, b))).collect();
        out.sort_by_key(|(s, _)| *s);
        out
    }

    fn surface_collider(&self, cb: ColliderBuilder, surf: u16) -> ColliderBuilder {
        let d = self.surfaces.get(surf);
        cb.contact_skin(CONTACT_SKIN * INCHES_TO_METERS).friction(d.friction.max(0.0))
            .restitution(d.elasticity.max(0.0))
            .friction_combine_rule(CoefficientCombineRule::Multiply)
            .restitution_combine_rule(CoefficientCombineRule::Multiply)
            .user_data(surf as u128)
            .active_hooks(if d.elasticity > 1.0 { ActiveHooks::MODIFY_SOLVER_CONTACTS } else { ActiveHooks::empty() })
    }

    pub fn set_world_mode(&mut self, mode: WorldMode) {
        self.world_mode = mode;
    }

    pub fn bsp_collision(&self) -> Option<&BspCollision> {
        self.bsp.as_ref()
    }

    pub fn world_collider_count(&self) -> usize {
        self.world_colliders.len()
    }

    pub fn brush_model_shape(&self, model: usize) -> Option<CollisionShape> {
        let m = self.bsp.as_ref()?.models.get(model)?;
        m.shape()
    }

    pub fn surfaces(&self) -> &SurfaceProps {
        &self.surfaces
    }

    pub fn set_surfaces(&mut self, s: SurfaceProps) {
        self.surfaces = s;
    }

    pub fn add_surface_data(&mut self, text: &str) -> usize {
        self.surfaces.parse(text)
    }

    pub fn set_air_density(&mut self, d: f32) {
        self.air_density = d.max(0.0);
    }

    pub fn air_density(&self) -> f32 {
        self.air_density
    }

    pub fn sim_time(&self) -> f32 {
        self.sim_time
    }

    pub fn add_brush_model(&mut self, model: usize, pos: [f32; 3], ang: [f32; 3], motion: MotionType, user_data: u32) -> Option<BodyId> {
        let m = self.bsp.as_ref()?.models.get(model)?.clone();
        if m.hulls.is_empty() {
            return None;
        }
        let rb = match motion {
            MotionType::Dynamic => RigidBodyBuilder::dynamic(),
            MotionType::Kinematic => RigidBodyBuilder::kinematic_position_based(),
            MotionType::Static => RigidBodyBuilder::fixed(),
        }
        .pose(make_pose(pos, ang))
        .user_data(user_data as u128)
        .build();
        let h = self.world.insert_body(rb);
        let mut total = 0.0f32;
        let mut parts: Vec<(SharedShape, u16, f32)> = Vec::new();
        for (k, hull) in m.hulls.iter().enumerate() {
            let Some(s) = hull_to_shape(hull).shared() else { continue };
            let surf = self.tex_surface(m.hull_tex.get(k).copied().unwrap_or(-1));
            let mass = (s.mass_properties(1.0).mass() * self.surfaces.get(surf).density).max(0.01);
            total += mass;
            parts.push((s, surf, mass));
        }
        let scale = if total > 50000.0 { 50000.0 / total } else { 1.0 };
        let mut first = 0u16;
        for (k, (s, surf, mass)) in parts.into_iter().enumerate() {
            if k == 0 {
                first = surf;
            }
            let c = self.surface_collider(ColliderBuilder::new(s), surf)
                .restitution_combine_rule(prop_restitution(motion, true))
                .mass(mass * scale)
                .build();
            self.insert_collider(c, h);
        }
        let total = (total * scale).max(0.01);
        let dyn_body = motion == MotionType::Dynamic;
        self.bodies.insert(h, BodyState { user_data, motion, motion_enabled: dyn_body, collisions: true, mass: total, collision_events: dyn_body });
        let (area, ang_basis) = self.world.bodies.get(h).map(|b| compound_drag_basis(&self.world.colliders, b)).unwrap_or_default();
        let e = self.extra_mut(h);
        let radius = (area[0].max(area[1]).max(area[2])).sqrt() * 2.0;
        *e = BodyExtra { surface: first, drag_enabled: dyn_body, drag_coef: 1.0, ang_drag_coef: 1.0, area, ang_basis, radius, volume: 0.0, buoyancy: 0.0, ..Default::default() };
        Some(BodyId(h))
    }

    pub fn add_body(&mut self, shape: &CollisionShape, mass: f32, pos: [f32; 3], ang: [f32; 3], user_data: u32) -> Option<BodyId> {
        self.add_body_ex(shape, MotionType::Dynamic, mass, pos, ang, user_data)
    }

    pub fn add_kinematic(&mut self, shape: &CollisionShape, pos: [f32; 3], ang: [f32; 3], user_data: u32) -> Option<BodyId> {
        self.add_body_ex(shape, MotionType::Kinematic, 0.0, pos, ang, user_data)
    }

    pub fn add_static(&mut self, shape: &CollisionShape, pos: [f32; 3], ang: [f32; 3], user_data: u32) -> Option<BodyId> {
        self.add_body_ex(shape, MotionType::Static, 0.0, pos, ang, user_data)
    }

    pub fn add_body_ex(&mut self, shape: &CollisionShape, motion: MotionType, mass: f32, pos: [f32; 3], ang: [f32; 3], user_data: u32) -> Option<BodyId> {
        let params = BodyParams { mass: if mass > 0.0 { mass } else { 1.0 }, damping: 0.0, rot_damping: 0.0, ..Default::default() };
        self.add_body_with(shape, motion, &params, pos, ang, user_data)
    }

    pub fn add_body_with(&mut self, shape: &CollisionShape, motion: MotionType, params: &BodyParams, pos: [f32; 3], ang: [f32; 3], user_data: u32) -> Option<BodyId> {
        let s = shape.shared()?;
        let mass = if params.mass > 0.0 { params.mass.min(50000.0) } else { 1.0 };
        let rb = match motion {
            MotionType::Dynamic => RigidBodyBuilder::dynamic(),
            MotionType::Kinematic => RigidBodyBuilder::kinematic_position_based(),
            MotionType::Static => RigidBodyBuilder::fixed(),
        }
        .pose(make_pose(pos, ang))
        .linear_damping(params.damping.max(0.0))
        .angular_damping(params.rot_damping.max(0.0))
        .soft_ccd_prediction(if motion == MotionType::Dynamic { PROP_SOFT_CCD * INCHES_TO_METERS } else { 0.0 })
        .user_data(user_data as u128)
        .build();
        let h = self.world.insert_body(rb);
        let mp = build_mass_props(&s, mass, params.unit_inertia, params.mass_center, params.inertia_scale, params.rot_inertia_limit);
        let (area, ang_basis) = drag_basis(&*s, params.ortho_areas);
        let radius = s.compute_local_bounding_sphere().radius + mp.local_com.length();
        let volume = s.mass_properties(1.0).mass();
        let cb = self.surface_collider(ColliderBuilder::new(s), params.surface)
            .restitution_combine_rule(prop_restitution(motion, true))
            .mass_properties(mp);
        self.insert_collider(cb.build(), h);
        let dyn_body = motion == MotionType::Dynamic;
        self.bodies.insert(h, BodyState { user_data, motion, motion_enabled: dyn_body, collisions: true, mass, collision_events: dyn_body });
        let e = self.extra_mut(h);
        *e = BodyExtra {
            surface: params.surface,
            drag_enabled: dyn_body && params.drag != 0.0,
            drag_coef: params.drag,
            ang_drag_coef: params.drag,
            area,
            ang_basis,
            radius,
            volume,
            buoyancy: if dyn_body { 1.0 } else { 0.0 },
            ..Default::default()
        };
        if dyn_body {
            self.terrain_recovery.position_changed(h);
        }
        Some(BodyId(h))
    }

    fn extra_mut(&mut self, h: RigidBodyHandle) -> &mut BodyExtra {
        let i = hidx(h);
        if self.extra.len() <= i {
            self.extra.resize(i + 1, BodyExtra::default());
        }
        &mut self.extra[i]
    }

    fn extra(&self, h: RigidBodyHandle) -> Option<&BodyExtra> {
        self.extra.get(hidx(h))
    }

    pub fn remove_body(&mut self, id: BodyId) -> bool {
        if id.0 == self.world_body || !self.bodies.contains_key(&id.0) {
            return false;
        }
        let joints: Vec<ImpulseJointHandle> = self.world.impulse_joints.attached_joints(id.0).map(|(_, _, j, _)| j).collect();
        for j in joints {
            self.remove_constraint(ConstraintId(j));
        }
        let pairs: Vec<(RigidBodyHandle, RigidBodyHandle)> = self.nocollide.iter().filter(|(a, b)| *a == id.0 || *b == id.0).copied().collect();
        for (a, b) in pairs {
            self.remove_nocollide(BodyId(a), BodyId(b));
        }
        self.nocollide_count.remove(&id.0);
        self.bodies.remove(&id.0);
        self.shadows.remove(&id.0);
        self.players.remove(&id.0);
        self.player_ignore.remove(&id.0);
        self.cgroup.remove(&id.0);
        self.wheels.remove(&id.0);
        self.slick.remove(&id.0);
        self.terrain_recovery.remove(id.0);
        if let Some(e) = self.extra.get_mut(hidx(id.0)) {
            *e = BodyExtra::default();
        }
        self.world.remove_body(id.0).is_some()
    }

    pub fn set_collision_group(&mut self, id: BodyId, group: i32) {
        if !self.bodies.contains_key(&id.0) {
            return;
        }
        let prev = self.cgroup.insert(id.0, group);
        if prev != Some(group) && (group != 0 || prev.is_some_and(|p| p != 0)) {
            if group != 0 {
                self.set_filter_hook(id.0);
            }
            if !self.world.bodies.get(id.0).is_some_and(|b| b.is_sleeping()) {
                self.world.wake_up(id.0, true);
            }
        }
    }

    pub fn is_valid(&self, id: BodyId) -> bool {
        self.bodies.contains_key(&id.0)
    }

    pub fn user_data(&self, id: BodyId) -> Option<u32> {
        self.bodies.get(&id.0).map(|s| s.user_data)
    }

    pub fn set_user_data(&mut self, id: BodyId, user_data: u32) {
        if let Some(s) = self.bodies.get_mut(&id.0) {
            s.user_data = user_data;
        }
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.user_data = user_data as u128;
        }
    }

    pub fn body_ids(&self) -> impl Iterator<Item = BodyId> + '_ {
        self.bodies.keys().copied().filter(|h| *h != self.world_body).map(BodyId)
    }

    pub fn get_pos(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| from_m(b.translation()))
    }

    pub fn get_ang(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| quat_to_angles(*b.rotation()))
    }

    pub fn get_pos_ang(&self, id: BodyId) -> Option<([f32; 3], [f32; 3])> {
        self.world.bodies.get(id.0).map(|b| (from_m(b.translation()), quat_to_angles(*b.rotation())))
    }

    pub fn stats(&self) -> (usize, usize, usize, usize, usize) {
        let awake = self.world.islands.active_bodies().count();
        let pairs = self.world.narrow_phase.contact_pairs().count();
        let active = self.world.narrow_phase.contact_pairs().filter(|p| p.has_any_active_contact()).count();
        (self.world.bodies.len(), awake, pairs, active, self.world.impulse_joints.len())
    }

    pub fn pose_key(&self, id: BodyId) -> Option<u64> {
        let b = self.world.bodies.get(id.0)?;
        let t = b.translation();
        let q = b.rotation();
        let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ (b.colliders().len() as u64);
        for v in [t.x, t.y, t.z, q.x, q.y, q.z, q.w] {
            h = (h ^ v.to_bits() as u64).wrapping_mul(0x0100_0000_01b3);
        }
        for c in b.colliders() {
            let en = self.world.colliders.get(*c).map(|c| c.is_enabled() as u64 | ((c.is_sensor() as u64) << 1)).unwrap_or(4);
            h = (h ^ en ^ ((c.into_raw_parts().0 as u64) << 3)).wrapping_mul(0x0100_0000_01b3);
        }
        Some(h)
    }

    pub fn get_quat(&self, id: BodyId) -> Option<[f32; 4]> {
        self.world.bodies.get(id.0).map(|b| {
            let q = b.rotation();
            [q.x, q.y, q.z, q.w]
        })
    }

    pub fn get_mass_center(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| from_m(b.center_of_mass()))
    }

    pub fn set_pos(&mut self, id: BodyId, pos: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            let mut p = *b.position();
            let translation = to_m(pos);
            let changed = translation != p.translation;
            p.translation = translation;
            b.set_position(p, true);
            if changed && b.is_dynamic() {
                self.terrain_recovery.position_changed(id.0);
            }
        }
    }

    pub fn set_ang(&mut self, id: BodyId, ang: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            let mut p = *b.position();
            let rotation = angles_to_quat(ang);
            let changed = p.rotation.angle_between(rotation) > 1e-5;
            p.rotation = rotation;
            b.set_position(p, true);
            if changed && b.is_dynamic() {
                self.terrain_recovery.position_changed(id.0);
            }
        }
    }

    pub fn set_pos_ang(&mut self, id: BodyId, pos: [f32; 3], ang: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            let target = make_pose(pos, ang);
            let changed = b.position().translation != target.translation
                || b.position().rotation.angle_between(target.rotation) > 1e-5;
            b.set_position(target, true);
            if changed && b.is_dynamic() {
                self.terrain_recovery.position_changed(id.0);
            }
        }
    }

    pub fn reposition(&mut self, id: BodyId, pos: [f32; 3], ang: [f32; 3]) -> bool {
        let Some(b) = self.world.bodies.get_mut(id.0) else { return false };
        let target = make_pose(pos, ang);
        let cur = *b.position();
        let dp = (cur.translation - target.translation).length();
        let dr = cur.rotation.angle_between(target.rotation);
        if dp < 1e-4 && dr < 1e-5 {
            return false;
        }
        let small = dp < 0.1 * INCHES_TO_METERS && dr < 0.002;
        let wake = b.is_dynamic() || !small;
        b.set_position(target, wake);
        if !small && b.is_dynamic() {
            self.terrain_recovery.position_changed(id.0);
        }
        wake
    }

    pub fn follow_target(&mut self, id: BodyId, pos: [f32; 3], ang: [f32; 3]) {
        let Some(b) = self.world.bodies.get_mut(id.0) else { return };
        let target = make_pose(pos, ang);
        let cur = *b.position();
        if (cur.translation - target.translation).length() < 1e-4 && cur.rotation.angle_between(target.rotation) < 1e-5 {
            return;
        }
        if b.is_kinematic() {
            b.set_next_kinematic_position(target);
        } else {
            b.set_position(target, true);
        }
    }

    pub fn set_kinematic_target(&mut self, id: BodyId, pos: [f32; 3], ang: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            if b.is_kinematic() {
                b.set_next_kinematic_position(make_pose(pos, ang));
            } else {
                b.set_position(make_pose(pos, ang), true);
            }
        }
    }

    pub fn set_motion_type(&mut self, id: BodyId, motion: MotionType) {
        if id.0 == self.world_body {
            return;
        }
        let Some(st) = self.bodies.get_mut(&id.0) else { return };
        st.motion = motion;
        st.motion_enabled = motion == MotionType::Dynamic;
        let t = match motion {
            MotionType::Dynamic => RigidBodyType::Dynamic,
            MotionType::Kinematic => RigidBodyType::KinematicPositionBased,
            MotionType::Static => RigidBodyType::Fixed,
        };
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_body_type(t, true);
        }
        self.set_prop_restitution_rule(id, motion, motion == MotionType::Dynamic);
    }

    pub fn motion_type(&self, id: BodyId) -> Option<MotionType> {
        self.bodies.get(&id.0).map(|s| s.motion)
    }

    pub fn get_velocity(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| from_m(b.linvel()))
    }

    pub fn set_velocity(&mut self, id: BodyId, vel: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_linvel(to_m(vel), true);
        }
    }

    pub fn add_motion_accel(&mut self, id: BodyId, lin: Option<[f32; 3]>, ang_local_deg: Option<[f32; 3]>) {
        let i = hidx(id.0);
        if self.extra.len() <= i {
            self.extra.resize(i + 1, BodyExtra::default());
        }
        let e = &mut self.extra[i];
        if let Some(l) = lin {
            e.motion_lin += to_m(l);
        }
        if let Some(a) = ang_local_deg {
            e.motion_ang += rad3(a);
        }
        e.motion_on = true;
        self.motion_bodies.push(id.0);
    }

    pub fn add_velocity(&mut self, id: BodyId, vel: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            let v = b.linvel() + to_m(vel);
            b.set_linvel(v, true);
        }
    }

    pub fn get_angular_velocity(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| deg3(b.angvel()))
    }

    pub fn set_angular_velocity(&mut self, id: BodyId, angvel_deg: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_angvel(rad3(angvel_deg), true);
        }
    }

    pub fn set_shadow(&mut self, id: BodyId, params: ShadowParams) {
        let t = params.time_to_arrive;
        self.shadows.insert(id.0, (params, t));
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.wake_up(true);
        }
    }

    pub fn clear_shadow(&mut self, id: BodyId) {
        self.shadows.remove(&id.0);
    }

    pub fn set_slick_walls(&mut self, body: BodyId, on: bool) {
        if on {
            self.slick.insert(body.0);
        } else {
            self.slick.remove(&body.0);
        }
        self.refresh_collider_flags(body.0);
    }

    pub fn set_wheel_chassis(&mut self, wheel: BodyId, chassis: BodyId) {
        self.wheels.insert(wheel.0, chassis.0);
        self.refresh_collider_flags(wheel.0);
    }

    pub fn has_shadow(&self, id: BodyId) -> bool {
        self.shadows.contains_key(&id.0)
    }

    fn apply_shadows(&mut self, dt: f32) {
        if self.shadows.is_empty() || dt <= 0.0 {
            return;
        }
        let k = to_m([1.0, 0.0, 0.0]).x;
        let mut dead = Vec::new();
        for (h, (p, secs)) in self.shadows.iter_mut() {
            let Some(b) = self.world.bodies.get_mut(*h) else {
                dead.push(*h);
                continue;
            };
            let mut fraction = 1.0f32;
            if *secs > 0.0 {
                fraction = (dt / *secs).min(1.0);
            }
            *secs = (*secs - dt).max(0.0);
            if fraction <= 0.0 {
                continue;
            }
            let scale = fraction / dt;
            let target = make_pose(p.pos, p.ang);
            let local_com = b.mass_properties().local_mprops.local_com;
            let tgt_com = target.transform_point(local_com);
            let cur_com = b.center_of_mass();
            let delta = tgt_com - cur_com;
            if p.teleport_distance > 0.0 && delta.length() > p.teleport_distance * k {
                b.set_position(target, true);
                b.set_linvel(Vector::ZERO, true);
                b.set_angvel(Vector::ZERO, true);
                continue;
            }
            let ctl = |speed: Vector, delta: Vector, max: f32, maxdamp: f32| -> Vector {
                let speed = if speed.length_squared() < 1e-6 { Vector::ZERO } else { speed };
                let mut acc = if max > 0.0 {
                    let a = delta * scale;
                    let l = a.length();
                    if l > max { a * (max / l) } else { a }
                } else {
                    Vector::ZERO
                };
                if maxdamp > 0.0 {
                    let d = speed * -p.damp_factor;
                    let l = d.length();
                    acc += if l > maxdamp { d * (maxdamp / l) } else { d };
                }
                speed + acc
            };
            let v = ctl(b.linvel(), delta, p.max_speed * k, p.max_damp_speed * k);
            let mut dq = target.rotation * b.rotation().inverse();
            if dq.w < 0.0 {
                dq = -dq;
            }
            let rot_err = if 1.0 - dq.w.abs() < 1e-6 { Vector::ZERO } else { dq.to_scaled_axis() };
            let rot_err = if rot_err.is_finite() { rot_err } else { Vector::ZERO };
            let w = ctl(b.angvel(), rot_err, p.max_angular.to_radians(), p.max_damp_angular.to_radians());
            if v.is_finite() {
                b.set_linvel(v, true);
            }
            if w.is_finite() {
                b.set_angvel(w, true);
            }
        }
        for h in dead {
            self.shadows.remove(&h);
        }
    }

    pub fn shadow_control(&mut self, id: BodyId, pos: [f32; 3], ang: [f32; 3], dt: f32, max_speed: f32, max_angular_deg: f32) {
        let Some(b) = self.world.bodies.get_mut(id.0) else { return };
        if dt <= 0.0 {
            return;
        }
        let target = make_pose(pos, ang);
        let local_com = b.mass_properties().local_mprops.local_com;
        let tgt_com = target.transform_point(local_com);
        let cur_com = b.center_of_mass();
        let mut v = (tgt_com - cur_com) / dt;
        let vmax = to_m([max_speed, 0.0, 0.0]).x;
        let vl = v.length();
        if vl > vmax && vl > 0.0 {
            v *= vmax / vl;
        }
        let mut dq = target.rotation * b.rotation().inverse();
        if dq.w < 0.0 {
            dq = -dq;
        }
        let axis = if 1.0 - dq.w.abs() < 1e-6 { Vector::ZERO } else { dq.to_scaled_axis() };
        let mut w = if axis.is_finite() { axis / dt } else { Vector::ZERO };
        let wmax = max_angular_deg.to_radians();
        let wl = w.length();
        if wl > wmax && wl > 0.0 {
            w *= wmax / wl;
        }
        if v.is_finite() {
            b.set_linvel(v, true);
        }
        if w.is_finite() {
            b.set_angvel(w, true);
        }
    }

    pub fn get_local_angular_velocity(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| deg3(b.rotation().inverse() * b.angvel()))
    }

    pub fn set_local_angular_velocity(&mut self, id: BodyId, angvel_deg: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            let w = *b.rotation() * rad3(angvel_deg);
            b.set_angvel(w, true);
        }
    }

    pub fn get_velocity_at_point(&self, id: BodyId, world_pos: [f32; 3]) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| from_m(b.velocity_at_point(to_m(world_pos))))
    }

    pub fn apply_force_center(&mut self, id: BodyId, impulse: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.apply_impulse(to_m(impulse), true);
        }
    }

    pub fn apply_force_offset(&mut self, id: BodyId, impulse: [f32; 3], world_pos: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.apply_impulse_at_point(to_m(impulse), to_m(world_pos), true);
        }
    }

    pub fn apply_torque(&mut self, id: BodyId, angular_impulse: [f32; 3]) {
        let s = DEG;
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.apply_torque_impulse(Vector::new(angular_impulse[0] * s, angular_impulse[1] * s, angular_impulse[2] * s), true);
        }
    }

    pub fn add_force(&mut self, id: BodyId, force: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.add_force(to_m(force), true);
        }
    }

    pub fn add_torque(&mut self, id: BodyId, torque: [f32; 3]) {
        let s = INCHES_TO_METERS * INCHES_TO_METERS;
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.add_torque(Vector::new(torque[0] * s, torque[1] * s, torque[2] * s), true);
        }
    }

    pub fn clear_forces(&mut self, id: BodyId) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.reset_forces(false);
            b.reset_torques(false);
        }
    }

    pub fn set_mass(&mut self, id: BodyId, mass: f32) {
        if id.0 == self.world_body || mass <= 0.0 {
            return;
        }
        let Some(st) = self.bodies.get_mut(&id.0) else { return };
        let old = st.mass.max(1e-6);
        st.mass = mass;
        let Some(b) = self.world.bodies.get(id.0) else { return };
        let colliders: Vec<ColliderHandle> = b.colliders().to_vec();
        let n = colliders.len().max(1) as f32;
        for c in colliders {
            if let Some(co) = self.world.colliders.get_mut(c) {
                let mut mp = co.mass_properties();
                let m = mp.mass();
                mp.set_mass(if m > 0.0 { m * mass / old } else { mass / n }, true);
                co.set_mass_properties(mp);
            }
        }
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.recompute_mass_properties_from_colliders(&self.world.colliders);
            b.wake_up(true);
        }
    }

    pub fn set_inertia(&mut self, id: BodyId, inertia: [f32; 3]) {
        if id.0 == self.world_body || inertia.iter().any(|v| v.is_nan() || *v <= 0.0) {
            return;
        }
        let Some(b) = self.world.bodies.get(id.0) else { return };
        let cur = b.mass_properties().local_mprops.principal_inertia();
        let colliders: Vec<ColliderHandle> = b.colliders().to_vec();
        let target = Vector::new(inertia[0], inertia[1], inertia[2]);
        for c in colliders {
            if let Some(co) = self.world.colliders.get_mut(c) {
                let mp = co.mass_properties();
                let pi = mp.principal_inertia();
                let ratio = Vector::new(target.x / cur.x.max(1e-9), target.y / cur.y.max(1e-9), target.z / cur.z.max(1e-9));
                let ni = Vector::new(pi.x * ratio.x, pi.y * ratio.y, pi.z * ratio.z);
                co.set_mass_properties(MassProperties::with_principal_inertia_frame(mp.local_com, mp.mass(), ni, mp.principal_inertia_local_frame));
            }
        }
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.recompute_mass_properties_from_colliders(&self.world.colliders);
            b.wake_up(true);
        }
    }

    pub fn get_local_mass_center(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| from_m(b.mass_properties().local_mprops.local_com))
    }

    pub fn get_energy(&self, id: BodyId) -> Option<f32> {
        let b = self.world.bodies.get(id.0)?;
        let mp = &b.mass_properties().local_mprops;
        let m = mp.mass();
        let v = b.linvel();
        let w = b.rotation().inverse() * b.angvel();
        let i = mp.principal_inertia();
        let e = 0.5 * m * v.length_squared() + 0.5 * (i.x * w.x * w.x + i.y * w.y * w.y + i.z * w.z * w.z);
        Some(e * METERS_TO_INCHES * METERS_TO_INCHES)
    }

    pub fn set_drag_enabled(&mut self, id: BodyId, enable: bool) {
        if self.motion_type(id) != Some(MotionType::Dynamic) {
            return;
        }
        self.extra_mut(id.0).drag_enabled = enable;
    }

    pub fn is_drag_enabled(&self, id: BodyId) -> bool {
        self.extra(id.0).is_some_and(|e| e.drag_enabled)
    }

    pub fn set_drag_coefficient(&mut self, id: BodyId, linear: Option<f32>, angular: Option<f32>) {
        if !self.bodies.contains_key(&id.0) {
            return;
        }
        let e = self.extra_mut(id.0);
        if let Some(l) = linear {
            e.drag_coef = l;
        }
        if let Some(a) = angular {
            e.ang_drag_coef = a;
        }
    }

    pub fn drag_coefficients(&self, id: BodyId) -> Option<(f32, f32)> {
        self.extra(id.0).map(|e| (e.drag_coef, e.ang_drag_coef))
    }

    pub fn surface_of(&self, id: BodyId) -> u16 {
        self.extra(id.0).map(|e| e.surface).unwrap_or(0)
    }

    pub fn set_friction_scale(&mut self, id: BodyId, scale: f32) {
        if !self.bodies.contains_key(&id.0) {
            return;
        }
        self.extra_mut(id.0).friction_scale = scale;
        let surf = self.surface_of(id);
        self.set_surface(id, surf);
    }

    pub fn set_surface(&mut self, id: BodyId, surf: u16) {
        let Some(st) = self.bodies.get(&id.0) else { return };
        let restitution_rule = prop_restitution(st.motion, st.motion_enabled);
        self.extra_mut(id.0).surface = surf;
        let fs = self.extra(id.0).map(|e| if e.friction_scale > 0.0 { e.friction_scale } else { 1.0 }).unwrap_or(1.0);
        let surface = self.surfaces.get(surf);
        let friction = surface.friction.max(0.0) * fs;
        let restitution = surface.elasticity.max(0.0);
        let friction_rule = CoefficientCombineRule::Multiply;
        let Some(body) = self.world.bodies.get(id.0) else { return };
        let mut changed = false;
        for &handle in body.colliders() {
            let Some(collider) = self.world.colliders.get(handle) else { continue };
            if collider.user_data == surf as u128
                && collider.friction() == friction
                && collider.restitution() == restitution
                && collider.friction_combine_rule() == friction_rule
                && collider.restitution_combine_rule() == restitution_rule
            {
                continue;
            }
            let Some(collider) = self.world.colliders.get_mut(handle) else { continue };
            collider.set_friction(friction);
            collider.set_restitution(restitution);
            collider.set_friction_combine_rule(friction_rule);
            collider.set_restitution_combine_rule(restitution_rule);
            collider.user_data = surf as u128;
            changed = true;
        }
        if changed {
            self.refresh_collider_flags(id.0);
        }
    }

    pub fn get_mass(&self, id: BodyId) -> Option<f32> {
        self.bodies.get(&id.0).map(|s| s.mass)
    }

    pub fn get_inertia(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| {
            let i = b.mass_properties().local_mprops.principal_inertia();
            [i.x, i.y, i.z]
        })
    }

    pub fn enable_motion(&mut self, id: BodyId, enable: bool) {
        if id.0 == self.world_body {
            return;
        }
        let Some(st) = self.bodies.get_mut(&id.0) else { return };
        if st.motion != MotionType::Dynamic || st.motion_enabled == enable {
            return;
        }
        st.motion_enabled = enable;
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            if enable {
                b.set_body_type(RigidBodyType::Dynamic, true);
            } else {
                b.set_linvel(Vector::ZERO, false);
                b.set_angvel(Vector::ZERO, false);
                b.set_body_type(RigidBodyType::Fixed, false);
            }
        }
        self.set_prop_restitution_rule(id, MotionType::Dynamic, enable);
    }

    fn set_prop_restitution_rule(&mut self, id: BodyId, motion: MotionType, motion_enabled: bool) {
        let Some(body) = self.world.bodies.get(id.0) else { return };
        let rule = prop_restitution(motion, motion_enabled);
        for &collider in body.colliders() {
            if let Some(co) = self.world.colliders.get_mut(collider) {
                co.set_restitution_combine_rule(rule);
            }
        }
    }

    pub fn is_motion_enabled(&self, id: BodyId) -> bool {
        self.bodies.get(&id.0).is_some_and(|s| s.motion_enabled)
    }

    pub fn enable_gravity(&mut self, id: BodyId, enable: bool) {
        let boosted = !enable && self.weld_boost.values().any(|h| *h == id.0);
        let own = self.bodies.get(&id.0).map(|s| s.mass).unwrap_or(0.0);
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            let total = b.mass();
            let scale = if enable { 1.0 } else if boosted && total > own && total > 0.0 { (total - own) / total } else { 0.0 };
            b.set_gravity_scale(scale, true);
        }
        self.apply_damping(id);
    }

    fn apply_damping(&mut self, id: BodyId) {
        let Some((l0, a0)) = self.world.bodies.get(id.0).map(|b| (b.linear_damping(), b.angular_damping())) else { return };
        let i = hidx(id.0);
        if self.extra.len() <= i {
            self.extra.resize(i + 1, BodyExtra::default());
        }
        if !self.extra[i].damp_set {
            self.extra[i].damp_set = true;
            self.extra[i].damp_lin = l0;
            self.extra[i].damp_ang = a0;
        }
        let e = self.extra[i];
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            let on = b.gravity_scale() != 0.0;
            b.set_linear_damping(if on { e.damp_lin } else { 0.0 });
            b.set_angular_damping(if on { e.damp_ang } else { 0.0 });
        }
    }

    pub fn is_gravity_enabled(&self, id: BodyId) -> bool {
        self.world.bodies.get(id.0).is_some_and(|b| b.gravity_scale() != 0.0)
    }

    pub fn set_gravity_scale(&mut self, id: BodyId, scale: f32) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_gravity_scale(scale, true);
        }
        self.apply_damping(id);
    }

    pub fn enable_collisions(&mut self, id: BodyId, enable: bool) {
        let Some(st) = self.bodies.get_mut(&id.0) else { return };
        st.collisions = enable;
        let groups = if !enable {
            InteractionGroups::none()
        } else if self.players.contains_key(&id.0) {
            player::player_groups()
        } else {
            InteractionGroups::all()
        };
        let colliders: Vec<ColliderHandle> = self.world.bodies.get(id.0).map(|b| b.colliders().to_vec()).unwrap_or_default();
        for c in colliders {
            if let Some(co) = self.world.colliders.get_mut(c) {
                co.set_collision_groups(groups);
            }
        }
        self.world.wake_up(id.0, true);
    }

    pub fn detach_collisions(&mut self, id: BodyId) {
        let colliders: Vec<ColliderHandle> = self.world.bodies.get(id.0).map(|b| b.colliders().to_vec()).unwrap_or_default();
        for c in colliders {
            if let Some(co) = self.world.colliders.get_mut(c) {
                co.set_collision_groups(InteractionGroups::none());
                co.set_enabled(false);
            }
        }
    }

    pub fn is_collision_enabled(&self, id: BodyId) -> bool {
        self.bodies.get(&id.0).is_some_and(|s| s.collisions)
    }

    pub fn set_collision_events(&mut self, id: BodyId, enable: bool) {
        let Some(st) = self.bodies.get_mut(&id.0) else { return };
        st.collision_events = enable;
        self.refresh_collider_flags(id.0);
    }

    pub fn set_damping(&mut self, id: BodyId, linear: f32, angular: f32) {
        if self.world.bodies.get(id.0).is_none() {
            return;
        }
        let i = hidx(id.0);
        if self.extra.len() <= i {
            self.extra.resize(i + 1, BodyExtra::default());
        }
        let e = &mut self.extra[i];
        e.damp_set = true;
        e.damp_lin = linear.max(0.0);
        e.damp_ang = angular.max(0.0);
        self.apply_damping(id);
    }

    pub fn get_damping(&self, id: BodyId) -> Option<(f32, f32)> {
        if let Some(e) = self.extra.get(hidx(id.0)) {
            if e.damp_set && self.world.bodies.get(id.0).is_some() {
                return Some((e.damp_lin, e.damp_ang));
            }
        }
        self.world.bodies.get(id.0).map(|b| (b.linear_damping(), b.angular_damping()))
    }

    pub fn set_soft_ccd(&mut self, id: BodyId, distance: f32) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_soft_ccd_prediction(distance * INCHES_TO_METERS);
        }
    }

    pub fn set_contact_skin(&mut self, id: BodyId, skin: f32) {
        let hs: Vec<ColliderHandle> = self.world.bodies.get(id.0).map(|b| b.colliders().to_vec()).unwrap_or_default();
        for h in hs {
            if let Some(c) = self.world.colliders.get_mut(h) {
                c.set_contact_skin(skin * INCHES_TO_METERS);
            }
        }
    }

    pub fn set_ccd(&mut self, id: BodyId, enable: bool) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.enable_ccd(enable);
        }
    }

    pub fn wake(&mut self, id: BodyId) {
        if self.world.bodies.get(id.0).is_some_and(|b| b.is_dynamic()) {
            self.world.wake_up(id.0, true);
        }
    }

    pub fn sleep(&mut self, id: BodyId) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            if b.is_dynamic() {
                b.sleep();
            }
        }
    }

    pub fn set_allow_sleep(&mut self, id: BodyId, allow: bool) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            *b.activation_mut() = if allow { RigidBodyActivation::active() } else { RigidBodyActivation::cannot_sleep() };
            b.wake_up(true);
        }
    }

    pub fn active_bodies_with_data(&self) -> impl Iterator<Item = (BodyId, u32)> + '_ {
        self.world.islands.active_bodies().filter_map(move |h| self.bodies.get(&h).map(|st| (BodyId(h), st.user_data)))
    }

    pub fn any_active(&self) -> bool {
        self.world.islands.active_bodies().next().is_some()
    }

    pub fn is_asleep(&self, id: BodyId) -> bool {
        self.world.bodies.get(id.0).is_some_and(|b| b.is_sleeping())
    }

    pub fn set_material(&mut self, id: BodyId, mat: Material) {
        let colliders: Vec<ColliderHandle> = self.world.bodies.get(id.0).map(|b| b.colliders().to_vec()).unwrap_or_default();
        for c in colliders {
            if let Some(co) = self.world.colliders.get_mut(c) {
                co.set_friction(mat.friction.max(0.0));
                co.set_restitution(mat.elasticity.max(0.0));
            }
        }
        self.refresh_collider_flags(id.0);
    }

    pub fn get_material(&self, id: BodyId) -> Option<Material> {
        let b = self.world.bodies.get(id.0)?;
        let co = self.world.colliders.get(*b.colliders().first()?)?;
        Some(Material { friction: co.friction(), elasticity: co.restitution() })
    }

    pub fn get_aabb(&self, id: BodyId) -> Option<([f32; 3], [f32; 3])> {
        let b = self.world.bodies.get(id.0)?;
        let mut out: Option<(Vector, Vector)> = None;
        for c in b.colliders() {
            let Some(co) = self.world.colliders.get(*c) else { continue };
            let a = co.compute_aabb();
            out = Some(match out {
                None => (a.mins, a.maxs),
                Some((mn, mx)) => (mn.min(a.mins), mx.max(a.maxs)),
            });
        }
        out.map(|(mn, mx)| (from_m(mn), from_m(mx)))
    }

    pub fn add_nocollide(&mut self, a: BodyId, b: BodyId) {
        if a == b || !self.nocollide.insert(ordered(a.0, b.0)) {
            return;
        }
        for h in [a.0, b.0] {
            *self.nocollide_count.entry(h).or_insert(0) += 1;
            self.refresh_collider_flags(h);
        }
        self.world.wake_up(a.0, true);
        self.world.wake_up(b.0, true);
    }

    pub fn remove_nocollide(&mut self, a: BodyId, b: BodyId) {
        if !self.nocollide.remove(&ordered(a.0, b.0)) {
            return;
        }
        for h in [a.0, b.0] {
            if let Some(n) = self.nocollide_count.get_mut(&h) {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    self.nocollide_count.remove(&h);
                }
            }
            self.refresh_collider_flags(h);
        }
        if self.world.bodies.get(a.0).is_some_and(|x| x.is_dynamic()) {
            self.world.wake_up(a.0, true);
        }
        if self.world.bodies.get(b.0).is_some_and(|x| x.is_dynamic()) {
            self.world.wake_up(b.0, true);
        }
    }

    pub fn bodies_can_touch(&self, a: BodyId, b: BodyId) -> bool {
        if self.has_nocollide(a, b) {
            return false;
        }
        !self.world.impulse_joints.joints_between(a.0, b.0).any(|(_, j)| !j.data.contacts_enabled())
    }

    pub fn has_nocollide(&self, a: BodyId, b: BodyId) -> bool {
        self.nocollide.contains(&ordered(a.0, b.0))
    }

    fn refresh_collider_flags(&mut self, h: RigidBodyHandle) {
        let filter = if self.nocollide_count.contains_key(&h) || self.player_ignore.contains(&h) || self.terrain_recovery.contains(h) { ActiveHooks::FILTER_CONTACT_PAIRS } else { ActiveHooks::empty() };
        let wheel = if self.wheels.contains_key(&h) || self.slick.contains(&h) { ActiveHooks::MODIFY_SOLVER_CONTACTS } else { ActiveHooks::empty() };
        let Some(body) = self.world.bodies.get(h) else { return };
        for &handle in body.colliders() {
            let Some(collider) = self.world.colliders.get(handle) else { continue };
            let clamp = if collider.restitution() > 1.0 { ActiveHooks::MODIFY_SOLVER_CONTACTS } else { ActiveHooks::empty() };
            let hooks = filter | clamp | wheel;
            if collider.active_hooks() != hooks {
                if let Some(collider) = self.world.colliders.get_mut(handle) {
                    collider.set_active_hooks(hooks);
                }
            }
        }
    }

    fn insert_collider(&mut self, c: Collider, parent: RigidBodyHandle) -> ColliderHandle {
        let h = self.world.insert_collider(c, Some(parent));
        if let Some(co) = self.world.colliders.get(h) {
            let aabb = co.compute_aabb();
            self.world.broad_phase.set_aabb(&self.world.integration_parameters, h, aabb);
        }
        h
    }

    fn pose_of(&self, h: RigidBodyHandle) -> Pose {
        self.world.bodies.get(h).map(|b| *b.position()).unwrap_or(Pose::IDENTITY)
    }

    fn insert_joint(&mut self, kind: ConstraintKind, a: BodyId, b: BodyId, mut joint: GenericJoint, params: ConstraintParams) -> Option<ConstraintId> {
        if a == b || !self.bodies.contains_key(&a.0) || !self.bodies.contains_key(&b.0) {
            return None;
        }
        joint.set_contacts_enabled(!params.nocollide);
        for id in [a.0, b.0] {
            if let Some(body) = self.world.bodies.get_mut(id) {
                if body.is_dynamic() && body.additional_solver_iterations() < JOINT_EXTRA_ITERATIONS {
                    body.set_additional_solver_iterations(JOINT_EXTRA_ITERATIONS);
                }
            }
        }
        let h = self.world.impulse_joints.insert(a.0, b.0, joint, true);
        if params.force_limit > 0.0 || params.torque_limit > 0.0 {
            self.breakable_constraints.insert(h);
        }
        self.constraints.insert(
            h,
            ConstraintState {
                info: ConstraintInfo {
                    kind,
                    a,
                    b,
                    user_data: params.user_data,
                    force_limit: params.force_limit,
                    torque_limit: params.torque_limit,
                    last_force: 0.0,
                    last_torque: 0.0,
                },
            },
        );
        Some(ConstraintId(h))
    }

    fn insert_weld(&mut self, a: BodyId, b: BodyId, params: ConstraintParams) -> Option<ConstraintId> {
        let pa = self.pose_of(a.0);
        let pb = self.pose_of(b.0);
        let joint = GenericJointBuilder::new(JointAxesMask::LOCKED_FIXED_AXES).local_frame1(pa.inverse() * pb).local_frame2(Pose::IDENTITY).build();
        self.insert_joint(ConstraintKind::Weld, a, b, joint, params)
    }

    pub fn add_weld(&mut self, a: BodyId, b: BodyId, params: ConstraintParams) -> Option<ConstraintId> {
        let id = self.insert_weld(a, b, params)?;
        let ma = self.bodies.get(&a.0).map(|s| s.mass).unwrap_or(0.0);
        let mb = self.bodies.get(&b.0).map(|s| s.mass).unwrap_or(0.0);
        let (light, heavy_mass, light_mass) = if ma < mb { (a.0, mb, ma) } else { (b.0, ma, mb) };
        if light_mass > 0.0 && heavy_mass > light_mass * WELD_MASS_RATIO && !self.weld_boost.values().any(|h| *h == light) {
            if let Some(body) = self.world.bodies.get_mut(light) {
                if body.is_dynamic() && body.gravity_scale() == 0.0 {
                    let add = heavy_mass / WELD_MASS_RATIO - light_mass;
                    body.set_additional_mass(add, true);
                    body.set_gravity_scale(add / (add + light_mass), true);
                    self.weld_boost.insert(id.0, light);
                }
            }
        }
        Some(id)
    }

    pub fn add_source_weld(&mut self, a: BodyId, b: BodyId, params: ConstraintParams) -> Option<ConstraintId> {
        let id = self.add_weld(a, b, params)?;
        if params.force_limit > 0.0 {
            self.source_welds.insert(id.0, Vector::ZERO);
            if let Some(joint) = self.world.impulse_joints.get_mut(id.0, false) {
                joint.solver_impulse_sum = Some([0.0; 6]);
            }
        }
        Some(id)
    }

    pub fn add_ballsocket(&mut self, a: BodyId, b: BodyId, local_a: [f32; 3], local_b: [f32; 3], params: ConstraintParams) -> Option<ConstraintId> {
        let joint = GenericJointBuilder::new(JointAxesMask::LOCKED_SPHERICAL_AXES).local_anchor1(to_m(local_a)).local_anchor2(to_m(local_b)).build();
        self.insert_joint(ConstraintKind::BallSocket, a, b, joint, params)
    }

    pub fn add_ballsocket_world(&mut self, a: BodyId, b: BodyId, world_pos: [f32; 3], params: ConstraintParams) -> Option<ConstraintId> {
        let w = to_m(world_pos);
        let la = from_m(self.pose_of(a.0).inverse_transform_point(w));
        let lb = from_m(self.pose_of(b.0).inverse_transform_point(w));
        self.add_ballsocket(a, b, la, lb, params)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_rope(&mut self, a: BodyId, b: BodyId, local_a: [f32; 3], local_b: [f32; 3], length: f32, rigid: bool, params: ConstraintParams) -> Option<ConstraintId> {
        let len = (length * INCHES_TO_METERS).max(0.0);
        let mut joint = GenericJointBuilder::new(JointAxesMask::empty())
            .coupled_axes(JointAxesMask::LIN_AXES)
            .local_anchor1(to_m(local_a))
            .local_anchor2(to_m(local_b))
            .build();
        set_rope(&mut joint, len, rigid);
        self.insert_joint(ConstraintKind::Rope, a, b, joint, params)
    }

    pub fn set_rope_length(&mut self, id: ConstraintId, length: f32, rigid: bool) {
        let len = (length * INCHES_TO_METERS).max(0.0);
        if let Some(j) = self.world.impulse_joints.get_mut(id.0, true) {
            set_rope(&mut j.data, len, rigid);
        }
    }

    pub fn add_spring(&mut self, a: BodyId, b: BodyId, local_a: [f32; 3], local_b: [f32; 3], spring: SpringParams, params: ConstraintParams) -> Option<ConstraintId> {
        let relative = spring.relative_damping.clamp(0.0, MAX_SPRING_RELATIVE_DAMPING);
        let damping = spring.damping.max(0.0) + relative;
        let mut joint = SpringJointBuilder::new(spring.rest_length * INCHES_TO_METERS, spring.stiffness, damping)
            .spring_model(MotorModel::ForceBased)
            .local_anchor1(to_m(local_a))
            .local_anchor2(to_m(local_b))
            .build();
        joint.data.motor_axes.set(JointAxesMask::LIN_X, spring.stiffness != 0.0 || damping != 0.0);
        let id = self.insert_joint(ConstraintKind::Spring, a, b, joint.data, params)?;
        if relative > 0.0 {
            self.spring_damping.insert(id.0, relative);
        }
        if spring.stretch_only {
            self.tension_springs.insert(id.0);
        }
        Some(id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_ragdoll_constraint(&mut self, a: BodyId, b: BodyId, world_pos: [f32; 3], world_ang: [f32; 3], limits: [[f32; 2]; 3], only_rotation: bool, params: ConstraintParams) -> Option<ConstraintId> {
        let frame = make_pose(world_pos, world_ang);
        let mut locked = if only_rotation { JointAxesMask::empty() } else { JointAxesMask::LIN_AXES };
        let axes = [(JointAxis::AngX, JointAxesMask::ANG_X), (JointAxis::AngY, JointAxesMask::ANG_Y), (JointAxis::AngZ, JointAxesMask::ANG_Z)];
        let mut ranged = Vec::new();
        for (k, (ax, mask)) in axes.iter().enumerate() {
            let lo = limits[k][0].min(limits[k][1]);
            let hi = limits[k][0].max(limits[k][1]);
            if hi - lo < 0.01 {
                locked |= *mask;
            } else if hi - lo < 359.9 {
                ranged.push((*ax, lo, hi));
            }
        }
        let mut joint = GenericJointBuilder::new(locked)
            .local_frame1(self.pose_of(a.0).inverse() * frame)
            .local_frame2(self.pose_of(b.0).inverse() * frame)
            .build();
        for (ax, lo, hi) in ranged {
            joint.set_limits(ax, [lo * DEG, hi * DEG]);
        }
        self.insert_joint(ConstraintKind::BallSocket, a, b, joint, params)
    }

    pub fn set_spring_params(&mut self, id: ConstraintId, rest_length: Option<f32>, stiffness: Option<f32>, damping: Option<f32>) {
        let Some(j) = self.world.impulse_joints.get(id.0) else { return };
        if !self.constraints.get(&id.0).is_some_and(|s| s.info.kind == ConstraintKind::Spring) {
            return;
        }
        let m = j.data.motors[JointAxis::LinX as usize];
        let target = rest_length.map(|l| l.max(0.0) * INCHES_TO_METERS).unwrap_or(m.target_pos);
        let k = stiffness.unwrap_or(m.stiffness);
        let d = damping.map(|d| d.max(0.0) + self.spring_damping.get(&id.0).copied().unwrap_or(0.0)).unwrap_or(m.damping);
        if (target - m.target_pos).abs() < 1e-6 && (k - m.stiffness).abs() <= 1e-6 * m.stiffness.abs().max(1.0) && (d - m.damping).abs() <= 1e-6 * m.damping.abs().max(1.0) {
            return;
        }
        if let Some(j) = self.world.impulse_joints.get_mut(id.0, true) {
            j.data.set_motor_position(JointAxis::LinX, target, k, d);
            if k == 0.0 && d == 0.0 {
                j.data.motor_axes.remove(JointAxesMask::LIN_X);
                j.data.motors[JointAxis::LinX as usize].impulse = 0.0;
            }
        }
    }

    pub fn add_hinge(&mut self, a: BodyId, b: BodyId, world_pivot: [f32; 3], world_axis: [f32; 3], params: ConstraintParams) -> Option<ConstraintId> {
        let frame = axis_frame(to_m(world_pivot), Vector::from(world_axis));
        let joint = GenericJointBuilder::new(JointAxesMask::LOCKED_REVOLUTE_AXES)
            .local_frame1(self.pose_of(a.0).inverse() * frame)
            .local_frame2(self.pose_of(b.0).inverse() * frame)
            .build();
        self.insert_joint(ConstraintKind::Hinge, a, b, joint, params)
    }

    pub fn set_hinge_limits(&mut self, id: ConstraintId, min_deg: f32, max_deg: f32) {
        if let Some(j) = self.world.impulse_joints.get_mut(id.0, true) {
            j.data.set_limits(JointAxis::AngX, [min_deg * DEG, max_deg * DEG]);
        }
    }

    pub fn set_hinge_motor(&mut self, id: ConstraintId, target_vel_deg: f32, max_torque: f32) {
        if let Some(j) = self.world.impulse_joints.get_mut(id.0, true) {
            j.data.set_motor_velocity(JointAxis::AngX, target_vel_deg * DEG, 1.0);
            j.data.set_motor_max_force(JointAxis::AngX, max_torque * INCHES_TO_METERS * INCHES_TO_METERS);
        }
    }

    pub fn add_slider(&mut self, a: BodyId, b: BodyId, world_pos_a: [f32; 3], world_pos_b: [f32; 3], params: ConstraintParams) -> Option<ConstraintId> {
        let pa = to_m(world_pos_a);
        let pb = to_m(world_pos_b);
        let d = pb - pa;
        let axis = if d.length_squared() > 1e-10 { d } else { Vector::Z };
        let fa = axis_frame(pa, axis);
        let fb = axis_frame(pb, axis);
        let joint = GenericJointBuilder::new(JointAxesMask::LOCKED_PRISMATIC_AXES)
            .local_frame1(self.pose_of(a.0).inverse() * fa)
            .local_frame2(self.pose_of(b.0).inverse() * fb)
            .build();
        self.insert_joint(ConstraintKind::Slider, a, b, joint, params)
    }

    pub fn set_slider_limits(&mut self, id: ConstraintId, min: f32, max: f32) {
        if let Some(j) = self.world.impulse_joints.get_mut(id.0, true) {
            j.data.set_limits(JointAxis::LinX, [min * INCHES_TO_METERS, max * INCHES_TO_METERS]);
        }
    }

    pub fn add_wheel_joint(&mut self, body: BodyId, wheel: BodyId, local_anchor: [f32; 3]) -> Option<ConstraintId> {
        let pa = self.pose_of(body.0);
        let pb = self.pose_of(wheel.0);
        let rel = pb.rotation.inverse() * pa.rotation;
        let mask = JointAxesMask::LIN_X | JointAxesMask::LIN_Y | JointAxesMask::ANG_Y | JointAxesMask::ANG_Z;
        let joint = GenericJointBuilder::new(mask).local_frame1(Pose::from_parts(to_m(local_anchor), Rotation::IDENTITY)).local_frame2(Pose::from_parts(Vector::ZERO, rel)).build();
        self.insert_joint(ConstraintKind::Weld, body, wheel, joint, ConstraintParams { nocollide: true, ..Default::default() })
    }

    pub fn set_wheel_joint(&mut self, id: ConstraintId, local_anchor: [f32; 3], steer_rad: f32, lock_spin: bool) {
        let Some(j) = self.world.impulse_joints.get(id.0) else { return };
        let (b1, b2) = (j.body1(), j.body2());
        let was_locked = j.data.locked_axes.contains(JointAxesMask::ANG_X);
        let frame1 = Pose::from_parts(to_m(local_anchor), Rotation::from_rotation_z(-steer_rad));
        let rebase = if lock_spin && !was_locked {
            let pa = self.pose_of(b1);
            let pb = self.pose_of(b2);
            Some(pb.rotation.inverse() * pa.rotation * frame1.rotation)
        } else {
            None
        };
        if let Some(j) = self.world.impulse_joints.get_mut(id.0, true) {
            let mut mask = JointAxesMask::LIN_X | JointAxesMask::LIN_Y | JointAxesMask::ANG_Y | JointAxesMask::ANG_Z;
            if lock_spin {
                mask |= JointAxesMask::ANG_X;
            }
            j.data.locked_axes = mask;
            j.data.local_frame1 = frame1;
            if let Some(r) = rebase {
                j.data.local_frame2 = Pose::from_parts(j.data.local_frame2.translation, r);
            }
        }
    }

    pub fn body_stress(&self, id: BodyId) -> f32 {
        let Some(b) = self.world.bodies.get(id.0) else { return 0.0 };
        let dt = self.substep_dt.max(1e-4);
        let g = self.world.gravity.length().max(1e-3);
        let mut total = 0.0f32;
        for &c in b.colliders() {
            for pair in self.world.narrow_phase.contact_pairs_with(c) {
                let Some(rigid) = pair.rigid() else { continue };
                if !rigid.has_any_active_contact() {
                    continue;
                }
                let solved = if rigid.solver_clusters.is_empty() { &rigid.manifolds } else { &rigid.solver_clusters };
                for m in solved {
                    for pt in &m.points {
                        total += pt.data.impulse.abs();
                    }
                }
            }
        }
        total / dt / g
    }

    pub fn body_contacts(&self, id: BodyId) -> Vec<BodyContact> {
        let mut out = Vec::new();
        let Some(b) = self.world.bodies.get(id.0) else { return out };
        for &c in b.colliders() {
            for pair in self.world.narrow_phase.contact_pairs_with(c) {
                let Some(rigid) = pair.rigid() else { continue };
                if !rigid.has_any_active_contact() {
                    continue;
                }
                let (Some(co1), Some(co2)) = (self.world.colliders.get(pair.collider1), self.world.colliders.get(pair.collider2)) else { continue };
                let (Some(h1), Some(h2)) = (co1.parent(), co2.parent()) else { continue };
                let flip = h1 != id.0;
                let other = if flip { h1 } else { h2 };
                let oc = if flip { co1 } else { co2 };
                let skin = co1.contact_skin() + co2.contact_skin();
                for m in &rigid.manifolds {
                    let n = if m.data.normal.length_squared() > 0.25 { m.data.normal } else { co1.rotation() * m.local_n1 };
                    let n = if flip { -n } else { n };
                    for pt in &m.points {
                        if pt.dist > 0.005 + skin {
                            continue;
                        }
                        let p = co1.position() * pt.local_p1;
                        out.push(BodyContact { other: BodyId(other), point: from_m(p), normal: [n.x, n.y, n.z], other_surface: oc.user_data as u16, depth: -(pt.dist - skin) * METERS_TO_INCHES });
                    }
                }
            }
        }
        out
    }

    pub fn remove_constraint(&mut self, id: ConstraintId) -> bool {
        self.constraints.remove(&id.0);
        self.breakable_constraints.remove(&id.0);
        self.source_welds.remove(&id.0);
        self.spring_damping.remove(&id.0);
        self.tension_springs.remove(&id.0);
        if let Some(h) = self.weld_boost.remove(&id.0) {
            if let Some(body) = self.world.bodies.get_mut(h) {
                body.set_additional_mass(0.0, true);
                if body.gravity_scale() < 1.0 {
                    body.set_gravity_scale(0.0, true);
                }
            }
        }
        let removed_joint = self.world.impulse_joints.remove(id.0, true).is_some();
        removed_joint
    }

    pub fn constraint_info(&self, id: ConstraintId) -> Option<ConstraintInfo> {
        let mut info = self.constraints.get(&id.0)?.info;
        if let Some(joint) = self.world.impulse_joints.get(id.0) {
            (info.last_force, info.last_torque) = Self::constraint_reaction(joint);
        }
        Some(info)
    }

    pub fn set_constraint_limits(&mut self, id: ConstraintId, force_limit: f32, torque_limit: f32) {
        if let Some(c) = self.constraints.get_mut(&id.0) {
            c.info.force_limit = force_limit;
            c.info.torque_limit = torque_limit;
            if force_limit > 0.0 || torque_limit > 0.0 {
                self.breakable_constraints.insert(id.0);
            } else {
                self.breakable_constraints.remove(&id.0);
            }
        }
    }

    pub fn set_constraint_enabled(&mut self, id: ConstraintId, enabled: bool) {
        if let Some(j) = self.world.impulse_joints.get_mut(id.0, true) {
            j.data.set_enabled(enabled);
        }
    }

    pub fn constraint_ids(&self) -> impl Iterator<Item = ConstraintId> + '_ {
        self.constraints.keys().copied().map(ConstraintId)
    }

    pub fn constraints_of(&self, id: BodyId) -> Vec<ConstraintId> {
        self.world.impulse_joints.attached_joints(id.0).map(|(_, _, j, _)| ConstraintId(j)).collect()
    }

    pub fn step(&mut self, dt: f32) {
        self.contacts.clear();
        self.broken.clear();
        if dt <= 0.0 {
            return;
        }
        self.update_terrain_recovery(dt);
        self.update_player_penetration();
        let idle = self.world.islands.active_bodies().next().is_none()
            && self.world.bodies.modified_handles().next().is_none()
            && !self.world.colliders.has_pending_changes()
            && !self.world.impulse_joints.has_pending_wakeups()
            && self.motion_bodies.is_empty();
        if idle {
            self.sim_time += dt;
            self.step_id = self.step_id.wrapping_add(1).max(1);
            return;
        }
        let fast = |b: &RigidBody| !b.is_sleeping() && b.linvel().length() > VEHICLE_SUBSTEP_SPEED * INCHES_TO_METERS;
        let driving = self.wheels.keys().any(|h| self.world.bodies.get(*h).is_some_and(fast));
        let jointed_speed = if driving {
            0.0
        } else {
            self.world
                .islands
                .active_bodies()
                .filter_map(|h| self.world.bodies.get(h))
                .filter(|b| b.is_dynamic() && b.additional_solver_iterations() >= JOINT_EXTRA_ITERATIONS && !b.is_sleeping())
                .map(|b| b.linvel().length())
                .fold(0.0f32, f32::max)
        };
        let joint_steps = if jointed_speed > JOINT_FAST_SPEED * INCHES_TO_METERS {
            JOINT_SUBSTEPS_FAST
        } else if jointed_speed > VEHICLE_SUBSTEP_SPEED * INCHES_TO_METERS {
            JOINT_SUBSTEPS
        } else {
            1
        };
        let base_steps = (dt / MAX_SUBSTEP).ceil().max(1.0) as usize;
        let refinements = if driving { VEHICLE_SUBSTEPS } else { joint_steps };
        let n = base_steps * refinements;
        let sub = dt / n as f32;
        let excess_source_dt = (dt / base_steps as f32 - SOURCE_PHYSICS_INTERVAL).max(0.0);
        self.world.integration_parameters.dt = sub;
        for impulse in self.source_welds.values_mut() {
            *impulse = Vector::ZERO;
        }
        self.motion_bodies.sort_by_key(|h| hidx(*h));
        self.motion_bodies.dedup();
        let mut pre_grav: Vec<(RigidBodyHandle, f32)> = Vec::new();
        {
            let g = self.world.gravity;
            let mut cands: Vec<RigidBodyHandle> = self.world.islands.active_bodies().collect();
            cands.extend(self.world.bodies.modified_handles());
            cands.sort_unstable_by_key(|h| hidx(*h));
            cands.dedup();
            for h in cands {
                if self.players.contains_key(&h) || self.wheels.contains_key(&h) || self.world.impulse_joints.attached_joints(h).next().is_some() {
                    continue;
                }
                let touching = self.world.bodies.get(h).is_some_and(|b| {
                    b.colliders().iter().any(|c| self.world.narrow_phase.contact_pairs_with(*c).any(|p| p.has_any_active_contact()))
                });
                if touching {
                    continue;
                }
                let Some(b) = self.world.bodies.get_mut(h) else { continue };
                if !b.is_dynamic() || b.is_sleeping() {
                    continue;
                }
                let s = b.gravity_scale();
                if s == 0.0 {
                    continue;
                }
                let v = b.linvel() + g * (s * dt);
                b.set_linvel(v, false);
                b.set_gravity_scale(0.0, false);
                pre_grav.push((h, s));
            }
        }
        for i in 0..n {
            self.apply_shadows(sub);
            self.apply_players(sub);
            self.pre_substep(sub);
            self.update_tension_springs();
            let hooks = Hooks { pairs: &self.nocollide, cgroup: &self.cgroup, players: &self.players, player_ignore: &self.player_ignore, player_pen: &self.player_pen, wheels: &self.wheels, slick: &self.slick, terrain_recovery: &self.terrain_recovery, world_body: self.world_body, player_overlap_dt: dt };
            self.world.physics_pipeline.step(
                self.world.gravity,
                &self.world.integration_parameters,
                &mut self.world.islands,
                &mut self.world.broad_phase,
                &mut self.world.narrow_phase,
                &mut self.world.bodies,
                &mut self.world.colliders,
                &mut self.world.impulse_joints,
                &mut self.world.multibody_joints,
                &mut self.world.soft_bodies,
                &mut self.world.ccd_solver,
                &hooks,
                &(),
            );
            self.substep_dt = sub;
            self.check_breaks((i + 1) % refinements == 0, excess_source_dt);
            self.player_pushes(sub, sub / dt);
            self.sim_time += sub;
            self.detect_impacts(sub);
            self.step_id = self.step_id.wrapping_add(1).max(1);
        }
        for (h, s) in pre_grav {
            if let Some(b) = self.world.bodies.get_mut(h) {
                b.set_gravity_scale(s, false);
            }
        }
        self.terrain_recovery.apply_impulses(&mut self.world, dt);
        for h in self.motion_bodies.drain(..) {
            if let Some(e) = self.extra.get_mut(hidx(h)) {
                e.motion_on = false;
                e.motion_lin = Vector::ZERO;
                e.motion_ang = Vector::ZERO;
            }
        }
        if self.pairs.len() > 4096 {
            let now = self.sim_time;
            self.pairs.retain(|_, s| now - s.last_time < 5.0);
        }
        self.settle_steps += 1;
        if self.settle_steps >= SETTLE_EVERY {
            self.settle_steps = 0;
            self.settle_sleep();
        }
    }

    fn settle_sleep(&mut self) {
        let max_v = SETTLE_MAX_SPEED * INCHES_TO_METERS;
        let max_d = SETTLE_MAX_MOVE * INCHES_TO_METERS;
        let mut next: HashMap<RigidBodyHandle, (Vector, Rotation, u8)> = HashMap::default();
        let mut still: HashSet<RigidBodyHandle> = HashSet::default();
        let active: Vec<RigidBodyHandle> = self.world.islands.active_bodies().collect();
        for h in active {
            let Some(b) = self.world.bodies.get(h) else { continue };
            if !b.is_dynamic() || b.is_sleeping() || b.activation().normalized_linear_threshold < 0.0 || self.shadows.contains_key(&h) {
                continue;
            }
            let p = b.translation();
            let r = *b.rotation();
            let calm = b.linvel().length() < max_v && b.angvel().length() < SETTLE_MAX_SPIN;
            let n = match self.settle.get(&h) {
                Some((p0, r0, n0)) if calm && (p - *p0).length() < max_d && r0.angle_between(r) < SETTLE_MAX_TURN => n0.saturating_add(1),
                _ => 0,
            };
            if n >= SETTLE_WINDOWS {
                still.insert(h);
            }
            next.insert(h, (p, r, n));
        }
        self.settle = next;
        if still.is_empty() {
            return;
        }
        let mut done: HashSet<RigidBodyHandle> = HashSet::default();
        let starts: Vec<RigidBodyHandle> = still.iter().copied().collect();
        for start in starts {
            if done.contains(&start) {
                continue;
            }
            let mut group = vec![start];
            let mut seen: HashSet<RigidBodyHandle> = HashSet::default();
            seen.insert(start);
            let mut ok = true;
            let mut i = 0;
            while i < group.len() {
                let h = group[i];
                i += 1;
                for (a, b, _, _) in self.world.impulse_joints.attached_joints(h) {
                    let o = if a == h { b } else { a };
                    if seen.insert(o) {
                        let Some(ob) = self.world.bodies.get(o) else { continue };
                        if !ob.is_dynamic() || ob.is_sleeping() {
                            continue;
                        }
                        if !still.contains(&o) {
                            ok = false;
                        }
                        group.push(o);
                    }
                }
            }
            for h in &group {
                done.insert(*h);
            }
            if !ok {
                continue;
            }
            for h in group {
                if let Some(b) = self.world.bodies.get_mut(h) {
                    if b.is_dynamic() {
                        b.sleep();
                    }
                }
                self.settle.remove(&h);
            }
        }
    }

    fn update_tension_springs(&mut self) {
        for &handle in &self.tension_springs {
            let Some(joint) = self.world.impulse_joints.get(handle) else { continue };
            let (Some(a), Some(b)) = (self.world.bodies.get(joint.body1()), self.world.bodies.get(joint.body2())) else { continue };
            let pa = *a.position() * joint.data.local_anchor1();
            let pb = *b.position() * joint.data.local_anchor2();
            let motor = joint.data.motors[JointAxis::LinX as usize];
            let active = (motor.stiffness != 0.0 || motor.damping != 0.0)
                && (pb - pa).length_squared() > motor.target_pos * motor.target_pos;
            if joint.data.motor_axes.contains(JointAxesMask::LIN_X) == active {
                continue;
            }
            if let Some(joint) = self.world.impulse_joints.get_mut(handle, false) {
                joint.data.motor_axes.set(JointAxesMask::LIN_X, active);
                joint.data.motors[JointAxis::LinX as usize].impulse = 0.0;
            }
        }
    }

    fn pre_substep(&mut self, dt: f32) {
        for &h in &self.motion_bodies {
            let Some(e) = self.extra.get(hidx(h)).copied() else { continue };
            if !e.motion_on {
                continue;
            }
            if let Some(b) = self.world.bodies.get_mut(h) {
                if !b.is_dynamic() || b.is_sleeping() {
                    continue;
                }
                let v = b.linvel() + e.motion_lin * dt;
                let w = b.angvel() + b.rotation() * (e.motion_ang * dt);
                b.set_linvel(v, false);
                b.set_angvel(w, false);
            }
        }
        let step = self.step_id;
        let rho = self.air_density;
        let max_lin = self.max_linear_speed * INCHES_TO_METERS;
        let max_ang = self.max_angular_speed * DEG;
        let Self { world, extra, water, surfaces, cgroup, .. } = self;
        let gz = -world.gravity.z;
        let PhysicsWorld { islands, bodies, colliders, .. } = world;
        let mut handles: Vec<RigidBodyHandle> = islands.active_bodies().collect();
        let n_active = handles.len();
        handles.extend(bodies.modified_handles().filter(|h| bodies.get(*h).is_some_and(|b| b.is_dynamic() && !b.is_sleeping())));
        if handles.len() > n_active {
            handles.sort_unstable_by_key(|h| hidx(*h));
            handles.dedup();
        }
        for h in handles {
            let Some(b) = bodies.get(h) else { continue };
            if !b.is_dynamic() {
                continue;
            }
            let i = hidx(h);
            let mut v = b.linvel();
            let mut w = b.angvel();
            let mut changed = false;
            if let Some(e) = extra.get(i) {
                if e.drag_enabled && rho > 0.0 {
                    let inv = b.rotation().inverse();
                    let mp = &b.mass_properties().local_mprops;
                    let vl = inv * v;
                    let d = e.drag_coef * ((vl.x * e.area[0]).abs() + (vl.y * e.area[1]).abs() + (vl.z * e.area[2]).abs());
                    let k = (-0.5 * d * mp.inv_mass * rho * dt).max(-1.0);
                    if k < 0.0 {
                        v += v * k;
                        changed = true;
                    }
                    let wl = inv * w;
                    let ii = mp.inv_principal_inertia;
                    let a = e.ang_drag_coef * ((wl.x * e.ang_basis[0] * ii.x).abs() + (wl.y * e.ang_basis[1] * ii.y).abs() + (wl.z * e.ang_basis[2] * ii.z).abs());
                    let ka = (-a * rho * dt).max(-1.0);
                    if ka < 0.0 {
                        w += w * ka;
                        changed = true;
                    }
                }
            }
            if !water.is_empty() && cgroup.get(&h).is_none_or(|g| *g != 10) {
                if let Some(e) = extra.get(i) {
                    if e.buoyancy > 0.0 {
                        let mut lo = Vector::splat(f32::MAX);
                        let mut hi = Vector::splat(f32::MIN);
                        for c in b.colliders().iter().take(8) {
                            if let Some(co) = colliders.get(*c) {
                                let a = co.compute_aabb();
                                lo = lo.min(a.mins);
                                hi = hi.max(a.maxs);
                            }
                        }
                        if hi.z > lo.z {
                            for (wl, wh) in water.iter() {
                                if hi.x > wl.x && lo.x < wh.x && hi.y > wl.y && lo.y < wh.y && lo.z < wh.z && hi.z > wl.z {
                                    let f = ((wh.z - lo.z) / (hi.z - lo.z)).clamp(0.0, 1.0);
                                    if f > 0.0 {
                                        let dens = surfaces.get(e.surface).density.max(1.0);
                                        v.z += WATER_DENSITY / dens * f * gz * e.buoyancy * dt;
                                        let k = (1.0 - f * WATER_LIN_DRAG * dt).max(0.0);
                                        let ka = (1.0 - f * WATER_ANG_DRAG * dt).max(0.0);
                                        v *= k;
                                        w *= ka;
                                        changed = true;
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if max_lin > 0.0 {
                let l2 = v.length_squared();
                if l2 > max_lin * max_lin {
                    v *= max_lin / l2.sqrt();
                    changed = true;
                }
            }
            if max_ang > 0.0 {
                let l2 = w.length_squared();
                if l2 > max_ang * max_ang {
                    w *= max_ang / l2.sqrt();
                    changed = true;
                }
            }
            if changed {
                if let Some(bm) = bodies.get_mut(h) {
                    bm.set_linvel(v, false);
                    bm.set_angvel(w, false);
                }
            }
            if extra.len() <= i {
                extra.resize(i + 1, BodyExtra::default());
            }
            let e = &mut extra[i];
            e.pre_lin = v;
            e.pre_ang = w;
            e.pre_stamp = step;
        }
        for h in bodies.modified_handles() {
            let Some(b) = bodies.get(h).filter(|b| b.is_dynamic() && !b.is_sleeping()) else { continue };
            let i = hidx(h);
            if extra.len() <= i {
                extra.resize(i + 1, BodyExtra::default());
            }
            let e = &mut extra[i];
            if e.pre_stamp != step {
                e.pre_lin = b.linvel();
                e.pre_ang = b.angvel();
                e.pre_stamp = step;
            }
        }
    }

    fn detect_impacts(&mut self, dt: f32) {
        let step = self.step_id;
        let now = self.sim_time;
        let min_speed = self.min_event_speed;
        let max_events = self.max_events;
        let Self { world, extra, pairs, contacts, bodies: states, .. } = self;
        let PhysicsWorld { islands, bodies, colliders, narrow_phase, .. } = world;
        let pre = |hh: RigidBodyHandle, body: &RigidBody| -> (Vector, Vector) {
            match extra.get(hidx(hh)) {
                Some(e) if e.pre_stamp == step => (e.pre_lin, e.pre_ang),
                _ if body.is_dynamic() => (Vector::ZERO, Vector::ZERO),
                _ => (body.linvel(), body.angvel()),
            }
        };
        let bound = |hh: RigidBodyHandle, body: &RigidBody| -> f32 {
            if body.is_fixed() {
                return 0.0;
            }
            let (l, a) = pre(hh, body);
            let r = extra.get(hidx(hh)).map(|e| e.radius).filter(|r| *r > 0.0).unwrap_or(100.0);
            l.length() + a.length() * r
        };
        for h in islands.active_bodies() {
            if contacts.len() >= max_events {
                return;
            }
            let Some(b) = bodies.get(h) else { continue };
            if !b.is_dynamic() {
                continue;
            }
            let hb = BodyId(h).to_bits();
            let mut speed_bound = None;
            for &c in b.colliders() {
                for pair in narrow_phase.contact_pairs_with(c) {
                    let Some(rigid) = pair.rigid() else { continue };
                    if rigid.manifolds.is_empty() {
                        continue;
                    }
                    let (Some(co1), Some(co2)) = (colliders.get(pair.collider1), colliders.get(pair.collider2)) else { continue };
                    let (Some(h1), Some(h2)) = (co1.parent(), co2.parent()) else { continue };
                    if h1 == h2 {
                        continue;
                    }
                    let other = if h1 == h { h2 } else { h1 };
                    let Some(ob) = bodies.get(other) else { continue };
                    if ob.is_dynamic() && !ob.is_sleeping() && BodyId(other).to_bits() < hb {
                        continue;
                    }
                    if *speed_bound.get_or_insert_with(|| bound(h, b)) + bound(other, ob) < min_speed {
                        continue;
                    }
                    let (Some(b1), Some(b2)) = (bodies.get(h1), bodies.get(h2)) else { continue };
                    let (l1, a1) = pre(h1, b1);
                    let (l2, a2) = pre(h2, b2);
                    let (com1, com2) = (b1.center_of_mass(), b2.center_of_mass());
                    let mut best = 0.0f32;
                    let mut best_p = Vector::ZERO;
                    let mut best_n = Vector::ZERO;
                    let mut best_rel = Vector::ZERO;
                    for m in &rigid.manifolds {
                        if m.points.is_empty() {
                            continue;
                        }
                        let mut n = m.data.normal;
                        if n.length_squared() < 0.25 {
                            n = co1.rotation() * m.local_n1;
                        }
                        for pt in &m.points {
                            let p = co1.position() * pt.local_p1;
                            let v1 = l1 + a1.cross(p - com1);
                            let v2 = l2 + a2.cross(p - com2);
                            let rel = v1 - v2;
                            let approach = rel.dot(n);
                            if approach <= best || pt.dist > approach * dt + 0.01 + co1.contact_skin() + co2.contact_skin() {
                                continue;
                            }
                            best = approach;
                            best_p = p;
                            best_n = n;
                            best_rel = rel;
                        }
                    }
                    if best < min_speed {
                        continue;
                    }
                    let key = pair_key(h1, h2);
                    let st = pairs.entry(key).or_insert(PairState { last_time: now - 1.0, last_step: step.wrapping_sub(2) });
                    let fresh = st.last_step != step && st.last_step.wrapping_add(1) != step;
                    st.last_step = step;
                    if !fresh {
                        continue;
                    }
                    let delta = (now - st.last_time).clamp(0.0, 1.0);
                    st.last_time = now;
                    let ua = states.get(&h1).map(|s| s.user_data).unwrap_or(b1.user_data as u32);
                    let ub = states.get(&h2).map(|s| s.user_data).unwrap_or(b2.user_data as u32);
                    let local_deg = |body: &RigidBody, w: Vector| deg3(body.rotation().inverse() * w);
                    contacts.push(ContactEvent {
                        a: BodyId(h1),
                        b: BodyId(h2),
                        user_a: ua,
                        user_b: ub,
                        speed: best * METERS_TO_INCHES,
                        pos: from_m(best_p),
                        normal: [best_n.x, best_n.y, best_n.z],
                        surface_a: co1.user_data as u16,
                        surface_b: co2.user_data as u16,
                        delta_time: delta,
                        pre_vel_a: from_m(l1),
                        pre_vel_b: from_m(l2),
                        pre_angvel_a: local_deg(b1, a1),
                        pre_angvel_b: local_deg(b2, a2),
                        post_vel_a: from_m(b1.linvel()),
                        post_vel_b: from_m(b2.linvel()),
                        contact_speed: from_m(best_rel),
                        pos_a: from_m(b1.translation()),
                        pos_b: from_m(b2.translation()),
                    });
                    if contacts.len() >= max_events {
                        return;
                    }
                }
            }
        }
    }

    fn constraint_reaction(joint: &ImpulseJoint) -> (f32, f32) {
        if joint.solver_substep_dt <= 0.0 {
            return (0.0, 0.0);
        }
        let inv_dt = joint.solver_substep_dt.recip();
        let i = joint.impulses;
        let mut linear = Vector::new(i[0], i[1], i[2]).length();
        let mut angular = Vector::new(i[3], i[4], i[5]).length();
        for (axis, limit) in joint.data.limits.iter().enumerate() {
            if axis < 3 {
                linear = linear.max(limit.impulse.abs());
            } else {
                angular = angular.max(limit.impulse.abs());
            }
        }
        (
            linear * inv_dt * METERS_TO_INCHES,
            angular * inv_dt * METERS_TO_INCHES * METERS_TO_INCHES,
        )
    }

    fn check_breaks(&mut self, end_of_source_step: bool, excess_source_dt: f32) {
        let first = self.broken.len();
        for &handle in &self.breakable_constraints {
            let info = self.constraints[&handle].info;
            let Some(joint) = self.world.impulse_joints.get(handle) else { continue };
            if !joint.data.is_enabled() {
                continue;
            }
            let (force, torque) = Self::constraint_reaction(joint);
            let source_impulse = self.source_welds.get_mut(&handle).filter(|_| info.force_limit > 0.0);
            let exceeded = if let Some(impulse) = source_impulse {
                if let Some(sum) = joint.solver_impulse_sum {
                    *impulse += Vector::new(sum[0], sum[1], sum[2]);
                }
                if end_of_source_step {
                    let mut reaction = std::mem::replace(impulse, Vector::ZERO);
                    if excess_source_dt > 0.0 && joint.solver_substep_dt > 0.0 {
                        let i = joint.impulses;
                        reaction -= Vector::new(i[0], i[1], i[2]) * (excess_source_dt / joint.solver_substep_dt);
                    }
                    let inverse_mass = |body: BodyId| self.world.bodies.get(body.0)
                        .filter(|b| b.is_dynamic())
                        .map_or(0.0, |b| b.mass().recip());
                    let inverse_reduced_mass = inverse_mass(info.a) + inverse_mass(info.b);
                    let limit = info.force_limit * POUNDS_TO_KILOGRAMS * INCHES_TO_METERS;
                    reaction.length_squared() * inverse_reduced_mass > limit * limit
                } else {
                    false
                }
            } else {
                info.force_limit > 0.0 && force > info.force_limit
            };
            if exceeded || (info.torque_limit > 0.0 && torque > info.torque_limit) {
                self.broken.push(BrokenConstraint {
                    id: ConstraintId(handle),
                    kind: info.kind,
                    a: info.a,
                    b: info.b,
                    user_data: info.user_data,
                    force,
                    torque,
                });
            }
        }
        for index in first..self.broken.len() {
            self.remove_constraint(self.broken[index].id);
        }
    }

    pub fn contacts_started(&self) -> &[ContactEvent] {
        &self.contacts
    }

    pub fn broken_constraints(&self) -> &[BrokenConstraint] {
        &self.broken
    }

    pub fn raycast(&self, start: [f32; 3], end: [f32; 3], ignore: &[BodyId]) -> Option<RayHit> {
        self.raycast_filtered(start, end, &|id, _| !ignore.contains(&id))
    }

    pub fn raycast_filtered(&self, start: [f32; 3], end: [f32; 3], filter: &dyn Fn(BodyId, u32) -> bool) -> Option<RayHit> {
        let s = to_m(start);
        let d = to_m(end) - s;
        let len = d.length();
        if len < 1e-9 {
            return None;
        }
        let pred = |_: ColliderHandle, co: &Collider| match co.parent() {
            Some(p) => filter(BodyId(p), self.bodies.get(&p).map(|st| st.user_data).unwrap_or(0)),
            None => true,
        };
        let qf = QueryFilter::default().predicate(&pred);
        let ray = Ray::new(s, d / len);
        let (c, hit) = self.world.cast_ray_and_get_normal(&ray, len, true, qf)?;
        let co = self.world.colliders.get(c)?;
        let p = co.parent()?;
        Some(RayHit {
            body: BodyId(p),
            user_data: self.bodies.get(&p).map(|st| st.user_data).unwrap_or(0),
            is_world: p == self.world_body,
            fraction: hit.time_of_impact / len,
            pos: from_m(ray.point_at(hit.time_of_impact)),
            normal: [hit.normal.x, hit.normal.y, hit.normal.z],
        })
    }

    pub fn bodies_in_box(&self, mins: [f32; 3], maxs: [f32; 3]) -> Vec<BodyId> {
        let aabb = rapier3d::parry::bounding_volume::Aabb::new(to_m(mins), to_m(maxs));
        let mut out: Vec<BodyId> = self
            .world
            .query_pipeline()
            .intersect_aabb_conservative(aabb)
            .filter_map(|(_, co)| co.parent())
            .filter(|p| *p != self.world_body)
            .map(BodyId)
            .collect();
        out.sort_by_key(|b| b.to_bits());
        out.dedup();
        out
    }

    pub fn raw(&self) -> &PhysicsWorld {
        &self.world
    }

    pub fn raw_mut(&mut self) -> &mut PhysicsWorld {
        &mut self.world
    }
}

fn fix_tjunctions(v: &mut Vec<[f32; 3]>, idx: &[[u32; 3]], tex: &[i32]) -> (Vec<[u32; 3]>, Vec<i32>) {
    const CELL: f32 = 64.0;
    const EPS: f32 = 0.05;
    let key = |p: [f32; 3]| [(p[0] as f64 * 64.0).round() as i64, (p[1] as f64 * 64.0).round() as i64, (p[2] as f64 * 64.0).round() as i64];
    let mut canon: HashMap<[i64; 3], u32> = HashMap::default();
    let mut remap = vec![0u32; v.len()];
    for (k, p) in v.iter().enumerate() {
        remap[k] = *canon.entry(key(*p)).or_insert(k as u32);
    }
    let cell_of = |p: [f32; 3]| [(p[0] / CELL).floor() as i32, (p[1] / CELL).floor() as i32, (p[2] / CELL).floor() as i32];
    let mut grid: HashMap<[i32; 3], Vec<u32>> = HashMap::default();
    for &c in canon.values() {
        grid.entry(cell_of(v[c as usize])).or_default().push(c);
    }
    let mut out_i = Vec::with_capacity(idx.len());
    let mut out_t = Vec::with_capacity(idx.len());
    for (k, tri) in idx.iter().enumerate() {
        let t = [remap[tri[0] as usize], remap[tri[1] as usize], remap[tri[2] as usize]];
        let tx = tex.get(k).copied().unwrap_or(-1);
        let mut poly: Vec<u32> = Vec::with_capacity(6);
        let mut extra = false;
        for e in 0..3 {
            let a = t[e];
            let b = t[(e + 1) % 3];
            poly.push(a);
            let pa = v[a as usize];
            let pb = v[b as usize];
            let d = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
            let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if l2 < 1e-6 {
                continue;
            }
            let lo = cell_of([pa[0].min(pb[0]) - EPS, pa[1].min(pb[1]) - EPS, pa[2].min(pb[2]) - EPS]);
            let hi = cell_of([pa[0].max(pb[0]) + EPS, pa[1].max(pb[1]) + EPS, pa[2].max(pb[2]) + EPS]);
            if (hi[0] - lo[0] + 1) as i64 * (hi[1] - lo[1] + 1) as i64 * (hi[2] - lo[2] + 1) as i64 > 4096 {
                continue;
            }
            let mut on: Vec<(f32, u32)> = Vec::new();
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        let Some(list) = grid.get(&[x, y, z]) else { continue };
                        for &c in list {
                            if c == a || c == b || t.contains(&c) {
                                continue;
                            }
                            let p = v[c as usize];
                            let w = [p[0] - pa[0], p[1] - pa[1], p[2] - pa[2]];
                            let s = (w[0] * d[0] + w[1] * d[1] + w[2] * d[2]) / l2;
                            if s <= 1e-4 || s >= 1.0 - 1e-4 {
                                continue;
                            }
                            let q = [w[0] - d[0] * s, w[1] - d[1] * s, w[2] - d[2] * s];
                            if q[0] * q[0] + q[1] * q[1] + q[2] * q[2] < EPS * EPS {
                                on.push((s, c));
                            }
                        }
                    }
                }
            }
            if !on.is_empty() {
                on.sort_by(|x, y| x.0.total_cmp(&y.0));
                on.dedup_by_key(|x| x.1);
                poly.extend(on.iter().map(|x| x.1));
                extra = true;
            }
        }
        if !extra {
            out_i.push(t);
            out_t.push(tx);
            continue;
        }
        let n = poly.len() as f32;
        let mut cen = [0.0f32; 3];
        for &c in &poly {
            let p = v[c as usize];
            cen[0] += p[0] / n;
            cen[1] += p[1] / n;
            cen[2] += p[2] / n;
        }
        let ci = v.len() as u32;
        v.push(cen);
        for j in 0..poly.len() {
            out_i.push([ci, poly[j], poly[(j + 1) % poly.len()]]);
            out_t.push(tx);
        }
    }
    (out_i, out_t)
}

fn mesh_shape(v: &[[f32; 3]], i: Vec<[u32; 3]>, flags: TriMeshFlags) -> Option<SharedShape> {
    if i.is_empty() {
        return None;
    }
    SharedShape::trimesh_with_flags(v.iter().map(|p| to_m(*p)).collect(), i, flags).ok()
}

fn prop_restitution(motion: MotionType, motion_enabled: bool) -> CoefficientCombineRule {
    match (motion, motion_enabled) {
        (MotionType::Dynamic, true) => CoefficientCombineRule::MatchedGeometricMean,
        (MotionType::Dynamic, false) => CoefficientCombineRule::Zero,
        _ => CoefficientCombineRule::Multiply,
    }
}

fn set_rope(joint: &mut GenericJoint, len: f32, rigid: bool) {
    joint.set_limits(JointAxis::LinX, [if rigid { len } else { 0.0 }, len]);
}

fn hidx(h: RigidBodyHandle) -> usize {
    h.into_raw_parts().0 as usize
}

fn pair_key(a: RigidBodyHandle, b: RigidBodyHandle) -> (u64, u64) {
    let (x, y) = (BodyId(a).to_bits(), BodyId(b).to_bits());
    if x <= y {
        (x, y)
    } else {
        (y, x)
    }
}

fn limit_inertia(i: Vector, limit: f32) -> Vector {
    if limit <= 0.0 {
        return i;
    }
    let m = i.x.max(i.y).max(i.z) * limit;
    Vector::new(i.x.max(m), i.y.max(m), i.z.max(m))
}

fn build_mass_props(s: &SharedShape, mass: f32, unit_inertia: Option<[f32; 3]>, mass_center: Option<[f32; 3]>, scale: f32, limit: f32) -> MassProperties {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let shape_mp = s.mass_properties(1.0);
    let com = mass_center.map(to_m).unwrap_or(shape_mp.local_com);
    match unit_inertia {
        Some(ui) if ui.iter().all(|v| *v > 0.0) => {
            let i = limit_inertia(Vector::new(ui[0], ui[1], ui[2]) * (mass * scale), limit);
            MassProperties::new(com, mass, i)
        }
        _ => {
            let k = if shape_mp.mass() > 0.0 { mass / shape_mp.mass() } else { mass };
            let i = limit_inertia(shape_mp.principal_inertia() * (k * scale), limit);
            MassProperties::with_principal_inertia_frame(com, mass, i, shape_mp.principal_inertia_local_frame)
        }
    }
}

fn ang_drag_integral(l: f32, w: f32, h: f32) -> f32 {
    let w2 = w * w;
    (1.0 / 3.0) * w2 * l * l * l + 0.5 * w2 * w2 * l + l * w2 * h * h
}

fn drag_from_extents(d: Vector, ortho: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let area = [ortho[0] * d.y * d.z, ortho[2] * d.x * d.z, ortho[1] * d.x * d.y];
    let h = d * 0.5;
    let ang = [
        ang_drag_integral(h.x, h.z, h.y) * ortho[2] + ang_drag_integral(h.x, h.y, h.z) * ortho[1],
        ang_drag_integral(h.y, h.z, h.x) * ortho[0] + ang_drag_integral(h.y, h.x, h.z) * ortho[1],
        ang_drag_integral(h.z, h.y, h.x) * ortho[0] + ang_drag_integral(h.z, h.x, h.y) * ortho[2],
    ];
    (area, ang)
}

fn drag_basis(s: &dyn Shape, ortho: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let a = s.compute_local_aabb();
    drag_from_extents(a.maxs - a.mins, ortho)
}

fn compound_drag_basis(colliders: &ColliderSet, b: &RigidBody) -> ([f32; 3], [f32; 3]) {
    let mut out: Option<(Vector, Vector)> = None;
    for c in b.colliders() {
        let Some(co) = colliders.get(*c) else { continue };
        let a = co.shape().compute_aabb(co.position_wrt_parent().unwrap_or(&Pose::IDENTITY));
        out = Some(match out {
            None => (a.mins, a.maxs),
            Some((mn, mx)) => (mn.min(a.mins), mx.max(a.maxs)),
        });
    }
    match out {
        Some((mn, mx)) => drag_from_extents(mx - mn, [1.0; 3]),
        None => ([0.0; 3], [0.0; 3]),
    }
}

const RECOVERY_CELL: f32 = 512.0 * INCHES_TO_METERS;

fn recovery_cell(p: Vector) -> (i32, i32, i32) {
    ((p.x / RECOVERY_CELL).floor() as i32, (p.y / RECOVERY_CELL).floor() as i32, (p.z / RECOVERY_CELL).floor() as i32)
}

impl PhysWorld {
    pub(crate) fn recovery_hulls_near(&self, bounds: &Aabb) -> Vec<u32> {
        let (lo, hi) = (recovery_cell(bounds.mins), recovery_cell(bounds.maxs));
        let mut out: Vec<u32> = self.recovery_grid.get(&(i32::MIN, 0, 0)).cloned().unwrap_or_default();
        let span = (hi.0 - lo.0 + 1) as i64 * (hi.1 - lo.1 + 1) as i64 * (hi.2 - lo.2 + 1) as i64;
        if span > 512 {
            return (0..self.recovery_hulls.len() as u32).collect();
        }
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    if let Some(v) = self.recovery_grid.get(&(x, y, z)) {
                        out.extend_from_slice(v);
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out.retain(|&i| self.recovery_hulls[i as usize].0.intersects(bounds));
        out
    }
}

fn ordered(a: RigidBodyHandle, b: RigidBodyHandle) -> (RigidBodyHandle, RigidBodyHandle) {
    let (ka, kb) = (BodyId(a).to_bits(), BodyId(b).to_bits());
    if ka <= kb {
        (a, b)
    } else {
        (b, a)
    }
}

fn from_m(v: Vector) -> [f32; 3] {
    [v.x * METERS_TO_INCHES, v.y * METERS_TO_INCHES, v.z * METERS_TO_INCHES]
}

fn deg3(v: Vector) -> [f32; 3] {
    [v.x / DEG, v.y / DEG, v.z / DEG]
}

fn rad3(v: [f32; 3]) -> Vector {
    Vector::new(v[0] * DEG, v[1] * DEG, v[2] * DEG)
}

pub fn angles_to_quat(ang: [f32; 3]) -> Rotation {
    Rotation::from_euler(EulerRot::ZYX, ang[1] * DEG, ang[0] * DEG, ang[2] * DEG)
}

pub fn quat_to_angles(q: Rotation) -> [f32; 3] {
    let (yaw, pitch, roll) = q.to_euler(EulerRot::ZYX);
    [pitch / DEG, yaw / DEG, roll / DEG]
}

fn make_pose(pos: [f32; 3], ang: [f32; 3]) -> Pose {
    Pose::from_parts(to_m(pos), angles_to_quat(ang))
}

fn axis_frame(origin: Vector, axis: Vector) -> Pose {
    let a = axis.normalize_or(Vector::Z);
    Pose::from_parts(origin, Rotation::from_rotation_arc(Vector::X, a))
}

mod player;
mod ragdoll;
mod sat;
pub use player::{BodyHull, PlayerCtl};
pub use ragdoll::{BodyHit, RagdollJoint};
