use crate::config::LaunchConfig;
use crate::game::{Game, PlayerSlot, TABLE_CLIENT_LUA_FILES, TABLE_NETWORKSTRING, TABLE_USERINFO};
use crate::net::{Inbound, NetHandle};
use crate::query::QueryState;
use crate::session::{ClientEvent, SIGNON_CONNECTED, SIGNON_FULL, SIGNON_NEW, SIGNON_PRESPAWN, SIGNON_SPAWN};
use crossbeam_channel::Receiver;
use cvar::{flags, Registry};
use gmod::engine::{EngineCmd, PlayerData, Target};
use parking_lot::{Mutex, RwLock};
use proto::connless::{self, Challenge, PROTOCOL_STEAM};
use proto::msg::{Bits, Msg};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{info, warn};

const UDP_HEADER_BYTES: f32 = 28.0;
pub const PROTOCOL_VERSION: u32 = 24;
pub const PRODUCT_VERSION: &str = "2026.04.29";
pub const ENGINE_BUILD: u32 = 10215;
pub const GMOD_VERSION_STR: &str = "2026.11.12";
pub const NETWORK_VERSION_KEYWORD: &str = "ver:261112";

pub use crate::session::Client;

struct PendingChallenge {
    server_challenge: u32,
    issued: Instant,
}

pub struct Server {
    pub cfg: LaunchConfig,
    pub cvars: Registry,
    pub net: NetHandle,
    pub inbound: Receiver<Inbound>,
    pub query: Arc<RwLock<QueryState>>,
    pub clients: Vec<Option<Client>>,
    pub map: String,
    pub tick: u64,
    pub steam_id: u64,
    pending: HashMap<SocketAddr, PendingChallenge>,
    pub console_rx: Receiver<String>,
    pub quit: bool,
    empty_ticks: u64,
    pub fixture: Option<crate::fixture::SignonFixture>,
    pub static_decals: Vec<Msg>,
    pub lua_archive_written: Option<String>,
    lua_archive_gen: u64,
    pub map_md5: [u8; 16],
    pub spawn_count: i32,
    pub net_tick: i32,
    pub frame_time: f32,
    pub next_user_id: i32,
    pub game: Arc<Mutex<Game>>,
    pub player_template: Option<world::Ent>,
    pub lua: Option<gmod::Runtime>,
    pub vfs: Arc<vfs::Vfs>,
    pub start: Instant,
    pub lua_synced: (usize, usize),
    pub lua_packs: Vec<(String, Vec<u8>)>,
    pub nopack_ids: std::collections::HashSet<String>,
    pub clrefresh: crate::clrefresh::ClientRefresh,
    pub game_desc: Option<String>,
    pub gc_pause_applied: i32,
    pub perf: (f64, f64, u64),
    pub table_cache: Mutex<Vec<Option<((u64, usize), Msg)>>>,
    pub phase: [f64; 4],
    pub pdetail: [f64; 16],
    pub fphase: [f64; 4],
    pub mapstate: Option<crate::mapents::MapState>,
    pub voice: crate::voice::VoiceState,
    pub netprof_base: std::collections::HashMap<usize, [u64; 4]>,
    pub netguard: crate::netguard::NetGuard,
    pub ac: crate::acoustics::AcState,
    pub voicefx: Option<crate::voicefx::Worker>,
    pub auto_workshop: Vec<u64>,
    pub netprof_t0: std::time::Instant,
    cmd_cv: Option<(u64, CmdCv)>,
    cmd_fns: Option<(u64, mlua::Function, mlua::Function, usize)>,
    near_buf: Vec<movement::Solid>,
    pub pas_cache: std::cell::RefCell<Vec<([f32; 3], i32)>>,
    pub pas_cm: std::cell::Cell<usize>,
    pub cvar_changes: Arc<parking_lot::Mutex<Vec<String>>>,
    pub rcon_rx: Option<Receiver<crate::rcon::RconRequest>>,
    pub bans: crate::bans::BanStore,
    pub aliases: HashMap<String, String>,
    pub eng: crate::engcmds::EngineState,
    pub events: crate::gameevents::EventTable,
    pub map_started: Instant,
    pub exec_depth: u32,
    pub bsp: Option<Arc<bsp::Bsp>>,
    pub luasend: crate::luasend::LuaSend,
    pub gm_meta: Mutex<Option<(String, String, Option<u64>)>>,
    pub workshop_map: Option<u64>,
    pub dl_synced: usize,
}

pub fn register_core_cvars(r: &Registry, cfg: &LaunchConfig) {
    let n = flags::NOTIFY;
    let rep = flags::REPLICATED;
    r.register("hostname", "", 0, "Hostname for server.");
    r.set("hostname", "My Garry's Mod Server");
    r.register("sv_password", "", n | flags::PROTECTED | flags::DONTRECORD, "Server password for entry into multiplayer games");
    r.register("sv_lan", "0", 0, "Server is a lan server. ( no authentication, no non-class C addresses ) Use 'hide_server' cvar to hide the server from the server browser.");
    if cfg.lan {
        r.set("sv_lan", "1");
    }
    r.register("sv_region", "-1", 0, "The region of the world to report this server in.");
    r.register("sv_gravity", "600", n | rep, "World gravity.");
    r.register("sv_cheats", "0", n | rep, "Allow cheats on server");
    {
        let reg = r.clone();
        r.add_callback(
            "sv_cheats",
            "lemni_revert_cheats",
            std::sync::Arc::new(move |_, _, new| {
                if cvar::parse_float(new) == 0.0 {
                    for v in reg.with_flag(flags::CHEAT) {
                        reg.set(&v.name, &v.default);
                    }
                }
            }),
        );
    }
    r.register("sv_maxrate", "0", rep, "Max bandwidth rate allowed on server, 0 == unlimited");
    r.register("sv_minrate", "5000", rep, "Min bandwidth rate allowed on server, 0 == unlimited");
    r.register_bounded("sv_defaultdeployspeed", "4", rep, "", Some(0.1), Some(10.0));
    r.register_bounded("net_reliable_pipeline", "8", 0, "Reliable chunks allowed in flight per stream once a transfer's first chunk is acknowledged (1 = stock Source behaviour, one chunk per round trip).", Some(1.0), Some(15.0));
    r.register("net_signon_rate", "8388608", 0, "Send rate (bytes/sec) used while a client is still signing on (map data, string tables, clientside Lua) as long as it shows no packet loss; 0 uses the client's rate like stock.");
    r.register_bounded("net_reliable_burst", "8", 0, "Extra reliable-only packets a client may receive per tick while it has pending reliable data, within its rate (0 = stock, one packet per tick).", Some(0.0), Some(32.0));
    r.register("sv_maxupdaterate", "66", rep, "Maximum updates per second that the server will allow");
    r.register("sv_minupdaterate", "10", rep, "Minimum updates per second that the server will allow");
    r.register("sv_client_min_interp_ratio", "1", rep, "This can be used to limit the value of cl_interp_ratio for connected clients (only while they are connected).");
    r.register("sv_client_max_interp_ratio", "5", rep, "This can be used to limit the value of cl_interp_ratio for connected clients (only while they are connected). If sv_client_min_interp_ratio is -1, then this cvar has no effect.");
    r.register("sv_unlag", "1", 0, "Enables player lag compensation");
    r.register("sv_maxunlag", "1.0", 0, "Maximum lag compensation in seconds");
    r.register("sv_lagflushbonecache", "1", 0, "Flushes entity bone cache on lag compensation");
    r.register("sv_showlagcompensation", "0", flags::CHEAT, "Show lag compensated hitboxes whenever a player is lag compensated.");
    r.register("sv_showlagcompensation_duration", "4.0", flags::CHEAT, "Duration to show lag-compensated hitboxes");
    r.register("sv_lagcompensationforcerestore", "1", flags::CHEAT, "Don't test validity of a lag comp restore, just do it.");
    r.register("sv_unlag_fixstuck", "0", 0, "Disallow backtracking a player for lag compensation if it will cause them to become stuck");
    r.register("sv_lagpushticks", "0", 0, "Push computed lag compensation amount by this many ticks.");
    r.register("sv_lagcompensateself", "0", flags::CHEAT, "Player can lag compensate themselves.");
    r.register("sv_unlag_debug", "0", 0, "");
    r.register("mp_slammoveyaw", "0", rep, "Force movement yaw along an animation path.");
    r.register("sv_maxcmdrate", "66", rep, "If sv_mincmdrate is > 0, this sets the maximum value for cl_cmdrate.");
    r.register("sv_mincmdrate", "10", rep, "This sets the minimum value for cl_cmdrate. 0 == unlimited.");
    r.register("sv_allowupload", "1", rep, "Allow clients to upload customizations files");
    r.register("sv_allowdownload", "1", rep, "Allow clients to download files");
    r.register("sv_downloadurl", "", rep, "Location from which clients can download missing files");
    r.register("sv_loadingurl", "", rep, "URL to show on the loading screen");
    r.register("sv_visiblemaxplayers", "-1", 0, "Overrides the max players reported to prospective clients");
    r.register("sv_hibernate_think", "0", 0, "Run Think while hibernating");
    r.register("rcon_password", "", flags::DONTRECORD, "remote console password.");
    r.register("gamemode", "sandbox", n | rep, "The current gamemode");
    r.register("sv_tags", "", 0, "Server tags.");
    r.register("sv_location", "", 0, "Server location tag reported to the server browser (two letter country code).");
    r.register("sv_friction", "8", n | rep, "World friction.");
    r.register("sv_stopspeed", "10", n | rep, "Minimum stopping speed when on ground.");
    r.register("sv_accelerate", "10", n | rep, "");
    r.register("sv_airaccelerate", "10", n | rep, "");
    r.register("sv_maxvelocity", "3500", rep, "Maximum speed any ballistically moving object is allowed to attain per axis.");
    r.register("sv_stepsize", "18", n | rep, "");
    r.register("sv_sticktoground", "1", n | rep, "Fixes flying up in the air off of slopes.");
    r.register("sv_noclipspeed", "5", n | rep, "");
    r.register("sv_noclipaccelerate", "5", n | rep, "");
    r.register("sv_clockcorrection_msecs", "60", n, "");
    r.register("sv_maxspeed", "320", n | rep, "");
    r.register("sv_specspeed", "3", n | rep, "");
    r.register("sv_specaccelerate", "5", n | rep, "");
    r.register("sv_specnoclip", "1", n | rep, "");
    r.register("sv_allow_point_servercommand", "official", 0, "Allow use of point_servercommand entities in map. Potentially dangerous for untrusted maps.");
    for (k, v) in [("physgun_timeToArrive", "0.05"), ("physgun_timeToArriveRagdoll", "0.1"), ("physgun_maxSpeed", "5000"), ("physgun_maxAngular", "5000"), ("physgun_maxAngularDamping", "10000"), ("physgun_DampingFactor", "0.8"), ("physgun_teleportDistance", "0"), ("physgun_maxrange", "4096"), ("physgun_limited", "0")] {
        r.register(k, v, 0, "");
    }
    r.register("ai_serverragdolls", "0", 0, "");
    r.register("ai_force_serverside_ragdoll", "0", 0, "");
    r.register("g_ragdoll_maxcount", "8", 0, "Maximum amount of ragdoll 'gibs' allowed to exist at the same time.");
    r.register("g_ragdoll_important_maxcount", "2", 0, "");
    r.register("g_debug_ragdoll_removal", "0", 0, "");
    r.register("sv_max_usercmd_move_magnitude", "10000", 0, "Maximum move magnitude that can be requested by client.");
    r.register("sbox_noclip", "1", n | rep, "");
    r.register("sv_voiceenable", "1", n, "");
    r.register_command("lua_refresh_file", 0, "Manually refresh a serverside Lua script, as if it was auto refreshed by editing it.", std::sync::Arc::new(|_: &cvar::CommandContext, _: &[String]| {}));
    r.register("lemni_perf", "0", 0, "Print a per-subsystem frame time breakdown every 10 seconds.");
    r.register("sv_rcon_maxfailures", "10", 0, "Max number of times a user can fail rcon authentication before being banned");
    r.register("sv_rcon_minfailures", "5", 0, "Number of times a user can fail rcon authentication in sv_rcon_minfailuretime before being banned");
    r.register("sv_rcon_minfailuretime", "30", 0, "Number of seconds to track failed rcon authentications");
    r.register("sv_rcon_banpenalty", "0", 0, "Number of minutes to ban users who fail rcon authentication");
    r.register("sv_rcon_log", "1", 0, "Enable/disable rcon logging.");
    r.register("sv_rcon_maxpacketbans", "1", 0, "Ban IPs for sending RCON packets exceeding the value specified in sv_rcon_maxpacketsize");
    r.register("sv_rcon_maxpacketsize", "1024", 0, "The maximum number of bytes to allow in a command packet");
    r.register("sv_rcon_whitelist_address", "", 0, "When set, rcon failed authentications will never ban this address, e.g. '127.0.0.1'");
    r.register("sv_ban_evasion_detection", "1", 0, "Reject and ban accounts that share a banned player's family-sharing owner, client fingerprint or (with sv_ban_link_ip) address");
    r.register("sv_ban_link_identities", "1", 0, "banid also bans the player's known family-sharing owner and client fingerprints");
    r.register("sv_ban_link_ip", "1", 0, "banid also bans the player's last known address for the same duration (connections only, server stays visible)");
    r.register("sv_rcon_maxconnections", "32", 0, "Maximum simultaneous rcon connections");
    r.register("sv_rcon_maxconnections_perip", "4", 0, "Maximum simultaneous rcon connections from one address");
    r.register("sv_rcon_authtimeout", "10", 0, "Seconds an rcon connection may stay open before authenticating");
    r.register("sv_rcon_idletimeout", "600", 0, "Seconds an authenticated rcon connection may stay idle");
    r.register("sv_use_steam_voice", "1", rep, "Enable/disable using Steam Voice instead of the old voice codec.");
    r.register("sv_voice_immediate", "1", 0, "Relay voice packets immediately instead of on the next tick.");
    r.register("sv_alltalk", "0", n, "Players can hear all other players, no team restrictions");
    r.register("sv_voicecodec", "", 0, "Voice codec sent to clients (empty = stock Steam voice, vaudio_opus, vaudio_speex).");
    r.register("sv_voicequality", "3", 0, "Voice quality hint sent with the codec.");
    r.register("sv_voice_maxrate", "16000", 0, "Max voice bytes per second per talker.");
}

impl Server {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cfg: LaunchConfig,
        cvars: Registry,
        net: NetHandle,
        inbound: Receiver<Inbound>,
        query: Arc<RwLock<QueryState>>,
        console_rx: Receiver<String>,
        tables: Arc<sendtable::Registry>,
        vfs: Arc<vfs::Vfs>,
    ) -> Self {
        let max = cfg.max_players as usize;
        let bans = crate::bans::BanStore::load(&cfg.game_dir.join("data").join("lemni").join("bans.db"));
        let steam_id = 0x0140_0000_0000_0000u64 | (rand::random::<u32>() as u64);
        let cvar_changes: Arc<parking_lot::Mutex<Vec<String>>> = Arc::new(parking_lot::Mutex::new(Vec::new()));
        {
            let q = cvar_changes.clone();
            cvars.add_global_callback(Arc::new(move |name: &str, _old: &str, _new: &str| q.lock().push(name.to_string())));
        }
        Self {
            cfg,
            cvars,
            net,
            inbound,
            query,
            clients: (0..max).map(|_| None).collect(),
            map: String::new(),
            tick: 0,
            steam_id,
            pending: HashMap::new(),
            console_rx,
            quit: false,
            empty_ticks: 0,
            fixture: None,
            static_decals: Vec::new(),
            lua_archive_written: None,
            lua_archive_gen: 0,
            map_md5: [0; 16],
            spawn_count: 0,
            net_tick: 1,
            frame_time: 0.0,
            next_user_id: 1,
            game: Arc::new(Mutex::new(Game::new(world::World::new(tables), max))),
            player_template: None,
            lua: None,
            vfs,
            start: Instant::now(),
            lua_synced: (0, 0),
            lua_packs: Vec::new(),
            nopack_ids: Default::default(),
            clrefresh: crate::clrefresh::ClientRefresh::start(),
            game_desc: None,
            gc_pause_applied: 0,
            perf: (0.0, 0.0, 0),
            table_cache: Mutex::new(Vec::new()),
            phase: [0.0; 4],
            pdetail: [0.0; 16],
            fphase: [0.0; 4],
            mapstate: None,
            voice: Default::default(),
            netprof_base: Default::default(),
            netguard: Default::default(),
            ac: Default::default(),
            voicefx: None,
            auto_workshop: Vec::new(),
            netprof_t0: std::time::Instant::now(),
            cmd_cv: None,
            cmd_fns: None,
            near_buf: Vec::new(),
            pas_cache: Default::default(),
            pas_cm: Default::default(),
            cvar_changes,
            rcon_rx: None,
            bans,
            aliases: HashMap::new(),
            eng: crate::engcmds::EngineState { air_density: 2.0, pure: -1, ..Default::default() },
            events: Default::default(),
            map_started: Instant::now(),
            exec_depth: 0,
            bsp: None,
            luasend: crate::luasend::LuaSend::new(max),
            gm_meta: Mutex::new(None),
            workshop_map: None,
            dl_synced: usize::MAX,
        }
    }

    pub fn player_count(&self) -> usize {
        self.clients.iter().filter(|c| c.is_some()).count()
    }

    pub fn refresh_query(&self) {
        let mut q = self.query.write();
        let gm = self.cvars.string("gamemode");
        let visible = self.cvars.int("sv_visiblemaxplayers");
        q.info.name = self.cvars.string("hostname");
        q.info.map = self.map.clone();
        q.info.game = self.game_desc.clone().or_else(|| self.lua_gamemode_title()).unwrap_or_else(|| title_case(&gm));
        q.info.players = self.player_count().min(255) as u8;
        q.info.max_players = if visible > 0 { visible as u8 } else { self.cfg.max_players.min(255) as u8 };
        q.info.password = !self.cvars.string("sv_password").is_empty();
        q.info.version = PRODUCT_VERSION.into();
        q.info.port = self.cfg.port;
        q.info.steam_id = self.steam_id;
        q.info.keywords = self.server_tags(&gm);
        q.players = self.query_players();
        q.rules = self
            .cvars
            .with_flag(flags::NOTIFY)
            .into_iter()
            .map(|v| {
                let val = if v.flags & flags::PROTECTED != 0 { if v.value.is_empty() { "0".into() } else { "1".into() } } else { v.value };
                (v.name, val)
            })
            .collect();
        q.rules.sort_by_key(|r| r.0.to_ascii_lowercase());
    }

    pub fn query_players(&self) -> Vec<a2s::PlayerEntry> {
        let g = self.game.lock();
        self.clients
            .iter()
            .flatten()
            .map(|c| {
                let score = g.players.get(c.slot).and_then(|p| p.as_ref()).map(|p| p.frags).unwrap_or(0);
                a2s::PlayerEntry { name: c.name.clone(), score, duration: c.connected_at.elapsed().as_secs_f32() }
            })
            .collect()
    }

    pub fn gamemode_meta(&self, gm: &str) -> (String, Option<u64>) {
        let mut cache = self.gm_meta.lock();
        if let Some((name, cat, ws)) = cache.as_ref() {
            if name == gm {
                return (cat.clone(), *ws);
            }
        }
        let path = format!("gamemodes/{gm}/{gm}.txt");
        let cat = self
            .vfs
            .read(&path, vfs::PathId::Game)
            .and_then(|d| match gmod::kv::parse(&String::from_utf8_lossy(&d), false) {
                Some((_, gmod::kv::KvValue::Block(items))) => items.into_iter().find(|(k, _)| k.eq_ignore_ascii_case("category")).and_then(|(_, v)| match v {
                    gmod::kv::KvValue::Str(s) => Some(s.trim().to_ascii_lowercase()),
                    _ => None,
                }),
                _ => None,
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "other".to_string());
        let ws = self.vfs.workshop_id_of(&path, vfs::PathId::Game);
        *cache = Some((gm.to_string(), cat.clone(), ws));
        (cat, ws)
    }

    pub fn server_tags(&self, gm: &str) -> String {
        let (cat, ws) = self.gamemode_meta(gm);
        let mut t = String::new();
        let extra = self.cvars.string("sv_tags");
        t.push_str(extra.trim());
        t.push(' ');
        t.push_str(&format!("gm:{gm}"));
        if let Some(ws) = ws {
            t.push_str(&format!(" gmws:{ws}"));
        }
        t.push_str(&format!(" gmc:{cat}"));
        let loc = self.cvars.string("sv_location");
        if !loc.trim().is_empty() {
            t.push_str(&format!(" loc:{}", loc.trim()));
        }
        t.push(' ');
        t.push_str(NETWORK_VERSION_KEYWORD);
        t
    }

    pub fn workshop_auto_downloads(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        let gm = self.cvars.string("gamemode");
        if let Some(ws) = self.gamemode_meta(&gm).1 {
            out.push(("gamemode", format!("{ws}.gma")));
        }
        let ws_map = self.workshop_map.or_else(|| self.vfs.workshop_id_of(&format!("maps/{}.bsp", self.map), vfs::PathId::Game));
        if let Some(ws) = ws_map {
            out.push(("map", format!("{ws}.gma")));
        }
        out
    }

    fn update_game_description(&mut self) {
        let Some(rt) = &self.lua else { return };
        let r = rt.hook_call("GetGameDescription", ());
        let d = r.into_iter().next().and_then(|v| match v {
            mlua::Value::String(s) => s.to_str().ok().map(|s| s.to_string()),
            _ => None,
        });
        if d != self.game_desc {
            self.game_desc = d;
            self.refresh_query();
        }
    }

    fn lua_gamemode_title(&self) -> Option<String> {
        let rt = self.lua.as_ref()?;
        let gm: mlua::Table = rt.lua.globals().get("GAMEMODE").ok()?;
        gm.get::<String>("Name").ok().filter(|s| !s.is_empty())
    }

    pub fn handle_connectionless(&mut self, from: SocketAddr, data: &[u8]) {
        match data.get(4) {
            Some(&connless::A2S_GETCHALLENGE) => {
                let Ok(q) = connless::parse_get_challenge(data) else { return };
                if self.pending.len() > 16384 {
                    self.pending.retain(|_, p| p.issued.elapsed() < Duration::from_secs(10));
                }
                let server_challenge = match self.pending.get(&from) {
                    Some(p) if p.issued.elapsed() < Duration::from_secs(20) => p.server_challenge,
                    _ => {
                        let c = rand::random::<u32>() | 1;
                        self.pending.insert(from, PendingChallenge { server_challenge: c, issued: Instant::now() });
                        c
                    }
                };
                let resp = connless::encode_challenge(&Challenge {
                    server_challenge,
                    client_challenge: q.client_challenge,
                    auth_protocol: PROTOCOL_STEAM,
                    server_steam_id: self.steam_id,
                    secure: crate::steam::secure(),
                });
                self.net.send(from, &resp);
            }
            Some(&connless::C2S_CONNECT) => self.handle_connect(from, data),
            _ => {}
        }
    }

    fn reject(&self, to: SocketAddr, client_challenge: u32, reason: &str) {
        info!("rejecting {to}: {reason}");
        self.net.send(to, &connless::encode_reject(client_challenge, reason));
    }

    fn handle_connect(&mut self, from: SocketAddr, data: &[u8]) {
        let c = match connless::parse_connect(data) {
            Ok(c) => c,
            Err(e) => {
                warn!("bad connect from {from}: {e}");
                return;
            }
        };
        if self.clients.iter().flatten().any(|cl| cl.addr == from && cl.challenge == c.server_challenge && cl.signon < crate::session::SIGNON_FULL) {
            self.net.send(from, &connless::encode_connection(c.client_challenge));
            return;
        }
        let Some(p) = self.pending.get(&from) else {
            self.reject(from, c.client_challenge, "#GameUI_ServerRejectBadChallenge");
            return;
        };
        if p.server_challenge != c.server_challenge || p.issued.elapsed() > Duration::from_secs(30) {
            self.reject(from, c.client_challenge, "#GameUI_ServerRejectBadChallenge");
            return;
        }
        if c.protocol != PROTOCOL_VERSION {
            self.reject(from, c.client_challenge, &format!("Server uses protocol version {PROTOCOL_VERSION}"));
            return;
        }
        let pw = self.cvars.string("sv_password");
        if let Some(rt) = &self.lua {
            let r = rt.hook_call("CheckPassword", (c.steam_id.to_string(), from.to_string(), pw.clone(), c.password.clone(), c.name.clone()));
            let mut it = r.into_iter();
            if let Some(mlua::Value::Boolean(false)) = it.next() {
                let reason = it.next().and_then(|v| v.as_string().map(|s| s.to_string_lossy())).unwrap_or_else(|| "#GameUI_ServerRejectBadPassword".into());
                self.reject(from, c.client_challenge, &reason);
                return;
            }
        }
        if !pw.is_empty() && pw != c.password {
            self.reject(from, c.client_challenge, "#GameUI_ServerRejectBadPassword");
            return;
        }
        if let Some(reason) = self.check_connect_ban(c.steam_id, from.ip(), &c.name) {
            self.reject(from, c.client_challenge, &reason);
            return;
        }
        if let Some(slot) = self.clients.iter().flatten().find(|cl| cl.addr == from).map(|c| c.slot) {
            self.drop_client(slot, "reconnecting");
        }
        let Some(slot) = self.clients.iter().position(|c| c.is_none()) else {
            self.reject(from, c.client_challenge, "#Valve_Reject_Server_Full");
            return;
        };
        let lan_id = match crate::steam::begin_auth(self, slot, from, &c) {
            Ok(l) => l,
            Err(reason) => {
                self.reject(from, c.client_challenge, &reason);
                return;
            }
        };
        let mut c = c;
        if lan_id {
            c.steam_id = steam::LAN_ID;
        }
        self.pending.remove(&from);
        info!("client \"{}\" connected from {from} slot {slot} steamid {}", c.name, c.steam_id);
        if crate::settings::get().console_show_ip {
            crate::conln!("Client \"{}\" connected ({from}).", c.name);
        } else {
            crate::conln!("Client \"{}\" connected.", c.name);
        }
        self.eng.connects += 1;
        let new_uid = {
            let mut g = self.game.lock();
            let u = g.next_user_id;
            g.next_user_id += 1;
            u
        };
        if lan_id {
            crate::conln!("S3: Client connected with invalid ticket: UserID: {:x}", new_uid);
        }
        self.log_printf(&format!("\"{}<{}><STEAM_ID_PENDING><>\" connected, address \"{}\"", c.name, new_uid, from));
        let mut client = Client::new(slot, from, c.name.clone(), c.steam_id, c.server_challenge);
        client.user_id = new_uid;
        let pd = PlayerData {
            index: slot as u32 + 1,
            user_id: client.user_id,
            name: c.name.clone(),
            steam_id64: c.steam_id,
            address: crate::net::display_addr(&from),
            bot: false,
            ping: 0,
            connect_time: self.start.elapsed().as_secs_f64(),
            signon: 0,
            authed: false,
            owner_steam_id64: 0,
            loss: 0.0,
            timeout: 0.0,
        };
        self.game.lock().players[slot] = Some(PlayerSlot::new(pd));
        gmod::userinfo_changed(slot + 1);
        self.clients[slot] = Some(client);
        gmod::set_net_listeners(true);
        self.update_userinfo(slot);
        self.net.send(from, &connless::encode_connection(c.client_challenge));
        if let Some(rt) = &self.lua {
            use gmod::EventValue as Ev;
            let nid = crate::userinfo::steam_guid(c.steam_id);
            let uid = self.clients[slot].as_ref().map(|c| c.user_id).unwrap_or(0) as i64;
            rt.fire_game_event("player_connect", &[("name", Ev::Str(c.name.clone())), ("index", Ev::Int(slot as i64)), ("userid", Ev::Int(uid)), ("networkid", Ev::Str(nid.clone())), ("address", Ev::Str(crate::net::display_addr(&from))), ("bot", Ev::Int(0))]);
            rt.fire_game_event("player_connect_client", &[("name", Ev::Str(c.name.clone())), ("index", Ev::Int(slot as i64)), ("userid", Ev::Int(uid)), ("networkid", Ev::Str(nid.clone())), ("bot", Ev::Int(0))]);
            rt.fire_game_event("player_info", &[("name", Ev::Str(c.name.clone())), ("index", Ev::Int(slot as i64)), ("userid", Ev::Int(uid)), ("friendsid", Ev::Int(if c.steam_id == steam::LAN_ID { 0 } else { (c.steam_id & 0xffff_ffff) as i64 })), ("networkid", Ev::Str(nid)), ("bot", Ev::Bool(false))]);
            rt.hook_call("PlayerConnect", (c.name.clone(), crate::net::display_addr(&from)));
        }
        self.refresh_query();
    }

    pub fn drop_client(&mut self, slot: usize, reason: &str) {
        let Some(c) = self.clients[slot].take() else {
            self.drop_bot(slot, reason);
            return;
        };
        info!("{} disconnected ({reason})", c.name);
        self.log_printf(&format!("\"{}<{}><{}><>\" disconnected (reason \"{}\")", c.name, c.user_id, steam::render_steam2(c.steam_id), reason));
        crate::steam::end_auth(slot);
        self.voice_forget(slot);
        self.net_rate_forget(slot);
        if let Some(rt) = &self.lua {
            use gmod::EventValue as Ev;
            rt.fire_game_event("player_disconnect", &[("userid", Ev::Int(c.user_id as i64)), ("reason", Ev::Str(reason.to_string())), ("name", Ev::Str(c.name.clone())), ("networkid", Ev::Str(crate::userinfo::steam_guid(c.steam_id))), ("bot", Ev::Int(0))]);
        }
        if c.signon >= SIGNON_SPAWN {
            if let Some(rt) = &self.lua {
                let ply = rt.entity_value(slot as u32 + 1);
                rt.hook_call("PlayerDisconnected", ply);
            }
            self.fire_player_removed(slot);
        }
        crate::conln!("Dropped {} ({}) from server ({})", c.name, c.steam_id, reason);
        self.remove_player_entity(slot);
        {
            let mut g = self.game.lock();
            g.players[slot] = None;
            gmod::userinfo_changed(slot + 1);
        }
        self.update_userinfo(slot);
        self.refresh_query();
    }

    pub fn handle_netchan(&mut self, from: SocketAddr, data: &[u8]) {
        let Some(slot) = self.clients.iter().position(|c| c.as_ref().is_some_and(|c| c.addr == from)) else { return };
        let mut data = data.to_vec();
        if proto::classify(&data) == Some(proto::PacketKind::Compressed) {
            match proto::lzss::decompress(&data[4..], 1 << 22) {
                Ok(d) => data = d,
                Err(_) => return,
            }
        }
        let (events, convars) = {
            let c = self.clients[slot].as_mut().unwrap();
            if let Err(e) = c.process_packet(&data) {
                tracing::debug!("netchan from {from}: {e}");
                return;
            }
            let changed = std::mem::take(&mut c.userinfo_dirty);
            (std::mem::take(&mut c.pending_events), if changed { Some((c.userinfo.clone(), c.name.clone())) } else { None })
        };
        if let Some((convars, name)) = convars {
            let mut g = self.game.lock();
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.convars = convars;
                p.data.name = name;
            }
            gmod::userinfo_changed(slot + 1);
        }
        for ev in events {
            self.handle_client_event(slot, ev);
        }
    }

    fn server_info(&self, slot: usize) -> proto::msg::ServerInfo {
        proto::msg::ServerInfo {
            protocol: PROTOCOL_VERSION as i16,
            server_count: self.spawn_count,
            is_hltv: false,
            is_dedicated: true,
            client_crc: u32::MAX,
            max_classes: 250,
            map_md5: self.map_md5,
            player_slot: slot as u8,
            max_clients: self.cfg.max_players.min(255) as u8,
            tick_interval: self.cfg.interval(),
            os: if cfg!(windows) { b'w' } else { b'l' },
            game_dir: "garrysmod".into(),
            map_name: self.map.clone(),
            sky_name: self.cvars.string("sv_skyname"),
            host_name: self.cvars.string("hostname"),
            loading_url: self.cvars.string("sv_loadingurl"),
            gamemode: self.cvars.string("gamemode"),
            max_players_visible: self.cvars.int("sv_visiblemaxplayers").clamp(-1, i16::MAX as i32) as i16,
        }
    }

    fn tick_msg(&self) -> Msg {
        let ft = (self.frame_time * 100_000.0).clamp(0.0, 65535.0) as u16;
        Msg::Tick { tick: self.net_tick, frametime: ft, frametime_stddev: 0 }
    }

    fn banner(&self) -> String {
        let gm = self.cvars.string("gamemode");
        format!(
            "
{}
Gamemode: {} ({})
Map: {}
Players: {} / {}
Build: {} ({})
Server Number: {}
0

",
            self.cvars.string("hostname"),
            self.lua_gamemode_title().unwrap_or_else(|| title_case(&gm)),
            gm,
            self.map,
            self.player_count(),
            self.cfg.max_players,
            GMOD_VERSION_STR,
            ENGINE_BUILD,
            self.spawn_count
        )
    }

    pub fn compute_static_decals(&mut self, list: &[([f32; 3], String, bool)]) {
        let g = self.game.lock();
        let mut out = Vec::with_capacity(list.len());
        for (origin, tex, low) in list {
            let n = tex.to_ascii_lowercase().replace('\\', "/");
            let Some(decal) = g.tables.tables.get(crate::sound::TABLE_DECALPRECACHE).and_then(|t| t.find(&n)) else { continue };
            let start = [origin[0] - 5.0, origin[1] - 5.0, origin[2] - 5.0];
            let end = [origin[0] + 5.0, origin[1] + 5.0, origin[2] + 5.0];
            let mut filter: Vec<u32> = Vec::new();
            let mut hit_ent = 0usize;
            for _ in 0..32 {
                let q = gmod::engine::TraceQuery { start, end, mins: [0.0; 3], maxs: [0.0; 3], mask: 0x200400B, filter: filter.clone(), ignore_world: false, world_only: false, collision_group: 0 };
                let tr = crate::trace::trace(&g, &q);
                if tr.entity <= 0 || tr.fraction >= 1.0 && !tr.startsolid {
                    break;
                }
                let idx = tr.entity as usize;
                let cls = g.classname(idx);
                let ignored = cls.starts_with("weapon_") || cls.starts_with("item_") || cls.starts_with("npc_") || matches!(cls.as_str(), "prop_ragdoll" | "prop_dynamic" | "prop_static" | "prop_physics");
                let brush = g.world.model_index(idx).filter(|mi| *mi > 0).and_then(|mi| g.tables.tables.get(crate::game::TABLE_MODELPRECACHE).and_then(|t| t.get(mi as usize))).is_some_and(|e| e.string.starts_with('*'));
                if ignored || !brush {
                    filter.push(idx as u32);
                    continue;
                }
                hit_ent = idx;
                break;
            }
            if hit_ent == 0 {
                out.push(Msg::BspDecal { pos: *origin, decal: decal as u32, entity: None, low_priority: *low });
            } else {
                let mi = g.world.model_index(hit_ent).unwrap_or(0);
                if mi == 0 {
                    continue;
                }
                let pos = crate::game::world_to_local(*origin, crate::vehicle::abs_origin(&g.world, hit_ent), g.abs_angles(hit_ent));
                out.push(Msg::BspDecal { pos, decal: decal as u32, entity: Some((hit_ent as u32, mi as u32)), low_priority: *low });
            }
        }
        drop(g);
        self.static_decals = out;
    }

    pub fn load_fixture_tables(&mut self) {
        let Some(fx) = &self.fixture else { return };
        let mut g = self.game.lock();
        g.tables = stringtable::Container::default();
        for m in fx.blocks.iter().flatten() {
            match m {
                Msg::CreateStringTable(c) => {
                    let id = g.tables.tables.len();
                    match stringtable::StringTable::from_create(id, c) {
                        Ok(t) => g.tables.tables.push(t),
                        Err(e) => {
                            warn!("fixture table {} failed: {e}", c.name);
                            g.tables.tables.push(stringtable::StringTable::new(id, &c.name, 1 << c.max_entries_log2, c.userdata_fixed));
                        }
                    }
                }
                Msg::VoiceInit { codec, quality } => info!("stock voice init: codec {:?} quality {}", codec, quality),
                Msg::UpdateStringTable { table_id, changed, data } => {
                    if *table_id as usize == TABLE_USERINFO {
                        continue;
                    }
                    if let Some(t) = g.tables.tables.get_mut(*table_id as usize) {
                        let _ = t.parse_update(&mut data.reader(), *changed as usize);
                    }
                }
                _ => {}
            }
        }
        if let Some(t) = g.tables.tables.get_mut(crate::game::TABLE_SOUNDPRECACHE) {
            t.truncate(3);
        }
        if let Some(t) = g.tables.tables.get_mut(crate::sound::TABLE_DECALPRECACHE) {
            t.truncate(213);
        }
        let max = self.cfg.max_players as usize;
        if let Some(t) = g.tables.tables.get_mut(TABLE_USERINFO) {
            *t = stringtable::StringTable::new(TABLE_USERINFO, "userinfo", 256, None);
            for i in 0..max {
                let _ = t.add(&i.to_string(), None, 0);
            }
        }
        let hw = g.world.high_water;
        for idx in 0..hw {
            g.ensure_baseline(idx);
        }
        info!("loaded {} string tables", g.tables.tables.len());
    }

    pub fn register_sky_downloads(&self) {
        let Some(rt) = &self.lua else { return };
        let sky = self.cvars.string("sv_skyname");
        let mut skies = vec![sky.as_str()];
        if let Some(map) = self.mapstate.as_ref() {
            for ent in map.ents.iter().filter(|ent| ent.classname == "skybox_swapper") {
                skies.extend(ent.kv.iter().filter(|(k, _)| k.eq_ignore_ascii_case("skyboxname")).map(|(_, v)| v.as_str()));
            }
        }
        skies.sort_unstable();
        skies.dedup();
        let custom = |path: &str| {
            download_allowed(path) && self.vfs.locate(path, vfs::PathId::Game).is_some_and(|(mount, _)| {
                matches!(mount.tag, vfs::Tag::Addon | vfs::Tag::Download)
                    || mount.tag == vfs::Tag::Base && matches!(mount.source, vfs::Source::Dir(_))
            })
        };
        let mut files = Vec::new();
        for sky in skies.into_iter().filter(|sky| !sky.is_empty()) {
            for suffix in ["", "_hdr"] {
                for face in ["bk", "dn", "ft", "lf", "rt", "up"] {
                    let name = format!("skybox/{sky}{suffix}{face}");
                    let material = format!("materials/{name}.vmt");
                    if custom(&material) {
                        for texture in crate::matsys::vmt_textures(&self.vfs, &name) {
                            let path = format!("materials/{texture}.vtf");
                            if custom(&path) {
                                files.push(path);
                            }
                        }
                        files.push(material);
                    }
                }
            }
        }
        let mut sh = rt.shared.lock();
        for file in files {
            sh.ext.add_download(&file);
        }
    }

    pub fn sync_lua_tables(&mut self) {
        let Some(rt) = &self.lua else { return };
        {
            let sh = rt.shared.lock();
            if (sh.net_strings.len(), sh.cs_files.len()) == self.lua_synced && sh.ext.downloads.len() == self.dl_synced {
                return;
            }
        }
        let (net_strings, cs_files, dl_count) = {
            let sh = rt.shared.lock();
            (sh.net_strings.clone(), sh.cs_files.clone(), sh.ext.downloads.len())
        };
        self.dl_synced = dl_count;
        let auto_dl = self.workshop_auto_downloads();
        let Some(rt) = &self.lua else { return };
        let mut g = self.game.lock();
        let tick = g.next_stamp();
        if self.lua_synced == (0, 0) {
            self.clrefresh.reset_manifest();
            g.lua_plain = None;
            if let Some(t) = g.tables.tables.get_mut(0) {
                let (max, fixed, filenames, name) = (t.max_entries(), t.userdata_fixed, t.filenames, t.name.clone());
                *t = stringtable::StringTable::new(0, &name, max, fixed);
                t.filenames = filenames;
                if !self.map.is_empty() {
                    let _ = t.add(&format!("maps\\{}.bsp", self.map), None, 0);
                }
            }
            if let Some(t) = g.tables.tables.get_mut(TABLE_NETWORKSTRING) {
                *t = stringtable::StringTable::new(TABLE_NETWORKSTRING, "networkstring", 4096, None);
                let _ = t.add("x", None, 0);
            }
            if let Some(t) = g.tables.tables.get_mut(TABLE_CLIENT_LUA_FILES) {
                let filenames = t.filenames;
                *t = stringtable::StringTable::new(TABLE_CLIENT_LUA_FILES, "client_lua_files", 8192, None);
                t.filenames = filenames;
                let paths = rt.shared.lock().lua_paths.iter().map(|p| format!("/{p}")).collect::<Vec<_>>().join(";");
                let _ = t.add("paths", Some(paths.into_bytes()), 0);
            }
        }
        if let Some(t) = g.tables.tables.get_mut(TABLE_NETWORKSTRING) {
            for s in net_strings.iter().skip(1) {
                let _ = t.add(s, None, tick);
            }
        }
        for (name, mats) in rt.decal_list() {
            if let Some(m) = mats.first() {
                g.decal_names.insert(name.to_ascii_lowercase(), m.clone());
            }
        }
        if let Some(t) = g.tables.tables.get_mut(0) {
            for (kind, f) in auto_dl {
                if t.find(&f).is_none() {
                    info!("Making workshop {kind} available for client download ({f})");
                    let _ = t.add(&f, None, tick);
                }
            }
            for f in rt.downloadables() {
                if t.find(&f).is_none() {
                    let _ = t.add(&f, None, tick);
                }
            }
        }
        let mut extra: Vec<String> = Vec::new();
        if self.lua_synced == (0, 0) {
            extra = self.engine_client_files(rt);
        }
        let files: Vec<String> = extra.iter().chain(cs_files.iter().skip(self.lua_synced.1)).cloned().collect();
        let hashes = self.luasend.register_files(&self.vfs, &self.cvars, &files);
        let mut rows: Vec<(String, crate::luasend::Hash)> = files.iter().zip(hashes).filter_map(|(f, h)| h.map(|h| (f.clone(), h))).collect();
        let plain_rows = rows.clone();
        let mut made_plain = false;
        if self.lua_synced == (0, 0) && self.cvars.bool("sv_lua_bundle") {
            let level = self.luasend.level(&self.cvars);
            let inputs: Vec<crate::luabundle::BundleFile> = rows.iter().filter_map(|(p, h)| self.luasend.data_of(h).map(|d| { let custom = crate::luasend::is_custom(&self.vfs, p); crate::luabundle::BundleFile { path: p.clone(), data: d, custom, chunk: crate::luasend::addon_chunk(&self.vfs, p) } })).collect();
            let t0 = Instant::now();
            let pack_dir = (self.cvars.bool("sv_allowdownload") && self.cvars.string("sv_downloadurl").trim().is_empty()).then(|| self.pack_dir());
            let key = crate::luabundle::input_key(&inputs, level, pack_dir.as_deref());
            let cache_path = self.cfg.game_dir.join("cache").join("lemni").join(format!("bundle_{key}.bin"));
            let (built, cached) = match crate::luabundle::load(&cache_path) {
                Some(b) => (Some(b), true),
                None => {
                    let b = crate::luabundle::build(&inputs, level, pack_dir.as_deref());
                    if let Some(b) = &b {
                        if let Err(e) = crate::luabundle::save(&cache_path, b) {
                            warn!("could not cache the clientside Lua bundle: {e}");
                        }
                    }
                    (b, false)
                }
            };
            if let Some(b) = built {
                let raw: usize = inputs.iter().map(|f| f.data.len()).sum();
                let entries = b.table.len();
                self.lua_packs = b.packs.clone();
                if let Some(t) = g.tables.tables.get_mut(0) {
                    for (name, data) in &b.packs {
                        if t.find(name).is_none() {
                            let _ = t.add(name, None, tick);
                        }
                        info!("clientside Lua pack {name} ({:.1} KB)", data.len() as f64 / 1024.0);
                    }
                }
                g.lua_plain = g.tables.tables.get(TABLE_CLIENT_LUA_FILES).cloned();
                made_plain = g.lua_plain.is_some();
                rows = self.luasend.insert_synthetic_all(b.table, level);
                info!("bundled {} clientside Lua files ({:.1} KB raw) into {} chunks, {} client file entries, in {:?}{}", b.bundled, raw as f64 / 1024.0, b.chunks, entries, t0.elapsed(), if cached { " (cached)" } else { "" });
            }
        }
        let fold = |s: &str| s.replace('\\', "/").to_ascii_lowercase();
        if let Some(t) = g.tables.tables.get_mut(TABLE_CLIENT_LUA_FILES) {
            let mut have: std::collections::HashMap<String, String> = t.entries.iter().map(|e| (fold(&e.string), e.string.clone())).collect();
            for (f, h) in &rows {
                match have.get(&fold(f)) {
                    Some(existing) if existing != f => continue,
                    _ => {}
                }
                have.insert(fold(f), f.clone());
                let _ = t.add(f, Some(h.to_vec()), tick);
            }
        }
        if let Some(p) = g.lua_plain.as_mut() {
            let mut have: std::collections::HashMap<String, String> = p.entries.iter().map(|e| (fold(&e.string), e.string.clone())).collect();
            for (f, h) in if made_plain { &plain_rows } else { &rows } {
                match have.get(&fold(f)) {
                    Some(existing) if existing != f => continue,
                    _ => {}
                }
                have.insert(fold(f), f.clone());
                let _ = p.add(f, Some(h.to_vec()), tick);
            }
        }
        self.lua_synced = (net_strings.len(), cs_files.len());
    }

    fn serve_download(&mut self, slot: usize, tid: u32, idx: u32) {
        let name = {
            let g = self.game.lock();
            g.tables.tables.first().and_then(|t| t.get(idx as usize)).map(|e| e.string.clone())
        };
        let data = name.as_deref().filter(|n| self.cvars.bool("sv_allowdownload") && download_allowed(n)).and_then(|n| self.download_data(n));
        let Some(c) = self.clients[slot].as_mut() else { return };
        match (name, data) {
            (Some(n), Some(d)) => {
                info!("sending {} ({} bytes, transfer {tid}) to {}", n, d.len(), c.name);
                c.chan.queue_file_id(&n, d, tid);
            }
            (n, _) => {
                info!("refused download {:?} (index {idx}) for {}", n, c.name);
                c.queue_reliable(&[Msg::File { transfer_id: tid, request: None }]);
            }
        }
    }

    fn pack_dir(&self) -> String {
        use sha2::Digest;
        let mut h = sha2::Sha256::new();
        h.update(self.cvars.string("ip").as_bytes());
        h.update(self.cvars.string("hostport").as_bytes());
        h.update(self.cfg.game_dir.to_string_lossy().as_bytes());
        let d = h.finalize();
        format!("data/lemni/{}", d.iter().take(4).map(|b| format!("{b:02x}")).collect::<String>())
    }

    fn download_data(&self, name: &str) -> Option<Vec<u8>> {
        if let Some((_, d)) = self.lua_packs.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
            return Some(d.clone());
        }
        self.vfs.read(name, vfs::PathId::Game).filter(|d| !d.is_empty())
    }

    fn engine_client_files(&self, rt: &gmod::Runtime) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut push = |p: String, out: &mut Vec<String>| {
            if seen.insert(p.clone()) {
                out.push(p);
            }
        };
        let base = include_str!("../../data/client_lua_base.txt");
        for line in base.lines() {
            let l = line.trim();
            if !l.is_empty() && self.vfs.exists(l, vfs::PathId::Game) {
                push(l.to_string(), &mut out);
            }
        }
        let lua_paths = rt.shared.lock().lua_paths.clone();
        let find = |pat: &str| -> (Vec<String>, Vec<String>) { self.vfs.find(pat, vfs::PathId::Game) };
        for dir in ["autorun", "autorun/client", "vgui", "derma", "skins", "postprocess", "matproxy"] {
            let (files, _) = find(&format!("lua/{dir}/*.lua"));
            for f in files {
                push(format!("lua/{dir}/{f}"), &mut out);
            }
        }
        let mut stack = vec!["lua/includes".to_string()];
        while let Some(d) = stack.pop() {
            let (files, dirs) = find(&format!("{d}/*"));
            for f in files.into_iter().filter(|f| f.ends_with(".lua")) {
                push(format!("{d}/{f}"), &mut out);
            }
            for sub in dirs {
                stack.push(format!("{d}/{sub}"));
            }
        }
        let registered: Option<std::collections::HashSet<String>> = rt
            .lua
            .load("local t = {} if scripted_ents and scripted_ents.GetList then for k in pairs(scripted_ents.GetList()) do t[#t + 1] = string.lower(k) end end if weapons and weapons.GetList then for _, w in ipairs(weapons.GetList()) do if w.ClassName then t[#t + 1] = string.lower(w.ClassName) end end end return t")
            .eval::<Vec<String>>()
            .ok()
            .filter(|v| !v.is_empty())
            .map(|v| v.into_iter().collect());
        let known = |kind: &str, cls: &str| kind == "effects" || registered.as_ref().is_none_or(|r| r.contains(&cls.to_ascii_lowercase()));
        for pre in &lua_paths {
            for kind in ["entities", "weapons", "effects"] {
                let dir = format!("{pre}{kind}");
                let (files, dirs) = find(&format!("{dir}/*"));
                for f in files.into_iter().filter(|f| f.ends_with(".lua")) {
                    if !known(kind, f.trim_end_matches(".lua")) {
                        continue;
                    }
                    push(format!("{dir}/{f}"), &mut out);
                }
                for sub in dirs.into_iter().filter(|d| known(kind, d)) {
                    let names: &[&str] = if kind == "effects" { &["init.lua"] } else { &["shared.lua", "cl_init.lua"] };
                    for n in names {
                        let p = format!("{dir}/{sub}/{n}");
                        if self.vfs.exists(&p, vfs::PathId::Game) {
                            push(p, &mut out);
                        }
                    }
                }
            }
        }
        let gm = self.cvars.string("gamemode");
        for g in [gm.as_str(), "base"] {
            let p = format!("gamemodes/{g}/gamemode/cl_init.lua");
            if self.vfs.exists(&p, vfs::PathId::Game) {
                push(p, &mut out);
            }
        }
        out
    }

    fn patched_block(&self, idx: usize, slot: usize) -> Vec<Msg> {
        let Some(fx) = &self.fixture else { return Vec::new() };
        let Some(block) = fx.blocks.get(idx) else { return Vec::new() };
        let mut out = Vec::with_capacity(block.len());
        let mut tables_done = false;
        let mut decals_done = false;
        for m in block {
            let m = match m {
                Msg::BspDecal { .. } => {
                    if !decals_done {
                        decals_done = true;
                        out.extend(self.static_decals.iter().cloned());
                    }
                    continue;
                }
                Msg::Print(_) if idx == 0 => Msg::Print(self.banner()),
                Msg::ServerInfo(_) => Msg::ServerInfo(Box::new(self.server_info(slot))),
                Msg::Tick { .. } => self.tick_msg(),
                Msg::SignonState { state, .. } => Msg::SignonState { state: *state, spawn_count: self.spawn_count },
                Msg::SetView(_) => Msg::SetView(slot as u32 + 1),
                Msg::SetConVar(stock) => Msg::SetConVar(self.replicated_cvars(stock)),
                Msg::VoiceInit { .. } if !self.cvars.string("sv_voicecodec").is_empty() => self.voice_init_msg(),
                Msg::File { .. } => continue,
                Msg::CreateStringTable(_) => {
                    if !tables_done {
                        tables_done = true;
                        let g = self.game.lock();
                        let mut cache = self.table_cache.lock();
                        cache.resize_with(g.tables.tables.len(), || None);
                        let nopack = self.clients.get(slot).and_then(|c| c.as_ref()).is_some_and(|c| c.nopack);
                        for (i, t) in g.tables.tables.iter().enumerate() {
                            if nopack && i == TABLE_CLIENT_LUA_FILES {
                                if let Some(p) = &g.lua_plain {
                                    out.push(p.create_message());
                                    continue;
                                }
                            }
                            let fresh = matches!(&cache[i], Some((stamp, _)) if *stamp == (t.last_changed, t.len()));
                            if !fresh {
                                cache[i] = Some(((t.last_changed, t.len()), t.create_message()));
                            }
                            out.push(cache[i].as_ref().unwrap().1.clone());
                        }
                    }
                    continue;
                }
                Msg::UpdateStringTable { .. } => continue,
                Msg::PacketEntities { .. } => continue,
                other => other.clone(),
            };
            out.push(m);
        }
        out
    }

    pub fn update_userinfo(&mut self, slot: usize) {
        let data = self.clients[slot].as_ref().map(|c| {
            crate::userinfo::encode(&crate::userinfo::PlayerInfo {
                name: &c.name,
                user_id: c.user_id,
                steam_id: c.steam_id,
                fake: false,
                hltv: false,
                custom_files: [0; 4],
            })
        });
        let mut g = self.game.lock();
        let tick = g.next_stamp();
        if let Some(t) = g.tables.tables.get_mut(TABLE_USERINFO) {
            let _ = t.set_userdata(slot, data, tick);
        }
    }

    fn broadcast_table_changes(&mut self) {
        let msgs_by_since: Vec<(usize, Vec<Msg>)> = {
            let g = self.game.lock();
            self.clients
                .iter()
                .enumerate()
                .filter_map(|(slot, c)| {
                    let c = c.as_ref()?;
                    if c.signon < SIGNON_NEW || c.signon >= SIGNON_SPAWN {
                        return None;
                    }
                    let since = c.tables_tick;
                    let msgs: Vec<Msg> = g.tables.tables.iter().enumerate().filter_map(|(i, t)| {
                        let t = if c.nopack && i == TABLE_CLIENT_LUA_FILES { g.lua_plain.as_ref().unwrap_or(t) } else { t };
                        t.update_message(&t.changed_since(since))
                    }).collect();
                    if msgs.is_empty() {
                        None
                    } else {
                        Some((slot, msgs))
                    }
                })
                .collect()
        };
        let tick = self.game.lock().stamp;
        for (slot, msgs) in msgs_by_since {
            if let Some(c) = self.clients[slot].as_mut() {
                c.queue_reliable(&msgs);
                c.tables_tick = tick;
            }
        }
        for c in self.clients.iter_mut().flatten() {
            if c.signon >= SIGNON_NEW && c.tables_tick < tick {
                c.tables_tick = tick;
            }
        }
    }

    pub fn spawn_player_entity(&mut self, slot: usize) {
        let idx = slot + 1;
        let Some(t) = self.player_template.clone() else { return };
        let tick = self.net_tick;
        let mut g = self.game.lock();
        g.spawn_player_core(slot, &t, tick as i32);
        if let Some(st) = &self.mapstate {
            crate::mapents::apply_player_map_props(&mut g, st, idx);
        }
        g.ensure_baseline(idx);
        g.world.set(idx, "m_lifeState", sendtable::Value::Int(0));
    }

    fn run_usercmds(&mut self, slot: usize, new: u32, backup: u32, data: &Bits) {
        let cmds = match proto::usercmd::read_move(&data.data, data.bits, new, backup) {
            Ok(c) => c,
            Err(_) => return,
        };
        let mut events: Vec<(bool, u8)> = Vec::new();
        if let Some(c) = self.clients[slot].as_mut() {
            for cmd in cmds.iter() {
                if c.keys_cmd != i32::MIN && cmd.command_number <= c.keys_cmd {
                    continue;
                }
                c.keys_cmd = cmd.command_number;
                let now: Vec<u8> = cmd.extra5.iter().copied().filter(|&b| b != 0).collect();
                for &k in c.keys_down.iter() {
                    if !now.contains(&k) {
                        events.push((false, k));
                    }
                }
                for &k in now.iter() {
                    if !c.keys_down.contains(&k) {
                        events.push((true, k));
                    }
                }
                c.keys_down = now;
            }
        }
        if !events.is_empty() {
            if crate::env_flag("LEMNI_KEYLOG") {
                crate::conln!("keys slot {slot}: {:?}", events);
            }
            if let Some(rt) = &self.lua {
                let ply = rt.entity_value(slot as u32 + 1);
                for (down, k) in events {
                    rt.hook_call(if down { "PlayerButtonDown" } else { "PlayerButtonUp" }, (ply.clone(), k as i64));
                }
            }
        }
        self.run_cmds(slot, cmds);
    }

    fn update_net_stats(&mut self) {
        let stats: Vec<(usize, u32, f32, f32)> = self.clients.iter().flatten().map(|c| (c.slot, (c.chan.latency * 1000.0).round().max(0.0) as u32, c.chan.loss * 100.0, c.last_packet.elapsed().as_secs_f32())).collect();
        let mut g = self.game.lock();
        for (slot, ping, loss, idle) in stats {
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.data.ping = ping;
                p.data.loss = loss;
                p.data.timeout = if idle > 0.5 { idle } else { 0.0 };
            }
        }
    }

    fn run_bot_cmds(&mut self) {
        let mut bots: Vec<(usize, i32, [f32; 3], bool)> = {
            let g = self.game.lock();
            g.players
                .iter()
                .enumerate()
                .filter(|(s, p)| p.as_ref().is_some_and(|p| p.data.bot && p.data.address == "BOT" && (p.engine_bot || !p.mv.dead)) && self.clients.get(*s).is_some_and(|c| c.is_none()))
                .filter_map(|(s, p)| p.as_ref().map(|p| (s, p.last_cmd + 1, p.viewangles, p.engine_bot)))
                .filter(|(s, _, _, _)| g.world.ents.get(s + 1).is_some_and(|e| e.is_some()))
                .collect()
        };
        bots.sort_by_key(|b| (!b.3, b.0));
        let mimic = self.cvars.int("bot_mimic");
        let mimic_yaw = self.cvars.float("bot_mimic_yaw_offset");
        let zombie = self.cvars.bool("bot_zombie");
        let crouch = self.cvars.int("bot_crouch") != 0;
        let attack = self.cvars.bool("bot_attack");
        let wander = self.cvars.bool("lemni_bot_wander");
        if let Some(rt) = &self.lua {
            let pend = std::mem::take(&mut self.game.lock().netstr_pending);
            if !pend.is_empty() {
                let mut sh = rt.shared.lock();
                for p in pend {
                    sh.pool_string(p);
                }
            }
        }
        let lua_tick = self.lua.as_ref().map(|rt| rt.shared.lock().tick_count as i32);
        for (slot, num, va, engine) in bots {
            let num = lua_tick.map(|t| t.max(num)).unwrap_or(num);
            let cmd = if engine {
                let mut cmd = proto::usercmd::UserCmd { command_number: num, tick_count: 0, viewangles: va, ..Default::default() };
                let mimicked = if mimic > 0 && mimic as usize <= self.cfg.max_players as usize {
                    let g = self.game.lock();
                    g.players.get(mimic as usize - 1).and_then(|p| p.as_ref()).and_then(|p| p.last_ucmd)
                } else {
                    None
                };
                if let Some(m) = mimicked {
                    cmd = m;
                    cmd.command_number = num;
                    cmd.viewangles[1] += mimic_yaw;
                } else if !zombie && wander {
                    if let Some(rt) = &self.lua {
                        if let Ok(f) = gmod::ienv(&rt.lua).get::<mlua::Function>("__lemni_engine_bot_cmd") {
                            match f.call::<(Option<f32>, f32, f32, f32, f32, f32, i32)>(slot as u32 + 1) {
                                Ok((Some(fwd), side, up, p, y, r, b)) => {
                                    cmd.forwardmove = fwd;
                                    cmd.sidemove = side;
                                    cmd.upmove = up;
                                    cmd.viewangles = [p, y, r];
                                    cmd.buttons = b;
                                }
                                Ok(_) => {}
                                Err(e) => rt.report_error(&e),
                            }
                        }
                    }
                } else {
                    cmd.viewangles = va;
                }
                if crouch {
                    cmd.buttons |= 4;
                }
                if attack {
                    cmd.buttons |= 1;
                }
                cmd
            } else {
                proto::usercmd::UserCmd { command_number: num, tick_count: 0, viewangles: va, buttons: 4, ..Default::default() }
            };
            self.run_cmds(slot, vec![cmd]);
        }
    }

    fn drop_bot(&mut self, slot: usize, reason: &str) {
        let pd = {
            let g = self.game.lock();
            match g.players.get(slot).and_then(|p| p.as_ref()) {
                Some(p) if p.data.bot && p.data.address == "BOT" => p.data.clone(),
                _ => return,
            }
        };
        info!("{} disconnected ({reason})", pd.name);
        if let Some(rt) = &self.lua {
            use gmod::EventValue as Ev;
            rt.fire_game_event("player_disconnect", &[("userid", Ev::Int(pd.user_id as i64)), ("reason", Ev::Str(reason.to_string())), ("name", Ev::Str(pd.name.clone())), ("networkid", Ev::Str("BOT".into())), ("bot", Ev::Int(1))]);
            let ply = rt.entity_value(slot as u32 + 1);
            rt.hook_call("PlayerDisconnected", ply);
        }
        self.fire_player_removed(slot);
        crate::conln!("Dropped {} (0) from server ({})", pd.name, reason);
        self.remove_player_entity(slot);
        self.game.lock().players[slot] = None;
        gmod::userinfo_changed(slot + 1);
        self.update_userinfo(slot);
        self.refresh_query();
    }

    fn cmd_cvars(&mut self) -> CmdCv {
        let gen = self.cvars.generation();
        if let Some((g, c)) = self.cmd_cv {
            if g == gen {
                return c;
            }
        }
        let c = CmdCv {
            settings: movement::Settings {
                gravity: self.cvars.float("sv_gravity"),
                friction: self.cvars.float("sv_friction"),
                stopspeed: self.cvars.float("sv_stopspeed"),
                accelerate: self.cvars.float("sv_accelerate"),
                airaccelerate: self.cvars.float("sv_airaccelerate"),
                maxvelocity: self.cvars.float("sv_maxvelocity"),
                stepsize: self.cvars.float("sv_stepsize"),
                noclipspeed: self.cvars.float("sv_noclipspeed"),
                noclipaccelerate: self.cvars.float("sv_noclipaccelerate"),
                stick_to_ground: self.cvars.get("sv_sticktoground").map(|v| v.value.trim() != "0").unwrap_or(true),
                ..Default::default()
            },
            max_move: self.cvars.float("sv_max_usercmd_move_magnitude"),
            spec: (
                { let m = self.cvars.float("sv_maxspeed"); if m > 0.0 { m } else { 320.0 } },
                self.cvars.float("sv_friction"),
                { let m = self.cvars.float("sv_specspeed"); if m > 0.0 { m } else { 3.0 } },
                { let m = self.cvars.float("sv_specaccelerate"); if m != 0.0 { m } else { 5.0 } },
                self.cvars.get("sv_specnoclip").map(|v| v.value != "0").unwrap_or(true),
            ),
            corr: ((self.cvars.float("sv_clockcorrection_msecs").clamp(0.0, 1000.0) / 1000.0) * self.cfg.tickrate as f32 + 0.5) as i32,
        };
        self.cmd_cv = Some((gen, c));
        c
    }

    fn run_cmds(&mut self, slot: usize, cmds: Vec<proto::usercmd::UserCmd>) {
        let ft = self.cfg.interval();
        let cc = self.cmd_cvars();
        let settings = cc.settings;
        let max_move = cc.max_move;
        let spec = cc.spec;
        let (cm, solids, disp) = {
            let mut g = self.game.lock();
            let Some(cm) = g.collision.clone() else { return };
            let d = g.dispcol.clone();
            (cm, crate::trace::movement_solids_cached(&mut g), d)
        };
        let disp_fn = move |s: [f32; 3], e: [f32; 3], mn: [f32; 3], mx: [f32; 3]| disp.as_ref().and_then(|d| d.sweep_player(s, e, mn, mx));
        if self.cmd_fns.as_ref().is_none_or(|c| c.0 != self.tick) {
            self.cmd_fns = self.lua.as_ref().and_then(|rt| {
                let env = gmod::ienv(&rt.lua);
                let pre: mlua::Function = env.get("__lemni_cmd_pre").ok()?;
                let post: mlua::Function = env.get("__lemni_cmd_post").ok()?;
                let addr: f64 = env.get("__lemni_cmd_io_addr").ok()?;
                (addr > 0.0).then_some((self.tick, pre, post, addr as usize))
            });
        }
        let lua = match (&self.lua, &self.cmd_fns) {
            (Some(rt), Some((_, pre, post, addr))) => Some((rt, pre.clone(), post.clone(), CmdIo(*addr as *mut f64))),
            _ => None,
        };
        let idx = slot as u32 + 1;
        let is_fake = self.clients.get(slot).is_none_or(|c| c.is_none());
        let mut changed = false;
        let mut falls: Vec<f32> = Vec::new();
        let mut near: Vec<movement::Solid> = std::mem::take(&mut self.near_buf);
        let mut impulses: Vec<u8> = Vec::new();
        {
            let tick = self.net_tick as i32;
            let corr = cc.corr;
            let mut g = self.game.lock();
            g.load_duck_params(slot);
            if let Some(Some(p)) = g.players.get_mut(slot) {
                let sim = cmds.iter().filter(|c| c.command_number > p.last_cmd).count() as i32;
                if sim > 0 {
                    let ideal = tick + corr;
                    let est = p.mv.tick_base + sim;
                    if est > ideal + corr || est < ideal - corr {
                        p.mv.tick_base = ideal - sim + 1;
                    }
                }
            }
        }
        let mut impulse_applied = false;
        for c in cmds.iter() {
            let mut c = *c;
            let (mv, speeds) = {
                let mut g = self.game.lock();
                let Some(Some(p)) = g.players.get_mut(slot) else { return };
                if c.command_number <= p.last_cmd {
                    continue;
                }
                p.last_cmd = c.command_number;
                p.last_ucmd = Some(c);
                if p.engine_bot {
                    c.command_number = 0;
                }
                if p.vel_impulse {
                    let k = 1.0 + ft * 0.5;
                    for i in 0..3 {
                        p.mv.velocity[i] += p.mv.base_velocity[i] * k;
                    }
                    p.mv.base_velocity = [0.0; 3];
                    p.vel_impulse = false;
                    impulse_applied = true;
                }
                (p.mv, p.speeds)
            };
            if impulse_applied {
                let mut g = self.game.lock();
                g.world.set(slot + 1, "m_vecBaseVelocity", sendtable::Value::Vector([0.0; 3]));
                impulse_applied = false;
            }
            if c.weaponselect != 0 || c.impulse != 0 {
                tracing::debug!("slot {slot} raw cmd {} wsel {} impulse {}", c.command_number, c.weaponselect, c.impulse);
            }
            if c.viewangles.iter().any(|a| !a.is_finite() || a.abs() >= 360000.0) {
                c.viewangles = [0.0; 3];
            }
            for m in [&mut c.forwardmove, &mut c.sidemove, &mut c.upmove] {
                if !m.is_finite() || m.abs() >= 16384.0 {
                    *m = 0.0;
                }
                *m = m.clamp(-max_move, max_move);
            }
            let mut skip = false;
            let mut eye_angles: Option<[f32; 3]> = None;
            let mut mv_override: Option<([f32; 3], [f32; 3], f32)> = None;
            let default_max = movement::Mover::maxspeed_for(&mv, &c, &speeds);
            let mut noclip_req = false;
            if c.impulse == 154 {
                noclip_req = true;
            }
            if let Some((rt, _, _, _)) = &lua {
                let tb = mv.tick_base as f64;
                rt.shared.lock().curtime = tb * self.cfg.interval() as f64;
                gmod::set_curtime(tb * self.cfg.interval() as f64);
            }
            {
                let mut g = self.game.lock();
                g.curtime = mv.tick_base as f64 * self.cfg.interval() as f64;
                if g.lag.cmds.len() < g.players.len() {
                    let n = g.players.len();
                    g.lag.cmds.resize(n, None);
                }
                g.lag.cmds[slot] = Some(crate::lagcomp::CmdInfo { tick_count: c.tick_count, viewangles: c.viewangles });
            }
            let seed = md5_pseudo_random(c.command_number as u32) as i32 & 0x7fff_ffff;
            if let Some((rt, _, _, _)) = &lua {
                rt.set_prediction_seed(seed);
            }
            if let Some((rt, pre, _, io)) = &lua {
                let vals: [f64; 23] = [
                    c.buttons as f64,
                    c.forwardmove as f64,
                    c.sidemove as f64,
                    c.upmove as f64,
                    c.viewangles[0] as f64,
                    c.viewangles[1] as f64,
                    c.viewangles[2] as f64,
                    c.impulse as f64,
                    c.mousedx as f64,
                    c.mousedy as f64,
                    c.mousewheel as f64,
                    c.command_number as f64,
                    c.tick_count as f64,
                    mv.origin[0] as f64,
                    mv.origin[1] as f64,
                    mv.origin[2] as f64,
                    mv.velocity[0] as f64,
                    mv.velocity[1] as f64,
                    mv.velocity[2] as f64,
                    default_max as f64,
                    mv.old_buttons as f64,
                    c.weaponselect as f64,
                    seed as f64,
                ];
                for (i, v) in vals.iter().enumerate() {
                    io.set(i + 1, *v);
                }
                io.set(31, speeds.walk as f64);
                io.set(32, speeds.run as f64);
                io.set(33, speeds.slow_walk as f64);
                io.set(34, idx as f64);
                io.set(35, self.net_tick as f64 * self.cfg.interval() as f64);
                let tpre = Instant::now();
                let pre_r = pre.call::<i64>(idx);
                self.pdetail[10] += tpre.elapsed().as_secs_f64();
                match pre_r {
                    Ok(flags) => {
                        let n = |i: usize| io.get(i);
                        let eye = [n(24) as f32, n(25) as f32, n(26) as f32];
                        if eye.iter().all(|a| a.is_finite()) {
                            eye_angles = Some(eye);
                        }
                        c.buttons = n(1) as i32;
                        c.forwardmove = (n(2) as f32).clamp(-max_move, max_move);
                        c.sidemove = (n(3) as f32).clamp(-max_move, max_move);
                        c.upmove = (n(4) as f32).clamp(-max_move, max_move);
                        c.viewangles = [n(5) as f32, n(6) as f32, n(7) as f32];
                        c.impulse = n(8) as u8;
                        c.weaponselect = n(22).max(0.0) as u32;
                        skip = flags & 1 != 0;
                        if flags & 2 != 0 {
                            mv_override = Some(([n(14) as f32, n(15) as f32, n(16) as f32], [n(17) as f32, n(18) as f32, n(19) as f32], n(20) as f32));
                        }
                    }
                    Err(e) => rt.report_error(&e),
                }
            }
            {
                let base = match &mv_override {
                    Some((_, _, m)) => *m,
                    None => movement::Mover::base_maxspeed(&mv, &c, &speeds),
                };
                let mut g = self.game.lock();
                g.world.set(slot + 1, "m_flMaxspeed", sendtable::Value::Float(base));
                let enabled = !matches!(g.world.get(slot + 1, "m_bSprintEnabled"), Some(sendtable::Value::Int(0)));
                let sprint = enabled && c.buttons & movement::IN_SPEED != 0 && mv.flags & movement::FL_DUCKING == 0 && !mv.dead;
                g.world.set(slot + 1, "m_fIsSprinting", sendtable::Value::Int(sprint as i32));
                let walking = c.buttons & movement::IN_WALK != 0 && !sprint && c.buttons & movement::IN_DUCK == 0;
                g.world.set(slot + 1, "m_fIsWalking", sendtable::Value::Int(walking as i32));
            }
            let in_vehicle_now = self.game.lock().vehicle_cmd(slot + 1, c.buttons, c.forwardmove);
            if in_vehicle_now {
                noclip_req = false;
            }
            if noclip_req {
                self.noclip_toggle(slot);
            }
            if c.impulse != 0 && !noclip_req {
                impulses.push(c.impulse);
            }
            {
                let mut g = self.game.lock();
                let mut observer_cmd: Option<proto::usercmd::UserCmd> = None;
                let obs_mode = match g.world.get(slot + 1, "m_iObserverMode") {
                    Some(sendtable::Value::Int(v)) => *v,
                    _ => 0,
                };
                let mut g_hot_buttons: Option<i32> = None;
                if let Some(Some(p)) = g.players.get_mut(slot) {
                    let mut maxspeed = None;
                    if let Some((o, v, ms)) = mv_override {
                        if o.iter().chain(v.iter()).all(|x| x.is_finite()) {
                            p.mv.origin = o;
                            p.mv.velocity = v;
                        }
                        if ms.is_finite() && ms >= 0.0 {
                            maxspeed = Some(ms);
                        }
                    }
                    p.buttons = c.buttons as i64;
                    g_hot_buttons = Some(c.buttons);
                    if c.weaponselect != 0 {
                        tracing::debug!("slot {slot} weaponselect {}", c.weaponselect);
                        p.pending_select = Some(c.weaponselect);
                    }
                    if !p.fixangle {
                        p.viewangles = eye_angles.unwrap_or(c.viewangles);
                    }
                    if is_fake {
                        p.fixangle = false;
                    }
                    let speeds = p.speeds;
                    if skip || in_vehicle_now {
                        p.mv.tick_base += 1;
                        p.mv.old_buttons = c.buttons;
                    } else if p.mv.movetype == movement::MOVETYPE_OBSERVER || (p.mv.movetype == movement::MOVETYPE_NONE && obs_mode != 0) {
                        observer_cmd = Some(c);
                    } else {
                        p.mv.touched = -1;
                        let tmv = Instant::now();
                        movement::Mover::near_solids(&solids, &p.mv, &settings, ft, &mut near);
                        let local = movement::Mover::new(&cm, settings).with_solids(&near, slot as u32 + 1).with_extra(&disp_fn);
                        local.run_with(&mut p.mv, &c, &speeds, ft, maxspeed);
                        self.pdetail[11] += tmv.elapsed().as_secs_f64();
                        if p.mv.touched >= 0 && p.mv.touched != p.mv.ground_entity {
                            p.vphys.touched = true;
                        }
                        p.vphys.wish = p.mv.out_wish_vel;
                        p.vphys.step += p.mv.out_step_height;
                        p.vphys.dt += ft;
                        if p.mv.out_land_velocity > 0.0 && !p.mv.dead {
                            falls.push(p.mv.out_land_velocity);
                        }
                    }
                    changed = true;
                }
                if let Some(b) = g_hot_buttons {
                    g.world.hot_set(slot + 1, world::HOT_BUTTONS, b as i32);
                }
                if let Some(oc) = observer_cmd.take() {
                    g.observer_move(slot, &oc, ft, spec.0, spec.1, spec.2, spec.3, spec.4);
                }
            }
            if let Some((rt, _, post, io)) = &lua {
                let mv = self.game.lock().players.get(slot).and_then(|p| p.as_ref()).map(|p| p.mv);
                if let Some(mv) = mv {
                    for (i, v) in [mv.origin[0], mv.origin[1], mv.origin[2], mv.velocity[0], mv.velocity[1], mv.velocity[2]].iter().enumerate() {
                        io.set(14 + i, *v as f64);
                    }
                    for (i, v) in mv.out_moves.iter().enumerate() {
                        io.set(27 + i, *v as f64);
                    }
                    self.game.lock().sync_player_props(slot);
                    let tpost = Instant::now();
                    let post_r = post.call::<i64>(idx);
                    self.pdetail[12] += tpost.elapsed().as_secs_f64();
                    match post_r {
                        Ok(1) => {
                            let n = |i: usize| io.get(i) as f32;
                            let o = [n(14), n(15), n(16)];
                            let v = [n(17), n(18), n(19)];
                            if o.iter().chain(v.iter()).all(|x| x.is_finite()) {
                                let mut g = self.game.lock();
                                if let Some(Some(p)) = g.players.get_mut(slot) {
                                    p.mv.origin = o;
                                    p.mv.velocity = v;
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(e) => rt.report_error(&e),
                    }
                }
            }
        }
        if let Some((rt, _, _, _)) = &lua {
            rt.shared.lock().curtime = self.net_tick as f64 * self.cfg.interval() as f64;
            gmod::set_curtime(self.net_tick as f64 * self.cfg.interval() as f64);
            rt.set_prediction_seed(-1);
        }
        let mut g = self.game.lock();
        g.curtime = self.net_tick as f64 * self.cfg.interval() as f64;
        if let Some(c) = g.lag.cmds.get_mut(slot) {
            *c = None;
        }
        if changed {
            g.sync_player_props(slot);
        }
        let sel = g.players.get_mut(slot).and_then(|p| p.as_mut()).and_then(|p| p.pending_select.take());
        drop(g);
        near.clear();
        self.near_buf = near;
        for imp in impulses {
            if let Some(rt) = &self.lua {
                let _ = rt.call_global("__lemni_impulse", (idx, imp as i32));
            }
        }
        if let Some(rt) = &self.lua {
            for speed in falls {
                if let Err(e) = rt.call_global("__lemni_hit_ground", (idx, speed)) {
                    rt.report_error(&e);
                }
            }
        }
        if let (Some(w), Some(rt)) = (sel, &self.lua) {
            let _ = rt.call_global("__lemni_select_weapon", (slot as u32 + 1, w));
        }
    }

    fn noclip_toggle(&self, slot: usize) {
        if self.game.lock().vehicle_of_driver(slot + 1).is_some() {
            return;
        }
        let cur = self.game.lock().players.get(slot).and_then(|p| p.as_ref()).map(|p| p.mv.movetype).unwrap_or(0);
        let want = cur != movement::MOVETYPE_NOCLIP;
        let mut allow = self.cvars.bool("sbox_noclip");
        if let Some(rt) = &self.lua {
            let ply = rt.entity_value(slot as u32 + 1);
            let r = rt.hook_call("PlayerNoClip", (ply, want));
            if let Some(mlua::Value::Boolean(b)) = r.into_iter().next() {
                allow = b;
            }
        }
        if allow {
            let mut g = self.game.lock();
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.mv.movetype = if want { movement::MOVETYPE_NOCLIP } else { movement::MOVETYPE_WALK };
            }
            g.sync_player_props(slot);
        }
    }

    fn lag_update(&mut self) {
        let f = |n: &str| self.cvars.float(n);
        let cfg = crate::lagcomp::LagCfg {
            unlag: f("sv_unlag") != 0.0,
            maxunlag: f("sv_maxunlag").clamp(0.0, 1.0),
            flushbonecache: f("sv_lagflushbonecache") != 0.0,
            forcerestore: f("sv_lagcompensationforcerestore") != 0.0,
            fixstuck: f("sv_unlag_fixstuck") != 0.0,
            pushticks: f("sv_lagpushticks") as i32,
            compensateself: f("sv_lagcompensateself") != 0.0,
            debug: f("sv_unlag_debug") != 0.0,
        };
        let minupd = f("sv_minupdaterate") as i32;
        let maxupd = f("sv_maxupdaterate") as i32;
        let minr = f("sv_client_min_interp_ratio");
        let maxr = f("sv_client_max_interp_ratio");
        let n = self.clients.len();
        let mut clients = vec![crate::lagcomp::ClientLag::default(); n];
        let mut transmit: Vec<Option<std::sync::Arc<Vec<u64>>>> = vec![None; n];
        for (slot, c) in self.clients.iter_mut().enumerate() {
            let Some(c) = c else { continue };
            let key = (c.userinfo_gen, minupd, maxupd, minr.to_bits(), maxr.to_bits());
            if c.lag_key != key {
                let ui = |k: &str| c.userinfo.iter().find(|(kk, _)| kk.eq_ignore_ascii_case(k)).map(|(_, v)| v.as_str()).unwrap_or("");
                let atoi = |v: &str| v.trim().parse::<i32>().ok().or_else(|| v.trim().parse::<f32>().ok().map(|x| x as i32)).unwrap_or(0);
                let atof = |v: &str| v.trim().parse::<f32>().unwrap_or(0.0);
                let mut upd = atoi(ui("cl_updaterate"));
                upd = if upd < minupd { minupd } else if upd > maxupd { maxupd } else { upd };
                let lerp = if atoi(ui("cl_interpolate")) != 0 {
                    let mut ratio = atof(ui("cl_interp_ratio"));
                    if ratio == 0.0 {
                        ratio = 1.0;
                    }
                    let amount = atof(ui("cl_interp"));
                    if minr != -1.0 {
                        ratio = if ratio < minr { minr } else if ratio > maxr { maxr } else { ratio };
                    } else if ratio == 0.0 {
                        ratio = 1.0;
                    }
                    let r = ratio / upd as f32;
                    if amount <= r { r } else { amount }
                } else {
                    0.0
                };
                let enabled = atoi(ui("cl_predict")) != 0 && atoi(ui("cl_lagcompensation")) != 0;
                c.lag_val = (lerp, enabled);
                c.lag_key = key;
            }
            let (lerp, enabled) = c.lag_val;
            clients[slot] = crate::lagcomp::ClientLag { lerp, enabled, latency: c.chan.latency_outgoing() };
            let have = c.acked_tick >= 0 && c.frames.get(c.acked_tick as u32).is_some();
            if c.tx_tick != c.acked_tick || c.tx_bits.is_none() || !have {
                let mut bits = vec![0u64; world::MAX_EDICTS / 64];
                if c.acked_tick >= 0 {
                    if let Some(rec) = c.frames.get(c.acked_tick as u32) {
                        for (idx, _) in &rec.ents {
                            let i = *idx as usize;
                            if i < world::MAX_EDICTS {
                                bits[i / 64] |= 1u64 << (i % 64);
                            }
                        }
                    }
                }
                c.tx_bits = Some(std::sync::Arc::new(bits));
                c.tx_tick = if have { c.acked_tick } else { i32::MIN };
            }
            transmit[slot] = c.tx_bits.clone();
        }
        let mut g = self.game.lock();
        g.lag.cfg = cfg;
        g.lag.interval = self.cfg.interval() as f64;
        g.lag.clients = clients;
        g.lag.transmit = transmit;
        g.lag_frame_update();
    }

    fn fire_player_removed(&mut self, slot: usize) {
        let order = self.game.lock().player_removal_order(slot);
        if let Some(rt) = &self.lua {
            for i in order {
                let v = rt.entity_value(i as u32);
                rt.hook_call("EntityRemoved", v);
            }
        }
    }

    fn fire_pending_created(&mut self) {
        let list: Vec<usize> = std::mem::take(&mut self.game.lock().pending_created);
        if let Some(rt) = &self.lua {
            for i in list {
                let v = rt.entity_value(i as u32);
                rt.hook_call("OnEntityCreated", v);
            }
        }
    }

    pub fn remove_player_entity(&mut self, slot: usize) {
        let idx = slot + 1;
        let mut g = self.game.lock();
        let body = g.players.get_mut(slot).and_then(|p| p.as_mut()).and_then(|p| p.vphys.body.take());
        if let (Some(b), Some(ph)) = (body, g.phys.as_mut()) {
            if ph.world.is_valid(b) {
                ph.world.remove_body(b);
            }
        }
        g.remove_player_children(slot);
        if g.world.ents[idx].as_ref().is_some_and(|e| g.world.reg.classes[e.class].name == "CGMOD_Player") {
            g.world.remove(idx);
        }
    }

    fn set_player_signon(&mut self, slot: usize, state: u8) {
        if let Some(Some(p)) = self.game.lock().players.get_mut(slot) {
            p.data.signon = state;
        }
    }

    fn handle_client_event(&mut self, slot: usize, ev: ClientEvent) {
        match ev {
            ClientEvent::NameChange(old, new) => self.player_name_change(slot, old, new),
            ClientEvent::Voice(data) => self.handle_voice(slot, data),
            ClientEvent::Signon(state) => {
                self.luasend_signon(slot, state);
                let name = self.clients[slot].as_ref().map(|c| c.name.clone()).unwrap_or_default();
                info!("{name} signon state {state}");
                if state == SIGNON_CONNECTED {
                    self.sync_lua_tables();
                    let has_plain = self.game.lock().lua_plain.is_some();
                    if let Some(c) = self.clients[slot].as_mut() {
                        let key = if c.steam_id != 0 { c.steam_id.to_string() } else { c.addr.ip().to_string() };
                        c.nopack = has_plain && (self.clrefresh.bundle_stale || self.nopack_ids.contains(&key));
                    }
                }
                let blocks: Vec<usize> = match state {
                    SIGNON_CONNECTED => vec![0, 1],
                    SIGNON_NEW => vec![2],
                    SIGNON_PRESPAWN => vec![3],
                    SIGNON_SPAWN => vec![4],
                    _ => vec![],
                };
                if state == SIGNON_SPAWN {
                    self.spawn_player_entity(slot);
                    if let Some(rt) = &self.lua {
                        let ply = rt.entity_value(slot as u32 + 1);
                        rt.hook_call("OnEntityCreated", ply);
                    }
                    self.fire_pending_created();
                }
                self.set_player_signon(slot, state);
                if state == SIGNON_SPAWN {
                    if let Some(c) = self.clients[slot].as_mut() {
                        c.signon = state;
                    }
                    if let Some(rt) = &self.lua {
                        let ply = rt.entity_value(slot as u32 + 1);
                        let (sid, uid) = {
                            let f: Option<mlua::Function> = rt.lua.load("return function(p) return p:SteamID(), p:UniqueID() end").eval().ok();
                            f.and_then(|f| f.call::<(String, mlua::Value)>(ply.clone()).ok()).unwrap_or_default()
                        };
                        if sid != "STEAM_ID_LAN" {
                            rt.hook_call("PlayerAuthed", (ply.clone(), sid, uid));
                        }
                        rt.hook_call("PlayerInitialSpawn", (ply.clone(), false));
                    }
                    let lid = self.player_log_id(slot);
                    self.log_printf(&format!("{lid} entered the game"));
                    if let Some(c) = self.clients[slot].as_ref() {
                        crate::conln!("{} has joined the game", c.name);
                    }
                    self.game.lock().reset_player_health(slot + 1);
                    self.lua_select_spawn(slot);
                    if let Some(rt) = &self.lua {
                        let ply = rt.entity_value(slot as u32 + 1);
                        rt.hook_call("PlayerSpawn", (ply, false));
                    }
                    self.game.lock().create_viewmodels_rest(slot);
                    self.fire_pending_created();
                    self.sync_lua_tables();
                }
                let mut msgs = Vec::new();
                for b in blocks {
                    msgs.extend(self.patched_block(b, slot));
                }
                let ttick = self.game.lock().stamp;
                let full = if state == SIGNON_SPAWN {
                    let mut g = self.game.lock();
                    let since = self.clients[slot].as_ref().map(|c| c.tables_tick).unwrap_or(0);
                    let nopack = self.clients[slot].as_ref().is_some_and(|c| c.nopack);
                    for (i, t) in g.tables.tables.iter().enumerate() {
                        let t = if nopack && i == TABLE_CLIENT_LUA_FILES { g.lua_plain.as_ref().unwrap_or(t) } else { t };
                        if let Some(m) = t.update_message(&t.changed_since(since)) {
                            msgs.push(m);
                        }
                    }
                    let tx = g.transmit_info();
                    let eye = {
                        let v = crate::vehicle::abs_origin(&g.world, slot + 1);
                        [v[0], v[1], v[2] + 64.0]
                    };
                    let row = tx.viewer_row(eye);
                    let now_tick = g.world.tick;
                    let np = g.players.len();
                    let born_now = |i: usize| i > np && g.world.ents.get(i).and_then(|e| e.as_ref()).is_some_and(|e| e.created == now_tick);
                    let (m, rec) = g.world.packet_entities_for(None, &world::FrameCache::default(), slot + 1, |i| {
                        !born_now(i)
                            && (!g.world.is_scripted(i) || g.classnames.get(&i).map(String::as_str) == Some("env_skypaint"))
                            && tx.visible(i, slot + 1, row.as_deref())
                    });
                    Some((m, rec))
                } else {
                    None
                };
                let tick = self.net_tick;
                if let Some(c) = self.clients[slot].as_mut() {
                    c.signon = state;
                    if state == SIGNON_CONNECTED || state == SIGNON_SPAWN {
                        c.tables_tick = ttick;
                    }
                    if state == SIGNON_SPAWN {
                        c.table_acked = ttick;
                        c.sent_stamps.clear();
                    }
                    if !msgs.is_empty() {
                        c.queue_reliable(&msgs);
                    }
                }
                if let Some((pe, rec)) = full {
                    self.process_outbox();
                    if let Some(c) = self.clients[slot].as_mut() {
                        c.frames.clear();
                        c.signon_rec = Some(rec.tick);
                        c.frames.push(rec);
                        c.snapshot_tick = Some(tick);
                        c.queue_reliable(&[pe]);
                    }
                }
                if state == SIGNON_SPAWN {
                    if let Some(rt) = &self.lua {
                        let ply = rt.entity_value(slot as u32 + 1);
                        let _ = rt.call_global("__lemni_sync_nwvars", ply);
                    }
                }
                if state == SIGNON_FULL {
                    info!("{name} is fully connected");
                    if let Some(c) = self.clients[slot].as_mut() {
                        c.hold_scripted = Some(Instant::now() + Duration::from_secs(5));
                    }
                    if let Some(rt) = &self.lua {
                        let uid = self.clients[slot].as_ref().map(|c| c.user_id).unwrap_or(0) as i64;
                        rt.fire_game_event("player_activate", &[("userid", gmod::EventValue::Int(uid))]);
                        let ply = rt.entity_value(slot as u32 + 1);
                        rt.hook_call("ClientSignOnStateChanged", (slot as u32 + 1, 5, 6));
                        let _ = ply;
                    }
                }
                self.refresh_query();
            }
            ClientEvent::Disconnect(reason) => self.drop_client(slot, &reason),
            ClientEvent::FileRequest(tid, idx) => self.serve_download(slot, tid, idx),
            ClientEvent::StringCmd(s) => self.client_command(slot, &s),
            ClientEvent::ClientInfo(crc) => {
                if crc != 0x546b_7a01 {
                    warn!("client sendtable crc {crc:08x} differs from server tables");
                }
            }
            ClientEvent::GMod(b) => {
                let ty = b.data.first().copied().unwrap_or(255);
                match ty {
                    0 => {
                        if self.net_rate_ok(slot, &b.data, b.bits) {
                            if let Some(rt) = &self.lua {
                                rt.net_incoming(slot as u32 + 1, b.data.clone(), b.bits);
                            }
                        }
                    }
                    2 => {
                        let end = (b.bits / 8).min(b.data.len()).min(4097);
                        let body = b.data.get(1..end).unwrap_or(&[]);
                        let body = &body[..body.iter().position(|&c| c == 0).unwrap_or(body.len())];
                        let err = String::from_utf8_lossy(body).trim().to_string();
                        let name = self.clients[slot].as_ref().map(|c| c.name.clone()).unwrap_or_default();
                        info!("[client lua error] {name}: {}", err.trim_end());
                    }
                    4 => self.luasend_request(slot, &b),
                    _ => {}
                }
            }
            ClientEvent::UserCmds { new, backup, data } => {
                if self.clients[slot].as_ref().is_some_and(|c| c.signon >= SIGNON_SPAWN) {
                    self.run_usercmds(slot, new, backup, &data);
                }
            }
        }
    }

    fn client_command(&mut self, slot: usize, line: &str) {
        tracing::debug!("client {slot} command: {line}");
        if line.len() >= cvar::COMMAND_MAX_LENGTH - 1 {
            crate::conln!("CCommand::Tokenize: Encountered command which overflows the tokenizer buffer.. Clamped!");
            return;
        }
        let (toks, issue) = cvar::tokenize_engine(line);
        match issue {
            cvar::TokenizeIssue::Overflow => {
                crate::conln!("CCommand::Tokenize overflow COMMAND_MAX_LENGTH?");
                return;
            }
            cvar::TokenizeIssue::ArgcClamped => crate::conln!("CCommand::Tokenize: Encountered command which overflows the argument buffer.. Clamped!"),
            cvar::TokenizeIssue::None => {}
        }
        let Some(cmd) = toks.first().map(|s| s.to_ascii_lowercase()) else { return };
        let args_str = line.trim_start()[toks[0].len().min(line.trim_start().len())..].trim().to_string();
        match cmd.as_str() {
            "lemni_nopack" => {
                let has_plain = self.game.lock().lua_plain.is_some();
                if let Some(c) = self.clients.get_mut(slot).and_then(|c| c.as_mut()) {
                    let key = if c.steam_id != 0 { c.steam_id.to_string() } else { c.addr.ip().to_string() };
                    if has_plain && !c.nopack && self.nopack_ids.insert(key) {
                        info!("{} could not load the clientside Lua pack (downloads blocked by the client), reconnecting it with the standard Lua file list", c.name);
                        c.queue_reliable(&[Msg::StringCmd("retry".to_string())]);
                    }
                }
                return;
            }
            "say" | "say_team" => {
                let text = args_str.trim_matches('"').to_string();
                self.player_say(slot, &text, cmd == "say_team");
            }
            "vmodenable" | "vban" | "spec_mode" | "spec_next" | "spec_prev" | "menuselect" | "joingame" => {}
            "noclip" if self.game.lock().vehicle_of_driver(slot + 1).is_some() => {}
            "noclip" => self.noclip_toggle(slot),
            _ if self.lua_stock_cmd(Some(slot), &cmd, &toks[1..]) => {}
            _ => {
                let is_lua = self.cvars.command(&cmd).is_some_and(|c| c.flags & cvar::flags::LUA_SERVER != 0);
                if is_lua {
                    self.run_lua_concommand(Some(slot), &toks[0], &args_str);
                } else {
                    tracing::debug!("unknown client command from slot {slot}: {line}");
                }
            }
        }
    }

    pub fn lua_stock_cmd(&mut self, slot: Option<usize>, name: &str, args: &[String]) -> bool {
        let Some(rt) = &self.lua else { return false };
        let Ok(t) = rt.lua.create_sequence_from(args.iter().cloned()) else { return false };
        let r = match slot {
            Some(s) => {
                let ply = rt.entity_value(s as u32 + 1);
                rt.call_global("__lemni_stock_client_cmd", (ply, name.to_string(), t))
            }
            None => rt.call_global("__lemni_stock_console_cmd", (name.to_string(), t)),
        };
        match r {
            Ok(v) => matches!(v.into_iter().next(), Some(mlua::Value::Boolean(true))),
            Err(e) => {
                rt.report_error(&e);
                false
            }
        }
    }

    fn player_name_change(&mut self, slot: usize, old: String, new: String) {
        let cooldown = self.cvars.float("sv_namechange_cooldown_seconds").max(0.0) as f64;
        let now = self.start.elapsed().as_secs_f64();
        let Some(c) = self.clients[slot].as_mut() else { return };
        if c.signon >= SIGNON_SPAWN && now < c.next_name_change {
            c.name = old.clone();
            c.userinfo.insert("name".to_string(), old.clone());
            c.userinfo_gen += 1;
            c.userinfo_dirty = true;
            c.queue_reliable(&[Msg::SetConVar(vec![("name".to_string(), old.clone())])]);
            let wait = (c.next_name_change - now).ceil() as i64;
            let mut w = bitbuf::BitWriter::with_capacity(64);
            w.write_u8(2);
            w.write_cstr(&format!("You must wait {wait} seconds before changing your name again.
"));
            for _ in 0..4 {
                w.write_cstr("");
            }
            c.queue_reliable(&[Msg::UserMessage { msg_type: 4, data: Bits::from_writer(&w) }]);
            return;
        }
        c.next_name_change = now + cooldown;
        let (uid, sid) = (c.user_id, c.steam_id);
        if let Some(Some(p)) = self.game.lock().players.get_mut(slot) {
            p.data.name = new.clone();
        }
        self.update_userinfo(slot);
        self.log_printf(&format!("\"{}<{}><{}><>\" changed name to \"{}\"", old, uid, steam::render_steam2(sid), new));
        if let Some(rt) = &self.lua {
            use gmod::EventValue as Ev;
            rt.fire_game_event("player_changename", &[("userid", Ev::Int(uid as i64)), ("oldname", Ev::Str(old)), ("newname", Ev::Str(new))]);
        }
    }

    fn player_say(&mut self, slot: usize, text: &str, team: bool) {
        let name = self.clients[slot].as_ref().map(|c| c.name.clone()).unwrap_or_default();
        let mut out = text.to_string();
        if let Some(rt) = &self.lua {
            let ply = rt.entity_value(slot as u32 + 1);
            let r = rt.hook_call("PlayerSay", (ply, text.to_string(), team));
            if let Some(v) = r.into_iter().next() {
                if let Some(s) = v.as_string() {
                    out = s.to_string_lossy();
                }
            }
        }
        info!("{name}: {text}");
        let lid = self.player_log_id(slot);
        self.log_printf(&format!("{lid} {} \"{}\"", if team { "say_team" } else { "say" }, text));
        if !out.is_empty() {
            if let Some(rt) = &self.lua {
                use gmod::EventValue as Ev;
                let uid = self.clients[slot].as_ref().map(|c| c.user_id).unwrap_or(0) as i64;
                rt.fire_game_event_ex("player_say", &[("userid", Ev::Int(uid)), ("text", Ev::Str(out.clone())), ("teamonly", Ev::Int(team as i64)), ("priority", Ev::Int(1))], false);
            }
            let mut w = bitbuf::BitWriter::with_capacity(64);
            w.write_u8(slot as u8 + 1);
            w.write_cstr(&out);
            w.write_u8(1);
            w.write_u8(team as u8);
            w.write_u8(0);
            let msg = Msg::UserMessage { msg_type: 3, data: Bits::from_writer(&w) };
            self.send_to(&Target::All, &[msg]);
        }
    }

    fn run_lua_concommand(&mut self, slot: Option<usize>, name: &str, args: &str) {
        let Some(rt) = &self.lua else { return };
        let ply = match slot {
            Some(s) => rt.entity_value(s as u32 + 1),
            None => rt.lua.globals().get::<mlua::Value>("NULL").unwrap_or(mlua::Value::Nil),
        };
        let argv: Vec<String> = cvar::tokenize(args);
        let t = match rt.lua.create_sequence_from(argv) {
            Ok(t) => t,
            Err(_) => return,
        };
        let r = rt.call_global("concommand.Run", (ply, name.to_string(), t, args.to_string()));
        if let Err(e) = r {
            rt.report_error(&e);
        }
    }

    fn process_outbox(&mut self) {
        let ntick = self.net_tick;
        for c in self.clients.iter_mut().flatten() {
            if c.resync_at.is_some_and(|t| Instant::now() >= t) {
                c.resync_at = None;
                let _ = ntick;
            }
        }
        let ready: Vec<usize> = self
            .clients
            .iter_mut()
            .flatten()
            .filter_map(|c| {
                let t = c.nw_sync_at?;
                let acked = c.snapshot_tick.is_some_and(|s| c.acked_tick >= s);
                if acked || t.elapsed() > Duration::from_secs(5) {
                    c.nw_sync_at = None;
                    Some(c.slot)
                } else {
                    None
                }
            })
            .collect();
        if let Some(rt) = &self.lua {
            for slot in ready {
                let ply = rt.entity_value(slot as u32 + 1);
                let _ = rt.call_global("__lemni_sync_nwvars", ply);
            }
            let _ = rt.call_global("__lemni_nw_flush", ());
        }
        let cmds = std::mem::take(&mut self.game.lock().outbox);
        for cmd in cmds {
            match cmd {
                EngineCmd::Sound(s) => self.emit_sound(s),
                EngineCmd::Effect(e) => self.dispatch_effect(e),
                EngineCmd::Decal { name, origin, start, entity, targets } => self.place_decal(&name, origin, start, entity, targets),
                EngineCmd::SoundAdd(_) => {}
                EngineCmd::AnimEvent { index, event, data } => self.anim_event(index as usize, event, data),
                EngineCmd::FixAngle { index, angles } => {
                    let slot = index as usize - 1;
                    if let Some(c) = self.clients.get_mut(slot).and_then(|c| c.as_mut()) {
                        c.queue_reliable(&[Msg::FixAngle { relative: false, angles }]);
                    }
                }
                EngineCmd::Print { target, kind, text } => {
                    let mut w = bitbuf::BitWriter::with_capacity(64);
                    w.write_u8(kind.clamp(1, 4));
                    w.write_cstr(&text);
                    for _ in 0..4 {
                        w.write_cstr("");
                    }
                    self.send_to(&target, &[Msg::UserMessage { msg_type: 4, data: Bits::from_writer(&w) }]);
                }
                EngineCmd::UserMessage { target, id, data, bits, .. } => {
                    self.send_to(&target, &[Msg::UserMessage { msg_type: id, data: Bits { data, bits } }]);
                }
                EngineCmd::Kick { index, reason } => {
                    let slot = index as usize - 1;
                    if let Some(c) = self.clients.get_mut(slot).and_then(|c| c.as_mut()) {
                        c.queue_reliable(&[Msg::Disconnect(reason.clone())]);
                        let net = self.net.clone();
                        c.transmit(&net, None);
                    }
                    self.drop_client(slot, &reason);
                }
                EngineCmd::SendLua { target, code } => {
                    let mut w = bitbuf::BitWriter::new();
                    w.write_u8(5);
                    w.write_cstr(&code);
                    self.send_to(&target, &[Msg::GModServerToClient(Bits::from_writer(&w))]);
                }
                EngineCmd::Net { target, data, bits, .. } => {
                    self.send_to(&target, &[Msg::GModServerToClient(Bits { data, bits })]);
                }
                EngineCmd::ClientCommand { index, command } => {
                    self.send_to(&Target::Player(index), &[Msg::StringCmd(command)]);
                }
                EngineCmd::ServerCommand(s) => self.exec(&s),
                EngineCmd::TempEnt { class, props, origin, targets } => self.generic_tempent(&class, &props, origin, targets),
                EngineCmd::EntityMessage { index, data, bits } => {
                    let class_id = {
                        let g = self.game.lock();
                        g.world.ents.get(index as usize).and_then(|e| e.as_ref()).map(|e| g.world.reg.classes[e.class].class_id)
                    };
                    if let Some(class_id) = class_id {
                        self.send_to(&Target::All, &[Msg::EntityMessage { entity: index, class_id, data: Bits { data, bits } }]);
                    }
                }
            }
        }
    }

    fn send_to(&mut self, target: &Target, msgs: &[Msg]) {
        for c in self.clients.iter_mut().flatten() {
            if c.signon < SIGNON_SPAWN {
                continue;
            }
            let idx = c.slot as u32 + 1;
            let ok = match target {
                Target::All => true,
                Target::Player(i) => *i == idx,
                Target::Players(v) => v.contains(&idx),
                Target::AllExcept(v) => !v.contains(&idx),
            };
            if ok {
                c.queue_reliable(msgs);
            }
        }
    }

    fn process_lua_console(&mut self) {
        let Some(rt) = &self.lua else { return };
        let lines = rt.take_console_queue();
        for line in lines {
            if let Some(rest) = line.strip_prefix("\u{1}kickid\u{1}") {
                let (id, reason) = rest.split_once('\u{1}').unwrap_or((rest, ""));
                let mut toks = vec!["kickid".to_string()];
                toks.extend(cvar::tokenize(id));
                self.kick_by_id(&toks, if reason.is_empty() { None } else { Some(reason.to_string()) });
                continue;
            }
            if let Some(text) = line.strip_prefix("\u{1}serverlog\u{1}") {
                let t = text.to_string();
                self.log_raw(&t);
                continue;
            }
            if let Some(rest) = line.strip_prefix("\u{1}lua_concommand\u{1}") {
                let mut parts = rest.splitn(3, '\u{1}');
                let name = parts.next().unwrap_or("").to_string();
                let caller: i64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(-1);
                let args = parts.next().unwrap_or("").to_string();
                let slot = if caller >= 0 { Some(caller as usize) } else { None };
                self.run_lua_concommand(slot, &name, &args);
            } else {
                self.exec(&line);
            }
        }
    }

    pub fn exec(&mut self, line: &str) {
        let mut stmts = cvar::split_statements(line);
        if let Some(bad) = stmts.iter().position(|s| s.len() >= cvar::COMMAND_MAX_LENGTH - 1) {
            crate::conln!("WARNING: Command too long... ignoring!\n{}", stmts[bad]);
            crate::conln!("Cbuf_AddText: buffer overflow");
            stmts.truncate(bad);
        }
        for stmt in stmts {
            let (toks, issue) = cvar::tokenize_engine(&stmt);
            match issue {
                cvar::TokenizeIssue::Overflow => {
                    crate::conln!("CCommand::Tokenize overflow COMMAND_MAX_LENGTH?");
                    continue;
                }
                cvar::TokenizeIssue::ArgcClamped => crate::conln!("CCommand::Tokenize: Encountered command which overflows the argument buffer.. Clamped!"),
                cvar::TokenizeIssue::None => {}
            }
            let Some(cmd) = toks.first() else { continue };
            let lc = cmd.to_ascii_lowercase();
            if self.run_alias(&lc) {
                continue;
            }
            if let Some(c) = self.cvars.command(&lc) {
                if c.flags & cvar::flags::CHEAT != 0 && c.flags & cvar::flags::LUA_SERVER == 0 && !self.cvars.bool("sv_cheats") {
                    crate::conln!("Can't use cheat command {} in multiplayer, unless the server has sv_cheats set to 1.", c.name);
                    continue;
                }
            }
            if self.stock_command(&lc, &toks, &stmt) {
                continue;
            }
            if self.engine_command(&lc, &toks, &stmt) {
                continue;
            }
            match lc.as_str() {
                "map" | "changelevel" => {
                    if let Some(m) = toks.get(1) {
                        if self.lua.is_some() {
                            let m = m.clone();
                            self.restart_level(&m);
                        } else {
                            self.change_level(m);
                        }
                    }
                }
                "host_workshop_map" => {
                    if let Some(id) = toks.get(1) {
                        let id = id.clone();
                        crate::workshop::host_map(self, &id);
                    } else {
                        crate::conln!("Usage: host_workshop_map <workshop id>");
                    }
                }
                "quit" | "exit" => self.quit = true,
                "nav_generate" | "nav_save" | "nav_load" | "nav_info" | "nav_clear_walkable_marks" => {
                    let op = match cmd.to_ascii_lowercase().as_str() {
                        "nav_generate" => "generate",
                        "nav_save" => "save",
                        "nav_load" => "load",
                        "nav_clear_walkable_marks" => "clearseeds",
                        _ => "info",
                    };
                    let r = crate::nextbot::nav_command(&mut self.game.lock(), op, &[]);
                    if let Some(r) = r {
                        if op != "clearseeds" {
                            crate::conln!("{r}");
                        }
                    }
                }
                "ai_graph" => {
                    let op = toks.get(1).map(|s| s.to_ascii_lowercase()).unwrap_or_else(|| "info".into());
                    let b = self.bsp.clone();
                    let r = crate::ainet::command(&mut self.game.lock(), b.as_deref(), &op);
                    crate::conln!("{r}");
                }
                "nav_mark_walkable" if toks.len() < 4 => {
                    crate::conln!("UTIL_GetListenServerHost() called from a dedicated server or single-player game.");
                    crate::conln!("ERROR: No local player!");
                }
                "nav_mark_walkable" => {
                    let args: Vec<f32> = toks.iter().skip(1).filter_map(|t| t.parse().ok()).collect();
                    let r = crate::nextbot::nav_command(&mut self.game.lock(), "seed", &args);
                    if let Some(r) = r {
                        crate::conln!("{r}");
                    }
                }
                "status" => self.print_status(),
                "stopsound" => {}
                "cvarlist" => self.print_cvarlist(toks.get(1).map(|s| s.as_str()).unwrap_or("")),
                "help" => {
                    if toks.len() < 2 {
                        crate::conln!("Usage:  help <cvarname>");
                    } else {
                        self.print_help(&toks[1]);
                    }
                }
                "lua_run" => {
                    let code = stmt.trim_start()[7.min(stmt.trim_start().len())..].trim().to_string();
                    crate::conln!("> {code}...");
                    if let Some(rt) = &self.lua {
                        rt.run_chunk("lua_run", &code);
                    }
                }
                "lua_refresh_file" => match toks.get(1) {
                    Some(p) => self.refresh_file_command(p),
                    None => crate::conln!("Usage: lua_refresh_file: <path/to/file.lua>"),
                },
                "lua_openscript" => {
                    if let (Some(name), Some(rt)) = (toks.get(1), &self.lua) {
                        crate::conln!("Running script {name}...");
                        if let Err(e) = rt.include(name) {
                            crate::conln!("{e}");
                        }
                    }
                }
                "ent_changes" => {
                    let g = self.game.lock();
                    let now = g.world.tick;
                    let mut n = 0;
                    for idx in 0..g.world.high_water {
                        let Some(e) = g.world.ents[idx].as_ref() else { continue };
                        if e.last_change + 2 >= now {
                            n += 1;
                            let def = &g.world.reg.classes[e.class];
                            let props: Vec<String> = e.changed_since(now.saturating_sub(2)).iter().take(12).map(|&p| def.flat[p as usize].name.clone()).collect();
                            crate::conln!("{idx} {} {:?}", g.classname(idx), props);
                        }
                    }
                    crate::conln!("{n} entities changed in last 2 ticks (tick {now}), high water {}", g.world.high_water);
                }
                "lemni_ent_dump" => {
                    let filter = toks.get(1).cloned().unwrap_or_default();
                    let g = self.game.lock();
                    for idx in 0..g.world.high_water {
                        let Some(e) = g.world.ents[idx].as_ref() else { continue };
                        let def = &g.world.reg.classes[e.class];
                        let cls = g.classname(idx);
                        if !filter.is_empty() && !def.name.contains(filter.as_str()) && !cls.contains(filter.as_str()) {
                            continue;
                        }
                        crate::conln!("== ent {idx} {} {} (serial {}){}", def.name, cls, e.serial, if e.dontsend { " [server]" } else { "" });
                        if e.dontsend {
                            continue;
                        }
                        let pf = toks.get(2).cloned().unwrap_or_default();
                        for (pi, v) in e.values.iter().enumerate() {
                            let pr = &def.flat[pi];
                            if !pf.is_empty() {
                                if pr.name.to_ascii_lowercase().contains(&pf.to_ascii_lowercase()) {
                                    crate::conln!("   {:<40} {:?} bits={} flags={:#x}", pr.name, v, pr.bits, pr.flags);
                                }
                            } else if *v != sendtable::Value::zero(pr) {
                                crate::conln!("   {:<40} {:?}", pr.name, v);
                            }
                        }
                    }
                }
                "lua_unimplemented" => {
                    if let Some(rt) = &self.lua {
                        for (n, c) in rt.unimplemented_report().iter().take(50) {
                            crate::conln!("{c:>8}  {n}");
                        }
                    }
                }
                "kick" | "kickid" | "kickall" | "banid" | "removeid" | "listid" | "writeid" | "addip" | "removeip" | "listip" | "writeip" => {
                    self.admin_command(&cmd, &toks, &stmt);
                }
                "lemni_fp" => {
                    if let (Some(slot), Some(tok)) = (toks.get(1).and_then(|s| s.parse::<usize>().ok()), toks.get(2)) {
                        if slot >= 1 && crate::bans::valid_token(tok) && self.clients.get(slot - 1).is_some_and(|c| c.is_some()) {
                            let tok = tok.to_ascii_lowercase();
                            self.note_identity(slot - 1, Some(&tok));
                        }
                    }
                }
                "say" => {
                    let text = stmt.trim_start()[3..].trim().trim_matches('"').to_string();
                    self.log_printf(&format!("\"Console<0><Console><Console>\" say \"{text}\""));
                    let mut w = bitbuf::BitWriter::with_capacity(64);
                    w.write_u8(0);
                    w.write_cstr(&format!("Console: {text}"));
                    w.write_u8(1);
                    w.write_u8(0);
                    w.write_u8(0);
                    self.send_to(&Target::All, &[Msg::UserMessage { msg_type: 3, data: Bits::from_writer(&w) }]);
                }
                _ if gmod::native::api::run_command(&lc, &toks[1..]) => {}
                _ if self.lua_stock_cmd(None, &lc, &toks[1..]) => {}
                _ if !self.cvars.command(&lc).is_some_and(|c| c.flags & cvar::flags::LUA_SERVER != 0) && self.static_command(&lc) => {}
                _ => {
                    let r = self.cvars.execute(&stmt, &cvar::CommandContext::default());
                    for e in r {
                        match e {
                            cvar::Executed::Unknown => crate::conln!("Unknown command \"{cmd}\""),
                            cvar::Executed::CheatVar(name) => crate::conln!("Can't use cheat cvar {name} in multiplayer, unless the server has sv_cheats set to 1."),
                            cvar::Executed::CheatCmd(name) => crate::conln!("Can't use cheat command {name} in multiplayer, unless the server has sv_cheats set to 1."),
                            cvar::Executed::Var(name) if toks.len() == 1 => self.print_help(&name),
                            _ => {}
                        }
                    }
                }
            }
        }
        self.process_lua_console();
        self.refresh_query();
    }

    fn print_cvarlist(&self, prefix: &str) {
        use cvar::flags as f;
        let abbrev = [(f::ARCHIVE, "a"), (f::SPONLY, "sp"), (f::GAMEDLL, "sv"), (f::CHEAT, "cheat"), (f::USERINFO, "user"), (f::NOTIFY, "nf"), (f::PROTECTED, "prot"), (f::PRINTABLEONLY, "print"), (f::UNLOGGED, "log"), (f::NEVER_AS_STRING, "numeric"), (f::REPLICATED, "rep"), (f::DEMO, "demo"), (f::DONTRECORD, "norecord"), (f::SERVER_CAN_EXECUTE, "server_can_execute"), (f::CLIENTCMD_CAN_EXECUTE, "clientcmd_can_execute"), (f::LUA_SERVER, "lua_server")];
        let fl = |x: u32| {
            let mut o = String::new();
            for (b, n) in abbrev {
                if x & b != 0 {
                    o.push_str(&format!(", \"{n}\""));
                }
            }
            o
        };
        let mut names = self.cvars.find_prefix(prefix);
        for b in BUILTIN_COMMANDS {
            if b.starts_with(&prefix.to_ascii_lowercase()) && !names.iter().any(|n| n.eq_ignore_ascii_case(b)) {
                names.push(b.to_string());
            }
        }
        names.sort_by_key(|n| n.to_ascii_lowercase());
        crate::conln!("cvar list");
        crate::conln!("--------------");
        names.retain(|n| self.cvars.get(n).map(|v| v.flags).or_else(|| self.cvars.command(n).map(|c| c.flags)).is_none_or(|fl| fl & (f::DEVELOPMENTONLY | f::HIDDEN) == 0));
        for n in &names {
            if let Some(v) = self.cvars.get(n) {
                let fv = cvar::parse_float(&v.value) as f64;
                let shown = if fv.abs() >= 16777216.0 { format!("{fv:.3}") } else { format!("{}", fv.trunc() as i64) };
                crate::conln!("{:<40} : {:<8} : {:<16} : {}", v.name, shown, fl(v.flags), v.help.replace(['\n', '\t'], " ").replace('"', "'"));
            } else if let Some(c) = self.cvars.command(n) {
                crate::conln!("{:<40} : {:<8} : {:<16} : {}", c.name, "cmd", "", c.help.replace(['\n', '\t'], " ").replace('"', "'"));
            } else {
                crate::conln!("{:<40} : {:<8} : {:<16} : ", n, "cmd", "");
            }
        }
        crate::conln!("--------------");
        if prefix.is_empty() {
            crate::conln!("{:>3} total convars/concommands", names.len());
        } else {
            crate::conln!("{:>3} convars/concommands for [{}]", names.len(), prefix);
        }
    }

    fn print_help(&self, name: &str) {
        if self.describe(name) {
            return;
        }
        if BUILTIN_COMMANDS.iter().any(|b| b.eq_ignore_ascii_case(name)) {
            crate::conln!("\"{}\"", name);
        } else {
            crate::conln!("help:  no cvar or command named {name}");
        }
    }

    fn print_status(&self) {
        let fmt_up = |secs: u64| {
            let (h, m, s) = (secs / 3600, (secs / 60) % 60, secs % 60);
            if h > 0 {
                format!("{h}h {m}m {s}s")
            } else if m > 0 {
                format!("{m}m {s}s")
            } else {
                format!("{s}s")
            }
        };
        let a = self.net.local_addr();
        let ip = crate::engcmds::host_ip(a.ip());
        crate::conln!("hostname: {}", self.cvars.string("hostname"));
        crate::conln!("version : {PRODUCT_VERSION}/{PROTOCOL_VERSION} {} {}", ENGINE_BUILD, if crate::steam::secure() { "secure" } else { "insecure" });
        if crate::steam::p2p_active() && self.steam_id != 0 {
            crate::conln!("address : p2p:{}", self.steam_id);
        } else {
            match crate::steam::game_server().filter(|_| crate::steam::logged_on()).and_then(|g| g.public_ip()) {
                Some(pip) => crate::conln!("udp/ip  : {}:{}  (public ip: {})", ip, a.port(), pip),
                None => crate::conln!("udp/ip  : {}:{}", ip, a.port()),
            }
        }
        if self.steam_id != 0 && crate::steam::logged_on() {
            crate::conln!("steamid : {} ({})", steam::render_steam3(self.steam_id), self.steam_id);
        }
        crate::conln!("map     : {} at: 0 x, 0 y, 0 z", self.map);
        let map_up = self.map_started.elapsed().as_secs();
        crate::conln!("uptime  : {} map, {} server", fmt_up(map_up), fmt_up(self.start.elapsed().as_secs()));
        let g = self.game.lock();
        let bots = g.players.iter().flatten().filter(|p| p.data.bot).count();
        let humans = self.clients.iter().flatten().count();
        crate::conln!("players : {} humans, {} bots ({} max)", humans, bots, self.cfg.max_players);
        crate::conln!("# userid name                uniqueid            connected ping loss state  adr");
        for (slot, p) in g.players.iter().enumerate() {
            let Some(p) = p else { continue };
            let name = format!("\"{}\"", p.data.name);
            if p.data.bot {
                crate::conln!("# {:6} {:<19} {:<19} {:<19} active", p.data.user_id, name, "BOT", "");
                continue;
            }
            let Some(c) = self.clients.get(slot).and_then(|c| c.as_ref()) else { continue };
            let el = c.connected_at.elapsed().as_secs();
            let conn = if el >= 3600 { format!("{}:{:02}:{:02}", el / 3600, (el / 60) % 60, el % 60) } else { format!("{:02}:{:02}", el / 60, el % 60) };
            let nid = if p.data.authed || !crate::steam::secure() { steam::render_steam2(c.steam_id) } else { "STEAM_ID_PENDING".to_string() };
            let state = if c.signon >= SIGNON_SPAWN { "active" } else if c.signon >= crate::session::SIGNON_CONNECTED { "spawning" } else { "connecting" };
            crate::conln!("# {:6} {:<19} {:<19} {:<9} {:4} {:4} {} {}", p.data.user_id, name, nid, conn, p.data.ping, p.data.loss.round() as i64, state, crate::net::display_addr(&c.addr));
        }
    }

    pub fn change_level(&mut self, map: &str) {
        crate::luawatch::disarm();
        let path = self.cfg.game_dir.join("maps").join(format!("{map}.bsp"));
        let vpath = format!("maps/{map}.bsp");
        let opened = if path.is_file() {
            bsp::Bsp::open(&path)
        } else if let Some(p) = self.vfs.disk_path(&vpath, vfs::PathId::Game) {
            bsp::Bsp::open(&p)
        } else if let Some(d) = self.vfs.read(&vpath, vfs::PathId::Game) {
            bsp::Bsp::from_bytes(d)
        } else {
            warn!("map {} not found at {} or in any mounted content", map, path.display());
            bsp::Bsp::open(&path)
        };
        if self.workshop_map.is_some_and(|ws| self.vfs.workshop_id_of(&vpath, vfs::PathId::Game) != Some(ws)) {
            self.workshop_map = None;
        }
        info!("changing level to {map}");
        self.map = map.to_string();
        self.cvars.set("host_map", &format!("{map}.bsp"));
        self.spawn_count += 1;
        match opened {
            Ok(b) => {
                let pak = &b.lumps[bsp::LUMP_PAKFILE];
                let (pak_file, pak_base) = if path.is_file() {
                    (path.clone(), 0u64)
                } else if let Some(p) = self.vfs.disk_path(&vpath, vfs::PathId::Game) {
                    (p, 0u64)
                } else if let Some((g, off)) = self.vfs.gma_region(&vpath, vfs::PathId::Game) {
                    (g, off)
                } else {
                    (path.clone(), 0u64)
                };
                match self.vfs.mount_bsp_pak(&pak_file, pak_base + pak.offset as u64, pak.length as u64) {
                    Ok(n) => info!("mounted map pakfile ({n} files)"),
                    Err(e) => warn!("map pakfile mount failed: {e}"),
                }
                use md5::{Digest, Md5};
                let mut h = Md5::new();
                for i in 0..bsp::HEADER_LUMPS {
                    if i != bsp::LUMP_ENTITIES {
                        h.update(b.raw_lump(i));
                    }
                }
                self.map_md5 = h.finalize().into();
                let ents = b.entities();
                {
                    let mut g = self.game.lock();
                    g.spawns = ents
                        .iter()
                        .filter(|e| matches!(e.classname(), "info_player_start" | "info_player_deathmatch" | "info_player_combine" | "info_player_rebel" | "gmod_player_start"))
                        .filter_map(|e| e.vector("origin").map(|o| (o, e.vector("angles").map(|a| a[1]).unwrap_or(0.0))))
                        .collect();
                    g.collision = bsp::CollisionModel::from_bsp(&b).ok().map(Arc::new);
                    gmod::set_point_contents(g.collision.clone().map(|cm| Arc::new(move |p: [f32; 3]| cm.point_contents(p)) as gmod::PointContentsFn));
                    gmod::set_in_world(g.collision.clone().map(|cm| Arc::new(move |p: [f32; 3]| cm.leaf_at(p).is_some_and(|l| l.cluster >= 0)) as gmod::InWorldFn));
                    g.vis = b.visibility().map(Arc::new);
                    g.vfs = Some(self.vfs.clone());
                    g.phys = Some(crate::phys::PhysState::new(&b, self.cvars.float("sv_gravity"), Some(&self.vfs)));
                    let props = crate::staticprops::load(&b, &self.vfs);
                    let water = crate::staticprops::water_volumes(&b);
                    if !water.is_empty() {
                        tracing::info!("physics: {} water volumes", water.len());
                    }
                    if let Some(p) = g.phys.as_mut() {
                        p.world.set_water(&water);
                        for sp in &props {
                            p.world.add_static(&sp.model.shape, sp.origin, sp.angles, 0);
                        }
                    }
                    g.dispcol = crate::dispcol::DispCollision::build_grouped(&b, &crate::staticprops::world_triangles(&props), &props.iter().flat_map(|p| p.model.hull_tris.iter().copied()).collect::<Vec<_>>()).map(Arc::new);
                    g.nav_bsp_size = std::fs::metadata(&path).map(|m| m.len() as u32).unwrap_or(0);
                    g.nav_path = Some(self.cfg.game_dir.join("maps").join(format!("{map}.nav")));
                    g.nav_seeds.clear();
                    let vfs = self.vfs.clone();
                    crate::nextbot::load_for_map(&mut g, &vfs, map);
                    let grav = self.cvars.float("sv_gravity");
                    crate::ainet::load_for_map(&mut g, &vfs, map, &b, &self.cfg.game_dir, grav);
                    let vfs = self.vfs.clone();
                    g.load_sounds(&vfs, map);
                    g.cluster_cache = Default::default();
                    g.sky_cluster = ents
                        .iter()
                        .find(|e| e.classname() == "sky_camera")
                        .and_then(|e| e.vector("origin"))
                        .and_then(|o| g.collision.as_ref().and_then(|cm| cm.leaf_at(o).map(|l| l.cluster as i32)))
                        .unwrap_or(-1);
                }
                let mut b = b;
                b.strip_lumps(&[
                    bsp::LUMP_PAKFILE,
                    bsp::LUMP_LIGHTING,
                    bsp::LUMP_LIGHTING_HDR,
                    bsp::LUMP_LEAF_AMBIENT_LIGHTING,
                    bsp::LUMP_LEAF_AMBIENT_LIGHTING_HDR,
                    bsp::LUMP_DISP_LIGHTMAP_SAMPLE_POSITIONS,
                    bsp::LUMP_DISP_LIGHTMAP_ALPHAS,
                    bsp::LUMP_VISIBILITY,
                    bsp::LUMP_OCCLUSION,
                    bsp::LUMP_FACEIDS,
                    bsp::LUMP_WORLDLIGHTS,
                    bsp::LUMP_WORLDLIGHTS_HDR,
                    bsp::LUMP_DISPINFO,
                    bsp::LUMP_ORIGINALFACES,
                    bsp::LUMP_PHYSDISP,
                    bsp::LUMP_PHYSCOLLIDE,
                    bsp::LUMP_DISP_VERTS,
                    bsp::LUMP_DISP_TRIS,
                    bsp::LUMP_PRIMITIVES,
                    bsp::LUMP_PRIMVERTS,
                    bsp::LUMP_PRIMINDICES,
                    bsp::LUMP_CUBEMAPS,
                    bsp::LUMP_OVERLAYS,
                    bsp::LUMP_LEAFMINDISTTOWATER,
                    bsp::LUMP_FACE_MACRO_TEXTURE_INFO,
                    bsp::LUMP_PHYSCOLLIDESURFACE,
                    bsp::LUMP_WATEROVERLAYS,
                    bsp::LUMP_LEAF_AMBIENT_INDEX,
                    bsp::LUMP_LEAF_AMBIENT_INDEX_HDR,
                ]);
                self.bsp = Some(Arc::new(b));
                {
                    let mut g = self.game.lock();
                    g.bsp = self.bsp.clone();
                    g.brush_faces.clear();
                }
                let sky = ents
                    .iter()
                    .find(|e| e.classname() == "worldspawn")
                    .and_then(|e| e.get("skyname"))
                    .unwrap_or("sky_day01_01");
                self.cvars.set("sv_skyname", sky);
            }
            Err(e) => warn!("failed to load map {map}: {e}"),
        }
        if let Some(rt) = &self.lua {
            rt.shared.lock().map = map.to_string();
        }
        self.map_started = Instant::now();
        if self.eng.maps_loaded > 0 {
            self.eng.map_changes += 1;
        }
        self.eng.maps_loaded += 1;
        self.eng.killed = false;
        self.log_level_start();
        self.exec_file("skill_manifest.cfg");
        let lvl = self.cvars.int("skill").clamp(1, 3);
        self.exec_file(&format!("skill{lvl}.cfg"));
        self.refresh_query();
    }

    fn collect_pvs_extras(&self) -> HashMap<usize, Vec<[f32; 3]>> {
        let mut out = HashMap::new();
        let Some(rt) = &self.lua else { return out };
        let f: Option<mlua::Function> = gmod::ienv(&rt.lua).get("__lemni_pvs_extras").ok();
        let Some(f) = f else { return out };
        let receivers: Vec<u32> = self.clients.iter().enumerate().filter_map(|(i, c)| c.as_ref().filter(|c| c.signon >= SIGNON_SPAWN).map(|_| i as u32 + 1)).collect();
        if receivers.is_empty() {
            return out;
        }
        let Ok(list) = rt.lua.create_sequence_from(receivers) else { return out };
        match f.call::<mlua::Value>(list) {
            Ok(mlua::Value::Table(t)) => {
                for pair in t.pairs::<i64, mlua::Table>() {
                    let Ok((idx, list)) = pair else { continue };
                    let mut v = Vec::new();
                    for p in list.sequence_values::<mlua::Table>().flatten() {
                        v.push([p.raw_get::<f64>(1).unwrap_or(0.0) as f32, p.raw_get::<f64>(2).unwrap_or(0.0) as f32, p.raw_get::<f64>(3).unwrap_or(0.0) as f32]);
                    }
                    if !v.is_empty() {
                        out.insert(idx as usize, v);
                    }
                }
            }
            Ok(_) => {}
            Err(e) => rt.report_error(&e),
        }
        out
    }

    fn sync_view_entities(&mut self) {
        let g = self.game.lock();
        for c in self.clients.iter_mut().flatten() {
            if c.signon < SIGNON_SPAWN {
                continue;
            }
            let me = c.slot as u32 + 1;
            let want = match g.world.get(me as usize, "m_hViewEntity") {
                Some(sendtable::Value::Int(h)) if (*h as i64 & 0x7fffff) != 0x7fffff => {
                    let i = (*h & 0x1fff) as u32;
                    if i != 0 && g.world.ents.get(i as usize).is_some_and(|e| e.is_some()) { i } else { me }
                }
                _ => me,
            };
            let cur = if c.view_ent == 0 { me } else { c.view_ent };
            if want != cur {
                c.view_ent = want;
                c.queue_reliable(&[Msg::SetView(want)]);
            }
        }
    }

    fn send_frames(&mut self) {
        const MAX_DELTA_AGE: u32 = 256;
        const MAX_SNAPSHOT_TEMPENTS: usize = 64;
        const MAX_SNAPSHOT_SOUNDS: usize = 32;
        const PAR_SEND_MIN: usize = 48;
        use rayon::prelude::*;
        if self.clients.iter().all(|c| c.is_none()) {
            self.game.lock().world.tick = self.net_tick as u32;
            return;
        }
        let pvs_extras = self.collect_pvs_extras();
        let pvs_extras = &pvs_extras;
        let tick_msg = self.tick_msg();
        let net = self.net.clone();
        net.set_split_rate(self.cvars.float("net_splitpacket_maxrate"));
        let game = self.game.clone();
        let mut g = game.lock();
        g.world.tick = self.net_tick as u32;
        let held: Vec<usize> = g.players.iter().flatten().filter_map(|p| p.active).filter(|&w| w > 0).collect();
        for w in held {
            if g.world.ents.get(w).is_some_and(|e| e.is_some()) {
                g.touch_weapon_animtime(w);
            }
        }
        g.sync_baselines();
        let wall = Instant::now();
        let mut sinces: Vec<u32> = self
            .clients
            .iter()
            .flatten()
            .filter(|c| c.snapshot_tick.is_some() && c.signon >= SIGNON_SPAWN && wall >= c.next_send)
            .filter_map(|c| {
                let a = c.acked_tick.max(0) as u32;
                if (self.net_tick as u32).wrapping_sub(a) > MAX_DELTA_AGE {
                    return None;
                }
                c.frames.get(a).map(|_| a)
            })
            .collect();
        sinces.sort_unstable();
        sinces.dedup();
        let ft0 = Instant::now();
        let mut cache = g.world.build_cache(&sinces);
        let ft1 = Instant::now();
        let ntick = self.net_tick as u32;
        let need_full = self.clients.iter().flatten().any(|c| c.signon >= SIGNON_SPAWN && wall >= c.next_send && (ntick.wrapping_sub(c.acked_tick.max(0) as u32) > MAX_DELTA_AGE || c.frames.get(c.acked_tick.max(0) as u32).is_none()));
        if need_full {
            g.world.fill_full_cache(&mut cache);
        }
        let ft2 = Instant::now();
        let tx = g.transmit_info();
        let tx = &tx;
        let maxrate = self.cvars.float("sv_maxrate");
        let minrate = self.cvars.float("sv_minrate").max(1000.0);
        let pipeline = self.cvars.int("net_reliable_pipeline").clamp(1, 15) as usize;
        let burst = self.cvars.int("net_reliable_burst").clamp(0, 32) as usize;
        let tick_budget_div = (self.cfg.tickrate as f32).max(1.0);
        let signon_rate = self.cvars.float("net_signon_rate").max(0.0);
        let minupd = self.cvars.float("sv_minupdaterate").max(1.0);
        let maxupd = self.cvars.float("sv_maxupdaterate").max(minupd).min(self.cfg.tickrate).max(1.0);
        let minupd = minupd.min(maxupd);
        let ft3 = Instant::now();
        self.fphase[0] += (ft1 - ft0).as_secs_f64();
        self.fphase[1] += (ft2 - ft1).as_secs_f64();
        self.fphase[2] += (ft3 - ft2).as_secs_f64();
        if crate::env_flag("LEMNI_FDEBUG") && self.net_tick % 66 == 0 {
            let bytes: usize = cache.delta.values().map(|e| e.0.len()).sum();
            info!("fdebug sinces {:?} now {} delta entries {} bytes {} net_limit {} took {:.3}ms", sinces, g.world.tick, cache.delta.len(), bytes, g.world.net_limit(), (ft1 - ft0).as_secs_f64() * 1000.0);
            for idx in [1usize, 2] {
                if let Some(e) = g.world.ents.get(idx).and_then(|e| e.as_ref()) {
                    let flat = &g.world.reg.classes[e.class].flat;
                    let names: Vec<&str> = e.changed_since(g.world.tick.saturating_sub(1)).iter().map(|&p| flat[p as usize].name.as_str()).collect();
                    info!("fdebug changed ent {idx}: {} {:?}", names.len(), names);
                }
            }
            for c in self.clients.iter().flatten().take(3) {
                info!("fdebug slot {} signon {} acked {} snap {:?} frames {:?}", c.slot, c.signon, c.acked_tick, c.snapshot_tick, c.frames.ticks());
            }
        }
        let stamp_now = g.stamp;
        let tables = &g.tables;
        let lua_plain = g.lua_plain.as_ref();
        let world = &g.world;
        let classnames = &g.classnames;
        let cache = &cache;
        let mut due: Vec<&mut crate::session::Client> = Vec::with_capacity(self.clients.len());
        for c in self.clients.iter_mut().flatten() {
            if c.signon >= SIGNON_SPAWN && wall < c.next_send {
                c.chan.note_choked();
            } else {
                due.push(c);
            }
        }
        let par = due.len() >= PAR_SEND_MIN;
        let maxp = self.cfg.max_players as usize;
        let job = |c: &mut crate::session::Client| {
            let mut w = bitbuf::BitWriter::with_capacity(512);
            proto::msg::encode(&tick_msg, &mut w);
            if let (Some(snap), true) = (c.snapshot_tick, c.signon >= SIGNON_SPAWN) {
                let acked = c.acked_tick.max(0) as u32;
                let waiting_snapshot = c.acked_tick < snap && c.signon < SIGNON_FULL;
                if let Some(st) = c.signon_rec {
                    if c.acked_tick >= snap {
                        if c.frames.get(acked).is_none() {
                            c.frames.retag(st, acked);
                        }
                        c.signon_rec = None;
                    }
                }
                c.frames.ack(acked);
                let now = world.tick;
                let base = if now.wrapping_sub(acked) > MAX_DELTA_AGE { None } else { c.frames.get(acked) };
                let full_pending = match c.full_wait {
                    Some((t, _)) if c.acked_tick >= 0 && c.acked_tick as u32 >= t => {
                        c.full_wait = None;
                        false
                    }
                    Some((_, at)) => !(at.elapsed() > Duration::from_secs(2) && c.last_packet.elapsed() < Duration::from_millis(100)),
                    None => false,
                };
                if !waiting_snapshot && !full_pending && (base.is_some() || now.wrapping_sub(c.last_full) >= 8) {
                    if base.is_none() {
                        c.last_full = now;
                        if c.signon >= SIGNON_FULL {
                            c.full_wait = Some((now, Instant::now()));
                        }
                    }
                    while let Some(&(t, st)) = c.sent_stamps.front() {
                        if t <= acked {
                            c.table_acked = c.table_acked.max(st);
                            c.sent_stamps.pop_front();
                        } else {
                            break;
                        }
                    }
                    if stamp_now > c.table_acked {
                        for (i, t) in tables.tables.iter().enumerate() {
                            let t = if c.nopack && i == TABLE_CLIENT_LUA_FILES { lua_plain.unwrap_or(t) } else { t };
                            if let Some(m) = t.update_message(&t.changed_since(c.table_acked)) {
                                proto::msg::encode(&m, &mut w);
                            }
                        }
                    }
                    c.sent_stamps.push_back((now, stamp_now));
                    if c.sent_stamps.len() > 256 {
                        c.sent_stamps.pop_front();
                    }
                    let viewer = c.slot + 1;
                    let eye = tx.eyes.get(viewer).copied().unwrap_or([0.0; 3]);
                    let row = tx.viewer_row_extra(eye, pvs_extras.get(&viewer));
                    static PSN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                    if c.slot == 0 && crate::env_flag("LEMNI_FDEBUG") && PSN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 10 == 5 {
                        let st = world.packet_stats(base, cache, viewer, |i| tx.visible(i, viewer, row.as_deref()));
                        let top: Vec<String> = st.iter().take(12).map(|(n, cnt, db, eb)| format!("{n}:{cnt}/{}B/{}B", db / 8, eb / 8)).collect();
                        tracing::info!("fdebug pstats base {:?} now {} {:?}", base.map(|b| b.tick), now, top);
                    }
                    let recreate = c.recreate_pending && base.is_some();
                    if recreate {
                        c.recreate_pending = false;
                    }
                    let hold = match c.hold_scripted {
                        Some(t) if wall < t => true,
                        Some(_) => {
                            c.hold_scripted = None;
                            false
                        }
                        None => c.signon < SIGNON_FULL,
                    };
                    let (m, rec) = world.packet_entities_ex(base, cache, viewer, |i| {
                        let delayed = hold && world.is_scripted(i)
                            && classnames.get(&i).map(String::as_str) != Some("env_skypaint");
                        !delayed && tx.visible(i, viewer, row.as_deref())
                    }, |i| recreate && i > maxp);
                    proto::msg::encode(&m, &mut w);
                    if recreate {
                        c.frames.clear();
                    }
                    c.frames.push(rec);
                    if !c.te_q.is_empty() {
                        let from = c.te_q.len().saturating_sub(MAX_SNAPSHOT_TEMPENTS);
                        let mut tw = bitbuf::BitWriter::new();
                        tempent::write_shared(&world.reg, c.te_q[from..].iter().map(|t| &**t), &mut tw);
                        let num = (c.te_q.len() - from) as u8;
                        proto::msg::encode(&Msg::TempEntities { num, data: proto::msg::Bits::from_writer(&tw) }, &mut w);
                        c.te_q.clear();
                    }
                    if !c.snd_q.is_empty() {
                        let n = c.snd_q.len().min(MAX_SNAPSHOT_SOUNDS);
                        proto::msg::encode(&proto::sound::unreliable_msg(&c.snd_q[..n]), &mut w);
                        let drop = c.snd_q.len().saturating_sub(n + MAX_SNAPSHOT_SOUNDS);
                        c.snd_q.drain(..n + drop);
                    }
                }
            }
            for m in c.unreliable.drain(..) {
                proto::msg::encode(&m, &mut w);
            }
            c.chan.pipeline = pipeline;
            let mut bytes = c.transmit(&net, Some(&w)) as f32;
            if burst > 0 {
                let mut rate = c.rate.max(minrate);
                if maxrate > 0.0 {
                    rate = rate.min(maxrate);
                }
                if c.signon < SIGNON_FULL && signon_rate > rate && c.chan.loss < 0.02 {
                    rate = signon_rate;
                }
                let budget = rate / tick_budget_div;
                let mut spent = bytes;
                let mut n = 0;
                while n < burst && spent < budget && c.chan.can_send_more_reliable() {
                    let b = c.transmit(&net, None) as f32;
                    spent += b;
                    n += 1;
                }
                bytes = spent;
            }
            if c.signon >= SIGNON_SPAWN {
                let mut rate = c.rate.max(minrate);
                if maxrate > 0.0 {
                    rate = rate.min(maxrate);
                }
                let upd = c.update_rate.clamp(minupd, maxupd);
                let wait = ((bytes + UDP_HEADER_BYTES) / rate).max(1.0 / upd - 0.001);
                let base = c.next_send.max(wall);
                c.next_send = base + Duration::from_secs_f32(wait.min(1.0));
            }
        };
        if par {
            due.into_par_iter().for_each(job);
        } else {
            due.into_iter().for_each(job);
        }
    }

    fn drop_timed_out(&mut self) {
        let limit = self.cvars.float("sv_timeout").max(5.0);
        let timed_out: Vec<usize> = self
            .clients
            .iter()
            .flatten()
            .filter(|c| c.last_packet.elapsed().as_secs_f32() > if c.signon >= SIGNON_FULL { limit } else { limit.max(90.0) })
            .map(|c| c.slot)
            .collect();
        for slot in timed_out {
            self.drop_client(slot, "timed out");
        }
    }

    fn register_gamemode_settings(&self) {
        let (_, dirs) = self.vfs.find("gamemodes/*", vfs::PathId::Game);
        for gm in dirs {
            let Some(d) = self.vfs.read(&format!("gamemodes/{gm}/{gm}.txt"), vfs::PathId::Game) else { continue };
            let Some((_, gmod::kv::KvValue::Block(items))) = gmod::kv::parse(&String::from_utf8_lossy(&d), false) else { continue };
            let Some((_, gmod::kv::KvValue::Block(settings))) = items.into_iter().find(|(k, _)| k.eq_ignore_ascii_case("settings")) else { continue };
            for (_, v) in settings {
                let gmod::kv::KvValue::Block(fields) = v else { continue };
                let get = |n: &str| fields.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).and_then(|(_, v)| match v {
                    gmod::kv::KvValue::Str(s) => Some(s.clone()),
                    _ => None,
                });
                let Some(name) = get("name").filter(|n| !n.is_empty()) else { continue };
                let def = get("default").unwrap_or_default();
                let def = if def.contains('.') { def.trim().parse::<f32>().map(|f| format!("{f:.6}")).unwrap_or(def) } else { def };
                let help = get("help").unwrap_or_default();
                let mut fl = cvar::flags::ARCHIVE | cvar::flags::NOTIFY | cvar::flags::LUA_SERVER;
                if get("replicate").map(|r| r.trim() != "0").unwrap_or(true) {
                    fl |= cvar::flags::REPLICATED;
                }
                match self.cvars.get(&name) {
                    Some(v) if v.flags & cvar::flags::LUA_SERVER == 0 && self.cvars.take_placeholder(&name) => {
                        self.cvars.redefine(&name, &def, fl | (v.flags & cvar::flags::PROTECTED), &help, None, None);
                    }
                    Some(_) => {}
                    None => {
                        self.cvars.register(&name, &def, fl, &help);
                    }
                }
            }
        }
    }

    fn mount_gamemode_content(&self) {
        for m in self.vfs.mounts() {
            if m.name.starts_with("gamemode_content:") {
                self.vfs.unmount(&m.name);
            }
        }
        let mut gm = self.cvars.string("gamemode").to_ascii_lowercase();
        let mut seen = std::collections::HashSet::new();
        while !gm.is_empty() && seen.insert(gm.clone()) {
            let dir = self.cfg.game_dir.join("gamemodes").join(&gm).join("content");
            if dir.is_dir() && self.vfs.mount_dir(&format!("gamemode_content:{gm}"), vfs::Tag::Addon, &dir).is_ok() {
                info!("mounted gamemode content {}", dir.display());
            }
            let base = self
                .vfs
                .read(&format!("gamemodes/{gm}/{gm}.txt"), vfs::PathId::Game)
                .and_then(|d| match gmod::kv::parse(&String::from_utf8_lossy(&d), false) {
                    Some((_, gmod::kv::KvValue::Block(items))) => items.into_iter().find(|(k, _)| k.eq_ignore_ascii_case("base")).and_then(|(_, v)| match v {
                        gmod::kv::KvValue::Str(s) => Some(s.trim().to_ascii_lowercase()),
                        _ => None,
                    }),
                    _ => None,
                })
                .unwrap_or_default();
            gm = base;
        }
    }

    pub fn load_lua_archive(&mut self) {
        let mut m = std::collections::HashMap::new();
        if let Ok(text) = std::fs::read_to_string(self.cfg.game_dir.join("cfg").join("server.vdf")) {
            let toks: Vec<String> = cvar::tokenize(&text.replace(['{', '}'], " "));
            let mut it = toks.into_iter().skip(1);
            while let (Some(k), Some(v)) = (it.next(), it.next()) {
                m.insert(k.to_ascii_lowercase(), v);
            }
        }
        gmod::set_lua_archive_saved(m);
    }

    pub fn save_lua_archive(&mut self) {
        let mut vars = self.cvars.with_flag(cvar::flags::LUA_ARCHIVE);
        vars.retain(|v| v.flags & cvar::flags::LUA_SERVER != 0);
        if vars.is_empty() {
            return;
        }
        vars.sort_by_key(|v| v.name.to_ascii_lowercase());
        let mut out = String::from("\"CVars\"\n{\n");
        for v in vars {
            out.push_str(&format!("\t\"{}\"\t\t\"{}\"\n", v.name, v.value.replace('"', "")));
        }
        out.push_str("}\n");
        if self.lua_archive_written.as_deref() == Some(out.as_str()) {
            return;
        }
        let _ = std::fs::write(self.cfg.game_dir.join("cfg").join("server.vdf"), &out);
        self.lua_archive_written = Some(out);
    }

    pub fn boot_lua(&mut self) {
        self.load_lua_archive();
        self.cmd_fns = None;
        self.voice.hook = None;
        self.mount_gamemode_content();
        self.register_gamemode_settings();
        let out: gmod::Output = Arc::new(|s: &str| crate::console::write(s));
        let data_dir = self.cfg.data_dir.clone().unwrap_or_else(|| self.cfg.game_dir.join("data"));
        let _ = std::fs::create_dir_all(&data_dir);
        gmod::set_default_max_players(self.cfg.max_players);
        let rt = match gmod::Runtime::new(self.vfs.clone(), self.cvars.clone(), out, data_dir) {
            Ok(rt) => rt,
            Err(e) => {
                warn!("lua runtime failed to start: {e}");
                return;
            }
        };
        let _ = rt.lua.globals().set("__lemni_smooth_vehicles", physics::vehicle::smooth());
        {
            let mut sh = rt.shared.lock();
            sh.map = self.map.clone();
            sh.max_players = self.cfg.max_players;
            sh.tick_interval = self.cfg.interval() as f64;
        }
        rt.set_engine(Box::new(crate::game::GameEngine(self.game.clone())));
        gmod::set_direct_engine(Some(Arc::new(crate::game::GameEngine(self.game.clone())) as gmod::DirectEngine));
        let gm = self.cvars.string("gamemode");
        {
            let mut lp: *mut std::ffi::c_void = std::ptr::null_mut();
            unsafe {
                let _ = rt.lua.exec_raw::<()>((), |l| lp = l as *mut std::ffi::c_void);
            }
            crate::luawatch::set_state(lp);
            let q = crate::luawatch::load_quarantine();
            if !q.is_empty() {
                if let Ok(t) = rt.lua.create_table() {
                    for (i, (s, a, b)) in q.iter().enumerate() {
                        if let Ok(e) = rt.lua.create_table() {
                            let _ = e.raw_set(1, s.as_str());
                            let _ = e.raw_set(2, *a);
                            let _ = e.raw_set(3, *b);
                            let _ = t.raw_set(i + 1, e);
                        }
                    }
                    let _ = rt.lua.globals().set("__lemni_quarantine", t);
                }
                warn!("{} hooks or timers are quarantined because they crashed or froze the server before (data/lemni_quarantine.txt)", q.len());
            }
        }
        let t = Instant::now();
        vfs::set_frozen(true);
        let ok = rt.boot_server(&gm);
        vfs::set_frozen(false);
        let errors = rt.shared.lock().errors;
        info!("lua boot {} in {:?} ({} errors)", if ok { "ok" } else { "failed" }, t.elapsed(), errors);
        self.lua = Some(rt);
        crate::workshop::register_auto_downloads(self);
        self.spawn_map_entities();
        if let Some(rt) = &self.lua {
            rt.hook_call("InitPostEntity", ());
            let _ = rt.call_global("__lemni_run_map_luarun", ());
        }
        self.register_sky_downloads();
        self.sync_lua_tables();
        trim_memory();
    }

    pub fn run(&mut self) {
        crate::set_ftz_daz();
        #[cfg(windows)]
        unsafe {
            windows_sys::Win32::Media::timeBeginPeriod(1);
        }
        let tick_interval = Duration::from_secs_f64(1.0 / self.cfg.tickrate as f64);
        let mut next = Instant::now();
        while !self.quit && !crate::watchdog::close_requested() {
            crate::luawatch::beat();
            crate::steam::frame(self);
            while let Ok(line) = self.console_rx.try_recv() {
                self.exec(&line);
            }
            let reqs: Vec<crate::rcon::RconRequest> = self.rcon_rx.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
            for req in reqs {
                crate::console::begin_capture();
                let mut body = req.command.clone();
                if body.len() > cvar::COMMAND_MAX_LENGTH - 1 {
                    let mut cut = cvar::COMMAND_MAX_LENGTH - 1;
                    while !body.is_char_boundary(cut) {
                        cut -= 1;
                    }
                    body.truncate(cut);
                }
                self.exec(&body);
                self.process_lua_console();
                self.process_outbox();
                if !req.internal && self.cvars.float("sv_rcon_log") >= 0.5 {
                    crate::conln!("rcon from \"{}\": command \"{}\"", req.from, req.command);
                }
                let out = crate::console::end_capture();
                let _ = req.reply.send(out);
            }
            wait_until(next);
            if !self.eng.killed {
                let pending = self.inbound.len();
                for _ in 0..pending {
                    match self.inbound.try_recv() {
                        Ok(Inbound::Connectionless { from, data }) => self.handle_connectionless(from, &data),
                        Ok(Inbound::Netchan { from, data }) => {
                            let ti = Instant::now();
                            self.handle_netchan(from, &data);
                            self.fphase[3] += ti.elapsed().as_secs_f64() * 1000.0;
                        }
                        Err(_) => break,
                    }
                }
            }
            if self.eng.killed {
                next += tick_interval;
                if next < Instant::now() {
                    next = Instant::now();
                }
                continue;
            }
            let work_start = Instant::now();
            self.tick += 1;
            self.net_tick += 1;
            {
                let mut g = self.game.lock();
                g.tick = self.tick;
                g.curtime = self.net_tick as f64 * self.cfg.interval() as f64;
                g.world.time = g.curtime;
                let dt = self.cfg.interval() as f64;
                let vms: Vec<(usize, f64)> = g.players.iter().flatten().flat_map(|p| p.viewmodels.map(|v| (v, (p.mv.tick_base - 1).max(0) as f64 * dt))).filter(|&(v, _)| v > 0).collect();
                let now = g.curtime;
                for (vm, t) in vms {
                    if g.world.ents.get(vm).is_some_and(|e| e.is_some()) {
                        g.curtime = if t > 0.0 { t } else { now };
                        g.anim_frame_advance(vm);
                    }
                }
                g.curtime = now;
            }
            self.frame_time = self.cfg.interval();
            let t0 = Instant::now();
            let mut pt = t0;
            let mut lap = |slot: usize, pd: &mut [f64; 16]| {
                let n = Instant::now();
                pd[slot] += (n - pt).as_secs_f64();
                pt = n;
            };
            let mut pd = self.pdetail;
            let pd_before = self.pdetail;
            if let Some(rt) = &self.lua {
                for c in crate::luawatch::take_pending() {
                    crate::luawatch::note_added();
                    warn!("the hook or timer defined at {}:{} froze the server ({}) and was removed (data/lemni_quarantine.txt)", c.source, c.first, c.at);
                    let _ = rt.call_global("__lemni_quarantine_add", (c.source.clone(), c.first, c.last));
                }
                if crate::luawatch::quarantine_count() > 0 && self.net_tick % 128 == 0 {
                    let _ = rt.call_global("__lemni_quarantine_scan", ());
                }
                let now = self.net_tick as f64 * self.cfg.interval() as f64;
                rt.think_at(now, self.frame_time as f64, self.net_tick as u64);
                rt.hook_call("Think", ());
                rt.run_timers(now);
                let _ = rt.call_global("__lemni_remove_pending", ());
                rt.hook_call("Tick", ());
                lap(0, &mut pd);
                let _ = rt.call_global("__lemni_ent_think", now);
                lap(1, &mut pd);
                let _ = rt.call_global("__lemni_players_think", ());
                lap(2, &mut pd);
            }
            self.pump_lua_net_events();
            lap(3, &mut pd);
            self.run_bot_cmds();
            lap(4, &mut pd);
            self.bans_tick();
            self.update_net_stats();
            self.run_map_io();
            lap(5, &mut pd);
            self.run_physics_frame();
            lap(6, &mut pd);
            self.nav_block_frame();
            self.dispatch_physics_events();
            self.dispatch_vehicle_events();
            lap(7, &mut pd);
            self.run_touches();
            self.acoustics_tick();
            self.voicefx_pump();
            self.traffic_publish();
            gmod::native::api::run_ticks();
            lap(8, &mut pd);
            {
                let mut g = self.game.lock();
                g.observer_think();
                g.update_area_bits();
            }
            self.lag_update();
            lap(9, &mut pd);
            self.pdetail[..10].copy_from_slice(&pd[..10]);
            if self.tick % 8 == 0 {
                self.game.lock().sync_player_resource();
            }
            let served = crate::net::INFO_SERVED.swap(0, std::sync::atomic::Ordering::Relaxed).min(16);
            for _ in 0..served {
                self.update_game_description();
            }
            if self.tick % 66 == 11 {
                let gp = self.cvars.int("lemni_lua_gc_pause").clamp(50, 1000);
                if gp != self.gc_pause_applied {
                    self.gc_pause_applied = gp;
                    if let Some(rt) = &self.lua {
                        let _ = rt.lua.load(format!("collectgarbage('setpause', {gp})")).exec();
                    }
                }
            }
            let ap = self.cvars.float("lemni_auto_purge");
            if ap > 0.0 {
                let period = ((ap as f64 * 60.0) / self.cfg.interval() as f64).round().max(1.0) as u64;
                if self.tick % period == period / 2 {
                    self.cmd_lemni_purge();
                }
            }
            let every = (2.0 / self.cfg.interval()).round().max(1.0) as u64;
            if self.tick % every == 1 {
                self.update_game_description();
            }
            if self.tick % 66 == 33 && self.cfg.lua_refresh {
                if let Some(rt) = &self.lua {
                    rt.autorefresh();
                }
            }
            if self.tick % 33 == 16 {
                self.client_lua_refresh();
            }
            let t1 = Instant::now();
            self.process_lua_console();
            self.broadcast_cvar_changes();
            self.process_outbox();
            self.sync_lua_tables();
            self.broadcast_table_changes();
            let t2 = Instant::now();
            self.sync_view_entities();
            crate::sound::flush_sound_stops(self);
            {
                let sd = if self.cvars.bool("lemni_entity_streaming") { self.cvars.float("lemni_entity_streaming_distance").max(256.0) } else { 0.0 };
                gmod::DECOMPRESS_PROTECT.store(self.cvars.bool("anti_decompress_crash"), std::sync::atomic::Ordering::Relaxed);
                let esp = self.cvars.bool("anti_esp");
                let mut gl = self.game.lock();
                gl.stream_distance = sd;
                gl.anti_esp = esp;
                drop(gl);
            }
            self.send_frames();
            {
                let mut g = self.game.lock();
                g.world.tick = self.net_tick as u32 + 1;
                for (s, p) in g.players.iter_mut().enumerate() {
                    if let Some(p) = p {
                        if p.fixangle && self.clients.get(s).is_some_and(|c| c.is_some()) {
                            p.fixangle = false;
                        }
                    }
                }
            }
            let t3 = Instant::now();
            self.phase[0] += (t1 - t0).as_secs_f64();
            self.phase[1] += (t2 - t1).as_secs_f64();
            self.phase[2] += (t3 - t2).as_secs_f64();
            self.phase[3] += (t0 - work_start).as_secs_f64();
            if self.tick % 66 == 0 {
                self.drop_timed_out();
            }
            let trim_at = Instant::now();
            let trimmed = self.tick % 1980 == 990 && self.cvars.bool("lemni_trim_memory");
            if trimmed {
                trim_memory();
            }
            let trim_time = trim_at.elapsed();
            if self.tick % 66 == 7 && crate::updater::UPDATE_READY.load(std::sync::atomic::Ordering::Relaxed) && crate::settings::get().update_restart_when_empty {
                let humans = self.clients.iter().flatten().count();
                if humans == 0 {
                    self.empty_ticks += 66;
                    if self.empty_ticks >= 66 * 30 {
                        tracing::info!("Server is empty, restarting into the downloaded Lemni SRCDS update");
                        crate::updater::RESTART_FOR_UPDATE.store(true, std::sync::atomic::Ordering::Relaxed);
                        self.quit = true;
                    }
                } else {
                    self.empty_ticks = 0;
                }
            }
            let work = work_start.elapsed();
            if work.as_secs_f64() > 0.04 && self.cvars.float("lemni_perf") >= 1.0 {
                let names = ["hooks/timers", "ent_think", "players_think", "net_events", "bot_cmds", "map_io", "physics", "phys_events", "touches", "observer/lag", "cmd_lua_pre", "cmd_move", "cmd_lua_post"];
                let parts: Vec<String> = names.iter().enumerate().filter(|(i, _)| self.pdetail[*i] - pd_before[*i] > 0.001).map(|(i, nm)| format!("{nm} {:.1}", (self.pdetail[i] - pd_before[i]) * 1000.0)).collect();
                crate::conln!(
                    "lemni_perf: slow tick {:.1} ms | {} | console/outbox {:.1} | frames {:.1} | pre {:.1} | trim {:.1}{}",
                    work.as_secs_f64() * 1000.0,
                    parts.join(", "),
                    (t2 - t1).as_secs_f64() * 1000.0,
                    (t3 - t2).as_secs_f64() * 1000.0,
                    (t0 - work_start).as_secs_f64() * 1000.0,
                    trim_time.as_secs_f64() * 1000.0,
                    if trimmed { " (memory trim)" } else { "" }
                );
            }
            self.eng.busy = self.eng.busy * 0.95 + 0.05 * (work.as_secs_f64() / tick_interval.as_secs_f64()).min(1.0);
            gmod::set_net_listeners(self.clients.iter().any(|c| c.is_some()) || self.game.lock().players.iter().flatten().any(|p| !p.data.bot));
            {
                let now = Instant::now();
                self.eng.ticks.push_back((now, (work.as_secs_f64() * 1000.0) as f32));
                while self.eng.ticks.front().is_some_and(|(t, _)| now.duration_since(*t).as_secs() >= 61) {
                    self.eng.ticks.pop_front();
                }
            }
            self.perf.0 += work.as_secs_f64();
            self.perf.1 = self.perf.1.max(work.as_secs_f64());
            self.perf.2 += 1;
            if self.perf.2 % 66 == 0 {
                let gen = self.cvars.generation();
                if gen != self.lua_archive_gen {
                    self.lua_archive_gen = gen;
                    self.save_lua_archive();
                }
            }
            if self.perf.2 >= 660 {
                if self.cvars.float("lemni_perf") >= 1.0 {
                    let n = self.perf.2 as f64;
                    let names = ["hooks/timers", "ent_think", "players_think", "net_events", "bot_cmds", "map_io", "physics", "phys_events", "touches", "observer/lag", "cmd_lua_pre", "cmd_move", "cmd_lua_post", "phys_pre", "phys_step", "phys_post"];
                    let parts: Vec<String> = names.iter().enumerate().map(|(i, nm)| format!("{nm} {:.3}", self.pdetail[i] / n * 1000.0)).collect();
                    let pst = self.game.lock().phys.as_ref().map(|p| p.world.stats());
                    crate::conln!("lemni_perf: phys bodies/awake/pairs/active/joints {:?}", pst);
                    crate::conln!(
                        "lemni_perf: tick avg {:.3} ms max {:.3} ms | {} | tables/outbox {:.3} | frames {:.3}",
                        self.perf.0 / n * 1000.0,
                        self.perf.1 * 1000.0,
                        parts.join(", "),
                        self.phase[1] / n * 1000.0,
                        self.phase[2] / n * 1000.0
                    );
                }
                self.pdetail = [0.0; 16];
                let in_game = self.game.lock().players.iter().filter(|p| p.is_some()).count().max(self.player_count());
                if in_game > 0 {
                    info!(
                        "perf: {} players, tick avg {:.3} ms, max {:.3} ms ({:.1}% of {:.1} ms budget)",
                        in_game,
                        self.perf.0 / self.perf.2 as f64 * 1000.0,
                        self.perf.1 * 1000.0,
                        self.perf.0 / self.perf.2 as f64 / tick_interval.as_secs_f64() * 100.0,
                        tick_interval.as_secs_f64() * 1000.0
                    );
                    let n = self.perf.2 as f64;
                    info!(
                        "frame phases (avg ms): delta cache {:.3} full cache {:.3} transmit {:.3} inbound {:.3}",
                        self.fphase[0] / n * 1000.0,
                        self.fphase[1] / n * 1000.0,
                        self.fphase[2] / n * 1000.0,
                        self.fphase[3] / n
                    );
                    info!(
                        "perf phases (avg ms): lua {:.3} tables/outbox {:.3} frames {:.3} pre {:.3}",
                        self.phase[0] / n * 1000.0,
                        self.phase[1] / n * 1000.0,
                        self.phase[2] / n * 1000.0,
                        self.phase[3] / n * 1000.0
                    );
                }
                self.perf = (0.0, 0.0, 0);
                self.phase = [0.0; 4];
                self.fphase = [0.0; 4];
            }
            next += tick_interval;
            if Instant::now() > next + tick_interval * 8 {
                next = Instant::now();
            }
        }
    }
}

fn title_case(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn md5_pseudo_random(seed: u32) -> u32 {
    use md5::{Digest, Md5};
    let d = Md5::digest(seed.to_le_bytes());
    u32::from_le_bytes([d[6], d[7], d[8], d[9]])
}

const BUILTIN_COMMANDS: &[&str] = &["map", "changelevel", "host_workshop_map", "quit", "exit", "nav_generate", "nav_save", "nav_load", "nav_info", "nav_clear_walkable_marks", "ai_graph", "nav_mark_walkable", "status", "lua_run", "lua_openscript", "lua_refresh_file", "kick", "say", "stopsound", "help", "cvarlist", "ent_dump"];

struct CmdIo(*mut f64);

impl CmdIo {
    fn set(&self, i: usize, v: f64) {
        if i < 40 {
            unsafe { *self.0.add(i) = v }
        }
    }

    fn get(&self, i: usize) -> f64 {
        if i < 40 {
            unsafe { *self.0.add(i) }
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy)]
struct CmdCv {
    settings: movement::Settings,
    max_move: f32,
    spec: (f32, f32, f32, f32, bool),
    corr: i32,
}

#[cfg(not(feature = "sysalloc"))]
extern "C" {
    fn mi_collect(force: bool);
}

#[cfg(not(feature = "sysalloc"))]
pub fn trim_memory() {
    rayon::broadcast(|_| unsafe { mi_collect(true) });
    unsafe { mi_collect(true) };
}

#[cfg(feature = "sysalloc")]
pub fn trim_memory() {}

fn download_allowed(name: &str) -> bool {
    let n = name.replace('\\', "/").to_ascii_lowercase();
    if n.is_empty() || n.starts_with('/') || n.contains("..") || n.contains(':') {
        return false;
    }
    let ext = n.rsplit('.').next().unwrap_or("");
    !matches!(ext, "lua" | "dll" | "so" | "exe" | "cfg" | "ini" | "bat" | "sh" | "dylib" | "zip" | "db" | "sql")
}

#[cfg(windows)]
fn precise_sleep(d: Duration) -> bool {
    use windows_sys::Win32::System::Threading::{CreateWaitableTimerExW, SetWaitableTimer, WaitForSingleObject, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE};
    thread_local! {
        static TIMER: usize = unsafe { CreateWaitableTimerExW(std::ptr::null(), std::ptr::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, 0x1F0003) as usize };
    }
    let h = TIMER.with(|t| *t);
    if h == 0 {
        return false;
    }
    let due: i64 = -((d.as_nanos() / 100) as i64).max(1);
    unsafe {
        if SetWaitableTimer(h as _, &due, 0, None, std::ptr::null(), 0) == 0 {
            return false;
        }
        WaitForSingleObject(h as _, INFINITE);
    }
    true
}

fn wait_until(deadline: Instant) {
    let now = Instant::now();
    if deadline <= now {
        return;
    }
    let rem = deadline - now;
    #[cfg(windows)]
    {
        if precise_sleep(rem) {
            return;
        }
    }
    std::thread::sleep(rem);
}
