use mdl::anim::{concat, Mat34};
use physics::{BodyParams, CollisionShape, PhyFile, PhysWorld, RagdollJoint};

fn invert(m: &Mat34) -> Mat34 {
    let mut o = [[0.0f32; 4]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = m[j][i];
        }
    }
    for i in 0..3 {
        o[i][3] = -(o[i][0] * m[0][3] + o[i][1] * m[1][3] + o[i][2] * m[2][3]);
    }
    o
}

fn matrix_quat(m: &Mat34) -> [f32; 4] {
    let (m00, m11, m22) = (m[0][0], m[1][1], m[2][2]);
    let tr = m00 + m11 + m22;
    let q = if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m[0][1] + m[1][0]) / s, 0.25 * s, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, 0.25 * s, (m[1][0] - m[0][1]) / s]
    };
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
}

fn ptb(p: &[f32; 12]) -> Mat34 {
    [[p[0], p[1], p[2], p[3]], [p[4], p[5], p[6], p[7]], [p[8], p[9], p[10], p[11]]]
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "ragtest/mdl".into());
    let name = std::env::args().nth(2).unwrap_or_else(|| "kleiner".into());
    let use_limits = std::env::args().nth(3).map(|s| s != "nolimits").unwrap_or(true);
    let data = std::fs::read(format!("{dir}/{name}.mdl")).unwrap();
    let m = mdl::parse(&data).unwrap();
    let phy = PhyFile::parse(&std::fs::read(format!("{dir}/{name}.phy")).unwrap()).unwrap();
    let pose = mdl::anim::sequence_pose(&data, 0, 0).unwrap();
    let mats = mdl::anim::pose_to_model(&data, &pose);
    let mut w = PhysWorld::new();
    w.set_gravity([0.0, 0.0, -600.0]);
    let ground = if std::env::var("RAG_TRI").is_ok() { CollisionShape::trimesh(vec![[-2000.0, -2000.0, 0.0], [2000.0, -2000.0, 0.0], [2000.0, 2000.0, 0.0], [-2000.0, 2000.0, 0.0]], vec![[0, 1, 2], [0, 2, 3]]) } else { CollisionShape::cuboid([-2000.0, -2000.0, -100.0], [2000.0, 2000.0, 0.0]) };
    w.add_static(&ground, [0.0; 3], [0.0; 3], 0);
    let ent: Mat34 = [[0.0, -1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 40.0]];
    let n = phy.solids.len();
    let mut bodies = Vec::new();
    let mut bones = Vec::new();
    for i in 0..n {
        let p = phy.solid_params(i).unwrap();
        let bone = m.bones.iter().position(|b| b.name.eq_ignore_ascii_case(&p.name)).unwrap();
        let wm = concat(&ent, &mats[bone]);
        let s = &phy.solids[i];
        let bp = BodyParams { mass: p.mass, inertia_scale: p.inertia, rot_inertia_limit: p.rot_inertia_limit, damping: p.damping, rot_damping: p.rotdamping, drag: p.drag, surface: 0, mass_center: Some(s.mass_center), unit_inertia: Some(s.rotation_inertia), ortho_areas: s.drag_axis_areas };
        let pos = [wm[0][3], wm[1][3], wm[2][3]];
        let b = w.add_body_with(&CollisionShape::from_phy_solid(s), physics::MotionType::Dynamic, &bp, pos, [0.0; 3], 1).unwrap();
        w.set_pos_quat(b, pos, matrix_quat(&wm));
        w.set_damping(b, p.damping, p.rotdamping);
        bodies.push(b);
        bones.push(bone);
    }
    for rc in &phy.ragdoll_constraints {
        let (pa, ch) = (rc.parent as usize, rc.child as usize);
        let c2a = concat(&ptb(&m.bones[bones[pa]].pose_to_bone), &invert(&ptb(&m.bones[bones[ch]].pose_to_bone)));
        let (mut mn, mut mx) = if use_limits { (rc.min, rc.max) } else { ([-180.0; 3], [180.0; 3]) };
        if std::env::var("RAG_FLIP").is_ok() {
            let (a, b) = (mn, mx);
            mn = [-b[0], -b[1], -b[2]];
            mx = [-a[0], -a[1], -a[2]];
        }
        if let Ok(f) = std::env::var("RAG_FLIPAX") {
            for (k, c) in f.chars().enumerate() {
                if c == '1' {
                    let (a, b) = (mn[k], mx[k]);
                    mn[k] = -b;
                    mx[k] = -a;
                }
            }
        }
        w.add_ragdoll_joint(RagdollJoint { child: bodies[ch], parent: bodies[pa], parent_frame_pos: [c2a[0][3], c2a[1][3], c2a[2][3]], parent_frame_quat: matrix_quat(&c2a), min_deg: mn, max_deg: mx, friction: rc.friction, user_data: 1 });
    }
    let pairs: Vec<(usize, usize)> = phy.collision_rules.iter().filter_map(|(k, v)| if k == "collisionpair" { let mut it = v.split(',').map(|x| x.trim().parse::<usize>().unwrap()); Some((it.next()?, it.next()?)) } else { None }).collect();
    for a in 0..n {
        for b in (a + 1)..n {
            if !pairs.contains(&(a, b)) && !pairs.contains(&(b, a)) {
                w.add_nocollide(bodies[a], bodies[b]);
            }
        }
    }
    let p0 = w.get_pos(bodies[0]).unwrap();
    for t in 0..600 {
        w.step(1.0 / 66.0);
        if t % 33 == 0 || t == 599 {
            let p = w.get_pos(bodies[0]).unwrap();
            let asleep = bodies.iter().filter(|b| w.is_asleep(**b)).count();
            let maxv = bodies.iter().map(|b| { let v = w.get_velocity(*b).unwrap(); (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }).fold(0.0f32, f32::max);
            let maxw = bodies.iter().map(|b| { let v = w.get_angular_velocity(*b).unwrap(); (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }).fold(0.0f32, f32::max);
            println!("t={t:3} pelvis d=[{:7.2} {:7.2} {:7.2}] asleep {asleep}/{n} maxv {maxv:.2} maxw {maxw:.2}", p[0] - p0[0], p[1] - p0[1], p[2] - p0[2]);
        }
    }
    for (i, b) in bodies.iter().enumerate() {
        let (p, a) = w.get_pos_ang(*b).unwrap();
        println!("{i:2} {:30} p [{:7.2} {:7.2} {:7.2}] a [{:7.2} {:7.2} {:7.2}]", m.bones[bones[i]].name, p[0], p[1], p[2], a[0], a[1], a[2]);
    }
}
