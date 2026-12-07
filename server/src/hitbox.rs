use crate::game::Game;
use mdl::anim::{concat, Mat34};
use mdl::pose::{ray_obb, PoseModel};
use parking_lot::Mutex;
use sendtable::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
pub struct HitboxCache {
    models: Mutex<HashMap<String, Option<Arc<PoseModel>>>>,
    bones: Mutex<HashMap<usize, (u32, u32, Arc<Vec<Mat34>>)>>,
}

impl HitboxCache {
    pub fn clear(&self) {
        self.models.lock().clear();
        self.bones.lock().clear();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HitboxHit {
    pub fraction: f32,
    pub normal: [f32; 3],
    pub group: i32,
    pub hitbox: i32,
}

fn geti(g: &Game, idx: usize, n: &str) -> i32 {
    match g.world.get(idx, n) {
        Some(Value::Int(v)) => *v,
        Some(Value::Float(f)) => *f as i32,
        _ => 0,
    }
}

fn getf(g: &Game, idx: usize, n: &str) -> f32 {
    match g.world.get(idx, n) {
        Some(Value::Float(v)) => *v,
        Some(Value::Int(v)) => *v as f32,
        _ => 0.0,
    }
}

impl Game {
    pub fn pose_model(&self, model: &str) -> Option<Arc<PoseModel>> {
        let key = model.to_ascii_lowercase().replace('\\', "/");
        if let Some(m) = self.hitboxes.models.lock().get(&key) {
            return m.clone();
        }
        let vfs = self.vfs.clone();
        let read = |p: &str| vfs.as_ref().and_then(|v| v.read(p, vfs::PathId::Game));
        let anisrc = |p: &str| -> Option<mdl::studio::AniLoader> {
            let (m, c) = vfs.as_ref()?.locate(p, vfs::PathId::Game)?;
            Some(Arc::new(move |o, l| m.read_range(&c, o, l)))
        };
        let pm = PoseModel::cached(&key, &read, &anisrc);
        self.hitboxes.models.lock().insert(key, pm.clone());
        pm
    }

    pub fn bone_matrices(&self, idx: usize) -> Option<(Arc<PoseModel>, Arc<Vec<Mat34>>)> {
        let serial = self.world.ents.get(idx)?.as_ref()?.serial;
        let model = self.model_name(idx)?;
        let pm = self.pose_model(&model)?;
        if pm.hitboxes.is_empty() {
            return None;
        }
        let tick = self.world.tick;
        if let Some((t, s, m)) = self.hitboxes.bones.lock().get(&idx) {
            if *t == tick && *s == serial {
                return Some((pm, m.clone()));
            }
        }
        let seq = geti(self, idx, "m_nSequence");
        let cycle = getf(self, idx, "m_flCycle");
        let mut poses = vec![0.0f32; pm.pose_params.len().max(24)];
        for (k, p) in poses.iter_mut().enumerate().take(24) {
            *p = getf(self, idx, &format!("m_flPoseParameter.{k:03}"));
        }
        let n = geti(self, idx, "lengthprop15").clamp(0, 15) as usize;
        let mut layers = Vec::with_capacity(n);
        for k in 0..n {
            let w = getf(self, idx, &format!("m_AnimOverlay.{k:03}.m_flWeight"));
            let order = geti(self, idx, &format!("m_AnimOverlay.{k:03}.m_nOrder"));
            if w <= 0.0 || order >= 15 {
                continue;
            }
            layers.push((geti(self, idx, &format!("m_AnimOverlay.{k:03}.m_nSequence")), getf(self, idx, &format!("m_AnimOverlay.{k:03}.m_flCycle")), w, order));
        }
        let local = pm.compute(seq, cycle, &poses, &layers);
        let origin = crate::vehicle::abs_origin(&self.world, idx);
        let ang = self.get_angles(idx);
        let mut ent = crate::ragdoll::angle_matrix(ang, origin);
        let scale = match self.world.get(idx, "m_flModelScale") {
            Some(Value::Float(s)) if *s > 0.0 => *s,
            _ => 1.0,
        };
        if scale != 1.0 {
            for row in ent.iter_mut() {
                for c in row.iter_mut().take(3) {
                    *c *= scale;
                }
            }
        }
        let world: Vec<Mat34> = local.iter().map(|m| concat(&ent, m)).collect();
        let arc = Arc::new(world);
        self.hitboxes.bones.lock().insert(idx, (tick, serial, arc.clone()));
        Some((pm, arc))
    }

    pub fn hitbox_trace(&self, idx: usize, start: [f32; 3], end: [f32; 3]) -> Option<HitboxHit> {
        let (pm, bones) = self.bone_matrices(idx)?;
        let mut best: Option<HitboxHit> = None;
        for (k, h) in pm.hitboxes.iter().enumerate() {
            let Some(m) = bones.get(h.bone.max(0) as usize) else { continue };
            if let Some((t, n)) = ray_obb(m, h.bbmin, h.bbmax, start, end) {
                if best.map(|b| t < b.fraction).unwrap_or(true) {
                    best = Some(HitboxHit { fraction: t, normal: n, group: h.group, hitbox: k as i32 });
                }
            }
        }
        best
    }
}
