use crate::msg::{Bits, Msg};
use bitbuf::{BitReader, BitWriter};

pub const SOUND_INDEX_BITS: u32 = 14;
pub const SOUND_FLAG_BITS: u32 = 12;
pub const SOUND_CHANNEL_BITS: u32 = 3;
pub const SOUND_SEQNUMBER_BITS: u32 = 10;
pub const SOUND_SEQNUMBER_MASK: u32 = (1 << SOUND_SEQNUMBER_BITS) - 1;
pub const SOUND_VOLUME_BITS: u32 = 7;
pub const SNDLVL_BITS: u32 = 9;
pub const SOUND_PITCH_BITS: u32 = 8;
pub const SOUND_DSP_BITS: u32 = 8;
pub const SOUND_DELAY_BITS: u32 = 13;
pub const SOUND_ORIGIN_BITS: u32 = 12;
pub const SOUND_SPEAKER_BITS: u32 = 14;
pub const SOUND_ENTITY_SHORT_BITS: u32 = 5;
pub const SOUND_ENTITY_BITS: u32 = 13;
pub const SOUND_DELAY_OFFSET: f64 = 0.1f32 as f64;
pub const MAX_SOUND_DELAY_MSEC: i32 = 1 << (SOUND_DELAY_BITS - 1);
pub const MAX_UNRELIABLE_SOUNDS_PER_PACKET: usize = 32;
pub const MAX_UNRELIABLE_SOUNDS_PER_PACKET_LOOPBACK: usize = 255;

pub mod flags {
    pub const NOFLAGS: u32 = 0;
    pub const CHANGE_VOL: u32 = 1 << 0;
    pub const CHANGE_PITCH: u32 = 1 << 1;
    pub const STOP: u32 = 1 << 2;
    pub const SPAWNING: u32 = 1 << 3;
    pub const DELAY: u32 = 1 << 4;
    pub const STOP_LOOPING: u32 = 1 << 5;
    pub const SPEAKER: u32 = 1 << 6;
    pub const SHOULDPAUSE: u32 = 1 << 7;
    pub const IGNORE_PHONEMES: u32 = 1 << 8;
    pub const IGNORE_NAME: u32 = 1 << 9;
    pub const DO_NOT_OVERWRITE_EXISTING_ON_CHANNEL: u32 = 1 << 10;
}

pub mod chan {
    pub const REPLACE: i32 = -1;
    pub const AUTO: u32 = 0;
    pub const WEAPON: u32 = 1;
    pub const VOICE: u32 = 2;
    pub const ITEM: u32 = 3;
    pub const BODY: u32 = 4;
    pub const STREAM: u32 = 5;
    pub const STATIC: u32 = 6;
    pub const VOICE2: u32 = 7;
    pub const VOICE_BASE: u32 = 8;
    pub const USER_BASE: u32 = VOICE_BASE + 128;

    pub fn from_name(s: &str) -> Option<u32> {
        Some(match s.trim().to_ascii_uppercase().as_str() {
            "CHAN_AUTO" => AUTO,
            "CHAN_WEAPON" => WEAPON,
            "CHAN_VOICE" => VOICE,
            "CHAN_ITEM" => ITEM,
            "CHAN_BODY" => BODY,
            "CHAN_STREAM" => STREAM,
            "CHAN_STATIC" => STATIC,
            "CHAN_VOICE2" => VOICE2,
            "CHAN_VOICE_BASE" => VOICE_BASE,
            "CHAN_USER_BASE" => USER_BASE,
            _ => return None,
        })
    }
}

pub mod sndlvl {
    pub const NONE: u32 = 0;
    pub const IDLE: u32 = 60;
    pub const TALKING: u32 = 80;
    pub const STATIC: u32 = 66;
    pub const NORM: u32 = 75;
    pub const GUNFIRE: u32 = 140;

    pub fn from_name(s: &str) -> Option<u32> {
        let u = s.trim().to_ascii_uppercase();
        Some(match u.as_str() {
            "SNDLVL_NONE" => 0,
            "SNDLVL_20DB" => 20,
            "SNDLVL_25DB" => 25,
            "SNDLVL_30DB" => 30,
            "SNDLVL_35DB" => 35,
            "SNDLVL_40DB" => 40,
            "SNDLVL_45DB" => 45,
            "SNDLVL_50DB" => 50,
            "SNDLVL_55DB" => 55,
            "SNDLVL_IDLE" => 60,
            "SNDLVL_60DB" => 60,
            "SNDLVL_65DB" => 65,
            "SNDLVL_STATIC" => 66,
            "SNDLVL_70DB" => 70,
            "SNDLVL_NORM" => 75,
            "SNDLVL_75DB" => 75,
            "SNDLVL_80DB" => 80,
            "SNDLVL_TALKING" => 80,
            "SNDLVL_85DB" => 85,
            "SNDLVL_90DB" => 90,
            "SNDLVL_95DB" => 95,
            "SNDLVL_100DB" => 100,
            "SNDLVL_105DB" => 105,
            "SNDLVL_110DB" => 110,
            "SNDLVL_120DB" => 120,
            "SNDLVL_130DB" => 130,
            "SNDLVL_GUNFIRE" => 140,
            "SNDLVL_140DB" => 140,
            "SNDLVL_150DB" => 150,
            "SNDLVL_180DB" => 180,
            _ => {
                let rest = u.strip_prefix("SNDLVL_")?.strip_suffix("DB")?;
                return rest.parse().ok();
            }
        })
    }

    pub fn from_attenuation(a: f32) -> u32 {
        if a > 0.0 {
            (50.0 + 20.0 / a) as u32
        } else {
            0
        }
    }

    pub fn to_attenuation(l: u32) -> f32 {
        if l > 50 {
            20.0 / (l as f32 - 50.0)
        } else if l == 0 {
            0.0
        } else {
            4.0
        }
    }
}

pub mod attn {
    pub const NONE: f32 = 0.0;
    pub const NORM: f32 = 0.8;
    pub const IDLE: f32 = 2.0;
    pub const STATIC: f32 = 1.25;
    pub const RICOCHET: f32 = 1.5;
    pub const GUNFIRE: f32 = 0.27;

    pub fn from_name(s: &str) -> Option<f32> {
        Some(match s.trim().to_ascii_uppercase().as_str() {
            "ATTN_NONE" => NONE,
            "ATTN_NORM" => NORM,
            "ATTN_IDLE" => IDLE,
            "ATTN_STATIC" => STATIC,
            "ATTN_RICOCHET" => RICOCHET,
            "ATTN_GUNFIRE" => GUNFIRE,
            _ => return None,
        })
    }
}

pub const PITCH_NORM: u32 = 100;
pub const PITCH_LOW: u32 = 95;
pub const PITCH_HIGH: u32 = 120;
pub const VOL_NORM: f32 = 1.0;

#[derive(Debug, Clone, PartialEq)]
pub struct SoundInfo {
    pub sequence: u32,
    pub entity: i32,
    pub channel: u32,
    pub origin: [f32; 3],
    pub volume: f32,
    pub soundlevel: u32,
    pub pitch: u32,
    pub special_dsp: u32,
    pub flags: u32,
    pub sound_num: u32,
    pub delay: f64,
    pub is_sentence: bool,
    pub is_ambient: bool,
    pub speaker: i32,
}

impl Default for SoundInfo {
    fn default() -> Self {
        Self {
            sequence: 0,
            entity: 0,
            channel: chan::STATIC,
            origin: [0.0; 3],
            volume: VOL_NORM,
            soundlevel: sndlvl::NORM,
            pitch: PITCH_NORM,
            special_dsp: 0,
            flags: 0,
            sound_num: 0,
            delay: 0.0,
            is_sentence: false,
            is_ambient: false,
            speaker: -1,
        }
    }
}

pub mod field {
    pub const ENTITY: u32 = 1 << 0;
    pub const SOUND_NUM: u32 = 1 << 1;
    pub const FLAGS: u32 = 1 << 2;
    pub const CHANNEL: u32 = 1 << 3;
    pub const SEQ_SAME: u32 = 1 << 4;
    pub const SEQ_INC: u32 = 1 << 5;
    pub const VOLUME: u32 = 1 << 6;
    pub const SOUNDLEVEL: u32 = 1 << 7;
    pub const PITCH: u32 = 1 << 8;
    pub const DSP: u32 = 1 << 9;
    pub const DELAY: u32 = 1 << 10;
    pub const ORIGIN_X: u32 = 1 << 11;
    pub const ORIGIN_Y: u32 = 1 << 12;
    pub const ORIGIN_Z: u32 = 1 << 13;
    pub const SPEAKER: u32 = 1 << 14;
}

pub fn encode_volume(v: f32) -> u32 {
    ((v * 127.0f32) as i64 as u32) & ((1 << SOUND_VOLUME_BITS) - 1)
}

pub fn decode_volume(n: u32) -> f32 {
    let mut v = n as f32 / 127.0f32;
    for _ in 0..4 {
        if encode_volume(v) >= n {
            break;
        }
        v = f32::from_bits(v.to_bits() + 1);
    }
    v
}

pub fn encode_origin(v: f32) -> i32 {
    (v * 0.125f32) as i32
}

pub fn decode_origin(n: i32) -> f32 {
    n as f32 * 8.0
}

pub fn encode_delay(delay: f64) -> (i32, f64) {
    let d = delay + SOUND_DELAY_OFFSET;
    let ms = (d * 1000.0) as i32;
    let wire = if ms < -10 * MAX_SOUND_DELAY_MSEC {
        -MAX_SOUND_DELAY_MSEC
    } else if ms > MAX_SOUND_DELAY_MSEC {
        MAX_SOUND_DELAY_MSEC
    } else if ms < 0 {
        ms / 10
    } else {
        ms
    };
    (wire, d)
}

pub fn decode_delay(wire: i32) -> f64 {
    let ms = if wire < 0 { wire * 10 } else { wire };
    let bias = if wire < 0 { -5.0 } else { 0.5 };
    (ms as f64 + bias) / 1000.0 - SOUND_DELAY_OFFSET
}

fn delta_u(w: &mut BitWriter, present: bool, v: u32, bits: u32) {
    w.write_bit(present);
    if present {
        w.write_ubits(v, bits);
    }
}

fn delta_s(w: &mut BitWriter, present: bool, v: i32, bits: u32) {
    w.write_bit(present);
    if present {
        w.write_sbits(v, bits);
    }
}

impl SoundInfo {
    pub fn clear_stop_fields(&mut self) {
        self.volume = 0.0;
        self.soundlevel = sndlvl::NONE;
        self.pitch = PITCH_NORM;
        self.special_dsp = 0;
        self.delay = 0.0;
        self.sequence = 0;
        self.origin = [0.0; 3];
        self.speaker = -1;
    }

    pub fn is_stop(&self) -> bool {
        self.flags == flags::STOP
    }

    pub fn changed_fields(&self, prev: &SoundInfo) -> u32 {
        let mut f = 0;
        if self.entity != prev.entity {
            f |= field::ENTITY;
        }
        if self.sound_num != prev.sound_num {
            f |= field::SOUND_NUM;
        }
        if self.flags != prev.flags {
            f |= field::FLAGS;
        }
        if self.channel != prev.channel {
            f |= field::CHANNEL;
        }
        if self.is_stop() {
            return f;
        }
        if self.sequence == prev.sequence {
            f |= field::SEQ_SAME;
        } else if self.sequence == prev.sequence.wrapping_add(1) {
            f |= field::SEQ_INC;
        }
        if self.volume != prev.volume {
            f |= field::VOLUME;
        }
        if self.soundlevel != prev.soundlevel {
            f |= field::SOUNDLEVEL;
        }
        if self.pitch != prev.pitch {
            f |= field::PITCH;
        }
        if self.special_dsp != prev.special_dsp {
            f |= field::DSP;
        }
        if self.delay != prev.delay {
            f |= field::DELAY;
        }
        if self.origin[0] != prev.origin[0] {
            f |= field::ORIGIN_X;
        }
        if self.origin[1] != prev.origin[1] {
            f |= field::ORIGIN_Y;
        }
        if self.origin[2] != prev.origin[2] {
            f |= field::ORIGIN_Z;
        }
        if self.speaker != prev.speaker {
            f |= field::SPEAKER;
        }
        f
    }

    pub fn write_delta(&self, prev: &SoundInfo, w: &mut BitWriter) -> SoundInfo {
        self.write_fields(self.changed_fields(prev), w)
    }

    pub fn write_fields(&self, f: u32, w: &mut BitWriter) -> SoundInfo {
        let mut after = self.clone();
        if f & field::ENTITY != 0 {
            w.write_bit(true);
            if self.entity > 31 {
                w.write_bit(false);
                w.write_ubits(self.entity as u32, SOUND_ENTITY_BITS);
            } else {
                w.write_bit(true);
                w.write_ubits(self.entity as u32, SOUND_ENTITY_SHORT_BITS);
            }
        } else {
            w.write_bit(false);
        }
        delta_u(w, f & field::SOUND_NUM != 0, self.sound_num, SOUND_INDEX_BITS);
        delta_u(w, f & field::FLAGS != 0, self.flags, SOUND_FLAG_BITS);
        delta_u(w, f & field::CHANNEL != 0, self.channel, SOUND_CHANNEL_BITS);
        w.write_bit(self.is_ambient);
        w.write_bit(self.is_sentence);
        if self.is_stop() {
            after.clear_stop_fields();
            return after;
        }
        if f & field::SEQ_SAME != 0 {
            w.write_bit(true);
        } else if f & field::SEQ_INC != 0 {
            w.write_bit(false);
            w.write_bit(true);
        } else {
            w.write_ubits(0, 2);
            w.write_ubits(self.sequence & SOUND_SEQNUMBER_MASK, SOUND_SEQNUMBER_BITS);
        }
        delta_u(w, f & field::VOLUME != 0, encode_volume(self.volume), SOUND_VOLUME_BITS);
        delta_u(w, f & field::SOUNDLEVEL != 0, self.soundlevel, SNDLVL_BITS);
        delta_u(w, f & field::PITCH != 0, self.pitch, SOUND_PITCH_BITS);
        delta_u(w, f & field::DSP != 0, self.special_dsp, SOUND_DSP_BITS);
        if f & field::DELAY != 0 {
            let (wire, mutated) = encode_delay(self.delay);
            after.delay = mutated;
            delta_s(w, true, wire, SOUND_DELAY_BITS);
        } else {
            w.write_bit(false);
        }
        delta_s(w, f & field::ORIGIN_X != 0, encode_origin(self.origin[0]), SOUND_ORIGIN_BITS);
        delta_s(w, f & field::ORIGIN_Y != 0, encode_origin(self.origin[1]), SOUND_ORIGIN_BITS);
        delta_s(w, f & field::ORIGIN_Z != 0, encode_origin(self.origin[2]), SOUND_ORIGIN_BITS);
        delta_s(w, f & field::SPEAKER != 0, self.speaker, SOUND_SPEAKER_BITS);
        after
    }

    pub fn read_delta(prev: &SoundInfo, r: &mut BitReader) -> bitbuf::Result<(SoundInfo, u32)> {
        let mut s = prev.clone();
        let mut f = 0;
        if r.read_bit()? {
            f |= field::ENTITY;
            s.entity = if r.read_bit()? { r.read_ubits(SOUND_ENTITY_SHORT_BITS)? } else { r.read_ubits(SOUND_ENTITY_BITS)? } as i32;
        }
        if r.read_bit()? {
            f |= field::SOUND_NUM;
            s.sound_num = r.read_ubits(SOUND_INDEX_BITS)?;
        }
        if r.read_bit()? {
            f |= field::FLAGS;
            s.flags = r.read_ubits(SOUND_FLAG_BITS)?;
        }
        if r.read_bit()? {
            f |= field::CHANNEL;
            s.channel = r.read_ubits(SOUND_CHANNEL_BITS)?;
        }
        s.is_ambient = r.read_bit()?;
        s.is_sentence = r.read_bit()?;
        if s.is_stop() {
            s.clear_stop_fields();
            return Ok((s, f));
        }
        if r.read_bit()? {
            f |= field::SEQ_SAME;
        } else if r.read_bit()? {
            f |= field::SEQ_INC;
            s.sequence = prev.sequence.wrapping_add(1);
        } else {
            s.sequence = r.read_ubits(SOUND_SEQNUMBER_BITS)?;
        }
        if r.read_bit()? {
            f |= field::VOLUME;
            s.volume = decode_volume(r.read_ubits(SOUND_VOLUME_BITS)?);
        }
        if r.read_bit()? {
            f |= field::SOUNDLEVEL;
            s.soundlevel = r.read_ubits(SNDLVL_BITS)?;
        }
        if r.read_bit()? {
            f |= field::PITCH;
            s.pitch = r.read_ubits(SOUND_PITCH_BITS)?;
        }
        if r.read_bit()? {
            f |= field::DSP;
            s.special_dsp = r.read_ubits(SOUND_DSP_BITS)?;
        }
        if r.read_bit()? {
            f |= field::DELAY;
            s.delay = decode_delay(r.read_sbits(SOUND_DELAY_BITS)?);
        }
        for (i, bit) in [field::ORIGIN_X, field::ORIGIN_Y, field::ORIGIN_Z].into_iter().enumerate() {
            if r.read_bit()? {
                f |= bit;
                s.origin[i] = decode_origin(r.read_sbits(SOUND_ORIGIN_BITS)?);
            }
        }
        if r.read_bit()? {
            f |= field::SPEAKER;
            s.speaker = r.read_sbits(SOUND_SPEAKER_BITS)?;
        }
        Ok((s, f))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecodedSound {
    pub info: SoundInfo,
    pub fields: u32,
}

pub fn write_sounds(sounds: &[SoundInfo], w: &mut BitWriter) {
    let mut prev = SoundInfo::default();
    for s in sounds {
        prev = s.write_delta(&prev, w);
    }
}

pub fn write_sounds_exact(sounds: &[DecodedSound], w: &mut BitWriter) {
    for s in sounds {
        s.info.write_fields(s.fields, w);
    }
}

pub fn read_sounds(r: &mut BitReader, count: usize) -> bitbuf::Result<Vec<DecodedSound>> {
    let mut out = Vec::with_capacity(count);
    let mut prev = SoundInfo::default();
    for _ in 0..count {
        let (s, f) = SoundInfo::read_delta(&prev, r)?;
        prev = s.clone();
        out.push(DecodedSound { info: s, fields: f });
    }
    Ok(out)
}

pub fn decode_msg(m: &Msg) -> Option<bitbuf::Result<Vec<DecodedSound>>> {
    match m {
        Msg::Sounds { reliable, num_sounds, data } => {
            let n = if *reliable { 1 } else { *num_sounds as usize };
            let mut r = data.reader();
            Some(read_sounds(&mut r, n).and_then(|v| {
                if r.pos() == data.bits {
                    Ok(v)
                } else {
                    Err(bitbuf::BitError::Overflow { pos: r.pos(), want: 0, len: data.bits })
                }
            }))
        }
        _ => None,
    }
}

pub fn unreliable_msg(sounds: &[SoundInfo]) -> Msg {
    let n = sounds.len().min(255);
    let mut w = BitWriter::new();
    write_sounds(&sounds[..n], &mut w);
    Msg::Sounds { reliable: false, num_sounds: n as u8, data: Bits::from_writer(&w) }
}

pub fn reliable_msg(sound: &SoundInfo) -> Msg {
    let mut w = BitWriter::new();
    sound.write_delta(&SoundInfo::default(), &mut w);
    Msg::Sounds { reliable: true, num_sounds: 1, data: Bits::from_writer(&w) }
}

pub fn unreliable_msgs(sounds: &[SoundInfo], per_packet: usize) -> Vec<Msg> {
    sounds.chunks(per_packet.clamp(1, 255)).map(unreliable_msg).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(list: &[SoundInfo]) -> Vec<DecodedSound> {
        let mut w = BitWriter::new();
        write_sounds(list, &mut w);
        let bytes = w.as_bytes().to_vec();
        let mut r = BitReader::with_bits(&bytes, w.bits_written());
        let d = read_sounds(&mut r, list.len()).unwrap();
        assert_eq!(r.pos(), w.bits_written());
        let mut w2 = BitWriter::new();
        write_sounds_exact(&d, &mut w2);
        assert_eq!(w2.bits_written(), w.bits_written());
        assert_eq!(w2.as_bytes(), w.as_bytes());
        d
    }

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn stock_capture_vector() {
        let data = Bits { data: unhex("0e00608963ecff30704001"), bits: 82 };
        let m = Msg::Sounds { reliable: false, num_sounds: 1, data: data.clone() };
        let d = decode_msg(&m).unwrap().unwrap();
        assert_eq!(d.len(), 1);
        let s = &d[0].info;
        assert_eq!((s.entity, s.channel, s.sound_num, s.sequence), (0, chan::STATIC, 3, 1));
        assert_eq!((s.soundlevel, s.pitch, s.special_dsp, s.flags, s.speaker), (75, 99, 0, 0, -1));
        assert_eq!(encode_volume(s.volume), 18);
        assert_eq!(s.origin, [-24.0, 384.0, -12264.0]);
        assert_eq!(unreliable_msg(&[s.clone()]), m);
        let mut w = BitWriter::new();
        write_sounds_exact(&d, &mut w);
        assert_eq!(Bits::from_writer(&w), data);
    }

    #[test]
    fn default_sound_is_minimal() {
        let mut w = BitWriter::new();
        SoundInfo::default().write_delta(&SoundInfo::default(), &mut w);
        assert_eq!(w.bits_written(), 4 + 2 + 1 + 4 + 1 + 3 + 1);
    }

    #[test]
    fn volume_and_delay_quantization_is_stable() {
        for n in 0..128 {
            assert_eq!(encode_volume(decode_volume(n)), n);
        }
        for wire in -4096..4096 {
            assert_eq!(encode_delay(decode_delay(wire)).0, wire, "{wire}");
        }
    }

    #[test]
    fn chain_roundtrip() {
        let a = SoundInfo { entity: 1, channel: chan::WEAPON, sound_num: 1234, origin: [100.0, -200.0, 64.0], volume: 0.5, soundlevel: 140, pitch: 103, sequence: 7, ..Default::default() };
        let b = SoundInfo { entity: 400, sequence: 8, delay: -0.03, special_dsp: 12, speaker: 5, ..a.clone() };
        let c = SoundInfo { flags: flags::STOP, ..b.clone() };
        let d = SoundInfo { entity: 400, sequence: 0, volume: 1.0, sound_num: 5, ..Default::default() };
        let out = roundtrip(&[a.clone(), b, c, d]);
        assert_eq!(out[0].info.entity, 1);
        assert_eq!(out[0].info.sound_num, 1234);
        assert_eq!(out[0].info.origin, [96.0, -200.0, 64.0]);
        assert_eq!(out[1].info.entity, 400);
        assert_eq!(out[1].fields & field::SEQ_INC, field::SEQ_INC);
        assert_eq!(out[2].info.volume, 0.0);
        assert_eq!(out[3].info.sound_num, 5);
    }
}
