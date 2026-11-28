use ed25519_dalek::{Signer, SigningKey};
use rand::RngCore;
use sha2::{Digest, Sha256};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string())).collect()
}

fn load_key(path: &str) -> Result<SigningKey, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let seed: [u8; 32] = unhex(&text)?.try_into().map_err(|_| "the key file must hold 32 bytes of hex".to_string())?;
    Ok(SigningKey::from_bytes(&seed))
}

pub fn release_message(version: &str, platform: &str, zip: &[u8]) -> Vec<u8> {
    format!("lemni-release\n{version}\n{platform}\n{}\n", hex(&Sha256::digest(zip))).into_bytes()
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("keygen") => {
            let path = args.get(1).ok_or("usage: lemni-sign keygen <key file>")?;
            if std::path::Path::new(path).exists() {
                return Err(format!("{path} already exists"));
            }
            let mut seed = [0u8; 32];
            rand::rngs::OsRng.fill_bytes(&mut seed);
            std::fs::write(path, hex(&seed)).map_err(|e| e.to_string())?;
            let key = SigningKey::from_bytes(&seed);
            println!("{}", hex(key.verifying_key().as_bytes()));
            Ok(())
        }
        Some("pubkey") => {
            let key = load_key(args.get(1).ok_or("usage: lemni-sign pubkey <key file>")?)?;
            println!("{}", hex(key.verifying_key().as_bytes()));
            Ok(())
        }
        Some("sign") => {
            let [_, key, version, platform, zip, out] = args else { return Err("usage: lemni-sign sign <key file> <version> <platform zip name> <zip> <out.sig>".into()) };
            let key = load_key(key)?;
            let data = std::fs::read(zip).map_err(|e| format!("{zip}: {e}"))?;
            let sig = key.sign(&release_message(version, platform, &data));
            std::fs::write(out, hex(&sig.to_bytes())).map_err(|e| e.to_string())?;
            Ok(())
        }
        _ => Err("usage: lemni-sign keygen|pubkey|sign ...".into()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("lemni-sign: {e}");
        std::process::exit(1);
    }
}
