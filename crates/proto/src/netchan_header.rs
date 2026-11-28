use crate::checksum::short_checksum;
use crate::{ProtoError, Result};
use bitbuf::BitReader;

pub const PACKET_FLAG_RELIABLE: u8 = 1 << 0;
pub const PACKET_FLAG_COMPRESSED: u8 = 1 << 1;
pub const PACKET_FLAG_ENCRYPTED: u8 = 1 << 2;
pub const PACKET_FLAG_SPLIT: u8 = 1 << 3;
pub const PACKET_FLAG_CHOKED: u8 = 1 << 4;
pub const PACKET_FLAG_CHALLENGE: u8 = 1 << 5;

#[derive(Debug, Clone, Copy, Default)]
pub struct NetchanHeader {
    pub sequence: i32,
    pub ack: i32,
    pub flags: u8,
    pub checksum: u16,
    pub reliable_state: u8,
    pub choked: u8,
    pub challenge: Option<u32>,
    pub checksum_ok: bool,
    pub header_bits: usize,
}

pub struct HeaderOptions {
    pub checksum: bool,
    pub challenge_flag: bool,
}

impl Default for HeaderOptions {
    fn default() -> Self {
        Self { checksum: true, challenge_flag: false }
    }
}

pub fn parse(data: &[u8], opts: &HeaderOptions) -> Result<NetchanHeader> {
    let mut r = BitReader::new(data);
    let mut h = NetchanHeader {
        sequence: r.read_i32()?,
        ack: r.read_i32()?,
        flags: r.read_u8()?,
        ..Default::default()
    };
    if opts.checksum {
        h.checksum = r.read_u16()?;
        let start = r.pos() / 8;
        h.checksum_ok = short_checksum(&data[start..]) == h.checksum;
    } else {
        h.checksum_ok = true;
    }
    h.reliable_state = r.read_u8()?;
    if h.flags & PACKET_FLAG_CHOKED != 0 {
        h.choked = r.read_u8()?;
    }
    if opts.challenge_flag && h.flags & PACKET_FLAG_CHALLENGE != 0 {
        h.challenge = Some(r.read_u32()?);
    }
    h.header_bits = r.pos();
    Ok(h)
}

pub fn verify(h: &NetchanHeader) -> Result<()> {
    if h.checksum_ok {
        Ok(())
    } else {
        Err(ProtoError::Malformed("netchan checksum"))
    }
}
