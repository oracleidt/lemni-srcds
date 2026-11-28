pub mod checksum;
pub mod connless;
pub mod gmod;
pub mod lzss;
pub mod msg;
pub mod netchan_header;
pub mod packet;
pub mod sound;
pub mod split;
pub mod usercmd;

pub use packet::{classify, PacketKind, CONNECTIONLESS_HEADER, COMPRESSED_HEADER, SPLIT_HEADER};

#[derive(Debug, thiserror::Error)]
pub enum ProtoError {
    #[error("bit buffer: {0}")]
    Bits(#[from] bitbuf::BitError),
    #[error("packet too short")]
    Short,
    #[error("bad lzss stream")]
    Lzss,
    #[error("bad split packet: {0}")]
    Split(&'static str),
    #[error("checksum mismatch: got {got:04x} expected {expected:04x}")]
    Checksum { got: u16, expected: u16 },
    #[error("malformed: {0}")]
    Malformed(&'static str),
}

pub type Result<T> = std::result::Result<T, ProtoError>;
