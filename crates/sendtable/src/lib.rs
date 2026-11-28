mod codec;
mod flatten;

pub use codec::*;
pub use flatten::*;

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;

pub mod flags {
    pub const UNSIGNED: u32 = 1 << 0;
    pub const COORD: u32 = 1 << 1;
    pub const NOSCALE: u32 = 1 << 2;
    pub const ROUNDDOWN: u32 = 1 << 3;
    pub const ROUNDUP: u32 = 1 << 4;
    pub const NORMAL: u32 = 1 << 5;
    pub const VARINT: u32 = NORMAL;
    pub const EXCLUDE: u32 = 1 << 6;
    pub const XYZE: u32 = 1 << 7;
    pub const INSIDEARRAY: u32 = 1 << 8;
    pub const PROXY_ALWAYS_YES: u32 = 1 << 9;
    pub const CHANGES_OFTEN: u32 = 1 << 10;
    pub const IS_A_VECTOR_ELEM: u32 = 1 << 11;
    pub const COLLAPSIBLE: u32 = 1 << 12;
    pub const COORD_MP: u32 = 1 << 13;
    pub const COORD_MP_LOWPRECISION: u32 = 1 << 14;
    pub const COORD_MP_INTEGRAL: u32 = 1 << 15;
    pub const ENCODED_AGAINST_TICKCOUNT: u32 = 1 << 16;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropType {
    Int,
    Float,
    Vector,
    VectorXY,
    String,
    Array,
    DataTable,
    GmodTable,
}

impl PropType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::Int,
            1 => Self::Float,
            2 => Self::Vector,
            3 => Self::VectorXY,
            4 => Self::String,
            5 => Self::Array,
            6 => Self::DataTable,
            7 => Self::GmodTable,
            _ => return None,
        })
    }
    pub fn as_i32(self) -> i32 {
        match self {
            Self::Int => 0,
            Self::Float => 1,
            Self::Vector => 2,
            Self::VectorXY => 3,
            Self::String => 4,
            Self::Array => 5,
            Self::DataTable => 6,
            Self::GmodTable => 7,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawProp {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: i32,
    pub flags: u32,
    pub bits: i32,
    pub low: f32,
    pub high: f32,
    pub elements: i32,
    #[serde(default)]
    pub exclude: Option<String>,
    #[serde(default)]
    pub table: Option<String>,
    #[serde(default)]
    pub high_low_mul: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawClass {
    pub name: String,
    pub class_id: i32,
    pub table: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawDump {
    pub classes: Vec<RawClass>,
    pub tables: BTreeMap<String, Vec<RawProp>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Exclusive {
    #[default]
    All,
    OwnerOnly,
    OthersOnly,
}

#[derive(Debug, Clone)]
pub struct Prop {
    pub exclusive: Exclusive,
    pub name: String,
    pub kind: PropType,
    pub flags: u32,
    pub bits: u32,
    pub low: f32,
    pub high: f32,
    pub high_low_mul: f32,
    pub elements: u32,
    pub array_elem: Option<Arc<Prop>>,
}

impl Prop {
    pub fn has(&self, f: u32) -> bool {
        self.flags & f != 0
    }
    pub fn array_length_bits(&self) -> u32 {
        (32 - self.elements.max(1).leading_zeros()).max(1)
    }
}

pub struct ServerClassDef {
    pub name: String,
    pub class_id: u32,
    pub table: String,
    pub flat: Vec<Arc<Prop>>,
    pub index: rustc_hash::FxHashMap<String, usize>,
    pub all_index: rustc_hash::FxHashMap<String, Vec<usize>>,
}

pub struct Registry {
    pub raw: RawDump,
    pub classes: Vec<ServerClassDef>,
    pub by_name: std::collections::HashMap<String, usize>,
    pub by_table: std::collections::HashMap<String, usize>,
}

impl Registry {
    pub fn load_json(text: &str) -> Result<Self, serde_json::Error> {
        let raw: RawDump = serde_json::from_str(text)?;
        Ok(Self::from_raw(raw))
    }

    pub fn from_raw(raw: RawDump) -> Self {
        let mut classes: Vec<ServerClassDef> = raw
            .classes
            .iter()
            .map(|c| {
                let flat = flatten_table(&raw, &c.table);
                let index = flat.iter().enumerate().map(|(i, p)| (p.name.clone(), i)).collect();
                let mut all_index: rustc_hash::FxHashMap<String, Vec<usize>> = rustc_hash::FxHashMap::default();
                for (i, p) in flat.iter().enumerate() {
                    all_index.entry(p.name.clone()).or_default().push(i);
                }
                ServerClassDef { name: c.name.clone(), class_id: c.class_id as u32, table: c.table.clone(), flat, index, all_index }
            })
            .collect();
        classes.sort_by_key(|c| c.class_id);
        let by_name = classes.iter().enumerate().map(|(i, c)| (c.name.clone(), i)).collect();
        let by_table = classes.iter().enumerate().map(|(i, c)| (c.table.clone(), i)).collect();
        Self { raw, classes, by_name, by_table }
    }

    pub fn class_bits(&self) -> u32 {
        let n = self.classes.len().max(1) as u32;
        (31 - n.leading_zeros()) + 1
    }

    pub fn crc(&self) -> u32 {
        let mut h = crc32fast::Hasher::new();
        for c in &self.classes {
            crc_table(&mut h, &self.raw, &c.table);
        }
        h.finalize()
    }
}

fn crc_table(h: &mut crc32fast::Hasher, raw: &RawDump, name: &str) {
    let props = &raw.tables[name];
    h.update(name.as_bytes());
    h.update(&(props.len() as i32).to_le_bytes());
    for p in props {
        h.update(&p.kind.to_le_bytes());
        h.update(p.name.as_bytes());
        h.update(&(p.flags as i32).to_le_bytes());
        if p.kind == 6 {
            h.update(p.table.as_deref().unwrap_or("").as_bytes());
        } else if p.flags & flags::EXCLUDE != 0 && p.exclude.is_some() {
            h.update(p.exclude.as_deref().unwrap().as_bytes());
        } else if p.kind == 5 {
            h.update(&p.elements.to_le_bytes());
        } else {
            h.update(&p.low.to_le_bytes());
            h.update(&p.high.to_le_bytes());
            h.update(&p.bits.to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg() -> Registry {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/sendtables.json");
        Registry::load_json(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    #[test]
    fn crc_matches_stock_client() {
        let r = reg();
        assert_eq!(r.classes.len(), 250);
        assert_eq!(r.class_bits(), 8);
        assert_eq!(r.crc(), 0x546b_7a01);
    }

    #[test]
    fn flatten_player_has_sane_props() {
        let r = reg();
        let c = &r.classes[r.by_name["CGMOD_Player"]];
        assert!(c.flat.len() > 100);
        assert!(c.flat.len() < 1500);
        assert!(c.index.contains_key("m_vecOrigin") || c.index.contains_key("m_vecOrigin[2]") || c.flat.iter().any(|p| p.name.contains("Origin")));
    }

    #[test]
    fn roundtrip_all_props_of_every_class() {
        let r = reg();
        for c in &r.classes {
            let mut w = bitbuf::BitWriter::new();
            let vals: Vec<Value> = c.flat.iter().map(|p| Value::zero(p)).collect();
            let list: Vec<(usize, &Value)> = vals.iter().enumerate().collect();
            write_props(&mut w, &c.flat, &list);
            let bytes = w.as_bytes().to_vec();
            let mut rd = bitbuf::BitReader::with_bits(&bytes, w.bits_written());
            let n = read_props(&mut rd, &c.flat, |_, _| {}).unwrap();
            assert_eq!(n, c.flat.len(), "{}", c.name);
            assert_eq!(rd.pos(), w.bits_written());
        }
    }
}
