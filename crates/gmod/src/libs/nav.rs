use crate::engine::{Engine, TraceQuery};
use crate::ctx;
use mlua::{Function, Lua, MultiValue, Table, Value};
use nav::{AreaIdx, Corner, LadderConnection, LadderDir, LadderIdx, NavDir, NavMesh, NavWorld, PathOptions, Vec3};
use parking_lot::{Mutex, RwLock};
use std::cell::Cell;
use std::sync::Arc;

thread_local! {
    static ACTIVE: Cell<*const NavMesh> = const { Cell::new(std::ptr::null()) };
}

const MASK_NAV: i32 = 0x1 | 0x2 | 0x8 | 0x4000 | 0x10000;

type Eng = Arc<Mutex<Box<dyn Engine>>>;

struct EngWorld(Eng);

impl EngWorld {
    fn trace(&self, start: Vec3, end: Vec3, mins: Vec3, maxs: Vec3, mask: i32) -> crate::engine::TraceHit {
        let q = TraceQuery { collision_group: 0,
            start: [start.x, start.y, start.z],
            end: [end.x, end.y, end.z],
            mins: [mins.x, mins.y, mins.z],
            maxs: [maxs.x, maxs.y, maxs.z],
            mask,
            filter: Vec::new(),
            ignore_world: false,
            world_only: true,
        };
        self.0.lock().trace(&q)
    }
}

impl NavWorld for EngWorld {
    fn hull_clear(&self, start: Vec3, end: Vec3, mins: Vec3, maxs: Vec3) -> bool {
        let h = self.trace(start, end, mins, maxs, MASK_NAV);
        h.fraction >= 1.0 && !h.startsolid
    }

    fn line_clear(&self, start: Vec3, end: Vec3) -> bool {
        let h = self.trace(start, end, Vec3::ZERO, Vec3::ZERO, MASK_NAV);
        h.fraction >= 1.0 && !h.startsolid
    }

    fn ground_height(&self, pos: Vec3) -> Option<f32> {
        let h = self.trace(pos + Vec3::new(0.0, 0.0, 1.0), pos - Vec3::new(0.0, 0.0, 32768.0), Vec3::ZERO, Vec3::ZERO, MASK_NAV);
        if h.fraction < 1.0 && !h.startsolid {
            Some(h.endpos[2])
        } else {
            None
        }
    }
}

fn eng(lua: &Lua) -> Eng {
    ctx(lua).engine.clone()
}

fn arc(lua: &Lua) -> Option<Arc<RwLock<NavMesh>>> {
    ctx(lua).engine.lock().navmesh()
}

fn rd<R>(lua: &Lua, f: impl FnOnce(&NavMesh) -> R) -> Option<R> {
    let p = ACTIVE.with(|c| c.get());
    if !p.is_null() {
        return Some(f(unsafe { &*p }));
    }
    let a = arc(lua)?;
    let g = a.read_recursive();
    Some(f(&g))
}

fn wr<R>(lua: &Lua, f: impl FnOnce(&mut NavMesh) -> R) -> mlua::Result<Option<R>> {
    if !ACTIVE.with(|c| c.get()).is_null() {
        return Err(mlua::Error::runtime("the navmesh cannot be modified while a path is being computed"));
    }
    let Some(a) = arc(lua) else { return Ok(None) };
    let mut g = a.write();
    Ok(Some(f(&mut g)))
}

fn ai(m: &NavMesh, id: u32) -> Option<AreaIdx> {
    m.area_by_id(id)
}

fn li(m: &NavMesh, id: u32) -> Option<LadderIdx> {
    m.ladder_by_id(id)
}

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn out3(v: Vec3) -> (f32, f32, f32) {
    (v.x, v.y, v.z)
}

fn dir_of(d: Option<i32>) -> Option<NavDir> {
    d.and_then(|d| if d >= 0 { NavDir::from_index(d as usize) } else { None })
}

fn ids(m: &NavMesh, list: impl IntoIterator<Item = AreaIdx>) -> Vec<u32> {
    list.into_iter().filter_map(|a| m.try_area(a).map(|x| x.id())).collect()
}

fn which_of(i: i32) -> Option<LadderConnection> {
    Some(match i {
        0 => LadderConnection::TopForward,
        1 => LadderConnection::TopLeft,
        2 => LadderConnection::TopRight,
        3 => LadderConnection::TopBehind,
        4 => LadderConnection::Bottom,
        _ => return None,
    })
}

fn default_cost(m: &NavMesh, from: Option<AreaIdx>, to: AreaIdx, ladder: Option<LadderIdx>, length: f32, step: f32, jump: f32, drop: f32) -> f32 {
    let Some(from) = from else { return 0.0 };
    let dist = if let Some(l) = ladder {
        m.ladder(l).length
    } else if length > 0.0 {
        length
    } else {
        (m.area(to).center() - m.area(from).center()).length()
    };
    let mut cost = dist + m.cost_so_far(from);
    if ladder.is_none() {
        let dz = m.compute_adjacent_connection_height_change(from, to);
        if dz >= step {
            if dz >= jump {
                return -1.0;
            }
            cost += 5.0 * dist;
        } else if dz < -drop {
            return -1.0;
        }
    }
    cost
}

macro_rules! f {
    ($t:expr, $lua:expr, $name:expr, $f:expr) => {
        $t.set($name, $lua.create_function($f)?)?
    };
}

pub fn install(lua: &Lua) -> mlua::Result<()> {
    let t = lua.create_table()?;
    f!(t, lua, "loaded", |lua, ()| Ok(rd(lua, |m| m.area_count() > 0).unwrap_or(false)));
    f!(t, lua, "count", |lua, ()| Ok(rd(lua, |m| m.area_count()).unwrap_or(0)));
    f!(t, lua, "all", |lua, ()| Ok(rd(lua, |m| m.areas().iter().map(|a| a.id()).collect::<Vec<u32>>()).unwrap_or_default()));
    f!(t, lua, "blocked_list", |lua, ()| Ok(rd(lua, |m| ids(m, m.blocked_areas())).unwrap_or_default()));
    f!(t, lua, "getarea", |lua, (x, y, z, beneath): (f32, f32, f32, Option<f32>)| {
        Ok(rd(lua, |m| m.get_nav_area(v3(x, y, z), beneath.unwrap_or(120.0)).map(|a| m.area(a).id())).flatten())
    });
    f!(t, lua, "nearest", |lua, (x, y, z, anyz, maxd, los, ground): (f32, f32, f32, Option<bool>, Option<f32>, Option<bool>, Option<bool>)| {
        let w = EngWorld(eng(lua));
        let los = los.unwrap_or(false);
        let ground = ground.unwrap_or(true);
        Ok(rd(lua, |m| m.get_nearest_nav_area(v3(x, y, z), anyz.unwrap_or(false), maxd.unwrap_or(10000.0), los, ground, Some(&w)).map(|a| m.area(a).id())).flatten())
    });
    f!(t, lua, "find", |lua, (x, y, z, r, down, up): (f32, f32, f32, f32, f32, f32)| {
        let w = EngWorld(eng(lua));
        Ok(wr(lua, |m| {
            let Some(start) = m.get_nearest_nav_area(v3(x, y, z), false, 10000.0, false, true, Some(&w)) else { return Vec::new() };
            let list = m.collect_surrounding_areas(start, r, up, down);
            ids(m, list)
        })?
        .unwrap_or_default())
    });
    f!(t, lua, "findbox", |lua, (x1, y1, z1, x2, y2, z2): (f32, f32, f32, f32, f32, f32)| {
        Ok(rd(lua, |m| ids(m, m.find_in_box(v3(x1, y1, z1), v3(x2, y2, z2)))).unwrap_or_default())
    });
    f!(t, lua, "valid", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).is_some()).unwrap_or(false)));
    f!(t, lua, "lvalid", |lua, id: u32| Ok(rd(lua, |m| li(m, id).is_some()).unwrap_or(false)));
    f!(t, lua, "center", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).map(|a| out3(m.area(a).center()))).flatten().opt()));
    f!(t, lua, "corner", |lua, (id, c): (u32, i32)| {
        Ok(rd(lua, |m| ai(m, id).and_then(|a| Corner::from_index(c.max(0) as usize).map(|c| out3(m.area(a).corner(c))))).flatten().opt())
    });
    f!(t, lua, "extent", |lua, id: u32| {
        Ok(rd(lua, |m| {
            ai(m, id).map(|a| {
                let ar = m.area(a);
                let (lo, hi) = ar.extent();
                vec![lo.x, lo.y, lo.z, hi.x, hi.y, hi.z, ar.size_x(), ar.size_y()]
            })
        })
        .flatten()
        .map(MultiValue::from_iter_numbers).opt())
    });
    f!(t, lua, "z", |lua, (id, x, y): (u32, f32, f32)| Ok(rd(lua, |m| ai(m, id).map(|a| m.area(a).z_at(x, y))).flatten()));
    f!(t, lua, "attr", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).map(|a| m.area(a).attributes)).flatten()));
    f!(t, lua, "setattr", |lua, (id, v): (u32, u32)| {
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                m.set_attributes(a, v);
            }
        })?;
        Ok(())
    });
    f!(t, lua, "adj", |lua, (id, d): (u32, Option<i32>)| {
        Ok(rd(lua, |m| {
            let Some(a) = ai(m, id) else { return Vec::new() };
            let ar = m.area(a);
            match dir_of(d) {
                Some(d) => ids(m, ar.connections(d).iter().map(|c| c.area)),
                None => ids(m, ar.adjacent_areas()),
            }
        })
        .unwrap_or_default())
    });
    f!(t, lua, "adjcount", |lua, (id, d): (u32, Option<i32>)| {
        Ok(rd(lua, |m| {
            let Some(a) = ai(m, id) else { return 0 };
            match dir_of(d) {
                Some(d) => m.area(a).adjacent_count(d),
                None => m.area(a).total_adjacent_count(),
            }
        })
        .unwrap_or(0))
    });
    f!(t, lua, "incoming", |lua, (id, d): (u32, Option<i32>)| {
        Ok(rd(lua, |m| match ai(m, id) {
            Some(a) => ids(m, m.incoming_connections(a, dir_of(d))),
            None => Vec::new(),
        })
        .unwrap_or_default())
    });
    f!(t, lua, "connected", |lua, (id, o, d): (u32, u32, Option<i32>)| {
        Ok(rd(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => m.is_connected(a, b, dir_of(d)),
            _ => false,
        })
        .unwrap_or(false))
    });
    f!(t, lua, "connect", |lua, (id, o): (u32, u32)| {
        Ok(wr(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => m.connect_areas(a, b, None),
            _ => false,
        })?
        .unwrap_or(false))
    });
    f!(t, lua, "disconnect", |lua, (id, o): (u32, u32)| {
        Ok(wr(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => m.disconnect_areas(a, b),
            _ => false,
        })?
        .unwrap_or(false))
    });
    f!(t, lua, "closest", |lua, (id, x, y, z): (u32, f32, f32, f32)| Ok(rd(lua, |m| ai(m, id).map(|a| out3(m.area(a).closest_point(v3(x, y, z))))).flatten().opt()));
    f!(t, lua, "random", |lua, id: u32| {
        Ok(rd(lua, |m| ai(m, id).map(|a| out3(m.area(a).random_point(rand::random::<f32>(), rand::random::<f32>())))).flatten().opt())
    });
    f!(t, lua, "contains", |lua, (id, x, y, z): (u32, f32, f32, f32)| Ok(rd(lua, |m| ai(m, id).map(|a| m.area_contains_point(a, v3(x, y, z))).unwrap_or(false)).unwrap_or(false)));
    f!(t, lua, "dir", |lua, (id, x, y, z): (u32, f32, f32, f32)| Ok(rd(lua, |m| ai(m, id).map(|a| m.area(a).compute_direction(v3(x, y, z)) as i32)).flatten()));
    f!(t, lua, "heightchange", |lua, (id, o): (u32, u32)| {
        Ok(rd(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => m.compute_adjacent_connection_height_change(a, b),
            _ => 0.0,
        })
        .unwrap_or(0.0))
    });
    f!(t, lua, "groundchange", |lua, (id, o): (u32, u32)| {
        Ok(rd(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => {
                let (aa, bb) = (m.area(a), m.area(b));
                let on_other = bb.closest_point(aa.center());
                let on_me = aa.closest_point(on_other);
                on_other.z - on_me.z
            }
            _ => 0.0,
        })
        .unwrap_or(0.0))
    });
    f!(t, lua, "hiding", |lua, (id, flags): (u32, Option<u8>)| {
        Ok(rd(lua, |m| {
            let Some(a) = ai(m, id) else { return Vec::new() };
            let fl = flags.unwrap_or(0xff);
            m.area(a).hiding_spots_with(fl).flat_map(|s| [s.pos.x, s.pos.y, s.pos.z]).collect::<Vec<f32>>()
        })
        .unwrap_or_default())
    });
    f!(t, lua, "light", |lua, (id, x, y, z): (u32, Option<f32>, Option<f32>, Option<f32>)| {
        Ok(rd(lua, |m| {
            let Some(a) = ai(m, id) else { return 1.0 };
            let ar = m.area(a);
            match (x, y, z) {
                (Some(x), Some(y), Some(z)) => ar.light_intensity_at(nav::Vec3::new(x, y, z)),
                _ => ar.light_intensity_avg(),
            }
        })
        .unwrap_or(1.0))
    });
    f!(t, lua, "encounters", |lua, id: u32| {
        let rows: Vec<(u32, u8, u32, u8, Vec<f32>)> = rd(lua, |m| {
            let Some(a) = ai(m, id) else { return Vec::new() };
            let spot = |sid: u32| m.areas().iter().flat_map(|ar| ar.hiding_spots.iter()).find(|s| s.id == sid).map(|s| (s.pos, s.flags));
            m.area(a)
                .encounters
                .iter()
                .map(|e| {
                    let spots: Vec<f32> = e.spots.iter().filter_map(|o| spot(o.spot_id)).flat_map(|(p, f)| [p.x, p.y, p.z, f as f32]).collect();
                    (e.from_id, e.from_dir, e.to_id, e.to_dir, spots)
                })
                .collect()
        })
        .unwrap_or_default();
        let out = lua.create_table()?;
        for (i, (from, fd, to, td, spots)) in rows.into_iter().enumerate() {
            let r = lua.create_table()?;
            r.set("from", from)?;
            r.set("from_dir", fd)?;
            r.set("to", to)?;
            r.set("to_dir", td)?;
            r.set("spots", spots)?;
            out.raw_set(i + 1, r)?;
        }
        Ok(out)
    });
    f!(t, lua, "place", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).and_then(|a| m.area_place_name(a).map(|s| s.to_string()))).flatten().unwrap_or_default()));
    f!(t, lua, "setplace", |lua, (id, name): (u32, Option<String>)| {
        Ok(wr(lua, |m| match ai(m, id) {
            Some(a) => m.set_place(a, name.as_deref().filter(|s| !s.is_empty())),
            None => false,
        })?
        .unwrap_or(false))
    });
    f!(t, lua, "ladders", |lua, (id, d): (u32, Option<i32>)| {
        Ok(rd(lua, |m| {
            let Some(a) = ai(m, id) else { return Vec::new() };
            let ar = m.area(a);
            let mut out: Vec<LadderIdx> = Vec::new();
            match d {
                Some(0) => out.extend_from_slice(ar.ladders(LadderDir::Up)),
                Some(1) => out.extend_from_slice(ar.ladders(LadderDir::Down)),
                _ => {
                    out.extend_from_slice(ar.ladders(LadderDir::Up));
                    out.extend_from_slice(ar.ladders(LadderDir::Down));
                }
            }
            out.into_iter().filter_map(|l| m.try_ladder(l).map(|x| x.id())).collect::<Vec<u32>>()
        })
        .unwrap_or_default())
    });
    f!(t, lua, "vis", |lua, (id, o): (u32, u32)| {
        Ok(rd(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => m.visibility(a, b),
            _ => 0,
        })
        .unwrap_or(0))
    });
    f!(t, lua, "visareas", |lua, id: u32| {
        Ok(rd(lua, |m| match ai(m, id) {
            Some(a) => m.area(a).visible_areas.iter().filter(|b| b.attributes != 0 && m.area_by_id(b.id).is_some()).map(|b| b.id).collect::<Vec<u32>>(),
            None => Vec::new(),
        })
        .unwrap_or_default())
    });
    f!(t, lua, "flat", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).map(|a| m.area(a).is_flat()).unwrap_or(false)).unwrap_or(false)));
    f!(t, lua, "square", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).map(|a| m.area(a).is_roughly_square()).unwrap_or(false)).unwrap_or(false)));
    f!(t, lua, "coplanar", |lua, (id, o): (u32, u32)| {
        Ok(rd(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => m.area(a).is_coplanar(m.area(b)),
            _ => false,
        })
        .unwrap_or(false))
    });
    f!(t, lua, "overlap", |lua, (id, x, y, z, tol): (u32, f32, f32, f32, Option<f32>)| {
        Ok(rd(lua, |m| ai(m, id).map(|a| m.area(a).is_overlapping(v3(x, y, z), tol.unwrap_or(0.0))).unwrap_or(false)).unwrap_or(false))
    });
    f!(t, lua, "overlaparea", |lua, (id, o): (u32, u32)| {
        Ok(rd(lua, |m| match (ai(m, id), ai(m, o)) {
            (Some(a), Some(b)) => m.area(a).is_overlapping_area(m.area(b)),
            _ => false,
        })
        .unwrap_or(false))
    });
    f!(t, lua, "flags", |lua, id: u32| {
        Ok(rd(lua, |m| ai(m, id).map(|a| {
            let ar = m.area(a);
            (ar.underwater, ar.blocked, ar.damaging)
        }))
        .flatten().opt())
    });
    f!(t, lua, "setflag", |lua, (id, which, v): (u32, String, bool)| {
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                let ar = m.area_mut(a);
                match which.as_str() {
                    "blocked" => ar.blocked = v,
                    "damaging" => ar.damaging = v,
                    "underwater" => ar.underwater = v,
                    _ => {}
                }
            }
        })?;
        Ok(())
    });
    f!(t, lua, "remove", |lua, id: u32| {
        Ok(wr(lua, |m| match ai(m, id) {
            Some(a) => m.remove_area(a),
            None => false,
        })?
        .unwrap_or(false))
    });
    f!(t, lua, "setcorner", |lua, (id, c, x, y, z): (u32, i32, f32, f32, f32)| {
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                m.set_corner(a, Corner::from_index(c.max(0) as usize), v3(x, y, z));
            }
        })?;
        Ok(())
    });
    f!(t, lua, "placeonground", |lua, (id, c): (u32, Option<i32>)| {
        let w = EngWorld(eng(lua));
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                let corner = c.and_then(|c| if c >= 0 { Corner::from_index(c as usize) } else { None });
                m.place_on_ground(a, corner, |p| w.ground_height(p + Vec3::new(0.0, 0.0, nav::HALF_HUMAN_HEIGHT)));
            }
        })?;
        Ok(())
    });
    f!(t, lua, "addhiding", |lua, (id, x, y, z, flags): (u32, f32, f32, f32, Option<u8>)| {
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                m.add_hiding_spot(a, v3(x, y, z), flags.unwrap_or(nav::HIDING_SPOT_IN_COVER));
            }
        })?;
        Ok(())
    });
    f!(t, lua, "cost", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).map(|a| m.cost_so_far(a)).unwrap_or(0.0)).unwrap_or(0.0)));
    f!(t, lua, "total", |lua, id: u32| Ok(rd(lua, |m| ai(m, id).map(|a| m.total_cost(a)).unwrap_or(0.0)).unwrap_or(0.0)));
    f!(t, lua, "setcost", |lua, (id, v): (u32, f32)| {
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                m.set_cost_so_far(a, v);
            }
        })?;
        Ok(())
    });
    f!(t, lua, "settotal", |lua, (id, v): (u32, f32)| {
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                m.set_total_cost(a, v);
            }
        })?;
        Ok(())
    });
    f!(t, lua, "parent", |lua, id: u32| {
        Ok(rd(lua, |m| ai(m, id).map(|a| (m.parent(a).map(|p| m.area(p).id()), m.parent_how(a) as i32))).flatten().opt())
    });
    f!(t, lua, "setparent", |lua, (id, p, how): (u32, Option<u32>, Option<i32>)| {
        wr(lua, |m| {
            if let Some(a) = ai(m, id) {
                let pa = p.and_then(|p| ai(m, p));
                m.set_parent(a, pa, nav::Traverse::from_u8(how.unwrap_or(9).clamp(0, 9) as u8));
            }
        })?;
        Ok(())
    });
    f!(t, lua, "open", |lua, (op, id): (String, Option<u32>)| {
        let r = wr(lua, |m| {
            let a = id.and_then(|i| ai(m, i));
            match (op.as_str(), a) {
                ("add", Some(a)) => {
                    m.add_to_open_list(a);
                    Value::Nil
                }
                ("update", Some(a)) => {
                    m.update_on_open_list(a);
                    Value::Nil
                }
                ("remove", Some(a)) => {
                    m.remove_from_open_list(a);
                    Value::Nil
                }
                ("addclosed", Some(a)) => {
                    m.add_to_closed_list(a);
                    Value::Nil
                }
                ("removeclosed", Some(a)) => {
                    m.remove_from_closed_list(a);
                    Value::Nil
                }
                ("isopen", Some(a)) => Value::Boolean(m.is_open(a)),
                ("isclosed", Some(a)) => Value::Boolean(m.is_closed(a)),
                ("pop", _) => m.pop_open_list().map(|a| Value::Integer(m.area(a).id() as i64)).unwrap_or(Value::Nil),
                ("empty", _) => Value::Boolean(m.is_open_list_empty()),
                ("clear", _) => {
                    m.make_new_marker();
                    m.clear_search_lists();
                    Value::Nil
                }
                _ => Value::Nil,
            }
        })?;
        Ok(r.unwrap_or(Value::Nil))
    });
    f!(t, lua, "linfo", |lua, id: u32| {
        Ok(rd(lua, |m| {
            li(m, id).map(|l| {
                let ld = m.ladder(l);
                let n = ld.normal();
                vec![ld.width, ld.length, ld.top.x, ld.top.y, ld.top.z, ld.bottom.x, ld.bottom.y, ld.bottom.z, n.x, n.y, n.z, ld.dir as f32]
            })
        })
        .flatten()
        .map(MultiValue::from_iter_numbers).opt())
    });
    f!(t, lua, "lareas", |lua, id: u32| {
        Ok(rd(lua, |m| {
            li(m, id).map(|l| {
                let ld = m.ladder(l);
                let g = |a: Option<AreaIdx>| a.and_then(|a| m.try_area(a)).map(|x| x.id()).unwrap_or(0);
                (g(ld.top_forward), g(ld.top_left), g(ld.top_right), g(ld.top_behind), g(ld.bottom_area))
            })
        })
        .flatten().opt())
    });
    f!(t, lua, "lsetarea", |lua, (id, which, aid): (u32, i32, Option<u32>)| {
        wr(lua, |m| {
            if let (Some(l), Some(w)) = (li(m, id), which_of(which)) {
                let a = aid.and_then(|x| ai(m, x));
                m.set_ladder_area(l, w, a);
            }
        })?;
        Ok(())
    });
    f!(t, lua, "lconnect", |lua, (id, aid): (u32, u32)| {
        Ok(wr(lua, |m| match (li(m, id), ai(m, aid)) {
            (Some(l), Some(a)) => m.ladder_connect_to(l, a),
            _ => false,
        })?
        .unwrap_or(false))
    });
    f!(t, lua, "ldisconnect", |lua, (id, aid): (u32, u32)| {
        Ok(wr(lua, |m| match (li(m, id), ai(m, aid)) {
            (Some(l), Some(a)) => m.ladder_disconnect(l, a),
            _ => false,
        })?
        .unwrap_or(false))
    });
    f!(t, lua, "lremove", |lua, id: u32| {
        Ok(wr(lua, |m| match li(m, id) {
            Some(l) => m.remove_ladder(l),
            None => false,
        })?
        .unwrap_or(false))
    });
    f!(t, lua, "lposat", |lua, (id, h): (u32, f32)| Ok(rd(lua, |m| li(m, id).map(|l| out3(m.ladder(l).pos_at_height(h)))).flatten().opt()));
    f!(t, lua, "create", |lua, (x1, y1, z1, x2, y2, z2): (f32, f32, f32, f32, f32, f32)| {
        Ok(wr(lua, |m| {
            let a = m.create_area(v3(x1, y1, z1), v3(x2, y2, z2));
            m.area(a).id()
        })?)
    });
    f!(t, lua, "createladder", |lua, (tx, ty, tz, bx, by, bz, width, dx, dy): (f32, f32, f32, f32, f32, f32, f32, f32, f32)| {
        let dir = if dx.abs() > dy.abs() {
            if dx > 0.0 {
                NavDir::East
            } else {
                NavDir::West
            }
        } else if dy > 0.0 {
            NavDir::South
        } else {
            NavDir::North
        };
        Ok(wr(lua, |m| {
            let l = m.create_ladder(v3(tx, ty, tz), v3(bx, by, bz), width, dir);
            m.ladder(l).id()
        })?)
    });
    f!(t, lua, "marked", |lua, ()| Ok(rd(lua, |m| m.marked_area.and_then(|a| m.try_area(a)).map(|a| a.id())).flatten()));
    f!(t, lua, "setmarked", |lua, id: Option<u32>| {
        wr(lua, |m| {
            let a = id.and_then(|i| ai(m, i));
            m.set_marked_area(a);
        })?;
        Ok(())
    });
    f!(t, lua, "markedladder", |lua, ()| Ok(rd(lua, |m| m.marked_ladder.and_then(|l| m.try_ladder(l)).map(|l| l.id())).flatten()));
    f!(t, lua, "setmarkedladder", |lua, id: Option<u32>| {
        wr(lua, |m| {
            let l = id.and_then(|i| li(m, i));
            m.set_marked_ladder(l);
        })?;
        Ok(())
    });
    f!(t, lua, "spawnname", |lua, n: Option<String>| {
        if let Some(n) = n {
            wr(lua, |m| m.player_spawn_name = n)?;
            return Ok(None);
        }
        Ok(rd(lua, |m| m.player_spawn_name.clone()))
    });
    f!(t, lua, "cmd", |lua, (name, args): (String, Option<Vec<f32>>)| {
        if !ACTIVE.with(|c| c.get()).is_null() {
            return Err(mlua::Error::runtime("navmesh is busy"));
        }
        Ok(ctx(lua).engine.lock().nav_command(&name, &args.unwrap_or_default()))
    });
    f!(t, lua, "move", |lua, (idx, args): (u32, mlua::Variadic<f64>)| {
        let out = ctx(lua).engine.lock().nextbot_move(idx, &args);
        Ok(MultiValue::from_vec(out.into_iter().map(Value::Number).collect()))
    });
    f!(t, lua, "path", |lua, (sx, sy, sz, gx, gy, gz, start, opts, cost): (f32, f32, f32, f32, f32, f32, Option<u32>, Option<Table>, Option<Function>)| path(lua, v3(sx, sy, sz), v3(gx, gy, gz), start, opts, cost));
    lua.globals().set("__gnav", t)?;
    Ok(())
}

struct Opt<T>(Option<T>);

impl<T: mlua::IntoLuaMulti> mlua::IntoLuaMulti for Opt<T> {
    fn into_lua_multi(self, lua: &Lua) -> mlua::Result<MultiValue> {
        match self.0 {
            Some(v) => v.into_lua_multi(lua),
            None => Ok(MultiValue::new()),
        }
    }
}

trait IntoOpt<T> {
    fn opt(self) -> Opt<T>;
}

impl<T> IntoOpt<T> for Option<T> {
    fn opt(self) -> Opt<T> {
        Opt(self)
    }
}

trait NumMulti {
    fn from_iter_numbers(v: Vec<f32>) -> MultiValue;
}

impl NumMulti for MultiValue {
    fn from_iter_numbers(v: Vec<f32>) -> MultiValue {
        MultiValue::from_vec(v.into_iter().map(|x| Value::Number(x as f64)).collect())
    }
}

fn path(lua: &Lua, start: Vec3, goal: Vec3, start_area: Option<u32>, opts: Option<Table>, cost: Option<Function>) -> mlua::Result<MultiValue> {
    if !ACTIVE.with(|c| c.get()).is_null() {
        return Err(mlua::Error::runtime("Path:Compute cannot be called from inside a path cost function"));
    }
    let num = |k: &str, d: f32| -> f32 { opts.as_ref().and_then(|t| t.get::<Option<f32>>(k).ok().flatten()).unwrap_or(d) };
    let step = num("step", 18.0);
    let jump = num("jump", 64.0);
    let drop = num("drop", 200.0);
    let hull = num("hull", 26.0);
    let maxlen = num("maxlen", 0.0);
    let Some(a) = arc(lua) else { return Ok(MultiValue::new()) };
    let w = EngWorld(eng(lua));
    let mut err: Option<mlua::Error> = None;
    let result = {
        let mut m = a.write();
        if m.area_count() == 0 {
            return Ok(MultiValue::new());
        }
        let sa = start_area.and_then(|id| m.area_by_id(id));
        let po = PathOptions { max_path_length: maxlen, step_height: step, hull_width: hull, world: Some(&w), ..PathOptions::default() };
        let cb = |mesh: &NavMesh, from: Option<AreaIdx>, to: AreaIdx, ladder: Option<LadderIdx>, len: f32| -> f32 {
            match &cost {
                Some(f) => {
                    if err.is_some() {
                        return -1.0;
                    }
                    let prev = ACTIVE.with(|c| c.replace(mesh as *const NavMesh));
                    let r = f.call::<Option<f64>>((mesh.area(to).id(), from.map(|x| mesh.area(x).id()), ladder.map(|l| mesh.ladder(l).id()), len));
                    ACTIVE.with(|c| c.set(prev));
                    match r {
                        Ok(Some(v)) => v as f32,
                        Ok(None) => -1.0,
                        Err(e) => {
                            err = Some(e);
                            -1.0
                        }
                    }
                }
                None => default_cost(mesh, from, to, ladder, len, step, jump, drop),
            }
        };
        m.compute_path(start, sa, goal, &po, cb).map(|p| {
            let mut flat: Vec<f64> = Vec::with_capacity(p.segments.len() * 18);
            for s in &p.segments {
                let aid = m.try_area(s.area).map(|x| x.id()).unwrap_or(0);
                let lid = s.ladder.and_then(|l| m.try_ladder(l)).map(|l| l.id()).unwrap_or(0);
                flat.extend_from_slice(&[
                    aid as f64,
                    s.how as u8 as f64,
                    s.kind as u8 as f64,
                    s.pos.x as f64,
                    s.pos.y as f64,
                    s.pos.z as f64,
                    s.forward.x as f64,
                    s.forward.y as f64,
                    s.forward.z as f64,
                    s.length as f64,
                    s.distance_from_start as f64,
                    s.curvature as f64,
                    lid as f64,
                    s.portal_center.x as f64,
                    s.portal_center.y as f64,
                    s.portal_center.z as f64,
                    s.portal_half_width as f64,
                    0.0,
                ]);
            }
            (flat, p.complete)
        })
    };
    if let Some(e) = err {
        return Err(e);
    }
    match result {
        Some((flat, complete)) => Ok(MultiValue::from_vec(vec![Value::Table(lua.create_sequence_from(flat)?), Value::Boolean(complete)])),
        None => Ok(MultiValue::new()),
    }
}
