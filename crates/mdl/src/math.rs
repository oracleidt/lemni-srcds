pub type V3 = [f32; 3];
pub type Quat = [f32; 4];
pub type Mat = [[f32; 4]; 3];

pub const IDENTITY: Mat = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

#[inline]
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub fn scale(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
pub fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}

#[inline]
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn normalize(v: &mut V3) -> f32 {
    let l = length(*v);
    let inv = 1.0 / (l + f32::EPSILON);
    v[0] *= inv;
    v[1] *= inv;
    v[2] *= inv;
    l
}

#[inline]
pub fn lerp3(t: f32, a: V3, b: V3) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub fn quaternion_normalize(q: &mut Quat) -> f32 {
    let mut radius = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    if radius != 0.0 {
        radius = radius.sqrt();
        let iradius = 1.0 / radius;
        q[3] *= iradius;
        q[2] *= iradius;
        q[1] *= iradius;
        q[0] *= iradius;
    }
    radius
}

pub fn quaternion_align(p: &Quat, q: &Quat) -> Quat {
    let mut a = 0.0f32;
    let mut b = 0.0f32;
    for i in 0..4 {
        a += (p[i] - q[i]) * (p[i] - q[i]);
        b += (p[i] + q[i]) * (p[i] + q[i]);
    }
    if a > b {
        [-q[0], -q[1], -q[2], -q[3]]
    } else {
        *q
    }
}

pub fn quaternion_blend_no_align(p: &Quat, q: &Quat, t: f32) -> Quat {
    let sclp = 1.0 - t;
    let sclq = t;
    let mut qt = [0.0f32; 4];
    for i in 0..4 {
        qt[i] = sclp * p[i] + sclq * q[i];
    }
    quaternion_normalize(&mut qt);
    qt
}

pub fn quaternion_blend(p: &Quat, q: &Quat, t: f32) -> Quat {
    let q2 = quaternion_align(p, q);
    quaternion_blend_no_align(p, &q2, t)
}

pub fn quaternion_identity_blend(p: &Quat, t: f32) -> Quat {
    let sclp = 1.0 - t;
    let mut qt = [p[0] * sclp, p[1] * sclp, p[2] * sclp, 0.0];
    if qt[3] < 0.0 {
        qt[3] = p[3] * sclp - t;
    } else {
        qt[3] = p[3] * sclp + t;
    }
    quaternion_normalize(&mut qt);
    qt
}

pub fn quaternion_slerp_no_align(p: &Quat, q: &Quat, t: f32) -> Quat {
    let mut qt = [0.0f32; 4];
    let cosom = p[0] * q[0] + p[1] * q[1] + p[2] * q[2] + p[3] * q[3];
    if (1.0 + cosom) > 0.000001 {
        let (sclp, sclq);
        if (1.0 - cosom) > 0.000001 {
            let omega = cosom.acos();
            let sinom = omega.sin();
            sclp = ((1.0 - t) * omega).sin() / sinom;
            sclq = (t * omega).sin() / sinom;
        } else {
            sclp = 1.0 - t;
            sclq = t;
        }
        for i in 0..4 {
            qt[i] = sclp * p[i] + sclq * q[i];
        }
    } else {
        qt[0] = -q[1];
        qt[1] = q[0];
        qt[2] = -q[3];
        qt[3] = q[2];
        let sclp = ((1.0 - t) * (0.5 * std::f32::consts::PI)).sin();
        let sclq = (t * (0.5 * std::f32::consts::PI)).sin();
        for i in 0..3 {
            qt[i] = sclp * p[i] + sclq * qt[i];
        }
    }
    qt
}

pub fn quaternion_slerp(p: &Quat, q: &Quat, t: f32) -> Quat {
    let q2 = quaternion_align(p, q);
    quaternion_slerp_no_align(p, &q2, t)
}

pub fn quaternion_scale(p: &Quat, t: f32) -> Quat {
    let mut sinom = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    sinom = sinom.min(1.0);
    let sinsom = (sinom.asin() * t).sin();
    let t = sinsom / (sinom + f32::EPSILON);
    let mut q = [p[0] * t, p[1] * t, p[2] * t, 0.0];
    let mut r = 1.0 - sinsom * sinsom;
    if r < 0.0 {
        r = 0.0;
    }
    r = r.sqrt();
    q[3] = if p[3] < 0.0 { -r } else { r };
    q
}

pub fn quaternion_mult(p: &Quat, q: &Quat) -> Quat {
    let q2 = quaternion_align(p, q);
    [
        p[0] * q2[3] + p[1] * q2[2] - p[2] * q2[1] + p[3] * q2[0],
        -p[0] * q2[2] + p[1] * q2[3] + p[2] * q2[0] + p[3] * q2[1],
        p[0] * q2[1] - p[1] * q2[0] + p[2] * q2[3] + p[3] * q2[2],
        -p[0] * q2[0] - p[1] * q2[1] - p[2] * q2[2] + p[3] * q2[3],
    ]
}

pub fn quaternion_sm(s: f32, p: &Quat, q: &Quat) -> Quat {
    let p1 = quaternion_scale(p, s);
    let mut q1 = quaternion_mult(&p1, q);
    quaternion_normalize(&mut q1);
    q1
}

pub fn quaternion_ma(p: &Quat, s: f32, q: &Quat) -> Quat {
    let q1 = quaternion_scale(q, s);
    let mut p1 = quaternion_mult(p, &q1);
    quaternion_normalize(&mut p1);
    p1
}

pub fn angle_quaternion_radian(a: V3) -> Quat {
    let (sy, cy) = (a[2] * 0.5).sin_cos();
    let (sp, cp) = (a[1] * 0.5).sin_cos();
    let (sr, cr) = (a[0] * 0.5).sin_cos();
    let sr_cp = sr * cp;
    let cr_sp = cr * sp;
    let cr_cp = cr * cp;
    let sr_sp = sr * sp;
    [sr_cp * cy - cr_sp * sy, cr_sp * cy + sr_cp * sy, cr_cp * sy - sr_sp * cy, cr_cp * cy + sr_sp * sy]
}

pub fn angle_quaternion_deg(a: V3) -> Quat {
    let (sy, cy) = (a[1].to_radians() * 0.5).sin_cos();
    let (sp, cp) = (a[0].to_radians() * 0.5).sin_cos();
    let (sr, cr) = (a[2].to_radians() * 0.5).sin_cos();
    let sr_cp = sr * cp;
    let cr_sp = cr * sp;
    let cr_cp = cr * cp;
    let sr_sp = sr * sp;
    [sr_cp * cy - cr_sp * sy, cr_sp * cy + sr_cp * sy, cr_cp * sy - sr_sp * cy, cr_cp * cy + sr_sp * sy]
}

pub fn quaternion_matrix(q: &Quat, pos: V3) -> Mat {
    let (x, y, z, w) = (q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64);
    let (xf, yf, zf, wf) = (q[0], q[1], q[2], q[3]);
    [
        [(1.0 - 2.0 * y * y - 2.0 * z * z) as f32, 2.0 * xf * yf - 2.0 * wf * zf, 2.0 * xf * zf + 2.0 * wf * yf, pos[0]],
        [(2.0 * x * y + 2.0 * w * z) as f32, 1.0 - 2.0 * xf * xf - 2.0 * zf * zf, 2.0 * yf * zf - 2.0 * wf * xf, pos[1]],
        [(2.0 * x * z - 2.0 * w * y) as f32, 2.0 * yf * zf + 2.0 * wf * xf, 1.0 - 2.0 * xf * xf - 2.0 * yf * yf, pos[2]],
    ]
}

pub fn matrix_quaternion_pos(m: &Mat) -> (Quat, V3) {
    let mut q = [0.0f32; 4];
    let trace = m[0][0] + m[1][1] + m[2][2] + 1.0;
    if trace > 1.0 + f32::EPSILON {
        q[0] = m[2][1] - m[1][2];
        q[1] = m[0][2] - m[2][0];
        q[2] = m[1][0] - m[0][1];
        q[3] = trace;
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let t = 1.0 + m[0][0] - m[1][1] - m[2][2];
        q[0] = t;
        q[1] = m[1][0] + m[0][1];
        q[2] = m[0][2] + m[2][0];
        q[3] = m[2][1] - m[1][2];
    } else if m[1][1] > m[2][2] {
        let t = 1.0 + m[1][1] - m[0][0] - m[2][2];
        q[0] = m[0][1] + m[1][0];
        q[1] = t;
        q[2] = m[2][1] + m[1][2];
        q[3] = m[0][2] - m[2][0];
    } else {
        let t = 1.0 + m[2][2] - m[0][0] - m[1][1];
        q[0] = m[0][2] + m[2][0];
        q[1] = m[2][1] + m[1][2];
        q[2] = t;
        q[3] = m[1][0] - m[0][1];
    }
    quaternion_normalize(&mut q);
    (q, [m[0][3], m[1][3], m[2][3]])
}

pub fn angle_matrix(angles: V3, origin: V3) -> Mat {
    let (sy, cy) = crate::svml::sincos_pair(crate::svml::deg2rad(angles[1]));
    let (sp, cp) = crate::svml::sincos_pair(crate::svml::deg2rad(angles[0]));
    let (sr, cr) = crate::svml::sincos(crate::svml::deg2rad(angles[2]));
    let crcy = cr * cy;
    let crsy = cr * sy;
    let srcy = sr * cy;
    let srsy = sr * sy;
    let t = sp * sr;
    let u = sp * cr;
    [[cp * cy, t * cy - crsy, u * cy + srsy, origin[0]], [cp * sy, t * sy + crcy, u * sy - srcy, origin[1]], [-sp, sr * cp, cr * cp, origin[2]]]
}

pub fn concat_transforms(a: &Mat, b: &Mat) -> Mat {
    let mut o = [[0.0f32; 4]; 3];
    for i in 0..3 {
        for j in 0..4 {
            o[i][j] = a[i][0] * b[0][j] + (a[i][1] * b[1][j] + a[i][2] * b[2][j]);
        }
        o[i][3] += a[i][3];
    }
    o
}

pub fn matrix_invert(m: &Mat) -> Mat {
    let mut o = [[0.0f32; 4]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = m[j][i];
        }
    }
    let t = [m[0][3], m[1][3], m[2][3]];
    for i in 0..3 {
        o[i][3] = -(t[0] * o[i][0] + t[1] * o[i][1] + t[2] * o[i][2]);
    }
    o
}

#[inline]
pub fn matrix_position(m: &Mat) -> V3 {
    [m[0][3], m[1][3], m[2][3]]
}

#[inline]
pub fn vector_rotate(v: V3, m: &Mat) -> V3 {
    [dot(v, [m[0][0], m[0][1], m[0][2]]), dot(v, [m[1][0], m[1][1], m[1][2]]), dot(v, [m[2][0], m[2][1], m[2][2]])]
}

#[inline]
pub fn vector_irotate(v: V3, m: &Mat) -> V3 {
    [v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0], v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1], v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2]]
}

#[inline]
pub fn vector_transform(v: V3, m: &Mat) -> V3 {
    [dot(v, [m[0][0], m[0][1], m[0][2]]) + m[0][3], dot(v, [m[1][0], m[1][1], m[1][2]]) + m[1][3], dot(v, [m[2][0], m[2][1], m[2][2]]) + m[2][3]]
}

#[inline]
pub fn vector_itransform(v: V3, m: &Mat) -> V3 {
    let t = [v[0] - m[0][3], v[1] - m[1][3], v[2] - m[2][3]];
    [t[0] * m[0][0] + t[1] * m[1][0] + t[2] * m[2][0], t[0] * m[0][1] + t[1] * m[1][1] + t[2] * m[2][1], t[0] * m[0][2] + t[1] * m[1][2] + t[2] * m[2][2]]
}

pub fn matrix_angles(m: &Mat) -> V3 {
    let forward = [m[0][0], m[1][0], m[2][0]];
    let left = [m[0][1], m[1][1], m[2][1]];
    let up = [0.0, 0.0, m[2][2]];
    let xy_dist = (forward[0] * forward[0] + forward[1] * forward[1]).sqrt();
    if xy_dist > 0.001 {
        [(-forward[2]).atan2(xy_dist).to_degrees(), forward[1].atan2(forward[0]).to_degrees(), left[2].atan2(up[2]).to_degrees()]
    } else {
        [(-forward[2]).atan2(xy_dist).to_degrees(), (-left[0]).atan2(left[1]).to_degrees(), 0.0]
    }
}

pub fn quaternion_angles(q: &Quat) -> V3 {
    let m = quaternion_matrix(q, [0.0; 3]);
    matrix_angles(&m)
}

#[inline]
pub fn simple_spline(v: f32) -> f32 {
    let s = v * v;
    3.0 * s - 2.0 * s * v
}

fn hermite4(p1: f32, p2: f32, d1: f32, d2: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t * t2;
    let b1 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let b2 = 1.0 - b1;
    let b3 = t3 - 2.0 * t2 + t;
    let b4 = t3 - t2;
    let mut o = p1 * b1;
    o += p2 * b2;
    o += d1 * b3;
    o += d2 * b4;
    o
}

pub fn hermite_spline_v(p0: V3, p1: V3, p2: V3, t: f32) -> V3 {
    let e10 = sub(p1, p0);
    let e21 = sub(p2, p1);
    let t2 = t * t;
    let t3 = t * t2;
    let b1 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let b2 = 1.0 - b1;
    let b3 = t3 - 2.0 * t2 + t;
    let b4 = t3 - t2;
    let mut o = scale(p1, b1);
    for k in 0..3 {
        o[k] += b2 * p2[k];
        o[k] += b3 * e10[k];
        o[k] += b4 * e21[k];
    }
    o
}

pub fn hermite_spline_q(q0: &Quat, q1: &Quat, q2: &Quat, t: f32) -> Quat {
    let q0a = quaternion_align(q2, q0);
    let q1a = quaternion_align(q2, q1);
    let mut o = [0.0f32; 4];
    for k in 0..4 {
        o[k] = hermite4(q1a[k], q2[k], q1a[k] - q0a[k], q2[k] - q1a[k], t);
    }
    quaternion_normalize(&mut o);
    o
}

pub fn angle_normalize(a: f32) -> f32 {
    let mut a = a % 360.0;
    if a > 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}
