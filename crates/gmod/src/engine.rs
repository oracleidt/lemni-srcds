#[derive(Debug, Clone, PartialEq)]
pub enum EVal {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Vec([f32; 3]),
    Str(String),
}

#[derive(Debug, Clone, Default)]
pub struct AiEnt {
    pub server_class: String,
    pub classname: String,
    pub origin: [f32; 3],
    pub angles: [f32; 3],
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
    pub movetype: i32,
    pub is_player: bool,
    pub is_npc: bool,
    pub is_vehicle: bool,
    pub in_vehicle: i32,
    pub moving: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PlayerData {
    pub index: u32,
    pub user_id: i32,
    pub name: String,
    pub steam_id64: u64,
    pub address: String,
    pub bot: bool,
    pub ping: u32,
    pub connect_time: f64,
    pub signon: u8,
    pub authed: bool,
    pub owner_steam_id64: u64,
    pub loss: f32,
    pub timeout: f32,
}

#[derive(Debug, Clone, Default)]
pub struct BrushFaceInfo {
    pub normal: [f32; 3],
    pub dist: f32,
    pub verts: Vec<[f32; 3]>,
    pub flags: i32,
    pub material: String,
}

#[derive(Debug, Clone)]
pub enum Target {
    All,
    Player(u32),
    Players(Vec<u32>),
    AllExcept(Vec<u32>),
}

#[derive(Debug, Clone)]
pub enum EngineCmd {
    Print { target: Target, kind: u8, text: String },
    Kick { index: u32, reason: String },
    SendLua { target: Target, code: String },
    Net { target: Target, data: Vec<u8>, bits: usize, unreliable: bool },
    ClientCommand { index: u32, command: String },
    UserMessage { target: Target, id: u8, data: Vec<u8>, bits: usize, reliable: bool },
    ServerCommand(String),
    FixAngle { index: u32, angles: [f32; 3] },
    Sound(SoundCmd),
    Effect(EffectCmd),
    Decal { name: String, origin: [f32; 3], start: [f32; 3], entity: i32, targets: Option<Vec<u32>> },
    SoundAdd(SoundDef),
    AnimEvent { index: u32, event: i32, data: i32 },
    TempEnt { class: String, props: Vec<(String, EVal)>, origin: Option<[f32; 3]>, targets: Option<Vec<u32>> },
    EntityMessage { index: u32, data: Vec<u8>, bits: usize },
}

#[derive(Debug, Clone, Default)]
pub struct SoundDef {
    pub name: String,
    pub channel: i32,
    pub volume: (f32, f32),
    pub pitch: (f32, f32),
    pub level: (f32, f32),
    pub waves: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SoundCmd {
    pub name: String,
    pub entity: i32,
    pub origin: Option<[f32; 3]>,
    pub level: f32,
    pub pitch: f32,
    pub volume: f32,
    pub channel: i32,
    pub flags: i32,
    pub dsp: i32,
    pub targets: Option<Vec<u32>>,
    pub patch: bool,
}

#[derive(Debug, Clone, Default)]
pub struct EffectCmd {
    pub name: String,
    pub origin: [f32; 3],
    pub start: [f32; 3],
    pub normal: [f32; 3],
    pub angles: [f32; 3],
    pub flags: i32,
    pub magnitude: f32,
    pub scale: f32,
    pub radius: f32,
    pub attachment: i32,
    pub entindex: i32,
    pub surface_prop: i32,
    pub material: i32,
    pub damage_type: i32,
    pub hitbox: i32,
    pub color: i32,
    pub allow_override: bool,
    pub targets: Option<Vec<u32>>,
}

pub trait Engine: Send {
    fn entities(&self) -> Vec<(u32, u32, String)>;
    fn entity(&self, index: u32) -> Option<(u32, String)>;
    fn serial(&self, index: u32) -> Option<u32> {
        self.entity(index).map(|(s, _)| s)
    }
    fn hot_table(&self) -> usize {
        0
    }
    fn pos_table(&self) -> usize {
        0
    }
    fn ang_table(&self) -> usize {
        0
    }
    fn phys_valid(&self, _idx: usize) -> bool {
        false
    }
    fn phys_state(&self, _idx: usize) -> i32 {
        -1
    }
    fn set_shared(&self, _index: u32, _key: &str, _v: EVal) -> Option<bool> {
        None
    }
    fn dyn_velocity(&self, _idx: usize) -> Option<[f32; 3]> {
        None
    }
    fn bone_xform(&self, _idx: usize, _bone: usize) -> Option<[f32; 6]> {
        None
    }
    fn phys_vel(&self, _idx: usize, _bone: usize) -> [f32; 3] {
        [0.0; 3]
    }
    fn hotf_table(&self) -> usize {
        0
    }
    fn serial_table(&self) -> usize {
        0
    }
    fn ents_gen(&self) -> u64 {
        0
    }
    fn ents_gen_ptr(&self) -> usize {
        0
    }
    fn get(&self, index: u32, key: &str) -> EVal;
    fn set(&mut self, index: u32, key: &str, v: EVal) -> bool;
    fn create(&mut self, class: &str, server_class: Option<&str>, script: Option<&str>, name_id: u16) -> Option<(u32, u32)>;
    fn remove(&mut self, index: u32);
    fn networked(&self, _index: u32) -> bool {
        true
    }
    fn players(&self) -> Vec<PlayerData>;
    fn player_indices(&self) -> Vec<u32> {
        self.players().iter().map(|p| p.index).collect()
    }
    fn player(&self, index: u32) -> Option<PlayerData>;
    fn with_player(&self, index: u32, f: &mut dyn FnMut(&PlayerData)) -> bool {
        match self.player(index) {
            Some(p) => {
                f(&p);
                true
            }
            None => false,
        }
    }
    fn client_convar(&self, index: u32, name: &str) -> Option<String>;
    fn precache_model(&mut self, path: &str) -> i32;
    fn precache_sound(&mut self, path: &str) -> i32;
    fn command(&mut self, cmd: EngineCmd);
    fn trace(&self, q: &TraceQuery) -> TraceHit {
        TraceHit { fraction: 1.0, endpos: q.end, entity: -1, ..Default::default() }
    }
    fn mirror_register(&self, _name: &str) -> i32 {
        -1
    }

    fn mirror_ptrs(&self) -> (usize, usize) {
        (0, 0)
    }

    fn push_net(&self, _target: Target, _data: Vec<u8>, _bits: usize, _unreliable: bool) -> bool {
        false
    }

    fn entity_ids(&self, out: &mut [u32]) -> usize {
        let mut n = 0;
        for (i, s, _) in self.entities() {
            if n * 2 + 1 >= out.len() {
                break;
            }
            out[n * 2] = i;
            out[n * 2 + 1] = s;
            n += 1;
        }
        n
    }

    fn point_contents(&self, p: [f32; 3]) -> i32 {
        let h = self.trace(&TraceQuery { collision_group: 0, start: p, end: p, mins: [0.0; 3], maxs: [0.0; 3], mask: -1, filter: Vec::new(), ignore_world: false, world_only: true });
        if h.startsolid { h.contents } else { 0 }
    }
    fn sound_props(&self, _: &str) -> Option<SoundDef> {
        None
    }
    fn sound_list(&self) -> Vec<String> {
        Vec::new()
    }
    fn constraint(&mut self, _cidx: u32, _kind: &str, _a: u32, _b: u32, _args: &[f32]) -> bool {
        false
    }
    fn precache_table(&mut self, _table: &str, _name: &str) -> i32 {
        -1
    }
    fn table_string(&self, _table: &str, _index: i32) -> Option<String> {
        None
    }
    fn pvs_test(&self, _a: [f32; 3], _b: [f32; 3], _pas: bool) -> bool {
        true
    }
    fn create_bot(&mut self, _name: &str) -> Option<u32> {
        None
    }
    fn brush_faces(&self, _index: u32) -> Vec<BrushFaceInfo> {
        Vec::new()
    }
    fn navmesh(&self) -> Option<std::sync::Arc<parking_lot::RwLock<nav::NavMesh>>> {
        None
    }
    fn ainet(&self) -> Option<std::sync::Arc<parking_lot::RwLock<ainet::Network>>> {
        None
    }
    fn ai_ent(&self, _index: u32) -> Option<AiEnt> {
        None
    }
    fn nav_command(&mut self, _cmd: &str, _args: &[f32]) -> Option<String> {
        None
    }
    fn nextbot_move(&mut self, _index: u32, _input: &[f64]) -> Vec<f64> {
        Vec::new()
    }
    fn anim_op(&mut self, _index: u32, _op: u32, _input: &[f64]) -> Vec<f64> {
        Vec::new()
    }
    fn origin(&self, _index: u32) -> Option<[f32; 3]> {
        None
    }
    fn find_ents(&self, _kind: u32, _args: &[f64]) -> Vec<u32> {
        Vec::new()
    }
    fn sound_resolve(&self, _name: &str, _level: f32, _pitch: f32, _volume: f32, _channel: i32) -> Option<(String, i32, f32, f32, f32)> {
        None
    }
}

pub struct NullEngine;

impl Engine for NullEngine {
    fn entities(&self) -> Vec<(u32, u32, String)> {
        Vec::new()
    }
    fn entity(&self, _: u32) -> Option<(u32, String)> {
        None
    }
    fn get(&self, _: u32, _: &str) -> EVal {
        EVal::Nil
    }
    fn set(&mut self, _: u32, _: &str, _: EVal) -> bool {
        false
    }
    fn create(&mut self, _: &str, _: Option<&str>, _: Option<&str>, _: u16) -> Option<(u32, u32)> {
        None
    }
    fn remove(&mut self, _: u32) {}
    fn players(&self) -> Vec<PlayerData> {
        Vec::new()
    }
    fn player(&self, _: u32) -> Option<PlayerData> {
        None
    }
    fn client_convar(&self, _: u32, _: &str) -> Option<String> {
        None
    }
    fn precache_model(&mut self, _: &str) -> i32 {
        0
    }
    fn precache_sound(&mut self, _: &str) -> i32 {
        0
    }
    fn command(&mut self, _: EngineCmd) {}
}

#[derive(Debug, Clone, Default)]
pub struct TraceQuery {
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
    pub mask: i32,
    pub filter: Vec<u32>,
    pub ignore_world: bool,
    pub world_only: bool,
    pub collision_group: i32,
}

#[derive(Debug, Clone, Default)]
pub struct TraceHit {
    pub fraction: f32,
    pub endpos: [f32; 3],
    pub normal: [f32; 3],
    pub entity: i32,
    pub startsolid: bool,
    pub allsolid: bool,
    pub contents: i32,
    pub surface_flags: i32,
    pub texture: std::sync::Arc<str>,
    pub hitgroup: i32,
    pub surface_props: i32,
    pub game_material: i32,
    pub physics_bone: i32,
    pub hitbox: i32,
    pub hitbox_tested: bool,
    pub fraction_left_solid: f32,
}
