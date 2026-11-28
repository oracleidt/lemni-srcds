use crossbeam_channel::{Receiver, Sender};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const AUTH: i32 = 3;
const AUTH_RESPONSE: i32 = 2;
const EXEC: i32 = 2;
const RESPONSE_VALUE: i32 = 0;
const HARD_MAX_PACKET: usize = 1 << 20;

pub struct RconRequest {
    pub command: String,
    pub from: SocketAddr,
    pub reply: Sender<String>,
    pub internal: bool,
}

#[derive(Default)]
struct Tracker {
    failures: HashMap<IpAddr, Vec<Instant>>,
    totals: HashMap<IpAddr, u32>,
    conns: HashMap<IpAddr, usize>,
}

struct Shared {
    cvars: cvar::Registry,
    tx: Sender<RconRequest>,
    tracker: Mutex<Tracker>,
    active: AtomicUsize,
}

enum ReadErr {
    Io,
    TooBig,
    Http,
}

fn read_packet(s: &mut TcpStream, max_body: usize) -> Result<(i32, i32, Vec<u8>), ReadErr> {
    let mut h = [0u8; 4];
    s.read_exact(&mut h).map_err(|_| ReadErr::Io)?;
    if matches!(&h, b"GET " | b"POST" | b"HEAD" | b"PUT " | b"OPTI" | b"DELE" | b"PATC" | b"CONN" | b"TRAC") || (h[0] == 0x16 && h[1] == 0x03 && h[2] <= 0x04) {
        return Err(ReadErr::Http);
    }
    let size = i32::from_le_bytes(h);
    if size < 10 {
        return Err(ReadErr::Io);
    }
    let size = size as usize;
    if size > HARD_MAX_PACKET || size - 10 > max_body {
        return Err(ReadErr::TooBig);
    }
    let mut b = vec![0u8; size];
    s.read_exact(&mut b).map_err(|_| ReadErr::Io)?;
    let id = i32::from_le_bytes(b[0..4].try_into().unwrap());
    let ty = i32::from_le_bytes(b[4..8].try_into().unwrap());
    let body = &b[8..];
    let end = body.iter().position(|&c| c == 0).unwrap_or(body.len());
    Ok((id, ty, body[..end].to_vec()))
}

fn write_packet(s: &mut TcpStream, id: i32, ty: i32, body: &[u8]) -> std::io::Result<()> {
    let mut v = Vec::with_capacity(body.len() + 14);
    v.extend_from_slice(&((body.len() + 10) as i32).to_le_bytes());
    v.extend_from_slice(&id.to_le_bytes());
    v.extend_from_slice(&ty.to_le_bytes());
    v.extend_from_slice(body);
    v.extend_from_slice(&[0, 0]);
    s.write_all(&v)
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    use sha2::{Digest, Sha256};
    let ha = Sha256::digest(a);
    let hb = Sha256::digest(b);
    let mut d = 0u8;
    for i in 0..ha.len() {
        d |= ha[i] ^ hb[i];
    }
    d == 0 && a.len() == b.len()
}

pub fn spawn(addr: SocketAddr, cvars: cvar::Registry) -> std::io::Result<Receiver<RconRequest>> {
    let listener = TcpListener::bind(addr)?;
    let (tx, rx) = crossbeam_channel::unbounded::<RconRequest>();
    let sh = Arc::new(Shared { cvars, tx, tracker: Mutex::new(Tracker::default()), active: AtomicUsize::new(0) });
    std::thread::Builder::new().name("rcon".into()).spawn(move || {
        for stream in listener.incoming().flatten() {
            let Ok(peer) = stream.peer_addr() else { continue };
            if crate::bans::ip_filtered(peer.ip()) {
                drop(stream);
                continue;
            }
            let max_total = sh.cvars.int("sv_rcon_maxconnections").max(1) as usize;
            let max_ip = sh.cvars.int("sv_rcon_maxconnections_perip").max(1) as usize;
            {
                let mut t = sh.tracker.lock();
                let n = t.conns.entry(peer.ip()).or_insert(0);
                if (*n >= max_ip || sh.active.load(Ordering::Relaxed) >= max_total) && !whitelisted(&sh, peer.ip()) {
                    drop(t);
                    drop(stream);
                    continue;
                }
                *n += 1;
            }
            sh.active.fetch_add(1, Ordering::Relaxed);
            let sh2 = sh.clone();
            let spawned = std::thread::Builder::new().name("rcon-conn".into()).spawn(move || {
                handle(stream, peer, &sh2);
                sh2.active.fetch_sub(1, Ordering::Relaxed);
                let mut t = sh2.tracker.lock();
                if let Some(n) = t.conns.get_mut(&peer.ip()) {
                    *n = n.saturating_sub(1);
                    if *n == 0 {
                        t.conns.remove(&peer.ip());
                    }
                }
            });
            if spawned.is_err() {
                sh.active.fetch_sub(1, Ordering::Relaxed);
                let mut t = sh.tracker.lock();
                if let Some(n) = t.conns.get_mut(&peer.ip()) {
                    *n = n.saturating_sub(1);
                }
            }
        }
    })?;
    Ok(rx)
}

fn whitelisted(sh: &Shared, ip: IpAddr) -> bool {
    let w = sh.cvars.string("sv_rcon_whitelist_address");
    !w.is_empty() && w != "0" && w.split([',', ' ']).filter(|x| !x.is_empty()).any(|x| x.parse::<IpAddr>().ok() == Some(ip))
}

fn ban(sh: &Shared, ip: IpAddr, why: &str) {
    if whitelisted(sh, ip) {
        return;
    }
    let minutes = sh.cvars.float("sv_rcon_banpenalty").max(0.0);
    tracing::warn!("Banning {ip} for rcon hacking attempts ({why})");
    let (rtx, _rrx) = crossbeam_channel::bounded::<String>(1);
    let _ = sh.tx.send(RconRequest { command: format!("addip {} {ip}", cvar::format_float(minutes)), from: SocketAddr::new(ip, 0), reply: rtx, internal: true });
    sh.tracker.lock().failures.remove(&ip);
}

fn register_failure(sh: &Shared, ip: IpAddr) -> (bool, u32) {
    let min_fail = sh.cvars.int("sv_rcon_minfailures").max(1) as usize;
    let max_fail = sh.cvars.int("sv_rcon_maxfailures").max(1) as u32;
    let window = Duration::from_secs_f32(sh.cvars.float("sv_rcon_minfailuretime").max(1.0));
    let now = Instant::now();
    let mut t = sh.tracker.lock();
    let list = t.failures.entry(ip).or_default();
    list.retain(|x| now.duration_since(*x) <= window);
    list.push(now);
    let recent = list.len();
    let total = {
        let e = t.totals.entry(ip).or_insert(0);
        *e += 1;
        *e
    };
    (recent >= min_fail || total >= max_fail, total)
}

fn handle(mut s: TcpStream, peer: SocketAddr, sh: &Shared) {
    let auth_timeout = Duration::from_secs_f32(sh.cvars.float("sv_rcon_authtimeout").clamp(1.0, 600.0));
    let _ = s.set_read_timeout(Some(auth_timeout));
    let _ = s.set_write_timeout(Some(Duration::from_secs(30)));
    let _ = s.set_nodelay(true);
    let mut authed_with: Option<String> = None;
    let mut attempts = 0u32;
    loop {
        let max_body = if authed_with.is_some() { sh.cvars.int("sv_rcon_maxpacketsize").max(64) as usize } else { 4096 };
        let (id, ty, body) = match read_packet(&mut s, max_body) {
            Ok(p) => p,
            Err(ReadErr::Http) => {
                tracing::warn!("{} tried to get banned using the HTTP(S) request to RCON", peer.ip());
                ban(sh, peer.ip(), "http request");
                return;
            }
            Err(ReadErr::TooBig) => {
                if sh.cvars.bool("sv_rcon_maxpacketbans") {
                    ban(sh, peer.ip(), "oversized packet");
                }
                return;
            }
            Err(ReadErr::Io) => return,
        };
        if let Some(pw) = &authed_with {
            if *pw != sh.cvars.string("rcon_password") {
                authed_with = None;
                let _ = s.set_read_timeout(Some(auth_timeout));
            }
        }
        match ty {
            AUTH => {
                let pw = sh.cvars.string("rcon_password");
                let ok = !pw.is_empty() && ct_eq(&body, pw.as_bytes());
                let _ = write_packet(&mut s, id, RESPONSE_VALUE, b"");
                if ok {
                    authed_with = Some(pw);
                    let _ = s.set_read_timeout(Some(Duration::from_secs(sh.cvars.int("sv_rcon_idletimeout").max(10) as u64)));
                    let _ = write_packet(&mut s, id, AUTH_RESPONSE, b"");
                    continue;
                }
                attempts += 1;
                if !pw.is_empty() && !whitelisted(sh, peer.ip()) {
                    let (banned, total) = register_failure(sh, peer.ip());
                    if banned {
                        let _ = write_packet(&mut s, -1, AUTH_RESPONSE, b"");
                        ban(sh, peer.ip(), "too many failed authentications");
                        return;
                    }
                    let delay = (100u64 << total.min(6)).min(5000);
                    std::thread::sleep(Duration::from_millis(delay));
                }
                let _ = write_packet(&mut s, -1, AUTH_RESPONSE, b"");
                if attempts >= 3 {
                    return;
                }
            }
            EXEC if authed_with.is_some() => {
                let command = String::from_utf8_lossy(&body).into_owned();
                let (rtx, rrx) = crossbeam_channel::bounded::<String>(1);
                if sh.tx.send(RconRequest { command, from: peer, reply: rtx, internal: false }).is_err() {
                    return;
                }
                let out = rrx.recv_timeout(Duration::from_secs(30)).unwrap_or_default();
                let bytes = out.as_bytes();
                if bytes.is_empty() {
                    if write_packet(&mut s, id, RESPONSE_VALUE, b"").is_err() {
                        return;
                    }
                } else {
                    for chunk in bytes.chunks(4096) {
                        if write_packet(&mut s, id, RESPONSE_VALUE, chunk).is_err() {
                            return;
                        }
                    }
                }
            }
            RESPONSE_VALUE if authed_with.is_some() => {
                let _ = write_packet(&mut s, id, RESPONSE_VALUE, b"");
                let _ = write_packet(&mut s, id, RESPONSE_VALUE, &[0, 1, 0, 0]);
            }
            _ => {
                if authed_with.is_none() {
                    let _ = write_packet(&mut s, -1, AUTH_RESPONSE, b"");
                    return;
                }
            }
        }
    }
}
