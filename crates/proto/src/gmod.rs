use crate::msg::Bits;
use crate::{ProtoError, Result};
use bitbuf::{BitReader, BitWriter};
use std::io::{Read, Write};

pub const TYPE_NET: u8 = 0;
pub const TYPE_AUTOREFRESH: u8 = 1;
pub const TYPE_LUA_ERROR: u8 = 2;
pub const TYPE_DATAPACK_READY: u8 = 3;
pub const TYPE_DATAPACK: u8 = 4;
pub const TYPE_SEND_LUA: u8 = 5;

pub const HASH_LEN: usize = 32;
pub const LZMA_HEADER_LEN: usize = 13;
pub const STOCK_MAX_BLOB: usize = 0x10000;
pub const STOCK_DICT_SIZE: u32 = 0x10000;

pub fn encode_file_request(indices: &[u16]) -> Bits {
    let mut w = BitWriter::with_capacity(1 + indices.len() * 2 + 2);
    w.write_u8(TYPE_DATAPACK);
    for &i in indices {
        w.write_u16(i);
    }
    w.write_u16(0);
    Bits::from_writer(&w)
}

pub fn decode_file_request(b: &Bits) -> Result<Vec<u16>> {
    let mut r = b.reader();
    if r.read_u8()? != TYPE_DATAPACK {
        return Err(ProtoError::Malformed("not a datapack message"));
    }
    let rest = r.remaining();
    if rest % 16 != 0 {
        return Err(ProtoError::Malformed("datapack request not a multiple of 16 bits"));
    }
    let mut out = Vec::with_capacity(rest / 16);
    for _ in 0..rest / 16 {
        out.push(r.read_u16()?);
    }
    Ok(out)
}

pub fn encode_file(index: u16, blob: &[u8]) -> Bits {
    let mut w = BitWriter::with_capacity(3 + blob.len());
    w.write_u8(TYPE_DATAPACK);
    w.write_u16(index);
    w.write_bytes(blob);
    Bits::from_writer(&w)
}

pub struct FileMsg<'a> {
    pub index: u16,
    pub hash: [u8; HASH_LEN],
    pub lzma: &'a [u8],
}

pub fn decode_file(b: &Bits) -> Result<FileMsg<'_>> {
    if b.bits % 8 != 0 || b.data.len() < 3 + HASH_LEN + LZMA_HEADER_LEN {
        return Err(ProtoError::Malformed("datapack file too short"));
    }
    let d = &b.data[..b.bits / 8];
    if d[0] != TYPE_DATAPACK {
        return Err(ProtoError::Malformed("not a datapack message"));
    }
    let mut r = BitReader::new(&d[1..3]);
    let index = r.read_u16()?;
    let mut hash = [0u8; HASH_LEN];
    hash.copy_from_slice(&d[3..3 + HASH_LEN]);
    Ok(FileMsg { index, hash, lzma: &d[3 + HASH_LEN..] })
}

fn dict_for(len: usize, min: u32) -> u32 {
    let need = (len.max(4096) as u32).next_power_of_two();
    need.max(min.max(4096)).min(1 << 24)
}

pub fn lzma_compress(data: &[u8], level: u32) -> Option<Vec<u8>> {
    let mut opts = lzma_rust2::LzmaOptions::with_preset(level.min(9));
    opts.dict_size = if level >= 7 { dict_for(data.len(), STOCK_DICT_SIZE) } else { STOCK_DICT_SIZE };
    if level >= 7 {
        opts.nice_len = lzma_rust2::LzmaOptions::NICE_LEN_MAX;
    }
    let out = Vec::with_capacity(data.len() / 3 + 64);
    let mut w = lzma_rust2::LzmaWriter::new_use_header(out, &opts, Some(data.len() as u64)).ok()?;
    w.write_all(data).ok()?;
    w.finish().ok()
}

pub fn lzma_decompress(data: &[u8], max: usize) -> Result<Vec<u8>> {
    if data.len() < LZMA_HEADER_LEN {
        return Err(ProtoError::Malformed("lzma header"));
    }
    let size = u64::from_le_bytes(data[5..13].try_into().unwrap());
    if size as usize > max {
        return Err(ProtoError::Malformed("lzma output too large"));
    }
    let rd = lzma_rust2::LzmaReader::new_mem_limit(data, 96 * 1024, None).map_err(|_| ProtoError::Malformed("lzma props"))?;
    let mut out = Vec::with_capacity((size as usize).min(1 << 20));
    rd.take(max as u64 + 1).read_to_end(&mut out).map_err(|_| ProtoError::Malformed("lzma stream"))?;
    if out.len() as u64 != size {
        return Err(ProtoError::Malformed("lzma size mismatch"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_layout_matches_capture() {
        let b = encode_file_request(&[256]);
        assert_eq!(b.data, vec![0x04, 0x00, 0x01, 0x00, 0x00]);
        assert_eq!(b.bits, 40);
        assert_eq!(decode_file_request(&b).unwrap(), vec![256, 0]);
        let empty = Bits { data: vec![4, 0, 0], bits: 24 };
        assert_eq!(decode_file_request(&empty).unwrap(), vec![0]);
    }

    #[test]
    fn lzma_roundtrip_and_header() {
        let src: Vec<u8> = b"print('hello') -- datapack\n".iter().cycle().take(5000).copied().chain([0u8]).collect();
        for level in [5, 9] {
            let c = lzma_compress(&src, level).unwrap();
            assert_eq!(c[0], 0x5d);
            assert_eq!(u64::from_le_bytes(c[5..13].try_into().unwrap()), src.len() as u64);
            assert!(c.len() < src.len() / 4);
            assert_eq!(lzma_decompress(&c, 1 << 20).unwrap(), src);
        }
        let stock = lzma_compress(&src, 5).unwrap();
        assert_eq!(&stock[1..5], &STOCK_DICT_SIZE.to_le_bytes());
    }

    #[test]
    fn file_message_roundtrip() {
        let blob: Vec<u8> = (0..32u8).chain(lzma_compress(b"x\0", 5).unwrap()).collect();
        let b = encode_file(256, &blob);
        assert_eq!(&b.data[..3], &[4, 0, 1]);
        let f = decode_file(&b).unwrap();
        assert_eq!(f.index, 256);
        assert_eq!(f.hash[31], 31);
        assert_eq!(lzma_decompress(f.lzma, 16).unwrap(), b"x\0");
    }
}
