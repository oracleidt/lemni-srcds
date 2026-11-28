use std::alloc::{GlobalAlloc, Layout};
use std::cell::Cell;
use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};

pub struct Prof;

thread_local! {
    static IN: Cell<bool> = const { Cell::new(false) };
}

const BIG: usize = 32 * 1024;
const RATE: u64 = 509;

static CNT: AtomicU64 = AtomicU64::new(0);
static LIVE: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static PEAK: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static PEAKSNAP: parking_lot::Mutex<bool> = parking_lot::const_mutex(false);

struct State {
    live: HashMap<usize, (usize, u32)>,
    stacks: Vec<Vec<usize>>,
    index: HashMap<Vec<usize>, u32>,
}

static STATE: parking_lot::Mutex<Option<State>> = parking_lot::const_mutex(None);

fn guard<R>(f: impl FnOnce() -> R) -> Option<R> {
    let ok = IN.try_with(|c| if c.get() { false } else { c.set(true); true }).unwrap_or(false);
    if !ok {
        return None;
    }
    let r = f();
    let _ = IN.try_with(|c| c.set(false));
    Some(r)
}

fn track(p: *mut u8, size: usize) {
    let now = LIVE.fetch_add(size as isize, Ordering::Relaxed) + size as isize;
    if now > PEAK.load(Ordering::Relaxed) + (8 << 20) {
        PEAK.store(now, Ordering::Relaxed);
        if let Ok(p) = std::env::var("LEMNI_MEMPROF") {
            if let Some(_g) = PEAKSNAP.try_lock() {
                dump(&format!("{p}.peak.txt"));
            }
        }
    }
    let weight = if size >= BIG {
        size
    } else {
        if CNT.fetch_add(1, Ordering::Relaxed) % RATE != 0 {
            return;
        }
        size * RATE as usize
    };
    guard(|| {
        let mut ips = Vec::with_capacity(32);
        unsafe {
            backtrace::trace_unsynchronized(|f| {
                ips.push(f.ip() as usize);
                ips.len() < 32
            });
        }
        let mut g = STATE.lock();
        let st = g.get_or_insert_with(|| State { live: HashMap::new(), stacks: Vec::new(), index: HashMap::new() });
        let id = match st.index.get(&ips) {
            Some(&i) => i,
            None => {
                let i = st.stacks.len() as u32;
                st.stacks.push(ips.clone());
                st.index.insert(ips, i);
                i
            }
        };
        st.live.insert(p as usize, (weight, id));
    });
}

fn untrack(p: *mut u8) {
    guard(|| {
        if let Some(st) = STATE.lock().as_mut() {
            st.live.remove(&(p as usize));
        }
    });
}

unsafe impl GlobalAlloc for Prof {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = mimalloc::MiMalloc.alloc(l);
        if !p.is_null() {
            track(p, l.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = mimalloc::MiMalloc.alloc_zeroed(l);
        if !p.is_null() {
            track(p, l.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Ordering::Relaxed);
        untrack(p);
        mimalloc::MiMalloc.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        LIVE.fetch_sub(l.size() as isize, Ordering::Relaxed);
        untrack(p);
        let np = mimalloc::MiMalloc.realloc(p, l, n);
        if !np.is_null() {
            track(np, n);
        }
        np
    }
}

fn name(ip: usize) -> String {
    let mut out = String::new();
    backtrace::resolve(ip as *mut std::ffi::c_void, |s| {
        if out.is_empty() {
            if let Some(n) = s.name() {
                out = format!("{n:#}");
            }
        }
    });
    if out.is_empty() {
        out = format!("{ip:#x}");
    }
    out
}

fn boring(n: &str) -> bool {
    n.starts_with("alloc::") || n.starts_with("core::") || n.starts_with("std::") || n.starts_with("lemni::memprof") || n.starts_with("backtrace::") || n.starts_with("hashbrown::") || n.starts_with("<alloc::") || n.starts_with("<core::") || n.starts_with("<std::") || n.starts_with("<hashbrown::") || n.contains("__rust") || n.starts_with("mi_") || n.starts_with("_mi_") || n.starts_with("<lemni::memprof")
}

extern "C" {
    fn mi_process_info(a: *mut usize, b: *mut usize, c: *mut usize, rss: *mut usize, prss: *mut usize, commit: *mut usize, pcommit: *mut usize, faults: *mut usize);
}

pub fn dump(path: &str) {
    guard(|| {
        let (per, stacks) = {
            let g = STATE.lock();
            let Some(st) = g.as_ref() else { return };
            let mut per: HashMap<u32, (usize, usize)> = HashMap::new();
            for &(w, id) in st.live.values() {
                let e = per.entry(id).or_default();
                e.0 += w;
                e.1 += 1;
            }
            (per, st.stacks.clone())
        };
        let mut cache: HashMap<usize, String> = HashMap::new();
        let mut by_site: HashMap<String, usize> = HashMap::new();
        let mut rows: Vec<(usize, usize, Vec<String>)> = Vec::new();
        let mut total = 0usize;
        for (id, (w, c)) in per {
            total += w;
            let frames: Vec<String> = stacks[id as usize].iter().map(|&ip| cache.entry(ip).or_insert_with(|| name(ip)).clone()).filter(|n| !boring(n)).take(10).collect();
            let site = frames.first().cloned().unwrap_or_default();
            *by_site.entry(site).or_default() += w;
            rows.push((w, c, frames));
        }
        rows.sort_by(|a, b| b.0.cmp(&a.0));
        let mut sites: Vec<_> = by_site.into_iter().collect();
        sites.sort_by(|a, b| b.1.cmp(&a.1));
        let Ok(mut f) = std::fs::File::create(path) else { return };
        let (mut a, mut b, mut c, mut rss, mut prss, mut commit, mut pcommit, mut faults) = (0, 0, 0, 0, 0, 0, 0, 0);
        unsafe { mi_process_info(&mut a, &mut b, &mut c, &mut rss, &mut prss, &mut commit, &mut pcommit, &mut faults) };
        let _ = writeln!(f, "exact live {:.1} MB  peak {:.1} MB  sampled {:.1} MB  rss {:.1} MB  commit {:.1} MB  peak commit {:.1} MB", LIVE.load(Ordering::Relaxed) as f64 / 1048576.0, PEAK.load(Ordering::Relaxed) as f64 / 1048576.0, total as f64 / 1048576.0, rss as f64 / 1048576.0, commit as f64 / 1048576.0, pcommit as f64 / 1048576.0);
        for (s, w) in sites.iter().take(60) {
            let _ = writeln!(f, "{:8.2} MB  {}", *w as f64 / 1048576.0, s);
        }
        let _ = writeln!(f);
        for (w, c, fr) in rows.iter().take(80) {
            let _ = writeln!(f, "{:8.2} MB x{}", *w as f64 / 1048576.0, c);
            for n in fr {
                let _ = writeln!(f, "      {n}");
            }
        }
    });
}

pub fn start() {
    let Some(path) = std::env::var_os("LEMNI_MEMPROF") else { return };
    let path = path.to_string_lossy().to_string();
    let at: u64 = std::env::var("LEMNI_MEMPROF_AT").ok().and_then(|s| s.parse().ok()).unwrap_or(25);
    std::thread::spawn(move || {
        let mut n = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_secs(if n == 0 { at } else { 30 }));
            dump(&format!("{path}.{n}.txt"));
            n += 1;
        }
    });
}
