fn main() {
    let class = std::env::args().nth(1).unwrap_or_else(|| "CGMOD_Player".into());
    let filter = std::env::args().nth(2).unwrap_or_default();
    let r = sendtable::Registry::load_json(&std::fs::read_to_string("data/sendtables.json").unwrap()).unwrap();
    let c = &r.classes[r.by_name[&class]];
    println!("{} props {}", class, c.flat.len());
    for (i, p) in c.flat.iter().enumerate() {
        if filter.is_empty() || p.name.to_lowercase().contains(&filter.to_lowercase()) {
            println!("{i:4} {:<40} {:?} bits={} flags={:#x} {:?}", p.name, p.kind, p.bits, p.flags, p.exclusive);
        }
    }
}
