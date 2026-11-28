use crate::server::Server;
use std::net::IpAddr;

pub const STEAM64_BASE: u64 = 76561197960265728;

pub fn parse_steam_id(s: &str) -> Option<u64> {
    let t = s.trim().trim_matches('"');
    let up = t.to_ascii_uppercase();
    if let Some(rest) = up.strip_prefix("STEAM_") {
        let p: Vec<&str> = rest.split(':').collect();
        if p.len() == 3 {
            let y: u64 = p[1].parse().ok()?;
            let z: u64 = p[2].parse().ok()?;
            if y > 1 {
                return None;
            }
            return Some(STEAM64_BASE + z * 2 + y);
        }
        return None;
    }
    if let Some(rest) = up.strip_prefix("[U:1:").and_then(|r| r.strip_suffix(']')) {
        return rest.parse::<u64>().ok().map(|n| STEAM64_BASE + n);
    }
    if let Ok(n) = t.parse::<u64>() {
        if n >= STEAM64_BASE {
            return Some(n);
        }
    }
    None
}

fn atoi_trunc(s: &str) -> i32 {
    let t = s.trim_start();
    let (neg, d) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let v = d.chars().take_while(|c| c.is_ascii_digit()).fold(0u64, |a, c| a.wrapping_mul(10).wrapping_add(c as u64 - 48));
    let v = v as u32 as i32;
    if neg {
        v.wrapping_neg()
    } else {
        v
    }
}

fn string_to_filter(s: &str) -> Result<IpAddr, String> {
    let b = s.as_bytes();
    let mut o = [0u8; 4];
    let mut i = 0usize;
    for part in o.iter_mut() {
        if i >= b.len() || !b[i].is_ascii_digit() {
            return Err(String::from_utf8_lossy(&b[i.min(b.len())..]).into_owned());
        }
        let mut v: u32 = 0;
        while i < b.len() && b[i].is_ascii_digit() {
            v = v.wrapping_mul(10).wrapping_add((b[i] - b'0') as u32);
            i += 1;
        }
        *part = v as u8;
        if i >= b.len() {
            break;
        }
        i += 1;
    }
    Ok(IpAddr::V4(std::net::Ipv4Addr::from(o)))
}

fn filter_text(ip: &IpAddr) -> String {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            format!("{:3}.{:3}.{:3}.{:3}", o[0], o[1], o[2], o[3])
        }
        IpAddr::V6(v) => v.to_string(),
    }
}

fn minutes_text(m: Option<f64>) -> String {
    match m {
        None => "permanent".to_string(),
        Some(v) => format!("{v:.3} min"),
    }
}

impl Server {
    pub fn bans_path(&self) -> std::path::PathBuf {
        self.cfg.game_dir.join("data").join("lemni").join("bans.db")
    }

    pub fn slot_for_userid(&self, uid: i32) -> Option<usize> {
        if let Some(c) = self.clients.iter().flatten().find(|c| c.user_id == uid) {
            return Some(c.slot);
        }
        self.game.lock().players.iter().enumerate().find(|(_, p)| p.as_ref().is_some_and(|p| p.data.bot && p.data.user_id == uid)).map(|(i, _)| i)
    }

    pub fn slot_for_steam(&self, sid: u64) -> Option<usize> {
        self.clients.iter().flatten().find(|c| c.steam_id == sid).map(|c| c.slot)
    }

    pub fn slot_for_name(&self, name: &str) -> Option<usize> {
        if let Some(c) = self.clients.iter().flatten().find(|c| c.name == name) {
            return Some(c.slot);
        }
        if let Some(c) = self.clients.iter().flatten().find(|c| c.name.eq_ignore_ascii_case(name)) {
            return Some(c.slot);
        }
        let g = self.game.lock();
        g.players.iter().enumerate().find(|(_, p)| p.as_ref().is_some_and(|p| p.data.bot && p.data.name.eq_ignore_ascii_case(name))).map(|(i, _)| i)
    }

    pub fn slot_info(&self, slot: usize) -> Option<(String, i32, u64, bool, Option<IpAddr>)> {
        if let Some(c) = self.clients.get(slot).and_then(|c| c.as_ref()) {
            return Some((c.name.clone(), c.user_id, c.steam_id, false, Some(c.addr.ip())));
        }
        let g = self.game.lock();
        let p = g.players.get(slot)?.as_ref()?;
        Some((p.data.name.clone(), p.data.user_id, p.data.steam_id64, p.data.bot, None))
    }

    pub fn kick_slot(&mut self, slot: usize, reason: &str) {
        if let Some(c) = self.clients.get_mut(slot).and_then(|c| c.as_mut()) {
            c.queue_reliable(&[proto::msg::Msg::Disconnect(reason.to_string())]);
            let net = self.net.clone();
            c.transmit(&net, None);
        }
        self.drop_client(slot, reason);
    }

    fn net_id(&self, slot: usize) -> String {
        match self.slot_info(slot) {
            Some((_, _, _, true, _)) => "BOT".to_string(),
            Some((_, _, sid, _, _)) => steam::render_steam2(sid),
            None => String::new(),
        }
    }

    pub fn admin_command(&mut self, cmd: &str, toks: &[String], stmt: &str) -> bool {
        let rest = {
            let t = stmt.trim_start();
            t[toks.first().map(|s| s.len()).unwrap_or(0).min(t.len())..].trim().to_string()
        };
        match cmd {
            "kick" => self.cmd_kick(&rest),
            "kickid" => self.cmd_kickid(toks, &rest),
            "kickall" => self.cmd_kickall(&rest),
            "banid" => self.cmd_banid(toks),
            "removeid" => self.cmd_removeid(toks),
            "listid" => self.cmd_listid(),
            "writeid" => self.cmd_writeid(),
            "addip" => self.cmd_addip(toks),
            "removeip" => self.cmd_removeip(toks),
            "listip" => self.cmd_listip(),
            "writeip" => self.cmd_writeip(),
            _ => return false,
        }
        true
    }

    fn cmd_kick(&mut self, rest: &str) {
        let t = rest.trim();
        if t.is_empty() {
            crate::conln!("Usage:  kick < name >");
            return;
        }
        let name = if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') { &t[1..t.len() - 1] } else { t };
        match self.slot_for_name(name) {
            Some(s) => self.kick_slot(s, "Kicked from server"),
            None => crate::conln!("name \"{name}\" not found"),
        }
    }

    fn join_steam_tokens(toks: &[String], start: usize) -> (String, usize) {
        let mut joined = toks[start].clone();
        let mut k = start + 1;
        if joined.to_ascii_uppercase().starts_with("STEAM_") {
            while k < toks.len() && k < start + 5 {
                let n = &toks[k];
                if n == ":" || joined.ends_with(':') {
                    joined.push_str(n);
                    k += 1;
                } else {
                    break;
                }
            }
        }
        (joined, k)
    }

    fn slot_for_bot_id(&self) -> Option<usize> {
        let g = self.game.lock();
        g.players.iter().enumerate().find(|(_, p)| p.as_ref().is_some_and(|p| p.data.bot)).map(|(i, _)| i)
    }

    fn cmd_kickid(&mut self, toks: &[String], _rest: &str) {
        if toks.len() <= 1 {
            crate::conln!("Usage:  kickid < userid | steamid | steamid64 > {{ message }}");
            return;
        }
        self.kick_by_id(toks, None);
    }

    pub fn kick_by_id(&mut self, toks: &[String], forced_reason: Option<String>) {
        if toks.len() <= 1 {
            return;
        }
        let (search, used) = Self::join_steam_tokens(toks, 1);
        let up = search.to_ascii_uppercase();
        let slot = if up.starts_with("STEAM_") {
            parse_steam_id(&search).and_then(|sid| self.slot_for_steam(sid))
        } else if up == "BOT" {
            self.slot_for_bot_id()
        } else if search.starts_with(|c: char| c.is_ascii_digit()) {
            let n: u64 = search.chars().take_while(|c| c.is_ascii_digit()).fold(0u64, |a, c| a.wrapping_mul(10).wrapping_add(c as u64 - 48));
            if n > i32::MAX as u64 {
                let s = self.slot_for_steam(n);
                if s.is_none() {
                    crate::conln!("steamid64 \"{search}\" not found");
                    return;
                }
                s
            } else {
                let s = self.slot_for_userid(n as i32);
                if s.is_none() {
                    crate::conln!("userid \"{search}\" not found");
                    return;
                }
                s
            }
        } else {
            None
        };
        let Some(slot) = slot else {
            crate::conln!("steamid \"{search}\" not found");
            return;
        };
        let msg = toks[used.min(toks.len())..].join(" ");
        let reason = match forced_reason { Some(r) => r, None if msg.is_empty() => "Kicked from server".to_string(), None => msg };
        self.kick_slot(slot, &reason);
    }

    fn cmd_kickall(&mut self, rest: &str) {
        let r = rest.trim();
        let r = if r.len() >= 2 && r.starts_with('"') && r.ends_with('"') { &r[1..r.len() - 1] } else { r };
        let reason = if r.is_empty() { "Kicked from server".to_string() } else { r.to_string() };
        let mut slots: Vec<usize> = self.clients.iter().flatten().map(|c| c.slot).collect();
        slots.extend(self.game.lock().players.iter().enumerate().filter(|(_, p)| p.as_ref().is_some_and(|p| p.data.bot)).map(|(i, _)| i));
        slots.sort_unstable();
        slots.dedup();
        for s in slots {
            self.kick_slot(s, &reason);
        }
    }

    fn cmd_banid(&mut self, toks: &[String]) {
        if toks.len() < 3 || toks.len() > 8 {
            crate::conln!("Usage:  banid < minutes > < userid | uniqueid > {{ kick }}");
            crate::conln!("Use 0 minutes for permanent");
            return;
        }
        let mut minutes = cvar::parse_float(&toks[1]) as f64;
        if minutes < 0.01 {
            minutes = 0.0;
        }
        let (search, used) = Self::join_steam_tokens(toks, 2);
        let (slot, sid) = if search.to_ascii_uppercase().starts_with("STEAM_") {
            let Some(sid) = parse_steam_id(&search) else {
                crate::conln!("Can't ban users with ID \"{search}\"");
                return;
            };
            (self.slot_for_steam(sid), sid)
        } else if search.starts_with(|c: char| c.is_ascii_digit()) {
            let uid = atoi_trunc(&search);
            let slot = self.clients.iter().flatten().find(|c| c.user_id == uid).map(|c| c.slot);
            let Some(slot) = slot else {
                crate::conln!("banid:  couldn't find userid {uid}");
                return;
            };
            let Some(sid) = self.slot_info(slot).map(|i| i.2) else { return };
            (Some(slot), sid)
        } else {
            crate::conln!("Can't ban users with ID \"{search}\"");
            return;
        };
        let kick = toks[used.min(toks.len())..].iter().any(|t| t.eq_ignore_ascii_case("kick"));
        if let Some(s) = slot {
            if let Some((name, _, _, _, ip)) = self.slot_info(s) {
                let owner = self.game.lock().players.get(s).and_then(|p| p.as_ref()).map(|p| p.data.owner_steam_id64).unwrap_or(0);
                self.bans.record(sid, ip, owner, None, &name);
            }
        }
        let link = self.cvars.bool("sv_ban_link_identities");
        let link_ip = self.cvars.bool("sv_ban_link_ip");
        self.bans.ban_id(sid, minutes, "Console", "", link, link_ip);
        let how = if minutes == 0.0 { "permanently".to_string() } else { format!("for {minutes:.2} minutes") };
        let line = match slot.and_then(|s| self.slot_info(s)) {
            Some((name, uid, _, _, _)) => format!("\"{name}<{uid}><{}><>\" was banned \"{how}\" by \"Console\"", steam::render_steam2(sid)),
            None => format!("\"<><{}><>\" was banned \"{how}\" by \"Console\"", steam::render_steam2(sid)),
        };
        if self.eng.log_on {
            self.log_printf(&line);
        }
        if kick {
            if let Some(s) = slot {
                self.kick_slot(s, "Kicked and banned");
            }
        }
    }

    fn cmd_removeid(&mut self, toks: &[String]) {
        if toks.len() < 2 {
            crate::conln!("Usage:  removeid < slot | uniqueid >");
            return;
        }
        let (search, _) = Self::join_steam_tokens(toks, 1);
        if search.to_ascii_uppercase().starts_with("STEAM_") {
            match parse_steam_id(&search) {
                Some(sid) if self.bans.unban_id(sid) => crate::conln!("removeid:  filter removed for {search}"),
                Some(_) => crate::conln!("removeid:  couldn't find {search}"),
                None => crate::conln!("removeid:  invalid ban ID \"{search}\""),
            }
            return;
        }
        if search.starts_with(|c: char| c.is_ascii_digit()) {
            let n = atoi_trunc(&search);
            let list = self.bans.id_list();
            if n >= 1 && n as usize <= list.len() {
                let sid = list[n as usize - 1].0;
                self.bans.unban_id(sid);
                crate::conln!("removeid:  filter removed for {search}, ID {}", steam::render_steam2(sid));
            } else {
                crate::conln!("removeid:  invalid slot {n}");
            }
            return;
        }
        crate::conln!("removeid:  invalid ban ID \"{search}\"");
    }

    fn cmd_listid(&mut self) {
        self.bans.purge();
        let list = self.bans.id_list();
        if list.is_empty() {
            crate::conln!("ID filter list: empty");
            return;
        }
        crate::conln!("ID filter list: {} {}", list.len(), if list.len() == 1 { "entry" } else { "entries" });
        for (i, (sid, m)) in list.iter().enumerate() {
            crate::conln!("{} {} : {}", i + 1, steam::render_steam2(*sid), minutes_text(*m));
        }
    }

    fn cmd_writeid(&mut self) {
        let path = self.cfg.game_dir.join("cfg").join("banned_user.cfg");
        let mut out = String::new();
        for (sid, m) in self.bans.id_list() {
            if m.is_none() {
                out.push_str(&format!("banid 0 {}\n", steam::render_steam2(sid)));
            }
        }
        crate::conln!("Writing {}.", "cfg/banned_user.cfg");
        if std::fs::write(&path, out).is_err() {
            crate::conln!("Couldn't open {}", "cfg/banned_user.cfg");
        }
    }

    fn parse_filter_arg(arg: &str) -> Option<IpAddr> {
        if let Ok(v6) = arg.parse::<std::net::Ipv6Addr>() {
            return Some(IpAddr::V6(v6));
        }
        match string_to_filter(arg) {
            Ok(ip) => Some(ip),
            Err(at) => {
                crate::conln!("Bad filter address: {at}");
                None
            }
        }
    }

    fn cmd_addip(&mut self, toks: &[String]) {
        if toks.len() != 3 {
            crate::conln!("Usage:  addip < minutes > < ipaddress >");
            crate::conln!("Use 0 minutes for permanent");
            return;
        }
        let mut minutes = cvar::parse_float(&toks[1]) as f64;
        if minutes < 0.01 {
            minutes = 0.0;
        }
        let Some(ip) = Self::parse_filter_arg(&toks[2]) else { return };
        self.bans.ban_ip(ip, minutes, "Console");
        let how = if minutes == 0.0 { "permanently".to_string() } else { format!("for {minutes:.2} minutes") };
        if self.eng.log_on {
            self.log_printf(&format!("Addip: \"<><><{}>\" was banned by IP \"{how}\" by \"Console\"", toks[2]));
        }
        let slots: Vec<usize> = self.clients.iter().flatten().filter(|c| crate::bans::filter_matches(&ip, &c.addr.ip())).map(|c| c.slot).collect();
        for s in slots {
            self.kick_slot(s, "Added to banned list");
        }
    }

    fn cmd_removeip(&mut self, toks: &[String]) {
        let arg = toks.get(1).cloned().unwrap_or_default();
        if arg.contains('.') || arg.contains("::") {
            let Some(ip) = Self::parse_filter_arg(&arg) else { return };
            if self.bans.unban_ip(ip) {
                crate::conln!("removeip:  filter removed for {arg}");
            } else {
                crate::conln!("removeip:  couldn't find {arg}");
            }
            return;
        }
        let n = atoi_trunc(&arg);
        let list = self.bans.ip_list();
        if n >= 1 && n as usize <= list.len() {
            let ip = list[n as usize - 1].0;
            self.bans.unban_ip(ip);
            crate::conln!("removeip:  filter removed for {n}, IP {}", filter_text(&ip));
        } else {
            crate::conln!("removeip:  invalid slot {n}");
        }
    }

    fn cmd_listip(&mut self) {
        self.bans.purge();
        let list = self.bans.ip_list();
        if list.is_empty() {
            crate::conln!("IP filter list: empty");
            return;
        }
        crate::conln!("IP filter list: {} {}", list.len(), if list.len() == 1 { "entry" } else { "entries" });
        for (i, (ip, m)) in list.iter().enumerate() {
            crate::conln!("{} {} : {}", i + 1, filter_text(ip), minutes_text(*m));
        }
    }

    fn cmd_writeip(&mut self) {
        let path = self.cfg.game_dir.join("cfg").join("banned_ip.cfg");
        let mut out = String::new();
        for (ip, m) in self.bans.ip_list() {
            if m.is_none() {
                out.push_str(&format!("addip 0 {ip}\n"));
            }
        }
        crate::conln!("Writing {}.", "cfg/banned_ip.cfg");
        if std::fs::write(&path, out).is_err() {
            crate::conln!("Couldn't open {}", "cfg/banned_ip.cfg");
        }
    }

    pub fn ban_reject_reason(&self) -> &'static str {
        "#GameUI_ServerRejectBanned"
    }

    pub fn check_connect_ban(&mut self, sid: u64, ip: IpAddr, name: &str) -> Option<String> {
        self.bans.purge();
        if self.bans.id_banned(sid).is_some() {
            return Some(self.ban_reject_reason().to_string());
        }
        if self.cvars.bool("sv_ban_evasion_detection") {
            let check_ip = self.cvars.bool("sv_ban_link_ip");
            if let Some(ev) = self.bans.evasion(sid, Some(ip), 0, None, check_ip) {
                tracing::warn!("ban evasion: {name} ({}) matched ban group {} via {}", steam::render_steam2(sid), ev.group, ev.via);
                return Some(self.ban_reject_reason().to_string());
            }
        }
        None
    }

    pub fn note_identity(&mut self, slot: usize, token: Option<&str>) {
        let Some((name, _, sid, bot, ip)) = self.slot_info(slot) else { return };
        if bot {
            return;
        }
        let owner = self.game.lock().players.get(slot).and_then(|p| p.as_ref()).map(|p| p.data.owner_steam_id64).unwrap_or(0);
        self.bans.record(sid, ip, owner, token, &name);
        if self.cvars.bool("sv_ban_evasion_detection") {
            let check_ip = self.cvars.bool("sv_ban_link_ip");
            if let Some(ev) = self.bans.evasion(sid, ip, owner, token, check_ip) {
                tracing::warn!("ban evasion: {name} ({}) matched ban group {} via {}", steam::render_steam2(sid), ev.group, ev.via);
            }
        }
        self.enforce_bans();
    }

    pub fn enforce_bans(&mut self) {
        let hits: Vec<usize> = self.clients.iter().flatten().filter(|c| self.bans.id_banned(c.steam_id).is_some()).map(|c| c.slot).collect();
        for s in hits {
            let reason = self.ban_reject_reason().to_string();
            self.kick_slot(s, &reason);
        }
    }

    pub fn bans_tick(&mut self) {
        if self.tick % (self.cfg.tickrate.max(1.0) as u64).max(1) == 0 {
            self.bans.purge();
            self.bans.save_if_dirty();
        }
    }
}
