use mdl::math::*;
use mdl::studio::*;
use std::sync::Arc;

struct Dir(std::path::PathBuf);

impl HdrSource for Dir {
    fn hdr(&mut self, path: &str) -> Option<Arc<Hdr>> {
        let p = self.0.join(path.to_ascii_lowercase().replace('\\', "/"));
        let data = std::fs::read(&p).ok()?;
        let mut h = Hdr::parse(data)?;
        if h.wants_ani() {
            h.ani = std::fs::read(self.0.join(h.animblock_name.to_ascii_lowercase().replace('\\', "/"))).ok();
        }
        Some(Arc::new(h))
    }
}

fn input<'a>(seq: i32, cycle: f32, pose: &'a [f32], layers: &'a [Layer]) -> SetupInput<'a> {
    SetupInput { sequence: seq, cycle, pose, controllers: &[0.0; 4], layers, time: 0.0, origin: [0.0; 3], angles: [0.0; 3], scale: 1.0, mask: BONE_USED_BY_ANYTHING }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(args.next().unwrap());
    let model = args.next().unwrap();
    let mode = args.next().unwrap_or_default();
    let mut src = Dir(dir.clone());
    let root = src.hdr(&model).expect("model");
    let st = Studio::build(root.clone(), &mut src);
    println!("model {} bones {} seqs {} anims {} groups {} poses {:?}", model, st.num_bones(), st.num_seq(), st.anim.len(), st.groups.len(), st.poses.iter().map(|p| format!("{}[{},{}]", p.name, p.start, p.end)).collect::<Vec<_>>());
    for g in &st.groups {
        println!("  group {} seqs {} anims {} ani {}", g.hdr.name, g.hdr.seqs.len(), g.hdr.anims.len(), g.hdr.ani.as_ref().map(|a| a.len()).unwrap_or(0));
    }
    let find = |name: &str| (0..st.num_seq() as i32).find(|&i| st.seqdesc(i).label.eq_ignore_ascii_case(name)).unwrap_or(0);
    let pose = st.default_pose_parameters();
    match mode.as_str() {
        "bind" => {
            let n = st.num_bones();
            let mut pos = vec![[0.0f32; 3]; n];
            let mut q = vec![[0.0f32, 0.0, 0.0, 1.0]; n];
            BoneSetup::new(&st, BONE_USED_BY_ANYTHING, &pose).init_pose(&mut pos, &mut q);
            let m = build_matrices(&st, [0.0; 3], [0.0; 3], &pos, &q, 1.0, BONE_USED_BY_ANYTHING);
            let mut maxerr = 0.0f32;
            for (i, b) in st.root().bones.iter().enumerate() {
                let inv = matrix_invert(&b.pose_to_bone);
                for r in 0..3 {
                    for c in 0..4 {
                        maxerr = maxerr.max((inv[r][c] - m[i][r][c]).abs());
                    }
                }
            }
            println!("bind pose vs inverse poseToBone max abs err {maxerr:e}");
        }
        "frame" => {
            let data = std::fs::read(dir.join(&model)).unwrap();
            let mut maxerr = 0.0f32;
            let mut cnt = 0;
            for s in 0..st.num_seq().min(400) as i32 {
                let sd = st.seqdesc(s);
                if sd.groupsize != [1, 1] || !sd.autolayers.is_empty() || !sd.iklocks.is_empty() || sd.flags & (STUDIO_DELTA | STUDIO_REALTIME | STUDIO_CYCLEPOSE) != 0 {
                    continue;
                }
                let Some(lp) = mdl::anim::sequence_pose(&data, s as usize, 0) else { continue };
                let ref_m = mdl::anim::pose_to_model(&data, &lp);
                let m = setup_bones(&st, &input(s, 0.0, &pose, &[]));
                for i in 0..st.num_bones() {
                    for r in 0..3 {
                        for c in 0..4 {
                            maxerr = maxerr.max((ref_m[i][r][c] - m[i][r][c]).abs());
                        }
                    }
                }
                let mut e = 0.0f32;
                for i in 0..st.num_bones() { for r in 0..3 { e = e.max((ref_m[i][r][3] - m[i][r][3]).abs()); } }
                if e > 0.01 { println!("  seq {s} {} err {e}", sd.label); }
                cnt += 1;
            }
            println!("frame0 vs anim.rs over {cnt} single-anim sequences: max abs err {maxerr:e}");
        }
        "cmp" => {
            let data = std::fs::read(dir.join(&model)).unwrap();
            let s: i32 = args.next().unwrap().parse().unwrap();
            let lp = mdl::anim::sequence_pose(&data, s as usize, 0).unwrap();
            let ref_m = mdl::anim::pose_to_model(&data, &lp);
            let m = setup_bones(&st, &input(s, 0.0, &pose, &[]));
            println!("seq {} {} flags {:x} anim {}", s, st.seqdesc(s).label, st.seqdesc(s).flags, st.seqdesc(s).anim(0,0));
            for i in 0..st.num_bones() {
                println!("{i:3} {:24} ref [{:8.2} {:8.2} {:8.2}] new [{:8.2} {:8.2} {:8.2}]", st.root().bones[i].name, ref_m[i][0][3], ref_m[i][1][3], ref_m[i][2][3], m[i][0][3], m[i][1][3], m[i][2][3]);
            }
        }
        "list" => {
            for s in 0..st.num_seq() as i32 {
                let sd = st.seqdesc(s);
                println!("{s} {} gs {:?} flags {:x} al {} ik {}", sd.label, sd.groupsize, sd.flags, sd.autolayers.len(), sd.iklocks.len());
            }
        }
        "blend" => {
            let seqname = args.next().unwrap_or("run_all".into());
            let s = find(&seqname);
            let sd = st.seqdesc(s);
            println!("seq {} '{}' groupsize {:?} params {:?} [{:?}..{:?}]", s, sd.label, sd.groupsize, sd.paramindex, sd.paramstart, sd.paramend);
            for k in 0..2 {
                let pi = st.shared_pose_parameter(s, sd.paramindex[k]);
                if pi < 0 {
                    continue;
                }
                for &v in &[0.0f32, 1.0] {
                    let mut p = pose;
                    p[pi as usize] = v;
                    let (s0, i0) = st.local_pose_parameter(&p, sd, s, 0);
                    let (s1, i1) = st.local_pose_parameter(&p, sd, s, 1);
                    let full = setup_bones(&st, &input(s, 0.0, &p, &[]));
                    let anim = sd.anim(i0 + if s0 > 0.999 { 1 } else { 0 }, i1 + if s1 > 0.999 { 1 } else { 0 });
                    let n = st.num_bones();
                    let mut pos = vec![[0.0f32; 3]; n];
                    let mut q = vec![[0.0f32, 0.0, 0.0, 1.0]; n];
                    let bs = BoneSetup::new(&st, BONE_USED_BY_ANYTHING, &p);
                    bs.init_pose(&mut pos, &mut q);
                    let mut pos2 = pos.clone();
                    let mut q2 = q.clone();
                    let _ = bs.calc_pose_single(&mut pos2, &mut q2, s, 0.0, 0.0);
                    let single = build_matrices(&st, [0.0; 3], [0.0; 3], &pos2, &q2, 1.0, BONE_USED_BY_ANYTHING);
                    let mut err = 0.0f32;
                    for i in 0..n {
                        for r in 0..3 {
                            err = err.max((full[i][r][3] - single[i][r][3]).abs());
                        }
                    }
                    println!("  param {} '{}' = {v}: local s0 {s0:.3} i0 {i0} s1 {s1:.3} i1 {i1} corner anim {anim} weights {:?}; full-vs-single err {err:e}", k, st.poses[pi as usize].name, st.seq_anims(s, &p).1);
                }
            }
        }
        "bench" => {
            let s = find("run_all");
            let layers = [Layer { sequence: find("gesture_shoot_pistol"), cycle: 0.3, weight: 1.0, order: 0, active: true }];
            let t = std::time::Instant::now();
            let n = 2000;
            for i in 0..n {
                let _ = setup_bones(&st, &input(s, (i % 100) as f32 / 100.0, &pose, &layers));
            }
            println!("setup_bones (hitbox mask) avg {:.1} us", t.elapsed().as_secs_f64() * 1e6 / n as f64);
        }
        _ => {
            let s = find(&mode);
            let m = setup_bones(&st, &input(s, 0.0, &pose, &[]));
            for (i, b) in st.root().bones.iter().enumerate().take(80) {
                println!("{i:3} {:30} [{:8.2} {:8.2} {:8.2}]", b.name, m[i][0][3], m[i][1][3], m[i][2][3]);
            }
        }
    }
}
