use crate::math::Vec3;
use crate::types::{Corner, LadderDir, NavDir, COPLANAR_SLOPE_LIMIT};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AreaIdx(pub u32);

impl AreaIdx {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LadderIdx(pub u32);

impl LadderIdx {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavConnect {
    pub area: AreaIdx,
    pub length: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HidingSpot {
    pub id: u32,
    pub pos: Vec3,
    pub flags: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpotOrder {
    pub spot_id: u32,
    pub t_raw: u8,
}

impl SpotOrder {
    pub fn t(&self) -> f32 {
        self.t_raw as f32 / 255.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpotEncounter {
    pub from_id: u32,
    pub from_dir: u8,
    pub to_id: u32,
    pub to_dir: u8,
    pub spots: Vec<SpotOrder>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApproachInfo {
    pub here_id: u32,
    pub prev_id: u32,
    pub prev_to_here_how: u8,
    pub next_id: u32,
    pub here_to_next_how: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct AreaBind {
    pub id: u32,
    pub attributes: u8,
}

#[derive(Clone, Debug)]
pub struct VisibleAreas(VisibleAreaStorage);

#[derive(Clone, Debug)]
enum VisibleAreaStorage {
    Packed(Vec<u16>),
    Full(Vec<AreaBind>),
}

impl PartialEq for VisibleAreas {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl Eq for VisibleAreas {}

impl Default for VisibleAreas {
    fn default() -> Self {
        Self(VisibleAreaStorage::Packed(Vec::new()))
    }
}

impl VisibleAreas {
    pub(crate) fn from_bindings(bindings: Vec<AreaBind>) -> Self {
        if bindings.iter().all(|b| b.id <= u32::from(u16::MAX >> 2) && b.attributes <= 3) {
            let packed = bindings.into_iter().map(|b| ((b.id as u16) << 2) | u16::from(b.attributes)).collect();
            Self(VisibleAreaStorage::Packed(packed))
        } else {
            Self(VisibleAreaStorage::Full(bindings))
        }
    }

    pub fn len(&self) -> usize {
        match &self.0 {
            VisibleAreaStorage::Packed(areas) => areas.len(),
            VisibleAreaStorage::Full(areas) => areas.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = AreaBind> + '_ {
        let (packed, full) = match &self.0 {
            VisibleAreaStorage::Packed(areas) => (areas.as_slice(), &[][..]),
            VisibleAreaStorage::Full(areas) => (&[][..], areas.as_slice()),
        };
        packed.iter().map(|&entry| AreaBind { id: u32::from(entry >> 2), attributes: (entry & 3) as u8 })
            .chain(full.iter().copied())
    }

    fn attributes(&self, id: u32) -> Option<u8> {
        match &self.0 {
            VisibleAreaStorage::Packed(areas) => {
                let key = u16::try_from(id).ok()?;
                areas.iter().find(|&&entry| entry >> 2 == key).map(|&entry| (entry & 3) as u8)
            }
            VisibleAreaStorage::Full(areas) => areas.iter().find(|area| area.id == id).map(|area| area.attributes),
        }
    }

    pub(crate) fn remove_area(&mut self, id: u32) {
        match &mut self.0 {
            VisibleAreaStorage::Packed(areas) => areas.retain(|&entry| u32::from(entry >> 2) != id),
            VisibleAreaStorage::Full(areas) => areas.retain(|area| area.id != id),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavArea {
    pub(crate) id: u32,
    pub attributes: u32,
    pub(crate) nw: Vec3,
    pub(crate) se: Vec3,
    pub(crate) ne_z: f32,
    pub(crate) sw_z: f32,
    pub(crate) center: Vec3,
    pub(crate) inv_dx: f32,
    pub(crate) inv_dy: f32,
    pub(crate) connect: [Vec<NavConnect>; 4],
    pub(crate) ladder: [Vec<LadderIdx>; 2],
    pub hiding_spots: Vec<HidingSpot>,
    pub approach: Vec<ApproachInfo>,
    pub encounters: Vec<SpotEncounter>,
    pub place: u16,
    pub earliest_occupy: [f32; 2],
    pub light_intensity: [f32; 4],
    pub visible_areas: VisibleAreas,
    pub inherit_visibility_from: u32,
    pub underwater: bool,
    pub blocked: bool,
    pub damaging: bool,
}

impl NavArea {
    pub(crate) fn blank(id: u32) -> NavArea {
        NavArea {
            id,
            attributes: 0,
            nw: Vec3::ZERO,
            se: Vec3::ZERO,
            ne_z: 0.0,
            sw_z: 0.0,
            center: Vec3::ZERO,
            inv_dx: 0.0,
            inv_dy: 0.0,
            connect: Default::default(),
            ladder: Default::default(),
            hiding_spots: Vec::new(),
            approach: Vec::new(),
            encounters: Vec::new(),
            place: 0,
            earliest_occupy: [0.0; 2],
            light_intensity: [1.0; 4],
            visible_areas: VisibleAreas::default(),
            inherit_visibility_from: 0,
            underwater: false,
            blocked: false,
            damaging: false,
        }
    }

    pub(crate) fn update_cache(&mut self) {
        self.center = Vec3::new(
            (self.nw.x + self.se.x) / 2.0,
            (self.nw.y + self.se.y) / 2.0,
            (self.nw.z + self.se.z) / 2.0,
        );
        let dx = self.se.x - self.nw.x;
        let dy = self.se.y - self.nw.y;
        if dx > 0.0 && dy > 0.0 {
            self.inv_dx = 1.0 / dx;
            self.inv_dy = 1.0 / dy;
        } else {
            self.inv_dx = 0.0;
            self.inv_dy = 0.0;
        }
    }

    pub(crate) fn build(&mut self, corner: Vec3, other: Vec3) {
        if corner.x < other.x {
            self.nw.x = corner.x;
            self.se.x = other.x;
        } else {
            self.se.x = corner.x;
            self.nw.x = other.x;
        }
        if corner.y < other.y {
            self.nw.y = corner.y;
            self.se.y = other.y;
        } else {
            self.se.y = corner.y;
            self.nw.y = other.y;
        }
        self.nw.z = corner.z;
        self.se.z = other.z;
        self.ne_z = corner.z;
        self.sw_z = other.z;
        self.update_cache();
    }

    pub(crate) fn set_corner(&mut self, corner: Option<Corner>, pos: Vec3) {
        match corner {
            Some(Corner::NorthWest) => self.nw = pos,
            Some(Corner::NorthEast) => {
                self.se.x = pos.x;
                self.nw.y = pos.y;
                self.ne_z = pos.z;
            }
            Some(Corner::SouthWest) => {
                self.nw.x = pos.x;
                self.se.y = pos.y;
                self.sw_z = pos.z;
            }
            Some(Corner::SouthEast) => self.se = pos,
            None => {
                let delta = pos - self.center;
                self.nw += delta;
                self.se += delta;
                self.ne_z += delta.z;
                self.sw_z += delta.z;
            }
        }
        self.update_cache();
    }

    #[inline]
    pub fn id(&self) -> u32 {
        self.id
    }

    #[inline]
    pub fn has_attributes(&self, mask: u32) -> bool {
        self.attributes & mask != 0
    }

    #[inline]
    pub fn nw_corner(&self) -> Vec3 {
        self.nw
    }

    #[inline]
    pub fn se_corner(&self) -> Vec3 {
        self.se
    }

    #[inline]
    pub fn ne_z(&self) -> f32 {
        self.ne_z
    }

    #[inline]
    pub fn sw_z(&self) -> f32 {
        self.sw_z
    }

    #[inline]
    pub fn center(&self) -> Vec3 {
        self.center
    }

    pub fn corner(&self, c: Corner) -> Vec3 {
        match c {
            Corner::NorthWest => self.nw,
            Corner::NorthEast => Vec3::new(self.se.x, self.nw.y, self.ne_z),
            Corner::SouthEast => self.se,
            Corner::SouthWest => Vec3::new(self.nw.x, self.se.y, self.sw_z),
        }
    }

    #[inline]
    pub fn size_x(&self) -> f32 {
        self.se.x - self.nw.x
    }

    #[inline]
    pub fn size_y(&self) -> f32 {
        self.se.y - self.nw.y
    }

    pub fn extent(&self) -> (Vec3, Vec3) {
        let lo = self.nw.z.min(self.se.z).min(self.ne_z).min(self.sw_z);
        let hi = self.nw.z.max(self.se.z).max(self.ne_z).max(self.sw_z);
        (Vec3::new(self.nw.x, self.nw.y, lo), Vec3::new(self.se.x, self.se.y, hi))
    }

    #[inline]
    pub fn z_at(&self, x: f32, y: f32) -> f32 {
        if self.inv_dx == 0.0 || self.inv_dy == 0.0 {
            return self.ne_z;
        }
        let u = ((x - self.nw.x) * self.inv_dx).clamp(0.0, 1.0);
        let v = ((y - self.nw.y) * self.inv_dy).clamp(0.0, 1.0);
        let north = self.nw.z + u * (self.ne_z - self.nw.z);
        let south = self.sw_z + u * (self.se.z - self.sw_z);
        north + v * (south - north)
    }

    #[inline]
    pub fn z_at_point(&self, p: Vec3) -> f32 {
        self.z_at(p.x, p.y)
    }

    #[inline]
    pub fn is_overlapping(&self, p: Vec3, tolerance: f32) -> bool {
        p.x + tolerance >= self.nw.x
            && p.x - tolerance <= self.se.x
            && p.y + tolerance >= self.nw.y
            && p.y - tolerance <= self.se.y
    }

    pub fn is_overlapping_area(&self, o: &NavArea) -> bool {
        o.nw.x < self.se.x && o.se.x > self.nw.x && o.nw.y < self.se.y && o.se.y > self.nw.y
    }

    pub fn contains_area(&self, o: &NavArea) -> bool {
        self.nw.x <= o.nw.x && self.se.x >= o.se.x && self.nw.y <= o.nw.y && self.se.y >= o.se.y
    }

    #[inline]
    pub fn closest_point(&self, p: Vec3) -> Vec3 {
        let x = p.x.max(self.nw.x).min(self.se.x);
        let y = p.y.max(self.nw.y).min(self.se.y);
        Vec3::new(x, y, self.z_at(x, y))
    }

    pub fn normal(&self, alternate: bool) -> Vec3 {
        let (u, v) = if !alternate {
            (
                Vec3::new(self.se.x - self.nw.x, 0.0, self.ne_z - self.nw.z),
                Vec3::new(0.0, self.se.y - self.nw.y, self.sw_z - self.nw.z),
            )
        } else {
            (
                Vec3::new(self.nw.x - self.se.x, 0.0, self.sw_z - self.se.z),
                Vec3::new(0.0, self.nw.y - self.se.y, self.ne_z - self.se.z),
            )
        };
        u.cross(v).normalized()
    }

    pub fn is_flat(&self) -> bool {
        self.normal(false).dot(self.normal(true)) > COPLANAR_SLOPE_LIMIT
    }

    pub fn is_coplanar(&self, o: &NavArea) -> bool {
        self.normal(false).dot(o.normal(false)) > COPLANAR_SLOPE_LIMIT
    }

    pub fn is_roughly_square(&self) -> bool {
        let aspect = self.size_x() / self.size_y();
        let max_aspect = 3.01;
        let min_aspect = 1.0 / max_aspect;
        aspect >= min_aspect && aspect <= max_aspect
    }

    pub fn compute_direction(&self, p: Vec3) -> NavDir {
        if p.x >= self.nw.x && p.x <= self.se.x {
            if p.y < self.nw.y {
                return NavDir::North;
            } else if p.y > self.se.y {
                return NavDir::South;
            }
        } else if p.y >= self.nw.y && p.y <= self.se.y {
            if p.x < self.nw.x {
                return NavDir::West;
            } else if p.x > self.se.x {
                return NavDir::East;
            }
        }
        let to = p - self.center;
        if to.x.abs() > to.y.abs() {
            if to.x > 0.0 {
                NavDir::East
            } else {
                NavDir::West
            }
        } else if to.y > 0.0 {
            NavDir::South
        } else {
            NavDir::North
        }
    }

    #[inline]
    pub fn connections(&self, dir: NavDir) -> &[NavConnect] {
        &self.connect[dir.index()]
    }

    #[inline]
    pub fn adjacent_count(&self, dir: NavDir) -> usize {
        self.connect[dir.index()].len()
    }

    pub fn total_adjacent_count(&self) -> usize {
        self.connect.iter().map(|c| c.len()).sum()
    }

    pub fn adjacent_areas(&self) -> impl Iterator<Item = AreaIdx> + '_ {
        self.connect.iter().flat_map(|c| c.iter().map(|n| n.area))
    }

    pub fn is_connected_dir(&self, other: AreaIdx, dir: NavDir) -> bool {
        self.connect[dir.index()].iter().any(|c| c.area == other)
    }

    #[inline]
    pub fn ladders(&self, dir: LadderDir) -> &[LadderIdx] {
        &self.ladder[dir as usize]
    }

    pub fn random_point(&self, u: f32, v: f32) -> Vec3 {
        let x = self.nw.x + (self.se.x - self.nw.x) * u.clamp(0.0, 1.0);
        let y = self.nw.y + (self.se.y - self.nw.y) * v.clamp(0.0, 1.0);
        Vec3::new(x, y, self.z_at(x, y))
    }

    pub fn light_intensity_avg(&self) -> f32 {
        self.light_intensity.iter().sum::<f32>() / 4.0
    }

    pub fn light_intensity_at(&self, p: Vec3) -> f32 {
        let tx = p.x.clamp(self.nw.x.min(self.se.x), self.se.x.max(self.nw.x));
        let ty = p.y.clamp(self.nw.y.min(self.se.y), self.se.y.max(self.nw.y));
        let sx = self.se.x - self.nw.x;
        let sy = self.se.y - self.nw.y;
        let dx = if sx != 0.0 { (tx - self.nw.x) / sx } else { 0.0 };
        let dy = if sy != 0.0 { (ty - self.nw.y) / sy } else { 0.0 };
        let li = &self.light_intensity;
        let north = li[Corner::NorthWest as usize] * (1.0 - dx) + li[Corner::NorthEast as usize] * dx;
        let south = li[Corner::SouthWest as usize] * (1.0 - dx) + li[Corner::SouthEast as usize] * dx;
        north * (1.0 - dy) + south * dy
    }

    pub fn hiding_spots_with(&self, flags: u8) -> impl Iterator<Item = &HidingSpot> + '_ {
        self.hiding_spots.iter().filter(move |s| s.flags & flags != 0)
    }

    pub fn compute_portal(&self, to: &NavArea, dir: NavDir) -> (Vec3, f32) {
        let mut center = Vec3::ZERO;
        let half_width;
        match dir {
            NavDir::North | NavDir::South => {
                center.y = if dir == NavDir::North { self.nw.y } else { self.se.y };
                let mut left = self.nw.x.max(to.nw.x);
                let mut right = self.se.x.min(to.se.x);
                if left < self.nw.x {
                    left = self.nw.x;
                } else if left > self.se.x {
                    left = self.se.x;
                }
                if right < self.nw.x {
                    right = self.nw.x;
                } else if right > self.se.x {
                    right = self.se.x;
                }
                center.x = (left + right) / 2.0;
                half_width = (right - left) / 2.0;
            }
            NavDir::East | NavDir::West => {
                center.x = if dir == NavDir::West { self.nw.x } else { self.se.x };
                let mut top = self.nw.y.max(to.nw.y);
                let mut bottom = self.se.y.min(to.se.y);
                if top < self.nw.y {
                    top = self.nw.y;
                } else if top > self.se.y {
                    top = self.se.y;
                }
                if bottom < self.nw.y {
                    bottom = self.nw.y;
                } else if bottom > self.se.y {
                    bottom = self.se.y;
                }
                center.y = (top + bottom) / 2.0;
                half_width = (bottom - top) / 2.0;
            }
        }
        center.z = self.z_at(center.x, center.y);
        (center, half_width)
    }

    pub fn find_visible(&self, id: u32) -> Option<u8> {
        self.visible_areas.attributes(id)
    }
}

#[cfg(test)]
mod visible_area_tests {
    use super::{AreaBind, VisibleAreas};

    #[test]
    fn visibility_keeps_order_and_supports_large_ids_and_attributes() {
        let first = AreaBind { id: 16383, attributes: 3 };
        let second = AreaBind { id: 7, attributes: 0 };
        let packed = VisibleAreas::from_bindings(vec![first, second]);
        assert_eq!(packed.iter().collect::<Vec<_>>(), vec![first, second]);
        assert_eq!(packed.attributes(16383), Some(3));
        assert_eq!(packed.attributes(65536), None);

        let wide = AreaBind { id: 65536, attributes: 255 };
        let mut full = VisibleAreas::from_bindings(vec![first, wide, second]);
        assert_eq!(full.iter().collect::<Vec<_>>(), vec![first, wide, second]);
        assert_eq!(full.attributes(65536), Some(255));
        full.remove_area(65536);
        assert_eq!(full, packed);
    }
}
