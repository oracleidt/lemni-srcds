const DIST_EPSILON: f32 = 0.03125;
const CELL: f32 = 64.0;

struct Tri {
    v: [[f32; 3]; 3],
    n: [f32; 3],
    d: f32,
    lo: [f32; 3],
    hi: [f32; 3],
}

pub struct DispCollision {
    tris: Vec<Tri>,
    cells: Vec<Vec<u32>>,
    czlo: Vec<f32>,
    czhi: Vec<f32>,
    colzlo: Vec<f32>,
    colzhi: Vec<f32>,
    gx0: i32,
    gy0: i32,
    gw: i32,
    gh: i32,
    lo: [f32; 3],
    hi: [f32; 3],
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

pub struct DispHit {
    pub fraction: f32,
    pub normal: [f32; 3],
    pub startsolid: bool,
    pub allsolid: bool,
}

impl DispCollision {
    pub fn build(b: &bsp::Bsp) -> Option<Self> {
        let col = physics::BspCollision::build(b).ok()?;
        let mut tris = Vec::new();
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for d in &col.displacements {
            for t in &d.indices {
                let v = [d.vertices[t[0] as usize], d.vertices[t[2] as usize], d.vertices[t[1] as usize]];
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
                tris.push(Tri { v, n, d: dot(n, v[0]), lo: tlo, hi: thi });
            }
        }
        if tris.is_empty() {
            return None;
        }
        let gx0 = (lo[0] / CELL).floor() as i32;
        let gy0 = (lo[1] / CELL).floor() as i32;
        let gw = (hi[0] / CELL).floor() as i32 - gx0 + 1;
        let gh = (hi[1] / CELL).floor() as i32 - gy0 + 1;
        let mut cells: Vec<Vec<u32>> = vec![Vec::new(); (gw * gh) as usize];
        for (i, t) in tris.iter().enumerate() {
            let x0 = (t.lo[0] / CELL).floor() as i32;
            let x1 = (t.hi[0] / CELL).floor() as i32;
            let y0 = (t.lo[1] / CELL).floor() as i32;
            let y1 = (t.hi[1] / CELL).floor() as i32;
            for x in x0..=x1 {
                for y in y0..=y1 {
                    cells[((x - gx0) * gh + (y - gy0)) as usize].push(i as u32);
                }
            }
        }
        let mut czlo = vec![f32::MAX; cells.len()];
        let mut czhi = vec![f32::MIN; cells.len()];
        for (ci, c) in cells.iter().enumerate() {
            for &i in c {
                let t = &tris[i as usize];
                czlo[ci] = czlo[ci].min(t.lo[2]);
                czhi[ci] = czhi[ci].max(t.hi[2]);
            }
        }
        let mut colzlo = vec![f32::MAX; gw as usize];
        let mut colzhi = vec![f32::MIN; gw as usize];
        for x in 0..gw as usize {
            for y in 0..gh as usize {
                let ci = x * gh as usize + y;
                colzlo[x] = colzlo[x].min(czlo[ci]);
                colzhi[x] = colzhi[x].max(czhi[ci]);
            }
        }
        Some(Self { tris, cells, czlo, czhi, colzlo, colzhi, gx0, gy0, gw, gh, lo, hi })
    }

    fn candidates(&self, start: [f32; 3], end: [f32; 3], plo: [f32; 2], phi: [f32; 2], lo: [f32; 3], hi: [f32; 3], out: &mut Vec<u32>, stamp: &mut Vec<u32>, gen: u32) {
        if stamp.len() < self.tris.len() {
            stamp.resize(self.tris.len(), 0);
        }
        let x0 = ((lo[0] / CELL).floor() as i32).max(self.gx0);
        let x1 = ((hi[0] / CELL).floor() as i32).min(self.gx0 + self.gw - 1);
        let gy1 = self.gy0 + self.gh - 1;
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        for x in x0..=x1 {
            let cx0 = x as f32 * CELL;
            let cx1 = cx0 + CELL;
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
            let y0 = ((ylo / CELL).floor() as i32).max(self.gy0);
            let y1 = ((yhi / CELL).floor() as i32).min(gy1);
            for y in y0..=y1 {
                let ci = ((x - self.gx0) * self.gh + (y - self.gy0)) as usize;
                if self.czhi[ci] < lo[2] || self.czlo[ci] > hi[2] {
                    continue;
                }
                for &i in &self.cells[ci] {
                    let s = &mut stamp[i as usize];
                    if *s != gen {
                        *s = gen;
                        out.push(i);
                    }
                }
            }
        }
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

    fn box_tri(t: &Tri, cs: [f32; 3], ce: [f32; 3], ext: [f32; 3]) -> Option<Sweep> {
        let mut sw = Sweep { start_frac: -1.0, end_frac: 1.0, normal: [0.0; 3], startout: false };
        let delta = sub(ce, cs);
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
        if !test(&mut sw, 0, t.n) {
            return None;
        }
        for k in 0..3 {
            let mut a = [0.0; 3];
            a[k] = 1.0;
            if !test(&mut sw, 1 + k, a) {
                return None;
            }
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
                    if !test(&mut sw, ai, [c[0] / l, c[1] / l, c[2] / l]) {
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
        Some(sw)
    }

    fn trace_ray(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], blo: [f32; 3], bhi: [f32; 3], maxf: f32) -> Option<DispHit> {
        let off = [(maxs[0] + mins[0]) * 0.5, (maxs[1] + mins[1]) * 0.5, (maxs[2] + mins[2]) * 0.5];
        let cs = [start[0] + off[0], start[1] + off[1], start[2] + off[2]];
        let ce = [end[0] + off[0], end[1] + off[1], end[2] + off[2]];
        let delta = sub(ce, cs);
        let plo = [mins[0] - 1.0, mins[1] - 1.0];
        let phi = [maxs[0] + 1.0, maxs[1] + 1.0];
        let x0 = ((blo[0] / CELL).floor() as i32).max(self.gx0);
        let x1 = ((bhi[0] / CELL).floor() as i32).min(self.gx0 + self.gw - 1);
        if x0 > x1 {
            return None;
        }
        let gy1 = self.gy0 + self.gh - 1;
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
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
        let ncols = x1 - x0 + 1;
        for c in 0..ncols {
            let x = if dx >= 0.0 { x0 + c } else { x1 - c };
            let cx0 = x as f32 * CELL;
            let cx1 = cx0 + CELL;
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
            let lim = best.map(|(bf, _)| bf.min(maxf)).unwrap_or(maxf);
            if ta > lim + 1e-3 {
                break;
            }
            let tb = tb.min((lim + 1e-3).max(ta));
            let ya = start[1] + dy * ta;
            let yb = start[1] + dy * tb;
            let ylo = (ya.min(yb) + plo[1]).max(blo[1]);
            let yhi = (ya.max(yb) + phi[1]).min(bhi[1]);
            let y0 = ((ylo / CELL).floor() as i32).max(self.gy0);
            let y1 = ((yhi / CELL).floor() as i32).min(gy1);
            let za = start[2] + (end[2] - start[2]) * ta;
            let zb = start[2] + (end[2] - start[2]) * tb;
            let zmin = za.min(zb) + mins[2] - 1.0;
            let zmax = za.max(zb) + maxs[2] + 1.0;
            let col = (x - self.gx0) as usize;
            if self.colzhi[col] < zmin || self.colzlo[col] > zmax {
                continue;
            }
            for y in y0..=y1 {
                let ci = ((x - self.gx0) * self.gh + (y - self.gy0)) as usize;
                if self.czhi[ci] < zmin || self.czlo[ci] > zmax {
                    continue;
                }
                for &i in &self.cells[ci] {
                    let t = &self.tris[i as usize];
                    let mut skip = false;
                    for k in 0..3 {
                        if t.hi[k] < blo[k] || t.lo[k] > bhi[k] {
                            skip = true;
                            break;
                        }
                    }
                    if skip {
                        continue;
                    }
                    if let Some(f) = Self::ray_tri(t, cs, delta) {
                        let better = match best {
                            None => true,
                            Some((bf, bi)) => f < bf || (f == bf && i < bi),
                        };
                        if better {
                            best = Some((f, i));
                        }
                    }
                }
            }
        }
        best.map(|(f, i)| DispHit { fraction: f, normal: self.tris[i as usize].n, startsolid: false, allsolid: false })
    }

    pub fn trace(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<DispHit> {
        self.trace_max(start, end, mins, maxs, 1.0)
    }

    pub fn trace_max(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], maxf: f32) -> Option<DispHit> {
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
        self.candidates(start, end, [mins[0] - 1.0, mins[1] - 1.0], [maxs[0] + 1.0, maxs[1] + 1.0], blo, bhi, &mut cand, &mut stamp, gen);
        let mut best_i = u32::MAX;
        let rank = |b: &DispHit| if b.allsolid { 0u8 } else if b.startsolid { 1 } else { 2 };
        let off = [(maxs[0] + mins[0]) * 0.5, (maxs[1] + mins[1]) * 0.5, (maxs[2] + mins[2]) * 0.5];
        let cs = [start[0] + off[0], start[1] + off[1], start[2] + off[2]];
        let ce = [end[0] + off[0], end[1] + off[1], end[2] + off[2]];
        let delta = sub(ce, cs);
        let moving = cs != ce;
        let zbot = cs[2] - ext[2];
        let ztop = cs[2] + ext[2];
        let up = moving && ce[2] >= cs[2];
        let down = moving && ce[2] <= cs[2];
        let mut best: Option<DispHit> = None;
        for &i in &cand {
            let t = &self.tris[i as usize];
            if (up && t.hi[2] < zbot) || (down && t.lo[2] > ztop) {
                continue;
            }
            let mut skip = false;
            for k in 0..3 {
                if t.hi[k] < blo[k] || t.lo[k] > bhi[k] {
                    skip = true;
                    break;
                }
            }
            if skip {
                continue;
            }
            if is_ray {
                if let Some(f) = Self::ray_tri(t, cs, delta) {
                    if best.as_ref().map(|b| f < b.fraction || (f == b.fraction && i < best_i)).unwrap_or(true) {
                        best = Some(DispHit { fraction: f, normal: t.n, startsolid: false, allsolid: false });
                        best_i = i;
                    }
                }
                continue;
            }
            let Some(sw) = Self::box_tri(t, cs, ce, ext) else { continue };
            if sw.start_frac < 0.0 && moving {
                if !sw.startout {
                    continue;
                }
                if best.as_ref().map(|b| !b.startsolid && (0.0 < b.fraction || (0.0 == b.fraction && i < best_i))).unwrap_or(true) {
                    best = Some(DispHit { fraction: 0.0, normal: t.n, startsolid: false, allsolid: false });
                    best_i = i;
                }
                continue;
            }
            if sw.start_frac < 0.0 {
                let all = sw.end_frac >= 1.0;
                let rn = if all { 0u8 } else { 1 };
                let keep = best.as_ref().map(|b| rn < rank(b) || (rn == rank(b) && i < best_i)).unwrap_or(true);
                if keep {
                    best = Some(DispHit { fraction: 0.0, normal: [0.0; 3], startsolid: true, allsolid: all });
                    best_i = i;
                }
                continue;
            }
            let f = sw.start_frac.max(0.0);
            if best.as_ref().map(|b| !b.startsolid && (f < b.fraction || (f == b.fraction && i < best_i))).unwrap_or(true) {
                best = Some(DispHit { fraction: f, normal: sw.normal, startsolid: false, allsolid: false });
                best_i = i;
            }
        }
        CAND.with(|c| {
            let mut c = c.borrow_mut();
            c.0 = cand;
            c.1 = stamp;
        });
        best
    }

    pub fn sweep(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
        let h = self.trace(start, end, mins, maxs)?;
        if h.startsolid {
            return None;
        }
        Some((h.fraction, h.normal, false))
    }
}

thread_local! {
    static CAND: std::cell::RefCell<(Vec<u32>, Vec<u32>, u32)> = const { std::cell::RefCell::new((Vec::new(), Vec::new(), 0)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(d: &DispCollision, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<DispHit> {
        let mut blo = [0.0f32; 3];
        let mut bhi = [0.0f32; 3];
        for k in 0..3 {
            blo[k] = start[k].min(end[k]) + mins[k] - 1.0;
            bhi[k] = start[k].max(end[k]) + maxs[k] + 1.0;
            if bhi[k] < d.lo[k] || blo[k] > d.hi[k] {
                return None;
            }
        }
        let ext = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
        let mut cand = Vec::new();
        let mut stamp = Vec::new();
        d.candidates(start, end, [mins[0] - 1.0, mins[1] - 1.0], [maxs[0] + 1.0, maxs[1] + 1.0], blo, bhi, &mut cand, &mut stamp, 1);
        cand.sort_unstable();
        let off = [(maxs[0] + mins[0]) * 0.5, (maxs[1] + mins[1]) * 0.5, (maxs[2] + mins[2]) * 0.5];
        let cs = [start[0] + off[0], start[1] + off[1], start[2] + off[2]];
        let ce = [end[0] + off[0], end[1] + off[1], end[2] + off[2]];
        let mut best: Option<DispHit> = None;
        for &i in &cand {
            let t = &d.tris[i as usize];
            if (0..3).any(|k| t.hi[k] < blo[k] || t.lo[k] > bhi[k]) {
                continue;
            }
            let Some(sw) = DispCollision::box_tri(t, cs, ce, ext) else { continue };
            let moving = cs != ce;
            if sw.start_frac < 0.0 && moving {
                if sw.startout && best.as_ref().map(|b| !b.startsolid && 0.0 < b.fraction).unwrap_or(true) {
                    best = Some(DispHit { fraction: 0.0, normal: t.n, startsolid: false, allsolid: false });
                }
                continue;
            }
            if sw.start_frac < 0.0 {
                let all = sw.end_frac >= 1.0;
                if best.as_ref().map(|b| !b.startsolid || (all && !b.allsolid)).unwrap_or(true) {
                    best = Some(DispHit { fraction: 0.0, normal: t.n, startsolid: true, allsolid: all });
                }
                continue;
            }
            let f = sw.start_frac.max(0.0);
            if best.as_ref().map(|b| !b.startsolid && f < b.fraction).unwrap_or(true) {
                best = Some(DispHit { fraction: f, normal: sw.normal, startsolid: false, allsolid: false });
            }
        }
        best
    }

    #[test]
    fn unsorted_candidates_match_sorted_order() {
        let path = "garrysmod/maps/gm_construct.bsp";
        let Ok(b) = bsp::Bsp::open(path) else { return };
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
            let (mins, maxs) = if n % 2 == 0 { ([-16.0, -16.0, 0.0], [16.0, 16.0, 72.0]) } else { ([-16.0, -16.0, 0.0], [16.0, 16.0, 36.0]) };
            let a = d.trace_max(start, end, mins, maxs, 1.0);
            let r = reference(&d, start, end, mins, maxs);
            match (&a, &r) {
                (None, None) => {}
                (Some(x), Some(y)) => {
                    hits += 1;
                    assert!(x.fraction == y.fraction && x.normal == y.normal && x.startsolid == y.startsolid && x.allsolid == y.allsolid, "trace {n}");
                }
                _ => panic!("trace {n} presence differs"),
            }
        }
        assert!(hits > 1000, "too few hits {hits}");
    }
}
