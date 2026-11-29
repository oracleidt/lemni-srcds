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
    std::borrow::Cow::Owned(out)
}

enum OutMsg {
    Text(String),
    Flush(crossbeam_channel::Sender<()>),
}

static OUT: std::sync::OnceLock<crossbeam_channel::Sender<OutMsg>> = std::sync::OnceLock::new();

pub fn start_writer() {
    let (tx, rx) = crossbeam_channel::unbounded::<OutMsg>();
    if OUT.set(tx).is_err() {
        return;
    }
    let _ = std::thread::Builder::new().name("console-out".into()).spawn(move || {
        let mut buf = String::new();
        while let Ok(m) = rx.recv() {
            let mut acks = Vec::new();
            let mut take = |m: OutMsg, buf: &mut String, acks: &mut Vec<crossbeam_channel::Sender<()>>| match m {
                OutMsg::Text(t) => buf.push_str(&t),
                OutMsg::Flush(a) => acks.push(a),
            };
            take(m, &mut buf, &mut acks);
            while buf.len() < 1 << 16 {
                match rx.try_recv() {
                    Ok(m) => take(m, &mut buf, &mut acks),
                    Err(_) => break,
                }
            }
            if !buf.is_empty() {
                let mut o = std::io::stdout().lock();
                let _ = o.write_all(buf.as_bytes());
                let _ = o.flush();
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
