use scene::{EventType, Runner, SceneImage};

const IMG: &str = "garrysmod/scenes/scenes.image";

#[test]
fn load_real_image() {
    let Ok(data) = std::fs::read(IMG) else { return };
    let img = SceneImage::parse(data).expect("image");
    assert!(img.len() > 1000, "{}", img.len());
    let names = ["scenes/npc/male01/hi01.vcd", "scenes/npc/female01/ow01.vcd", "scenes/Expressions/citizen_angry_idle_01.vcd", "scenes/npc/male01/answer01.vcd"];
    let mut loaded = 0;
    for n in names {
        if let Some(sc) = img.load(n) {
            loaded += 1;
            let sum = img.summary(n).unwrap();
            println!("{n}: {} events {} actors stop {:.3} summary {} ms sounds {:?}", sc.events.len(), sc.actors.len(), sc.find_stop_time(), sum.msecs, sum.sounds);
            for e in &sc.events {
                println!("  {:?} {} {:.3}-{:.3} p={:?} tracks={}", e.kind, e.name, e.start, e.end, e.params, e.tracks.len());
            }
            let mut r = Runner::new(&sc);
            let mut t = 0.0f32;
            let mut log = Vec::new();
            for _ in 0..1000 {
                r.think(&sc, t, &mut |_, a| log.push((a.disposition, a.event, a.time)));
                t += 0.015;
                if r.finished() {
                    break;
                }
            }
            println!("  end t={t:.3} cur={:.3} latest={:.3} looped={:?}", r.current_time, r.latest, r.looped);
            assert!(log.iter().any(|(d, _, _)| *d == scene::Disposition::Start));
            if let Some(fi) = sc.events.iter().position(|e| e.kind == EventType::FlexAnimation && !e.tracks.is_empty()) {
                let e = &sc.events[fi];
                let mid = (e.start + e.end) * 0.5;
                let v = e.track_intensity(0, mid, 0);
                println!("  flex {} at {mid:.2} = {v:.3}", e.tracks[0].name);
            }
        }
    }
    assert!(loaded >= 2, "loaded {loaded}");
}

#[test]
fn parse_text_vcd() {
    let p = "garrysmod/scenes/chell/idle.vcd";
    let Ok(data) = std::fs::read(p) else { return };
    let sc = scene::parse_vcd(&data, "scenes/chell/idle.vcd").expect("vcd");
    println!("{} events {} actors stop {}", sc.events.len(), sc.actors.len(), sc.find_stop_time());
    assert!(!sc.events.is_empty());
}
