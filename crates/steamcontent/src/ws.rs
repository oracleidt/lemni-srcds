use anyhow::{bail, Context, Result};
use base64::Engine;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

pub struct WsClient {
    stream: rustls::StreamOwned<rustls::ClientConnection, TcpStream>,
}

fn tls_config() -> Result<Arc<rustls::ClientConfig>> {
    let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    let cfg = rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(cfg))
}

impl WsClient {
    pub fn connect(host: &str, port: u16, path: &str, timeout: Duration) -> Result<Self> {
        let addr = (host, port).to_socket_addrs()?.next().with_context(|| format!("resolving {host}"))?;
        let tcp = TcpStream::connect_timeout(&addr, timeout)?;
        tcp.set_read_timeout(Some(Duration::from_secs(30)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(30)))?;
        tcp.set_nodelay(true)?;
        let name = rustls::pki_types::ServerName::try_from(host.to_string())?;
        let conn = rustls::ClientConnection::new(tls_config()?, name)?;
        let mut stream = rustls::StreamOwned::new(conn, tcp);
        let key: [u8; 16] = rand::random();
        let key = base64::engine::general_purpose::STANDARD.encode(key);
        let req = format!(
            "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(req.as_bytes())?;
        stream.flush()?;
        let mut resp = Vec::new();
        let mut b = [0u8; 1];
        while !resp.ends_with(b"\r\n\r\n") {
            if stream.read(&mut b)? == 0 {
                bail!("websocket handshake: connection closed");
            }
            resp.push(b[0]);
            if resp.len() > 16384 {
                bail!("websocket handshake: response too large");
            }
        }
        let text = String::from_utf8_lossy(&resp);
        let status = text.lines().next().unwrap_or("");
        if !status.contains(" 101") {
            bail!("websocket handshake failed: {status}");
        }
        Ok(Self { stream })
    }

    fn write_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<()> {
        let mut f = Vec::with_capacity(payload.len() + 14);
        f.push(0x80 | opcode);
        let n = payload.len();
        if n < 126 {
            f.push(0x80 | n as u8);
        } else if n <= 0xffff {
            f.push(0x80 | 126);
            f.extend_from_slice(&(n as u16).to_be_bytes());
        } else {
            f.push(0x80 | 127);
            f.extend_from_slice(&(n as u64).to_be_bytes());
        }
        let mask: [u8; 4] = rand::random();
        f.extend_from_slice(&mask);
        f.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i & 3]));
        self.stream.write_all(&f)?;
        self.stream.flush()?;
        Ok(())
    }

    pub fn send(&mut self, payload: &[u8]) -> Result<()> {
        self.write_frame(2, payload)
    }

    pub fn recv(&mut self) -> Result<Vec<u8>> {
        let mut message = Vec::new();
        loop {
            let mut h = [0u8; 2];
            self.stream.read_exact(&mut h)?;
            let fin = h[0] & 0x80 != 0;
            let opcode = h[0] & 0x0f;
            let masked = h[1] & 0x80 != 0;
            let mut len = (h[1] & 0x7f) as u64;
            if len == 126 {
                let mut e = [0u8; 2];
                self.stream.read_exact(&mut e)?;
                len = u16::from_be_bytes(e) as u64;
            } else if len == 127 {
                let mut e = [0u8; 8];
                self.stream.read_exact(&mut e)?;
                len = u64::from_be_bytes(e);
            }
            if len > 64 * 1024 * 1024 {
                bail!("websocket frame too large ({len})");
            }
            let mut mask = [0u8; 4];
            if masked {
                self.stream.read_exact(&mut mask)?;
            }
            let mut data = vec![0u8; len as usize];
            self.stream.read_exact(&mut data)?;
            if masked {
                for (i, b) in data.iter_mut().enumerate() {
                    *b ^= mask[i & 3];
                }
            }
            match opcode {
                0x8 => bail!("websocket closed by server"),
                0x9 => {
                    self.write_frame(0xA, &data)?;
                    continue;
                }
                0xA => continue,
                _ => {}
            }
            message.extend_from_slice(&data);
            if fin {
                return Ok(message);
            }
        }
    }

    pub fn close(&mut self) {
        let _ = self.write_frame(0x8, &[0x03, 0xe8]);
    }
}
