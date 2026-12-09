use crate::game::Game;
use gmod::engine::EVal;
use mdl::anim::{concat, quat_matrix, Mat34};
use mdl::studio::BoneManipulation;
use physics::{BodyId, CollisionShape, ConstraintId, PhyFile, RagdollJoint};
use sendtable::Value;

pub const RAGDOLL_MAX_ELEMENTS: usize = 32;
const EHANDLE_INVALID: i32 = 0x7f_ffff;
const FSOLID_CUSTOMRAYTEST: i32 = 0x1;
const FSOLID_CUSTOMBOXTEST: i32 = 0x2;
const FSOLID_FORCE_WORLD_ALIGNED: i32 = 0x40;
const USE_COLLISION_BOUNDS_NEVER_VPHYSICS: i32 = 6;

pub struct Ragdoll {
    pub bodies: Vec<BodyId>,
    pub constraints: Vec<ConstraintId>,
    pub serial: u32,
    pub bones: Vec<i32>,
    pub parents: Vec<i32>,
    pub aabb: Vec<([f32; 3], [f32; 3])>,
    pub surfaceprop: Vec<String>,
    pub damping: Vec<(f32, f32)>,
    pub volume: Vec<f32>,
    pub sim_tick: i64,
    pub anim_tick: i64,
    pub was_awake: bool,
    pub fresh: u8,
}

const IDENT: Mat34 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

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

fn getf(g: &Game, idx: usize, n: &str) -> f32 {
    match g.world.get(idx, n) {
        Some(Value::Float(v)) => *v,
        _ => 0.0,
    }
}

pub fn angle_matrix(a: [f32; 3], pos: [f32; 3]) -> Mat34 {
    let (sp, cp) = movement::sincos_deg(a[0]);
    let (sy, cy) = movement::sincos_deg(a[1]);
    let (sr, cr) = movement::sincos_deg_roll(a[2]);
    [
        [cp * cy, sp * sr * cy - cr * sy, sp * cr * cy + sr * sy, pos[0]],
        [cp * sy, sp * sr * sy + cr * cy, sp * cr * sy - sr * cy, pos[1]],
        [-sp, sr * cp, cr * cp, pos[2]],
    ]
}

pub fn matrix_angles(m: &Mat34) -> [f32; 3] {
    let fwd = [m[0][0], m[1][0], m[2][0]];
    let left = [m[0][1], m[1][1], m[2][1]];
    let up = [m[0][2], m[1][2], m[2][2]];
    let xy = (fwd[0] * fwd[0] + fwd[1] * fwd[1]).sqrt();
    if xy > 0.001 {
        [(-fwd[2]).atan2(xy).to_degrees(), fwd[1].atan2(fwd[0]).to_degrees(), left[2].atan2(up[2]).to_degrees()]
    } else {
        [(-fwd[2]).atan2(xy).to_degrees(), (-left[0]).atan2(left[1]).to_degrees(), 0.0]
    }
}

fn invert(m: &Mat34) -> Mat34 {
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

fn matrix_quat(m: &Mat34) -> [f32; 4] {
    let (m00, m11, m22) = (m[0][0], m[1][1], m[2][2]);
    let tr = m00 + m11 + m22;
    let q = if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m[0][1] + m[1][0]) / s, 0.25 * s, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, 0.25 * s, (m[1][0] - m[0][1]) / s]
    };
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt().max(1e-12);
    [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
}

fn ptb_matrix(ptb: &[f32; 12]) -> Mat34 {
    [[ptb[0], ptb[1], ptb[2], ptb[3]], [ptb[4], ptb[5], ptb[6], ptb[7]], [ptb[8], ptb[9], ptb[10], ptb[11]]]
}

fn transform_aabb(m: &Mat34, mins: [f32; 3], maxs: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let c = [(mins[0] + maxs[0]) * 0.5, (mins[1] + maxs[1]) * 0.5, (mins[2] + maxs[2]) * 0.5];
    let e = [maxs[0] - c[0], maxs[1] - c[1], maxs[2] - c[2]];
    let mut wc = [0.0f32; 3];
    let mut we = [0.0f32; 3];
    for i in 0..3 {
        wc[i] = m[i][0] * c[0] + m[i][1] * c[1] + m[i][2] * c[2] + m[i][3];
        we[i] = m[i][0].abs() * e[0] + m[i][1].abs() * e[1] + m[i][2].abs() * e[2];
    }
    ([wc[0] - we[0], wc[1] - we[1], wc[2] - we[2]], [wc[0] + we[0], wc[1] + we[1], wc[2] + we[2]])
}

pub fn anglemod(a: f32) -> f32 {
    (360.0 / 65536.0) * (((a * (65536.0 / 360.0)) as i32) & 65535) as f32
}

pub fn net_base(tick: i64, idx: usize) -> i64 {
    let m = (idx % 32) as i64;
    100 * ((tick - m).div_euclid(100))
}

pub fn encode_simtime(tick: i64, idx: usize, sim: i64) -> i32 {
    let base = net_base(tick, idx);
    if sim >= base {
        ((sim - base) & 0xff) as i32
    } else {
        0
    }
}

pub fn encode_animtime(tick: i64, idx: usize, anim: i64) -> i32 {
    let base = net_base(tick, idx);
    if anim >= base - 100 {
        ((anim - base) & 0xff) as i32
    } else {
        0
    }
}

fn quantize(g: &Game, idx: usize, name: &str, v: Value) -> Value {
    let Some(e) = g.world.ents.get(idx).and_then(|e| e.as_ref()) else { return v };
    let def = &g.world.reg.classes[e.class];
    let Some(&pi) = def.index.get(name) else { return v };
    let p = &def.flat[pi];
    let mut w = bitbuf::BitWriter::with_capacity(32);
    sendtable::encode(p, &v, &mut w);
    let bytes = w.into_bytes();
    let mut r = bitbuf::BitReader::new(&bytes);
    sendtable::decode(p, &mut r).unwrap_or(v)
}

pub struct ModelPose {
    pub mdl: mdl::Model,
    pub bones: Vec<Mat34>,
}

impl Game {
    fn read_model(&self, name: &str) -> Option<std::sync::Arc<Vec<u8>>> {
        let key = name.to_ascii_lowercase().replace(char::from(92u8), "/");
        if let Some(d) = MODEL_BYTES.lock().get(&key) {
            return Some(d.clone());
        }
        let vfs = self.vfs.clone()?;
        let d = std::sync::Arc::new(vfs.read(&key, vfs::PathId::Game)?);
        MODEL_BYTES.lock().insert(key, d.clone());
        Some(d)
    }

    pub(crate) fn expand_bounds_to_phy(&mut self, idx: usize, model: &str) {
        let key = model.to_ascii_lowercase().replace(char::from(92u8), "/");
        let phy_path = format!("{}.phy", key.strip_suffix(".mdl").unwrap_or(&key));
        let Some(phy) = self.cached_phy(&phy_path) else { return };
        let Some((a, b)) = phy.solids.first().and_then(|s| s.bounds()) else { return };
        let mut mn = getv(self, idx, "m_vecMins");
        let mut mx = getv(self, idx, "m_vecMaxs");
        let (old_mn, old_mx) = (mn, mx);
        for k in 0..3 {
            mn[k] = mn[k].min(a[k]);
            mx[k] = mx[k].max(b[k]);
        }
        if mn == old_mn && mx == old_mx {
            return;
        }
        for (n, v) in [("m_vecMins", mn), ("m_vecMaxs", mx), ("m_vecMinsPreScaled", mn), ("m_vecMaxsPreScaled", mx)] {
            let q = quantize(self, idx, n, Value::Vector(v));
            self.world.set(idx, n, q);
        }
    }

    fn cached_phy(&self, path: &str) -> Option<std::sync::Arc<PhyFile>> {
        if let Some(p) = PHY_CACHE.lock().get(path) {
            return Some(p.clone());
        }
        let p = std::sync::Arc::new(PhyFile::parse(&self.read_model(path)?).ok()?);
        PHY_CACHE.lock().insert(path.to_string(), p.clone());
        Some(p)
    }

    pub fn model_pose(&self, model: &str, seq: i32, cycle: f32) -> Option<ModelPose> {
        let data = self.read_model(model)?;
        let m = mdl::parse(&data)?;
        let mut local: Vec<([f32; 3], [f32; 4])>;
        let seq = seq.max(0) as usize;
        if mdl::anim::sequence_count(&data) > 0 {
            let frames = m.sequences.get(seq).map(|s| s.frames).unwrap_or(1).max(1);
            let frame = (cycle.clamp(0.0, 1.0) * (frames - 1) as f32) as i32;
            local = mdl::anim::sequence_pose(&data, seq, frame)?;
        } else {
            let defaults = mdl::anim::bone_defaults(&data);
            local = defaults.iter().map(|b| (b.pos, b.quat)).collect();
            for inc in &m.includes {
                let Some(idata) = self.read_model(inc) else { continue };
                let Some(im) = mdl::parse(&idata) else { continue };
                if mdl::anim::sequence_count(&idata) == 0 {
                    continue;
                }
                let frames = im.sequences.get(seq).map(|s| s.frames).unwrap_or(1).max(1);
                let frame = (cycle.clamp(0.0, 1.0) * (frames - 1) as f32) as i32;
                let Some(ip) = mdl::anim::sequence_pose(&idata, seq.min(im.sequences.len().saturating_sub(1)), frame) else { continue };
                for (bi, b) in m.bones.iter().enumerate() {
                    if let Some(j) = im.bones.iter().position(|x| x.name.eq_ignore_ascii_case(&b.name)) {
                        if let (Some(dst), Some(src)) = (local.get_mut(bi), ip.get(j)) {
                            *dst = *src;
                        }
                    }
                }
                break;
            }
        }
        let bones = mdl::anim::pose_to_model(&data, &local);
        Some(ModelPose { mdl: m, bones })
    }

    pub fn model_pose_defaults(&self, model: &str) -> Vec<f32> {
        let Some(data) = self.read_model(model) else { return Vec::new() };
        let Some(m) = mdl::parse(&data) else { return Vec::new() };
        let mut params: Vec<mdl::PoseParam> = m.pose_params.clone();
        for inc in &m.includes {
            if let Some(im) = self.read_model(inc).and_then(|d| mdl::parse(&d)) {
                for p in im.pose_params {
                    if !params.iter().any(|x| x.name.eq_ignore_ascii_case(&p.name)) {
                        params.push(p);
                    }
                }
            }
        }
        params.iter().map(|p| if p.end != p.start { ((0.0 - p.start) / (p.end - p.start)).clamp(0.0, 1.0) } else { 0.0 }).collect()
    }

    fn ragdoll_bone_manipulations(&self, source: usize, num_bones: usize) -> Vec<BoneManipulation> {
        let handle = geti(self, source, "m_pBoneManipulator");
        let Some(manipulator) = crate::game::idx_of_handle(handle).filter(|&idx| {
            idx != 0 && (self.handle(idx) as i32 & EHANDLE_INVALID) == (handle & EHANDLE_INVALID)
        }) else { return Vec::new() };
        (0..num_bones.min(256)).filter_map(|bone| {
            let position = getv(self, manipulator, &format!("m_BonePos.{bone:03}"));
            let angles = getv(self, manipulator, &format!("m_BoneAng.{bone:03}"));
            let scale = match self.world.get(manipulator, &format!("m_BoneScale.{bone:03}")) {
                Some(Value::Vector(scale)) => *scale,
                _ => [1.0; 3],
            };
            let adjusted = position != [0.0; 3] || angles != [0.0; 3] || scale != [1.0; 3];
            if adjusted && position.into_iter().chain(angles).chain(scale).all(f32::is_finite) {
                Some(BoneManipulation { bone, position, angles, scale })
            } else {
                None
            }
        }).collect()
    }

    pub fn phys_create_ragdoll(&mut self, idx: usize, source: Option<usize>) -> bool {
        if self.phys.is_none() || self.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
            return false;
        }
        let Some(model) = self.model_name(idx) else { return false };
        let key = model.to_ascii_lowercase().replace('\\', "/");
        let phy_path = format!("{}.phy", key.strip_suffix(".mdl").unwrap_or(&key));
        let Some(phy) = self.cached_phy(&phy_path) else { return false };
        if phy.solids.len() < 2 {
            return false;
        }
        let seq = geti(self, idx, "m_nSequence");
        let cycle = getf(self, idx, "m_flCycle");
        let Some(pose) = self.model_pose(&key, seq, cycle) else { return false };
        let source_bones = source
            .filter(|&source| self.model_name(source).as_deref() == Some(model.as_str()))
            .and_then(|source| {
                let studio = self.studio_for(source)?;
                let manipulations = self.ragdoll_bone_manipulations(source, studio.num_bones());
                let bones = self.compute_bones(source, &studio, self.anim_curtime(), mdl::studio::BONE_USED_BY_ANYTHING, &manipulations);
                Some((bones, self.anim_model_scale(source)))
            });
        self.phys_remove(idx);
        let ent = angle_matrix(getv(self, idx, "m_angRotation"), getv(self, idx, "m_vecOrigin"));
        let serial = self.world.ents[idx].as_ref().map(|e| e.serial).unwrap_or(0);
        let n = phy.solids.len().min(RAGDOLL_MAX_ELEMENTS);
        let mut bodies: Vec<BodyId> = Vec::with_capacity(n);
        let mut bones: Vec<i32> = Vec::with_capacity(n);
        let mut aabb = Vec::with_capacity(n);
        let mut surf = Vec::with_capacity(n);
        let mut damping = Vec::with_capacity(n);
        let mut volume = Vec::with_capacity(n);
        for i in 0..n {
            let solid = &phy.solids[i];
            let params = phy.solid_params(i);
            let bone = params.and_then(|p| pose.mdl.bones.iter().position(|b| b.name.eq_ignore_ascii_case(&p.name))).map(|b| b as i32).unwrap_or(if n == 1 { 0 } else { -1 });
            let world_bone = source_bones.as_ref().and_then(|(bones, scale)| {
                let mut matrix = *bones.get(usize::try_from(bone).ok()?)?;
                for row in &mut matrix {
                    for element in &mut row[..3] {
                        *element /= scale;
                    }
                }
                Some(matrix)
            });
            let w = world_bone.unwrap_or_else(|| {
                let local = pose.bones.get(bone as usize).unwrap_or(&IDENT);
                concat(&ent, local)
            });
            let shape = CollisionShape::from_phy_solid(solid);
            let mass = params.map(|p| p.mass).filter(|m| *m > 0.0).unwrap_or(1.0);
            let p = self.phys.as_mut().unwrap();
            let bp = crate::phys::solid_body_params(params, Some(solid), p.world.surfaces(), mass);
            let pos = [w[0][3], w[1][3], w[2][3]];
            let Some(b) = p.world.add_body_with(&shape, physics::MotionType::Dynamic, &bp, pos, matrix_angles(&w), idx as u32) else {
                for b in bodies {
                    p.world.remove_body(b);
                }
                return false;
            };
            p.world.set_pos_quat(b, pos, matrix_quat(&w));
            let (ld, ad) = (bp.damping, bp.rot_damping);
            bodies.push(b);
            bones.push(bone);
            aabb.push(solid.bounds().unwrap_or(([0.0; 3], [0.0; 3])));
            surf.push(params.map(|p| p.surfaceprop.clone()).unwrap_or_else(|| "default".into()));
            damping.push((ld, ad));
            volume.push(params.map(|p| p.volume).unwrap_or(0.0));
        }
        let mut parents = vec![-1i32; n];
        let mut cons = Vec::new();
        for rc in &phy.ragdoll_constraints {
            let (pa, ch) = (rc.parent, rc.child);
            if pa < 0 || ch < 0 || pa as usize >= n || ch as usize >= n || pa == ch {
                continue;
            }
            parents[ch as usize] = pa;
            let (bc, bp) = (bones[ch as usize], bones[pa as usize]);
            let c2a = if bc >= 0 && bp >= 0 {
                let ptb_p = ptb_matrix(&pose.mdl.bones[bp as usize].pose_to_bone);
                let ptb_c = ptb_matrix(&pose.mdl.bones[bc as usize].pose_to_bone);
                concat(&ptb_p, &invert(&ptb_c))
            } else {
                IDENT
            };
            let j = RagdollJoint {
                child: bodies[ch as usize],
                parent: bodies[pa as usize],
                parent_frame_pos: [c2a[0][3], c2a[1][3], c2a[2][3]],
                parent_frame_quat: matrix_quat(&c2a),
                min_deg: rc.min,
                max_deg: rc.max,
                friction: rc.friction,
                user_data: idx as u32,
            };
            let p = self.phys.as_mut().unwrap();
            if let Some(c) = p.world.add_ragdoll_joint(j) {
                cons.push(c);
            }
        }
        let collide = collision_matrix(&phy, &parents, n);
        {
            let p = self.phys.as_mut().unwrap();
            for a in 0..n {
                for b in (a + 1)..n {
                    if !collide[a][b] {
                        p.world.add_nocollide(bodies[a], bodies[b]);
                    }
                }
            }
        }
        let tick = self.world.tick as i64;
        let rag = Ragdoll { bodies: bodies.clone(), constraints: cons, serial, bones, parents, aabb, surfaceprop: surf, damping, volume, sim_tick: tick, anim_tick: tick - 1, was_awake: true, fresh: 1 };
        {
            let p = self.phys.as_mut().unwrap();
            p.bodies.insert(idx, (bodies[0], serial));
            p.ragdolls.insert(idx, rag);
        }
        self.world.set(idx, "movetype", Value::Int(6));
        self.world.set(idx, "m_nSolidType", Value::Int(6));
        let sf = geti(self, idx, "m_usSolidFlags");
        self.world.set(idx, "m_usSolidFlags", Value::Int((sf | FSOLID_CUSTOMRAYTEST | FSOLID_CUSTOMBOXTEST) & !FSOLID_FORCE_WORLD_ALIGNED));
        self.expand_bounds_to_phy(idx, &key);
        self.world.set(idx, "m_nSurroundType", Value::Int(USE_COLLISION_BOUNDS_NEVER_VPHYSICS));
        self.world.set(idx, "m_bSimulatedEveryTick", Value::Int(1));
        self.world.set(idx, "m_takedamage", Value::Int(1));
        self.world.set(idx, "m_flPlaybackRate", Value::Float(0.0));
        self.world.set(idx, "m_flFadeScale", Value::Float(1.0));
        self.world.set(idx, "m_nOverlaySequence", Value::Int(-1));
        self.world.set(idx, "m_flBlendWeight", Value::Float(0.0));
        self.world.set(idx, "m_hUnragdoll", Value::Int(EHANDLE_INVALID));
        for (i, v) in self.model_pose_defaults(&key).into_iter().enumerate().take(24) {
            let name = format!("m_flPoseParameter.{i:03}");
            let q = quantize(self, idx, &name, Value::Float(v));
            self.world.set(idx, &name, q);
        }
        self.ragdoll_write(idx, true);
        true
    }

    pub fn phys_ragdoll_body(&self, idx: usize, bone: usize) -> Option<BodyId> {
        let p = self.phys.as_ref()?;
        if !p.ragdolls.contains_key(&idx) && bone >= 1 {
            return self.vehicles.map.get(&idx).and_then(|v| v.ctrl.as_ref()).and_then(|c| c.wheel_body(bone - 1));
        }
        let r = p.ragdolls.get(&idx)?;
        let e = self.world.ents.get(idx)?.as_ref()?;
        if e.serial != r.serial {
            return None;
        }
        r.bodies.get(bone).copied()
    }

    pub fn is_ragdoll(&self, idx: usize) -> bool {
        self.phys.as_ref().and_then(|p| p.ragdolls.get(&idx)).zip(self.world.ents.get(idx).and_then(|e| e.as_ref())).map(|(r, e)| r.serial == e.serial).unwrap_or(false)
    }

    fn ragdoll_write(&mut self, idx: usize, moved: bool) {
        let tick = self.world.tick as i64;
        let Some(p) = self.phys.as_mut() else { return };
        let Some(r) = p.ragdolls.get_mut(&idx) else { return };
        let mut poses: Vec<([f32; 3], [f32; 4])> = Vec::with_capacity(r.bodies.len());
        if moved {
            for b in &r.bodies {
                let pos = p.world.get_pos(*b).unwrap_or([0.0; 3]);
                let q = p.world.get_quat(*b).unwrap_or([0.0, 0.0, 0.0, 1.0]);
                poses.push((pos, q));
            }
            r.sim_tick = tick;
        }
        let aabb = r.aabb.clone();
        let (sim, anim) = (r.sim_tick, r.anim_tick);
        let fresh = r.fresh > 0;
        r.fresh = r.fresh.saturating_sub(1);
        if moved && !poses.is_empty() {
            if poses.iter().any(|(p, q)| p.iter().chain(q.iter()).any(|v| !v.is_finite())) {
                return;
            }
            let mut fmin = poses[0].0;
            let mut fmax = poses[0].0;
            for (i, (pos, q)) in poses.iter().enumerate() {
                let m = quat_matrix(*q, *pos);
                let ang = matrix_angles(&m);
                let rp = quantize(self, idx, &format!("m_ragPos[ {i} ]"), Value::Vector(*pos));
                let ra = quantize(self, idx, &format!("m_ragAngles[ {i} ]"), Value::Vector([anglemod(ang[0]), anglemod(ang[1]), anglemod(ang[2])]));
                self.world.set(idx, &format!("m_ragPos[ {i} ]"), rp);
                self.world.set(idx, &format!("m_ragAngles[ {i} ]"), ra);
                let (mn, mx) = transform_aabb(&m, aabb[i].0, aabb[i].1);
                for k in 0..3 {
                    fmin[k] = fmin[k].min(mn[k]);
                    fmax[k] = fmax[k].max(mx[k]);
                }
            }
            let origin = poses[0].0;
            let qo = quantize(self, idx, "m_vecOrigin", Value::Vector(origin));
            self.world.set(idx, "m_vecOrigin", qo);
            self.world.set(idx, "m_angRotation", Value::Vector([0.0; 3]));
            if !fresh {
                let mins = [fmin[0] - origin[0], fmin[1] - origin[1], fmin[2] - origin[2]];
                let maxs = [fmax[0] - origin[0], fmax[1] - origin[1], fmax[2] - origin[2]];
                for (n, v) in [("m_vecMins", mins), ("m_vecMaxs", maxs), ("m_vecMinsPreScaled", mins), ("m_vecMaxsPreScaled", maxs)] {
                    let q = quantize(self, idx, n, Value::Vector(v));
                    self.world.set(idx, n, q);
                }
                let sf = geti(self, idx, "m_usSolidFlags");
                if sf & FSOLID_FORCE_WORLD_ALIGNED == 0 {
                    self.world.set(idx, "m_usSolidFlags", Value::Int(sf | FSOLID_FORCE_WORLD_ALIGNED));
                }
            }
        }
        self.world.set(idx, "m_flSimulationTime", Value::Int(encode_simtime(tick, idx, sim)));
        self.world.set(idx, "m_flAnimTime", Value::Int(encode_animtime(tick, idx, anim)));
    }

    pub fn phys_sync_ragdolls(&mut self) {
        let Some(p) = self.phys.as_ref() else { return };
        let mut list: Vec<(usize, bool)> = Vec::new();
        for (idx, r) in &p.ragdolls {
            if self.world.ents.get(*idx).and_then(|e| e.as_ref()).map(|e| e.serial != r.serial).unwrap_or(true) {
                continue;
            }
            let awake = r.bodies.iter().any(|b| !p.world.is_asleep(*b) && p.world.is_motion_enabled(*b));
            list.push((*idx, awake));
        }
        for (idx, awake) in list {
            self.ragdoll_write(idx, awake);
            if let Some(r) = self.phys.as_mut().and_then(|p| p.ragdolls.get_mut(&idx)) {
                r.was_awake = awake;
            }
        }
    }

    pub fn phys_remove_ragdoll(&mut self, idx: usize) {
        if let Some(p) = self.phys.as_mut() {
            if let Some(r) = p.ragdolls.remove(&idx) {
                for c in r.constraints {
                    p.world.remove_constraint(c);
                }
                for b in r.bodies.iter().skip(1) {
                    p.world.remove_body(*b);
                }
            }
        }
    }

    pub fn ragdoll_teleport(&mut self, idx: usize) -> bool {
        if !self.is_ragdoll(idx) {
            return false;
        }
        let new_pos = getv(self, idx, "m_vecOrigin");
        let new_ang = getv(self, idx, "m_angRotation");
        let Some(p) = self.phys.as_mut() else { return false };
        let Some(r) = p.ragdolls.get(&idx) else { return false };
        let root = p.world.get_pos(r.bodies[0]).unwrap_or(new_pos);
        let start_inv = invert(&angle_matrix([0.0; 3], root));
        let end = angle_matrix(new_ang, new_pos);
        let xf = concat(&end, &start_inv);
        for b in r.bodies.clone() {
            let pos = p.world.get_pos(b).unwrap_or([0.0; 3]);
            let q = p.world.get_quat(b).unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let m = concat(&xf, &quat_matrix(q, pos));
            p.world.set_pos_quat(b, [m[0][3], m[1][3], m[2][3]], matrix_quat(&m));
            p.world.set_velocity(b, [0.0; 3]);
            p.world.set_angular_velocity(b, [0.0; 3]);
            p.world.wake(b);
        }
        self.ragdoll_write(idx, true);
        true
    }

    pub fn ragdoll_trace(&self, idx: usize, start: [f32; 3], end: [f32; 3]) -> Option<(f32, [f32; 3], usize)> {
        let p = self.phys.as_ref()?;
        let r = p.ragdolls.get(&idx)?;
        let hit = p.world.raycast_bodies(start, end, &r.bodies)?;
        let el = r.bodies.iter().position(|b| *b == hit.body)?;
        Some((hit.fraction, hit.normal, el))
    }

    pub fn ragdoll_apply_force(&mut self, idx: usize, force: [f32; 3], pos: [f32; 3], bone: i32) {
        let Some(p) = self.phys.as_mut() else { return };
        let Some(r) = p.ragdolls.get(&idx) else { return };
        let mut el = if bone >= 0 { r.bones.iter().position(|b| *b == bone) } else { None };
        if el.is_none() {
            let mut best = f32::MAX;
            for (i, b) in r.bodies.iter().enumerate() {
                let bp = p.world.get_mass_center(*b).unwrap_or([0.0; 3]);
                let d = (bp[0] - pos[0]).powi(2) + (bp[1] - pos[1]).powi(2) + (bp[2] - pos[2]).powi(2);
                if d < best {
                    best = d;
                    el = Some(i);
                }
            }
        }
        if let Some(i) = el {
            let b = r.bodies[i];
            p.world.apply_force_offset(b, force, pos);
            p.world.wake(b);
        }
    }

    pub fn ragdoll_set_velocity(&mut self, idx: usize, vel: [f32; 3]) {
        let Some(p) = self.phys.as_mut() else { return };
        let Some(r) = p.ragdolls.get(&idx) else { return };
        for b in r.bodies.clone() {
            p.world.set_velocity(b, vel);
            p.world.wake(b);
        }
    }
}

fn collision_matrix(phy: &PhyFile, parents: &[i32], n: usize) -> Vec<Vec<bool>> {
    let has_rules = phy.blocks.iter().any(|b| b.name.eq_ignore_ascii_case("collisionrules"));
    let mut m = vec![vec![!has_rules; n]; n];
    if has_rules {
        let mut selfcollide = true;
        for (k, v) in &phy.collision_rules {
            if k.eq_ignore_ascii_case("selfcollisions") {
                selfcollide = false;
            } else if k.eq_ignore_ascii_case("collisionpair") && selfcollide {
                let mut it = v.split(',').map(|s| s.trim().parse::<usize>().unwrap_or(usize::MAX));
                if let (Some(a), Some(b)) = (it.next(), it.next()) {
                    if a < n && b < n {
                        m[a][b] = true;
                        m[b][a] = true;
                    }
                }
            }
        }
    } else {
        for (c, &p) in parents.iter().enumerate() {
            if p >= 0 && (p as usize) < n {
                m[c][p as usize] = false;
                m[p as usize][c] = false;
            }
        }
    }
    for (a, row) in m.iter_mut().enumerate() {
        row[a] = false;
    }
    m
}

pub fn rag_get(g: &Game, idx: usize, bone: Option<usize>, key: &str) -> Option<EVal> {
    let p = g.phys.as_ref()?;
    let r = p.ragdolls.get(&idx)?;
    let e = g.world.ents.get(idx)?.as_ref()?;
    if e.serial != r.serial {
        return None;
    }
    if let Some(rest) = key.strip_prefix("physrag_tophys_") {
        let b: i32 = rest.parse().ok()?;
        return Some(EVal::Int(r.bones.iter().position(|x| *x == b).map(|x| x as i64).unwrap_or(-1)));
    }
    let el = bone.unwrap_or(0);
    let body = *r.bodies.get(el)?;
    Some(match key {
        "physrag_is" => EVal::Bool(true),
        "physrag_count" => EVal::Int(r.bodies.len() as i64),
        "phys_ragbone" => EVal::Int(r.bones.get(el).copied().unwrap_or(-1) as i64),
        "phys_ragparent" => EVal::Int(r.parents.get(el).copied().unwrap_or(-1) as i64),
        "phys_pos" => EVal::Vec(p.world.get_pos(body)?),
        "phys_ang" => {
            let pos = p.world.get_pos(body)?;
            let q = p.world.get_quat(body)?;
            EVal::Vec(matrix_angles(&quat_matrix(q, pos)))
        }
        "phys_inertia" => EVal::Vec(p.world.body_inertia_si(body)?),
        "phys_damping" => {
            let (l, a) = p.world.get_damping(body).unwrap_or(r.damping[el]);
            EVal::Vec([l, a, 0.0])
        }
        "phys_masscenter" => EVal::Vec(p.world.body_local_com(body)?),
        "phys_volume" => EVal::Float(r.volume.get(el).copied().unwrap_or(0.0) as f64),
        "phys_surfaceprop" => EVal::Str(r.surfaceprop.get(el).cloned().unwrap_or_else(|| "default".into())),
        "phys_aabb_min" | "phys_aabb_max" => {
            let pos = p.world.get_pos(body)?;
            let q = p.world.get_quat(body)?;
            let (mn, mx) = transform_aabb(&quat_matrix(q, pos), r.aabb[el].0, r.aabb[el].1);
            EVal::Vec(if key == "phys_aabb_min" { mn } else { mx })
        }
        _ => return None,
    })
}

pub fn rag_set(g: &mut Game, idx: usize, bone: Option<usize>, key: &str, v: &EVal) -> Option<bool> {
    if !g.is_ragdoll(idx) {
        return None;
    }
    let vec = match v {
        EVal::Vec(a) => Some(*a),
        _ => None,
    };
    let num = match v {
        EVal::Float(f) => *f as f32,
        EVal::Int(i) => *i as f32,
        _ => 0.0,
    };
    let el = bone.unwrap_or(0);
    let body = g.phys_ragdoll_body(idx, el)?;
    match key {
        "phys_pos" | "phys_ang" => {
            let a = vec?;
            let p = g.phys.as_mut()?;
            let pos = p.world.get_pos(body)?;
            if key == "phys_pos" {
                let q = p.world.get_quat(body)?;
                p.world.set_pos_quat(body, a, q);
            } else {
                p.world.set_pos_quat(body, pos, matrix_quat(&angle_matrix(a, pos)));
            }
            p.world.wake(body);
            g.ragdoll_write(idx, true);
            Some(true)
        }
        "physrag_force" => {
            let f = vec?;
            let at = g.phys.as_mut().and_then(|p| p.pending_offset.remove(&(usize::MAX / 2 - idx))).unwrap_or_else(|| getv(g, idx, "m_vecOrigin"));
            let b = g.phys.as_mut().and_then(|p| p.pending_offset.remove(&(usize::MAX / 2 - idx - 1_000_000))).map(|x| x[0] as i32).unwrap_or(-1);
            g.ragdoll_apply_force(idx, f, at, b);
            Some(true)
        }
        "physrag_forcepos" => {
            let a = vec?;
            g.phys.as_mut()?.pending_offset.insert(usize::MAX / 2 - idx, a);
            Some(true)
        }
        "physrag_forcebone" => {
            g.phys.as_mut()?.pending_offset.insert(usize::MAX / 2 - idx - 1_000_000, [num, 0.0, 0.0]);
            Some(true)
        }
        "physrag_velocity" => {
            let a = vec?;
            g.ragdoll_set_velocity(idx, a);
            Some(true)
        }
        _ => None,
    }
}

static MODEL_BYTES: std::sync::LazyLock<parking_lot::Mutex<std::collections::HashMap<String, std::sync::Arc<Vec<u8>>>>> = std::sync::LazyLock::new(|| parking_lot::Mutex::new(std::collections::HashMap::new()));
static PHY_CACHE: std::sync::LazyLock<parking_lot::Mutex<std::collections::HashMap<String, std::sync::Arc<PhyFile>>>> = std::sync::LazyLock::new(|| parking_lot::Mutex::new(std::collections::HashMap::new()));
