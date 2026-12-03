use std::net::IpAddr;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct LaunchConfig {
    pub ip: IpAddr,
    pub port: u16,
    pub game_dir: PathBuf,
    pub max_players: u32,
    pub tickrate: f32,
    pub console_commands: Vec<String>,
    pub insecure: bool,
    pub lan: bool,
    pub p2p: bool,
    pub data_dir: Option<PathBuf>,
    pub no_workshop: bool,
    pub game_dir_explicit: bool,
    pub content_dir: Option<PathBuf>,
    pub no_update: bool,
    pub no_detect: bool,
    pub validate: bool,
    pub branch: Option<String>,
    pub download_workers: Option<usize>,
    pub lua_refresh: bool,
}

impl LaunchConfig {
    pub fn interval(&self) -> f32 {
        if (self.tickrate - 66.666_67).abs() < 0.001 {
            0.015
        } else {
            1.0 / self.tickrate
        }
    }
}

impl Default for LaunchConfig {
    fn default() -> Self {
        Self {
            ip: "0.0.0.0".parse().unwrap(),
            port: 27015,
            game_dir: PathBuf::from("garrysmod"),
            max_players: 16,
            tickrate: 66.666_67,
            console_commands: Vec::new(),
            insecure: false,
            lan: false,
            p2p: false,
            data_dir: None,
            no_workshop: false,
            game_dir_explicit: false,
            content_dir: None,
            no_update: false,
            no_detect: false,
            validate: false,
            branch: None,
            download_workers: None,
            lua_refresh: true,
        }
    }
}

pub fn parse(args: &[String]) -> LaunchConfig {
    let mut c = LaunchConfig::default();
    let mut i = 0;
    let mut current_plus: Option<String> = None;
    let flush = |cur: &mut Option<String>, cmds: &mut Vec<String>| {
        if let Some(s) = cur.take() {
            cmds.push(s);
        }
    };
    while i < args.len() {
        let a = &args[i];
        let next = args.get(i + 1).cloned();
        if let Some(cmd) = a.strip_prefix('+') {
            flush(&mut current_plus, &mut c.console_commands);
            current_plus = Some(cmd.to_string());
            i += 1;
            continue;
        }
        if a.starts_with('-') && a.len() > 1 && a[1..].chars().next().is_some_and(|ch| ch.is_ascii_alphabetic()) {
            flush(&mut current_plus, &mut c.console_commands);
            let key = a[1..].to_ascii_lowercase();
            let mut take = || {
                i += 1;
                next.clone().unwrap_or_default()
            };
            match key.as_str() {
                "port" => c.port = take().parse().unwrap_or(c.port),
                "ip" => c.ip = take().parse().unwrap_or(c.ip),
                "game" => {
                    c.game_dir = PathBuf::from(take());
                    c.game_dir_explicit = true;
                }
                "contentdir" => c.content_dir = Some(PathBuf::from(take())),
                "noupdate" => c.no_update = true,
                "nodetect" => c.no_detect = true,
                "validate" => c.validate = true,
                "branch" | "beta" => c.branch = Some(take()),
                "downloadworkers" => c.download_workers = take().parse().ok(),
                "maxplayers" => c.max_players = take().parse().unwrap_or(c.max_players),
                "tickrate" => c.tickrate = take().parse().unwrap_or(c.tickrate),
                "insecure" => c.insecure = true,
                "p2p" => c.p2p = true,
                "noworkshop" => c.no_workshop = true,
                "disableluarefresh" => c.lua_refresh = false,
                "datadir" => c.data_dir = Some(PathBuf::from(take())),
                _ => {}
            }
            i += 1;
            continue;
        }
        if let Some(cur) = current_plus.as_mut() {
            cur.push(' ');
            if a.contains(' ') {
                cur.push('"');
                cur.push_str(a);
                cur.push('"');
            } else {
                cur.push_str(a);
            }
        }
        i += 1;
    }
    flush(&mut current_plus, &mut c.console_commands);
    let mut rest = Vec::new();
    for cmd in c.console_commands.drain(..) {
        let toks = cvar::tokenize(&cmd);
        match toks.first().map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("maxplayers") => {
                if let Some(v) = toks.get(1).and_then(|v| v.parse().ok()) {
                    c.max_players = v;
                }
            }
            Some("sv_lan") => {
                c.lan = toks.get(1).map(|v| v != "0").unwrap_or(false);
                rest.push(cmd);
            }
            _ => rest.push(cmd),
        }
    }
    c.console_commands = rest;
    c.max_players = c.max_players.clamp(1, 128);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srcds_style_args() {
        let a: Vec<String> = "-console -game garrysmod -port 27020 +maxplayers 64 +gamemode sandbox +map gm_flatgrass +sv_lan 1 -tickrate 33"
            .split(' ')
            .map(String::from)
            .collect();
        let c = parse(&a);
        assert_eq!(c.port, 27020);
        assert_eq!(c.max_players, 64);
        assert!(c.lan);
        assert_eq!(c.tickrate, 33.0);
        assert_eq!(c.console_commands, vec!["gamemode sandbox", "map gm_flatgrass", "sv_lan 1"]);
        assert!(c.game_dir_explicit);
    }

    #[test]
    fn content_flags() {
        let a: Vec<String> = "-port 27090 -noupdate -contentdir E:/x -branch public -validate -downloadworkers 8 +map gm_flatgrass"
            .split(' ')
            .map(String::from)
            .collect();
        let c = parse(&a);
        assert!(!c.game_dir_explicit);
        assert!(c.no_update && c.validate);
        assert_eq!(c.content_dir, Some(PathBuf::from("E:/x")));
        assert_eq!(c.branch.as_deref(), Some("public"));
        assert_eq!(c.download_workers, Some(8));
        assert_eq!(c.console_commands, vec!["map gm_flatgrass"]);
    }
}
