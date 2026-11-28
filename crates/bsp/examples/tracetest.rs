fn main() {
    let path = std::env::args().nth(1).expect("bsp");
    let b = bsp::Bsp::open(&path).unwrap();
    let cm = bsp::CollisionModel::from_bsp(&b).unwrap();
    let mins = [-16.0, -16.0, 0.0];
    let maxs = [16.0, 16.0, 72.0];
    let mut n = 0;
    for e in b.entities() {
        if e.classname() == "info_player_start" {
            let o = e.vector("origin").unwrap();
            let start = [o[0], o[1], o[2] + 10.0];
            let end = [o[0], o[1], o[2] - 4096.0];
            let r = cm.trace(start, end, mins, maxs, bsp::MASK_PLAYERSOLID);
            println!("spawn {:?} -> ground z {:.3} frac {:.4} normal {:?} startsolid {}", o, r.endpos[2], r.fraction, r.normal, r.startsolid);
            n += 1;
            if n >= 4 { break; }
        }
    }
    let t = std::time::Instant::now();
    let mut hits = 0;
    for i in 0..100000 {
        let x = (i % 300) as f32 * 10.0 - 1500.0;
        let r = cm.trace([x, 0.0, 200.0], [x + 64.0, 37.0, -500.0], mins, maxs, bsp::MASK_PLAYERSOLID);
        if r.hit() { hits += 1; }
    }
    println!("100k hull traces in {:?} ({} hits)", t.elapsed(), hits);
}
