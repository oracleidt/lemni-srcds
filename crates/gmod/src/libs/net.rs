use crate::engine::{EngineCmd, Target};
use crate::{ctx, Runtime};
use bitbuf::{cint, BitReader, BitWriter, COORD_DENOMINATOR, COORD_FRACTIONAL_BITS, COORD_INTEGER_BITS, COORD_RESOLUTION, NORMAL_DENOMINATOR, NORMAL_FRACTIONAL_BITS, NORMAL_RESOLUTION};
use mlua::{Lua, Value};
use parking_lot::Mutex;
use std::sync::Arc;

pub const MAX_NET_BYTES: usize = 65536;
const MAX_NET_BITS: usize = MAX_NET_BYTES * 8;

pub struct NetBuf {
    pub w: BitWriter,
    pub overflow: bool,
}

impl NetBuf {
    fn left(&self) -> usize {
        MAX_NET_BITS - self.w.bits_written()
    }

    fn one_bit(&mut self, b: bool) {
        if self.overflow {
            return;
        }
        if self.left() == 0 {
            self.overflow = true;
            return;
        }
        self.w.write_bit(b);
    }

    fn ubits(&mut self, v: u64, n: u32) {
        if n == 0 {
            return;
        }
        let left = self.left();
        if left < n as usize {
            let mut k = left;
            while k > 0 {
                let c = k.min(64);
                self.w.write_bits_u64(0, c as u32);
                k -= c;
            }
            self.overflow = true;
            return;
        }
        self.w.write_bits_u64(v, n);
    }

    fn sbits(&mut self, v: i32, n: u32) {
        if n == 0 {
            return;
        }
        self.ubits(v as u32 as u64, n - 1);
        self.one_bit(v < 0);
    }

    fn raw_u64(&mut self, v: u64, n: u32) {
        if self.left() < n as usize {
            self.overflow = true;
            return;
        }
        self.w.write_bits_u64(v, n);
    }

    fn bytes(&mut self, b: &[u8]) {
        if self.left() < b.len() * 8 {
            self.overflow = true;
            return;
        }
        self.w.write_bytes(b);
    }

    fn string(&mut self, b: &[u8]) {
        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        if !self.overflow && self.left() >= (end + 1) * 8 {
            self.w.write_cstr_bytes(&b[..end]);
            return;
        }
        for &c in b[..end].iter().chain(std::iter::once(&0u8)) {
            self.sbits(c as i8 as i32, 8);
        }
    }

    fn coord(&mut self, f: f32) {
        let sign = f <= -COORD_RESOLUTION;
        let intval = cint(f.abs());
        let fract = cint(f * COORD_DENOMINATOR as f32).wrapping_abs() & (COORD_DENOMINATOR - 1);
        self.one_bit(intval != 0);
        self.one_bit(fract != 0);
        if intval != 0 || fract != 0 {
            self.one_bit(sign);
            if intval != 0 {
                self.ubits(intval.wrapping_sub(1) as u32 as u64, COORD_INTEGER_BITS);
            }
            if fract != 0 {
                self.ubits(fract as u32 as u64, COORD_FRACTIONAL_BITS);
            }
        }
    }

    fn vec3_coord(&mut self, v: [f32; 3]) {
        let has = v.map(|x| x >= COORD_RESOLUTION || x <= -COORD_RESOLUTION);
        for h in has {
            self.one_bit(h);
        }
        for i in 0..3 {
            if has[i] {
                self.coord(v[i]);
            }
        }
    }

    fn normal(&mut self, f: f32) {
        let fract = cint(f * NORMAL_DENOMINATOR as f32).wrapping_abs().min(NORMAL_DENOMINATOR);
        self.one_bit(f <= -NORMAL_RESOLUTION);
        self.ubits(fract as u32 as u64, NORMAL_FRACTIONAL_BITS);
    }

    fn vec3_normal(&mut self, v: [f32; 3]) {
        let hx = v[0] >= NORMAL_RESOLUTION || v[0] <= -NORMAL_RESOLUTION;
        let hy = v[1] >= NORMAL_RESOLUTION || v[1] <= -NORMAL_RESOLUTION;
        self.one_bit(hx);
        self.one_bit(hy);
        if hx {
            self.normal(v[0]);
        }
        if hy {
            self.normal(v[1]);
        }
        self.one_bit(v[2] <= -NORMAL_RESOLUTION);
    }
}

#[derive(Default)]
pub struct NetState {
    pub out: Option<(NetBuf, bool)>,
    pub out_name: String,
    pub incoming: Option<(Vec<u8>, usize, usize)>,
    pub um: Option<(u8, Target, BitWriter, bool)>,
    pub spare: Option<BitWriter>,
}

fn bad(pos: usize, to: &str) -> mlua::Error {
    mlua::Error::BadArgument { to: None, pos, name: None, cause: Arc::new(mlua::Error::FromLuaConversionError { from: "", to: to.into(), message: None }) }
}

fn num(lua: &Lua, v: &Value, pos: usize) -> mlua::Result<f64> {
    match v {
        Value::Integer(i) => Ok(*i as f64),
        Value::Number(n) => Ok(*n),
        Value::String(_) => lua.coerce_number(v.clone()).ok().flatten().ok_or_else(|| bad(pos, "number")),
        _ => Err(bad(pos, "number")),
    }
}

fn opt_num(lua: &Lua, v: &Value, pos: usize) -> mlua::Result<Option<f64>> {
    match v {
        Value::Nil => Ok(None),
        _ => num(lua, v, pos).map(Some),
    }
}

fn strb(lua: &Lua, v: &Value, pos: usize) -> mlua::Result<Vec<u8>> {
    match v {
        Value::String(s) => Ok(s.as_bytes().to_vec()),
        Value::Integer(_) | Value::Number(_) => lua.coerce_string(v.clone()).ok().flatten().map(|s| s.as_bytes().to_vec()).ok_or_else(|| bad(pos, "string")),
        _ => Err(bad(pos, "string")),
    }
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Nil | Value::Boolean(false) => false,
        Value::Integer(i) => *i != 0,
        Value::Number(n) => *n != 0.0,
        _ => true,
    }
}

fn to_bits(f: f64) -> u32 {
    if f.is_nan() || f <= 0.0 {
        0
    } else if f >= 32.0 {
        32
    } else {
        f as u32
    }
}

fn cint_f64(f: f64) -> i32 {
    if f.is_nan() || f >= 2147483648.0 || f < -2147483648.0 {
        i32::MIN
    } else {
        f as i32
    }
}

fn cuint_f64(f: f64) -> u32 {
    if f.is_nan() || f >= 9223372036854775808.0 || f < -9223372036854775808.0 {
        0
    } else {
        (f as i64) as u32
    }
}

fn parse_u64_prefix(b: &[u8]) -> u64 {
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || (9..=13).contains(&b[i])) {
        i += 1;
    }
    if i < b.len() && b[i] == b'+' {
        i += 1;
    }
    let mut v: u64 = 0;
    let mut any = false;
    while i < b.len() && b[i].is_ascii_digit() {
        any = true;
        match v.checked_mul(10).and_then(|x| x.checked_add((b[i] - b'0') as u64)) {
            Some(x) => v = x,
            None => return u64::MAX,
        }
        i += 1;
    }
    if any {
        v
    } else {
        0
    }
}

fn started(st: &Arc<Mutex<NetState>>) -> bool {
    st.lock().out.is_some()
}

fn reading(st: &Arc<Mutex<NetState>>) -> bool {
    st.lock().incoming.is_some()
}

fn with_out(st: &Arc<Mutex<NetState>>, f: impl FnOnce(&mut NetBuf)) {
    if let Some((w, _)) = st.lock().out.as_mut() {
        f(w);
    }
}

fn with_in<R: Default>(st: &Arc<Mutex<NetState>>, f: impl FnOnce(&mut BitReader) -> bitbuf::Result<R>) -> R {
    let mut g = st.lock();
    let Some((data, pos, end)) = g.incoming.as_mut() else { return R::default() };
    let mut r = BitReader::with_bits(data, *end);
    if r.seek(*pos).is_err() {
        return R::default();
    }
    match f(&mut r) {
        Ok(v) => {
            *pos = r.pos();
            v
        }
        Err(_) => {
            *pos = *end;
            R::default()
        }
    }
}

fn none() -> mlua::MultiValue {
    mlua::MultiValue::new()
}

fn one(v: impl mlua::IntoLuaMulti, lua: &Lua) -> mlua::Result<mlua::MultiValue> {
    v.into_lua_multi(lua)
}

fn targets_of(lua: &Lua, v: &Value) -> Vec<u32> {
    let idx_of: Option<mlua::Function> = crate::ienv(&lua).get("__lemni_entindex").ok();
    let one = |x: &Value| -> Option<u32> { idx_of.as_ref().and_then(|f| f.call::<Option<u32>>(x.clone()).ok().flatten()) };
    match v {
        Value::Table(t) => {
            let mut out = Vec::new();
            if let Ok(Value::Function(f)) = t.get::<Value>("GetPlayers") {
                if let Ok(Value::Table(list)) = f.call::<Value>(t.clone()) {
                    for x in list.sequence_values::<Value>().flatten() {
                        out.extend(one(&x));
                    }
                    return out;
                }
            }
            for x in t.clone().sequence_values::<Value>().flatten() {
                out.extend(one(&x));
            }
            out
        }
        Value::UserData(_) => {
            let fp: Option<mlua::Function> = crate::ienv(&lua).get("__lemni_filter_players").ok();
            if let Some(Value::Table(list)) = fp.and_then(|f| f.call::<Value>(v.clone()).ok()) {
                return list.sequence_values::<Value>().flatten().filter_map(|x| one(&x)).collect();
            }
            one(v).into_iter().collect()
        }
        other => one(other).into_iter().collect(),
    }
}

pub static NET_LISTENERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn set_net_listeners(any: bool) {
    NET_LISTENERS.store(any, std::sync::atomic::Ordering::Relaxed);
}

static FNET: parking_lot::RwLock<Option<Arc<Mutex<NetState>>>> = parking_lot::RwLock::new(None);

static FNET_GEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

thread_local! {
    static FNET_TL: std::cell::RefCell<(u32, Option<Arc<Mutex<NetState>>>)> = const { std::cell::RefCell::new((0, None)) };
}

fn fnet<R>(def: R, f: impl FnOnce(&mut NetState) -> R) -> R {
    let gen = FNET_GEN.load(std::sync::atomic::Ordering::Acquire);
    FNET_TL.with(|c| {
        if c.borrow().0 != gen {
            *c.borrow_mut() = (gen, FNET.read().clone());
        }
        let b = c.borrow();
        match b.1.as_ref() {
            Some(s) => f(&mut s.lock()),
            None => def,
        }
    })
}

extern "C" fn ffi_start(id: u32, unrel: i32) -> i32 {
    fnet(0, |g| {
        if g.out.is_some() {
            return 0;
        }
        let mut w = g.spare.take().unwrap_or_else(|| BitWriter::with_capacity(64));
        w.write_u8(0);
        w.write_u16(id as u16);
        g.out = Some((NetBuf { w, overflow: false }, unrel != 0));
        1
    })
}

extern "C" fn ffi_started() -> i32 {
    fnet(0, |g| g.out.is_some() as i32)
}

extern "C" fn ffi_wuint(v: f64, bits: f64, signed: i32) {
    fnet((), |g| {
        if let Some((w, _)) = g.out.as_mut() {
            let bits = to_bits(bits);
            if signed != 0 {
                w.sbits(cint_f64(v), bits);
            } else {
                w.ubits(cuint_f64(v) as u64, bits);
            }
        }
    })
}

extern "C" fn ffi_wstr(p: *const u8, len: usize) {
    if p.is_null() {
        return;
    }
    let b = unsafe { std::slice::from_raw_parts(p, len) };
    fnet((), |g| {
        if let Some((w, _)) = g.out.as_mut() {
            w.string(b);
        }
    })
}

extern "C" fn ffi_wnum(v: f64, kind: i32) {
    fnet((), |g| {
        if let Some((w, _)) = g.out.as_mut() {
            match kind {
                0 => w.raw_u64((v as f32).to_bits() as u64, 32),
                1 => w.raw_u64(v.to_bits(), 64),
                _ => w.one_bit(v != 0.0),
            }
        }
    })
}

extern "C" fn ffi_wvec(x: f64, y: f64, z: f64, kind: i32) {
    fnet((), |g| {
        if let Some((w, _)) = g.out.as_mut() {
            let v = [x as f32, y as f32, z as f32];
            if kind == 2 {
                w.vec3_normal(v);
            } else {
                w.vec3_coord(v);
            }
        }
    })
}

extern "C" fn ffi_send(list: *const u32, n: i32, mode: i32) {
    if list.is_null() || n < 0 {
        return;
    }
    if n == 0 || !NET_LISTENERS.load(std::sync::atomic::Ordering::Relaxed) {
        if mode != 1 || !NET_LISTENERS.load(std::sync::atomic::Ordering::Relaxed) {
            fnet((), |g| {
                if let Some((mut b, _)) = g.out.take() {
                    b.w.clear();
                    g.spare = Some(b.w);
                }
            });
            return;
        }
    }
    let ids = unsafe { std::slice::from_raw_parts(list, n as usize) }.to_vec();
    let Some((b, unreliable)) = fnet(None, |g| g.out.take()) else { return };
    if b.overflow {
        return;
    }
    let bits = b.w.bits_written();
    let target = if mode == 1 { Target::AllExcept(ids) } else { Target::Players(ids) };
    let mut data = Some(b.w.into_bytes());
    let mut tgt = Some(target);
    if !crate::ffiapi::with_direct(|e| e.push_net(tgt.take().unwrap_or(Target::All), data.take().unwrap_or_default(), bits, unreliable)) {
        if let (Some(data), Some(target)) = (data, tgt) {
            crate::ffiapi::with_mut((), |e| e.command(EngineCmd::Net { target, data, bits, unreliable }));
        }
    }
}

extern "C" fn ffi_broadcast() {
    if !NET_LISTENERS.load(std::sync::atomic::Ordering::Relaxed) {
        fnet((), |g| {
            if let Some((mut b, _)) = g.out.take() {
                b.w.clear();
                g.spare = Some(b.w);
            }
        });
        return;
    }
    let Some((b, unreliable)) = fnet(None, |g| g.out.take()) else { return };
    if b.overflow {
        return;
    }
    let bits = b.w.bits_written();
    let mut data = Some(b.w.into_bytes());
    if !crate::ffiapi::with_direct(|e| e.push_net(Target::All, data.take().unwrap_or_default(), bits, unreliable)) {
        if let Some(data) = data {
            crate::ffiapi::with_mut((), |e| e.command(EngineCmd::Net { target: Target::All, data, bits, unreliable }));
        }
    }
}

pub fn install(rt: &Runtime, st: Arc<Mutex<NetState>>) -> mlua::Result<()> {
    let lua = &rt.lua;
    let n = lua.create_table()?;
    *FNET.write() = Some(st.clone());
    FNET_GEN.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    let ff = lua.create_table()?;
    ff.set("start", ffi_start as extern "C" fn(u32, i32) -> i32 as usize as f64)?;
    ff.set("started", ffi_started as extern "C" fn() -> i32 as usize as f64)?;
    ff.set("wuint", ffi_wuint as extern "C" fn(f64, f64, i32) as usize as f64)?;
    ff.set("broadcast", ffi_broadcast as extern "C" fn() as usize as f64)?;
    ff.set("wstr", ffi_wstr as extern "C" fn(*const u8, usize) as usize as f64)?;
    ff.set("wnum", ffi_wnum as extern "C" fn(f64, i32) as usize as f64)?;
    ff.set("wvec", ffi_wvec as extern "C" fn(f64, f64, f64, i32) as usize as f64)?;
    ff.set("send", ffi_send as extern "C" fn(*const u32, i32, i32) as usize as f64)?;
    n.set("__ffi", ff)?;
    let s2 = st.clone();
    n.set(
        "__setprev",
        lua.create_function(move |_, name: mlua::String| {
            s2.lock().out_name = String::from_utf8_lossy(&name.as_bytes()).into_owned();
            Ok(())
        })?,
    )?;
    n.set(
        "__id",
        lua.create_function(|lua, name: mlua::String| Ok(ctx(lua).shared.lock().net_lookup.get(&String::from_utf8_lossy(&name.as_bytes()).to_ascii_lowercase()).copied()))?,
    )?;

    let s = st.clone();
    n.set(
        "Start",
        lua.create_function(move |lua, (name, unreliable): (Value, Value)| {
            let name = String::from_utf8_lossy(&strb(lua, &name, 1)?).into_owned();
            let prev = s.lock().out_name.clone();
            if started(&s) {
                let c = ctx(lua);
                c.shared.lock().errors += 1;
                let lvl = if lua.inspect_stack(1).is_some_and(|d| crate::is_internal_src(d.source().source.as_deref().unwrap_or(""))) { 2 } else { 1 };
                let stk = crate::lua_stack(lua, lvl);
                c.print_error(&format!("\n{} Warning! A net message ({prev}) is already started! Discarding in favor of the new message! ({name})\n{}\n", crate::error_tag(&stk), stk));
            }
            let c = ctx(lua);
            let id = c.shared.lock().net_lookup.get(&name.to_ascii_lowercase()).copied();
            let Some(id) = id else {
                return Err(mlua::Error::runtime("Calling net.Start with unpooled message name! (Did you forget to call util.AddNetworkString serverside?)"));
            };
            let mut w = BitWriter::with_capacity(256);
            w.write_u8(0);
            w.write_u16(id);
            let mut g = s.lock();
            g.out = Some((NetBuf { w, overflow: false }, truthy(&unreliable)));
            g.out_name = name;
            Ok(true)
        })?,
    )?;

    let finish = |lua: &Lua, st: &Arc<Mutex<NetState>>, target: Target| -> mlua::Result<()> {
        let Some((b, unreliable)) = st.lock().out.take() else { return Ok(()) };
        if b.overflow {
            return Ok(());
        }
        let bits = b.w.bits_written();
        ctx(lua).engine.lock().command(EngineCmd::Net { target, data: b.w.into_bytes(), bits, unreliable });
        Ok(())
    };

    let s = st.clone();
    n.set("Send", lua.create_function(move |lua, v: Value| finish(lua, &s, Target::Players(targets_of(lua, &v))))?)?;
    let s = st.clone();
    n.set("SendOmit", lua.create_function(move |lua, v: Value| finish(lua, &s, Target::AllExcept(targets_of(lua, &v))))?)?;
    let s = st.clone();
    n.set("Broadcast", lua.create_function(move |lua, ()| finish(lua, &s, Target::All))?)?;
    let s = st.clone();
    n.set("SendPVS", lua.create_function(move |lua, _: Value| finish(lua, &s, Target::All))?)?;
    let s = st.clone();
    n.set("SendPAS", lua.create_function(move |lua, _: Value| finish(lua, &s, Target::All))?)?;
    let s = st.clone();
    n.set("Abort", lua.create_function(move |_, ()| {
        s.lock().out = None;
        Ok(())
    })?)?;
    let s = st.clone();
    n.set(
        "BytesWritten",
        lua.create_function(move |_, ()| {
            let g = s.lock();
            Ok(match g.out.as_ref() {
                Some((b, _)) => mlua::MultiValue::from_vec(vec![Value::Integer(b.w.bytes_written() as i64), Value::Integer(b.w.bits_written() as i64)]),
                None => none(),
            })
        })?,
    )?;
    let s = st.clone();
    n.set(
        "BytesLeft",
        lua.create_function(move |_, ()| {
            let g = s.lock();
            Ok(match g.incoming.as_ref() {
                Some((_, p, e)) => mlua::MultiValue::from_vec(vec![Value::Integer(((e - p) / 8) as i64), Value::Integer((e - p) as i64)]),
                None => none(),
            })
        })?,
    )?;
    let s = st.clone();
    crate::ienv(&lua).set("__lemni_net_started", lua.create_function(move |_, ()| Ok(started(&s)))?)?;
    let s = st.clone();
    crate::ienv(&lua).set("__lemni_net_reading", lua.create_function(move |_, ()| Ok(reading(&s)))?)?;

    let s = st.clone();
    n.set(
        "WriteString",
        lua.create_function(move |lua, (v,): (Value,)| {
            if started(&s) {
                let b = strb(lua, &v, 1)?;
                with_out(&s, |w| w.string(&b));
            }
            Ok(())
        })?,
    )?;
    let s = st.clone();
    n.set(
        "WriteBit",
        lua.create_function(move |_, (v,): (Value,)| {
            with_out(&s, |w| w.one_bit(truthy(&v)));
            Ok(())
        })?,
    )?;
    let s = st.clone();
    n.set(
        "WriteFloat",
        lua.create_function(move |lua, (v,): (Value,)| {
            if started(&s) {
                let f = num(lua, &v, 1)?;
                with_out(&s, |w| w.raw_u64((f as f32).to_bits() as u64, 32));
            }
            Ok(())
        })?,
    )?;
    let s = st.clone();
    n.set(
        "WriteDouble",
        lua.create_function(move |lua, (v,): (Value,)| {
            if started(&s) {
                let f = num(lua, &v, 1)?;
                with_out(&s, |w| w.raw_u64(f.to_bits(), 64));
            }
            Ok(())
        })?,
    )?;
    for (name, signed) in [("WriteUInt", false), ("WriteInt", true)] {
        let s = st.clone();
        n.set(
            name,
            lua.create_function(move |lua, (v, bits): (Value, Value)| {
                if started(&s) {
                    let bits = to_bits(num(lua, &bits, 2)?);
                    let f = num(lua, &v, 1)?;
                    if signed {
                        let x = cint_f64(f);
                        with_out(&s, |w| w.sbits(x, bits));
                    } else {
                        let x = cuint_f64(f);
                        with_out(&s, |w| w.ubits(x as u64, bits));
                    }
                }
                Ok(())
            })?,
        )?;
    }
    let s = st.clone();
    n.set(
        "WriteUInt64",
        lua.create_function(move |lua, (v,): (Value,)| {
            if started(&s) {
                let x = parse_u64_prefix(&strb(lua, &v, 1)?);
                with_out(&s, |w| w.raw_u64(x, 64));
            }
            Ok(())
        })?,
    )?;
    let s = st.clone();
    n.set(
        "WriteData",
        lua.create_function(move |lua, (v, len): (Value, Value)| {
            if started(&s) {
                let b = strb(lua, &v, 1)?;
                let req = match opt_num(lua, &len, 2)? {
                    None => b.len() as i64,
                    Some(f) => cint_f64(f) as i64,
                };
                if req > MAX_NET_BYTES as i64 {
                    let c = ctx(lua);
                    c.shared.lock().errors += 1;
                    let stk = crate::lua_stack(lua, 1);
                    c.print_error(&format!("\n{} net.WriteData: Invalid length {req}!\n{}\n", crate::error_tag(&stk), stk));
                    return Ok(());
                }
                let l = if req <= 0 { 0 } else { (req as usize).min(b.len()) };
                with_out(&s, |w| w.bytes(&b[..l]));
            }
            Ok(())
        })?,
    )?;
    let s = st.clone();
    n.set(
        "__WriteNormalRaw",
        lua.create_function(move |_, v: (f32, f32, f32)| {
            with_out(&s, |w| w.vec3_normal([v.0, v.1, v.2]));
            Ok(())
        })?,
    )?;
    let s = st.clone();
    n.set(
        "__WriteVectorRaw",
        lua.create_function(move |_, v: (f32, f32, f32)| {
            with_out(&s, |w| w.vec3_coord([v.0, v.1, v.2]));
            Ok(())
        })?,
    )?;
    let s = st.clone();
    n.set(
        "__WriteAngleRaw",
        lua.create_function(move |_, v: (f32, f32, f32)| {
            with_out(&s, |w| w.vec3_coord([v.0, v.1, v.2]));
            Ok(())
        })?,
    )?;

    macro_rules! r {
        ($name:expr, $ret:ty, $body:expr) => {{
            let s = st.clone();
            n.set(
                $name,
                lua.create_function(move |lua, ()| {
                    if !reading(&s) {
                        return Ok(none());
                    }
                    one(with_in::<$ret>(&s, $body), lua)
                })?,
            )?;
        }};
    }
    r!("ReadBit", u32, |r: &mut BitReader| r.read_bit().map(|b| b as u32));
    r!("ReadFloat", f32, |r: &mut BitReader| r.read_f32());
    r!("ReadDouble", f64, |r: &mut BitReader| r.read_u64().map(f64::from_bits));
    r!("ReadHeader", u16, |r: &mut BitReader| r.read_u16());
    r!("ReadUInt64", String, |r: &mut BitReader| r.read_u64().map(|v| v.to_string()));
    r!("__ReadVectorRaw", (f32, f32, f32), |r: &mut BitReader| r.read_bit_vec3_coord().map(|v| (v[0], v[1], v[2])));
    r!("__ReadAngleRaw", (f32, f32, f32), |r: &mut BitReader| r.read_bit_angles().map(|v| (v[0], v[1], v[2])));
    r!("__ReadNormalRaw", (f32, f32, f32), |r: &mut BitReader| r.read_bit_vec3_normal().map(|v| (v[0], v[1], v[2])));
    let s = st.clone();
    n.set(
        "ReadBool",
        lua.create_function(move |_, ()| Ok(reading(&s) && with_in::<bool>(&s, |r| r.read_bit())))?,
    )?;
    let s = st.clone();
    n.set(
        "ReadString",
        lua.create_function(move |lua, ()| {
            if !reading(&s) {
                return Ok(none());
            }
            let b = with_in::<Vec<u8>>(&s, |r| r.read_cstr_bytes(65536));
            one(lua.create_string(b)?, lua)
        })?,
    )?;
    let s = st.clone();
    n.set(
        "ReadUInt",
        lua.create_function(move |lua, (bits,): (Value,)| {
            if !reading(&s) {
                return Ok(none());
            }
            let bits = to_bits(num(lua, &bits, 1)?);
            one(if bits == 0 { 0 } else { with_in::<u32>(&s, |r| r.read_ubits(bits)) }, lua)
        })?,
    )?;
    let s = st.clone();
    n.set(
        "ReadInt",
        lua.create_function(move |lua, (bits,): (Value,)| {
            if !reading(&s) {
                return Ok(none());
            }
            let bits = to_bits(num(lua, &bits, 1)?);
            one(if bits == 0 { 0 } else { with_in::<i32>(&s, |r| r.read_sbits(bits)) }, lua)
        })?,
    )?;
    let s = st.clone();
    n.set(
        "ReadData",
        lua.create_function(move |lua, (len,): (Value,)| {
            if !reading(&s) {
                return Ok(none());
            }
            let f = num(lua, &len, 1)?;
            let len = if f.is_nan() || f <= 0.0 { 0 } else { f as usize };
            let b = with_in::<Vec<u8>>(&s, |r| {
                let avail = r.remaining() / 8;
                r.read_bytes(len.min(avail))
            });
            one(lua.create_string(b)?, lua)
        })?,
    )?;

    let um = lua.create_table()?;
    let s = st.clone();
    um.set(
        "start",
        lua.create_function(move |lua, (id, target, reliable): (u8, Value, Option<bool>)| {
            let t = match &target {
                Value::Nil => Target::All,
                Value::Integer(i) if *i < 0 => Target::All,
                Value::Number(n) if *n < 0.0 => Target::All,
                Value::Integer(i) => Target::Player(*i as u32),
                Value::Number(n) => Target::Player(*n as u32),
                other => Target::Players(targets_of(lua, other)),
            };
            s.lock().um = Some((id, t, BitWriter::with_capacity(64), reliable.unwrap_or(true)));
            Ok(())
        })?,
    )?;
    macro_rules! u {
        ($name:expr, $ty:ty, $body:expr) => {{
            let s = st.clone();
            um.set(
                $name,
                lua.create_function(move |_, v: $ty| {
                    if let Some((_, _, w, _)) = s.lock().um.as_mut() {
                        $body(w, v);
                    }
                    Ok(())
                })?,
            )?;
        }};
    }
    u!("char", f64, |w: &mut BitWriter, v: f64| w.write_bits_u64((v as i64) as u64, 8));
    u!("short", f64, |w: &mut BitWriter, v: f64| w.write_bits_u64((v as i64) as u64, 16));
    u!("long", f64, |w: &mut BitWriter, v: f64| w.write_bits_u64((v as i64) as u64, 32));
    u!("float", f32, |w: &mut BitWriter, v: f32| w.write_f32(v));
    u!("bool", bool, |w: &mut BitWriter, v: bool| w.write_bit(v));
    u!("string", mlua::String, |w: &mut BitWriter, v: mlua::String| w.write_cstr_bytes(&v.as_bytes()));
    u!("vector", (f32, f32, f32), |w: &mut BitWriter, v: (f32, f32, f32)| w.write_bit_vec3_coord([v.0, v.1, v.2]));
    u!("normal", (f32, f32, f32), |w: &mut BitWriter, v: (f32, f32, f32)| w.write_bit_vec3_normal([v.0, v.1, v.2]));
    let s = st.clone();
    um.set("active", lua.create_function(move |_, ()| Ok(s.lock().um.is_some()))?)?;
    let s = st.clone();
    um.set(
        "send",
        lua.create_function(move |lua, ()| {
            let Some((id, target, w, reliable)) = s.lock().um.take() else { return Ok(()) };
            let bits = w.bits_written();
            ctx(lua).engine.lock().command(EngineCmd::UserMessage { target, id, data: w.into_bytes(), bits, reliable });
            Ok(())
        })?,
    )?;
    crate::ienv(&lua).set("__lemni_um", um)?;

    lua.globals().set("net", n)?;
    crate::iload(&lua, include_str!("net.lua"), "=lemni_net").exec()?;
    Ok(())
}
