use crate::net::NetHandle;
use bitbuf::{BitReader, BitWriter};
use netchan::{NetChannel, Received};
use proto::msg::{self, Bits, Msg};
use proto::{lzss, split};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::Instant;

pub const SIGNON_CONNECTED: u8 = 2;
pub const SIGNON_NEW: u8 = 3;
pub const SIGNON_PRESPAWN: u8 = 4;
pub const SIGNON_SPAWN: u8 = 5;
pub const SIGNON_FULL: u8 = 6;

pub struct Client {
    pub slot: usize,
    pub addr: SocketAddr,
    pub challenge: u32,
    pub name: String,
    pub steam_id: u64,
    pub chan: NetChannel,
    pub signon: u8,
    pub connected_at: Instant,
    pub last_packet: Instant,
    pub userinfo: HashMap<String, String>,
    pub userinfo_dirty: bool,
    pub userinfo_gen: u64,
    pub lag_key: (u64, i32, i32, u32, u32),
    pub lag_val: (f32, bool),
    pub tx_tick: i32,
    pub tx_bits: Option<std::sync::Arc<Vec<u64>>>,
    pub listen_events: [u32; 16],
    pub next_name_change: f64,
    pub acked_tick: i32,
    pub nw_sync_at: Option<std::time::Instant>,
    pub resync_at: Option<std::time::Instant>,
    pub keys_down: Vec<u8>,
    pub recreate_pending: bool,
    pub hold_scripted: Option<std::time::Instant>,
    pub view_ent: u32,
    pub full_wait: Option<(u32, std::time::Instant)>,
    pub keys_cmd: i32,
    pub snapshot_tick: Option<i32>,
    pub signon_rec: Option<u32>,
    pub snapshot_max_entries: u32,
    pub send_table_crc: Option<u32>,
    pub split_seq: i32,
    pub traffic: [u64; 4],
    pub pending_events: Vec<ClientEvent>,
    pub user_id: i32,
    pub frames: world::ClientFrames,
    pub tables_tick: u64,
    pub last_full: u32,
    pub table_acked: u64,
    pub nopack: bool,
    pub sent_stamps: std::collections::VecDeque<(u32, u64)>,
    pub unreliable: Vec<Msg>,
    pub snd_q: Vec<proto::sound::SoundInfo>,
    pub te_q: Vec<std::sync::Arc<tempent::SharedTe>>,
    pub next_send: Instant,
    pub rate: f32,
    pub update_rate: f32,
}

#[derive(Debug, Clone)]
pub enum ClientEvent {
    Signon(u8),
    StringCmd(String),
    Disconnect(String),
    UserCmds { new: u32, backup: u32, data: Bits },
    GMod(Bits),
    ClientInfo(u32),
    Voice(Bits),
    NameChange(String, String),
    FileRequest(u32, u32),
}

impl Client {
    pub fn new(slot: usize, addr: SocketAddr, name: String, steam_id: u64, challenge: u32) -> Self {
        let mut chan = NetChannel::new(challenge);
        if crate::net::p2p_id(&addr).is_some() {
            chan.frag_size = netchan::P2P_FRAG_SIZE;
            chan.max_fragments_per_packet = 8;
        }
        Self {
            slot,
            addr,
            challenge,
            name,
            steam_id,
            chan,
            signon: 0,
            connected_at: Instant::now(),
            last_packet: Instant::now(),
            userinfo: HashMap::new(),
            userinfo_dirty: true,
            userinfo_gen: 1,
            lag_key: (0, 0, 0, 0, 0),
            lag_val: (0.0, false),
            tx_tick: i32::MIN,
            tx_bits: None,
            listen_events: [0; 16],
            next_name_change: 0.0,
            acked_tick: -1,
            nw_sync_at: None,
            resync_at: None,
            keys_down: Vec::new(),
            recreate_pending: false,
            hold_scripted: None,
            view_ent: 0,
            full_wait: None,
            keys_cmd: i32::MIN,
            snapshot_tick: None,
            signon_rec: None,
            snapshot_max_entries: 0,
            send_table_crc: None,
            split_seq: 1,
            traffic: [0; 4],
            pending_events: Vec::new(),
            user_id: 0,
            frames: world::ClientFrames::default(),
            tables_tick: 0,
            last_full: 0,
            table_acked: 0,
            nopack: false,
            sent_stamps: std::collections::VecDeque::new(),
            unreliable: Vec::new(),
            snd_q: Vec::new(),
            te_q: Vec::new(),
            next_send: Instant::now(),
            rate: 1_048_576.0,
            update_rate: 66.0,
        }
    }

    pub fn entity_index(&self) -> u32 {
        self.slot as u32 + 1
    }

    pub fn queue_reliable(&mut self, msgs: &[Msg]) {
        let mut w = BitWriter::with_capacity(1024);
        for m in msgs {
            msg::encode(m, &mut w);
        }
        self.chan.queue_reliable_bits(&w);
    }

    pub fn process_packet(&mut self, data: &[u8]) -> Result<(), netchan::NetError> {
        self.traffic[2] += data.len() as u64 + 28;
        self.traffic[3] += 1;
        let inc = self.chan.process(data)?;
        self.last_packet = Instant::now();
        for r in &inc.reliable {
            if let Received::Messages(m) = r {
                let mut rd = BitReader::new(m);
                self.consume(&mut rd);
            }
        }
        let mut rd = inc.unreliable_reader();
        self.consume(&mut rd);
        Ok(())
    }

    fn consume(&mut self, r: &mut BitReader) {
        while r.remaining() >= msg::NETMSG_TYPE_BITS as usize {
            let m = match msg::decode(r, msg::Dir::ClientToServer) {
                Ok(m) => m,
                Err(e) => {
                    tracing::debug!("client {} bad message: {e}", self.name);
                    return;
                }
            };
            match m {
                Msg::ListenEvents(mask) => self.listen_events = mask,
                Msg::SetConVar(vars) => {
                    self.userinfo_dirty = true;
                    for (k, v) in vars {
                        if k.eq_ignore_ascii_case("name") {
                            if !self.name.is_empty() && self.name != *v {
                                self.pending_events.push(ClientEvent::NameChange(self.name.clone(), v.clone()));
                            }
                            self.name = v.clone();
                        }
                        if k.eq_ignore_ascii_case("rate") {
                            if let Ok(r) = v.trim().parse::<f32>() {
                                self.rate = r;
                            }
                        }
                        if k.eq_ignore_ascii_case("cl_updaterate") {
                            if let Ok(r) = v.trim().parse::<f32>() {
                                self.update_rate = r;
                            }
                        }
                        self.userinfo.insert(k, v);
                        self.userinfo_gen += 1;
                    }
                }
                Msg::SignonState { state, .. } => self.pending_events.push(ClientEvent::Signon(state)),
                Msg::Tick { tick, .. } => self.acked_tick = tick,
                Msg::StringCmd(s) => self.pending_events.push(ClientEvent::StringCmd(s)),
                Msg::Disconnect(s) => self.pending_events.push(ClientEvent::Disconnect(s)),
                Msg::Move { new_commands, backup_commands, data } => {
                    self.pending_events.push(ClientEvent::UserCmds { new: new_commands, backup: backup_commands, data })
                }
                Msg::GModClientToServer(b) => self.pending_events.push(ClientEvent::GMod(b)),
                Msg::ClcVoiceData(b) => self.pending_events.push(ClientEvent::Voice(b)),
                Msg::File { transfer_id, request: Some((_, idx)) } => self.pending_events.push(ClientEvent::FileRequest(transfer_id, idx)),
                Msg::ClientInfo(ci) => {
                    self.send_table_crc = Some(ci.send_table_crc);
                    self.pending_events.push(ClientEvent::ClientInfo(ci.send_table_crc));
                }
                _ => {}
            }
        }
    }

    pub fn transmit(&mut self, net: &NetHandle, unreliable: Option<&BitWriter>) -> usize {
        let pkt = self.chan.transmit(unreliable);
        self.traffic[0] += pkt.len() as u64 + 28;
        self.traffic[1] += 1;
        send_framed(net, self.addr, &pkt, &mut self.split_seq);
        pkt.len()
    }
}

pub fn send_framed(net: &NetHandle, to: SocketAddr, pkt: &[u8], split_seq: &mut i32) {
    if pkt.len() <= split::MAX_ROUTABLE_PAYLOAD {
        net.send(to, pkt);
        return;
    }
    let p2p = crate::net::p2p_id(&to).is_some();
    let body = match if pkt.len() >= 4096 && !p2p { lzss::compress(pkt) } else { None } {
        Some(c) if c.len() + 4 < pkt.len() => {
            let mut v = Vec::with_capacity(c.len() + 4);
            v.extend_from_slice(&proto::COMPRESSED_HEADER.to_le_bytes());
            v.extend_from_slice(&c);
            v
        }
        _ => pkt.to_vec(),
    };
    if body.len() <= split::MAX_ROUTABLE_PAYLOAD || p2p {
        net.send(to, &body);
        return;
    }
    *split_seq = split_seq.wrapping_add(1) & 0x7fff_ffff;
    match split::split(&body, *split_seq, split::DEFAULT_SPLIT_SIZE) {
        Ok(parts) => net.send_split(to, parts),
        Err(_) => tracing::warn!("packet to {to} too large to split: {} bytes ({} raw)", body.len(), pkt.len()),
    }
}
