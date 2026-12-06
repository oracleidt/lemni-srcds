use crate::game::{Game, EHANDLE_INVALID};
use gmod::engine::EVal;
use physics::vehicle::{
    local_to_world, parse_vehicle_script, set_body_mass_properties, SimContext, TraceHit, VehicleController, VehicleControls, VehicleParams, VehicleSounds, VehicleType, MPH_TO_IPS,
};
use sendtable::Value;
type HashMap<K, V> = std::collections::HashMap<K, V, rustc_hash::FxBuildHasher>;
use world::World;

const SMOOTH_STEER_RATE: f32 = 1.25;
const SMOOTH_CENTER_RATE: f32 = 1.2;

pub const IN_JUMP: i32 = 1 << 1;
pub const IN_FORWARD: i32 = 1 << 3;
pub const IN_BACK: i32 = 1 << 4;
pub const IN_MOVELEFT: i32 = 1 << 9;
pub const IN_MOVERIGHT: i32 = 1 << 10;
pub const IN_SPEED: i32 = 1 << 17;
const CONTENTS_WATER: i32 = 0x20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Jeep,
    Airboat,
    Pod,
    Apc,
    Other,
}

#[derive(Debug, Clone)]
struct PoseRef {
    index: usize,
    start: f32,
    end: f32,
}

pub struct VehicleEnt {
    pub serial: u32,
    pub kind: Kind,
    pub script: String,
    pub sounds: VehicleSounds,
    pub ctrl: Option<VehicleController>,
    pub controls: VehicleControls,
    pub driver: Option<usize>,
    pub seat: ([f32; 3], [f32; 3]),
    pub engine_started: bool,
    pub engine_enabled: bool,
    pub lua_throttle: Option<f32>,
    pub lua_steering: Option<f32>,
    pub lua_handbrake: Option<bool>,
    pub lua_boost: f32,
    pub handbrake_released: bool,
    pub idle_ticks: u32,
    pub hits: HashMap<usize, f64>,
    poses: Vec<(String, PoseRef)>,
    pub last_ctl: VehicleControls,
    pub wheel_base: Vec<f32>,
    pub wheel_total: Vec<f32>,
    pub max_throttle: f32,
    pub max_reverse_throttle: f32,
    pub has_brake_pedal: bool,
    pub snd_throttle: bool,
    pub engine_attach: Option<[f32; 3]>,
    pub wheel_water: Vec<bool>,
    pub next_ripple: f64,
}

#[derive(Default)]
pub struct Vehicles {
    pub map: HashMap<usize, VehicleEnt>,
    pub frictions: Option<HashMap<String, (f32, String)>>,
    pub events: Vec<VehicleEvent>,
}

#[derive(Debug, Clone)]
pub enum VehicleEvent {
    Impact { victim: usize, vehicle: usize, damage: f32, force: [f32; 3] },
}

fn getv(w: &World, idx: usize, n: &str) -> [f32; 3] {
    match w.get(idx, n) {
        Some(Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

fn geti(w: &World, idx: usize, n: &str) -> i32 {
    match w.get(idx, n) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

pub fn parent_of(w: &World, idx: usize) -> Option<usize> {
    let h = geti(w, idx, "moveparent") as i64 & EHANDLE_INVALID;
    if h == EHANDLE_INVALID || w.get(idx, "moveparent").is_none() {
        return None;
    }
    let p = (h & 0x1fff) as usize;
    if p == idx || w.ents.get(p).map(|e| e.is_none()).unwrap_or(true) {
        return None;
    }
    Some(p)
}

fn veh_world(g: &Game, idx: usize) -> ([f32; 3], [f32; 3]) {
    if parent_of(&g.world, idx).is_none() {
        return (getv(&g.world, idx, "m_vecOrigin"), getv(&g.world, idx, "m_angRotation"));
    }
    (abs_origin(&g.world, idx), g.abs_angles(idx))
}

pub fn abs_origin(w: &World, idx: usize) -> [f32; 3] {
    if let Some((o, None)) = w.origin_and_parent(idx) {
        return o;
    }
    let mut p = getv(w, idx, "m_vecOrigin");
    let mut cur = idx;
    for _ in 0..8 {
        let Some(pi) = parent_of(w, cur) else { break };
        p = local_to_world(p, getv(w, pi, "m_vecOrigin"), getv(w, pi, "m_angRotation"));
        cur = pi;
    }
    p
}

fn kind_of(class: &str) -> Kind {
    match class {
        "prop_vehicle_jeep" | "prop_vehicle_jeep_old" => Kind::Jeep,
        "prop_vehicle_airboat" => Kind::Airboat,
        "prop_vehicle_prisoner_pod" => Kind::Pod,
        "prop_vehicle_apc" => Kind::Apc,
        _ => Kind::Other,
    }
}

fn load_model(vfs: &vfs::Vfs, path: &str) -> Option<mdl::Model> {
    let mut p = path.replace('\\', "/").to_ascii_lowercase();
    if !p.ends_with(".mdl") {
        p.push_str(".mdl");
    }
    let data = vfs.read(&p, vfs::PathId::Game)?;
    let mut m = mdl::parse(&data)?;
    let mut seen = std::collections::HashSet::new();
    seen.insert(p);
    let mut queue = m.includes.clone();
    while let Some(inc) = queue.pop() {
        let ip = inc.replace('\\', "/").to_ascii_lowercase();
        if !seen.insert(ip.clone()) || seen.len() > 1024 {
            continue;
        }
        if let Some(d) = vfs.read(&ip, vfs::PathId::Game) {
            if let Some(im) = mdl::parse(&d) {
                if m.pose_params.is_empty() {
                    m.pose_params = im.pose_params;
                }
                queue.extend(im.includes);
            }
        }
    }
    Some(m)
}

const WHEEL_NAMES: [&str; 4] = ["fl", "fr", "rl", "rr"];

fn params_to_kv(p: &VehicleParams) -> String {
    let mut o = String::new();
    let mut put = |k: &str, v: String| {
        o.push_str(k);
        o.push('=');
        o.push_str(&v);
        o.push('\n');
    };
    let v3 = |v: [f32; 3]| format!("{} {} {}", v[0], v[1], v[2]);
    put("wheelsPerAxle", p.wheels_per_axle.to_string());
    put("axleCount", p.axles.len().to_string());
    let b = &p.body;
    put("body.massCenterOverride", v3(b.mass_center_override));
    put("body.massOverride", b.mass_override.to_string());
    put("body.addGravity", b.add_gravity.to_string());
    put("body.tiltForce", b.tilt_force.to_string());
    put("body.tiltForceHeight", b.tilt_force_height.to_string());
    put("body.counterTorqueFactor", b.counter_torque_factor.to_string());
    put("body.keepUprightTorque", b.keep_upright_torque.to_string());
    put("body.maxAngularVelocity", b.max_angular_velocity.to_string());
    let e = &p.engine;
    put("engine.horsepower", e.horsepower.to_string());
    put("engine.maxRPM", e.max_rpm.to_string());
    put("engine.maxSpeed", e.max_speed.to_string());
    put("engine.maxRevSpeed", e.max_rev_speed.to_string());
    put("engine.axleRatio", e.axle_ratio.to_string());
    put("engine.throttleTime", e.throttle_time.to_string());
    put("engine.gearCount", e.gears.len().to_string());
    for (i, g) in e.gears.iter().enumerate() {
        put(&format!("engine.gearRatio.{}", i + 1), g.to_string());
    }
    put("engine.isAutoTransmission", (e.auto_transmission as i32).to_string());
    put("engine.shiftUpRPM", e.shift_up_rpm.to_string());
    put("engine.shiftDownRPM", e.shift_down_rpm.to_string());
    put("engine.boostForce", e.boost_force.to_string());
    put("engine.boostDuration", e.boost_duration.to_string());
    put("engine.boostDelay", e.boost_delay.to_string());
    put("engine.boostMaxSpeed", e.boost_max_speed.to_string());
    put("engine.torqueBoost", (e.torque_boost as i32).to_string());
    put("engine.autobrakeSpeedGain", e.autobrake_speed_gain.to_string());
    put("engine.autobrakeSpeedFactor", e.autobrake_speed_factor.to_string());
    let s = &p.steering;
    put("steering.degreesSlow", s.degrees_slow.to_string());
    put("steering.degreesFast", s.degrees_fast.to_string());
    put("steering.degreesBoost", s.degrees_boost.to_string());
    put("steering.steeringRateSlow", s.steering_rate_slow.to_string());
    put("steering.steeringRateFast", s.steering_rate_fast.to_string());
    put("steering.steeringRestRateSlow", s.steering_rest_rate_slow.to_string());
    put("steering.steeringRestRateFast", s.steering_rest_rate_fast.to_string());
    put("steering.speedSlow", s.speed_slow.to_string());
    put("steering.speedFast", s.speed_fast.to_string());
    put("steering.turnThrottleReduceSlow", s.turn_throttle_reduce_slow.to_string());
    put("steering.turnThrottleReduceFast", s.turn_throttle_reduce_fast.to_string());
    put("steering.brakeSteeringRateFactor", s.brake_steering_rate_factor.to_string());
    put("steering.throttleSteeringRestRateFactor", s.throttle_steering_rest_rate_factor.to_string());
    put("steering.boostSteeringRestRateFactor", s.boost_steering_rest_rate_factor.to_string());
    put("steering.boostSteeringRateFactor", s.boost_steering_rate_factor.to_string());
    put("steering.steeringExponent", s.steering_exponent.to_string());
    put("steering.powerSlideAccel", s.power_slide_accel.to_string());
    put("steering.isSkidAllowed", (s.skid_allowed as i32).to_string());
    put("steering.dustCloud", (s.dust_cloud as i32).to_string());
    for (i, a) in p.axles.iter().enumerate() {
        let k = |n: &str| format!("axles.{}.{}", i + 1, n);
        put(&k("offset"), v3(a.offset));
        put(&k("wheelOffset"), v3(a.wheel_offset));
        put(&k("raytraceCenterOffset"), v3(a.raytrace_center_offset));
        put(&k("raytraceOffset"), v3(a.raytrace_offset));
        put(&k("torqueFactor"), a.torque_factor.to_string());
        put(&k("brakeFactor"), a.brake_factor.to_string());
        put(&k("wheels_radius"), a.wheel.radius.to_string());
        put(&k("wheels_mass"), a.wheel.mass.to_string());
        put(&k("wheels_inertia"), a.wheel.inertia.to_string());
        put(&k("wheels_damping"), a.wheel.damping.to_string());
        put(&k("wheels_rotdamping"), a.wheel.rot_damping.to_string());
        put(&k("wheels_frictionScale"), a.wheel.friction_scale.to_string());
        put(&k("wheels_material"), a.wheel.material.clone());
        put(&k("wheels_brakeMaterial"), a.wheel.brake_material.clone());
        put(&k("wheels_skidMaterial"), a.wheel.skid_material.clone());
        put(&k("wheels_springAdditionalLength"), a.wheel.spring_additional_length.to_string());
        put(&k("suspension_springConstant"), a.suspension.spring_constant.to_string());
        put(&k("suspension_springDamping"), a.suspension.spring_damping.to_string());
        put(&k("suspension_stabilizerConstant"), a.suspension.stabilizer_constant.to_string());
        put(&k("suspension_springDampingCompression"), a.suspension.spring_damping_compression.to_string());
        put(&k("suspension_maxBodyForce"), a.suspension.max_body_force.to_string());
    }
    o
}

fn kv_to_params(p: &mut VehicleParams, src: &str) {
    let f = |v: &str| v.trim().parse::<f32>().unwrap_or(0.0);
    let v3 = |v: &str| {
        let mut it = v.split_whitespace().map(|x| x.parse::<f32>().unwrap_or(0.0));
        [it.next().unwrap_or(0.0), it.next().unwrap_or(0.0), it.next().unwrap_or(0.0)]
    };
    let mut gears: Vec<(usize, f32)> = Vec::new();
    for line in src.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let parts: Vec<&str> = k.split('.').collect();
        match parts.as_slice() {
            ["wheelsPerAxle"] => p.wheels_per_axle = (f(v) as i32).max(1),
            ["body", n] => {
                let b = &mut p.body;
                match *n {
                    "massCenterOverride" => b.mass_center_override = v3(v),
                    "massOverride" => b.mass_override = f(v),
                    "addGravity" => b.add_gravity = f(v),
                    "tiltForce" => b.tilt_force = f(v),
                    "tiltForceHeight" => b.tilt_force_height = f(v),
                    "counterTorqueFactor" => b.counter_torque_factor = f(v),
                    "keepUprightTorque" => b.keep_upright_torque = f(v),
                    "maxAngularVelocity" => b.max_angular_velocity = f(v),
                    _ => {}
                }
            }
            ["engine", "gearRatio", i] => gears.push((i.parse().unwrap_or(0), f(v))),
            ["engine", n] => {
                let e = &mut p.engine;
                match *n {
                    "horsepower" => e.horsepower = f(v),
                    "maxRPM" => e.max_rpm = f(v),
                    "maxSpeed" => e.max_speed = f(v),
                    "maxRevSpeed" => e.max_rev_speed = f(v),
                    "axleRatio" => e.axle_ratio = f(v),
                    "throttleTime" => e.throttle_time = f(v),
                    "isAutoTransmission" => e.auto_transmission = f(v) != 0.0,
                    "shiftUpRPM" => e.shift_up_rpm = f(v),
                    "shiftDownRPM" => e.shift_down_rpm = f(v),
                    "boostForce" => e.boost_force = f(v),
                    "boostDuration" => e.boost_duration = f(v),
                    "boostDelay" => e.boost_delay = f(v),
                    "boostMaxSpeed" => e.boost_max_speed = f(v),
                    "torqueBoost" => e.torque_boost = f(v) != 0.0,
                    "autobrakeSpeedGain" => e.autobrake_speed_gain = f(v),
                    "autobrakeSpeedFactor" => e.autobrake_speed_factor = f(v),
                    _ => {}
                }
            }
            ["steering", n] => {
                let s = &mut p.steering;
                match *n {
                    "degreesSlow" => s.degrees_slow = f(v),
                    "degreesFast" => s.degrees_fast = f(v),
                    "degreesBoost" => s.degrees_boost = f(v),
                    "steeringRateSlow" => s.steering_rate_slow = f(v),
                    "steeringRateFast" => s.steering_rate_fast = f(v),
                    "steeringRestRateSlow" => s.steering_rest_rate_slow = f(v),
                    "steeringRestRateFast" => s.steering_rest_rate_fast = f(v),
                    "speedSlow" => s.speed_slow = f(v),
                    "speedFast" => s.speed_fast = f(v),
                    "turnThrottleReduceSlow" => s.turn_throttle_reduce_slow = f(v),
                    "turnThrottleReduceFast" => s.turn_throttle_reduce_fast = f(v),
                    "brakeSteeringRateFactor" => s.brake_steering_rate_factor = f(v),
                    "throttleSteeringRestRateFactor" => s.throttle_steering_rest_rate_factor = f(v),
                    "boostSteeringRestRateFactor" => s.boost_steering_rest_rate_factor = f(v),
                    "boostSteeringRateFactor" => s.boost_steering_rate_factor = f(v),
                    "steeringExponent" => s.steering_exponent = f(v),
                    "powerSlideAccel" => s.power_slide_accel = f(v),
                    "isSkidAllowed" => s.skid_allowed = f(v) != 0.0,
                    "dustCloud" => s.dust_cloud = f(v) != 0.0,
                    _ => {}
                }
            }
            ["axles", i, n] => {
                let i: usize = i.parse().unwrap_or(0);
                if i == 0 || i > p.axles.len() {
                    continue;
                }
                let a = &mut p.axles[i - 1];
                match *n {
                    "offset" => a.offset = v3(v),
                    "wheelOffset" => a.wheel_offset = v3(v),
                    "raytraceCenterOffset" => a.raytrace_center_offset = v3(v),
                    "raytraceOffset" => a.raytrace_offset = v3(v),
                    "torqueFactor" => a.torque_factor = f(v),
                    "brakeFactor" => a.brake_factor = f(v),
                    "wheels_radius" => a.wheel.radius = f(v).max(1.0),
                    "wheels_mass" => a.wheel.mass = f(v),
                    "wheels_inertia" => a.wheel.inertia = f(v),
                    "wheels_damping" => a.wheel.damping = f(v),
                    "wheels_rotdamping" => a.wheel.rot_damping = f(v),
                    "wheels_frictionScale" => a.wheel.friction_scale = f(v),
                    "wheels_material" => a.wheel.material = v.trim().to_string(),
                    "wheels_brakeMaterial" => a.wheel.brake_material = v.trim().to_string(),
                    "wheels_skidMaterial" => a.wheel.skid_material = v.trim().to_string(),
                    "wheels_springAdditionalLength" => a.wheel.spring_additional_length = f(v),
                    "suspension_springConstant" => a.suspension.spring_constant = f(v),
                    "suspension_springDamping" => a.suspension.spring_damping = f(v),
                    "suspension_stabilizerConstant" => a.suspension.stabilizer_constant = f(v),
                    "suspension_springDampingCompression" => a.suspension.spring_damping_compression = f(v),
                    "suspension_maxBodyForce" => a.suspension.max_body_force = f(v),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    if !gears.is_empty() {
        gears.sort_by_key(|g| g.0);
        p.engine.gears = gears.into_iter().map(|g| g.1).collect();
    }
}

fn sounds_to_kv(s: &VehicleSounds) -> String {
    let mut o = String::new();
    for (i, g) in s.gears.iter().enumerate() {
        o.push_str(&format!("gear\t{}\t{}\t{}\n", i, g.max_speed, g.speed_approach_factor));
        for (k, v) in &g.extra {
            o.push_str(&format!("gearkv\t{}\t{}\t{}\n", i, k, v));
        }
    }
    for st in &s.states {
        o.push_str(&format!("state\t{}\t{}\t{}\n", st.name, st.sound, st.min_time));
    }
    for c in &s.crash {
        o.push_str(&format!("crash\t{}\t{}\t{}\t{}\n", c.min_speed, c.min_speed_change, c.sound, c.gear_limit));
    }
    for (k, v) in &s.other {
        o.push_str(&format!("kv\t{}\t{}\n", k, v));
    }
    o
}

impl Game {
    pub fn vehicle_init(&mut self, idx: usize, script: &str) -> bool {
        let Some(serial) = self.world.ents.get(idx).and_then(|e| e.as_ref()).map(|e| e.serial) else { return false };
        let kind = kind_of(&self.classname(idx));
        let vfs = self.vfs.clone();
        let model = self.model_name(idx).and_then(|m| vfs.as_ref().and_then(|v| load_model(v, &m)));
        let parsed = vfs.as_ref().and_then(|v| v.read(&script.replace('\\', "/"), vfs::PathId::Game)).and_then(|d| parse_vehicle_script(&String::from_utf8_lossy(&d)));
        if self.phys_body(idx).is_none() {
            self.phys_create(idx, "model", [0.0; 3], true);
        }
        let mut seat = ([0.0; 3], [0.0; 3]);
        let mut engine_attach = None;
        let mut poses = Vec::new();
        let mut wheel_points = Vec::new();
        let mut ray_points: Vec<[f32; 3]> = Vec::new();
        let mut wheel_heights: Vec<(f32, f32)> = Vec::new();
        if let Some(m) = &model {
            if let Some(a) = m.find_attachment("vehicle_feet_passenger0").and_then(|i| m.attachment_pos_ang(i)) {
                seat = a;
            }
            engine_attach = m.find_attachment("vehicle_engine").and_then(|i| m.attachment_pos_ang(i)).map(|a| a.0);
            for (i, p) in m.pose_params.iter().enumerate() {
                poses.push((p.name.to_ascii_lowercase(), PoseRef { index: i, start: p.start, end: p.end }));
            }
            let data = self.model_name(idx).and_then(|mn| vfs.as_ref().and_then(|v| v.read(&mn.replace('\\', "/").to_ascii_lowercase(), vfs::PathId::Game))).unwrap_or_default();
            let at = |ai: usize, h: f32| -> Option<[f32; 3]> {
                if data.is_empty() {
                    return m.attachment_pos_ang(ai).map(|a| a.0);
                }
                m.attachment_with_pose(&data, ai, &|pi: usize| {
                    let Some(p) = m.pose_params.get(pi) else { return 0.0 };
                    let raw = if p.name.to_ascii_lowercase().ends_with("_height") { h } else { 0.0 };
                    if (p.end - p.start).abs() < 1e-6 {
                        0.0
                    } else {
                        (raw - p.start) / (p.end - p.start)
                    }
                })
                .map(|t| [t[3], t[7], t[11]])
                .or_else(|| m.attachment_pos_ang(ai).map(|a| a.0))
            };
            for n in WHEEL_NAMES {
                if let Some(ai) = m.find_attachment(&format!("wheel_{n}")) {
                    if let Some(p0) = at(ai, 0.0) {
                        let p1 = at(ai, 1.0).unwrap_or(p0);
                        wheel_points.push(p0);
                        wheel_heights.push((p0[2], (p0[2] - p1[2]).abs()));
                    }
                }
                if let Some(ai) = m.find_attachment(&format!("raytrace_{n}")) {
                    if let Some(p0) = at(ai, 0.0) {
                        ray_points.push(p0);
                    }
                }
            }
        }
        let drivable = matches!(kind, Kind::Jeep | Kind::Airboat | Kind::Apc);
        let mut ctrl = None;
        let mut wheel_base: Vec<f32> = Vec::new();
        let mut wheel_total: Vec<f32> = Vec::new();
        let mut sounds = VehicleSounds::default();
        if let Some(sc) = parsed {
            sounds = sc.sounds.clone();
            if drivable {
                let p = sc.params.clone();
                let n_wheels = (p.axles.len() * p.wheels_per_axle.max(1) as usize).max(1);
                if wheel_points.len() != n_wheels {
                    let (mn, mx) = (getv(&self.world, idx, "m_vecMins"), getv(&self.world, idx, "m_vecMaxs"));
                    let r = p.axles.first().map(|a| a.wheel.radius).unwrap_or(10.0);
                    let ix = (mx[0] - mn[0]) * 0.3;
                    let iy = (mx[1] - mn[1]) * 0.25;
                    let z = mn[2] + r;
                    wheel_points = (0..n_wheels)
                        .map(|i| {
                            let axle = i / p.wheels_per_axle.max(1) as usize;
                            let naxle = p.axles.len().max(1);
                            let fy = if naxle > 1 { mx[1] - iy - (mx[1] - mn[1] - 2.0 * iy) * axle as f32 / (naxle - 1) as f32 } else { 0.0 };
                            let fx = if i % 2 == 0 { mn[0] + ix } else { mx[0] - ix };
                            [fx, fy, z]
                        })
                        .collect();
                }
                let mut p = p.clone();
                let wpa = p.wheels_per_axle.max(1) as usize;
                for (ai, a) in p.axles.iter_mut().enumerate() {
                    let l = wheel_points.get(ai * wpa).copied();
                    let r = wheel_points.get(ai * wpa + wpa - 1).copied();
                    if let (Some(l), Some(r)) = (l, r) {
                        let o = [(l[0] + r[0]) * 0.5, (l[1] + r[1]) * 0.5, (l[2] + r[2]) * 0.5];
                        a.offset = o;
                        a.wheel_offset = [r[0] - o[0], r[1] - o[1], r[2] - o[2]];
                    }
                    if let Some((_, total)) = wheel_heights.get(ai * wpa) {
                        a.wheel.spring_additional_length = *total;
                    }
                    let rl = ray_points.get(ai * wpa).copied().or(l);
                    let rr = ray_points.get(ai * wpa + wpa - 1).copied().or(r);
                    if let (Some(l), Some(r)) = (rl, rr) {
                        let o = [(l[0] + r[0]) * 0.5, (l[1] + r[1]) * 0.5, (l[2] + r[2]) * 0.5];
                        a.raytrace_center_offset = o;
                        a.raytrace_offset = [r[0] - o[0], r[1] - o[1], r[2] - o[2]];
                    }
                }
                let vt = if kind == Kind::Airboat { VehicleType::AirboatRaycast } else { VehicleType::CarWheels };
                if let (Some(b), Some(ph)) = (self.phys_body(idx), self.phys.as_mut()) {
                    let com = p.body.mass_center_override;
                    let com = if com != [0.0; 3] { Some(com) } else { None };
                    set_body_mass_properties(&mut ph.world, b, p.body.mass_override, com);
                    let mut names: HashMap<String, i32> = HashMap::default();
                    for a in &p.axles {
                        for n in [&a.wheel.material, &a.wheel.brake_material, &a.wheel.skid_material] {
                            names.insert(n.clone(), ph.world.surfaces().index_of(n) as i32);
                        }
                    }
                    let c = VehicleController::new(&mut ph.world, vt, p.clone(), b, idx as u32, &|n: &str| names.get(n).copied().unwrap_or(0));
                    for i in 0..c.wheel_count() {
                        let lz = c.wheel_local_position(&ph.world, i).map(|(lp, _)| lp[2]).unwrap_or(0.0);
                        let (base, total) = wheel_heights.get(i).copied().unwrap_or((lz, c.params.axles.get(i / wpa).map(|a| a.wheel.spring_additional_length).unwrap_or(0.0)));
                        wheel_base.push(base);
                        wheel_total.push(total);
                    }
                    for wb in c.wheel_bodies() {
                        ph.world.set_player_ignore(wb, true);
                    }
                    ph.world.wake(b);
                    ctrl = Some(c);
                }
            } else if let (Some(b), Some(ph)) = (self.phys_body(idx), self.phys.as_mut()) {
                if sc.params.body.mass_override > 0.0 && kind != Kind::Pod {
                    ph.world.set_mass(b, sc.params.body.mass_override);
                }
            }
        }
        let zero: Vec<(String, f32)> = poses.iter().map(|(n, _)| (n.clone(), 0.0)).collect();
        self.set_pose(idx, &zero, &poses);
        let has_boost = ctrl.as_ref().map(|c| c.params.engine.boost_delay > 0.0).unwrap_or(false);
        self.world.set(idx, "m_nHasBoost", Value::Int(has_boost as i32));
        self.world.set(idx, "m_nBoostTimeLeft", Value::Int(100));
        self.world.set(idx, "m_hPlayer", Value::Int(EHANDLE_INVALID as i32));
        if kind == Kind::Airboat {
            self.world.set(idx, "m_nAmmoCount", Value::Int(-1));
        }
        self.vehicles.map.insert(
            idx,
            VehicleEnt {
                serial,
                kind,
                script: script.to_string(),
                sounds,
                ctrl,
                controls: VehicleControls { handbrake: true, ..Default::default() },
                driver: None,
                seat,
                engine_started: false,
                engine_enabled: true,
                lua_throttle: None,
                lua_steering: None,
                lua_handbrake: None,
                lua_boost: 0.0,
                handbrake_released: false,
                snd_throttle: false,
                idle_ticks: 0,
                hits: HashMap::default(),
                poses,
                last_ctl: VehicleControls { handbrake: true, ..Default::default() },
                wheel_base,
                wheel_total,
                max_throttle: 1.0,
                max_reverse_throttle: -1.0,
                has_brake_pedal: true,
                engine_attach,
                wheel_water: Vec::new(),
                next_ripple: 0.0,
            },
        );
        true
    }

    fn vehicle_alive(&self, idx: usize, serial: u32) -> bool {
        self.world.ents.get(idx).and_then(|e| e.as_ref()).map(|e| e.serial == serial).unwrap_or(false)
    }

    pub fn vehicle_of_driver(&self, player: usize) -> Option<usize> {
        self.vehicles.map.iter().find(|(i, v)| v.driver == Some(player) && self.vehicle_alive(**i, v.serial)).map(|(i, _)| *i)
    }

    pub fn vehicle_cmd(&mut self, player: usize, buttons: i32, forward_move: f32) -> bool {
        let Some(vi) = self.vehicle_of_driver(player) else { return false };
        let Some(v) = self.vehicles.map.get_mut(&vi) else { return false };
        let ft = 1.0f32 / 66.0;
        let approach = |target: f32, value: f32, speed: f32| -> f32 {
            let d = target - value;
            if d > speed {
                value + speed
            } else if d < -speed {
                value - speed
            } else {
                target
            }
        };
        let remap = |val: f32, a: f32, b: f32, c: f32, d: f32| -> f32 {
            if a == b {
                return if val >= b { d } else { c };
            }
            let t = ((val - a) / (b - a)).clamp(0.0, 1.0);
            c + (d - c) * t
        };
        let engine_disabled = !(v.engine_started && v.engine_enabled);
        let (max_throttle, max_rev, has_pedal) = (v.max_throttle, v.max_reverse_throttle, v.has_brake_pedal);
        let Some(ctrl) = v.ctrl.as_ref() else {
            let c = &mut v.controls;
            c.throttle = if buttons & IN_FORWARD != 0 { 1.0 } else if buttons & IN_BACK != 0 { -1.0 } else { 0.0 };
            c.steering = if buttons & IN_MOVELEFT != 0 { -1.0 } else if buttons & IN_MOVERIGHT != 0 { 1.0 } else { 0.0 };
            c.handbrake = buttons & IN_JUMP != 0;
            return true;
        };
        let st = &ctrl.params.steering;
        let eng = &ctrl.params.engine;
        let throttle_rate = if eng.throttle_time > 0.0 { 1.0 / eng.throttle_time } else { 10000.0 };
        let speed_ips = ctrl.op.speed;
        let car_sign = if speed_ips >= 2.0 { 1.0 } else if speed_ips <= -2.0 { -1.0 } else { 0.0 };
        let car_speed = speed_ips.abs() / MPH_TO_IPS;
        let boost_left = ctrl.op.boost_time_left;
        let torque_boosting = ctrl.op.is_torque_boosting;
        let c = &mut v.controls;
        let left = buttons & IN_MOVELEFT != 0;
        let right = buttons & IN_MOVERIGHT != 0;
        if left || right {
            let target = if left { -1.0 } else { 1.0 };
            let rolling_forward = speed_ips > 3.0 * MPH_TO_IPS;
            let brake = buttons & IN_BACK != 0 && speed_ips > st.speed_slow.max(3.0) * MPH_TO_IPS;
            let handbrake = buttons & IN_JUMP != 0;
            let throttle_down = (buttons & IN_FORWARD != 0 && !brake) || (buttons & IN_BACK != 0 && !rolling_forward);
            let mut rest = remap(car_speed, st.speed_slow, st.speed_fast, st.steering_rest_rate_slow, st.steering_rest_rate_fast);
            let car_ips = car_speed * MPH_TO_IPS;
            if car_ips > eng.max_speed {
                rest = remap(car_ips, eng.max_speed, eng.boost_max_speed, st.steering_rest_rate_fast, st.steering_rest_rate_fast * 0.5);
            }
            let mut boosting = torque_boosting;
            let recover = !(boost_left == 100 || boost_left == 0);
            if !boosting && recover && car_ips > eng.max_speed * eng.autobrake_speed_gain {
                boosting = true;
            }
            if boosting {
                rest *= st.boost_steering_rest_rate_factor;
            } else if throttle_down {
                rest *= st.throttle_steering_rest_rate_factor;
            }
            let mut rate = remap(car_speed, st.speed_slow, st.speed_fast, st.steering_rate_slow, st.steering_rate_fast);
            if rate.abs() < rest && (target > 0.0) != (c.steering > 0.0) {
                rate = rest;
            }
            if boosting {
                rate *= st.boost_steering_rate_factor;
            } else if handbrake {
                rate *= st.brake_steering_rate_factor;
            }
            let quick = if physics::vehicle::smooth() { SMOOTH_STEER_RATE } else { 1.0 };
            c.steering = approach(target, c.steering, rate * quick * ft);
            c.analog_steering = false;
        } else {
            let rest = remap(car_speed, st.speed_slow, st.speed_fast, st.steering_rest_rate_slow, st.steering_rest_rate_fast);
            let quick = if physics::vehicle::smooth() { SMOOTH_CENTER_RATE } else { 1.0 };
            c.steering = approach(0.0, c.steering, rest * quick * ft);
        }
        c.boost = 0.0;
        c.handbrake = false;
        c.handbrake_left = false;
        c.handbrake_right = false;
        c.brakepedal = false;
        let mut throttle_on;
        let forward_move = if forward_move.is_finite() { forward_move } else { 0.0 };
        let direction = if forward_move != 0.0 {
            forward_move.signum()
        } else if buttons & IN_FORWARD != 0 {
            1.0
        } else if buttons & IN_BACK != 0 {
            -1.0
        } else {
            0.0
        };
        let throttle_scale = if forward_move == 0.0 {
            1.0
        } else {
            (forward_move.abs() / 400.0).clamp(0.25, 1.0)
        };
        let reduce = |steer: f32| -> f32 {
            if steer == 0.0 {
                return 1.0;
            }
            let r = if car_speed < st.speed_slow { remap(car_speed, 0.0, st.speed_slow, 0.0, st.turn_throttle_reduce_slow) } else { remap(car_speed, st.speed_slow, st.speed_fast, st.turn_throttle_reduce_slow, st.turn_throttle_reduce_fast) };
            (1.0 - r * steer.abs()).max(0.0)
        };
        if direction > 0.0 {
            throttle_on = true;
            if c.throttle < 0.0 {
                c.throttle = 0.0;
            }
            let maxt = max_throttle.max(0.1).min(reduce(c.steering));
            c.throttle = approach(maxt * throttle_scale, c.throttle, ft * throttle_rate);
            if car_sign < 0.0 && has_pedal {
                c.brake = approach(1.0, c.brake, ft * 1.5 * 2.0);
                c.brakepedal = true;
                c.throttle = 0.0;
                throttle_on = false;
            } else {
                c.brake = 0.0;
            }
        } else if direction < 0.0 {
            throttle_on = true;
            if c.throttle > 0.0 {
                c.throttle = 0.0;
            }
            let maxt = max_rev.min(-0.1);
            c.throttle = approach(maxt * throttle_scale, c.throttle, ft * throttle_rate);
            if car_sign > 0.0 && has_pedal {
                c.brake = approach(1.0, c.brake, ft * 1.5);
                c.brakepedal = true;
                c.throttle = 0.0;
                throttle_on = false;
            } else {
                c.brake = 0.0;
            }
        } else {
            throttle_on = false;
            c.throttle = 0.0;
            c.brake = 0.0;
        }
        if buttons & IN_SPEED != 0 && !engine_disabled && throttle_on {
            c.boost = 1.0;
        }
        if buttons & IN_JUMP != 0 && has_pedal {
            c.handbrake = true;
            throttle_on = false;
        }
        if engine_disabled {
            c.throttle = 0.0;
            c.handbrake = true;
            throttle_on = false;
        }
        c.has_brake_pedal = has_pedal;
        v.snd_throttle = throttle_on;
        true
    }

    pub fn vehicles_pre_step(&mut self, dt: f32) {
        if self.vehicles.map.is_empty() {
            return;
        }
        let stale: Vec<usize> = self.vehicles.map.iter().filter(|(i, v)| !self.vehicle_alive(**i, v.serial)).map(|(i, _)| *i).collect();
        for i in stale {
            if let Some(mut v) = self.vehicles.map.remove(&i) {
                if let (Some(c), Some(ph)) = (v.ctrl.as_mut(), self.phys.as_mut()) {
                    c.destroy(&mut ph.world);
                }
            }
        }
        let mut map = std::mem::take(&mut self.vehicles.map);
        let cm = self.collision.clone();
        let cm2 = cm.clone();
        let hit_of = |r: bsp::TraceResult| TraceHit { fraction: if r.startsolid { 0.0 } else { r.fraction }, pos: r.endpos, normal: r.normal, surface: 0, contents: r.contents, body: None };
        let water = move |s: [f32; 3], e: [f32; 3]| -> Option<TraceHit> {
            let cm = cm.as_ref()?;
            let r = cm.trace(s, e, [0.0; 3], [0.0; 3], CONTENTS_WATER);
            if r.startsolid || r.fraction < 1.0 {
                Some(hit_of(r))
            } else {
                None
            }
        };
        let solid = move |s: [f32; 3], e: [f32; 3]| -> Option<TraceHit> {
            let cm = cm2.as_ref()?;
            let r = cm.trace(s, e, [0.0; 3], [0.0; 3], bsp::MASK_SOLID);
            if r.startsolid || r.fraction < 1.0 {
                Some(hit_of(r))
            } else {
                None
            }
        };
        let mut fx: Vec<gmod::engine::EffectCmd> = Vec::new();
        let curtime = self.curtime;
        for (idx, v) in map.iter_mut() {
            let Some(body) = self.phys_body(*idx) else { continue };
            if v.kind == Kind::Jeep && v.driver.is_some() {
                if let (Some(local), Some(cm)) = (v.engine_attach, self.collision.as_ref()) {
                    let (o, a) = self.world_transform(*idx);
                    let p = crate::game::local_to_world(local, o, a);
                    if cm.point_contents(p) & CONTENTS_WATER != 0 {
                        v.engine_enabled = false;
                    } else if !v.engine_enabled {
                        v.engine_enabled = true;
                    }
                }
                if let (Some(ctrl), Some(ph), Some(cm)) = (v.ctrl.as_ref(), self.phys.as_ref(), self.collision.as_ref()) {
                    let n = ctrl.wheel_count();
                    v.wheel_water.resize(n, false);
                    let wheels: Vec<Option<([f32; 3], bool, i32)>> = (0..n)
                        .map(|wi| {
                            ctrl.wheel_contact_point(&ph.world, wi).map(|(pt, _)| {
                                let contents = cm.point_contents(pt);
                                (pt, contents & (CONTENTS_WATER | 0x10) != 0, if contents & 0x10 != 0 { 1 } else { 0 })
                            })
                        })
                        .collect();
                    let any_wet = wheels.iter().flatten().any(|w| w.1);
                    for (wi, w) in wheels.into_iter().enumerate() {
                        let Some((pt, wet, slime)) = w else { continue };
                        let was = v.wheel_water[wi];
                        let fxc = |name: &str, flags: i32| gmod::engine::EffectCmd { name: name.to_string(), origin: pt, normal: [0.0, 0.0, 1.0], angles: [-90.0, 0.0, 0.0], scale: 10.0 + rand::random::<f32>() * 2.0, flags, ..Default::default() };
                        if any_wet {
                            if wet != was {
                                fx.push(fxc("watersplash", 0));
                                fx.push(fxc("waterripple", slime));
                            }
                            if wet && was && v.next_ripple < curtime {
                                v.next_ripple = curtime + 0.1 + rand::random::<f64>() * 0.2;
                                fx.push(fxc("waterripple", slime));
                            }
                        }
                        v.wheel_water[wi] = wet;
                    }
                }
            }
            let Some(ctrl) = v.ctrl.as_mut() else { continue };
            let Some(ph) = self.phys.as_mut() else { continue };
            let has_driver = v.driver.is_some();
            let mut ctl = if has_driver { v.controls } else { VehicleControls { handbrake: !v.handbrake_released, ..Default::default() } };
            if !has_driver {
                if let Some(t) = v.lua_throttle {
                    ctl.throttle = t;
                    if v.kind == Kind::Airboat && t != 0.0 && v.lua_handbrake.is_none() {
                        ctl.handbrake = false;
                    }
                }
                if let Some(s) = v.lua_steering {
                    ctl.steering = s;
                }
            }
            if let Some(h) = v.lua_handbrake {
                ctl.handbrake = if has_driver { ctl.handbrake || h } else { h };
            }
            if v.lua_boost > 0.0 {
                ctl.boost = 1.0;
                v.lua_boost = (v.lua_boost - dt).max(0.0);
            }
            ctrl.engine_disabled = !(v.engine_started && v.engine_enabled) && !(v.kind == Kind::Airboat && !has_driver && v.engine_enabled && (v.lua_throttle.is_some() || v.lua_steering.is_some()));
            ctl.throttle = ctl.throttle.max(v.max_reverse_throttle.min(v.max_throttle)).min(v.max_throttle.max(v.max_reverse_throttle));
            ctl.has_brake_pedal = v.has_brake_pedal;
            if ctrl.engine_disabled {
                ctl.throttle = 0.0;
                ctl.boost = 0.0;
            }
            v.last_ctl = ctl;
            let active = has_driver || ctl.throttle != 0.0 || ctl.steering != 0.0;
            if ph.world.is_asleep(body) && !active {
                let wheel_awake = (0..ctrl.wheel_count()).filter_map(|wi| ctrl.wheel_body(wi)).any(|wb| !ph.world.is_asleep(wb));
                if !wheel_awake {
                    continue;
                }
                ph.world.wake(body);
            }
            if active {
                ph.world.wake(body);
            }
            if ph.world.has_shadow(body) {
                for wi in 0..ctrl.wheel_count() {
                    let Some(wb) = ctrl.wheel_body(wi) else { continue };
                    let Some(wp) = ph.world.get_pos(wb) else { continue };
                    let vp = ph.world.get_velocity_at_point(body, wp).unwrap_or([0.0; 3]);
                    ph.world.set_velocity(wb, vp);
                    if let Some(av) = ph.world.get_angular_velocity(body) {
                        ph.world.set_angular_velocity(wb, av);
                    }
                    ph.world.wake(wb);
                }
                continue;
            }
            let gravity = ctrl.gravity;
            ctrl.update(&mut ph.world, dt, &ctl);
            ctrl.pre_step(&mut ph.world, dt, &SimContext { gravity, water: &water, trace: &solid });
            let vel = ph.world.get_velocity(body).unwrap_or([0.0; 3]);
            let av = ph.world.get_angular_velocity(body).unwrap_or([0.0; 3]);
            let still = vel[0] * vel[0] + vel[1] * vel[1] < 4.0 && vel[2].abs() < 12.0 && av.iter().map(|x| x * x).sum::<f32>() < 4.0;
            if !active && still && ctrl.op.wheels_in_contact as usize == ctrl.wheel_count() {
                v.idle_ticks += 1;
                if v.idle_ticks > 33 {
                    ph.world.set_velocity(body, [0.0; 3]);
                    ph.world.set_angular_velocity(body, [0.0; 3]);
                    for wi in 0..ctrl.wheel_count() {
                        if let Some(wb) = ctrl.wheel_body(wi) {
                            ph.world.set_velocity(wb, [0.0; 3]);
                            ph.world.set_angular_velocity(wb, [0.0; 3]);
                            ph.world.sleep(wb);
                        }
                    }
                    ph.world.sleep(body);
                    v.idle_ticks = 0;
                }
            } else {
                v.idle_ticks = 0;
            }
        }
        self.vehicles.map = map;
        for e in fx {
            self.outbox.push(gmod::engine::EngineCmd::Effect(e));
        }
    }

    fn set_pose(&mut self, idx: usize, poses: &[(String, f32)], refs: &[(String, PoseRef)]) {
        for (name, val) in poses {
            if let Some((_, p)) = refs.iter().find(|(n, _)| n == name) {
                let span = p.end - p.start;
                if span.abs() < 1e-6 {
                    continue;
                }
                let n = ((val - p.start) / span).clamp(0.0, 1.0);
                self.world.set(idx, &format!("m_flPoseParameter.{:03}", p.index), Value::Float(n));
            }
        }
        self.touch_animtime(idx);
    }

    pub fn vehicles_post_step(&mut self) {
        if self.vehicles.map.is_empty() {
            return;
        }
        let mut map = std::mem::take(&mut self.vehicles.map);
        let mut events = Vec::new();
        let np = self.players.len();
        for (idx, v) in map.iter_mut() {
            let idx = *idx;
            if !self.vehicle_alive(idx, v.serial) {
                continue;
            }
            let (pos, ang) = veh_world(self, idx);
            if let Some(d) = v.driver {
                let alive = d >= 1 && d <= np && self.players[d - 1].is_some() && self.world.ents.get(d).map(|e| e.is_some()).unwrap_or(false);
                if !alive {
                    v.driver = None;
                    self.world.set(idx, "m_hPlayer", Value::Int(EHANDLE_INVALID as i32));
                } else if parent_of(&self.world, d) == Some(idx) {
                    let seat = local_to_world(v.seat.0, pos, ang);
                    if let Some(Some(p)) = self.players.get_mut(d - 1) {
                        p.mv.origin = seat;
                        p.mv.velocity = [0.0; 3];
                    }
                    self.sync_player_props(d - 1);
                    if matches!(self.world.get(d, "m_iParentAttachment"), Some(Value::Int(a)) if *a > 0) {
                        self.world.set(d, "m_vecOrigin", Value::Vector([0.0; 3]));
                    }
                }
            }
            if let Some(c) = &v.ctrl {
                let speed_mph = c.op.speed.abs() / MPH_TO_IPS;
                self.world.set(idx, "m_nSpeed", Value::Int(speed_mph.round().clamp(0.0, 255.0) as i32));
                self.world.set(idx, "m_nRPM", Value::Int(c.op.engine_rpm.round().clamp(0.0, 8191.0) as i32));
                self.world.set(idx, "m_flThrottle", Value::Float(v.last_ctl.throttle));
                let boost_left = if c.params.engine.boost_delay > 0.0 { c.op.boost_time_left } else { 0 };
                self.world.set(idx, "m_nBoostTimeLeft", Value::Int(boost_left.clamp(0, 100)));
                let mut poses: Vec<(String, f32)> = Vec::new();
                if let Some(ph) = self.phys.as_ref() {
                    let bang = getv(&self.world, idx, "m_angRotation");
                    let (_, br, bu) = physics::vehicle::angle_basis(bang);
                    for i in 0..c.wheel_count().min(4) {
                        let n = WHEEL_NAMES[i];
                        let Some((lp, wa)) = c.wheel_local_position(&ph.world, i) else { continue };
                        let base = v.wheel_base.get(i).copied().unwrap_or(lp[2]);
                        let total = v.wheel_total.get(i).copied().unwrap_or(0.0);
                        let h = if total > 1e-4 { ((base - lp[2]) / total).max(0.0) } else { 0.0 };
                        poses.push((format!("vehicle_wheel_{n}_height"), h));
                        let (_, wr, _) = physics::vehicle::angle_basis(wa);
                        let wy = [-wr[0], -wr[1], -wr[2]];
                        let ly = -physics::vehicle::dot(wy, br);
                        let lz = physics::vehicle::dot(wy, bu);
                        poses.push((format!("vehicle_wheel_{n}_spin"), -lz.atan2(ly).to_degrees()));
                    }
                }
                let slow = c.params.steering.degrees_slow;
                poses.push(("vehicle_steer".into(), if slow > 0.0 { (c.op.steering_angle / slow).clamp(-1.0, 1.0) } else { v.last_ctl.steering }));
                let maxs = c.params.engine.max_speed.max(1.0);
                poses.push(("vehicle_guage".into(), (c.op.speed.abs() / maxs).clamp(0.0, 1.0)));
                self.set_pose(idx, &poses, &v.poses);
                if v.kind == Kind::Airboat {
                    let vel = self.phys_body(idx).and_then(|b| self.phys.as_ref().and_then(|p| p.world.get_velocity(b))).unwrap_or([0.0; 3]);
                    let (bpos, bang) = (getv(&self.world, idx, "m_vecOrigin"), getv(&self.world, idx, "m_angRotation"));
                    let lv = physics::vehicle::world_to_local([bpos[0] + vel[0], bpos[1] + vel[1], bpos[2] + vel[2]], bpos, bang);
                    self.world.set(idx, "m_vecPhysVelocity", Value::Vector(lv));
                    let (mn, mx) = (getv(&self.world, idx, "m_vecMins"), getv(&self.world, idx, "m_vecMaxs"));
                    let cx = (mn[0] + mx[0]) * 0.5;
                    let cy = (mn[1] + mx[1]) * 0.5;
                    let top = local_to_world([cx, cy, mx[2]], bpos, bang);
                    let bot = local_to_world([cx, cy, mn[2]], bpos, bang);
                    let hx = (mx[0] - mn[0]) * 0.5;
                    let hy = (mx[1] - mn[1]) * 0.5;
                    let mut level = 0;
                    if let Some(cm) = self.collision.as_ref() {
                        let r = cm.trace(top, bot, [-hx, -hy, -0.1], [hx, hy, 0.1], CONTENTS_WATER | 0x10);
                        if r.fraction < 1.0 {
                            self.world.set(idx, "m_nExactWaterLevel", Value::Int(r.endpos[2] as i32));
                            level = if r.contents & 0x10 != 0 { 2 } else { 1 };
                        }
                    }
                    self.world.set(idx, "m_nWaterLevel", Value::Int(level));
                }
            }
        }
        self.vehicles.map = map;
        self.vehicles.events.extend(events);
    }
}

impl crate::server::Server {
    pub fn dispatch_vehicle_events(&mut self) {
        let events = std::mem::take(&mut self.game.lock().vehicles.events);
        if events.is_empty() {
            return;
        }
        let Some(rt) = &self.lua else { return };
        let Ok(f) = gmod::ienv(&rt.lua).get::<mlua::Function>("__lemni_vehicle_impact") else { return };
        for ev in events {
            match ev {
                VehicleEvent::Impact { victim, vehicle, damage, force } => {
                    if let Err(e) = f.call::<()>((victim, vehicle, damage, force[0], force[1], force[2])) {
                        rt.report_error(&e);
                    }
                }
            }
        }
    }
}

fn impact_damage(speed_sqr: f32) -> f32 {
    const TABLE: [(f32, f32); 6] = [(150.0 * 150.0, 5.0), (250.0 * 250.0, 10.0), (450.0 * 450.0, 20.0), (550.0 * 550.0, 30.0), (700.0 * 700.0, 100.0), (1000.0 * 1000.0, 500.0)];
    let mut dmg = 0.0;
    for (s, d) in TABLE {
        if speed_sqr >= s {
            dmg = d;
        }
    }
    if dmg == 0.0 && speed_sqr >= 24.0 * 24.0 {
        dmg = 1.0;
    }
    dmg
}

pub fn veh_get(g: &Game, idx: usize, key: &str) -> Option<EVal> {
    let v = g.vehicles.map.get(&idx).filter(|v| g.world.ents.get(idx).and_then(|e| e.as_ref()).map(|e| e.serial == v.serial).unwrap_or(false));
    if key == "veh_valid" {
        return Some(EVal::Bool(v.is_some()));
    }
    let v = v?;
    let c = v.ctrl.as_ref();
    let (pos, ang) = veh_world(g, idx);
    if let Some(n) = key.strip_prefix("veh_wheel:") {
        let i: usize = n.parse().ok()?;
        let c = c?;
        let ph = g.phys.as_ref()?;
        let axle = i / c.params.wheels_per_axle.max(1) as usize;
        let r = c.params.axles.get(axle).map(|a| a.wheel.radius).unwrap_or(0.0);
        let (lp, _) = c.wheel_local_position(&ph.world, i)?;
        let base = v.wheel_base.get(i).copied().unwrap_or(lp[2]);
        let contact = c.wheel_contact_point(&ph.world, i);
        let cp = contact.map(|(p, _)| p).unwrap_or_else(|| local_to_world(lp, pos, ang));
        let total = v.wheel_total.get(i).copied().unwrap_or(0.0);
        return Some(EVal::Str(format!("{} {} {}|{}|{}|{}|{}|{}|{}", cp[0], cp[1], cp[2], contact.is_some() as i32, base - lp[2], total, contact.map(|(_, m)| m).unwrap_or(0), r, 0)));
    }
    Some(match key {
        "veh_drivable" => EVal::Bool(c.is_some()),
        "veh_speed" => EVal::Float(c.map(|c| c.op.speed.abs() / MPH_TO_IPS).unwrap_or(0.0) as f64),
        "veh_hlspeed" => EVal::Float(c.map(|c| c.op.speed.abs()).unwrap_or(0.0) as f64),
        "veh_speedsigned" => EVal::Float(c.map(|c| c.op.speed).unwrap_or(0.0) as f64),
        "veh_sndthrottle" => EVal::Bool(v.snd_throttle),
        "veh_ctlthrottle" => EVal::Float(v.controls.throttle as f64),
        "veh_maxspeedmph" => EVal::Float(c.map(|c| c.params.engine.max_speed / MPH_TO_IPS).unwrap_or(0.0) as f64),
        "veh_rpm" => EVal::Float(c.map(|c| c.op.engine_rpm).unwrap_or(0.0) as f64),
        "veh_gear" => EVal::Int(c.map(|c| c.op.gear as i64).unwrap_or(0)),
        "veh_throttle" => EVal::Float(c.map(|_| v.last_ctl.throttle).unwrap_or(0.0) as f64),
        "veh_steering" => EVal::Float(c.map(|_| v.last_ctl.steering).unwrap_or(0.0) as f64),
        "veh_steerangle" => EVal::Float(c.map(|c| c.op.steering_angle).unwrap_or(0.0) as f64),
        "veh_maxspeed" => EVal::Float(c.map(|c| c.params.engine.max_speed / MPH_TO_IPS).unwrap_or(0.0) as f64),
        "veh_boosting" => EVal::Bool(c.map(|c| c.is_boosting()).unwrap_or(false)),
        "veh_hasboost" => EVal::Bool(c.map(|c| c.params.engine.boost_delay > 0.0).unwrap_or(false)),
        "veh_engine" => EVal::Bool(v.engine_started),
        "veh_engine_enabled" => EVal::Bool(v.engine_enabled),
        "veh_hasbrakepedal" => EVal::Bool(v.has_brake_pedal),
        "veh_handbrake" => EVal::Bool(c.map(|_| v.last_ctl.handbrake).unwrap_or(true)),
        "veh_inwater" => EVal::Bool(c.map(|c| c.in_water()).unwrap_or(false)),
        "veh_wheelcount" => EVal::Int(c.map(|c| c.wheel_count() as i64).unwrap_or(0)),
        "veh_driver" => EVal::Int(v.driver.map(|d| d as i64).unwrap_or(-1)),
        "veh_kind" => EVal::Str(format!("{:?}", v.kind).to_ascii_lowercase()),
        "veh_script" => EVal::Str(v.script.clone()),
        "veh_sounds" => EVal::Str(sounds_to_kv(&v.sounds)),
        "veh_params" => EVal::Str(c.map(|c| params_to_kv(&c.params)).unwrap_or_default()),
        "veh_seat" => EVal::Vec(local_to_world(v.seat.0, pos, ang)),
        "veh_seatlocal" => EVal::Vec(v.seat.0),
        "veh_seatang" => EVal::Vec(v.seat.1),
        "veh_opparams" => {
            let Some(c) = c else { return Some(EVal::Str(String::new())) };
            let o = &c.op;
            EVal::Str(format!(
                "speed={}\nsteeringAngle={}\nwheelsInContact={}\nRPM={}\ngear={}\nboostDelay={}\nboostTimeLeft={}\nskidSpeed={}\nskidMaterial={}\nisTorqueBoosting={}\n",
                o.speed, o.steering_angle, o.wheels_in_contact, o.engine_rpm, o.gear, o.boost_delay, o.boost_time_left, o.skid_speed, o.skid_material, o.is_torque_boosting as i32
            ))
        }
        _ => return None,
    })
}

pub fn veh_set(g: &mut Game, idx: usize, key: &str, val: EVal) -> bool {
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
    if key == "veh_init" {
        let script = match &val {
            EVal::Str(s) => s.clone(),
            _ => String::new(),
        };
        return g.vehicle_init(idx, &script);
    }
    let serial = g.world.ents.get(idx).and_then(|e| e.as_ref()).map(|e| e.serial);
    let handle_of = |g: &Game, i: usize| g.handle(i) as i32;
    if key == "veh_driver" {
        let d = match val {
            EVal::Int(i) if i > 0 => Some(i as usize),
            _ => None,
        };
        let h = d.map(|d| handle_of(g, d)).unwrap_or(EHANDLE_INVALID as i32);
        let Some(v) = g.vehicles.map.get_mut(&idx).filter(|v| Some(v.serial) == serial) else { return false };
        v.driver = d;
        v.controls = VehicleControls { handbrake: d.is_none(), ..Default::default() };
        v.handbrake_released = false;
        v.lua_handbrake = None;
        v.last_ctl.handbrake = d.is_none();
        let entering = d.is_some();
        if let (Some(c), Some(ph)) = (v.ctrl.as_mut(), g.phys.as_mut()) {
            if entering && !c.occupied {
                c.on_vehicle_enter(&mut ph.world);
            } else if !entering && c.occupied {
                c.on_vehicle_exit(&mut ph.world);
            }
        }
        g.world.set(idx, "m_hPlayer", Value::Int(h));
        if let Some(b) = g.phys_body(idx) {
            if let Some(p) = g.phys.as_mut() {
                p.world.wake(b);
            }
        }
        return true;
    }
    let Some(v) = g.vehicles.map.get_mut(&idx).filter(|v| Some(v.serial) == serial) else { return false };
    if let Some(n) = key.strip_prefix("veh_springlength:") {
        let i: usize = n.parse().unwrap_or(usize::MAX);
        if let Some(c) = v.ctrl.as_mut().filter(|c| i < c.wheel_count()) {
            c.set_spring_length(i, num(&val).max(0.0));
            return true;
        }
        return false;
    }
    if let Some(n) = key.strip_prefix("veh_wheelfriction:") {
        let i: usize = n.parse().unwrap_or(usize::MAX);
        if let Some(c) = v.ctrl.as_mut().filter(|c| i < c.wheel_count()) {
            c.set_wheel_friction(i, num(&val).max(0.0));
            return true;
        }
        return false;
    }
    match key {
        "veh_engine" => v.engine_started = truthy(&val) && v.engine_enabled,
        "veh_engine_enabled" => {
            v.engine_enabled = truthy(&val);
            if !v.engine_enabled {
                v.engine_started = false;
            }
        }
        "veh_handbrake" => {
            v.lua_handbrake = Some(truthy(&val));
            v.handbrake_released = !truthy(&val);
        }
        "veh_release_handbrake" => {
            v.lua_handbrake = None;
            v.handbrake_released = true;
            v.controls.handbrake = false;
        }
        "veh_throttle" => v.lua_throttle = Some(num(&val).clamp(-1.0, 1.0)),
        "veh_steering" => v.lua_steering = Some(num(&val).clamp(-1.0, 1.0)),
        "veh_boost" => v.lua_boost = num(&val).max(0.0),
        "veh_maxthrottle" => {
            v.max_throttle = num(&val).clamp(0.0, 1.0);
        }
        "veh_maxreversethrottle" => {
            v.max_reverse_throttle = num(&val).clamp(-1.0, 0.0);
        }
        "veh_hasbrakepedal" => {
            v.has_brake_pedal = truthy(&val);
        }
        "veh_params" => {
            let EVal::Str(s) = &val else { return false };
            let Some(c) = v.ctrl.as_mut() else { return false };
            let mut p = c.params.clone();
            kv_to_params(&mut p, s);
            let mass = p.body.mass_override;
            let com = p.body.mass_center_override;
            c.params = p;
            c.reload_data();
            if let (Some(b), Some(ph)) = (g.phys_body(idx), g.phys.as_mut()) {
                set_body_mass_properties(&mut ph.world, b, mass, if com != [0.0; 3] { Some(com) } else { None });
            }
            return true;
        }
        _ => return false,
    }
    true
}
