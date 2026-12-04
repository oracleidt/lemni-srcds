use bsp::CollisionModel;
use proto::usercmd::UserCmd;

pub const IN_ATTACK: i32 = 1 << 0;
pub const IN_JUMP: i32 = 1 << 1;
pub const IN_DUCK: i32 = 1 << 2;
pub const IN_FORWARD: i32 = 1 << 3;
pub const IN_BACK: i32 = 1 << 4;
pub const IN_USE: i32 = 1 << 5;
pub const IN_MOVELEFT: i32 = 1 << 9;
pub const IN_MOVERIGHT: i32 = 1 << 10;
pub const IN_SPEED: i32 = 1 << 17;
pub const IN_WALK: i32 = 1 << 18;

pub const FL_ONGROUND: i32 = 1 << 0;
pub const FL_DUCKING: i32 = 1 << 1;
pub const FL_FROZEN: i32 = 1 << 6;
pub const FL_ANIMDUCKING: i32 = 1 << 2;

pub const MOVETYPE_NONE: i32 = 0;
pub const MOVETYPE_WALK: i32 = 2;
pub const MOVETYPE_NOCLIP: i32 = 8;
pub const MOVETYPE_LADDER: i32 = 9;
pub const MOVETYPE_OBSERVER: i32 = 10;

pub const CONTENTS_SLIME: i32 = 0x10;
pub const CONTENTS_WATER: i32 = 0x20;
pub const CONTENTS_LADDER: i32 = 0x2000_0000;
pub const HULL_STAND: [f32; 3] = [16.0, 16.0, 72.0];
pub const HULL_DUCK: [f32; 3] = [16.0, 16.0, 36.0];
pub const DEFAULT_HULLS: [[f32; 3]; 4] = [[-16.0, -16.0, 0.0], HULL_STAND, [-16.0, -16.0, 0.0], HULL_DUCK];
pub const VIEW_STAND: f32 = 64.0;
pub const VIEW_DUCK: f32 = 28.0;
const MAX_CLIMB_SPEED: f32 = 200.0;
const WATER_JUMP_VEL: f32 = 100.0;

pub trait SolidShape: Send + Sync {
    fn sweep(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)>;
}

#[derive(Clone)]
pub struct Solid {
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
    pub brush: Option<(usize, [f32; 3], [f32; 3])>,
    pub id: u32,
    pub shape: Option<std::sync::Arc<dyn SolidShape>>,
    pub phys: bool,
}

const MAX_CLIP_PLANES: usize = 5;
const NON_JUMP_VELOCITY: f32 = 140.0;
const COORD_RESOLUTION: f32 = 1.0 / 32.0;

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub gravity: f32,
    pub friction: f32,
    pub stopspeed: f32,
    pub accelerate: f32,
    pub airaccelerate: f32,
    pub maxvelocity: f32,
    pub stepsize: f32,
    pub noclipspeed: f32,
    pub noclipaccelerate: f32,
    pub maxspeed: f32,
    pub bounce: f32,
    pub air_speed_cap: f32,
    pub stick_to_ground: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gravity: 600.0,
            friction: 8.0,
            stopspeed: 100.0,
            accelerate: 10.0,
            airaccelerate: 10.0,
            maxvelocity: 3500.0,
            stepsize: 18.0,
            noclipspeed: 5.0,
            noclipaccelerate: 5.0,
            maxspeed: 10000.0,
            bounce: 0.0,
            air_speed_cap: 30.0,
            stick_to_ground: true,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerSpeeds {
    pub walk: f32,
    pub run: f32,
    pub slow_walk: f32,
    pub crouched_mul: f32,
    pub jump_power: f32,
}

impl Default for PlayerSpeeds {
    fn default() -> Self {
        Self { walk: 200.0, run: 400.0, slow_walk: 100.0, crouched_mul: 0.3, jump_power: 200.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MoveState {
    pub origin: [f32; 3],
    pub velocity: [f32; 3],
    pub base_velocity: [f32; 3],
    pub flags: i32,
    pub movetype: i32,
    pub old_buttons: i32,
    pub surface_friction: f32,
    pub gravity_scale: f32,
    pub dead: bool,
    pub game_moved: bool,
    pub fall_velocity: f32,
    pub tick_base: i32,
    pub water_level: i32,
    pub water_type: i32,
    pub ground_entity: i32,
    pub ducktime: f32,
    pub ducking: bool,
    pub duck_speed: f32,
    pub unduck_speed: f32,
    pub view_z: f32,
    pub view_stand: f32,
    pub view_duck: f32,
    pub out_wish_vel: [f32; 3],
    pub out_step_height: f32,
    pub out_moves: [f32; 3],
    pub out_land_velocity: f32,
    pub touched: i32,
    pub hulls: [[f32; 3]; 4],
}

impl Default for MoveState {
    fn default() -> Self {
        Self {
            origin: [0.0; 3],
            velocity: [0.0; 3],
            base_velocity: [0.0; 3],
            flags: 0,
            movetype: MOVETYPE_WALK,
            old_buttons: 0,
            surface_friction: 1.0,
            gravity_scale: 1.0,
            dead: false,
            game_moved: false,
            fall_velocity: 0.0,
            tick_base: 0,
            water_level: 0,
            water_type: 0,
            ground_entity: -1,
            ducktime: 0.0,
            ducking: false,
            duck_speed: 0.1,
            unduck_speed: 0.1,
            view_z: VIEW_STAND,
            view_stand: VIEW_STAND,
            view_duck: VIEW_DUCK,
            out_wish_vel: [0.0; 3],
            out_step_height: 0.0,
            out_moves: [0.0; 3],
            out_land_velocity: 0.0,
            touched: -1,
            hulls: DEFAULT_HULLS,
        }
    }
}

impl MoveState {
    pub fn on_ground(&self) -> bool {
        self.flags & FL_ONGROUND != 0
    }

    pub fn ducked(&self) -> bool {
        self.flags & FL_DUCKING != 0
    }

    pub fn view_height(&self) -> f32 {
        self.view_z
    }
}

#[inline]
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}

fn normalize(a: &mut [f32; 3]) -> f32 {
    let l = len(*a);
    let inv = 1.0f32 / (l + f32::EPSILON);
    a[0] *= inv;
    a[1] *= inv;
    a[2] *= inv;
    l
}

pub fn sincos_deg(d: f32) -> (f32, f32) {
    mdl::svml::sincos_pair(mdl::svml::deg2rad(d))
}

pub fn sincos_deg_roll(d: f32) -> (f32, f32) {
    mdl::svml::sincos(mdl::svml::deg2rad(d))
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn angle_vectors(a: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (sp, cp) = sincos_deg(a[0]);
    let (sy, cy) = sincos_deg(a[1]);
    let (sr, cr) = sincos_deg_roll(a[2]);
    let fwd = [cp * cy, cp * sy, -sp];
    let right = [-sr * sp * cy + cr * sy, -sr * sp * sy - cr * cy, -sr * cp];
    let up = [cr * sp * cy + sr * sy, cr * sp * sy - sr * cy, cr * cp];
    (fwd, right, up)
}

fn rot_basis(a: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (sp, cp) = sincos_deg(a[0]);
    let (sy, cy) = sincos_deg(a[1]);
    let (sr, cr) = sincos_deg_roll(a[2]);
    let f = [cp * cy, cp * sy, -sp];
    let r = [-sr * sp * cy + cr * sy, -sr * sp * sy - cr * cy, -sr * cp];
    let u = [cr * sp * cy + sr * sy, cr * sp * sy - sr * cy, cr * cp];
    (f, r, u)
}

fn to_local(p: [f32; 3], o: [f32; 3], a: [f32; 3]) -> [f32; 3] {
    let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    let (f, r, u) = rot_basis(a);
    [dot(f, d), -dot(r, d), dot(u, d)]
}

fn dir_to_world(p: [f32; 3], a: [f32; 3]) -> [f32; 3] {
    let (f, r, u) = rot_basis(a);
    let mut o = [0.0; 3];
    for i in 0..3 {
        o[i] = f[i] * p[0] - r[i] * p[1] + u[i] * p[2];
    }
    o
}

pub fn trace_rotated_brush(cm: &CollisionModel, model: usize, origin: [f32; 3], ang: [f32; 3], start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32) -> bsp::TraceResult {
    if ang == [0.0; 3] {
        let s2 = [start[0] - origin[0], start[1] - origin[1], start[2] - origin[2]];
        let e2 = [end[0] - origin[0], end[1] - origin[1], end[2] - origin[2]];
        return cm.trace_model(model, s2, e2, mins, maxs, mask);
    }
    let s = to_local(start, origin, ang);
    let e = to_local(end, origin, ang);
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for i in 0..8 {
        let c = [if i & 1 == 0 { mins[0] } else { maxs[0] }, if i & 2 == 0 { mins[1] } else { maxs[1] }, if i & 4 == 0 { mins[2] } else { maxs[2] }];
        let w = to_local(c, [0.0; 3], ang);
        for k in 0..3 {
            lo[k] = lo[k].min(w[k]);
            hi[k] = hi[k].max(w[k]);
        }
    }
    let mut t = cm.trace_model(model, s, e, lo, hi, mask);
    t.normal = dir_to_world(t.normal, ang);
    t
}

#[derive(Clone, Copy)]
pub struct Mover<'a> {
    pub cm: &'a CollisionModel,
    pub s: Settings,
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
    pub mask: i32,
    pub solids: &'a [Solid],
    pub skip: u32,
    pub extra: Option<&'a ExtraTrace>,
    pub hulls: [[f32; 3]; 4],
}

pub type ExtraTrace = dyn Fn([f32; 3], [f32; 3], [f32; 3], [f32; 3]) -> Option<(f32, [f32; 3], bool)> + Sync;

fn ray_box(start: [f32; 3], end: [f32; 3], bmin: [f32; 3], bmax: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
    if (0..3).all(|k| start[k] > bmin[k] && start[k] < bmax[k]) {
        return Some((0.0, [0.0; 3], true));
    }
    let mut tmin = 0.0f32;
    let mut tmax = 1.0f32;
    let mut normal = [0.0f32; 3];
    for k in 0..3 {
        let d = end[k] - start[k];
        if d.abs() < 1e-9 {
            if start[k] < bmin[k] || start[k] > bmax[k] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let (mut t1, mut t2) = ((bmin[k] - start[k]) * inv, (bmax[k] - start[k]) * inv);
        let mut n = -1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            n = 1.0;
        }
        if t1 > tmin {
            tmin = t1;
            normal = [0.0; 3];
            normal[k] = n;
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }
    if normal == [0.0; 3] {
        return None;
    }
    let l = len([end[0] - start[0], end[1] - start[1], end[2] - start[2]]);
    let eps = if l > 0.0 { bsp::trace::DIST_EPSILON / l } else { 0.0 };
    Some(((tmin - eps).max(0.0), normal, false))
}

struct Ctx<'c> {
    st: &'c mut MoveState,
    cmd: &'c UserCmd,
    ft: f32,
    maxspeed: f32,
    fwd: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
}

impl<'a> Mover<'a> {
    pub fn new(cm: &'a CollisionModel, s: Settings) -> Self {
        Self { cm, s, mins: [-16.0, -16.0, 0.0], maxs: HULL_STAND, mask: bsp::MASK_PLAYERSOLID, solids: &[], skip: u32::MAX, extra: None, hulls: DEFAULT_HULLS }
    }

    pub fn with_hulls(mut self, hulls: [[f32; 3]; 4]) -> Self {
        self.hulls = hulls;
        self.mins = hulls[0];
        self.maxs = hulls[1];
        self
    }

    fn hull(&self, ducked: bool) -> Self {
        let mut m = *self;
        if ducked {
            m.mins = self.hulls[2];
            m.maxs = self.hulls[3];
        } else {
            m.mins = self.hulls[0];
            m.maxs = self.hulls[1];
        }
        m
    }

    fn duck_diff(&self) -> f32 {
        (self.hulls[1][2] - self.hulls[0][2]) - (self.hulls[3][2] - self.hulls[2][2])
    }

    pub fn with_extra(mut self, extra: &'a ExtraTrace) -> Self {
        self.extra = Some(extra);
        self
    }

    pub fn stuck_at(&self, origin: [f32; 3], ducked: bool) -> bool {
        let m = self.hull(ducked);
        let t = m.trace(origin, origin);
        t.startsolid || t.allsolid
    }

    pub fn trace_hull(&self, start: [f32; 3], end: [f32; 3], ducked: bool) -> bsp::TraceResult {
        let m = self.hull(ducked);
        m.trace(start, end)
    }

    pub fn near_solids(solids: &[Solid], st: &MoveState, s: &Settings, frametime: f32, out: &mut Vec<Solid>) {
        out.clear();
        let len = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let speed = len(st.velocity).max(s.maxvelocity * 1.7321) + len(st.base_velocity);
        let r = speed * frametime.max(0.0) * 2.0 + s.stepsize * 2.0 + 64.0;
        let h = st.hulls;
        let ext = h[0][0].abs().max(h[0][1].abs()).max(h[1][0].abs()).max(h[1][1].abs()).max(16.0);
        let lo = [st.origin[0] - ext - r, st.origin[1] - ext - r, st.origin[2] + h[0][2].min(0.0) - r];
        let hi = [st.origin[0] + ext + r, st.origin[1] + ext + r, st.origin[2] + h[1][2].max(HULL_STAND[2]) + r];
        for sd in solids {
            if (0..3).all(|k| sd.maxs[k] >= lo[k] && sd.mins[k] <= hi[k]) {
                out.push(sd.clone());
            }
        }
    }

    pub fn with_solids(mut self, solids: &'a [Solid], skip: u32) -> Self {
        self.solids = solids;
        self.skip = skip;
        self
    }


    fn trace(&self, start: [f32; 3], end: [f32; 3]) -> bsp::TraceResult {
        self.trace_mask(start, end, self.mask)
    }

    fn trace_mask(&self, start: [f32; 3], end: [f32; 3], mask: i32) -> bsp::TraceResult {
        self.trace_mask_ent(start, end, mask).0
    }

    fn trace_ent(&self, start: [f32; 3], end: [f32; 3]) -> (bsp::TraceResult, Option<usize>) {
        self.trace_mask_ent(start, end, self.mask)
    }

    fn trace_mask_ent(&self, start: [f32; 3], end: [f32; 3], mask: i32) -> (bsp::TraceResult, Option<usize>) {
        let mut r = self.cm.trace(start, end, self.mins, self.maxs, mask);
        if let Some(x) = self.extra {
            if !r.allsolid && mask & bsp::CONTENTS_SOLID != 0 {
                if let Some((f, n, _)) = x(start, end, self.mins, self.maxs) {
                    if f < r.fraction {
                        r.fraction = f;
                        r.normal = n;
                        r.contents = bsp::CONTENTS_SOLID;
                        for k in 0..3 {
                            r.endpos[k] = start[k] + (end[k] - start[k]) * f;
                        }
                    }
                }
            }
        }
        if self.solids.is_empty() || r.allsolid {
            return (r, None);
        }
        let lo = [start[0].min(end[0]) + self.mins[0], start[1].min(end[1]) + self.mins[1], start[2].min(end[2]) + self.mins[2]];
        let hi = [start[0].max(end[0]) + self.maxs[0], start[1].max(end[1]) + self.maxs[1], start[2].max(end[2]) + self.maxs[2]];
        let mut best_ent: Option<usize> = None;
        for (si, sd) in self.solids.iter().enumerate() {
            if sd.id == self.skip || (0..3).any(|k| sd.maxs[k] < lo[k] || sd.mins[k] > hi[k]) {
                continue;
            }
            let hit = if let Some(sh) = sd.shape.as_ref() {
                sh.sweep(start, end, self.mins, self.maxs).map(|(f, n, ss)| (f, n, ss, ss))
            } else {
                match sd.brush {
                Some((n, o, a)) => {
                    let t = trace_rotated_brush(self.cm, n, o, a, start, end, self.mins, self.maxs, mask | bsp::CONTENTS_SOLID);
                    if t.fraction < 1.0 || t.startsolid {
                        Some((t.fraction, t.normal, t.startsolid, t.allsolid))
                    } else {
                        None
                    }
                }
                None => {
                    let bmin = [sd.mins[0] - self.maxs[0], sd.mins[1] - self.maxs[1], sd.mins[2] - self.maxs[2]];
                    let bmax = [sd.maxs[0] - self.mins[0], sd.maxs[1] - self.mins[1], sd.maxs[2] - self.mins[2]];
                    ray_box(start, end, bmin, bmax).map(|(f, n, ss)| (f, n, ss, ss))
                }
                }
            };
            if let Some((f, n, ss, all)) = hit {
                if ss {
                    r.startsolid = true;
                    if all {
                        r.allsolid = true;
                        r.fraction = 0.0;
                        best_ent = Some(si);
                    }
                    continue;
                }
                if f < r.fraction {
                    r.fraction = f;
                    r.normal = n;
                    r.contents = bsp::CONTENTS_SOLID;
                    best_ent = Some(si);
                }
            }
        }
        for k in 0..3 {
            r.endpos[k] = start[k] + (end[k] - start[k]) * r.fraction;
        }
        (r, best_ent)
    }

    fn ground_entity_at(&self, origin: [f32; 3]) -> i32 {
        let (t, si) = self.trace_ent(origin, [origin[0], origin[1], origin[2] - 2.0]);
        if t.fraction < 1.0 && !t.allsolid {
            if let Some(sd) = si.and_then(|i| self.solids.get(i)) {
                if sd.brush.is_none() {
                    return sd.id as i32;
                }
            }
        }
        0
    }

    fn note_touch(&self, c: &mut Ctx, si: Option<usize>) {
        if let Some(sd) = si.and_then(|i| self.solids.get(i)) {
            if sd.phys {
                c.st.touched = sd.id as i32;
            }
        }
    }

    fn contents_at(&self, p: [f32; 3]) -> i32 {
        self.cm.point_contents(p)
    }

    fn check_water(&self, st: &mut MoveState) -> bool {
        let mid = (self.mins[2] + self.maxs[2]) * 0.5;
        let feet = [st.origin[0], st.origin[1], st.origin[2] + self.mins[2] + 1.0];
        st.water_level = 0;
        st.water_type = 0;
        let c = self.contents_at(feet);
        if c & (CONTENTS_WATER | CONTENTS_SLIME) != 0 {
            st.water_type = c & (CONTENTS_WATER | CONTENTS_SLIME);
            st.water_level = 1;
            let waist = [st.origin[0], st.origin[1], st.origin[2] + mid];
            if self.contents_at(waist) & (CONTENTS_WATER | CONTENTS_SLIME) != 0 {
                st.water_level = 2;
                let eyes = [st.origin[0], st.origin[1], st.origin[2] + st.view_height()];
                if self.contents_at(eyes) & (CONTENTS_WATER | CONTENTS_SLIME) != 0 {
                    st.water_level = 3;
                }
            }
        }
        st.water_level > 1
    }

    fn set_duck_eye(st: &mut MoveState, frac: f32) {
        st.view_z = st.view_duck * frac + st.view_stand * (1.0 - frac);
    }

    fn can_unduck(&self, st: &MoveState) -> bool {
        let mut dest = st.origin;
        if !st.on_ground() {
            dest[2] -= self.duck_diff();
        }
        let t = self.hull(false).trace(st.origin, dest);
        !(t.startsolid || t.allsolid || t.fraction != 1.0)
    }

    fn finish_duck(&self, st: &mut MoveState) {
        if st.flags & FL_DUCKING != 0 {
            return;
        }
        st.flags |= FL_DUCKING;
        st.ducking = false;
        st.view_z = st.view_duck;
        if !st.on_ground() {
            st.origin[2] += self.duck_diff();
        }
        let m = self.hull(true);
        let t = m.trace(st.origin, st.origin);
        if t.startsolid {
            let mut test = st.origin;
            for _ in 0..36 {
                test[2] -= 1.0;
                if !m.trace(test, test).startsolid {
                    st.origin = test;
                    break;
                }
            }
        }
    }

    fn finish_unduck(&self, st: &mut MoveState) {
        if !st.on_ground() {
            st.origin[2] -= self.duck_diff();
        }
        st.flags &= !FL_DUCKING;
        st.ducking = false;
        st.view_z = st.view_stand;
        st.ducktime = 0.0;
    }

    fn duck(&self, st: &mut MoveState, cmd: &UserCmd, frametime: f32) {
        if st.ducktime > 0.0 {
            st.ducktime = (st.ducktime - 1000.0 * frametime).max(0.0);
        }
        let changed = st.old_buttons ^ cmd.buttons;
        let pressed = changed & cmd.buttons;
        let released = changed & st.old_buttons;
        let in_air = !st.on_ground();
        let in_duck = st.flags & FL_DUCKING != 0;
        if st.dead {
            return;
        }
        let t_duck = st.duck_speed.max(0.0001);
        let t_unduck = st.unduck_speed.max(0.0001);
        if cmd.buttons & IN_DUCK != 0 || st.ducking || in_duck {
            if cmd.buttons & IN_DUCK != 0 {
                if pressed & IN_DUCK != 0 && !in_duck {
                    st.ducktime = 1000.0;
                    st.ducking = true;
                }
                if st.ducking || in_duck {
                    st.flags |= FL_ANIMDUCKING;
                } else {
                    st.flags &= !FL_ANIMDUCKING;
                }
                if st.ducking {
                    let secs = (1000.0 - st.ducktime).max(0.0) * 0.001;
                    if secs > t_duck || in_duck || in_air {
                        self.finish_duck(st);
                    } else {
                        let x = secs / t_duck;
                        Self::set_duck_eye(st, x * x * (3.0 - 2.0 * x));
                    }
                }
            } else {
                if released & IN_DUCK != 0 {
                    if in_duck {
                        st.ducktime = 1000.0;
                    } else if st.ducking {
                        let elapsed = 1000.0 - st.ducktime;
                        let frac = elapsed / (1000.0 * t_duck);
                        st.ducktime = 1000.0 - 1000.0 * t_unduck + frac * 1000.0 * t_unduck;
                    }
                }
                if self.can_unduck(st) {
                    if st.ducking || in_duck {
                        let secs = (1000.0 - st.ducktime).max(0.0) * 0.001;
                        if secs > t_unduck || in_air {
                            self.finish_unduck(st);
                        } else {
                            let x = 1.0 - secs / t_unduck;
                            Self::set_duck_eye(st, x * x * (3.0 - 2.0 * x));
                            st.ducking = true;
                        }
                    }
                } else if st.ducktime != 1000.0 {
                    Self::set_duck_eye(st, 1.0);
                    st.ducktime = 1000.0;
                    st.ducking = false;
                    st.flags |= FL_DUCKING;
                }
            }
        }
        if cmd.buttons & IN_DUCK == 0 && (st.flags & FL_DUCKING == 0 || self.can_unduck(st)) {
            st.flags &= !FL_ANIMDUCKING;
        }
    }

    pub fn base_maxspeed(st: &MoveState, cmd: &UserCmd, speeds: &PlayerSpeeds) -> f32 {
        if cmd.buttons & IN_SPEED != 0 && st.flags & FL_DUCKING == 0 {
            speeds.run
        } else if cmd.buttons & IN_WALK != 0 {
            speeds.slow_walk
        } else {
            speeds.walk
        }
    }

    pub fn maxspeed_for(st: &MoveState, cmd: &UserCmd, speeds: &PlayerSpeeds) -> f32 {
        let mut maxspeed = Self::base_maxspeed(st, cmd, speeds);
        if st.ducked() && st.on_ground() {
            maxspeed *= speeds.crouched_mul.max(0.01);
        }
        maxspeed
    }

    pub fn run(&self, st: &mut MoveState, cmd: &UserCmd, speeds: &PlayerSpeeds, frametime: f32) {
        self.run_with(st, cmd, speeds, frametime, None)
    }

    pub fn run_with(&self, st: &mut MoveState, cmd: &UserCmd, speeds: &PlayerSpeeds, frametime: f32, maxspeed_override: Option<f32>) {
        if self.hulls != st.hulls {
            let m = self.with_hulls(st.hulls);
            return m.run_hulls(st, cmd, speeds, frametime, maxspeed_override);
        }
        self.run_hulls(st, cmd, speeds, frametime, maxspeed_override)
    }

    fn run_hulls(&self, st: &mut MoveState, cmd: &UserCmd, speeds: &PlayerSpeeds, frametime: f32, maxspeed_override: Option<f32>) {
        st.tick_base += 1;
        if st.movetype == MOVETYPE_NONE && st.flags & FL_FROZEN == 0 && !st.dead {
            st.old_buttons = cmd.buttons;
            st.game_moved = false;
            let (fwd, right, up) = angle_vectors(cmd.viewangles);
            let pre = self.hull(st.ducked());
            let mut pctx = Ctx { st: &mut *st, cmd, ft: frametime, maxspeed: 0.0, fwd, right, up };
            pre.categorize_position(&mut pctx);
            return;
        }
        if st.flags & FL_FROZEN != 0 || st.movetype == MOVETYPE_NONE {
            st.old_buttons = cmd.buttons;
            return;
        }
        let mut c = *cmd;
        st.out_wish_vel = [0.0; 3];
        st.out_step_height = 0.0;
        st.out_land_velocity = 0.0;
        let maxspeed = maxspeed_override.unwrap_or_else(|| Self::base_maxspeed(st, &c, speeds));
        if st.dead {
            c.forwardmove = 0.0;
            c.sidemove = 0.0;
            c.upmove = 0.0;
        }
        if st.movetype != MOVETYPE_NOCLIP {
            let spd = c.forwardmove * c.forwardmove + c.sidemove * c.sidemove + c.upmove * c.upmove;
            if spd != 0.0 && spd > maxspeed * maxspeed {
                let ratio = maxspeed / spd.sqrt();
                c.forwardmove *= ratio;
                c.sidemove *= ratio;
                c.upmove *= ratio;
            }
        }
        let (fwd, right, up) = angle_vectors(c.viewangles);
        let moved = st.game_moved;
        st.game_moved = false;
        if moved && st.movetype == MOVETYPE_WALK {
            let pre = self.hull(st.ducked());
            let mut pctx = Ctx { st: &mut *st, cmd: &c, ft: frametime, maxspeed, fwd, right, up };
            pre.categorize_position(&mut pctx);
        } else if st.movetype == MOVETYPE_WALK && st.velocity[2] > 250.0 {
            st.flags &= !FL_ONGROUND;
            st.ground_entity = -1;
        }
        if !st.on_ground() {
            st.fall_velocity = -st.velocity[2];
        }
        if st.movetype != MOVETYPE_NOCLIP && st.flags & FL_DUCKING != 0 && st.on_ground() && !st.dead {
            let frac = speeds.crouched_mul.max(0.0);
            c.forwardmove *= frac;
            c.sidemove *= frac;
            c.upmove *= frac;
        }
        self.duck(st, &c, frametime);
        st.out_moves = [c.forwardmove, c.sidemove, c.upmove];
        let m = self.hull(st.ducked());
        let mut ctx = Ctx { st, cmd: &c, ft: frametime, maxspeed, fwd, right, up };
        match ctx.st.movetype {
            MOVETYPE_NOCLIP => m.full_noclip(&mut ctx),
            _ => m.full_walk(&mut ctx, speeds),
        }
        if ctx.st.movetype == MOVETYPE_WALK && ctx.st.on_ground() {
            if ctx.st.fall_velocity > 0.0 {
                ctx.st.out_land_velocity = ctx.st.fall_velocity;
            }
            ctx.st.fall_velocity = 0.0;
        }
        if ctx.st.movetype != MOVETYPE_NOCLIP {
            m.check_water(ctx.st);
            ctx.st.ground_entity = if ctx.st.on_ground() { m.ground_entity_at(ctx.st.origin) } else { -1 };
        } else {
            ctx.st.water_level = 0;
            ctx.st.ground_entity = -1;
        }
        ctx.st.old_buttons = c.buttons;
    }

    fn check_velocity(&self, st: &mut MoveState) {
        for v in st.velocity.iter_mut() {
            if !v.is_finite() {
                *v = 0.0;
            }
            *v = v.clamp(-self.s.maxvelocity, self.s.maxvelocity);
        }
        for o in st.origin.iter_mut() {
            if !o.is_finite() {
                *o = 0.0;
            }
        }
    }

    fn start_gravity(&self, c: &mut Ctx) {
        let g = if c.st.gravity_scale != 0.0 { c.st.gravity_scale } else { 1.0 };
        c.st.velocity[2] = (c.st.velocity[2] as f64 - ((g * self.s.gravity) as f64 * 0.5 * c.ft as f64)) as f32;
        c.st.velocity[2] += c.st.base_velocity[2] * c.ft;
        c.st.base_velocity[2] = 0.0;
        self.check_velocity(c.st);
    }

    fn finish_gravity(&self, c: &mut Ctx) {
        let g = if c.st.gravity_scale != 0.0 { c.st.gravity_scale } else { 1.0 };
        c.st.velocity[2] = (c.st.velocity[2] as f64 - ((g * self.s.gravity * c.ft) as f64 * 0.5)) as f32;
        self.check_velocity(c.st);
    }

    fn friction(&self, c: &mut Ctx) {
        let speed = len(c.st.velocity);
        if speed < 0.1 {
            return;
        }
        let mut drop = 0.0;
        if c.st.on_ground() {
            let friction = self.s.friction * c.st.surface_friction;
            let control = if speed < self.s.stopspeed { self.s.stopspeed } else { speed };
            drop += control * friction * c.ft;
        }
        let newspeed = (speed - drop).max(0.0);
        if newspeed != speed {
            let s = newspeed / speed;
            for v in c.st.velocity.iter_mut() {
                *v *= s;
            }
        }
    }

    fn accelerate(&self, c: &mut Ctx, wishdir: [f32; 3], wishspeed: f32, accel: f32) {
        if c.st.dead {
            return;
        }
        let current = dot(c.st.velocity, wishdir);
        let add = wishspeed - current;
        if add <= 0.0 {
            return;
        }
        let accelspeed = (accel * c.ft * wishspeed * c.st.surface_friction).min(add);
        for i in 0..3 {
            c.st.velocity[i] += accelspeed * wishdir[i];
        }
    }

    fn air_accelerate(&self, c: &mut Ctx, wishdir: [f32; 3], wishspeed: f32, accel: f32) {
        if c.st.dead {
            return;
        }
        let wishspd = wishspeed.min(self.s.air_speed_cap);
        let current = dot(c.st.velocity, wishdir);
        let add = wishspd - current;
        if add <= 0.0 {
            return;
        }
        let accelspeed = (accel * wishspeed * c.ft * c.st.surface_friction).min(add);
        for i in 0..3 {
            c.st.velocity[i] += accelspeed * wishdir[i];
        }
    }

    fn wish(&self, c: &Ctx, always: bool) -> ([f32; 3], f32) {
        let mut f = c.fwd;
        let mut r = c.right;
        if always || f[2] != 0.0 {
            f[2] = 0.0;
            normalize(&mut f);
        }
        if always || r[2] != 0.0 {
            r[2] = 0.0;
            normalize(&mut r);
        }
        let mut wishvel = [f[0] * c.cmd.forwardmove + r[0] * c.cmd.sidemove, f[1] * c.cmd.forwardmove + r[1] * c.cmd.sidemove, 0.0];
        let mut wishdir = wishvel;
        let mut wishspeed = normalize(&mut wishdir);
        if wishspeed != 0.0 && wishspeed > c.maxspeed {
            let s = c.maxspeed / wishspeed;
            for v in wishvel.iter_mut() {
                *v *= s;
            }
            wishspeed = c.maxspeed;
        }
        (wishdir, wishspeed)
    }

    fn walk_move(&self, c: &mut Ctx) {
        let (wishdir, wishspeed) = self.wish(c, false);
        for i in 0..3 {
            c.st.out_wish_vel[i] += wishdir[i] * wishspeed;
        }
        c.st.velocity[2] = 0.0;
        self.accelerate(c, wishdir, wishspeed, self.s.accelerate);
        c.st.velocity[2] = 0.0;
        for i in 0..3 {
            c.st.velocity[i] += c.st.base_velocity[i];
        }
        let spd = len(c.st.velocity);
        if spd < 1.0 {
            c.st.velocity = [0.0; 3];
            for i in 0..3 {
                c.st.velocity[i] -= c.st.base_velocity[i];
            }
            return;
        }
        let dest = [c.st.origin[0] + c.st.velocity[0] * c.ft, c.st.origin[1] + c.st.velocity[1] * c.ft, c.st.origin[2]];
        let (tr, tsi) = self.trace_ent(c.st.origin, dest);
        if tr.fraction < 1.0 {
            self.note_touch(c, tsi);
        }
        if tr.fraction == 1.0 {
            c.st.origin = tr.endpos;
            for i in 0..3 {
                c.st.velocity[i] -= c.st.base_velocity[i];
            }
            self.stay_on_ground(c);
            return;
        }
        self.step_move(c, dest, tr);
        for i in 0..3 {
            c.st.velocity[i] -= c.st.base_velocity[i];
        }
        self.stay_on_ground(c);
    }

    fn air_move(&self, c: &mut Ctx) {
        let (wishdir, wishspeed) = self.wish(c, true);
        for i in 0..3 {
            c.st.out_wish_vel[i] += wishdir[i] * wishspeed;
        }
        self.air_accelerate(c, wishdir, wishspeed, self.s.airaccelerate);
        for i in 0..3 {
            c.st.velocity[i] += c.st.base_velocity[i];
        }
        self.try_player_move(c, None);
        for i in 0..3 {
            c.st.velocity[i] -= c.st.base_velocity[i];
        }
    }

    fn clip_velocity(input: [f32; 3], normal: [f32; 3], overbounce: f32) -> [f32; 3] {
        let backoff = dot(input, normal) * overbounce;
        let mut out = [input[0] - normal[0] * backoff, input[1] - normal[1] * backoff, input[2] - normal[2] * backoff];
        let adjust = dot(out, normal);
        if adjust < 0.0 {
            for i in 0..3 {
                out[i] -= normal[i] * adjust;
            }
        }
        out
    }

    fn try_player_move(&self, c: &mut Ctx, first: Option<([f32; 3], bsp::TraceResult)>) -> i32 {
        let numbumps = 4;
        let mut blocked = 0;
        let mut planes: [[f32; 3]; MAX_CLIP_PLANES] = [[0.0; 3]; MAX_CLIP_PLANES];
        let mut numplanes = 0usize;
        let mut original_velocity = c.st.velocity;
        let primal_velocity = c.st.velocity;
        let mut all_fraction = 0.0;
        let mut time_left = c.ft;
        for bump in 0..numbumps {
            if len(c.st.velocity) == 0.0 {
                break;
            }
            let end = [c.st.origin[0] + time_left * c.st.velocity[0], c.st.origin[1] + time_left * c.st.velocity[1], c.st.origin[2] + time_left * c.st.velocity[2]];
            let (pm, si) = match first {
                Some((d, t)) if bump == 0 && d == end => (t, None),
                _ => self.trace_ent(c.st.origin, end),
            };
            if pm.fraction < 1.0 {
                self.note_touch(c, si);
            }
            all_fraction += pm.fraction;
            if pm.allsolid {
                c.st.velocity = [0.0; 3];
                return 4;
            }
            if pm.fraction > 0.0 {
                if numbumps > 0 && pm.fraction == 1.0 {
                    let stuck = self.trace(pm.endpos, pm.endpos);
                    if stuck.startsolid || stuck.fraction != 1.0 {
                        c.st.velocity = [0.0; 3];
                        break;
                    }
                }
                c.st.origin = pm.endpos;
                original_velocity = c.st.velocity;
                numplanes = 0;
            }
            if pm.fraction == 1.0 {
                break;
            }
            if pm.normal[2] > 0.7 {
                blocked |= 1;
            }
            if pm.normal[2] == 0.0 {
                blocked |= 2;
            }
            time_left -= time_left * pm.fraction;
            if numplanes >= MAX_CLIP_PLANES {
                c.st.velocity = [0.0; 3];
                break;
            }
            planes[numplanes] = pm.normal;
            numplanes += 1;
            if numplanes == 1 && c.st.movetype == MOVETYPE_WALK && !c.st.on_ground() {
                let mut new_velocity = original_velocity;
                for p in planes.iter().take(numplanes) {
                    new_velocity = if p[2] > 0.7 {
                        Self::clip_velocity(original_velocity, *p, 1.0)
                    } else {
                        Self::clip_velocity(original_velocity, *p, 1.0 + self.s.bounce * (1.0 - c.st.surface_friction))
                    };
                }
                c.st.velocity = new_velocity;
                original_velocity = new_velocity;
            } else {
                let mut i = 0;
                while i < numplanes {
                    c.st.velocity = Self::clip_velocity(original_velocity, planes[i], 1.0);
                    let mut j = 0;
                    while j < numplanes {
                        if j != i && dot(c.st.velocity, planes[j]) < 0.0 {
                            break;
                        }
                        j += 1;
                    }
                    if j == numplanes {
                        break;
                    }
                    i += 1;
                }
                if i == numplanes {
                    if numplanes != 2 {
                        c.st.velocity = [0.0; 3];
                        break;
                    }
                    let mut dir = cross(planes[0], planes[1]);
                    normalize(&mut dir);
                    let d = dot(dir, c.st.velocity);
                    c.st.velocity = [dir[0] * d, dir[1] * d, dir[2] * d];
                }
                if dot(c.st.velocity, primal_velocity) <= 0.0 {
                    c.st.velocity = [0.0; 3];
                    break;
                }
            }
        }
        if all_fraction == 0.0 {
            c.st.velocity = [0.0; 3];
        }
        blocked
    }

    fn step_move(&self, c: &mut Ctx, dest: [f32; 3], tr: bsp::TraceResult) {
        let pos = c.st.origin;
        let vel = c.st.velocity;
        self.try_player_move(c, Some((dest, tr)));
        let down_pos = c.st.origin;
        let down_vel = c.st.velocity;
        c.st.origin = pos;
        c.st.velocity = vel;
        let mut end = c.st.origin;
        end[2] += self.s.stepsize + bsp::trace::DIST_EPSILON;
        let t = self.trace(c.st.origin, end);
        if !t.startsolid && !t.allsolid {
            c.st.origin = t.endpos;
        }
        self.try_player_move(c, None);
        let mut end = c.st.origin;
        end[2] -= self.s.stepsize + bsp::trace::DIST_EPSILON;
        let t = self.trace(c.st.origin, end);
        if !t.startsolid && !t.allsolid {
            c.st.origin = t.endpos;
        }
        if t.fraction != 1.0 && t.normal[2] < 0.7 {
            c.st.origin = down_pos;
            c.st.velocity = down_vel;
            return;
        }
        let up_pos = c.st.origin;
        let down_dist = (down_pos[0] - pos[0]).powi(2) + (down_pos[1] - pos[1]).powi(2);
        let up_dist = (up_pos[0] - pos[0]).powi(2) + (up_pos[1] - pos[1]).powi(2);
        if down_dist > up_dist {
            c.st.origin = down_pos;
            c.st.velocity = down_vel;
        } else {
            c.st.velocity[2] = down_vel[2];
        }
        let step = c.st.origin[2] - pos[2];
        if step > 0.0 {
            c.st.out_step_height += step;
        }
    }

    fn stay_on_ground(&self, c: &mut Ctx) {
        let mut start = c.st.origin;
        let mut end = c.st.origin;
        start[2] += 2.0;
        end[2] -= self.s.stepsize * 2.0;
        let t = self.trace(c.st.origin, start);
        start = t.endpos;
        let t = self.trace(start, end);
        if t.fraction > 0.0 && t.fraction < 1.0 && !t.startsolid && t.normal[2] >= 0.7 {
            let delta = (c.st.origin[2] - t.endpos[2]).abs();
            if delta > 0.5 * COORD_RESOLUTION {
                c.st.origin = t.endpos;
            }
        }
    }

    fn set_ground(&self, c: &mut Ctx, ground: bool) {
        if ground {
            if !c.st.on_ground() {
                c.st.velocity[2] = 0.0;
            }
            c.st.flags |= FL_ONGROUND;
            c.st.velocity[2] = 0.0;
        } else {
            c.st.flags &= !FL_ONGROUND;
        }
    }

    fn categorize_position(&self, c: &mut Ctx) {
        c.st.surface_friction = 1.0;
        let mut point = c.st.origin;
        point[2] -= 1.0;
        let mut bump = c.st.origin;
        bump[2] += 2.0;
        let zvel = c.st.velocity[2];
        if (!self.s.stick_to_ground && zvel > NON_JUMP_VELOCITY) || (zvel > 0.0 && c.st.movetype == MOVETYPE_LADDER) {
            self.set_ground(c, false);
            if c.st.movetype != MOVETYPE_NOCLIP {
                c.st.surface_friction = 0.25;
            }
            return;
        }
        let t = self.trace(bump, point);
        let standable = |t: &bsp::TraceResult| t.fraction < 1.0 && t.normal[2] >= 0.7;
        if standable(&t) {
            self.set_ground(c, true);
            return;
        }
        let (mn, mx) = (self.mins, self.maxs);
        let quads = [
            (mn, [mx[0].min(0.0), mx[1].min(0.0), mx[2]]),
            ([mn[0].max(0.0), mn[1].max(0.0), mn[2]], mx),
            ([mn[0], mn[1].max(0.0), mn[2]], [mx[0].min(0.0), mx[1], mx[2]]),
            ([mn[0].max(0.0), mn[1], mn[2]], [mx[0], mx[1].min(0.0), mx[2]]),
        ];
        for (qmin, qmax) in quads {
            let mut q = *self;
            q.mins = qmin;
            q.maxs = qmax;
            if standable(&q.trace(bump, point)) {
                self.set_ground(c, true);
                return;
            }
        }
        self.set_ground(c, false);
        if c.st.velocity[2] > 0.0 && c.st.movetype != MOVETYPE_NOCLIP {
            c.st.surface_friction = 0.25;
        }
    }

    fn check_jump(&self, c: &mut Ctx, speeds: &PlayerSpeeds) -> bool {
        if c.st.dead {
            c.st.old_buttons |= IN_JUMP;
            return false;
        }
        if !c.st.on_ground() {
            c.st.old_buttons |= IN_JUMP;
            return false;
        }
        if c.st.old_buttons & IN_JUMP != 0 {
            return false;
        }
        if c.st.ducking && c.st.flags & FL_DUCKING != 0 {
            return false;
        }
        self.set_ground(c, false);
        if c.st.flags & FL_DUCKING != 0 {
            c.st.velocity[2] = speeds.jump_power;
        } else {
            c.st.velocity[2] += speeds.jump_power;
        }
        self.finish_gravity(c);
        c.st.old_buttons |= IN_JUMP;
        true
    }

    fn ladder_move(&self, c: &mut Ctx) -> bool {
        if c.st.movetype == MOVETYPE_NOCLIP {
            return false;
        }
        let mut f = c.fwd;
        let mut r = c.right;
        if f[2] != 0.0 {
            f[2] = 0.0;
            normalize(&mut f);
        }
        if r[2] != 0.0 {
            r[2] = 0.0;
            normalize(&mut r);
        }
        let mut wish = [f[0] * c.cmd.forwardmove + r[0] * c.cmd.sidemove, f[1] * c.cmd.forwardmove + r[1] * c.cmd.sidemove, 0.0];
        let moving = normalize(&mut wish) > 0.0;
        let probe_dir = if moving {
            wish
        } else if c.st.movetype == MOVETYPE_LADDER {
            f
        } else {
            return false;
        };
        let end = [c.st.origin[0] + probe_dir[0] * 2.0, c.st.origin[1] + probe_dir[1] * 2.0, c.st.origin[2]];
        let t = self.trace_mask(c.st.origin, end, self.mask | CONTENTS_LADDER);
        if t.fraction == 1.0 || t.contents & CONTENTS_LADDER == 0 {
            if c.st.movetype == MOVETYPE_LADDER {
                c.st.movetype = MOVETYPE_WALK;
            }
            return false;
        }
        c.st.movetype = MOVETYPE_LADDER;
        let normal = t.normal;
        if c.cmd.buttons & IN_JUMP != 0 && c.st.old_buttons & IN_JUMP == 0 {
            c.st.movetype = MOVETYPE_WALK;
            c.st.velocity = [normal[0] * 270.0, normal[1] * 270.0, normal[2] * 270.0];
            c.st.old_buttons |= IN_JUMP;
            return true;
        }
        let forward = c.cmd.forwardmove.clamp(-MAX_CLIMB_SPEED, MAX_CLIMB_SPEED);
        let right = c.cmd.sidemove.clamp(-MAX_CLIMB_SPEED, MAX_CLIMB_SPEED);
        if forward != 0.0 || right != 0.0 {
            let mut wishvel = [c.fwd[0] * forward + c.right[0] * right, c.fwd[1] * forward + c.right[1] * right, c.fwd[2] * forward + c.right[2] * right];
            let mut perp = cross([0.0, 0.0, 1.0], normal);
            normalize(&mut perp);
            let nd = dot(wishvel, normal);
            let crossv = [normal[0] * nd, normal[1] * nd, normal[2] * nd];
            let lateral = [wishvel[0] - crossv[0], wishvel[1] - crossv[1], wishvel[2] - crossv[2]];
            let up_along = cross(normal, perp);
            wishvel = [lateral[0] + up_along[0] * -nd, lateral[1] + up_along[1] * -nd, lateral[2] + up_along[2] * -nd];
            if c.st.on_ground() && nd > 0.0 {
                for k in 0..3 {
                    wishvel[k] += normal[k] * MAX_CLIMB_SPEED;
                }
            }
            c.st.velocity = wishvel;
        } else {
            c.st.velocity = [0.0; 3];
        }
        self.try_player_move(c, None);
        true
    }

    fn water_move(&self, c: &mut Ctx) {
        let mut wishvel = [0.0f32; 3];
        for k in 0..3 {
            wishvel[k] = c.fwd[k] * c.cmd.forwardmove + c.right[k] * c.cmd.sidemove;
        }
        if c.cmd.buttons & IN_JUMP != 0 {
            wishvel[2] += c.maxspeed;
        } else if c.cmd.forwardmove == 0.0 && c.cmd.sidemove == 0.0 && c.cmd.upmove == 0.0 {
            wishvel[2] -= 60.0;
        } else {
            wishvel[2] += c.cmd.upmove;
        }
        let mut wishdir = wishvel;
        let mut wishspeed = normalize(&mut wishdir);
        if wishspeed > c.maxspeed {
            wishspeed = c.maxspeed;
        }
        wishspeed = (wishspeed as f64 * 0.8) as f32;
        let speed = len(c.st.velocity);
        let newspeed = if speed > 0.0 {
            let ns = (speed - c.ft * speed * self.s.friction * c.st.surface_friction).max(0.0);
            let k = ns / speed;
            for v in c.st.velocity.iter_mut() {
                *v *= k;
            }
            ns
        } else {
            0.0
        };
        if wishspeed >= 0.1 {
            let add = wishspeed - newspeed;
            if add > 0.0 {
                let accel = (self.s.accelerate * wishspeed * c.ft * c.st.surface_friction).min(add);
                for k in 0..3 {
                    c.st.velocity[k] += accel * wishdir[k];
                }
            }
        }
        for k in 0..3 {
            c.st.velocity[k] += c.st.base_velocity[k];
        }
        let dest = [c.st.origin[0] + c.st.velocity[0] * c.ft, c.st.origin[1] + c.st.velocity[1] * c.ft, c.st.origin[2] + c.st.velocity[2] * c.ft];
        let t = self.trace(c.st.origin, dest);
        if t.fraction == 1.0 {
            let mut up = dest;
            if c.st.on_ground() {
                up[2] += self.s.stepsize + 1.0;
            }
            let t2 = self.trace(up, dest);
            if !t2.startsolid && !t2.allsolid {
                c.st.origin = t2.endpos;
            } else {
                c.st.origin = dest;
            }
        } else {
            self.try_player_move(c, Some((dest, t)));
        }
        if c.st.water_level == 2 && c.cmd.buttons & IN_JUMP != 0 && c.st.velocity[2] < WATER_JUMP_VEL {
            let mut fl = c.fwd;
            fl[2] = 0.0;
            normalize(&mut fl);
            let probe = [c.st.origin[0] + fl[0] * 24.0, c.st.origin[1] + fl[1] * 24.0, c.st.origin[2] + 8.0];
            let wall = self.trace(c.st.origin, probe);
            if wall.fraction < 1.0 {
                let top = [probe[0], probe[1], probe[2] + self.maxs[2]];
                let clear = self.trace(top, top);
                if !clear.startsolid {
                    c.st.velocity[2] = 256.0;
                }
            }
        }
        for k in 0..3 {
            c.st.velocity[k] -= c.st.base_velocity[k];
        }
    }

    fn full_walk(&self, c: &mut Ctx, speeds: &PlayerSpeeds) {
        if self.ladder_move(c) {
            self.categorize_position(c);
            return;
        }
        if self.check_water(c.st) {
            c.st.flags &= !FL_ONGROUND;
            self.water_move(c);
            self.categorize_position(c);
            return;
        }
        self.start_gravity(c);
        if c.cmd.buttons & IN_JUMP != 0 {
            self.check_jump(c, speeds);
        } else {
            c.st.old_buttons &= !IN_JUMP;
        }
        if c.st.on_ground() {
            c.st.velocity[2] = 0.0;
            self.friction(c);
        }
        self.check_velocity(c.st);
        if c.st.on_ground() {
            self.walk_move(c);
        } else {
            self.air_move(c);
        }
        self.categorize_position(c);
        self.check_velocity(c.st);
        self.finish_gravity(c);
        if c.st.on_ground() {
            c.st.velocity[2] = 0.0;
        }
    }

    fn full_noclip(&self, c: &mut Ctx) {
        let mut speed = self.s.noclipspeed * 100.0;
        if c.cmd.buttons & IN_SPEED != 0 {
            speed *= 3.0;
        }
        if c.cmd.buttons & IN_DUCK != 0 {
            speed *= 0.1;
        }
        let up = c.cmd.upmove + if c.cmd.buttons & IN_JUMP != 0 { c.cmd.forwardmove.abs().max(c.cmd.sidemove.abs()).max(c.cmd.upmove.abs()).max(1.0) } else { 0.0 };
        let m = c.cmd.forwardmove.abs().max(c.cmd.sidemove.abs()).max(up.abs());
        let mut f = c.fwd;
        let mut r = c.right;
        normalize(&mut f);
        normalize(&mut r);
        if m <= 0.0 {
            c.st.velocity = [0.0; 3];
        } else {
            let (fm, sm, um) = (c.cmd.forwardmove / m, c.cmd.sidemove / m, up / m);
            let mut dir = [f[0] * fm + r[0] * sm, f[1] * fm + r[1] * sm, f[2] * fm + r[2] * sm + um];
            if normalize(&mut dir) <= 0.0 {
                c.st.velocity = [0.0; 3];
            } else {
                c.st.velocity = [dir[0] * speed, dir[1] * speed, dir[2] * speed];
            }
        }
        let _ = (c.up, self.s.noclipaccelerate);
        for i in 0..3 {
            c.st.origin[i] += c.ft * c.st.velocity[i];
        }
        c.st.flags &= !FL_ONGROUND;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cm() -> Option<CollisionModel> {
        let p = "garrysmod/maps/gm_flatgrass.bsp";
        let b = bsp::Bsp::open(p).ok()?;
        CollisionModel::from_bsp(&b).ok()
    }

    #[test]
    fn falls_lands_walks_jumps() {
        let Some(cm) = cm() else { return };
        let m = Mover::new(&cm, Settings::default());
        let mut st = MoveState { origin: [-512.0, 0.0, -12200.0], ..Default::default() };
        let sp = PlayerSpeeds::default();
        let mut cmd = UserCmd::default();
        for _ in 0..200 {
            m.run(&mut st, &cmd, &sp, 0.015);
        }
        assert!(st.on_ground(), "{st:?}");
        assert!((st.origin[2] - -12288.0).abs() < 0.1, "{st:?}");
        cmd.forwardmove = 10000.0;
        for _ in 0..66 {
            m.run(&mut st, &cmd, &sp, 0.015);
        }
        let speed = (st.velocity[0].powi(2) + st.velocity[1].powi(2)).sqrt();
        assert!((speed - 200.0).abs() < 2.0, "speed {speed}");
        cmd.buttons = IN_JUMP;
        m.run(&mut st, &cmd, &sp, 0.015);
        assert!(!st.on_ground());
        assert!(st.velocity[2] > 150.0);
        cmd.buttons = 0;
        for _ in 0..100 {
            m.run(&mut st, &cmd, &sp, 0.015);
        }
        assert!(st.on_ground());
    }

    #[test]
    fn blocked_by_solid_and_ducks() {
        let Some(cm) = cm() else { return };
        let solids = [Solid { mins: [-400.0, -100.0, -12288.0], maxs: [-380.0, 100.0, -12200.0], brush: None, id: 5, shape: None, phys: false }];
        let m = Mover::new(&cm, Settings::default()).with_solids(&solids, 1);
        let mut st = MoveState { origin: [-512.0, 0.0, -12287.0], ..Default::default() };
        let sp = PlayerSpeeds::default();
        let mut cmd = UserCmd { forwardmove: 10000.0, ..Default::default() };
        for _ in 0..200 {
            m.run(&mut st, &cmd, &sp, 0.015);
        }
        assert!(st.origin[0] <= -400.0 - 16.0 + 0.5, "{st:?}");
        assert!(st.origin[0] > -420.0, "{st:?}");
        cmd.forwardmove = 0.0;
        cmd.buttons = IN_DUCK;
        m.run(&mut st, &cmd, &sp, 0.015);
        assert!(!st.ducked());
        assert_eq!(st.view_height(), VIEW_STAND);
        m.run(&mut st, &cmd, &sp, 0.015);
        assert!((st.view_height() - (64.0 - 36.0 * 0.06075)).abs() < 0.01, "{st:?}");
        for _ in 0..10 {
            m.run(&mut st, &cmd, &sp, 0.015);
        }
        assert!(st.ducked());
        assert_eq!(st.view_height(), VIEW_DUCK);
        cmd.buttons = 0;
        for _ in 0..10 {
            m.run(&mut st, &cmd, &sp, 0.015);
        }
        assert!(!st.ducked());
        assert_eq!(st.view_height(), VIEW_STAND);
    }
}
