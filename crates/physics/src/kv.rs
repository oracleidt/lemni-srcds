#[derive(Debug, Clone, Default)]
pub struct KvBlock {
    pub name: String,
    pub pairs: Vec<(String, String)>,
    pub children: Vec<KvBlock>,
}

impl KvBlock {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.pairs.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
    }

    pub fn get_f32(&self, key: &str) -> Option<f32> {
        self.get(key).and_then(|v| v.trim().parse().ok())
    }

    pub fn get_i32(&self, key: &str) -> Option<i32> {
        self.get(key).and_then(|v| {
            let v = v.trim();
            v.parse().ok().or_else(|| v.parse::<f32>().ok().map(|f| f as i32))
        })
    }
}

enum Tok {
    Str(String),
    Open,
    Close,
}

fn tokenize(src: &str) -> Vec<Tok> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'{' {
            out.push(Tok::Open);
            i += 1;
        } else if c == b'}' {
            out.push(Tok::Close);
            i += 1;
        } else if c == b'"' {
            let s = i + 1;
            let mut e = s;
            while e < b.len() && b[e] != b'"' {
                e += 1;
            }
            out.push(Tok::Str(String::from_utf8_lossy(&b[s..e]).into_owned()));
            i = e + 1;
        } else {
            let s = i;
            while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'{' && b[i] != b'}' && b[i] != b'"' {
                i += 1;
            }
            out.push(Tok::Str(String::from_utf8_lossy(&b[s..i]).into_owned()));
        }
    }
    out
}

pub fn parse_kv(src: &str) -> Vec<KvBlock> {
    let toks = tokenize(src);
    let mut pos = 0;
    let mut out = Vec::new();
    while pos < toks.len() {
        match &toks[pos] {
            Tok::Str(name) if matches!(toks.get(pos + 1), Some(Tok::Open)) => {
                let name = name.clone();
                pos += 2;
                out.push(parse_block(name, &toks, &mut pos));
            }
            _ => pos += 1,
        }
    }
    out
}

fn parse_block(name: String, toks: &[Tok], pos: &mut usize) -> KvBlock {
    let mut block = KvBlock { name, ..Default::default() };
    while *pos < toks.len() {
        match &toks[*pos] {
            Tok::Close => {
                *pos += 1;
                break;
            }
            Tok::Open => *pos += 1,
            Tok::Str(k) => match toks.get(*pos + 1) {
                Some(Tok::Open) => {
                    let k = k.clone();
                    *pos += 2;
                    let child = parse_block(k, toks, pos);
                    block.children.push(child);
                }
                Some(Tok::Str(v)) => {
                    block.pairs.push((k.clone(), v.clone()));
                    *pos += 2;
                }
                _ => *pos += 1,
            },
        }
    }
    block
}
