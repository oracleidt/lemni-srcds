pub const SLOTS_SYMBOL: &str = "lemni_slots";

const PAGE: u64 = 0x1000;
const EHDR: u64 = 64;
const PHDR: u64 = 56;
const PHNUM: u64 = 4;
const SYM: u64 = 24;
const STUB: u64 = 8;
const DYN_ENTRIES: u64 = 7;

pub struct Image {
    pub bytes: Vec<u8>,
}

fn align(v: u64, a: u64) -> u64 {
    v.div_ceil(a) * a
}

fn elf_hash(name: &[u8]) -> u32 {
    let mut h: u32 = 0;
    for &c in name {
        h = (h << 4).wrapping_add(c as u32);
        let g = h & 0xf000_0000;
        if g != 0 {
            h ^= g >> 24;
        }
        h &= !g;
    }
    h
}

fn put(buf: &mut [u8], off: u64, data: &[u8]) {
    let o = off as usize;
    buf[o..o + data.len()].copy_from_slice(data);
}

fn sym(name: u32, info: u8, value: u64, size: u64) -> [u8; 24] {
    let mut s = [0u8; 24];
    s[0..4].copy_from_slice(&name.to_le_bytes());
    s[4] = info;
    s[5] = 0;
    s[6..8].copy_from_slice(&1u16.to_le_bytes());
    s[8..16].copy_from_slice(&value.to_le_bytes());
    s[16..24].copy_from_slice(&size.to_le_bytes());
    s
}

fn phdr(kind: u32, flags: u32, off: u64, size: u64, align: u64) -> [u8; 56] {
    let mut p = [0u8; 56];
    p[0..4].copy_from_slice(&kind.to_le_bytes());
    p[4..8].copy_from_slice(&flags.to_le_bytes());
    p[8..16].copy_from_slice(&off.to_le_bytes());
    p[16..24].copy_from_slice(&off.to_le_bytes());
    p[24..32].copy_from_slice(&off.to_le_bytes());
    p[32..40].copy_from_slice(&size.to_le_bytes());
    p[40..48].copy_from_slice(&size.to_le_bytes());
    p[48..56].copy_from_slice(&align.to_le_bytes());
    p
}

pub fn build(soname: &str, funcs: &[String], datas: &[String]) -> Image {
    let mut strtab: Vec<u8> = vec![0];
    let mut add_str = |s: &str| -> u32 {
        let o = strtab.len() as u32;
        strtab.extend_from_slice(s.as_bytes());
        strtab.push(0);
        o
    };
    let soname_off = add_str(soname);
    let func_names: Vec<u32> = funcs.iter().map(|n| add_str(n)).collect();
    let data_names: Vec<u32> = datas.iter().map(|n| add_str(n)).collect();
    let slots_name = add_str(SLOTS_SYMBOL);
    let nf = funcs.len() as u64;
    let nd = datas.len() as u64;
    let nsyms = 1 + nf + nd + 1;
    let nbucket = (nsyms / 2).max(1);

    let hash_off = align(EHDR + PHDR * PHNUM, 8);
    let hash_size = 4 * (2 + nbucket + nsyms);
    let dynsym_off = align(hash_off + hash_size, 8);
    let dynstr_off = dynsym_off + SYM * nsyms;
    let text_off = align(dynstr_off + strtab.len() as u64, 16);
    let seg1_end = text_off + STUB * nf;

    let seg2_off = align(seg1_end, PAGE);
    let dyn_off = seg2_off;
    let slots_off = align(dyn_off + 16 * DYN_ENTRIES, 8);
    let data_off = slots_off + 8 * nf;
    let seg2_end = data_off + 8 * nd.max(1);

    let mut b = vec![0u8; seg2_end as usize];

    let mut eh = [0u8; 64];
    eh[0..4].copy_from_slice(b"\x7fELF");
    eh[4] = 2;
    eh[5] = 1;
    eh[6] = 1;
    eh[16..18].copy_from_slice(&3u16.to_le_bytes());
    eh[18..20].copy_from_slice(&62u16.to_le_bytes());
    eh[20..24].copy_from_slice(&1u32.to_le_bytes());
    eh[32..40].copy_from_slice(&EHDR.to_le_bytes());
    eh[52..54].copy_from_slice(&(EHDR as u16).to_le_bytes());
    eh[54..56].copy_from_slice(&(PHDR as u16).to_le_bytes());
    eh[56..58].copy_from_slice(&(PHNUM as u16).to_le_bytes());
    eh[58..60].copy_from_slice(&64u16.to_le_bytes());
    put(&mut b, 0, &eh);

    put(&mut b, EHDR, &phdr(1, 5, 0, seg1_end, PAGE));
    put(&mut b, EHDR + PHDR, &phdr(1, 6, seg2_off, seg2_end - seg2_off, PAGE));
    put(&mut b, EHDR + PHDR * 2, &phdr(2, 6, dyn_off, 16 * DYN_ENTRIES, 8));
    let mut stack = [0u8; 56];
    stack[0..4].copy_from_slice(&0x6474_e551u32.to_le_bytes());
    stack[4..8].copy_from_slice(&6u32.to_le_bytes());
    stack[48..56].copy_from_slice(&16u64.to_le_bytes());
    put(&mut b, EHDR + PHDR * 3, &stack);

    let mut syms: Vec<([u8; 24], Vec<u8>)> = Vec::new();
    syms.push(([0u8; 24], Vec::new()));
    for (i, n) in funcs.iter().enumerate() {
        let addr = text_off + STUB * i as u64;
        syms.push((sym(func_names[i], (1 << 4) | 2, addr, STUB), n.as_bytes().to_vec()));
    }
    for (i, n) in datas.iter().enumerate() {
        let addr = data_off + 8 * i as u64;
        syms.push((sym(data_names[i], (1 << 4) | 1, addr, 8), n.as_bytes().to_vec()));
    }
    syms.push((sym(slots_name, (1 << 4) | 1, slots_off, 8 * nf.max(1)), SLOTS_SYMBOL.as_bytes().to_vec()));

    let mut buckets = vec![0u32; nbucket as usize];
    let mut chains = vec![0u32; nsyms as usize];
    for (i, (_, name)) in syms.iter().enumerate().skip(1) {
        let h = (elf_hash(name) as u64 % nbucket) as usize;
        chains[i] = buckets[h];
        buckets[h] = i as u32;
    }
    let mut hash = Vec::with_capacity(hash_size as usize);
    hash.extend_from_slice(&(nbucket as u32).to_le_bytes());
    hash.extend_from_slice(&(nsyms as u32).to_le_bytes());
    for v in buckets {
        hash.extend_from_slice(&v.to_le_bytes());
    }
    for v in chains {
        hash.extend_from_slice(&v.to_le_bytes());
    }
    put(&mut b, hash_off, &hash);

    for (i, (s, _)) in syms.iter().enumerate() {
        put(&mut b, dynsym_off + SYM * i as u64, s);
    }
    put(&mut b, dynstr_off, &strtab);

    for i in 0..nf {
        let at = text_off + STUB * i;
        let slot = slots_off + 8 * i;
        let disp = (slot as i64 - (at as i64 + 6)) as i32;
        let mut stub = [0xCCu8; 8];
        stub[0] = 0xFF;
        stub[1] = 0x25;
        stub[2..6].copy_from_slice(&disp.to_le_bytes());
        put(&mut b, at, &stub);
    }

    let dynamic: [(u64, u64); 7] = [(4, hash_off), (5, dynstr_off), (6, dynsym_off), (10, strtab.len() as u64), (11, SYM), (14, soname_off as u64), (0, 0)];
    for (i, (tag, val)) in dynamic.iter().enumerate() {
        put(&mut b, dyn_off + 16 * i as u64, &tag.to_le_bytes());
        put(&mut b, dyn_off + 16 * i as u64 + 8, &val.to_le_bytes());
    }

    Image { bytes: b }
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn u64_at(d: &[u8], o: usize) -> Option<u64> {
    d.get(o..o + 8).map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

pub fn needed(data: &[u8]) -> Result<Vec<String>, String> {
    if data.len() < 64 || &data[0..4] != b"\x7fELF" {
        return Err("not an ELF file".into());
    }
    if data[4] != 2 || data[5] != 1 {
        return Err("not a 64-bit little-endian ELF (a 32-bit module cannot load in a 64-bit server)".into());
    }
    let phoff = u64_at(data, 32).ok_or("truncated header")? as usize;
    let phentsize = u16_at(data, 54).ok_or("truncated header")? as usize;
    let phnum = u16_at(data, 56).ok_or("truncated header")? as usize;
    let mut loads: Vec<(u64, u64, u64)> = Vec::new();
    let mut dynamic: Option<(u64, u64)> = None;
    for i in 0..phnum {
        let p = phoff + i * phentsize;
        let kind = u32_at(data, p).ok_or("truncated program header")?;
        let off = u64_at(data, p + 8).ok_or("truncated program header")?;
        let vaddr = u64_at(data, p + 16).ok_or("truncated program header")?;
        let filesz = u64_at(data, p + 32).ok_or("truncated program header")?;
        match kind {
            1 => loads.push((vaddr, off, filesz)),
            2 => dynamic = Some((off, filesz)),
            _ => {}
        }
    }
    let Some((doff, dsize)) = dynamic else { return Ok(Vec::new()) };
    let mut needed_offs = Vec::new();
    let mut strtab_vaddr = None;
    let mut o = doff as usize;
    let end = (doff + dsize) as usize;
    while o + 16 <= end {
        let tag = u64_at(data, o).ok_or("truncated dynamic section")?;
        let val = u64_at(data, o + 8).ok_or("truncated dynamic section")?;
        match tag {
            0 => break,
            1 => needed_offs.push(val),
            5 => strtab_vaddr = Some(val),
            _ => {}
        }
        o += 16;
    }
    let Some(sv) = strtab_vaddr else { return Ok(Vec::new()) };
    let Some(&(lv, lo, _)) = loads.iter().find(|(v, _, sz)| sv >= *v && sv < v + sz) else { return Err("string table outside loaded segments".into()) };
    let str_file = sv - lv + lo;
    let mut out = Vec::new();
    for n in needed_offs {
        let start = (str_file + n) as usize;
        let Some(rest) = data.get(start..) else { continue };
        let len = rest.iter().position(|&c| c == 0).unwrap_or(rest.len());
        out.push(String::from_utf8_lossy(&rest[..len]).into_owned());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_roundtrip() {
        let funcs: Vec<String> = ["lua_gettop", "lua_pushstring", "Msg", "_Z6ConMsgPKcz"].iter().map(|s| s.to_string()).collect();
        let datas = vec!["g_pFullFileSystem".to_string()];
        let img = build("lua_shared.so", &funcs, &datas);
        assert_eq!(&img.bytes[0..4], b"ELF");
        assert!(needed(&img.bytes).unwrap().is_empty());
        if let Some(dir) = std::env::var_os("LEMNI_ELF_DUMP") {
            let names: Vec<String> = std::fs::read_to_string(std::path::Path::new(&dir).join("exports.txt")).map(|t| t.lines().map(str::to_string).collect()).unwrap_or(funcs.clone());
            let img = build("lua_shared.so", &names, &["g_pFullFileSystem".to_string(), "cvar".to_string()]);
            std::fs::write(std::path::Path::new(&dir).join("lua_shared.so"), &img.bytes).unwrap();
        }
        if let Some(m) = std::env::var_os("LEMNI_ELF_MODULE") {
            let data = std::fs::read(&m).unwrap();
            println!("NEEDED {:?}", needed(&data).unwrap());
        }
    }
}
