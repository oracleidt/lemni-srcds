use crate::capture::{self, Dir};
use anyhow::Result;
use proto::netchan_header::{self, HeaderOptions};
use proto::{classify, lzss, split, PacketKind};

pub fn hex(data: &[u8]) -> String {
    let mut s = String::new();
    for (i, chunk) in data.chunks(16).enumerate() {
        s.push_str(&format!("    {:04x}  ", i * 16));
        for b in chunk {
            s.push_str(&format!("{b:02x} "));
        }
        for _ in chunk.len()..16 {
            s.push_str("   ");
        }
        s.push(' ');
        for &b in chunk {
            s.push(if (0x20..0x7f).contains(&b) { b as char } else { '.' });
        }
        s.push('\n');
    }
    s
}

pub fn dump(path: &str, opts: &[String]) -> Result<()> {
    let show_hex = opts.iter().any(|o| o == "--hex");
    let limit = opts
        .iter()
        .position(|o| o == "--limit")
        .and_then(|i| opts.get(i + 1))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(usize::MAX);
    let hex_max = opts
        .iter()
        .position(|o| o == "--hexmax")
        .and_then(|i| opts.get(i + 1))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(256);
    let recs = capture::read_all(std::fs::File::open(path)?)?;
    let mut reasm = [split::Reassembler::default(), split::Reassembler::default()];
    for (idx, rec) in recs.iter().enumerate().take(limit) {
        let dir = match rec.dir {
            Dir::ClientToServer => "C>S",
            Dir::ServerToClient => "S>C",
        };
        let mut data = rec.data.clone();
        let mut note = String::new();
        if classify(&data) == Some(PacketKind::Split) {
            let (h, _) = split::parse_header(&data)?;
            note = format!("split seq={} {}/{} size={}", h.sequence, h.number + 1, h.count, h.split_size);
            match reasm[rec.dir as usize].push(&data)? {
                Some(full) => {
                    data = full;
                    note.push_str(&format!(" -> reassembled {} bytes", data.len()));
                }
                None => {
                    println!("#{idx:<6} {:>10.3}s {dir} {:>5}B {note}", rec.micros as f64 / 1e6, rec.data.len());
                    continue;
                }
            }
        }
        if classify(&data) == Some(PacketKind::Compressed) {
            match lzss::decompress(&data[4..], 1 << 22) {
                Ok(d) => {
                    note.push_str(&format!(" lzss {}->{}", data.len(), d.len()));
                    data = d;
                }
                Err(_) => note.push_str(" lzss-fail"),
            }
        }
        let kind = classify(&data);
        let desc = match kind {
            Some(PacketKind::Connectionless) => {
                let t = data.get(4).copied().unwrap_or(0);
                format!("connless type=0x{t:02x} '{}'", if t.is_ascii_graphic() { t as char } else { '?' })
            }
            Some(PacketKind::Netchan) => {
                let h = netchan_header::parse(&data, &HeaderOptions::default());
                match h {
                    Ok(h) => format!(
                        "netchan seq={} ack={} flags=0x{:02x} cksum={} rel=0x{:02x} choked={} hdrbits={}",
                        h.sequence,
                        h.ack,
                        h.flags,
                        if h.checksum_ok { "ok" } else { "BAD" },
                        h.reliable_state,
                        h.choked,
                        h.header_bits
                    ),
                    Err(e) => format!("netchan parse error {e}"),
                }
            }
            _ => "other".into(),
        };
        println!("#{idx:<6} {:>10.3}s {dir} {:>5}B {desc} {note}", rec.micros as f64 / 1e6, data.len());
        if show_hex {
            print!("{}", hex(&data[..data.len().min(hex_max)]));
        }
    }
    Ok(())
}
