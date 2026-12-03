mod entities;
mod lumps;
pub mod trace;
mod vis;

pub use entities::{parse_entities, Entity};
pub use lumps::*;
pub use trace::{CollisionModel, TraceResult, MASK_PLAYERSOLID, MASK_SOLID};
pub use vis::Visibility;

use std::path::Path;

pub const HEADER_LUMPS: usize = 64;
pub const IDENT: u32 = u32::from_le_bytes(*b"VBSP");
pub const LZMA_ID: u32 = u32::from_le_bytes(*b"LZMA");

#[derive(Debug, thiserror::Error)]
pub enum BspError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("not a VBSP file")]
    BadIdent,
    #[error("unsupported version {0}")]
    Version(i32),
    #[error("lump {0} out of bounds")]
    LumpBounds(usize),
    #[error("lump {0} has bad size for its element type")]
    LumpSize(usize),
    #[error("lzma: {0}")]
    Lzma(String),
}

pub type Result<T> = std::result::Result<T, BspError>;

#[derive(Debug, Clone, Copy, Default)]
pub struct LumpInfo {
    pub offset: u32,
    pub length: u32,
    pub version: u32,
    pub four_cc: u32,
}

pub struct Bsp {
    pub version: i32,
    pub map_revision: i32,
    pub lumps: [LumpInfo; HEADER_LUMPS],
    data: Vec<u8>,
    decompressed: Vec<Option<Vec<u8>>>,
    gl_orig: usize,
}

impl Bsp {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_bytes(std::fs::read(path)?)
    }

    pub fn from_bytes(data: Vec<u8>) -> Result<Self> {
        if data.len() < 8 + HEADER_LUMPS * 16 + 4 {
            return Err(BspError::BadIdent);
        }
        let rd = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        if rd(0) != IDENT {
            return Err(BspError::BadIdent);
        }
        let version = rd(4) as i32;
        if !(19..=21).contains(&version) {
            return Err(BspError::Version(version));
        }
        let mut lumps = [LumpInfo::default(); HEADER_LUMPS];
        for (i, l) in lumps.iter_mut().enumerate() {
            let o = 8 + i * 16;
            *l = LumpInfo { offset: rd(o), length: rd(o + 4), version: rd(o + 8), four_cc: rd(o + 12) };
            if (l.offset as usize).saturating_add(l.length as usize) > data.len() {
                return Err(BspError::LumpBounds(i));
            }
        }
        let map_revision = rd(8 + HEADER_LUMPS * 16) as i32;
        let gl_orig = lumps[LUMP_GAME_LUMP].offset as usize;
        let mut bsp = Bsp { version, map_revision, lumps, data, decompressed: vec![None; HEADER_LUMPS], gl_orig };
        for i in 0..HEADER_LUMPS {
            if i == LUMP_GAME_LUMP {
                continue;
            }
            let raw = bsp.raw_lump(i);
            if raw.len() >= 17 && u32::from_le_bytes(raw[0..4].try_into().unwrap()) == LZMA_ID {
                let d = decompress_valve_lzma(raw)?;
                bsp.decompressed[i] = Some(d);
            }
        }
        Ok(bsp)
    }

    pub fn file_bytes(&self) -> &[u8] {
        &self.data
    }

    pub fn strip_lumps(&mut self, drop: &[usize]) {
        let gl = self.lumps[LUMP_GAME_LUMP];
        let (gs, ge) = (gl.offset as usize, gl.offset as usize + gl.length as usize);
        let inside = self.game_lumps_ranges().iter().all(|&(a, b)| a >= gs && b <= ge);
        if !inside {
            return;
        }
        let head = 8 + HEADER_LUMPS * 16 + 4;
        let mut order: Vec<usize> = (0..HEADER_LUMPS).filter(|i| !drop.contains(i)).collect();
        order.sort_by_key(|&i| self.lumps[i].offset);
        let keep: usize = order.iter().map(|&i| self.lumps[i].length as usize).sum();
        let mut data = Vec::with_capacity(head + keep);
        data.extend_from_slice(&self.data[..head.min(self.data.len())]);
        let mut lumps = self.lumps;
        for &i in &order {
            let l = self.lumps[i];
            lumps[i].offset = data.len() as u32;
            data.extend_from_slice(&self.data[l.offset as usize..(l.offset + l.length) as usize]);
        }
        for &i in drop {
            if i < HEADER_LUMPS {
                lumps[i].offset = 0;
                lumps[i].length = 0;
                self.decompressed[i] = None;
            }
        }
        self.gl_orig = gs;
        self.lumps = lumps;
        self.data = data;
    }

    fn game_lumps_ranges(&self) -> Vec<(usize, usize)> {
        let raw = self.raw_lump(LUMP_GAME_LUMP);
        let base = self.lumps[LUMP_GAME_LUMP].offset as usize;
        if raw.len() < 4 {
            return Vec::new();
        }
        let n = i(raw, 0).max(0) as usize;
        let mut out = Vec::new();
        for k in 0..n {
            let o = 4 + k * 16;
            if o + 16 > raw.len() {
                break;
            }
            let fileofs = i(raw, o + 8) as usize;
            let filelen = i(raw, o + 12) as usize;
            let start = if fileofs >= self.gl_orig { fileofs - self.gl_orig + base } else { base + fileofs };
            out.push((start, start + filelen));
        }
        out
    }

    pub fn raw_lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        &self.data[l.offset as usize..(l.offset + l.length) as usize]
    }

    pub fn lump(&self, i: usize) -> &[u8] {
        match &self.decompressed[i] {
            Some(d) => d,
            None => self.raw_lump(i),
        }
    }

    pub fn lump_version(&self, i: usize) -> u32 {
        self.lumps[i].version
    }

    pub fn entities(&self) -> Vec<Entity> {
        parse_entities(self.lump(LUMP_ENTITIES))
    }

    pub fn entity_string(&self) -> &[u8] {
        let l = self.lump(LUMP_ENTITIES);
        let end = l.iter().position(|&c| c == 0).unwrap_or(l.len());
        &l[..end]
    }

    pub fn map_crc(&self) -> u32 {
        let mut h = crc32fast::Hasher::new();
        for i in 0..HEADER_LUMPS {
            if i == LUMP_ENTITIES {
                continue;
            }
            h.update(self.raw_lump(i));
        }
        h.finalize()
    }

    pub fn file_md5_like_crc(&self) -> u32 {
        crc32fast::hash(&self.data)
    }

    pub fn planes(&self) -> Result<Vec<Plane>> {
        read_array(self.lump(LUMP_PLANES), LUMP_PLANES, 20, |b| Plane {
            normal: [f(b, 0), f(b, 4), f(b, 8)],
            dist: f(b, 12),
            kind: i(b, 16),
        })
    }

    pub fn brushes(&self) -> Result<Vec<Brush>> {
        read_array(self.lump(LUMP_BRUSHES), LUMP_BRUSHES, 12, |b| Brush { first_side: i(b, 0), num_sides: i(b, 4), contents: i(b, 8) })
    }

    pub fn brush_sides(&self) -> Result<Vec<BrushSide>> {
        read_array(self.lump(LUMP_BRUSHSIDES), LUMP_BRUSHSIDES, 8, |b| BrushSide {
            plane: u16le(b, 0),
            texinfo: i16le(b, 2),
            dispinfo: i16le(b, 4),
            bevel: b[6] != 0,
            thin: b[7] != 0,
        })
    }

    pub fn nodes(&self) -> Result<Vec<Node>> {
        read_array(self.lump(LUMP_NODES), LUMP_NODES, 32, |b| Node {
            plane: i(b, 0),
            children: [i(b, 4), i(b, 8)],
            mins: [i16le(b, 12), i16le(b, 14), i16le(b, 16)],
            maxs: [i16le(b, 18), i16le(b, 20), i16le(b, 22)],
            first_face: u16le(b, 24),
            num_faces: u16le(b, 26),
            area: i16le(b, 28),
        })
    }

    pub fn leafs(&self) -> Result<Vec<Leaf>> {
        let stride = if self.lump_version(LUMP_LEAFS) == 0 { 56 } else { 32 };
        read_array(self.lump(LUMP_LEAFS), LUMP_LEAFS, stride, |b| {
            let af = u16le(b, 6);
            Leaf {
                contents: i(b, 0),
                cluster: i16le(b, 4),
                area: (af & 0x1ff) as i16,
                flags: (af >> 9) as u8,
                mins: [i16le(b, 8), i16le(b, 10), i16le(b, 12)],
                maxs: [i16le(b, 14), i16le(b, 16), i16le(b, 18)],
                first_leaf_face: u16le(b, 20),
                num_leaf_faces: u16le(b, 22),
                first_leaf_brush: u16le(b, 24),
                num_leaf_brushes: u16le(b, 26),
                water_data_id: i16le(b, 28),
            }
        })
    }

    pub fn leaf_brushes(&self) -> Result<Vec<u16>> {
        read_array(self.lump(LUMP_LEAFBRUSHES), LUMP_LEAFBRUSHES, 2, |b| u16le(b, 0))
    }

    pub fn models(&self) -> Result<Vec<Model>> {
        read_array(self.lump(LUMP_MODELS), LUMP_MODELS, 48, |b| Model {
            mins: [f(b, 0), f(b, 4), f(b, 8)],
            maxs: [f(b, 12), f(b, 16), f(b, 20)],
            origin: [f(b, 24), f(b, 28), f(b, 32)],
            head_node: i(b, 36),
            first_face: i(b, 40),
            num_faces: i(b, 44),
        })
    }

    pub fn texinfos(&self) -> Result<Vec<TexInfo>> {
        read_array(self.lump(LUMP_TEXINFO), LUMP_TEXINFO, 72, |b| {
            let mut tv = [[0.0f32; 4]; 2];
            let mut lv = [[0.0f32; 4]; 2];
            for r in 0..2 {
                for c in 0..4 {
                    tv[r][c] = f(b, (r * 4 + c) * 4);
                    lv[r][c] = f(b, 32 + (r * 4 + c) * 4);
                }
            }
            TexInfo { texture_vecs: tv, lightmap_vecs: lv, flags: i(b, 64), texdata: i(b, 68) }
        })
    }

    pub fn model_faces(&self, model: usize) -> Result<Vec<BrushFace>> {
        let models = self.models()?;
        let Some(m) = models.get(model) else { return Ok(Vec::new()) };
        let planes = self.planes()?;
        let texinfos = self.texinfos()?;
        let names = self.texdata_names()?;
        let verts: Vec<[f32; 3]> = read_array(self.lump(LUMP_VERTEXES), LUMP_VERTEXES, 12, |b| [f(b, 0), f(b, 4), f(b, 8)])?;
        let edges: Vec<[u16; 2]> = read_array(self.lump(LUMP_EDGES), LUMP_EDGES, 4, |b| [u16le(b, 0), u16le(b, 2)])?;
        let surfedges: Vec<i32> = read_array(self.lump(LUMP_SURFEDGES), LUMP_SURFEDGES, 4, |b| i(b, 0))?;
        let faces = self.lump(LUMP_FACES);
        let mut out = Vec::new();
        for fi in m.first_face.max(0)..(m.first_face + m.num_faces).max(0) {
            let o = fi as usize * 56;
            let Some(b) = faces.get(o..o + 56) else { break };
            let plane = planes.get(u16le(b, 0) as usize).copied();
            let first_edge = i(b, 4);
            let num_edges = i16le(b, 8).max(0) as i32;
            let ti = i16le(b, 10);
            let disp = i16le(b, 12);
            let mut fv = Vec::with_capacity(num_edges as usize);
            for e in first_edge..first_edge + num_edges {
                let Some(&se) = surfedges.get(e.max(0) as usize) else { break };
                let edge = edges.get(se.unsigned_abs() as usize).copied().unwrap_or([0, 0]);
                let vi = if se >= 0 { edge[0] } else { edge[1] };
                if let Some(v) = verts.get(vi as usize) {
                    fv.push(*v);
                }
            }
            let (flags, material) = match texinfos.get(ti.max(0) as usize) {
                Some(t) if ti >= 0 => (t.flags, names.get(t.texdata.max(0) as usize).cloned().unwrap_or_default()),
                _ => (0, String::new()),
            };
            let (normal, dist) = plane.map(|p| (p.normal, p.dist)).unwrap_or(([0.0, 0.0, 1.0], 0.0));
            out.push(BrushFace { normal, dist, side: b[2], verts: fv, flags, material, displacement: disp >= 0 });
        }
        Ok(out)
    }

    pub fn texdata_names(&self) -> Result<Vec<String>> {
        let table: Vec<i32> = read_array(self.lump(LUMP_TEXDATA_STRING_TABLE), LUMP_TEXDATA_STRING_TABLE, 4, |b| i(b, 0))?;
        let data = self.lump(LUMP_TEXDATA_STRING_DATA);
        let tex: Vec<i32> = read_array(self.lump(LUMP_TEXDATA), LUMP_TEXDATA, 32, |b| i(b, 12))?;
        Ok(tex
            .into_iter()
            .map(|id| {
                let off = table.get(id as usize).copied().unwrap_or(0).max(0) as usize;
                let s = data.get(off..).unwrap_or(&[]);
                let e = s.iter().position(|&c| c == 0).unwrap_or(s.len());
                String::from_utf8_lossy(&s[..e]).into_owned()
            })
            .collect())
    }

    pub fn visibility(&self) -> Option<Visibility> {
        Visibility::parse(self.lump(LUMP_VISIBILITY))
    }

    pub fn pakfile(&self) -> &[u8] {
        self.lump(LUMP_PAKFILE)
    }

    pub fn static_props(&self) -> Vec<StaticProp> {
        let Some(g) = self.game_lumps().into_iter().find(|g| g.id == u32::from_be_bytes(*b"sprp")) else { return Vec::new() };
        let d = g.data;
        let rd = |o: usize| -> Option<i32> { d.get(o..o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap())) };
        let mut o = 0usize;
        let Some(nd) = rd(o).filter(|n| (0..65536).contains(n)) else { return Vec::new() };
        o += 4;
        let mut names = Vec::with_capacity(nd as usize);
        for _ in 0..nd {
            let Some(raw) = d.get(o..o + 128) else { return Vec::new() };
            let end = raw.iter().position(|&c| c == 0).unwrap_or(128);
            names.push(String::from_utf8_lossy(&raw[..end]).replace('\\', "/").to_ascii_lowercase());
            o += 128;
        }
        let Some(nl) = rd(o).filter(|n| *n >= 0) else { return Vec::new() };
        o += 4 + nl as usize * 2;
        let Some(np) = rd(o).filter(|n| *n > 0) else { return Vec::new() };
        o += 4;
        let size = d.len().saturating_sub(o) / np as usize;
        if size < 31 {
            return Vec::new();
        }
        let f = |b: usize| f32::from_le_bytes(d[b..b + 4].try_into().unwrap());
        let mut out = Vec::with_capacity(np as usize);
        for k in 0..np as usize {
            let b = o + k * size;
            if b + 31 > d.len() {
                break;
            }
            let mi = u16le(d, b + 24) as usize;
            let Some(model) = names.get(mi) else { continue };
            out.push(StaticProp { origin: [f(b), f(b + 4), f(b + 8)], angles: [f(b + 12), f(b + 16), f(b + 20)], model: model.clone(), solid: d[b + 30] });
        }
        out
    }

    pub fn game_lumps(&self) -> Vec<GameLump<'_>> {
        let raw = self.raw_lump(LUMP_GAME_LUMP);
        let base = self.lumps[LUMP_GAME_LUMP].offset as usize;
        if raw.len() < 4 {
            return Vec::new();
        }
        let n = i(raw, 0).max(0) as usize;
        let mut out = Vec::with_capacity(n);
        for k in 0..n {
            let o = 4 + k * 16;
            if o + 16 > raw.len() {
                break;
            }
            let id = u32::from_le_bytes(raw[o..o + 4].try_into().unwrap());
            let flags = u16le(raw, o + 4);
            let version = u16le(raw, o + 6);
            let fileofs = i(raw, o + 8) as usize;
            let filelen = i(raw, o + 12) as usize;
            let start = if fileofs >= self.gl_orig { fileofs - self.gl_orig + base } else { base + fileofs };
            let end = start + filelen;
            if end <= self.data.len() {
                out.push(GameLump { id, flags, version, data: &self.data[start..end] });
            }
        }
        out
    }
}

#[derive(Debug, Clone, Default)]
pub struct BrushFace {
    pub normal: [f32; 3],
    pub dist: f32,
    pub side: u8,
    pub verts: Vec<[f32; 3]>,
    pub flags: i32,
    pub material: String,
    pub displacement: bool,
}

pub struct StaticProp {
    pub origin: [f32; 3],
    pub angles: [f32; 3],
    pub model: String,
    pub solid: u8,
}

pub struct GameLump<'a> {
    pub id: u32,
    pub flags: u16,
    pub version: u16,
    pub data: &'a [u8],
}

pub fn decompress_valve_lzma(raw: &[u8]) -> Result<Vec<u8>> {
    if raw.len() < 17 {
        return Err(BspError::Lzma("short header".into()));
    }
    let actual = u32::from_le_bytes(raw[4..8].try_into().unwrap()) as u64;
    let lzma_size = u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
    let props = &raw[12..17];
    let body = raw.get(17..17 + lzma_size).ok_or_else(|| BspError::Lzma("truncated".into()))?;
    let mut stream = Vec::with_capacity(13 + body.len());
    stream.extend_from_slice(props);
    stream.extend_from_slice(&actual.to_le_bytes());
    stream.extend_from_slice(body);
    let mut out = Vec::with_capacity(actual as usize);
    lzma_rs::lzma_decompress(&mut std::io::Cursor::new(stream), &mut out).map_err(|e| BspError::Lzma(e.to_string()))?;
    Ok(out)
}

fn read_array<T>(data: &[u8], lump: usize, stride: usize, f: impl Fn(&[u8]) -> T) -> Result<Vec<T>> {
    if data.len() % stride != 0 {
        return Err(BspError::LumpSize(lump));
    }
    Ok(data.chunks_exact(stride).map(f).collect())
}

#[inline]
fn f(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
#[inline]
fn i(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
#[inline]
fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes(b[o..o + 2].try_into().unwrap())
}
#[inline]
fn i16le(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes(b[o..o + 2].try_into().unwrap())
}
