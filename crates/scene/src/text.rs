use crate::binary::add_abs_tag;
use crate::curve::{curve_type_for_name, resort, resort_curve, CURVE_DEFAULT};
use crate::{Actor, Channel, CurveData, Edge, Event, EventType, FlexTrack, Sample, Scene, Tag};

struct Tok<'a> {
    s: &'a [u8],
    p: usize,
    cur: String,
}

impl<'a> Tok<'a> {
    fn skip_ws(&mut self) {
        loop {
            while self.p < self.s.len() && self.s[self.p] <= 32 {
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
    }

    fn get(&mut self) -> bool {
        self.cur.clear();
        self.skip_ws();
        if self.p >= self.s.len() {
            return false;
        }
        let c = self.s[self.p];
        if c == b'"' {
            self.p += 1;
            let st = self.p;
            while self.p < self.s.len() && self.s[self.p] != b'"' {
                self.p += 1;
            }
            self.cur = String::from_utf8_lossy(&self.s[st..self.p]).into_owned();
            if self.p < self.s.len() {
                self.p += 1;
            }
            return true;
        }
        if matches!(c, b'{' | b'}' | b'(' | b')' | b'\'') {
            self.p += 1;
            self.cur.push(c as char);
            return true;
        }
        let st = self.p;
        while self.p < self.s.len() && self.s[self.p] > 32 && !matches!(self.s[self.p], b'{' | b'}' | b'(' | b')' | b'\'' | b'"') {
            self.p += 1;
        }
        self.cur = String::from_utf8_lossy(&self.s[st..self.p]).into_owned();
        true
    }

    fn available(&self) -> bool {
        let mut q = self.p;
        loop {
            if q >= self.s.len() {
                return false;
            }
            let c = self.s[q];
            if c > 32 {
                break;
            }
            if c == b'\n' {
                return false;
            }
            q += 1;
        }
        let c = self.s[q];
        !(c == b';' || c == b'#' || (c == b'/' && self.s.get(q + 1) == Some(&b'/')))
    }

    fn is(&self, s: &str) -> bool {
        self.cur.eq_ignore_ascii_case(s)
    }

    fn f(&self) -> f32 {
        atof(&self.cur)
    }
}

pub fn atof(s: &str) -> f32 {
    let t = s.trim();
    let mut end = 0;
    let b = t.as_bytes();
    let mut seen_dot = false;
    let mut seen_e = false;
    while end < b.len() {
        let c = b[end];
        let ok = c.is_ascii_digit() || ((c == b'-' || c == b'+') && (end == 0 || b[end - 1] == b'e' || b[end - 1] == b'E')) || (c == b'.' && !seen_dot && !seen_e) || ((c == b'e' || c == b'E') && !seen_e && end > 0);
        if !ok {
            break;
        }
        if c == b'.' {
            seen_dot = true;
        }
        if c == b'e' || c == b'E' {
            seen_e = true;
        }
        end += 1;
    }
    let mut slice = &t[..end];
    while !slice.is_empty() {
        if let Ok(v) = slice.parse::<f32>() {
            return v;
        }
        slice = &slice[..slice.len() - 1];
    }
    0.0
}

fn atoi(s: &str) -> i32 {
    let t = s.trim();
    let b = t.as_bytes();
    let mut end = 0;
    while end < b.len() && (b[end].is_ascii_digit() || (end == 0 && (b[end] == b'-' || b[end] == b'+'))) {
        end += 1;
    }
    t[..end].parse().unwrap_or(0)
}

fn parse_edge(t: &mut Tok) -> Edge {
    t.get();
    let curve = curve_type_for_name(&t.cur);
    t.get();
    let zero = t.f();
    t.get();
    Edge { active: true, curve, zero }
}

fn parse_curve(t: &mut Tok, duration: f32) -> CurveData {
    let mut c = CurveData::default();
    t.get();
    if t.is("leftedge") {
        c.edges[0] = parse_edge(t);
    }
    if t.is("rightedge") {
        c.edges[1] = parse_edge(t);
    }
    if !t.is("{") {
        return c;
    }
    loop {
        if !t.get() || t.cur.is_empty() || t.is("}") {
            break;
        }
        let time = t.f();
        t.get();
        let value = t.f();
        let mut curve = 0u16;
        if t.available() {
            t.get();
            curve = curve_type_for_name(&t.cur);
        }
        c.samples.push(Sample { time, value, curve });
    }
    resort_curve(&mut c.samples, duration);
    c
}

fn parse_flex(t: &mut Tok, e: &mut Event) {
    e.tracks.clear();
    let mut realtime = false;
    t.get();
    let event_time = e.end - e.start;
    let mut default_curve = CURVE_DEFAULT;
    if t.is("samples_use_time") {
        realtime = true;
        t.get();
    }
    if t.cur.len() >= 16 && t.cur[..16].eq_ignore_ascii_case("defaultcurvetype") {
        let mut rest = t.cur[16..].to_string();
        if rest.is_empty() {
            t.get();
            rest = t.cur.clone();
        }
        let mut r = rest.strip_prefix('=').map(|x| x.to_string()).unwrap_or(rest);
        if r.is_empty() {
            t.get();
            r = t.cur.clone();
        }
        default_curve = curve_type_for_name(&r);
        t.get();
        e.default_curve = default_curve;
    }
    if !t.is("{") {
        return;
    }
    loop {
        if !t.get() || t.cur.is_empty() || t.is("}") {
            break;
        }
        let name = t.cur.clone();
        let mut active = true;
        let mut combo = false;
        let (mut min, mut max) = (0.0f32, 1.0f32);
        t.get();
        let mut edges = [Edge::default(); 2];
        if t.is("disabled") {
            active = false;
            t.get();
        }
        if t.is("combo") {
            combo = true;
            t.get();
        }
        if t.is("range") {
            t.get();
            min = t.f();
            t.get();
            max = t.f();
            t.get();
        }
        if t.is("leftedge") {
            edges[0] = parse_edge(t);
        }
        if t.is("rightedge") {
            edges[1] = parse_edge(t);
        }
        let mut samples: [Vec<Sample>; 2] = [Vec::new(), Vec::new()];
        for sc in 0..(if combo { 2 } else { 1 }) {
            if !t.is("{") {
                break;
            }
            loop {
                if !t.get() || t.cur.is_empty() || t.is("}") {
                    break;
                }
                let time = t.f();
                t.get();
                let value = t.f();
                let time = if realtime { time } else { time * event_time };
                let curve = if t.available() {
                    t.get();
                    curve_type_for_name(&t.cur)
                } else {
                    default_curve
                };
                samples[sc].push(Sample { time, value, curve });
            }
            if combo && sc == 0 {
                t.get();
            }
        }
        if active || !samples[0].is_empty() {
            let d = if e.has_end_time() { Some(e.duration()) } else { None };
            for s in samples.iter_mut() {
                resort(s, d);
            }
            e.tracks.push(FlexTrack { name, active, combo, min, max, samples, edges });
        }
    }
}

fn parse_tags(t: &mut Tok) -> Vec<(String, f32, Option<i32>)> {
    let mut out = Vec::new();
    t.get();
    if !t.is("{") {
        return out;
    }
    loop {
        if !t.get() || t.cur.is_empty() || t.is("}") {
            break;
        }
        let name = t.cur.clone();
        t.get();
        out.push((name, t.f(), None));
    }
    out
}

fn parse_event(t: &mut Tok, actor: Option<usize>, channel: Option<usize>) -> Event {
    let mut hadramp = false;
    let (mut attack, mut sustain, mut decay) = (1.0f32, 1.0f32, 1.0f32);
    t.get();
    let kind = EventType::from_name(&t.cur);
    t.get();
    let mut e = Event::new(kind, &t.cur);
    e.actor = actor;
    e.channel = channel;
    t.get();
    if !t.is("{") {
        return e;
    }
    loop {
        if !t.get() || t.is("}") || t.cur.is_empty() {
            break;
        }
        if t.is("time") {
            t.get();
            let start = t.f();
            let mut end = 1.0;
            if t.available() {
                t.get();
                end = t.f();
            }
            e.start = start;
            e.end = end;
        } else if t.is("ramp") {
            hadramp = true;
            t.get();
            attack = t.f();
            if t.available() {
                t.get();
                sustain = t.f();
            }
            if t.available() {
                t.get();
                decay = t.f();
            }
        } else if t.is("param") {
            t.get();
            e.params[0] = t.cur.clone();
        } else if t.is("param2") {
            t.get();
            e.params[1] = t.cur.clone();
        } else if t.is("param3") {
            t.get();
            e.params[2] = t.cur.clone();
        } else if t.is("pitch") {
            t.get();
            e.pitch = atoi(&t.cur);
        } else if t.is("yaw") {
            t.get();
            e.yaw = atoi(&t.cur);
        } else if t.is("loopcount") {
            t.get();
            e.loop_count = atoi(&t.cur);
        } else if t.is("resumecondition") {
            e.resume_condition = true;
        } else if t.is("fixedlength") {
            e.fixed_length = true;
        } else if t.is("lockbodyfacing") {
            e.lock_body_facing = true;
        } else if t.is("distancetotarget") {
            t.get();
            e.distance_to_target = t.f();
        } else if t.is("forceshortmovement") {
            e.force_short_movement = true;
        } else if t.is("synctofollowinggesture") {
            e.sync_to_following_gesture = true;
        } else if t.is("active") {
            t.get();
            e.active = atoi(&t.cur) != 0;
        } else if t.is("playoverscript") {
            e.play_over_script = true;
        } else if t.is("tags") {
            for (name, p, _) in parse_tags(t) {
                e.relative_tags.push(Tag { name, percentage: p, linear: false });
            }
        } else if t.is("sequenceduration") {
            t.get();
            e.gesture_duration = t.f();
        } else if t.is("absolutetags") {
            t.get();
            let ty = if t.is("playback_time") {
                Some(0)
            } else if t.is("shifted_time") {
                Some(1)
            } else {
                None
            };
            let tags = parse_tags(t);
            if let Some(ty) = ty {
                for (name, p, _) in tags {
                    add_abs_tag(&mut e, ty, name, p);
                }
            }
        } else if t.is("flextimingtags") {
            t.get();
            if t.is("{") {
                loop {
                    if !t.get() || t.cur.is_empty() || t.is("}") {
                        break;
                    }
                    let name = t.cur.clone();
                    t.get();
                    let p = t.f();
                    t.get();
                    e.timing_tags.push(Tag { name, percentage: p, linear: false });
                }
            }
        } else if t.is("relativetag") {
            t.get();
            let tag = t.cur.clone();
            t.get();
            let wav = t.cur.clone();
            e.relative_tag = Some((tag, wav));
        } else if t.is("flexanimations") {
            parse_flex(t, &mut e);
        } else if t.is("event_ramp") {
            let d = e.duration();
            e.ramp = parse_curve(t, d);
        } else if t.is("cctype") {
            t.get();
            e.cc_type = match t.cur.to_ascii_lowercase().as_str() {
                "cc_slave" => 1,
                "cc_disabled" => 2,
                _ => 0,
            };
        } else if t.is("cctoken") {
            t.get();
            e.cc_token = t.cur.clone();
        } else if t.is("cc_usingcombinedfile") {
            e.cc_flags |= 1;
        } else if t.is("cc_combinedusesgender") {
            e.cc_flags |= 2;
        } else if t.is("cc_noattenuate") {
            e.cc_flags |= 4;
        }
    }
    if hadramp && e.ramp.samples.is_empty() && (attack != 1.0 || sustain != 1.0 || decay != 1.0) {
        let d = e.duration();
        let attacktime = (1.0 - attack) * d;
        let decaytime = decay * d;
        let midpoint = (attacktime + decaytime) * 0.5;
        e.ramp.samples.push(Sample { time: attacktime, value: sustain, curve: 0 });
        e.ramp.samples.push(Sample { time: midpoint, value: sustain, curve: 0 });
        e.ramp.samples.push(Sample { time: decaytime, value: sustain, curve: 0 });
        resort_curve(&mut e.ramp.samples, d);
    }
    e
}

pub fn parse_vcd(text: &[u8], filename: &str) -> Option<Scene> {
    let mut t = Tok { s: text, p: 0, cur: String::new() };
    let mut sc = Scene::new(filename);
    loop {
        if !t.get() || t.cur.is_empty() {
            break;
        }
        if t.is("event") {
            let e = parse_event(&mut t, None, None);
            sc.events.push(e);
        } else if t.is("actor") {
            t.get();
            let ai = sc.actors.len();
            let mut a = Actor { name: t.cur.clone(), channels: Vec::new(), active: true, faceposer_model: String::new() };
            t.get();
            if t.is("{") {
                loop {
                    if !t.get() || t.is("}") || t.cur.is_empty() {
                        break;
                    }
                    if t.is("channel") {
                        t.get();
                        let ci = a.channels.len();
                        let mut c = Channel { name: t.cur.clone(), events: Vec::new(), active: true };
                        t.get();
                        if t.is("{") {
                            loop {
                                if !t.get() || t.is("}") || t.cur.is_empty() {
                                    break;
                                }
                                if t.is("event") {
                                    let e = parse_event(&mut t, Some(ai), Some(ci));
                                    c.events.push(sc.events.len());
                                    sc.events.push(e);
                                } else if t.is("active") {
                                    t.get();
                                    c.active = atoi(&t.cur) != 0;
                                } else {
                                    return None;
                                }
                            }
                        }
                        a.channels.push(c);
                    } else if t.is("faceposermodel") {
                        t.get();
                        a.faceposer_model = t.cur.clone();
                    } else if t.is("active") {
                        t.get();
                        a.active = atoi(&t.cur) != 0;
                    } else {
                        return None;
                    }
                }
            }
            sc.actors.push(a);
        } else if t.is("mapname") {
            t.get();
            sc.mapname = t.cur.clone();
        } else if t.is("fps") {
            t.get();
            sc.fps = atoi(&t.cur).clamp(10, 240);
        } else if t.is("snap") {
            t.get();
            sc.snap = t.is("on");
        } else if t.is("ignorePhonemes") {
            t.get();
            sc.ignore_phonemes = t.is("on");
        } else if t.is("scene_ramp") {
            let d = sc.compute_stop_time();
            sc.ramp = parse_curve(&mut t, d);
        } else if t.is("scalesettings") {
            t.get();
            if t.is("{") {
                loop {
                    if !t.get() || t.is("}") || t.cur.is_empty() {
                        break;
                    }
                    t.get();
                }
            }
        } else {
            break;
        }
    }
    sc.reconcile_tags();
    sc.finish_load(true);
    Some(sc)
}
