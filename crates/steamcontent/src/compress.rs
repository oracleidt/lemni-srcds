use anyhow::{bail, Context, Result};
use std::io::Read;

fn u16le(b: &[u8], o: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(b.get(o..o + 2).context("truncated")?.try_into().unwrap()))
}

fn u32le(b: &[u8], o: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(b.get(o..o + 4).context("truncated")?.try_into().unwrap()))
}

fn lzma_raw(props: &[u8], data: &[u8], size: usize) -> Result<Vec<u8>> {
    if props.len() < 5 {
        bail!("short LZMA properties");
    }
    let dict = u32::from_le_bytes(props[1..5].try_into().unwrap()).max(4096);
    let mut r = lzma_rust2::LzmaReader::new_with_props(data, size as u64, props[0], dict, None)?;
    let mut out = Vec::with_capacity(size);
    r.read_to_end(&mut out)?;
    if out.len() != size {
        bail!("LZMA size mismatch {} != {size}", out.len());
    }
    Ok(out)
}

fn vzip(data: &[u8]) -> Result<Vec<u8>> {
    if data.len() < 22 || data[2] != b'a' || &data[data.len() - 2..] != b"zv" {
        bail!("bad VZip framing");
    }
    let size = u32le(data, data.len() - 6)? as usize;
    lzma_raw(&data[7..12], &data[12..data.len() - 10], size)
}

fn vzstd(data: &[u8], expected: usize) -> Result<Vec<u8>> {
    if data.len() < 23 || &data[data.len() - 3..] != b"zsv" {
        bail!("bad VZstd framing");
    }
    let size = u32le(data, data.len() - 11)? as usize;
    let cap = if expected > 0 { expected } else { size };
    let out = zstd::bulk::decompress(&data[8..data.len() - 15], cap.max(size))?;
    Ok(out)
}

fn zip(data: &[u8]) -> Result<Vec<u8>> {
    let mut eocd = None;
    let min = data.len().saturating_sub(65557);
    let mut i = data.len().saturating_sub(22);
    loop {
        if u32le(data, i)? == 0x0605_4b50 {
            eocd = Some(i);
            break;
        }
        if i == min || i == 0 {
            break;
        }
        i -= 1;
    }
    let (method, csize, usize_, data_off) = if let Some(e) = eocd {
        let cd = u32le(data, e + 16)? as usize;
        if u32le(data, cd)? != 0x0201_4b50 {
            bail!("bad zip central directory");
        }
        let method = u16le(data, cd + 10)?;
        let csize = u32le(data, cd + 20)? as usize;
        let usize_ = u32le(data, cd + 24)? as usize;
        let lho = u32le(data, cd + 42)? as usize;
        if u32le(data, lho)? != 0x0403_4b50 {
            bail!("bad zip local header");
        }
        let off = lho + 30 + u16le(data, lho + 26)? as usize + u16le(data, lho + 28)? as usize;
        (method, csize, usize_, off)
    } else {
        if u32le(data, 0)? != 0x0403_4b50 {
            bail!("not a zip");
        }
        let off = 30 + u16le(data, 26)? as usize + u16le(data, 28)? as usize;
        (u16le(data, 8)?, u32le(data, 18)? as usize, u32le(data, 22)? as usize, off)
    };
    let comp = data.get(data_off..data_off + csize).context("zip entry out of bounds")?;
    match method {
        0 => Ok(comp.to_vec()),
        8 => {
            let mut out = Vec::with_capacity(usize_);
            flate2::read::DeflateDecoder::new(comp).read_to_end(&mut out)?;
            Ok(out)
        }
        14 => {
            let psize = u16le(comp, 2)? as usize;
            lzma_raw(&comp[4..4 + psize], &comp[4 + psize..], usize_)
        }
        m => bail!("unsupported zip method {m}"),
    }
}

pub fn decompress(data: &[u8], expected: usize) -> Result<Vec<u8>> {
    if data.starts_with(b"VSZa") {
        vzstd(data, expected)
    } else if data.starts_with(b"VZ") {
        vzip(data)
    } else if data.starts_with(b"PK\x03\x04") {
        zip(data)
    } else {
        bail!("unknown chunk compression {:02x?}", &data[..data.len().min(4)])
    }
}
