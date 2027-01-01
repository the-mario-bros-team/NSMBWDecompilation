//! Wire order, interrupted copies, restored packet contents and E1 stepping.
use super::*;
use crate::direct_sdk::{
    bt_commands, bt_hci,
    checks::{check, NoIo},
};
use guest_cpu::{direct::Session, Cpu};

const P: u32 = 0x9001_0301;
const COPY: u32 = 0x8003_0100;
const ALIAS: u32 = 0x4000_0000;
const HCI: u32 = 0x803d_1650;

fn contents(m: &Mem, base: u32) -> Option<(Header, Vec<u8>)> {
    let key = m.view().offset(base, 8)?;
    with_native_state(|packets: &mut Packets| {
        let s = packets.0.get(&key)?;
        Some((s.packet.header, s.packet.stream[..s.used].to_vec()))
    })?
}

#[test]
fn every_length_preserves_event_layer_and_other_bytes() {
    let session = Session::start_with_native(&[], false, true, bt_commands::select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.write_u16(P, 0x2000).unwrap();
    m.write_u16(P + 6, 0x1234).unwrap();
    let data: Vec<_> = (0..=255u8).rev().collect();
    for n in 0..=255usize {
        let params = &data[..n];
        let guard = P + 11 + n as u32;
        m.write_u8(guard, 0xcc).unwrap();
        command(&mut m, P, 0xfc4c, n as u16, params, n).unwrap();
        let (h, b) = contents(&m, P | ALIAS).unwrap();
        assert_eq!(
            h,
            Header {
                event: 0x2000,
                len: n as u16 + 3,
                offset: 0,
                layer: 0x1234
            }
        );
        assert_eq!(header(&m, P), Some(h));
        assert_eq!(b[..3], [0x4c, 0xfc, n as u8]);
        assert_eq!(b[3..], *params);
        assert_eq!(m.ram(P + 8, b.len()).unwrap(), b);
        assert_eq!(m.ram(guard, 1), Some(&[0xcc][..]));
        assert_eq!(opcode(&m, P | ALIAS, P + 8), Some(0xfc4c));
    }
    let before = contents(&m, P);
    m.track_writes();
    // Enabling tracking marks all pages dirty. Start at a clean boundary.
    m.clear_dirty();
    assert_eq!(m.dirty_pages().next(), None);
    assert!(command(&mut m, P, 1, 256, &data, 0).is_none());
    assert!(command(&mut m, 0x8180_0000 - 11, 1, 1, &[0], 1).is_none());
    assert_eq!(contents(&m, P), before);
    assert_eq!(m.dirty_pages().next(), None);
    drop(session);
    let _new = Session::start_with_native(&[], false, true, bt_commands::select).unwrap();
    assert_eq!(contents(&m, P), None);
}

#[test]
fn delayed_parameters_and_mirrored_edits_replace_stale_bytes() {
    let _session = Session::start_with_native(&[], false, true, bt_commands::select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    command(&mut m, P, 0xc13, 248, &[], 0).unwrap();
    assert_eq!(contents(&m, P).unwrap().1, [19, 12, 248]);
    m.write_u32(P + 11, 0x4142_4300).unwrap();
    saved(&m, P | ALIAS);
    let (_, b) = contents(&m, P).unwrap();
    assert_eq!(b.len(), 251);
    assert_eq!(&b[3..7], b"ABC\0");
    m.write_u16((P | ALIAS) + 4, 4).unwrap();
    m.write_u16(P + 2, 4).unwrap();
    m.write_u32(P + 12, 0x0e02_0099).unwrap();
    assert_eq!(event(&m, P, P + 12), Some((14, 2)));
    assert_eq!(contents(&m, P).unwrap().1, [14, 2, 0, 153]);
    m.write_u8(P + 15, 4).unwrap();
    saved(&m, P);
    assert_eq!(contents(&m, P).unwrap().1, [14, 2, 0, 4]);
    // Header near the end of RAM with just two bytes accessible.
    let p = 0x8180_0000 - 10;
    m.write_u16(p + 2, 100).unwrap();
    m.write_u16(p + 8, 0x030c).unwrap();
    assert_eq!(opcode(&m, p, p + 8), Some(0xc03));
    assert_eq!(contents(&m, p).unwrap().1, [3, 12]);
    assert_eq!(opcode(&m, p, p + 9), None);
}

#[test]
fn hid_and_hci_reuse_one_header_and_discard_old_command_bytes() {
    let _session = Session::start_with_native(&[], false, true, bt_commands::select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    command(&mut m, P, 0x1234, 5, &[1, 2, 3, 4, 5], 5).unwrap();
    assert_eq!(contents(&m, P).unwrap().1.len(), 8);
    m.write_u16(P + 4, 4).unwrap();
    assert_eq!(
        prepend(&mut m, P | ALIAS, 10, 2),
        Some(((P | ALIAS) + 11, 0xa2))
    );
    let (h, bytes) = contents(&m, P).unwrap();
    assert_eq!((h.offset, h.len), (3, 8));
    assert!(bytes.is_empty());
    publish(&mut m, P, 640, 1).unwrap();
    assert_eq!(report_length(&m, P | ALIAS), Some(642));
    let rx = consume(&mut m, P | ALIAS, 0xa2).unwrap();
    assert_eq!((rx.report, rx.length, rx.offset), (2, 641, 4));
    assert_eq!(contents(&m, P).unwrap().0, header(&m, P).unwrap());
    let edge = 0x8180_0000 - 8;
    command(&mut m, edge - 4, 0x0102, 0, &[], 0).unwrap();
    let before = contents(&m, edge - 4);
    assert!(prepend(&mut m, edge - 4, 10, 2).is_none());
    assert_eq!(contents(&m, edge - 4), before);
    // A six-byte prefix can still supply the two report fields.
    let p = edge + 2;
    m.write_u16(p + 2, 0).unwrap();
    m.write_u16(p + 4, u16::MAX).unwrap();
    let rx = consume(&mut m, p, 0xbf).unwrap();
    assert_eq!((rx.length, rx.offset), (u32::MAX, 65536));
    assert_eq!((half(&m, p + 2), half(&m, p + 4)), (Some(65535), Some(0)));
    assert!(contents(&m, p).is_none());
}

#[test]
fn command_copy_credit_and_return_paths_match_e1() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let mut blocks = HashMap::new();
    for line in profile.lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x8020_a6c0..=0x8020_f254).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        if let Some(run) = bt_commands::select(pc, &words).or_else(|| bt_hci::select(pc, &words)) {
            blocks.insert(pc, (words, run));
        }
    }
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        for addr in [P, COPY, HCI, 0x8001_0000] {
            m.mark_code(addr, 512).unwrap();
        }
        for (&pc, (words, _)) in &blocks {
            for (i, &w) in words.iter().enumerate() {
                m.write_u32(pc + 4 * i as u32, w).unwrap();
            }
        }
        m.write_u16(HCI + 0x6c, 65535).unwrap();
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let _session = Session::start_with_native(&[], false, false, bt_commands::select).unwrap();
    let step = |pc, c: &mut Cpu, m: &mut Mem, oracle: &mut Mem| {
        c.pc = pc;
        let mut reference = c.clone();
        let (words, run) = &blocks[&pc];
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in words {
            reference.step(oracle).unwrap();
        }
        assert_eq!(run(c, m), Some(reference.pc), "{pc:x}");
        reference.finish_native_leaf(0);
        reference.pc = pc;
        reference.cycles -= words.len() as u64;
        check(c, &reference, m, oracle);
    };
    let mut c = Cpu::new();
    c.gpr[1] = 0x8001_0100;
    c.gpr[3] = P;
    c.gpr[28..32].copy_from_slice(&[0x1234, 0xab, 0x4321, 0x5a5a]);
    step(0x8020_e9f0, &mut c, &mut m, &mut oracle);
    let payload = contents(&m, P).unwrap().1;
    assert_eq!(
        payload,
        [0x33, 0xc, 7, 0x34, 0x12, 0xab, 0x21, 0x43, 0x5a, 0x5a]
    );
    c.gpr[31] = P | ALIAS;
    step(0x8020_ad1c, &mut c, &mut m, &mut oracle);
    assert_eq!(c.gpr[0], 0xc33);
    for mem in [&mut m, &mut oracle] {
        // The nested memcpy has returned with a different offset.
        mem.write_u16(COPY + 2, 10).unwrap();
        mem.write_u16(COPY + 4, 3).unwrap();
    }
    c.gpr[29] = COPY;
    c.gpr[30] = HCI;
    step(0x8020_ad68, &mut c, &mut m, &mut oracle);
    assert_eq!((c.gpr[3], c.gpr[5]), (COPY + 11, 10));
    for mem in [&mut m, &mut oracle] {
        for i in 0..10 {
            let b = mem.ram(c.gpr[4] + i, 1).unwrap()[0];
            mem.write_u8(c.gpr[3] + i, b).unwrap();
        }
    }
    step(0x8020_ad88, &mut c, &mut m, &mut oracle);
    assert_eq!(contents(&m, COPY).unwrap().1, payload);
    c.gpr[4] = HCI;
    step(0x8020_ace8, &mut c, &mut m, &mut oracle);
    assert_eq!(c.gpr[0], 65536);
    step(0x8020_ada4, &mut c, &mut m, &mut oracle);
    assert_eq!(c.gpr[0], u32::MAX);
    assert_eq!(window(|w| w.credits), 65535);
    c.gpr[3] = COPY;
    c.gpr[28] = 0xc33;
    step(0x8020_b62c, &mut c, &mut m, &mut oracle);
    assert_eq!(c.gpr[0], 0xc33);
    for mem in [&mut m, &mut oracle] {
        mem.write_u32(COPY + 11, 0x0e03_0433).unwrap();
        mem.write_u8(COPY + 15, 0x0c).unwrap();
    }
    c.gpr[3] = COPY;
    step(0x8020_a6c0, &mut c, &mut m, &mut oracle);
    assert_eq!((c.gpr[3], c.gpr[4]), (14, 3));
    c.gpr[3] = COPY + 13;
    step(0x8020_b2a4, &mut c, &mut m, &mut oracle);
    assert_eq!(window(|w| w.credits), 4);
    assert_eq!(c.gpr[0], 0xc33);
    c.gpr[3] = P;
    c.gpr[4] = 0x4c;
    c.gpr[5] = 0x1ff;
    step(0x8020_f254, &mut c, &mut m, &mut oracle);
    let (h, b) = contents(&m, P).unwrap();
    assert_eq!((h.len, b), (514, vec![0x4c, 0xfc, 255]));
}
