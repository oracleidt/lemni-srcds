use crate::capture::{self, Dir};
use anyhow::Result;
use bitbuf::{BitReader, BitWriter};
use netchan::{NetChannel, Received};
use proto::msg::{self, Msg};
use proto::{classify, connless, lzss, split, PacketKind};
use std::collections::BTreeMap;

#[derive(Default)]
struct Tally {
    count: BTreeMap<(&'static str, &'static str), usize>,
    mismatch: BTreeMap<&'static str, usize>,
    failures: Vec<String>,
    fx: Option<crate::fx::Fx>,
}

fn walk(t: &mut Tally, ents: &mut Option<crate::ents::EntDecoder>, tt: &mut crate::tables::TableTracker, data: &[u8], start: usize, end: usize, dir: msg::Dir, label: &str, dump: bool, idx: usize) {
    let mut r = BitReader::with_bits(data, end);
    if r.seek(start).is_err() {
        return;
    }
    let dname = if dir == msg::Dir::ServerToClient { "S>C" } else { "C>S" };
    while r.remaining() >= msg::NETMSG_TYPE_BITS as usize {
        let before = r.pos();
        match msg::decode(&mut r, dir) {
            Ok(m) => {
                let after = r.pos();
                let mut w = BitWriter::new();
                msg::encode(&m, &mut w);
                let mut orig = BitReader::with_bits(data, after);
                orig.seek(before).unwrap();
                let orig_bits = orig.read_bits_vec(after - before).unwrap();
                let same = w.bits_written() == after - before && w.as_bytes() == &orig_bits[..];
                if !same {
                    *t.mismatch.entry(msg::name(&m)).or_default() += 1;
                }
                *t.count.entry((dname, msg::name(&m))).or_default() += 1;
                if let Some(e) = ents.as_mut() {
                    e.feed_tables(tt);
                    e.feed(idx, &m);
                }
                if let Some(fx) = t.fx.as_mut() {
                    fx.feed(idx, label, &m);
                }
                if let Msg::Move { new_commands, backup_commands, data } = &m {
                    let total = new_commands + backup_commands;
                    let mut r = BitReader::with_bits(&data.data, data.bits);
                    let mut from = proto::usercmd::UserCmd::default();
                    let mut ok = true;
                    for _ in 0..total {
                        match proto::usercmd::UserCmd::read(&mut r, &from) {
                            Ok(c) => {
                                if std::env::var_os("SHOW_CMDS").is_some() && (c.impulse != 0 || c.flag_3a || c.extra5 != [0; 5] || c.weaponselect != 0 || c.world_click) {
                                    println!("cmd {} imp {} 3a {} x5 {:?} wsel {} wc {} btn {:x}", c.command_number, c.impulse, c.flag_3a, c.extra5, c.weaponselect, c.world_click, c.buttons);
                                }
                                from = c
                            }
                            Err(_) => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok && r.pos() == data.bits {
                        *t.count.entry(("C>S", "usercmd_ok")).or_default() += 1;
                    } else {
                        *t.count.entry(("C>S", "usercmd_BAD")).or_default() += 1;
                    }
                }
                if dir == msg::Dir::ServerToClient {
                    tt.feed(&m);
                }
                if dump {
                    print_msg(idx, dname, label, &m);
                }
            }
            Err(e) => {
                t.failures.push(format!("#{idx} {dname} {label} at bit {before}: {e}"));
                return;
            }
        }
    }
}

fn print_msg(idx: usize, dir: &str, label: &str, m: &Msg) {
    let detail = match m {
        Msg::Print(s) => format!("{:?}", s.chars().take(60).collect::<String>()),
        Msg::ServerInfo(si) => format!("{si:?}"),
        Msg::SignonState { state, spawn_count } => format!("state={state} spawn={spawn_count}"),
        Msg::CreateStringTable(c) => format!("{} max=2^{} entries={} fixed={:?} compressed={} bits={}", c.name, c.max_entries_log2, c.num_entries, c.userdata_fixed, c.compressed, c.data.bits),
        Msg::UpdateStringTable { table_id, changed, data } => format!("table={table_id} changed={changed} bits={}", data.bits),
        Msg::ClassInfo { count, create_on_client, classes } => format!("count={count} create_on_client={create_on_client} listed={}", classes.len()),
        Msg::SetConVar(v) => format!("{} vars: {}", v.len(), v.iter().take(6).map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ")),
        Msg::StringCmd(s) => format!("{s:?}"),
        Msg::ClientInfo(ci) => format!("{ci:?}"),
        Msg::UserMessage { msg_type, data } => format!("type={msg_type} bits={}", data.bits),
        Msg::GModServerToClient(d) | Msg::GModClientToServer(d) => {
            let hex = std::env::var("GMOD_HEX").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
            let shown: String = d.data.iter().take(hex).map(|b| format!("{b:02x}")).collect();
            format!("bits={} type={} {shown}", d.bits, d.data.first().copied().unwrap_or(0))
        }
        Msg::PacketEntities { max_entries, delta_from, baseline, updated, update_baseline, data } => format!("max={max_entries} delta={delta_from:?} baseline={baseline} updated={updated} upd_base={update_baseline} bits={}", data.bits),
        Msg::Tick { tick, .. } => format!("tick={tick}"),
        Msg::SendTable { needs_decoder, data } => format!("needs_decoder={needs_decoder} bits={}", data.bits),
        _ => String::new(),
    };
    println!("#{idx:<6} {dir} {label:<4} {} {detail}", msg::name(m));
}

pub fn run(path: &str, opts: &[String]) -> Result<()> {
    let dump = opts.iter().any(|o| o == "--dump");
    let until = opts.iter().position(|o| o == "--until").and_then(|i| opts.get(i + 1)).and_then(|v| v.parse::<usize>().ok()).unwrap_or(usize::MAX);
    let recs = capture::read_all(std::fs::File::open(path)?)?;
    let mut reasm = [split::Reassembler::default(), split::Reassembler::default()];
    let mut chans: [Option<NetChannel>; 2] = [None, None];
    let mut tally = Tally::default();
    let fx = crate::fx::Fx::new(opts);
    if fx.active() {
        tally.fx = Some(fx);
    }
    let mut tt = crate::tables::TableTracker::default();
    let mut ents = opts.iter().position(|o| o == "--ents").and_then(|i| opts.get(i + 1)).map(|p| crate::ents::EntDecoder::new(p));
    let mut netchan_errors = 0usize;
    for (idx, rec) in recs.iter().enumerate() {
        if idx > until {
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
                    }
                }
            }
            Some(PacketKind::Netchan) => {
                let Some(ch) = chans[d].as_mut() else { continue };
                let dir = if rec.dir == Dir::ServerToClient { msg::Dir::ServerToClient } else { msg::Dir::ClientToServer };
                match ch.process(&data) {
                    Ok(inc) => {
                        for r in &inc.reliable {
                            match r {
                                Received::Messages(m) => walk(&mut tally, &mut ents, &mut tt, m, 0, m.len() * 8, dir, "rel", dump, idx),
                                Received::File { info, data } => {
                                    if dump {
                                        println!("#{idx:<6} file {} {} bytes", info.name, data.len());
                                    }
                                }
                            }
                        }
                        walk(&mut tally, &mut ents, &mut tt, &inc.unreliable, inc.unreliable_start_bit, inc.unreliable_end_bit, dir, "unr", dump && !matches!(dir, msg::Dir::ClientToServer), idx);
                    }
                    Err(_) => netchan_errors += 1,
                }
            }
            _ => {}
        }
    }
    if let Some(dir) = opts.iter().position(|o| o == "--tables").and_then(|i| opts.get(i + 1)) {
        tt.dump(dir);
    }
    println!("--- message counts ---");
    for ((d, n), c) in &tally.count {
        println!("{d} {n:<28} {c}");
    }
    println!("--- re-encode mismatches ---");
    for (n, c) in &tally.mismatch {
        println!("{n:<28} {c}");
    }
    println!("netchan errors: {netchan_errors}");
    if let Some(e) = &ents {
        println!("packet entities ok {} bad {} enters {} deltas {} props {}", e.ok, e.bad, e.enters, e.deltas, e.props);
        for f in &e.first_errors {
            println!("  {f}");
        }
    }
    if let Some(fx) = &tally.fx {
        fx.report();
    }
    println!("decode failures: {}", tally.failures.len());
    for f in tally.failures.iter().take(20) {
        println!("  {f}");
    }
    Ok(())
}
