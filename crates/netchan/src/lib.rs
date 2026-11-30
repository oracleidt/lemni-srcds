use bitbuf::{BitReader, BitWriter};
use proto::checksum::short_checksum;
use proto::lzss;
use std::collections::VecDeque;
use std::time::Instant;

pub const FRAG_BITS: u32 = 12;
pub const FRAG_SIZE: usize = 1 << FRAG_BITS;
pub const P2P_FRAG_SIZE: usize = 256;
pub const MAX_SUBCHANNELS: usize = 16;
pub const SUBCHANNEL_BITS: u32 = 4;
pub const START_FRAGMENT_BITS: u32 = 18;
pub const NUM_FRAGMENT_BITS: u32 = 5;
pub const MAX_FRAGMENTS_PER_CHUNK: u32 = (1 << NUM_FRAGMENT_BITS) - 1;
pub const SIZE_BITS: u32 = 30;
pub const MAX_TRANSFER_SIZE: usize = 0x0fff_ffff;
pub const NETMSG_TYPE_BITS: u32 = 6;
pub const MAX_STREAMS: usize = 2;
pub const STREAM_NORMAL: usize = 0;
pub const STREAM_FILE: usize = 1;
pub const MAX_FILENAME: usize = 0x104;
pub const MIN_PACKET_BYTES: usize = 16;

pub const FLAG_RELIABLE: u8 = 0x01;
pub const FLAG_CHOKED: u8 = 0x10;
pub const FLAG_CHALLENGE: u8 = 0x20;

#[derive(Debug, thiserror::Error)]
pub enum NetError {
    #[error("bits: {0}")]
    Bits(#[from] bitbuf::BitError),
    #[error("checksum mismatch")]
    Checksum,
    #[error("challenge mismatch")]
    Challenge,
    #[error("stale or duplicate packet {0} <= {1}")]
    Stale(i32, i32),
    #[error("bad fragment: {0}")]
    Fragment(&'static str),
    #[error("decompression failed")]
    Decompress,
    #[error("packet too short")]
    Short,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubState {
    Free,
    ToSend,
    Waiting,
    Dirty,
}

#[derive(Debug, Clone, Copy)]
struct SubChannel {
    state: SubState,
    start: [u32; MAX_STREAMS],
    num: [u32; MAX_STREAMS],
    send_seq: i32,
}

impl Default for SubChannel {
    fn default() -> Self {
        Self { state: SubState::Free, start: [0; 2], num: [0; 2], send_seq: 0 }
    }
}

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub transfer_id: u32,
    pub name: String,
}

struct OutTransfer {
    data: Vec<u8>,
    compressed: bool,
    uncompressed_size: u32,
    file: Option<FileInfo>,
    num_fragments: u32,
    next_fragment: u32,
    acked: u32,
    header_acked: bool,
    frag: usize,
}

impl OutTransfer {
    fn new(raw: Vec<u8>, file: Option<FileInfo>, compress_min: usize, frag: usize) -> Self {
        let uncompressed_size = raw.len() as u32;
        let (data, compressed) = if raw.len() >= compress_min {
            match lzss::compress(&raw) {
                Some(c) => (c, true),
                None => (raw, false),
            }
        } else {
            (raw, false)
        };
        let num_fragments = data.len().div_ceil(frag).max(1) as u32;
        Self { data, compressed, uncompressed_size, file, num_fragments, next_fragment: 0, acked: 0, header_acked: false, frag }
    }

    fn chunk(&self, start: u32, num: u32) -> &[u8] {
        let s = start as usize * self.frag;
        let e = ((start + num) as usize * self.frag).min(self.data.len());
        &self.data[s.min(e)..e]
    }
}

struct InTransfer {
    buf: Vec<u8>,
    compressed: bool,
    uncompressed_size: u32,
    file: Option<FileInfo>,
    num_fragments: u32,
    received: Vec<bool>,
    received_count: u32,
}

#[derive(Debug, Clone)]
pub enum Received {
    Messages(Vec<u8>),
    File { info: FileInfo, data: Vec<u8> },
}

#[derive(Debug)]
pub struct Incoming {
    pub sequence: i32,
    pub ack: i32,
    pub choked: u8,
    pub reliable: Vec<Received>,
    pub unreliable: Vec<u8>,
    pub unreliable_start_bit: usize,
    pub unreliable_end_bit: usize,
    pub dropped: i32,
}

impl Incoming {
    pub fn unreliable_reader(&self) -> BitReader<'_> {
        let mut r = BitReader::with_bits(&self.unreliable, self.unreliable_end_bit);
        let _ = r.seek(self.unreliable_start_bit);
        r
    }
}

#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub packets_in: u64,
    pub packets_out: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub dropped: u64,
    pub reliable_resends: u64,
}

pub struct NetChannel {
    out_seq: i32,
    in_seq: i32,
    out_seq_ack: i32,
    out_rel_state: u16,
    in_rel_state: u16,
    challenge: u32,
    strict_challenge: bool,
    seen_challenge: bool,
    choked: u8,
    subs: [SubChannel; MAX_SUBCHANNELS],
    waiting: [VecDeque<OutTransfer>; MAX_STREAMS],
    incoming: [Option<InTransfer>; MAX_STREAMS],
    reliable: BitWriter,
    pub max_fragments_per_packet: u32,
    pub frag_size: usize,
    pub pipeline: usize,
    pub compress_min: usize,
    pub checksum: bool,
    pub last_received: Instant,
    pub stats: Stats,
    next_file_id: u32,
    send_times: [(i32, Option<Instant>); 64],
    pub latency: f32,
    pub loss: f32,

    out_frames: Vec<(i32, Instant, f32)>,
    flow_latency: f32,
    flow_next: Instant,
    rate_window: (Instant, u64, u64),
    rates: (f32, f32),
}

impl NetChannel {
    pub fn new(challenge: u32) -> Self {
        Self {
            out_seq: 1,
            in_seq: 0,
            out_seq_ack: 0,
            out_rel_state: 0,
            in_rel_state: 0,
            challenge,
            strict_challenge: true,
            seen_challenge: false,
            choked: 0,
            subs: [SubChannel::default(); MAX_SUBCHANNELS],
            waiting: [VecDeque::new(), VecDeque::new()],
            incoming: [None, None],
            reliable: BitWriter::with_capacity(4096),
            max_fragments_per_packet: 6,
            frag_size: FRAG_SIZE,
            pipeline: 1,
            compress_min: 1024,
            checksum: true,
            last_received: Instant::now(),
            stats: Stats::default(),
            next_file_id: 1,
            send_times: [(0, None); 64],
            latency: 0.0,
            loss: 0.0,

            out_frames: vec![(-1, Instant::now(), -1.0); 64],
            flow_latency: 0.0,
            flow_next: Instant::now(),
            rate_window: (Instant::now(), 0, 0),
            rates: (0.0, 0.0),
        }
    }

    fn roll_rates(&mut self) {
        let el = self.rate_window.0.elapsed().as_secs_f32();
        if el >= 1.0 {
            self.rates = ((self.stats.bytes_in - self.rate_window.1) as f32 / el, (self.stats.bytes_out - self.rate_window.2) as f32 / el);
            self.rate_window = (Instant::now(), self.stats.bytes_in, self.stats.bytes_out);
        }
    }

    pub fn rate_in(&self) -> f32 {
        if self.rate_window.0.elapsed().as_secs_f32() > 3.0 {
            0.0
        } else {
            self.rates.0
        }
    }

    pub fn rate_out(&self) -> f32 {
        if self.rate_window.0.elapsed().as_secs_f32() > 3.0 {
            0.0
        } else {
            self.rates.1
        }
    }

    fn flow_ack(&mut self, ack: i32) {
        let now = Instant::now();
        if ack > self.out_seq - 64 {
            let f = &mut self.out_frames[(ack & 63) as usize];
            if f.0 == ack && f.2 < 0.0 {
                f.2 = now.saturating_duration_since(f.1).as_secs_f32().max(0.0);
            }
        }
        if now >= self.flow_next {
            self.flow_next = now + std::time::Duration::from_millis(250);
            let mut total = 0.0f32;
            let mut n = 0;
            for f in &self.out_frames {
                if f.0 >= 0 && f.0 > self.out_seq - 64 && f.2 > -1.0 && f.2 >= 0.0 {
                    total += f.2;
                    n += 1;
                }
            }
            if n > 0 {
                self.flow_latency = total / n as f32;
            }
        }
    }

    pub fn latency_outgoing(&self) -> f32 {
        self.flow_latency
    }

    pub fn out_sequence(&self) -> i32 {
        self.out_seq
    }

    pub fn in_sequence(&self) -> i32 {
        self.in_seq
    }

    pub fn acked_sequence(&self) -> i32 {
        self.out_seq_ack
    }

    pub fn reliable_buffer(&mut self) -> &mut BitWriter {
        &mut self.reliable
    }

    pub fn can_send_more_reliable(&self) -> bool {
        if self.subs.iter().any(|s| s.state == SubState::ToSend) {
            return true;
        }
        if !self.subs.iter().any(|s| s.state == SubState::Free) {
            return false;
        }
        (0..MAX_STREAMS).any(|stream| {
            let Some(t) = self.waiting[stream].front() else { return false };
            if t.next_fragment >= t.num_fragments {
                return false;
            }
            let in_flight = self.subs.iter().filter(|s| s.state != SubState::Free && s.num[stream] > 0).count();
            in_flight == 0 || (t.header_acked && in_flight < self.pipeline.max(1))
        })
    }

    pub fn has_pending_reliable(&self) -> bool {
        self.reliable.bits_written() > 0 || self.waiting.iter().any(|w| !w.is_empty())
    }

    pub fn pending_reliable_bytes(&self) -> usize {
        self.reliable.bytes_written() + self.waiting.iter().flat_map(|w| w.iter()).map(|t| t.data.len()).sum::<usize>()
    }

    pub fn queue_reliable_bits(&mut self, msg: &BitWriter) {
        self.reliable.append(msg);
    }

    pub fn queue_file_id(&mut self, name: &str, data: Vec<u8>, id: u32) {
        let t = OutTransfer::new(data, Some(FileInfo { transfer_id: id, name: name.to_string() }), self.compress_min, self.frag_size);
        self.waiting[STREAM_FILE].push_back(t);
    }

    pub fn queue_file(&mut self, name: &str, data: Vec<u8>) -> u32 {
        let id = self.next_file_id;
        self.next_file_id = self.next_file_id.wrapping_add(1);
        let t = OutTransfer::new(data, Some(FileInfo { transfer_id: id, name: name.to_string() }), self.compress_min, self.frag_size);
        self.waiting[STREAM_FILE].push_back(t);
        id
    }

    pub fn note_choked(&mut self) {
        self.choked = self.choked.saturating_add(1);
    }

    fn flush_reliable_to_transfer(&mut self) {
        if self.waiting[STREAM_NORMAL].is_empty() && self.reliable.bits_written() > 0 {
            let mut w = std::mem::take(&mut self.reliable);
            let bits = w.bits_written();
            let pad = (8 - bits % 8) % 8;
            if pad >= NETMSG_TYPE_BITS as usize {
                w.write_ubits(0, NETMSG_TYPE_BITS);
            }
            let raw = w.into_bytes();
            self.waiting[STREAM_NORMAL].push_back(OutTransfer::new(raw, None, self.compress_min, self.frag_size));
            self.reliable = BitWriter::with_capacity(4096);
        }
    }

    fn update_subchannels(&mut self) -> Option<usize> {
        if let Some(i) = self.subs.iter().position(|s| s.state == SubState::ToSend) {
            self.stats.reliable_resends += 1;
            return Some(i);
        }
        let free = self.subs.iter().position(|s| s.state == SubState::Free)?;
        let mut sent_any = false;
        let mut sub = SubChannel::default();
        let background_files = !self.waiting[STREAM_NORMAL].is_empty();
        for stream in 0..MAX_STREAMS {
            let in_flight = self.subs.iter().filter(|s| s.state != SubState::Free && s.num[stream] > 0).count();
            let pipeline = self.pipeline.max(1);
            let Some(t) = self.waiting[stream].front_mut() else { continue };
            if in_flight > 0 && (!t.header_acked || in_flight >= pipeline) {
                continue;
            }
            if t.next_fragment >= t.num_fragments {
                continue;
            }
            let cap = if stream == STREAM_FILE && background_files { 1 } else { self.max_fragments_per_packet.clamp(1, MAX_FRAGMENTS_PER_CHUNK) };
            let n = cap.min(t.num_fragments - t.next_fragment);
            sub.start[stream] = t.next_fragment;
            sub.num[stream] = n;
            t.next_fragment += n;
            sent_any = true;
        }
        if !sent_any {
            return None;
        }
        sub.state = SubState::ToSend;
        self.subs[free] = sub;
        self.out_rel_state ^= 1 << free;
        Some(free)
    }

    fn write_subchannel(&self, w: &mut BitWriter, sub: &SubChannel) {
        for stream in 0..MAX_STREAMS {
            let num = sub.num[stream];
            let t = match self.waiting[stream].front() {
                Some(t) if num > 0 => t,
                _ => {
                    w.write_bit(false);
                    continue;
                }
            };
            w.write_bit(true);
            let start = sub.start[stream];
            let single = t.file.is_none() && start == 0 && num == t.num_fragments;
            w.write_bit(!single);
            if single {
                w.write_bit(t.compressed);
                if t.compressed {
                    w.write_ubits(t.uncompressed_size, SIZE_BITS);
                }
                w.write_varint32(t.data.len() as u32);
                w.write_bytes(&t.data);
            } else {
                w.write_ubits(start, START_FRAGMENT_BITS);
                w.write_ubits(num, NUM_FRAGMENT_BITS);
                if start == 0 {
                    match &t.file {
                        Some(f) => {
                            w.write_bit(true);
                            w.write_u32(f.transfer_id);
                            w.write_cstr(&f.name);
                        }
                        None => w.write_bit(false),
                    }
                    w.write_bit(t.compressed);
                    if t.compressed {
                        w.write_ubits(t.uncompressed_size, SIZE_BITS);
                    }
                    w.write_ubits(t.data.len() as u32, SIZE_BITS);
                }
                w.write_bytes(t.chunk(start, num));
            }
        }
    }

    pub fn transmit(&mut self, unreliable: Option<&BitWriter>) -> Vec<u8> {
        self.flush_reliable_to_transfer();
        let sub_index = self.update_subchannels();
        let mut flags = FLAG_CHALLENGE;
        if self.choked > 0 {
            flags |= FLAG_CHOKED;
        }
        let mut w = BitWriter::with_capacity(1400);
        w.write_i32(self.out_seq);
        w.write_i32(self.in_seq);
        w.write_u8(0);
        w.write_u16(0);
        w.write_u16(self.in_rel_state);
        if self.choked > 0 {
            w.write_u8(self.choked);
        }
        w.write_u32(self.challenge);
        if let Some(i) = sub_index {
            flags |= FLAG_RELIABLE;
            w.write_ubits(i as u32, SUBCHANNEL_BITS);
            let sub = self.subs[i];
            self.write_subchannel(&mut w, &sub);
            self.subs[i].state = SubState::Waiting;
            self.subs[i].send_seq = self.out_seq;
        }
        if let Some(u) = unreliable {
            w.append(u);
        }
        while w.bytes_written() < MIN_PACKET_BYTES {
            w.write_ubits(0, NETMSG_TYPE_BITS);
        }
        let rem = w.bits_written() % 8;
        if rem == 1 || rem == 2 {
            w.write_ubits(0, NETMSG_TYPE_BITS);
        }
        let rem = w.bits_written() % 8;
        let pad = if rem == 0 { 0 } else { 8 - rem };
        if pad > 0 {
            w.write_ubits((1u32 << pad) - 1, pad as u32);
        }
        flags |= ((pad as u8) << 5) & 0xe0;
        let mut out = w.into_bytes();
        out[8] = flags;
        if self.checksum {
            let c = short_checksum(&out[11..]);
            out[9..11].copy_from_slice(&c.to_le_bytes());
        }
        self.send_times[(self.out_seq as usize) & 63] = (self.out_seq, Some(Instant::now()));

        self.out_frames[(self.out_seq & 63) as usize] = (self.out_seq, Instant::now(), -1.0);
        self.out_seq = self.out_seq.wrapping_add(1);
        self.choked = 0;
        self.stats.packets_out += 1;
        self.stats.bytes_out += out.len() as u64;
        self.roll_rates();
        out
    }

    fn process_acks(&mut self, remote_in_state: u16, ack: i32) {
        for i in 0..MAX_SUBCHANNELS {
            let bit = 1u16 << i;
            let sub = self.subs[i];
            if (remote_in_state ^ self.out_rel_state) & bit == 0 {
                if sub.state == SubState::Waiting {
                    for stream in 0..MAX_STREAMS {
                        if sub.num[stream] > 0 {
                            if let Some(t) = self.waiting[stream].front_mut() {
                                t.acked += sub.num[stream];
                                if sub.start[stream] == 0 {
                                    t.header_acked = true;
                                }
                            }
                        }
                    }
                    self.subs[i] = SubChannel::default();
                }
            } else if sub.send_seq <= ack {
                match sub.state {
                    SubState::Waiting => self.subs[i].state = SubState::ToSend,
                    SubState::Dirty => {
                        self.out_rel_state ^= bit;
                        self.subs[i] = SubChannel::default();
                    }
                    _ => {}
                }
            }
        }
        for stream in 0..MAX_STREAMS {
            while let Some(t) = self.waiting[stream].front() {
                if t.acked >= t.num_fragments {
                    self.waiting[stream].pop_front();
                } else {
                    break;
                }
            }
        }
    }

    fn read_subchannel(&mut self, r: &mut BitReader, stream: usize, out: &mut Vec<Received>) -> Result<(), NetError> {
        let multi = r.read_bit()?;
        if !multi {
            let compressed = r.read_bit()?;
            let uncompressed_size = if compressed { r.read_ubits(SIZE_BITS)? } else { 0 };
            let len = r.read_varint32()? as usize;
            if len > MAX_TRANSFER_SIZE || len * 8 > r.remaining() {
                return Err(NetError::Fragment("single block too large"));
            }
            let mut buf = vec![0u8; len];
            r.read_bytes_into(&mut buf)?;
            let data = finish(buf, compressed, uncompressed_size)?;
            out.push(if stream == STREAM_FILE { Received::File { info: FileInfo { transfer_id: 0, name: String::new() }, data } } else { Received::Messages(data) });
            return Ok(());
        }
        let start = r.read_ubits(START_FRAGMENT_BITS)?;
        let num = r.read_ubits(NUM_FRAGMENT_BITS)?;
        if start == 0 {
            let is_file = r.read_bit()?;
            let file = if is_file {
                let id = r.read_u32()?;
                let name = r.read_cstr(MAX_FILENAME)?;
                Some(FileInfo { transfer_id: id, name })
            } else {
                None
            };
            let compressed = r.read_bit()?;
            let uncompressed_size = if compressed { r.read_ubits(SIZE_BITS)? } else { 0 };
            let total = r.read_ubits(SIZE_BITS)? as usize;
            if total == 0 || total > MAX_TRANSFER_SIZE || (compressed && uncompressed_size as usize > MAX_TRANSFER_SIZE) {
                return Err(NetError::Fragment("bad transfer size"));
            }
            let nf = total.div_ceil(self.frag_size) as u32;
            self.incoming[stream] = Some(InTransfer {
                buf: vec![0u8; total],
                compressed,
                uncompressed_size,
                file,
                num_fragments: nf,
                received: vec![false; nf as usize],
                received_count: 0,
            });
        }
        let fs = self.frag_size;
        let t = self.incoming[stream].as_mut().ok_or(NetError::Fragment("chunk without header"))?;
        if num == 0 || start + num > t.num_fragments {
            return Err(NetError::Fragment("chunk out of range"));
        }
        let off = start as usize * fs;
        let end = ((start + num) as usize * fs).min(t.buf.len());
        if end * 8 - off * 8 > r.remaining() {
            return Err(NetError::Fragment("chunk truncated"));
        }
        r.read_bytes_into(&mut t.buf[off..end])?;
        for f in start..start + num {
            if !t.received[f as usize] {
                t.received[f as usize] = true;
                t.received_count += 1;
            }
        }
        if t.received_count == t.num_fragments {
            let t = self.incoming[stream].take().unwrap();
            let data = finish(t.buf, t.compressed, t.uncompressed_size)?;
            out.push(match t.file {
                Some(info) => Received::File { info, data },
                None => Received::Messages(data),
            });
        }
        Ok(())
    }

    pub fn process(&mut self, packet: &[u8]) -> Result<Incoming, NetError> {
        if packet.len() < 13 {
            return Err(NetError::Short);
        }
        let mut r = BitReader::new(packet);
        let seq = r.read_i32()?;
        let ack = r.read_i32()?;
        let flags = r.read_u8()?;
        if self.checksum {
            let c = r.read_u16()?;
            if short_checksum(&packet[11..]) != c {
                return Err(NetError::Checksum);
            }
        }
        let rel_state = r.read_u16()?;
        let choked = if flags & FLAG_CHOKED != 0 { r.read_u8()? } else { 0 };
        if flags & FLAG_CHALLENGE != 0 {
            if r.read_u32()? != self.challenge {
                return Err(NetError::Challenge);
            }
            self.seen_challenge = true;
        } else if self.strict_challenge && self.seen_challenge {
            return Err(NetError::Challenge);
        }
        if seq <= self.in_seq {
            return Err(NetError::Stale(seq, self.in_seq));
        }
        self.flow_ack(ack);
        let dropped = seq - (self.in_seq + choked as i32 + 1);
        if dropped > 0 {
            self.stats.dropped += dropped as u64;
        }
        if self.in_seq > 0 {
            let lost = dropped.clamp(0, 64) as f32;
            let total = lost + 1.0 + choked as f32;
            self.loss = self.loss * 0.95 + (lost / total) * 0.05;
        }
        if let (s, Some(t)) = self.send_times[(ack as usize) & 63] {
            if s == ack && ack > self.out_seq_ack {
                let rtt = t.elapsed().as_secs_f32();
                self.latency = if self.latency <= 0.0 { rtt } else { self.latency * 0.9 + rtt * 0.1 };
            }
        }
        self.process_acks(rel_state, ack);
        let mut reliable = Vec::new();
        if flags & FLAG_RELIABLE != 0 {
            let sub = r.read_ubits(SUBCHANNEL_BITS)?;
            for stream in 0..MAX_STREAMS {
                if r.read_bit()? {
                    self.read_subchannel(&mut r, stream, &mut reliable)?;
                }
            }
            self.in_rel_state ^= 1 << sub;
        }
        self.in_seq = seq;
        self.out_seq_ack = ack;
        self.last_received = Instant::now();
        self.stats.packets_in += 1;
        self.stats.bytes_in += packet.len() as u64;
        self.roll_rates();
        Ok(Incoming {
            sequence: seq,
            ack,
            choked,
            reliable,
            unreliable: packet.to_vec(),
            unreliable_start_bit: r.pos(),
            unreliable_end_bit: packet.len() * 8,
            dropped: dropped.max(0),
        })
    }
}

fn finish(buf: Vec<u8>, compressed: bool, uncompressed_size: u32) -> Result<Vec<u8>, NetError> {
    if compressed && lzss::is_compressed(&buf) {
        let max = (uncompressed_size as usize).max(1).min(MAX_TRANSFER_SIZE);
        lzss::decompress(&buf, max).map_err(|_| NetError::Decompress)
    } else {
        Ok(buf)
    }
}

pub fn read_messages(data: &[u8]) -> BitReader<'_> {
    BitReader::new(data)
}

pub fn has_message(r: &BitReader) -> bool {
    r.remaining() >= NETMSG_TYPE_BITS as usize
}

#[cfg(test)]
mod tests;
