use crate::game::Game;
use gmod::engine::{EVal, TraceQuery};
use mdl::math::*;
use mdl::studio::{MAXSTUDIOPOSEPARAM, MAX_OVERLAYS};
use sendtable::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const LC_ALIVE: i32 = 1;
pub const LC_ORIGIN_CHANGED: i32 = 0x100;
pub const LC_ANGLES_CHANGED: i32 = 0x200;
pub const LC_SIZE_CHANGED: i32 = 0x400;
pub const LC_ANIMATION_CHANGED: i32 = 0x800;
const TELEPORT_DIST_SQR: f32 = 4096.0;
const EPS_SQR: f32 = 0.01;
const FRACTION_SCALE: f32 = 0.95;
const MASK_PLAYERSOLID: i32 = 0x201400B;

#[derive(Clone, Copy, Default, Debug)]
pub struct LayerRec {
    pub seq: i32,
    pub cycle: f32,
    pub weight: f32,
    pub order: i32,
}

#[derive(Clone, Debug)]
pub struct LagRecord {
    pub flags: i32,
    pub origin: V3,
    pub angles: V3,
    pub render: V3,
    pub mins: V3,
    pub maxs: V3,
    pub simtime: f64,
    pub layers: [LayerRec; MAX_OVERLAYS],
    pub master_seq: i32,
    pub master_cycle: f32,
    pub pose: [f32; MAXSTUDIOPOSEPARAM],
}

impl Default for LagRecord {
    fn default() -> Self {
        LagRecord {
            flags: 0,
            origin: [0.0; 3],
            angles: [0.0; 3],
            render: [0.0; 3],
            mins: [0.0; 3],
            maxs: [0.0; 3],
            simtime: -1.0,
            layers: [LayerRec::default(); MAX_OVERLAYS],
            master_seq: 0,
            master_cycle: 0.0,
            pose: [0.0; MAXSTUDIOPOSEPARAM],
        }
    }
}

pub struct EntityLagData {
    pub track: VecDeque<LagRecord>,
    pub restore_flag: bool,
    pub restore: LagRecord,
    pub change: LagRecord,
}

#[derive(Clone, Copy, Debug)]
pub struct LagCfg {
    pub unlag: bool,
    pub maxunlag: f32,
    pub flushbonecache: bool,
    pub forcerestore: bool,
    pub fixstuck: bool,
    pub pushticks: i32,
    pub compensateself: bool,
    pub debug: bool,
}

impl Default for LagCfg {
    fn default() -> Self {
        LagCfg { unlag: true, maxunlag: 1.0, flushbonecache: true, forcerestore: true, fixstuck: false, pushticks: 0, compensateself: false, debug: false }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct ClientLag {
    pub lerp: f32,
    pub enabled: bool,
    pub latency: f32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct CmdInfo {
    pub tick_count: i32,
    pub viewangles: [f32; 3],
}

#[derive(Default)]
pub struct LagComp {
    pub saved_solids: Option<(u32, std::sync::Arc<Vec<movement::Solid>>)>,
    pub ents: BTreeMap<u32, EntityLagData>,
    pub additional: BTreeSet<u32>,
    pub active: bool,
    pub need_restore: bool,
    pub current: Option<usize>,
    pub ty: i32,
    pub next_cleanup: i64,
    pub cfg: LagCfg,
    pub clients: Vec<ClientLag>,
    pub cmds: Vec<Option<CmdInfo>>,
    pub interval: f64,
    pub transmit: Vec<Option<std::sync::Arc<Vec<u64>>>>,
    pub last_target: f32,
    pub backtracked: u32,
}

impl Game {
    fn lag_handle(&self, idx: usize) -> Option<u32> {
        let e = self.world.ents.get(idx)?.as_ref()?;
        Some((e.serial << 13) | idx as u32)
    }

    fn lag_valid(&self, handle: u32) -> Option<usize> {
        let idx = (handle & 0x1fff) as usize;
        let e = self.world.ents.get(idx)?.as_ref()?;
        if e.serial == handle >> 13 {
            Some(idx)
        } else {
            None
        }
    }

    fn lag_origin(&self, idx: usize) -> V3 {
        match self.world.get(idx, "m_vecOrigin") {
            Some(Value::Vector(v)) => *v,
            _ => [0.0; 3],
        }
    }

    fn lag_set_origin(&mut self, idx: usize, o: V3) {
        self.world.set(idx, "m_vecOrigin", Value::Vector(o));
        if self.is_player_index(idx) {
            if let Some(Some(p)) = self.players.get_mut(idx - 1) {
                p.mv.origin = o;
            }
        }
        self.solid_cache = None;
    }

    fn lag_angles(&self, idx: usize) -> V3 {
        if self.is_player_index(idx) {
            return self.anim_origin_angles(idx).1;
        }
        match self.world.get(idx, "m_angRotation") {
            Some(Value::Vector(v)) => *v,
            _ => [0.0; 3],
        }
    }

    fn lag_set_angles(&mut self, idx: usize, a: V3) {
        if self.is_player_index(idx) {
            if let Some(e) = self.anim_ent(idx) {
                e.render = Some(a);
            }
        } else {
            self.world.set(idx, "m_angRotation", Value::Vector(a));
        }
    }

    pub fn lag_size(&self, idx: usize) -> (V3, V3) {
        if self.is_player_index(idx) {
            if let Some((a, b)) = self.anim_ent_ref(idx).and_then(|e| e.size) {
                return (a, b);
            }
            let ducked = matches!(self.world.get(idx, "m_fFlags"), Some(Value::Int(f)) if f & 2 != 0);
            return ([-16.0, -16.0, 0.0], [16.0, 16.0, if ducked { 36.0 } else { 72.0 }]);
        }
        let g = |n: &str| match self.world.get(idx, n) {
            Some(Value::Vector(v)) => *v,
            _ => [0.0; 3],
        };
        (g("m_vecMins"), g("m_vecMaxs"))
    }

    fn lag_set_size(&mut self, idx: usize, mins: V3, maxs: V3) {
        if self.is_player_index(idx) {
            let def = {
                let ducked = matches!(self.world.get(idx, "m_fFlags"), Some(Value::Int(f)) if f & 2 != 0);
                ([-16.0, -16.0, 0.0], [16.0, 16.0, if ducked { 36.0 } else { 72.0 }])
            };
            if let Some(e) = self.anim_ent(idx) {
                e.size = if (mins, maxs) == def { None } else { Some((mins, maxs)) };
            }
        } else {
            self.world.set(idx, "m_vecMins", Value::Vector(mins));
            self.world.set(idx, "m_vecMaxs", Value::Vector(maxs));
        }
        self.solid_cache = None;
    }

    fn lag_is_animating(&self, idx: usize) -> bool {
        self.studio_for(idx).is_some()
    }

    fn lag_pose_count(&self, idx: usize) -> usize {
        self.studio_for(idx).map(|s| s.poses.len().min(MAXSTUDIOPOSEPARAM)).unwrap_or(0)
    }

    fn lag_trace_entity(&self, idx: usize, start: V3, end: V3) -> gmod::engine::TraceHit {
        let (mins, maxs) = self.lag_size(idx);
        crate::trace::trace(self, &TraceQuery { collision_group: 0, start, end, mins, maxs, mask: MASK_PLAYERSOLID, filter: vec![idx as u32], ignore_world: false, world_only: false })
    }

    fn lag_record(&mut self, idx: usize, handle: u32, anims: bool) {
        let now = self.curtime;
        let deadtime = (now - self.lag.cfg.maxunlag as f64) as f32 as f64;
        let simtime = self.anim_simtime(idx);
        {
            let Some(d) = self.lag.ents.get_mut(&handle) else { return };
            while let Some(t) = d.track.back() {
                if deadtime <= t.simtime {
                    break;
                }
                d.track.pop_back();
            }
            if let Some(h) = d.track.front() {
                if simtime <= h.simtime {
                    return;
                }
            }
        }
        let mut r = LagRecord { flags: LC_ALIVE, simtime, ..Default::default() };
        r.origin = self.lag_origin(idx);
        r.angles = self.lag_angles(idx);
        let (mins, maxs) = self.lag_size(idx);
        r.mins = mins;
        r.maxs = maxs;
        if anims && self.lag_is_animating(idx) {
            if let Some(e) = self.anim_ent_ref(idx) {
                for (i, l) in e.layers.iter().enumerate().take(MAX_OVERLAYS) {
                    r.layers[i] = LayerRec { seq: l.sequence, cycle: l.cycle, weight: l.weight, order: l.order };
                }
            }
            r.master_seq = self.anim_seq(idx);
            r.master_cycle = self.anim_cycle(idx);
            r.render = self.anim_origin_angles(idx).1;
            self.anim_get_poses_n(idx, &mut r.pose);
        }
        if let Some(d) = self.lag.ents.get_mut(&handle) {
            d.track.push_front(r);
        }
    }

    fn lag_cleanup(&mut self) {
        let dead: Vec<u32> = self.lag.ents.keys().copied().filter(|h| self.lag_valid(*h).is_none()).collect();
        for h in dead {
            self.lag.ents.remove(&h);
        }
    }

    pub fn lag_frame_update(&mut self) {
        let maxclients = self.players.len();
        if maxclients < 2 || !self.lag.cfg.unlag {
            self.lag.ents.clear();
            return;
        }
        let mut set: BTreeSet<u32> = BTreeSet::new();
        for i in 1..=maxclients {
            if self.players[i - 1].is_some() && self.world.ents.get(i).and_then(|e| e.as_ref()).is_some() {
                if let Some(h) = self.lag_handle(i) {
                    set.insert(h);
                }
            }
        }
        let adds: Vec<u32> = self.lag.additional.iter().copied().collect();
        for h in adds {
            if self.lag_valid(h).is_some() {
                set.insert(h);
            }
        }
        let interval = if self.lag.interval > 0.0 { self.lag.interval } else { 1.0 / 66.0 };
        let history_capacity = ((self.lag.cfg.maxunlag as f64 / interval).ceil() as usize).saturating_add(2).min(256);
        for h in set {
            if self.lag_valid(h).is_none() {
                continue;
            }
            let idx = h as usize & 0x1fff;
            self.lag.ents.entry(h).or_insert_with(|| EntityLagData { track: VecDeque::with_capacity(history_capacity), restore_flag: false, restore: LagRecord::default(), change: LagRecord::default() });
            self.lag_record(idx, h, true);
        }
        let tick = self.world.tick as i64;
        if self.lag.next_cleanup < tick {
            self.lag.next_cleanup = tick + (60.0 / interval + 0.5) as i64;
            self.lag_cleanup();
        }
    }

    fn wants_lag_comp_on(&self, player: usize, target: usize, mine: V3, fwd: V3) -> bool {
        let sent = match self.lag.transmit.get(player - 1).and_then(|t| t.as_ref()) {
            Some(bits) => bits.get(target / 64).map(|w| w & (1u64 << (target % 64)) != 0).unwrap_or(false),
            None => true,
        };
        if !sent {
            return false;
        }
        if target > self.players.len() {
            return true;
        }
        let his = crate::vehicle::abs_origin(&self.world, target);
        let maxspeed = match self.world.get(target, "m_flMaxspeed") {
            Some(Value::Float(f)) => *f,
            _ => 0.0,
        };
        let max_distance = 1.5 * maxspeed * self.lag.cfg.maxunlag;
        let d = sub(his, mine);
        let dist = dot(d, d).sqrt();
        if dist < max_distance {
            return true;
        }
        let inv = if dist > 0.0 { 1.0 / dist } else { 0.0 };
        let dn = [d[0] * inv, d[1] * inv, d[2] * inv];
        dot(fwd, dn) >= 0.707107
    }

    pub fn lag_start(&mut self, player: usize, ty: i32) {
        if self.lag.active {
            tracing::warn!("Trying to start a new lag compensation session while one is already active!");
            return;
        }
        for d in self.lag.ents.values_mut() {
            d.restore_flag = false;
        }
        self.lag.need_restore = false;
        self.lag.current = Some(player);
        let client = self.lag.clients.get(player - 1).copied().unwrap_or_default();
        let maxclients = self.players.len();
        let observer = matches!(self.world.get(player, "m_iObserverMode"), Some(Value::Int(m)) if *m != 0);
        let bot = self.players.get(player - 1).and_then(|p| p.as_ref()).map(|p| p.data.bot).unwrap_or(true);
        if !(client.enabled && maxclients > 1 && self.lag.cfg.unlag && !bot && !observer) {
            return;
        }
        let Some(cmd) = self.lag.cmds.get(player - 1).copied().flatten() else { return };
        self.lag.active = true;
        self.lag.saved_solids = self.solid_cache.clone();
        let interval = self.lag.interval;
        let now = self.curtime;
        let mut correct = client.latency + client.lerp;
        let maxunlag = self.lag.cfg.maxunlag;
        let correct_d = if 0.0 > correct { 0.0f64 } else { maxunlag.min(correct) as f64 };
        correct = correct_d as f32;
        let _ = correct;
        let mut target = (cmd.tick_count as f64 * interval - client.lerp as f64) as f32;
        let delta = ((target as f64 - now) + correct_d) as f32;
        if delta.abs() > 0.2 {
            target = (now - correct_d) as f32;
        }
        let push = self.lag.cfg.pushticks;
        target = (push as f64 * interval + target as f64) as f32;
        self.lag.ty = ty;
        self.lag.last_target = target;
        self.lag.backtracked = 0;
        let mine = crate::vehicle::abs_origin(&self.world, player);
        let va = cmd.viewangles;
        let (sp, cp) = (va[0].to_radians().sin(), va[0].to_radians().cos());
        let (sy, cy) = (va[1].to_radians().sin(), va[1].to_radians().cos());
        let fwd = [cp * cy, cp * sy, -sp];
        let handles: Vec<u32> = self.lag.ents.keys().copied().collect();
        for h in handles {
            let Some(idx) = self.lag_valid(h) else { continue };
            if idx == player && !self.lag.cfg.compensateself {
                continue;
            }
            if !self.wants_lag_comp_on(player, idx, mine, fwd) {
                continue;
            }
            let r = self.lag_backtrack(idx, h, target, true);
            if let Some(d) = self.lag.ents.get_mut(&h) {
                d.restore_flag = r;
            }
            if r {
                self.lag.backtracked += 1;
            }
        }
    }

    fn lag_backtrack(&mut self, idx: usize, handle: u32, target: f32, anims: bool) -> bool {
        let (record, prev) = {
            let Some(d) = self.lag.ents.get(&handle) else { return false };
            if d.track.is_empty() {
                return false;
            }
            let mut prev_org = self.lag_origin(idx);
            let mut record: Option<usize> = None;
            let mut prev: Option<usize> = None;
            let mut i = 0;
            while i < d.track.len() {
                let r = &d.track[i];
                prev = record;
                record = Some(i);
                if r.flags & LC_ALIVE == 0 {
                    return false;
                }
                let dd = sub(r.origin, prev_org);
                if dot(dd, dd) > TELEPORT_DIST_SQR {
                    return false;
                }
                if r.simtime <= target as f64 {
                    break;
                }
                prev_org = r.origin;
                i += 1;
            }
            let Some(ri) = record else { return false };
            (d.track[ri].clone(), prev.map(|p| d.track[p].clone()))
        };
        let mut org = record.origin;
        let mut ang = record.angles;
        let mut render = record.render;
        let mut mins = record.mins;
        let mut maxs = record.maxs;
        if let Some(p) = &prev {
            let st = record.simtime;
            if !(target as f64 <= st) && !(p.simtime <= st) {
                let frac = ((target as f64 - st) / (p.simtime - st)) as f32;
                if p.angles != record.angles {
                    let q = quaternion_slerp(&angle_quaternion_deg(record.angles), &angle_quaternion_deg(p.angles), frac);
                    ang = quaternion_angles(&q);
                } else {
                    ang = p.angles;
                }
                if p.render != record.render {
                    let q = quaternion_slerp(&angle_quaternion_deg(record.render), &angle_quaternion_deg(p.render), frac);
                    render = quaternion_angles(&q);
                } else {
                    render = p.render;
                }
                for k in 0..3 {
                    org[k] = (p.origin[k] - record.origin[k]) * frac + record.origin[k];
                    mins[k] = (p.mins[k] - record.mins[k]) * frac + record.mins[k];
                    maxs[k] = (p.maxs[k] - record.maxs[k]) * frac + record.maxs[k];
                }
            }
        }
        if self.lag.cfg.fixstuck {
            let tr = self.lag_trace_entity(idx, org, org);
            if tr.startsolid || tr.allsolid {
                if self.lag.cfg.debug {
                    tracing::info!("WARNING: BackupPlayer trying to back player into a bad position - client {idx}");
                }
                if tr.entity > 0 && Some(tr.entity as usize) != self.lag.current {
                    if let Some(hh) = self.lag_handle(tr.entity as usize) {
                        let flag = self.lag.ents.get(&hh).map(|d| d.restore_flag);
                        if flag == Some(false) {
                            if let Some(d) = self.lag.ents.get_mut(&hh) {
                                d.restore_flag = true;
                            }
                            self.lag_backtrack(tr.entity as usize, hh, target, true);
                            if let Some(d) = self.lag.ents.get_mut(&hh) {
                                d.restore_flag = false;
                            }
                        }
                    }
                }
                let cur = self.lag_origin(idx);
                let tr = self.lag_trace_entity(idx, cur, org);
                if !tr.startsolid && !tr.allsolid {
                    let f = FRACTION_SCALE * tr.fraction;
                    for k in 0..3 {
                        org[k] = (org[k] - cur[k]) * f + cur[k];
                    }
                    if self.lag.cfg.debug {
                        tracing::info!("Backtrack got most of the way");
                    }
                } else if self.lag.cfg.debug {
                    tracing::info!("Backtrack failed completely, bad starting position");
                }
            }
        }
        let cur_org = self.lag_origin(idx);
        let cur_ang = self.lag_angles(idx);
        let (cur_mins, cur_maxs) = self.lag_size(idx);
        let mut restore = LagRecord { simtime: self.anim_simtime(idx), ..Default::default() };
        let mut change = LagRecord::default();
        let mut flags = 0;
        let ad = sub(cur_ang, ang);
        if dot(ad, ad) > EPS_SQR {
            restore.angles = cur_ang;
            self.lag_set_angles(idx, ang);
            flags |= LC_ANGLES_CHANGED;
            change.angles = ang;
        }
        if cur_mins != mins || cur_maxs != maxs {
            restore.mins = cur_mins;
            restore.maxs = cur_maxs;
            self.lag_set_size(idx, mins, maxs);
            flags |= LC_SIZE_CHANGED;
            change.mins = mins;
            change.maxs = maxs;
        }
        let od = sub(cur_org, org);
        if dot(od, od) > EPS_SQR {
            flags |= LC_ORIGIN_CHANGED;
            restore.origin = cur_org;
            self.lag_set_origin(idx, org);
            change.origin = org;
        }
        if self.lag.ty == 0 {
            if flags == 0 {
                return false;
            }
        } else if anims && self.lag_is_animating(idx) {
            flags |= LC_ANIMATION_CHANGED;
            restore.master_seq = self.anim_seq(idx);
            restore.master_cycle = self.anim_cycle(idx);
            self.anim_set_seq(idx, record.master_seq);
            let c = if record.master_cycle.is_finite() { record.master_cycle } else { 0.0 };
            self.anim_set_cycle(idx, c);
            restore.render = self.anim_origin_angles(idx).1;
            if let Some(e) = self.anim_ent(idx) {
                e.render = Some(render);
            }
            let n = self.anim_get_poses_n(idx, &mut restore.pose);
            self.anim_set_poses_n(idx, &record.pose[..n]);
            if let Some(e) = self.anim_ent(idx) {
                for (i, l) in e.layers.iter_mut().enumerate().take(MAX_OVERLAYS) {
                    restore.layers[i] = LayerRec { seq: l.sequence, cycle: l.cycle, weight: l.weight, order: l.order };
                    let rr = record.layers[i];
                    l.cycle = rr.cycle;
                    l.order = rr.order;
                    l.sequence = rr.seq;
                    l.weight = rr.weight;
                }
            }
        } else if flags == 0 {
            return false;
        }
        if self.lag.cfg.flushbonecache && flags & LC_ANIMATION_CHANGED != 0 {
            self.anim_invalidate_bones(idx);
        }
        self.lag.need_restore = true;
        restore.flags = flags;
        change.flags = flags;
        if let Some(d) = self.lag.ents.get_mut(&handle) {
            d.restore = restore;
            d.change = change;
        }
        true
    }

    pub fn lag_finish(&mut self, _player: usize) {
        self.lag.current = None;
        if !self.lag.active {
            return;
        }
        self.lag.active = false;
        if !self.lag.need_restore {
            return;
        }
        let handles: Vec<u32> = self.lag.ents.keys().copied().collect();
        let mut exact = true;
        for h in handles {
            let (restore, change) = match self.lag.ents.get(&h) {
                Some(d) if d.restore_flag => (d.restore.clone(), d.change.clone()),
                _ => continue,
            };
            let Some(idx) = self.lag_valid(h) else { continue };
            if !self.lag_restore(idx, &restore, &change, true) {
                exact = false;
            }
        }
        let saved = self.lag.saved_solids.take();
        if exact && self.solid_cache.is_none() {
            if let Some((t, v)) = saved {
                if t == self.world.tick {
                    self.solid_cache = Some((t, v));
                }
            }
        }
    }

    fn lag_restore(&mut self, idx: usize, restore: &LagRecord, change: &LagRecord, anims: bool) -> bool {
        let mut exact = true;
        let mut restore_sim = false;
        let flags = restore.flags;
        if flags & LC_SIZE_CHANGED != 0 {
            let (mn, mx) = self.lag_size(idx);
            if change.mins == mn && change.maxs == mx {
                self.lag_set_size(idx, restore.mins, restore.maxs);
            } else {
                exact = false;
            }
            restore_sim = true;
        }
        if flags & LC_ANGLES_CHANGED != 0 {
            if change.angles == self.lag_angles(idx) {
                self.lag_set_angles(idx, restore.angles);
            }
            restore_sim = true;
        }
        if flags & LC_ORIGIN_CHANGED != 0 {
            let cur = self.lag_origin(idx);
            let delta = sub(cur, change.origin);
            if delta != [0.0; 3] || !self.lag.cfg.forcerestore {
                exact = false;
            }
            if dot(delta, delta) < TELEPORT_DIST_SQR {
                let wanted = add(delta, restore.origin);
                if !self.lag.cfg.forcerestore {
                    let tr = self.lag_trace_entity(idx, wanted, wanted);
                    if !tr.startsolid && !tr.allsolid {
                        self.lag_set_origin(idx, tr.endpos);
                    } else {
                        if self.lag.cfg.debug {
                            tracing::info!("RestoreEntityTo could not restore player position for client \"{idx}\" ( {:.1} {:.1} {:.1} )", wanted[0], wanted[1], wanted[2]);
                        }
                        let tr = self.lag_trace_entity(idx, cur, wanted);
                        if !tr.startsolid && !tr.allsolid {
                            let f = FRACTION_SCALE * tr.fraction;
                            let p = [(wanted[0] - cur[0]) * f + cur[0], (wanted[1] - cur[1]) * f + cur[1], (wanted[2] - cur[2]) * f + cur[2]];
                            self.lag_set_origin(idx, p);
                        }
                    }
                } else {
                    self.lag_set_origin(idx, wanted);
                }
            }
            restore_sim = true;
        }
        if anims && flags & LC_ANIMATION_CHANGED != 0 && self.lag_is_animating(idx) {
            self.anim_set_seq(idx, restore.master_seq);
            let c = if restore.master_cycle.is_finite() { restore.master_cycle } else { 0.0 };
            self.anim_set_cycle(idx, c);
            if let Some(e) = self.anim_ent(idx) {
                e.render = Some(restore.render);
                for (i, l) in e.layers.iter_mut().enumerate().take(MAX_OVERLAYS) {
                    let rr = restore.layers[i];
                    l.cycle = rr.cycle;
                    l.order = rr.order;
                    l.sequence = rr.seq;
                    l.weight = rr.weight;
                }
            }
            let n = self.lag_pose_count(idx);
            self.anim_set_poses_n(idx, &restore.pose[..n]);
        } else if !restore_sim {
            return exact;
        }
        if let Some(e) = self.anim_ent(idx) {
            e.simtime = restore.simtime;
        }
        exact
    }
}

fn evf(v: &EVal) -> f64 {
    match v {
        EVal::Float(f) => *f,
        EVal::Int(i) => *i as f64,
        EVal::Bool(b) => *b as i64 as f64,
        _ => 0.0,
    }
}

pub fn engine_get(g: &mut Game, idx: usize, key: &str) -> Option<EVal> {
    Some(match key {
        "active" => EVal::Bool(g.lag.active),
        "iscompensated" => {
            if g.studio_for(idx).is_none() {
                EVal::Bool(false)
            } else if g.is_player_index(idx) {
                EVal::Bool(true)
            } else {
                EVal::Bool(g.lag_handle(idx).map(|h| g.lag.additional.contains(&h)).unwrap_or(false))
            }
        }
        "hascmd" => EVal::Bool(idx >= 1 && g.lag.cmds.get(idx - 1).copied().flatten().is_some()),
        "target" => EVal::Float(g.lag.last_target as f64),
        "simtime" => EVal::Float(g.anim_simtime(idx)),
        "backtracked" => EVal::Int(g.lag.backtracked as i64),
        "lerp" => EVal::Float(g.lag.clients.get(idx.max(1) - 1).map(|c| c.lerp).unwrap_or(0.0) as f64),
        "records" => EVal::Int(g.lag_handle(idx).and_then(|h| g.lag.ents.get(&h)).map(|d| d.track.len() as i64).unwrap_or(0)),
        _ => return None,
    })
}

pub fn engine_set(g: &mut Game, idx: usize, key: &str, v: &EVal) -> Option<bool> {
    match key {
        "start" => {
            if g.is_player_index(idx) {
                g.lag_start(idx, evf(v) as i32);
            }
        }
        "finish" => g.lag_finish(idx),
        "additional" => {
            if g.studio_for(idx).is_some() && !g.is_player_index(idx) {
                if let Some(h) = g.lag_handle(idx) {
                    if evf(v) != 0.0 {
                        g.lag.additional.insert(h);
                    } else {
                        g.lag.additional.remove(&h);
                    }
                }
            }
        }
        _ => return None,
    }
    Some(true)
}
