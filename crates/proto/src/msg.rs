use bitbuf::{BitReader, BitWriter};

pub const NETMSG_TYPE_BITS: u32 = 6;
pub const EDICT_BITS: u32 = 13;
pub const SERVER_CLASS_BITS: u32 = 9;
pub const DECAL_INDEX_BITS: u32 = 9;
pub const MODEL_INDEX_BITS: u32 = 14;
pub const SOUND_INDEX_BITS: u32 = 14;
pub const EVENT_ID_BITS: u32 = 9;
pub const STRINGTABLE_ID_BITS: u32 = 5;
pub const NEW_COMMAND_BITS: u32 = 4;
pub const BACKUP_COMMAND_BITS: u32 = 3;
pub const PACKET_ENTITIES_LENGTH_BITS: u32 = 24;
pub const UPDATE_STRINGTABLE_LENGTH_BITS: u32 = 20;
pub const GAME_EVENT_LIST_LENGTH_BITS: u32 = 20;
pub const USER_MESSAGE_LENGTH_BITS: u32 = 11;
pub const ENTITY_MESSAGE_LENGTH_BITS: u32 = 11;
pub const GAME_EVENT_LENGTH_BITS: u32 = 11;
pub const GMOD_LENGTH_BITS: u32 = 20;

pub mod id {
    pub const NOP: u32 = 0;
    pub const DISCONNECT: u32 = 1;
    pub const FILE: u32 = 2;
    pub const TICK: u32 = 3;
    pub const STRING_CMD: u32 = 4;
    pub const SET_CONVAR: u32 = 5;
    pub const SIGNON_STATE: u32 = 6;
    pub const SVC_PRINT: u32 = 7;
    pub const SVC_SERVER_INFO: u32 = 8;
    pub const SVC_SEND_TABLE: u32 = 9;
    pub const SVC_CLASS_INFO: u32 = 10;
    pub const SVC_SET_PAUSE: u32 = 11;
    pub const SVC_CREATE_STRING_TABLE: u32 = 12;
    pub const SVC_UPDATE_STRING_TABLE: u32 = 13;
    pub const SVC_VOICE_INIT: u32 = 14;
    pub const SVC_VOICE_DATA: u32 = 15;
    pub const SVC_SOUNDS: u32 = 17;
    pub const SVC_SET_VIEW: u32 = 18;
    pub const SVC_FIX_ANGLE: u32 = 19;
    pub const SVC_CROSSHAIR_ANGLE: u32 = 20;
    pub const SVC_BSP_DECAL: u32 = 21;
    pub const SVC_USER_MESSAGE: u32 = 23;
    pub const SVC_ENTITY_MESSAGE: u32 = 24;
    pub const SVC_GAME_EVENT: u32 = 25;
    pub const SVC_PACKET_ENTITIES: u32 = 26;
    pub const SVC_TEMP_ENTITIES: u32 = 27;
    pub const SVC_PREFETCH: u32 = 28;
    pub const SVC_GAME_EVENT_LIST: u32 = 30;
    pub const SVC_GET_CVAR_VALUE: u32 = 31;
    pub const SVC_CMD_KEY_VALUES: u32 = 32;
    pub const SVC_GMOD_SERVER_TO_CLIENT: u32 = 33;
    pub const CLC_CLIENT_INFO: u32 = 8;
    pub const CLC_MOVE: u32 = 9;
    pub const CLC_VOICE_DATA: u32 = 10;
    pub const CLC_BASELINE_ACK: u32 = 11;
    pub const CLC_LISTEN_EVENTS: u32 = 12;
    pub const CLC_RESPOND_CVAR_VALUE: u32 = 13;
    pub const CLC_FILE_CRC_CHECK: u32 = 14;
    pub const CLC_CMD_KEY_VALUES: u32 = 16;
    pub const CLC_FILE_MD5_CHECK: u32 = 17;
    pub const CLC_GMOD_CLIENT_TO_SERVER: u32 = 18;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    ServerToClient,
    ClientToServer,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Bits {
    pub data: Vec<u8>,
    pub bits: usize,
}

impl std::fmt::Debug for Bits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bits({})", self.bits)
    }
}

impl Bits {
    pub fn read(r: &mut BitReader, nbits: usize) -> bitbuf::Result<Self> {
        Ok(Self { data: r.read_bits_vec(nbits)?, bits: nbits })
    }
    pub fn from_writer(w: &BitWriter) -> Self {
        Self { data: w.as_bytes().to_vec(), bits: w.bits_written() }
    }
    pub fn from_bytes(b: Vec<u8>) -> Self {
        let bits = b.len() * 8;
        Self { data: b, bits }
    }
    pub fn reader(&self) -> BitReader<'_> {
        BitReader::with_bits(&self.data, self.bits)
    }
    pub fn write(&self, w: &mut BitWriter) {
        w.write_bits_from(&self.data, self.bits);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServerInfo {
    pub protocol: i16,
    pub server_count: i32,
    pub is_hltv: bool,
    pub is_dedicated: bool,
    pub client_crc: u32,
    pub max_classes: u16,
    pub map_md5: [u8; 16],
    pub player_slot: u8,
    pub max_clients: u8,
    pub tick_interval: f32,
    pub os: u8,
    pub game_dir: String,
    pub map_name: String,
    pub sky_name: String,
    pub host_name: String,
    pub loading_url: String,
    pub gamemode: String,
    pub max_players_visible: i16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateStringTable {
    pub filenames: bool,
    pub name: String,
    pub max_entries_log2: u32,
    pub num_entries: u32,
    pub userdata_fixed: Option<(u32, u32)>,
    pub compressed: bool,
    pub data: Bits,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClientInfo {
    pub server_count: i32,
    pub send_table_crc: u32,
    pub is_hltv: bool,
    pub friends_id: u32,
    pub friends_name: String,
    pub custom_files: [Option<u32>; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Nop,
    Disconnect(String),
    File { transfer_id: u32, request: Option<(bool, u32)> },
    Tick { tick: i32, frametime: u16, frametime_stddev: u16 },
    StringCmd(String),
    SetConVar(Vec<(String, String)>),
    SignonState { state: u8, spawn_count: i32 },
    Print(String),
    ServerInfo(Box<ServerInfo>),
    SendTable { needs_decoder: bool, data: Bits },
    ClassInfo { count: i16, create_on_client: bool, classes: Vec<(u32, String, String)> },
    SetPause(bool),
    CreateStringTable(Box<CreateStringTable>),
    UpdateStringTable { table_id: u32, changed: u32, data: Bits },
    VoiceInit { codec: String, quality: u8 },
    VoiceData { client: u8, proximity: u8, data: Bits },
    Sounds { reliable: bool, num_sounds: u8, data: Bits },
    SetView(u32),
    FixAngle { relative: bool, angles: [f32; 3] },
    CrosshairAngle([f32; 3]),
    BspDecal { pos: [f32; 3], decal: u32, entity: Option<(u32, u32)>, low_priority: bool },
    UserMessage { msg_type: u8, data: Bits },
    EntityMessage { entity: u32, class_id: u32, data: Bits },
    GameEvent(Bits),
    PacketEntities { max_entries: u32, delta_from: Option<i32>, baseline: bool, updated: u32, update_baseline: bool, data: Bits },
    TempEntities { num: u8, data: Bits },
    Prefetch(u32),
    GameEventList { count: u32, data: Bits },
    GetCvarValue { cookie: i32, name: String },
    CmdKeyValues(Vec<u8>),
    GModServerToClient(Bits),
    ClientInfo(Box<ClientInfo>),
    Move { new_commands: u32, backup_commands: u32, data: Bits },
    ClcVoiceData(Bits),
    BaselineAck { tick: i32, nr: bool },
    ListenEvents([u32; 16]),
    RespondCvarValue { cookie: i32, status: i32, name: String, value: String },
    FileCrcCheck(Bits),
    FileMd5Check(Bits),
    ClcCmdKeyValues(Vec<u8>),
    GModClientToServer(Bits),
}

fn log2(v: u32) -> u32 {
    if v <= 1 {
        0
    } else {
        31 - v.leading_zeros()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MsgError {
    #[error("bits: {0}")]
    Bits(#[from] bitbuf::BitError),
    #[error("unknown message id {0}")]
    Unknown(u32),
    #[error("invalid message: {0}")]
    Invalid(&'static str),
}

pub fn decode(r: &mut BitReader, dir: Dir) -> Result<Msg, MsgError> {
    let t = r.read_ubits(NETMSG_TYPE_BITS)?;
    decode_body(t, r, dir)
}

pub fn decode_body(t: u32, r: &mut BitReader, dir: Dir) -> Result<Msg, MsgError> {
    use id::*;
    Ok(match t {
        NOP => Msg::Nop,
        DISCONNECT => Msg::Disconnect(r.read_cstr(1024)?),
        FILE => {
            let transfer_id = r.read_u32()?;
            let request = if r.read_bit()? { Some((r.read_bit()?, r.read_u32()?)) } else { None };
            Msg::File { transfer_id, request }
        }
        TICK => Msg::Tick { tick: r.read_i32()?, frametime: r.read_u16()?, frametime_stddev: r.read_u16()? },
        STRING_CMD => Msg::StringCmd(r.read_cstr(1024)?),
        SET_CONVAR => {
            let n = r.read_u8()?;
            let mut v = Vec::with_capacity(n as usize);
            for _ in 0..n {
                v.push((r.read_cstr(260)?, r.read_cstr(260)?));
            }
            Msg::SetConVar(v)
        }
        SIGNON_STATE => Msg::SignonState { state: r.read_u8()?, spawn_count: r.read_i32()? },
        _ => match dir {
            Dir::ServerToClient => decode_svc(t, r)?,
            Dir::ClientToServer => decode_clc(t, r)?,
        },
    })
}

fn decode_svc(t: u32, r: &mut BitReader) -> Result<Msg, MsgError> {
    use id::*;
    Ok(match t {
        SVC_PRINT => Msg::Print(r.read_cstr(2048)?),
        SVC_SERVER_INFO => {
            let protocol = r.read_i16()?;
            let server_count = r.read_i32()?;
            let is_hltv = r.read_bit()?;
            let is_dedicated = r.read_bit()?;
            let client_crc = r.read_u32()?;
            let max_classes = r.read_u16()?;
            let mut map_md5 = [0u8; 16];
            if protocol > 17 {
                r.read_bytes_into(&mut map_md5)?;
            } else {
                map_md5[..4].copy_from_slice(&r.read_u32()?.to_le_bytes());
            }
            Msg::ServerInfo(Box::new(ServerInfo {
                protocol,
                server_count,
                is_hltv,
                is_dedicated,
                client_crc,
                max_classes,
                map_md5,
                player_slot: r.read_u8()?,
                max_clients: r.read_u8()?,
                tick_interval: r.read_f32()?,
                os: r.read_u8()?,
                game_dir: r.read_cstr(260)?,
                map_name: r.read_cstr(260)?,
                sky_name: r.read_cstr(260)?,
                host_name: r.read_cstr(260)?,
                loading_url: r.read_cstr(260)?,
                gamemode: r.read_cstr(260)?,
                max_players_visible: r.read_i16()?,
            }))
        }
        SVC_SEND_TABLE => {
            let needs_decoder = r.read_bit()?;
            let n = r.read_u16()? as usize;
            Msg::SendTable { needs_decoder, data: Bits::read(r, n)? }
        }
        SVC_CLASS_INFO => {
            let count = r.read_i16()?;
            let create_on_client = r.read_bit()?;
            let mut classes = Vec::new();
            if !create_on_client {
                let bits = log2(count.max(1) as u32) + 1;
                for _ in 0..count.max(0) {
                    classes.push((r.read_ubits(bits)?, r.read_cstr(256)?, r.read_cstr(256)?));
                }
            }
            Msg::ClassInfo { count, create_on_client, classes }
        }
        SVC_SET_PAUSE => Msg::SetPause(r.read_bit()?),
        SVC_CREATE_STRING_TABLE => {
            let mut peek = r.clone();
            let filenames = peek.read_u8()? == b':';
            if filenames {
                r.read_u8()?;
            }
            let name = r.read_cstr(256)?;
            let max_entries_log2 = r.read_ubits(5)?;
            let num_entries = r.read_ubits(max_entries_log2 + 1)?;
            let nbits = r.read_varint32()? as usize;
            let userdata_fixed = if r.read_bit()? { Some((r.read_ubits(12)?, r.read_ubits(4)?)) } else { None };
            let compressed = r.read_bit()?;
            let data = Bits::read(r, nbits)?;
            Msg::CreateStringTable(Box::new(CreateStringTable { filenames, name, max_entries_log2, num_entries, userdata_fixed, compressed, data }))
        }
        SVC_UPDATE_STRING_TABLE => {
            let table_id = r.read_ubits(STRINGTABLE_ID_BITS)?;
            let changed = if r.read_bit()? { r.read_u16()? as u32 } else { 1 };
            let n = r.read_ubits(UPDATE_STRINGTABLE_LENGTH_BITS)? as usize;
            Msg::UpdateStringTable { table_id, changed, data: Bits::read(r, n)? }
        }
        SVC_VOICE_INIT => Msg::VoiceInit { codec: r.read_cstr(260)?, quality: r.read_u8()? },
        SVC_VOICE_DATA => {
            let client = r.read_u8()?;
            let proximity = r.read_u8()?;
            let n = r.read_u16()? as usize;
            Msg::VoiceData { client, proximity, data: Bits::read(r, n)? }
        }
        SVC_SOUNDS => {
            let reliable = r.read_bit()?;
            let (num_sounds, n) = if reliable { (1, r.read_u8()? as usize) } else { (r.read_u8()?, r.read_u16()? as usize) };
            Msg::Sounds { reliable, num_sounds, data: Bits::read(r, n)? }
        }
        SVC_SET_VIEW => Msg::SetView(r.read_ubits(EDICT_BITS)?),
        SVC_FIX_ANGLE => Msg::FixAngle { relative: r.read_bit()?, angles: [r.read_bit_angle(16)?, r.read_bit_angle(16)?, r.read_bit_angle(16)?] },
        SVC_CROSSHAIR_ANGLE => Msg::CrosshairAngle([r.read_bit_angle(16)?, r.read_bit_angle(16)?, r.read_bit_angle(16)?]),
        SVC_BSP_DECAL => {
            let pos = r.read_bit_vec3_coord()?;
            let decal = r.read_ubits(DECAL_INDEX_BITS)?;
            let entity = if r.read_bit()? { Some((r.read_ubits(EDICT_BITS)?, r.read_ubits(MODEL_INDEX_BITS)?)) } else { None };
            Msg::BspDecal { pos, decal, entity, low_priority: r.read_bit()? }
        }
        SVC_USER_MESSAGE => {
            let msg_type = r.read_u8()?;
            let n = r.read_ubits(USER_MESSAGE_LENGTH_BITS)? as usize;
            Msg::UserMessage { msg_type, data: Bits::read(r, n)? }
        }
        SVC_ENTITY_MESSAGE => {
            let entity = r.read_ubits(EDICT_BITS)?;
            let class_id = r.read_ubits(SERVER_CLASS_BITS)?;
            let n = r.read_ubits(ENTITY_MESSAGE_LENGTH_BITS)? as usize;
            Msg::EntityMessage { entity, class_id, data: Bits::read(r, n)? }
        }
        SVC_GAME_EVENT => {
            let n = r.read_ubits(GAME_EVENT_LENGTH_BITS)? as usize;
            Msg::GameEvent(Bits::read(r, n)?)
        }
        SVC_PACKET_ENTITIES => {
            let max_entries = r.read_ubits(EDICT_BITS)?;
            let delta_from = if r.read_bit()? { Some(r.read_i32()?) } else { None };
            let baseline = r.read_bit()?;
            let updated = r.read_ubits(EDICT_BITS)?;
            let n = r.read_ubits(PACKET_ENTITIES_LENGTH_BITS)? as usize;
            let update_baseline = r.read_bit()?;
            Msg::PacketEntities { max_entries, delta_from, baseline, updated, update_baseline, data: Bits::read(r, n)? }
        }
        SVC_TEMP_ENTITIES => {
            let num = r.read_u8()?;
            let n = r.read_varint32()? as usize;
            Msg::TempEntities { num, data: Bits::read(r, n)? }
        }
        SVC_PREFETCH => Msg::Prefetch(r.read_ubits(SOUND_INDEX_BITS)?),
        SVC_GAME_EVENT_LIST => {
            let count = r.read_ubits(EVENT_ID_BITS)?;
            let n = r.read_ubits(GAME_EVENT_LIST_LENGTH_BITS)? as usize;
            Msg::GameEventList { count, data: Bits::read(r, n)? }
        }
        SVC_GET_CVAR_VALUE => Msg::GetCvarValue { cookie: r.read_i32()?, name: r.read_cstr(256)? },
        SVC_CMD_KEY_VALUES => {
            let n = r.read_u32()? as usize;
            if n * 8 > r.remaining() {
                return Err(MsgError::Invalid("keyvalues length"));
            }
            Msg::CmdKeyValues(r.read_bytes(n)?)
        }
        SVC_GMOD_SERVER_TO_CLIENT => {
            let n = r.read_ubits(GMOD_LENGTH_BITS)? as usize;
            Msg::GModServerToClient(Bits::read(r, n)?)
        }
        other => return Err(MsgError::Unknown(other)),
    })
}

fn decode_clc(t: u32, r: &mut BitReader) -> Result<Msg, MsgError> {
    use id::*;
    Ok(match t {
        CLC_CLIENT_INFO => {
            let server_count = r.read_i32()?;
            let send_table_crc = r.read_u32()?;
            let is_hltv = r.read_bit()?;
            let friends_id = r.read_u32()?;
            let friends_name = r.read_cstr(128)?;
            let mut custom_files = [None; 4];
            for c in custom_files.iter_mut() {
                if r.read_bit()? {
                    *c = Some(r.read_u32()?);
                }
            }
            Msg::ClientInfo(Box::new(ClientInfo { server_count, send_table_crc, is_hltv, friends_id, friends_name, custom_files }))
        }
        CLC_MOVE => {
            let new_commands = r.read_ubits(NEW_COMMAND_BITS)?;
            let backup_commands = r.read_ubits(BACKUP_COMMAND_BITS)?;
            let n = r.read_u16()? as usize;
            Msg::Move { new_commands, backup_commands, data: Bits::read(r, n)? }
        }
        CLC_VOICE_DATA => {
            let n = r.read_u16()? as usize;
            Msg::ClcVoiceData(Bits::read(r, n)?)
        }
        CLC_BASELINE_ACK => Msg::BaselineAck { tick: r.read_i32()?, nr: r.read_bit()? },
        CLC_LISTEN_EVENTS => {
            let mut m = [0u32; 16];
            for v in m.iter_mut() {
                *v = r.read_u32()?;
            }
            Msg::ListenEvents(m)
        }
        CLC_RESPOND_CVAR_VALUE => Msg::RespondCvarValue { cookie: r.read_i32()?, status: r.read_sbits(4)?, name: r.read_cstr(256)?, value: r.read_cstr(256)? },
        CLC_FILE_CRC_CHECK => {
            let start = r.pos();
            r.read_bit()?;
            let code = r.read_ubits(2)?;
            if code == 0 {
                r.read_cstr(260)?;
            }
            r.read_ubits(3)?;
            let mut peek = r.clone();
            if peek.read_u8()? == 1 {
                r.read_u8()?;
            }
            r.read_cstr(260)?;
            r.skip(16 * 8 + 6 * 32)?;
            let end = r.pos();
            let mut rr = r.clone();
            rr.seek(start)?;
            Msg::FileCrcCheck(Bits::read(&mut rr, end - start)?)
        }
        CLC_FILE_MD5_CHECK => {
            let start = r.pos();
            r.read_bit()?;
            let code = r.read_ubits(2)?;
            if code == 0 {
                r.read_cstr(260)?;
            }
            r.read_ubits(3)?;
            r.read_cstr(260)?;
            r.skip(16 * 8)?;
            let end = r.pos();
            let mut rr = r.clone();
            rr.seek(start)?;
            Msg::FileMd5Check(Bits::read(&mut rr, end - start)?)
        }
        CLC_CMD_KEY_VALUES => {
            let n = r.read_u32()? as usize;
            if n * 8 > r.remaining() {
                return Err(MsgError::Invalid("keyvalues length"));
            }
            Msg::ClcCmdKeyValues(r.read_bytes(n)?)
        }
        CLC_GMOD_CLIENT_TO_SERVER => {
            let n = r.read_ubits(GMOD_LENGTH_BITS)? as usize;
            Msg::GModClientToServer(Bits::read(r, n)?)
        }
        other => return Err(MsgError::Unknown(other)),
    })
}

pub fn encode(m: &Msg, w: &mut BitWriter) {
    use id::*;
    let ty = |w: &mut BitWriter, t: u32| w.write_ubits(t, NETMSG_TYPE_BITS);
    match m {
        Msg::Nop => ty(w, NOP),
        Msg::Disconnect(s) => {
            ty(w, DISCONNECT);
            w.write_cstr(s);
        }
        Msg::File { transfer_id, request } => {
            ty(w, FILE);
            w.write_u32(*transfer_id);
            match request {
                Some((b, crc)) => {
                    w.write_bit(true);
                    w.write_bit(*b);
                    w.write_u32(*crc);
                }
                None => w.write_bit(false),
            }
        }
        Msg::Tick { tick, frametime, frametime_stddev } => {
            ty(w, TICK);
            w.write_i32(*tick);
            w.write_u16(*frametime);
            w.write_u16(*frametime_stddev);
        }
        Msg::StringCmd(s) => {
            ty(w, STRING_CMD);
            w.write_cstr(s);
        }
        Msg::SetConVar(v) => {
            ty(w, SET_CONVAR);
            let n = v.len().min(255);
            w.write_u8(n as u8);
            for (k, val) in v.iter().take(n) {
                w.write_cstr(k);
                w.write_cstr(val);
            }
        }
        Msg::SignonState { state, spawn_count } => {
            ty(w, SIGNON_STATE);
            w.write_u8(*state);
            w.write_i32(*spawn_count);
        }
        Msg::Print(s) => {
            ty(w, SVC_PRINT);
            w.write_cstr(s);
        }
        Msg::ServerInfo(si) => {
            ty(w, SVC_SERVER_INFO);
            w.write_i16(si.protocol);
            w.write_i32(si.server_count);
            w.write_bit(si.is_hltv);
            w.write_bit(si.is_dedicated);
            w.write_u32(si.client_crc);
            w.write_u16(si.max_classes);
            if si.protocol > 17 {
                w.write_bytes(&si.map_md5);
            } else {
                w.write_bytes(&si.map_md5[..4]);
            }
            w.write_u8(si.player_slot);
            w.write_u8(si.max_clients);
            w.write_f32(si.tick_interval);
            w.write_u8(si.os);
            w.write_cstr(&si.game_dir);
            w.write_cstr(&si.map_name);
            w.write_cstr(&si.sky_name);
            w.write_cstr(&si.host_name);
            w.write_cstr(&si.loading_url);
            w.write_cstr(&si.gamemode);
            w.write_i16(si.max_players_visible);
        }
        Msg::SendTable { needs_decoder, data } => {
            ty(w, SVC_SEND_TABLE);
            w.write_bit(*needs_decoder);
            w.write_u16(data.bits as u16);
            data.write(w);
        }
        Msg::ClassInfo { count, create_on_client, classes } => {
            ty(w, SVC_CLASS_INFO);
            w.write_i16(*count);
            w.write_bit(*create_on_client);
            if !create_on_client {
                let bits = log2((*count).max(1) as u32) + 1;
                for (id, name, dt) in classes {
                    w.write_ubits(*id, bits);
                    w.write_cstr(name);
                    w.write_cstr(dt);
                }
            }
        }
        Msg::SetPause(p) => {
            ty(w, SVC_SET_PAUSE);
            w.write_bit(*p);
        }
        Msg::CreateStringTable(c) => {
            ty(w, SVC_CREATE_STRING_TABLE);
            if c.filenames {
                w.write_u8(b':');
            }
            w.write_cstr(&c.name);
            w.write_ubits(c.max_entries_log2, 5);
            w.write_ubits(c.num_entries, c.max_entries_log2 + 1);
            w.write_varint32(c.data.bits as u32);
            match c.userdata_fixed {
                Some((size, bits)) => {
                    w.write_bit(true);
                    w.write_ubits(size, 12);
                    w.write_ubits(bits, 4);
                }
                None => w.write_bit(false),
            }
            w.write_bit(c.compressed);
            c.data.write(w);
        }
        Msg::UpdateStringTable { table_id, changed, data } => {
            ty(w, SVC_UPDATE_STRING_TABLE);
            w.write_ubits(*table_id, STRINGTABLE_ID_BITS);
            if *changed != 1 {
                w.write_bit(true);
                w.write_u16(*changed as u16);
            } else {
                w.write_bit(false);
            }
            w.write_ubits(data.bits as u32, UPDATE_STRINGTABLE_LENGTH_BITS);
            data.write(w);
        }
        Msg::VoiceInit { codec, quality } => {
            ty(w, SVC_VOICE_INIT);
            w.write_cstr(codec);
            w.write_u8(*quality);
        }
        Msg::VoiceData { client, proximity, data } => {
            ty(w, SVC_VOICE_DATA);
            w.write_u8(*client);
            w.write_u8(*proximity);
            w.write_u16(data.bits as u16);
            data.write(w);
        }
        Msg::Sounds { reliable, num_sounds, data } => {
            ty(w, SVC_SOUNDS);
            w.write_bit(*reliable);
            if *reliable {
                w.write_u8(data.bits as u8);
            } else {
                w.write_u8(*num_sounds);
                w.write_u16(data.bits as u16);
            }
            data.write(w);
        }
        Msg::SetView(e) => {
            ty(w, SVC_SET_VIEW);
            w.write_ubits(*e, EDICT_BITS);
        }
        Msg::FixAngle { relative, angles } => {
            ty(w, SVC_FIX_ANGLE);
            w.write_bit(*relative);
            for a in angles {
                w.write_bit_angle(*a, 16);
            }
        }
        Msg::CrosshairAngle(angles) => {
            ty(w, SVC_CROSSHAIR_ANGLE);
            for a in angles {
                w.write_bit_angle(*a, 16);
            }
        }
        Msg::BspDecal { pos, decal, entity, low_priority } => {
            ty(w, SVC_BSP_DECAL);
            w.write_bit_vec3_coord(*pos);
            w.write_ubits(*decal, DECAL_INDEX_BITS);
            match entity {
                Some((e, m)) => {
                    w.write_bit(true);
                    w.write_ubits(*e, EDICT_BITS);
                    w.write_ubits(*m, MODEL_INDEX_BITS);
                }
                None => w.write_bit(false),
            }
            w.write_bit(*low_priority);
        }
        Msg::UserMessage { msg_type, data } => {
            ty(w, SVC_USER_MESSAGE);
            w.write_u8(*msg_type);
            w.write_ubits(data.bits as u32, USER_MESSAGE_LENGTH_BITS);
            data.write(w);
        }
        Msg::EntityMessage { entity, class_id, data } => {
            ty(w, SVC_ENTITY_MESSAGE);
            w.write_ubits(*entity, EDICT_BITS);
            w.write_ubits(*class_id, SERVER_CLASS_BITS);
            w.write_ubits(data.bits as u32, ENTITY_MESSAGE_LENGTH_BITS);
            data.write(w);
        }
        Msg::GameEvent(data) => {
            ty(w, SVC_GAME_EVENT);
            w.write_ubits(data.bits as u32, GAME_EVENT_LENGTH_BITS);
            data.write(w);
        }
        Msg::PacketEntities { max_entries, delta_from, baseline, updated, update_baseline, data } => {
            ty(w, SVC_PACKET_ENTITIES);
            w.write_ubits(*max_entries, EDICT_BITS);
            match delta_from {
                Some(d) => {
                    w.write_bit(true);
                    w.write_i32(*d);
                }
                None => w.write_bit(false),
            }
            w.write_bit(*baseline);
            w.write_ubits(*updated, EDICT_BITS);
            w.write_ubits(data.bits as u32, PACKET_ENTITIES_LENGTH_BITS);
            w.write_bit(*update_baseline);
            data.write(w);
        }
        Msg::TempEntities { num, data } => {
            ty(w, SVC_TEMP_ENTITIES);
            w.write_u8(*num);
            w.write_varint32(data.bits as u32);
            data.write(w);
        }
        Msg::Prefetch(i) => {
            ty(w, SVC_PREFETCH);
            w.write_ubits(*i, SOUND_INDEX_BITS);
        }
        Msg::GameEventList { count, data } => {
            ty(w, SVC_GAME_EVENT_LIST);
            w.write_ubits(*count, EVENT_ID_BITS);
            w.write_ubits(data.bits as u32, GAME_EVENT_LIST_LENGTH_BITS);
            data.write(w);
        }
        Msg::GetCvarValue { cookie, name } => {
            ty(w, SVC_GET_CVAR_VALUE);
            w.write_i32(*cookie);
            w.write_cstr(name);
        }
        Msg::CmdKeyValues(d) => {
            ty(w, SVC_CMD_KEY_VALUES);
            w.write_u32(d.len() as u32);
            w.write_bytes(d);
        }
        Msg::GModServerToClient(d) => {
            ty(w, SVC_GMOD_SERVER_TO_CLIENT);
            w.write_ubits(d.bits as u32, GMOD_LENGTH_BITS);
            d.write(w);
        }
        Msg::ClientInfo(ci) => {
            ty(w, CLC_CLIENT_INFO);
            w.write_i32(ci.server_count);
            w.write_u32(ci.send_table_crc);
            w.write_bit(ci.is_hltv);
            w.write_u32(ci.friends_id);
            w.write_cstr(&ci.friends_name);
            for c in ci.custom_files {
                match c {
                    Some(v) => {
                        w.write_bit(true);
                        w.write_u32(v);
                    }
                    None => w.write_bit(false),
                }
            }
        }
        Msg::Move { new_commands, backup_commands, data } => {
            ty(w, CLC_MOVE);
            w.write_ubits(*new_commands, NEW_COMMAND_BITS);
            w.write_ubits(*backup_commands, BACKUP_COMMAND_BITS);
            w.write_u16(data.bits as u16);
            data.write(w);
        }
        Msg::ClcVoiceData(d) => {
            ty(w, CLC_VOICE_DATA);
            w.write_u16(d.bits as u16);
            d.write(w);
        }
        Msg::BaselineAck { tick, nr } => {
            ty(w, CLC_BASELINE_ACK);
            w.write_i32(*tick);
            w.write_bit(*nr);
        }
        Msg::ListenEvents(m) => {
            ty(w, CLC_LISTEN_EVENTS);
            for v in m {
                w.write_u32(*v);
            }
        }
        Msg::RespondCvarValue { cookie, status, name, value } => {
            ty(w, CLC_RESPOND_CVAR_VALUE);
            w.write_i32(*cookie);
            w.write_sbits(*status, 4);
            w.write_cstr(name);
            w.write_cstr(value);
        }
        Msg::FileCrcCheck(d) => {
            ty(w, CLC_FILE_CRC_CHECK);
            d.write(w);
        }
        Msg::FileMd5Check(d) => {
            ty(w, CLC_FILE_MD5_CHECK);
            d.write(w);
        }
        Msg::ClcCmdKeyValues(d) => {
            ty(w, CLC_CMD_KEY_VALUES);
            w.write_u32(d.len() as u32);
            w.write_bytes(d);
        }
        Msg::GModClientToServer(d) => {
            ty(w, CLC_GMOD_CLIENT_TO_SERVER);
            w.write_ubits(d.bits as u32, GMOD_LENGTH_BITS);
            d.write(w);
        }
    }
}

pub fn decode_all(data: &[u8], nbits: usize, start: usize, dir: Dir) -> (Vec<Msg>, Option<MsgError>) {
    let mut r = BitReader::with_bits(data, nbits);
    if r.seek(start).is_err() {
        return (Vec::new(), None);
    }
    let mut out = Vec::new();
    while r.remaining() >= NETMSG_TYPE_BITS as usize {
        match decode(&mut r, dir) {
            Ok(m) => out.push(m),
            Err(e) => return (out, Some(e)),
        }
    }
    (out, None)
}

pub fn name(m: &Msg) -> &'static str {
    match m {
        Msg::Nop => "net_NOP",
        Msg::Disconnect(_) => "net_Disconnect",
        Msg::File { .. } => "net_File",
        Msg::Tick { .. } => "net_Tick",
        Msg::StringCmd(_) => "net_StringCmd",
        Msg::SetConVar(_) => "net_SetConVar",
        Msg::SignonState { .. } => "net_SignonState",
        Msg::Print(_) => "svc_Print",
        Msg::ServerInfo(_) => "svc_ServerInfo",
        Msg::SendTable { .. } => "svc_SendTable",
        Msg::ClassInfo { .. } => "svc_ClassInfo",
        Msg::SetPause(_) => "svc_SetPause",
        Msg::CreateStringTable(_) => "svc_CreateStringTable",
        Msg::UpdateStringTable { .. } => "svc_UpdateStringTable",
        Msg::VoiceInit { .. } => "svc_VoiceInit",
        Msg::VoiceData { .. } => "svc_VoiceData",
        Msg::Sounds { .. } => "svc_Sounds",
        Msg::SetView(_) => "svc_SetView",
        Msg::FixAngle { .. } => "svc_FixAngle",
        Msg::CrosshairAngle(_) => "svc_CrosshairAngle",
        Msg::BspDecal { .. } => "svc_BSPDecal",
        Msg::UserMessage { .. } => "svc_UserMessage",
        Msg::EntityMessage { .. } => "svc_EntityMessage",
        Msg::GameEvent(_) => "svc_GameEvent",
        Msg::PacketEntities { .. } => "svc_PacketEntities",
        Msg::TempEntities { .. } => "svc_TempEntities",
        Msg::Prefetch(_) => "svc_Prefetch",
        Msg::GameEventList { .. } => "svc_GameEventList",
        Msg::GetCvarValue { .. } => "svc_GetCvarValue",
        Msg::CmdKeyValues(_) => "svc_CmdKeyValues",
        Msg::GModServerToClient(_) => "svc_GMod_ServerToClient",
        Msg::ClientInfo(_) => "clc_ClientInfo",
        Msg::Move { .. } => "clc_Move",
        Msg::ClcVoiceData(_) => "clc_VoiceData",
        Msg::BaselineAck { .. } => "clc_BaselineAck",
        Msg::ListenEvents(_) => "clc_ListenEvents",
        Msg::RespondCvarValue { .. } => "clc_RespondCvarValue",
        Msg::FileCrcCheck(_) => "clc_FileCRCCheck",
        Msg::FileMd5Check(_) => "clc_FileMD5Check",
        Msg::ClcCmdKeyValues(_) => "clc_CmdKeyValues",
        Msg::GModClientToServer(_) => "clc_GMod_ClientToServer",
    }
}
