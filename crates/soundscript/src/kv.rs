#[derive(Debug, Clone, PartialEq)]
pub enum KvValue {
    Str(String),
    Block(Vec<(String, KvValue)>),
}

impl KvValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            KvValue::Str(s) => Some(s),
            KvValue::Block(_) => None,
        }
    }
    pub fn as_block(&self) -> Option<&[(String, KvValue)]> {
        match self {
            KvValue::Block(b) => Some(b),
            KvValue::Str(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Str(String),
    Open,
    Close,
    Cond(String),
}

fn tokenize(src: &str) -> Vec<Tok> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    if b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        i = 3;
    }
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
        } else if c == b'[' {
            let s = i + 1;
            while i < b.len() && b[i] != b']' && b[i] != b'\n' {
                i += 1;
            }
            out.push(Tok::Cond(String::from_utf8_lossy(&b[s..i.min(b.len())]).into_owned()));
            i += 1;
        } else if c == b'"' {
            let s = i + 1;
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += 1;
            }
            out.push(Tok::Str(String::from_utf8_lossy(&b[s..i.min(b.len())]).into_owned()));
            i += 1;
        } else {
            let s = i;
            while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'{' && b[i] != b'}' && b[i] != b'"' {
                if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
                    break;
                }
                i += 1;
            }
            out.push(Tok::Str(String::from_utf8_lossy(&b[s..i]).into_owned()));
        }
    }
    out
}

pub fn eval_condition(c: &str) -> bool {
    c.split("||").any(|alt| {
        alt.split("&&").all(|term| {
            let t = term.trim();
            let (neg, name) = match t.strip_prefix('!') {
                Some(r) => (true, r.trim()),
                None => (false, t),
            };
            let v = matches!(name.to_ascii_uppercase().as_str(), "$WIN32" | "$WINDOWS" | "$WIN64" | "$PC" | "$DECKARD");
            v != neg
        })
    })
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn cond(&mut self) -> bool {
        if let Some(Tok::Cond(c)) = self.peek() {
            let r = eval_condition(&c.clone());
            self.pos += 1;
            r
        } else {
            true
        }
    }
    fn block(&mut self) -> Vec<(String, KvValue)> {
        let mut out = Vec::new();
        loop {
            let key = match self.next() {
                None | Some(Tok::Close) => return out,
                Some(Tok::Str(s)) => s,
                Some(Tok::Open) => {
                    self.block();
                    continue;
                }
                Some(Tok::Cond(_)) => continue,
            };
            let keep_key = self.cond();
            match self.next() {
                Some(Tok::Open) => {
                    let b = self.block();
                    let keep = self.cond() && keep_key;
                    if keep {
                        out.push((key, KvValue::Block(b)));
                    }
                }
                Some(Tok::Str(v)) => {
                    let keep = self.cond() && keep_key;
                    if keep {
                        out.push((key, KvValue::Str(v)));
                    }
                }
                Some(Tok::Close) | None => return out,
                Some(Tok::Cond(_)) => {}
            }
        }
    }
}

pub fn parse(src: &str) -> Vec<(String, KvValue)> {
    let mut p = Parser { toks: tokenize(src), pos: 0 };
    p.block()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_blocks_and_conditions() {
        let src = "// c\n\"a\" { \"k\" \"v\" [$WIN32]\n x y [$X360]\n \"rnd\" { wave \"1.wav\" wave 2.wav } }\nb { }";
        let kv = parse(src);
        assert_eq!(kv.len(), 2);
        let a = kv[0].1.as_block().unwrap();
        assert_eq!(a[0], ("k".into(), KvValue::Str("v".into())));
        assert_eq!(a.len(), 2);
        let rnd = a[1].1.as_block().unwrap();
        assert_eq!(rnd[1].1.as_str(), Some("2.wav"));
    }
}
