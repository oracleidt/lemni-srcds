use crate::pb::{self, Writer};
use anyhow::{bail, Context, Result};
use base64::Engine;

const MAGIC_PAYLOAD: u32 = 0x71F6_17D0;
const MAGIC_METADATA: u32 = 0x1F48_12BE;
const MAGIC_SIGNATURE: u32 = 0x1B81_B817;
const MAGIC_END: u32 = 0x32C4_15AB;

pub const FLAG_DIRECTORY: u32 = 64;
pub const FLAG_SYMLINK: u32 = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub sha: [u8; 20],
    pub crc: u32,
    pub offset: u64,
    pub original: u32,
    pub compressed: u32,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub size: u64,
    pub flags: u32,
    pub sha_filename: Vec<u8>,
    pub sha_content: Vec<u8>,
    pub chunks: Vec<Chunk>,
    pub link_target: String,
}

impl FileEntry {
    pub fn is_dir(&self) -> bool {
        self.flags & FLAG_DIRECTORY != 0
    }
}

#[derive(Debug, Clone, Default)]
pub struct Manifest {
    pub depot_id: u32,
    pub gid: u64,
    pub creation_time: u32,
    pub filenames_encrypted: bool,
    pub cb_original: u64,
    pub cb_compressed: u64,
    pub files: Vec<FileEntry>,
}

fn sha20(b: &[u8]) -> [u8; 20] {
    let mut s = [0u8; 20];
    let n = b.len().min(20);
    s[..n].copy_from_slice(&b[..n]);
    s
}

fn parse_chunk(b: &[u8]) -> Result<Chunk> {
    let mut c = Chunk { sha: [0; 20], crc: 0, offset: 0, original: 0, compressed: 0 };
    for (f, v) in pb::fields(b)? {
        match f {
            1 => c.sha = sha20(v.bytes()),
            2 => c.crc = v.u32(),
            3 => c.offset = v.u64(),
            4 => c.original = v.u32(),
            5 => c.compressed = v.u32(),
            _ => {}
        }
    }
    Ok(c)
}

fn parse_file(b: &[u8]) -> Result<FileEntry> {
    let mut e = FileEntry {
        name: String::new(),
        size: 0,
        flags: 0,
        sha_filename: Vec::new(),
        sha_content: Vec::new(),
        chunks: Vec::new(),
        link_target: String::new(),
    };
    for (f, v) in pb::fields(b)? {
        match f {
            1 => e.name = v.str(),
            2 => e.size = v.u64(),
            3 => e.flags = v.u32(),
            4 => e.sha_filename = v.bytes().to_vec(),
            5 => e.sha_content = v.bytes().to_vec(),
            6 => e.chunks.push(parse_chunk(v.bytes())?),
            7 => e.link_target = v.str(),
            _ => {}
        }
    }
    e.chunks.sort_by_key(|c| c.offset);
    Ok(e)
}

fn decrypt_name(key: &[u8; 32], s: &str) -> Result<String> {
    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let raw = base64::engine::general_purpose::STANDARD.decode(clean.as_bytes())?;
    let mut plain = crate::crypto::symmetric_decrypt(key, &raw)?;
    while plain.last() == Some(&0) {
        plain.pop();
    }
    Ok(String::from_utf8_lossy(&plain).into_owned())
}

impl Manifest {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut m = Manifest::default();
        let mut p = 0usize;
        let mut have_payload = false;
        while p + 4 <= data.len() {
            let magic = u32::from_le_bytes(data[p..p + 4].try_into().unwrap());
            p += 4;
            if magic == MAGIC_END {
                break;
            }
            let len = u32::from_le_bytes(data.get(p..p + 4).context("truncated manifest")?.try_into().unwrap()) as usize;
            p += 4;
            let sec = data.get(p..p + len).context("truncated manifest section")?;
            p += len;
            match magic {
                MAGIC_PAYLOAD => {
                    have_payload = true;
                    for (f, v) in pb::fields(sec)? {
                        if f == 1 {
                            m.files.push(parse_file(v.bytes())?);
                        }
                    }
                }
                MAGIC_METADATA => {
                    for (f, v) in pb::fields(sec)? {
                        match f {
                            1 => m.depot_id = v.u32(),
                            2 => m.gid = v.u64(),
                            3 => m.creation_time = v.u32(),
                            4 => m.filenames_encrypted = v.bool(),
                            5 => m.cb_original = v.u64(),
                            6 => m.cb_compressed = v.u64(),
                            _ => {}
                        }
                    }
                }
                MAGIC_SIGNATURE => {}
                other => bail!("unknown manifest section {other:08x} (old binary manifest format not supported)"),
            }
        }
        if !have_payload {
            bail!("manifest has no payload");
        }
        Ok(m)
    }

    pub fn decrypt_names(&mut self, key: &[u8; 32]) -> Result<()> {
        if !self.filenames_encrypted {
            return Ok(());
        }
        for f in &mut self.files {
            f.name = decrypt_name(key, &f.name).with_context(|| format!("decrypting filename {}", f.name))?;
            if !f.link_target.is_empty() {
                f.link_target = decrypt_name(key, &f.link_target)?;
            }
        }
        self.filenames_encrypted = false;
        Ok(())
    }

    pub fn normalize(&mut self) {
        for f in &mut self.files {
            f.name = f.name.replace('\\', "/").trim_matches('/').to_string();
        }
        self.files.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut payload = Writer::new();
        for f in &self.files {
            let mut fw = Writer::new();
            fw.string(1, &f.name).varint(2, f.size).varint(3, f.flags as u64).bytes(4, &f.sha_filename).bytes(5, &f.sha_content);
            for c in &f.chunks {
                let mut cw = Writer::new();
                cw.bytes(1, &c.sha).fixed32(2, c.crc).varint(3, c.offset).varint(4, c.original as u64).varint(5, c.compressed as u64);
                fw.message(6, &cw);
            }
            if !f.link_target.is_empty() {
                fw.string(7, &f.link_target);
            }
            payload.message(1, &fw);
        }
        let mut meta = Writer::new();
        meta.varint(1, self.depot_id as u64)
            .varint(2, self.gid)
            .varint(3, self.creation_time as u64)
            .bool(4, self.filenames_encrypted)
            .varint(5, self.cb_original)
            .varint(6, self.cb_compressed);
        let mut out = Vec::new();
        for (magic, body) in [(MAGIC_PAYLOAD, payload.finish()), (MAGIC_METADATA, meta.finish())] {
            out.extend_from_slice(&magic.to_le_bytes());
            out.extend_from_slice(&(body.len() as u32).to_le_bytes());
            out.extend_from_slice(&body);
        }
        out.extend_from_slice(&MAGIC_END.to_le_bytes());
        out
    }

    pub fn total_size(&self) -> u64 {
        self.files.iter().filter(|f| !f.is_dir()).map(|f| f.size).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_roundtrip() {
        let m = Manifest {
            depot_id: 4021,
            gid: 42,
            creation_time: 1,
            filenames_encrypted: false,
            cb_original: 10,
            cb_compressed: 5,
            files: vec![FileEntry {
                name: "garrysmod/x.txt".into(),
                size: 10,
                flags: 0,
                sha_filename: vec![1; 20],
                sha_content: vec![2; 20],
                chunks: vec![Chunk { sha: [3; 20], crc: 9, offset: 0, original: 10, compressed: 5 }],
                link_target: String::new(),
            }],
        };
        let b = m.serialize();
        let m2 = Manifest::parse(&b).unwrap();
        assert_eq!(m2.gid, 42);
        assert_eq!(m2.files[0].name, "garrysmod/x.txt");
        assert_eq!(m2.files[0].chunks[0], m.files[0].chunks[0]);
    }
}
