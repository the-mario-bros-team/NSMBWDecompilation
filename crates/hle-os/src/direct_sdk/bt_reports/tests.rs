//! Compare HID callbacks and report transfers using synthetic device slots.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const PACKET: u32 = 0x8004_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, PACKET, POOL - 0x600, PACKET + 65536] {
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
        10,
        16,
        19,
        255,
        640,
        65535,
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
    c.gpr[3] = POOL;
    c.gpr[4] = p;
    c.gpr[5] = POOL;
    c.gpr[6] = POOL;
    c.gpr[7] = slot;
    c.gpr[8] = slot;
    c.gpr[17] = seed;
    c.gpr[19] = p;
    c.gpr[20] = v;
    c.gpr[21] = v;
    c.gpr[24] = v;
    c.gpr[25] = seed;
    c.gpr[26] = p;
    c.gpr[27] = slot;
    c.gpr[28] = p;
    c.gpr[29] = p;
    c.gpr[30] = slot;
    c.gpr[31] = v;
    for addr in [sp, p, slot, POOL, POOL + (v & 255) * STRIDE] {
        for off in (0..=52).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [0, 1, 16, 17] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        for off in [2, 4, 20, 22, 24] {
            m.write_u16(addr + off, v as u16).unwrap();
        }
    }
    m.write_u32(POOL + 0x340, seed | 3).unwrap();
    m.write_u8(POOL + 0x401, v as u8).unwrap();
    match pc & 0xffff {
        0x1260 | 0x1f18 if i >= 32 => c.gpr[4] = (sp - 32 + n) | MIRROR,
        0x12c0 | 0x12cc | 0x1300 | 0x130c | 0x1340 | 0x134c | 0x1380 | 0x138c | 0x1f7c | 0x1f88
        | 0x1fbc | 0x1fc8 | 0x1ffc | 0x2008 | 0x203c | 0x2048 => c.gpr[3] = v,
        0x1448 if i >= 32 => c.gpr[30] = (p - 8 + n) | MIRROR,
        0x1468 => c.gpr[28] = v,
        0x1594 | 0x15a0 | 0x15d4 | 0x15e0 | 0x1614 | 0x1620 | 0x1654 | 0x1660 | 0x177c => {
            c.gpr[27] = v
        }
        0x17c0 => {
            c.gpr[30] = v;
            if i >= 32 {
                c.gpr[29] = (POOL + 0x340 + n) | MIRROR;
            }
        }
        0x20b8 => {
            m.write_u8(slot + 8, seed as u8).unwrap();
            if i >= 32 {
                c.gpr[7] = (p - 6 + n) | MIRROR;
            }
        }
        0x21fc => c.gpr[5] = v,
        0x22c4 => c.gpr[3] = v & 255,
        0x230c | 0x2320 | 0x234c | 0x235c | 0x245c => c.gpr[4] = v,
        0x2370 => c.gpr[19] = v,
        0x2410 => {
            c.gpr[30] = i & 15;
            c.gpr[17] = v;
        }
        0x24bc if i >= 32 => c.gpr[27] = (p - 15 + n) | MIRROR,
        0x24e4 => c.gpr[3] = v,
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
fn recorded_callbacks() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("802112d8\t"));
    recorded(
        0x8021_1000..0x8021_1508,
        if multi { 27 } else { 15 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8021_1508..0x8021_1814,
        if multi { 29 } else { 17 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8021_1f18..0x8021_22b0,
        if multi { 22 } else { 10 },
        memory,
        select,
        differential,
    );
}

#[test]
fn recorded_reports() {
    recorded(0x8021_22b0..0x8021_2674, 23, memory, select, differential)
}

#[test]
fn connection_and_reports_share_the_same_e1_slot() {
    use crate::direct_sdk::select;
    use guest_cpu::direct::Session;

    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let mut m = memory();
    let mut oracle = memory();
    let mut blocks = std::collections::HashMap::new();
    for line in std::fs::read_to_string(path).unwrap().lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x8021_0000..0x8021_2500).contains(&pc) {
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
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    let step = |pc, c: &mut Cpu, m: &mut Mem, oracle: &mut Mem| {
        let &(count, run) = &blocks[&pc];
        c.pc = pc;
        let mut expected = c.clone();
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in 0..count {
            expected.step(oracle).unwrap();
        }
        assert_eq!(run(c, m), Some(expected.pc), "{pc:x}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= count as u64;
        check(c, &expected, m, oracle);
    };
    for i in 0..16 {
        let p = POOL + i * STRIDE;
        let mirror = p | MIRROR;
        c.gpr[31] = POOL;
        c.gpr[30] = i * STRIDE;
        c.gpr[29] = i;
        c.gpr[28] = SLOT;
        c.gpr[27] = 0x8000;
        step(0x8021_00a4, &mut c, &mut m, &mut oracle);
        step(0x8021_00c0, &mut c, &mut m, &mut oracle);
        c.gpr[30] = mirror;
        c.gpr[27] = 0x40 + i * 2;
        c.gpr[29] = 0x80 + i;
        step(0x8021_0af0, &mut c, &mut m, &mut oracle);
        c.gpr[4] = p;
        step(0x8021_0884, &mut c, &mut m, &mut oracle);
        assert_eq!((c.gpr[4], c.gpr[5]), (0x80 + i, 0x40 + i * 2));
        c.gpr[27] += 1;
        step(0x8021_0b44, &mut c, &mut m, &mut oracle);
        c.gpr[30] = p + 16;
        c.gpr[29] = SLOT;
        c.gpr[0] = 640 - i;
        step(0x8021_1448, &mut c, &mut m, &mut oracle);
        step(0x8021_1474, &mut c, &mut m, &mut oracle);
        step(0x8021_1484, &mut c, &mut m, &mut oracle);
        c.gpr[29] = mirror + 16;
        c.gpr[30] = i;
        step(0x8021_1788, &mut c, &mut m, &mut oracle);
        step(0x8021_1798, &mut c, &mut m, &mut oracle);
        assert_eq!(c.gpr[0], 30);
        for mem in [&mut m, &mut oracle] {
            mem.write_u32(POOL + 0x340, 0x8001_0023).unwrap();
            mem.write_u16(PACKET + 2, 4).unwrap();
            mem.write_u16(PACKET + 4, 2).unwrap();
        }
        step(0x8021_17c0, &mut c, &mut m, &mut oracle);
        c.gpr[25] = i;
        step(0x8021_02d8, &mut c, &mut m, &mut oracle);
        assert_eq!(c.gpr[0], 1);
        c.gpr[3] = i;
        c.gpr[4] = 10;
        c.gpr[8] = PACKET | MIRROR;
        step(0x8021_22c4, &mut c, &mut m, &mut oracle);
        step(0x8021_2338, &mut c, &mut m, &mut oracle);
        assert_eq!(c.gpr[23], 0x41 + i * 2);
        step(0x8021_23c4, &mut c, &mut m, &mut oracle);
        assert_eq!(c.gpr[3], 640 - i);
        c.gpr[30] = i;
        step(0x8021_2410, &mut c, &mut m, &mut oracle);
        for mem in [&mut m, &mut oracle] {
            mem.write_u8(mirror + 17, 0x3e).unwrap();
        }
        step(0x8021_24bc, &mut c, &mut m, &mut oracle);
        assert_eq!(c.gpr[0], 32);
        c.gpr[4] = PACKET;
        c.gpr[7] = PACKET + 1;
        step(0x8021_20b8, &mut c, &mut m, &mut oracle);
        assert_eq!((c.gpr[0], c.gpr[7], c.gpr[8]), (10, i & 3, i));
        c.gpr[31] = i;
        c.gpr[5] = 0x41 + i * 2;
        c.gpr[30] = PACKET;
        step(0x8021_21fc, &mut c, &mut m, &mut oracle);
        step(0x8021_2220, &mut c, &mut m, &mut oracle);
        assert_eq!(c.ctr, 0x8001_0023);
    }
}

#[test]
fn callback_address_reloads_after_publication() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[29] = (POOL + 0x341) | MIRROR;
    c.gpr[30] = 3;
    m.write_u32(POOL + 0x340, 0x8001_0023).unwrap();
    assert_eq!(config::notify(&mut c, &mut m), Some(0x8004_0020));
    assert_eq!(c.ctr, 0x8004_0023);
    assert_eq!(byte(&m, POOL + 3 * STRIDE + 10), Some(1));
}

#[test]
fn prepend_wraps_the_halfword_before_addressing() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[19] = PACKET;
    c.gpr[17] = 10;
    c.gpr[30] = 2;
    m.write_u16(PACKET + 4, 0).unwrap();
    assert_eq!(packet::prepend(&mut c, &mut m), Some(0x8021_245c));
    assert_eq!(half(&m, PACKET + 4), Some(65535));
    assert_eq!(byte(&m, PACKET + 65535 + 8), Some(0xa2));
}

#[test]
fn late_faults_leave_state_retryable() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[19] = END - 16;
    m.write_u16(END - 12, 9).unwrap();
    decline(packet::prepend, &mut c, &mut m);
    c.gpr[26] = PACKET;
    c.gpr[27] = END - 17;
    decline(packet::publish, &mut c, &mut m);
    c.gpr[30] = SLOT;
    c.gpr[29] = END - 32;
    decline(config::respond, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[4] = END - 5;
    decline(packet::receive, &mut c, &mut m);
}
