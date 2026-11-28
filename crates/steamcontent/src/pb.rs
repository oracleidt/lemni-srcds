use anyhow::{bail, Result};

#[derive(Default, Clone)]
pub struct Writer {
    pub buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    fn varint_raw(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.buf.push((v as u8) | 0x80);
            v >>= 7;
        }
        self.buf.push(v as u8);
    }

    fn key(&mut self, field: u32, wt: u8) {
        self.varint_raw(((field as u64) << 3) | wt as u64);
    }

    pub fn varint(&mut self, field: u32, v: u64) -> &mut Self {
        self.key(field, 0);
        self.varint_raw(v);
        self
    }

    pub fn int32(&mut self, field: u32, v: i32) -> &mut Self {
        self.varint(field, v as i64 as u64)
    }

    pub fn bool(&mut self, field: u32, v: bool) -> &mut Self {
        self.varint(field, v as u64)
    }

    pub fn fixed64(&mut self, field: u32, v: u64) -> &mut Self {
        self.key(field, 1);
        self.buf.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub fn fixed32(&mut self, field: u32, v: u32) -> &mut Self {
        self.key(field, 5);
        self.buf.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub fn bytes(&mut self, field: u32, v: &[u8]) -> &mut Self {
        self.key(field, 2);
        self.varint_raw(v.len() as u64);
        self.buf.extend_from_slice(v);
        self
    }

    pub fn string(&mut self, field: u32, v: &str) -> &mut Self {
        self.bytes(field, v.as_bytes())
    }

    pub fn message(&mut self, field: u32, m: &Writer) -> &mut Self {
        self.bytes(field, &m.buf)
    }

    pub fn finish(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buf)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Value<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

impl<'a> Value<'a> {
    pub fn u64(&self) -> u64 {
        match *self {
            Value::Varint(v) | Value::Fixed64(v) => v,
            Value::Fixed32(v) => v as u64,
            Value::Bytes(_) => 0,
        }
    }

    pub fn u32(&self) -> u32 {
        self.u64() as u32
    }

    pub fn i32(&self) -> i32 {
        self.u64() as i32
    }

    pub fn bool(&self) -> bool {
        self.u64() != 0
    }

    pub fn bytes(&self) -> &'a [u8] {
        match *self {
            Value::Bytes(b) => b,
            _ => &[],
        }
    }

    pub fn str(&self) -> String {
        String::from_utf8_lossy(self.bytes()).into_owned()
    }

    pub fn f32(&self) -> f32 {
        match *self {
            Value::Fixed32(v) => f32::from_bits(v),
            _ => 0.0,
        }
    }
}

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn varint(&mut self) -> Result<u64> {
        let mut v = 0u64;
        let mut shift = 0;
        loop {
            let Some(&b) = self.data.get(self.pos) else { bail!("truncated varint") };
            self.pos += 1;
            if shift < 64 {
                v |= ((b & 0x7f) as u64) << shift;
            }
            if b & 0x80 == 0 {
                return Ok(v);
            }
            shift += 7;
            if shift > 70 {
                bail!("varint too long");
            }
        }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.pos + n > self.data.len() {
            bail!("truncated field");
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    pub fn next_field(&mut self) -> Result<Option<(u32, Value<'a>)>> {
        if self.pos >= self.data.len() {
            return Ok(None);
        }
        let key = self.varint()?;
        let field = (key >> 3) as u32;
        let v = match key & 7 {
            0 => Value::Varint(self.varint()?),
            1 => Value::Fixed64(u64::from_le_bytes(self.take(8)?.try_into().unwrap())),
            2 => {
                let n = self.varint()? as usize;
                Value::Bytes(self.take(n)?)
            }
            5 => Value::Fixed32(u32::from_le_bytes(self.take(4)?.try_into().unwrap())),
            wt => bail!("unsupported wire type {wt}"),
        };
        Ok(Some((field, v)))
    }
}

pub fn fields(data: &[u8]) -> Result<Vec<(u32, Value<'_>)>> {
    let mut r = Reader::new(data);
    let mut out = Vec::new();
    while let Some(f) = r.next_field()? {
        out.push(f);
    }
    Ok(out)
}

pub fn packed_u32(v: &Value) -> Vec<u32> {
    match v {
        Value::Bytes(b) => {
            let mut r = Reader { data: b, pos: 0 };
            let mut out = Vec::new();
            while r.pos < b.len() {
                match r.varint() {
                    Ok(x) => out.push(x as u32),
                    Err(_) => break,
                }
            }
            out
        }
        other => vec![other.u32()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut w = Writer::new();
        w.varint(1, 300).fixed64(2, 0x0123456789abcdef).string(3, "hi").int32(4, -1).fixed32(5, 7);
        let b = w.finish();
        let f = fields(&b).unwrap();
        assert_eq!(f[0].0, 1);
        assert_eq!(f[0].1.u64(), 300);
        assert_eq!(f[1].1.u64(), 0x0123456789abcdef);
        assert_eq!(f[2].1.str(), "hi");
        assert_eq!(f[3].1.i32(), -1);
        assert_eq!(f[4].1.u32(), 7);
    }
}
