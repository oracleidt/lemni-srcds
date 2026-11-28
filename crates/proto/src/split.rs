use crate::{ProtoError, Result, SPLIT_HEADER};
use std::time::{Duration, Instant};

pub const SPLIT_HEADER_SIZE: usize = 12;
pub const MAX_SPLIT_PACKETS: usize = 255;
pub const DEFAULT_SPLIT_SIZE: usize = 1248;
pub const MAX_ROUTABLE_PAYLOAD: usize = 1260;

#[derive(Debug, Clone, Copy)]
pub struct SplitHeader {
    pub sequence: i32,
    pub number: u8,
    pub count: u8,
    pub split_size: u16,
}

pub fn parse_header(data: &[u8]) -> Result<(SplitHeader, &[u8])> {
    if data.len() < SPLIT_HEADER_SIZE {
        return Err(ProtoError::Short);
    }
    let sequence = i32::from_le_bytes(data[4..8].try_into().unwrap());
    let packet_id = u16::from_le_bytes(data[8..10].try_into().unwrap());
    let split_size = u16::from_le_bytes(data[10..12].try_into().unwrap());
    let h = SplitHeader { sequence, number: (packet_id >> 8) as u8, count: (packet_id & 0xff) as u8, split_size };
    if h.count == 0 || h.number >= h.count {
        return Err(ProtoError::Split("bad index"));
    }
    Ok((h, &data[SPLIT_HEADER_SIZE..]))
}

pub fn split(payload: &[u8], sequence: i32, split_size: usize) -> Result<Vec<Vec<u8>>> {
    let count = payload.len().div_ceil(split_size).max(1);
    if count > MAX_SPLIT_PACKETS {
        return Err(ProtoError::Split("payload too large"));
    }
    let mut out = Vec::with_capacity(count);
    for (i, chunk) in payload.chunks(split_size).enumerate() {
        let mut p = Vec::with_capacity(SPLIT_HEADER_SIZE + chunk.len());
        p.extend_from_slice(&SPLIT_HEADER.to_le_bytes());
        p.extend_from_slice(&sequence.to_le_bytes());
        p.extend_from_slice(&((((i as u16) << 8) | count as u16).to_le_bytes()));
        p.extend_from_slice(&(split_size as u16).to_le_bytes());
        p.extend_from_slice(chunk);
        out.push(p);
    }
    Ok(out)
}

struct Pending {
    sequence: i32,
    count: u8,
    received: u8,
    parts: Vec<Option<Vec<u8>>>,
    started: Instant,
}

pub struct Reassembler {
    pending: Option<Pending>,
    timeout: Duration,
}

impl Default for Reassembler {
    fn default() -> Self {
        Self { pending: None, timeout: Duration::from_secs(2) }
    }
}

impl Reassembler {
    pub fn push(&mut self, data: &[u8]) -> Result<Option<Vec<u8>>> {
        let (h, body) = parse_header(data)?;
        let now = Instant::now();
        let reset = match &self.pending {
            Some(p) => p.sequence != h.sequence || p.count != h.count || now - p.started > self.timeout,
            None => true,
        };
        if reset {
            self.pending = Some(Pending {
                sequence: h.sequence,
                count: h.count,
                received: 0,
                parts: vec![None; h.count as usize],
                started: now,
            });
        }
        let p = self.pending.as_mut().unwrap();
        let slot = &mut p.parts[h.number as usize];
        if slot.is_none() {
            *slot = Some(body.to_vec());
            p.received += 1;
        }
        if p.received == p.count {
            let p = self.pending.take().unwrap();
            let mut out = Vec::new();
            for part in p.parts {
                out.extend_from_slice(&part.unwrap());
            }
            return Ok(Some(out));
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_and_reassemble_out_of_order() {
        let payload: Vec<u8> = (0..5000u32).map(|i| i as u8).collect();
        let mut parts = split(&payload, 42, DEFAULT_SPLIT_SIZE).unwrap();
        parts.reverse();
        let mut r = Reassembler::default();
        let mut result = None;
        for p in &parts {
            if let Some(v) = r.push(p).unwrap() {
                result = Some(v);
            }
        }
        assert_eq!(result.unwrap(), payload);
    }
}
