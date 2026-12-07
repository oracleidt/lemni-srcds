use bsp::{Bsp, BspError, LUMP_DISPINFO, LUMP_DISP_VERTS, LUMP_EDGES, LUMP_FACES, LUMP_SURFEDGES, LUMP_VERTEXES};

use crate::shape::CollisionShape;

pub const BRUSH_SOLID_MASK: i32 = bsp::CONTENTS_SOLID | bsp::CONTENTS_WINDOW | bsp::CONTENTS_GRATE | bsp::CONTENTS_MOVEABLE;

#[derive(Debug, Clone)]
pub enum BrushHull {
    Box { mins: [f32; 3], maxs: [f32; 3] },
    Convex(Vec<[f32; 3]>),
}

#[derive(Debug, Clone, Default)]
pub struct BrushModel {
    pub hulls: Vec<BrushHull>,
    pub contents: Vec<i32>,
    pub faces: Vec<Vec<[f32; 3]>>,
    pub face_tex: Vec<i32>,
    pub hull_tex: Vec<i32>,
    pub hull_planes: Vec<Vec<([f32; 3], f32)>>,
    pub face_hull: Vec<usize>,
    pub face_normal: Vec<[f32; 3]>,
}

impl BrushModel {
    pub fn mesh(&self) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        for f in &self.faces {
            let base = verts.len() as u32;
            verts.extend_from_slice(f);
            for i in 1..f.len().saturating_sub(1) as u32 {
                idx.push([base, base + i, base + i + 1]);
            }
        }
        (verts, idx)
    }

    pub fn mesh_tex(&self) -> (Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<i32>) {
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        let mut tex = Vec::new();
        for (fi, f) in self.faces.iter().enumerate() {
            let base = verts.len() as u32;
            verts.extend_from_slice(f);
            let t = self.face_tex.get(fi).copied().unwrap_or(-1);
            for i in 1..f.len().saturating_sub(1) as u32 {
                idx.push([base, base + i, base + i + 1]);
                tex.push(t);
            }
        }
        (verts, idx, tex)
    }

    pub fn mesh_tex_culled(&self) -> (Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<i32>) {
        const CELL: f32 = 512.0;
        let solid = |hi: usize| self.contents.get(hi).is_some_and(|c| c & bsp::CONTENTS_SOLID != 0);
        let mut boxes: Vec<([f32; 3], [f32; 3])> = Vec::with_capacity(self.hulls.len());
        for h in &self.hulls {
            boxes.push(match h {
                BrushHull::Box { mins, maxs } => (*mins, *maxs),
                BrushHull::Convex(p) => {
                    let mut lo = [f32::MAX; 3];
                    let mut hi = [f32::MIN; 3];
                    for q in p {
                        for k in 0..3 {
                            lo[k] = lo[k].min(q[k]);
                            hi[k] = hi[k].max(q[k]);
                        }
                    }
                    (lo, hi)
                }
            });
        }
        let cell = |v: f32| (v / CELL).floor() as i32;
        let mut grid: std::collections::HashMap<[i32; 3], Vec<usize>> = std::collections::HashMap::new();
        for (hi, (lo, up)) in boxes.iter().enumerate() {
            if !solid(hi) || (up[0] - lo[0]) as f64 * (up[1] - lo[1]) as f64 > 1.0e10 {
                continue;
            }
            let span = (cell(up[0]) - cell(lo[0]) + 1) as i64 * (cell(up[1]) - cell(lo[1]) + 1) as i64 * (cell(up[2]) - cell(lo[2]) + 1) as i64;
            if span > 20000 {
                continue;
            }
            for x in cell(lo[0])..=cell(up[0]) {
                for y in cell(lo[1])..=cell(up[1]) {
                    for z in cell(lo[2])..=cell(up[2]) {
                        grid.entry([x, y, z]).or_default().push(hi);
                    }
                }
            }
        }
        let inside_other = |p: [f32; 3], own: usize| -> bool {
            let Some(list) = grid.get(&[cell(p[0]), cell(p[1]), cell(p[2])]) else { return false };
            list.iter().any(|&h| {
                h != own
                    && self.hull_planes.get(h).is_some_and(|pl| !pl.is_empty() && pl.iter().all(|(n, d)| n[0] * p[0] + n[1] * p[1] + n[2] * p[2] - d <= 0.01))
            })
        };
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        let mut tex = Vec::new();
        for (fi, f) in self.faces.iter().enumerate() {
            if f.len() < 3 {
                continue;
            }
            let own = self.face_hull.get(fi).copied().unwrap_or(usize::MAX);
            let n = self.face_normal.get(fi).copied().unwrap_or([0.0; 3]);
            let buried = own != usize::MAX && (n[0] != 0.0 || n[1] != 0.0 || n[2] != 0.0) && {
                let cnt = f.len() as f32;
                let mut c = [0.0f32; 3];
                for q in f {
                    for k in 0..3 {
                        c[k] += q[k] / cnt;
                    }
                }
                let probe = |q: [f32; 3]| inside_other([q[0] + n[0] * 0.5, q[1] + n[1] * 0.5, q[2] + n[2] * 0.5], own);
                probe(c) && f.iter().all(|q| probe([q[0] + (c[0] - q[0]) * 0.05, q[1] + (c[1] - q[1]) * 0.05, q[2] + (c[2] - q[2]) * 0.05]))
            };
            if buried {
                continue;
            }
            let base = verts.len() as u32;
            verts.extend_from_slice(f);
            let t = self.face_tex.get(fi).copied().unwrap_or(-1);
            for i in 1..f.len().saturating_sub(1) as u32 {
                idx.push([base, base + i, base + i + 1]);
                tex.push(t);
            }
        }
        (verts, idx, tex)
    }

    pub fn shape(&self) -> Option<CollisionShape> {
        let hulls: Vec<Vec<[f32; 3]>> = self
            .hulls
            .iter()
            .map(|h| match h {
                BrushHull::Box { mins, maxs } => box_points(*mins, *maxs),
                BrushHull::Convex(p) => p.clone(),
            })
            .collect();
        (!hulls.is_empty()).then(|| CollisionShape::convex_hulls(hulls))
    }
}

pub const DISP_SURFPROP2: i32 = 1 << 24;

pub const DISP_NO_PHYSICS: i32 = 2;
pub const DISP_NO_HULL: i32 = 4;
pub const DISP_NO_RAY: i32 = 8;

#[derive(Debug, Clone, Default)]
pub struct Displacement {
    pub vertices: Vec<[f32; 3]>,
    pub alpha: Vec<f32>,
    pub indices: Vec<[u32; 3]>,
    pub texinfo: i32,
    pub flags: i32,
    pub contents: i32,
}

#[derive(Debug, Clone, Default)]
pub struct BspCollision {
    pub models: Vec<BrushModel>,
    pub displacements: Vec<Displacement>,
    pub skipped_brushes: usize,
    pub texinfo_names: Vec<String>,
}

impl BspCollision {
    pub fn build(b: &Bsp) -> Result<Self, BspError> {
        Self::build_with_mask(b, BRUSH_SOLID_MASK)
    }

    pub fn build_with_mask(b: &Bsp, mask: i32) -> Result<Self, BspError> {
        let planes = b.planes()?;
        let brushes = b.brushes()?;
        let sides = b.brush_sides()?;
        let nodes = b.nodes()?;
        let leafs = b.leafs()?;
        let leaf_brushes = b.leaf_brushes()?;
        let models = b.models()?;
        let mut out = BspCollision::default();
        let mut owner = vec![usize::MAX; brushes.len()];
        for (mi, m) in models.iter().enumerate() {
            let mut stack = vec![m.head_node];
            let mut list = Vec::new();
            while let Some(n) = stack.pop() {
                if n < 0 {
                    let Some(l) = leafs.get((-n - 1) as usize) else { continue };
                    for k in 0..l.num_leaf_brushes as usize {
                        let Some(&bi) = leaf_brushes.get(l.first_leaf_brush as usize + k) else { continue };
                        let bi = bi as usize;
                        if bi < owner.len() && owner[bi] == usize::MAX {
                            owner[bi] = mi;
                            list.push(bi);
                        }
                    }
                } else if let Some(node) = nodes.get(n as usize) {
                    stack.push(node.children[0]);
                    stack.push(node.children[1]);
                }
            }
            list.sort_unstable();
            let mut model = BrushModel::default();
            for bi in list {
                let br = &brushes[bi];
                if br.contents & mask == 0 {
                    continue;
                }
                let mut ps: Vec<([f64; 3], f64)> = Vec::with_capacity(br.num_sides.max(0) as usize);
                let mut ptex: Vec<i32> = Vec::with_capacity(br.num_sides.max(0) as usize);
                let mut axial = true;
                for s in 0..br.num_sides.max(0) as usize {
                    let Some(side) = sides.get(br.first_side as usize + s) else { continue };
                    if side.bevel {
                        continue;
                    }
                    let Some(p) = planes.get(side.plane as usize) else { continue };
                    if p.kind > 2 {
                        axial = false;
                    }
                    ps.push(([p.normal[0] as f64, p.normal[1] as f64, p.normal[2] as f64], p.dist as f64));
                    ptex.push(side.texinfo as i32);
                }
                match brush_hull(&ps, axial) {
                    Some((h, faces)) => {
                        let hi = model.hulls.len();
                        model.hull_planes.push(ps.iter().map(|(n, d)| ([n[0] as f32, n[1] as f32, n[2] as f32], *d as f32)).collect());
                        model.hulls.push(h);
                        model.contents.push(br.contents);
                        let mut first = -1;
                        for (pi, f) in faces {
                            let t = ptex.get(pi).copied().unwrap_or(-1);
                            if first < 0 && t >= 0 {
                                first = t;
                            }
                            model.faces.push(f);
                            model.face_tex.push(t);
                            model.face_hull.push(hi);
                            model.face_normal.push(ps.get(pi).map(|(n, _)| [n[0] as f32, n[1] as f32, n[2] as f32]).unwrap_or([0.0; 3]));
                        }
                        model.hull_tex.push(first);
                    }
                    None => out.skipped_brushes += 1,
                }
            }
            out.models.push(model);
        }
        out.displacements = build_displacements(b).unwrap_or_default();
        if let (Ok(ti), Ok(names)) = (b.texinfos(), b.texdata_names()) {
            out.texinfo_names = ti.iter().map(|t| names.get(t.texdata.max(0) as usize).cloned().unwrap_or_default()).collect();
        }
        Ok(out)
    }

    pub fn world_hull_shapes(&self) -> Vec<CollisionShape> {
        self.models.first().map(|m| m.hulls.iter().map(hull_to_shape).collect()).unwrap_or_default()
    }

    pub fn displacement_mesh_tex(&self) -> (Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<i32>) {
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        let mut tex = Vec::new();
        for d in self.displacements.iter().filter(|d| d.flags & DISP_NO_PHYSICS == 0 && (d.contents == 0 || d.contents & bsp::CONTENTS_SOLID != 0)) {
            let base = verts.len() as u32;
            verts.extend_from_slice(&d.vertices);
            idx.extend(d.indices.iter().map(|t| [t[0] + base, t[1] + base, t[2] + base]));
            tex.extend(d.indices.iter().map(|t| {
                let a: f32 = t.iter().map(|&v| d.alpha.get(v as usize).copied().unwrap_or(0.0)).sum::<f32>() / 3.0;
                if d.texinfo >= 0 && a > 127.5 { d.texinfo | DISP_SURFPROP2 } else { d.texinfo }
            }));
        }
        (verts, idx, tex)
    }

    pub fn displacement_mesh(&self) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        for d in self.displacements.iter().filter(|d| d.flags & DISP_NO_PHYSICS == 0 && (d.contents == 0 || d.contents & bsp::CONTENTS_SOLID != 0)) {
            let base = verts.len() as u32;
            verts.extend_from_slice(&d.vertices);
            idx.extend(d.indices.iter().map(|t| [t[0] + base, t[1] + base, t[2] + base]));
        }
        (verts, idx)
    }
}

pub(crate) fn hull_to_shape(h: &BrushHull) -> CollisionShape {
    match h {
        BrushHull::Box { mins, maxs } => CollisionShape::cuboid(*mins, *maxs),
        BrushHull::Convex(p) => CollisionShape::convex_hulls(vec![p.clone()]),
    }
}

fn box_points(mn: [f32; 3], mx: [f32; 3]) -> Vec<[f32; 3]> {
    let mut v = Vec::with_capacity(8);
    for i in 0..8 {
        v.push([if i & 1 == 0 { mn[0] } else { mx[0] }, if i & 2 == 0 { mn[1] } else { mx[1] }, if i & 4 == 0 { mn[2] } else { mx[2] }]);
    }
    v
}

type HullFaces = Vec<(usize, Vec<[f32; 3]>)>;

fn brush_hull(ps: &[([f64; 3], f64)], axial: bool) -> Option<(BrushHull, HullFaces)> {
    if ps.len() < 4 {
        return None;
    }
    let mut pts: Vec<[f64; 3]> = Vec::new();
    for i in 0..ps.len() {
        for j in i + 1..ps.len() {
            for k in j + 1..ps.len() {
                let Some(p) = intersect3(&ps[i], &ps[j], &ps[k]) else { continue };
                if ps.iter().all(|(n, d)| dot(*n, p) - d <= 0.01) && !pts.iter().any(|q| dist2(*q, p) < 1e-4) {
                    pts.push(p);
                }
            }
        }
    }
    if pts.len() < 4 {
        return None;
    }
    let mut mn = pts[0];
    let mut mx = pts[0];
    for p in &pts {
        for a in 0..3 {
            mn[a] = mn[a].min(p[a]);
            mx[a] = mx[a].max(p[a]);
        }
    }
    if (0..3).any(|a| mx[a] - mn[a] < 0.01) {
        return None;
    }
    let f = |v: [f64; 3]| [v[0] as f32, v[1] as f32, v[2] as f32];
    let mut faces = Vec::new();
    for (pi, (n, d)) in ps.iter().enumerate() {
        let on: Vec<[f64; 3]> = pts.iter().copied().filter(|p| (dot(*n, *p) - d).abs() < 0.02).collect();
        if on.len() < 3 {
            continue;
        }
        let c = on.iter().fold([0.0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]);
        let c = [c[0] / on.len() as f64, c[1] / on.len() as f64, c[2] / on.len() as f64];
        let u0 = sub(on[0], c);
        let ul = dot(u0, u0).sqrt();
        if ul < 1e-9 {
            continue;
        }
        let u = [u0[0] / ul, u0[1] / ul, u0[2] / ul];
        let v = cross(*n, u);
        let mut ordered: Vec<(f64, [f64; 3])> = on.iter().map(|p| (dot(sub(*p, c), v).atan2(dot(sub(*p, c), u)), *p)).collect();
        ordered.sort_by(|a, b| a.0.total_cmp(&b.0));
        faces.push((pi, ordered.into_iter().map(|(_, p)| f(p)).collect()));
    }
    let is_box = pts.len() == 8 && pts.iter().all(|p| (0..3).all(|a| (p[a] - mn[a]).abs() < 0.01 || (p[a] - mx[a]).abs() < 0.01));
    if is_box || (axial && pts.len() == 8) {
        return Some((BrushHull::Box { mins: f(mn), maxs: f(mx) }, faces));
    }
    Some((BrushHull::Convex(pts.into_iter().map(f).collect()), faces))
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    dot(d, d)
}

fn intersect3(a: &([f64; 3], f64), b: &([f64; 3], f64), c: &([f64; 3], f64)) -> Option<[f64; 3]> {
    let bc = cross(b.0, c.0);
    let det = dot(a.0, bc);
    if det.abs() < 1e-9 {
        return None;
    }
    let ca = cross(c.0, a.0);
    let ab = cross(a.0, b.0);
    let mut p = [0.0; 3];
    for i in 0..3 {
        p[i] = (a.1 * bc[i] + b.1 * ca[i] + c.1 * ab[i]) / det;
    }
    Some(p)
}

fn rd_f32(d: &[u8], o: usize) -> Option<f32> {
    d.get(o..o + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()))
}

fn rd_i32(d: &[u8], o: usize) -> Option<i32> {
    d.get(o..o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()))
}

fn rd_u16(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..o + 2).map(|b| u16::from_le_bytes(b.try_into().unwrap()))
}

fn rd_vec(d: &[u8], o: usize) -> Option<[f32; 3]> {
    Some([rd_f32(d, o)?, rd_f32(d, o + 4)?, rd_f32(d, o + 8)?])
}

fn build_displacements(b: &Bsp) -> Option<Vec<Displacement>> {
    let info = b.lump(LUMP_DISPINFO);
    let dverts = b.lump(LUMP_DISP_VERTS);
    let faces = b.lump(LUMP_FACES);
    let verts = b.lump(LUMP_VERTEXES);
    let edges = b.lump(LUMP_EDGES);
    let surfedges = b.lump(LUMP_SURFEDGES);
    let mut out = Vec::new();
    for di in 0..info.len() / 176 {
        let o = di * 176;
        let start = rd_vec(info, o)?;
        let vert_start = rd_i32(info, o + 12)?.max(0) as usize;
        let power = rd_i32(info, o + 20)?;
        let min_tess = rd_i32(info, o + 24)?;
        let flags = if (min_tess as u32) & 0x8000_0000 != 0 { min_tess & 0x7fff_ffff } else { 0 };
        let contents = rd_i32(info, o + 32)?;
        let face = rd_u16(info, o + 36)? as usize;
        let face_tex = faces.get(face * 56 + 10..face * 56 + 12).map(|x| i16::from_le_bytes([x[0], x[1]]) as i32).unwrap_or(-1);
        if !(2..=4).contains(&power) || contents & (bsp::CONTENTS_SOLID | bsp::CONTENTS_WINDOW) == 0 && contents != 0 {
            continue;
        }
        let fo = face * 56;
        let first_edge = rd_i32(faces, fo + 4)?;
        let num_edges = faces.get(fo + 8..fo + 10).map(|x| i16::from_le_bytes([x[0], x[1]]))?;
        if num_edges != 4 {
            continue;
        }
        let mut corners = [[0.0f32; 3]; 4];
        for (k, c) in corners.iter_mut().enumerate() {
            let se = rd_i32(surfedges, (first_edge as usize + k) * 4)?;
            let e = se.unsigned_abs() as usize;
            let vi = if se >= 0 { rd_u16(edges, e * 4)? } else { rd_u16(edges, e * 4 + 2)? } as usize;
            *c = rd_vec(verts, vi * 12)?;
        }
        let first = (0..4)
            .min_by(|&a, &b2| {
                let da: f32 = (0..3).map(|i| (corners[a][i] - start[i]).powi(2)).sum();
                let db: f32 = (0..3).map(|i| (corners[b2][i] - start[i]).powi(2)).sum();
                da.total_cmp(&db)
            })
            .unwrap_or(0);
        let p: Vec<[f32; 3]> = (0..4).map(|k| corners[(first + k) % 4]).collect();
        let size = (1usize << power) + 1;
        let mut vertices = Vec::with_capacity(size * size);
        let mut alpha = Vec::with_capacity(size * size);
        for y in 0..size {
            let ty = y as f32 / (size - 1) as f32;
            let l = lerp(p[0], p[1], ty);
            let r = lerp(p[3], p[2], ty);
            for x in 0..size {
                let tx = x as f32 / (size - 1) as f32;
                let base = lerp(l, r, tx);
                let vo = (vert_start + y * size + x) * 20;
                let dir = rd_vec(dverts, vo)?;
                let dist = rd_f32(dverts, vo + 12)?;
                vertices.push([base[0] + dir[0] * dist, base[1] + dir[1] * dist, base[2] + dir[2] * dist]);
                alpha.push(rd_f32(dverts, vo + 16).unwrap_or(0.0));
            }
        }
        let mut indices = Vec::with_capacity((size - 1) * (size - 1) * 2);
        for y in 0..size - 1 {
            for x in 0..size - 1 {
                let i0 = (y * size + x) as u32;
                let i1 = i0 + 1;
                let i2 = i0 + size as u32;
                let i3 = i2 + 1;
                if (x + y) % 2 == 0 {
                    indices.push([i0, i2, i3]);
                    indices.push([i0, i3, i1]);
                } else {
                    indices.push([i0, i2, i1]);
                    indices.push([i1, i2, i3]);
                }
            }
        }
        out.push(Displacement { vertices, alpha, indices, texinfo: face_tex, flags, contents });
    }
    Some(out)
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
