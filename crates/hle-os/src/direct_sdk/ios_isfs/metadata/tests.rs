//! Compare the synchronous file path, from NAND entry to IOS submission,
//! against the local E1 interpreter, including overlapping output pointers.
use super::*;
use crate::direct_sdk::checks::{check, decline, recorded, NoIo};

const STACK: u32 = 0x8004_0000;
const SDA: u32 = 0x8008_0000;
const BLOCK: u32 = 0x8005_0400;
const BUFFER: u32 = 0x9003_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for p in [STACK - 128, BLOCK, BUFFER] {
        m.mark_code(p, 512).unwrap();
    }
    m
}

fn setup(m: &mut Mem, pc: u32, i: u32) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let shift = i & 3;
    let ptr = BLOCK + shift;
    let sp = STACK + shift;
    let value = [0, 1, 2, 63, 64, 65, u32::MAX, seed][(i % 8) as usize];
    c.pc = pc;
    c.gpr = std::array::from_fn(|r| seed.rotate_left(r as u32));
    c.cr = seed.rotate_left(7);
    c.xer = seed;
    c.lr = !seed;
    c.cycles = 59;
    c.gpr[1] = sp;
    c.gpr[3] = value;
    c.gpr[4] = [0, BUFFER, BUFFER + 1, seed][shift as usize];
    c.gpr[5] = ptr;
    c.gpr[13] = SDA;
    c.gpr[27] = value;
    c.gpr[29] = value;
    c.gpr[30] = seed;
    c.gpr[31] = value;
    for off in [0x5d10, 0x5d14, 0x4a9c] {
        m.write_u32(SDA - off, seed).unwrap();
    }
    for j in 0..40 {
        m.write_u32(ptr + j * 4, seed.rotate_right(j)).unwrap();
        m.write_u32(sp + j * 4, seed ^ j).unwrap();
    }
    m.write_u32(sp + 8, if i % 5 == 0 { 0 } else { ptr })
        .unwrap();
    match pc {
        0x801d_8b10 => c.gpr[29] = ptr,
        0x801d_9608 => c.gpr[30] = ptr,
        0x801d_9878 | 0x801d_988c | 0x801d_989c => {
            c.gpr[31] = ptr;
            m.write_u8(ptr + 0x8a, value as u8).unwrap();
        }
        0x8022_5280 | 0x8022_5470 | 0x8022_54b4 => {
            c.gpr[3] = ptr;
            m.write_u32(sp + 8, ptr).unwrap();
        }
        0x8022_6ce4 => {
            c.gpr[30] = ptr;
            for r in 23..=28 {
                c.gpr[r] = BUFFER + (r as u32 - 23) * 4 + shift;
            }
            // Overlap the next result's source through the uncached mirror.
            for (r, offset) in [(23, 4), (24, 73), (25, 70), (26, 71), (27, 72)] {
                if i & (1 << (r - 23)) != 0 {
                    c.gpr[r] = (ptr + offset - shift) | 0x4000_0000;
                }
            }
            if i & 32 != 0 {
                c.gpr[28] = c.gpr[23];
            }
        }
        _ => {}
    }
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..128 {
        let mut c = setup(m, pc, i);
        let mut expected = setup(oracle, pc, i);
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in 0..len {
            expected
                .step(oracle)
                .unwrap_or_else(|err| panic!("{pc:x} case {i}: {err:?}"));
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "pc {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        assert_eq!(c.gpr, expected.gpr, "GPR {pc:x} case {i}");
        assert_eq!(c.cr, expected.cr, "CR {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

fn file_request(pc: u32, words: &[u32]) -> Option<Native> {
    match pc {
        0x801d_84e0..=0x801d_85cc
        | 0x801d_8ae0..=0x801d_8b2c
        | 0x801d_9548
        | 0x801d_9564
        | 0x801d_958c
        | 0x801d_95b0..=0x801d_9620
        | 0x801d_9850..=0x801d_98a8
        | 0x8022_5220..=0x8022_5304
        | 0x8022_5410..=0x8022_54d4
        | 0x8022_56fc
        | 0x8022_5710
        | 0x8022_571c
        | 0x8022_6bf0..=0x8022_6d38
        | 0x8022_7040..=0x8022_7134
        | 0x8022_7970..=0x8022_7980 => crate::direct_sdk::select(pc, words),
        _ => None,
    }
}

#[test]
fn recorded_file_requests() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let has = |prefix| profile.lines().any(|row| row.starts_with(prefix));
    if !has("801d84e0\t") {
        return;
    }
    recorded(
        0x801d_84e0..0x8022_7984,
        if has("801d8510\t") { 114 } else { 90 },
        memory,
        file_request,
        differential,
    );
}

#[test]
fn attributes_observe_mirrored_outputs_and_widen_bytes() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8022_6ce4;
    c.gpr[23..=30].copy_from_slice(&[
        (BLOCK + 70) | 0x4000_0000,
        BUFFER,
        BUFFER + 4,
        BUFFER + 8,
        BUFFER + 12,
        BUFFER + 16,
        BLOCK,
        BLOCK,
    ]);
    m.write_u32(BLOCK, 0xfedc_ba98).unwrap();
    m.write_u16(BLOCK + 4, 0x8182).unwrap();
    m.write_u32(BUFFER, u32::MAX).unwrap();
    assert_eq!(publish(&mut c, &mut m), Some(0x8022_6d1c));
    assert_eq!(word(&m, BUFFER), Some(0x8182_ffff));
    for (i, expected) in [0x98, 0xfe, 0xdc, 0xba].into_iter().enumerate() {
        assert_eq!(word(&m, BUFFER + 4 * (i as u32 + 1)), Some(expected));
    }
}

#[test]
fn inaccessible_last_output_leaves_entire_reply_untouched() {
    let mut m = memory();
    let mut c = setup(&mut m, 0x8022_6ce4, 31);
    c.gpr[28] = 0x817f_fffd;
    decline(publish, &mut c, &mut m);
}
