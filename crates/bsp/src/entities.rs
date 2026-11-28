#[derive(Debug, Clone, Default)]
pub struct Entity {
    pub kv: Vec<(String, String)>,
}

impl Entity {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.kv.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
    }

    pub fn classname(&self) -> &str {
        self.get("classname").unwrap_or("")
    }

    pub fn vector(&self, key: &str) -> Option<[f32; 3]> {
        let v = self.get(key)?;
        let mut it = v.split_whitespace().map(cvar_like_atof);
        Some([it.next()?, it.next()?, it.next()?])
    }
}

fn cvar_like_atof(s: &str) -> f32 {
    let end = s
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' || ((c == '-' || c == '+') && (i == 0 || s[..i].ends_with(['e', 'E'])))))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    s[..end].parse().unwrap_or(0.0)
}

pub fn parse_entities(data: &[u8]) -> Vec<Entity> {
    let end = data.iter().position(|&c| c == 0).unwrap_or(data.len());
    let text = String::from_utf8_lossy(&data[..end]);
    let mut out = Vec::new();
    let mut cur: Option<Entity> = None;
    let mut pending_key: Option<String> = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => {
                cur = Some(Entity::default());
                pending_key = None;
            }
            '}' => {
                if let Some(e) = cur.take() {
                    out.push(e);
                }
                pending_key = None;
            }
            '"' => {
                let mut s = String::new();
                for c in chars.by_ref() {
                    if c == '"' {
                        break;
                    }
                    s.push(c);
                }
                if let Some(e) = cur.as_mut() {
                    match pending_key.take() {
                        Some(k) => e.kv.push((k, s)),
                        None => pending_key = Some(s),
                    }
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entity_lump() {
        let s = b"{\n\"classname\" \"worldspawn\"\n\"skyname\" \"sky_day01_01\"\n}\n{\n\"origin\" \"1 -2.5 3\"\n\"classname\" \"info_player_start\"\n\"OnTrigger\" \"a,b,,0,-1\"\n\"OnTrigger\" \"c,d,,0,-1\"\n}\n\0";
        let e = parse_entities(s);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].classname(), "worldspawn");
        assert_eq!(e[1].vector("origin"), Some([1.0, -2.5, 3.0]));
        assert_eq!(e[1].kv.iter().filter(|(k, _)| k == "OnTrigger").count(), 2);
    }
}
