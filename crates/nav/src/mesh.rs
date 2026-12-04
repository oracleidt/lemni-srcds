use std::collections::HashMap;
use std::path::Path;

use crate::area::{AreaIdx, LadderIdx, NavArea};
use crate::io::{self, NavError};
use crate::ladder::NavLadder;
use crate::math::Vec3;
use crate::search::SearchState;
use crate::types::*;

pub trait NavWorld {
    fn hull_clear(&self, start: Vec3, end: Vec3, mins: Vec3, maxs: Vec3) -> bool;
    fn line_clear(&self, start: Vec3, end: Vec3) -> bool;
    fn ground_height(&self, pos: Vec3) -> Option<f32>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadReport {
    pub unresolved_connections: usize,
    pub unresolved_ladder_links: usize,
    pub unresolved_ladder_areas: usize,
    pub duplicate_ladder_ids: usize,
    pub self_connections: usize,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Grid {
    pub(crate) min_x: f32,
    pub(crate) min_y: f32,
    pub(crate) max_x: f32,
    pub(crate) max_y: f32,
    pub(crate) size_x: usize,
    pub(crate) size_y: usize,
    pub(crate) cells: Vec<Vec<u32>>,
}

impl Grid {
    pub(crate) fn build(areas: &[NavArea]) -> Grid {
        if areas.is_empty() {
            return Grid { size_x: 1, size_y: 1, cells: vec![Vec::new()], ..Default::default() };
        }
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for a in areas {
            min_x = min_x.min(a.nw.x);
            min_y = min_y.min(a.nw.y);
            max_x = max_x.max(a.se.x);
            max_y = max_y.max(a.se.y);
        }
        let size_x = (((max_x - min_x) / GRID_CELL_SIZE) as usize).saturating_add(1).min(1 << 14);
        let size_y = (((max_y - min_y) / GRID_CELL_SIZE) as usize).saturating_add(1).min(1 << 14);
        let mut g = Grid { min_x, min_y, max_x, max_y, size_x, size_y, cells: vec![Vec::new(); size_x * size_y] };
        for (i, a) in areas.iter().enumerate() {
            g.insert(i as u32, a);
        }
        g
    }

    #[inline]
    pub(crate) fn gx(&self, wx: f32) -> usize {
        let x = ((wx - self.min_x) / GRID_CELL_SIZE) as i64;
        x.clamp(0, self.size_x as i64 - 1) as usize
    }

    #[inline]
    pub(crate) fn gy(&self, wy: f32) -> usize {
        let y = ((wy - self.min_y) / GRID_CELL_SIZE) as i64;
        y.clamp(0, self.size_y as i64 - 1) as usize
    }

    pub(crate) fn covers(&self, a: &NavArea) -> bool {
        a.nw.x >= self.min_x && a.se.x <= self.max_x && a.nw.y >= self.min_y && a.se.y <= self.max_y
    }

    pub(crate) fn insert(&mut self, idx: u32, a: &NavArea) {
        let (x0, x1) = (self.gx(a.nw.x), self.gx(a.se.x));
        let (y0, y1) = (self.gy(a.nw.y), self.gy(a.se.y));
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.cells[x + y * self.size_x].push(idx);
            }
        }
    }

    #[inline]
    pub(crate) fn cell(&self, x: usize, y: usize) -> &[u32] {
        &self.cells[x + y * self.size_x]
    }

    #[inline]
    pub(crate) fn cell_at(&self, wx: f32, wy: f32) -> &[u32] {
        self.cell(self.gx(wx), self.gy(wy))
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshStats {
    pub areas: usize,
    pub ladders: usize,
    pub places: usize,
    pub areas_with_place: usize,
    pub connections: usize,
    pub connections_back_opposite: usize,
    pub connections_back_any: usize,
    pub one_way_connections: usize,
    pub self_connections: usize,
    pub duplicate_connections: usize,
    pub ladder_links: usize,
    pub ladder_area_refs: usize,
    pub hiding_spots: usize,
    pub encounter_paths: usize,
    pub encounter_spots: usize,
    pub approach_spots: usize,
    pub visible_area_refs: usize,
    pub inherit_visibility_refs: usize,
    pub unresolved_visibility_refs: usize,
    pub degenerate_areas: usize,
    pub flat_areas: usize,
    pub isolated_areas: usize,
    pub components: usize,
    pub largest_component: usize,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
    pub total_area_xy: f64,
    pub attribute_counts: Vec<(u32, usize)>,
    pub grid_size: (usize, usize),
    pub max_cell_occupancy: usize,
}

#[derive(Clone, Debug)]
pub struct NavMesh {
    pub version: u32,
    pub sub_version: u32,
    pub bsp_size: u32,
    pub analyzed: bool,
    pub places: Vec<String>,
    pub has_unnamed_areas: bool,
    pub custom_data: Vec<u8>,
    pub marked_area: Option<AreaIdx>,
    pub marked_ladder: Option<LadderIdx>,
    pub player_spawn_name: String,
    pub load_report: LoadReport,
    pub(crate) areas: Vec<NavArea>,
    pub(crate) ladders: Vec<NavLadder>,
    pub(crate) area_ids: HashMap<u32, AreaIdx>,
    pub(crate) ladder_ids: HashMap<u32, LadderIdx>,
    pub(crate) next_area_id: u32,
    pub(crate) next_ladder_id: u32,
    pub(crate) next_hiding_spot_id: u32,
    pub(crate) grid: Grid,
    pub(crate) search: SearchState,
}

impl PartialEq for NavMesh {
    fn eq(&self, o: &Self) -> bool {
        self.version == o.version
            && self.sub_version == o.sub_version
            && self.bsp_size == o.bsp_size
            && self.analyzed == o.analyzed
            && self.places == o.places
            && self.has_unnamed_areas == o.has_unnamed_areas
            && self.custom_data == o.custom_data
            && self.areas == o.areas
            && self.ladders == o.ladders
    }
}

impl Default for NavMesh {
    fn default() -> Self {
        NavMesh::new()
    }
}

impl NavMesh {
    pub fn new() -> NavMesh {
        NavMesh {
            version: NAV_CURRENT_VERSION,
            sub_version: 0,
            bsp_size: 0,
            analyzed: false,
            places: Vec::new(),
            has_unnamed_areas: false,
            custom_data: Vec::new(),
            marked_area: None,
            marked_ladder: None,
            player_spawn_name: String::from("info_player_start"),
            load_report: LoadReport::default(),
            areas: Vec::new(),
            ladders: Vec::new(),
            area_ids: HashMap::new(),
            ladder_ids: HashMap::new(),
            next_area_id: 1,
            next_ladder_id: 1,
            next_hiding_spot_id: 1,
            grid: Grid::build(&[]),
            search: SearchState::new(0),
        }
    }

    pub fn from_bytes(data: &[u8]) -> Result<NavMesh, NavError> {
        io::parse(data)
    }

    pub fn load(path: impl AsRef<Path>) -> Result<NavMesh, NavError> {
        let data = std::fs::read(path)?;
        io::parse(&data)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, NavError> {
        io::write(self, self.version)
    }

    pub fn to_bytes_version(&self, version: u32) -> Result<Vec<u8>, NavError> {
        io::write(self, version)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), NavError> {
        let data = self.to_bytes()?;
        std::fs::write(path, data)?;
        Ok(())
    }

    pub(crate) fn install(&mut self, areas: Vec<NavArea>, ladders: Vec<NavLadder>) {
        self.areas = areas;
        self.ladders = ladders;
        self.rebuild_ids();
        self.next_area_id = self.areas.iter().map(|a| a.id).max().unwrap_or(0).wrapping_add(1).max(1);
        self.next_ladder_id = self.ladders.iter().map(|l| l.id).max().unwrap_or(0).wrapping_add(1).max(1);
        self.next_hiding_spot_id = self
            .areas
            .iter()
            .flat_map(|a| a.hiding_spots.iter().map(|s| s.id))
            .max()
            .unwrap_or(0)
            .wrapping_add(1)
            .max(1);
        self.search = SearchState::new(self.areas.len());
        self.rebuild_grid();
    }

    pub(crate) fn rebuild_ids(&mut self) {
        self.area_ids.clear();
        for (i, a) in self.areas.iter().enumerate() {
            self.area_ids.entry(a.id).or_insert(AreaIdx(i as u32));
        }
        self.ladder_ids.clear();
        for (i, l) in self.ladders.iter().enumerate() {
            self.ladder_ids.entry(l.id).or_insert(LadderIdx(i as u32));
        }
    }

    pub(crate) fn rebuild_grid(&mut self) {
        self.grid = Grid::build(&self.areas);
    }

    #[inline]
    pub fn area_count(&self) -> usize {
        self.areas.len()
    }

    #[inline]
    pub fn is_loaded(&self) -> bool {
        !self.areas.is_empty()
    }

    #[inline]
    pub fn areas(&self) -> &[NavArea] {
        &self.areas
    }

    pub fn area_indices(&self) -> impl Iterator<Item = AreaIdx> {
        (0..self.areas.len() as u32).map(AreaIdx)
    }

    #[inline]
    pub fn area(&self, a: AreaIdx) -> &NavArea {
        &self.areas[a.index()]
    }

    #[inline]
    pub fn try_area(&self, a: AreaIdx) -> Option<&NavArea> {
        self.areas.get(a.index())
    }

    #[inline]
    pub fn area_mut(&mut self, a: AreaIdx) -> &mut NavArea {
        &mut self.areas[a.index()]
    }

    #[inline]
    pub fn area_by_id(&self, id: u32) -> Option<AreaIdx> {
        self.area_ids.get(&id).copied()
    }

    #[inline]
    pub fn ladder_count(&self) -> usize {
        self.ladders.len()
    }

    #[inline]
    pub fn ladders(&self) -> &[NavLadder] {
        &self.ladders
    }

    #[inline]
    pub fn ladder(&self, l: LadderIdx) -> &NavLadder {
        &self.ladders[l.index()]
    }

    #[inline]
    pub fn try_ladder(&self, l: LadderIdx) -> Option<&NavLadder> {
        self.ladders.get(l.index())
    }

    #[inline]
    pub fn ladder_mut(&mut self, l: LadderIdx) -> &mut NavLadder {
        &mut self.ladders[l.index()]
    }

    #[inline]
    pub fn ladder_by_id(&self, id: u32) -> Option<LadderIdx> {
        self.ladder_ids.get(&id).copied()
    }

    pub fn place_name(&self, place: u16) -> Option<&str> {
        if place == 0 {
            return None;
        }
        self.places.get(place as usize - 1).map(|s| s.as_str())
    }

    pub fn area_place_name(&self, a: AreaIdx) -> Option<&str> {
        self.place_name(self.areas[a.index()].place)
    }

    pub fn find_place(&self, name: &str) -> Option<u16> {
        self.places.iter().position(|p| p.eq_ignore_ascii_case(name)).map(|i| (i + 1) as u16)
    }

    pub fn get_nav_area(&self, pos: Vec3, beneath_limit: f32) -> Option<AreaIdx> {
        if self.areas.is_empty() {
            return None;
        }
        let test = Vec3::new(pos.x, pos.y, pos.z + 5.0);
        let mut best = None;
        let mut use_z = -99_999_999.9f32;
        for &i in self.grid.cell_at(pos.x, pos.y) {
            let a = &self.areas[i as usize];
            if a.is_overlapping(test, 0.0) {
                let z = a.z_at(test.x, test.y);
                if z > test.z {
                    continue;
                }
                if z < pos.z - beneath_limit {
                    continue;
                }
                if z > use_z {
                    best = Some(AreaIdx(i));
                    use_z = z;
                }
            }
        }
        best
    }

    pub fn get_nearest_nav_area(
        &self,
        pos: Vec3,
        any_z: bool,
        max_dist: f32,
        check_los: bool,
        check_ground: bool,
        world: Option<&dyn NavWorld>,
    ) -> Option<AreaIdx> {
        let _ = any_z;
        if self.areas.is_empty() {
            return None;
        }
        if !check_los && !check_ground {
            if let Some(a) = self.get_nav_area(pos, 120.0) {
                return Some(a);
            }
        }
        let mut source = pos;
        match world.and_then(|w| w.ground_height(pos)) {
            Some(z) => source.z = z,
            None => {
                if check_ground && world.is_some() {
                    return None;
                }
            }
        }
        source.z += HALF_HUMAN_HEIGHT;
        let mut close = None;
        let mut close_d = max_dist * max_dist;
        let ox = self.grid.gx(pos.x) as i64;
        let oy = self.grid.gy(pos.y) as i64;
        let sx = self.grid.size_x as i64;
        let sy = self.grid.size_y as i64;
        let cap = sx.max(sy) + 1;
        let mut shift_limit = ((max_dist / GRID_CELL_SIZE).ceil() as i64).clamp(0, cap);
        let mut shift = 0i64;
        while shift <= shift_limit {
            for x in (ox - shift).max(0)..=(ox + shift).min(sx - 1) {
                for y in (oy - shift).max(0)..=(oy + shift).min(sy - 1) {
                    if x > ox - shift && x < ox + shift && y > oy - shift && y < oy + shift {
                        continue;
                    }
                    for &i in self.grid.cell(x as usize, y as usize) {
                        let a = &self.areas[i as usize];
                        if a.blocked {
                            continue;
                        }
                        let ap = a.closest_point(source);
                        let d = (ap - pos).length_sqr();
                        if d >= close_d {
                            continue;
                        }
                        if check_los {
                            if let Some(w) = world {
                                if !Self::los_to_area(w, pos, ap) {
                                    continue;
                                }
                            }
                        }
                        close_d = d;
                        close = Some(AreaIdx(i));
                        shift_limit = shift + 1;
                    }
                }
            }
            shift += 1;
        }
        close
    }

    fn los_to_area(w: &dyn NavWorld, pos: Vec3, ap: Vec3) -> bool {
        let height_delta = (ap.z - pos.z).abs();
        if height_delta > STEP_HEIGHT && !w.line_clear(ap + Vec3::new(0.0, 0.0, STEP_HEIGHT), Vec3::new(ap.x, ap.y, pos.z)) {
            return false;
        }
        w.line_clear(pos, Vec3::new(ap.x, ap.y, pos.z + STEP_HEIGHT))
    }

    fn for_cells_in(&self, lo_x: f32, lo_y: f32, hi_x: f32, hi_y: f32, mut f: impl FnMut(u32)) {
        if self.areas.is_empty() {
            return;
        }
        let (x0, x1) = (self.grid.gx(lo_x), self.grid.gx(hi_x));
        let (y0, y1) = (self.grid.gy(lo_y), self.grid.gy(hi_y));
        for y in y0..=y1 {
            for x in x0..=x1 {
                for &i in self.grid.cell(x, y) {
                    f(i);
                }
            }
        }
    }

    pub fn areas_in_radius(&self, pos: Vec3, radius: f32) -> Vec<AreaIdx> {
        let r2 = radius * radius;
        let mut out: Vec<u32> = Vec::new();
        self.for_cells_in(pos.x - radius, pos.y - radius, pos.x + radius, pos.y + radius, |i| {
            let a = &self.areas[i as usize];
            if a.closest_point(pos).distance_sqr(pos) <= r2 {
                out.push(i);
            }
        });
        out.sort_unstable();
        out.dedup();
        out.into_iter().map(AreaIdx).collect()
    }

    pub fn find_in_box(&self, c1: Vec3, c2: Vec3) -> Vec<AreaIdx> {
        let lo = Vec3::new(c1.x.min(c2.x), c1.y.min(c2.y), c1.z.min(c2.z));
        let hi = Vec3::new(c1.x.max(c2.x), c1.y.max(c2.y), c1.z.max(c2.z));
        let mut out: Vec<u32> = Vec::new();
        self.for_cells_in(lo.x, lo.y, hi.x, hi.y, |i| {
            let (alo, ahi) = self.areas[i as usize].extent();
            if alo.x <= hi.x && ahi.x >= lo.x && alo.y <= hi.y && ahi.y >= lo.y && alo.z <= hi.z && ahi.z >= lo.z {
                out.push(i);
            }
        });
        out.sort_unstable();
        out.dedup();
        out.into_iter().map(AreaIdx).collect()
    }

    pub fn area_contains_point(&self, a: AreaIdx, pos: Vec3) -> bool {
        let area = &self.areas[a.index()];
        if !area.is_overlapping(pos, 0.0) {
            return false;
        }
        let my_z = area.z_at_point(pos);
        if my_z - STEP_HEIGHT > pos.z {
            return false;
        }
        let (lo, hi) = area.extent();
        for &i in self.grid.cell_at(pos.x, pos.y) {
            if i == a.0 {
                continue;
            }
            let o = &self.areas[i as usize];
            let (olo, ohi) = o.extent();
            if !(olo.x <= hi.x && ohi.x >= lo.x && olo.y <= hi.y && ohi.y >= lo.y && olo.z <= hi.z && ohi.z >= lo.z) {
                continue;
            }
            if !o.is_overlapping(pos, 0.0) {
                continue;
            }
            let their_z = o.z_at_point(pos);
            if their_z > pos.z {
                continue;
            }
            if their_z > my_z {
                return false;
            }
        }
        true
    }

    pub fn is_connected(&self, from: AreaIdx, to: AreaIdx, dir: Option<NavDir>) -> bool {
        if from == to {
            return true;
        }
        let a = &self.areas[from.index()];
        match dir {
            Some(d) => a.is_connected_dir(to, d),
            None => {
                if a.adjacent_areas().any(|x| x == to) {
                    return true;
                }
                for l in a.ladders(LadderDir::Up) {
                    let ld = &self.ladders[l.index()];
                    if ld.top_behind == Some(to) || ld.top_forward == Some(to) || ld.top_left == Some(to) || ld.top_right == Some(to) {
                        return true;
                    }
                }
                for l in a.ladders(LadderDir::Down) {
                    if self.ladders[l.index()].bottom_area == Some(to) {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub fn is_edge(&self, a: AreaIdx, dir: NavDir) -> bool {
        for c in self.areas[a.index()].connections(dir) {
            if self.areas[c.area.index()].is_connected_dir(a, dir.opposite()) || c.area == a {
                return false;
            }
        }
        true
    }

    pub fn incoming_connections(&self, a: AreaIdx, side: Option<NavDir>) -> Vec<AreaIdx> {
        let me = &self.areas[a.index()];
        let mut out = Vec::new();
        for (i, o) in self.areas.iter().enumerate() {
            if i == a.index() {
                continue;
            }
            for d in NavDir::ALL {
                let my_side = d.opposite();
                if let Some(s) = side {
                    if s != my_side {
                        continue;
                    }
                }
                if o.is_connected_dir(a, d) && !me.is_connected_dir(AreaIdx(i as u32), my_side) {
                    out.push(AreaIdx(i as u32));
                }
            }
        }
        out
    }

    pub fn compute_portal(&self, from: AreaIdx, to: AreaIdx, dir: NavDir) -> (Vec3, f32) {
        self.areas[from.index()].compute_portal(&self.areas[to.index()], dir)
    }

    pub fn closest_point_in_portal(&self, from: AreaIdx, to: AreaIdx, dir: NavDir, from_pos: Vec3) -> Vec3 {
        let a = &self.areas[from.index()];
        let t = &self.areas[to.index()];
        let margin = GENERATION_STEP_SIZE / 2.0;
        let mut close = Vec3::ZERO;
        match dir {
            NavDir::North | NavDir::South => {
                close.y = if dir == NavDir::North { a.nw.y } else { a.se.y };
                let left = a.nw.x.max(t.nw.x);
                let right = a.se.x.min(t.se.x);
                let mut lm = if self.is_edge(to, NavDir::West) { left + margin } else { left };
                let mut rm = if self.is_edge(to, NavDir::East) { right - margin } else { right };
                if lm > rm {
                    let mid = (left + right) / 2.0;
                    lm = mid;
                    rm = mid;
                }
                close.x = if from_pos.x < lm {
                    lm
                } else if from_pos.x > rm {
                    rm
                } else {
                    from_pos.x
                };
            }
            NavDir::East | NavDir::West => {
                close.x = if dir == NavDir::West { a.nw.x } else { a.se.x };
                let top = a.nw.y.max(t.nw.y);
                let bottom = a.se.y.min(t.se.y);
                let mut tm = if self.is_edge(to, NavDir::North) { top + margin } else { top };
                let mut bm = if self.is_edge(to, NavDir::South) { bottom - margin } else { bottom };
                if tm > bm {
                    let mid = (top + bottom) / 2.0;
                    tm = mid;
                    bm = mid;
                }
                close.y = if from_pos.y < tm {
                    tm
                } else if from_pos.y > bm {
                    bm
                } else {
                    from_pos.y
                };
            }
        }
        close.z = a.z_at(close.x, close.y);
        close
    }

    pub fn compute_adjacent_connection_height_change(&self, from: AreaIdx, to: AreaIdx) -> f32 {
        let a = &self.areas[from.index()];
        let Some(dir) = NavDir::ALL.into_iter().find(|&d| a.is_connected_dir(to, d)) else {
            return f32::MAX;
        };
        let (my_edge, _) = self.compute_portal(from, to, dir);
        let (other_edge, _) = self.compute_portal(to, from, dir.opposite());
        other_edge.z - my_edge.z
    }

    pub fn visibility(&self, from: AreaIdx, to: AreaIdx) -> u8 {
        if from == to {
            return VIS_POTENTIALLY_VISIBLE | VIS_PARTIALLY_VISIBLE | VIS_COMPLETELY_VISIBLE;
        }
        let a = &self.areas[from.index()];
        let tid = self.areas[to.index()].id;
        if let Some(v) = a.find_visible(tid) {
            return v;
        }
        if a.inherit_visibility_from != 0 {
            if let Some(src) = self.area_by_id(a.inherit_visibility_from) {
                if let Some(v) = self.areas[src.index()].find_visible(tid) {
                    return v;
                }
            }
        }
        VIS_NOT_VISIBLE
    }

    pub fn is_potentially_visible(&self, from: AreaIdx, to: AreaIdx) -> bool {
        self.visibility(from, to) & VIS_POTENTIALLY_VISIBLE != 0
    }

    pub fn is_partially_visible(&self, from: AreaIdx, to: AreaIdx) -> bool {
        self.visibility(from, to) & VIS_PARTIALLY_VISIBLE != 0
    }

    pub fn is_completely_visible(&self, from: AreaIdx, to: AreaIdx) -> bool {
        self.visibility(from, to) & VIS_COMPLETELY_VISIBLE != 0
    }

    pub fn check_water_level(&mut self, mut is_water: impl FnMut(Vec3) -> bool) {
        for a in self.areas.iter_mut() {
            let probe = a.center + Vec3::new(0.0, 0.0, 1.0);
            a.underwater = is_water(probe);
        }
    }

    pub fn collect_surrounding_areas(
        &mut self,
        start: AreaIdx,
        travel_limit: f32,
        max_step_up: f32,
        max_drop_down: f32,
    ) -> Vec<AreaIdx> {
        let mut out = Vec::new();
        self.make_new_marker();
        self.clear_search_lists();
        self.add_to_open_list(start);
        self.set_total_cost(start, 0.0);
        self.set_cost_so_far(start, 0.0);
        self.set_parent(start, None, Traverse::NumTraverseTypes);
        self.mark(start);
        while let Some(area) = self.pop_open_list() {
            if travel_limit > 0.0 && self.cost_so_far(area) > travel_limit {
                continue;
            }
            if let Some(p) = self.parent(area) {
                let dz = self.compute_adjacent_connection_height_change(p, area);
                if dz > max_step_up || dz < -max_drop_down {
                    continue;
                }
            }
            out.push(area);
            self.mark(area);
            for d in 0..4 {
                let n = self.areas[area.index()].connect[d].len();
                for i in 0..n {
                    let adj = self.areas[area.index()].connect[d][i].area;
                    if self.areas[adj.index()].blocked {
                        continue;
                    }
                    if !self.is_marked(adj) {
                        self.set_total_cost(adj, 0.0);
                        self.set_parent(adj, Some(area), Traverse::NumTraverseTypes);
                        let along = self.cost_so_far(area)
                            + (self.areas[adj.index()].center - self.areas[area.index()].center).length();
                        self.set_cost_so_far(adj, along);
                        self.add_to_open_list(adj);
                    }
                }
            }
        }
        out
    }

    pub fn find(&mut self, pos: Vec3, radius: f32, step_down: f32, step_up: f32) -> Vec<AreaIdx> {
        match self.get_nearest_nav_area(pos, false, 10000.0, false, true, None) {
            Some(start) => self.collect_surrounding_areas(start, radius, step_up, step_down),
            None => Vec::new(),
        }
    }

    pub fn blocked_areas(&self) -> Vec<AreaIdx> {
        self.area_indices().filter(|&a| self.areas[a.index()].blocked).collect()
    }

    pub fn stats(&self) -> MeshStats {
        let mut s = MeshStats {
            areas: self.areas.len(),
            ladders: self.ladders.len(),
            places: self.places.len(),
            grid_size: (self.grid.size_x, self.grid.size_y),
            max_cell_occupancy: self.grid.cells.iter().map(|c| c.len()).max().unwrap_or(0),
            ..Default::default()
        };
        let mut lo = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
        let mut hi = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
        let mut attr = [0usize; 32];
        let mut uf: Vec<usize> = (0..self.areas.len()).collect();
        fn find(uf: &mut [usize], mut x: usize) -> usize {
            while uf[x] != x {
                uf[x] = uf[uf[x]];
                x = uf[x];
            }
            x
        }
        let mut has_incoming = vec![false; self.areas.len()];
        for a in &self.areas {
            for t in a.adjacent_areas() {
                has_incoming[t.index()] = true;
            }
        }
        for (i, a) in self.areas.iter().enumerate() {
            let me = AreaIdx(i as u32);
            let (alo, ahi) = a.extent();
            lo = Vec3::new(lo.x.min(alo.x), lo.y.min(alo.y), lo.z.min(alo.z));
            hi = Vec3::new(hi.x.max(ahi.x), hi.y.max(ahi.y), hi.z.max(ahi.z));
            s.total_area_xy += (a.size_x() as f64) * (a.size_y() as f64);
            if a.place != 0 {
                s.areas_with_place += 1;
            }
            if a.size_x() <= 0.0 || a.size_y() <= 0.0 {
                s.degenerate_areas += 1;
            }
            if a.is_flat() {
                s.flat_areas += 1;
            }
            for (b, c) in attr.iter_mut().enumerate() {
                if a.attributes & (1 << b) != 0 {
                    *c += 1;
                }
            }
            let mut has_link = false;
            for d in NavDir::ALL {
                let list = a.connections(d);
                for (k, c) in list.iter().enumerate() {
                    has_link = true;
                    s.connections += 1;
                    if c.area == me {
                        s.self_connections += 1;
                    }
                    if list[..k].iter().any(|p| p.area == c.area) {
                        s.duplicate_connections += 1;
                    }
                    let other = &self.areas[c.area.index()];
                    if other.is_connected_dir(me, d.opposite()) {
                        s.connections_back_opposite += 1;
                    }
                    if other.adjacent_areas().any(|x| x == me) {
                        s.connections_back_any += 1;
                    } else {
                        s.one_way_connections += 1;
                    }
                    let (ra, rb) = (find(&mut uf, i), find(&mut uf, c.area.index()));
                    if ra != rb {
                        uf[ra] = rb;
                    }
                }
            }
            s.ladder_links += a.ladder[0].len() + a.ladder[1].len();
            if !a.ladder[0].is_empty() || !a.ladder[1].is_empty() {
                has_link = true;
            }
            if !has_link && !has_incoming[i] {
                s.isolated_areas += 1;
            }
            s.hiding_spots += a.hiding_spots.len();
            s.encounter_paths += a.encounters.len();
            s.encounter_spots += a.encounters.iter().map(|e| e.spots.len()).sum::<usize>();
            s.approach_spots += a.approach.len();
            s.visible_area_refs += a.visible_areas.len();
            s.unresolved_visibility_refs += a.visible_areas.iter().filter(|b| {
                let id = b.id;
                !self.area_ids.contains_key(&id)
            }).count();
            if a.inherit_visibility_from != 0 {
                s.inherit_visibility_refs += 1;
            }
        }
        for l in &self.ladders {
            s.ladder_area_refs += l.connected_areas().iter().filter(|x| x.is_some()).count();
            let areas: Vec<usize> = l.connected_areas().iter().flatten().map(|a| a.index()).collect();
            for w in areas.windows(2) {
                let (ra, rb) = (find(&mut uf, w[0]), find(&mut uf, w[1]));
                if ra != rb {
                    uf[ra] = rb;
                }
            }
        }
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        for i in 0..self.areas.len() {
            *sizes.entry(find(&mut uf, i)).or_default() += 1;
        }
        s.components = sizes.len();
        s.largest_component = sizes.values().copied().max().unwrap_or(0);
        if !self.areas.is_empty() {
            s.bounds_min = lo;
            s.bounds_max = hi;
        }
        s.attribute_counts = attr
            .iter()
            .enumerate()
            .filter(|(_, c)| **c > 0)
            .map(|(b, c)| (1u32 << b, *c))
            .collect();
        s
    }
}
