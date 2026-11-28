use sendtable::Value;
use std::sync::Arc;

fn main() {
    let reg = Arc::new(sendtable::Registry::load_json(&std::fs::read_to_string("data/sendtables.json").unwrap()).unwrap());
    let d = std::fs::read("data/signon_fixture.bin").unwrap();
    let n = u32::from_le_bytes(d[8..12].try_into().unwrap()) as usize;
    let mut p = 12;
    let mut blocks = Vec::new();
    for _ in 0..n {
        let len = u32::from_le_bytes(d[p..p + 4].try_into().unwrap()) as usize;
        blocks.push(d[p + 4..p + 4 + len].to_vec());
        p += 4 + len;
    }
    let filter: Vec<String> = std::env::args().skip(1).collect();
    let mut tables: Vec<stringtable::StringTable> = Vec::new();
    for b in &blocks {
        let mut r = bitbuf::BitReader::new(b);
        while r.remaining() >= 6 {
            match proto::msg::decode(&mut r, proto::msg::Dir::ServerToClient).unwrap() {
                proto::msg::Msg::CreateStringTable(c) => {
                    let id = tables.len();
                    tables.push(stringtable::StringTable::from_create(id, &c).unwrap());
                }
                proto::msg::Msg::UpdateStringTable { table_id, changed, data } => {
                    if let Some(t) = tables.get_mut(table_id as usize) {
                        let _ = t.parse_update(&mut data.reader(), changed as usize);
                    }
                }
                _ => {}
            }
        }
    }
    let ib = tables.iter().find(|t| t.name == "instancebaseline").unwrap().clone();
    let mut r = bitbuf::BitReader::new(&blocks[4]);
    while r.remaining() >= 6 {
        let m = proto::msg::decode(&mut r, proto::msg::Dir::ServerToClient).unwrap();
        if let proto::msg::Msg::PacketEntities { data, updated, .. } = m {
            let mut w = world::World::new(reg.clone());
            w.load_snapshot_with(&data, updated, |cid| ib.find(&cid.to_string()).and_then(|i| ib.get(i)).and_then(|e| e.userdata.clone())).unwrap();
            for (i, e) in w.ents.iter().enumerate() {
                let Some(e) = e else { continue };
                let def = &reg.classes[e.class];
                if !filter.is_empty() && !filter.iter().any(|f| def.name.contains(f.as_str())) { continue; }
                println!("== ent {i} {} (serial {})", def.name, e.serial);
                for (pi, v) in e.values.iter().enumerate() {
                    if *v != Value::zero(&def.flat[pi]) {
                        println!("   {:<5} {:<40} {:?}", pi, def.flat[pi].name, v);
                    }
                }
            }
        }
    }
}
