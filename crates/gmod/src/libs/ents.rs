use crate::engine::{EVal, EngineCmd, Target};
use crate::{ctx, Runtime};
use mlua::{Lua, MultiValue, Table, Value};

fn eval_to_lua(lua: &Lua, v: EVal) -> mlua::Result<MultiValue> {
    Ok(match v {
        EVal::Nil => MultiValue::new(),
        EVal::Bool(b) => MultiValue::from_vec(vec![Value::Boolean(b)]),
        EVal::Int(i) => MultiValue::from_vec(vec![Value::Integer(i)]),
        EVal::Float(f) => MultiValue::from_vec(vec![Value::Number(f)]),
        EVal::Vec(v) => MultiValue::from_vec(vec![Value::Number(v[0] as f64), Value::Number(v[1] as f64), Value::Number(v[2] as f64)]),
        EVal::Str(s) => MultiValue::from_vec(vec![Value::String(lua.create_string(&s)?)]),
    })
}

fn target_from(v: &Value) -> Target {
    match v {
        Value::Integer(i) if *i >= 0 => Target::Player(*i as u32),
        Value::Number(n) if *n >= 0.0 => Target::Player(*n as u32),
        Value::Table(t) => Target::Players(t.clone().sequence_values::<f64>().flatten().map(|x| x as u32).collect()),
        _ => Target::All,
    }
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    let e = lua.create_table()?;

    e.set(
        "info",
        lua.create_function(|lua, idx: u32| {
            let c = ctx(lua);
            let r = c.engine.lock().entity(idx);
            Ok(match r {
                Some((s, cls)) => MultiValue::from_vec(vec![Value::Integer(s as i64), Value::String(lua.create_string(&cls)?)]),
                None => MultiValue::new(),
            })
        })?,
    )?;
    e.set("serial", lua.create_function(|lua, idx: u32| Ok(ctx(lua).engine.lock().serial(idx)))?)?;
    e.set("serial_ptr", lua.create_function(|lua, ()| Ok(ctx(lua).engine.lock().serial_table() as f64))?)?;
    e.set("ents_gen", lua.create_function(|lua, ()| Ok(ctx(lua).engine.lock().ents_gen() as f64))?)?;
    e.set("ents_gen_ptr", lua.create_function(|lua, ()| Ok(ctx(lua).engine.lock().ents_gen_ptr() as f64))?)?;
    e.set("hot_ptr", lua.create_function(|lua, ()| Ok(ctx(lua).engine.lock().hot_table() as f64))?)?;
    e.set("pos_ptr", lua.create_function(|lua, ()| Ok(ctx(lua).engine.lock().pos_table() as f64))?)?;
    e.set(
        "dynvel",
        lua.create_function(|lua, i: i64| {
            let v = if i > 0 { ctx(lua).engine.lock().dyn_velocity(i as usize) } else { None };
            Ok(match v {
                Some(v) => (Some(v[0] as f64), Some(v[1] as f64), Some(v[2] as f64)),
                None => (None, None, None),
            })
        })?,
    )?;
    e.set("physvalid", lua.create_function(|lua, i: i64| Ok(i >= 0 && ctx(lua).engine.lock().phys_valid(i as usize)))?)?;
    e.set(
        "physvel",
        lua.create_function(|lua, (i, b): (i64, Option<i64>)| {
            let v = if i >= 0 { ctx(lua).engine.lock().phys_vel(i as usize, b.unwrap_or(0).max(0) as usize) } else { [0.0; 3] };
            Ok((v[0] as f64, v[1] as f64, v[2] as f64))
        })?,
    )?;
    e.set("keyid", lua.create_function(|_, name: String| Ok(crate::ffiapi::key_id(&name)))?)?;
    e.set("propstat", crate::env_flag("LEMNI_PROPSTAT"))?;
    e.set("mreg", lua.create_function(|lua, name: String| Ok(ctx(lua).engine.lock().mirror_register(&name)))?)?;
    e.set(
        "mptrs",
        lua.create_function(|lua, ()| {
            let (a, b) = ctx(lua).engine.lock().mirror_ptrs();
            Ok((a as f64, b as f64))
        })?,
    )?;
    e.set("ang_ptr", lua.create_function(|lua, ()| Ok(ctx(lua).engine.lock().ang_table() as f64))?)?;
    e.set("hotf_ptr", lua.create_function(|lua, ()| Ok(ctx(lua).engine.lock().hotf_table() as f64))?)?;
    e.set(
        "list",
        lua.create_function(|lua, ()| {
            let c = ctx(lua);
            let list = c.engine.lock().entities();
            let t = lua.create_table_with_capacity(list.len() * 3, 0)?;
            let mut i = 1;
            for (idx, serial, class) in list {
                t.raw_set(i, idx)?;
                t.raw_set(i + 1, serial)?;
                t.raw_set(i + 2, class)?;
                i += 3;
            }
            Ok(t)
        })?,
    )?;
    e.set(
        "get",
        lua.create_function(|lua, (idx, key): (u32, mlua::String)| {
            let c = ctx(lua);
            let k = key.to_str()?;
            pstat("get", &k);
            let v = c.engine.lock().get(idx, &k);
            eval_to_lua(lua, v)
        })?,
    )?;
    e.set(
        "pos",
        lua.create_function(|lua, idx: u32| {
            let c = ctx(lua);
            let o = c.engine.lock().origin(idx);
            match o {
                Some(p) => Ok((Some(p[0] as f64), Some(p[1] as f64), Some(p[2] as f64))),
                None => match c.engine.lock().get(idx, "origin") {
                    EVal::Vec(p) => Ok((Some(p[0] as f64), Some(p[1] as f64), Some(p[2] as f64))),
                    _ => Ok((None, None, None)),
                },
            }
        })?,
    )?;
    e.set(
        "setnum",
        lua.create_function(|lua, (idx, key, v): (u32, mlua::String, f64)| {
            let c = ctx(lua);
            let k = key.to_str()?;
            pstat("setnum", &k);
            let r = c.engine.lock().set(idx, &k, EVal::Float(v));
            Ok(r)
        })?,
    )?;
    e.set(
        "setint",
        lua.create_function(|lua, (idx, key, v): (u32, mlua::String, f64)| {
            let c = ctx(lua);
            let k = key.to_str()?;
            pstat("setint", &k);
            let v = if v.is_finite() && v.abs() < 9.2e18 { v.trunc() as i64 } else { i32::MIN as i64 };
            let r = c.engine.lock().set(idx, &k, EVal::Int(v));
            Ok(r)
        })?,
    )?;
    e.set(
        "setvec",
        lua.create_function(|lua, (idx, key, x, y, z): (u32, String, f32, f32, f32)| {
            let c = ctx(lua);
            pstat("setvec", &key);
            let r = c.engine.lock().set(idx, &key, EVal::Vec([x, y, z]));
            Ok(r)
        })?,
    )?;
    e.set(
        "setstr",
        lua.create_function(|lua, (idx, key, v): (u32, String, String)| {
            let c = ctx(lua);
            let r = c.engine.lock().set(idx, &key, EVal::Str(v));
            Ok(r)
        })?,
    )?;
    e.set(
        "setbool",
        lua.create_function(|lua, (idx, key, v): (u32, String, bool)| {
            let c = ctx(lua);
            let r = c.engine.lock().set(idx, &key, EVal::Bool(v));
            Ok(r)
        })?,
    )?;
    e.set(
        "create",
        lua.create_function(|lua, (class, server_class, script): (String, Option<String>, Option<String>)| {
            let c = ctx(lua);
            let (name_id, fresh) = {
                let sh = c.shared.lock();
                match sh.peek_string(&class) {
                    Some(id) => (id, false),
                    None if sh.net_strings.len() < 4096 => (sh.net_strings.len() as u16, true),
                    None => (0, false),
                }
            };
            let r = c.engine.lock().create(&class, server_class.as_deref(), script.as_deref(), name_id);
            if fresh {
                if let Some((i, _)) = r {
                    if i < 8192 && c.engine.lock().networked(i) && !matches!(class.as_str(), "beam" | "spotlight_end" | "point_spotlight" | "keyframe_rope" | "physgun_beam" | "env_sprite" | "instanced_scripted_scene") {
                        let mut sh = c.shared.lock();
                        let id = sh.pool_string(&class);
                        if id != name_id {
                            drop(sh);
                            let _ = c.engine.lock().set(i, "m_RealClassName", EVal::Int(id as i64));
                        }
                    }
                }
            }
            Ok(match r {
                Some((i, s)) => MultiValue::from_vec(vec![Value::Integer(i as i64), Value::Integer(s as i64)]),
                None => MultiValue::new(),
            })
        })?,
    )?;
    fn tvec(t: &Table, k: &str) -> Option<[f32; 3]> {
        let v: Table = t.get(k).ok()?;
        Some([v.raw_get::<f64>(1).unwrap_or(0.0) as f32, v.raw_get::<f64>(2).unwrap_or(0.0) as f32, v.raw_get::<f64>(3).unwrap_or(0.0) as f32])
    }
    fn ttargets(t: &Table) -> Option<Vec<u32>> {
        let v: Table = t.get("targets").ok()?;
        Some(v.sequence_values::<f64>().flatten().map(|x| x as u32).collect())
    }
    e.set(
        "sound",
        lua.create_function(|lua, t: Table| {
            let cmd = crate::engine::SoundCmd {
                name: t.get("name").unwrap_or_default(),
                entity: t.get("entity").unwrap_or(0),
                origin: tvec(&t, "origin"),
                level: t.get("level").unwrap_or(75.0),
                pitch: t.get("pitch").unwrap_or(100.0),
                volume: t.get("volume").unwrap_or(1.0),
                channel: t.get("channel").unwrap_or(-1),
                flags: t.get("flags").unwrap_or(0),
                dsp: t.get("dsp").unwrap_or(0),
                targets: ttargets(&t),
                patch: t.get("patch").unwrap_or(false),
            };
            ctx(lua).engine.lock().command(EngineCmd::Sound(cmd));
            Ok(())
        })?,
    )?;
    e.set("lemni_version", lua.create_function(|_, ()| Ok(crate::native::api::version()))?)?;
    e.set(
        "lemni_traffic",
        lua.create_function(|_, slot: usize| {
            let t = crate::native::api::HOST.get().and_then(|h| (h.traffic)(slot.saturating_sub(1)));
            Ok(t.map(|t| vec![t[0] as f64, t[1] as f64, t[2] as f64, t[3] as f64]).map(mlua::Variadic::from_iter).unwrap_or_default())
        })?,
    )?;
    e.set(
        "lemni_stream",
        lua.create_function(|_, (idx, d): (usize, f32)| Ok(d.is_finite() && crate::native::api::HOST.get().is_some_and(|h| (h.stream_policy)(idx, d))))?,
    )?;
    e.set(
        "lemni_voice_set",
        lua.create_function(|_, (l, t, lv): (usize, usize, i32)| Ok(l >= 1 && t >= 1 && crate::native::api::HOST.get().is_some_and(|h| (h.voice_set_level)(l - 1, t - 1, lv.clamp(-1, 6)))))?,
    )?;
    e.set(
        "lemni_voice_get",
        lua.create_function(|_, (l, t): (usize, usize)| Ok(if l >= 1 && t >= 1 { crate::native::api::HOST.get().map(|h| (h.voice_get_level)(l - 1, t - 1)).unwrap_or(0) } else { 0 }))?,
    )?;
    e.set(
        "lemni_acoustic_loss",
        lua.create_function(|_, (a0, a1, a2, b0, b1, b2): (f32, f32, f32, f32, f32, f32)| {
            let a = [a0, a1, a2, b0, b1, b2];
            if !a.iter().all(|x| x.is_finite()) {
                return Ok(None);
            }
            Ok(crate::native::api::HOST.get().and_then(|h| (h.acoustic_loss)([a[0], a[1], a[2]], [a[3], a[4], a[5]])))
        })?,
    )?;
    e.set(
        "addon_of",
        lua.create_function(|lua, p: String| {
            let v = ctx(lua).shared.lock().vfs.clone();
            Ok(v.locate(&p, vfs::PathId::Game).and_then(|(m, _)| matches!(m.tag, vfs::Tag::Addon | vfs::Tag::Workshop).then(|| m.name.clone())))
        })?,
    )?;
    e.set(
        "effect",
        lua.create_function(|lua, t: Table| {
            let cmd = crate::engine::EffectCmd {
                name: t.get("name").unwrap_or_default(),
                origin: tvec(&t, "origin").unwrap_or([0.0; 3]),
                start: tvec(&t, "start").unwrap_or([0.0; 3]),
                normal: tvec(&t, "normal").unwrap_or([0.0; 3]),
                angles: tvec(&t, "angles").unwrap_or([0.0; 3]),
                flags: t.get("flags").unwrap_or(0),
                magnitude: t.get("magnitude").unwrap_or(0.0),
                scale: t.get("scale").unwrap_or(0.0),
                radius: t.get("radius").unwrap_or(0.0),
                attachment: t.get("attachment").unwrap_or(0),
                entindex: t.get("entindex").unwrap_or(0),
                surface_prop: t.get("surfaceprop").unwrap_or(0),
                material: t.get("material").unwrap_or(0),
                damage_type: t.get("damagetype").unwrap_or(0),
                hitbox: t.get("hitbox").unwrap_or(0),
                color: t.get("color").unwrap_or(0),
                allow_override: t.get("allowoverride").unwrap_or(false),
                targets: ttargets(&t),
            };
            ctx(lua).engine.lock().command(EngineCmd::Effect(cmd));
            Ok(())
        })?,
    )?;
    e.set(
        "effect_n",
        lua.create_function(|lua, a: MultiValue| {
            let v: Vec<Value> = a.into_iter().collect();
            let f = |k: usize| -> f32 {
                match v.get(k) {
                    Some(Value::Number(n)) => *n as f32,
                    Some(Value::Integer(n)) => *n as f32,
                    _ => 0.0,
                }
            };
            let n = |k: usize| -> i32 {
                match v.get(k) {
                    Some(Value::Number(x)) => *x as i32,
                    Some(Value::Integer(x)) => *x as i32,
                    _ => 0,
                }
            };
            let name = match v.first() {
                Some(Value::String(s)) => s.to_string_lossy(),
                _ => String::new(),
            };
            let targets = match v.get(25) {
                Some(Value::Table(t)) => Some(t.sequence_values::<f64>().flatten().map(|x| x as u32).collect()),
                _ => None,
            };
            let cmd = crate::engine::EffectCmd {
                name,
                origin: [f(1), f(2), f(3)],
                start: [f(4), f(5), f(6)],
                normal: [f(7), f(8), f(9)],
                angles: [f(10), f(11), f(12)],
                flags: n(13),
                magnitude: f(14),
                scale: f(15),
                radius: f(16),
                attachment: n(17),
                entindex: n(18),
                surface_prop: n(19),
                material: n(20),
                damage_type: n(21),
                hitbox: n(22),
                color: n(23),
                allow_override: matches!(v.get(24), Some(Value::Boolean(true))),
                targets,
            };
            ctx(lua).engine.lock().command(EngineCmd::Effect(cmd));
            Ok(())
        })?,
    )?;
    e.set(
        "decal",
        lua.create_function(|lua, t: Table| {
            let name: String = t.get("name").unwrap_or_default();
            let cmd = EngineCmd::Decal { name, origin: tvec(&t, "origin").unwrap_or([0.0; 3]), start: tvec(&t, "start").unwrap_or([0.0; 3]), entity: t.get("entity").unwrap_or(0), targets: ttargets(&t) };
            ctx(lua).engine.lock().command(cmd);
            Ok(())
        })?,
    )?;
    e.set(
        "soundadd",
        lua.create_function(|lua, t: Table| {
            let range = |k: &str, d: f32| -> (f32, f32) {
                match t.get::<Value>(k) {
                    Ok(Value::Table(r)) => {
                        let a = r.raw_get::<f64>(1).unwrap_or(d as f64) as f32;
                        let b = r.raw_get::<f64>(2).unwrap_or(a as f64) as f32;
                        (a, b)
                    }
                    Ok(Value::Number(n)) => (n as f32, n as f32),
                    Ok(Value::Integer(n)) => (n as f32, n as f32),
                    _ => (d, d),
                }
            };
            let waves: Vec<String> = match t.get::<Value>("sound") {
                Ok(Value::Table(w)) => w.sequence_values::<String>().flatten().collect(),
                Ok(Value::String(w)) => vec![w.to_string_lossy()],
                _ => Vec::new(),
            };
            let def = crate::engine::SoundDef {
                name: t.get("name").unwrap_or_default(),
                channel: t.get("channel").unwrap_or(0),
                volume: range("volume", 1.0),
                pitch: range("pitch", 100.0),
                level: range("level", 75.0),
                waves,
            };
            if !def.name.is_empty() {
                ctx(lua).engine.lock().command(EngineCmd::SoundAdd(def));
            }
            Ok(())
        })?,
    )?;
    e.set(
        "soundprops",
        lua.create_function(|lua, name: String| {
            let Some(d) = ctx(lua).engine.lock().sound_props(&name) else { return Ok(Value::Nil) };
            let t = lua.create_table()?;
            t.set("name", d.name)?;
            t.set("channel", d.channel)?;
            t.set("volume", if d.volume.0 == d.volume.1 { Value::Number(d.volume.0 as f64) } else { Value::Table(lua.create_sequence_from([d.volume.0, d.volume.1])?) })?;
            t.set("pitch", if d.pitch.0 == d.pitch.1 { Value::Number(d.pitch.0 as f64) } else { Value::Table(lua.create_sequence_from([d.pitch.0, d.pitch.1])?) })?;
            t.set("level", d.level.0)?;
            t.set("sound", if d.waves.len() == 1 { Value::String(lua.create_string(&d.waves[0])?) } else { Value::Table(lua.create_sequence_from(d.waves)?) })?;
            Ok(Value::Table(t))
        })?,
    )?;
    e.set(
        "constraint",
        lua.create_function(|lua, (cidx, kind, a, b, args): (u32, String, u32, u32, Vec<f32>)| Ok(ctx(lua).engine.lock().constraint(cidx, &kind, a, b, &args)))?,
    )?;
    e.set(
        "soundres",
        lua.create_function(|lua, (name, level, pitch, volume, channel): (String, f32, f32, f32, i32)| {
            let r = ctx(lua).engine.lock().sound_resolve(&name, level, pitch, volume, channel);
            Ok(match r {
                Some((w, ch, vol, pit, lvl)) => mlua::MultiValue::from_vec(vec![mlua::Value::String(lua.create_string(&w)?), mlua::Value::Integer(ch as i64), mlua::Value::Number(vol as f64), mlua::Value::Number(pit as f64), mlua::Value::Number(lvl as f64)]),
                None => mlua::MultiValue::new(),
            })
        })?,
    )?;
    e.set(
        "findents",
        lua.create_function(|lua, (kind, args): (u32, mlua::Variadic<f64>)| {
            let out = ctx(lua).engine.lock().find_ents(kind, &args);
            let t = lua.create_table_with_capacity(out.len(), 0)?;
            for (i, v) in out.iter().enumerate() {
                t.raw_set(i + 1, *v)?;
            }
            Ok(t)
        })?,
    )?;
    e.set(
        "animop",
        lua.create_function(|lua, (index, op, args): (u32, u32, mlua::Variadic<f64>)| {
            let out = ctx(lua).engine.lock().anim_op(index, op, &args);
            Ok(mlua::MultiValue::from_vec(out.into_iter().map(mlua::Value::Number).collect()))
        })?,
    )?;
    e.set(
        "animevent",
        lua.create_function(|lua, (index, event, data): (u32, i32, i32)| {
            ctx(lua).engine.lock().command(EngineCmd::AnimEvent { index, event, data });
            Ok(())
        })?,
    )?;
    e.set(
        "soundlist",
        lua.create_function(|lua, ()| {
            let l = ctx(lua).engine.lock().sound_list();
            lua.create_sequence_from(l)
        })?,
    )?;
    e.set(
        "trace",
        lua.create_function(|lua, (v, mask, filter, flags): (Table, i32, Option<Table>, Option<i32>)| {
            let c = ctx(lua);
            let n = |i: usize| -> f32 { v.raw_get::<f64>(i).unwrap_or(0.0) as f32 };
            let q = crate::engine::TraceQuery { collision_group: 0,
                start: [n(1), n(2), n(3)],
                end: [n(4), n(5), n(6)],
                mins: [n(7), n(8), n(9)],
                maxs: [n(10), n(11), n(12)],
                mask,
                filter: filter.map(|f| f.sequence_values::<f64>().flatten().map(|x| x as u32).collect()).unwrap_or_default(),
                ignore_world: flags.unwrap_or(0) & 1 != 0,
                world_only: flags.unwrap_or(0) & 2 != 0,
            };
            let h = c.engine.lock().trace(&q);
            let t = lua.create_table()?;
            t.raw_set(1, h.fraction)?;
            t.raw_set(2, h.endpos[0])?;
            t.raw_set(3, h.endpos[1])?;
            t.raw_set(4, h.endpos[2])?;
            t.raw_set(5, h.normal[0])?;
            t.raw_set(6, h.normal[1])?;
            t.raw_set(7, h.normal[2])?;
            t.raw_set(8, h.entity)?;
            t.raw_set(9, h.startsolid)?;
            t.raw_set(10, h.allsolid)?;
            t.raw_set(11, h.contents)?;
            t.raw_set(12, h.surface_flags)?;
            t.raw_set(13, &*h.texture)?;
            t.raw_set(14, h.hitgroup)?;
            t.raw_set(15, h.surface_props)?;
            t.raw_set(16, h.game_material)?;
            t.raw_set(17, h.physics_bone)?;
            t.raw_set(18, h.hitbox)?;
            t.raw_set(19, h.hitbox_tested)?;
            Ok(t)
        })?,
    )?;
    e.set("ffifn", crate::ffiapi::table(lua)?)?;
    e.set("pointcontents", lua.create_function(|lua, (x, y, z): (f32, f32, f32)| Ok(ctx(lua).engine.lock().point_contents([x, y, z])))?)?;
    e.set("tracebuf_ptr", lua.create_function(|_, ()| Ok(TRACE_BUF.as_ptr() as usize as f64))?)?;
    e.set(
        "trace_n",
        lua.create_function(|lua, a: (f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, i32, Value, Option<i32>)| {
            let c = ctx(lua);
            let flags = a.14.unwrap_or(0);
            let q = crate::engine::TraceQuery { collision_group: (flags >> 8) & 0xff,
                start: [a.0, a.1, a.2],
                end: [a.3, a.4, a.5],
                mins: [a.6, a.7, a.8],
                maxs: [a.9, a.10, a.11],
                mask: a.12,
                filter: match a.13 {
                    Value::Integer(i) if i >= 0 => vec![i as u32],
                    Value::Number(n) if n >= 0.0 => vec![n as u32],
                    Value::Table(f) => f.sequence_values::<f64>().flatten().map(|x| x as u32).collect(),
                    _ => Vec::new(),
                },
                ignore_world: flags & 1 != 0,
                world_only: flags & 2 != 0,
            };
            let h = c.engine.lock().trace(&q);
            let bits = (h.startsolid as i32) | ((h.allsolid as i32) << 1) | ((h.hitbox_tested as i32) << 2);
            let pbhb = h.physics_bone.max(0) as f64 * 65536.0 + h.hitbox.max(0) as f64;
            let tex = lua.create_string(h.texture.as_bytes())?;
            let v: Vec<Value> = vec![Value::Number(h.fraction as f64), Value::Number(h.endpos[0] as f64), Value::Number(h.endpos[1] as f64), Value::Number(h.endpos[2] as f64), Value::Number(h.normal[0] as f64), Value::Number(h.normal[1] as f64), Value::Number(h.normal[2] as f64), Value::Integer(h.entity as _), Value::Integer(bits as _), Value::Integer(h.contents as _), Value::Integer(h.surface_flags as _), Value::String(tex), Value::Integer(h.hitgroup as _), Value::Integer(h.surface_props as _), Value::Integer(h.game_material as _), Value::Number(pbhb), Value::Number(h.fraction_left_solid as f64)];
            Ok(mlua::MultiValue::from_vec(v))
        })?,
    )?;
    e.set(
        "trace_fast",
        lua.create_function(|lua, (mask, filter, flags): (i32, Value, Option<i32>)| {
            use std::sync::atomic::Ordering::Relaxed;
            let c = ctx(lua);
            let n = |i: usize| -> f32 { f64::from_bits(TRACE_BUF[i].load(Relaxed)) as f32 };
            let q = crate::engine::TraceQuery { collision_group: 0,
                start: [n(0), n(1), n(2)],
                end: [n(3), n(4), n(5)],
                mins: [n(6), n(7), n(8)],
                maxs: [n(9), n(10), n(11)],
                mask,
                filter: match filter {
                    Value::Integer(i) if i >= 0 => vec![i as u32],
                    Value::Number(n) if n >= 0.0 => vec![n as u32],
                    Value::Table(f) => f.sequence_values::<f64>().flatten().map(|x| x as u32).collect(),
                    _ => Vec::new(),
                },
                ignore_world: flags.unwrap_or(0) & 1 != 0,
                world_only: flags.unwrap_or(0) & 2 != 0,
            };
            let h = c.engine.lock().trace(&q);
            let put = |i: usize, v: f64| TRACE_BUF[i].store(v.to_bits(), Relaxed);
            let b = |x: bool| if x { 1.0 } else { 0.0 };
            put(20, h.fraction as f64);
            put(21, h.endpos[0] as f64);
            put(22, h.endpos[1] as f64);
            put(23, h.endpos[2] as f64);
            put(24, h.normal[0] as f64);
            put(25, h.normal[1] as f64);
            put(26, h.normal[2] as f64);
            put(27, h.entity as f64);
            put(28, b(h.startsolid));
            put(29, b(h.allsolid));
            put(30, h.contents as f64);
            put(31, h.surface_flags as f64);
            put(33, h.hitgroup as f64);
            put(34, h.surface_props as f64);
            put(35, h.game_material as f64);
            put(36, h.physics_bone as f64);
            put(37, h.hitbox as f64);
            put(38, b(h.hitbox_tested));
            Ok(h.texture.to_string())
        })?,
    )?;
    e.set(
        "remove",
        lua.create_function(|lua, idx: u32| {
            ctx(lua).engine.lock().remove(idx);
            Ok(())
        })?,
    )?;
    e.set(
        "players",
        lua.create_function(|lua, ()| {
            let c = ctx(lua);
            let ps = c.engine.lock().player_indices();
            let t = lua.create_table_with_capacity(ps.len(), 0)?;
            for (i, p) in ps.iter().enumerate() {
                t.raw_set(i + 1, *p)?;
            }
            Ok(t)
        })?,
    )?;
    e.set(
        "pinfo",
        lua.create_function(|lua, idx: u32| {
            let c = ctx(lua);
            fn dec(mut v: u64, buf: &mut [u8; 20]) -> &[u8] {
                let mut i = 20;
                loop {
                    i -= 1;
                    buf[i] = b'0' + (v % 10) as u8;
                    v /= 10;
                    if v == 0 {
                        break;
                    }
                }
                &buf[i..]
            }
            let mut out: mlua::Result<MultiValue> = Ok(MultiValue::new());
            c.engine.lock().with_player(idx, &mut |p| {
                let mut b1 = [0u8; 20];
                let mut b2 = [0u8; 20];
                let r = (|| {
                    Ok(MultiValue::from_vec(vec![
                        Value::String(lua.create_string(&p.name)?),
                        Value::String(lua.create_string(dec(p.steam_id64, &mut b1))?),
                        Value::Integer(p.user_id as i64),
                        Value::String(lua.create_string(&p.address)?),
                        Value::Boolean(p.bot),
                        Value::Integer(p.ping as i64),
                        Value::Number(p.connect_time),
                        Value::Integer(p.signon as i64),
                        Value::Boolean(p.authed),
                        Value::String(lua.create_string(dec(p.owner_steam_id64, &mut b2))?),
                    ]))
                })();
                out = r;
            });
            out
        })?,
    )?;
    e.set(
        "cvar",
        lua.create_function(|lua, (idx, name): (u32, String)| {
            let c = ctx(lua);
            let v = c.engine.lock().client_convar(idx, &name);
            Ok(v)
        })?,
    )?;
    e.set("cvar_float", lua.create_function(|_, value: String| Ok(cvar::parse_float(&value)))?)?;
    e.set(
        "precache_model",
        lua.create_function(|lua, path: String| {
            let c = ctx(lua);
            let r = c.engine.lock().precache_model(&path);
            Ok(r)
        })?,
    )?;
    e.set(
        "precache_sound",
        lua.create_function(|lua, path: String| {
            let c = ctx(lua);
            let r = c.engine.lock().precache_sound(&path);
            Ok(r)
        })?,
    )?;
    e.set(
        "print",
        lua.create_function(|lua, (target, kind, text): (Value, u8, String)| {
            let c = ctx(lua);
            c.engine.lock().command(EngineCmd::Print { target: target_from(&target), kind, text });
            Ok(())
        })?,
    )?;
    e.set(
        "kick",
        lua.create_function(|lua, (idx, reason): (u32, Option<String>)| {
            let c = ctx(lua);
            c.engine.lock().command(EngineCmd::Kick { index: idx, reason: reason.unwrap_or_else(|| "No reason given".into()) });
            Ok(())
        })?,
    )?;
    e.set(
        "sendlua",
        lua.create_function(|lua, (target, code): (Value, String)| {
            let c = ctx(lua);
            c.engine.lock().command(EngineCmd::SendLua { target: target_from(&target), code });
            Ok(())
        })?,
    )?;
    e.set(
        "clientcmd",
        lua.create_function(|lua, (idx, command): (u32, String)| {
            let c = ctx(lua);
            for stmt in command.split(['\n', ';']) {
                let first = stmt.split_whitespace().next().unwrap_or("").trim_matches('"').to_ascii_lowercase();
                if crate::STOCK_CC_BLOCKED.contains(&first.as_str()) {
                    c.shared.lock().errors += 1;
                    let st = crate::lua_stack(lua, 2);
                    c.print_error(&format!("\n{} ConCommand is blocked! ({})\n{}\n", crate::error_tag(&st), first, st));
                    return Ok(());
                }
            }
            c.engine.lock().command(EngineCmd::ClientCommand { index: idx, command });
            Ok(())
        })?,
    )?;
    e.set(
        "precache_table",
        lua.create_function(|lua, (table, name): (String, String)| Ok(ctx(lua).engine.lock().precache_table(&table, &name)))?,
    )?;
    e.set(
        "table_string",
        lua.create_function(|lua, (table, index): (String, i32)| Ok(ctx(lua).engine.lock().table_string(&table, index)))?,
    )?;
    e.set(
        "pool",
        lua.create_function(|lua, name: String| {
            if name.is_empty() {
                return Ok(0);
            }
            Ok(ctx(lua).shared.lock().pool_string(&name) as i64)
        })?,
    )?;
    e.set(
        "pooled",
        lua.create_function(|lua, id: usize| Ok(ctx(lua).shared.lock().net_strings.get(id).cloned()))?,
    )?;
    e.set(
        "event_listened",
        lua.create_function(|lua, name: String| Ok(ctx(lua).shared.lock().ext.game_events.contains(&name.to_ascii_lowercase())))?,
    )?;
    e.set(
        "tempent",
        lua.create_function(|lua, (class, props, origin, targets): (String, Table, Option<Table>, Option<Table>)| {
            let mut list = Vec::new();
            for pair in props.pairs::<String, Value>() {
                let (k, v) = pair?;
                let ev = match v {
                    Value::Integer(i) => EVal::Int(i),
                    Value::Number(n) => EVal::Float(n),
                    Value::Boolean(b) => EVal::Bool(b),
                    Value::String(s) => EVal::Str(s.to_string_lossy()),
                    Value::Table(t) => EVal::Vec([t.raw_get::<f64>(1).unwrap_or(0.0) as f32, t.raw_get::<f64>(2).unwrap_or(0.0) as f32, t.raw_get::<f64>(3).unwrap_or(0.0) as f32]),
                    _ => continue,
                };
                list.push((k, ev));
            }
            let origin = origin.map(|t| [t.raw_get::<f64>(1).unwrap_or(0.0) as f32, t.raw_get::<f64>(2).unwrap_or(0.0) as f32, t.raw_get::<f64>(3).unwrap_or(0.0) as f32]);
            let targets = targets.map(|t| t.sequence_values::<f64>().flatten().map(|x| x as u32).collect());
            ctx(lua).engine.lock().command(EngineCmd::TempEnt { class, props: list, origin, targets });
            Ok(())
        })?,
    )?;
    e.set(
        "entmsg",
        lua.create_function(|lua, (index, data): (u32, mlua::String)| {
            let data = data.as_bytes().to_vec();
            let bits = data.len() * 8;
            ctx(lua).engine.lock().command(EngineCmd::EntityMessage { index, data, bits });
            Ok(())
        })?,
    )?;
    e.set(
        "pvs",
        lua.create_function(|lua, (a, b, pas): (Table, Table, Option<bool>)| {
            let v = |t: &Table| [t.raw_get::<f64>(1).unwrap_or(0.0) as f32, t.raw_get::<f64>(2).unwrap_or(0.0) as f32, t.raw_get::<f64>(3).unwrap_or(0.0) as f32];
            Ok(ctx(lua).engine.lock().pvs_test(v(&a), v(&b), pas.unwrap_or(false)))
        })?,
    )?;
    e.set("voice_last", lua.create_function(|lua, idx: u32| Ok(ctx(lua).shared.lock().ext.voice_last.get(&idx).copied()))?)?;
    e.set(
        "netstats",
        lua.create_function(|lua, idx: u32| {
            let mut r = (0.0, 0.0, 0.0);
            ctx(lua).engine.lock().with_player(idx, &mut |p| r = (p.ping as f64, p.loss as f64, p.timeout as f64));
            Ok(r)
        })?,
    )?;
    e.set(
        "brushfaces",
        lua.create_function(|lua, idx: u32| {
            let faces = ctx(lua).engine.lock().brush_faces(idx);
            let t = lua.create_table_with_capacity(faces.len(), 0)?;
            for (k, f) in faces.into_iter().enumerate() {
                let ft = lua.create_table()?;
                ft.set("normal", lua.create_sequence_from(f.normal)?)?;
                ft.set("dist", f.dist)?;
                ft.set("flags", f.flags)?;
                ft.set("material", f.material)?;
                let vt = lua.create_table_with_capacity(f.verts.len(), 0)?;
                for (j, v) in f.verts.into_iter().enumerate() {
                    vt.raw_set(j + 1, lua.create_sequence_from(v)?)?;
                }
                ft.set("verts", vt)?;
                t.raw_set(k + 1, ft)?;
            }
            Ok(t)
        })?,
    )?;
    e.set("createbot", lua.create_function(|lua, name: String| Ok(ctx(lua).engine.lock().create_bot(&name)))?)?;
    lua.globals().set("__ge", e)?;
    crate::iload(&lua, include_str!("entity.lua"), "=lemni_entity").exec()?;
    crate::iload(&lua, include_str!("hl2weapons.lua"), "=lemni_hl2weapons").exec()?;
    crate::iload(&lua, include_str!("npc.lua"), "=lemni_npc").exec()?;
    crate::iload(&lua, include_str!("npc_ai.lua"), "=lemni_npc_ai").exec()?;
    super::nav::install(lua)?;
    super::ainet::install(lua)?;
    crate::iload(&lua, include_str!("nextbot.lua"), "=lemni_nextbot").exec()?;
    crate::iload(&lua, include_str!("vehicle.lua"), "=lemni_vehicle").exec()?;
    crate::iload(&lua, include_str!("ragdoll.lua"), "=lemni_ragdoll").exec()?;

    crate::iload(&lua, include_str!("mapents.lua"), "=lemni_mapents").exec()?;
    crate::iload(&lua, include_str!("mapclasses.lua"), "=lemni_mapclasses").exec()?;
    crate::iload(&lua, include_str!("mapclasses2.lua"), "=lemni_mapclasses2").exec()?;
    crate::iload(&lua, include_str!("mapclasses3.lua"), "=lemni_mapclasses3").exec()?;
    crate::iload(&lua, include_str!("entity_api.lua"), "=lemni_entity_api").exec()?;
    crate::iload(&lua, include_str!("kvtempl.lua"), "=lemni_kvtempl").exec()?;
    crate::iload(&lua, include_str!("player_api.lua"), "=lemni_player_api").exec()?;
    crate::iload(&lua, include_str!("stockcmds.lua"), "=lemni_stockcmds").exec()?;
    super::scene::install(lua)?;
    super::response::install(lua)?;
    crate::iload(&lua, include_str!("layers.lua"), "=lemni_layers").exec()?;
    crate::iload(&lua, include_str!("scene.lua"), "=lemni_scene").exec()?;
    crate::iload(&lua, include_str!("speech.lua"), "=lemni_speech").exec()?;
    crate::iload(&lua, include_str!("npcfx.lua"), "=lemni_npcfx").exec()?;

    crate::iload(&lua, include_str!("anim.lua"), "=lemni_anim").exec()?;
    let _: Option<Table> = None;
    Ok(())
}

fn pstat(kind: &str, key: &str) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| crate::env_flag("LEMNI_PROPSTAT")) {
        return;
    }
    static M: std::sync::Mutex<Option<(std::collections::HashMap<String, u64>, std::time::Instant)>> = std::sync::Mutex::new(None);
    let mut g = M.lock().unwrap();
    let (m, t) = g.get_or_insert_with(|| (std::collections::HashMap::new(), std::time::Instant::now()));
    *m.entry(format!("{kind}:{key}")).or_insert(0) += 1;
    if t.elapsed().as_secs() >= 10 {
        let mut v: Vec<(&String, &u64)> = m.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        let line: Vec<String> = v.iter().take(40).map(|(k, n)| format!("{k}={}", **n / 10)).collect();
        eprintln!("PROPSTAT {}", line.join(" "));
        m.clear();
        *t = std::time::Instant::now();
    }
}

pub static TRACE_BUF: [std::sync::atomic::AtomicU64; 40] = [const { std::sync::atomic::AtomicU64::new(0) }; 40];

