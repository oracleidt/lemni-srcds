use physics::{BrushHull, BspCollision};

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "garrysmod/maps/gm_flatgrass.bsp".into());
    let b = bsp::Bsp::open(&path).expect("open bsp");
    let t = std::time::Instant::now();
    let col = BspCollision::build(&b).expect("build");
    println!("built in {:?}: {} models, {} displacements, {} skipped", t.elapsed(), col.models.len(), col.displacements.len(), col.skipped_brushes);
    let brushes = b.brushes().unwrap();
    println!("total brushes {}", brushes.len());
    for (i, m) in col.models.iter().enumerate().take(4) {
        let boxes = m.hulls.iter().filter(|h| matches!(h, BrushHull::Box { .. })).count();
        println!("model {i}: {} hulls ({} boxes)", m.hulls.len(), boxes);
        for h in m.hulls.iter().take(12) {
            match h {
                BrushHull::Box { mins, maxs } => println!("  box {mins:?} {maxs:?}"),
                BrushHull::Convex(p) => println!("  convex {} pts first {:?}", p.len(), p[0]),
            }
        }
    }
    for d in col.displacements.iter().take(20) {
        let mut mn = [f32::MAX; 3];
        let mut mx = [f32::MIN; 3];
        for v in &d.vertices {
            for k in 0..3 {
                mn[k] = mn[k].min(v[k]);
                mx[k] = mx[k].max(v[k]);
            }
        }
        println!("disp {} verts {mn:?} {mx:?}", d.vertices.len());
    }
    for h in &col.models[0].hulls {
        if let BrushHull::Box { mins, maxs } = h {
            if mins[2] <= -12288.0 && maxs[2] >= -12290.0 && mins[0] <= 0.0 && maxs[0] >= 0.0 {
                println!("floor box {mins:?} {maxs:?}");
            }
        }
    }
    for h in &col.models[0].hulls {
        if let BrushHull::Convex(p) = h {
            let mut mn = [f32::MAX; 3];
            let mut mx = [f32::MIN; 3];
            for v in p {
                for k in 0..3 {
                    mn[k] = mn[k].min(v[k]);
                    mx[k] = mx[k].max(v[k]);
                }
            }
            if mn[2] <= -12290.0 && mx[2] >= -12289.0 && mn[0] <= 0.0 && mx[0] >= 0.0 && mn[1] <= 0.0 && mx[1] >= 0.0 {
                println!("floor convex {} pts {mn:?} {mx:?}", p.len());
                let mut q = p.clone();
                q.sort_by(|a, b| a.partial_cmp(b).unwrap());
                for v in q { println!("    {v:?}"); }
            }
        }
    }
    let mut w = physics::PhysWorld::new();
    w.load_bsp_collision(col);
    println!("world colliders {}", w.world_collider_count());
    for z in [-12000.0f32, 0.0, 1000.0] {
        println!("ray from z {z}: {:?}", w.raycast([0.0, 0.0, z], [0.0, 0.0, -16000.0], &[]));
    }
}
