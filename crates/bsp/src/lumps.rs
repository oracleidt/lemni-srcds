pub const LUMP_ENTITIES: usize = 0;
pub const LUMP_PLANES: usize = 1;
pub const LUMP_TEXDATA: usize = 2;
pub const LUMP_VERTEXES: usize = 3;
pub const LUMP_VISIBILITY: usize = 4;
pub const LUMP_NODES: usize = 5;
pub const LUMP_TEXINFO: usize = 6;
pub const LUMP_FACES: usize = 7;
pub const LUMP_LIGHTING: usize = 8;
pub const LUMP_OCCLUSION: usize = 9;
pub const LUMP_LEAFS: usize = 10;
pub const LUMP_FACEIDS: usize = 11;
pub const LUMP_EDGES: usize = 12;
pub const LUMP_SURFEDGES: usize = 13;
pub const LUMP_MODELS: usize = 14;
pub const LUMP_WORLDLIGHTS: usize = 15;
pub const LUMP_LEAFFACES: usize = 16;
pub const LUMP_LEAFBRUSHES: usize = 17;
pub const LUMP_BRUSHES: usize = 18;
pub const LUMP_BRUSHSIDES: usize = 19;
pub const LUMP_AREAS: usize = 20;
pub const LUMP_AREAPORTALS: usize = 21;
pub const LUMP_DISPINFO: usize = 26;
pub const LUMP_ORIGINALFACES: usize = 27;
pub const LUMP_PHYSDISP: usize = 28;
pub const LUMP_PHYSCOLLIDE: usize = 29;
pub const LUMP_VERTNORMALS: usize = 30;
pub const LUMP_VERTNORMALINDICES: usize = 31;
pub const LUMP_DISP_LIGHTMAP_ALPHAS: usize = 32;
pub const LUMP_DISP_VERTS: usize = 33;
pub const LUMP_DISP_LIGHTMAP_SAMPLE_POSITIONS: usize = 34;
pub const LUMP_GAME_LUMP: usize = 35;
pub const LUMP_LEAFWATERDATA: usize = 36;
pub const LUMP_PRIMITIVES: usize = 37;
pub const LUMP_PRIMVERTS: usize = 38;
pub const LUMP_PRIMINDICES: usize = 39;
pub const LUMP_PAKFILE: usize = 40;
pub const LUMP_CLIPPORTALVERTS: usize = 41;
pub const LUMP_CUBEMAPS: usize = 42;
pub const LUMP_TEXDATA_STRING_DATA: usize = 43;
pub const LUMP_TEXDATA_STRING_TABLE: usize = 44;
pub const LUMP_OVERLAYS: usize = 45;
pub const LUMP_LEAFMINDISTTOWATER: usize = 46;
pub const LUMP_FACE_MACRO_TEXTURE_INFO: usize = 47;
pub const LUMP_DISP_TRIS: usize = 48;
pub const LUMP_PHYSCOLLIDESURFACE: usize = 49;
pub const LUMP_WATEROVERLAYS: usize = 50;
pub const LUMP_LEAF_AMBIENT_INDEX_HDR: usize = 51;
pub const LUMP_LEAF_AMBIENT_INDEX: usize = 52;
pub const LUMP_LIGHTING_HDR: usize = 53;
pub const LUMP_WORLDLIGHTS_HDR: usize = 54;
pub const LUMP_LEAF_AMBIENT_LIGHTING_HDR: usize = 55;
pub const LUMP_LEAF_AMBIENT_LIGHTING: usize = 56;
pub const LUMP_XZIPPAKFILE: usize = 57;
pub const LUMP_FACES_HDR: usize = 58;
pub const LUMP_MAP_FLAGS: usize = 59;
pub const LUMP_OVERLAY_FADES: usize = 60;

pub const CONTENTS_EMPTY: i32 = 0;
pub const CONTENTS_SOLID: i32 = 0x1;
pub const CONTENTS_WINDOW: i32 = 0x2;
pub const CONTENTS_AUX: i32 = 0x4;
pub const CONTENTS_GRATE: i32 = 0x8;
pub const CONTENTS_SLIME: i32 = 0x10;
pub const CONTENTS_WATER: i32 = 0x20;
pub const CONTENTS_BLOCKLOS: i32 = 0x40;
pub const CONTENTS_OPAQUE: i32 = 0x80;
pub const CONTENTS_TESTFOGVOLUME: i32 = 0x100;
pub const CONTENTS_TEAM1: i32 = 0x800;
pub const CONTENTS_TEAM2: i32 = 0x1000;
pub const CONTENTS_IGNORE_NODRAW_OPAQUE: i32 = 0x2000;
pub const CONTENTS_MOVEABLE: i32 = 0x4000;
pub const CONTENTS_AREAPORTAL: i32 = 0x8000;
pub const CONTENTS_PLAYERCLIP: i32 = 0x10000;
pub const CONTENTS_MONSTERCLIP: i32 = 0x20000;
pub const CONTENTS_CURRENT_0: i32 = 0x40000;
pub const CONTENTS_ORIGIN: i32 = 0x1000000;
pub const CONTENTS_MONSTER: i32 = 0x2000000;
pub const CONTENTS_DEBRIS: i32 = 0x4000000;
pub const CONTENTS_DETAIL: i32 = 0x8000000;
pub const CONTENTS_TRANSLUCENT: i32 = 0x10000000;
pub const CONTENTS_LADDER: i32 = 0x20000000;
pub const CONTENTS_HITBOX: i32 = 0x40000000;

#[derive(Debug, Clone, Copy)]
pub struct Plane {
    pub normal: [f32; 3],
    pub dist: f32,
    pub kind: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct Brush {
    pub first_side: i32,
    pub num_sides: i32,
    pub contents: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct BrushSide {
    pub plane: u16,
    pub texinfo: i16,
    pub dispinfo: i16,
    pub bevel: bool,
    pub thin: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub plane: i32,
    pub children: [i32; 2],
    pub mins: [i16; 3],
    pub maxs: [i16; 3],
    pub first_face: u16,
    pub num_faces: u16,
    pub area: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct Leaf {
    pub contents: i32,
    pub cluster: i16,
    pub area: i16,
    pub flags: u8,
    pub mins: [i16; 3],
    pub maxs: [i16; 3],
    pub first_leaf_face: u16,
    pub num_leaf_faces: u16,
    pub first_leaf_brush: u16,
    pub num_leaf_brushes: u16,
    pub water_data_id: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct Model {
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
    pub origin: [f32; 3],
    pub head_node: i32,
    pub first_face: i32,
    pub num_faces: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct TexInfo {
    pub texture_vecs: [[f32; 4]; 2],
    pub lightmap_vecs: [[f32; 4]; 2],
    pub flags: i32,
    pub texdata: i32,
}
