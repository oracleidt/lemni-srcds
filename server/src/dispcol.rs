const DIST_EPSILON: f32 = 0.03125;
const STOCK_INVALID_FRAC: f32 = -99999.9;
const CELL: f32 = 64.0;
const PROP_CELL: f32 = 256.0;
const BLOCK: i32 = 8;
const SUPER: i32 = 8;

struct Group {
    lo: [f32; 3],
    hi: [f32; 3],
    a: u32,
    b: u32,
    v0: u32,
    v1: u32,
    e0: u32,
    e1: u32,
}

struct Groups {
    g: Vec<Group>,
    hv: Vec<[f32; 3]>,
    he: Vec<[f32; 3]>,
    cell: f32,
    gx0: i32,
    gy0: i32,
    gw: i32,
    gh: i32,
    start: Vec<u32>,
    refs: Vec<u32>,
}

impl Groups {
    fn build(tris: &[Tri], ranges: &[(u32, u32)], cell: f32) -> Option<Self> {
        let mut g = Vec::with_capacity(ranges.len());
        let mut hv: Vec<[f32; 3]> = Vec::new();
        let mut he: Vec<[f32; 3]> = Vec::new();
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for &(a, b) in ranges {
            if b <= a {
                continue;
            }
            let v0 = hv.len() as u32;
            let e0 = he.len() as u32;
            let mut pairs: Vec<([f32; 3], [f32; 3])> = Vec::new();
            for tr in &tris[a as usize..b as usize] {
                for v in &tr.v {
                    if !hv[v0 as usize..].contains(v) {
                        hv.push(*v);
                    }
                }
                for i in 0..3 {
                    let (p, q) = (tr.v[i], tr.v[(i + 1) % 3]);
                    if !pairs.iter().any(|&(x, y)| (x == p && y == q) || (x == q && y == p)) {
                        pairs.push((p, q));
                        he.push(sub(q, p));
                    }
                }
            }
            let (v1, e1) = (hv.len() as u32, he.len() as u32);
            let mut glo = [f32::MAX; 3];
            let mut ghi = [f32::MIN; 3];
            for tr in &tris[a as usize..b as usize] {
                for k in 0..3 {
                    glo[k] = glo[k].min(tr.lo[k]);
                    ghi[k] = ghi[k].max(tr.hi[k]);
                }
            }
            for k in 0..3 {
                lo[k] = lo[k].min(glo[k]);
                hi[k] = hi[k].max(ghi[k]);
            }
            g.push(Group { lo: glo, hi: ghi, a, b, v0, v1, e0, e1 });
        }
        if g.is_empty() {
            return None;
        }
        let gx0 = ffloor(lo[0] / cell);
        let gy0 = ffloor(lo[1] / cell);
        let gw = ffloor(hi[0] / cell) - gx0 + 1;
        let gh = ffloor(hi[1] / cell) - gy0 + 1;
        let n = (gw * gh) as usize;
        let span = |x: &Group| (ffloor(x.lo[0] / cell) - gx0, ffloor(x.hi[0] / cell) - gx0, ffloor(x.lo[1] / cell) - gy0, ffloor(x.hi[1] / cell) - gy0);
        let mut count = vec![0u32; n];
        for x in &g {
            let (x0, x1, y0, y1) = span(x);
            for cx in x0..=x1 {
                for cy in y0..=y1 {
                    count[(cx * gh + cy) as usize] += 1;
                }
            }
        }
        let mut start = Vec::with_capacity(n + 1);
        let mut total = 0u32;
        for c in &mut count {
            start.push(total);
            let s = total;
            total += *c;
            *c = s;
        }
        start.push(total);
        let mut refs = vec![0u32; total as usize];
        for (i, x) in g.iter().enumerate() {
            let (x0, x1, y0, y1) = span(x);
            for cx in x0..=x1 {
                for cy in y0..=y1 {
                    let c = &mut count[(cx * gh + cy) as usize];
                    refs[*c as usize] = i as u32;
                    *c += 1;
                }
            }
        }
        Some(Self { g, hv, he, cell, gx0, gy0, gw, gh, start, refs })
    }

    fn gather(&self, lo: [f32; 3], hi: [f32; 3], out: &mut Vec<u32>) {
        let x0 = ffloor(lo[0] / self.cell).max(self.gx0);
        let x1 = ffloor(hi[0] / self.cell).min(self.gx0 + self.gw - 1);
        let y0 = ffloor(lo[1] / self.cell).max(self.gy0);
        let y1 = ffloor(hi[1] / self.cell).min(self.gy0 + self.gh - 1);
        for x in x0..=x1 {
            for y in y0..=y1 {
                let ci = ((x - self.gx0) * self.gh + (y - self.gy0)) as usize;
                for &i in &self.refs[self.start[ci] as usize..self.start[ci + 1] as usize] {
                    let gr = &self.g[i as usize];
                    if gr.hi[0] < lo[0] || gr.lo[0] > hi[0] || gr.hi[1] < lo[1] || gr.lo[1] > hi[1] || gr.hi[2] < lo[2] || gr.lo[2] > hi[2] {
                        continue;
                    }
                    out.push(i);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
    }
}

struct Tri {
    v: [[f32; 3]; 3],
    n: [f32; 3],
    lo: [f32; 3],
    hi: [f32; 3],
}

pub struct DispCollision {
    tris: Vec<Tri>,
    tex: Vec<i32>,
    tflags: Vec<u8>,
    tkey: Vec<u32>,
    tcont: Vec<i32>,
    rules: bool,
    cell_start: Vec<u32>,
    refs: Vec<u32>,
    czlo: Vec<f32>,
    czhi: Vec<f32>,
    rzlo: Vec<f32>,
    rzhi: Vec<f32>,
    szlo: Vec<f32>,
    szhi: Vec<f32>,
    gx0: i32,
    gy0: i32,
    gw: i32,
    gh: i32,
    lo: [f32; 3],
    hi: [f32; 3],
    cell: f32,
    icell: f32,
    props: Option<Box<DispCollision>>,
    groups: Option<Box<Groups>>,
}

#[inline]
fn ffloor(x: f32) -> i32 {
    let i = x as i32;
    if (i as f32) > x && i != i32::MIN {
        i - 1
    } else {
        i
    }
}

#[inline]
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

struct Sweep {
    start_frac: f32,
    end_frac: f32,
    normal: [f32; 3],
    startout: bool,
}

impl Sweep {
    #[inline]
    fn resolve(&mut self, s: f32, e: f32, n: [f32; 3]) -> bool {
        if s >= 0.0 {
            self.startout = true;
        }
        if s > 0.0 && e > 0.0 {
            return false;
        }
        if s < 0.0 && e < 0.0 {
            return true;
        }
        let den = s - e;
        let zero = den == 0.0;
        if s >= 0.0 && e <= 0.0 {
            let t = if !zero { (s - DIST_EPSILON) / den } else { 0.0 };
            if t > self.start_frac {
                self.start_frac = t;
                self.normal = n;
            }
        } else {
            let t = if !zero { (s + DIST_EPSILON) / den } else { 0.0 };
            if t < self.end_frac {
                self.end_frac = t;
            }
        }
        true
    }
}

thread_local! {
    static MASK: std::cell::Cell<i32> = const { std::cell::Cell::new(-1) };
}

pub fn with_mask<R>(mask: i32, f: impl FnOnce() -> R) -> R {
    let old = MASK.with(|m| m.replace(mask));
    let r = f();
    MASK.with(|m| m.set(old));
    r
}

pub struct DispHit {
    pub contents: i32,
    pub fraction: f32,
    pub normal: [f32; 3],
    pub startsolid: bool,
    pub allsolid: bool,
    pub studio: bool,
    pub texinfo: i32,
}

impl DispCollision {
    pub fn build(b: &bsp::Bsp) -> Option<Self> {
        Self::build_with(b, &[])
    }

    pub fn build_with(b: &bsp::Bsp, extra: &[[[f32; 3]; 3]]) -> Option<Self> {
        Self::build_grouped(b, extra, &[])
    }

    pub fn build_grouped(b: &bsp::Bsp, extra: &[[[f32; 3]; 3]], counts: &[usize]) -> Option<Self> {
        let col = physics::BspCollision::build(b).ok()?;
        let mut disp = Vec::new();
        let mut dtex = Vec::new();
        let mut dfl: Vec<u8> = Vec::new();
        let mut dcont: Vec<i32> = Vec::new();
        let mut dkey: Vec<u32> = Vec::new();
        for (di, d) in col.displacements.iter().enumerate() {
            let qw = ((d.vertices.len() as f32).sqrt() as usize).max(2) - 1;
            if d.flags & physics::DISP_NO_HULL != 0 && d.flags & physics::DISP_NO_RAY != 0 {
                continue;
            }
            for (ti, t) in d.indices.iter().enumerate() {
                let v = [d.vertices[t[0] as usize], d.vertices[t[2] as usize], d.vertices[t[1] as usize]];
                let n = cross(sub(v[1], v[0]), sub(v[2], v[0]));
                if dot(n, n).sqrt() >= 1e-9 {
                    dfl.push(((d.flags & physics::DISP_NO_HULL != 0) as u8) | (((d.flags & physics::DISP_NO_RAY != 0) as u8) << 1));
                    dcont.push(if d.contents == 0 { bsp::CONTENTS_SOLID } else { d.contents });
                    let q = ti / 2;
                    let (mut qx, mut qy, mut m, mut sh) = (q % qw, q / qw, 0u32, 0u32);
                    while qx != 0 {
                        m |= ((qx & 1) as u32) << sh;
                        sh += 2;
                        qx >>= 1;
                    }
                    sh = 1;
                    while qy != 0 {
                        m |= ((qy & 1) as u32) << sh;
                        sh += 2;
                        qy >>= 1;
                    }
                    dkey.push(((di as u32) << 16) | (m << 1) | (ti as u32 & 1));
                }
                disp.push([d.vertices[t[0] as usize], d.vertices[t[2] as usize], d.vertices[t[1] as usize]]);
                let a: f32 = t.iter().map(|&v| d.alpha.get(v as usize).copied().unwrap_or(0.0)).sum::<f32>() / 3.0;
                dtex.push(if d.texinfo >= 0 && a > 127.5 { d.texinfo | physics::DISP_SURFPROP2 } else { d.texinfo });
            }
        }
        let mut props = Self::from_tris(extra, &[], PROP_CELL);
        if let Some(pr) = props.as_mut() {
            if counts.iter().sum::<usize>() == extra.len() && !counts.is_empty() {
                let mut ranges = Vec::with_capacity(counts.len());
                let mut kept = 0u32;
                let mut si = 0usize;
                for &c in counts {
                    let a = kept;
                    for v in &extra[si..si + c] {
                        let n = cross(sub(v[1], v[0]), sub(v[2], v[0]));
                        if dot(n, n).sqrt() >= 1e-9 {
                            kept += 1;
                        }
                    }
                    si += c;
                    ranges.push((a, kept));
                }
                if kept as usize == pr.tris.len() {
                    pr.groups = Groups::build(&pr.tris, &ranges, PROP_CELL).map(Box::new);
                }
            }
        }
        let props = props.map(Box::new);
        let mut main = Self::from_tris(&disp, &dtex, CELL).or_else(|| props.as_ref().map(|_| Self::empty()))?;
        main.rules = true;
        for t in main.tris.iter_mut() {
            let n = cross(sub(t.v[1], t.v[0]), sub(t.v[2], t.v[0]));
            let ir = 1.0 / (dot(n, n).sqrt() + f32::EPSILON);
            t.n = [n[0] * ir, n[1] * ir, n[2] * ir];
        }
        if dfl.len() == main.tris.len() && dfl.iter().any(|&f| f != 0) {
            main.tflags = dfl;
        }
        if dkey.len() == main.tris.len() {
            main.tkey = dkey;
        }
        if dcont.len() == main.tris.len() && dcont.iter().any(|&f| f != bsp::CONTENTS_SOLID) {
            main.tcont = dcont;
        }
        main.props = props;
        Some(main)
    }

    fn empty() -> Self {
        Self { tris: Vec::new(), tex: Vec::new(), tflags: Vec::new(), tkey: Vec::new(), tcont: Vec::new(), rules: true, cell_start: vec![0], refs: Vec::new(), czlo: Vec::new(), czhi: Vec::new(), rzlo: Vec::new(), rzhi: Vec::new(), szlo: Vec::new(), szhi: Vec::new(), gx0: 0, gy0: 0, gw: 0, gh: 0, lo: [f32::MAX; 3], hi: [f32::MIN; 3], cell: CELL, icell: 1.0 / CELL, props: None, groups: None }
    }

    fn from_tris(src: &[[[f32; 3]; 3]], srctex: &[i32], cell: f32) -> Option<Self> {
        let mut tris = Vec::with_capacity(src.len());
        let mut tex = Vec::with_capacity(src.len());
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for (si, v) in src.iter().enumerate() {
            let v = *v;
            let n = cross(sub(v[1], v[0]), sub(v[2], v[0]));
            let len = dot(n, n).sqrt();
            if len < 1e-9 {
                continue;
            }
            let n = [n[0] / len, n[1] / len, n[2] / len];
            let mut tlo = [f32::MAX; 3];
            let mut thi = [f32::MIN; 3];
            for p in &v {
                for k in 0..3 {
                    tlo[k] = tlo[k].min(p[k]);
                    thi[k] = thi[k].max(p[k]);
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            tris.push(Tri { v, n, lo: tlo, hi: thi });
            tex.push(srctex.get(si).copied().unwrap_or(-1));
        }
        if tris.is_empty() {
            return None;
        }
        let gx0 = ffloor(lo[0] / cell);
        let gy0 = ffloor(lo[1] / cell);
        let gw = ffloor(hi[0] / cell) - gx0 + 1;
        let gh = ffloor(hi[1] / cell) - gy0 + 1;
        let num_cells = (gw * gh) as usize;
        let mut next = vec![0u32; num_cells];
        let mut czlo = vec![f32::MAX; num_cells];
        let mut czhi = vec![f32::MIN; num_cells];
        let cells_for = |t: &Tri| {
            let x0 = ffloor(t.lo[0] / cell) - gx0;
            let x1 = ffloor(t.hi[0] / cell) - gx0;
            let y0 = ffloor(t.lo[1] / cell) - gy0;
            let y1 = ffloor(t.hi[1] / cell) - gy0;
            (x0..=x1).flat_map(move |x| (y0..=y1).map(move |y| (x * gh + y) as usize))
        };
        for t in &tris {
            for ci in cells_for(t) {
                next[ci] += 1;
                czlo[ci] = czlo[ci].min(t.lo[2]);
                czhi[ci] = czhi[ci].max(t.hi[2]);
            }
        }
        let mut cell_start = Vec::with_capacity(num_cells + 1);
        let mut total_refs = 0;
        for cursor in &mut next {
            let start = total_refs;
            total_refs += *cursor;
            cell_start.push(start);
            *cursor = start;
        }
        cell_start.push(total_refs);
        let mut refs = vec![0; total_refs as usize];
        for (i, t) in tris.iter().enumerate() {
            for ci in cells_for(t) {
                let cursor = &mut next[ci];
                refs[*cursor as usize] = i as u32;
                *cursor += 1;
            }
        }
        let bw = (gw + BLOCK - 1) / BLOCK;
        let mut rzlo = vec![f32::MAX; (bw * gh) as usize];
        let mut rzhi = vec![f32::MIN; (bw * gh) as usize];
        for x in 0..gw {
            for y in 0..gh {
                let ci = (x * gh + y) as usize;
                let ri = ((x / BLOCK) * gh + y) as usize;
                rzlo[ri] = rzlo[ri].min(czlo[ci]);
                rzhi[ri] = rzhi[ri].max(czhi[ci]);
            }
        }
        let sw = (bw + SUPER - 1) / SUPER;
        let mut szlo = vec![f32::MAX; (sw * gh) as usize];
        let mut szhi = vec![f32::MIN; (sw * gh) as usize];
        for b in 0..bw {
            for y in 0..gh {
                let ri = (b * gh + y) as usize;
                let si = ((b / SUPER) * gh + y) as usize;
                szlo[si] = szlo[si].min(rzlo[ri]);
                szhi[si] = szhi[si].max(rzhi[ri]);
            }
        }
        Some(Self { tris, tex, tflags: Vec::new(), tkey: Vec::new(), tcont: Vec::new(), rules: false, cell_start, refs, czlo, czhi, rzlo, rzhi, szlo, szhi, gx0, gy0, gw, gh, lo, hi, cell, icell: 1.0 / cell, props: None, groups: None })
    }

    fn candidates(&self, start: [f32; 3], end: [f32; 3], plo: [f32; 2], phi: [f32; 2], lo: [f32; 3], hi: [f32; 3], out: &mut Vec<u32>, stamp: &mut Vec<u32>, gen: u32) {
        if stamp.len() < self.tris.len() {
            stamp.resize(self.tris.len(), 0);
        }
        let x0 = (ffloor(lo[0] / self.cell)).max(self.gx0);
        let x1 = (ffloor(hi[0] / self.cell)).min(self.gx0 + self.gw - 1);
        let gy1 = self.gy0 + self.gh - 1;
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        for x in x0..=x1 {
            let cx0 = x as f32 * self.cell;
            let cx1 = cx0 + self.cell;
            let (mut ta, mut tb) = (0.0f32, 1.0f32);
            if dx.abs() > 1e-6 {
                let t0 = (cx0 - phi[0] - start[0]) / dx;
                let t1 = (cx1 - plo[0] - start[0]) / dx;
                ta = t0.min(t1).max(0.0);
                tb = t0.max(t1).min(1.0);
                if ta > tb {
                    ta = ta.min(1.0);
                    tb = ta;
                }
            }
            let ya = start[1] + dy * ta;
            let yb = start[1] + dy * tb;
            let ylo = (ya.min(yb) + plo[1]).max(lo[1]);
            let yhi = (ya.max(yb) + phi[1]).min(hi[1]);
            let y0 = (ffloor(ylo / self.cell)).max(self.gy0);
            let y1 = (ffloor(yhi / self.cell)).min(gy1);
            for y in y0..=y1 {
                let ci = ((x - self.gx0) * self.gh + (y - self.gy0)) as usize;
                if self.czhi[ci] < lo[2] || self.czlo[ci] > hi[2] {
                    continue;
                }
                let (a, b) = (self.cell_start[ci] as usize, self.cell_start[ci + 1] as usize);
                for &i in &self.refs[a..b] {
                    let s = &mut stamp[i as usize];
                    if *s == gen {
                        continue;
                    }
                    let t = &self.tris[i as usize];
                    if t.hi[0] < lo[0] || t.lo[0] > hi[0] || t.hi[1] < lo[1] || t.lo[1] > hi[1] || t.hi[2] < lo[2] || t.lo[2] > hi[2] {
                        continue;
                    }
                    *s = gen;
                    out.push(i);
                }
            }
        }
    }

    fn ray_tri_stock(t: &Tri, start: [f32; 3], delta: [f32; 3]) -> Option<f32> {
        let e1 = sub(t.v[1], t.v[0]);
        let e2 = sub(t.v[2], t.v[0]);
        if dot(cross(e1, e2), delta) >= 0.0 {
            return None;
        }
        let p = cross(delta, e2);
        let det = dot(p, e1);
        if det.abs() < 1e-6 {
            return None;
        }
        let inv = 1.0 / det;
        let o = sub(start, t.v[0]);
        let u = dot(p, o) * inv;
        if u < 0.0 || u > 1.0 {
            return None;
        }
        let q = cross(o, e1);
        let v = dot(q, delta) * inv;
        if v < 0.0 || v + u > 1.0 {
            return None;
        }
        let tt = dot(q, e2) * inv;
        if tt < -1e-3 || tt > 1.0 + 1e-3 {
            return None;
        }
        Some(tt.clamp(0.0, 1.0))
    }
    fn ray_tri(t: &Tri, start: [f32; 3], delta: [f32; 3]) -> Option<f32> {
        let e1 = sub(t.v[1], t.v[0]);
        let e2 = sub(t.v[2], t.v[0]);
        let dn = dot(delta, t.n);
        if dn >= 0.0 {
            return None;
        }
        let p = cross(delta, e2);
        let det = dot(e1, p);
        if det.abs() < 1e-12 {
            return None;
        }
        let inv = 1.0 / det;
        let s = sub(start, t.v[0]);
        let u = dot(s, p) * inv;
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = cross(s, e1);
        let v = dot(delta, q) * inv;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }
        let tt = dot(e2, q) * inv;
        if !(0.0..=1.0).contains(&tt) {
            return None;
        }
        Some(tt)
    }

    fn box_tri(t: &Tri, cs: [f32; 3], ce: [f32; 3], ext: [f32; 3], prism: bool) -> Option<Sweep> {
        let mut sw = Sweep { start_frac: -1.0, end_frac: 1.0, normal: [0.0; 3], startout: false };
        let delta = sub(ce, cs);
        let one = |sw: &mut Sweep, a: [f32; 3], pe: f32| -> bool {
            let e = ext[0] * a[0].abs() + ext[1] * a[1].abs() + ext[2] * a[2].abs();
            let f0 = (dot(a, cs) - e) - pe;
            let f1 = (dot(a, ce) - e) - pe;
            sw.resolve(f0, f1, a)
        };
        let test = |sw: &mut Sweep, ai: usize, a: [f32; 3]| -> bool {
            let p0 = dot(a, t.v[0]);
            let p1 = dot(a, t.v[1]);
            let p2 = dot(a, t.v[2]);
            let tmin = p0.min(p1).min(p2);
            let tmax = p0.max(p1).max(p2);
            let e = ext[0] * a[0].abs() + ext[1] * a[1].abs() + ext[2] * a[2].abs();
            let s0 = dot(a, cs);
            let s1 = dot(a, ce);
            let front0 = (s0 - e) - tmax;
            let front1 = (s1 - e) - tmax;
            if !sw.resolve(front0, front1, a) {
                return false;
            }
            if ai == 0 {
                let back0 = tmin - (s0 + e);
                let back1 = tmin - (s1 + e);
                if back0 > 0.0 && back1 > 0.0 {
                    return false;
                }
                if back0 >= 0.0 && back1 <= 0.0 {
                    return false;
                }
                if back0 < 0.0 && back1 > 0.0 {
                    let den = back0 - back1;
                    let tt = if den != 0.0 { (back0 + DIST_EPSILON) / den } else { 0.0 };
                    if tt < sw.end_frac {
                        sw.end_frac = tt;
                    }
                }
            } else {
                let na_ = [-a[0], -a[1], -a[2]];
                let back0 = tmin - (s0 + e);
                let back1 = tmin - (s1 + e);
                if !sw.resolve(back0, back1, na_) {
                    return false;
                }
            }
            true
        };
        for k in 0..3 {
            let mut a = [0.0; 3];
            a[k] = 1.0;
            if !test(&mut sw, 1 + k, a) {
                return None;
            }
        }
        if prism {
            if !one(&mut sw, t.n, dot(t.n, t.v[0])) {
                return None;
            }
        } else if !test(&mut sw, 0, t.n) {
            return None;
        }
        let mut ai = 4;
        for i in 0..3 {
            let edge = sub(t.v[(i + 1) % 3], t.v[i]);
            for k in 0..3 {
                let mut bx = [0.0; 3];
                bx[k] = 1.0;
                let c = cross(edge, bx);
                let l = dot(c, c).sqrt();
                if l > 1e-6 {
                    let mut a = [c[0] / l, c[1] / l, c[2] / l];
                    if prism {
                        let mut pe = dot(a, t.v[i]);
                        if dot(a, t.v[(i + 2) % 3]) > pe {
                            a = [-a[0], -a[1], -a[2]];
                            pe = -pe;
                        }
                        if !one(&mut sw, a, pe) {
                            return None;
                        }
                    } else if !test(&mut sw, ai, a) {
                        return None;
                    }
                    ai += 1;
                }
            }
        }
        if sw.start_frac >= sw.end_frac && sw.start_frac >= 0.0 {
            return None;
        }
        if sw.start_frac >= 0.0 && dot(delta, sw.normal) > 0.0 {
            return None;
        }
        if cs != ce && sw.start_frac <= DIST_EPSILON && dot(delta, t.n) >= 0.0 {
            return None;
        }
        Some(sw)
    }

    fn leaf_gate(&self, i: u32, rs: [f32; 3], inv: [f32; 3], ext: [f32; 3]) -> bool {
        let t = &self.tris[i as usize];
        let (mut lo, mut hi) = (t.lo, t.hi);
        if let Some(&k) = self.tkey.get(i as usize) {
            let j = if k & 1 == 0 { i as usize + 1 } else { (i as usize).wrapping_sub(1) };
            if self.tkey.get(j) == Some(&(k ^ 1)) {
                let o = &self.tris[j];
                for a in 0..3 {
                    lo[a] = lo[a].min(o.lo[a]);
                    hi[a] = hi[a].max(o.hi[a]);
                }
            }
        }
        let mut en = f32::MIN;
        let mut ex = f32::MAX;
        for a in 0..3 {
            let h0 = ((lo[a] - rs[a]) - ext[a]) * inv[a];
            let h1 = ((hi[a] - rs[a]) + ext[a]) * inv[a];
            en = en.max(h0.min(h1));
            ex = ex.min(h0.max(h1));
        }
        en.max(0.0) <= ex.min(1.0)
    }

    fn box_overlap_stock(t: &Tri, start: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> bool {
        let amin = [start[0] + mins[0], start[1] + mins[1], start[2] + mins[2]];
        let amax = [start[0] + maxs[0], start[1] + maxs[1], start[2] + maxs[2]];
        let c = [0.5 * (amin[0] + amax[0]), 0.5 * (amin[1] + amax[1]), 0.5 * (amin[2] + amax[2])];
        let x = sub(amax, c);
        let p1 = sub(t.v[0], c);
        let p2 = sub(t.v[1], c);
        let p3 = sub(t.v[2], c);
        for k in 0..3 {
            let lo = p1[k].min(p2[k]).min(p3[k]);
            let hi = p1[k].max(p2[k]).max(p3[k]);
            if lo > x[k] || hi < -x[k] {
                return false;
            }
        }
        let range = |a: f32, b: f32, r: f32| if a < b { !(a > r || b < -r) } else { !(b > r || a < -r) };
        let ex = |ez: f32, ey: f32, a: [f32; 3], b: [f32; 3]| range(ez * a[1] - ey * a[2], ez * b[1] - ey * b[2], ez.abs() * x[1] + ey.abs() * x[2]);
        let ey_ = |ez: f32, exx: f32, a: [f32; 3], b: [f32; 3]| range(-ez * a[0] + exx * a[2], -ez * b[0] + exx * b[2], ez.abs() * x[0] + exx.abs() * x[2]);
        let ez1 = |eyy: f32, exx: f32, a: [f32; 3], b: [f32; 3]| {
            let d2 = eyy * a[0] - exx * a[1];
            let d3 = eyy * b[0] - exx * b[1];
            let r = eyy.abs() * x[0] + exx.abs() * x[1];
            if d3 < d2 { !(d3 > r || d2 < -r) } else { !(d2 > r || d3 < -r) }
        };
        let ez2 = |eyy: f32, exx: f32, a: [f32; 3], b: [f32; 3]| range(eyy * a[0] - exx * a[1], eyy * b[0] - exx * b[1], eyy.abs() * x[0] + exx.abs() * x[1]);
        let e = sub(p2, p1);
        if !ex(e[2], e[1], p1, p3) || !ey_(e[2], e[0], p1, p3) || !ez1(e[1], e[0], p2, p3) {
            return false;
        }
        let e = sub(p3, p2);
        if !ex(e[2], e[1], p1, p2) || !ey_(e[2], e[0], p1, p2) || !ez2(e[1], e[0], p1, p3) {
            return false;
        }
        let e = sub(p1, p3);
        if !ex(e[2], e[1], p1, p2) || !ey_(e[2], e[0], p1, p2) || !ez1(e[1], e[0], p2, p3) {
            return false;
        }
        let n = t.n;
        let dist = dot(n, t.v[0]);
        let bmin = sub(c, x);
        let bmax = [c[0] + x[0], c[1] + x[1], c[2] + x[2]];
        if let Some(ax) = (0..3).find(|&k| n[k] == 1.0) {
            return !(dist <= bmin[ax] || dist >= bmax[ax]);
        }
        let pick = |k: usize, hi: bool| if hi { bmax[k] } else { bmin[k] };
        let d1 = n[0] * pick(0, n[0] >= 0.0) + n[1] * pick(1, n[1] >= 0.0) + n[2] * pick(2, n[2] >= 0.0);
        let d2 = n[0] * pick(0, n[0] < 0.0) + n[1] * pick(1, n[1] < 0.0) + n[2] * pick(2, n[2] < 0.0);
        d1 >= dist && d2 < dist
    }

    fn box_tri_stock(t: &Tri, rs: [f32; 3], rd: [f32; 3], ext: [f32; 3]) -> Option<Sweep> {
        let mut sw = Sweep { start_frac: STOCK_INVALID_FRAC, end_frac: 1.0, normal: [0.0; 3], startout: false };
        let s = [t.v[0], t.v[2], t.v[1]];
        for ax in (0..3).rev() {
            let r0 = rs[ax];
            let re = ext[ax];
            let rdl = rd[ax];
            let vmin = s[0][ax].min(s[1][ax]).min(s[2][ax]);
            let fs = (vmin - re) - r0;
            let mut nn = [0.0; 3];
            nn[ax] = -1.0;
            if !sw.resolve(fs, fs - rdl, nn) {
                return None;
            }
            let vmax = s[0][ax].max(s[1][ax]).max(s[2][ax]);
            let fs = r0 - (vmax + re);
            nn[ax] = 1.0;
            if !sw.resolve(fs, fs + rdl, nn) {
                return None;
            }
        }
        let re = [rs[0] + rd[0], rs[1] + rd[1], rs[2] + rd[2]];
        let edges = [(sub(s[1], s[0]), s[0], s[2]), (sub(s[2], s[1]), s[1], s[0]), (sub(s[0], s[2]), s[2], s[1])];
        for axis in 0..3 {
            let a1 = (axis + 1) % 3;
            let a2 = (axis + 2) % 3;
            for &(e, on, off) in &edges {
                let mut n = [0.0f32; 3];
                match axis {
                    0 => { n[1] = e[2]; n[2] = -e[1]; }
                    1 => { n[0] = -e[2]; n[2] = e[0]; }
                    _ => { n[0] = e[1]; n[1] = -e[0]; }
                }
                let ir = 1.0 / (dot(n, n).sqrt() + f32::EPSILON);
                n = [n[0] * ir, n[1] * ir, n[2] * ir];
                if n[a1] == 0.0 || n[a2] == 0.0 {
                    continue;
                }
                let (p, q) = if axis == 1 { (2, 0) } else { (a1, a2) };
                let mut dist = (n[p] * on[p]) + (n[q] * on[q]);
                let od = (n[p] * off[p]) + (n[q] * off[q]);
                if !((od - dist).abs() < DIST_EPSILON) && od > dist {
                    n = [-n[0], -n[1], -n[2]];
                    dist = -dist;
                }
                n[axis] = 0.0;
                let x1 = if n[a1] < 0.0 { ext[a1] } else { -ext[a1] };
                let x2 = if n[a2] < 0.0 { ext[a2] } else { -ext[a2] };
                let ed = dist - ((n[a1] * x1) + (n[a2] * x2));
                let fs = (n[a1] * rs[a1]) + (n[a2] * rs[a2]) - ed;
                let fe = (n[a1] * re[a1]) + (n[a2] * re[a2]) - ed;
                if !sw.resolve(fs, fe, n) {
                    return None;
                }
            }
        }
        let n = t.n;
        let cx = [if n[0] < 0.0 { ext[0] } else { -ext[0] }, if n[1] < 0.0 { ext[1] } else { -ext[1] }, if n[2] < 0.0 { ext[2] } else { -ext[2] }];
        let pd = dot(n, s[0]);
        let ed = pd - dot(n, cx);
        let fs = dot(n, rs) - ed;
        let fe = dot(n, re) - ed;
        if !sw.resolve(fs, fe, n) {
            return None;
        }
        if sw.start_frac == STOCK_INVALID_FRAC {
            sw.startout = false;
            return Some(sw);
        }
        sw.startout = true;
        if sw.start_frac < sw.end_frac || (sw.start_frac - sw.end_frac).abs() < 0.001 {
            Some(sw)
        } else {
            None
        }
    }

    fn trace_ray(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], blo: [f32; 3], bhi: [f32; 3], maxf: f32) -> Option<DispHit> {
        let mask = MASK.with(|m| m.get());
        let off = [(maxs[0] + mins[0]) * 0.5, (maxs[1] + mins[1]) * 0.5, (maxs[2] + mins[2]) * 0.5];
        let cs = [start[0] + off[0], start[1] + off[1], start[2] + off[2]];
        let ce = [end[0] + off[0], end[1] + off[1], end[2] + off[2]];
        let delta = sub(ce, cs);
        let ginv = std::array::from_fn::<f32, 3, _>(|k| if delta[k] != 0.0 { 1.0 / delta[k] } else { f32::MAX });
        let plo = [mins[0] - 1.0, mins[1] - 1.0];
        let phi = [maxs[0] + 1.0, maxs[1] + 1.0];
        let x0 = (ffloor(blo[0]  * self.icell)).max(self.gx0);
        let x1 = (ffloor(bhi[0]  * self.icell)).min(self.gx0 + self.gw - 1);
        if x0 > x1 {
            return None;
        }
        let gy1 = self.gy0 + self.gh - 1;
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        let dz = end[2] - start[2];
        let idx = if dx != 0.0 { 1.0 / dx } else { 0.0 };
        let idy = if dy != 0.0 { 1.0 / dy } else { 0.0 };
        let mut best: Option<(f32, u32)> = None;
        let mut blo = blo;
        let mut bhi = bhi;
        if maxf < 1.0 {
            let f = (maxf + 1e-3).min(1.0);
            for k in 0..3 {
                let e = start[k] + (end[k] - start[k]) * f;
                blo[k] = blo[k].max(start[k].min(e) + mins[k] - 1.0);
                bhi[k] = bhi[k].min(start[k].max(e) + maxs[k] + 1.0);
            }
        }
        let bx0 = (x0 - self.gx0) / BLOCK;
        let bx1 = (x1 - self.gx0) / BLOCK;
        let nb = bx1 - bx0 + 1;
        let mut bc = 0;
        'blocks: while bc < nb {
            let bx = if dx >= 0.0 { bx0 + bc } else { bx1 - bc };
            bc += 1;
            {
                let sb = bx / SUPER;
                let (ga, gb) = if dx >= 0.0 { (bx, (sb * SUPER + SUPER - 1).min(bx1)) } else { ((sb * SUPER).max(bx0), bx) };
                let n_in = gb - ga + 1;
                if n_in > 1 {
                    let sxa = (self.gx0 + ga * BLOCK).max(x0);
                    let sxb = (self.gx0 + gb * BLOCK + BLOCK - 1).min(x1);
                    let (mut ta, mut tb) = (0.0f32, 1.0f32);
                    if dx.abs() > 1e-6 {
                        let t0 = (sxa as f32 * self.cell - phi[0] - start[0]) * idx;
                        let t1 = ((sxb + 1) as f32 * self.cell - plo[0] - start[0]) * idx;
                        ta = t0.min(t1).max(0.0);
                        tb = t0.max(t1).min(1.0);
                        if ta > tb {
                            ta = ta.min(1.0);
                            tb = ta;
                        }
                    }
                    let lim = best.map(|(bf, _)| bf.min(maxf)).unwrap_or(maxf);
                    if ta > lim + 1e-3 {
                        break 'blocks;
                    }
                    let tb = tb.min((lim + 1e-3).max(ta));
                    let ya = start[1] + dy * ta;
                    let yb = start[1] + dy * tb;
                    let ylo = (ya.min(yb) + plo[1]).max(blo[1]);
                    let yhi = (ya.max(yb) + phi[1]).min(bhi[1]);
                    let y0 = ffloor(ylo * self.icell).max(self.gy0);
                    let y1 = ffloor(yhi * self.icell).min(gy1);
                    let za = start[2] + dz * ta;
                    let zb = start[2] + dz * tb;
                    let zmin = za.min(zb) + mins[2] - 1.0;
                    let zmax = za.max(zb) + maxs[2] + 1.0;
                    let sbase = (sb * self.gh - self.gy0) as isize;
                    let mut any = false;
                    if y0 <= y1 {
                        for y in y0..=y1 {
                            let si = (sbase + y as isize) as usize;
                            if self.szhi[si] >= zmin && self.szlo[si] <= zmax {
                                any = true;
                                break;
                            }
                        }
                    }
                    if !any {
                        bc += n_in - 1;
                        continue 'blocks;
                    }
                }
            }
            let cxa = (self.gx0 + bx * BLOCK).max(x0);
            let cxb = (self.gx0 + bx * BLOCK + BLOCK - 1).min(x1);
            let bcx0 = cxa as f32 * self.cell;
            let bcx1 = (cxb + 1) as f32 * self.cell;
            let (mut ta, mut tb) = (0.0f32, 1.0f32);
            if dx.abs() > 1e-6 {
                let t0 = (bcx0 - phi[0] - start[0]) * idx;
                let t1 = (bcx1 - plo[0] - start[0]) * idx;
                ta = t0.min(t1).max(0.0);
                tb = t0.max(t1).min(1.0);
                if ta > tb {
                    ta = ta.min(1.0);
                    tb = ta;
                }
            }
            let lim = best.map(|(bf, _)| bf.min(maxf)).unwrap_or(maxf);
            if ta > lim + 1e-3 {
                break 'blocks;
            }
            let tb = tb.min((lim + 1e-3).max(ta));
            let ya = start[1] + dy * ta;
            let yb = start[1] + dy * tb;
            let ylo = (ya.min(yb) + plo[1]).max(blo[1]);
            let yhi = (ya.max(yb) + phi[1]).min(bhi[1]);
            let y0 = ffloor(ylo * self.icell).max(self.gy0);
            let y1 = ffloor(yhi * self.icell).min(gy1);
            if y0 > y1 {
                continue 'blocks;
            }
            let za = start[2] + dz * ta;
            let zb = start[2] + dz * tb;
            let bzmin = za.min(zb) + mins[2] - 1.0;
            let bzmax = za.max(zb) + maxs[2] + 1.0;
            let rb = (bx * self.gh - self.gy0) as isize;
            for y in y0..=y1 {
                let ri = (rb + y as isize) as usize;
                if self.rzhi[ri] < bzmin || self.rzlo[ri] > bzmax {
                    continue;
                }
                let (mut ra, mut rbb) = (ta, tb);
                if dy.abs() > 1e-6 {
                    let cy0 = y as f32 * self.cell;
                    let t0 = (cy0 - phi[1] - start[1]) * idy;
                    let t1 = (cy0 + self.cell - plo[1] - start[1]) * idy;
                    ra = ra.max(t0.min(t1));
                    rbb = rbb.min(t0.max(t1));
                    if ra > rbb {
                        continue;
                    }
                }
                let xa = start[0] + dx * ra;
                let xb = start[0] + dx * rbb;
                let rxlo = (xa.min(xb) + plo[0]).max(blo[0]);
                let rxhi = (xa.max(xb) + phi[0]).min(bhi[0]);
                let cx0 = ffloor(rxlo * self.icell).max(cxa);
                let cx1 = ffloor(rxhi * self.icell).min(cxb);
                if cx0 > cx1 {
                    continue;
                }
                let za = start[2] + dz * ra;
                let zb = start[2] + dz * rbb;
                let zmin = za.min(zb) + mins[2] - 1.0;
                let zmax = za.max(zb) + maxs[2] + 1.0;
                let ya = start[1] + dy * ra;
                let yb = start[1] + dy * rbb;
                let slo = [rxlo, (ya.min(yb) + plo[1]).max(blo[1]), zmin.max(blo[2])];
                let shi = [rxhi, (ya.max(yb) + phi[1]).min(bhi[1]), zmax.min(bhi[2])];
                for x in cx0..=cx1 {
                    let ci = ((x - self.gx0) * self.gh + (y - self.gy0)) as usize;
                    if self.czhi[ci] < zmin || self.czlo[ci] > zmax {
                        continue;
                    }
                    for &i in &self.refs[self.cell_start[ci] as usize..self.cell_start[ci + 1] as usize] {
                        if self.tflags.get(i as usize).is_some_and(|&f| f & 2 != 0) {
                            continue;
                        }
                        if self.tcont.get(i as usize).is_some_and(|&c| c & mask == 0) {
                            continue;
                        }
                        let t = &self.tris[i as usize];
                        if t.hi[0] < slo[0] || t.lo[0] > shi[0] || t.hi[1] < slo[1] || t.lo[1] > shi[1] || t.hi[2] < slo[2] || t.lo[2] > shi[2] {
                            continue;
                        }
                        if self.rules && !self.leaf_gate(i, cs, ginv, [DIST_EPSILON; 3]) {
                            continue;
                        }
                        if let Some(f) = if self.rules { Self::ray_tri_stock(t, cs, delta) } else { Self::ray_tri(t, cs, delta) } {
                            let better = match best {
                                None => true,
                                Some((bf, bi)) => f < bf || (f == bf && if self.rules { self.tkey.get(i as usize).copied().unwrap_or(i) < self.tkey.get(bi as usize).copied().unwrap_or(bi) } else { i < bi }),
                            };
                            if better {
                                best = Some((f, i));
                            }
                        }
                    }
                }
            }
        }
        if self.rules && self.gw > 0 && best.map(|(bf, _)| bf > 0.0).unwrap_or(true) && (0..3).all(|k| cs[k] - (delta[k] * 1e-3).abs() - 1.0 <= self.hi[k] && cs[k] + (delta[k] * 1e-3).abs() + 1.0 >= self.lo[k]) {
            let back = [cs[0] - delta[0] * 1e-3, cs[1] - delta[1] * 1e-3, cs[2] - delta[2] * 1e-3];
            let lo = [back[0].min(cs[0]) - 1.0, back[1].min(cs[1]) - 1.0, back[2].min(cs[2]) - 1.0];
            let hi = [back[0].max(cs[0]) + 1.0, back[1].max(cs[1]) + 1.0, back[2].max(cs[2]) + 1.0];
            let xa = ffloor(lo[0] * self.icell).max(self.gx0);
            let xb = ffloor(hi[0] * self.icell).min(self.gx0 + self.gw - 1);
            let ya = ffloor(lo[1] * self.icell).max(self.gy0);
            let yb = ffloor(hi[1] * self.icell).min(gy1);
            for x in xa..=xb {
                for y in ya..=yb {
                    let ci = ((x - self.gx0) * self.gh + (y - self.gy0)) as usize;
                    if self.czhi[ci] < lo[2] || self.czlo[ci] > hi[2] {
                        continue;
                    }
                    for &i in &self.refs[self.cell_start[ci] as usize..self.cell_start[ci + 1] as usize] {
                        if self.tflags.get(i as usize).is_some_and(|&f| f & 2 != 0) || self.tcont.get(i as usize).is_some_and(|&c| c & mask == 0) {
                            continue;
                        }
                        let t = &self.tris[i as usize];
                        if t.hi[0] < lo[0] || t.lo[0] > hi[0] || t.hi[1] < lo[1] || t.lo[1] > hi[1] || t.hi[2] < lo[2] || t.lo[2] > hi[2] {
                            continue;
                        }
                        if !self.leaf_gate(i, cs, ginv, [DIST_EPSILON; 3]) {
                            continue;
                        }
                        if let Some(f) = Self::ray_tri_stock(t, cs, delta) {
                            let better = match best {
                                None => true,
                                Some((bf, bi)) => f < bf || (f == bf && self.tkey.get(i as usize).copied().unwrap_or(i) < self.tkey.get(bi as usize).copied().unwrap_or(bi)),
                            };
                            if better && f <= maxf {
                                best = Some((f, i));
                            }
                        }
                    }
                }
            }
        }
        best.map(|(f, i)| DispHit { contents: self.tcont.get(i as usize).copied().unwrap_or(bsp::CONTENTS_SOLID), fraction: f, normal: self.tris[i as usize].n, startsolid: false, allsolid: false, studio: false, texinfo: self.tex.get(i as usize).copied().unwrap_or(-1) })
    }

    pub fn trace(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<DispHit> {
        self.trace_max(start, end, mins, maxs, 1.0)
    }

    pub fn trace_max(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], maxf: f32) -> Option<DispHit> {
        let own = self.trace_own(start, end, mins, maxs, maxf);
        let Some(p) = self.props.as_ref() else { return own };
        if own.as_ref().is_some_and(|h| h.allsolid) {
            return own;
        }
        let lim = own.as_ref().map(|h| if h.startsolid && !self.rules { maxf } else { h.fraction }).unwrap_or(maxf);
        let boxq = !(mins == [0.0; 3] && maxs == [0.0; 3]);
        let inside = boxq && p.hull_contains([start[0] + (mins[0] + maxs[0]) * 0.5, start[1] + (mins[1] + maxs[1]) * 0.5, start[2] + (mins[2] + maxs[2]) * 0.5]);
        let mut ph = match p.trace_own(start, end, mins, maxs, lim) {
            Some(h) if !inside => h,
            _ if inside => DispHit { contents: 1, fraction: 0.0, normal: [0.0; 3], startsolid: true, allsolid: true, studio: false, texinfo: -1 },
            _ => return own,
        };
        ph.studio = true;
        if ph.fraction <= 0.0 && !ph.startsolid && !(mins == [0.0; 3] && maxs == [0.0; 3]) {
            ph.startsolid = true;
            ph.allsolid = true;
            ph.normal = [0.0; 3];
        }
        if mins == [0.0; 3] && maxs == [0.0; 3] && !ph.startsolid && ph.fraction > 0.0 && ph.fraction < 1.0 {
            let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
            let cosl = (d[0] * ph.normal[0] + d[1] * ph.normal[1] + d[2] * ph.normal[2]).abs();
            if cosl > 1e-6 {
                ph.fraction = (ph.fraction - 0.03125 / cosl).max(0.0);
            }
        }
        match own {
            None => Some(ph),
            Some(h) if ph.allsolid || ph.fraction < h.fraction || (ph.startsolid && ph.fraction <= h.fraction && !h.startsolid) => {
                ph.startsolid |= h.startsolid;
                Some(ph)
            }
            Some(mut h) => {
                h.startsolid |= ph.startsolid;
                Some(h)
            }
        }
    }

    fn hull_sweep(&self, gr: &Groups, g: &Group, cs: [f32; 3], ce: [f32; 3], ext: [f32; 3]) -> Option<Sweep> {
        let tris = &self.tris[g.a as usize..g.b as usize];
        let verts = &gr.hv[g.v0 as usize..g.v1 as usize];
        let mut sw = Sweep { start_frac: -1.0, end_frac: 1.0, normal: [0.0; 3], startout: false };
        let axis = |sw: &mut Sweep, ax: [f32; 3], two: bool| -> bool {
            let mut h0 = f32::MAX;
            let mut h1 = f32::MIN;
            for v in verts {
                let p = dot(ax, *v);
                h0 = h0.min(p);
                h1 = h1.max(p);
            }
            let r = ext[0] * ax[0].abs() + ext[1] * ax[1].abs() + ext[2] * ax[2].abs();
            let s0 = dot(ax, cs);
            let s1 = dot(ax, ce);
            if !sw.resolve((s0 - r) - h1, (s1 - r) - h1, ax) {
                return false;
            }
            !two || sw.resolve(h0 - (s0 + r), h0 - (s1 + r), [-ax[0], -ax[1], -ax[2]])
        };
        for k in 0..3 {
            let mut ax = [0.0; 3];
            ax[k] = 1.0;
            if !axis(&mut sw, ax, true) {
                return None;
            }
        }
        for t in tris {
            if !axis(&mut sw, t.n, false) {
                return None;
            }
        }
        for &edge in &gr.he[g.e0 as usize..g.e1 as usize] {
            {
                for k in 0..3 {
                    let mut bx = [0.0; 3];
                    bx[k] = 1.0;
                    let c = cross(edge, bx);
                    let l = dot(c, c).sqrt();
                    if l > 1e-6 && !axis(&mut sw, [c[0] / l, c[1] / l, c[2] / l], true) {
                        return None;
                    }
                }
            }
        }
        if sw.start_frac >= sw.end_frac && sw.start_frac >= 0.0 {
            return None;
        }
        Some(sw)
    }

    fn hull_contains(&self, c: [f32; 3]) -> bool {
        let Some(gr) = self.groups.as_deref() else { return false };
        let mut gl: Vec<u32> = Vec::new();
        gr.gather(c, c, &mut gl);
        gl.iter().any(|&gi| {
            let g = &gr.g[gi as usize];
            g.b > g.a && (g.a..g.b).all(|i| {
                let t = &self.tris[i as usize];
                dot(t.n, sub(c, t.v[0])) <= 0.0
            })
        })
    }

    fn trace_own(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], maxf: f32) -> Option<DispHit> {
        let mask = MASK.with(|m| m.get());
        let mut blo = [0.0f32; 3];
        let mut bhi = [0.0f32; 3];
        for k in 0..3 {
            blo[k] = start[k].min(end[k]) + mins[k] - 1.0;
            bhi[k] = start[k].max(end[k]) + maxs[k] + 1.0;
            if bhi[k] < self.lo[k] || blo[k] > self.hi[k] {
                return None;
            }
        }
        let ext = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
        let is_ray = ext[0] < 1e-6 && ext[1] < 1e-6 && ext[2] < 1e-6;
        if is_ray {
            return self.trace_ray(start, end, mins, maxs, blo, bhi, maxf);
        }
        let (mut cand, mut stamp, gen) = CAND.with(|c| {
            let mut c = c.borrow_mut();
            c.2 = c.2.wrapping_add(1);
            if c.2 == 0 {
                c.1.iter_mut().for_each(|s| *s = 0);
                c.2 = 1;
            }
            (std::mem::take(&mut c.0), std::mem::take(&mut c.1), c.2)
        });
        cand.clear();
        let mut cend = end;
        if maxf < 1.0 {
            let f = (maxf + 1e-3).min(1.0);
            for k in 0..3 {
                cend[k] = start[k] + (end[k] - start[k]) * f;
                blo[k] = blo[k].max(start[k].min(cend[k]) + mins[k] - 1.0);
                bhi[k] = bhi[k].min(start[k].max(cend[k]) + maxs[k] + 1.0);
            }
        }
        if self.groups.is_none() {
            self.candidates(start, cend, [mins[0] - 1.0, mins[1] - 1.0], [maxs[0] + 1.0, maxs[1] + 1.0], blo, bhi, &mut cand, &mut stamp, gen);
        }
        let mut best_i = u32::MAX;
        let rank = |b: &DispHit| if b.allsolid { 0u8 } else if b.startsolid { 1 } else { 2 };
        let off = [(maxs[0] + mins[0]) * 0.5, (maxs[1] + mins[1]) * 0.5, (maxs[2] + mins[2]) * 0.5];
        let cs = [start[0] + off[0], start[1] + off[1], start[2] + off[2]];
        let ce = [end[0] + off[0], end[1] + off[1], end[2] + off[2]];
        let delta = sub(ce, cs);
        let rd = sub(end, start);
        let moving = cs != ce;
        let zbot = cs[2] - ext[2];
        let ztop = cs[2] + ext[2];
        let up = moving && ce[2] >= cs[2];
        let down = moving && ce[2] <= cs[2];
        let mut best: Option<DispHit> = None;
        let mut order: Vec<(f32, u32)> = Vec::with_capacity(cand.len());
        let rules = self.rules;
        let kf = |i: u32| self.tkey.get(i as usize).copied().unwrap_or(i);
        let ginv = std::array::from_fn::<f32, 3, _>(|k| if rd[k] != 0.0 { 1.0 / rd[k] } else { f32::MAX });
        let gext = [ext[0] + DIST_EPSILON, ext[1] + DIST_EPSILON, ext[2] + DIST_EPSILON];
        let bneg = std::cell::Cell::new(false);
        let mut test = |i: u32, best: &mut Option<DispHit>, best_i: &mut u32| {
                let t = &self.tris[i as usize];
                if let Some(&fl) = self.tflags.get(i as usize) {
                    if (is_ray && fl & 2 != 0) || (!is_ray && fl & 1 != 0) {
                        return;
                    }
                }
                if self.tcont.get(i as usize).is_some_and(|&c| c & mask == 0) {
                    return;
                }
                if rules && dot(t.n, rd) > DIST_EPSILON {
                    return;
                }
                if (up && t.hi[2] < zbot) || (down && t.lo[2] > ztop) {
                    return;
                }
                let mut skip = false;
                for k in 0..3 {
                    if t.hi[k] < blo[k] || t.lo[k] > bhi[k] {
                        skip = true;
                        break;
                    }
                }
                if skip {
                    return;
                }
                if is_ray {
                    if rules && !self.leaf_gate(i, cs, ginv, [DIST_EPSILON; 3]) {
                        return;
                    }
                    if let Some(f) = if rules { Self::ray_tri_stock(t, cs, delta) } else { Self::ray_tri(t, cs, delta) } {
                        if best.as_ref().map(|b| f < b.fraction || (f == b.fraction && kf(i) < kf(*best_i))).unwrap_or(true) {
                            *best = Some(DispHit { contents: 1, fraction: f, normal: t.n, startsolid: false, allsolid: false, studio: false, texinfo: -1 });
                            *best_i = i;
                        }
                    }
                    return;
                }
                let pr = ext[0] * t.n[0].abs() + ext[1] * t.n[1].abs() + ext[2] * t.n[2].abs() + 1.0;
                let pd = dot(t.v[0], t.n);
                let d0 = dot(cs, t.n) - pd;
                let d1 = dot(ce, t.n) - pd;
                if (d0 > pr && d1 > pr) || (!rules && d0 < -pr && d1 < -pr) {
                    return;
                }
                if rules {
                    if !moving {
                        if Self::box_overlap_stock(t, start, mins, maxs) && best.as_ref().map(|b| !b.allsolid || kf(i) < kf(*best_i)).unwrap_or(true) {
                            *best = Some(DispHit { contents: 1, fraction: 0.0, normal: [0.0; 3], startsolid: true, allsolid: true, studio: false, texinfo: -1 });
                            *best_i = i;
                            bneg.set(false);
                        }
                        return;
                    }
                    if !self.leaf_gate(i, cs, ginv, gext) {
                        return;
                    }
                    let Some(sw) = Self::box_tri_stock(t, cs, rd, ext) else { return };
                    if !sw.startout {
                        return;
                    }
                    let f = sw.start_frac.max(0.0);
                    let neg = sw.start_frac < 0.0;
                    let win = |b: &DispHit| !b.startsolid && (f < b.fraction || (f == b.fraction && if neg { !bneg.get() || kf(i) > kf(*best_i) } else { !bneg.get() && kf(i) < kf(*best_i) }));
                    if best.as_ref().map(win).unwrap_or(true) {
                        *best = Some(DispHit { contents: 1, fraction: f, normal: sw.normal, startsolid: false, allsolid: false, studio: false, texinfo: -1 });
                        *best_i = i;
                        bneg.set(neg);
                    }
                    return;
                }
                let Some(sw) = Self::box_tri(t, cs, ce, ext, rules) else { return };
                if rules && sw.start_frac < 0.0 && !sw.startout {
                    if sw.end_frac < 1.0 {
                        return;
                    }
                    if best.as_ref().map(|b| !b.allsolid || i < *best_i).unwrap_or(true) {
                        *best = Some(DispHit { contents: 1, fraction: 0.0, normal: [0.0; 3], startsolid: true, allsolid: true, studio: false, texinfo: -1 });
                        *best_i = i;
                    }
                    return;
                }
                if sw.start_frac < 0.0 && moving {
                    if dot(delta, t.n) >= 0.0 {
                        return;
                    }
                    if best.as_ref().map(|b| !b.startsolid && (0.0 < b.fraction || (0.0 == b.fraction && i < *best_i))).unwrap_or(true) {
                        let n = if sw.startout && sw.normal != [0.0; 3] { sw.normal } else { t.n };
                        *best = Some(DispHit { contents: 1, fraction: 0.0, normal: n, startsolid: false, allsolid: false, studio: false, texinfo: -1 });
                        *best_i = i;
                    }
                    return;
                }
                if sw.start_frac < 0.0 {
                    let all = sw.end_frac >= 1.0;
                    let rn = if all { 0u8 } else { 1 };
                    let keep = best.as_ref().map(|b| rn < rank(b) || (rn == rank(b) && i < *best_i)).unwrap_or(true);
                    if keep {
                        *best = Some(DispHit { contents: 1, fraction: 0.0, normal: [0.0; 3], startsolid: true, allsolid: all, studio: false, texinfo: -1 });
                        *best_i = i;
                    }
                    return;
                }
                let f = sw.start_frac.max(0.0);
                if best.as_ref().map(|b| !b.startsolid && (f < b.fraction || (f == b.fraction && i < *best_i))).unwrap_or(true) {
                    *best = Some(DispHit { contents: 1, fraction: f, normal: sw.normal, startsolid: false, allsolid: false, studio: false, texinfo: -1 });
                    *best_i = i;
                }
        };
        if let Some(gr) = self.groups.as_deref() {
            let mut gl: Vec<u32> = Vec::new();
            gr.gather(blo, bhi, &mut gl);
            let mut gorder: Vec<(f32, u32)> = Vec::with_capacity(gl.len());
            for &gi in &gl {
                let g = &gr.g[gi as usize];
                let lo = [g.lo[0] - ext[0] - 1.0, g.lo[1] - ext[1] - 1.0, g.lo[2] - ext[2] - 1.0];
                let hi = [g.hi[0] + ext[0] + 1.0, g.hi[1] + ext[1] + 1.0, g.hi[2] + ext[2] + 1.0];
                if let Some(te) = seg_enter(cs, delta, lo, hi) {
                    gorder.push((te, gi));
                }
            }
            gorder.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for &(gte, gi) in &gorder {
                if let Some(b) = best.as_ref() {
                    if !b.startsolid && gte > b.fraction + 1e-4 {
                        break;
                    }
                }
                let g = &gr.g[gi as usize];
                if !is_ray && !rules {
                    let Some(sw) = self.hull_sweep(gr, g, cs, ce, ext) else { continue };
                    if sw.start_frac < 0.0 {
                        if best.as_ref().map(|b| !b.allsolid).unwrap_or(true) {
                            best = Some(DispHit { contents: 1, fraction: 0.0, normal: [0.0; 3], startsolid: true, allsolid: true, studio: false, texinfo: -1 });
                            best_i = g.a;
                        }
                        continue;
                    }
                    if moving && dot(delta, sw.normal) > 0.0 {
                        continue;
                    }
                    let f = sw.start_frac;
                    if best.as_ref().map(|b| !b.startsolid && f < b.fraction).unwrap_or(true) {
                        best = Some(DispHit { contents: 1, fraction: f, normal: sw.normal, startsolid: false, allsolid: false, studio: false, texinfo: -1 });
                        best_i = g.a;
                    }
                    continue;
                }
                for i in g.a..g.b {
                    let t = &self.tris[i as usize];
                    let lo = [t.lo[0] - ext[0] - 1.0, t.lo[1] - ext[1] - 1.0, t.lo[2] - ext[2] - 1.0];
                    let hi = [t.hi[0] + ext[0] + 1.0, t.hi[1] + ext[1] + 1.0, t.hi[2] + ext[2] + 1.0];
                    let Some(te) = seg_enter(cs, delta, lo, hi) else { continue };
                    if let Some(b) = best.as_ref() {
                        if !b.startsolid && te > b.fraction + 1e-4 {
                            continue;
                        }
                    }
                    test(i, &mut best, &mut best_i);
                }
            }
        } else {
            for &i in &cand {
                let t = &self.tris[i as usize];
                let lo = [t.lo[0] - ext[0] - 1.0, t.lo[1] - ext[1] - 1.0, t.lo[2] - ext[2] - 1.0];
                let hi = [t.hi[0] + ext[0] + 1.0, t.hi[1] + ext[1] + 1.0, t.hi[2] + ext[2] + 1.0];
                if let Some(te) = seg_enter(cs, delta, lo, hi) {
                    order.push((te, i));
                }
            }
            order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for &(te, i) in &order {
                if let Some(b) = best.as_ref() {
                    if !b.startsolid && te > b.fraction + 1e-4 {
                        break;
                    }
                }
                test(i, &mut best, &mut best_i);
            }
        }
        CAND.with(|c| {
            let mut c = c.borrow_mut();
            c.0 = cand;
            c.1 = stamp;
        });
        if let Some(b) = best.as_mut() {
            if best_i != u32::MAX {
                b.texinfo = self.tex.get(best_i as usize).copied().unwrap_or(-1);
                b.contents = self.tcont.get(best_i as usize).copied().unwrap_or(bsp::CONTENTS_SOLID);
            }
        }
        best
    }

    pub fn sweep(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
        let h = self.trace(start, end, mins, maxs)?;
        if h.startsolid {
            return None;
        }
        Some((h.fraction, h.normal, false))
    }

    pub fn sweep_player(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
        let h = self.trace(start, end, mins, maxs)?;
        Some((if h.startsolid { 0.0 } else { h.fraction }, h.normal, h.startsolid))
    }
}

thread_local! {
    static CAND: std::cell::RefCell<(Vec<u32>, Vec<u32>, u32)> = const { std::cell::RefCell::new((Vec::new(), Vec::new(), 0)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(d: &DispCollision, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<DispHit> {
        let ext = std::array::from_fn(|k| (maxs[k] - mins[k]) * 0.5);
        let off = std::array::from_fn::<_, 3, _>(|k| (maxs[k] + mins[k]) * 0.5);
        let cs = std::array::from_fn(|k| start[k] + off[k]);
        let ce: [f32; 3] = std::array::from_fn(|k| end[k] + off[k]);
        let rd = sub(end, start);
        let moving = cs != ce;
        let mut order: Vec<usize> = (0..d.tris.len()).collect();
        order.sort_by_key(|&i| d.tkey.get(i).copied().unwrap_or(i as u32));
        if !moving {
            return order.iter().find(|&&i| DispCollision::box_overlap_stock(&d.tris[i], start, mins, maxs)).map(|&i| DispHit { contents: 1, fraction: 0.0, normal: [0.0; 3], startsolid: true, allsolid: true, studio: false, texinfo: d.tex[i] });
        }
        let mut frac = 1.0f32;
        let mut best: Option<DispHit> = None;
        for &i in &order {
            let t = &d.tris[i];
            if dot(t.n, rd) > DIST_EPSILON {
                continue;
            }
            let ginv = std::array::from_fn::<f32, 3, _>(|k| if rd[k] != 0.0 { 1.0 / rd[k] } else { f32::MAX });
            if !d.leaf_gate(i as u32, cs, ginv, [ext[0] + DIST_EPSILON, ext[1] + DIST_EPSILON, ext[2] + DIST_EPSILON]) {
                continue;
            }
            let Some(sw) = DispCollision::box_tri_stock(t, cs, rd, ext) else { continue };
            if !sw.startout || sw.start_frac >= frac {
                continue;
            }
            frac = sw.start_frac.max(0.0);
            best = Some(DispHit { contents: 1, fraction: frac, normal: sw.normal, startsolid: false, allsolid: false, studio: false, texinfo: d.tex[i] });
        }
        best
    }



    fn test_map() -> Option<bsp::Bsp> {
        ["garrysmod/maps/gm_construct.bsp", "D:/StockColl/garrysmod/maps/gm_construct.bsp"].iter().find_map(|p| bsp::Bsp::open(p).ok())
    }

    #[test]
    fn long_rays_match_reference() {
        let Some(b) = test_map() else { return };
        let Some(d) = DispCollision::build(&b) else { return };
        let mut s: u64 = 0x2545f4914f6cdd1d;
        let mut rnd = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f32 / (1u64 << 53) as f32
        };
        let mut hits = 0;
        for n in 0..20000 {
            let ti = ((rnd() * d.tris.len() as f32) as usize).min(d.tris.len() - 1);
            let v = d.tris[ti].v[0];
            let start = [v[0] + (rnd() - 0.5) * 400.0, v[1] + (rnd() - 0.5) * 400.0, v[2] + rnd() * 300.0];
            let len = [8000.0, 300.0, 32768.0][n % 3];
            let mut dir = [rnd() - 0.5, rnd() - 0.5, (rnd() - 0.6) * 0.4];
            let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(1e-6);
            for k in 0..3 {
                dir[k] = dir[k] / l * len;
            }
            let end = [start[0] + dir[0], start[1] + dir[1], start[2] + dir[2]];
            let a = d.trace_max(start, end, [0.0; 3], [0.0; 3], 1.0);
            let delta = sub(end, start);
            let mut rb: Option<(f32, usize)> = None;
            let mut order: Vec<usize> = (0..d.tris.len()).collect();
            order.sort_by_key(|&i| d.tkey.get(i).copied().unwrap_or(i as u32));
            let ginv = std::array::from_fn::<f32, 3, _>(|k| if delta[k] != 0.0 { 1.0 / delta[k] } else { f32::MAX });
            for &i in &order {
                if !d.leaf_gate(i as u32, start, ginv, [DIST_EPSILON; 3]) {
                    continue;
                }
                if let Some(f) = DispCollision::ray_tri_stock(&d.tris[i], start, delta) {
                    if rb.map(|(bf, _)| f < bf).unwrap_or(true) {
                        rb = Some((f, i));
                    }
                }
            }
            let r = rb.map(|(f, i)| DispHit { contents: 1, fraction: f, normal: d.tris[i].n, startsolid: false, allsolid: false, studio: false, texinfo: -1 });
            match (&a, &r) {
                (None, None) => {}
                (Some(x), Some(y)) => {
                    hits += 1;
                    assert!(x.fraction == y.fraction && x.normal == y.normal, "ray {n}: {} vs {}", x.fraction, y.fraction);
                }
                _ => panic!("ray {n} presence differs: {:?} vs {:?}", a.as_ref().map(|h| h.fraction), r.as_ref().map(|h| h.fraction)),
            }
        }
        assert!(hits > 1000, "too few hits {hits}");
    }

    #[test]
    fn unsorted_candidates_match_sorted_order() {
        let Some(b) = test_map() else { return };
        let Some(d) = DispCollision::build(&b) else { return };
        let mut s: u64 = 0x9e3779b97f4a7c15;
        let mut rnd = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f32 / (1u64 << 53) as f32
        };
        let mut hits = 0;
        for n in 0..40000 {
            let ti = ((rnd() * d.tris.len() as f32) as usize).min(d.tris.len() - 1);
            let v = d.tris[ti].v[0];
            let start = [v[0] + (rnd() - 0.5) * 120.0, v[1] + (rnd() - 0.5) * 120.0, v[2] + (rnd() - 0.3) * 100.0];
            let len = if n % 3 == 0 { 600.0 } else { 40.0 };
            let end = [start[0] + (rnd() - 0.5) * len, start[1] + (rnd() - 0.5) * len, start[2] + (rnd() - 0.5) * len];
            let end = if n % 8 == 0 { start } else { end };
            let (mins, maxs) = if n % 2 == 0 { ([-16.0, -16.0, 0.0], [16.0, 16.0, 72.0]) } else { ([-16.0, -16.0, 0.0], [16.0, 16.0, 36.0]) };
            let a = d.trace_max(start, end, mins, maxs, 1.0);
            let r = reference(&d, start, end, mins, maxs);
            let fields = |h: &DispHit| (h.fraction, h.normal, h.startsolid, h.allsolid, h.studio, h.texinfo);
            assert_eq!(a.as_ref().map(fields), r.as_ref().map(fields), "trace {n} from {start:?} to {end:?}");
            hits += usize::from(a.is_some());
        }
        assert!(hits > 1000, "too few hits {hits}");
    }
}

fn seg_enter(o: [f32; 3], d: [f32; 3], lo: [f32; 3], hi: [f32; 3]) -> Option<f32> {
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    for k in 0..3 {
        if d[k].abs() < 1e-12 {
            if o[k] < lo[k] || o[k] > hi[k] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d[k];
        let (mut a, mut b) = ((lo[k] - o[k]) * inv, (hi[k] - o[k]) * inv);
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        t0 = t0.max(a);
        t1 = t1.min(b);
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}
