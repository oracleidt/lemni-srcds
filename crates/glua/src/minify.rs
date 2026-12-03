use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Strip,
    Rename,
    Strong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum K {
    Name,
    Kw,
    Num,
    Str,
    Op,
}

#[derive(Debug, Clone)]
struct Tok {
    k: K,
    text: String,
    line: u32,
    end_line: u32,
}

const KEYWORDS: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

const RESERVED_EXTRA: &[&str] = &["continue", "goto", "self", "pairs", "next", "BaseClass", "DEFINE_BASECLASS", "arg", "_G", "_ENV"];

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c >= 0x80
}

fn is_ident(c: u8) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

fn long_level(s: &[u8], i: usize) -> Option<usize> {
    if s.get(i) != Some(&b'[') {
        return None;
    }
    let mut j = i + 1;
    while s.get(j) == Some(&b'=') {
        j += 1;
    }
    if s.get(j) == Some(&b'[') {
        Some(j - i - 1)
    } else {
        None
    }
}

fn long_close(s: &[u8], from: usize, level: usize) -> Option<usize> {
    let mut i = from;
    while i < s.len() {
        if s[i] == b']' {
            let mut j = i + 1;
            while s.get(j) == Some(&b'=') {
                j += 1;
            }
            if j - i - 1 == level && s.get(j) == Some(&b']') {
                return Some(j + 1);
            }
        }
        i += 1;
    }
    None
}

fn count_nl(s: &[u8]) -> u32 {
    let mut n = 0u32;
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'\n' {
            n += 1;
        } else if s[i] == b'\r' {
            n += 1;
            if s.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
        }
        i += 1;
    }
    n
}

fn lex(src: &str) -> Option<Vec<Tok>> {
    let s = src.as_bytes();
    let n = s.len();
    let mut i = 0usize;
    let mut line = 1u32;
    let mut out: Vec<Tok> = Vec::new();
    if s.starts_with(b"\xEF\xBB\xBF") {
        i = 3;
    }
    if s[i..].starts_with(b"#") {
        while i < n && s[i] != b'\n' {
            i += 1;
        }
    }
    let push = |out: &mut Vec<Tok>, k: K, text: String, line: u32, end_line: u32| out.push(Tok { k, text, line, end_line });
    while i < n {
        let c = s[i];
        match c {
            b'\n' => {
                line += 1;
                i += 1;
            }
            b'\r' => {
                line += 1;
                i += 1;
                if s.get(i) == Some(&b'\n') {
                    i += 1;
                }
            }
            b' ' | b'\t' | 0x0b | 0x0c => i += 1,
            b'-' if s.get(i + 1) == Some(&b'-') => {
                if let Some(level) = long_level(s, i + 2) {
                    let end = long_close(s, i + 4 + level, level)?;
                    line += count_nl(&s[i..end]);
                    i = end;
                } else {
                    while i < n && s[i] != b'\n' && s[i] != b'\r' {
                        i += 1;
                    }
                }
            }
            b'/' if s.get(i + 1) == Some(&b'/') => {
                while i < n && s[i] != b'\n' && s[i] != b'\r' {
                    i += 1;
                }
            }
            b'/' if s.get(i + 1) == Some(&b'*') => {
                let mut j = i + 2;
                while j + 1 < n && !(s[j] == b'*' && s[j + 1] == b'/') {
                    j += 1;
                }
                line += count_nl(&s[i..j.min(n)]);
                i = (j + 2).min(n);
            }
            b'"' | b'\'' => {
                let start = i;
                let start_line = line;
                i += 1;
                loop {
                    if i >= n {
                        return None;
                    }
                    let d = s[i];
                    if d == c {
                        i += 1;
                        break;
                    }
                    if d == b'\n' || d == b'\r' {
                        return None;
                    }
                    if d == b'\\' {
                        i += 1;
                        match s.get(i) {
                            Some(b'\r') => {
                                line += 1;
                                i += 1;
                                if s.get(i) == Some(&b'\n') {
                                    i += 1;
                                }
                            }
                            Some(b'\n') => {
                                line += 1;
                                i += 1;
                                if s.get(i) == Some(&b'\r') {
                                    i += 1;
                                }
                            }
                            Some(b'z') => {
                                i += 1;
                                while i < n && s[i].is_ascii_whitespace() {
                                    if s[i] == b'\n' {
                                        line += 1;
                                    }
                                    i += 1;
                                }
                            }
                            Some(_) => i += 1,
                            None => return None,
                        }
                        continue;
                    }
                    i += 1;
                }
                push(&mut out, K::Str, src[start..i].to_string(), start_line, line);
            }
            b'[' if long_level(s, i).is_some() => {
                let level = long_level(s, i).unwrap();
                let end = long_close(s, i + 2 + level, level)?;
                let start_line = line;
                line += count_nl(&s[i..end]);
                push(&mut out, K::Str, src[i..end].to_string(), start_line, line);
                i = end;
            }
            b'0'..=b'9' => {
                let start = i;
                i = lex_number(s, i);
                push(&mut out, K::Num, src[start..i].to_string(), line, line);
            }
            b'.' if s.get(i + 1).is_some_and(|d| d.is_ascii_digit()) => {
                let start = i;
                i = lex_number(s, i);
                push(&mut out, K::Num, src[start..i].to_string(), line, line);
            }
            c if is_ident_start(c) => {
                let start = i;
                while i < n && is_ident(s[i]) {
                    i += 1;
                }
                let w = &src[start..i];
                let after_member = out.last().is_some_and(|t| t.k == K::Op && (t.text == "." || t.text == ":"));
                if w == "DEFINE_BASECLASS" && !after_member {
                    for (k, t) in [(K::Kw, "local"), (K::Name, "BaseClass"), (K::Op, "="), (K::Name, "baseclass"), (K::Op, "."), (K::Name, "Get")] {
                        push(&mut out, k, t.to_string(), line, line);
                    }
                } else {
                    let k = if KEYWORDS.contains(&w) { K::Kw } else { K::Name };
                    push(&mut out, k, w.to_string(), line, line);
                }
            }
            _ => {
                let rest = &s[i..];
                let three = [b"...".as_slice()];
                let two: [&[u8]; 9] = [b"..", b"==", b"~=", b"<=", b">=", b"::", b"!=", b"&&", b"||"];
                let (len, k, text): (usize, K, &str) = if three.iter().any(|p| rest.starts_with(p)) {
                    (3, K::Op, "...")
                } else if let Some(p) = two.iter().find(|p| rest.starts_with(p)) {
                    match *p {
                        b"!=" => (2, K::Op, "~="),
                        b"&&" => (2, K::Kw, "and"),
                        b"||" => (2, K::Kw, "or"),
                        _ => (2, K::Op, std::str::from_utf8(p).unwrap()),
                    }
                } else {
                    match c {
                        b'!' => (1, K::Kw, "not"),
                        b'+' | b'-' | b'*' | b'/' | b'%' | b'^' | b'#' | b'<' | b'>' | b'=' | b'(' | b')' | b'{' | b'}' | b'[' | b']' | b';' | b':' | b',' | b'.' => {
                            (1, K::Op, std::str::from_utf8(&s[i..i + 1]).unwrap())
                        }
                        _ => return None,
                    }
                };
                push(&mut out, k, text.to_string(), line, line);
                i += len;
            }
        }
    }
    Some(out)
}

fn lex_number(s: &[u8], mut i: usize) -> usize {
    let hex = s[i] == b'0' && matches!(s.get(i + 1), Some(b'x') | Some(b'X'));
    let (e1, e2) = if hex { (b'p', b'P') } else { (b'e', b'E') };
    if hex {
        i += 2;
    }
    while i < s.len() {
        let c = s[i];
        if (c == e1 || c == e2) && matches!(s.get(i + 1), Some(b'+') | Some(b'-')) {
            i += 2;
        } else if is_ident(c) || c == b'.' {
            i += 1;
        } else {
            break;
        }
    }
    i
}

struct Decl {
    name: String,
    keep: bool,
}

struct Parser<'a> {
    t: &'a [Tok],
    i: usize,
    scopes: Vec<Vec<(String, usize)>>,
    decls: Vec<Decl>,
    bind: Vec<Option<usize>>,
}

type PResult = Result<(), ()>;

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }

    fn peek_at(&self, off: usize) -> Option<&Tok> {
        self.t.get(self.i + off)
    }

    fn is(&self, k: K, text: &str) -> bool {
        self.peek().is_some_and(|t| t.k == k && t.text == text)
    }

    fn op(&self, text: &str) -> bool {
        self.is(K::Op, text)
    }

    fn kw(&self, text: &str) -> bool {
        self.is(K::Kw, text)
    }

    fn expect_op(&mut self, text: &str) -> PResult {
        if self.op(text) {
            self.i += 1;
            Ok(())
        } else {
            Err(())
        }
    }

    fn expect_kw(&mut self, text: &str) -> PResult {
        if self.kw(text) {
            self.i += 1;
            Ok(())
        } else {
            Err(())
        }
    }

    fn name_at(&self) -> Result<usize, ()> {
        match self.peek() {
            Some(t) if t.k == K::Name => Ok(self.i),
            _ => Err(()),
        }
    }

    fn skip_name(&mut self) -> PResult {
        self.name_at()?;
        self.i += 1;
        Ok(())
    }

    fn declare(&mut self, tok: usize) {
        let name = self.t[tok].text.clone();
        let id = self.decls.len();
        let keep = RESERVED_EXTRA.contains(&name.as_str());
        self.decls.push(Decl { name: name.clone(), keep });
        self.scopes.last_mut().unwrap().push((name, id));
        self.bind[tok] = Some(id);
    }

    fn declare_implicit(&mut self, name: &str) {
        let id = self.decls.len();
        self.decls.push(Decl { name: name.to_string(), keep: true });
        self.scopes.last_mut().unwrap().push((name.to_string(), id));
    }

    fn reference(&mut self, tok: usize) {
        let name = &self.t[tok].text;
        for sc in self.scopes.iter().rev() {
            if let Some((_, id)) = sc.iter().rev().find(|(n, _)| n == name) {
                self.bind[tok] = Some(*id);
                return;
            }
        }
    }

    fn block_follow(&self) -> bool {
        match self.peek() {
            None => true,
            Some(t) => t.k == K::Kw && matches!(t.text.as_str(), "else" | "elseif" | "end" | "until"),
        }
    }

    fn block(&mut self) -> PResult {
        while !self.block_follow() {
            if self.kw("return") {
                self.i += 1;
                if !self.block_follow() && !self.op(";") {
                    self.exprlist()?;
                }
                if self.op(";") {
                    self.i += 1;
                }
                if !self.block_follow() {
                    return Err(());
                }
                break;
            }
            self.statement()?;
        }
        Ok(())
    }

    fn scoped_block(&mut self) -> PResult {
        self.scopes.push(Vec::new());
        let r = self.block();
        self.scopes.pop();
        r
    }

    fn is_continue_stmt(&self) -> bool {
        if !self.is(K::Name, "continue") {
            return false;
        }
        match self.peek_at(1) {
            None => true,
            Some(t) => match t.k {
                K::Op => !matches!(t.text.as_str(), "=" | "," | "." | "[" | "(" | ":" | "{"),
                K::Str => false,
                _ => true,
            },
        }
    }

    fn statement(&mut self) -> PResult {
        let Some(t) = self.peek() else { return Err(()) };
        match (t.k, t.text.as_str()) {
            (K::Op, ";") => {
                self.i += 1;
            }
            (K::Op, "::") => {
                self.i += 1;
                self.skip_name()?;
                self.expect_op("::")?;
            }
            (K::Name, "goto") if self.peek_at(1).is_some_and(|t| t.k == K::Name) => {
                self.i += 1;
                self.skip_name()?;
            }
            (K::Kw, "break") => self.i += 1,
            (K::Kw, "do") => {
                self.i += 1;
                self.scoped_block()?;
                self.expect_kw("end")?;
            }
            (K::Kw, "while") => {
                self.i += 1;
                self.expr()?;
                self.expect_kw("do")?;
                self.scoped_block()?;
                self.expect_kw("end")?;
            }
            (K::Kw, "repeat") => {
                self.i += 1;
                self.scopes.push(Vec::new());
                let r = self.block().and_then(|_| self.expect_kw("until")).and_then(|_| self.expr());
                self.scopes.pop();
                r?;
            }
            (K::Kw, "if") => {
                self.i += 1;
                self.expr()?;
                self.expect_kw("then")?;
                self.scoped_block()?;
                while self.kw("elseif") {
                    self.i += 1;
                    self.expr()?;
                    self.expect_kw("then")?;
                    self.scoped_block()?;
                }
                if self.kw("else") {
                    self.i += 1;
                    self.scoped_block()?;
                }
                self.expect_kw("end")?;
            }
            (K::Kw, "for") => {
                self.i += 1;
                let mut names = vec![self.name_at()?];
                self.i += 1;
                if self.op("=") {
                    self.i += 1;
                    self.expr()?;
                    self.expect_op(",")?;
                    self.expr()?;
                    if self.op(",") {
                        self.i += 1;
                        self.expr()?;
                    }
                } else {
                    while self.op(",") {
                        self.i += 1;
                        names.push(self.name_at()?);
                        self.i += 1;
                    }
                    self.expect_kw("in")?;
                    self.exprlist()?;
                }
                self.expect_kw("do")?;
                self.scopes.push(Vec::new());
                for n in names {
                    self.declare(n);
                }
                let r = self.block();
                self.scopes.pop();
                r?;
                self.expect_kw("end")?;
            }
            (K::Kw, "function") => {
                self.i += 1;
                let first = self.name_at()?;
                self.reference(first);
                self.i += 1;
                let mut method = false;
                while self.op(".") {
                    self.i += 1;
                    self.skip_name()?;
                }
                if self.op(":") {
                    self.i += 1;
                    self.skip_name()?;
                    method = true;
                }
                self.funcbody(method)?;
            }
            (K::Kw, "local") => {
                self.i += 1;
                if self.kw("function") {
                    self.i += 1;
                    let n = self.name_at()?;
                    self.i += 1;
                    self.declare(n);
                    self.funcbody(false)?;
                } else {
                    let mut names = vec![self.name_at()?];
                    self.i += 1;
                    while self.op(",") {
                        self.i += 1;
                        names.push(self.name_at()?);
                        self.i += 1;
                    }
                    if self.op("=") {
                        self.i += 1;
                        self.exprlist()?;
                    }
                    for n in names {
                        self.declare(n);
                    }
                }
            }
            (K::Kw, "return") => return Err(()),
            _ if self.is_continue_stmt() => self.i += 1,
            _ => {
                self.suffixedexp()?;
                if self.op("=") || self.op(",") {
                    while self.op(",") {
                        self.i += 1;
                        self.suffixedexp()?;
                    }
                    self.expect_op("=")?;
                    self.exprlist()?;
                }
            }
        }
        Ok(())
    }

    fn funcbody(&mut self, method: bool) -> PResult {
        self.expect_op("(")?;
        self.scopes.push(Vec::new());
        let r = (|| {
            if method {
                self.declare_implicit("self");
            }
            if !self.op(")") {
                loop {
                    if self.op("...") {
                        self.i += 1;
                        break;
                    }
                    let n = self.name_at()?;
                    self.i += 1;
                    self.declare(n);
                    if let Some(d) = self.decls.last_mut() {
                        d.keep = true;
                    }
                    if self.op(",") {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
            }
            self.expect_op(")")?;
            self.block()?;
            self.expect_kw("end")
        })();
        self.scopes.pop();
        r
    }

    fn exprlist(&mut self) -> PResult {
        self.expr()?;
        while self.op(",") {
            self.i += 1;
            self.expr()?;
        }
        Ok(())
    }

    fn is_unop(&self) -> bool {
        self.kw("not") || self.op("-") || self.op("#")
    }

    fn is_binop(&self) -> bool {
        match self.peek() {
            Some(t) if t.k == K::Op => matches!(t.text.as_str(), "+" | "-" | "*" | "/" | "%" | "^" | ".." | "==" | "~=" | "<" | "<=" | ">" | ">="),
            Some(t) if t.k == K::Kw => matches!(t.text.as_str(), "and" | "or"),
            _ => false,
        }
    }

    fn expr(&mut self) -> PResult {
        let mut depth = 0usize;
        loop {
            while self.is_unop() {
                self.i += 1;
                depth += 1;
                if depth > 2000 {
                    return Err(());
                }
            }
            self.simpleexp()?;
            if self.is_binop() {
                self.i += 1;
                continue;
            }
            return Ok(());
        }
    }

    fn simpleexp(&mut self) -> PResult {
        let Some(t) = self.peek() else { return Err(()) };
        match (t.k, t.text.as_str()) {
            (K::Num, _) | (K::Str, _) | (K::Kw, "nil") | (K::Kw, "true") | (K::Kw, "false") | (K::Op, "...") => {
                self.i += 1;
                Ok(())
            }
            (K::Op, "{") => self.constructor(),
            (K::Kw, "function") => {
                self.i += 1;
                self.funcbody(false)
            }
            _ => self.suffixedexp(),
        }
    }

    fn primaryexp(&mut self) -> PResult {
        if let Ok(n) = self.name_at() {
            self.reference(n);
            self.i += 1;
            return Ok(());
        }
        if self.op("(") {
            self.i += 1;
            self.expr()?;
            return self.expect_op(")");
        }
        Err(())
    }

    fn suffixedexp(&mut self) -> PResult {
        self.primaryexp()?;
        loop {
            let Some(t) = self.peek() else { return Ok(()) };
            match (t.k, t.text.as_str()) {
                (K::Op, ".") => {
                    self.i += 1;
                    self.skip_name()?;
                }
                (K::Op, "[") => {
                    self.i += 1;
                    self.expr()?;
                    self.expect_op("]")?;
                }
                (K::Op, ":") => {
                    self.i += 1;
                    self.skip_name()?;
                    self.callargs()?;
                }
                (K::Op, "(") | (K::Op, "{") | (K::Str, _) => self.callargs()?,
                _ => return Ok(()),
            }
        }
    }

    fn callargs(&mut self) -> PResult {
        let Some(t) = self.peek() else { return Err(()) };
        match (t.k, t.text.as_str()) {
            (K::Str, _) => {
                self.i += 1;
                Ok(())
            }
            (K::Op, "{") => self.constructor(),
            (K::Op, "(") => {
                self.i += 1;
                if !self.op(")") {
                    self.exprlist()?;
                }
                self.expect_op(")")
            }
            _ => Err(()),
        }
    }

    fn constructor(&mut self) -> PResult {
        self.expect_op("{")?;
        while !self.op("}") {
            if self.op("[") {
                self.i += 1;
                self.expr()?;
                self.expect_op("]")?;
                self.expect_op("=")?;
                self.expr()?;
            } else if self.name_at().is_ok() && self.peek_at(1).is_some_and(|t| t.k == K::Op && t.text == "=") {
                self.i += 2;
                self.expr()?;
            } else {
                self.expr()?;
            }
            if self.op(",") || self.op(";") {
                self.i += 1;
            } else {
                break;
            }
        }
        self.expect_op("}")
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn shuffle(&mut self, v: &mut [u8]) {
        for i in (1..v.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}

struct NameGen {
    first: Vec<u8>,
    rest: Vec<u8>,
    n: u64,
}

impl NameGen {
    fn new(seed: u64) -> Self {
        let mut rng = Rng(seed | 1);
        for _ in 0..4 {
            rng.next();
        }
        let mut first: Vec<u8> = (b'a'..=b'z').chain(b'A'..=b'Z').chain([b'_']).collect();
        let mut rest: Vec<u8> = first.iter().copied().chain(b'0'..=b'9').collect();
        rng.shuffle(&mut first);
        rng.shuffle(&mut rest);
        Self { first, rest, n: 0 }
    }

    fn make(&self, mut n: u64) -> String {
        let f = self.first.len() as u64;
        let r = self.rest.len() as u64;
        let mut s = vec![self.first[(n % f) as usize]];
        n /= f;
        while n > 0 {
            n -= 1;
            s.push(self.rest[(n % r) as usize]);
            n /= r;
        }
        String::from_utf8(s).unwrap()
    }

    fn next(&mut self, used: &HashSet<&str>) -> String {
        loop {
            let s = self.make(self.n);
            self.n += 1;
            if !used.contains(s.as_str()) && !KEYWORDS.contains(&s.as_str()) && !RESERVED_EXTRA.contains(&s.as_str()) {
                return s;
            }
        }
    }
}

fn needs_space(prev_k: K, prev: &str, next: &str) -> bool {
    let a = *prev.as_bytes().last().unwrap();
    let b = next.as_bytes()[0];
    if is_ident(a) && is_ident(b) {
        return true;
    }
    if prev_k == K::Num && (b == b'.' || is_ident(b)) {
        return true;
    }
    if a == b'.' && (b == b'.' || b.is_ascii_digit()) {
        return true;
    }
    if a == b'-' && b == b'-' {
        return true;
    }
    if a == b'[' && (b == b'[' || b == b'=') {
        return true;
    }
    if matches!(a, b'=' | b'<' | b'>' | b'~') && b == b'=' {
        return true;
    }
    if a == b':' && b == b':' {
        return true;
    }
    false
}

fn emit(toks: &[Tok], names: Option<&[Option<String>]>, keep_lines: bool) -> String {
    let mut out = String::with_capacity(toks.iter().map(|t| t.text.len() + 1).sum());
    let text_of = |i: usize| -> &str { names.and_then(|n| n[i].as_deref()).unwrap_or(&toks[i].text) };
    let mut line = 1u32;
    let mut line_len = 0usize;
    let mut last: Option<usize> = None;
    for (i, t) in toks.iter().enumerate() {
        let text = text_of(i);
        if text.is_empty() {
            line = line.max(t.end_line);
            continue;
        }
        if keep_lines && t.line > line {
            for _ in line..t.line {
                out.push('\n');
            }
            line_len = 0;
        } else if let Some(pi) = last {
            if !keep_lines && line_len > 4000 && text != "(" {
                out.push('\n');
                line_len = 0;
            } else if needs_space(toks[pi].k, text_of(pi), text) {
                out.push(' ');
                line_len += 1;
            }
        }
        out.push_str(text);
        line_len += text.len();
        line = line.max(t.end_line);
        last = Some(i);
    }
    out.push('\n');
    out
}

pub fn minify(src: &str, level: Level, seed: u64) -> Option<String> {
    let toks = lex(src)?;
    if toks.is_empty() {
        return Some(String::new());
    }
    match level {
        Level::Strip => Some(emit(&toks, None, true)),
        Level::Rename | Level::Strong => {
            let mut p = Parser { t: &toks, i: 0, scopes: vec![Vec::new()], decls: Vec::new(), bind: vec![None; toks.len()] };
            p.block().ok()?;
            if p.i != toks.len() {
                return None;
            }
            let used: HashSet<&str> = toks.iter().filter(|t| t.k == K::Name).map(|t| t.text.as_str()).collect();
            let mut gen = NameGen::new(seed);
            let fresh: Vec<String> = p.decls.iter().map(|d| if d.keep { d.name.clone() } else { gen.next(&used) }).collect();
            let mut names: Vec<Option<String>> = p.bind.iter().map(|b| b.map(|id| fresh[id].clone())).collect();
            if level == Level::Strong {
                let mut taken: HashSet<&str> = used.clone();
                for f in fresh.iter() {
                    taken.insert(f.as_str());
                }
                let table = gen.next(&taken);
                let prefix = strong_pass(&toks, &mut names, &table, seed)?;
                let body = emit(&toks, Some(&names), false);
                return Some(format!("{prefix} {body}"));
            }
            Some(emit(&toks, Some(&names), false))
        }
    }
}

fn decode_str(t: &str) -> Option<Vec<u8>> {
    let b = t.as_bytes();
    if b.is_empty() {
        return None;
    }
    if b[0] == b'[' {
        let lvl = long_level(b, 0)?;
        let start = lvl + 2;
        let end = b.len().checked_sub(lvl + 2)?;
        if end < start {
            return None;
        }
        let mut body = &b[start..end];
        if body.first() == Some(&b'\r') {
            body = &body[1..];
            if body.first() == Some(&b'\n') {
                body = &body[1..];
            }
        } else if body.first() == Some(&b'\n') {
            body = &body[1..];
            if body.first() == Some(&b'\r') {
                body = &body[1..];
            }
        }
        if body.contains(&b'\r') {
            return None;
        }
        return Some(body.to_vec());
    }
    let q = b[0];
    if (q != b'"' && q != b'\'') || b.len() < 2 || b[b.len() - 1] != q {
        return None;
    }
    let body = &b[1..b.len() - 1];
    let mut out = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        let c = body[i];
        if c != b'\\' {
            if c == b'\n' || c == b'\r' {
                return None;
            }
            out.push(c);
            i += 1;
            continue;
        }
        let n = *body.get(i + 1)?;
        i += 2;
        match n {
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'r' => out.push(b'\r'),
            b'a' => out.push(7),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'v' => out.push(11),
            b'\\' => out.push(b'\\'),
            b'"' => out.push(b'"'),
            b'\'' => out.push(b'\''),
            b'0'..=b'9' => {
                let mut v = (n - b'0') as u32;
                let mut k = 0;
                while k < 2 && i < body.len() && body[i].is_ascii_digit() {
                    v = v * 10 + (body[i] - b'0') as u32;
                    i += 1;
                    k += 1;
                }
                if v > 255 {
                    return None;
                }
                out.push(v as u8);
            }
            b'x' => {
                let h = std::str::from_utf8(body.get(i..i + 2)?).ok()?;
                out.push(u8::from_str_radix(h, 16).ok()?);
                i += 2;
            }
            _ => return None,
        }
    }
    Some(out)
}

fn strong_pass(toks: &[Tok], names: &mut [Option<String>], table: &str, seed: u64) -> Option<String> {
    let mut rng = Rng(seed ^ 0x9e37_79b9_7f4a_7c15 | 1);
    let mut strings: Vec<Vec<u8>> = Vec::new();
    let mut index: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut intern = |b: Vec<u8>, strings: &mut Vec<Vec<u8>>| -> usize {
        if let Some(&i) = index.get(&b) {
            return i;
        }
        strings.push(b.clone());
        index.insert(b, strings.len());
        strings.len()
    };
    let mut in_funcname = false;
    let mut brackets: Vec<u8> = Vec::new();
    for i in 0..toks.len() {
        let t = &toks[i];
        if t.k == K::Op {
            match t.text.as_str() {
                "{" => brackets.push(b'{'),
                "(" => brackets.push(b'('),
                "[" => brackets.push(b'['),
                "}" | ")" | "]" => {
                    brackets.pop();
                }
                _ => {}
            }
        }
        if t.k == K::Kw && t.text == "function" {
            in_funcname = true;
            continue;
        }
        if in_funcname && !(t.k == K::Name || (t.k == K::Op && (t.text == "." || t.text == ":"))) {
            in_funcname = false;
        }
        match t.k {
            K::Str => {
                let Some(b) = decode_str(&t.text) else { continue };
                let n = intern(b, &mut strings);
                let call_arg = i > 0 && {
                    let p = &toks[i - 1];
                    (p.k == K::Name) || (p.k == K::Op && (p.text == ")" || p.text == "]")) || p.k == K::Str
                };
                names[i] = Some(if call_arg { format!("({table}[{n}])") } else { format!("{table}[{n}]") });
            }
            K::Num => {
                if t.text.bytes().all(|c| c.is_ascii_digit()) && t.text.len() <= 12 {
                    if let Ok(v) = t.text.parse::<u64>() {
                        let r = rng.next() % 4093 + 1;
                        names[i] = Some(format!("(0x{:X}-0x{:X})", v + r, r));
                    }
                }
            }
            K::Name if names[i].is_none() && !in_funcname => {
                let prev_dot = i > 0 && toks[i - 1].k == K::Op && toks[i - 1].text == ".";
                let next_eq = toks.get(i + 1).is_some_and(|n| n.k == K::Op && n.text == "=");
                let prev_sep = i > 0 && toks[i - 1].k == K::Op && matches!(toks[i - 1].text.as_str(), "{" | "," | ";");
                if prev_dot {
                    let n = intern(t.text.as_bytes().to_vec(), &mut strings);
                    names[i - 1] = Some(String::new());
                    names[i] = Some(format!("[{table}[{n}]]"));
                } else if next_eq && prev_sep && brackets.last() == Some(&b'{') {
                    let n = intern(t.text.as_bytes().to_vec(), &mut strings);
                    names[i] = Some(format!("[{table}[{n}]]"));
                }
            }
            _ => {}
        }
    }
    if strings.is_empty() {
        return Some(format!("local {table}={{}}"));
    }
    let key: Vec<u8> = (0..8).map(|_| (rng.next() % 251 + 1) as u8).collect();
    let mul = (rng.next() % 97 + 3) as usize;
    let blob: Vec<u8> = strings.concat();
    let mut enc = String::with_capacity(blob.len() * 4 + 2);
    enc.push('"');
    for (j, &b) in blob.iter().enumerate() {
        let e = (b as usize + key[j % 8] as usize + (j * mul) % 256) % 256;
        enc.push('\\');
        enc.push_str(&e.to_string());
    }
    enc.push('"');
    let lens: Vec<String> = strings.iter().map(|s| s.len().to_string()).collect();
    let keys: Vec<String> = key.iter().map(|k| k.to_string()).collect();
    Some(format!(
        "local {table} do local __k,__d,__l={{{}}},{},{{{}}} local __b,__c,__o,__t,__p=string.byte,string.char,{{}},{{}},1 for __j=1,#__d do __t[__j]=__c((__b(__d,__j)-__k[(__j-1)%8+1]-((__j-1)*{mul})%256)%256) end local __s=table.concat(__t) for __i=1,#__l do __o[__i]=__s:sub(__p,__p+__l[__i]-1) __p=__p+__l[__i] end {table}=__o end",
        keys.join(","),
        enc,
        lens.join(",")
    ))
}

pub fn obfuscate_strong(src: &str, seed: u64) -> Option<String> {
    let out = minify(src, Level::Strong, seed)?;
    let lua = mlua::Lua::new();
    lua.gc_stop();
    compile(&lua, src)?;
    compile(&lua, &out)?;
    Some(out)
}

fn compile(lua: &mlua::Lua, src: &str) -> Option<mlua::Function> {
    let translated = crate::syntax::translate(src);
    lua.load(translated.as_ref()).set_name("=v").into_function().ok()
}

fn stripped_dump(lua: &mlua::Lua, f: &mlua::Function) -> Option<Vec<u8>> {
    let dump: mlua::Function = lua.globals().get::<mlua::Table>("string").ok()?.get("dump").ok()?;
    let s: mlua::String = dump.call((f, true)).ok()?;
    Some(s.as_bytes().to_vec())
}

pub fn equivalent(original: &str, transformed: &str) -> Option<bool> {
    let lua = mlua::Lua::new();
    lua.gc_stop();
    let fa = compile(&lua, original)?;
    let a = stripped_dump(&lua, &fa)?;
    let Some(fb) = compile(&lua, transformed) else { return Some(false) };
    let b = stripped_dump(&lua, &fb);
    Some(b.is_some_and(|b| b == a))
}

pub fn obfuscate_checked(src: &str, level: Level, seed: u64) -> Option<String> {
    let out = minify(src, level, seed)?;
    match equivalent(src, &out) {
        Some(true) => Some(out),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> String {
        let lua = mlua::Lua::new();
        let t = crate::syntax::translate(src);
        let v: mlua::Value = lua.load(t.as_ref()).eval().unwrap();
        lua.globals().get::<mlua::Function>("tostring").unwrap().call(v).unwrap()
    }

    const SAMPLE: &str = r#"
-- header comment
local print, pairs = print, pairs
local M = {}
/* gmod block
   comment */
local function helper(a, b, ...)
    local sum = a + b // gmod line comment
    for i = 1, select('#', ...) do sum = sum + select(i, ...) end
    return sum
end
function M.add(x, y) return helper(x, y) end
function M:scaled(k) local self2 = self return self2.factor * k end
M.factor = 3
local t = { helper = 1, [2] = "two", nested = { x = 10 }, "pos" }
local acc = 0
for k, v in pairs({ a = 1, b = 2, c = 3 }) do
    if v != 2 && !(v == 5) then acc = acc + v else continue end
end
local n = 0
repeat local q = n n = q + 1 until q >= 3
local s = [[long
string]] .. "x" .. 'y\'' .. #t
local x = 5 local x = x + 1
local f = function(self) return self end
do local inner = 1 acc = acc + inner end
goto skip
acc = acc + 1000
::skip::
local up = 0
local function counter() up = up + 1 return up end
counter() counter()
return table.concat({ M.add(1, 2), M:scaled(2), t.helper, t[2], t.nested.x, t[1], acc, n, #s, x, f(7), up, 1e3, 0x10, .5 }, ",")
"#;

    #[test]
    fn strong_runs_same() {
        let expect = run(SAMPLE);
        for seed in [1u64, 7, 99, 12345] {
            let out = obfuscate_strong(SAMPLE, seed).expect("strong");
            assert!(!out.contains("helper") && !out.contains("factor") && !out.contains("nested"), "{out}");
            assert_eq!(run(&out), expect, "{out}");
        }
    }

    #[test]
    fn strip_preserves_behaviour_and_lines() {
        let out = minify(SAMPLE, Level::Strip, 1).unwrap();
        assert_eq!(run(&out), run(SAMPLE));
        assert_eq!(out.lines().count(), SAMPLE.lines().count());
        assert!(!out.contains("header comment"));
        assert!(!out.contains("gmod block"));
        assert_eq!(equivalent(SAMPLE, &out), Some(true));
    }

    #[test]
    fn rename_preserves_behaviour() {
        for seed in [1u64, 7, 0xdead_beef] {
            let out = minify(SAMPLE, Level::Rename, seed).unwrap();
            assert_eq!(run(&out), run(SAMPLE), "{out}");
            assert!(!out.contains("helper(") || out.contains("t.helper"));
            assert!(!out.contains("local sum"));
            assert!(out.contains("self"));
            assert_eq!(equivalent(SAMPLE, &out), Some(true), "{out}");
        }
        assert_ne!(minify(SAMPLE, Level::Rename, 1), minify(SAMPLE, Level::Rename, 2));
    }

    #[test]
    fn parameter_names_kept_for_debug_getlocal() {
        let src = "local function f(ply, key) local tmp = ply return tmp + key end return f(1, 2)";
        for level in [Level::Rename, Level::Strong] {
            let out = if level == Level::Strong { obfuscate_strong(src, 5).unwrap() } else { minify(src, level, 5).unwrap() };
            assert!(out.contains("ply") && out.contains("key") && !out.contains("tmp"), "{out}");
            assert_eq!(run(&out), run(src));
        }
    }

    #[test]
    fn shadowing_and_globals() {
        let src = "local print = print g = 1 local function g2() return g end local a = 1 do local a = a + 1 g = a end return g + g2() + a";
        let out = minify(src, Level::Rename, 3).unwrap();
        assert_eq!(run(&out), run(src));
        assert!(out.contains("g=") || out.contains("g ="));
        assert_eq!(equivalent(src, &out), Some(true));
    }

    #[test]
    fn define_baseclass_and_continue_member() {
        let src = "baseclass = { Get = function(n) return { name = n } end } DEFINE_BASECLASS( \"drive_base\" ) local t = { continue = 2 } return BaseClass.name .. t.continue";
        let out = obfuscate_checked(src, Level::Rename, 9).unwrap();
        assert_eq!(run(&out), "drive_base2");
    }

    #[test]
    fn separators() {
        let src = "local a = 1 local b = a .. 2 local c = 1 .. 2 local d = - -a local e = {} e[ [[k]] ] = 1 return b .. c .. d .. e.k";
        let out = obfuscate_checked(src, Level::Rename, 4).unwrap();
        assert_eq!(run(&out), run(src));
    }

    #[test]
    #[ignore]
    fn corpus() {
        let Ok(root) = std::env::var("GLUA_CORPUS") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let (mut files, mut orig_bad, mut strip_ok, mut rename_ok, mut bytes_in, mut bytes_strip, mut bytes_rename) = (0, 0, 0, 0, 0usize, 0usize, 0usize);
        let mut fails: Vec<String> = Vec::new();
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                if p.extension().and_then(|x| x.to_str()) != Some("lua") {
                    continue;
                }
                let Ok(raw) = std::fs::read(&p) else { continue };
                let src = String::from_utf8_lossy(&raw).into_owned();
                files += 1;
                if equivalent(&src, &src) != Some(true) {
                    orig_bad += 1;
                    continue;
                }
                bytes_in += src.len();
                match obfuscate_checked(&src, Level::Strip, 5) {
                    Some(o) => {
                        strip_ok += 1;
                        bytes_strip += o.len();
                    }
                    None => fails.push(format!("strip {}", p.display())),
                }
                match obfuscate_checked(&src, Level::Rename, 5) {
                    Some(o) => {
                        rename_ok += 1;
                        bytes_rename += o.len();
                    }
                    None => fails.push(format!("rename {}", p.display())),
                }
            }
        }
        println!("files {files} uncompilable {orig_bad} strip_ok {strip_ok} rename_ok {rename_ok} bytes {bytes_in} strip {bytes_strip} rename {bytes_rename}");
        for f in fails.iter().take(40) {
            println!("FAIL {f}");
        }
    }

    #[test]
    #[ignore]
    fn one_file() {
        let Ok(path) = std::env::var("GLUA_FILE") else { return };
        let src = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
        let level = if std::env::var("GLUA_RENAME").is_ok() { Level::Rename } else { Level::Strip };
        let out = minify(&src, level, 5).unwrap();
        std::fs::write(std::env::temp_dir().join("glua_a.lua"), crate::syntax::translate(&src).as_bytes()).unwrap();
        std::fs::write(std::env::temp_dir().join("glua_b.lua"), crate::syntax::translate(&out).as_bytes()).unwrap();
        std::fs::write(std::env::temp_dir().join("glua_m.lua"), out.as_bytes()).unwrap();
        println!("equiv {:?}", equivalent(&src, &out));
    }

    #[test]
    fn rejects_garbage() {
        assert!(minify("local a = `x`", Level::Strip, 0).is_none());
        assert!(minify("local = 1", Level::Rename, 0).is_none());
        assert!(obfuscate_checked("return (", Level::Strip, 0).is_none());
    }
}
