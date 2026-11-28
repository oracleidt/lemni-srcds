use aes::cipher::{BlockDecrypt, KeyInit};
use aes::Aes256;
use anyhow::{bail, Result};

pub fn symmetric_decrypt(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>> {
    if data.len() < 32 || (data.len() - 16) % 16 != 0 {
        bail!("encrypted blob has invalid length {}", data.len());
    }
    let cipher = Aes256::new(key.into());
    let mut iv = aes::Block::clone_from_slice(&data[..16]);
    cipher.decrypt_block(&mut iv);
    let body = &data[16..];
    let mut out = Vec::with_capacity(body.len());
    let mut prev: [u8; 16] = iv.into();
    for block in body.chunks_exact(16) {
        let mut b = aes::Block::clone_from_slice(block);
        cipher.decrypt_block(&mut b);
        for i in 0..16 {
            out.push(b[i] ^ prev[i]);
        }
        prev.copy_from_slice(block);
    }
    let pad = *out.last().unwrap() as usize;
    if pad == 0 || pad > 16 || pad > out.len() || out[out.len() - pad..].iter().any(|&b| b as usize != pad) {
        bail!("bad PKCS7 padding");
    }
    out.truncate(out.len() - pad);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aes::cipher::BlockEncrypt;

    #[test]
    fn roundtrip() {
        let key = [7u8; 32];
        let cipher = Aes256::new((&key).into());
        let iv = [3u8; 16];
        let plain = b"hello steam depot";
        let mut padded = plain.to_vec();
        let pad = 16 - padded.len() % 16;
        padded.extend(std::iter::repeat(pad as u8).take(pad));
        let mut enc_iv = aes::Block::clone_from_slice(&iv);
        cipher.encrypt_block(&mut enc_iv);
        let mut out = enc_iv.to_vec();
        let mut prev = iv;
        for block in padded.chunks(16) {
            let mut b = [0u8; 16];
            for i in 0..16 {
                b[i] = block[i] ^ prev[i];
            }
            let mut bb = aes::Block::clone_from_slice(&b);
            cipher.encrypt_block(&mut bb);
            prev.copy_from_slice(&bb);
            out.extend_from_slice(&bb);
        }
        assert_eq!(symmetric_decrypt(&key, &out).unwrap(), plain);
    }
}
