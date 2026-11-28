fn main() {
    let path = std::env::args().nth(1).expect("path");
    let b = bsp::Bsp::open(&path).unwrap();
    println!("version {} revision {} size {}", b.version, b.map_revision, b.file_bytes().len());
    println!("map crc {:08x}", b.map_crc());
    let ents = b.entities();
    println!("entities {}", ents.len());
    println!("planes {} brushes {} sides {} nodes {} leafs {} models {}", b.planes().unwrap().len(), b.brushes().unwrap().len(), b.brush_sides().unwrap().len(), b.nodes().unwrap().len(), b.leafs().unwrap().len(), b.models().unwrap().len());
    if let Some(v) = b.visibility() { println!("clusters {}", v.num_clusters); }
    println!("pakfile {} bytes", b.pakfile().len());
    for g in b.game_lumps() { println!("gamelump {:?} v{} {} bytes", String::from_utf8_lossy(&g.id.to_be_bytes()), g.version, g.data.len()); }
    let mut classes: std::collections::BTreeMap<String, usize> = Default::default();
    for e in &ents { *classes.entry(e.classname().to_string()).or_default() += 1; }
    for (c, n) in classes { println!("  {c} x{n}"); }
    if let Some(f) = std::env::args().nth(2) {
        for e in &ents {
            if e.classname().contains(f.as_str()) {
                println!("{{");
                for (k, v) in &e.kv { println!("  {k:?} {v:?}"); }
                println!("}}");
            }
        }
    }
}
