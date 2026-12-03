use crate::game::Game;
use physics::{BodyId, MotionType};
use sendtable::Value;

const VPHYS_MAX_DISTSQR: f32 = 2.0 * 2.0;
const VPHYS_MAX_VELSQR: f32 = 10.0 * 10.0;
const PLAYER_MASS: f32 = 85.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct VPhys {
    pub body: Option<BodyId>,
    pub touched: bool,
    pub wish: [f32; 3],
    pub step: f32,
    pub old_origin: [f32; 3],
    pub dt: f32,
    pub serial: u32,
}

pub struct HullSolid(pub Vec<physics::BodyHull>);

impl movement::SolidShape for HullSolid {
    fn sweep(&self, start: [f32; 3], end: [f32; 3], mins: [f32; 3], maxs: [f32; 3]) -> Option<(f32, [f32; 3], bool)> {
        let mut best: Option<(f32, [f32; 3], bool)> = None;
        for h in &self.0 {
            if let Some(r) = h.sweep(start, end, mins, maxs) {
                if best.map(|b| r.0 < b.0 || (r.2 && !b.2)).unwrap_or(true) {
                    best = Some(r);
                }
            }
        }
        best
    }
}

pub fn ignores_players(collision_group: i32) -> bool {
    matches!(collision_group, 1 | 2 | 10 | 11 | 12 | 15 | 20)
}

fn geti(g: &Game, idx: usize, k: &str) -> i32 {
    match g.world.get(idx, k) {
        Some(Value::Int(v)) => *v,
        Some(Value::Float(v)) => *v as i32,
        _ => 0,
    }
}

impl Game {
    fn player_hull_stuck(&self, cm: &bsp::CollisionModel, solids: &[movement::Solid], slot: usize, origin: [f32; 3], ducked: bool) -> bool {
        let d = self.dispcol.clone();
        let disp_fn = move |s: [f32; 3], e: [f32; 3], mn: [f32; 3], mx: [f32; 3]| d.as_ref().and_then(|d| d.sweep(s, e, mn, mx));
        let m = movement::Mover::new(cm, movement::Settings::default()).with_solids(solids, slot as u32 + 1).with_extra(&disp_fn).with_hulls(self.players.get(slot).and_then(|p| p.as_ref()).map(|p| p.mv.hulls).unwrap_or(movement::DEFAULT_HULLS));
        m.stuck_at(origin, ducked)
    }

    fn player_trace_up(&self, cm: &bsp::CollisionModel, solids: &[movement::Solid], slot: usize, start: [f32; 3], end: [f32; 3], ducked: bool) -> [f32; 3] {
        let d = self.dispcol.clone();
        let disp_fn = move |s: [f32; 3], e: [f32; 3], mn: [f32; 3], mx: [f32; 3]| d.as_ref().and_then(|d| d.sweep(s, e, mn, mx));
        let m = movement::Mover::new(cm, movement::Settings::default()).with_solids(solids, slot as u32 + 1).with_extra(&disp_fn).with_hulls(self.players.get(slot).and_then(|p| p.as_ref()).map(|p| p.mv.hulls).unwrap_or(movement::DEFAULT_HULLS));
        m.trace_hull(start, end, ducked).endpos
    }

    fn ground_vphysics(&self, slot: usize) -> Option<(BodyId, f32)> {
        let p = self.players.get(slot)?.as_ref()?;
        let ge = p.mv.ground_entity;
        if ge <= 0 {
            return None;
        }
        let ph = self.phys.as_ref()?;
        let (b, _) = ph.bodies.get(&(ge as usize))?;
        if ph.world.motion_type(*b) != Some(MotionType::Dynamic) || !ph.world.is_motion_enabled(*b) {
            return None;
        }
        Some((*b, ph.world.get_mass(*b).unwrap_or(0.0)))
    }

    fn player_props4(&self, idx: usize) -> [i32; 4] {
        let Some(e) = self.world.ents.get(idx).and_then(|e| e.as_ref()) else { return [0; 4] };
        let key = (e.serial, e.version);
        if !crate::game::nocache_k("pflags") {
            if let Some(Some((k, v))) = self.pflag_cache.lock().unwrap().get(idx) {
                if *k == key {
                    return *v;
                }
            }
        }
        let v = [geti(self, idx, "m_lifeState"), geti(self, idx, "m_nSolidType"), geti(self, idx, "m_usSolidFlags"), geti(self, idx, "m_CollisionGroup")];
        let mut c = self.pflag_cache.lock().unwrap();
        if c.len() <= idx {
            c.resize(idx + 1, None);
        }
        c[idx] = Some((key, v));
        v
    }

    fn shadow_wanted(&self, slot: usize) -> bool {
        let idx = slot + 1;
        let Some(Some(p)) = self.players.get(slot) else { return false };
        let pf = self.player_props4(idx);
        if p.mv.dead || pf[0] != 0 {
            return false;
        }
        if self.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
            return false;
        }
        if self.vehicle_of_driver(idx).is_some() {
            return false;
        }
        if matches!(p.mv.movetype, 0 | 8 | 10) {
            return false;
        }
        if pf[1] == 0 || pf[2] & 4 != 0 {
            return false;
        }
        !ignores_players(pf[3]) || pf[3] == 0
    }

    pub fn players_vphys_pre(&mut self, frametime: f32) {
        if self.phys.is_none() {
            return;
        }
        let ignore: Vec<(BodyId, bool, i32)> = {
            let ph = self.phys.as_ref().unwrap();
            let mut cache = self.pignore_cache.lock().unwrap();
            let mut out = Vec::new();
            for (i, (b, _)) in ph.bodies.iter() {
                let (serial, lc) = self.world.ents.get(*i).and_then(|e| e.as_ref()).map(|e| (e.serial, e.version)).unwrap_or((0, 0));
                let held = ph.held.contains(i);
                if let Some(c) = cache.get(i) {
                    if c.0 == serial && c.1 == lc && c.2 == held && c.3 == *b && !crate::game::nocache_k("pignore") {
                        continue;
                    }
                }
                let cg = geti(self, *i, "m_CollisionGroup");
                let solid = geti(self, *i, "m_nSolidType");
                let flags = geti(self, *i, "m_usSolidFlags");
                let ig = ignores_players(cg) || solid == 0 || flags & 4 != 0 || held;
                cache.insert(*i, (serial, lc, held, *b));
                out.push((*b, ig, cg));
            }
            out
        };
        if let Some(ph) = self.phys.as_mut() {
            for (b, ig, cg) in ignore {
                ph.world.set_player_ignore(b, ig);
                ph.world.set_collision_group(b, cg);
            }
        }
        let np = self.players.len();
        let cm = self.collision.clone();
        let mut solids: Option<std::sync::Arc<Vec<movement::Solid>>> = None;
        for slot in 0..np {
            let idx = slot + 1;
            let serial = self.world.ents.get(idx).and_then(|e| e.as_ref()).map(|e| e.serial).unwrap_or(0);
            let want = self.shadow_wanted(slot);
            let Some(Some(p)) = self.players.get(slot) else { continue };
            let vp = p.vphys;
            let mv = p.mv;
            let alive_body = vp.body.filter(|b| self.phys.as_ref().map(|ph| ph.world.is_valid(*b)).unwrap_or(false) && vp.serial == serial);
            if !want {
                if let Some(b) = alive_body {
                    if mv.dead || geti(self, idx, "m_lifeState") != 0 {
                        self.phys.as_mut().unwrap().world.remove_body(b);
                        if let Some(Some(p)) = self.players.get_mut(slot) {
                            p.vphys.body = None;
                        }
                    } else {
                        self.phys.as_mut().unwrap().world.set_player_enabled(b, false);
                    }
                }
                if let Some(Some(p)) = self.players.get_mut(slot) {
                    p.vphys.touched = false;
                    p.vphys.step = 0.0;
                    p.vphys.dt = 0.0;
                    p.vphys.old_origin = p.mv.origin;
                }
                continue;
            }
            let ducked = mv.flags & movement::FL_DUCKING != 0;
            let hull = ([-16.0, -16.0, 0.0], [16.0, 16.0, if ducked { 36.0 } else { 72.0 }]);
            let body = match alive_body {
                Some(b) => {
                    let ph = self.phys.as_mut().unwrap();
                    ph.world.set_player_enabled(b, true);
                    ph.world.set_player_hull(b, hull.0, hull.1);
                    b
                }
                None => {
                    if let Some(old) = vp.body {
                        self.phys.as_mut().unwrap().world.remove_body(old);
                    }
                    let Some(b) = self.phys.as_mut().unwrap().world.add_player_shadow(idx as u32, mv.origin, hull.0, hull.1, PLAYER_MASS) else { continue };
                    if let Some(Some(p)) = self.players.get_mut(slot) {
                        p.vphys.body = Some(b);
                        p.vphys.serial = serial;
                        p.vphys.old_origin = p.mv.origin;
                    }
                    b
                }
            };
            let ft = if vp.dt <= 0.0 || vp.dt > 0.1 { if vp.dt > 0.1 { 0.1 } else { frametime } } else { vp.dt };
            let ground = self.ground_vphysics(slot);
            let mut new_pos = mv.origin;
            if ground.is_none() && vp.touched && vp.step <= 0.0 && mv.flags & movement::FL_ONGROUND != 0 {
                let np2 = [vp.old_origin[0] + ft * vp.wish[0], vp.old_origin[1] + ft * vp.wish[1], vp.old_origin[2] + ft * vp.wish[2]];
                new_pos = [mv.origin[0] * 0.5 + np2[0] * 0.5, mv.origin[1] * 0.5 + np2[1] * 0.5, mv.origin[2] * 0.5 + np2[2] * 0.5];
            }
            let mut wish = vp.wish;
            if !(vp.touched || ground.is_some()) {
                let ms = match self.world.get(idx, "m_flMaxspeed") {
                    Some(Value::Float(v)) if *v > 0.0 => *v,
                    _ => 320.0,
                };
                wish = [ms, ms, ms];
            }
            if vp.step > 0.1 {
                if let Some(cm) = cm.as_ref() {
                    let s = solids.get_or_insert_with(|| crate::trace::movement_solids_cached(self)).clone();
                    let pos = self.phys.as_ref().and_then(|ph| ph.world.get_pos(body)).unwrap_or(mv.origin);
                    let end = [pos[0], pos[1], pos[2] + vp.step];
                    let e = self.player_trace_up(cm, &s, slot, pos, end, ducked);
                    let ph = self.phys.as_mut().unwrap();
                    ph.world.player_teleport(body, [pos[0], pos[1], e[2]]);
                }
            }
            let rideable = ground.filter(|(_, m)| *m > PLAYER_MASS * 2.0).map(|(b, _)| b);
            self.phys.as_mut().unwrap().world.player_update(body, new_pos, wish, ft, rideable);
        }
    }

    pub fn players_vphys_post(&mut self) {
        if self.phys.is_none() {
            return;
        }
        self.solid_cache = None;
        let np = self.players.len();
        let Some(cm) = self.collision.clone() else { return };
        let mut solids: Option<std::sync::Arc<Vec<movement::Solid>>> = None;
        for slot in 0..np {
            let Some(Some(p)) = self.players.get(slot) else { continue };
            let Some(body) = p.vphys.body else { continue };
            let touched_cmd = p.vphys.touched;
            let mv = p.mv;
            let Some((new_pos, new_vel, updated, touched_phys, frozen)) = self.phys.as_mut().unwrap().world.player_shadow_state(body) else { continue };
            let finish = |g: &mut Game| {
                if let Some(Some(p)) = g.players.get_mut(slot) {
                    p.vphys.touched = false;
                    p.vphys.step = 0.0;
                    p.vphys.dt = 0.0;
                    p.vphys.old_origin = p.mv.origin;
                }
            };
            if !updated || !self.shadow_wanted(slot) {
                finish(self);
                continue;
            }
            let touched = touched_cmd || touched_phys;
            let ducked = mv.flags & movement::FL_DUCKING != 0;
            let s = solids.get_or_insert_with(|| std::sync::Arc::new(crate::trace::movement_solids(self, 0))).clone();
            let ground = self.ground_vphysics(slot);
            let rideable = ground.filter(|(_, m)| *m > PLAYER_MASS * 2.0);
            let abs = mv.origin;
            let mut origin = abs;
            let mut vel = mv.velocity;
            if frozen {
                if !self.player_hull_stuck(&cm, &s, slot, abs, ducked) {
                    self.phys.as_mut().unwrap().world.player_teleport(body, abs);
                }
                finish(self);
                continue;
            }
            let mut tmp = [abs[0] - new_pos[0], abs[1] - new_pos[1], abs[2] - new_pos[2]];
            if !touched && mv.flags & movement::FL_ONGROUND == 0 {
                tmp[2] *= 0.5;
            }
            let dist = tmp[0] * tmp[0] + tmp[1] * tmp[1] + tmp[2] * tmp[2];
            let dv = [new_vel[0] - vel[0], new_vel[1] - vel[1], new_vel[2] - vel[2]];
            let delta_v = dv[0] * dv[0] + dv[1] * dv[1] + dv[2] * dv[2];
            let (mut max_d, mut max_v) = (VPHYS_MAX_DISTSQR, VPHYS_MAX_VELSQR);
            if rideable.is_some() {
                max_d *= 0.25;
                max_v *= 0.25;
            }
            let phys_ground = ground.is_some();
            if dist >= max_d || delta_v >= max_v || (phys_ground && !touched) {
                if touched || phys_ground {
                    if delta_v >= max_v && !phys_ground {
                        let mut dir = vel;
                        let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
                        let mut nv = new_vel;
                        if l > 0.0 {
                            for d in dir.iter_mut() {
                                *d /= l;
                            }
                            let dot = (nv[0] * dir[0] + nv[1] * dir[1] + nv[2] * dir[2]).clamp(-l, l);
                            for k in 0..3 {
                                nv[k] -= dot * dir[k];
                            }
                        }
                        if rideable.is_none() {
                            for k in 0..3 {
                                vel[k] += nv[k];
                            }
                        }
                    }
                    if !self.player_hull_stuck(&cm, &s, slot, new_pos, ducked) {
                        origin = new_pos;
                    }
                } else if self.player_hull_stuck(&cm, &s, slot, abs, ducked) && !self.player_hull_stuck(&cm, &s, slot, new_pos, ducked) {
                    origin = new_pos;
                }
            } else if touched && self.player_hull_stuck(&cm, &s, slot, abs, ducked) && !self.player_hull_stuck(&cm, &s, slot, new_pos, ducked) {
                origin = new_pos;
            }
            if origin != abs && (mv.flags & movement::FL_ONGROUND != 0 || (!phys_ground && origin[2] > abs[2])) && origin[2] != abs[2] {
                let flat = [origin[0], origin[1], abs[2]];
                origin = if self.player_hull_stuck(&cm, &s, slot, flat, ducked) { abs } else { flat };
            }
            if origin != abs || vel != mv.velocity {
                if let Some(Some(p)) = self.players.get_mut(slot) {
                    p.mv.origin = origin;
                    p.mv.velocity = vel;
                }
                self.sync_player_props(slot);
            }
            finish(self);
        }
    }
}
