use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Sentence {
    pub name: String,
    pub data: String,
    pub length: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Group {
    pub name: String,
    pub first: usize,
    pub count: usize,
    lru: Vec<u8>,
    next_seq: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Sentences {
    pub list: Vec<Sentence>,
    by_name: HashMap<String, usize>,
    pub groups: Vec<Group>,
    group_by_name: HashMap<String, usize>,
}

fn parse_line_commands(data: &str) -> f32 {
    let Some(open) = data.find('{') else { return 0.0 };
    let body = &data[open + 1..];
    let body = body.split('}').next().unwrap_or("");
    let mut it = body.split_whitespace();
    let mut len = 0.0;
    while let Some(tok) = it.next() {
        if tok.eq_ignore_ascii_case("len") {
            if let Some(v) = it.next() {
                len = v.parse::<f32>().unwrap_or(0.0);
            }
        }
    }
    len
}

impl Sentences {
    pub fn parse(text: &[u8]) -> Sentences {
        let mut s = Sentences::default();
        let t = String::from_utf8_lossy(text);
        let b = t.as_bytes();
        let mut p = 0usize;
        let n = b.len();
        while p < n {
            while p < n && (b[p] <= 32) {
                p += 1;
            }
            if p >= n || b[p] == 0 {
                break;
            }
            let mut data: Option<(usize, usize)> = None;
            let mut name: Option<String> = None;
            if b[p] != b'/' {
                let st = p;
                while p < n && b[p] > 32 {
                    p += 1;
                }
                name = Some(t[st..p].to_string());
                if p < n {
                    p += 1;
                }
                let ds = p;
                while p < n && b[p] != b'\n' && b[p] != b'\r' {
                    p += 1;
                }
                data = Some((ds, p));
            } else {
                while p < n && b[p] != b'\n' && b[p] != b'\r' {
                    p += 1;
                }
            }
            if p < n {
                p += 1;
            }
            if let Some(nm) = name {
                let d = data.map(|(a, e)| t[a.min(e)..e].to_string()).unwrap_or_default();
                let length = parse_line_commands(&d);
                let idx = s.list.len();
                s.by_name.entry(nm.to_ascii_uppercase()).or_insert(idx);
                s.list.push(Sentence { name: nm, data: d, length });
            }
        }
        s.build_groups();
        s
    }

    fn build_groups(&mut self) {
        let mut cur: Option<usize> = None;
        for (i, sn) in self.list.iter().enumerate() {
            let base = sn.name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
            if base.len() == sn.name.len() {
                cur = None;
                continue;
            }
            match cur {
                Some(g) if self.groups[g].name.eq_ignore_ascii_case(&base) => self.groups[g].count += 1,
                _ => {
                    let g = self.groups.len();
                    self.group_by_name.entry(base.to_ascii_uppercase()).or_insert(g);
                    self.groups.push(Group { name: base, first: i, count: 1, lru: Vec::new(), next_seq: 0 });
                    cur = Some(g);
                }
            }
        }
    }

    pub fn index(&self, name: &str) -> Option<usize> {
        let n = name.strip_prefix('!').unwrap_or(name);
        self.by_name.get(&n.to_ascii_uppercase()).copied()
    }

    pub fn group_index(&self, name: &str) -> Option<usize> {
        self.group_by_name.get(&name.to_ascii_uppercase()).copied()
    }

    pub fn pick_random(&mut self, group: &str) -> Option<usize> {
        let g = self.group_index(group)?;
        let gr = &mut self.groups[g];
        let count = gr.count.min(255);
        if count == 0 {
            return None;
        }
        loop {
            if let Some(pos) = gr.lru.iter().position(|&x| x != 0xff) {
                let pick = gr.lru[pos] as usize;
                gr.lru[pos] = 0xff;
                return Some(gr.first + pick);
            }
            let mut v: Vec<u8> = (0..count as u8).collect();
            for _ in 0..count * 4 {
                let a = rand::random::<usize>() % count;
                let b = rand::random::<usize>() % count;
                v.swap(a, b);
            }
            gr.lru = v;
        }
    }

    pub fn pick_sequential(&mut self, group: &str, start: Option<usize>, reset: bool) -> Option<usize> {
        let g = self.group_index(group)?;
        let gr = &mut self.groups[g];
        if gr.count == 0 {
            return None;
        }
        if let Some(s) = start {
            gr.next_seq = s;
        }
        if gr.next_seq >= gr.count {
            if !reset {
                return None;
            }
            gr.next_seq = 0;
        }
        let pick = gr.next_seq;
        gr.next_seq += 1;
        Some(gr.first + pick)
    }

    pub fn words(&self, idx: usize) -> Vec<String> {
        let Some(s) = self.list.get(idx) else { return Vec::new() };
        let data = s.data.split('{').next().unwrap_or("");
        let mut dir = "vox/".to_string();
        let mut out = Vec::new();
        for raw in data.split_whitespace() {
            let mut w: String = String::new();
            let mut depth = 0;
            for c in raw.chars() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ if depth == 0 => w.push(c),
                    _ => {}
                }
            }
            let w = w.trim_end_matches([',', '.']).to_string();
            if w.is_empty() {
                continue;
            }
            if let Some(slash) = w.rfind('/') {
                dir = w[..=slash].to_string();
                let rest = &w[slash + 1..];
                if !rest.is_empty() {
                    out.push(format!("{dir}{rest}"));
                }
            } else {
                out.push(format!("{dir}{w}"));
            }
        }
        out
    }
}

pub fn wav_loops(data: &[u8]) -> bool {
    if data.len() < 12 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return false;
    }
    let mut p = 12usize;
    while p + 8 <= data.len() {
        let id = &data[p..p + 4];
        let size = u32::from_le_bytes([data[p + 4], data[p + 5], data[p + 6], data[p + 7]]) as usize;
        let body = p + 8;
        match id {
            b"cue " if body + 4 <= data.len() => {
                if u32::from_le_bytes([data[body], data[body + 1], data[body + 2], data[body + 3]]) > 0 {
                    return true;
                }
            }
            b"smpl" if body + 32 <= data.len() => {
                if u32::from_le_bytes([data[body + 28], data[body + 29], data[body + 30], data[body + 31]]) > 0 {
                    return true;
                }
            }
            _ => {}
        }
        p = body + size + (size & 1);
    }
    false
}

pub fn wav_duration(data: &[u8]) -> Option<f32> {
    if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WAVE" {
        let mut p = 12usize;
        let (mut fmt_tag, mut channels, mut rate, mut align, mut bits, mut spb) = (0u16, 1u16, 0u32, 0u16, 0u16, 0u16);
        let mut fact: Option<u32> = None;
        let mut data_len: Option<usize> = None;
        while p + 8 <= data.len() {
            let id = &data[p..p + 4];
            let size = u32::from_le_bytes(data[p + 4..p + 8].try_into().ok()?) as usize;
            let body = p + 8;
            match id {
                b"fmt " if body + 16 <= data.len() => {
                    fmt_tag = u16::from_le_bytes([data[body], data[body + 1]]);
                    channels = u16::from_le_bytes([data[body + 2], data[body + 3]]).max(1);
                    rate = u32::from_le_bytes(data[body + 4..body + 8].try_into().ok()?);
                    align = u16::from_le_bytes([data[body + 12], data[body + 13]]);
                    bits = u16::from_le_bytes([data[body + 14], data[body + 15]]);
                    if size >= 20 && body + 20 <= data.len() {
                        spb = u16::from_le_bytes([data[body + 18], data[body + 19]]);
                    }
                }
                b"fact" if body + 4 <= data.len() => fact = Some(u32::from_le_bytes(data[body..body + 4].try_into().ok()?)),
                b"data" => data_len = Some(size.min(data.len().saturating_sub(body))),
                _ => {}
            }
            p = body + size + (size & 1);
        }
        if rate == 0 {
            return None;
        }
        let dl = data_len?;
        let samples = if fmt_tag == 2 {
            if let Some(f) = fact {
                f as f64
            } else if align > 0 && spb > 0 {
                let blocks = dl / align as usize;
                (blocks * spb as usize) as f64
            } else {
                0.0
            }
        } else if align > 0 {
            (dl / align as usize) as f64
        } else if bits > 0 {
            dl as f64 / (bits as f64 / 8.0 * channels as f64)
        } else {
            0.0
        };
        return Some((samples / rate as f64) as f32);
    }
    mp3_duration(data)
}

fn mp3_duration(data: &[u8]) -> Option<f32> {
    let mut p = 0usize;
    if data.len() > 10 && &data[0..3] == b"ID3" {
        let sz = ((data[6] as usize & 0x7f) << 21) | ((data[7] as usize & 0x7f) << 14) | ((data[8] as usize & 0x7f) << 7) | (data[9] as usize & 0x7f);
        p = 10 + sz;
    }
    const BR1: [u32; 16] = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0];
    const BR2: [u32; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0];
    const SR: [[u32; 3]; 3] = [[44100, 48000, 32000], [22050, 24000, 16000], [11025, 12000, 8000]];
    let mut total = 0.0f64;
    let mut frames = 0;
    while p + 4 <= data.len() {
        if data[p] != 0xff || data[p + 1] & 0xe0 != 0xe0 {
            p += 1;
            continue;
        }
        let ver = (data[p + 1] >> 3) & 3;
        let layer = (data[p + 1] >> 1) & 3;
        let bri = (data[p + 2] >> 4) as usize;
        let sri = ((data[p + 2] >> 2) & 3) as usize;
        let pad = ((data[p + 2] >> 1) & 1) as u32;
        if layer != 1 || sri == 3 || bri == 0 || bri == 15 || ver == 1 {
            p += 1;
            continue;
        }
        let (vi, br) = match ver {
            3 => (0, BR1[bri]),
            2 => (1, BR2[bri]),
            _ => (2, BR2[bri]),
        };
        let sr = SR[vi][sri];
        let spf = if vi == 0 { 1152 } else { 576 };
        let len = (spf / 8 * br * 1000 / sr + pad) as usize;
        if len < 4 {
            break;
        }
        total += spf as f64 / sr as f64;
        frames += 1;
        p += len;
    }
    if frames == 0 {
        None
    } else {
        Some(total as f32)
    }
}

pub fn strip_sound_chars(s: &str) -> &str {
    s.trim_start_matches(['*', '#', '@', '>', '<', '^', ')', '(', '}', '$', '!', '?', '&', '~', '`', '+', '%'])
}
