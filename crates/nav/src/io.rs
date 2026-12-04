use std::collections::HashMap;

use crate::area::{
    AreaBind, AreaIdx, ApproachInfo, HidingSpot, LadderIdx, NavArea, NavConnect, SpotEncounter, SpotOrder,
};
use crate::ladder::NavLadder;
use crate::math::Vec3;
use crate::mesh::{LoadReport, NavMesh};
use crate::types::{NAV_CURRENT_VERSION, NAV_MAGIC, NAV_MIN_VERSION};

#[derive(Debug, thiserror::Error)]
pub enum NavError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("bad magic {0:#010x}")]
    BadMagic(u32),
    #[error("unsupported nav version {0}")]
    UnsupportedVersion(u32),
    #[error("unexpected end of data at offset {0}")]
    Eof(usize),
    #[error("implausible count {count} at offset {offset}")]
    BadCount { count: u64, offset: usize },
    #[error("duplicate area id {0}")]
    DuplicateAreaId(u32),
    #[error("too many places for the place directory")]
    TooManyPlaces,
    #[error("count {0} does not fit the field width of this version")]
    FieldOverflow(usize),
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], NavError> {
        if self.data.len() - self.pos < n {
            return Err(NavError::Eof(self.pos));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, NavError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, NavError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, NavError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn f32(&mut self) -> Result<f32, NavError> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn vec3(&mut self) -> Result<Vec3, NavError> {
        Ok(Vec3::new(self.f32()?, self.f32()?, self.f32()?))
    }

    fn count(&mut self, n: u64, elem: usize) -> Result<usize, NavError> {
        let remaining = (self.data.len() - self.pos) as u64;
        if n.saturating_mul(elem as u64) > remaining {
            return Err(NavError::BadCount { count: n, offset: self.pos });
        }
        Ok(n as usize)
    }

    fn rest(&mut self) -> &'a [u8] {
        let s = &self.data[self.pos..];
        self.pos = self.data.len();
        s
    }
}

struct RawArea {
    area: NavArea,
    connect: [Vec<u32>; 4],
    ladders: [Vec<u32>; 2],
}

struct RawLadder {
    ladder: NavLadder,
    areas: [u32; 5],
}

fn read_area(r: &mut Reader, version: u32) -> Result<RawArea, NavError> {
    let id = r.u32()?;
    let mut area = NavArea::blank(id);
    area.attributes = if version <= 8 {
        r.u8()? as u32
    } else if version < 13 {
        r.u16()? as u32
    } else {
        r.u32()?
    };
    area.nw = r.vec3()?;
    area.se = r.vec3()?;
    area.ne_z = r.f32()?;
    area.sw_z = r.f32()?;
    area.update_cache();
    let mut connect: [Vec<u32>; 4] = Default::default();
    for list in connect.iter_mut() {
        let n = r.u32()?;
        let n = r.count(n as u64, 4)?;
        list.reserve(n);
        for _ in 0..n {
            list.push(r.u32()?);
        }
    }
    let spots = r.u8()? as usize;
    area.hiding_spots.reserve(spots);
    for _ in 0..spots {
        let id = r.u32()?;
        let pos = r.vec3()?;
        let flags = r.u8()?;
        area.hiding_spots.push(HidingSpot { id, pos, flags });
    }
    if version < 15 {
        let n = r.u8()? as usize;
        for _ in 0..n {
            let here_id = r.u32()?;
            let prev_id = r.u32()?;
            let prev_to_here_how = r.u8()?;
            let next_id = r.u32()?;
            let here_to_next_how = r.u8()?;
            area.approach.push(ApproachInfo { here_id, prev_id, prev_to_here_how, next_id, here_to_next_how });
        }
    }
    let n = r.u32()?;
    let n = r.count(n as u64, 11)?;
    area.encounters.reserve(n);
    for _ in 0..n {
        let from_id = r.u32()?;
        let from_dir = r.u8()?;
        let to_id = r.u32()?;
        let to_dir = r.u8()?;
        let sc = r.u8()? as usize;
        let mut spots = Vec::with_capacity(sc);
        for _ in 0..sc {
            let spot_id = r.u32()?;
            let t_raw = r.u8()?;
            spots.push(SpotOrder { spot_id, t_raw });
        }
        area.encounters.push(SpotEncounter { from_id, from_dir, to_id, to_dir, spots });
    }
    area.place = r.u16()?;
    let mut ladders: [Vec<u32>; 2] = Default::default();
    if version >= 7 {
        for list in ladders.iter_mut() {
            let n = r.u32()?;
            let n = r.count(n as u64, 4)?;
            for _ in 0..n {
                list.push(r.u32()?);
            }
        }
    }
    if version >= 8 {
        for t in area.earliest_occupy.iter_mut() {
            *t = r.f32()?;
        }
    }
    if version >= 11 {
        for l in area.light_intensity.iter_mut() {
            *l = r.f32()?;
        }
    }
    if version >= 16 {
        let n = r.u32()?;
        let n = r.count(n as u64, 5)?;
        let mut visible_areas = Vec::with_capacity(n);
        for _ in 0..n {
            let id = r.u32()?;
            let attributes = r.u8()?;
            visible_areas.push(AreaBind { id, attributes });
        }
        area.visible_areas = crate::area::VisibleAreas::from_bindings(visible_areas);
        area.inherit_visibility_from = r.u32()?;
    }
    Ok(RawArea { area, connect, ladders })
}

fn read_ladder(r: &mut Reader, version: u32) -> Result<RawLadder, NavError> {
    let id = r.u32()?;
    let mut ladder = NavLadder::blank(id);
    ladder.width = r.f32()?;
    ladder.top = r.vec3()?;
    ladder.bottom = r.vec3()?;
    ladder.length = r.f32()?;
    ladder.dir = r.u32()?;
    if version == 6 {
        ladder.dangling = Some(r.u8()? != 0);
    }
    let mut areas = [0u32; 5];
    for a in areas.iter_mut() {
        *a = r.u32()?;
    }
    Ok(RawLadder { ladder, areas })
}

pub(crate) fn parse(data: &[u8]) -> Result<NavMesh, NavError> {
    let mut r = Reader { data, pos: 0 };
    let magic = r.u32()?;
    if magic != NAV_MAGIC {
        return Err(NavError::BadMagic(magic));
    }
    let version = r.u32()?;
    if !(NAV_MIN_VERSION..=NAV_CURRENT_VERSION).contains(&version) {
        return Err(NavError::UnsupportedVersion(version));
    }
    let sub_version = if version >= 10 { r.u32()? } else { 0 };
    let bsp_size = r.u32()?;
    let analyzed = if version >= 14 { r.u8()? != 0 } else { false };
    let mut places = Vec::new();
    let mut has_unnamed_areas = false;
    let n = r.u16()? as usize;
    for _ in 0..n {
        let len = r.u16()? as usize;
        let b = r.take(len)?;
        let end = b.iter().position(|&c| c == 0).unwrap_or(len);
        places.push(String::from_utf8_lossy(&b[..end]).into_owned());
    }
    if version > 11 {
        has_unnamed_areas = r.u8()? != 0;
    }
    let n = r.u32()?;
    let n = r.count(n as u64, 40)?;
    let mut raws = Vec::with_capacity(n);
    for _ in 0..n {
        raws.push(read_area(&mut r, version)?);
    }
    let n = r.u32()?;
    let n = r.count(n as u64, 56)?;
    let mut raw_ladders = Vec::with_capacity(n);
    for _ in 0..n {
        raw_ladders.push(read_ladder(&mut r, version)?);
    }
    let custom_data = r.rest().to_vec();

    let mut report = LoadReport::default();
    let mut area_ids: HashMap<u32, AreaIdx> = HashMap::with_capacity(raws.len());
    for (i, raw) in raws.iter().enumerate() {
        if area_ids.insert(raw.area.id, AreaIdx(i as u32)).is_some() {
            return Err(NavError::DuplicateAreaId(raw.area.id));
        }
    }
    let mut ladder_ids: HashMap<u32, LadderIdx> = HashMap::with_capacity(raw_ladders.len());
    for (i, raw) in raw_ladders.iter().enumerate() {
        if ladder_ids.insert(raw.ladder.id, LadderIdx(i as u32)).is_some() {
            report.duplicate_ladder_ids += 1;
        }
    }
    let centers: Vec<Vec3> = raws.iter().map(|r| r.area.center).collect();
    let mut areas = Vec::with_capacity(raws.len());
    for (i, raw) in raws.into_iter().enumerate() {
        let mut area = raw.area;
        let c = centers[i];
        for (d, ids) in raw.connect.iter().enumerate() {
            area.connect[d].reserve(ids.len());
            for id in ids {
                match area_ids.get(id) {
                    Some(&idx) => {
                        if idx.index() == i {
                            report.self_connections += 1;
                        }
                        area.connect[d].push(NavConnect { area: idx, length: (centers[idx.index()] - c).length() });
                    }
                    None => report.unresolved_connections += 1,
                }
            }
        }
        for (d, ids) in raw.ladders.iter().enumerate() {
            for id in ids {
                match ladder_ids.get(id) {
                    Some(&idx) => area.ladder[d].push(idx),
                    None => report.unresolved_ladder_links += 1,
                }
            }
        }
        areas.push(area);
    }
    let mut ladders = Vec::with_capacity(raw_ladders.len());
    for raw in raw_ladders {
        let mut ladder = raw.ladder;
        for (slot, id) in ladder.connected_areas_mut().into_iter().zip(raw.areas.iter()) {
            *slot = if *id == 0 {
                None
            } else {
                match area_ids.get(id) {
                    Some(&idx) => Some(idx),
                    None => {
                        report.unresolved_ladder_areas += 1;
                        None
                    }
                }
            };
        }
        ladders.push(ladder);
    }
    let mut mesh = NavMesh::new();
    mesh.version = version;
    mesh.sub_version = sub_version;
    mesh.bsp_size = bsp_size;
    mesh.analyzed = analyzed;
    mesh.places = places;
    mesh.has_unnamed_areas = has_unnamed_areas;
    mesh.custom_data = custom_data;
    mesh.load_report = report;
    mesh.install(areas, ladders);
    Ok(mesh)
}

struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }
    fn vec3(&mut self, v: Vec3) {
        self.f32(v.x);
        self.f32(v.y);
        self.f32(v.z);
    }
    fn len_u32(&mut self, n: usize) -> Result<(), NavError> {
        let v = u32::try_from(n).map_err(|_| NavError::FieldOverflow(n))?;
        self.u32(v);
        Ok(())
    }
    fn len_u8(&mut self, n: usize) -> Result<(), NavError> {
        let v = u8::try_from(n).map_err(|_| NavError::FieldOverflow(n))?;
        self.u8(v);
        Ok(())
    }
}

pub(crate) fn write(mesh: &NavMesh, version: u32) -> Result<Vec<u8>, NavError> {
    if !(NAV_MIN_VERSION..=NAV_CURRENT_VERSION).contains(&version) {
        return Err(NavError::UnsupportedVersion(version));
    }
    let mut w = Writer { buf: Vec::with_capacity(64 + mesh.areas.len() * 160) };
    w.u32(NAV_MAGIC);
    w.u32(version);
    if version >= 10 {
        w.u32(mesh.sub_version);
    }
    w.u32(mesh.bsp_size);
    if version >= 14 {
        w.u8(mesh.analyzed as u8);
    }
    let pc = u16::try_from(mesh.places.len()).map_err(|_| NavError::TooManyPlaces)?;
    w.u16(pc);
    for p in &mesh.places {
        let bytes = p.as_bytes();
        let len = u16::try_from(bytes.len() + 1).map_err(|_| NavError::FieldOverflow(bytes.len()))?;
        w.u16(len);
        w.buf.extend_from_slice(bytes);
        w.u8(0);
    }
    if version > 11 {
        w.u8(mesh.has_unnamed_areas as u8);
    }
    w.len_u32(mesh.areas.len())?;
    for area in &mesh.areas {
        w.u32(area.id);
        if version <= 8 {
            w.u8(area.attributes as u8);
        } else if version < 13 {
            w.u16(area.attributes as u16);
        } else {
            w.u32(area.attributes);
        }
        w.vec3(area.nw);
        w.vec3(area.se);
        w.f32(area.ne_z);
        w.f32(area.sw_z);
        for list in &area.connect {
            w.len_u32(list.len())?;
            for c in list {
                w.u32(mesh.areas[c.area.index()].id);
            }
        }
        w.len_u8(area.hiding_spots.len())?;
        for s in &area.hiding_spots {
            w.u32(s.id);
            w.vec3(s.pos);
            w.u8(s.flags);
        }
        if version < 15 {
            w.len_u8(area.approach.len())?;
            for a in &area.approach {
                w.u32(a.here_id);
                w.u32(a.prev_id);
                w.u8(a.prev_to_here_how);
                w.u32(a.next_id);
                w.u8(a.here_to_next_how);
            }
        }
        w.len_u32(area.encounters.len())?;
        for e in &area.encounters {
            w.u32(e.from_id);
            w.u8(e.from_dir);
            w.u32(e.to_id);
            w.u8(e.to_dir);
            w.len_u8(e.spots.len())?;
            for s in &e.spots {
                w.u32(s.spot_id);
                w.u8(s.t_raw);
            }
        }
        w.u16(area.place);
        if version >= 7 {
            for list in &area.ladder {
                w.len_u32(list.len())?;
                for l in list {
                    w.u32(mesh.ladders[l.index()].id);
                }
            }
        }
        if version >= 8 {
            for t in &area.earliest_occupy {
                w.f32(*t);
            }
        }
        if version >= 11 {
            for l in &area.light_intensity {
                w.f32(*l);
            }
        }
        if version >= 16 {
            w.len_u32(area.visible_areas.len())?;
            for b in area.visible_areas.iter() {
                w.u32(b.id);
                w.u8(b.attributes);
            }
            w.u32(area.inherit_visibility_from);
        }
    }
    w.len_u32(mesh.ladders.len())?;
    for l in &mesh.ladders {
        w.u32(l.id);
        w.f32(l.width);
        w.vec3(l.top);
        w.vec3(l.bottom);
        w.f32(l.length);
        w.u32(l.dir);
        if version == 6 {
            w.u8(l.dangling.unwrap_or(false) as u8);
        }
        for a in l.connected_areas() {
            w.u32(a.map(|a| mesh.areas[a.index()].id).unwrap_or(0));
        }
    }
    w.buf.extend_from_slice(&mesh.custom_data);
    Ok(w.buf)
}
