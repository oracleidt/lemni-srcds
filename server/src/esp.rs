use crate::game::Game;
use crate::trace::ray_box;
use physics::BodyId;
use sendtable::Value;
use std::collections::HashMap;

const SURF_TRANS: i32 = 0x0010;
const CHECK_EVERY: u32 = 2;
const HOLD_TICKS: u32 = 10;
const FSOLID_NOT_SOLID: i32 = 0x0004;
const EF_NODRAW: i32 = 0x0020;

#[derive(Default)]
pub struct EspCache {
    pub np: usize,
    pub last_check: Vec<u32>,
    pub visible_until: Vec<u32>,
    pub see_through: HashMap<String, bool>,
    pub bypass: std::collections::HashSet<usize>,
}

pub(crate) enum Kind {
    Body(BodyId),
    Brush(usize, [f32; 3], [f32; 3]),
}

pub(crate) struct Occluder {
    pub(crate) lo: [f32; 3],
    pub(crate) hi: [f32; 3],
    pub(crate) kind: Kind,
}

fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '/' && i + 1 < b.len() && b[i + 1] == '/' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c.is_whitespace() || c == '{' || c == '}' {
            i += 1;
            continue;
        }
        if c == '"' {
            let mut j = i + 1;
            while j < b.len() && b[j] != '"' {
                j += 1;
            }
            out.push(b[i + 1..j.min(b.len())].iter().collect::<String>().to_ascii_lowercase());
            i = j + 1;
            continue;
        }
        let mut j = i;
        while j < b.len() && !b[j].is_whitespace() && b[j] != '"' && b[j] != '{' && b[j] != '}' {
            j += 1;
        }
        out.push(b[i..j].iter().collect::<String>().to_ascii_lowercase());
        i = j;
    }
    out
}

fn vmt_see_through(vfs: &vfs::Vfs, path: &str, depth: u32) -> Option<bool> {
    let d = vfs.read(path, vfs::PathId::Game)?;
    let t = tokens(&String::from_utf8_lossy(&d));
    let shader = t.first().cloned().unwrap_or_default();
    if shader.contains("refract") || shader.contains("water") || shader == "unlitgeneric" && t.iter().any(|x| x == "$additive") {
        return Some(true);
    }
    let mut i = 1;
    while i + 1 < t.len() {
        let k = t[i].as_str();
        let v = t[i + 1].as_str();
        match k {
            "$translucent" | "$alphatest" | "$additive" | "$vertexalpha" if v != "0" => return Some(true),
            "$alpha" => {
                if v.parse::<f32>().map(|a| a < 0.99).unwrap_or(false) {
                    return Some(true);
                }
            }
            "include" if depth < 3 => {
                let inc = v.replace('\\', "/");
                if let Some(r) = vmt_see_through(vfs, &inc, depth + 1) {
                    if r {
                        return Some(true);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    Some(false)
}

fn model_see_through(vfs: &vfs::Vfs, model: &str) -> bool {
    let Some(data) = vfs.read(model, vfs::PathId::Game) else { return true };
    let Some(m) = mdl::parse(&data) else { return true };
    for mat in &m.materials {
        let mat = mat.replace('\\', "/").to_ascii_lowercase();
        let mut found = false;
        for dir in m.material_dirs.iter().map(|d| d.replace('\\', "/").to_ascii_lowercase()).chain(std::iter::once(String::new())) {
            let dir = dir.trim_start_matches('/').to_string();
            let p = format!("materials/{}{}.vmt", if dir.is_empty() || dir.ends_with('/') { dir.clone() } else { format!("{dir}/") }, mat);
            if let Some(r) = vmt_see_through(vfs, &p, 0) {
                if r {
                    return true;
                }
                found = true;
                break;
            }
        }
        if !found {
            return true;
        }
    }
    false
}

fn geti(g: &Game, idx: usize, n: &str) -> i32 {
    match g.world.get(idx, n) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

fn getv(g: &Game, idx: usize, n: &str) -> [f32; 3] {
    match g.world.get(idx, n) {
        Some(Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

impl Game {
    pub(crate) fn esp_occluders(&mut self, np: usize) -> Vec<Occluder> {
        let mut out = Vec::new();
        let hw = self.world.high_water;
        let mut cache = std::mem::take(&mut self.esp_cache.see_through);
        for idx in (np + 1)..hw {
            let Some(e) = self.world.ents[idx].as_ref() else { continue };
            let _ = e;
            if geti(self, idx, "m_usSolidFlags") & FSOLID_NOT_SOLID != 0 || geti(self, idx, "m_fEffects") & EF_NODRAW != 0 {
                continue;
            }
            if geti(self, idx, "m_nRenderMode") != 0 {
                continue;
            }
            if let Some(Value::Int(c)) = self.world.get(idx, "m_clrRender") {
                if ((*c as u32) >> 24) & 0xff != 0xff {
                    continue;
                }
            }
            if crate::vehicle::parent_of(&self.world, idx).is_some() {
                continue;
            }
            let Some(model) = self.model_name(idx) else { continue };
            if let Some(n) = model.strip_prefix('*') {
                let Ok(n) = n.parse::<usize>() else { continue };
                if geti(self, idx, "m_nSolidType") == 0 {
                    continue;
                }
                let Some(cm) = self.collision.as_ref() else { continue };
                let Some(bm) = cm.models.get(n) else { continue };
                let o = crate::vehicle::abs_origin(&self.world, idx);
                let ang = self.get_angles(idx);
                let r = bm.mins.iter().chain(bm.maxs.iter()).fold(0.0f32, |m, v| m.max(v.abs())) * 1.7321;
                out.push(Occluder { lo: [o[0] - r, o[1] - r, o[2] - r], hi: [o[0] + r, o[1] + r, o[2] + r], kind: Kind::Brush(n, o, ang) });
                continue;
            }
            let cls = self.classname(idx);
            if cls.starts_with("weapon_") || cls.starts_with("npc_") || cls == "prop_ragdoll" || crate::trace::is_npc_class(&cls) {
                continue;
            }
            let Some(body) = self.phys_body(idx) else { continue };
            let mn = getv(self, idx, "m_vecMins");
            let mx = getv(self, idx, "m_vecMaxs");
            let size = (0..3).map(|k| mx[k] - mn[k]).fold(f32::MAX, f32::min);
            if size < 2.0 {
                continue;
            }
            let lm = model.to_ascii_lowercase();
            let st = match cache.get(&lm) {
                Some(v) => *v,
                None => {
                    let v = self.vfs.as_ref().map(|v| model_see_through(v, &lm)).unwrap_or(true);
                    cache.insert(lm, v);
                    v
                }
            };
            if st {
                continue;
            }
            let o = crate::vehicle::abs_origin(&self.world, idx);
            let r = mn.iter().chain(mx.iter()).fold(0.0f32, |m, v| m.max(v.abs())) * 1.7321;
            out.push(Occluder { lo: [o[0] - r, o[1] - r, o[2] - r], hi: [o[0] + r, o[1] + r, o[2] + r], kind: Kind::Body(body) });
        }
        self.esp_cache.see_through = cache;
        out
    }

    fn esp_ray_clear(&self, occ: &[Occluder], a: [f32; 3], b: [f32; 3]) -> bool {
        if let Some(cm) = self.collision.as_ref() {
            let mut s = a;
            for _ in 0..6 {
                let r = cm.trace(s, b, [0.0; 3], [0.0; 3], bsp::CONTENTS_SOLID | bsp::CONTENTS_OPAQUE);
                if r.fraction >= 1.0 && !r.startsolid {
                    break;
                }
                let trans = cm.surface(r.texinfo).map(|(f, _)| f & SURF_TRANS != 0).unwrap_or(false);
                if !trans {
                    return false;
                }
                let d = [b[0] - s[0], b[1] - s[1], b[2] - s[2]];
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
                let step = r.fraction + 2.0 / len;
                if step >= 1.0 {
                    break;
                }
                s = [s[0] + d[0] * step, s[1] + d[1] * step, s[2] + d[2] * step];
            }
        }
        if let Some(d) = self.dispcol.as_ref() {
            if d.trace_max(a, b, [0.0; 3], [0.0; 3], 1.0).is_some() {
                return false;
            }
        }
        for o in occ {
            if ray_box(a, b, o.lo, o.hi).is_none() {
                continue;
            }
            let hit = match &o.kind {
                Kind::Body(body) => self.phys.as_ref().and_then(|p| p.world.sweep_box_body(*body, a, b, [0.0; 3], [0.0; 3])).is_some_and(|(f, _, ss)| !ss && f < 0.999),
                Kind::Brush(n, org, ang) => self.collision.as_ref().is_some_and(|cm| {
                    let r = movement::trace_rotated_brush(cm, *n, *org, *ang, a, b, [0.0; 3], [0.0; 3], bsp::CONTENTS_SOLID);
                    r.fraction < 0.999 && !r.startsolid
                }),
            };
            if hit {
                return false;
            }
        }
        true
    }

    fn esp_target_box(&self, t: usize) -> ([f32; 3], [f32; 3]) {
        let o = crate::vehicle::abs_origin(&self.world, t);
        let ducked = geti(self, t, "m_fFlags") & 2 != 0;
        let mut lo = [o[0] - 16.0, o[1] - 16.0, o[2]];
        let mut hi = [o[0] + 16.0, o[1] + 16.0, o[2] + if ducked { 36.0 } else { 72.0 }];
        let mut add = |bones: &[mdl::math::Mat], pad: f32| {
            for m in bones {
                let p = [m[0][3], m[1][3], m[2][3]];
                if (p[0] - o[0]).abs() > 512.0 || (p[1] - o[1]).abs() > 512.0 || (p[2] - o[2]).abs() > 512.0 {
                    continue;
                }
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k] - pad);
                    hi[k] = hi[k].max(p[k] + pad);
                }
            }
        };
        if let Some(b) = self.setup_bones(t) {
            add(&b, 8.0);
        }
        if let Some(Value::Int(h)) = self.world.get(t, "m_hActiveWeapon") {
            let h = *h as i64 & 0x7f_ffff;
            if h != 0x7f_ffff {
                let w = (h & 0x1fff) as usize;
                if self.world.ents.get(w).is_some_and(|e| e.is_some()) {
                    if let Some(b) = self.setup_bones(w) {
                        add(&b, 6.0);
                    }
                }
            }
        }
        (lo, hi)
    }

    pub fn esp_visibility(&mut self, np: usize, eyes: &[[f32; 3]], spec: &[u16]) -> (usize, Vec<bool>) {
        let n = np + 1;
        let tick = self.world.tick as u32;
        if self.esp_cache.np != np || self.esp_cache.last_check.len() != n * n {
            self.esp_cache.np = np;
            self.esp_cache.last_check = vec![0; n * n];
            self.esp_cache.visible_until = vec![0; n * n];
        }
        let mut hidden = vec![false; n * n];
        let alive = |g: &Self, i: usize| g.players.get(i - 1).is_some_and(|p| p.is_some()) && g.world.ents.get(i).is_some_and(|e| e.is_some());
        let human = |g: &Self, i: usize| g.players.get(i - 1).and_then(|p| p.as_ref()).is_some_and(|p| !p.data.bot);
        let viewers: Vec<usize> = (1..=np).filter(|&v| alive(self, v) && human(self, v) && !self.esp_cache.bypass.contains(&v)).collect();
        if viewers.is_empty() {
            return (n, hidden);
        }
        let mut due_any = false;
        for &v in &viewers {
            for t in 1..=np {
                if t != v && alive(self, t) {
                    let k = v * n + t;
                    let lc = self.esp_cache.last_check[k];
                    if lc == 0 || tick.wrapping_sub(lc) >= CHECK_EVERY {
                        due_any = true;
                    }
                }
            }
        }
        let occ = if due_any { self.esp_occluders(np) } else { Vec::new() };
        let mut boxes: Vec<Option<([f32; 3], [f32; 3])>> = vec![None; n];
        for &v in &viewers {
            let eye = eyes.get(v).copied().unwrap_or([0.0; 3]);
            let vvel = self.players[v - 1].as_ref().map(|p| p.mv.velocity).unwrap_or([0.0; 3]);
            let vmoving = vvel[0] * vvel[0] + vvel[1] * vvel[1] + vvel[2] * vvel[2] > 400.0;
            let eye2 = [eye[0] + vvel[0] * 0.1, eye[1] + vvel[1] * 0.1, eye[2] + vvel[2] * 0.1];
            for t in 1..=np {
                if t == v || !alive(self, t) {
                    continue;
                }
                let k = v * n + t;
                if spec.get(v).copied().unwrap_or(0) as usize == t {
                    self.esp_cache.visible_until[k] = tick + HOLD_TICKS;
                    continue;
                }
                let lc = self.esp_cache.last_check[k];
                if lc == 0 || tick.wrapping_sub(lc) >= CHECK_EVERY {
                    self.esp_cache.last_check[k] = tick.max(1);
                    let (lo, hi) = match boxes[t] {
                        Some(b) => b,
                        None => {
                            let b = self.esp_target_box(t);
                            boxes[t] = Some(b);
                            b
                        }
                    };
                    let tv = self.players[t - 1].as_ref().map(|p| p.mv.velocity).unwrap_or([0.0; 3]);
                    let tmoving = tv[0] * tv[0] + tv[1] * tv[1] + tv[2] * tv[2] > 400.0;
                    let mut seen = false;
                    'outer: for lead in [0.0f32, 0.15] {
                        if lead > 0.0 && !tmoving {
                            break;
                        }
                        let off = [tv[0] * lead, tv[1] * lead, tv[2] * lead];
                        let l = [lo[0] + off[0], lo[1] + off[1], lo[2] + off[2]];
                        let h = [hi[0] + off[0], hi[1] + off[1], hi[2] + off[2]];
                        for p in sample_points(eye, l, h) {
                            if self.esp_ray_clear(&occ, eye, p) || (vmoving && self.esp_ray_clear(&occ, eye2, p)) {
                                seen = true;
                                break 'outer;
                            }
                        }
                    }
                    if seen {
                        self.esp_cache.visible_until[k] = tick + HOLD_TICKS;
                    }
                }
                hidden[k] = tick > self.esp_cache.visible_until[k];
            }
        }
        (n, hidden)
    }
}

fn sample_points(eye: [f32; 3], lo: [f32; 3], hi: [f32; 3]) -> Vec<[f32; 3]> {
    let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
    let mut pts = vec![c];
    for axis in 0..3 {
        let face = if eye[axis] < lo[axis] {
            lo[axis]
        } else if eye[axis] > hi[axis] {
            hi[axis]
        } else {
            continue;
        };
        let (u, w) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        for i in 0..3 {
            for j in 0..3 {
                let mut p = [0.0f32; 3];
                p[axis] = face;
                p[u] = lo[u] + (hi[u] - lo[u]) * (0.02 + 0.48 * i as f32);
                p[w] = lo[w] + (hi[w] - lo[w]) * (0.02 + 0.48 * j as f32);
                pts.push(p);
            }
        }
    }
    pts
}
