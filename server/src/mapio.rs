use crate::mapents;
use crate::server::Server;
use mlua::{Function, Value as LuaValue};
use sendtable::Value;
use std::collections::HashSet;
use std::time::Instant;
use tracing::info;

const NETSTR_PRECACHE: [&str; 62] = ["player_manager", "weapon_oldmanharpoon", "weapon_stunstick", "weapon_smg1", "grenade_ar2", "weapon_slam", "npc_tripmine", "npc_satchel", "weapon_shotgun", "weapon_rpg", "rpg_missile", "weapon_pistol", "weapon_physcannon", "weapon_frag", "npc_grenade_frag", "weapon_crowbar", "weapon_crossbow", "crossbow_bolt", "weapon_ar2", "prop_combine_ball", "env_entity_dissolver", "weapon_357", "weapon_citizensuitcase", "weapon_citizenpackage", "item_healthvial", "item_healthkit", "item_battery", "weapon_shotgun_hl1", "weapon_satchel", "weapon_rpg_hl1", "weapon_mp5_hl1", "weapon_hornetgun", "weapon_handgrenade", "weapon_glock_hl1", "weapon_gauss", "weapon_egon", "weapon_crossbow_hl1", "weapon_357_hl1", "ammo_357", "weaponbox", "weapon_tripmine", "weapon_snark", "monster_snark", "scene_manager", "weapon_crowbar_hl1", "ammo_buckshot", "ammo_rpgclip", "ammo_argrenades", "ammo_mp5grenades", "ammo_9mmbox", "ammo_9mmar", "ammo_mp5clip", "ammo_9mmclip", "ammo_glockclip", "ammo_gaussclip", "ammo_egonclip", "ammo_crossbow", "weapon_alyxgun", "vgui_screen", "entityflame", "weapon_physgun", "weapon_swep"];
const NETSTR_SKIP: [&str; 11] = ["env_soundscape", "point_spotlight", "shadow_control", "env_tonemap_controller", "water_lod_control", "func_button", "gmod_gamerules", "network", "beam", "spotlight_end", "player_manager"];

impl Server {
    pub fn spawn_map_entities(&mut self) {
        let Some(b) = self.bsp.clone() else { return };
        let max = self.cfg.max_players as usize;
        let map = self.map.clone();
        let vfs = self.vfs.clone();
        let t = Instant::now();
        let sent_info: Option<Function> = self.lua.as_ref().and_then(|rt| gmod::ienv(&rt.lua).get("__lemni_sent_info").ok());
        let lua_sent = |c: &str| sent_info.as_ref().and_then(|f| f.call::<LuaValue>(c).ok()).map(|v| !v.is_nil()).unwrap_or(false);
        let mut st = {
            let mut g = self.game.lock();
            g.classnames.retain(|&i, _| i >= 1 && i <= max);
            mapents::spawn_map(&mut g, &b, &map, &vfs, max, &lua_sent)
        };
        if let Some(rt) = &self.lua {
            let mut g = self.game.lock();
            let mut sh = rt.shared.lock();
            let np = g.players.len();
            let mut pass = |g: &mut crate::game::Game, sh: &mut gmod::Shared, first: bool| {
                for idx in 0..g.world.high_water {
                    let Some(e) = g.world.ents[idx].as_ref() else { continue };
                    if e.dontsend || (idx != 0) == first || (idx >= 1 && idx <= np) {
                        continue;
                    }
                    let cls = g.classname(idx);
                    if !first && NETSTR_SKIP.contains(&cls.as_str()) {
                        continue;
                    }
                    let id = sh.pool_string(&cls);
                    g.world.set(idx, "m_RealClassName", Value::Int(id as i32));
                }
            };
            pass(&mut *g, &mut *sh, true);
            for c in NETSTR_PRECACHE {
                sh.pool_string(c);
            }
            pass(&mut *g, &mut *sh, false);
            for c in ["env_flare", "_firesmoke"] {
                sh.pool_string(c);
            }
        }
        let sents: HashSet<usize> = st.lua_sents.iter().copied().collect();
        if let Some(rt) = &self.lua {
            let spawn: Option<Function> = gmod::ienv(&rt.lua).get("__lemni_spawn_map_ent").ok();
            let created: Option<Function> = gmod::ienv(&rt.lua).get("__lemni_map_ent_created").ok();
            for i in 0..st.ents.len() {
                let Ok(kv) = rt.lua.create_table_with_capacity(st.ents[i].kv.len(), 0) else { continue };
                for (j, (k, v)) in st.ents[i].kv.iter().enumerate() {
                    if let Ok(p) = rt.lua.create_sequence_from([k.as_str(), v.as_str()]) {
                        let _ = kv.raw_set(j + 1, p);
                    }
                }
                if sents.contains(&i) {
                    if let Some(&r) = st.reserved.get(&i) {
                        let mut g = self.game.lock();
                        g.world.remove_for_replace(r);
                        g.world.force_next = Some(r);
                    }
                    if let Some(f) = &spawn {
                        let res = f.call::<i64>((st.ents[i].classname.clone(), kv));
                        let mut g = self.game.lock();
                        g.world.force_next = None;
                        g.world.release_hold();
                        drop(g);
                        match res {
                            Ok(idx) if idx >= 0 => st.ents[i].index = Some(idx as usize),
                            Ok(_) => {}
                            Err(e) => rt.report_error(&e),
                        }
                    }
                } else if let (Some(idx), Some(f)) = (st.ents[i].index, &created) {
                    if let Err(e) = f.call::<()>((idx, kv)) {
                        rt.report_error(&e);
                    }
                }
            }
        }
        {
            let mut g = self.game.lock();
            g.map_entities.clear();
            g.map_entities.insert(0);
            for (i, e) in st.ents.iter().enumerate() {
                if let Some(idx) = e.index {
                    st.ent_map.insert(idx, i);
                    g.map_entities.insert(idx);
                    g.world.set(idx, "m_iMapCreatedID", Value::Int(1235 + i as i32));
                }
            }
            let hw = g.world.high_water;
            let np = g.players.len();
            for idx in (np + 1)..hw {
                if g.world.ents[idx].is_some() {
                    g.map_entities.insert(idx);
                }
            }
        }
        if let Some(rt) = &self.lua {
            if let (Ok(f), Ok(t)) = (gmod::ienv(&rt.lua).get::<Function>("__lemni_map_created_ids"), rt.lua.create_table()) {
                for (i, e) in st.ents.iter().enumerate() {
                    if let Some(idx) = e.index {
                        let _ = t.raw_set(idx, 1235 + i as i64);
                    }
                }
                if let Err(e) = f.call::<()>(t) {
                    rt.report_error(&e);
                }
            }
            rt.set_map_load_info("newgame", self.spawn_count.max(0) as u32, None);
        }
        {
            let mut g = self.game.lock();
            g.areas = crate::mapsim::AreaPortals::load(&b);
            g.touching.clear();
            g.touch_solids.clear();
        }
        self.create_map_physics();
        {
            let mut g = self.game.lock();
            mapents::init_lightstyles(&mut g, &mut st);
        }
        if let Some(rt) = &self.lua {
            if let Ok(f) = gmod::ienv(&rt.lua).get::<Function>("__lemni_map_ents_ready") {
                if let Err(e) = f.call::<()>(()) {
                    rt.report_error(&e);
                }
            }
        }
        {
            let mut g = self.game.lock();
            for idx in std::mem::take(&mut st.decals_freed) {
                g.world.remove(idx);
            }
        }
        {
            let list = std::mem::take(&mut st.static_decals);
            self.compute_static_decals(&list);
        }
        {
            let mut g = self.game.lock();
            let now = g.curtime;
            g.navblock = crate::navblock::NavBlockState { test_at: Some(now + 1.0), timers: Default::default() };
        }
        let networked = {
            let g = self.game.lock();
            g.world.ents.iter().take(g.world.high_water).flatten().filter(|e| !e.dontsend).count()
        };
        info!("spawned {} map entities ({} scripted, {} networked total) in {:?}", st.ents.len(), sents.len(), networked, t.elapsed());
        self.mapstate = Some(st);
    }

    pub fn run_map_io(&mut self) {
        let now = self.net_tick as f64 * self.cfg.interval() as f64;
        self.game.lock().clear_base_velocity();
        let Some(rt) = &self.lua else { return };
        if let Ok(f) = gmod::ienv(&rt.lua).get::<Function>("__lemni_io_tick") {
            if let Err(e) = f.call::<()>(now) {
                rt.report_error(&e);
            }
        }
    }
}

impl Server {
    pub fn load_player_template(&mut self) {
        let Some(fx) = &self.fixture else { return };
        let Some(proto::msg::Msg::PacketEntities { data, updated, .. }) =
            fx.blocks.get(4).and_then(|b| b.iter().find(|m| matches!(m, proto::msg::Msg::PacketEntities { .. })))
        else {
            return;
        };
        let g = self.game.lock();
        let Some(ib) = g.tables.tables.get(crate::game::TABLE_INSTANCEBASELINE) else { return };
        let mut w = world::World::new(g.world.reg.clone());
        if let Err(e) = w.load_snapshot_with(data, *updated, |cid| ib.find(&cid.to_string()).and_then(|i| ib.get(i)).and_then(|e| e.userdata.clone())) {
            tracing::warn!("player template decode failed: {e}");
            return;
        }
        let Some(mut t) = w.ents[1].take() else { return };
        let flat = &g.world.reg.classes[t.class].flat;
        for (i, p) in flat.iter().enumerate() {
            let is_handle = |p: &sendtable::Prop| p.kind == sendtable::PropType::Int && p.bits == 23;
            match &mut t.values[i] {
                Value::Int(h) if is_handle(p) => {
                    if (*h as u32 & 0x1fff) != 0 {
                        *h = 0x7f_ffff;
                    }
                }
                Value::Array(items) if p.array_elem.as_ref().map(|e| is_handle(e)).unwrap_or(false) => {
                    for it in std::sync::Arc::make_mut(items) {
                        if let Value::Int(h) = it {
                            if (*h as u32 & 0x1fff) != 0 {
                                *h = 0x7f_ffff;
                            }
                        }
                    }
                }
                _ => {}
            }
            if p.name == "m_PlayerClass" {
                t.values[i] = Value::Int(0);
            }
        }
        let class = t.class;
        drop(g);
        {
            let mut g = self.game.lock();
            let key = g.world.reg.classes[class].class_id.to_string();
            let flat = g.world.reg.classes[class].flat.clone();
            let mut w = bitbuf::BitWriter::with_capacity(512);
            let mut d = sendtable::DeltaWriter::new(&mut w);
            for (i, v) in t.values.iter().enumerate() {
                if *v != Value::zero(&flat[i]) {
                    d.write(i, &flat[i], v);
                }
            }
            d.finish();
            let data = w.into_bytes();
            let tick = g.next_stamp();
            if let Some(ib) = g.tables.tables.get_mut(crate::game::TABLE_INSTANCEBASELINE) {
                if let Some(i) = ib.find(&key) {
                    let _ = ib.set_userdata(i, Some(data), tick);
                }
            }
        }
        self.game.lock().player_template = Some(t.clone());
        self.player_template = Some(t);
    }
}

impl Server {
    pub fn shutdown_lua(&mut self) {
        if let Some(rt) = &self.lua {
            rt.hook_call("ShutDown", ());
        }
        crate::luawatch::set_state(std::ptr::null_mut());
        self.lua = None;
    }

    pub fn restart_level(&mut self, map: &str) {
        let path = self.cfg.game_dir.join("maps").join(format!("{map}.bsp"));
        if !path.exists() && self.vfs.read(&format!("maps/{map}.bsp"), vfs::PathId::Game).is_none() {
            tracing::warn!("map {map} not found");
            return;
        }
        let t = Instant::now();
        if let Some(rt) = &self.lua {
            rt.hook_call("ShutDown", ());
        }
        crate::luawatch::set_state(std::ptr::null_mut());
        self.lua = None;
        self.lua_synced = (0, 0);
        self.mapstate = None;
        {
            let mut g = self.game.lock();
            for i in 0..world::MAX_EDICTS {
                if g.world.ents[i].is_some() {
                    g.world.remove(i);
                }
            }
            g.classnames.clear();
            g.transmit_override.clear();
            g.prevent_transmit.clear();
            g.player_resource = None;
            g.outbox.clear();
            for p in g.players.iter_mut() {
                if p.as_ref().is_some_and(|p| p.data.bot && p.data.address == "BOT") {
                    *p = None;
                }
            }
            for p in g.players.iter_mut().flatten() {
                p.data.signon = 2;
                p.frags = 0;
                p.deaths = 0;
                p.buttons = 0;
                p.last_cmd = 0;
            }
        }
        self.table_cache.lock().clear();
        self.load_fixture_tables();
        self.change_level(map);
        self.boot_lua();
        self.guard_ini(|s| s.exec_file("server.cfg"));
        for slot in 0..self.clients.len() {
            self.update_userinfo(slot);
        }
        let net = self.net.clone();
        for c in self.clients.iter_mut().flatten() {
            c.signon = 2;
            c.snapshot_tick = None;
            c.signon_rec = None;
            c.frames.clear();
            c.tables_tick = 0;
            c.table_acked = 0;
            c.sent_stamps.clear();
            c.last_full = 0;
            c.queue_reliable(&[proto::msg::Msg::SignonState { state: 2, spawn_count: -1 }]);
            c.transmit(&net, None);
        }
        self.refresh_query();
        info!("level restarted on {map} in {:?}", t.elapsed());
    }
}

impl Server {
    pub fn lua_select_spawn(&mut self, slot: usize) {
        let Some(rt) = &self.lua else { return };
        let f: Option<Function> = rt
            .lua
            .load("return function(p) local s = hook.Run('PlayerSelectSpawn', p, false) if IsValid(s) then local o, a = s:GetPos(), s:GetAngles() return o.x, o.y, o.z, a.y end end")
            .eval()
            .ok();
        let Some(f) = f else { return };
        let ply = rt.entity_value(slot as u32 + 1);
        let r = match f.call::<(Option<f32>, Option<f32>, Option<f32>, Option<f32>)>(ply) {
            Ok(r) => r,
            Err(e) => {
                rt.report_error(&e);
                return;
            }
        };
        let (Some(x), Some(y), Some(z), yaw) = r else { return };
        let yaw = yaw.unwrap_or(0.0);
        let idx = slot + 1;
        {
            let mut g = self.game.lock();
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.mv.origin = [x, y, z + 1.0];
                p.mv.velocity = [0.0; 3];
                p.viewangles = [0.0, yaw, 0.0];
            }
            g.sync_player_props(slot);
            g.world.set(idx, "m_angEyeAngles[0]", Value::Float(0.0));
            g.world.set(idx, "m_angEyeAngles[1]", Value::Float(yaw));
        }
        if let Some(c) = self.clients[slot].as_mut() {
            c.queue_reliable(&[proto::msg::Msg::FixAngle { relative: false, angles: [0.0, yaw, 0.0] }]);
        }
    }
}


impl Server {
    pub fn run_physics_frame(&mut self) {
        let sim = self.lua.as_ref().map(|rt| rt.physenv_sim());
        let sv_gravity = self.cvars.float("sv_gravity");
        let timescale = if self.cvars.exists("phys_timescale") { self.cvars.float("phys_timescale") } else { 1.0 };
        let extra_surfaces = match (&self.lua, &sim) {
            (Some(rt), Some(s)) => {
                let seen = self.game.lock().phys.as_ref().map(|p| p.surface_data_seen).unwrap_or(0);
                if s.surface_data > seen { rt.physenv_surface_data(seen) } else { Vec::new() }
            }
            _ => Vec::new(),
        };
        let started = Instant::now();
        let gravity;
        {
            let mut g = self.game.lock();
            let Some(p) = g.phys.as_mut() else { return };
            let mut grav = p.world.gravity();
            if sv_gravity != p.last_sv_gravity {
                p.last_sv_gravity = sv_gravity;
                grav = [0.0, 0.0, -sv_gravity];
            } else if let Some(s) = sim.filter(|s| s.gravity_set) {
                grav = s.gravity;
            }
            if grav != p.world.gravity() {
                p.world.set_gravity(grav);
            }
            gravity = grav;
            for t in &extra_surfaces {
                p.world.add_surface_data(t);
            }
            p.surface_data_seen += extra_surfaces.len();
            let mut dt = self.frame_time.min(0.1) * timescale.max(0.0);
            if let Some(s) = sim {
                p.world.set_air_density(s.air_density);
                p.world.set_max_speeds(s.max_velocity, s.max_angular_velocity);
                dt *= s.timescale.max(0.0);
                if s.paused {
                    dt = 0.0;
                }
            }
            let dt = dt.min(0.1);
            const PSI: f32 = 0.015;
            let dt = if dt > 0.0 {
                let ph = g.phys.as_mut().unwrap();
                ph.psi_accum = (ph.psi_accum + dt).min(0.1 + PSI);
                let steps = ((ph.psi_accum + 1e-5) / PSI).floor();
                ph.psi_accum = (ph.psi_accum - steps * PSI).max(0.0);
                steps * PSI
            } else {
                0.0
            };
            if dt <= 0.0 && !sim.is_some_and(|s| s.paused) {
                drop(g);
                if let Some(rt) = &self.lua {
                    rt.physenv_sync(gravity, started.elapsed().as_secs_f32());
                }
                return;
            }
            let t0 = Instant::now();
            g.vehicles_pre_step(dt);
            g.players_vphys_pre(dt.max(1e-4));
            let t1 = Instant::now();
            g.phys_step(dt);
            let t2 = Instant::now();
            g.players_vphys_post();
            g.vehicles_post_step();
            let t3 = Instant::now();
            drop(g);
            self.pdetail[13] += (t1 - t0).as_secs_f64();
            self.pdetail[14] += (t2 - t1).as_secs_f64();
            self.pdetail[15] += (t3 - t2).as_secs_f64();
        }
        if let Some(rt) = &self.lua {
            rt.physenv_sync(gravity, started.elapsed().as_secs_f32());
        }
    }

    pub fn dispatch_physics_events(&mut self) {
        let (contacts, broken) = {
            let mut g = self.game.lock();
            let Some(p) = g.phys.as_mut() else { return };
            (std::mem::take(&mut p.contacts), std::mem::take(&mut p.broken))
        };
        if contacts.is_empty() && broken.is_empty() {
            return;
        }
        let mut handled = vec![0u8; contacts.len()];
        if let Some(rt) = &self.lua {
            if !contacts.is_empty() {
                if let Ok(f) = gmod::ienv(&rt.lua).get::<Function>("__lemni_phys_collide") {
                    let mut args: Vec<LuaValue> = Vec::with_capacity(36);
                    for (k, c) in contacts.iter().enumerate() {
                        args.clear();
                        args.push(LuaValue::Integer(c.user_a as i64));
                        args.push(LuaValue::Integer(c.user_b as i64));
                        args.push(LuaValue::Number(c.speed as f64));
                        args.push(LuaValue::Number(c.delta_time as f64));
                        args.push(LuaValue::Integer(c.surface_a as i64));
                        args.push(LuaValue::Integer(c.surface_b as i64));
                        for v in [c.pos, c.normal, c.pre_vel_a, c.pre_vel_b, c.pre_angvel_a, c.pre_angvel_b, c.post_vel_a, c.post_vel_b, c.contact_speed] {
                            args.extend(v.iter().map(|x| LuaValue::Number(*x as f64)));
                        }
                        match f.call::<Option<i64>>(mlua::MultiValue::from_iter(args.drain(..))) {
                            Ok(r) => handled[k] = r.unwrap_or(0) as u8,
                            Err(e) => rt.report_error(&e),
                        }
                    }
                }
            }
            if !broken.is_empty() {
                if let Ok(f) = gmod::ienv(&rt.lua).get::<Function>("__lemni_constraint_broken") {
                    for c in broken {
                        if let Err(e) = f.call::<()>(c) {
                            rt.report_error(&e);
                        }
                    }
                }
                let _ = rt.call_global("__lemni_remove_flush", ());
            }
        }
        self.play_impact_sounds(&contacts, &handled);
    }

    fn play_impact_sounds(&mut self, contacts: &[physics::ContactEvent], handled: &[u8]) {
        struct Imp {
            surf: u16,
            hit: u16,
            channel: i32,
            volume: f32,
            speed: f32,
            origin: [f32; 3],
        }
        let mut out: Vec<(String, [f32; 3], f32, i32)> = Vec::new();
        {
            let g = self.game.lock();
            let Some(p) = g.phys.as_ref() else { return };
            let sp = p.world.surfaces();
            let mut list: Vec<Imp> = Vec::new();
            for (k, c) in contacts.iter().enumerate() {
                let same = c.user_a == c.user_b;
                for side in 0..2u8 {
                    if same && side == 1 {
                        break;
                    }
                    let (ent, surf, hit, origin) = if side == 0 { (c.user_a, c.surface_a, c.surface_b, c.pos_a) } else { (c.user_b, c.surface_b, c.surface_a, c.pos_b) };
                    if ent == 0 || handled.get(k).is_some_and(|h| h & (1 << side) != 0) {
                        continue;
                    }
                    if same && c.delta_time < 0.5 {
                        continue;
                    }
                    if sp.get(surf).game_material == b'X' || sp.get(hit).game_material == b'X' {
                        continue;
                    }
                    if c.delta_time < 0.05 || c.speed < 70.0 {
                        continue;
                    }
                    let volume = (c.speed * c.speed / (320.0 * 320.0)).min(1.0);
                    let channel = if same { 4 } else { 6 };
                    let speed = c.speed + 1e-4;
                    let n = list.len();
                    if let Some(s) = list.iter_mut().rev().find(|s| s.surf == surf || n > 4) {
                        if volume > s.volume {
                            s.origin = origin;
                            s.channel = channel;
                            s.hit = hit;
                        }
                        s.volume += volume;
                        s.speed = s.speed.max(speed);
                    } else {
                        list.push(Imp { surf, hit, channel, volume, speed, origin });
                    }
                }
            }
            for s in list.iter().rev() {
                let ds = sp.get(s.surf);
                if ds.impact_hard.is_empty() {
                    continue;
                }
                let mut name = &ds.impact_hard;
                if !ds.impact_soft.is_empty() {
                    let dh = sp.get(s.hit);
                    if dh.hardness_factor < ds.hard_threshold || (ds.hard_velocity_threshold > 0.0 && ds.hard_velocity_threshold > s.speed) {
                        name = &ds.impact_soft;
                    }
                }
                out.push((name.clone(), s.origin, s.volume.min(1.0), s.channel));
            }
        }
        for (name, origin, volume, channel) in out {
            self.emit_sound(gmod::engine::SoundCmd { name, entity: 0, origin: Some(origin), level: 75.0, pitch: 100.0, volume, channel, ..Default::default() });
        }
    }

    pub fn create_map_physics(&mut self) {
        let mut g = self.game.lock();
        if g.phys.is_none() {
            return;
        }
        let np = g.players.len();
        let hw = g.world.high_water;
        let mut n = 0;
        for idx in (np + 1)..hw {
            let Some(e) = g.world.ents[idx].as_ref() else { continue };
            if e.dontsend {
                continue;
            }

            if crate::mapsim_engine::create_phys_for(&mut g, idx) {
                n += 1;
            }
        }
        tracing::info!("physics: {n} map bodies");
    }
}

