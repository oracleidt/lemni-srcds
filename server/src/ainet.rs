use crate::game::Game;
use ainet::{AiWorld, MapEnt, Network, Trace};
use parking_lot::RwLock;
use std::sync::Arc;
use std::time::Instant;
use tracing::{info, warn};

#[derive(Default)]
pub struct AiState {
    pub net: Arc<RwLock<Network>>,
    pub map: String,
    pub gravity: f32,
    pub write_path: Option<std::path::PathBuf>,
}

pub struct WorldOnly {
    pub cm: Arc<bsp::CollisionModel>,
    pub disp: Option<Arc<crate::dispcol::DispCollision>>,
}

impl AiWorld for WorldOnly {
    fn trace(&self, s: [f32; 3], e: [f32; 3], mins: [f32; 3], maxs: [f32; 3], mask: i32, _ignore: &[i32]) -> Trace {
        let r = self.cm.trace(s, e, mins, maxs, mask);
        let mut fraction = r.fraction;
        let mut normal = r.normal;
        let mut ent = if r.fraction < 1.0 || r.startsolid { 0 } else { -1 };
        if !r.startsolid {
            if let Some(d) = &self.disp {
                let mut mn = mins;
                let mut mx = maxs;
                for k in 0..3 {
                    if mx[k] - mn[k] < 0.02 {
                        mn[k] -= 0.01;
                        mx[k] += 0.01;
                    }
                }
                if let Some((f, n, _)) = d.sweep(s, e, mn, mx) {
                    if f < fraction {
                        fraction = f;
                        normal = n;
                        ent = 0;
                    }
                }
            }
        }
        let endpos = [s[0] + (e[0] - s[0]) * fraction, s[1] + (e[1] - s[1]) * fraction, s[2] + (e[2] - s[2]) * fraction];
        Trace { fraction, endpos, normal, startsolid: r.startsolid, allsolid: r.allsolid, ent }
    }
}

fn gi(g: &Game, idx: usize, n: &str) -> i32 {
    match g.world.get(idx, n) {
        Some(sendtable::Value::Int(v)) => *v,
        _ => 0,
    }
}

fn gv(g: &Game, idx: usize, n: &str) -> [f32; 3] {
    match g.world.get(idx, n) {
        Some(sendtable::Value::Vector(v)) => *v,
        _ => [0.0; 3],
    }
}

pub fn ai_ent(g: &Game, idx: usize) -> Option<gmod::engine::AiEnt> {
    let e = g.world.ents.get(idx)?.as_ref()?;
    let sc = g.world.reg.classes[e.class].name.clone();
    let classname = g.classname(idx);
    let is_player = sc == "CGMOD_Player";
    let is_npc = !is_player && (sc == "CAI_BaseNPC" || sc.starts_with("CNPC_") || sc == "CSENT_AI");
    let is_vehicle = classname.starts_with("prop_vehicle") || sc.starts_with("CPropJeep") || sc.starts_with("CPropAirboat") || sc == "CPropVehicleDriveable" || sc == "CPropVehiclePrisonerPod";
    let in_vehicle = if is_player { crate::vehicle::parent_of(&g.world, idx).map(|v| v as i32).unwrap_or(-1) } else { -1 };
    let origin = if is_player { crate::vehicle::abs_origin(&g.world, idx) } else { gv(g, idx, "m_vecOrigin") };
    let (mins, maxs) = if is_player {
        let ducked = gi(g, idx, "m_fFlags") & 2 != 0;
        ([-16.0, -16.0, 0.0], [16.0, 16.0, if ducked { 36.0 } else { 72.0 }])
    } else {
        (gv(g, idx, "m_vecMins"), gv(g, idx, "m_vecMaxs"))
    };
    Some(gmod::engine::AiEnt {
        server_class: sc,
        classname,
        origin,
        angles: gv(g, idx, "m_angRotation"),
        mins,
        maxs,
        movetype: gi(g, idx, "movetype"),
        is_player,
        is_npc,
        is_vehicle,
        in_vehicle,
        moving: gi(g, idx, "m_bIsMoving") != 0,
    })
}

fn graph_path(map: &str) -> String {
    format!("maps/graphs/{map}.ain")
}

pub fn load_for_map(g: &mut Game, vfs: &vfs::Vfs, map: &str, b: &bsp::Bsp, game_dir: &std::path::Path, gravity: f32) {
    let ents = b.entities();
    let mapents: Vec<MapEnt> = ents.iter().map(|e| MapEnt { kv: &e.kv }).collect();
    let (meta, node_ents) = ainet::collect(&mapents);
    let path = graph_path(map);
    g.ai.map = map.to_string();
    g.ai.gravity = gravity;
    g.ai.write_path = Some(game_dir.join("maps").join("graphs").join(format!("{map}.ain")));
    let mut net = match vfs.read(&path, vfs::PathId::Game) {
        Some(data) => match Network::load(&data, b.map_revision) {
            Ok(n) => {
                info!("loaded AI node graph {path}: {} nodes, {} links", n.nodes.len(), n.links.len());
                Some(n)
            }
            Err(ainet::AinError::MapVersion(v)) => {
                info!("AI node graph {path} is out of date (map version changed {v} -> {})", b.map_revision);
                None
            }
            Err(e) => {
                info!("AI node graph {path} is out of date ({e:?})");
                None
            }
        },
        None => None,
    };
    if net.is_none() && node_ents > 0 {
        if let Some(cm) = g.collision.clone() {
            info!("Node graph out of date. Rebuilding... ({node_ents} nodes)");
            let w = WorldOnly { cm, disp: g.dispcol.clone() };
            let mut n = meta.clone();
            ainet::create_nodes(&mut n, &mapents);
            n.map_version = b.map_revision;
            n.attach_hints();
            let t = Instant::now();
            let rep = ainet::build(&mut n, &w, gravity);
            info!("built AI node graph: {} nodes ({} climb exits), {} links, {} fallen, in {:.2}s", rep.nodes, rep.climb_added, rep.links, rep.fallen, t.elapsed().as_secs_f64());
            n.rebuilt = true;
            if let Some(p) = &g.ai.write_path {
                if let Some(dir) = p.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                match std::fs::write(p, n.save()) {
                    Ok(()) => info!("saved AI node graph to {}", p.display()),
                    Err(e) => warn!("failed to save {}: {e}", p.display()),
                }
            }
            net = Some(n);
        }
    }
    let mut net = net.unwrap_or_default();
    net.hints = meta.hints;
    net.dynlinks = meta.dynlinks;
    net.attach_hints();
    net.attach_dynlinks();
    *g.ai.net.write() = net;
}

pub fn command(g: &mut Game, b: Option<&bsp::Bsp>, cmd: &str) -> String {
    match cmd {
        "info" => {
            let n = g.ai.net.read();
            let zones: std::collections::HashSet<i16> = n.nodes.iter().map(|x| x.zone).collect();
            format!(
                "{} nodes, {} links, {} hints, {} dynamic links, {} zones, map version {}, {}",
                n.nodes.len(),
                n.links.len(),
                n.hints.len(),
                n.dynlinks.len(),
                zones.len(),
                n.map_version,
                if n.rebuilt { "rebuilt" } else if n.from_file { "loaded from .ain" } else { "empty" }
            )
        }
        "compare" | "rebuild" | "rebuild_save" => {
            let Some(b) = b else { return "no map loaded".into() };
            let Some(cm) = g.collision.clone() else { return "no map loaded".into() };
            let ents = b.entities();
            let mapents: Vec<MapEnt> = ents.iter().map(|e| MapEnt { kv: &e.kv }).collect();
            let (meta, _) = ainet::collect(&mapents);
            let mut n = meta.clone();
            ainet::create_nodes(&mut n, &mapents);
            n.map_version = b.map_revision;
            n.attach_hints();
            let w = WorldOnly { cm, disp: g.dispcol.clone() };
            let t = Instant::now();
            let rep = ainet::build(&mut n, &w, g.ai.gravity.max(1.0));
            let took = t.elapsed().as_secs_f64();
            let mut msg = format!("built {} nodes, {} links, {} fallen in {:.2}s\n", rep.nodes, rep.links, rep.fallen, took);
            if cmd == "compare" {
                let cur = g.ai.net.read();
                msg.push_str(&ainet::compare(&n, &cur));
                for (i, nd) in n.nodes.iter().enumerate().filter(|(_, nd)| nd.info & ainet::NODE_FALLEN != 0).take(12) {
                    msg.push_str(&format!("\nfallen {i} {:?} type {}", nd.origin, nd.ntype));
                }
            } else {
                n.hints = meta.hints;
                n.dynlinks = meta.dynlinks;
                n.rebuilt = true;
                n.attach_hints();
                n.attach_dynlinks();
                if cmd == "rebuild_save" {
                    if let Some(p) = &g.ai.write_path {
                        if let Some(dir) = p.parent() {
                            let _ = std::fs::create_dir_all(dir);
                        }
                        match std::fs::write(p, n.save()) {
                            Ok(()) => msg.push_str(&format!("saved {}", p.display())),
                            Err(e) => msg.push_str(&format!("failed to save {}: {e}", p.display())),
                        }
                    }
                }
                *g.ai.net.write() = n;
            }
            msg
        }
        _ => "usage: ai_graph info|compare|rebuild|rebuild_save".into(),
    }
}
