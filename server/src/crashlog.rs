#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod imp {
    use std::ffi::{c_int, c_void, CStr};

    struct Buf {
        b: [u8; 512],
        n: usize,
    }

    impl Buf {
        fn new() -> Self {
            Buf { b: [0; 512], n: 0 }
        }
        fn s(&mut self, s: &[u8]) {
            for &c in s {
                if self.n < self.b.len() {
                    self.b[self.n] = c;
                    self.n += 1;
                }
            }
        }
        fn hex(&mut self, v: usize) {
            self.s(b"0x");
            let mut started = false;
            for i in (0..16).rev() {
                let d = (v >> (i * 4)) & 0xf;
                if d != 0 || started || i == 0 {
                    started = true;
                    self.s(&[b"0123456789abcdef"[d]]);
                }
            }
        }
        fn dec(&mut self, mut v: usize) {
            let mut t = [0u8; 20];
            let mut i = t.len();
            loop {
                i -= 1;
                t[i] = b'0' + (v % 10) as u8;
                v /= 10;
                if v == 0 {
                    break;
                }
            }
            self.s(&t[i..]);
        }
        fn flush(&mut self) {
            unsafe { libc::write(2, self.b.as_ptr() as *const c_void, self.n) };
            self.n = 0;
        }
    }

    unsafe fn describe(b: &mut Buf, addr: usize) -> bool {
        let mut info: libc::Dl_info = std::mem::zeroed();
        if addr == 0 || libc::dladdr(addr as *const c_void, &mut info) == 0 || info.dli_fname.is_null() {
            b.s(b"(no module)");
            return false;
        }
        let name = CStr::from_ptr(info.dli_fname).to_bytes();
        let short = name.rsplit(|&c| c == b'/').next().unwrap_or(name);
        b.s(short);
        b.s(b"+");
        b.hex(addr.wrapping_sub(info.dli_fbase as usize));
        if !info.dli_sname.is_null() {
            b.s(b" (");
            b.s(CStr::from_ptr(info.dli_sname).to_bytes());
            b.s(b"+");
            b.hex(addr.wrapping_sub(info.dli_saddr as usize));
            b.s(b")");
        }
        true
    }

    fn readable(addr: usize) -> bool {
        if addr < 4096 {
            return false;
        }
        let page = addr & !4095;
        let mut v = 0u8;
        unsafe { libc::mincore(page as *mut c_void, 4096, &mut v) == 0 }
    }

    extern "C" fn handler(sig: c_int, info: *mut libc::siginfo_t, ctx: *mut c_void) {
        unsafe {
            let uc = ctx as *const libc::ucontext_t;
            let rip = (*uc).uc_mcontext.gregs[libc::REG_RIP as usize] as usize;
            let rsp = (*uc).uc_mcontext.gregs[libc::REG_RSP as usize] as usize;
            let fault = if info.is_null() { 0 } else { (*info).si_addr() as usize };
            let mut b = Buf::new();
            b.s(b"\n[Lemni] fatal signal ");
            b.dec(sig as usize);
            b.s(b" at ");
            b.hex(rip);
            b.s(b" fault address ");
            b.hex(fault);
            b.s(b"\n[Lemni]   instruction: ");
            describe(&mut b, rip);
            b.flush();
            if readable(rsp) {
                let ret = *(rsp as *const usize);
                b.s(b"\n[Lemni]   return address: ");
                b.hex(ret);
                b.s(b" ");
                describe(&mut b, ret);
                b.flush();
                let mut shown = 0;
                for k in 1..256usize {
                    let p = rsp + k * 8;
                    if !readable(p) {
                        break;
                    }
                    let v = *(p as *const usize);
                    let mut i: libc::Dl_info = std::mem::zeroed();
                    if v > 65536 && libc::dladdr(v as *const c_void, &mut i) != 0 && !i.dli_sname.is_null() {
                        b.s(b"\n[Lemni]   stack: ");
                        describe(&mut b, v);
                        b.flush();
                        shown += 1;
                        if shown >= 12 {
                            break;
                        }
                    }
                }
            }
            crate::luawatch::crash_report(&mut |x: &[u8]| {
                b.s(x);
                b.flush();
            });
            b.s(b"\n[Lemni] the module named above is the most likely cause of this crash\n");
            b.flush();
        }
    }

    pub fn install() {
        unsafe {
            let size = 256 * 1024;
            let stk = libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0);
            if stk != libc::MAP_FAILED {
                let ss = libc::stack_t { ss_sp: stk, ss_flags: 0, ss_size: size };
                libc::sigaltstack(&ss, std::ptr::null_mut());
            }
            for sig in [libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGFPE] {
                let mut sa: libc::sigaction = std::mem::zeroed();
                sa.sa_sigaction = handler as usize;
                sa.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK | libc::SA_RESETHAND;
                libc::sigemptyset(&mut sa.sa_mask);
                libc::sigaction(sig, &sa, std::ptr::null_mut());
            }
        }
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub fn install() {
    imp::install();
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
pub fn install() {}
