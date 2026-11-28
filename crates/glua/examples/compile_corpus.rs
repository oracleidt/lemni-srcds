use std::path::Path;

fn walk(p: &Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(p) {
        for e in rd.flatten() {
            let path = e.path();
            if path.is_dir() { walk(&path, out); } else if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("lua")) { out.push(path); }
        }
    }
}

fn main() {
    let mut files = Vec::new();
    for d in std::env::args().skip(1) { walk(Path::new(&d), &mut files); }
    let lua = mlua::Lua::new();
    let (mut ok, mut bad, mut translated) = (0, 0, 0);
    let t = std::time::Instant::now();
    for f in &files {
        let Ok(bytes) = std::fs::read(f) else { continue };
        let src = String::from_utf8_lossy(&bytes);
        let tr = glua::syntax::translate(&src);
        if matches!(tr, std::borrow::Cow::Owned(_)) { translated += 1; }
        match lua.load(tr.as_ref()).set_name(f.display().to_string()).into_function() {
            Ok(_) => ok += 1,
            Err(e) => { bad += 1; if bad <= 400 { println!("FAIL {} :: {}", f.display(), e.to_string().lines().next().unwrap_or("").rsplit("]:").next().unwrap_or("")); } }
        }
    }
    println!("files {} ok {} failed {} translated {} in {:?}", files.len(), ok, bad, translated, t.elapsed());
}
