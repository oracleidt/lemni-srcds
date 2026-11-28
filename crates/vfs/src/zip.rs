use crate::{normalize, VfsError};
use std::collections::HashMap;
use std::path::Path;

pub struct ZipEntry {
    pub method: u16,
    pub csize: u32,
    pub size: u32,
    pub local: u32,
}

pub struct Zip {
    map: memmap2::Mmap,
    base: usize,
    len: usize,
    pub entries: HashMap<String, ZipEntry>,
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}

impl Zip {
    pub fn open_region(path: &Path, base: u64, len: u64) -> Result<Self, VfsError> {
        let f = std::fs::File::open(path)?;
        let map = unsafe { memmap2::Mmap::map(&f)? };
        let base = base as usize;
        let len = len as usize;
        if base.checked_add(len).map(|e| e > map.len()).unwrap_or(true) {
            return Err(VfsError::Corrupt("zip region out of bounds"));
        }
        let mut z = Zip { map, base, len, entries: HashMap::new() };
        z.index()?;
        Ok(z)
    }

    fn data(&self) -> &[u8] {
        &self.map[self.base..self.base + self.len]
    }

    fn index(&mut self) -> Result<(), VfsError> {
        let d = self.data();
        if d.len() < 22 {
            return Ok(());
        }
        let lo = d.len().saturating_sub(65557);
        let mut eocd = None;
        let mut i = d.len() - 22;
        loop {
            if u32_at(d, i) == Some(0x0605_4b50) {
                eocd = Some(i);
                break;
            }
            if i == lo {
                break;
            }
            i -= 1;
        }
        let Some(e) = eocd else { return Err(VfsError::Corrupt("zip eocd")) };
        let count = u16_at(d, e + 10).unwrap_or(0) as usize;
        let mut o = u32_at(d, e + 16).unwrap_or(0) as usize;
        let mut entries = HashMap::with_capacity(count);
        for _ in 0..count {
            if u32_at(d, o) != Some(0x0201_4b50) {
                break;
            }
            let method = u16_at(d, o + 10).unwrap_or(0);
            let csize = u32_at(d, o + 20).unwrap_or(0);
            let size = u32_at(d, o + 24).unwrap_or(0);
            let nlen = u16_at(d, o + 28).unwrap_or(0) as usize;
            let xlen = u16_at(d, o + 30).unwrap_or(0) as usize;
            let clen = u16_at(d, o + 32).unwrap_or(0) as usize;
            let local = u32_at(d, o + 42).unwrap_or(0);
            let Some(name) = d.get(o + 46..o + 46 + nlen) else { break };
            let name = normalize(&String::from_utf8_lossy(name));
            if !name.is_empty() {
                entries.insert(name, ZipEntry { method, csize, size, local });
            }
            o += 46 + nlen + xlen + clen;
        }
        self.entries = entries;
        Ok(())
    }

    pub fn read(&self, path: &str) -> Option<Vec<u8>> {
        let e = self.entries.get(path)?;
        let d = self.data();
        let lo = e.local as usize;
        if u32_at(d, lo)? != 0x0403_4b50 {
            return None;
        }
        let nlen = u16_at(d, lo + 26)? as usize;
        let xlen = u16_at(d, lo + 28)? as usize;
        let start = lo + 30 + nlen + xlen;
        let raw = d.get(start..start + e.csize as usize)?;
        match e.method {
            0 => Some(raw.to_vec()),
            14 => {
                let psize = u16_at(raw, 2)? as usize;
                let props = raw.get(4..4 + psize)?;
                if props.len() < 5 {
                    return None;
                }
                let mut stream = Vec::with_capacity(13 + raw.len());
                stream.extend_from_slice(&props[..5]);
                stream.extend_from_slice(&(e.size as u64).to_le_bytes());
                stream.extend_from_slice(raw.get(4 + psize..)?);
                let mut out = Vec::with_capacity(e.size as usize);
                lzma_rs::lzma_decompress(&mut std::io::Cursor::new(stream), &mut out).ok()?;
                out.truncate(e.size as usize);
                Some(out)
            }
            _ => None,
        }
    }
}
