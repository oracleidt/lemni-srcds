use crate::coord::*;
use crate::{BitError, Result};

#[derive(Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
    end: usize,
}

impl std::fmt::Debug for BitReader<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BitReader").field("bit", &self.bit).field("end", &self.end).finish()
    }
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0, end: data.len() * 8 }
    }

    pub fn with_bits(data: &'a [u8], nbits: usize) -> Self {
        Self { data, bit: 0, end: nbits.min(data.len() * 8) }
    }

    #[inline]
    pub fn pos(&self) -> usize {
        self.bit
    }

    #[inline]
    pub fn len_bits(&self) -> usize {
        self.end
    }

    #[inline]
    pub fn remaining(&self) -> usize {
        self.end - self.bit
    }

    pub fn seek(&mut self, bit: usize) -> Result<()> {
        if bit > self.end {
            return Err(BitError::Overflow { pos: self.bit, want: bit - self.bit, len: self.end });
        }
        self.bit = bit;
        Ok(())
    }

    pub fn skip(&mut self, n: usize) -> Result<()> {
        self.check(n)?;
        self.bit += n;
        Ok(())
    }

    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    pub fn sub_reader(&mut self, nbits: usize) -> Result<BitReader<'a>> {
        self.check(nbits)?;
        let r = BitReader { data: self.data, bit: self.bit, end: self.bit + nbits };
        self.bit += nbits;
        Ok(r)
    }

    #[inline]
    fn check(&self, n: usize) -> Result<()> {
        if self.bit + n > self.end {
            Err(BitError::Overflow { pos: self.bit, want: n, len: self.end })
        } else {
            Ok(())
        }
    }

    #[inline]
    fn peek_u64_raw(&self) -> u64 {
        let byte = self.bit >> 3;
        let shift = (self.bit & 7) as u32;
        let avail = self.data.len().saturating_sub(byte);
        let mut tmp = [0u8; 8];
        let take = avail.min(8);
        tmp[..take].copy_from_slice(&self.data[byte..byte + take]);
        let lo = u64::from_le_bytes(tmp) >> shift;
        if shift > 0 && avail > 8 {
            lo | ((self.data[byte + 8] as u64) << (64 - shift))
        } else {
            lo
        }
    }

    #[inline]
    pub fn read_bits_u64(&mut self, n: u32) -> Result<u64> {
        debug_assert!(n <= 64);
        if n == 0 {
            return Ok(0);
        }
        self.check(n as usize)?;
        let v = self.peek_u64_raw();
        self.bit += n as usize;
        Ok(if n == 64 { v } else { v & ((1u64 << n) - 1) })
    }

    #[inline]
    pub fn read_bit(&mut self) -> Result<bool> {
        Ok(self.read_bits_u64(1)? != 0)
    }

    #[inline]
    pub fn read_ubits(&mut self, n: u32) -> Result<u32> {
        Ok(self.read_bits_u64(n)? as u32)
    }

    #[inline]
    pub fn read_sbits(&mut self, n: u32) -> Result<i32> {
        let v = self.read_bits_u64(n)?;
        let s = 64 - n;
        Ok(((v << s) as i64 >> s) as i32)
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_bits_u64(8)? as u8)
    }

    pub fn read_i8(&mut self) -> Result<i8> {
        Ok(self.read_bits_u64(8)? as u8 as i8)
    }

    pub fn read_u16(&mut self) -> Result<u16> {
        Ok(self.read_bits_u64(16)? as u16)
    }

    pub fn read_i16(&mut self) -> Result<i16> {
        Ok(self.read_bits_u64(16)? as u16 as i16)
    }

    pub fn read_u32(&mut self) -> Result<u32> {
        Ok(self.read_bits_u64(32)? as u32)
    }

    pub fn read_i32(&mut self) -> Result<i32> {
        Ok(self.read_bits_u64(32)? as u32 as i32)
    }

    pub fn read_u64(&mut self) -> Result<u64> {
        self.read_bits_u64(64)
    }

    pub fn read_f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.read_u32()?))
    }

    pub fn read_bytes_into(&mut self, out: &mut [u8]) -> Result<()> {
        self.check(out.len() * 8)?;
        if self.bit & 7 == 0 {
            let s = self.bit >> 3;
            out.copy_from_slice(&self.data[s..s + out.len()]);
            self.bit += out.len() * 8;
            return Ok(());
        }
        for b in out.iter_mut() {
            *b = self.read_u8()?;
        }
        Ok(())
    }

    pub fn read_bytes(&mut self, n: usize) -> Result<Vec<u8>> {
        let mut v = vec![0u8; n];
        self.read_bytes_into(&mut v)?;
        Ok(v)
    }

    pub fn read_bits_vec(&mut self, nbits: usize) -> Result<Vec<u8>> {
        self.check(nbits)?;
        let mut v = vec![0u8; nbits.div_ceil(8)];
        let full = nbits / 8;
        self.read_bytes_into(&mut v[..full])?;
        let rem = (nbits % 8) as u32;
        if rem > 0 {
            v[full] = self.read_bits_u64(rem)? as u8;
        }
        Ok(v)
    }

    pub fn read_cstr_bytes(&mut self, max: usize) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(32);
        loop {
            let c = self.read_u8()?;
            if c == 0 {
                return Ok(out);
            }
            if out.len() >= max {
                return Err(BitError::StringTooLong(max));
            }
            out.push(c);
        }
    }

    pub fn read_cstr(&mut self, max: usize) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.read_cstr_bytes(max)?).into_owned())
    }

    pub fn read_varint32(&mut self) -> Result<u32> {
        let mut result = 0u32;
        for i in 0..5 {
            let b = self.read_u8()?;
            result |= ((b & 0x7f) as u32) << (7 * i);
            if b & 0x80 == 0 {
                break;
            }
        }
        Ok(result)
    }

    pub fn read_varint64(&mut self) -> Result<u64> {
        let mut result = 0u64;
        for i in 0..10 {
            let b = self.read_u8()?;
            result |= ((b & 0x7f) as u64) << (7 * i);
            if b & 0x80 == 0 {
                break;
            }
        }
        Ok(result)
    }

    pub fn read_signed_varint32(&mut self) -> Result<i32> {
        let v = self.read_varint32()?;
        Ok(((v >> 1) as i32) ^ -((v & 1) as i32))
    }

    pub fn read_ubitvar(&mut self) -> Result<u32> {
        match self.read_ubits(2)? {
            0 => self.read_ubits(4),
            1 => self.read_ubits(8),
            2 => self.read_ubits(12),
            _ => self.read_ubits(32),
        }
    }

    pub fn read_bit_coord(&mut self) -> Result<f32> {
        let has_int = self.read_bit()?;
        let has_fract = self.read_bit()?;
        if !has_int && !has_fract {
            return Ok(0.0);
        }
        let sign = self.read_bit()?;
        let intval = if has_int { self.read_ubits(COORD_INTEGER_BITS)? + 1 } else { 0 };
        let fract = if has_fract { self.read_ubits(COORD_FRACTIONAL_BITS)? } else { 0 };
        let v = intval as f32 + fract as f32 * COORD_RESOLUTION;
        Ok(if sign { -v } else { v })
    }

    pub fn read_bit_coord_mp(&mut self, kind: CoordMpKind) -> Result<f32> {
        let inbounds = self.read_bit()?;
        match kind {
            CoordMpKind::Integral => {
                let has_int = self.read_bit()?;
                if !has_int {
                    return Ok(0.0);
                }
                let sign = self.read_bit()?;
                let bits = if inbounds { COORD_INTEGER_BITS_MP } else { COORD_INTEGER_BITS };
                let v = (self.read_ubits(bits)? + 1) as f32;
                Ok(if sign { -v } else { v })
            }
            CoordMpKind::Normal | CoordMpKind::LowPrecision => {
                let has_int = self.read_bit()?;
                let sign = self.read_bit()?;
                let intval = if has_int {
                    let bits = if inbounds { COORD_INTEGER_BITS_MP } else { COORD_INTEGER_BITS };
                    self.read_ubits(bits)? + 1
                } else {
                    0
                };
                let (fbits, res) = if kind == CoordMpKind::LowPrecision {
                    (COORD_FRACTIONAL_BITS_MP_LOWPRECISION, COORD_RESOLUTION_LOWPRECISION)
                } else {
                    (COORD_FRACTIONAL_BITS, COORD_RESOLUTION)
                };
                let fract = self.read_ubits(fbits)?;
                let v = intval as f32 + fract as f32 * res;
                Ok(if sign { -v } else { v })
            }
        }
    }

    pub fn read_bit_cell_coord(&mut self, int_bits: u32, kind: CoordMpKind) -> Result<f32> {
        let intval = self.read_ubits(int_bits)?;
        match kind {
            CoordMpKind::Integral => Ok(intval as f32),
            CoordMpKind::Normal => {
                let f = self.read_ubits(BITCELL_FRACTIONAL_BITS)?;
                Ok(intval as f32 + f as f32 * COORD_RESOLUTION)
            }
            CoordMpKind::LowPrecision => {
                let f = self.read_ubits(BITCELL_FRACTIONAL_BITS_LOWPRECISION)?;
                Ok(intval as f32 + f as f32 * COORD_RESOLUTION_LOWPRECISION)
            }
        }
    }

    pub fn read_bit_normal(&mut self) -> Result<f32> {
        let sign = self.read_bit()?;
        let f = self.read_ubits(NORMAL_FRACTIONAL_BITS)? as f32 * NORMAL_RESOLUTION;
        Ok(if sign { -f } else { f })
    }

    pub fn read_bit_angle(&mut self, bits: u32) -> Result<f32> {
        let shift = (1u64 << bits) as f32;
        Ok(self.read_ubits(bits)? as f32 * (360.0 / shift))
    }

    pub fn read_bit_vec3_coord(&mut self) -> Result<[f32; 3]> {
        let has = [self.read_bit()?, self.read_bit()?, self.read_bit()?];
        let mut v = [0.0f32; 3];
        for i in 0..3 {
            if has[i] {
                v[i] = self.read_bit_coord()?;
            }
        }
        Ok(v)
    }

    pub fn read_bit_vec3_normal(&mut self) -> Result<[f32; 3]> {
        let hx = self.read_bit()?;
        let hy = self.read_bit()?;
        let x = if hx { self.read_bit_normal()? } else { 0.0 };
        let y = if hy { self.read_bit_normal()? } else { 0.0 };
        let neg_z = self.read_bit()?;
        let prod = x * x + y * y;
        let mut z = if prod < 1.0 { (1.0 - prod).sqrt() } else { 0.0 };
        if neg_z {
            z = -z;
        }
        Ok([x, y, z])
    }

    pub fn read_bit_angles(&mut self) -> Result<[f32; 3]> {
        self.read_bit_vec3_coord()
    }
}
