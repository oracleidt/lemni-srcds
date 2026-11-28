use super::*;

fn reg() -> Registry {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/sendtables.json");
    Registry::load_json(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn roundtrip(reg: &Registry, ents: &[TempEnt]) -> Vec<DecodedTempEnt> {
    let m = unreliable_msg(reg, ents);
    let d = decode_msg(reg, &m).unwrap().unwrap();
    let Msg::TempEntities { data, .. } = &m else { panic!() };
    let mut w = BitWriter::new();
    write_exact(reg, &d, &mut w);
    assert_eq!(w.bits_written(), data.bits);
    assert_eq!(w.as_bytes(), &data.data[..]);
    let states: Vec<TempEnt> = d.iter().map(|e| e.state.clone()).collect();
    let mut w2 = BitWriter::new();
    write_entries(reg, &states, &mut w2);
    assert_eq!(w2.as_bytes(), &data.data[..]);
    d
}

#[test]
fn class_wire_ids() {
    let r = reg();
    let c = class_index(&r, "CTEEffectDispatch").unwrap();
    assert_eq!(class_by_wire_id(&r, r.classes[c].class_id + 1), Some(c));
}

#[test]
fn effect_dispatch_roundtrip() {
    let r = reg();
    let e = EffectData { origin: [10.0, -20.5, 300.0], normal: [0.0, 0.0, 1.0], magnitude: 12.0, scale: 2.0, entindex: 5, effect_name: 3, ..Default::default() };
    let t = e.to_tempent(&r, 0.0).unwrap();
    let mut t2 = t.clone();
    t2.set_vector(&r, "m_vOrigin", [11.0, -20.5, 300.0]);
    t2.delay = 0.25;
    let d = roundtrip(&r, &[t.clone(), t2]);
    assert!(d[0].new_class);
    assert!(!d[1].new_class);
    assert_eq!(d[1].delay_wire, Some(25));
    assert_eq!(d[0].props.len(), nonzero_props(&r.classes[t.class].flat, &t.values).len());
    assert!(d[0].props.len() < r.classes[t.class].flat.len());
    assert_eq!(d[1].props.len(), 1);
    let back = EffectData::from_tempent(&r, &d[0].state).unwrap();
    assert_eq!(back.entindex, 5);
    assert_eq!(back.effect_name, 3);
    assert_eq!(back.scale, 2.0);
    assert_eq!(back.normal, [0.0, 0.0, 1.0]);
}

#[test]
fn helpers_roundtrip() {
    let r = reg();
    let list = vec![
        Explosion { origin: [1.0, 2.0, 3.0], scale: 1.0, flags: 0, radius: 128, magnitude: 100 }.to_tempent(&r, 0.0).unwrap(),
        Sparks { origin: [4.0, 5.0, 6.0], magnitude: 2, trail_length: 3, dir: [0.0, 0.0, 1.0] }.to_tempent(&r, 0.0).unwrap(),
        MetalSparks { pos: [7.0, 8.0, 9.0], dir: [1.0, 0.0, 0.0] }.to_tempent(&r, 0.0).unwrap(),
        Decal { origin: [1.0, 1.0, 1.0], start: [0.0; 3], entity: 0, hitbox: 0, index: 12 }.to_tempent(&r, 0.0).unwrap(),
        WorldDecal { origin: [2.0, 2.0, 2.0], index: 40 }.to_tempent(&r, 0.0).unwrap(),
        WorldDecal { origin: [3.0, 2.0, 2.0], index: 40 }.to_tempent(&r, 0.0).unwrap(),
        BloodSprite { origin: [0.0; 3], direction: [0.0, 1.0, 0.0], color: [255, 0, 0, 255], size: 8 }.to_tempent(&r, 0.0).unwrap(),
        BeamPoints { start: [0.0; 3], end: [100.0, 0.0, 0.0], model_index: 3, halo_index: 0, life: 1.0, width: 2.0, end_width: 2.0, color: [255, 255, 255, 255], ..Default::default() }.to_tempent(&r, -0.5).unwrap(),
        Dust { origin: [5.0, 5.0, 5.0], size: 10.0, speed: 2.0, direction: [0.0, 0.0, 1.0] }.to_tempent(&r, 0.0).unwrap(),
    ];
    let d = roundtrip(&r, &list);
    assert_eq!(d.len(), list.len());
    assert!(!d[5].new_class);
    assert_eq!(d[7].delay_wire, Some(-50));
}

#[test]
fn every_temp_entity_class_encodes() {
    let r = reg();
    let list: Vec<TempEnt> = r.classes.iter().enumerate().filter(|(_, c)| c.name.starts_with("CTE")).map(|(i, _)| TempEnt::from_class(&r, i)).collect();
    for t in &list {
        assert!(event_data_bits(&r, t) <= MAX_EVENT_DATA_BYTES * 8, "{}", r.classes[t.class].name);
    }
    roundtrip(&r, &list);
}

#[test]
fn stock_capture_vector() {
    let r = reg();
    let bytes: Vec<u8> = (0..22).step_by(2).map(|i| u8::from_str_radix(&"f20602c05a8108890b0000"[i..i + 2], 16).unwrap()).collect();
    let m = Msg::TempEntities { num: 7, data: Bits { data: bytes, bits: 85 } };
    let d = decode_msg(&r, &m).unwrap().unwrap();
    assert_eq!(d.len(), 7);
    assert_eq!(r.classes[d[0].class].name, "CTEPlayerAnimEvent");
    assert!(d[0].new_class && d[1..].iter().all(|e| !e.new_class));
    assert_eq!(d[0].state.get(&r, "m_hPlayer"), Some(&Value::Int(2973697)));
    assert_eq!(d[1].state.get(&r, "m_iEvent"), Some(&Value::Int(23)));
    let states: Vec<TempEnt> = d.iter().map(|e| e.state.clone()).collect();
    assert_eq!(unreliable_msg(&r, &states), m);
}

#[test]
fn shared_matches_plain() {
    let r = reg();
    let list = vec![
        WorldDecal { origin: [2.0, 2.0, 2.0], index: 40 }.to_tempent(&r, 0.0).unwrap(),
        WorldDecal { origin: [3.0, 2.0, 2.0], index: 40 }.to_tempent(&r, 0.0).unwrap(),
        Sparks { origin: [4.0, 5.0, 6.0], magnitude: 2, trail_length: 3, dir: [0.0, 0.0, 1.0] }.to_tempent(&r, 0.25).unwrap(),
        WorldDecal { origin: [3.0, 9.0, 2.0], index: 41 }.to_tempent(&r, 0.0).unwrap(),
        WorldDecal { origin: [3.0, 9.0, 2.0], index: 41 }.to_tempent(&r, 0.0).unwrap(),
    ];
    let shared: Vec<SharedTe> = list.iter().cloned().map(SharedTe::new).collect();
    for order in [vec![0usize, 1, 2, 3, 4], vec![1, 0, 3, 4, 2], vec![0, 3, 1, 4], vec![0, 1, 2, 3, 4]] {
        let plain: Vec<TempEnt> = order.iter().map(|&i| list[i].clone()).collect();
        let mut a = BitWriter::new();
        write_entries(&r, &plain, &mut a);
        let mut b = BitWriter::new();
        write_shared(&r, order.iter().map(|&i| &shared[i]), &mut b);
        assert_eq!(a.bits_written(), b.bits_written());
        assert_eq!(a.as_bytes(), b.as_bytes());
    }
}
