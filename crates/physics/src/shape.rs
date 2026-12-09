use std::sync::{Arc, OnceLock};

use rapier3d::prelude::*;

use crate::phy::PhySolid;
use crate::INCHES_TO_METERS;

#[derive(Debug, Clone)]
pub enum ShapeKind {
    Box { mins: [f32; 3], maxs: [f32; 3] },
    Sphere { radius: f32 },
    Capsule { a: [f32; 3], b: [f32; 3], radius: f32 },
    Convex(Vec<Vec<[f32; 3]>>),
    TriMesh { vertices: Vec<[f32; 3]>, indices: Vec<[u32; 3]> },
}

#[derive(Clone)]
pub struct CollisionShape {
    kind: Arc<ShapeKind>,
    built: Arc<OnceLock<Option<SharedShape>>>,
}

impl std::fmt::Debug for CollisionShape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.kind.fmt(f)
    }
}

impl CollisionShape {
    pub fn new(kind: ShapeKind) -> Self {
        Self { kind: Arc::new(kind), built: Arc::new(OnceLock::new()) }
    }

    pub fn cuboid(mins: [f32; 3], maxs: [f32; 3]) -> Self {
        Self::new(ShapeKind::Box { mins, maxs })
    }

    pub fn sphere(radius: f32) -> Self {
        Self::new(ShapeKind::Sphere { radius })
    }

    pub fn capsule(a: [f32; 3], b: [f32; 3], radius: f32) -> Self {
        Self::new(ShapeKind::Capsule { a, b, radius })
    }

    pub fn convex_hulls(hulls: Vec<Vec<[f32; 3]>>) -> Self {
        Self::new(ShapeKind::Convex(hulls))
    }

    pub fn trimesh(vertices: Vec<[f32; 3]>, indices: Vec<[u32; 3]>) -> Self {
        Self::new(ShapeKind::TriMesh { vertices, indices })
    }

    pub fn from_phy_solid(solid: &PhySolid) -> Self {
        Self::convex_hulls(solid.convexes.clone())
    }

    pub fn kind(&self) -> &ShapeKind {
        &self.kind
    }

    pub fn is_valid(&self) -> bool {
        self.shared().is_some()
    }

    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        match &*self.kind {
            ShapeKind::Box { mins, maxs } => (*mins, *maxs),
            ShapeKind::Sphere { radius } => ([-radius; 3], [*radius; 3]),
            ShapeKind::Capsule { a, b, radius } => {
                let mut mn = [0.0; 3];
                let mut mx = [0.0; 3];
                for k in 0..3 {
                    mn[k] = a[k].min(b[k]) - radius;
                    mx[k] = a[k].max(b[k]) + radius;
                }
                (mn, mx)
            }
            ShapeKind::Convex(h) => point_bounds(h.iter().flatten()),
            ShapeKind::TriMesh { vertices, .. } => point_bounds(vertices.iter()),
        }
    }

    pub(crate) fn shared(&self) -> Option<SharedShape> {
        self.built.get_or_init(|| build(&self.kind)).clone()
    }
}

fn point_bounds<'a>(mut it: impl Iterator<Item = &'a [f32; 3]>) -> ([f32; 3], [f32; 3]) {
    let Some(first) = it.next() else { return ([0.0; 3], [0.0; 3]) };
    let (mut mn, mut mx) = (*first, *first);
    for p in it {
        for k in 0..3 {
            mn[k] = mn[k].min(p[k]);
            mx[k] = mx[k].max(p[k]);
        }
    }
    (mn, mx)
}

pub(crate) fn to_m(v: [f32; 3]) -> Vector {
    Vector::new(v[0] * INCHES_TO_METERS, v[1] * INCHES_TO_METERS, v[2] * INCHES_TO_METERS)
}

pub(crate) fn hull_shape(points: &[[f32; 3]]) -> Option<SharedShape> {
    let pts: Vec<Vector> = points.iter().map(|p| to_m(*p)).collect();
    SharedShape::convex_hull(&pts)
}

fn sphere_like(points: &[[f32; 3]]) -> Option<(Vector, f32)> {
    if points.len() < 24 {
        return None;
    }
    let pts: Vec<Vector> = points.iter().map(|p| to_m(*p)).collect();
    let (mut lo, mut hi) = (pts[0], pts[0]);
    for p in &pts {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let center = (lo + hi) * 0.5;
    let ext = hi - lo;
    let e_max = ext.max_element();
    if e_max <= 0.0 || ext.min_element() < e_max * 0.97 {
        return None;
    }
    let (mut dmin, mut dmax) = (f32::MAX, 0.0f32);
    for p in &pts {
        let d = (*p - center).length();
        dmin = dmin.min(d);
        dmax = dmax.max(d);
    }
    if dmax <= 0.0 || dmin < dmax * 0.97 {
        return None;
    }
    Some((center, e_max * 0.5))
}

fn build(kind: &ShapeKind) -> Option<SharedShape> {
    match kind {
        ShapeKind::Box { mins, maxs } => {
            let half = to_m([(maxs[0] - mins[0]) * 0.5, (maxs[1] - mins[1]) * 0.5, (maxs[2] - mins[2]) * 0.5]);
            if half.x <= 0.0 || half.y <= 0.0 || half.z <= 0.0 {
                return None;
            }
            let center = to_m([(maxs[0] + mins[0]) * 0.5, (maxs[1] + mins[1]) * 0.5, (maxs[2] + mins[2]) * 0.5]);
            let cuboid = SharedShape::cuboid(half.x, half.y, half.z);
            if center.length_squared() < 1e-12 {
                Some(cuboid)
            } else {
                Some(SharedShape::compound(vec![(Pose::from_translation(center), cuboid)]))
            }
        }
        ShapeKind::Sphere { radius } => (*radius > 0.0).then(|| SharedShape::ball(radius * INCHES_TO_METERS)),
        ShapeKind::Capsule { a, b, radius } => (*radius > 0.0).then(|| SharedShape::capsule(to_m(*a), to_m(*b), radius * INCHES_TO_METERS)),
        ShapeKind::Convex(hulls) => {
            if hulls.len() == 1 {
                if let Some((center, radius)) = sphere_like(&hulls[0]) {
                    let ball = SharedShape::ball(radius);
                    return if center.length_squared() < 1e-12 { Some(ball) } else { Some(SharedShape::compound(vec![(Pose::from_translation(center), ball)])) };
                }
            }
            let mut parts: Vec<SharedShape> = hulls.iter().filter_map(|h| hull_shape(h)).collect();
            match parts.len() {
                0 => None,
                1 => parts.pop(),
                _ => Some(SharedShape::compound(parts.into_iter().map(|s| (Pose::IDENTITY, s)).collect())),
            }
        }
        ShapeKind::TriMesh { vertices, indices } => {
            if indices.is_empty() {
                return None;
            }
            SharedShape::trimesh(vertices.iter().map(|v| to_m(*v)).collect(), indices.clone()).ok()
        }
    }
}
