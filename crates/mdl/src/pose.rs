use crate::anim::{bone_defaults, concat, extract, quat48, quat64, quat_matrix, radian_euler_quat, vec48, BoneDefault, Mat34, Quat, R};
use std::sync::Arc;

const ANIM_RAWPOS: u8 = 0x01;
const ANIM_RAWROT: u8 = 0x02;
const ANIM_ANIMPOS: u8 = 0x04;
const ANIM_ANIMROT: u8 = 0x08;
const ANIM_DELTA: u8 = 0x10;
const ANIM_RAWROT2: u8 = 0x20;
const STUDIO_LOOPING: i32 = 0x0001;
const STUDIO_DELTA: i32 = 0x0004;
const STUDIO_POST: i32 = 0x0008;
const STUDIO_AUTOPLAY: i32 = 0x0008;
const STUDIO_AL_POST: i32 = 0x0010;
const STUDIO_OVERRIDE: i32 = 0x0800;
const STUDIO_AL_SPLINE: i32 = 0x0040;
const STUDIO_AL_XFADE: i32 = 0x0080;
const STUDIO_AL_NOBLEND: i32 = 0x0200;
const STUDIO_AL_LOCAL: i32 = 0x1000;
const STUDIO_AL_POSE: i32 = 0x4000;

pub type Bone = ([f32; 3], Quat);

#[derive(Clone, Debug)]
pub struct RawHitbox {
    pub bone: i32,
    pub group: i32,
    pub bbmin: [f32; 3],
    pub bbmax: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct PoseParamDef {
    pub name: String,
    pub start: f32,
    pub end: f32,
    pub looping: f32,
}

pub struct PoseFile {
    pub data: Arc<Vec<u8>>,
    pub ani: Option<Arc<Vec<u8>>>,
    pub ani_loader: crate::studio::AniSrc,
    pub ani_blocks: Vec<std::sync::OnceLock<Option<Box<[u8]>>>>,
    pub bone_map: Vec<i32>,
    pub bones: Vec<BoneDefault>,
    pub pose_map: Vec<i32>,
}

pub struct PoseModel {
    pub files: Vec<PoseFile>,
    pub seqs: Vec<(usize, usize)>,
    pub bones: Vec<BoneDefault>,
    pub bone_names: Vec<String>,
    pub pose_params: Vec<PoseParamDef>,
    pub hitboxes: Vec<RawHitbox>,
}

fn cstr(d: &[u8], o: usize) -> String {
    let Some(s) = d.get(o..) else { return String::new() };
    let e = s.iter().position(|&c| c == 0).unwrap_or(s.len().min(256));
    String::from_utf8_lossy(&s[..e]).into_owned()
}

fn rel(d: &[u8], base: usize, r: i32) -> String {
    if r == 0 {
        return String::new();
    }
    let o = base as i64 + r as i64;
    if o < 0 {
        return String::new();
    }
    cstr(d, o as usize)
}

fn bone_names(d: &[u8]) -> Vec<String> {
    let r = R(d);
    let n = r.i32(156).unwrap_or(0).clamp(0, 1024) as usize;
    let base = r.i32(160).unwrap_or(0).max(0) as usize;
    (0..n).map(|i| rel(d, base + i * 216, r.i32(base + i * 216).unwrap_or(0))).collect()
}

fn pose_defs(d: &[u8]) -> Vec<PoseParamDef> {
    let r = R(d);
    let n = r.i32(300).unwrap_or(0).clamp(0, 64) as usize;
    let base = r.i32(304).unwrap_or(0).max(0) as usize;
    (0..n)
        .map(|i| {
            let p = base + i * 20;
            PoseParamDef { name: rel(d, p, r.i32(p).unwrap_or(0)), start: r.f32(p + 8).unwrap_or(0.0), end: r.f32(p + 12).unwrap_or(1.0), looping: r.f32(p + 16).unwrap_or(0.0) }
        })
        .collect()
}

pub fn includes(d: &[u8]) -> Vec<String> {
    let r = R(d);
    let n = r.i32(336).unwrap_or(0).clamp(0, 64) as usize;
    let base = r.i32(340).unwrap_or(0).max(0) as usize;
    (0..n).filter_map(|i| r.i32(base + i * 8 + 4).map(|rr| rel(d, base + i * 8, rr))).filter(|s| !s.is_empty()).collect()
}

pub fn ani_name(d: &[u8]) -> Option<String> {
    let r = R(d);
    let n = r.i32(352).unwrap_or(0);
    if n <= 0 {
        return None;
    }
    let s = rel(d, 0, r.i32(348).unwrap_or(0));
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn seq_labels(d: &[u8]) -> Vec<(String, i32)> {
    let r = R(d);
    let n = r.i32(188).unwrap_or(0).clamp(0, 65536) as usize;
    let base = r.i32(192).unwrap_or(0).max(0) as usize;
    (0..n).map(|i| (rel(d, base + i * 212, r.i32(base + i * 212 + 4).unwrap_or(0)).to_ascii_lowercase(), r.i32(base + i * 212 + 12).unwrap_or(0))).collect()
}

fn hitboxes(d: &[u8]) -> Vec<RawHitbox> {
    let r = R(d);
    let mut out = Vec::new();
    if r.i32(172).unwrap_or(0) <= 0 {
        return out;
    }
    let set = r.i32(176).unwrap_or(0).max(0) as usize;
    let n = r.i32(set + 4).unwrap_or(0).clamp(0, 512) as usize;
    let hb = r.i32(set + 8).unwrap_or(0) as i64;
    for i in 0..n {
        let h = (set as i64 + hb) as usize + i * 68;
        let Some(bone) = r.i32(h) else { break };
        out.push(RawHitbox { bone, group: r.i32(h + 4).unwrap_or(0), bbmin: r.v3(h + 8).unwrap_or([0.0; 3]), bbmax: r.v3(h + 20).unwrap_or([0.0; 3]) });
    }
    out
}

impl PoseModel {
    pub fn cached(key: &str, read: &dyn Fn(&str) -> Option<Vec<u8>>, ani_src: &dyn Fn(&str) -> Option<crate::studio::AniLoader>) -> Option<Arc<PoseModel>> {
        static CACHE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Option<Arc<PoseModel>>>>> = std::sync::OnceLock::new();
        let c = CACHE.get_or_init(Default::default);
        if let Some(m) = c.lock().ok()?.get(key) {
            return m.clone();
        }
        let m = read(key).and_then(|d| PoseModel::build_lazy(Arc::new(d), read, ani_src)).map(Arc::new);
        let mut g = c.lock().ok()?;
        if g.len() > 2048 {
            g.clear();
        }
        g.insert(key.to_string(), m.clone());
        m
    }

    pub fn build(main: Arc<Vec<u8>>, read: &dyn Fn(&str) -> Option<Vec<u8>>) -> Option<PoseModel> {
        Self::build_lazy(main, read, &|_| None)
    }

    pub fn build_lazy(main: Arc<Vec<u8>>, read: &dyn Fn(&str) -> Option<Vec<u8>>, ani_src: &dyn Fn(&str) -> Option<crate::studio::AniLoader>) -> Option<PoseModel> {
        if main.len() < 408 || &main[0..4] != b"IDST" {
            return None;
        }
        let bones = bone_defaults(&main);
        let names = bone_names(&main);
        let mut pose_params = pose_defs(&main);
        let hb = hitboxes(&main);
        let mut files: Vec<PoseFile> = Vec::new();
        let mut seqs: Vec<(usize, usize)> = Vec::new();
        let mut labels: std::collections::HashMap<String, (usize, i32)> = std::collections::HashMap::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut order: Vec<Arc<Vec<u8>>> = vec![main.clone()];
        let mut stack: Vec<String> = includes(&main).into_iter().rev().collect();
        while let Some(i) = stack.pop() {
            let k = i.to_ascii_lowercase().replace('\\', "/");
            if !seen.insert(k.clone()) || seen.len() > 1024 {
                continue;
            }
            let data = read(&k).or_else(|| if seen.insert("models/error.mdl".to_string()) { read("models/error.mdl") } else { None });
            if let Some(data) = data {
                stack.extend(includes(&data).into_iter().rev());
                order.push(Arc::new(data));
            }
        }
        for d in order {
            let fb = bone_names(&d);
            let bone_map: Vec<i32> = fb.iter().map(|n| names.iter().position(|m| m.eq_ignore_ascii_case(n)).map(|x| x as i32).unwrap_or(-1)).collect();
            let fp = pose_defs(&d);
            let mut pose_map = Vec::with_capacity(fp.len());
            for p in fp {
                match pose_params.iter().position(|x| x.name.eq_ignore_ascii_case(&p.name)) {
                    Some(i) => pose_map.push(i as i32),
                    None => {
                        pose_map.push(pose_params.len() as i32);
                        pose_params.push(p);
                    }
                }
            }
            let an = ani_name(&d).map(|n| n.to_ascii_lowercase().replace('\\', "/"));
            let loader = an.as_deref().and_then(ani_src);
            let ani = if loader.is_some() { None } else { an.as_deref().and_then(read).map(Arc::new) };
            let nblocks = R(&d).i32(352).unwrap_or(0).clamp(0, 4096) as usize;
            let ani_blocks = if loader.is_some() { (0..nblocks).map(|_| std::sync::OnceLock::new()).collect() } else { Vec::new() };
            let fi = files.len();
            for (si, (l, fl)) in seq_labels(&d).into_iter().enumerate() {
                match labels.get_mut(&l) {
                    None => {
                        labels.insert(l, (seqs.len(), fl));
                        seqs.push((fi, si));
                    }
                    Some(e) if e.1 & STUDIO_OVERRIDE != 0 => {
                        seqs[e.0] = (fi, si);
                        e.1 = fl;
                    }
                    Some(_) => {}
                }
            }
            let fbones = bone_defaults(&d);
            files.push(PoseFile { data: d, ani, ani_loader: crate::studio::AniSrc(loader), ani_blocks, bone_map, bones: fbones, pose_map });
        }
        Some(PoseModel { files, seqs, bones, bone_names: names, pose_params, hitboxes: hb })
    }

    pub fn default_pose(&self) -> Vec<Bone> {
        self.bones.iter().map(|b| (b.pos, b.quat)).collect()
    }

    fn sample_anim(&self, f: &PoseFile, anim: usize, cycle: f32, out: &mut [Bone], weight_of: &dyn Fn(usize) -> f32) -> Option<()> {
        let d = &f.data;
        let r = R(d);
        let numanim = r.i32(180)?.max(0) as usize;
        if anim >= numanim {
            return None;
        }
        let a = r.i32(184)? as usize + anim * 100;
        let numframes = r.i32(a + 16)?.max(1);
        let ff = cycle.clamp(0.0, 1.0) * (numframes - 1) as f32;
        let mut frame = ff.floor() as i32;
        let mut s = ff - frame as f32;
        if frame >= numframes - 1 {
            frame = numframes - 1;
            s = 0.0;
        }
        let animblock = r.i32(a + 52)?;
        let animindex = r.i32(a + 56)?;
        let sectionindex = r.i32(a + 80).unwrap_or(0);
        let sectionframes = r.i32(a + 84).unwrap_or(0);
        let (block, index, local) = if sectionframes != 0 && sectionindex != 0 {
            let sec = (frame / sectionframes) as usize;
            let so = (a as i64 + sectionindex as i64) as usize + sec * 8;
            (r.i32(so)?, r.i32(so + 4)?, frame - sec as i32 * sectionframes)
        } else {
            (animblock, animindex, frame)
        };
        let (buf, start): (&[u8], usize) = if block == 0 {
            (d.as_slice(), (a as i64 + index as i64) as usize)
        } else {
            let ab = r.i32(356)? as usize + block as usize * 8;
            let ds = r.i32(ab)? as usize;
            if let Some(ani) = f.ani.as_ref() {
                (ani.as_slice(), ds + index as usize)
            } else {
                let de = r.i32(ab + 4)? as usize;
                let loader = f.ani_loader.0.as_ref()?;
                let slot = f.ani_blocks.get(block as usize)?;
                let b = slot.get_or_init(|| if de > ds { loader(ds as u64, (de - ds) as u64).map(|v| v.into_boxed_slice()) } else { None }).as_deref()?;
                (b, index as usize)
            }
        };
        let rb = R(buf);
        let bones = &f.bones;
        let mut p = start;
        let next_frame = (local + 1).min(numframes - 1);
        for _ in 0..4096 {
            let bone = rb.u8(p)? as usize;
            let flags = rb.u8(p + 1)?;
            let next = rb.i16(p + 2)?;
            let mb = f.bone_map.get(bone).copied().unwrap_or(-1);
            if bone < bones.len() && mb >= 0 && weight_of(mb as usize) > 0.0 {
                let bd = &bones[bone];
                let hdr = p + 4;
                let q = if flags & ANIM_RAWROT != 0 {
                    quat48(&rb, hdr)?
                } else if flags & ANIM_RAWROT2 != 0 {
                    quat64(&rb, hdr)?
                } else if flags & ANIM_ANIMROT == 0 {
                    if flags & ANIM_DELTA != 0 {
                        [0.0, 0.0, 0.0, 1.0]
                    } else {
                        bd.quat
                    }
                } else {
                    let mut a1 = [0.0f32; 3];
                    let mut a2 = [0.0f32; 3];
                    for j in 0..3 {
                        let off = rb.i16(hdr + j * 2)?;
                        if off > 0 {
                            a1[j] = extract(&rb, hdr + off as usize, local, bd.rotscale[j]);
                            a2[j] = if s > 0.0 { extract(&rb, hdr + off as usize, next_frame, bd.rotscale[j]) } else { a1[j] };
                        }
                    }
                    if flags & ANIM_DELTA == 0 {
                        for j in 0..3 {
                            a1[j] += bd.rot[j];
                            a2[j] += bd.rot[j];
                        }
                    }
                    let q1 = radian_euler_quat(a1);
                    if s > 0.0 {
                        let q2 = radian_euler_quat(a2);
                        quat_blend(q1, q2, s)
                    } else {
                        q1
                    }
                };
                let pos = if flags & ANIM_RAWPOS != 0 {
                    let off = hdr + if flags & ANIM_RAWROT != 0 { 6 } else { 0 } + if flags & ANIM_RAWROT2 != 0 { 8 } else { 0 };
                    vec48(&rb, off)?
                } else if flags & ANIM_ANIMPOS == 0 {
                    if flags & ANIM_DELTA != 0 {
                        [0.0; 3]
                    } else {
                        bd.pos
                    }
                } else {
                    let pv = hdr + if flags & ANIM_ANIMROT != 0 { 6 } else { 0 };
                    let mut v = [0.0f32; 3];
                    for (j, x) in v.iter_mut().enumerate() {
                        let off = rb.i16(pv + j * 2)?;
                        if off > 0 {
                            let v1 = extract(&rb, pv + off as usize, local, bd.posscale[j]);
                            let v2 = if s > 0.0 { extract(&rb, pv + off as usize, next_frame, bd.posscale[j]) } else { v1 };
                            *x = v1 + (v2 - v1) * s;
                        }
                    }
                    if flags & ANIM_DELTA == 0 {
                        for j in 0..3 {
                            v[j] += bd.pos[j];
                        }
                    }
                    v
                };
                if let Some(o) = out.get_mut(mb as usize) {
                    *o = (pos, q);
                }
            }
            if next == 0 {
                break;
            }
            p = (p as i64 + next as i64) as usize;
        }
        Some(())
    }

    fn seq_offset(&self, seq: usize) -> Option<(&PoseFile, usize)> {
        let (fi, si) = *self.seqs.get(seq)?;
        let f = self.files.get(fi)?;
        let r = R(&f.data);
        let n = r.i32(188)?.max(0) as usize;
        if si >= n {
            return None;
        }
        Some((f, r.i32(192)? as usize + si * 212))
    }

    pub fn seq_flags(&self, seq: usize) -> i32 {
        self.seq_offset(seq).and_then(|(f, s)| R(&f.data).i32(s + 12)).unwrap_or(0)
    }

    fn local_pose_param(&self, f: &PoseFile, s: usize, which: usize, poses: &[f32]) -> (usize, f32) {
        let r = R(&f.data);
        let group = r.i32(s + 68 + which * 4).unwrap_or(1).max(1) as usize;
        let pidx = r.i32(s + 76 + which * 4).unwrap_or(-1);
        if pidx < 0 || group <= 1 {
            return (0, 0.0);
        }
        let mi = f.pose_map.get(pidx as usize).copied().unwrap_or(-1);
        let Some(pd) = (if mi >= 0 { self.pose_params.get(mi as usize) } else { None }) else { return (0, 0.0) };
        let norm = poses.get(mi as usize).copied().unwrap_or(0.0);
        let mut value = norm * (pd.end - pd.start) + pd.start;
        let pstart = r.f32(s + 84 + which * 4).unwrap_or(0.0);
        let pend = r.f32(s + 92 + which * 4).unwrap_or(1.0);
        if pd.looping != 0.0 {
            let wrap = (pstart + pend) / 2.0 + pd.looping / 2.0;
            let shift = pd.looping - wrap;
            value -= pd.looping * ((value + shift) / pd.looping).floor();
        }
        let mut t = if pend != pstart { (value - pstart) / (pend - pstart) } else { 0.0 };
        t = t.clamp(0.0, 1.0);
        let x = t * (group - 1) as f32;
        let mut i = x.floor() as usize;
        if i >= group - 1 {
            i = group - 2;
        }
        (i, x - i as f32)
    }

    pub fn sequence_pose(&self, seq: usize, cycle: f32, poses: &[f32]) -> Option<(Vec<Bone>, i32, Vec<f32>)> {
        let (f, s) = self.seq_offset(seq)?;
        let r = R(&f.data);
        let flags = r.i32(s + 12)?;
        let aii = r.i32(s + 60)?;
        if aii == 0 {
            return None;
        }
        let g0 = r.i32(s + 68)?.max(1) as usize;
        let wl = r.i32(s + 156).unwrap_or(0);
        let fb_count = f.bones.len();
        let wmap: Vec<f32> = (0..self.bones.len())
            .map(|mb| {
                if wl == 0 {
                    return 1.0;
                }
                let fbone = f.bone_map.iter().position(|&x| x == mb as i32);
                match fbone {
                    Some(b) if b < fb_count => r.f32((s as i64 + wl as i64) as usize + b * 4).unwrap_or(1.0),
                    _ => 0.0,
                }
            })
            .collect();
        let (i0, s0) = self.local_pose_param(f, s, 0, poses);
        let (i1, s1) = self.local_pose_param(f, s, 1, poses);
        let anim_at = |a: usize, b: usize| -> Option<usize> { r.i16((s as i64 + aii as i64) as usize + (b * g0 + a) * 2).filter(|v| *v >= 0).map(|v| v as usize) };
        let base = if flags & STUDIO_DELTA != 0 { vec![([0.0; 3], [0.0, 0.0, 0.0, 1.0]); self.bones.len()] } else { self.default_pose() };
        let sample = |a: usize, b: usize| -> Vec<Bone> {
            let mut out = base.clone();
            if let Some(an) = anim_at(a, b) {
                let _ = self.sample_anim(f, an, cycle, &mut out, &|mb| wmap.get(mb).copied().unwrap_or(0.0));
            }
            out
        };
        let mut pose = sample(i0, i1);
        if s0 > 0.001 {
            let p2 = sample(i0 + 1, i1);
            blend_bones(&mut pose, &p2, s0);
        }
        if s1 > 0.001 {
            let mut p3 = sample(i0, i1 + 1);
            if s0 > 0.001 {
                let p4 = sample(i0 + 1, i1 + 1);
                blend_bones(&mut p3, &p4, s0);
            }
            blend_bones(&mut pose, &p3, s1);
        }
        for (k, w) in wmap.iter().enumerate() {
            if *w <= 0.0 && flags & STUDIO_DELTA == 0 {
                pose[k] = (self.bones[k].pos, self.bones[k].quat);
            }
        }
        Some((pose, flags, wmap))
    }

    pub fn accumulate(&self, pose: &mut [Bone], seq: usize, cycle: f32, weight: f32, poses: &[f32], depth: usize) {
        if weight <= 0.0 || depth > 4 {
            return;
        }
        let Some((layer, flags, wmap)) = self.sequence_pose(seq, cycle, poses) else { return };
        if flags & STUDIO_DELTA != 0 {
            for (k, b) in pose.iter_mut().enumerate() {
                let w = weight * wmap.get(k).copied().unwrap_or(0.0);
                if w <= 0.0 {
                    continue;
                }
                let (lp, lq) = layer[k];
                let q = quat_ma(b.1, w, lq);
                let p = [b.0[0] + lp[0] * w, b.0[1] + lp[1] * w, b.0[2] + lp[2] * w];
                *b = (p, q);
            }
        } else {
            for (k, b) in pose.iter_mut().enumerate() {
                let w = weight * wmap.get(k).copied().unwrap_or(0.0);
                if w <= 0.0 {
                    continue;
                }
                let (lp, lq) = layer[k];
                b.1 = quat_blend(b.1, lq, w);
                b.0 = [b.0[0] + (lp[0] - b.0[0]) * w, b.0[1] + (lp[1] - b.0[1]) * w, b.0[2] + (lp[2] - b.0[2]) * w];
            }
        }
        self.autolayers(pose, seq, cycle, weight, poses, false, depth);
        self.autolayers(pose, seq, cycle, weight, poses, true, depth);
        let _ = flags & (STUDIO_POST | STUDIO_LOOPING);
    }

    fn autolayers(&self, pose: &mut [Bone], seq: usize, cycle: f32, weight: f32, poses: &[f32], post: bool, depth: usize) {
        let Some((f, s)) = self.seq_offset(seq) else { return };
        let r = R(&f.data);
        let n = r.i32(s + 148).unwrap_or(0).clamp(0, 32) as usize;
        let idx = r.i32(s + 152).unwrap_or(0) as i64;
        for i in 0..n {
            let a = (s as i64 + idx) as usize + i * 24;
            let lseq = r.i16(a).unwrap_or(-1);
            let ipose = r.i16(a + 2).unwrap_or(-1);
            let flags = r.i32(a + 4).unwrap_or(0);
            let start = r.f32(a + 8).unwrap_or(0.0);
            let peak = r.f32(a + 12).unwrap_or(0.0);
            let tail = r.f32(a + 16).unwrap_or(0.0);
            let end = r.f32(a + 20).unwrap_or(0.0);
            if (flags & STUDIO_AL_POST != 0) != post || flags & STUDIO_AL_LOCAL != 0 || lseq < 0 {
                continue;
            }
            let Some(target) = self.seqs.iter().position(|&(fi, si)| std::ptr::eq(&self.files[fi], f) && si == lseq as usize) else { continue };
            let index = if flags & STUDIO_AL_POSE != 0 {
                let mi = f.pose_map.get(ipose.max(0) as usize).copied().unwrap_or(-1);
                match self.pose_params.get(mi.max(0) as usize) {
                    Some(pd) if mi >= 0 => poses.get(mi as usize).copied().unwrap_or(0.0) * (pd.end - pd.start) + pd.start,
                    _ => 0.0,
                }
            } else {
                cycle
            };
            let mut w = if index < start || index >= end {
                0.0
            } else if index < peak && start != peak {
                (index - start) / (peak - start)
            } else if index > tail && end != tail {
                (end - index) / (end - tail)
            } else {
                1.0
            };
            if flags & STUDIO_AL_SPLINE != 0 {
                w = 3.0 * w * w - 2.0 * w * w * w;
            }
            let lc = if flags & STUDIO_AL_NOBLEND != 0 || flags & STUDIO_AL_XFADE != 0 { cycle } else { cycle };
            self.accumulate(pose, target, lc, w * weight, poses, depth + 1);
        }
    }

    pub fn to_model(&self, pose: &[Bone]) -> Vec<Mat34> {
        let mut out: Vec<Mat34> = Vec::with_capacity(pose.len());
        for (i, (p, q)) in pose.iter().enumerate() {
            let local = quat_matrix(*q, *p);
            let parent = self.bones.get(i).map(|b| b.parent).unwrap_or(-1);
            let m = if parent >= 0 && (parent as usize) < out.len() { concat(&out[parent as usize], &local) } else { local };
            out.push(m);
        }
        out
    }

    pub fn compute(&self, seq: i32, cycle: f32, poses: &[f32], layers: &[(i32, f32, f32, i32)]) -> Vec<Mat34> {
        let pose = self.local_pose(seq, cycle, poses, layers);
        self.to_model(&pose)
    }

    pub fn normalize_poses(&self, raw: &dyn Fn(&str) -> Option<f32>) -> Vec<f32> {
        self.pose_params
            .iter()
            .map(|p| {
                let v = raw(&p.name.to_ascii_lowercase()).unwrap_or(0.0);
                if p.end != p.start {
                    ((v - p.start) / (p.end - p.start)).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            })
            .collect()
    }

    pub fn local_pose(&self, seq: i32, cycle: f32, poses: &[f32], layers: &[(i32, f32, f32, i32)]) -> Vec<Bone> {
        let mut pose = self.default_pose();
        if seq >= 0 {
            if let Some((p, flags, _)) = self.sequence_pose(seq as usize, cycle, poses) {
                if flags & STUDIO_DELTA == 0 {
                    pose = p;
                } else {
                    self.accumulate(&mut pose, seq as usize, cycle, 1.0, poses, 0);
                }
                self.autolayers(&mut pose, seq as usize, cycle, 1.0, poses, false, 0);
            }
        }
        let mut ordered: Vec<&(i32, f32, f32, i32)> = layers.iter().filter(|l| l.2 > 0.0 && l.0 >= 0).collect();
        ordered.sort_by_key(|l| l.3);
        for l in ordered {
            self.accumulate(&mut pose, l.0 as usize, l.1, l.2, poses, 0);
        }
        for s in 0..self.seqs.len() {
            if s as i32 != seq && self.seq_flags(s) & STUDIO_AUTOPLAY != 0 {
                self.accumulate(&mut pose, s, 0.0, 1.0, poses, 0);
            }
        }
        if seq >= 0 {
            self.autolayers(&mut pose, seq as usize, cycle, 1.0, poses, true, 0);
        }
        pose
    }
}

fn quat_align(p: Quat, q: Quat) -> Quat {
    let a = (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2) + (p[3] - q[3]).powi(2);
    let b = (p[0] + q[0]).powi(2) + (p[1] + q[1]).powi(2) + (p[2] + q[2]).powi(2) + (p[3] + q[3]).powi(2);
    if a > b {
        [-q[0], -q[1], -q[2], -q[3]]
    } else {
        q
    }
}

fn quat_norm(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 0.0 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

pub fn quat_blend(p: Quat, q: Quat, t: f32) -> Quat {
    let q2 = quat_align(p, q);
    let sclp = 1.0 - t;
    quat_norm([sclp * p[0] + t * q2[0], sclp * p[1] + t * q2[1], sclp * p[2] + t * q2[2], sclp * p[3] + t * q2[3]])
}

fn quat_mult(p: Quat, q: Quat) -> Quat {
    let q = quat_align(p, q);
    [
        p[0] * q[3] + p[1] * q[2] - p[2] * q[1] + p[3] * q[0],
        -p[0] * q[2] + p[1] * q[3] + p[2] * q[0] + p[3] * q[1],
        p[0] * q[1] - p[1] * q[0] + p[2] * q[3] + p[3] * q[2],
        -p[0] * q[0] - p[1] * q[1] - p[2] * q[2] + p[3] * q[3],
    ]
}

fn quat_ma(p: Quat, s: f32, q: Quat) -> Quat {
    let ident = [0.0, 0.0, 0.0, 1.0];
    let q1 = quat_blend(ident, q, s);
    quat_norm(quat_mult(p, q1))
}

fn blend_bones(a: &mut [Bone], b: &[Bone], s: f32) {
    for (x, y) in a.iter_mut().zip(b.iter()) {
        x.1 = quat_blend(x.1, y.1, s);
        x.0 = [x.0[0] + (y.0[0] - x.0[0]) * s, x.0[1] + (y.0[1] - x.0[1]) * s, x.0[2] + (y.0[2] - x.0[2]) * s];
    }
}

pub fn ray_obb(m: &Mat34, bmin: [f32; 3], bmax: [f32; 3], start: [f32; 3], end: [f32; 3]) -> Option<(f32, [f32; 3])> {
    let ds = [start[0] - m[0][3], start[1] - m[1][3], start[2] - m[2][3]];
    let de = [end[0] - m[0][3], end[1] - m[1][3], end[2] - m[2][3]];
    let c2 = |k: usize| {
        let l = m[0][k] * m[0][k] + m[1][k] * m[1][k] + m[2][k] * m[2][k];
        if l > 0.0 {
            1.0 / l
        } else {
            1.0
        }
    };
    let (i0, i1, i2) = (c2(0), c2(1), c2(2));
    let to_local = |v: [f32; 3]| [(m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2]) * i0, (m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2]) * i1, (m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]) * i2];
    let ls = to_local(ds);
    let le = to_local(de);
    let mut tmin = 0.0f32;
    let mut tmax = 1.0f32;
    let mut axis = 3usize;
    let mut sign = 0.0f32;
    for k in 0..3 {
        let d = le[k] - ls[k];
        if d.abs() < 1e-9 {
            if ls[k] < bmin[k] || ls[k] > bmax[k] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let mut t1 = (bmin[k] - ls[k]) * inv;
        let mut t2 = (bmax[k] - ls[k]) * inv;
        let mut sg = -1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            sg = 1.0;
        }
        if t1 > tmin {
            tmin = t1;
            axis = k;
            sign = sg;
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }
    let n = if axis < 3 {
        let v = [m[0][axis] * sign, m[1][axis] * sign, m[2][axis] * sign];
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l > 0.0 {
            [v[0] / l, v[1] / l, v[2] / l]
        } else {
            v
        }
    } else {
        [0.0; 3]
    };
    Some((tmin, n))
}
