fn dot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = bsp::Bsp::open(&a[1]).unwrap();
    let v: Vec<f32> = a[2..8].iter().map(|s| s.parse().unwrap()).collect();
    let s = [v[0], v[1], v[2]];
    let e = [v[3], v[4], v[5]];
    let planes = b.planes().unwrap();
    let brushes = b.brushes().unwrap();
    let sides = b.brush_sides().unwrap();
    for id in &a[8..] {
        let bi: usize = id.parse().unwrap();
        let br = &brushes[bi];
        println!("brush {bi} contents {:#x} sides {}", br.contents, br.num_sides);
        for k in 0..br.num_sides as usize {
            let sd = &sides[br.first_side as usize + k];
            let p = &planes[sd.plane as usize];
            let d1 = dot(&s, &p.normal) - p.dist;
            let d2 = dot(&e, &p.normal) - p.dist;
            println!("  side {k} n {:?} d {} bevel {} thin {} tex {} d1 {:.3} d2 {:.3} f {:.5}", p.normal, p.dist, sd.bevel, sd.thin, sd.texinfo, d1, d2, d1 / (d1 - d2));
        }
    }
}
