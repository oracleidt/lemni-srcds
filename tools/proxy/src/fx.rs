use bitbuf::BitWriter;
use proto::msg::Msg;
use proto::sound::{self, SoundInfo};
use sendtable::Registry;

pub struct Fx {
    pub sounds: bool,
    pub reg: Option<Registry>,
    pub verbose: bool,
    pub snd_msgs: usize,
    pub snd_entries: usize,
    pub snd_exact_ok: usize,
    pub snd_semantic_ok: usize,
    pub snd_fail: Vec<String>,
    pub te_msgs: usize,
    pub te_entries: usize,
    pub te_exact_ok: usize,
    pub te_semantic_ok: usize,
    pub te_fail: Vec<String>,
    pub te_classes: std::collections::BTreeMap<String, usize>,
}

impl Fx {
    pub fn new(opts: &[String]) -> Self {
        let sounds = opts.iter().any(|o| o == "--sounds");
        let verbose = opts.iter().any(|o| o == "--fx-verbose");
        let reg = opts.iter().position(|o| o == "--tempents").map(|i| {
            let path = opts.get(i + 1).filter(|p| !p.starts_with("--")).cloned().unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/sendtables.json").to_string());
            Registry::load_json(&std::fs::read_to_string(&path).expect("read sendtables")).expect("parse sendtables")
        });
        Fx {
            sounds,
            reg,
            verbose,
            snd_msgs: 0,
            snd_entries: 0,
            snd_exact_ok: 0,
            snd_semantic_ok: 0,
            snd_fail: Vec::new(),
            te_msgs: 0,
            te_entries: 0,
            te_exact_ok: 0,
            te_semantic_ok: 0,
            te_fail: Vec::new(),
            te_classes: Default::default(),
        }
    }

    pub fn active(&self) -> bool {
        self.sounds || self.reg.is_some()
    }

    pub fn feed(&mut self, idx: usize, label: &str, m: &Msg) {
        if self.sounds {
            self.feed_sound(idx, label, m);
        }
        if self.reg.is_some() {
            self.feed_te(idx, label, m);
        }
    }

    fn feed_sound(&mut self, idx: usize, label: &str, m: &Msg) {
        let Msg::Sounds { reliable, num_sounds, data } = m else { return };
        self.snd_msgs += 1;
        let list = match sound::decode_msg(m).unwrap() {
            Ok(l) => l,
            Err(e) => {
                self.snd_fail.push(format!("#{idx} {label} decode: {e}"));
                return;
            }
        };
        self.snd_entries += list.len();
        let mut w = BitWriter::new();
        sound::write_sounds_exact(&list, &mut w);
        if w.bits_written() == data.bits && w.as_bytes() == &data.data[..] {
            self.snd_exact_ok += 1;
        } else {
            self.snd_fail.push(format!("#{idx} {label} exact re-encode {} vs {} bits", w.bits_written(), data.bits));
        }
        let infos: Vec<SoundInfo> = list.iter().map(|d| d.info.clone()).collect();
        let sem = if *reliable { sound::reliable_msg(&infos[0]) } else { sound::unreliable_msg(&infos) };
        if &sem == m {
            self.snd_semantic_ok += 1;
        } else {
            self.snd_fail.push(format!("#{idx} {label} semantic re-encode differs"));
        }
        if self.verbose {
            println!("#{idx} {label} svc_Sounds reliable={reliable} num={num_sounds} bits={} data={}", data.bits, hex(&data.data));
            for d in &list {
                println!("    fields={:#06x} {:?}", d.fields, d.info);
            }
        }
    }

    fn feed_te(&mut self, idx: usize, label: &str, m: &Msg) {
        let Msg::TempEntities { num, data } = m else { return };
        let reg = self.reg.as_ref().unwrap();
        self.te_msgs += 1;
        let list = match tempent::decode_msg(reg, m).unwrap() {
            Ok(l) => l,
            Err(e) => {
                self.te_fail.push(format!("#{idx} {label} decode: {e}"));
                return;
            }
        };
        self.te_entries += list.len();
        for e in &list {
            *self.te_classes.entry(reg.classes[e.class].name.clone()).or_default() += 1;
        }
        let mut w = BitWriter::new();
        tempent::write_exact(reg, &list, &mut w);
        if w.bits_written() == data.bits && w.as_bytes() == &data.data[..] {
            self.te_exact_ok += 1;
        } else {
            self.te_fail.push(format!("#{idx} {label} exact re-encode {} vs {} bits", w.bits_written(), data.bits));
        }
        let states: Vec<tempent::TempEnt> = list.iter().map(|e| e.state.clone()).collect();
        let sem = tempent::unreliable_msg(reg, &states);
        let sem = if *num == 0 { if let Msg::TempEntities { data, .. } = sem { Msg::TempEntities { num: 0, data } } else { sem } } else { sem };
        if &sem == m {
            self.te_semantic_ok += 1;
        } else {
            self.te_fail.push(format!("#{idx} {label} semantic re-encode differs"));
        }
        if self.verbose {
            println!("#{idx} {label} svc_TempEntities num={num} bits={} data={}", data.bits, hex(&data.data));
            for e in &list {
                let c = &reg.classes[e.class];
                let props: Vec<String> = e.props.iter().map(|(i, v)| format!("{}={:?}", c.flat[*i].name, v)).collect();
                println!("    delay={:?} new_class={} {} [{}]", e.delay_wire, e.new_class, c.name, props.join(", "));
            }
        }
    }

    pub fn report(&self) {
        if self.sounds {
            println!("--- svc_Sounds ---");
            println!("msgs {} entries {} exact_ok {} semantic_ok {}", self.snd_msgs, self.snd_entries, self.snd_exact_ok, self.snd_semantic_ok);
            for f in self.snd_fail.iter().take(20) {
                println!("  {f}");
            }
        }
        if self.reg.is_some() {
            println!("--- svc_TempEntities ---");
            println!("msgs {} entries {} exact_ok {} semantic_ok {}", self.te_msgs, self.te_entries, self.te_exact_ok, self.te_semantic_ok);
            for (c, n) in &self.te_classes {
                println!("  {c:<28} {n}");
            }
            for f in self.te_fail.iter().take(20) {
                println!("  {f}");
            }
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
