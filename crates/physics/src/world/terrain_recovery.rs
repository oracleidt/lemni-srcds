use super::{HashMap, HashSet, PhysWorld};
use rapier3d::parry::query::contact;
use rapier3d::parry::shape::Shape;
use rapier3d::prelude::*;

const RECOVERY_GRAVITY_SCALE: f32 = 4.0;
const RECOVERY_SPEED: f32 = 50.0 * 0.0254;
const RECOVERY_STEPS: u8 = 2;
const PENETRATION_CLEAR_DELAY: f32 = 1.0;

struct EmbeddedBody {
    normal: Vector,
    age: u8,
    recovering: bool,
}

#[derive(Default)]
pub(super) struct TerrainRecovery {
    moved: HashSet<RigidBodyHandle>,
    embedded: HashMap<RigidBodyHandle, EmbeddedBody>,
}

impl TerrainRecovery {
    pub(super) fn position_changed(&mut self, body: RigidBodyHandle) {
        self.moved.insert(body);
    }

    pub(super) fn remove(&mut self, body: RigidBodyHandle) {
        self.moved.remove(&body);
        self.embedded.remove(&body);
    }

    pub(super) fn contains(&self, body: RigidBodyHandle) -> bool {
        self.embedded.contains_key(&body)
    }

    fn recovering(&self, body: RigidBodyHandle) -> bool {
        self.embedded.get(&body).is_some_and(|embed| embed.recovering)
    }

    pub(super) fn filters(&self, a: RigidBodyHandle, b: RigidBodyHandle, world: RigidBodyHandle) -> bool {
        (a == world && self.recovering(b)) || (b == world && self.recovering(a))
    }

    pub(super) fn apply_impulses(&mut self, world: &mut PhysicsWorld, dt: f32) {
        let speed = world.gravity.length() * RECOVERY_GRAVITY_SCALE * dt;
        for (&handle, embed) in &mut self.embedded {
            if embed.recovering && embed.age > 0 && speed > 0.0 {
                if let Some(body) = world.bodies.get_mut(handle).filter(|body| body.is_dynamic()) {
                    let vn = body.linvel().dot(embed.normal).max(0.0);
                    let target = if embed.age > RECOVERY_STEPS { RECOVERY_SPEED } else { (vn + speed).min(RECOVERY_SPEED.max(vn)) };
                    body.set_linvel(embed.normal * target, true);
                }
            }
            embed.age = embed.age.saturating_add(1);
        }
    }
}

impl PhysWorld {
    pub fn is_terrain_penetrating(&self, body: super::BodyId) -> bool {
        self.terrain_recovery.contains(body.0)
            || self.extra(body.0).is_some_and(|extra| extra.terrain_penetration_until > self.sim_time)
    }

    pub(super) fn update_terrain_recovery(&mut self, dt: f32) {
        if self.terrain_recovery.moved.is_empty() && self.terrain_recovery.embedded.is_empty() {
            return;
        }
        let recovery_speed = self.world.gravity.length() * RECOVERY_GRAVITY_SCALE * dt;
        let moved: Vec<_> = self.terrain_recovery.moved.drain().collect();
        for handle in moved {
            let was_embedded = self.terrain_recovery.contains(handle);
            if let Some(normal) = self.embedded_surface(handle) {
                let velocity = self.world.bodies.get(handle).map(|body| body.linvel()).unwrap_or(Vector::ZERO);
                let inward = -velocity.dot(normal);
                let recovering = inward <= recovery_speed || velocity.length_squared() > 2.0 * inward * inward;
                self.terrain_recovery.embedded.insert(handle, EmbeddedBody { normal, age: 0, recovering });
            } else if was_embedded {
                self.clear_terrain_recovery(handle);
            }
            if !was_embedded && self.terrain_recovery.contains(handle) {
                self.refresh_collider_flags(handle);
            }
        }
        let handles: Vec<_> = self.terrain_recovery.embedded.keys().copied().collect();
        let mut cleared = Vec::new();
        for handle in handles {
            match self.embedded_surface(handle) {
                Some(normal) => {
                    if let Some(embed) = self.terrain_recovery.embedded.get_mut(&handle) {
                        embed.normal = normal;
                    }
                }
                None => {
                    if self.terrain_recovery.embedded.get(&handle).is_some_and(|embed| embed.age > RECOVERY_STEPS) {
                        cleared.push(handle);
                    }
                }
            }
        }
        for handle in cleared {
            self.clear_terrain_recovery(handle);
        }
    }

    fn clear_terrain_recovery(&mut self, handle: RigidBodyHandle) {
        self.terrain_recovery.embedded.remove(&handle);
        self.extra_mut(handle).terrain_penetration_until = self.sim_time + PENETRATION_CLEAR_DELAY;
        self.refresh_collider_flags(handle);
    }

    fn embedded_surface(&self, handle: RigidBodyHandle) -> Option<Vector> {
        let body = self.world.bodies.get(handle)?;
        if !body.is_dynamic() || self.world_colliders.is_empty() || self.wheels.contains_key(&handle)
            || self.has_nocollide(super::BodyId(handle), self.world_body())
            || self.cgroup.get(&handle).is_some_and(|g| *g == 10)
            || self.world.impulse_joints.attached_joints(handle).next().is_some()
        {
            return None;
        }
        let is_world = |h: ColliderHandle, collider: &Collider| collider.parent() == Some(self.world_body) && !self.brush_colliders.contains(&h);
        let filter = QueryFilter::default().predicate(&is_world);
        let parts: Vec<(Pose, &Collider)> = body.colliders().iter().filter_map(|&id| self.world.colliders.get(id))
            .filter(|collider| collider.is_enabled() && !collider.is_sensor() && polyhedral(collider.shape()))
            .map(|collider| (*body.position() * collider.position_wrt_parent().copied().unwrap_or(Pose::IDENTITY), collider))
            .collect();
        let mut surfaces: Vec<(f32, Vector)> = Vec::new();
        let mut solid: Vec<Vector> = Vec::new();
        for (pose, collider) in &parts {
            surfaces.extend(self.world.intersect_shape(*pose, collider.shape(), filter).flat_map(|(_, surface)| overlap_normals(*pose, collider.shape(), surface)));
            let bounds = collider.shape().compute_aabb(pose);
            for i in self.recovery_hulls_near(&bounds) {
                let hull = &self.recovery_hulls[i as usize].1;
                if let Ok(Some(hit)) = contact(pose, collider.shape(), &Pose::IDENTITY, hull.as_ref(), 0.0) {
                    if hit.dist < 0.0 && !solid.iter().any(|n| n.dot(hit.normal2) > 0.999) {
                        solid.push(hit.normal2);
                    }
                }
            }
        }
        if !solid.is_empty() {
            let mut candidates = solid.clone();
            if !candidates.iter().any(|n| n.z > 0.999) {
                candidates.push(Vector::Z);
            }
            for (_, n) in &surfaces {
                if !candidates.iter().any(|c| c.dot(*n) > 0.999) {
                    candidates.push(*n);
                }
            }
            let base = candidates.len();
            for i in 0..base {
                for j in i + 1..base {
                    let s = candidates[i] + candidates[j];
                    if s.length_squared() > 1e-4 {
                        let s = s.normalize();
                        if !candidates.iter().any(|c| c.dot(s) > 0.999) {
                            candidates.push(s);
                        }
                    }
                }
            }
            return candidates.into_iter()
                .map(|dir| (self.solid_exit_distance(&parts, dir), dir))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(b.1.z.total_cmp(&a.1.z)))
                .map(|(_, dir)| dir);
        }
        surfaces.into_iter()
            .fold(Vec::<(f32, Vector)>::new(), |mut acc, (depth, normal)| {
                match acc.iter_mut().find(|(_, n)| n.dot(normal) > 0.999) {
                    Some(e) => e.0 = e.0.max(depth),
                    None => acc.push((depth, normal)),
                }
                acc
            })
            .into_iter()
            .fold(None::<Vector>, |sum, (depth, normal)| Some(sum.unwrap_or(Vector::ZERO) + normal * depth.max(1e-4)))
            .and_then(|sum| (sum.length_squared() > 1e-12).then(|| sum.normalize()))
    }

    fn solid_exit_distance(&self, parts: &[(Pose, &Collider)], dir: Vector) -> f32 {
        let mut travel = 0.0f32;
        for _ in 0..6 {
            let mut need = travel;
            for (pose, collider) in parts {
                let moved = Pose::from_translation(dir * travel) * *pose;
                let bounds = collider.shape().compute_aabb(&moved);
                let Some(low) = lowest_along(collider.shape(), &moved, dir) else { continue };
                for i in self.recovery_hulls_near(&bounds) {
                    let hull = &self.recovery_hulls[i as usize].1;
                    let overlapping = matches!(contact(&moved, collider.shape(), &Pose::IDENTITY, hull.as_ref(), 0.0), Ok(Some(hit)) if hit.dist < 0.0);
                    if !overlapping {
                        continue;
                    }
                    let far = 4096.0 * crate::INCHES_TO_METERS;
                    let start = Pose::from_translation(dir * far) * moved;
                    let exit = match rapier3d::parry::query::cast_shapes(&start, -dir, collider.shape(), &Pose::IDENTITY, Vector::ZERO, hull.as_ref(), rapier3d::parry::query::ShapeCastOptions::with_max_time_of_impact(far)) {
                        Ok(Some(hit)) => (far - hit.time_of_impact).max(0.0),
                        _ => {
                            let Some(sm) = hull.as_support_map() else { continue };
                            (sm.support_point(&Pose::IDENTITY, dir).dot(dir) - low).max(0.0)
                        }
                    };
                    need = need.max(travel + exit + 1e-4);
                }
            }
            if need <= travel + 1e-5 {
                return travel;
            }
            travel = need;
        }
        travel
    }
}

fn overlap_normals(pose: Pose, shape: &dyn Shape, surface: &Collider) -> Vec<(f32, Vector)> {
    let surface_pose = surface.position();
    if let Some(mesh) = surface.shape().as_trimesh() {
        let relative = surface_pose.inv_mul(&pose);
        let bounds = shape.compute_aabb(&relative);
        let center = bounds.center();
        return mesh.bvh().leaves(|node| node.aabb().intersects(&bounds)).filter_map(|index| {
            let triangle = mesh.triangle(index);
            let hit = contact(&relative, shape, &Pose::IDENTITY, &triangle, 0.0).ok()??;
            if hit.dist >= 0.0 {
                return None;
            }
            let normal = triangle.normal()?;
            let outward = if normal.z.abs() >= 0.3 {
                if normal.z > 0.0 { normal } else { -normal }
            } else if (center - triangle.a).dot(normal) >= 0.0 {
                normal
            } else {
                -normal
            };
            let depth = match lowest_along(shape, &relative, outward) {
                Some(low) => (triangle.a.dot(outward) - low).min(-hit.dist),
                None => -hit.dist,
            };
            Some((depth, surface_pose.rotation * outward))
        }).filter(|(depth, _)| *depth > 0.0).collect();
    }
    match contact(&pose, shape, surface_pose, surface.shape(), 0.0) {
        Ok(Some(hit)) if hit.dist < 0.0 => vec![(-hit.dist, hit.normal2)],
        _ => Vec::new(),
    }
}

fn lowest_along(shape: &dyn Shape, pose: &Pose, dir: Vector) -> Option<f32> {
    if let Some(sm) = shape.as_support_map() {
        return Some(sm.support_point(pose, -dir).dot(dir));
    }
    let compound = shape.as_compound()?;
    compound.shapes().iter().map(|(part_pose, part)| lowest_along(part.as_ref(), &(*pose * *part_pose), dir)).try_fold(f32::MAX, |m, v| v.map(|v| m.min(v)))
}

fn polyhedral(shape: &dyn Shape) -> bool {
    shape.as_cuboid().is_some() || shape.as_convex_polyhedron().is_some() || shape.as_ball().is_some()
        || shape.as_compound().is_some_and(|compound| compound.shapes().iter().all(|(_, part)| polyhedral(part.as_ref())))
}
