use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

pub const A2S_INFO: u8 = b'T';
pub const A2S_PLAYER: u8 = b'U';
pub const A2S_RULES: u8 = b'V';
pub const A2S_SERVERQUERY_GETCHALLENGE: u8 = b'W';
pub const S2C_CHALLENGE: u8 = b'A';
pub const S2A_INFO_SRC: u8 = b'I';
pub const S2A_PLAYER: u8 = b'D';
pub const S2A_RULES: u8 = b'E';
pub const INFO_QUERY: &[u8] = b"Source Engine Query\0";

const EDF_PORT: u8 = 0x80;
const EDF_STEAMID: u8 = 0x10;
const EDF_SOURCETV: u8 = 0x40;
const EDF_KEYWORDS: u8 = 0x20;
const EDF_GAMEID: u8 = 0x01;

#[derive(Debug, Clone)]
pub struct ServerInfo {
    pub protocol: u8,
    pub name: String,
    pub map: String,
    pub folder: String,
    pub game: String,
    pub app_id: u16,
    pub players: u8,
    pub max_players: u8,
    pub bots: u8,
    pub server_type: u8,
    pub environment: u8,
    pub password: bool,
    pub vac: bool,
    pub version: String,
    pub port: u16,
    pub steam_id: u64,
    pub sourcetv: Option<(u16, String)>,
    pub keywords: String,
    pub game_id: u64,
}

impl Default for ServerInfo {
    fn default() -> Self {
        Self {
            protocol: 17,
            name: "Garry's Mod".into(),
            map: "gm_flatgrass".into(),
            folder: "garrysmod".into(),
            game: "Sandbox".into(),
            app_id: 4000,
            players: 0,
            max_players: 0,
            bots: 0,
            server_type: b'd',
            environment: if cfg!(windows) { b'w' } else { b'l' },
            password: false,
            vac: false,
            version: String::new(),
            port: 27015,
            steam_id: 0,
            sourcetv: None,
            keywords: String::new(),
            game_id: 4000,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlayerEntry {
    pub name: String,
    pub score: i32,
    pub duration: f32,
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend(s.bytes().filter(|&b| b != 0));
    out.push(0);
}

fn header(kind: u8) -> Vec<u8> {
    let mut v = Vec::with_capacity(256);
    v.extend_from_slice(&(-1i32).to_le_bytes());
    v.push(kind);
    v
}

pub fn encode_info(info: &ServerInfo) -> Vec<u8> {
    let mut o = header(S2A_INFO_SRC);
    o.push(info.protocol);
    put_str(&mut o, &info.name);
    put_str(&mut o, &info.map);
    put_str(&mut o, &info.folder);
    put_str(&mut o, &info.game);
    o.extend_from_slice(&info.app_id.to_le_bytes());
    o.push(info.players);
    o.push(info.max_players);
    o.push(info.bots);
    o.push(info.server_type);
    o.push(info.environment);
    o.push(info.password as u8);
    o.push(info.vac as u8);
    put_str(&mut o, &info.version);
    let mut edf = EDF_PORT | EDF_GAMEID;
    if info.steam_id != 0 {
        edf |= EDF_STEAMID;
    }
    if info.sourcetv.is_some() {
        edf |= EDF_SOURCETV;
    }
    if !info.keywords.is_empty() {
        edf |= EDF_KEYWORDS;
    }
    o.push(edf);
    o.extend_from_slice(&info.port.to_le_bytes());
    if edf & EDF_STEAMID != 0 {
        o.extend_from_slice(&info.steam_id.to_le_bytes());
    }
    if let Some((port, name)) = &info.sourcetv {
        o.extend_from_slice(&port.to_le_bytes());
        put_str(&mut o, name);
    }
    if edf & EDF_KEYWORDS != 0 {
        put_str(&mut o, &info.keywords);
    }
    o.extend_from_slice(&info.game_id.to_le_bytes());
    o
}

pub fn encode_players(players: &[PlayerEntry]) -> Vec<u8> {
    let mut o = header(S2A_PLAYER);
    let n = players.len().min(255);
    o.push(n as u8);
    for (i, p) in players.iter().take(n).enumerate() {
        o.push(i as u8);
        put_str(&mut o, &p.name);
        o.extend_from_slice(&p.score.to_le_bytes());
        o.extend_from_slice(&p.duration.to_le_bytes());
    }
    o
}

pub fn encode_rules(rules: &[(String, String)]) -> Vec<u8> {
    let mut o = header(S2A_RULES);
    let n = rules.len().min(u16::MAX as usize);
    o.extend_from_slice(&(n as u16).to_le_bytes());
    for (k, v) in rules.iter().take(n) {
        put_str(&mut o, k);
        put_str(&mut o, v);
    }
    o
}

pub fn encode_challenge(challenge: u32) -> Vec<u8> {
    let mut o = header(S2C_CHALLENGE);
    o.extend_from_slice(&challenge.to_le_bytes());
    o
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    Info { challenge: Option<u32> },
    Players { challenge: u32 },
    Rules { challenge: u32 },
    GetChallenge,
}

pub fn parse_query(packet: &[u8]) -> Option<Query> {
    if packet.len() < 5 || packet[..4] != [0xff; 4] {
        return None;
    }
    let body = &packet[5..];
    let ch = |b: &[u8]| -> Option<u32> { b.get(..4).map(|c| u32::from_le_bytes(c.try_into().unwrap())) };
    match packet[4] {
        A2S_INFO => {
            if !body.starts_with(INFO_QUERY) {
                return None;
            }
            Some(Query::Info { challenge: ch(&body[INFO_QUERY.len()..]) })
        }
        A2S_PLAYER => Some(Query::Players { challenge: ch(body)? }),
        A2S_RULES => Some(Query::Rules { challenge: ch(body)? }),
        A2S_SERVERQUERY_GETCHALLENGE => Some(Query::GetChallenge),
        _ => None,
    }
}

pub struct ChallengeTable {
    secret: u64,
    window: Duration,
    epoch: Instant,
}

impl Default for ChallengeTable {
    fn default() -> Self {
        Self { secret: rand::random(), window: Duration::from_secs(30), epoch: Instant::now() }
    }
}

impl ChallengeTable {
    fn bucket(&self, offset: u64) -> u64 {
        (self.epoch.elapsed().as_secs() / self.window.as_secs()).saturating_sub(offset)
    }

    fn make(&self, ip: IpAddr, bucket: u64) -> u32 {
        let mut h: u64 = self.secret ^ bucket.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let bytes: Vec<u8> = match ip {
            IpAddr::V4(a) => a.octets().to_vec(),
            IpAddr::V6(a) => a.octets().to_vec(),
        };
        for b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01B3);
        }
        h ^= h >> 29;
        let v = (h ^ (h >> 32)) as u32;
        if v == u32::MAX || v == 0 {
            1
        } else {
            v
        }
    }

    pub fn issue(&self, ip: IpAddr) -> u32 {
        self.make(ip, self.bucket(0))
    }

    pub fn check(&self, ip: IpAddr, c: u32) -> bool {
        c == self.make(ip, self.bucket(0)) || c == self.make(ip, self.bucket(1))
    }
}

pub struct Responder {
    pub challenges: ChallengeTable,
    pub require_info_challenge: bool,
    rate: HashMap<IpAddr, (Instant, u32)>,
    pub max_per_second: u32,
}

impl Default for Responder {
    fn default() -> Self {
        Self { challenges: ChallengeTable::default(), require_info_challenge: true, rate: HashMap::new(), max_per_second: 30 }
    }
}

pub trait InfoSource {
    fn info(&self) -> ServerInfo;
    fn players(&self) -> Vec<PlayerEntry>;
    fn rules(&self) -> Vec<(String, String)>;
}

impl Responder {
    fn allow(&mut self, ip: IpAddr) -> bool {
        let now = Instant::now();
        if self.rate.len() > 65536 {
            self.rate.retain(|_, (t, _)| now.duration_since(*t) < Duration::from_secs(2));
        }
        let e = self.rate.entry(ip).or_insert((now, 0));
        if now.duration_since(e.0) >= Duration::from_secs(1) {
            *e = (now, 0);
        }
        e.1 += 1;
        e.1 <= self.max_per_second
    }

    pub fn handle(&mut self, ip: IpAddr, packet: &[u8], src: &dyn InfoSource) -> Option<Vec<u8>> {
        let q = parse_query(packet)?;
        if !self.allow(ip) {
            return None;
        }
        let ok = |c: u32, t: &ChallengeTable| t.check(ip, c);
        Some(match q {
            Query::GetChallenge => encode_challenge(self.challenges.issue(ip)),
            Query::Info { challenge } => match challenge {
                Some(c) if ok(c, &self.challenges) => encode_info(&src.info()),
                _ if !self.require_info_challenge => encode_info(&src.info()),
                _ => encode_challenge(self.challenges.issue(ip)),
            },
            Query::Players { challenge } => {
                if ok(challenge, &self.challenges) {
                    encode_players(&src.players())
                } else {
                    encode_challenge(self.challenges.issue(ip))
                }
            }
            Query::Rules { challenge } => {
                if ok(challenge, &self.challenges) {
                    encode_rules(&src.rules())
                } else {
                    encode_challenge(self.challenges.issue(ip))
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_stock_layout() {
        let info = ServerInfo {
            name: "My Garry's Mod Server".into(),
            map: "gm_flatgrass".into(),
            game: "Sandbox".into(),
            max_players: 4,
            environment: b'w',
            version: "2026.04.29".into(),
            port: 27015,
            steam_id: 0x0140_cdc4_1cc0_ec01,
            keywords: "gm:sandbox gmc:other ver:261112".into(),
            ..Default::default()
        };
        let stock: &[u8] = b"\xff\xff\xff\xffI\x11My Garry's Mod Server\x00gm_flatgrass\x00garrysmod\x00Sandbox\x00\xa0\x0f\x00\x04\x00dw\x00\x002026.04.29\x00\xb1\x87i\x01\xec\xc0\x1c\xc4\xcd@\x01gm:sandbox gmc:other ver:261112\x00\xa0\x0f\x00\x00\x00\x00\x00\x00";
        assert_eq!(encode_info(&info), stock);
    }

    #[test]
    fn challenge_flow() {
        struct S;
        impl InfoSource for S {
            fn info(&self) -> ServerInfo {
                ServerInfo::default()
            }
            fn players(&self) -> Vec<PlayerEntry> {
                vec![PlayerEntry { name: "a".into(), score: 1, duration: 2.0 }]
            }
            fn rules(&self) -> Vec<(String, String)> {
                vec![("k".into(), "v".into())]
            }
        }
        let mut r = Responder::default();
        let ip: IpAddr = "10.0.0.1".parse().unwrap();
        let mut q = b"\xff\xff\xff\xffTSource Engine Query\x00".to_vec();
        let resp = r.handle(ip, &q, &S).unwrap();
        assert_eq!(resp[4], S2C_CHALLENGE);
        q.extend_from_slice(&resp[5..9]);
        let resp = r.handle(ip, &q, &S).unwrap();
        assert_eq!(resp[4], S2A_INFO_SRC);
        let mut p = b"\xff\xff\xff\xffU".to_vec();
        p.extend_from_slice(&(-1i32).to_le_bytes());
        let c = r.handle(ip, &p, &S).unwrap();
        assert_eq!(c[4], S2C_CHALLENGE);
        let mut p2 = b"\xff\xff\xff\xffU".to_vec();
        p2.extend_from_slice(&c[5..9]);
        assert_eq!(r.handle(ip, &p2, &S).unwrap()[4], S2A_PLAYER);
    }
}
