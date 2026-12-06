use crate::kv::{parse_kv, KvBlock};
use crate::world::{BodyId, BodyParams, ConstraintId, MotionType, PhysWorld};
use crate::shape::CollisionShape;
use crate::{INCHES_TO_METERS, METERS_TO_INCHES};
use rapier3d::prelude::{MassProperties, RigidBodyHandle};
use std::sync::atomic::{AtomicBool, Ordering};

static SMOOTH: AtomicBool = AtomicBool::new(true);

pub fn set_smooth(on: bool) {
    SMOOTH.store(on, Ordering::Relaxed);
}

pub fn smooth() -> bool {
    SMOOTH.load(Ordering::Relaxed)
}

const SMOOTH_THROTTLE_UP: f32 = 4.0;
const SMOOTH_WHEEL_RATE_SLOW: f32 = 160.0;
const SMOOTH_WHEEL_RATE_FAST: f32 = 50.0;
const SMOOTH_WHEEL_RATE_MPH: f32 = 45.0;
const SMOOTH_HIGHSPEED_CUT: f32 = 0.3;
const SMOOTH_THROTTLE_DOWN: f32 = 8.0;

fn smoothstep(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub mod airboat;
pub mod car;

pub const MPH_TO_IPS: f32 = 0.44707 * METERS_TO_INCHES;
pub const IPS_TO_MPH: f32 = INCHES_TO_METERS * 2.236_786_1;
pub const VEHICLE_MAX_AXLE_COUNT: usize = 4;
pub const VEHICLE_MAX_GEAR_COUNT: usize = 6;
const ENGINE_TORQUE_K: f32 = 44700.0;
const INV_TWO_PI: f32 = 0.159_154_94;

#[derive(Debug, Clone, Default)]
pub struct WheelParams {
    pub radius: f32,
    pub mass: f32,
    pub inertia: f32,
    pub damping: f32,
    pub rot_damping: f32,
    pub friction_scale: f32,
    pub material: String,
    pub brake_material: String,
    pub skid_material: String,
    pub material_index: i32,
    pub brake_material_index: i32,
    pub skid_material_index: i32,
    pub spring_additional_length: f32,
}

#[derive(Debug, Clone, Default)]
pub struct SuspensionParams {
    pub spring_constant: f32,
    pub spring_damping: f32,
    pub stabilizer_constant: f32,
    pub spring_damping_compression: f32,
    pub max_body_force: f32,
}

#[derive(Debug, Clone, Default)]
pub struct AxleParams {
    pub offset: [f32; 3],
    pub wheel_offset: [f32; 3],
    pub raytrace_center_offset: [f32; 3],
    pub raytrace_offset: [f32; 3],
    pub wheel: WheelParams,
    pub suspension: SuspensionParams,
    pub torque_factor: f32,
    pub brake_factor: f32,
}

#[derive(Debug, Clone, Default)]
pub struct BodyParamsV {
    pub mass_center_override: [f32; 3],
    pub mass_override: f32,
    pub add_gravity: f32,
    pub tilt_force: f32,
    pub tilt_force_height: f32,
    pub counter_torque_factor: f32,
    pub keep_upright_torque: f32,
    pub max_angular_velocity: f32,
}

#[derive(Debug, Clone, Default)]
pub struct EngineParams {
    pub horsepower: f32,
    pub max_speed: f32,
    pub max_rev_speed: f32,
    pub max_rpm: f32,
    pub axle_ratio: f32,
    pub throttle_time: f32,
    pub gears: Vec<f32>,
    pub shift_up_rpm: f32,
    pub shift_down_rpm: f32,
    pub boost_force: f32,
    pub boost_duration: f32,
    pub boost_delay: f32,
    pub boost_max_speed: f32,
    pub autobrake_speed_gain: f32,
    pub autobrake_speed_factor: f32,
    pub torque_boost: bool,
    pub auto_transmission: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SteeringParams {
    pub degrees_slow: f32,
    pub degrees_fast: f32,
    pub degrees_boost: f32,
    pub steering_rate_slow: f32,
    pub steering_rate_fast: f32,
    pub steering_rest_rate_slow: f32,
    pub steering_rest_rate_fast: f32,
    pub speed_slow: f32,
    pub speed_fast: f32,
    pub turn_throttle_reduce_slow: f32,
    pub turn_throttle_reduce_fast: f32,
    pub brake_steering_rate_factor: f32,
    pub throttle_steering_rest_rate_factor: f32,
    pub power_slide_accel: f32,
    pub boost_steering_rest_rate_factor: f32,
    pub boost_steering_rate_factor: f32,
    pub steering_exponent: f32,
    pub skid_allowed: bool,
    pub dust_cloud: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VehicleParams {
    pub wheels_per_axle: i32,
    pub axles: Vec<AxleParams>,
    pub body: BodyParamsV,
    pub engine: EngineParams,
    pub steering: SteeringParams,
}

impl VehicleParams {
    pub fn gear_ratio(&self, g: i32) -> f32 {
        if g < 0 {
            return 0.0;
        }
        self.engine.gears.get(g as usize).copied().unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct SoundGear {
    pub max_speed: f32,
    pub speed_approach_factor: f32,
    pub extra: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct SoundState {
    pub name: String,
    pub sound: String,
    pub min_time: f32,
}

#[derive(Debug, Clone, Default)]
pub struct CrashSound {
    pub min_speed: f32,
    pub min_speed_change: f32,
    pub sound: String,
    pub gear_limit: i32,
}

#[derive(Debug, Clone, Default)]
pub struct VehicleSounds {
    pub gears: Vec<SoundGear>,
    pub states: Vec<SoundState>,
    pub crash: Vec<CrashSound>,
    pub other: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct VehicleScript {
    pub params: VehicleParams,
    pub sounds: VehicleSounds,
}

pub fn atof(s: &str) -> f32 {
    let t = s.trim_start();
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            i = j;
        }
    }
    t[..i].parse::<f32>().unwrap_or(0.0)
}

fn atoi(s: &str) -> i32 {
    atof(s) as i32
}

fn vec3(s: &str) -> [f32; 3] {
    let mut it = s.split_whitespace().map(atof);
    [it.next().unwrap_or(0.0), it.next().unwrap_or(0.0), it.next().unwrap_or(0.0)]
}

fn parse_engine(b: &KvBlock, e: &mut EngineParams) {
    for (k, v) in &b.pairs {
        match k.to_ascii_lowercase().as_str() {
            "gear" => {
                if e.gears.len() < VEHICLE_MAX_GEAR_COUNT {
                    e.gears.push(atof(v))
                }
            }
            "horsepower" => e.horsepower = atof(v),
            "maxspeed" => e.max_speed = atof(v),
            "maxreversespeed" => e.max_rev_speed = atof(v),
            "axleratio" => e.axle_ratio = atof(v),
            "maxrpm" => e.max_rpm = atof(v),
            "throttletime" => e.throttle_time = atof(v),
            "autotransmission" => e.auto_transmission = atoi(v) != 0,
            "shiftuprpm" => e.shift_up_rpm = atof(v),
            "shiftdownrpm" => e.shift_down_rpm = atof(v),
            "autobrakespeedgain" => e.autobrake_speed_gain = atof(v),
            "autobrakespeedfactor" => e.autobrake_speed_factor = atof(v),
            _ => {}
        }
    }
    for c in &b.children {
        if c.name.eq_ignore_ascii_case("boost") {
            for (k, v) in &c.pairs {
                match k.to_ascii_lowercase().as_str() {
                    "force" => e.boost_force = atof(v),
                    "duration" => e.boost_duration = atof(v),
                    "delay" => e.boost_delay = atof(v),
                    "maxspeed" => e.boost_max_speed = atof(v),
                    "torqueboost" => e.torque_boost = atoi(v) != 0,
                    _ => {}
                }
            }
        }
    }
}

fn parse_steering(b: &KvBlock, s: &mut SteeringParams) {
    s.degrees_slow = 50.0;
    s.degrees_fast = 18.0;
    s.degrees_boost = 10.0;
    s.steering_exponent = 1.4;
    for (k, v) in &b.pairs {
        match k.to_ascii_lowercase().as_str() {
            "degreesslow" => s.degrees_slow = atof(v),
            "degreesfast" => s.degrees_fast = atof(v),
            "degreesboost" => s.degrees_boost = atof(v),
            "fastcarspeed" => s.speed_fast = atof(v),
            "slowcarspeed" => s.speed_slow = atof(v),
            "slowsteeringrate" => s.steering_rate_slow = atof(v),
            "faststeeringrate" => s.steering_rate_fast = atof(v),
            "steeringrestrateslow" => s.steering_rest_rate_slow = atof(v),
            "steeringrestratefast" => s.steering_rest_rate_fast = atof(v),
            "throttlesteeringrestratefactor" => s.throttle_steering_rest_rate_factor = atof(v),
            "booststeeringrestratefactor" => s.boost_steering_rest_rate_factor = atof(v),
            "booststeeringratefactor" => s.boost_steering_rate_factor = atof(v),
            "steeringexponent" => s.steering_exponent = atof(v),
            "turnthrottlereduceslow" => s.turn_throttle_reduce_slow = atof(v),
            "turnthrottlereducefast" => s.turn_throttle_reduce_fast = atof(v),
            "brakesteeringratefactor" => s.brake_steering_rate_factor = atof(v),
            "powerslideaccel" => s.power_slide_accel = atof(v),
            "skidallowed" => s.skid_allowed = atoi(v) != 0,
            "dustcloud" => s.dust_cloud = atoi(v) != 0,
            _ => {}
        }
    }
}

fn parse_axle(b: &KvBlock) -> AxleParams {
    let mut a = AxleParams::default();
    for c in &b.children {
        let n = c.name.to_ascii_lowercase();
        if n == "wheel" {
            for (k, v) in &c.pairs {
                match k.to_ascii_lowercase().as_str() {
                    "radius" => a.wheel.radius = atof(v),
                    "mass" => a.wheel.mass = atof(v),
                    "inertia" => a.wheel.inertia = atof(v),
                    "damping" => a.wheel.damping = atof(v),
                    "rotdamping" => a.wheel.rot_damping = atof(v),
                    "frictionscale" => a.wheel.friction_scale = atof(v),
                    "material" => a.wheel.material = v.trim().to_string(),
                    "skidmaterial" => a.wheel.skid_material = v.trim().to_string(),
                    "brakematerial" => a.wheel.brake_material = v.trim().to_string(),
                    _ => {}
                }
            }
        } else if n == "suspension" {
            for (k, v) in &c.pairs {
                match k.to_ascii_lowercase().as_str() {
                    "springconstant" => a.suspension.spring_constant = atof(v),
                    "springdamping" => a.suspension.spring_damping = atof(v),
                    "stabilizerconstant" => a.suspension.stabilizer_constant = atof(v),
                    "springdampingcompression" => a.suspension.spring_damping_compression = atof(v),
                    "maxbodyforce" => a.suspension.max_body_force = atof(v),
                    _ => {}
                }
            }
        }
    }
    for (k, v) in &b.pairs {
        match k.to_ascii_lowercase().as_str() {
            "offset" => a.offset = vec3(v),
            "wheeloffset" => a.wheel_offset = vec3(v),
            "torquefactor" => a.torque_factor = atof(v),
            "brakefactor" => a.brake_factor = atof(v),
            _ => {}
        }
    }
    a
}

fn parse_sounds(b: &KvBlock) -> VehicleSounds {
    let mut s = VehicleSounds::default();
    let f = |c: &KvBlock, k: &str, d: f32| c.get(k).map(atof).unwrap_or(d);
    for c in &b.children {
        match c.name.to_ascii_lowercase().as_str() {
            "gear" => s.gears.push(SoundGear {
                max_speed: f(c, "max_speed", 0.0),
                speed_approach_factor: f(c, "speed_approach_factor", 0.0),
                extra: c.pairs.iter().filter(|(k, _)| !k.eq_ignore_ascii_case("max_speed") && !k.eq_ignore_ascii_case("speed_approach_factor")).cloned().collect(),
            }),
            "state" => s.states.push(SoundState { name: c.get("name").unwrap_or("").to_string(), sound: c.get("sound").unwrap_or("").to_string(), min_time: f(c, "min_time", 0.0) }),
            "crashsound" => s.crash.push(CrashSound {
                min_speed: f(c, "min_speed", 0.0),
                min_speed_change: f(c, "min_speed_change", 0.0),
                sound: c.get("sound").unwrap_or("").to_string(),
                gear_limit: c.get("gear_limit").map(atoi).unwrap_or(-1),
            }),
            _ => {}
        }
    }
    s.other = b.pairs.clone();
    s
}

pub fn parse_vehicle_script(src: &str) -> Option<VehicleScript> {
    let blocks = parse_kv(src);
    let v = blocks.iter().find(|b| b.name.eq_ignore_ascii_case("vehicle"))?;
    let mut p = VehicleParams::default();
    for (k, val) in &v.pairs {
        if k.eq_ignore_ascii_case("wheelsperaxle") {
            p.wheels_per_axle = atoi(val);
        }
    }
    for c in &v.children {
        match c.name.to_ascii_lowercase().as_str() {
            "axle" => {
                if p.axles.len() < VEHICLE_MAX_AXLE_COUNT {
                    p.axles.push(parse_axle(c))
                }
            }
            "body" => {
                for (k, val) in &c.pairs {
                    match k.to_ascii_lowercase().as_str() {
                        "masscenteroverride" => p.body.mass_center_override = vec3(val),
                        "massoverride" => p.body.mass_override = atof(val),
                        "addgravity" => p.body.add_gravity = atof(val),
                        "maxangularvelocity" => p.body.max_angular_velocity = atof(val),
                        "tiltforce" => p.body.tilt_force = atof(val),
                        "tiltforceheight" => p.body.tilt_force_height = atof(val),
                        "countertorquefactor" => p.body.counter_torque_factor = atof(val),
                        "keepuprighttorque" => p.body.keep_upright_torque = atof(val),
                        _ => {}
                    }
                }
            }
            "engine" => parse_engine(c, &mut p.engine),
            "steering" => parse_steering(c, &mut p.steering),
            _ => {}
        }
    }
    let sounds = blocks.iter().find(|b| b.name.eq_ignore_ascii_case("vehicle_sounds")).map(parse_sounds).unwrap_or_default();
    Some(VehicleScript { params: p, sounds })
}

pub fn convert_params(p: &mut VehicleParams) {
    p.engine.max_speed *= MPH_TO_IPS;
    p.engine.max_rev_speed *= MPH_TO_IPS;
    p.engine.boost_max_speed *= MPH_TO_IPS;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct VehicleControls {
    pub throttle: f32,
    pub steering: f32,
    pub brake: f32,
    pub boost: f32,
    pub handbrake: bool,
    pub handbrake_left: bool,
    pub handbrake_right: bool,
    pub brakepedal: bool,
    pub has_brake_pedal: bool,
    pub analog_steering: bool,
}

#[derive(Debug, Clone, Default)]
pub struct OperatingParams {
    pub speed: f32,
    pub engine_rpm: f32,
    pub gear: i32,
    pub boost_delay: f32,
    pub boost_time_left: i32,
    pub skid_speed: f32,
    pub skid_material: i32,
    pub steering_angle: f32,
    pub wheels_not_in_contact: i32,
    pub wheels_in_contact: i32,
    pub is_torque_boosting: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VehicleType {
    CarWheels,
    CarRaycast,
    JetskiRaycast,
    AirboatRaycast,
}

impl VehicleType {
    pub fn bits(self) -> i32 {
        match self {
            VehicleType::CarWheels => 1,
            VehicleType::CarRaycast => 2,
            VehicleType::JetskiRaycast => 4,
            VehicleType::AirboatRaycast => 8,
        }
    }
}

pub fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
pub fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = len(a);
    if l > 1e-10 {
        mul(a, 1.0 / l)
    } else {
        a
    }
}

pub fn angle_basis(a: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (sp, cp) = a[0].to_radians().sin_cos();
    let (sy, cy) = a[1].to_radians().sin_cos();
    let (sr, cr) = a[2].to_radians().sin_cos();
    let fwd = [cp * cy, cp * sy, -sp];
    let right = [-sr * sp * cy + cr * sy, -sr * sp * sy - cr * cy, -sr * cp];
    let up = [cr * sp * cy + sr * sy, cr * sp * sy - sr * cy, cr * cp];
    (fwd, right, up)
}

pub fn local_to_world(p: [f32; 3], origin: [f32; 3], ang: [f32; 3]) -> [f32; 3] {
    let (f, r, u) = angle_basis(ang);
    add(origin, add(add(mul(f, p[0]), mul(r, -p[1])), mul(u, p[2])))
}

pub fn world_to_local(p: [f32; 3], origin: [f32; 3], ang: [f32; 3]) -> [f32; 3] {
    let d = sub(p, origin);
    let (f, r, u) = angle_basis(ang);
    [dot(f, d), -dot(r, d), dot(u, d)]
}

pub fn local_dir_to_world(d: [f32; 3], ang: [f32; 3]) -> [f32; 3] {
    let (f, r, u) = angle_basis(ang);
    add(add(mul(f, d[0]), mul(r, -d[1])), mul(u, d[2]))
}

pub fn handle_of(b: BodyId) -> RigidBodyHandle {
    let bits = b.to_bits();
    RigidBodyHandle::from_raw_parts(bits as u32, (bits >> 32) as u32)
}

pub fn set_body_mass_properties(w: &mut PhysWorld, body: BodyId, mass: f32, local_com: Option<[f32; 3]>) {
    if mass > 0.0 {
        w.set_mass(body, mass);
    }
    let Some(com) = local_com else { return };
    let h = handle_of(body);
    let raw = w.raw_mut();
    let Some(rb) = raw.bodies.get(h) else { return };
    let cur = rb.mass_properties().local_mprops;
    let m = if cur.inv_mass > 0.0 { 1.0 / cur.inv_mass } else { mass.max(1.0) };
    let colliders: Vec<_> = rb.colliders().to_vec();
    for c in colliders {
        if let Some(co) = raw.colliders.get_mut(c) {
            co.set_density(0.0);
        }
    }
    let mp = MassProperties::with_principal_inertia_frame(
        rapier3d::math::Vector::new(com[0] * INCHES_TO_METERS, com[1] * INCHES_TO_METERS, com[2] * INCHES_TO_METERS),
        m,
        cur.principal_inertia(),
        cur.principal_inertia_local_frame,
    );
    let raw = w.raw_mut();
    let (bodies, colliders) = (&mut raw.bodies, &raw.colliders);
    if let Some(rb) = bodies.get_mut(h) {
        rb.set_additional_mass_properties(mp, true);
        rb.recompute_mass_properties_from_colliders(colliders);
    }
}

fn remap_clamped(v: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    if a == b {
        return if v >= b { d } else { c };
    }
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    c + (d - c) * t
}

fn approach(target: f32, value: f32, speed: f32) -> f32 {
    let delta = target - value;
    if delta > speed {
        value + speed
    } else if delta < -speed {
        value - speed
    } else {
        target
    }
}

pub(crate) struct BodyState {
    pub pos: [f32; 3],
    pub rot: rapier3d::math::Rotation,
    pub com: [f32; 3],
    pub vel: [f32; 3],
    pub angvel: [f32; 3],
    pub mass: f32,
}

pub(crate) fn vm(v: rapier3d::math::Vector) -> [f32; 3] {
    [v.x, v.y, v.z]
}
pub(crate) fn mv(v: [f32; 3]) -> rapier3d::math::Vector {
    rapier3d::math::Vector::new(v[0], v[1], v[2])
}

pub(crate) fn body_state(w: &PhysWorld, b: BodyId) -> Option<BodyState> {
    let rb = w.raw().bodies.get(handle_of(b))?;
    let mp = rb.mass_properties();
    Some(BodyState {
        pos: vm(rb.translation()),
        rot: *rb.rotation(),
        com: vm(mp.world_com),
        vel: vm(rb.linvel()),
        angvel: vm(rb.angvel()),
        mass: if mp.local_mprops.inv_mass > 0.0 { 1.0 / mp.local_mprops.inv_mass } else { 0.0 },
    })
}

impl BodyState {
    pub fn dir(&self, local: [f32; 3]) -> [f32; 3] {
        vm(self.rot * mv(local))
    }
    pub fn point(&self, local_m: [f32; 3]) -> [f32; 3] {
        add(self.pos, self.dir(local_m))
    }
    pub fn vel_at(&self, p: [f32; 3]) -> [f32; 3] {
        add(self.vel, cross(self.angvel, sub(p, self.com)))
    }
    pub fn to_local_dir(&self, d: [f32; 3]) -> [f32; 3] {
        vm(self.rot.inverse() * mv(d))
    }
}

pub(crate) fn point_inv_mass(w: &PhysWorld, b: BodyId, p: [f32; 3], d: [f32; 3]) -> f32 {
    let Some(rb) = w.raw().bodies.get(handle_of(b)) else { return 0.0 };
    let mp = rb.mass_properties();
    let rxd = (mv(p) - mp.world_com).cross(mv(d));
    mp.local_mprops.inv_mass + rxd.dot(mp.effective_world_inv_inertia * rxd)
}

pub(crate) fn point_velocity(w: &PhysWorld, b: BodyId, p: [f32; 3]) -> [f32; 3] {
    w.raw().bodies.get(handle_of(b)).map(|rb| vm(rb.velocity_at_point(mv(p)))).unwrap_or([0.0; 3])
}

pub(crate) fn impulse_at(w: &mut PhysWorld, b: BodyId, imp: [f32; 3], p: [f32; 3]) {
    if !imp.iter().all(|v| v.is_finite()) {
        return;
    }
    if let Some(rb) = w.raw_mut().bodies.get_mut(handle_of(b)) {
        rb.apply_impulse_at_point(mv(imp), mv(p), true);
    }
}

pub(crate) fn torque_impulse(w: &mut PhysWorld, b: BodyId, imp: [f32; 3]) {
    if !imp.iter().all(|v| v.is_finite()) {
        return;
    }
    if let Some(rb) = w.raw_mut().bodies.get_mut(handle_of(b)) {
        rb.apply_torque_impulse(mv(imp), true);
    }
}


const VEHICLE_EXTRA_SOLVER_ITERATIONS: usize = 8;

pub struct SimContext<'a> {
    pub gravity: f32,
    pub water: &'a dyn Fn([f32; 3], [f32; 3]) -> Option<TraceHit>,
    pub trace: &'a dyn Fn([f32; 3], [f32; 3]) -> Option<TraceHit>,
}

#[derive(Debug, Clone, Copy)]
pub struct TraceHit {
    pub fraction: f32,
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub surface: i32,
    pub contents: i32,
    pub body: Option<BodyId>,
}

pub trait CarSys: Send + Sync {
    fn wheel_count(&self) -> usize;
    fn wheel_body(&self, i: usize) -> Option<BodyId>;
    fn do_steering(&mut self, w: &mut PhysWorld, angle_rad: f32, speed_ips: f32, wheels_per_axle: usize);
    fn set_wheel_torque(&mut self, i: usize, torque: f32);
    fn wheel_torque(&self, i: usize) -> f32;
    fn wheel_omega(&self, i: usize) -> f32;
    fn fix_wheel(&mut self, w: &mut PhysWorld, i: usize, fix: bool);
    fn activate_booster(&mut self, gravity: f32, thrust: f32, duration: f32, delay: f32);
    fn update_booster(&mut self, dt: f32);
    fn booster_delay(&self) -> f32;
    fn booster_time(&self) -> f32;
    fn set_powerslide(&mut self, front: f32, rear: f32);
    fn set_down_force(&mut self, f: f32);
    fn update_countertorque(&mut self);
    fn update_throttle(&mut self, throttle: f32);
    fn wheel_contact(&self, w: &PhysWorld, i: usize) -> Option<([f32; 3], i32)>;
    fn set_wheel_surface(&mut self, w: &mut PhysWorld, i: usize, surf: i32);
    fn set_spring_length(&mut self, i: usize, length: f32);
    fn set_wheel_friction(&mut self, i: usize, friction: f32);
    fn simulate(&mut self, w: &mut PhysWorld, dt: f32, ctx: &SimContext);
    fn teleport(&mut self, w: &mut PhysWorld, old_pos: [f32; 3], old_ang: [f32; 3], new_pos: [f32; 3], new_ang: [f32; 3]);
    fn destroy(&mut self, w: &mut PhysWorld);
    fn in_water(&self) -> bool {
        false
    }
    fn debug_kv(&self) -> String {
        String::new()
    }
}

pub struct VehicleController {
    pub kind: VehicleType,
    pub params: VehicleParams,
    pub op: OperatingParams,
    pub sys: Box<dyn CarSys>,
    pub body: BodyId,
    pub body_mass: f32,
    pub total_wheel_mass: f32,
    pub gravity: f32,
    pub torque_scale: f32,
    pub wheel_radius_max: f32,
    pub flags: u32,
    pub tire_state: i32,
    pub occupied: bool,
    pub engine_disabled: bool,
    pub smooth_steer: f32,
    pub smooth_throttle: f32,
}

impl VehicleController {
    pub fn new(w: &mut PhysWorld, kind: VehicleType, mut params: VehicleParams, body: BodyId, user_data: u32, surface_index: &dyn Fn(&str) -> i32) -> Self {
        convert_params(&mut params);
        let gravity = len(w.gravity()) * INCHES_TO_METERS;
        let body_mass = w.get_mass(body).unwrap_or(1.0);
        let s: f32 = params.axles.iter().map(|a| a.torque_factor).sum();
        let torque_scale = if s > 0.0 { 1.0 / s } else { 1.0 };
        let mut total_wheel_mass = 0.0;
        let mut wheel_radius_max = 0.0f32;
        let wpa = params.wheels_per_axle.max(0) as f32;
        for a in params.axles.iter_mut() {
            total_wheel_mass += a.wheel.mass * wpa;
            wheel_radius_max = wheel_radius_max.max(a.wheel.radius * INCHES_TO_METERS);
            a.wheel.material_index = surface_index(&a.wheel.material);
            a.wheel.brake_material_index = surface_index(&a.wheel.brake_material);
            a.wheel.skid_material_index = surface_index(&a.wheel.skid_material);
        }
        let sys: Box<dyn CarSys> = match kind {
            VehicleType::AirboatRaycast => {
                w.set_damping(body, 1.0, 1.0);
                Box::new(airboat::Airboat::create(w, &params, body, user_data, body_mass, gravity))
            }
            _ => Box::new(car::CarSystem::create(w, &params, body, user_data, body_mass, gravity)),
        };
        let extra = VEHICLE_EXTRA_SOLVER_ITERATIONS;
        w.set_additional_iterations(body, extra);
        for i in 0..sys.wheel_count() {
            if let Some(wb) = sys.wheel_body(i) {
                w.set_additional_iterations(wb, extra);
            }
        }
        Self { kind, params, op: OperatingParams::default(), sys, body, body_mass, total_wheel_mass, gravity, torque_scale, wheel_radius_max, flags: 0, tire_state: 0, occupied: false, engine_disabled: false, smooth_steer: 0.0, smooth_throttle: 0.0 }
    }

    pub fn reload_data(&mut self) {
        let s: f32 = self.params.axles.iter().map(|a| a.torque_factor).sum();
        self.torque_scale = if s > 0.0 { 1.0 / s } else { 1.0 };
    }

    pub fn wheel_count(&self) -> usize {
        self.sys.wheel_count()
    }

    pub fn wheel_body(&self, i: usize) -> Option<BodyId> {
        self.sys.wheel_body(i)
    }

    pub fn wheel_bodies(&self) -> Vec<BodyId> {
        (0..self.wheel_count()).filter_map(|i| self.wheel_body(i)).collect()
    }

    pub fn wheel_contact_point(&self, w: &PhysWorld, i: usize) -> Option<([f32; 3], i32)> {
        self.sys.wheel_contact(w, i)
    }

    pub fn is_boosting(&self) -> bool {
        self.sys.booster_time() > 0.0
    }

    pub fn in_water(&self) -> bool {
        self.sys.in_water()
    }

    pub fn body_speed(&self, w: &PhysWorld) -> f32 {
        let Some(st) = body_state(w, self.body) else { return 0.0 };
        dot(st.vel, st.dir([0.0, 1.0, 0.0])) * METERS_TO_INCHES
    }

    pub fn on_vehicle_enter(&mut self, w: &mut PhysWorld) {
        self.occupied = true;
        if self.kind == VehicleType::AirboatRaycast {
            w.set_damping(self.body, 0.0, 0.0);
        }
    }

    pub fn on_vehicle_exit(&mut self, w: &mut PhysWorld) {
        self.occupied = false;
        if self.params.steering.skid_allowed {
            for i in 0..self.wheel_count() {
                if self.tire_state != 0 {
                    let m = self.params.axles.get(self.axle_of(i)).map(|a| a.wheel.material_index).unwrap_or(0);
                    self.sys.set_wheel_surface(w, i, m);
                }
                self.sys.fix_wheel(w, i, true);
            }
            self.tire_state = 0;
        }
        if self.kind == VehicleType::AirboatRaycast {
            w.set_damping(self.body, 1.0, 1.0);
        }
        self.engine_disabled = false;
    }

    fn axle_of(&self, i: usize) -> usize {
        i / self.params.wheels_per_axle.max(1) as usize
    }

    pub fn set_spring_length(&mut self, i: usize, length: f32) {
        self.sys.set_spring_length(i, length);
    }

    pub fn set_wheel_friction(&mut self, i: usize, friction: f32) {
        self.sys.set_wheel_friction(i, friction);
    }

    pub fn update_booster(&mut self, dt: f32) -> f32 {
        self.sys.update_booster(dt);
        self.op.boost_delay = self.sys.booster_delay();
        self.op.boost_delay
    }

    fn calc_steering(&self, abs_mph: f32, steering: f32, analog: bool) -> f32 {
        let s = &self.params.steering;
        let e = &self.params.engine;
        let mut deg = if s.speed_slow == s.speed_fast {
            if abs_mph - s.speed_fast >= 0.0 {
                s.degrees_fast
            } else {
                s.degrees_slow
            }
        } else if smooth() {
            let t = smoothstep((abs_mph - s.speed_slow) / (s.speed_fast - s.speed_slow));
            (s.degrees_fast - s.degrees_slow) * t + s.degrees_slow
        } else {
            let t = ((abs_mph - s.speed_slow) / (s.speed_fast - s.speed_slow)).clamp(0.0, 1.0);
            (s.degrees_fast - s.degrees_slow) * t + s.degrees_slow
        };
        let ips = abs_mph * 0.44707 * METERS_TO_INCHES;
        if e.max_speed < ips {
            if e.max_speed == e.boost_max_speed {
                deg = if ips - e.boost_max_speed < 0.0 { s.degrees_fast } else { s.degrees_boost };
            } else {
                let t = ((ips - e.max_speed) / (e.boost_max_speed - e.max_speed)).clamp(0.0, 1.0);
                deg = (s.degrees_boost - s.degrees_fast) * t + s.degrees_fast;
            }
        }
        if smooth() {
            deg *= 1.0 - SMOOTH_HIGHSPEED_CUT * smoothstep((abs_mph - 20.0) / 40.0);
        }
        if s.steering_exponent == 0.0 {
            return deg * steering;
        }
        let sign = if steering < 0.0 { -1.0 } else { 1.0 };
        let p = steering.abs().powf(s.steering_exponent);
        if !analog {
            p * sign * deg
        } else {
            (p * sign * s.degrees_slow).clamp(-deg, deg)
        }
    }

    pub fn update(&mut self, w: &mut PhysWorld, dt: f32, controls: &VehicleControls) {
        let mut throttle = controls.throttle;
        if smooth() {
            let rate = if throttle.abs() > self.smooth_throttle.abs() && throttle * self.smooth_throttle >= 0.0 { SMOOTH_THROTTLE_UP } else { SMOOTH_THROTTLE_DOWN };
            let d = throttle - self.smooth_throttle;
            let step = rate * dt;
            self.smooth_throttle = if d.abs() <= step { throttle } else { self.smooth_throttle + step * d.signum() };
            throttle = self.smooth_throttle;
        } else {
            self.smooth_throttle = throttle;
        }
        let mut brake = controls.brake;
        let mut boost = controls.boost;
        let handbrake = controls.handbrake;
        let speed = self.body_speed(w);
        self.op.speed = speed;
        let mph = speed * INCHES_TO_METERS * 2.236_786_1;
        let abs_mph = mph.abs();
        let powerslide = handbrake && abs_mph > 18.0;
        if handbrake {
            throttle = 0.0;
        }
        if !self.is_boosting() {
            if throttle == 0.0 && brake == 0.0 && !handbrake {
                brake = 0.1;
            }
        } else {
            boost = 1.0;
            throttle = if throttle < 0.0 { -1.0 } else { 1.0 };
        }
        let mut steer = self.calc_steering(abs_mph, controls.steering, controls.analog_steering);
        if smooth() {
            let rate = SMOOTH_WHEEL_RATE_SLOW + (SMOOTH_WHEEL_RATE_FAST - SMOOTH_WHEEL_RATE_SLOW) * smoothstep(abs_mph / SMOOTH_WHEEL_RATE_MPH);
            let m = rate * dt;
            steer = self.smooth_steer + (steer - self.smooth_steer).clamp(-m, m);
        }
        self.smooth_steer = steer;
        let wpa = self.params.wheels_per_axle.max(0) as usize;
        self.sys.do_steering(w, steer.to_radians(), speed, wpa);
        self.op.steering_angle = steer;
        self.update_powerslide(w, controls, powerslide, mph);
        let mut torque_boost = false;
        if boost > 0.0 {
            let thrust = if !self.params.engine.torque_boost { boost * self.params.engine.boost_force } else { 0.0 };
            torque_boost = self.params.engine.torque_boost;
            let e = &self.params.engine;
            self.sys.activate_booster(self.gravity, thrust, e.boost_duration, e.boost_delay);
        }
        self.sys.update_booster(dt);
        self.op.boost_delay = self.sys.booster_delay();
        self.op.is_torque_boosting = torque_boost;
        self.update_engine(throttle, brake, controls.steering, torque_boost);
        let total = self.params.engine.boost_delay + self.params.engine.boost_duration;
        if total > 0.0 {
            self.op.boost_time_left = if self.op.boost_delay <= 0.0 { 100 } else { (100.0 - (self.op.boost_delay / total) * 100.0) as i32 };
        }
        self.update_handbrake(w, throttle, handbrake, powerslide);
        self.update_skidding(w, handbrake);
        self.update_extra_forces(w);
    }

    fn update_powerslide(&mut self, w: &mut PhysWorld, controls: &VehicleControls, powerslide: bool, mph: f32) {
        if !self.params.steering.skid_allowed || !self.occupied {
            return;
        }
        let left = powerslide && controls.handbrake_left;
        let right = powerslide && controls.handbrake_right;
        let state = if left || right {
            2
        } else if powerslide {
            1
        } else {
            0
        };
        if state != self.tire_state {
            for i in 0..self.wheel_count() {
                let wp = self.params.axles.get(self.axle_of(i)).map(|a| a.wheel.clone()).unwrap_or_default();
                let mut m = wp.material_index;
                if state == 2 {
                    if wp.skid_material_index != -1 {
                        m = wp.skid_material_index;
                    }
                } else if state == 1 && wp.brake_material_index != -1 {
                    m = wp.brake_material_index;
                }
                self.sys.set_wheel_surface(w, i, m);
            }
            self.tire_state = state;
        }
        let (mut front, mut rear) = (0.0, 0.0);
        if mph > 0.0 && left != right {
            let s = &self.params.steering;
            let t = remap_clamped(mph, s.speed_slow, s.speed_fast, 0.0, 1.0);
            let a = INCHES_TO_METERS * s.power_slide_accel;
            if !left {
                rear = a * t;
                front = -rear;
            } else {
                front = a * t;
                rear = -front;
            }
        }
        self.sys.set_powerslide(front, rear);
    }

    fn calc_transmission(&mut self, throttle: f32) {
        let e = &self.params.engine;
        if !e.auto_transmission {
            return;
        }
        let n = self.wheel_count();
        let avg: f32 = (0..n).map(|i| self.sys.wheel_omega(i).abs()).sum::<f32>() * (INV_TWO_PI / n.max(1) as f32);
        let base = avg * e.axle_ratio;
        let mut gear = self.op.gear;
        let mut rpm = base * self.params.gear_ratio(gear) * 60.0;
        if throttle > 0.0 && e.shift_up_rpm < rpm {
            while gear < e.gears.len() as i32 - 1 {
                gear += 1;
                rpm = base * self.params.gear_ratio(gear) * 60.0;
                if rpm <= e.shift_up_rpm {
                    break;
                }
            }
        }
        while rpm < e.shift_down_rpm && gear > 0 {
            gear -= 1;
            rpm = base * self.params.gear_ratio(gear) * 60.0;
        }
        self.op.gear = gear;
        self.op.engine_rpm = rpm;
    }

    fn update_engine(&mut self, throttle_in: f32, brake_in: f32, steering: f32, torque_boost: bool) {
        let mut throttle = throttle_in;
        let mut brake = brake_in;
        self.calc_transmission(throttle);
        let e = self.params.engine.clone();
        let abs_speed = self.op.speed.abs();
        let mut max_speed = if torque_boost { e.boost_max_speed } else { e.max_speed };
        if max_speed <= 1.0 {
            max_speed = 1.0;
        }
        if throttle > 0.0 && max_speed < abs_speed {
            let ratio = abs_speed / max_speed;
            if e.autobrake_speed_gain < ratio {
                throttle = 0.0;
                brake = (ratio - 1.0) * e.autobrake_speed_factor;
                if self.op.wheels_in_contact == 0 {
                    brake = 0.0;
                }
            }
            throttle *= 0.1;
        }
        if throttle < 0.0 && !torque_boost && e.max_rev_speed < abs_speed {
            throttle *= 0.1;
        }
        let boosting = self.is_boosting();
        let wpa = self.params.wheels_per_axle.max(0) as usize;
        let mut torques: Option<Vec<f32>> = None;
        if throttle == 0.0 {
            if brake == 0.0 {
                if self.flags & 1 == 0 {
                    self.flags |= 1;
                    torques = Some(vec![0.0; self.wheel_count()]);
                }
            } else {
                self.flags &= !1;
                let sign = if self.op.speed >= 0.0 { -1.0 } else { 1.0 } * 0.5;
                let mut t = Vec::new();
                for a in &self.params.axles {
                    let r = INCHES_TO_METERS * a.wheel.radius;
                    for _ in 0..wpa {
                        t.push(r * sign * (self.total_wheel_mass + self.body_mass) * brake * self.gravity * a.brake_factor);
                    }
                }
                torques = Some(t);
            }
        } else {
            self.flags &= !1;
            let mut base = throttle * e.horsepower * self.params.gear_ratio(self.op.gear) * ENGINE_TORQUE_K * e.axle_ratio * (INV_TWO_PI / (e.max_rpm * self.wheel_radius_max));
            if e.max_rpm <= self.op.engine_rpm {
                base = 0.0;
            }
            let mut t = Vec::new();
            for a in &self.params.axles {
                let mut mult = 0.5f32;
                if torque_boost && boosting {
                    let f = if e.max_speed == 0.0 {
                        if abs_speed - e.max_speed >= 0.0 {
                            1.0
                        } else {
                            0.1
                        }
                    } else {
                        (abs_speed / e.max_speed).clamp(0.0, 1.0) * 0.9 + 0.1
                    };
                    mult = ((1.0 - steering.abs() * 0.95) * f * e.boost_force).max(0.5);
                }
                let r = INCHES_TO_METERS * a.wheel.radius;
                for _ in 0..wpa {
                    t.push(mult * base * a.torque_factor * self.torque_scale * r);
                }
            }
            torques = Some(t);
        }
        if let Some(t) = torques {
            for (i, v) in t.into_iter().enumerate() {
                self.sys.set_wheel_torque(i, v);
            }
        }
        self.sys.update_throttle(throttle);
    }

    fn update_handbrake(&mut self, w: &mut PhysWorld, throttle: f32, handbrake: bool, powerslide: bool) {
        let speed = self.body_speed(w);
        self.op.speed = speed;
        let mut hb = handbrake;
        if (!powerslide && ((throttle < 0.0 && speed > 5.0) || (throttle > 0.0 && speed < -5.0))) || hb {
            hb = (0..self.wheel_count()).any(|i| self.sys.wheel_contact(w, i).is_some());
        }
        let cur = self.flags & 2 != 0;
        if hb != cur {
            if hb {
                self.flags |= 2;
            } else {
                self.flags &= !2;
            }
            for i in 0..self.wheel_count() {
                self.sys.fix_wheel(w, i, hb);
            }
        }
    }

    fn update_skidding(&mut self, w: &mut PhysWorld, handbrake: bool) {
        self.op.skid_speed = 0.0;
        self.op.skid_material = 0;
        let n = self.wheel_count();
        self.op.wheels_in_contact = n as i32;
        if !self.params.steering.skid_allowed {
            return;
        }
        self.op.wheels_in_contact = 0;
        self.op.wheels_not_in_contact = 0;
        let abs_speed = self.op.speed.abs();
        for i in 0..n {
            match self.sys.wheel_contact(w, i) {
                None => self.op.wheels_not_in_contact += 1,
                Some((p, surf)) => {
                    let v = self.wheel_body(i).and_then(|b| w.get_velocity_at_point(b, p)).unwrap_or([0.0; 3]);
                    let sp = len(v);
                    if self.op.skid_speed < sp || self.op.skid_speed <= 0.0 {
                        self.op.skid_material = surf;
                        self.op.skid_speed = sp;
                    }
                    self.op.wheels_in_contact += 1;
                }
            }
        }
        if handbrake && abs_speed > 30.0 {
            self.op.skid_speed = abs_speed;
        }
    }

    fn update_extra_forces(&mut self, w: &mut PhysWorld) {
        let Some(st) = body_state(w, self.body) else { return };
        let up = st.dir([0.0, 0.0, 1.0]);
        let tilt = if (up[2] as f64).abs() < 0.05 { self.gravity * self.params.body.tilt_force * self.body_mass } else { 0.0 };
        self.sys.set_down_force(tilt);
        if self.kind == VehicleType::CarWheels {
            self.sys.update_countertorque();
        }
        let maxw = self.params.body.max_angular_velocity;
        if maxw > 0.0 {
            if let Some(av) = w.get_angular_velocity(self.body) {
                let l = len(av);
                if maxw < l {
                    w.set_angular_velocity(self.body, mul(av, maxw / l));
                }
            }
        }
    }

    pub fn pre_step(&mut self, w: &mut PhysWorld, dt: f32, ctx: &SimContext) {
        self.sys.simulate(w, dt, ctx);
    }

    pub fn teleport(&mut self, w: &mut PhysWorld, old_pos: [f32; 3], old_ang: [f32; 3], new_pos: [f32; 3], new_ang: [f32; 3]) {
        self.sys.teleport(w, old_pos, old_ang, new_pos, new_ang);
        w.wake(self.body);
    }

    pub fn destroy(&mut self, w: &mut PhysWorld) {
        self.sys.destroy(w);
    }

    pub fn wheel_local_position(&self, w: &PhysWorld, i: usize) -> Option<([f32; 3], [f32; 3])> {
        let b = self.wheel_body(i)?;
        let (bp, ba) = w.get_pos_ang(self.body)?;
        let (p, a) = w.get_pos_ang(b)?;
        Some((world_to_local(p, bp, ba), a))
    }
}

pub fn surface_friction(map: &std::collections::HashMap<String, (f32, String)>, name: &str) -> f32 {
    let mut cur = name.to_ascii_lowercase();
    for _ in 0..16 {
        match map.get(&cur) {
            Some((fr, _)) if fr.is_finite() => return *fr,
            Some((_, base)) if !base.is_empty() => cur = base.clone(),
            _ => break,
        }
    }
    match map.get("default") {
        Some((fr, _)) if fr.is_finite() => *fr,
        _ => 0.8,
    }
}
