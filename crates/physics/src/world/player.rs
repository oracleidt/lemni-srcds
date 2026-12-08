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
    stationary: bool,
    on_ground: bool,
}

#[derive(Clone)]
pub struct BodyHull {
    parts: Vec<(SharedShape, Pose)>,
    model_trace: bool,
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
}

impl BodyHull {
    pub fn sweep(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
        sweep_parts(self.parts.iter().map(|(s, p)| (s, p)), start, end, mins, maxs, self.model_trace && start == end)
    }
}

const SHALLOW_PEN_M: f32 = 0.25 * 0.0254;
const DEEP_PEN_M: f32 = 4.0 * 0.0254;

fn sweep_parts<'a>(parts: impl Iterator<Item = (&'a SharedShape, &'a Pose)>, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3], strict_start: bool) -> Option<(f32, [f32; 3], bool)> {
    let half = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
    let ctr = [start[0] + (maxs[0] + mins[0]) * 0.5, start[1] + (maxs[1] + mins[1]) * 0.5, start[2] + (maxs[2] + mins[2]) * 0.5];
    let d = to_m(end) - to_m(start);
    let line = half[0] < 0.01 && half[1] < 0.01 && half[2] < 0.01;
    let shallow_pen = if strict_start { 0.0 } else { SHALLOW_PEN_M };
    let deep_pen = if strict_start { 0.0 } else { DEEP_PEN_M };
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
                    if away || (depth < shallow_pen && d.length_squared() <= 1e-12) {
                        continue;
                    }
                    let solid = depth >= deep_pen;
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
                if away || (c.dist > -shallow_pen && d.length_squared() <= 1e-12) {
                    continue;
                }
                if c.dist > -deep_pen {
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
                    if away || (c.dist > -shallow_pen && d.length_squared() <= 1e-12) {
                        continue;
                    }
                    if c.dist > -deep_pen {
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

const PLAYER_PENETRATION_DEPTH: f32 = 2.0;

fn side_overlap_normal(manifolds: &[ContactManifold], flip: bool) -> Option<(Vector, f32)> {
    manifolds.iter()
        .filter(|m| m.data.normal.z.abs() < 0.7)
        .flat_map(|m| m.points.iter().filter(|pt| pt.dist < 0.0).map(move |p| (m.data.normal, p.dist)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(n, depth)| (if flip { -n } else { n }, depth))
}

fn grounded_overlap_axis(separation: Vector, normal: Vector) -> (Vector, f32) {
    let side = Vector::new(normal.x, normal.y, 0.0).normalize_or_zero();
    let projected = side * separation.dot(side).max(0.0) + Vector::Z * separation.z;
    let length = projected.length();
    (projected / length.max(f32::EPSILON), length)
}

fn sphere_body(colliders: &ColliderSet, body: &RigidBody) -> bool {
    let [collider] = body.colliders() else { return false };
    colliders.get(*collider).is_some_and(|c| c.shape().as_ball().is_some())
}

struct OverlapImpulse {
    other: RigidBodyHandle,
    impulse: Vector,
    depth: f32,
}

fn queue_overlap_impulse(impulses: &mut Vec<OverlapImpulse>, start: usize, compound: bool, candidate: OverlapImpulse) {
    if compound {
        if let Some(previous) = impulses[start..].iter_mut().find(|impulse| impulse.other == candidate.other) {
            if candidate.depth < previous.depth {
                *previous = candidate;
            }
            return;
        }
    }
    impulses.push(candidate);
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

    pub fn is_sphere_body(&self, id: BodyId) -> bool {
        let Some(body) = self.world.bodies.get(id.0) else { return false };
        sphere_body(&self.world.colliders, body)
    }

    pub fn body_hull_for_shape(&self, id: BodyId, shape: &CollisionShape) -> Option<BodyHull> {
        let pose = *self.world.bodies.get(id.0)?.position();
        let shape = shape.shared()?;
        let aabb = shape.compute_aabb(&pose);
        Some(BodyHull { parts: vec![(shape, pose)], model_trace: true, mins: from_m(aabb.mins), maxs: from_m(aabb.maxs) })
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
        Some(BodyHull { parts, model_trace: false, mins: lo, maxs: hi })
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
                stationary: true,
                on_ground: false,
            },
        );
        let surface = self.surfaces.index_of("player");
        *self.extra_mut(h) = BodyExtra { radius: 40.0 * INCHES_TO_METERS, surface, ..Default::default() };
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
        if let Some(s) = self.bodies.get_mut(&id.0) {
            s.collisions = enabled;
        }
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_linvel(Vector::ZERO, true);
            for co in b.colliders().to_vec() {
                if let Some(co) = self.world.colliders.get_mut(co) {
                    co.set_enabled(enabled);
                }
            }
        }
    }

    pub fn player_update(&mut self, id: BodyId, position: [f32; 3], velocity: [f32; 3], secs: f32, ground: Option<BodyId>, stationary: bool, on_ground: bool) {
        let Some(c) = self.players.get_mut(&id.0) else { return };
        let vel = if velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2] <= 0.1 { [0.0; 3] } else { velocity };
        c.target = position;
        c.secs = secs.max(0.0);
        c.max_speed = [vel[0].abs(), vel[1].abs(), vel[2].abs()];
        c.ground = ground.map(|g| g.0);
        c.stationary = stationary;
        c.on_ground = on_ground;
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
            let Some(b) = self.world.bodies.get(h) else { continue };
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
            let mut prediction = 0.0;
            if c.on_ground && !c.stationary {
                v = self.clip_player_push(b, &c, v);
                prediction = (v.x * v.x + v.y * v.y).sqrt() * dt;
            }
            if let Some(b) = self.world.bodies.get_mut(h) {
                b.set_soft_ccd_prediction(prediction);
                b.set_linvel(v, true);
            }
            if let Some(cm) = self.players.get_mut(&h) {
                cm.secs = (cm.secs - dt).max(0.0);
                cm.desired = from_m(v);
                cm.updated = true;
            }
        }
    }

    fn clip_player_push(&self, body: &RigidBody, ctl: &PlayerCtl, velocity: Vector) -> Vector {
        let mut limit = ctl.push_speed_limit * INCHES_TO_METERS;
        let mut normals = [Vector::ZERO; 8];
        let mut count = 0;
        let mass_step = body.mass() * self.substep_dt.max(1e-4);
        let contact_error = self.world.integration_parameters.allowed_linear_error();
        for &collider in body.colliders() {
            let Some(shadow) = self.world.colliders.get(collider) else { continue };
            for pair in self.world.narrow_phase.contact_pairs_with(collider) {
                let Some(rigid) = pair.rigid() else { continue };
                if !rigid.has_any_active_contact() {
                    continue;
                }
                let flipped = pair.collider1 != collider;
                let other = if flipped { pair.collider1 } else { pair.collider2 };
                let Some(other) = self.world.colliders.get(other) else { continue };
                let Some(other_handle) = other.parent() else { continue };
                let contact_gap = shadow.contact_skin() + other.contact_skin() + contact_error;
                if self.players.contains_key(&other_handle) {
                    continue;
                }
                let Some(other_body) = self.world.bodies.get(other_handle) else { continue };
                for manifold in &rigid.manifolds {
                    let normal = if flipped { -manifold.data.normal } else { manifold.data.normal };
                    if normal.z <= -0.99 {
                        continue;
                    }
                    let Some(impulse) = manifold.points.iter().filter(|point| point.dist <= contact_gap || point.data.impulse > 0.0)
                        .map(|point| point.data.impulse).reduce(f32::max) else { continue };
                    if !other_body.is_dynamic() || other_body.mass() > ctl.push_mass_limit {
                        limit = 0.0;
                    }
                    if velocity.dot(normal) + impulse / mass_step > limit
                        && count < normals.len() && normals[..count].iter().all(|n| n.dot(normal) <= 0.99)
                    {
                        normals[count] = normal;
                        count += 1;
                    }
                }
            }
        }
        match &normals[..count] {
            [normal] => velocity - *normal * (velocity.dot(*normal) - limit).max(0.0),
            [first, second] => {
                let axis = first.cross(*second);
                axis * velocity.dot(axis)
            }
            many if many.iter().any(|&normal| velocity.dot(normal) > 0.0) => Vector::ZERO,
            _ => velocity,
        }
    }

    pub(super) fn update_player_penetration(&mut self) {
        if self.players.is_empty() {
            self.player_pen.clear();
            return;
        }
        let deep = PLAYER_PENETRATION_DEPTH * INCHES_TO_METERS;
        let mut found = Vec::new();
        for (&handle, ctl) in &self.players {
            if !ctl.enabled {
                continue;
            }
            let Some(shadow) = self.world.bodies.get(handle) else { continue };
            for &collider in shadow.colliders() {
                for pair in self.world.narrow_phase.contact_pairs_with(collider) {
                    let Some(rigid) = pair.rigid() else { continue };
                    let other_collider = if pair.collider1 != collider { pair.collider1 } else { pair.collider2 };
                    let Some(other) = self.world.colliders.get(other_collider).and_then(|c| c.parent()) else { continue };
                    if self.players.contains_key(&other) || !self.world.bodies.get(other).is_some_and(|b| b.is_dynamic()) {
                        continue;
                    }
                    let depth = rigid.manifolds.iter().flat_map(|m| m.points.iter()).map(|pt| -pt.dist).fold(0.0f32, f32::max);
                    if depth > deep {
                        found.push(super::ordered(handle, other));
                    }
                }
            }
        }
        self.player_pen.extend(found);
        if self.player_pen.is_empty() {
            return;
        }
        let pairs: Vec<_> = self.player_pen.iter().copied().collect();
        for (a, b) in pairs {
            let (Some(ba), Some(bb)) = (self.world.bodies.get(a), self.world.bodies.get(b)) else {
                self.player_pen.remove(&(a, b));
                continue;
            };
            let overlapping = ba.colliders().iter().filter_map(|&c| self.world.colliders.get(c)).any(|ca| {
                bb.colliders().iter().filter_map(|&c| self.world.colliders.get(c)).any(|cb| {
                    matches!(rapier3d::parry::query::contact(ca.position(), ca.shape(), cb.position(), cb.shape(), 0.0), Ok(Some(c)) if c.dist < 0.0)
                })
            });
            if !overlapping {
                self.player_pen.remove(&(a, b));
            }
        }
    }

    pub(super) fn apply_grounded_overlap_impulses(
        players: &HashMap<RigidBodyHandle, PlayerCtl>,
        bodies: &mut RigidBodySet,
        colliders: &ColliderSet,
        narrow_phase: &NarrowPhase,
        tick_fraction: f32,
    ) {
        let mut impulses = Vec::new();
        for (&handle, ctl) in players {
            if !(ctl.enabled && ctl.stationary && ctl.on_ground) {
                continue;
            }
            let Some(shadow) = bodies.get(handle) else { continue };
            let mass = shadow.mass();
            let first_impulse = impulses.len();
            for &collider in shadow.colliders() {
                for pair in narrow_phase.contact_pairs_with(collider) {
                    let Some(rigid) = pair.rigid() else { continue };
                    if !rigid.has_any_active_contact() {
                        continue;
                    }
                    let flip = pair.collider1 != collider;
                    let other_collider = if flip { pair.collider1 } else { pair.collider2 };
                    let Some(other) = colliders.get(other_collider).and_then(|c| c.parent()) else { continue };
                    if ctl.ground == Some(other) || players.contains_key(&other) {
                        continue;
                    }
                    let Some(prop) = bodies.get(other) else { continue };
                    if !prop.is_dynamic() || sphere_body(colliders, prop) {
                        continue;
                    }
                    let Some((normal, depth)) = side_overlap_normal(&rigid.manifolds, flip) else { continue };
                    let separation = (prop.center_of_mass() - shadow.center_of_mass()).normalize_or_zero();
                    let (axis, projection) = grounded_overlap_axis(separation, normal);
                    let prop_mass = prop.mass();
                    let reduced_mass = mass * prop_mass / (mass + prop_mass);
                    let impulse = axis * (ctl.push_speed_limit * INCHES_TO_METERS * projection * reduced_mass * tick_fraction);
                    if impulse != Vector::ZERO {
                        let compound = shadow.colliders().len() > 1 || prop.colliders().len() > 1;
                        queue_overlap_impulse(&mut impulses, first_impulse, compound, OverlapImpulse { other, impulse, depth });
                    }
                }
            }
        }
        for contact in impulses {
            if let Some(prop) = bodies.get_mut(contact.other) {
                prop.apply_impulse(contact.impulse, true);
            }
        }
    }

    pub(super) fn player_pushes(&mut self, dt: f32, tick_fraction: f32) {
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
            let mut grounded_recoils = Vec::new();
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
                    if c.stationary && c.ground != Some(other) {
                        if let Some((normal, depth)) = side_overlap_normal(&pair.manifolds, flip) {
                            if c.on_ground && self.is_sphere_body(BodyId(other)) {
                                continue;
                            }
                            let separation = (ob.center_of_mass() - b.center_of_mass()).normalize_or_zero();
                            let (axis, projection) = if c.on_ground {
                                grounded_overlap_axis(separation, normal)
                            } else {
                                (separation, 1.0)
                            };
                            let object_mass = ob.mass();
                            let reduced_mass = mass * object_mass / (mass + object_mass);
                            let desired = push_limit * projection * reduced_mass * tick_fraction;
                            let push = if c.on_ground {
                                0.0
                            } else {
                                let before = self.extra(other).filter(|e| e.pre_stamp == self.step_id).map_or(Vector::ZERO, |e| e.pre_lin);
                                let free_velocity = before + g * (ob.gravity_scale() * dt);
                                let resolved = (ob.linvel() - free_velocity).dot(axis).max(0.0);
                                (desired - resolved * object_mass).max(0.0)
                            };
                            if push > 0.0 {
                                imps.push((other, axis * push, ob.center_of_mass()));
                            }
                            let recoil = if c.on_ground {
                                let support_v = c.ground.and_then(|ground| self.world.bodies.get(ground))
                                    .map_or(Vector::ZERO, |support| support.velocity_at_point(b.translation()));
                                let target = -axis * desired;
                                let deficit = target - (shadow_v - support_v) * mass;
                                let side = Vector::new(axis.x, axis.y, 0.0).normalize_or_zero();
                                let vertical = if target.z > 0.0 {
                                    deficit.z.max(0.0)
                                } else if target.z < 0.0 {
                                    deficit.z.min(0.0)
                                } else {
                                    0.0
                                };
                                side * deficit.dot(side).min(0.0) + Vector::Z * vertical
                            } else {
                                -axis * push
                            };
                            if recoil != Vector::ZERO {
                                if c.on_ground {
                                    let compound = b.colliders().len() > 1 || ob.colliders().len() > 1;
                                    queue_overlap_impulse(&mut grounded_recoils, 0, compound, OverlapImpulse { other, impulse: recoil, depth });
                                } else {
                                    imps.push((h, recoil, b.center_of_mass()));
                                }
                            }
                            continue;
                        }
                    }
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
            let shadow_center = b.center_of_mass();
            for recoil in grounded_recoils {
                imps.push((h, recoil.impulse, shadow_center));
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
