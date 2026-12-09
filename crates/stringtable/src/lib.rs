use bitbuf::{BitReader, BitWriter};
use proto::lzss;
use proto::msg::{Bits, CreateStringTable, Msg};
use std::collections::HashMap;

pub const SUBSTRING_BITS: u32 = 5;
pub const MAX_HISTORY: usize = 32;
pub const MAX_USERDATA_BITS: u32 = 19;
pub const MAX_USERDATA_SIZE: usize = 1 << MAX_USERDATA_BITS;
pub const MAX_STRING_LEN: usize = 1024;
pub const MAX_TABLES: usize = 32;

#[derive(Debug, thiserror::Error)]
pub enum TableError {
    #[error("bits: {0}")]
    Bits(#[from] bitbuf::BitError),
    #[error("table full")]
    Full,
    #[error("bad index {0}")]
    Index(usize),
    #[error("decompression failed")]
    Decompress,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub string: String,
    pub userdata: Option<Vec<u8>>,
}

#[derive(Debug, Clone)]
pub struct StringTable {
    pub id: usize,
    pub name: String,
    pub max_entries_log2: u32,
    pub userdata_fixed: Option<(u32, u32)>,
    pub filenames: bool,
    pub entries: Vec<Entry>,
    lookup: HashMap<String, usize>,
    changed_tick: Vec<u64>,
    pub last_changed: u64,
}

impl StringTable {
    pub fn new(id: usize, name: &str, max_entries: usize, userdata_fixed: Option<(u32, u32)>) -> Self {
        let log2 = (max_entries.max(1) as u32).next_power_of_two().trailing_zeros();
        Self {
            id,
            name: name.to_string(),
            max_entries_log2: log2,
            userdata_fixed,
            filenames: false,
            entries: Vec::new(),
            lookup: HashMap::new(),
            changed_tick: Vec::new(),
            last_changed: 0,
        }
    }

    pub fn truncate(&mut self, n: usize) {
        if n >= self.entries.len() {
            return;
        }
        self.entries.truncate(n);
        self.changed_tick.truncate(n);
        self.lookup.retain(|_, v| *v < n);
    }

    pub fn max_entries(&self) -> usize {
        1 << self.max_entries_log2
    }

    pub fn entry_bits(&self) -> u32 {
        self.max_entries_log2
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn find(&self, s: &str) -> Option<usize> {
        self.lookup.get(&key(s, self.filenames)).copied()
    }

    pub fn get(&self, i: usize) -> Option<&Entry> {
        self.entries.get(i)
    }

    pub fn add(&mut self, s: &str, userdata: Option<Vec<u8>>, tick: u64) -> Result<usize, TableError> {
        if let Some(i) = self.find(s) {
            if userdata.is_some() && self.entries[i].userdata != userdata {
                self.entries[i].userdata = userdata;
                self.changed_tick[i] = tick;
                self.last_changed = tick;
            }
            return Ok(i);
        }
        if self.entries.len() >= self.max_entries() {
            return Err(TableError::Full);
        }
        let i = self.entries.len();
        self.lookup.insert(key(s, self.filenames), i);
        self.entries.push(Entry { string: s.to_string(), userdata });
        self.changed_tick.push(tick);
        self.last_changed = tick;
        Ok(i)
    }

    pub fn set_userdata(&mut self, i: usize, userdata: Option<Vec<u8>>, tick: u64) -> Result<(), TableError> {
        let e = self.entries.get_mut(i).ok_or(TableError::Index(i))?;
        if e.userdata != userdata {
            e.userdata = userdata;
            self.changed_tick[i] = tick;
            self.last_changed = tick;
        }
        Ok(())
    }

    pub fn changed_since(&self, tick: u64) -> Vec<usize> {
        if self.last_changed <= tick {
            return Vec::new();
        }
        (0..self.entries.len()).filter(|&i| self.changed_tick[i] > tick).collect()
    }

    pub fn parse_update(&mut self, r: &mut BitReader, count: usize) -> Result<(), TableError> {
        let mut history: Vec<String> = Vec::with_capacity(MAX_HISTORY);
        let mut index: i64 = -1;
        let bits = self.entry_bits();
        for _ in 0..count {
            index += 1;
            if !r.read_bit()? {
                index = r.read_ubits(bits)? as i64;
            }
            let idx = index as usize;
            if idx >= self.max_entries() {
                return Err(TableError::Index(idx));
            }
            let string = if r.read_bit()? {
                if r.read_bit()? {
                    let h = r.read_ubits(5)? as usize;
                    let n = r.read_ubits(SUBSTRING_BITS)? as usize;
                    let base = history.get(h).cloned().unwrap_or_default();
                    let mut s: String = base.chars().take(n).collect();
                    s.push_str(&r.read_cstr(MAX_STRING_LEN)?);
                    Some(s)
                } else {
                    Some(r.read_cstr(MAX_STRING_LEN)?)
                }
            } else {
                None
            };
            let userdata = if r.read_bit()? {
                match self.userdata_fixed {
                    Some((_, nbits)) => Some(r.read_bits_vec(nbits as usize)?),
                    None => {
                        let n = r.read_ubits(MAX_USERDATA_BITS)? as usize;
                        Some(r.read_bytes(n)?)
                    }
                }
            } else {
                None
            };
            let final_string;
            if idx < self.entries.len() {
                if let Some(s) = string {
                    if s != self.entries[idx].string {
                        self.lookup.remove(&key(&self.entries[idx].string, self.filenames));
                        self.lookup.insert(key(&s, self.filenames), idx);
                        self.entries[idx].string = s;
                    }
                }
                self.entries[idx].userdata = userdata;
                final_string = self.entries[idx].string.clone();
            } else {
                while self.entries.len() < idx {
                    let n = self.entries.len();
                    self.entries.push(Entry { string: String::new(), userdata: None });
                    self.changed_tick.push(0);
                    let _ = n;
                }
                let s = string.unwrap_or_default();
                self.lookup.insert(key(&s, self.filenames), idx);
                self.entries.push(Entry { string: s.clone(), userdata });
                self.changed_tick.push(0);
                final_string = s;
            }
            if history.len() >= MAX_HISTORY {
                history.remove(0);
            }
            history.push(final_string);
        }
        Ok(())
    }

    pub fn write_update(&self, w: &mut BitWriter, indices: &[usize]) {
        let mut history: Vec<&str> = Vec::with_capacity(MAX_HISTORY);
        let mut last: i64 = -1;
        let bits = self.entry_bits();
        for &i in indices {
            let e = &self.entries[i];
            if i as i64 == last + 1 {
                w.write_bit(true);
            } else {
                w.write_bit(false);
                w.write_ubits(i as u32, bits);
            }
            last = i as i64;
            w.write_bit(true);
            let mut best: Option<(usize, usize)> = None;
            for (hi, h) in history.iter().enumerate() {
                let common = h.bytes().zip(e.string.bytes()).take_while(|(a, b)| a == b).count().min((1 << SUBSTRING_BITS) - 1);
                if common >= 3 && best.is_none_or(|(_, c)| common > c) {
                    best = Some((hi, common));
                }
            }
            match best {
                Some((hi, n)) => {
                    w.write_bit(true);
                    w.write_ubits(hi as u32, 5);
                    w.write_ubits(n as u32, SUBSTRING_BITS);
                    w.write_cstr(&e.string[n..]);
                }
                None => {
                    w.write_bit(false);
                    w.write_cstr(&e.string);
                }
            }
            match (&e.userdata, self.userdata_fixed) {
                (Some(d), Some((_, nbits))) => {
                    w.write_bit(true);
                    w.write_bits_from(d, nbits as usize);
                }
                (Some(d), None) => {
                    w.write_bit(true);
                    let n = d.len().min(MAX_USERDATA_SIZE - 1);
                    w.write_ubits(n as u32, MAX_USERDATA_BITS);
                    w.write_bytes(&d[..n]);
                }
                (None, _) => w.write_bit(false),
            }
            if history.len() >= MAX_HISTORY {
                history.remove(0);
            }
            history.push(&e.string);
        }
    }

    pub fn create_message(&self) -> Msg {
        let all: Vec<usize> = (0..self.entries.len()).collect();
        let mut w = BitWriter::with_capacity(4096);
        self.write_update(&mut w, &all);
        let raw_bits = w.bits_written();
        let raw = w.into_bytes();
        let (data, compressed) = if raw.len() > 512 {
            match lzss::compress(&raw) {
                Some(c) => {
                    let mut b = BitWriter::new();
                    b.write_u32(raw.len() as u32);
                    b.write_u32(c.len() as u32);
                    b.write_bytes(&c);
                    (Bits::from_writer(&b), true)
                }
                None => (Bits { data: raw, bits: raw_bits }, false),
            }
        } else {
            (Bits { data: raw, bits: raw_bits }, false)
        };
        Msg::CreateStringTable(Box::new(CreateStringTable {
            filenames: self.filenames,
            name: self.name.clone(),
            max_entries_log2: self.max_entries_log2,
            num_entries: self.entries.len() as u32,
            userdata_fixed: self.userdata_fixed,
            compressed,
            data,
        }))
    }

    pub fn update_message(&self, indices: &[usize]) -> Option<Msg> {
        if indices.is_empty() {
            return None;
        }
        let mut w = BitWriter::new();
        self.write_update(&mut w, indices);
        Some(Msg::UpdateStringTable { table_id: self.id as u32, changed: indices.len() as u32, data: Bits::from_writer(&w) })
    }

    pub fn from_create(id: usize, c: &CreateStringTable) -> Result<Self, TableError> {
        let mut t = StringTable::new(id, &c.name, 1 << c.max_entries_log2, c.userdata_fixed);
        t.filenames = c.filenames;
        let payload;
        let mut r = if c.compressed {
            let mut hr = c.data.reader();
            let usize_ = hr.read_u32()? as usize;
            let csize = hr.read_u32()? as usize;
            let bytes = hr.read_bytes(csize)?;
            payload = if lzss::is_compressed(&bytes) { lzss::decompress(&bytes, usize_.max(1)).map_err(|_| TableError::Decompress)? } else { bytes };
            BitReader::new(&payload)
        } else {
            c.data.reader()
        };
        t.parse_update(&mut r, c.num_entries as usize)?;
        Ok(t)
    }
}

fn key(s: &str, filenames: bool) -> String {
    if filenames {
        s.replace('\\', "/").to_ascii_lowercase()
    } else {
        s.to_string()
    }
}

#[derive(Default)]
pub struct Container {
    pub tables: Vec<StringTable>,
}

impl Container {
    pub fn create(&mut self, name: &str, max_entries: usize, userdata_fixed: Option<(u32, u32)>) -> usize {
        let id = self.tables.len();
        self.tables.push(StringTable::new(id, name, max_entries, userdata_fixed));
        id
    }

    pub fn by_name(&self, name: &str) -> Option<&StringTable> {
        self.tables.iter().find(|t| t.name == name)
    }

    pub fn by_name_mut(&mut self, name: &str) -> Option<&mut StringTable> {
        self.tables.iter_mut().find(|t| t.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_create_and_update() {
        let mut t = StringTable::new(1, "modelprecache", 8192, Some((1, 2)));
        for i in 0..300 {
            t.add(&format!("models/props_c17/oildrum{i:03}.mdl"), Some(vec![1]), 1).unwrap();
        }
        let m = t.create_message();
        let c = match &m {
            Msg::CreateStringTable(c) => c,
            _ => panic!(),
        };
        assert!(c.compressed);
        let back = StringTable::from_create(1, c).unwrap();
        assert_eq!(back.entries.len(), 300);
        assert_eq!(back.entries[123].string, "models/props_c17/oildrum123.mdl");
        assert_eq!(back.entries[5].userdata.as_deref(), Some(&[1u8][..]));
        let mut t2 = StringTable::new(2, "userinfo", 256, None);
        t2.add("a", Some(vec![1, 2, 3]), 1).unwrap();
        t2.add("b", None, 1).unwrap();
        t2.add("c", Some(vec![9; 5000]), 2).unwrap();
        let ch = t2.changed_since(1);
        assert_eq!(ch, vec![2]);
        let up = t2.update_message(&ch).unwrap();
        let mut mirror = StringTable::new(2, "userinfo", 256, None);
        mirror.add("a", Some(vec![1, 2, 3]), 1).unwrap();
        mirror.add("b", None, 1).unwrap();
        if let Msg::UpdateStringTable { changed, data, .. } = up {
            mirror.parse_update(&mut data.reader(), changed as usize).unwrap();
        }
        assert_eq!(mirror.entries[2].userdata.as_ref().unwrap().len(), 5000);
    }
}
