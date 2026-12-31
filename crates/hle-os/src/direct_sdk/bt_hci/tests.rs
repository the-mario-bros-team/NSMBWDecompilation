//! HCI packet aliases, credit updates and event routing.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const EVENT: u32 = 0x8004_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;
const CREDIT: u32 = HCI + 0x80;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, EVENT, HCI] {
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
        7,
        8,
        10,
        12,
        13,
        14,
        15,
        18,
        20,
        22,
        23,
        28,
        30,
        33,
        0x801,
        0x802,
        0x807,
        0x80c,
        0xc03,
        0xc05,
        0xc0d,
        0xc11,
        0xc13,
        0xc14,
        0xc35,
        0x1001,
        0x1003,
        0x1005,
        0x1009,
        0x1404,
        0x1406,
        0xfc00,
        0xfc4c,
        65535,
        u32::MAX,
        seed,
    ][i as usize % 42];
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
    c.gpr[3] = v;
    c.gpr[4] = v;
    c.gpr[7] = event;
    c.gpr[28] = v;
    c.gpr[29] = slot;
    c.gpr[30] = v;
    c.gpr[31] = slot;
    for addr in [sp, event, slot] {
        for off in (0..=64).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        m.write_u8(addr, v as u8).unwrap();
        m.write_u8(addr + 10, v as u8).unwrap();
        m.write_u16(addr + 2, seed as u16).unwrap();
        m.write_u16(addr + 4, (i % 8) as u16).unwrap();
        m.write_u16(addr + 8 + i % 8, (v as u16).swap_bytes())
            .unwrap();
        m.write_u16(addr + 0x6c, v as u16).unwrap();
        m.write_u16(addr + 0x80, v as u16).unwrap();
    }
    m.write_u16(HCI + 0x6c, v as u16).unwrap();
    m.write_u16(CREDIT, v as u16).unwrap();
    m.write_u8(STATE, v as u8).unwrap();

    match pc & 0xffff {
        0xa6c0 => {
            c.gpr[3] = if i >= 48 {
                (sp - 8 + n) | MIRROR
            } else if i >= 32 {
                (sp - 68 + n) | MIRROR
            } else {
                event
            };
        }
        0xa8dc | 0xaa08 if i >= 32 => c.gpr[7] = (sp + 13 + n) | MIRROR,
        0xace8 | 0xb618 => c.gpr[4] = slot,
        0xad00 | 0xad14 | 0xadcc | 0xb6b4 => c.gpr[31] = v,
        0xad68 => c.gpr[29] = event,
        0xada4 | 0xadbc | 0xadc0 => c.gpr[30] = slot,
        0xae04 | 0xaee0 => {
            c.gpr[3] = if i >= 32 {
                (sp - if pc == 0x8020_ae04 { 43 } else { 24 } + n) | MIRROR
            } else {
                event
            };
        }
        0xb2a4 | 0xb5d0 => {
            c.gpr[3] = if i >= 48 {
                (CREDIT - 2 - n) | MIRROR
            } else if i >= 42 {
                (sp - 32 + n) | MIRROR
            } else {
                event
            };
            let offset = if pc == 0x8020_b2a4 { 1 } else { 2 };
            m.write_u16(c.gpr[3] + offset, (v as u16).swap_bytes())
                .unwrap();
        }
        0xb314 | 0xb62c => c.gpr[3] = event,
        0xb96c if i >= 32 => c.gpr[31] = (sp + 12 + n - 0x1650 - 0x7e) | MIRROR,
        0xba98 if i >= 32 => c.gpr[31] = (sp - 0x4340 - 20 + n) | MIRROR,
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
fn recorded_events() {
    recorded(0x8020_a6c0..0x8020_ac78, 40, memory, select, differential)
}
#[test]
fn recorded_packets() {
    recorded(0x8020_ac78..0x8020_b14c, 33, memory, select, differential)
}
#[test]
fn recorded_replies() {
    recorded(0x8020_b14c..0x8020_b91c, 55, memory, select, differential)
}
#[test]
fn recorded_init() {
    recorded(0x8020_b91c..0x8020_cfe8, 16, memory, select, differential)
}

#[test]
fn event_offset_uses_saved_register_bytes_across_mirrors() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = (STACK - 8) | MIRROR;
    c.gpr[31] = 0x0010_ffff;
    c.pc = 0x8020_a6c0;
    m.write_u16(STACK + 16, 0x0e07).unwrap();
    m.write_u8(STATE, 1).unwrap();
    assert_eq!(event::begin(&mut c, &mut m), Some(0x8020_a710));
    assert_eq!(&c.gpr[3..6], &[14, 7, 16]);
    assert_eq!(c.gpr[7], (STACK + 8) | MIRROR);
}
#[test]
fn credit_update_precedes_opcode_and_preserves_full_counter() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8020_b2a4;
    c.gpr[1] = STACK;
    c.gpr[3] = (CREDIT - 1) | MIRROR;
    m.write_u8(CREDIT - 1, 3).unwrap();
    m.write_u16(CREDIT, 0xffff).unwrap();
    assert_eq!(reply::complete(&mut c, &mut m), Some(0x8020_b2f4));
    assert_eq!(half(&m, CREDIT), Some(3));
    assert_eq!(c.gpr[30], 0x300);
    c.pc = 0x8020_ace8;
    c.gpr[4] = HCI;
    m.write_u16(HCI + 0x6c, 65535).unwrap();
    assert_eq!(queue::refill(&mut c, &mut m), Some(0x8020_adc0));
    assert_eq!(c.gpr[0], 65536);
    assert_eq!(half(&m, CREDIT), Some(0));
}
#[test]
fn connection_address_reversal_observes_prior_stores() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8020_aee0;
    c.gpr[1] = STACK;
    c.gpr[3] = (STACK - 20) | MIRROR;
    m.ram_mut(STACK - 20, 10)
        .unwrap()
        .copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 1]);
    assert_eq!(queue::request(&mut c, &mut m), Some(0x8020_af40));
    assert_eq!(m.ram(STACK - 20, 6).unwrap(), &[1, 2, 3, 3, 2, 1]);
    assert_eq!(m.ram(STACK - 24, 3).unwrap(), &[9, 8, 7]);
}
#[test]
fn invalid_derived_addresses_preserve_frame_and_observers() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = END - 16;
    c.gpr[3] = (END - 24) | MIRROR;
    c.gpr[31] = 0x0020_0000;
    decline(event::begin, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[3] = END - 10;
    decline(queue::connected, &mut c, &mut m);
    c.gpr[3] = END - 9;
    decline(queue::request, &mut c, &mut m);
    c.gpr[3] = END - 2;
    decline(reply::complete, &mut c, &mut m);
    c.gpr[3] = END - 3;
    decline(reply::envelope, &mut c, &mut m);
    c.gpr[7] = END - 17;
    decline(event::role, &mut c, &mut m);
    c.gpr[1] = END - 19;
    decline(init::attribute, &mut c, &mut m);
    c.gpr[31] = SLOT;
    decline(init::limits, &mut c, &mut m);
    c.gpr[3] = 0xcc00_0000;
    c.gpr[1] = STACK;
    decline(event::begin, &mut c, &mut m);
}
