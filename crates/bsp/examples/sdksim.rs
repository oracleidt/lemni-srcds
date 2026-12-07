fn dot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

struct Sim<'a> {
    planes: &'a [bsp::Plane],
    nodes: &'a [bsp::Node],
    leafs: &'a [bsp::Leaf],
    lb: &'a [u16],
    brushes: &'a [bsp::Brush],
    sides: &'a [bsp::BrushSide],
    s: [f32; 3],
    e: [f32; 3],
    fraction: f32,
    fls: f32,
    startsolid: bool,
    allsolid: bool,
    seen: std::collections::HashSet<usize>,
    plus1: bool,
}

impl Sim<'_> {
    fn recurse(&mut self, node: i32, p1f: f32, p2f: f32, p1: [f32; 3], p2: [f32; 3]) {
        if self.fraction <= p1f {
            return;
        }
        if node < 0 {
            self.leaf((-node - 1) as usize);
            return;
        }
        let nd = &self.nodes[node as usize];
        let p = &self.planes[nd.plane as usize];
        let t1 = dot(&p.normal, &p1) - p.dist;
        let t2 = dot(&p.normal, &p2) - p.dist;
        let th = if self.plus1 { 1.0 } else { 0.0 };
        if t1 >= th && t2 >= th {
            return self.recurse(nd.children[0], p1f, p2f, p1, p2);
        }
        if t1 < -th && t2 < -th {
            return self.recurse(nd.children[1], p1f, p2f, p1, p2);
        }
        let (side, mut frac, mut frac2);
        if t1 < t2 {
            let idist = 1.0 / (t1 - t2);
            side = 1;
            frac2 = (t1 + 0.03125) * idist;
            frac = (t1 - 0.03125) * idist;
        } else if t1 > t2 {
            let idist = 1.0 / (t1 - t2);
            side = 0;
            frac2 = (t1 - 0.03125) * idist;
            frac = (t1 + 0.03125) * idist;
        } else {
            side = 0;
            frac = 1.0;
            frac2 = 0.0;
        }
        frac = frac.clamp(0.0, 1.0);
        frac2 = frac2.clamp(0.0, 1.0);
        let lerp = |f: f32| [p1[0] + f * (p2[0] - p1[0]), p1[1] + f * (p2[1] - p1[1]), p1[2] + f * (p2[2] - p1[2])];
        let midf = p1f + (p2f - p1f) * frac;
        self.recurse(nd.children[side], p1f, midf, p1, lerp(frac));
        let midf2 = p1f + (p2f - p1f) * frac2;
        self.recurse(nd.children[side ^ 1], midf2, p2f, lerp(frac2), p2);
    }

    fn leaf(&mut self, li: usize) {
        let l = &self.leafs[li];
        println!("  leaf {li} contents {:#x} brushes {:?}", l.contents, (0..l.num_leaf_brushes as usize).map(|k| self.lb[l.first_leaf_brush as usize + k]).collect::<Vec<_>>());
        for k in 0..l.num_leaf_brushes as usize {
            let bi = self.lb[l.first_leaf_brush as usize + k] as usize;
            if !self.seen.insert(bi) {
                continue;
            }
            let b = &self.brushes[bi];
            if b.contents & 0x200400b == 0 {
                continue;
            }
            self.clip(bi);
            if self.fraction == 0.0 {
                return;
            }
        }
    }

    fn clip(&mut self, bi: usize) {
        let b = &self.brushes[bi];
        let mut enter = -1.0f32;
        let mut leave = 1.0f32;
        let mut getout = false;
        let mut startout = false;
        for k in 0..b.num_sides as usize {
            let sd = &self.sides[b.first_side as usize + k];
            if sd.bevel {
                continue;
            }
            let p = &self.planes[sd.plane as usize];
            let d1 = dot(&self.s, &p.normal) - p.dist;
            let d2 = dot(&self.e, &p.normal) - p.dist;
            if d2 > 0.0 {
                getout = true;
            }
            if d1 > 0.0 {
                startout = true;
            }
            if d1 > 0.0 && (d2 >= 0.03125 || d2 >= d1) {
                return;
            }
            if d1 <= 0.0 && d2 <= 0.0 {
                continue;
            }
            if d1 > d2 {
                let f = (d1 - 0.03125) / (d1 - d2);
                if f > enter {
                    enter = f;
                }
            } else {
                let f = (d1 + 0.03125) / (d1 - d2);
                if f < leave {
                    leave = f;
                }
            }
        }
        if !startout {
            self.startsolid = true;
            if !getout {
                self.allsolid = true;
                self.fraction = 0.0;
                self.fls = 1.0;
                println!("  brush {bi} START allsolid");
            } else if leave != 1.0 && leave > self.fls {
                self.fls = leave;
                if self.fraction <= leave {
                    self.fraction = 1.0;
                }
                println!("  brush {bi} START leave {leave:.5} -> fraction {:.5} fls {:.5}", self.fraction, self.fls);
            }
            return;
        }
        if enter < leave && enter > -1.0 && enter < self.fraction {
            self.fraction = enter.max(0.0);
            println!("  brush {bi} HIT enter {enter:.5} leave {leave:.5}");
        } else if enter < leave && enter > -1.0 {
            println!("  brush {bi} behind enter {enter:.5} (fraction {:.5})", self.fraction);
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = bsp::Bsp::open(&a[1]).unwrap();
    let v: Vec<f32> = a[2..8].iter().map(|s| s.parse().unwrap()).collect();
    let planes = b.planes().unwrap();
    let brushes = b.brushes().unwrap();
    let sides = b.brush_sides().unwrap();
    let nodes = b.nodes().unwrap();
    let leafs = b.leafs().unwrap();
    let lb = b.leaf_brushes().unwrap();
    let models = b.models().unwrap();
    for plus1 in [true, false] {
        let mut sim = Sim { planes: &planes, nodes: &nodes, leafs: &leafs, lb: &lb, brushes: &brushes, sides: &sides, s: [v[0], v[1], v[2]], e: [v[3], v[4], v[5]], fraction: 1.0, fls: 0.0, startsolid: false, allsolid: false, seen: Default::default(), plus1 };
        println!("plus1 {plus1}");
        let (s, e) = (sim.s, sim.e);
        sim.recurse(models[0].head_node, 0.0, 1.0, s, e);
        println!("RESULT fraction {:.5} fls {:.5} startsolid {} allsolid {}", sim.fraction, sim.fls, sim.startsolid, sim.allsolid);
    }
}
