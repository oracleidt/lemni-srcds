use crate::{ctx, lua_tostring, Runtime};
use mlua::{Function, Lua, Table, Value, Variadic};
use std::sync::Arc;

fn lua_hidden(name: &str) -> bool {
    ["rcon_password", "sv_password", "password", "rcon_address", "lua_error_url", "tv_password", "tv_relaypassword"].iter().any(|n| name.eq_ignore_ascii_case(n))
}

fn lua_hidden_reg(reg: &cvar::Registry, name: &str) -> bool {
    lua_hidden(name) || name.eq_ignore_ascii_case("sv_tags") || reg.with(name, |c| c.flags & 2 != 0).unwrap_or(false)
}

static LUA_ARCHIVE_SAVED: std::sync::Mutex<Option<std::collections::HashMap<String, String>>> = std::sync::Mutex::new(None);

pub fn set_lua_archive_saved(m: std::collections::HashMap<String, String>) {
    *LUA_ARCHIVE_SAVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(m);
}

fn lua_archive_saved(name: &str) -> Option<String> {
    LUA_ARCHIVE_SAVED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&name.to_ascii_lowercase()).cloned())
}

fn convar_object(lua: &Lua, name: &str) -> mlua::Result<Value> {
    let ctor: Function = crate::ienv(&lua).get("__lemni_convar")?;
    ctor.call::<Value>(name)
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    let g = lua.globals();

    g.set(
        "CreateConVar",
        lua.create_function(|lua, (name, default, flags, help, min, max): (String, Value, Option<Value>, Option<String>, Option<f64>, Option<f64>)| {
            let c = ctx(lua);
            let def = lua_tostring(lua, &default);
            let fl = match flags {
                Some(Value::Table(t)) => {
                    let mut f = 0u32;
                    for v in t.sequence_values::<f64>().flatten() {
                        f |= v as u32;
                    }
                    f
                }
                Some(Value::Integer(i)) => i as u32,
                Some(Value::Number(n)) => n as u32,
                _ => 0,
            };
            let reg = c.shared.lock().cvars.clone();
            let fl = fl | cvar::flags::LUA_SERVER | cvar::flags::GAMEDLL | cvar::flags::DEMO;
            let fl = if fl & cvar::flags::ARCHIVE != 0 { (fl & !cvar::flags::ARCHIVE) | cvar::flags::LUA_ARCHIVE } else { fl };
            if !reg.exists(&name) {
                reg.register_bounded(&name, &def, fl, help.as_deref().unwrap_or(""), min.map(|v| v as f32), max.map(|v| v as f32));
                if fl & cvar::flags::LUA_ARCHIVE != 0 {
                    if let Some(saved) = lua_archive_saved(&name) {
                        reg.set(&name, &saved);
                    }
                }
            } else if reg.take_placeholder(&name) {
                let prot = reg.get(&name).map(|v| v.flags & cvar::flags::PROTECTED).unwrap_or(0);
                reg.redefine(&name, &def, fl | prot, help.as_deref().unwrap_or(""), min.map(|v| v as f32), max.map(|v| v as f32));
            }
            convar_object(lua, &name)
        })?,
    )?;

    g.set(
        "GetConVar_Internal",
        lua.create_function(|lua, name: String| {
            let c = ctx(lua);
            let reg = c.shared.lock().cvars.clone();
            if !lua_hidden_reg(&reg, &name) && reg.get(&name).is_some() {
                convar_object(lua, &name)
            } else {
                Ok(Value::Nil)
            }
        })?,
    )?;
    g.set(
        "__lemni_cvar_num",
        lua.create_function(|lua, name: String| Ok(ctx(lua).shared.lock().cvars.float(&name) as f64))?,
    )?;
    g.set(
        "ConVarExists",
        lua.create_function(|lua, name: String| Ok(ctx(lua).shared.lock().cvars.exists(&name)))?,
    )?;
    g.set(
        "GetConVarNumber",
        lua.create_function(|lua, name: String| {
            let reg = ctx(lua).shared.lock().cvars.clone();
            Ok(if lua_hidden_reg(&reg, &name) { 0.0 } else { reg.float(&name) as f64 })
        })?,
    )?;
    g.set(
        "GetConVarString",
        lua.create_function(|lua, name: String| {
            let reg = ctx(lua).shared.lock().cvars.clone();
            Ok(if lua_hidden_reg(&reg, &name) { String::new() } else { reg.string(&name) })
        })?,
    )?;

    let cv = lua.create_table()?;
    cv.set("__GenPtr", lua.create_function(|lua, ()| Ok(ctx(lua).shared.lock().cvars.generation_ptr() as f64))?)?;
    cv.set(
        "__Get",
        lua.create_function(|lua, name: String| {
            let reg = ctx(lua).shared.lock().cvars.clone();
            let v = if lua_hidden_reg(&reg, &name) { None } else { reg.get(&name) };
            Ok(match v {
                Some(v) => mlua::MultiValue::from_vec(vec![
                    Value::String(lua.create_string(&v.value)?),
                    Value::String(lua.create_string(&v.default)?),
                    Value::String(lua.create_string(&v.help)?),
                    Value::Integer((v.flags & !cvar::flags::LUA_ARCHIVE) as i64),
                    v.min.map(|m| Value::Number(m as f64)).unwrap_or(Value::Nil),
                    v.max.map(|m| Value::Number(m as f64)).unwrap_or(Value::Nil),
                ]),
                None => mlua::MultiValue::new(),
            })
        })?,
    )?;
    cv.set(
        "__Set",
        lua.create_function(|lua, (name, value): (String, Value)| {
            let c = ctx(lua);
            let s = lua_tostring(lua, &value);
            let reg = c.shared.lock().cvars.clone();
            reg.set(&name, &s);
            super::game::flush_cvar_changes(lua);
            Ok(())
        })?,
    )?;
    cv.set(
        "__Revert",
        lua.create_function(|lua, name: String| {
            let reg = ctx(lua).shared.lock().cvars.clone();
            reg.revert(&name);
            super::game::flush_cvar_changes(lua);
            Ok(())
        })?,
    )?;
    crate::ienv(lua).set("__lemni_cv", cv)?;

    g.set(
        "AddConsoleCommand",
        lua.create_function(|lua, (name, help, flags): (String, Option<String>, Option<Value>)| {
            let c = ctx(lua);
            let fl = match flags {
                Some(Value::Integer(i)) => i as u32,
                Some(Value::Number(n)) => n as u32,
                Some(Value::Table(t)) => {
                    let mut f = 0u32;
                    for v in t.sequence_values::<f64>().flatten() {
                        f |= v as u32;
                    }
                    f
                }
                _ => 0,
            };
            let reg = c.shared.lock().cvars.clone();
            if reg.command(&name).is_some() || reg.get(&name).is_some() {
                return Ok(());
            }
            let queue = c.shared.clone();
            let lname = name.clone();
            reg.register_command(
                &name,
                fl | cvar::flags::LUA_SERVER | cvar::flags::CLIENTCMD_CAN_EXECUTE | cvar::flags::GAMEDLL,
                help.as_deref().unwrap_or(""),
                Arc::new(move |cctx: &cvar::CommandContext, args: &[String]| {
                    queue.lock().console_queue.push(format!("\u{1}lua_concommand\u{1}{}\u{1}{}\u{1}{}", lname, cctx.caller.map(|c| c as i64).unwrap_or(-1), {
                        let mut s = cctx.raw_args.clone();
                        if s.is_empty() && !args.is_empty() {
                            s = args.join(" ");
                        }
                        s
                    }));
                }),
            );
            Ok(())
        })?,
    )?;

    crate::iload(&lua, include_str!("convar.lua"), "=lemni_convar").exec()?;
    let _ = crate::ienv(lua).get::<Table>("__lemni_cv")?;
    let _: Variadic<Value> = Variadic::new();
    Ok(())
}
