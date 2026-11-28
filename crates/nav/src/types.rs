pub const NAV_MAGIC: u32 = 0xFEED_FACE;
pub const NAV_CURRENT_VERSION: u32 = 16;
pub const NAV_MIN_VERSION: u32 = 6;

pub const GRID_CELL_SIZE: f32 = 300.0;
pub const STEP_HEIGHT: f32 = 18.0;
pub const JUMP_HEIGHT: f32 = 41.8;
pub const DEATH_DROP: f32 = 200.0;
pub const HALF_HUMAN_WIDTH: f32 = 16.0;
pub const HALF_HUMAN_HEIGHT: f32 = 35.5;
pub const HUMAN_HEIGHT: f32 = 71.0;
pub const GENERATION_STEP_SIZE: f32 = 25.0;
pub const MAX_NAV_TEAMS: usize = 2;
pub const NUM_CORNERS: usize = 4;
pub const MAX_PATH_SEGMENTS: usize = 256;
pub const COPLANAR_SLOPE_LIMIT: f32 = 0.99;

pub const NAV_MESH_INVALID: u32 = 0;
pub const NAV_MESH_CROUCH: u32 = 0x0000_0001;
pub const NAV_MESH_JUMP: u32 = 0x0000_0002;
pub const NAV_MESH_PRECISE: u32 = 0x0000_0004;
pub const NAV_MESH_NO_JUMP: u32 = 0x0000_0008;
pub const NAV_MESH_STOP: u32 = 0x0000_0010;
pub const NAV_MESH_RUN: u32 = 0x0000_0020;
pub const NAV_MESH_WALK: u32 = 0x0000_0040;
pub const NAV_MESH_AVOID: u32 = 0x0000_0080;
pub const NAV_MESH_TRANSIENT: u32 = 0x0000_0100;
pub const NAV_MESH_DONT_HIDE: u32 = 0x0000_0200;
pub const NAV_MESH_STAND: u32 = 0x0000_0400;
pub const NAV_MESH_NO_HOSTAGES: u32 = 0x0000_0800;
pub const NAV_MESH_STAIRS: u32 = 0x0000_1000;
pub const NAV_MESH_NO_MERGE: u32 = 0x0000_2000;
pub const NAV_MESH_OBSTACLE_TOP: u32 = 0x0000_4000;
pub const NAV_MESH_CLIFF: u32 = 0x0000_8000;
pub const NAV_MESH_FIRST_CUSTOM: u32 = 0x0001_0000;
pub const NAV_MESH_LAST_CUSTOM: u32 = 0x0400_0000;
pub const NAV_MESH_FUNC_COST: u32 = 0x2000_0000;
pub const NAV_MESH_HAS_ELEVATOR: u32 = 0x4000_0000;
pub const NAV_MESH_NAV_BLOCKER: u32 = 0x8000_0000;

pub const ATTRIBUTE_NAMES: [(u32, &str); 21] = [
    (NAV_MESH_CROUCH, "CROUCH"),
    (NAV_MESH_JUMP, "JUMP"),
    (NAV_MESH_PRECISE, "PRECISE"),
    (NAV_MESH_NO_JUMP, "NO_JUMP"),
    (NAV_MESH_STOP, "STOP"),
    (NAV_MESH_RUN, "RUN"),
    (NAV_MESH_WALK, "WALK"),
    (NAV_MESH_AVOID, "AVOID"),
    (NAV_MESH_TRANSIENT, "TRANSIENT"),
    (NAV_MESH_DONT_HIDE, "DONT_HIDE"),
    (NAV_MESH_STAND, "STAND"),
    (NAV_MESH_NO_HOSTAGES, "NO_HOSTAGES"),
    (NAV_MESH_STAIRS, "STAIRS"),
    (NAV_MESH_NO_MERGE, "NO_MERGE"),
    (NAV_MESH_OBSTACLE_TOP, "OBSTACLE_TOP"),
    (NAV_MESH_CLIFF, "CLIFF"),
    (NAV_MESH_FIRST_CUSTOM, "FIRST_CUSTOM"),
    (NAV_MESH_LAST_CUSTOM, "LAST_CUSTOM"),
    (NAV_MESH_FUNC_COST, "FUNC_COST"),
    (NAV_MESH_HAS_ELEVATOR, "HAS_ELEVATOR"),
    (NAV_MESH_NAV_BLOCKER, "NAV_BLOCKER"),
];

pub const HIDING_SPOT_IN_COVER: u8 = 0x01;
pub const HIDING_SPOT_GOOD_SNIPER_SPOT: u8 = 0x02;
pub const HIDING_SPOT_IDEAL_SNIPER_SPOT: u8 = 0x04;
pub const HIDING_SPOT_EXPOSED: u8 = 0x08;

pub const VIS_NOT_VISIBLE: u8 = 0x00;
pub const VIS_POTENTIALLY_VISIBLE: u8 = 0x01;
pub const VIS_PARTIALLY_VISIBLE: u8 = 0x02;
pub const VIS_COMPLETELY_VISIBLE: u8 = 0x04;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum NavDir {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl NavDir {
    pub const ALL: [NavDir; 4] = [NavDir::North, NavDir::East, NavDir::South, NavDir::West];

    #[inline]
    pub fn from_index(i: usize) -> Option<NavDir> {
        NavDir::ALL.get(i).copied()
    }

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub fn opposite(self) -> NavDir {
        match self {
            NavDir::North => NavDir::South,
            NavDir::East => NavDir::West,
            NavDir::South => NavDir::North,
            NavDir::West => NavDir::East,
        }
    }

    #[inline]
    pub fn vector_2d(self) -> (f32, f32) {
        match self {
            NavDir::North => (0.0, -1.0),
            NavDir::East => (1.0, 0.0),
            NavDir::South => (0.0, 1.0),
            NavDir::West => (-1.0, 0.0),
        }
    }

    #[inline]
    pub fn traverse(self) -> Traverse {
        Traverse::from_u8(self as u8)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Traverse {
    GoNorth = 0,
    GoEast = 1,
    GoSouth = 2,
    GoWest = 3,
    GoLadderUp = 4,
    GoLadderDown = 5,
    GoJump = 6,
    GoElevatorUp = 7,
    GoElevatorDown = 8,
    NumTraverseTypes = 9,
}

impl Traverse {
    #[inline]
    pub fn from_u8(v: u8) -> Traverse {
        match v {
            0 => Traverse::GoNorth,
            1 => Traverse::GoEast,
            2 => Traverse::GoSouth,
            3 => Traverse::GoWest,
            4 => Traverse::GoLadderUp,
            5 => Traverse::GoLadderDown,
            6 => Traverse::GoJump,
            7 => Traverse::GoElevatorUp,
            8 => Traverse::GoElevatorDown,
            _ => Traverse::NumTraverseTypes,
        }
    }

    #[inline]
    pub fn dir(self) -> Option<NavDir> {
        NavDir::from_index(self as usize)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SegmentType {
    OnGround = 0,
    DropDown = 1,
    ClimbUp = 2,
    JumpOverGap = 3,
    LadderUp = 4,
    LadderDown = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LadderDir {
    Up = 0,
    Down = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Corner {
    NorthWest = 0,
    NorthEast = 1,
    SouthEast = 2,
    SouthWest = 3,
}

impl Corner {
    pub const ALL: [Corner; 4] = [Corner::NorthWest, Corner::NorthEast, Corner::SouthEast, Corner::SouthWest];

    pub fn from_index(i: usize) -> Option<Corner> {
        Corner::ALL.get(i).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LadderConnection {
    TopForward,
    TopLeft,
    TopRight,
    TopBehind,
    Bottom,
}
