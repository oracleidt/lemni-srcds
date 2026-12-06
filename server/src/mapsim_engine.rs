use crate::game::Game;
use crate::mapsim::{parse_kvlist, OBS_MODE_IN_EYE, OBS_MODE_NONE};
use gmod::engine::EVal;
use sendtable::Value;

fn geti(g: &Game, idx: usize, n: &str) -> i32 {
    match g.world.get(idx, n) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

fn getf(g: &Game, idx: usize, n: &str) -> f32 {
    match g.world.get(idx, n) {
        Some(Value::Float(v)) => *v,
        _ => 0.0,
    }
}

fn parse6(s: &str) -> Option<([f32; 3], [f32; 3])> {
    let v: Vec<f32> = s.split_whitespace().filter_map(|x| x.parse::<f32>().ok()).collect();
    if v.len() < 6 || v.iter().any(|x| !x.is_finite()) {
        return None;
    }
    Some(([v[0], v[1], v[2]], [v[3], v[4], v[5]]))
}

fn eval_i(v: &EVal) -> i64 {
    match v {
        EVal::Int(i) => *i,
        EVal::Float(f) => *f as i64,
        EVal::Bool(b) => *b as i64,
        _ => 0,
    }
}

fn eval_f(v: &EVal) -> f32 {
    match v {
        EVal::Int(i) => *i as f32,
        EVal::Float(f) => *f as f32,
        EVal::Bool(b) => *b as i32 as f32,
        _ => 0.0,
    }
}

pub fn kinematic_class(cls: &str) -> bool {
    matches!(
        cls,
        "func_door"
            | "func_door_rotating"
            | "func_movelinear"
            | "func_rotating"
            | "func_tracktrain"
            | "func_train"
            | "func_plat"
            | "func_platrot"
            | "func_button"
            | "func_rot_button"
            | "momentary_rot_button"
            | "func_water_analog"
            | "func_brush"
            | "func_wall_toggle"
    )
}

pub fn create_phys_for(g: &mut Game, idx: usize) -> bool {
    if g.phys.is_none() || g.phys_body(idx).is_some() {
        return false;
    }
    let cls = g.classname(idx);
    let brush = g.brush_of(idx);
    let solid = geti(g, idx, "m_nSolidType");
    if cls.starts_with("prop_physics") || cls == "func_physbox" || cls == "func_physbox_multiplayer" {
        let flags = geti(g, idx, "m_spawnflags");
        let motion = flags & 8 == 0;
        return match brush {
            Some(m) => {
                let physbox = cls.starts_with("func_physbox");
                let mt = if physbox { physics::MotionType::Dynamic } else { physics::MotionType::Static };
                if let Some(b) = g.phys_add_brush_motion(idx, m, mt) {
                    if physbox && flags & 0x8000 != 0 {
                        if let Some(p) = g.phys.as_mut() {
                            p.world.enable_motion(b, false);
                        }
                    }
                }
                true
            }
            None => g.phys_create(idx, "model", [0.0; 3], motion),
        };
    }
    if let Some(m) = brush {
        let nonsolid = geti(g, idx, "m_usSolidFlags") & (crate::mapsim::FSOLID_NOT_SOLID | crate::mapsim::FSOLID_TRIGGER) != 0;
        if solid != 0 && (!nonsolid || cls == "func_clip_vphysics") {
            g.phys_add_brush(idx, m, kinematic_class(&cls));
            return true;
        }
        return false;
    }
    if cls.starts_with("prop_dynamic") {
        return g.phys_create_model_shadow(idx);
    }
    if cls == "prop_door_rotating" && solid == 6 {
        return g.phys_create(idx, "model", [0.0; 3], false);
    }
    false
}

pub fn engine_set(g: &mut Game, idx: usize, key: &str, v: &EVal) -> Option<bool> {
    if let Some(name) = key.strip_prefix("input:") {
        let p = match v {
            EVal::Str(s) => s.clone(),
            EVal::Nil => String::new(),
            EVal::Int(i) => i.to_string(),
            EVal::Float(f) => f.to_string(),
            EVal::Bool(b) => (*b as i32).to_string(),
            EVal::Vec(a) => format!("{} {} {}", a[0], a[1], a[2]),
        };
        return Some(crate::mapents::fire_input(g, idx, name, &p));
    }
    if let Some(k) = key.strip_prefix("areaportal:") {
        let k: usize = k.parse().ok()?;
        if let Some(ap) = g.areas.as_mut() {
            ap.set(k, eval_i(v) != 0);
        }
        return Some(true);
    }
    if let Some(k) = key.strip_prefix("areawindow:") {
        let k: u16 = k.parse().ok()?;
        if let Some(ap) = g.areas.as_mut() {
            let f = eval_f(v);
            if f < 0.0 {
                ap.window.remove(&k);
            } else {
                ap.window.insert(k, (f, idx));
                ap.set(k as usize, true);
            }
        }
        return Some(true);
    }
    match key {
        "lightstyle" => {
            if let EVal::Str(s) = v {
                let mut it = s.splitn(2, ' ');
                let style: usize = it.next()?.parse().ok()?;
                let pat = it.next().unwrap_or("m");
                crate::mapents::set_lightstyle(g, style, pat);
                return Some(true);
            }
            Some(false)
        }
        "pushmove" => {
            let EVal::Str(s) = v else { return Some(false) };
            let Some((o, a)) = parse6(s) else { return Some(false) };
            g.push_blocked = g.push_move(idx, o, a);
            Some(g.push_blocked < 0)
        }
        "mapspawn" => {
            let EVal::Str(s) = v else { return Some(false) };
            let e = parse_kvlist(s);
            let models: Vec<bsp::Model> = g.collision.as_ref().map(|c| c.models.clone()).unwrap_or_default();
            if let Some(vfs) = g.vfs.clone() {
                crate::mapents::apply_common(g, idx, &e, &models, &vfs);
            }
            let cls = g.classname(idx);
            crate::mapents::apply_specific(g, idx, &cls, &e);
            Some(true)
        }
        "classname" => {
            let EVal::Str(s) = v else { return Some(false) };
            g.classnames.insert(idx, s.clone());
            Some(true)
        }
        "mapent" => {
            if matches!(v, EVal::Int(0) | EVal::Bool(false)) {
                g.map_entities.remove(&idx);
            } else {
                g.map_entities.insert(idx);
            }
            Some(true)
        }
        "physinit_map" => Some(create_phys_for(g, idx)),
        "wanttouch" => {
            g.touch_gen += 1;
            if eval_i(v) != 0 {
                g.touch_solids.insert(idx);
            } else {
                g.touch_solids.remove(&idx);
            }
            Some(true)
        }
        "physremove" => {
            g.phys_remove(idx);
            Some(true)
        }
        "velimpulse" => {
            let EVal::Vec(b) = v else { return Some(false) };
            if idx >= 1 {
                if let Some(Some(p)) = g.players.get_mut(idx - 1) {
                    p.mv.base_velocity = *b;
                    p.vel_impulse = true;
                    g.world.set(idx, "m_vecBaseVelocity", Value::Vector(*b));
                    return Some(true);
                }
            }
            Some(false)
        }
        "basevelocity" => {
            let EVal::Vec(b) = v else { return Some(false) };
            if idx >= 1 {
                if let Some(Some(p)) = g.players.get_mut(idx - 1) {
                    p.mv.base_velocity = *b;
                    g.world.set(idx, "m_vecBaseVelocity", Value::Vector(*b));
                    return Some(true);
                }
            }
            Some(false)
        }
        "groundentity_clear" => {
            if idx >= 1 {
                if let Some(Some(p)) = g.players.get_mut(idx - 1) {
                    p.mv.flags &= !movement::FL_ONGROUND;
                    p.mv.ground_entity = -1;
                    return Some(true);
                }
            }
            Some(false)
        }
        "obsmode" => {
            if idx >= 1 && idx <= g.players.len() {
                g.set_obs_mode(idx, eval_i(v) as i32);
                sync_keep_obs(g, idx - 1);
                if geti(g, idx, "m_iObserverMode") == OBS_MODE_IN_EYE {
                    if let Some(t) = g.obs_target_of(idx) {
                        g.copy_in_eye_flags(idx, t);
                    }
                }
                return Some(true);
            }
            Some(false)
        }
        "obscycle" => {
            if idx >= 1 && idx <= g.players.len() {
                if let Some(t) = g.find_obs_target(idx, eval_i(v) < 0) {
                    g.set_obs_target(idx, Some(t));
                    sync_keep_obs(g, idx - 1);
                    return Some(true);
                }
            }
            Some(false)
        }
        "precache_particle" => {
            let EVal::Str(s) = v else { return Some(false) };
            let Some(t) = g.tables.tables.iter().position(|t| t.name == "ParticleEffectNames") else { return Some(false) };
            g.last_precache = g.precache(t, s);
            Some(true)
        }
        "obstarget" => {
            if idx >= 1 && idx <= g.players.len() {
                let t = eval_i(v);
                let t = if t >= 0 && g.valid_obs_target(idx, t as usize) { Some(t as usize) } else { None };
                if t.is_none() {
                    return Some(false);
                }
                g.set_obs_target(idx, t);
                if let Some(t) = t {
                    if geti(g, idx, "m_iObserverMode") == OBS_MODE_IN_EYE {
                        g.copy_in_eye_flags(idx, t);
                    }
                }
                sync_keep_obs(g, idx - 1);
                return Some(true);
            }
            Some(false)
        }
        _ => None,
    }
}

pub fn engine_get(g: &Game, idx: usize, key: &str) -> Option<EVal> {
    match key {
        "pushblocked" => Some(EVal::Int(g.push_blocked as i64)),
        "lastprecache" => Some(EVal::Int(g.last_precache as i64)),
        "obsmode" => Some(EVal::Int(geti(g, idx, "m_iObserverMode") as i64)),
        "obstarget" => Some(EVal::Int(g.obs_target_of(idx).map(|t| t as i64).unwrap_or(-1))),
        "touching" => {
            let mut v: Vec<usize> = g.touching.keys().filter(|(t, _)| *t == idx).map(|(_, o)| *o).collect();
            v.sort();
            Some(EVal::Str(v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")))
        }
        "touchdebug" => Some(EVal::Str(g.touch_debug(idx))),
        "worldorigin" => Some(EVal::Vec(g.world_transform(idx).0)),
        "worldangles" => Some(EVal::Vec(g.world_transform(idx).1)),
        "brushmodel" => Some(EVal::Int(g.brush_of(idx).map(|m| m as i64).unwrap_or(-1))),
        "area" => {
            let o = if idx >= 1 && idx <= g.players.len() { g.viewer_eye(idx) } else { g.world_transform(idx).0 };
            Some(EVal::Int(g.collision.as_ref().and_then(|c| c.leaf_at(o)).map(|l| l.area as i64).unwrap_or(0)))
        }
        _ => None,
    }
}

pub fn sync_keep_obs(g: &mut Game, slot: usize) {
    let idx = slot + 1;
    let fx = geti(g, idx, "m_fEffects");
    let vz = getf(g, idx, "m_vecViewOffset[2]");
    let obs = geti(g, idx, "m_iObserverMode") != OBS_MODE_NONE;
    g.sync_player_props(slot);
    if obs {
        g.world.set(idx, "m_vecViewOffset[2]", Value::Float(vz));
        g.world.set(idx, "m_fEffects", Value::Int(fx));
    }
}
