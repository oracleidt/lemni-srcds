use crate::capture::{self, Dir};
use anyhow::Result;
use bitbuf::BitReader;
use netchan::{NetChannel, Received};
use proto::msg::{self, Msg};
use proto::{classify, connless, lzss, split, PacketKind};
use std::io::Write;

pub fn run(path: &str, out: &str) -> Result<()> {
    let recs = capture::read_all(std::fs::File::open(path)?)?;
    let mut reasm = [split::Reassembler::default(), split::Reassembler::default()];
    let mut chans: [Option<NetChannel>; 2] = [None, None];
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut done = false;
    for rec in recs.iter() {
        if done {
            break;
        }
        let d = rec.dir as usize;
        let mut data = rec.data.clone();
        if classify(&data) == Some(PacketKind::Split) {
            match reasm[d].push(&data) {
                Ok(Some(full)) => data = full,
                _ => continue,
            }
        }
        if classify(&data) == Some(PacketKind::Compressed) {
            match lzss::decompress(&data[4..], 1 << 24) {
                Ok(x) => data = x,
                Err(_) => continue,
            }
        }
        match classify(&data) {
            Some(PacketKind::Connectionless) => {
                if rec.dir == Dir::ServerToClient && data.get(4) == Some(&connless::S2C_CHALLENGE) {
                    if let Ok(c) = connless::parse_challenge(&data) {
                        chans = [Some(NetChannel::new(c.server_challenge)), Some(NetChannel::new(c.server_challenge))];
                        blocks.clear();
                    }
                }
            }
            Some(PacketKind::Netchan) => {
                let Some(ch) = chans[d].as_mut() else { continue };
                let Ok(inc) = ch.process(&data) else { continue };
                for r in &inc.reliable {
                    if let Received::Messages(m) = r {
                        if rec.dir == Dir::ServerToClient {
                            blocks.push(m.clone());
                        } else {
                            let mut rd = BitReader::new(m);
                            while rd.remaining() >= 6 {
                                match msg::decode(&mut rd, msg::Dir::ClientToServer) {
                                    Ok(Msg::SignonState { state: 6, .. }) => done = true,
                                    Ok(_) => {}
                                    Err(_) => break,
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut f = std::fs::File::create(out)?;
    f.write_all(b"GMRSFIX1")?;
    f.write_all(&(blocks.len() as u32).to_le_bytes())?;
    for b in &blocks {
        f.write_all(&(b.len() as u32).to_le_bytes())?;
        f.write_all(b)?;
        let mut rd = BitReader::new(b);
        let mut names = Vec::new();
        while rd.remaining() >= 6 {
            match msg::decode(&mut rd, msg::Dir::ServerToClient) {
                Ok(m) => names.push(msg::name(&m)),
                Err(e) => {
                    names.push("ERR");
                    eprintln!("{e}");
                    break;
                }
            }
        }
        println!("block {} bytes: {}", b.len(), names.join(" "));
    }
    Ok(())
}
