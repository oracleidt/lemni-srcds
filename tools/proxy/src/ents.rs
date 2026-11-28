use bitbuf::BitReader;
use proto::msg::Msg;
use sendtable::{read_entity_header, read_props, Registry, UpdateKind, SERIAL_NUMBER_BITS};
use std::collections::{BTreeMap, HashMap};

pub struct EntDecoder {
    pub reg: Registry,
    pub classes: HashMap<u32, u32>,
    pub ok: usize,
    pub bad: usize,
    pub first_errors: Vec<String>,
    pub enters: usize,
    pub deltas: usize,
    pub props: usize,
    pub trace: Option<String>,
    pub state: HashMap<u32, BTreeMap<usize, sendtable::Value>>,
    pub baselines: HashMap<u32, Vec<u8>>,
    pub tick: i64,
}

impl EntDecoder {
    pub fn new(path: &str) -> Self {
        let reg = Registry::load_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        Self { reg, classes: HashMap::new(), ok: 0, bad: 0, first_errors: Vec::new(), enters: 0, deltas: 0, props: 0, trace: std::env::var("LEMNI_TRACE_CLASS").ok(), state: HashMap::new(), baselines: HashMap::new(), tick: 0 }
    }

    pub fn feed_tables(&mut self, tt: &crate::tables::TableTracker) {
        if self.trace.is_none() {
            return;
        }
        if let Some(t) = tt.tables.iter().find(|t| t.name == "instancebaseline") {
            for e in &t.entries {
                if let (Ok(c), Some(d)) = (e.string.parse::<u32>(), e.userdata.as_ref()) {
                    self.baselines.insert(c, d.clone());
                }
            }
        }
    }

    fn traced(&self, class: u32) -> bool {
        match (&self.trace, self.reg.classes.get(class as usize)) {
            (Some(t), Some(c)) => t.split(',').any(|x| x == c.name),
            _ => false,
        }
    }

    fn baseline(&self, class: u32) -> BTreeMap<usize, sendtable::Value> {
        let mut out = BTreeMap::new();
        if let (Some(d), Some(c)) = (self.baselines.get(&class), self.reg.classes.get(class as usize)) {
            let mut r = BitReader::new(d);
            let _ = read_props(&mut r, &c.flat, |i, v| {
                out.insert(i, v);
            });
        }
        out
    }

    pub fn feed(&mut self, idx: usize, m: &Msg) {
        if let Msg::Tick { tick, .. } = m {
            self.tick = *tick as i64;
        }
        let Msg::PacketEntities { delta_from, updated, data, .. } = m else { return };
        match self.decode(*delta_from, *updated, data.reader(), data.bits) {
            Ok(()) => self.ok += 1,
            Err(e) => {
                self.bad += 1;
                if self.first_errors.len() < 10 {
                    self.first_errors.push(format!("#{idx}: {e}"));
                }
            }
        }
    }

    fn decode(&mut self, delta_from: Option<i32>, updated: u32, mut r: BitReader, nbits: usize) -> Result<(), String> {
        let class_bits = self.reg.class_bits();
        let mut base = -1i32;
        for _ in 0..updated {
            let (ent, kind) = read_entity_header(&mut r, &mut base).map_err(|e| e.to_string())?;
            match kind {
                UpdateKind::EnterPvs => {
                    let class = r.read_ubits(class_bits).map_err(|e| e.to_string())?;
                    let _serial = r.read_ubits(SERIAL_NUMBER_BITS).map_err(|e| e.to_string())?;
                    self.classes.insert(ent, class);
                    let c = self.reg.classes.get(class as usize).ok_or(format!("bad class {class} ent {ent}"))?;
                    let mut changed = Vec::new();
                    let n = read_props(&mut r, &c.flat, |i, v| changed.push((i, v))).map_err(|e| format!("enter ent {ent} class {}: {e}", c.name))?;
                    if self.traced(class) {
                        let c = &self.reg.classes[class as usize];
                        let mut st = self.baseline(class);
                        println!("== tick {} ENTER ent {ent} class {} serial {_serial} (baseline {} props, enter {} props)", self.tick, c.name, st.len(), changed.len());
                        for (i, _) in &changed {
                            print!("{} ", c.flat[*i].name);
                        }
                        println!();
                        for (i, v) in changed {
                            st.insert(i, v);
                        }
                        for (i, v) in &st {
                            println!("   [{i:3}] {} = {:?}", c.flat[*i].name, v);
                        }
                        self.state.insert(ent, st);
                    }
                    self.enters += 1;
                    if std::env::var("LEMNI_SHOW_ENTERS").is_ok() {
                        println!("enter ent {ent} class {} ({})", class, c.name);
                    }
                    self.props += n;
                }
                UpdateKind::Delta => {
                    let class = *self.classes.get(&ent).ok_or(format!("delta for unknown ent {ent}"))?;
                    let c = &self.reg.classes[class as usize];
                    let mut changed = Vec::new();
                    let n = read_props(&mut r, &c.flat, |i, v| changed.push((i, v))).map_err(|e| format!("delta ent {ent} class {}: {e}", c.name))?;
                    if self.traced(class) {
                        let c = &self.reg.classes[class as usize];
                        let names: Vec<String> = changed.iter().map(|(i, v)| if std::env::var("LEMNI_TRACE_VALUES").is_ok() { format!("{}={:?}", c.flat[*i].name, v) } else { c.flat[*i].name.clone() }).collect();
                        println!("-- tick {} delta ent {ent} {} props: {}", self.tick, changed.len(), names.join(" "));
                        if let Some(st) = self.state.get_mut(&ent) {
                            for (i, v) in changed {
                                st.insert(i, v);
                            }
                        }
                    }
                    self.deltas += 1;
                    self.props += n;
                }
                UpdateKind::LeavePvs => {
                    if self.classes.get(&ent).map(|c| self.traced(*c)).unwrap_or(false) {
                        println!("-- tick {} LEAVE ent {ent}", self.tick);
                    }
                }
                UpdateKind::Delete => {
                    if self.classes.get(&ent).map(|c| self.traced(*c)).unwrap_or(false) {
                        println!("-- tick {} DELETE ent {ent}", self.tick);
                    }
                    self.classes.remove(&ent);
                }
            }
        }
        if delta_from.is_some() {
            while r.read_bit().map_err(|e| e.to_string())? {
                let e = r.read_ubits(proto::msg::EDICT_BITS).map_err(|e| e.to_string())?;
                self.classes.remove(&e);
            }
        }
        if r.pos() != nbits {
            return Err(format!("consumed {} of {} bits", r.pos(), nbits));
        }
        Ok(())
    }
}
