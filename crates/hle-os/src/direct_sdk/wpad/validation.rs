//! Differential checks for E1 report comparisons, calibration and sample calls.
use super::super::checks::{check, decline, recorded, NoIo};
use super::{Cpu, Mem, Native, TABLE};
use guest_cpu::Stop;

const CTRL: u32 = 0x8001_f800;
const FIRST: u32 = 0x9001_2021;
const SECOND: u32 = 0xd001_20a0;
const STACK: u32 = 0x8003_0080;
const PERIOD: u32 = 0x8004_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(CTRL + 0x8b8, 96).unwrap();
    m.mark_code(STACK - 48, 112).unwrap();
    m
}

fn registers(pc: u32, i: u32) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let mut c = Cpu::new();
    c.pc = pc;
    c.cycles = 127;
    c.calls = 3;
    c.xer = seed;
    c.cr = !seed;
    c.ctr = seed.rotate_left(17);
    c.lr = seed.rotate_left(11);
    c.gpr = std::array::from_fn(|j| seed.wrapping_add(j as u32 * 979));
    c.gpr[1] = STACK;
    c.gpr[3] = CTRL;
    c.gpr[4] = FIRST;
    c.gpr[5] = SECOND;
    c.gpr[13] = PERIOD + 0x5e80;
    if i % 8 == 0 {
        c.gpr[6..13].fill(0);
        c.gpr[0] = 0;
        c.gpr[28..].fill(0);
    }
    if i % 8 == 1 {
        c.gpr[0] = (-7i32) as u32;
    }
    if i % 8 == 2 {
        c.gpr[10] = 12;
        c.gpr[11] = 13;
        c.gpr[28] = 2;
    }
    match pc & 0xffff {
        0xe010 if i % 5 == 0 => c.gpr[3] = (STACK - 4 - 0x8b8) | 0x4000_0000,
        0xe128 if i % 4 == 2 => c.gpr[13] = (CTRL + 0x8fe + 0x5e80) | 0x4000_0000,
        0xe30c if i % 4 == 3 => c.gpr[13] = (CTRL + 0x900 + 0x5e7e) | 0x4000_0000,
        0xe910 | 0xe9e4 => c.gpr[3] = i % 4,
        0xe954 => c.gpr[3] = i % 16,
        0xe988 => {
            c.gpr[7] = CTRL;
            c.gpr[8] = i % 2;
        }
        0xea84 => {
            c.gpr[3] = seed;
            c.gpr[4] = !seed;
        }
        0xeaa8 => c.gpr[4] = [0, 60, 61, 15300, 15301, u32::MAX][i as usize % 6],
        _ => {}
    }
    if pc >= 0x801d_e9d0 {
        c.gpr[29] = CTRL;
    }
    c
}

fn seed(m: &mut Mem, i: u32) {
    let n = i as usize;
    let state = i.wrapping_mul(0x4567_0123);
    for j in 0..4 {
        m.write_u32(TABLE + j * 4, CTRL).unwrap();
    }
    let status = [0, 0xf9, 0xff, 0x80, 1, 127];
    for off in (0..36).step_by(2) {
        let v = [0, 1, 2, 3, 12, 13, 0x7fff, 0x8000, 0xffff, state as u16][(n + off as usize) % 10];
        m.write_u16(FIRST + off, v).unwrap();
        m.write_u16(SECOND + off, if i % 3 == 0 { v } else { !v })
            .unwrap();
    }
    m.write_u8(FIRST + 41, status[n % 6]).unwrap();
    m.write_u8(SECOND + 41, status[(n / 3) % 6]).unwrap();
    m.write_u8(CTRL + 0x69, status[n % 6]).unwrap();
    m.write_u8(CTRL + 0x8c8, [0, 1, 255][n % 3]).unwrap();
    m.write_u32(CTRL + 0x8b8, i % 17).unwrap();
    m.write_u32(CTRL + 0x8f0, if i % 3 == 0 { 0 } else { state })
        .unwrap();
    m.write_u32(CTRL + 0x8f4, !state).unwrap();
    for off in [0, 2] {
        m.write_u16(CTRL + 0x8f8 + off, (i % 3) as u16).unwrap();
        m.write_u16(
            CTRL + 0x8fe + off,
            [0, 1, 5, 6, 0xffff, state as u16][n % 6],
        )
        .unwrap();
        m.write_u16(PERIOD + off, [0, 1, 7, 0xffff][(n + off as usize) % 4])
            .unwrap();
    }
    m.write_u16(CTRL + 0x912, [0, 599, 600, 601, 65535][n % 5])
        .unwrap();
    m.write_u32(0x8000_00f8, state).unwrap();
    m.write_u8(PERIOD + 0x5e80 - 0x4c0c, (i % 8) as u8).unwrap();
    m.write_u8(PERIOD + 0x5e80 - 0x4bc2, [0, 1, 255][n % 3])
        .unwrap();
    for off in (0..56).step_by(4) {
        m.write_u32(STACK + off, state ^ off).unwrap();
    }
    m.clear_dirty();
}

fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
    let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
    for i in 0..64 {
        let mut c = registers(pc, i);
        seed(mem, i);
        seed(oracle, i);
        let mut expected = c.clone();
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, mem), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for reg in 0..32 {
            assert_eq!(c.gpr[reg], expected.gpr[reg], "r{reg} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        check(&c, &expected, mem, oracle);
    }

    let mut c = registers(pc, 1);
    seed(mem, 1);
    seed(oracle, 1);
    match pc & 0xffff {
        0xe010 | 0xe378 => c.gpr[3] = END - 0x8b8,
        0xe034 | 0xe354 | 0xe360 => c.gpr[4] = END - 41,
        0xe048 | 0xe36c => c.gpr[5] = END - 41,
        0xe05c => c.gpr[5] = END - 4,
        0xe088 | 0xe0b0 | 0xe16c | 0xe18c | 0xe1b4 | 0xe1dc | 0xe204 | 0xe22c | 0xe254 | 0xe27c => {
            c.gpr[5] = END
        }
        0xe128 | 0xe30c => c.gpr[13] = END + 0x5e80,
        0xe158 | 0xe340 => c.gpr[3] = END - 0x8f8,
        0xe8ec => c.gpr[1] = END - 28,
        0xe910 | 0xe9d0 => c.gpr[1] = END - 4,
        0xe988 => c.gpr[7] = END - 0x912,
        0xe9b8 => c.gpr[1] = END - 20,
        0xe9e4 | 0xea74 | 0xeaa8 => c.gpr[13] = END + 0x4c0c,
        0xea0c | 0xeb1c => c.gpr[29] = END,
        0xea58 | 0xea84 => c.gpr[29] = END - 0x8f4,
        0xeb54 => c.gpr[1] = END - 52,
        _ => return,
    }
    let mut expected = c.clone();
    let fault = step(&mut expected, oracle);
    assert!(matches!(fault, Err(Stop::Fault { .. })), "fault {pc:x}");
    decline(run, &mut c, mem);
    assert!(step(&mut c, mem) == fault);
    check(&c, &expected, mem, oracle);
}

#[test]
fn report_paths_match_steps_and_reject_patches() {
    recorded(
        0x801d_e010..0x801d_e910,
        27,
        memory,
        super::select,
        differential,
    );
}
#[test]
fn calibration_and_sample_paths_match_steps_and_reject_patches() {
    recorded(
        0x801d_e910..0x801d_eb70,
        21,
        memory,
        super::select,
        differential,
    );
}
