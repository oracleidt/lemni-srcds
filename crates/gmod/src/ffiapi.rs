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

pub(crate) fn table(lua: &mlua::Lua) -> mlua::Result<mlua::Table> {
    let t = lua.create_table()?;
    t.set("pointcontents", point_contents as extern "C" fn(f32, f32, f32) -> i32 as usize as f64)?;
    t.set("dynvel", dyn_velocity as extern "C" fn(i32, *mut f32) -> i32 as usize as f64)?;
    t.set("physvalid", phys_valid as extern "C" fn(i32) -> i32 as usize as f64)?;
    t.set("physvel", phys_vel as extern "C" fn(i32, i32, *mut f32) as usize as f64)?;
    t.set("bonexform", bone_xform as extern "C" fn(i32, i32, *mut f32) -> i32 as usize as f64)?;
    t.set("findents", find_ents as extern "C" fn(u32, f64, f64, f64, f64, f64, f64, *mut u32, i32) -> i32 as usize as f64)?;
    t.set("entlist", ent_list as extern "C" fn(*mut u32, i32) -> i32 as usize as f64)?;
    Ok(t)
}
