pub const PLAYER_INFO_SIZE: usize = 0x144;

pub struct PlayerInfo<'a> {
    pub name: &'a str,
    pub user_id: i32,
    pub steam_id: u64,
    pub fake: bool,
    pub hltv: bool,
    pub custom_files: [u32; 4],
}

pub fn steam_guid(steam_id: u64) -> String {
    if steam_id == 0 {
        return "BOT".into();
    }
    if steam_id == steam::LAN_ID {
        return "STEAM_ID_LAN".into();
    }
    let account = (steam_id & 0xffff_ffff) as u32;
    format!("STEAM_0:{}:{}", account & 1, account >> 1)
}

pub fn encode(p: &PlayerInfo) -> Vec<u8> {
    let mut b = vec![0u8; PLAYER_INFO_SIZE];
    let name = p.name.as_bytes();
    let n = name.len().min(127);
    b[..n].copy_from_slice(&name[..n]);
    b[0x80..0x84].copy_from_slice(&p.user_id.to_le_bytes());
    let guid = if p.fake { "BOT".to_string() } else { steam_guid(p.steam_id) };
    let g = guid.as_bytes();
    let gn = g.len().min(32);
    b[0x84..0x84 + gn].copy_from_slice(&g[..gn]);
    let friends = if p.fake || p.steam_id == steam::LAN_ID { 0 } else { (p.steam_id & 0xffff_ffff) as u32 };
    b[0xa8..0xac].copy_from_slice(&friends.to_le_bytes());
    b[0x12c] = p.fake as u8;
    b[0x12d] = p.hltv as u8;
    for (i, c) in p.custom_files.iter().enumerate() {
        b[0x130 + i * 4..0x134 + i * 4].copy_from_slice(&c.to_le_bytes());
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_matches_stock() {
        assert_eq!(steam_guid(76561199026594658), "STEAM_0:0:533164465");
        let b = encode(&PlayerInfo { name: "Oracle", user_id: 2, steam_id: 76561199026594658, fake: false, hltv: false, custom_files: [0x4cc73f2a, 0, 0, 0] });
        assert_eq!(&b[0..6], b"Oracle");
        assert_eq!(&b[0x84..0x84 + 19], b"STEAM_0:0:533164465");
        assert_eq!(&b[0xa8..0xac], &[0x62, 0xe3, 0x8e, 0x3f]);
        assert_eq!(&b[0x130..0x134], &[0x2a, 0x3f, 0xc7, 0x4c]);
    }
}
