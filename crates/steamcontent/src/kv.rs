#[derive(Debug, Clone)]
pub enum Kv {
    Str(String),
    Obj(Vec<(String, Kv)>),
}

impl Kv {
    pub fn get(&self, key: &str) -> Option<&Kv> {
        match self {
            Kv::Obj(items) => items.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v),
            Kv::Str(_) => None,
        }
    }

    pub fn path(&self, keys: &[&str]) -> Option<&Kv> {
        let mut cur = self;
        for k in keys {
            cur = cur.get(k)?;
        }
        Some(cur)
    }

    pub fn str(&self) -> Option<&str> {
        match self {
            Kv::Str(s) => Some(s),
            Kv::Obj(_) => None,
        }
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(|v| v.str())
    }

    pub fn children(&self) -> &[(String, Kv)] {
        match self {
            Kv::Obj(items) => items,
            Kv::Str(_) => &[],
        }
    }

    pub fn to_text(&self) -> String {
        fn rec(items: &[(String, Kv)], depth: usize, out: &mut String) {
            for (k, v) in items {
                let pad = "\t".repeat(depth);
                match v {
                    Kv::Str(s) => out.push_str(&format!("{pad}\"{}\"\t\t\"{}\"\n", escape(k), escape(s))),
                    Kv::Obj(sub) => {
                        out.push_str(&format!("{pad}\"{}\"\n{pad}{{\n", escape(k)));
                        rec(sub, depth + 1, out);
                        out.push_str(&format!("{pad}}}\n"));
                    }
                }
            }
        }
        let mut out = String::new();
        rec(self.children(), 0, &mut out);
        out
    }
}

struct Lexer<'a> {
    s: &'a [u8],
    pos: usize,
}

enum Tok {
    Str(String),
    Open,
    Close,
}

impl<'a> Lexer<'a> {
    fn skip_ws(&mut self) {
        loop {
            while self.pos < self.s.len() && (self.s[self.pos].is_ascii_whitespace() || self.s[self.pos] == 0) {
                self.pos += 1;
            }
            if self.s[self.pos..].starts_with(b"//") {
                while self.pos < self.s.len() && self.s[self.pos] != b'\n' {
                    self.pos += 1;
                }
                continue;
            }
            break;
        }
    }

    fn next(&mut self) -> Option<Tok> {
        loop {
            self.skip_ws();
            let c = *self.s.get(self.pos)?;
            match c {
                b'{' => {
                    self.pos += 1;
                    return Some(Tok::Open);
                }
                b'}' => {
                    self.pos += 1;
                    return Some(Tok::Close);
                }
                b'[' => {
                    while self.pos < self.s.len() && self.s[self.pos] != b']' {
                        self.pos += 1;
                    }
                    self.pos += 1;
                    continue;
                }
                b'"' => {
                    self.pos += 1;
                    let mut out = Vec::new();
                    while self.pos < self.s.len() {
                        let c = self.s[self.pos];
                        self.pos += 1;
                        match c {
                            b'"' => break,
                            b'\\' if self.pos < self.s.len() => {
                                let e = self.s[self.pos];
                                self.pos += 1;
                                match e {
                                    b'n' => out.push(b'\n'),
                                    b't' => out.push(b'\t'),
                                    b'\\' => out.push(b'\\'),
                                    b'"' => out.push(b'"'),
                                    other => {
                                        out.push(b'\\');
                                        out.push(other);
                                    }
                                }
                            }
                            _ => out.push(c),
                        }
                    }
                    return Some(Tok::Str(String::from_utf8_lossy(&out).into_owned()));
                }
                _ => {
                    let start = self.pos;
                    while self.pos < self.s.len() {
                        let c = self.s[self.pos];
                        if c.is_ascii_whitespace() || c == b'{' || c == b'}' || c == b'"' || c == 0 {
                            break;
                        }
                        self.pos += 1;
                    }
                    return Some(Tok::Str(String::from_utf8_lossy(&self.s[start..self.pos]).into_owned()));
                }
            }
        }
    }
}

fn parse_obj(lx: &mut Lexer, items: &mut Vec<(String, Kv)>) {
    while let Some(t) = lx.next() {
        match t {
            Tok::Close => return,
            Tok::Open => {
                let mut sub = Vec::new();
                parse_obj(lx, &mut sub);
            }
            Tok::Str(key) => match lx.next() {
                Some(Tok::Str(v)) => items.push((key, Kv::Str(v))),
                Some(Tok::Open) => {
                    let mut sub = Vec::new();
                    parse_obj(lx, &mut sub);
                    items.push((key, Kv::Obj(sub)));
                }
                Some(Tok::Close) | None => return,
            },
        }
    }
}

pub fn parse(text: &[u8]) -> Kv {
    let mut lx = Lexer { s: text, pos: 0 };
    let mut items = Vec::new();
    parse_obj(&mut lx, &mut items);
    Kv::Obj(items)
}

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested() {
        let kv = parse(b"\"appinfo\"\n{\n\t\"appid\"\t\t\"4020\"\n\t\"depots\" { \"4021\" { \"manifests\" { \"public\" { \"gid\" \"123\" } } } }\n // c\n \"path\" \"C:\\\\Steam\"\n}\0");
        let a = kv.get("appinfo").unwrap();
        assert_eq!(a.get_str("appid"), Some("4020"));
        assert_eq!(a.path(&["depots", "4021", "manifests", "public", "gid"]).and_then(|v| v.str()), Some("123"));
        assert_eq!(a.get_str("path"), Some("C:\\Steam"));
    }
}
