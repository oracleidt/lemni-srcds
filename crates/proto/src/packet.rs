pub const CONNECTIONLESS_HEADER: i32 = -1;
pub const SPLIT_HEADER: i32 = -2;
pub const COMPRESSED_HEADER: i32 = -3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketKind {
    Connectionless,
    Split,
    Compressed,
    Netchan,
}

pub fn classify(data: &[u8]) -> Option<PacketKind> {
    if data.len() < 4 {
        return None;
    }
    let h = i32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    Some(match h {
        CONNECTIONLESS_HEADER => PacketKind::Connectionless,
        SPLIT_HEADER => PacketKind::Split,
        COMPRESSED_HEADER => PacketKind::Compressed,
        _ => PacketKind::Netchan,
    })
}
