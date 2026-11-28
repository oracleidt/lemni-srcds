use bitbuf::BitReader;
use proto::checksum::short_checksum;
use proto::msg::{self, id};
use proto::{classify, PacketKind};

pub fn corrupt_send_table_crc(pkt: &mut [u8]) -> bool {
    if classify(pkt) != Some(PacketKind::Netchan) || pkt.len() < 17 {
        return false;
    }
    let flags = pkt[8];
    if flags & 1 == 0 {
        return false;
    }
    let mut r = BitReader::new(pkt);
    let _ = r.skip(4 * 8 + 4 * 8 + 8 + 16 + 16);
    if flags & 0x10 != 0 && r.skip(8).is_err() {
        return false;
    }
    if flags & 0x20 != 0 && r.skip(32).is_err() {
        return false;
    }
    let Ok(_sub) = r.read_ubits(4) else { return false };
    if !matches!(r.read_bit(), Ok(true)) {
        return false;
    }
    if !matches!(r.read_bit(), Ok(false)) {
        return false;
    }
    if !matches!(r.read_bit(), Ok(false)) {
        return false;
    }
    let Ok(len) = r.read_varint32() else { return false };
    let base = r.pos();
    let end = base + len as usize * 8;
    let mut m = BitReader::with_bits(pkt, end);
    if m.seek(base).is_err() {
        return false;
    }
    while m.remaining() >= 6 {
        let start = m.pos();
        let Ok(t) = m.read_ubits(6) else { return false };
        if t == id::CLC_CLIENT_INFO {
            let crc_bit = start + 6 + 32;
            for k in 0..32 {
                let b = crc_bit + k;
                pkt[b / 8] ^= 1 << (b % 8);
            }
            let c = short_checksum(&pkt[11..]);
            pkt[9..11].copy_from_slice(&c.to_le_bytes());
            return true;
        }
        if msg::decode_body(t, &mut m, msg::Dir::ClientToServer).is_err() {
            return false;
        }
    }
    false
}
