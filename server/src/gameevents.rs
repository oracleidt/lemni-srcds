use crate::server::Server;
use bitbuf::{BitReader, BitWriter};
use proto::msg::{Bits, Msg};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct EventDesc {
    pub id: u32,
    pub name: String,
    pub keys: Vec<(String, u32)>,
}

#[derive(Default)]
pub struct EventTable {
    pub by_name: HashMap<String, EventDesc>,
}

impl EventTable {
    pub fn parse(count: u32, data: &Bits) -> Self {
        let mut t = EventTable::default();
        let mut r = BitReader::new(&data.data);
        for _ in 0..count {
            let Ok(id) = r.read_ubits(proto::msg::EVENT_ID_BITS) else { break };
            let Ok(name) = r.read_cstr(256) else { break };
            let mut keys = Vec::new();
            loop {
                let Ok(ty) = r.read_ubits(3) else { break };
                if ty == 0 {
                    break;
                }
                let Ok(k) = r.read_cstr(256) else { break };
                keys.push((k, ty));
            }
            t.by_name.insert(name.to_ascii_lowercase(), EventDesc { id, name, keys });
        }
        t
    }

    pub fn encode(&self, name: &str, fields: &[(String, String)]) -> Option<(u32, Bits)> {
        let d = self.by_name.get(&name.to_ascii_lowercase())?;
        let mut w = BitWriter::with_capacity(64);
        w.write_ubits(d.id, proto::msg::EVENT_ID_BITS);
        for (k, ty) in &d.keys {
            let v = fields.iter().find(|(fk, _)| fk.eq_ignore_ascii_case(k)).map(|(_, v)| v.as_str()).unwrap_or("");
            let num = || v.trim().parse::<f64>().unwrap_or(0.0);
            match ty {
                1 => w.write_cstr(v),
                2 => w.write_f32(num() as f32),
                3 => w.write_i32(num() as i64 as i32),
                4 => w.write_ubits((num() as i64 as i16) as u16 as u32, 16),
                5 => w.write_ubits((num() as i64 as u8) as u32, 8),
                6 => w.write_ubits(if num() != 0.0 || v.eq_ignore_ascii_case("true") { 1 } else { 0 }, 1),
                7 => {
                    let x = v.trim().parse::<u64>().unwrap_or(0);
                    w.write_ubits((x & 0xffff_ffff) as u32, 32);
                    w.write_ubits((x >> 32) as u32, 32);
                }
                _ => {}
            }
        }
        Some((d.id, Bits::from_writer(&w)))
    }
}

impl Server {
    pub fn load_event_table(&mut self) {
        let Some(fx) = &self.fixture else { return };
        for b in &fx.blocks {
            for m in b {
                if let Msg::GameEventList { count, data } = m {
                    self.events = EventTable::parse(*count, data);
                    return;
                }
            }
        }
    }

    pub fn net_event(&mut self, name: &str, kv: &[(String, String)]) {
        let Some((id, bits)) = self.events.encode(name, kv) else { return };
        let msg = Msg::GameEvent(bits);
        let word = (id / 32) as usize;
        let bit = 1u32 << (id % 32);
        for c in self.clients.iter_mut().flatten() {
            if c.signon < crate::session::SIGNON_SPAWN {
                continue;
            }
            if c.listen_events.get(word).is_some_and(|m| m & bit != 0) {
                c.queue_reliable(std::slice::from_ref(&msg));
            }
        }
    }

    pub fn pump_lua_net_events(&mut self) {
        let evs = match &self.lua {
            Some(rt) => rt.take_net_events(),
            None => return,
        };
        for (name, kv) in evs {
            self.net_event(&name, &kv);
        }
    }
}
