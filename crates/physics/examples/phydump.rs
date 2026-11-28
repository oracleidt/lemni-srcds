use physics::PhyFile;

fn main() {
    let base = std::env::var("GMOD_DIR").unwrap_or_else(|_| "garrysmod".into());
    let fs = vfs::Vfs::new();
    vfs::GameLayout { base: base.into() }.mount_standard(&fs);
    for model in std::env::args().skip(1) {
        let phy_path = model.replace(".mdl", ".phy");
        let Some(data) = fs.read(&phy_path, vfs::PathId::Game) else {
            println!("{phy_path}: not found");
            continue;
        };
        let mdl = fs.read(&model, vfs::PathId::Game);
        if let Some(m) = &mdl {
            let f = |o: usize| f32::from_le_bytes(m[o..o + 4].try_into().unwrap());
            println!("{model}: hull_min [{} {} {}] hull_max [{} {} {}]", f(104), f(108), f(112), f(116), f(120), f(124));
        }
        match PhyFile::parse(&data) {
            Ok(p) => {
                println!("{phy_path}: {} bytes, {} solids, mass {}", data.len(), p.solids.len(), p.total_mass());
                for (i, s) in p.solids.iter().enumerate() {
                    let pts: usize = s.convexes.iter().map(|c| c.len()).sum();
                    println!("  solid {i}: type {} ver {} convexes {} points {} bounds {:?} mc {:?} ri {:?} r {}", s.model_type, s.version, s.convexes.len(), pts, s.bounds(), s.mass_center, s.rotation_inertia, s.upper_limit_radius);
                }
                for sp in &p.params {
                    println!("  params {} {:?} mass {} surf {} damp {} rot {} inertia {} vol {}", sp.index, sp.name, sp.mass, sp.surfaceprop, sp.damping, sp.rotdamping, sp.inertia, sp.volume);
                }
                println!("  ragdoll constraints {}", p.ragdoll_constraints.len());
                if let Some(c) = p.ragdoll_constraints.first() {
                    println!("  first constraint {:?}", c);
                }
            }
            Err(e) => println!("{phy_path}: error {e}"),
        }
    }
}
