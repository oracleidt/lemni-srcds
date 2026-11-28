use std::time::Instant;

use nav::{shortest_path_cost, AreaIdx, NavMesh, PathOptions, Vec3};

const DEFAULT: &str = "garrysmod/maps/gm_construct.nav";

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn report(label: &str, mut t: Vec<f64>) {
    t.sort_by(|a, b| a.total_cmp(b));
    let n = t.len();
    let mean = t.iter().sum::<f64>() / n as f64;
    println!(
        "{label:<22} n={n} mean {:.2} us  p50 {:.2} us  p99 {:.2} us  max {:.2} us",
        mean,
        t[n / 2],
        t[(n * 99) / 100],
        t[n - 1]
    );
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| DEFAULT.to_string());
    let iters: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(20000);
    let t = Instant::now();
    let mut mesh = NavMesh::load(&path).expect("load");
    println!("loaded {} areas in {:.2} ms", mesh.area_count(), t.elapsed().as_secs_f64() * 1000.0);
    let n = mesh.area_count() as u64;
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let pairs: Vec<(AreaIdx, AreaIdx)> =
        (0..iters).map(|_| (AreaIdx((rng.next() % n) as u32), AreaIdx((rng.next() % n) as u32))).collect();
    let opts = PathOptions::default();
    let mut build = Vec::with_capacity(iters);
    let mut found = 0usize;
    for &(a, b) in &pairs {
        let t = Instant::now();
        let r = mesh.build_path(a, Some(b), None, 0.0, shortest_path_cost);
        build.push(t.elapsed().as_secs_f64() * 1e6);
        found += r.found as usize;
    }
    let mut full = Vec::with_capacity(iters);
    let mut complete = 0usize;
    let mut segs = 0usize;
    let mut areas = 0usize;
    for &(a, b) in &pairs {
        let s = mesh.area(a).center();
        let g = mesh.area(b).center();
        let t = Instant::now();
        let p = mesh.compute_path(s, Some(a), g, &opts, shortest_path_cost);
        full.push(t.elapsed().as_secs_f64() * 1e6);
        if let Some(p) = p {
            complete += p.complete as usize;
            segs += p.segments.len();
            areas += p.areas.len();
        }
    }
    let mut q_area = Vec::with_capacity(iters);
    let mut q_near = Vec::with_capacity(iters);
    let mut hits = 0usize;
    for &(a, b) in &pairs {
        let pa = mesh.area(a).center();
        let pb = mesh.area(b).center() + Vec3::new(37.0, -91.0, 250.0);
        let t = Instant::now();
        hits += mesh.get_nav_area(pa + Vec3::new(0.0, 0.0, 10.0), 120.0).is_some() as usize;
        q_area.push(t.elapsed().as_secs_f64() * 1e6);
        let t = Instant::now();
        hits += mesh.get_nearest_nav_area(pb, false, 10000.0, false, true, None).is_some() as usize;
        q_near.push(t.elapsed().as_secs_f64() * 1e6);
    }
    println!("build_path found {found}/{iters}, compute_path complete {complete}/{iters}, avg {:.1} areas {:.1} segments, query hits {hits}", areas as f64 / iters as f64, segs as f64 / iters as f64);
    report("build_path (A*)", build);
    report("compute_path (full)", full);
    report("get_nav_area", q_area);
    report("get_nearest_nav_area", q_near);
}
