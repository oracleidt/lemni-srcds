use std::path::PathBuf;
use std::sync::OnceLock;

use physics::{BspCollision, CollisionShape, ConstraintParams, PhyFile, PhysWorld};

const DT: f32 = 1.0 / 66.0;

fn game_dir() -> PathBuf {
    PathBuf::from(std::env::var("GMOD_DIR").unwrap_or_else(|_| "garrysmod".into()))
}

fn fs() -> Option<&'static vfs::Vfs> {
    static FS: OnceLock<Option<vfs::Vfs>> = OnceLock::new();
    FS.get_or_init(|| {
        let base = game_dir();
        if !base.is_dir() {
            return None;
        }
        let fs = vfs::Vfs::new();
        vfs::GameLayout { base }.mount_standard(&fs);
        Some(fs)
    })
    .as_ref()
}

fn flatgrass() -> Option<&'static BspCollision> {
    static COL: OnceLock<Option<BspCollision>> = OnceLock::new();
    COL.get_or_init(|| {
        let b = bsp::Bsp::open(game_dir().join("maps/gm_flatgrass.bsp")).ok()?;
        BspCollision::build(&b).ok()
    })
    .as_ref()
}

fn phy(model: &str) -> Option<(PhyFile, Vec<u8>)> {
    let fs = fs()?;
    let data = fs.read(&model.replace(".mdl", ".phy"), vfs::PathId::Game)?;
    let mdl = fs.read(model, vfs::PathId::Game)?;
    Some((PhyFile::parse(&data).expect("phy parse"), mdl))
}

fn hull(mdl: &[u8]) -> ([f32; 3], [f32; 3]) {
    let f = |o: usize| f32::from_le_bytes(mdl[o..o + 4].try_into().unwrap());
    ([f(104), f(108), f(112)], [f(116), f(120), f(124)])
}

fn assert_within_hull(p: &PhyFile, mdl: &[u8], tol: f32) {
    let (hmin, hmax) = hull(mdl);
    let mut mn = [f32::MAX; 3];
    let mut mx = [f32::MIN; 3];
    for s in &p.solids {
        let (a, b) = s.bounds().expect("solid has points");
        for k in 0..3 {
            mn[k] = mn[k].min(a[k]);
            mx[k] = mx[k].max(b[k]);
        }
    }
    for k in 0..3 {
        assert!((mn[k] - hmin[k]).abs() < tol, "axis {k} min {} vs hull {}", mn[k], hmin[k]);
        assert!((mx[k] - hmax[k]).abs() < tol, "axis {k} max {} vs hull {}", mx[k], hmax[k]);
    }
}

#[test]
fn parse_oildrum() {
    let Some((p, mdl)) = phy("models/props_c17/oildrum001.mdl") else { return };
    assert_eq!(p.solids.len(), 1);
    assert_eq!(p.solids[0].convexes.len(), 1);
    assert!(p.solids[0].convexes[0].len() >= 16);
    assert_eq!(p.params.len(), 1);
    assert!((p.params[0].mass - 30.0).abs() < 0.01);
    assert_eq!(p.params[0].surfaceprop, "metal_barrel");
    assert_within_hull(&p, &mdl, 1.5);
    let (mn, mx) = p.solids[0].bounds().unwrap();
    assert!(mn[2].abs() < 0.5 && (mx[2] - 45.0).abs() < 0.5);
}

#[test]
fn parse_crate() {
    let Some((p, mdl)) = phy("models/props_junk/wood_crate001a.mdl") else { return };
    assert_eq!(p.solids.len(), 1);
    assert_eq!(p.solids[0].convexes[0].len(), 8);
    assert!(p.params[0].mass > 0.0);
    assert!(p.params[0].surfaceprop.to_ascii_lowercase().contains("wood"));
    assert_within_hull(&p, &mdl, 1.0);
}

#[test]
fn parse_asymmetric_axes() {
    let Some((p, mdl)) = phy("models/props_c17/lamppost03a_off.mdl") else { return };
    assert!(p.solids[0].convexes.len() > 1);
    assert_within_hull(&p, &mdl, 1.5);
}

#[test]
fn parse_ragdoll() {
    let Some((p, _)) = phy("models/player/kleiner.mdl") else { return };
    assert_eq!(p.solids.len(), 15);
    assert_eq!(p.params.len(), 15);
    assert!(p.solids.iter().all(|s| !s.convexes.is_empty()));
    assert_eq!(p.params[0].name, "ValveBiped.Bip01_Pelvis");
    assert!(p.params.iter().all(|s| s.mass > 0.0 && s.surfaceprop == "flesh"));
    assert!((p.params[0].damping - 0.01).abs() < 1e-4);
    assert!((p.params[0].rotdamping - 1.5).abs() < 1e-4);
    assert!((p.params[0].inertia - 10.0).abs() < 1e-4);
    assert_eq!(p.ragdoll_constraints.len(), 14);
    let c = &p.ragdoll_constraints[0];
    assert_eq!((c.parent, c.child), (0, 1));
    assert!(c.min[0] < 0.0 && c.max[0] > 0.0);
    assert!(!p.edit_params.is_empty());
}

#[test]
fn flatgrass_brushes() {
    let Some(col) = flatgrass() else { return };
    assert!(!col.models.is_empty());
    assert!(col.models[0].hulls.len() > 10);
    let mut w = PhysWorld::new();
    w.load_bsp_collision(col.clone());
    let hit = w.raycast([0.0, 0.0, -12000.0], [0.0, 0.0, -13000.0], &[]).expect("floor hit");
    assert!(hit.is_world);
    assert!((hit.pos[2] - -12288.0).abs() < 1.0, "floor at {}", hit.pos[2]);
    assert!(hit.normal[2] > 0.99);
}

fn settle(w: &mut PhysWorld, steps: usize) {
    for _ in 0..steps {
        w.step(DT);
    }
}

#[test]
fn drop_props_on_flatgrass() {
    let Some(col) = flatgrass() else { return };
    let mut w = PhysWorld::new();
    w.load_bsp_collision(col.clone());
    let floor = -12288.0;
    let mut bodies = Vec::new();
    if let Some((p, _)) = phy("models/props_c17/oildrum001.mdl") {
        let s = CollisionShape::from_phy_solid(&p.solids[0]);
        bodies.push((w.add_body(&s, p.params[0].mass, [0.0, 0.0, floor + 100.0], [0.0, 30.0, 0.0], 1).unwrap(), 0.0f32));
    }
    if let Some((p, _)) = phy("models/props_junk/wood_crate001a.mdl") {
        let s = CollisionShape::from_phy_solid(&p.solids[0]);
        let mn = p.solids[0].bounds().unwrap().0;
        bodies.push((w.add_body(&s, p.params[0].mass, [200.0, 0.0, floor + 80.0], [0.0, 0.0, 0.0], 2).unwrap(), mn[2]));
    }
    let boxshape = CollisionShape::cuboid([-10.0, -10.0, -10.0], [10.0, 10.0, 10.0]);
    bodies.push((w.add_body(&boxshape, 20.0, [-200.0, 0.0, floor + 300.0], [0.0, 0.0, 0.0], 3).unwrap(), -10.0));
    let mut contacts = 0;
    for _ in 0..66 * 6 {
        w.step(DT);
        contacts += w.contacts_started().iter().filter(|c| c.a == w.world_body() || c.b == w.world_body()).count();
    }
    assert!(contacts >= bodies.len(), "expected impacts with world, got {contacts}");
    for (id, min_z) in &bodies {
        let (lo, hi) = w.get_aabb(*id).unwrap();
        let v = w.get_velocity(*id).unwrap();
        let speed = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        assert!((lo[2] - floor).abs() < 2.0, "body {} aabb bottom {} not on floor", w.user_data(*id).unwrap(), lo[2]);
        assert!(hi[2] > floor + 10.0);
        assert!(speed < 1.0, "body {} still moving at {v:?} pos {:?} ang {:?}", w.user_data(*id).unwrap(), w.get_pos(*id), w.get_ang(*id));
        if *min_z != 0.0 {
            let pos = w.get_pos(*id).unwrap();
            assert!((pos[2] + min_z - floor).abs() < 2.0, "origin z {} min {}", pos[2], min_z);
        }
    }
    if let Some((id, _)) = bodies.iter().find(|(id, _)| w.user_data(*id) == Some(1)) {
        let (_, ang) = w.get_pos_ang(*id).unwrap();
        let (_, _, axis) = physics::vehicle::angle_basis(ang);
        let tilt = axis[2].abs().min(1.0).acos().to_degrees();
        assert!(tilt < 5.0 || (tilt - 90.0).abs() < 5.0, "drum axis tilt {tilt} at angles {ang:?}");
    }
}

#[test]
fn source_weld_uses_mass_normalized_impulses() {
    let shape = CollisionShape::cuboid([-5.0; 3], [5.0; 3]);
    for dt in [0.015, 1.0 / 33.0] {
        let mut world = PhysWorld::new();
        let anchor = world.add_static(&shape, [0.0, 0.0, 100.0], [0.0; 3], 0).unwrap();
        let mut cases = Vec::new();
        for (index, (limit, gravity, supported)) in [(88.0, true, false), (89.0, true, true), (98.0, false, false), (99.0, false, true)].into_iter().enumerate() {
            let body = world.add_body(&shape, 20.0, [index as f32 * 25.0, 0.0, 60.0], [0.0; 3], 0).unwrap();
            world.enable_gravity(body, gravity);
            let weld = world.add_source_weld(anchor, body, ConstraintParams { force_limit: limit, nocollide: true, ..Default::default() }).unwrap();
            if !gravity {
                world.apply_force_center(body, [0.0, 0.0, -200.0]);
            }
            cases.push((weld, supported));
        }
        world.step(dt);
        for (weld, supported) in cases {
            assert_eq!(world.constraint_info(weld).is_some(), supported, "weld {weld:?}, dt {dt}");
        }
    }
}

#[test]
fn unlimited_source_weld_preserves_fall_acceleration_after_mass_change() {
    let mut world = PhysWorld::new();
    world.set_gravity([0.0, 0.0, -600.0]);
    let shape = CollisionShape::cuboid([-5.0; 3], [5.0; 3]);
    let parent = world.add_body(&shape, 10_000.0, [0.0; 3], [0.0; 3], 1).unwrap();
    let child = world.add_body(&shape, 1.0, [0.0; 3], [0.0; 3], 2).unwrap();
    world.set_drag_enabled(parent, false);
    world.set_drag_enabled(child, false);
    world.enable_gravity(child, false);
    world.add_source_weld(parent, child, ConstraintParams { nocollide: true, ..Default::default() }).unwrap();
    world.set_mass(parent, 2_000.0);

    let steps = 40;
    settle(&mut world, steps);
    let expected = -600.0 * DT * steps as f32 * 2_000.0 / 2_001.0;
    for body in [parent, child] {
        let velocity = world.get_velocity(body).unwrap()[2];
        assert!((velocity - expected).abs() < 1.0, "fall velocity {velocity} expected {expected}");
    }
}

#[test]
fn embedded_convex_recovers_gradually_along_the_world_surface() {
    let Some(collision) = flatgrass() else { return };
    let mut world = PhysWorld::new();
    world.load_bsp_collision(collision.clone());
    let floor = world.raycast([0.0, 0.0, -12000.0], [0.0, 0.0, -13000.0], &[]).unwrap().pos[2];
    let shape = CollisionShape::cuboid([-12.0; 3], [12.0; 3]);
    let start = [0.0, 0.0, floor + 10.0];
    let prop = world.add_body(&shape, 50.0, start, [0.0; 3], 1).unwrap();
    world.enable_gravity(prop, false);
    world.set_drag_enabled(prop, false);

    world.step(0.015);
    assert!(world.is_terrain_penetrating(prop));
    assert!((world.get_pos(prop).unwrap()[2] - start[2]).abs() < 0.01);
    assert!(world.get_velocity(prop).unwrap()[2].abs() < 0.01);

    world.step(0.015);
    assert!((world.get_velocity(prop).unwrap()[2] - 36.0).abs() < 0.01);
    world.step(0.015);
    assert!((world.get_velocity(prop).unwrap()[2] - 72.0).abs() < 0.01);
    assert!(world.is_terrain_penetrating(prop));

    for _ in 0..80 {
        world.step(0.015);
    }
    assert!(!world.is_terrain_penetrating(prop));
}

#[test]
fn soft_ccd_keeps_contacts_inside_the_prediction_margin() {
    let mut world = PhysWorld::new();
    world.set_gravity([0.0; 3]);
    let floor_z = -12800.0;
    let floor_shape = CollisionShape::cuboid([-100.0, -100.0, -10.0], [100.0, 100.0, 0.0]);
    let floor = world.add_static(&floor_shape, [0.0, 0.0, floor_z], [0.0; 3], 1).unwrap();
    let wheel_shape = CollisionShape::sphere(18.0);
    let nearby = world.add_body(&wheel_shape, 50.0, [-40.0, 0.0, floor_z + 18.35], [0.0; 3], 2).unwrap();
    let distant = world.add_body(&wheel_shape, 50.0, [40.0, 0.0, floor_z + 19.5], [0.0; 3], 3).unwrap();
    for wheel in [nearby, distant] {
        world.set_contact_skin(wheel, 0.0);
        world.set_soft_ccd(wheel, 20.0);
        world.set_velocity(wheel, [0.0, 0.0, 1.0]);
    }

    world.step(DT);

    assert!(world.body_contacts(nearby).iter().any(|contact| contact.other == floor));
    assert!(world.body_contacts(distant).is_empty());
}

#[test]
fn grounded_overlap_recoil_keeps_components_independent() {
    let mut world = PhysWorld::new();
    world.set_gravity([0.0; 3]);
    let player = world.add_player_shadow(1, [0.0; 3], [-16.0, -16.0, 0.0], [16.0, 16.0, 72.0], 85.0).unwrap();
    let shape = CollisionShape::cuboid([-14.0; 3], [14.0; 3]);
    let prop = world.add_body(&shape, 30.0, [27.0, 0.0, 18.0], [0.0; 3], 2).unwrap();
    world.set_drag_enabled(prop, false);

    world.set_velocity(player, [0.0, 0.0, -40.0]);
    world.player_update(player, [0.0, 0.0, -1.0], [0.0; 3], DT, None, true, true);
    world.step(DT);

    let player_vel = world.get_velocity(player).unwrap();
    let prop_vel = world.get_velocity(prop).unwrap();
    assert!((-13.0..-8.0).contains(&player_vel[0]), "player recoil {player_vel:?}");
    assert!(player_vel[2] > 4.0, "player recoil {player_vel:?}");
    assert!(prop_vel[0] > 25.0, "prop velocity {prop_vel:?}");
}

#[test]
fn grounded_overlap_leaves_sphere_to_the_contact_solver() {
    let mut world = PhysWorld::new();
    world.set_gravity([0.0; 3]);
    let player = world.add_player_shadow(1, [0.0; 3], [-16.0, -16.0, 0.0], [16.0, 16.0, 72.0], 85.0).unwrap();
    let shape = CollisionShape::sphere(14.0);
    let prop = world.add_body(&shape, 30.0, [27.0, 0.0, 18.0], [0.0; 3], 2).unwrap();
    world.player_update(player, [0.0; 3], [0.0; 3], DT, None, true, true);
    world.step(DT);

    let prop_vel = world.get_velocity(prop).unwrap();
    assert!(prop_vel[0].abs() < 5.0, "sphere velocity {prop_vel:?}");
}

#[test]
fn grounded_overlap_applies_once_to_a_multicollider_brush() {
    let mut world = PhysWorld::new();
    world.set_gravity([0.0; 3]);
    let hulls = vec![
        physics::BrushHull::Box { mins: [-14.0, -14.0, -14.0], maxs: [14.0, -1.0, 14.0] },
        physics::BrushHull::Box { mins: [-14.0, 1.0, -14.0], maxs: [14.0, 14.0, 14.0] },
    ];
    let model = physics::BrushModel { hulls, ..Default::default() };
    world.load_bsp_collision(BspCollision { models: vec![physics::BrushModel::default(), model], ..Default::default() });
    let player = world.add_player_shadow(1, [0.0; 3], [-16.0, -16.0, 0.0], [16.0, 16.0, 72.0], 85.0).unwrap();
    let prop = world.add_brush_model(1, [27.0, 0.0, 18.0], [0.0; 3], physics::MotionType::Dynamic, 2).unwrap();
    world.set_mass(prop, 30.0);
    world.set_drag_enabled(prop, false);

    world.player_update(player, [0.0; 3], [0.0; 3], DT, None, true, true);
    world.step(DT);

    let prop_vel = world.get_velocity(prop).unwrap();
    let player_vel = world.get_velocity(player).unwrap();
    let prop_pos = world.get_pos(prop).unwrap();
    assert!((25.0..37.0).contains(&prop_vel[0]), "prop velocity {prop_vel:?}");
    assert!((-13.0..-8.0).contains(&player_vel[0]), "player recoil {player_vel:?}");
    assert!(prop_pos[2] < 17.9, "prop position {prop_pos:?}");
}

#[test]
fn weld_holds_and_breaks() {
    let mut w = PhysWorld::new();
    w.set_gravity([0.0, 0.0, -600.0]);
    let s = CollisionShape::cuboid([-5.0, -5.0, -5.0], [5.0, 5.0, 5.0]);
    let anchor = w.add_static(&s, [0.0, 0.0, 125.0], [0.0, 0.0, 0.0], 1).unwrap();
    let a = w.add_body(&s, 10.0, [0.0, 0.0, 90.0], [0.0, 0.0, 0.0], 2).unwrap();
    let b = w.add_body(&s, 10.0, [15.0, 0.0, 90.0], [0.0, 45.0, 0.0], 3).unwrap();
    let wa = w.add_weld(anchor, a, ConstraintParams { nocollide: true, ..Default::default() }).unwrap();
    let wb = w.add_weld(a, b, ConstraintParams { nocollide: true, force_limit: 1.0e7, ..Default::default() }).unwrap();
    w.set_additional_iterations(b, 10);
    let rel0 = w.get_ang(b).unwrap();
    settle(&mut w, 132);
    let pa = w.get_pos(a).unwrap();
    let pb = w.get_pos(b).unwrap();
    assert!((pa[2] - 90.0).abs() < 1.0, "a sagged to {}", pa[2]);
    assert!((pb[0] - 15.0).abs() < 1.0 && (pb[2] - 90.0).abs() < 1.5, "b moved to {pb:?}");
    let ang = w.get_ang(b).unwrap();
    assert!((ang[1] - rel0[1]).abs() < 2.0);
    let info = w.constraint_info(wa).unwrap();
    let expected = 20.0 * 600.0;
    assert!((info.last_force - expected).abs() < expected * 0.05, "weld force {} expected ~{}", info.last_force, expected);
    w.set_constraint_limits(wb, 8000.0, 0.0);
    settle(&mut w, 10);
    assert!(w.constraint_info(wb).is_some());
    w.apply_force_center(b, [0.0, 0.0, -600.0]);
    let mut broke = false;
    for _ in 0..10 {
        w.step(DT);
        if w.broken_constraints().iter().any(|c| c.id == wb) {
            broke = true;
            break;
        }
    }
    assert!(broke, "weld b did not break");
    assert!(w.constraint_info(wb).is_none());
    settle(&mut w, 66);
    assert!(w.get_pos(b).unwrap()[2] < 0.0, "released body {:?} velocity {:?} asleep {}", w.get_pos(b), w.get_velocity(b), w.is_asleep(b));
    assert!((w.get_pos(a).unwrap()[2] - 90.0).abs() < 1.0);
    assert!(w.remove_constraint(wa));
    settle(&mut w, 30);
    assert!(w.get_pos(a).unwrap()[2] < 80.0);
}

#[test]
fn joints_behave() {
    let mut w = PhysWorld::new();
    let s = CollisionShape::cuboid([-2.0, -2.0, -2.0], [2.0, 2.0, 2.0]);
    let world = w.world_body();
    let rope_body = w.add_body(&s, 5.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1).unwrap();
    w.add_rope(world, rope_body, [0.0, 0.0, 100.0], [0.0, 0.0, 0.0], 50.0, false, ConstraintParams::default()).unwrap();
    let ball = w.add_body(&s, 5.0, [300.0, 0.0, 100.0], [0.0, 0.0, 0.0], 2).unwrap();
    w.add_ballsocket_world(world, ball, [300.0, 0.0, 130.0], ConstraintParams::default()).unwrap();
    w.set_velocity(ball, [100.0, 0.0, 0.0]);
    let hinge = w.add_body(&s, 5.0, [600.0, 0.0, 100.0], [0.0, 0.0, 0.0], 3).unwrap();
    w.add_hinge(world, hinge, [600.0, 0.0, 100.0], [0.0, 0.0, 1.0], ConstraintParams::default()).unwrap();
    w.set_angular_velocity(hinge, [100.0, 100.0, 90.0]);
    let slider = w.add_body(&s, 5.0, [900.0, 0.0, 100.0], [0.0, 0.0, 0.0], 4).unwrap();
    w.add_slider(world, slider, [900.0, 0.0, 200.0], [900.0, 0.0, 100.0], ConstraintParams::default()).unwrap();
    w.set_velocity(slider, [50.0, 50.0, 0.0]);
    w.enable_gravity(hinge, false);
    settle(&mut w, 66 * 2);
    let p = w.get_pos(rope_body).unwrap();
    let d = ((p[0]).powi(2) + (p[1]).powi(2) + (p[2] - 100.0).powi(2)).sqrt();
    assert!(d < 52.0, "rope length exceeded: {d}");
    let pb = w.get_pos(ball).unwrap();
    let db = ((pb[0] - 300.0).powi(2) + pb[1].powi(2) + (pb[2] - 130.0).powi(2)).sqrt();
    assert!((db - 30.0).abs() < 1.5, "ballsocket radius {db}");
    let ph = w.get_pos(hinge).unwrap();
    assert!((ph[0] - 600.0).abs() < 0.5 && ph[1].abs() < 0.5 && (ph[2] - 100.0).abs() < 0.5);
    let wv = w.get_angular_velocity(hinge).unwrap();
    assert!(wv[0].abs() < 1.0 && wv[1].abs() < 1.0 && wv[2].abs() > 10.0, "hinge angvel {wv:?}");
    let ps = w.get_pos(slider).unwrap();
    assert!((ps[0] - 900.0).abs() < 0.5 && ps[1].abs() < 0.5 && ps[2] < 0.0, "slider {ps:?}");
}

#[test]
fn rigid_rope_keeps_length() {
    let mut w = PhysWorld::new();
    let s = CollisionShape::sphere(3.0);
    let world = w.world_body();
    let b = w.add_body(&s, 5.0, [0.0, 0.0, 80.0], [0.0, 0.0, 0.0], 1).unwrap();
    w.add_rope(world, b, [0.0, 0.0, 100.0], [0.0, 0.0, 0.0], 50.0, true, ConstraintParams::default()).unwrap();
    w.enable_gravity(b, false);
    settle(&mut w, 66);
    let p = w.get_pos(b).unwrap();
    let d = (p[0].powi(2) + p[1].powi(2) + (p[2] - 100.0).powi(2)).sqrt();
    assert!((d - 50.0).abs() < 1.0, "rigid rope length {d}");
}

#[test]
fn nocollide_and_freeze() {
    let mut w = PhysWorld::new();
    let s = CollisionShape::cuboid([-10.0, -10.0, -10.0], [10.0, 10.0, 10.0]);
    let ground = w.add_static(&CollisionShape::cuboid([-500.0, -500.0, -10.0], [500.0, 500.0, 0.0]), [0.0; 3], [0.0; 3], 0).unwrap();
    let a = w.add_body(&s, 10.0, [0.0, 0.0, 10.0], [0.0; 3], 1).unwrap();
    let b = w.add_body(&s, 10.0, [0.0, 0.0, 60.0], [0.0; 3], 2).unwrap();
    let c = w.add_body(&s, 10.0, [100.0, 0.0, 10.0], [0.0; 3], 3).unwrap();
    let d = w.add_body(&s, 10.0, [100.0, 0.0, 60.0], [0.0; 3], 4).unwrap();
    w.add_nocollide(a, b);
    assert!(w.has_nocollide(b, a));
    settle(&mut w, 132);
    assert!((w.get_pos(b).unwrap()[2] - 10.0).abs() < 1.0, "nocollided box should fall through to ground: {:?}", w.get_pos(b));
    assert!((w.get_pos(d).unwrap()[2] - 30.0).abs() < 1.0, "stacked box at {:?}", w.get_pos(d));
    w.enable_motion(c, false);
    w.set_pos(c, [100.0, 0.0, 200.0]);
    settle(&mut w, 66);
    assert!((w.get_pos(c).unwrap()[2] - 200.0).abs() < 0.01, "frozen body moved");
    w.enable_motion(c, true);
    w.wake(c);
    settle(&mut w, 30);
    assert!(w.get_pos(c).unwrap()[2] < 190.0);
    let hit = w.raycast([0.0, 0.0, 100.0], [0.0, 0.0, -100.0], &[]).unwrap();
    assert!(hit.body == b || hit.body == a);
    let hit2 = w.raycast([0.0, 0.0, 100.0], [0.0, 0.0, -100.0], &[a, b]).unwrap();
    assert_eq!(hit2.body, ground);
    assert!((hit2.fraction - 0.5).abs() < 0.01);
    w.enable_collisions(a, false);
    settle(&mut w, 66);
    assert!(w.get_pos(a).unwrap()[2] < -10.0);
}

#[test]
fn angles_roundtrip() {
    let mut w = PhysWorld::new();
    let s = CollisionShape::cuboid([-1.0; 3], [1.0; 3]);
    let a = w.add_static(&s, [0.0; 3], [30.0, 45.0, 60.0], 0).unwrap();
    let ang = w.get_ang(a).unwrap();
    assert!((ang[0] - 30.0).abs() < 1e-3 && (ang[1] - 45.0).abs() < 1e-3 && (ang[2] - 60.0).abs() < 1e-3, "{ang:?}");
    let k = w.add_static(&CollisionShape::cuboid([0.0, -1.0, -1.0], [10.0, 1.0, 1.0]), [0.0; 3], [45.0, 90.0, 0.0], 0).unwrap();
    let (lo, hi) = w.get_aabb(k).unwrap();
    assert!(hi[1] > 6.0 && lo[2] < -6.0, "pitch down/yaw left mismatch {lo:?} {hi:?}");
}

#[test]
fn kinematic_pushes() {
    let mut w = PhysWorld::new();
    w.set_gravity([0.0, 0.0, 0.0]);
    let s = CollisionShape::cuboid([-10.0; 3], [10.0; 3]);
    let k = w.add_kinematic(&s, [0.0; 3], [0.0; 3], 1).unwrap();
    let d = w.add_body(&s, 10.0, [30.0, 0.0, 0.0], [0.0; 3], 2).unwrap();
    for i in 1..=66 {
        w.set_kinematic_target(k, [i as f32 * 2.0, 0.0, 0.0], [0.0; 3]);
        w.step(DT);
    }
    assert!((w.get_pos(k).unwrap()[0] - 132.0).abs() < 0.1);
    assert!(w.get_pos(d).unwrap()[0] > 140.0, "dynamic not pushed: {:?}", w.get_pos(d));
}

fn construct() -> Option<&'static (bsp::Bsp, BspCollision)> {
    static COL: OnceLock<Option<(bsp::Bsp, BspCollision)>> = OnceLock::new();
    COL.get_or_init(|| {
        let b = bsp::Bsp::open(game_dir().join("maps/gm_construct.bsp")).ok()?;
        let c = BspCollision::build(&b).ok()?;
        Some((b, c))
    })
    .as_ref()
}

#[test]
fn construct_displacements_are_sewn() {
    let Some((_, col)) = construct() else { return };
    assert!(col.displacements.len() > 50);
    let key = |v: &[f32; 3]| [(v[0] * 4.0).round() as i64, (v[1] * 4.0).round() as i64, (v[2] * 4.0).round() as i64];
    let mut owners: std::collections::HashMap<[i64; 3], Vec<usize>> = std::collections::HashMap::new();
    for (i, d) in col.displacements.iter().enumerate() {
        for v in &d.vertices {
            let e = owners.entry(key(v)).or_default();
            if !e.contains(&i) {
                e.push(i);
            }
        }
    }
    let shared = owners.values().filter(|o| o.len() > 1).count();
    let mut flat_xy: std::collections::HashMap<[i64; 2], Vec<i64>> = std::collections::HashMap::new();
    for d in &col.displacements {
        for v in &d.vertices {
            flat_xy.entry([(v[0] * 4.0).round() as i64, (v[1] * 4.0).round() as i64]).or_default().push((v[2] * 4.0).round() as i64);
        }
    }
    let torn = flat_xy.values().filter(|zs| zs.iter().any(|z| (z - zs[0]).abs() > 8)).count();
    assert!(shared > 200, "only {shared} shared displacement vertices");
    assert!(torn * 20 < shared, "{torn} torn seams vs {shared} shared");
}

#[test]
fn construct_brush_entities() {
    let Some((b, col)) = construct() else { return };
    let mut w = PhysWorld::new();
    w.load_bsp_collision(col.clone());
    let ents = b.entities();
    let models = b.models().unwrap();
    let mut placed = 0;
    let mut hits = 0;
    for e in &ents {
        let Some(m) = e.get("model").and_then(|m| m.strip_prefix('*')).and_then(|m| m.parse::<usize>().ok()) else { continue };
        if col.models.get(m).is_none_or(|bm| bm.hulls.is_empty()) {
            continue;
        }
        let origin = e.vector("origin").unwrap_or([0.0; 3]);
        let id = w.add_brush_model(m, origin, e.vector("angles").unwrap_or([0.0; 3]), physics::MotionType::Kinematic, m as u32).unwrap();
        let (lo, hi) = w.get_aabb(id).unwrap();
        let bm = &models[m];
        for k in 0..3 {
            assert!((lo[k] - (bm.mins[k] + origin[k])).abs() < 2.0, "model {m} axis {k}: aabb {lo:?}..{hi:?} vs dmodel {:?}..{:?} origin {origin:?}", bm.mins, bm.maxs);
        }
        let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, hi[2] + 50.0];
        placed += 1;
        let Some(hit) = w.raycast_filtered(c, [c[0], c[1], lo[2] - 1.0], &|b, _| b == id) else { continue };
        assert_eq!(hit.body, id);
        assert_eq!(hit.user_data, m as u32);
        assert!(hit.pos[2] <= hi[2] + 0.5 && hit.pos[2] >= lo[2] - 0.5, "model {m} {} hit z {} aabb {lo:?}..{hi:?}", e.classname(), hit.pos[2]);
        hits += 1;
    }
    assert!(placed > 0 && hits * 2 >= placed, "{hits} hits of {placed} brush models");
}

#[test]
fn physcollide_lump_matches_brushes() {
    let Some((b, col)) = construct() else { return };
    let models = physics::parse_physcollide_lump(b.lump(bsp::LUMP_PHYSCOLLIDE)).unwrap();
    assert!(!models.is_empty());
    let (idx, world) = &models[0];
    assert_eq!(*idx, 0);
    let convexes: usize = world.solids.iter().map(|s| s.convexes.len()).sum();
    assert!(convexes > 100, "physcollide world convexes {convexes}");
    let mut mn = [f32::MAX; 3];
    let mut mx = [f32::MIN; 3];
    for p in world.solids.iter().flat_map(|s| s.convexes.iter().flatten()) {
        for k in 0..3 {
            mn[k] = mn[k].min(p[k]);
            mx[k] = mx[k].max(p[k]);
        }
    }
    let mut bmn = [f32::MAX; 3];
    let mut bmx = [f32::MIN; 3];
    for f in &col.models[0].faces {
        for p in f {
            for k in 0..3 {
                bmn[k] = bmn[k].min(p[k]);
                bmx[k] = bmx[k].max(p[k]);
            }
        }
    }
    println!("physcollide {} solids {convexes} convexes {mn:?}..{mx:?}; brushes {bmn:?}..{bmx:?}", world.solids.len());
    for k in 0..3 {
        assert!((mn[k] - bmn[k]).abs() < 64.0 && (mx[k] - bmx[k]).abs() < 64.0, "axis {k}: physcollide {mn:?}..{mx:?} brushes {bmn:?}..{bmx:?}");
    }
}

#[test]
fn impact_speed_reported() {
    let mut w = PhysWorld::new();
    w.add_static(&CollisionShape::cuboid([-500.0, -500.0, -10.0], [500.0, 500.0, 0.0]), [0.0; 3], [0.0; 3], 7).unwrap();
    let b = w.add_body(&CollisionShape::cuboid([-10.0; 3], [10.0; 3]), 20.0, [0.0, 0.0, 310.0], [0.0; 3], 9).unwrap();
    let mut ev = None;
    for _ in 0..200 {
        w.step(DT);
        if let Some(e) = w.contacts_started().iter().find(|c| c.a == b || c.b == b) {
            ev = Some(*e);
            break;
        }
    }
    let e = ev.expect("impact event");
    let expected = (2.0f32 * 600.0 * 300.0).sqrt();
    assert!((e.speed - expected).abs() < expected * 0.1, "impact speed {} expected {}", e.speed, expected);
    assert!(e.user_a == 7 || e.user_b == 7);
    assert!(e.normal[2].abs() > 0.99);
    assert!(e.pos[2].abs() < 6.0, "contact z {}", e.pos[2]);
}

#[test]
fn model_traces_can_use_a_different_hull_from_the_sphere_body() {
    let mut w = PhysWorld::new();
    let sphere = CollisionShape::sphere(10.0);
    let body = w.add_body(&sphere, 30.0, [0.0; 3], [0.0; 3], 1).unwrap();
    let model = CollisionShape::cuboid([-20.0; 3], [20.0; 3]);
    let hull = w.body_hull_for_shape(body, &model).unwrap();
    let start = [-40.0, 0.0, 0.0];
    let end = [0.0; 3];
    let ray_hit = hull.sweep(start, end, [0.0; 3], [0.0; 3]).unwrap();
    assert!((ray_hit.0 - 0.5).abs() < 0.001);
    let position = [-20.95, 0.0, 0.0];
    let overlap = hull.sweep(position, position, [-1.0; 3], [1.0; 3]).unwrap();
    assert!(overlap.2);
    let sphere_hit = w.sweep_box_body(body, start, end, [0.0; 3], [0.0; 3]).unwrap();
    assert!((sphere_hit.0 - 0.75).abs() < 0.001);
}

#[test]
fn impact_preserves_the_pre_collision_velocity_of_a_sleeping_body() {
    let mut w = PhysWorld::new();
    w.set_gravity([0.0; 3]);
    let shape = CollisionShape::sphere(10.0);
    let target = w.add_body(&shape, 30.0, [0.0; 3], [0.0; 3], 1).unwrap();
    let mover = w.add_body(&shape, 85.0, [-44.0, 0.0, 0.0], [0.0; 3], 2).unwrap();
    for _ in 0..120 {
        w.step(DT);
    }
    assert!(w.is_asleep(target));
    w.set_velocity(mover, [200.0, 0.0, 0.0]);
    let contact = (0..60).find_map(|_| {
        w.step(DT);
        w.contacts_started().iter().find(|c| (c.a == target && c.b == mover) || (c.b == target && c.a == mover)).copied()
    }).expect("impact event for a previously sleeping target");
    let (before, after, incoming) = if contact.a == target {
        (contact.pre_vel_a, contact.post_vel_a, contact.pre_vel_b)
    } else {
        (contact.pre_vel_b, contact.post_vel_b, contact.pre_vel_a)
    };
    assert_eq!(before, [0.0; 3]);
    assert!(after[0] > 10.0, "target did not receive an impulse: {after:?}");
    assert!(incoming[0] > 190.0 && (contact.speed - incoming[0]).abs() < 0.1, "reported speed {}", contact.speed);
}

#[test]
fn mass_and_material() {
    let mut w = PhysWorld::new();
    let b = w.add_body(&CollisionShape::cuboid([-10.0; 3], [10.0; 3]), 20.0, [0.0; 3], [0.0; 3], 1).unwrap();
    let i0 = w.get_inertia(b).unwrap();
    w.set_mass(b, 40.0);
    assert_eq!(w.get_mass(b), Some(40.0));
    let i1 = w.get_inertia(b).unwrap();
    assert!((i1[0] / i0[0] - 2.0).abs() < 0.01, "inertia {i0:?} -> {i1:?}");
    let expected = 20.0 * (20.0f32 * 20.0 + 20.0 * 20.0) / 12.0 * physics::INCHES_TO_METERS * physics::INCHES_TO_METERS;
    assert!((i0[0] - expected).abs() < expected * 0.01, "box inertia {} expected {}", i0[0], expected);
    w.set_material(b, physics::Material { friction: 0.3, elasticity: 0.5 });
    let m = w.get_material(b).unwrap();
    assert!((m.friction - 0.3).abs() < 1e-6 && (m.elasticity - 0.5).abs() < 1e-6);
    w.enable_gravity(b, false);
    w.apply_force_center(b, [400.0, 0.0, 0.0]);
    let v = w.get_velocity(b).unwrap();
    assert!((v[0] - 10.0).abs() < 1e-3, "impulse/mass velocity {v:?}");
    w.set_local_angular_velocity(b, [0.0, 0.0, 90.0]);
    let av = w.get_angular_velocity(b).unwrap();
    assert!((av[2] - 90.0).abs() < 1e-3);
}

#[test]
fn world_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<PhysWorld>();
    check::<CollisionShape>();
    check::<BspCollision>();
}

fn bouncy_world() -> (PhysWorld, physics::BodyId) {
    let mut w = PhysWorld::new();
    w.add_surface_data("\"metal_bouncy\" { \"elasticity\" \"1000\" \"friction\" \"0\" \"density\" \"10000\" }");
    w.add_static(&CollisionShape::cuboid([-500.0, -500.0, -10.0], [500.0, 500.0, 0.0]), [0.0; 3], [0.0; 3], 0).unwrap();
    let surf = w.surfaces().index_of("metal_bouncy");
    let params = physics::BodyParams { mass: 100.0, surface: surf, ..Default::default() };
    let b = w.add_body_with(&CollisionShape::sphere(15.0), physics::MotionType::Dynamic, &params, [0.0, 0.0, 315.0], [0.0; 3], 5).unwrap();
    (w, b)
}

#[test]
fn bouncy_ball_rebounds() {
    let (mut w, b) = bouncy_world();
    let mut bounced = false;
    let mut peak = 0.0f32;
    let mut events = 0;
    for _ in 0..66 * 4 {
        w.step(DT);
        events += w.contacts_started().iter().filter(|c| c.a == b || c.b == b).count();
        let z = w.get_pos(b).unwrap()[2] - 15.0;
        let vz = w.get_velocity(b).unwrap()[2];
        if !bounced && vz > 0.0 && z < 50.0 {
            bounced = true;
        }
        if bounced {
            peak = peak.max(z);
        }
    }
    assert!(bounced, "ball never bounced");
    assert!(events >= 1, "no collision events");
    assert!(peak > 200.0 && peak < 305.0, "rebound peak {peak}");
}

#[test]
fn default_material_barely_bounces() {
    let mut w = PhysWorld::new();
    w.add_static(&CollisionShape::cuboid([-500.0, -500.0, -10.0], [500.0, 500.0, 0.0]), [0.0; 3], [0.0; 3], 0).unwrap();
    let params = physics::BodyParams { mass: 20.0, ..Default::default() };
    let b = w.add_body_with(&CollisionShape::cuboid([-10.0; 3], [10.0; 3]), physics::MotionType::Dynamic, &params, [0.0, 0.0, 210.0], [0.0; 3], 5).unwrap();
    let mut up = 0.0f32;
    for _ in 0..66 * 3 {
        w.step(DT);
        up = up.max(w.get_velocity(b).unwrap()[2]);
    }
    assert!(up < 60.0, "rebound speed {up}");
}

#[test]
fn prop_rebound_follows_motion_state_and_both_materials() {
    for (frozen, top_elasticity, lower_elasticity, top_vz, lower_vz) in [
        (false, 0.25, 0.25, -90.0, -150.0),
        (false, 0.01, 0.2, -114.633, -125.367),
        (true, 0.2, 0.25, 0.0, 0.0),
    ] {
        let mut world = PhysWorld::new();
        world.set_gravity([0.0; 3]);
        let lower = world.add_body(&CollisionShape::cuboid([-30.0, -30.0, -8.0], [30.0, 30.0, 8.0]),
            50.0, [0.0; 3], [0.0; 3], 1).unwrap();
        let top = world.add_body(&CollisionShape::sphere(10.0), 50.0, [0.0, 0.0, 66.0], [0.0; 3], 2).unwrap();
        world.set_material(lower, physics::Material { friction: 0.0, elasticity: lower_elasticity });
        world.set_material(top, physics::Material { friction: 0.0, elasticity: top_elasticity });
        world.set_drag_enabled(top, false);
        world.set_drag_enabled(lower, false);
        world.enable_motion(lower, false);
        world.enable_motion(lower, !frozen);
        world.set_velocity(top, [0.0, 0.0, -240.0]);
        settle(&mut world, 40);
        let actual_top = world.get_velocity(top).unwrap()[2];
        let actual_lower = world.get_velocity(lower).unwrap()[2];
        assert!((actual_top - top_vz).abs() < 0.8, "top speed {actual_top} vs {top_vz}");
        assert!((actual_lower - lower_vz).abs() < 0.8, "lower speed {actual_lower} vs {lower_vz}");
    }
}

#[test]
fn world_terrain_rebound_matches_the_material_floor_and_cap() {
    for (terrain_elasticity, body_elasticity, expected) in [(0.01, 0.25, 48.0), (0.2, 0.25, 53.666), (0.01, 1000.0, 240.0)] {
        let mut world = PhysWorld::new();
        world.set_gravity([0.0; 3]);
        world.add_surface_data(&format!(r#"terrain {{ "elasticity" "{terrain_elasticity}" }}"#));
        let terrain = world.surfaces().index_of("terrain");
        let displacement = physics::Displacement {
            vertices: vec![[-100.0, -100.0, 0.0], [100.0, -100.0, 0.0], [100.0, 100.0, 0.0], [-100.0, 100.0, 0.0]],
            indices: vec![[0, 1, 2], [0, 2, 3]],
            texinfo: 0,
            ..Default::default()
        };
        let collision = physics::BspCollision { displacements: vec![displacement], ..Default::default() };
        world.load_bsp_collision_surfaces(collision, vec![terrain], Vec::new());
        let body = world.add_body(&CollisionShape::sphere(12.0), 50.0, [0.0, 0.0, 18.0], [0.0; 3], 1).unwrap();
        world.set_material(body, physics::Material { friction: 0.0, elasticity: body_elasticity });
        world.set_drag_enabled(body, false);
        world.set_velocity(body, [0.0, 0.0, -240.0]);
        settle(&mut world, 20);
        let rebound = world.get_velocity(body).unwrap()[2];
        assert!((rebound - expected).abs() < 0.02, "terrain rebound {rebound} vs {expected}");
    }
}

#[test]
fn zero_force_spring_does_not_lock_bodies() {
    for stretch_only in [false, true] {
        let mut w = PhysWorld::new();
        w.set_gravity([0.0; 3]);
        let shape = CollisionShape::sphere(10.0);
        let params = physics::BodyParams { mass: 200.0, damping: 0.0, drag: 0.0, ..Default::default() };
        let a = w.add_body_with(&shape, physics::MotionType::Dynamic, &params, [0.0; 3], [0.0; 3], 1).unwrap();
        let b = w.add_body_with(&shape, physics::MotionType::Dynamic, &params, [64.0, 0.0, 0.0], [0.0; 3], 2).unwrap();
        let spring = physics::SpringParams { rest_length: 60.0, stiffness: 0.0, damping: 0.0, relative_damping: 0.0, stretch_only };
        let id = w.add_spring(a, b, [0.0; 3], [0.0; 3], spring, ConstraintParams::default()).unwrap();
        w.set_velocity(b, [100.0, 0.0, 0.0]);
        w.step(DT);
        assert!(w.get_velocity(a).unwrap()[0].abs() < 0.001);
        assert!((w.get_velocity(b).unwrap()[0] - 100.0).abs() < 0.001);
        w.set_spring_params(id, None, Some(10_000.0), None);
        w.step(DT);
        assert!(w.get_velocity(a).unwrap()[0] > 0.5);
        w.set_spring_params(id, None, Some(0.0), None);
        w.set_velocity(a, [0.0; 3]);
        w.set_velocity(b, [100.0, 0.0, 0.0]);
        w.step(DT);
        assert!(w.get_velocity(a).unwrap()[0].abs() < 0.001);
        assert!((w.get_velocity(b).unwrap()[0] - 100.0).abs() < 0.001);
    }
}

#[test]
fn air_drag_limits_fall_speed() {
    let mut w = PhysWorld::new();
    let params = physics::BodyParams { mass: 30.0, damping: 0.0, rot_damping: 0.0, ..Default::default() };
    let b = w.add_body_with(&CollisionShape::cuboid([-20.0; 3], [20.0; 3]), physics::MotionType::Dynamic, &params, [0.0, 0.0, 0.0], [0.0; 3], 5).unwrap();
    w.set_allow_sleep(b, false);
    for _ in 0..66 * 20 {
        w.step(DT);
    }
    let vz = -w.get_velocity(b).unwrap()[2];
    let side = 40.0 * physics::INCHES_TO_METERS;
    let terminal = (600.0 * physics::INCHES_TO_METERS * 30.0 / (0.5 * 2.0 * side * side)).sqrt() * physics::METERS_TO_INCHES;
    assert!((vz - terminal).abs() < terminal * 0.05, "fall speed {vz} expected terminal {terminal}");
    w.set_drag_enabled(b, false);
    for _ in 0..66 {
        w.step(DT);
    }
    assert!(-w.get_velocity(b).unwrap()[2] > vz + 500.0);
}

fn pile(mode: u32) -> f64 {
    let Some((crate_phy, _)) = phy("models/props_junk/wood_crate001a.mdl") else { return 0.0 };
    let Some((drum_phy, _)) = phy("models/props_c17/oildrum001.mdl") else { return 0.0 };
    let mut w = PhysWorld::new();
    w.add_surface_data("\"Wood_Crate\" { \"elasticity\" \"0.1\" } \"metal_barrel\" { \"elasticity\" \"0.1\" }");
    w.add_static(&CollisionShape::cuboid([-5000.0, -5000.0, -10.0], [5000.0, 5000.0, 0.0]), [0.0; 3], [0.0; 3], 0).unwrap();
    let shapes = [(CollisionShape::from_phy_solid(&crate_phy.solids[0]), &crate_phy), (CollisionShape::from_phy_solid(&drum_phy.solids[0]), &drum_phy)];
    let mut n = 0;
    for i in 0..25 {
        for j in 0..25 {
            for h in 0..4 {
                if n >= 500 {
                    continue;
                }
                n += 1;
                let (s, p) = &shapes[h % 2];
                let pos = [i as f32 * 45.0, j as f32 * 45.0, 100.0 + h as f32 * 60.0];
                let b = if mode == 0 {
                    w.add_body(s, 30.0, pos, [0.0; 3], 1).unwrap()
                } else {
                    let mut bp = physics::BodyParams { mass: 30.0, damping: 0.0, rot_damping: 0.0, surface: w.surfaces().index_of(&p.params[0].surfaceprop), ..Default::default() };
                    if mode == 2 {
                        bp.unit_inertia = Some(p.solids[0].rotation_inertia);
                        bp.mass_center = Some(p.solids[0].mass_center);
                    }
                    w.add_body_with(s, physics::MotionType::Dynamic, &bp, pos, [0.0; 3], 1).unwrap()
                };
                if mode == 0 {
                    w.set_material(b, physics::Material { friction: 0.8, elasticity: 0.0 });
                    w.set_drag_enabled(b, false);
                }
            }
        }
    }
    let t = std::time::Instant::now();
    for _ in 0..66 * 6 {
        w.step(DT);
    }
    t.elapsed().as_secs_f64() * 1000.0 / (66.0 * 6.0)
}

#[test]
#[ignore]
fn pile_perf() {
    for m in 0..3 {
        eprintln!("mode {m}: {:.3} ms/step", pile(m));
    }
}
