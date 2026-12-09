#[derive(Debug, Clone, Default)]
pub struct Sequence {
    pub label: String,
    pub activity_name: String,
    pub activity_weight: i32,
    pub flags: i32,
    pub duration: f32,
    pub fps: f32,
    pub frames: i32,
    pub activity: i32,
    pub bbmin: [f32; 3],
    pub bbmax: [f32; 3],
    pub num_blends: i32,
    pub anim_flags: i32,
    pub anims: Vec<i32>,
    pub movements: Vec<Movement>,
    pub ground_speed: f32,
    pub movement: [f32; 3],
    pub fade_in: f32,
    pub fade_out: f32,
    pub events: Vec<SeqEvent>,
    pub entry_node: i32,
    pub exit_node: i32,
    pub node_flags: i32,
    pub keyvalues: String,
    pub group_size: [i32; 2],
    pub param_index: [i32; 2],
    pub param_start: [f32; 2],
    pub param_end: [f32; 2],
}

#[derive(Debug, Clone, Default)]
pub struct SeqEvent {
    pub cycle: f32,
    pub event: i32,
    pub kind: i32,
    pub name: String,
    pub options: String,
}

#[derive(Debug, Clone, Default)]
pub struct Movement {
    pub end_frame: i32,
    pub flags: i32,
    pub v0: f32,
    pub v1: f32,
    pub angle: f32,
    pub vector: [f32; 3],
    pub position: [f32; 3],
}

#[derive(Debug, Clone, Default)]
pub struct SetHitbox {
    pub bone: i32,
    pub group: i32,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct HitboxSet {
    pub name: String,
    pub boxes: Vec<SetHitbox>,
}

impl Sequence {
    pub fn looping(&self) -> bool {
        self.flags & 1 != 0
    }
}

#[derive(Debug, Clone, Default)]
pub struct BodyPart {
    pub name: String,
    pub base: i32,
    pub models: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Attachment {
    pub name: String,
    pub bone: i32,
    pub matrix: [f32; 12],
}

#[derive(Debug, Clone, Default)]
pub struct Bone {
    pub name: String,
    pub parent: i32,
    pub pos: [f32; 3],
    pub pose_to_bone: [f32; 12],
    pub flags: i32,
    pub physics_bone: i32,
    pub surface_prop: String,
    pub contents: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Hitbox {
    pub bone: i32,
    pub group: i32,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Debug, Clone, Default)]
pub struct AnimDesc {
    pub name: String,
    pub fps: f32,
    pub flags: i32,
    pub frames: i32,
    pub movement: [f32; 3],
}

#[derive(Debug, Clone, Default)]
pub struct PoseParam {
    pub name: String,
    pub start: f32,
    pub end: f32,
    pub looping: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub name: String,
    pub version: i32,
    pub checksum: i32,
    pub eye: [f32; 3],
    pub hull_min: [f32; 3],
    pub hull_max: [f32; 3],
    pub view_min: [f32; 3],
    pub view_max: [f32; 3],
    pub flags: i32,
    pub bones: Vec<Bone>,
    pub sequences: Vec<Sequence>,
    pub anims: Vec<AnimDesc>,
    pub bodyparts: Vec<BodyPart>,
    pub attachments: Vec<Attachment>,
    pub pose_params: Vec<PoseParam>,
    pub hitboxes: Vec<Hitbox>,
    pub includes: Vec<String>,
    pub surface_prop: String,
    pub mass: f32,
    pub skin_families: i32,
    pub materials: Vec<String>,
    pub material_dirs: Vec<String>,
    pub keyvalues: String,
    pub flex_controllers: Vec<PoseParam>,
    pub hitbox_sets: Vec<HitboxSet>,
    pub contents: i32,
    pub anim_bones: Vec<[f32; 12]>,
    pub num_nodes: i32,
    pub transitions: Vec<u8>,
}

struct R<'a>(&'a [u8]);

impl<'a> R<'a> {
    fn i32(&self, o: usize) -> Option<i32> {
        self.0.get(o..o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()))
    }
    fn i16(&self, o: usize) -> Option<i16> {
        self.0.get(o..o + 2).map(|b| i16::from_le_bytes(b.try_into().unwrap()))
    }
    fn f32(&self, o: usize) -> Option<f32> {
        self.0.get(o..o + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()))
    }
    fn vec3(&self, o: usize) -> Option<[f32; 3]> {
        Some([self.f32(o)?, self.f32(o + 4)?, self.f32(o + 8)?])
    }
    fn cstr(&self, o: usize) -> String {
        let Some(s) = self.0.get(o..) else { return String::new() };
        let end = s.iter().position(|&c| c == 0).unwrap_or(s.len().min(512));
        String::from_utf8_lossy(&s[..end]).into_owned()
    }
    fn rel_str(&self, base: usize, rel: i32) -> String {
        if rel == 0 {
            return String::new();
        }
        let o = base as i64 + rel as i64;
        if o < 0 {
            return String::new();
        }
        self.cstr(o as usize)
    }
}

fn count(n: i32, max: i32) -> usize {
    n.clamp(0, max) as usize
}

pub fn parse(data: &[u8]) -> Option<Model> {
    let r = R(data);
    if data.len() < 408 || &data[0..4] != b"IDST" {
        return None;
    }
    let version = r.i32(4)?;
    if !(44..=53).contains(&version) {
        return None;
    }
    let mut m = Model {
        version,
        checksum: r.i32(8)?,
        name: r.cstr(12),
        eye: r.vec3(80)?,
        hull_min: r.vec3(104)?,
        hull_max: r.vec3(116)?,
        view_min: r.vec3(128)?,
        view_max: r.vec3(140)?,
        flags: r.i32(152)?,
        ..Default::default()
    };
    let numbones = count(r.i32(156)?, 1024);
    let boneindex = r.i32(160)? as usize;
    for i in 0..numbones {
        let b = boneindex + i * 216;
        let Some(name_rel) = r.i32(b) else { break };
        let mut ptb = [0.0f32; 12];
        for (k, v) in ptb.iter_mut().enumerate() {
            *v = r.f32(b + 96 + k * 4).unwrap_or(0.0);
        }
        m.bones.push(Bone {
            name: r.rel_str(b, name_rel),
            parent: r.i32(b + 4).unwrap_or(-1),
            pos: r.vec3(b + 32).unwrap_or([0.0; 3]),
            pose_to_bone: ptb,
            flags: r.i32(b + 160).unwrap_or(0),
            physics_bone: r.i32(b + 172).unwrap_or(0),
            surface_prop: r.rel_str(b, r.i32(b + 176).unwrap_or(0)),
            contents: r.i32(b + 180).unwrap_or(0),
        });
    }
    let numsets = count(r.i32(172)?, 64);
    let setindex = r.i32(176)? as usize;
    for i in 0..numsets {
        let so = setindex + i * 12;
        let Some(name_rel) = r.i32(so) else { break };
        let nb = count(r.i32(so + 4).unwrap_or(0), 1024);
        let bi = r.i32(so + 8).unwrap_or(0) as i64;
        let mut set = HitboxSet { name: r.rel_str(so, name_rel), boxes: Vec::with_capacity(nb) };
        for j in 0..nb {
            let bo = (so as i64 + bi) as usize + j * 68;
            let Some(bone) = r.i32(bo) else { break };
            set.boxes.push(SetHitbox {
                bone,
                group: r.i32(bo + 4).unwrap_or(0),
                min: r.vec3(bo + 8).unwrap_or([0.0; 3]),
                max: r.vec3(bo + 20).unwrap_or([0.0; 3]),
                name: r.rel_str(bo, r.i32(bo + 32).unwrap_or(0)),
            });
        }
        m.hitbox_sets.push(set);
    }
    let numsets = count(r.i32(172)?, 16);
    let setindex = r.i32(176)? as usize;
    if numsets > 0 {
        let nhb = count(r.i32(setindex + 4).unwrap_or(0), 512);
        let hbindex = r.i32(setindex + 8).unwrap_or(0);
        for i in 0..nhb {
            let h = (setindex as i64 + hbindex as i64) as usize + i * 68;
            let Some(bone) = r.i32(h) else { break };
            let group = r.i32(h + 4).unwrap_or(0);
            let bmin = r.vec3(h + 8).unwrap_or([0.0; 3]);
            let bmax = r.vec3(h + 20).unwrap_or([0.0; 3]);
            let Some(b) = m.bones.get(bone.max(0) as usize) else { continue };
            let t = &b.pose_to_bone;
            let mut lo = [f32::MAX; 3];
            let mut hi = [f32::MIN; 3];
            for c in 0..8 {
                let p = [if c & 1 == 0 { bmin[0] } else { bmax[0] }, if c & 2 == 0 { bmin[1] } else { bmax[1] }, if c & 4 == 0 { bmin[2] } else { bmax[2] }];
                let d = [p[0] - t[3], p[1] - t[7], p[2] - t[11]];
                let w = [t[0] * d[0] + t[4] * d[1] + t[8] * d[2], t[1] * d[0] + t[5] * d[1] + t[9] * d[2], t[2] * d[0] + t[6] * d[1] + t[10] * d[2]];
                for k in 0..3 {
                    lo[k] = lo[k].min(w[k]);
                    hi[k] = hi[k].max(w[k]);
                }
            }
            m.hitboxes.push(Hitbox { bone, group, min: lo, max: hi });
        }
    }
    let numanim = count(r.i32(180)?, 65536);
    let animindex = r.i32(184)? as usize;
    let numseq = count(r.i32(188)?, 65536);
    let seqindex = r.i32(192)? as usize;
    for k in 0..numanim {
        let a = animindex + k * 100;
        let Some(name_rel) = r.i32(a + 4) else { break };
        let nm = count(r.i32(a + 20).unwrap_or(0), 4096);
        let mi = r.i32(a + 24).unwrap_or(0) as i64;
        let movement = if nm > 0 && mi != 0 { r.vec3((a as i64 + mi) as usize + (nm - 1) * 44 + 32).unwrap_or([0.0; 3]) } else { [0.0; 3] };
        m.anims.push(AnimDesc { name: r.rel_str(a, name_rel), fps: r.f32(a + 8).unwrap_or(30.0), flags: r.i32(a + 12).unwrap_or(0), frames: r.i32(a + 16).unwrap_or(1), movement });
    }
    for i in 0..numseq {
        let s = seqindex + i * 212;
        let Some(label_rel) = r.i32(s + 4) else { break };
        let mut seq = Sequence {
            label: r.rel_str(s, label_rel),
            activity_name: r.rel_str(s, r.i32(s + 8).unwrap_or(0)),
            flags: r.i32(s + 12).unwrap_or(0),
            activity: r.i32(s + 16).unwrap_or(-1),
            activity_weight: r.i32(s + 20).unwrap_or(0),
            bbmin: r.vec3(s + 32).unwrap_or([0.0; 3]),
            bbmax: r.vec3(s + 44).unwrap_or([0.0; 3]),
            num_blends: r.i32(s + 56).unwrap_or(1),
            fade_in: r.f32(s + 104).unwrap_or(0.2),
            fade_out: r.f32(s + 108).unwrap_or(0.2),
            entry_node: r.i32(s + 112).unwrap_or(0),
            exit_node: r.i32(s + 116).unwrap_or(0),
            node_flags: r.i32(s + 120).unwrap_or(0),
            ..Default::default()
        };
        let kvi = r.i32(s + 172).unwrap_or(0);
        let kvs = r.i32(s + 176).unwrap_or(0);
        if kvi > 0 && kvs > 0 {
            if let Some(b) = data.get(s + kvi as usize..s + kvi as usize + kvs as usize) {
                seq.keyvalues = String::from_utf8_lossy(b).trim_end_matches('\0').to_string();
            }
        }
        let numevents = count(r.i32(s + 24).unwrap_or(0), 256);
        let eventindex = r.i32(s + 28).unwrap_or(0) as i64;
        for k in 0..numevents {
            let e = (s as i64 + eventindex) as usize + k * 80;
            let Some(cycle) = r.f32(e) else { break };
            let name_rel = r.i32(e + 76).unwrap_or(0);
            seq.events.push(SeqEvent {
                cycle,
                event: r.i32(e + 4).unwrap_or(0),
                kind: r.i32(e + 8).unwrap_or(0),
                name: r.rel_str(e, name_rel),
                options: r.cstr(e + 12).chars().take(64).collect(),
            });
        }
        let animindexindex = r.i32(s + 60).unwrap_or(0);
        if animindexindex != 0 {
            let first = r.i16((s as i64 + animindexindex as i64) as usize).unwrap_or(-1);
            if first >= 0 && (first as usize) < numanim {
                let a = animindex + first as usize * 100;
                let fps = r.f32(a + 8).unwrap_or(30.0);
                let frames = r.i32(a + 16).unwrap_or(1);
                seq.fps = fps;
                seq.frames = frames;
                seq.anim_flags = r.i32(a + 12).unwrap_or(0);
                let nm = count(r.i32(a + 20).unwrap_or(0), 256);
                let mi = r.i32(a + 24).unwrap_or(0) as i64;
                for k in 0..nm {
                    let mo = (a as i64 + mi) as usize + k * 44;
                    let Some(end_frame) = r.i32(mo) else { break };
                    seq.movements.push(Movement {
                        end_frame,
                        flags: r.i32(mo + 4).unwrap_or(0),
                        v0: r.f32(mo + 8).unwrap_or(0.0),
                        v1: r.f32(mo + 12).unwrap_or(0.0),
                        angle: r.f32(mo + 16).unwrap_or(0.0),
                        vector: r.vec3(mo + 20).unwrap_or([0.0; 3]),
                        position: r.vec3(mo + 32).unwrap_or([0.0; 3]),
                    });
                }
                seq.duration = if fps > 0.0 && frames > 1 { (frames - 1) as f32 / fps } else { 0.0 };
                let nummove = count(r.i32(a + 20).unwrap_or(0), 4096);
                let moveindex = r.i32(a + 24).unwrap_or(0);
                if nummove > 0 && moveindex != 0 {
                    let last = (a as i64 + moveindex as i64) as usize + (nummove - 1) * 44;
                    if let Some(pos) = r.vec3(last + 32) {
                        seq.movement = pos;
                        if seq.duration > 0.0 {
                            seq.ground_speed = (pos[0] * pos[0] + pos[1] * pos[1]).sqrt() / seq.duration;
                        }
                    }
                }
            }
            let numblends = count(r.i32(s + 56).unwrap_or(1), 64).max(1);
            for b in 0..numblends {
                let ai = r.i16((s as i64 + animindexindex as i64) as usize + b * 2).unwrap_or(-1);
                if ai < 0 || ai as usize >= numanim {
                    continue;
                }
                let a = animindex + ai as usize * 100;
                let fps = r.f32(a + 8).unwrap_or(30.0);
                let frames = r.i32(a + 16).unwrap_or(1);
                let nm = count(r.i32(a + 20).unwrap_or(0), 4096);
                let mi = r.i32(a + 24).unwrap_or(0);
                if nm == 0 || fps <= 0.0 || frames <= 1 {
                    continue;
                }
                let last = (a as i64 + mi as i64) as usize + (nm - 1) * 44;
                let p = r.vec3(last + 32).unwrap_or([0.0; 3]);
                let d = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
                let speed = d / ((frames - 1) as f32 / fps);
                if speed.is_finite() && speed > seq.ground_speed {
                    seq.ground_speed = speed;
                }
            }
        }
        seq.group_size = [r.i32(s + 68).unwrap_or(1).max(1), r.i32(s + 72).unwrap_or(1).max(1)];
        seq.param_index = [r.i32(s + 76).unwrap_or(-1), r.i32(s + 80).unwrap_or(-1)];
        seq.param_start = [r.f32(s + 84).unwrap_or(0.0), r.f32(s + 88).unwrap_or(0.0)];
        seq.param_end = [r.f32(s + 92).unwrap_or(0.0), r.f32(s + 96).unwrap_or(0.0)];
        let aii = r.i32(s + 60).unwrap_or(0);
        if aii != 0 {
            let nb = count(r.i32(s + 56).unwrap_or(1), 64).max(1);
            for b in 0..nb {
                let ai = r.i16((s as i64 + aii as i64) as usize + b * 2).unwrap_or(-1);
                if ai >= 0 && (ai as usize) < numanim {
                    seq.anims.push(ai as i32);
                }
            }
        }
        m.sequences.push(seq);
    }
    let numnodes = count(r.i32(248).unwrap_or(0), 64);
    let nodeindex = r.i32(252).unwrap_or(0).max(0) as usize;
    if numnodes > 0 {
        if let Some(t) = data.get(nodeindex..nodeindex + numnodes * numnodes) {
            m.num_nodes = numnodes as i32;
            m.transitions = t.to_vec();
        }
    }
    let numtex = count(r.i32(204)?, 4096);
    let texindex = r.i32(208)? as usize;
    for i in 0..numtex {
        let t = texindex + i * 64;
        let Some(rel) = r.i32(t) else { break };
        m.materials.push(r.rel_str(t, rel));
    }
    let numcd = count(r.i32(212)?, 256);
    let cdindex = r.i32(216)? as usize;
    for i in 0..numcd {
        if let Some(off) = r.i32(cdindex + i * 4) {
            m.material_dirs.push(r.cstr(off.max(0) as usize));
        }
    }
    m.skin_families = r.i32(224)?;
    let numbp = count(r.i32(232)?, 256);
    let bpindex = r.i32(236)? as usize;
    for i in 0..numbp {
        let b = bpindex + i * 16;
        let Some(name_rel) = r.i32(b) else { break };
        let nummodels = count(r.i32(b + 4).unwrap_or(0), 256);
        let base = r.i32(b + 8).unwrap_or(1);
        let modelindex = r.i32(b + 12).unwrap_or(0);
        let mut models = Vec::with_capacity(nummodels);
        for j in 0..nummodels {
            let mo = (b as i64 + modelindex as i64) as usize + j * 148;
            models.push(r.cstr(mo));
        }
        m.bodyparts.push(BodyPart { name: r.rel_str(b, name_rel), base, models });
    }
    let numatt = count(r.i32(240)?, 1024);
    let attindex = r.i32(244)? as usize;
    for i in 0..numatt {
        let a = attindex + i * 92;
        let Some(name_rel) = r.i32(a) else { break };
        let mut matrix = [0.0f32; 12];
        for (k, v) in matrix.iter_mut().enumerate() {
            *v = r.f32(a + 12 + k * 4).unwrap_or(0.0);
        }
        m.attachments.push(Attachment { name: r.rel_str(a, name_rel), bone: r.i32(a + 8).unwrap_or(0), matrix });
    }
    let numfc = count(r.i32(268).unwrap_or(0), 1024);
    let fcindex = r.i32(272).unwrap_or(0) as usize;
    for i in 0..numfc {
        let p = fcindex + i * 20;
        let Some(name_rel) = r.i32(p + 4) else { break };
        m.flex_controllers.push(PoseParam { name: r.rel_str(p, name_rel), start: r.f32(p + 12).unwrap_or(0.0), end: r.f32(p + 16).unwrap_or(1.0), looping: 0.0 });
    }
    let numpose = count(r.i32(300)?, 64);
    let poseindex = r.i32(304)? as usize;
    for i in 0..numpose {
        let p = poseindex + i * 20;
        let Some(name_rel) = r.i32(p) else { break };
        m.pose_params.push(PoseParam { name: r.rel_str(p, name_rel), start: r.f32(p + 8).unwrap_or(0.0), end: r.f32(p + 12).unwrap_or(1.0), looping: r.f32(p + 16).unwrap_or(0.0) });
    }
    for si in 0..m.sequences.len() {
        if m.sequences[si].anims.len() > 1 {
            let raw: Vec<f32> = m.pose_params.iter().map(|p| if p.end != p.start { ((0.0 - p.start) / (p.end - p.start)).clamp(0.0, 1.0) } else { 0.0 }).collect();
            if let Some((d, mv)) = m.blend_timing(si, &raw) {
                let seq = &mut m.sequences[si];
                seq.duration = d;
                seq.movement = mv;
                seq.ground_speed = if d > 0.0 { (mv[0] * mv[0] + mv[1] * mv[1] + mv[2] * mv[2]).sqrt() / d } else { 0.0 };
            }
        }
    }
    m.surface_prop = r.rel_str(0, r.i32(308)?);
    let kvindex = r.i32(312)?;
    let kvsize = r.i32(316)?;
    if kvindex > 0 && kvsize > 0 {
        if let Some(b) = data.get(kvindex as usize..(kvindex + kvsize) as usize) {
            m.keyvalues = String::from_utf8_lossy(b).trim_end_matches('\0').to_string();
        }
    }
    m.mass = r.f32(328)?;
    m.contents = r.i32(332).unwrap_or(0);
    let numinc = count(r.i32(336)?, 64);
    let incindex = r.i32(340)? as usize;
    for i in 0..numinc {
        let p = incindex + i * 8;
        if let Some(rel) = r.i32(p + 4) {
            let s = r.rel_str(p, rel);
            if !s.is_empty() {
                m.includes.push(s);
            }
        }
    }
    let local = if anim::sequence_count(data) > 0 { anim::sequence_pose(data, 0, 0) } else { None };
    let local = local.unwrap_or_else(|| anim::bone_defaults(data).iter().map(|b| (b.pos, b.quat)).collect());
    if local.len() == m.bones.len() && !local.is_empty() {
        m.set_anim_pose(data, &local);
    }
    Some(m)
}

impl Model {
    pub fn body_value(&self, current: i32, group: usize, value: i32) -> i32 {
        let Some(bp) = self.bodyparts.get(group) else { return current };
        let n = bp.models.len() as i32;
        if n == 0 || bp.base == 0 {
            return current;
        }
        let value = value.clamp(0, n - 1);
        let cur = (current / bp.base) % n;
        current - cur * bp.base + value * bp.base
    }

    pub fn body_group(&self, body: i32, group: usize) -> i32 {
        let Some(bp) = self.bodyparts.get(group) else { return 0 };
        let n = bp.models.len() as i32;
        if n == 0 || bp.base == 0 {
            return 0;
        }
        (body / bp.base) % n
    }

    fn local_pose(&self, seq: &Sequence, axis: usize, norm: &[f32]) -> (usize, f32) {
        let gs = seq.group_size[axis].max(1) as usize;
        let pi = seq.param_index[axis];
        if gs <= 1 || pi < 0 {
            return (0, 0.0);
        }
        let Some(pp) = self.pose_params.get(pi as usize) else { return (0, 0.0) };
        let real = norm.get(pi as usize).copied().unwrap_or(0.0) * (pp.end - pp.start) + pp.start;
        let (ps, pe) = (seq.param_start[axis], seq.param_end[axis]);
        let v = if ps != pe { ((real - ps) / (pe - ps)).clamp(0.0, 1.0) } else { 0.0 };
        let pos = v * (gs - 1) as f32;
        let mut idx = pos as usize;
        if idx >= gs - 1 {
            idx = gs - 2;
        }
        (idx, pos - idx as f32)
    }

    pub fn blend_timing(&self, si: usize, norm: &[f32]) -> Option<(f32, [f32; 3])> {
        let seq = self.sequences.get(si)?;
        let (i0, s0) = self.local_pose(seq, 0, norm);
        let (i1, s1) = self.local_pose(seq, 1, norm);
        let gs0 = seq.group_size[0].max(1) as usize;
        let pick = |x: usize, y: usize| -> Option<&AnimDesc> {
            let k = y * gs0 + x;
            seq.anims.get(k).or_else(|| seq.anims.last()).and_then(|&a| self.anims.get(a as usize))
        };
        let parts = [(i0, i1, (1.0 - s0) * (1.0 - s1)), (i0 + 1, i1, s0 * (1.0 - s1)), (i0, i1 + 1, (1.0 - s0) * s1), (i0 + 1, i1 + 1, s0 * s1)];
        let mut cps = 0.0f32;
        let mut mv = [0.0f32; 3];
        for (x, y, w) in parts {
            if w <= 0.0 {
                continue;
            }
            let Some(a) = pick(x, y) else { continue };
            if a.frames > 1 && a.fps > 0.0 {
                cps += a.fps / (a.frames - 1) as f32 * w;
            }
            for k in 0..3 {
                mv[k] += a.movement[k] * w;
            }
        }
        if cps <= 0.0 {
            return None;
        }
        Some((1.0 / cps, mv))
    }

    pub fn set_anim_pose(&mut self, data: &[u8], local: &[([f32; 3], anim::Quat)]) {
        self.anim_bones = anim::pose_to_model(data, local).iter().map(|m| [m[0][0], m[0][1], m[0][2], m[0][3], m[1][0], m[1][1], m[1][2], m[1][3], m[2][0], m[2][1], m[2][2], m[2][3]]).collect();
    }

    pub fn bone_to_model(&self, bone: usize) -> [f32; 12] {
        if let Some(m) = self.anim_bones.get(bone) {
            return *m;
        }
        match self.bones.get(bone) {
            Some(b) if b.pose_to_bone.iter().any(|v| *v != 0.0) => invert_transform(&b.pose_to_bone),
            _ => [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        }
    }

    pub fn attachment_transform(&self, index: usize) -> Option<[f32; 12]> {
        let a = self.attachments.get(index)?;
        Some(concat_transforms(&self.bone_to_model(a.bone.max(0) as usize), &a.matrix))
    }

    pub fn attachment_pos_ang(&self, index: usize) -> Option<([f32; 3], [f32; 3])> {
        let m = self.attachment_transform(index)?;
        Some(([m[3], m[7], m[11]], matrix_angles(&m)))
    }

    pub fn attachment_with_pose(&self, data: &[u8], index: usize, params: &dyn Fn(usize) -> f32) -> Option<[f32; 12]> {
        let a = self.attachments.get(index)?;
        let raw = |i: usize| -> f32 {
            let v = params(i);
            match self.pose_params.get(i) {
                Some(p) => p.start + v * (p.end - p.start),
                None => v,
            }
        };
        let pose = anim::pose_with_params(data, 0, 0, &raw)?;
        let mats = anim::pose_to_model(data, &pose);
        let m = mats.get(a.bone.max(0) as usize)?;
        let b = [m[0][0], m[0][1], m[0][2], m[0][3], m[1][0], m[1][1], m[1][2], m[1][3], m[2][0], m[2][1], m[2][2], m[2][3]];
        Some(concat_transforms(&b, &a.matrix))
    }

    pub fn find_attachment(&self, name: &str) -> Option<usize> {
        self.attachments.iter().position(|a| a.name.eq_ignore_ascii_case(name))
    }

    pub fn find_pose_param(&self, name: &str) -> Option<usize> {
        self.pose_params.iter().position(|p| p.name.eq_ignore_ascii_case(name))
    }
}

pub fn matrix_angles(m: &[f32; 12]) -> [f32; 3] {
    let forward = [m[0], m[4], m[8]];
    let left = [m[1], m[5], m[9]];
    let up_z = m[10];
    let xy = (forward[0] * forward[0] + forward[1] * forward[1]).sqrt();
    if xy > 0.001 {
        [(-forward[2]).atan2(xy).to_degrees(), forward[1].atan2(forward[0]).to_degrees(), left[2].atan2(up_z).to_degrees()]
    } else {
        [(-forward[2]).atan2(xy).to_degrees(), (-left[0]).atan2(left[1]).to_degrees(), 0.0]
    }
}

pub fn concat_transforms(a: &[f32; 12], b: &[f32; 12]) -> [f32; 12] {
    let mut o = [0.0f32; 12];
    for r in 0..3 {
        for c in 0..4 {
            let mut v = a[r * 4] * b[c] + a[r * 4 + 1] * b[4 + c] + a[r * 4 + 2] * b[8 + c];
            if c == 3 {
                v += a[r * 4 + 3];
            }
            o[r * 4 + c] = v;
        }
    }
    o
}

pub fn invert_transform(m: &[f32; 12]) -> [f32; 12] {
    let mut o = [0.0f32; 12];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 4 + c] = m[c * 4 + r];
        }
    }
    for r in 0..3 {
        o[r * 4 + 3] = -(o[r * 4] * m[3] + o[r * 4 + 1] * m[7] + o[r * 4 + 2] * m[11]);
    }
    o
}
pub mod anim;
pub mod pose;
pub mod math;
pub mod mesh;
pub mod studio;
pub mod svml;
