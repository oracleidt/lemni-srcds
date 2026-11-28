use crate::hull::*;
use crate::net::*;
use crate::probe::*;

pub const WP_TO_DETOUR: u32 = 0x01;
pub const WP_TO_PATHCORNER: u32 = 0x02;
pub const WP_TO_NODE: u32 = 0x04;
pub const WP_TO_GOAL: u32 = 0x08;
pub const WP_TO_DOOR: u32 = 0x10;
pub const WP_DONT_SIMPLIFY: u32 = 0x20;

pub const BUILD_GROUND: u32 = 0x1;
pub const BUILD_JUMP: u32 = 0x2;
pub const BUILD_FLY: u32 = 0x4;
pub const BUILD_CLIMB: u32 = 0x8;
pub const BUILD_GIVEWAY: u32 = 0x10;
pub const BUILD_TRIANG: u32 = 0x20;
pub const BUILD_IGNORE_NPCS: u32 = 0x40;
pub const BUILD_COLLIDE_NPCS: u32 = 0x80;
pub const BUILD_GET_CLOSE: u32 = 0x100;

pub const MAX_LOCAL_NAV_DIST_GROUND: f32 = 50.0 * 12.0;
pub const MAX_LOCAL_NAV_DIST_FLY: f32 = 750.0 * 12.0;
const MAX_TRIANGULATION_DIST: f32 = 32.0 * 12.0;
const MAX_NEAR_NODES: usize = 10;
const MAX_NODE_TRIES: i32 = 4;
const MAX_TRIANGULATIONS: i32 = 2;
const NEARNODE_CACHE_SIZE: usize = 32;
const NEARNODE_CACHE_LIFE: f32 = 10.0;

#[derive(Clone, Copy, Debug)]
pub struct Waypoint {
    pub pos: [f32; 3],
    pub yaw: f32,
    pub nav: i32,
    pub flags: u32,
    pub node: i32,
}

impl Waypoint {
    pub fn new(pos: [f32; 3], yaw: f32, nav: i32, flags: u32, node: i32) -> Waypoint {
        Waypoint { pos, yaw, nav, flags, node }
    }
}

pub fn is_reducible(path: &[Waypoint], i: usize) -> bool {
    i + 1 < path.len() && path[i].nav == path[i + 1].nav && path[i].flags & (WP_TO_GOAL | WP_TO_PATHCORNER | WP_DONT_SIMPLIFY) == 0
}

#[derive(Clone, Copy)]
struct CacheEntry {
    pos: [f32; 3],
    node: i32,
    hull: i32,
    expiration: f32,
}

pub struct NearCache {
    entries: [CacheEntry; NEARNODE_CACHE_SIZE],
    next: usize,
}

impl Default for NearCache {
    fn default() -> Self {
        NearCache { entries: [CacheEntry { pos: [0.0; 3], node: NO_NODE, hull: -1, expiration: f32::MIN }; NEARNODE_CACHE_SIZE], next: NEARNODE_CACHE_SIZE - 1 }
    }
}

impl NearCache {
    pub fn clear(&mut self) {
        *self = NearCache::default();
    }
    fn get(&self, pos: [f32; 3], hull: i32, now: f32) -> Option<(usize, i32)> {
        let newest = self.next + 1;
        for i in 0..NEARNODE_CACHE_SIZE {
            let c = (newest + i) % NEARNODE_CACHE_SIZE;
            let e = &self.entries[c];
            if e.hull == hull && e.expiration > now {
                let d = sub(e.pos, pos);
                if dot(d, d) < 24.0 * 24.0 {
                    return Some((c, e.node));
                }
            }
        }
        None
    }
    fn set(&mut self, pos: [f32; 3], node: i32, hull: i32, now: f32) {
        self.entries[self.next] = CacheEntry { pos, node, hull, expiration: now + NEARNODE_CACHE_LIFE };
        if self.next == 0 {
            self.next = NEARNODE_CACHE_SIZE - 1;
        } else {
            self.next -= 1;
        }
    }
}

pub struct NpcInfo {
    pub hull: usize,
    pub caps: u32,
    pub probe: ProbeCfg,
    pub view_offset: [f32; 3],
    pub node_view_offset: [f32; 3],
    pub nav_type: i32,
    pub now: f32,
    pub efficient: bool,
    pub hint_group: String,
    pub hint_group_limit: bool,
    pub name: String,
    pub class: String,
}

pub struct Pathfinder<'a> {
    pub net: &'a Network,
    pub w: &'a dyn AiWorld,
    pub npc: &'a NpcInfo,
    pub cache: Option<&'a mut NearCache>,
    pub ignore_stale: bool,
    pub giveway_ok: &'a dyn Fn(i32) -> bool,
    pub stale_checks: Vec<(usize, bool)>,
}

impl<'a> Pathfinder<'a> {
    fn probe(&self) -> Probe<'a> {
        Probe::new(self.w, self.npc.probe)
    }

    fn hull(&self) -> usize {
        self.npc.hull
    }

    fn caps(&self) -> u32 {
        self.npc.caps
    }

    pub fn node_pos(&self, id: usize) -> [f32; 3] {
        self.net.nodes[id].position(self.hull())
    }

    fn is_unusable_node(&self, id: usize) -> bool {
        if self.npc.hint_group_limit && !self.npc.hint_group.is_empty() {
            let h = self.net.nodes[id].hint;
            if h < 0 || self.net.hints[h as usize].group != self.npc.hint_group {
                return true;
            }
        }
        false
    }

    pub fn can_fit_at_node(&self, id: usize, mask: i32) -> bool {
        let n = &self.net.nodes[id];
        let p = self.probe();
        let pos = n.position(self.hull());
        if n.ntype == NODE_GROUND && !p.check_stand_position(pos, mask) {
            return false;
        }
        if n.ntype == NODE_CLIMB && n.info & (NODE_CLIMB_BOTTOM | NODE_CLIMB_EXIT) != 0 && !p.check_stand_position(pos, mask) {
            return false;
        }
        if !p.can_fit_at_position(pos, mask) {
            let mut up = pos;
            up[2] += self.npc.probe.step_height;
            if !p.can_fit_at_position(up, mask) {
                return false;
            }
        }
        true
    }

    fn node_filter_valid(&self, n: &Node, id: usize) -> bool {
        if n.ntype == NODE_DELETED {
            return false;
        }
        if self.npc.nav_type == NAV_FLY && n.ntype != NODE_AIR {
            return false;
        }
        if (n.ntype == NODE_AIR && self.caps() & CAP_MOVE_FLY == 0) || (n.ntype == NODE_GROUND && self.caps() & CAP_MOVE_GROUND == 0) {
            return false;
        }
        !self.is_unusable_node(id)
    }

    pub fn list_nodes_in_box(&self, pos: [f32; 3], ext: f32, max: usize) -> Vec<(usize, f32)> {
        let mut out: Vec<(usize, f32)> = Vec::new();
        for (i, n) in self.net.nodes.iter().enumerate() {
            let o = n.origin;
            if o[0] < pos[0] - ext || o[0] > pos[0] + ext || o[1] < pos[1] - ext || o[1] > pos[1] + ext || o[2] < pos[2] - ext || o[2] > pos[2] + ext {
                continue;
            }
            if !self.node_filter_valid(n, i) {
                continue;
            }
            let d = sub(n.position(self.hull()), pos);
            let dist = dot(d, d);
            if out.len() < max {
                out.push((i, dist));
            } else {
                let (wi, wd) = out.iter().enumerate().fold((0, f32::MIN), |acc, (k, &(_, dd))| if dd > acc.1 { (k, dd) } else { acc });
                if dist < wd {
                    out[wi] = (i, dist);
                }
            }
        }
        out.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        out
    }

    pub fn nearest_node_to_point(&mut self, pos: [f32; 3], check_vis: bool, mut filter: Option<&mut dyn FnMut(&mut Self, usize) -> (bool, bool)>) -> i32 {
        if self.net.nodes.is_empty() {
            return NO_NODE;
        }
        let hull = self.hull() as i32;
        let now = self.npc.now;
        let mut cached = NO_NODE;
        let mut cache_pos = None;
        if let Some(c) = self.cache.as_deref() {
            if let Some((cp, node)) = c.get(pos, hull, now) {
                if node >= 0 {
                    let nd = &self.net.nodes[node as usize];
                    if self.node_filter_valid(nd, node as usize) && self.can_fit_at_node(node as usize, MASK_NPCSOLID_BRUSHONLY) {
                        cached = node;
                        cache_pos = Some(cp);
                    }
                }
            }
        }
        if cached != NO_NODE {
            if check_vis {
                let test = add(self.node_pos(cached as usize), self.npc.view_offset);
                let tr = self.probe().trace_line(pos, test, MASK_NPCSOLID_BRUSHONLY);
                if tr.fraction != 1.0 {
                    cached = NO_NODE;
                }
            }
            if cached != NO_NODE {
                let ok = match filter.as_mut() {
                    Some(f) => f(self, cached as usize).0,
                    None => true,
                };
                if ok {
                    if let (Some(c), Some(cp)) = (self.cache.as_deref_mut(), cache_pos) {
                        c.entries[cp].expiration = now + NEARNODE_CACHE_LIFE;
                    }
                    return cached;
                }
            }
        }
        let ext = if self.caps() & CAP_MOVE_FLY != 0 { MAX_AIR_NODE_LINK_DIST } else { MAX_NODE_LINK_DIST };
        let list = self.list_nodes_in_box(pos, ext, MAX_NEAR_NODES);
        for (id, _) in list {
            if id as i32 == cached {
                continue;
            }
            if !self.can_fit_at_node(id, MASK_NPCSOLID_BRUSHONLY) {
                continue;
            }
            if check_vis {
                let test = add(self.node_pos(id), self.npc.node_view_offset);
                let vis = [pos[0], pos[1], pos[2] + 1.0];
                let tr = self.probe().trace_line(vis, test, MASK_NPCSOLID_BRUSHONLY);
                if tr.fraction != 1.0 {
                    continue;
                }
            }
            if let Some(f) = filter.as_mut() {
                let (valid, cont) = f(self, id);
                if !valid {
                    if !cont {
                        break;
                    }
                    continue;
                }
            }
            if let Some(c) = self.cache.as_deref_mut() {
                c.set(pos, id as i32, hull, now);
            }
            return id as i32;
        }
        if let Some(c) = self.cache.as_deref_mut() {
            c.set(pos, NO_NODE, hull, now);
        }
        NO_NODE
    }

    pub fn is_link_usable(&mut self, link: usize, start: usize) -> bool {
        let lk = &self.net.links[link];
        if lk.info & LINK_OFF != 0 {
            let allow = if lk.dynamic >= 0 { self.net.dynlinks.get(lk.dynamic as usize) } else { None };
            let Some(d) = allow else { return false };
            if d.allow_use.is_empty() {
                return false;
            }
            let matches = d.allow_use.eq_ignore_ascii_case(&self.npc.name) || d.allow_use.eq_ignore_ascii_case(&self.npc.class);
            if d.invert_allow {
                if matches {
                    return false;
                }
            } else if !matches {
                return false;
            }
        }
        let end = lk.dest_of(start);
        let link_moves = lk.moves[self.hull()] as u32;
        let mut mv = link_moves & self.caps();
        let sn = &self.net.nodes[start];
        let en = &self.net.nodes[end];
        if link_moves & CAP_MOVE_JUMP != 0 && mv == 0 && sn.hint >= 0 && en.hint >= 0 {
            let sh = &self.net.hints[sn.hint as usize];
            let eh = &self.net.hints[en.hint as usize];
            if sh.hint_type == 901 && eh.hint_type == 901 && (((sh.spawnflags | eh.spawnflags) & 1) != 0 || sh.pos[2] > eh.pos[2]) && !sn.is_locked(self.npc.now) && (sh.target_node == -1 || sh.target_node == end as i32) {
                mv = CAP_MOVE_JUMP;
            }
        }
        if mv == 0 {
            return false;
        }
        if self.is_unusable_node(end) {
            return false;
        }
        if mv == CAP_MOVE_JUMP {
            let p = self.probe();
            let ep = en.position(self.hull());
            if !p.is_jump_legal(sn.position(self.hull()), ep, ep) {
                return false;
            }
        }
        if lk.info & LINK_STALE_SUGGESTED != 0 && !self.ignore_stale {
            if self.npc.now < lk.stale_expires {
                return false;
            }
            let a = sn.position(self.hull());
            let b = en.position(self.hull());
            let ok = self.check_stale_route(a, b, mv);
            self.stale_checks.push((link, ok));
            if !ok {
                return false;
            }
        }
        true
    }

    pub fn check_stale_route(&self, a: [f32; 3], b: [f32; 3], move_types: u32) -> bool {
        let mut p = self.probe();
        if move_types & CAP_MOVE_GROUND != 0 && !p.move_limit(NAV_GROUND, a, b, MASK_NPCSOLID, -1, 100.0, 0).blocked() {
            return true;
        }
        if move_types & CAP_MOVE_FLY != 0 && !p.move_limit(NAV_FLY, a, b, MASK_NPCSOLID, -1, 100.0, 0).blocked() {
            return true;
        }
        if move_types & CAP_MOVE_JUMP != 0 && !p.move_limit(NAV_JUMP, a, b, MASK_NPCSOLID, -1, 100.0, 0).blocked() {
            return true;
        }
        if move_types & CAP_MOVE_CLIMB != 0 && !p.move_limit(NAV_CLIMB, a, b, MASK_NPCSOLID, -1, 100.0, 0).blocked() {
            return true;
        }
        false
    }

    fn movement_cost(&self, mv: u32, a: [f32; 3], b: [f32; 3]) -> f32 {
        let mut c = len(sub(a, b));
        if mv == CAP_MOVE_JUMP || mv == CAP_MOVE_CLIMB {
            c *= 2.0;
        }
        c
    }

    fn compute_waypoint_type(&self, parent: usize, dest: usize) -> i32 {
        let n = &self.net.nodes[parent];
        for &l in &n.links {
            let lk = &self.net.links[l as usize];
            if lk.dest_of(parent) == dest {
                let lm = lk.moves[self.hull()] as u32;
                let mut bits = lm & self.caps();
                if bits == 0 && lm == CAP_MOVE_JUMP {
                    bits = lm;
                }
                return move_bits_to_nav(bits);
            }
        }
        NAV_NONE
    }

    pub fn find_best_path(&mut self, start: usize, end: usize) -> Option<Vec<Waypoint>> {
        let n = self.net.nodes.len();
        if n == 0 {
            return None;
        }
        let mut g = vec![f32::MAX; n];
        let mut f = vec![0.0f32; n];
        let mut parent = vec![-1i32; n];
        let mut open = vec![false; n];
        let mut closed = vec![false; n];
        g[start] = 0.0;
        f[start] = 0.1 * len(sub(self.node_pos(start), self.node_pos(end)));
        open[start] = true;
        closed[start] = true;
        let mut open_count = 1usize;
        while open_count > 0 {
            let mut best = usize::MAX;
            let mut bf = f32::MAX;
            for i in 0..n {
                if open[i] && f[i] < bf {
                    best = i;
                    bf = f[i];
                }
            }
            if best == usize::MAX {
                break;
            }
            open[best] = false;
            open_count -= 1;
            if self.is_unusable_node(best) {
                continue;
            }
            if best == end {
                return self.make_route_from_parents(&parent, end);
            }
            let links = self.net.nodes[best].links.clone();
            for l in links {
                let l = l as usize;
                if !self.is_link_usable(l, best) {
                    continue;
                }
                let lk = &self.net.links[l];
                let mv = lk.moves[self.hull()] as u32 & self.caps();
                let test = lk.dest_of(best);
                let r1 = self.node_pos(best);
                let r2 = self.node_pos(test);
                let dist = self.movement_cost(mv, r1, r2);
                if dist == f32::MAX {
                    continue;
                }
                let ng = g[best] + dist;
                if !closed[test] || ng < g[test] {
                    parent[test] = best as i32;
                    g[test] = ng;
                    f[test] = ng + len(sub(r2, self.node_pos(end)));
                    closed[test] = true;
                    if !open[test] {
                        open[test] = true;
                        open_count += 1;
                    }
                }
            }
        }
        None
    }

    fn make_route_from_parents(&self, parent: &[i32], end: usize) -> Option<Vec<Waypoint>> {
        let mut out: Vec<Waypoint> = Vec::new();
        let mut cur = end as i32;
        while cur != NO_NODE {
            let prev = parent[cur as usize];
            let dest = if prev != NO_NODE {
                prev as usize
            } else {
                match out.last() {
                    Some(w) => w.node as usize,
                    None => return None,
                }
            };
            let t = self.compute_waypoint_type(cur as usize, dest);
            let nd = &self.net.nodes[cur as usize];
            out.push(Waypoint::new(nd.position(self.hull()), nd.yaw, t, WP_TO_NODE, cur));
            cur = prev;
        }
        out.reverse();
        Some(out)
    }

    fn npc_build_flags(&self, origin: [f32; 3]) -> u32 {
        if self.npc.probe.origin == origin && self.npc.nav_type == NAV_CLIMB {
            return BUILD_CLIMB;
        }
        if self.caps() & CAP_MOVE_FLY != 0 {
            return BUILD_FLY | BUILD_GIVEWAY;
        }
        if self.caps() & CAP_MOVE_GROUND != 0 {
            let mut f = BUILD_GROUND | BUILD_GIVEWAY;
            if self.caps() & CAP_MOVE_JUMP != 0 {
                f |= BUILD_JUMP;
            }
            return f;
        }
        0
    }

    fn create_node_waypoint(&self, id: usize, flags: u32) -> Waypoint {
        let n = &self.net.nodes[id];
        let nav = match n.ntype {
            NODE_CLIMB => NAV_CLIMB,
            NODE_AIR => NAV_FLY,
            _ => NAV_GROUND,
        };
        Waypoint::new(n.position(self.hull()), n.yaw, nav, WP_TO_NODE | flags, id as i32)
    }

    pub fn route_to_node(&mut self, origin: [f32; 3], mut flags: u32, node: usize, tol: f32) -> Option<Vec<Waypoint>> {
        flags |= self.npc_build_flags(origin);
        flags &= !BUILD_GET_CLOSE;
        let np = self.node_pos(node);
        if origin == np {
            return Some(vec![self.create_node_waypoint(node, WP_TO_GOAL)]);
        }
        let mut r = self.build_local_route(origin, np, -1, WP_TO_NODE, node as i32, flags, tol)?;
        if let Some(first) = r.first_mut() {
            first.node = node as i32;
        }
        Some(r)
    }

    pub fn route_from_node(&mut self, origin: [f32; 3], mut flags: u32, node: usize, tol: f32) -> Option<Vec<Waypoint>> {
        flags |= self.npc_build_flags(origin);
        flags |= BUILD_GET_CLOSE;
        let np = self.node_pos(node);
        if origin == np {
            return Some(vec![self.create_node_waypoint(node, WP_TO_GOAL)]);
        }
        let r = self.build_local_route(np, origin, -1, WP_TO_GOAL, NO_NODE, flags, tol);
        if r.is_none() && self.net.nodes[node].ntype == NODE_CLIMB {
            let d = sub(origin, np);
            if d[0] * d[0] + d[1] * d[1] < 32.0 * 32.0 && self.probe().check_stand_position(np, MASK_NPCSOLID_BRUSHONLY) {
                return Some(vec![Waypoint::new(origin, 0.0, NAV_GROUND, WP_TO_GOAL, node as i32)]);
            }
        }
        r
    }

    fn build_simple_route(&mut self, nav: i32, s: [f32; 3], e: [f32; 3], target: i32, end_flags: u32, node: i32, node_type: u8, yaw: f32) -> Option<Vec<Waypoint>> {
        if node == NO_NODE || self.net.nodes[node as usize].ntype == node_type {
            let mt = self.probe().move_limit(nav, s, e, MASK_NPCSOLID, target, 100.0, 0);
            if !mt.blocked() {
                return Some(vec![Waypoint::new(e, yaw, nav, end_flags, node)]);
            }
        }
        None
    }

    fn build_complex_route(&mut self, nav: i32, s: [f32; 3], e: [f32; 3], target: i32, end_flags: u32, node: i32, flags: u32, yaw: f32, tol: f32, max_local: f32) -> Option<Vec<Waypoint>> {
        let total = path_distance(nav, s, e);
        if total < 0.0625 {
            return Some(vec![Waypoint::new(e, yaw, nav, end_flags, node)]);
        }
        let mask = if flags & BUILD_IGNORE_NPCS != 0 { MASK_NPCSOLID_BRUSHONLY } else { MASK_NPCSOLID };
        let check_ground = self.caps() & CAP_SKIP_NAV_GROUND_CHECK == 0;
        if total <= max_local {
            let mt = self.probe().move_limit(nav, s, e, mask, target, if check_ground { 100.0 } else { 0.0 }, 0);
            if !mt.blocked() {
                return Some(vec![Waypoint::new(e, yaw, nav, end_flags, node)]);
            }
            if flags & BUILD_GET_CLOSE != 0 && end_flags & WP_TO_GOAL != 0 && mt.dist_obstructed <= tol {
                return Some(vec![Waypoint::new(e, yaw, nav, end_flags, node)]);
            }
            if flags & BUILD_TRIANG != 0 {
                let total2 = path_distance(nav, s, e);
                if let Some(r) = self.build_triangulation_route(s, e, target, end_flags, node, yaw, total2 - mt.dist_obstructed, nav) {
                    return Some(r);
                }
            }
            if mt.status == AIMR_BLOCKED_NPC && flags & BUILD_GIVEWAY != 0 {
                let mt2 = self.probe().move_limit(nav, s, e, MASK_NPCSOLID_BRUSHONLY, target, if check_ground { 100.0 } else { 0.0 }, 0);
                if !mt2.blocked() && (self.giveway_ok)(mt.obstruction) {
                    return Some(vec![Waypoint::new(e, yaw, nav, end_flags, node)]);
                }
            }
        }
        None
    }

    pub fn build_triangulation_route(&mut self, s: [f32; 3], e: [f32; 3], target: i32, end_flags: u32, node: i32, yaw: f32, dist_to_blocker: f32, nav: i32) -> Option<Vec<Waypoint>> {
        let apex = self.triangulate(nav, s, e, dist_to_blocker, target)?;
        Some(vec![Waypoint::new(apex, 0.0, nav, WP_TO_DETOUR, NO_NODE), Waypoint::new(e, yaw, nav, end_flags, node)])
    }

    fn test_triangulation_route(&self, nav: i32, s: [f32; 3], apex: [f32; 3], e: [f32; 3], target: i32) -> (bool, MoveTrace) {
        let mut p = self.probe();
        let st = p.move_limit(nav, s, apex, MASK_NPCSOLID, target, 100.0, 0);
        if !st.blocked() {
            let et = p.move_limit(nav, apex, e, MASK_NPCSOLID, target, 100.0, 0);
            if !et.blocked() {
                return (true, st);
            }
        }
        (false, st)
    }

    pub fn triangulate(&self, nav: i32, s: [f32; 3], e_in: [f32; 3], dist_to_blocker: f32, target: i32) -> Option<[f32; 3]> {
        if self.npc.efficient {
            return None;
        }
        let (fwd, mut total) = normalize(sub(e_in, s));
        let e;
        if nav != NAV_FLY && total > MAX_TRIANGULATION_DIST {
            e = scale(fwd, MAX_TRIANGULATION_DIST);
            total = MAX_TRIANGULATION_DIST;
            let mut p = self.probe();
            if p.move_limit(nav, e, e_in, MASK_NPCSOLID, target, 100.0, 0).blocked() {
                return None;
            }
        } else {
            e = e_in;
        }
        let (up, perp) = if 1.0 - fwd[2].abs() > 1e-3 {
            let up = [0.0, 0.0, 1.0];
            ([0.0, 0.0, 1.0], [fwd[1] * up[2] - fwd[2] * up[1], fwd[2] * up[0] - fwd[0] * up[2], fwd[0] * up[1] - fwd[1] * up[0]])
        } else {
            ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0])
        };
        let size_x = 0.5 * hull_length(self.hull());
        let size_z = 0.5 * hull_height(self.hull());
        let mut apex_dist = dist_to_blocker + size_x;
        if apex_dist > total {
            apex_dist = total;
        }
        let mut delta = [scale(perp, size_x), [0.0; 3]];
        let center = add(s, scale(fwd, apex_dist));
        let mut apex = [sub(center, delta[0]), add(center, delta[0]), [0.0; 3], [0.0; 3]];
        delta[0] = scale(delta[0], 2.0);
        let mut ad = [apex_dist; 4];
        let mut num = 2usize;
        if nav == NAV_FLY {
            delta[1] = scale(up, 3.0 * size_z);
            apex[2] = sub(center, delta[1]);
            apex[3] = add(center, delta[1]);
            num = 4;
        }
        for _ in 0..2 {
            for j in (0..num).rev() {
                let (ok, mt) = self.test_triangulation_route(nav, s, apex[j], e, target);
                if ok {
                    return Some(apex[j]);
                }
                if mt.blocked() {
                    let to_obs = sub(mt.end, s);
                    let d_obs = dot(to_obs, fwd);
                    let mut nd = ad[j];
                    if ad[j] > d_obs {
                        nd = d_obs;
                    }
                    apex[j] = add(apex[j], scale(fwd, nd - ad[j]));
                    ad[j] = nd;
                }
                if j & 1 != 0 {
                    apex[j] = add(apex[j], delta[j >> 1]);
                } else {
                    apex[j] = sub(apex[j], delta[j >> 1]);
                }
            }
        }
        None
    }

    pub fn build_local_route(&mut self, s: [f32; 3], e: [f32; 3], target: i32, end_flags: u32, node: i32, flags: u32, tol: f32) -> Option<Vec<Waypoint>> {
        let yaw = if node != NO_NODE { self.net.nodes[node as usize].yaw } else { 0.0 };
        if flags & BUILD_GROUND != 0 {
            if let Some(r) = self.build_complex_route(NAV_GROUND, s, e, target, end_flags, node, flags, yaw, tol, MAX_LOCAL_NAV_DIST_GROUND) {
                return Some(r);
            }
        }
        if flags & BUILD_FLY != 0 {
            if let Some(r) = self.build_complex_route(NAV_FLY, s, e, target, end_flags, node, flags, yaw, tol, MAX_LOCAL_NAV_DIST_FLY) {
                return Some(r);
            }
        }
        if flags & BUILD_JUMP != 0 && self.caps() & CAP_MOVE_JUMP != 0 {
            if let Some(r) = self.build_simple_route(NAV_JUMP, s, e, target, end_flags, node, NODE_GROUND, yaw) {
                return Some(r);
            }
        }
        if flags & BUILD_CLIMB != 0 && self.caps() & CAP_MOVE_CLIMB != 0 {
            if let Some(r) = self.build_simple_route(NAV_CLIMB, s, e, target, end_flags, node, NODE_CLIMB, yaw) {
                return Some(r);
            }
        }
        None
    }

    fn build_nearest_node_route(&mut self, goal: [f32; 3], to_node: bool, flags: u32, tol: f32) -> (i32, Option<Vec<Waypoint>>) {
        let move_types = flags & (BUILD_GROUND | BUILD_FLY | BUILD_JUMP | BUILD_CLIMB);
        let mut tries = 0i32;
        let mut route: Option<Vec<Waypoint>> = None;
        let mut f = |pf: &mut Self, id: usize| -> (bool, bool) {
            let node = &pf.net.nodes[id];
            let mut stale = 0;
            if !pf.ignore_stale {
                for &l in &node.links {
                    let lk = &pf.net.links[l as usize];
                    if lk.info & (LINK_STALE_SUGGESTED | LINK_OFF) != 0 || (lk.moves[pf.hull()] as u32 & move_types) == 0 {
                        stale += 1;
                    }
                }
            }
            if stale > 0 && stale == node.links.len() {
                return (false, route.is_none() && tries < MAX_NODE_TRIES);
            }
            let bf = if tries < MAX_TRIANGULATIONS { BUILD_IGNORE_NPCS | BUILD_TRIANG } else { BUILD_IGNORE_NPCS };
            route = if to_node { pf.route_to_node(goal, bf, id, tol) } else { pf.route_from_node(goal, bf, id, tol) };
            tries += 1;
            let ok = route.is_some();
            (ok, route.is_none() && tries < MAX_NODE_TRIES)
        };
        let id = self.nearest_node_to_point(goal, true, Some(&mut f));
        (id, route)
    }

    pub fn build_node_route(&mut self, s: [f32; 3], e: [f32; 3], flags: u32, tol: f32) -> Option<Vec<Waypoint>> {
        if self.net.nodes.is_empty() {
            return None;
        }
        let (src, src_route) = self.build_nearest_node_route(s, true, flags, tol);
        let mut src_route = src_route?;
        let (dst, dst_route) = self.build_nearest_node_route(e, false, flags, tol);
        let dst_route = dst_route?;
        if src == dst {
            src_route.extend(dst_route);
            return Some(src_route);
        }
        if src < 0 || dst < 0 || !self.net.is_connected(src as usize, dst as usize) {
            return None;
        }
        let path = self.find_best_path(src as usize, dst as usize)?;
        src_route.extend(path);
        src_route.extend(dst_route);
        Some(src_route)
    }

    pub fn build_route(&mut self, s: [f32; 3], e: [f32; 3], target: i32, tol: f32, cur_nav: i32, local_within_tol: bool, no_local: bool) -> Option<Vec<Waypoint>> {
        let mut flags = 0u32;
        let mut try_local = !no_local;
        if cur_nav == NAV_CLIMB {
            flags = BUILD_CLIMB;
            try_local = false;
        } else if self.caps() & (CAP_MOVE_FLY | CAP_MOVE_SWIM) != 0 {
            flags = BUILD_FLY | BUILD_GIVEWAY | BUILD_TRIANG;
        } else if self.caps() & CAP_MOVE_GROUND != 0 {
            flags = BUILD_GROUND | BUILD_GIVEWAY | BUILD_TRIANG;
            if self.caps() & CAP_MOVE_JUMP != 0 {
                flags |= BUILD_JUMP;
            }
        }
        if local_within_tol {
            flags |= BUILD_GET_CLOSE;
        }
        let mut r = None;
        if try_local {
            r = self.build_local_route(s, e, target, WP_TO_GOAL, NO_NODE, flags, tol);
        }
        if r.is_none() {
            r = self.build_node_route(s, e, flags, tol);
        }
        self.ignore_stale = false;
        r
    }

    pub fn build_obb_avoidance_route(&mut self, s: [f32; 3], e: [f32; 3], obstruction: i32, target: i32, nav: i32) -> Option<Vec<Waypoint>> {
        let (origin, ang, mins, maxs) = self.w.ent_obb(obstruction)?;
        let (f, r, u) = angle_vectors(ang);
        let to_local = |p: [f32; 3]| {
            let d = sub(p, origin);
            [dot(d, f), -dot(d, r), dot(d, u)]
        };
        let lp = to_local(e);
        if lp[0] >= mins[0] && lp[0] <= maxs[0] && lp[1] >= mins[1] && lp[1] <= maxs[1] && lp[2] >= mins[2] && lp[2] <= maxs[2] {
            return None;
        }
        let size = sub(maxs, mins);
        let width = self.npc.probe.hull_width() * 0.5;
        let px = width / size[0];
        let py = width / size[1];
        let to_world = |n: [f32; 3]| {
            let l = [mins[0] + n[0] * size[0], mins[1] + n[1] * size[1], mins[2] + n[2] * size[2]];
            add(add(add(origin, scale(f, l[0])), scale(r, -l[1])), scale(u, l[2]))
        };
        let pts = [to_world([-px, 1.0 + py, 0.25]), to_world([1.0 + px, 1.0 + py, 0.25]), to_world([1.0 + px, -py, 0.25]), to_world([-px, -py, 0.25])];
        let closest = |p: [f32; 3]| {
            let mut best = 0;
            let mut bd = f32::MAX;
            for (i, q) in pts.iter().enumerate() {
                let d = sub(*q, p);
                let dd = dot(d, d);
                if dd < bd {
                    bd = dd;
                    best = i;
                }
            }
            best
        };
        let sp = closest(s);
        let ep = closest(e);
        if sp == ep {
            return None;
        }
        let dir = shortest_direction(s, sp, ep, &pts);
        if let Some(r) = self.build_route_through_points(&pts, dir, sp, ep, nav, target) {
            return Some(r);
        }
        self.build_route_through_points(&pts, -dir, sp, ep, nav, target)
    }

    fn build_route_through_points(&mut self, pts: &[[f32; 3]; 4], dir: i32, si: usize, ei: usize, nav: i32, target: i32) -> Option<Vec<Waypoint>> {
        let n = pts.len() as i32;
        let mut p = self.probe();
        if p.move_limit(nav, self.npc.probe.origin, pts[si], MASK_NPCSOLID, target, 100.0, 0).blocked() {
            return None;
        }
        let mut out: Vec<Waypoint> = Vec::new();
        let mut cur = si as i32;
        let mut guard = 0;
        while guard < n {
            guard += 1;
            let mut next = cur + dir;
            if next > n - 1 {
                next = 0;
            } else if next < 0 {
                next = n - 1;
            }
            if p.move_limit(nav, pts[cur as usize], pts[next as usize], MASK_NPCSOLID, target, 100.0, 0).blocked() {
                return None;
            }
            let flags = if out.is_empty() { WP_TO_DETOUR } else { WP_TO_DETOUR | WP_DONT_SIMPLIFY };
            out.push(Waypoint::new(pts[cur as usize], 0.0, nav, flags, NO_NODE));
            if next as usize == ei {
                out.push(Waypoint::new(pts[ei], 0.0, nav, WP_TO_DETOUR, NO_NODE));
                break;
            }
            cur = next;
        }
        if out.is_empty() {
            None
        } else {
            Some(out)
        }
    }
}

fn shortest_direction(s: [f32; 3], sp: usize, ep: usize, pts: &[[f32; 3]; 4]) -> i32 {
    let n = pts.len() as i32;
    let next_of = |i: i32, d: i32| {
        let k = i + d;
        if k > n - 1 {
            0
        } else if k < 0 {
            n - 1
        } else {
            k
        }
    };
    let d2 = |a: [f32; 3], b: [f32; 3]| {
        let d = sub(a, b);
        dot(d, d)
    };
    let cur = sp as i32;
    let mut next = next_of(sp as i32, 1);
    let start = d2(s, pts[sp]);
    let mut dist = start;
    for _ in 0..n {
        dist += d2(pts[cur as usize], pts[next as usize]);
        if next as usize == ep {
            break;
        }
        next = next_of(next, 1);
    }
    let best = dist;
    dist = start;
    next = next_of(sp as i32, -1);
    for _ in 0..n {
        dist += d2(pts[cur as usize], pts[next as usize]);
        if dist > best {
            break;
        }
        if next as usize == ep {
            return -1;
        }
        next = next_of(next, -1);
    }
    1
}

pub fn angle_vectors(a: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (sp, cp) = a[0].to_radians().sin_cos();
    let (sy, cy) = a[1].to_radians().sin_cos();
    let (sr, cr) = a[2].to_radians().sin_cos();
    let f = [cp * cy, cp * sy, -sp];
    let r = [-sr * sp * cy + cr * sy, -sr * sp * sy - cr * cy, -sr * cp];
    let u = [cr * sp * cy + sr * sy, cr * sp * sy - sr * cy, cr * cp];
    (f, r, u)
}

pub fn move_bits_to_nav(bits: u32) -> i32 {
    match bits {
        CAP_MOVE_GROUND => NAV_GROUND,
        CAP_MOVE_FLY => NAV_FLY,
        CAP_MOVE_CLIMB => NAV_CLIMB,
        CAP_MOVE_JUMP => NAV_JUMP,
        _ => NAV_NONE,
    }
}

pub struct SimplifyParams {
    pub scan_dist: f32,
    pub radius: f32,
    pub increment: f32,
    pub max_samples: i32,
}

pub const FULL_SCAN: SimplifyParams = SimplifyParams { scan_dist: 32.0 * 12.0, radius: 12.0 * 12.0, increment: 3.0 * 12.0, max_samples: 4 };
pub const QUICK_SCAN: SimplifyParams = SimplifyParams { scan_dist: 12.0 * 12.0 - 0.1, radius: 12.0 * 12.0, increment: 0.5 * 12.0, max_samples: 1 };

pub struct Simplifier<'a, 'b> {
    pub pf: &'b mut Pathfinder<'a>,
    pub origin: [f32; 3],
    pub nav: i32,
    pub forced: bool,
    pub target: i32,
    pub goal_tol: f32,
}

impl<'a, 'b> Simplifier<'a, 'b> {
    fn should_attempt(&self, path: &[Waypoint], pos: [f32; 3]) -> bool {
        if self.forced {
            return true;
        }
        let mut a = sub(pos, self.origin);
        a[2] = 0.0;
        let (a, _) = normalize(a);
        let mut b = sub(path[0].pos, self.origin);
        b[2] = 0.0;
        let (b, _) = normalize(b);
        a[0] * b[0] + a[1] * b[1] > 0.766
    }

    fn should_simplify_to(&mut self, passed_detour: bool, pos: [f32; 3]) -> bool {
        let mut flags = AIMLF_QUICK_REJECT;
        if !passed_detour {
            flags |= AIMLF_IGNORE_TRANSIENTS;
        }
        let mut p = Probe::new(self.pf.w, self.pf.npc.probe);
        let mt = p.move_limit(self.nav, self.origin, pos, MASK_NPCSOLID, self.target, 100.0, flags);
        !mt.blocked()
    }

    fn insert(path: &mut Vec<Waypoint>, seg: usize, point: [f32; 3]) {
        if point != path[seg].pos {
            let nav = path[seg].nav;
            path.drain(0..=seg);
            path.insert(0, Waypoint::new(point, 0.0, nav, 0, NO_NODE));
        } else {
            path.drain(0..seg);
        }
    }

    fn scan_rec(&mut self, path: &mut Vec<Waypoint>, p: &SimplifyParams, cur: usize, cur_point: [f32; 3], mut remaining: f32, skip: bool, mut passed: bool, tests: &mut i32) -> bool {
        if !passed {
            passed = path[cur].flags & WP_TO_DETOUR != 0;
        }
        if remaining > 0.0 && is_reducible(path, cur) {
            let next = path[cur + 1].pos;
            let to_next = path_distance(self.nav, cur_point, next);
            let (rec, next_point);
            if to_next < p.increment * 1.10 {
                next_point = next;
                remaining -= to_next;
                rec = cur + 1;
            } else {
                let (off, _) = normalize(sub(next, path[cur].pos));
                next_point = add(cur_point, scale(off, p.increment));
                remaining -= p.increment;
                rec = cur;
            }
            let skip_next = path_distance(self.nav, self.origin, next_point) > p.radius + 0.1;
            if self.scan_rec(path, p, rec, next_point, remaining, skip_next, passed, tests) {
                return true;
            }
        }
        if !skip && *tests < p.max_samples && self.should_attempt(path, cur_point) {
            *tests += 1;
            if self.should_simplify_to(passed, cur_point) {
                Self::insert(path, cur, cur_point);
                return true;
            }
        }
        false
    }

    pub fn forward_scan(&mut self, path: &mut Vec<Waypoint>, p: &SimplifyParams) -> bool {
        if path.is_empty() {
            return false;
        }
        let remaining = p.scan_dist - path_distance(self.nav, self.origin, path[0].pos);
        if remaining < 0.1 {
            return false;
        }
        let mut tests = 0;
        let start = path[0].pos;
        self.scan_rec(path, p, 0, start, remaining, true, false, &mut tests)
    }

    pub fn forward(&mut self, path: &mut Vec<Waypoint>, max_dist: f32) -> bool {
        if path.len() < 2 {
            return false;
        }
        let mut params = SimplifyParams { scan_dist: FULL_SCAN.scan_dist, radius: FULL_SCAN.radius, increment: FULL_SCAN.increment, max_samples: FULL_SCAN.max_samples };
        if max_dist > params.radius {
            let ratio = max_dist / params.radius;
            params.radius = max_dist;
            params.scan_dist *= ratio;
            params.increment *= ratio;
        }
        if self.forward_scan(path, &params) {
            return true;
        }
        let next = path[1].pos;
        let detour = path[0].flags & WP_TO_DETOUR != 0;
        if self.should_attempt(path, next) && path_distance(self.nav, self.origin, next) < params.scan_dist && self.should_simplify_to(detour, next) {
            path.remove(0);
            return true;
        }
        false
    }

    pub fn backtrack(&mut self, path: &mut Vec<Waypoint>) -> bool {
        if path.len() < 2 {
            return false;
        }
        let (c, n) = (path[0], path[1]);
        if n.flags & WP_TO_NODE != 0 && n.nav == NAV_GROUND && c.nav == NAV_GROUND && c.flags & WP_TO_NODE != 0 {
            let mut first_to_me = sub(self.origin, c.pos);
            let (mut first_to_next, _) = normalize(sub(n.pos, c.pos));
            first_to_me[2] = 0.0;
            first_to_next[2] = 0.0;
            let first_dist = len(first_to_me);
            let proj = dot(first_to_me, first_to_next);
            if proj > 0.5 * first_dist {
                let target = add(c.pos, scale(first_to_next, proj));
                let caps = self.pf.npc.caps;
                let mut bf = 0;
                if caps & CAP_MOVE_GROUND != 0 {
                    bf |= BUILD_GROUND;
                }
                if caps & CAP_MOVE_JUMP != 0 {
                    bf |= BUILD_JUMP;
                }
                let tol = self.goal_tol;
                let Some(mut r1) = self.pf.build_local_route(self.origin, target, self.target, WP_TO_DETOUR, NO_NODE, bf, tol) else { return false };
                let Some(r2) = self.pf.build_local_route(target, n.pos, self.target, WP_TO_DETOUR, NO_NODE, bf, tol) else { return false };
                r1.extend(r2);
                r1.extend_from_slice(&path[2..]);
                *path = r1;
                return true;
            }
        }
        false
    }

    pub fn simplify(&mut self, path: &mut Vec<Waypoint>, full: bool, first: bool, scan_dist: f32) -> bool {
        if self.nav != NAV_GROUND && self.nav != NAV_FLY {
            return false;
        }
        if !is_reducible(path, 0) {
            return false;
        }
        self.forced = first;
        if full {
            if self.forward(path, scan_dist) {
                return true;
            }
            if self.backtrack(path) {
                return true;
            }
            return self.forward_scan(path, &QUICK_SCAN);
        }
        self.forward_scan(path, &QUICK_SCAN)
    }
}
