use crate::esp::{Kind, Occluder};
use crate::game::Game;
use crate::server::Server;
use crate::session::SIGNON_FULL;
use std::collections::HashMap;

const SURF_TRANS: i32 = 0x0010;

#[derive(Default)]
pub struct AcState {
    pub sent: HashMap<(usize, usize), u8>,
    pub indoor: HashMap<usize, bool>,
    pub next_tick: u64,
    pub enabled: bool,
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add_scaled(a: [f32; 3], d: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] + d[0] * s, a[1] + d[1] * s, a[2] + d[2] * s]
}

fn len(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

impl Game {
    pub fn ac_indoors(&self, eye: [f32; 3]) -> bool {
        let Some(cm) = self.collision.as_ref() else { return false };
        let dirs: [[f32; 3]; 5] = [[0.0, 0.0, 1.0], [0.6, 0.0, 0.8], [-0.6, 0.0, 0.8], [0.0, 0.6, 0.8], [0.0, -0.6, 0.8]];
        let mut open = 0;
        for d in dirs {
            let b = add_scaled(eye, d, 16384.0);
            let r = cm.trace(eye, b, [0.0; 3], [0.0; 3], bsp::CONTENTS_SOLID);
            if r.startsolid {
                continue;
            }
            if r.fraction >= 1.0 || cm.surface(r.texinfo).is_some_and(|(f, _)| f & crate::trace::SURF_SKY != 0) {
                open += 1;
            }
        }
        open == 0
    }

    pub fn ac_ray_loss(&self, occ: &[Occluder], a: [f32; 3], b: [f32; 3]) -> f32 {
        let mut loss = 0.0f32;
        let total = len(sub(b, a)).max(1e-3);
        let dir = { let d = sub(b, a); [d[0] / total, d[1] / total, d[2] / total] };
        if let Some(cm) = self.collision.as_ref() {
            let mut s = a;
            let mut travelled = 0.0f32;
            for _ in 0..8 {
                let r = cm.trace(s, b, [0.0; 3], [0.0; 3], bsp::CONTENTS_SOLID | bsp::CONTENTS_WINDOW);
                if r.fraction >= 1.0 && !r.startsolid {
                    break;
                }
                let seg = len(sub(b, s)) * r.fraction;
                let hit = add_scaled(s, dir, seg);
                let glass = r.contents & bsp::CONTENTS_WINDOW != 0 || cm.surface(r.texinfo).is_some_and(|(f, _)| f & SURF_TRANS != 0);
                let mut t = 1.0f32;
                while t < 160.0 && cm.point_contents(add_scaled(hit, dir, t)) & (bsp::CONTENTS_SOLID | bsp::CONTENTS_WINDOW) != 0 {
                    t += 4.0;
                }
                loss += if glass { 4.0 + t * 0.05 } else { (9.0 + t * 0.2).min(32.0) };
                travelled += seg + t + 1.0;
                if travelled >= total || loss >= 60.0 {
                    break;
                }
                s = add_scaled(a, dir, travelled);
            }
        }
        if loss < 60.0 {
            if let Some(d) = self.dispcol.as_ref() {
                if d.trace_max(a, b, [0.0; 3], [0.0; 3], 1.0).is_some() {
                    loss += 24.0;
                }
            }
        }
        if loss < 60.0 {
            for o in occ {
                if crate::trace::ray_box(a, b, o.lo, o.hi).is_none() {
                    continue;
                }
                match &o.kind {
                    Kind::Body(body) => {
                        if self.phys.as_ref().and_then(|p| p.world.sweep_box_body(*body, a, b, [0.0; 3], [0.0; 3])).is_some_and(|(f, _, ss)| !ss && f < 0.999) {
                            loss += 5.0;
                        }
                    }
                    Kind::Brush(n, org, ang) => {
                        if self.collision.as_ref().is_some_and(|cm| {
                            let r = movement::trace_rotated_brush(cm, *n, *org, *ang, a, b, [0.0; 3], [0.0; 3], bsp::CONTENTS_SOLID);
                            r.fraction < 0.999 && !r.startsolid
                        }) {
                            loss += 12.0;
                        }
                    }
                }
                if loss >= 60.0 {
                    break;
                }
            }
        }
        loss
    }

    pub fn ac_pair_loss(&self, occ: &[Occluder], talker: [f32; 3], listener: [f32; 3]) -> f32 {
        let d = sub(listener, talker);
        let flat = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let side = [-d[1] / flat * 20.0, d[0] / flat * 20.0, 0.0];
        let rays = [
            (talker, listener),
            (add_scaled(talker, side, 1.0), add_scaled(listener, side, 1.0)),
            (add_scaled(talker, side, -1.0), add_scaled(listener, side, -1.0)),
            ([talker[0], talker[1], talker[2] + 24.0], [listener[0], listener[1], listener[2] + 24.0]),
        ];
        let mut best = f32::MAX;
        for (i, (a, b)) in rays.iter().enumerate() {
            let l = self.ac_ray_loss(occ, *a, *b) + if i == 0 { 0.0 } else { 3.0 };
            if l < best {
                best = l;
            }
            if best <= 0.0 {
                break;
            }
        }
        best
    }
}

impl Server {
    pub fn acoustics_tick(&mut self) {
        let on = self.cvars.int("lemni_acoustics") > 0;
        if !on {
            if self.ac.enabled {
                self.ac.enabled = false;
                let pairs: Vec<((usize, usize), u8)> = self.ac.sent.drain().filter(|(_, v)| *v != 0).collect();
                self.ac.indoor.clear();
                let mut per: HashMap<usize, Vec<(usize, u8)>> = HashMap::new();
                for ((l, t), _) in pairs {
                    per.entry(l).or_default().push((t, 0));
                }
                self.ac_send(per, &HashMap::new());
            }
            return;
        }
        if !self.ac.enabled {
            self.ac.enabled = true;
        }
        let rate = ((self.cfg.tickrate as u64) / 5).max(1);
        if self.tick < self.ac.next_tick {
            return;
        }
        self.ac.next_tick = self.tick + rate;
        let range = self.cvars.float("lemni_acoustics_range").max(100.0);
        let window = (self.cfg.tickrate as u64).max(1);
        let tick = self.tick;
        let talkers: Vec<usize> = self.voice.last_spoke.iter().filter(|(_, t)| tick < **t + window).map(|(s, _)| *s).collect();
        let listeners: Vec<usize> = self.clients.iter().flatten().filter(|c| c.signon >= SIGNON_FULL).map(|c| c.slot).collect();
        let np = self.game.lock().players.len();
        let mut indoor_now: HashMap<usize, bool> = HashMap::new();
        let mut results: Vec<((usize, usize), u8)> = Vec::new();
        {
            let mut g = self.game.lock();
            let mut need: Vec<usize> = talkers.clone();
            need.extend(listeners.iter().copied());
            need.sort_unstable();
            need.dedup();
            let eyes: HashMap<usize, [f32; 3]> = need.iter().map(|&s| (s, g.viewer_eye(s + 1))).collect();
            for &s in &need {
                indoor_now.insert(s, g.ac_indoors(eyes[&s]));
            }
            if !talkers.is_empty() {
                let occ = g.esp_occluders(np);
                for &t in &talkers {
                    for &l in &listeners {
                        if l == t {
                            continue;
                        }
                        let (a, b) = (eyes[&t], eyes[&l]);
                        if len(sub(a, b)) > range {
                            continue;
                        }
                        let mut loss = g.ac_pair_loss(&occ, a, b);
                        if loss > 0.0 && indoor_now.get(&t) != indoor_now.get(&l) {
                            loss += 6.0;
                        }
                        results.push(((l, t), crate::voicefx::level_for_loss(loss)));
                    }
                }
            }
        }
        let mut per: HashMap<usize, Vec<(usize, u8)>> = HashMap::new();
        for ((l, t), v) in results {
            if self.ac.sent.get(&(l, t)) != Some(&v) {
                self.ac.sent.insert((l, t), v);
                per.entry(l).or_default().push((t, v));
            }
        }
        let mut indoor_changes: HashMap<usize, bool> = HashMap::new();
        for (s, v) in indoor_now {
            if self.ac.indoor.get(&s) != Some(&v) {
                self.ac.indoor.insert(s, v);
                indoor_changes.insert(s, v);
            }
        }
        self.ac.sent.retain(|(l, t), _| self.clients.get(*l).is_some_and(|c| c.is_some()) && self.clients.get(*t).is_some_and(|c| c.is_some()));
        if !per.is_empty() {
            *crate::napi_host::VOICE_LEVELS.lock() = Some(self.ac.sent.clone());
        }
        if !per.is_empty() || !indoor_changes.is_empty() {
            self.ac_send(per, &indoor_changes);
        }
    }

    fn ac_send(&self, per: HashMap<usize, Vec<(usize, u8)>>, indoor: &HashMap<usize, bool>) {
        let Some(rt) = &self.lua else { return };
        let lua = &rt.lua;
        let Ok(t) = lua.create_table() else { return };
        let mut i = 1;
        for (l, list) in per {
            for (talker, v) in list {
                let _ = t.raw_set(i, l as i64 + 1);
                let _ = t.raw_set(i + 1, talker as i64 + 1);
                let _ = t.raw_set(i + 2, crate::voicefx::level_volume(v) as f64);
                i += 3;
            }
        }
        let Ok(ind) = lua.create_table() else { return };
        for (s, v) in indoor {
            let _ = ind.raw_set(*s as i64 + 1, *v);
        }
        let _ = rt.call_global("__lemni_acoustics_send", (t, ind));
    }

    pub fn cmd_acoustics_test(&mut self) {
        let range = self.cvars.float("lemni_acoustics_range").max(100.0);
        let mut lines = Vec::new();
        {
            let mut g = self.game.lock();
            let np = g.players.len();
            let slots: Vec<usize> = (0..np).filter(|&s| g.world.ents.get(s + 1).is_some_and(|e| e.is_some()) && g.players.get(s).is_some_and(|p| p.is_some())).collect();
            let eyes: Vec<(usize, [f32; 3])> = slots.iter().map(|&s| (s, g.viewer_eye(s + 1))).collect();
            let occ = g.esp_occluders(np);
            for &(s, e) in &eyes {
                lines.push(format!("player {} indoors {}", s + 1, g.ac_indoors(e)));
            }
            let t0 = std::time::Instant::now();
            let mut n = 0;
            for &(a, ea) in &eyes {
                for &(b, eb) in &eyes {
                    if a >= b || len(sub(ea, eb)) > range {
                        continue;
                    }
                    let loss = g.ac_pair_loss(&occ, ea, eb);
                    n += 1;
                    let vol = if loss <= 0.5 { 1.0 } else if loss >= 48.0 { 0.0 } else { 10f32.powf(-loss / 20.0) };
                    lines.push(format!("player {} <-> player {}: distance {:.0}, loss {:.1} dB, volume {:.0}%", a + 1, b + 1, len(sub(ea, eb)), loss, vol * 100.0));
                }
            }
            lines.push(format!("{n} pairs in {:.2} ms", t0.elapsed().as_secs_f64() * 1000.0));
        }
        for l in lines {
            crate::conln!("{}", l);
        }
    }

    pub fn ac_muted(&self, listener: usize, talker: usize) -> bool {
        if let Some(v) = crate::napi_host::voice_override(listener, talker) {
            return v >= crate::voicefx::MUTED;
        }
        self.ac.enabled && self.ac.sent.get(&(listener, talker)) == Some(&crate::voicefx::MUTED)
    }
}
