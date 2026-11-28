use std::io::{Read, Write};

pub const MAGIC: &[u8; 8] = b"GMRSCAP1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    ClientToServer = 0,
    ServerToClient = 1,
}

pub struct Record {
    pub micros: u64,
    pub dir: Dir,
    pub data: Vec<u8>,
}

pub struct Writer<W: Write> {
    inner: W,
}

impl<W: Write> Writer<W> {
    pub fn new(mut inner: W) -> std::io::Result<Self> {
        inner.write_all(MAGIC)?;
        Ok(Self { inner })
    }

    pub fn write(&mut self, micros: u64, dir: Dir, data: &[u8]) -> std::io::Result<()> {
        self.inner.write_all(&micros.to_le_bytes())?;
        self.inner.write_all(&[dir as u8])?;
        self.inner.write_all(&(data.len() as u32).to_le_bytes())?;
        self.inner.write_all(data)?;
        self.inner.flush()
    }
}

pub fn read_all(mut r: impl Read) -> std::io::Result<Vec<Record>> {
    let mut magic = [0u8; 8];
    r.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad capture magic"));
    }
    let mut out = Vec::new();
    loop {
        let mut hdr = [0u8; 13];
        match r.read_exact(&mut hdr) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e),
        }
        let micros = u64::from_le_bytes(hdr[0..8].try_into().unwrap());
        let dir = if hdr[8] == 0 { Dir::ClientToServer } else { Dir::ServerToClient };
        let len = u32::from_le_bytes(hdr[9..13].try_into().unwrap()) as usize;
        let mut data = vec![0u8; len];
        if r.read_exact(&mut data).is_err() {
            break;
        }
        out.push(Record { micros, dir, data });
    }
    Ok(out)
}
