use crate::{ctx, Runtime};
use mlua::{Lua, Table, Value};
use std::collections::{HashMap, HashSet};

fn seq_table(lua: &Lua, s: &mdl::Sequence) -> mlua::Result<Table> {
    let st = lua.create_table()?;
    st.set("name", s.label.as_str())?;
    st.set("act", s.activity_name.as_str())?;
    st.set("weight", s.activity_weight)?;
    st.set("flags", s.flags)?;
    st.set("duration", s.duration)?;
    st.set("fps", s.fps)?;
    st.set("frames", s.frames)?;
    st.set("actid", s.activity)?;
    st.set("bbmin", v3(lua, s.bbmin)?)?;
    st.set("bbmax", v3(lua, s.bbmax)?)?;
    st.set("blends", s.num_blends)?;
    st.set("speed", s.ground_speed)?;
    st.set("looping", s.looping())?;
    st.set("move", v3(lua, s.movement)?)?;
    st.set("fadein", s.fade_in)?;
    st.set("fadeout", s.fade_out)?;
    st.set("entry", s.entry_node)?;
    st.set("exit", s.exit_node)?;
    st.set("nodeflags", s.node_flags)?;
    if !s.keyvalues.is_empty() {
        st.set("keyvalues", s.keyvalues.as_str())?;
    }
    st.set("animflags", s.anim_flags)?;
    st.set("anims", lua.create_sequence_from(s.anims.iter().copied())?)?;
    let mv = lua.create_table_with_capacity(s.movements.len(), 0)?;
    for (k, m) in s.movements.iter().enumerate() {
        let mt = lua.create_table()?;
        mt.set("endframe", m.end_frame)?;
        mt.set("flags", m.flags)?;
        mt.set("v0", m.v0)?;
        mt.set("v1", m.v1)?;
        mt.set("angle", m.angle)?;
        mt.set("vector", v3(lua, m.vector)?)?;
        mt.set("pos", v3(lua, m.position)?)?;
        mv.raw_set(k + 1, mt)?;
    }
    st.set("movements", mv)?;
    if !s.events.is_empty() {
        let evs = lua.create_table_with_capacity(s.events.len(), 0)?;
        for (k, ev) in s.events.iter().enumerate() {
            let et = lua.create_table()?;
            et.set("cycle", ev.cycle)?;
            et.set("event", ev.event)?;
            et.set("type", ev.kind)?;
            et.set("name", ev.name.as_str())?;
            et.set("options", ev.options.as_str())?;
            evs.raw_set(k + 1, et)?;
        }
        st.set("events", evs)?;
    }
    st.set("groundspeed", s.ground_speed)?;
    st.set("bbmin", v3(lua, s.bbmin)?)?;
    st.set("bbmax", v3(lua, s.bbmax)?)?;
    Ok(st)
}

fn load(lua: &Lua, path: &str) -> Option<mdl::Model> {
    let c = ctx(lua);
    let vfs = c.shared.lock().vfs.clone();
    let mut p = path.replace('\\', "/").to_ascii_lowercase();
    if !p.ends_with(".mdl") {
        p.push_str(".mdl");
    }
    let data = vfs.read(&p, vfs::PathId::Game)?;
    let mut m = mdl::parse(&data)?;
    let mut names: HashMap<String, usize> = HashMap::new();
    for (i, s) in m.sequences.iter().enumerate() {
        names.entry(s.label.to_ascii_lowercase()).or_insert(i);
    }
    let mut anim_names: HashMap<String, i32> = HashMap::new();
    for (i, a) in m.anims.iter().enumerate() {
        anim_names.entry(a.name.to_ascii_lowercase()).or_insert(i as i32);
    }
    let mut poses: HashSet<String> = m.pose_params.iter().map(|s| s.name.to_ascii_lowercase()).collect();
    let mut seen = HashSet::new();
    seen.insert(p);
    let mut stack: Vec<String> = m.includes.iter().rev().cloned().collect();
    while let Some(inc) = stack.pop() {
        let ip = vfs::normalize(&inc);
        if !seen.insert(ip.clone()) || seen.len() > 1024 {
            continue;
        }
        let d = vfs.read(&ip, vfs::PathId::Game).or_else(|| if seen.insert("models/error.mdl".to_string()) { vfs.read("models/error.mdl", vfs::PathId::Game) } else { None });
        if let Some(d) = d {
            if let Some(im) = mdl::parse(&d) {
                let mut map = Vec::with_capacity(im.anims.len());
                let mut added = Vec::new();
                for a in im.anims.into_iter() {
                    let lname = a.name.to_ascii_lowercase();
                    let k = match anim_names.get(&lname) {
                        Some(&k) => k,
                        None => {
                            let k = m.anims.len() as i32;
                            added.push((lname, k));
                            m.anims.push(a);
                            k
                        }
                    };
                    map.push(k);
                }
                for (n, k) in added {
                    anim_names.entry(n).or_insert(k);
                }
                for mut s in im.sequences.into_iter() {
                    for a in s.anims.iter_mut() {
                        *a = map.get((*a).max(0) as usize).copied().unwrap_or(0);
                    }
                    match names.get(&s.label.to_ascii_lowercase()) {
                        None => {
                            names.insert(s.label.to_ascii_lowercase(), m.sequences.len());
                            m.sequences.push(s);
                        }
                        Some(&k) if m.sequences[k].flags & 0x0800 != 0 => m.sequences[k] = s,
                        Some(_) => {}
                    }
                }
                for mut at in im.attachments.into_iter() {
                    if m.attachments.iter().any(|x| x.name.eq_ignore_ascii_case(&at.name)) {
                        continue;
                    }
                    let bn = im.bones.get(at.bone.max(0) as usize).map(|b| b.name.clone()).unwrap_or_default();
                    let Some(k) = m.bones.iter().position(|b| b.name.eq_ignore_ascii_case(&bn)) else { continue };
                    at.bone = k as _;
                    m.attachments.push(at);
                }
                for pp in im.pose_params.into_iter() {
                    if poses.insert(pp.name.to_ascii_lowercase()) {
                        m.pose_params.push(pp);
                    }
                }
                for i in im.includes.iter().rev() {
                    stack.push(i.clone());
                }
            }
        }
    }
    Some(m)
}

fn v3(lua: &Lua, v: [f32; 3]) -> mlua::Result<Table> {
    lua.create_sequence_from(v)
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    crate::ienv(&lua).set(
        "__lemni_mdl",
        lua.create_function(|lua, path: String| {
            let Some(m) = load(lua, &path) else { return Ok(Value::Nil) };
            for s in m.sequences.iter() {
                super::utilx::register_activity(&s.activity_name);
            }
            let t = lua.create_table()?;
            t.set("name", m.name.as_str())?;
            t.set("hullmin", v3(lua, m.hull_min)?)?;
            t.set("hullmax", v3(lua, m.hull_max)?)?;
            t.set("viewmin", v3(lua, m.view_min)?)?;
            t.set("viewmax", v3(lua, m.view_max)?)?;
            t.set("eye", v3(lua, m.eye)?)?;
            t.set("surfaceprop", m.surface_prop.as_str())?;
            t.set("mass", m.mass)?;
            t.set("skins", m.skin_families)?;
            t.set("keyvalues", m.keyvalues.as_str())?;
            let bones = lua.create_table_with_capacity(m.bones.len(), 0)?;
            for (i, b) in m.bones.iter().enumerate() {
                let bt = lua.create_table()?;
                bt.set("name", b.name.as_str())?;
                bt.set("parent", b.parent)?;
                bt.set("pos", v3(lua, b.pos)?)?;
                bt.set("flags", b.flags)?;
                bt.set("contents", b.contents)?;
                bt.set("physbone", b.physics_bone)?;
                bt.set("surfaceprop", b.surface_prop.as_str())?;
                bt.set("p2b", lua.create_sequence_from(b.pose_to_bone)?)?;
                bones.raw_set(i + 1, bt)?;
            }
            t.set("bones", bones)?;
            let (key, nkey) = {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                let mut hn = std::collections::hash_map::DefaultHasher::new();
                m.sequences.len().hash(&mut h);
                m.sequences.len().hash(&mut hn);
                for s in m.sequences.iter() {
                    format!("{s:?}").hash(&mut h);
                    s.label.hash(&mut hn);
                    s.activity_name.hash(&mut hn);
                    s.entry_node.hash(&mut hn);
                    s.exit_node.hash(&mut hn);
                    s.node_flags.hash(&mut hn);
                }
                m.num_nodes.hash(&mut hn);
                for v in m.transitions.iter() {
                    (*v as i64).hash(&mut hn);
                }
                (format!("s{:016x}", h.finish()), format!("n{:016x}", hn.finish()))
            };
            let cache: Table = match lua.named_registry_value::<Option<Table>>("__lemni_mdlshare")? {
                Some(c) => c,
                None => {
                    let c = lua.create_table()?;
                    lua.set_named_registry_value("__lemni_mdlshare", c.clone())?;
                    c
                }
            };
            let alist = std::sync::Arc::new(m.anims.iter().map(|a| (a.name.clone(), a.fps, a.flags, a.frames)).collect::<Vec<_>>());
            let anims = lua.create_table()?;
            let amt = lua.create_table()?;
            amt.set(
                "__index",
                lua.create_function(move |lua, (tbl, k): (Table, Value)| {
                    let i = match k {
                        Value::Integer(i) => i,
                        Value::Number(f) if f.fract() == 0.0 => f as i64,
                        _ => return Ok(Value::Nil),
                    };
                    if i < 1 || i as usize > alist.len() {
                        return Ok(Value::Nil);
                    }
                    let a = &alist[i as usize - 1];
                    let at = lua.create_table()?;
                    at.set("name", a.0.as_str())?;
                    at.set("fps", a.1)?;
                    at.set("animflags", a.2)?;
                    at.set("frames", a.3)?;
                    tbl.raw_set(i, at.clone())?;
                    Ok(Value::Table(at))
                })?,
            )?;
            anims.set_metatable(Some(amt));
            t.set("anims", anims)?;
            t.set("animcount", m.anims.len())?;
            let n = m.sequences.len();
            t.set("seqcount", n)?;
            t.set("numnodes", m.num_nodes)?;
            if let Some(sq) = cache.raw_get::<Option<Table>>(key.as_str())? {
                t.set("sequences", sq)?;
            } else {
                let shared = std::sync::Arc::new(m.sequences.clone());
                let seqs = lua.create_table()?;
                let mt = lua.create_table()?;
                mt.set(
                    "__index",
                    lua.create_function(move |lua, (tbl, k): (Table, Value)| {
                        let i = match k {
                            Value::Integer(i) => i,
                            Value::Number(f) if f.fract() == 0.0 => f as i64,
                            _ => return Ok(Value::Nil),
                        };
                        if i < 1 || i as usize > shared.len() {
                            return Ok(Value::Nil);
                        }
                        let st = seq_table(lua, &shared[i as usize - 1])?;
                        tbl.raw_set(i, st.clone())?;
                        Ok(Value::Table(st))
                    })?,
                )?;
                seqs.set_metatable(Some(mt));
                cache.raw_set(key.as_str(), seqs.clone())?;
                t.set("sequences", seqs)?;
            }
            if let Some(sh) = cache.raw_get::<Option<Table>>(nkey.as_str())? {
                for k in ["seqnames", "seqacts", "seqentry", "seqexit", "seqnodeflags", "transitions"] {
                    t.set(k, sh.raw_get::<Value>(k)?)?;
                }
                return finish(lua, &m, t);
            }
            let names = lua.create_table_with_capacity(n, 0)?;
            let acts = lua.create_table_with_capacity(n, 0)?;
            let entry = lua.create_table_with_capacity(n, 0)?;
            let exit = lua.create_table_with_capacity(n, 0)?;
            let nflags = lua.create_table_with_capacity(n, 0)?;
            for (i, s) in m.sequences.iter().enumerate() {
                names.raw_set(i + 1, s.label.as_str())?;
                acts.raw_set(i + 1, s.activity_name.as_str())?;
                entry.raw_set(i + 1, s.entry_node)?;
                exit.raw_set(i + 1, s.exit_node)?;
                nflags.raw_set(i + 1, s.node_flags)?;
            }
            t.set("seqnames", names)?;
            t.set("seqacts", acts)?;
            t.set("seqentry", entry)?;
            t.set("seqexit", exit)?;
            t.set("seqnodeflags", nflags)?;
            if m.num_nodes > 0 {
                let tr = lua.create_table_with_capacity(m.transitions.len(), 0)?;
                for (k, v) in m.transitions.iter().enumerate() {
                    tr.raw_set(k + 1, *v as i32)?;
                }
                t.set("transitions", tr)?;
            }
            let sh = lua.create_table()?;
            for k in ["seqnames", "seqacts", "seqentry", "seqexit", "seqnodeflags", "transitions"] {
                sh.raw_set(k, t.raw_get::<Value>(k)?)?;
            }
            cache.raw_set(nkey.as_str(), sh)?;
            finish(lua, &m, t)
        })?,
    )?;
    Ok(())
}

fn finish(lua: &Lua, m: &mdl::Model, t: Table) -> mlua::Result<Value> {
    {
        {
            let bps = lua.create_table_with_capacity(m.bodyparts.len(), 0)?;
            for (i, b) in m.bodyparts.iter().enumerate() {
                let bt = lua.create_table()?;
                bt.set("name", b.name.as_str())?;
                bt.set("base", b.base)?;
                bt.set("num", b.models.len())?;
                let ms = lua.create_table_with_capacity(b.models.len(), 0)?;
                for (j, n) in b.models.iter().enumerate() {
                    ms.raw_set(j + 1, n.as_str())?;
                }
                bt.set("models", ms)?;
                bps.raw_set(i + 1, bt)?;
            }
            t.set("bodyparts", bps)?;
            let atts = lua.create_table_with_capacity(m.attachments.len(), 0)?;
            for (i, a) in m.attachments.iter().enumerate() {
                let at = lua.create_table()?;
                at.set("name", a.name.as_str())?;
                at.set("bone", a.bone)?;
                let (pos, ang) = m.attachment_pos_ang(i).unwrap_or(([a.matrix[3], a.matrix[7], a.matrix[11]], [0.0; 3]));
                at.set("pos", v3(lua, pos)?)?;
                at.set("ang", v3(lua, ang)?)?;
                at.set("m", lua.create_sequence_from(a.matrix)?)?;
                atts.raw_set(i + 1, at)?;
            }
            t.set("attachments", atts)?;
            let pps = lua.create_table_with_capacity(m.pose_params.len(), 0)?;
            for (i, p) in m.pose_params.iter().enumerate() {
                let pt = lua.create_table()?;
                pt.set("name", p.name.as_str())?;
                pt.set("start", p.start)?;
                pt.set("end", p.end)?;
                if p.looping != 0.0 {
                    pt.set("loop", p.looping)?;
                }
                pps.raw_set(i + 1, pt)?;
            }
            t.set("pose", pps)?;
            let fcs = lua.create_table_with_capacity(m.flex_controllers.len(), 0)?;
            for (i, p) in m.flex_controllers.iter().enumerate() {
                let pt = lua.create_table()?;
                pt.set("name", p.name.as_str())?;
                pt.set("start", p.start)?;
                pt.set("end", p.end)?;
                fcs.raw_set(i + 1, pt)?;
            }
            t.set("flex", fcs)?;
            let hbs = lua.create_table_with_capacity(m.hitboxes.len(), 0)?;
            for (i, h) in m.hitboxes.iter().enumerate() {
                let ht = lua.create_table()?;
                ht.set("bone", h.bone)?;
                ht.set("group", h.group)?;
                ht.set("min", v3(lua, h.min)?)?;
                ht.set("max", v3(lua, h.max)?)?;
                hbs.raw_set(i + 1, ht)?;
            }
            t.set("hitboxes", hbs)?;
            let mats = lua.create_table_with_capacity(m.materials.len(), 0)?;
            for (i, n) in m.materials.iter().enumerate() {
                let dir = m.material_dirs.first().cloned().unwrap_or_default();
                mats.raw_set(i + 1, format!("{}{}", dir.replace('\\', "/"), n).to_ascii_lowercase())?;
            }
            t.set("materials", mats)?;
            let sets = lua.create_table_with_capacity(m.hitbox_sets.len(), 0)?;
            for (i, hs) in m.hitbox_sets.iter().enumerate() {
                let st = lua.create_table()?;
                st.set("name", hs.name.as_str())?;
                let boxes = lua.create_table_with_capacity(hs.boxes.len(), 0)?;
                for (j, b) in hs.boxes.iter().enumerate() {
                    let bt = lua.create_table()?;
                    bt.set("bone", b.bone)?;
                    bt.set("group", b.group)?;
                    bt.set("min", v3(lua, b.min)?)?;
                    bt.set("max", v3(lua, b.max)?)?;
                    bt.set("name", b.name.as_str())?;
                    boxes.raw_set(j + 1, bt)?;
                }
                st.set("boxes", boxes)?;
                sets.raw_set(i + 1, st)?;
            }
            t.set("hitboxsets", sets)?;
            t.set("flags", m.flags)?;
            t.set("checksum", m.checksum)?;
            t.set("contents", m.contents)?;
            let incs = lua.create_table_with_capacity(m.includes.len(), 0)?;
            for (i, n) in m.includes.iter().enumerate() {
                incs.raw_set(i + 1, n.as_str())?;
            }
            t.set("includes", incs)?;
            Ok(Value::Table(t))
        }
    }
}
