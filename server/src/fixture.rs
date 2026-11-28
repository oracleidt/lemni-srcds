use bitbuf::BitReader;
use proto::msg::{self, Msg};

pub struct SignonFixture {
    pub blocks: Vec<Vec<Msg>>,
}

impl SignonFixture {
    pub fn load(path: &std::path::Path) -> anyhow::Result<Self> {
        Self::from_bytes(&std::fs::read(path)?)
    }

    pub fn from_bytes(d: &[u8]) -> anyhow::Result<Self> {
        anyhow::ensure!(d.len() >= 12 && &d[..8] == b"GMRSFIX1", "bad fixture");
        let n = u32::from_le_bytes(d[8..12].try_into().unwrap()) as usize;
        let mut p = 12;
        let mut blocks = Vec::with_capacity(n);
        for _ in 0..n {
            let len = u32::from_le_bytes(d[p..p + 4].try_into().unwrap()) as usize;
            p += 4;
            let b = &d[p..p + len];
            p += len;
            let mut r = BitReader::new(b);
            let mut msgs = Vec::new();
            while r.remaining() >= msg::NETMSG_TYPE_BITS as usize {
                msgs.push(msg::decode(&mut r, msg::Dir::ServerToClient)?);
            }
            blocks.push(msgs);
        }
        Ok(Self { blocks })
    }

    pub fn snapshot_tick(&self) -> Option<i32> {
        self.blocks.get(4)?.iter().find_map(|m| if let Msg::Tick { tick, .. } = m { Some(*tick) } else { None })
    }
}
