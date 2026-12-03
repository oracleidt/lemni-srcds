use super::*;

#[derive(Debug, Clone, Copy)]
pub struct PlayerCtl {
    pub target: [f32; 3],
    pub max_speed: [f32; 3],
    pub secs: f32,
    pub ground: Option<RigidBodyHandle>,
    pub push_mass_limit: f32,
    pub push_speed_limit: f32,
    pub enabled: bool,
    pub updated: bool,
    pub desired: [f32; 3],
    pub hull: ([f32; 3], [f32; 3]),
    pub touched: bool,
    pub frozen: bool,
}

#[derive(Clone)]
pub struct BodyHull {
    parts: Vec<(SharedShape, Pose)>,
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
}

impl BodyHull {
    pub fn sweep(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
        sweep_parts(self.parts.iter().map(|(s, p)| (s, p)), start, end, mins, maxs)
    }
}

const SHALLOW_PEN_M: f32 = 0.25 * 0.0254;
const DEEP_PEN_M: f32 = 4.0 * 0.0254;

pub(crate) fn sweep_parts<'a>(parts: impl Iterator<Item = (&'a SharedShape, &'a Pose)>, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
    let half = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
    let ctr = [start[0] + (maxs[0] + mins[0]) * 0.5, start[1] + (maxs[1] + mins[1]) * 0.5, start[2] + (maxs[2] + mins[2]) * 0.5];
    let d = to_m(end) - to_m(start);
    let line = half[0] < 0.01 && half[1] < 0.01 && half[2] < 0.01;
    let cub = rapier3d::parry::shape::Cuboid::new(to_m([half[0].max(0.01), half[1].max(0.01), half[2].max(0.01)]));
    let pos1 = Pose::from_translation(to_m(ctr));
    let len_in = (d.length() * METERS_TO_INCHES).max(1e-6);
    let eps = 0.03125 / len_in;
    let mut best: Option<(f32, [f32; 3], bool)> = None;
    let sw_min = [start[0].min(end[0]) + mins[0], start[1].min(end[1]) + mins[1], start[2].min(end[2]) + mins[2]];
    let sw_max = [start[0].max(end[0]) + maxs[0], start[1].max(end[1]) + maxs[1], start[2].max(end[2]) + maxs[2]];
    let (amin, amax) = (to_m(sw_min), to_m(sw_max));
    let pad = 0.05;
    for (shape, pose) in parts {
        let bb = shape.compute_aabb(pose);
        if bb.maxs.x < amin.x - pad || bb.mins.x > amax.x + pad || bb.maxs.y < amin.y - pad || bb.mins.y > amax.y + pad || bb.maxs.z < amin.z - pad || bb.mins.z > amax.z + pad {
            continue;
        }
        if line {
            let len = d.length();
            if len < 1e-9 {
                if shape.contains_point(pose, to_m(ctr)) {
                    best = Some((0.0, [0.0; 3], true));
                }
                continue;
            }
            let ray = Ray::new(to_m(ctr), d / len);
            if let Some(hit) = shape.cast_ray_and_get_normal(pose, &ray, len, true) {
                let ss = hit.time_of_impact <= 0.0 && shape.contains_point(pose, to_m(ctr));
                let f = if ss { 0.0 } else { (hit.time_of_impact / len - eps).max(0.0) };
                if best.map(|b| f < b.0 || (ss && !b.2)).unwrap_or(true) {
                    best = Some((f, [hit.normal.x, hit.normal.y, hit.normal.z], ss));
                }
            }
            continue;
        }
        if let Some(hit) = super::sat::sweep_box_shape(&**shape, pose, pos1.translation, cub.half_extents, d) {
            match hit {
                Some(super::sat::SatHit::Start { depth, normal }) => {
                    let away = d.length_squared() > 1e-12 && normal.dot(d) >= -1e-4 * d.length();
                    if away || (depth < SHALLOW_PEN_M && d.length_squared() <= 1e-12) {
                        continue;
                    }
                    let solid = depth >= DEEP_PEN_M;
                    if best.map(|b| !b.2 && (solid || b.0 > 0.0)).unwrap_or(true) {
                        best = Some((0.0, [normal.x, normal.y, normal.z], solid));
                    }
                }
                Some(super::sat::SatHit::Hit { t, normal }) => {
                    let f = (t - eps).max(0.0);
                    if best.map(|b| f < b.0).unwrap_or(true) {
                        best = Some((f, [normal.x, normal.y, normal.z], false));
                    }
                }
                None => {}
            }
            continue;
        }
        if rapier3d::parry::query::intersection_test(&pos1, &cub, pose, &**shape).map(|r| r.intersecting).unwrap_or(false) {
            let mut n = [0.0f32, 0.0, 1.0];
            let mut solid = true;
            if let Ok(Some(c)) = rapier3d::parry::query::contact(&pos1, &cub, pose, &**shape, 0.0) {
                let nn = -c.normal1;
                n = [nn.x, nn.y, nn.z];
                let away = d.length_squared() > 1e-12 && nn.dot(d) >= -1e-4 * d.length();
                if away || (c.dist > -SHALLOW_PEN_M && d.length_squared() <= 1e-12) {
                    continue;
                }
                if c.dist > -DEEP_PEN_M {
                    solid = false;
                }
            }
            if best.map(|b| !b.2 && (solid || b.0 > 0.0)).unwrap_or(true) {
                best = Some((0.0, n, solid));
            }
            continue;
        }
        let opts = rapier3d::parry::query::ShapeCastOptions { max_time_of_impact: 1.0, target_distance: 0.0, stop_at_penetration: true, compute_impact_geometry_on_penetration: true };
        if let Ok(Some(hit)) = rapier3d::parry::query::cast_shapes(&pos1, d, &cub, pose, Vector::ZERO, &**shape, opts) {
            let pen = matches!(hit.status, rapier3d::parry::query::ShapeCastStatus::PenetratingOrWithinTargetDist);
            let ss = hit.time_of_impact <= 0.0 && pen;
            let mut n = [-hit.normal1.x, -hit.normal1.y, -hit.normal1.z];
            let mut ss = ss;
            if ss {
                if let Ok(Some(c)) = rapier3d::parry::query::contact(&pos1, &cub, pose, &**shape, 0.0) {
                    let nn = -c.normal1;
                    n = [nn.x, nn.y, nn.z];
                    let away = d.length_squared() > 1e-12 && nn.dot(d) >= -1e-4 * d.length();
                    if away || (c.dist > -SHALLOW_PEN_M && d.length_squared() <= 1e-12) {
                        continue;
                    }
                    if c.dist > -DEEP_PEN_M {
                        ss = false;
                    }
                }
            }
            let f = if ss { 0.0 } else { (hit.time_of_impact - eps).max(0.0) };
            if best.map(|b| f < b.0 || (ss && !b.2)).unwrap_or(true) {
                best = Some((f, n, ss));
            }
        }
    }
    best
}

pub(crate) fn player_groups() -> InteractionGroups {
    InteractionGroups::new(Group::GROUP_32, Group::ALL - Group::GROUP_32 - Group::GROUP_31, rapier3d::geometry::InteractionTestMode::And)
}

impl PhysWorld {
    pub fn contact_friction(&self, a: BodyId, b: BodyId) -> Option<f32> {
        let f = |id: BodyId| -> Option<f32> {
            let rb = self.world.bodies.get(id.0)?;
            let c = rb.colliders().first()?;
            self.world.colliders.get(*c).map(|c| c.friction())
        };
        let fa = f(a)?;
        let fb = f(b).unwrap_or(0.8);
        Some((fa * fb).max(0.0).sqrt())
    }

    pub fn set_additional_iterations(&mut self, id: BodyId, n: usize) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_additional_solver_iterations(n);
        }
    }

    pub fn body_hull(&self, id: BodyId) -> Option<BodyHull> {
        let rb = self.world.bodies.get(id.0)?;
        let mut parts = Vec::new();
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for c in rb.colliders() {
            let Some(co) = self.world.colliders.get(*c) else { continue };
            if !co.is_enabled() || co.is_sensor() {
                continue;
            }
            let a = co.compute_aabb();
            let (mn, mx) = (from_m(a.mins), from_m(a.maxs));
            for k in 0..3 {
                lo[k] = lo[k].min(mn[k]);
                hi[k] = hi[k].max(mx[k]);
            }
            parts.push((co.shared_shape().clone(), *co.position()));
        }
        if parts.is_empty() {
            return None;
        }
        Some(BodyHull { parts, mins: lo, maxs: hi })
    }

    pub fn add_player_shadow(&mut self, user_data: u32, pos: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mass: f32) -> Option<BodyId> {
        let rb = RigidBodyBuilder::dynamic()
            .pose(make_pose(pos, [0.0; 3]))
            .lock_rotations()
            .gravity_scale(0.0)
            .can_sleep(false)
            .user_data(user_data as u128)
            .build();
        let h = self.world.insert_body(rb);
        self.bodies.insert(h, BodyState { user_data, motion: MotionType::Dynamic, motion_enabled: true, collisions: true, mass, collision_events: true });
        self.player_collider(h, mins, maxs, mass);
        self.players.insert(
            h,
            PlayerCtl {
                target: pos,
                max_speed: [0.0; 3],
                secs: 0.0,
                ground: None,
                push_mass_limit: 350.0,
                push_speed_limit: 50.0,
                enabled: true,
                updated: false,
                desired: [0.0; 3],
                hull: (mins, maxs),
                touched: false,
                frozen: false,
            },
        );
        let e = self.extra_mut(h);
        *e = BodyExtra { radius: 40.0 * INCHES_TO_METERS, ..Default::default() };
        Some(BodyId(h))
    }

    fn player_collider(&mut self, h: RigidBodyHandle, mins: [f32; 3], maxs: [f32; 3], mass: f32) {
        let old: Vec<ColliderHandle> = self.world.bodies.get(h).map(|b| b.colliders().to_vec()).unwrap_or_default();
        for c in old {
            self.world.colliders.remove(c, &mut self.world.islands, &mut self.world.bodies, &mut self.world.soft_bodies, true);
        }
        let half = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
        let ctr = [(maxs[0] + mins[0]) * 0.5, (maxs[1] + mins[1]) * 0.5, (maxs[2] + mins[2]) * 0.5];
        let hm = to_m(half);
        let cb = ColliderBuilder::cuboid(hm.x, hm.y, hm.z)
            .translation(to_m(ctr))
            .mass(mass.max(1.0))
            .friction(0.0)
            .restitution(0.0)
            .friction_combine_rule(CoefficientCombineRule::Min)
            .restitution_combine_rule(CoefficientCombineRule::Min)
            .active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS)
            .collision_groups(player_groups())
            .user_data(self.surfaces.index_of("player") as u128);
        self.insert_collider(cb.build(), h);
    }

    pub fn is_player_shadow(&self, id: BodyId) -> bool {
        self.players.contains_key(&id.0)
    }

    pub fn set_player_hull(&mut self, id: BodyId, mins: [f32; 3], maxs: [f32; 3]) {
        let Some(c) = self.players.get_mut(&id.0) else { return };
        if c.hull == (mins, maxs) {
            return;
        }
        c.hull = (mins, maxs);
        let mass = self.bodies.get(&id.0).map(|b| b.mass).unwrap_or(85.0);
        self.player_collider(id.0, mins, maxs, mass);
    }

    pub fn set_player_enabled(&mut self, id: BodyId, enabled: bool) {
        let Some(c) = self.players.get_mut(&id.0) else { return };
        if c.enabled == enabled {
            return;
        }
        c.enabled = enabled;
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_linvel(Vector::ZERO, true);
            for co in b.colliders().to_vec() {
                if let Some(co) = self.world.colliders.get_mut(co) {
                    co.set_enabled(enabled);
                }
            }
        }
    }

    pub fn player_update(&mut self, id: BodyId, position: [f32; 3], velocity: [f32; 3], secs: f32, ground: Option<BodyId>) {
        let Some(c) = self.players.get_mut(&id.0) else { return };
        let vel = if velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2] <= 0.1 { [0.0; 3] } else { velocity };
        c.target = position;
        c.secs = secs.max(0.0);
        c.max_speed = [vel[0].abs(), vel[1].abs(), vel[2].abs()];
        c.ground = ground.map(|g| g.0);
        c.frozen = false;
        let cur = self.world.bodies.get(id.0).map(|b| from_m(b.translation())).unwrap_or(position);
        let d = [position[0] - cur[0], position[1] - cur[1], position[2] - cur[2]];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 24.0 * 24.0 {
            if let Some(b) = self.world.bodies.get_mut(id.0) {
                b.set_translation(to_m(position), true);
                b.set_linvel(Vector::ZERO, true);
            }
            c.frozen = true;
        }
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.wake_up(true);
        }
    }

    pub fn player_teleport(&mut self, id: BodyId, position: [f32; 3]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_translation(to_m(position), true);
            b.set_linvel(Vector::ZERO, true);
        }
        if let Some(c) = self.players.get_mut(&id.0) {
            c.target = position;
            c.secs = 0.0;
        }
    }

    pub fn player_shadow_state(&mut self, id: BodyId) -> Option<([f32; 3], [f32; 3], bool, bool, bool)> {
        let b = self.world.bodies.get(id.0)?;
        let pos = from_m(b.translation());
        let vel = from_m(b.linvel());
        let c = self.players.get_mut(&id.0)?;
        let r = (pos, vel, c.updated, c.touched, c.frozen);
        c.updated = false;
        c.touched = false;
        c.frozen = false;
        Some(r)
    }

    pub fn set_player_ignore(&mut self, id: BodyId, ignore: bool) {
        if ignore {
            if self.player_ignore.insert(id.0) {
                self.set_filter_hook(id.0);
            }
        } else {
            self.player_ignore.remove(&id.0);
        }
    }

    pub(super) fn set_filter_hook(&mut self, h: RigidBodyHandle) {
        let cs: Vec<ColliderHandle> = self.world.bodies.get(h).map(|b| b.colliders().to_vec()).unwrap_or_default();
        for c in cs {
            if let Some(co) = self.world.colliders.get_mut(c) {
                let hk = co.active_hooks() | ActiveHooks::FILTER_CONTACT_PAIRS;
                co.set_active_hooks(hk);
            }
        }
    }

    pub(super) fn apply_players(&mut self, dt: f32) {
        if self.players.is_empty() || dt <= 0.0 {
            return;
        }
        let keys: Vec<RigidBodyHandle> = self.players.keys().copied().collect();
        for h in keys {
            let Some(c) = self.players.get(&h).copied() else { continue };
            if !c.enabled {
                continue;
            }
            let base = match c.ground.and_then(|g| self.world.bodies.get(g)) {
                Some(g) if g.is_dynamic() || g.is_kinematic() => {
                    let p = self.world.bodies.get(h).map(|b| b.translation()).unwrap_or(Vector::ZERO);
                    g.velocity_at_point(p)
                }
                _ => Vector::ZERO,
            };
            let Some(b) = self.world.bodies.get_mut(h) else { continue };
            let cur = b.translation();
            let delta = to_m(c.target) - cur;
            let mut fraction = 1.0f32;
            if c.secs > 0.0 {
                fraction = (dt / c.secs).min(1.0);
            }
            let scale = fraction / dt;
            let mut speed = b.linvel() - base;
            if speed.length_squared() < 1e-6 {
                speed = Vector::ZERO;
            }
            let mut acc = delta * scale - speed;
            let ms = to_m(c.max_speed);
            for i in 0..3 {
                let m = ms[i];
                if acc[i].abs() >= m {
                    acc[i] = if acc[i] < 0.0 { -m } else { m };
                }
            }
            let mut v = speed + acc + base;
            if c.max_speed[2] == 0.0 {
                let need = delta.z / dt;
                let rel = v.z - base.z;
                v.z = base.z + rel.clamp(need.min(0.0), need.max(0.0));
            }
            b.set_linvel(v, true);
            if let Some(cm) = self.players.get_mut(&h) {
                cm.secs = (cm.secs - dt).max(0.0);
                cm.desired = from_m(v);
                cm.updated = true;
            }
        }
    }

    pub(super) fn player_pushes(&mut self, dt: f32) {
        if self.players.is_empty() {
            return;
        }
        let g = self.world.gravity;
        let keys: Vec<RigidBodyHandle> = self.players.keys().copied().collect();
        for h in keys {
            let Some(c) = self.players.get(&h).copied() else { continue };
            if !c.enabled {
                continue;
            }
            let Some(b) = self.world.bodies.get(h) else { continue };
            let mass = self.bodies.get(&h).map(|s| s.mass).unwrap_or(85.0);
            let mut imps: Vec<(RigidBodyHandle, Vector, Vector)> = Vec::new();
            let mut clamps: Vec<(RigidBodyHandle, Vector, f32)> = Vec::new();
            let shadow_v = b.linvel();
            let push_limit = c.push_speed_limit * INCHES_TO_METERS;
            let mut touched = false;
            for &co in b.colliders() {
                for cpair in self.world.narrow_phase.contact_pairs_with(co) {
                    let Some(pair) = cpair.rigid() else { continue };
                    if !pair.has_any_active_contact() {
                        continue;
                    }
                    let (Some(c1), Some(c2)) = (self.world.colliders.get(cpair.collider1), self.world.colliders.get(cpair.collider2)) else { continue };
                    let (Some(p1), Some(p2)) = (c1.parent(), c2.parent()) else { continue };
                    let flip = p1 != h;
                    let other = if flip { p1 } else { p2 };
                    if self.players.contains_key(&other) {
                        continue;
                    }
                    let Some(ob) = self.world.bodies.get(other) else { continue };
                    if !ob.is_dynamic() {
                        continue;
                    }
                    touched = true;
                    for m in &pair.manifolds {
                        let n = if flip { -m.data.normal } else { m.data.normal };
                        let Some(pt) = m.points.iter().min_by(|a, b| a.dist.partial_cmp(&b.dist).unwrap_or(std::cmp::Ordering::Equal)) else { continue };
                        if pt.dist > 0.01 {
                            continue;
                        }
                        let wp = c1.position() * pt.local_p1;
                        if c.ground == Some(other) && n.z < -0.7 {
                            let w = g * (mass * dt);
                            imps.push((other, w, wp));
                            continue;
                        }
                        let limit = shadow_v.dot(n).max(0.0) + push_limit;
                        let vn = ob.linvel().dot(n);
                        if vn > limit {
                            clamps.push((other, n, vn - limit));
                        }
                    }
                }
            }
            for (o, imp, p) in imps {
                if let Some(ob) = self.world.bodies.get_mut(o) {
                    ob.apply_impulse_at_point(imp, p, true);
                }
            }
            for (o, n, excess) in clamps {
                if let Some(ob) = self.world.bodies.get_mut(o) {
                    let v = ob.linvel() - n * excess;
                    ob.set_linvel(v, true);
                }
            }
            if touched {
                if let Some(cm) = self.players.get_mut(&h) {
                    cm.touched = true;
                }
            }
        }
    }
}
