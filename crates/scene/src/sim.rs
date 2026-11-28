use crate::{EventType, Scene};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    Start,
    StartResume,
    Continue,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Action {
    pub disposition: Disposition,
    pub event: usize,
    pub time: f32,
}

#[derive(Clone, Debug)]
pub struct Runner {
    processing: Vec<bool>,
    loops_remaining: Vec<i32>,
    deps: Vec<Vec<usize>>,
    pause_events: Vec<usize>,
    resume_conditions: Vec<usize>,
    active_resume: Vec<usize>,
    last_pause_event: i32,
    pub current_time: f32,
    pub earliest: f32,
    pub latest: f32,
    pub start_loop_time: f32,
    pub last_active_time: f32,
    pub active_events: usize,
    pub latency: f32,
    pub sub_scene: bool,
    pub looped: Option<f32>,
}

fn time_in_range(t: f32, start: f32, end: f32) -> Ordering {
    if t > end {
        Ordering::Greater
    } else if t < start {
        Ordering::Less
    } else {
        Ordering::Equal
    }
}

fn c_strcmp_less(a: &str, b: &str) -> bool {
    a.as_bytes() < b.as_bytes()
}

fn event_less(sc: &Scene, a: usize, b: usize) -> bool {
    let e0 = &sc.events[a];
    let e1 = &sc.events[b];
    if e0.start < e1.start {
        return true;
    }
    if e0.start > e1.start {
        return false;
    }
    if e0.has_end_time() && e1.has_end_time() {
        if e0.end > e1.end {
            return true;
        } else if e0.end < e1.end {
            return false;
        }
    }
    match (e0.actor, e1.actor) {
        (Some(x), Some(y)) if x == y => {}
        _ => return c_strcmp_less(&e0.name, &e1.name),
    }
    match (e0.channel, e1.channel) {
        (Some(x), Some(y)) if x == y => false,
        _ => c_strcmp_less(&e0.name, &e1.name),
    }
}

impl Runner {
    pub fn new(sc: &Scene) -> Runner {
        let n = sc.events.len();
        let mut r = Runner {
            processing: vec![false; n],
            loops_remaining: sc.events.iter().map(|e| e.loop_count).collect(),
            deps: vec![Vec::new(); n],
            pause_events: Vec::new(),
            resume_conditions: Vec::new(),
            active_resume: Vec::new(),
            last_pause_event: -1,
            current_time: 0.0,
            earliest: 0.0,
            latest: 0.0,
            start_loop_time: -1.0,
            last_active_time: 0.0,
            active_events: 0,
            latency: 0.0,
            sub_scene: false,
            looped: None,
        };
        r.reset(sc, true, 0.0, 0.0);
        r
    }

    pub fn is_processing(&self, ev: usize) -> bool {
        self.processing.get(ev).copied().unwrap_or(false)
    }

    pub fn processing_events(&self) -> Vec<usize> {
        self.processing.iter().enumerate().filter(|(_, p)| **p).map(|(i, _)| i).collect()
    }

    pub fn active_resume_conditions(&self) -> &[usize] {
        &self.active_resume
    }

    pub fn loops_remaining(&self, ev: usize) -> i32 {
        self.loops_remaining.get(ev).copied().unwrap_or(0)
    }

    fn adjusted_start(&self, sc: &Scene) -> f32 {
        let mut earliest = 0.0f32;
        for e in &sc.events {
            let mut st = e.start;
            if e.kind == EventType::Speak {
                st -= self.latency;
            }
            if st < earliest {
                earliest = st;
            }
        }
        earliest
    }

    fn adjusted_end(&self, sc: &Scene) -> f32 {
        let mut latest = 0.0f32;
        for e in &sc.events {
            let mut et = if e.has_end_time() { e.end } else { e.start };
            if e.kind == EventType::Speak {
                et += self.latency;
            }
            if et > latest {
                latest = et;
            }
        }
        latest
    }

    pub fn reset(&mut self, sc: &Scene, forward: bool, _start: f32, _end: f32) {
        self.active_resume.clear();
        self.resume_conditions.clear();
        self.pause_events.clear();
        for (i, e) in sc.events.iter().enumerate() {
            if e.kind == EventType::Loop {
                self.loops_remaining[i] = e.loop_count;
            }
            self.processing[i] = false;
            if e.kind == EventType::Section {
                self.pause_events.push(i);
                continue;
            }
            if e.resume_condition {
                self.resume_conditions.push(i);
            }
        }
        self.earliest = self.adjusted_start(sc);
        self.latest = self.adjusted_end(sc);
        self.current_time = if forward { self.earliest } else { self.latest };
        self.start_loop_time = -1.0;
        self.last_active_time = 0.0;
        self.active_events = sc.events.len();
    }

    pub fn finished(&self) -> bool {
        if self.current_time > self.latest {
            return self.active_events == 0;
        }
        self.current_time < self.earliest
    }

    fn find_pause_between(&self, sc: &Scene, start: f32, end: f32) -> Option<usize> {
        self.pause_events.iter().copied().find(|&p| time_in_range(sc.events[p].start, start, end) == Ordering::Equal)
    }

    fn event_think(&mut self, sc: &Scene, i: usize, mut fs: f32, mut fe: f32, forward: bool) -> (usize, Option<Disposition>) {
        let e = &sc.events[i];
        let hasend = e.has_end_time();
        let mut start = e.start;
        let end = if hasend { e.end } else { e.start };
        if !forward {
            std::mem::swap(&mut fs, &mut fe);
        }
        let mut suppressed = false;
        match e.kind {
            EventType::Speak => {
                if forward {
                    start -= self.latency;
                    if let Some(p) = self.find_pause_between(sc, start, start + self.latency) {
                        if fs <= sc.events[p].start {
                            self.deps[p].push(i);
                            suppressed = true;
                        }
                    }
                }
                if !suppressed && self.start_loop_time >= 0.0 && start < self.start_loop_time {
                    return (0, None);
                }
            }
            EventType::SubScene => {
                if self.sub_scene {
                    suppressed = true;
                }
            }
            _ => {}
        }
        if suppressed {
            return (0, if self.processing[i] { Some(Disposition::Stop) } else { None });
        }
        if self.processing[i] {
            if time_in_range(fs, start, end) == Ordering::Equal {
                (1, Some(Disposition::Continue))
            } else {
                (0, Some(Disposition::Stop))
            }
        } else if time_in_range(fs, start, end) == Ordering::Equal {
            (1, Some(if e.resume_condition { Disposition::StartResume } else { Disposition::Start }))
        } else if !hasend && time_in_range(start, fs, fe) == Ordering::Equal {
            (1, Some(Disposition::Start))
        } else {
            (0, None)
        }
    }

    fn process(&mut self, sc: &Scene, i: usize, d: Disposition, out: &mut dyn FnMut(&mut Runner, Action)) {
        let t = self.current_time;
        match d {
            Disposition::Start | Disposition::StartResume => {
                self.processing[i] = true;
                if sc.events[i].kind == EventType::Loop {
                    self.dispatch_loop(sc, i);
                }
                out(self, Action { disposition: d, event: i, time: t });
                if d == Disposition::StartResume {
                    self.active_resume.push(i);
                }
                if sc.events[i].kind == EventType::Section {
                    self.last_pause_event = self.pause_events.iter().position(|&p| p == i).map(|x| x as i32).unwrap_or(-1);
                }
            }
            Disposition::Continue => out(self, Action { disposition: d, event: i, time: t }),
            Disposition::Stop => {
                out(self, Action { disposition: d, event: i, time: t });
                self.processing[i] = false;
            }
        }
    }

    fn dispatch_loop(&mut self, sc: &Scene, i: usize) {
        let e = &sc.events[i];
        let back = crate::text_atof(&e.params[0]);
        let mut process = true;
        if e.loop_count != -1 {
            let rem = self.loops_remaining[i];
            if rem <= 0 {
                process = false;
            } else {
                self.loops_remaining[i] = rem - 1;
            }
        }
        if process {
            self.current_time = back;
            self.start_loop_time = back;
            self.looped = Some(back);
        }
    }

    fn loop_think(&mut self, sc: &Scene, curtime: f32, out: &mut dyn FnMut(&mut Runner, Action)) {
        let oldt = self.current_time;
        let forward = curtime - oldt >= 0.0;
        for i in 0..sc.events.len() {
            if sc.events[i].kind != EventType::Loop {
                continue;
            }
            let (a, d) = self.event_think(sc, i, self.current_time, curtime, forward);
            self.active_events += a;
            if let Some(d) = d {
                self.process(sc, i, d, out);
                return;
            }
        }
    }

    pub fn think(&mut self, sc: &Scene, curtime: f32, out: &mut dyn FnMut(&mut Runner, Action)) {
        let mut curtime = curtime;
        let oldt0 = self.current_time;
        self.active_events = 0;
        for d in self.deps.iter_mut() {
            d.clear();
        }
        self.loop_think(sc, curtime, out);
        if self.current_time != oldt0 {
            curtime = self.current_time;
        }
        let dt = curtime - oldt0;
        let oldt = self.current_time;
        let forward = dt >= 0.0;
        let mut pending: Vec<(usize, Disposition)> = Vec::new();
        for i in 0..sc.events.len() {
            let (a, d) = self.event_think(sc, i, self.current_time, curtime, forward);
            self.active_events += a;
            if let Some(d) = d {
                pending.push((i, d));
            }
        }
        pending.sort_by(|a, b| {
            if event_less(sc, a.0, b.0) {
                Ordering::Less
            } else if event_less(sc, b.0, a.0) {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        });
        for (i, d) in pending {
            self.process(sc, i, d, out);
        }
        if oldt == self.current_time {
            self.current_time = curtime;
        }
        if self.active_events > 0 {
            self.last_active_time = self.current_time;
        }
    }

    pub fn resume(&mut self, sc: &Scene, out: &mut dyn FnMut(&mut Runner, Action)) {
        if self.last_pause_event >= 0 && (self.last_pause_event as usize) < self.pause_events.len() {
            let p = self.pause_events[self.last_pause_event as usize];
            let deps = self.deps[p].clone();
            for d in deps {
                self.processing[d] = true;
                let t = self.current_time;
                out(self, Action { disposition: Disposition::Start, event: d, time: t });
            }
        }
        let _ = sc;
        self.last_pause_event = -1;
        self.active_resume.clear();
    }

    pub fn set_time(&mut self, t: f32) {
        self.current_time = t;
    }

    pub fn loop_to_time(&mut self, t: f32) {
        self.current_time = t;
        self.start_loop_time = t;
    }
}
