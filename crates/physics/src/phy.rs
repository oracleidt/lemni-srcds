use crate::kv::{parse_kv, KvBlock};
use crate::METERS_TO_INCHES;

pub const VPHY_ID: u32 = u32::from_le_bytes(*b"VPHY");
pub const IVPS_ID: u32 = u32::from_le_bytes(*b"IVPS");

const COMPACT_SURFACE_SIZE: usize = 48;
const LEDGE_SIZE: usize = 16;
const TRIANGLE_SIZE: usize = 16;
const NODE_SIZE: usize = 28;

#[derive(Debug, thiserror::Error)]
pub enum PhyError {
    #[error("file truncated at offset {0}")]
    Truncated(usize),
    #[error("bad header size {0}")]
    BadHeader(i32),
    #[error("solid {0}: {1}")]
    BadSolid(usize, String),
}

#[derive(Debug, Clone, Default)]
pub struct PhySolid {
    pub convexes: Vec<Vec<[f32; 3]>>,
    pub convex_tris: Vec<Vec<[u16; 3]>>,
    pub mass_center: [f32; 3],
    pub rotation_inertia: [f32; 3],
    pub upper_limit_radius: f32,
    pub drag_axis_areas: [f32; 3],
    pub model_type: u16,
    pub version: u16,
}

impl PhySolid {
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let mut it = self.convexes.iter().flatten();
        let first = *it.next()?;
        let (mut mn, mut mx) = (first, first);
        for p in it {
            for k in 0..3 {
                mn[k] = mn[k].min(p[k]);
                mx[k] = mx[k].max(p[k]);
            }
        }
        Some((mn, mx))
    }

    pub fn stock_volume(&self) -> f32 {
        let mut total = 0.0f32;
        for (pts, tris) in self.convexes.iter().zip(self.convex_tris.iter()) {
            let Some(first) = tris.first() else { continue };
            let r = pts[first[0] as usize];
            let mut v = 0.0f32;
            for t in tris {
                v += tetra_volume(r, pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
            }
            total += v;
        }
        total
    }

    pub fn stock_surface_area(&self) -> f32 {
        let mut total = 0.0f32;
        for (pts, tris) in self.convexes.iter().zip(self.convex_tris.iter()) {
            let mut a = 0.0f32;
            for t in tris {
                a += triangle_area(pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
            }
            total += a;
        }
        total
    }
}

#[derive(Debug, Clone, Default)]
pub struct SolidParams {
    pub index: i32,
    pub name: String,
    pub parent: String,
    pub mass: f32,
    pub surfaceprop: String,
    pub damping: f32,
    pub rotdamping: f32,
    pub inertia: f32,
    pub volume: f32,
    pub drag: f32,
    pub rot_inertia_limit: f32,
    pub mass_center_override: Option<[f32; 3]>,
    pub raw: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct RagdollConstraint {
    pub parent: i32,
    pub child: i32,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub friction: [f32; 3],
    pub raw: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct PhyFile {
    pub id: i32,
    pub checksum: i32,
    pub solids: Vec<PhySolid>,
    pub params: Vec<SolidParams>,
    pub ragdoll_constraints: Vec<RagdollConstraint>,
    pub edit_params: Vec<(String, String)>,
    pub collision_rules: Vec<(String, String)>,
    pub blocks: Vec<KvBlock>,
    pub text: String,
}

impl PhyFile {
    pub fn parse(data: &[u8]) -> Result<Self, PhyError> {
        let header_size = rd_i32(data, 0)?;
        if header_size != 16 {
            return Err(PhyError::BadHeader(header_size));
        }
        let id = rd_i32(data, 4)?;
        let solid_count = rd_i32(data, 8)?.max(0) as usize;
        let checksum = rd_i32(data, 12)?;
        let mut off = 16usize;
        let mut solids = Vec::with_capacity(solid_count);
        for i in 0..solid_count {
            let size = rd_i32(data, off)?;
            if size < 0 {
                return Err(PhyError::BadSolid(i, format!("negative size {size}")));
            }
            let start = off + 4;
            let end = start + size as usize;
            if end > data.len() {
                return Err(PhyError::Truncated(end));
            }
            solids.push(parse_solid(&data[start..end]).map_err(|e| PhyError::BadSolid(i, e))?);
            off = end;
        }
        let tail = &data[off.min(data.len())..];
        let tail = &tail[..tail.iter().position(|&b| b == 0).unwrap_or(tail.len())];
        let text = String::from_utf8_lossy(tail).into_owned();
        let mut out = PhyFile { id, checksum, solids, text, ..Default::default() };
        out.apply_text();
        Ok(out)
    }

    fn apply_text(&mut self) {
        self.blocks = parse_kv(&self.text);
        for b in &self.blocks {
            match b.name.to_ascii_lowercase().as_str() {
                "solid" => self.params.push(SolidParams {
                    index: b.get_i32("index").unwrap_or(self.params.len() as i32),
                    name: b.get("name").unwrap_or_default().to_string(),
                    parent: b.get("parent").unwrap_or_default().to_string(),
                    mass: b.get_f32("mass").unwrap_or(0.0),
                    surfaceprop: b.get("surfaceprop").unwrap_or("default").to_string(),
                    damping: b.get_f32("damping").unwrap_or(0.1),
                    rotdamping: b.get_f32("rotdamping").unwrap_or(0.1),
                    inertia: b.get_f32("inertia").unwrap_or(1.0),
                    volume: b.get_f32("volume").unwrap_or(0.0),
                    drag: b.get_f32("drag").unwrap_or(1.0),
                    rot_inertia_limit: b.get_f32("rotinertialimit").unwrap_or(0.05),
                    mass_center_override: b.get("masscenteroverride").and_then(|v| {
                        let p: Vec<f32> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                        (p.len() == 3 && p.iter().any(|x| *x != 0.0)).then(|| [p[0], p[1], p[2]])
                    }),
                    raw: b.pairs.clone(),
                }),
                "ragdollconstraint" => self.ragdoll_constraints.push(RagdollConstraint {
                    parent: b.get_i32("parent").unwrap_or(-1),
                    child: b.get_i32("child").unwrap_or(-1),
                    min: ["xmin", "ymin", "zmin"].map(|k| b.get_f32(k).unwrap_or(0.0)),
                    max: ["xmax", "ymax", "zmax"].map(|k| b.get_f32(k).unwrap_or(0.0)),
                    friction: ["xfriction", "yfriction", "zfriction"].map(|k| b.get_f32(k).unwrap_or(0.0)),
                    raw: b.pairs.clone(),
                }),
                "editparams" => self.edit_params.extend(b.pairs.iter().cloned()),
                "collisionrules" => self.collision_rules.extend(b.pairs.iter().cloned()),
                _ => {}
            }
        }
        self.params.sort_by_key(|p| p.index);
    }

    pub fn total_mass(&self) -> f32 {
        self.params.iter().map(|p| p.mass).sum()
    }

    pub fn solid_params(&self, index: usize) -> Option<&SolidParams> {
        self.params.iter().find(|p| p.index == index as i32)
    }
}

fn parse_solid(d: &[u8]) -> Result<PhySolid, String> {
    let mut solid = PhySolid::default();
    let surface = if d.len() >= 4 && u32::from_le_bytes(d[0..4].try_into().unwrap()) == VPHY_ID {
        solid.version = rd_u16(d, 4).map_err(|e| e.to_string())?;
        solid.model_type = rd_u16(d, 6).map_err(|e| e.to_string())?;
        for k in 0..3 {
            solid.drag_axis_areas[k] = rd_f32(d, 12 + k * 4).map_err(|e| e.to_string())?;
        }
        if solid.model_type != 0 {
            return Ok(solid);
        }
        &d[28..]
    } else {
        d
    };
    parse_compact_surface(surface, &mut solid)?;
    Ok(solid)
}

fn parse_compact_surface(s: &[u8], solid: &mut PhySolid) -> Result<(), String> {
    if s.len() < COMPACT_SURFACE_SIZE {
        return Err("compact surface truncated".into());
    }
    let e = |x: PhyError| x.to_string();
    let mc = [rd_f32(s, 0).map_err(e)?, rd_f32(s, 4).map_err(e)?, rd_f32(s, 8).map_err(e)?];
    solid.mass_center = ivp_to_source(mc);
    let ri = [rd_f32(s, 12).map_err(e)?, rd_f32(s, 16).map_err(e)?, rd_f32(s, 20).map_err(e)?];
    solid.rotation_inertia = [ri[0], ri[2], ri[1]];
    solid.upper_limit_radius = rd_f32(s, 24).map_err(e)? * METERS_TO_INCHES;
    let root = rd_i32(s, 32).map_err(e)?;
    if rd_u32(s, 44).map_err(e)? != IVPS_ID {
        return Err("missing IVPS magic".into());
    }
    if root <= 0 || root as usize >= s.len() {
        return Err(format!("bad ledgetree root offset {root}"));
    }
    let mut stack = vec![root as usize];
    let mut guard = 0usize;
    while let Some(node) = stack.pop() {
        guard += 1;
        if guard > 1 << 20 {
            return Err("ledgetree loop".into());
        }
        if node + NODE_SIZE > s.len() {
            return Err(format!("ledgetree node {node} out of range"));
        }
        let right = rd_i32(s, node).map_err(e)?;
        if right == 0 {
            let ledge_off = rd_i32(s, node + 4).map_err(e)?;
            let ledge = node as i64 + ledge_off as i64;
            if ledge < 0 || ledge as usize + LEDGE_SIZE > s.len() {
                return Err(format!("ledge offset {ledge} out of range"));
            }
            let (pts, tris) = parse_ledge(s, ledge as usize)?;
            if pts.len() >= 4 {
                solid.convexes.push(pts);
                solid.convex_tris.push(tris);
            }
        } else {
            let r = node as i64 + right as i64;
            if r <= 0 || r as usize >= s.len() {
                return Err(format!("right node {r} out of range"));
            }
            stack.push(r as usize);
            stack.push(node + NODE_SIZE);
        }
    }
    Ok(())
}

fn parse_ledge(s: &[u8], ledge: usize) -> Result<(Vec<[f32; 3]>, Vec<[u16; 3]>), String> {
    let e = |x: PhyError| x.to_string();
    let point_off = rd_i32(s, ledge).map_err(e)?;
    let n_tri = rd_i16(s, ledge + 12).map_err(e)?.max(0) as usize;
    let points_base = ledge as i64 + point_off as i64;
    if points_base < 0 {
        return Err("negative point base".into());
    }
    let points_base = points_base as usize;
    let mut idx: Vec<u16> = Vec::with_capacity(n_tri * 3);
    for t in 0..n_tri {
        let tri = ledge + LEDGE_SIZE + t * TRIANGLE_SIZE;
        for k in 0..3 {
            let edge = rd_u32(s, tri + 4 + k * 4).map_err(e)?;
            idx.push((edge & 0xffff) as u16);
        }
    }
    let raw = idx.clone();
    idx.sort_unstable();
    idx.dedup();
    let mut out = Vec::with_capacity(idx.len());
    for &i in &idx {
        let p = points_base + i as usize * 16;
        let v = [rd_f32(s, p).map_err(e)?, rd_f32(s, p + 4).map_err(e)?, rd_f32(s, p + 8).map_err(e)?];
        out.push(ivp_to_source(v));
    }
    let pos = |v: u16| idx.binary_search(&v).unwrap_or(0) as u16;
    let tris = raw.chunks_exact(3).map(|c| [pos(c[0]), pos(c[1]), pos(c[2])]).collect();
    Ok((out, tris))
}

pub fn ivp_to_source(v: [f32; 3]) -> [f32; 3] {
    [v[0] * METERS_TO_INCHES, v[2] * METERS_TO_INCHES, -v[1] * METERS_TO_INCHES]
}

pub fn parse_physcollide_lump(data: &[u8]) -> Result<Vec<(i32, PhyFile)>, PhyError> {
    let mut out = Vec::new();
    let mut off = 0usize;
    while off + 16 <= data.len() {
        let model = rd_i32(data, off)?;
        let data_size = rd_i32(data, off + 4)?.max(0) as usize;
        let key_size = rd_i32(data, off + 8)?.max(0) as usize;
        let solid_count = rd_i32(data, off + 12)?.max(0) as usize;
        if model < 0 {
            break;
        }
        off += 16;
        let end = off + data_size;
        if end + key_size > data.len() {
            return Err(PhyError::Truncated(end + key_size));
        }
        let mut file = PhyFile { id: model, ..Default::default() };
        let mut p = off;
        for i in 0..solid_count {
            let size = rd_i32(data, p)?.max(0) as usize;
            let s = p + 4;
            if s + size > end {
                return Err(PhyError::Truncated(s + size));
            }
            file.solids.push(parse_solid(&data[s..s + size]).map_err(|e| PhyError::BadSolid(i, e))?);
            p = s + size;
        }
        let kv = &data[end..end + key_size];
        let kv = &kv[..kv.iter().position(|&b| b == 0).unwrap_or(kv.len())];
        file.text = String::from_utf8_lossy(kv).into_owned();
        file.apply_text();
        out.push((model, file));
        off = end + key_size;
    }
    Ok(out)
}

fn rd<const N: usize>(d: &[u8], o: usize) -> Result<[u8; N], PhyError> {
    d.get(o..o + N).map(|b| b.try_into().unwrap()).ok_or(PhyError::Truncated(o))
}

fn rd_i32(d: &[u8], o: usize) -> Result<i32, PhyError> {
    rd::<4>(d, o).map(i32::from_le_bytes)
}

fn rd_u32(d: &[u8], o: usize) -> Result<u32, PhyError> {
    rd::<4>(d, o).map(u32::from_le_bytes)
}

fn rd_u16(d: &[u8], o: usize) -> Result<u16, PhyError> {
    rd::<2>(d, o).map(u16::from_le_bytes)
}

fn rd_i16(d: &[u8], o: usize) -> Result<i16, PhyError> {
    rd::<2>(d, o).map(i16::from_le_bytes)
}

fn rd_f32(d: &[u8], o: usize) -> Result<f32, PhyError> {
    rd::<4>(d, o).map(f32::from_le_bytes)
}

fn tetra_volume(r: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    let (ax, ay, az) = (a[0] - r[0], a[1] - r[1], a[2] - r[2]);
    let (bx, by, bz) = (b[0] - r[0], b[1] - r[1], b[2] - r[2]);
    let (cx, cy, cz) = (c[0] - r[0], c[1] - r[1], c[2] - r[2]);
    let t1 = (cz * by - cy * bz) * ax;
    let t0 = (cx * bz - cz * bx) * ay;
    let t2 = (cy * bx - cx * by) * az;
    (((t0 + t1) + t2) * (1.0f32 / 6.0)).abs()
}

fn triangle_area(p0: [f32; 3], p1: [f32; 3], p2: [f32; 3]) -> f32 {
    let (ax, ay, az) = (p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]);
    let (bx, by, bz) = (p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]);
    let x = bz * ay - by * az;
    let y = bx * az - bz * ax;
    let z = by * ax - bx * ay;
    ((x * x + y * y) + z * z).sqrt() * 0.5
}
