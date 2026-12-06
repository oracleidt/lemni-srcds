use crate::{Brush, BrushSide, Bsp, Leaf, Model, Node, Plane, Result};

pub const DIST_EPSILON: f32 = 0.03125;
pub const MASK_SOLID: i32 = crate::CONTENTS_SOLID | crate::CONTENTS_MOVEABLE | crate::CONTENTS_WINDOW | crate::CONTENTS_MONSTER | crate::CONTENTS_GRATE;
pub const MASK_PLAYERSOLID: i32 = MASK_SOLID | crate::CONTENTS_PLAYERCLIP;

#[derive(Debug, Clone, Copy, Default)]
pub struct TraceResult {
    pub fraction: f32,
    pub endpos: [f32; 3],
    pub normal: [f32; 3],
    pub plane_dist: f32,
    pub startsolid: bool,
    pub allsolid: bool,
    pub contents: i32,
    pub hit_brush: Option<u32>,
    pub texinfo: i32,
    pub fraction_left_solid: f32,
}

impl TraceResult {
    pub fn hit(&self) -> bool {
        self.fraction < 1.0 || self.startsolid
    }
}

pub struct CollisionModel {
    planes: Vec<Plane>,
    nodes: Vec<Node>,
    leafs: Vec<Leaf>,
    leaf_brushes: Vec<u16>,
    brushes: Vec<Brush>,
    bbox: Vec<[f32; 6]>,
    sides: Vec<BrushSide>,
    pub models: Vec<Model>,
    pub surfaces: Vec<(i32, std::sync::Arc<str>)>,
}

thread_local! {
    static CHECK: std::cell::RefCell<(u32, Vec<u32>)> = const { std::cell::RefCell::new((0, Vec::new())) };
}

struct Work {
    start: [f32; 3],
    end: [f32; 3],
    mins: [f32; 3],
    maxs: [f32; 3],
    extents: [f32; 3],
    point: bool,
    mask: i32,
    strict: bool,
    res: TraceResult,
    check: Vec<u32>,
    cc: u32,
    ivals: Vec<Ival>,
}

#[derive(Clone, Copy)]
struct Ival {
    enter: f32,
    leave: f32,
    getout: bool,
    normal: [f32; 3],
    dist: f32,
    contents: i32,
    brush: u32,
    texinfo: i32,
}

#[inline]
fn dot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl CollisionModel {
    pub fn from_bsp(b: &Bsp) -> Result<Self> {
        let brushes = b.brushes()?;
        let planes = b.planes()?;
        let sides = b.brush_sides()?;
        let bbox = brushes
            .iter()
            .map(|br| {
                let mut bb = [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY, f32::INFINITY];
                let mut have = [false; 6];
                for k in 0..br.num_sides.max(0) as usize {
                    let Some(sd) = sides.get(br.first_side as usize + k) else { continue };
                    let Some(pl) = planes.get(sd.plane as usize) else { continue };
                    for a in 0..3 {
                        if pl.normal[a] == 1.0 && pl.normal[(a + 1) % 3] == 0.0 && pl.normal[(a + 2) % 3] == 0.0 {
                            bb[3 + a] = if have[3 + a] { bb[3 + a].min(pl.dist) } else { pl.dist };
                            have[3 + a] = true;
                        } else if pl.normal[a] == -1.0 && pl.normal[(a + 1) % 3] == 0.0 && pl.normal[(a + 2) % 3] == 0.0 {
                            bb[a] = if have[a] { bb[a].max(-pl.dist) } else { -pl.dist };
                            have[a] = true;
                        }
                    }
                }
                if have.iter().all(|&h| h) {
                    bb
                } else {
                    [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY, f32::INFINITY]
                }
            })
            .collect();
        Ok(Self {
            planes,
            nodes: b.nodes()?,
            leafs: b.leafs()?,
            leaf_brushes: b.leaf_brushes()?,
            brushes,
            bbox,
            sides,
            models: b.models()?,
            surfaces: {
                let names = b.texdata_names().unwrap_or_default();
                b.texinfos().unwrap_or_default().into_iter().map(|t| (t.flags, std::sync::Arc::<str>::from(names.get(t.texdata.max(0) as usize).map(|s| s.as_str()).unwrap_or("")))).collect()
            },
        })
    }

    pub fn surface(&self, texinfo: i32) -> Option<&(i32, std::sync::Arc<str>)> {
        if texinfo < 0 {
            return None;
        }
        self.surfaces.get(texinfo as usize)
    }

    pub fn trace(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> TraceResult {
        self.trace_model_ex(0, start, end, mins, maxs, mask, false)
    }

    pub fn trace_query(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> TraceResult {
        self.trace_model_ex(0, start, end, mins, maxs, mask, true)
    }

    pub fn trace_model(&self, model: usize, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> TraceResult {
        self.trace_model_ex(model, start, end, mins, maxs, mask, false)
    }

    pub fn trace_model_ex(&self, model: usize, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32, strict: bool) -> TraceResult {
        let nb = self.brushes.len();
        let (check, cc) = CHECK.with(|c| {
            let mut c = c.borrow_mut();
            c.0 = c.0.wrapping_add(1);
            if c.0 == 0 {
                c.1.iter_mut().for_each(|x| *x = 0);
                c.0 = 1;
            }
            if c.1.len() < nb {
                c.1.resize(nb, 0);
            }
            (std::mem::take(&mut c.1), c.0)
        });
        let point = mins == [0.0; 3] && maxs == [0.0; 3];
        let extents = [(-mins[0]).max(maxs[0]), (-mins[1]).max(maxs[1]), (-mins[2]).max(maxs[2])];
        let mut w = Work {
            start,
            end,
            mins,
            maxs,
            extents,
            point,
            mask,
            strict,
            res: TraceResult { fraction: 1.0, endpos: end, texinfo: -1, ..Default::default() },
            check,
            cc,
            ivals: Vec::new(),
        };
        if let Some(m) = self.models.get(model) {
            let head = m.head_node;
            if start == end {
                self.test_position(head, &mut w);
            } else {
                self.recurse(head, 0.0, 1.0, start, end, &mut w);
            }
        }
        let check = std::mem::take(&mut w.check);
        CHECK.with(|c| c.borrow_mut().1 = check);
        if self.models.get(model).is_none() {
            return w.res;
        }
        if w.point && w.res.startsolid && !w.res.allsolid && !w.ivals.is_empty() {
            self.chain_solid(model, start, end, mask, strict, &mut w);
        }
        if w.res.allsolid {
            w.res.fraction = 0.0;
        }
        let f = w.res.fraction;
        w.res.endpos = if f >= 1.0 { end } else { [start[0] + f * (end[0] - start[0]), start[1] + f * (end[1] - start[1]), start[2] + f * (end[2] - start[2])] };
        w.res
    }

    fn test_position(&self, node: i32, w: &mut Work) {
        let mut fixed = [0i32; 128];
        let mut sp = 1usize;
        fixed[0] = node;
        let mut spill: Vec<i32> = Vec::new();
        loop {
            let n = if let Some(x) = spill.pop() {
                x
            } else if sp > 0 {
                sp -= 1;
                fixed[sp]
            } else {
                break;
            };
            if n < 0 {
                self.leaf(( -n - 1) as usize, w);
                if w.res.allsolid {
                    return;
                }
                continue;
            }
            let nd = &self.nodes[n as usize];
            let p = &self.planes[nd.plane as usize];
            let d = dot(&p.normal, &w.start) - p.dist;
            let off = if w.point { 0.0 } else { (w.extents[0] * p.normal[0]).abs() + (w.extents[1] * p.normal[1]).abs() + (w.extents[2] * p.normal[2]).abs() };
            for (go, child) in [(d >= -off, nd.children[0]), (d <= off, nd.children[1])] {
                if go {
                    if spill.is_empty() && sp < fixed.len() {
                        fixed[sp] = child;
                        sp += 1;
                    } else {
                        spill.push(child);
                    }
                }
            }
        }
    }

    fn recurse(&self, node: i32, p1f: f32, p2f: f32, p1: [f32; 3], p2: [f32; 3], w: &mut Work) {
        if w.res.fraction <= p1f {
            return;
        }
        if node < 0 {
            self.leaf((-node - 1) as usize, w);
            return;
        }
        let nd = &self.nodes[node as usize];
        let p = &self.planes[nd.plane as usize];
        let (t1, t2, offset) = if p.kind < 3 {
            let k = p.kind as usize;
            (p1[k] - p.dist, p2[k] - p.dist, w.extents[k])
        } else {
            let off = if w.point { 0.0 } else { (w.extents[0] * p.normal[0]).abs() + (w.extents[1] * p.normal[1]).abs() + (w.extents[2] * p.normal[2]).abs() };
            (dot(&p.normal, &p1) - p.dist, dot(&p.normal, &p2) - p.dist, off)
        };
        if t1 >= offset + 1.0 && t2 >= offset + 1.0 {
            return self.recurse(nd.children[0], p1f, p2f, p1, p2, w);
        }
        if t1 < -offset - 1.0 && t2 < -offset - 1.0 {
            return self.recurse(nd.children[1], p1f, p2f, p1, p2, w);
        }
        let (side, mut frac, mut frac2);
        if t1 < t2 {
            let idist = 1.0 / (t1 - t2);
            side = 1;
            frac2 = (t1 + offset + DIST_EPSILON) * idist;
            frac = (t1 - offset - DIST_EPSILON) * idist;
        } else if t1 > t2 {
            let idist = 1.0 / (t1 - t2);
            side = 0;
            frac2 = (t1 - offset - DIST_EPSILON) * idist;
            frac = (t1 + offset + DIST_EPSILON) * idist;
        } else {
            side = 0;
            frac = 1.0;
            frac2 = 0.0;
        }
        frac = frac.clamp(0.0, 1.0);
        frac2 = frac2.clamp(0.0, 1.0);
        let lerp = |f: f32| [p1[0] + f * (p2[0] - p1[0]), p1[1] + f * (p2[1] - p1[1]), p1[2] + f * (p2[2] - p1[2])];
        let midf = p1f + (p2f - p1f) * frac;
        self.recurse(nd.children[side], p1f, midf, p1, lerp(frac), w);
        let midf2 = p1f + (p2f - p1f) * frac2;
        self.recurse(nd.children[side ^ 1], midf2, p2f, lerp(frac2), p2, w);
    }

    fn leaf(&self, li: usize, w: &mut Work) {
        let Some(l) = self.leafs.get(li) else { return };
        for k in 0..l.num_leaf_brushes as usize {
            let bi = self.leaf_brushes[l.first_leaf_brush as usize + k] as usize;
            if w.check[bi] == w.cc {
                continue;
            }
            w.check[bi] = w.cc;
            let b = &self.brushes[bi];
            if b.contents & w.mask == 0 {
                continue;
            }
            if !w.point {
                let bb = &self.bbox[bi];
                let mut out = false;
                for a in 0..3 {
                    let (s0, s1) = if w.start[a] < w.end[a] { (w.start[a], w.end[a]) } else { (w.end[a], w.start[a]) };
                    if s1 + w.maxs[a] < bb[a] - 1.0 || s0 + w.mins[a] > bb[3 + a] + 1.0 {
                        out = true;
                        break;
                    }
                }
                if out {
                    continue;
                }
            }
            self.clip_brush(bi, b, w);
            if w.res.allsolid {
                return;
            }
        }
    }

    fn chain_solid(&self, model: usize, start: [f32; 3], end: [f32; 3], mask: i32, strict: bool, w: &mut Work) {
        let mut fls = w.res.fraction_left_solid;
        loop {
            let mut changed = false;
            for iv in &w.ivals {
                if iv.enter <= fls {
                    if !iv.getout {
                        w.res.allsolid = true;
                        return;
                    }
                    if iv.leave > fls {
                        fls = iv.leave;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        if fls <= w.res.fraction_left_solid {
            return;
        }
        w.res.fraction_left_solid = fls;
        if w.res.fraction > fls {
            return;
        }
        let mut best: Option<Ival> = None;
        for iv in &w.ivals {
            if iv.enter > fls && best.map(|b| iv.enter < b.enter).unwrap_or(true) {
                best = Some(*iv);
            }
        }
        if let Some(b) = best {
            w.res.fraction = b.enter;
            w.res.normal = b.normal;
            w.res.plane_dist = b.dist;
            w.res.contents = b.contents;
            w.res.hit_brush = Some(b.brush);
            w.res.texinfo = b.texinfo;
            return;
        }
        w.res.fraction = 1.0;
        w.res.texinfo = -1;
        w.res.hit_brush = None;
        if fls < 1.0 {
            let k = (fls + 1e-4).min(1.0);
            let s2 = [start[0] + k * (end[0] - start[0]), start[1] + k * (end[1] - start[1]), start[2] + k * (end[2] - start[2])];
            let r2 = self.trace_model_ex(model, s2, end, [0.0; 3], [0.0; 3], mask, strict);
            if !r2.startsolid && r2.fraction < 1.0 {
                w.res.fraction = k + (1.0 - k) * r2.fraction;
                w.res.normal = r2.normal;
                w.res.plane_dist = r2.plane_dist;
                w.res.contents = r2.contents;
                w.res.hit_brush = r2.hit_brush;
                w.res.texinfo = r2.texinfo;
            }
        }
    }

    fn clip_brush(&self, bi: usize, b: &Brush, w: &mut Work) {
        if b.num_sides <= 0 {
            return;
        }
        let mut enter = -1.0f32;
        let mut leave = 1.0f32;
        let mut clip: Option<&Plane> = None;
        let mut clip_tex: i32 = -1;
        let mut getout = false;
        let mut startout = false;
        for s in 0..b.num_sides as usize {
            let side = &self.sides[b.first_side as usize + s];
            if w.point && side.bevel {
                continue;
            }
            let p = &self.planes[side.plane as usize];
            let dist = if w.point {
                p.dist
            } else {
                let ofs = [
                    if p.normal[0] < 0.0 { w.maxs[0] } else { w.mins[0] },
                    if p.normal[1] < 0.0 { w.maxs[1] } else { w.mins[1] },
                    if p.normal[2] < 0.0 { w.maxs[2] } else { w.mins[2] },
                ];
                p.dist - dot(&ofs, &p.normal)
            };
            let d1 = dot(&w.start, &p.normal) - dist;
            let d2 = dot(&w.end, &p.normal) - dist;
            if d2 > 0.0 {
                getout = true;
            }
            if d1 > 0.0 {
                startout = true;
            }
            if d1 > 0.0 && (d2 >= DIST_EPSILON || d2 >= d1 || (w.strict && d2 > 0.0)) {
                return;
            }
            if d1 <= 0.0 && d2 <= 0.0 {
                continue;
            }
            if d1 > d2 {
                let f = (d1 - DIST_EPSILON) / (d1 - d2);
                if f > enter {
                    enter = f;
                    clip = Some(p);
                    clip_tex = side.texinfo as i32;
                }
            } else {
                let f = (d1 + DIST_EPSILON) / (d1 - d2);
                if f < leave {
                    leave = f;
                }
            }
        }
        if !startout {
            w.res.startsolid = true;
            w.res.contents = b.contents;
            if !getout {
                w.res.allsolid = true;
                w.res.fraction = 0.0;
                w.res.fraction_left_solid = 1.0;
            } else if leave != 1.0 && leave > w.res.fraction_left_solid {
                w.res.fraction_left_solid = leave;
                if w.res.fraction <= leave {
                    w.res.fraction = 1.0;
                    w.res.texinfo = -1;
                    w.res.hit_brush = None;
                }
            }
            return;
        }
        if w.point && enter < leave && enter > -1.0 {
            let (normal, dist) = clip.map(|p| (p.normal, p.dist)).unwrap_or(([0.0; 3], 0.0));
            w.ivals.push(Ival { enter: enter.max(0.0), leave, getout, normal, dist, contents: b.contents, brush: bi as u32, texinfo: clip_tex });
        }
        if enter < leave && enter > -1.0 && enter < w.res.fraction && !(w.point && w.res.startsolid && enter <= w.res.fraction_left_solid) {
            let enter = enter.max(0.0);
            w.res.fraction = enter;
            if let Some(p) = clip {
                w.res.normal = p.normal;
                w.res.plane_dist = p.dist;
            }
            w.res.contents = b.contents;
            w.res.hit_brush = Some(bi as u32);
            w.res.texinfo = clip_tex;
        }
    }

    pub fn box_overlaps_model(&self, model: usize, center: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> bool {
        let r = self.trace_model(model, center, center, mins, maxs, mask);
        if r.startsolid || r.allsolid {
            return true;
        }
        let Some(m) = self.models.get(model) else { return false };
        let ext = [(-mins[0]).max(maxs[0]), (-mins[1]).max(maxs[1]), (-mins[2]).max(maxs[2])];
        let mut stack = vec![m.head_node];
        while let Some(n) = stack.pop() {
            if n < 0 {
                let Some(l) = self.leafs.get((-n - 1) as usize) else { continue };
                if l.contents & mask == 0 {
                    continue;
                }
                for k in 0..l.num_leaf_brushes as usize {
                    let Some(&bi) = self.leaf_brushes.get(l.first_leaf_brush as usize + k) else { continue };
                    if let Some(b) = self.brushes.get(bi as usize) {
                        if b.num_sides <= 0 && b.contents & mask != 0 {
                            return true;
                        }
                    }
                }
                continue;
            }
            let nd = &self.nodes[n as usize];
            let p = &self.planes[nd.plane as usize];
            let d = dot(&p.normal, &center) - p.dist;
            let off = (ext[0] * p.normal[0]).abs() + (ext[1] * p.normal[1]).abs() + (ext[2] * p.normal[2]).abs();
            if d > -off {
                stack.push(nd.children[0]);
            }
            if d < off {
                stack.push(nd.children[1]);
            }
        }
        false
    }

    pub fn point_contents(&self, p: [f32; 3]) -> i32 {
        let mut node = self.models.first().map(|m| m.head_node).unwrap_or(0);
        while node >= 0 {
            let nd = &self.nodes[node as usize];
            let pl = &self.planes[nd.plane as usize];
            let d = dot(&pl.normal, &p) - pl.dist;
            node = if d >= 0.0 { nd.children[0] } else { nd.children[1] };
        }
        let Some(l) = self.leafs.get((-node - 1) as usize) else { return 0 };
        let mut c = l.contents;
        for k in 0..l.num_leaf_brushes as usize {
            let Some(&bi) = self.leaf_brushes.get(l.first_leaf_brush as usize + k) else { continue };
            let Some(b) = self.brushes.get(bi as usize) else { continue };
            if b.num_sides <= 0 || b.contents & !c == 0 {
                continue;
            }
            let mut inside = true;
            for s in 0..b.num_sides as usize {
                let Some(side) = self.sides.get(b.first_side as usize + s) else { continue };
                if side.bevel {
                    continue;
                }
                let pl = &self.planes[side.plane as usize];
                if dot(&pl.normal, &p) - pl.dist > 0.0 {
                    inside = false;
                    break;
                }
            }
            if inside {
                c |= b.contents;
            }
        }
        c
    }

    pub fn clusters_in_box(&self, mins: [f32; 3], maxs: [f32; 3], out: &mut Vec<i32>, limit: usize) -> bool {
        let mut stack: Vec<i32> = vec![self.models.first().map(|m| m.head_node).unwrap_or(0)];
        while let Some(node) = stack.pop() {
            if node < 0 {
                if let Some(l) = self.leafs.get((-node - 1) as usize) {
                    let c = l.cluster as i32;
                    if c >= 0 && !out.contains(&c) {
                        if out.len() >= limit {
                            return false;
                        }
                        out.push(c);
                    }
                }
                continue;
            }
            let nd = &self.nodes[node as usize];
            let pl = &self.planes[nd.plane as usize];
            let mut dmin = -pl.dist;
            let mut dmax = -pl.dist;
            for k in 0..3 {
                let n = pl.normal[k];
                if n >= 0.0 {
                    dmin += n * mins[k];
                    dmax += n * maxs[k];
                } else {
                    dmin += n * maxs[k];
                    dmax += n * mins[k];
                }
            }
            if dmin >= 0.0 {
                stack.push(nd.children[0]);
            } else if dmax < 0.0 {
                stack.push(nd.children[1]);
            } else {
                stack.push(nd.children[0]);
                stack.push(nd.children[1]);
            }
        }
        true
    }

    pub fn leaf_at(&self, p: [f32; 3]) -> Option<&Leaf> {
        let mut node = self.models.first().map(|m| m.head_node).unwrap_or(0);
        while node >= 0 {
            let nd = &self.nodes[node as usize];
            let pl = &self.planes[nd.plane as usize];
            let d = dot(&pl.normal, &p) - pl.dist;
            node = if d >= 0.0 { nd.children[0] } else { nd.children[1] };
        }
        self.leafs.get((-node - 1) as usize)
    }
}
