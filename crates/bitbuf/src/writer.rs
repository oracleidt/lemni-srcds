use crate::coord::*;

pub fn cint(f: f32) -> i32 {
    if f.is_nan() || f >= 2147483648.0 || f < -2147483648.0 {
        i32::MIN
    } else {
        f as i32
    }
}

#[derive(Clone, Default)]
pub struct BitWriter {
    buf: Vec<u8>,
    bit: usize,
}

impl std::fmt::Debug for BitWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BitWriter").field("bits", &self.bit).finish()
    }
}

impl BitWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(bytes: usize) -> Self {
        Self { buf: Vec::with_capacity(bytes), bit: 0 }
    }

    pub fn clear(&mut self) {
        self.buf.clear();
        self.bit = 0;
    }

    #[inline]
    pub fn bits_written(&self) -> usize {
        self.bit
    }

    #[inline]
    pub fn bytes_written(&self) -> usize {
        self.bit.div_ceil(8)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.bytes_written()]
    }

    pub fn into_bytes(mut self) -> Vec<u8> {
        let n = self.bytes_written();
        self.buf.truncate(n);
        self.buf
    }

    #[inline]
    fn reserve_bits(&mut self, n: usize) {
        let need = (self.bit + n).div_ceil(8) + 8;
        if self.buf.len() < need {
            self.buf.resize(need.max(self.buf.len() * 2), 0);
        }
    }

    #[inline]
    pub fn write_bits_u64(&mut self, value: u64, n: u32) {
        debug_assert!(n <= 64);
        if n == 0 {
            return;
        }
        let value = if n == 64 { value } else { value & ((1u64 << n) - 1) };
        self.reserve_bits(n as usize + 8);
        let byte = self.bit >> 3;
        let shift = (self.bit & 7) as u32;
        let mut cur = [0u8; 8];
        cur.copy_from_slice(&self.buf[byte..byte + 8]);
        let existing = u64::from_le_bytes(cur) & ((1u64 << shift) - 1);
        let lo = existing | (value << shift);
        self.buf[byte..byte + 8].copy_from_slice(&lo.to_le_bytes());
        if shift + n > 64 {
            self.buf[byte + 8] = (value >> (64 - shift)) as u8;
        }
        self.bit += n as usize;
    }

    #[inline]
    pub fn write_bit(&mut self, b: bool) {
        self.write_bits_u64(b as u64, 1);
    }

    #[inline]
    pub fn write_ubits(&mut self, value: u32, n: u32) {
        self.write_bits_u64(value as u64, n);
    }

    #[inline]
    pub fn write_sbits(&mut self, value: i32, n: u32) {
        self.write_bits_u64(value as u32 as u64, n);
    }

    pub fn write_u8(&mut self, v: u8) {
        self.write_bits_u64(v as u64, 8);
    }

    pub fn write_i8(&mut self, v: i8) {
        self.write_bits_u64(v as u8 as u64, 8);
    }

    pub fn write_u16(&mut self, v: u16) {
        self.write_bits_u64(v as u64, 16);
    }

    pub fn write_i16(&mut self, v: i16) {
        self.write_bits_u64(v as u16 as u64, 16);
    }

    pub fn write_u32(&mut self, v: u32) {
        self.write_bits_u64(v as u64, 32);
    }

    pub fn write_i32(&mut self, v: i32) {
        self.write_bits_u64(v as u32 as u64, 32);
    }

    pub fn write_u64(&mut self, v: u64) {
        self.write_bits_u64(v, 64);
    }

    pub fn write_f32(&mut self, v: f32) {
        self.write_u32(v.to_bits());
    }

    pub fn write_bytes(&mut self, data: &[u8]) {
        if self.bit & 7 == 0 {
            let start = self.bit >> 3;
            self.reserve_bits(data.len() * 8);
            self.buf[start..start + data.len()].copy_from_slice(data);
            self.bit += data.len() * 8;
            return;
        }
        let mut chunks = data.chunks_exact(8);
        for c in &mut chunks {
            self.write_bits_u64(u64::from_le_bytes(c.try_into().unwrap()), 64);
        }
        for &b in chunks.remainder() {
            self.write_u8(b);
        }
    }

    pub fn write_bits_from(&mut self, data: &[u8], nbits: usize) {
        let full = nbits / 8;
        self.write_bytes(&data[..full]);
        let rem = (nbits % 8) as u32;
        if rem > 0 {
            self.write_bits_u64(data[full] as u64, rem);
        }
    }

    pub fn write_cstr(&mut self, s: &str) {
        self.write_cstr_bytes(s.as_bytes());
    }

    pub fn write_cstr_bytes(&mut self, s: &[u8]) {
        let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
        self.write_bytes(&s[..end]);
        self.write_u8(0);
    }

    pub fn write_varint32(&mut self, mut v: u32) {
        loop {
            if v < 0x80 {
                self.write_u8(v as u8);
                return;
            }
            self.write_u8((v as u8 & 0x7f) | 0x80);
            v >>= 7;
        }
    }

    pub fn write_varint64(&mut self, mut v: u64) {
        loop {
            if v < 0x80 {
                self.write_u8(v as u8);
                return;
            }
            self.write_u8((v as u8 & 0x7f) | 0x80);
            v >>= 7;
        }
    }

    pub fn write_signed_varint32(&mut self, v: i32) {
        self.write_varint32(((v << 1) ^ (v >> 31)) as u32);
    }

    pub fn write_ubitvar(&mut self, v: u32) {
        if v < 0x10 {
            self.write_ubits(0, 2);
            self.write_ubits(v, 4);
        } else if v < 0x100 {
            self.write_ubits(1, 2);
            self.write_ubits(v, 8);
        } else if v < 0x1000 {
            self.write_ubits(2, 2);
            self.write_ubits(v, 12);
        } else {
            self.write_ubits(3, 2);
            self.write_ubits(v, 32);
        }
    }

    pub fn write_bit_coord(&mut self, f: f32) {
        let sign = f <= -COORD_RESOLUTION;
        let intval = cint(f.abs());
        let fract = cint(f * COORD_DENOMINATOR as f32).wrapping_abs() & (COORD_DENOMINATOR - 1);
        self.write_bit(intval != 0);
        self.write_bit(fract != 0);
        if intval != 0 || fract != 0 {
            self.write_bit(sign);
            if intval != 0 {
                self.write_ubits((intval - 1) as u32, COORD_INTEGER_BITS);
            }
            if fract != 0 {
                self.write_ubits(fract as u32, COORD_FRACTIONAL_BITS);
            }
        }
    }

    pub fn write_bit_coord_mp(&mut self, f: f32, kind: CoordMpKind) {
        let sign = f <= -COORD_RESOLUTION;
        let intval = cint(f.abs());
        let inbounds = intval < (1 << COORD_INTEGER_BITS_MP);
        match kind {
            CoordMpKind::Integral => {
                self.write_bit(inbounds);
                self.write_bit(intval != 0);
                if intval != 0 {
                    self.write_bit(sign);
                    let bits = if inbounds { COORD_INTEGER_BITS_MP } else { COORD_INTEGER_BITS };
                    self.write_ubits((intval - 1) as u32, bits);
                }
            }
            CoordMpKind::Normal | CoordMpKind::LowPrecision => {
                let (den, fbits) = if kind == CoordMpKind::LowPrecision {
                    (COORD_DENOMINATOR_LOWPRECISION, COORD_FRACTIONAL_BITS_MP_LOWPRECISION)
                } else {
                    (COORD_DENOMINATOR, COORD_FRACTIONAL_BITS)
                };
                let fract = cint(f * den as f32).wrapping_abs() & (den - 1);
                self.write_bit(inbounds);
                self.write_bit(intval != 0);
                self.write_bit(sign);
                if intval != 0 {
                    let bits = if inbounds { COORD_INTEGER_BITS_MP } else { COORD_INTEGER_BITS };
                    self.write_ubits((intval - 1) as u32, bits);
                }
                self.write_ubits(fract as u32, fbits);
            }
        }
    }

    pub fn write_bit_cell_coord(&mut self, f: f32, int_bits: u32, kind: CoordMpKind) {
        let intval = cint(f.abs());
        match kind {
            CoordMpKind::Integral => self.write_ubits(intval as u32, int_bits),
            CoordMpKind::Normal | CoordMpKind::LowPrecision => {
                let (den, fbits) = if kind == CoordMpKind::LowPrecision {
                    (COORD_DENOMINATOR_LOWPRECISION, BITCELL_FRACTIONAL_BITS_LOWPRECISION)
                } else {
                    (COORD_DENOMINATOR, BITCELL_FRACTIONAL_BITS)
                };
                let fract = cint(f * den as f32).wrapping_abs() & (den - 1);
                self.write_ubits(intval as u32, int_bits);
                self.write_ubits(fract as u32, fbits);
            }
        }
    }

    pub fn write_bit_normal(&mut self, f: f32) {
        let sign = f <= -NORMAL_RESOLUTION;
        let fract = cint(f * NORMAL_DENOMINATOR as f32).wrapping_abs().min(NORMAL_DENOMINATOR);
        self.write_bit(sign);
        self.write_ubits(fract as u32, NORMAL_FRACTIONAL_BITS);
    }

    pub fn write_bit_angle(&mut self, angle: f32, bits: u32) {
        let shift = (1u64 << bits) as f32;
        let mask = ((1u64 << bits) - 1) as u32;
        let d = cint((angle / 360.0) * shift) as u32 & mask;
        self.write_ubits(d, bits);
    }

    pub fn write_bit_vec3_coord(&mut self, v: [f32; 3]) {
        let has = [
            v[0] >= COORD_RESOLUTION || v[0] <= -COORD_RESOLUTION,
            v[1] >= COORD_RESOLUTION || v[1] <= -COORD_RESOLUTION,
            v[2] >= COORD_RESOLUTION || v[2] <= -COORD_RESOLUTION,
        ];
        for h in has {
            self.write_bit(h);
        }
        for i in 0..3 {
            if has[i] {
                self.write_bit_coord(v[i]);
            }
        }
    }

    pub fn write_bit_vec3_normal(&mut self, v: [f32; 3]) {
        let hx = v[0] >= NORMAL_RESOLUTION || v[0] <= -NORMAL_RESOLUTION;
        let hy = v[1] >= NORMAL_RESOLUTION || v[1] <= -NORMAL_RESOLUTION;
        self.write_bit(hx);
        self.write_bit(hy);
        if hx {
            self.write_bit_normal(v[0]);
        }
        if hy {
            self.write_bit_normal(v[1]);
        }
        self.write_bit(v[2] <= -NORMAL_RESOLUTION);
    }

    pub fn write_bit_angles(&mut self, a: [f32; 3]) {
        self.write_bit_vec3_coord(a);
    }

    pub fn append(&mut self, other: &BitWriter) {
        self.write_bits_from(&other.buf, other.bit);
    }

    pub fn align_to_byte(&mut self) {
        let pad = (8 - (self.bit & 7)) & 7;
        self.write_bits_u64(0, pad as u32);
    }
}
