mod helpers;

pub use helpers::*;

use bitbuf::{BitReader, BitWriter};
use proto::msg::{Bits, Msg};
use sendtable::{read_props, DeltaWriter, Prop, Registry, ServerClassDef, Value};
use std::sync::Arc;

pub const MAX_EVENT_DATA_BYTES: usize = 192;
pub const MAX_TEMP_ENTITIES_PER_MSG: usize = 255;
pub const DELAY_BITS: u32 = 8;

#[derive(Debug)]
pub enum TeError {
    Bits(bitbuf::BitError),
    UnknownClass(u32),
    NoPreviousClass,
    TrailingBits { used: usize, total: usize },
}

impl std::fmt::Display for TeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TeError::Bits(e) => write!(f, "bits: {e}"),
            TeError::UnknownClass(c) => write!(f, "unknown temp entity class id {c}"),
            TeError::NoPreviousClass => write!(f, "delta entry without a previous class"),
            TeError::TrailingBits { used, total } => write!(f, "decoded {used} of {total} bits"),
        }
    }
}

impl std::error::Error for TeError {}

impl From<bitbuf::BitError> for TeError {
    fn from(e: bitbuf::BitError) -> Self {
        TeError::Bits(e)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TempEnt {
    pub delay: f32,
    pub class: usize,
    pub values: Vec<Value>,
}

pub fn class_index(reg: &Registry, name: &str) -> Option<usize> {
    reg.by_name.get(name).copied()
}

pub fn class_by_wire_id(reg: &Registry, wire: u32) -> Option<usize> {
    let id = wire.checked_sub(1)?;
    reg.classes.iter().position(|c| c.class_id == id)
}

fn prop_index(c: &ServerClassDef, name: &str) -> Option<usize> {
    c.index.get(name).copied()
}

impl TempEnt {
    pub fn new(reg: &Registry, class_name: &str) -> Option<TempEnt> {
        let class = class_index(reg, class_name)?;
        Some(Self::from_class(reg, class))
    }

    pub fn from_class(reg: &Registry, class: usize) -> TempEnt {
        let values = reg.classes[class].flat.iter().map(|p| Value::zero(p)).collect();
        TempEnt { delay: 0.0, class, values }
    }

    pub fn class_def<'r>(&self, reg: &'r Registry) -> &'r ServerClassDef {
        &reg.classes[self.class]
    }

    pub fn set(&mut self, reg: &Registry, name: &str, v: Value) -> bool {
        match prop_index(&reg.classes[self.class], name) {
            Some(i) => {
                self.values[i] = v;
                true
            }
            None => false,
        }
    }

    pub fn get<'a>(&'a self, reg: &Registry, name: &str) -> Option<&'a Value> {
        prop_index(&reg.classes[self.class], name).map(|i| &self.values[i])
    }

    pub fn with(mut self, reg: &Registry, name: &str, v: Value) -> Self {
        self.set(reg, name, v);
        self
    }

    pub fn set_int(&mut self, reg: &Registry, name: &str, v: i32) -> bool {
        self.set(reg, name, Value::Int(v))
    }

    pub fn set_float(&mut self, reg: &Registry, name: &str, v: f32) -> bool {
        self.set(reg, name, Value::Float(v))
    }

    pub fn set_vector(&mut self, reg: &Registry, name: &str, v: [f32; 3]) -> bool {
        if self.set(reg, name, Value::Vector(v)) {
            return true;
        }
        let mut any = false;
        for (k, c) in v.iter().enumerate() {
            any |= self.set(reg, &format!("{name}[{k}]"), Value::Float(*c));
        }
        any
    }

    pub fn set_string(&mut self, reg: &Registry, name: &str, v: &str) -> bool {
        self.set(reg, name, Value::String(Box::new(v.as_bytes().to_vec())))
    }

    pub fn delay_wire(&self) -> Option<i32> {
        if self.delay == 0.0 {
            None
        } else {
            Some((100.0f64 * self.delay as f64) as i32)
        }
    }
}

fn prop_bits(p: &Prop, v: &Value) -> (Vec<u8>, usize) {
    let mut w = BitWriter::new();
    sendtable::encode(p, v, &mut w);
    let n = w.bits_written();
    (w.into_bytes(), n)
}

pub fn event_data_bits(reg: &Registry, te: &TempEnt) -> usize {
    let flat = &reg.classes[te.class].flat;
    let mut w = BitWriter::new();
    let mut d = DeltaWriter::new(&mut w);
    for (i, p) in flat.iter().enumerate() {
        d.write(i, p, &te.values[i]);
    }
    d.finish();
    w.bits_written()
}

fn value_is_zero(v: &Value) -> bool {
    match v {
        Value::Int(i) => *i == 0,
        Value::Float(f) => *f == 0.0,
        Value::Vector(a) => a.iter().all(|c| *c == 0.0),
        Value::VectorXY(a) => a.iter().all(|c| *c == 0.0),
        Value::String(s) => s.is_empty(),
        Value::Array(items) => items.iter().all(value_is_zero),
        Value::GmodTable(t) => t.is_empty(),
    }
}

pub fn is_encoded_zero(p: &Prop, v: &Value) -> bool {
    let (bytes, n) = prop_bits(p, v);
    let mut r = BitReader::with_bits(&bytes, n);
    sendtable::decode(p, &mut r).map(|d| value_is_zero(&d)).unwrap_or(false)
}

pub fn nonzero_props(flat: &[Arc<Prop>], vals: &[Value]) -> Vec<usize> {
    flat.iter().enumerate().filter(|(i, p)| !is_encoded_zero(p, &vals[*i])).map(|(i, _)| i).collect()
}

pub fn changed_props(flat: &[Arc<Prop>], from: &[Value], to: &[Value]) -> Vec<usize> {
    flat.iter().enumerate().filter(|(i, p)| prop_bits(p, &from[*i]) != prop_bits(p, &to[*i])).map(|(i, _)| i).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecodedTempEnt {
    pub delay_wire: Option<i32>,
    pub new_class: bool,
    pub class: usize,
    pub props: Vec<(usize, Value)>,
    pub state: TempEnt,
}

fn write_delay(w: &mut BitWriter, d: Option<i32>) {
    match d {
        Some(v) => {
            w.write_bit(true);
            w.write_sbits(v, DELAY_BITS);
        }
        None => w.write_bit(false),
    }
}

fn write_prop_list(w: &mut BitWriter, flat: &[Arc<Prop>], vals: &[Value], list: &[usize]) {
    let mut d = DeltaWriter::new(w);
    for &i in list {
        d.write(i, &flat[i], &vals[i]);
    }
    d.finish();
}

pub fn write_entries<'a, I: IntoIterator<Item = &'a TempEnt>>(reg: &Registry, ents: I, w: &mut BitWriter) {
    let bits = reg.class_bits();
    let mut prev: Option<&TempEnt> = None;
    for te in ents {
        let flat = &reg.classes[te.class].flat;
        write_delay(w, te.delay_wire());
        match prev {
            Some(p) if p.class == te.class => {
                w.write_bit(false);
                let list = changed_props(flat, &p.values, &te.values);
                write_prop_list(w, flat, &te.values, &list);
            }
            _ => {
                w.write_bit(true);
                w.write_ubits(reg.classes[te.class].class_id + 1, bits);
                let list = nonzero_props(flat, &te.values);
                write_prop_list(w, flat, &te.values, &list);
            }
        }
        prev = Some(te);
    }
}

pub struct SharedTe {
    pub te: TempEnt,
    id: u64,
    full: std::sync::OnceLock<(Vec<u8>, usize)>,
    delta: std::sync::Mutex<Option<(u64, Vec<u8>, usize)>>,
}

impl SharedTe {
    pub fn new(te: TempEnt) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self { te, id: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed), full: std::sync::OnceLock::new(), delta: std::sync::Mutex::new(None) }
    }

    fn full_bits(&self, reg: &Registry) -> &(Vec<u8>, usize) {
        self.full.get_or_init(|| {
            let flat = &reg.classes[self.te.class].flat;
            let mut w = BitWriter::new();
            let list = nonzero_props(flat, &self.te.values);
            write_prop_list(&mut w, flat, &self.te.values, &list);
            (w.as_bytes().to_vec(), w.bits_written())
        })
    }
}

pub fn write_shared<'a, I: IntoIterator<Item = &'a SharedTe>>(reg: &Registry, ents: I, w: &mut BitWriter) {
    let bits = reg.class_bits();
    let mut prev: Option<&SharedTe> = None;
    for s in ents {
        let te = &s.te;
        write_delay(w, te.delay_wire());
        match prev {
            Some(p) if p.te.class == te.class => {
                w.write_bit(false);
                let mut g = s.delta.lock().unwrap_or_else(|e| e.into_inner());
                match g.as_ref() {
                    Some((id, d, n)) if *id == p.id => w.write_bits_from(d, *n),
                    _ => {
                        let flat = &reg.classes[te.class].flat;
                        let mut tw = BitWriter::new();
                        let list = changed_props(flat, &p.te.values, &te.values);
                        write_prop_list(&mut tw, flat, &te.values, &list);
                        let d = tw.as_bytes().to_vec();
                        let n = tw.bits_written();
                        w.write_bits_from(&d, n);
                        *g = Some((p.id, d, n));
                    }
                }
            }
            _ => {
                w.write_bit(true);
                w.write_ubits(reg.classes[te.class].class_id + 1, bits);
                let (d, n) = s.full_bits(reg);
                w.write_bits_from(d, *n);
            }
        }
        prev = Some(s);
    }
}

pub fn write_exact(reg: &Registry, ents: &[DecodedTempEnt], w: &mut BitWriter) {
    let bits = reg.class_bits();
    for e in ents {
        write_delay(w, e.delay_wire);
        let c = &reg.classes[e.class];
        if e.new_class {
            w.write_bit(true);
            w.write_ubits(c.class_id + 1, bits);
        } else {
            w.write_bit(false);
        }
        let mut d = DeltaWriter::new(w);
        for (i, v) in &e.props {
            d.write(*i, &c.flat[*i], v);
        }
        d.finish();
    }
}

pub fn read_entries(reg: &Registry, r: &mut BitReader, count: usize) -> Result<Vec<DecodedTempEnt>, TeError> {
    let bits = reg.class_bits();
    let mut out: Vec<DecodedTempEnt> = Vec::with_capacity(count);
    let mut prev: Option<TempEnt> = None;
    for _ in 0..count {
        let delay_wire = if r.read_bit()? { Some(r.read_sbits(DELAY_BITS)?) } else { None };
        let new_class = r.read_bit()?;
        let mut state = if new_class {
            let wire = r.read_ubits(bits)?;
            let class = class_by_wire_id(reg, wire).ok_or(TeError::UnknownClass(wire))?;
            TempEnt::from_class(reg, class)
        } else {
            prev.clone().ok_or(TeError::NoPreviousClass)?
        };
        state.delay = delay_wire.map(|d| d as f32 / 100.0).unwrap_or(0.0);
        let flat = reg.classes[state.class].flat.clone();
        let mut props = Vec::new();
        read_props(r, &flat, |i, v| {
            state.values[i] = v.clone();
            props.push((i, v));
        })?;
        prev = Some(state.clone());
        out.push(DecodedTempEnt { delay_wire, new_class, class: state.class, props, state });
    }
    Ok(out)
}

pub fn decode_msg(reg: &Registry, m: &Msg) -> Option<Result<Vec<DecodedTempEnt>, TeError>> {
    match m {
        Msg::TempEntities { num, data } => {
            let count = if *num == 0 { 1 } else { *num as usize };
            let mut r = data.reader();
            Some(read_entries(reg, &mut r, count).and_then(|v| if r.pos() == data.bits { Ok(v) } else { Err(TeError::TrailingBits { used: r.pos(), total: data.bits }) }))
        }
        _ => None,
    }
}

pub fn unreliable_msg(reg: &Registry, ents: &[TempEnt]) -> Msg {
    let n = ents.len().min(MAX_TEMP_ENTITIES_PER_MSG);
    let mut w = BitWriter::new();
    write_entries(reg, &ents[..n], &mut w);
    Msg::TempEntities { num: n as u8, data: Bits::from_writer(&w) }
}

pub fn unreliable_msgs(reg: &Registry, ents: &[TempEnt]) -> Vec<Msg> {
    ents.chunks(MAX_TEMP_ENTITIES_PER_MSG).map(|c| unreliable_msg(reg, c)).collect()
}

#[cfg(test)]
mod tests;
