use crate::game::{Game, TABLE_SOUNDPRECACHE};
use crate::server::Server;
use crate::session::SIGNON_FULL;
use gmod::engine::{EffectCmd, SoundCmd, SoundDef};
use proto::sound::SoundInfo;
use soundscript::{Interval, SoundEntry};

pub const TABLE_DECALPRECACHE: usize = 4;
const SND_STOP: i32 = 1 << 2;

pub fn def_to_entry(d: &SoundDef) -> SoundEntry {
    let mut e = SoundEntry::new(&d.name).with_channel(d.channel).with_volume(d.volume.0, d.volume.1).with_pitch(d.pitch.0, d.pitch.1).with_level(d.level.0, d.level.1);
    for w in &d.waves {
        e = e.with_wave(w);
    }
    e
}

pub fn entry_to_def(e: &SoundEntry) -> SoundDef {
    let r = |i: &Interval| (i.min(), i.max());
    SoundDef { name: e.name.clone(), channel: e.channel, volume: r(&e.volume), pitch: r(&e.pitch), level: r(&e.soundlevel), waves: e.waves.clone() }
}

impl Game {
    pub fn load_sounds(&mut self, vfs: &vfs::Vfs, map: &str) {
        let t = std::time::Instant::now();
        let mut s = soundscript::SoundScripts::new();
        s.load_vfs(vfs);
        s.load_level_sounds(vfs, map);
        tracing::info!("loaded {} sound scripts in {:?}", s.len(), t.elapsed());
        self.sounds = s;
        self.hitboxes.clear();
        if self.actor_genders.is_empty() {
            if let Some(d) = vfs.read("scripts/global_actors.txt", vfs::PathId::Game) {
                let t = String::from_utf8_lossy(&d);
                let q: Vec<&str> = t.split('"').skip(1).step_by(2).collect();
                for pair in q.chunks(2) {
                    if pair.len() == 2 {
                        self.actor_genders.insert(pair[0].to_ascii_lowercase(), pair[1].to_ascii_lowercase());
                    }
                }
            }
        }
        if self.sentences.list.is_empty() {
            if let Some(d) = vfs.read("scripts/sentences.txt", vfs::PathId::Game) {
                self.sentences = crate::sentence::Sentences::parse(&d);
                tracing::info!("loaded {} sentences in {} groups", self.sentences.list.len(), self.sentences.groups.len());
            }
        }
    }

    pub fn decal_precache(&mut self, name: &str) -> i32 {
        let n = name.to_ascii_lowercase().replace('\\', "/");
        let i = self.table_index(TABLE_DECALPRECACHE, &n);
        let tick = self.next_stamp();
        if let Some(t) = self.tables.tables.get_mut(TABLE_DECALPRECACHE) {
            if i >= 0 && t.get(i as usize).is_some_and(|e| e.userdata.as_deref() == Some(&[1u8][..])) {
                let _ = t.set_userdata(i as usize, Some(vec![3]), tick);
            }
        }
        i
    }

    fn table_index(&mut self, table: usize, name: &str) -> i32 {
        if let Some(t) = self.tables.tables.get(table) {
            if let Some(i) = t.find(name) {
                return i as i32;
            }
        }
        self.precache(table, name)
    }

    pub fn actor_gender(&self, ent: i32) -> Option<String> {
        if ent <= 0 {
            return None;
        }
        let model = self.model_name(ent as usize)?.to_ascii_lowercase().replace('\\', "/");
        let base = model.rsplit('/').next().unwrap_or(&model);
        let base = base.strip_suffix(".mdl").unwrap_or(base);
        self.actor_genders.get(base).cloned()
    }

    pub fn gender_expand(&self, ent: i32, s: &str) -> String {
        match self.actor_gender(ent) {
            Some(g) => s.replace("$gender", &g),
            None => s.to_string(),
        }
    }

    fn named_table(&self, name: &str) -> Option<usize> {
        self.tables.tables.iter().position(|t| t.name == name)
    }

    fn origin_of(&self, ent: i32) -> [f32; 3] {
        if ent <= 0 {
            return [0.0; 3];
        }
        if self.world.get(ent as usize, "m_vecOrigin").is_none() {
            return [0.0; 3];
        }
        crate::vehicle::abs_origin(&self.world, ent as usize)
    }
}

impl Server {
    fn recipients(&self, targets: &Option<Vec<u32>>, origin: Option<[f32; 3]>, g: &Game) -> Vec<usize> {
        let full: Vec<usize> = self.clients.iter().flatten().filter(|c| c.signon >= SIGNON_FULL).map(|c| c.slot).collect();
        if let Some(t) = targets {
            let mut inc = [0u64; 4];
            let mut exc = [0u64; 4];
            let mut any_inc = false;
            for &v in t {
                let i = (v & 0x7fff_ffff) as usize;
                if i < 256 {
                    if v & 0x8000_0000 != 0 {
                        exc[i >> 6] |= 1 << (i & 63);
                    } else {
                        inc[i >> 6] |= 1 << (i & 63);
                        any_inc = true;
                    }
                }
            }
            let only_exc = !any_inc && t.iter().any(|v| v & 0x8000_0000 != 0);
            let has = |m: &[u64; 4], i: usize| i < 256 && m[i >> 6] & (1 << (i & 63)) != 0;
            if only_exc && origin.is_some() {
                return self.recipients(&None, origin, g).into_iter().filter(|&s| !has(&exc, s + 1)).collect();
            }
            return full.into_iter().filter(|&s| (only_exc || has(&inc, s + 1)) && !has(&exc, s + 1)).collect();
        }
        let (Some(o), Some(vis), Some(cm)) = (origin, g.vis.as_ref(), g.collision.as_ref()) else { return full };
        let Some(src) = cm.leaf_at(o).map(|l| l.cluster as i32).filter(|&c| c >= 0) else { return full };
        let Some(row) = vis.pas_row(src as usize) else { return full };
        let mut cache = self.pas_cache.borrow_mut();
        let cmid = std::sync::Arc::as_ptr(cm) as usize;
        if self.pas_cm.get() != cmid {
            cache.clear();
            self.pas_cm.set(cmid);
        }
        full.into_iter()
            .filter(|&s| {
                if g.world.get(s + 1, "m_vecOrigin").is_none() {
                    return true;
                }
                let eye = {
                    let v = crate::vehicle::abs_origin(&g.world, s + 1);
                    [v[0], v[1], v[2] + 64.0]
                };
                if cache.len() <= s {
                    cache.resize(s + 1, ([f32::NAN; 3], -1));
                }
                let cl = if cache[s].0 == eye {
                    cache[s].1
                } else {
                    let c = cm.leaf_at(eye).map(|l| l.cluster as i32).unwrap_or(-1);
                    cache[s] = (eye, c);
                    c
                };
                if cl >= 0 {
                    row.get((cl / 8) as usize).is_some_and(|b| b & (1 << (cl % 8)) != 0)
                } else {
                    true
                }
            })
            .collect()
    }

    pub fn emit_sound(&mut self, cmd: SoundCmd) {
        let mut g = self.game.lock();
        if cmd.name.starts_with('!') {
            let Some(si) = g.sentences.index(&cmd.name) else { return };
            drop(g);
            self.emit_sentence(cmd, si as u32);
            return;
        }
        let stop = cmd.flags & SND_STOP != 0;
        let change = cmd.flags & (SND_STOP | 3) != 0;
        let key = (cmd.entity, cmd.name.to_ascii_lowercase());
        if cmd.patch && change {
            if let Some((wave, channel, svol, level)) = g.patch_waves.get(&key).cloned() {
                if stop {
                    g.patch_waves.remove(&key);
                }
                drop(g);
                self.emit_wave(&cmd, wave, channel, svol * cmd.volume.clamp(0.0, 1.0), cmd.pitch, level, stop);
                return;
            }
        }
        if stop && !cmd.patch {
            if let Some(entry) = g.sounds.lookup(&cmd.name).cloned() {
                if entry.waves.len() > 1 {
                    drop(g);
                    for w in entry.waves.iter() {
                        self.emit_wave(&cmd, w.clone(), entry.channel, 0.0, 100.0, 0.0, true);
                    }
                    return;
                }
            }
        }
        let (wave, channel, volume, pitch, level) = match g.sounds.lookup(&cmd.name).cloned() {
            Some(entry) if !stop => {
                let seed = rand::random::<u32>();
                let mut rng = soundscript::Rng::new(seed);
                match entry.resolve(&mut rng) {
                    Some(r) => {
                        let ch = if cmd.channel >= 0 && entry.channel == 0 { cmd.channel } else { r.channel };
                        if cmd.patch {
                            if !change {
                                g.patch_waves.insert(key.clone(), (r.wave.clone(), ch, r.volume, r.soundlevel as f32));
                            }
                            (r.wave, ch, r.volume * cmd.volume.clamp(0.0, 1.0), cmd.pitch, r.soundlevel as f32)
                        } else {
                            (r.wave, ch, r.volume * cmd.volume.clamp(0.0, 1.0), r.pitch as f32, r.soundlevel as f32)
                        }
                    }
                    None => return,
                }
            }
            Some(entry) => (entry.waves.first().cloned().unwrap_or_default(), entry.channel, 0.0, 100.0, 0.0),
            None => (cmd.name.clone(), cmd.channel.max(0), cmd.volume.clamp(0.0, 1.0), cmd.pitch, cmd.level),
        };
        if wave.is_empty() {
            return;
        }
        let wave = if wave.contains("$gender") { g.gender_expand(cmd.entity, &wave) } else { wave };
        let sound_num = g.table_index(TABLE_SOUNDPRECACHE, &wave);
        if sound_num <= 0 {
            return;
        }
        let ch = channel.clamp(0, 7) as u32;
        if cmd.entity > 0 {
            let ent = cmd.entity as usize;
            if stop {
                if let Some(list) = g.loop_sounds.get_mut(&ent) {
                    list.retain(|&(s, c)| s != sound_num as u32 || c != ch);
                    if list.is_empty() {
                        g.loop_sounds.remove(&ent);
                    }
                }
            } else if wave_loops(&mut g, &wave) {
                let list = g.loop_sounds.entry(ent).or_default();
                if !list.contains(&(sound_num as u32, ch)) {
                    list.push((sound_num as u32, ch));
                }
            }
        }
        let origin = cmd.origin.unwrap_or_else(|| g.origin_of(cmd.entity));
        g.sound_seq = (g.sound_seq + 1) & 1023;
        let info = SoundInfo {
            sequence: g.sound_seq,
            entity: cmd.entity.max(0),
            channel: channel.clamp(0, 7) as u32,
            origin,
            volume,
            soundlevel: level.clamp(0.0, 511.0) as u32,
            pitch: pitch.clamp(0.0, 255.0) as u32,
            special_dsp: cmd.dsp.clamp(0, 255) as u32,
            flags: (cmd.flags & 0xfff) as u32,
            sound_num: sound_num as u32,
            ..Default::default()
        };
        let who = self.recipients(&cmd.targets, if level > 0.0 && exclusion_only(&cmd.targets) { Some(origin) } else { None }, &g);
        drop(g);
        for s in who {
            if let Some(c) = self.clients[s].as_mut() {
                c.snd_q.push(info.clone());
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_wave(&mut self, cmd: &SoundCmd, wave: String, channel: i32, volume: f32, pitch: f32, level: f32, stop: bool) {
        let mut g = self.game.lock();
        let wave = if wave.contains("$gender") { g.gender_expand(cmd.entity, &wave) } else { wave };
        let sound_num = g.table_index(TABLE_SOUNDPRECACHE, &wave);
        if sound_num <= 0 {
            return;
        }
        let ch = channel.clamp(0, 7) as u32;
        if stop && cmd.entity > 0 {
            let ent = cmd.entity as usize;
            if let Some(list) = g.loop_sounds.get_mut(&ent) {
                list.retain(|&(s, c)| s != sound_num as u32 || c != ch);
                if list.is_empty() {
                    g.loop_sounds.remove(&ent);
                }
            }
        }
        let origin = cmd.origin.unwrap_or_else(|| g.origin_of(cmd.entity));
        g.sound_seq = (g.sound_seq + 1) & 1023;
        let info = SoundInfo {
            sequence: g.sound_seq,
            entity: cmd.entity.max(0),
            channel: ch,
            origin,
            volume,
            soundlevel: level.clamp(0.0, 511.0) as u32,
            pitch: pitch.clamp(0.0, 255.0) as u32,
            special_dsp: cmd.dsp.clamp(0, 255) as u32,
            flags: (cmd.flags & 0xfff) as u32,
            sound_num: sound_num as u32,
            ..Default::default()
        };
        let who = self.recipients(&cmd.targets, if level > 0.0 && exclusion_only(&cmd.targets) { Some(origin) } else { None }, &g);
        drop(g);
        for s in who {
            if let Some(c) = self.clients[s].as_mut() {
                c.snd_q.push(info.clone());
            }
        }
    }

    pub fn emit_sentence(&mut self, cmd: SoundCmd, index: u32) {
        let mut g = self.game.lock();
        let origin = cmd.origin.unwrap_or_else(|| g.origin_of(cmd.entity));
        g.sound_seq = (g.sound_seq + 1) & 1023;
        let level = cmd.level.clamp(0.0, 511.0);
        let info = SoundInfo {
            sequence: g.sound_seq,
            entity: cmd.entity.max(0),
            channel: if cmd.channel < 0 { 2 } else { cmd.channel.clamp(0, 7) as u32 },
            origin,
            volume: cmd.volume.clamp(0.0, 1.0),
            soundlevel: level as u32,
            pitch: cmd.pitch.clamp(0.0, 255.0) as u32,
            special_dsp: cmd.dsp.clamp(0, 255) as u32,
            flags: (cmd.flags & 0xfff) as u32,
            sound_num: index,
            is_sentence: true,
            ..Default::default()
        };
        let who = self.recipients(&cmd.targets, if level > 0.0 && exclusion_only(&cmd.targets) { Some(origin) } else { None }, &g);
        drop(g);
        for s in who {
            if let Some(c) = self.clients[s].as_mut() {
                c.snd_q.push(info.clone());
            }
        }
    }

    pub fn dispatch_effect(&mut self, cmd: EffectCmd) {
        let mut g = self.game.lock();
        let Some(tbl) = g.named_table("EffectDispatch") else { return };
        let effect_name = g.table_index(tbl, &cmd.name);
        let data = tempent::EffectData {
            origin: cmd.origin,
            start: cmd.start,
            normal: cmd.normal,
            angles: cmd.angles,
            flags: cmd.flags,
            magnitude: cmd.magnitude,
            scale: cmd.scale,
            radius: cmd.radius,
            attachment: cmd.attachment,
            surface_prop: cmd.surface_prop,
            material: cmd.material,
            damage_type: cmd.damage_type,
            hitbox: cmd.hitbox,
            color: cmd.color,
            entindex: cmd.entindex,
            effect_name,
            allow_override: cmd.allow_override,
            ..Default::default()
        };
        let reg = g.world.reg.clone();
        let Some(te) = data.to_tempent(&reg, 0.0) else { return };
        let who = self.recipients(&cmd.targets, if exclusion_only(&cmd.targets) { Some(cmd.origin) } else { None }, &g);
        drop(g);
        let te = std::sync::Arc::new(tempent::SharedTe::new(te));
        for s in who {
            if let Some(c) = self.clients[s].as_mut() {
                c.te_q.push(te.clone());
            }
        }
    }

    pub fn generic_tempent(&mut self, class: &str, props: &[(String, gmod::engine::EVal)], origin: Option<[f32; 3]>, targets: Option<Vec<u32>>) {
        use gmod::engine::EVal;
        let g = self.game.lock();
        let reg = g.world.reg.clone();
        let Some(mut te) = tempent::TempEnt::new(&reg, class) else { return };
        for (name, v) in props {
            let def = &reg.classes[te.class];
            let Some(&pi) = def.index.get(name.as_str()) else {
                if let EVal::Vec(a) = v {
                    te.set_vector(&reg, name, *a);
                }
                continue;
            };
            let p = &def.flat[pi];
            let val = match (p.kind, v) {
                (sendtable::PropType::Int, EVal::Int(i)) => sendtable::Value::Int(*i as i32),
                (sendtable::PropType::Int, EVal::Float(f)) => sendtable::Value::Int(*f as i32),
                (sendtable::PropType::Int, EVal::Bool(b)) => sendtable::Value::Int(*b as i32),
                (sendtable::PropType::Float, EVal::Float(f)) => sendtable::Value::Float(*f as f32),
                (sendtable::PropType::Float, EVal::Int(i)) => sendtable::Value::Float(*i as f32),
                (sendtable::PropType::Vector, EVal::Vec(a)) => sendtable::Value::Vector(*a),
                (sendtable::PropType::String, EVal::Str(s)) => sendtable::Value::String(Box::new(s.as_bytes().to_vec())),
                _ => continue,
            };
            te.values[pi] = val;
        }
        let who = self.recipients(&targets, if targets.is_none() { origin } else { None }, &g);
        drop(g);
        let te = std::sync::Arc::new(tempent::SharedTe::new(te));
        for s in who {
            if let Some(c) = self.clients[s].as_mut() {
                c.te_q.push(te.clone());
            }
        }
    }

    pub fn place_decal(&mut self, name: &str, origin: [f32; 3], start: [f32; 3], entity: i32, targets: Option<Vec<u32>>) {
        let mut g = self.game.lock();
        let material = g.decal_names.get(&name.to_ascii_lowercase()).cloned().unwrap_or_else(|| name.to_string());
        let index = g.table_index(TABLE_DECALPRECACHE, &material);
        let reg = g.world.reg.clone();
        let te = if entity <= 0 {
            tempent::WorldDecal { origin, index }.to_tempent(&reg, 0.0)
        } else {
            tempent::Decal { origin, start, entity, hitbox: 0, index }.to_tempent(&reg, 0.0)
        };
        let Some(te) = te else { return };
        let who = self.recipients(&targets, None, &g);
        drop(g);
        let te = std::sync::Arc::new(tempent::SharedTe::new(te));
        for s in who {
            if let Some(c) = self.clients[s].as_mut() {
                c.te_q.push(te.clone());
            }
        }
    }
}

pub fn decal_defaults() -> Vec<(&'static str, &'static str)> {
    vec![
        ("scorch", "decals/scorch1"),
        ("smallscorch", "decals/smscorch1"),
        ("blood", "decals/blood1"),
        ("yellowblood", "decals/yblood1"),
        ("alienblood", "decals/yblood1"),
        ("antlion.splat", "decals/antlion/shot1"),
        ("bigshot", "decals/bigshot1"),
        ("impact.concrete", "decals/concrete/shot1"),
        ("impact.metal", "decals/metal/shot1"),
        ("impact.wood", "decals/wood/shot1"),
        ("impact.glass", "decals/glass/shot1"),
        ("impact.sand", "decals/sand/shot1"),
        ("impact.antlion", "decals/antlion/shot1"),
        ("impact.bloodyflesh", "decals/flesh/blood1"),
        ("paintsplatblue", "decals/decal_paintsplatterblue001"),
        ("paintsplatgreen", "decals/decal_paintsplattergreen001"),
        ("paintsplatpink", "decals/decal_paintsplatterpink001"),
        ("eye", "decals/eye"),
        ("smile", "decals/smile"),
        ("light", "decals/light"),
        ("noentry", "decals/noentry"),
        ("cross", "decals/cross"),
        ("nought", "decals/nought"),
        ("manhackcut", "decals/manhackcut"),
        ("fadingscorch", "decals/scorchfade"),
        ("redglowfade", "decals/redglowfade"),
    ]
}

impl Server {
    pub fn anim_event(&mut self, idx: usize, event: i32, data: i32) {
        let g = self.game.lock();
        if g.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
            return;
        }
        let reg = g.world.reg.clone();
        let Some(mut te) = tempent::TempEnt::new(&reg, "CTEPlayerAnimEvent") else { return };
        te.set_int(&reg, "m_hPlayer", g.handle(idx) as i32);
        te.set_int(&reg, "m_iEvent", event);
        te.set_int(&reg, "m_nData", data);
        let origin = g.world.get(idx, "m_vecOrigin").map(|_| crate::vehicle::abs_origin(&g.world, idx));
        let who: Vec<usize> = self.recipients(&None, origin, &g).into_iter().filter(|&s| s + 1 != idx).collect();
        drop(g);
        let te = std::sync::Arc::new(tempent::SharedTe::new(te));
        for s in who {
            if let Some(c) = self.clients[s].as_mut() {
                c.te_q.push(te.clone());
            }
        }
    }
}

fn wave_loops(g: &mut Game, wave: &str) -> bool {
    let w = crate::sentence::strip_sound_chars(wave).replace('\\', "/").to_ascii_lowercase();
    if let Some(l) = g.wav_loops.get(&w) {
        return *l;
    }
    let path = if w.starts_with("sound/") { w.clone() } else { format!("sound/{w}") };
    let l = w.ends_with(".wav") && g.vfs.as_ref().and_then(|v| v.read(&path, vfs::PathId::Game)).is_some_and(|b| crate::sentence::wav_loops(&b));
    g.wav_loops.insert(w, l);
    l
}

pub fn flush_sound_stops(server: &mut crate::server::Server) {
    let stops = std::mem::take(&mut server.game.lock().pending_sound_stops);
    if stops.is_empty() {
        return;
    }
    for (ent, ch, snd) in stops {
        let seq = {
            let mut g = server.game.lock();
            g.sound_seq = (g.sound_seq + 1) & 1023;
            g.sound_seq
        };
        let info = SoundInfo { sequence: seq, entity: ent as i32, channel: ch, flags: SND_STOP as u32, sound_num: snd, ..Default::default() };
        for c in server.clients.iter_mut().flatten() {
            c.snd_q.push(info.clone());
        }
    }
}

fn wave_duration(g: &mut Game, wave: &str) -> f32 {
    let w = crate::sentence::strip_sound_chars(wave).replace('\\', "/").to_ascii_lowercase();
    if let Some(d) = g.sound_durations.get(&w) {
        return *d;
    }
    let path = if w.starts_with("sound/") { w.clone() } else { format!("sound/{w}") };
    let d = g.vfs.as_ref().and_then(|v| v.read(&path, vfs::PathId::Game)).and_then(|b| crate::sentence::wav_duration(&b)).unwrap_or(0.0);
    g.sound_durations.insert(w, d);
    d
}

pub fn sound_duration(g: &mut Game, name: &str, ent: i32) -> f32 {
    if let Some(e) = g.sounds.lookup(name) {
        let w = e.waves.first().cloned().unwrap_or_default();
        let w = if w.contains("$gender") { g.gender_expand(ent, &w) } else { w };
        return wave_duration(g, &w);
    }
    if name.starts_with('!') {
        return g.sentences.index(name).map(|i| sentence_length(g, i)).unwrap_or(0.0);
    }
    wave_duration(g, name)
}

pub fn sentence_length(g: &mut Game, idx: usize) -> f32 {
    let Some(s) = g.sentences.list.get(idx) else { return 0.0 };
    if s.length > 0.0 {
        return s.length;
    }
    let words = g.sentences.words(idx);
    let mut total = 0.0;
    for w in words {
        let f = if w.ends_with(".wav") || w.ends_with(".mp3") { w } else { format!("{w}.wav") };
        total += wave_duration(g, &f);
    }
    total
}

pub fn sound_query(g: &mut Game, key: &str) -> Option<gmod::engine::EVal> {
    use gmod::engine::EVal;
    if let Some(n) = key.strip_prefix("snd_duration:") {
        let (name, ent) = match n.rsplit_once('|') {
            Some((a, b)) => (a, b.parse::<i32>().unwrap_or(0)),
            None => (n, 0),
        };
        return Some(EVal::Float(sound_duration(g, name, ent) as f64));
    }
    if let Some(n) = key.strip_prefix("sentence_index:") {
        return Some(EVal::Int(g.sentences.index(n).map(|i| i as i64).unwrap_or(-1)));
    }
    if let Some(n) = key.strip_prefix("sentence_name:") {
        let i = n.parse::<usize>().ok()?;
        return Some(g.sentences.list.get(i).map(|s| EVal::Str(s.name.clone())).unwrap_or(EVal::Nil));
    }
    if let Some(n) = key.strip_prefix("sentence_len:") {
        let i = n.parse::<usize>().ok()?;
        return Some(EVal::Float(sentence_length(g, i) as f64));
    }
    if let Some(n) = key.strip_prefix("sentence_group:") {
        return Some(EVal::Int(g.sentences.group_index(n).map(|i| i as i64).unwrap_or(-1)));
    }
    if let Some(n) = key.strip_prefix("sentence_pick:") {
        return Some(EVal::Int(g.sentences.pick_random(n).map(|i| i as i64).unwrap_or(-1)));
    }
    if let Some(rest) = key.strip_prefix("sentence_seq:") {
        let mut it = rest.splitn(3, ':');
        let name = it.next().unwrap_or("");
        let start = it.next().and_then(|v| v.parse::<i64>().ok()).filter(|v| *v >= 0).map(|v| v as usize);
        let reset = it.next().map(|v| v != "0").unwrap_or(true);
        return Some(EVal::Int(g.sentences.pick_sequential(name, start, reset).map(|i| i as i64).unwrap_or(-1)));
    }
    if let Some(n) = key.strip_prefix("scene_string:") {
        let ti = g.tables.tables.iter().position(|t| t.name == "Scenes")?;
        if let Some(i) = g.tables.tables[ti].find(n) {
            return Some(EVal::Int(i as i64));
        }
        let tick = g.next_stamp();
        return Some(EVal::Int(g.tables.tables[ti].add(n, None, tick).map(|i| i as i64).unwrap_or(-1)));
    }
    if key == "sentence_count" {
        return Some(EVal::Int(g.sentences.list.len() as i64));
    }
    None
}

fn exclusion_only(t: &Option<Vec<u32>>) -> bool {
    t.as_ref().map_or(true, |t| t.iter().all(|v| v & 0x8000_0000 != 0))
}
