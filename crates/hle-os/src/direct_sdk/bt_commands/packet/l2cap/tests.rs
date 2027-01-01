//! L2CAP frame ownership and the two dispatches that consume each header.
use super::super::{self as packet, Packets};
use super::*;
use crate::direct_sdk::{
    bt_l2cap::native,
    checks::{check, NoIo},
    select,
};
use guest_cpu::{
    direct::{with_native_state, Session},
    Cpu,
};

const P: u32 = 0x9001_0301;
const ALIAS: u32 = 0x4000_0000;
const STACK: u32 = 0x8002_0800;
const TRACE: u32 = 0x803d_4c40;
const CHANNEL: u32 = TRACE + 0x178;
const CFG: u32 = 0x8003_0010;

fn held(m: &Mem, p: u32) -> Option<(Header, Vec<u8>)> {
    let key = m.view().offset(p, 8)?;
    with_native_state(|s: &mut Packets| {
        let slot = s.0.get(&key)?;
        Some((slot.packet.header, slot.packet.stream[..slot.used].to_vec()))
    })?
}

#[test]
fn queue_preserves_signaling_bytes_and_reloads_a_recycled_packet() {
    let _run = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.write_u16(P, 0x2100).unwrap();
    m.write_u16(P + 6, 7).unwrap();
    packet::command(&mut m, P, 0x1234, 1, &[0x80], 1).unwrap();
    signal(&mut m, P | ALIAS, 0x0abc, 8, 3, 0xff).unwrap();
    let mut bytes = vec![0xbc, 0x2a, 16, 0, 12, 0, 1, 0, 3, 0xff, 8, 0];
    let mut h = Header {
        event: 0x2100,
        len: 20,
        offset: 0,
        layer: 7,
    };
    assert_eq!(held(&m, P), Some((h, bytes.clone())));
    let response = connection(0x4123, 0x4567, 1, 2);
    assert_eq!(response, [0x23, 0x41, 0x67, 0x45, 1, 0, 2, 0]);
    m.ram_mut(P + 20, 8).unwrap().copy_from_slice(&response);
    packet::saved(&m, P);
    bytes.extend(response);
    clear_layer(&mut m, P | ALIAS).unwrap();
    h.layer = 0;
    assert_eq!(held(&m, P), Some((h, bytes)));
    m.write_u8((P | ALIAS) + 8, 0x22).unwrap();
    clear_layer(&mut m, P).unwrap();
    assert_eq!(held(&m, P), Some((h, Vec::new())));
    let acl = inspect(&m, P, (P | ALIAS) + 8).unwrap();
    assert_eq!((acl.connection, acl.kind), (0xa22, 2));
    assert_eq!(complete(&m, P), Some((12, 12)));
    assert_eq!(unpack(&mut m, P | ALIAS, P + 10), Some((16, 12, 1)));
    h.offset = 4;
    assert_eq!(held(&m, P), Some((h, vec![12, 0, 1, 0])));
    assert_eq!(consume(&mut m, P, 16), Some(4));
    h.offset = 8;
    h.len = 12;
    assert_eq!(held(&m, P), Some((h, Vec::new())));
    assert_eq!(command(&m, P + 16), Some((3, 0xff, 8)));
    let hid = packet::consume(&mut m, P | ALIAS, 0xa2).unwrap();
    assert_eq!((hid.length, hid.offset), (11, 9));
    assert_eq!(held(&m, P).unwrap().0, header(&m, P).unwrap());
}

#[test]
fn offset_is_stored_between_preamble_and_channel_reads() {
    let _run = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    for delta in -5i32..=1 {
        let p = P + 4;
        let at = p.wrapping_add_signed(delta);
        for i in 0..16 {
            m.write_u8(P - 2 + i, i as u8 * 13).unwrap();
        }
        let read = |m: &Mem, a| u16::from_le_bytes(m.ram(a, 2).unwrap().try_into().unwrap());
        let first = read(&m, at);
        let offset = half(&m, p).unwrap().wrapping_add(4);
        let got = unpack(&mut m, P, at | ALIAS).unwrap();
        assert_eq!(half(&m, p), Some(offset));
        assert_eq!(got, (first, read(&m, at + 2), read(&m, at + 4)));
    }
    let edge = 0x8180_0000;
    let short = edge - 6;
    m.write_u16(short + 4, 65535).unwrap();
    assert_eq!(consume(&mut m, short, 0), Some(65535));
    assert_eq!(half(&m, short + 2), Some(65532));
    assert_eq!(half(&m, short + 4), Some(3));
    assert_eq!(held(&m, short), None);
    let before = held(&m, P);
    m.track_writes();
    m.clear_dirty();
    assert!(signal(&mut m, edge - 19, 1, 4, 2, 3).is_none());
    assert!(unpack(&mut m, P, edge - 5).is_none());
    assert!(consume(&mut m, edge - 5, 4).is_none());
    assert_eq!(m.dirty_pages().next(), None);
    assert_eq!(held(&m, P), before);
}

#[test]
fn link_ownership_survives_interleaved_and_restored_packets() {
    let _run = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let link = |i| TRACE + 8 + i * 92u32;
    for i in 0..4 {
        native::attach(&mut m, link(i) | ALIAS, P + i * 64).unwrap();
        native::set_receiving(&mut m, link(i));
    }
    assert_eq!(native::receiving(&m), Some(link(3)));
    m.write_u32(native::CURRENT | ALIAS, link(1)).unwrap();
    m.write_u32((link(1) | ALIAS) + 80, P + 512).unwrap();
    let restored = native::receiving(&m).unwrap();
    assert_eq!(restored, link(1));
    assert_eq!(native::pending(&m, restored), Some(P + 512));
    native::attach(&mut m, restored, 0).unwrap();
    for i in 0..4 {
        let p = if i == 1 { 0 } else { P + i * 64 };
        assert_eq!(native::pending(&m, link(i)), Some(p));
    }
}

#[test]
fn signal_and_data_frames_round_trip_against_e1() {
    let Some(profile) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        for p in [STACK, P - 32, TRACE, CFG] {
            m.mark_code(p, 4096).unwrap();
        }
        m.write_u16(0x803d_1650 + 124, 0xffff).unwrap();
        m.write_u8(CFG + 2, 1).unwrap();
        m.write_u16(CFG + 4, 640).unwrap();
        m.write_u8(CFG + 32, 1).unwrap();
        m.write_u16(CFG + 34, 0xff41).unwrap();
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let mut blocks = std::collections::HashMap::new();
    for line in std::fs::read_to_string(profile).unwrap().lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x8021_4500..0x8021_7600).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        if let Some(run) = select(pc, &words) {
            for mem in [&mut m, &mut oracle] {
                for (i, w) in words.iter().enumerate() {
                    mem.write_u32(pc + 4 * i as u32, *w).unwrap();
                }
            }
            blocks.insert(pc, (words.len(), run));
        }
    }
    let _run = Session::start_with_native(&[], false, false, select).unwrap();
    let mut c = Cpu::new();
    let mut count = 0;
    let mut step = |pc, inputs: &[(usize, u32)], m: &mut Mem, oracle: &mut Mem| {
        let &(n, run) = &blocks[&pc];
        c.pc = pc;
        c.gpr[1] = STACK;
        for &(i, v) in inputs {
            c.gpr[i] = v;
        }
        let mut expected = c.clone();
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in 0..n {
            expected.step(oracle).unwrap();
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "{pc:x}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= n as u64;
        check(&c, &expected, m, oracle);
        count += 1;
    };
    for i in 0..10 {
        let link = TRACE + 8 + (i % 4) * 92;
        let slot = CHANNEL + i * 124;
        let handle = 0x120 + i;
        let cid = 0x440 + i;
        for mem in [&mut m, &mut oracle] {
            mem.write_u32(slot + 16, link).unwrap();
            mem.write_u16(slot + 20, (64 + i) as u16).unwrap();
            mem.write_u16(slot + 22, cid as u16).unwrap();
            mem.write_u16(link + 40, handle as u16).unwrap();
            mem.write_u16(P + 6, 0x201).unwrap();
        }
        let mut run = |pc, args: &[(usize, u32)]| step(pc, args, &mut m, &mut oracle);
        run(
            0x8021_6c18,
            &[(3, P), (28, handle), (29, 8), (30, 3), (31, 0xf8 + i)],
        );
        run(0x8021_6ec4, &[(3, P | ALIAS), (29, slot), (30, 1), (31, 2)]);
        run(0x8021_4fe0, &[(29, link), (30, P)]);
        run(0x8021_5474, &[(3, P | ALIAS)]);
        run(0x8021_54e0, &[(3, link)]);
        run(0x8021_5514, &[(26, link | ALIAS)]);
        run(0x8021_5630, &[]);
        run(0x8021_5644, &[]);
        run(0x8021_5658, &[]);
        run(0x8021_568c, &[]);
        run(0x8021_59d0, &[(3, P)]);
        run(0x8021_5b14, &[]);
        run(0x8021_5bb0, &[]);
        run(0x8021_5bf4, &[]);
        run(0x8021_5d44, &[(21, P + 16), (22, P + 28)]);
        assert_eq!(native::pending(&m, link), Some(0));
        assert_eq!(command(&m, P + 16), Some((3, (0xf8 + i) as u8, 8)));
        let mut run = |pc, args: &[(usize, u32)]| step(pc, args, &mut m, &mut oracle);
        run(
            0x8021_4624,
            &[(27, slot | ALIAS), (28, P), (31, 0x803d_1650), (5, 9)],
        );
        run(0x8021_4690, &[]);
        assert_eq!(
            held(&m, P).unwrap().1,
            [handle as u8, 0x21, 16, 0, 12, 0, cid as u8, 4]
        );
        let mut run = |pc, args: &[(usize, u32)]| step(pc, args, &mut m, &mut oracle);
        run(0x8021_59d0, &[(3, P | ALIAS)]);
        run(0x8021_5b14, &[]);
        run(0x8021_5bb0, &[]);
        run(0x8021_5bf4, &[]);
        assert_eq!(packet::report_offset(&m, P), Some(9));
        assert_eq!(packet::report_length(&m, P), Some(12));
        let mut run = |pc, args: &[(usize, u32)]| step(pc, args, &mut m, &mut oracle);
        run(
            0x8021_6c18,
            &[(3, P), (28, handle), (29, 12), (30, 4), (31, i)],
        );
        run(0x8021_70c0, &[(3, P), (5, P), (30, slot), (31, CFG)]);
        run(0x8021_70f0, &[]);
        run(0x8021_7124, &[]);
        run(0x8021_72c4, &[]);
        assert_eq!(
            &held(&m, P).unwrap().1[16..],
            &[1, 2, 0x80, 2, 2, 2, 0x41, 0xff]
        );
    }
    // Repeat the byte-dependent paths with both virtual aliases and
    // every possible overlap of the output and a source halfword.
    for delta in -6i32..=6 {
        let mut run = |pc, args: &[(usize, u32)]| step(pc, args, &mut m, &mut oracle);
        let dst = |p: u32| p.wrapping_add_signed(delta) | ALIAS;
        run(
            0x8021_6ec4,
            &[(3, dst(CHANNEL)), (29, CHANNEL), (30, 0x9182), (31, 0xda43)],
        );
        run(0x8021_73a4, &[(3, dst(CFG - 20)), (30, CHANNEL), (31, CFG)]);
        run(0x8021_70f0, &[(4, dst(CFG + 4)), (31, CFG)]);
        run(0x8021_7124, &[(4, dst(CFG + 34)), (31, CFG)]);
        for target in [CHANNEL + 22, P + 2] {
            run(
                0x8021_4690,
                &[(3, dst(target)), (4, 0xffff_00e3), (27, CHANNEL), (28, P)],
            );
        }
    }
    assert_eq!(count, 338);
}
