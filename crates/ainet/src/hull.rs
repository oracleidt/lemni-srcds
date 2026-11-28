pub const NUM_HULLS: usize = 10;

pub const HULL_HUMAN: usize = 0;
pub const HULL_SMALL_CENTERED: usize = 1;
pub const HULL_WIDE_HUMAN: usize = 2;
pub const HULL_TINY: usize = 3;
pub const HULL_WIDE_SHORT: usize = 4;
pub const HULL_MEDIUM: usize = 5;
pub const HULL_TINY_CENTERED: usize = 6;
pub const HULL_LARGE: usize = 7;
pub const HULL_LARGE_CENTERED: usize = 8;
pub const HULL_MEDIUM_TALL: usize = 9;

pub struct HullDef {
    pub name: &'static str,
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
    pub small_mins: [f32; 3],
    pub small_maxs: [f32; 3],
}

pub const HULLS: [HullDef; NUM_HULLS] = [
    HullDef { name: "HUMAN_HULL", mins: [-13.0, -13.0, 0.0], maxs: [13.0, 13.0, 72.0], small_mins: [-8.0, -8.0, 0.0], small_maxs: [8.0, 8.0, 72.0] },
    HullDef { name: "SMALL_CENTERED_HULL", mins: [-20.0, -20.0, -20.0], maxs: [20.0, 20.0, 20.0], small_mins: [-12.0, -12.0, -12.0], small_maxs: [12.0, 12.0, 12.0] },
    HullDef { name: "WIDE_HUMAN_HULL", mins: [-15.0, -15.0, 0.0], maxs: [15.0, 15.0, 72.0], small_mins: [-10.0, -10.0, 0.0], small_maxs: [10.0, 10.0, 72.0] },
    HullDef { name: "TINY_HULL", mins: [-12.0, -12.0, 0.0], maxs: [12.0, 12.0, 24.0], small_mins: [-12.0, -12.0, 0.0], small_maxs: [12.0, 12.0, 24.0] },
    HullDef { name: "WIDE_SHORT_HULL", mins: [-35.0, -35.0, 0.0], maxs: [35.0, 35.0, 32.0], small_mins: [-20.0, -20.0, 0.0], small_maxs: [20.0, 20.0, 32.0] },
    HullDef { name: "MEDIUM_HULL", mins: [-16.0, -16.0, 0.0], maxs: [16.0, 16.0, 64.0], small_mins: [-8.0, -8.0, 0.0], small_maxs: [8.0, 8.0, 64.0] },
    HullDef { name: "TINY_CENTERED_HULL", mins: [-8.0, -8.0, -4.0], maxs: [8.0, 8.0, 4.0], small_mins: [-8.0, -8.0, -4.0], small_maxs: [8.0, 8.0, 4.0] },
    HullDef { name: "LARGE_HULL", mins: [-40.0, -40.0, 0.0], maxs: [40.0, 40.0, 100.0], small_mins: [-40.0, -40.0, 0.0], small_maxs: [40.0, 40.0, 100.0] },
    HullDef { name: "LARGE_CENTERED_HULL", mins: [-38.0, -38.0, -38.0], maxs: [38.0, 38.0, 38.0], small_mins: [-30.0, -30.0, -30.0], small_maxs: [30.0, 30.0, 30.0] },
    HullDef { name: "MEDIUM_TALL_HULL", mins: [-18.0, -18.0, 0.0], maxs: [18.0, 18.0, 100.0], small_mins: [-12.0, -12.0, 0.0], small_maxs: [12.0, 12.0, 100.0] },
];

pub fn hull_length(h: usize) -> f32 {
    HULLS[h].maxs[0] - HULLS[h].mins[0]
}

pub fn hull_width(h: usize) -> f32 {
    HULLS[h].maxs[1] - HULLS[h].mins[1]
}

pub fn hull_height(h: usize) -> f32 {
    HULLS[h].maxs[2] - HULLS[h].mins[2]
}

pub fn hull_bit(h: usize) -> u32 {
    1 << h
}

pub const CAP_MOVE_GROUND: u32 = 0x1;
pub const CAP_MOVE_JUMP: u32 = 0x2;
pub const CAP_MOVE_FLY: u32 = 0x4;
pub const CAP_MOVE_CLIMB: u32 = 0x8;
pub const CAP_MOVE_SWIM: u32 = 0x10;
pub const CAP_MOVE_CRAWL: u32 = 0x20;
pub const CAP_SKIP_NAV_GROUND_CHECK: u32 = 0x80;

pub const CONTENTS_SOLID: i32 = 0x1;
pub const CONTENTS_WINDOW: i32 = 0x2;
pub const CONTENTS_GRATE: i32 = 0x8;
pub const CONTENTS_MOVEABLE: i32 = 0x4000;
pub const CONTENTS_MONSTERCLIP: i32 = 0x20000;
pub const CONTENTS_MONSTER: i32 = 0x2000000;
pub const CONTENTS_BLOCKLOS: i32 = 0x40;
pub const MASK_NPCSOLID: i32 = CONTENTS_SOLID | CONTENTS_MOVEABLE | CONTENTS_MONSTERCLIP | CONTENTS_WINDOW | CONTENTS_MONSTER | CONTENTS_GRATE;
pub const MASK_NPCSOLID_BRUSHONLY: i32 = CONTENTS_SOLID | CONTENTS_MOVEABLE | CONTENTS_WINDOW | CONTENTS_MONSTERCLIP | CONTENTS_GRATE;
pub const MASK_NPCWORLDSTATIC: i32 = CONTENTS_SOLID | CONTENTS_WINDOW | CONTENTS_MONSTERCLIP | CONTENTS_GRATE;
pub const MASK_BLOCKLOS: i32 = CONTENTS_SOLID | CONTENTS_MOVEABLE | CONTENTS_BLOCKLOS;
pub const MASK_BLOCKLOS_AND_NPCS: i32 = MASK_BLOCKLOS | CONTENTS_MONSTER;
pub const MASK_OPAQUE: i32 = CONTENTS_SOLID | CONTENTS_MOVEABLE | 0x80;
pub const MASK_OPAQUE_AND_NPCS: i32 = MASK_OPAQUE | CONTENTS_MONSTER;
pub const MASK_SOLID_BRUSHONLY: i32 = CONTENTS_SOLID | CONTENTS_MOVEABLE | CONTENTS_WINDOW | CONTENTS_GRATE;
