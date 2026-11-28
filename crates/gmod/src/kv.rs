#[derive(Debug, Clone)]
pub enum KvValue {
    Str(String),
    Block(Vec<(String, KvValue)>),
}

struct Lexer<'a> {
    s: &'a [u8],
    p: usize,
    escapes: bool,
}

#[derive(Debug, PartialEq)]
enum Tok {
    Str(String),
    Open,
    Close,
}

impl Lexer<'_> {
    fn next(&mut self) -> Option<Tok> {
        loop {
            while self.p < self.s.len() && (self.s[self.p] as char).is_whitespace() {
                self.p += 1;
            }
            if self.p + 1 < self.s.len() && self.s[self.p] == b'/' && self.s[self.p + 1] == b'/' {
                while self.p < self.s.len() && self.s[self.p] != b'\n' {
                    self.p += 1;
                }
                continue;
            }
            break;
        }
        if self.p >= self.s.len() {
            return None;
        }
        let c = self.s[self.p];
        match c {
            b'{' => {
                self.p += 1;
                Some(Tok::Open)
            }
            b'}' => {
                self.p += 1;
                Some(Tok::Close)
            }
            b'"' => {
                self.p += 1;
                let mut out = Vec::new();
                while self.p < self.s.len() && self.s[self.p] != b'"' {
                    if self.escapes && self.s[self.p] == b'\\' && self.p + 1 < self.s.len() {
                        self.p += 1;
                        out.push(match self.s[self.p] {
                            b'n' => b'\n',
                            b't' => b'\t',
                            other => other,
                        });
                    } else {
                        out.push(self.s[self.p]);
                    }
                    self.p += 1;
                }
                self.p += 1;
                Some(Tok::Str(String::from_utf8_lossy(&out).into_owned()))
            }
            _ => {
                let start = self.p;
                while self.p < self.s.len() && !(self.s[self.p] as char).is_whitespace() && !matches!(self.s[self.p], b'{' | b'}' | b'"') {
                    self.p += 1;
                }
                Some(Tok::Str(String::from_utf8_lossy(&self.s[start..self.p]).into_owned()))
            }
        }
    }
}

fn parse_block(lx: &mut Lexer, depth: usize) -> Vec<(String, KvValue)> {
    let mut out = Vec::new();
    if depth > 64 {
        return out;
    }
    loop {
        let key = match lx.next() {
            Some(Tok::Str(s)) => s,
            Some(Tok::Close) | None => return out,
            Some(Tok::Open) => {
                parse_block(lx, depth + 1);
                continue;
            }
        };
        match lx.next() {
            Some(Tok::Str(v)) => {
                let save = lx.p;
                if let Some(Tok::Str(cond)) = lx.next() {
                    if !cond.starts_with('[') {
                        lx.p = save;
                    }
                } else {
                    lx.p = save;
                }
                out.push((key, KvValue::Str(v)));
            }
            Some(Tok::Open) => out.push((key, KvValue::Block(parse_block(lx, depth + 1)))),
            _ => return out,
        }
    }
}

pub fn parse(text: &str, escapes: bool) -> Option<(String, KvValue)> {
    let mut lx = Lexer { s: text.as_bytes(), p: 0, escapes };
    let name = match lx.next()? {
        Tok::Str(s) => s,
        _ => return None,
    };
    match lx.next()? {
        Tok::Open => Some((name, KvValue::Block(parse_block(&mut lx, 1)))),
        Tok::Str(v) => Some((name, KvValue::Str(v))),
        Tok::Close => None,
    }
}
