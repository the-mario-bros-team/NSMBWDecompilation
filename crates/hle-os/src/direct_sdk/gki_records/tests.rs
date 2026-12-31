//! Check each recorded queue, pool and timer boundary against CPU stepping.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const BANK: u32 = 0x9001_0800;
const BLOCK: u32 = 0x8003_0400;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for a in [
        STACK - 256,
        BANK - 256,
        BLOCK - 256,
        CONTROL - 0x7818,
        BANK + HIGH - 0x7818,
        GKI,
    ] {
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
        7,
        8,
        9,
        10,
        32,
        255,
        0xfff3,
        0xffff,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let n = i % 4;
    let base = BANK + n;
    let block = BLOCK + n;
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
    c.gpr[3] = base;
    c.gpr[4] = block;
    c.gpr[5] = v;
    c.gpr[6] = block + 64;
    c.gpr[7] = v;
    c.gpr[8] = [0, 4, 12, 76][n as usize];
    c.gpr[9] = i;
    c.gpr[10] = v;
    c.gpr[11] = v;
    c.gpr[29] = base;
    c.gpr[30] = base;
    c.gpr[31] = block;
    for offset in (0..96).step_by(4) {
        m.write_u32(sp + offset, seed.wrapping_add(offset)).unwrap();
        m.write_u32(base + offset, seed.rotate_left(offset))
            .unwrap();
        m.write_u32(block + offset, seed.rotate_right(offset))
            .unwrap();
    }
    m.write_u32(base, block + 8).unwrap();
    m.write_u32(base + 4, block + 40).unwrap();
    m.write_u32(base + 8, seed).unwrap();
    m.write_u32(block, v).unwrap();
    m.write_u32(block + 12, v).unwrap();
    m.write_u8(block + 4, v as u8).unwrap();
    m.write_u8(block + 6, v as u8).unwrap();
    m.write_u8(block + 22, v as u8).unwrap();
    m.write_u8(CONTROL - 0x7579, v as u8).unwrap();
    m.write_u16(CONTROL - 0x766c + (v & 255) * 16, seed as u16)
        .unwrap();
    match pc & 0xffff {
        0x6ad4 | 0x7ab4 | 0x7b54 | 0x81e0 => {
            c.gpr[3] = v;
            c.gpr[4] = seed;
            c.gpr[5] = seed.rotate_left(7);
        }
        0x6c00 => {
            for (j, r) in [4, 6, 11, 12, 19, 20, 21, 22, 23, 29, 30, 31]
                .into_iter()
                .enumerate()
            {
                c.gpr[r] = block + j as u32 * (i % 27);
            }
        }
        0x6cb4 => {
            c.gpr[0] = i;
            c.gpr[10] = base;
        }
        0x6d0c => {
            c.gpr[6] = v;
            c.gpr[4] = seed;
        }
        0x6d60 | 0x6d8c => {
            c.gpr[3] = base + HIGH;
            c.gpr[5] = block;
            c.gpr[0] = i;
            c.gpr[6] = v;
        }
        0x6e50 | 0x6e60 => {
            c.gpr[3] = base + HIGH;
            c.gpr[6] = block + HIGH;
            c.gpr[5] = 8;
            c.gpr[4] = i;
            c.gpr[8] = block;
            c.gpr[9] = base;
            c.gpr[0] = i * 4;
        }
        0x73c4 => c.gpr[3] = block,
        0x76e4 => m
            .write_u32(block, if i % 2 == 0 { MARKER } else { seed })
            .unwrap(),
        0x7768 | 0x776c => {
            c.gpr[30] = block + 8;
            if i >= 32 {
                c.gpr[31] = (base + n) | MIRROR;
            }
        }
        0x790c => c.gpr[30] = v,
        0x7948 | 0x7954 => {
            c.gpr[31] = if i < 32 {
                block + 8
            } else {
                (base + 8 + n) | MIRROR
            };
            m.write_u16(base + 8, v as u16).unwrap();
        }
        0x7adc | 0x7ae8 | 0x7b00 | 0x7b1c => {
            c.gpr[31] = v;
            let index = match pc & 0xffff {
                0x7adc => 0,
                0x7ae8 => v,
                _ => v.wrapping_add(1),
            };
            m.write_u32(
                base + HIGH - 0x75e4 + (index & 255) * 4,
                if i < 32 { 0 } else { seed },
            )
            .unwrap();
        }
        0x7bc0 | 0x7d54 => {
            c.gpr[4] = i;
            c.gpr[31] = v;
            m.write_u8(base + HIGH - 0x7582 + i, v as u8).unwrap();
            m.write_u16(base + HIGH - 0x766c + (v & 255) * 16, seed as u16)
                .unwrap();
        }
        0x7bec | 0x7bf4 | 0x7d2c => c.gpr[4] = seed,
        0x7d3c => {
            c.gpr[5] = i;
            m.write_u8(base + HIGH - 0x7583 + i, v as u8).unwrap();
        }
        0x7d78 => c.gpr[29] = v,
        0x7db4 => m.write_u8(base + HIGH - 0x7579, v as u8).unwrap(),
        0x7fe0 => c.gpr[3] = base + HIGH,
        0x81a8 | 0x81b0 => c.gpr[31] = v,
        0x82e8 | 0x82fc | 0x83d4 => {
            m.write_u32(base, v).unwrap();
            m.write_u32(base + 4, v).unwrap();
        }
        0x8308 => {
            c.gpr[5] = if i >= 32 {
                (base + 4) | MIRROR
            } else {
                block + 64
            }
        }
        0x8314 | 0x83a0 | 0x83f0 | 0x8404 if i >= 32 => c.gpr[4] = (base + n) | MIRROR,
        0x8374 => {
            c.gpr[0] = block + 64;
            if i >= 32 {
                c.gpr[4] = base | MIRROR;
            }
        }
        0x83c0 => c.gpr[4] = v,
        0x8414 | 0x8438 | 0x8450 => {
            if i >= 32 {
                m.write_u32(base, block).unwrap();
                m.write_u32(base + 4, block).unwrap();
            }
        }
        0x8430 | 0x846c => c.gpr[5] = if i >= 32 { base | MIRROR } else { block + 64 },
        0x854c => {
            m.write_u8(base + 0x52c8, v as u8).unwrap();
            if i >= 32 {
                c.gpr[31] = (base + 0x52c8 - 4 - (v & 255) * 4) | MIRROR;
            }
        }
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
fn recorded_pools() {
    recorded(0x801f_6ac0..0x801f_6ce0, 10, memory, select, differential)
}
#[test]
fn recorded_tables() {
    recorded(0x801f_6ce0..0x801f_6f90, 14, memory, select, differential)
}
#[test]
fn recorded_queue() {
    recorded(0x801f_6f90..0x801f_7aa0, 26, memory, select, differential)
}
#[test]
fn recorded_create() {
    recorded(0x801f_7aa0..0x801f_7f60, 24, memory, select, differential)
}
#[test]
fn recorded_timers() {
    recorded(0x801f_7f60..0x801f_84f0, 35, memory, select, differential)
}
#[test]
fn recorded_control() {
    recorded(0x801f_84f0..0x801f_8bc0, 7, memory, select, differential)
}

#[test]
fn queue_returns_block_to_caller() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = BANK;
    queue::init(&mut c, &mut m).unwrap();
    c.gpr[29] = BANK;
    c.gpr[30] = BLOCK + 8;
    c.gpr[31] = BLOCK;
    assert_eq!(queue::publish::<true>(&mut c, &mut m), Some(ENABLE));
    assert_eq!(word(&m, BANK), Some(BLOCK + 8));
    assert_eq!(word(&m, BANK + 4), Some(BLOCK + 8));
    assert_eq!(half(&m, BANK + 8), Some(1));
    assert_eq!(byte(&m, BLOCK + 6), Some(2));
    c.gpr[30] = BANK;
    assert_eq!(queue::inspect(&mut c, &mut m), Some(0x801f_7948));
    assert_eq!(queue::take::<true>(&mut c, &mut m), Some(ENABLE));
    assert_eq!(m.ram(BANK, 10).unwrap(), &[0; 10]);
    assert_eq!(byte(&m, BLOCK + 6), Some(1));
}
#[test]
fn timer_tail_updates_total_and_preserves_relative_deadline() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = BANK;
    c.gpr[4] = BLOCK;
    c.gpr[5] = BLOCK + 64;
    m.write_u32(BANK, BLOCK + 64).unwrap();
    m.write_u32(BANK + 4, BLOCK + 64).unwrap();
    m.write_u32(BANK + 8, 50).unwrap();
    m.write_u32(BLOCK + 12, 70).unwrap();
    assert_eq!(timers::append::<true>(&mut c, &mut m), Some(0x801f_83b0));
    assert_eq!(word(&m, BLOCK + 12), Some(20));
    assert_eq!(word(&m, BANK + 8), Some(70));
    assert_eq!(word(&m, BLOCK + 4), Some(BLOCK + 64));
    assert_eq!(timers::reduce(&mut c, &mut m), Some(0x801f_8450));
    assert_eq!(word(&m, BANK + 8), Some(50));
}
#[test]
fn failed_late_access_is_retryable() {
    let mut m = memory();
    let mut c = setup(0x801f_6b80, 3, &mut m);
    c.gpr[6] = END - 64;
    c.gpr[8] = 28;
    c.gpr[9] = 16;
    decline(pools::first, &mut c, &mut m);
    c.gpr[31] = END - 6;
    decline(queue::publish::<true>, &mut c, &mut m);
    c.gpr[31] = END + 2;
    decline(queue::take::<true>, &mut c, &mut m);
    c.gpr[4] = END - 15;
    c.gpr[5] = BLOCK;
    decline(timers::append::<true>, &mut c, &mut m);
    c.gpr[4] = BLOCK;
    m.write_u32(c.gpr[3], END - 4).unwrap();
    decline(timers::prepend, &mut c, &mut m);
    c.gpr[4] = END - 22;
    decline(timers::reset, &mut c, &mut m);
    c.gpr[31] = END - (HIGH - 0x7579);
    decline(tables::order, &mut c, &mut m);
}
#[test]
fn free_block_uses_aligned_size_and_wraps_the_stride() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = 1;
    c.gpr[4] = 0xfff3;
    c.gpr[5] = 2;
    c.gpr[6] = BLOCK;
    pools::configure(&mut c, &mut m).unwrap();
    assert_eq!(half(&m, CONTROL + 16 - 0x766c), Some(0xfff4));
    assert_eq!(half(&m, CONTROL + 2 - 0x759c), Some(0));
    assert_eq!(word(&m, CONTROL + 4 - 0x75c0), Some(BLOCK));
}
