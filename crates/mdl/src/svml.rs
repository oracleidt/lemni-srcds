const IPI: f32 = f32::from_bits(0x3ea2f983);
const HPI: f32 = f32::from_bits(0x3fc90fdb);
const D2R: f32 = f32::from_bits(0x3c8efa35);
const P: [f32; 4] = [f32::from_bits(0x40490000), f32::from_bits(0x3a7da000), f32::from_bits(0x34222000), f32::from_bits(0x2cb4611a)];
const K: [f32; 4] = [f32::from_bits(0x362edef8), f32::from_bits(0xb94fb7ff), f32::from_bits(0x3c088766), f32::from_bits(0xbe2aaaa6)];
const SH: f32 = 12582912.0;

#[inline]
pub fn sin(x: f32) -> f32 {
    let sgn = x.to_bits() & 0x8000_0000;
    let ax = f32::from_bits(x.to_bits() & 0x7fff_ffff);
    if !(ax <= 10000.0) {
        return (x as f64).sin() as f32;
    }
    let t = ax * IPI + SH;
    let par = (t.to_bits() & 1) << 31;
    let n = t - SH;
    let mut r = ax - n * P[0];
    r -= n * P[1];
    r -= n * P[2];
    r -= n * P[3];
    let r2 = r * r;
    let r = f32::from_bits(r.to_bits() ^ par);
    let mut k = K[0] * r2 + K[1];
    k = k * r2 + K[2];
    k = k * r2 + K[3];
    let v = r + (r2 * k) * r;
    f32::from_bits(v.to_bits() ^ sgn)
}

#[inline]
pub fn sincos(x: f32) -> (f32, f32) {
    let ax = x.abs();
    if ax < f32::from_bits(0x3900_0000) {
        return (x, 1.0 - (ax * ax) * 0.5);
    }
    (sin(x), sin(ax + HPI))
}

#[inline]
pub fn sincos_pair(x: f32) -> (f32, f32) {
    (sin(x), sin(x + HPI))
}

#[inline]
pub fn deg2rad(d: f32) -> f32 {
    d * D2R
}

pub fn angle_vectors(a: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (sp, cp) = sincos_pair(deg2rad(a[0]));
    let (sy, cy) = sincos_pair(deg2rad(a[1]));
    let (sr, cr) = sincos(deg2rad(a[2]));
    let fwd = [cp * cy, cp * sy, -sp];
    let t = sr * sp;
    let right = [cr * sy - t * cy, -(cr * cy) - t * sy, -(sr * cp)];
    let t = cr * sp;
    let up = [t * cy + sr * sy, t * sy - sr * cy, cr * cp];
    (fwd, right, up)
}

#[cfg(test)]
mod tests {
    #[test]
    fn matches_stock_samples() {
        let cases: &[(f32, f32, f32)] = &[(90.0, -8.742276946805e-08, 9.999998807907e-01), (0.001, 9.999999403954e-01, 1.745329063851e-05), (33.3, 8.358073830605e-01, 5.490227341652e-01), (12345.6, -2.689155042171e-01, 9.631648659706e-01), (-400.0, 7.660444378853e-01, -6.427875757217e-01)];
        for &(y, cx, sy) in cases {
            let (f, _, _) = super::angle_vectors([0.0, y, 0.0]);
            assert_eq!(format!("{:.12e}", f[0]), format!("{:.12e}", cx), "{y}");
            assert_eq!(format!("{:.12e}", f[1]), format!("{:.12e}", sy), "{y}");
        }
        let (_, _, u) = super::angle_vectors([33.3, -71.7, 123.9]);
        assert_eq!(format!("{:.12}", u[1]), "0.030110448599");
        assert_eq!(format!("{:.12}", u[0]), "-0.884184002876");
    }
}
