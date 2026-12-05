use super::*;

#[derive(Debug, Clone, Copy)]
pub struct RagdollJoint {
    pub child: BodyId,
    pub parent: BodyId,
    pub parent_frame_pos: [f32; 3],
    pub parent_frame_quat: [f32; 4],
    pub min_deg: [f32; 3],
    pub max_deg: [f32; 3],
    pub friction: [f32; 3],
    pub user_data: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct BodyHit {
    pub body: BodyId,
    pub fraction: f32,
    pub pos: [f32; 3],
    pub normal: [f32; 3],
}

fn quat(q: [f32; 4]) -> Rotation {
    Rotation::from_xyzw(q[0], q[1], q[2], q[3]).normalize()
}

impl PhysWorld {
    pub fn body_local_com(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| from_m(b.mass_properties().local_mprops.local_com))
    }

    pub fn body_inertia_si(&self, id: BodyId) -> Option<[f32; 3]> {
        self.world.bodies.get(id.0).map(|b| {
            let i = b.mass_properties().local_mprops.principal_inertia();
            [i.x, i.y, i.z]
        })
    }

    pub fn set_pos_quat(&mut self, id: BodyId, pos: [f32; 3], rot: [f32; 4]) {
        if let Some(b) = self.world.bodies.get_mut(id.0) {
            b.set_position(Pose::from_parts(to_m(pos), quat(rot)), true);
        }
    }

    pub fn add_ragdoll_joint(&mut self, j: RagdollJoint) -> Option<ConstraintId> {
        let mut locked = JointAxesMask::LIN_AXES;
        let axes = [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ];
        let masks = [JointAxesMask::ANG_X, JointAxesMask::ANG_Y, JointAxesMask::ANG_Z];
        for k in 0..3 {
            if j.min_deg[k] == j.max_deg[k] {
                locked |= masks[k];
            }
        }
        let frame_parent = Pose::from_parts(to_m(j.parent_frame_pos), quat(j.parent_frame_quat));
        let mut joint = GenericJointBuilder::new(locked).local_frame1(frame_parent).local_frame2(Pose::IDENTITY).build();
        for k in 0..3 {
            if j.min_deg[k] != j.max_deg[k] {
                let (lo, hi) = (j.min_deg[k].min(j.max_deg[k]), j.min_deg[k].max(j.max_deg[k]));
                joint.set_limits(axes[k], [lo * DEG, hi * DEG]);
                if j.friction[k] > 0.0 {
                    let t = j.friction[k] * INCHES_TO_METERS * INCHES_TO_METERS;
                    joint.set_motor_model(axes[k], MotorModel::ForceBased);
                    joint.set_motor_velocity(axes[k], 0.0, 1.0e3);
                    joint.set_motor_max_force(axes[k], t);
                }
            }
        }
        let params = ConstraintParams { force_limit: 0.0, torque_limit: 0.0, nocollide: false, user_data: j.user_data };
        self.insert_joint(ConstraintKind::BallSocket, j.parent, j.child, joint, params)
    }

    pub fn raycast_bodies(&self, start: [f32; 3], end: [f32; 3], bodies: &[BodyId]) -> Option<BodyHit> {
        let s = to_m(start);
        let d = to_m(end) - s;
        let len = d.length();
        if len < 1e-9 {
            return None;
        }
        let ray = Ray::new(s, d / len);
        let mut best: Option<BodyHit> = None;
        for b in bodies {
            let Some(rb) = self.world.bodies.get(b.0) else { continue };
            for c in rb.colliders() {
                let Some(co) = self.world.colliders.get(*c) else { continue };
                if let Some(hit) = co.shape().cast_ray_and_get_normal(co.position(), &ray, len, true) {
                    let f = hit.time_of_impact / len;
                    if best.map(|x| f < x.fraction).unwrap_or(true) {
                        best = Some(BodyHit { body: *b, fraction: f, pos: from_m(ray.point_at(hit.time_of_impact)), normal: [hit.normal.x, hit.normal.y, hit.normal.z] });
                    }
                }
            }
        }
        best
    }

    pub fn sweep_box_body(&self, id: BodyId, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
        let rb = self.world.bodies.get(id.0)?;
        let half = [(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5];
        let ctr = [start[0] + (maxs[0] + mins[0]) * 0.5, start[1] + (maxs[1] + mins[1]) * 0.5, start[2] + (maxs[2] + mins[2]) * 0.5];
        let d = to_m(end) - to_m(start);
        let line = half[0] < 0.01 && half[1] < 0.01 && half[2] < 0.01;
        let cub = rapier3d::parry::shape::Cuboid::new(to_m([half[0].max(0.01), half[1].max(0.01), half[2].max(0.01)]));
        let pos1 = Pose::from_translation(to_m(ctr));
        let mut best: Option<(f32, [f32; 3], bool)> = None;
        let o = to_m(ctr);
        let hm = to_m(half) + Vector::splat(0.03);
        for c in rb.colliders() {
            let Some(co) = self.world.colliders.get(*c) else { continue };
            let bb = co.compute_aabb();
            if !seg_hits_box(o, d, bb.mins - hm, bb.maxs + hm) {
                continue;
            }
            if line {
                let len = d.length();
                if len < 1e-9 {
                    continue;
                }
                let ray = Ray::new(to_m(ctr), d / len);
                if let Some(hit) = co.shape().cast_ray_and_get_normal(co.position(), &ray, len, true) {
                    let f = hit.time_of_impact / len;
                    let ss = hit.time_of_impact <= 0.0 && co.shape().contains_point(co.position(), to_m(ctr));
                    if best.map(|b| f < b.0).unwrap_or(true) {
                        best = Some((f, [hit.normal.x, hit.normal.y, hit.normal.z], ss));
                    }
                }
                continue;
            }
            if let Some(h) = super::sat::Hull::from_shape(co.shape(), co.position()) {
                match h.sweep_box(pos1.translation, cub.half_extents, d) {
                    Some(super::sat::SatHit::Start { depth, normal }) => {
                        if !(depth < 0.001 && d.length_squared() > 1e-12 && normal.dot(d) >= 0.0) {
                            best = Some((0.0, [normal.x, normal.y, normal.z], true));
                        }
                    }
                    Some(super::sat::SatHit::Hit { t, normal }) => {
                        if best.map(|b| t < b.0).unwrap_or(true) {
                            best = Some((t, [normal.x, normal.y, normal.z], false));
                        }
                    }
                    None => {}
                }
                continue;
            }
            if rapier3d::parry::query::intersection_test(&pos1, &cub, co.position(), co.shape()).map(|r| r.intersecting).unwrap_or(false) {
                let mut n = [0.0f32, 0.0, 1.0];
                let mut skip = false;
                if let Ok(Some(c)) = rapier3d::parry::query::contact(&pos1, &cub, co.position(), co.shape(), 0.0) {
                    let nn = -c.normal1;
                    if c.dist > -0.001 && d.length_squared() > 1e-12 && nn.dot(d) >= 0.0 {
                        skip = true;
                    }
                    n = [nn.x, nn.y, nn.z];
                }
                if !skip {
                    best = Some((0.0, n, true));
                }
                continue;
            }
            let opts = rapier3d::parry::query::ShapeCastOptions { max_time_of_impact: 1.0, target_distance: 0.0, stop_at_penetration: true, compute_impact_geometry_on_penetration: true };
            if let Ok(Some(hit)) = rapier3d::parry::query::cast_shapes(&pos1, d, &cub, co.position(), Vector::ZERO, co.shape(), opts) {
                let f = hit.time_of_impact;
                let ss = f <= 0.0 && matches!(hit.status, rapier3d::parry::query::ShapeCastStatus::PenetratingOrWithinTargetDist);
                let n = [-hit.normal1.x, -hit.normal1.y, -hit.normal1.z];
                if best.map(|b| f < b.0).unwrap_or(true) {
                    best = Some((f, n, ss));
                }
            }
        }
        best
    }

    pub fn body_world_aabb(&self, id: BodyId) -> Option<([f32; 3], [f32; 3])> {
        self.get_aabb(id)
    }
}

fn seg_hits_box(o: Vector, d: Vector, mn: Vector, mx: Vector) -> bool {
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    for (oo, dd, lo, hi) in [(o.x, d.x, mn.x, mx.x), (o.y, d.y, mn.y, mx.y), (o.z, d.z, mn.z, mx.z)] {
        if dd.abs() < 1e-12 {
            if oo < lo || oo > hi {
                return false;
            }
            continue;
        }
        let inv = 1.0 / dd;
        let (mut a, mut b) = ((lo - oo) * inv, (hi - oo) * inv);
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        t0 = t0.max(a);
        t1 = t1.min(b);
        if t0 > t1 {
            return false;
        }
    }
    true
}
