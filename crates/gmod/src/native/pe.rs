#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Jump,
    VarArgs(u8),
    Data,
}

pub struct Export {
    pub name: String,
    pub kind: Kind,
}

pub struct Image {
    pub bytes: Vec<u8>,
    pub slots_rva: u32,
    pub slot_count: usize,
}

const FILE_ALIGN: u32 = 0x200;
const SECT_ALIGN: u32 = 0x1000;
const STUB_SIZE: u32 = 48;

fn align(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

fn put16(b: &mut Vec<u8>, v: u16) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn put32(b: &mut Vec<u8>, v: u32) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn put64(b: &mut Vec<u8>, v: u64) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn stub(kind: Kind, stub_rva: u32, slot_rva: u32) -> Vec<u8> {
    let mut c = Vec::new();
    if let Kind::VarArgs(fixed) = kind {
        c.extend_from_slice(&[0x48, 0x89, 0x4C, 0x24, 0x08]);
        c.extend_from_slice(&[0x48, 0x89, 0x54, 0x24, 0x10]);
        c.extend_from_slice(&[0x4C, 0x89, 0x44, 0x24, 0x18]);
        c.extend_from_slice(&[0x4C, 0x89, 0x4C, 0x24, 0x20]);
        let disp = 8 * (fixed as u8 + 2);
        match fixed {
            0 => c.extend_from_slice(&[0x48, 0x8D, 0x54, 0x24, disp]),
            1 => c.extend_from_slice(&[0x4C, 0x8D, 0x44, 0x24, disp]),
            _ => c.extend_from_slice(&[0x4C, 0x8D, 0x4C, 0x24, disp]),
        }
    }
    let next = stub_rva + c.len() as u32 + 6;
    c.extend_from_slice(&[0xFF, 0x25]);
    c.extend_from_slice(&(slot_rva.wrapping_sub(next)).to_le_bytes());
    while (c.len() as u32) < STUB_SIZE {
        c.push(0xCC);
    }
    c
}

pub fn build(dll_name: &str, exports: &[Export]) -> Image {
    let n = exports.len() as u32;
    let text_rva = SECT_ALIGN;
    let text_size = (n * STUB_SIZE).max(16);
    let data_rva = align(text_rva + text_size, SECT_ALIGN);
    let data_size = (n * 8).max(16);
    let rdata_rva = align(data_rva + data_size, SECT_ALIGN);

    let mut order: Vec<usize> = (0..exports.len()).collect();
    order.sort_by(|&a, &b| exports[a].name.as_bytes().cmp(exports[b].name.as_bytes()));

    let dir_size = 40u32;
    let funcs_off = dir_size;
    let names_off = funcs_off + 4 * n;
    let ords_off = names_off + 4 * n;
    let strings_off = align(ords_off + 2 * n, 4);
    let mut strings = Vec::new();
    let dll_name_off = strings_off;
    strings.extend_from_slice(dll_name.as_bytes());
    strings.push(0);
    let mut name_rvas = vec![0u32; exports.len()];
    for &i in &order {
        name_rvas[i] = rdata_rva + strings_off + strings.len() as u32;
        strings.extend_from_slice(exports[i].name.as_bytes());
        strings.push(0);
    }
    let edata_size = strings_off + strings.len() as u32;
    let reloc_off_in_rdata = align(edata_size, 4);
    let reloc_rva = rdata_rva + reloc_off_in_rdata;
    let reloc_size = 12u32;
    let rdata_size = reloc_off_in_rdata + reloc_size;
    let image_size = align(rdata_rva + rdata_size, SECT_ALIGN);

    let text_raw = FILE_ALIGN;
    let text_raw_size = align(text_size, FILE_ALIGN);
    let data_raw = text_raw + text_raw_size;
    let data_raw_size = align(data_size, FILE_ALIGN);
    let rdata_raw = data_raw + data_raw_size;
    let rdata_raw_size = align(rdata_size, FILE_ALIGN);

    let mut b = Vec::new();
    b.extend_from_slice(b"MZ");
    b.resize(0x3C, 0);
    put32(&mut b, 0x40);
    b.extend_from_slice(b"PE\0\0");
    put16(&mut b, 0x8664);
    put16(&mut b, 3);
    put32(&mut b, 0);
    put32(&mut b, 0);
    put32(&mut b, 0);
    put16(&mut b, 240);
    put16(&mut b, 0x2022);
    put16(&mut b, 0x20B);
    b.push(14);
    b.push(0);
    put32(&mut b, text_raw_size);
    put32(&mut b, data_raw_size + rdata_raw_size);
    put32(&mut b, 0);
    put32(&mut b, 0);
    put32(&mut b, text_rva);
    put64(&mut b, 0x1_8000_0000);
    put32(&mut b, SECT_ALIGN);
    put32(&mut b, FILE_ALIGN);
    put16(&mut b, 6);
    put16(&mut b, 0);
    put16(&mut b, 0);
    put16(&mut b, 0);
    put16(&mut b, 6);
    put16(&mut b, 0);
    put32(&mut b, 0);
    put32(&mut b, image_size);
    put32(&mut b, FILE_ALIGN);
    put32(&mut b, 0);
    put16(&mut b, 2);
    put16(&mut b, 0x0160);
    put64(&mut b, 0x10_0000);
    put64(&mut b, 0x1000);
    put64(&mut b, 0x10_0000);
    put64(&mut b, 0x1000);
    put32(&mut b, 0);
    put32(&mut b, 16);
    for i in 0..16 {
        match i {
            0 => {
                put32(&mut b, rdata_rva);
                put32(&mut b, edata_size);
            }
            5 => {
                put32(&mut b, reloc_rva);
                put32(&mut b, reloc_size);
            }
            _ => {
                put32(&mut b, 0);
                put32(&mut b, 0);
            }
        }
    }
    let sections: [(&[u8; 8], u32, u32, u32, u32, u32); 3] = [
        (b".text\0\0\0", text_size, text_rva, text_raw_size, text_raw, 0x6000_0020),
        (b".data\0\0\0", data_size, data_rva, data_raw_size, data_raw, 0xC000_0040),
        (b".rdata\0\0", rdata_size, rdata_rva, rdata_raw_size, rdata_raw, 0x4000_0040),
    ];
    for (name, vsize, rva, rsize, raw, ch) in sections {
        b.extend_from_slice(name);
        put32(&mut b, vsize);
        put32(&mut b, rva);
        put32(&mut b, rsize);
        put32(&mut b, raw);
        put32(&mut b, 0);
        put32(&mut b, 0);
        put16(&mut b, 0);
        put16(&mut b, 0);
        put32(&mut b, ch);
    }
    b.resize(text_raw as usize, 0);

    let mut func_rvas = Vec::with_capacity(exports.len());
    for (i, e) in exports.iter().enumerate() {
        let slot_rva = data_rva + 8 * i as u32;
        let stub_rva = text_rva + STUB_SIZE * i as u32;
        match e.kind {
            Kind::Data => {
                b.extend_from_slice(&[0xCC; STUB_SIZE as usize]);
                func_rvas.push(slot_rva);
            }
            k => {
                b.extend_from_slice(&stub(k, stub_rva, slot_rva));
                func_rvas.push(stub_rva);
            }
        }
    }
    b.resize((data_raw + data_raw_size) as usize, 0);

    let base = b.len();
    put32(&mut b, 0);
    put32(&mut b, 0);
    put16(&mut b, 0);
    put16(&mut b, 0);
    put32(&mut b, rdata_rva + dll_name_off);
    put32(&mut b, 1);
    put32(&mut b, n);
    put32(&mut b, n);
    put32(&mut b, rdata_rva + funcs_off);
    put32(&mut b, rdata_rva + names_off);
    put32(&mut b, rdata_rva + ords_off);
    for r in &func_rvas {
        put32(&mut b, *r);
    }
    for &i in &order {
        put32(&mut b, name_rvas[i]);
    }
    for &i in &order {
        put16(&mut b, i as u16);
    }
    b.resize(base + strings_off as usize, 0);
    b.extend_from_slice(&strings);
    b.resize(base + reloc_off_in_rdata as usize, 0);
    put32(&mut b, text_rva);
    put32(&mut b, reloc_size);
    put16(&mut b, 0);
    put16(&mut b, 0);
    b.resize((rdata_raw + rdata_raw_size) as usize, 0);

    Image { bytes: b, slots_rva: data_rva, slot_count: exports.len() }
}
