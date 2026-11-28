use crate::cm::CmClient;
use crate::pb::{self, Writer};
use anyhow::{bail, Context, Result};
use parking_lot::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Server {
    pub host: String,
    pub https: bool,
    pub load: f32,
}

pub struct Cdn {
    servers: Vec<Server>,
    strikes: Mutex<Vec<u32>>,
    next: AtomicUsize,
    agent: ureq::Agent,
}

fn accept(kind: &str, allowed: &[u32], appid: u32) -> bool {
    (kind == "SteamCache" || kind == "CDN") && (allowed.is_empty() || allowed.contains(&appid))
}

pub fn servers_from_cm(cm: &mut CmClient, appid: u32) -> Result<Vec<Server>> {
    let mut b = Writer::new();
    b.varint(1, cm.cell_id as u64).varint(2, 20);
    let body = cm.service("ContentServerDirectory.GetServersForSteamPipe#1", &b.finish())?;
    let mut out = Vec::new();
    for (f, v) in pb::fields(&body)? {
        if f != 1 {
            continue;
        }
        let mut kind = String::new();
        let mut host = String::new();
        let mut vhost = String::new();
        let mut https = String::new();
        let mut load = 0f32;
        let mut allowed = Vec::new();
        let mut china = false;
        for (f2, v2) in pb::fields(v.bytes())? {
            match f2 {
                1 => kind = v2.str(),
                5 => load = v2.f32(),
                7 => china = v2.bool(),
                8 => host = v2.str(),
                9 => vhost = v2.str(),
                12 => https = v2.str(),
                13 => allowed.extend(pb::packed_u32(&v2)),
                _ => {}
            }
        }
        let h = if vhost.is_empty() { host } else { vhost };
        if !china && !h.is_empty() && accept(&kind, &allowed, appid) {
            out.push(Server { host: h, https: !https.is_empty() && https != "none", load });
        }
    }
    Ok(out)
}

pub fn servers_from_webapi(cell: u32, appid: u32) -> Result<Vec<Server>> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).build().into();
    let url = format!("https://api.steampowered.com/IContentServerDirectoryService/GetServersForSteamPipe/v1/?cell_id={cell}&max_servers=20");
    let text = agent.get(&url).call()?.body_mut().read_to_string()?;
    let v: serde_json::Value = serde_json::from_str(&text)?;
    let mut out = Vec::new();
    for s in v["response"]["servers"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
        let kind = s["type"].as_str().unwrap_or("");
        let allowed: Vec<u32> =
            s["allowed_app_ids"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u32).collect()).unwrap_or_default();
        let host = s["vhost"].as_str().or(s["host"].as_str()).unwrap_or("").to_string();
        let https = s["https_support"].as_str().unwrap_or("");
        if !host.is_empty() && !s["steam_china_only"].as_bool().unwrap_or(false) && accept(kind, &allowed, appid) {
            out.push(Server { host, https: !https.is_empty() && https != "none", load: s["weighted_load"].as_f64().unwrap_or(0.0) as f32 });
        }
    }
    Ok(out)
}

impl Cdn {
    pub fn new(mut servers: Vec<Server>) -> Result<Self> {
        if servers.is_empty() {
            bail!("no content servers available");
        }
        servers.sort_by(|a, b| a.load.partial_cmp(&b.load).unwrap_or(std::cmp::Ordering::Equal));
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(90)))
            .timeout_connect(Some(Duration::from_secs(10)))
            .http_status_as_error(false)
            .user_agent("Valve/Steam HTTP Client 1.0")
            .max_idle_connections(256)
            .max_idle_connections_per_host(64)
            .build()
            .into();
        let n = servers.len();
        Ok(Self { servers, strikes: Mutex::new(vec![0; n]), next: AtomicUsize::new(0), agent })
    }

    pub fn server_count(&self) -> usize {
        self.servers.len()
    }

    fn pick(&self) -> usize {
        let strikes = self.strikes.lock();
        let n = self.servers.len();
        let start = self.next.fetch_add(1, Ordering::Relaxed);
        let healthy: Vec<usize> = (0..n).filter(|&i| strikes[i] < 3).collect();
        let pool = if healthy.is_empty() { (0..n).collect::<Vec<_>>() } else { healthy };
        let top = pool.len().min(6);
        pool[start % top]
    }

    pub fn get(&self, path: &str) -> Result<Vec<u8>> {
        let mut last = None;
        for attempt in 0..8 {
            let i = self.pick();
            let s = &self.servers[i];
            let url = format!("{}://{}{}", if s.https { "https" } else { "http" }, s.host, path);
            let res = (|| -> Result<Vec<u8>> {
                let mut r = self.agent.get(&url).call()?;
                let status = r.status().as_u16();
                if status != 200 {
                    bail!("HTTP {status}");
                }
                Ok(r.body_mut().with_config().limit(256 << 20).read_to_vec()?)
            })();
            match res {
                Ok(b) => {
                    self.strikes.lock()[i] = 0;
                    return Ok(b);
                }
                Err(e) => {
                    let msg = format!("{e:#}");
                    if msg.contains("HTTP 404") && attempt >= 2 {
                        return Err(e).with_context(|| format!("GET {url}"));
                    }
                    self.strikes.lock()[i] += 1;
                    tracing::debug!("CDN {url}: {msg}");
                    last = Some(e.context(format!("GET {url}")));
                    std::thread::sleep(Duration::from_millis(200 * (attempt as u64 + 1)));
                }
            }
        }
        Err(last.unwrap())
    }
}
