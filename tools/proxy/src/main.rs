mod capture;
mod dump;
mod ents;
mod fixture;
mod fx;
mod tables;
mod msgs;
mod rewrite;

use anyhow::{Context, Result};
use capture::Dir;
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn usage() -> ! {
    eprintln!("proxy run <listen_addr> <upstream_addr> <capture_file>");
    eprintln!("proxy dump <capture_file> [--hex] [--limit N]");
    eprintln!("proxy msgs <capture_file> [--dump] [--sounds] [--tempents [sendtables.json]] [--fx-verbose]");
    std::process::exit(2)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("run") if args.len() >= 5 => run(&args[2], &args[3], &args[4], args.iter().any(|a| a == "--bad-crc")),
        Some("dump") if args.len() >= 3 => dump::dump(&args[2], &args[3..]),
        Some("msgs") if args.len() >= 3 => msgs::run(&args[2], &args[3..]),
        Some("fixture") if args.len() >= 4 => fixture::run(&args[2], &args[3]),
        _ => usage(),
    }
}

struct Session {
    upstream: Arc<UdpSocket>,
}

fn run(listen: &str, upstream: &str, path: &str, bad_crc: bool) -> Result<()> {
    let listen_sock = Arc::new(UdpSocket::bind(listen).context("bind listen")?);
    let upstream_addr: SocketAddr = upstream.parse().context("upstream addr")?;
    let file = std::fs::File::create(path).context("create capture")?;
    let writer = Arc::new(Mutex::new(capture::Writer::new(std::io::BufWriter::new(file))?));
    let start = Instant::now();
    let mut sessions: HashMap<SocketAddr, Session> = HashMap::new();
    let mut buf = vec![0u8; 65536];
    eprintln!("proxy {listen} -> {upstream}, capturing to {path}");
    loop {
        let (n, from) = match listen_sock.recv_from(&mut buf) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if bad_crc && rewrite::corrupt_send_table_crc(&mut buf[..n]) {
            eprintln!("rewrote clc_ClientInfo send table crc");
        }
        let data = &buf[..n];
        writer.lock().unwrap().write(start.elapsed().as_micros() as u64, Dir::ClientToServer, data)?;
        let sess = sessions.entry(from).or_insert_with(|| {
            let up = Arc::new(UdpSocket::bind("0.0.0.0:0").expect("bind upstream"));
            up.connect(upstream_addr).expect("connect upstream");
            let up2 = up.clone();
            let ls = listen_sock.clone();
            let w = writer.clone();
            std::thread::spawn(move || {
                let mut b = vec![0u8; 65536];
                up2.set_read_timeout(Some(Duration::from_secs(600))).ok();
                while let Ok(n) = up2.recv(&mut b) {
                    let d = &b[..n];
                    if w.lock().unwrap().write(start.elapsed().as_micros() as u64, Dir::ServerToClient, d).is_err() {
                        break;
                    }
                    if ls.send_to(d, from).is_err() {
                        break;
                    }
                }
            });
            eprintln!("new session {from}");
            Session { upstream: up }
        });
        let _ = sess.upstream.send(data);
    }
}
