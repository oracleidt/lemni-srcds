use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tok {
    Ident,
    Keyword(Kw),
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kw {
    Function,
    Do,
    While,
    For,
    If,
    Repeat,
    Until,
    End,
    Continue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Block {
    Function,
    Plain,
    Loop(usize),
    If,
    Repeat(usize),
}

#[derive(Debug, Clone, Copy)]
struct Frame {
    block: Block,
    direct_return: Option<usize>,
}

fn sig(last: &mut [u8; 2], c: u8) {
    last[1] = last[0];
    last[0] = c;
}

struct Edit {
    start: usize,
    end: usize,
    text: String,
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c >= 0x80
}

fn is_ident(c: u8) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

fn long_bracket_level(s: &[u8], i: usize) -> Option<usize> {
    if s.get(i) != Some(&b'[') {
        return None;
    }
    let mut j = i + 1;
    let mut level = 0;
    while s.get(j) == Some(&b'=') {
        level += 1;
        j += 1;
    }
    if s.get(j) == Some(&b'[') {
        Some(level)
    } else {
        None
    }
}

fn find_long_close(s: &[u8], from: usize, level: usize) -> usize {
    let mut i = from;
    while i < s.len() {
        if s[i] == b']' {
            let mut j = i + 1;
            let mut l = 0;
            while s.get(j) == Some(&b'=') {
                l += 1;
                j += 1;
            }
            if l == level && s.get(j) == Some(&b']') {
                return j + 1;
            }
        }
        i += 1;
    }
    s.len()
}

fn safe_long_level(content: &[u8]) -> usize {
    let mut level = 0;
    loop {
        let close: Vec<u8> = std::iter::once(b']').chain(std::iter::repeat_n(b'=', level)).chain(std::iter::once(b']')).collect();
        if !content.windows(close.len()).any(|w| w == close.as_slice()) {
            return level;
        }
        level += 1;
    }
}

pub fn needs_translation(src: &str) -> bool {
    let b = src.as_bytes();
    b.windows(2).any(|w| w == b"!=" || w == b"&&" || w == b"||" || w == b"//" || w == b"/*") || b.contains(&b'!') || src.contains("continue") || src.contains("DEFINE_BASECLASS")
}

pub fn translate(src: &str) -> Cow<'_, str> {
    if !needs_translation(src) {
        return Cow::Borrowed(src);
    }
    let s = src.as_bytes();
    let mut edits: Vec<Edit> = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut pending_loops = 0usize;
    let mut loop_ids = 0usize;
    let mut used_labels: Vec<bool> = Vec::new();
    let mut prev_tok = Tok::Other;
    let mut last_sig: [u8; 2] = [0, 0];
    let mut last_word: &str = "";
    let mut i = 0usize;
    let n = s.len();
    if s.starts_with(b"#") {
        while i < n && s[i] != b'\n' {
            i += 1;
        }
    }
    while i < n {
        let c = s[i];
        match c {
            b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c => {
                i += 1;
            }
            b'-' if s.get(i + 1) == Some(&b'-') => {
                if let Some(level) = long_bracket_level(s, i + 2) {
                    i = find_long_close(s, i + 4 + level, level);
                } else {
                    while i < n && s[i] != b'\n' {
                        i += 1;
                    }
                }
            }
            b'/' if s.get(i + 1) == Some(&b'/') => {
                let start = i;
                while i < n && s[i] != b'\n' {
                    i += 1;
                }
                let body = &src[start + 2..i];
                let body_b = body.as_bytes();
                let text = if body_b.first() == Some(&b'[') && long_bracket_level(body_b, 0).is_some() { format!("-- {body}") } else { format!("--{body}") };
                edits.push(Edit { start, end: i, text });
            }
            b'/' if s.get(i + 1) == Some(&b'*') => {
                let start = i;
                let mut j = i + 2;
                while j + 1 < n && !(s[j] == b'*' && s[j + 1] == b'/') {
                    j += 1;
                }
                let content_end = j.min(n);
                let end = if j + 1 < n { j + 2 } else { n };
                let content = &s[start + 2..content_end];
                let level = safe_long_level(content);
                let eq = "=".repeat(level);
                let text = format!("--[{eq}[{}]{eq}]", &src[start + 2..content_end]);
                edits.push(Edit { start, end, text });
                i = end;
            }
            b'"' | b'\'' => {
                let q = c;
                i += 1;
                while i < n && s[i] != q {
                    if s[i] == b'\\' {
                        i += 1;
                        if s.get(i) == Some(&b'z') {
                            i += 1;
                            continue;
                        }
                    } else if s[i] == b'\n' {
                        break;
                    }
                    i += 1;
                }
                i += 1;
                prev_tok = Tok::Other;
                sig(&mut last_sig, b'"');
                last_word = "";
            }
            b'[' if long_bracket_level(s, i).is_some() => {
                let level = long_bracket_level(s, i).unwrap();
                i = find_long_close(s, i + 2 + level, level);
                prev_tok = Tok::Other;
                sig(&mut last_sig, b'"');
                last_word = "";
            }
            b'!' if s.get(i + 1) == Some(&b'=') => {
                edits.push(Edit { start: i, end: i + 2, text: "~=".into() });
                i += 2;
                prev_tok = Tok::Other;
            }
            b'!' => {
                let lead = if i > 0 && is_ident(s[i - 1]) { " " } else { "" };
                let trail = if s.get(i + 1).is_some_and(|&c| is_ident(c) || c == b'(' || c == b'"' || c == b'\'' || c == b'{' || c == b'[' || c == b'!' || c == b'-' || c == b'#') { " " } else { " " };
                edits.push(Edit { start: i, end: i + 1, text: format!("{lead}not{trail}") });
                i += 1;
                prev_tok = Tok::Other;
            }
            b'&' if s.get(i + 1) == Some(&b'&') => {
                edits.push(Edit { start: i, end: i + 2, text: " and ".into() });
                i += 2;
                prev_tok = Tok::Other;
            }
            b'|' if s.get(i + 1) == Some(&b'|') => {
                edits.push(Edit { start: i, end: i + 2, text: " or ".into() });
                i += 2;
                prev_tok = Tok::Other;
            }
            b'0'..=b'9' => {
                sig(&mut last_sig, b'0');
                last_word = "";
                i += 1;
                while i < n && (is_ident(s[i]) || s[i] == b'.' || ((s[i] == b'-' || s[i] == b'+') && matches!(s[i - 1], b'e' | b'E' | b'p' | b'P'))) {
                    if s[i] == b'.' && s.get(i + 1) == Some(&b'.') {
                        break;
                    }
                    i += 1;
                }
                prev_tok = Tok::Other;
            }
            c if is_ident_start(c) => {
                let start = i;
                while i < n && is_ident(s[i]) {
                    i += 1;
                }
                let word = &src[start..i];
                let after_dot = (last_sig[0] == b'.' && last_sig[1] != b'.') || (last_sig[0] == b':' && last_sig[1] != b':');
                let is_label_use = last_word == "goto" || (last_sig[0] == b':' && last_sig[1] == b':') || next_is_label_close(s, i);
                let kw = if after_dot {
                    None
                } else {
                    match word {
                        "function" => Some(Kw::Function),
                        "do" => Some(Kw::Do),
                        "while" => Some(Kw::While),
                        "for" => Some(Kw::For),
                        "if" => Some(Kw::If),
                        "repeat" => Some(Kw::Repeat),
                        "until" => Some(Kw::Until),
                        "end" => Some(Kw::End),
                        "continue" if !is_label_use => Some(Kw::Continue),
                        "break" => {
                            if let Some(f) = stack.last_mut() {
                                f.direct_return = Some(start);
                            }
                            None
                        }
                        "return" => {
                            if let Some(f) = stack.last_mut() {
                                f.direct_return = Some(start);
                            }
                            None
                        }
                        _ => None,
                    }
                };
                if word == "DEFINE_BASECLASS" && !after_dot {
                    edits.push(Edit { start, end: i, text: "local BaseClass = baseclass.Get".into() });
                }
                match kw {
                    Some(Kw::Function) => stack.push(Frame { block: Block::Function, direct_return: None }),
                    Some(Kw::While) | Some(Kw::For) => pending_loops += 1,
                    Some(Kw::Do) => {
                        if pending_loops > 0 {
                            pending_loops -= 1;
                            used_labels.push(false);
                            stack.push(Frame { block: Block::Loop(loop_ids), direct_return: None });
                            loop_ids += 1;
                        } else {
                            stack.push(Frame { block: Block::Plain, direct_return: None });
                        }
                    }
                    Some(Kw::If) => stack.push(Frame { block: Block::If, direct_return: None }),
                    Some(Kw::Repeat) => {
                        used_labels.push(false);
                        stack.push(Frame { block: Block::Repeat(loop_ids), direct_return: None });
                        loop_ids += 1;
                    }
                    Some(Kw::End) | Some(Kw::Until) => {
                        if let Some(f) = stack.pop() {
                            if let Block::Loop(id) | Block::Repeat(id) = f.block {
                                if used_labels[id] {
                                    let mut text = String::new();
                                    if let Some(r) = f.direct_return {
                                        edits.push(Edit { start: r, end: r, text: "do ".into() });
                                        text.push_str("end ");
                                    }
                                    text.push_str(&format!("::__lemni_continue_{id}:: "));
                                    edits.push(Edit { start, end: start, text });
                                }
                            }
                        } else {
                            stack.clear();
                        }
                    }
                    Some(Kw::Continue) => {
                        let target = stack.iter().rev().map(|f| f.block).take_while(|b| *b != Block::Function).find_map(|b| match b {
                            Block::Loop(id) | Block::Repeat(id) => Some(id),
                            _ => None,
                        });
                        if let Some(id) = target {
                            used_labels[id] = true;
                            edits.push(Edit { start, end: i, text: format!("goto __lemni_continue_{id}") });
                        }
                    }
                    None => {}
                }
                prev_tok = if kw.is_some() { Tok::Keyword(kw.unwrap()) } else { Tok::Ident };
                sig(&mut last_sig, b'a');
                last_word = word;
            }
            _ => {
                sig(&mut last_sig, c);
                last_word = "";
                i += 1;
                prev_tok = Tok::Other;
            }
        }
    }
    let _ = prev_tok;
    if edits.is_empty() {
        return Cow::Borrowed(src);
    }
    edits.sort_by_key(|e| (e.start, e.end));
    let mut out = String::with_capacity(src.len() + edits.len() * 8);
    let mut pos = 0;
    for e in edits {
        if e.start < pos {
            continue;
        }
        out.push_str(&src[pos..e.start]);
        out.push_str(&e.text);
        pos = e.end;
    }
    out.push_str(&src[pos..]);
    Cow::Owned(out)
}

fn next_is_label_close(s: &[u8], end: usize) -> bool {
    let mut k = end;
    while k < s.len() && matches!(s[k], b' ' | 9) {
        k += 1;
    }
    k + 1 < s.len() && &s[k..k + 2] == b"::"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> mlua::Result<String> {
        let lua = mlua::Lua::new();
        let t = translate(src);
        let v: mlua::Value = lua.load(t.as_ref()).eval()?;
        let s: String = lua.globals().get::<mlua::Function>("tostring")?.call(v)?;
        Ok(s)
    }

    #[test]
    fn operators() {
        let src = "local a, b = 1, 2 if a != b && !(a == 3) || false then return 'ok' end return 'bad'";
        assert_eq!(run(src).unwrap(), "ok");
        assert_eq!(run("local x = nil return !x").unwrap(), "true");
        assert_eq!(run("local t = {} return !t.k").unwrap(), "true");
    }

    #[test]
    fn comments_preserve_lines() {
        let src = "local a = 1 // comment\n/* multi\nline ]] */ local b = 2\nerror('x')";
        let lua = mlua::Lua::new();
        let err = lua.load(translate(src).as_ref()).set_name("t").exec().unwrap_err().to_string();
        assert!(err.contains(":4:"), "{err}");
    }

    #[test]
    fn strings_untouched() {
        let src = r#"return "a != b && c || !d // e /* f */" .. 'x' .. [[ != ]]"#;
        assert_eq!(run(src).unwrap(), "a != b && c || !d // e /* f */x != ");
    }

    #[test]
    fn continue_in_loops() {
        let src = "local s = 0 for i = 1, 10 do if i % 2 == 0 then continue end local q = i s = s + q end
            local k = 0 while k < 5 do k = k + 1 if k == 3 then continue end s = s + 100 end
            for _, v in ipairs({1,2,3}) do for j = 1, 3 do if j == 2 then continue end s = s + 1000 end end
            return s";
        assert_eq!(run(src).unwrap(), (25 + 400 + 6000).to_string());
    }

    #[test]
    fn continue_respects_function_boundary_and_members() {
        let src = "local t = {continue = 5} local f = function() for i=1,2 do continue end return t.continue end return f()";
        assert_eq!(run(src).unwrap(), "5");
    }

    #[test]
    fn continue_with_trailing_return_and_goto_labels() {
        let src = "local s = 0 for i = 1, 5 do if i == 2 then continue end if i == 4 then return s end s = s + i end return -1";
        assert_eq!(run(src).unwrap(), "4");
        let src2 = "local s = 0 for i = 1, 3 do if i == 2 then goto continue end s = s + i ::continue:: end return s";
        assert_eq!(run(src2).unwrap(), "4");
    }

    #[test]
    fn define_baseclass_macro() {
        let src = "baseclass = { Get = function(n) return { name = n } end } DEFINE_BASECLASS( \"drive_base\" ) return BaseClass.name";
        assert_eq!(run(src).unwrap(), "drive_base");
    }

    #[test]
    fn untouched_returns_borrowed() {
        assert!(matches!(translate("local a = 1 return a"), Cow::Borrowed(_)));
    }
}
