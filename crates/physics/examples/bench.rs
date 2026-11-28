use std::time::Instant;

use physics::{CollisionShape, PhysWorld};

fn main() {
    let mut args = std::env::args().skip(1);
    let count: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1000);
    let steps: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(66 * 10);
    let map = std::env::var("BSP").unwrap_or_else(|_| "garrysmod/maps/gm_flatgrass.bsp".into());
    let dt = 1.0 / 66.0;
    let mut w = PhysWorld::new();
    if let Some(it) = std::env::var("ITERS").ok().and_then(|s| s.parse().ok()) {
        w.set_solver_iterations(it);
    }
    let t = Instant::now();
    let floor = match bsp::Bsp::open(&map) {
        Ok(b) => {
            w.load_bsp(&b).expect("load bsp");
            -12288.0
        }
        Err(e) => {
            println!("bsp {map} unavailable ({e}), using a flat static floor");
            w.add_static(&CollisionShape::cuboid([-8000.0, -8000.0, -64.0], [8000.0, 8000.0, 0.0]), [0.0; 3], [0.0; 3], 0);
            0.0
        }
    };
    println!("world loaded in {:?}, {} world colliders", t.elapsed(), w.world_collider_count());
    println!("hw threads {}", std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1));
    let shape = CollisionShape::cuboid([-12.0, -12.0, -12.0], [12.0, 12.0, 12.0]);
    let mut drum = Vec::new();
    for i in 0..16 {
        let a = i as f32 / 16.0 * std::f32::consts::TAU;
        drum.push([12.0 * a.cos(), 12.0 * a.sin(), -12.0]);
        drum.push([12.0 * a.cos(), 12.0 * a.sin(), 12.0]);
    }
    let drum = CollisionShape::convex_hulls(vec![drum]);
    let mix = std::env::var("MIX").is_ok();
    let nosleep = std::env::var("NOSLEEP").is_ok();
    let layers: f32 = std::env::var("LAYERS").ok().and_then(|s| s.parse().ok()).unwrap_or(4.0);
    let side_xy = ((count as f32 / layers).sqrt().ceil() as usize).max(1);
    let mut n = 0;
    'outer: for layer in 0.. {
        for i in 0..side_xy {
            for j in 0..side_xy {
                if n >= count {
                    break 'outer;
                }
                let x = (i as f32 - side_xy as f32 * 0.5) * 30.0;
                let y = (j as f32 - side_xy as f32 * 0.5) * 30.0;
                let z = floor + 40.0 + layer as f32 * 30.0;
                let yaw = ((i * 7 + j * 13 + layer * 3) % 90) as f32;
                let s = if mix && n % 2 == 1 { &drum } else { &shape };
                if let Some(id) = w.add_body(s, 20.0, [x, y, z], [0.0, yaw, 0.0], n as u32 + 1) {
                    if nosleep {
                        w.set_allow_sleep(id, false);
                    }
                }
                n += 1;
            }
        }
    }
    println!("{} dynamic bodies (mix {mix}, nosleep {nosleep}, {side_xy}x{side_xy} grid), {} steps at 66 Hz", n, steps);
    let mut window = Vec::new();
    let mut all = Vec::new();
    let mut contacts = 0usize;
    for s in 0..steps {
        let t = Instant::now();
        w.step(dt);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        contacts += w.contacts_started().len();
        window.push(ms);
        all.push(ms);
        if (s + 1) % 66 == 0 {
            let avg = window.iter().sum::<f64>() / window.len() as f64;
            let max = window.iter().cloned().fold(0.0, f64::max);
            println!("t={:>4.1}s avg {:>6.3} ms/step max {:>6.3} ms active {:>5} contacts+ {}", (s + 1) as f64 / 66.0, avg, max, w.active_body_count(), contacts);
            window.clear();
            contacts = 0;
        }
    }
    all.sort_by(|a, b| a.total_cmp(b));
    let avg = all.iter().sum::<f64>() / all.len() as f64;
    println!("overall avg {:.3} ms/step, p50 {:.3}, p99 {:.3}, max {:.3}", avg, all[all.len() / 2], all[all.len() * 99 / 100], all[all.len() - 1]);
    for id in w.body_ids().collect::<Vec<_>>() {
        w.wake(id);
    }
    let t = Instant::now();
    for _ in 0..66 {
        w.step(dt);
    }
    println!("forced-awake settled pile: {:.3} ms/step", t.elapsed().as_secs_f64() * 1000.0 / 66.0);
    let below = w.body_ids().filter(|id| w.get_pos(*id).is_some_and(|p| p[2] < floor - 50.0)).count();
    println!("bodies fallen through floor: {below}");
}
