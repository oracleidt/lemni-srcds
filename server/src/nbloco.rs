use crate::game::{Game, EHANDLE_INVALID, TABLE_MODELPRECACHE};
use nav::{AreaIdx, NavMesh, Vec3 as V};
use sendtable::Value;
use std::collections::HashMap;
use std::sync::Mutex;

const CONTENTS_SOLID: i32 = 0x1;
const CONTENTS_MONSTER: i32 = 0x2000000;
const CONTENTS_DEBRIS: i32 = 0x4000000;
const CONTENTS_BLOCKLOS: i32 = 0x40;
const CONTENTS_MOVEABLE: i32 = 0x4000;
const CONTENTS_IGNORE_NODRAW_OPAQUE: i32 = 0x2000;
const MASK_BLOCKLOS_AND_NPCS: i32 = CONTENTS_SOLID | CONTENTS_MOVEABLE | CONTENTS_BLOCKLOS | CONTENTS_MONSTER;
const MASK_PLAYERSOLID: i32 = 0x1 | 0x2 | 0x8 | 0x4000 | 0x10000 | 0x2000000;
const FSOLID_NOT_SOLID: i32 = 0x4;
const FSOLID_TRIGGER: i32 = 0x8;

const CG_NONE: i32 = 0;
const CG_DEBRIS: i32 = 1;
const CG_DEBRIS_TRIGGER: i32 = 2;
const CG_INTERACTIVE_DEBRIS: i32 = 3;
const CG_INTERACTIVE: i32 = 4;
const CG_PLAYER: i32 = 5;
const CG_BREAKABLE_GLASS: i32 = 6;
const CG_VEHICLE: i32 = 7;
const CG_PLAYER_MOVEMENT: i32 = 8;
const CG_NPC: i32 = 9;
const CG_IN_VEHICLE: i32 = 10;
const CG_WEAPON: i32 = 11;
const CG_VEHICLE_CLIP: i32 = 12;
const CG_PROJECTILE: i32 = 13;
const CG_DOOR_BLOCKER: i32 = 14;
const CG_PASSABLE_DOOR: i32 = 15;
const CG_DISSOLVING: i32 = 16;
const CG_PUSHAWAY: i32 = 17;

const STUCK_RADIUS: f32 = 100.0;
const SLOPE_LIMIT: f32 = 0.6;
const FRICTION_FORWARD: f32 = 0.0;
const FRICTION_SIDEWAYS: f32 = 3.0;
const CROUCH_HULL_HEIGHT: f32 = 32.0;

pub const EV_LEAVE_GROUND: f64 = 1.0;
pub const EV_LAND_GROUND: f64 = 2.0;
pub const EV_CONTACT: f64 = 3.0;
pub const EV_STUCK: f64 = 4.0;
pub const EV_UNSTUCK: f64 = 5.0;
pub const EV_OTHER_CONTACT: f64 = 6.0;
pub const EV_TOUCH: f64 = 7.0;
pub const EV_CRUSH: f64 = 8.0;
pub const EV_SIGHT: f64 = 9.0;
pub const EV_LOST_SIGHT: f64 = 10.0;
pub const EV_MOVE_SUCCESS: f64 = 11.0;
pub const EV_MOVE_FAILURE: f64 = 12.0;

const SEG_ON_GROUND: i32 = 0;
const SEG_DROP_DOWN: i32 = 1;
const SEG_CLIMB_UP: i32 = 2;
const SEG_JUMP_OVER_GAP: i32 = 3;
const GO_LADDER_UP: i32 = 4;
const GO_LADDER_DOWN: i32 = 5;

fn v(a: [f32; 3]) -> V {
    V::new(a[0], a[1], a[2])
}

fn ar(p: V) -> [f32; 3] {
    [p.x, p.y, p.z]
}

fn norm(p: &mut V) -> f32 {
    let l = p.length();
    if l > 0.0 {
        *p = *p * (1.0 / l);
    }
    l
}

fn norm2d(x: &mut f32, y: &mut f32) -> f32 {
    let l = (*x * *x + *y * *y).sqrt();
    if l > 0.0 {
        *x /= l;
        *y /= l;
    }
    l
}

fn len2d(p: V) -> f32 {
    (p.x * p.x + p.y * p.y).sqrt()
}

fn approx_eq(a: V, b: V) -> bool {
    a.x == b.x && a.y == b.y && a.z == b.z
}

#[derive(Clone, Copy, Default)]
struct Timer {
    stamp: f32,
    dur: f32,
    on: bool,
}

impl Timer {
    fn start(&mut self, now: f32, d: f32) {
        self.stamp = now + d;
        self.dur = d;
        self.on = true;
    }
    fn invalidate(&mut self) {
        self.on = false;
        self.stamp = -1.0;
    }
    fn elapsed(&self, now: f32) -> bool {
        now > self.stamp
    }
    fn started(&self) -> bool {
        self.stamp > 0.0
    }
}

#[derive(Clone, Copy, Default)]
struct Interval {
    t: f32,
    on: bool,
}

impl Interval {
    fn start(&mut self, now: f32) {
        self.t = now;
        self.on = true;
    }
    fn invalidate(&mut self) {
        self.on = false;
    }
    fn elapsed(&self, now: f32) -> f32 {
        if self.on {
            now - self.t
        } else {
            99999.9
        }
    }
    fn greater(&self, now: f32, d: f32) -> bool {
        self.on && now - self.t > d
    }
}

#[derive(Clone)]
struct Sol {
    id: u32,
    lo: [f32; 3],
    hi: [f32; 3],
    origin: [f32; 3],
    brush: Option<(usize, [f32; 3], [f32; 3])>,
    player: bool,
    nextbot: bool,
    combat: bool,
    group: i32,
    contents: i32,
    owner: i32,
    physprop_movable: bool,
    propdoor: bool,
    door_class: bool,
    func_brush: bool,
    worldcenter: [f32; 3],
    eye: [f32; 3],
    alive: bool,
}

#[derive(Clone, Copy)]
enum Filt {
    Collision { group: i32, ignore: i32 },
    IgnoreActors { pass: u32, group: i32 },
    Traversable { eventually: bool },
    OnlyActors,
    Vision,
}

#[derive(Clone, Copy, Default)]
struct Hit {
    fraction: f32,
    endpos: V,
    normal: V,
    startsolid: bool,
    allsolid: bool,
    ent: i32,
}

impl Hit {
    fn did_hit(&self) -> bool {
        self.fraction < 1.0 || self.allsolid || self.startsolid
    }
    fn hit_non_world(&self) -> bool {
        self.did_hit() && self.ent > 0
    }
}

#[derive(Clone)]
struct Ladder {
    top: V,
    bottom: V,
    normal: V,
    length: f32,
    up: bool,
}

#[derive(Clone)]
struct Loco {
    accel: f32,
    decel: f32,
    desired: f32,
    step: f32,
    jump: f32,
    drop: f32,
    gravity: f32,
    yawrate: f32,
    avoid: bool,
    climb: bool,
    jumpgaps: bool,
    mask: i32,
    group: i32,
    mins: V,
    maxs: V,
    vel: V,
    acc: V,
    move_vector: V,
    ground_normal: V,
    ground: i32,
    jumping: bool,
    jumping_gap: bool,
    climbing_ledge: bool,
    full_feet: bool,
    last_valid: V,
    accum: V,
    accum_w: f32,
    recompute_posture: bool,
    actual_speed: f32,
    ladder: Option<Ladder>,
    ignore_prop: i32,
    ignore_timer: Timer,
    motion_vector: V,
    ground_motion_vector: V,
    speed: f32,
    ground_speed: f32,
    move_request: Interval,
    stuck: bool,
    stuck_timer: Interval,
    still_stuck: Timer,
    stuck_pos: V,
    last_update: f32,
    interval: f32,
    first: bool,
}

impl Loco {
    fn new(pos: V) -> Loco {
        Loco {
            accel: 400.0,
            decel: 400.0,
            desired: 0.0,
            step: 20.0,
            jump: 58.0,
            drop: 200.0,
            gravity: 1000.0,
            yawrate: 250.0,
            avoid: true,
            climb: true,
            jumpgaps: true,
            mask: 33701899,
            group: CG_PLAYER,
            mins: V::new(-13.0, -13.0, 0.0),
            maxs: V::new(13.0, 13.0, 72.0),
            vel: V::ZERO,
            acc: V::ZERO,
            move_vector: V::new(1.0, 0.0, 0.0),
            ground_normal: V::new(0.0, 0.0, 1.0),
            ground: -1,
            jumping: false,
            jumping_gap: false,
            climbing_ledge: false,
            full_feet: false,
            last_valid: pos,
            accum: V::ZERO,
            accum_w: 0.0,
            recompute_posture: false,
            actual_speed: 0.0,
            ladder: None,
            ignore_prop: -1,
            ignore_timer: Timer::default(),
            motion_vector: V::new(1.0, 0.0, 0.0),
            ground_motion_vector: V::new(1.0, 0.0, 0.0),
            speed: 0.0,
            ground_speed: 0.0,
            move_request: Interval::default(),
            stuck: false,
            stuck_timer: Interval::default(),
            still_stuck: Timer::default(),
            stuck_pos: V::ZERO,
            last_update: 0.0,
            interval: 0.033,
            first: true,
        }
    }
    fn hull_width(&self) -> f32 {
        self.maxs.x - self.mins.x
    }
    fn stand_height(&self) -> f32 {
        self.maxs.z
    }
    fn hull_mins(&self) -> V {
        let h = self.hull_width() / 2.0;
        V::new(-h, -h, 0.0)
    }
    fn hull_maxs(&self) -> V {
        let h = self.hull_width() / 2.0;
        V::new(h, h, self.stand_height())
    }
    fn is_on_ground(&self) -> bool {
        self.ground >= 0
    }
    fn attempting(&self, now: f32) -> bool {
        self.move_request.on && self.move_request.elapsed(now) < 0.25
    }
    fn climbing_or_jumping(&self) -> bool {
        self.jumping
    }
}

#[derive(Clone)]
struct Known {
    ent: u32,
    last_known_pos: V,
    became_known: f32,
    last_known: f32,
    became_visible: f32,
    last_seen: f32,
    visible_now: bool,
    ever_visible: bool,
    lkp_seen: bool,
}

#[derive(Clone)]
struct Bot {
    loco: Loco,
    eye_local: V,
    fov: f32,
    cos_half_fov: f32,
    vision_range: f32,
    known: Vec<Known>,
    last_vision: f32,
    last_area: Option<u32>,
    events: Vec<f64>,
    suppress_ground_events: bool,
}

#[derive(Clone, Copy)]
struct Seg {
    area: u32,
    how: i32,
    kind: i32,
    pos: V,
    forward: V,
    length: f32,
    dist: f32,
    curvature: f32,
    ladder: u32,
}

#[derive(Clone)]
struct PathF {
    segs: Vec<Seg>,
    goal: Option<usize>,
    avoid_timer: Timer,
    wait_timer: Timer,
    hindrance: i32,
    min_lookahead: f32,
    tolerance: f32,
    cursor_pos: f32,
    cursor_prior: usize,
    cursor_curvature: f32,
    cursor_dirty: bool,
    cursor_point: V,
    age: Interval,
}

impl PathF {
    fn new() -> PathF {
        PathF {
            segs: Vec::new(),
            goal: None,
            avoid_timer: Timer::default(),
            wait_timer: Timer::default(),
            hindrance: -1,
            min_lookahead: -1.0,
            tolerance: 25.0,
            cursor_pos: 0.0,
            cursor_prior: 0,
            cursor_curvature: 0.0,
            cursor_dirty: true,
            cursor_point: V::ZERO,
            age: Interval::default(),
        }
    }
    fn valid(&self) -> bool {
        !self.segs.is_empty()
    }
    fn invalidate(&mut self) {
        self.segs.clear();
        self.cursor_pos = 0.0;
        self.cursor_dirty = true;
        self.goal = None;
        self.avoid_timer.invalidate();
        self.wait_timer.invalidate();
        self.hindrance = -1;
    }
    fn next(&self, i: usize) -> Option<usize> {
        if i + 1 < self.segs.len() {
            Some(i + 1)
        } else {
            None
        }
    }
    fn prior(&self, i: usize) -> Option<usize> {
        if i > 0 {
            Some(i - 1)
        } else {
            None
        }
    }
    fn length(&self) -> f32 {
        self.segs.last().map(|s| s.dist).unwrap_or(0.0)
    }
    fn move_cursor_to_closest(&mut self, pos: V) {
        if !self.valid() {
            return;
        }
        let mut seg = 0usize;
        self.cursor_point = pos;
        self.cursor_prior = 0;
        let mut close = 99999999999.9f32;
        loop {
            let Some(n) = self.next(seg) else { break };
            let c = closest_on_segment(pos, self.segs[seg].pos, self.segs[n].pos);
            let r = (c - pos).length_sqr();
            if r < close {
                self.cursor_point = c;
                self.cursor_prior = seg;
                close = r;
            }
            seg = n;
        }
        let s = &self.segs[self.cursor_prior];
        let t = (self.cursor_point - s.pos).length() / s.length;
        self.cursor_pos = s.dist + t * s.length;
        self.cursor_dirty = true;
    }
    fn cursor_curvature(&mut self) -> f32 {
        if !self.valid() {
            return 0.0;
        }
        if self.cursor_dirty {
            let eps = 0.0001;
            let n = self.segs.len();
            if self.cursor_pos < eps || n < 2 {
                self.cursor_curvature = self.segs[0].curvature;
            } else if self.cursor_pos > self.length() - eps {
                self.cursor_curvature = self.segs[n - 1].curvature;
            } else {
                let radius = 100.0;
                let mut so_far = 0.0;
                let mut seg = 0usize;
                while let Some(nx) = self.next(seg) {
                    let length = self.segs[seg].length;
                    if so_far + length >= self.cursor_pos {
                        let overlap = self.cursor_pos - so_far;
                        if overlap < radius {
                            if length - overlap < radius {
                                let sc = self.segs[seg].curvature * (1.0 - overlap / radius);
                                let ec = self.segs[nx].curvature * (1.0 - (length - overlap) / radius);
                                self.cursor_curvature = (sc + ec) / 2.0;
                            } else {
                                self.cursor_curvature = self.segs[seg].curvature * (1.0 - overlap / radius);
                            }
                        } else if length - overlap < radius {
                            self.cursor_curvature = self.segs[nx].curvature * (1.0 - (length - overlap) / radius);
                        }
                        break;
                    }
                    so_far += length;
                    seg = nx;
                }
            }
            self.cursor_dirty = false;
        }
        self.cursor_curvature
    }
}

fn closest_on_segment(p: V, a: V, b: V) -> V {
    let d = b - a;
    let l2 = d.length_sqr();
    if l2 <= 0.0 {
        return a;
    }
    let t = ((p - a).dot(d) / l2).clamp(0.0, 1.0);
    a + d * t
}

#[derive(Default)]
struct All {
    bots: HashMap<u32, Bot>,
    paths: HashMap<u32, PathF>,
    sols: Vec<Sol>,
    sol_index: HashMap<u32, usize>,
    sol_tick: u64,
    sol_valid: bool,
    open_doors: HashMap<u32, bool>,
    brush_solidity: HashMap<u32, i32>,
    now: f32,
    flags: [bool; 4],
}

static ALL: Mutex<Option<All>> = Mutex::new(None);

fn geti(g: &Game, idx: usize, n: &str) -> i32 {
    match g.world.get(idx, n) {
        Some(Value::Int(x)) => *x,
        _ => 0,
    }
}

fn getv(g: &Game, idx: usize, n: &str) -> [f32; 3] {
    match g.world.get(idx, n) {
        Some(Value::Vector(x)) => *x,
        _ => [0.0; 3],
    }
}

fn handle_idx(h: i32) -> i32 {
    let h = h as i64 & EHANDLE_INVALID;
    if h == EHANDLE_INVALID {
        -1
    } else {
        (h & 0x1fff) as i32
    }
}

fn build_sols(g: &Game, a: &mut All) {
    if a.sol_valid && a.sol_tick == g.tick {
        return;
    }
    a.sols.clear();
    a.sol_index.clear();
    let nplayers = g.players.len();
    for idx in 1..g.world.high_water {
        let Some(e) = g.world.ents[idx].as_ref() else { continue };
        if e.dontsend {
            continue;
        }
        let player = idx <= nplayers;
        let sc = g.world.reg.classes[e.class].name.as_str();
        let cls = g.classnames.get(&idx).map(|s| s.as_str()).unwrap_or("");
        let origin = getv(g, idx, "m_vecOrigin");
        let mut sol = Sol {
            id: idx as u32,
            lo: [0.0; 3],
            hi: [0.0; 3],
            origin,
            brush: None,
            player,
            nextbot: sc == "CLuaNextBot" || sc == "NextBotCombatCharacter",
            combat: false,
            group: geti(g, idx, "m_CollisionGroup"),
            contents: CONTENTS_SOLID,
            owner: handle_idx(geti(g, idx, "m_hOwnerEntity")),
            physprop_movable: false,
            propdoor: cls.starts_with("prop_door"),
            door_class: cls.starts_with("prop_door") || cls.starts_with("func_door"),
            func_brush: cls == "func_brush",
            worldcenter: origin,
            eye: origin,
            alive: geti(g, idx, "m_lifeState") == 0,
        };
        let npc = !player && crate::trace::is_npc_class(sc);
        sol.combat = player || npc;
        if player {
            let Some(Some(_)) = g.players.get(idx - 1) else { continue };
            if !sol.alive {
                continue;
            }
            if matches!(geti(g, idx, "movetype"), 8 | 10) && crate::vehicle::parent_of(&g.world, idx).is_none() {
                continue;
            }
            let o = crate::vehicle::abs_origin(&g.world, idx);
            let ducked = geti(g, idx, "m_fFlags") & 2 != 0;
            let h = if ducked { 36.0 } else { 72.0 };
            sol.origin = o;
            sol.lo = [o[0] - 16.0, o[1] - 16.0, o[2]];
            sol.hi = [o[0] + 16.0, o[1] + 16.0, o[2] + h];
            sol.contents = CONTENTS_MONSTER;
            sol.group = if sol.group == 0 { CG_PLAYER } else { sol.group };
            sol.worldcenter = [o[0], o[1], o[2] + h / 2.0];
            let vo = getv(g, idx, "m_vecViewOffset");
            sol.eye = [o[0] + vo[0], o[1] + vo[1], o[2] + if vo[2] != 0.0 { vo[2] } else if ducked { 28.0 } else { 64.0 }];
            a.sol_index.insert(sol.id, a.sols.len());
            a.sols.push(sol);
            continue;
        }
        let mp = geti(g, idx, "moveparent");
        if mp != 0 && (mp as i64 & EHANDLE_INVALID) != EHANDLE_INVALID {
            continue;
        }
        if geti(g, idx, "m_nSolidType") == 0 {
            continue;
        }
        if geti(g, idx, "m_usSolidFlags") & (FSOLID_NOT_SOLID | FSOLID_TRIGGER) != 0 {
            continue;
        }
        if npc {
            sol.contents = CONTENTS_MONSTER;
        } else if sol.group == CG_DEBRIS {
            sol.contents = CONTENTS_DEBRIS | CONTENTS_SOLID;
        }
        let mi = geti(g, idx, "m_nModelIndex");
        let brush = if mi > 0 {
            g.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(mi as usize)).and_then(|e| e.string.strip_prefix('*').and_then(|n| n.parse::<usize>().ok()))
        } else {
            None
        };
        let (mn, mx) = (getv(g, idx, "m_vecMins"), getv(g, idx, "m_vecMaxs"));
        if brush.is_none() && mn == mx {
            continue;
        }
        let ang = g.get_angles(idx);
        let flat = npc || geti(g, idx, "m_nSolidType") == 2;
        let (lo, hi) = if brush.is_some() || !flat { rot_aabb(mn, mx, ang) } else { (mn, mx) };
        sol.lo = [lo[0] + origin[0], lo[1] + origin[1], lo[2] + origin[2]];
        sol.hi = [hi[0] + origin[0], hi[1] + origin[1], hi[2] + origin[2]];
        sol.brush = brush.map(|n| (n, origin, ang));
        sol.worldcenter = [(sol.lo[0] + sol.hi[0]) / 2.0, (sol.lo[1] + sol.hi[1]) / 2.0, (sol.lo[2] + sol.hi[2]) / 2.0];
        let vo = getv(g, idx, "m_vecViewOffset");
        sol.eye = [origin[0] + vo[0], origin[1] + vo[1], origin[2] + vo[2]];
        if cls.starts_with("prop_physics") && !sol.propdoor {
            sol.physprop_movable = g.phys_body(idx).zip(g.phys.as_ref()).map(|(b, p)| p.world.is_motion_enabled(b)).unwrap_or(false);
        }
        a.sol_index.insert(sol.id, a.sols.len());
        a.sols.push(sol);
    }
    for (id, b) in a.bots.iter() {
        if let Some(&k) = a.sol_index.get(id) {
            let s = &mut a.sols[k];
            s.combat = true;
            s.nextbot = true;
            s.contents = CONTENTS_MONSTER;
            let o = s.origin;
            let e = b.eye_local;
            let ang = g.get_angles(*id as usize);
            s.eye = crate::game::local_to_world(ar(e), o, ang);
        }
    }
    a.sol_tick = g.tick;
    a.sol_valid = true;
}

fn rot_aabb(mins: [f32; 3], maxs: [f32; 3], ang: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    if ang == [0.0; 3] {
        return (mins, maxs);
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for i in 0..8 {
        let c = [if i & 1 == 0 { mins[0] } else { maxs[0] }, if i & 2 == 0 { mins[1] } else { maxs[1] }, if i & 4 == 0 { mins[2] } else { maxs[2] }];
        let w = crate::game::local_to_world(c, [0.0; 3], ang);
        for k in 0..3 {
            lo[k] = lo[k].min(w[k]);
            hi[k] = hi[k].max(w[k]);
        }
    }
    (lo, hi)
}

pub fn should_collide(mut c0: i32, mut c1: i32) -> bool {
    if c0 > c1 {
        std::mem::swap(&mut c0, &mut c1);
    }
    if (c0 == CG_PLAYER || c0 == CG_PLAYER_MOVEMENT) && c1 == CG_PUSHAWAY {
        return false;
    }
    if c0 == CG_DEBRIS && c1 == CG_PUSHAWAY {
        return true;
    }
    if c0 == CG_IN_VEHICLE || c1 == CG_IN_VEHICLE {
        return false;
    }
    if c1 == CG_DOOR_BLOCKER && c0 != CG_NPC {
        return false;
    }
    if c0 == CG_PLAYER && c1 == CG_PASSABLE_DOOR {
        return false;
    }
    if c0 == CG_DEBRIS || c0 == CG_DEBRIS_TRIGGER {
        return false;
    }
    if (c0 == CG_DISSOLVING || c1 == CG_DISSOLVING) && c0 != CG_NONE {
        return false;
    }
    if c0 == CG_INTERACTIVE_DEBRIS && c1 == CG_INTERACTIVE_DEBRIS {
        return false;
    }
    if c0 == CG_INTERACTIVE_DEBRIS && (c1 == CG_PLAYER_MOVEMENT || c1 == CG_PLAYER) {
        return false;
    }
    if c0 == CG_BREAKABLE_GLASS && c1 == CG_BREAKABLE_GLASS {
        return false;
    }
    if c1 == CG_INTERACTIVE && c0 != CG_NONE {
        return false;
    }
    if c1 == CG_PROJECTILE && (c0 == CG_DEBRIS || c0 == CG_WEAPON || c0 == CG_PROJECTILE) {
        return false;
    }
    if c1 == CG_WEAPON && (c0 == CG_VEHICLE || c0 == CG_PLAYER || c0 == CG_NPC) {
        return false;
    }
    if c0 == CG_VEHICLE_CLIP || c1 == CG_VEHICLE_CLIP {
        return c0 == CG_VEHICLE;
    }
    true
}

impl All {
    fn sol(&self, id: i32) -> Option<&Sol> {
        if id <= 0 {
            return None;
        }
        self.sol_index.get(&(id as u32)).map(|&k| &self.sols[k])
    }

    fn entity_traversable(&self, s: &Sol, eventually: bool) -> bool {
        if s.door_class {
            if s.propdoor {
                return !self.open_doors.get(&s.id).copied().unwrap_or(false);
            }
            return true;
        }
        if s.func_brush {
            match self.brush_solidity.get(&s.id).copied().unwrap_or(0) {
                2 => return false,
                1 => return true,
                _ => return true,
            }
        }
        let _ = eventually;
        false
    }

    fn simple_filter(&self, s: &Sol, pass: u32, group: i32, mask: i32) -> bool {
        if s.id == pass {
            return false;
        }
        if s.owner >= 0 && s.owner as u32 == pass {
            return false;
        }
        if let Some(p) = self.sol(pass as i32) {
            if p.owner >= 0 && p.owner as u32 == s.id {
                return false;
            }
        }
        if s.group == CG_DEBRIS && mask & CONTENTS_DEBRIS == 0 {
            return false;
        }
        should_collide(group, s.group)
    }

    fn should_hit(&self, s: &Sol, me: u32, f: Filt, mask: i32) -> bool {
        match f {
            Filt::Collision { group, ignore } => {
                if ignore >= 0 && s.id == ignore as u32 {
                    return false;
                }
                if s.owner >= 0 && ignore >= 0 && s.owner == ignore {
                    return false;
                }
                if s.group == CG_DEBRIS && mask & CONTENTS_DEBRIS == 0 {
                    return false;
                }
                if !should_collide(group, s.group) {
                    return false;
                }
                s.id != me
            }
            Filt::IgnoreActors { pass, group } => {
                if !self.simple_filter(s, pass, group, mask) {
                    return false;
                }
                !s.combat
            }
            Filt::Traversable { eventually } => {
                if s.id == me {
                    return false;
                }
                if !self.simple_filter(s, me, CG_NONE, mask) {
                    return false;
                }
                !self.entity_traversable(s, eventually)
            }
            Filt::OnlyActors => {
                if !self.simple_filter(s, me, CG_NONE, mask) {
                    return false;
                }
                s.nextbot || s.player
            }
            Filt::Vision => {
                if !self.simple_filter(s, me, CG_NONE, mask) {
                    return false;
                }
                !s.combat
            }
        }
    }

    fn trace(&self, g: &Game, me: u32, start: V, end: V, mins: V, maxs: V, mask: i32, f: Filt) -> Hit {
        let s = ar(start);
        let e = ar(end);
        let mn = ar(mins);
        let mx = ar(maxs);
        let mut h = Hit { fraction: 1.0, endpos: end, normal: V::ZERO, startsolid: false, allsolid: false, ent: -1 };
        let world = !matches!(f, Filt::OnlyActors);
        if world {
            if let Some(cm) = g.collision.as_ref() {
                let r = cm.trace(s, e, mn, mx, mask);
                if r.fraction < 1.0 || r.startsolid {
                    h.fraction = r.fraction;
                    h.normal = v(r.normal);
                    h.startsolid = r.startsolid;
                    h.allsolid = r.allsolid;
                    h.ent = 0;
                }
            }
            if !h.allsolid {
                if let Some(d) = g.dispcol.as_ref() {
                    let mut dmn = mn;
                    let mut dmx = mx;
                    for k in 0..3 {
                        if dmx[k] - dmn[k] < 0.02 {
                            dmn[k] -= 0.01;
                            dmx[k] += 0.01;
                        }
                    }
                    if let Some((fr, n, _)) = d.sweep(s, e, dmn, dmx) {
                        if fr < h.fraction {
                            h.fraction = fr;
                            h.normal = v(n);
                            h.ent = 0;
                            h.startsolid = false;
                            h.allsolid = false;
                        }
                    }
                }
            }
        }
        if !h.allsolid && h.fraction > 0.0 {
            let lo = [s[0].min(e[0]) + mn[0], s[1].min(e[1]) + mn[1], s[2].min(e[2]) + mn[2]];
            let hi = [s[0].max(e[0]) + mx[0], s[1].max(e[1]) + mx[1], s[2].max(e[2]) + mx[2]];
            for sd in &self.sols {
                if (0..3).any(|k| sd.hi[k] < lo[k] || sd.lo[k] > hi[k]) {
                    continue;
                }
                if mask & sd.contents == 0 {
                    continue;
                }
                if !self.should_hit(sd, me, f, mask) {
                    continue;
                }
                let hit = match (sd.brush, g.collision.as_ref()) {
                    (Some((n, o, ang)), Some(cm)) => {
                        let r = movement::trace_rotated_brush(cm, n, o, ang, s, e, mn, mx, mask | CONTENTS_SOLID);
                        if r.fraction < 1.0 || r.startsolid {
                            Some((r.fraction, r.normal, r.startsolid))
                        } else {
                            None
                        }
                    }
                    (Some(_), None) => None,
                    (None, _) => {
                        let bmin = [sd.lo[0] - mx[0], sd.lo[1] - mx[1], sd.lo[2] - mx[2]];
                        let bmax = [sd.hi[0] - mn[0], sd.hi[1] - mn[1], sd.hi[2] - mn[2]];
                        crate::trace::ray_box(s, e, bmin, bmax)
                    }
                };
                if let Some((fr, n, ss)) = hit {
                    if fr < h.fraction || (ss && !h.startsolid) {
                        h.fraction = fr;
                        h.normal = v(n);
                        h.ent = sd.id as i32;
                        h.startsolid = ss;
                        h.allsolid = ss;
                    }
                }
            }
        }
        if h.startsolid {
            h.fraction = h.fraction.min(1.0);
        }
        h.endpos = start + (end - start) * h.fraction;
        h
    }
}

struct Ctx<'a> {
    g: &'a mut Game,
    idx: u32,
}

impl<'a> Ctx<'a> {
    fn pos(&self) -> V {
        v(getv(self.g, self.idx as usize, "m_vecOrigin"))
    }
    fn set_pos(&mut self, p: V) {
        let o = getv(self.g, self.idx as usize, "m_vecOrigin");
        if o != ar(p) {
            self.g.world.set(self.idx as usize, "m_vecOrigin", Value::Vector(ar(p)));
            self.g.phys_teleport(self.idx as usize);
        }
    }
    fn angles(&self) -> [f32; 3] {
        self.g.get_angles(self.idx as usize)
    }
    fn set_yaw(&mut self, yaw: f32) {
        let mut a = self.angles();
        a[1] = yaw;
        self.g.world.set(self.idx as usize, "m_angRotation", Value::Vector(a));
    }
}

fn vec_to_yaw(d: V) -> f32 {
    if d.y == 0.0 && d.x == 0.0 {
        return 0.0;
    }
    let mut yaw = d.y.atan2(d.x).to_degrees();
    if yaw < 0.0 {
        yaw += 360.0;
    }
    yaw
}

fn angle_normalize(mut a: f32) -> f32 {
    a %= 360.0;
    if a > 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}

fn angle_diff(dest: f32, src: f32) -> f32 {
    let mut d = (dest - src) % 360.0;
    if dest > src {
        if d >= 180.0 {
            d -= 360.0;
        }
    } else if d <= -180.0 {
        d += 360.0;
    }
    d
}

fn push_ev(b: &mut Bot, code: f64, ent: i32) {
    b.events.push(code);
    b.events.push(ent as f64);
}

fn leave_ground(b: &mut Bot) {
    let g = b.loco.ground;
    if !b.suppress_ground_events {
        push_ev(b, EV_LEAVE_GROUND, g.max(0));
    }
    b.loco.ground = -1;
}

fn land_ground(b: &mut Bot, ent: i32) {
    b.loco.ground = ent;
    b.loco.jumping = false;
    b.loco.jumping_gap = false;
    if !b.suppress_ground_events {
        push_ev(b, EV_LAND_GROUND, ent.max(0));
    }
}

fn clear_stuck(b: &mut Bot, now: f32, feet: V) {
    if b.loco.stuck {
        b.loco.stuck = false;
        push_ev(b, EV_UNSTUCK, -1);
    }
    b.loco.stuck_pos = feet;
    b.loco.stuck_timer.start(now);
}

fn stuck_monitor(b: &mut Bot, now: f32, feet: V) {
    let idle = 0.25;
    if b.loco.move_request.greater(now, idle) || !b.loco.move_request.on {
        b.loco.stuck_pos = feet;
        b.loco.stuck_timer.start(now);
        return;
    }
    let far = (feet - b.loco.stuck_pos).length_sqr() > STUCK_RADIUS * STUCK_RADIUS;
    if b.loco.stuck {
        if far {
            clear_stuck(b, now, feet);
        } else if b.loco.still_stuck.elapsed(now) {
            b.loco.still_stuck.start(now, 1.0);
            push_ev(b, EV_STUCK, -1);
        }
    } else if far {
        b.loco.stuck_pos = feet;
        b.loco.stuck_timer.start(now);
    } else {
        let min_speed = 0.1 * b.loco.desired + 0.1;
        let escape = STUCK_RADIUS / min_speed;
        if b.loco.stuck_timer.greater(now, escape) {
            b.loco.stuck = true;
            push_ev(b, EV_STUCK, -1);
        }
    }
}

fn detect_collision(a: &All, c: &mut Ctx, b: &mut Bot, recursion: &mut i32, from: V, to: V, mins: V, maxs: V) -> Option<Hit> {
    let now = a.now;
    let ignore = if b.loco.ignore_timer.elapsed(now) { -1 } else { b.loco.ignore_prop };
    let tr = a.trace(c.g, c.idx, from, to, mins, maxs, b.loco.mask, Filt::Collision { group: b.loco.group, ignore });
    if !tr.did_hit() {
        return None;
    }
    if tr.hit_non_world() {
        if let Some(o) = a.sol(tr.ent) {
            if !o.combat && a.entity_traversable(o, false) {
                if *recursion <= 0 {
                    return Some(tr);
                }
                *recursion -= 1;
                push_ev(b, EV_CRUSH, tr.ent);
                return detect_collision(a, c, b, recursion, from, to, mins, maxs);
            }
        }
    }
    push_ev(b, EV_CONTACT, tr.ent.max(0));
    match a.sol(tr.ent) {
        Some(o) if o.nextbot => push_ev(b, EV_OTHER_CONTACT, tr.ent),
        Some(_) => push_ev(b, EV_TOUCH, tr.ent),
        None => {}
    }
    Some(tr)
}

fn resolve_collision(a: &All, c: &mut Ctx, b: &mut Bot, from: V, to: V, mut recursion: i32) -> V {
    if recursion < 0 {
        return to;
    }
    let step = b.loco.step;
    let mut mins = if b.loco.full_feet { b.loco.hull_mins() } else { b.loco.hull_mins() + V::new(0.0, 0.0, step) };
    let mut maxs;
    let mut crouch_test = false;
    if !b.loco.recompute_posture {
        maxs = b.loco.hull_maxs();
        if mins.z >= maxs.z {
            mins.z = maxs.z - 2.0;
        }
    } else {
        let hs = b.loco.hull_width() / 2.0;
        maxs = V::new(hs, hs, b.loco.stand_height());
        crouch_test = true;
    }
    let mut desired = to;
    let resolved;
    let mut last = Hit { fraction: 1.0, ..Default::default() };
    loop {
        let hit = detect_collision(a, c, b, &mut recursion, from, desired, mins, maxs);
        let Some(tr) = hit else {
            resolved = desired;
            break;
        };
        last = tr;
        if !tr.startsolid && (desired - tr.endpos).length_sqr() < 1.0 {
            resolved = tr.endpos;
            break;
        }
        if crouch_test {
            crouch_test = false;
            let other_actor = a.sol(tr.ent).map(|o| o.nextbot || o.player).unwrap_or(false);
            let mut crouch = false;
            if !other_actor {
                let cmax = V::new(maxs.x, maxs.y, CROUCH_HULL_HEIGHT);
                let ct = a.trace(c.g, c.idx, from, desired, mins, cmax, b.loco.mask, Filt::Traversable { eventually: false });
                if ct.fraction >= 1.0 && !ct.startsolid {
                    crouch = true;
                }
            }
            if crouch {
                maxs.z = CROUCH_HULL_HEIGHT;
                continue;
            }
        }
        if tr.startsolid {
            if tr.ent > 0 {
                if let Some(o) = a.sol(tr.ent) {
                    if o.physprop_movable {
                        b.loco.ignore_prop = tr.ent;
                        b.loco.ignore_timer.start(a.now, 1.0);
                    }
                }
            }
            resolved = b.loco.last_valid;
            break;
        }
        recursion -= 1;
        if recursion <= 0 {
            resolved = tr.endpos;
            break;
        }
        let mut n = tr.normal;
        if n.z < 0.0 {
            n.z = 0.0;
            norm(&mut n);
        }
        let mut full = desired - from;
        let left = full * (1.0 - tr.fraction);
        if n.z < SLOPE_LIMIT && full.z > 0.0 {
            full.z = 0.0;
            n.z = 0.0;
            norm(&mut n);
        }
        let blocked = n.dot(left);
        let unconstrained = full - n * blocked;
        let remaining = from + unconstrained;
        if (remaining - tr.endpos).length_sqr() < 1.0 {
            resolved = tr.endpos;
            break;
        }
        desired = remaining;
    }
    if !last.startsolid {
        b.loco.last_valid = resolved;
    }
    if b.loco.recompute_posture {
        b.loco.recompute_posture = false;
    }
    resolved
}

fn update_position(a: &All, c: &mut Ctx, b: &mut Bot, new_pos: V, frozen: bool) {
    let cur = c.pos();
    if frozen || approx_eq(new_pos, cur) {
        return;
    }
    let safe = resolve_collision(a, c, b, cur, new_pos, 3);
    c.set_pos(safe);
}

fn did_just_jump(b: &Bot) -> bool {
    b.loco.climbing_or_jumping() && b.loco.vel.z > 0.0
}

fn update_ground_constraint(a: &All, c: &mut Ctx, b: &mut Bot) {
    if did_just_jump(b) || b.loco.ladder.is_some() {
        b.loco.full_feet = false;
        return;
    }
    let hw = b.loco.hull_width() / 2.0;
    let step = b.loco.step;
    let tol = step + 0.01;
    let p = c.pos();
    let tr = a.trace(c.g, c.idx, p + V::new(0.0, 0.0, step + 0.001), p + V::new(0.0, 0.0, -tol), V::new(-hw, -hw, 0.0), V::new(hw, hw, step), b.loco.mask, Filt::IgnoreActors { pass: c.idx, group: b.loco.group });
    if tr.startsolid {
        return;
    }
    if tr.fraction < 1.0 {
        b.loco.ground_normal = tr.normal;
        b.loco.full_feet = false;
        let nv = b.loco.ground_normal.dot(b.loco.vel);
        b.loco.vel = b.loco.vel - b.loco.ground_normal * nv;
        if tr.normal.z < SLOPE_LIMIT {
            if b.loco.vel.x * tr.normal.x + b.loco.vel.y * tr.normal.y <= 0.0 {
                push_ev(b, EV_CONTACT, tr.ent.max(0));
            }
            let na = b.loco.ground_normal.dot(b.loco.acc);
            b.loco.acc = b.loco.acc - b.loco.ground_normal * na;
            b.loco.vel.z = b.loco.vel.z.min(0.0);
            b.loco.acc.z = b.loco.acc.z.min(0.0);
            return;
        }
        if tr.ent > 0 {
            push_ev(b, EV_CONTACT, tr.ent);
        }
        c.set_pos(tr.endpos);
        if !b.loco.is_on_ground() {
            land_ground(b, tr.ent.max(0));
        }
    } else if b.loco.is_on_ground() {
        leave_ground(b);
        if !b.loco.climbing_ledge && !b.loco.jumping_gap {
            b.loco.full_feet = true;
            b.loco.acc.z -= b.loco.gravity;
        }
    }
}

fn apply_accumulated_approach(c: &mut Ctx, b: &mut Bot, dt: f32) {
    let mut raw = c.pos();
    if dt <= 0.0 {
        return;
    }
    if b.loco.accum_w > 0.0 {
        let mut d = b.loco.accum * (1.0 / b.loco.accum_w);
        let max_move = b.loco.desired * dt;
        let mut desired = norm(&mut d);
        if desired > max_move {
            desired = max_move;
        }
        raw = raw + d * desired;
        b.loco.accum = V::ZERO;
        b.loco.accum_w = 0.0;
    }
    let feet = c.pos();
    let pos = V::new(raw.x, raw.y, feet.z);
    let cur = feet;
    b.loco.move_vector = pos - cur;
    b.loco.move_vector.z = 0.0;
    let change = norm(&mut b.loco.move_vector);
    if change < 0.001 {
        return;
    }
    if did_just_jump(b) || !b.loco.is_on_ground() {
    } else {
        b.loco.climbing_ledge = false;
        let gn = b.loco.ground_normal;
        let left = V::new(-b.loco.move_vector.y, b.loco.move_vector.x, 0.0);
        b.loco.move_vector = left.cross(gn);
        norm(&mut b.loco.move_vector);
        let fwd = b.loco.vel.dot(b.loco.move_vector);
        let max_speed = b.loco.desired.min(99999999.9);
        if fwd < max_speed {
            let ratio = if fwd <= 0.0 { 0.0 } else { fwd / max_speed };
            let governor = 1.0 - ratio * ratio * ratio * ratio;
            b.loco.acc = b.loco.acc + b.loco.move_vector * (governor * b.loco.accel);
        }
    }
}

fn loco_update(a: &All, c: &mut Ctx, b: &mut Bot, frozen: bool) {
    let first = b.loco.first;
    let prev = b.suppress_ground_events;
    if first {
        b.suppress_ground_events = true;
    }
    loco_update_inner(a, c, b, frozen);
    b.suppress_ground_events = prev;
}

fn loco_update_inner(a: &All, c: &mut Ctx, b: &mut Bot, frozen: bool) {
    let now = a.now;
    if b.loco.first {
        b.loco.first = false;
        b.loco.interval = 0.033;
        b.loco.last_update = now - 0.033;
    } else {
        let iv = now - b.loco.last_update;
        if iv <= 0.0001 {
            return;
        }
        b.loco.interval = iv;
        b.loco.last_update = now;
    }
    let dt = b.loco.interval;
    let feet0 = c.pos();
    stuck_monitor(b, now, feet0);
    let vel = b.loco.vel;
    b.loco.speed = vel.length();
    b.loco.ground_speed = len2d(vel);
    if b.loco.speed > 10.0 {
        b.loco.motion_vector = vel * (1.0 / b.loco.speed);
    }
    if b.loco.ground_speed > 10.0 {
        b.loco.ground_motion_vector = V::new(vel.x / b.loco.ground_speed, vel.y / b.loco.ground_speed, 0.0);
    }
    apply_accumulated_approach(c, b, dt);
    let orig = c.pos();
    let was_on_ground = b.loco.is_on_ground();
    if !b.loco.is_on_ground() {
        b.loco.acc.z -= b.loco.gravity;
    }
    if !b.loco.climbing_or_jumping() || b.loco.vel.z <= 0.0 {
        update_ground_constraint(a, c, b);
    }
    let mut new_pos = c.pos();
    let right = V::new(b.loco.move_vector.y, -b.loco.move_vector.x, 0.0);
    if b.loco.is_on_ground() {
        if b.loco.attempting(now) {
            let fs = b.loco.vel.dot(b.loco.move_vector);
            let fwd_vel = b.loco.move_vector * fs;
            let side_vel = right * b.loco.vel.dot(right);
            let mut fr = V::ZERO;
            if fs < 0.0 {
                fr = fwd_vel * -FRICTION_FORWARD;
            }
            fr = fr + side_vel * -FRICTION_SIDEWAYS;
            b.loco.acc.x += fr.x;
            b.loco.acc.y += fr.y;
        } else {
            b.loco.acc = V::ZERO;
            b.loco.vel = V::ZERO;
        }
    }
    b.loco.vel.x += b.loco.acc.x * dt;
    b.loco.vel.y += b.loco.acc.y * dt;
    new_pos.x += b.loco.vel.x * dt;
    new_pos.y += b.loco.vel.y * dt;
    b.loco.vel.z += b.loco.acc.z * dt;
    new_pos.z += b.loco.vel.z * dt;
    update_position(a, c, b, new_pos, frozen);
    let adj = (c.pos() - orig) * (1.0 / dt);
    b.loco.vel = adj;
    let (mut gx, mut gy) = (b.loco.vel.x, b.loco.vel.y);
    b.loco.actual_speed = norm2d(&mut gx, &mut gy);
    if b.loco.is_on_ground() {
        if b.loco.actual_speed > b.loco.desired {
            b.loco.actual_speed = b.loco.desired;
            b.loco.vel.x = b.loco.actual_speed * gx;
            b.loco.vel.y = b.loco.actual_speed * gy;
        }
        if !was_on_ground {
            b.loco.vel.z = 0.0;
            b.loco.acc.z = 0.0;
        }
    } else if b.loco.vel.length() < 1.0 {
        b.loco.vel = b.loco.ground_motion_vector * b.loco.desired;
    }
    b.loco.acc = V::ZERO;
    c.g.world.set(c.idx as usize, "m_vecVelocity", Value::Vector(ar(b.loco.vel)));
}

fn face_towards(c: &mut Ctx, b: &Bot, target: V, dt: f32) {
    let ang = c.angles();
    let desired = vec_to_yaw(target - c.pos());
    let diff = angle_diff(desired, ang[1]);
    let dy = b.loco.yawrate * dt;
    let yaw = if diff < -dy {
        ang[1] - dy
    } else if diff > dy {
        ang[1] + dy
    } else {
        ang[1] + diff
    };
    c.set_yaw(yaw);
}

fn approach(b: &mut Bot, feet: V, goal: V, w: f32, now: f32) {
    b.loco.move_request.start(now);
    b.loco.accum = b.loco.accum + (goal - feet) * w;
    b.loco.accum_w += w;
    b.loco.recompute_posture = true;
}

fn jump(b: &mut Bot) {
    if !b.loco.is_on_ground() {
        return;
    }
    b.loco.vel.z = (2.0 * b.loco.gravity * b.loco.jump).sqrt();
    b.loco.jumping = true;
    b.loco.climbing_ledge = false;
    let g = b.loco.ground;
    push_ev(b, EV_LEAVE_GROUND, g.max(0));
    b.loco.ground = -1;
}

fn jump_across_gap(b: &mut Bot, feet: V, goal: V) {
    if !b.loco.is_on_ground() {
        return;
    }
    let mut to = goal - feet;
    let mut height = to.z;
    to.z = 0.0;
    let range = norm(&mut to);
    let cos45 = 0.7071f32;
    if height > 0.9 * range {
        height = 0.9 * range;
    }
    let launch = (range / cos45) / ((2.0 * (range - height)) / b.loco.gravity).sqrt();
    let mut ahead = V::new(0.0, 0.0, 1.0) + to;
    norm(&mut ahead);
    b.loco.vel = ahead * launch;
    b.loco.acc = V::ZERO;
    b.loco.jumping = true;
    b.loco.jumping_gap = true;
    b.loco.climbing_ledge = false;
    let g = b.loco.ground;
    push_ev(b, EV_LEAVE_GROUND, g.max(0));
    b.loco.ground = -1;
}

fn potentially_traversable(a: &All, g: &Game, me: u32, b: &Bot, from: V, to: V, eventually: bool) -> (bool, f32) {
    if to.z - from.z > b.loco.jump + 0.1 {
        let mut along = to - from;
        norm(&mut along);
        if along.z > SLOPE_LIMIT {
            return (false, 0.0);
        }
    }
    let ps = 0.25 * b.loco.hull_width();
    let tr = a.trace(g, me, from, to, V::new(-ps, -ps, b.loco.step), V::new(ps, ps, CROUCH_HULL_HEIGHT), b.loco.mask, Filt::Traversable { eventually });
    (tr.fraction >= 1.0 && !tr.startsolid, tr.fraction)
}

fn is_gap(a: &All, g: &Game, me: u32, b: &Bot, pos: V) -> bool {
    let tr = a.trace(g, me, pos + V::new(0.0, 0.0, b.loco.step), pos + V::new(0.0, 0.0, -b.loco.jump), V::new(-1.0, -1.0, 0.0), V::new(1.0, 1.0, 1.0), b.loco.mask, Filt::IgnoreActors { pass: me, group: CG_NONE });
    tr.fraction >= 1.0 && !tr.startsolid
}

fn has_potential_gap(a: &All, g: &Game, me: u32, b: &Bot, from: V, desired_to: V) -> bool {
    let (_, frac) = potentially_traversable(a, g, me, b, from, desired_to, false);
    let to = from + (desired_to - from) * frac;
    let mut fwd = to - from;
    let length = norm(&mut fwd);
    let step = b.loco.hull_width() / 2.0;
    let mut pos = from;
    let delta = fwd * step;
    let mut t = 0.0;
    while t < length + step {
        if is_gap(a, g, me, b, pos) {
            return true;
        }
        pos = pos + delta;
        t += step;
    }
    false
}

fn last_known_area(nav: &NavMesh, b: &Bot) -> Option<AreaIdx> {
    b.last_area.and_then(|id| nav.area_by_id(id))
}

fn area_has(nav: &NavMesh, id: u32, attr: u32) -> bool {
    nav.area_by_id(id).map(|a| nav.area(a).attributes & attr != 0).unwrap_or(false)
}

struct PathOut {
    events: Vec<(f64, i32)>,
}

fn is_at_goal(a: &All, g: &Game, me: u32, b: &Bot, p: &PathF, feet: V) -> bool {
    let Some(gi) = p.goal else { return true };
    let goal = p.segs[gi];
    let to_goal = goal.pos - feet;
    let Some(ci) = p.prior(gi) else { return true };
    let current = p.segs[ci];
    if goal.kind == SEG_DROP_DOWN {
        match p.next(gi) {
            None => return true,
            Some(li) => {
                if feet.z - p.segs[li].pos.z < b.loco.step {
                    return true;
                }
            }
        }
    } else if goal.kind == SEG_CLIMB_UP {
        match p.next(gi) {
            None => return true,
            Some(_) => {
                if feet.z > goal.pos.z + b.loco.step {
                    return true;
                }
            }
        }
    } else {
        if let Some(ni) = p.next(gi) {
            let next = p.segs[ni];
            let (dx, dy) = if current.ladder != 0 { (goal.forward.x, goal.forward.y) } else { (current.forward.x + goal.forward.x, current.forward.y + goal.forward.y) };
            if to_goal.x * dx + to_goal.y * dy < 0.0001 && to_goal.z.abs() < b.loco.stand_height() {
                if to_goal.z < b.loco.step && potentially_traversable(a, g, me, b, feet, next.pos, false).0 && !has_potential_gap(a, g, me, b, feet, next.pos) {
                    return true;
                }
            }
        }
        if len2d(to_goal) < p.tolerance {
            return true;
        }
    }
    false
}

fn ladder_info(nav: &NavMesh, id: u32) -> Option<Ladder> {
    let li = nav.ladder_by_id(id)?;
    let l = nav.ladder(li);
    Some(Ladder { top: l.top, bottom: l.bottom, normal: l.normal(), length: l.length, up: true })
}

fn ladder_update(a: &All, c: &mut Ctx, b: &mut Bot, p: &mut PathF, nav: &NavMesh) -> bool {
    if b.loco.ladder.is_some() {
        return true;
    }
    let Some(gi) = p.goal else { return false };
    let feet = c.pos();
    let movetype_ladder = geti(c.g, c.idx as usize, "movetype") == 9;
    if p.segs[gi].ladder == 0 {
        if movetype_ladder {
            let Some(ci) = p.prior(gi) else { return false };
            let mut s = Some(ci);
            while let Some(si) = s {
                let seg = p.segs[si];
                if si != ci && len2d(seg.pos - feet) > 50.0 {
                    break;
                }
                if seg.ladder != 0 && seg.how == GO_LADDER_DOWN {
                    if let Some(l) = ladder_info(nav, seg.ladder) {
                        if l.length > b.loco.jump && (seg.pos.z - feet.z).abs() < b.loco.jump {
                            p.goal = Some(si);
                            break;
                        }
                    }
                }
                s = p.next(si);
            }
        }
        if p.goal.map(|g| p.segs[g].ladder == 0).unwrap_or(true) {
            return false;
        }
    }
    let gi = p.goal.unwrap();
    let goal = p.segs[gi];
    let Some(lad) = ladder_info(nav, goal.ladder) else { return false };
    let mount_range = 25.0;
    let align_range = 50.0;
    if goal.how == GO_LADDER_UP {
        if b.loco.ladder.is_none() && feet.z > lad.top.z - b.loco.step {
            p.goal = p.next(gi);
            return false;
        }
        let (mut tx, mut ty) = (lad.bottom.x - feet.x, lad.bottom.y - feet.y);
        let range = norm2d(&mut tx, &mut ty);
        if range < align_range {
            let (nx, ny) = (lad.normal.x, lad.normal.y);
            let dot = nx * tx + ny * ty;
            if dot < -0.9 {
                approach(b, feet, lad.bottom, 1.0, a.now);
                if range < mount_range {
                    climb_ladder(a, c, b, &lad, true);
                }
            } else {
                let my_perp = V::new(-ty, tx, 0.0);
                let (px, py) = (-ny, nx);
                let mut goalp = lad.bottom;
                let mut ar_ = align_range;
                if dot < 0.0 {
                    ar_ = mount_range + (1.0 + dot) * (align_range - mount_range);
                }
                goalp.x -= ar_ * tx;
                goalp.y -= ar_ * ty;
                if tx * px + ty * py < 0.0 {
                    goalp = goalp + my_perp * 10.0;
                } else {
                    goalp = goalp - my_perp * 10.0;
                }
                approach(b, feet, goalp, 1.0, a.now);
            }
        } else {
            return false;
        }
    } else if feet.z < lad.bottom.z + b.loco.step {
        p.goal = p.next(gi);
    } else {
        let mount = lad.top + lad.normal * (0.5 * b.loco.hull_width());
        let (mut tx, mut ty) = (mount.x - feet.x, mount.y - feet.y);
        let range = norm2d(&mut tx, &mut ty);
        if range < mount_range || movetype_ladder {
            climb_ladder(a, c, b, &lad, false);
            p.goal = p.next(gi);
        } else {
            return false;
        }
    }
    true
}

fn climb_ladder(a: &All, c: &mut Ctx, b: &mut Bot, lad: &Ladder, up: bool) {
    if let Some(cur) = &b.loco.ladder {
        if approx_eq(cur.top, lad.top) && approx_eq(cur.bottom, lad.bottom) && cur.up == up {
            return;
        }
    }
    let mut l = lad.clone();
    l.up = up;
    let base = if up { lad.bottom } else { lad.top };
    let mut mount = base + lad.normal * (0.75 * b.loco.hull_width());
    mount.z = c.pos().z;
    b.loco.ladder = Some(l);
    update_position(a, c, b, mount, false);
    if !up {
        let yaw = vec_to_yaw(lad.normal * -1.0);
        c.set_yaw(yaw);
    }
}

fn avoid(a: &All, c: &mut Ctx, b: &mut Bot, p: &mut PathF, goal_pos: V, forward: V, left: V, nav: &NavMesh, allow: bool, model_scale: f32) -> V {
    let now = a.now;
    if !allow || !b.loco.avoid {
        return goal_pos;
    }
    if !p.avoid_timer.elapsed(now) {
        return goal_pos;
    }
    let interval = 0.5;
    p.avoid_timer.start(now, interval);
    if b.loco.climbing_or_jumping() || !b.loco.is_on_ground() {
        return goal_pos;
    }
    p.hindrance = find_blocker(a, c, b, p);
    if p.hindrance >= 0 {
        let r = 1.0 + (rand_unit(c.idx, now) * 1.0);
        p.wait_timer.start(now, interval * r);
        return c.pos();
    }
    if let Some(ai) = last_known_area(nav, b) {
        if nav.area(ai).attributes & nav::NAV_MESH_PRECISE != 0 {
            return goal_pos;
        }
    }
    let size = b.loco.hull_width() / 4.0;
    let offset = size + 2.0;
    let running = b.loco.actual_speed > 0.9 * b.loco.desired;
    let mut range = if running { 50.0 } else { 30.0 };
    range *= model_scale;
    let hmin = V::new(-size, -size, b.loco.step + 0.1);
    let hmax = V::new(size, size, CROUCH_HULL_HEIGHT);
    let feet = c.pos();
    let mut door: i32 = -1;
    let lfrom = feet + left * offset;
    let lto = lfrom + forward * range;
    let mut left_clear = true;
    let mut left_avoid = 0.0;
    let tr = a.trace(c.g, c.idx, lfrom, lto, hmin, hmax, b.loco.mask, Filt::Traversable { eventually: true });
    if tr.fraction < 1.0 || tr.startsolid {
        let f = if tr.startsolid { 0.0 } else { tr.fraction };
        left_avoid = (1.0 - f).clamp(0.0, 1.0);
        left_clear = false;
        if tr.hit_non_world() && a.sol(tr.ent).map(|o| o.propdoor).unwrap_or(false) {
            door = tr.ent;
        }
    }
    let rfrom = feet - left * offset;
    let rto = rfrom + forward * range;
    let mut right_clear = true;
    let mut right_avoid = 0.0;
    let tr = a.trace(c.g, c.idx, rfrom, rto, hmin, hmax, b.loco.mask, Filt::Traversable { eventually: true });
    if tr.fraction < 1.0 || tr.startsolid {
        let f = if tr.startsolid { 0.0 } else { tr.fraction };
        right_avoid = (1.0 - f).clamp(0.0, 1.0);
        right_clear = false;
        if door < 0 && tr.hit_non_world() && a.sol(tr.ent).map(|o| o.propdoor).unwrap_or(false) {
            door = tr.ent;
        }
    }
    let mut adjusted = goal_pos;
    if door >= 0 && !left_clear && !right_clear {
        let dang = c.g.get_angles(door as usize);
        let dorg = getv(c.g, door as usize, "m_vecOrigin");
        let right_v = angle_right(dang);
        let edge = v(dorg) - right_v * 100.0;
        adjusted.x = edge.x;
        adjusted.y = edge.y;
        p.avoid_timer.invalidate();
    } else if !left_clear || !right_clear {
        let result;
        if left_clear {
            result = -right_avoid;
        } else if right_clear {
            result = left_avoid;
        } else {
            if (right_avoid - left_avoid).abs() < 0.01 {
                return adjusted;
            } else if right_avoid > left_avoid {
                result = -right_avoid;
            } else {
                result = left_avoid;
            }
        }
        let mut dir = forward * 0.5 - left * result;
        norm(&mut dir);
        adjusted = feet + dir * 100.0;
        p.avoid_timer.invalidate();
    }
    adjusted
}

fn angle_right(ang: [f32; 3]) -> V {
    let (sp, cp) = movement::sincos_deg(ang[0]);
    let (sy, cy) = movement::sincos_deg(ang[1]);
    let (sr, cr) = movement::sincos_deg_roll(ang[2]);
    V::new(-1.0 * sr * sp * cy + -1.0 * cr * -sy, -1.0 * sr * sp * sy + -1.0 * cr * cy, -1.0 * sr * cp)
}

fn rand_unit(seed: u32, now: f32) -> f32 {
    let mut x = seed.wrapping_mul(2654435761) ^ now.to_bits();
    x ^= x >> 13;
    x = x.wrapping_mul(0x5bd1e995);
    x ^= x >> 15;
    (x & 0xffffff) as f32 / 16777216.0
}

fn find_blocker(a: &All, c: &mut Ctx, b: &Bot, p: &mut PathF) -> i32 {
    let _ = (a, c, b, p);
    -1
}

fn climbing(a: &All, c: &mut Ctx, b: &mut Bot, p: &mut PathF, forward: V, nav: &NavMesh, allow: bool) -> bool {
    if !b.loco.climb || !allow {
        return false;
    }
    let mut climb_dir = forward;
    climb_dir.z = 0.0;
    norm(&mut climb_dir);
    let hull_width = b.loco.hull_width();
    let ledge_look = hull_width - 1.0;
    if b.loco.climbing_or_jumping() || b.loco.ladder.is_some() || !b.loco.is_on_ground() {
        return false;
    }
    let Some(gi) = p.goal else { return false };
    let goal = p.segs[gi];
    let feet0 = c.pos();
    let mut climb_up_delta = -1.0f32;
    let climb_up_tol = CROUCH_HULL_HEIGHT;
    if goal.kind == SEG_CLIMB_UP {
        if let Some(ai) = p.next(gi) {
            let after = p.segs[ai];
            if let Some(area) = nav.area_by_id(after.area) {
                let near = nav.area(area).closest_point(feet0);
                climb_dir = near - feet0;
                climb_up_delta = climb_dir.z;
                climb_dir.z = 0.0;
                norm(&mut climb_dir);
            }
        }
    }
    let my_area = b.last_area;
    if area_has(nav, goal.area, nav::NAV_MESH_STAIRS) || my_area.map(|m| area_has(nav, m, nav::NAV_MESH_STAIRS)).unwrap_or(false) {
        return false;
    }
    if p.prior(gi).is_none() {
        return false;
    }
    let mut to_goal = goal.pos - feet0;
    norm(&mut to_goal);
    if to_goal.z < SLOPE_LIMIT && !b.loco.stuck && goal.kind != SEG_CLIMB_UP && potentially_traversable(a, c.g, c.idx, b, feet0, feet0 + to_goal * (2.0 * ledge_look), false).0 {
        return false;
    }
    let mut planned_imminent = false;
    let current = p.prior(gi).unwrap();
    let mut s = Some(current);
    while let Some(si) = s {
        let seg = p.segs[si];
        if si != current && len2d(seg.pos - feet0) > 150.0 {
            break;
        }
        if seg.kind == SEG_CLIMB_UP {
            planned_imminent = true;
            break;
        }
        s = p.next(si);
    }
    let mask = b.loco.mask;
    let half = hull_width / 2.0;
    let min_hull_h = CROUCH_HULL_HEIGHT;
    let min_ledge_h = b.loco.step + 0.1;
    let skip_min = V::new(-half, -half, min_ledge_h);
    let skip_max = V::new(half, half, min_hull_h + 0.1);
    let mut feet = feet0;
    let mut ceiling = feet + V::new(0.0, 0.0, b.loco.jump);
    let tr = a.trace(c.g, c.idx, feet, ceiling, skip_min, skip_max, mask, Filt::Traversable { eventually: false });
    let mut ceil_frac = tr.fraction;
    if ceil_frac < 1.0 || tr.startsolid {
        let back = hull_width * 0.25;
        let bfeet = feet - climb_dir * back;
        let bceil = bfeet + V::new(0.0, 0.0, b.loco.jump);
        let bt = a.trace(c.g, c.idx, bfeet, bceil, skip_min, skip_max, mask, Filt::Traversable { eventually: false });
        if !bt.startsolid && bt.fraction > ceil_frac {
            ceil_frac = bt.fraction;
            feet = bfeet;
            ceiling = bceil;
        }
    }
    let _ = ceiling;
    let max_ledge = ceil_frac * b.loco.jump;
    if max_ledge <= b.loco.step {
        return false;
    }
    let climb_max = V::new(half, half, max_ledge);
    let tr = a.trace(c.g, c.idx, feet, feet + climb_dir * ledge_look, skip_min, climb_max, mask, Filt::Traversable { eventually: false });
    let found_potential = tr.did_hit() && !tr.startsolid;
    if !found_potential {
        return false;
    }
    let obstacle = tr.ent;
    let front_wall_depth = ledge_look * tr.fraction;
    let mut min_ledge_depth = hull_width / 2.0;
    if goal.kind == SEG_CLIMB_UP {
        if let Some(ai) = p.next(gi) {
            if let Some(area) = nav.area_by_id(p.segs[ai].area) {
                let ar_ = nav.area(area);
                let mut dv = climb_dir * min_ledge_depth;
                dv.z = 0.0;
                if dv.x.abs() > ar_.size_x() {
                    dv.x = if dv.x > 0.0 { ar_.size_x() } else { -ar_.size_x() };
                }
                if dv.y.abs() > ar_.size_y() {
                    dv.y = if dv.y > 0.0 { ar_.size_y() } else { -ar_.size_y() };
                }
                let depth = norm(&mut dv);
                min_ledge_depth = min_ledge_depth.min(depth);
            }
        }
    }
    let mut ledge_h = min_ledge_h;
    let inc = 0.5 * b.loco.step;
    let mut found_wall = false;
    let mut found_ledge = false;
    let mut top_look = ledge_look;
    let cmin = V::new(-half, -half, 0.0);
    let cmax = V::new(half, half, min_hull_h);
    let mut ledge_pos = feet;
    let mut last_iter = false;
    loop {
        let st = feet + V::new(0.0, 0.0, ledge_h);
        let tr = a.trace(c.g, c.idx, st, st + climb_dir * top_look, cmin, cmax, mask, Filt::Traversable { eventually: false });
        let depth = top_look * tr.fraction;
        if !tr.startsolid {
            if found_wall {
                if depth - front_wall_depth > min_ledge_depth {
                    let mut usable = true;
                    ledge_pos = tr.endpos;
                    let tr2 = a.trace(c.g, c.idx, ledge_pos, ledge_pos + V::new(0.0, 0.0, -inc), cmin, cmax, mask, Filt::Traversable { eventually: false });
                    ledge_pos = tr2.endpos;
                    if tr2.allsolid || !tr2.did_hit() || tr2.normal.z < 0.7 {
                        usable = false;
                    } else if climb_up_delta > 0.0 && tr2.did_hit() && tr2.ent == 0 {
                        let plh = tr2.endpos.z - feet.z;
                        if (plh - climb_up_delta).abs() > climb_up_tol {
                            usable = false;
                        }
                    }
                    if usable {
                        let valid_ledge = ledge_pos;
                        let edge_tol = 4.0;
                        let max_back = hull_width;
                        let mut so_far = edge_tol;
                        let mut test = ledge_pos;
                        while so_far < max_back {
                            test = test - climb_dir * edge_tol;
                            so_far += edge_tol;
                            let t3 = a.trace(c.g, c.idx, test, test + V::new(0.0, 0.0, -inc), cmin, cmax, mask, Filt::Traversable { eventually: false });
                            if t3.did_hit() && t3.normal.z >= 0.7 {
                                ledge_pos = t3.endpos;
                            } else {
                                break;
                            }
                        }
                        ledge_pos = ledge_pos + climb_dir * half;
                        let t4 = a.trace(c.g, c.idx, valid_ledge, ledge_pos, cmin, cmax, mask, Filt::Traversable { eventually: false });
                        ledge_pos = t4.endpos;
                        let t5 = a.trace(c.g, c.idx, ledge_pos + V::new(0.0, 0.0, 18.0), ledge_pos, cmin, cmax, mask, Filt::Traversable { eventually: false });
                        if !t5.startsolid {
                            ledge_pos = t5.endpos;
                        }
                        found_ledge = true;
                        break;
                    }
                }
            } else if tr.did_hit() {
                found_wall = true;
                let min_depth = depth + min_ledge_depth + 0.1;
                if top_look < min_depth {
                    top_look = min_depth;
                }
            } else if ledge_h > CROUCH_HULL_HEIGHT && !planned_imminent {
                break;
            }
        }
        ledge_h += inc;
        if ledge_h >= max_ledge {
            if last_iter {
                break;
            }
            last_iter = true;
            ledge_h = max_ledge;
        }
    }
    let _ = (ledge_pos, obstacle);
    if found_ledge {
        return false;
    }
    false
}

fn jump_over_gaps(a: &All, c: &mut Ctx, b: &mut Bot, p: &mut PathF, goal_range: f32, allow: bool) -> bool {
    if !b.loco.jumpgaps || !allow {
        return false;
    }
    if b.loco.climbing_or_jumping() || b.loco.ladder.is_some() || !b.loco.is_on_ground() {
        return false;
    }
    let Some(gi) = p.goal else { return false };
    let hull_width = b.loco.hull_width();
    let Some(ci) = p.prior(gi) else { return false };
    let min_range = 2.0 * hull_width;
    let mut gap = None;
    if p.segs[ci].kind == SEG_JUMP_OVER_GAP {
        gap = Some(ci);
    } else {
        let mut search = goal_range;
        let mut s = Some(gi);
        while let Some(si) = s {
            if search > min_range {
                break;
            }
            if p.segs[si].kind == SEG_JUMP_OVER_GAP {
                gap = Some(si);
                break;
            }
            search += p.segs[si].length;
            s = p.next(si);
        }
    }
    if let Some(gp) = gap {
        let half = hull_width / 2.0;
        let feet = c.pos();
        let fwd = p.segs[gp].forward;
        if is_gap(a, c.g, c.idx, b, feet + fwd * half) {
            if let Some(li) = p.next(gp) {
                let landing = p.segs[li].pos;
                jump_across_gap(b, feet, landing);
                p.goal = Some(li);
                return true;
            }
        }
    }
    false
}

fn check_progress(a: &All, c: &mut Ctx, b: &mut Bot, p: &mut PathF, out: &mut PathOut) -> bool {
    let feet = c.pos();
    let mut skip: Option<usize> = None;
    if p.min_lookahead > 0.0 {
        let mut sk = p.goal;
        while let Some(si) = sk {
            if p.segs[si].kind != SEG_ON_GROUND || !b.loco.is_on_ground() {
                break;
            }
            if (p.segs[si].pos - feet).length() < p.min_lookahead {
                let Some(ni) = p.next(si) else { break };
                if p.segs[ni].kind != SEG_ON_GROUND {
                    break;
                }
                if p.segs[ni].pos.z > feet.z + b.loco.step {
                    break;
                }
                if potentially_traversable(a, c.g, c.idx, b, feet, p.segs[ni].pos, false).0 && !has_potential_gap(a, c.g, c.idx, b, feet, p.segs[ni].pos) {
                    sk = Some(ni);
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        skip = if sk == p.goal { None } else { sk };
    }
    if is_at_goal(a, c.g, c.idx, b, p, feet) {
        let next = skip.or_else(|| p.goal.and_then(|g| p.next(g)));
        match next {
            None => {
                if b.loco.is_on_ground() {
                    out.events.push((EV_MOVE_SUCCESS, -1));
                    b.loco.vel = V::ZERO;
                    b.loco.acc = V::ZERO;
                    if p.age.elapsed(a.now) > 0.0 {
                        p.invalidate();
                    }
                    return false;
                }
            }
            Some(n) => p.goal = Some(n),
        }
    }
    true
}

fn move_failure(a: &All, b: &mut Bot, p: &mut PathF, out: &mut PathOut, reason: i32) {
    out.events.push((EV_MOVE_FAILURE, reason));
    b.loco.vel = V::ZERO;
    b.loco.acc = V::ZERO;
    if p.age.elapsed(a.now) > 0.0 {
        p.invalidate();
    }
}

fn path_update(a: &All, c: &mut Ctx, b: &mut Bot, p: &mut PathF, nav: &NavMesh, flags: [bool; 4], model_scale: f32) -> PathOut {
    let mut out = PathOut { events: Vec::new() };
    let now = a.now;
    if !p.valid() || p.goal.is_none() {
        return out;
    }
    if !p.wait_timer.elapsed(now) {
        return out;
    }
    if ladder_update(a, c, b, p, nav) {
        return out;
    }
    if p.goal.is_none() {
        return out;
    }
    let gi = p.goal.unwrap();
    if p.segs[gi].kind != SEG_JUMP_OVER_GAP && b.loco.is_on_ground() {
        let feet = c.pos();
        p.move_cursor_to_closest(feet);
        let _ = p.cursor_curvature();
    }
    if !check_progress(a, c, b, p, &mut out) {
        return out;
    }
    let Some(gi) = p.goal else { return out };
    let feet = c.pos();
    let mut forward = p.segs[gi].pos - feet;
    if p.segs[gi].kind == SEG_CLIMB_UP {
        if let Some(ni) = p.next(gi) {
            forward = p.segs[ni].pos - feet;
        }
    }
    forward.z = 0.0;
    let goal_range = norm(&mut forward);
    let mut left = V::new(-forward.y, forward.x, 0.0);
    if left.x == 0.0 && left.y == 0.0 && left.z == 0.0 {
        move_failure(a, b, p, &mut out, 1);
        return out;
    }
    let normal = b.loco.ground_normal;
    forward = left.cross(normal);
    left = normal.cross(forward);
    let _ = left;
    if !climbing(a, c, b, p, forward, nav, flags[1]) {
        if !p.valid() {
            return out;
        }
        jump_over_gaps(a, c, b, p, goal_range, flags[2]);
    }
    if !p.valid() {
        return out;
    }
    let Some(gi) = p.goal else { return out };
    let feet = c.pos();
    let on_stairs = b.last_area.map(|m| area_has(nav, m, nav::NAV_MESH_STAIRS)).unwrap_or(false);
    let too_high = b.loco.jump;
    let goal = p.segs[gi];
    if goal.ladder == 0 && !b.loco.climbing_or_jumping() && !on_stairs && goal.pos.z > feet.z + too_high {
        let close = 25.0;
        let to = V::new(feet.x - goal.pos.x, feet.y - goal.pos.y, 0.0);
        if b.loco.stuck || len2d(to) < close {
            let next = p.next(gi);
            let fail = b.loco.stuck
                || next.is_none()
                || next.map(|n| p.segs[n].pos.z - feet.z > b.loco.jump).unwrap_or(true)
                || next.map(|n| !potentially_traversable(a, c.g, c.idx, b, feet, p.segs[n].pos, false).0).unwrap_or(true);
            if fail {
                move_failure(a, b, p, &mut out, 2);
                clear_stuck(b, now, feet);
                return out;
            }
        }
    }
    let mut goal_pos = goal.pos;
    let mut fwd2 = goal_pos - feet;
    fwd2.z = 0.0;
    let range_to_goal = norm(&mut fwd2);
    let left2 = V::new(-fwd2.y, fwd2.x, 0.0);
    if range_to_goal > 50.0 || goal.kind != SEG_CLIMB_UP {
        goal_pos = avoid(a, c, b, p, goal_pos, fwd2, left2, nav, flags[0], model_scale);
    }
    let dt = b.loco.interval;
    if b.loco.is_on_ground() {
        face_towards(c, b, goal_pos, dt);
    }
    let feet = c.pos();
    approach(b, feet, goal_pos, 1.0, now);
    out
}

fn update_last_area(c: &Ctx, b: &mut Bot, nav: &NavMesh) -> Option<(u32, u32)> {
    let p = c.pos();
    let a = nav.get_nav_area(p, 120.0)?;
    let id = nav.area(a).id();
    if b.last_area != Some(id) {
        let old = b.last_area.unwrap_or(0);
        b.last_area = Some(id);
        return Some((old, id));
    }
    None
}

fn eye_of(c: &Ctx, b: &Bot) -> V {
    let o = getv(c.g, c.idx as usize, "m_vecOrigin");
    v(crate::game::local_to_world(ar(b.eye_local), o, c.angles()))
}

fn view_vector(c: &Ctx) -> V {
    let a = c.angles();
    let (sp, cp) = movement::sincos_deg(a[0]);
    let (sy, cy) = movement::sincos_deg(a[1]);
    V::new(cp * cy, cp * sy, -sp)
}

fn in_fov(eye: V, view: V, pos: V, cos_half: f32) -> bool {
    let d = pos - eye;
    let l = d.length();
    if l <= 0.0 {
        return true;
    }
    view.dot(d) > cos_half * l
}

fn area_of_sol(a: &All, nav: &NavMesh, s: &Sol) -> Option<AreaIdx> {
    if let Some(b) = a.bots.get(&s.id) {
        return last_known_area(nav, b);
    }
    nav.get_nav_area(v(s.origin), 120.0)
}

fn able_to_see(a: &All, c: &Ctx, b: &Bot, s: &Sol, use_fov: bool, nav: &NavMesh) -> bool {
    let me = c.pos();
    if (v(s.origin) - me).length_sqr() > b.vision_range * b.vision_range {
        return false;
    }
    let eye = eye_of(c, b);
    if use_fov {
        let view = view_vector(c);
        if !in_fov(eye, view, v(s.worldcenter), b.cos_half_fov) && !in_fov(eye, view, v(s.eye), b.cos_half_fov) {
            return false;
        }
    }
    if s.combat {
        if let (Some(ma), Some(sa)) = (last_known_area(nav, b), area_of_sol(a, nav, s)) {
            if !nav.is_potentially_visible(ma, sa) {
                return false;
            }
        }
    }
    let mask = MASK_BLOCKLOS_AND_NPCS | CONTENTS_IGNORE_NODRAW_OPAQUE;
    let f = Filt::IgnoreActors { pass: s.id, group: CG_NONE };
    let mut tr = a.trace(c.g, c.idx, eye, v(s.worldcenter), V::ZERO, V::ZERO, mask, f);
    if tr.did_hit() {
        tr = a.trace(c.g, c.idx, eye, v(s.eye), V::ZERO, V::ZERO, mask, f);
        if tr.did_hit() {
            tr = a.trace(c.g, c.idx, eye, v(s.origin), V::ZERO, V::ZERO, mask, f);
        }
    }
    tr.fraction >= 1.0 && !tr.startsolid
}

fn able_to_see_pos(a: &All, c: &Ctx, b: &Bot, pos: V, use_fov: bool) -> bool {
    let me = c.pos();
    if (pos - me).length_sqr() > b.vision_range * b.vision_range {
        return false;
    }
    let eye = eye_of(c, b);
    if use_fov && !in_fov(eye, view_vector(c), pos, b.cos_half_fov) {
        return false;
    }
    let tr = a.trace(c.g, c.idx, eye, pos, V::ZERO, V::ZERO, MASK_BLOCKLOS_AND_NPCS | CONTENTS_IGNORE_NODRAW_OPAQUE, Filt::Vision);
    tr.fraction >= 1.0 && !tr.startsolid
}

fn vision_update(a: &All, c: &Ctx, b: &mut Bot, nav: &NavMesh, blind: bool) {
    let now = a.now;
    if blind {
        b.known.clear();
        b.last_vision = now;
        return;
    }
    let mut visible: Vec<u32> = Vec::new();
    for s in &a.sols {
        if !(s.player || s.nextbot) {
            continue;
        }
        if s.id == c.idx || !s.alive {
            continue;
        }
        if able_to_see(a, c, b, s, true, nav) {
            visible.push(s.id);
        }
    }
    let mut i = 0;
    while i < b.known.len() {
        let id = b.known[i].ent;
        let alive = a.sol(id as i32).map(|s| s.alive).unwrap_or(false);
        let obsolete = !alive || now - b.known[i].last_known > 10.0;
        if obsolete {
            b.known.remove(i);
            continue;
        }
        if visible.contains(&id) {
            if let Some(s) = a.sol(id as i32) {
                b.known[i].last_known_pos = v(s.origin);
            }
            b.known[i].last_known = now;
            b.known[i].lkp_seen = true;
            if !b.known[i].visible_now {
                b.known[i].became_visible = now;
            }
            b.known[i].visible_now = true;
            b.known[i].ever_visible = true;
            b.known[i].last_seen = now;
            let bv = b.known[i].became_visible;
            if now - bv >= 0.0 && b.last_vision - bv < 0.0 {
                b.events.push(EV_SIGHT);
                b.events.push(id as f64);
            }
        } else {
            if b.known[i].visible_now {
                b.known[i].visible_now = false;
                b.events.push(EV_LOST_SIGHT);
                b.events.push(id as f64);
            }
            if !b.known[i].lkp_seen {
                let lkp = b.known[i].last_known_pos;
                if able_to_see_pos(a, c, b, lkp, true) {
                    b.known[i].lkp_seen = true;
                }
            }
        }
        i += 1;
    }
    for id in visible {
        if b.known.iter().any(|k| k.ent == id) {
            continue;
        }
        let pos = a.sol(id as i32).map(|s| v(s.origin)).unwrap_or(V::ZERO);
        b.known.push(Known { ent: id, last_known_pos: pos, became_known: now, last_known: now, became_visible: now, last_seen: now, visible_now: true, ever_visible: true, lkp_seen: true });
    }
    b.last_vision = now;
}

fn state_vec(c: &Ctx, b: &mut Bot, now: f32) -> Vec<f64> {
    let p = c.pos();
    let l = &b.loco;
    let mut out = vec![
        p.x as f64,
        p.y as f64,
        p.z as f64,
        l.vel.x as f64,
        l.vel.y as f64,
        l.vel.z as f64,
        if l.is_on_ground() { 1.0 } else { 0.0 },
        l.ground as f64,
        l.ground_normal.x as f64,
        l.ground_normal.y as f64,
        l.ground_normal.z as f64,
        l.ground_motion_vector.x as f64,
        l.ground_motion_vector.y as f64,
        l.ground_motion_vector.z as f64,
        if l.stuck { 1.0 } else { 0.0 },
        if l.attempting(now) { 1.0 } else { 0.0 },
        if l.climbing_or_jumping() { 1.0 } else { 0.0 },
        if l.ladder.is_some() { 1.0 } else { 0.0 },
        l.desired as f64,
        l.acc.x as f64,
        l.acc.y as f64,
        l.acc.z as f64,
    ];
    out.push((b.events.len() / 2) as f64);
    out.append(&mut b.events);
    out
}

pub const OP_INIT: i32 = 1;
pub const OP_SET: i32 = 2;
pub const OP_UPDATE: i32 = 3;
pub const OP_APPROACH: i32 = 4;
pub const OP_FACE: i32 = 5;
pub const OP_JUMP: i32 = 6;
pub const OP_JUMPGAP: i32 = 7;
pub const OP_SETVEL: i32 = 8;
pub const OP_CLEARSTUCK: i32 = 9;
pub const OP_PATH_SET: i32 = 10;
pub const OP_PATH_UPDATE: i32 = 11;
pub const OP_PATH_INVALIDATE: i32 = 12;
pub const OP_PATH_FREE: i32 = 13;
pub const OP_PATH_GOAL: i32 = 14;
pub const OP_PATH_PARAM: i32 = 15;
pub const OP_REMOVE: i32 = 16;
pub const OP_VISION: i32 = 17;
pub const OP_SEE: i32 = 18;
pub const OP_SEE_POS: i32 = 19;
pub const OP_TRAVERSABLE: i32 = 20;
pub const OP_DOORS: i32 = 21;
pub const OP_STATE: i32 = 22;
pub const OP_KNOWN: i32 = 23;
pub const OP_TICK: i32 = 24;
pub const OP_LASTAREA: i32 = 25;
pub const OP_GAP: i32 = 26;

pub fn dispatch(g: &mut Game, idx: u32, inp: &[f64]) -> Vec<f64> {
    let f = |i: usize| inp.get(i).copied().unwrap_or(0.0) as f32;
    let op = inp.first().copied().unwrap_or(0.0) as i32;
    let mut guard = ALL.lock().unwrap_or_else(|e| e.into_inner());
    let a = guard.get_or_insert_with(All::default);
    if op == OP_TICK {
        a.now = f(1);
        a.sol_valid = false;
        a.flags = [f(2) > 0.5, f(3) > 0.5, f(4) > 0.5, f(5) > 0.5];
        a.bots.retain(|id, _| g.world.ents.get(*id as usize).map(|e| e.is_some()).unwrap_or(false));
        return Vec::new();
    }
    if op == OP_DOORS {
        a.open_doors.clear();
        a.brush_solidity.clear();
        let mut k = 1;
        while k + 2 < inp.len() {
            let id = inp[k] as u32;
            let kind = inp[k + 1] as i32;
            let val = inp.get(k + 2).copied().unwrap_or(0.0) as i32;
            if kind == 0 {
                a.open_doors.insert(id, val != 0);
            } else {
                a.brush_solidity.insert(id, val);
            }
            k += 3;
        }
        a.sol_valid = false;
        return Vec::new();
    }
    if op == OP_PATH_SET {
        let pid = f(1) as u32;
        let p = a.paths.entry(pid).or_insert_with(PathF::new);
        p.invalidate();
        let data = &inp[2..];
        for k in (0..data.len()).step_by(18) {
            if k + 12 >= data.len() {
                break;
            }
            let d = |j: usize| data[k + j] as f32;
            p.segs.push(Seg {
                area: data[k] as u32,
                how: data[k + 1] as i32,
                kind: data[k + 2] as i32,
                pos: V::new(d(3), d(4), d(5)),
                forward: V::new(d(6), d(7), d(8)),
                length: d(9),
                dist: d(10),
                curvature: d(11),
                ladder: data[k + 12] as u32,
            });
        }
        let now = a.now;
        p.age.start(now);
        p.goal = if p.segs.is_empty() { None } else { Some(0) };
        return vec![p.segs.len() as f64];
    }
    if op == OP_PATH_INVALIDATE {
        if let Some(p) = a.paths.get_mut(&(f(1) as u32)) {
            p.invalidate();
        }
        return Vec::new();
    }
    if op == OP_PATH_FREE {
        a.paths.remove(&(f(1) as u32));
        return Vec::new();
    }
    if op == OP_PATH_GOAL {
        let r = a.paths.get(&(f(1) as u32)).and_then(|p| if p.valid() { p.goal } else { None });
        return vec![r.map(|g| g as f64 + 1.0).unwrap_or(0.0), a.paths.get(&(f(1) as u32)).map(|p| p.hindrance as f64).unwrap_or(-1.0)];
    }
    if op == OP_PATH_PARAM {
        let p = a.paths.entry(f(1) as u32).or_insert_with(PathF::new);
        match f(2) as i32 {
            0 => p.min_lookahead = f(3),
            1 => p.tolerance = f(3),
            2 => p.age.start(a.now),
            _ => {}
        }
        return Vec::new();
    }
    if g.world.ents.get(idx as usize).map(|e| e.is_none()).unwrap_or(true) {
        return Vec::new();
    }
    if op == OP_INIT {
        let mut c = Ctx { g, idx };
        let pos = c.pos();
        let mut b = Bot {
            loco: Loco::new(pos),
            eye_local: V::new(f(7), f(8), f(9)),
            fov: 90.0,
            cos_half_fov: (0.5f32 * 90.0).to_radians().cos(),
            vision_range: 20000.0,
            known: Vec::new(),
            last_vision: 0.0,
            last_area: None,
            events: Vec::new(),
            suppress_ground_events: false,
        };
        b.loco.mins = V::new(f(1), f(2), f(3));
        b.loco.maxs = V::new(f(4), f(5), f(6));
        let hw = b.loco.hull_width() / 2.0;
        build_sols(c.g, a);
        let tr = a.trace(c.g, idx, pos + V::new(0.0, 0.0, 1.0), pos - V::new(0.0, 0.0, 256.0), V::new(-hw, -hw, 0.0), V::new(hw, hw, b.loco.maxs.z.max(1.0)), b.loco.mask, Filt::IgnoreActors { pass: idx, group: b.loco.group });
        if !tr.startsolid && tr.fraction < 1.0 {
            c.set_pos(tr.endpos);
            b.loco.ground = tr.ent.max(0);
            b.loco.ground_normal = tr.normal;
            b.loco.last_valid = tr.endpos;
            push_ev(&mut b, EV_CONTACT, tr.ent.max(0));
        }
        let now = a.now;
        let out = state_vec(&c, &mut b, now);
        a.bots.insert(idx, b);
        a.sol_valid = false;
        return out;
    }
    if op == OP_REMOVE {
        a.bots.remove(&idx);
        return Vec::new();
    }
    let Some(mut b) = a.bots.remove(&idx) else { return Vec::new() };
    let now = a.now;
    let navarc = g.nav.clone();
    let mut out;
    {
        let mut c = Ctx { g, idx };
        match op {
            OP_SET => {
                let val = f(2);
                match f(1) as i32 {
                    0 => b.loco.accel = val,
                    1 => b.loco.decel = val,
                    2 => b.loco.desired = val,
                    3 => b.loco.step = val,
                    4 => b.loco.jump = val,
                    5 => b.loco.drop = val,
                    6 => b.loco.gravity = val,
                    7 => b.loco.yawrate = val,
                    8 => b.loco.avoid = val > 0.5,
                    9 => b.loco.climb = val > 0.5,
                    10 => b.loco.jumpgaps = val > 0.5,
                    11 => b.loco.mask = inp.get(2).copied().unwrap_or(0.0) as i64 as i32,
                    12 => b.loco.group = val as i32,
                    13 => {
                        b.loco.mins = V::new(f(2), f(3), f(4));
                        b.loco.maxs = V::new(f(5), f(6), f(7));
                    }
                    14 => b.eye_local = V::new(f(2), f(3), f(4)),
                    15 => {
                        b.fov = val;
                        b.cos_half_fov = (0.5 * val).to_radians().cos();
                    }
                    16 => b.vision_range = val,
                    17 => {
                        b.loco.vel = V::new(f(2), f(3), f(4));
                        if f(4) > 1.0 && b.loco.is_on_ground() {
                            leave_ground(&mut b);
                        }
                    }
                    18 => b.suppress_ground_events = val > 0.5,
                    _ => {}
                }
                out = state_vec(&c, &mut b, now);
            }
            OP_UPDATE => {
                build_sols(c.g, a);
                let frozen = f(1) > 0.5;
                loco_update(a, &mut c, &mut b, frozen);
                c.g.touch_simtime(idx as usize);
                let st = match c.g.world.get(idx as usize, "m_flSimulationTime") {
                    Some(Value::Int(i)) => *i,
                    _ => 0,
                };
                c.g.world.set(idx as usize, "m_flAnimTime", Value::Int(st));
                out = state_vec(&c, &mut b, now);
            }
            OP_LASTAREA => {
                let nav = navarc.read();
                let r = update_last_area(&c, &mut b, &nav);
                out = match r {
                    Some((o, n)) => vec![1.0, o as f64, n as f64],
                    None => vec![0.0, b.last_area.unwrap_or(0) as f64],
                };
            }
            OP_APPROACH => {
                let feet = c.pos();
                approach(&mut b, feet, V::new(f(1), f(2), f(3)), if inp.len() > 4 { f(4) } else { 1.0 }, now);
                out = Vec::new();
            }
            OP_FACE => {
                let dt = b.loco.interval;
                face_towards(&mut c, &b, V::new(f(1), f(2), f(3)), dt);
                out = Vec::new();
            }
            OP_JUMP => {
                jump(&mut b);
                out = state_vec(&c, &mut b, now);
            }
            OP_JUMPGAP => {
                let feet = c.pos();
                jump_across_gap(&mut b, feet, V::new(f(1), f(2), f(3)));
                out = state_vec(&c, &mut b, now);
            }
            OP_SETVEL => {
                b.loco.vel = V::new(f(1), f(2), f(3));
                out = state_vec(&c, &mut b, now);
            }
            OP_CLEARSTUCK => {
                let feet = c.pos();
                clear_stuck(&mut b, now, feet);
                out = state_vec(&c, &mut b, now);
            }
            OP_PATH_UPDATE => {
                build_sols(c.g, a);
                let pid = f(1) as u32;
                let scale = if inp.len() > 2 { f(2) } else { 1.0 };
                let flags = a.flags;
                let mut p = a.paths.remove(&pid).unwrap_or_else(PathF::new);
                let r = {
                    let nav = navarc.read();
                    path_update(a, &mut c, &mut b, &mut p, &nav, flags, scale)
                };
                for (code, arg) in r.events {
                    b.events.push(code);
                    b.events.push(arg as f64);
                }
                let goal = if p.valid() { p.goal.map(|x| x as f64 + 1.0).unwrap_or(0.0) } else { 0.0 };
                let valid = p.valid();
                a.paths.insert(pid, p);
                out = state_vec(&c, &mut b, now);
                out.insert(0, if valid { 1.0 } else { 0.0 });
                out.insert(0, goal);
            }
            OP_VISION => {
                build_sols(c.g, a);
                let nav = navarc.read();
                vision_update(a, &c, &mut b, &nav, f(1) > 0.5);
                out = Vec::with_capacity(b.events.len());
                out.append(&mut b.events);
            }
            OP_SEE => {
                build_sols(c.g, a);
                let target = f(1) as i32;
                let use_fov = f(2) > 0.5;
                let nav = navarc.read();
                let r = match a.sol(target) {
                    Some(s) => able_to_see(a, &c, &b, s, use_fov, &nav),
                    None => false,
                };
                out = vec![if r { 1.0 } else { 0.0 }];
            }
            OP_SEE_POS => {
                build_sols(c.g, a);
                let r = able_to_see_pos(a, &c, &b, V::new(f(1), f(2), f(3)), f(4) > 0.5);
                out = vec![if r { 1.0 } else { 0.0 }];
            }
            OP_TRAVERSABLE => {
                build_sols(c.g, a);
                let (ok, fr) = potentially_traversable(a, c.g, idx, &b, V::new(f(1), f(2), f(3)), V::new(f(4), f(5), f(6)), f(7) > 0.5);
                out = vec![if ok { 1.0 } else { 0.0 }, fr as f64];
            }
            OP_GAP => {
                build_sols(c.g, a);
                let r = has_potential_gap(a, c.g, idx, &b, V::new(f(1), f(2), f(3)), V::new(f(4), f(5), f(6)));
                out = vec![if r { 1.0 } else { 0.0 }];
            }
            OP_KNOWN => {
                out = Vec::new();
                for k in &b.known {
                    out.push(k.ent as f64);
                    out.push(if k.visible_now { 1.0 } else { 0.0 });
                    out.push((now - k.last_seen) as f64);
                    out.push(k.last_known_pos.x as f64);
                    out.push(k.last_known_pos.y as f64);
                    out.push(k.last_known_pos.z as f64);
                    let _ = k.became_known;
                    let _ = k.ever_visible;
                }
            }
            _ => {
                out = state_vec(&c, &mut b, now);
            }
        }
    }
    a.bots.insert(idx, b);
    if matches!(op, OP_UPDATE | OP_PATH_UPDATE | OP_JUMP | OP_JUMPGAP) {
        if let Some(k) = a.sol_index.get(&idx).copied() {
            let p = getv(g, idx as usize, "m_vecOrigin");
            let s = &mut a.sols[k];
            let d = [p[0] - s.origin[0], p[1] - s.origin[1], p[2] - s.origin[2]];
            if d != [0.0; 3] {
                for i in 0..3 {
                    s.lo[i] += d[i];
                    s.hi[i] += d[i];
                    s.worldcenter[i] += d[i];
                    s.eye[i] += d[i];
                }
                s.origin = p;
            }
        }
    }
    let _ = MASK_PLAYERSOLID;
    let _ = angle_normalize;
    out
}
