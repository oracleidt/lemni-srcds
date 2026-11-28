use parking_lot::Mutex;
use std::io::Write;

static CAPTURE: Mutex<Option<String>> = Mutex::new(None);

pub fn write(s: &str) {
    {
        let mut o = std::io::stdout().lock();
        let _ = o.write_all(s.as_bytes());
        let _ = o.flush();
    }
    if let Some(c) = CAPTURE.lock().as_mut() {
        if c.len() < 1 << 20 {
            c.push_str(s);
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
