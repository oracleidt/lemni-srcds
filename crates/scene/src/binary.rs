use crate::{Actor, Channel, CurveData, Event, EventType, FlexTrack, Sample, Scene, Tag};
use std::collections::HashMap;

const SCENE_IMAGE_ID: u32 = u32::from_le_bytes(*b"VSIF");
const LZMA_ID: u32 = u32::from_le_bytes(*b"LZMA");
const BVCD_TAG: u32 = u32::from_le_bytes(*b"bvcd");
const BVCD_VERSION: u8 = 4;

#[derive(Clone, Debug, Default)]
pub struct SceneSummary {
    pub msecs: u32,
    pub sounds: Vec<String>,
}

#[derive(Clone, Copy)]
struct Entry {
    offset: usize,
    length: usize,
    summary: usize,
}

pub struct SceneImage {
    data: Vec<u8>,
    strings: Vec<String>,
    entries: HashMap<u32, Entry>,
}

fn rd_i32(d: &[u8], o: usize) -> Option<i32> {
    d.get(o..o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()))
}

fn rd_u32(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..o + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
}

pub fn normalize_name(name: &str) -> String {
    let mut s: String = name.chars().map(|c| if c == '/' { '\\' } else { c.to_ascii_lowercase() }).collect();
    if !s.ends_with(".vcd") {
        if let Some(dot) = s.rfind('.') {
            if dot > s.rfind('\\').map(|x| x as isize).unwrap_or(-1) as usize || s.rfind('\\').is_none() {
                s.truncate(dot);
            }
        }
        s.push_str(".vcd");
    }
    match s.find("scenes\\") {
        Some(i) => s[i..].to_string(),
        None => s,
    }
}

pub fn name_crc(name: &str) -> u32 {
    crc32fast::hash(normalize_name(name).as_bytes())
}

fn decompress(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() >= 17 && rd_u32(raw, 0)? == LZMA_ID {
        let actual = rd_u32(raw, 4)? as u64;
        let lzma_size = rd_u32(raw, 8)? as usize;
        let props = &raw[12..17];
        let body = raw.get(17..17 + lzma_size)?;
        let mut stream = Vec::with_capacity(13 + body.len());
        stream.extend_from_slice(props);
        stream.extend_from_slice(&actual.to_le_bytes());
        stream.extend_from_slice(body);
        let mut out = Vec::with_capacity(actual as usize);
        lzma_rs::lzma_decompress(&mut std::io::Cursor::new(stream), &mut out).ok()?;
        return Some(out);
    }
    Some(raw.to_vec())
}

impl SceneImage {
    pub fn parse(data: Vec<u8>) -> Option<SceneImage> {
        if rd_u32(&data, 0)? != SCENE_IMAGE_ID {
            return None;
        }
        let version = rd_i32(&data, 4)?;
        if version != 2 && version != 3 {
            return None;
        }
        let num_scenes = rd_i32(&data, 8)?.max(0) as usize;
        let num_strings = rd_i32(&data, 12)?.max(0) as usize;
        let entry_offset = rd_i32(&data, 16)?.max(0) as usize;
        let mut strings = Vec::with_capacity(num_strings);
        for i in 0..num_strings {
            let off = rd_u32(&data, 20 + i * 4)? as usize;
            let s = data.get(off..)?;
            let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
            strings.push(String::from_utf8_lossy(&s[..end]).into_owned());
        }
        let stride = if version == 3 { 20 } else { 16 };
        let mut entries = HashMap::with_capacity(num_scenes);
        for i in 0..num_scenes {
            let b = entry_offset + i * stride;
            let crc = rd_u32(&data, b)?;
            let offset = rd_i32(&data, b + 4)?.max(0) as usize;
            let length = rd_i32(&data, b + 8)?.max(0) as usize;
            let summary = rd_i32(&data, b + 12)?.max(0) as usize;
            entries.insert(crc, Entry { offset, length, summary });
        }
        Some(SceneImage { data, strings, entries })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn string(&self, i: i32) -> &str {
        if i < 0 {
            return "";
        }
        self.strings.get(i as usize).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(&name_crc(name))
    }

    pub fn raw(&self, name: &str) -> Option<Vec<u8>> {
        let e = self.entries.get(&name_crc(name))?;
        decompress(self.data.get(e.offset..e.offset + e.length)?)
    }

    pub fn summary(&self, name: &str) -> Option<SceneSummary> {
        let e = self.entries.get(&name_crc(name))?;
        let msecs = rd_u32(&self.data, e.summary)?;
        let n = rd_i32(&self.data, e.summary + 4)?.max(0) as usize;
        let mut sounds = Vec::with_capacity(n);
        for k in 0..n {
            sounds.push(self.string(rd_i32(&self.data, e.summary + 8 + k * 4)?).to_string());
        }
        Some(SceneSummary { msecs, sounds })
    }

    pub fn load(&self, name: &str) -> Option<Scene> {
        let raw = self.raw(name)?;
        let fname = normalize_name(name);
        restore(&raw, &fname, &|i| self.string(i as i32).to_string())
    }
}

struct Buf<'a> {
    d: &'a [u8],
    p: usize,
}

impl<'a> Buf<'a> {
    fn u8(&mut self) -> Option<u8> {
        let v = *self.d.get(self.p)?;
        self.p += 1;
        Some(v)
    }
    fn i8(&mut self) -> Option<i8> {
        self.u8().map(|v| v as i8)
    }
    fn i16(&mut self) -> Option<i16> {
        let v = self.d.get(self.p..self.p + 2)?;
        self.p += 2;
        Some(i16::from_le_bytes(v.try_into().unwrap()))
    }
    fn u16(&mut self) -> Option<u16> {
        self.i16().map(|v| v as u16)
    }
    fn i32(&mut self) -> Option<i32> {
        let v = self.d.get(self.p..self.p + 4)?;
        self.p += 4;
        Some(i32::from_le_bytes(v.try_into().unwrap()))
    }
    fn f32(&mut self) -> Option<f32> {
        self.i32().map(|v| f32::from_bits(v as u32))
    }
}

fn curve(b: &mut Buf) -> Option<CurveData> {
    let c = b.u8()? as usize;
    let mut samples = Vec::with_capacity(c);
    for _ in 0..c {
        let time = b.f32()?;
        let value = b.u8()? as f32 * (1.0 / 255.0);
        samples.push(Sample { time, value, curve: 0 });
    }
    Some(CurveData { samples, edges: Default::default() })
}

fn event(b: &mut Buf, s: &dyn Fn(i16) -> String) -> Option<Event> {
    let kind = EventType::from_u8(b.i8()? as u8);
    let name = s(b.i16()?);
    let mut e = Event::new(kind, &name);
    e.start = b.f32()?;
    e.end = b.f32()?;
    e.params[0] = s(b.i16()?);
    e.params[1] = s(b.i16()?);
    e.params[2] = s(b.i16()?);
    e.ramp = curve(b)?;
    let flags = b.u8()?;
    e.resume_condition = flags & 1 != 0;
    e.lock_body_facing = flags & 2 != 0;
    e.fixed_length = flags & 4 != 0;
    e.active = flags & 8 != 0;
    e.force_short_movement = flags & 16 != 0;
    e.play_over_script = flags & 32 != 0;
    e.distance_to_target = b.f32()?;
    let n = b.u8()?;
    for _ in 0..n {
        let name = s(b.i16()?);
        let p = b.u8()? as f32 * (1.0 / 255.0);
        e.relative_tags.push(Tag { name, percentage: p, linear: false });
    }
    let n = b.u8()?;
    for _ in 0..n {
        let name = s(b.i16()?);
        let p = b.u8()? as f32 * (1.0 / 255.0);
        e.timing_tags.push(Tag { name, percentage: p, linear: false });
    }
    for ty in 0..2 {
        let n = b.u8()?;
        for _ in 0..n {
            let name = s(b.i16()?);
            let p = b.u16()? as f32 * (1.0 / 4096.0);
            add_abs_tag(&mut e, ty, name, p);
        }
    }
    if kind == EventType::Gesture {
        let d = b.f32()?;
        if d != -1.0 {
            e.gesture_duration = d;
        }
    }
    if b.i8()? == 1 {
        let tag = s(b.i16()?);
        let wav = s(b.i16()?);
        e.relative_tag = Some((tag, wav));
    }
    let nt = b.u8()?;
    for _ in 0..nt {
        let name = s(b.i16()?);
        let flags = b.u8()?;
        let min = b.f32()?;
        let max = b.f32()?;
        let mut t = FlexTrack { name, active: flags & 1 != 0, combo: flags & 2 != 0, min, max, samples: [Vec::new(), Vec::new()], edges: Default::default() };
        let c = b.i16()?.max(0) as usize;
        for _ in 0..c {
            let time = b.f32()?;
            let value = b.u8()? as f32 * (1.0 / 255.0);
            let curve = b.u16()?;
            t.samples[0].push(Sample { time, value, curve });
        }
        if t.combo {
            let c = b.u16()? as usize;
            for _ in 0..c {
                let time = b.f32()?;
                let value = b.u8()? as f32 * (1.0 / 255.0);
                let curve = b.u16()?;
                t.samples[1].push(Sample { time, value, curve });
            }
        }
        e.tracks.push(t);
    }
    if kind == EventType::Loop {
        e.loop_count = b.i8()? as i32;
    }
    if kind == EventType::Speak {
        e.cc_type = b.i8()? as u8;
        e.cc_token = s(b.i16()?);
        e.cc_flags = b.i8()? as u8;
    }
    Some(e)
}

pub(crate) fn add_abs_tag(e: &mut Event, ty: usize, name: String, p: f32) {
    let v = &mut e.abs_tags[ty];
    v.push(Tag { name, percentage: p, linear: false });
    let n = v.len();
    for i in 0..n {
        for j in i + 1..n {
            if v[i].percentage > v[j].percentage {
                v.swap(i, j);
            }
        }
    }
}

pub fn restore(data: &[u8], filename: &str, strings: &dyn Fn(i16) -> String) -> Option<Scene> {
    let mut b = Buf { d: data, p: 0 };
    if b.i32()? as u32 != BVCD_TAG {
        return None;
    }
    if b.u8()? != BVCD_VERSION {
        return None;
    }
    b.i32()?;
    let mut sc = Scene::new(filename);
    let ne = b.u8()?;
    for _ in 0..ne {
        let e = event(&mut b, strings)?;
        sc.events.push(e);
    }
    let na = b.u8()?;
    for ai in 0..na as usize {
        let name = strings(b.i16()?);
        let nc = b.u8()?;
        let mut channels = Vec::with_capacity(nc as usize);
        for ci in 0..nc as usize {
            let cname = strings(b.i16()?);
            let nev = b.u8()?;
            let mut evs = Vec::with_capacity(nev as usize);
            for _ in 0..nev {
                let mut e = event(&mut b, strings)?;
                e.actor = Some(ai);
                e.channel = Some(ci);
                evs.push(sc.events.len());
                sc.events.push(e);
            }
            let active = b.i8()? == 1;
            channels.push(Channel { name: cname, events: evs, active });
        }
        let active = b.i8()? == 1;
        sc.actors.push(Actor { name, channels, active, faceposer_model: String::new() });
    }
    sc.ramp = curve(&mut b)?;
    sc.ignore_phonemes = b.u8()? != 0;
    sc.finish_load(true);
    Some(sc)
}
