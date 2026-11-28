use crate::ctx;
use mlua::{Lua, Table, Value};
use parking_lot::Mutex;
use scene::{Disposition, Runner, Scene, SceneImage};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
struct Store {
    image: Option<Option<Arc<SceneImage>>>,
    scenes: HashMap<String, Option<Arc<Scene>>>,
    by_id: Vec<Arc<Scene>>,
    ids: HashMap<String, u32>,
    runners: HashMap<u32, (Arc<Scene>, Runner)>,
    next_runner: u32,
}

fn store(lua: &Lua) -> mlua::AppDataRef<'_, Mutex<Store>> {
    if lua.app_data_ref::<Mutex<Store>>().is_none() {
        lua.set_app_data(Mutex::new(Store::default()));
    }
    lua.app_data_ref::<Mutex<Store>>().unwrap()
}

fn image(lua: &Lua, st: &mut Store) -> Option<Arc<SceneImage>> {
    if st.image.is_none() {
        let vfs = ctx(lua).shared.lock().vfs.clone();
        let img = vfs.read("scenes/scenes.image", vfs::PathId::Game).and_then(SceneImage::parse).map(Arc::new);
        if let Some(i) = &img {
            tracing::info!("loaded scenes.image ({} scenes)", i.len());
        }
        st.image = Some(img);
    }
    st.image.clone().flatten()
}

fn load(lua: &Lua, name: &str) -> Option<(u32, Arc<Scene>)> {
    let key = scene::normalize_name(name);
    let s = store(lua);
    let mut st = s.lock();
    if let Some(id) = st.ids.get(&key) {
        return Some((*id, st.by_id[*id as usize].clone()));
    }
    if let Some(None) = st.scenes.get(&key) {
        return None;
    }
    let img = image(lua, &mut st);
    let mut sc = img.as_ref().and_then(|i| i.load(&key));
    if sc.is_none() {
        let vfs = ctx(lua).shared.lock().vfs.clone();
        let path = key.replace('\\', "/");
        if let Some(text) = vfs.read(&path, vfs::PathId::Game) {
            sc = scene::parse_vcd(&text, &key);
        }
    }
    match sc {
        Some(sc) => {
            let a = Arc::new(sc);
            let id = st.by_id.len() as u32;
            st.by_id.push(a.clone());
            st.ids.insert(key.clone(), id);
            st.scenes.insert(key, Some(a.clone()));
            Some((id, a))
        }
        None => {
            st.scenes.insert(key, None);
            None
        }
    }
}

fn get(lua: &Lua, id: u32) -> Option<Arc<Scene>> {
    store(lua).lock().by_id.get(id as usize).cloned()
}

fn info(lua: &Lua, id: u32, sc: &Scene) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("id", id)?;
    t.set("file", sc.filename.as_str())?;
    t.set("duration", sc.find_stop_time())?;
    t.set("ignore_phonemes", sc.ignore_phonemes)?;
    t.set("numchannels", sc.channel_count())?;
    let has = lua.create_table()?;
    for k in 0..17u8 {
        let kind = scene::EventType::from_u8(k);
        has.set(kind.name(), sc.has_event_type(kind))?;
    }
    t.set("has", has)?;
    let actors = lua.create_table()?;
    for (i, a) in sc.actors.iter().enumerate() {
        let at = lua.create_table()?;
        at.set("name", a.name.as_str())?;
        at.set("active", a.active)?;
        at.set("numchannels", a.channels.len())?;
        actors.raw_set(i + 1, at)?;
    }
    t.set("actors", actors)?;
    let evs = lua.create_table_with_capacity(sc.events.len(), 0)?;
    for (i, e) in sc.events.iter().enumerate() {
        let et = lua.create_table()?;
        et.set("type", e.kind.name())?;
        et.set("name", e.name.as_str())?;
        et.set("start", e.start)?;
        et.set("end", e.end)?;
        et.set("hasend", e.has_end_time())?;
        et.set("duration", e.duration())?;
        et.set("param", e.params[0].as_str())?;
        et.set("param2", e.params[1].as_str())?;
        et.set("param3", e.params[2].as_str())?;
        et.set("actor", e.actor.map(|a| a as i64 + 1).unwrap_or(0))?;
        et.set("channel", e.channel.map(|c| c as i64).unwrap_or(-1))?;
        et.set("resume", e.resume_condition)?;
        et.set("lockbody", e.lock_body_facing)?;
        et.set("fixedlength", e.fixed_length)?;
        et.set("active", e.active)?;
        et.set("forceshort", e.force_short_movement)?;
        et.set("playoverscript", e.play_over_script)?;
        et.set("distance", e.distance_to_target)?;
        et.set("loopcount", e.loop_count)?;
        et.set("gestureduration", e.gesture_sequence_duration())?;
        et.set("cctype", e.cc_type)?;
        et.set("cctoken", e.cc_token.as_str())?;
        et.set("ntracks", e.tracks.len())?;
        if !e.tracks.is_empty() {
            let tr = lua.create_table()?;
            for (k, track) in e.tracks.iter().enumerate() {
                let tt = lua.create_table()?;
                tt.set("name", track.name.as_str())?;
                tt.set("active", track.active)?;
                tt.set("combo", track.combo)?;
                tt.set("min", track.min)?;
                tt.set("max", track.max)?;
                tr.raw_set(k + 1, tt)?;
            }
            et.set("tracks", tr)?;
        }
        for ty in 0..2 {
            if !e.abs_tags[ty].is_empty() {
                let tags = lua.create_table()?;
                for (k, tg) in e.abs_tags[ty].iter().enumerate() {
                    let tt = lua.create_table()?;
                    tt.set("name", tg.name.as_str())?;
                    tt.set("p", tg.percentage)?;
                    tags.raw_set(k + 1, tt)?;
                }
                et.set(if ty == 0 { "playbacktags" } else { "originaltags" }, tags)?;
            }
        }
        evs.raw_set(i + 1, et)?;
    }
    t.set("events", evs)?;
    Ok(t)
}

fn disp_name(d: Disposition) -> &'static str {
    match d {
        Disposition::Start => "start",
        Disposition::StartResume => "start",
        Disposition::Continue => "process",
        Disposition::Stop => "end",
    }
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    if lua.app_data_ref::<Mutex<Store>>().is_none() {
        lua.set_app_data(Mutex::new(Store::default()));
    }
    let t = lua.create_table()?;
    t.set(
        "load",
        lua.create_function(|lua, name: String| {
            let Some((id, sc)) = load(lua, &name) else { return Ok(Value::Nil) };
            Ok(Value::Table(info(lua, id, &sc)?))
        })?,
    )?;
    t.set(
        "exists",
        lua.create_function(|lua, name: String| {
            let key = scene::normalize_name(&name);
            let s = store(lua);
            let mut st = s.lock();
            if st.ids.contains_key(&key) {
                return Ok(true);
            }
            let img = image(lua, &mut st);
            if img.as_ref().is_some_and(|i| i.contains(&key)) {
                return Ok(true);
            }
            drop(st);
            let vfs = ctx(lua).shared.lock().vfs.clone();
            Ok(vfs.exists(&key.replace('\\', "/"), vfs::PathId::Game))
        })?,
    )?;
    t.set(
        "duration",
        lua.create_function(|lua, name: String| {
            let key = scene::normalize_name(&name);
            let summary = {
                let s = store(lua);
                let mut st = s.lock();
                let img = image(lua, &mut st);
                img.and_then(|i| i.summary(&key))
            };
            if let Some(sm) = summary {
                return Ok(sm.msecs as f64 * 0.001);
            }
            Ok(load(lua, &name).map(|(_, s)| s.find_stop_time() as f64).unwrap_or(0.0))
        })?,
    )?;
    t.set(
        "sounds",
        lua.create_function(|lua, name: String| {
            let key = scene::normalize_name(&name);
            let s = store(lua);
            let mut st = s.lock();
            let img = image(lua, &mut st);
            let list = img.and_then(|i| i.summary(&key)).map(|s| s.sounds).unwrap_or_default();
            drop(st);
            lua.create_sequence_from(list)
        })?,
    )?;
    t.set(
        "intensity",
        lua.create_function(|lua, (id, ev, time): (u32, usize, f32)| Ok(get(lua, id).map(|s| s.event_intensity(ev.saturating_sub(1), time)).unwrap_or(0.0)))?,
    )?;
    t.set(
        "track",
        lua.create_function(|lua, (id, ev, track, time, side): (u32, usize, usize, f32, Option<usize>)| {
            Ok(get(lua, id).and_then(|s| s.events.get(ev.saturating_sub(1)).map(|e| e.track_intensity(track.saturating_sub(1), time, side.unwrap_or(0)))).unwrap_or(0.0))
        })?,
    )?;
    t.set(
        "gesture_cycle",
        lua.create_function(|lua, (id, ev, t): (u32, usize, f32)| Ok(get(lua, id).and_then(|s| s.events.get(ev.saturating_sub(1)).map(|e| e.original_from_playback(t))).unwrap_or(t)))?,
    )?;
    t.set(
        "runner",
        lua.create_function(|lua, id: u32| {
            let Some(sc) = get(lua, id) else { return Ok(Value::Nil) };
            let s = store(lua);
            let mut st = s.lock();
            st.next_runner += 1;
            let rid = st.next_runner;
            let r = Runner::new(&sc);
            st.runners.insert(rid, (sc, r));
            Ok(Value::Integer(rid as i64))
        })?,
    )?;
    t.set(
        "free",
        lua.create_function(|lua, rid: u32| {
            store(lua).lock().runners.remove(&rid);
            Ok(())
        })?,
    )?;
    t.set(
        "reset",
        lua.create_function(|lua, rid: u32| {
            let s = store(lua);
            let mut st = s.lock();
            if let Some((sc, r)) = st.runners.get_mut(&rid) {
                let sc = sc.clone();
                r.reset(&sc, true, 0.0, 0.0);
            }
            Ok(())
        })?,
    )?;
    t.set(
        "think",
        lua.create_function(|lua, (rid, curtime, latency): (u32, f32, Option<f32>)| {
            let s = store(lua);
            let mut st = s.lock();
            let Some((sc, r)) = st.runners.get_mut(&rid) else { return Ok(Value::Nil) };
            let sc = sc.clone();
            r.latency = latency.unwrap_or(0.0);
            r.looped = None;
            let mut acts: Vec<(Disposition, usize, f32)> = Vec::new();
            r.think(&sc, curtime, &mut |_, a| acts.push((a.disposition, a.event, a.time)));
            let looped = r.looped;
            let time = r.current_time;
            let finished = r.finished();
            drop(st);
            let out = lua.create_table()?;
            let list = lua.create_table_with_capacity(acts.len(), 0)?;
            for (k, (d, e, t)) in acts.into_iter().enumerate() {
                let a = lua.create_table()?;
                a.raw_set(1, disp_name(d))?;
                a.raw_set(2, e + 1)?;
                a.raw_set(3, t)?;
                a.raw_set(4, d == Disposition::StartResume)?;
                list.raw_set(k + 1, a)?;
            }
            out.set("actions", list)?;
            out.set("time", time)?;
            out.set("finished", finished)?;
            if let Some(l) = looped {
                out.set("looped", l)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    t.set(
        "resume",
        lua.create_function(|lua, rid: u32| {
            let s = store(lua);
            let mut st = s.lock();
            let Some((sc, r)) = st.runners.get_mut(&rid) else { return Ok(Value::Nil) };
            let sc = sc.clone();
            let mut acts = Vec::new();
            r.resume(&sc, &mut |_, a| acts.push(a.event + 1));
            drop(st);
            Ok(Value::Table(lua.create_sequence_from(acts)?))
        })?,
    )?;
    t.set(
        "resume_conditions",
        lua.create_function(|lua, rid: u32| {
            let s = store(lua);
            let st = s.lock();
            let list: Vec<usize> = st.runners.get(&rid).map(|(_, r)| r.active_resume_conditions().iter().map(|e| e + 1).collect()).unwrap_or_default();
            drop(st);
            lua.create_sequence_from(list)
        })?,
    )?;
    t.set(
        "processing",
        lua.create_function(|lua, rid: u32| {
            let s = store(lua);
            let st = s.lock();
            let list: Vec<usize> = st.runners.get(&rid).map(|(_, r)| r.processing_events().iter().map(|e| e + 1).collect()).unwrap_or_default();
            drop(st);
            lua.create_sequence_from(list)
        })?,
    )?;
    t.set(
        "set_time",
        lua.create_function(|lua, (rid, time): (u32, f32)| {
            if let Some((_, r)) = store(lua).lock().runners.get_mut(&rid) {
                r.set_time(time);
            }
            Ok(())
        })?,
    )?;
    t.set(
        "time",
        lua.create_function(|lua, rid: u32| Ok(store(lua).lock().runners.get(&rid).map(|(_, r)| r.current_time).unwrap_or(0.0)))?,
    )?;
    crate::ienv(&lua).set("__lemni_scene", t)?;
    Ok(())
}
