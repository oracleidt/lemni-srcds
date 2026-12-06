use crate::{ctx, lua_tostring, Runtime};
use mlua::{Function, Lua, Table, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::OnceLock;
use vfs::PathId;

const SURFACE: &str = include_str!("../../../../data/gmod_api_surface.txt");

fn activities() -> &'static (HashMap<String, i32>, HashMap<i32, String>) {
    static ACTS: OnceLock<(HashMap<String, i32>, HashMap<i32, String>)> = OnceLock::new();
    ACTS.get_or_init(|| {
        let mut by_name = HashMap::new();
        let mut by_id = HashMap::new();
        for line in SURFACE.lines() {
            let mut cols = line.splitn(3, '\t');
            let name = cols.next().unwrap_or("");
            if !name.starts_with("ACT_") || cols.next() != Some("number") {
                continue;
            }
            let Some(v) = cols.next().and_then(|v| v.parse::<f64>().ok()) else { continue };
            let id = v as i32;
            by_name.insert(name.to_ascii_uppercase(), id);
            by_id.entry(id).or_insert_with(|| name.to_string());
        }
        (by_name, by_id)
    })
}

struct PrivateActs {
    by_name: HashMap<String, i32>,
    by_id: HashMap<i32, String>,
    next: i32,
}

fn private_acts() -> &'static parking_lot::Mutex<PrivateActs> {
    static P: OnceLock<parking_lot::Mutex<PrivateActs>> = OnceLock::new();
    P.get_or_init(|| {
        let mut p = PrivateActs { by_name: HashMap::new(), by_id: HashMap::new(), next: 2045 };
        for n in ["ACT_RANGE_ATTACK", "ACT_HL2MP_RANGE_ATTACK_AR2", "ACT_VM_RELOAD_LOOP", "ACT_HL2MP_RANGE_ATTACK_REVOLVER", "ACT_RANGE_REVOLVER", "ACT_VM_FISTS_IDLE", "ACT_HL2MP_SIT_duel"] {
            p.by_name.insert(n.to_ascii_uppercase(), p.next);
            p.by_id.insert(p.next, n.to_string());
            p.next += 1;
        }
        parking_lot::Mutex::new(p)
    })
}

pub fn activity_id(name: &str) -> i32 {
    let up = name.to_ascii_uppercase();
    if let Some(&id) = activities().0.get(&up) {
        return id;
    }
    private_acts().lock().by_name.get(&up).copied().unwrap_or(-1)
}

pub fn activity_name(id: i32) -> Option<String> {
    activities().1.get(&id).cloned().or_else(|| private_acts().lock().by_id.get(&id).cloned())
}

pub fn register_activity(name: &str) -> i32 {
    if name.is_empty() {
        return -1;
    }
    let up = name.to_ascii_uppercase();
    if let Some(&id) = activities().0.get(&up) {
        return id;
    }
    let mut p = private_acts().lock();
    if let Some(&id) = p.by_name.get(&up) {
        return id;
    }
    let id = p.next;
    p.next += 1;
    p.by_name.insert(up, id);
    p.by_id.insert(id, name.to_string());
    id
}

pub fn compress(data: &[u8]) -> Option<Vec<u8>> {
    let mut opts = lzma_rust2::LzmaOptions::with_preset(5);
    let mut dict: u32 = 1 << 12;
    while (dict as usize) < data.len() && dict < (1 << 24) {
        dict <<= 1;
    }
    opts.dict_size = dict;
    let mut out = Vec::with_capacity(data.len() / 2 + 32);
    let mut w = lzma_rust2::LzmaWriter::new(&mut out, &opts, true, false, Some(data.len() as u64)).ok()?;
    w.write_all(data).ok()?;
    w.finish().ok()?;
    Some(out)
}

const DECOMPRESS_DEFAULT_MAX: u64 = 64 << 20;
const DECOMPRESS_MEM_KB: u32 = 96 * 1024;
pub static DECOMPRESS_PROTECT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn decompress(data: &[u8], max: Option<u64>) -> Option<Vec<u8>> {
    if data.len() < 13 {
        return None;
    }
    let size = u64::from_le_bytes(data[5..13].try_into().ok()?);
    if size == u64::MAX {
        return None;
    }
    let protect = DECOMPRESS_PROTECT.load(std::sync::atomic::Ordering::Relaxed);
    let limit = if protect { max.unwrap_or(DECOMPRESS_DEFAULT_MAX).min(1 << 31) } else { max.unwrap_or(1 << 31).min(1 << 31) };
    if size > limit {
        return None;
    }
    let r = lzma_rust2::LzmaReader::new_mem_limit(data, if protect { DECOMPRESS_MEM_KB } else { u32::MAX }, None).ok()?;
    let mut out = Vec::with_capacity(if protect { (size as usize).min(1 << 20) } else { size as usize });
    r.take(limit + 1).read_to_end(&mut out).ok()?;
    if out.len() as u64 != size {
        return None;
    }
    Some(out)
}

fn kv_write(lua: &Lua, out: &mut String, name: &str, t: &Table, indent: usize, depth: usize) {
    let tabs = "\t".repeat(indent);
    out.push_str(&format!("{tabs}\"{name}\"\n{tabs}{{\n"));
    if depth < 64 {
        for (k, v) in t.clone().pairs::<Value, Value>().flatten() {
            let key = lua_tostring(lua, &k);
            match &v {
                Value::Table(sub) => kv_write(lua, out, &key, sub, indent + 1, depth + 1),
                Value::Boolean(b) => out.push_str(&format!("{tabs}\t\"{key}\"\t\t\"{}\"\n", if *b { 1 } else { 0 })),
                Value::Function(_) | Value::Thread(_) | Value::Nil => {}
                other => out.push_str(&format!("{tabs}\t\"{key}\"\t\t\"{}\"\n", lua_tostring(lua, other))),
            }
        }
    }
    out.push_str(&format!("{tabs}}}\n"));
}

fn useless_model(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    ["_shared", "_anims", "_gestures", "_anim", "_postures", "_gst", "_pst", "_shd", "_ss", "_anm", "_include"].iter().any(|s| l.contains(s))
}

fn model_path(p: &str) -> String {
    vfs::normalize(p)
}

fn phy_info(data: &[u8]) -> Option<(i32, String)> {
    if data.len() < 16 {
        return None;
    }
    let header = i32::from_le_bytes(data[0..4].try_into().ok()?) as usize;
    let solids = i32::from_le_bytes(data[8..12].try_into().ok()?);
    let mut off = header;
    for _ in 0..solids.max(0) {
        let sz = i32::from_le_bytes(data.get(off..off + 4)?.try_into().ok()?) as usize;
        off = off.checked_add(4 + sz)?;
    }
    let text = data.get(off..).unwrap_or(&[]);
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    let mut s = String::from_utf8_lossy(&text[..end]).into_owned();
    if s.len() > 4096 {
        let mut cut = 4096;
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s.truncate(cut);
    }
    Some((solids, s))
}

fn valid_model(lua: &Lua, m: &str) -> bool {
    let p = model_path(m);
    if !p.to_ascii_lowercase().ends_with(".mdl") || useless_model(&p) {
        return false;
    }
    let c = ctx(lua);
    if let Some(&v) = c.shared.lock().ext.model_ok.get(&p) {
        return v;
    }
    let vfs = c.shared.lock().vfs.clone();
    let ok = match vfs.read(&p, PathId::Game) {
        Some(d) => d.len() >= 8 && &d[0..4] == b"IDST",
        None => false,
    };
    let mut sh = c.shared.lock();
    if sh.ext.model_ok.len() > 65536 {
        sh.ext.model_ok.clear();
    }
    sh.ext.model_ok.insert(p, ok);
    ok
}

fn phy_solids(lua: &Lua, m: &str) -> i32 {
    let p = model_path(m);
    let phy = format!("{}.phy", &p[..p.len().saturating_sub(4)]);
    let c = ctx(lua);
    if let Some(&v) = c.shared.lock().ext.phy_solids.get(&phy) {
        return v;
    }
    let vfs = c.shared.lock().vfs.clone();
    let n = vfs.read(&phy, PathId::Game).and_then(|d| phy_info(&d)).map(|(n, _)| n).unwrap_or(0);
    let mut sh = c.shared.lock();
    if sh.ext.phy_solids.len() > 65536 {
        sh.ext.phy_solids.clear();
    }
    sh.ext.phy_solids.insert(phy, n);
    n
}

struct UniformRandom {
    idum: i32,
    iy: i32,
    iv: [i32; 32],
}

impl UniformRandom {
    fn new(seed: i32) -> Self {
        Self { idum: if seed < 0 { seed } else { seed.wrapping_neg() }, iy: 0, iv: [0; 32] }
    }

    fn next(&mut self) -> i32 {
        const IA: i32 = 16807;
        const IM: i32 = 2147483647;
        const IQ: i32 = 127773;
        const IR: i32 = 2836;
        const NTAB: i32 = 32;
        const NDIV: i32 = 1 + (IM - 1) / NTAB;
        if self.idum <= 0 || self.iy == 0 {
            if self.idum.wrapping_neg() < 1 {
                self.idum = 1;
            } else {
                self.idum = self.idum.wrapping_neg();
            }
            let mut j = NTAB + 7;
            while j >= 0 {
                let k = self.idum / IQ;
                self.idum = IA.wrapping_mul(self.idum - k * IQ).wrapping_sub(IR.wrapping_mul(k));
                if self.idum < 0 {
                    self.idum = self.idum.wrapping_add(IM);
                }
                if j < NTAB {
                    self.iv[j as usize] = self.idum;
                }
                j -= 1;
            }
            self.iy = self.iv[0];
        }
        let k = self.idum / IQ;
        self.idum = IA.wrapping_mul(self.idum - k * IQ).wrapping_sub(IR.wrapping_mul(k));
        if self.idum < 0 {
            self.idum = self.idum.wrapping_add(IM);
        }
        let mut j = self.iy / NDIV;
        if !(0..NTAB).contains(&j) {
            j = (j % NTAB) & 0x7fffffff;
        }
        self.iy = self.iv[j as usize];
        self.iv[j as usize] = self.idum;
        self.iy
    }

    fn int(&mut self, lo: i32, hi: i32) -> i32 {
        let x = (hi as i64 - lo as i64 + 1) as u64;
        if x <= 1 || x - 1 > 0x7fff_ffff {
            return lo;
        }
        let max_acceptable = 0x7fff_ffffu64 - ((0x8000_0000u64) % x);
        loop {
            let n = self.next() as u32 as u64;
            if n <= max_acceptable {
                return (lo as i64 + (n % x) as i64) as i32;
            }
        }
    }

    fn float(&mut self, lo: f32, hi: f32) -> f32 {
        const AM: f32 = 1.0 / 2147483647.0;
        const RNMX: f32 = 1.0 - 1.2e-7;
        let mut fl = AM * self.next() as f32;
        if fl > RNMX {
            fl = RNMX;
        }
        fl * (hi - lo) + lo
    }
}

fn u64_from_le(b: &[u8]) -> u64 {
    let mut a = [0u8; 8];
    for (i, x) in b.iter().take(8).enumerate() {
        a[i] = *x;
    }
    u64::from_le_bytes(a)
}

fn vec(lua: &Lua, v: [f32; 3]) -> mlua::Result<Value> {
    let f: Function = lua.globals().get("Vector")?;
    f.call::<Value>((v[0], v[1], v[2]))
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    let u: Table = lua.globals().get("util")?;

    u.set("Compress", lua.create_function(|lua, s: mlua::String| {
        let b = s.as_bytes();
        if b.is_empty() {
            return Ok(Value::String(lua.create_string("")?));
        }
        match compress(&b) {
            Some(d) => Ok(Value::String(lua.create_string(&d)?)),
            None => Ok(Value::Nil),
        }
    })?)?;
    u.set("Decompress", lua.create_function(|lua, (s, max): (mlua::String, Value)| {
        let max = match max {
            Value::Number(n) => Some(n),
            Value::Integer(n) => Some(n as f64),
            Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()),
            _ => None,
        };
        let max = max.filter(|m| *m > 0.0).map(|m| m as u64);
        if s.as_bytes().is_empty() {
            return Ok(Value::String(lua.create_string("")?));
        }
        match decompress(&s.as_bytes(), max) {
            Some(d) => Ok(Value::String(lua.create_string(&d)?)),
            None => Ok(Value::Nil),
        }
    })?)?;
    u.set("TableToKeyValues", lua.create_function(|lua, (t, root): (Table, Option<String>)| {
        let mut out = String::new();
        kv_write(lua, &mut out, root.as_deref().unwrap_or("TableToKeyValues"), &t, 0, 0);
        Ok(out)
    })?)?;
    u.set("GetActivityIDByName", lua.create_function(|_, name: String| Ok(activity_id(&name)))?)?;
    u.set("GetActivityNameByID", lua.create_function(|_, id: f64| Ok(activity_name(id as i32)))?)?;
    u.set("GetAnimEventIDByName", lua.create_function(|_, name: String| {
        Ok(match name.to_ascii_uppercase().as_str() {
            "AE_EMPTY" => 0,
            _ => -1,
        })
    })?)?;
    u.set("GetAnimEventNameByID", lua.create_function(|_, id: f64| Ok(if id as i32 == 0 { Some("AE_EMPTY") } else { None }))?)?;
    u.set("SharedRandom", lua.create_function(|lua, (name, lo, hi, extra): (String, f64, f64, Option<f64>)| {
        let seed = ctx(lua).shared.lock().ext.prediction_seed;
        let add = extra.unwrap_or(0.0) as i32;
        let mut h = crc32fast::Hasher::new();
        h.update(&seed.to_le_bytes());
        h.update(&add.to_le_bytes());
        h.update(name.as_bytes());
        let s = h.finalize() as i32;
        let mut r = UniformRandom::new(s);
        Ok(r.float(lo as f32, hi as f32) as f64)
    })?)?;
    u.set("__lemni_seeded_animation_index", lua.create_function(|_, (seed, high): (f64, i32)| {
        let mut rng = UniformRandom::new(seed as i32);
        Ok(rng.int(0, high))
    })?)?;
    u.set("__lemni_shared_random_int", lua.create_function(|lua, (name, lo, hi, extra): (String, i32, i32, Option<i32>)| {
        let seed = ctx(lua).shared.lock().ext.prediction_seed;
        if seed == -1 {
            return Ok(None);
        }
        let add = extra.unwrap_or(0);
        let mut h = crc32fast::Hasher::new();
        h.update(&seed.to_le_bytes());
        h.update(&add.to_le_bytes());
        h.update(name.as_bytes());
        let s = h.finalize() as i32;
        let mut r = UniformRandom::new(s);
        Ok(Some(r.int(lo, hi)))
    })?)?;
    u.set("TimerCycle", lua.create_function(|lua, ()| {
        let c = ctx(lua);
        let mut sh = c.shared.lock();
        let now = std::time::Instant::now();
        let prev = sh.ext.timer_cycle.replace(now);
        Ok(prev.map(|p| now.duration_since(p).as_secs_f64() * 1000.0).unwrap_or(0.0))
    })?)?;
    u.set("IsValidModel", lua.create_function(|lua, m: Value| -> mlua::Result<mlua::MultiValue> {
        let ok = match m {
            Value::String(s) if s.as_bytes().is_empty() => return Ok(mlua::MultiValue::new()),
            Value::String(s) => valid_model(lua, &s.to_string_lossy()),
            _ => false,
        };
        Ok(mlua::MultiValue::from_iter([Value::Boolean(ok)]))
    })?)?;
    u.set("IsModelLoaded", lua.create_function(|lua, m: String| Ok(valid_model(lua, &m)))?)?;
    u.set("IsValidProp", lua.create_function(|lua, m: Value| {
        let Value::String(s) = m else { return Ok(false) };
        let s = s.to_string_lossy();
        Ok(valid_model(lua, &s) && phy_solids(lua, &s) == 1)
    })?)?;
    u.set("IsValidRagdoll", lua.create_function(|lua, m: Value| {
        let Value::String(s) = m else { return Ok(false) };
        let s = s.to_string_lossy();
        Ok(valid_model(lua, &s) && phy_solids(lua, &s) > 1)
    })?)?;
    u.set("DecalMaterial", lua.create_function(|lua, name: String| {
        let c = ctx(lua);
        let sh = c.shared.lock();
        Ok(sh.ext.decals.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)).and_then(|(_, m)| m.first().cloned()))
    })?)?;
    u.set("GetModelInfo", lua.create_function(|lua, m: String| {
        let p = model_path(&m);
        if useless_model(&p) {
            return Ok(Value::Nil);
        }
        let vfs = ctx(lua).shared.lock().vfs.clone();
        let Some(data) = vfs.read(&p, PathId::Game) else { return Ok(Value::Nil) };
        let Some(model) = mdl::parse(&data) else { return Ok(Value::Nil) };
        let t = lua.create_table()?;
        t.set("SkinCount", model.skin_families)?;
        let phy = format!("{}.phy", &p[..p.len().saturating_sub(4)]);
        if let Some((_, kv)) = vfs.read(&phy, PathId::Game).and_then(|d| phy_info(&d)) {
            if !kv.is_empty() {
                t.set("KeyValues", kv)?;
            }
        }
        if !model.keyvalues.is_empty() {
            t.set("ModelKeyValues", model.keyvalues.as_str())?;
        }
        let mesh_count: usize = model.bodyparts.iter().map(|b| b.models.iter().filter(|n| !n.is_empty()).count()).sum();
        t.set("MeshCount", mesh_count)?;
        t.set("BoneCount", model.bones.len())?;
        t.set("Flags", model.flags)?;
        t.set("StaticProp", model.flags & 0x10 != 0)?;
        t.set("MaterialCount", model.materials.len())?;
        t.set("SequenceCount", model.sequences.len())?;
        t.set("AttachmentCount", model.attachments.len())?;
        t.set("ModelName", model.name.as_str())?;
        t.set("Version", model.version)?;
        t.set("Checksum", model.checksum)?;
        t.set("SurfacePropName", model.surface_prop.as_str())?;
        t.set("EyePosition", vec(lua, model.eye)?)?;
        t.set("IllumPosition", vec(lua, [0.0, 0.0, 0.0])?)?;
        t.set("HullMin", vec(lua, model.hull_min)?)?;
        t.set("HullMax", vec(lua, model.hull_max)?)?;
        let atts = lua.create_table()?;
        for (i, a) in model.attachments.iter().enumerate() {
            let at = lua.create_table()?;
            at.set("Name", a.name.as_str())?;
            at.set("Bone", a.bone)?;
            at.set("Offset", vec(lua, [a.matrix[3], a.matrix[7], a.matrix[11]])?)?;
            atts.raw_set(i + 1, at)?;
        }
        t.set("Attachments", atts)?;
        let bones = lua.create_table()?;
        for (i, b) in model.bones.iter().enumerate() {
            let bt = lua.create_table()?;
            bt.set("Name", b.name.as_str())?;
            bt.set("Parent", b.parent)?;
            bt.set("Position", vec(lua, b.pos)?)?;
            bones.raw_set(i + 1, bt)?;
        }
        t.set("Bones", bones)?;
        let mut seqs_all = model.sequences.clone();
        let mut includes: Vec<String> = Vec::new();
        let mut queue: Vec<String> = model.includes.iter().rev().cloned().collect();
        let mut labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for (i, s) in seqs_all.iter().enumerate() {
            labels.entry(s.label.to_ascii_lowercase()).or_insert(i);
        }
        while let Some(inc) = queue.pop() {
            let ip = vfs::normalize(&inc);
            if includes.contains(&ip) || includes.len() > 1024 {
                continue;
            }
            includes.push(ip.clone());
            let data = vfs.read(&ip, PathId::Game).or_else(|| {
                if includes.iter().any(|x| x == "models/error.mdl") {
                    return None;
                }
                includes.push("models/error.mdl".to_string());
                vfs.read("models/error.mdl", PathId::Game)
            });
            if let Some(im) = data.and_then(|d| mdl::parse(&d)) {
                for s in im.sequences {
                    match labels.get(&s.label.to_ascii_lowercase()) {
                        None => {
                            labels.insert(s.label.to_ascii_lowercase(), seqs_all.len());
                            seqs_all.push(s);
                        }
                        Some(&k) if seqs_all[k].flags & 0x0800 != 0 => seqs_all[k] = s,
                        Some(_) => {}
                    }
                }
                queue.extend(im.includes.into_iter().rev());
            }
        }
        let seqs = lua.create_table()?;
        for (i, s) in seqs_all.iter().enumerate() {
            let st = lua.create_table()?;
            st.set("Name", s.label.as_str())?;
            st.set("Activity", s.activity_name.as_str())?;
            st.set("ActivityID", activity_id(&s.activity_name))?;
            st.set("ActivityWeight", s.activity_weight)?;
            st.set("Events", lua.create_table()?)?;
            seqs.raw_set(i + 1, st)?;
        }
        t.set("Sequences", seqs)?;
        let mats = lua.create_table()?;
        for (i, n) in model.materials.iter().enumerate() {
            mats.raw_set(i + 1, n.as_str())?;
        }
        t.set("Materials", mats)?;
        let dirs = lua.create_table()?;
        for (i, n) in model.material_dirs.iter().enumerate() {
            dirs.raw_set(i + 1, n.as_str())?;
        }
        t.set("MaterialDirectories", dirs)?;
        t.set("IncludeModelCount", model.includes.len())?;
        t.set("IncludeModels", lua.create_sequence_from(model.includes.iter().map(|s| s.as_str()))?)?;
        t.set("HitBoxSets", lua.create_table()?)?;
        Ok(Value::Table(t))
    })?)?;

    let h = lua.create_table()?;
    h.set("u64str", lua.create_function(|_, s: mlua::String| Ok(u64_from_le(&s.as_bytes()).to_string()))?)?;
    h.set("u64bytes", lua.create_function(|lua, v: Value| {
        let n: u64 = match &v {
            Value::String(s) => {
                let t = s.to_string_lossy();
                let t = t.trim();
                t.parse::<u64>().or_else(|_| t.parse::<i64>().map(|i| i as u64)).or_else(|_| t.parse::<f64>().map(|f| f as u64)).unwrap_or(0)
            }
            Value::Integer(i) => *i as u64,
            Value::Number(f) => {
                if *f < 0.0 {
                    (*f as i64) as u64
                } else {
                    *f as u64
                }
            }
            _ => 0,
        };
        lua.create_string(n.to_le_bytes())
    })?)?;
    crate::ienv(&lua).set("__lemni_u64", h)?;
    crate::iload(&lua, include_str!("misc.lua"), "=lemni_misc").exec()?;
    Ok(())
}
