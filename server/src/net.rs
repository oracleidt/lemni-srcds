use crate::query::QueryState;
use crossbeam_channel::{Receiver, Sender};
use parking_lot::RwLock;
use proto::{classify, split, PacketKind};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::{Duration, Instant};

const P2P_PREFIX: u64 = 0xfd70_3270_0000_0000;

pub fn p2p_addr(steam_id: u64) -> SocketAddr {
    let ip = std::net::Ipv6Addr::from(((P2P_PREFIX as u128) << 64) | steam_id as u128);
    SocketAddr::new(std::net::IpAddr::V6(ip), 0)
}

pub fn p2p_id(a: &SocketAddr) -> Option<u64> {
    match a {
        SocketAddr::V6(v) if a.port() == 0 => {
            let n = u128::from(*v.ip());
            ((n >> 64) as u64 == P2P_PREFIX).then_some(n as u64)
        }
        _ => None,
    }
}

pub fn display_addr(a: &SocketAddr) -> String {
    match p2p_id(a) {
        Some(id) => format!("p2p:{id}"),
        None => a.to_string(),
    }
}

fn raw_send(socket: &UdpSocket, data: &[u8], to: SocketAddr) {
    match p2p_id(&to) {
        Some(id) => crate::steam::send_p2p(id, data),
        None => {
            let _ = socket.send_to(data, to);
        }
    }
}

pub enum Inbound {
    Connectionless { from: SocketAddr, data: Vec<u8> },
    Netchan { from: SocketAddr, data: Vec<u8> },
}

#[derive(Clone)]
pub struct NetHandle {
    socket: Arc<UdpSocket>,
    out: Sender<Outbound>,
    split_rate: Arc<std::sync::atomic::AtomicU64>,
}

enum Outbound {
    One(SocketAddr, Vec<u8>),
    Split(SocketAddr, Vec<Vec<u8>>),
}

struct Dest {
    queue: std::collections::VecDeque<Vec<u8>>,
    next: Instant,
}

fn send_loop(socket: Arc<UdpSocket>, rx: Receiver<Outbound>, rate: Arc<std::sync::atomic::AtomicU64>) {
    let mut dests: HashMap<SocketAddr, Dest> = HashMap::new();
    loop {
        let job = if dests.is_empty() {
            match rx.recv() {
                Ok(j) => Some(j),
                Err(_) => return,
            }
        } else {
            match rx.recv_timeout(Duration::from_micros(250)) {
                Ok(j) => Some(j),
                Err(crossbeam_channel::RecvTimeoutError::Timeout) => None,
                Err(_) => return,
            }
        };
        let mut jobs: Vec<Outbound> = job.into_iter().collect();
        while let Ok(j) = rx.try_recv() {
            jobs.push(j);
        }
        let now = Instant::now();
        for j in jobs {
            match j {
                Outbound::One(to, data) => match dests.get_mut(&to) {
                    Some(d) => d.queue.push_back(data),
                    None => raw_send(&socket, &data, to),
                },
                Outbound::Split(to, parts) => {
                    let d = dests.entry(to).or_insert_with(|| Dest { queue: std::collections::VecDeque::new(), next: now });
                    d.queue.extend(parts);
                }
            }
        }
        let bps = rate.load(std::sync::atomic::Ordering::Relaxed).max(1000) as f64;
        let now = Instant::now();
        dests.retain(|to, d| {
            if d.next < now - Duration::from_millis(2) {
                d.next = now;
            }
            while d.next <= now {
                let Some(p) = d.queue.pop_front() else { break };
                raw_send(&socket, &p, *to);
                d.next += Duration::from_secs_f64(p.len() as f64 / bps);
            }
            !d.queue.is_empty()
        });
    }
}

impl NetHandle {
    pub fn send(&self, to: SocketAddr, data: &[u8]) {
        let _ = self.out.send(Outbound::One(to, data.to_vec()));
    }

    pub fn send_split(&self, to: SocketAddr, parts: Vec<Vec<u8>>) {
        let _ = self.out.send(Outbound::Split(to, parts));
    }

    pub fn set_split_rate(&self, bps: f32) {
        self.split_rate.store(bps.max(1000.0) as u64, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.socket.local_addr().unwrap()
    }
}

pub fn bind(addr: SocketAddr) -> std::io::Result<UdpSocket> {
    let sock = socket2::Socket::new(socket2::Domain::for_address(addr), socket2::Type::DGRAM, Some(socket2::Protocol::UDP))?;
    let _ = sock.set_recv_buffer_size(8 << 20);
    let _ = sock.set_send_buffer_size(8 << 20);
    sock.bind(&addr.into())?;
    let s: UdpSocket = sock.into();
    #[cfg(windows)]
    disable_connreset(&s);
    Ok(s)
}

#[cfg(windows)]
fn disable_connreset(s: &UdpSocket) {
    use std::os::windows::io::AsRawSocket;
    const SIO_UDP_CONNRESET: u32 = 0x9800_000C;
    let mut enable: u32 = 0;
    let mut ret: u32 = 0;
    unsafe {
        windows_sys::Win32::Networking::WinSock::WSAIoctl(
            s.as_raw_socket() as _,
            SIO_UDP_CONNRESET,
            &mut enable as *mut _ as *mut _,
            4,
            std::ptr::null_mut(),
            0,
            &mut ret,
            std::ptr::null_mut(),
            None,
        );
    }
}

pub fn spawn(socket: UdpSocket, query: Arc<RwLock<QueryState>>) -> (NetHandle, Receiver<Inbound>) {
    let socket = Arc::new(socket);
    let (tx, rx) = crossbeam_channel::bounded(65536);
    let (otx, orx) = crossbeam_channel::unbounded();
    let split_rate = Arc::new(std::sync::atomic::AtomicU64::new(1_048_576));
    let handle = NetHandle { socket: socket.clone(), out: otx, split_rate: split_rate.clone() };
    let s2 = socket.clone();
    std::thread::Builder::new()
        .name("net-send".into())
        .spawn(move || {
            crate::settings::pin_helper(0);
            send_loop(s2, orx, split_rate)
        })
        .unwrap();
    let h2 = handle.clone();
    let (tx2, q2, h3) = (tx.clone(), query.clone(), handle.clone());
    std::thread::Builder::new()
        .name("net-recv".into())
        .spawn(move || {
            crate::settings::pin_helper(0);
            recv_loop(socket, tx, query, h2)
        })
        .unwrap();
    std::thread::Builder::new()
        .name("net-p2p".into())
        .spawn(move || {
            crate::settings::pin_helper(0);
            p2p_loop(tx2, q2, h3)
        })
        .unwrap();
    (handle, rx)
}

struct RecvState {
    splits: HashMap<SocketAddr, (split::Reassembler, Instant)>,
    last_gc: Instant,
    responder: a2s::Responder,
}

impl RecvState {
    fn new() -> Self {
        RecvState { splits: HashMap::new(), last_gc: Instant::now(), responder: a2s::Responder::default() }
    }
}

fn p2p_loop(tx: Sender<Inbound>, query: Arc<RwLock<QueryState>>, out: NetHandle) {
    let mut st = RecvState::new();
    let mut buf = Vec::with_capacity(65536);
    loop {
        if !crate::steam::p2p_active() {
            std::thread::sleep(Duration::from_millis(250));
            continue;
        }
        let mut any = false;
        while let Some(id) = crate::steam::read_p2p(&mut buf) {
            any = true;
            handle_packet(&mut st, buf.clone(), p2p_addr(id), &tx, &query, &out);
        }
        if !any {
            std::thread::sleep(Duration::from_micros(500));
        }
    }
}

fn recv_loop(socket: Arc<UdpSocket>, tx: Sender<Inbound>, query: Arc<RwLock<QueryState>>, out: NetHandle) {
    let mut buf = vec![0u8; 65536];
    let mut st = RecvState::new();
    loop {
        let (n, from) = match socket.recv_from(&mut buf) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if crate::bans::ip_filtered(from.ip()) {
            continue;
        }
        handle_packet(&mut st, buf[..n].to_vec(), from, &tx, &query, &out);
    }
}

pub static INFO_SERVED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn handle_packet(st: &mut RecvState, mut data: Vec<u8>, from: SocketAddr, tx: &Sender<Inbound>, query: &Arc<RwLock<QueryState>>, out: &NetHandle) {
    let splits = &mut st.splits;
    let responder = &mut st.responder;
    {
        if st.last_gc.elapsed() > Duration::from_secs(5) {
            splits.retain(|_, (_, t)| t.elapsed() < Duration::from_secs(10));
            st.last_gc = Instant::now();
        }
        if classify(&data) == Some(PacketKind::Split) {
            if splits.len() > 4096 && !splits.contains_key(&from) {
                return;
            }
            let e = splits.entry(from).or_insert_with(|| (split::Reassembler::default(), Instant::now()));
            e.1 = Instant::now();
            match e.0.push(&data) {
                Ok(Some(full)) => data = full,
                _ => return,
            }
        }
        match classify(&data) {
            Some(PacketKind::Connectionless) => {
                if matches!(data.get(4), Some(b'T' | b'U' | b'V' | b'W')) {
                    let q = query.read();
                    if let Some(resp) = responder.handle(from.ip(), &data, &*q) {
                        if data.get(4) == Some(&b'T') && resp.get(4) == Some(&0x49) {
                            INFO_SERVED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        if resp.len() > split::MAX_ROUTABLE_PAYLOAD && p2p_id(&from).is_none() {
                            if let Ok(parts) = split::split(&resp, rand::random::<i32>() & 0x7fff_ffff, split::DEFAULT_SPLIT_SIZE) {
                                for p in parts {
                                    out.send(from, &p);
                                }
                            }
                        } else {
                            out.send(from, &resp);
                        }
                    }
                    return;
                }
                if !matches!(data.get(4), Some(&proto::connless::A2S_GETCHALLENGE | &proto::connless::C2S_CONNECT)) {
                    crate::steam::handle_incoming(&data, from);
                    return;
                }
                let _ = tx.try_send(Inbound::Connectionless { from, data });
            }
            Some(PacketKind::Compressed) | Some(PacketKind::Netchan) => {
                let _ = tx.try_send(Inbound::Netchan { from, data });
            }
            _ => {}
        }
    }
}
