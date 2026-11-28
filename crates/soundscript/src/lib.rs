pub mod kv;

use kv::KvValue;
use proto::sound::{attn, chan, sndlvl, PITCH_HIGH, PITCH_LOW, PITCH_NORM, VOL_NORM};
use std::collections::HashMap;

pub const MANIFEST: &str = "scripts/game_sounds_manifest.txt";
pub const SOUND_CHARS: &[char] = &['*', '#', '@', '>', '<', '^', ')', '}', '$', '!', '?', '&', '~', '`', '+', '%'];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub start: f32,
    pub range: f32,
}

impl Interval {
    pub fn fixed(v: f32) -> Self {
        Self { start: v, range: 0.0 }
    }
    pub fn between(a: f32, b: f32) -> Self {
        Self { start: a, range: b - a }
    }
    pub fn min(&self) -> f32 {
        self.start.min(self.start + self.range)
    }
    pub fn max(&self) -> f32 {
        self.start.max(self.start + self.range)
    }
    pub fn sample(&self, rng: &mut Rng) -> f32 {
        if self.range == 0.0 {
            self.start
        } else {
            self.start + rng.unit() * self.range
        }
    }
}

#[derive(Debug, Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(seed.max(1))
    }
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n <= 1 {
            0
        } else {
            self.next_u32() as usize % n
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SoundEntry {
    pub name: String,
    pub channel: i32,
    pub volume: Interval,
    pub pitch: Interval,
    pub soundlevel: Interval,
    pub waves: Vec<String>,
    pub delay_msec: i32,
    pub play_to_owner_only: bool,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSound {
    pub wave: String,
    pub wave_index: usize,
    pub channel: i32,
    pub volume: f32,
    pub pitch: u32,
    pub soundlevel: u32,
    pub delay_msec: i32,
}

pub fn strip_sound_chars(wave: &str) -> &str {
    wave.trim_start_matches(SOUND_CHARS)
}

pub fn parse_channel(s: &str) -> i32 {
    match chan::from_name(s) {
        Some(c) => c as i32,
        None if s.trim().eq_ignore_ascii_case("CHAN_REPLACE") => chan::REPLACE,
        None => atoi(s),
    }
}

fn atoi(s: &str) -> i32 {
    let t = s.trim();
    let end = t.char_indices().take_while(|(i, c)| c.is_ascii_digit() || (*i == 0 && (*c == '-' || *c == '+'))).map(|(i, c)| i + c.len_utf8()).last().unwrap_or(0);
    t[..end].parse().unwrap_or(0)
}

fn atof(s: &str) -> f32 {
    let t = s.trim();
    let mut end = 0;
    let mut seen_dot = false;
    let mut seen_e = false;
    let b = t.as_bytes();
    while end < b.len() {
        let c = b[end];
        let ok = c.is_ascii_digit() || ((c == b'-' || c == b'+') && (end == 0 || matches!(b[end - 1], b'e' | b'E'))) || (c == b'.' && !seen_dot && !seen_e) || ((c == b'e' || c == b'E') && !seen_e && end > 0);
        if !ok {
            break;
        }
        seen_dot |= c == b'.';
        seen_e |= c == b'e' || c == b'E';
        end += 1;
    }
    while end > 0 && t[..end].parse::<f32>().is_err() {
        end -= 1;
    }
    t[..end].parse().unwrap_or(0.0)
}

fn named_number(tok: &str) -> Option<f32> {
    let u = tok.trim().to_ascii_uppercase();
    Some(match u.as_str() {
        "VOL_NORM" => VOL_NORM,
        "PITCH_NORM" => PITCH_NORM as f32,
        "PITCH_LOW" => PITCH_LOW as f32,
        "PITCH_HIGH" => PITCH_HIGH as f32,
        _ => {
            if let Some(l) = sndlvl::from_name(&u) {
                l as f32
            } else {
                return None;
            }
        }
    })
}

fn number(tok: &str) -> f32 {
    named_number(tok).unwrap_or_else(|| atof(tok))
}

pub fn read_interval(s: &str) -> Interval {
    let mut parts = s.split(',').filter(|p| !p.trim().is_empty());
    match parts.next() {
        None => Interval::fixed(0.0),
        Some(a) => {
            let start = number(a);
            match parts.next() {
                Some(b) => Interval::between(start, number(b)),
                None => Interval::fixed(start),
            }
        }
    }
}

pub fn parse_volume(s: &str) -> Interval {
    if s.trim().eq_ignore_ascii_case("VOL_NORM") {
        Interval::fixed(VOL_NORM)
    } else {
        read_interval(s)
    }
}

pub fn parse_pitch(s: &str) -> Interval {
    match s.trim().to_ascii_uppercase().as_str() {
        "PITCH_NORM" => Interval::fixed(PITCH_NORM as f32),
        "PITCH_LOW" => Interval::fixed(PITCH_LOW as f32),
        "PITCH_HIGH" => Interval::fixed(PITCH_HIGH as f32),
        _ => read_interval(s),
    }
}

pub fn parse_soundlevel(s: &str) -> Interval {
    let t = s.trim();
    if t.len() >= 7 && t[..7].eq_ignore_ascii_case("SNDLVL_") && !t.contains(',') {
        Interval::fixed(sndlvl::from_name(t).unwrap_or(sndlvl::NORM) as f32)
    } else {
        read_interval(t)
    }
}

fn attn_to_sndlvl(a: f32) -> f32 {
    sndlvl::from_attenuation(a) as f32
}

pub fn parse_attenuation(s: &str) -> Option<Interval> {
    let t = s.trim();
    if t.len() >= 7 && t[..7].eq_ignore_ascii_case("SNDLVL_") {
        return None;
    }
    if t.len() >= 5 && t[..5].eq_ignore_ascii_case("ATTN_") {
        return Some(Interval::fixed(attn_to_sndlvl(attn::from_name(t).unwrap_or(attn::NORM))));
    }
    let i = read_interval(t);
    let start = attn_to_sndlvl(i.start);
    let end = attn_to_sndlvl(i.start + i.range);
    Some(Interval { start, range: end - start })
}

impl SoundEntry {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            channel: chan::AUTO as i32,
            volume: Interval::fixed(VOL_NORM),
            pitch: Interval::fixed(PITCH_NORM as f32),
            soundlevel: Interval::fixed(sndlvl::NORM as f32),
            waves: Vec::new(),
            delay_msec: 0,
            play_to_owner_only: false,
            source: String::new(),
        }
    }

    pub fn with_channel(mut self, c: i32) -> Self {
        self.channel = c;
        self
    }
    pub fn with_volume(mut self, min: f32, max: f32) -> Self {
        self.volume = Interval::between(min, max);
        self
    }
    pub fn with_pitch(mut self, min: f32, max: f32) -> Self {
        self.pitch = Interval::between(min, max);
        self
    }
    pub fn with_level(mut self, min: f32, max: f32) -> Self {
        self.soundlevel = Interval::between(min, max);
        self
    }
    pub fn with_wave(mut self, w: &str) -> Self {
        self.waves.push(w.to_string());
        self
    }

    pub fn from_kv(name: &str, block: &[(String, KvValue)], source: &str) -> Self {
        let mut e = SoundEntry::new(name);
        e.source = source.to_string();
        for (k, v) in block {
            let key = k.to_ascii_lowercase();
            match (key.as_str(), v) {
                ("channel", KvValue::Str(s)) => e.channel = parse_channel(s),
                ("volume", KvValue::Str(s)) => e.volume = parse_volume(s),
                ("pitch", KvValue::Str(s)) => e.pitch = parse_pitch(s),
                ("soundlevel", KvValue::Str(s)) => e.soundlevel = parse_soundlevel(s),
                ("attenuation", KvValue::Str(s)) => {
                    if let Some(i) = parse_attenuation(s) {
                        e.soundlevel = i;
                    }
                }
                ("wave", KvValue::Str(s)) => e.waves.push(s.clone()),
                ("rndwave", KvValue::Block(b)) => {
                    for (wk, wv) in b {
                        if let (true, KvValue::Str(s)) = (wk.eq_ignore_ascii_case("wave"), wv) {
                            e.waves.push(s.clone());
                        }
                    }
                }
                ("delay_msec", KvValue::Str(s)) => e.delay_msec = atoi(s),
                ("play_to_owner_only", KvValue::Str(s)) => e.play_to_owner_only = atoi(s) != 0,
                _ => {}
            }
        }
        e
    }

    pub fn resolve(&self, rng: &mut Rng) -> Option<ResolvedSound> {
        self.resolve_wave(rng.below(self.waves.len()), rng)
    }

    pub fn resolve_wave(&self, index: usize, rng: &mut Rng) -> Option<ResolvedSound> {
        let wave = self.waves.get(index)?.clone();
        let volume = self.volume.sample(rng).clamp(0.0, 1.0);
        let pitch = self.pitch.sample(rng).clamp(0.0, 255.0) as u32;
        let soundlevel = self.soundlevel.sample(rng).max(0.0) as u32;
        Some(ResolvedSound { wave, wave_index: index, channel: self.channel, volume, pitch, soundlevel, delay_msec: self.delay_msec })
    }

    pub fn is_ranged(&self) -> bool {
        self.volume.range != 0.0 || self.pitch.range != 0.0 || self.soundlevel.range != 0.0 || self.waves.len() > 1
    }
}

#[derive(Debug, Default, Clone)]
pub struct SoundScripts {
    entries: Vec<SoundEntry>,
    index: HashMap<String, usize>,
    pub files: Vec<String>,
    pub duplicates: usize,
}

fn key(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

impl SoundScripts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn lookup(&self, name: &str) -> Option<&SoundEntry> {
        self.index.get(&key(name)).map(|&i| &self.entries[i])
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.index.get(&key(name)).copied()
    }

    pub fn entry(&self, i: usize) -> Option<&SoundEntry> {
        self.entries.get(i)
    }

    pub fn iter(&self) -> impl Iterator<Item = &SoundEntry> {
        self.entries.iter()
    }

    pub fn add(&mut self, e: SoundEntry) -> usize {
        match self.index.get(&key(&e.name)) {
            Some(&i) => {
                self.entries[i] = e;
                i
            }
            None => {
                let i = self.entries.len();
                self.index.insert(key(&e.name), i);
                self.entries.push(e);
                i
            }
        }
    }

    pub fn add_if_absent(&mut self, e: SoundEntry) -> bool {
        if self.index.contains_key(&key(&e.name)) {
            self.duplicates += 1;
            false
        } else {
            self.add(e);
            true
        }
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let Some(i) = self.index.remove(&key(name)) else { return false };
        self.entries.remove(i);
        for v in self.index.values_mut() {
            if *v > i {
                *v -= 1;
            }
        }
        true
    }

    pub fn add_file_text(&mut self, path: &str, text: &str, overwrite: bool) -> usize {
        let mut n = 0;
        for (name, v) in kv::parse(text) {
            if let KvValue::Block(b) = v {
                let e = SoundEntry::from_kv(&name, &b, path);
                if overwrite {
                    self.add(e);
                    n += 1;
                } else if self.add_if_absent(e) {
                    n += 1;
                }
            }
        }
        self.files.push(path.to_string());
        n
    }

    pub fn load_manifest(&mut self, manifest_text: &str, read: impl Fn(&str) -> Option<Vec<u8>>) -> Vec<String> {
        let mut log = Vec::new();
        for (_, v) in kv::parse(manifest_text) {
            let Some(b) = v.as_block() else { continue };
            for (k, f) in b {
                let kl = k.to_ascii_lowercase();
                if !matches!(kl.as_str(), "precache_file" | "preload_file" | "declare_file" | "autocache_file") {
                    continue;
                }
                let Some(path) = f.as_str() else { continue };
                match read(path) {
                    Some(bytes) => {
                        let n = self.add_file_text(path, &String::from_utf8_lossy(&bytes), false);
                        log.push(format!("{path}: {n} entries"));
                    }
                    None => log.push(format!("{path}: missing")),
                }
            }
        }
        log
    }

    pub fn load_vfs(&mut self, vfs: &vfs::Vfs) -> Vec<String> {
        match vfs.read(MANIFEST, vfs::PathId::Game) {
            Some(m) => self.load_manifest(&String::from_utf8_lossy(&m), |p| vfs.read(p, vfs::PathId::Game)),
            None => vec![format!("{MANIFEST}: missing")],
        }
    }

    pub fn load_level_sounds(&mut self, vfs: &vfs::Vfs, map: &str) -> Option<usize> {
        let path = format!("maps/{map}_level_sounds.txt");
        let bytes = vfs.read(&path, vfs::PathId::Game)?;
        Some(self.add_file_text(&path, &String::from_utf8_lossy(&bytes), true))
    }

    pub fn from_game_dir(game_dir: impl Into<std::path::PathBuf>) -> (Self, vfs::Vfs, Vec<String>) {
        let v = vfs::Vfs::new();
        let mut log = vfs::GameLayout { base: game_dir.into() }.mount_standard(&v);
        let mut s = SoundScripts::new();
        log.extend(s.load_vfs(&v));
        (s, v, log)
    }
}

#[cfg(test)]
mod tests;
