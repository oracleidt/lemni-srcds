use crate::game::TABLE_NETWORKSTRING;
use crate::server::Server;
use std::collections::HashMap;

#[derive(Default)]
pub struct RateState {
    win: u64,
    msgs: u32,
    bytes: u64,
    per: HashMap<u32, u32>,
    warned: u64,
    dropped: u32,
}

#[derive(Default)]
pub struct NetGuard {
    pub players: HashMap<usize, RateState>,
    ov_src: String,
    ov: Vec<(String, u32)>,
}

impl Server {
    pub fn net_rate_ok(&mut self, slot: usize, data: &[u8], bits: usize) -> bool {
        let lim_msgs = self.cvars.int("net_ratelimit").max(0) as u32;
        let lim_bytes = self.cvars.int("net_ratelimit_bytes").max(0) as u64;
        let ov_src = self.cvars.string("net_ratelimit_overrides");
        if lim_msgs == 0 && lim_bytes == 0 && ov_src.trim().is_empty() {
            return true;
        }
        if self.netguard.ov_src != ov_src {
            self.netguard.ov = ov_src
                .split([',', ';', ' '])
                .filter_map(|p| {
                    let (n, l) = p.trim().rsplit_once(':')?;
                    Some((n.trim().to_ascii_lowercase(), l.trim().parse::<u32>().ok()?))
                })
                .filter(|(n, _)| !n.is_empty())
                .collect();
            self.netguard.ov_src = ov_src;
        }
        let id = if data.len() >= 3 { data[1] as u32 | (data[2] as u32) << 8 } else { 0 };
        let name = if self.netguard.ov.is_empty() {
            None
        } else {
            let g = self.game.lock();
            g.tables.tables.get(TABLE_NETWORKSTRING).and_then(|t| t.get(id as usize)).map(|e| e.string.to_ascii_lowercase())
        };
        let per_limit = name.as_ref().and_then(|n| self.netguard.ov.iter().find(|(o, _)| o == n).map(|(_, l)| *l));
        let tick = self.tick;
        let window = (self.cfg.tickrate as u64).max(1);
        let st = self.netguard.players.entry(slot).or_default();
        if tick >= st.win + window {
            st.win = tick;
            st.msgs = 0;
            st.bytes = 0;
            st.per.clear();
        }
        st.msgs += 1;
        st.bytes += bits.div_ceil(8) as u64;
        let pc = st.per.entry(id).or_insert(0);
        *pc += 1;
        let pc = *pc;
        let over = match per_limit {
            Some(l) => pc > l,
            None => (lim_msgs > 0 && st.msgs > lim_msgs) || (lim_bytes > 0 && st.bytes > lim_bytes),
        };
        if !over {
            return true;
        }
        st.dropped += 1;
        if tick < st.warned + window * 5 && st.warned != 0 {
            return false;
        }
        st.warned = tick;
        let dropped = std::mem::take(&mut st.dropped);
        let (msgs, bytes) = (st.msgs, st.bytes);
        let who = self.slot_info(slot).map(|(n, _, sid, bot, _)| format!("{} ({})", n, if bot { "BOT".to_string() } else { steam::render_steam2(sid) })).unwrap_or_else(|| format!("slot {slot}"));
        let label = name.unwrap_or_else(|| {
            let g = self.game.lock();
            g.tables.tables.get(TABLE_NETWORKSTRING).and_then(|t| t.get(id as usize)).map(|e| e.string.clone()).unwrap_or_else(|| format!("#{id}"))
        });
        crate::conln!("{}", gmod::colored((255, 200, 80), &format!("[net_ratelimit] {who} exceeded the net message limit ({msgs} messages, {bytes} bytes this second, last \"{label}\"): {dropped} message(s) dropped")));
        false
    }

    pub fn net_rate_forget(&mut self, slot: usize) {
        self.netguard.players.remove(&slot);
    }
}
