mod dll;

use dll::Library;
use std::ffi::{c_char, c_void, CString};
use std::net::{Ipv4Addr, Ipv6Addr, IpAddr, SocketAddrV4};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const APP_ID: u32 = 4000;
pub const QUERY_PORT_SHARED: u16 = 0xFFFF;
pub const API_DLL: &str = if cfg!(windows) { "steam_api64.dll" } else { "libsteam_api.so" };
pub const CLIENT_DLL: &str = if cfg!(windows) { "steamclient64.dll" } else { "steamclient.so" };

const INTERFACE_VERSIONS: &[u8] = b"SteamUtils010\0SteamNetworkingUtils004\0SteamGameServer015\0SteamGameServerStats001\0STEAMHTTP_INTERFACE_VERSION003\0STEAMINVENTORY_INTERFACE_V003\0SteamNetworking006\0SteamNetworkingMessages002\0SteamNetworkingSockets012\0STEAMUGC_INTERFACE_VERSION021\0\0";

const CB_SERVERS_CONNECTED: i32 = 101;
const CB_SERVER_CONNECT_FAILURE: i32 = 102;
const CB_SERVERS_DISCONNECTED: i32 = 103;
const CB_GS_POLICY_RESPONSE: i32 = 115;
const CB_VALIDATE_AUTH_TICKET_RESPONSE: i32 = 143;
const CB_API_CALL_COMPLETED: i32 = 703;
const CB_P2P_SESSION_REQUEST: i32 = 1202;
const CB_P2P_SESSION_CONNECT_FAIL: i32 = 1203;
pub const CB_UGC_QUERY_COMPLETED: i32 = 3401;
const CB_ITEM_INSTALLED: i32 = 3405;
const CB_DOWNLOAD_ITEM_RESULT: i32 = 3406;

pub const ITEM_STATE_INSTALLED: u32 = 4;
pub const ITEM_STATE_NEEDS_UPDATE: u32 = 8;
pub const ITEM_STATE_DOWNLOADING: u32 = 16;
pub const ITEM_STATE_DOWNLOAD_PENDING: u32 = 32;
pub const WORKSHOP_FILE_TYPE_COLLECTION: i32 = 2;
const UGC_DETAILS_SIZE: usize = 16384;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{API_DLL} not found (searched {0:?})")]
    NotFound(Vec<PathBuf>),
    #[error("{0}")]
    Load(String),
    #[error("{API_DLL} is missing export {0}")]
    MissingSymbol(&'static str),
    #[error("SteamGameServer init failed ({code}): {msg}")]
    Init { code: i32, msg: String },
    #[error("ISteamGameServer interface unavailable")]
    NoInterface,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerMode {
    NoAuthentication = 1,
    Authentication = 2,
    AuthenticationAndSecure = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeginAuthResult {
    Ok,
    InvalidTicket,
    DuplicateRequest,
    InvalidVersion,
    GameMismatch,
    ExpiredTicket,
    Other(i32),
}

impl BeginAuthResult {
    fn from_raw(v: i32) -> Self {
        match v {
            0 => Self::Ok,
            1 => Self::InvalidTicket,
            2 => Self::DuplicateRequest,
            3 => Self::InvalidVersion,
            4 => Self::GameMismatch,
            5 => Self::ExpiredTicket,
            n => Self::Other(n),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthResponse {
    Ok,
    UserNotConnectedToSteam,
    NoLicenseOrExpired,
    VacBanned,
    LoggedInElseWhere,
    VacCheckTimedOut,
    AuthTicketCanceled,
    AuthTicketInvalidAlreadyUsed,
    AuthTicketInvalid,
    PublisherIssuedBan,
    AuthTicketNetworkIdentityFailure,
    Other(i32),
}

impl AuthResponse {
    fn from_raw(v: i32) -> Self {
        match v {
            0 => Self::Ok,
            1 => Self::UserNotConnectedToSteam,
            2 => Self::NoLicenseOrExpired,
            3 => Self::VacBanned,
            4 => Self::LoggedInElseWhere,
            5 => Self::VacCheckTimedOut,
            6 => Self::AuthTicketCanceled,
            7 => Self::AuthTicketInvalidAlreadyUsed,
            8 => Self::AuthTicketInvalid,
            9 => Self::PublisherIssuedBan,
            10 => Self::AuthTicketNetworkIdentityFailure,
            n => Self::Other(n),
        }
    }

    pub fn code(self) -> i32 {
        match self {
            Self::Ok => 0,
            Self::UserNotConnectedToSteam => 1,
            Self::NoLicenseOrExpired => 2,
            Self::VacBanned => 3,
            Self::LoggedInElseWhere => 4,
            Self::VacCheckTimedOut => 5,
            Self::AuthTicketCanceled => 6,
            Self::AuthTicketInvalidAlreadyUsed => 7,
            Self::AuthTicketInvalid => 8,
            Self::PublisherIssuedBan => 9,
            Self::AuthTicketNetworkIdentityFailure => 10,
            Self::Other(n) => n,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    ServersConnected,
    ServerConnectFailure { result: i32, still_retrying: bool },
    ServersDisconnected { result: i32 },
    PolicyResponse { secure: bool },
    ValidateAuthTicket { steam_id: u64, response: AuthResponse, owner_steam_id: u64 },
    DownloadItemResult { app_id: u32, file_id: u64, result: i32 },
    ItemInstalled { app_id: u32, file_id: u64 },
    CallResult { call: u64, callback: i32, failed: bool, data: Vec<u8> },
    P2PSessionRequest { steam_id: u64 },
    P2PSessionConnectFail { steam_id: u64, error: u8 },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UgcDetails {
    pub file_id: u64,
    pub result: i32,
    pub file_type: i32,
    pub title: String,
    pub time_updated: u32,
    pub tags: String,
    pub banned: bool,
    pub children: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryCompleted {
    pub handle: u64,
    pub result: i32,
    pub returned: u32,
    pub total: u32,
}

impl QueryCompleted {
    pub fn parse(d: &[u8]) -> Option<QueryCompleted> {
        if d.len() < 20 {
            return None;
        }
        Some(QueryCompleted { handle: rd_u64(d, 0), result: rd_i32(d, 8), returned: rd_i32(d, 12) as u32, total: rd_i32(d, 16) as u32 })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallInfo {
    pub size_on_disk: u64,
    pub folder: PathBuf,
    pub timestamp: u32,
}

pub struct InitParams<'a> {
    pub ip: Ipv4Addr,
    pub game_port: u16,
    pub query_port: u16,
    pub mode: ServerMode,
    pub version: &'a str,
}

#[repr(C)]
struct CallbackMsg {
    user: i32,
    id: i32,
    param: *mut u8,
    len: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SteamIpAddress {
    v6: [u8; 16],
    kind: i32,
}

type Gs = *mut c_void;
type Ugc = *mut c_void;
type Net = *mut c_void;
type Cstr = *const c_char;

macro_rules! fns {
    ($($field:ident = $sym:literal : fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        struct Fns {
            $($field: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }
        impl Fns {
            fn load(lib: &Library) -> Result<Fns, Error> {
                Ok(Fns {
                    $($field: {
                        let p = lib.symbol($sym).ok_or(Error::MissingSymbol($sym))?;
                        unsafe { std::mem::transmute::<*const c_void, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(p) }
                    },)*
                })
            }
        }
    };
}

fns! {
    init_v2 = "SteamInternal_GameServer_Init_V2": fn(u32, u16, u16, i32, Cstr, Cstr, *mut u8) -> i32;
    shutdown = "SteamGameServer_Shutdown": fn();
    get_pipe = "SteamGameServer_GetHSteamPipe": fn() -> i32;
    interface = "SteamAPI_SteamGameServer_v015": fn() -> Gs;
    md_init = "SteamAPI_ManualDispatch_Init": fn();
    md_run_frame = "SteamAPI_ManualDispatch_RunFrame": fn(i32);
    md_next = "SteamAPI_ManualDispatch_GetNextCallback": fn(i32, *mut CallbackMsg) -> bool;
    md_free = "SteamAPI_ManualDispatch_FreeLastCallback": fn(i32);
    set_product = "SteamAPI_ISteamGameServer_SetProduct": fn(Gs, Cstr);
    set_game_description = "SteamAPI_ISteamGameServer_SetGameDescription": fn(Gs, Cstr);
    set_mod_dir = "SteamAPI_ISteamGameServer_SetModDir": fn(Gs, Cstr);
    set_dedicated_server = "SteamAPI_ISteamGameServer_SetDedicatedServer": fn(Gs, bool);
    log_on = "SteamAPI_ISteamGameServer_LogOn": fn(Gs, Cstr);
    log_on_anonymous = "SteamAPI_ISteamGameServer_LogOnAnonymous": fn(Gs);
    log_off = "SteamAPI_ISteamGameServer_LogOff": fn(Gs);
    logged_on = "SteamAPI_ISteamGameServer_BLoggedOn": fn(Gs) -> bool;
    secure = "SteamAPI_ISteamGameServer_BSecure": fn(Gs) -> bool;
    get_steam_id = "SteamAPI_ISteamGameServer_GetSteamID": fn(Gs) -> u64;
    was_restart_requested = "SteamAPI_ISteamGameServer_WasRestartRequested": fn(Gs) -> bool;
    set_max_player_count = "SteamAPI_ISteamGameServer_SetMaxPlayerCount": fn(Gs, i32);
    set_bot_player_count = "SteamAPI_ISteamGameServer_SetBotPlayerCount": fn(Gs, i32);
    set_server_name = "SteamAPI_ISteamGameServer_SetServerName": fn(Gs, Cstr);
    set_map_name = "SteamAPI_ISteamGameServer_SetMapName": fn(Gs, Cstr);
    set_password_protected = "SteamAPI_ISteamGameServer_SetPasswordProtected": fn(Gs, bool);
    set_key_value = "SteamAPI_ISteamGameServer_SetKeyValue": fn(Gs, Cstr, Cstr);
    clear_all_key_values = "SteamAPI_ISteamGameServer_ClearAllKeyValues": fn(Gs);
    set_game_tags = "SteamAPI_ISteamGameServer_SetGameTags": fn(Gs, Cstr);
    set_game_data = "SteamAPI_ISteamGameServer_SetGameData": fn(Gs, Cstr);
    set_region = "SteamAPI_ISteamGameServer_SetRegion": fn(Gs, Cstr);
    set_advertise_server_active = "SteamAPI_ISteamGameServer_SetAdvertiseServerActive": fn(Gs, bool);
    begin_auth_session = "SteamAPI_ISteamGameServer_BeginAuthSession": fn(Gs, *const c_void, i32, u64) -> i32;
    end_auth_session = "SteamAPI_ISteamGameServer_EndAuthSession": fn(Gs, u64);
    user_has_license_for_app = "SteamAPI_ISteamGameServer_UserHasLicenseForApp": fn(Gs, u64, u32) -> i32;
    handle_incoming_packet = "SteamAPI_ISteamGameServer_HandleIncomingPacket": fn(Gs, *const c_void, i32, u32, u16) -> bool;
    get_next_outgoing_packet = "SteamAPI_ISteamGameServer_GetNextOutgoingPacket": fn(Gs, *mut c_void, i32, *mut u32, *mut u16) -> i32;
    get_public_ip = "SteamAPI_ISteamGameServer_GetPublicIP": fn(Gs) -> SteamIpAddress;
    update_user_data = "SteamAPI_ISteamGameServer_BUpdateUserData": fn(Gs, u64, Cstr, u32) -> bool;
    md_get_api_call_result = "SteamAPI_ManualDispatch_GetAPICallResult": fn(i32, u64, *mut c_void, i32, i32, *mut bool) -> bool;
    ugc_interface = "SteamAPI_SteamGameServerUGC_v021": fn() -> Ugc;
    ugc_init_workshop = "SteamAPI_ISteamUGC_BInitWorkshopForGameServer": fn(Ugc, u32, Cstr) -> bool;
    ugc_download_item = "SteamAPI_ISteamUGC_DownloadItem": fn(Ugc, u64, bool) -> bool;
    ugc_get_item_state = "SteamAPI_ISteamUGC_GetItemState": fn(Ugc, u64) -> u32;
    ugc_get_install_info = "SteamAPI_ISteamUGC_GetItemInstallInfo": fn(Ugc, u64, *mut u64, *mut c_char, u32, *mut u32) -> bool;
    ugc_get_download_info = "SteamAPI_ISteamUGC_GetItemDownloadInfo": fn(Ugc, u64, *mut u64, *mut u64) -> bool;
    ugc_create_details_query = "SteamAPI_ISteamUGC_CreateQueryUGCDetailsRequest": fn(Ugc, *const u64, u32) -> u64;
    ugc_set_return_children = "SteamAPI_ISteamUGC_SetReturnChildren": fn(Ugc, u64, bool) -> bool;
    ugc_set_allow_cached = "SteamAPI_ISteamUGC_SetAllowCachedResponse": fn(Ugc, u64, u32) -> bool;
    ugc_send_query = "SteamAPI_ISteamUGC_SendQueryUGCRequest": fn(Ugc, u64) -> u64;
    ugc_get_result = "SteamAPI_ISteamUGC_GetQueryUGCResult": fn(Ugc, u64, u32, *mut u8) -> bool;
    ugc_get_children = "SteamAPI_ISteamUGC_GetQueryUGCChildren": fn(Ugc, u64, u32, *mut u64, u32) -> bool;
    ugc_release_query = "SteamAPI_ISteamUGC_ReleaseQueryUGCRequest": fn(Ugc, u64) -> bool;
    net_interface = "SteamAPI_SteamGameServerNetworking_v006": fn() -> Net;
    net_send_p2p = "SteamAPI_ISteamNetworking_SendP2PPacket": fn(Net, u64, *const c_void, u32, i32, i32) -> bool;
    net_is_p2p_available = "SteamAPI_ISteamNetworking_IsP2PPacketAvailable": fn(Net, *mut u32, i32) -> bool;
    net_read_p2p = "SteamAPI_ISteamNetworking_ReadP2PPacket": fn(Net, *mut c_void, u32, *mut u32, *mut u64, i32) -> bool;
    net_accept_p2p = "SteamAPI_ISteamNetworking_AcceptP2PSessionWithUser": fn(Net, u64) -> bool;
    net_close_p2p = "SteamAPI_ISteamNetworking_CloseP2PSessionWithUser": fn(Net, u64) -> bool;
}

struct Inner {
    shut: bool,
    gs: Gs,
    pipe: i32,
    ugc: Ugc,
    net: Net,
}

pub struct GameServer {
    fns: Fns,
    lib: Library,
    inner: Mutex<Inner>,
}

unsafe impl Send for GameServer {}
unsafe impl Sync for GameServer {}

fn cstr(s: &str) -> CString {
    CString::new(s.bytes().filter(|&b| b != 0).collect::<Vec<u8>>()).unwrap_or_default()
}

pub fn find_library(dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(API_DLL)).find(|p| p.is_file())
}

impl GameServer {
    pub fn init(dirs: &[PathBuf], params: &InitParams) -> Result<GameServer, Error> {
        let api = find_library(dirs).ok_or_else(|| Error::NotFound(dirs.to_vec()))?;
        let api_dir = api.parent().map(Path::to_path_buf).unwrap_or_default();
        if cfg!(windows) {
            if !api_dir.join(CLIENT_DLL).is_file() {
                if let Some(d) = dirs.iter().find(|d| d.join(CLIENT_DLL).is_file()) {
                    Library::add_search_dir(d);
                }
            }
        } else if let Some(client) = std::iter::once(&api_dir).chain(dirs.iter()).map(|d| d.join(CLIENT_DLL)).find(|p| p.is_file()) {
            if let Ok(l) = Library::open(&client) {
                std::mem::forget(l);
            }
        }
        std::env::set_var("SteamAppId", APP_ID.to_string());
        std::env::set_var("SteamGameId", APP_ID.to_string());
        let lib = Library::open(&api).map_err(Error::Load)?;
        let fns = Fns::load(&lib)?;
        let version = cstr(params.version);
        let mut err = [0u8; 1024];
        let code = unsafe {
            (fns.init_v2)(
                u32::from(params.ip),
                params.game_port,
                params.query_port,
                params.mode as i32,
                version.as_ptr(),
                INTERFACE_VERSIONS.as_ptr() as Cstr,
                err.as_mut_ptr(),
            )
        };
        if code != 0 {
            let end = err.iter().position(|&b| b == 0).unwrap_or(err.len());
            return Err(Error::Init { code, msg: String::from_utf8_lossy(&err[..end]).into_owned() });
        }
        let gs = unsafe { (fns.interface)() };
        if gs.is_null() {
            unsafe { (fns.shutdown)() };
            return Err(Error::NoInterface);
        }
        unsafe { (fns.md_init)() };
        let pipe = unsafe { (fns.get_pipe)() };
        let ugc = unsafe { (fns.ugc_interface)() };
        let net = unsafe { (fns.net_interface)() };
        Ok(GameServer { fns, lib, inner: Mutex::new(Inner { shut: false, gs, pipe, ugc, net }) })
    }

    pub fn library_path(&self) -> &Path {
        &self.lib.path
    }

    fn with<R>(&self, f: impl FnOnce(&Fns, Gs) -> R) -> Option<R> {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.shut {
            return None;
        }
        Some(f(&self.fns, g.gs))
    }

    fn with_str(&self, s: &str, f: impl FnOnce(&Fns, Gs, Cstr)) {
        let c = cstr(s);
        self.with(|fns, gs| f(fns, gs, c.as_ptr()));
    }

    pub fn shutdown(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.shut {
            return;
        }
        unsafe {
            (self.fns.set_advertise_server_active)(g.gs, false);
            (self.fns.log_off)(g.gs);
            (self.fns.shutdown)();
        }
        g.shut = true;
    }

    pub fn run_callbacks(&self) -> Vec<Event> {
        let mut out = Vec::new();
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.shut {
            return out;
        }
        unsafe {
            (self.fns.md_run_frame)(g.pipe);
            let mut msg = CallbackMsg { user: 0, id: 0, param: std::ptr::null_mut(), len: 0 };
            while (self.fns.md_next)(g.pipe, &mut msg) {
                let data = if msg.param.is_null() || msg.len <= 0 { &[][..] } else { std::slice::from_raw_parts(msg.param, msg.len as usize) };
                if msg.id == CB_API_CALL_COMPLETED && data.len() >= 16 {
                    let call = rd_u64(data, 0);
                    let callback = rd_i32(data, 8);
                    let size = (rd_i32(data, 12).max(0) as usize).min(1 << 20);
                    let mut buf = vec![0u8; size.max(1)];
                    let mut failed = false;
                    let ok = (self.fns.md_get_api_call_result)(g.pipe, call, buf.as_mut_ptr() as *mut c_void, size as i32, callback, &mut failed);
                    buf.truncate(size);
                    out.push(Event::CallResult { call, callback, failed: failed || !ok, data: buf });
                } else if let Some(ev) = decode_event(msg.id, data) {
                    out.push(ev);
                }
                (self.fns.md_free)(g.pipe);
            }
        }
        out
    }

    fn with_net<R>(&self, f: impl FnOnce(&Fns, Net) -> R) -> Option<R> {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.shut || g.net.is_null() {
            return None;
        }
        Some(f(&self.fns, g.net))
    }

    pub fn has_p2p(&self) -> bool {
        self.with_net(|_, _| ()).is_some()
    }

    pub fn send_p2p(&self, steam_id: u64, data: &[u8], reliable: bool) -> bool {
        if data.len() > u32::MAX as usize {
            return false;
        }
        self.with_net(|f, n| unsafe { (f.net_send_p2p)(n, steam_id, data.as_ptr() as *const c_void, data.len() as u32, if reliable { 2 } else { 0 }, 0) }).unwrap_or(false)
    }

    pub fn read_p2p(&self, buf: &mut Vec<u8>) -> Option<u64> {
        self.with_net(|f, n| unsafe {
            let mut size = 0u32;
            if !(f.net_is_p2p_available)(n, &mut size, 0) {
                return None;
            }
            buf.resize((size as usize).max(1), 0);
            let mut got = 0u32;
            let mut from = 0u64;
            if !(f.net_read_p2p)(n, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut got, &mut from, 0) {
                return None;
            }
            buf.truncate(got as usize);
            Some(from)
        })
        .flatten()
    }

    pub fn accept_p2p(&self, steam_id: u64) -> bool {
        self.with_net(|f, n| unsafe { (f.net_accept_p2p)(n, steam_id) }).unwrap_or(false)
    }

    pub fn close_p2p(&self, steam_id: u64) -> bool {
        self.with_net(|f, n| unsafe { (f.net_close_p2p)(n, steam_id) }).unwrap_or(false)
    }

    pub fn set_product(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_product)(gs, c) });
    }

    pub fn set_game_description(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_game_description)(gs, c) });
    }

    pub fn set_mod_dir(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_mod_dir)(gs, c) });
    }

    pub fn set_dedicated_server(&self, v: bool) {
        self.with(|f, gs| unsafe { (f.set_dedicated_server)(gs, v) });
    }

    pub fn log_on(&self, token: &str) {
        self.with_str(token, |f, gs, c| unsafe { (f.log_on)(gs, c) });
    }

    pub fn log_on_anonymous(&self) {
        self.with(|f, gs| unsafe { (f.log_on_anonymous)(gs) });
    }

    pub fn log_off(&self) {
        self.with(|f, gs| unsafe { (f.log_off)(gs) });
    }

    pub fn logged_on(&self) -> bool {
        self.with(|f, gs| unsafe { (f.logged_on)(gs) }).unwrap_or(false)
    }

    pub fn secure(&self) -> bool {
        self.with(|f, gs| unsafe { (f.secure)(gs) }).unwrap_or(false)
    }

    pub fn steam_id(&self) -> u64 {
        self.with(|f, gs| unsafe { (f.get_steam_id)(gs) }).unwrap_or(0)
    }

    pub fn was_restart_requested(&self) -> bool {
        self.with(|f, gs| unsafe { (f.was_restart_requested)(gs) }).unwrap_or(false)
    }

    pub fn set_max_player_count(&self, n: i32) {
        self.with(|f, gs| unsafe { (f.set_max_player_count)(gs, n) });
    }

    pub fn set_bot_player_count(&self, n: i32) {
        self.with(|f, gs| unsafe { (f.set_bot_player_count)(gs, n) });
    }

    pub fn set_server_name(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_server_name)(gs, c) });
    }

    pub fn set_map_name(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_map_name)(gs, c) });
    }

    pub fn set_password_protected(&self, v: bool) {
        self.with(|f, gs| unsafe { (f.set_password_protected)(gs, v) });
    }

    pub fn set_key_value(&self, k: &str, v: &str) {
        let (k, v) = (cstr(k), cstr(v));
        self.with(|f, gs| unsafe { (f.set_key_value)(gs, k.as_ptr(), v.as_ptr()) });
    }

    pub fn clear_all_key_values(&self) {
        self.with(|f, gs| unsafe { (f.clear_all_key_values)(gs) });
    }

    pub fn set_game_tags(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_game_tags)(gs, c) });
    }

    pub fn set_game_data(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_game_data)(gs, c) });
    }

    pub fn set_region(&self, s: &str) {
        self.with_str(s, |f, gs, c| unsafe { (f.set_region)(gs, c) });
    }

    pub fn set_advertise_server_active(&self, v: bool) {
        self.with(|f, gs| unsafe { (f.set_advertise_server_active)(gs, v) });
    }

    pub fn begin_auth_session(&self, ticket: &[u8], steam_id: u64) -> BeginAuthResult {
        if ticket.is_empty() || ticket.len() > i32::MAX as usize {
            return BeginAuthResult::InvalidTicket;
        }
        self.with(|f, gs| BeginAuthResult::from_raw(unsafe { (f.begin_auth_session)(gs, ticket.as_ptr() as *const c_void, ticket.len() as i32, steam_id) }))
            .unwrap_or(BeginAuthResult::Other(-1))
    }

    pub fn end_auth_session(&self, steam_id: u64) {
        self.with(|f, gs| unsafe { (f.end_auth_session)(gs, steam_id) });
    }

    pub fn user_has_license_for_app(&self, steam_id: u64, app_id: u32) -> i32 {
        self.with(|f, gs| unsafe { (f.user_has_license_for_app)(gs, steam_id, app_id) }).unwrap_or(2)
    }

    pub fn handle_incoming_packet(&self, data: &[u8], from: SocketAddrV4) -> bool {
        if data.len() > i32::MAX as usize {
            return false;
        }
        self.with(|f, gs| unsafe { (f.handle_incoming_packet)(gs, data.as_ptr() as *const c_void, data.len() as i32, u32::from(*from.ip()), from.port()) })
            .unwrap_or(false)
    }

    pub fn next_outgoing_packet(&self, buf: &mut [u8]) -> Option<(usize, SocketAddrV4)> {
        let mut ip = 0u32;
        let mut port = 0u16;
        let cap = buf.len().min(i32::MAX as usize) as i32;
        let n = self.with(|f, gs| unsafe { (f.get_next_outgoing_packet)(gs, buf.as_mut_ptr() as *mut c_void, cap, &mut ip, &mut port) })?;
        if n <= 0 {
            return None;
        }
        Some(((n as usize).min(buf.len()), SocketAddrV4::new(Ipv4Addr::from(ip), port)))
    }

    pub fn public_ip(&self) -> Option<IpAddr> {
        let a = self.with(|f, gs| unsafe { (f.get_public_ip)(gs) })?;
        match a.kind {
            0 => {
                let v = u32::from_le_bytes([a.v6[0], a.v6[1], a.v6[2], a.v6[3]]);
                (v != 0).then(|| IpAddr::V4(Ipv4Addr::from(v)))
            }
            1 => Some(IpAddr::V6(Ipv6Addr::from(a.v6))),
            _ => None,
        }
    }
}

impl GameServer {
    pub fn update_user_data(&self, steam_id: u64, name: &str, score: u32) -> bool {
        let c = cstr(name);
        self.with(|f, gs| unsafe { (f.update_user_data)(gs, steam_id, c.as_ptr(), score) }).unwrap_or(false)
    }

    fn with_ugc<R>(&self, f: impl FnOnce(&Fns, Ugc) -> R) -> Option<R> {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.shut || g.ugc.is_null() {
            return None;
        }
        Some(f(&self.fns, g.ugc))
    }

    pub fn has_ugc(&self) -> bool {
        self.with_ugc(|_, _| ()).is_some()
    }

    pub fn ugc_init_workshop(&self, depot: u32, folder: &Path) -> bool {
        let c = cstr(&folder.to_string_lossy());
        self.with_ugc(|f, u| unsafe { (f.ugc_init_workshop)(u, depot, c.as_ptr()) }).unwrap_or(false)
    }

    pub fn ugc_download_item(&self, id: u64, high_priority: bool) -> bool {
        self.with_ugc(|f, u| unsafe { (f.ugc_download_item)(u, id, high_priority) }).unwrap_or(false)
    }

    pub fn ugc_item_state(&self, id: u64) -> u32 {
        self.with_ugc(|f, u| unsafe { (f.ugc_get_item_state)(u, id) }).unwrap_or(0)
    }

    pub fn ugc_install_info(&self, id: u64) -> Option<InstallInfo> {
        let mut size = 0u64;
        let mut ts = 0u32;
        let mut buf = vec![0u8; 4096];
        let ok = self.with_ugc(|f, u| unsafe { (f.ugc_get_install_info)(u, id, &mut size, buf.as_mut_ptr() as *mut c_char, buf.len() as u32, &mut ts) })?;
        if !ok {
            return None;
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        let folder = PathBuf::from(String::from_utf8_lossy(&buf[..end]).into_owned());
        Some(InstallInfo { size_on_disk: size, folder, timestamp: ts })
    }

    pub fn ugc_download_info(&self, id: u64) -> Option<(u64, u64)> {
        let (mut done, mut total) = (0u64, 0u64);
        let ok = self.with_ugc(|f, u| unsafe { (f.ugc_get_download_info)(u, id, &mut done, &mut total) })?;
        ok.then_some((done, total))
    }

    pub fn ugc_query_details(&self, ids: &[u64]) -> Option<(u64, u64)> {
        if ids.is_empty() {
            return None;
        }
        self.with_ugc(|f, u| unsafe {
            let h = (f.ugc_create_details_query)(u, ids.as_ptr(), ids.len() as u32);
            if h == u64::MAX {
                return None;
            }
            (f.ugc_set_return_children)(u, h, true);
            (f.ugc_set_allow_cached)(u, h, 0);
            let call = (f.ugc_send_query)(u, h);
            if call == 0 {
                (f.ugc_release_query)(u, h);
                return None;
            }
            Some((h, call))
        })
        .flatten()
    }

    pub fn ugc_query_result(&self, handle: u64, index: u32) -> Option<UgcDetails> {
        let mut buf = vec![0u8; UGC_DETAILS_SIZE];
        self.with_ugc(|f, u| unsafe {
            if !(f.ugc_get_result)(u, handle, index, buf.as_mut_ptr()) {
                return None;
            }
            let mut d = parse_ugc_details(&buf);
            let n = rd_i32(&buf, UGC_OFF_CHILDREN) as u32;
            let max = if n > 0 && n <= 100_000 { n } else { 0 };
            if max > 0 {
                let mut kids = vec![0u64; max as usize];
                if (f.ugc_get_children)(u, handle, index, kids.as_mut_ptr(), max) {
                    d.children = kids.into_iter().filter(|&k| k != 0).collect();
                }
            }
            Some(d)
        })
        .flatten()
    }

    pub fn ugc_release_query(&self, handle: u64) {
        self.with_ugc(|f, u| unsafe { (f.ugc_release_query)(u, handle) });
    }
}

fn cstr_at(d: &[u8], off: usize, max: usize) -> String {
    let s = d.get(off..(off + max).min(d.len())).unwrap_or(&[]);
    let end = s.iter().position(|&b| b == 0).unwrap_or(s.len());
    String::from_utf8_lossy(&s[..end]).into_owned()
}

#[cfg(windows)]
const U64_AFTER_U32: usize = 8;
#[cfg(not(windows))]
const U64_AFTER_U32: usize = 4;
#[cfg(windows)]
const UGC_OFF_UPDATED: usize = 8172;
#[cfg(not(windows))]
const UGC_OFF_UPDATED: usize = 8168;
#[cfg(windows)]
const UGC_OFF_BANNED: usize = 8184;
#[cfg(not(windows))]
const UGC_OFF_BANNED: usize = 8180;
#[cfg(windows)]
const UGC_OFF_TAGS: usize = 8187;
#[cfg(not(windows))]
const UGC_OFF_TAGS: usize = 8183;
#[cfg(windows)]
const UGC_OFF_CHILDREN: usize = 9768;
#[cfg(not(windows))]
const UGC_OFF_CHILDREN: usize = 9760;

fn parse_ugc_details(d: &[u8]) -> UgcDetails {
    UgcDetails {
        file_id: rd_u64(d, 0),
        result: rd_i32(d, 8),
        file_type: rd_i32(d, 12),
        title: cstr_at(d, 24, 129),
        time_updated: rd_i32(d, UGC_OFF_UPDATED) as u32,
        banned: d.get(UGC_OFF_BANNED).is_some_and(|&b| b != 0),
        tags: cstr_at(d, UGC_OFF_TAGS, 1025),
        children: Vec::new(),
    }
}

impl Drop for GameServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn rd_i32(d: &[u8], off: usize) -> i32 {
    d.get(off..off + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap())).unwrap_or(0)
}

fn rd_u64(d: &[u8], off: usize) -> u64 {
    d.get(off..off + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).unwrap_or(0)
}

fn decode_event(id: i32, d: &[u8]) -> Option<Event> {
    Some(match id {
        CB_SERVERS_CONNECTED => Event::ServersConnected,
        CB_SERVER_CONNECT_FAILURE => Event::ServerConnectFailure { result: rd_i32(d, 0), still_retrying: d.get(4).is_some_and(|&b| b != 0) },
        CB_SERVERS_DISCONNECTED => Event::ServersDisconnected { result: rd_i32(d, 0) },
        CB_GS_POLICY_RESPONSE => Event::PolicyResponse { secure: d.first().is_some_and(|&b| b != 0) },
        CB_P2P_SESSION_REQUEST if d.len() >= 8 => Event::P2PSessionRequest { steam_id: rd_u64(d, 0) },
        CB_P2P_SESSION_CONNECT_FAIL if d.len() >= 9 => Event::P2PSessionConnectFail { steam_id: rd_u64(d, 0), error: d[8] },
        CB_DOWNLOAD_ITEM_RESULT => Event::DownloadItemResult { app_id: rd_i32(d, 0) as u32, file_id: rd_u64(d, U64_AFTER_U32), result: rd_i32(d, U64_AFTER_U32 + 8) },
        CB_ITEM_INSTALLED => Event::ItemInstalled { app_id: rd_i32(d, 0) as u32, file_id: rd_u64(d, U64_AFTER_U32) },
        CB_VALIDATE_AUTH_TICKET_RESPONSE => {
            if d.len() < 12 {
                return None;
            }
            let owner_off = if d.len() >= 24 { 16 } else { 12 };
            Event::ValidateAuthTicket { steam_id: rd_u64(d, 0), response: AuthResponse::from_raw(rd_i32(d, 8)), owner_steam_id: rd_u64(d, owner_off) }
        }
        _ => return None,
    })
}

pub fn account_id(id: u64) -> u32 {
    id as u32
}

pub fn account_type(id: u64) -> u32 {
    ((id >> 52) & 0xF) as u32
}

pub fn universe(id: u64) -> u32 {
    (id >> 56) as u32
}

pub fn instance(id: u64) -> u32 {
    ((id >> 32) & 0xF_FFFF) as u32
}

pub fn is_valid_individual(id: u64) -> bool {
    account_type(id) == 1 && universe(id) == 1 && account_id(id) != 0 && instance(id) <= 4
}

pub const LAN_ID: u64 = 1;

pub fn ticket_looks_valid(ticket: &[u8], steam_id: u64) -> bool {
    let u32at = |o: usize| ticket.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let sid = ticket.get(12..20).map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]));
    ticket.len() >= 56 && u32at(0) == Some(20) && u32at(24) == Some(24) && sid == Some(steam_id) && is_valid_individual(steam_id)
}

pub fn render_steam2(id: u64) -> String {
    if id == LAN_ID {
        return "STEAM_ID_LAN".into();
    }
    let a = account_id(id);
    format!("STEAM_0:{}:{}", a & 1, a >> 1)
}

pub fn render_steam3(id: u64) -> String {
    if id == LAN_ID {
        return "STEAM_ID_LAN".into();
    }
    let letter = match account_type(id) {
        1 => 'U',
        2 => 'M',
        3 => 'G',
        4 => 'A',
        5 => 'P',
        6 => 'C',
        7 => 'g',
        8 => 'T',
        10 => 'a',
        _ => 'I',
    };
    match account_type(id) {
        4 => format!("[{letter}-{}:{}({})]", universe(id), account_id(id), instance(id)),
        _ => format!("[{letter}:{}:{}]", universe(id), account_id(id)),
    }
}

pub fn eresult_name(r: i32) -> &'static str {
    match r {
        1 => "OK",
        2 => "Fail",
        3 => "No Connection",
        5 => "Invalid Password",
        6 => "Logged In Elsewhere",
        7 => "Invalid Protocol Version",
        8 => "Invalid Param",
        9 => "File Not Found",
        10 => "Busy",
        11 => "Invalid State",
        15 => "Access Denied",
        16 => "Timeout",
        17 => "Banned",
        18 => "Account Not Found",
        20 => "Service Unavailable",
        21 => "Not Logged On",
        27 => "Expired",
        34 => "Logon Session Replaced",
        35 => "Connect Failed",
        36 => "Handshake Failed",
        37 => "IO Failure",
        38 => "Remote Disconnect",
        43 => "Account Disabled",
        48 => "Try Another CM",
        84 => "Rate Limit Exceeded",
        105 => "Account Deleted",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_id_render() {
        let id = 76561197960287930u64;
        assert_eq!(render_steam2(id), "STEAM_0:0:11101");
        assert_eq!(render_steam3(id), "[U:1:22202]");
        assert!(is_valid_individual(id));
        assert!(!is_valid_individual(0x0140_0000_0000_0001));
    }

    #[test]
    fn ugc_layouts() {
        let mut d = vec![0u8; 24];
        d[..4].copy_from_slice(&4000u32.to_le_bytes());
        d[U64_AFTER_U32..U64_AFTER_U32 + 8].copy_from_slice(&123456789u64.to_le_bytes());
        d[U64_AFTER_U32 + 8..U64_AFTER_U32 + 12].copy_from_slice(&1i32.to_le_bytes());
        assert_eq!(decode_event(3406, &d), Some(Event::DownloadItemResult { app_id: 4000, file_id: 123456789, result: 1 }));
        let mut q = vec![0u8; 280];
        q[..8].copy_from_slice(&77u64.to_le_bytes());
        q[8..12].copy_from_slice(&1i32.to_le_bytes());
        q[12..16].copy_from_slice(&3u32.to_le_bytes());
        q[16..20].copy_from_slice(&3u32.to_le_bytes());
        assert_eq!(QueryCompleted::parse(&q), Some(QueryCompleted { handle: 77, result: 1, returned: 3, total: 3 }));
        let mut u = vec![0u8; UGC_DETAILS_SIZE];
        u[..8].copy_from_slice(&42u64.to_le_bytes());
        u[8..12].copy_from_slice(&1i32.to_le_bytes());
        u[12..16].copy_from_slice(&2i32.to_le_bytes());
        u[24..29].copy_from_slice(b"Hello");
        u[UGC_OFF_UPDATED..UGC_OFF_UPDATED + 4].copy_from_slice(&1700000000u32.to_le_bytes());
        u[UGC_OFF_TAGS..UGC_OFF_TAGS + 3].copy_from_slice(b"map");
        let p = parse_ugc_details(&u);
        assert_eq!((p.file_id, p.result, p.file_type, p.title.as_str(), p.time_updated, p.tags.as_str()), (42, 1, 2, "Hello", 1700000000, "map"));
    }

    #[test]
    fn validate_ticket_layout() {
        let mut d = vec![0u8; 24];
        d[..8].copy_from_slice(&76561197960287930u64.to_le_bytes());
        d[8..12].copy_from_slice(&2i32.to_le_bytes());
        d[16..24].copy_from_slice(&76561197960287931u64.to_le_bytes());
        assert_eq!(
            decode_event(143, &d),
            Some(Event::ValidateAuthTicket { steam_id: 76561197960287930, response: AuthResponse::NoLicenseOrExpired, owner_steam_id: 76561197960287931 })
        );
    }
}
