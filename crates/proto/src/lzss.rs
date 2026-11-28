use crate::{ProtoError, Result};

pub const LZSS_ID: u32 = u32::from_le_bytes(*b"LZSS");
const LOOKSHIFT: u32 = 4;
const WINDOW: usize = 1 << 12;
const MAX_MATCH: usize = (1 << LOOKSHIFT) as usize;
const MIN_MATCH: usize = 3;
const HASH_BITS: u32 = 14;

pub fn is_compressed(data: &[u8]) -> bool {
    data.len() >= 8 && u32::from_le_bytes([data[0], data[1], data[2], data[3]]) == LZSS_ID
}

pub fn uncompressed_size(data: &[u8]) -> Option<usize> {
    if is_compressed(data) {
        Some(u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize)
    } else {
        None
    }
}

pub fn decompress(data: &[u8], max_size: usize) -> Result<Vec<u8>> {
    let actual = uncompressed_size(data).ok_or(ProtoError::Lzss)?;
    if actual > max_size {
        return Err(ProtoError::Lzss);
    }
    let mut out = Vec::with_capacity(actual);
    let mut i = 8usize;
    let mut cmd = 0u8;
    let mut cmd_left = 0u32;
    loop {
        if cmd_left == 0 {
            cmd = *data.get(i).ok_or(ProtoError::Lzss)?;
            i += 1;
            cmd_left = 8;
        }
        cmd_left -= 1;
        let is_ref = cmd & 1 != 0;
        cmd >>= 1;
        if is_ref {
            let a = *data.get(i).ok_or(ProtoError::Lzss)? as usize;
            let b = *data.get(i + 1).ok_or(ProtoError::Lzss)? as usize;
            i += 2;
            let position = (a << LOOKSHIFT) | (b >> LOOKSHIFT);
            let count = (b & 0x0f) + 1;
            if count == 1 {
                break;
            }
            let src = out.len().checked_sub(position + 1).ok_or(ProtoError::Lzss)?;
            if out.len() + count > actual {
                return Err(ProtoError::Lzss);
            }
            for k in 0..count {
                let c = out[src + k];
                out.push(c);
            }
        } else {
            let c = *data.get(i).ok_or(ProtoError::Lzss)?;
            i += 1;
            if out.len() >= actual {
                return Err(ProtoError::Lzss);
            }
            out.push(c);
        }
    }
    if out.len() != actual {
        return Err(ProtoError::Lzss);
    }
    Ok(out)
}

thread_local! {
    static LZ_STATE: std::cell::RefCell<(u32, Vec<u64>, Vec<usize>)> = std::cell::RefCell::new((0, vec![0; 1 << HASH_BITS], vec![usize::MAX; WINDOW]));
}

pub fn compress(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() < 16 {
        return None;
    }
    LZ_STATE.with(|st| {
        let mut st = st.borrow_mut();
        let (gen, head, prev) = &mut *st;
        *gen = gen.wrapping_add(1);
        if *gen == 0 {
            head.iter_mut().for_each(|x| *x = 0);
            *gen = 1;
        }
        compress_with(input, *gen, head, prev)
    })
}

fn compress_with(input: &[u8], gen: u32, head: &mut [u64], prev: &mut [usize]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() + input.len() / 8 + 16);
    out.extend_from_slice(&LZSS_ID.to_le_bytes());
    out.extend_from_slice(&(input.len() as u32).to_le_bytes());
    let tag = (gen as u64) << 32;
    let get_head = |head: &[u64], h: usize| -> usize {
        let e = head[h];
        if e >> 32 == gen as u64 {
            (e & 0xffff_ffff) as usize
        } else {
            usize::MAX
        }
    };
    let hash = |p: usize| -> usize {
        let v = (input[p] as u32) | ((input[p + 1] as u32) << 8) | ((input[p + 2] as u32) << 16);
        (v.wrapping_mul(2654435761) >> (32 - HASH_BITS)) as usize
    };
    let mut cmd_pos = out.len();
    out.push(0);
    let mut cmd_bit = 0u32;
    let mut pos = 0usize;
    let push_cmd = |out: &mut Vec<u8>, cmd_pos: &mut usize, cmd_bit: &mut u32, is_ref: bool| {
        if *cmd_bit == 8 {
            *cmd_pos = out.len();
            out.push(0);
            *cmd_bit = 0;
        }
        if is_ref {
            out[*cmd_pos] |= 1 << *cmd_bit;
        }
        *cmd_bit += 1;
    };
    let insert = |p: usize, head: &mut [u64], prev: &mut [usize]| {
        if p + MIN_MATCH <= input.len() {
            let h = hash(p);
            prev[p % WINDOW] = get_head(head, h);
            head[h] = tag | p as u64;
        }
    };
    while pos < input.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if pos + MIN_MATCH <= input.len() {
            let mut cand = get_head(head, hash(pos));
            let mut chain = 16;
            let limit = (input.len() - pos).min(MAX_MATCH);
            while cand != usize::MAX && chain > 0 {
                if cand >= pos || pos - cand > WINDOW {
                    break;
                }
                let mut l = 0;
                while l < limit && input[cand + l] == input[pos + l] {
                    l += 1;
                }
                if l > best_len {
                    best_len = l;
                    best_dist = pos - cand;
                    if l == limit {
                        break;
                    }
                }
                let next = prev[cand % WINDOW];
                if next != usize::MAX && next >= cand {
                    break;
                }
                cand = next;
                chain -= 1;
            }
        }
        if best_len >= MIN_MATCH {
            push_cmd(&mut out, &mut cmd_pos, &mut cmd_bit, true);
            let position = best_dist - 1;
            out.push((position >> LOOKSHIFT) as u8);
            out.push((((position & 0x0f) << LOOKSHIFT) | (best_len - 1)) as u8);
            for k in 0..best_len {
                insert(pos + k, head, prev);
            }
            pos += best_len;
        } else {
            push_cmd(&mut out, &mut cmd_pos, &mut cmd_bit, false);
            out.push(input[pos]);
            insert(pos, head, prev);
            pos += 1;
        }
    }
    push_cmd(&mut out, &mut cmd_pos, &mut cmd_bit, true);
    out.push(0);
    out.push(0);
    if out.len() >= input.len() {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut data = Vec::new();
        for i in 0..20000u32 {
            data.extend_from_slice(format!("entity_{} pos {} ", i % 37, i % 101).as_bytes());
        }
        let c = compress(&data).unwrap();
        assert!(c.len() < data.len() / 3);
        let d = decompress(&c, 1 << 26).unwrap();
        assert_eq!(d, data);
    }

    #[test]
    fn incompressible_rejected() {
        let data: Vec<u8> = (0..64u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        assert!(compress(&data).is_none());
    }

    #[test]
    fn overlapping_runs() {
        let data = vec![7u8; 5000];
        let c = compress(&data).unwrap();
        assert_eq!(decompress(&c, 1 << 20).unwrap(), data);
    }
}
