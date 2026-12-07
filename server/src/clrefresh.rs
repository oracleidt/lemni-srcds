use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use crate::game::TABLE_CLIENT_LUA_FILES;
use crate::server::Server;

pub struct ClientRefresh {
    tx: Sender<(Arc<vfs::Vfs>, Vec<String>)>,
    rx: Receiver<String>,
    known: usize,
    pub bundle_stale: bool,
}

impl ClientRefresh {
    pub fn start() -> Self {
        let (tx, wrx) = std::sync::mpsc::channel::<(Arc<vfs::Vfs>, Vec<String>)>();
        let (wtx, rx) = std::sync::mpsc::channel::<String>();
        let _ = std::thread::Builder::new().name("lua-refresh".into()).spawn(move || {
            let mut files: Vec<(String, PathBuf)> = Vec::new();
            let mut stamp: HashMap<String, Option<SystemTime>> = HashMap::new();
            loop {
                while let Ok((vfs, paths)) = wrx.try_recv() {
                    let list: Vec<(String, PathBuf)> = paths.into_iter().filter_map(|p| vfs.disk_path(&p, vfs::PathId::Game).map(|d| (p, d))).collect();
                    for (p, d) in &list {
                        if !stamp.contains_key(p) {
                            stamp.insert(p.clone(), std::fs::metadata(d).ok().and_then(|m| m.modified().ok()));
                        }
                    }
                    files = list;
                }
                for (p, d) in &files {
                    let now = std::fs::metadata(d).ok().and_then(|m| m.modified().ok());
                    let prev = stamp.get(p).copied().flatten();
                    if now.is_some() && now != prev {
                        stamp.insert(p.clone(), now);
                        if prev.is_some() && wtx.send(p.clone()).is_err() {
                            return;
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        });
        Self { tx, rx, known: 0, bundle_stale: false }
    }

    pub fn reset_manifest(&mut self) {
        self.known = 0;
        self.bundle_stale = false;
        while self.rx.try_recv().is_ok() {}
    }
}

fn is_real(path: &str) -> bool {
    !path.starts_with("lua/lemni_bundle/") && path != crate::luabundle::LOADER_HOST && path.ends_with(".lua")
}

impl Server {
    pub fn client_lua_refresh(&mut self) {
        if !self.cfg.lua_refresh {
            return;
        }
        let paths: Option<Vec<String>> = {
            let g = self.game.lock();
            let t = g.lua_plain.as_ref().or_else(|| g.tables.tables.get(TABLE_CLIENT_LUA_FILES));
            t.filter(|t| t.len() != self.clrefresh.known).map(|t| (0..t.len()).filter_map(|i| t.get(i).map(|e| e.string.clone())).collect())
        };
        if let Some(paths) = paths {
            self.clrefresh.known = paths.len();
            let list: Vec<String> = paths.into_iter().filter(|p| is_real(p)).collect();
            let _ = self.clrefresh.tx.send((self.vfs.clone(), list));
        }
        let mut changed: Vec<String> = Vec::new();
        while let Ok(p) = self.clrefresh.rx.try_recv() {
            if !changed.contains(&p) {
                changed.push(p);
            }
        }
        self.push_client_files(changed);
    }

    pub fn refresh_file_command(&mut self, arg: &str) {
        let path = format!("lua/{}", vfs::normalize(arg.trim().trim_matches('"')));
        crate::conln!("Trying to auto refresh file '{path}'");
        let found = self.lua.as_ref().is_some_and(|rt| rt.refresh_file(&path));
        if !found {
            crate::conln!("lua_refresh_file: Failed to find the file");
            return;
        }
        let client = {
            let g = self.game.lock();
            let t = g.lua_plain.as_ref().or_else(|| g.tables.tables.get(TABLE_CLIENT_LUA_FILES));
            t.is_some_and(|t| t.find(&path).is_some())
        };
        if client {
            self.push_client_files(vec![path]);
        }
    }

    fn push_client_files(&mut self, changed: Vec<String>) {
        if changed.is_empty() {
            return;
        }
        let hashes = self.luasend.register_files(&self.vfs, &self.cvars, &changed);
        {
            let mut g = self.game.lock();
            let tick = g.next_stamp();
            for (p, h) in changed.iter().zip(&hashes) {
                let Some(h) = h else { continue };
                if let Some(t) = g.tables.tables.get_mut(TABLE_CLIENT_LUA_FILES) {
                    if let Some(i) = t.find(p) {
                        let _ = t.set_userdata(i, Some(h.to_vec()), tick);
                    }
                }
                if let Some(t) = g.lua_plain.as_mut() {
                    if let Some(i) = t.find(p) {
                        if t.get(i).and_then(|e| e.userdata.as_deref()) != Some(h.as_slice()) {
                            self.clrefresh.bundle_stale = true;
                        }
                        let _ = t.set_userdata(i, Some(h.to_vec()), tick);
                    }
                }
            }
        }
        let packed = self.game.lock().lua_plain.is_some();
        let bundled: Vec<i64> = self.clients.iter().enumerate().filter_map(|(s, c)| c.as_ref().filter(|c| packed && !c.nopack).map(|_| s as i64 + 1)).collect();
        let plain: Vec<i64> = self.clients.iter().enumerate().filter_map(|(s, c)| c.as_ref().filter(|c| !packed || c.nopack).map(|_| s as i64 + 1)).collect();
        let Some(rt) = self.lua.as_ref().filter(|_| !bundled.is_empty() || !plain.is_empty()) else { return };
        for p in changed.iter() {
            if let Err(e) = rt.call_global("__lemni_cl_refresh", (p.as_str(), bundled.clone(), plain.clone())) {
                rt.report_error(&e);
            }
        }
    }
}

