use crate::area::{AreaIdx, HidingSpot, LadderIdx, NavArea, NavConnect};
use crate::ladder::NavLadder;
use crate::math::Vec3;
use crate::mesh::NavMesh;
use crate::types::{Corner, LadderConnection, LadderDir, NavDir};

impl NavMesh {
    pub fn reset(&mut self) {
        *self = NavMesh::new();
    }

    fn push_area(&mut self, area: NavArea) -> AreaIdx {
        let idx = AreaIdx(self.areas.len() as u32);
        self.area_ids.entry(area.id).or_insert(idx);
        let covered = self.grid.covers(&area) && !self.areas.is_empty();
        self.areas.push(area);
        self.search.resize(self.areas.len());
        if covered {
            let a = &self.areas[idx.index()];
            let mut g = std::mem::take(&mut self.grid);
            g.insert(idx.0, a);
            self.grid = g;
        } else {
            self.rebuild_grid();
        }
        idx
    }

    pub fn create_area(&mut self, corner: Vec3, opposite: Vec3) -> AreaIdx {
        let id = self.alloc_area_id();
        let mut area = NavArea::blank(id);
        area.build(corner, opposite);
        self.push_area(area)
    }

    pub fn create_area_from_corners(&mut self, nw: Vec3, ne_z: f32, se: Vec3, sw_z: f32) -> AreaIdx {
        let id = self.alloc_area_id();
        let mut area = NavArea::blank(id);
        area.nw = Vec3::new(nw.x.min(se.x), nw.y.min(se.y), nw.z);
        area.se = Vec3::new(nw.x.max(se.x), nw.y.max(se.y), se.z);
        area.ne_z = ne_z;
        area.sw_z = sw_z;
        area.update_cache();
        self.push_area(area)
    }

    fn alloc_area_id(&mut self) -> u32 {
        while self.area_ids.contains_key(&self.next_area_id) || self.next_area_id == 0 {
            self.next_area_id = self.next_area_id.wrapping_add(1);
        }
        let id = self.next_area_id;
        self.next_area_id = self.next_area_id.wrapping_add(1);
        id
    }

    fn alloc_ladder_id(&mut self) -> u32 {
        while self.ladder_ids.contains_key(&self.next_ladder_id) || self.next_ladder_id == 0 {
            self.next_ladder_id = self.next_ladder_id.wrapping_add(1);
        }
        let id = self.next_ladder_id;
        self.next_ladder_id = self.next_ladder_id.wrapping_add(1);
        id
    }

    pub fn remove_area(&mut self, a: AreaIdx) -> bool {
        if a.index() >= self.areas.len() {
            return false;
        }
        let removed = self.areas.remove(a.index());
        let rid = removed.id;
        let shift = |x: &mut AreaIdx| {
            if x.0 > a.0 {
                x.0 -= 1;
            }
        };
        for area in self.areas.iter_mut() {
            for list in area.connect.iter_mut() {
                list.retain(|c| c.area != a);
                for c in list.iter_mut() {
                    shift(&mut c.area);
                }
            }
            area.visible_areas.retain(|b| b.id != rid);
            if area.inherit_visibility_from == rid {
                area.inherit_visibility_from = 0;
            }
            area.encounters.retain(|e| e.from_id != rid && e.to_id != rid);
            area.approach.retain(|p| p.here_id != rid && p.prev_id != rid && p.next_id != rid);
        }
        for l in self.ladders.iter_mut() {
            for slot in l.connected_areas_mut() {
                if *slot == Some(a) {
                    *slot = None;
                } else if let Some(x) = slot.as_mut() {
                    shift(x);
                }
            }
        }
        self.marked_area = match self.marked_area {
            Some(m) if m == a => None,
            Some(mut m) => {
                shift(&mut m);
                Some(m)
            }
            None => None,
        };
        self.search.remove_at(a.index());
        self.rebuild_ids();
        self.rebuild_grid();
        true
    }

    pub fn connect_areas(&mut self, from: AreaIdx, to: AreaIdx, dir: Option<NavDir>) -> bool {
        if from == to || from.index() >= self.areas.len() || to.index() >= self.areas.len() {
            return false;
        }
        let tc = self.areas[to.index()].center;
        let fa = &self.areas[from.index()];
        let dir = dir.unwrap_or_else(|| fa.compute_direction(tc));
        if fa.is_connected_dir(to, dir) {
            return false;
        }
        let length = (tc - fa.center).length();
        self.areas[from.index()].connect[dir.index()].push(NavConnect { area: to, length });
        true
    }

    pub fn disconnect_areas(&mut self, from: AreaIdx, to: AreaIdx) -> bool {
        let mut any = false;
        for list in self.areas[from.index()].connect.iter_mut() {
            let before = list.len();
            list.retain(|c| c.area != to);
            any |= list.len() != before;
        }
        any
    }

    pub fn connect_area_to_ladder(&mut self, a: AreaIdx, l: LadderIdx) -> bool {
        if a.index() >= self.areas.len() || l.index() >= self.ladders.len() {
            return false;
        }
        let ld = &self.ladders[l.index()];
        let mid = (ld.top.z + ld.bottom.z) * 0.5;
        let dir = if self.areas[a.index()].center.z > mid { LadderDir::Down } else { LadderDir::Up };
        let list = &mut self.areas[a.index()].ladder[dir as usize];
        if list.contains(&l) {
            return false;
        }
        list.push(l);
        true
    }

    pub fn disconnect_area_from_ladder(&mut self, a: AreaIdx, l: LadderIdx) -> bool {
        let mut any = false;
        for list in self.areas[a.index()].ladder.iter_mut() {
            let before = list.len();
            list.retain(|x| *x != l);
            any |= list.len() != before;
        }
        any
    }

    pub fn set_attributes(&mut self, a: AreaIdx, attributes: u32) {
        self.areas[a.index()].attributes = attributes;
    }

    pub fn add_attributes(&mut self, a: AreaIdx, attributes: u32) {
        self.areas[a.index()].attributes |= attributes;
    }

    pub fn remove_attributes(&mut self, a: AreaIdx, attributes: u32) {
        self.areas[a.index()].attributes &= !attributes;
    }

    pub fn set_place(&mut self, a: AreaIdx, name: Option<&str>) -> bool {
        let place = match name {
            None | Some("") => 0,
            Some(n) => match self.find_place(n) {
                Some(p) => p,
                None => {
                    if self.places.len() >= u16::MAX as usize - 1 {
                        return false;
                    }
                    self.places.push(n.to_string());
                    self.places.len() as u16
                }
            },
        };
        self.areas[a.index()].place = place;
        true
    }

    pub fn set_corner(&mut self, a: AreaIdx, corner: Option<Corner>, pos: Vec3) {
        self.areas[a.index()].set_corner(corner, pos);
        self.refresh_area_geometry(a);
    }

    pub fn set_extent(&mut self, a: AreaIdx, nw: Vec3, se: Vec3, ne_z: f32, sw_z: f32) {
        {
            let area = &mut self.areas[a.index()];
            area.nw = Vec3::new(nw.x.min(se.x), nw.y.min(se.y), nw.z);
            area.se = Vec3::new(nw.x.max(se.x), nw.y.max(se.y), se.z);
            area.ne_z = ne_z;
            area.sw_z = sw_z;
            area.update_cache();
        }
        self.refresh_area_geometry(a);
    }

    pub fn place_on_ground(&mut self, a: AreaIdx, corner: Option<Corner>, mut ground: impl FnMut(Vec3) -> Option<f32>) {
        let corners: Vec<Corner> = match corner {
            Some(c) => vec![c],
            None => Corner::ALL.to_vec(),
        };
        for c in corners {
            let p = self.areas[a.index()].corner(c);
            if let Some(z) = ground(p + Vec3::new(0.0, 0.0, crate::types::STEP_HEIGHT)) {
                self.areas[a.index()].set_corner(Some(c), p.with_z(z));
            }
        }
        self.refresh_area_geometry(a);
    }

    fn refresh_area_geometry(&mut self, a: AreaIdx) {
        let centers: Vec<Vec3> = self.areas.iter().map(|x| x.center).collect();
        for (i, area) in self.areas.iter_mut().enumerate() {
            let ci = centers[i];
            for list in area.connect.iter_mut() {
                for c in list.iter_mut() {
                    if i == a.index() || c.area == a {
                        c.length = (centers[c.area.index()] - ci).length();
                    }
                }
            }
        }
        self.rebuild_grid();
    }

    pub fn add_hiding_spot(&mut self, a: AreaIdx, pos: Vec3, flags: u8) -> u32 {
        let id = self.next_hiding_spot_id;
        self.next_hiding_spot_id = self.next_hiding_spot_id.wrapping_add(1).max(1);
        self.areas[a.index()].hiding_spots.push(HidingSpot { id, pos, flags });
        id
    }

    pub fn create_ladder(&mut self, top: Vec3, bottom: Vec3, width: f32, dir: NavDir) -> LadderIdx {
        let id = self.alloc_ladder_id();
        let mut l = NavLadder::blank(id);
        l.top = top;
        l.bottom = bottom;
        l.width = width;
        l.length = (top - bottom).length();
        l.dir = dir as u32;
        if self.version == 6 {
            l.dangling = Some(false);
        }
        let idx = LadderIdx(self.ladders.len() as u32);
        self.ladder_ids.entry(id).or_insert(idx);
        self.ladders.push(l);
        idx
    }

    pub fn remove_ladder(&mut self, l: LadderIdx) -> bool {
        if l.index() >= self.ladders.len() {
            return false;
        }
        self.ladders.remove(l.index());
        for area in self.areas.iter_mut() {
            for list in area.ladder.iter_mut() {
                list.retain(|x| *x != l);
                for x in list.iter_mut() {
                    if x.0 > l.0 {
                        x.0 -= 1;
                    }
                }
            }
        }
        self.marked_ladder = match self.marked_ladder {
            Some(m) if m == l => None,
            Some(m) if m.0 > l.0 => Some(LadderIdx(m.0 - 1)),
            other => other,
        };
        self.rebuild_ids();
        true
    }

    pub fn set_ladder_area(&mut self, l: LadderIdx, which: LadderConnection, area: Option<AreaIdx>) {
        *self.ladders[l.index()].connection_mut(which) = area;
    }

    pub fn ladder_connect_to(&mut self, l: LadderIdx, a: AreaIdx) -> bool {
        if a.index() >= self.areas.len() || l.index() >= self.ladders.len() {
            return false;
        }
        let ld = &self.ladders[l.index()];
        let ac = self.areas[a.index()].center;
        let mid = (ld.top.z + ld.bottom.z) * 0.5;
        let which = if ac.z > mid {
            let v = ac - ld.top;
            let dir = if v.x.abs() > v.y.abs() {
                if v.x > 0.0 {
                    NavDir::East
                } else {
                    NavDir::West
                }
            } else if v.y > 0.0 {
                NavDir::South
            } else {
                NavDir::North
            };
            let ldir = ld.direction();
            let left = |d: NavDir| match d {
                NavDir::North => NavDir::West,
                NavDir::East => NavDir::North,
                NavDir::South => NavDir::East,
                NavDir::West => NavDir::South,
            };
            if ldir == Some(dir) {
                LadderConnection::TopBehind
            } else if ldir.map(|d| d.opposite()) == Some(dir) {
                LadderConnection::TopForward
            } else if ldir.map(left) == Some(dir) {
                LadderConnection::TopLeft
            } else {
                LadderConnection::TopRight
            }
        } else {
            LadderConnection::Bottom
        };
        *self.ladders[l.index()].connection_mut(which) = Some(a);
        true
    }

    pub fn ladder_disconnect(&mut self, l: LadderIdx, a: AreaIdx) -> bool {
        let mut any = false;
        for slot in self.ladders[l.index()].connected_areas_mut() {
            if *slot == Some(a) {
                *slot = None;
                any = true;
            }
        }
        any
    }

    pub fn set_marked_area(&mut self, a: Option<AreaIdx>) {
        self.marked_area = a;
    }

    pub fn set_marked_ladder(&mut self, l: Option<LadderIdx>) {
        self.marked_ladder = l;
    }
}
