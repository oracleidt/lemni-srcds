use parking_lot::Mutex;
use std::io::Write;

static CAPTURE: Mutex<Option<String>> = Mutex::new(None);

pub fn strip_colors(s: &str) -> std::borrow::Cow<'_, str> {
    if !s.contains(gmod::COLOR_START) && !s.contains(gmod::COLOR_END) {
        return std::borrow::Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == gmod::COLOR_START {
            for _ in 0..6 {
                it.next();
            }
        } else if c != gmod::COLOR_END {
            out.push(c);
        }
    }
    std::borrow::Cow::Owned(out)
}

fn ansi(s: &str) -> std::borrow::Cow<'_, str> {
    if !s.contains(gmod::COLOR_START) && !s.contains(gmod::COLOR_END) {
        return std::borrow::Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 32);
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == gmod::COLOR_START {
            let hex: String = (0..6).filter_map(|_| it.next()).collect();
            let v = u32::from_str_radix(&hex, 16).unwrap_or(0xffffff);
            out.push_str(&format!("\x1b[38;2;{};{};{}m", (v >> 16) & 255, (v >> 8) & 255, v & 255));
        } else if c == gmod::COLOR_END {
            out.push_str("\x1b[0m");
        } else {
            out.push(c);
        }
    }
    if !out.ends_with("\x1b[0m") {
        out.push_str("\x1b[0m");
    }
    std::borrow::Cow::Owned(out)
}

enum OutMsg {
    Text(String),
    Flush(crossbeam_channel::Sender<()>),
    Redraw,
    Clear,
}

pub fn clear() {
    if !crate::banner::color() {
        return;
    }
    match OUT.get() {
        Some(tx) => {
            let _ = tx.send(OutMsg::Clear);
        }
        None => {
            let mut o = std::io::stdout().lock();
            let _ = o.write_all(b"\x1b[2J\x1b[3J\x1b[H");
            let _ = o.flush();
        }
    }
}

pub fn redraw() {
    if let Some(tx) = OUT.get() {
        let _ = tx.send(OutMsg::Redraw);
    }
}

static OUT: std::sync::OnceLock<crossbeam_channel::Sender<OutMsg>> = std::sync::OnceLock::new();

pub fn start_writer() {
    let (tx, rx) = crossbeam_channel::unbounded::<OutMsg>();
    if OUT.set(tx).is_err() {
        return;
    }
    let _ = std::thread::Builder::new().name("console-out".into()).spawn(move || {
        let mut buf = String::new();
        let mut carry = String::new();
        loop {
            let first = match rx.recv_timeout(std::time::Duration::from_millis(150)) {
                Ok(m) => Some(m),
                Err(crossbeam_channel::RecvTimeoutError::Timeout) => None,
                Err(_) => break,
            };
            if first.is_none() {
                if !carry.is_empty() && crate::lineedit::active() {
                    let s = format!("\r\x1b[2K{carry}\n{}", crate::lineedit::prompt_line());
                    carry.clear();
                    let mut o = std::io::stdout().lock();
                    let _ = o.write_all(s.as_bytes());
                    let _ = o.flush();
                }
                continue;
            }
            let mut acks = Vec::new();
            let mut redraw = false;
            let mut take = |m: OutMsg, buf: &mut String, acks: &mut Vec<crossbeam_channel::Sender<()>>, redraw: &mut bool| match m {
                OutMsg::Text(t) => buf.push_str(&t),
                OutMsg::Flush(a) => acks.push(a),
                OutMsg::Redraw => *redraw = true,
                OutMsg::Clear => {
                    buf.clear();
                    buf.push_str("\x1b[2J\x1b[3J\x1b[H");
                    *redraw = true;
                }
            };
            if let Some(m) = first {
                take(m, &mut buf, &mut acks, &mut redraw);
            }
            while buf.len() < 1 << 16 {
                match rx.try_recv() {
                    Ok(m) => take(m, &mut buf, &mut acks, &mut redraw),
                    Err(_) => break,
                }
            }
            if crate::lineedit::active() {
                if !buf.is_empty() || redraw {
                    let mut s = String::from("\r\x1b[2K");
                    carry.push_str(&buf);
                    buf.clear();
                    if let Some(i) = carry.rfind('\n') {
                        s.push_str(&carry[..=i]);
                        carry.drain(..=i);
                    }
                    s.push_str(&crate::lineedit::prompt_line());
                    let mut o = std::io::stdout().lock();
                    let _ = o.write_all(s.as_bytes());
                    let _ = o.flush();
                }
            } else if !buf.is_empty() || !carry.is_empty() {
                let mut o = std::io::stdout().lock();
                let _ = o.write_all(carry.as_bytes());
                let _ = o.write_all(buf.as_bytes());
                let _ = o.flush();
                carry.clear();
                buf.clear();
            }
            for a in acks {
                let _ = a.send(());
            }
        }
    });
}

pub fn flush_output() {
    if let Some(tx) = OUT.get() {
        let (atx, arx) = crossbeam_channel::bounded(1);
        if tx.send(OutMsg::Flush(atx)).is_ok() {
            let _ = arx.recv_timeout(std::time::Duration::from_secs(2));
        }
    }
}

pub fn write(s: &str) {
    {
        let shown = if crate::banner::color() { ansi(s) } else { strip_colors(s) };
        let queued = match OUT.get() {
            Some(tx) => tx.send(OutMsg::Text(shown.clone().into_owned())).is_ok(),
            None => false,
        };
        if !queued {
            let mut o = std::io::stdout().lock();
            let _ = o.write_all(shown.as_bytes());
            let _ = o.flush();
        }
    }
    if let Some(c) = CAPTURE.lock().as_mut() {
        if c.len() < 1 << 20 {
            c.push_str(&strip_colors(s));
        }
    }
}

pub fn begin_capture() {
    *CAPTURE.lock() = Some(String::new());
}

pub fn end_capture() -> String {
    CAPTURE.lock().take().unwrap_or_default()
}

#[macro_export]
macro_rules! conln {
    ($($arg:tt)*) => {
        $crate::console::write(&format!("{}\n", format_args!($($arg)*)))
    };
}

static CLOCK12: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_clock(mode: u8) {
    let h12 = match mode {
        12 => true,
        24 => false,
        _ => system_uses_12h(),
    };
    CLOCK12.store(h12, std::sync::atomic::Ordering::Relaxed);
}

pub fn clock_now() -> String {
    let now = chrono::Local::now();
    if CLOCK12.load(std::sync::atomic::Ordering::Relaxed) {
        now.format("%I:%M:%S %p").to_string()
    } else {
        now.format("%H:%M:%S").to_string()
    }
}

#[cfg(windows)]
fn system_uses_12h() -> bool {
    use windows_sys::Win32::Globalization::{GetLocaleInfoEx, LOCALE_STIMEFORMAT};
    let mut buf = [0u16; 96];
    let n = unsafe { GetLocaleInfoEx(std::ptr::null(), LOCALE_STIMEFORMAT, buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 1 {
        return false;
    }
    let f = String::from_utf16_lossy(&buf[..(n as usize - 1)]);
    let mut quoted = false;
    for c in f.chars() {
        if c == '\'' {
            quoted = !quoted;
        } else if !quoted && (c == 'h' || c == 't') {
            return true;
        }
    }
    false
}

#[cfg(not(windows))]
fn system_uses_12h() -> bool {
    let loc = ["LC_ALL", "LC_TIME", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_default();
    let tag: String = loc.split(['.', '@']).next().unwrap_or("").to_string();
    if tag.is_empty() || tag == "C" || tag == "POSIX" {
        return false;
    }
    let region = tag.split(['_', '-']).nth(1).unwrap_or("").to_ascii_uppercase();
    let lang = tag.split(['_', '-']).next().unwrap_or("").to_ascii_lowercase();
    matches!(region.as_str(), "US" | "CA" | "AU" | "NZ" | "PH" | "IN" | "PK" | "BD" | "EG" | "SA" | "MY" | "CO" | "SV" | "HN" | "NI" | "JO" | "IE")
        && !(region == "CA" && lang == "fr")
}

pub struct LogFmt;

impl<S, N> tracing_subscriber::fmt::FormatEvent<S, N> for LogFmt
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
    N: for<'a> tracing_subscriber::fmt::FormatFields<'a> + 'static,
{
    fn format_event(&self, ctx: &tracing_subscriber::fmt::FmtContext<'_, S, N>, mut w: tracing_subscriber::fmt::format::Writer<'_>, ev: &tracing::Event<'_>) -> std::fmt::Result {
        let t = clock_now();
        let (lv, tag, body) = match *ev.metadata().level() {
            tracing::Level::ERROR => ("ERROR", "1;91", "91"),
            tracing::Level::WARN => ("WARN ", "1;93", "93"),
            tracing::Level::INFO => ("INFO ", "1;94", ""),
            tracing::Level::DEBUG => ("DEBUG", "90", "90"),
            tracing::Level::TRACE => ("TRACE", "90", "90"),
        };
        if crate::banner::color() {
            write!(w, "\x1b[90m{t}\x1b[0m \x1b[{tag}m{lv}\x1b[0m ")?;
            if !body.is_empty() {
                write!(w, "\x1b[{body}m")?;
            }
            ctx.field_format().format_fields(w.by_ref(), ev)?;
            if !body.is_empty() {
                write!(w, "\x1b[0m")?;
            }
        } else {
            write!(w, "{t} {lv} ")?;
            ctx.field_format().format_fields(w.by_ref(), ev)?;
        }
        writeln!(w)
    }
}

pub struct QueueWriter;

impl Write for QueueWriter {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        write(&String::from_utf8_lossy(b));
        Ok(b.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
