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
    boxb: Vec<Option<BoxBrush>>,
    pub models: Vec<Model>,
    pub surfaces: Vec<(i32, std::sync::Arc<str>)>,
}

thread_local! {
    static CHECK: std::cell::RefCell<(u32, Vec<u32>)> = const { std::cell::RefCell::new((0, Vec::new())) };
}

#[derive(Clone, Copy)]
struct BoxBrush {
    mins: [f32; 3],
    maxs: [f32; 3],
    tex: [i32; 6],
}

struct Work {
    cstart: [f32; 3],
    delta: [f32; 3],
    cext: [f32; 3],
    inv: [f32; 3],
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
        let boxb = brushes
            .iter()
            .map(|br| {
                if br.num_sides != 6 {
                    return None;
                }
                let mut bx = BoxBrush { mins: [0.0; 3], maxs: [0.0; 3], tex: [-1; 6] };
                for k in 0..6usize {
                    let sd = sides.get(br.first_side as usize + k)?;
                    let pl = planes.get(sd.plane as usize)?;
                    let a = (0..3).find(|&a| pl.normal[a].abs() == 1.0 && pl.normal[(a + 1) % 3] == 0.0 && pl.normal[(a + 2) % 3] == 0.0)?;
                    if pl.normal[a] == 1.0 {
                        bx.maxs[a] = pl.dist;
                        bx.tex[a + 3] = sd.texinfo as i32;
                    } else {
                        bx.mins[a] = -pl.dist;
                        bx.tex[a] = sd.texinfo as i32;
                    }
                }
                Some(bx)
            })
            .collect();
        Ok(Self {
            boxb,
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
        let half = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
        let soff = [(mins[0] + maxs[0]) * 0.5, (mins[1] + maxs[1]) * 0.5, (mins[2] + maxs[2]) * 0.5];
        let delta = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
        let mut w = Work {
            cstart: [start[0] + soff[0], start[1] + soff[1], start[2] + soff[2]],
            delta,
            cext: half,
            inv: [if delta[0] != 0.0 { 1.0 / delta[0] } else { f32::MAX }, if delta[1] != 0.0 { 1.0 / delta[1] } else { f32::MAX }, if delta[2] != 0.0 { 1.0 / delta[2] } else { f32::MAX }],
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
        };
        if let Some(m) = self.models.get(model) {
            let head = m.head_node;
            if start == end {
                self.test_position(head, &mut w);
                if model == 0 && !w.res.startsolid {
                    if let Some(l) = self.leaf_at(w.cstart) {
                        if l.contents & mask & crate::CONTENTS_SOLID != 0 {
                            w.res.startsolid = true;
                            w.res.allsolid = true;
                            w.res.fraction = 0.0;
                            w.res.fraction_left_solid = 1.0;
                            w.res.contents = l.contents;
                        }
                    }
                }
            } else {
                let cs = w.cstart;
                let ce = [cs[0] + w.delta[0], cs[1] + w.delta[1], cs[2] + w.delta[2]];
                self.recurse(head, 0.0, 1.0, cs, ce, &mut w);
            }
        }
        let check = std::mem::take(&mut w.check);
        CHECK.with(|c| c.borrow_mut().1 = check);
        if self.models.get(model).is_none() {
            return w.res;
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
            (p1[k] - p.dist, p2[k] - p.dist, w.cext[k])
        } else {
            let off = if w.point { 0.0 } else { (w.cext[0] * p.normal[0]).abs() + (w.cext[1] * p.normal[1]).abs() + (w.cext[2] * p.normal[2]).abs() };
            (dot(&p.normal, &p1) - p.dist, dot(&p.normal, &p2) - p.dist, off)
        };
        if t1 > offset && t2 > offset {
            return self.recurse(nd.children[0], p1f, p2f, p1, p2, w);
        }
        if t1 < -offset && t2 < -offset {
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

    fn clip_box(&self, bi: usize, bx: &BoxBrush, b: &Brush, w: &mut Work) {
        let s = w.cstart;
        let d = w.delta;
        let e = w.cext;
        let inv = w.inv;
        let mut ome = [0.0f32; 3];
        let mut oxe = [0.0f32; 3];
        let mut cross = [false; 3];
        let mut start_out = false;
        for k in 0..3 {
            ome[k] = (bx.mins[k] - s[k]) - e[k];
            oxe[k] = (bx.maxs[k] - s[k]) + e[k];
            let som = 0.0 < ome[k];
            let eom = d[k] < ome[k];
            let sox = 0.0 > oxe[k];
            let eox = d[k] > oxe[k];
            if (som && eom) || (sox && eox) {
                return;
            }
            cross[k] = (som != eom) || (sox != eox);
            start_out |= som || sox;
        }
        let mut last_in = -f32::MAX;
        let mut first_out = f32::MAX;
        for k in 0..3 {
            if cross[k] {
                let a = ome[k] * inv[k];
                let c = oxe[k] * inv[k];
                last_in = last_in.max(a.min(c));
                first_out = first_out.min(a.max(c));
            }
        }
        if last_in.max(0.0) > first_out.min(1.0) {
            return;
        }
        let mut t0 = -f32::MAX;
        let mut t1 = f32::MAX;
        let mut face = 0usize;
        for k in 0..3 {
            if cross[k] {
                let a = (ome[k] - DIST_EPSILON) * inv[k];
                let c = (oxe[k] + DIST_EPSILON) * inv[k];
                let (mn, mx, fi) = if a <= c { (a, c, k) } else { (c, a, k + 3) };
                if mn > t0 {
                    t0 = mn;
                    face = fi;
                }
                t1 = t1.min(mx);
            }
        }
        let t1 = t1.min(1.0);
        if !start_out {
            w.res.startsolid = true;
            w.res.contents = b.contents;
            if t1 >= 1.0 {
                w.res.allsolid = true;
                w.res.fraction = 0.0;
                w.res.fraction_left_solid = 1.0;
            } else if t1 > w.res.fraction_left_solid {
                w.res.fraction_left_solid = t1;
                if w.res.fraction <= t1 {
                    w.res.fraction = 1.0;
                    w.res.texinfo = -1;
                    w.res.hit_brush = None;
                }
            }
            return;
        }
        let t0 = t0.max(0.0);
        let mut normal = [0.0f32; 3];
        let dist = if face < 3 {
            normal[face] = -1.0;
            -bx.mins[face]
        } else {
            normal[face - 3] = 1.0;
            bx.maxs[face - 3]
        };
        if w.point && t0 <= t1 && w.res.startsolid && t0 < w.res.fraction_left_solid {
            let end_in = (0..3).all(|k| d[k] >= ome[k] && d[k] <= oxe[k]);
            Self::absorb(w, t1, !end_in);
            return;
        }
        if t0 <= t1 && t0 < w.res.fraction && !(w.point && w.res.startsolid && t0 < w.res.fraction_left_solid) {
            w.res.fraction = t0;
            w.res.normal = normal;
            w.res.plane_dist = dist;
            w.res.contents = b.contents;
            w.res.hit_brush = Some(bi as u32);
            w.res.texinfo = bx.tex[face];
        }
    }

    fn absorb(w: &mut Work, leave: f32, getout: bool) {
        if !getout {
            w.res.allsolid = true;
            w.res.fraction = 0.0;
            w.res.fraction_left_solid = 1.0;
            return;
        }
        if leave > w.res.fraction_left_solid {
            w.res.fraction_left_solid = leave;
            if w.res.fraction <= leave {
                w.res.fraction = 1.0;
                w.res.texinfo = -1;
                w.res.hit_brush = None;
            }
        }
    }

    fn clip_brush(&self, bi: usize, b: &Brush, w: &mut Work) {
        if b.num_sides <= 0 {
            return;
        }
        if let Some(bx) = self.boxb[bi].as_ref() {
            self.clip_box(bi, bx, b, w);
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
        if w.point && enter < leave && enter > -1.0 && w.res.startsolid && enter < w.res.fraction_left_solid {
            Self::absorb(w, leave, getout);
            return;
        }
        if enter < leave && enter > -1.0 && enter < w.res.fraction && !(w.point && w.res.startsolid && enter < w.res.fraction_left_solid) {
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
