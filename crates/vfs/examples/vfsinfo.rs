fn main() {
    let base = std::env::args().nth(1).expect("garrysmod dir");
    let t = std::time::Instant::now();
    let vfs = vfs::Vfs::new();
    let log = vfs::GameLayout { base: base.into() }.mount_standard(&vfs);
    println!("mounted {} sources in {:?}", log.len(), t.elapsed());
    for l in log.iter().take(20) { println!("  {l}"); }
    let (f, d) = vfs.find("autorun/*.lua", vfs::PathId::Lua);
    println!("lua autorun files {:?} dirs {:?}", f, d);
    let (f, d) = vfs.find("gamemodes/*", vfs::PathId::Game);
    println!("gamemodes files {:?} dirs {:?}", f, d);
    for p in ["sandbox/gamemode/init.lua", "includes/init.lua", "derma/init.lua"] {
        println!("{p}: {:?}", vfs.read(p, vfs::PathId::Lua).map(|d| d.len()));
    }
    println!("models/props_c17/oildrum001.mdl: {:?}", vfs.size("models/props_c17/oildrum001.mdl", vfs::PathId::Game));
}
