use crate::pb::{self, Writer};
use crate::ws::WsClient;
use anyhow::{bail, Context, Result};
use std::io::Read;
use std::time::{Duration, Instant};

pub const EMSG_MULTI: u32 = 1;
pub const EMSG_SERVICE_METHOD_RESPONSE: u32 = 147;
pub const EMSG_SERVICE_METHOD_CALL: u32 = 151;
pub const EMSG_HEARTBEAT: u32 = 703;
pub const EMSG_LOGON_RESPONSE: u32 = 751;
pub const EMSG_LOGGED_OFF: u32 = 757;
pub const EMSG_DEPOT_KEY: u32 = 5438;
pub const EMSG_DEPOT_KEY_RESPONSE: u32 = 5439;
pub const EMSG_LOGON: u32 = 5514;
pub const EMSG_PICS_PRODUCT_INFO: u32 = 8903;
pub const EMSG_PICS_PRODUCT_INFO_RESPONSE: u32 = 8904;
pub const EMSG_PICS_ACCESS_TOKEN: u32 = 8905;
pub const EMSG_PICS_ACCESS_TOKEN_RESPONSE: u32 = 8906;

const PROTO_MASK: u32 = 0x8000_0000;
const PROTOCOL_VERSION: u32 = 65580;
const ANON_STEAMID: u64 = 0x01A0_0000_0000_0000;
const NO_JOB: u64 = u64::MAX;

#[derive(Debug, Clone, Default)]
pub struct Header {
    pub steamid: u64,
    pub session_id: i32,
    pub jobid_source: u64,
    pub jobid_target: u64,
    pub target_job_name: String,
    pub eresult: i32,
    pub error_message: String,
}

impl Header {
    fn parse(b: &[u8]) -> Result<Self> {
        let mut h = Header { jobid_source: NO_JOB, jobid_target: NO_JOB, eresult: 2, ..Default::default() };
        for (f, v) in pb::fields(b)? {
            match f {
                1 => h.steamid = v.u64(),
                2 => h.session_id = v.i32(),
                10 => h.jobid_source = v.u64(),
                11 => h.jobid_target = v.u64(),
                12 => h.target_job_name = v.str(),
                13 => h.eresult = v.i32(),
                14 => h.error_message = v.str(),
                _ => {}
            }
        }
        Ok(h)
    }
}

#[derive(Debug, Clone)]
pub struct Msg {
    pub emsg: u32,
    pub header: Header,
    pub body: Vec<u8>,
}

pub struct CmClient {
    ws: WsClient,
    steamid: u64,
    session_id: i32,
    next_job: u64,
    heartbeat: Duration,
    last_send: Instant,
    pub cell_id: u32,
    pub endpoint: String,
}

fn cm_list() -> Result<Vec<String>> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).build().into();
    let text = agent
        .get("https://api.steampowered.com/ISteamDirectory/GetCMListForConnect/v1/?cellid=0&cmtype=websockets")
        .call()?
        .body_mut()
        .read_to_string()?;
    let v: serde_json::Value = serde_json::from_str(&text)?;
    let mut out = Vec::new();
    for s in v["response"]["serverlist"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
        if s["type"].as_str() == Some("websockets") {
            if let Some(ep) = s["endpoint"].as_str() {
                out.push(ep.to_string());
            }
        }
    }
    if out.is_empty() {
        bail!("CM directory returned no websocket servers");
    }
    Ok(out)
}

fn parse_packet(data: &[u8], out: &mut Vec<Msg>) -> Result<()> {
    if data.len() < 8 {
        bail!("short CM packet");
    }
    let raw = u32::from_le_bytes(data[0..4].try_into().unwrap());
    if raw & PROTO_MASK == 0 {
        return Ok(());
    }
    let emsg = raw & !PROTO_MASK;
    let hlen = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    if data.len() < 8 + hlen {
        bail!("truncated CM header");
    }
    let header = Header::parse(&data[8..8 + hlen])?;
    let body = &data[8 + hlen..];
    if emsg == EMSG_MULTI {
        let mut size_unzipped = 0u32;
        let mut payload: &[u8] = &[];
        for (f, v) in pb::fields(body)? {
            match f {
                1 => size_unzipped = v.u32(),
                2 => payload = v.bytes(),
                _ => {}
            }
        }
        let inflated;
        let mut p: &[u8] = if size_unzipped > 0 {
            let mut d = Vec::with_capacity(size_unzipped as usize);
            flate2::read::GzDecoder::new(payload).read_to_end(&mut d)?;
            inflated = d;
            &inflated
        } else {
            payload
        };
        while p.len() >= 4 {
            let n = u32::from_le_bytes(p[0..4].try_into().unwrap()) as usize;
            if p.len() < 4 + n {
                bail!("truncated multi sub-message");
            }
            parse_packet(&p[4..4 + n], out)?;
            p = &p[4 + n..];
        }
        return Ok(());
    }
    out.push(Msg { emsg, header, body: body.to_vec() });
    Ok(())
}

impl CmClient {
    pub fn connect() -> Result<Self> {
        let list = cm_list().context("fetching CM list")?;
        let mut last_err = None;
        for batch in list.chunks(5).take(3) {
            let (tx, rx) = crossbeam_channel::unbounded();
            for ep in batch {
                let ep = ep.clone();
                let tx = tx.clone();
                std::thread::spawn(move || {
                    let (host, port) = match ep.rsplit_once(':') {
                        Some((h, p)) => (h.to_string(), p.parse().unwrap_or(443)),
                        None => (ep.clone(), 443),
                    };
                    let _ = tx.send((ep, WsClient::connect(&host, port, "/cmsocket/", Duration::from_secs(8))));
                });
            }
            drop(tx);
            while let Ok((ep, res)) = rx.recv() {
                match res {
                    Ok(ws) => {
                        return Ok(Self {
                            ws,
                            steamid: ANON_STEAMID,
                            session_id: 0,
                            next_job: 1,
                            heartbeat: Duration::from_secs(9),
                            last_send: Instant::now(),
                            cell_id: 0,
                            endpoint: ep,
                        })
                    }
                    Err(e) => {
                        tracing::debug!("CM {ep} failed: {e:#}");
                        last_err = Some(e);
                    }
                }
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("no CM reachable")))
    }

    fn send_raw(&mut self, emsg: u32, jobid_source: u64, job_name: Option<&str>, body: &[u8]) -> Result<()> {
        let mut h = Writer::new();
        h.fixed64(1, self.steamid).int32(2, self.session_id);
        if jobid_source != NO_JOB {
            h.fixed64(10, jobid_source);
        }
        if let Some(n) = job_name {
            h.string(12, n);
        }
        let hb = h.finish();
        let mut pkt = Vec::with_capacity(8 + hb.len() + body.len());
        pkt.extend_from_slice(&(emsg | PROTO_MASK).to_le_bytes());
        pkt.extend_from_slice(&(hb.len() as u32).to_le_bytes());
        pkt.extend_from_slice(&hb);
        pkt.extend_from_slice(body);
        self.ws.send(&pkt)?;
        self.last_send = Instant::now();
        Ok(())
    }

    fn maybe_heartbeat(&mut self) -> Result<()> {
        if self.session_id != 0 && self.last_send.elapsed() >= self.heartbeat {
            self.send_raw(EMSG_HEARTBEAT, NO_JOB, None, &[])?;
        }
        Ok(())
    }

    fn recv(&mut self) -> Result<Vec<Msg>> {
        let data = self.ws.recv()?;
        let mut out = Vec::new();
        parse_packet(&data, &mut out)?;
        for m in &out {
            if m.emsg == EMSG_LOGGED_OFF {
                let r = pb::fields(&m.body)?.into_iter().find(|(f, _)| *f == 1).map(|(_, v)| v.i32()).unwrap_or(0);
                bail!("logged off by Steam (eresult {r})");
            }
        }
        Ok(out)
    }

    pub fn logon_anonymous(&mut self) -> Result<()> {
        let mut b = Writer::new();
        b.varint(1, PROTOCOL_VERSION as u64)
            .varint(3, 0)
            .string(6, "english")
            .int32(7, 20)
            .bool(8, false);
        let body = b.finish();
        self.send_raw(EMSG_LOGON, NO_JOB, None, &body)?;
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            for m in self.recv()? {
                if m.emsg == EMSG_LOGON_RESPONSE {
                    let mut eresult = 2;
                    let mut hb = 9;
                    for (f, v) in pb::fields(&m.body)? {
                        match f {
                            1 => eresult = v.i32(),
                            3 => hb = v.i32(),
                            7 => self.cell_id = v.u32(),
                            _ => {}
                        }
                    }
                    if eresult != 1 {
                        bail!("anonymous logon failed: eresult {eresult}");
                    }
                    self.steamid = m.header.steamid;
                    self.session_id = m.header.session_id;
                    self.heartbeat = Duration::from_secs(hb.clamp(5, 60) as u64);
                    return Ok(());
                }
            }
        }
        bail!("timed out waiting for logon response")
    }

    pub fn call(&mut self, emsg: u32, job_name: Option<&str>, body: &[u8]) -> Result<Vec<Msg>> {
        self.maybe_heartbeat()?;
        let job = self.next_job;
        self.next_job += 1;
        self.send_raw(emsg, job, job_name, body)?;
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut got = Vec::new();
        while Instant::now() < deadline {
            for m in self.recv()? {
                if m.header.jobid_target != job {
                    continue;
                }
                let pending = m.emsg == EMSG_PICS_PRODUCT_INFO_RESPONSE
                    && pb::fields(&m.body)?.iter().any(|(f, v)| *f == 6 && v.bool());
                got.push(m);
                if !pending {
                    return Ok(got);
                }
            }
        }
        bail!("timed out waiting for job {job} (emsg {emsg})")
    }

    pub fn service(&mut self, method: &str, body: &[u8]) -> Result<Vec<u8>> {
        let mut r = self.call(EMSG_SERVICE_METHOD_CALL, Some(method), body)?;
        let m = r.pop().context("empty service response")?;
        if m.header.eresult != 1 {
            bail!("{method} failed: eresult {} {}", m.header.eresult, m.header.error_message);
        }
        Ok(m.body)
    }

    pub fn app_access_token(&mut self, appid: u32) -> Result<u64> {
        let mut b = Writer::new();
        b.varint(2, appid as u64);
        let r = self.call(EMSG_PICS_ACCESS_TOKEN, None, &b.finish())?;
        for m in r {
            for (f, v) in pb::fields(&m.body)? {
                if f == 3 {
                    let mut id = 0;
                    let mut tok = 0;
                    for (f2, v2) in pb::fields(v.bytes())? {
                        match f2 {
                            1 => id = v2.u32(),
                            2 => tok = v2.u64(),
                            _ => {}
                        }
                    }
                    if id == appid {
                        return Ok(tok);
                    }
                }
            }
        }
        Ok(0)
    }

    pub fn app_info(&mut self, appid: u32) -> Result<crate::kv::Kv> {
        let token = self.app_access_token(appid).unwrap_or(0);
        let mut app = Writer::new();
        app.varint(1, appid as u64);
        if token != 0 {
            app.varint(2, token);
        }
        let mut b = Writer::new();
        b.message(2, &app).bool(7, true);
        let resp = self.call(EMSG_PICS_PRODUCT_INFO, None, &b.finish())?;
        let mut http_host = String::new();
        for m in &resp {
            for (f, v) in pb::fields(&m.body)? {
                match f {
                    8 => http_host = v.str(),
                    1 => {
                        let mut id = 0;
                        let mut buffer: &[u8] = &[];
                        let mut sha: &[u8] = &[];
                        for (f2, v2) in pb::fields(v.bytes())? {
                            match f2 {
                                1 => id = v2.u32(),
                                4 => sha = v2.bytes(),
                                5 => buffer = v2.bytes(),
                                _ => {}
                            }
                        }
                        if id != appid {
                            continue;
                        }
                        if !buffer.is_empty() {
                            return Ok(crate::kv::parse(buffer));
                        }
                        if !http_host.is_empty() && !sha.is_empty() {
                            let url = format!("https://{http_host}/appinfo/{appid}/sha/{}.txt.gz", hex(sha));
                            let agent: ureq::Agent =
                                ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(30))).build().into();
                            let raw = agent.get(&url).call()?.body_mut().with_config().limit(64 << 20).read_to_vec()?;
                            let mut text = Vec::new();
                            if flate2::read::GzDecoder::new(&raw[..]).read_to_end(&mut text).is_err() {
                                text = raw;
                            }
                            return Ok(crate::kv::parse(&text));
                        }
                    }
                    _ => {}
                }
            }
        }
        bail!("no PICS app info returned for {appid}")
    }

    pub fn depot_key(&mut self, depot: u32, appid: u32) -> Result<[u8; 32]> {
        let mut b = Writer::new();
        b.varint(1, depot as u64).varint(2, appid as u64);
        let r = self.call(EMSG_DEPOT_KEY, None, &b.finish())?;
        let m = r.into_iter().find(|m| m.emsg == EMSG_DEPOT_KEY_RESPONSE).context("no depot key response")?;
        let mut eresult = 2;
        let mut key = Vec::new();
        for (f, v) in pb::fields(&m.body)? {
            match f {
                1 => eresult = v.i32(),
                3 => key = v.bytes().to_vec(),
                _ => {}
            }
        }
        if eresult != 1 || key.len() != 32 {
            bail!("depot {depot} key denied (eresult {eresult})");
        }
        Ok(key.try_into().unwrap())
    }

    pub fn manifest_request_code(&mut self, appid: u32, depot: u32, manifest: u64, branch: &str) -> Result<u64> {
        let mut b = Writer::new();
        b.varint(1, appid as u64).varint(2, depot as u64).varint(3, manifest).string(4, branch);
        let body = self.service("ContentServerDirectory.GetManifestRequestCode#1", &b.finish())?;
        for (f, v) in pb::fields(&body)? {
            if f == 1 {
                return Ok(v.u64());
            }
        }
        Ok(0)
    }

    pub fn disconnect(mut self) {
        self.ws.close();
    }
}

pub fn hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}
