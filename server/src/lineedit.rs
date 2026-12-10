use parking_lot::Mutex;
use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static ED: Mutex<Editor> = Mutex::new(Editor { buf: Vec::new(), cur: 0, hist: Vec::new(), hpos: 0 });

struct Editor {
    buf: Vec<char>,
    cur: usize,
    hist: Vec<String>,
    hpos: usize,
}

pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

pub fn prompt_line() -> String {
    let e = ED.lock();
    let mut s = String::with_capacity(e.buf.len() + 16);
    if crate::banner::color() {
        s.push_str("\x1b[0m");
    }
    s.push_str("> ");
    s.extend(e.buf.iter());
    let back = e.buf.len() - e.cur;
    if back > 0 {
        s.push_str(&format!("\x1b[{back}D"));
    }
    s
}

#[derive(Clone, Copy)]
enum Key {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Up,
    Down,
}

fn apply(k: Key) -> Option<String> {
    let mut e = ED.lock();
    match k {
        Key::Char(c) => {
            if e.buf.len() < 4096 {
                let at = e.cur;
                e.buf.insert(at, c);
                e.cur += 1;
            }
        }
        Key::Backspace => {
            if e.cur > 0 {
                let at = e.cur - 1;
                e.buf.remove(at);
                e.cur -= 1;
            }
        }
        Key::Delete => {
            if e.cur < e.buf.len() {
                let at = e.cur;
                e.buf.remove(at);
            }
        }
        Key::Left => e.cur = e.cur.saturating_sub(1),
        Key::Right => e.cur = (e.cur + 1).min(e.buf.len()),
        Key::Home => e.cur = 0,
        Key::End => e.cur = e.buf.len(),
        Key::Up => {
            if e.hpos > 0 {
                e.hpos -= 1;
                let line: Vec<char> = e.hist[e.hpos].chars().collect();
                e.cur = line.len();
                e.buf = line;
            }
        }
        Key::Down => {
            if e.hpos + 1 < e.hist.len() {
                e.hpos += 1;
                let line: Vec<char> = e.hist[e.hpos].chars().collect();
                e.cur = line.len();
                e.buf = line;
            } else {
                e.hpos = e.hist.len();
                e.buf.clear();
                e.cur = 0;
            }
        }
        Key::Enter => {
            let line: String = e.buf.iter().collect();
            e.buf.clear();
            e.cur = 0;
            if !line.trim().is_empty() && e.hist.last() != Some(&line) {
                e.hist.push(line.clone());
                if e.hist.len() > 200 {
                    e.hist.remove(0);
                }
            }
            e.hpos = e.hist.len();
            return Some(line);
        }
    }
    None
}

fn feed(k: Key, tx: &crossbeam_channel::Sender<String>) -> bool {
    match apply(k) {
        Some(line) => {
            crate::console::write(&format!("> {line}\n"));
            tx.send(line).is_ok()
        }
        None => {
            crate::console::redraw();
            true
        }
    }
}

static PROMPT_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set_mode(m: u8) {
    PROMPT_MODE.store(m, Ordering::Relaxed);
}

fn hosting_panel() -> bool {
    ["P_SERVER_UUID", "P_SERVER_LOCATION", "PTERODACTYL"].iter().any(|k| std::env::var_os(k).is_some()) || std::env::var("TERM").map(|t| t == "dumb").unwrap_or(false)
}

pub fn interactive() -> bool {
    match PROMPT_MODE.load(Ordering::Relaxed) {
        2 => false,
        1 => std::io::stdin().is_terminal(),
        _ => std::io::stdin().is_terminal() && std::io::stdout().is_terminal() && !hosting_panel(),
    }
}

#[cfg(windows)]
pub fn run(tx: crossbeam_channel::Sender<String>) -> bool {
    use windows_sys::Win32::System::Console::{GetConsoleMode, GetStdHandle, ReadConsoleInputW, SetConsoleMode, INPUT_RECORD, KEY_EVENT, STD_INPUT_HANDLE};
    unsafe {
        let h = GetStdHandle(STD_INPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(h, &mut mode) == 0 {
            return false;
        }
        if SetConsoleMode(h, (mode & !(0x0002 | 0x0004)) | 0x0001) == 0 {
            return false;
        }
        ACTIVE.store(true, Ordering::Relaxed);
        crate::console::redraw();
        let mut rec: [INPUT_RECORD; 16] = std::mem::zeroed();
        let mut pending_high: Option<u16> = None;
        loop {
            let mut n = 0u32;
            if ReadConsoleInputW(h, rec.as_mut_ptr(), rec.len() as u32, &mut n) == 0 {
                break;
            }
            for r in rec.iter().take(n as usize) {
                if r.EventType as u32 != KEY_EVENT as u32 {
                    continue;
                }
                let k = r.Event.KeyEvent;
                if k.bKeyDown == 0 {
                    continue;
                }
                let ch = k.uChar.UnicodeChar;
                let key = match k.wVirtualKeyCode {
                    0x0D => Some(Key::Enter),
                    0x08 => Some(Key::Backspace),
                    0x2E => Some(Key::Delete),
                    0x25 => Some(Key::Left),
                    0x27 => Some(Key::Right),
                    0x24 => Some(Key::Home),
                    0x23 => Some(Key::End),
                    0x26 => Some(Key::Up),
                    0x28 => Some(Key::Down),
                    _ if (0xD800..0xDC00).contains(&ch) => {
                        pending_high = Some(ch);
                        None
                    }
                    _ if (0xDC00..0xE000).contains(&ch) => pending_high.take().and_then(|hi| char::decode_utf16([hi, ch]).next().and_then(|c| c.ok())).map(Key::Char),
                    _ if ch >= 0x20 => char::from_u32(ch as u32).map(Key::Char),
                    _ => None,
                };
                if let Some(key) = key {
                    for _ in 0..k.wRepeatCount.max(1) {
                        if !feed(key, &tx) {
                            ACTIVE.store(false, Ordering::Relaxed);
                            return true;
                        }
                    }
                }
            }
        }
        ACTIVE.store(false, Ordering::Relaxed);
        true
    }
}

#[cfg(unix)]
pub fn run(tx: crossbeam_channel::Sender<String>) -> bool {
    use std::io::Read;
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(0, &mut t) != 0 {
            return false;
        }
        static mut ORIG: Option<libc::termios> = None;
        ORIG = Some(t);
        extern "C" fn restore() {
            unsafe {
                if let Some(o) = ORIG {
                    libc::tcsetattr(0, libc::TCSANOW, &o);
                }
            }
        }
        libc::atexit(restore);
        let mut raw = t;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO);
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        if libc::tcsetattr(0, libc::TCSANOW, &raw) != 0 {
            return false;
        }
    }
    ACTIVE.store(true, Ordering::Relaxed);
    crate::console::redraw();
    let mut stdin = std::io::stdin();
    let mut b = [0u8; 1];
    let mut utf: Vec<u8> = Vec::new();
    let mut esc: Vec<u8> = Vec::new();
    while let Ok(1) = stdin.read(&mut b) {
        let c = b[0];
        if !esc.is_empty() {
            esc.push(c);
            let key = match esc.as_slice() {
                [0x1b, b'['] | [0x1b, b'O'] | [0x1b, b'[', b'3'] | [0x1b, b'[', b'1'] | [0x1b, b'[', b'4'] => continue,
                [0x1b, _, b'A'] => Some(Key::Up),
                [0x1b, _, b'B'] => Some(Key::Down),
                [0x1b, _, b'C'] => Some(Key::Right),
                [0x1b, _, b'D'] => Some(Key::Left),
                [0x1b, _, b'H'] | [0x1b, b'[', b'1', b'~'] => Some(Key::Home),
                [0x1b, _, b'F'] | [0x1b, b'[', b'4', b'~'] => Some(Key::End),
                [0x1b, b'[', b'3', b'~'] => Some(Key::Delete),
                _ => None,
            };
            esc.clear();
            if let Some(k) = key {
                if !feed(k, &tx) {
                    break;
                }
            }
            continue;
        }
        let key = match c {
            0x1b => {
                esc.push(c);
                None
            }
            b'\r' | b'\n' => Some(Key::Enter),
            0x7f | 0x08 => Some(Key::Backspace),
            0x01 => Some(Key::Home),
            0x05 => Some(Key::End),
            c if c >= 0x80 => {
                utf.push(c);
                match std::str::from_utf8(&utf) {
                    Ok(s) => {
                        let ch = s.chars().next();
                        utf.clear();
                        ch.map(Key::Char)
                    }
                    Err(e) if e.error_len().is_some() || utf.len() > 4 => {
                        utf.clear();
                        None
                    }
                    Err(_) => None,
                }
            }
            c if c >= 0x20 => Some(Key::Char(c as char)),
            _ => None,
        };
        if let Some(k) = key {
            if !feed(k, &tx) {
                break;
            }
        }
    }
    ACTIVE.store(false, Ordering::Relaxed);
    true
}

#[cfg(not(any(windows, unix)))]
pub fn run(_tx: crossbeam_channel::Sender<String>) -> bool {
    false
}
