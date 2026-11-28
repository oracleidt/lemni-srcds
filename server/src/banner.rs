use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static COLOR: AtomicBool = AtomicBool::new(true);

const LOGO: [&str; 6] = [
    r" _                         _ ",
    r"| |    ___ _ __ ___  _ __ (_)",
    r"| |   / _ \ '_ ` _ \| '_ \| |",
    r"| |__|  __/ | | | | | | | | |",
    r"|_____\___|_| |_| |_|_| |_|_|",
    r"",
];

fn paint(code: &str, s: &str) -> String {
    if COLOR.load(Ordering::Relaxed) {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn set_color(on: bool) {
    COLOR.store(on && std::env::var_os("NO_COLOR").is_none(), Ordering::Relaxed);
}

pub fn color() -> bool {
    COLOR.load(Ordering::Relaxed)
}

fn onoff(b: bool) -> String {
    if b {
        paint("1;32", "on")
    } else {
        paint("90", "off")
    }
}

pub fn line(msg: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{} {}", paint("1;36", "[Lemni]"), msg);
    let _ = out.flush();
}

pub fn print(s: &crate::settings::Settings) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out);
    for (i, l) in LOGO.iter().enumerate() {
        let shade = ["1;36", "1;36", "36", "36", "1;34", "34"][i];
        if l.is_empty() {
            continue;
        }
        let tail = if i == 3 { format!("   {}", paint("1;37", "S R C D S")) } else { String::new() };
        let _ = writeln!(out, "  {}{}", paint(shade, l), tail);
    }
    let os = if cfg!(windows) { "Windows" } else if cfg!(target_os = "linux") { "Linux" } else { std::env::consts::OS };
    let rule = paint("90", &"-".repeat(58));
    let _ = writeln!(out);
    let _ = writeln!(out, "  {}  {}  {}", paint("1;37", &format!("Lemni SRCDS {}", crate::updater::VERSION)), paint("90", "|"), paint("37", &format!("{os} x64, build {}", env!("LEMNI_GIT"))));
    let _ = writeln!(out, "  {}", paint("90", "High performance Garry's Mod dedicated server"));
    let _ = writeln!(out, "  {rule}");
    let _ = writeln!(
        out,
        "  Fast join {}   Auto update {}",
        onoff(s.fast_join),
        onoff(s.auto_update && std::env::var_os("LEMNI_NO_UPDATE").is_none())
    );
    let _ = writeln!(out, "  {}", paint("90", &format!("Config: {}", s.path.display())));
    let _ = writeln!(out, "  {rule}");
    let _ = writeln!(out);
    let _ = out.flush();
}
