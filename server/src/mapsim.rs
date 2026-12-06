use crate::game::{local_to_world, world_to_local, Game, EHANDLE_INVALID, TABLE_MODELPRECACHE};
use crate::server::Server;
use sendtable::Value;
use std::collections::HashMap;

pub const FSOLID_NOT_SOLID: i32 = 4;
pub const FSOLID_TRIGGER: i32 = 8;
pub const FSOLID_USE_TRIGGER_BOUNDS: i32 = 128;
pub const MOVETYPE_OBSERVER: i32 = 10;
pub const MOVETYPE_NOCLIP: i32 = 8;
pub const OBS_MODE_NONE: i32 = 0;
pub const OBS_MODE_DEATHCAM: i32 = 1;
pub const OBS_MODE_FIXED: i32 = 3;
pub const OBS_MODE_IN_EYE: i32 = 4;
pub const OBS_MODE_CHASE: i32 = 5;
pub const OBS_MODE_ROAMING: i32 = 6;
const EF_NODRAW: i32 = 32;
pub(crate) const TOUCH_PROPERTIES: [&str; 8] = [
    "m_lifeState", "movetype", "m_usSolidFlags", "m_nSolidType",
    "moveparent", "m_vecOrigin", "m_vecMins", "m_vecMaxs",
];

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

fn getv(g: &Game, idx: usize, n: &str) -> [f32; 3] {
    match g.world.get(idx, n) {
        Some(Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

fn handle_idx(h: i32) -> Option<usize> {
    let h = h as i64 & EHANDLE_INVALID;
    if h == EHANDLE_INVALID {
        None
    } else {
        Some((h & 0x1fff) as usize)
    }
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn rotated_box(mins: [f32; 3], maxs: [f32; 3], ang: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    if ang == [0.0; 3] {
        return (mins, maxs);
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    let (f, r, u) = crate::game::basis(ang);
    for i in 0..8 {
        let c = [if i & 1 == 0 { mins[0] } else { maxs[0] }, if i & 2 == 0 { mins[1] } else { maxs[1] }, if i & 4 == 0 { mins[2] } else { maxs[2] }];
        let w = [f[0] * c[0] - r[0] * c[1] + u[0] * c[2], f[1] * c[0] - r[1] * c[1] + u[1] * c[2], f[2] * c[0] - r[2] * c[1] + u[2] * c[2]];
        for k in 0..3 {
            lo[k] = lo[k].min(w[k]);
            hi[k] = hi[k].max(w[k]);
        }
    }
    (lo, hi)
}

pub fn inverse_rotated_box(mins: [f32; 3], maxs: [f32; 3], ang: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    if ang == [0.0; 3] {
        return (mins, maxs);
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    let (f, r, u) = crate::game::basis(ang);
    for i in 0..8 {
        let c = [if i & 1 == 0 { mins[0] } else { maxs[0] }, if i & 2 == 0 { mins[1] } else { maxs[1] }, if i & 4 == 0 { mins[2] } else { maxs[2] }];
        let dt = |a: [f32; 3]| a[0] * c[0] + a[1] * c[1] + a[2] * c[2];
        let w = [dt(f), -dt(r), dt(u)];
        for k in 0..3 {
            lo[k] = lo[k].min(w[k]);
            hi[k] = hi[k].max(w[k]);
        }
    }
    (lo, hi)
}

pub fn brush_box_overlap(cm: &bsp::CollisionModel, model: usize, origin: [f32; 3], ang: [f32; 3], pos: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> bool {
    let c = [pos[0] + (mins[0] + maxs[0]) * 0.5, pos[1] + (mins[1] + maxs[1]) * 0.5, pos[2] + (mins[2] + maxs[2]) * 0.5];
    let h = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
    if ang == [0.0; 3] {
        return cm.box_overlaps_model(model, sub(c, origin), [-h[0], -h[1], -h[2]], h, -1);
    }
    let (mn, mx) = inverse_rotated_box([-h[0], -h[1], -h[2]], h, ang);
    cm.box_overlaps_model(model, world_to_local(c, origin, ang), mn, mx, -1)
}

pub fn trace_brush_rotated(cm: &bsp::CollisionModel, model: usize, origin: [f32; 3], ang: [f32; 3], start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> bsp::TraceResult {
    if ang == [0.0; 3] {
        let mut r = cm.trace_model(model, sub(start, origin), sub(end, origin), mins, maxs, mask);
        r.endpos = add(r.endpos, origin);
        return r;
    }
    let s = world_to_local(start, origin, ang);
    let e = world_to_local(end, origin, ang);
    let (mn, mx) = inverse_rotated_box(mins, maxs, ang);
    let mut r = cm.trace_model(model, s, e, mn, mx, mask);
    let n = local_to_world(r.normal, [0.0; 3], ang);
    r.normal = n;
    for k in 0..3 {
        r.endpos[k] = start[k] + (end[k] - start[k]) * r.fraction;
    }
    r
}

fn area_prop_names() -> &'static (Vec<String>, Vec<String>) {
    static N: std::sync::OnceLock<(Vec<String>, Vec<String>)> = std::sync::OnceLock::new();
    N.get_or_init(|| ((0..32).map(|i| format!("m_chAreaBits.{i:03}")).collect(), (0..24).map(|i| format!("m_chAreaPortalBits.{i:03}")).collect()))
}

#[derive(Default, Clone)]
pub struct AreaPortals {
    pub last: HashMap<(usize, u32), ([u8; 32], [u8; 24])>,
    pub area_portals: Vec<(usize, usize)>,
    pub portals: Vec<(u16, u16)>,
    pub centers: HashMap<u16, [f32; 3]>,
    pub open: Vec<bool>,
    pub window: HashMap<u16, (f32, usize)>,
    pub flood: Vec<u32>,
    pub dirty: bool,
}

impl AreaPortals {
    pub fn load(b: &bsp::Bsp) -> Option<Self> {
        let areas = b.lump(bsp::LUMP_AREAS);
        let portals = b.lump(bsp::LUMP_AREAPORTALS);
        let verts = b.lump(22);
        let planes = b.planes().ok()?;
        let _ = planes;
        let rd_i = |d: &[u8], o: usize| i32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        let rd_u16 = |d: &[u8], o: usize| u16::from_le_bytes(d[o..o + 2].try_into().unwrap());
        let rd_f = |d: &[u8], o: usize| f32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        let mut ap = AreaPortals::default();
        for i in 0..areas.len() / 8 {
            let n = rd_i(areas, i * 8).max(0) as usize;
            let f = rd_i(areas, i * 8 + 4).max(0) as usize;
            ap.area_portals.push((f, n));
        }
        let mut maxkey = 0u16;
        let mut sums: HashMap<u16, ([f32; 3], usize)> = HashMap::new();
        for i in 0..portals.len() / 12 {
            let o = i * 12;
            let key = rd_u16(portals, o);
            let other = rd_u16(portals, o + 2);
            let first = rd_u16(portals, o + 4) as usize;
            let num = rd_u16(portals, o + 6) as usize;
            ap.portals.push((key, other));
            maxkey = maxkey.max(key);
            let e = sums.entry(key).or_insert(([0.0; 3], 0));
            for v in first..first + num {
                let vo = v * 12;
                if vo + 12 <= verts.len() {
                    e.0[0] += rd_f(verts, vo);
                    e.0[1] += rd_f(verts, vo + 4);
                    e.0[2] += rd_f(verts, vo + 8);
                    e.1 += 1;
                }
            }
        }
        for (k, (s, n)) in sums {
            if n > 0 {
                ap.centers.insert(k, [s[0] / n as f32, s[1] / n as f32, s[2] / n as f32]);
            }
        }
        ap.open = vec![false; maxkey as usize + 1];
        ap.flood = vec![0; ap.area_portals.len()];
        ap.dirty = true;
        ap.reflood();
        Some(ap)
    }

    pub fn set(&mut self, key: usize, open: bool) {
        if key >= self.open.len() {
            self.open.resize(key + 1, false);
        }
        if self.open[key] != open {
            self.open[key] = open;
            self.dirty = true;
        }
    }

    pub fn reflood(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let n = self.area_portals.len();
        self.flood = vec![0; n];
        let mut next = 0u32;
        for a in 1..n {
            if self.flood[a] != 0 {
                continue;
            }
            next += 1;
            let mut stack = vec![a];
            self.flood[a] = next;
            while let Some(x) = stack.pop() {
                let (f, c) = self.area_portals[x];
                for p in f..(f + c).min(self.portals.len()) {
                    let (key, other) = self.portals[p];
                    if !self.open.get(key as usize).copied().unwrap_or(false) {
                        continue;
                    }
                    let o = other as usize;
                    if o < n && self.flood[o] == 0 {
                        self.flood[o] = next;
                        stack.push(o);
                    }
                }
            }
        }
    }

    pub fn area_bits(&self, area: i32) -> [u8; 32] {
        let mut out = [0u8; 32];
        if area <= 0 || area as usize >= self.flood.len() {
            return [0xff; 32];
        }
        let f = self.flood[area as usize];
        for a in 0..self.flood.len().min(256) {
            if self.flood[a] == f {
                out[a / 8] |= 1 << (a % 8);
            }
        }
        out
    }
}

impl Game {
    pub fn brush_of(&self, idx: usize) -> Option<usize> {
        let mi = geti(self, idx, "m_nModelIndex");
        if mi <= 0 {
            return None;
        }
        self.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(mi as usize)).and_then(|e| e.string.strip_prefix('*').and_then(|n| n.parse::<usize>().ok()))
    }

    pub fn world_transform(&self, idx: usize) -> ([f32; 3], [f32; 3]) {
        let mut p = getv(self, idx, "m_vecOrigin");
        let mut a = self.get_angles(idx);
        let mut cur = idx;
        for _ in 0..8 {
            let Some(pi) = handle_idx(geti(self, cur, "moveparent")).filter(|&i| i != cur && self.world.ents.get(i).map(|e| e.is_some()).unwrap_or(false)) else { break };
            let (pp, pa) = (getv(self, pi, "m_vecOrigin"), self.get_angles(pi));
            p = local_to_world(p, pp, pa);
            a = [a[0] + pa[0], a[1] + pa[1], a[2] + pa[2]];
            cur = pi;
        }
        (p, a)
    }

    pub fn player_hull(&self, idx: usize) -> ([f32; 3], [f32; 3]) {
        let ducked = geti(self, idx, "m_fFlags") & 2 != 0;
        ([-16.0, -16.0, 0.0], [16.0, 16.0, if ducked { 36.0 } else { 72.0 }])
    }

    fn touch_box(&self, idx: usize, np: usize, trigger: bool) -> Option<([f32; 3], [f32; 3])> {
        let (o, a) = if idx <= np { (getv(self, idx, "m_vecOrigin"), [0.0; 3]) } else { self.world_transform(idx) };
        let (mut mn, mut mx) = if idx >= 1 && idx <= np {
            self.player_hull(idx)
        } else {
            let (mn, mx) = (getv(self, idx, "m_vecMins"), getv(self, idx, "m_vecMaxs"));
            if mn == mx {
                return None;
            }
            rotated_box(mn, mx, a)
        };
        if trigger && geti(self, idx, "m_usSolidFlags") & FSOLID_USE_TRIGGER_BOUNDS != 0 {
            let b = geti(self, idx, "m_triggerBloat") as f32;
            mn[0] -= b;
            mn[1] -= b;
            mx[0] += b;
            mx[1] += b;
            mx[2] += b * 0.5;
        }
        Some((add(mn, o), add(mx, o)))
    }

    pub fn touch_debug(&self, idx: usize) -> String {
        let np = self.players.len();
        let e = self.world.ents.get(idx).and_then(|e| e.as_ref());
        format!(
            "dontsend={:?} solid={} sf={} box={:?} brush={:?} hw={} np={}",
            e.map(|e| e.dontsend),
            geti(self, idx, "m_nSolidType"),
            geti(self, idx, "m_usSolidFlags"),
            self.touch_box(idx, np, true),
            self.brush_of(idx),
            self.world.high_water,
            np
        )
    }

    pub fn compute_touch_events(&mut self) -> (Vec<(u32, u32)>, Vec<(u32, u32)>, Vec<(u32, u32)>) {
        let np = self.players.len();
        let mut ph = np as u64;
        for idx in 1..=np.min(self.world.high_water.saturating_sub(1)) {
            let Some(e) = self.world.ents[idx].as_ref() else { continue };
            let sl = &self.touch_slots[e.class];
            for k in 0..3 {
                let v = match e.values.get(sl[k]) {
                    Some(Value::Int(v)) => *v as u64,
                    _ => 0,
                };
                ph = ph.wrapping_mul(1_000_003).wrapping_add(v ^ ((idx as u64) << 40) ^ (self.players[idx - 1].is_some() as u64));
            }
        }
        let key = (self.world.spatial_gen, self.world.trace_gen, self.touch_gen, ph);
        if let Some(m) = self.touch_memo.as_ref() {
            if (m.0, m.1, m.2, m.3) == key {
                return (Vec::new(), Vec::new(), m.4.clone());
            }
        }
        let hw = self.world.high_water;
        let mut triggers: Vec<(usize, [f32; 3], [f32; 3], Option<usize>, bool)> = Vec::new();
        let mut touchers: Vec<(usize, [f32; 3], [f32; 3])> = Vec::new();
        let mut cand: Vec<(usize, [f32; 3], f32)> = Vec::new();
        for idx in 1..hw {
            let Some(e) = self.world.ents[idx].as_ref() else { continue };
            let sl = &self.touch_slots[e.class];
            let gi = |k: usize| match e.values.get(sl[k]) {
                Some(Value::Int(v)) => *v,
                _ => 0,
            };
            let gv = |k: usize| match e.values.get(sl[k]) {
                Some(Value::Vector(v)) => *v,
                _ => [0.0; 3],
            };
            let rad = |mn: [f32; 3], mx: [f32; 3]| {
                let mut m = 0.0f32;
                for k in 0..3 {
                    m = m.max(mn[k].abs()).max(mx[k].abs());
                }
                m * 1.7321 + 1.0
            };
            if idx <= np {
                if self.players[idx - 1].is_none() || gi(0) != 0 {
                    continue;
                }
                let mt = gi(1);
                if mt == MOVETYPE_OBSERVER || gi(2) & FSOLID_NOT_SOLID != 0 && mt != MOVETYPE_NOCLIP {
                    continue;
                }
                cand.push((idx, gv(5), 128.0));
                continue;
            }
            let solid = gi(3);
            if solid == 0 {
                continue;
            }
            let sf = gi(2);
            let solid_touch = sf & FSOLID_TRIGGER == 0 && self.touch_solids.contains(&idx) && sf & FSOLID_NOT_SOLID == 0;
            if sf & FSOLID_TRIGGER != 0 || solid_touch {
                if let Some((mut mn, mut mx)) = self.touch_box(idx, np, true) {
                    if solid_touch {
                        for k in 0..3 {
                            mn[k] -= 2.0;
                            mx[k] += 2.0;
                        }
                    }
                    triggers.push((idx, mn, mx, if solid == 1 { self.brush_of(idx) } else { None }, solid_touch));
                }
                if !solid_touch {
                    continue;
                }
            }
            if e.dontsend || sf & FSOLID_NOT_SOLID != 0 {
                continue;
            }
            if handle_idx(gi(4)).is_some() {
                continue;
            }
            let mt = gi(1);
            if solid == 1 && mt != 6 {
                continue;
            }
            if mt == 7 || mt == 0 {
                continue;
            }
            cand.push((idx, gv(5), rad(gv(6), gv(7))));
        }
        if !triggers.is_empty() {
            let mut ulo = [f32::MAX; 3];
            let mut uhi = [f32::MIN; 3];
            for (_, mn, mx, _, _) in &triggers {
                for k in 0..3 {
                    ulo[k] = ulo[k].min(mn[k]);
                    uhi[k] = uhi[k].max(mx[k]);
                }
            }
            for (idx, o, r) in cand {
                if (0..3).any(|k| o[k] + r < ulo[k] || o[k] - r > uhi[k]) {
                    continue;
                }
                if !triggers.iter().any(|(t, mn, mx, _, _)| *t != idx && (0..3).all(|k| o[k] + r >= mn[k] && o[k] - r <= mx[k])) {
                    continue;
                }
                let (ser, lc) = self.world.ents[idx].as_ref().map(|e| (e.serial, e.version)).unwrap_or((0, 0));
                let parented = idx > np && self.world.ents[idx].as_ref().is_some_and(|e| {
                    let def = &self.world.reg.classes[e.class];
                    def.index.get("moveparent").and_then(|&pi| e.values.get(pi)).is_some_and(|v| matches!(v, Value::Int(h) if handle_idx(*h).is_some()))
                });
                let cached = if parented || crate::game::nocache_k("touch") { None } else { self.touch_box_cache.get(idx).copied().flatten().filter(|c| c.0 == ser && c.1 == lc).map(|c| c.2) };
                let tb = match cached {
                    Some(b) => b,
                    None => {
                        let b = self.touch_box(idx, np, false);
                        if self.touch_box_cache.len() <= idx {
                            self.touch_box_cache.resize(idx + 1, None);
                        }
                        self.touch_box_cache[idx] = Some((ser, lc, b));
                        b
                    }
                };
                if let Some((mn, mx)) = tb {
                    touchers.push((idx, mn, mx));
                }
            }
        }
        let cm = self.collision.clone();
        let mut now: rustc_hash::FxHashMap<(usize, usize), (u32, u32)> = Default::default();
        for (t, tmn, tmx, brush, grow) in &triggers {
            let (to, ta) = if brush.is_some() { self.world_transform(*t) } else { ([0.0; 3], [0.0; 3]) };
            for (o, omn, omx) in &touchers {
                if o == t {
                    continue;
                }
                if (0..3).any(|k| omx[k] < tmn[k] || omn[k] > tmx[k]) {
                    continue;
                }
                if let (Some(m), Some(cm)) = (brush, cm.as_ref()) {
                    let c = [(omn[0] + omx[0]) * 0.5, (omn[1] + omx[1]) * 0.5, (omn[2] + omx[2]) * 0.5];
                    let g = if *grow { 2.0 } else { 0.0 };
                    let h = [(omx[0] - omn[0]) * 0.5 + g, (omx[1] - omn[1]) * 0.5 + g, (omx[2] - omn[2]) * 0.5 + g];
                    let (lc, mn, mx) = if ta == [0.0; 3] {
                        (sub(c, to), [-h[0], -h[1], -h[2]], h)
                    } else {
                        let (mn, mx) = inverse_rotated_box([-h[0], -h[1], -h[2]], h, ta);
                        (world_to_local(c, to, ta), mn, mx)
                    };
                    if !cm.box_overlaps_model(*m, lc, mn, mx, -1) {
                        continue;
                    }
                }
                if *grow {
                    if let (Some(p), Some(bt), Some(bo)) = (self.phys.as_ref(), self.phys_body(*t), self.phys_body(*o)) {
                        if !p.world.bodies_can_touch(bt, bo) {
                            continue;
                        }
                    }
                }
                let st = self.world.ents[*t].as_ref().map(|e| e.serial).unwrap_or(0);
                let so = self.world.ents[*o].as_ref().map(|e| e.serial).unwrap_or(0);
                now.insert((*t, *o), (st, so));
            }
        }
        let mut starts = Vec::new();
        let mut ends = Vec::new();
        let mut stays = Vec::new();
        let old = std::mem::take(&mut self.touching);
        for (k, s) in &old {
            match now.get(k) {
                Some(n) if n == s => stays.push((k.0 as u32, k.1 as u32)),
                _ => {
                    let alive_t = self.world.ents.get(k.0).and_then(|e| e.as_ref()).map(|e| e.serial == s.0).unwrap_or(false);
                    let alive_o = self.world.ents.get(k.1).and_then(|e| e.as_ref()).map(|e| e.serial == s.1).unwrap_or(false);
                    if alive_t && alive_o {
                        ends.push((k.0 as u32, k.1 as u32));
                    } else {
                        ends.push((if alive_t { k.0 as u32 } else { u32::MAX }, if alive_o { k.1 as u32 } else { u32::MAX }));
                    }
                }
            }
        }
        for (k, s) in &now {
            if old.get(k) != Some(s) {
                starts.push((k.0 as u32, k.1 as u32));
            }
        }
        self.touching = now;
        {
            let mut all: Vec<(u32, u32)> = self.touching.keys().map(|k| (k.0 as u32, k.1 as u32)).collect();
            all.sort_unstable();
            self.touch_memo = Some((key.0, key.1, key.2, key.3, all));
            (starts, ends, stays)
        }
    }

    pub fn push_move(&mut self, idx: usize, new_o: [f32; 3], new_a: [f32; 3]) -> i32 {
        let old_o = getv(self, idx, "m_vecOrigin");
        let old_a = self.get_angles(idx);
        if old_o == new_o && old_a == new_a {
            return -1;
        }
        let parented = handle_idx(geti(self, idx, "moveparent")).is_some();
        let brush = self.brush_of(idx);
        let solid = geti(self, idx, "m_nSolidType") != 0 && geti(self, idx, "m_usSolidFlags") & (FSOLID_NOT_SOLID | FSOLID_TRIGGER) == 0;
        let cm = self.collision.clone();
        let np = self.players.len();
        let mut moved: Vec<(usize, [f32; 3], [f32; 3])> = Vec::new();
        if let (Some(m), true, false, Some(cm)) = (brush, solid, parented, cm.as_ref()) {
            let rotating = old_a != new_a;
            for slot in 0..np {
                let pi = slot + 1;
                let Some(p) = self.players[slot].as_ref() else { continue };
                if p.mv.dead || self.world.ents[pi].is_none() || geti(self, pi, "m_lifeState") != 0 {
                    continue;
                }
                if matches!(p.mv.movetype, MOVETYPE_NOCLIP | MOVETYPE_OBSERVER) {
                    continue;
                }
                let po = p.mv.origin;
                let (mn, mx) = self.player_hull(pi);
                let on_ground = p.mv.flags & movement::FL_ONGROUND != 0;
                let riding = on_ground && {
                    let r = trace_brush_rotated(cm, m, old_o, old_a, po, [po[0], po[1], po[2] - 2.0], mn, mx, -1);
                    r.fraction < 1.0 || r.startsolid || brush_box_overlap(cm, m, old_o, old_a, [po[0], po[1], po[2] - 2.0], mn, mx)
                };
                let overlap = !riding && brush_box_overlap(cm, m, new_o, new_a, po, mn, mx);
                if !riding && !overlap {
                    continue;
                }
                let np_ = if rotating {
                    let l = world_to_local(po, old_o, old_a);
                    let w = local_to_world(l, new_o, new_a);
                    if overlap {
                        let d = sub(w, po);
                        add(po, [d[0], d[1], d[2].max(0.0)])
                    } else {
                        w
                    }
                } else {
                    add(po, sub(new_o, old_o))
                };
                moved.push((slot, po, np_));
            }
        }
        self.world.set(idx, "m_vecOrigin", Value::Vector(new_o));
        self.set_angles(idx, new_a);
        self.solid_cache = None;
        let mut blocked = -1i32;
        if let (Some(m), Some(cm)) = (brush, cm.as_ref()) {
            for (slot, _, np_) in &moved {
                let pi = slot + 1;
                let (mn, mx) = self.player_hull(pi);
                let in_mover = brush_box_overlap(cm, m, new_o, new_a, *np_, mn, mx);
                let in_world = cm.trace(*np_, *np_, mn, mx, bsp::MASK_PLAYERSOLID).startsolid;
                if in_mover || in_world {
                    blocked = pi as i32;
                    break;
                }
            }
        }
        if blocked >= 0 {
            self.world.set(idx, "m_vecOrigin", Value::Vector(old_o));
            self.set_angles(idx, old_a);
            return blocked;
        }
        for (slot, _, np_) in moved {
            if let Some(Some(p)) = self.players.get_mut(slot) {
                p.mv.origin = np_;
            }
            self.sync_player_props(slot);
        }
        if let Some(b) = self.phys_body(idx) {
            if let Some(p) = self.phys.as_mut() {
                p.world.set_kinematic_target(b, new_o, new_a);
                p.world.wake(b);
            }
        }
        self.touch_simtime(idx);
        -1
    }

    pub fn update_area_bits(&mut self) {
        let Some(mut ap) = self.areas.take() else { return };
        ap.reflood();
        let np = self.players.len();
        let cm = self.collision.clone();
        for slot in 0..np {
            let idx = slot + 1;
            if self.players[slot].is_none() || self.world.ents[idx].is_none() {
                continue;
            }
            let eye = self.viewer_eye(idx);
            let area = cm.as_ref().and_then(|c| c.leaf_at(eye)).map(|l| l.area as i32).unwrap_or(0);
            let bits = ap.area_bits(area);
            let mut pb = [0u8; 24];
            for (k, open) in ap.open.iter().enumerate().take(192) {
                let mut o = *open;
                if let Some((fade, _)) = ap.window.get(&(k as u16)) {
                    o = match ap.centers.get(&(k as u16)) {
                        Some(c) => {
                            let d = sub(*c, eye);
                            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() < *fade || *fade <= 0.0
                        }
                        None => true,
                    };
                }
                if o {
                    pb[k / 8] |= 1 << (k % 8);
                }
            }
            let key = (idx, self.world.ents[idx].as_ref().map(|e| e.serial).unwrap_or(0));
            if ap.last.get(&key) == Some(&(bits, pb)) {
                continue;
            }
            ap.last.insert(key, (bits, pb));
            let names = area_prop_names();
            for (i, b) in bits.iter().enumerate() {
                self.world.set(idx, &names.0[i], Value::Int(*b as i32));
            }
            for (i, b) in pb.iter().enumerate() {
                self.world.set(idx, &names.1[i], Value::Int(*b as i32));
            }
        }
        self.areas = Some(ap);
    }

    pub fn obs_target_of(&self, idx: usize) -> Option<usize> {
        handle_idx(geti(self, idx, "m_hObserverTarget")).filter(|&t| self.world.ents.get(t).map(|e| e.is_some()).unwrap_or(false))
    }

    pub fn viewer_eye(&self, idx: usize) -> [f32; 3] {
        let o = getv(self, idx, "m_vecOrigin");
        let mode = geti(self, idx, "m_iObserverMode");
        if matches!(mode, OBS_MODE_IN_EYE | OBS_MODE_CHASE) {
            if let Some(t) = self.obs_target_of(idx) {
                let (to, _) = if t <= self.players.len() { (getv(self, t, "m_vecOrigin"), [0.0; 3]) } else { self.world_transform(t) };
                let vz = if t <= self.players.len() { getf(self, t, "m_vecViewOffset[2]") } else { 0.0 };
                return [to[0], to[1], to[2] + vz];
            }
        }
        if mode != OBS_MODE_NONE {
            return [o[0], o[1], o[2] + getf(self, idx, "m_vecViewOffset[2]")];
        }
        let vz = getf(self, idx, "m_vecViewOffset[2]");
        let o = crate::vehicle::abs_origin(&self.world, idx);
        [o[0], o[1], o[2] + if vz > 0.0 { vz } else { 64.0 }]
    }

    pub fn valid_obs_target(&self, _me: usize, t: usize) -> bool {
        if self.world.ents.get(t).map(|e| e.is_none()).unwrap_or(true) {
            return false;
        }
        let np = self.players.len();
        if t >= 1 && t <= np && self.players[t - 1].is_none() {
            return false;
        }
        true
    }

    pub fn find_obs_target(&self, me: usize, reverse: bool) -> Option<usize> {
        let np = self.players.len();
        if np == 0 {
            return None;
        }
        let base = self.obs_target_of(me).unwrap_or(me) as i64;
        let step: i64 = if reverse { -1 } else { 1 };
        let wrap = |i: i64| -> i64 {
            if i > np as i64 {
                1
            } else if i < 1 {
                np as i64
            } else {
                i
            }
        };
        let start = wrap(base + step);
        let mut i = start;
        loop {
            if self.valid_obs_target(me, i as usize) {
                return Some(i as usize);
            }
            i = wrap(i + step);
            if i == start {
                return None;
            }
        }
    }

    pub fn copy_in_eye_flags(&mut self, idx: usize, t: usize) {
        if t == 0 || t > self.players.len() {
            return;
        }
        let mask = movement::FL_ONGROUND | movement::FL_DUCKING | 16;
        let tf = geti(self, t, "m_fFlags") & mask;
        let fl = (geti(self, idx, "m_fFlags") & !mask) | tf;
        self.world.set(idx, "m_fFlags", Value::Int(fl));
        if let Some(Some(p)) = self.players.get_mut(idx - 1) {
            p.mv.flags = (p.mv.flags & !mask) | tf;
        }
    }

    pub fn set_obs_target(&mut self, idx: usize, t: Option<usize>) {
        let h = match t {
            Some(t) if self.world.ents.get(t).map(|e| e.is_some()).unwrap_or(false) => self.handle(t) as i32,
            _ => EHANDLE_INVALID as i32,
        };
        self.world.set(idx, "m_hObserverTarget", Value::Int(h));
        let mode = geti(self, idx, "m_iObserverMode");
        if let Some(t) = t {
            if matches!(mode, OBS_MODE_IN_EYE | OBS_MODE_CHASE) {
                let (to, _) = if t <= self.players.len() { (getv(self, t, "m_vecOrigin"), [0.0; 3]) } else { self.world_transform(t) };
                if let Some(Some(p)) = self.players.get_mut(idx - 1) {
                    p.mv.origin = to;
                }
                self.world.set(idx, "m_vecOrigin", Value::Vector(to));
            }
        }
    }

    pub fn set_obs_mode(&mut self, idx: usize, mode: i32) {
        let slot = idx - 1;
        if self.players.get(slot).map(|p| p.is_none()).unwrap_or(true) {
            return;
        }
        let mode = mode.clamp(0, 7);
        let was = geti(self, idx, "m_iObserverMode");
        if mode == OBS_MODE_NONE {
            self.world.set(idx, "m_iObserverMode", Value::Int(0));
            let sf = geti(self, idx, "m_usSolidFlags");
            self.world.set(idx, "m_usSolidFlags", Value::Int(sf & !FSOLID_NOT_SOLID));
            if was != OBS_MODE_NONE {
                self.world.set(idx, "m_hObserverTarget", Value::Int(EHANDLE_INVALID as i32));
                if geti(self, idx, "m_lifeState") == 0 {
                    let fx = geti(self, idx, "m_fEffects");
                    self.world.set(idx, "m_fEffects", Value::Int(fx & !EF_NODRAW));
                    self.world.set(idx, "m_takedamage", Value::Int(2));
                    self.world.set(idx, "m_iHideHUD", Value::Int(0));
                    self.world.set(idx, "movetype", Value::Int(movement::MOVETYPE_WALK));
                    if let Some(Some(p)) = self.players.get_mut(slot) {
                        p.mv.movetype = movement::MOVETYPE_WALK;
                    }
                }
            }
            return;
        }
        if was == OBS_MODE_NONE {
            let o = getv(self, idx, "m_vecOrigin");
            let vz = getf(self, idx, "m_vecViewOffset[2]");
            if let Some(Some(p)) = self.players.get_mut(slot) {
                p.mv.origin = [o[0], o[1], o[2] + vz];
                p.mv.velocity = [0.0; 3];
                p.mv.flags &= !(movement::FL_ONGROUND | movement::FL_DUCKING | movement::FL_ANIMDUCKING);
                p.mv.ducking = false;
                p.mv.ground_entity = -1;
                p.mv.view_z = 0.0;
            }
            self.world.set(idx, "m_vecViewOffset[2]", Value::Float(0.0));
            self.world.set(idx, "m_bDucked", Value::Int(0));
            let fx = geti(self, idx, "m_fEffects");
            self.world.set(idx, "m_fEffects", Value::Int(fx | EF_NODRAW));
            let sf = geti(self, idx, "m_usSolidFlags");
            self.world.set(idx, "m_usSolidFlags", Value::Int(sf | FSOLID_NOT_SOLID));
            self.world.set(idx, "m_takedamage", Value::Int(0));
            self.world.set(idx, "m_iHideHUD", Value::Int(8));
        }
        self.world.set(idx, "m_iObserverMode", Value::Int(mode));
        let mt = MOVETYPE_OBSERVER;
        if mode != OBS_MODE_IN_EYE && mode != OBS_MODE_CHASE {
            self.world.set(idx, "m_vecViewOffset[2]", Value::Float(0.0));
        }
        if let Some(Some(p)) = self.players.get_mut(slot) {
            p.mv.movetype = mt;
            if mode != OBS_MODE_IN_EYE && mode != OBS_MODE_CHASE {
                p.mv.view_z = 0.0;
            }
        }
        self.world.set(idx, "movetype", Value::Int(mt));
        let t = self.obs_target_of(idx);
        if matches!(mode, OBS_MODE_IN_EYE | OBS_MODE_CHASE) {
            let t = t.filter(|&t| t == 0 || self.valid_obs_target(idx, t)).or_else(|| self.find_obs_target(idx, false));
            self.set_obs_target(idx, t);
        } else if mode == OBS_MODE_FIXED && t.is_none() {
            let t = self.find_obs_target(idx, false);
            self.set_obs_target(idx, t);
        }
    }

    pub fn observer_think(&mut self) {
        let np = self.players.len();
        for slot in 0..np {
            let idx = slot + 1;
            if self.players[slot].is_none() || self.world.ents[idx].is_none() {
                continue;
            }
            let mode = geti(self, idx, "m_iObserverMode");
            if !matches!(mode, OBS_MODE_IN_EYE | OBS_MODE_CHASE) {
                continue;
            }
            let cur = self.obs_target_of(idx);
            let ok = cur.map(|t| t == 0 || self.valid_obs_target(idx, t)).unwrap_or(false);
            if !ok {
                match self.find_obs_target(idx, false) {
                    Some(t) => self.set_obs_target(idx, Some(t)),
                    None => {
                        if cur.is_some() {
                            self.set_obs_target(idx, None);
                        }
                        self.set_obs_mode(idx, OBS_MODE_ROAMING);
                    }
                }
                continue;
            }
            let t = cur.unwrap();
            let (to, ta) = if t <= np { (getv(self, t, "m_vecOrigin"), getv(self, t, "m_angRotation")) } else { self.world_transform(t) };
            let tv = if t <= np {
                [getf(self, t, "m_vecVelocity[0]"), getf(self, t, "m_vecVelocity[1]"), getf(self, t, "m_vecVelocity[2]")]
            } else {
                [0.0; 3]
            };
            let _ = ta;
            if mode == OBS_MODE_IN_EYE && t <= np {
                let vz = getf(self, t, "m_vecViewOffset[2]");
                self.world.set(idx, "m_vecViewOffset[2]", Value::Float(vz));
                self.copy_in_eye_flags(idx, t);
            }
            if let Some(Some(p)) = self.players.get_mut(slot) {
                p.mv.origin = to;
                p.mv.velocity = tv;
            }
            self.world.set(idx, "m_vecOrigin", Value::Vector(to));
            self.touch_simtime(idx);
        }
    }

    pub fn observer_move(&mut self, slot: usize, cmd: &proto::usercmd::UserCmd, ft: f32, maxspeed_cvar: f32, friction: f32, specspeed: f32, specaccel: f32, specnoclip: bool) {
        let idx = slot + 1;
        let mode = geti(self, idx, "m_iObserverMode");
        let pressed = {
            let Some(Some(p)) = self.players.get_mut(slot) else { return };
            p.mv.tick_base += 1;
            let pr = cmd.buttons & !p.mv.old_buttons;
            p.mv.old_buttons = cmd.buttons;
            pr
        };
        let _ = pressed;
        if matches!(mode, OBS_MODE_IN_EYE | OBS_MODE_CHASE) {
            if let Some(t) = self.obs_target_of(idx) {
                let np = self.players.len();
                let (to, _) = if t <= np { (getv(self, t, "m_vecOrigin"), [0.0; 3]) } else { self.world_transform(t) };
                if let Some(Some(p)) = self.players.get_mut(slot) {
                    p.mv.origin = to;
                }
            }
            return;
        }
        if mode != OBS_MODE_ROAMING {
            return;
        }
        let cm = self.collision.clone();
        let Some(Some(p)) = self.players.get_mut(slot) else { return };
        let factor0 = specspeed;
        let maxspeed = maxspeed_cvar * factor0;
        let mut factor = factor0;
        let (mut fwd, mut right, _) = movement::angle_vectors(cmd.viewangles);
        if cmd.buttons & movement::IN_SPEED != 0 {
            factor /= 2.0;
        }
        let fmove = cmd.forwardmove * factor;
        let smove = cmd.sidemove * factor;
        let nf = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
        if nf > 0.0 {
            fwd = [fwd[0] / nf, fwd[1] / nf, fwd[2] / nf];
        }
        let nr = (right[0] * right[0] + right[1] * right[1] + right[2] * right[2]).sqrt();
        if nr > 0.0 {
            right = [right[0] / nr, right[1] / nr, right[2] / nr];
        }
        let mut wishvel = [fwd[0] * fmove + right[0] * smove, fwd[1] * fmove + right[1] * smove, fwd[2] * fmove + right[2] * smove];
        wishvel[2] += cmd.upmove * factor;
        let mut wishspeed = (wishvel[0] * wishvel[0] + wishvel[1] * wishvel[1] + wishvel[2] * wishvel[2]).sqrt();
        let wishdir = if wishspeed > 0.0 { [wishvel[0] / wishspeed, wishvel[1] / wishspeed, wishvel[2] / wishspeed] } else { [0.0; 3] };
        if wishspeed > maxspeed {
            let s = maxspeed / wishspeed;
            wishvel = [wishvel[0] * s, wishvel[1] * s, wishvel[2] * s];
            wishspeed = maxspeed;
        }
        let st = &mut p.mv;
        if specaccel > 0.0 {
            let current = st.velocity[0] * wishdir[0] + st.velocity[1] * wishdir[1] + st.velocity[2] * wishdir[2];
            let addspeed = wishspeed - current;
            if addspeed > 0.0 {
                let accelspeed = (specaccel * ft * wishspeed * st.surface_friction).min(addspeed);
                for k in 0..3 {
                    st.velocity[k] += accelspeed * wishdir[k];
                }
            }
            let spd = (st.velocity[0] * st.velocity[0] + st.velocity[1] * st.velocity[1] + st.velocity[2] * st.velocity[2]).sqrt();
            if spd < 1.0 {
                st.velocity = [0.0; 3];
                return;
            }
            let control = if spd < maxspeed / 4.0 { maxspeed / 4.0 } else { spd };
            let drop = control * friction * st.surface_friction * ft;
            let newspeed = ((spd - drop).max(0.0)) / spd;
            for k in 0..3 {
                st.velocity[k] *= newspeed;
            }
        } else {
            st.velocity = wishvel;
        }
        let dest = [st.origin[0] + ft * st.velocity[0], st.origin[1] + ft * st.velocity[1], st.origin[2] + ft * st.velocity[2]];
        if specnoclip {
            st.origin = dest;
        } else if let Some(cm) = cm.as_ref() {
            let r = cm.trace(st.origin, dest, [-16.0, -16.0, 0.0], [16.0, 16.0, 72.0], bsp::MASK_PLAYERSOLID);
            st.origin = r.endpos;
        }
        if specaccel < 0.0 {
            st.velocity = [0.0; 3];
        }
    }
}

impl Game {
    pub fn clear_base_velocity(&mut self) {
        for slot in 0..self.players.len() {
            let idx = slot + 1;
            if let Some(Some(p)) = self.players.get_mut(slot) {
                if p.mv.base_velocity != [0.0; 3] && !p.vel_impulse {
                    p.mv.base_velocity = [0.0; 3];
                    self.world.set(idx, "m_vecBaseVelocity", Value::Vector([0.0; 3]));
                }
            }
        }
    }
}

impl Server {
    pub fn run_touches(&mut self) {
        let (starts, ends, stays) = {
            let mut g = self.game.lock();
            g.compute_touch_events()
        };
        let Some(rt) = &self.lua else { return };
        if starts.is_empty() && ends.is_empty() && stays.is_empty() {
            return;
        }
        let Ok(f) = gmod::ienv(&rt.lua).get::<mlua::Function>("__lemni_touch") else { return };
        let flat = |v: &[(u32, u32)]| -> Option<mlua::Table> {
            let t = rt.lua.create_table_with_capacity(v.len() * 2, 0).ok()?;
            for (i, (a, b)) in v.iter().enumerate() {
                let _ = t.raw_set(i * 2 + 1, if *a == u32::MAX { -1 } else { *a as i64 });
                let _ = t.raw_set(i * 2 + 2, if *b == u32::MAX { -1 } else { *b as i64 });
            }
            Some(t)
        };
        let (Some(a), Some(b), Some(c)) = (flat(&starts), flat(&ends), flat(&stays)) else { return };
        if let Err(e) = f.call::<()>((a, b, c)) {
            rt.report_error(&e);
        }
    }
}

pub fn parse_kvlist(s: &str) -> bsp::Entity {
    let mut kv = Vec::new();
    let mut it = s.split('\u{1}');
    while let (Some(k), Some(v)) = (it.next(), it.next()) {
        kv.push((k.to_string(), v.to_string()));
    }
    bsp::Entity { kv }
}
