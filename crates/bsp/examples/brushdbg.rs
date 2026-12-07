fn dot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn leaves_on_path(nodes: &[bsp::Node], planes: &[bsp::Plane], node: i32, p1: [f32; 3], p2: [f32; 3], out: &mut Vec<usize>) {
    if node < 0 {
        out.push((-node - 1) as usize);
        return;
    }
    let nd = &nodes[node as usize];
    let p = &planes[nd.plane as usize];
    let t1 = dot(&p.normal, &p1) - p.dist;
    let t2 = dot(&p.normal, &p2) - p.dist;
    if t1 >= 0.0 && t2 >= 0.0 {
        return leaves_on_path(nodes, planes, nd.children[0], p1, p2, out);
    }
    if t1 < 0.0 && t2 < 0.0 {
        return leaves_on_path(nodes, planes, nd.children[1], p1, p2, out);
    }
    let f = t1 / (t1 - t2);
    let m = [p1[0] + f * (p2[0] - p1[0]), p1[1] + f * (p2[1] - p1[1]), p1[2] + f * (p2[2] - p1[2])];
    let side = if t1 < t2 { 1 } else { 0 };
    leaves_on_path(nodes, planes, nd.children[side], p1, m, out);
    leaves_on_path(nodes, planes, nd.children[side ^ 1], m, p2, out);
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
    let nodes = b.nodes().unwrap();
    let leafs = b.leafs().unwrap();
    let lb = b.leaf_brushes().unwrap();
    let models = b.models().unwrap();
    let mut path = Vec::new();
    leaves_on_path(&nodes, &planes, models[0].head_node, s, e, &mut path);
    let mut visited = std::collections::HashSet::new();
    for &l in &path {
        let lf = &leafs[l];
        for k in 0..lf.num_leaf_brushes as usize {
            visited.insert(lb[lf.first_leaf_brush as usize + k] as usize);
        }
    }
    for (bi, br) in brushes.iter().enumerate() {
        if br.contents & 0x200400b == 0 {
            continue;
        }
        let mut inside = true;
        let mut leave = 1.0f32;
        let mut enter = -1.0f32;
        let mut all_in = true;
        for k in 0..br.num_sides as usize {
            let sd = &sides[br.first_side as usize + k];
            if sd.bevel {
                continue;
            }
            let p = &planes[sd.plane as usize];
            let d1 = dot(&s, &p.normal) - p.dist;
            let d2 = dot(&e, &p.normal) - p.dist;
            if d1 > 0.0 {
                inside = false;
            }
            if d2 > 0.0 {
                all_in = false;
            }
            if d1 <= 0.0 && d2 > 0.0 {
                let f = (d1 + 0.03125) / (d1 - d2);
                if f < leave {
                    leave = f;
                }
            }
            if d1 > d2 {
                let f = (d1 - 0.03125) / (d1 - d2);
                if f > enter {
                    enter = f;
                }
            }
        }
        {
            let mut en = -1.0f32;
            let mut lv = 1.0f32;
            let mut miss = false;
            let mut go = false;
            let mut so = false;
            for k in 0..br.num_sides as usize {
                let sd = &sides[br.first_side as usize + k];
                if sd.bevel { continue; }
                let p = &planes[sd.plane as usize];
                let d1 = dot(&s, &p.normal) - p.dist;
                let d2 = dot(&e, &p.normal) - p.dist;
                if d2 > 0.0 { go = true; }
                if d1 > 0.0 { so = true; }
                if d1 > 0.0 && (d2 >= 0.03125 || d2 >= d1) { miss = true; break; }
                if d1 <= 0.0 && d2 <= 0.0 { continue; }
                if d1 > d2 { let f = (d1 - 0.03125) / (d1 - d2); if f > en { en = f; } } else { let f = (d1 + 0.03125) / (d1 - d2); if f < lv { lv = f; } }
            }
            if !miss && so && en < lv && en > -1.0 {
                println!("enter brush {} contents {:#x} enter {:.5} leave {:.5} getout {} visited {}", bi, br.contents, en, lv, go, visited.contains(&bi));
            }
        }
        if inside {
            let in_leaves: Vec<usize> = (0..leafs.len()).filter(|&l| {
                let lf = &leafs[l];
                (0..lf.num_leaf_brushes as usize).any(|k| lb[lf.first_leaf_brush as usize + k] as usize == bi)
            }).collect();
            println!("brush {} contents {:#x} sides {} start inside, allsolid {} leave {:.5} visited {} leaves {:?}", bi, br.contents, br.num_sides, all_in, leave, visited.contains(&bi), &in_leaves[..in_leaves.len().min(8)]);
        }
    }
    for sp in b.static_props() {
        let d = ((sp.origin[0] - s[0]).powi(2) + (sp.origin[1] - s[1]).powi(2) + (sp.origin[2] - s[2]).powi(2)).sqrt();
        if d < 400.0 && sp.solid != 0 { println!("static prop {} solid {} at {:?} dist {:.1}", sp.model, sp.solid, sp.origin, d); }
    }
    println!("path leaves {}", path.len());
}
