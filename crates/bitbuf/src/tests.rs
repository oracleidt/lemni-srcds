use crate::*;

#[test]
fn roundtrip_mixed_bits() {
    let mut w = BitWriter::new();
    w.write_bit(true);
    w.write_ubits(5, 3);
    w.write_sbits(-7, 5);
    w.write_u32(0xDEADBEEF);
    w.write_bits_u64(0x0123_4567_89AB_CDEF, 64);
    w.write_cstr("hello");
    w.write_varint32(300);
    w.write_signed_varint32(-12345);
    w.write_ubitvar(3);
    w.write_ubitvar(200);
    w.write_ubitvar(4000);
    w.write_ubitvar(0x12345678);
    w.write_f32(1.5);
    let bytes = w.into_bytes();
    let mut r = BitReader::new(&bytes);
    assert!(r.read_bit().unwrap());
    assert_eq!(r.read_ubits(3).unwrap(), 5);
    assert_eq!(r.read_sbits(5).unwrap(), -7);
    assert_eq!(r.read_u32().unwrap(), 0xDEADBEEF);
    assert_eq!(r.read_u64().unwrap(), 0x0123_4567_89AB_CDEF);
    assert_eq!(r.read_cstr(64).unwrap(), "hello");
    assert_eq!(r.read_varint32().unwrap(), 300);
    assert_eq!(r.read_signed_varint32().unwrap(), -12345);
    assert_eq!(r.read_ubitvar().unwrap(), 3);
    assert_eq!(r.read_ubitvar().unwrap(), 200);
    assert_eq!(r.read_ubitvar().unwrap(), 4000);
    assert_eq!(r.read_ubitvar().unwrap(), 0x12345678);
    assert_eq!(r.read_f32().unwrap(), 1.5);
}

#[test]
fn lsb_first_layout() {
    let mut w = BitWriter::new();
    w.write_ubits(1, 1);
    w.write_ubits(0, 1);
    w.write_ubits(1, 1);
    w.write_ubits(0xF, 4);
    w.write_ubits(1, 1);
    assert_eq!(w.as_bytes(), &[0b1111_1101]);
}

#[test]
fn unaligned_bytes() {
    let mut w = BitWriter::new();
    w.write_ubits(3, 3);
    let payload: Vec<u8> = (0..37u8).collect();
    w.write_bytes(&payload);
    let b = w.into_bytes();
    let mut r = BitReader::new(&b);
    assert_eq!(r.read_ubits(3).unwrap(), 3);
    assert_eq!(r.read_bytes(37).unwrap(), payload);
}

#[test]
fn coords() {
    for &f in &[0.0f32, 1.0, -1.0, 123.5, -4095.96875, 16383.0, 0.03125, -0.5] {
        let mut w = BitWriter::new();
        w.write_bit_coord(f);
        let b = w.into_bytes();
        let got = BitReader::new(&b).read_bit_coord().unwrap();
        assert!((got - f).abs() <= COORD_RESOLUTION, "{f} -> {got}");
    }
    for kind in [CoordMpKind::Normal, CoordMpKind::LowPrecision, CoordMpKind::Integral] {
        for &f in &[0.0f32, 12.0, -700.25, 3000.5, -15000.0] {
            let mut w = BitWriter::new();
            w.write_bit_coord_mp(f, kind);
            let b = w.into_bytes();
            let got = BitReader::new(&b).read_bit_coord_mp(kind).unwrap();
            let tol = match kind {
                CoordMpKind::Integral => 1.0,
                CoordMpKind::LowPrecision => COORD_RESOLUTION_LOWPRECISION,
                CoordMpKind::Normal => COORD_RESOLUTION,
            };
            assert!((got - f).abs() <= tol, "{kind:?} {f} -> {got}");
        }
    }
}

#[test]
fn normals_angles() {
    let mut w = BitWriter::new();
    w.write_bit_normal(-0.5);
    w.write_bit_angle(90.0, 16);
    w.write_bit_vec3_normal([0.6, 0.0, -0.8]);
    let b = w.into_bytes();
    let mut r = BitReader::new(&b);
    assert!((r.read_bit_normal().unwrap() + 0.5).abs() < 0.001);
    assert!((r.read_bit_angle(16).unwrap() - 90.0).abs() < 0.01);
    let n = r.read_bit_vec3_normal().unwrap();
    assert!((n[0] - 0.6).abs() < 0.001 && n[1].abs() < 0.001 && (n[2] + 0.8).abs() < 0.001);
}

#[test]
fn overflow_detected() {
    let b = [0u8; 2];
    let mut r = BitReader::new(&b);
    assert!(r.read_ubits(16).is_ok());
    assert!(r.read_bit().is_err());
}

#[test]
fn append_writer() {
    let mut a = BitWriter::new();
    a.write_ubits(5, 3);
    let mut b = BitWriter::new();
    b.write_ubits(0x1ABC, 13);
    b.write_cstr("x");
    a.append(&b);
    let bytes = a.into_bytes();
    let mut r = BitReader::new(&bytes);
    assert_eq!(r.read_ubits(3).unwrap(), 5);
    assert_eq!(r.read_ubits(13).unwrap(), 0x1ABC);
    assert_eq!(r.read_cstr(8).unwrap(), "x");
}
