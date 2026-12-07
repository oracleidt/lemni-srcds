use crate::game::Game;
use gmod::engine::EVal;
use mdl::math::{Mat, V3};
use mdl::studio::{BoneManipulation, Hdr, HdrSource, Layer, SetupInput, Studio, BONE_USED_BY_ATTACHMENT, BONE_USED_BY_HITBOX, MAXSTUDIOPOSEPARAM, MAX_OVERLAYS, STUDIO_LOOPING};
use sendtable::Value;
use std::collections::HashMap;
use std::sync::Arc;

pub const ANIM_LAYER_ACTIVE: i32 = 0x0001;
pub const ANIM_LAYER_AUTOKILL: i32 = 0x0002;
pub const ANIM_LAYER_KILLME: i32 = 0x0004;
pub const ANIM_LAYER_DONTRESTORE: i32 = 0x0008;
pub const ANIM_LAYER_DYING: i32 = 0x0020;
const MAX_ANIMTIME_INTERVAL: f64 = 0.2;

#[derive(Debug, Clone, Copy)]
pub struct Overlay {
    pub flags: i32,
    pub finished: bool,
    pub looping: bool,
    pub sequence: i32,
    pub cycle: f32,
    pub prev_cycle: f32,
    pub weight: f32,
    pub rate: f32,
    pub blend_in: f32,
    pub blend_out: f32,
    pub kill_rate: f32,
    pub kill_delay: f32,
    pub activity: i32,
    pub priority: i32,
    pub order: i32,
    pub last_access: f64,
    pub last_event_check: f32,
}

impl Overlay {
    pub fn new(curtime: f64) -> Self {
        Overlay {
            flags: 0,
            finished: false,
            looping: false,
            sequence: 0,
            cycle: 0.0,
            prev_cycle: 0.0,
            weight: 0.0,
            rate: 1.0,
            blend_in: 0.0,
            blend_out: 0.0,
            kill_rate: 100.0,
            kill_delay: 0.0,
            activity: -1,
            priority: 0,
            order: MAX_OVERLAYS as i32,
            last_access: curtime,
            last_event_check: 0.0,
        }
    }
    pub fn active(&self) -> bool {
        self.flags & ANIM_LAYER_ACTIVE != 0
    }
    fn autokill(&self) -> bool {
        self.flags & ANIM_LAYER_AUTOKILL != 0
    }
    fn killme(&self) -> bool {
        self.flags & ANIM_LAYER_KILLME != 0
    }
    fn dying(&self) -> bool {
        self.flags & ANIM_LAYER_DYING != 0
    }
}

pub struct AnimEnt {
    pub serial: u32,
    pub model: String,
    pub sequence: i32,
    pub cycle: f32,
    pub rate: f32,
    pub pose: [f32; MAXSTUDIOPOSEPARAM],
    pub anim_time: f64,
    pub prev_anim_time: f64,
    pub seq_finished: bool,
    pub seq_loops: bool,
    pub layers: Vec<Overlay>,
    pub render: Option<V3>,
    pub simtime: f64,
    pub size: Option<(V3, V3)>,
    pub mi: i32,
}

impl AnimEnt {
    fn new(serial: u32) -> Self {
        AnimEnt {
            serial,
            model: String::new(),
            sequence: 0,
            cycle: 0.0,
            rate: 1.0,
            pose: [0.0; MAXSTUDIOPOSEPARAM],
            anim_time: 0.0,
            prev_anim_time: 0.0,
            seq_finished: false,
            seq_loops: false,
            layers: Vec::new(),
            render: None,
            simtime: 0.0,
            size: None,
            mi: i32::MIN,
        }
    }
}

#[derive(Default)]
pub struct ModelCache {
    hdrs: HashMap<String, Option<Arc<Hdr>>>,
    studios: HashMap<String, Option<Arc<Studio>>>,
}

#[derive(Default)]
pub struct AnimStore {
    pub ents: rustc_hash::FxHashMap<usize, AnimEnt>,
    pub models: parking_lot::Mutex<ModelCache>,
    pub bone_cache: parking_lot::Mutex<rustc_hash::FxHashMap<usize, (f64, u32, String, Arc<Vec<Mat>>)>>,
    pub stats_setups: std::sync::atomic::AtomicU64,
    pub stats_ns: std::sync::atomic::AtomicU64,
    pub last_layer: i32,
    pub pstate: rustc_hash::FxHashMap<usize, PAState>,
    pub by_mi: parking_lot::Mutex<rustc_hash::FxHashMap<i32, Option<Arc<Studio>>>>,
}

#[derive(Default, Clone, Copy)]
pub struct PAState {
    pub serial: u32,
    pub live: bool,
    pub poseinit: bool,
    pub aimpitch: i32,
    pub aimyaw: i32,
    pub estyaw: f32,
    pub goalfeet: f32,
    pub curfeet: f32,
    pub lastaimturn_pp: f32,
    pub lastaimturn: f32,
}

fn anorm(a: f32) -> f32 {
    let mut a = a % 360.0;
    if a > 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}

fn converge_yaw(goal: f32, rate: f32, dt: f32, cur: f32) -> f32 {
    let d = goal - cur;
    let dabs = d.abs();
    let d = anorm(d);
    let scale = (dabs / 60.0).clamp(0.01, 1.0);
    let y = rate * dt * scale;
    let cur = if dabs < y { goal } else { cur + y * if d < 0.0 { -1.0 } else { 1.0 } };
    anorm(cur)
}

fn pstate(g: &mut Game, idx: usize) -> Option<PAState> {
    let serial = g.world.ents.get(idx)?.as_ref()?.serial;
    let s = g.anim.pstate.entry(idx).or_default();
    if s.serial != serial || !s.live {
        *s = PAState { serial, live: true, aimpitch: -1, aimyaw: -1, ..Default::default() };
    }
    Some(*s)
}

pub fn anim_op(g: &mut Game, idx: usize, op: u32, a: &[f64]) -> Vec<f64> {
    let arg = |i: usize| a.get(i).copied().unwrap_or(0.0);
    match op {
        0 => {
            if g.world.ents.get(idx).and_then(|e| e.as_ref()).is_none() {
                return vec![0.0];
            }
            g.anim_frame_advance(idx);
            let now = g.anim_curtime();
            if let Some(e) = g.anim_ent(idx) {
                e.simtime = now;
            }
            if g.studio_for(idx).map(|s| s.num_bones()).unwrap_or(0) == 0 {
                return vec![0.0];
            }
            if geti(g, idx, "m_fEffects").unwrap_or(0) & 32 != 0 {
                return vec![1.0];
            }
            let alive = geti(g, idx, "m_lifeState").unwrap_or(0) == 0;
            if !alive && arg(0) == 0.0 {
                return vec![1.0];
            }
            vec![2.0]
        }
        1 => anim_tick(g, idx, arg(0), arg(1), arg(2) != 0.0, arg(3), arg(4), arg(5) != 0.0).map(|v| vec![v]).unwrap_or_default(),
        3 => {
            let slot = arg(0) as i64;
            let now = g.anim_curtime();
            let ok = {
                let Some(e) = g.anim_ent(idx) else { return Vec::new() };
                if slot < 0 || slot as usize >= e.layers.len() {
                    false
                } else {
                    let la = &mut e.layers[slot as usize];
                    la.activity = arg(1) as i32;
                    la.order = slot as i32;
                    la.priority = 0;
                    la.cycle = arg(3) as f32;
                    la.last_access = now;
                    la.prev_cycle = 0.0;
                    la.rate = 1.0;
                    la.sequence = arg(2) as i32;
                    la.weight = 1.0;
                    la.blend_in = 0.0;
                    la.blend_out = 0.0;
                    la.finished = false;
                    la.last_event_check = arg(5) as f32;
                    la.looping = false;
                    let mut fl = la.flags;
                    if arg(4) != 0.0 {
                        fl |= ANIM_LAYER_AUTOKILL;
                    } else {
                        fl &= !ANIM_LAYER_AUTOKILL;
                    }
                    la.flags = fl | ANIM_LAYER_ACTIVE;
                    true
                }
            };
            if ok {
                g.anim_invalidate_bones(idx);
            }
            Vec::new()
        }
        2 => {
            if let Some(mut s) = pstate(g, idx) {
                s.lastaimturn_pp = 0.0;
                g.anim.pstate.insert(idx, s);
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn anim_tick(g: &mut Game, idx: usize, eyeyaw_raw: f64, eyepitch_raw: f64, inveh: bool, dt: f64, ct: f64, slam: bool) -> Option<f64> {
    let (eyeyaw_raw, eyepitch_raw, dt, ct) = (eyeyaw_raw as f32, eyepitch_raw as f32, dt as f32, ct as f32);
    let mut s = pstate(g, idx)?;
    let st = g.studio_for(idx)?;
    let npose = st.poses.len().min(MAXSTUDIOPOSEPARAM);
    let orig = g.anim_poses(idx);
    let mut pose = orig;
    let seq = g.anim_seq(idx);
    let scale = g.anim_model_scale(idx);
    let eyeyaw = anorm(eyeyaw_raw);
    let eyepitch = anorm(eyepitch_raw);
    let mx = st.find_pose_param("move_x");
    let my = st.find_pose_param("move_y");
    let getp = |pose: &[f32; MAXSTUDIOPOSEPARAM], p: i32| if p < 0 || p as usize >= MAXSTUDIOPOSEPARAM { 0.0 } else { st.get_pose_parameter(p, pose[p as usize]) };
    let setp = |pose: &mut [f32; MAXSTUDIOPOSEPARAM], p: i32, v: f32| {
        if p >= 0 && (p as usize) < npose {
            pose[p as usize] = st.set_pose_parameter(p, v).0;
        }
    };
    let gspeed = |pose: &[f32; MAXSTUDIOPOSEPARAM]| st.ground_speed(seq, pose) * scale;
    {
        let px = getp(&pose, mx);
        let py = getp(&pose, my);
        let d = px.abs().max(py.abs());
        let (nx, ny) = if d == 0.0 { (1.0, 0.0) } else { (px / d, py / d) };
        setp(&mut pose, mx, nx);
        setp(&mut pose, my, ny);
        setp(&mut pose, mx, px);
        setp(&mut pose, my, py);
    }
    if !s.poseinit {
        s.poseinit = true;
        s.aimpitch = st.find_pose_param("aim_pitch");
        s.aimyaw = st.find_pose_param("aim_yaw");
    }
    let vel = |g: &Game, n: &str| getf(g, idx, n).unwrap_or(0.0);
    let (vx, vy, vz) = (vel(g, "m_vecVelocity[0]"), vel(g, "m_vecVelocity[1]"), vel(g, "m_vecVelocity[2]"));
    let angles = g.get_angles(idx);
    if dt != 0.0 {
        if vx == 0.0 && vy == 0.0 {
            let mut d = anorm(angles[1] - s.estyaw);
            if dt < 0.25 {
                d = d * dt * 4.0;
            } else {
                d *= dt;
            }
            s.estyaw += d;
        } else {
            s.estyaw = (vy.atan2(vx) * 180.0 / std::f32::consts::PI).clamp(-180.0, 180.0);
        }
    }
    let mut yaw = anorm(-(anorm(eyeyaw) - s.estyaw));
    let speed2 = (vx * vx + vy * vy).sqrt();
    if speed2 > 0.5 {
        if slam {
            let mut sign = 1.0;
            if yaw < 0.0 {
                sign = -1.0;
                yaw = -yaw;
            }
            yaw = if yaw < 23.0 {
                0.0
            } else if yaw < 67.0 {
                45.0
            } else if yaw < 113.0 {
                90.0
            } else if yaw < 157.0 {
                135.0
            } else {
                180.0
            };
            yaw *= sign;
        }
        let mut x = (yaw * (std::f32::consts::PI / 180.0)).cos();
        let mut y = -(yaw * (std::f32::consts::PI / 180.0)).sin();
        let inv = x.abs().max(y.abs());
        if inv != 0.0 {
            x /= inv;
            y /= inv;
        }
        setp(&mut pose, mx, x);
        setp(&mut pose, my, y);
        let maxs = gspeed(&pose);
        if maxs > speed2 {
            x = x * speed2 / maxs;
            y = y * speed2 / maxs;
        }
        setp(&mut pose, mx, x);
        setp(&mut pose, my, y);
    } else {
        setp(&mut pose, mx, 0.0);
        setp(&mut pose, my, 0.0);
    }
    let ap = st.find_pose_param("aim_pitch");
    setp(&mut pose, s.aimpitch, eyepitch);
    setp(&mut pose, ap, eyepitch);
    let speed3 = (vx * vx + vy * vy + vz * vz).sqrt();
    if inveh || speed3 > 1.0 {
        s.goalfeet = eyeyaw;
    } else if s.lastaimturn_pp <= 0.0 {
        s.goalfeet = eyeyaw;
        s.curfeet = eyeyaw;
        s.lastaimturn_pp = ct;
    } else {
        let d = anorm(s.goalfeet - eyeyaw);
        if d.abs() > 45.0 {
            s.goalfeet += if d > 0.0 { -45.0 } else { 45.0 };
        }
    }
    s.goalfeet = anorm(s.goalfeet);
    if s.goalfeet != s.curfeet {
        s.curfeet = converge_yaw(s.goalfeet, 720.0, dt, s.curfeet);
        s.lastaimturn = ct;
    }
    let aim = anorm(eyeyaw - s.curfeet);
    let ay = st.find_pose_param("aim_yaw");
    setp(&mut pose, s.aimyaw, aim);
    setp(&mut pose, ay, aim);
    let maxspeed = gspeed(&pose);
    for i in 0..npose {
        if pose[i].to_bits() != orig[i].to_bits() {
            g.anim_set_pose_norm(idx, i, pose[i]);
        }
    }
    let parent_valid = match g.world.get(idx, "moveparent") {
        Some(Value::Int(h)) => crate::game::idx_of_handle(*h).map(|pi| pi > 0 && g.world.ents.get(pi).and_then(|e| e.as_ref()).is_some()).unwrap_or(false),
        _ => false,
    };
    let alive = geti(g, idx, "m_lifeState").unwrap_or(0) == 0;
    let render = if !parent_valid && alive { [0.0, s.curfeet, 0.0] } else { angles };
    if !parent_valid && alive && angles[1].to_bits() != s.curfeet.to_bits() {
        g.set_player_angles(idx, [angles[0], s.curfeet, angles[2]]);
    }
    if let Some(e) = g.anim_ent(idx) {
        e.render = Some(render);
    }
    g.anim.pstate.insert(idx, s);
    Some(maxspeed as f64)
}

struct Src<'a> {
    vfs: &'a vfs::Vfs,
    cache: &'a mut HashMap<String, Option<Arc<Hdr>>>,
}

fn norm(p: &str) -> String {
    p.to_ascii_lowercase().replace('\\', "/")
}

fn load_hdr(vfs: &vfs::Vfs, path: &str) -> Option<Arc<Hdr>> {
    let data = vfs.read(path, vfs::PathId::Game)?;
    let mut h = Hdr::parse(data)?;
    if h.wants_ani() {
        let ani = norm(&h.animblock_name);
        if let Some((m, cand)) = vfs.locate(&ani, vfs::PathId::Game) {
            h.ani_blocks = (0..h.animblocks.len()).map(|_| std::sync::OnceLock::new()).collect();
            h.ani_loader = mdl::studio::AniSrc(Some(std::sync::Arc::new(move |off, len| m.read_range(&cand, off, len))));
        }
    }
    Some(Arc::new(h))
}

impl ModelCache {
    pub fn len(&self) -> usize {
        self.studios.len().max(self.hdrs.len())
    }

    pub fn retain_used(&mut self, used: &std::collections::HashSet<String>) {
        self.studios.retain(|k, _| used.contains(k));
        self.hdrs.retain(|k, _| used.contains(k));
    }

    fn hdr(&mut self, vfs: &vfs::Vfs, path: &str) -> Option<Arc<Hdr>> {
        let key = norm(path);
        if let Some(h) = self.hdrs.get(&key) {
            return h.clone();
        }
        let h = load_hdr(vfs, &key);
        self.hdrs.insert(key, h.clone());
        h
    }

    pub fn studio(&mut self, vfs: &vfs::Vfs, path: &str) -> Option<Arc<Studio>> {
        let key = norm(path);
        if let Some(s) = self.studios.get(&key) {
            return s.clone();
        }
        let root = self.hdr(vfs, &key);
        let st = root.map(|root| {
            let mut src = Src { vfs, cache: &mut self.hdrs };
            Arc::new(Studio::build(root, &mut src))
        });
        self.studios.insert(key, st.clone());
        st
    }
}

impl HdrSource for Src<'_> {
    fn hdr(&mut self, path: &str) -> Option<Arc<Hdr>> {
        let key = norm(path);
        let h = match self.cache.get(&key) {
            Some(h) => h.clone(),
            None => {
                let h = load_hdr(self.vfs, &key);
                self.cache.insert(key.clone(), h.clone());
                h
            }
        };
        if h.is_some() || key == "models/error.mdl" {
            return h;
        }
        self.hdr("models/error.mdl")
    }
}

fn geti(g: &Game, idx: usize, n: &str) -> Option<i32> {
    match g.world.get(idx, n) {
        Some(Value::Int(v)) => Some(*v),
        _ => None,
    }
}

fn getf(g: &Game, idx: usize, n: &str) -> Option<f32> {
    match g.world.get(idx, n) {
        Some(Value::Float(v)) => Some(*v),
        Some(Value::Int(v)) => Some(*v as f32),
        _ => None,
    }
}

fn getv(g: &Game, idx: usize, n: &str) -> V3 {
    match g.world.get(idx, n) {
        Some(Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

pub struct AnimIdx {
    seq: Option<usize>,
    cycle: Option<usize>,
    rate: Option<usize>,
    pose: [Option<usize>; MAXSTUDIOPOSEPARAM],
    seq_all: Vec<usize>,
    cycle_all: Vec<usize>,
    rate_all: Vec<usize>,
    pose_all: Vec<Vec<usize>>,
}

fn anim_index(w: &world::World) -> &'static Vec<AnimIdx> {
    static AIDX: std::sync::OnceLock<Vec<AnimIdx>> = std::sync::OnceLock::new();
    AIDX.get_or_init(|| {
        w.reg
            .classes
            .iter()
            .map(|c| {
                let one = |n: &str| c.index.get(n).copied();
                let all = |n: &str| c.all_index.get(n).cloned().unwrap_or_default();
                let mut pose = [None; MAXSTUDIOPOSEPARAM];
                let mut pose_all = Vec::with_capacity(MAXSTUDIOPOSEPARAM);
                for i in 0..MAXSTUDIOPOSEPARAM {
                    pose[i] = one(POSE_KEYS[i]);
                    pose_all.push(all(POSE_KEYS[i]));
                }
                AnimIdx { seq: one("m_nSequence"), cycle: one("m_flCycle"), rate: one("m_flPlaybackRate"), pose, seq_all: all("m_nSequence"), cycle_all: all("m_flCycle"), rate_all: all("m_flPlaybackRate"), pose_all }
            })
            .collect()
    })
}

pub const POSE_KEYS: [&str; MAXSTUDIOPOSEPARAM] = ["m_flPoseParameter.000", "m_flPoseParameter.001", "m_flPoseParameter.002", "m_flPoseParameter.003", "m_flPoseParameter.004", "m_flPoseParameter.005", "m_flPoseParameter.006", "m_flPoseParameter.007", "m_flPoseParameter.008", "m_flPoseParameter.009", "m_flPoseParameter.010", "m_flPoseParameter.011", "m_flPoseParameter.012", "m_flPoseParameter.013", "m_flPoseParameter.014", "m_flPoseParameter.015", "m_flPoseParameter.016", "m_flPoseParameter.017", "m_flPoseParameter.018", "m_flPoseParameter.019", "m_flPoseParameter.020", "m_flPoseParameter.021", "m_flPoseParameter.022", "m_flPoseParameter.023"];

pub fn pose_key(i: usize) -> &'static str {
    POSE_KEYS[i]
}

impl Game {
    pub fn anim_curtime(&self) -> f64 {
        self.curtime
    }

    pub fn is_player_index(&self, idx: usize) -> bool {
        idx >= 1 && idx <= self.players.len() && self.players[idx - 1].is_some()
    }

    pub fn studio_for(&self, idx: usize) -> Option<Arc<Studio>> {
        let mi = self.world.model_index(idx)?;
        if mi <= 0 {
            return None;
        }
        if let Some(v) = self.anim.by_mi.lock().get(&mi) {
            return v.clone();
        }
        let r = self.studio_for_slow(idx);
        self.anim.by_mi.lock().insert(mi, r.clone());
        r
    }

    fn studio_for_slow(&self, idx: usize) -> Option<Arc<Studio>> {
        let model = self.model_name(idx)?;
        if !model.to_ascii_lowercase().ends_with(".mdl") {
            return None;
        }
        let vfs = self.vfs.clone()?;
        self.anim.models.lock().studio(&vfs, &model)
    }

    pub fn anim_ent(&mut self, idx: usize) -> Option<&mut AnimEnt> {
        let serial = self.world.ents.get(idx)?.as_ref()?.serial;
        let mi = self.world.model_index(idx).unwrap_or(0);
        let fast = matches!(self.anim.ents.get(&idx), Some(e) if e.serial == serial && e.mi == mi);
        if fast {
            return self.anim.ents.get_mut(&idx);
        }
        let model = self.model_name(idx).unwrap_or_default();
        if !matches!(self.anim.ents.get(&idx), Some(e) if e.serial == serial) {
            let d = AnimEnt::new(serial);
            self.world.hot_anim(idx, d.sequence, d.rate);
        }
        let e = self.anim.ents.entry(idx).or_insert_with(|| AnimEnt::new(serial));
        if e.serial != serial {
            *e = AnimEnt::new(serial);
        }
        e.mi = mi;
        if e.model != model {
            e.model = model;
            e.pose = [0.0; MAXSTUDIOPOSEPARAM];
            self.anim.bone_cache.lock().remove(&idx);
            let st = {
                let vfs = self.vfs.clone();
                vfs.and_then(|v| if e.model.to_ascii_lowercase().ends_with(".mdl") { self.anim.models.lock().studio(&v, &e.model) } else { None })
            };
            if let Some(st) = st {
                for i in 0..st.poses.len().min(MAXSTUDIOPOSEPARAM) {
                    e.pose[i] = st.set_pose_parameter(i as i32, 0.0).0;
                }
            }
        }
        Some(e)
    }

    pub fn anim_ent_ref(&self, idx: usize) -> Option<&AnimEnt> {
        let serial = self.world.ents.get(idx)?.as_ref()?.serial;
        self.anim.ents.get(&idx).filter(|e| e.serial == serial)
    }

    fn aidx(&self, idx: usize) -> Option<(&'static AnimIdx, &world::Ent)> {
        let e = self.world.ents.get(idx)?.as_ref()?;
        anim_index(&self.world).get(e.class).map(|a| (a, e))
    }

    fn has_world_anim(&self, idx: usize) -> bool {
        match self.aidx(idx) {
            Some((a, e)) => a.seq.and_then(|p| e.values.get(p)).is_some_and(|v| matches!(v, Value::Int(_))),
            None => false,
        }
    }

    pub fn anim_seq(&self, idx: usize) -> i32 {
        if let Some((a, e)) = self.aidx(idx) {
            if let Some(Value::Int(v)) = a.seq.and_then(|p| e.values.get(p)) {
                return *v;
            }
        }
        self.anim_ent_ref(idx).map(|e| e.sequence).unwrap_or(0)
    }

    pub fn anim_cycle(&self, idx: usize) -> f32 {
        if let Some((a, e)) = self.aidx(idx) {
            match a.cycle.and_then(|p| e.values.get(p)) {
                Some(Value::Float(v)) => return *v,
                Some(Value::Int(v)) => return *v as f32,
                _ => {}
            }
        }
        self.anim_ent_ref(idx).map(|e| e.cycle).unwrap_or(0.0)
    }

    pub fn anim_rate(&self, idx: usize) -> f32 {
        if let Some((a, e)) = self.aidx(idx) {
            match a.rate.and_then(|p| e.values.get(p)) {
                Some(Value::Float(v)) => return *v,
                Some(Value::Int(v)) => return *v as f32,
                _ => {}
            }
        }
        self.anim_ent_ref(idx).map(|e| e.rate).unwrap_or(1.0)
    }

    pub fn anim_poses(&self, idx: usize) -> [f32; MAXSTUDIOPOSEPARAM] {
        let mut out = [0.0f32; MAXSTUDIOPOSEPARAM];
        if let Some((a, e)) = self.aidx(idx) {
            if a.pose[0].and_then(|p| e.values.get(p)).is_some() {
                for (i, v) in out.iter_mut().enumerate() {
                    *v = match a.pose[i].and_then(|p| e.values.get(p)) {
                        Some(Value::Float(f)) => *f,
                        Some(Value::Int(n)) => *n as f32,
                        _ => 0.0,
                    };
                }
                return out;
            }
        }
        if let Some(e) = self.anim_ent_ref(idx) {
            out = e.pose;
        }
        out
    }

    fn aset(&mut self, idx: usize, list: &[usize], v: Value) {
        if let [p] = list {
            self.world.set_index(idx, *p, v);
        } else {
            for &p in list {
                self.world.set_index(idx, p, v.clone());
            }
        }
    }

    pub fn anim_set_seq(&mut self, idx: usize, seq: i32) {
        if self.has_world_anim(idx) {
            if let Some((a, _)) = self.aidx(idx) {
                let a: &'static AnimIdx = a;
                self.aset(idx, &a.seq_all, Value::Int(seq));
            }
        } else if let Some(e) = self.anim_ent(idx) {
            e.sequence = seq;
            let r = e.rate;
            self.world.hot_anim(idx, seq, r);
        }
    }

    pub fn anim_set_cycle(&mut self, idx: usize, c: f32) {
        let a = self.aidx(idx).filter(|(a, e)| matches!(a.cycle.and_then(|p| e.values.get(p)), Some(Value::Float(_)) | Some(Value::Int(_)))).map(|(a, _)| a);
        if let Some(a) = a {
            self.aset(idx, &a.cycle_all, Value::Float(c));
        } else if let Some(e) = self.anim_ent(idx) {
            e.cycle = c;
        }
    }

    pub fn anim_set_rate(&mut self, idx: usize, r: f32) {
        let a = self.aidx(idx).filter(|(a, e)| matches!(a.rate.and_then(|p| e.values.get(p)), Some(Value::Float(_)) | Some(Value::Int(_)))).map(|(a, _)| a);
        if let Some(a) = a {
            self.aset(idx, &a.rate_all, Value::Float(r));
        } else if let Some(e) = self.anim_ent(idx) {
            e.rate = r;
            let s = e.sequence;
            self.world.hot_anim(idx, s, r);
        }
    }

    pub fn anim_set_pose_norm(&mut self, idx: usize, i: usize, v: f32) {
        if i >= MAXSTUDIOPOSEPARAM {
            return;
        }
        let a = self.aidx(idx).filter(|(a, e)| a.pose[0].and_then(|p| e.values.get(p)).is_some()).map(|(a, _)| a);
        if let Some(a) = a {
            self.aset(idx, &a.pose_all[i], Value::Float(v));
        } else if let Some(e) = self.anim_ent(idx) {
            e.pose[i] = v;
        }
    }

    pub fn anim_get_pose(&self, idx: usize, i: i32) -> f32 {
        let Some(st) = self.studio_for(idx) else { return 0.0 };
        if i < 0 || i as usize >= MAXSTUDIOPOSEPARAM {
            return 0.0;
        }
        st.get_pose_parameter(i, self.anim_poses(idx)[i as usize])
    }

    pub fn anim_set_pose(&mut self, idx: usize, i: i32, value: f32) -> f32 {
        let Some(st) = self.studio_for(idx) else { return 0.0 };
        if i < 0 || i as usize >= MAXSTUDIOPOSEPARAM || i as usize >= st.poses.len() {
            return 0.0;
        }
        let (ctl, ranged) = st.set_pose_parameter(i, value);
        self.anim_set_pose_norm(idx, i as usize, ctl);
        ranged
    }

    pub fn anim_get_poses_n(&self, idx: usize, out: &mut [f32]) -> usize {
        let Some(st) = self.studio_for(idx) else { return 0 };
        let n = st.poses.len().min(MAXSTUDIOPOSEPARAM).min(out.len());
        let raw = self.anim_poses(idx);
        for i in 0..n {
            out[i] = st.get_pose_parameter(i as i32, raw[i]);
        }
        n
    }

    pub fn anim_set_poses_n(&mut self, idx: usize, vals: &[f32]) {
        let Some(st) = self.studio_for(idx) else { return };
        let n = st.poses.len().min(MAXSTUDIOPOSEPARAM).min(vals.len());
        let world_pose = self.world.get(idx, "m_flPoseParameter.000").is_some();
        let mut ctl = [0.0f32; MAXSTUDIOPOSEPARAM];
        for i in 0..n {
            ctl[i] = st.set_pose_parameter(i as i32, vals[i]).0;
        }
        if world_pose {
            for i in 0..n {
                self.world.set(idx, pose_key(i), Value::Float(ctl[i]));
            }
        } else if let Some(e) = self.anim_ent(idx) {
            e.pose[..n].copy_from_slice(&ctl[..n]);
        }
    }

    pub fn anim_simtime(&self, idx: usize) -> f64 {
        self.anim_ent_ref(idx).map(|e| e.simtime).unwrap_or(0.0)
    }

    pub fn anim_seq_cycle_rate(&self, st: &Studio, idx: usize, seq: i32) -> f32 {
        let pose = self.anim_poses(idx);
        st.cps(seq, &pose)
    }

    pub fn anim_reset_sequence(&mut self, idx: usize, seq: i32) {
        let Some(st) = self.studio_for(idx) else { return };
        if st.num_seq() == 0 {
            return;
        }
        let cur = self.anim_seq(idx);
        let cur_loops = st.seqdesc(cur).flags & STUDIO_LOOPING != 0;
        if !cur_loops {
            self.anim_set_cycle(idx, 0.0);
        }
        let changed = seq != cur;
        self.anim_set_seq(idx, seq);
        let loops = st.seqdesc(seq).flags & STUDIO_LOOPING != 0;
        if changed || !cur_loops {
            self.anim_set_rate(idx, 1.0);
            if let Some(e) = self.anim_ent(idx) {
                e.seq_loops = loops;
                e.seq_finished = false;
            }
        }
        self.anim_invalidate_bones(idx);
    }

    pub fn anim_invalidate_bones(&mut self, idx: usize) {
        self.anim.bone_cache.lock().remove(&idx);
    }

    fn anim_invalidate_if_older(&mut self, idx: usize) {
        let now = self.anim_curtime();
        let mut c = self.anim.bone_cache.lock();
        if let Some((t, ..)) = c.get(&idx) {
            if !(now - *t <= 0.0) {
                c.remove(&idx);
            }
        }
    }

    fn studio_frame_advance_internal(&mut self, idx: usize, st: &Studio, delta: f32) {
        let seq = self.anim_seq(idx);
        let mut c = self.anim_cycle(idx) + delta;
        let loops = st.seqdesc(seq).flags & STUDIO_LOOPING != 0;
        let mut finished = false;
        if !(0.0..1.0).contains(&c) {
            if loops {
                c -= (c as i32) as f32;
            } else {
                c = if c < 0.0 { 0.0 } else { 1.0 };
            }
            finished = true;
        } else {
            let lf = st.seqdesc(seq).lastframe;
            let mf = st.max_frame(seq, &self.anim_poses(idx));
            let last = if mf > 0 && lf > 0.0 { lf / mf as f32 } else { 1.0 };
            if c > last {
                finished = true;
            }
        }
        self.anim_set_cycle(idx, c);
        if let Some(e) = self.anim_ent(idx) {
            e.seq_loops = loops;
            if finished {
                e.seq_finished = true;
            }
        }
        self.anim_invalidate_if_older(idx);
    }

    pub fn anim_frame_advance(&mut self, idx: usize) {
        let Some(st) = self.studio_for(idx) else { return };
        if st.num_seq() == 0 {
            return;
        }
        let now = self.anim_curtime();
        let (anim_time, prev) = {
            let Some(e) = self.anim_ent(idx) else { return };
            (e.anim_time, e.prev_anim_time)
        };
        let advance = if anim_time < now { (now - anim_time).clamp(0.0, MAX_ANIMTIME_INTERVAL) } else { (anim_time - prev).clamp(0.0, MAX_ANIMTIME_INTERVAL) };
        if let Some(e) = self.anim_ent(idx) {
            if e.prev_anim_time == 0.0 {
                e.prev_anim_time = e.anim_time;
            }
        }
        let interval = (now - anim_time).clamp(0.0, MAX_ANIMTIME_INTERVAL);
        if interval > 0.001 {
            if let Some(e) = self.anim_ent(idx) {
                e.prev_anim_time = e.anim_time;
                e.anim_time = now;
            }
            let seq = self.anim_seq(idx);
            let rate = self.anim_seq_cycle_rate(&st, idx, seq) * self.anim_rate(idx);
            self.studio_frame_advance_internal(idx, &st, (interval as f32) * rate);
        }
        self.overlay_frame_advance(idx, &st, advance as f32, now);
    }

    fn overlay_frame_advance(&mut self, idx: usize, st: &Studio, advance: f32, now: f64) {
        let pose = self.anim_poses(idx);
        let Some(e) = self.anim_ent(idx) else { return };
        let n = e.layers.len();
        let mut i = 0;
        let mut changed = false;
        while i < n {
            let l = e.layers[i];
            if l.active() {
                if l.killme() {
                    if l.kill_delay > 0.0 {
                        let la = &mut e.layers[i];
                        la.kill_delay = (la.kill_delay - advance).clamp(0.0, 1.0);
                    } else if l.weight != 0.0 {
                        let la = &mut e.layers[i];
                        la.weight = (la.weight - la.kill_rate * advance).clamp(0.0, 1.0);
                    } else {
                        fast_remove_layer(&mut e.layers, i, now);
                        e.layers[i].flags |= ANIM_LAYER_DYING;
                        i += 1;
                        changed = true;
                        continue;
                    }
                }
                let cps = st.cps(l.sequence, &pose);
                let la = &mut e.layers[i];
                la.prev_cycle = la.cycle;
                la.cycle += advance * cps * la.rate;
                if la.cycle < 0.0 {
                    if la.looping {
                        la.cycle -= (la.cycle as i32) as f32;
                    } else {
                        la.cycle = 0.0;
                    }
                } else if la.cycle >= 1.0 {
                    la.finished = true;
                    if la.looping {
                        la.cycle -= (la.cycle as i32) as f32;
                    } else {
                        la.cycle = 1.0;
                    }
                }
                if la.blend_in != 0.0 || la.blend_out != 0.0 {
                    la.weight = 1.0;
                    if la.blend_in != 0.0 && la.cycle < la.blend_in {
                        la.weight = la.cycle / la.blend_in;
                    }
                    if la.blend_out != 0.0 && la.cycle > 1.0 - la.blend_out {
                        la.weight = ((1.0f64 - la.cycle as f64) / la.blend_out as f64) as f32;
                    }
                    la.weight = (3.0 * la.weight as f64 * la.weight as f64 - 2.0 * la.weight as f64 * la.weight as f64 * la.weight as f64) as f32;
                    if la.sequence == 0 {
                        la.weight = 0.0;
                    }
                }
                if la.finished && la.autokill() {
                    la.weight = 0.0;
                    la.flags |= ANIM_LAYER_KILLME;
                }
                changed = true;
            } else if l.dying() {
                e.layers[i].flags &= !ANIM_LAYER_DYING;
            } else if l.weight > 0.0 {
                e.layers[i] = Overlay::new(now);
                e.layers[i].flags |= ANIM_LAYER_DYING;
                changed = true;
            }
            i += 1;
        }
        if changed {
            let _ = 0;
        }
    }

    pub fn anim_layers(&self, idx: usize) -> Vec<Layer> {
        self.anim_ent_ref(idx)
            .map(|e| e.layers.iter().map(|l| Layer { sequence: l.sequence, cycle: l.cycle, weight: l.weight, order: l.order, active: l.active() }).collect())
            .unwrap_or_default()
    }

    pub fn anim_origin_angles(&self, idx: usize) -> (V3, V3) {
        if self.is_player_index(idx) {
            let o = crate::vehicle::abs_origin(&self.world, idx);
            let a = self.anim_ent_ref(idx).and_then(|e| e.render).unwrap_or_else(|| {
                let y = self.players[idx - 1].as_ref().map(|p| p.viewangles[1]).unwrap_or(0.0);
                [0.0, y, 0.0]
            });
            return (o, a);
        }
        (getv(self, idx, "m_vecOrigin"), getv(self, idx, "m_angRotation"))
    }

    pub fn anim_model_scale(&self, idx: usize) -> f32 {
        match getf(self, idx, "m_flModelScale") {
            Some(s) if s > 0.0 => s,
            _ => 1.0,
        }
    }

    pub fn setup_bones(&self, idx: usize) -> Option<Arc<Vec<Mat>>> {
        let now = self.anim_curtime();
        let serial = self.world.ents.get(idx)?.as_ref()?.serial;
        let model = self.model_name(idx)?;
        if let Some((t, s, m, b)) = self.anim.bone_cache.lock().get(&idx) {
            if now - *t <= 0.0 && *t <= now && *s == serial && *m == model {
                return Some(b.clone());
            }
        }
        let st = self.studio_for(idx)?;
        let t0 = std::time::Instant::now();
        let bones = Arc::new(self.compute_bones(idx, &st, now, BONE_USED_BY_HITBOX | BONE_USED_BY_ATTACHMENT, &[]));
        self.anim.stats_setups.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.anim.stats_ns.fetch_add(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        self.anim.bone_cache.lock().insert(idx, (now, serial, model, bones.clone()));
        Some(bones)
    }

    pub fn compute_bones(&self, idx: usize, st: &Studio, now: f64, mask: i32, manipulations: &[BoneManipulation]) -> Vec<Mat> {
        let pose = self.anim_poses(idx);
        let mut ctl = [0.0f32; 4];
        for (i, c) in ctl.iter_mut().enumerate() {
            *c = getf(self, idx, &format!("m_flEncodedController.{i:03}")).unwrap_or(0.0);
        }
        let layers = self.anim_layers(idx);
        let (origin, angles) = self.anim_origin_angles(idx);
        let inp = SetupInput {
            sequence: self.anim_seq(idx),
            cycle: self.anim_cycle(idx),
            pose: &pose,
            controllers: &ctl,
            layers: &layers,
            time: now as f32,
            origin,
            angles,
            scale: self.anim_model_scale(idx),
            mask,
        };
        let mut out = mdl::studio::setup_bones_with_manipulations(st, &inp, manipulations);
        if let Some(p) = self.bone_merge_parent(idx) {
            if let (Some(pst), Some(pb)) = (self.studio_for(p), self.setup_bones(p)) {
                let own = out.clone();
                let n = out.len();
                let mut merged = vec![false; n];
                for i in 0..n {
                    let Some(bone) = st.root().bones.get(i) else { continue };
                    let j = pst.find_bone(&bone.name);
                    if j >= 0 {
                        if let Some(m) = pb.get(j as usize) {
                            out[i] = *m;
                            merged[i] = true;
                        }
                    }
                }
                for i in 0..n {
                    if merged[i] {
                        continue;
                    }
                    let par = st.bone_parent.get(i).copied().unwrap_or(-1);
                    if par >= 0 && (par as usize) < i {
                        let rel = mdl::math::concat_transforms(&mdl::math::matrix_invert(&own[par as usize]), &own[i]);
                        out[i] = mdl::math::concat_transforms(&out[par as usize], &rel);
                    }
                }
            }
        }
        out
    }

    pub fn bone_merge_parent(&self, idx: usize) -> Option<usize> {
        let fx = match self.world.get(idx, "m_fEffects") {
            Some(Value::Int(f)) => *f,
            _ => return None,
        };
        if fx & crate::weapons::EF_BONEMERGE == 0 {
            return None;
        }
        crate::vehicle::parent_of(&self.world, idx).filter(|&p| p != idx)
    }

    pub fn anim_add_layered_sequence(&mut self, idx: usize, seq: i32, priority: i32) -> i32 {
        let Some(st) = self.studio_for(idx) else { return -1 };
        let now = self.anim_curtime();
        let looping = st.seqdesc(seq).flags & STUDIO_LOOPING != 0;
        let Some(e) = self.anim_ent(idx) else { return -1 };
        let i = allocate_layer(&mut e.layers, priority, now);
        if i >= 0 {
            let l = &mut e.layers[i as usize];
            l.cycle = 0.0;
            l.prev_cycle = 0.0;
            l.rate = 1.0;
            l.activity = -1;
            l.sequence = seq;
            l.weight = 1.0;
            l.blend_in = 0.0;
            l.blend_out = 0.0;
            l.finished = false;
            l.last_event_check = 0.0;
            l.looping = looping;
        }
        i
    }

    pub fn anim_valid_layer(&self, idx: usize, l: i32) -> bool {
        self.anim_ent_ref(idx).map(|e| l >= 0 && (l as usize) < e.layers.len() && e.layers[l as usize].active()).unwrap_or(false)
    }

    pub fn anim_find_gesture(&self, idx: usize, act: i32) -> i32 {
        let Some(e) = self.anim_ent_ref(idx) else { return -1 };
        for (i, l) in e.layers.iter().enumerate() {
            if !l.active() || l.killme() || l.activity == -1 {
                continue;
            }
            if l.activity == act {
                return i as i32;
            }
        }
        -1
    }

    pub fn anim_remove_layer(&mut self, idx: usize, l: i32, kill_rate: f32, kill_delay: f32) {
        if !self.anim_valid_layer(idx, l) {
            return;
        }
        let Some(e) = self.anim_ent(idx) else { return };
        let la = &mut e.layers[l as usize];
        la.kill_rate = if kill_rate > 0.0 { la.weight / kill_rate } else { 100.0 };
        la.kill_delay = kill_delay;
        la.flags |= ANIM_LAYER_KILLME;
    }

    pub fn anim_fast_remove_layer(&mut self, idx: usize, l: i32) {
        if !self.anim_valid_layer(idx, l) {
            return;
        }
        let now = self.anim_curtime();
        let Some(e) = self.anim_ent(idx) else { return };
        fast_remove_layer(&mut e.layers, l as usize, now);
    }

    pub fn anim_set_layer_priority(&mut self, idx: usize, l: i32, priority: i32) {
        if !self.anim_valid_layer(idx, l) {
            return;
        }
        let now = self.anim_curtime();
        let Some(e) = self.anim_ent(idx) else { return };
        let li = l as usize;
        if e.layers[li].priority == priority {
            return;
        }
        let my = e.layers[li].order;
        for la in e.layers.iter_mut() {
            if la.active() && la.order > my {
                la.order -= 1;
            }
        }
        let mut new_order = 0;
        for (i, la) in e.layers.iter().enumerate() {
            if i != li && la.active() && la.priority <= priority {
                new_order = new_order.max(la.order + 1);
            }
        }
        for (i, la) in e.layers.iter_mut().enumerate() {
            if i != li && la.active() && la.order >= new_order {
                la.order += 1;
            }
        }
        e.layers[li].order = new_order;
        e.layers[li].priority = priority;
        e.layers[li].last_access = now;
    }

    pub fn anim_set_num_layers(&mut self, idx: usize, n: usize) {
        let Some(e) = self.anim_ent(idx) else { return };
        let n = n.min(MAX_OVERLAYS);
        while e.layers.len() < n {
            let mut o = Overlay::new(0.0);
            o.order = MAX_OVERLAYS as i32;
            e.layers.push(o);
        }
        e.layers.truncate(n);
    }

    pub fn anim_ground_speed(&self, idx: usize, seq: i32) -> f32 {
        let Some(st) = self.studio_for(idx) else { return 0.0 };
        let pose = self.anim_poses(idx);
        st.ground_speed(seq, &pose) * self.anim_model_scale(idx)
    }
}

fn fast_remove_layer(layers: &mut [Overlay], i: usize, now: f64) {
    if i >= layers.len() || !layers[i].active() {
        return;
    }
    let my = layers[i].order;
    for l in layers.iter_mut() {
        if l.active() && l.order > my {
            l.order -= 1;
        }
    }
    layers[i] = Overlay::new(now);
}

fn allocate_layer(layers: &mut Vec<Overlay>, priority: i32, now: f64) -> i32 {
    let mut new_order = 0;
    let mut open: i32 = -1;
    let mut num_open = 0;
    for (i, l) in layers.iter().enumerate() {
        if l.active() {
            if l.priority <= priority {
                new_order = new_order.max(l.order + 1);
            }
        } else if l.dying() {
        } else if open == -1 {
            open = i as i32;
        } else {
            num_open += 1;
        }
    }
    if open == -1 {
        if layers.len() >= MAX_OVERLAYS {
            return -1;
        }
        layers.push(Overlay::new(now));
        open = layers.len() as i32 - 1;
    }
    if num_open == 0 && layers.len() < MAX_OVERLAYS {
        layers.push(Overlay::new(now));
    }
    for l in layers.iter_mut() {
        if l.order >= new_order && l.order < MAX_OVERLAYS as i32 {
            l.order += 1;
        }
    }
    let l = &mut layers[open as usize];
    l.flags = ANIM_LAYER_ACTIVE;
    l.order = new_order;
    l.priority = priority;
    l.last_access = now;
    open
}

fn evf(v: &EVal) -> f64 {
    match v {
        EVal::Float(f) => *f,
        EVal::Int(i) => *i as f64,
        EVal::Bool(b) => *b as i64 as f64,
        _ => 0.0,
    }
}

pub fn engine_get(g: &mut Game, idx: usize, key: &str) -> Option<EVal> {
    if let Some(rest) = key.strip_prefix("bone:") {
        let mut it = rest.split(':');
        let what = it.next()?;
        if what == "count" {
            return Some(EVal::Int(g.studio_for(idx).map(|s| s.num_bones() as i64).unwrap_or(0)));
        }
        if what == "atseqpos" || what == "atseqang" {
            let seq: i32 = it.next()?.parse().ok()?;
            let cycle: f32 = it.next()?.parse().ok()?;
            let b: usize = it.next()?.parse().ok()?;
            let st = g.studio_for(idx)?;
            let pose = g.anim_poses(idx);
            let ctl = [0.0f32; 4];
            let (origin, angles) = g.anim_origin_angles(idx);
            let inp = SetupInput { sequence: seq, cycle, pose: &pose, controllers: &ctl, layers: &[], time: g.anim_curtime() as f32, origin, angles, scale: g.anim_model_scale(idx), mask: BONE_USED_BY_HITBOX | BONE_USED_BY_ATTACHMENT };
            let bones = mdl::studio::setup_bones(&st, &inp);
            let m = bones.get(b)?;
            return Some(if what == "atseqpos" { EVal::Vec([m[0][3], m[1][3], m[2][3]]) } else { EVal::Vec(mdl::math::matrix_angles(m)) });
        }
        let b: usize = it.next()?.parse().ok()?;
        let bones = g.setup_bones(idx)?;
        let m = bones.get(b)?;
        return Some(match what {
            "pos" => EVal::Vec([m[0][3], m[1][3], m[2][3]]),
            "ang" => EVal::Vec(mdl::math::matrix_angles(m)),
            "fwd" => EVal::Vec([m[0][0], m[1][0], m[2][0]]),
            "left" => EVal::Vec([m[0][1], m[1][1], m[2][1]]),
            "up" => EVal::Vec([m[0][2], m[1][2], m[2][2]]),
            _ => return None,
        });
    }
    if let Some(rest) = key.strip_prefix("lag:") {
        return crate::lagcomp::engine_get(g, idx, rest);
    }
    let rest = key.strip_prefix("anim:")?;
    let mut it = rest.split(':');
    let what = it.next()?;
    let arg = it.next();
    let num = |s: Option<&str>| s.and_then(|s| s.parse::<i32>().ok());
    Some(match what {
        "seq" => EVal::Int(g.anim_seq(idx) as i64),
        "cycle" => EVal::Float(g.anim_cycle(idx) as f64),
        "rate" => EVal::Float(g.anim_rate(idx) as f64),
        "pose" => EVal::Float(g.anim_get_pose(idx, num(arg)?) as f64),
        "posenorm" => EVal::Float(g.anim_poses(idx).get(num(arg)?.max(0) as usize).copied().unwrap_or(0.0) as f64),
        "poserange" => {
            let st = g.studio_for(idx)?;
            let p = st.poses.get(num(arg)?.max(0) as usize)?;
            EVal::Vec([p.start, p.end, p.loop_range])
        }
        "posecount" => EVal::Int(g.studio_for(idx).map(|s| s.poses.len() as i64).unwrap_or(0)),
        "posefind" => EVal::Int(g.studio_for(idx).map(|s| s.find_pose_param(arg.unwrap_or("")) as i64).unwrap_or(-1)),
        "groundspeed" => EVal::Float(g.anim_ground_speed(idx, num(arg).unwrap_or_else(|| g.anim_seq(idx))) as f64),
        "duration" => {
            let st = g.studio_for(idx)?;
            let seq = num(arg).unwrap_or_else(|| g.anim_seq(idx));
            EVal::Float(st.duration(seq, &g.anim_poses(idx)) as f64)
        }
        "cps" => {
            let st = g.studio_for(idx)?;
            let seq = num(arg).unwrap_or_else(|| g.anim_seq(idx));
            EVal::Float(st.cps(seq, &g.anim_poses(idx)) as f64)
        }
        "movement" => {
            let st = g.studio_for(idx)?;
            let seq = num(arg)?;
            let c0: f32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
            let c1: f32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(1.0);
            EVal::Vec(st.seq_movement(seq, c0, c1, &g.anim_poses(idx)))
        }
        "finished" => EVal::Bool(g.anim_ent_ref(idx).map(|e| e.seq_finished).unwrap_or(false)),
        "animtime" => EVal::Float(g.anim_ent_ref(idx).map(|e| e.anim_time).unwrap_or(0.0)),
        "render" => EVal::Vec(g.anim_origin_angles(idx).1),
        "numlayers" => EVal::Int(g.anim_ent_ref(idx).map(|e| e.layers.len() as i64).unwrap_or(0)),
        "lastlayer" => EVal::Int(g.anim.last_layer as i64),
        "findgesture" => EVal::Int(g.anim_find_gesture(idx, num(arg)?) as i64),
        "validlayer" => EVal::Bool(g.anim_valid_layer(idx, num(arg)?)),
        "layer" => {
            let l = num(arg)?;
            let field = it.next()?;
            let e = g.anim_ent_ref(idx);
            let la = e.and_then(|e| if l >= 0 { e.layers.get(l as usize) } else { None });
            let Some(la) = la else { return Some(EVal::Nil) };
            match field {
                "seq" => EVal::Int(la.sequence as i64),
                "cycle" => EVal::Float(la.cycle as f64),
                "prevcycle" => EVal::Float(la.prev_cycle as f64),
                "weight" => EVal::Float(la.weight as f64),
                "rate" => EVal::Float(la.rate as f64),
                "order" => EVal::Int(la.order as i64),
                "priority" => EVal::Int(la.priority as i64),
                "activity" => EVal::Int(la.activity as i64),
                "flags" => EVal::Int(la.flags as i64),
                "blendin" => EVal::Float(la.blend_in as f64),
                "blendout" => EVal::Float(la.blend_out as f64),
                "looping" => EVal::Bool(la.looping),
                "finished" => EVal::Bool(la.finished),
                "active" => EVal::Bool(la.active()),
                "lasteventcheck" => EVal::Float(la.last_event_check as f64),
                _ => EVal::Nil,
            }
        }
        "setups" => EVal::Int(g.anim.stats_setups.load(std::sync::atomic::Ordering::Relaxed) as i64),
        "setupns" => EVal::Int(g.anim.stats_ns.load(std::sync::atomic::Ordering::Relaxed) as i64),
        _ => return None,
    })
}

pub fn engine_set(g: &mut Game, idx: usize, key: &str, v: &EVal) -> Option<bool> {
    if let Some(rest) = key.strip_prefix("lag:") {
        return crate::lagcomp::engine_set(g, idx, rest, v);
    }
    let rest = key.strip_prefix("anim:")?;
    let mut it = rest.split(':');
    let what = it.next()?;
    let arg = it.next();
    let num = |s: Option<&str>| s.and_then(|s| s.parse::<i32>().ok());
    let f = evf(v);
    let now = g.anim_curtime();
    match what {
        "seq" => {
            g.anim_set_seq(idx, f as i32);
            g.anim_invalidate_bones(idx);
        }
        "resetseq" => g.anim_reset_sequence(idx, f as i32),
        "cycle" => g.anim_set_cycle(idx, f as f32),
        "rate" => g.anim_set_rate(idx, f as f32),
        "pose" => {
            g.anim_set_pose(idx, num(arg)?, f as f32);
        }
        "posenorm" => g.anim_set_pose_norm(idx, num(arg)?.max(0) as usize, f as f32),
        "animtime" => {
            if let Some(e) = g.anim_ent(idx) {
                e.anim_time = f;
            }
        }
        "restartmain" => {
            let vm = g.players.iter().flatten().any(|p| p.viewmodels.contains(&idx));
            g.anim_set_cycle(idx, 0.0);
            if let Some(e) = g.anim_ent(idx) {
                if !vm || e.anim_time <= 0.0 {
                    e.anim_time = now;
                }
            }
        }
        "finished" => {
            if let Some(e) = g.anim_ent(idx) {
                e.seq_finished = f != 0.0;
            }
        }
        "frameadvance" => g.anim_frame_advance(idx),
        "simtime" => {
            if let Some(e) = g.anim_ent(idx) {
                e.simtime = if f > 0.0 { f } else { now };
            }
        }
        "render" => {
            if let EVal::Vec(a) = v {
                if let Some(e) = g.anim_ent(idx) {
                    e.render = Some(*a);
                }
            }
        }
        "invalidatebones" => g.anim_invalidate_bones(idx),
        "numlayers" => g.anim_set_num_layers(idx, f.max(0.0) as usize),
        "addlayer" => {
            let pri = num(arg).unwrap_or(0);
            g.anim.last_layer = g.anim_add_layered_sequence(idx, f as i32, pri);
        }
        "removelayer" => {
            let l = num(arg)?;
            let delay: f32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
            g.anim_remove_layer(idx, l, f as f32, delay);
        }
        "fastremovelayer" => g.anim_fast_remove_layer(idx, f as i32),
        "removeallgestures" => {
            let n = g.anim_ent_ref(idx).map(|e| e.layers.len()).unwrap_or(0);
            for l in 0..n {
                g.anim_remove_layer(idx, l as i32, 0.0, 0.0);
            }
        }
        "layerpriority" => g.anim_set_layer_priority(idx, num(arg)?, f as i32),
        "layer" => {
            let l = num(arg)?;
            let field = it.next()?;
            let raw = it.next() == Some("raw");
            if !raw && !g.anim_valid_layer(idx, l) {
                return Some(false);
            }
            let e = g.anim_ent(idx)?;
            let la = e.layers.get_mut(l.max(0) as usize)?;
            match field {
                "cycle" => {
                    la.cycle = if !la.looping && !raw { (f as f32).clamp(0.0, 1.0) } else { f as f32 };
                    la.last_access = now;
                }
                "prevcycle" => la.prev_cycle = f as f32,
                "weight" => {
                    la.weight = if raw { f as f32 } else { (f as f32).clamp(0.0, 1.0) };
                    la.last_access = now;
                }
                "rate" => la.rate = f as f32,
                "blendin" => la.blend_in = f as f32,
                "blendout" => la.blend_out = f as f32,
                "looping" => la.looping = f != 0.0,
                "autokill" => {
                    if f != 0.0 {
                        la.flags |= ANIM_LAYER_AUTOKILL
                    } else {
                        la.flags &= !ANIM_LAYER_AUTOKILL
                    }
                }
                "norestore" => {
                    if f != 0.0 {
                        la.flags |= ANIM_LAYER_DONTRESTORE
                    } else {
                        la.flags &= !ANIM_LAYER_DONTRESTORE
                    }
                }
                "activity" => la.activity = f as i32,
                "seq" => la.sequence = f as i32,
                "order" => la.order = f as i32,
                "priority" => la.priority = f as i32,
                "flags" => la.flags = f as i32,
                "finished" => la.finished = f != 0.0,
                "lasteventcheck" => la.last_event_check = f as f32,
                _ => return Some(false),
            }
            g.anim_invalidate_bones(idx);
        }
        _ => return None,
    }
    Some(true)
}
