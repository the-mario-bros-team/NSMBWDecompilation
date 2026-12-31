//! Synthetic link counters, packet fields and mirrored command buffers.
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
    for addr in [STACK - 512, SLOT, PACKET, CONTEXT, PACKET + 65536] {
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
        9,
        16,
        29,
        30,
        255,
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
    c.gpr[3] = p;
    c.gpr[4] = p;
    c.gpr[5] = v;
    c.gpr[6] = slot;
    c.gpr[7] = v;
    c.gpr[11] = slot;
    c.gpr[16] = p;
    c.gpr[19] = v;
    c.gpr[21] = p;
    c.gpr[22] = p + 4 + i;
    c.gpr[24] = v;
    c.gpr[25] = v;
    c.gpr[26] = v;
    c.gpr[27] = slot;
    c.gpr[28] = slot;
    c.gpr[29] = slot;
    c.gpr[30] = p;
    c.gpr[31] = slot;
    for addr in [sp, p, slot, CONTEXT] {
        for off in (0..=124).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [0, 8, 53, 64, 65, 98, 100, 190, 192, 282, 284, 374] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        for off in [2, 4, 6, 20, 52, 56, 76, 0x7b8, 0x7ba, 0x7c8] {
            m.write_u16(addr + off, v as u16).unwrap();
        }
    }
    m.write_u8(p + u32::from(v as u16) + 9, (i % 4 * 16) as u8)
        .unwrap();
    match pc & 0xffff {
        0x5038 | 0x50bc | 0x50d4 | 0x53c8 | 0x54c4 | 0x56b8 | 0x5a3c | 0x5b6c | 0x5ebc | 0x5f04
        | 0x62a8 | 0x6530 => c.gpr[3] = v,
        0x526c => c.gpr[4] = v,
        0x52d0 => {
            c.gpr[30] = BASE;
            if i < 32 {
                c.gpr[23] = 0x51ec_0000;
                c.gpr[31] = 3;
            } else {
                c.gpr[23] = seed;
                c.gpr[31] = v;
            }
        }
        0x5340 => c.gpr[29] = v,
        0x5408 if i >= 32 => c.gpr[28] = (p + 52 + n) | MIRROR,
        0x5424 | 0x5428 | 0x5604 | 0x56f4 => c.gpr[30] = v,
        0x54d8 => c.gpr[27] = v,
        0x5514 => {
            c.gpr[26] = slot;
            c.gpr[28] = p;
        }
        0x56c0 if i >= 32 => c.gpr[3] = (CONTEXT + 8 - 48) | MIRROR,
        0x58cc | 0x594c => {
            c.gpr[31] = BASE;
            c.gpr[11] = CONTEXT;
        }
        0x5b14 if i >= 32 => c.gpr[27] = (slot + 6 + n) | MIRROR,
        0x5bf4 => c.gpr[4] = v,
        0x5cb0 | 0x60d4 => c.gpr[28] = v,
        0x5da4 => {
            c.gpr[7] = i;
            c.gpr[26] = 0x8035_0000;
            m.write_u32(0x8034_b69c + 4 * i, seed | 3).unwrap();
        }
        0x5e8c if i >= 32 => c.gpr[16] = (sp + 10 + n) | MIRROR,
        0x6300 if i >= 32 => c.gpr[16] = (sp + 72 + n) | MIRROR,
        0x68d8 if i >= 32 => c.gpr[1] = (CONTEXT + 24 - n) | MIRROR,
        0x6938 if i >= 32 => c.gpr[31] = (CONTEXT + 0x7b8 - 88 + n) | MIRROR,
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
fn recorded_receive() {
    recorded(0x8021_5460..0x8021_5cec, 41, memory, select, differential)
}

#[test]
fn recorded_commands_and_credits() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("80215224\t"));
    recorded(
        0x8021_4f04..0x8021_5460,
        if multi { 56 } else { 53 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8021_5cec..0x8021_6aac,
        if multi { 44 } else { 38 },
        memory,
        select,
        differential,
    );
}

#[test]
fn outstanding_is_cleared_before_reloading_the_total() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[3] = SLOT;
    c.gpr[28] = (SLOT + 52) | MIRROR;
    c.gpr[26] = 7;
    c.gpr[27] = 65533;
    assert_eq!(schedule::resume::<true>(&mut c, &mut m), Some(0x8021_4f04));
    assert_eq!(c.gpr[0], 65540);
    assert_eq!(half(&m, SLOT + 56), Some(4));
}

#[test]
fn link_window_thresholds_retain_the_live_carry() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[28] = SLOT;
    c.gpr[30] = BASE;
    c.gpr[23] = 0x51ec_0000;
    c.gpr[31] = 3;
    for ceiling in [0u16, 1, 2, 3, 4, 5, 54614, 65535] {
        m.write_u16(SLOT + 52, ceiling).unwrap();
        schedule::thresholds(&mut c, &mut m).unwrap();
        let scaled = (u32::from(ceiling) * 120 / 100) as u16;
        assert_eq!(half(&m, SLOT + 58), Some(scaled));
        assert_eq!(half(&m, SLOT + 60), Some(scaled.saturating_sub(3)));
        assert_eq!(half(&m, SLOT + 62), Some(scaled.wrapping_add(2)));
        assert_eq!(c.xer & guest_cpu::XER_CA != 0, scaled <= 3);
    }
}

#[test]
fn stack_alias_reloads_response_after_flags() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[16] = (STACK + 72) | MIRROR;
    m.write_u16(STACK + 78, 0x1234).unwrap();
    m.write_u16(STACK + 80, 0x5678).unwrap();
    assert_eq!(command::response(&mut c, &mut m), Some(0x8021_651c));
    assert_eq!(half(&m, STACK + 80), Some(0x3412));
    assert_eq!(half(&m, STACK + 24), Some(0x1234));
}

#[test]
fn free_channels_link_across_the_dispatch_boundary() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[31] = BASE;
    c.gpr[1] = STACK;
    assert_eq!(receive::first_links(&mut c, &mut m), Some(128));
    let head = CONTEXT + 0x178;
    assert_eq!(word(&m, head + 4 * 124 + 8), Some(0));
    receive::last_links(&mut c, &mut m).unwrap();
    for i in 0..9 {
        assert_eq!(word(&m, head + i * 124 + 8), Some(head + (i + 1) * 124));
    }
    assert_eq!(word(&m, CONTEXT + 0x7b0), Some(head));
    assert_eq!(word(&m, CONTEXT + 0x7b4), Some(head + 9 * 124));
}

#[test]
fn late_faults_do_not_partially_commit() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[3] = SLOT;
    c.gpr[28] = END - 5;
    decline(schedule::resume::<true>, &mut c, &mut m);
    c.gpr[28] = SLOT;
    c.gpr[30] = END - 0x4c40;
    decline(schedule::thresholds, &mut c, &mut m);
    c.gpr[31] = END - 15;
    c.gpr[27] = SLOT;
    decline(receive::unpack, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[16] = END - 9;
    decline(command::response, &mut c, &mut m);
    c.gpr[11] = SLOT;
    c.gpr[31] = BASE;
    c.gpr[1] = END - 23;
    decline(receive::last_links, &mut c, &mut m);
    c.gpr[31] = END - 89;
    decline(command::initialize, &mut c, &mut m);
}
