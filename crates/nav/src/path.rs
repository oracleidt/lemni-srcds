use crate::area::{AreaIdx, LadderIdx, NavArea};
use crate::math::Vec3;
use crate::mesh::{NavMesh, NavWorld};
use crate::search::NO_PARENT;
use crate::types::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildPathResult {
    pub found: bool,
    pub closest: AreaIdx,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathSegment {
    pub area: AreaIdx,
    pub how: Traverse,
    pub pos: Vec3,
    pub ladder: Option<LadderIdx>,
    pub kind: SegmentType,
    pub forward: Vec3,
    pub length: f32,
    pub distance_from_start: f32,
    pub curvature: f32,
    pub portal_center: Vec3,
    pub portal_half_width: f32,
}

impl PathSegment {
    fn new(area: AreaIdx, how: Traverse, pos: Vec3) -> PathSegment {
        PathSegment {
            area,
            how,
            pos,
            ladder: None,
            kind: SegmentType::OnGround,
            forward: Vec3::ZERO,
            length: 0.0,
            distance_from_start: 0.0,
            curvature: 0.0,
            portal_center: Vec3::ZERO,
            portal_half_width: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub segments: Vec<PathSegment>,
    pub areas: Vec<AreaIdx>,
    pub complete: bool,
    pub start_area: AreaIdx,
    pub goal_area: Option<AreaIdx>,
    pub end_area: AreaIdx,
}

impl Path {
    pub fn length(&self) -> f32 {
        self.segments.last().map(|s| s.distance_from_start).unwrap_or(0.0)
    }

    pub fn end_position(&self) -> Option<Vec3> {
        self.segments.last().map(|s| s.pos)
    }

    pub fn position_at(&self, distance: f32) -> Option<Vec3> {
        let first = self.segments.first()?;
        if distance <= 0.0 {
            return Some(first.pos);
        }
        for w in self.segments.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if distance <= b.distance_from_start {
                let t = if a.length > 0.0 { (distance - a.distance_from_start) / a.length } else { 0.0 };
                return Some(a.pos + (b.pos - a.pos) * t.clamp(0.0, 1.0));
            }
        }
        self.end_position()
    }

    pub fn closest_position(&self, near: Vec3) -> Option<Vec3> {
        let mut best: Option<(f32, Vec3)> = None;
        for w in self.segments.windows(2) {
            let (a, b) = (w[0].pos, w[1].pos);
            let ab = b - a;
            let l2 = ab.length_sqr();
            let t = if l2 > 0.0 { ((near - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let p = a + ab * t;
            let d = p.distance_sqr(near);
            if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                best = Some((d, p));
            }
        }
        best.map(|(_, p)| p).or_else(|| self.end_position())
    }
}

#[derive(Clone, Copy)]
pub struct PathOptions<'a> {
    pub max_path_length: f32,
    pub include_goal_if_fails: bool,
    pub step_height: f32,
    pub hull_width: f32,
    pub crouch_hull_height: f32,
    pub goal_search_dist: f32,
    pub max_segments: usize,
    pub world: Option<&'a dyn NavWorld>,
}

impl Default for PathOptions<'_> {
    fn default() -> Self {
        PathOptions {
            max_path_length: 0.0,
            include_goal_if_fails: true,
            step_height: STEP_HEIGHT,
            hull_width: 26.0,
            crouch_hull_height: 32.0,
            goal_search_dist: 200.0,
            max_segments: MAX_PATH_SEGMENTS,
            world: None,
        }
    }
}

pub fn shortest_path_cost(
    mesh: &NavMesh,
    from: Option<AreaIdx>,
    to: AreaIdx,
    ladder: Option<LadderIdx>,
    length: f32,
) -> f32 {
    let Some(from) = from else {
        return 0.0;
    };
    let ta = mesh.area(to);
    let dist = if let Some(l) = ladder {
        mesh.ladder(l).length
    } else if length > 0.0 {
        length
    } else {
        (ta.center() - mesh.area(from).center()).length()
    };
    let mut cost = dist + mesh.cost_so_far(from);
    if ta.attributes & NAV_MESH_CROUCH != 0 {
        cost += 20.0 * dist;
    }
    if ta.attributes & NAV_MESH_JUMP != 0 {
        cost += 5.0 * dist;
    }
    cost
}

struct AStar {
    closest: AreaIdx,
    closest_dist: f32,
    goal_pos: Vec3,
    max_len: f32,
}

impl NavMesh {
    pub fn build_path<F>(
        &mut self,
        start: AreaIdx,
        goal: Option<AreaIdx>,
        goal_pos: Option<Vec3>,
        max_path_length: f32,
        mut cost: F,
    ) -> BuildPathResult
    where
        F: FnMut(&NavMesh, Option<AreaIdx>, AreaIdx, Option<LadderIdx>, f32) -> f32,
    {
        let s = start.index();
        self.search.parent[s] = NO_PARENT;
        self.search.parent_how[s] = Traverse::NumTraverseTypes as u8;
        if goal == Some(start) {
            return BuildPathResult { found: true, closest: start };
        }
        let has_goal_pos = goal_pos.is_some();
        let actual_goal = goal_pos
            .or_else(|| goal.map(|g| self.areas[g.index()].center))
            .unwrap_or(self.areas[s].center);
        self.clear_search_lists();
        let h = (self.areas[s].center - actual_goal).length();
        self.search.total_cost[s] = h;
        let init = cost(self, None, start, None, -1.0);
        if init < 0.0 {
            return BuildPathResult { found: false, closest: start };
        }
        self.search.cost_so_far[s] = init;
        self.search.path_length[s] = 0.0;
        self.search.push_open(s);
        let mut st = AStar { closest: start, closest_dist: h, goal_pos: actual_goal, max_len: max_path_length };
        while let Some(a) = self.search.pop_open() {
            let area = AreaIdx(a as u32);
            if self.areas[a].blocked {
                continue;
            }
            if Some(area) == goal || (goal.is_none() && has_goal_pos && self.area_contains_point(area, actual_goal)) {
                return BuildPathResult { found: true, closest: area };
            }
            for d in 0..4 {
                let n = self.areas[a].connect[d].len();
                for i in 0..n {
                    let c = self.areas[a].connect[d][i];
                    self.relax(&mut st, &mut cost, area, c.area, Traverse::from_u8(d as u8), None, c.length);
                }
            }
            let nu = self.areas[a].ladder[0].len();
            for i in 0..nu {
                let l = self.areas[a].ladder[0][i];
                let tops = {
                    let ld = &self.ladders[l.index()];
                    [ld.top_forward, ld.top_left, ld.top_right]
                };
                for t in tops.into_iter().flatten() {
                    self.relax(&mut st, &mut cost, area, t, Traverse::GoLadderUp, Some(l), -1.0);
                }
            }
            let nd = self.areas[a].ladder[1].len();
            for i in 0..nd {
                let l = self.areas[a].ladder[1][i];
                if let Some(b) = self.ladders[l.index()].bottom_area {
                    self.relax(&mut st, &mut cost, area, b, Traverse::GoLadderDown, Some(l), -1.0);
                }
            }
            self.search.mark[a] = self.search.master;
        }
        BuildPathResult { found: false, closest: st.closest }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn relax<F>(
        &mut self,
        st: &mut AStar,
        cost: &mut F,
        area: AreaIdx,
        new_area: AreaIdx,
        how: Traverse,
        ladder: Option<LadderIdx>,
        length: f32,
    ) where
        F: FnMut(&NavMesh, Option<AreaIdx>, AreaIdx, Option<LadderIdx>, f32) -> f32,
    {
        let a = area.index();
        let n = new_area.index();
        if self.search.parent[a] == new_area.0 || n == a || n >= self.areas.len() {
            return;
        }
        if self.areas[n].blocked {
            return;
        }
        let mut c = cost(self, Some(area), new_area, ladder, length);
        if c.is_nan() {
            c = 1e30;
        }
        if c < 0.0 {
            return;
        }
        let min_cost = self.search.cost_so_far[a] * 1.00001 + 0.00001;
        if c < min_cost {
            c = min_cost;
        }
        if st.max_len > 0.0 {
            let dl = (self.areas[n].center - self.areas[a].center).length();
            let nl = self.search.path_length[a] + dl;
            if nl > st.max_len {
                return;
            }
            self.search.path_length[n] = nl;
        }
        let visited = self.search.is_open(n) || self.search.is_marked(n);
        if visited && self.search.cost_so_far[n] <= c {
            return;
        }
        let rem = (self.areas[n].center - st.goal_pos).length();
        if rem < st.closest_dist {
            st.closest = new_area;
            st.closest_dist = rem;
        }
        self.search.cost_so_far[n] = c;
        self.search.total_cost[n] = c + rem;
        if self.search.is_open(n) {
            self.search.update_open(n);
        } else {
            self.search.push_open(n);
        }
        self.search.parent[n] = area.0;
        self.search.parent_how[n] = how as u8;
    }

    pub fn compute_path<F>(
        &mut self,
        start: Vec3,
        start_area: Option<AreaIdx>,
        goal: Vec3,
        opts: &PathOptions,
        cost: F,
    ) -> Option<Path>
    where
        F: FnMut(&NavMesh, Option<AreaIdx>, AreaIdx, Option<LadderIdx>, f32) -> f32,
    {
        let start_area = start_area
            .filter(|a| a.index() < self.areas.len())
            .or_else(|| self.get_nav_area(start, 120.0))
            .or_else(|| self.get_nearest_nav_area(start, false, 10000.0, false, false, opts.world))?;
        let goal_area = self.get_nearest_nav_area(goal, true, opts.goal_search_dist, true, true, opts.world);
        if Some(start_area) == goal_area {
            return self.trivial_path(start, goal, start_area, goal_area, true, opts);
        }
        let mut end = goal;
        if let Some(g) = goal_area {
            end.z = self.areas[g.index()].z_at_point(end);
        } else if let Some(z) = opts.world.and_then(|w| w.ground_height(end)) {
            end.z = z;
        }
        let res = self.build_path(start_area, goal_area, Some(goal), opts.max_path_length, cost);
        let cap = opts.max_segments.max(2);
        let mut chain = Vec::new();
        let mut cur = Some(res.closest);
        while let Some(a) = cur {
            chain.push(a);
            if a == start_area || chain.len() >= cap - 1 {
                break;
            }
            cur = self.parent(a);
        }
        if chain.len() == 1 {
            return self.trivial_path(start, goal, start_area, goal_area, res.found, opts);
        }
        chain.reverse();
        let mut segs: Vec<PathSegment> =
            chain.iter().map(|&a| PathSegment::new(a, self.parent_how(a), Vec3::ZERO)).collect();
        if res.found || opts.include_goal_if_fails {
            segs.push(PathSegment::new(res.closest, Traverse::NumTraverseTypes, end));
        }
        if !self.compute_path_details(&mut segs, start, opts) {
            return None;
        }
        post_process(&mut segs);
        Some(Path {
            segments: segs,
            areas: chain,
            complete: res.found,
            start_area,
            goal_area,
            end_area: res.closest,
        })
    }

    fn trivial_path(
        &self,
        start: Vec3,
        goal: Vec3,
        start_area: AreaIdx,
        goal_area: Option<AreaIdx>,
        complete: bool,
        opts: &PathOptions,
    ) -> Option<Path> {
        let ga = goal_area.or_else(|| self.get_nearest_nav_area(goal, false, 10000.0, false, true, opts.world))?;
        let sa = &self.areas[start_area.index()];
        let gaa = &self.areas[ga.index()];
        let mut s0 = PathSegment::new(start_area, Traverse::NumTraverseTypes, start.with_z(sa.z_at_point(start)));
        let mut s1 = PathSegment::new(ga, Traverse::NumTraverseTypes, goal.with_z(gaa.z_at_point(goal)));
        let (fwd, len) = (s1.pos - s0.pos).normalize_with_length();
        s0.forward = fwd;
        s0.length = len;
        s1.forward = fwd;
        s1.distance_from_start = len;
        let end_area = if complete { ga } else { start_area };
        Some(Path { segments: vec![s0, s1], areas: vec![start_area], complete, start_area, goal_area, end_area })
    }

    fn compute_path_details(&self, segs: &mut Vec<PathSegment>, start: Vec3, opts: &PathOptions) -> bool {
        if segs.is_empty() {
            return false;
        }
        let step = opts.step_height;
        let hull_width = opts.hull_width + 5.0;
        let half = hull_width / 2.0;
        segs[0].pos = if self.area_contains_point(segs[0].area, start) {
            start
        } else {
            self.areas[segs[0].area.index()].center
        };
        segs[0].ladder = None;
        segs[0].how = Traverse::NumTraverseTypes;
        segs[0].kind = SegmentType::OnGround;
        let mut i = 1;
        while i < segs.len() {
            let from = segs[i - 1];
            let to = segs[i];
            if let Some(dir) = to.how.dir() {
                let fa = &self.areas[from.area.index()];
                let ta = &self.areas[to.area.index()];
                let (pc, phw) = fa.compute_portal(ta, dir);
                let mut p = self.closest_point_in_portal(from.area, to.area, dir, from.pos);
                p.z = fa.z_at_point(p);
                segs[i].ladder = None;
                segs[i].portal_center = pc;
                segs[i].portal_half_width = phw;
                segs[i].pos = p;
                let from_pos = from.pos.with_z(fa.z_at_point(from.pos));
                let to_pos = p.with_z(ta.z_at_point(p));
                let normal = fa.normal(false);
                let expected_drop = -(to_pos - from_pos).dot(normal);
                if expected_drop > step {
                    let (dx, dy) = dir.vector_2d();
                    let inc = 10.0;
                    let max_push = 2.0 * hull_width;
                    let mut push = 0.0f32;
                    while push <= max_push {
                        let pos = p + Vec3::new(push * dx, push * dy, 0.0);
                        let lower = Vec3::new(pos.x, pos.y, to_pos.z);
                        let clear = match opts.world {
                            Some(w) => w.hull_clear(
                                pos,
                                lower,
                                Vec3::new(-half, -half, step),
                                Vec3::new(half, half, opts.crouch_hull_height),
                            ),
                            None => !box_overlaps_area(fa, pos, half),
                        };
                        if clear {
                            break;
                        }
                        push += inc;
                    }
                    let start_drop = Vec3::new(p.x + push * dx, p.y + push * dy, p.z);
                    let end_drop = start_drop.with_z(ta.z_at_point(start_drop));
                    segs[i].pos = start_drop;
                    segs[i].kind = SegmentType::DropDown;
                    let mut land = segs[i];
                    land.pos = end_drop;
                    land.kind = SegmentType::OnGround;
                    segs.insert(i + 1, land);
                    i += 1;
                }
            } else if to.how == Traverse::GoLadderUp {
                let fa = &self.areas[from.area.index()];
                let found = fa.ladders(LadderDir::Up).iter().copied().find(|l| {
                    let ld = &self.ladders[l.index()];
                    ld.top_forward == Some(to.area) || ld.top_left == Some(to.area) || ld.top_right == Some(to.area)
                });
                let Some(l) = found else {
                    return false;
                };
                let ld = &self.ladders[l.index()];
                segs[i].ladder = Some(l);
                segs[i].pos = ld.bottom + ld.normal() * (2.0 * HALF_HUMAN_WIDTH);
                segs[i].kind = SegmentType::LadderUp;
            } else if to.how == Traverse::GoLadderDown {
                let fa = &self.areas[from.area.index()];
                let found = fa
                    .ladders(LadderDir::Down)
                    .iter()
                    .copied()
                    .find(|l| self.ladders[l.index()].bottom_area == Some(to.area));
                let Some(l) = found else {
                    return false;
                };
                let ld = &self.ladders[l.index()];
                segs[i].ladder = Some(l);
                segs[i].pos = ld.top - ld.normal() * (2.0 * HALF_HUMAN_WIDTH);
                segs[i].kind = SegmentType::LadderDown;
            }
            i += 1;
        }
        let mut i = 1;
        while i < segs.len() {
            let from = segs[i - 1];
            let to = segs[i];
            if from.how != Traverse::NumTraverseTypes && from.how > Traverse::GoWest {
                i += 1;
                continue;
            }
            if to.how > Traverse::GoWest || to.kind != SegmentType::OnGround {
                i += 1;
                continue;
            }
            let fa = &self.areas[from.area.index()];
            let ta = &self.areas[to.area.index()];
            let close_to = ta.closest_point(from.pos);
            let close_from = fa.closest_point(close_to);
            let sep = (close_from - close_to).length_2d();
            if sep > 1.9 * GENERATION_STEP_SIZE && sep > 0.5 * (close_to.z - close_from.z).abs() {
                let landing = ta.closest_point(to.pos);
                let launch = fa.closest_point(landing);
                let fwd = (landing - launch).normalized();
                let lp = landing + fwd * half;
                segs[i].pos = lp.with_z(ta.z_at_point(lp));
                let mut ns = from;
                let sp = launch - fwd * half;
                ns.pos = sp.with_z(fa.z_at_point(sp));
                ns.kind = SegmentType::JumpOverGap;
                segs.insert(i, ns);
                i += 1;
            } else if close_to.z - close_from.z > step {
                let (dx, dy) = to.how.dir().map(|d| d.vector_2d()).unwrap_or((0.0, 0.0));
                let fwd = Vec3::new(dx, dy, 0.0);
                let lp = close_to + fwd * half;
                segs[i].pos = lp.with_z(ta.z_at_point(lp));
                let mut ns = from;
                ns.pos = close_from;
                ns.kind = SegmentType::ClimbUp;
                segs.insert(i, ns);
                i += 1;
            }
            i += 1;
        }
        true
    }
}

fn box_overlaps_area(a: &NavArea, pos: Vec3, half: f32) -> bool {
    pos.x - half < a.se.x && pos.x + half > a.nw.x && pos.y - half < a.se.y && pos.y + half > a.nw.y
}

fn post_process(segs: &mut [PathSegment]) {
    let n = segs.len();
    if n == 0 {
        return;
    }
    if n == 1 {
        segs[0].forward = Vec3::ZERO;
        segs[0].length = 0.0;
        segs[0].distance_from_start = 0.0;
        segs[0].curvature = 0.0;
        return;
    }
    let mut dist = 0.0;
    for i in 0..n - 1 {
        let (f, l) = (segs[i + 1].pos - segs[i].pos).normalize_with_length();
        segs[i].forward = f;
        segs[i].length = l;
        segs[i].distance_from_start = dist;
        dist += l;
    }
    for i in 1..n - 1 {
        if segs[i].kind != SegmentType::OnGround {
            segs[i].curvature = 0.0;
            continue;
        }
        let a = segs[i - 1].forward;
        let b = segs[i].forward;
        let la = a.length_2d();
        let lb = b.length_2d();
        let (fx, fy) = if la > 0.0 { (a.x / la, a.y / la) } else { (0.0, 0.0) };
        let (tx, ty) = if lb > 0.0 { (b.x / lb, b.y / lb) } else { (0.0, 0.0) };
        let mut c = 0.5 * (1.0 - (fx * tx + fy * ty));
        let (rx, ry) = (-fy, fx);
        if tx * rx + ty * ry < 0.0 {
            c = -c;
        }
        segs[i].curvature = c;
    }
    segs[0].curvature = 0.0;
    segs[n - 1].forward = segs[n - 2].forward;
    segs[n - 1].length = 0.0;
    segs[n - 1].distance_from_start = dist;
    segs[n - 1].curvature = 0.0;
}
