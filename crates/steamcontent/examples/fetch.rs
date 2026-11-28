fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s.as_str()) == Some("detect") {
        for d in steamcontent::find_existing_installs() {
            println!("{} {} build {}", d.appid, d.root.display(), d.buildid);
        }
        return Ok(());
    }
    let dir = args.first().cloned().unwrap_or_else(|| "garrysmod_content".into());
    let mut opts = steamcontent::Options::gmod_ds(dir.into());
    for a in &args[1..] {
        match a.as_str() {
            "-validate" => opts.validate = true,
            s if s.starts_with("-branch=") => opts.branch = s[8..].to_string(),
            s if s.starts_with("-workers=") => opts.workers = s[9..].parse().unwrap_or(16),
            _ => {}
        }
    }
    let r = steamcontent::update_app(&opts)?;
    println!("{r:#?}");
    Ok(())
}
