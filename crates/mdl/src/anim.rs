pub type Quat = [f32; 4];
pub type Mat34 = [[f32; 4]; 3];

const ANIM_RAWPOS: u8 = 0x01;
const ANIM_RAWROT: u8 = 0x02;
const ANIM_ANIMPOS: u8 = 0x04;
const ANIM_ANIMROT: u8 = 0x08;
const ANIM_DELTA: u8 = 0x10;
const ANIM_RAWROT2: u8 = 0x20;
const BONE_HAS_SAVEFRAME_POS: i32 = 0x0020_0000;
const BONE_HAS_SAVEFRAME_ROT64: i32 = 0x0040_0000;
const BONE_HAS_SAVEFRAME_ROT32: i32 = 0x0080_0000;

#[derive(Debug, Clone, Copy)]
pub struct BoneDefault {
    pub parent: i32,
    pub pos: [f32; 3],
    pub quat: Quat,
    pub rot: [f32; 3],
    pub posscale: [f32; 3],
    pub rotscale: [f32; 3],
    pub flags: i32,
}

pub(crate) struct R<'a>(pub(crate) &'a [u8]);

impl R<'_> {
    pub(crate) fn u8(&self, o: usize) -> Option<u8> {
        self.0.get(o).copied()
    }
    pub(crate) fn i16(&self, o: usize) -> Option<i16> {
        self.0.get(o..o + 2).map(|b| i16::from_le_bytes(b.try_into().unwrap()))
    }
    pub(crate) fn u16(&self, o: usize) -> Option<u16> {
        self.0.get(o..o + 2).map(|b| u16::from_le_bytes(b.try_into().unwrap()))
    }
    pub(crate) fn i32(&self, o: usize) -> Option<i32> {
        self.0.get(o..o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()))
    }
    pub(crate) fn u64(&self, o: usize) -> Option<u64> {
        self.0.get(o..o + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    }
    pub(crate) fn f32(&self, o: usize) -> Option<f32> {
        self.0.get(o..o + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()))
    }
    pub(crate) fn v3(&self, o: usize) -> Option<[f32; 3]> {
        Some([self.f32(o)?, self.f32(o + 4)?, self.f32(o + 8)?])
    }
}

pub(crate) fn half(h: u16) -> f32 {
    let s = ((h >> 15) & 1) as u32;
    let e = ((h >> 10) & 0x1f) as i32;
    let m = (h & 0x3ff) as u32;
    let v = if e == 0 {
        (m as f32) * (1.0 / 16_777_216.0)
    } else if e == 31 {
        if m == 0 {
            65504.0
        } else {
            0.0
        }
    } else {
        f32::from_bits(((e - 15 + 127) as u32) << 23 | (m << 13))
    };
    if s == 1 {
        -v
    } else {
        v
    }
}

pub(crate) fn quat48(r: &R, o: usize) -> Option<Quat> {
    let a = r.u16(o)? as i32;
    let b = r.u16(o + 2)? as i32;
    let c = r.u16(o + 4)? as i32;
    let x = (a - 32768) as f32 * (1.0 / 32768.0);
    let y = (b - 32768) as f32 * (1.0 / 32768.0);
    let z = ((c & 0x7fff) - 16384) as f32 * (1.0 / 16384.0);
    let mut w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
    if c & 0x8000 != 0 {
        w = -w;
    }
    Some([x, y, z, w])
}

pub(crate) fn quat64(r: &R, o: usize) -> Option<Quat> {
    let v = r.u64(o)?;
    let xs = (v & 0x1f_ffff) as i64;
    let ys = ((v >> 21) & 0x1f_ffff) as i64;
    let zs = ((v >> 42) & 0x1f_ffff) as i64;
    let wneg = (v >> 63) & 1;
    let x = (xs - 1_048_576) as f32 * (1.0 / 1_048_576.5);
    let y = (ys - 1_048_576) as f32 * (1.0 / 1_048_576.5);
    let z = (zs - 1_048_576) as f32 * (1.0 / 1_048_576.5);
    let mut w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
    if wneg != 0 {
        w = -w;
    }
    Some([x, y, z, w])
}

pub(crate) fn quat32(r: &R, o: usize) -> Option<Quat> {
    let v = r.i32(o)? as u32;
    let xs = (v & 0x7ff) as i32;
    let ys = ((v >> 11) & 0x3ff) as i32;
    let zs = ((v >> 21) & 0x3ff) as i32;
    let wneg = (v >> 31) & 1;
    let x = (xs - 1024) as f32 * (1.0 / 1024.0);
    let y = (ys - 512) as f32 * (1.0 / 512.0);
    let z = (zs - 512) as f32 * (1.0 / 512.0);
    let mut w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
    if wneg != 0 {
        w = -w;
    }
    Some([x, y, z, w])
}

pub(crate) fn vec48(r: &R, o: usize) -> Option<[f32; 3]> {
    Some([half(r.u16(o)?), half(r.u16(o + 2)?), half(r.u16(o + 4)?)])
}

pub fn radian_euler_quat(a: [f32; 3]) -> Quat {
    let (sy, cy) = (a[2] * 0.5).sin_cos();
    let (sp, cp) = (a[1] * 0.5).sin_cos();
    let (sr, cr) = (a[0] * 0.5).sin_cos();
    [sr * cp * cy - cr * sp * sy, cr * sp * cy + sr * cp * sy, cr * cp * sy - sr * sp * cy, cr * cp * cy + sr * sp * sy]
}

pub(crate) fn extract(r: &R, mut p: usize, frame: i32, scale: f32) -> f32 {
    let mut k = frame;
    let mut guard = 0;
    loop {
        let (Some(valid), Some(total)) = (r.u8(p), r.u8(p + 1)) else { return 0.0 };
        if total as i32 > k {
            let idx = if valid as i32 > k { k + 1 } else { valid as i32 };
            return r.i16(p + idx as usize * 2).unwrap_or(0) as f32 * scale;
        }
        k -= total as i32;
        p += (valid as usize + 1) * 2;
        guard += 1;
        if guard > 100_000 {
            return 0.0;
        }
        if r.u8(p + 1).unwrap_or(0) == 0 {
            return 0.0;
        }
    }
}

pub fn bone_defaults(data: &[u8]) -> Vec<BoneDefault> {
    let r = R(data);
    let n = r.i32(156).unwrap_or(0).clamp(0, 1024) as usize;
    let base = r.i32(160).unwrap_or(0).max(0) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let b = base + i * 216;
        let Some(parent) = r.i32(b + 4) else { break };
        out.push(BoneDefault {
            parent,
            pos: r.v3(b + 32).unwrap_or([0.0; 3]),
            quat: [r.f32(b + 44).unwrap_or(0.0), r.f32(b + 48).unwrap_or(0.0), r.f32(b + 52).unwrap_or(0.0), r.f32(b + 56).unwrap_or(1.0)],
            rot: r.v3(b + 60).unwrap_or([0.0; 3]),
            posscale: r.v3(b + 72).unwrap_or([0.0; 3]),
            rotscale: r.v3(b + 84).unwrap_or([0.0; 3]),
            flags: r.i32(b + 160).unwrap_or(0),
        });
    }
    out
}

pub fn sequence_count(data: &[u8]) -> usize {
    R(data).i32(188).unwrap_or(0).max(0) as usize
}

pub fn sequence_pose(data: &[u8], seq: usize, frame: i32) -> Option<Vec<([f32; 3], Quat)>> {
    sequence_pose_blend(data, seq, 0, frame)
}

pub fn sequence_blend_info(data: &[u8], seq: usize) -> Option<([i32; 2], [i32; 2], [f32; 2], [f32; 2])> {
    let r = R(data);
    let numseq = r.i32(188)?.max(0) as usize;
    if seq >= numseq {
        return None;
    }
    let s = r.i32(192)? as usize + seq * 212;
    Some(([r.i32(s + 68)?, r.i32(s + 72)?], [r.i32(s + 76)?, r.i32(s + 80)?], [r.f32(s + 84)?, r.f32(s + 88)?], [r.f32(s + 92)?, r.f32(s + 96)?]))
}

pub fn sequence_pose_blend(data: &[u8], seq: usize, blend: usize, frame: i32) -> Option<Vec<([f32; 3], Quat)>> {
    let r = R(data);
    let bones = bone_defaults(data);
    let mut pose: Vec<([f32; 3], Quat)> = bones.iter().map(|b| (b.pos, b.quat)).collect();
    let numseq = r.i32(188)?.max(0) as usize;
    if seq >= numseq {
        return Some(pose);
    }
    let s = r.i32(192)? as usize + seq * 212;
    let animindexindex = r.i32(s + 60)?;
    if animindexindex == 0 {
        return Some(pose);
    }
    let anim = r.i16((s as i64 + animindexindex as i64) as usize + blend * 2)?;
    let numanim = r.i32(180)?.max(0) as usize;
    if anim < 0 || anim as usize >= numanim {
        return Some(pose);
    }
    let weightlist = r.i32(s + 156).unwrap_or(0);
    let vals = anim_pose(data, anim as usize, frame)?;
    for (b, v) in vals.into_iter().enumerate() {
        let w = if weightlist == 0 { 1.0 } else { r.f32((s as i64 + weightlist as i64) as usize + b * 4).unwrap_or(1.0) };
        if let (Some(v), true) = (v, w > 0.0) {
            if b < pose.len() {
                pose[b] = v;
            }
        }
    }
    Some(pose)
}

pub fn quat_mul(p: Quat, q: Quat) -> Quat {
    [
        p[0] * q[3] + p[1] * q[2] - p[2] * q[1] + p[3] * q[0],
        -p[0] * q[2] + p[1] * q[3] + p[2] * q[0] + p[3] * q[1],
        p[0] * q[1] - p[1] * q[0] + p[2] * q[3] + p[3] * q[2],
        -p[0] * q[0] - p[1] * q[1] - p[2] * q[2] + p[3] * q[3],
    ]
}

pub fn quat_slerp(p: Quat, q: Quat, t: f32) -> Quat {
    let mut q = q;
    let mut d = p[0] * q[0] + p[1] * q[1] + p[2] * q[2] + p[3] * q[3];
    if d < 0.0 {
        q = [-q[0], -q[1], -q[2], -q[3]];
        d = -d;
    }
    let (s0, s1) = if d < 0.9999 {
        let om = d.clamp(-1.0, 1.0).acos();
        let so = om.sin();
        (((1.0 - t) * om).sin() / so, (t * om).sin() / so)
    } else {
        (1.0 - t, t)
    };
    let o = [s0 * p[0] + s1 * q[0], s0 * p[1] + s1 * q[1], s0 * p[2] + s1 * q[2], s0 * p[3] + s1 * q[3]];
    let l = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2] + o[3] * o[3]).sqrt().max(1e-9);
    [o[0] / l, o[1] / l, o[2] / l, o[3] / l]
}

pub fn pose_with_params(data: &[u8], seq: usize, frame: i32, params: &dyn Fn(usize) -> f32) -> Option<Vec<([f32; 3], Quat)>> {
    let r = R(data);
    let mut pose = sequence_pose(data, seq, frame)?;
    let numseq = r.i32(188)?.max(0) as usize;
    let si = r.i32(192)? as usize;
    for k in 0..numseq {
        let s = si + k * 212;
        let flags = r.i32(s + 12)?;
        if flags & 0x8 == 0 || flags & 0x4 == 0 {
            continue;
        }
        let g0 = r.i32(s + 68)?.max(1) as usize;
        let g1 = r.i32(s + 72)?.max(1) as usize;
        if g1 != 1 {
            continue;
        }
        let pi = r.i32(s + 76)?;
        let (ps, pe) = (r.f32(s + 84)?, r.f32(s + 92)?);
        let t = if pi >= 0 && pe != ps { ((params(pi as usize) - ps) / (pe - ps)).clamp(0.0, 1.0) } else { 0.0 };
        let sp = t * (g0 - 1) as f32;
        let i0 = (sp.floor() as usize).min(g0 - 1);
        let i1 = (i0 + 1).min(g0 - 1);
        let f = sp - i0 as f32;
        let aii = r.i32(s + 60)?;
        let a0 = r.i16((s as i64 + aii as i64) as usize + i0 * 2)?;
        let a1 = r.i16((s as i64 + aii as i64) as usize + i1 * 2)?;
        if a0 < 0 || a1 < 0 {
            continue;
        }
        let v0 = anim_pose(data, a0 as usize, 0)?;
        let v1 = anim_pose(data, a1 as usize, 0)?;
        for b in 0..pose.len() {
            let d0 = v0.get(b).copied().flatten();
            let d1 = v1.get(b).copied().flatten();
            if d0.is_none() && d1.is_none() {
                continue;
            }
            let z = ([0.0f32; 3], [0.0f32, 0.0, 0.0, 1.0]);
            let (p0, q0) = d0.unwrap_or(z);
            let (p1, q1) = d1.unwrap_or(z);
            let dp = [p0[0] + (p1[0] - p0[0]) * f, p0[1] + (p1[1] - p0[1]) * f, p0[2] + (p1[2] - p0[2]) * f];
            let dq = quat_slerp(q0, q1, f);
            let (bp, bq) = pose[b];
            pose[b] = ([bp[0] + dp[0], bp[1] + dp[1], bp[2] + dp[2]], quat_mul(bq, dq));
        }
    }
    Some(pose)
}

pub fn anim_pose(data: &[u8], anim: usize, frame: i32) -> Option<Vec<Option<([f32; 3], Quat)>>> {
    let r = R(data);
    let bones = bone_defaults(data);
    let mut out: Vec<Option<([f32; 3], Quat)>> = vec![None; bones.len()];
    let numanim = r.i32(180)?.max(0) as usize;
    if anim >= numanim {
        return Some(out);
    }
    let a = r.i32(184)? as usize + anim as usize * 100;
    let numframes = r.i32(a + 16)?.max(1);
    let frame = frame.clamp(0, numframes - 1);
    let animblock = r.i32(a + 52)?;
    let animindex = r.i32(a + 56)?;
    let sectionindex = r.i32(a + 80).unwrap_or(0);
    let sectionframes = r.i32(a + 84).unwrap_or(0);
    let (block, index, local_frame) = if sectionframes != 0 && sectionindex != 0 {
        let sec = (frame / sectionframes) as usize;
        let so = (a as i64 + sectionindex as i64) as usize + sec * 8;
        (r.i32(so)?, r.i32(so + 4)?, frame - sec as i32 * sectionframes)
    } else {
        (animblock, animindex, frame)
    };
    if block != 0 {
        let zero_index = r.i32(a + 92).unwrap_or(0);
        if frame == 0 && zero_index != 0 {
            let mut p = (a as i64 + zero_index as i64) as usize;
            for (i, b) in bones.iter().enumerate() {
                if b.flags & BONE_HAS_SAVEFRAME_POS != 0 {
                    if let Some(v) = vec48(&r, p) {
                        out[i] = Some((v, out[i].map(|o| o.1).unwrap_or(b.quat)));
                    }
                    p += 6;
                }
                if b.flags & BONE_HAS_SAVEFRAME_ROT64 != 0 {
                    if let Some(q) = quat64(&r, p) {
                        out[i] = Some((out[i].map(|o| o.0).unwrap_or(b.pos), q));
                    }
                    p += 8;
                } else if b.flags & BONE_HAS_SAVEFRAME_ROT32 != 0 {
                    if let Some(q) = quat32(&r, p) {
                        out[i] = Some((out[i].map(|o| o.0).unwrap_or(b.pos), q));
                    }
                    p += 4;
                }
            }
        }
        return Some(out);
    }
    let mut p = (a as i64 + index as i64) as usize;
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > 4096 {
            break;
        }
        let bone = r.u8(p)? as usize;
        let flags = r.u8(p + 1)?;
        let next = r.i16(p + 2)?;
        if bone < bones.len() {
            let bd = &bones[bone];
            let hdr = p + 4;
            let q = if flags & ANIM_RAWROT != 0 {
                quat48(&r, hdr)?
            } else if flags & ANIM_RAWROT2 != 0 {
                quat64(&r, hdr)?
            } else if flags & ANIM_ANIMROT == 0 {
                if flags & ANIM_DELTA != 0 {
                    [0.0, 0.0, 0.0, 1.0]
                } else {
                    bd.quat
                }
            } else {
                let mut ang = [0.0f32; 3];
                for (j, v) in ang.iter_mut().enumerate() {
                    let off = r.i16(hdr + j * 2)?;
                    if off > 0 {
                        *v = extract(&r, hdr + off as usize, local_frame, bd.rotscale[j]);
                    }
                }
                if flags & ANIM_DELTA == 0 {
                    for j in 0..3 {
                        ang[j] += bd.rot[j];
                    }
                }
                radian_euler_quat(ang)
            };
            let pos = if flags & ANIM_RAWPOS != 0 {
                let off = hdr + if flags & ANIM_RAWROT != 0 { 6 } else { 0 } + if flags & ANIM_RAWROT2 != 0 { 8 } else { 0 };
                vec48(&r, off)?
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
                    let off = r.i16(pv + j * 2)?;
                    if off > 0 {
                        *x = extract(&r, pv + off as usize, local_frame, bd.posscale[j]);
                    }
                }
                if flags & ANIM_DELTA == 0 {
                    for j in 0..3 {
                        v[j] += bd.pos[j];
                    }
                }
                v
            };
            out[bone] = Some((pos, q));
        }
        if next == 0 {
            break;
        }
        p = (p as i64 + next as i64) as usize;
    }
    Some(out)
}

pub fn quat_matrix(q: Quat, pos: [f32; 3]) -> Mat34 {
    let [x, y, z, w] = q;
    [
        [1.0 - 2.0 * y * y - 2.0 * z * z, 2.0 * x * y - 2.0 * w * z, 2.0 * x * z + 2.0 * w * y, pos[0]],
        [2.0 * x * y + 2.0 * w * z, 1.0 - 2.0 * x * x - 2.0 * z * z, 2.0 * y * z - 2.0 * w * x, pos[1]],
        [2.0 * x * z - 2.0 * w * y, 2.0 * y * z + 2.0 * w * x, 1.0 - 2.0 * x * x - 2.0 * y * y, pos[2]],
    ]
}

pub fn concat(a: &Mat34, b: &Mat34) -> Mat34 {
    let mut o = [[0.0f32; 4]; 3];
    for i in 0..3 {
        for j in 0..4 {
            o[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + if j == 3 { a[i][3] } else { 0.0 };
        }
    }
    o
}

pub fn pose_to_model(data: &[u8], pose: &[([f32; 3], Quat)]) -> Vec<Mat34> {
    let bones = bone_defaults(data);
    let mut out: Vec<Mat34> = Vec::with_capacity(pose.len());
    for (i, (p, q)) in pose.iter().enumerate() {
        let local = quat_matrix(*q, *p);
        let parent = bones.get(i).map(|b| b.parent).unwrap_or(-1);
        let m = if parent >= 0 && (parent as usize) < out.len() { concat(&out[parent as usize], &local) } else { local };
        out.push(m);
    }
    out
}
