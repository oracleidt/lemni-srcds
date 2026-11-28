fn main() {
    let mut args = std::env::args().skip(1);
    let base = args.next().expect("garrysmod dir");
    let out = std::path::PathBuf::from(args.next().expect("output dir"));
    let vfs = vfs::Vfs::new();
    vfs::GameLayout { base: base.into() }.mount_standard(&vfs);
    for pattern in args {
        let files: Vec<String> = if pattern.contains('*') {
            let dir = pattern.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
            vfs.find(&pattern, vfs::PathId::Game).0.into_iter().map(|f| if dir.is_empty() { f } else { format!("{dir}/{f}") }).collect()
        } else {
            vec![pattern.clone()]
        };
        for f in files {
            match vfs.read(&f, vfs::PathId::Game) {
                Some(data) => {
                    let p = out.join(&f);
                    if let Some(parent) = p.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::write(&p, &data);
                    println!("{f} {}", data.len());
                }
                None => println!("{f} missing"),
            }
        }
    }
}
