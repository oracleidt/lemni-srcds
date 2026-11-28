use rayon::prelude::*;
use sendtable::{Registry, Value};
use std::sync::Arc;

fn main() {
    let n: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(128);
    let reg = Arc::new(Registry::load_json(&std::fs::read_to_string("data/sendtables.json").unwrap()).unwrap());
    let mut w = world::World::new(reg.clone());
    let wc = w.class_index("CWorld").unwrap();
    let pc = w.class_index("CGMOD_Player").unwrap();
    w.spawn_at(0, wc, None);
    for i in 1..=n {
        w.spawn_at(i, pc, None);
        w.set(i, "m_iHealth", Value::Int(100));
    }
    for i in 0..40 {
        let c = w.class_index("CPhysicsProp").unwrap();
        w.spawn_at(200 + i, c, None);
    }
    let mut frames: Vec<world::ClientFrames> = (0..n).map(|_| world::ClientFrames::default()).collect();
    let mut chans: Vec<netchan::NetChannel> = (0..n).map(|i| netchan::NetChannel::new(i as u32)).collect();
    let mut acked: Vec<u32> = vec![0; n];
    let ticks = 400;
    let mut total_bytes = 0usize;
    let t0 = std::time::Instant::now();
    let mut frame_time = std::time::Duration::ZERO;
    for tick in 1..=ticks {
        w.tick = tick as u32 + 10;
        for i in 1..=n {
            let a = tick as f32 * 0.05 + i as f32;
            w.set(i, "m_vecOrigin", Value::Vector([a.cos() * 500.0, a.sin() * 500.0, -12288.0]));
            w.set(i, "m_angEyeAngles[0]", Value::Float((a * 10.0) % 89.0));
            w.set(i, "m_angEyeAngles[1]", Value::Float((a * 30.0) % 360.0));
            w.set(i, "m_vecVelocity[0]", Value::Float(a.sin() * 200.0));
            w.set(i, "m_vecVelocity[1]", Value::Float(a.cos() * 200.0));
            w.set(i, "m_nTickBase", Value::Int(tick as i32));
        }
        let ft = std::time::Instant::now();
        let mut sinces: Vec<u32> = acked.iter().copied().filter(|&a| a > 0).collect();
        sinces.sort_unstable();
        sinces.dedup();
        let mut cache = w.build_cache(&sinces);
        if tick == 1 {
            w.fill_full_cache(&mut cache);
        }
        let wr = &w;
        let cr = &cache;
        let bytes: usize = frames
            .par_iter_mut()
            .zip(chans.par_iter_mut())
            .zip(acked.par_iter())
            .enumerate()
            .map(|(i, ((f, ch), &a))| {
                f.ack(a);
                let (m, rec) = wr.packet_entities_for(f.get(a), cr, i + 1, |_| true);
                let mut bw = bitbuf::BitWriter::new();
                proto::msg::encode(&m, &mut bw);
                f.push(rec);
                ch.transmit(Some(&bw)).len()
            })
            .sum();
        frame_time += ft.elapsed();
        total_bytes += bytes;
        for a in acked.iter_mut() {
            *a = w.tick;
        }
    }
    let el = t0.elapsed();
    println!(
        "{n} players, {ticks} ticks: frames avg {:.3} ms/tick, total loop {:.3} ms/tick, avg packet {:.0} B/client/tick, {:.1} MB/s total at 66 tick",
        frame_time.as_secs_f64() * 1000.0 / ticks as f64,
        el.as_secs_f64() * 1000.0 / ticks as f64,
        total_bytes as f64 / ticks as f64 / n as f64,
        total_bytes as f64 / ticks as f64 * 66.0 / 1e6
    );
}
