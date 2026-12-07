fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = bsp::Bsp::open(&a[1]).unwrap();
    let v: Vec<f32> = a[2..8].iter().map(|s| s.parse().unwrap()).collect();
    let c = [(v[0] + v[3]) * 0.5, (v[1] + v[4]) * 0.5, (v[2] + v[5]) * 0.5];
    let e = [(v[3] - v[0]) * 0.5, (v[4] - v[1]) * 0.5, (v[5] - v[2]) * 0.5];
    let planes = b.planes().unwrap();
    let brushes = b.brushes().unwrap();
    let sides = b.brush_sides().unwrap();
    let nodes = b.nodes().unwrap();
    let leafs = b.leafs().unwrap();
    let lb = b.leaf_brushes().unwrap();
    let models = b.models().unwrap();
    let mut n = models[0].head_node;
    while n >= 0 {
        let nd = &nodes[n as usize];
        let p = &planes[nd.plane as usize];
        let d = p.normal[0] * c[0] + p.normal[1] * c[1] + p.normal[2] * c[2] - p.dist;
        n = if d >= 0.0 { nd.children[0] } else { nd.children[1] };
    }
    let li = (-n - 1) as usize;
    let l = &leafs[li];
    println!("leaf {li} contents {:#x} brushes {:?}", l.contents, (0..l.num_leaf_brushes as usize).map(|k| lb[l.first_leaf_brush as usize + k]).collect::<Vec<_>>());
    for (bi, br) in brushes.iter().enumerate() {
        if br.contents & 0x200400b == 0 {
            continue;
        }
        let mut inside = true;
        let mut minsep = f32::MAX;
        for k in 0..br.num_sides as usize {
            let sd = &sides[br.first_side as usize + k];
            let p = &planes[sd.plane as usize];
            let d = p.normal[0] * c[0] + p.normal[1] * c[1] + p.normal[2] * c[2] - p.dist - (p.normal[0].abs() * e[0] + p.normal[1].abs() * e[1] + p.normal[2].abs() * e[2]);
            if d > 0.0 {
                inside = false;
            }
            minsep = minsep.min(-d);
        }
        if [890usize, 382, 85, 312, 84, 381, 401, 403, 402].contains(&bi) {
            let mut worst = f32::MIN;
            for k in 0..br.num_sides as usize {
                let sd = &sides[br.first_side as usize + k];
                let p = &planes[sd.plane as usize];
                let d = p.normal[0] * c[0] + p.normal[1] * c[1] + p.normal[2] * c[2] - p.dist - (p.normal[0].abs() * e[0] + p.normal[1].abs() * e[1] + p.normal[2].abs() * e[2]);
                if d > worst { worst = d; }
            }
            println!("leafbrush {bi} contents {:#x} sides {} outside_by {:.3}", br.contents, br.num_sides, worst);
        }
        if inside {
            println!("overlap brush {bi} contents {:#x} sides {} depth {:.3}", br.contents, br.num_sides, minsep);
        }
    }
}
