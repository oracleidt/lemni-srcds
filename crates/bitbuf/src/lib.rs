mod coord;
mod reader;
mod writer;

pub use coord::*;
pub use reader::BitReader;
pub use writer::{cint, BitWriter};

#[derive(Debug, thiserror::Error, Clone, Copy, PartialEq, Eq)]
pub enum BitError {
    #[error("read past end of buffer at bit {pos} requesting {want} bits of {len}")]
    Overflow { pos: usize, want: usize, len: usize },
    #[error("string exceeds maximum length {0}")]
    StringTooLong(usize),
}

pub type Result<T> = std::result::Result<T, BitError>;

#[cfg(test)]
mod tests;
