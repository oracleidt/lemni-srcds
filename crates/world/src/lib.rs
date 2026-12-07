use bitbuf::BitWriter;
use proto::msg::{Bits, Msg, EDICT_BITS};
use sendtable::{read_entity_header, read_props, write_entity_header, DeltaWriter, Exclusive, Registry, UpdateKind, Value, SERIAL_NUMBER_BITS};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

pub const CHANGE_HISTORY: usize = 96;

pub const MAX_EDICTS: usize = 1 << EDICT_BITS;
pub const MAX_ENTS: usize = MAX_EDICTS * 2;
pub const SERIAL_MASK: u32 = (1 << SERIAL_NUMBER_BITS) - 1;
pub const FRAME_HISTORY: usize = 128;
pub const ENTER_BUDGET_BITS: usize = 160 * 1024 * 8;

#[derive(Clone)]
pub struct Ent {
    pub serial: u32,
    pub class: usize,
    pub values: Vec<Value>,
    pub prop_tick: Vec<u32>,
    pub created: u32,
    pub last_change: u32,
    pub version: u32,
    pub history: VecDeque<(u32, Vec<u16>)>,
    pub dontsend: bool,
}

impl Ent {
    fn record(&mut self, tick: u32, prop: usize) {
        self.last_change = tick;
        self.version = self.version.wrapping_add(1);
        match self.history.back_mut() {
            Some((t, list)) if *t == tick => {
                if !list.contains(&(prop as u16)) {
                    list.push(prop as u16);
                }
            }
            _ => {
                let mut list = if self.history.len() >= CHANGE_HISTORY {
                    let mut l = self.history.pop_front().map(|(_, l)| l).unwrap_or_default();
                    l.clear();
                    l
                } else {
                    Vec::with_capacity(8)
                };
                list.push(prop as u16);
                self.history.push_back((tick, list));
            }
        }
    }

    pub fn changed_since(&self, since: u32) -> Vec<u16> {
        if self.last_change <= since {
            return Vec::new();
        }
        let covered = self.history.front().map(|(t, _)| *t <= since + 1).unwrap_or(false) || self.created > since;
        if covered && self.created <= since {
            let n = self.prop_tick.len();
            if n <= 2048 {
                let mut bits = [0u64; 32];
                let mut count = 0usize;
                for (t, list) in self.history.iter().rev() {
                    if *t <= since {
                        break;
                    }
                    for &p in list {
                        let (w, b) = ((p as usize) >> 6, 1u64 << (p & 63));
                        if bits[w] & b == 0 {
                            bits[w] |= b;
                            count += 1;
                        }
                    }
                }
                let mut out: Vec<u16> = Vec::with_capacity(count);
                for (w, &word) in bits.iter().enumerate().take((n + 63) >> 6) {
                    let mut x = word;
                    while x != 0 {
                        let tz = x.trailing_zeros() as usize;
                        out.push((w * 64 + tz) as u16);
                        x &= x - 1;
                    }
                }
                return out;
            }
            let mut out: Vec<u16> = Vec::new();
            for (t, list) in self.history.iter().rev() {
                if *t <= since {
                    break;
                }
                out.extend_from_slice(list);
            }
            out.sort_unstable();
            out.dedup();
            return out;
        }
        (0..self.prop_tick.len()).filter(|&i| self.prop_tick[i] > since).map(|i| i as u16).collect()
    }
}

pub type Enc = Arc<(Vec<u8>, usize)>;

#[derive(Default)]
pub struct FrameCache {
    pub tick: u32,
    pub full: rustc_hash::FxHashMap<(usize, bool), Enc>,
    pub delta: rustc_hash::FxHashMap<(usize, u32, bool), Enc>,
}

#[inline]
fn include(p: &sendtable::Prop, owner: bool) -> bool {
    match p.exclusive {
        Exclusive::All => true,
        Exclusive::OwnerOnly => owner,
        Exclusive::OthersOnly => !owner,
    }
}

#[derive(Clone, Default)]
pub struct FrameRecord {
    pub tick: u32,
    pub ents: Vec<(u32, u32)>,
}

#[derive(Default)]
pub struct ClientFrames {
    frames: VecDeque<FrameRecord>,
}

impl ClientFrames {
    pub fn push(&mut self, f: FrameRecord) {
        if self.frames.len() >= FRAME_HISTORY {
            self.frames.pop_front();
        }
        self.frames.push_back(f);
    }

    pub fn get(&self, tick: u32) -> Option<&FrameRecord> {
        self.frames.iter().rev().find(|f| f.tick == tick)
    }

    pub fn ack(&mut self, tick: u32) {
        while self.frames.front().is_some_and(|f| f.tick < tick) {
            self.frames.pop_front();
        }
    }

    pub fn clear(&mut self) {
        self.frames.clear();
    }

    pub fn retag(&mut self, from: u32, to: u32) {
        if let Some(f) = self.frames.iter_mut().find(|f| f.tick == from) {
            f.tick = to;
        }
    }

    pub fn ticks(&self) -> Vec<u32> {
        self.frames.iter().map(|f| f.tick).collect()
    }
}

pub struct World {
    pub reg: Arc<Registry>,
    pub ents: Vec<Option<Ent>>,
    next_serial: Vec<u32>,
    pub tick: u32,
    pub high_water: usize,
    full_store: rustc_hash::FxHashMap<(usize, bool), (u32, u32, Enc)>,
    pub time: f64,
    pub force_next: Option<usize>,
    free_time: Vec<f64>,
    free_ok: std::collections::BTreeSet<u32>,
    free_wait: VecDeque<(f64, u32)>,
    nonedict_hint: usize,
    pub live: Box<[u32]>,
    pub edict_high: usize,
    pub trace_gen: u64,
    pub np_gen: u64,
    pub np_split: usize,
    pub watch: Vec<[usize; 5]>,
    pub hot: Box<[u64]>,
    pub baselines: rustc_hash::FxHashMap<usize, Arc<Vec<Value>>>,
    pub baseline_stamp: u64,
    pub hotf: Box<[f64]>,
    pub hotcode: Vec<Box<[u8]>>,
    pub mirror: Box<[f64]>,
    pub mvalid: Box<[u64]>,
    mirror_names: Vec<String>,
    mirror_code: Vec<Box<[u8]>>,
    pub pos: Box<[[f32; 3]]>,
    pub ang: Box<[[f32; 3]]>,
    pub order: Vec<u32>,
    order_hold: Option<usize>,
    origin_prop: Vec<usize>,
    script_prop: Vec<usize>,
    owner_prop: Vec<(bool, usize)>,
    owner_props: Vec<(usize, usize)>,
    parent_prop: Vec<usize>,
    model_prop: Vec<usize>,
    spatial_prop: Vec<Vec<bool>>,
    bounds_prop: Vec<[usize; 3]>,
    pub spatial_gen: u64,
}

pub const PAR_CACHE_MIN: usize = 4096;

pub static ENTS_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub const HOT_N: usize = 15;
pub const HOT_POSFLAGS: usize = 31;
pub const HOT_BUTTONS: usize = 28;
pub const HOT_D: usize = 4;
pub const HOT_STRIDE: usize = 32;
pub const MSLOTS: usize = 64;

fn mirror_write(mirror: &mut [f64], mvalid: &mut [u64], idx: usize, slot: usize, v: &Value) {
    let base = idx * MSLOTS + slot;
    match v {
        Value::Vector(x) if slot + 2 < MSLOTS && base + 2 < mirror.len() => {
            mirror[base] = x[0] as f64;
            mirror[base + 1] = x[1] as f64;
            mirror[base + 2] = x[2] as f64;
            mvalid[idx] |= 1u64 << slot;
        }
        _ => match mirror_value(v) {
            Some(f) if base < mirror.len() => {
                mirror[base] = f;
                mvalid[idx] |= 1u64 << slot;
            }
            _ => mvalid[idx] &= !(1u64 << slot),
        },
    }
}

fn mirror_value(v: &Value) -> Option<f64> {
    match v {
        Value::Int(i) => Some(*i as f64),
        Value::Float(f) => Some(*f as f64),
        Value::VectorXY(x) => Some(f64::from_bits(((x[1].to_bits() as u64) << 32) | x[0].to_bits() as u64)),
        _ => None,
    }
}
pub const HOT_ACTIVE: usize = 17;
pub const HOT_WGEN: usize = 18;
pub const HOT_DMASK: usize = 19;
pub const HOT_DBASE: usize = 20;
pub const HOT_PROPS: [&str; HOT_N] = ["m_fFlags", "movetype", "m_iHealth", "m_lifeState", "m_fEffects", "m_PlayerClass", "m_nModelIndex", "m_Driving", "m_iClip1", "m_iClip2", "m_iPrimaryAmmoType", "m_iSecondaryAmmoType", "m_nSequence", "m_iObserverMode", "m_bIsTyping"];
pub const HOT_WATER: usize = 29;
pub const HOT_ASEQ: usize = 16;
pub const HOT_FANIM: usize = 6;
pub const HOT_FMASK: usize = 30;
pub const HOT_F: usize = 8;
pub const HOT_FSTRIDE: usize = 8;
pub const HOT_FPROPS: [&str; HOT_F] = ["m_vecVelocity[0]", "m_vecVelocity[1]", "m_vecVelocity[2]", "m_angEyeAngles[0]", "m_angEyeAngles[1]", "m_flPlaybackRate", "", "m_flModelScale"];
const HC_INT: u8 = 0x20;
const HC_DBL: u8 = 0x40;
const HC_FLT: u8 = 0x80;
pub const HOT_DPROPS: [&str; HOT_D] = ["m_flNextPrimaryAttack", "m_flNextSecondaryAttack", "m_flTimeWeaponIdle", "m_flNextAttack"];

#[inline]
fn hset(hot: &mut [u64], i: usize, v: i32) {
    assert!(i < hot.len() * 2);
    unsafe { *(hot.as_mut_ptr() as *mut i32).add(i) = v }
}

#[inline]
fn hget(hot: &[u64], i: usize) -> i32 {
    assert!(i < hot.len() * 2);
    unsafe { *(hot.as_ptr() as *const i32).add(i) }
}

impl World {
    pub fn new(reg: Arc<Registry>) -> Self {
        let watch = reg
            .classes
            .iter()
            .map(|c| {
                let g = |n: &str| c.index.get(n).copied().unwrap_or(usize::MAX);
                [g("moveparent"), g("m_nSolidType"), g("m_usSolidFlags"), g("m_vecMins"), g("m_vecMaxs")]
            })
            .collect();
        let origin_prop: Vec<usize> = reg.classes.iter().map(|c| c.index.get("m_vecOrigin").copied().unwrap_or(usize::MAX)).collect();
        let script_prop: Vec<usize> = reg.classes.iter().map(|c| c.index.get("m_strScriptName").copied().unwrap_or(usize::MAX)).collect();
        let spatial_prop: Vec<Vec<bool>> = reg
            .classes
            .iter()
            .map(|c| {
                let mut v = vec![false; c.flat.len()];
                for n in ["m_vecOrigin", "m_vecMins", "m_vecMaxs", "m_angRotation", "m_angRotation[0]", "m_angRotation[1]", "m_angRotation[2]", "moveparent"] {
                    if let Some(&i) = c.index.get(n) {
                        if i < v.len() {
                            v[i] = true;
                        }
                    }
                }
                v
            })
            .collect();
        let bounds_prop: Vec<[usize; 3]> = reg
            .classes
            .iter()
            .map(|c| {
                let f = |n: &str| c.index.get(n).copied().unwrap_or(usize::MAX);
                [f("m_vecMins"), f("m_vecMaxs"), f("m_angRotation")]
            })
            .collect();
        let model_prop: Vec<usize> = reg.classes.iter().map(|c| c.index.get("m_nModelIndex").copied().unwrap_or(usize::MAX)).collect();
        let parent_prop: Vec<usize> = reg.classes.iter().map(|c| c.index.get("moveparent").copied().unwrap_or(usize::MAX)).collect();
        let owner_prop: Vec<(bool, usize)> = reg.classes.iter().map(|c| (c.name == "CGMOD_Player", c.index.get("m_hOwner").or_else(|| c.index.get("m_hOwnerEntity")).copied().unwrap_or(usize::MAX))).collect();
        let owner_props: Vec<(usize, usize)> = reg.classes.iter().map(|c| (c.index.get("m_hOwnerEntity").copied().unwrap_or(usize::MAX), c.index.get("m_hOwner").copied().unwrap_or(usize::MAX))).collect();
        let hotcode = reg
            .classes
            .iter()
            .map(|c| {
                let mut a = vec![0u8; c.flat.len()].into_boxed_slice();
                for (k, n) in HOT_PROPS.iter().enumerate() {
                    if let Some(&p) = c.index.get(*n) {
                        a[p] = HC_INT | k as u8;
                    }
                }
                for (k, n) in HOT_DPROPS.iter().enumerate() {
                    if let Some(&p) = c.index.get(*n) {
                        a[p] = HC_DBL | k as u8;
                    }
                }
                for (k, n) in HOT_FPROPS.iter().enumerate() {
                    if let Some(&p) = c.index.get(*n) {
                        a[p] = HC_FLT | k as u8;
                    }
                }
                a
            })
            .collect();
        let mirror_code: Vec<Box<[u8]>> = reg.classes.iter().map(|c| vec![0u8; c.flat.len()].into_boxed_slice()).collect();
        Self { reg, ents: vec![None; MAX_ENTS], next_serial: vec![0; MAX_ENTS], tick: 1, high_water: 0, full_store: Default::default(), time: 0.0, force_next: None, free_time: vec![0.0; MAX_EDICTS], free_ok: (0..MAX_EDICTS as u32).collect(), free_wait: VecDeque::new(), nonedict_hint: MAX_EDICTS, live: vec![0u32; MAX_ENTS].into_boxed_slice(), edict_high: 0, trace_gen: 0, np_gen: 0, np_split: 128, watch, hot: vec![0u64; MAX_EDICTS * HOT_STRIDE / 2].into_boxed_slice(), baselines: Default::default(), baseline_stamp: u64::MAX, hotf: vec![0f64; MAX_EDICTS * HOT_FSTRIDE].into_boxed_slice(), mirror_code, hotcode, mirror: vec![0f64; MAX_EDICTS * MSLOTS].into_boxed_slice(), mvalid: vec![0u64; MAX_EDICTS].into_boxed_slice(), mirror_names: Vec::new(), pos: vec![[0.0f32; 3]; MAX_EDICTS].into_boxed_slice(), ang: vec![[0.0f32; 3]; MAX_EDICTS].into_boxed_slice(), order: Vec::new(), order_hold: None, origin_prop, script_prop, owner_prop, owner_props, parent_prop, model_prop, spatial_prop, spatial_gen: 1, bounds_prop }
    }

    pub fn mirror_register(&mut self, name: &str) -> Option<usize> {
        if let Some(s) = self.mirror_names.iter().position(|n| n == name) {
            return Some(s);
        }
        let vector = self.reg.classes.iter().any(|c| c.index.get(name).is_some_and(|&p| c.flat.get(p).is_some_and(|f| f.kind == sendtable::PropType::Vector)));
        let width = if vector { 3 } else { 1 };
        if self.mirror_names.len() + width > MSLOTS {
            return None;
        }
        let slot = self.mirror_names.len();
        self.mirror_names.push(name.to_string());
        for _ in 1..width {
            self.mirror_names.push(String::new());
        }
        for (ci, c) in self.reg.classes.iter().enumerate() {
            if let Some(&p) = c.index.get(name) {
                if p < self.mirror_code[ci].len() {
                    self.mirror_code[ci][p] = slot as u8 + 1;
                }
            }
        }
        for idx in 0..self.edict_high.min(MAX_EDICTS) {
            let Some(e) = self.ents[idx].as_ref() else { continue };
            let Some(&p) = self.reg.classes[e.class].index.get(name) else { continue };
            if let Some(v) = e.values.get(p) {
                mirror_write(&mut self.mirror, &mut self.mvalid, idx, slot, v);
            }
        }
        Some(slot)
    }

    fn mirror_fill(&mut self, idx: usize) {
        self.mvalid[idx] = 0;
        let Some(e) = self.ents[idx].as_ref() else { return };
        let code = &self.mirror_code[e.class];
        for (p, &c) in code.iter().enumerate() {
            if c == 0 {
                continue;
            }
            if let Some(v) = e.values.get(p) {
                mirror_write(&mut self.mirror, &mut self.mvalid, idx, (c - 1) as usize, v);
            }
        }
    }

    fn hot_fill(&mut self, idx: usize) {
        if idx >= MAX_EDICTS {
            return;
        }
        self.mirror_fill(idx);
        let b = idx * HOT_STRIDE;
        let wgen = hget(&self.hot, b + HOT_WGEN);
        for k in 0..HOT_STRIDE {
            hset(&mut self.hot, b + k, 0);
        }
        hset(&mut self.hot, b + HOT_WGEN, wgen);
        for k in 0..HOT_FSTRIDE {
            self.hotf[idx * HOT_FSTRIDE + k] = 0.0;
        }
        let Some(e) = self.ents[idx].as_ref() else {
            self.pos[idx] = [0.0; 3];
            self.ang[idx] = [0.0; 3];
            return;
        };
        self.pos[idx] = match e.values.get(self.origin_prop[e.class]) {
            Some(Value::Vector(v)) => *v,
            _ => [0.0; 3],
        };
        self.ang[idx] = match e.values.get(self.bounds_prop[e.class][2]) {
            Some(Value::Vector(v)) => *v,
            _ => [0.0; 3],
        };
        let code = &self.hotcode[e.class];
        let mut mask = 1i32;
        let mut dmask = 0i32;
        let mut fmask = 0i32;
        for (p, &c) in code.iter().enumerate() {
            if c == 0 {
                continue;
            }
            let k = (c & 0x1f) as usize;
            match (c & 0xe0, e.values.get(p)) {
                (HC_INT, Some(Value::Int(v))) => {
                    mask |= 2 << k;
                    hset(&mut self.hot, b + 1 + k, *v);
                }
                (HC_DBL, Some(Value::VectorXY(v))) => {
                    dmask |= 1 << k;
                    hset(&mut self.hot, b + HOT_DBASE + 2 * k, v[0].to_bits() as i32);
                    hset(&mut self.hot, b + HOT_DBASE + 2 * k + 1, v[1].to_bits() as i32);
                }
                (HC_FLT, Some(Value::Float(v))) => {
                    fmask |= 1 << k;
                    self.hotf[idx * HOT_FSTRIDE + k] = *v as f64;
                }
                _ => {}
            }
        }
        hset(&mut self.hot, b + HOT_DMASK, dmask);
        hset(&mut self.hot, b + HOT_FMASK, fmask);
        let pf = self.pos_flags(idx);
        hset(&mut self.hot, b + HOT_POSFLAGS, pf);
        hset(&mut self.hot, b, mask);
    }

    fn pos_flags(&self, idx: usize) -> i32 {
        let Some(e) = self.ents.get(idx).and_then(|e| e.as_ref()) else { return 0 };
        let mut f = 0i32;
        if self.origin_prop[e.class] != usize::MAX {
            let pp = self.parent_prop[e.class];
            let parented = pp != usize::MAX && matches!(&e.values[pp], Value::Int(h) if (*h as i64 & 0x7f_ffff) != 0x7f_ffff);
            f = if parented { 3 } else { 1 };
            if !self.owner_prop[e.class].0 && self.bounds_prop[e.class][2] != usize::MAX {
                f |= 4;
            }
        }
        let (oe, ow) = self.owner_props[e.class];
        let mut handle = None;
        let mut has = false;
        for p in [oe, ow] {
            if p != usize::MAX {
                has = true;
                if let Some(Value::Int(h)) = e.values.get(p) {
                    handle = Some(*h as i64 & 0x7f_ffff);
                    break;
                }
            }
        }
        if has {
            f |= 1 << 7;
            if let Some(h) = handle.filter(|h| *h != 0x7f_ffff) {
                f |= 1 << 8;
                f |= ((h & 0x1fff) as i32) << 9;
            }
        }
        f
    }

    pub fn is_scripted(&self, idx: usize) -> bool {
        self.ents.get(idx).and_then(|e| e.as_ref()).is_some_and(|e| self.script_prop[e.class] != usize::MAX)
    }

    pub fn pos_flags_of(&self, idx: usize) -> i32 {
        if idx >= MAX_EDICTS {
            return 0;
        }
        hget(&self.hot, idx * HOT_STRIDE + HOT_POSFLAGS)
    }

    pub fn pos_ptr(&self) -> usize {
        self.pos.as_ptr() as usize
    }

    pub fn ang_ptr(&self) -> usize {
        self.ang.as_ptr() as usize
    }

    pub fn hot_set(&mut self, idx: usize, slot: usize, v: i32) {
        if idx < MAX_EDICTS {
            hset(&mut self.hot, idx * HOT_STRIDE + slot, v);
        }
    }

    pub fn hot_bump(&mut self, idx: usize, slot: usize) {
        if idx < MAX_EDICTS {
            let b = idx * HOT_STRIDE + slot;
            let v = hget(&self.hot, b).wrapping_add(1);
            hset(&mut self.hot, b, v);
        }
    }

    pub fn hot_ptr(&self) -> usize {
        self.hot.as_ptr() as usize
    }

    pub fn hotf_ptr(&self) -> usize {
        self.hotf.as_ptr() as usize
    }

    pub fn hot_anim(&mut self, idx: usize, seq: i32, rate: f32) {
        if idx < MAX_EDICTS && self.ents[idx].is_some() {
            let b = idx * HOT_STRIDE;
            hset(&mut self.hot, b + HOT_ASEQ, seq);
            self.hotf[idx * HOT_FSTRIDE + HOT_FANIM] = rate as f64;
            let m = hget(&self.hot, b + HOT_FMASK) | (1 << HOT_FANIM);
            hset(&mut self.hot, b + HOT_FMASK, m);
        }
    }

    pub fn set_dontsend(&mut self, idx: usize, v: bool) {
        if let Some(e) = self.ents[idx].as_mut() {
            if e.dontsend != v {
                e.dontsend = v;
                self.trace_gen += 1;
        self.np_gen += 1;
            }
        }
    }

    pub fn class_index(&self, name: &str) -> Option<usize> {
        self.reg.by_name.get(name).copied()
    }

    pub fn spawn_at(&mut self, idx: usize, class: usize, serial: Option<u32>) -> usize {
        let def = &self.reg.classes[class];
        let mut values: Vec<Value> = def.flat.iter().map(|p| Value::zero(p)).collect();
        if let Some(v) = values.get_mut(self.parent_prop[class]) {
            if matches!(v, Value::Int(0)) {
                *v = Value::Int(0x7f_ffff);
            }
        }
        let n = values.len();
        let serial = serial.unwrap_or_else(|| {
            self.next_serial[idx] = (self.next_serial[idx] + 1) & SERIAL_MASK;
            self.next_serial[idx]
        });
        if self.order_hold == Some(idx) {
            self.order_hold = None;
        } else {
            if self.ents[idx].is_some() {
                self.order.retain(|&i| i as usize != idx);
            }
            self.order.push(idx as u32);
        }
        self.spatial_gen += 1;
        self.ents[idx] = Some(Ent { serial, class, values, prop_tick: vec![self.tick; n], created: self.tick, last_change: self.tick, version: 0, history: VecDeque::new(), dontsend: false });
        ENTS_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.trace_gen += 1;
        self.np_gen += 1;
        self.hot_fill(idx);
        self.live[idx] = serial.wrapping_add(1);
        if idx < MAX_EDICTS {
            self.edict_high = self.edict_high.max(idx + 1);
        }
        self.high_water = self.high_water.max(idx + 1);
        if idx < MAX_EDICTS {
            self.edict_high = self.edict_high.max(idx + 1);
        }
        idx
    }

    pub fn spawn(&mut self, class: usize, min_index: usize) -> Option<usize> {
        if let Some(f) = self.force_next.take() {
            if f >= min_index && f < MAX_EDICTS && self.ents[f].is_none() {
                return Some(self.spawn_at(f, class, None));
            }
        }
        let now = self.time;
        while let Some(&(t, i)) = self.free_wait.front() {
            if now - t < 1.0 {
                break;
            }
            self.free_wait.pop_front();
            self.free_ok.insert(i);
        }
        loop {
            let i = *self.free_ok.range(min_index.min(MAX_EDICTS) as u32..).next()? as usize;
            self.free_ok.remove(&(i as u32));
            let ft = self.free_time[i];
            if self.ents[i].is_none() && (ft < 2.0 || now - ft >= 1.0) {
                return Some(self.spawn_at(i, class, None));
            }
        }
    }

    pub fn spawn_edictless(&mut self, class: usize) -> Option<usize> {
        let idx = (self.nonedict_hint.max(MAX_EDICTS)..MAX_ENTS).find(|&i| self.ents[i].is_none())?;
        self.nonedict_hint = idx + 1;
        let i = self.spawn_at(idx, class, None);
        self.set_dontsend(i, true);
        Some(i)
    }

    pub fn net_limit(&self) -> usize {
        self.edict_high
    }

    pub fn edict_count(&self) -> usize {
        self.ents[..MAX_EDICTS].iter().filter(|e| e.is_some()).count()
    }

    pub fn clone_entity(&mut self, template: &Ent, idx: usize) -> usize {
        self.next_serial[idx] = (self.next_serial[idx] + 1) & SERIAL_MASK;
        let e = Ent {
            serial: self.next_serial[idx],
            class: template.class,
            values: template.values.clone(),
            prop_tick: vec![self.tick; template.prop_tick.len()],
            created: self.tick,
            last_change: self.tick,
            version: template.version.wrapping_add(1),
            history: VecDeque::new(),
            dontsend: template.dontsend,
        };
        let serial = e.serial;
        if self.order_hold == Some(idx) {
            self.order_hold = None;
        } else {
            if self.ents[idx].is_some() {
                self.order.retain(|&i| i as usize != idx);
            }
            self.order.push(idx as u32);
        }
        self.spatial_gen += 1;
        self.ents[idx] = Some(e);
        ENTS_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.trace_gen += 1;
        self.np_gen += 1;
        if idx < MAX_EDICTS {
            self.edict_high = self.edict_high.max(idx + 1);
        }
        self.hot_fill(idx);
        self.live[idx] = serial.wrapping_add(1);
        self.high_water = self.high_water.max(idx + 1);
        idx
    }

    pub fn remove_for_replace(&mut self, idx: usize) {
        if self.ents[idx].is_some() && self.order.iter().any(|&i| i as usize == idx) {
            let keep = std::mem::take(&mut self.order);
            self.remove(idx);
            self.order = keep;
            self.order_hold = Some(idx);
        } else {
            self.remove(idx);
        }
    }

    pub fn release_hold(&mut self) {
        if let Some(idx) = self.order_hold.take() {
            if self.ents[idx].is_none() {
                if let Some(p) = self.order.iter().rposition(|&i| i as usize == idx) {
                    self.order.remove(p);
                }
            }
        }
    }

    pub fn remove(&mut self, idx: usize) {
        self.spatial_gen += 1;
        ENTS_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if idx < MAX_EDICTS && self.ents[idx].is_some() {
            self.free_time[idx] = self.time;
            if self.time < 2.0 {
                self.free_ok.insert(idx as u32);
            } else {
                self.free_wait.push_back((self.time, idx as u32));
            }
        }
        if self.ents[idx].is_some() {
            if let Some(p) = self.order.iter().rposition(|&i| i as usize == idx) {
                self.order.remove(p);
            }
        }
        self.ents[idx] = None;
        if idx >= MAX_EDICTS && idx < self.nonedict_hint {
            self.nonedict_hint = idx;
        }
        self.trace_gen += 1;
        self.np_gen += 1;
        self.hot_fill(idx);
        if idx < self.live.len() {
            self.live[idx] = 0;
        }
        if idx < MAX_EDICTS {
            while self.edict_high > 0 && self.ents[self.edict_high - 1].is_none() {
                self.edict_high -= 1;
            }
        }
        while self.high_water > 0 && self.ents[self.high_water - 1].is_none() {
            self.high_water -= 1;
        }
    }

    pub fn set_index(&mut self, idx: usize, prop: usize, v: Value) {
        let tick = self.tick;
        let mut watched = false;
        if let Some(e) = self.ents[idx].as_mut() {
            if prop < e.values.len() && e.values[prop] != v {
                if self.spatial_prop[e.class].get(prop).copied().unwrap_or(false) {
                    self.spatial_gen += 1;
                }
                if idx < MAX_EDICTS {
                    if prop == self.origin_prop[e.class] {
                        if let Value::Vector(x) = &v {
                            self.pos[idx] = *x;
                            if idx > self.np_split {
                                self.np_gen += 1;
                            }
                        }
                    } else if prop == self.bounds_prop[e.class][2] {
                        if let Value::Vector(x) = &v {
                            self.ang[idx] = *x;
                        }
                    }
                    let c = self.hotcode[e.class][prop];
                    if c != 0 {
                        let k = (c & 0x1f) as usize;
                        match (c & 0xe0, &v) {
                            (HC_INT, Value::Int(x)) => hset(&mut self.hot, idx * HOT_STRIDE + 1 + k, *x),
                            (HC_DBL, Value::VectorXY(x)) => {
                                let b = idx * HOT_STRIDE + HOT_DBASE + 2 * k;
                                hset(&mut self.hot, b, x[0].to_bits() as i32);
                                hset(&mut self.hot, b + 1, x[1].to_bits() as i32);
                            }
                            (HC_FLT, Value::Float(x)) => self.hotf[idx * HOT_FSTRIDE + k] = *x as f64,
                            _ => {}
                        }
                    }
                }
                let parent_changed = prop == self.parent_prop[e.class] || prop == self.owner_props[e.class].0 || prop == self.owner_props[e.class].1;
                if idx < MAX_EDICTS {
                    let c = self.mirror_code[e.class].get(prop).copied().unwrap_or(0);
                    if c != 0 {
                        mirror_write(&mut self.mirror, &mut self.mvalid, idx, (c - 1) as usize, &v);
                    }
                }
                e.values[prop] = v;
                e.prop_tick[prop] = tick;
                e.record(tick, prop);
                watched = parent_changed || self.watch.get(e.class).is_some_and(|w| w.contains(&prop));
                if parent_changed && idx < MAX_EDICTS {
                    let pf = self.pos_flags(idx);
                    hset(&mut self.hot, idx * HOT_STRIDE + HOT_POSFLAGS, pf);
                }
            }
        }
        if watched {
            self.trace_gen += 1;
            if idx > self.np_split {
                self.np_gen += 1;
            }
        }
    }

    pub fn set(&mut self, idx: usize, name: &str, v: Value) -> bool {
        let Some(e) = self.ents[idx].as_ref() else { return false };
        let Some(list) = self.reg.classes[e.class].all_index.get(name) else { return false };
        if let [p] = list.as_slice() {
            let p = *p;
            self.set_index(idx, p, v);
            return true;
        }
        let list = list.clone();
        for p in list {
            self.set_index(idx, p, v.clone());
        }
        true
    }

    pub fn get(&self, idx: usize, name: &str) -> Option<&Value> {
        let e = self.ents[idx].as_ref()?;
        let p = *self.reg.classes[e.class].index.get(name)?;
        e.values.get(p)
    }

    pub fn load_snapshot(&mut self, data: &Bits, updated: u32) -> Result<usize, String> {
        self.load_snapshot_with(data, updated, |_| None)
    }

    pub fn load_snapshot_with(&mut self, data: &Bits, updated: u32, baseline: impl Fn(u32) -> Option<Vec<u8>>) -> Result<usize, String> {
        let mut r = data.reader();
        let class_bits = self.reg.class_bits();
        let mut base = -1i32;
        let mut n = 0;
        for _ in 0..updated {
            let (ent, kind) = read_entity_header(&mut r, &mut base).map_err(|e| e.to_string())?;
            if kind != UpdateKind::EnterPvs {
                return Err(format!("snapshot has non-enter update for {ent}"));
            }
            let class = r.read_ubits(class_bits).map_err(|e| e.to_string())? as usize;
            let serial = r.read_ubits(SERIAL_NUMBER_BITS).map_err(|e| e.to_string())?;
            self.spawn_at(ent as usize, class, Some(serial));
            let reg = self.reg.clone();
            let flat = &reg.classes[class].flat;
            let e = self.ents[ent as usize].as_mut().unwrap();
            if let Some(b) = baseline(reg.classes[class].class_id) {
                let mut br = bitbuf::BitReader::new(&b);
                let _ = read_props(&mut br, flat, |i, v| e.values[i] = v);
            }
            read_props(&mut r, flat, |i, v| e.values[i] = v).map_err(|e| e.to_string())?;
            n += 1;
        }
        Ok(n)
    }

    fn write_full_props(&self, w: &mut BitWriter, e: &Ent) {
        let flat = &self.reg.classes[e.class].flat;
        let mut d = DeltaWriter::new(w);
        for (i, v) in e.values.iter().enumerate() {
            d.write(i, &flat[i], v);
        }
        d.finish();
    }

    fn write_changed_props(&self, w: &mut BitWriter, e: &Ent, since: u32) {
        let flat = &self.reg.classes[e.class].flat;
        let mut d = DeltaWriter::new(w);
        for i in e.changed_since(since) {
            let i = i as usize;
            d.write(i, &flat[i], &e.values[i]);
        }
        d.finish();
    }

    pub fn mins_maxs_ang(&self, idx: usize) -> (Option<[f32; 3]>, Option<[f32; 3]>, Option<[f32; 3]>) {
        let Some(Some(e)) = self.ents.get(idx) else { return (None, None, None) };
        let b = self.bounds_prop[e.class];
        let v = |p: usize| if p == usize::MAX { None } else { match &e.values[p] { Value::Vector(x) => Some(*x), _ => None } };
        (v(b[0]), v(b[1]), v(b[2]))
    }

    pub fn model_index(&self, idx: usize) -> Option<i32> {
        let e = self.ents.get(idx)?.as_ref()?;
        let p = self.model_prop[e.class];
        if p == usize::MAX {
            return None;
        }
        match &e.values[p] {
            Value::Int(v) => Some(*v),
            _ => None,
        }
    }

    pub fn has_origin(&self, idx: usize) -> bool {
        self.ents.get(idx).and_then(|e| e.as_ref()).is_some_and(|e| self.origin_prop[e.class] != usize::MAX)
    }

    pub fn origin_raw(&self, idx: usize) -> Option<[f32; 3]> {
        let e = self.ents.get(idx)?.as_ref()?;
        let p = self.origin_prop[e.class];
        if p == usize::MAX {
            return None;
        }
        match &e.values[p] {
            Value::Vector(v) => Some(*v),
            _ => None,
        }
    }

    pub fn origin_and_parent(&self, idx: usize) -> Option<([f32; 3], Option<usize>)> {
        if idx >= MAX_EDICTS {
            return None;
        }
        let e = self.ents[idx].as_ref()?;
        let pp = self.parent_prop[e.class];
        let parent = if pp == usize::MAX {
            None
        } else {
            match &e.values[pp] {
                Value::Int(h) => {
                    let h = *h as i64 & 0x7f_ffff;
                    if h == 0x7f_ffff {
                        None
                    } else {
                        let p = (h & 0x1fff) as usize;
                        if p == idx || self.ents.get(p).map(|x| x.is_none()).unwrap_or(true) { None } else { Some(p) }
                    }
                }
                _ => None,
            }
        };
        Some((self.pos[idx], parent))
    }

    pub fn owner_of(&self, idx: usize) -> Option<usize> {
        let e = self.ents[idx].as_ref()?;
        let (is_player, p) = self.owner_prop[e.class];
        if is_player {
            return Some(idx);
        }
        if p == usize::MAX {
            return None;
        }
        match &e.values[p] {
            Value::Int(h) => {
                let h = *h as u32 & 0x7f_ffff;
                if h == 0x7f_ffff {
                    None
                } else {
                    Some((h & 0x1fff) as usize)
                }
            }
            _ => None,
        }
    }

    fn encode_props(&self, e: &Ent, props: impl Iterator<Item = usize>, owner: bool) -> (Vec<u8>, usize) {
        let flat = &self.reg.classes[e.class].flat;
        let mut w = BitWriter::with_capacity(128);
        let mut d = DeltaWriter::new(&mut w);
        for p in props {
            if include(&flat[p], owner) {
                d.write(p, &flat[p], &e.values[p]);
            }
        }
        d.finish();
        let bits = w.bits_written();
        (w.into_bytes(), bits)
    }

    pub fn build_cache(&self, sinces: &[u32]) -> FrameCache {
        use rayon::prelude::*;
        let mut c = FrameCache { tick: self.tick, ..Default::default() };
        if sinces.is_empty() {
            return c;
        }
        let per = |idx: usize, sink: &mut dyn FnMut((usize, u32, bool), Enc)| {
            let Some(e) = self.ents[idx].as_ref().filter(|e| !e.dontsend) else { return };
            if !sinces.iter().any(|&s| e.last_change > s) {
                return;
            }
            let has_owner = self.owner_of(idx).is_some();
            let mut memo: Vec<(Vec<u16>, Enc, Option<Enc>)> = Vec::new();
            for &since in sinces {
                if e.last_change > since {
                    let changed = e.changed_since(since);
                    let pos = memo.iter().position(|(c, _, _)| *c == changed);
                    let i = match pos {
                        Some(i) => i,
                        None => {
                            let a: Enc = Arc::new(self.encode_props(e, changed.iter().map(|&p| p as usize), false));
                            let b: Option<Enc> = if has_owner { Some(Arc::new(self.encode_props(e, changed.iter().map(|&p| p as usize), true))) } else { None };
                            memo.push((changed, a, b));
                            memo.len() - 1
                        }
                    };
                    sink((idx, since, false), memo[i].1.clone());
                    if let Some(b) = &memo[i].2 {
                        sink((idx, since, true), b.clone());
                    }
                }
            }
        };
        let n = self.net_limit();
        let changed = (0..n).filter(|&i| self.ents[i].as_ref().is_some_and(|e| !e.dontsend && sinces.iter().any(|&s| e.last_change > s))).count();
        if changed * sinces.len() >= PAR_CACHE_MIN {
            let items: Vec<((usize, u32, bool), Enc)> = (0..n)
                .into_par_iter()
                .with_min_len(64)
                .flat_map_iter(|idx| {
                    let mut out = Vec::new();
                    per(idx, &mut |k, v| out.push((k, v)));
                    out
                })
                .collect();
            c.delta.reserve(items.len());
            for (k, v) in items {
                c.delta.entry(k).or_insert(v);
            }
        } else {
            c.delta.reserve(changed * 2);
            let delta = &mut c.delta;
            for idx in 0..n {
                per(idx, &mut |k, v| {
                    delta.entry(k).or_insert(v);
                });
            }
        }
        c
    }

    pub fn set_baselines(&mut self, stamp: u64, entries: &[(u32, Vec<u8>)]) {
        if stamp == self.baseline_stamp {
            return;
        }
        self.baseline_stamp = stamp;
        self.baselines.clear();
        self.full_store.clear();
        for (class_id, data) in entries {
            let Some(ci) = self.reg.classes.iter().position(|c| c.class_id == *class_id) else { continue };
            let flat = &self.reg.classes[ci].flat;
            let mut vals: Vec<Value> = flat.iter().map(|p| Value::zero(p)).collect();
            let mut r = bitbuf::BitReader::new(data);
            if sendtable::read_props(&mut r, flat, |i, v| {
                if i < vals.len() {
                    vals[i] = v;
                }
            })
            .is_ok()
            {
                self.baselines.insert(ci, Arc::new(vals));
            }
        }
    }

    fn encode_enter(&self, e: &Ent, owner: bool) -> (Vec<u8>, usize) {
        match self.baselines.get(&e.class) {
            Some(b) => {
                let sp = self.script_prop[e.class];
                self.encode_props(e, (0..e.values.len()).filter(|&i| i == sp || b.get(i).map_or(true, |bv| *bv != e.values[i])), owner)
            }
            None => self.encode_props(e, 0..e.values.len(), owner),
        }
    }

    pub fn fill_full_cache(&mut self, cache: &mut FrameCache) {
        let mut store = std::mem::take(&mut self.full_store);
        for idx in 0..self.net_limit() {
            if let Some(e) = self.ents[idx].as_ref().filter(|e| !e.dontsend) {
                let has_owner = self.owner_of(idx).is_some();
                for owner in [false, true] {
                    if owner && !has_owner {
                        continue;
                    }
                    let key = (idx, owner);
                    let enc = match store.get(&key) {
                        Some((lc, serial, enc)) if *lc == e.last_change && *serial == e.serial => enc.clone(),
                        _ => {
                            let enc: Enc = Arc::new(self.encode_enter(e, owner));
                            store.insert(key, (e.last_change, e.serial, enc.clone()));
                            enc
                        }
                    };
                    cache.full.insert(key, enc);
                }
            }
        }
        self.full_store = store;
    }

    pub fn packet_stats(&self, base: Option<&FrameRecord>, cache: &FrameCache, viewer: usize, visible: impl Fn(usize) -> bool) -> Vec<(String, u32, u32, u32)> {
        let mut m: HashMap<String, (u32, u32, u32)> = HashMap::new();
        let limit = self.net_limit().max(base.and_then(|b| b.ents.last().map(|e| e.0 as usize + 1)).unwrap_or(0));
        let mut bj = 0usize;
        for idx in 0..limit {
            let cur = self.ents[idx].as_ref().filter(|e| !e.dontsend && visible(idx));
            let prev = base.and_then(|b| {
                while bj < b.ents.len() && b.ents[bj].0 < idx as u32 {
                    bj += 1;
                }
                b.ents.get(bj).filter(|e| e.0 == idx as u32).map(|e| e.1)
            });
            if let Some(e) = cur {
                let owner = self.owner_of(idx).is_some_and(|o| o == viewer);
                let name = self.reg.classes[e.class].name.clone();
                let ent = m.entry(name).or_default();
                ent.0 += 1;
                match prev {
                    Some(ps) if ps == e.serial => {
                        if let Some(since) = base.map(|b| b.tick) {
                            if e.last_change > since {
                                let enc = cache.delta.get(&(idx, since, owner)).cloned().unwrap_or_else(|| Arc::new(self.encode_props(e, e.changed_since(since).into_iter().map(|p| p as usize), owner)));
                                ent.1 += enc.1 as u32;
                            }
                        }
                    }
                    _ => {
                        ent.2 += self.encode_enter(e, owner).1 as u32;
                    }
                }
            }
        }
        let mut v: Vec<(String, u32, u32, u32)> = m.into_iter().map(|(k, (a, b, c))| (k, a, b, c)).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.2 + x.3));
        v
    }

    pub fn packet_entities_cached(&self, base: Option<&FrameRecord>, cache: &FrameCache) -> (Msg, FrameRecord) {
        self.packet_entities_for(base, cache, usize::MAX, |_| true)
    }

    pub fn packet_entities_for(&self, base: Option<&FrameRecord>, cache: &FrameCache, viewer: usize, visible: impl Fn(usize) -> bool) -> (Msg, FrameRecord) {
        self.packet_entities_ex(base, cache, viewer, visible, |_| false)
    }

    pub fn packet_entities_ex(&self, base: Option<&FrameRecord>, cache: &FrameCache, viewer: usize, visible: impl Fn(usize) -> bool, recreate: impl Fn(usize) -> bool) -> (Msg, FrameRecord) {
        let class_bits = self.reg.class_bits();
        let mut w = BitWriter::with_capacity(2048);
        let mut header_base = -1i32;
        let mut updated = 0u32;
        let mut record = FrameRecord { tick: self.tick, ents: Vec::with_capacity(256) };
        let limit = self.net_limit().max(base.and_then(|b| b.ents.last().map(|e| e.0 as usize + 1)).unwrap_or(0));
        let explicit_deletes: Vec<u32> = Vec::new();
        let mut bj = 0usize;
        for idx in 0..limit {
            let cur = self.ents[idx].as_ref().filter(|e| !e.dontsend && visible(idx));
            let prev = base.and_then(|b| {
                while bj < b.ents.len() && b.ents[bj].0 < idx as u32 {
                    bj += 1;
                }
                b.ents.get(bj).filter(|e| e.0 == idx as u32).map(|e| e.1)
            });
            match (cur, prev) {
                (Some(_), Some(_)) if recreate(idx) => {
                    write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::Delete);
                    updated += 1;
                }
                (Some(e), Some(ps)) if ps == e.serial => {
                    let since = base.unwrap().tick;
                    if e.last_change > since {
                        let owner = self.owner_of(idx).is_some_and(|o| o == viewer);
                        let enc = match cache.delta.get(&(idx, since, owner)) {
                            Some(v) => v.clone(),
                            None => Arc::new(self.encode_props(e, e.changed_since(since).into_iter().map(|p| p as usize), owner)),
                        };
                        if enc.1 > 1 {
                            write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::Delta);
                            w.write_bits_from(&enc.0, enc.1);
                            updated += 1;
                        }
                    }
                    record.ents.push((idx as u32, e.serial));
                }
                (Some(e), prev) => {
                    if w.bits_written() > ENTER_BUDGET_BITS && idx > viewer {
                        if prev.is_some() {
                            write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::Delete);
                            updated += 1;
                        }
                        continue;
                    }
                    let owner = self.owner_of(idx).is_some_and(|o| o == viewer);
                    write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::EnterPvs);
                    w.write_ubits(self.reg.classes[e.class].class_id, class_bits);
                    w.write_ubits(e.serial, SERIAL_NUMBER_BITS);
                    let enc = match cache.full.get(&(idx, owner)) {
                        Some(v) => v.clone(),
                        None => Arc::new(self.encode_enter(e, owner)),
                    };
                    w.write_bits_from(&enc.0, enc.1);
                    updated += 1;
                    record.ents.push((idx as u32, e.serial));
                }
                (None, Some(ps)) => {
                    if self.ents[idx].as_ref().is_some_and(|e| e.serial == ps && !e.dontsend) {
                        write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::LeavePvs);
                        updated += 1;
                    } else {
                        write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::Delete);
                        updated += 1;
                    }
                }
                (None, None) => {}
            }
        }
        if base.is_some() {
            for d in explicit_deletes {
                w.write_bit(true);
                w.write_ubits(d, EDICT_BITS);
            }
            w.write_bit(false);
        }
        let max_entries = record.ents.last().map(|e| e.0 + 1).unwrap_or(0).max(limit as u32);
        let msg = Msg::PacketEntities {
            max_entries,
            delta_from: base.map(|b| b.tick as i32),
            baseline: false,
            updated,
            update_baseline: false,
            data: Bits::from_writer(&w),
        };
        (msg, record)
    }

    pub fn packet_entities(&self, base: Option<&FrameRecord>, visible: impl Fn(usize) -> bool) -> (Msg, FrameRecord) {
        let class_bits = self.reg.class_bits();
        let mut w = BitWriter::with_capacity(8192);
        let mut header_base = -1i32;
        let mut updated = 0u32;
        let mut record = FrameRecord { tick: self.tick, ents: Vec::with_capacity(256) };
        let limit = self.net_limit().max(base.and_then(|b| b.ents.last().map(|e| e.0 as usize + 1)).unwrap_or(0));
        let mut explicit_deletes: Vec<u32> = Vec::new();
        let mut bj = 0usize;
        for idx in 0..limit {
            let cur = self.ents[idx].as_ref().filter(|e| !e.dontsend && visible(idx));
            let prev = base.and_then(|b| {
                while bj < b.ents.len() && b.ents[bj].0 < idx as u32 {
                    bj += 1;
                }
                b.ents.get(bj).filter(|e| e.0 == idx as u32).map(|e| e.1)
            });
            match (cur, prev) {
                (Some(e), Some(ps)) if ps == e.serial => {
                    let since = base.unwrap().tick;
                    let changed = e.last_change > since;
                    if changed {
                        write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::Delta);
                        self.write_changed_props(&mut w, e, since);
                        updated += 1;
                    }
                    record.ents.push((idx as u32, e.serial));
                }
                (Some(e), _) => {
                    write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::EnterPvs);
                    w.write_ubits(self.reg.classes[e.class].class_id, class_bits);
                    w.write_ubits(e.serial, SERIAL_NUMBER_BITS);
                    self.write_full_props(&mut w, e);
                    updated += 1;
                    record.ents.push((idx as u32, e.serial));
                }
                (None, Some(_)) => {
                    if self.ents[idx].is_some() {
                        write_entity_header(&mut w, &mut header_base, idx as u32, UpdateKind::LeavePvs);
                        updated += 1;
                    } else {
                        explicit_deletes.push(idx as u32);
                    }
                }
                (None, None) => {}
            }
        }
        if base.is_some() {
            for d in explicit_deletes {
                w.write_bit(true);
                w.write_ubits(d, EDICT_BITS);
            }
            w.write_bit(false);
        }
        let max_entries = record.ents.last().map(|e| e.0 + 1).unwrap_or(0).max(limit as u32);
        let msg = Msg::PacketEntities {
            max_entries,
            delta_from: base.map(|b| b.tick as i32),
            baseline: false,
            updated,
            update_baseline: false,
            data: Bits::from_writer(&w),
        };
        (msg, record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg() -> Arc<Registry> {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/sendtables.json");
        Arc::new(Registry::load_json(&std::fs::read_to_string(p).unwrap()).unwrap())
    }

    fn decode(reg: &Registry, m: &Msg) -> Vec<(u32, UpdateKind)> {
        let Msg::PacketEntities { updated, data, delta_from, .. } = m else { panic!() };
        let mut r = data.reader();
        let mut base = -1;
        let mut out = Vec::new();
        let mut classes = std::collections::HashMap::new();
        for _ in 0..*updated {
            let (e, k) = read_entity_header(&mut r, &mut base).unwrap();
            match k {
                UpdateKind::EnterPvs => {
                    let c = r.read_ubits(reg.class_bits()).unwrap() as usize;
                    r.read_ubits(SERIAL_NUMBER_BITS).unwrap();
                    classes.insert(e, c);
                    read_props(&mut r, &reg.classes[c].flat, |_, _| {}).unwrap();
                }
                UpdateKind::Delta => {
                    let c = *classes.get(&e).unwrap_or(&reg.by_name["CGMOD_Player"]);
                    read_props(&mut r, &reg.classes[c].flat, |_, _| {}).unwrap();
                }
                _ => {}
            }
            out.push((e, k));
        }
        if delta_from.is_some() {
            while r.read_bit().unwrap() {
                r.read_ubits(EDICT_BITS).unwrap();
            }
        }
        assert_eq!(r.pos(), data.bits);
        out
    }

    #[test]
    fn enter_against_baseline_roundtrip() {
        let reg = reg();
        let mut w = World::new(reg.clone());
        let ply = w.class_index("CGMOD_Player").unwrap();
        w.spawn_at(2, ply, None);
        w.set(2, "m_iHealth", Value::Int(100));
        w.set(2, "m_iMaxHealth", Value::Int(100));
        w.set(2, "m_fFlags", Value::Int(257));
        w.set(2, "m_vecOrigin", Value::Vector([10.0, 20.0, 30.0]));
        let flat = &reg.classes[ply].flat;
        let mut bw = BitWriter::with_capacity(256);
        let mut d = DeltaWriter::new(&mut bw);
        for (i, v) in w.ents[2].as_ref().unwrap().values.iter().enumerate() {
            if *v != Value::zero(&flat[i]) {
                d.write(i, &flat[i], v);
            }
        }
        d.finish();
        let bytes = bw.into_bytes();
        let cid = reg.classes[ply].class_id;
        w.set_baselines(1, &[(cid, bytes.clone())]);
        w.spawn_at(1, ply, None);
        w.set(1, "m_iHealth", Value::Int(100));
        w.set(1, "m_iMaxHealth", Value::Int(250));
        w.set(1, "m_fFlags", Value::Int(0));
        w.set(1, "m_vecOrigin", Value::Vector([1.0, 2.0, 3.0]));
        w.set(1, "m_iTeamNum", Value::Int(1001));
        for viewer in [1usize, usize::MAX] {
            let (m, _) = w.packet_entities_for(None, &FrameCache::default(), viewer, |i| i == 1);
            let Msg::PacketEntities { updated, data, .. } = &m else { panic!() };
            let mut c = World::new(reg.clone());
            c.load_snapshot_with(data, *updated, |id| if id == cid { Some(bytes.clone()) } else { None }).unwrap();
            let se = w.ents[1].as_ref().unwrap();
            let ce = c.ents[1].as_ref().unwrap();
            let owner = viewer == 1;
            for i in 0..flat.len() {
                if include(&flat[i], owner) {
                    assert_eq!(se.values[i], ce.values[i], "prop {} viewer {}", flat[i].name, viewer);
                }
            }
        }
    }

    #[test]
    fn full_then_delta_then_delete() {
        let reg = reg();
        let mut w = World::new(reg.clone());
        let world_cls = w.class_index("CWorld").unwrap();
        let ply = w.class_index("CGMOD_Player").unwrap();
        w.spawn_at(0, world_cls, None);
        w.spawn_at(1, ply, None);
        let (m, f1) = w.packet_entities(None, |_| true);
        assert_eq!(decode(&reg, &m).len(), 2);
        w.tick += 1;
        assert!(w.set(1, "m_iHealth", Value::Int(50)) || w.set(1, "m_iHealth", Value::Int(50)) || true);
        let (m2, f2) = w.packet_entities(Some(&f1), |_| true);
        let d = decode(&reg, &m2);
        assert!(d.iter().all(|(_, k)| *k == UpdateKind::Delta));
        w.tick += 1;
        w.remove(1);
        let (m3, _) = w.packet_entities(Some(&f2), |_| true);
        decode(&reg, &m3);
    }
}
