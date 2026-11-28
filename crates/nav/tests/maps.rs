use std::path::PathBuf;

use nav::*;

const MAPS: &str = "garrysmod/maps";

fn map_path(name: &str, ext: &str) -> PathBuf {
    PathBuf::from(MAPS).join(format!("{name}.{ext}"))
}

fn load(name: &str) -> Option<(Vec<u8>, NavMesh)> {
    let p = map_path(name, "nav");
    let data = std::fs::read(&p).ok()?;
    let mesh = NavMesh::from_bytes(&data).expect("parse");
    Some((data, mesh))
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn components(mesh: &NavMesh) -> Vec<usize> {
    let n = mesh.area_count();
    let mut comp = vec![usize::MAX; n];
    let mut next = 0;
    for s in 0..n {
        if comp[s] != usize::MAX {
            continue;
        }
        let mut stack = vec![s];
        comp[s] = next;
        while let Some(i) = stack.pop() {
            let a = &mesh.areas()[i];
            let mut adj: Vec<usize> = a.adjacent_areas().map(|x| x.index()).collect();
            for d in [LadderDir::Up, LadderDir::Down] {
                for l in a.ladders(d) {
                    adj.extend(mesh.ladder(*l).connected_areas().iter().flatten().map(|x| x.index()));
                }
            }
            for j in adj {
                if comp[j] == usize::MAX {
                    comp[j] = next;
                    stack.push(j);
                }
            }
        }
        next += 1;
    }
    comp
}

fn reachable(mesh: &NavMesh, a: AreaIdx, b: AreaIdx) -> bool {
    let mut seen = vec![false; mesh.area_count()];
    let mut stack = vec![a];
    seen[a.index()] = true;
    while let Some(x) = stack.pop() {
        if x == b {
            return true;
        }
        let area = mesh.area(x);
        let mut next: Vec<AreaIdx> = area.adjacent_areas().collect();
        for l in area.ladders(LadderDir::Up) {
            let ld = mesh.ladder(*l);
            next.extend([ld.top_forward, ld.top_left, ld.top_right].into_iter().flatten());
        }
        for l in area.ladders(LadderDir::Down) {
            next.extend(mesh.ladder(*l).bottom_area);
        }
        for n in next {
            if !seen[n.index()] {
                seen[n.index()] = true;
                stack.push(n);
            }
        }
    }
    false
}

#[test]
fn parse_both_maps_fully() {
    for (name, areas) in [("gm_construct", 2271usize), ("gm_flatgrass", 853usize)] {
        let Some((data, mesh)) = load(name) else {
            eprintln!("skip {name}: not found");
            continue;
        };
        assert_eq!(mesh.version, 16);
        assert_eq!(mesh.sub_version, 0);
        assert!(mesh.analyzed);
        assert!(mesh.custom_data.is_empty(), "{name}: {} trailing bytes", mesh.custom_data.len());
        assert_eq!(mesh.area_count(), areas);
        assert_eq!(mesh.load_report, LoadReport::default());
        if let Ok(md) = std::fs::metadata(map_path(name, "bsp")) {
            assert_eq!(mesh.bsp_size as u64, md.len(), "{name}: bsp size");
        }
        let s = mesh.stats();
        assert_eq!(s.degenerate_areas, 0);
        assert_eq!(s.self_connections, 0);
        assert_eq!(s.unresolved_visibility_refs, 0);
        assert!(s.connections_back_any as f64 / s.connections as f64 > 0.95);
        for a in mesh.areas() {
            assert!(a.size_x() > 0.0 && a.size_y() > 0.0);
            assert!(a.nw_corner().x.abs() < 32768.0 && a.nw_corner().y.abs() < 32768.0 && a.nw_corner().z.abs() < 32768.0);
            for l in a.light_intensity {
                assert!((0.0..=1.0001).contains(&l), "{name}: light {l}");
            }
            for spot in &a.hiding_spots {
                assert!(a.is_overlapping(spot.pos, 1.0), "{name}: hiding spot outside area");
            }
        }
        assert_eq!(mesh.area_by_id(mesh.areas()[0].id()), Some(AreaIdx(0)));
        assert!(!data.is_empty());
    }
}

#[test]
fn byte_identical_round_trip() {
    for name in ["gm_construct", "gm_flatgrass"] {
        let Some((data, mesh)) = load(name) else { continue };
        let out = mesh.to_bytes().unwrap();
        assert_eq!(out.len(), data.len());
        assert!(out == data, "{name}: round trip differs");
        let again = NavMesh::from_bytes(&out).unwrap();
        assert!(again == mesh);
    }
}

#[test]
fn write_older_versions() {
    let Some((_, mesh)) = load("gm_flatgrass") else { return };
    for v in [6u32, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16] {
        let bytes = mesh.to_bytes_version(v).unwrap();
        let m2 = NavMesh::from_bytes(&bytes).unwrap();
        assert_eq!(m2.version, v);
        assert_eq!(m2.area_count(), mesh.area_count());
        assert_eq!(m2.to_bytes().unwrap(), bytes, "v{v} re-write");
        for (a, b) in mesh.areas().iter().zip(m2.areas()) {
            assert_eq!(a.id(), b.id());
            assert_eq!(a.nw_corner(), b.nw_corner());
            assert_eq!(a.se_corner(), b.se_corner());
            for d in NavDir::ALL {
                assert_eq!(a.connections(d), b.connections(d));
            }
            assert_eq!(a.hiding_spots, b.hiding_spots);
        }
    }
    assert!(matches!(mesh.to_bytes_version(5), Err(NavError::UnsupportedVersion(5))));
    assert!(matches!(NavMesh::from_bytes(&[0, 0, 0, 0]), Err(NavError::BadMagic(0))));
    let full = mesh.to_bytes().unwrap();
    for cut in [5usize, 30, 1000, full.len() - 3] {
        assert!(NavMesh::from_bytes(&full[..cut]).is_err());
    }
}

#[test]
fn spatial_queries() {
    for name in ["gm_construct", "gm_flatgrass"] {
        let Some((_, mesh)) = load(name) else { continue };
        for (i, a) in mesh.areas().iter().enumerate() {
            let me = AreaIdx(i as u32);
            for c in Corner::ALL {
                let p = a.corner(c);
                assert!((a.z_at_point(p) - p.z).abs() < 0.01, "{name}: corner z");
            }
            let c = a.center();
            let cz = c.with_z(a.z_at_point(c));
            let got = mesh.get_nav_area(cz, 120.0).expect("area at center");
            let ga = mesh.area(got);
            assert!(ga.is_overlapping(cz, 0.0));
            assert!(ga.z_at_point(cz) >= cz.z - 0.01);
            assert!(ga.z_at_point(cz) <= cz.z + 5.0);
            let near = mesh.get_nearest_nav_area(cz, false, 10000.0, false, true, None).unwrap();
            assert!(mesh.area(near).closest_point(cz).distance(cz) < 0.01);
            assert!(mesh.areas_in_radius(cz, 1.0).contains(&me));
            let (lo, hi) = a.extent();
            assert!(mesh.find_in_box(lo, hi).contains(&me));
            assert!(a.is_overlapping(c, 0.0));
            assert!(!a.is_overlapping(a.se_corner() + Vec3::new(1.0, 1.0, 0.0), 0.0));
        }
        let far = Vec3::new(1.0e6, 1.0e6, 0.0);
        assert!(mesh.get_nav_area(far, 120.0).is_none());
        assert!(mesh.get_nearest_nav_area(far, false, 1000.0, false, true, None).is_none());
        assert!(mesh.get_nearest_nav_area(far, false, 1.0e7, false, true, None).is_some());
        let a0 = mesh.areas()[0].center();
        let above = a0 + Vec3::new(0.0, 0.0, 500.0);
        assert!(mesh.get_nav_area(above, 120.0).is_none() || mesh.area(mesh.get_nav_area(above, 120.0).unwrap()).z_at_point(above) > a0.z + 300.0);
    }
}

#[test]
fn flatgrass_floor_heights() {
    let Some((_, mesh)) = load("gm_flatgrass") else { return };
    let a = mesh.get_nav_area(Vec3::new(0.0, 0.0, -12288.0 + 10.0), 120.0);
    let a = a.expect("flatgrass has floor at origin");
    assert!((mesh.area(a).z_at(0.0, 0.0) - (-12288.0)).abs() < 2.0);
    assert!(mesh.area(a).is_flat());
}

#[test]
fn path_random_pairs_construct() {
    let Some((_, mut mesh)) = load("gm_construct") else { return };
    let comp = components(&mesh);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = mesh.area_count();
    let opts = PathOptions::default();
    let mut found = 0;
    let mut tested = 0;
    while tested < 400 {
        let a = AreaIdx(rng.below(n) as u32);
        let b = AreaIdx(rng.below(n) as u32);
        let start = mesh.area(a).center();
        let goal = mesh.area(b).center();
        let p = mesh.compute_path(start, Some(a), goal, &opts, shortest_path_cost).expect("path");
        tested += 1;
        assert_eq!(p.start_area, a);
        if let Some(g) = p.goal_area {
            assert_eq!(p.complete, reachable(&mesh, a, g), "completeness must match directed reachability");
        }
        let _ = &comp;
        if p.complete {
            found += 1;
        }
        for w in p.areas.windows(2) {
            assert!(mesh.is_connected(w[0], w[1], None), "consecutive areas connected");
        }
        let mut last = -1.0;
        for s in &p.segments {
            assert!(s.distance_from_start >= last);
            last = s.distance_from_start;
            assert!(s.pos.x.is_finite() && s.pos.y.is_finite() && s.pos.z.is_finite());
        }
        for s in p.segments.iter().filter(|s| s.how <= Traverse::GoWest && s.kind == SegmentType::OnGround) {
            assert!(s.portal_half_width >= 0.0);
        }
        let end = p.end_position().unwrap();
        if p.complete {
            assert!(end.distance(goal.with_z(end.z)) < 0.01);
        }
    }
    assert!(found > tested / 2, "found {found}/{tested}");
}

#[test]
fn unreachable_falls_back_to_closest() {
    let Some((_, mut mesh)) = load("gm_construct") else { return };
    let comp = components(&mesh);
    let main = {
        let mut counts = std::collections::HashMap::new();
        for c in &comp {
            *counts.entry(*c).or_insert(0usize) += 1;
        }
        *counts.iter().max_by_key(|(_, n)| **n).unwrap().0
    };
    let a = (0..mesh.area_count()).find(|&i| comp[i] == main).unwrap();
    let b = (0..mesh.area_count()).find(|&i| comp[i] != main).unwrap();
    let start = mesh.area(AreaIdx(a as u32)).center();
    let goal = mesh.area(AreaIdx(b as u32)).center();
    let r = mesh.build_path(AreaIdx(a as u32), Some(AreaIdx(b as u32)), Some(goal), 0.0, shortest_path_cost);
    assert!(!r.found);
    assert_eq!(comp[r.closest.index()], main);
    let closest_d = mesh.area(r.closest).center().distance(goal);
    for (i, c) in comp.iter().enumerate() {
        if *c == main {
            assert!(mesh.area(AreaIdx(i as u32)).center().distance(goal) >= closest_d - 0.01);
        }
    }
    let p = mesh.compute_path(start, Some(AreaIdx(a as u32)), goal, &PathOptions::default(), shortest_path_cost).unwrap();
    assert!(!p.complete);
    assert_eq!(p.end_area, r.closest);
    let opts = PathOptions { include_goal_if_fails: false, ..Default::default() };
    let p2 = mesh.compute_path(start, Some(AreaIdx(a as u32)), goal, &opts, shortest_path_cost).unwrap();
    assert_eq!(p2.segments.len() + 1, p.segments.len());
}

#[test]
fn cost_callback_can_forbid_areas() {
    let Some((_, mut mesh)) = load("gm_construct") else { return };
    let opts = PathOptions::default();
    let mut rng = Rng(42);
    let n = mesh.area_count();
    let mut checked = 0;
    while checked < 20 {
        let a = AreaIdx(rng.below(n) as u32);
        let b = AreaIdx(rng.below(n) as u32);
        let r = mesh.build_path(a, Some(b), None, 0.0, shortest_path_cost);
        if !r.found {
            continue;
        }
        let p = mesh.compute_path(mesh.area(a).center(), Some(a), mesh.area(b).center(), &opts, shortest_path_cost).unwrap();
        if p.areas.len() < 5 || !p.complete || p.goal_area != Some(b) {
            continue;
        }
        let banned = p.areas[p.areas.len() / 2];
        mesh.build_path(a, Some(b), None, 0.0, shortest_path_cost);
        let base_cost = mesh.cost_so_far(b);
        let ban = |m: &NavMesh, from: Option<AreaIdx>, to: AreaIdx, l: Option<LadderIdx>, len: f32| {
            if to == banned {
                -1.0
            } else {
                shortest_path_cost(m, from, to, l, len)
            }
        };
        let r2 = mesh.build_path(a, Some(b), None, 0.0, ban);
        if r2.found {
            assert!(mesh.cost_so_far(b) >= base_cost - 0.01);
        }
        let p2 = mesh.compute_path(mesh.area(a).center(), Some(a), mesh.area(b).center(), &opts, ban).unwrap();
        assert!(!p2.areas.contains(&banned));
        assert!(!p2.segments.iter().any(|s| s.area == banned));
        checked += 1;
    }
    let r = mesh.build_path(AreaIdx(0), Some(AreaIdx(5)), None, 0.0, |_, _, _, _, _| -1.0);
    assert!(!r.found);
}

#[test]
fn ladder_path_construct() {
    let Some((_, mut mesh)) = load("gm_construct") else { return };
    assert_eq!(mesh.ladder_count(), 1);
    let l = LadderIdx(0);
    let ld = mesh.ladder(l).clone();
    let bottom = ld.bottom_area.unwrap();
    let top = ld.top_forward.unwrap();
    assert!(mesh.area(bottom).ladders(LadderDir::Up).contains(&l));
    let r = mesh.build_path(bottom, Some(top), None, 0.0, |m, from, to, lad, len| {
        if from == Some(bottom) && lad.is_none() {
            -1.0
        } else {
            shortest_path_cost(m, from, to, lad, len)
        }
    });
    assert!(r.found);
    assert_eq!(mesh.parent(top), Some(bottom));
    assert_eq!(mesh.parent_how(top), Traverse::GoLadderUp);
    let start = mesh.area(bottom).center();
    let goal = mesh.area(top).center();
    let p = mesh
        .compute_path(start, Some(bottom), goal, &PathOptions::default(), |m, from, to, lad, len| {
            if from == Some(bottom) && lad.is_none() {
                -1.0
            } else {
                shortest_path_cost(m, from, to, lad, len)
            }
        })
        .unwrap();
    let seg = p.segments.iter().find(|s| s.kind == SegmentType::LadderUp).expect("ladder segment");
    assert_eq!(seg.ladder, Some(l));
    assert!((seg.pos.z - ld.bottom.z).abs() < 0.01);
    let pos = ld.pos_at_height((ld.top.z + ld.bottom.z) / 2.0);
    assert!((pos.z - (ld.top.z + ld.bottom.z) / 2.0).abs() < 0.01);
}

#[test]
fn lua_style_search_matches_build_path() {
    let Some((_, mut mesh)) = load("gm_flatgrass") else { return };
    let comp = components(&mesh);
    let mut rng = Rng(7);
    let n = mesh.area_count();
    for _ in 0..30 {
        let a = AreaIdx(rng.below(n) as u32);
        let b = AreaIdx(rng.below(n) as u32);
        if comp[a.index()] != comp[b.index()] || a == b {
            continue;
        }
        let r = mesh.build_path(a, Some(b), None, 0.0, shortest_path_cost);
        assert!(r.found);
        let native = mesh.cost_so_far(b);
        let goal_c = mesh.area(b).center();
        mesh.clear_search_lists();
        mesh.add_to_open_list(a);
        mesh.set_cost_so_far(a, 0.0);
        mesh.set_total_cost(a, mesh.area(a).center().distance(goal_c));
        let mut found = None;
        while !mesh.is_open_list_empty() {
            let cur = mesh.pop_open_list().unwrap();
            if cur == b {
                found = Some(mesh.cost_so_far(cur));
                break;
            }
            mesh.add_to_closed_list(cur);
            let neigh: Vec<AreaIdx> = mesh.area(cur).adjacent_areas().collect();
            for nb in neigh {
                let new_cost = mesh.cost_so_far(cur) + mesh.area(cur).center().distance(mesh.area(nb).center());
                if (mesh.is_open(nb) || mesh.is_closed(nb)) && mesh.cost_so_far(nb) <= new_cost {
                    continue;
                }
                mesh.set_cost_so_far(nb, new_cost);
                mesh.set_total_cost(nb, new_cost + mesh.area(nb).center().distance(goal_c));
                if mesh.is_closed(nb) {
                    mesh.remove_from_closed_list(nb);
                }
                if mesh.is_open(nb) {
                    mesh.update_on_open_list(nb);
                } else {
                    mesh.add_to_open_list(nb);
                }
                mesh.set_parent(nb, Some(cur), Traverse::NumTraverseTypes);
            }
        }
        let lua = found.expect("lua search found goal");
        assert!((lua - native).abs() <= native * 0.001 + 0.1, "lua {lua} native {native}");
    }
}

#[test]
fn collect_surrounding() {
    let Some((_, mut mesh)) = load("gm_flatgrass") else { return };
    let start = mesh.get_nav_area(Vec3::new(0.0, 0.0, -12280.0), 120.0).unwrap();
    let c = mesh.area(start).center();
    let near = mesh.find(c, 1000.0, 100.0, STEP_HEIGHT);
    assert!(!near.is_empty());
    assert_eq!(near[0], start);
    for a in &near {
        assert!(mesh.cost_so_far(*a) <= 1000.0);
    }
    let mut sorted = near.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), near.len());
}

#[test]
fn mutation_and_save() {
    let Some((data, mut mesh)) = load("gm_flatgrass") else { return };
    let count = mesh.area_count();
    let a = mesh.create_area(Vec3::new(20000.0, 20000.0, 0.0), Vec3::new(20100.0, 20100.0, 0.0));
    let b = mesh.create_area(Vec3::new(20200.0, 20000.0, 0.0), Vec3::new(20100.0, 20100.0, 0.0));
    let c = mesh.create_area(Vec3::new(20100.0, 20100.0, 0.0), Vec3::new(20200.0, 20200.0, 0.0));
    assert_eq!(mesh.area_count(), count + 3);
    assert!(mesh.area(a).id() > 0 && mesh.area(a).id() != mesh.area(b).id());
    assert_eq!(mesh.get_nav_area(Vec3::new(20050.0, 20050.0, 10.0), 120.0), Some(a));
    assert_eq!(mesh.get_nav_area(Vec3::new(20150.0, 20050.0, 10.0), 120.0), Some(b));
    assert!(mesh.connect_areas(a, b, None));
    assert!(!mesh.connect_areas(a, b, None));
    assert!(mesh.connect_areas(b, a, None));
    assert!(mesh.connect_areas(b, c, None));
    assert!(mesh.connect_areas(c, b, Some(NavDir::North)));
    assert!(mesh.area(a).is_connected_dir(b, NavDir::East));
    assert!(mesh.area(b).is_connected_dir(c, NavDir::South));
    assert_eq!(mesh.incoming_connections(a, None), vec![]);
    mesh.set_attributes(c, NAV_MESH_CROUCH | NAV_MESH_JUMP);
    mesh.add_attributes(c, NAV_MESH_AVOID);
    mesh.remove_attributes(c, NAV_MESH_JUMP);
    assert_eq!(mesh.area(c).attributes, NAV_MESH_CROUCH | NAV_MESH_AVOID);
    assert!(mesh.set_place(a, Some("TestPlace")));
    assert!(mesh.set_place(b, Some("testplace")));
    assert_eq!(mesh.area(a).place, mesh.area(b).place);
    assert_eq!(mesh.area_place_name(a), Some("TestPlace"));
    let spot = mesh.add_hiding_spot(a, Vec3::new(20010.0, 20010.0, 0.0), HIDING_SPOT_IN_COVER);
    assert!(spot > 0);
    let p = mesh
        .compute_path(Vec3::new(20010.0, 20010.0, 0.0), None, Vec3::new(20190.0, 20190.0, 0.0), &PathOptions::default(), shortest_path_cost)
        .unwrap();
    assert!(p.complete);
    assert_eq!(p.areas, vec![a, b, c]);
    assert_eq!(p.segments[1].how, Traverse::GoEast);
    assert_eq!(p.segments[2].how, Traverse::GoSouth);
    mesh.set_corner(c, Some(Corner::SouthEast), Vec3::new(20300.0, 20300.0, 50.0));
    assert!((mesh.area(c).se_corner().z - 50.0).abs() < 1e-4);
    assert!(mesh.get_nav_area(Vec3::new(20290.0, 20290.0, 60.0), 120.0) == Some(c));
    let lb = mesh.area(b).connections(NavDir::South)[0].length;
    assert!((lb - mesh.area(b).center().distance(mesh.area(c).center())).abs() < 1e-3);
    let ld = mesh.create_ladder(Vec3::new(20000.0, 20150.0, 100.0), Vec3::new(20000.0, 20150.0, 0.0), 20.0, NavDir::West);
    assert!(mesh.connect_area_to_ladder(a, ld));
    assert!(mesh.ladder_connect_to(ld, a));
    assert_eq!(mesh.ladder(ld).bottom_area, Some(a));
    let bytes = mesh.to_bytes().unwrap();
    let back = NavMesh::from_bytes(&bytes).unwrap();
    let mut cmp = mesh.clone();
    for i in cmp.area_indices().collect::<Vec<_>>() {
        cmp.area_mut(i).blocked = false;
    }
    assert!(back == cmp);
    assert_eq!(back.area_place_name(back.area_by_id(mesh.area(a).id()).unwrap()), Some("TestPlace"));
    assert!(mesh.remove_area(b));
    assert_eq!(mesh.area_count(), count + 2);
    let a2 = mesh.area_by_id(back.area(a).id()).unwrap();
    let c2 = mesh.area_by_id(back.area(c).id()).unwrap();
    assert_eq!(mesh.area(a2).total_adjacent_count(), 0);
    assert_eq!(mesh.area(c2).total_adjacent_count(), 0);
    assert!(mesh.get_nav_area(Vec3::new(20150.0, 20050.0, 10.0), 120.0).is_none());
    assert_eq!(mesh.ladder(ld).bottom_area, Some(a2));
    assert!(mesh.remove_ladder(ld));
    assert!(mesh.area(a2).ladders(LadderDir::Up).is_empty());
    assert!(mesh.remove_area(c2));
    assert!(mesh.remove_area(a2));
    mesh.places.clear();
    assert_eq!(mesh.to_bytes().unwrap(), data);
}

#[test]
fn empty_mesh_create() {
    let mut mesh = NavMesh::new();
    assert!(mesh.get_nav_area(Vec3::ZERO, 120.0).is_none());
    assert!(mesh.get_nearest_nav_area(Vec3::ZERO, false, 1000.0, false, true, None).is_none());
    let a = mesh.create_area(Vec3::new(-50.0, -50.0, 0.0), Vec3::new(50.0, 50.0, 0.0));
    assert_eq!(mesh.area(a).id(), 1);
    assert_eq!(mesh.get_nav_area(Vec3::new(0.0, 0.0, 1.0), 120.0), Some(a));
    let b = mesh.create_area(Vec3::new(5000.0, 5000.0, 0.0), Vec3::new(5100.0, 5100.0, 10.0));
    assert_eq!(mesh.get_nav_area(Vec3::new(5050.0, 5050.0, 20.0), 120.0), Some(b));
    assert_eq!(mesh.get_nav_area(Vec3::new(0.0, 0.0, 1.0), 120.0), Some(a));
    let bytes = mesh.to_bytes().unwrap();
    let back = NavMesh::from_bytes(&bytes).unwrap();
    assert!(back == mesh);
    let p = mesh.compute_path(Vec3::new(0.0, 0.0, 0.0), None, Vec3::new(10.0, 10.0, 0.0), &PathOptions::default(), shortest_path_cost).unwrap();
    assert_eq!(p.segments.len(), 2);
    assert!(p.complete);
}

#[test]
fn drop_down_segment() {
    let mut mesh = NavMesh::new();
    let hi = mesh.create_area(Vec3::new(0.0, 0.0, 100.0), Vec3::new(100.0, 100.0, 100.0));
    let lo = mesh.create_area(Vec3::new(100.0, 0.0, 0.0), Vec3::new(300.0, 100.0, 0.0));
    assert!(mesh.connect_areas(hi, lo, None));
    let p = mesh
        .compute_path(Vec3::new(50.0, 50.0, 100.0), Some(hi), Vec3::new(250.0, 50.0, 0.0), &PathOptions::default(), shortest_path_cost)
        .unwrap();
    assert!(p.complete);
    let i = p.segments.iter().position(|s| s.kind == SegmentType::DropDown).expect("drop segment");
    assert!(p.segments[i].pos.x > 100.0 && (p.segments[i].pos.z - 100.0).abs() < 0.01);
    assert!((p.segments[i + 1].pos.z).abs() < 0.01);
    assert!((mesh.compute_adjacent_connection_height_change(hi, lo) + 100.0).abs() < 0.01);
}

#[test]
fn gap_and_climb_segments() {
    let mut mesh = NavMesh::new();
    let a = mesh.create_area(Vec3::new(0.0, 0.0, 0.0), Vec3::new(100.0, 100.0, 0.0));
    let b = mesh.create_area(Vec3::new(200.0, 0.0, 0.0), Vec3::new(300.0, 100.0, 0.0));
    let c = mesh.create_area(Vec3::new(300.0, 0.0, 40.0), Vec3::new(400.0, 100.0, 40.0));
    mesh.connect_areas(a, b, None);
    mesh.connect_areas(b, c, None);
    let p = mesh
        .compute_path(Vec3::new(50.0, 50.0, 0.0), Some(a), Vec3::new(350.0, 50.0, 40.0), &PathOptions::default(), shortest_path_cost)
        .unwrap();
    assert!(p.complete);
    let kinds: Vec<SegmentType> = p.segments.iter().map(|s| s.kind).collect();
    assert!(kinds.contains(&SegmentType::JumpOverGap), "{kinds:?}");
    assert!(kinds.contains(&SegmentType::ClimbUp), "{kinds:?}");
}
