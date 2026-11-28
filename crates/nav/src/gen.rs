use std::collections::HashMap;

use rayon::prelude::*;

use crate::area::{AreaIdx, NavArea, NavConnect};
use crate::math::Vec3;
use crate::mesh::NavMesh;
use crate::types::*;

const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub struct GenTrace {
    pub fraction: f32,
    pub endpos: Vec3,
    pub normal: Vec3,
    pub startsolid: bool,
}

pub trait GenWorld: Sync {
    fn trace_hull(&self, start: Vec3, end: Vec3, mins: Vec3, maxs: Vec3) -> GenTrace;
    fn is_water(&self, _pos: Vec3) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GenOptions {
    pub step: f32,
    pub step_height: f32,
    pub jump_crouch_height: f32,
    pub death_drop: f32,
    pub max_drop: f32,
    pub half_width: f32,
    pub stand_height: f32,
    pub crouch_height: f32,
    pub min_normal_z: f32,
    pub max_nodes: usize,
    pub max_area_cells: usize,
    pub plane_tolerance: f32,
}

impl Default for GenOptions {
    fn default() -> Self {
        GenOptions {
            step: GENERATION_STEP_SIZE,
            step_height: STEP_HEIGHT,
            jump_crouch_height: 58.0,
            death_drop: DEATH_DROP,
            max_drop: 4096.0,
            half_width: HALF_HUMAN_WIDTH - 0.5,
            stand_height: HUMAN_HEIGHT,
            crouch_height: 36.0,
            min_normal_z: 0.7,
            max_nodes: 2_500_000,
            max_area_cells: 32,
            plane_tolerance: 3.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GenReport {
    pub seeds: usize,
    pub nodes: usize,
    pub cells: usize,
    pub areas: usize,
    pub connections: usize,
    pub truncated: bool,
}

#[derive(Clone, Copy)]
struct Node {
    pos: Vec3,
    ix: i32,
    iy: i32,
    conn: [u32; 4],
    crouch: bool,
    cell: u32,
}

struct Cell {
    node: u32,
    area: u32,
    crouch: bool,
}

struct Gen<'a> {
    w: &'a dyn GenWorld,
    o: GenOptions,
    nodes: Vec<Node>,
    lookup: HashMap<(i32, i32), Vec<u32>>,
}

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

impl<'a> Gen<'a> {
    fn find_node(&self, ix: i32, iy: i32, z: f32) -> Option<u32> {
        let list = self.lookup.get(&(ix, iy))?;
        list.iter().copied().find(|&n| (self.nodes[n as usize].pos.z - z).abs() < 2.0)
    }

    fn add_node(&mut self, ix: i32, iy: i32, pos: Vec3, crouch: bool) -> u32 {
        let id = self.nodes.len() as u32;
        self.nodes.push(Node { pos, ix, iy, conn: [NONE; 4], crouch, cell: NONE });
        self.lookup.entry((ix, iy)).or_default().push(id);
        id
    }

    fn trace(&self, start: Vec3, end: Vec3, mins: Vec3, maxs: Vec3) -> GenTrace {
        self.w.trace_hull(start, end, mins, maxs)
    }

    fn ground(&self, x: f32, y: f32, top: f32, bottom: f32) -> Option<(Vec3, Vec3)> {
        let t = self.trace(Vec3::new(x, y, top), Vec3::new(x, y, bottom), Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.5, 0.5, 1.0));
        if t.startsolid || t.fraction >= 1.0 {
            return None;
        }
        Some((t.endpos, t.normal))
    }

    fn fits(&self, p: Vec3, height: f32) -> bool {
        let hw = self.o.half_width;
        let base = p.z + self.o.step_height;
        let top = p.z + height - 1.0;
        if top <= base {
            return true;
        }
        let t = self.trace(Vec3::new(p.x, p.y, base), Vec3::new(p.x, p.y, top), Vec3::new(-hw, -hw, 0.0), Vec3::new(hw, hw, 1.0));
        !t.startsolid && t.fraction >= 1.0
    }

    fn stance(&self, p: Vec3) -> Option<bool> {
        if self.fits(p, self.o.stand_height) {
            Some(false)
        } else if self.fits(p, self.o.crouch_height) {
            Some(true)
        } else {
            None
        }
    }

    fn clear_box(&self, a: Vec3, b: Vec3, height: f32) -> bool {
        let hw = self.o.half_width;
        let h = (height - self.o.step_height).max(1.0);
        let t = self.trace(a, b, Vec3::new(-hw, -hw, 0.0), Vec3::new(hw, hw, h));
        !t.startsolid && t.fraction >= 1.0
    }

    fn traverse_clear(&self, from: Vec3, to: Vec3, height: f32) -> bool {
        let sh = self.o.step_height;
        let zt = from.z.max(to.z) + sh;
        if to.z > from.z + sh && !self.clear_box(Vec3::new(from.x, from.y, from.z + sh), Vec3::new(from.x, from.y, zt), height) {
            return false;
        }
        if !self.clear_box(Vec3::new(from.x, from.y, zt), Vec3::new(to.x, to.y, zt), height) {
            return false;
        }
        if to.z < from.z - sh && !self.clear_box(Vec3::new(to.x, to.y, zt), Vec3::new(to.x, to.y, to.z + sh), height) {
            return false;
        }
        true
    }

    fn sample(&self, from: Vec3, dir: usize) -> Option<(Vec3, bool)> {
        let (dx, dy) = DIRS[dir];
        let tx = from.x + dx as f32 * self.o.step;
        let ty = from.y + dy as f32 * self.o.step;
        let probe = |z: f32| {
            let t = self.trace(Vec3::new(tx, ty, z), Vec3::new(tx, ty, z), Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.5, 0.5, 1.0));
            !t.startsolid
        };
        let low = from.z + self.o.step_height;
        let high = from.z + self.o.jump_crouch_height;
        let top = if probe(low) {
            let t = self.trace(Vec3::new(tx, ty, low), Vec3::new(tx, ty, high), Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.5, 0.5, 1.0));
            t.endpos.z
        } else if probe(high) {
            high
        } else {
            return None;
        };
        let (g, n) = self.ground(tx, ty, top, from.z - self.o.max_drop)?;
        if n.z < self.o.min_normal_z {
            return None;
        }
        if g.z - from.z > self.o.jump_crouch_height {
            return None;
        }
        let crouch = self.stance(g)?;
        if self.traverse_clear(from, g, self.o.stand_height) {
            return Some((g, crouch));
        }
        if self.traverse_clear(from, g, self.o.crouch_height) {
            return Some((g, true));
        }
        None
    }

    fn seed(&mut self, s: Vec3) -> Option<u32> {
        let step = self.o.step;
        let bx = (s.x / step).round() as i32;
        let by = (s.y / step).round() as i32;
        for r in 0..3i32 {
            for oy in -r..=r {
                for ox in -r..=r {
                    if ox.abs().max(oy.abs()) != r {
                        continue;
                    }
                    let (ix, iy) = (bx + ox, by + oy);
                    let (x, y) = (ix as f32 * step, iy as f32 * step);
                    let Some((g, n)) = self.ground(x, y, s.z + self.o.step_height, s.z - self.o.death_drop) else { continue };
                    if n.z < self.o.min_normal_z {
                        continue;
                    }
                    let Some(crouch) = self.stance(g) else { continue };
                    if let Some(id) = self.find_node(ix, iy, g.z) {
                        return Some(id);
                    }
                    return Some(self.add_node(ix, iy, g, crouch));
                }
            }
        }
        None
    }

    fn flood(&mut self, seeds: &[u32]) -> bool {
        let mut frontier: Vec<u32> = seeds.to_vec();
        let mut truncated = false;
        while !frontier.is_empty() {
            let this = &*self;
            let results: Vec<[Option<(Vec3, bool)>; 4]> = frontier
                .par_iter()
                .map(|&n| {
                    let p = this.nodes[n as usize].pos;
                    [this.sample(p, 0), this.sample(p, 1), this.sample(p, 2), this.sample(p, 3)]
                })
                .collect();
            let mut next = Vec::new();
            for (i, &n) in frontier.iter().enumerate() {
                let node = self.nodes[n as usize];
                for d in 0..4 {
                    let Some((g, crouch)) = results[i][d] else { continue };
                    let (ix, iy) = (node.ix + DIRS[d].0, node.iy + DIRS[d].1);
                    let target = match self.find_node(ix, iy, g.z) {
                        Some(t) => t,
                        None => {
                            if self.nodes.len() >= self.o.max_nodes {
                                truncated = true;
                                continue;
                            }
                            let t = self.add_node(ix, iy, g, crouch);
                            next.push(t);
                            t
                        }
                    };
                    if target != n {
                        self.nodes[n as usize].conn[d] = target;
                    }
                }
            }
            frontier = next;
        }
        truncated
    }

    fn conn(&self, n: u32, d: usize) -> u32 {
        if n == NONE {
            return NONE;
        }
        self.nodes[n as usize].conn[d]
    }

    fn mutual(&self, a: u32, d: usize) -> u32 {
        let b = self.conn(a, d);
        if b == NONE || self.conn(b, (d + 2) % 4) != a {
            return NONE;
        }
        let dz = (self.nodes[b as usize].pos.z - self.nodes[a as usize].pos.z).abs();
        if dz > self.o.step_height {
            return NONE;
        }
        b
    }

    fn build_cells(&mut self) -> Vec<Cell> {
        let mut cells = Vec::new();
        for n in 0..self.nodes.len() as u32 {
            let e = self.mutual(n, 1);
            let s = self.mutual(n, 2);
            if e == NONE || s == NONE {
                continue;
            }
            let se = self.mutual(e, 2);
            if se == NONE || self.mutual(s, 1) != se {
                continue;
            }
            let p = |i: u32| self.nodes[i as usize].pos;
            let twist = (p(n).z + p(se).z - p(e).z - p(s).z).abs();
            if twist > self.o.step_height * 0.5 {
                continue;
            }
            let crouch = [n, e, s, se].iter().any(|&i| self.nodes[i as usize].crouch);
            self.nodes[n as usize].cell = cells.len() as u32;
            cells.push(Cell { node: n, area: NONE, crouch });
        }
        cells
    }

    fn cell_at(&self, node: u32) -> u32 {
        if node == NONE {
            return NONE;
        }
        self.nodes[node as usize].cell
    }

    fn cell_step(&self, cells: &[Cell], c: u32, d: usize) -> u32 {
        self.cell_at(self.conn(cells[c as usize].node, d))
    }
}

struct Plane {
    origin: Vec3,
    gx: f32,
    gy: f32,
}

impl Plane {
    fn z(&self, x: f32, y: f32) -> f32 {
        self.origin.z + self.gx * (x - self.origin.x) + self.gy * (y - self.origin.y)
    }
}

struct Rect {
    rows: Vec<Vec<u32>>,
}

pub fn generate(world: &dyn GenWorld, seeds: &[Vec3], opts: &GenOptions) -> (NavMesh, GenReport) {
    let mut g = Gen { w: world, o: *opts, nodes: Vec::new(), lookup: HashMap::new() };
    let mut report = GenReport::default();
    let mut seed_nodes = Vec::new();
    for &s in seeds {
        if let Some(n) = g.seed(s) {
            if !seed_nodes.contains(&n) {
                seed_nodes.push(n);
            }
        }
    }
    report.seeds = seed_nodes.len();
    report.truncated = g.flood(&seed_nodes);
    report.nodes = g.nodes.len();
    let mut cells = g.build_cells();
    report.cells = cells.len();
    let mut order: Vec<u32> = (0..cells.len() as u32).collect();
    order.sort_by_key(|&c| {
        let n = &g.nodes[cells[c as usize].node as usize];
        (n.iy, n.ix, (n.pos.z * 8.0) as i64)
    });
    let mut rects: Vec<Rect> = Vec::new();
    let max = opts.max_area_cells.max(1);
    for &c in &order {
        if cells[c as usize].area != NONE {
            continue;
        }
        let n0 = cells[c as usize].node;
        let p0 = g.nodes[n0 as usize].pos;
        let pe = g.nodes[g.conn(n0, 1) as usize].pos;
        let ps = g.nodes[g.conn(n0, 2) as usize].pos;
        let plane = Plane { origin: p0, gx: (pe.z - p0.z) / opts.step, gy: (ps.z - p0.z) / opts.step };
        let crouch = cells[c as usize].crouch;
        let fits = |cells: &[Cell], k: u32| -> bool {
            if k == NONE || cells[k as usize].area != NONE || cells[k as usize].crouch != crouch {
                return false;
            }
            let n = cells[k as usize].node;
            let e = g.conn(n, 1);
            let s = g.conn(n, 2);
            let se = g.conn(e, 2);
            [n, e, s, se].iter().all(|&i| {
                let p = g.nodes[i as usize].pos;
                (p.z - plane.z(p.x, p.y)).abs() <= opts.plane_tolerance
            })
        };
        let mut row = vec![c];
        while row.len() < max {
            let next = g.cell_step(&cells, *row.last().unwrap(), 1);
            if !fits(&cells, next) || row.contains(&next) {
                break;
            }
            row.push(next);
        }
        let mut rows = vec![row];
        while rows.len() < max {
            let last = rows.last().unwrap();
            let mut nr = Vec::with_capacity(last.len());
            let mut ok = true;
            for (i, &k) in last.iter().enumerate() {
                let s = g.cell_step(&cells, k, 2);
                if !fits(&cells, s) || rows.iter().any(|r| r.contains(&s)) {
                    ok = false;
                    break;
                }
                if i > 0 && g.cell_step(&cells, nr[i - 1], 1) != s {
                    ok = false;
                    break;
                }
                nr.push(s);
            }
            if !ok {
                break;
            }
            rows.push(nr);
        }
        let id = rects.len() as u32;
        for r in &rows {
            for &k in r {
                cells[k as usize].area = id;
            }
        }
        rects.push(Rect { rows });
    }
    let pos = |n: u32| g.nodes[n as usize].pos;
    let mut areas: Vec<NavArea> = Vec::with_capacity(rects.len());
    let mut edges: Vec<[Vec<u32>; 4]> = Vec::with_capacity(rects.len());
    for (i, r) in rects.iter().enumerate() {
        let first = &r.rows[0];
        let last = r.rows.last().unwrap();
        let nw = cells[first[0] as usize].node;
        let ne = g.conn(cells[*first.last().unwrap() as usize].node, 1);
        let sw = g.conn(cells[last[0] as usize].node, 2);
        let se = g.conn(g.conn(cells[*last.last().unwrap() as usize].node, 1), 2);
        let mut a = NavArea::blank(i as u32 + 1);
        let (pnw, pne, psw, pse) = (pos(nw), pos(ne), pos(sw), pos(se));
        a.nw = pnw;
        a.se = pse;
        a.ne_z = pne.z;
        a.sw_z = psw.z;
        a.update_cache();
        if cells[first[0] as usize].crouch {
            a.attributes |= NAV_MESH_CROUCH;
        }
        a.underwater = world.is_water(a.center + Vec3::new(0.0, 0.0, 1.0));
        let mut north: Vec<u32> = first.iter().map(|&k| cells[k as usize].node).collect();
        north.push(ne);
        let mut south: Vec<u32> = last.iter().map(|&k| g.conn(cells[k as usize].node, 2)).collect();
        south.push(se);
        let mut west: Vec<u32> = r.rows.iter().map(|row| cells[row[0] as usize].node).collect();
        west.push(sw);
        let mut east: Vec<u32> = r.rows.iter().map(|row| g.conn(cells[*row.last().unwrap() as usize].node, 1)).collect();
        east.push(se);
        areas.push(a);
        edges.push([north, east, south, west]);
    }
    let touching = |n: u32, d: usize| -> [u32; 2] {
        if n == NONE {
            return [NONE; 2];
        }
        match d {
            0 => {
                let up = g.conn(n, 0);
                [g.cell_at(up), g.cell_at(g.conn(up, 3))]
            }
            1 => [g.cell_at(n), g.cell_at(g.conn(n, 0))],
            2 => [g.cell_at(n), g.cell_at(g.conn(n, 3))],
            _ => {
                let w = g.conn(n, 3);
                [g.cell_at(w), g.cell_at(g.conn(w, 0))]
            }
        }
    };
    let mut links: Vec<[Vec<u32>; 4]> = vec![Default::default(); areas.len()];
    for (ai, e) in edges.iter().enumerate() {
        for d in 0..4 {
            let mut found: Vec<u32> = Vec::new();
            for &b in &e[d] {
                let mut any = false;
                for c in touching(b, d) {
                    if c != NONE {
                        let ar = cells[c as usize].area;
                        if ar != ai as u32 {
                            any = true;
                            if !found.contains(&ar) {
                                found.push(ar);
                            }
                        }
                    }
                }
                if any {
                    continue;
                }
                let m = g.conn(b, d);
                if m == NONE {
                    continue;
                }
                for c in touching(m, d) {
                    if c != NONE {
                        let ar = cells[c as usize].area;
                        if ar != ai as u32 && !found.contains(&ar) {
                            found.push(ar);
                        }
                    }
                }
            }
            links[ai][d] = found;
        }
    }
    for (ai, l) in links.into_iter().enumerate() {
        for (d, list) in l.into_iter().enumerate() {
            for t in list {
                let length = (areas[t as usize].center - areas[ai].center).length();
                areas[ai].connect[d].push(NavConnect { area: AreaIdx(t), length });
                report.connections += 1;
            }
        }
    }
    report.areas = areas.len();
    let mut mesh = NavMesh::new();
    mesh.install(areas, Vec::new());
    mesh.has_unnamed_areas = true;
    (mesh, report)
}
