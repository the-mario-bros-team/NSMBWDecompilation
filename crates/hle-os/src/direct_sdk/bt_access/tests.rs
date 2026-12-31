//! Callback, service and device state checks with synthetic RAM.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const EVENT: u32 = 0x8004_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, EVENT, BTM - 0x600] {
        m.mark_code(addr, 16384).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        8,
        12,
        16,
        64,
        128,
        255,
        65535,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
    let event = EVENT + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = event;
    c.gpr[4] = event;
    c.gpr[5] = event;
    c.gpr[6] = v;
    c.gpr[7] = slot;
    c.gpr[12] = seed;
    c.gpr[24] = event;
    c.gpr[25] = v;
    c.gpr[26] = v;
    c.gpr[27] = v;
    c.gpr[28] = v;
    c.gpr[29] = v;
    c.gpr[30] = slot;
    c.gpr[31] = slot;
    for addr in [sp, event, slot] {
        for off in (0..=80).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [14, 74, 0x76, 0x7f, 0x80, 0x81, 0x82, 0x85] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        m.write_u16(
            addr + 12,
            if addr == slot && i >= 32 {
                seed as u16
            } else {
                v as u16
            },
        )
        .unwrap();
        m.write_u16(addr + 24, v as u16).unwrap();
        m.write_u32(addr + 4, v).unwrap();
    }
    for off in [0x1978, 0x197a, 0x197b, 0x197c, 0x199e, 0x27c0] {
        m.write_u8(BTM + off, v as u8).unwrap();
    }
    for off in [0x191c, 0x192c, 0x1934, 0x1974] {
        m.write_u32(BTM + off, v).unwrap();
    }
    match pc & 0xffff {
        0x8190 | 0x8570 | 0x85f4 | 0x87e0 | 0x8aac | 0x8d3c | 0x9048 | 0x973c | 0xa078 | 0xa090
        | 0xa1d8 | 0xa234 | 0xa288 | 0xa2c0 | 0xa364 => c.gpr[3] = v,
        0x8200 if i >= 32 => c.gpr[30] = (BTM + 0x199e - 24 - n) | MIRROR,
        0x82e8 | 0xa2a0 | 0xa344 => c.gpr[4] = v,
        0x8358 if i >= 32 => c.gpr[30] = (event + 14 - n) | MIRROR,
        0x83dc | 0x8454 if i >= 32 => c.gpr[7] = event,
        0x8478 => c.gpr[7] = v,
        0x84d0 if i >= 32 => c.gpr[30] = (LEVEL - 4 - n) | MIRROR,
        0x8758 => c.gpr[5] = v,
        0x87b4 if i >= 32 => c.gpr[5] = (slot - 14 + n) | MIRROR,
        0x885c if i >= 32 => c.gpr[1] = (BTM + 0x197a + 32 - n) | MIRROR,
        0x8bb4 | 0x8e70 | 0x8f04 | 0x939c => c.gpr[31] = v,
        0x8bbc | 0x8cfc | 0x8f50 | 0x8fc8 | 0x96d0 => c.gpr[30] = v,
        0x8bd4 if i >= 32 => c.gpr[31] = (BTM + 0x192c - 0x76 + n) | MIRROR,
        0x8bec => {
            c.gpr[29] = slot;
            m.write_u32(slot + 0x192c, v).unwrap();
        }
        0x93c8 if i >= 32 => c.gpr[31] = (BTM + 0x1974 - 0x81 + n) | MIRROR,
        0xa0b0 if i >= 32 => c.gpr[1] = (LEVEL - 4 + n) | MIRROR,
        0xa414 if i >= 32 => c.gpr[30] = (LEVEL - 0x81) | MIRROR,
        _ => {}
    }
    m.clear_dirty();
    c
}
fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for j in 0..32 {
            assert_eq!(c.gpr[j], expected.gpr[j], "r{j} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_access() {
    recorded(0x8020_8000..0x8020_85c0, 46, memory, select, differential)
}
#[test]
fn recorded_requests() {
    recorded(0x8020_85c0..0x8020_8d80, 44, memory, select, differential)
}
#[test]
fn recorded_completions() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("8020974c\t"));
    recorded(
        0x8020_8d80..0x8020_a0b0,
        if multi { 41 } else { 40 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8020_a0b0..0x8020_a6c0,
        if multi { 33 } else { 30 },
        memory,
        select,
        differential,
    )
}

#[test]
fn handle_comparison_changes_only_cr1() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[30] = SLOT;
    c.pc = 0x8020_a118;
    for (handle, field, next) in [
        (0xffff, 2, 0x8020_a124),
        (0xfffe, 8, 0x8020_a180),
        (0, 8, 0x8020_a180),
    ] {
        m.write_u16(SLOT + 24, handle).unwrap();
        for overflow in [0, 1] {
            c.cr = 0xdead_beef;
            c.xer = overflow << 31;
            assert_eq!(procedure::handle(&mut c, &mut m), Some(next));
            assert_eq!(c.cr, 0xd0ad_beef | ((field | overflow) << 24));
            assert_eq!(c.gpr[0], u32::from(handle));
        }
    }
}
#[test]
fn service_flags_reload_after_pointer_store() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[31] = SLOT;
    c.pc = 0x8020_87b4;
    let service = (SLOT - 14) | MIRROR;
    c.gpr[5] = service;
    c.gpr[29] = 0x1237;
    c.gpr[30] = EVENT;
    c.gpr[26] = 0x101;
    m.write_u8(SLOT + 0x76, 255).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(access::link(&mut c, &mut m), Some(EXECUTE));
    assert_eq!(word(&m, SLOT), Some(service));
    assert_eq!(word(&m, SLOT + 4), Some(0x1237));
    assert_eq!(word(&m, SLOT + 8), Some(EVENT));
    assert_eq!(byte(&m, SLOT + 0x81), Some(service >> 24));
    assert_eq!(byte(&m, SLOT + 0x80), Some(1));
    assert_eq!(byte(&m, SLOT + 0x76), Some(254));
    assert_ne!(epoch, m.code_epoch());
}
#[test]
fn deliver_preserves_callback_until_separate_clear() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.pc = 0x8020_908c;
    c.gpr[31] = SLOT;
    c.gpr[4] = 0x1234;
    m.write_u32(SLOT + 4, 0x1237).unwrap();
    m.write_u32(SLOT + 8, EVENT).unwrap();
    assert_eq!(complete::deliver(&mut c, &mut m), Some(0x1234));
    assert_eq!((c.lr, c.ctr, c.calls), (0x8020_90a4, 0x1237, 1));
    assert_eq!(&c.gpr[3..6], &[SLOT + 28, EVENT, 0x34]);
    assert_eq!(word(&m, SLOT + 4), Some(0x1237));
    c.pc = c.lr;
    assert_eq!(complete::clear(&mut c, &mut m), Some(0x802d_cdbc));
    assert_eq!(word(&m, SLOT + 4), Some(0));
}
#[test]
fn invalid_fields_decline_before_any_writes() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[30] = SLOT;
    c.gpr[4] = END - 14;
    decline(access::bind, &mut c, &mut m);
    c.gpr[30] = END - 0x81;
    decline(access::request, &mut c, &mut m);
    c.gpr[31] = SLOT;
    c.gpr[5] = END - 14;
    decline(access::link, &mut c, &mut m);
    c.gpr[31] = END - 0x85;
    decline(complete::assign, &mut c, &mut m);
    c.gpr[31] = END - 0x76;
    decline(complete::handle, &mut c, &mut m);
    c.gpr[31] = END - 0x81;
    decline(complete::reset, &mut c, &mut m);
    c.gpr[31] = END - 11;
    decline(complete::deliver, &mut c, &mut m);
    c.gpr[30] = END - 0x7f;
    decline(procedure::submit, &mut c, &mut m);
    c.gpr[30] = 0xcc00_0000;
    decline(procedure::get_name, &mut c, &mut m);
}
