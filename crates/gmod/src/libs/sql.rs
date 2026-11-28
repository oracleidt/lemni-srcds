use crate::{ctx, Runtime};
use mlua::{Lua, Value, Variadic};
use parking_lot::Mutex;
use rusqlite::ffi;
use std::os::raw::{c_char, c_int};
use std::sync::Arc;

enum Cell {
    Null,
    Int(i64),
    Real(f64),
    Text(Vec<u8>),
}

enum Param {
    Null,
    Int(i64),
    Real(f64),
    Text(Vec<u8>),
}

type Row = Vec<(String, Cell, Vec<u8>)>;

unsafe fn errmsg(db: *mut ffi::sqlite3) -> String {
    let p = ffi::sqlite3_errmsg(db);
    if p.is_null() {
        return "unknown error".into();
    }
    std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
}

unsafe fn col_bytes(stmt: *mut ffi::sqlite3_stmt, i: c_int, blob: bool) -> Vec<u8> {
    let p = if blob { ffi::sqlite3_column_blob(stmt, i) as *const u8 } else { ffi::sqlite3_column_text(stmt, i) as *const u8 };
    let n = ffi::sqlite3_column_bytes(stmt, i);
    if p.is_null() || n <= 0 {
        return Vec::new();
    }
    std::slice::from_raw_parts(p, n as usize).to_vec()
}

unsafe fn run(db: *mut ffi::sqlite3, sql: &[u8], params: Option<&[Param]>) -> Result<Vec<Row>, String> {
    let mut rows: Vec<Row> = Vec::new();
    let start = sql.as_ptr();
    let end = start.add(sql.len());
    let mut cur = start;
    loop {
        let remaining = end.offset_from(cur) as usize;
        if remaining == 0 {
            break;
        }
        let mut stmt: *mut ffi::sqlite3_stmt = std::ptr::null_mut();
        let mut tail: *const c_char = std::ptr::null();
        let rc = ffi::sqlite3_prepare_v2(db, cur as *const c_char, remaining.min(c_int::MAX as usize) as c_int, &mut stmt, &mut tail);
        if rc != ffi::SQLITE_OK {
            if !stmt.is_null() {
                ffi::sqlite3_finalize(stmt);
            }
            return Err(errmsg(db));
        }
        let next = if tail.is_null() { end } else { tail as *const u8 };
        if stmt.is_null() {
            if next <= cur {
                break;
            }
            cur = next;
            continue;
        }
        if let Some(ps) = params {
            let want = ffi::sqlite3_bind_parameter_count(stmt);
            if want as usize != ps.len() {
                ffi::sqlite3_finalize(stmt);
                return Err(format!("wrong number of parameters: query expects {want}, got {}", ps.len()));
            }
            for (i, p) in ps.iter().enumerate() {
                let idx = (i + 1) as c_int;
                let r = match p {
                    Param::Null => ffi::sqlite3_bind_null(stmt, idx),
                    Param::Int(v) => ffi::sqlite3_bind_int64(stmt, idx, *v),
                    Param::Real(v) => ffi::sqlite3_bind_double(stmt, idx, *v),
                    Param::Text(b) => ffi::sqlite3_bind_text(stmt, idx, b.as_ptr() as *const c_char, b.len() as c_int, ffi::SQLITE_TRANSIENT()),
                };
                if r != ffi::SQLITE_OK {
                    let e = errmsg(db);
                    ffi::sqlite3_finalize(stmt);
                    return Err(e);
                }
            }
        }
        let ncol = ffi::sqlite3_column_count(stmt);
        let names: Vec<String> = (0..ncol)
            .map(|i| {
                let p = ffi::sqlite3_column_name(stmt, i);
                if p.is_null() {
                    String::new()
                } else {
                    std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
                }
            })
            .collect();
        loop {
            let rc = ffi::sqlite3_step(stmt);
            if rc == ffi::SQLITE_ROW {
                let mut row: Row = Vec::with_capacity(ncol as usize);
                for i in 0..ncol {
                    let ty = ffi::sqlite3_column_type(stmt, i);
                    let cell = match ty {
                        ffi::SQLITE_NULL => Cell::Null,
                        ffi::SQLITE_INTEGER => Cell::Int(ffi::sqlite3_column_int64(stmt, i)),
                        ffi::SQLITE_FLOAT => Cell::Real(ffi::sqlite3_column_double(stmt, i)),
                        ffi::SQLITE_BLOB => Cell::Text(col_bytes(stmt, i, true)),
                        _ => Cell::Text(col_bytes(stmt, i, false)),
                    };
                    let text = if matches!(cell, Cell::Null) { Vec::new() } else { col_bytes(stmt, i, false) };
                    row.push((names[i as usize].clone(), cell, text));
                }
                rows.push(row);
            } else if rc == ffi::SQLITE_DONE {
                break;
            } else {
                let e = errmsg(db);
                ffi::sqlite3_finalize(stmt);
                return Err(e);
            }
        }
        ffi::sqlite3_finalize(stmt);
        if params.is_some() || next <= cur {
            break;
        }
        cur = next;
    }
    Ok(rows)
}

fn to_param(v: &Value) -> Option<Param> {
    Some(match v {
        Value::Nil => Param::Null,
        Value::Boolean(b) => Param::Int(*b as i64),
        Value::Integer(i) => Param::Int(*i),
        Value::Number(n) => {
            if n.fract() == 0.0 && n.abs() < 9.2e18 {
                Param::Int(*n as i64)
            } else {
                Param::Real(*n)
            }
        }
        Value::String(s) => Param::Text(s.as_bytes().to_vec()),
        _ => return None,
    })
}

fn set_error(lua: &Lua, e: Option<&str>) {
    if let Ok(t) = lua.globals().get::<mlua::Table>("sql") {
        let _ = t.raw_set("m_strError", e);
    }
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    let db_path = {
        let sh = rt.shared.lock();
        sh.data_dir.parent().map(|p| p.join("sv.db")).unwrap_or_else(|| std::path::PathBuf::from("sv.db"))
    };
    let conn = rusqlite::Connection::open(&db_path).or_else(|_| rusqlite::Connection::open_in_memory()).map_err(mlua::Error::external)?;
    let _ = conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;");
    let conn = Arc::new(Mutex::new(conn));
    let last_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let t = lua.create_table()?;

    let c2 = conn.clone();
    let le = last_error.clone();
    t.set(
        "Query",
        lua.create_function(move |lua: &Lua, q: mlua::String| {
            let rows = {
                let conn = c2.lock();
                unsafe { run(conn.handle(), &q.as_bytes(), None) }
            };
            let rows = match rows {
                Ok(r) => r,
                Err(e) => {
                    set_error(lua, Some(&e));
                    *le.lock() = Some(e);
                    return Ok(Value::Boolean(false));
                }
            };
            set_error(lua, None);
            *le.lock() = None;
            if rows.is_empty() {
                return Ok(Value::Nil);
            }
            let out = lua.create_table_with_capacity(rows.len(), 0)?;
            for (n, row) in rows.into_iter().enumerate() {
                let r = lua.create_table()?;
                for (name, cell, text) in row {
                    match cell {
                        Cell::Null => r.set(name, "NULL")?,
                        Cell::Text(b) => r.set(name, lua.create_string(&b)?)?,
                        _ => r.set(name, lua.create_string(&text)?)?,
                    }
                }
                out.raw_set(n + 1, r)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;

    let c3 = conn.clone();
    let le = last_error.clone();
    t.set(
        "QueryTyped",
        lua.create_function(move |lua: &Lua, (q, args): (mlua::String, Variadic<Value>)| {
            let mut params = Vec::with_capacity(args.len());
            for (i, a) in args.iter().enumerate() {
                match to_param(a) {
                    Some(p) => params.push(p),
                    None => {
                        let e = format!("unsupported parameter type at index {}", i + 1);
                        set_error(lua, Some(&e));
                        *le.lock() = Some(e);
                        return Ok(Value::Boolean(false));
                    }
                }
            }
            let rows = {
                let conn = c3.lock();
                unsafe { run(conn.handle(), &q.as_bytes(), Some(&params)) }
            };
            let rows = match rows {
                Ok(r) => r,
                Err(e) => {
                    set_error(lua, Some(&e));
                    *le.lock() = Some(e);
                    return Ok(Value::Boolean(false));
                }
            };
            set_error(lua, None);
            *le.lock() = None;
            let out = lua.create_table_with_capacity(rows.len(), 0)?;
            for (n, row) in rows.into_iter().enumerate() {
                let r = lua.create_table()?;
                for (name, cell, _) in row {
                    match cell {
                        Cell::Null => {}
                        Cell::Int(i) => {
                            if i.unsigned_abs() > 9_007_199_254_740_991 {
                                r.set(name, i.to_string())?
                            } else {
                                r.set(name, i as f64)?
                            }
                        }
                        Cell::Real(f) => r.set(name, f)?,
                        Cell::Text(b) => r.set(name, lua.create_string(&b)?)?,
                    }
                }
                out.raw_set(n + 1, r)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    let le = last_error.clone();
    t.set("LastError", lua.create_function(move |_, ()| Ok(le.lock().clone()))?)?;
    lua.globals().set("sql", t)?;
    let _ = ctx(lua);
    Ok(())
}
