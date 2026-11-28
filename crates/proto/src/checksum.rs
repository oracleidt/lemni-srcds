pub fn short_checksum(data: &[u8]) -> u16 {
    let crc = crc32fast::hash(data);
    ((crc & 0xffff) as u16) ^ ((crc >> 16) as u16)
}
