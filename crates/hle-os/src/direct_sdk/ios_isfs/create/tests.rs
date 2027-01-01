//! Check the shared NAND to ISFS boundary against guest execution.
use super::*;
use crate::direct_sdk::checks::{check, decline, recorded, NoIo};

const SDA: u32 = 0x8002_0000;
const FD: u32 = SDA - 0x5d10;
const BLOCK: u32 = 0x8005_2000;
const STACK: u32 = 0x8004_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [BLOCK, FD - 128, STACK - 64] {
        m.mark_code(addr, 256).unwrap();
    }
    m
}

fn setup(m: &mut Mem, pc: u32, i: u32) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let shift = i & 3;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = !seed;
    c.cr = seed.rotate_left(11);
    c.xer = seed;
    c.gpr = std::array::from_fn(|r| seed.rotate_right(r as u32));
    c.gpr[1] = STACK + shift;
    c.gpr[13] = SDA;
    if pc < 0x8022_0000 {
        c.gpr[3] = (seed & !255) | i;
        c.gpr[4] = BLOCK;
        c.gpr[5] = (BLOCK + shift) | 0x4000_0000;
        c.gpr[6] = BLOCK + (i & 7);
        for j in 0..3 {
            m.write_u32(BLOCK + 4 * j, seed.rotate_left(j)).unwrap();
        }
    } else {
        c.gpr[3] = [0, 1, 63, 64, 65, u32::MAX, BLOCK, seed][(i & 7) as usize];
        c.gpr[30] = match i % 3 {
            0 => 0,
            1 => BLOCK + shift,
            _ => (FD - 70 - shift) | 0x4000_0000,
        };
        m.write_u32(FD, seed).unwrap();
        m.write_u32(SDA - 0x4a9c, !seed).unwrap();
        m.write_u32(c.gpr[1] + 52, seed).unwrap();
    }
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..256 {
        let mut c = setup(m, pc, i);
        let mut expected = setup(oracle, pc, i);
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in 0..len {
            expected.step(oracle).unwrap();
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "pc {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        assert_eq!(c.gpr, expected.gpr, "pc {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_creation() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let has = |prefix| profile.lines().any(|row| row.starts_with(prefix));
    for (start, extra, range, observed, full) in [
        ("801d9130\t", "801d9154\t", 0x801d_9130..0x801d_91bc, 6, 12),
        ("80226740\t", "80226794\t", 0x8022_6740..0x8022_6834, 13, 16),
        ("802273a0\t", "802273f4\t", 0x8022_73a0..0x8022_7494, 13, 16),
    ] {
        if has(start) {
            recorded(
                range,
                if has(extra) { full } else { observed },
                memory,
                crate::direct_sdk::select,
                differential,
            );
        }
    }
}

#[test]
fn create_packs_only_the_permission_and_attribute_bytes() {
    for (run, ioctl) in [(submit::<false> as Native, 3), (submit::<true>, 9)] {
        let mut m = memory();
        let mut c = Cpu::new();
        c.gpr[13] = SDA;
        c.gpr[26..=30].copy_from_slice(&[0xffab, 0x1001, 0x2002, 0x3003, BLOCK]);
        m.write_u32(FD, 57).unwrap();
        for i in 0..76 {
            m.write_u8(BLOCK + i, 0xcc).unwrap();
        }
        assert_eq!(run(&mut c, &mut m), Some(0x8022_5640));
        assert_eq!(&c.gpr[3..=8], &[57, ioctl, BLOCK, 76, 0, 0]);
        let mut want = [0xcc; 76];
        want[70..74].copy_from_slice(&[1, 2, 3, 0xab]);
        assert_eq!(m.ram(BLOCK, 76).unwrap(), want);
    }
}

#[test]
fn descriptor_failure_discards_all_staged_fields() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[13] = 0xcc00_5d10;
    c.gpr[30] = BLOCK;
    decline(submit::<false>, &mut c, &mut m);
    c.gpr[13] = SDA;
    c.gpr[30] = 0x8180_0000 - 73;
    decline(submit::<true>, &mut c, &mut m);
}
