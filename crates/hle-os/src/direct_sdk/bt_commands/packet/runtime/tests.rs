//! Validate packet fields and command bytes against the Broadcom entry points.
use super::*;
use crate::direct_sdk::{
    bt_commands::packet::{self, hh, l2cap},
    checks::NoIo,
    select,
};
use guest_cpu::direct::Session;

const BASE: u32 = 0x9001_0301;
const ALIAS: u32 = BASE | 0x4000_0000;

#[test]
fn broadcom_preamble_and_opcode_cover_the_whole_halfword_range() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    for n in 0..=u16::MAX {
        let op = n.rotate_left(7);
        let (len, offset, bytes) = preamble(op, n);
        assert_eq!(len, n.wrapping_add(3));
        assert_eq!(offset, 0);
        assert_eq!(bytes, [op as u8, (op >> 8) as u8, n as u8]);
        assert_eq!(opcode([bytes[0], bytes[1]]), op);
        if n <= 255 {
            packet::command(&mut m, BASE, op, n, &[], 0).unwrap();
            assert_eq!(m.read_u16(ALIAS + 2).unwrap(), len);
            assert_eq!(m.ram(ALIAS + 8, 3).unwrap(), bytes);
        }
    }
}

#[test]
fn shared_packet_survives_aliases_direct_calls_and_recycling() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let word = |m: &Mem, p, at| field::<2>(m, p, at, 7, None).map(u16::from_be_bytes);
    packet::command(&mut m, BASE, 0x0c18, 2, &[0x56, 0x34], 2).unwrap();
    assert_eq!(word(&m, ALIAS, 8), Some(0x180c));
    assert_eq!(word(&m, BASE, 2), Some(5));
    // Simulate a callback editing the command after the current loan.
    m.write_u8(BASE + 8, 0x42).unwrap();
    assert_eq!(word(&m, ALIAS, 8), Some(0x180c));
    assert_eq!(field(&m, ALIAS, 8, 8, None), Some([0x42, 0x0c]));
    assert_eq!(packet::opcode(&m, BASE, BASE + 8), Some(0x0c42));

    // Direct calls invalidate the header even if the platform's epoch
    // does not move. L2CAP can also relocate the wire prefix.
    assert_eq!(word(&m, BASE, 0), Some(0));
    hh::queue(&mut m, ALIAS).unwrap();
    assert_eq!(word(&m, BASE, 0), Some(0x170e));
    l2cap::signal(&mut m, ALIAS, 0x42, 8, 3, 9).unwrap();
    let offset = m.read_u16(BASE + 4).unwrap();
    assert_eq!(word(&m, BASE, 4), Some(offset));
    let wire = 8 + u32::from(offset);
    assert_eq!(word(&m, ALIAS, wire), m.read_u16(BASE + wire).ok());
    packet::command(&mut m, ALIAS, 0x0419, 0, &[], 0).unwrap();
    assert_eq!(word(&m, BASE, 8), Some(0x1904));
    assert_eq!(word(&m, BASE, 4), Some(0));
    assert_eq!(with_native_state(|p: &mut Packets| p.0.len()), Some(1));
}

#[test]
fn contiguous_prefix_includes_gaps_but_never_an_unwritten_tail() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.write_u16(BASE + 4, 5).unwrap();
    m.write_u32(BASE + 13, 0x1234_5678).unwrap();
    m.write_u8(BASE + 17, 9).unwrap();
    assert_eq!(field(&m, ALIAS, 17, u64::MAX, Some([9])), Some([9]));
    let key = m.view().offset(BASE, 8).unwrap();
    with_native_state(|p: &mut Packets| {
        let s = &p.0[&key];
        assert_eq!(s.used, 5);
        assert_eq!(&s.packet.stream[..s.used], &[0x12, 0x34, 0x56, 0x78, 9]);
    })
    .unwrap();
    m.write_u16(ALIAS + 13, 0x4321).unwrap();
    // A successful store at the maximum epoch wraps to zero.
    assert_eq!(field(&m, BASE, 13, 0, None), Some([0x12, 0x34]));
    assert_eq!(field(&m, BASE, 13, 1, None), Some([0x43, 0x21]));
    assert_eq!(field::<1>(&m, BASE, 12, 1, None), None);
    assert_eq!(field::<1>(&m, BASE, 13 + CAPACITY as u32, 1, None), None);
    assert_eq!(field::<2>(&m, BASE, 7, 1, None), None);
}

#[test]
fn bounded_pool_requires_a_session_and_a_complete_header() {
    let m = Mem::new(Box::new(NoIo));
    assert_eq!(field::<2>(&m, BASE, 2, 1, None), None);
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    assert_eq!(field::<2>(&m, 0x817f_fffc, 2, 1, None), None);
    assert_eq!(field::<2>(&m, 0x817f_fff8, 8, 1, None), None);
    assert_eq!(field::<4>(&m, BASE, u32::MAX, 1, None), None);
    for i in 0..=256 {
        assert_eq!(field(&m, BASE + i * 32, 2, 1, None), Some([0, 0]));
    }
    assert_eq!(with_native_state(|p: &mut Packets| p.0.len()), Some(1));
}
