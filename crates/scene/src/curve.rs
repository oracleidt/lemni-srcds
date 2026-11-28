use crate::{CurveData, Event, FlexTrack, Sample};

pub type V3 = [f32; 3];

pub const INTERPOLATE_DEFAULT: u16 = 0;
pub const INTERPOLATE_CATMULL_ROM_NORMALIZEX: u16 = 1;
pub const INTERPOLATE_EASE_IN: u16 = 2;
pub const INTERPOLATE_EASE_OUT: u16 = 3;
pub const INTERPOLATE_EASE_INOUT: u16 = 4;
pub const INTERPOLATE_BSPLINE: u16 = 5;
pub const INTERPOLATE_LINEAR_INTERP: u16 = 6;
pub const INTERPOLATE_KOCHANEK_BARTELS: u16 = 7;
pub const INTERPOLATE_KOCHANEK_BARTELS_EARLY: u16 = 8;
pub const INTERPOLATE_KOCHANEK_BARTELS_LATE: u16 = 9;
pub const INTERPOLATE_SIMPLE_CUBIC: u16 = 10;
pub const INTERPOLATE_CATMULL_ROM: u16 = 11;
pub const INTERPOLATE_CATMULL_ROM_NORMALIZE: u16 = 12;
pub const INTERPOLATE_CATMULL_ROM_TANGENT: u16 = 13;
pub const INTERPOLATE_EXPONENTIAL_DECAY: u16 = 14;
pub const INTERPOLATE_HOLD: u16 = 15;

pub const CURVE_DEFAULT: u16 = 0;
pub const CURVE_CATMULL_ROM_TO_CATMULL_ROM: u16 = (INTERPOLATE_CATMULL_ROM_NORMALIZEX << 8) | INTERPOLATE_CATMULL_ROM_NORMALIZEX;

const INTERP_NAMES: [&str; 16] = [
    "default",
    "catmullrom_normalize_x",
    "easein",
    "easeout",
    "easeinout",
    "bspline",
    "linear_interp",
    "kochanek",
    "kochanek_early",
    "kochanek_late",
    "simple_cubic",
    "catmullrom",
    "catmullrom_normalize",
    "catmullrom_tangent",
    "exponential_decay",
    "hold",
];

pub fn interpolator_for_name(name: &str) -> u16 {
    INTERP_NAMES.iter().position(|n| n.eq_ignore_ascii_case(name)).map(|i| i as u16).unwrap_or(INTERPOLATE_DEFAULT)
}

pub fn curve_type_for_name(name: &str) -> u16 {
    let lower = name.to_ascii_lowercase();
    let Some(p) = lower.strip_prefix("curve_") else { return 0 };
    let Some(i) = p.find("_to_curve_") else { return 0 };
    let left = interpolator_for_name(&p[..i]);
    let right = interpolator_for_name(&p[i + "_to_curve_".len()..]);
    ((left & 0xff) << 8) | (right & 0xff)
}

#[inline]
pub fn left_curve(t: u16) -> u16 {
    (t >> 8) & 0xff
}

#[inline]
pub fn right_curve(t: u16) -> u16 {
    t & 0xff
}

fn lerp3(a: V3, b: V3, f: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f]
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn spline_normalize(p1: V3, p2: V3, p3: V3, p4: V3) -> (V3, V3) {
    let dt = p3[0] - p2[0];
    let mut p1n = p1;
    let mut p4n = p4;
    if dt != 0.0 {
        if p1[0] != p2[0] {
            p1n = lerp3(p2, p1, dt / (p2[0] - p1[0]));
        }
        if p4[0] != p3[0] {
            p4n = lerp3(p3, p4, dt / (p4[0] - p3[0]));
        }
    }
    (p1n, p4n)
}

pub fn catmull_rom(p1: V3, p2: V3, p3: V3, p4: V3, t: f32) -> V3 {
    let t_sqr = t * t * 0.5;
    let t_sqr_sqr = t * t_sqr;
    let t = t * 0.5;
    let mut o = [0.0f32; 3];
    o = add(o, scale(p1, -t_sqr_sqr));
    o = add(o, scale(p2, t_sqr_sqr * 3.0));
    o = add(o, scale(p3, t_sqr_sqr * -3.0));
    o = add(o, scale(p4, t_sqr_sqr));
    o = add(o, scale(p1, t_sqr * 2.0));
    o = add(o, scale(p2, t_sqr * -5.0));
    o = add(o, scale(p3, t_sqr * 4.0));
    o = add(o, scale(p4, -t_sqr));
    o = add(o, scale(p1, -t));
    o = add(o, scale(p3, t));
    add(p2, o)
}

pub fn catmull_rom_tangent(p1: V3, p2: V3, p3: V3, p4: V3, t: f32) -> V3 {
    let t_one = 3.0 * t * t * 0.5;
    let t_two = 2.0 * t * 0.5;
    let t_three = 0.5;
    let mut o = [0.0f32; 3];
    o = add(o, scale(p1, -t_one));
    o = add(o, scale(p2, t_one * 3.0));
    o = add(o, scale(p3, t_one * -3.0));
    o = add(o, scale(p4, t_one));
    o = add(o, scale(p1, t_two * 2.0));
    o = add(o, scale(p2, t_two * -5.0));
    o = add(o, scale(p3, t_two * 4.0));
    o = add(o, scale(p4, -t_two));
    o = add(o, scale(p1, -t_three));
    add(o, scale(p3, t_three))
}

fn normalize(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 0.0 {
        scale(v, 1.0 / l)
    } else {
        v
    }
}

pub fn catmull_rom_normalize(p1: V3, p2: V3, p3: V3, p4: V3, t: f32) -> V3 {
    let d = sub(p3, p2);
    let dt = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let p1n = add(p2, scale(normalize(sub(p1, p2)), dt));
    let p4n = add(p3, scale(normalize(sub(p4, p3)), dt));
    catmull_rom(p1n, p2, p3, p4n, t)
}

pub fn catmull_rom_normalize_x(p1: V3, p2: V3, p3: V3, p4: V3, t: f32) -> V3 {
    let (p1n, p4n) = spline_normalize(p1, p2, p3, p4);
    catmull_rom(p1n, p2, p3, p4n, t)
}

fn kochanek_bartels(tension: f32, bias: f32, continuity: f32, p1: V3, p2: V3, p3: V3, p4: V3, t: f32) -> V3 {
    let ffa = (1.0 - tension) * (1.0 + continuity) * (1.0 + bias);
    let ffb = (1.0 - tension) * (1.0 - continuity) * (1.0 - bias);
    let ffc = (1.0 - tension) * (1.0 - continuity) * (1.0 + bias);
    let ffd = (1.0 - tension) * (1.0 + continuity) * (1.0 - bias);
    let t_sqr = t * t * 0.5;
    let t_sqr_sqr = t * t_sqr;
    let t = t * 0.5;
    let mut o = [0.0f32; 3];
    o = add(o, scale(p1, t_sqr_sqr * -ffa));
    o = add(o, scale(p2, t_sqr_sqr * (4.0 + ffa - ffb - ffc)));
    o = add(o, scale(p3, t_sqr_sqr * (-4.0 + ffb + ffc - ffd)));
    o = add(o, scale(p4, t_sqr_sqr * ffd));
    o = add(o, scale(p1, t_sqr * 2.0 * ffa));
    o = add(o, scale(p2, t_sqr * (-6.0 - 2.0 * ffa + 2.0 * ffb + ffc)));
    o = add(o, scale(p3, t_sqr * (6.0 - 2.0 * ffb - ffc + ffd)));
    o = add(o, scale(p4, t_sqr * -ffd));
    o = add(o, scale(p1, t * -ffa));
    o = add(o, scale(p2, t * (ffa - ffb)));
    o = add(o, scale(p3, t * ffb));
    add(p2, o)
}

fn cubic(p2: V3, p3: V3, t: f32) -> V3 {
    let t_sqr = t * t;
    let t_sqr_sqr = t * t_sqr;
    let mut o = [0.0f32; 3];
    o = add(o, scale(p2, t_sqr_sqr * 2.0));
    o = add(o, scale(p3, t_sqr_sqr * -2.0));
    o = add(o, scale(p2, t_sqr * -3.0));
    o = add(o, scale(p3, t_sqr * 3.0));
    add(p2, o)
}

fn bspline(p1: V3, p2: V3, p3: V3, p4: V3, t: f32) -> V3 {
    let one_over_6 = 1.0f32 / 6.0;
    let t_sqr = t * t * one_over_6;
    let t_sqr_sqr = t * t_sqr;
    let t = t * one_over_6;
    let mut o = [0.0f32; 3];
    o = add(o, scale(p1, -t_sqr_sqr));
    o = add(o, scale(p2, t_sqr_sqr * 3.0));
    o = add(o, scale(p3, t_sqr_sqr * -3.0));
    o = add(o, scale(p4, t_sqr_sqr));
    o = add(o, scale(p1, t_sqr * 3.0));
    o = add(o, scale(p2, t_sqr * -6.0));
    o = add(o, scale(p3, t_sqr * 3.0));
    o = add(o, scale(p1, t * -3.0));
    o = add(o, scale(p3, t * 3.0));
    o = add(o, scale(p1, one_over_6));
    o = add(o, scale(p2, 4.0 * one_over_6));
    add(o, scale(p3, one_over_6))
}

pub fn simple_spline(v: f32) -> f32 {
    let s = v * v;
    3.0 * s - 2.0 * s * v
}

pub fn interpolate(kind: u16, pre: V3, start: V3, end: V3, next: V3, f: f32) -> V3 {
    match kind {
        INTERPOLATE_CATMULL_ROM => catmull_rom(pre, start, end, next, f),
        INTERPOLATE_CATMULL_ROM_NORMALIZE => catmull_rom_normalize(pre, start, end, next, f),
        INTERPOLATE_CATMULL_ROM_TANGENT => catmull_rom_tangent(pre, start, end, next, f),
        INTERPOLATE_EASE_IN => {
            let f = (std::f32::consts::PI * f * 0.5).sin();
            lerp3(start, end, f)
        }
        INTERPOLATE_EASE_OUT => {
            let f = 1.0 - (std::f32::consts::PI * f * 0.5 + 0.5 * std::f32::consts::PI).sin();
            lerp3(start, end, f)
        }
        INTERPOLATE_EASE_INOUT => lerp3(start, end, simple_spline(f)),
        INTERPOLATE_LINEAR_INTERP => lerp3(start, end, f),
        INTERPOLATE_KOCHANEK_BARTELS | INTERPOLATE_KOCHANEK_BARTELS_EARLY | INTERPOLATE_KOCHANEK_BARTELS_LATE => {
            let bias = match kind {
                INTERPOLATE_KOCHANEK_BARTELS_EARLY => -1.0,
                INTERPOLATE_KOCHANEK_BARTELS_LATE => 1.0,
                _ => 0.0,
            };
            let (p1n, p4n) = spline_normalize(pre, start, end, next);
            kochanek_bartels(0.77, bias, 0.77, p1n, start, end, p4n, f)
        }
        INTERPOLATE_SIMPLE_CUBIC => {
            let (_, _) = spline_normalize(pre, start, end, next);
            cubic(start, end, f)
        }
        INTERPOLATE_BSPLINE => bspline(pre, start, end, next, f),
        INTERPOLATE_EXPONENTIAL_DECAY => {
            let dt = end[0] - start[0];
            let mut o = [0.0f32; 3];
            if dt > 0.0 {
                let val = 1.0 - ((0.001f32).ln() / dt * (f * dt)).exp();
                o[1] = start[1] + val * (end[1] - start[1]);
            } else {
                o[1] = start[1];
            }
            o
        }
        INTERPOLATE_HOLD => [0.0, start[1], 0.0],
        _ => catmull_rom_normalize_x(pre, start, end, next, f),
    }
}

fn segment(start: Sample, end: Sample, pre: V3, next: V3, time: f32, start_curve: u16, end_curve: u16) -> f32 {
    let dt = end.time - start.time;
    let vs = [start.time, start.value, 0.0];
    let ve = [end.time, end.value, 0.0];
    let f2 = if dt > 0.0 { ((time - start.time) / dt).clamp(0.0, 1.0) } else { 0.0 };
    let earlypart = right_curve(start_curve);
    let laterpart = left_curve(end_curve);
    let out = if earlypart == INTERPOLATE_HOLD {
        let mut o = lerp3(vs, ve, f2);
        o[1] = vs[1];
        o
    } else if laterpart == INTERPOLATE_HOLD {
        let mut o = lerp3(vs, ve, f2);
        o[1] = ve[1];
        o
    } else if earlypart == laterpart {
        interpolate(laterpart, pre, vs, ve, next, f2)
    } else {
        let o1 = interpolate(earlypart, pre, vs, ve, next, f2);
        let o2 = interpolate(laterpart, pre, vs, ve, next, f2);
        lerp3(o1, o2, f2)
    };
    out[1].clamp(0.0, 1.0)
}

fn bounded<'a>(samples: &'a [Sample], n: i32, nullstart: Sample, nullend: Sample) -> (Sample, bool) {
    if n < 0 {
        (nullstart, true)
    } else if n as usize >= samples.len() {
        (nullend, true)
    } else {
        (samples[n as usize], false)
    }
}

fn search(samples: &[Sample], time: f32, nullstart: Sample, nullend: Sample, track_style: bool) -> i32 {
    let count = samples.len() as i32;
    let mut j = (count / 2).max(1);
    let mut i = j;
    while i > -2 && i < count + 1 {
        let s = bounded(samples, i, nullstart, nullend).0;
        let e = bounded(samples, i + 1, nullstart, nullend).0;
        j = (j / 2).max(1);
        if time < s.time {
            i -= j;
        } else if time > e.time {
            i += j;
        } else {
            if track_style && time == e.time {
                i += 1;
            }
            break;
        }
    }
    i
}

pub fn curve_intensity(c: &CurveData, has_end: bool, duration: f32, default_curve: u16, time: f32) -> f32 {
    if !has_end {
        return 0.0;
    }
    let count = c.samples.len() as i32;
    if count < 1 {
        return 1.0;
    }
    let edge_curve = |left: bool| {
        let e = &c.edges[if left { 0 } else { 1 }];
        if e.active {
            e.curve
        } else {
            CURVE_DEFAULT
        }
    };
    let edge_zero = |left: bool| {
        let e = &c.edges[if left { 0 } else { 1 }];
        if e.active {
            e.zero
        } else {
            0.0
        }
    };
    let nullstart = Sample { time: 0.0, value: edge_zero(true), curve: edge_curve(true) };
    let nullend = Sample { time: duration, value: edge_zero(false), curve: edge_curve(false) };
    let i = search(&c.samples, time, nullstart, nullend, false);
    let s = bounded(&c.samples, i, nullstart, nullend).0;
    let e = bounded(&c.samples, i + 1, nullstart, nullend).0;
    let prev = (i - 1).max(-1);
    let next = (i + 2).min(count);
    let (sp, cp) = bounded(&c.samples, prev, nullstart, nullend);
    let (sn, cn) = bounded(&c.samples, next, nullstart, nullend);
    let mut vpre = [sp.time, sp.value, 0.0];
    let mut vnext = [sn.time, sn.value, 0.0];
    if cp {
        vpre[0] = s.time;
    }
    if cn {
        vnext[0] = e.time;
    }
    let mut sc = s.curve;
    let mut ec = e.curve;
    if sc == CURVE_DEFAULT {
        sc = default_curve;
    }
    if ec == CURVE_DEFAULT {
        ec = default_curve;
    }
    segment(s, e, vpre, vnext, time, sc, ec)
}

fn track_zero(t: &FlexTrack, ty: usize, left: bool) -> f32 {
    if ty == 1 {
        return 0.5;
    }
    let e = &t.edges[if left { 0 } else { 1 }];
    if e.active {
        return e.zero;
    }
    if t.min != t.max {
        (0.0 - t.min) / (t.max - t.min)
    } else {
        0.0
    }
}

fn track_edge_curve(t: &FlexTrack, left: bool) -> u16 {
    let e = &t.edges[if left { 0 } else { 1 }];
    if e.active {
        e.curve
    } else {
        CURVE_DEFAULT
    }
}

fn track_frac(t: &FlexTrack, ev: &Event, time: f32, ty: usize) -> f32 {
    let zl = track_zero(t, ty, true);
    if !ev.has_end_time() {
        return zl;
    }
    let samples = &t.samples[ty];
    let count = samples.len() as i32;
    if count < 1 {
        return zl;
    }
    let nullstart = Sample { time: 0.0, value: zl, curve: if ty == 0 { track_edge_curve(t, true) } else { CURVE_DEFAULT } };
    let nullend = Sample { time: ev.duration(), value: track_zero(t, ty, false), curve: if ty == 0 { track_edge_curve(t, false) } else { CURVE_DEFAULT } };
    let i = search(samples, time, nullstart, nullend, true);
    let s = bounded(samples, i, nullstart, nullend).0;
    let e = bounded(samples, i + 1, nullstart, nullend).0;
    let prev = (i - 1).max(-1);
    let next = (i + 2).min(count);
    let sp = bounded(samples, prev, nullstart, nullend).0;
    let sn = bounded(samples, next, nullstart, nullend).0;
    segment(s, e, [sp.time, sp.value, 0.0], [sn.time, sn.value, 0.0], time, s.curve, e.curve)
}

fn track_internal(t: &FlexTrack, ev: &Event, time: f32, ty: usize) -> f32 {
    let mut r = if !ev.has_end_time() || time < ev.start {
        track_zero(t, ty, true)
    } else if time > ev.end {
        track_zero(t, ty, false)
    } else {
        track_frac(t, ev, time - ev.start, ty)
    };
    if ty == 0 && t.min != t.max {
        r = r * (t.max - t.min) + t.min;
    }
    r
}

pub fn track_intensity(t: &FlexTrack, ev: &Event, time: f32, side: usize) -> f32 {
    let mag = track_internal(t, ev, time, 0);
    let mut scale = 1.0;
    if t.combo {
        let balance = track_internal(t, ev, time, 1);
        if side == 0 && balance > 0.5 {
            scale = (1.0 - balance) / 0.5;
        } else if side == 1 && balance < 0.5 {
            scale = balance / 0.5;
        }
    }
    mag * scale
}

pub fn resort(samples: &mut Vec<Sample>, duration: Option<f32>) {
    let n = samples.len();
    for i in 0..n {
        for j in i + 1..n {
            if samples[i].time > samples[j].time {
                samples.swap(i, j);
            }
        }
    }
    if let Some(d) = duration {
        samples.retain(|s| !(s.time < 0.0 || s.time > d));
    }
}

pub fn resort_curve(samples: &mut Vec<Sample>, duration: f32) {
    resort(samples, None);
    samples.retain(|s| !(s.time < 0.0 || s.time > duration + 0.01));
}
