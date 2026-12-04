use crate::server::Server;
use crate::session::SIGNON_FULL;
use proto::msg::{Bits, Msg};
use std::collections::HashMap;

pub const VOICE_MAX_BITS: usize = 8 * 4096;
const HEAR_TTL_TICKS: u64 = 20;

#[derive(Default)]
pub struct VoiceState {
    pub hear: HashMap<(usize, usize), (bool, bool, u64)>,
    pub last_spoke: HashMap<usize, u64>,
    pub budget: HashMap<usize, (u64, usize)>,
    pub hook: Option<mlua::Function>,
}

impl Server {
    pub fn handle_voice(&mut self, talker: usize, data: Bits) {
        if self.cvars.float("sv_voiceenable") < 0.5 || data.bits == 0 || data.bits > VOICE_MAX_BITS {
            return;
        }
        let tick = self.tick;
        let max_bytes_per_sec = (self.cvars.float("sv_voice_maxrate").max(1000.0)) as usize;
        {
            let b = self.voice.budget.entry(talker).or_insert((tick, 0));
            let window = (self.cfg.tickrate as u64).max(1);
            if tick >= b.0 + window {
                *b = (tick, 0);
            }
            b.1 += data.bits / 8;
            if b.1 > max_bytes_per_sec {
                return;
            }
        }
        let Some(tc) = self.clients[talker].as_ref() else { return };
        if tc.signon < SIGNON_FULL {
            return;
        }
        if self.cvars.int("lemni_voice_capture") > 0 {
            let path = self.cfg.game_dir.join("data").join("lemni_voice_capture.bin");
            if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) < 4 << 20 {
                use std::io::Write as _;
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                    let _ = f.write_all(&(self.tick as u32).to_le_bytes());
                    let _ = f.write_all(&(talker as u32).to_le_bytes());
                    let _ = f.write_all(&(data.bits as u32).to_le_bytes());
                    let _ = f.write_all(&data.data[..data.bits.div_ceil(8).min(data.data.len())]);
                }
            }
        }
        let loopback = tc.userinfo.get("voice_loopback").map(|v| v == "1").unwrap_or(false);
        self.voice.last_spoke.insert(talker, tick);
        if let Some(rt) = &self.lua {
            let now = rt.shared.lock().curtime;
            rt.shared.lock().ext.voice_last.insert(talker as u32 + 1, now);
        }
        let listeners: Vec<usize> = self.clients.iter().flatten().filter(|c| c.signon >= SIGNON_FULL).map(|c| c.slot).collect();
        if self.voice.hook.is_none() {
            self.voice.hook = self.lua.as_ref().and_then(|rt| {
                rt.lua
                    .load("return function(l, t) local a, b = hook.Run('PlayerCanHearPlayersVoice', Entity(l), Entity(t)) return a ~= false, b == true end")
                    .eval()
                    .ok()
            });
        }
        let hook = self.voice.hook.clone();
        let mut targets: Vec<(usize, bool)> = Vec::with_capacity(listeners.len());
        for l in listeners {
            if l == talker {
                if loopback {
                    targets.push((l, false));
                }
                continue;
            }
            let fresh = self.voice.hear.get(&(talker, l)).filter(|(_, _, t)| tick < t + HEAR_TTL_TICKS).copied();
            let (can, prox) = match fresh {
                Some((c, p, _)) => (c, p),
                None => {
                    let r = match (&hook, &self.lua) {
                        (Some(f), Some(rt)) => match f.call::<(bool, bool)>((l as u32 + 1, talker as u32 + 1)) {
                            Ok(v) => v,
                            Err(e) => {
                                rt.report_error(&e);
                                (true, false)
                            }
                        },
                        _ => (true, false),
                    };
                    self.voice.hear.insert((talker, l), (r.0, r.1, tick));
                    r
                }
            };
            if can && !self.ac_muted(l, talker) {
                targets.push((l, prox));
            }
        }
        let immediate = self.cvars.float("sv_voice_immediate") >= 0.5;
        let net = self.net.clone();
        let mut levels: Vec<u8> = Vec::new();
        let mut per_target: Vec<(usize, bool, u8)> = Vec::with_capacity(targets.len());
        let hook = gmod::native::api::VOICE_HOOK_ON.load(std::sync::atomic::Ordering::Acquire);
        let overrides = crate::napi_host::has_voice_overrides();
        for (l, prox) in targets {
            let ov = if overrides { crate::napi_host::voice_override(l, talker) } else { None };
            let lv = match ov {
                Some(v) => v,
                None if self.ac.enabled => self.ac.sent.get(&(l, talker)).copied().unwrap_or(0),
                None => 0,
            };
            if lv >= crate::voicefx::MUTED {
                continue;
            }
            if (lv > 0 || hook) && !levels.contains(&lv) {
                levels.push(lv);
            }
            per_target.push((l, prox, lv));
        }
        if !levels.is_empty() {
            if self.voicefx.is_none() {
                self.voicefx = crate::voicefx::Worker::start();
            }
            let n = data.bits.div_ceil(8).min(data.data.len());
            let muffled: Vec<(usize, bool, u8)> = per_target.iter().filter(|t| t.2 > 0 || hook).copied().collect();
            let job = crate::voicefx::Job::Voice { talker, tick, data: data.data[..n].to_vec(), levels, targets: muffled };
            if self.voicefx.as_ref().is_some_and(|w| w.submit(job)) {
                per_target.retain(|t| t.2 == 0 && !hook);
            }
        }
        for (l, prox, _) in per_target {
            if let Some(c) = self.clients[l].as_mut() {
                let m = Msg::VoiceData { client: talker as u8, proximity: prox as u8, data: data.clone() };
                if immediate {
                    let mut w = bitbuf::BitWriter::with_capacity(data.bits / 8 + 16);
                    proto::msg::encode(&m, &mut w);
                    c.transmit(&net, Some(&w));
                } else {
                    c.unreliable.push(m);
                }
            }
        }
    }

    pub fn traffic_publish(&self) {
        let mut t = crate::napi_host::TRAFFIC.lock();
        t.clear();
        t.extend(self.clients.iter().map(|c| c.as_ref().map(|c| c.traffic)));
    }

    pub fn voicefx_pump(&mut self) {
        let Some(w) = self.voicefx.as_ref() else { return };
        let done: Vec<crate::voicefx::Done> = w.rx.try_iter().collect();
        for d in done {
            for (l, prox, lv) in d.targets {
                let bytes = d.outs.iter().find(|(x, _)| *x == lv).map(|(_, b)| b).unwrap_or(&d.orig);
                if let Some(c) = self.clients[l].as_mut() {
                    if c.signon >= SIGNON_FULL {
                        c.unreliable.push(Msg::VoiceData { client: d.talker as u8, proximity: prox as u8, data: Bits { bits: bytes.len() * 8, data: bytes.clone() } });
                    }
                }
            }
        }
    }

    pub fn voice_forget(&mut self, slot: usize) {
        self.voice.hear.retain(|&(a, b), _| a != slot && b != slot);
        self.voice.last_spoke.remove(&slot);
        self.voice.budget.remove(&slot);
        if let Some(w) = self.voicefx.as_ref() {
            w.submit(crate::voicefx::Job::Forget(slot));
        }
    }

    pub fn voice_init_msg(&self) -> Msg {
        let codec = self.cvars.string("sv_voicecodec");
        let quality = self.cvars.float("sv_voicequality").clamp(0.0, 255.0) as u8;
        Msg::VoiceInit { codec, quality }
    }
}

impl Server {
    pub fn replicated_cvars(&self, stock: &[(String, String)]) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::with_capacity(stock.len() + 64);
        let mut seen = std::collections::HashSet::new();
        for (k, v) in stock {
            let val = self.cvars.get(k).map(|c| c.value).unwrap_or_else(|| v.clone());
            seen.insert(k.to_ascii_lowercase());
            out.push((k.clone(), val));
        }
        for c in self.cvars.with_flag(cvar::flags::REPLICATED) {
            if seen.insert(c.name.to_ascii_lowercase()) {
                out.push((c.name.clone(), c.value.clone()));
            }
        }
        out
    }

    pub fn broadcast_cvar_changes(&mut self) {
        let names: Vec<String> = std::mem::take(&mut *self.cvar_changes.lock());
        if names.is_empty() {
            return;
        }
        if names.iter().any(|name| name.eq_ignore_ascii_case("sv_skyname")) {
            self.register_sky_downloads();
        }
        let mut vars: Vec<(String, String)> = Vec::new();
        for n in names.iter() {
            if let Some(c) = self.cvars.get(n) {
                if c.flags & cvar::flags::NOTIFY != 0 {
                    let shown = if c.flags & cvar::flags::PROTECTED != 0 { "***PROTECTED***".to_string() } else { c.value.clone() };
                    self.log_printf(&format!("server_cvar: \"{}\" \"{}\"", c.name, shown));
                    if let Some(rt) = &self.lua {
                        use gmod::EventValue as Ev;
                        rt.fire_game_event("server_cvar", &[("cvarname", Ev::Str(c.name.clone())), ("cvarvalue", Ev::Str(shown))]);
                    }
                }
            }
        }
        for n in names {
            if let Some(c) = self.cvars.get(&n) {
                if c.flags & cvar::flags::REPLICATED != 0 && !vars.iter().any(|(k, _)| k.eq_ignore_ascii_case(&c.name)) {
                    vars.push((c.name.clone(), c.value.clone()));
                }
            }
        }
        if vars.is_empty() {
            return;
        }
        let m = Msg::SetConVar(vars);
        for c in self.clients.iter_mut().flatten() {
            if c.signon >= crate::session::SIGNON_CONNECTED {
                c.queue_reliable(std::slice::from_ref(&m));
            }
        }
    }
}
