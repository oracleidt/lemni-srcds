use crate::{ctx, Runtime};
use mdl::anim::{self, Quat};
use mlua::{Lua, Table, Value};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

type PoseModel = mdl::pose::PoseModel;

type PoseKey = (String, i32, i32, Vec<i32>);

#[derive(Default)]
struct Cache {
    models: HashMap<String, Option<Arc<PoseModel>>>,
    poses: HashMap<PoseKey, Arc<Vec<f32>>>,
}

fn cache() -> &'static Mutex<Cache> {
    static C: OnceLock<Mutex<Cache>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(Cache::default()))
}

fn norm_path(p: &str) -> String {
    let mut p = p.replace('\\', "/").to_ascii_lowercase();
    if !p.ends_with(".mdl") {
        p.push_str(".mdl");
    }
    p
}

fn load_model(lua: &Lua, path: &str) -> Option<Arc<PoseModel>> {
    let key = norm_path(path);
    if let Some(m) = cache().lock().models.get(&key) {
        return m.clone();
    }
    let vfs = ctx(lua).shared.lock().vfs.clone();
    let read = |p: &str| vfs.read(&vfs::normalize(p), vfs::PathId::Game);
    let anisrc = |p: &str| -> Option<mdl::studio::AniLoader> {
        let (m, c) = vfs.locate(&vfs::normalize(p), vfs::PathId::Game)?;
        Some(Arc::new(move |o, l| m.read_range(&c, o, l)))
    };
    let m = PoseModel::cached(&key, &read, &anisrc);
    let mut c = cache().lock();
    if c.models.len() > 512 {
        c.models.clear();
    }
    c.models.insert(key, m.clone());
    m
}

fn qmul(a: Quat, b: Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

type Manip = HashMap<usize, [f32; 9]>;

fn evaluate(pm: &PoseModel, seq: usize, cycle: f32, poses: &HashMap<String, f32>, manip: &Manip) -> Option<Vec<f32>> {
    let norm = pm.normalize_poses(&|n: &str| poses.get(n).copied());
    let mut local = pm.local_pose(seq as i32, cycle, &norm, &[]);
    for (b, m) in manip.iter() {
        if let Some(slot) = local.get_mut(*b) {
            slot.0 = [slot.0[0] + m[0], slot.0[1] + m[1], slot.0[2] + m[2]];
            if m[3] != 0.0 || m[4] != 0.0 || m[5] != 0.0 {
                let r = [m[5].to_radians(), m[3].to_radians(), m[4].to_radians()];
                slot.1 = qmul(slot.1, anim::radian_euler_quat(r));
            }
        }
    }
    let mut mats = pm.to_model(&local);
    for (b, m) in manip.iter() {
        if let Some(mt) = mats.get_mut(*b) {
            for row in mt.iter_mut() {
                row[0] *= m[6];
                row[1] *= m[7];
                row[2] *= m[8];
            }
        }
    }
    let mut out = Vec::with_capacity(mats.len() * 12);
    for m in mats {
        for r in m.iter() {
            out.extend_from_slice(r);
        }
    }
    Some(out)
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    crate::ienv(&lua).set(
        "__lemni_bone_pose",
        lua.create_function(|lua, (path, seq, cycle, poses, manip_t): (String, i64, f64, Option<Table>, Option<Table>)| {
            let Some(pm) = load_model(lua, &path) else { return Ok(Value::Nil) };
            let mut pv: HashMap<String, f32> = HashMap::new();
            if let Some(t) = poses {
                for pair in t.pairs::<String, f64>() {
                    let (k, v) = pair?;
                    pv.insert(k.to_ascii_lowercase(), v as f32);
                }
            }
            let mut manip: Manip = HashMap::new();
            if let Some(t) = manip_t {
                for pair in t.pairs::<i64, Table>() {
                    let (b, v) = pair?;
                    let mut a = [0.0f32, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
                    for (k, x) in a.iter_mut().enumerate() {
                        if let Ok(n) = v.raw_get::<f64>(k + 1) {
                            *x = n as f32;
                        }
                    }
                    manip.insert(b.max(0) as usize, a);
                }
            }
            let cq = (cycle.clamp(0.0, 1.0) * 1024.0).round() as i32;
            if !manip.is_empty() {
                let Some(v) = evaluate(&pm, seq.max(0) as usize, cq as f32 / 1024.0, &pv, &manip) else { return Ok(Value::Nil) };
                return Ok(Value::Table(lua.create_sequence_from(v.iter().map(|x| *x as f64))?));
            }
            let pkey: Vec<i32> = pm.pose_params.iter().map(|p| (pv.get(&p.name.to_ascii_lowercase()).copied().unwrap_or(0.0) * 16.0).round() as i32).collect();
            let key = (norm_path(&path), seq as i32, cq, pkey);
            let hit = cache().lock().poses.get(&key).cloned();
            let flat = match hit {
                Some(f) => f,
                None => {
                    let Some(v) = evaluate(&pm, seq.max(0) as usize, cq as f32 / 1024.0, &pv, &manip) else { return Ok(Value::Nil) };
                    let v = Arc::new(v);
                    let mut c = cache().lock();
                    if c.poses.len() > 8192 {
                        c.poses.clear();
                    }
                    c.poses.insert(key, v.clone());
                    v
                }
            };
            Ok(Value::Table(lua.create_sequence_from(flat.iter().map(|x| *x as f64))?))
        })?,
    )?;
    Ok(())
}
