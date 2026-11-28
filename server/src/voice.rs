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
            if can {
                targets.push((l, prox));
            }
        }
        let immediate = self.cvars.float("sv_voice_immediate") >= 0.5;
        let net = self.net.clone();
        for (l, prox) in targets {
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

    pub fn voice_forget(&mut self, slot: usize) {
        self.voice.hear.retain(|&(a, b), _| a != slot && b != slot);
        self.voice.last_spoke.remove(&slot);
        self.voice.budget.remove(&slot);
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
