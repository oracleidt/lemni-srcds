fn main() {
    let path = std::env::args().nth(1).unwrap();
    let data = std::fs::read(&path).unwrap();
    let m = mdl::parse(&data).unwrap();
    let bd = mdl::anim::bone_defaults(&data);
    for (i, b) in m.bones.iter().enumerate() {
        println!("bone {i} {} parent {} pos {:?} q {:?}", b.name, bd[i].parent, bd[i].pos, bd[i].quat);
    }
    for a in std::env::args().skip(2) {
        let ai: usize = a.parse().unwrap();
        let v = mdl::anim::anim_pose(&data, ai, 0).unwrap();
        for (b, x) in v.iter().enumerate() {
            if let Some(x) = x {
                println!("anim {ai} bone {b} {:?}", x);
            }
        }
    }
    for n in ["fl", "fr", "rl", "rr"] {
        let Some(a) = m.find_attachment(&format!("wheel_{n}")) else { continue };
        println!("att {n} bone {}", m.attachments[a].bone);
        let pp = m.find_pose_param(&format!("vehicle_wheel_{n}_height"));
        let st = m.find_pose_param("vehicle_steer");
        for h in [0.0f32, 1.0] {
            let t = m.attachment_with_pose(&data, a, &|i| if Some(i) == pp { h } else if Some(i) == st { 0.5 } else { 0.0 }).unwrap();
            println!("{n} h={h} pos {:.4} {:.4} {:.4}", t[3], t[7], t[11]);
        }
    }
}
