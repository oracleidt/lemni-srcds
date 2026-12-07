use std::collections::HashMap;
use std::sync::Arc;

const SOLID_BBOX: u8 = 2;
const SOLID_VPHYSICS: u8 = 6;

pub struct PropModel {
    pub shape: physics::CollisionShape,
    pub tris: Vec<[[f32; 3]; 3]>,
    pub hull_tris: Vec<usize>,
}

pub struct PropSolid {
    pub model: Arc<PropModel>,
    pub origin: [f32; 3],
    pub angles: [f32; 3],
}

fn read_f3(d: &[u8], o: usize) -> Option<[f32; 3]> {
    let g = |k: usize| d.get(o + k * 4..o + k * 4 + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()));
    Some([g(0)?, g(1)?, g(2)?])
}

fn box_hull(mn: [f32; 3], mx: [f32; 3]) -> Vec<[f32; 3]> {
    (0..8).map(|i| [if i & 1 == 0 { mn[0] } else { mx[0] }, if i & 2 == 0 { mn[1] } else { mx[1] }, if i & 4 == 0 { mn[2] } else { mx[2] }]).collect()
}

fn outward(hull: &[[f32; 3]], tris: Vec<[[f32; 3]; 3]>) -> Vec<[[f32; 3]; 3]> {
    let n = hull.len().max(1) as f32;
    let mut c = [0.0f32; 3];
    for p in hull {
        for k in 0..3 {
            c[k] += p[k] / n;
        }
    }
    tris.into_iter()
        .map(|t| {
            let e1 = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
            let e2 = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
            let nn = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            let to = [t[0][0] - c[0], t[0][1] - c[1], t[0][2] - c[2]];
            if nn[0] * to[0] + nn[1] * to[1] + nn[2] * to[2] < 0.0 {
                [t[0], t[2], t[1]]
            } else {
                t
            }
        })
        .collect()
}

fn load_model(vfs: &vfs::Vfs, name: &str, solid: u8) -> Option<Arc<PropModel>> {
    let mut ledge: Vec<Option<Vec<[u16; 3]>>> = Vec::new();
    let hulls: Vec<Vec<[f32; 3]>> = if solid == SOLID_VPHYSICS {
        let phy = vfs.read(&format!("{}.phy", name.strip_suffix(".mdl").unwrap_or(name)), vfs::PathId::Game)?;
        let f = physics::PhyFile::parse(&phy).ok()?;
        let mut hs = Vec::new();
        for s in &f.solids {
            for (k, h) in s.convexes.iter().enumerate() {
                if h.len() >= 4 {
                    hs.push(h.clone());
                    ledge.push(s.convex_tris.get(k).filter(|t| t.len() >= 4).cloned());
                }
            }
        }
        hs
    } else {
        let mdl = vfs.read(name, vfs::PathId::Game)?;
        let (mn, mx) = (read_f3(&mdl, 104)?, read_f3(&mdl, 116)?);
        if (0..3).any(|k| mx[k] <= mn[k]) {
            return None;
        }
        vec![box_hull(mn, mx)]
    };
    if hulls.is_empty() {
        return None;
    }
    let per: Vec<Vec<[[f32; 3]; 3]>> = hulls
        .iter()
        .enumerate()
        .map(|(k, h)| match ledge.get(k).and_then(|t| t.as_ref()) {
            Some(t) => outward(h, t.iter().map(|i| [h[i[0] as usize], h[i[1] as usize], h[i[2] as usize]]).collect()),
            None => outward(h, physics::hull_triangles(h)),
        })
        .collect();
    let hull_tris: Vec<usize> = per.iter().map(|v| v.len()).filter(|&n| n > 0).collect();
    let tris: Vec<[[f32; 3]; 3]> = per.into_iter().flatten().collect();
    if tris.is_empty() {
        return None;
    }
    Some(Arc::new(PropModel { shape: physics::CollisionShape::convex_hulls(hulls), tris, hull_tris }))
}

pub fn load(b: &bsp::Bsp, vfs: &vfs::Vfs) -> Vec<PropSolid> {
    let t = std::time::Instant::now();
    let props = b.static_props();
    let mut cache: HashMap<(String, u8), Option<Arc<PropModel>>> = HashMap::new();
    let mut out = Vec::with_capacity(props.len());
    let mut missing = 0usize;
    for p in &props {
        if p.solid != SOLID_BBOX && p.solid != SOLID_VPHYSICS {
            continue;
        }
        let m = cache.entry((p.model.clone(), p.solid)).or_insert_with(|| load_model(vfs, &p.model, p.solid)).clone();
        match m {
            Some(model) => out.push(PropSolid { model, origin: p.origin, angles: p.angles }),
            None => missing += 1,
        }
    }
    if !props.is_empty() {
        tracing::info!("static props: {} solid of {} ({} models, {} without collision model) in {:?}", out.len(), props.len(), cache.len(), missing, t.elapsed());
    }
    out
}

pub fn water_volumes(b: &bsp::Bsp) -> Vec<([f32; 3], [f32; 3])> {
    let (Ok(brushes), Ok(sides), Ok(planes)) = (b.brushes(), b.brush_sides(), b.planes()) else { return Vec::new() };
    let mut out = Vec::new();
    for br in &brushes {
        if br.contents & bsp::CONTENTS_WATER == 0 {
            continue;
        }
        let mut lo = [f32::MIN; 3];
        let mut hi = [f32::MAX; 3];
        for si in br.first_side.max(0) as usize..(br.first_side.max(0) + br.num_sides.max(0)) as usize {
            let Some(side) = sides.get(si) else { continue };
            let Some(p) = planes.get(side.plane as usize) else { continue };
            for k in 0..3 {
                if p.normal[k] > 0.999 {
                    hi[k] = hi[k].min(p.dist);
                } else if p.normal[k] < -0.999 {
                    lo[k] = lo[k].max(-p.dist);
                }
            }
        }
        if (0..3).all(|k| lo[k] > f32::MIN && hi[k] < f32::MAX && hi[k] > lo[k]) {
            out.push((lo, hi));
        }
    }
    out
}

pub fn world_triangles(props: &[PropSolid]) -> Vec<[[f32; 3]; 3]> {
    let mut out = Vec::new();
    for p in props {
        for t in &p.model.tris {
            out.push([crate::game::local_to_world(t[0], p.origin, p.angles), crate::game::local_to_world(t[1], p.origin, p.angles), crate::game::local_to_world(t[2], p.origin, p.angles)]);
        }
    }
    out
}
