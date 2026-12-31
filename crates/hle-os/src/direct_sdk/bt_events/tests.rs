//! Recorded dispatch parity and synthetic event and timer regressions.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const EVENT: u32 = 0x9001_0400;
const STATE: u32 = 0x803d_16d8;
const SDA: u32 = 0x8005_0000;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for a in [STACK - 128, EVENT, STATE - 256, SDA - 0x6000] {
        m.mark_code(a, 8192).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        10,
        16,
        25,
        26,
        32,
        0x1100,
        0x8000,
        0xffff,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let n = i % 4;
    let event = EVENT + n;
    let sp = STACK + n;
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
    c.gpr[4] = v;
    c.gpr[5] = v;
    c.gpr[13] = SDA;
    c.gpr[28] = event;
    c.gpr[29] = event;
    c.gpr[30] = event;
    c.gpr[31] = event;
    for off in (0..=60).step_by(4) {
        m.write_u32(sp + off, seed.wrapping_add(off)).unwrap();
    }
    for off in [0, 4, 8, 12, 64] {
        m.write_u32(event + off, v).unwrap();
    }
    for off in [0x80, 0x84, 0x88] {
        m.write_u32(STATE + off, v).unwrap();
    }
    for off in [0x7c, 0x7d, 0x7e] {
        m.write_u8(STATE + off, v as u8).unwrap();
    }
    for off in [0x5db8, 0x5d64, 0x4aec] {
        m.write_u32(SDA - off, v).unwrap();
    }
    m.write_u32(SDA - 0x4af0, if i < 32 { v } else { seed })
        .unwrap();
    m.write_u32(SDA - 0x5d80, event).unwrap();
    m.write_u8(SDA - 0x4ae8, v as u8).unwrap();
    m.write_u32(0x8000_00f8, seed).unwrap();
    m.write_u16(event + 20, v as u16).unwrap();
    m.write_u16(event + 0x6d50, v as u16).unwrap();
    match pc & 0xffff {
        0x9ecc | 0xa12c | 0xa2d0 => c.gpr[3] = v,
        0xa030 | 0xa138 | 0xa14c | 0xa2b4 | 0xa2d8 | 0xa2e0 | 0xa2ec | 0xa7f4 | 0xa9e8 => {
            c.gpr[31] = v
        }
        0xa040 | 0xa76c => m
            .write_u16(event, if i < 32 { v as u16 } else { seed as u16 })
            .unwrap(),
        0xa054 | 0xa05c | 0xa064 => c.gpr[28] = [0x1900, 0x1200, 0x1000, seed][n as usize],
        0xa2f4 => c.gpr[30] = v,
        0xa70c if i >= 32 => {
            c.gpr[31] = (SDA - 0x5d80 + 3 - 0x7d) | MIRROR;
            c.gpr[3] = v;
        }
        0xa7ac => m.write_u32(event + (v & 255) * 4, seed).unwrap(),
        0xa938 if i >= 32 => c.gpr[29] = (sp + 8 + n) | MIRROR,
        0xa95c | 0xaaf0 | 0xadb8 if i >= 32 => c.gpr[3] = (sp - 16 + n) | MIRROR,
        0xab18 if i >= 32 => c.gpr[31] = (sp + 11 + n) | MIRROR,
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
fn recorded_startup() {
    recorded(0x801f_9e10..0x801f_9fa0, 11, memory, select, differential)
}
#[test]
fn recorded_task() {
    recorded(0x801f_9fa0..0x801f_a3a4, 43, memory, select, differential)
}
#[test]
fn recorded_routes() {
    recorded(0x801f_a3a4..0x801f_a910, 26, memory, select, differential)
}
#[test]
fn recorded_timers() {
    recorded(0x801f_a910..0x801f_ab34, 10, memory, select, differential)
}
#[test]
fn recorded_manager() {
    recorded(0x801f_ab34..0x801f_ae00, 20, memory, select, differential)
}
#[test]
fn deadline_wrap_and_exact_boundary() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x801f_a004;
    c.gpr[13] = SDA;
    m.write_u32(SDA - 0x4aec, u32::MAX - 400).unwrap();
    m.write_u32(SDA - 0x4af0, 99).unwrap();
    assert_eq!(task::deadline(&mut c, &mut m), Some(0x801f_a024));
    assert_eq!(c.gpr[0], 99);
    m.write_u32(SDA - 0x4af0, 100).unwrap();
    assert_eq!(task::deadline(&mut c, &mut m), Some(0x801f_a01c));
    assert_eq!(task::timeout(&mut c, &mut m), Some(0x801f_a2f4));
    assert_eq!(word(&m, SDA - 0x4aec), Some(100));
    assert_eq!(c.gpr[31], 0x35);
}
#[test]
fn event_header_selects_high_byte_and_preserves_other_flags() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = EVENT;
    c.xer = u32::MAX;
    m.write_u16(EVENT, 0x19ff).unwrap();
    assert_eq!(system::event(&mut c, &mut m), Some(0x801f_a7a0));
    assert_eq!(c.gpr[5], 25);
    assert_eq!(c.gpr[4], 0x19ff);
    assert_eq!(c.xer, !guest_cpu::XER_CA);
    c.pc = 0x801f_a7a0;
    assert_eq!(system::valid(&mut c, &mut m), Some(0x801f_a7ac));
    c.gpr[5] = 26;
    assert_eq!(system::valid(&mut c, &mut m), Some(0x801f_a7d4));
}
#[test]
fn task_byte_changes_config_before_level_load() {
    let mut m = memory();
    let mut c = setup(0x801f_a70c, 0, &mut m);
    c.gpr[31] = (SDA - 0x5d80 + 3 - 0x7d) | MIRROR;
    c.gpr[3] = 32;
    m.write_u8(EVENT + 36, 0xab).unwrap();
    assert!(system::configure(&mut c, &mut m).is_some());
    assert_eq!(c.gpr[3], EVENT + 32);
    assert_eq!(byte(&m, SDA - 0x4ae8), Some(0xab));
}
#[test]
fn late_faults_do_not_change_cpu_or_memory() {
    let mut m = memory();
    let mut c = setup(0x801f_a70c, 0, &mut m);
    c.gpr[31] = (SDA - 0x5d80 - 0x7d) | MIRROR;
    c.gpr[3] = 0xcc;
    decline(system::configure, &mut c, &mut m);
    c.gpr[13] = END + 0x4aec;
    decline(task::start, &mut c, &mut m);
    c.gpr[13] = END + 0x4afc;
    decline(task::transport, &mut c, &mut m);
    c.gpr[28] = END - 21;
    decline(task::add, &mut c, &mut m);
    c.gpr[29] = END - 16;
    decline(system::save, &mut c, &mut m);
    c.gpr[3] = END - 15;
    decline(system::advance, &mut c, &mut m);
    c.gpr[3] = END - 8;
    decline(manager::visible, &mut c, &mut m);
    c.gpr[1] = END - 23;
    c.gpr[31] = EVENT;
    decline(system::released, &mut c, &mut m);
}
