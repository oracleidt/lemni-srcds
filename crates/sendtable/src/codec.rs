use crate::{flags, Prop, PropType};
use bitbuf::{BitReader, BitWriter, CoordMpKind, NORMAL_RESOLUTION};
use std::sync::Arc;

pub const DT_MAX_STRING_BITS: u32 = 9;
pub const DT_MAX_STRING_BUFFERSIZE: usize = 1 << DT_MAX_STRING_BITS;
pub const SERIAL_NUMBER_BITS: u32 = 10;

pub const GMODTABLE_KEY_BITS: u32 = 12;
pub const GMODTABLE_TYPE_BITS: u32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum NwValue {
    Float(f32),
    Int(i32),
    Bool(bool),
    Vector([f32; 3]),
    Angle([f32; 3]),
    Entity(u32),
    String(Vec<u8>),
}

impl NwValue {
    pub fn type_id(&self) -> u32 {
        match self {
            NwValue::Float(_) => 1,
            NwValue::Int(_) => 2,
            NwValue::Bool(_) => 3,
            NwValue::Vector(_) => 4,
            NwValue::Angle(_) => 5,
            NwValue::Entity(_) => 6,
            NwValue::String(_) => 7,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i32),
    Float(f32),
    Vector([f32; 3]),
    VectorXY([f32; 2]),
    String(Box<Vec<u8>>),
    Array(Arc<Vec<Value>>),
    GmodTable(Box<Vec<(u16, NwValue)>>),
}

fn encode_gmod_table(entries: &[(u16, NwValue)], w: &mut BitWriter) {
    let n = entries.len().min((1 << GMODTABLE_KEY_BITS) - 1);
    w.write_ubits(n as u32, GMODTABLE_KEY_BITS);
    w.write_bit(false);
    for (k, v) in entries.iter().take(n) {
        w.write_ubits(*k as u32, GMODTABLE_KEY_BITS);
        w.write_ubits(v.type_id(), GMODTABLE_TYPE_BITS);
        match v {
            NwValue::Float(f) => w.write_f32(*f),
            NwValue::Int(i) => w.write_i32(*i),
            NwValue::Bool(b) => w.write_bit(*b),
            NwValue::Vector(v) | NwValue::Angle(v) => {
                w.write_f32(v[0]);
                w.write_f32(v[1]);
                w.write_f32(v[2]);
            }
            NwValue::Entity(h) => w.write_ubits(*h & 0x7f_ffff, 23),
            NwValue::String(s) => {
                let l = s.len().min(511);
                w.write_ubits(l as u32, 9);
                w.write_bytes(&s[..l]);
            }
        }
    }
}

fn decode_gmod_table(r: &mut BitReader) -> bitbuf::Result<Value> {
    let n = r.read_ubits(GMODTABLE_KEY_BITS)? as usize;
    let _flag = r.read_bit()?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let k = r.read_ubits(GMODTABLE_KEY_BITS)? as u16;
        let t = r.read_ubits(GMODTABLE_TYPE_BITS)?;
        let v = match t {
            1 => NwValue::Float(r.read_f32()?),
            2 => NwValue::Int(r.read_i32()?),
            3 => NwValue::Bool(r.read_bit()?),
            4 => NwValue::Vector([r.read_f32()?, r.read_f32()?, r.read_f32()?]),
            5 => NwValue::Angle([r.read_f32()?, r.read_f32()?, r.read_f32()?]),
            6 => NwValue::Entity(r.read_ubits(23)?),
            _ => {
                let l = r.read_ubits(9)? as usize;
                NwValue::String(r.read_bytes(l)?)
            }
        };
        out.push((k, v));
    }
    Ok(Value::GmodTable(Box::new(out)))
}

impl Value {
    pub fn zero(p: &Prop) -> Value {
        match p.kind {
            PropType::Int => Value::Int(0),
            PropType::Float => Value::Float(0.0),
            PropType::Vector => Value::Vector([0.0; 3]),
            PropType::VectorXY => Value::VectorXY([0.0; 2]),
            PropType::String => Value::String(Box::new(Vec::new())),
            PropType::Array => Value::Array(Arc::new(Vec::new())),
            PropType::GmodTable => Value::GmodTable(Box::new(Vec::new())),
            PropType::DataTable => Value::Int(0),
        }
    }
}

fn coord_mp_kind(f: u32) -> Option<CoordMpKind> {
    if f & flags::COORD_MP_INTEGRAL != 0 {
        Some(CoordMpKind::Integral)
    } else if f & flags::COORD_MP_LOWPRECISION != 0 {
        Some(CoordMpKind::LowPrecision)
    } else if f & flags::COORD_MP != 0 {
        Some(CoordMpKind::Normal)
    } else {
        None
    }
}

fn encode_float(p: &Prop, v: f32, w: &mut BitWriter) {
    let f = p.flags;
    if f & flags::COORD != 0 {
        w.write_bit_coord(v);
    } else if let Some(k) = coord_mp_kind(f) {
        w.write_bit_coord_mp(v, k);
    } else if f & flags::NORMAL != 0 {
        w.write_bit_normal(v);
    } else if f & flags::NOSCALE != 0 {
        w.write_f32(v);
    } else {
        let bits = p.bits;
        let max = if bits >= 32 { u32::MAX } else { (1u32 << bits) - 1 };
        let v = if p.low == 0.0 && p.high > 359.0 && p.high <= 360.0 && v.is_finite() { v.rem_euclid(360.0) } else { v };
        let u = if v < p.low {
            0
        } else if v > p.high {
            max
        } else {
            let range = (v - p.low) * p.high_low_mul;
            if bits <= 22 {
                (range + 0.5).floor().max(0.0) as u32
            } else {
                (range as f64).round().max(0.0) as u32
            }
        };
        w.write_ubits(u.min(max), bits);
    }
}

fn decode_float(p: &Prop, r: &mut BitReader) -> bitbuf::Result<f32> {
    let f = p.flags;
    if f & flags::COORD != 0 {
        r.read_bit_coord()
    } else if let Some(k) = coord_mp_kind(f) {
        r.read_bit_coord_mp(k)
    } else if f & flags::NORMAL != 0 {
        r.read_bit_normal()
    } else if f & flags::NOSCALE != 0 {
        r.read_f32()
    } else {
        let bits = p.bits;
        let u = r.read_ubits(bits)?;
        let max = if bits >= 32 { u32::MAX as f64 } else { ((1u64 << bits) - 1) as f64 };
        let frac = u as f64 / max;
        Ok((p.low as f64 + (p.high as f64 - p.low as f64) * frac) as f32)
    }
}

pub fn encode(p: &Prop, v: &Value, w: &mut BitWriter) {
    match (p.kind, v) {
        (PropType::Int, Value::Int(i)) => {
            if p.has(flags::VARINT) {
                if p.has(flags::UNSIGNED) {
                    w.write_varint32(*i as u32);
                } else {
                    w.write_signed_varint32(*i);
                }
            } else if p.has(flags::UNSIGNED) {
                w.write_ubits(*i as u32, p.bits);
            } else {
                w.write_sbits(*i, p.bits);
            }
        }
        (PropType::Float, Value::Float(f)) => encode_float(p, *f, w),
        (PropType::Vector, Value::Vector(v)) => {
            encode_float(p, v[0], w);
            encode_float(p, v[1], w);
            if p.has(flags::NORMAL) {
                w.write_bit(v[2] <= -NORMAL_RESOLUTION);
            } else {
                encode_float(p, v[2], w);
            }
        }
        (PropType::VectorXY, Value::VectorXY(v)) => {
            encode_float(p, v[0], w);
            encode_float(p, v[1], w);
        }
        (PropType::String, Value::String(s)) => {
            let n = s.len().min(DT_MAX_STRING_BUFFERSIZE - 1);
            w.write_ubits(n as u32, DT_MAX_STRING_BITS);
            w.write_bytes(&s[..n]);
        }
        (PropType::Array, Value::Array(items)) => {
            let n = items.len().min(p.elements as usize);
            w.write_ubits(n as u32, p.array_length_bits());
            if let Some(e) = &p.array_elem {
                for it in &items[..n] {
                    encode(e, it, w);
                }
            }
        }
        (PropType::GmodTable, Value::GmodTable(entries)) => encode_gmod_table(entries, w),
        _ => encode(p, &Value::zero(p), w),
    }
}

pub fn decode(p: &Prop, r: &mut BitReader) -> bitbuf::Result<Value> {
    Ok(match p.kind {
        PropType::Int => {
            if p.has(flags::VARINT) {
                if p.has(flags::UNSIGNED) {
                    Value::Int(r.read_varint32()? as i32)
                } else {
                    Value::Int(r.read_signed_varint32()?)
                }
            } else if p.has(flags::UNSIGNED) {
                Value::Int(r.read_ubits(p.bits)? as i32)
            } else {
                Value::Int(r.read_sbits(p.bits)?)
            }
        }
        PropType::Float => Value::Float(decode_float(p, r)?),
        PropType::Vector => {
            let x = decode_float(p, r)?;
            let y = decode_float(p, r)?;
            let z = if p.has(flags::NORMAL) {
                let neg = r.read_bit()?;
                let s = x * x + y * y;
                let z = if s < 1.0 { (1.0 - s).sqrt() } else { 0.0 };
                if neg {
                    -z
                } else {
                    z
                }
            } else {
                decode_float(p, r)?
            };
            Value::Vector([x, y, z])
        }
        PropType::VectorXY => Value::VectorXY([decode_float(p, r)?, decode_float(p, r)?]),
        PropType::String => {
            let n = r.read_ubits(DT_MAX_STRING_BITS)? as usize;
            Value::String(Box::new(r.read_bytes(n)?))
        }
        PropType::Array => {
            let n = r.read_ubits(p.array_length_bits())? as usize;
            let mut v = Vec::with_capacity(n);
            if let Some(e) = &p.array_elem {
                for _ in 0..n {
                    v.push(decode(e, r)?);
                }
            }
            Value::Array(Arc::new(v))
        }
        PropType::GmodTable => decode_gmod_table(r)?,
        PropType::DataTable => Value::Int(0),
    })
}

pub fn skip(p: &Prop, r: &mut BitReader) -> bitbuf::Result<()> {
    decode(p, r).map(|_| ())
}

pub struct DeltaWriter<'a> {
    w: &'a mut BitWriter,
    last: i32,
}

impl<'a> DeltaWriter<'a> {
    pub fn new(w: &'a mut BitWriter) -> Self {
        Self { w, last: -1 }
    }
    pub fn write(&mut self, index: usize, p: &Prop, v: &Value) {
        let diff = index as i32 - self.last;
        self.last = index as i32;
        self.w.write_bit(true);
        self.w.write_ubitvar((diff - 1) as u32);
        encode(p, v, self.w);
    }
    pub fn finish(self) {
        self.w.write_bit(false);
    }
}

pub fn read_props(r: &mut BitReader, flat: &[std::sync::Arc<Prop>], mut sink: impl FnMut(usize, Value)) -> bitbuf::Result<usize> {
    let mut last: i32 = -1;
    let mut n = 0;
    while r.read_bit()? {
        let diff = r.read_ubitvar()? as i32;
        let idx = last + diff + 1;
        last = idx;
        let p = flat.get(idx as usize).ok_or(bitbuf::BitError::Overflow { pos: r.pos(), want: 0, len: idx as usize })?;
        sink(idx as usize, decode(p, r)?);
        n += 1;
    }
    Ok(n)
}

pub fn write_props(w: &mut BitWriter, flat: &[std::sync::Arc<Prop>], values: &[(usize, &Value)]) {
    let mut d = DeltaWriter::new(w);
    for (i, v) in values {
        d.write(*i, &flat[*i], v);
    }
    d.finish();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateKind {
    EnterPvs,
    LeavePvs,
    Delete,
    Delta,
}

pub fn write_entity_header(w: &mut BitWriter, header_base: &mut i32, ent: u32, kind: UpdateKind) {
    let offset = ent as i32 - *header_base - 1;
    w.write_ubitvar(offset as u32);
    match kind {
        UpdateKind::LeavePvs => {
            w.write_bit(true);
            w.write_bit(false);
        }
        UpdateKind::Delete => {
            w.write_bit(true);
            w.write_bit(true);
        }
        UpdateKind::EnterPvs => {
            w.write_bit(false);
            w.write_bit(true);
        }
        UpdateKind::Delta => {
            w.write_bit(false);
            w.write_bit(false);
        }
    }
    *header_base = ent as i32;
}

pub fn read_entity_header(r: &mut BitReader, header_base: &mut i32) -> bitbuf::Result<(u32, UpdateKind)> {
    let ent = *header_base + 1 + r.read_ubitvar()? as i32;
    *header_base = ent;
    let kind = if !r.read_bit()? {
        if r.read_bit()? {
            UpdateKind::EnterPvs
        } else {
            UpdateKind::Delta
        }
    } else if r.read_bit()? {
        UpdateKind::Delete
    } else {
        UpdateKind::LeavePvs
    };
    Ok((ent as u32, kind))
}

