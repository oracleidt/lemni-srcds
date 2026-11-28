use super::*;

fn msg_stream(n: usize, seed: u8) -> BitWriter {
    let mut w = BitWriter::new();
    for i in 0..n {
        w.write_ubits(4, NETMSG_TYPE_BITS);
        w.write_cstr(&format!("cmd {} {}", seed, i));
    }
    w
}

fn pump(a: &mut NetChannel, b: &mut NetChannel, loss_pct: u32, rounds: usize) -> (Vec<Received>, Vec<Received>) {
    let mut ra = Vec::new();
    let mut rb = Vec::new();
    let mut seed = 0x1234_5678u32;
    let mut lose = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) % 100 < loss_pct
    };
    for _ in 0..rounds {
        let p = a.transmit(None);
        if !lose() {
            if let Ok(inc) = b.process(&p) {
                rb.extend(inc.reliable);
            }
        }
        let q = b.transmit(None);
        if !lose() {
            if let Ok(inc) = a.process(&q) {
                ra.extend(inc.reliable);
            }
        }
    }
    (ra, rb)
}

#[test]
fn reliable_small_roundtrip() {
    let mut a = NetChannel::new(77);
    let mut b = NetChannel::new(77);
    let m = msg_stream(5, 1);
    a.queue_reliable_bits(&m);
    let (_, rb) = pump(&mut a, &mut b, 0, 4);
    assert_eq!(rb.len(), 1);
    match &rb[0] {
        Received::Messages(d) => {
            let mut r = BitReader::new(d);
            assert_eq!(r.read_ubits(6).unwrap(), 4);
            assert_eq!(r.read_cstr(64).unwrap(), "cmd 1 0");
        }
        _ => panic!(),
    }
    assert!(!a.has_pending_reliable());
}

#[test]
fn large_fragmented_with_loss() {
    let mut a = NetChannel::new(5);
    let mut b = NetChannel::new(5);
    a.compress_min = usize::MAX;
    let mut w = BitWriter::new();
    let payload: Vec<u8> = (0..200_000u32).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
    w.write_bytes(&payload);
    a.queue_reliable_bits(&w);
    a.queue_file("user_custom/aa/bb.dat", payload[..50_000].to_vec());
    let (_, rb) = pump(&mut a, &mut b, 25, 600);
    let msgs: Vec<_> = rb.iter().filter_map(|r| if let Received::Messages(d) = r { Some(d) } else { None }).collect();
    let files: Vec<_> = rb.iter().filter_map(|r| if let Received::File { info, data } = r { Some((info, data)) } else { None }).collect();
    assert_eq!(msgs.len(), 1);
    assert_eq!(&msgs[0][..payload.len()], &payload[..]);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0.name, "user_custom/aa/bb.dat");
    assert_eq!(files[0].1, &payload[..50_000]);
    assert!(!a.has_pending_reliable());
}

#[test]
fn compressed_transfer() {
    let mut a = NetChannel::new(1);
    let mut b = NetChannel::new(1);
    let mut w = BitWriter::new();
    for i in 0..5000 {
        w.write_cstr(&format!("model/props_c17/oildrum{:03}.mdl", i % 50));
    }
    let expect = w.as_bytes().to_vec();
    a.queue_reliable_bits(&w);
    let (_, rb) = pump(&mut a, &mut b, 0, 50);
    match &rb[0] {
        Received::Messages(d) => assert_eq!(&d[..expect.len()], &expect[..]),
        _ => panic!(),
    }
}

#[test]
fn padding_and_flags_match_stock_rules() {
    let mut a = NetChannel::new(0xb7dd47d2);
    let p = a.transmit(None);
    assert_eq!(p.len(), 17);
    assert_eq!(p[8] & 0x20, 0x20);
    let mut b = NetChannel::new(0xb7dd47d2);
    let inc = b.process(&p).unwrap();
    assert!(inc.unreliable_end_bit - inc.unreliable_start_bit < 8);
}

#[test]
fn rejects_wrong_challenge_and_stale() {
    let mut a = NetChannel::new(1);
    let mut b = NetChannel::new(2);
    let p = a.transmit(None);
    assert!(matches!(b.process(&p), Err(NetError::Challenge)));
    let mut c = NetChannel::new(1);
    assert!(c.process(&p).is_ok());
    assert!(matches!(c.process(&p), Err(NetError::Stale(..))));
}
