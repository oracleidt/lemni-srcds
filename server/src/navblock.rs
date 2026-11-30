use crate::game::Game;
use crate::server::Server;
use gmod::engine::TraceQuery;
use std::collections::HashMap;

const MASK_NPCSOLID_BRUSHONLY: i32 = 1 | 2 | 8 | 0x4000 | 0x20000;
const HALF_HUMAN_HEIGHT: f32 = 35.5;
const HALF_HUMAN_WIDTH: f32 = 16.0;
const DUCK_HULL_MAX_Z: f32 = 36.0;

#[derive(Default)]
pub struct NavBlockState {
    pub test_at: Option<f64>,
    pub timers: HashMap<u32, (f64, f64)>,
}

fn walkable_filter(g: &Game) -> Vec<u32> {
    let mut out = Vec::new();
    let np = g.players.len();
    for idx in 1..g.world.high_water.min(world::MAX_EDICTS) {
        if g.world.ents[idx].is_none() {
            continue;
        }
        if idx <= np {
            out.push(idx as u32);
            continue;
        }
        let cls = g.classname(idx);
        let walkable = if cls.starts_with("npc_") {
            true
        } else if cls.starts_with("func_door") || cls.starts_with("prop_door") {
            true
        } else if cls == "func_brush" {
            g.brush_solidity.get(&idx).copied().unwrap_or(0) == 1
        } else if cls.starts_with("func_breakable") || cls.starts_with("prop_physics") || cls.starts_with("prop_dynamic") {
            matches!(g.world.get(idx, "m_takedamage"), Some(sendtable::Value::Int(2)))
        } else {
            false
        };
        if walkable {
            out.push(idx as u32);
        }
    }
    out
}

fn area_starts_solid(g: &Game, filter: &[u32], center: [f32; 3], sx: f32, sy: f32) -> bool {
    let origin = [center[0], center[1], center[2] + HALF_HUMAN_HEIGHT];
    let hx = (sx / 2.0 - 5.0).min(HALF_HUMAN_WIDTH).max(1.0);
    let hy = (sy / 2.0 - 5.0).min(HALF_HUMAN_WIDTH).max(1.0);
    let q = TraceQuery { collision_group: 0,
        start: origin,
        end: origin,
        mins: [-hx, -hy, 0.0],
        maxs: [hx, hy, DUCK_HULL_MAX_Z - HALF_HUMAN_HEIGHT],
        mask: MASK_NPCSOLID_BRUSHONLY,
        filter: filter.to_vec(),
        ignore_world: false,
        world_only: false,
    };
    crate::trace::trace(g, &q).startsolid
}

impl Server {
    pub fn nav_block_frame(&mut self) {
        let mut events: Vec<(u32, bool)> = Vec::new();
        {
            let mut g = self.game.lock();
            let now = g.curtime;
            let force = matches!(g.navblock.test_at, Some(t) if now >= t);
            let due: Vec<u32> = if force {
                Vec::new()
            } else {
                g.navblock.timers.iter().filter(|(_, (t, _))| now >= *t).map(|(k, _)| *k).collect()
            };
            if !force && due.is_empty() {
                return;
            }
            let filter = walkable_filter(&g);
            let nav = g.nav.clone();
            let mut mesh = nav.write();
            let areas: Vec<_> = mesh.area_indices().collect();
            if force {
                g.navblock.test_at = None;
                for a in areas {
                    let (id, c, sx, sy, was) = {
                        let ar = mesh.area(a);
                        let c = ar.center();
                        (ar.id(), [c.x, c.y, c.z], ar.size_x(), ar.size_y(), ar.blocked)
                    };
                    let interval = g.navblock.timers.get(&id).map(|t| t.1).unwrap_or(0.0);
                    let interval = (interval + 1.0).min(5.0);
                    let blocked = area_starts_solid(&g, &filter, c, sx, sy);
                    mesh.area_mut(a).blocked = blocked;
                    if blocked {
                        g.navblock.timers.insert(id, (now + interval, interval));
                    } else {
                        g.navblock.timers.remove(&id);
                    }
                    if was != blocked {
                        events.push((id, blocked));
                    }
                }
            } else {
                for a in areas {
                    let (id, c, sx, sy) = {
                        let ar = mesh.area(a);
                        let c = ar.center();
                        (ar.id(), [c.x, c.y, c.z], ar.size_x(), ar.size_y())
                    };
                    if !due.contains(&id) {
                        continue;
                    }
                    let interval = g.navblock.timers.get(&id).map(|t| t.1).unwrap_or(0.0);
                    let interval = (interval + 1.0).min(5.0);
                    if !area_starts_solid(&g, &filter, c, sx, sy) {
                        mesh.area_mut(a).blocked = false;
                        g.navblock.timers.remove(&id);
                        events.push((id, false));
                    } else {
                        g.navblock.timers.insert(id, (now + interval, interval));
                    }
                }
            }
        }
        if let Some(rt) = &self.lua {
            use gmod::EventValue as Ev;
            for (id, blocked) in events {
                rt.fire_game_event("nav_blocked", &[("area", Ev::Int(id as i64)), ("blocked", Ev::Bool(blocked))]);
            }
        }
    }
}
