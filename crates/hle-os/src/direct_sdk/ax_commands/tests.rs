//! AX command boundaries, publication order and optional E1 differential tests.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const SP: u32 = 0x8002_0100;
const SDA: u32 = 0x8004_0000;
const LIST: u32 = 0x9001_0021;
const ROUTE: u32 = 0x8008_0021;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for base in [SP - 128, SDA - 0x5200, LIST, ROUTE, 0x8037_c880] {
        m.mark_code(base, 4096).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let edge = [
        0,
        1,
        2,
        3,
        35,
        36,
        37,
        179,
        180,
        181,
        32768,
        32769,
        u32::MAX,
        0x7fff_ffff,
        0x8000_0000,
        seed,
    ];
    let value = edge[(i % 16) as usize];
    let mut c = Cpu::new();
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 0x0707_0707));
    c.pc = pc;
    c.calls = 7;
    c.cycles = 5;
    c.lr = !seed;
    c.cr = seed;
    c.xer = !seed;
    c.ctr = [0, 1, 2, seed][(i % 4) as usize];
    c.gpr[1] = SP;
    c.gpr[3] = value;
    c.gpr[4] = !seed;
    c.gpr[13] = SDA;
    c.gpr[30] = ROUTE;
    c.gpr[31] = ROUTE;
    for base in [SP - 128, SDA - 0x5200, LIST, ROUTE] {
        for j in 0..96 {
            m.write_u32(base + 4 * j, seed ^ (j * 719)).unwrap();
        }
    }
    for off in [MODE, 0x5120, 0x50f8, 0x50e0, 0x50d0, 0x5100] {
        m.write_u32(SDA - off, value).unwrap();
    }
    m.write_u32(SDA - 0x50fc, if i % 2 == 0 { 180 } else { seed })
        .unwrap();
    m.write_u32(SDA - 0x5104, edge[((i + 5) % 16) as usize])
        .unwrap();
    m.write_u32(SP + 8, value).unwrap();
    m.write_u32(SDA - 0x61c8, seed).unwrap();
    m.write_u16(SDA - 0x61c4, i as u16).unwrap();
    let addr = pc & 65535;
    // Aliases with the stack, costs, route words and mixer fields. The
    // output pointer itself is tested separately as a required decline.
    let dest = match i % 8 {
        1 => (SP + 8) | 0x4000_0000,
        2 => (ROUTE | 0x4000_0000) + (i / 8),
        3 => (SDA - 0x5130) | 0x4000_0000,
        4 => (SDA - 0x5124) | 0x4000_0000,
        5 => SDA - 0x5120,
        _ => LIST,
    };
    m.write_u32(SDA - CURSOR, dest).unwrap();
    match addr {
        0x0f3c | 0x1784 => c.gpr[4] = if i % 2 == 0 { dest } else { ROUTE },
        0x1628 | 0x16a8 => c.gpr[3] = if i % 2 == 0 { dest } else { ROUTE },
        0x1804 => c.gpr[5] = if i % 2 == 0 { dest } else { ROUTE },
        0x1e08 => c.gpr[5] = LIST,
        0x1e50 | 0x1e94 => c.gpr[4] = LIST,
        0x1ce0 if i % 4 == 2 => c.gpr[1] = (SDA - 0x61c8 + 16) | 0x4000_0000,
        0x1ee0 if i % 3 == 2 => c.gpr[1] = (SDA - 0x50f8 - 8) | 0x4000_0000,
        0x1fac if i % 3 == 2 => c.gpr[1] = (SDA - 0x5108 - 36) | 0x4000_0000,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn fault_input(c: &mut Cpu, m: &mut Mem) -> bool {
    match c.pc & 65535 {
        0x0e90 => c.gpr[13] = END + CURSOR,
        0x0ec8 | 0x0f3c | 0x1014 => m.write_u32(SDA - CURSOR, END - 4).unwrap(),
        0x1394 | 0x1444 | 0x14f4 => c.gpr[1] = END - 8,
        0x13a0 | 0x1450 | 0x1500 => m.write_u32(SDA - CURSOR, END - 6).unwrap(),
        0x1400 | 0x14b0 | 0x1560 => m.write_u32(SDA - CURSOR, END - 2).unwrap(),
        0x159c => c.gpr[13] = END + 0x5120,
        0x15a8 => m.write_u32(SDA - CURSOR, END - 8).unwrap(),
        0x1628 => c.gpr[30] = END - 8,
        0x16a8 => c.gpr[30] = END - 12,
        0x1784 => m.write_u32(SDA - CURSOR, END - 10).unwrap(),
        0x1804 => c.gpr[13] = END + CURSOR,
        0x182c | 0x1fac => c.gpr[1] = END - 36,
        0x1850 => c.gpr[13] = END + 0x5110,
        0x1900 => c.gpr[13] = END + 0x512a,
        0x1ce0 => c.gpr[13] = END + 0x50e0,
        0x1d60 => c.gpr[13] = END + 0x50e4,
        0x1da4 | 0x1da8 => c.gpr[13] = END + 0x50e0,
        0x1db4 => c.gpr[1] = END - 20,
        0x1dd0 | 0x1f90 => c.gpr[13] = END + 0x50d0,
        0x1e08 => c.gpr[5] = END - 32,
        0x1e40 => c.gpr[31] = END - 0x5e0 - 28,
        0x1e50 => c.gpr[4] = END - 28,
        0x1e84 => c.gpr[31] = END - 0x40 - 36,
        0x1e94 => c.gpr[4] = END - 36,
        0x1ee0 => c.gpr[1] = END - 20,
        0x1f4c => c.gpr[13] = END + 0x50d8,
        0x2020 | 0x2120 => c.gpr[13] = END + 0x5100,
        0x202c | 0x2040 | 0x212c | 0x2140 | 0x2154 => c.gpr[13] = END + 0x50fc,
        0x2034 | 0x2134 | 0x216c => c.gpr[13] = END + 0x5104,
        _ => return false,
    }
    m.clear_dirty();
    true
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |c: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| c.step(mem));
    for i in 0..64 {
        let mut c = example(pc, i, m);
        let mut expected = example(pc, i, oracle);
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for r in 0..32 {
            assert_eq!(c.gpr[r], expected.gpr[r], "r{r} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    let mut expected = example(pc, 0, oracle);
    if !fault_input(&mut c, m) {
        return;
    }
    assert!(fault_input(&mut expected, oracle));
    let fault = step(&mut expected, oracle);
    assert!(matches!(fault, Err(Stop::Fault { .. })), "fault {pc:x}");
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == fault);
    check(&c, &expected, m, oracle);
}

#[test]
fn commands_match_steps_and_reject_patches() {
    recorded(0x801a_0e90..0x801a_1940, 26, memory, select, differential);
}
#[test]
fn setup_matches_steps_and_rejects_patches() {
    recorded(0x801a_1ce0..0x801a_1fd0, 22, memory, select, differential);
}
#[test]
fn cursors_match_steps_and_reject_patches() {
    recorded(0x801a_2020..0x801a_2050, 4, memory, select, differential);
    recorded(0x801a_2120..0x801a_2180, 7, memory, select, differential);
}

#[test]
fn cursor_redirection_and_device_stores_decline_before_mutation() {
    let mut m = memory();
    let mut c = example(0x801a_0ec8, 0, &mut m);
    let slot = SDA - CURSOR;
    for ptr in [(slot | 0x4000_0000) - 4, slot + 3, 0xcc00_0000, END - 5] {
        m.write_u32(slot, ptr).unwrap();
        decline(address::<true>, &mut c, &mut m);
    }
    m.write_u32(slot, LIST).unwrap();
    c.gpr[1] = (slot | 0x4000_0000) - 8;
    decline(address::<false>, &mut c, &mut m);
}

#[test]
fn dispatch_boundary_splits_the_third_route_and_preserves_live_input() {
    let mut m = memory();
    let mut c = example(0x801a_1628, 0, &mut m);
    m.write_u32(ROUTE + 8, 0x1234_abcd).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(routes(&mut c, &mut m), Some(0x801a_16a8));
    assert_eq!(m.code_epoch(), epoch + 11);
    assert_eq!(word(&m, SDA - CURSOR), Some(LIST + 10));
    assert_eq!(half(&m, LIST + 10), Some(0x1234));
    assert_eq!(c.gpr[3], LIST + 12);
    c.pc = 0x801a_16a8;
    m.write_u32(ROUTE + 8, 0x5678_dcba).unwrap();
    assert_eq!(finish_routes(&mut c, &mut m), Some(0x801a_1784));
    assert_eq!(half(&m, LIST + 12), Some(0xdcba));
    assert_eq!(word(&m, SDA - CURSOR), Some(LIST + 18));
}

#[test]
fn clear_stops_at_each_branch_and_uses_live_destination() {
    let mut m = memory();
    let mut c = example(0x801a_1e08, 2, &mut m);
    c.gpr[4] = 41;
    let epoch = m.code_epoch();
    assert_eq!(clear::<9, 5, 0>(&mut c, &mut m), Some(0x801a_1e08));
    assert_eq!((c.ctr, c.gpr[5]), (1, LIST + 36));
    assert_eq!(m.code_epoch(), epoch + 9);
    c.gpr[5] = ROUTE;
    assert_eq!(clear::<9, 5, 0>(&mut c, &mut m), Some(0x801a_1e34));
    assert_eq!(word(&m, ROUTE + 32), Some(41));
    assert_eq!(c.ctr, 0);
}

#[test]
fn startup_poll_observes_a_changed_latch() {
    let mut m = memory();
    let mut c = example(0x801a_1da4, 0, &mut m);
    assert_eq!(started(&mut c, &mut m), Some(0x801a_1da8));
    c.pc = 0x801a_1da8;
    m.write_u32(SDA - 0x50e0, 1).unwrap();
    assert_eq!(started(&mut c, &mut m), Some(0x801a_1db4));
}
