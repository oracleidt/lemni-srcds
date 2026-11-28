use crate::TempEnt;
use sendtable::{Registry, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct EffectData {
    pub origin: [f32; 3],
    pub start: [f32; 3],
    pub normal: [f32; 3],
    pub angles: [f32; 3],
    pub flags: i32,
    pub magnitude: f32,
    pub scale: f32,
    pub radius: f32,
    pub attachment: i32,
    pub surface_prop: i32,
    pub material: i32,
    pub damage_type: i32,
    pub hitbox: i32,
    pub color: i32,
    pub entindex: i32,
    pub effect_name: i32,
    pub custom_colors: Option<([f32; 3], [f32; 3])>,
    pub control_point1: Option<(i32, [f32; 3])>,
    pub allow_override: bool,
}

impl Default for EffectData {
    fn default() -> Self {
        Self {
            origin: [0.0; 3],
            start: [0.0; 3],
            normal: [0.0; 3],
            angles: [0.0; 3],
            flags: 0,
            magnitude: 0.0,
            scale: 1.0,
            radius: 0.0,
            attachment: 0,
            surface_prop: 0,
            material: 0,
            damage_type: 0,
            hitbox: 0,
            color: 0,
            entindex: 0,
            effect_name: 0,
            custom_colors: None,
            control_point1: None,
            allow_override: false,
        }
    }
}

impl EffectData {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = TempEnt::new(reg, "CTEEffectDispatch")?;
        t.delay = delay;
        t.set_vector(reg, "m_vOrigin", self.origin);
        t.set_vector(reg, "m_vStart", self.start);
        t.set_vector(reg, "m_vNormal", self.normal);
        t.set_vector(reg, "m_vAngles", self.angles);
        t.set_int(reg, "m_fFlags", self.flags);
        t.set_float(reg, "m_flMagnitude", self.magnitude);
        t.set_float(reg, "m_flScale", self.scale);
        t.set_float(reg, "m_flRadius", self.radius);
        t.set_int(reg, "m_nAttachmentIndex", self.attachment);
        t.set_int(reg, "m_nSurfaceProp", self.surface_prop);
        t.set_int(reg, "m_nMaterial", self.material);
        t.set_int(reg, "m_nDamageType", self.damage_type);
        t.set_int(reg, "m_nHitBox", self.hitbox);
        t.set_int(reg, "m_nColor", self.color);
        t.set_int(reg, "entindex", self.entindex);
        t.set_int(reg, "m_iEffectName", self.effect_name);
        if let Some((c1, c2)) = self.custom_colors {
            t.set_int(reg, "m_bCustomColors", 1);
            t.set_vector(reg, "m_CustomColors.m_vecColor1", c1);
            t.set_vector(reg, "m_CustomColors.m_vecColor2", c2);
        }
        if let Some((att, off)) = self.control_point1 {
            t.set_int(reg, "m_bControlPoint1", 1);
            t.set_int(reg, "m_ControlPoint1.m_eParticleAttachment", att);
            t.set_vector(reg, "m_ControlPoint1.m_vecOffset", off);
        }
        t.set_int(reg, "m_bAllowOverride", self.allow_override as i32);
        Some(t)
    }

    pub fn from_tempent(reg: &Registry, t: &TempEnt) -> Option<EffectData> {
        if reg.classes[t.class].name != "CTEEffectDispatch" {
            return None;
        }
        let r = Reader { reg, t };
        let custom = r.int("m_bCustomColors") != 0;
        let cp = r.int("m_bControlPoint1") != 0;
        Some(EffectData {
            origin: r.vec("m_vOrigin"),
            start: r.vec("m_vStart"),
            normal: r.vec("m_vNormal"),
            angles: r.vec("m_vAngles"),
            flags: r.int("m_fFlags"),
            magnitude: r.float("m_flMagnitude"),
            scale: r.float("m_flScale"),
            radius: r.float("m_flRadius"),
            attachment: r.int("m_nAttachmentIndex"),
            surface_prop: r.int("m_nSurfaceProp"),
            material: r.int("m_nMaterial"),
            damage_type: r.int("m_nDamageType"),
            hitbox: r.int("m_nHitBox"),
            color: r.int("m_nColor"),
            entindex: r.int("entindex"),
            effect_name: r.int("m_iEffectName"),
            custom_colors: if custom { Some((r.vec("m_CustomColors.m_vecColor1"), r.vec("m_CustomColors.m_vecColor2"))) } else { None },
            control_point1: if cp { Some((r.int("m_ControlPoint1.m_eParticleAttachment"), r.vec("m_ControlPoint1.m_vecOffset"))) } else { None },
            allow_override: r.int("m_bAllowOverride") != 0,
        })
    }
}

struct Reader<'a> {
    reg: &'a Registry,
    t: &'a TempEnt,
}

impl Reader<'_> {
    fn int(&self, n: &str) -> i32 {
        match self.t.get(self.reg, n) {
            Some(Value::Int(i)) => *i,
            _ => 0,
        }
    }
    fn float(&self, n: &str) -> f32 {
        match self.t.get(self.reg, n) {
            Some(Value::Float(f)) => *f,
            _ => 0.0,
        }
    }
    fn vec(&self, n: &str) -> [f32; 3] {
        if let Some(Value::Vector(v)) = self.t.get(self.reg, n) {
            return *v;
        }
        let mut out = [0.0; 3];
        for (k, o) in out.iter_mut().enumerate() {
            if let Some(Value::Float(f)) = self.t.get(self.reg, &format!("{n}[{k}]")) {
                *o = *f;
            }
        }
        out
    }
}

fn base(reg: &Registry, class: &str, delay: f32) -> Option<TempEnt> {
    let mut t = TempEnt::new(reg, class)?;
    t.delay = delay;
    Some(t)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Explosion {
    pub origin: [f32; 3],
    pub scale: f32,
    pub flags: i32,
    pub radius: i32,
    pub magnitude: i32,
}

impl Explosion {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTEExplosion", delay)?;
        t.set_vector(reg, "m_vecOrigin", self.origin);
        t.set_float(reg, "m_fScale", self.scale);
        t.set_int(reg, "m_nFlags", self.flags);
        t.set_int(reg, "m_nRadius", self.radius);
        t.set_int(reg, "m_nMagnitude", self.magnitude);
        Some(t)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sparks {
    pub origin: [f32; 3],
    pub magnitude: i32,
    pub trail_length: i32,
    pub dir: [f32; 3],
}

impl Sparks {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTESparks", delay)?;
        t.set_vector(reg, "m_vecOrigin", self.origin);
        t.set_int(reg, "m_nMagnitude", self.magnitude);
        t.set_int(reg, "m_nTrailLength", self.trail_length);
        t.set_vector(reg, "m_vecDir", self.dir);
        Some(t)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MetalSparks {
    pub pos: [f32; 3],
    pub dir: [f32; 3],
}

impl MetalSparks {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTEMetalSparks", delay)?;
        t.set_vector(reg, "m_vecPos", self.pos);
        t.set_vector(reg, "m_vecDir", self.dir);
        Some(t)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Decal {
    pub origin: [f32; 3],
    pub start: [f32; 3],
    pub entity: i32,
    pub hitbox: i32,
    pub index: i32,
}

impl Decal {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTEDecal", delay)?;
        t.set_vector(reg, "m_vecOrigin", self.origin);
        t.set_vector(reg, "m_vecStart", self.start);
        t.set_int(reg, "m_nEntity", self.entity);
        t.set_int(reg, "m_nHitbox", self.hitbox);
        t.set_int(reg, "m_nIndex", self.index);
        Some(t)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorldDecal {
    pub origin: [f32; 3],
    pub index: i32,
}

impl WorldDecal {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTEWorldDecal", delay)?;
        t.set_vector(reg, "m_vecOrigin", self.origin);
        t.set_int(reg, "m_nIndex", self.index);
        Some(t)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BloodSprite {
    pub origin: [f32; 3],
    pub direction: [f32; 3],
    pub color: [u8; 4],
    pub size: i32,
}

impl BloodSprite {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTEBloodSprite", delay)?;
        t.set_vector(reg, "m_vecOrigin", self.origin);
        t.set_vector(reg, "m_vecDirection", self.direction);
        t.set_int(reg, "r", self.color[0] as i32);
        t.set_int(reg, "g", self.color[1] as i32);
        t.set_int(reg, "b", self.color[2] as i32);
        t.set_int(reg, "a", self.color[3] as i32);
        t.set_int(reg, "m_nSize", self.size);
        Some(t)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BeamPoints {
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub model_index: i32,
    pub halo_index: i32,
    pub start_frame: i32,
    pub frame_rate: i32,
    pub life: f32,
    pub width: f32,
    pub end_width: f32,
    pub fade_length: i32,
    pub amplitude: f32,
    pub speed: i32,
    pub color: [u8; 4],
    pub flags: i32,
}

impl BeamPoints {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTEBeamPoints", delay)?;
        t.set_vector(reg, "m_vecStartPoint", self.start);
        t.set_vector(reg, "m_vecEndPoint", self.end);
        t.set_int(reg, "m_nModelIndex", self.model_index);
        t.set_int(reg, "m_nHaloIndex", self.halo_index);
        t.set_int(reg, "m_nStartFrame", self.start_frame);
        t.set_int(reg, "m_nFrameRate", self.frame_rate);
        t.set_float(reg, "m_fLife", self.life);
        t.set_float(reg, "m_fWidth", self.width);
        t.set_float(reg, "m_fEndWidth", self.end_width);
        t.set_int(reg, "m_nFadeLength", self.fade_length);
        t.set_float(reg, "m_fAmplitude", self.amplitude);
        t.set_int(reg, "m_nSpeed", self.speed);
        t.set_int(reg, "r", self.color[0] as i32);
        t.set_int(reg, "g", self.color[1] as i32);
        t.set_int(reg, "b", self.color[2] as i32);
        t.set_int(reg, "a", self.color[3] as i32);
        t.set_int(reg, "m_nFlags", self.flags);
        Some(t)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dust {
    pub origin: [f32; 3],
    pub size: f32,
    pub speed: f32,
    pub direction: [f32; 3],
}

impl Dust {
    pub fn to_tempent(&self, reg: &Registry, delay: f32) -> Option<TempEnt> {
        let mut t = base(reg, "CTEDust", delay)?;
        t.set_vector(reg, "m_vecOrigin", self.origin);
        t.set_float(reg, "m_flSize", self.size);
        t.set_float(reg, "m_flSpeed", self.speed);
        t.set_vector(reg, "m_vecDirection", self.direction);
        Some(t)
    }
}
