use crate::math::*;
use std::sync::Arc;

pub const MAXSTUDIOPOSEPARAM: usize = 24;
pub const MAX_OVERLAYS: usize = 15;
pub const BONE_USED_BY_HITBOX: i32 = 0x100;
pub const BONE_USED_BY_ATTACHMENT: i32 = 0x200;
pub const BONE_USED_BY_ANYTHING: i32 = 0x0007_FF00;
const BONE_FIXED_ALIGNMENT: i32 = 0x0010_0000;
const BONE_HAS_SAVEFRAME_POS: i32 = 0x0020_0000;
const BONE_HAS_SAVEFRAME_ROT: i32 = 0x0040_0000;

pub const STUDIO_LOOPING: i32 = 0x0001;
pub const STUDIO_DELTA: i32 = 0x0004;
pub const STUDIO_AUTOPLAY: i32 = 0x0008;
pub const STUDIO_POST: i32 = 0x0010;
pub const STUDIO_ALLZEROS: i32 = 0x0020;
pub const STUDIO_CYCLEPOSE: i32 = 0x0080;
pub const STUDIO_REALTIME: i32 = 0x0100;
pub const STUDIO_LOCAL: i32 = 0x0200;
pub const STUDIO_OVERRIDE: i32 = 0x0800;
pub const STUDIO_WORLD: i32 = 0x4000;

const STUDIO_AL_SPLINE: i32 = 0x0040;
const STUDIO_AL_XFADE: i32 = 0x0080;
const STUDIO_AL_NOBLEND: i32 = 0x0200;
const STUDIO_AL_LOCAL: i32 = 0x1000;
const STUDIO_AL_POSE: i32 = 0x4000;

const STUDIO_ANIM_RAWPOS: u8 = 0x01;
const STUDIO_ANIM_RAWROT: u8 = 0x02;
const STUDIO_ANIM_ANIMPOS: u8 = 0x04;
const STUDIO_ANIM_ANIMROT: u8 = 0x08;
const STUDIO_ANIM_DELTA: u8 = 0x10;
const STUDIO_ANIM_RAWROT2: u8 = 0x20;

const STUDIO_X: i32 = 0x01;
const STUDIO_Y: i32 = 0x02;
const STUDIO_Z: i32 = 0x04;
const STUDIO_XR: i32 = 0x08;
const STUDIO_YR: i32 = 0x10;
const STUDIO_ZR: i32 = 0x20;
const STUDIO_TYPES: i32 = 0x0003_FFFF;

#[derive(Clone, Copy)]
struct R<'a>(&'a [u8]);

impl<'a> R<'a> {
    #[inline]
    fn u8(&self, o: usize) -> u8 {
        self.0.get(o).copied().unwrap_or(0)
    }
    #[inline]
    fn i16(&self, o: usize) -> i16 {
        self.0.get(o..o + 2).map(|b| i16::from_le_bytes([b[0], b[1]])).unwrap_or(0)
    }
    #[inline]
    fn u16(&self, o: usize) -> u16 {
        self.0.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]])).unwrap_or(0)
    }
    #[inline]
    fn i32(&self, o: usize) -> i32 {
        self.0.get(o..o + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]])).unwrap_or(0)
    }
    #[inline]
    fn u64(&self, o: usize) -> u64 {
        self.0.get(o..o + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).unwrap_or(0)
    }
    #[inline]
    fn f32(&self, o: usize) -> f32 {
        f32::from_bits(self.i32(o) as u32)
    }
    fn v3(&self, o: usize) -> V3 {
        [self.f32(o), self.f32(o + 4), self.f32(o + 8)]
    }
    fn q(&self, o: usize) -> Quat {
        [self.f32(o), self.f32(o + 4), self.f32(o + 8), self.f32(o + 12)]
    }
    fn mat(&self, o: usize) -> Mat {
        let mut m = [[0.0f32; 4]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (c, v) in row.iter_mut().enumerate() {
                *v = self.f32(o + (r * 4 + c) * 4);
            }
        }
        m
    }
    fn cstr(&self, o: usize) -> String {
        let Some(s) = self.0.get(o..) else { return String::new() };
        let end = s.iter().position(|&c| c == 0).unwrap_or(s.len().min(512));
        String::from_utf8_lossy(&s[..end]).into_owned()
    }
    fn rel(&self, base: usize, rel: i32) -> usize {
        (base as i64 + rel as i64).max(0) as usize
    }
    fn relstr(&self, base: usize, rel: i32) -> String {
        if rel == 0 {
            return String::new();
        }
        self.cstr(self.rel(base, rel))
    }
}

fn cnt(n: i32, max: i32) -> usize {
    n.clamp(0, max) as usize
}

fn half(h: u16) -> f32 {
    let sign = (h >> 15) & 1;
    let e = ((h >> 10) & 0x1f) as u32;
    let m = (h & 0x3ff) as u32;
    let v = if e == 31 {
        if m == 0 {
            65504.0
        } else {
            return 0.0;
        }
    } else if e == 0 && m != 0 {
        (m as f32 / 1024.0) * (1.0 / 16384.0)
    } else {
        let be = if e != 0 { (e as i32 - 15 + 127) as u32 } else { 0 };
        f32::from_bits((be << 23) | (m << 13))
    };
    if sign == 1 {
        -v
    } else {
        v
    }
}

fn quat48(r: &R, o: usize) -> Quat {
    let a = r.u16(o) as i32;
    let b = r.u16(o + 2) as i32;
    let c = r.u16(o + 4) as i32;
    let x = ((a - 32768) as f64 * (1.0 / 32768.0)) as f32;
    let y = ((b - 32768) as f64 * (1.0 / 32768.0)) as f32;
    let z = (((c & 0x7fff) - 16384) as f64 * (1.0 / 16384.0)) as f32;
    let mut w = (1.0 - x * x - y * y - z * z).sqrt();
    if c & 0x8000 != 0 {
        w = -w;
    }
    [x, y, z, w]
}

fn quat64(r: &R, o: usize) -> Quat {
    let v = r.u64(o);
    let xs = (v & 0x1f_ffff) as i64;
    let ys = ((v >> 21) & 0x1f_ffff) as i64;
    let zs = ((v >> 42) & 0x1f_ffff) as i64;
    let x = (xs - 1_048_576) as f32 * (1.0 / 1_048_576.5);
    let y = (ys - 1_048_576) as f32 * (1.0 / 1_048_576.5);
    let z = (zs - 1_048_576) as f32 * (1.0 / 1_048_576.5);
    let mut w = (1.0 - x * x - y * y - z * z).sqrt();
    if (v >> 63) & 1 != 0 {
        w = -w;
    }
    [x, y, z, w]
}

fn vec48(r: &R, o: usize) -> V3 {
    [half(r.u16(o)), half(r.u16(o + 2)), half(r.u16(o + 4))]
}

#[derive(Debug, Clone, Default)]
pub struct Bone {
    pub name: String,
    pub parent: i32,
    pub pos: V3,
    pub quat: Quat,
    pub rot: V3,
    pub posscale: V3,
    pub rotscale: V3,
    pub pose_to_bone: Mat,
    pub qalignment: Quat,
    pub flags: i32,
    pub physicsbone: i32,
    pub surfaceprop: String,
    pub contents: i32,
}

#[derive(Debug, Clone, Default)]
pub struct BoneController {
    pub bone: i32,
    pub kind: i32,
    pub start: f32,
    pub end: f32,
    pub inputfield: i32,
}

#[derive(Debug, Clone, Default)]
pub struct HitBox {
    pub bone: i32,
    pub group: i32,
    pub bbmin: V3,
    pub bbmax: V3,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct HitboxSet {
    pub name: String,
    pub boxes: Vec<HitBox>,
}

#[derive(Debug, Clone, Default)]
pub struct AnimDesc {
    pub off: usize,
    pub name: String,
    pub fps: f32,
    pub flags: i32,
    pub numframes: i32,
    pub animblock: i32,
    pub animindex: i32,
    pub sectionindex: i32,
    pub sectionframes: i32,
    pub zeroframespan: i16,
    pub zeroframecount: i16,
    pub zeroframeindex: i32,
    pub numlocalhierarchy: i32,
    pub localhierarchyindex: i32,
    pub nummovements: i32,
    pub movementindex: i32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AutoLayer {
    pub seq: i32,
    pub pose: i32,
    pub flags: i32,
    pub start: f32,
    pub peak: f32,
    pub tail: f32,
    pub end: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct IkLock {
    pub chain: i32,
    pub pos_weight: f32,
    pub local_q_weight: f32,
}

#[derive(Debug, Clone, Default)]
pub struct SeqDesc {
    pub label: String,
    pub activity_name: String,
    pub flags: i32,
    pub actweight: i32,
    pub groupsize: [i32; 2],
    pub paramindex: [i32; 2],
    pub paramstart: [f32; 2],
    pub paramend: [f32; 2],
    pub anims: Vec<i16>,
    pub weights: Vec<f32>,
    pub autolayers: Vec<AutoLayer>,
    pub iklocks: Vec<IkLock>,
    pub posekeys: Option<Vec<f32>>,
    pub cycleposeindex: i32,
    pub fadeintime: f32,
    pub fadeouttime: f32,
    pub lastframe: f32,
    pub keyvalues: String,
}

impl SeqDesc {
    pub fn anim(&self, x: i32, y: i32) -> i32 {
        let x = if x >= self.groupsize[0] { self.groupsize[0] - 1 } else { x };
        let y = if y >= self.groupsize[1] { self.groupsize[1] - 1 } else { y };
        let off = (y * self.groupsize[0] + x).max(0) as usize;
        self.anims.get(off).copied().unwrap_or(0) as i32
    }
    pub fn weight(&self, i: usize) -> f32 {
        self.weights.get(i).copied().unwrap_or(0.0)
    }
    fn pose_key(&self, param: usize, anim: i32) -> f32 {
        self.posekeys.as_ref().and_then(|p| p.get(param * self.groupsize[0].max(0) as usize + anim.max(0) as usize).copied()).unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct PoseParamDesc {
    pub name: String,
    pub flags: i32,
    pub start: f32,
    pub end: f32,
    pub loop_range: f32,
}

#[derive(Debug, Clone, Default)]
pub struct IkChain {
    pub links: Vec<(i32, V3)>,
}

pub type AniLoader = std::sync::Arc<dyn Fn(u64, u64) -> Option<Vec<u8>> + Send + Sync>;

#[derive(Clone, Default)]
pub struct AniSrc(pub Option<AniLoader>);

impl std::fmt::Debug for AniSrc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AniSrc")
    }
}

#[derive(Debug, Clone, Default)]
pub struct Hdr {
    pub data: Vec<u8>,
    pub ani: Option<Vec<u8>>,
    pub ani_loader: AniSrc,
    pub ani_blocks: Vec<std::sync::OnceLock<Option<Box<[u8]>>>>,
    pub name: String,
    pub flags: i32,
    pub bones: Vec<Bone>,
    pub controllers: Vec<BoneController>,
    pub hitbox_sets: Vec<HitboxSet>,
    pub anims: Vec<AnimDesc>,
    pub seqs: Vec<SeqDesc>,
    pub poses: Vec<PoseParamDesc>,
    pub ikchains: Vec<IkChain>,
    pub includes: Vec<String>,
    pub animblock_name: String,
    pub animblocks: Vec<(i32, i32)>,
    pub attachments: Vec<(String, i32)>,
    pub ik_autoplay_chains: Vec<i32>,
}

impl Hdr {
    pub fn parse(data: Vec<u8>) -> Option<Hdr> {
        if data.len() < 408 || &data[0..4] != b"IDST" {
            return None;
        }
        let r = R(&data);
        let version = r.i32(4);
        if !(44..=53).contains(&version) {
            return None;
        }
        let mut h = Hdr { name: r.cstr(12), flags: r.i32(152), ..Default::default() };
        let numbones = cnt(r.i32(156), 1024);
        let boneindex = r.i32(160).max(0) as usize;
        for i in 0..numbones {
            let b = boneindex + i * 216;
            h.bones.push(Bone {
                name: r.relstr(b, r.i32(b)),
                parent: r.i32(b + 4),
                pos: r.v3(b + 32),
                quat: r.q(b + 44),
                rot: r.v3(b + 60),
                posscale: r.v3(b + 72),
                rotscale: r.v3(b + 84),
                pose_to_bone: r.mat(b + 96),
                qalignment: r.q(b + 144),
                flags: r.i32(b + 160),
                physicsbone: r.i32(b + 172),
                surfaceprop: r.relstr(b, r.i32(b + 176)),
                contents: r.i32(b + 180),
            });
        }
        let numbc = cnt(r.i32(164), 64);
        let bcindex = r.i32(168).max(0) as usize;
        for i in 0..numbc {
            let c = bcindex + i * 56;
            h.controllers.push(BoneController { bone: r.i32(c), kind: r.i32(c + 4), start: r.f32(c + 8), end: r.f32(c + 12), inputfield: r.i32(c + 20) });
        }
        let numsets = cnt(r.i32(172), 64);
        let setindex = r.i32(176).max(0) as usize;
        for s in 0..numsets {
            let so = setindex + s * 12;
            let n = cnt(r.i32(so + 4), 1024);
            let hb = r.rel(so, r.i32(so + 8));
            let mut set = HitboxSet { name: r.relstr(so, r.i32(so)), boxes: Vec::with_capacity(n) };
            for i in 0..n {
                let o = hb + i * 68;
                set.boxes.push(HitBox { bone: r.i32(o), group: r.i32(o + 4), bbmin: r.v3(o + 8), bbmax: r.v3(o + 20), name: r.relstr(o, r.i32(o + 32)) });
            }
            h.hitbox_sets.push(set);
        }
        let numanim = cnt(r.i32(180), 65536);
        let animindex = r.i32(184).max(0) as usize;
        for i in 0..numanim {
            let a = animindex + i * 100;
            h.anims.push(AnimDesc {
                off: a,
                name: r.relstr(a, r.i32(a + 4)),
                fps: r.f32(a + 8),
                flags: r.i32(a + 12),
                numframes: r.i32(a + 16),
                nummovements: r.i32(a + 20),
                movementindex: r.i32(a + 24),
                animblock: r.i32(a + 52),
                animindex: r.i32(a + 56),
                numlocalhierarchy: r.i32(a + 72),
                localhierarchyindex: r.i32(a + 76),
                sectionindex: r.i32(a + 80),
                sectionframes: r.i32(a + 84),
                zeroframespan: r.i16(a + 88),
                zeroframecount: r.i16(a + 90),
                zeroframeindex: r.i32(a + 92),
            });
        }
        let numseq = cnt(r.i32(188), 65536);
        let seqindex = r.i32(192).max(0) as usize;
        for i in 0..numseq {
            let s = seqindex + i * 212;
            let groupsize = [r.i32(s + 68).max(1), r.i32(s + 72).max(1)];
            let ng = (groupsize[0] * groupsize[1]).clamp(1, 4096) as usize;
            let aii = r.i32(s + 60);
            let anims = (0..ng).map(|k| if aii != 0 { r.i16(r.rel(s, aii) + k * 2) } else { 0 }).collect();
            let wl = r.i32(s + 156);
            let weights = (0..numbones).map(|k| if wl != 0 { r.f32(r.rel(s, wl) + k * 4) } else { 1.0 }).collect();
            let nal = cnt(r.i32(s + 148), 64);
            let ali = r.rel(s, r.i32(s + 152));
            let autolayers = (0..nal)
                .map(|k| {
                    let o = ali + k * 24;
                    AutoLayer { seq: r.i16(o) as i32, pose: r.i16(o + 2) as i32, flags: r.i32(o + 4), start: r.f32(o + 8), peak: r.f32(o + 12), tail: r.f32(o + 16), end: r.f32(o + 20) }
                })
                .collect();
            let nik = cnt(r.i32(s + 164), 64);
            let iki = r.rel(s, r.i32(s + 168));
            let iklocks = (0..nik)
                .map(|k| {
                    let o = iki + k * 32;
                    IkLock { chain: r.i32(o), pos_weight: r.f32(o + 4), local_q_weight: r.f32(o + 8) }
                })
                .collect();
            let pki = r.i32(s + 160);
            let posekeys = if pki != 0 { Some((0..(groupsize[0] + groupsize[1]) as usize).map(|k| r.f32(r.rel(s, pki) + k * 4)).collect()) } else { None };
            let kvi = r.i32(s + 172);
            let kvs = r.i32(s + 176);
            let keyvalues = if kvs > 0 { r.0.get(r.rel(s, kvi)..r.rel(s, kvi) + kvs as usize).map(|b| String::from_utf8_lossy(b).trim_end_matches('\0').to_string()).unwrap_or_default() } else { String::new() };
            h.seqs.push(SeqDesc {
                label: r.relstr(s, r.i32(s + 4)),
                activity_name: r.relstr(s, r.i32(s + 8)),
                flags: r.i32(s + 12),
                actweight: r.i32(s + 20),
                groupsize,
                paramindex: [r.i32(s + 76), r.i32(s + 80)],
                paramstart: [r.f32(s + 84), r.f32(s + 88)],
                paramend: [r.f32(s + 92), r.f32(s + 96)],
                anims,
                weights,
                autolayers,
                iklocks,
                posekeys,
                cycleposeindex: r.i32(s + 180),
                fadeintime: r.f32(s + 104),
                fadeouttime: r.f32(s + 108),
                lastframe: r.f32(s + 132),
                keyvalues,
            });
        }
        let numatt = cnt(r.i32(240), 1024);
        let attindex = r.i32(244).max(0) as usize;
        for i in 0..numatt {
            let a = attindex + i * 92;
            h.attachments.push((r.relstr(a, r.i32(a)), r.i32(a + 8)));
        }
        let numik = cnt(r.i32(284), 64);
        let ikindex = r.i32(288).max(0) as usize;
        for i in 0..numik {
            let c = ikindex + i * 16;
            let nl = cnt(r.i32(c + 8), 8);
            let li = r.rel(c, r.i32(c + 12));
            h.ikchains.push(IkChain { links: (0..nl).map(|k| (r.i32(li + k * 28), r.v3(li + k * 28 + 4))).collect() });
        }
        let numpose = cnt(r.i32(300), 64);
        let poseindex = r.i32(304).max(0) as usize;
        for i in 0..numpose {
            let p = poseindex + i * 20;
            h.poses.push(PoseParamDesc { name: r.relstr(p, r.i32(p)), flags: r.i32(p + 4), start: r.f32(p + 8), end: r.f32(p + 12), loop_range: r.f32(p + 16) });
        }
        let numikal = cnt(r.i32(320), 64);
        let ikali = r.i32(324).max(0) as usize;
        for i in 0..numikal {
            h.ik_autoplay_chains.push(r.i32(ikali + i * 32));
        }
        let numinc = cnt(r.i32(336), 64);
        let incindex = r.i32(340).max(0) as usize;
        for i in 0..numinc {
            let p = incindex + i * 8;
            let s = r.relstr(p, r.i32(p + 4));
            h.includes.push(s);
        }
        h.animblock_name = r.relstr(0, r.i32(348));
        let numab = cnt(r.i32(352), 65536);
        let abindex = r.i32(356).max(0) as usize;
        for i in 0..numab {
            h.animblocks.push((r.i32(abindex + i * 8), r.i32(abindex + i * 8 + 4)));
        }
        h.data = data;
        Some(h)
    }

    pub fn wants_ani(&self) -> bool {
        self.animblocks.len() > 1 && !self.animblock_name.is_empty()
    }

    fn anim_block(&self, a: &AnimDesc, block: i32, index: i32) -> Option<(&[u8], usize)> {
        if block == -1 {
            return None;
        }
        if block == 0 {
            return Some((&self.data, (a.off as i64 + index as i64).max(0) as usize));
        }
        let b = self.ani_block(block)?;
        Some((b, index.max(0) as usize))
    }

    pub fn ani_block(&self, block: i32) -> Option<&[u8]> {
        if block < 0 || block as usize >= self.animblocks.len() {
            return None;
        }
        let (start, end) = self.animblocks[block as usize];
        if start < 0 || start > end {
            return None;
        }
        if let Some(ani) = self.ani.as_ref() {
            return ani.get(start as usize..end as usize);
        }
        let loader = self.ani_loader.0.as_ref()?;
        let slot = self.ani_blocks.get(block as usize)?;
        slot.get_or_init(|| loader(start as u64, (end - start) as u64).map(|v| v.into_boxed_slice())).as_deref()
    }

    fn section(&self, a: &AnimDesc, i: i32) -> (i32, i32) {
        let r = R(&self.data);
        let o = (a.off as i64 + a.sectionindex as i64 + i as i64 * 8).max(0) as usize;
        (r.i32(o), r.i32(o + 4))
    }

    fn anim_data(&self, a: &AnimDesc, frame: &mut i32) -> Option<(&[u8], usize)> {
        let mut block = a.animblock;
        let mut index = a.animindex;
        let mut section = 0;
        if a.sectionframes != 0 {
            if a.numframes > a.sectionframes && *frame == a.numframes - 1 {
                *frame = 0;
                section = (a.numframes / a.sectionframes) + 1;
            } else {
                section = *frame / a.sectionframes;
                *frame -= section * a.sectionframes;
            }
            let (b, i) = self.section(a, section);
            block = b;
            index = i;
        }
        if block == -1 {
            return None;
        }
        let mut p = self.anim_block(a, block, index);
        if p.is_none() {
            while {
                section -= 1;
                section >= 0
            } {
                let (b, i) = self.section(a, section);
                p = self.anim_block(a, b, i);
                if p.is_some() {
                    *frame = a.sectionframes - 1;
                    break;
                }
            }
        }
        p
    }
}

fn extract2(r: &R, p: Option<usize>, frame: i32, scale: f32) -> (f32, f32) {
    let Some(mut p) = p else { return (0.0, 0.0) };
    let valid = |p: usize| r.u8(p) as i32;
    let total = |p: usize| r.u8(p + 1) as i32;
    let val = |p: usize, k: i32| r.i16(p + k as usize * 2) as f32 * scale;
    if total(p) == 1 && valid(p) == 1 {
        let v = val(p, 1);
        return (v, v);
    }
    let mut k = frame;
    let mut guard = 0;
    while total(p) <= k {
        k -= total(p);
        p += (valid(p) as usize + 1) * 2;
        guard += 1;
        if total(p) == 0 || guard > 100_000 {
            return (0.0, 0.0);
        }
    }
    if valid(p) > k {
        let v1 = val(p, k + 1);
        let v2 = if valid(p) > k + 1 {
            val(p, k + 2)
        } else if total(p) > k + 1 {
            v1
        } else {
            val(p, valid(p) + 2)
        };
        (v1, v2)
    } else {
        let v1 = val(p, valid(p));
        let v2 = if total(p) > k + 1 { v1 } else { val(p, valid(p) + 2) };
        (v1, v2)
    }
}

fn extract1(r: &R, p: Option<usize>, frame: i32, scale: f32) -> f32 {
    let Some(mut p) = p else { return 0.0 };
    let valid = |p: usize| r.u8(p) as i32;
    let total = |p: usize| r.u8(p + 1) as i32;
    let mut k = frame;
    let mut guard = 0;
    while total(p) <= k {
        k -= total(p);
        p += (valid(p) as usize + 1) * 2;
        guard += 1;
        if total(p) == 0 || guard > 100_000 {
            return 0.0;
        }
    }
    if valid(p) > k {
        r.i16(p + (k + 1) as usize * 2) as f32 * scale
    } else {
        r.i16(p + valid(p) as usize * 2) as f32 * scale
    }
}

fn valueptr(r: &R, vp: usize, i: usize) -> Option<usize> {
    let off = r.i16(vp + i * 2);
    if off > 0 {
        Some(vp + off as usize)
    } else {
        None
    }
}

fn calc_bone_quaternion(r: &R, panim: usize, frame: i32, s: f32, b: &Bone) -> Quat {
    let flags = r.u8(panim + 1);
    let data = panim + 4;
    if flags & STUDIO_ANIM_RAWROT != 0 {
        return quat48(r, data);
    }
    if flags & STUDIO_ANIM_RAWROT2 != 0 {
        return quat64(r, data);
    }
    if flags & STUDIO_ANIM_ANIMROT == 0 {
        return if flags & STUDIO_ANIM_DELTA != 0 { [0.0, 0.0, 0.0, 1.0] } else { b.quat };
    }
    let vp = data;
    let mut q;
    if s > 0.001 {
        let (a1x, a2x) = extract2(r, valueptr(r, vp, 0), frame, b.rotscale[0]);
        let (a1y, a2y) = extract2(r, valueptr(r, vp, 1), frame, b.rotscale[1]);
        let (a1z, a2z) = extract2(r, valueptr(r, vp, 2), frame, b.rotscale[2]);
        let mut a1 = [a1x, a1y, a1z];
        let mut a2 = [a2x, a2y, a2z];
        if flags & STUDIO_ANIM_DELTA == 0 {
            for k in 0..3 {
                a1[k] += b.rot[k];
                a2[k] += b.rot[k];
            }
        }
        if a1 != a2 {
            let q1 = angle_quaternion_radian(a1);
            let q2 = angle_quaternion_radian(a2);
            q = quaternion_blend(&q1, &q2, s);
        } else {
            q = angle_quaternion_radian(a1);
        }
    } else {
        let mut a = [extract1(r, valueptr(r, vp, 0), frame, b.rotscale[0]), extract1(r, valueptr(r, vp, 1), frame, b.rotscale[1]), extract1(r, valueptr(r, vp, 2), frame, b.rotscale[2])];
        if flags & STUDIO_ANIM_DELTA == 0 {
            for k in 0..3 {
                a[k] += b.rot[k];
            }
        }
        q = angle_quaternion_radian(a);
    }
    if flags & STUDIO_ANIM_DELTA == 0 && b.flags & BONE_FIXED_ALIGNMENT != 0 {
        q = quaternion_align(&b.qalignment, &q);
    }
    q
}

fn calc_bone_position(r: &R, panim: usize, frame: i32, s: f32, b: &Bone) -> V3 {
    let flags = r.u8(panim + 1);
    let data = panim + 4;
    if flags & STUDIO_ANIM_RAWPOS != 0 {
        let off = data + if flags & STUDIO_ANIM_RAWROT != 0 { 6 } else { 0 } + if flags & STUDIO_ANIM_RAWROT2 != 0 { 8 } else { 0 };
        return vec48(r, off);
    }
    if flags & STUDIO_ANIM_ANIMPOS == 0 {
        return if flags & STUDIO_ANIM_DELTA != 0 { [0.0; 3] } else { b.pos };
    }
    let vp = data + if flags & STUDIO_ANIM_ANIMROT != 0 { 6 } else { 0 };
    let mut pos = [0.0f32; 3];
    if s > 0.001 {
        for j in 0..3 {
            let (v1, v2) = extract2(r, valueptr(r, vp, j), frame, b.posscale[j]);
            pos[j] = (v1 as f64 * (1.0 - s as f64) + v2 as f64 * s as f64) as f32;
        }
    } else {
        for j in 0..3 {
            pos[j] = extract1(r, valueptr(r, vp, j), frame, b.posscale[j]);
        }
    }
    if flags & STUDIO_ANIM_DELTA == 0 {
        for j in 0..3 {
            pos[j] += b.pos[j];
        }
    }
    pos
}

pub struct Group {
    pub hdr: Arc<Hdr>,
    pub master_seq: Vec<i32>,
    pub master_anim: Vec<i32>,
    pub bone_map: Vec<i32>,
    pub master_bone: Vec<i32>,
    pub master_pose: Vec<i32>,
}

pub struct Studio {
    pub groups: Vec<Group>,
    pub seq: Vec<(u32, u32)>,
    pub anim: Vec<(u32, u32)>,
    pub poses: Vec<PoseParamDesc>,
    pub bone_flags: Vec<i32>,
    pub bone_parent: Vec<i32>,
    pub autoplay: Vec<u32>,
    pub ikchains: Vec<IkChain>,
    pub is_virtual: bool,
}

pub trait HdrSource {
    fn hdr(&mut self, path: &str) -> Option<Arc<Hdr>>;
}

impl Studio {
    pub fn build(root: Arc<Hdr>, src: &mut dyn HdrSource) -> Studio {
        let is_virtual = !root.includes.is_empty();
        let mut st = Studio {
            groups: Vec::new(),
            seq: Vec::new(),
            anim: Vec::new(),
            poses: Vec::new(),
            bone_flags: root.bones.iter().map(|b| b.flags).collect(),
            bone_parent: root.bones.iter().map(|b| b.parent).collect(),
            autoplay: Vec::new(),
            ikchains: root.ikchains.clone(),
            is_virtual,
        };
        st.groups.push(Group { hdr: root.clone(), master_seq: Vec::new(), master_anim: Vec::new(), bone_map: Vec::new(), master_bone: Vec::new(), master_pose: Vec::new() });
        st.append_models(0, src, 0);
        for (i, s) in st.seq.iter().enumerate() {
            if st.groups[s.0 as usize].hdr.seqs[s.1 as usize].flags & STUDIO_AUTOPLAY != 0 {
                st.autoplay.push(i as u32);
            }
        }
        st
    }

    fn append_models(&mut self, group: usize, src: &mut dyn HdrSource, depth: usize) {
        let hdr = self.groups[group].hdr.clone();
        self.append_sequences(group, &hdr);
        self.append_animations(group, &hdr);
        self.append_bonemap(group, &hdr);
        self.append_attachments(group, &hdr);
        self.append_poses(group, &hdr);
        self.append_iklocks(group, &hdr);
        if depth > 16 {
            return;
        }
        let mut list = Vec::new();
        for inc in &hdr.includes {
            if let Some(h) = src.hdr(inc) {
                list.push(h);
            }
        }
        for h in list {
            let g = self.groups.len();
            self.groups.push(Group { hdr: h, master_seq: Vec::new(), master_anim: Vec::new(), bone_map: Vec::new(), master_bone: Vec::new(), master_pose: Vec::new() });
            self.append_models(g, src, depth + 1);
        }
    }

    fn append_sequences(&mut self, group: usize, hdr: &Hdr) {
        let num_check = self.seq.len();
        let mut seq = self.seq.clone();
        let mut master = vec![0i32; hdr.seqs.len()];
        for (j, sd) in hdr.seqs.iter().enumerate() {
            let mut k = num_check;
            for (kk, s) in seq.iter().enumerate().take(num_check) {
                if self.groups[s.0 as usize].hdr.seqs[s.1 as usize].label.eq_ignore_ascii_case(&sd.label) {
                    k = kk;
                    break;
                }
            }
            if k == num_check {
                seq.push((group as u32, j as u32));
                k = seq.len() - 1;
            } else if self.groups[seq[k].0 as usize].hdr.seqs[seq[k].1 as usize].flags & STUDIO_OVERRIDE != 0 {
                seq[k] = (group as u32, j as u32);
            }
            master[j] = k as i32;
        }
        self.groups[group].master_seq = master;
        self.seq = seq;
    }

    fn append_animations(&mut self, group: usize, hdr: &Hdr) {
        let num_check = self.anim.len();
        let mut master = vec![0i32; hdr.anims.len()];
        for (j, ad) in hdr.anims.iter().enumerate() {
            let mut k = num_check;
            for kk in 0..num_check {
                let a = self.anim[kk];
                if self.groups[a.0 as usize].hdr.anims[a.1 as usize].name.eq_ignore_ascii_case(&ad.name) {
                    k = kk;
                    break;
                }
            }
            if k == num_check {
                self.anim.push((group as u32, j as u32));
                k = self.anim.len() - 1;
            }
            master[j] = k as i32;
        }
        self.groups[group].master_anim = master;
    }

    fn append_bonemap(&mut self, group: usize, hdr: &Hdr) {
        let base = self.groups[0].hdr.clone();
        if group == 0 {
            self.groups[0].bone_map = (0..hdr.bones.len() as i32).collect();
            self.groups[0].master_bone = (0..hdr.bones.len() as i32).collect();
            return;
        }
        let mut bone_map = vec![-1i32; base.bones.len()];
        let mut master_bone = vec![-1i32; hdr.bones.len()];
        for (j, b) in hdr.bones.iter().enumerate() {
            if let Some(k) = base.bones.iter().position(|bb| bb.name.eq_ignore_ascii_case(&b.name)) {
                master_bone[j] = k as i32;
                bone_map[k] = j as i32;
            }
        }
        self.groups[group].bone_map = bone_map;
        self.groups[group].master_bone = master_bone;
    }

    fn append_attachments(&mut self, group: usize, hdr: &Hdr) {
        let mut existing: Vec<String> = Vec::new();
        for g in &self.groups[..group] {
            for (name, bone) in &g.hdr.attachments {
                let n = g.master_bone.get(*bone as usize).copied().unwrap_or(-1);
                if n != -1 && !existing.iter().any(|e| e.eq_ignore_ascii_case(name)) {
                    existing.push(name.clone());
                }
            }
        }
        for (name, bone) in &hdr.attachments {
            let mut n = self.groups[group].master_bone.get(*bone as usize).copied().unwrap_or(-1);
            if n == -1 {
                continue;
            }
            if existing.iter().any(|e| e.eq_ignore_ascii_case(name)) {
                continue;
            }
            existing.push(name.clone());
            if self.bone_flags[n as usize] & BONE_USED_BY_ATTACHMENT == 0 {
                while n != -1 {
                    self.bone_flags[n as usize] |= BONE_USED_BY_ATTACHMENT;
                    n = self.bone_parent[n as usize];
                }
            }
        }
    }

    fn append_poses(&mut self, group: usize, hdr: &Hdr) {
        let num_check = self.poses.len();
        let mut master = vec![0i32; hdr.poses.len()];
        for (j, p) in hdr.poses.iter().enumerate() {
            let mut k = num_check;
            for kk in 0..num_check {
                if self.poses[kk].name.eq_ignore_ascii_case(&p.name) {
                    k = kk;
                    break;
                }
            }
            if k == num_check {
                self.poses.push(p.clone());
                k = self.poses.len() - 1;
            } else {
                let p2 = &mut self.poses[k];
                let start = p2.end.min(p.end.min(p2.start.min(p.start)));
                let end = p2.end.max(p.end.max(p2.start.max(p.start)));
                p2.start = start;
                p2.end = end;
            }
            master[j] = k as i32;
        }
        self.groups[group].master_pose = master;
    }

    fn append_iklocks(&mut self, group: usize, hdr: &Hdr) {
        if group != 0 && hdr.ikchains.len() == self.ikchains.len() {
            for j in 0..hdr.ikchains.len() {
                let base0 = self.ikchains[j].links.first().map(|l| l.1).unwrap_or([0.0; 3]);
                if dot(base0, base0) == 0.0 {
                    if let Some(l) = hdr.ikchains[j].links.first() {
                        if dot(l.1, l.1) > 0.0 {
                            if let Some(bl) = self.ikchains[j].links.first_mut() {
                                bl.1 = l.1;
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn root(&self) -> &Hdr {
        &self.groups[0].hdr
    }

    pub fn num_bones(&self) -> usize {
        self.bone_flags.len()
    }

    pub fn num_seq(&self) -> usize {
        self.seq.len()
    }

    pub fn seqdesc(&self, i: i32) -> &SeqDesc {
        let i = if i < 0 || i as usize >= self.seq.len() { 0 } else { i as usize };
        let s = self.seq[i];
        &self.groups[s.0 as usize].hdr.seqs[s.1 as usize]
    }

    fn seq_group(&self, seq: i32) -> &Group {
        let i = if seq < 0 || seq as usize >= self.seq.len() { 0 } else { seq as usize };
        &self.groups[self.seq[i].0 as usize]
    }

    pub fn animdesc(&self, i: i32) -> (&Hdr, &AnimDesc, &Group) {
        let i = if i < 0 || i as usize >= self.anim.len() { 0 } else { i as usize };
        let a = self.anim[i];
        let g = &self.groups[a.0 as usize];
        (&g.hdr, &g.hdr.anims[a.1 as usize], g)
    }

    pub fn relative_anim(&self, baseseq: i32, relanim: i32) -> i32 {
        self.seq_group(baseseq).master_anim.get(relanim.max(0) as usize).copied().unwrap_or(0)
    }

    pub fn relative_seq(&self, baseseq: i32, relseq: i32) -> i32 {
        self.seq_group(baseseq).master_seq.get(relseq.max(0) as usize).copied().unwrap_or(0)
    }

    pub fn shared_pose_parameter(&self, seq: i32, local: i32) -> i32 {
        if !self.is_virtual {
            return local;
        }
        if local == -1 {
            return -1;
        }
        match self.seq_group(seq).master_pose.get(local as usize) {
            Some(v) if local >= 0 => *v,
            _ => -1,
        }
    }

    pub fn find_pose_param(&self, name: &str) -> i32 {
        self.poses.iter().position(|p| p.name.eq_ignore_ascii_case(name)).map(|v| v as i32).unwrap_or(-1)
    }

    pub fn find_bone(&self, name: &str) -> i32 {
        self.root().bones.iter().position(|b| b.name.eq_ignore_ascii_case(name)).map(|v| v as i32).unwrap_or(-1)
    }

    pub fn set_pose_parameter(&self, i: i32, value: f32) -> (f32, f32) {
        let Some(p) = self.poses.get(i.max(0) as usize).filter(|_| i >= 0) else { return (0.0, 0.0) };
        let mut v = value;
        if p.loop_range != 0.0 {
            let wrap = (p.start + p.end) / 2.0 + p.loop_range / 2.0;
            let shift = p.loop_range - wrap;
            v -= p.loop_range * ((v + shift) / p.loop_range).floor();
        }
        let mut ctl = (v - p.start) / (p.end - p.start);
        if ctl < 0.0 {
            ctl = 0.0;
        }
        if ctl > 1.0 {
            ctl = 1.0;
        }
        (ctl, ctl * (p.end - p.start) + p.start)
    }

    pub fn get_pose_parameter(&self, i: i32, ctl: f32) -> f32 {
        let Some(p) = self.poses.get(i.max(0) as usize).filter(|_| i >= 0) else { return 0.0 };
        ctl * (p.end - p.start) + p.start
    }

    pub fn default_pose_parameters(&self) -> [f32; MAXSTUDIOPOSEPARAM] {
        let mut out = [0.0f32; MAXSTUDIOPOSEPARAM];
        for (i, v) in out.iter_mut().enumerate() {
            if let Some(p) = self.poses.get(i) {
                *v = if p.start < 0.0 && p.end > 0.0 { -p.start / (p.end - p.start) } else { 0.5 };
            } else {
                *v = 0.5;
            }
        }
        out
    }

    pub fn local_pose_parameter(&self, pose: &[f32], sd: &SeqDesc, seq: i32, local: usize) -> (f32, i32) {
        let ipose = self.shared_pose_parameter(seq, sd.paramindex[local]);
        if ipose == -1 || ipose as usize >= self.poses.len() {
            return (0.0, 0);
        }
        let p = &self.poses[ipose as usize];
        let mut v = pose.get(ipose as usize).copied().unwrap_or(0.0);
        if p.loop_range != 0.0 {
            let wrap = (p.start + p.end) / 2.0 + p.loop_range / 2.0;
            let shift = p.loop_range - wrap;
            v -= p.loop_range * ((v + shift) / p.loop_range).floor();
        }
        let mut setting;
        let mut index = 0;
        if sd.posekeys.is_none() {
            let ls = (sd.paramstart[local] - p.start) / (p.end - p.start);
            let le = (sd.paramend[local] - p.start) / (p.end - p.start);
            setting = (v - ls) / (le - ls);
            if setting < 0.0 {
                setting = 0.0;
            }
            if setting > 1.0 {
                setting = 1.0;
            }
            if sd.groupsize[local] > 2 {
                index = (setting * (sd.groupsize[local] - 1) as f32) as i32;
                if index == sd.groupsize[local] - 1 {
                    index = sd.groupsize[local] - 2;
                }
                setting = setting * (sd.groupsize[local] - 1) as f32 - index as f32;
            }
        } else {
            v = v * (p.end - p.start) + p.start;
            loop {
                setting = (v - sd.pose_key(local, index)) / (sd.pose_key(local, index + 1) - sd.pose_key(local, index));
                if index < sd.groupsize[local] - 2 && setting > 1.0 {
                    index += 1;
                    continue;
                }
                break;
            }
            if setting < 0.0 {
                setting = 0.0;
            }
            if setting > 1.0 {
                setting = 1.0;
            }
        }
        (setting, index)
    }

    pub fn seq_anims(&self, seq: i32, pose: &[f32]) -> ([i32; 4], [f32; 4]) {
        if seq < 0 || seq as usize >= self.num_seq() {
            return ([0; 4], [0.0; 4]);
        }
        let sd = self.seqdesc(seq);
        let (s0, i0) = self.local_pose_parameter(pose, sd, seq, 0);
        let (s1, i1) = self.local_pose_parameter(pose, sd, seq, 1);
        (
            [self.relative_anim(seq, sd.anim(i0, i1)), self.relative_anim(seq, sd.anim(i0 + 1, i1)), self.relative_anim(seq, sd.anim(i0, i1 + 1)), self.relative_anim(seq, sd.anim(i0 + 1, i1 + 1))],
            [(1.0 - s0) * (1.0 - s1), s0 * (1.0 - s1), (1.0 - s0) * s1, s0 * s1],
        )
    }

    pub fn cps(&self, seq: i32, pose: &[f32]) -> f32 {
        let (a, w) = self.seq_anims(seq, pose);
        let mut t = 0.0f32;
        for i in 0..4 {
            let (_, ad, _) = self.animdesc(a[i]);
            if w[i] > 0.0 && ad.numframes > 1 {
                t += (ad.fps / (ad.numframes - 1) as f32) * w[i];
            }
        }
        t
    }

    pub fn duration(&self, seq: i32, pose: &[f32]) -> f32 {
        let cps = self.cps(seq, pose);
        if cps == 0.0 {
            0.0
        } else {
            1.0 / cps
        }
    }

    pub fn max_frame(&self, seq: i32, pose: &[f32]) -> i32 {
        let (a, w) = self.seq_anims(seq, pose);
        let mut mf = 0.0f32;
        for i in 0..4 {
            if w[i] > 0.0 {
                mf += self.animdesc(a[i]).1.numframes as f32 * w[i];
            }
        }
        if mf > 1.0 {
            mf -= 1.0;
        }
        (mf + 0.01) as i32
    }

    fn anim_movement_pos(hdr: &Hdr, ad: &AnimDesc, cycle: f32) -> (V3, f32) {
        let r = R(&hdr.data);
        let mut prevframe = 0.0f32;
        let mut pos = [0.0f32; 3];
        let mut yaw = 0.0f32;
        if ad.nummovements == 0 {
            return (pos, yaw);
        }
        let frame = cycle * (ad.numframes - 1) as f32;
        for i in 0..ad.nummovements {
            let m = (ad.off as i64 + ad.movementindex as i64 + i as i64 * 44).max(0) as usize;
            let endframe = r.i32(m) as f32;
            if frame <= endframe {
                let f = (frame - prevframe) / (endframe - prevframe);
                let v0 = r.f32(m + 8);
                let v1 = r.f32(m + 12);
                let d = v0 * f + 0.5 * (v1 - v0) * f * f;
                let vector = r.v3(m + 20);
                for k in 0..3 {
                    pos[k] += d * vector[k];
                }
                yaw = yaw * (1.0 - f) + r.f32(m + 16) * f;
                return (pos, yaw);
            } else {
                prevframe = endframe;
                pos = r.v3(m + 32);
                yaw = r.f32(m + 16);
            }
        }
        (pos, yaw)
    }

    pub fn seq_movement(&self, seq: i32, c0: f32, c1: f32, pose: &[f32]) -> V3 {
        let (a, w) = self.seq_anims(seq, pose);
        let mut out = [0.0f32; 3];
        for i in 0..4 {
            if w[i] != 0.0 {
                let (h, ad, _) = self.animdesc(a[i]);
                let (p0, _) = Self::anim_movement_pos(h, ad, c0);
                let (p1, _) = Self::anim_movement_pos(h, ad, c1);
                for k in 0..3 {
                    out[k] += (p1[k] - p0[k]) * w[i];
                }
            }
        }
        out
    }

    pub fn ground_speed(&self, seq: i32, pose: &[f32]) -> f32 {
        let t = self.duration(seq, pose);
        if t > 0.0 {
            length(self.seq_movement(seq, 0.0, 1.0, pose)) / t
        } else {
            0.0
        }
    }
}

pub struct BoneSetup<'a> {
    pub st: &'a Studio,
    pub mask: i32,
    pub pose: &'a [f32],
}

fn pose_is_all_zeros(st: &Studio, seq: i32, sd: &SeqDesc, i0: i32, i1: i32) -> bool {
    let base = st.relative_anim(seq, sd.anim(i0, i1));
    st.animdesc(base).1.flags & STUDIO_ALLZEROS != 0
}

fn calc_3way(i0: i32, i1: i32, s0: f32, s1: f32, sd: &SeqDesc) -> ([i32; 3], [f32; 3]) {
    let even = ((i0 + i1) & 1) == 0;
    let mut w = [0.0f32; 3];
    let (x1, y1, x2, y2, x3, y3);
    if even {
        if s0 > s1 {
            x1 = 0;
            y1 = 0;
            x2 = 1;
            y2 = 0;
            x3 = 1;
            y3 = 1;
            w[0] = 1.0 - s0;
            w[1] = s0 - s1;
        } else {
            x1 = 1;
            y1 = 1;
            x2 = 0;
            y2 = 1;
            x3 = 0;
            y3 = 0;
            w[0] = s0;
            w[1] = s1 - s0;
        }
    } else {
        let total = s0 + s1;
        if total > 1.0 {
            x1 = 1;
            y1 = 0;
            x2 = 1;
            y2 = 1;
            x3 = 0;
            y3 = 1;
            w[0] = 1.0 - s1;
            w[1] = s0 - 1.0 + s1;
        } else {
            x1 = 0;
            y1 = 1;
            x2 = 0;
            y2 = 0;
            x3 = 1;
            y3 = 0;
            w[0] = s1;
            w[1] = 1.0 - s0 - s1;
        }
    }
    let idx = [sd.anim(i0 + x1, i1 + y1), sd.anim(i0 + x2, i1 + y2), sd.anim(i0 + x3, i1 + y3)];
    if w[1] < 0.001 {
        w[1] = 0.0;
    }
    w[2] = 1.0 - w[0] - w[1];
    (idx, w)
}

fn build_bone_chain(st: &Studio, root: &Mat, pos: &[V3], q: &[Quat], bone: usize, out: &mut [Mat], computed: &mut [bool]) {
    if computed[bone] {
        return;
    }
    let m = quaternion_matrix(&q[bone], pos[bone]);
    let parent = st.bone_parent[bone];
    if parent == -1 {
        out[bone] = concat_transforms(root, &m);
    } else {
        build_bone_chain(st, root, pos, q, parent as usize, out, computed);
        out[bone] = concat_transforms(&out[parent as usize], &m);
    }
    computed[bone] = true;
}

fn solve_bone(st: &Studio, bone: usize, b2w: &[Mat], pos: &mut [V3], q: &mut [Quat]) {
    let parent = st.bone_parent[bone];
    let w2b = matrix_invert(&b2w[parent.max(0) as usize]);
    let local = concat_transforms(&w2b, &b2w[bone]);
    let (qq, pp) = matrix_quaternion_pos(&local);
    q[bone] = qq;
    pos[bone] = pp;
}

fn align_ik_matrix(m: &mut Mat, align: V3) {
    let mut t1 = align;
    normalize(&mut t1);
    for r in 0..3 {
        m[r][0] = t1[r];
    }
    let t3 = [m[0][2], m[1][2], m[2][2]];
    let mut t2 = cross(t3, t1);
    normalize(&mut t2);
    for r in 0..3 {
        m[r][1] = t2[r];
    }
    let t3 = cross(t1, t2);
    for r in 0..3 {
        m[r][2] = t3[r];
    }
}

fn ik_solve(a: f32, b: f32, p: V3, d: V3) -> Option<V3> {
    let mut x = p;
    let l = length(x);
    for k in 0..3 {
        x[k] /= l;
    }
    let ddx = dot(d, x);
    let mut y = [d[0] - ddx * x[0], d[1] - ddx * x[1], d[2] - ddx * x[2]];
    let l = length(y);
    for k in 0..3 {
        y[k] /= l;
    }
    let z = cross(x, y);
    let minv = [x, y, z];
    let mfwd = [[minv[0][0], minv[1][0], minv[2][0]], [minv[0][1], minv[1][1], minv[2][1]], [minv[0][2], minv[1][2], minv[2][2]]];
    let rr = [dot(minv[0], p), dot(minv[1], p), dot(minv[2], p)];
    let r = length(rr);
    let dd = (r + (a * a - b * b) / r) / 2.0;
    let e = (a * a - dd * dd).sqrt();
    let s = [dd, e, 0.0];
    let qv = [dot(mfwd[0], s), dot(mfwd[1], s), dot(mfwd[2], s)];
    if dd > (r - b) && dd < a {
        Some(qv)
    } else {
        None
    }
}

const KNEEMAX_EPSILON: f32 = 0.9998;

fn studio_solve_ik_dir(thigh: usize, knee: usize, foot: usize, target_foot: V3, target_knee_pos: V3, target_knee_dir: V3, b2w: &mut [Mat]) -> bool {
    let world_thigh = matrix_position(&b2w[thigh]);
    let world_knee = matrix_position(&b2w[knee]);
    let world_foot = matrix_position(&b2w[foot]);
    let mut ik_foot = sub(target_foot, world_thigh);
    let ik_knee = sub(target_knee_pos, world_thigh);
    let l1 = length(sub(world_knee, world_thigh));
    let l2 = length(sub(world_foot, world_knee));
    let mut d = length(sub(target_foot, world_thigh)) - l1.min(l2);
    d = (l1 + l2).max(d);
    d *= 100.0;
    let ik_target_knee = add(ik_knee, scale(target_knee_dir, d));
    if length(ik_foot) > (l1 + l2) * KNEEMAX_EPSILON {
        normalize(&mut ik_foot);
        ik_foot = scale(ik_foot, (l1 + l2) * KNEEMAX_EPSILON);
    }
    let min_dist = (((l1 - l2).abs() as f64 * 1.15) as f32).max((l1.min(l2) as f64 * 0.15) as f32);
    if length(ik_foot) < min_dist {
        ik_foot = sub(world_foot, world_thigh);
        normalize(&mut ik_foot);
        ik_foot = scale(ik_foot, min_dist);
    }
    match ik_solve(l1, l2, ik_foot, ik_target_knee) {
        Some(ik_knee_out) => {
            align_ik_matrix(&mut b2w[thigh], ik_knee_out);
            align_ik_matrix(&mut b2w[knee], sub(ik_foot, ik_knee_out));
            b2w[knee][0][3] = ik_knee_out[0] + world_thigh[0];
            b2w[knee][1][3] = ik_knee_out[1] + world_thigh[1];
            b2w[knee][2][3] = ik_knee_out[2] + world_thigh[2];
            b2w[foot][0][3] = ik_foot[0] + world_thigh[0];
            b2w[foot][1][3] = ik_foot[1] + world_thigh[1];
            b2w[foot][2][3] = ik_foot[2] + world_thigh[2];
            true
        }
        None => false,
    }
}

fn studio_solve_ik_nodir(thigh: usize, knee: usize, foot: usize, target_foot: V3, b2w: &mut [Mat]) -> bool {
    let world_thigh = matrix_position(&b2w[thigh]);
    let world_knee = matrix_position(&b2w[knee]);
    let world_foot = matrix_position(&b2w[foot]);
    let ik_knee = sub(world_knee, world_thigh);
    let l1 = length(sub(world_knee, world_thigh));
    let l2 = length(sub(world_foot, world_knee));
    let l3 = length(sub(world_foot, world_thigh));
    if l3 > (l1 + l2) * KNEEMAX_EPSILON {
        return false;
    }
    let ik_half = scale(sub(world_foot, world_thigh), l1 / l3);
    let mut dir = sub(ik_knee, ik_half);
    normalize(&mut dir);
    studio_solve_ik_dir(thigh, knee, foot, target_foot, world_knee, dir, b2w)
}

fn studio_solve_ik_chain(chain: &IkChain, target_foot: V3, b2w: &mut [Mat]) -> bool {
    if chain.links.len() < 3 {
        return false;
    }
    let (b0, k0) = chain.links[0];
    let (b1, _) = chain.links[1];
    let (b2, _) = chain.links[2];
    if dot(k0, k0) > 0.0 {
        let dir = vector_rotate(k0, &b2w[b0 as usize]);
        let kp = matrix_position(&b2w[b1 as usize]);
        studio_solve_ik_dir(b0 as usize, b1 as usize, b2 as usize, target_foot, kp, dir, b2w)
    } else {
        studio_solve_ik_nodir(b0 as usize, b1 as usize, b2 as usize, target_foot, b2w)
    }
}

struct LockRule {
    pos: V3,
    q: Quat,
    knee_dir: V3,
}

impl<'a> BoneSetup<'a> {
    pub fn new(st: &'a Studio, mask: i32, pose: &'a [f32]) -> Self {
        BoneSetup { st, mask, pose }
    }

    #[inline]
    fn used(&self, i: usize) -> bool {
        self.st.bone_flags[i] & self.mask != 0
    }

    pub fn init_pose(&self, pos: &mut [V3], q: &mut [Quat]) {
        let bones = &self.st.root().bones;
        for i in 0..self.st.num_bones() {
            if self.used(i) {
                pos[i] = bones[i].pos;
                q[i] = bones[i].quat;
            }
        }
    }

    fn calc_zeroframe(&self, hdr: &Hdr, group: &Group, ad: &AnimDesc, fframe: f32, pos: &mut [V3], q: &mut [Quat], weight: f32) {
        if ad.zeroframeindex == 0 {
            return;
        }
        let r = R(&hdr.data);
        let mut p = (ad.off as i64 + ad.zeroframeindex as i64).max(0) as usize;
        if ad.zeroframecount == 1 {
            for (j, b) in hdr.bones.iter().enumerate() {
                let i = group.master_bone.get(j).copied().unwrap_or(-1);
                if b.flags & BONE_HAS_SAVEFRAME_POS != 0 {
                    if i >= 0 && self.used(i as usize) {
                        let v = vec48(&r, p);
                        let i = i as usize;
                        for k in 0..3 {
                            pos[i][k] = pos[i][k] * (1.0 - weight) + v[k] * weight;
                        }
                    }
                    p += 6;
                }
                if b.flags & BONE_HAS_SAVEFRAME_ROT != 0 {
                    if i >= 0 && self.used(i as usize) {
                        let q0 = quat64(&r, p);
                        q[i as usize] = quaternion_blend(&q[i as usize], &q0, weight);
                    }
                    p += 8;
                }
            }
        } else {
            let span = ad.zeroframespan as f32;
            let count = ad.zeroframecount as i32;
            let mut index = (fframe / span) as i32;
            let s1;
            if index >= count - 1 {
                index = count - 2;
                s1 = 1.0;
            } else {
                s1 = ((fframe - index as f32 * span) / span).clamp(0.0, 1.0);
            }
            let i0 = (index - 1).max(0) as usize;
            let i1 = index.max(0) as usize;
            let i2 = (index + 1).min(count - 1).max(0) as usize;
            for (j, b) in hdr.bones.iter().enumerate() {
                let i = group.master_bone.get(j).copied().unwrap_or(-1);
                if b.flags & BONE_HAS_SAVEFRAME_POS != 0 {
                    if i >= 0 && self.used(i as usize) {
                        let p0 = vec48(&r, p + i0 * 6);
                        let p1 = vec48(&r, p + i1 * 6);
                        let p2 = vec48(&r, p + i2 * 6);
                        let p3 = hermite_spline_v(p0, p1, p2, s1);
                        let i = i as usize;
                        for k in 0..3 {
                            pos[i][k] = pos[i][k] * (1.0 - weight) + p3[k] * weight;
                        }
                    }
                    p += 6 * count as usize;
                }
                if b.flags & BONE_HAS_SAVEFRAME_ROT != 0 {
                    if i >= 0 && self.used(i as usize) {
                        let q0 = quat64(&r, p + i0 * 8);
                        let q1 = quat64(&r, p + i1 * 8);
                        let q2 = quat64(&r, p + i2 * 8);
                        if weight == 1.0 {
                            q[i as usize] = hermite_spline_q(&q0, &q1, &q2, s1);
                        } else {
                            let q3 = hermite_spline_q(&q0, &q1, &q2, s1);
                            q[i as usize] = quaternion_blend(&q[i as usize], &q3, weight);
                        }
                    }
                    p += 8 * count as usize;
                }
            }
        }
    }

    fn calc_local_hierarchy(&self, b2w: &mut [Mat], computed: &mut [bool], pos: &mut [V3], q: &mut [Quat], hdr: &Hdr, lh: usize, bone: usize, new_parent: i32, cycle: f32, frame: i32, fraq: f32) {
        let r = R(&hdr.data);
        let start = r.f32(lh + 8);
        let peak = r.f32(lh + 12);
        let tail = r.f32(lh + 16);
        let end = r.f32(lh + 20);
        let istart = r.i32(lh + 24);
        let local_anim = r.rel(lh, r.i32(lh + 28));
        let mut weight = 1.0f32;
        if tail - peak < 1.0 {
            let mut index = cycle;
            if end > 1.0 && index < start {
                index += 1.0;
            }
            if index < start || index >= end {
                return;
            }
            if index < peak && start != peak {
                weight = (index - start) / (peak - start);
            } else if index > tail && end != tail {
                weight = (end - index) / (end - tail);
            }
            weight = simple_spline(weight);
        }
        let iframe = frame - istart;
        let sc = |k: usize| r.f32(local_anim + k * 4);
        let vp = |k: usize| {
            let off = r.i16(local_anim + 24 + k * 2);
            if off > 0 {
                Some(local_anim + off as usize)
            } else {
                None
            }
        };
        let (local_pos, local_q);
        if fraq > 0.0001 {
            let mut p1 = [0.0f32; 3];
            let mut p2 = [0.0f32; 3];
            for k in 0..3 {
                let (a, b) = extract2(&r, vp(k), iframe, sc(k));
                p1[k] = a;
                p2[k] = b;
            }
            local_pos = [p1[0] * (1.0 - fraq) + p2[0] * fraq, p1[1] * (1.0 - fraq) + p2[1] * fraq, p1[2] * (1.0 - fraq) + p2[2] * fraq];
            let mut a1 = [0.0f32; 3];
            let mut a2 = [0.0f32; 3];
            for k in 0..3 {
                let (a, b) = extract2(&r, vp(k + 3), iframe, sc(k + 3));
                a1[k] = a;
                a2[k] = b;
            }
            if a1 != a2 {
                local_q = quaternion_blend(&angle_quaternion_radian(a1), &angle_quaternion_radian(a2), fraq);
            } else {
                local_q = angle_quaternion_radian(a1);
            }
        } else {
            let mut p = [0.0f32; 3];
            let mut a = [0.0f32; 3];
            for k in 0..3 {
                p[k] = extract1(&r, vp(k), iframe, sc(k));
                a[k] = extract1(&r, vp(k + 3), iframe, sc(k + 3));
            }
            local_pos = p;
            local_q = angle_quaternion_radian(a);
        }
        build_bone_chain(self.st, &IDENTITY, pos, q, bone, b2w, computed);
        let local_x = quaternion_matrix(&local_q, local_pos);
        if new_parent != -1 {
            build_bone_chain(self.st, &IDENTITY, pos, q, new_parent as usize, b2w, computed);
            b2w[bone] = concat_transforms(&b2w[new_parent as usize], &local_x);
        } else {
            b2w[bone] = local_x;
        }
        let n = self.st.bone_parent[bone];
        let target = if n == -1 { b2w[bone] } else { concat_transforms(&matrix_invert(&b2w[n as usize]), &b2w[bone]) };
        if weight == 1.0 {
            let (qq, pp) = matrix_quaternion_pos(&target);
            q[bone] = qq;
            pos[bone] = pp;
        } else {
            let (q1, p1) = matrix_quaternion_pos(&target);
            q[bone] = quaternion_slerp(&q[bone], &q1, weight);
            pos[bone] = lerp3(weight, p1, pos[bone]);
        }
    }

    fn calc_animation(&self, pos: &mut [V3], q: &mut [Quat], sd: &SeqDesc, seq: i32, animation: i32, cycle: f32) {
        let st = self.st;
        let seq_group = st.seq_group(seq);
        let base_anim = st.relative_anim(seq, animation);
        let (ahdr, ad, agroup) = st.animdesc(base_anim);
        let fframe = cycle * (ad.numframes - 1) as f32;
        let iframe = fframe as i32;
        let s = fframe - iframe as f32;
        let mut local_frame = iframe;
        let panim = ahdr.anim_data(ad, &mut local_frame);
        let seq_hdr = &seq_group.hdr;
        for i in 0..st.num_bones() {
            if self.used(i) {
                let j = seq_group.bone_map.get(i).copied().unwrap_or(-1);
                if j >= 0 && sd.weight(j as usize) > 0.0 {
                    if ad.flags & STUDIO_DELTA != 0 {
                        q[i] = [0.0, 0.0, 0.0, 1.0];
                        pos[i] = [0.0; 3];
                    } else {
                        let b = &seq_hdr.bones[j as usize];
                        q[i] = b.quat;
                        pos[i] = b.pos;
                    }
                }
            }
        }
        let Some((buf, mut p)) = panim else {
            self.calc_zeroframe(ahdr, agroup, ad, fframe, pos, q, 1.0);
            return;
        };
        let r = R(buf);
        let mut guard = 0;
        loop {
            let bone = r.u8(p);
            if bone == 255 {
                break;
            }
            let j = agroup.master_bone.get(bone as usize).copied().unwrap_or(-1);
            if j >= 0 && self.used(j as usize) {
                let k = seq_group.bone_map.get(j as usize).copied().unwrap_or(-1);
                if k >= 0 && sd.weight(k as usize) > 0.0 {
                    if let Some(ab) = ahdr.bones.get(bone as usize) {
                        q[j as usize] = calc_bone_quaternion(&r, p, local_frame, s, ab);
                        pos[j as usize] = calc_bone_position(&r, p, local_frame, s, ab);
                    }
                }
            }
            let next = r.i16(p + 2);
            if next == 0 {
                break;
            }
            p = (p as i64 + next as i64).max(0) as usize;
            guard += 1;
            if guard > 4096 {
                break;
            }
        }
        if ad.numlocalhierarchy > 0 && ad.localhierarchyindex != 0 {
            let n = st.num_bones();
            let mut b2w = vec![IDENTITY; n];
            let mut computed = vec![false; n];
            let lh_base = if ad.animblock == 0 { Some((ad.off as i64 + ad.localhierarchyindex as i64) as usize) } else { None };
            if let Some(lh_base) = lh_base {
                let rr = R(&ahdr.data);
                for i in 0..ad.numlocalhierarchy as usize {
                    let lh = lh_base + i * 48;
                    let ibone = agroup.master_bone.get(rr.i32(lh) as usize).copied().unwrap_or(-1);
                    if ibone >= 0 && self.used(ibone as usize) {
                        let np = rr.i32(lh + 4);
                        if np != -1 {
                            let inp = agroup.master_bone.get(np as usize).copied().unwrap_or(-1);
                            if inp >= 0 && self.used(inp as usize) {
                                self.calc_local_hierarchy(&mut b2w, &mut computed, pos, q, ahdr, lh, ibone as usize, inp, cycle, iframe, s);
                            }
                        } else {
                            self.calc_local_hierarchy(&mut b2w, &mut computed, pos, q, ahdr, lh, ibone as usize, -1, cycle, iframe, s);
                        }
                    }
                }
            }
        }
    }

    fn blend_bones(&self, q1: &mut [Quat], pos1: &mut [V3], sd: &SeqDesc, seq: i32, q2: &[Quat], pos2: &[V3], s: f32) {
        let st = self.st;
        let sg = st.seq_group(seq);
        if s <= 0.0 {
            return;
        }
        if s >= 1.0 {
            for i in 0..st.num_bones() {
                if !self.used(i) {
                    continue;
                }
                let j = sg.bone_map.get(i).copied().unwrap_or(-1);
                if j >= 0 && sd.weight(j as usize) > 0.0 {
                    q1[i] = q2[i];
                    pos1[i] = pos2[i];
                }
            }
            return;
        }
        let s2 = s;
        let s1 = (1.0f64 - s2 as f64) as f32;
        for i in 0..st.num_bones() {
            if !self.used(i) {
                continue;
            }
            let j = sg.bone_map.get(i).copied().unwrap_or(-1);
            if j >= 0 && sd.weight(j as usize) > 0.0 {
                let q3 = if st.bone_flags[i] & BONE_FIXED_ALIGNMENT != 0 { quaternion_blend_no_align(&q2[i], &q1[i], s1) } else { quaternion_blend(&q2[i], &q1[i], s1) };
                q1[i] = q3;
                for k in 0..3 {
                    pos1[i][k] = pos1[i][k] * s1 + pos2[i][k] * s2;
                }
            }
        }
    }

    fn scale_bones(&self, q1: &mut [Quat], pos1: &mut [V3], seq: i32, s: f32) {
        let st = self.st;
        let sd = st.seqdesc(seq);
        let sg = st.seq_group(seq);
        let s2 = s;
        let s1 = (1.0f64 - s2 as f64) as f32;
        for i in 0..st.num_bones() {
            if !self.used(i) {
                continue;
            }
            let j = sg.bone_map.get(i).copied().unwrap_or(-1);
            if j >= 0 && sd.weight(j as usize) > 0.0 {
                q1[i] = quaternion_identity_blend(&q1[i], s1);
                pos1[i] = scale(pos1[i], s2);
            }
        }
    }

    fn world_space_slerp(&self, q1: &mut [Quat], pos1: &mut [V3], sd: &SeqDesc, seq: i32, q2: &[Quat], pos2: &[V3], s: f32) {
        let st = self.st;
        let n = st.num_bones();
        let sg = st.seq_group(seq);
        let mut src_b2w = vec![IDENTITY; n];
        let mut src_c = vec![false; n];
        let mut dst_b2w = vec![IDENTITY; n];
        let mut dst_c = vec![false; n];
        let mut tgt_b2w = vec![IDENTITY; n];
        for i in 0..n {
            if !self.used(i) {
                continue;
            }
            let parent = st.bone_parent[i];
            let mut s1 = 0.0f32;
            let s2;
            let j = sg.bone_map.get(i).copied().unwrap_or(-1);
            if j >= 0 {
                s2 = s * sd.weight(j as usize);
                if parent != -1 {
                    let pj = sg.bone_map.get(parent as usize).copied().unwrap_or(-1);
                    s1 = s * if pj >= 0 { sd.weight(pj as usize) } else { 0.0 };
                }
            } else {
                s2 = 0.0;
            }
            if s1 == 1.0 && s2 == 1.0 {
                pos1[i] = pos2[i];
                q1[i] = q2[i];
            } else if s2 > 0.0 {
                build_bone_chain(st, &IDENTITY, pos1, q1, i, &mut dst_b2w, &mut dst_c);
                build_bone_chain(st, &IDENTITY, pos2, q2, i, &mut src_b2w, &mut src_c);
                let (dq, dp) = matrix_quaternion_pos(&dst_b2w[i]);
                let (sq, _) = matrix_quaternion_pos(&src_b2w[i]);
                let tq = quaternion_slerp(&dq, &sq, s2);
                tgt_b2w[i] = quaternion_matrix(&tq, dp);
                if parent == -1 {
                    let (qq, _) = matrix_quaternion_pos(&tgt_b2w[i]);
                    q1[i] = qq;
                } else {
                    let w2b = matrix_invert(&tgt_b2w[parent as usize]);
                    let local = concat_transforms(&w2b, &tgt_b2w[i]);
                    let (qq, _) = matrix_quaternion_pos(&local);
                    q1[i] = qq;
                    pos1[i] = lerp3(s2, pos1[i], pos2[i]);
                }
            }
        }
    }

    fn slerp_bones(&self, q1: &mut [Quat], pos1: &mut [V3], sd: &SeqDesc, seq: i32, q2: &[Quat], pos2: &[V3], s: f32) {
        if s <= 0.0 {
            return;
        }
        let s = if s > 1.0 { 1.0 } else { s };
        if sd.flags & STUDIO_WORLD != 0 {
            self.world_space_slerp(q1, pos1, sd, seq, q2, pos2, s);
            return;
        }
        let st = self.st;
        let sg = st.seq_group(seq);
        let n = st.num_bones();
        let mut ps2 = vec![0.0f32; n];
        for i in 0..n {
            if !self.used(i) {
                continue;
            }
            let j = sg.bone_map.get(i).copied().unwrap_or(-1);
            ps2[i] = if j >= 0 { s * sd.weight(j as usize) } else { 0.0 };
        }
        if sd.flags & STUDIO_DELTA != 0 {
            for i in 0..n {
                let s2 = ps2[i];
                if s2 <= 0.0 {
                    continue;
                }
                if sd.flags & STUDIO_POST != 0 {
                    q1[i] = quaternion_ma(&q1[i], s2, &q2[i]);
                } else {
                    q1[i] = quaternion_sm(s2, &q2[i], &q1[i]);
                }
                for k in 0..3 {
                    pos1[i][k] += pos2[i][k] * s2;
                }
            }
            return;
        }
        for i in 0..n {
            let s2 = ps2[i];
            if s2 <= 0.0 {
                continue;
            }
            let s1 = (1.0f64 - s2 as f64) as f32;
            let q3 = if st.bone_flags[i] & BONE_FIXED_ALIGNMENT != 0 { quaternion_slerp_no_align(&q2[i], &q1[i], s1) } else { quaternion_slerp(&q2[i], &q1[i], s1) };
            q1[i] = q3;
            for k in 0..3 {
                pos1[i][k] = pos1[i][k] * s1 + pos2[i][k] * s2;
            }
        }
    }

    pub fn calc_pose_single(&self, pos: &mut [V3], q: &mut [Quat], seq: i32, cycle: f32, time: f32) -> bool {
        let st = self.st;
        let seq = if seq < 0 || seq as usize >= st.num_seq() { 0 } else { seq };
        let sd = st.seqdesc(seq);
        let n = st.num_bones();
        let mut result = true;
        let (s0, i0) = st.local_pose_parameter(self.pose, sd, seq, 0);
        let (s1, i1) = st.local_pose_parameter(self.pose, sd, seq, 1);
        let mut cycle = cycle;
        if sd.flags & STUDIO_REALTIME != 0 {
            let cps = st.cps(seq, self.pose);
            cycle = time * cps;
            cycle -= (cycle as i32) as f32;
        } else if sd.flags & STUDIO_CYCLEPOSE != 0 {
            let ipose = st.shared_pose_parameter(seq, sd.cycleposeindex);
            cycle = if ipose != -1 { self.pose.get(ipose as usize).copied().unwrap_or(0.0) } else { 0.0 };
        } else if !(0.0..1.0).contains(&cycle) {
            if sd.flags & STUDIO_LOOPING != 0 {
                cycle -= (cycle as i32) as f32;
                if cycle < 0.0 {
                    cycle += 1.0;
                }
            } else {
                cycle = cycle.clamp(0.0, 1.0);
            }
        }
        let mut pos2 = vec![[0.0f32; 3]; n];
        let mut q2 = vec![[0.0f32, 0.0, 0.0, 1.0]; n];
        if s0 < 0.001 {
            if s1 < 0.001 {
                if pose_is_all_zeros(st, seq, sd, i0, i1) {
                    result = false;
                } else {
                    self.calc_animation(pos, q, sd, seq, sd.anim(i0, i1), cycle);
                }
            } else if s1 > 0.999 {
                self.calc_animation(pos, q, sd, seq, sd.anim(i0, i1 + 1), cycle);
            } else {
                self.calc_animation(pos, q, sd, seq, sd.anim(i0, i1), cycle);
                self.calc_animation(&mut pos2, &mut q2, sd, seq, sd.anim(i0, i1 + 1), cycle);
                self.blend_bones(q, pos, sd, seq, &q2, &pos2, s1);
            }
        } else if s0 > 0.999 {
            if s1 < 0.001 {
                if pose_is_all_zeros(st, seq, sd, i0 + 1, i1) {
                    result = false;
                } else {
                    self.calc_animation(pos, q, sd, seq, sd.anim(i0 + 1, i1), cycle);
                }
            } else if s1 > 0.999 {
                self.calc_animation(pos, q, sd, seq, sd.anim(i0 + 1, i1 + 1), cycle);
            } else {
                self.calc_animation(pos, q, sd, seq, sd.anim(i0 + 1, i1), cycle);
                self.calc_animation(&mut pos2, &mut q2, sd, seq, sd.anim(i0 + 1, i1 + 1), cycle);
                self.blend_bones(q, pos, sd, seq, &q2, &pos2, s1);
            }
        } else if s1 < 0.001 {
            if pose_is_all_zeros(st, seq, sd, i0 + 1, i1) {
                self.calc_animation(pos, q, sd, seq, sd.anim(i0, i1), cycle);
                self.scale_bones(q, pos, seq, 1.0 - s0);
            } else if pose_is_all_zeros(st, seq, sd, i0, i1) {
                self.calc_animation(pos, q, sd, seq, sd.anim(i0 + 1, i1), cycle);
                self.scale_bones(q, pos, seq, s0);
            } else {
                self.calc_animation(pos, q, sd, seq, sd.anim(i0, i1), cycle);
                self.calc_animation(&mut pos2, &mut q2, sd, seq, sd.anim(i0 + 1, i1), cycle);
                self.blend_bones(q, pos, sd, seq, &q2, &pos2, s0);
            }
        } else if s1 > 0.999 {
            self.calc_animation(pos, q, sd, seq, sd.anim(i0, i1 + 1), cycle);
            self.calc_animation(&mut pos2, &mut q2, sd, seq, sd.anim(i0 + 1, i1 + 1), cycle);
            self.blend_bones(q, pos, sd, seq, &q2, &pos2, s0);
        } else {
            let (idx, w) = calc_3way(i0, i1, s0, s1, sd);
            if w[1] < 0.001 {
                self.calc_animation(pos, q, sd, seq, idx[0], cycle);
                self.calc_animation(&mut pos2, &mut q2, sd, seq, idx[2], cycle);
                self.blend_bones(q, pos, sd, seq, &q2, &pos2, w[2] / (w[0] + w[2]));
            } else {
                self.calc_animation(pos, q, sd, seq, idx[0], cycle);
                self.calc_animation(&mut pos2, &mut q2, sd, seq, idx[1], cycle);
                self.blend_bones(q, pos, sd, seq, &q2, &pos2, w[1] / (w[0] + w[1]));
                let mut pos3 = vec![[0.0f32; 3]; n];
                let mut q3 = vec![[0.0f32, 0.0, 0.0, 1.0]; n];
                self.calc_animation(&mut pos3, &mut q3, sd, seq, idx[2], cycle);
                self.blend_bones(q, pos, sd, seq, &q3, &pos3, w[2]);
            }
        }
        result
    }

    fn layer_weight(l: &AutoLayer, index: f32, weight: f32) -> Option<f32> {
        if index < l.start || index >= l.end {
            return None;
        }
        let mut s = 1.0f32;
        if index < l.peak && l.start != l.peak {
            s = (index - l.start) / (l.peak - l.start);
        } else if index > l.tail && l.end != l.tail {
            s = (l.end - index) / (l.end - l.tail);
        }
        if l.flags & STUDIO_AL_SPLINE != 0 {
            s = simple_spline(s);
        }
        Some(if l.flags & STUDIO_AL_XFADE != 0 && index > l.tail {
            (s * weight) / (1.0 - weight + s * weight)
        } else if l.flags & STUDIO_AL_NOBLEND != 0 {
            s
        } else {
            weight * s
        })
    }

    fn add_sequence_layers(&self, pos: &mut [V3], q: &mut [Quat], sd: &SeqDesc, seq: i32, cycle: f32, weight: f32, time: f32) {
        let st = self.st;
        for l in &sd.autolayers {
            if l.flags & STUDIO_AL_LOCAL != 0 {
                continue;
            }
            let mut layer_cycle = cycle;
            let mut layer_weight = weight;
            if l.start != l.end {
                let index = if l.flags & STUDIO_AL_POSE == 0 {
                    cycle
                } else {
                    let iseq = st.relative_seq(seq, l.seq);
                    let ipose = st.shared_pose_parameter(iseq, l.pose);
                    if ipose != -1 && (ipose as usize) < st.poses.len() {
                        let p = &st.poses[ipose as usize];
                        self.pose.get(ipose as usize).copied().unwrap_or(0.0) * (p.end - p.start) + p.start
                    } else {
                        0.0
                    }
                };
                match Self::layer_weight(l, index, weight) {
                    Some(w) => layer_weight = w,
                    None => continue,
                }
                if l.flags & STUDIO_AL_POSE == 0 {
                    layer_cycle = (cycle - l.start) / (l.end - l.start);
                }
            }
            let iseq = st.relative_seq(seq, l.seq);
            self.accumulate_pose(pos, q, iseq, layer_cycle, layer_weight, time);
        }
    }

    fn add_local_layers(&self, pos: &mut [V3], q: &mut [Quat], sd: &SeqDesc, seq: i32, cycle: f32, weight: f32, time: f32) {
        if sd.flags & STUDIO_LOCAL == 0 {
            return;
        }
        let st = self.st;
        for l in &sd.autolayers {
            if l.flags & STUDIO_AL_LOCAL == 0 {
                continue;
            }
            let mut layer_cycle = cycle;
            let mut layer_weight = weight;
            if l.start != l.end {
                match Self::layer_weight(l, cycle, weight) {
                    Some(w) => layer_weight = w,
                    None => continue,
                }
                layer_cycle = (cycle - l.start) / (l.end - l.start);
            }
            let iseq = st.relative_seq(seq, l.seq);
            self.accumulate_pose(pos, q, iseq, layer_cycle, layer_weight, time);
        }
    }

    fn add_sequence_locks(&self, sd: &SeqDesc, pos: &[V3], q: &[Quat]) -> Vec<Option<LockRule>> {
        let st = self.st;
        let mut out = Vec::new();
        if st.ikchains.is_empty() || sd.iklocks.is_empty() {
            return out;
        }
        let n = st.num_bones();
        let mut b2w = vec![IDENTITY; n];
        let mut computed = vec![false; n];
        for lock in &sd.iklocks {
            let Some(chain) = st.ikchains.get(lock.chain.max(0) as usize) else {
                out.push(None);
                continue;
            };
            if chain.links.len() < 3 {
                out.push(None);
                continue;
            }
            let bone = chain.links[2].0 as usize;
            if bone >= n || !self.used(bone) {
                out.push(Some(LockRule { pos: [0.0; 3], q: [0.0; 4], knee_dir: [0.0; 3] }));
                continue;
            }
            build_bone_chain(st, &IDENTITY, pos, q, bone, &mut b2w, &mut computed);
            let (qq, pp) = matrix_quaternion_pos(&b2w[bone]);
            let kd = chain.links[0].1;
            let knee_dir = if dot(kd, kd) > 0.0 { vector_rotate(kd, &b2w[chain.links[0].0 as usize]) } else { [0.0; 3] };
            out.push(Some(LockRule { pos: pp, q: qq, knee_dir }));
        }
        out
    }

    fn solve_sequence_locks(&self, sd: &SeqDesc, rules: &[Option<LockRule>], pos: &mut [V3], q: &mut [Quat]) {
        let st = self.st;
        let n = st.num_bones();
        let mut b2w = vec![IDENTITY; n];
        let mut computed = vec![false; n];
        for (i, rule) in rules.iter().enumerate() {
            let Some(rule) = rule else { continue };
            let Some(lock) = sd.iklocks.get(i) else { continue };
            let Some(chain) = st.ikchains.get(lock.chain.max(0) as usize) else { continue };
            let bone = chain.links[2].0 as usize;
            if bone >= n || !self.used(bone) {
                continue;
            }
            build_bone_chain(st, &IDENTITY, pos, q, bone, &mut b2w, &mut computed);
            let p1 = matrix_position(&b2w[bone]);
            let pw = lock.pos_weight;
            let p3 = [
                (p1[0] as f64 * (1.0 - pw as f64) + (rule.pos[0] * pw) as f64) as f32,
                (p1[1] as f64 * (1.0 - pw as f64) + (rule.pos[1] * pw) as f64) as f32,
                (p1[2] as f64 * (1.0 - pw as f64) + (rule.pos[2] * pw) as f64) as f32,
            ];
            if dot(rule.knee_dir, rule.knee_dir) > 0.0 {
                studio_solve_ik_dir(chain.links[0].0 as usize, chain.links[1].0 as usize, bone, p3, [0.0; 3], rule.knee_dir, &mut b2w);
            } else {
                studio_solve_ik_chain(chain, p3, &mut b2w);
            }
            let p3 = matrix_position(&b2w[bone]);
            b2w[bone] = quaternion_matrix(&rule.q, p3);
            let q2 = q[bone];
            solve_bone(st, bone, &b2w, pos, q);
            q[bone] = quaternion_slerp(&q[bone], &q2, lock.local_q_weight);
            solve_bone(st, chain.links[1].0 as usize, &b2w, pos, q);
            solve_bone(st, chain.links[0].0 as usize, &b2w, pos, q);
        }
    }

    pub fn accumulate_pose(&self, pos: &mut [V3], q: &mut [Quat], seq: i32, cycle: f32, weight: f32, time: f32) {
        let weight = weight.clamp(0.0, 1.0);
        if seq < 0 {
            return;
        }
        let st = self.st;
        let seq = if seq as usize >= st.num_seq() { 0 } else { seq };
        if st.num_seq() == 0 {
            return;
        }
        let sd = st.seqdesc(seq);
        let locks = if !sd.iklocks.is_empty() { self.add_sequence_locks(sd, pos, q) } else { Vec::new() };
        let n = st.num_bones();
        let mut pos2 = vec![[0.0f32; 3]; n];
        let mut q2 = vec![[0.0f32, 0.0, 0.0, 1.0]; n];
        if sd.flags & STUDIO_LOCAL != 0 {
            self.init_pose(&mut pos2, &mut q2);
        }
        if self.calc_pose_single(&mut pos2, &mut q2, seq, cycle, time) {
            self.add_local_layers(&mut pos2, &mut q2, sd, seq, cycle, 1.0, time);
            self.slerp_bones(q, pos, sd, seq, &q2, &pos2, weight);
        }
        self.add_sequence_layers(pos, q, sd, seq, cycle, weight, time);
        if !locks.is_empty() {
            self.solve_sequence_locks(sd, &locks, pos, q);
        }
    }

    pub fn calc_autoplay(&self, pos: &mut [V3], q: &mut [Quat], time: f32) {
        let st = self.st;
        for &s in &st.autoplay {
            let sd = st.seqdesc(s as i32);
            if sd.flags & STUDIO_AUTOPLAY != 0 {
                let cps = st.cps(s as i32, self.pose);
                let mut cycle = time * cps;
                cycle -= (cycle as i32) as f32;
                self.accumulate_pose(pos, q, s as i32, cycle, 1.0, time);
            }
        }
    }

    pub fn calc_bone_adj(&self, pos: &mut [V3], q: &mut [Quat], controllers: &[f32]) {
        let st = self.st;
        for c in &st.root().controllers {
            let k = c.bone;
            if k < 0 || k as usize >= st.num_bones() || !self.used(k as usize) {
                continue;
            }
            let k = k as usize;
            let mut value = controllers.get(c.inputfield.max(0) as usize).copied().unwrap_or(0.0);
            if value < 0.0 {
                value = 0.0;
            }
            if value > 1.0 {
                value = 1.0;
            }
            value = ((1.0 - value as f64) * c.start as f64 + value as f64 * c.end as f64) as f32;
            let deg = (value as f64 * (std::f64::consts::PI / 180.0)) as f32;
            match c.kind & STUDIO_TYPES {
                STUDIO_XR => q[k] = quaternion_sm(1.0, &angle_quaternion_radian([deg, 0.0, 0.0]), &q[k]),
                STUDIO_YR => q[k] = quaternion_sm(1.0, &angle_quaternion_radian([0.0, deg, 0.0]), &q[k]),
                STUDIO_ZR => q[k] = quaternion_sm(1.0, &angle_quaternion_radian([0.0, 0.0, deg]), &q[k]),
                STUDIO_X => pos[k][0] += value,
                STUDIO_Y => pos[k][1] += value,
                STUDIO_Z => pos[k][2] += value,
                _ => {}
            }
        }
    }
}

pub fn build_matrices(st: &Studio, angles: V3, origin: V3, pos: &[V3], q: &[Quat], scale: f32, mask: i32) -> Vec<Mat> {
    let n = st.num_bones();
    let mut out = vec![IDENTITY; n];
    let mut rot = angle_matrix(angles, origin);
    if scale < 1.0 - f32::EPSILON || scale > 1.0 + f32::EPSILON {
        let mut off = [rot[0][3], rot[1][3], rot[2][3]];
        for k in 0..3 {
            off[k] = (off[k] - origin[k]) * scale + origin[k];
            rot[k][3] = off[k];
        }
        for row in rot.iter_mut() {
            for v in row.iter_mut().take(3) {
                *v *= scale;
            }
        }
    }
    for i in 0..n {
        if st.bone_flags[i] & mask != 0 {
            let m = quaternion_matrix(&q[i], pos[i]);
            let parent = st.bone_parent[i];
            out[i] = if parent == -1 { concat_transforms(&rot, &m) } else { concat_transforms(&out[parent as usize], &m) };
        }
    }
    out
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Layer {
    pub sequence: i32,
    pub cycle: f32,
    pub weight: f32,
    pub order: i32,
    pub active: bool,
}

pub struct SetupInput<'a> {
    pub sequence: i32,
    pub cycle: f32,
    pub pose: &'a [f32],
    pub controllers: &'a [f32],
    pub layers: &'a [Layer],
    pub time: f32,
    pub origin: V3,
    pub angles: V3,
    pub scale: f32,
    pub mask: i32,
}

pub struct BoneManipulation {
    pub bone: usize,
    pub position: V3,
    pub angles: V3,
    pub scale: V3,
}

pub fn setup_bones(st: &Studio, inp: &SetupInput) -> Vec<Mat> {
    setup_bones_with_manipulations(st, inp, &[])
}

pub fn setup_bones_with_manipulations(st: &Studio, inp: &SetupInput, manipulations: &[BoneManipulation]) -> Vec<Mat> {
    let n = st.num_bones();
    let mut pos = vec![[0.0f32; 3]; n];
    let mut q = vec![[0.0f32, 0.0, 0.0, 1.0]; n];
    let bs = BoneSetup::new(st, inp.mask, inp.pose);
    bs.init_pose(&mut pos, &mut q);
    if st.num_seq() > 0 {
        bs.accumulate_pose(&mut pos, &mut q, inp.sequence, inp.cycle, 1.0, inp.time);
        let count = inp.layers.len().min(MAX_OVERLAYS);
        let mut order = [MAX_OVERLAYS; MAX_OVERLAYS];
        for (i, l) in inp.layers.iter().enumerate().take(count) {
            if l.weight > 0.0 && l.active && l.order >= 0 && (l.order as usize) < count {
                order[l.order as usize] = i;
            }
        }
        for &li in order.iter().take(count) {
            if li < count {
                let l = &inp.layers[li];
                bs.accumulate_pose(&mut pos, &mut q, l.sequence, l.cycle, l.weight, inp.time);
            }
        }
        bs.calc_autoplay(&mut pos, &mut q, inp.time);
        bs.calc_bone_adj(&mut pos, &mut q, inp.controllers);
    }
    for manipulation in manipulations {
        if let Some(position) = pos.get_mut(manipulation.bone) {
            *position = add(*position, manipulation.position);
            if manipulation.angles != [0.0; 3] {
                let rotation = &mut q[manipulation.bone];
                *rotation = crate::anim::quat_mul(*rotation, angle_quaternion_deg(manipulation.angles));
            }
        }
    }
    let mut matrices = build_matrices(st, inp.angles, inp.origin, &pos, &q, inp.scale, inp.mask);
    for manipulation in manipulations {
        if manipulation.scale != [1.0; 3] {
            if let Some(matrix) = matrices.get_mut(manipulation.bone) {
                for row in matrix {
                    for (element, scale) in row.iter_mut().zip(manipulation.scale) {
                        *element *= scale;
                    }
                }
            }
        }
    }
    matrices
}

pub fn local_pose(st: &Studio, inp: &SetupInput) -> (Vec<V3>, Vec<Quat>) {
    let n = st.num_bones();
    let mut pos = vec![[0.0f32; 3]; n];
    let mut q = vec![[0.0f32, 0.0, 0.0, 1.0]; n];
    let bs = BoneSetup::new(st, inp.mask, inp.pose);
    bs.init_pose(&mut pos, &mut q);
    if st.num_seq() > 0 {
        bs.accumulate_pose(&mut pos, &mut q, inp.sequence, inp.cycle, 1.0, inp.time);
        bs.calc_autoplay(&mut pos, &mut q, inp.time);
        bs.calc_bone_adj(&mut pos, &mut q, inp.controllers);
    }
    (pos, q)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StudioTrace {
    pub fraction: f32,
    pub startsolid: bool,
    pub allsolid: bool,
    pub endpos: V3,
    pub normal: V3,
    pub hitbox: i32,
    pub hitgroup: i32,
    pub bone: i32,
    pub physicsbone: i32,
    pub contents: i32,
}

struct BoxTrace {
    t1: f32,
    t2: f32,
    hitside: i32,
    startsolid: bool,
}

fn intersect_ray_box_info(start: V3, delta: V3, mins: V3, maxs: V3, tol: f32) -> (bool, BoxTrace) {
    let mut t = BoxTrace { t1: -1.0, t2: 1.0, hitside: -1, startsolid: true };
    for i in 0..6 {
        let (d1, d2) = if i >= 3 {
            let d1 = start[i - 3] - maxs[i - 3];
            (d1, d1 + delta[i - 3])
        } else {
            let d1 = -start[i] + mins[i];
            (d1, d1 - delta[i])
        };
        if d1 > 0.0 && d2 > 0.0 {
            t.startsolid = false;
            return (false, t);
        }
        if d1 <= 0.0 && d2 <= 0.0 {
            continue;
        }
        if d1 > 0.0 {
            t.startsolid = false;
        }
        if d1 > d2 {
            let mut f = d1 - tol;
            if f < 0.0 {
                f = 0.0;
            }
            f /= d1 - d2;
            if f > t.t1 {
                t.t1 = f;
                t.hitside = i as i32;
            }
        } else {
            let f = (d1 + tol) / (d1 - d2);
            if f < t.t2 {
                t.t2 = f;
            }
        }
    }
    let hit = t.startsolid || (t.t1 < t.t2 && t.t1 >= 0.0);
    (hit, t)
}

struct BaseTrace {
    fraction: f32,
    startsolid: bool,
    allsolid: bool,
    endpos: V3,
    normal: V3,
    plane_type: i32,
}

fn intersect_ray_box(start: V3, delta: V3, mins: V3, maxs: V3, tol: f32) -> Option<BaseTrace> {
    let (hit, t) = intersect_ray_box_info(start, delta, mins, maxs, tol);
    if !hit {
        return None;
    }
    if t.t1 < t.t2 && t.t1 >= 0.0 {
        let mut normal = [0.0f32; 3];
        let ptype;
        if t.hitside >= 3 {
            let hs = (t.hitside - 3) as usize;
            normal[hs] = 1.0;
            ptype = hs as i32;
        } else {
            let hs = t.hitside.max(0) as usize;
            normal[hs] = -1.0;
            ptype = hs as i32;
        }
        return Some(BaseTrace { fraction: t.t1, startsolid: t.startsolid, allsolid: false, endpos: add(start, scale(delta, t.t1)), normal, plane_type: ptype });
    }
    if t.startsolid {
        return Some(BaseTrace { fraction: 0.0, startsolid: true, allsolid: t.t2 <= 0.0 || t.t2 >= 1.0, endpos: start, normal: [1.0, 0.0, 0.0], plane_type: 0 });
    }
    None
}

fn clip_ray_to_hitbox(start: V3, delta: V3, b: &HitBox, m: &Mat, tr: &mut StudioTrace) -> i32 {
    let proj_eps = 0.01f32;
    let delta2 = scale(delta, 0.5 * tr.fraction);
    let mut ext = [((b.bbmin[0] + b.bbmax[0]) as f64 * 0.5) as f32, ((b.bbmin[1] + b.bbmax[1]) as f64 * 0.5) as f32, ((b.bbmin[2] + b.bbmax[2]) as f64 * 0.5) as f32];
    let center = vector_transform(ext, m);
    ext = [b.bbmax[0] - ext[0], b.bbmax[1] - ext[1], b.bbmax[2] - ext[2]];
    let seg = [start[0] + delta2[0] - center[0], start[1] + delta2[1] - center[1], start[2] + delta2[2] - center[2]];
    let mut extent = [0.0f32; 3];
    let mut uextent = [0.0f32; 3];
    for j in 0..3 {
        extent[j] = delta2[0] * m[0][j] + delta2[1] * m[1][j] + delta2[2] * m[2][j];
        uextent[j] = extent[j].abs();
        let coord = (seg[0] * m[0][j] + seg[1] * m[1][j] + seg[2] * m[2][j]).abs();
        if coord > ext[j] + uextent[j] {
            return -1;
        }
    }
    let c = cross(delta2, seg);
    let ce = (c[0] * m[0][0] + c[1] * m[1][0] + c[2] * m[2][0]).abs();
    let tmp = ext[1] * uextent[2] + ext[2] * uextent[1];
    if ce > tmp.max(proj_eps) {
        return -1;
    }
    let ce = (c[0] * m[0][1] + c[1] * m[1][1] + c[2] * m[2][1]).abs();
    let tmp = ext[0] * uextent[2] + ext[2] * uextent[0];
    if ce > tmp.max(proj_eps) {
        return -1;
    }
    let ce = (c[0] * m[0][2] + c[1] * m[1][2] + c[2] * m[2][2]).abs();
    let tmp = ext[0] * uextent[1] + ext[1] * uextent[0];
    if ce > tmp.max(proj_eps) {
        return -1;
    }
    let local_start = vector_itransform(start, m);
    let extent = scale(extent, 2.0);
    let Some(bt) = intersect_ray_box(local_start, extent, b.bbmin, b.bbmax, 0.0) else { return -1 };
    tr.fraction *= bt.fraction;
    tr.startsolid = bt.startsolid;
    let mut hitside = bt.plane_type;
    if bt.normal[hitside as usize] >= 0.0 {
        hitside += 3;
    }
    hitside
}

fn ray_sphere(origin: V3, delta: V3, center: V3, radius: f32, tol: f32) -> bool {
    let radius = radius + tol;
    let to = sub(center, origin);
    let num = dot(to, delta);
    let t = if num <= 0.0 {
        0.0
    } else {
        let den = dot(delta, delta);
        if num > den {
            1.0
        } else {
            num / den
        }
    };
    let cp = add(origin, scale(delta, t));
    let d = sub(cp, center);
    dot(d, d) <= radius * radius
}

fn support_map(dir: V3, mins: V3, maxs: V3) -> [f32; 2] {
    let mut d = [0.0f32; 2];
    for k in 0..3 {
        let idx = (dir[k] > 0.0) as usize;
        if k == 0 {
            d[idx] = maxs[k] * dir[k];
            d[1 - idx] = mins[k] * dir[k];
        } else {
            d[idx] += maxs[k] * dir[k];
            d[1 - idx] += mins[k] * dir[k];
        }
    }
    d
}

fn support_map2(dir: V3, i1: usize, i2: usize, mins: V3, maxs: V3) -> [f32; 2] {
    let mut d = [0.0f32; 2];
    let idx = (dir[i1] > 0.0) as usize;
    d[idx] = maxs[i1] * dir[i1];
    d[1 - idx] = mins[i1] * dir[i1];
    let idx = (dir[i2] > 0.0) as usize;
    d[idx] += maxs[i2] * dir[i2];
    d[1 - idx] += mins[i2] * dir[i2];
    d
}

fn intersect_ray_obb_box(start: V3, delta: V3, extents: V3, m: &Mat, mins: V3, maxs: V3, tol: f32) -> Option<BaseTrace> {
    let mut center = scale(add(mins, maxs), 0.5);
    center[0] += m[0][3];
    center[1] += m[1][3];
    center[2] += m[2][3];
    let half_diag = scale(sub(maxs, mins), 0.5);
    let radius = length(half_diag) + length(extents);
    if !ray_sphere(start, delta, center, radius, tol) {
        return None;
    }
    let lo = vector_itransform(start, m);
    let ld = vector_irotate(delta, m);
    let mut normals = [[0.0f32; 3]; 15];
    let mut dists = [[0.0f32; 2]; 15];
    let ext_idx = [[2usize, 1usize], [0, 2], [0, 1]];
    let mat_idx = [[1usize, 2usize], [2, 0], [1, 0]];
    for i in 0..3 {
        normals[i] = [0.0; 3];
        normals[i][i] = 1.0;
        let edn = (m[0][i] * extents[0]).abs() + (m[1][i] * extents[1]).abs() + (m[2][i] * extents[2]).abs();
        dists[i] = [mins[i] - edn, maxs[i] + edn];
        normals[i + 3] = [m[i][0], m[i][1], m[i][2]];
        dists[i + 3] = support_map(normals[i + 3], mins, maxs);
        dists[i + 3][0] -= extents[i];
        dists[i + 3][1] += extents[i];
        let re0 = extents[ext_idx[i][0]];
        let re1 = extents[ext_idx[i][1]];
        let r0 = m[mat_idx[i][0]];
        let r1 = m[mat_idx[i][1]];
        normals[i + 6] = [0.0, -m[i][2], m[i][1]];
        dists[i + 6] = support_map2(normals[i + 6], 1, 2, mins, maxs);
        let e = r0[0].abs() * re0 + r1[0].abs() * re1;
        dists[i + 6][0] -= e;
        dists[i + 6][1] += e;
        normals[i + 9] = [m[i][2], 0.0, -m[i][0]];
        dists[i + 9] = support_map2(normals[i + 9], 0, 2, mins, maxs);
        let e = r0[1].abs() * re0 + r1[1].abs() * re1;
        dists[i + 9][0] -= e;
        dists[i + 9][1] += e;
        normals[i + 12] = [-m[i][1], m[i][0], 0.0];
        dists[i + 12] = support_map2(normals[i + 12], 0, 1, mins, maxs);
        let e = r0[2].abs() * re0 + r1[2].abs() * re1;
        dists[i + 12][0] -= e;
        dists[i + 12][1] += e;
    }
    let mut hitplane = -1i32;
    let mut hitside = -1i32;
    let mut enter = -1.0f32;
    let mut leave = 1.0f32;
    let mut startsolid = true;
    let le = add(lo, ld);
    for i in 0..15 {
        let sd = dot(normals[i], lo);
        let ed = dot(normals[i], le);
        let d1 = [-(sd - dists[i][0]), sd - dists[i][1]];
        let d2 = [-(ed - dists[i][0]), ed - dists[i][1]];
        for j in 0..2 {
            if d1[j] > 0.0 && d2[j] > 0.0 {
                return None;
            }
            if d1[j] <= 0.0 && d2[j] <= 0.0 {
                continue;
            }
            if d1[j] > 0.0 {
                startsolid = false;
            }
            let denom = 1.0 / (d1[j] - d2[j]);
            if d1[j] > d2[j] {
                let mut f = d1[j] - tol;
                if f < 0.0 {
                    f = 0.0;
                }
                f *= denom;
                if f > enter {
                    enter = f;
                    hitplane = i as i32;
                    hitside = j as i32;
                }
            } else {
                let f = (d1[j] + tol) * denom;
                if f < leave {
                    leave = f;
                }
            }
        }
    }
    if enter < leave && enter >= 0.0 {
        let mut n = normals[hitplane as usize];
        if hitside == 0 {
            n = scale(n, -1.0);
        }
        let wn = vector_irotate(n, m);
        return Some(BaseTrace { fraction: enter, startsolid, allsolid: false, endpos: add(start, scale(delta, enter)), normal: wn, plane_type: 3 });
    }
    if startsolid {
        return Some(BaseTrace { fraction: 0.0, startsolid: true, allsolid: leave <= 0.0 || leave >= 1.0, endpos: start, normal: [1.0, 0.0, 0.0], plane_type: 0 });
    }
    None
}

pub fn trace_to_studio(st: &Studio, set: usize, bones: &[Mat], start: V3, delta: V3, extents: V3, is_ray: bool, contents_mask: i32, origin: V3, model_scale: f32) -> Option<StudioTrace> {
    let root = st.root();
    let set = root.hitbox_sets.get(set)?;
    let mut tr = StudioTrace { fraction: 1.0, ..Default::default() };
    let mut hitbox = -1i32;
    if !is_ray {
        let mut clipped = delta;
        for (i, b) in set.boxes.iter().enumerate() {
            let Some(bone) = root.bones.get(b.bone.max(0) as usize) else { continue };
            if bone.contents & contents_mask == 0 {
                continue;
            }
            let Some(m) = bones.get(b.bone.max(0) as usize) else { continue };
            let obb = intersect_ray_obb_box(start, clipped, extents, m, b.bbmin, b.bbmax, 0.0);
            if let Some(o) = obb {
                tr.endpos = o.endpos;
                tr.normal = o.normal;
                tr.startsolid = o.startsolid;
                tr.allsolid = o.allsolid;
                tr.fraction *= o.fraction;
                clipped = scale(clipped, o.fraction);
                hitbox = i as i32;
                if tr.startsolid {
                    break;
                }
            }
        }
        if hitbox >= 0 {
            let b = &set.boxes[hitbox as usize];
            let bone = &root.bones[b.bone as usize];
            tr.hitgroup = b.group;
            tr.hitbox = hitbox;
            tr.bone = b.bone;
            tr.contents = bone.contents | 0x4000_0000;
            tr.physicsbone = bone.physicsbone;
            return Some(tr);
        }
        return None;
    }
    let mut hitside = -1;
    for (i, b) in set.boxes.iter().enumerate() {
        let Some(bone) = root.bones.get(b.bone.max(0) as usize) else { continue };
        if bone.contents & contents_mask == 0 {
            continue;
        }
        let Some(m) = bones.get(b.bone.max(0) as usize) else { continue };
        let side = if model_scale < 1.0 - f32::EPSILON || model_scale > 1.0 + f32::EPSILON {
            let mut ms = *m;
            let inv = 1.0 / model_scale;
            let bo = [ms[0][3], ms[1][3], ms[2][3]];
            let no = add(scale(sub(bo, origin), inv), origin);
            ms[0][3] = no[0];
            ms[1][3] = no[1];
            ms[2][3] = no[2];
            for row in ms.iter_mut() {
                for v in row.iter_mut().take(3) {
                    *v *= inv;
                }
            }
            let rs = add(scale(sub(start, origin), inv), origin);
            let rd = scale(delta, inv);
            let rd = sub(add(rs, rd), rs);
            clip_ray_to_hitbox(rs, rd, b, &ms, &mut tr)
        } else {
            clip_ray_to_hitbox(start, delta, b, m, &mut tr)
        };
        if side >= 0 {
            hitbox = i as i32;
            hitside = side;
        }
    }
    if hitbox < 0 {
        return None;
    }
    let b = &set.boxes[hitbox as usize];
    let bone = &root.bones[b.bone as usize];
    tr.endpos = add(start, scale(delta, tr.fraction));
    tr.hitgroup = b.group;
    tr.hitbox = hitbox;
    tr.bone = b.bone;
    tr.contents = bone.contents | 0x4000_0000;
    tr.physicsbone = bone.physicsbone;
    let m = &bones[b.bone as usize];
    if hitside >= 3 {
        let hs = (hitside - 3) as usize;
        tr.normal = [m[0][hs], m[1][hs], m[2][hs]];
    } else {
        let hs = hitside as usize;
        tr.normal = [-m[0][hs], -m[1][hs], -m[2][hs]];
    }
    Some(tr)
}

pub fn hitbox_surrounding_box(st: &Studio, set: usize, bones: &[Mat], model_scale: f32) -> Option<(V3, V3)> {
    let root = st.root();
    let set = root.hitbox_sets.get(set)?;
    if set.boxes.is_empty() {
        return None;
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [-f32::MAX; 3];
    for b in &set.boxes {
        let Some(m) = bones.get(b.bone.max(0) as usize) else { continue };
        let (mn, mx) = transform_aabb(m, scale(b.bbmin, model_scale), scale(b.bbmax, model_scale));
        for k in 0..3 {
            lo[k] = lo[k].min(mn[k]);
            hi[k] = hi[k].max(mx[k]);
        }
    }
    Some((lo, hi))
}

pub fn transform_aabb(m: &Mat, mins: V3, maxs: V3) -> (V3, V3) {
    let center = scale(add(mins, maxs), 0.5);
    let extents = sub(maxs, center);
    let wc = vector_transform(center, m);
    let we = [
        extents[0] * m[0][0].abs() + extents[1] * m[0][1].abs() + extents[2] * m[0][2].abs(),
        extents[0] * m[1][0].abs() + extents[1] * m[1][1].abs() + extents[2] * m[1][2].abs(),
        extents[0] * m[2][0].abs() + extents[1] * m[2][1].abs() + extents[2] * m[2][2].abs(),
    ];
    (sub(wc, we), add(wc, we))
}
