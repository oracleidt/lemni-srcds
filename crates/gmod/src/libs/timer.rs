use crate::{ctx, Runtime, Timer};
use mlua::{Function, Lua, MultiValue, Value};

fn key_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.to_string_lossy()),
        Value::Integer(i) => Some(i.to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Nil => None,
        other => Some(format!("{:p}", other.to_pointer())),
    }
}

fn find(timers: &[Timer], id: &str) -> Option<usize> {
    timers.iter().position(|t| t.id.as_deref() == Some(id))
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    let t = lua.create_table()?;

    t.set(
        "Create",
        lua.create_function(|lua, (id, delay, reps, func): (Value, f64, Option<f64>, Function)| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(()) };
            let now = c.shared.lock().curtime;
            let order = c.next_timer_order();
            let key = lua.create_registry_value(func)?;
            let mut timers = c.timers.lock();
            if let Some(i) = find(&timers, &id) {
                let old = timers.remove(i);
                let _ = lua.remove_registry_value(old.func);
            }
            timers.push(Timer {
                id: Some(id),
                delay: delay.max(0.0),
                reps: reps.unwrap_or(1.0).max(0.0) as u32,
                done: 0,
                next: now + delay.max(0.0),
                paused_left: None,
                func: key,
                order,
            });
            Ok(())
        })?,
    )?;

    t.set(
        "Simple",
        lua.create_function(|lua, (delay, func): (f64, Function)| {
            let c = ctx(lua);
            let now = c.shared.lock().curtime;
            let order = c.next_timer_order();
            let key = lua.create_registry_value(func)?;
            c.timers.lock().push(Timer { id: None, delay, reps: 1, done: 0, next: now + delay.max(0.0), paused_left: None, func: key, order });
            Ok(())
        })?,
    )?;

    let remove = lua.create_function(|lua, id: Value| {
        let c = ctx(lua);
        let Some(id) = key_of(&id) else { return Ok(()) };
        let mut timers = c.timers.lock();
        if let Some(i) = find(&timers, &id) {
            let old = timers.remove(i);
            let _ = lua.remove_registry_value(old.func);
        }
        Ok(())
    })?;
    t.set("Remove", remove.clone())?;
    t.set("Destroy", remove)?;

    t.set(
        "Exists",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            Ok(key_of(&id).is_some_and(|id| find(&c.timers.lock(), &id).is_some()))
        })?,
    )?;

    t.set(
        "Adjust",
        lua.create_function(|lua, (id, delay, reps, func): (Value, f64, Option<f64>, Option<Function>)| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(false) };
            let now = c.shared.lock().curtime;
            let new_key = match func {
                Some(f) => Some(lua.create_registry_value(f)?),
                None => None,
            };
            let mut timers = c.timers.lock();
            let Some(i) = find(&timers, &id) else { return Ok(false) };
            let tm = &mut timers[i];
            tm.delay = delay.max(0.0);
            tm.next = now + tm.delay;
            if let Some(r) = reps {
                tm.reps = r.max(0.0) as u32;
            }
            if let Some(k) = new_key {
                let old = std::mem::replace(&mut tm.func, k);
                drop(timers);
                let _ = lua.remove_registry_value(old);
            }
            Ok(true)
        })?,
    )?;

    t.set(
        "Start",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(false) };
            let now = c.shared.lock().curtime;
            let mut timers = c.timers.lock();
            let Some(i) = find(&timers, &id) else { return Ok(false) };
            timers[i].done = 0;
            timers[i].next = now + timers[i].delay;
            timers[i].paused_left = None;
            Ok(true)
        })?,
    )?;

    t.set(
        "Stop",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(false) };
            let mut timers = c.timers.lock();
            let Some(i) = find(&timers, &id) else { return Ok(false) };
            timers[i].done = 0;
            timers[i].paused_left = Some(timers[i].delay);
            Ok(true)
        })?,
    )?;

    t.set(
        "Pause",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(false) };
            let now = c.shared.lock().curtime;
            let mut timers = c.timers.lock();
            let Some(i) = find(&timers, &id) else { return Ok(false) };
            if timers[i].paused_left.is_some() {
                return Ok(false);
            }
            timers[i].paused_left = Some((timers[i].next - now).max(0.0));
            Ok(true)
        })?,
    )?;

    t.set(
        "IsPaused",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(false) };
            let timers = c.timers.lock();
            Ok(find(&timers, &id).is_some_and(|i| timers[i].paused_left.is_some()))
        })?,
    )?;

    t.set(
        "UnPause",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(false) };
            let now = c.shared.lock().curtime;
            let mut timers = c.timers.lock();
            let Some(i) = find(&timers, &id) else { return Ok(false) };
            match timers[i].paused_left.take() {
                Some(left) => {
                    timers[i].next = now + left;
                    Ok(true)
                }
                None => Ok(false),
            }
        })?,
    )?;

    t.set(
        "Toggle",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(false) };
            let now = c.shared.lock().curtime;
            let mut timers = c.timers.lock();
            let Some(i) = find(&timers, &id) else { return Ok(false) };
            match timers[i].paused_left.take() {
                Some(left) => {
                    timers[i].next = now + left;
                    Ok(true)
                }
                None => {
                    timers[i].paused_left = Some((timers[i].next - now).max(0.0));
                    Ok(false)
                }
            }
        })?,
    )?;

    t.set(
        "TimeLeft",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(None) };
            let now = c.shared.lock().curtime;
            let timers = c.timers.lock();
            Ok(find(&timers, &id).map(|i| timers[i].paused_left.unwrap_or(timers[i].next - now)))
        })?,
    )?;

    t.set(
        "RepsLeft",
        lua.create_function(|lua, id: Value| {
            let c = ctx(lua);
            let Some(id) = key_of(&id) else { return Ok(None) };
            let timers = c.timers.lock();
            Ok(find(&timers, &id).map(|i| if timers[i].reps == 0 { 0 } else { timers[i].reps.saturating_sub(timers[i].done) }))
        })?,
    )?;

    t.set("Check", lua.create_function(|_, ()| Ok(()))?)?;
    t.set(
        "__lemni_dump",
        lua.create_function(|lua, ()| {
            let c = ctx(lua);
            let now = c.shared.lock().curtime;
            let out = lua.create_table()?;
            let timers = c.timers.lock();
            for (i, tm) in timers.iter().enumerate() {
                let e = lua.create_table()?;
                if let Some(id) = &tm.id {
                    e.set("id", id.as_str())?;
                }
                e.set("left", tm.paused_left.unwrap_or(tm.next - now))?;
                e.set("reps", if tm.reps == 0 { -1 } else { tm.reps as i64 - tm.done as i64 })?;
                e.set("paused", tm.paused_left.is_some())?;
                let f: Function = lua.registry_value(&tm.func)?;
                e.set("fn", f)?;
                out.set(i + 1, e)?;
            }
            Ok(out)
        })?,
    )?;
    lua.globals().set("timer", t)?;
    Ok(())
}

pub fn run_due(rt: &Runtime, now: f64) {
    run_due_lua(&rt.lua, now);
}

pub fn run_due_lua(lua: &Lua, now: f64) {
    let c = ctx(lua);
    let mut floor: Option<u64> = None;
    for _ in 0..1024 {
        let (due, top) = {
            let timers = c.timers.lock();
            let top = timers.iter().map(|t| t.order).max();
            let mut due: Vec<(u64, Option<String>)> = timers
                .iter()
                .filter(|t| t.paused_left.is_none() && t.next <= now && floor.is_none_or(|f| t.order > f))
                .map(|t| (t.order, t.id.clone()))
                .collect();
            due.sort_by_key(|d| d.0);
            (due, top)
        };
        if due.is_empty() {
            break;
        }
        floor = top.max(floor);
        run_batch(lua, &c, now, due);
    }
}

fn run_batch(lua: &Lua, c: &crate::Ctx, now: f64, due: Vec<(u64, Option<String>)>) {
    for (order, id) in due {
        let f: Function = {
            let mut timers = c.timers.lock();
            let i = match timers.binary_search_by_key(&order, |t| t.order) {
                Ok(i) => i,
                Err(_) => match timers.iter().position(|t| t.order == order) {
                    Some(i) => i,
                    None => continue,
                },
            };
            if timers[i].paused_left.is_some() || timers[i].next > now {
                continue;
            }
            let Ok(f) = lua.registry_value::<Function>(&timers[i].func) else { continue };
            let t = &mut timers[i];
            t.done += 1;
            let finished = t.reps != 0 && t.done >= t.reps;
            if finished {
                let old = timers.remove(i);
                let _ = lua.remove_registry_value(old.func);
            } else {
                t.next = if t.delay > 0.0 { t.next + t.delay } else { now };
                if t.next < now - 1.0 {
                    t.next = now + t.delay;
                }
            }
            f
        };
        if let Err(e) = f.call::<MultiValue>(()) {
            let msg = crate::format_error(&e);
            let tag = crate::error_tag(&msg);
            let info = f.info();
            let at = format!("[{} (line {})]", info.source.clone().unwrap_or_default(), info.line_defined.unwrap_or(0));
            match &id {
                Some(id) => c.print_error(&format!("\n{tag} {msg}\nTimer Failed! [{id}]{at}\n")),
                None => c.print_error(&format!("\n{tag} {msg}\nTimer Failed! [Simple]{at}\n")),
            }
            c.shared.lock().errors += 1;
        }
    }
}
