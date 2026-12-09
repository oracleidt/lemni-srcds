use crate::server::{Server, PRODUCT_VERSION};
use proto::connless::{Connect, PROTOCOL_STEAM};
use proto::msg::Msg;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use steam::{AuthResponse, BeginAuthResult, Event, GameServer, ServerMode};
use tracing::{debug, info, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Pending,
    Lan,
    Unavailable,
    Insecure,
    Secure,
}

struct Session {
    slot: usize,
    steam_id: u64,
    validated: bool,
    owner: u64,
}

#[derive(Default, Clone, PartialEq, Eq)]
struct Synced {
    name: String,
    map: String,
    description: String,
    tags: String,
    game_data: String,
    region: String,
    max_players: i32,
    bots: i32,
    password: bool,
}

struct State {
    mode: Mode,
    using_token: bool,
    sessions: Vec<Session>,
    synced: Option<Synced>,
    last_sync: Option<Instant>,
    restart_warned: bool,
    anon_retry_at: Option<Instant>,
    force_anonymous: bool,
    users: Vec<(u64, String, u32)>,
    init_retry_at: Option<Instant>,
}

static GS: RwLock<Option<Arc<GameServer>>> = RwLock::new(None);
static STATE: Mutex<State> = Mutex::new(State { mode: Mode::Pending, using_token: false, sessions: Vec::new(), synced: None, last_sync: None, restart_warned: false, anon_retry_at: None, force_anonymous: false, users: Vec::new(), init_retry_at: None });
static TOKEN: Mutex<Option<String>> = Mutex::new(None);
static SECURE: AtomicBool = AtomicBool::new(false);
static LOGGED_ON: AtomicBool = AtomicBool::new(false);
static LAN: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn gs() -> Option<Arc<GameServer>> {
    GS.read().unwrap_or_else(|e| e.into_inner()).clone()
}

static P2P: AtomicBool = AtomicBool::new(false);
static P2P_RELIABLE: AtomicBool = AtomicBool::new(false);

pub fn p2p_active() -> bool {
    P2P.load(Ordering::Relaxed)
}

pub fn send_p2p(steam_id: u64, data: &[u8]) {
    if let Some(g) = gs() {
        let reliable = P2P_RELIABLE.load(Ordering::Relaxed) || data.len() > 1200;
        if data.len() > 0x10_0000 {
            crate::conln!("Packet too large ({}) for P2P?", data.len());
        }
        g.send_p2p(steam_id, data, reliable);
    }
}

pub fn read_p2p(buf: &mut Vec<u8>) -> Option<u64> {
    if !p2p_active() {
        return None;
    }
    gs()?.read_p2p(buf)
}

pub fn register(cvars: &cvar::Registry) {
    cvars.register("p2p_enabled", "1", 0, "Allow clients to connect to your listen server via Steam's peer-to-peer API.");
    cvars.register("p2p_force_reliable", "0", 0, "Force all messages to be sent through the reliable P2P channel.");
    cvars.register(
        "sv_steamblockingcheck",
        "0",
        0,
        "Check each new player for Steam blocking compatibility, 1 = message only, 2 >= drop if any member of owning clan blocks,3 >= drop if any player has blocked, 4 >= drop if player has blocked anyone on server",
    );
    cvars.register_command(
        "sv_setsteamaccount",
        cvar::flags::DONTRECORD,
        "token\nSet game server account token to use for logging in to a persistent game server account",
        Arc::new(|ctx: &cvar::CommandContext, args: &[String]| {
            if ctx.caller.is_some() {
                return;
            }
            if LOGGED_ON.load(Ordering::Relaxed) || STARTED.load(Ordering::Relaxed) {
                crate::conln!("Warning: Game server already logged into steam.  You need to use the sv_setsteamaccount command earlier.");
                return;
            }
            if LAN.load(Ordering::Relaxed) {
                crate::conln!("Warning: sv_setsteamaccount is not applicable in LAN mode.");
            }
            let Some(token) = args.first().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) else {
                crate::conln!("Usage: sv_setsteamaccount <login_token>");
                return;
            };
            *TOKEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(token);
        }),
    );
}

pub fn secure() -> bool {
    SECURE.load(Ordering::Relaxed)
}

pub fn logged_on() -> bool {
    LOGGED_ON.load(Ordering::Relaxed)
}

pub fn game_server() -> Option<Arc<GameServer>> {
    gs()
}

pub fn init_now(srv: &mut Server) {
    if state().mode == Mode::Pending {
        init(srv);
    }
}

pub fn status_line() -> String {
    let st = state();
    match st.mode {
        Mode::Pending => "pending".into(),
        Mode::Lan => "LAN (no Steam)".into(),
        Mode::Unavailable => "unavailable (insecure, not listed)".into(),
        Mode::Insecure | Mode::Secure => {
            let id = gs().map(|g| g.steam_id()).unwrap_or(0);
            format!(
                "{}{}, {} {}",
                if st.mode == Mode::Secure { "secure" } else { "insecure" },
                if secure() { " (VAC)" } else { "" },
                if logged_on() { "logged on as" } else { "not logged on," },
                if id != 0 { steam::render_steam3(id) } else { String::new() }
            )
        }
    }
}

pub fn handle_incoming(data: &[u8], from: SocketAddr) -> bool {
    let (Some(gs), SocketAddr::V4(v4)) = (gs(), from) else { return false };
    let handled = gs.handle_incoming_packet(data, v4);
    debug!("steam <- {from} {} bytes type {:#04x} handled {handled}", data.len(), data.get(4).copied().unwrap_or(0));
    handled
}

pub fn shutdown() {
    if let Some(gs) = gs() {
        let sessions: Vec<u64> = state().sessions.drain(..).map(|s| s.steam_id).collect();
        for id in sessions {
            gs.end_auth_session(id);
        }
        gs.shutdown();
        LOGGED_ON.store(false, Ordering::Relaxed);
        SECURE.store(false, Ordering::Relaxed);
    }
}

fn library_dirs(srv: &Server) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        dirs.push(d);
    }
    let game = std::path::absolute(&srv.cfg.game_dir).unwrap_or_else(|_| srv.cfg.game_dir.clone());
    if let Some(root) = game.parent() {
        dirs.push(root.join("bin").join(if cfg!(windows) { "win64" } else { "linux64" }));
        dirs.push(root.to_path_buf());
        if !cfg!(windows) {
            dirs.push(root.join("linux64"));
            dirs.push(root.join("steamcmd").join("linux64"));
        }
    }
    if !cfg!(windows) {
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            dirs.push(home.join(".steam").join("sdk64"));
            dirs.push(home.join("steamcmd").join("linux64"));
            dirs.push(home.join(".local").join("share").join("Steam").join("linux64"));
        }
    }
    dirs
}

fn is_lan_addr(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_private() || v.is_loopback() || v.is_link_local(),
        IpAddr::V6(v) => v.is_loopback() || (v.segments()[0] & 0xfe00) == 0xfc00 || (v.segments()[0] & 0xffc0) == 0xfe80,
    }
}

fn init(srv: &mut Server) {
    STARTED.store(true, Ordering::Relaxed);
    let lan = srv.cvars.int("sv_lan") != 0 || srv.cfg.lan;
    LAN.store(lan, Ordering::Relaxed);
    if lan {
        if srv.cfg.p2p {
            crate::conln!("     Steam P2P cannot function with sv_lan 1!");
        }
        info!("sv_lan 1: Steam authentication and master server registration disabled, LAN clients only");
        state().mode = Mode::Lan;
        return;
    }
    let insecure = srv.cfg.insecure;
    if insecure {
        info!("Initializing Steam libraries for INSECURE Internet server.  Authentication and VAC not requested.");
    } else {
        info!("Initializing Steam libraries for secure Internet server");
    }
    let ip = match srv.cfg.ip {
        IpAddr::V4(v) => v,
        IpAddr::V6(_) => Ipv4Addr::UNSPECIFIED,
    };
    let params = steam::InitParams {
        ip,
        game_port: srv.cfg.port,
        query_port: steam::QUERY_PORT_SHARED,
        mode: if insecure { ServerMode::Authentication } else { ServerMode::AuthenticationAndSecure },
        version: PRODUCT_VERSION,
    };
    let gs = match GameServer::init(&library_dirs(srv), &params) {
        Ok(g) => g,
        Err(e) => {
            warn!("*\tUnable to load Steam support library.*  ({e})");
            if srv.cfg.insecure {
                warn!("Steam is unavailable: the server is not listed on the master server, retrying every {} seconds", STEAM_RETRY.as_secs());
            } else {
                warn!("Steam is unavailable: players are refused until Steam validation works (start with -insecure to allow unvalidated players), retrying every {} seconds", STEAM_RETRY.as_secs());
            }
            let mut st = state();
            st.mode = Mode::Unavailable;
            st.init_retry_at = Some(Instant::now() + STEAM_RETRY);
            return;
        }
    };
    info!("Steam game server API loaded from {}", gs.library_path().display());
    gs.set_product("garrysmod");
    gs.set_mod_dir("garrysmod");
    gs.set_dedicated_server(true);
    gs.set_game_description(&srv.query.read().info.game);
    let token = if state().force_anonymous { None } else { TOKEN.lock().unwrap_or_else(|e| e.into_inner()).clone() };
    let using_token = match token {
        Some(t) => {
            info!("Logging into Steam game server account");
            gs.log_on(&t);
            true
        }
        None => {
            static TOLD: std::sync::Once = std::sync::Once::new();
            TOLD.call_once(|| {
                crate::conln!("{}", gmod::colored((255, 85, 85), "No account token specified; logging into anonymous game server account.  (Use sv_setsteamaccount to login to a persistent account.)"));
                crate::conln!("{}", gmod::colored((255, 85, 85), "Server ranking in server browser will be negatively impacted due to sv_setsteamaccount not being set."));
            });
            gs.log_on_anonymous();
            false
        }
    };
    let gs = Arc::new(gs);
    *GS.write().unwrap_or_else(|e| e.into_inner()) = Some(gs.clone());
    {
        let mut st = state();
        st.mode = if insecure { Mode::Insecure } else { Mode::Secure };
        st.using_token = using_token;
    }
    sync_info(srv, &gs, true);
    gs.set_advertise_server_active(true);
}

fn sync_info(srv: &Server, gs: &GameServer, force: bool) {
    let cur = {
        let q = srv.query.read();
        let bots = srv.game.lock().players.iter().flatten().filter(|p| p.data.bot).count() as i32;
        Synced {
            name: q.info.name.clone(),
            map: q.info.map.clone(),
            description: q.info.game.clone(),
            tags: q.info.keywords.clone(),
            game_data: format!("steamblocking:{}", srv.cvars.int("sv_steamblockingcheck")),
            region: (srv.cvars.int("sv_region") as u8).to_string(),
            max_players: q.info.max_players as i32,
            bots,
            password: q.info.password,
        }
    };
    let mut st = state();
    st.last_sync = Some(Instant::now());
    let prev = if force { None } else { st.synced.clone() };
    if prev.as_ref() == Some(&cur) {
        return;
    }
    let p = prev.unwrap_or_else(|| Synced { max_players: -1, bots: -1, password: !cur.password, ..Default::default() });
    drop(st);
    if p.name != cur.name {
        gs.set_server_name(&cur.name);
    }
    if p.map != cur.map {
        gs.set_map_name(&cur.map);
    }
    if p.description != cur.description {
        gs.set_game_description(&cur.description);
    }
    if p.tags != cur.tags {
        gs.set_game_tags(&cur.tags);
    }
    if p.game_data != cur.game_data {
        gs.set_game_data(&cur.game_data);
    }
    if p.region != cur.region {
        gs.set_region(&cur.region);
    }
    if p.max_players != cur.max_players {
        gs.set_max_player_count(cur.max_players);
    }
    if p.bots != cur.bots {
        gs.set_bot_player_count(cur.bots);
    }
    if p.password != cur.password {
        gs.set_password_protected(cur.password);
    }
    state().synced = Some(cur);
}

fn sync_users(srv: &Server, gs: &GameServer, force: bool) {
    let cur: Vec<(u64, String, u32)> = {
        let g = srv.game.lock();
        srv.clients
            .iter()
            .flatten()
            .filter(|c| steam::is_valid_individual(c.steam_id))
            .map(|c| (c.steam_id, c.name.clone(), g.players.get(c.slot).and_then(|p| p.as_ref()).map(|p| p.frags.max(0) as u32).unwrap_or(0)))
            .collect()
    };
    let prev = std::mem::replace(&mut state().users, cur.clone());
    for u in &cur {
        if force || !prev.contains(u) {
            gs.update_user_data(u.0, &u.1, u.2);
        }
    }
}

static LAST_PLAYERS: Mutex<Option<Instant>> = Mutex::new(None);

const STEAM_RETRY: Duration = Duration::from_secs(60);

pub fn frame(srv: &mut Server) {
    P2P_RELIABLE.store(srv.cvars.int("p2p_force_reliable") != 0, Ordering::Relaxed);
    let retry = {
        let mut st = state();
        if st.mode == Mode::Unavailable && st.init_retry_at.is_some_and(|t| Instant::now() >= t) {
            st.mode = Mode::Pending;
            st.init_retry_at = None;
            true
        } else {
            false
        }
    };
    if retry {
        info!("Retrying Steam initialization");
    }
    if state().mode == Mode::Pending {
        init(srv);
    }
    let refresh_players = {
        let mut lp = LAST_PLAYERS.lock().unwrap_or_else(|e| e.into_inner());
        let due = lp.is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
        if due {
            *lp = Some(Instant::now());
        }
        due
    };
    if refresh_players && srv.clients.iter().any(|c| c.is_some()) {
        let players = srv.query_players();
        srv.query.write().players = players;
    }
    let Some(gs) = gs() else { return };
    for ev in gs.run_callbacks() {
        handle_event(srv, &gs, ev);
    }
    let mut buf = [0u8; 16384];
    while let Some((n, to)) = gs.next_outgoing_packet(&mut buf) {
        debug!("steam -> {to} {n} bytes type {:#04x}", buf.get(4).copied().unwrap_or(0));
        srv.net.send(SocketAddr::V4(to), &buf[..n]);
    }
    let retry = {
        let mut st = state();
        let r = st.anon_retry_at.is_some_and(|t| Instant::now() >= t);
        if r {
            st.anon_retry_at = None;
        }
        r
    };
    if retry {
        let pending: Vec<usize> = state().sessions.iter().filter(|s| !s.validated).map(|s| s.slot).collect();
        for slot in pending {
            let reason = "Steam connection restarted, please reconnect";
            if let Some(c) = srv.clients[slot].as_mut() {
                c.queue_reliable(&[Msg::Disconnect(reason.to_string())]);
                let net = srv.net.clone();
                c.transmit(&net, None);
            }
            srv.drop_client(slot, reason);
        }
        *GS.write().unwrap_or_else(|e| e.into_inner()) = None;
        {
            let mut st = state();
            st.sessions.clear();
            st.synced = None;
            st.last_sync = None;
            st.force_anonymous = true;
            st.mode = Mode::Pending;
        }
        LOGGED_ON.store(false, Ordering::Relaxed);
        SECURE.store(false, Ordering::Relaxed);
        gs.shutdown();
        return;
    }
    let due = state().last_sync.is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
    if due {
        if LOGGED_ON.load(Ordering::Relaxed) {
            let missing = srv.lua.as_ref().is_some_and(|rt| rt.shared.lock().ext.public_ip.is_none());
            if missing {
                if let Some(ip) = gs.public_ip() {
                    info!("   Public IP is {ip}.");
                    if let Some(rt) = &srv.lua {
                        rt.shared.lock().ext.public_ip = Some(ip.to_string());
                    }
                }
            }
        }
        sync_info(srv, &gs, false);
        sync_users(srv, &gs, false);
        let warn_restart = {
            let mut st = state();
            let w = !st.restart_warned && gs.was_restart_requested();
            st.restart_warned |= w;
            w
        };
        if warn_restart {
            warn!("Your server needs to be restarted in order to receive the latest update.");
        }
    }
}

fn token_rejected(result: i32) -> bool {
    matches!(result, 5 | 8 | 15 | 17 | 18 | 27 | 43 | 105)
}

fn handle_event(srv: &mut Server, gs: &GameServer, ev: Event) {
    match ev {
        Event::ServersConnected => {
            LOGGED_ON.store(true, Ordering::Relaxed);
            let id = gs.steam_id();
            info!("Connection to Steam servers successful.");
            if let Some(ip) = gs.public_ip() {
                info!("   Public IP is {ip}.");
                if let Some(rt) = &srv.lua {
                    rt.shared.lock().ext.public_ip = Some(ip.to_string());
                }
            }
            match steam::account_type(id) {
                4 => info!("Assigned anonymous gameserver Steam ID {}.", steam::render_steam3(id)),
                3 => info!("Assigned persistent gameserver Steam ID {}.", steam::render_steam3(id)),
                _ => warn!("Assigned Steam ID {}, which is of an unexpected type!", steam::render_steam3(id)),
            }
            if id != 0 {
                srv.steam_id = id;
                srv.refresh_query();
            }
            if srv.cfg.p2p && id != 0 && gs.has_p2p() {
                P2P.store(true, Ordering::Relaxed);
                crate::conln!("");
                crate::conln!("------------------------ Steam P2P ------------------------");
                crate::conln!("Run the following command in a client's console to connect:");
                crate::conln!("         `connect p2p:{id}`");
                crate::conln!("-----------------------------------------------------------");
                crate::conln!("");
            }
            state().synced = None;
        }
        Event::P2PSessionRequest { steam_id } => {
            if P2P.load(Ordering::Relaxed) && srv.cvars.int("p2p_enabled") != 0 {
                gs.accept_p2p(steam_id);
            }
        }
        Event::P2PSessionConnectFail { .. } => {}
        Event::ServerConnectFailure { result, still_retrying } => {
            let using_token = state().using_token;
            warn!("Could not establish connection to Steam servers. ({})", steam::eresult_name(result));
            if result == 34 {
                warn!("Log on session replaced (Your GSLT is used elsewhere)");
            }
            if using_token && token_rejected(result) {
                warn!("****************************************************");
                warn!("*                                                  *");
                warn!("*  Your server is having trouble connecting to Steam. *");
                warn!("*  Double-check your sv_setsteamaccount setting.   *");
                warn!("*  http://steamcommunity.com/dev/managegameservers *");
                warn!("*                                                  *");
                warn!("****************************************************");
                warn!("Invalid game server account token. Retrying Steam connection with anonymous logon...");
                {
                    let mut st = state();
                    st.using_token = false;
                    st.anon_retry_at = Some(Instant::now() + Duration::from_secs(2));
                }
            } else if !still_retrying {
                warn!("Steam stopped retrying the logon; restart the server or fix connectivity to get listed again");
            }
        }
        Event::ServersDisconnected { result } => {
            LOGGED_ON.store(false, Ordering::Relaxed);
            warn!("Connection to Steam servers lost. ({})", steam::eresult_name(result));
        }
        Event::PolicyResponse { secure } => {
            SECURE.store(secure, Ordering::Relaxed);
            srv.query.write().info.vac = secure;
            if secure {
                info!("VAC secure mode is activated.");
            } else {
                info!("VAC secure mode disabled.");
            }
        }
        Event::ValidateAuthTicket { steam_id, response, owner_steam_id } => on_validate(srv, steam_id, response, owner_steam_id),
        ev @ (Event::DownloadItemResult { .. } | Event::ItemInstalled { .. } | Event::CallResult { .. }) => crate::workshop::push_event(ev),
    }
}

fn deny_reason(r: AuthResponse) -> &'static str {
    match r {
        AuthResponse::UserNotConnectedToSteam => "Client not connected to Steam",
        AuthResponse::NoLicenseOrExpired => "This Steam account does not own this game. \nPlease login to the correct Steam account",
        AuthResponse::VacBanned => "VAC banned from secure server",
        AuthResponse::LoggedInElseWhere => "This Steam account is being used in another location",
        AuthResponse::VacCheckTimedOut => "An issue with your computer is blocking the VAC system. You cannot play on secure servers.\n\nhttps://support.steampowered.com/kb_article.php?ref=2117-ILZV-2837",
        AuthResponse::AuthTicketCanceled => "Client left game (Steam auth ticket has been canceled)",
        AuthResponse::AuthTicketInvalidAlreadyUsed | AuthResponse::AuthTicketInvalid => "Invalid STEAM UserID Ticket",
        _ => "Client dropped by server",
    }
}

fn on_validate(srv: &mut Server, steam_id: u64, response: AuthResponse, owner: u64) {
    let (slot, mode) = {
        let st = state();
        (st.sessions.iter().find(|s| s.steam_id == steam_id).map(|s| s.slot), st.mode)
    };
    let Some(slot) = slot else { return };
    let Some((name, user_id, client_sid)) = srv.clients[slot].as_ref().map(|c| (c.name.clone(), c.user_id, c.steam_id)) else {
        end_auth(slot);
        return;
    };
    if response == AuthResponse::Ok && client_sid == steam_id {
        {
            let mut st = state();
            if let Some(s) = st.sessions.iter_mut().find(|s| s.slot == slot) {
                s.validated = true;
                s.owner = owner;
            }
        }
        info!("\"{name}<{user_id}><{}>\" STEAM USERID validated", steam::render_steam2(steam_id));
        srv.log_printf(&format!("\"{name}<{user_id}><{}><>\" STEAM USERID validated", steam::render_steam2(steam_id)));
        if owner != 0 && owner != steam_id {
            info!("{name} is playing via Steam Family Sharing, owner {}", steam::render_steam2(owner));
        }
        {
            let mut g = srv.game.lock();
            if let Some(Some(p)) = g.players.get_mut(slot) {
                p.data.authed = true;
                p.data.owner_steam_id64 = if owner != 0 { owner } else { steam_id };
            }
        }
        if let Some(rt) = &srv.lua {
            rt.hook_call("NetworkIDValidated", (name.clone(), steam::render_steam2(steam_id), (if owner != 0 { owner } else { steam_id }).to_string()));
        }
        srv.note_identity(slot, None);
        return;
    }
    info!("STEAMAUTH: Client {name} received failure code {}", response.code());
    if mode != Mode::Secure && mode != Mode::Insecure {
        return;
    }
    if response == AuthResponse::VacBanned && !secure() {
        return;
    }
    let reason = if client_sid != steam_id { "Client dropped by server" } else { deny_reason(response) };
    if let Some(c) = srv.clients[slot].as_mut() {
        c.queue_reliable(&[Msg::Disconnect(reason.to_string())]);
        let net = srv.net.clone();
        c.transmit(&net, None);
    }
    srv.drop_client(slot, reason);
}

pub fn begin_auth(srv: &Server, slot: usize, from: SocketAddr, c: &Connect) -> Result<bool, String> {
    let mode = state().mode;
    let lan_id = c.auth_protocol != PROTOCOL_STEAM || !steam::ticket_looks_valid(&c.auth_ticket, c.steam_id);
    match mode {
        Mode::Lan => {
            if !is_lan_addr(from.ip()) {
                return Err("#GameUI_ServerRejectLANRestrict".into());
            }
            Ok(lan_id)
        }
        Mode::Pending | Mode::Unavailable => {
            if srv.cfg.insecure {
                Ok(lan_id)
            } else {
                info!("Refusing {} from {from}: Steam validation is not available yet", c.name);
                Err("#GameUI_ServerRejectSteam".into())
            }
        }
        Mode::Insecure | Mode::Secure => {
            let secure_mode = mode == Mode::Secure;
            if secure_mode && !logged_on() {
                info!("Refusing {} from {from}: not connected to Steam yet", c.name);
                return Err("#GameUI_ServerRejectSteam".into());
            }
            let Some(gs) = gs() else {
                return if secure_mode { Err("#GameUI_ServerRejectSteam".into()) } else { Ok(lan_id) };
            };
            if c.auth_protocol != PROTOCOL_STEAM {
                return if secure_mode { Err("#GameUI_ServerRejectInvalidConnection".into()) } else { Ok(true) };
            }
            if !steam::is_valid_individual(c.steam_id) {
                info!("Client {} connected from {from} with invalid Steam ID {}", c.name, steam::render_steam3(c.steam_id));
                return if secure_mode { Err("#GameUI_ServerRejectSteam".into()) } else { Ok(true) };
            }
            if secure_mode && srv.clients.iter().flatten().any(|cl| cl.steam_id == c.steam_id && cl.addr != from) {
                return Err(format!("STEAM UserID {} is already\nin use on this server", steam::render_steam2(c.steam_id)));
            }
            let stale: Vec<u64> = {
                let mut st = state();
                let s: Vec<u64> = st.sessions.iter().filter(|s| s.slot == slot || s.steam_id == c.steam_id).map(|s| s.steam_id).collect();
                st.sessions.retain(|s| s.slot != slot && s.steam_id != c.steam_id);
                s
            };
            for id in stale {
                gs.end_auth_session(id);
            }
            let r = gs.begin_auth_session(&c.auth_ticket, c.steam_id);
            match r {
                BeginAuthResult::Ok => {
                    state().sessions.push(Session { slot, steam_id: c.steam_id, validated: false, owner: 0 });
                    Ok(false)
                }
                other => {
                    let what = match other {
                        BeginAuthResult::DuplicateRequest => "S3: Duplicate client connection",
                        BeginAuthResult::InvalidVersion => "S3: Client connected with invalid ticket ( old version )",
                        BeginAuthResult::GameMismatch => "S3: Client connected with ticket for the wrong game",
                        BeginAuthResult::ExpiredTicket => "S3: Client connected with expired ticket",
                        _ => "S3: Client connected with invalid ticket",
                    };
                    info!("{what}: {} {} ({other:?})", c.name, steam::render_steam2(c.steam_id));
                    if secure_mode {
                        Err("#GameUI_ServerRejectSteam".into())
                    } else {
                        Ok(true)
                    }
                }
            }
        }
    }
}

pub fn end_auth(slot: usize) {
    let ended: Vec<u64> = {
        let mut st = state();
        let ids = st.sessions.iter().filter(|s| s.slot == slot).map(|s| s.steam_id).collect();
        st.sessions.retain(|s| s.slot != slot);
        ids
    };
    if let Some(gs) = gs() {
        for id in ended {
            gs.end_auth_session(id);
        }
    }
}

pub fn heartbeat_now() {
    if let Some(g) = gs() {
        g.set_advertise_server_active(false);
        g.set_advertise_server_active(true);
        state().synced = None;
    }
}
