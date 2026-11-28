use crate::{normalize, VfsError};
use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct GmaEntry {
    pub offset: u64,
    pub size: u64,
    pub crc: u32,
}

pub struct Gma {
    pub path: PathBuf,
    pub name: String,
    pub description: String,
    pub author: String,
    pub steam_id: u64,
    pub timestamp: u64,
    pub required: Vec<String>,
    pub files: HashMap<String, GmaEntry>,
    pub order: Vec<String>,
    pub wsid: u64,
    map: Arc<memmap2::Mmap>,
}

impl Gma {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, VfsError> {
        let path = path.as_ref().to_path_buf();
        let f = File::open(&path)?;
        let map = Arc::new(unsafe { memmap2::Mmap::map(&f)? });
        let d = &map[..];
        if d.len() < 5 || &d[0..4] != b"GMAD" {
            return Err(VfsError::Corrupt("gma ident"));
        }
        let version = d[4];
        let mut p = 5usize;
        let take = |p: &mut usize, n: usize| -> Result<&[u8], VfsError> {
            let s = d.get(*p..*p + n).ok_or(VfsError::Corrupt("gma truncated"))?;
            *p += n;
            Ok(s)
        };
        let cs = |p: &mut usize| -> Result<String, VfsError> {
            let rest = d.get(*p..).ok_or(VfsError::Corrupt("gma truncated"))?;
            let e = rest.iter().position(|&c| c == 0).ok_or(VfsError::Corrupt("gma string"))?;
            *p += e + 1;
            Ok(String::from_utf8_lossy(&rest[..e]).into_owned())
        };
        let steam_id = u64::from_le_bytes(take(&mut p, 8)?.try_into().unwrap());
        let timestamp = u64::from_le_bytes(take(&mut p, 8)?.try_into().unwrap());
        let mut required = Vec::new();
        if version > 1 {
            loop {
                let s = cs(&mut p)?;
                if s.is_empty() {
                    break;
                }
                required.push(s);
            }
        }
        let name = cs(&mut p)?;
        let description = cs(&mut p)?;
        let author = cs(&mut p)?;
        let _addon_version = take(&mut p, 4)?;
        let mut list = Vec::new();
        loop {
            let num = u32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap());
            if num == 0 {
                break;
            }
            let fname = cs(&mut p)?;
            let size = i64::from_le_bytes(take(&mut p, 8)?.try_into().unwrap()).max(0) as u64;
            let crc = u32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap());
            list.push((fname, size, crc));
        }
        let mut off = p as u64;
        let mut files = HashMap::with_capacity(list.len());
        let mut order = Vec::with_capacity(list.len());
        for (fname, size, crc) in list {
            if off + size > d.len() as u64 {
                return Err(VfsError::Corrupt("gma file data"));
            }
            let k = normalize(&fname);
            order.push(k.clone());
            files.insert(k, GmaEntry { offset: off, size, crc });
            off += size;
        }
        Ok(Self { path, name, description, author, steam_id, timestamp, required, files, order, wsid: 0, map })
    }

    pub fn read(&self, path: &str) -> Option<&[u8]> {
        let e = self.files.get(&normalize(path))?;
        self.map.get(e.offset as usize..(e.offset + e.size) as usize)
    }

    pub fn verify(&self, path: &str) -> bool {
        match (self.files.get(&normalize(path)), self.read(path)) {
            (Some(e), Some(d)) => e.crc == 0 || crc32fast::hash(d) == e.crc,
            _ => false,
        }
    }
}
