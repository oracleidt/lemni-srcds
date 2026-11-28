use crate::{ctx, Runtime};
use mlua::{Table, Value};

pub const META_NAMES: &[&str] = &[
    "Entity", "Player", "Weapon", "NPC", "Vehicle", "NextBot", "PhysObj", "Vector", "Angle", "VMatrix", "CEffectData", "CMoveData", "CUserCmd",
    "ConVar", "IMaterial", "ITexture", "IRestore", "ISave", "CTakeDamageInfo", "CRecipientFilter", "CSoundPatch", "File", "CNavArea", "CNavLadder",
    "CLuaLocomotion", "PathFollower", "SurfaceInfo", "bf_read", "PhysCollide", "Color",
];

pub fn meta_id(name: &str) -> Option<i32> {
    Some(match name {
        "Entity" | "Player" | "Weapon" | "NPC" | "Vehicle" | "NextBot" => 9,
        "Vector" => 10,
        "Angle" => 11,
        "PhysObj" => 12,
        "ISave" => 13,
        "IRestore" => 14,
        "CTakeDamageInfo" => 15,
        "CEffectData" => 16,
        "CMoveData" => 17,
        "CRecipientFilter" => 18,
        "CUserCmd" => 19,
        "IMaterial" => 21,
        "ITexture" => 25,
        "bf_read" => 26,
        "ConVar" => 27,
        "VMatrix" => 29,
        "CSoundPatch" => 30,
        "File" => 34,
        "CLuaLocomotion" => 35,
        "PathFollower" => 36,
        "CNavArea" => 37,
        "CNavLadder" => 39,
        "PhysCollide" => 42,
        "SurfaceInfo" => 43,
        _ => return None,
    })
}

const SURFACE: &str = include_str!("../../../data/gmod_api_surface.txt");

fn make_stub(rt_lua: &mlua::Lua, name: String) -> mlua::Result<mlua::Function> {
    if std::env::var_os("LEMNI_LIST_STUBS").is_some() {
        eprintln!("stub {name}");
    }
    let reg: Table = match crate::ienv(&rt_lua).raw_get::<Value>("__lemni_stubs")? {
        Value::Table(t) => t,
        _ => {
            let t = rt_lua.create_table()?;
            crate::ienv(&rt_lua).raw_set("__lemni_stubs", t.clone())?;
            t
        }
    };
    let key = name.clone();
    let f = rt_lua.create_function(move |lua, _: mlua::MultiValue| {
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        let e = sh.unimplemented.entry(name.clone()).or_insert(0);
        *e += 1;
        Ok(Value::Nil)
    })?;
    reg.raw_set(key, f.clone())?;
    Ok(f)
}

pub fn install(rt: &Runtime, metas: &Table) -> mlua::Result<()> {
    let lua = &rt.lua;
    let g = lua.globals();
    let mut created = 0usize;
    for line in SURFACE.lines() {
        let mut cols = line.splitn(3, '\t');
        let name = cols.next().unwrap_or("");
        let kind = cols.next().unwrap_or("");
        if matches!(name.split('.').next(), Some("GAMEMODE" | "g_SBoxObjects")) {
            continue;
        }
        let value = cols.next();
        if (kind == "number" || kind == "string") && !name.starts_with('@') {
            let Some(v) = value else { continue };
            let parts: Vec<&str> = name.split('.').collect();
            let lua_val: Value = if kind == "number" {
                match v.parse::<f64>() {
                    Ok(n) => Value::Number(n),
                    Err(_) => continue,
                }
            } else {
                match lua.load(format!("return {v}")).eval::<Value>() {
                    Ok(x) => x,
                    Err(_) => continue,
                }
            };
            match parts.len() {
                1 => {
                    if g.raw_get::<Value>(parts[0])?.is_nil() {
                        g.raw_set(parts[0], lua_val)?;
                    }
                }
                2 => {
                    if let Value::Table(t) = g.raw_get::<Value>(parts[0])? {
                        if t.raw_get::<Value>(parts[1])?.is_nil() {
                            t.raw_set(parts[1], lua_val)?;
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        if let Some(rest) = name.strip_prefix("@meta ") {
            let Some((meta, method)) = rest.split_once(':') else { continue };
            if kind != "cfunc" || method.starts_with("__") {
                continue;
            }
            let t: Option<Table> = metas.get(meta).ok();
            let Some(t) = t else { continue };
            if matches!(meta, "Player" | "Weapon" | "NPC" | "Vehicle" | "NextBot") {
                if let Ok(Some(base)) = metas.get::<Option<Table>>("Entity") {
                    if !base.raw_get::<Value>(method)?.is_nil() {
                        continue;
                    }
                }
            }
            if t.raw_get::<Value>(method)?.is_nil() {
                t.raw_set(method, make_stub(lua, format!("{meta}:{method}"))?)?;
                created += 1;
            }
            continue;
        }
        if kind != "cfunc" && kind != "table" {
            continue;
        }
        let parts: Vec<&str> = name.split('.').collect();
        if parts.len() > 2 || parts.iter().any(|p| p.is_empty()) {
            continue;
        }
        if parts.len() == 1 {
            if g.raw_get::<Value>(parts[0])?.is_nil() {
                if kind == "table" {
                    if matches!(parts[0], "_G" | "package" | "_LOADED") {
                        continue;
                    }
                    g.raw_set(parts[0], lua.create_table()?)?;
                } else {
                    g.raw_set(parts[0], make_stub(lua, parts[0].to_string())?)?;
                    created += 1;
                }
            }
            continue;
        }
        let lib: Table = match g.raw_get::<Value>(parts[0])? {
            Value::Table(t) => t,
            Value::Nil => {
                let t = lua.create_table()?;
                g.raw_set(parts[0], t.clone())?;
                t
            }
            _ => continue,
        };
        if kind == "cfunc" && lib.raw_get::<Value>(parts[1])?.is_nil() {
            lib.raw_set(parts[1], make_stub(lua, name.to_string())?)?;
            created += 1;
        }
    }
    tracing::debug!("installed {created} api stubs");
    Ok(())
}
