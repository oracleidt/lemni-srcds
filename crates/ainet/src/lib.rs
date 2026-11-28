pub mod build;
pub mod hull;
pub mod net;
pub mod path;
pub mod probe;

pub use build::{build, collect, create_nodes, is_node_class, BuildReport, MapEnt};
pub use hull::*;
pub use net::*;
pub use path::*;
pub use probe::*;

pub fn compare(a: &Network, b: &Network) -> String {
    let mut out = String::new();
    out.push_str(&format!("nodes {} vs {}, links {} vs {}\n", a.nodes.len(), b.nodes.len(), a.links.len(), b.links.len()));
    let n = a.nodes.len().min(b.nodes.len());
    let mut off_diff = 0;
    let mut type_diff = 0;
    let mut info_diff = 0;
    let mut zone_diff = 0;
    let mut maxd = 0.0f32;
    for i in 0..n {
        let (x, y) = (&a.nodes[i], &b.nodes[i]);
        let mut d = false;
        for h in 0..NUM_HULLS {
            let e = (x.voffset[h] - y.voffset[h]).abs();
            if e > 0.01 {
                d = true;
                maxd = maxd.max(e);
            }
        }
        if d {
            off_diff += 1;
        }
        if x.ntype != y.ntype {
            type_diff += 1;
        }
        if (x.info & 0xffff) != (y.info & 0xffff) {
            info_diff += 1;
        }
        if (x.zone == ZONE_SOLO) != (y.zone == ZONE_SOLO) {
            zone_diff += 1;
        }
    }
    out.push_str(&format!("voffset differs on {off_diff} nodes (max {maxd:.3}), type {type_diff}, info {info_diff}, solo-zone {zone_diff}\n"));
    let key = |net: &Network| -> std::collections::HashMap<(u16, u16), [u8; NUM_HULLS]> {
        net.links.iter().map(|l| ((l.src.min(l.dst), l.src.max(l.dst)), l.moves)).collect()
    };
    let ka = key(a);
    let kb = key(b);
    let only_a = ka.keys().filter(|k| !kb.contains_key(k)).count();
    let only_b = kb.keys().filter(|k| !ka.contains_key(k)).count();
    let mut move_diff = 0;
    let mut per_hull = [0usize; NUM_HULLS];
    for (k, m) in &ka {
        if let Some(m2) = kb.get(k) {
            if m != m2 {
                move_diff += 1;
                for h in 0..NUM_HULLS {
                    if m[h] != m2[h] {
                        per_hull[h] += 1;
                    }
                }
            }
        }
    }
    out.push_str(&format!("links only in first {only_a}, only in second {only_b}, shared with different moves {move_diff} (per hull {per_hull:?})\n"));
    let mut samples = Vec::new();
    for k in ka.keys().filter(|k| !kb.contains_key(k)).take(6) {
        samples.push(format!("+{}-{}", k.0, k.1));
    }
    for k in kb.keys().filter(|k| !ka.contains_key(k)).take(6) {
        samples.push(format!("-{}-{}", k.0, k.1));
    }
    out.push_str(&samples.join(" "));
    out
}
