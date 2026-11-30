use crate::game::Game;
use gmod::engine::TraceQuery;
use nav::{GenOptions, GenTrace, GenWorld, NavMesh, Vec3};
use std::sync::Arc;
use std::time::Instant;
use tracing::{info, warn};

const MASK_NPCSOLID_BRUSHONLY: i32 = 0x1 | 0x2 | 0x8 | 0x4000 | 0x20000;
const CONTENTS_WATER: i32 = 0x20;
const CONTENTS_SLIME: i32 = 0x10;

struct GenW {
    cm: Arc<bsp::CollisionModel>,
    disp: Option<Arc<crate::dispcol::DispCollision>>,
}

impl GenWorld for GenW {
    fn trace_hull(&self, start: Vec3, end: Vec3, mins: Vec3, maxs: Vec3) -> GenTrace {
        let s = [start.x, start.y, start.z];
        let e = [end.x, end.y, end.z];
        let mn = [mins.x, mins.y, mins.z];
        let mx = [maxs.x, maxs.y, maxs.z];
        let r = self.cm.trace(s, e, mn, mx, MASK_NPCSOLID_BRUSHONLY);
        let mut fraction = r.fraction;
        let mut normal = r.normal;
        if !r.startsolid {
            if let Some(d) = &self.disp {
                if let Some((f, n, _)) = d.sweep(s, e, mn, mx) {
                    if f < fraction {
                        fraction = f;
                        normal = n;
                    }
                }
            }
        }
        let endpos = Vec3::new(s[0] + (e[0] - s[0]) * fraction, s[1] + (e[1] - s[1]) * fraction, s[2] + (e[2] - s[2]) * fraction);
        GenTrace { fraction, endpos, normal: Vec3::new(normal[0], normal[1], normal[2]), startsolid: r.startsolid }
    }

    fn is_water(&self, pos: Vec3) -> bool {
        self.cm.point_contents([pos.x, pos.y, pos.z]) & (CONTENTS_WATER | CONTENTS_SLIME) != 0
    }
}

pub fn load_for_map(g: &mut Game, vfs: &vfs::Vfs, map: &str) {
    let path = format!("maps/{map}.nav");
    let mut mesh = match vfs.read(&path, vfs::PathId::Game) {
        Some(data) => match NavMesh::from_bytes(&data) {
            Ok(m) => {
                info!("loaded navigation mesh {path}: {} areas, {} ladders (version {})", m.area_count(), m.ladder_count(), m.version);
                if g.nav_bsp_size != 0 && m.bsp_size != 0 && m.bsp_size != g.nav_bsp_size {
                    warn!("the navigation mesh was built using a different version of this map");
                }
                m
            }
            Err(e) => {
                warn!("failed to parse {path}: {e}");
                NavMesh::new()
            }
        },
        None => NavMesh::new(),
    };
    if let Some(cm) = g.collision.clone() {
        mesh.check_water_level(|p| cm.point_contents([p.x, p.y, p.z]) & (CONTENTS_WATER | CONTENTS_SLIME) != 0);
    }
    *g.nav.write() = mesh;
}

fn generate(g: &mut Game) -> String {
    let Some(cm) = g.collision.clone() else { return "no map loaded".into() };
    let mut seeds: Vec<Vec3> = g.spawns.iter().map(|(o, _)| Vec3::new(o[0], o[1], o[2])).collect();
    seeds.extend(g.nav_seeds.iter().map(|s| Vec3::new(s[0], s[1], s[2])));
    if seeds.is_empty() {
        return "no player spawn points or walkable seeds to generate from".into();
    }
    let w = GenW { cm, disp: g.dispcol.clone() };
    let t = Instant::now();
    let (mut mesh, rep) = nav::generate(&w, &seeds, &GenOptions::default());
    mesh.bsp_size = g.nav_bsp_size;
    mesh.player_spawn_name = g.nav.read().player_spawn_name.clone();
    let msg = format!(
        "nav generation: {} seeds, {} nodes, {} cells, {} areas, {} connections{} in {:.2}s",
        rep.seeds,
        rep.nodes,
        rep.cells,
        rep.areas,
        rep.connections,
        if rep.truncated { " (node limit reached)" } else { "" },
        t.elapsed().as_secs_f64()
    );
    info!("{msg}");
    *g.nav.write() = mesh;
    let saved = save(g);
    format!("{msg}\n{saved}")
}

fn save(g: &mut Game) -> String {
    let Some(path) = g.nav_path.clone() else { return "no map loaded".into() };
    let m = g.nav.read();
    if m.area_count() == 0 {
        return "navigation mesh is empty, nothing saved".into();
    }
    match m.save(&path) {
        Ok(()) => format!("navigation mesh saved to {}", path.display()),
        Err(e) => format!("failed to save {}: {e}", path.display()),
    }
}

fn load(g: &mut Game) -> String {
    let Some(path) = g.nav_path.clone() else { return "no map loaded".into() };
    match NavMesh::load(&path) {
        Ok(mut m) => {
            if let Some(cm) = g.collision.clone() {
                m.check_water_level(|p| cm.point_contents([p.x, p.y, p.z]) & (CONTENTS_WATER | CONTENTS_SLIME) != 0);
            }
            let n = m.area_count();
            *g.nav.write() = m;
            format!("loaded {} ({n} areas)", path.display())
        }
        Err(e) => format!("failed to load {}: {e}", path.display()),
    }
}

pub fn nav_command(g: &mut Game, cmd: &str, args: &[f32]) -> Option<String> {
    Some(match cmd {
        "generate" => generate(g),
        "save" => save(g),
        "load" => load(g),
        "reset" => {
            *g.nav.write() = NavMesh::new();
            "navigation mesh cleared".into()
        }
        "seed" => {
            if args.len() >= 3 {
                g.nav_seeds.push([args[0], args[1], args[2]]);
            }
            format!("{} walkable seeds", g.nav_seeds.len())
        }
        "clearseeds" => {
            g.nav_seeds.clear();
            "walkable seeds cleared".into()
        }
        "info" => {
            let m = g.nav.read();
            format!("{} areas, {} ladders, {} places, version {}", m.area_count(), m.ladder_count(), m.places.len(), m.version)
        }
        "ground" => {
            if args.len() < 3 {
                return None;
            }
            let q = TraceQuery { collision_group: 0,
                start: [args[0], args[1], args[2] + 1.0],
                end: [args[0], args[1], args[2] - 32768.0],
                mask: MASK_NPCSOLID_BRUSHONLY,
                world_only: true,
                ..Default::default()
            };
            let h = crate::trace::trace(g, &q);
            if h.fraction >= 1.0 || h.startsolid {
                return None;
            }
            format!("{} {} {} {}", h.endpos[2], h.normal[0], h.normal[1], h.normal[2])
        }
        _ => return None,
    })
}


pub fn nextbot_move(g: &mut Game, idx: usize, inp: &[f64]) -> Vec<f64> {
    crate::nbloco::dispatch(g, idx as u32, inp)
}
