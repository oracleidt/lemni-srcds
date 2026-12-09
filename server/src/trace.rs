use crate::game::{Game, EHANDLE_INVALID, TABLE_MODELPRECACHE};
use gmod::engine::{TraceHit, TraceQuery};
use sendtable::Value;

pub const CONTENTS_SOLID: i32 = 0x1;
pub const CONTENTS_MONSTER: i32 = 0x2000000;
pub const CONTENTS_DEBRIS: i32 = 0x4000000;
pub const CONTENTS_MOVEABLE: i32 = 0x4000;
pub const CONTENTS_HITBOX: i32 = 0x40000000;
pub const SURF_SKY: i32 = 0x4;
pub const SURF_HITBOX: i32 = 0x8000;
pub const FSOLID_NOT_SOLID: i32 = 0x4;
pub const FSOLID_TRIGGER: i32 = 0x8;

pub fn is_npc_class(sc: &str) -> bool {
    sc == "CAI_BaseNPC" || sc.starts_with("CNPC_") || sc == "CSENT_AI" || sc == "CLuaNextBot" || sc == "NextBotCombatCharacter"
}

pub struct ClassIdx {
    origin: Option<usize>,
    mins: Option<usize>,
    maxs: Option<usize>,
    moveparent: Option<usize>,
    solid_type: Option<usize>,
    solid_flags: Option<usize>,
    ragdoll: bool,
    life_state: Option<usize>,
    movetype: Option<usize>,
    collision_group: Option<usize>,
    npc: bool,
}

fn bounds_index(g: &Game) -> &'static Vec<ClassIdx> {
    static BIDX: std::sync::OnceLock<Vec<ClassIdx>> = std::sync::OnceLock::new();
    BIDX.get_or_init(|| {
        g.world
            .reg
            .classes
            .iter()
            .map(|c| ClassIdx {
                origin: c.index.get("m_vecOrigin").copied(),
                mins: c.index.get("m_vecMins").copied(),
                maxs: c.index.get("m_vecMaxs").copied(),
                moveparent: c.index.get("moveparent").copied(),
                solid_type: c.index.get("m_nSolidType").copied(),
                solid_flags: c.index.get("m_usSolidFlags").copied(),
                ragdoll: c.name.contains("Ragdoll"),
                life_state: c.index.get("m_lifeState").copied(),
                movetype: c.index.get("movetype").copied(),
                collision_group: c.index.get("m_CollisionGroup").copied(),
                npc: is_npc_class(&c.name),
            })
            .collect()
    })
}

fn fi(e: &world::Ent, p: Option<usize>) -> i32 {
    match p.and_then(|p| e.values.get(p)) {
        Some(Value::Int(v)) => *v,
        Some(Value::Float(v)) => *v as i32,
        _ => 0,
    }
}

fn fv(e: &world::Ent, p: Option<usize>) -> [f32; 3] {
    match p.and_then(|p| e.values.get(p)) {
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

fn getv(g: &Game, idx: usize, n: &str) -> [f32; 3] {
    match g.world.get(idx, n) {
        Some(Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

fn rotated_aabb(mins: [f32; 3], maxs: [f32; 3], ang: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    if ang == [0.0; 3] {
        return (mins, maxs);
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for i in 0..8 {
        let c = [if i & 1 == 0 { mins[0] } else { maxs[0] }, if i & 2 == 0 { mins[1] } else { maxs[1] }, if i & 4 == 0 { mins[2] } else { maxs[2] }];
        let w = crate::game::local_to_world(c, [0.0; 3], ang);
        for k in 0..3 {
            lo[k] = lo[k].min(w[k]);
            hi[k] = hi[k].max(w[k]);
        }
    }
    (lo, hi)
}

pub fn sweep_box_obb(start: [f32; 3], end: [f32; 3], hmin: [f32; 3], hmax: [f32; 3], origin: [f32; 3], ax: [[f32; 3]; 3], bmin: [f32; 3], bmax: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let ha = [(hmax[0] - hmin[0]) * 0.5, (hmax[1] - hmin[1]) * 0.5, (hmax[2] - hmin[2]) * 0.5];
    let ca = [start[0] + (hmax[0] + hmin[0]) * 0.5, start[1] + (hmax[1] + hmin[1]) * 0.5, start[2] + (hmax[2] + hmin[2]) * 0.5];
    let hb = [(bmax[0] - bmin[0]) * 0.5, (bmax[1] - bmin[1]) * 0.5, (bmax[2] - bmin[2]) * 0.5];
    let lc = [(bmax[0] + bmin[0]) * 0.5, (bmax[1] + bmin[1]) * 0.5, (bmax[2] + bmin[2]) * 0.5];
    let cb = [origin[0] + ax[0][0] * lc[0] + ax[1][0] * lc[1] + ax[2][0] * lc[2], origin[1] + ax[0][1] * lc[0] + ax[1][1] * lc[1] + ax[2][1] * lc[2], origin[2] + ax[0][2] * lc[0] + ax[1][2] * lc[1] + ax[2][2] * lc[2]];
    let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let world = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut axes: Vec<[f32; 3]> = Vec::with_capacity(15);
    axes.extend_from_slice(&world);
    axes.extend_from_slice(&ax);
    for w in world {
        for o in ax {
            let c = cross(w, o);
            let l = dot(c, c).sqrt();
            if l > 1e-4 {
                axes.push([c[0] / l, c[1] / l, c[2] / l]);
            }
        }
    }
    let rel = [ca[0] - cb[0], ca[1] - cb[1], ca[2] - cb[2]];
    let mut enter = f32::MIN;
    let mut exit = f32::MAX;
    let mut normal = [0.0f32; 3];
    let mut inside = true;
    for l in axes {
        let ra = l[0].abs() * ha[0] + l[1].abs() * ha[1] + l[2].abs() * ha[2];
        let rb = dot(l, ax[0]).abs() * hb[0] + dot(l, ax[1]).abs() * hb[1] + dot(l, ax[2]).abs() * hb[2];
        let r = ra + rb;
        let s0 = dot(l, rel);
        let v = dot(l, d);
        if s0.abs() >= r {
            inside = false;
        }
        if v.abs() < 1e-9 {
            if s0.abs() >= r {
                return None;
            }
            continue;
        }
        let (mut t1, mut t2) = ((-r - s0) / v, (r - s0) / v);
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        if t1 > enter {
            enter = t1;
            let sg = if v > 0.0 { -1.0 } else { 1.0 };
            normal = [l[0] * sg, l[1] * sg, l[2] * sg];
        }
        exit = exit.min(t2);
        if enter > exit {
            return None;
        }
    }
    if inside {
        return Some((0.0, [0.0; 3], true));
    }
    if enter < 0.0 || enter > 1.0 || exit < 0.0 {
        return None;
    }
    let len = dot(d, d).sqrt();
    let eps = if len > 0.0 { 0.03125 / len } else { 0.0 };
    Some(((enter - eps).max(0.0), normal, false))
}

#[inline]
fn seg_overlaps(start: [f32; 3], end: [f32; 3], bmin: [f32; 3], bmax: [f32; 3]) -> Option<f32> {
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    for k in 0..3 {
        let d = end[k] - start[k];
        if d.abs() < 1e-7 {
            if start[k] < bmin[k] || start[k] > bmax[k] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let mut a = (bmin[k] - start[k]) * inv;
        let mut b = (bmax[k] - start[k]) * inv;
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        t0 = t0.max(a);
        t1 = t1.min(b);
        if t0 > t1 + 1e-4 {
            return None;
        }
    }
    Some(t0)
}

pub fn ray_box(start: [f32; 3], end: [f32; 3], bmin: [f32; 3], bmax: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
    let inside = (0..3).all(|k| start[k] > bmin[k] && start[k] < bmax[k]);
    if inside {
        return Some((0.0, [0.0; 3], true));
    }
    let mut tmin = 0.0f32;
    let mut tmax = 1.0f32;
    let mut normal = [0.0f32; 3];
    for k in 0..3 {
        let d = end[k] - start[k];
        if d.abs() < 1e-9 {
            if start[k] < bmin[k] || start[k] > bmax[k] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let (mut t1, mut t2) = ((bmin[k] - start[k]) * inv, (bmax[k] - start[k]) * inv);
        let mut n = -1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            n = 1.0;
        }
        if t1 > tmin {
            tmin = t1;
            normal = [0.0; 3];
            normal[k] = n;
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }
    if normal == [0.0; 3] {
        return None;
    }
    let len = ((end[0] - start[0]).powi(2) + (end[1] - start[1]).powi(2) + (end[2] - start[2]).powi(2)).sqrt();
    let eps = if len > 0.0 { 0.03125 / len } else { 0.0 };
    Some(((tmin - eps).max(0.0), normal, false))
}

fn hitbox_studio(g: &Game, idx: usize) -> Option<(std::sync::Arc<mdl::studio::Studio>, usize)> {
    if g.is_ragdoll(idx) {
        return None;
    }
    if !g.is_player_index(idx) && geti(g, idx, "m_nSolidType") == 6 {
        return None;
    }
    let st = g.studio_for(idx)?;
    let set = geti(g, idx, "m_nHitboxSet").max(0) as usize;
    if st.root().hitbox_sets.get(set).map(|s| s.boxes.is_empty()).unwrap_or(true) {
        return None;
    }
    Some((st, set))
}

fn test_hitboxes(g: &Game, idx: usize, st: &mdl::studio::Studio, set: usize, q: &TraceQuery) -> Option<mdl::studio::StudioTrace> {
    let bones = g.setup_bones(idx)?;
    let ext = [(q.maxs[0] - q.mins[0]) * 0.5, (q.maxs[1] - q.mins[1]) * 0.5, (q.maxs[2] - q.mins[2]) * 0.5];
    let off = [(q.mins[0] + q.maxs[0]) * 0.5, (q.mins[1] + q.maxs[1]) * 0.5, (q.mins[2] + q.maxs[2]) * 0.5];
    let start = [q.start[0] + off[0], q.start[1] + off[1], q.start[2] + off[2]];
    let delta = [q.end[0] - q.start[0], q.end[1] - q.start[1], q.end[2] - q.start[2]];
    let is_ray = ext[0] * ext[0] + ext[1] * ext[1] + ext[2] * ext[2] < 1e-6;
    let (origin, _) = g.anim_origin_angles(idx);
    mdl::studio::trace_to_studio(st, set, &bones, start, delta, ext, is_ray, q.mask, origin, g.anim_model_scale(idx))
}

fn trace_candidates(g: &Game, bidx: &[ClassIdx]) -> std::sync::Arc<Vec<(u32, u32, f32)>> {
    let nplayers = g.players.len();
    let hi = g.world.edict_high.max(nplayers + 1).min(g.world.high_water);
    let mut c = g.tcache.lock();
    if c.0 == g.world.trace_gen && c.1 == hi && c.2 == nplayers {
        return c.3.clone();
    }
    let mut out = Vec::with_capacity(512);
    for idx in 1..hi {
        let Some(e) = g.world.ents[idx].as_ref() else { continue };
        if e.dontsend {
            continue;
        }
        let mut pre = (u32::MAX, -1.0f32);
        if idx > nplayers && bidx.get(e.class).is_some_and(|ci| ci.solid_type.is_none() || ci.origin.is_none()) {
            continue;
        }
        if idx > nplayers && bidx.get(e.class).is_some_and(|ci| fi(e, ci.collision_group) == COLLISION_GROUP_VEHICLE_CLIP) {
            continue;
        }
        if idx > nplayers {
            if let Some(ci) = bidx.get(e.class) {
                if let (Some(po), Some(pmn), Some(pmx)) = (ci.origin, ci.mins, ci.maxs) {
                    let parented = ci.moveparent.and_then(|i| e.values.get(i)).map(|v| matches!(v, Value::Int(h) if *h != 0 && (*h as i64 & EHANDLE_INVALID) != EHANDLE_INVALID)).unwrap_or(false);
                    if parented {
                        continue;
                    }
                    let st = ci.solid_type.and_then(|i| e.values.get(i)).map(|v| matches!(v, Value::Int(0))).unwrap_or(false);
                    let sf = ci.solid_flags.and_then(|i| e.values.get(i)).map(|v| matches!(v, Value::Int(f) if *f & (FSOLID_NOT_SOLID | FSOLID_TRIGGER) != 0)).unwrap_or(false);
                    if st || sf {
                        continue;
                    }
                    if !ci.ragdoll {
                        if let (Some(Value::Vector(mn)), Some(Value::Vector(mx))) = (e.values.get(pmn), e.values.get(pmx)) {
                            if mn != mx {
                                let mut r = 0.0f32;
                                for k in 0..3 {
                                    r = r.max(mn[k].abs()).max(mx[k].abs());
                                }
                                pre = (po as u32, r * 1.7321 + 2.0);
                            }
                        }
                        if pre.1 < 0.0 {
                            if let (Some(Value::Vector(o)), Some(body), Some(p)) = (e.values.get(po), g.phys_body(idx), g.phys.as_ref()) {
                                if let Some((mut amn, mut amx)) = p.world.get_aabb(body) {
                                    if p.world.is_sphere_body(body) {
                                        if let Some(h) = g.phys_model_trace_hull(idx, body) {
                                            for k in 0..3 {
                                                amn[k] = amn[k].min(h.mins[k]);
                                                amx[k] = amx[k].max(h.maxs[k]);
                                            }
                                        }
                                    }
                                    let mut r2 = 0.0f32;
                                    for corner in 0..8 {
                                        let c = [if corner & 1 == 0 { amn[0] } else { amx[0] }, if corner & 2 == 0 { amn[1] } else { amx[1] }, if corner & 4 == 0 { amn[2] } else { amx[2] }];
                                        let d = (c[0] - o[0]).powi(2) + (c[1] - o[1]).powi(2) + (c[2] - o[2]).powi(2);
                                        r2 = r2.max(d);
                                    }
                                    pre = (po as u32, r2.sqrt() + 4.0);
                                }
                            }
                        }
                    }
                }
            }
        }
        let brush_slot = if idx > nplayers {
            g.world
                .model_index(idx)
                .filter(|mi| *mi > 0)
                .and_then(|mi| g.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(mi as usize)).and_then(|e| e.string.strip_prefix('*').and_then(|n| n.parse::<u32>().ok())))
                .map(|n| n + 1)
                .unwrap_or(0)
        } else {
            0
        };
        let _ = pre.0;
        out.push((idx as u32, brush_slot, pre.1));
    }
    let a = std::sync::Arc::new(out);
    *c = (g.world.trace_gen, hi, nplayers, a.clone());
    a
}


const PLAYER_REJECT_RADIUS: f32 = 400.0;

const GRID_CELL: f32 = 256.0;
const GRID_MARGIN: f32 = 48.0;
const GRID_LARGE: f32 = 4096.0;
const COLLISION_GROUP_VEHICLE_CLIP: i32 = 12;
const GRID_MAX_AXIS: f32 = 512.0;

pub struct TraceGrid {
    minx: f32,
    miny: f32,
    cell: f32,
    nx: i32,
    ny: i32,
    cells: Vec<Vec<(u32, u32, f32)>>,
    large: Vec<(u32, u32, f32)>,
}

impl TraceGrid {
    fn build(g: &Game, cands: &[(u32, u32, f32)]) -> TraceGrid {
        let pos = &g.world.pos;
        let mut large = Vec::new();
        let mut items: Vec<((u32, u32, f32), [f32; 4])> = Vec::new();
        let (mut lox, mut loy, mut hix, mut hiy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let brush_r = |idx: usize| -> Option<f32> {
            let mi = g.world.model_index(idx)?;
            if mi <= 0 {
                return None;
            }
            let name = g.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(mi as usize)).map(|e| e.string.clone())?;
            let n: usize = name.strip_prefix('*')?.parse().ok()?;
            let m = g.collision.as_ref()?.models.get(n)?;
            let mut r = 0.0f32;
            for k in 0..3 {
                r = r.max(m.mins[k].abs()).max(m.maxs[k].abs());
            }
            Some(r * 1.7321 + 8.0)
        };
        for &c0 in cands.iter().filter(|c| c.0 as usize > g.world.np_split) {
            let idx = c0.0 as usize;
            let c = if c0.2 < 0.0 { brush_r(idx).map(|r| (c0.0, c0.1, r)).unwrap_or(c0) } else { c0 };
            let o = match pos.get(idx) {
                Some(o) if c.2 >= 0.0 && c.2 < GRID_LARGE && o.iter().all(|v| v.is_finite()) => *o,
                _ => {
                    large.push(c);
                    continue;
                }
            };
            let r = c.2 + GRID_MARGIN;
            let b = [o[0] - r, o[1] - r, o[0] + r, o[1] + r];
            lox = lox.min(b[0]);
            loy = loy.min(b[1]);
            hix = hix.max(b[2]);
            hiy = hiy.max(b[3]);
            items.push((c, b));
        }
        if items.is_empty() {
            return TraceGrid { minx: 0.0, miny: 0.0, cell: GRID_CELL, nx: 0, ny: 0, cells: Vec::new(), large };
        }
        let mut cell = GRID_CELL;
        while ((hix - lox) / cell).max((hiy - loy) / cell) > GRID_MAX_AXIS {
            cell *= 2.0;
        }
        let nx = ((hix - lox) / cell).floor() as i32 + 1;
        let ny = ((hiy - loy) / cell).floor() as i32 + 1;
        let mut cells: Vec<Vec<(u32, u32, f32)>> = vec![Vec::new(); (nx * ny) as usize];
        for (c, b) in items {
            let x0 = ((b[0] - lox) / cell).floor() as i32;
            let y0 = ((b[1] - loy) / cell).floor() as i32;
            let x1 = (((b[2] - lox) / cell).floor() as i32).min(nx - 1);
            let y1 = (((b[3] - loy) / cell).floor() as i32).min(ny - 1);
            for y in y0.max(0)..=y1 {
                for x in x0.max(0)..=x1 {
                    cells[(y * nx + x) as usize].push(c);
                }
            }
        }
        TraceGrid { minx: lox, miny: loy, cell, nx, ny, cells, large }
    }

    fn collect(&self, a: [f32; 3], b: [f32; 3], out: &mut Vec<(u32, u32, f32)>, seen: &mut Vec<u32>, stamp: u32) {
        let mut push = |c: (u32, u32, f32), out: &mut Vec<(u32, u32, f32)>| {
            let i = c.0 as usize;
            if i < seen.len() && seen[i] != stamp {
                seen[i] = stamp;
                out.push(c);
            }
        };
        for &c in &self.large {
            push(c, out);
        }
        if self.nx == 0 {
            return;
        }
        let fx = (a[0] - self.minx) / self.cell;
        let fy = (a[1] - self.miny) / self.cell;
        let tx = (b[0] - self.minx) / self.cell;
        let ty = (b[1] - self.miny) / self.cell;
        let mut cx = fx.floor() as i32;
        let mut cy = fy.floor() as i32;
        let ex = tx.floor() as i32;
        let ey = ty.floor() as i32;
        let dx = tx - fx;
        let dy = ty - fy;
        let sx = if dx > 0.0 { 1 } else if dx < 0.0 { -1 } else { 0 };
        let sy = if dy > 0.0 { 1 } else if dy < 0.0 { -1 } else { 0 };
        let tdx = if sx != 0 { (1.0 / dx).abs() } else { f32::INFINITY };
        let tdy = if sy != 0 { (1.0 / dy).abs() } else { f32::INFINITY };
        let mut tmx = if sx > 0 { ((cx as f32 + 1.0) - fx) * tdx } else if sx < 0 { (fx - cx as f32) * tdx } else { f32::INFINITY };
        let mut tmy = if sy > 0 { ((cy as f32 + 1.0) - fy) * tdy } else if sy < 0 { (fy - cy as f32) * tdy } else { f32::INFINITY };
        let steps = (ex - cx).abs() + (ey - cy).abs() + 2;
        for _ in 0..steps.min(4096) {
            if cx >= 0 && cy >= 0 && cx < self.nx && cy < self.ny {
                for &c in &self.cells[(cy * self.nx + cx) as usize] {
                    push(c, out);
                }
            }
            if cx == ex && cy == ey {
                break;
            }
            if (cx < 0 && sx <= 0) || (cx >= self.nx && sx >= 0) || (cy < 0 && sy <= 0) || (cy >= self.ny && sy >= 0) {
                break;
            }
            if tmx < tmy {
                cx += sx;
                tmx += tdx;
            } else {
                cy += sy;
                tmy += tdy;
            }
        }
    }
}

thread_local! {
    static WORK: std::cell::RefCell<(Vec<(u32, u32, f32)>, Vec<u32>, u32)> = std::cell::RefCell::new((Vec::new(), Vec::new(), 0));
}

fn trace_grid(g: &Game, cands: &std::sync::Arc<Vec<(u32, u32, f32)>>) -> std::sync::Arc<TraceGrid> {
    let hi = g.world.edict_high.max(g.players.len() + 1).min(g.world.high_water);
    let mut c = g.tgrid.lock();
    if c.0 == g.world.np_gen && c.1 == hi {
        if let Some(gr) = &c.2 {
            return gr.clone();
        }
    }
    let gr = std::sync::Arc::new(TraceGrid::build(g, cands));
    *c = (g.world.np_gen, hi, Some(gr.clone()));
    gr
}

fn should_collide(a: i32, b: i32) -> bool {
    physics::trace_groups_collide(a, b)
}

fn tex_disp() -> std::sync::Arc<str> {
    static T: std::sync::OnceLock<std::sync::Arc<str>> = std::sync::OnceLock::new();
    T.get_or_init(|| std::sync::Arc::from("**displacement**")).clone()
}

fn tex_empty() -> std::sync::Arc<str> {
    static T: std::sync::OnceLock<std::sync::Arc<str>> = std::sync::OnceLock::new();
    T.get_or_init(|| std::sync::Arc::from("**empty**")).clone()
}

fn tex_studio() -> std::sync::Arc<str> {
    static T: std::sync::OnceLock<std::sync::Arc<str>> = std::sync::OnceLock::new();
    T.get_or_init(|| std::sync::Arc::from("**studio**")).clone()
}

pub fn trace(g: &Game, q: &TraceQuery) -> TraceHit {
    let mut best = TraceHit { fraction: 1.0, endpos: q.end, entity: -1, ..Default::default() };
    if !q.ignore_world {
        if let Some(cm) = &g.collision {
            let r = cm.trace_query(q.start, q.end, q.mins, q.maxs, q.mask);
            if r.fraction < 1.0 || r.startsolid {
                best.fraction = r.fraction;
                best.normal = r.normal;
                best.entity = 0;
                best.startsolid = r.startsolid;
                best.allsolid = r.allsolid;
                best.fraction_left_solid = r.fraction_left_solid;
                best.contents = r.contents;
                if let Some((flags, name)) = cm.surface(r.texinfo) {
                    best.surface_flags = *flags;
                    best.texture = name.clone();
                }
                best.surface_props = g.phys.as_ref().map(|p| p.world.texinfo_surface(r.texinfo) as i32).unwrap_or(0);
            }
        }
    }
    let point = q.mins == [0.0; 3] && q.maxs == [0.0; 3];
    if !q.ignore_world && !point && best.allsolid && best.entity == 0 && q.start != q.end && q.mask & (CONTENTS_SOLID | bsp::CONTENTS_WINDOW) != 0 {
        if let Some(d) = g.dispcol.as_ref() {
            if let Some(h) = crate::dispcol::with_mask(q.mask, || d.trace_max(q.start, q.end, q.mins, q.maxs, 1.0)) {
                if !h.startsolid && !h.studio && h.fraction < 1.0 {
                    best.normal = h.normal;
                }
            }
        }
    }
    if !q.ignore_world && q.mask & CONTENTS_SOLID != 0 && best.startsolid && point && !best.allsolid {
        if let Some(d) = g.dispcol.as_ref() {
            if let Some(h) = crate::dispcol::with_mask(q.mask, || d.trace_max(q.start, q.end, q.mins, q.maxs, 1.0)) {
                if h.allsolid {
                    best.allsolid = true;
                    best.fraction = 0.0;
                    best.normal = [0.0; 3];
                } else if h.startsolid {
                    if let Some(r) = crate::dispcol::with_mask(q.mask, || d.trace_max(q.end, q.start, q.mins, q.maxs, 1.0)) {
                        let c = 1.0 - r.fraction;
                        if !r.startsolid && c > best.fraction_left_solid {
                            best.fraction_left_solid = c;
                            if best.fraction <= c {
                                best.fraction = 1.0;
                                best.normal = [0.0; 3];
                                best.texture = Default::default();
                                best.surface_flags = 0;
                                best.contents = CONTENTS_SOLID;
                            }
                        }
                    }
                }
            }
        }
    }
    if !q.ignore_world && q.mask & (CONTENTS_SOLID | bsp::CONTENTS_WINDOW) != 0 && !best.startsolid {
        if let Some(d) = g.dispcol.as_ref() {
            if let Some(h) = crate::dispcol::with_mask(q.mask, || d.trace_max(q.start, q.end, q.mins, q.maxs, if best.startsolid { 1.0 } else { best.fraction })) {
                if h.startsolid || h.fraction < best.fraction {
                    if h.startsolid {
                        best.startsolid = true;
                        best.allsolid = best.allsolid || h.allsolid;
                    }
                    if h.fraction < best.fraction || h.allsolid || (h.startsolid && h.studio) {
                        best.fraction = h.fraction;
                        best.normal = h.normal;
                        best.entity = 0;
                        best.contents = h.contents;
                        best.surface_flags = 0;
                        best.texture = if h.studio { tex_studio() } else { tex_disp() };
                        best.surface_props = if h.texinfo >= 0 { g.phys.as_ref().map(|p| p.world.texinfo_surface(h.texinfo) as i32).unwrap_or(0) } else { 0 };
                    }
                }
            }
        }
    }
    if !q.world_only && best.fraction > 0.0 && !(best.startsolid && best.entity == 0) {
        let nplayers = g.players.len();
        let bidx = bounds_index(g);
        let mut tlo = [0.0f32; 3];
        let mut thi = [0.0f32; 3];
        let seg_len = ((q.end[0] - q.start[0]).powi(2) + (q.end[1] - q.start[1]).powi(2) + (q.end[2] - q.start[2]).powi(2)).sqrt();
        let reach = if best.startsolid || seg_len <= 0.0 { 1.0 } else { (best.fraction + 8.0 / seg_len).min(1.0) };
        for k in 0..3 {
            let e = q.start[k] + (q.end[k] - q.start[k]) * reach;
            tlo[k] = q.start[k].min(e) + q.mins[k] - 4.0;
            thi[k] = q.start[k].max(e) + q.maxs[k] + 4.0;
        }
        let cands = trace_candidates(g, bidx);
        let pos = &g.world.pos;
        let ext = q.mins[0].abs().max(q.mins[1].abs()).max(q.maxs[0].abs()).max(q.maxs[1].abs());
        let use_grid = ext + 4.0 <= GRID_MARGIN;
        let work_list: Vec<(u32, u32, f32)> = if use_grid {
            let split = cands.partition_point(|c| c.0 as usize <= g.world.np_split);
            let grid = trace_grid(g, &cands);
            let seg_end = [q.start[0] + (q.end[0] - q.start[0]) * reach, q.start[1] + (q.end[1] - q.start[1]) * reach, q.start[2] + (q.end[2] - q.start[2]) * reach];
            WORK.with(|w| {
                let mut w = w.borrow_mut();
                let (ref mut buf, ref mut seen, ref mut stamp) = *w;
                buf.clear();
                if seen.len() < g.world.ents.len() {
                    seen.resize(g.world.ents.len(), 0);
                }
                *stamp = stamp.wrapping_add(1);
                if *stamp == 0 {
                    seen.iter_mut().for_each(|v| *v = 0);
                    *stamp = 1;
                }
                buf.extend_from_slice(&cands[..split]);
                grid.collect(q.start, seg_end, buf, seen, *stamp);
                std::mem::take(buf)
            })
        } else {
            Vec::new()
        };
        let list: &[(u32, u32, f32)] = if use_grid { &work_list } else { &cands[..] };
        for &(cidx, coi, cr) in list.iter() {
            let idx = cidx as usize;
            if q.filter.contains(&(idx as u32)) {
                continue;
            }
            let Some(e) = g.world.ents[idx].as_ref() else { continue };
            if idx <= nplayers && g.world.pos_flags_of(idx) & 3 == 1 {
                if let Some(o) = pos.get(idx) {
                    let r = match g.players.get(idx - 1).and_then(|p| p.as_ref()) {
                        Some(p) => {
                            let h = p.mv.hulls;
                            let mut m = 0.0f32;
                            for k in 0..3 {
                                m = m.max(h[0][k].abs()).max(h[1][k].abs()).max(h[2][k].abs()).max(h[3][k].abs());
                            }
                            m * 1.7321 + 8.0
                        }
                        None => PLAYER_REJECT_RADIUS,
                    };
                    if o[0] + r < tlo[0] || o[0] - r > thi[0] || o[1] + r < tlo[1] || o[1] - r > thi[1] || o[2] + r < tlo[2] || o[2] - r > thi[2] {
                        continue;
                    }
                }
            }
            if cr >= 0.0 {
                let _ = coi;
                if let Some(o) = pos.get(idx) {
                    if o[0] + cr < tlo[0] || o[0] - cr > thi[0] || o[1] + cr < tlo[1] || o[1] - cr > thi[1] || o[2] + cr < tlo[2] || o[2] - cr > thi[2] {
                        continue;
                    }
                    let bmin = [o[0] - cr - q.maxs[0] - 4.0, o[1] - cr - q.maxs[1] - 4.0, o[2] - cr - q.maxs[2] - 4.0];
                    let bmax = [o[0] + cr - q.mins[0] + 4.0, o[1] + cr - q.mins[1] + 4.0, o[2] + cr - q.mins[2] + 4.0];
                    match seg_overlaps(q.start, q.end, bmin, bmax) {
                        None => continue,
                        Some(t0) if t0 > best.fraction + 1e-3 && !best.startsolid => continue,
                        _ => {}
                    }
                }
            }
            if e.dontsend {
                continue;
            }
            if let Some(ci) = bidx.get(e.class) {
                if let (Some(po), Some(pmn), Some(pmx)) = (ci.origin, ci.mins, ci.maxs) {
                    let parented = ci.moveparent.and_then(|i| e.values.get(i)).map(|v| matches!(v, Value::Int(h) if *h != 0 && (*h as i64 & EHANDLE_INVALID) != EHANDLE_INVALID)).unwrap_or(false);
                    if parented && idx > nplayers {
                        continue;
                    }
                    if idx > nplayers {
                        let st = ci.solid_type.and_then(|i| e.values.get(i)).map(|v| matches!(v, Value::Int(0))).unwrap_or(false);
                        let sf = ci.solid_flags.and_then(|i| e.values.get(i)).map(|v| matches!(v, Value::Int(f) if *f & (FSOLID_NOT_SOLID | FSOLID_TRIGGER) != 0)).unwrap_or(false);
                        if st || sf {
                            continue;
                        }
                    }
                    if !parented && !ci.ragdoll {
                        if let (Some(Value::Vector(o)), Some(Value::Vector(mn)), Some(Value::Vector(mx))) = (e.values.get(po), e.values.get(pmn), e.values.get(pmx)) {
                            if mn != mx || idx <= nplayers {
                                let mut r = if idx <= nplayers { 96.0f32 } else { 0.0 };
                                for k in 0..3 {
                                    r = r.max(mn[k].abs()).max(mx[k].abs());
                                }
                                r = r * 1.7321 + 2.0;
                                if o[0] + r < tlo[0] || o[0] - r > thi[0] || o[1] + r < tlo[1] || o[1] - r > thi[1] || o[2] + r < tlo[2] || o[2] - r > thi[2] {
                                    continue;
                                }
                                let bmin = [o[0] - r - q.maxs[0] - 4.0, o[1] - r - q.maxs[1] - 4.0, o[2] - r - q.maxs[2] - 4.0];
                                let bmax = [o[0] + r - q.mins[0] + 4.0, o[1] + r - q.mins[1] + 4.0, o[2] + r - q.mins[2] + 4.0];
                                match seg_overlaps(q.start, q.end, bmin, bmax) {
                                    None => continue,
                                    Some(t0) if t0 > best.fraction + 1e-3 && !best.startsolid => continue,
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
            if q.filter.contains(&(idx as u32)) {
                continue;
            }
            let cix = &bidx[e.class];
            let egroup = fi(e, cix.collision_group) as i32;
            if !should_collide(q.collision_group.max(0), egroup) {
                continue;
            }
            if egroup == 1 && q.mask & CONTENTS_DEBRIS == 0 {
                continue;
            }
            if !(coi > 0 && matches!(fi(e, cix.solid_type), 1 | 6)) && q.mask & CONTENTS_MONSTER == 0 {
                continue;
            }
            if q.mask & CONTENTS_MOVEABLE == 0 && fi(e, cix.movetype) == 7 {
                continue;
            }
            let is_player = idx <= nplayers;
            if is_player {
                if g.players[idx - 1].is_none() || fi(e, cix.life_state) != 0 {
                    continue;
                }
                if matches!(fi(e, cix.movetype), 8 | 10) && crate::vehicle::parent_of(&g.world, idx).is_none() {
                    continue;
                }
            } else {
                let mp = fi(e, cix.moveparent);
                if mp != 0 && (mp as i64 & EHANDLE_INVALID) != EHANDLE_INVALID {
                    continue;
                }
                if fi(e, cix.solid_type) == 0 {
                    continue;
                }
                let sf = fi(e, cix.solid_flags);
                if sf & (FSOLID_NOT_SOLID | FSOLID_TRIGGER) != 0 {
                    continue;
                }
            }
            let npc = !is_player && cix.npc;
            let contents = if is_player || npc { CONTENTS_MONSTER } else if fi(e, cix.collision_group) == 1 { CONTENTS_DEBRIS | CONTENTS_SOLID } else { CONTENTS_SOLID };
            if q.mask & contents == 0 {
                continue;
            }
            let origin = if is_player { crate::vehicle::abs_origin(&g.world, idx) } else if idx < world::MAX_EDICTS { g.world.pos[idx] } else { fv(e, cix.origin) };
            let mi = g.world.model_index(idx).unwrap_or(0);
            let brush = if !is_player && mi > 0 && coi > 0 { Some((coi - 1) as usize) } else { None };
            let line = q.mins == [0.0; 3] && q.maxs == [0.0; 3];
            let mut physics_bone = 0;
            let mut studio: Option<mdl::studio::StudioTrace> = None;
            let mut hbhit: Option<crate::hitbox::HitboxHit> = None;
            let hb_mode = npc && line && q.mask & CONTENTS_HITBOX != 0 && brush.is_none();
            let hit = if hb_mode {
                let (a, b) = (fv(e, cix.mins), fv(e, cix.maxs));
                let pad = 48.0;
                let bmin = [a[0] + origin[0] - pad, a[1] + origin[1] - pad, a[2] + origin[2] - pad];
                let bmax = [b[0] + origin[0] + pad, b[1] + origin[1] + pad, b[2] + origin[2] + pad];
                if ray_box(q.start, q.end, bmin, bmax).is_none() {
                    continue;
                }
                match g.hitbox_trace(idx, q.start, q.end) {
                    Some(h) => {
                        hbhit = Some(h);
                        Some((h.fraction, h.normal, false))
                    }
                    None => {
                        if g.bone_matrices(idx).is_some() {
                            None
                        } else {
                            let (mut mins, mut maxs) = (a, b);
                            for k in 0..3 {
                                mins[k] += origin[k];
                                maxs[k] += origin[k];
                            }
                            ray_box(q.start, q.end, mins, maxs)
                        }
                    }
                }
            } else if !is_player && line && g.is_ragdoll(idx) {
                let o = fv(e, cix.origin);
                let (a, b) = (fv(e, cix.mins), fv(e, cix.maxs));
                let bmin = [a[0] + o[0] - 1.0, a[1] + o[1] - 1.0, a[2] + o[2] - 1.0];
                let bmax = [b[0] + o[0] + 1.0, b[1] + o[1] + 1.0, b[2] + o[2] + 1.0];
                if ray_box(q.start, q.end, bmin, bmax).is_none() {
                    continue;
                }
                match g.ragdoll_trace(idx, q.start, q.end) {
                    Some((f, n, el)) => {
                        physics_bone = el as i32;
                        Some((f, n, false))
                    }
                    None => None,
                }
            } else if let (Some(n), Some(cm)) = (brush, g.collision.as_ref()) {
                let ang = g.get_angles(idx);
                if let Some(m) = cm.models.get(n) {
                    let (mut a, mut b) = rotated_aabb(m.mins, m.maxs, ang);
                    for k in 0..3 {
                        a[k] += origin[k] - q.maxs[k] - 1.0;
                        b[k] += origin[k] - q.mins[k] + 1.0;
                    }
                    if ray_box(q.start, q.end, a, b).is_none() {
                        continue;
                    }
                }
                let r = movement::trace_rotated_brush(cm, n, origin, ang, q.start, q.end, q.mins, q.maxs, q.mask | CONTENTS_SOLID);
                let mut f = r.fraction;
                if !r.startsolid && f < 1.0 && fi(e, cix.solid_type) == 6 && (q.mins != [0.0; 3] || q.maxs != [0.0; 3]) {
                    let dv = [q.end[0] - q.start[0], q.end[1] - q.start[1], q.end[2] - q.start[2]];
                    let c = (dv[0] * r.normal[0] + dv[1] * r.normal[1] + dv[2] * r.normal[2]).abs();
                    if c > 1e-6 {
                        f += 0.5 / c;
                    }
                }
                if f < 1.0 || r.startsolid {
                    Some((f, r.normal, r.startsolid))
                } else {
                    None
                }
            } else if let (false, false, true, Some(body), Some(p)) = (is_player, npc, fi(e, cix.solid_type) == 6, g.phys_body(idx), g.phys.as_ref()) {
                if p.world.is_sphere_body(body) {
                    g.phys_model_trace_hull(idx, body).and_then(|hull| hull.sweep(q.start, q.end, q.mins, q.maxs))
                } else {
                    let len = ((q.end[0] - q.start[0]).powi(2) + (q.end[1] - q.start[1]).powi(2) + (q.end[2] - q.start[2]).powi(2)).sqrt();
                    let eps = if len > 0.0 { 0.03125 / len } else { 0.0 };
                    let boxq = q.mins != [0.0; 3] || q.maxs != [0.0; 3];
                    let brush = boxq && g.brush_of(idx).is_some();
                    let dv = [q.end[0] - q.start[0], q.end[1] - q.start[1], q.end[2] - q.start[2]];
                    p.world.sweep_box_body(body, q.start, q.end, q.mins, q.maxs).and_then(|(f, n, ss)| {
                        if ss {
                            return Some((0.0, n, ss));
                        }
                        let mut f = (f - eps).max(0.0);
                        if brush {
                            let c = (dv[0] * n[0] + dv[1] * n[1] + dv[2] * n[2]).abs();
                            if c > 1e-6 {
                                f += 0.5 / c;
                            }
                            if f >= 1.0 {
                                return None;
                            }
                        }
                        Some((f, n, ss))
                    })
                }
            } else {
                let ang = if is_player || npc { [0.0; 3] } else { g.get_angles(idx) };
                if !is_player && !npc && fi(e, cix.solid_type) != 2 && (ang != [0.0; 3] || g.classname(idx).starts_with("prop_vehicle")) {
                    let (a, b) = (fv(e, cix.mins), fv(e, cix.maxs));
                    if a == b {
                        continue;
                    }
                    let ax = [crate::game::local_to_world([1.0, 0.0, 0.0], [0.0; 3], ang), crate::game::local_to_world([0.0, 1.0, 0.0], [0.0; 3], ang), crate::game::local_to_world([0.0, 0.0, 1.0], [0.0; 3], ang)];
                    let veh = g.classname(idx).starts_with("prop_vehicle");
                    match (veh, g.phys_body(idx), g.phys.as_ref()) {
                        (true, Some(body), Some(p)) => {
                            let len = ((q.end[0] - q.start[0]).powi(2) + (q.end[1] - q.start[1]).powi(2) + (q.end[2] - q.start[2]).powi(2)).sqrt();
                            let eps = if len > 0.0 { 0.03125 / len } else { 0.0 };
                            p.world.sweep_box_body(body, q.start, q.end, q.mins, q.maxs).map(|(f, n, ss)| (if ss { 0.0 } else { (f - eps).max(0.0) }, n, ss))
                        }
                        _ => sweep_box_obb(q.start, q.end, q.mins, q.maxs, origin, ax, a, b),
                    }
                } else {
                let (mut mins, mut maxs) = if is_player {
                    g.lag_size(idx)
                } else {
                    let (a, b) = (fv(e, cix.mins), fv(e, cix.maxs));
                    if npc || fi(e, cix.solid_type) == 2 {
                        (a, b)
                    } else {
                        rotated_aabb(a, b, g.get_angles(idx))
                    }
                };
                if mins == maxs {
                    continue;
                }
                for k in 0..3 {
                    mins[k] += origin[k] - q.maxs[k];
                    maxs[k] += origin[k] - q.mins[k];
                }
                let broad = ray_box(q.start, q.end, mins, maxs);
                match (q.mask & CONTENTS_HITBOX != 0).then(|| hitbox_studio(g, idx)).flatten() {
                    Some((st, set)) => {
                        if broad.is_none() {
                            continue;
                        }
                        match test_hitboxes(g, idx, &st, set, q) {
                            Some(tr) => {
                                let f = tr.fraction;
                                let n = tr.normal;
                                let ss = tr.startsolid;
                                studio = Some(tr);
                                Some((f, n, ss))
                            }
                            None => continue,
                        }
                    }
                    None => broad,
                }
                }
            };
            if let Some((f, n, startsolid)) = hit {
                if f < best.fraction || (startsolid && !best.startsolid) {
                    best.fraction = f;
                    best.normal = n;
                    best.entity = idx as i32;
                    best.startsolid = startsolid;
                    best.allsolid = startsolid;
                    best.contents = contents;
                    best.surface_flags = 0;
                    best.texture = if g.brush_of(idx).is_some() { tex_empty() } else { tex_studio() };
                    best.surface_props = g.phys_surface_index(idx);
                    if startsolid && best.allsolid {
                        best.fraction = 0.0;
                    }
                    best.hitgroup = hbhit.map(|h| h.group).unwrap_or(0);
                    best.hitbox = hbhit.map(|h| h.hitbox).unwrap_or(0);
                    best.hitbox_tested = hbhit.is_some() || hb_mode;
                    best.physics_bone = physics_bone;
                    if let Some(tr) = &studio {
                        best.allsolid = tr.allsolid;
                        best.contents = tr.contents;
                        best.surface_flags = SURF_HITBOX;
                        best.hitgroup = tr.hitgroup;
                        best.hitbox = tr.hitbox;
                        best.physics_bone = tr.physicsbone;
                        best.surface_props = g.studio_for(idx).and_then(|st| st.root().bones.get(tr.bone.max(0) as usize).map(|b| b.surfaceprop.clone())).and_then(|name| g.phys.as_ref().map(|p| p.world.surfaces().index_of(&name) as i32)).unwrap_or(0);
                    }
                }
            }
        }
        if use_grid {
            let mut v = work_list;
            v.clear();
            WORK.with(|w| {
                let mut w = w.borrow_mut();
                if w.0.capacity() < v.capacity() {
                    w.0 = v;
                }
            });
        }
    }
    for k in 0..3 {
        best.endpos[k] = q.start[k] + (q.end[k] - q.start[k]) * best.fraction;
    }
    best.game_material = g.phys.as_ref().map(|p| p.world.surfaces().get(best.surface_props.max(0) as u16).game_material as i32).unwrap_or(67);
    best
}

pub fn movement_solids_cached(g: &mut Game) -> std::sync::Arc<Vec<movement::Solid>> {
    if let Some((t, v)) = &g.solid_cache {
        if *t == g.world.tick {
            return v.clone();
        }
    }
    let v = std::sync::Arc::new(movement_solids(g, 0));
    g.solid_cache = Some((g.world.tick, v.clone()));
    v
}

struct SolidIdx {
    life: usize,
    movetype: usize,
    flags: usize,
    moveparent: usize,
    solid_type: usize,
    solid_flags: usize,
    group: usize,
    model: usize,
    origin: usize,
    mins: usize,
    maxs: usize,
}

fn solid_index(g: &Game) -> &'static Vec<SolidIdx> {
    static SIDX: std::sync::OnceLock<Vec<SolidIdx>> = std::sync::OnceLock::new();
    SIDX.get_or_init(|| {
        g.world
            .reg
            .classes
            .iter()
            .map(|c| {
                let f = |n: &str| c.index.get(n).copied().unwrap_or(usize::MAX);
                SolidIdx {
                    life: f("m_lifeState"),
                    movetype: f("movetype"),
                    flags: f("m_fFlags"),
                    moveparent: f("moveparent"),
                    solid_type: f("m_nSolidType"),
                    solid_flags: f("m_usSolidFlags"),
                    group: f("m_CollisionGroup"),
                    model: f("m_nModelIndex"),
                    origin: f("m_vecOrigin"),
                    mins: f("m_vecMins"),
                    maxs: f("m_vecMaxs"),
                }
            })
            .collect()
    })
}

#[inline]
fn vi(e: &world::Ent, p: usize) -> i32 {
    match e.values.get(p) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

#[inline]
fn vv(e: &world::Ent, p: usize) -> [f32; 3] {
    match e.values.get(p) {
        Some(Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

pub fn movement_solids(g: &Game, viewer: usize) -> Vec<movement::Solid> {
    let mut out = Vec::new();
    let nplayers = g.players.len();
    let sidx = solid_index(g);
    let avoid_team: Option<i32> = None;
    let _ = avoid_team;
    for idx in 1..g.world.high_water {
        if idx == viewer {
            continue;
        }
        let Some(e) = g.world.ents[idx].as_ref() else { continue };
        if e.dontsend {
            continue;
        }
        let is_player = idx <= nplayers;
        let si = &sidx[e.class];
        if is_player {
            if g.players[idx - 1].is_none() || vi(e, si.life) != 0 || matches!(vi(e, si.movetype), 8 | 10) {
                continue;
            }
            let o = vv(e, si.origin);
            let h = if vi(e, si.flags) & 2 != 0 { 36.0 } else { 72.0 };
            out.push(movement::Solid { mins: [o[0] - 16.0, o[1] - 16.0, o[2]], maxs: [o[0] + 16.0, o[1] + 16.0, o[2] + h], brush: None, id: idx as u32, shape: None, phys: false });
            continue;
        }
        let pk = solid_phys_key(g, idx, e.serial);
        {
            let c = g.solid_ent_cache.lock().unwrap();
            if let Some(Some((ser, lc, k, sol))) = c.get(idx) {
                if *ser == e.serial && *lc == e.version && *k == pk && !crate::game::nocache_k("solid") {
                    if let Some(sol) = sol {
                        out.push(sol.clone());
                    }
                    continue;
                }
            }
        }
        let sol = solid_for(g, idx, e, si);
        {
            let mut c = g.solid_ent_cache.lock().unwrap();
            if c.len() <= idx {
                c.resize(idx + 1, None);
            }
            c[idx] = Some((e.serial, e.version, pk, sol.clone()));
        }
        if let Some(sol) = sol {
            out.push(sol);
        }
    }
    out
}

fn solid_phys_key(g: &Game, idx: usize, serial: u32) -> u64 {
    let mut key: u64 = 0x9e37_79b9_7f4a_7c15 ^ serial as u64;
    if let Some(ph) = g.phys.as_ref() {
        let mut mix = |b: physics::BodyId| {
            key = (key ^ ph.world.pose_key(b).unwrap_or(0)).wrapping_mul(0x0100_0000_01b3);
            let f = (ph.world.is_motion_enabled(b) as u64) | ((ph.world.motion_type(b) == Some(physics::MotionType::Dynamic)) as u64) << 1 | (ph.world.is_asleep(b) as u64) << 2;
            key = (key ^ f).wrapping_mul(0x0100_0000_01b3);
        };
        if let Some(r) = ph.ragdolls.get(&idx) {
            for b in &r.bodies {
                mix(*b);
            }
        } else if let Some((b, _)) = ph.bodies.get(&idx) {
            mix(*b);
        }
    }
    if let Some(p) = g.ent_pos.get(&idx) {
        for v in p[1] {
            key = (key ^ v.to_bits() as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    key
}

fn solid_for(g: &Game, idx: usize, e: &world::Ent, si: &SolidIdx) -> Option<movement::Solid> {
    let mp = vi(e, si.moveparent);
    if mp != 0 && (mp as i64 & EHANDLE_INVALID) != EHANDLE_INVALID {
        return None;
    }
    if vi(e, si.solid_type) == 0 || vi(e, si.solid_flags) & (FSOLID_NOT_SOLID | FSOLID_TRIGGER) != 0 {
        return None;
    }
    let cg = vi(e, si.group);
    if matches!(cg, 1 | 2 | 10 | 11 | 12 | 15 | 20) {
        return None;
    }
    let origin = vv(e, si.origin);
    let mi = vi(e, si.model);
    let brush = if mi > 0 {
        g.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(mi as usize)).and_then(|e| e.string.strip_prefix('*').and_then(|n| n.parse::<usize>().ok()))
    } else {
        None
    };
    if brush.is_none() {
        if let Some(ph) = g.phys.as_ref() {
            let bodies: Vec<physics::BodyId> = if let Some(r) = ph.ragdolls.get(&idx) {
                r.bodies.clone()
            } else if let Some((b, _)) = ph.bodies.get(&idx) {
                vec![*b]
            } else {
                Vec::new()
            };
            let sphere = bodies.len() == 1 && ph.world.is_sphere_body(bodies[0]);
            let trace_sphere_model = sphere && vi(e, si.solid_type) == 6;
            let mut key: u64 = e.serial as u64;
            if sphere {
                key = (key ^ mi as u64).wrapping_mul(0x0100_0000_01b3);
                key = (key ^ vi(e, si.solid_type) as u64).wrapping_mul(0x0100_0000_01b3);
            }
            for b in &bodies {
                key = (key ^ ph.world.pose_key(*b).unwrap_or(0)).wrapping_mul(0x0100_0000_01b3);
            }
            let cached = if bodies.is_empty() || crate::game::nocache_k("hull") { None } else { g.hull_cache.lock().unwrap().get(&idx).filter(|c| c.0 == key).map(|c| (c.1, c.2, c.3.clone())) };
            let built = match cached {
                Some(c) => Some(c),
                None => {
                    let hulls: Vec<physics::BodyHull> = if trace_sphere_model {
                        vec![g.phys_model_trace_hull(idx, bodies[0])?]
                    } else if sphere {
                        Vec::new()
                    } else {
                        bodies.iter().filter_map(|b| ph.world.body_hull(*b)).collect()
                    };
                    if hulls.is_empty() {
                        None
                    } else {
                        let mut lo = [f32::MAX; 3];
                        let mut hi = [f32::MIN; 3];
                        for h in &hulls {
                            for k in 0..3 {
                                lo[k] = lo[k].min(h.mins[k]);
                                hi[k] = hi[k].max(h.maxs[k]);
                            }
                        }
                        let shape: std::sync::Arc<dyn movement::SolidShape> = std::sync::Arc::new(crate::pvphys::HullSolid(hulls));
                        g.hull_cache.lock().unwrap().insert(idx, (key, lo, hi, shape.clone()));
                        Some((lo, hi, shape))
                    }
                }
            };
            if let Some((lo, hi, shape)) = built {
                let b0 = bodies[0];
                let heavy_rest = ph.world.get_mass(b0).unwrap_or(0.0) > 350.0 && ph.world.get_velocity(b0).map(|v| v[0] * v[0] + v[1] * v[1] + v[2] * v[2] < 25.0).unwrap_or(true);
                let moveable = ph.world.motion_type(b0) == Some(physics::MotionType::Dynamic) && ph.world.is_motion_enabled(b0) && !heavy_rest && !g.vehicles.map.contains_key(&idx);
                return Some(movement::Solid { mins: lo, maxs: hi, brush: None, id: idx as u32, shape: Some(shape), phys: moveable });
            }
        }
    }
    let (a, b) = (vv(e, si.mins), vv(e, si.maxs));
    if brush.is_none() && a == b {
        return None;
    }
    let flat = brush.is_some() || vi(e, si.solid_type) == 2 || is_npc_class(&g.world.reg.classes[e.class].name);
    let ang = g.get_angles(idx);
    let (mins, maxs) = rotated_aabb(a, b, if flat && brush.is_none() { [0.0; 3] } else { ang });
    Some(movement::Solid {
        mins: [mins[0] + origin[0], mins[1] + origin[1], mins[2] + origin[2]],
        maxs: [maxs[0] + origin[0], maxs[1] + origin[1], maxs[2] + origin[2]],
        brush: brush.map(|n| (n, origin, ang)),
        id: idx as u32,
        shape: None,
        phys: false,
    })
}
