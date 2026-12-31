//! Compare recorded blocks using synthetic guest records.
use super::super::checks::{check, decline, recorded, NoIo};
use super::hid::{POOL, STRIDE};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const PACKET: u32 = 0x8004_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, PACKET, POOL - 0x600] {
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
        6,
        8,
        9,
        16,
        17,
        19,
        255,
        65535,
        0x7fff_ffff,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
    let p = PACKET + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = p;
    c.gpr[4] = slot;
    c.gpr[5] = v;
    c.gpr[6] = slot;
    c.gpr[7] = v;
    c.gpr[8] = i;
    c.gpr[9] = p;
    c.gpr[10] = i;
    c.gpr[24] = v;
    c.gpr[25] = i % 17;
    c.gpr[26] = slot;
    c.gpr[27] = seed;
    c.gpr[28] = v;
    c.gpr[29] = i % 17;
    c.gpr[30] = slot;
    c.gpr[31] = slot;
    for addr in [sp, p, slot, POOL + (i % 17) * STRIDE] {
        for off in (0..=52).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [0, 10, 16, 18] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        m.write_u16(addr + 20, v as u16).unwrap();
    }
    for addr in [POOL, POOL + 0x400, POOL + 0x401, 0x803d_4830, slot + 0x401] {
        m.write_u8(addr, v as u8).unwrap();
    }
    match pc & 0x1ffff {
        0xcfe8 | 0xe33c | 0xe924 if i >= 32 => c.gpr[4] = (p + 4 + i % 16) | MIRROR,
        0xd744 => {
            c.gpr[28] = if i >= 32 {
                (p + 6 + i % 12) | MIRROR
            } else {
                slot
            }
        }
        0xd59c | 0xdd2c | 0xe050 | 0xe9f0 | 0xea9c => {
            c.gpr[30] = seed;
            c.gpr[31] = v;
        }
        0xd624 | 0xd8a4 | 0xd920 | 0xd99c | 0xe2f4 => c.gpr[31] = seed,
        0xd58c | 0xd614 | 0xd734 | 0xd894 | 0xd910 | 0xd98c | 0xdcf8 | 0xe040 | 0xe0c4 | 0xe2e4
        | 0xe630 | 0xe9e0 | 0xea8c | 0xeb80 | 0xebe0 | 0xec64 | 0xfe44 | 0xfe58 | 0xffc0
        | 0x10454 | 0x104a4 | 0x104f4 | 0x10544 | 0x10594 | 0x105e4 | 0x10680 | 0x106b8
        | 0x109e0 => c.gpr[3] = v,
        0xe718 if i >= 32 => c.gpr[6] = (p + 1) | MIRROR,
        0xf254 => c.gpr[4] = seed,
        0xf2cc if i >= 32 => c.gpr[9] = (slot + i + 1 + n) | MIRROR,
        0xf36c | 0xfdf0 => c.gpr[31] = 0x803d_0000,
        0xf710 if i >= 32 => c.gpr[1] = (0x803d_4830 + 32 - n) | MIRROR,
        0xfe10 if i >= 32 => c.gpr[1] = (POOL + 0x400 + 16 - n) | MIRROR,
        0xfe64 if i >= 32 => c.gpr[31] = (sp + 20 - 0x340 - n) | MIRROR,
        0x100a4 | 0x100c0 => {
            c.gpr[30] = i % 16 * STRIDE;
            c.gpr[28] = if i >= 32 {
                (POOL + c.gpr[30] + 8 + n) | MIRROR
            } else {
                p
            };
        }
        0x10294 | 0x10ac4 => c.gpr[25] = v,
        0x10830 => {
            c.gpr[4] = if i < 32 {
                (POOL + i * STRIDE).wrapping_sub(430)
            } else {
                seed
            }
        }
        0x10884 if i >= 32 => c.gpr[30] = (if i & 4 == 0 { slot + 6 } else { slot - 4 }) | MIRROR,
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
fn recorded_settings() {
    recorded(0x8020_e01c..0x8020_f348, 56, memory, select, differential)
}
#[test]
fn recorded_devices() {
    recorded(0x8020_f348..0x8021_0634, 48, memory, select, differential)
}
#[test]
fn recorded_links_and_channels() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("8020d878\t"));
    recorded(
        0x8020_cfe8..0x8020_e01c,
        if multi { 30 } else { 18 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8021_0634..0x8021_1000,
        if multi { 31 } else { 29 },
        memory,
        select,
        differential,
    )
}

#[test]
fn address_reads_follow_header_and_each_prior_write() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = PACKET;
    c.gpr[4] = (PACKET + 8) | MIRROR;
    c.gpr[5] = 0x1fe;
    for i in 0..6 {
        m.write_u8(PACKET + 8 + i, 20 + i as u8).unwrap();
    }
    assert_eq!(link::address::<9, 4>(&mut c, &mut m), Some(link::SEND));
    assert_eq!(
        m.ram(PACKET + 8, 10).unwrap(),
        &[9, 4, 7, 25, 24, 25, 7, 4, 9, 254]
    );
    assert_eq!(c.gpr[0], 9);
}

#[test]
fn stores_are_atomic_on_late_faults() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = END - 17;
    c.gpr[4] = SLOT;
    decline(link::address::<9, 4>, &mut c, &mut m);
    c.gpr[3] = PACKET;
    c.gpr[4] = END - 5;
    decline(link::address::<9, 4>, &mut c, &mut m);
    c.gpr[31] = POOL;
    c.gpr[28] = END;
    decline(hid::complete, &mut c, &mut m);
    c.gpr[4] = SLOT;
    c.gpr[30] = END - 21;
    decline(events::accept, &mut c, &mut m);
    c.gpr[1] = END - 23;
    c.gpr[30] = SLOT;
    decline(events::last_slot, &mut c, &mut m);
    c.gpr[9] = END - 7;
    c.gpr[6] = SLOT;
    decline(settings::batch, &mut c, &mut m);
}

#[test]
fn slot_publication_is_last() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[31] = POOL;
    c.gpr[27] = 0x1234;
    c.gpr[29] = 7;
    c.gpr[28] = (POOL + 9) | MIRROR;
    assert_eq!(hid::complete(&mut c, &mut m), Some(0x802d_cdbc));
    assert_eq!(half(&m, POOL + 8), Some(0x1207));
}

#[test]
fn channel_read_sees_mtu_clear_and_precedes_state_change() {
    let mut m = memory();
    for (off, expected) in [(26, 0), (16, 0x1234)] {
        let mut c = Cpu::new();
        c.gpr[4] = SLOT;
        c.gpr[30] = (SLOT + off - 20) | MIRROR;
        m.write_u16(SLOT + off, 0x1234).unwrap();
        assert_eq!(events::accept(&mut c, &mut m), Some(0x8021_2ad4));
        assert_eq!(c.gpr[5], expected);
        assert_eq!(byte(&m, SLOT + 16), Some(2));
    }
}
