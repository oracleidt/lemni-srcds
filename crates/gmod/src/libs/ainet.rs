use crate::ctx;
use crate::engine::{AiEnt, Engine, TraceQuery};
use ainet::*;
use mlua::{Lua, Table, Value};
use parking_lot::{Mutex, RwLock};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

type Eng = Arc<Mutex<Box<dyn Engine>>>;

thread_local! {
    static CACHE: RefCell<NearCache> = RefCell::new(NearCache::default());
}

struct EngWorld {
    e: Eng,
    me: i32,
    extra_ignore: Vec<i32>,
    ents: Mutex<HashMap<i32, Option<AiEnt>>>,
}

impl EngWorld {
    fn info(&self, ent: i32) -> Option<AiEnt> {
        if ent <= 0 {
            return None;
        }
        let mut c = self.ents.lock();
        if let Some(v) = c.get(&ent) {
            return v.clone();
        }
        let v = self.e.lock().ai_ent(ent as u32);
        c.insert(ent, v.clone());
        v
    }
}

impl AiWorld for EngWorld {
    fn trace(&self, s: [f32; 3], e: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32, ignore: &[i32]) -> Trace {
        let mut filter: Vec<u32> = Vec::with_capacity(ignore.len() + 1 + self.extra_ignore.len());
        if self.me > 0 {
            filter.push(self.me as u32);
        }
        filter.extend(ignore.iter().filter(|&&i| i > 0).map(|&i| i as u32));
        filter.extend(self.extra_ignore.iter().filter(|&&i| i > 0).map(|&i| i as u32));
        let q = TraceQuery { collision_group: 0, start: s, end: e, mins, maxs, mask, filter, ignore_world: false, world_only: mask & (CONTENTS_MONSTER | CONTENTS_MOVEABLE | CONTENTS_SOLID) == 0 };
        let h = self.e.lock().trace(&q);
        let hit = h.fraction < 1.0 || h.startsolid;
        Trace { fraction: h.fraction, endpos: h.endpos, normal: h.normal, startsolid: h.startsolid, allsolid: h.allsolid, ent: if hit { h.entity.max(0) } else { -1 } }
    }

    fn ent_kind(&self, ent: i32) -> EntKind {
        if ent < 0 {
            return EntKind::None;
        }
        if ent == 0 {
            return EntKind::World;
        }
        match self.info(ent) {
            None => EntKind::Other,
            Some(i) => {
                if i.is_player {
                    EntKind::Player
                } else if i.is_npc {
                    EntKind::Npc
                } else if i.is_vehicle {
                    EntKind::Vehicle
                } else if i.movetype == 6 {
                    EntKind::Physics
                } else {
                    EntKind::Other
                }
            }
        }
    }

    fn ent_center(&self, ent: i32) -> [f32; 3] {
        match self.info(ent) {
            Some(i) => [i.origin[0] + (i.mins[0] + i.maxs[0]) * 0.5, i.origin[1] + (i.mins[1] + i.maxs[1]) * 0.5, i.origin[2] + (i.mins[2] + i.maxs[2]) * 0.5],
            None => [0.0; 3],
        }
    }

    fn ent_obb(&self, ent: i32) -> Option<([f32; 3], [f32; 3], [f32; 3], [f32; 3])> {
        let i = self.info(ent)?;
        Some((i.origin, i.angles, i.mins, i.maxs))
    }

    fn ent_transient(&self, ent: i32) -> bool {
        matches!(self.ent_kind(ent), EntKind::Npc | EntKind::Player)
    }
}

fn net_of(lua: &Lua) -> Option<Arc<RwLock<Network>>> {
    ctx(lua).engine.lock().ainet()
}

fn num(t: &Table, k: &str, d: f32) -> f32 {
    match t.get::<Value>(k) {
        Ok(Value::Number(n)) => n as f32,
        Ok(Value::Integer(n)) => n as f32,
        _ => d,
    }
}

fn int(t: &Table, k: &str, d: i64) -> i64 {
    match t.get::<Value>(k) {
        Ok(Value::Number(n)) => n as i64,
        Ok(Value::Integer(n)) => n,
        _ => d,
    }
}

fn boolean(t: &Table, k: &str) -> bool {
    matches!(t.get::<Value>(k), Ok(Value::Boolean(true)))
}

fn s(t: &Table, k: &str) -> String {
    t.get::<Option<String>>(k).ok().flatten().unwrap_or_default()
}

fn npc_info(t: &Table) -> NpcInfo {
    let hull = int(t, "hull", 0).clamp(0, NUM_HULLS as i64 - 1) as usize;
    let caps = int(t, "caps", (CAP_MOVE_GROUND) as i64) as u32;
    let origin = [num(t, "ox", 0.0), num(t, "oy", 0.0), num(t, "oz", 0.0)];
    let mins = [num(t, "minx", HULLS[hull].mins[0]), num(t, "miny", HULLS[hull].mins[1]), num(t, "minz", HULLS[hull].mins[2])];
    let maxs = [num(t, "maxx", HULLS[hull].maxs[0]), num(t, "maxy", HULLS[hull].maxs[1]), num(t, "maxz", HULLS[hull].maxs[2])];
    let eye = [origin[0] + num(t, "vx", 0.0), origin[1] + num(t, "vy", 0.0), origin[2] + num(t, "vz", 64.0)];
    let probe = ProbeCfg {
        mins,
        maxs,
        step_height: num(t, "step", 18.0),
        step_down_mult: num(t, "stepdown", 1.0),
        caps,
        gravity: num(t, "gravity", 600.0) * num(t, "jumpgravity", 1.0),
        max_jump_speed: num(t, "maxjump", 350.0),
        jump_rise: num(t, "jumprise", 80.0),
        jump_drop: num(t, "jumpdrop", 192.0),
        jump_dist: num(t, "jumpdist", 250.0),
        efficient: boolean(t, "efficient"),
        origin,
        eye,
        ground_ent: int(t, "ground", -1) as i32,
    };
    NpcInfo {
        hull,
        caps,
        probe,
        view_offset: [num(t, "vx", 0.0), num(t, "vy", 0.0), num(t, "vz", 64.0)],
        node_view_offset: [num(t, "nvx", 0.0), num(t, "nvy", 0.0), num(t, "nvz", num(t, "vz", 64.0))],
        nav_type: int(t, "nav", NAV_GROUND as i64) as i32,
        now: num(t, "now", 0.0),
        efficient: boolean(t, "efficient"),
        hint_group: s(t, "hintgroup"),
        hint_group_limit: boolean(t, "hintlimit"),
        name: s(t, "name"),
        class: s(t, "class"),
    }
}

fn world(lua: &Lua, t: &Table) -> EngWorld {
    let mut extra = Vec::new();
    if let Ok(Value::Table(ig)) = t.get::<Value>("ignore") {
        for v in ig.sequence_values::<i64>().flatten() {
            extra.push(v as i32);
        }
    }
    EngWorld { e: ctx(lua).engine.clone(), me: int(t, "idx", -1) as i32, extra_ignore: extra, ents: Mutex::new(HashMap::new()) }
}

fn giveway<'a>(w: &'a EngWorld, lua: &Lua, me: i32) -> impl Fn(i32) -> bool + 'a {
    let f: Option<mlua::Function> = crate::ienv(&lua).get("__lemni_ai_giveway").ok();
    move |ent: i32| {
        if w.info(ent).map(|i| i.is_npc).unwrap_or(false) {
            if let Some(f) = &f {
                return f.call::<bool>((me, ent)).unwrap_or(false);
            }
        }
        false
    }
}

fn path_to_lua(lua: &Lua, p: &[Waypoint]) -> mlua::Result<Table> {
    let t = lua.create_table_with_capacity(p.len(), 0)?;
    for (i, w) in p.iter().enumerate() {
        let e = lua.create_table_with_capacity(0, 7)?;
        e.raw_set("x", w.pos[0])?;
        e.raw_set("y", w.pos[1])?;
        e.raw_set("z", w.pos[2])?;
        e.raw_set("yaw", w.yaw)?;
        e.raw_set("nav", w.nav)?;
        e.raw_set("flags", w.flags)?;
        e.raw_set("node", w.node)?;
        t.raw_set(i + 1, e)?;
    }
    Ok(t)
}

fn path_from_lua(t: &Table) -> Vec<Waypoint> {
    let mut out = Vec::new();
    for e in t.sequence_values::<Table>().flatten() {
        out.push(Waypoint::new([num(&e, "x", 0.0), num(&e, "y", 0.0), num(&e, "z", 0.0)], num(&e, "yaw", 0.0), int(&e, "nav", 0) as i32, int(&e, "flags", 0) as u32, int(&e, "node", -1) as i32));
    }
    out
}

fn apply_stale(net: &Arc<RwLock<Network>>, checks: &[(usize, bool)], now: f32) {
    if checks.is_empty() {
        return;
    }
    let mut n = net.write();
    for &(l, ok) in checks {
        if let Some(lk) = n.links.get_mut(l) {
            if ok {
                lk.info &= !LINK_STALE_SUGGESTED;
            } else {
                lk.stale_expires = now + 1.0;
            }
        }
    }
}

macro_rules! f {
    ($t:expr, $lua:expr, $name:expr, $f:expr) => {
        $t.set($name, $lua.create_function($f)?)?
    };
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    let t = lua.create_table()?;
    f!(t, lua, "loaded", |lua, ()| Ok(net_of(lua).map(|n| !n.read().nodes.is_empty()).unwrap_or(false)));
    f!(t, lua, "count", |lua, ()| Ok(net_of(lua).map(|n| n.read().nodes.len()).unwrap_or(0)));
    f!(t, lua, "linkcount", |lua, ()| Ok(net_of(lua).map(|n| n.read().links.len()).unwrap_or(0)));
    f!(t, lua, "node", |lua, i: usize| {
        let Some(n) = net_of(lua) else { return Ok(None) };
        let n = n.read();
        let Some(nd) = n.nodes.get(i) else { return Ok(None) };
        let r = lua.create_table()?;
        r.set("x", nd.origin[0])?;
        r.set("y", nd.origin[1])?;
        r.set("z", nd.origin[2])?;
        r.set("yaw", nd.yaw)?;
        r.set("type", nd.ntype)?;
        r.set("info", nd.info)?;
        r.set("zone", nd.zone)?;
        r.set("hint", nd.hint)?;
        r.set("links", nd.links.len())?;
        r.set("wc", n.wc_ids.get(i).copied().unwrap_or(0))?;
        Ok(Some(r))
    });
    f!(t, lua, "pos", |lua, (i, hull): (usize, usize)| {
        let Some(n) = net_of(lua) else { return Ok((None, None, None)) };
        let n = n.read();
        Ok(match n.nodes.get(i) {
            Some(nd) => {
                let p = nd.position(hull.min(NUM_HULLS - 1));
                (Some(p[0]), Some(p[1]), Some(p[2]))
            }
            None => (None, None, None),
        })
    });
    f!(t, lua, "links", |lua, (i, hull): (usize, usize)| {
        let r = lua.create_table()?;
        let Some(n) = net_of(lua) else { return Ok(r) };
        let n = n.read();
        let Some(nd) = n.nodes.get(i) else { return Ok(r) };
        let mut k = 1;
        for &l in &nd.links {
            let lk = &n.links[l as usize];
            r.raw_set(k, lk.dest_of(i))?;
            r.raw_set(k + 1, lk.moves[hull.min(NUM_HULLS - 1)])?;
            r.raw_set(k + 2, lk.info)?;
            k += 3;
        }
        Ok(r)
    });
    f!(t, lua, "lock", |lua, (i, until): (usize, f32)| {
        if let Some(n) = net_of(lua) {
            if let Some(nd) = n.write().nodes.get_mut(i) {
                nd.next_use = until;
            }
        }
        Ok(())
    });
    f!(t, lua, "locked", |lua, (i, now): (usize, f32)| Ok(net_of(lua).map(|n| n.read().nodes.get(i).map(|x| x.is_locked(now)).unwrap_or(false)).unwrap_or(false)));
    f!(t, lua, "hints", |lua, ()| {
        let r = lua.create_table()?;
        let Some(n) = net_of(lua) else { return Ok(r) };
        let n = n.read();
        for (i, h) in n.hints.iter().enumerate() {
            let e = lua.create_table()?;
            e.set("name", h.name.as_str())?;
            e.set("x", h.pos[0])?;
            e.set("y", h.pos[1])?;
            e.set("z", h.pos[2])?;
            e.set("yaw", h.yaw)?;
            e.set("type", h.hint_type)?;
            e.set("group", h.group.as_str())?;
            e.set("activity", h.activity.as_str())?;
            e.set("node", h.node)?;
            e.set("wc", h.wc_id)?;
            e.set("target", h.target_node)?;
            e.set("disabled", h.disabled)?;
            e.set("ignorefacing", h.ignore_facing)?;
            e.set("minstate", h.min_state)?;
            e.set("maxstate", h.max_state)?;
            e.set("fov", h.fov)?;
            e.set("spawnflags", h.spawnflags)?;
            r.raw_set(i + 1, e)?;
        }
        Ok(r)
    });
    f!(t, lua, "dynlink", |lua, (name, on): (String, bool)| {
        let Some(n) = net_of(lua) else { return Ok(0) };
        let mut n = n.write();
        let ids: Vec<usize> = n.dynlinks.iter().enumerate().filter(|(_, d)| d.name.eq_ignore_ascii_case(&name)).map(|(i, _)| i).collect();
        for &i in &ids {
            n.set_dynlink(i, on);
        }
        Ok(ids.len())
    });
    f!(t, lua, "mark_stale", |lua, (a, b, now): (usize, usize, f32)| {
        let Some(n) = net_of(lua) else { return Ok(false) };
        let mut n = n.write();
        if a >= n.nodes.len() || b >= n.nodes.len() {
            return Ok(false);
        }
        match n.has_link(a, b) {
            Some(l) => {
                n.links[l].info |= LINK_STALE_SUGGESTED;
                n.links[l].stale_expires = now + 1.0;
                Ok(true)
            }
            None => Ok(false),
        }
    });
    f!(t, lua, "connected", |lua, (a, b): (usize, usize)| Ok(net_of(lua).map(|n| n.read().is_connected(a, b)).unwrap_or(false)));
    f!(t, lua, "nearest", |lua, (p, x, y, z, vis): (Table, f32, f32, f32, Option<bool>)| {
        let Some(netl) = net_of(lua) else { return Ok(-1) };
        let net = netl.read();
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            let mut pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: Some(&mut c), ignore_stale: false, giveway_ok: &gw, stale_checks: Vec::new() };
            Ok(pf.nearest_node_to_point([x, y, z], vis.unwrap_or(true), None))
        })
    });
    f!(t, lua, "usable", |lua, (p, node): (Table, usize)| {
        let r = lua.create_table()?;
        let Some(netl) = net_of(lua) else { return Ok(r) };
        let net = netl.read();
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        let mut pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: None, ignore_stale: false, giveway_ok: &gw, stale_checks: Vec::new() };
        let Some(nd) = net.nodes.get(node) else { return Ok(r) };
        let mut k = 1;
        for &l in &nd.links {
            if pf.is_link_usable(l as usize, node) {
                r.raw_set(k, net.links[l as usize].dest_of(node))?;
                k += 1;
            }
        }
        Ok(r)
    });
    f!(t, lua, "route", |lua, (p, gx, gy, gz): (Table, f32, f32, f32)| {
        let Some(netl) = net_of(lua) else { return Ok(None) };
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        let start = [num(&p, "sx", npc.probe.origin[0]), num(&p, "sy", npc.probe.origin[1]), num(&p, "sz", npc.probe.origin[2])];
        let target = int(&p, "target", -1) as i32;
        let tol = num(&p, "tol", 24.0);
        let (r, checks) = {
            let net = netl.read();
            CACHE.with(|c| {
                let mut c = c.borrow_mut();
                let mut pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: Some(&mut c), ignore_stale: boolean(&p, "ignorestale"), giveway_ok: &gw, stale_checks: Vec::new() };
                let r = pf.build_route(start, [gx, gy, gz], target, tol, npc.nav_type, boolean(&p, "closeok"), boolean(&p, "nolocal"));
                (r, std::mem::take(&mut pf.stale_checks))
            })
        };
        apply_stale(&netl, &checks, npc.now);
        match r {
            Some(r) => Ok(Some(path_to_lua(lua, &r)?)),
            None => Ok(None),
        }
    });
    f!(t, lua, "local_route", |lua, (p, sx, sy, sz, gx, gy, gz, flags, endflags): (Table, f32, f32, f32, f32, f32, f32, u32, u32)| {
        let Some(netl) = net_of(lua) else { return Ok(None) };
        let net = netl.read();
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        let mut pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: None, ignore_stale: false, giveway_ok: &gw, stale_checks: Vec::new() };
        let r = pf.build_local_route([sx, sy, sz], [gx, gy, gz], int(&p, "target", -1) as i32, endflags, NO_NODE, flags, num(&p, "tol", 24.0));
        match r {
            Some(r) => Ok(Some(path_to_lua(lua, &r)?)),
            None => Ok(None),
        }
    });
    f!(t, lua, "simplify", |lua, (p, path, full, first, scan): (Table, Table, bool, bool, Option<f32>)| {
        let Some(netl) = net_of(lua) else { return Ok(None) };
        let net = netl.read();
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        let mut pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: None, ignore_stale: false, giveway_ok: &gw, stale_checks: Vec::new() };
        let mut wp = path_from_lua(&path);
        let origin = npc.probe.origin;
        let mut sm = Simplifier { pf: &mut pf, origin, nav: npc.nav_type, forced: first, target: int(&p, "target", -1) as i32, goal_tol: num(&p, "tol", 24.0) };
        if sm.simplify(&mut wp, full, first, scan.unwrap_or(0.0)) {
            Ok(Some(path_to_lua(lua, &wp)?))
        } else {
            Ok(None)
        }
    });
    f!(t, lua, "move_limit", |lua, (p, nav, sx, sy, sz, ex, ey, ez, mask, target, pct, flags): (Table, i32, f32, f32, f32, f32, f32, f32, i32, Option<i32>, Option<f32>, Option<u32>)| {
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let mut pr = Probe::new(&w, npc.probe);
        let mt = pr.move_limit(nav, [sx, sy, sz], [ex, ey, ez], mask, target.unwrap_or(-1), pct.unwrap_or(100.0), flags.unwrap_or(0));
        let r = lua.create_table()?;
        r.set("ok", !mt.blocked())?;
        r.set("status", mt.status)?;
        r.set("x", mt.end[0])?;
        r.set("y", mt.end[1])?;
        r.set("z", mt.end[2])?;
        r.set("obstructed", mt.dist_obstructed)?;
        r.set("total", mt.total_dist)?;
        r.set("blocker", mt.obstruction)?;
        r.set("nx", mt.hit_normal[0])?;
        r.set("ny", mt.hit_normal[1])?;
        r.set("nz", mt.hit_normal[2])?;
        r.set("jx", mt.jump_vel[0])?;
        r.set("jy", mt.jump_vel[1])?;
        r.set("jz", mt.jump_vel[2])?;
        r.set("vehicle", w.info(mt.obstruction).map(|i| i.is_vehicle).unwrap_or(false))?;
        r.set("npc", w.info(mt.obstruction).map(|i| i.is_npc).unwrap_or(false))?;
        r.set("moving", w.info(mt.obstruction).map(|i| i.moving).unwrap_or(false))?;
        Ok(r)
    });
    f!(t, lua, "stand_ok", |lua, (p, x, y, z, mask): (Table, f32, f32, f32, Option<i32>)| {
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let pr = Probe::new(&w, npc.probe);
        Ok(pr.check_stand_position([x, y, z], mask.unwrap_or(MASK_NPCSOLID)))
    });
    f!(t, lua, "floor", |lua, (p, x, y, z, mask): (Table, f32, f32, f32, Option<i32>)| {
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let pr = Probe::new(&w, npc.probe);
        let (ok, v) = pr.iterative_floor_point([x, y, z], mask.unwrap_or(MASK_NPCSOLID), 0.0);
        Ok((ok, v[0], v[1], v[2]))
    });
    f!(t, lua, "triangulate", |lua, (p, sx, sy, sz, ex, ey, ez, dist, nav): (Table, f32, f32, f32, f32, f32, f32, f32, i32)| {
        let Some(netl) = net_of(lua) else { return Ok(None) };
        let net = netl.read();
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        let mut pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: None, ignore_stale: false, giveway_ok: &gw, stale_checks: Vec::new() };
        let r = pf.build_triangulation_route([sx, sy, sz], [ex, ey, ez], int(&p, "target", -1) as i32, WP_TO_DETOUR, NO_NODE, 0.0, dist, nav);
        match r {
            Some(r) => Ok(Some(path_to_lua(lua, &r)?)),
            None => Ok(None),
        }
    });
    f!(t, lua, "obb_route", |lua, (p, sx, sy, sz, ex, ey, ez, obstruction, nav): (Table, f32, f32, f32, f32, f32, f32, i32, i32)| {
        let Some(netl) = net_of(lua) else { return Ok(None) };
        let net = netl.read();
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        let mut pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: None, ignore_stale: false, giveway_ok: &gw, stale_checks: Vec::new() };
        let r = pf.build_obb_avoidance_route([sx, sy, sz], [ex, ey, ez], obstruction, int(&p, "target", -1) as i32, nav);
        match r {
            Some(r) => Ok(Some(path_to_lua(lua, &r)?)),
            None => Ok(None),
        }
    });
    f!(t, lua, "fit_node", |lua, (p, node): (Table, usize)| {
        let Some(netl) = net_of(lua) else { return Ok(false) };
        let net = netl.read();
        if node >= net.nodes.len() {
            return Ok(false);
        }
        let npc = npc_info(&p);
        let w = world(lua, &p);
        let gw = giveway(&w, lua, npc_idx(&p));
        let pf = Pathfinder { net: &net, w: &w, npc: &npc, cache: None, ignore_stale: false, giveway_ok: &gw, stale_checks: Vec::new() };
        Ok(pf.can_fit_at_node(node, MASK_NPCSOLID_BRUSHONLY))
    });
    crate::ienv(lua).set("__lemni_ainet", t)?;
    Ok(())
}

fn npc_idx(t: &Table) -> i32 {
    int(t, "idx", -1) as i32
}
