use super::{HashMap, HashSet, PhysWorld};
use rapier3d::parry::query::{contact, PointQuery};
use rapier3d::parry::shape::Shape;
use rapier3d::prelude::*;

const RECOVERY_GRAVITY_SCALE: f32 = 4.0;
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
            if embed.age > RECOVERY_STEPS {
                continue;
            }
            if embed.recovering && embed.age > 0 && speed > 0.0 {
                if let Some(body) = world.bodies.get_mut(handle).filter(|body| body.is_dynamic()) {
                    body.set_linvel(body.linvel() + embed.normal * speed, true);
                }
            }
            embed.age += 1;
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
        let cleared: Vec<_> = self.terrain_recovery.embedded.iter()
            .filter(|&(&handle, embed)| embed.age > RECOVERY_STEPS && self.embedded_surface(handle).is_none())
            .map(|(&handle, _)| handle)
            .collect();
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
            || self.world.impulse_joints.attached_joints(handle).next().is_some()
        {
            return None;
        }
        let is_world = |_: ColliderHandle, collider: &Collider| collider.parent() == Some(self.world_body);
        let filter = QueryFilter::default().predicate(&is_world);
        body.colliders().iter().filter_map(|&id| self.world.colliders.get(id))
            .filter(|collider| collider.is_enabled() && !collider.is_sensor() && polyhedral(collider.shape()))
            .flat_map(|collider| {
                let pose = *body.position() * collider.position_wrt_parent().copied().unwrap_or(Pose::IDENTITY);
                self.world.intersect_shape(pose, collider.shape(), filter)
                    .filter_map(move |(_, surface)| overlap_normal(pose, collider.shape(), surface))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, normal)| normal)
    }
}

fn overlap_normal(pose: Pose, shape: &dyn Shape, surface: &Collider) -> Option<(f32, Vector)> {
    let surface_pose = surface.position();
    if let Some(mesh) = surface.shape().as_trimesh() {
        let relative = surface_pose.inv_mul(&pose);
        let bounds = shape.compute_aabb(&relative);
        return mesh.bvh().leaves(|node| node.aabb().intersects(&bounds)).filter_map(|index| {
            let triangle = mesh.triangle(index);
            let hit = contact(&relative, shape, &Pose::IDENTITY, &triangle, 0.0).ok()??;
            if hit.dist >= 0.0 {
                return None;
            }
            let center = relative.translation;
            let separation = center - triangle.project_local_point(center, true).point;
            let normal = triangle.normal()?;
            let outward = if separation.dot(normal) >= 0.0 { normal } else { -normal };
            Some((separation.length_squared(), surface_pose.rotation * outward))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
    }
    let hit = contact(&pose, shape, surface_pose, surface.shape(), 0.0).ok()??;
    (hit.dist < 0.0).then_some((pose.translation.distance_squared(hit.point2), hit.normal2))
}

fn polyhedral(shape: &dyn Shape) -> bool {
    shape.as_cuboid().is_some() || shape.as_convex_polyhedron().is_some()
        || shape.as_compound().is_some_and(|compound| compound.shapes().iter().all(|(_, part)| polyhedral(part.as_ref())))
}
