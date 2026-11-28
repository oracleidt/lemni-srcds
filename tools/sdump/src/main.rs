#[cfg(not(windows))]
fn main() {
    eprintln!("sdump only runs on Windows");
}

#[cfg(windows)]
mod win {
    use anyhow::{bail, Context, Result};
    use serde::Serialize;
    use std::collections::{BTreeMap, HashMap, HashSet};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW, Process32NextW, MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};

    const PROP_STRIDE: usize = 0x80;

    pub struct Proc {
        h: HANDLE,
    }

    impl Drop for Proc {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.h) };
        }
    }

    impl Proc {
        fn read(&self, addr: u64, len: usize) -> Option<Vec<u8>> {
            let mut buf = vec![0u8; len];
            let mut got = 0usize;
            let ok = unsafe { ReadProcessMemory(self.h, addr as _, buf.as_mut_ptr() as _, len, &mut got) };
            if ok == 0 || got != len {
                None
            } else {
                Some(buf)
            }
        }
        fn cstr(&self, addr: u64) -> Option<String> {
            if addr == 0 {
                return None;
            }
            let mut out = Vec::new();
            let mut a = addr;
            loop {
                let chunk = self.read(a, 64)?;
                if let Some(p) = chunk.iter().position(|&c| c == 0) {
                    out.extend_from_slice(&chunk[..p]);
                    break;
                }
                out.extend_from_slice(&chunk);
                a += 64;
                if out.len() > 512 {
                    return None;
                }
            }
            if out.iter().all(|&c| (0x20..0x7f).contains(&c)) {
                Some(String::from_utf8(out).unwrap())
            } else {
                None
            }
        }
    }

    fn wide(s: &[u16]) -> String {
        let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
        String::from_utf16_lossy(&s[..end])
    }

    fn find_pid(name: &str) -> Result<u32> {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut ok = Process32FirstW(snap, &mut e);
            while ok != 0 {
                if wide(&e.szExeFile).eq_ignore_ascii_case(name) {
                    CloseHandle(snap);
                    return Ok(e.th32ProcessID);
                }
                ok = Process32NextW(snap, &mut e);
            }
            CloseHandle(snap);
        }
        bail!("process {name} not found")
    }

    fn find_module(pid: u32, name: &str) -> Result<(u64, usize)> {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid);
            let mut e: MODULEENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;
            let mut ok = Module32FirstW(snap, &mut e);
            while ok != 0 {
                if wide(&e.szModule).eq_ignore_ascii_case(name) {
                    CloseHandle(snap);
                    return Ok((e.modBaseAddr as u64, e.modBaseSize as usize));
                }
                ok = Module32NextW(snap, &mut e);
            }
            CloseHandle(snap);
        }
        bail!("module {name} not found")
    }

    #[derive(Serialize, Clone)]
    pub struct Prop {
        pub name: String,
        #[serde(rename = "type")]
        pub kind: i32,
        pub flags: u32,
        pub bits: i32,
        pub low: f32,
        pub high: f32,
        pub elements: i32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub exclude: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub table: Option<String>,
        pub offset: i32,
        pub high_low_mul: f32,
        pub element_stride: i32,
    }

    #[derive(Serialize)]
    pub struct Class {
        pub name: String,
        pub class_id: i32,
        pub table: String,
        pub addr: u64,
        pub next: u64,
        pub baseline_index: i32,
    }

    #[derive(Serialize)]
    pub struct Dump {
        pub classes: Vec<Class>,
        pub tables: BTreeMap<String, Vec<Prop>>,
    }

    struct Walker<'a> {
        p: &'a Proc,
        tables: BTreeMap<String, Vec<Prop>>,
        seen: HashSet<u64>,
        offset_field: usize,
    }

    impl Walker<'_> {
        fn table(&mut self, addr: u64) -> Option<String> {
            let hdr = self.p.read(addr, 0x18)?;
            let props = u64::from_le_bytes(hdr[0..8].try_into().unwrap());
            let n = i32::from_le_bytes(hdr[8..12].try_into().unwrap());
            let name = self.p.cstr(u64::from_le_bytes(hdr[16..24].try_into().unwrap()))?;
            if !self.seen.insert(addr) {
                return Some(name);
            }
            if !(0..=4096).contains(&n) {
                return None;
            }
            let raw = if n > 0 { self.p.read(props, n as usize * PROP_STRIDE)? } else { Vec::new() };
            let mut list = Vec::with_capacity(n as usize);
            for i in 0..n as usize {
                let b = &raw[i * PROP_STRIDE..(i + 1) * PROP_STRIDE];
                let rd_i = |o: usize| i32::from_le_bytes(b[o..o + 4].try_into().unwrap());
                let rd_f = |o: usize| f32::from_le_bytes(b[o..o + 4].try_into().unwrap());
                let rd_p = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
                let kind = rd_i(0x10);
                let dt_ptr = rd_p(0x68);
                let table = if kind == 6 && dt_ptr != 0 { self.table(dt_ptr) } else { None };
                list.push(Prop {
                    name: self.p.cstr(rd_p(0x48)).unwrap_or_default(),
                    kind,
                    flags: rd_i(0x54) as u32,
                    bits: rd_i(0x14),
                    low: rd_f(0x18),
                    high: rd_f(0x1c),
                    elements: rd_i(0x30),
                    exclude: self.p.cstr(rd_p(0x38)),
                    table,
                    offset: rd_i(self.offset_field),
                    high_low_mul: rd_f(0x50),
                    element_stride: rd_i(0x34),
                });
            }
            self.tables.insert(name.clone(), list);
            Some(name)
        }
    }

    pub fn run(out: &str) -> Result<()> {
        let pid = find_pid("srcds_win64.exe")?;
        let h = unsafe { OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_INFORMATION, 0, pid) };
        if h.is_null() {
            bail!("OpenProcess failed");
        }
        let p = Proc { h };
        let (base, size) = find_module(pid, "server.dll")?;
        eprintln!("server.dll at {base:#x} size {size:#x}");
        let mut image = vec![0u8; size];
        let page = 0x1000;
        for off in (0..size).step_by(page) {
            if let Some(b) = p.read(base + off as u64, page.min(size - off)) {
                image[off..off + b.len()].copy_from_slice(&b);
            }
        }
        let in_image = |a: u64| a >= base && a < base + size as u64;
        let str_at = |a: u64| -> Option<&str> {
            if !in_image(a) {
                return None;
            }
            let o = (a - base) as usize;
            let end = image[o..].iter().take(256).position(|&c| c == 0)?;
            let s = std::str::from_utf8(&image[o..o + end]).ok()?;
            if s.is_empty() || !s.bytes().all(|c| (0x20..0x7f).contains(&c)) {
                None
            } else {
                Some(s)
            }
        };
        let q = |o: usize| u64::from_le_bytes(image[o..o + 8].try_into().unwrap());
        let mut table_ok: HashMap<u64, bool> = HashMap::new();
        let mut is_table = |a: u64| -> bool {
            if let Some(&v) = table_ok.get(&a) {
                return v;
            }
            let v = (|| {
                if !in_image(a) {
                    return false;
                }
                let o = (a - base) as usize;
                if o + 0x18 > image.len() {
                    return false;
                }
                let props = q(o);
                let n = i32::from_le_bytes(image[o + 8..o + 12].try_into().unwrap());
                let name = q(o + 16);
                (0..=4096).contains(&n) && (n == 0 || in_image(props)) && str_at(name).is_some_and(|s| s.starts_with("DT_"))
            })();
            table_ok.insert(a, v);
            v
        };
        let mut classes = Vec::new();
        for o in (0..size.saturating_sub(0x20)).step_by(8) {
            let name = q(o);
            let table = q(o + 8);
            if !in_image(name) || !in_image(table) {
                continue;
            }
            if !is_table(table) {
                continue;
            }
            let Some(cname) = str_at(name) else { continue };
            if !cname.chars().next().is_some_and(|c| c.is_ascii_uppercase()) || cname.starts_with("DT_") {
                continue;
            }
            let next = q(o + 16);
            if next != 0 && !in_image(next) {
                continue;
            }
            let class_id = i32::from_le_bytes(image[o + 24..o + 28].try_into().unwrap());
            if !(0..4096).contains(&class_id) {
                continue;
            }
            let baseline_index = i32::from_le_bytes(image[o + 28..o + 32].try_into().unwrap());
            classes.push((cname.to_string(), table, class_id, base + o as u64, next, baseline_index));
        }
        eprintln!("found {} server classes", classes.len());
        let mut w = Walker { p: &p, tables: BTreeMap::new(), seen: HashSet::new(), offset_field: 0x70 };
        let mut out_classes = Vec::new();
        for (name, table, class_id, addr, next, baseline_index) in &classes {
            let t = w.table(*table).context("table walk")?;
            out_classes.push(Class { name: name.clone(), class_id: *class_id, table: t, addr: *addr, next: *next, baseline_index: *baseline_index });
        }
        out_classes.sort_by_key(|c| c.class_id);
        out_classes.dedup_by(|a, b| a.name == b.name && a.class_id == b.class_id);
        let dump = Dump { classes: out_classes, tables: w.tables };
        std::fs::write(out, serde_json::to_string_pretty(&dump)?)?;
        eprintln!("wrote {} classes, {} tables to {out}", dump.classes.len(), dump.tables.len());
        Ok(())
    }
}

#[cfg(windows)]
fn main() -> anyhow::Result<()> {
    let out = std::env::args().nth(1).unwrap_or_else(|| "sendtables.json".into());
    win::run(&out)
}
