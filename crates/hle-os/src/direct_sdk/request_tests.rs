//! Compare request and stream state at each individual call or branch.
use super::checks::{check, recorded, NoIo};
use super::*;

const SP: u32 = 0x8002_0400;
const TOP: u32 = 0x8003_0100;
const STATE: u32 = 0x9001_0400;
const INPUT: u32 = 0x8005_0000;
const MIRROR: u32 = 0x4000_0000;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [SP, TOP, STATE, INPUT] {
        m.mark_code(addr - 512, 1024).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let sp = SP + i % 32;
    let state = STATE + n;
    let value = [
        0,
        1,
        2,
        3,
        4,
        6,
        7,
        8,
        16,
        32,
        33,
        127,
        255,
        u32::MAX,
        0x8000_0000,
        seed,
    ][i as usize % 16];
    c.pc = pc;
    c.lr = seed | 3;
    c.xer = seed;
    c.cr = !seed;
    c.ctr = i;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[1] = sp;
    c.gpr[13] = state + 0x6020;
    c.gpr[3] = state;
    c.gpr[4] = INPUT + n;
    c.gpr[5] = value;
    c.gpr[0] = value;
    c.gpr[9] = INPUT + n;
    c.gpr[10] = value;
    c.gpr[11] = value;
    c.gpr[31] = state + 64;
    for base in [sp - 32, TOP - 4, state, INPUT + n] {
        for off in (0..128).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off % 32) ^ off)
                .unwrap();
        }
    }
    m.write_u32(sp, TOP).unwrap();
    m.write_u32(state, value).unwrap();
    m.write_u32(state + 4, seed).unwrap();
    m.write_u32(state + 8, value).unwrap();
    m.write_u8(state + 19, value as u8).unwrap();
    m.write_u8(INPUT + n, value as u8).unwrap();
    match pc & 0xffff {
        0x6230 | 0x6290 if i >= 32 => c.gpr[13] = ((sp + 4) | MIRROR) + 0x6020,
        0x62bc if i >= 32 => c.gpr[13] = (sp + 20 + 0x6020) | MIRROR,
        0x6510 | 0x6810 if i >= 32 => {
            c.gpr[13] = (sp + if pc & 0xffff == 0x6510 { 248 } else { 256 } + 0x6020) | MIRROR
        }
        0x6750 | 0x6830 if i >= 32 => {
            if i & 1 == 0 {
                c.gpr[31] = sp | MIRROR;
                m.write_u32(sp + 32, TOP + 32).unwrap();
                m.write_u32(sp + 64, TOP + 32).unwrap();
            } else {
                c.gpr[31] = (TOP - 4) | MIRROR;
            }
        }
        0x64c8 | 0x64dc | 0x64e4 | 0x64f4 | 0x6710 | 0x6748 | 0x62b0 => {
            c.gpr[3] = value;
            c.gpr[4] = value;
        }
        0x6b60 if i >= 32 => c.gpr[3] = (sp - 23) | MIRROR,
        0x6c08 if i >= 32 => c.gpr[9] = (state + 4 + n) | MIRROR,
        0x8150 => m
            .write_u32(state, if i & 1 == 0 { seed } else { 0x1100_0000 })
            .unwrap(),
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
        check(&c, &expected, m, oracle);
    }
}
#[test]
fn handles() {
    recorded(
        0x801d_6230..0x801d_64a0,
        7,
        memory,
        esp::select,
        differential,
    )
}
#[test]
fn ticket() {
    recorded(
        0x801d_64a0..0x801d_6640,
        8,
        memory,
        esp::select,
        differential,
    )
}
#[test]
fn directory() {
    recorded(
        0x801d_6640..0x801d_66e0,
        5,
        memory,
        esp::select,
        differential,
    )
}
#[test]
fn title() {
    recorded(
        0x801d_66e0..0x801d_6780,
        5,
        memory,
        esp::select,
        differential,
    )
}
#[test]
fn consumption() {
    recorded(
        0x801d_6780..0x801d_6880,
        6,
        memory,
        esp::select,
        differential,
    )
}
#[test]
fn init() {
    recorded(
        0x801d_6880..0x801d_6b60,
        1,
        memory,
        cx::select,
        differential,
    )
}
#[test]
fn header() {
    recorded(
        0x801d_6b60..0x801d_6cc8,
        16,
        memory,
        cx::select,
        differential,
    )
}
#[test]
fn finish() {
    recorded(
        0x801d_6ef4..0x801d_8150,
        4,
        memory,
        cx::select,
        differential,
    )
}
#[test]
fn size() {
    recorded(
        0x801d_8150..0x801d_8200,
        2,
        memory,
        cx::select,
        differential,
    )
}
