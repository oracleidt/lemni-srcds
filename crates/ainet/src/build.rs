use crate::hull::*;
use crate::net::*;
use crate::probe::*;
use rayon::prelude::*;

pub struct MapEnt<'a> {
    pub kv: &'a [(String, String)],
}

impl<'a> MapEnt<'a> {
    pub fn get(&self, key: &str) -> Option<&'a str> {
        self.kv.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
    }
    pub fn int(&self, key: &str) -> i32 {
        self.get(key).map(atoi).unwrap_or(0)
    }
    pub fn float(&self, key: &str) -> f32 {
        self.get(key).map(atof).unwrap_or(0.0)
    }
    pub fn vec(&self, key: &str) -> [f32; 3] {
        let mut out = [0.0; 3];
        if let Some(s) = self.get(key) {
            for (i, p) in s.split_whitespace().take(3).enumerate() {
                out[i] = atof(p);
            }
        }
        out
    }
}

fn atoi(s: &str) -> i32 {
    let s = s.trim_start();
    let mut end = 0;
    for (i, c) in s.char_indices() {
        if c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+')) {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    s[..end].parse().unwrap_or(0)
}

fn atof(s: &str) -> f32 {
    let s = s.trim_start();
    let mut end = 0;
    let b = s.as_bytes();
    let mut seen_e = false;
    for i in 0..b.len() {
        let c = b[i] as char;
        let ok = c.is_ascii_digit() || c == '.' || ((c == '-' || c == '+') && (i == 0 || b[i - 1] == b'e' || b[i - 1] == b'E')) || ((c == 'e' || c == 'E') && !seen_e && i > 0);
        if !ok {
            break;
        }
        if c == 'e' || c == 'E' {
            seen_e = true;
        }
        end = i + 1;
    }
    let mut t = &s[..end];
    while !t.is_empty() && t.parse::<f32>().is_err() {
        t = &t[..t.len() - 1];
    }
    t.parse().unwrap_or(0.0)
}

pub fn is_node_class(c: &str) -> bool {
    matches!(c, "info_node" | "info_node_hint" | "info_node_air" | "info_node_air_hint" | "info_node_climb")
}

fn make_hint(e: &MapEnt, node: i32) -> Hint {
    let mut min_state = e.int("MinimumState");
    let mut max_state = e.int("MaximumState");
    if min_state == 0 {
        min_state = 1;
    }
    if max_state == 0 {
        max_state = 3;
    }
    let fov = if e.get("nodeFOV").is_some() { e.float("nodeFOV") } else { 360.0 };
    Hint {
        name: e.get("targetname").unwrap_or("").to_string(),
        pos: e.vec("origin"),
        yaw: e.vec("angles")[1],
        hint_type: e.int("hinttype"),
        group: e.get("Group").unwrap_or("").to_string(),
        activity: e.get("hintactivity").unwrap_or("").to_string(),
        node,
        wc_id: e.int("nodeid"),
        target_wc: e.int("TargetNode"),
        target_node: -1,
        disabled: e.int("StartHintDisabled") != 0,
        ignore_facing: e.int("IgnoreFacing"),
        min_state,
        max_state,
        fov,
        spawnflags: e.int("spawnflags"),
        owner: -1,
        next_use: 0.0,
    }
}

pub fn collect(ents: &[MapEnt]) -> (Network, usize) {
    let mut net = Network::default();
    let mut count = 0i32;
    for e in ents {
        let class = e.get("classname").unwrap_or("");
        match class {
            "info_hint" => {
                if e.int("hinttype") != 0 {
                    net.hints.push(make_hint(e, NO_NODE));
                }
            }
            "info_node_link" => {
                net.dynlinks.push(DynLink {
                    name: e.get("targetname").unwrap_or("").to_string(),
                    start_wc: e.int("startnode"),
                    end_wc: e.int("endnode"),
                    on: e.int("initialstate") != 0,
                    allow_use: e.get("AllowUse").unwrap_or("").to_string(),
                    invert_allow: false,
                    link: -1,
                });
            }
            c if is_node_class(c) => {
                if c == "info_node_hint" || c == "info_node_air_hint" {
                    if e.int("hinttype") != 0 || e.get("Group").is_some_and(|g| !g.is_empty()) || e.get("targetname").is_some_and(|g| !g.is_empty()) {
                        net.hints.push(make_hint(e, count));
                    }
                }
                count += 1;
            }
            _ => {}
        }
    }
    (net, count as usize)
}

pub fn create_nodes(net: &mut Network, ents: &[MapEnt]) {
    for e in ents {
        let class = e.get("classname").unwrap_or("");
        if !is_node_class(class) {
            continue;
        }
        let id = net.add_node(e.vec("origin"), e.vec("angles")[1]);
        net.wc_ids[id] = e.int("nodeid");
        net.nodes[id].ntype = match class {
            "info_node_air" | "info_node_air_hint" => NODE_AIR,
            "info_node_climb" => NODE_CLIMB,
            _ => NODE_GROUND,
        };
        net.nodes[id].info = (e.int("spawnflags") as u32) << NODE_ENT_FLAGS_SHIFT;
    }
}

pub struct BuildReport {
    pub nodes: usize,
    pub links: usize,
    pub fallen: usize,
    pub climb_added: usize,
}

struct Builder<'a> {
    w: &'a dyn AiWorld,
    gravity: f32,
}

impl<'a> Builder<'a> {
    fn probe(&self, hull: usize) -> Probe<'a> {
        Probe::new(self.w, ProbeCfg::test_hull(hull, self.gravity))
    }

    fn trace(&self, s: [f32; 3], e: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> Trace {
        self.w.trace(s, e, mins, maxs, mask, &[])
    }

    fn init_ground_position(&self, n: &mut Node) {
        if n.info & NODE_DONT_DROP != 0 {
            return;
        }
        for h in 0..NUM_HULLS {
            let mins = HULLS[h].mins;
            let mut maxs = HULLS[h].maxs;
            maxs[2] = mins[2];
            let mut o = n.origin;
            o[2] += 0.1;
            o[2] -= mins[2];
            let tr = self.trace(o, [o[0], o[1], o[2] - 384.0], mins, maxs, MASK_NPCSOLID_BRUSHONLY);
            n.voffset[h] = if !tr.startsolid { tr.endpos[2] - n.origin[2] + 0.1 } else { -mins[2] + 0.1 };
        }
    }

    fn floor_z(&self, o: [f32; 3]) -> f32 {
        let tr = self.trace(o, [o[0], o[1], o[2] - 384.0], [0.0; 3], [0.0; 3], MASK_NPCSOLID_BRUSHONLY);
        tr.endpos[2]
    }

    fn init_climb_position(&self, net: &mut Network, id: usize, added: &mut usize) {
        if net.nodes[id].info & NODE_CLIMB_EXIT != 0 {
            return;
        }
        let on_ladder = net.nodes[id].position(HULL_SMALL_CENTERED);
        let tr = self.trace(on_ladder, [on_ladder[0], on_ladder[1], on_ladder[2] - 37.0], HULLS[HULL_SMALL_CENTERED].mins, HULLS[HULL_SMALL_CENTERED].maxs, MASK_NPCSOLID_BRUSHONLY);
        if !tr.startsolid && tr.fraction != 1.0 {
            net.nodes[id].info = NODE_CLIMB_BOTTOM;
            let mut n = net.nodes[id].clone();
            self.init_ground_position(&mut n);
            net.nodes[id].voffset = n.voffset;
            return;
        }
        let checks = [NODE_CLIMB_OFF_FORWARD, NODE_CLIMB_OFF_LEFT, NODE_CLIMB_OFF_RIGHT];
        let mut exits = 0;
        for c in checks {
            net.nodes[id].info = c;
            let origin = net.nodes[id].position(HULL_SMALL_CENTERED);
            let tr = self.trace(on_ladder, origin, [0.0; 3], [0.0; 3], MASK_NPCSOLID_BRUSHONLY);
            if !tr.startsolid && tr.fraction == 1.0 {
                let fz = self.floor_z(origin);
                if (net.nodes[id].origin[2] - fz).abs() < 36.0 {
                    let (o, yaw) = (net.nodes[id].origin, net.nodes[id].yaw);
                    let nid = net.add_node(o, yaw);
                    *added += 1;
                    net.nodes[nid].ntype = NODE_CLIMB;
                    net.nodes[nid].info = c;
                    let mut n = net.nodes[nid].clone();
                    self.init_ground_position(&mut n);
                    net.nodes[nid].voffset = n.voffset;
                    if exits == 0 {
                        net.nodes[id].voffset = n.voffset;
                    }
                    exits += 1;
                }
            }
        }
        net.nodes[id].info = NODE_CLIMB_ON;
    }

    fn visible(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        let clear = |s: [f32; 3], e: [f32; 3]| {
            let t = self.trace(s, e, [0.0; 3], [0.0; 3], MASK_NPCWORLDSTATIC);
            !t.startsolid && t.fraction == 1.0
        };
        let up = |p: [f32; 3]| [p[0], p[1], p[2] + 70.0];
        clear(a, b) || clear(up(a), up(b)) || clear(up(a), b) || clear(a, up(b))
    }

    fn can_fit_at_node(&self, n: &Node, hull: usize) -> bool {
        let p = self.probe(hull);
        let pos = n.position(hull);
        if n.ntype == NODE_GROUND && !p.check_stand_position(pos, MASK_NPCWORLDSTATIC) {
            return false;
        }
        if n.ntype == NODE_CLIMB && n.info & (NODE_CLIMB_BOTTOM | NODE_CLIMB_EXIT) != 0 && !p.check_stand_position(pos, MASK_NPCWORLDSTATIC) {
            return false;
        }
        if !p.can_fit_at_position(pos, MASK_NPCWORLDSTATIC) {
            let mut up = pos;
            up[2] += 18.0;
            if !p.can_fit_at_position(up, MASK_NPCWORLDSTATIC) {
                return false;
            }
        }
        true
    }

    fn compute_connection(&self, src: &Node, dst: &Node, hull: usize, fit: &[[bool; NUM_HULLS]], si: usize, di: usize) -> u8 {
        let hb = hull_bit(hull) << NODE_ENT_FLAGS_SHIFT;
        if src.info & hb == 0 && !fit[si][hull] {
            return 0;
        }
        if dst.info & hb == 0 && !fit[di][hull] {
            return 0;
        }
        let mins = HULLS[hull].mins;
        let maxs = HULLS[hull].maxs;
        let mut result = 0u32;
        if src.ntype == NODE_AIR || dst.ntype == NODE_AIR {
            if src.ntype == NODE_AIR && dst.ntype == NODE_AIR {
                let tr = self.trace(src.origin, dst.origin, mins, maxs, MASK_NPCWORLDSTATIC);
                if !tr.startsolid && tr.fraction == 1.0 {
                    result |= CAP_MOVE_FLY;
                }
            }
        } else if src.ntype == NODE_CLIMB && dst.ntype == NODE_CLIMB {
            let sp = src.position(hull);
            let dp = dst.position(hull);
            if src.origin == dst.origin {
                let tr = self.trace(sp, dp, mins, maxs, MASK_NPCWORLDSTATIC);
                if !tr.startsolid && tr.fraction == 1.0 {
                    result |= CAP_MOVE_CLIMB;
                }
            } else {
                let yv = |y: f32| {
                    let r = y.to_radians();
                    [r.cos(), r.sin(), 0.0]
                };
                if !in_line_for_climb(sp, yv(src.yaw), dp, yv(dst.yaw)) {
                    return 0;
                }
                let tr = self.trace(sp, dp, mins, maxs, MASK_NPCWORLDSTATIC);
                if !tr.startsolid && tr.fraction == 1.0 {
                    result |= CAP_MOVE_CLIMB;
                }
            }
        } else if src.ntype == NODE_GROUND || dst.ntype == NODE_GROUND {
            let sp = src.position(hull);
            let dp = dst.position(hull);
            let mut p = self.probe(hull);
            let mut stand_failed = false;
            let mut walk_failed = true;
            if !p.check_stand_position(sp, MASK_NPCWORLDSTATIC) {
                stand_failed = true;
            }
            if !p.check_stand_position(dp, MASK_NPCWORLDSTATIC) {
                stand_failed = true;
            }
            if !stand_failed {
                let mut mt = MoveTrace { status: 0, end: sp, dist_obstructed: 0.0, total_dist: 0.0, obstruction: -1, hit_normal: [0.0; 3], step_up: 0.0, jump_vel: [0.0; 3] };
                walk_failed = !p.test_ground_move(sp, dp, MASK_NPCWORLDSTATIC, 100.0, AITGM_IGNORE_INITIAL_STAND_POS, &mut mt);
            }
            if !walk_failed && !stand_failed {
                result |= CAP_MOVE_GROUND;
            }
            if !stand_failed && walk_failed && src.ntype == NODE_GROUND && dst.ntype == NODE_GROUND {
                let can_dest = p.is_jump_legal(sp, dp, dp);
                let can_src = p.is_jump_legal(dp, sp, sp);
                if can_dest || can_src {
                    let mut legal = false;
                    let t = p.move_limit(NAV_JUMP, sp, dp, MASK_NPCWORLDSTATIC, -1, 100.0, AIMLF_DEFAULT);
                    if !t.blocked() {
                        legal = true;
                    }
                    let t = p.move_limit(NAV_JUMP, dp, sp, MASK_NPCWORLDSTATIC, -1, 100.0, AIMLF_DEFAULT);
                    if !t.blocked() {
                        legal = true;
                    }
                    if legal {
                        result |= CAP_MOVE_JUMP;
                    }
                }
            }
        }
        result as u8
    }
}

fn dist_to_line_2d(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-12 {
        return ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2)).sqrt();
    }
    let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2;
    let (cx, cy) = (a[0] + t * dx, a[1] + t * dy);
    ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt()
}

fn in_line_for_climb(sp: [f32; 3], sf: [f32; 3], dp: [f32; 3], df: [f32; 3]) -> bool {
    if 1.0 - dot(sf, df) > 0.01 {
        return false;
    }
    if dist_to_line_2d(dp, sp, add(sp, sf)) > 0.01 {
        return false;
    }
    let (d, _) = normalize(sub(sp, dp));
    let c = dot(sf, d).abs();
    let ladder_stairs = 0.4472;
    !(c > 0.05 && (c - ladder_stairs).abs() > 0.05)
}

fn same(a: [f32; 3], b: [f32; 3]) -> bool {
    a == b
}

pub fn build(net: &mut Network, w: &dyn AiWorld, gravity: f32) -> BuildReport {
    let b = Builder { w, gravity };
    let mut added = 0usize;
    let n0 = net.nodes.len();
    {
        let ground: Vec<(usize, Node)> = (0..n0)
            .into_par_iter()
            .filter(|&i| net.nodes[i].ntype == NODE_GROUND)
            .map(|i| {
                let mut n = net.nodes[i].clone();
                b.init_ground_position(&mut n);
                (i, n)
            })
            .collect();
        for (i, n) in ground {
            net.nodes[i].voffset = n.voffset;
            if net.nodes[i].voffset[HULL_SMALL_CENTERED] < -100.0 {
                net.nodes[i].info |= NODE_FALLEN;
            }
        }
    }
    for i in 0..n0 {
        if net.nodes[i].ntype == NODE_CLIMB {
            b.init_climb_position(net, i, &mut added);
        }
    }
    let n = net.nodes.len();
    let mut nb: Vec<Vec<bool>> = vec![vec![false; n]; n];
    let mut did = vec![false; n];
    for i in 0..n {
        nb[i].iter_mut().for_each(|x| *x = false);
        if net.nodes[i].ntype != NODE_DELETED {
            let src = net.nodes[i].position(HULL_SMALL_CENTERED);
            let mut candidates = Vec::new();
            for j in 0..n {
                if j == i {
                    nb[i][j] = true;
                    continue;
                }
                if same(net.nodes[j].origin, net.nodes[i].origin) && net.nodes[j].ntype != NODE_CLIMB {
                    net.nodes[j].ntype = NODE_DELETED;
                    continue;
                }
                if net.nodes[j].ntype == NODE_DELETED {
                    continue;
                }
                if did[j] {
                    if nb[j][i] {
                        nb[i][j] = true;
                    }
                    continue;
                }
                let d = sub(net.nodes[j].origin, net.nodes[i].origin);
                let d2 = dot(d, d);
                let maxd = if net.nodes[j].ntype == NODE_AIR { MAX_AIR_NODE_LINK_DIST } else { MAX_NODE_LINK_DIST };
                if d2 > maxd * maxd {
                    continue;
                }
                candidates.push(j);
            }
            let netr = &*net;
            let vis: Vec<(usize, bool)> = candidates.par_iter().map(|&j| (j, b.visible(src, netr.nodes[j].position(HULL_SMALL_CENTERED)))).collect();
            for (j, v) in vis {
                if v {
                    nb[i][j] = true;
                }
            }
            prune_neighbors(net, &mut nb[i], i);
        } else {
            nb[i][i] = false;
        }
        did[i] = true;
    }
    for d in net.dynlinks.clone() {
        if let (Some(a), Some(c)) = (net.node_by_wc(d.start_wc), net.node_by_wc(d.end_wc)) {
            if a < n && c < n {
                nb[a][c] = true;
                nb[c][a] = true;
            }
        }
    }
    for nd in &mut net.nodes {
        nd.links.clear();
    }
    net.links.clear();
    let fit: Vec<[bool; NUM_HULLS]> = {
        let netr = &*net;
        (0..n)
            .into_par_iter()
            .map(|i| {
                let mut f = [false; NUM_HULLS];
                for h in 0..NUM_HULLS {
                    f[h] = b.can_fit_at_node(&netr.nodes[i], h);
                }
                f
            })
            .collect()
    };
    let conn_of = |netr: &Network, s: usize, d: usize| -> [u8; NUM_HULLS] {
        let mut m = [0u8; NUM_HULLS];
        if netr.nodes[s].info & NODE_FALLEN != 0 || netr.nodes[d].info & NODE_FALLEN != 0 {
            return m;
        }
        for h in 0..NUM_HULLS {
            m[h] = b.compute_connection(&netr.nodes[s], &netr.nodes[d], h, &fit, s, d);
        }
        m
    };
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            if nb[i][j] {
                pairs.push((i, j));
            }
        }
    }
    let first: std::collections::HashMap<(usize, usize), [u8; NUM_HULLS]> = {
        let netr = &*net;
        pairs.par_iter().map(|&(i, j)| ((i, j), conn_of(netr, i, j))).collect()
    };
    let mut second_pairs: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            if nb[j][i] {
                let made = first.get(&(i, j)).is_some_and(|m| m.iter().any(|&x| x != 0));
                if !made {
                    second_pairs.push((j, i));
                }
            }
        }
    }
    let second: std::collections::HashMap<(usize, usize), [u8; NUM_HULLS]> = {
        let netr = &*net;
        second_pairs.par_iter().map(|&(j, i)| ((j, i), conn_of(netr, j, i))).collect()
    };
    for i in 0..n {
        for j in 0..n {
            if net.has_link(i, j).is_some() {
                continue;
            }
            if !nb[i][j] || i == j {
                continue;
            }
            let m = if let Some(m) = first.get(&(i, j)) {
                *m
            } else if let Some(m) = second.get(&(i, j)) {
                *m
            } else {
                conn_of(net, i, j)
            };
            if m.iter().any(|&x| x != 0) {
                if let Some(l) = net.create_link(i, j) {
                    net.links[l].moves = m;
                }
            } else {
                nb[i][j] = false;
            }
        }
    }
    net.init_zones();
    let fallen = net.nodes.iter().filter(|n| n.info & NODE_FALLEN != 0).count();
    BuildReport { nodes: net.nodes.len(), links: net.links.len(), fallen, climb_added: added }
}

fn prune_neighbors(net: &Network, row: &mut [bool], me: usize) {
    let n = net.nodes.len();
    let node = &net.nodes[me];
    for check in 0..n {
        if check == me {
            row[check] = false;
            continue;
        }
        if !row[check] {
            continue;
        }
        let cn = &net.nodes[check];
        for test in 0..n {
            if test == check || test == me {
                continue;
            }
            if !row[test] {
                continue;
            }
            let tn = &net.nodes[test];
            if (cn.ntype == NODE_AIR) != (tn.ntype == NODE_AIR) {
                continue;
            }
            if node.ntype == NODE_CLIMB && (cn.ntype == NODE_CLIMB || tn.ntype == NODE_CLIMB) {
                continue;
            }
            if (cn.origin == node.origin && node.ntype == NODE_CLIMB && cn.ntype == NODE_CLIMB)
                || (tn.origin == node.origin && node.ntype == NODE_CLIMB && tn.ntype == NODE_CLIMB)
                || (tn.origin == cn.origin && cn.ntype == NODE_CLIMB && tn.ntype == NODE_CLIMB)
            {
                continue;
            }
            let is_strider = |nd: &Node| nd.hint >= 0 && net.hints.get(nd.hint as usize).is_some_and(|h| h.hint_type == 904);
            let me_s = is_strider(node);
            if me_s && is_strider(cn) != is_strider(tn) {
                continue;
            }
            let (dc, lc) = normalize(sub(cn.origin, node.origin));
            let (dt, lt) = normalize(sub(tn.origin, node.origin));
            if dot(dc, dt) >= 0.92388 {
                if lt < lc {
                    row[check] = false;
                } else {
                    row[test] = false;
                }
            }
        }
    }
}
