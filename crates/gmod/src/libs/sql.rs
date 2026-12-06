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

struct StmtCache {
    map: std::collections::HashMap<Vec<u8>, *mut ffi::sqlite3_stmt>,
    order: std::collections::VecDeque<Vec<u8>>,
}

impl StmtCache {
    fn new() -> Self {
        StmtCache { map: std::collections::HashMap::new(), order: std::collections::VecDeque::new() }
    }
    fn get(&self, sql: &[u8]) -> Option<*mut ffi::sqlite3_stmt> {
        self.map.get(sql).copied()
    }
    fn done(stmt: *mut ffi::sqlite3_stmt) {
        unsafe {
            ffi::sqlite3_reset(stmt);
            ffi::sqlite3_clear_bindings(stmt);
        }
    }
    fn remove(&mut self, sql: &[u8]) {
        if let Some(st) = self.map.remove(sql) {
            unsafe { ffi::sqlite3_finalize(st) };
        }
        if let Some(i) = self.order.iter().position(|k| k.as_slice() == sql) {
            self.order.remove(i);
        }
    }
    fn put(&mut self, sql: &[u8], stmt: *mut ffi::sqlite3_stmt) {
        Self::done(stmt);
        if let Some(old) = self.map.insert(sql.to_vec(), stmt) {
            unsafe { ffi::sqlite3_finalize(old) };
            return;
        }
        self.order.push_back(sql.to_vec());
        while self.order.len() > 64 {
            if let Some(k) = self.order.pop_front() {
                if let Some(st) = self.map.remove(&k) {
                    unsafe { ffi::sqlite3_finalize(st) };
                }
            }
        }
    }
}

impl Drop for StmtCache {
    fn drop(&mut self) {
        for (_, st) in self.map.drain() {
            unsafe { ffi::sqlite3_finalize(st) };
        }
    }
}

struct Db {
    cache: StmtCache,
    conn: rusqlite::Connection,
}

unsafe impl Send for Db {}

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

unsafe fn run_db(d: &mut Db, sql: &[u8], params: Option<&[Param]>) -> Result<Vec<Row>, String> {
    let db = d.conn.handle();
    if let Some(stmt) = d.cache.get(sql) {
        let r = exec_stmt(db, stmt, params);
        match &r {
            Ok(_) => StmtCache::done(stmt),
            Err(_) => d.cache.remove(sql),
        }
        return r;
    }
    let mut stmt: *mut ffi::sqlite3_stmt = std::ptr::null_mut();
    let mut tail: *const c_char = std::ptr::null();
    let rc = ffi::sqlite3_prepare_v2(db, sql.as_ptr() as *const c_char, sql.len().min(c_int::MAX as usize) as c_int, &mut stmt, &mut tail);
    let single = rc == ffi::SQLITE_OK && !stmt.is_null() && {
        let end = sql.as_ptr().add(sql.len());
        let mut p = if tail.is_null() { end } else { tail as *const u8 };
        while p < end && (*p == b' ' || *p == b'\t' || *p == b'\n' || *p == b'\r' || *p == b';') {
            p = p.add(1);
        }
        p >= end
    };
    if !single {
        if !stmt.is_null() {
            ffi::sqlite3_finalize(stmt);
        }
        return run(db, sql, params);
    }
    let r = exec_stmt(db, stmt, params);
    match &r {
        Ok(_) => d.cache.put(sql, stmt),
        Err(_) => {
            ffi::sqlite3_finalize(stmt);
        }
    }
    r
}

unsafe fn no_statements(d: &mut Db, sql: &[u8]) -> bool {
    if sql.iter().all(|c| c.is_ascii_whitespace() || *c == b';') {
        return true;
    }
    if !sql.windows(2).any(|w| w == b"--" || w == b"/*") {
        return false;
    }
    let db = d.conn.handle();
    let end = sql.as_ptr().add(sql.len());
    let mut cur = sql.as_ptr();
    while cur < end {
        let mut stmt: *mut ffi::sqlite3_stmt = std::ptr::null_mut();
        let mut tail: *const c_char = std::ptr::null();
        let rc = ffi::sqlite3_prepare_v2(db, cur as *const c_char, (end.offset_from(cur) as usize).min(c_int::MAX as usize) as c_int, &mut stmt, &mut tail);
        if !stmt.is_null() {
            ffi::sqlite3_finalize(stmt);
            return false;
        }
        if rc != ffi::SQLITE_OK {
            return false;
        }
        let next = if tail.is_null() { end } else { tail as *const u8 };
        if next <= cur {
            break;
        }
        cur = next;
    }
    true
}

unsafe fn exec_stmt(db: *mut ffi::sqlite3, stmt: *mut ffi::sqlite3_stmt, params: Option<&[Param]>) -> Result<Vec<Row>, String> {
    let mut rows: Vec<Row> = Vec::new();
    if let Some(ps) = params {
        let want = ffi::sqlite3_bind_parameter_count(stmt);
        if want as usize != ps.len() {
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
                return Err(errmsg(db));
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
            return Err(errmsg(db));
        }
    }
    Ok(rows)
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

type SqlState = (Arc<Mutex<Db>>, Arc<Mutex<Option<String>>>);

static SQLQ: Mutex<Option<SqlState>> = Mutex::new(None);

unsafe fn raw_set_error(l: *mut mlua::ffi::lua_State, e: Option<&str>) {
    use mlua::ffi as lf;
    lf::lua_getfield(l, lf::LUA_GLOBALSINDEX, c"sql".as_ptr());
    if lf::lua_type(l, -1) == lf::LUA_TTABLE {
        lf::lua_pushlstring(l, c"m_strError".as_ptr(), 10);
        match e {
            Some(m) => {
                lf::lua_pushlstring(l, m.as_ptr() as *const c_char, m.len());
            }
            None => lf::lua_pushnil(l),
        }
        lf::lua_rawset(l, -3);
    }
    lf::lua_settop(l, -2);
}

unsafe extern "C-unwind" fn sql_query_raw(l: *mut mlua::ffi::lua_State) -> c_int {
    use mlua::ffi as lf;
    let mut len = 0usize;
    let p = lf::luaL_checklstring(l, 1, &mut len);
    let st = SQLQ.lock().clone();
    let Some((db, le)) = st else {
        lf::lua_pushboolean(l, 0);
        return 1;
    };
    if len == 0 {
        raw_set_error(l, Some("No Query"));
        *le.lock() = Some("No Query".into());
        lf::lua_pushboolean(l, 0);
        return 1;
    }
    let rows = {
        let mut conn = db.lock();
        run_db(&mut conn, std::slice::from_raw_parts(p as *const u8, len), None)
    };
    let rows = match rows {
        Ok(r) => r,
        Err(e) => {
            raw_set_error(l, Some(&e));
            *le.lock() = Some(e);
            lf::lua_pushboolean(l, 0);
            return 1;
        }
    };
    if rows.is_empty() {
        lf::lua_pushnil(l);
        return 1;
    }
    lf::lua_createtable(l, rows.len().min(i32::MAX as usize) as c_int, 0);
    for (n, row) in rows.iter().enumerate() {
        lf::lua_createtable(l, 0, row.len().min(i32::MAX as usize) as c_int);
        for (name, cell, text) in row {
            lf::lua_pushlstring(l, name.as_ptr() as *const c_char, name.len());
            let v: &[u8] = match cell {
                Cell::Null => b"NULL",
                Cell::Text(b) => b,
                _ => text,
            };
            lf::lua_pushlstring(l, v.as_ptr() as *const c_char, v.len());
            lf::lua_rawset(l, -3);
        }
        lf::lua_rawseti(l, -2, (n + 1) as _);
    }
    1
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
    let _ = conn.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA synchronous=NORMAL;");
    let conn = Arc::new(Mutex::new(Db { cache: StmtCache::new(), conn }));
    let last_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let t = lua.create_table()?;

    *SQLQ.lock() = Some((conn.clone(), last_error.clone()));
    t.set("Query", unsafe { lua.create_c_function(sql_query_raw)? })?;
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
                let mut conn = c3.lock();
                unsafe { run_db(&mut conn, &q.as_bytes(), Some(&params)) }
            };
            let rows = match rows {
                Ok(r) => r,
                Err(e) => {
                    set_error(lua, Some(&e));
                    *le.lock() = Some(e);
                    return Ok(Value::Boolean(false));
                }
            };
            if rows.is_empty() && unsafe { no_statements(&mut c3.lock(), &q.as_bytes()) } {
                let e = unsafe { errmsg(c3.lock().conn.handle()) };
                set_error(lua, Some(&e));
                *le.lock() = Some(e);
                return Ok(Value::Boolean(false));
            }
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
