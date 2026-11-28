fn main() {
    let path = std::env::args().nth(1).unwrap();
    let seq: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(0);
    let data = std::fs::read(&path).unwrap();
    let m = mdl::parse(&data).unwrap();
    let pose = mdl::anim::sequence_pose(&data, seq, 0).unwrap();
    let mats = mdl::anim::pose_to_model(&data, &pose);
    for (i, b) in m.bones.iter().enumerate() {
        let t = mats[i];
        println!("{i:3} {:40} pos [{:8.3} {:8.3} {:8.3}] fwd [{:6.3} {:6.3} {:6.3}]", b.name, t[0][3], t[1][3], t[2][3], t[0][0], t[1][0], t[2][0]);
    }
}
