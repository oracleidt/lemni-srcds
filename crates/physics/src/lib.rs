mod bspcol;
mod kv;
mod phy;
mod shape;
mod surface;
pub mod vehicle;
mod world;

pub use bspcol::{BrushHull, BrushModel, BspCollision, Displacement, BRUSH_SOLID_MASK};
pub use kv::{parse_kv, KvBlock};
pub use phy::{ivp_to_source, parse_physcollide_lump, PhyError, PhyFile, PhySolid, RagdollConstraint, SolidParams};
pub use shape::{CollisionShape, ShapeKind};
pub use surface::{SurfaceData, SurfaceProps};
pub use world::{
    angles_to_quat, quat_to_angles, BodyContact, BodyHit, BodyHull, PlayerCtl, BodyId, BodyParams, BrokenConstraint, ConstraintId, ConstraintInfo, ConstraintKind, ConstraintParams, ContactEvent, Material, MotionType, PhysWorld,
    RagdollJoint, RayHit, ShadowParams, WorldMode,
};

pub use rapier3d;

pub const METERS_TO_INCHES: f32 = 39.3701;
pub const INCHES_TO_METERS: f32 = 1.0 / METERS_TO_INCHES;

pub fn hull_triangles(points: &[[f32; 3]]) -> Vec<[[f32; 3]; 3]> {
    let Some(s) = shape::hull_shape(points) else { return Vec::new() };
    let Some(cp) = s.as_convex_polyhedron() else { return Vec::new() };
    let (v, idx) = cp.to_trimesh();
    let p = |i: u32| {
        let q = v[i as usize];
        [q.x * METERS_TO_INCHES, q.y * METERS_TO_INCHES, q.z * METERS_TO_INCHES]
    };
    idx.iter().map(|t| [p(t[0]), p(t[1]), p(t[2])]).collect()
}
