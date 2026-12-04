use parking_lot::{Mutex, RwLock};
use std::sync::Arc;

type EngineRef = Arc<Mutex<Box<dyn crate::engine::Engine>>>;

static ENGINE: RwLock<Option<EngineRef>> = RwLock::new(None);

pub fn bind(e: &EngineRef) {
    *ENGINE.write() = Some(e.clone());
}

pub type DirectEngine = Arc<dyn crate::engine::Engine + Sync>;

static DIRECT: RwLock<Option<DirectEngine>> = RwLock::new(None);

pub fn set_direct_engine(e: Option<DirectEngine>) {
    *DIRECT.write() = e;
}

fn with<R>(def: R, f: impl FnOnce(&dyn crate::engine::Engine) -> R) -> R {
    if let Some(e) = DIRECT.read().as_ref() {
        return f(&**e);
    }
    let g = ENGINE.read();
    match g.as_ref() {
        Some(e) => f(&**e.lock()),
        None => def,
    }
}

pub(crate) fn with_direct(f: impl FnOnce(&dyn crate::engine::Engine) -> bool) -> bool {
    match DIRECT.read().as_ref() {
        Some(e) => f(&**e),
        None => false,
    }
}

pub(crate) fn with_mut<R>(def: R, f: impl FnOnce(&mut dyn crate::engine::Engine) -> R) -> R {
    let g = ENGINE.read();
    match g.as_ref() {
        Some(e) => f(&mut **e.lock()),
        None => def,
    }
}

pub type PointContentsFn = Arc<dyn Fn([f32; 3]) -> i32 + Send + Sync>;

static PCF: RwLock<Option<PointContentsFn>> = RwLock::new(None);

pub static USERINFO_GEN: [std::sync::atomic::AtomicU32; 256] = [const { std::sync::atomic::AtomicU32::new(1) }; 256];

pub fn userinfo_changed(index: usize) {
    if let Some(g) = USERINFO_GEN.get(index) {
        g.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

pub type InWorldFn = Arc<dyn Fn([f32; 3]) -> bool + Send + Sync>;

static IWF: RwLock<Option<InWorldFn>> = RwLock::new(None);

static IW_GEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

thread_local! {
    static IW_CACHE: std::cell::RefCell<Vec<(u32, u32, u32, u32, i32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn set_in_world(f: Option<InWorldFn>) {
    *IWF.write() = f;
    IW_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

extern "C" fn in_world(x: f32, y: f32, z: f32) -> i32 {
    let (a, b, c) = (x.to_bits(), y.to_bits(), z.to_bits());
    let gen = IW_GEN.load(std::sync::atomic::Ordering::Relaxed);
    let h = (a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D)) >> 22;
    let hit = IW_CACHE.with(|cc| match cc.borrow().get(h as usize) {
        Some(&(g, ca, cb, cc2, v)) if g == gen && ca == a && cb == b && cc2 == c => Some(v),
        _ => None,
    });
    if let Some(v) = hit {
        return v;
    }
    let v = match IWF.read().as_ref() {
        Some(f) => f([x, y, z]) as i32,
        None => return -1,
    };
    IW_CACHE.with(|cc| {
        let mut cc = cc.borrow_mut();
        if cc.is_empty() {
            cc.resize(1024, (0, 0, 0, 0, 0));
        }
        cc[h as usize] = (gen, a, b, c, v);
    });
    v
}

static PC_GEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

thread_local! {
    static PC_CACHE: std::cell::RefCell<Vec<(u32, u32, u32, u32, i32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn set_point_contents(f: Option<PointContentsFn>) {
    *PCF.write() = f;
    PC_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

extern "C" fn point_contents(x: f32, y: f32, z: f32) -> i32 {
    let (a, b, c) = (x.to_bits(), y.to_bits(), z.to_bits());
    let gen = PC_GEN.load(std::sync::atomic::Ordering::Relaxed);
    let h = (a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D)) >> 20;
    let hit = PC_CACHE.with(|cc| {
        let cc = cc.borrow();
        match cc.get(h as usize) {
            Some(&(g, ca, cb, cc2, v)) if g == gen && ca == a && cb == b && cc2 == c => Some(v),
            _ => None,
        }
    });
    if let Some(v) = hit {
        return v;
    }
    let v = match PCF.read().as_ref() {
        Some(f) => f([x, y, z]),
        None => with(0, |e| e.point_contents([x, y, z])),
    };
    PC_CACHE.with(|cc| {
        let mut cc = cc.borrow_mut();
        if cc.is_empty() {
            cc.resize(4096, (0, 0, 0, 0, 0));
        }
        cc[h as usize] = (gen, a, b, c, v);
    });
    v
}

extern "C" fn dyn_velocity(i: i32, out: *mut f32) -> i32 {
    if i <= 0 || out.is_null() {
        return 0;
    }
    match with(None, |e| e.dyn_velocity(i as usize)) {
        Some(v) => {
            unsafe {
                *out = v[0];
                *out.add(1) = v[1];
                *out.add(2) = v[2];
            }
            1
        }
        None => 0,
    }
}

extern "C" fn phys_valid(i: i32) -> i32 {
    if i < 0 {
        return 0;
    }
    with(false, |e| e.phys_valid(i as usize)) as i32
}

extern "C" fn phys_state(i: i32) -> i32 {
    if i < 0 {
        return -1;
    }
    with(-1, |e| e.phys_state(i as usize))
}

extern "C" fn phys_vel(i: i32, bone: i32, out: *mut f32) {
    if out.is_null() {
        return;
    }
    let v = if i < 0 { [0.0; 3] } else { with([0.0; 3], |e| e.phys_vel(i as usize, bone.max(0) as usize)) };
    unsafe {
        *out = v[0];
        *out.add(1) = v[1];
        *out.add(2) = v[2];
    }
}

extern "C" fn bone_xform(i: i32, b: i32, out: *mut f32) -> i32 {
    if i < 0 || b < 0 || out.is_null() {
        return 0;
    }
    match with(None, |e| e.bone_xform(i as usize, b as usize)) {
        Some(v) => {
            for (k, x) in v.iter().enumerate() {
                unsafe { *out.add(k) = *x };
            }
            1
        }
        None => 0,
    }
}

extern "C" fn ent_list(out: *mut u32, cap: i32) -> i32 {
    if out.is_null() || cap <= 0 {
        return 0;
    }
    let buf = unsafe { std::slice::from_raw_parts_mut(out, cap as usize) };
    with(0, |e| e.entity_ids(buf)) as i32
}

extern "C" fn find_ents(kind: u32, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, out: *mut u32, cap: i32) -> i32 {
    if out.is_null() || cap <= 0 {
        return 0;
    }
    let args = if kind == 1 { vec![a, b, c, d] } else { vec![a, b, c, d, e, f] };
    let list = with(Vec::new(), |en| en.find_ents(kind, &args));
    let n = list.len().min(cap as usize);
    unsafe { std::ptr::copy_nonoverlapping(list.as_ptr(), out, n) };
    n as i32
}

#[allow(clippy::too_many_arguments)]
extern "C" fn find_cone(px: f64, py: f64, pz: f64, r2: f64, dx: f64, dy: f64, dz: f64, cos: f64, out: *mut u32, cap: i32) -> i32 {
    if out.is_null() || cap <= 0 {
        return 0;
    }
    let list = with(Vec::new(), |en| en.find_ents(2, &[px, py, pz, r2, dx, dy, dz, cos]));
    let n = list.len().min(cap as usize);
    unsafe { std::ptr::copy_nonoverlapping(list.as_ptr(), out, n) };
    n as i32
}

struct TexIntern {
    map: std::collections::HashMap<String, u32>,
    names: Vec<String>,
    last: u32,
}

static TEXI: Mutex<Option<TexIntern>> = Mutex::new(None);

fn tex_id(name: &str) -> u32 {
    let mut g = TEXI.lock();
    let t = g.get_or_insert_with(|| TexIntern { map: Default::default(), names: vec![String::new()], last: 0 });
    if t.names.get(t.last as usize).is_some_and(|n| n == name) {
        return t.last;
    }
    let id = match t.map.get(name) {
        Some(&id) => id,
        None => {
            let id = t.names.len() as u32;
            t.names.push(name.to_string());
            t.map.insert(name.to_string(), id);
            id
        }
    };
    t.last = id;
    id
}

extern "C" fn tex_name(id: u32, sp: *mut *const u8) -> i32 {
    if sp.is_null() {
        return -1;
    }
    let g = TEXI.lock();
    let Some(t) = g.as_ref() else { return -1 };
    let Some(n) = t.names.get(id as usize) else { return -1 };
    let mut b = STRBUF.lock();
    b.clear();
    b.extend_from_slice(n.as_bytes());
    unsafe { *sp = b.as_ptr() };
    b.len() as i32
}

extern "C" fn trace_ffi(buf: *mut f64, filt: *const u32, nfilt: i32, mask: i32, flags: i32) -> i32 {
    if buf.is_null() {
        return 0;
    }
    let b = unsafe { std::slice::from_raw_parts_mut(buf, 33) };
    let n = |i: usize| b[i] as f32;
    let filter = if filt.is_null() || nfilt <= 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(filt, nfilt.min(4096) as usize) }.to_vec() };
    let q = crate::engine::TraceQuery {
        collision_group: (flags >> 8) & 0xff,
        start: [n(0), n(1), n(2)],
        end: [n(3), n(4), n(5)],
        mins: [n(6), n(7), n(8)],
        maxs: [n(9), n(10), n(11)],
        mask,
        filter,
        ignore_world: flags & 1 != 0,
        world_only: flags & 2 != 0,
    };
    let h = with(crate::engine::TraceHit::default(), |e| e.trace(&q));
    let bits = (h.startsolid as i32) | ((h.allsolid as i32) << 1) | ((h.hitbox_tested as i32) << 2);
    b[16] = h.fraction as f64;
    b[17] = h.endpos[0] as f64;
    b[18] = h.endpos[1] as f64;
    b[19] = h.endpos[2] as f64;
    b[20] = h.normal[0] as f64;
    b[21] = h.normal[1] as f64;
    b[22] = h.normal[2] as f64;
    b[23] = h.entity as f64;
    b[24] = bits as f64;
    b[25] = h.contents as f64;
    b[26] = h.surface_flags as f64;
    b[27] = tex_id(&h.texture) as f64;
    b[28] = h.hitgroup as f64;
    b[29] = h.surface_props as f64;
    b[30] = h.game_material as f64;
    b[31] = h.physics_bone.max(0) as f64 * 65536.0 + h.hitbox.max(0) as f64;
    b[32] = h.fraction_left_solid as f64;
    1
}

extern "C" fn explode_offs(sep: *const u8, sl: usize, s: *const u8, len: usize, out: *mut u32, cap: i32) -> i32 {
    if sep.is_null() || sl == 0 || out.is_null() || cap <= 0 || (s.is_null() && len > 0) || len > u32::MAX as usize {
        return -1;
    }
    let sep = unsafe { std::slice::from_raw_parts(sep, sl) };
    let s = if len == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(s, len) } };
    let out = unsafe { std::slice::from_raw_parts_mut(out, cap as usize) };
    let mut n = 0usize;
    let mut pos = 0usize;
    if sl == 1 {
        for i in memchr::memchr_iter(sep[0], s) {
            if n >= out.len() {
                return -1;
            }
            out[n] = i as u32;
            n += 1;
        }
        return n as i32;
    }
    let f = memchr::memmem::Finder::new(sep);
    while let Some(i) = f.find(&s[pos..]) {
        if n >= out.len() {
            return -1;
        }
        out[n] = (pos + i) as u32;
        n += 1;
        pos += i + sl;
    }
    n as i32
}

#[allow(clippy::too_many_arguments)]
extern "C" fn gsub_plain(s: *const u8, sl: usize, p: *const u8, pl: usize, r: *const u8, rl: usize, out: *mut u8, cap: i32, cnt: *mut i32) -> i32 {
    if (s.is_null() && sl > 0) || p.is_null() || pl == 0 || (r.is_null() && rl > 0) || out.is_null() || cap <= 0 || cnt.is_null() {
        return -1;
    }
    let s = if sl == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(s, sl) } };
    let p = unsafe { std::slice::from_raw_parts(p, pl) };
    let r = if rl == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(r, rl) } };
    let out = unsafe { std::slice::from_raw_parts_mut(out, cap as usize) };
    let mut w = 0usize;
    let mut n = 0i32;
    let mut pos = 0usize;
    let mut push = |b: &[u8], w: &mut usize| -> bool {
        if *w + b.len() > out.len() {
            return false;
        }
        out[*w..*w + b.len()].copy_from_slice(b);
        *w += b.len();
        true
    };
    if pl == 1 {
        for i in memchr::memchr_iter(p[0], s) {
            if !push(&s[pos..i], &mut w) || !push(r, &mut w) {
                return -1;
            }
            pos = i + 1;
            n += 1;
        }
    } else {
        let f = memchr::memmem::Finder::new(p);
        while let Some(i) = f.find(&s[pos..]) {
            if !push(&s[pos..pos + i], &mut w) || !push(r, &mut w) {
                return -1;
            }
            pos += i + pl;
            n += 1;
        }
    }
    if !push(&s[pos..], &mut w) {
        return -1;
    }
    unsafe { *cnt = n };
    w as i32
}

extern "C" fn effect_ffi(name: *const u8, len: usize, b: *const f64, tg: *const u32, ntg: i32) -> i32 {
    if b.is_null() || (name.is_null() && len > 0) {
        return 0;
    }
    let v = unsafe { std::slice::from_raw_parts(b, 24) };
    let nm = if len == 0 { String::new() } else { String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(name, len) }).into_owned() };
    let f = |k: usize| v[k] as f32;
    let n = |k: usize| v[k] as i32;
    let targets = if ntg >= 0 && !tg.is_null() { Some(unsafe { std::slice::from_raw_parts(tg, ntg.min(65536) as usize) }.to_vec()) } else { None };
    let cmd = crate::engine::EffectCmd {
        name: nm,
        origin: [f(0), f(1), f(2)],
        start: [f(3), f(4), f(5)],
        normal: [f(6), f(7), f(8)],
        angles: [f(9), f(10), f(11)],
        flags: n(12),
        magnitude: f(13),
        scale: f(14),
        radius: f(15),
        attachment: n(16),
        entindex: n(17),
        surface_prop: n(18),
        material: n(19),
        damage_type: n(20),
        hitbox: n(21),
        color: n(22),
        allow_override: v[23] != 0.0,
        targets,
    };
    with_mut(0, |e| {
        e.command(crate::engine::EngineCmd::Effect(cmd));
        1
    })
}

static KEYS: RwLock<Vec<Box<str>>> = RwLock::new(Vec::new());
static KEYMAP: Mutex<Option<std::collections::HashMap<String, u32>>> = Mutex::new(None);
static STRBUF: Mutex<Vec<u8>> = Mutex::new(Vec::new());

pub(crate) fn key_id(name: &str) -> i32 {
    let mut m = KEYMAP.lock();
    let m = m.get_or_insert_with(Default::default);
    if let Some(&id) = m.get(name) {
        return id as i32;
    }
    let mut k = KEYS.write();
    if k.len() >= 8192 {
        return -1;
    }
    let id = k.len() as u32;
    k.push(name.into());
    m.insert(name.to_string(), id);
    id as i32
}

extern "C" fn eget(idx: u32, kid: u32, out: *mut f64, sp: *mut *const u8) -> i32 {
    if out.is_null() || sp.is_null() {
        return -1;
    }
    let keys = KEYS.read();
    let Some(k) = keys.get(kid as usize) else { return -1 };
    let v = with(crate::engine::EVal::Nil, |e| e.get(idx, k));
    drop(keys);
    unsafe {
        match v {
            crate::engine::EVal::Nil => 0,
            crate::engine::EVal::Int(i) => {
                *out = i as f64;
                1
            }
            crate::engine::EVal::Float(f) => {
                *out = f;
                1
            }
            crate::engine::EVal::Bool(b) => {
                *out = b as i32 as f64;
                2
            }
            crate::engine::EVal::Vec(v) => {
                *out = v[0] as f64;
                *out.add(1) = v[1] as f64;
                *out.add(2) = v[2] as f64;
                3
            }
            crate::engine::EVal::Str(s) => {
                let mut b = STRBUF.lock();
                b.clear();
                b.extend_from_slice(s.as_bytes());
                *out = b.len() as f64;
                *sp = b.as_ptr();
                4
            }
        }
    }
}

extern "C" fn eset(idx: u32, kid: u32, tag: i32, a: f64, b: f64, c: f64) -> i32 {
    let keys = KEYS.read();
    let Some(k) = keys.get(kid as usize) else { return -1 };
    let mk = || match tag {
        0 => crate::engine::EVal::Float(a),
        1 => crate::engine::EVal::Int(if a.is_finite() && a.abs() < 9.2e18 { a.trunc() as i64 } else { i32::MIN as i64 }),
        2 => crate::engine::EVal::Bool(a != 0.0),
        _ => crate::engine::EVal::Vec([a as f32, b as f32, c as f32]),
    };
    if let Some(e) = DIRECT.read().as_ref() {
        if let Some(r) = e.set_shared(idx, k, mk()) {
            return r as i32;
        }
    }
    with_mut(false, |e| e.set(idx, k, mk())) as i32
}

#[allow(clippy::too_many_arguments)]
extern "C" fn decal(name: *const u8, len: usize, ox: f32, oy: f32, oz: f32, sx: f32, sy: f32, sz: f32, entity: i32) -> i32 {
    if name.is_null() && len > 0 {
        return 0;
    }
    let n = if len == 0 { String::new() } else { String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(name, len) }).into_owned() };
    let cmd = crate::engine::EngineCmd::Decal { name: n, origin: [ox, oy, oz], start: [sx, sy, sz], entity, targets: None };
    with_mut(0, |e| {
        e.command(cmd);
        1
    })
}

static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

#[cfg(windows)]
static QPC: std::sync::OnceLock<(i64, f64)> = std::sync::OnceLock::new();

#[cfg(windows)]
fn qpc_now() -> i64 {
    let mut v = 0i64;
    unsafe { windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut v) };
    v
}

pub(crate) fn set_start(t: std::time::Instant) {
    let _ = START.set(t);
    #[cfg(windows)]
    {
        let mut f = 0i64;
        unsafe { windows_sys::Win32::System::Performance::QueryPerformanceFrequency(&mut f) };
        if f > 0 {
            let back = (t.elapsed().as_secs_f64() * f as f64) as i64;
            let _ = QPC.set((qpc_now() - back, 1.0 / f as f64));
        }
    }
}

extern "C" fn defer_mark() {
    crate::libs::http::DEFER_PENDING.store(true, std::sync::atomic::Ordering::Release);
}

pub extern "C" fn systime() -> f64 {
    #[cfg(windows)]
    if let Some(&(base, inv)) = QPC.get() {
        return (qpc_now() - base) as f64 * inv;
    }
    match START.get() {
        Some(s) => s.elapsed().as_secs_f64(),
        None => 0.0,
    }
}

pub(crate) fn table(lua: &mlua::Lua) -> mlua::Result<mlua::Table> {
    let t = lua.create_table()?;
    t.set("pointcontents", point_contents as extern "C" fn(f32, f32, f32) -> i32 as usize as f64)?;
    t.set("inworld", in_world as extern "C" fn(f32, f32, f32) -> i32 as usize as f64)?;
    t.set("uigen", USERINFO_GEN.as_ptr() as usize as f64)?;
    t.set("findcone", find_cone as extern "C" fn(f64, f64, f64, f64, f64, f64, f64, f64, *mut u32, i32) -> i32 as usize as f64)?;
    t.set("trace", trace_ffi as extern "C" fn(*mut f64, *const u32, i32, i32, i32) -> i32 as usize as f64)?;
    t.set("texname", tex_name as extern "C" fn(u32, *mut *const u8) -> i32 as usize as f64)?;
    t.set("explode", explode_offs as extern "C" fn(*const u8, usize, *const u8, usize, *mut u32, i32) -> i32 as usize as f64)?;
    t.set("gsubplain", gsub_plain as extern "C" fn(*const u8, usize, *const u8, usize, *const u8, usize, *mut u8, i32, *mut i32) -> i32 as usize as f64)?;
    t.set("effect", effect_ffi as extern "C" fn(*const u8, usize, *const f64, *const u32, i32) -> i32 as usize as f64)?;
    t.set("crc", crc32 as extern "C" fn(*const u8, usize) -> f64 as usize as f64)?;
    t.set("decal", decal as extern "C" fn(*const u8, usize, f32, f32, f32, f32, f32, f32, i32) -> i32 as usize as f64)?;
    t.set("b64", b64_encode as extern "C" fn(*const u8, usize, *mut u8, i32, i32) -> i32 as usize as f64)?;
    t.set("dynvel", dyn_velocity as extern "C" fn(i32, *mut f32) -> i32 as usize as f64)?;
    t.set("physvalid", phys_valid as extern "C" fn(i32) -> i32 as usize as f64)?;
    t.set("physstate", phys_state as extern "C" fn(i32) -> i32 as usize as f64)?;
    t.set("physvel", phys_vel as extern "C" fn(i32, i32, *mut f32) as usize as f64)?;
    t.set("bonexform", bone_xform as extern "C" fn(i32, i32, *mut f32) -> i32 as usize as f64)?;
    t.set("systime", systime as extern "C" fn() -> f64 as usize as f64)?;
    t.set("defermark", defer_mark as extern "C" fn() as usize as f64)?;
    t.set("vecrotate", vec_rotate as extern "C" fn(*mut f32) as usize as f64)?;
    t.set("eget", eget as extern "C" fn(u32, u32, *mut f64, *mut *const u8) -> i32 as usize as f64)?;
    t.set("eset", eset as extern "C" fn(u32, u32, i32, f64, f64, f64) -> i32 as usize as f64)?;
    t.set("findents", find_ents as extern "C" fn(u32, f64, f64, f64, f64, f64, f64, *mut u32, i32) -> i32 as usize as f64)?;
    t.set("entlist", ent_list as extern "C" fn(*mut u32, i32) -> i32 as usize as f64)?;
    Ok(t)
}

fn sincos(r: f32) -> (f32, f32) {
    let d = r as f64;
    (d.sin() as f32, d.cos() as f32)
}

pub extern "C" fn angle_vectors(p: f32, y: f32, r: f32, out: *mut f32) {
    if out.is_null() {
        return;
    }
    let (f, rt, u) = mdl::svml::angle_vectors([p, y, r]);
    let o = unsafe { std::slice::from_raw_parts_mut(out, 9) };
    o[..3].copy_from_slice(&f);
    o[3..6].copy_from_slice(&rt);
    o[6..].copy_from_slice(&u);
}

pub extern "C" fn vec_rotate(io: *mut f32) {
    if io.is_null() {
        return;
    }
    let v = unsafe { std::slice::from_raw_parts_mut(io, 6) };
    let m = mdl::math::angle_matrix([v[3], v[4], v[5]], [0.0; 3]);
    let (x, y, z) = (v[0], v[1], v[2]);
    for i in 0..3 {
        v[i] = x * m[i][0] + y * m[i][1] + z * m[i][2];
    }
}

pub extern "C" fn rotate_axis(io: *mut f32) {
    if io.is_null() {
        return;
    }
    let v = unsafe { std::slice::from_raw_parts_mut(io, 7) };
    let d2r: f32 = std::f32::consts::PI / 180.0;
    let r2d: f32 = 180.0 / std::f32::consts::PI;
    let (sa, ca) = sincos(v[6] * d2r * 0.5);
    let (qx, qy, qz, qw) = (v[3] * sa, v[4] * sa, v[5] * sa, ca);
    let (qx64, qy64, qz64, qw64) = (qx as f64, qy as f64, qz as f64, qw as f64);
    let r00 = (1.0 - 2.0 * qy64 * qy64 - 2.0 * qz64 * qz64) as f32;
    let r10 = (2.0 * qx64 * qy64 + 2.0 * qw64 * qz64) as f32;
    let r20 = (2.0 * qx64 * qz64 - 2.0 * qw64 * qy64) as f32;
    let r01 = 2.0f32 * qx * qy - 2.0f32 * qw * qz;
    let r11 = 1.0f32 - 2.0f32 * qx * qx - 2.0f32 * qz * qz;
    let r21 = 2.0f32 * qy * qz + 2.0f32 * qw * qx;
    let r02 = 2.0f32 * qx * qz + 2.0f32 * qw * qy;
    let r12 = 2.0f32 * qy * qz - 2.0f32 * qw * qx;
    let r22 = 1.0f32 - 2.0f32 * qx * qx - 2.0f32 * qy * qy;
    let (sy, cy) = sincos(v[1] * d2r);
    let (sp, cp) = sincos(v[0] * d2r);
    let (sr, cr) = sincos(v[2] * d2r);
    let m00 = cp * cy;
    let m10 = cp * sy;
    let m20 = -sp;
    let (crcy, crsy, srcy, srsy) = (cr * cy, cr * sy, sr * cy, sr * sy);
    let m01 = sp * srcy - crsy;
    let m11 = sp * srsy + crcy;
    let m21 = sr * cp;
    let m02 = sp * crcy + srsy;
    let m12 = sp * crsy - srcy;
    let m22 = cr * cp;
    let fx = r00 * m00 + r01 * m10 + r02 * m20;
    let fy = r10 * m00 + r11 * m10 + r12 * m20;
    let fz = r20 * m00 + r21 * m10 + r22 * m20;
    let lx = r00 * m01 + r01 * m11 + r02 * m21;
    let ly = r10 * m01 + r11 * m11 + r12 * m21;
    let lz = r20 * m01 + r21 * m11 + r22 * m21;
    let uz = r20 * m02 + r21 * m12 + r22 * m22;
    let xy = (fx * fx + fy * fy).sqrt();
    if xy > 0.001 {
        v[1] = fy.atan2(fx) * r2d;
        v[0] = (-fz).atan2(xy) * r2d;
        v[2] = lz.atan2(uz) * r2d;
    } else {
        v[1] = (-lx).atan2(ly) * r2d;
        v[0] = (-fz).atan2(xy) * r2d;
        v[2] = 0.0;
    }
}

extern "C" fn crc32(p: *const u8, n: usize) -> f64 {
    if p.is_null() && n > 0 {
        return 0.0;
    }
    let d = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(p, n) } };
    crc32fast::hash(d) as f64
}

extern "C" fn b64_encode(p: *const u8, n: usize, out: *mut u8, cap: i32, inline: i32) -> i32 {
    use base64::Engine;
    if out.is_null() || cap <= 0 || (p.is_null() && n > 0) {
        return -1;
    }
    let enc_len = n.div_ceil(3) * 4;
    let total = if inline != 0 || enc_len == 0 { enc_len } else { enc_len + (enc_len - 1) / 72 };
    if total > cap as usize {
        return -1;
    }
    let d = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(p, n) } };
    let dst = unsafe { std::slice::from_raw_parts_mut(out, cap as usize) };
    if inline != 0 {
        return match base64::engine::general_purpose::STANDARD.encode_slice(d, &mut dst[..enc_len]) {
            Ok(w) => w as i32,
            Err(_) => -1,
        };
    }
    let mut tmp = [0u8; 4096];
    let mut written = 0usize;
    let mut col = 0usize;
    let mut chunk_start = 0usize;
    while chunk_start < n {
        let chunk_end = (chunk_start + 3072).min(n);
        let w = match base64::engine::general_purpose::STANDARD.encode_slice(&d[chunk_start..chunk_end], &mut tmp) {
            Ok(w) => w,
            Err(_) => return -1,
        };
        for &c in &tmp[..w] {
            if col == 72 {
                dst[written] = b'\n';
                written += 1;
                col = 0;
            }
            dst[written] = c;
            written += 1;
            col += 1;
        }
        chunk_start = chunk_end;
    }
    written as i32
}
