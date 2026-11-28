use std::collections::HashMap;

use crate::kv::parse_kv;

#[derive(Debug, Clone)]
pub struct SurfaceData {
    pub friction: f32,
    pub elasticity: f32,
    pub density: f32,
    pub thickness: f32,
    pub dampening: f32,
    pub reflectivity: f32,
    pub hardness_factor: f32,
    pub roughness_factor: f32,
    pub rough_threshold: f32,
    pub hard_threshold: f32,
    pub hard_velocity_threshold: f32,
    pub step_left: String,
    pub step_right: String,
    pub impact_soft: String,
    pub impact_hard: String,
    pub scrape_smooth: String,
    pub scrape_rough: String,
    pub bullet_impact: String,
    pub rolling: String,
    pub break_sound: String,
    pub strain_sound: String,
    pub game_material: u8,
    pub jump_factor: f32,
    pub max_speed_factor: f32,
    pub climbable: bool,
}

impl Default for SurfaceData {
    fn default() -> Self {
        Self {
            friction: 0.8,
            elasticity: 0.25,
            density: 2000.0,
            thickness: 0.0,
            dampening: 0.0,
            reflectivity: 0.66,
            hardness_factor: 1.0,
            roughness_factor: 1.0,
            rough_threshold: 0.5,
            hard_threshold: 0.5,
            hard_velocity_threshold: 0.0,
            step_left: String::new(),
            step_right: String::new(),
            impact_soft: String::new(),
            impact_hard: String::new(),
            scrape_smooth: String::new(),
            scrape_rough: String::new(),
            bullet_impact: String::new(),
            rolling: String::new(),
            break_sound: String::new(),
            strain_sound: String::new(),
            game_material: b'C',
            jump_factor: 1.0,
            max_speed_factor: 1.0,
            climbable: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SurfaceProps {
    names: Vec<String>,
    index: HashMap<String, u16>,
    data: Vec<SurfaceData>,
}

impl Default for SurfaceProps {
    fn default() -> Self {
        Self::new()
    }
}

impl SurfaceProps {
    pub fn new() -> Self {
        let mut s = Self { names: Vec::new(), index: HashMap::new(), data: Vec::new() };
        s.insert("default", SurfaceData::default());
        s
    }

    fn insert(&mut self, name: &str, d: SurfaceData) -> u16 {
        let key = name.to_ascii_lowercase();
        if let Some(&i) = self.index.get(&key) {
            self.data[i as usize] = d;
            return i;
        }
        let i = self.data.len() as u16;
        self.names.push(name.to_string());
        self.index.insert(key, i);
        self.data.push(d);
        i
    }

    pub fn parse(&mut self, text: &str) -> usize {
        let mut n = 0;
        for b in parse_kv(text) {
            let existing = self.find(&b.name);
            let mut d = match existing {
                Some(i) => self.data[i as usize].clone(),
                None => self.data[0].clone(),
            };
            for (k, v) in &b.pairs {
                let k = k.to_ascii_lowercase();
                let f = || v.trim().parse::<f32>().ok();
                match k.as_str() {
                    "base" => {
                        if let Some(bi) = self.find(v) {
                            d = self.data[bi as usize].clone();
                        }
                    }
                    "friction" => d.friction = f().unwrap_or(d.friction),
                    "elasticity" => d.elasticity = f().unwrap_or(d.elasticity),
                    "density" => d.density = f().unwrap_or(d.density),
                    "thickness" => d.thickness = f().unwrap_or(d.thickness),
                    "dampening" => d.dampening = f().unwrap_or(d.dampening),
                    "audioreflectivity" => d.reflectivity = f().unwrap_or(d.reflectivity),
                    "audiohardnessfactor" => d.hardness_factor = f().unwrap_or(d.hardness_factor),
                    "audioroughnessfactor" => d.roughness_factor = f().unwrap_or(d.roughness_factor),
                    "scraperoughthreshold" => d.rough_threshold = f().unwrap_or(d.rough_threshold),
                    "impacthardthreshold" => d.hard_threshold = f().unwrap_or(d.hard_threshold),
                    "audiohardminvelocity" => d.hard_velocity_threshold = f().unwrap_or(d.hard_velocity_threshold),
                    "stepleft" => d.step_left = v.clone(),
                    "stepright" => d.step_right = v.clone(),
                    "impactsoft" => d.impact_soft = v.clone(),
                    "impacthard" => d.impact_hard = v.clone(),
                    "scrapesmooth" => d.scrape_smooth = v.clone(),
                    "scraperough" => d.scrape_rough = v.clone(),
                    "bulletimpact" => d.bullet_impact = v.clone(),
                    "rolling" => d.rolling = v.clone(),
                    "break" => d.break_sound = v.clone(),
                    "strain" => d.strain_sound = v.clone(),
                    "jumpfactor" => d.jump_factor = f().unwrap_or(d.jump_factor),
                    "maxspeedfactor" => d.max_speed_factor = f().unwrap_or(d.max_speed_factor),
                    "climbable" => d.climbable = f().unwrap_or(0.0) != 0.0,
                    "gamematerial" => {
                        let t = v.trim();
                        d.game_material = match t.parse::<u32>() {
                            Ok(n) if t.len() > 1 => n as u8,
                            _ => t.bytes().next().unwrap_or(b'C'),
                        };
                    }
                    _ => {}
                }
            }
            self.insert(&b.name, d);
            n += 1;
        }
        n
    }

    pub fn find(&self, name: &str) -> Option<u16> {
        self.index.get(&name.to_ascii_lowercase()).copied()
    }

    pub fn index_of(&self, name: &str) -> u16 {
        self.find(name).unwrap_or(0)
    }

    pub fn get(&self, i: u16) -> &SurfaceData {
        self.data.get(i as usize).unwrap_or(&self.data[0])
    }

    pub fn name(&self, i: u16) -> &str {
        self.names.get(i as usize).map(|s| s.as_str()).unwrap_or("default")
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
