use crate::hull::*;

pub const MOVE_HEIGHT_EPSILON: f32 = 0.0625;
pub const LOCAL_STEP_SIZE: f32 = 16.0;

pub const AIMR_OK: i32 = 0;
pub const AIMR_BLOCKED_ENTITY: i32 = -1;
pub const AIMR_BLOCKED_WORLD: i32 = -2;
pub const AIMR_BLOCKED_NPC: i32 = -3;
pub const AIMR_ILLEGAL: i32 = -4;

pub const NAV_NONE: i32 = -1;
pub const NAV_GROUND: i32 = 0;
pub const NAV_JUMP: i32 = 1;
pub const NAV_FLY: i32 = 2;
pub const NAV_CLIMB: i32 = 3;

pub const AITGM_DEFAULT: u32 = 0;
pub const AITGM_IGNORE_FLOOR: u32 = 0x01;
pub const AITGM_IGNORE_INITIAL_STAND_POS: u32 = 0x02;
pub const AITGM_2D: u32 = 0x04;

pub const AIMLF_DEFAULT: u32 = 0;
pub const AIMLF_2D: u32 = 0x01;
pub const AIMLF_QUICK_REJECT: u32 = 0x08;
pub const AIMLF_IGNORE_TRANSIENTS: u32 = 0x10;

#[derive(Clone, Copy, Debug, Default)]
pub struct Trace {
    pub fraction: f32,
    pub endpos: [f32; 3],
    pub normal: [f32; 3],
    pub startsolid: bool,
    pub allsolid: bool,
    pub ent: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntKind {
    None,
    World,
    Npc,
    Player,
    Physics,
    Vehicle,
    Other,
}

pub trait AiWorld: Sync {
    fn trace(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32, ignore: &[i32]) -> Trace;
    fn ent_kind(&self, _ent: i32) -> EntKind {
        EntKind::World
    }
    fn ent_center(&self, _ent: i32) -> [f32; 3] {
        [0.0; 3]
    }
    fn ent_obb(&self, _ent: i32) -> Option<([f32; 3], [f32; 3], [f32; 3], [f32; 3])> {
        None
    }
    fn ent_transient(&self, _ent: i32) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ProbeCfg {
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
    pub step_height: f32,
    pub step_down_mult: f32,
    pub caps: u32,
    pub gravity: f32,
    pub max_jump_speed: f32,
    pub jump_rise: f32,
    pub jump_drop: f32,
    pub jump_dist: f32,
    pub efficient: bool,
    pub origin: [f32; 3],
    pub eye: [f32; 3],
    pub ground_ent: i32,
}

impl ProbeCfg {
    pub fn test_hull(hull: usize, gravity: f32) -> ProbeCfg {
        ProbeCfg {
            mins: HULLS[hull].mins,
            maxs: HULLS[hull].maxs,
            step_height: 18.0,
            step_down_mult: 1.0,
            caps: CAP_MOVE_GROUND | CAP_MOVE_JUMP | CAP_MOVE_FLY | CAP_MOVE_CLIMB,
            gravity,
            max_jump_speed: 350.0,
            jump_rise: 1024.0,
            jump_drop: 1024.0,
            jump_dist: 1024.0,
            efficient: false,
            origin: [f32::MAX; 3],
            eye: [f32::MAX; 3],
            ground_ent: -1,
        }
    }

    pub fn hull_width(&self) -> f32 {
        self.maxs[0] - self.mins[0]
    }

    pub fn hull_height(&self) -> f32 {
        self.maxs[2] - self.mins[2]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MoveTrace {
    pub status: i32,
    pub end: [f32; 3],
    pub dist_obstructed: f32,
    pub total_dist: f32,
    pub obstruction: i32,
    pub hit_normal: [f32; 3],
    pub step_up: f32,
    pub jump_vel: [f32; 3],
}

impl MoveTrace {
    pub fn blocked(&self) -> bool {
        self.status < 0
    }
    fn new(start: [f32; 3]) -> MoveTrace {
        MoveTrace { status: AIMR_OK, end: start, dist_obstructed: 0.0, total_dist: 0.0, obstruction: -1, hit_normal: [0.0; 3], step_up: 0.0, jump_vel: [0.0; 3] }
    }
}

#[inline]
pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
pub fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
pub fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline]
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
pub fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
#[inline]
pub fn len2d(a: [f32; 3]) -> f32 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}
pub fn normalize(a: [f32; 3]) -> ([f32; 3], f32) {
    let l = len(a);
    if l > 0.0 {
        (scale(a, 1.0 / l), l)
    } else {
        ([0.0; 3], 0.0)
    }
}

pub fn path_distance(nav: i32, a: [f32; 3], b: [f32; 3]) -> f32 {
    if nav == NAV_GROUND {
        len2d(sub(b, a))
    } else {
        len(sub(b, a))
    }
}

pub fn path_direction(nav: i32, a: [f32; 3], b: [f32; 3]) -> ([f32; 3], f32) {
    let mut d = sub(b, a);
    if nav == NAV_GROUND {
        d[2] = 0.0;
        let l = len2d(d);
        if l > 0.0 {
            ([d[0] / l, d[1] / l, 0.0], l)
        } else {
            ([0.0; 3], 0.0)
        }
    } else {
        normalize(d)
    }
}

pub fn blocker_result(w: &dyn AiWorld, ent: i32) -> i32 {
    match w.ent_kind(ent) {
        EntKind::Npc => AIMR_BLOCKED_NPC,
        EntKind::World | EntKind::None => AIMR_BLOCKED_WORLD,
        _ => {
            if ent == 0 {
                AIMR_BLOCKED_WORLD
            } else {
                AIMR_BLOCKED_ENTITY
            }
        }
    }
}

pub struct Probe<'a> {
    pub w: &'a dyn AiWorld,
    pub c: ProbeCfg,
    pub ignore: Vec<i32>,
    pub ignore_transients: bool,
}

const STEP_DONT_CHECK_GROUND: i32 = 0;
const STEP_ON_VALID_GROUND: i32 = 1;
const STEP_ON_INVALID_GROUND: i32 = 2;

struct StepArgs {
    start: [f32; 3],
    dir: [f32; 3],
    size: f32,
    height: f32,
    down_mult: f32,
    min_landing: f32,
    mask: i32,
    ground: i32,
}

struct StepResult {
    end: [f32; 3],
    start_solid: bool,
    normal: [f32; 3],
    blocker: i32,
}

impl<'a> Probe<'a> {
    pub fn new(w: &'a dyn AiWorld, c: ProbeCfg) -> Probe<'a> {
        Probe { w, c, ignore: Vec::new(), ignore_transients: false }
    }

    pub fn trace_hull_box(&self, s: [f32; 3], e: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> Trace {
        let t = self.w.trace(s, e, mins, maxs, mask, &self.ignore);
        if self.ignore_transients && t.ent > 0 && (t.fraction < 1.0 || t.startsolid) && self.w.ent_transient(t.ent) {
            let mut ig = self.ignore.clone();
            ig.push(t.ent);
            let mut cur = self.w.trace(s, e, mins, maxs, mask, &ig);
            let mut guard = 0;
            while guard < 8 && cur.ent > 0 && (cur.fraction < 1.0 || cur.startsolid) && self.w.ent_transient(cur.ent) {
                ig.push(cur.ent);
                cur = self.w.trace(s, e, mins, maxs, mask, &ig);
                guard += 1;
            }
            return cur;
        }
        t
    }

    pub fn trace_hull(&self, s: [f32; 3], e: [f32; 3], mask: i32) -> Trace {
        self.trace_hull_box(s, e, self.c.mins, self.c.maxs, mask)
    }

    pub fn trace_line(&self, s: [f32; 3], e: [f32; 3], mask: i32) -> Trace {
        self.trace_hull_box(s, e, [0.0; 3], [0.0; 3], mask)
    }

    fn can_stand_on(&self, ent: i32) -> bool {
        !matches!(self.w.ent_kind(ent), EntKind::Npc | EntKind::Player)
    }

    fn check_step(&self, a: &StepArgs, r: &mut StepResult) -> bool {
        let end = add(a.start, scale(a.dir, a.size));
        r.end = a.start;
        r.start_solid = false;
        r.normal = [0.0; 3];
        r.blocker = -1;
        let mut step_start = [a.start[0], a.start[1], a.start[2] + MOVE_HEIGHT_EPSILON];
        let mut step_end = [end[0], end[1], a.start[2] + MOVE_HEIGHT_EPSILON];
        let mut trace = self.trace_hull(step_start, step_end, a.mask);
        if trace.startsolid || trace.fraction < 1.0 {
            if !trace.startsolid {
                step_start = trace.endpos;
                let up = [step_start[0], step_start[1], step_start[2] + a.height];
                let st = self.trace_hull(step_start, up, a.mask);
                step_start = st.endpos;
            } else {
                step_start[2] += a.height;
            }
            step_end[2] = step_start[2];
            let st = self.trace_hull(step_start, step_end, a.mask);
            let mut reject = false;
            if st.startsolid || st.fraction <= 0.01 {
                if trace.startsolid {
                    r.start_solid = true;
                    r.blocker = trace.ent;
                    r.normal = trace.normal;
                    return false;
                }
                reject = true;
            } else {
                let land_sq = {
                    let dx = step_end[0] - step_start[0];
                    let dy = step_end[1] - step_start[1];
                    dx * dx + dy * dy
                };
                let req = a.min_landing * a.min_landing;
                if land_sq < req {
                    let with_landing = add(step_start, scale(a.dir, a.min_landing));
                    let lt = self.trace_hull(step_start, with_landing, a.mask);
                    if lt.fraction < 1.0 {
                        reject = true;
                        if lt.ent >= 0 {
                            r.blocker = lt.ent;
                        }
                    }
                } else {
                    let dx = st.endpos[0] - step_start[0];
                    let dy = st.endpos[1] - step_start[1];
                    if dx * dx + dy * dy < req {
                        reject = true;
                    }
                }
            }
            if !reject {
                trace = st;
            }
            if trace.fraction < 1.0 {
                if r.blocker < 0 {
                    r.blocker = trace.ent;
                }
                r.normal = trace.normal;
            }
            step_end = trace.endpos;
        }
        let step_start = step_end;
        let mut down_end = step_end;
        down_end[2] = a.start[2] - a.height * a.down_mult - MOVE_HEIGHT_EPSILON;
        let trace = self.trace_hull(step_start, down_end, a.mask);
        if trace.fraction == 1.0 {
            r.blocker = if self.c.ground_ent >= 0 { self.c.ground_ent } else { 0 };
            return false;
        }
        let floor = trace.ent;
        if floor != self.c.ground_ent && !self.can_stand_on(floor) {
            r.blocker = floor;
            return false;
        }
        if trace.endpos[2] - a.start[2] > a.height * 0.5 && matches!(self.w.ent_kind(floor), EntKind::Physics | EntKind::Vehicle) && trace.normal[0].abs() > 0.4 {
            r.blocker = floor;
            return false;
        }
        if a.ground != STEP_DONT_CHECK_GROUND {
            let flat = self.check_stand_position(trace.endpos, a.mask);
            if a.ground != STEP_ON_INVALID_GROUND && !flat {
                r.blocker = floor;
                return false;
            }
        }
        r.end = trace.endpos;
        r.end[2] += MOVE_HEIGHT_EPSILON;
        r.blocker < 0
    }

    pub fn check_stand_position(&self, start: [f32; 3], mask: i32) -> bool {
        if self.c.caps & CAP_SKIP_NAV_GROUND_CHECK != 0 {
            return true;
        }
        let up = [start[0], start[1], start[2] + 0.1];
        let down = [start[0], start[1], start[2] - self.c.step_height * self.c.step_down_mult];
        let hmin = self.c.mins;
        let hmax = self.c.maxs;
        let cmin = [hmin[0] * 0.75 + hmax[0] * 0.25, hmin[1] * 0.75 + hmax[1] * 0.25, hmin[2]];
        let cmax = [hmin[0] * 0.25 + hmax[0] * 0.75, hmin[1] * 0.25 + hmax[1] * 0.75, hmin[2]];
        if !self.c.efficient {
            let center = [0.0, 0.0, hmin[2]];
            let t1 = self.trace_hull_box(up, down, cmin, center, mask);
            if t1.fraction != 1.0 && self.can_stand_on(t1.ent) {
                let t2 = self.trace_hull_box(up, down, center, cmax, mask);
                if t2.fraction != 1.0 && (t1.ent == t2.ent || self.can_stand_on(t2.ent)) {
                    return true;
                }
            }
            let t1 = self.trace_hull_box(up, down, [cmin[0], 0.0, hmin[2]], [0.0, cmax[1], hmin[2]], mask);
            if t1.fraction != 1.0 && self.can_stand_on(t1.ent) {
                let t2 = self.trace_hull_box(up, down, [0.0, cmin[1], hmin[2]], [cmax[0], 0.0, hmin[2]], mask);
                if t2.fraction != 1.0 && (t1.ent == t2.ent || self.can_stand_on(t2.ent)) {
                    return true;
                }
            }
        } else {
            let t1 = self.trace_hull_box(up, down, cmin, cmax, mask);
            if t1.fraction != 1.0 && self.can_stand_on(t1.ent) {
                return true;
            }
        }
        false
    }

    pub fn floor_point(&self, start: [f32; 3], mask: i32, start_z: f32, end_z: f32) -> Option<[f32; 3]> {
        let mins = self.c.mins;
        let maxs = [self.c.maxs[0], self.c.maxs[1], mins[2]];
        let mut up = [start[0], start[1], start[2] + start_z + MOVE_HEIGHT_EPSILON];
        let down = [start[0], start[1], start[2] + end_z];
        let mut t = self.trace_hull_box(up, down, mins, maxs, mask);
        let mut in_obj = false;
        if t.startsolid {
            if t.ent > 0 && matches!(self.w.ent_kind(t.ent), EntKind::Physics | EntKind::Vehicle | EntKind::Npc) && len(sub(start, self.c.origin)) < 0.1 {
                in_obj = true;
            }
            up[2] = start[2] + MOVE_HEIGHT_EPSILON;
            t = self.trace_hull_box(up, down, mins, maxs, mask);
        }
        if t.fraction == 1.0 || t.allsolid || (in_obj && t.startsolid) {
            if in_obj {
                return Some(start);
            }
            return None;
        }
        Some(t.endpos)
    }

    pub fn iterative_floor_point(&self, start: [f32; 3], mask: i32, added: f32) -> (bool, [f32; 3]) {
        match self.floor_point(start, mask, self.c.step_height * self.c.step_down_mult + added, -(12.0 * 60.0)) {
            Some(p) => (true, p),
            None => (false, start),
        }
    }

    pub fn test_ground_move(&mut self, actual_start: [f32; 3], desired_end: [f32; 3], mask: i32, pct: f32, flags: u32, mt: &mut MoveTrace) -> bool {
        mt.dist_obstructed = 0.0;
        mt.obstruction = -1;
        mt.hit_normal = [0.0; 3];
        mt.status = AIMR_OK;
        mt.end = actual_start;
        mt.step_up = 0.0;
        let (dir, total) = path_direction(NAV_GROUND, actual_start, desired_end);
        mt.total_dist = total;
        if total == 0.0 {
            return true;
        }
        let mut pct = pct;
        let ground;
        if flags & AITGM_IGNORE_FLOOR != 0 || pct < 0.001 {
            ground = STEP_DONT_CHECK_GROUND;
            pct = 0.0;
        } else {
            if pct > 99.999 {
                pct = 100.0;
            }
            if flags & AITGM_IGNORE_INITIAL_STAND_POS != 0 || self.check_stand_position(actual_start, mask) {
                ground = STEP_ON_VALID_GROUND;
            } else {
                ground = STEP_ON_INVALID_GROUND;
            }
        }
        let mut dist_clear = 0.0f32;
        let mut args = StepArgs {
            start: actual_start,
            dir,
            size: 0.0,
            height: self.c.step_height,
            down_mult: self.c.step_down_mult,
            min_landing: self.c.hull_width() * 0.333_333_3,
            mask,
            ground,
        };
        let mut res = StepResult { end: actual_start, start_solid: false, normal: [0.0; 3], blocker: -1 };
        let dist_ignore_ground = if pct == 100.0 { total } else { total * (pct * 0.01) };
        let mut try_nav_ignore = {
            let d = sub(actual_start, self.c.origin);
            d[0] * d[0] + d[1] * d[1] < 0.1 && (actual_start[2] - self.c.origin[2]).abs() < args.height * 0.5
        };
        let base_ignore = self.ignore.len();
        loop {
            let step = LOCAL_STEP_SIZE.min(total - dist_clear);
            if step < 0.001 {
                break;
            }
            args.size = step;
            if dist_clear - dist_ignore_ground > 0.001 {
                args.ground = STEP_DONT_CHECK_GROUND;
            }
            for _ in 0..16 {
                self.check_step(&args, &mut res);
                if !try_nav_ignore || res.blocker < 0 || !res.start_solid {
                    break;
                }
                let kind = self.w.ent_kind(res.blocker);
                if kind != EntKind::Physics && kind != EntKind::Vehicle && kind != EntKind::Npc {
                    break;
                }
                if actual_start != args.start {
                    try_nav_ignore = false;
                    break;
                }
                if kind == EntKind::Physics || kind == EntKind::Vehicle {
                    let (md, _) = normalize(sub(desired_end, actual_start));
                    let center = [self.c.origin[0], self.c.origin[1], self.c.origin[2] + (self.c.mins[2] + self.c.maxs[2]) * 0.5];
                    let (od, _) = normalize(sub(self.w.ent_center(res.blocker), center));
                    if dot(md, od) >= 0.0 {
                        break;
                    }
                }
                self.ignore.push(res.blocker);
            }
            if res.blocker >= 0 {
                dist_clear += len2d(sub(res.end, args.start));
                break;
            }
            let dz = (res.end[2] - args.start[2]).max(0.0);
            mt.step_up += dz;
            dist_clear += step;
            args.start = res.end;
        }
        self.ignore.truncate(base_ignore);
        mt.end = res.end;
        if res.blocker >= 0 {
            mt.obstruction = res.blocker;
            mt.hit_normal = res.normal;
            mt.status = blocker_result(self.w, res.blocker);
            mt.dist_obstructed = total - dist_clear;
            return false;
        }
        if flags & AITGM_2D == 0 {
            let threshold = (0.5 * self.c.hull_height()).max(self.c.step_height + 0.1);
            if (mt.end[2] - desired_end[2]).abs() > threshold {
                mt.obstruction = 0;
                mt.hit_normal = [0.0; 3];
                mt.status = AIMR_BLOCKED_WORLD;
                mt.dist_obstructed = path_distance(NAV_GROUND, mt.end, desired_end);
                return false;
            }
        }
        true
    }

    fn ground_move_limit(&mut self, start: [f32; 3], end: [f32; 3], mask: i32, target: i32, tgm: u32, pct: f32, t: &mut MoveTrace) {
        t.total_dist = path_distance(NAV_GROUND, start, end);
        let (ok, actual_start) = self.iterative_floor_point(start, mask, 0.0);
        if !ok {
            t.dist_obstructed = t.total_dist;
            t.obstruction = 0;
            t.hit_normal = [0.0; 3];
            t.status = AIMR_BLOCKED_WORLD;
            t.end = start;
            return;
        }
        let desired = if tgm & AITGM_2D == 0 { self.iterative_floor_point(end, mask, 0.0).1 } else { end };
        self.test_ground_move(actual_start, desired, mask, pct, tgm, t);
        if target >= 0 && target == t.obstruction {
            t.dist_obstructed = 0.0;
            t.obstruction = -1;
            t.hit_normal = [0.0; 3];
            t.status = AIMR_OK;
        }
    }

    fn fly_move_limit(&self, start: [f32; 3], end: [f32; 3], mask: i32, target: i32, t: &mut MoveTrace) {
        let tr = self.trace_hull(start, end, mask);
        if tr.fraction < 1.0 {
            if tr.ent >= 0 {
                if target == tr.ent {
                    t.end = tr.endpos;
                    return;
                }
                t.obstruction = tr.ent;
                t.hit_normal = [0.0; 3];
                t.status = blocker_result(self.w, tr.ent);
            }
            t.dist_obstructed = path_distance(NAV_FLY, tr.endpos, end);
            t.end = tr.endpos;
            return;
        }
        t.end = end;
    }

    pub fn is_jump_legal(&self, start: [f32; 3], apex: [f32; 3], end: [f32; 3]) -> bool {
        if end[2] - start[2] > self.c.jump_rise + 0.1 {
            return false;
        }
        if start[2] - end[2] > self.c.jump_drop + 0.1 {
            return false;
        }
        if apex[2] - start[2] > self.c.jump_rise * 1.25 {
            return false;
        }
        len(sub(start, end)) <= self.c.jump_dist + 0.1
    }

    pub fn calc_jump_launch_velocity(start: [f32; 3], end: [f32; 3], gravity: f32, min_height: &mut f32, max_horz: f32) -> ([f32; 3], [f32; 3]) {
        let step = end[2] - start[2];
        let mut d = sub(end, start);
        d[2] = 0.0;
        let (dir, distance) = normalize(d);
        let min_horz_time = distance / max_horz;
        let min_horz_height = 0.5 * gravity * (min_horz_time * 0.5) * (min_horz_time * 0.5);
        *min_height = min_height.max(min_horz_height);
        *min_height = min_height.max(step);
        let t0 = ((2.0 * *min_height) / gravity).sqrt();
        let t1 = ((2.0 * (*min_height - step).abs()) / gravity).sqrt();
        let vel_horz = distance / (t0 + t1);
        let mut v = scale(dir, vel_horz);
        v[2] = (2.0 * gravity * *min_height).sqrt();
        let apex = [start[0] + dir[0] * vel_horz * t0, start[1] + dir[1] * vel_horz * t0, start[2] + *min_height];
        (v, apex)
    }

    fn jump_move_limit(&self, start: [f32; 3], end: [f32; 3], mask: i32, t: &mut MoveTrace) {
        t.jump_vel = [0.0; 3];
        let dist = path_distance(NAV_JUMP, start, end);
        if !self.is_jump_legal(start, end, end) {
            t.status = AIMR_ILLEGAL;
            t.dist_obstructed = dist;
            return;
        }
        let from = self.iterative_floor_point(start, mask, 0.0).1;
        let to = self.iterative_floor_point(end, mask, self.c.step_height * 0.5).1;
        if !self.check_stand_position(to, mask) || from == to || len2d(sub(from, to)) == 0.0 {
            t.status = AIMR_ILLEGAL;
            t.dist_obstructed = dist;
            return;
        }
        let maxh = self.c.max_jump_speed;
        let g = self.c.gravity;
        if g < 0.01 {
            t.status = AIMR_ILLEGAL;
            t.dist_obstructed = dist;
            return;
        }
        let gravity = [0.0, 0.0, g];
        let mut obstruction = -1;
        let mut status = AIMR_ILLEGAL;
        let mut dist_obs = dist;
        let mut min_success = 1024.0f32;
        let mut min_h = 0.0f32;
        let mut min_step = 1024.0f32;
        let _ = Self::calc_jump_launch_velocity(from, to, g, &mut min_h, maxh);
        let baseline = min_h;
        loop {
            let (mut v, apex) = Self::calc_jump_launch_velocity(from, to, g, &mut min_h, maxh);
            if !self.is_jump_legal(from, apex, to) {
                min_step /= 2.0;
                min_h -= min_step;
            } else {
                let jump_time = len2d(sub(from, to)) / len2d(v);
                let time_step = jump_time / 10.0;
                let mut test = from;
                let mut made = true;
                let mut ft = 0.0f32;
                while ft < jump_time - 0.01 {
                    let next = add(test, scale(sub(v, scale(gravity, 0.5 * time_step)), time_step));
                    let tr = self.trace_hull(test, next, mask);
                    if tr.startsolid || tr.fraction < 0.99 {
                        obstruction = tr.ent;
                        status = if tr.ent >= 0 { blocker_result(self.w, tr.ent) } else { AIMR_BLOCKED_WORLD };
                        dist_obs = path_distance(NAV_JUMP, test, to);
                        if tr.normal[2] < 0.0 {
                            min_step /= 2.0;
                            min_h -= min_step;
                        } else {
                            min_step /= 2.0;
                            min_h += min_step;
                        }
                        made = false;
                        break;
                    }
                    v = sub(v, scale(gravity, time_step));
                    test = next;
                    ft += time_step;
                }
                if made {
                    min_success = min_h;
                    min_step /= 2.0;
                    min_h -= min_step;
                }
            }
            if !(min_h > baseline && min_h <= 1024.0 && min_step >= 16.0) {
                break;
            }
        }
        if min_success != 1024.0 {
            let mut h = min_success;
            t.jump_vel = Self::calc_jump_launch_velocity(from, to, g, &mut h, maxh).0;
        } else {
            t.obstruction = obstruction;
            t.hit_normal = [0.0; 3];
            t.status = status;
            t.dist_obstructed = dist_obs;
        }
    }

    fn climb_move_limit(&self, start: [f32; 3], end: [f32; 3], target: i32, t: &mut MoveTrace) {
        let tr = self.trace_hull(start, end, MASK_NPCSOLID);
        if tr.fraction < 1.0 {
            if tr.ent == target && target >= 0 {
                return;
            }
            t.obstruction = tr.ent;
            t.hit_normal = [0.0; 3];
            t.status = if tr.ent >= 0 { blocker_result(self.w, tr.ent) } else { AIMR_BLOCKED_WORLD };
            let d = ((1.0 - tr.fraction) * path_distance(NAV_CLIMB, start, end)).max(0.001);
            t.dist_obstructed = d;
        }
    }

    pub fn move_limit(&mut self, nav: i32, start: [f32; 3], end: [f32; 3], mask: i32, target: i32, pct: f32, flags: u32) -> MoveTrace {
        let mut t = MoveTrace::new(start);
        t.total_dist = path_distance(nav, start, end);
        match nav {
            NAV_GROUND => {
                let mut tgm = AITGM_DEFAULT;
                if flags & AIMLF_2D != 0 {
                    tgm |= AITGM_2D;
                }
                if flags & AIMLF_IGNORE_TRANSIENTS != 0 {
                    self.ignore_transients = true;
                }
                let mut doit = true;
                if flags & AIMLF_QUICK_REJECT != 0 {
                    let tr = self.trace_line(self.c.eye, end, mask);
                    doit = tr.fraction > 0.99;
                }
                if doit {
                    self.ground_move_limit(start, end, mask, target, tgm, pct, &mut t);
                } else {
                    t.obstruction = 0;
                    t.hit_normal = [0.0; 3];
                    t.status = AIMR_BLOCKED_WORLD;
                    t.dist_obstructed = path_distance(NAV_GROUND, start, end);
                }
                self.ignore_transients = false;
            }
            NAV_FLY => self.fly_move_limit(start, end, mask, target, &mut t),
            NAV_JUMP => self.jump_move_limit(start, end, mask, &mut t),
            NAV_CLIMB => self.climb_move_limit(start, end, target, &mut t),
            _ => {
                t.status = AIMR_ILLEGAL;
                t.dist_obstructed = path_distance(nav, start, end);
            }
        }
        t
    }

    pub fn can_fit_at_position(&self, pos: [f32; 3], mask: i32) -> bool {
        let e = [pos[0], pos[1], pos[2] + 0.01];
        !self.trace_hull(pos, e, mask).startsolid
    }
}
