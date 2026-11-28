use crate::{ProtoError, Result};

pub const A2S_GETCHALLENGE: u8 = b'q';
pub const S2C_CHALLENGE: u8 = b'A';
pub const C2S_CONNECT: u8 = b'k';
pub const S2C_CONNECTION: u8 = b'B';
pub const S2C_CONNREJECT: u8 = b'9';
pub const S2C_MAGICVERSION: u32 = 0x5a4f_4933;
pub const PROTOCOL_STEAM: u32 = 3;
pub const PADDING_10: &[u8] = b"0000000000\0";
pub const PADDING_6: &[u8] = b"000000\0";

struct Cursor<'a> {
    d: &'a [u8],
    p: usize,
}

impl<'a> Cursor<'a> {
    fn new(d: &'a [u8], p: usize) -> Self {
        Self { d, p }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let s = self.d.get(self.p..self.p + n).ok_or(ProtoError::Short)?;
        self.p += n;
        Ok(s)
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn cstr(&mut self, max: usize) -> Result<String> {
        let rest = &self.d[self.p.min(self.d.len())..];
        let end = rest.iter().position(|&c| c == 0).ok_or(ProtoError::Malformed("unterminated string"))?;
        if end > max {
            return Err(ProtoError::Malformed("string too long"));
        }
        let s = String::from_utf8_lossy(&rest[..end]).into_owned();
        self.p += end + 1;
        Ok(s)
    }
}

fn header(kind: u8) -> Vec<u8> {
    let mut v = Vec::with_capacity(64);
    v.extend_from_slice(&[0xff; 4]);
    v.push(kind);
    v
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetChallenge {
    pub client_challenge: u32,
}

pub fn parse_get_challenge(d: &[u8]) -> Result<GetChallenge> {
    if d.get(4) != Some(&A2S_GETCHALLENGE) {
        return Err(ProtoError::Malformed("not getchallenge"));
    }
    Ok(GetChallenge { client_challenge: Cursor::new(d, 5).u32()? })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Challenge {
    pub server_challenge: u32,
    pub client_challenge: u32,
    pub auth_protocol: u32,
    pub server_steam_id: u64,
    pub secure: bool,
}

pub fn encode_challenge(c: &Challenge) -> Vec<u8> {
    let mut o = header(S2C_CHALLENGE);
    o.extend_from_slice(&S2C_MAGICVERSION.to_le_bytes());
    o.extend_from_slice(&c.server_challenge.to_le_bytes());
    o.extend_from_slice(&c.client_challenge.to_le_bytes());
    o.extend_from_slice(&c.auth_protocol.to_le_bytes());
    o.extend_from_slice(&0u16.to_le_bytes());
    o.extend_from_slice(&c.server_steam_id.to_le_bytes());
    o.push(c.secure as u8);
    o.extend_from_slice(PADDING_6);
    o
}

pub fn parse_challenge(d: &[u8]) -> Result<Challenge> {
    let mut c = Cursor::new(d, 5);
    if c.u32()? != S2C_MAGICVERSION {
        return Err(ProtoError::Malformed("bad magic"));
    }
    let server_challenge = c.u32()?;
    let client_challenge = c.u32()?;
    let auth_protocol = c.u32()?;
    let keylen = c.u16()? as usize;
    c.take(keylen)?;
    let server_steam_id = c.u64()?;
    let secure = c.take(1)?[0] != 0;
    Ok(Challenge { server_challenge, client_challenge, auth_protocol, server_steam_id, secure })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connect {
    pub protocol: u32,
    pub auth_protocol: u32,
    pub server_challenge: u32,
    pub client_challenge: u32,
    pub client_token: u32,
    pub name: String,
    pub password: String,
    pub product_version: String,
    pub steam_id: u64,
    pub auth_ticket: Vec<u8>,
}

pub fn parse_connect(d: &[u8]) -> Result<Connect> {
    if d.get(4) != Some(&C2S_CONNECT) {
        return Err(ProtoError::Malformed("not connect"));
    }
    let mut c = Cursor::new(d, 5);
    let protocol = c.u32()?;
    let auth_protocol = c.u32()?;
    let server_challenge = c.u32()?;
    let client_challenge = c.u32()?;
    let client_token = c.u32()?;
    let name = c.cstr(256)?;
    let password = c.cstr(256)?;
    let product_version = c.cstr(64)?;
    let mut steam_id = 0;
    let mut auth_ticket = Vec::new();
    if auth_protocol == PROTOCOL_STEAM {
        let keylen = c.u16()? as usize;
        if keylen < 8 {
            return Err(ProtoError::Malformed("steam key too short"));
        }
        let blob = c.take(keylen)?;
        steam_id = u64::from_le_bytes(blob[..8].try_into().unwrap());
        auth_ticket = blob[8..].to_vec();
    }
    Ok(Connect {
        protocol,
        auth_protocol,
        server_challenge,
        client_challenge,
        client_token,
        name,
        password,
        product_version,
        steam_id,
        auth_ticket,
    })
}

pub fn encode_connect(c: &Connect) -> Vec<u8> {
    let mut o = header(C2S_CONNECT);
    for v in [c.protocol, c.auth_protocol, c.server_challenge, c.client_challenge, c.client_token] {
        o.extend_from_slice(&v.to_le_bytes());
    }
    for s in [&c.name, &c.password, &c.product_version] {
        o.extend(s.bytes().filter(|&b| b != 0));
        o.push(0);
    }
    if c.auth_protocol == PROTOCOL_STEAM {
        o.extend_from_slice(&((8 + c.auth_ticket.len()) as u16).to_le_bytes());
        o.extend_from_slice(&c.steam_id.to_le_bytes());
        o.extend_from_slice(&c.auth_ticket);
    }
    o
}

pub fn encode_get_challenge(client_challenge: u32) -> Vec<u8> {
    let mut o = header(A2S_GETCHALLENGE);
    o.extend_from_slice(&client_challenge.to_le_bytes());
    o.extend_from_slice(PADDING_10);
    o
}

pub fn encode_connection(client_challenge: u32) -> Vec<u8> {
    let mut o = header(S2C_CONNECTION);
    o.extend_from_slice(&client_challenge.to_le_bytes());
    o.extend_from_slice(PADDING_10);
    o
}

pub fn encode_reject(client_challenge: u32, reason: &str) -> Vec<u8> {
    let mut o = header(S2C_CONNREJECT);
    o.extend_from_slice(&client_challenge.to_le_bytes());
    o.extend(reason.bytes().filter(|&b| b != 0));
    o.push(0);
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn stock_challenge_roundtrip() {
        let stock = unhex("ffffffff4133494f5ad247ddb7cb14310c03000000000001ecc01cc4cd40010030303030303000");
        let c = parse_challenge(&stock).unwrap();
        assert_eq!(c.server_challenge, 0xb7dd47d2);
        assert_eq!(c.client_challenge, 0x0c3114cb);
        assert_eq!(c.server_steam_id, 0x0140_cdc4_1cc0_ec01);
        assert_eq!(encode_challenge(&c), stock);
    }

    #[test]
    fn stock_get_challenge_and_connection() {
        let q = unhex("ffffffff71cb14310c3030303030303030303000");
        assert_eq!(parse_get_challenge(&q).unwrap().client_challenge, 0x0c3114cb);
        assert_eq!(encode_get_challenge(0x0c3114cb), q);
        let b = unhex("ffffffff42cb14310c3030303030303030303000");
        assert_eq!(encode_connection(0x0c3114cb), b);
    }

    #[test]
    fn connect_roundtrip() {
        let c = Connect {
            protocol: 24,
            auth_protocol: 3,
            server_challenge: 1,
            client_challenge: 2,
            client_token: 3,
            name: "Oracle".into(),
            password: String::new(),
            product_version: "2026.04.29".into(),
            steam_id: 76561199026594658,
            auth_ticket: vec![9; 234],
        };
        let enc = encode_connect(&c);
        assert_eq!(enc.len(), 288);
        assert_eq!(parse_connect(&enc).unwrap(), c);
    }
}
