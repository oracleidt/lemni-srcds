fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();
    let appid: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(4020);
    let mut cm = steamcontent::cm::CmClient::connect()?;
    println!("connected {}", cm.endpoint);
    cm.logon_anonymous()?;
    println!("logged on, cell {}", cm.cell_id);
    let kv = cm.app_info(appid)?;
    println!("{}", kv.to_text());
    Ok(())
}
