mod binary;
mod curve;
mod sim;
mod text;

pub use binary::{SceneImage, SceneSummary};
pub use curve::*;
pub use sim::{Action, Disposition, Runner};
pub use text::parse_vcd;
pub use text::atof as text_atof;
pub use binary::{name_crc, normalize_name, restore};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EventType {
    Unspecified = 0,
    Section,
    Expression,
    LookAt,
    MoveTo,
    Speak,
    Gesture,
    Sequence,
    Face,
    FireTrigger,
    FlexAnimation,
    SubScene,
    Loop,
    Interrupt,
    StopPoint,
    PermitResponses,
    Generic,
}

pub const EVENT_NAMES: [&str; 17] = [
    "unspecified",
    "section",
    "expression",
    "lookat",
    "moveto",
    "speak",
    "gesture",
    "sequence",
    "face",
    "firetrigger",
    "flexanimation",
    "subscene",
    "loop",
    "interrupt",
    "stoppoint",
    "permitresponses",
    "generic",
];

impl EventType {
    pub fn from_u8(v: u8) -> EventType {
        use EventType::*;
        match v {
            1 => Section,
            2 => Expression,
            3 => LookAt,
            4 => MoveTo,
            5 => Speak,
            6 => Gesture,
            7 => Sequence,
            8 => Face,
            9 => FireTrigger,
            10 => FlexAnimation,
            11 => SubScene,
            12 => Loop,
            13 => Interrupt,
            14 => StopPoint,
            15 => PermitResponses,
            16 => Generic,
            _ => Unspecified,
        }
    }

    pub fn from_name(s: &str) -> EventType {
        EVENT_NAMES.iter().position(|n| n.eq_ignore_ascii_case(s)).map(|i| EventType::from_u8(i as u8)).unwrap_or(EventType::Unspecified)
    }

    pub fn name(self) -> &'static str {
        EVENT_NAMES[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub time: f32,
    pub value: f32,
    pub curve: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edge {
    pub active: bool,
    pub curve: u16,
    pub zero: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveData {
    pub samples: Vec<Sample>,
    pub edges: [Edge; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlexTrack {
    pub name: String,
    pub active: bool,
    pub combo: bool,
    pub min: f32,
    pub max: f32,
    pub samples: [Vec<Sample>; 2],
    pub edges: [Edge; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    pub name: String,
    pub percentage: f32,
    pub linear: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: EventType,
    pub name: String,
    pub start: f32,
    pub end: f32,
    pub params: [String; 3],
    pub ramp: CurveData,
    pub resume_condition: bool,
    pub lock_body_facing: bool,
    pub fixed_length: bool,
    pub active: bool,
    pub force_short_movement: bool,
    pub play_over_script: bool,
    pub sync_to_following_gesture: bool,
    pub distance_to_target: f32,
    pub relative_tags: Vec<Tag>,
    pub timing_tags: Vec<Tag>,
    pub abs_tags: [Vec<Tag>; 2],
    pub gesture_duration: f32,
    pub relative_tag: Option<(String, String)>,
    pub tracks: Vec<FlexTrack>,
    pub default_curve: u16,
    pub loop_count: i32,
    pub pitch: i32,
    pub yaw: i32,
    pub cc_type: u8,
    pub cc_token: String,
    pub cc_flags: u8,
    pub actor: Option<usize>,
    pub channel: Option<usize>,
}

impl Event {
    pub fn new(kind: EventType, name: &str) -> Event {
        Event {
            kind,
            name: name.to_string(),
            start: 0.0,
            end: -1.0,
            params: Default::default(),
            ramp: CurveData::default(),
            resume_condition: false,
            lock_body_facing: false,
            fixed_length: false,
            active: true,
            force_short_movement: false,
            play_over_script: false,
            sync_to_following_gesture: false,
            distance_to_target: 0.0,
            relative_tags: Vec::new(),
            timing_tags: Vec::new(),
            abs_tags: [Vec::new(), Vec::new()],
            gesture_duration: 0.0,
            relative_tag: None,
            tracks: Vec::new(),
            default_curve: CURVE_CATMULL_ROM_TO_CATMULL_ROM,
            loop_count: -1,
            pitch: 0,
            yaw: 0,
            cc_type: 0,
            cc_token: String::new(),
            cc_flags: 0,
            actor: None,
            channel: None,
        }
    }

    #[inline]
    pub fn has_end_time(&self) -> bool {
        self.end != -1.0
    }

    pub fn duration(&self) -> f32 {
        if self.has_end_time() {
            self.end - self.start
        } else {
            0.0
        }
    }

    pub fn gesture_sequence_duration(&self) -> f32 {
        if self.gesture_duration != 0.0 {
            self.gesture_duration
        } else {
            self.duration()
        }
    }

    pub fn ramp_intensity(&self, scenetime: f32) -> f32 {
        let time = scenetime - self.start;
        curve_intensity(&self.ramp, self.has_end_time(), self.duration(), self.default_curve, time)
    }

    pub fn track_intensity(&self, track: usize, scenetime: f32, side: usize) -> f32 {
        let Some(t) = self.tracks.get(track) else { return 0.0 };
        track_intensity(t, self, scenetime, side)
    }

    fn bounded_abs(&self, ty: usize, tagnum: i32) -> f32 {
        let n = self.abs_tags[ty].len() as i32;
        if tagnum <= -2 || tagnum == -1 {
            0.0
        } else if tagnum >= n {
            1.0
        } else {
            self.abs_tags[ty][tagnum as usize].percentage
        }
    }

    fn remap_gesture(&self, t: f32, from: usize, to: usize) -> f32 {
        if self.kind != EventType::Gesture {
            return t;
        }
        let count = self.abs_tags[0].len() as i32;
        if count != self.abs_tags[1].len() as i32 || count <= 0 {
            return t;
        }
        if t <= 0.0 {
            return 0.0;
        }
        let (mut s, mut n) = (0.0f32, 0.0f32);
        let mut i = -1i32;
        while i < count {
            s = self.bounded_abs(from, i);
            n = self.bounded_abs(from, i + 1);
            if t >= s && t <= n {
                break;
            }
            i += 1;
        }
        let prev = (i - 1).max(-2);
        let start = i.max(-1);
        let end = (i + 1).min(count);
        let next = (i + 2).min(count + 1);
        let tag_at = |ty: usize, k: i32| if k >= 0 && k < count { self.abs_tags[ty].get(k as usize) } else { None };
        let (st, et) = (tag_at(from, start), tag_at(from, end));
        if let (Some(a), Some(b)) = (st, et) {
            if a.linear && b.linear {
                if let (Some(oa), Some(ob)) = (tag_at(to, start), tag_at(to, end)) {
                    let s2 = (t - a.percentage) / (b.percentage - a.percentage);
                    return (1.0 - s2) * oa.percentage + s2 * ob.percentage;
                }
            }
        }
        let dt = n - s;
        let mut v_pre = [self.bounded_abs(from, prev), self.bounded_abs(to, prev), 0.0];
        let v_start = [self.bounded_abs(from, start), self.bounded_abs(to, start), 0.0];
        let v_end = [self.bounded_abs(from, end), self.bounded_abs(to, end), 0.0];
        let mut v_next = [self.bounded_abs(from, next), self.bounded_abs(to, next), 0.0];
        if st.is_some_and(|x| x.linear) {
            v_pre = [v_start[0] - (v_end[0] - v_start[0]), v_start[1] - (v_end[1] - v_start[1]), 0.0];
        }
        if et.is_some_and(|x| x.linear) {
            v_next = [v_end[0] + (v_end[0] - v_start[0]), v_end[1] + (v_end[1] - v_start[1]), 0.0];
        }
        let f2 = if dt > 0.0 { ((t - s) / dt).clamp(0.0, 1.0) } else { 0.0 };
        catmull_rom_normalize_x(v_pre, v_start, v_end, v_next, f2)[1]
    }

    pub fn original_from_playback(&self, t: f32) -> f32 {
        self.remap_gesture(t, 0, 1)
    }

    pub fn playback_from_original(&self, t: f32) -> f32 {
        self.remap_gesture(t, 1, 0)
    }

    pub fn find_abs_tag(&self, ty: usize, name: &str) -> Option<usize> {
        self.abs_tags[ty].iter().position(|t| t.name.eq_ignore_ascii_case(name))
    }

    pub fn offset_time(&mut self, dt: f32) {
        if self.has_end_time() {
            self.end += dt;
        }
        self.start += dt;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub name: String,
    pub events: Vec<usize>,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Actor {
    pub name: String,
    pub channels: Vec<Channel>,
    pub active: bool,
    pub faceposer_model: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub filename: String,
    pub events: Vec<Event>,
    pub actors: Vec<Actor>,
    pub ramp: CurveData,
    pub ignore_phonemes: bool,
    pub fps: i32,
    pub snap: bool,
    pub mapname: String,
    pub precomputed_stop: f32,
}

impl Scene {
    pub fn new(filename: &str) -> Scene {
        Scene { filename: filename.to_string(), events: Vec::new(), actors: Vec::new(), ramp: CurveData::default(), ignore_phonemes: false, fps: 60, snap: false, mapname: String::new(), precomputed_stop: 0.0 }
    }

    pub fn find_stop_time(&self) -> f32 {
        if self.precomputed_stop != 0.0 {
            return self.precomputed_stop;
        }
        self.compute_stop_time()
    }

    pub fn compute_stop_time(&self) -> f32 {
        let mut last = 0.0f32;
        for e in &self.events {
            let t = if e.has_end_time() { e.end } else { e.start };
            if t > last {
                last = t;
            }
        }
        last
    }

    pub fn ramp_intensity(&self, time: f32) -> f32 {
        let d = self.find_stop_time();
        curve_intensity(&self.ramp, true, d, CURVE_CATMULL_ROM_TO_CATMULL_ROM, time)
    }

    pub fn event_intensity(&self, ev: usize, scenetime: f32) -> f32 {
        let Some(e) = self.events.get(ev) else { return 0.0 };
        self.ramp_intensity(scenetime) * e.ramp_intensity(scenetime)
    }

    pub fn has_event_type(&self, kind: EventType) -> bool {
        self.actors.iter().flat_map(|a| a.channels.iter()).flat_map(|c| c.events.iter()).any(|&i| self.events[i].kind == kind)
    }

    pub fn channel_count(&self) -> usize {
        self.actors.iter().map(|a| a.channels.len()).sum()
    }

    pub fn find_actor(&self, name: &str) -> Option<usize> {
        self.actors.iter().position(|a| a.name.eq_ignore_ascii_case(name))
    }

    pub fn channel_index(&self, ev: usize) -> i32 {
        let e = &self.events[ev];
        match (e.actor, e.channel) {
            (Some(_), Some(c)) => c as i32,
            _ => -1,
        }
    }

    pub fn reconcile_tags(&mut self) {
        let n = self.events.len();
        for i in 0..n {
            if self.events[i].actor.is_none() {
                continue;
            }
            let Some((tagname, wavname)) = self.events[i].relative_tag.clone() else { continue };
            let mut found: Option<f32> = None;
            for e in &self.events {
                if e.actor.is_none() || e.kind != EventType::Speak || !e.params[0].eq_ignore_ascii_case(&wavname) {
                    continue;
                }
                if let Some(t) = e.relative_tags.iter().find(|t| t.name.eq_ignore_ascii_case(&tagname)) {
                    found = Some(e.start + e.duration() * t.percentage);
                    break;
                }
            }
            match found {
                Some(st) => {
                    let dt = st - self.events[i].start;
                    self.events[i].offset_time(dt);
                }
                None => self.events[i].relative_tag = None,
            }
        }
    }

    pub fn finish_load(&mut self, editing_disabled: bool) {
        if editing_disabled {
            self.precomputed_stop = 0.0;
            self.precomputed_stop = self.compute_stop_time();
        }
    }

    pub fn duration(&self) -> f32 {
        self.find_stop_time()
    }

    pub fn speak_count(&self) -> usize {
        self.events.iter().filter(|e| e.kind == EventType::Speak).count()
    }
}
