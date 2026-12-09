#[cfg(windows)]
pub fn start() {
    use std::collections::HashMap;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::System::Diagnostics::Debug::{GetThreadContext, SymFromAddr, SymInitialize, SymSetOptions, CONTEXT, CONTEXT_CONTROL_AMD64, SYMBOL_INFO, SYMOPT_DEFERRED_LOADS, SYMOPT_UNDNAME};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadId, OpenThread, ResumeThread, SuspendThread, THREAD_GET_CONTEXT, THREAD_QUERY_INFORMATION, THREAD_SUSPEND_RESUME};

    let Ok(spec) = std::env::var("LEMNI_SAMPLE") else { return };
    let mut it = spec.splitn(3, ':');
    let delay: u64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(30);
    let dur: u64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(30);
    let out = it.next().unwrap_or("lemni_samples.txt").to_string();
    let h = unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, GetCurrentThreadId()) };
    if h.is_null() {
        return;
    }
    let h = h as usize;
    std::thread::spawn(move || {
        let h = h as windows_sys::Win32::Foundation::HANDLE;
        let all = std::env::var_os("LEMNI_SAMPLE_ALL").is_some();
        std::thread::sleep(Duration::from_secs(delay));
        let mut counts: HashMap<u64, u32> = HashMap::new();
        let mut callers: HashMap<(u64, [u64; 5]), u32> = HashMap::new();
        let (base, size) = unsafe {
            let m = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()) as *const u8;
            let pe = *(m.add(0x3c) as *const u32) as usize;
            let size = *(m.add(pe + 24 + 56) as *const u32) as u64;
            (m as u64, size)
        };
        let end = Instant::now() + Duration::from_secs(dur);
        let mut total = 0u32;
        while Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
            unsafe {
                if SuspendThread(h) == u32::MAX {
                    continue;
                }
                let mut ctx: Box<CONTEXT> = Box::new(std::mem::zeroed());
                ctx.ContextFlags = CONTEXT_CONTROL_AMD64;
                if GetThreadContext(h, &mut *ctx) != 0 {
                    *counts.entry(ctx.Rip).or_default() += 1;
                    total += 1;
                    if all || !(ctx.Rip >= base && ctx.Rip < base + size) {
                        let sp = ctx.Rsp as *const u64;
                        let mut chain = [0u64; 5];
                        let mut n = 0;
                        let mut mbi: windows_sys::Win32::System::Memory::MEMORY_BASIC_INFORMATION = std::mem::zeroed();
                        let lim = if windows_sys::Win32::System::Memory::VirtualQuery(sp as *const _, &mut mbi, std::mem::size_of::<windows_sys::Win32::System::Memory::MEMORY_BASIC_INFORMATION>()) != 0 {
                            ((mbi.BaseAddress as u64 + mbi.RegionSize as u64).saturating_sub(ctx.Rsp) / 8) as usize
                        } else {
                            0
                        };
                        for k in 0..lim.min(2048) {
                            let v = std::ptr::read_volatile(sp.add(k));
                            if v >= base && v < base + size {
                                chain[n] = v;
                                n += 1;
                                if n == 5 {
                                    break;
                                }
                            }
                        }
                        *callers.entry((ctx.Rip, chain)).or_default() += 1;
                    }
                }
                ResumeThread(h);
            }
        }
        let mut byname: HashMap<String, u32> = HashMap::new();
        unsafe {
            let proc = GetCurrentProcess();
            SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS);
            SymInitialize(proc, std::ptr::null(), 1);
            let mut buf = vec![0u64; (std::mem::size_of::<SYMBOL_INFO>() + 512) / 8 + 1];
            for (rip, c) in counts {
                let si = buf.as_mut_ptr() as *mut SYMBOL_INFO;
                (*si).SizeOfStruct = std::mem::size_of::<SYMBOL_INFO>() as u32;
                (*si).MaxNameLen = 500;
                let mut disp = 0u64;
                let name = if SymFromAddr(proc, rip, &mut disp, si) != 0 {
                    let n = (*si).NameLen as usize;
                    let p = (*si).Name.as_ptr() as *const u8;
                    String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()
                } else {
                    "(no symbol: JIT code or system)".to_string()
                };
                *byname.entry(name).or_default() += c;
            }
        }
        let mut chains: HashMap<String, u32> = HashMap::new();
        unsafe {
            let proc = GetCurrentProcess();
            let mut buf = vec![0u64; (std::mem::size_of::<SYMBOL_INFO>() + 512) / 8 + 1];
            let mut name_of = |a: u64| -> String {
                let si = buf.as_mut_ptr() as *mut SYMBOL_INFO;
                (*si).SizeOfStruct = std::mem::size_of::<SYMBOL_INFO>() as u32;
                (*si).MaxNameLen = 500;
                let mut disp = 0u64;
                if SymFromAddr(proc, a, &mut disp, si) != 0 {
                    let p = (*si).Name.as_ptr() as *const u8;
                    String::from_utf8_lossy(std::slice::from_raw_parts(p, (*si).NameLen as usize)).into_owned()
                } else {
                    format!("{a:#x}")
                }
            };
            for ((rip, chain), c) in callers {
                let mut key = name_of(rip);
                for a in chain.iter().filter(|a| **a != 0) {
                    key.push_str(" <- ");
                    key.push_str(&name_of(*a));
                }
                *chains.entry(key).or_default() += c;
            }
        }
        let mut cv: Vec<(String, u32)> = chains.into_iter().filter(|(k, _)| !k.starts_with("ZwWaitForSingleObject") && !k.starts_with("ZwYield")).collect();
        cv.sort_by(|a, b| b.1.cmp(&a.1));
        let mut v: Vec<(String, u32)> = byname.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        let mut text = format!("{total} samples over {dur} s\n");
        for (n, c) in v.iter().take(120) {
            text.push_str(&format!("{:6.2}%  {}\n", *c as f64 * 100.0 / total.max(1) as f64, n));
        }
        text.push_str("
external samples by caller:
");
        for (n, c) in cv.iter().take(if all { 400 } else { 40 }) {
            text.push_str(&format!("{:6.2}%  {}
", *c as f64 * 100.0 / total.max(1) as f64, n));
        }
        let _ = std::fs::write(&out, text);
    });
}

#[cfg(not(windows))]
pub fn start() {}
