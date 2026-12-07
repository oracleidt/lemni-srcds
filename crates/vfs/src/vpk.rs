use crate::{normalize, VfsError};
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const VPK_SIG: u32 = 0x55aa_1234;
const DIR_ARCHIVE: u16 = 0x7fff;
const MAX_OPEN_SHARDS: usize = 8;

#[derive(Debug, Clone)]
pub struct VpkEntry {
    pub crc: u32,
    pub preload: Vec<u8>,
    pub archive: u16,
    pub offset: u32,
    pub length: u32,
}

impl VpkEntry {
    pub fn size(&self) -> u64 {
        self.preload.len() as u64 + self.length as u64
    }
}

pub struct Vpk {
    pub dir_path: PathBuf,
    base: String,
    data_offset: u64,
    pub entries: HashMap<String, VpkEntry>,
    archives: parking_lot::Mutex<VecDeque<(u16, Arc<ArchiveFile>)>>,
    directory: ArchiveFile,
}

struct ArchiveFile {
    file: File,
    length: u64,
}

impl ArchiveFile {
    fn append(&self, out: &mut Vec<u8>, offset: u64, length: u32) -> Result<(), VfsError> {
        if offset + u64::from(length) > self.length {
            return Err(VfsError::Corrupt("vpk data range"));
        }
        let preload = out.len();
        out.resize(preload + length as usize, 0);
        match read_exact_at(&self.file, &mut out[preload..], offset) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => Err(VfsError::Corrupt("vpk data range")),
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(windows)]
fn read_exact_at(file: &File, mut out: &mut [u8], mut offset: u64) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !out.is_empty() {
        match file.seek_read(out, offset) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                out = &mut out[n..];
                offset += n as u64;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

#[cfg(unix)]
fn read_exact_at(file: &File, out: &mut [u8], offset: u64) -> io::Result<()> {
    use std::os::unix::fs::FileExt;
    file.read_exact_at(out, offset)
}

fn cstr<'a>(d: &'a [u8], p: &mut usize) -> Result<&'a str, VfsError> {
    let rest = d.get(*p..).ok_or(VfsError::Corrupt("vpk tree"))?;
    let e = rest.iter().position(|&c| c == 0).ok_or(VfsError::Corrupt("vpk string"))?;
    *p += e + 1;
    std::str::from_utf8(&rest[..e]).map_err(|_| VfsError::Corrupt("vpk utf8"))
}

impl Vpk {
    pub fn open(dir_path: impl AsRef<Path>) -> Result<Self, VfsError> {
        let dir_path = dir_path.as_ref().to_path_buf();
        let f = File::open(&dir_path)?;
        let map = unsafe { memmap2::Mmap::map(&f)? };
        let d = &map[..];
        let rd = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        if d.len() < 12 || rd(0) != VPK_SIG {
            return Err(VfsError::Corrupt("vpk signature"));
        }
        let version = rd(4);
        let tree_size = rd(8) as usize;
        let header = match version {
            1 => 12,
            2 => 28,
            _ => return Err(VfsError::Corrupt("vpk version")),
        };
        let tree = d.get(header..header + tree_size).ok_or(VfsError::Corrupt("vpk tree size"))?;
        let mut entries = HashMap::new();
        let mut p = 0usize;
        loop {
            let ext = cstr(tree, &mut p)?;
            if ext.is_empty() {
                break;
            }
            loop {
                let path = cstr(tree, &mut p)?;
                if path.is_empty() {
                    break;
                }
                loop {
                    let name = cstr(tree, &mut p)?;
                    if name.is_empty() {
                        break;
                    }
                    let h = tree.get(p..p + 18).ok_or(VfsError::Corrupt("vpk entry"))?;
                    let crc = u32::from_le_bytes(h[0..4].try_into().unwrap());
                    let preload_len = u16::from_le_bytes(h[4..6].try_into().unwrap()) as usize;
                    let archive = u16::from_le_bytes(h[6..8].try_into().unwrap());
                    let offset = u32::from_le_bytes(h[8..12].try_into().unwrap());
                    let length = u32::from_le_bytes(h[12..16].try_into().unwrap());
                    p += 18;
                    let preload = tree.get(p..p + preload_len).ok_or(VfsError::Corrupt("vpk preload"))?.to_vec();
                    p += preload_len;
                    let mut full = String::new();
                    if path != " " {
                        full.push_str(path);
                        full.push('/');
                    }
                    if name != " " {
                        full.push_str(name);
                    }
                    if ext != " " {
                        full.push('.');
                        full.push_str(ext);
                    }
                    entries.insert(normalize(&full), VpkEntry { crc, preload, archive, offset, length });
                }
            }
        }
        let fname = dir_path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let base = fname.strip_suffix("_dir.vpk").unwrap_or(fname.trim_end_matches(".vpk")).to_string();
        Ok(Self {
            dir_path,
            base,
            data_offset: (header + tree_size) as u64,
            entries,
            archives: parking_lot::Mutex::new(VecDeque::new()),
            directory: ArchiveFile { file: f, length: map.len() as u64 },
        })
    }

    fn archive(&self, index: u16) -> Result<Arc<ArchiveFile>, VfsError> {
        let mut files = self.archives.lock();
        let archive = match files.iter().position(|(idx, _)| *idx == index) {
            Some(position) => files.remove(position).unwrap().1,
            None => {
                let path = self.dir_path.with_file_name(format!("{}_{index:03}.vpk", self.base));
                let file = File::open(path)?;
                let length = file.metadata()?.len();
                Arc::new(ArchiveFile { file, length })
            }
        };
        if files.len() == MAX_OPEN_SHARDS {
            files.pop_front();
        }
        files.push_back((index, archive.clone()));
        Ok(archive)
    }

    pub fn read_range(&self, path: &str, off: u64, len: u64) -> Result<Option<Vec<u8>>, VfsError> {
        let Some(e) = self.entries.get(&normalize(path)) else { return Ok(None) };
        if off + len > e.size() {
            return Ok(None);
        }
        let mut out = Vec::with_capacity(len as usize);
        let pl = e.preload.len() as u64;
        if off < pl {
            let end = (off + len).min(pl);
            out.extend_from_slice(&e.preload[off as usize..end as usize]);
        }
        let rest = len - out.len() as u64;
        if rest > 0 {
            let o = off + out.len() as u64 - pl;
            if e.archive == DIR_ARCHIVE {
                self.directory.append(&mut out, self.data_offset + u64::from(e.offset) + o, rest as u32)?;
            } else {
                self.archive(e.archive)?.append(&mut out, u64::from(e.offset) + o, rest as u32)?;
            }
        }
        Ok(Some(out))
    }

    pub fn read(&self, path: &str) -> Result<Option<Vec<u8>>, VfsError> {
        let Some(e) = self.entries.get(&normalize(path)) else { return Ok(None) };
        let mut out = Vec::with_capacity(e.size() as usize);
        out.extend_from_slice(&e.preload);
        if e.length > 0 {
            if e.archive == DIR_ARCHIVE {
                let offset = self.data_offset + u64::from(e.offset);
                self.directory.append(&mut out, offset, e.length)?;
            } else {
                self.archive(e.archive)?.append(&mut out, u64::from(e.offset), e.length)?;
            }
        }
        Ok(Some(out))
    }
}
