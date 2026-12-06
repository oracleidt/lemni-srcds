mod bspcol;
mod kv;
mod phy;
mod shape;
mod surface;
pub mod vehicle;
mod world;

pub use bspcol::{BrushHull, BrushModel, BspCollision, Displacement, BRUSH_SOLID_MASK, DISP_NO_HULL, DISP_NO_PHYSICS, DISP_NO_RAY, DISP_SURFPROP2};
pub use kv::{parse_kv, KvBlock};
pub use phy::{ivp_to_source, parse_physcollide_lump, PhyError, PhyFile, PhySolid, RagdollConstraint, SolidParams};
pub use shape::{CollisionShape, ShapeKind};
pub use surface::{SurfaceData, SurfaceProps};
pub use world::{
    angles_to_quat, quat_to_angles, BodyContact, BodyHit, BodyHull, PlayerCtl, BodyId, BodyParams, BrokenConstraint, ConstraintId, ConstraintInfo, ConstraintKind, ConstraintParams, ContactEvent, Material, MotionType, PhysWorld,
    RagdollJoint, RayHit, ShadowParams, SpringParams, WorldMode,
};

pub use rapier3d;

pub const METERS_TO_INCHES: f32 = 39.3701;
pub const INCHES_TO_METERS: f32 = 1.0 / METERS_TO_INCHES;

pub fn groups_collide(a: i32, b: i32) -> bool {
    let (g0, g1) = if a > b { (b, a) } else { (a, b) };
    if g0 == 10 || g1 == 10 {
        return false;
    }
    if g1 == 20 {
        return false;
    }
    if g0 == 1 {
        return matches!(g1, 13 | 17);
    }
    if g0 == 0 {
        return true;
    }
    if g0 == 2 && g1 <= 4 {
        return false;
    }
    if g0 == 3 && g1 == 3 {
        return false;
    }
    if g0 == 6 && g1 == 6 {
        return false;
    }
    if g1 == 12 || g0 == 12 {
        return g0 == 7;
    }
    if g1 == 14 && g0 != 9 {
        return false;
    }
    if (g0 == 16 || g1 == 16) && g0 != 0 {
        return false;
    }
    true
}

pub fn trace_groups_collide(a: i32, b: i32) -> bool {
    let (g0, g1) = if a > b { (b, a) } else { (a, b) };
    if (g0 == 5 || g0 == 8) && g1 == 17 {
        return false;
    }
    if g0 == 1 && g1 == 17 {
        return true;
    }
    if g0 == 10 || g1 == 10 {
        return false;
    }
    if g1 == 14 && g0 != 9 {
        return false;
    }
    if g0 == 5 && g1 == 15 {
        return false;
    }
    if g0 == 1 || g0 == 2 {
        return false;
    }
    if g0 == 3 && g1 == 3 {
        return false;
    }
    if g0 == 6 && g1 == 6 {
        return false;
    }
    if g1 == 12 && g0 != 7 {
        return false;
    }
    true
}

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
