//! Compare safe-file, move, banner and string continuations with E1 steps.
//! Exercise both RAM banks, including overlapping and unaligned views.
use super::*;
use crate::direct_sdk::checks::{check, decline, recorded, NoIo};

const STACK: u32 = 0x8004_0000;
const FILE: u32 = 0x9003_0100;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for p in [STACK - 256, FILE - 32, SDA - 0x4c48] {
        m.mark_code(p, 512).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let shift = i % 4;
    let sp = STACK + shift;
    let ptr = FILE + shift;
    let v = [
        0,
        1,
        2,
        3,
        47,
        255,
        u32::MAX,
        seed,
        -105i32 as u32,
        0x8000_0000,
    ][(i % 10) as usize];
    c.pc = pc;
    c.gpr = std::array::from_fn(|r| seed.rotate_left(r as u32));
    c.cr = seed.rotate_left(7);
    c.xer = seed;
    c.lr = !seed;
    c.ctr = v;
    c.cycles = 37;
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[5] = v;
    c.gpr[13] = SDA;
    c.gpr[27] = v;
    c.gpr[28] = ptr;
    c.gpr[29] = ptr | MIRROR;
    c.gpr[30] = v;
    c.gpr[31] = v;
    m.write_u32(SDA - STATUS, v).unwrap();
    m.write_u32(SDA - 0x4c48, v).unwrap();
    for j in 0..48 {
        m.write_u32(ptr + j * 4, seed.rotate_right(j)).unwrap();
        m.write_u32(sp + j * 4, seed ^ j).unwrap();
    }
    m.write_u32(ptr, v).unwrap();
    match pc {
        0x801d_a328 => {
            c.gpr[3] = ptr;
            m.write_u8(ptr, v as u8).unwrap();
        }
        0x801d_aaf0 if i & 4 != 0 => {
            c.gpr[13] = ((sp - 16 + i % 24) | MIRROR) + STATUS;
        }
        0x802e_19d4..=0x802e_44c4 => {
            let dst = if i & 1 == 0 {
                sp
            } else {
                (ptr + i % 3) | MIRROR
            };
            c.gpr[3] = dst;
            c.gpr[4] = ptr;
            if matches!(pc, 0x802e_1a44 | 0x802e_1a50 | 0x802e_1a54 | 0x802e_44b4) {
                c.gpr[5] = dst;
            }
            c.gpr[6] = dst;
            c.gpr[7] = dst;
            m.write_u16(ptr, v as u16).unwrap();
            m.write_u16(ptr + 2, v as u16).unwrap();
        }
        _ => {}
    }
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..128 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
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

fn request(pc: u32, words: &[u32]) -> Option<Native> {
    match pc {
        0x801d_8e20..=0x801d_901c
        | 0x801d_9a48..=0x801d_9ce0
        | 0x801d_9e0c..=0x801d_9ec4
        | 0x801d_a2d0..=0x801d_a350
        | 0x801d_aaf0..=0x801d_ab34
        | 0x801d_afa0..=0x801d_b05c
        | 0x802e_19d4
        | 0x802e_1a3c..=0x802e_1a54
        | 0x802e_4454..=0x802e_44c4 => crate::direct_sdk::select(pc, words),
        _ => None,
    }
}

#[test]
fn recorded_safe_writes() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let has = |prefix| profile.lines().any(|row| row.starts_with(prefix));
    if !has("801d9a48\t") {
        return;
    }
    recorded(
        0x801d_8e20..0x802e_44c8,
        if has("801d8f70\t") { 119 } else { 94 },
        memory,
        request,
        differential,
    );
}

#[test]
fn failed_second_close_does_not_rename_or_publish() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[29] = FILE;
    m.write_u32(FILE + 4, 19).unwrap();
    m.write_u8(FILE + 138, 5).unwrap();
    c.pc = 0x801d_9e34;
    assert_eq!(close_original(&mut c, &mut m), Some(0x8022_7a40));
    assert_eq!(c.gpr[3], 19);
    c.pc = c.lr;
    c.gpr[3] = -102i32 as u32;
    assert_eq!(
        result::<true, 0x801d_9e54>(&mut c, &mut m),
        Some(0x801d_9e4c)
    );
    assert_eq!(m.ram(FILE + 137, 2).unwrap(), &[6, 5]);
}

#[test]
fn rename_uses_temporary_then_original_and_preserves_paths() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[29] = FILE;
    for i in 0..128 {
        m.write_u8(FILE + 8 + i, i as u8).unwrap();
    }
    c.pc = 0x801d_9e54;
    assert_eq!(rename(&mut c, &mut m), Some(0x8022_7040));
    assert_eq!(&c.gpr[3..5], &[FILE + 72, FILE + 8]);
    assert_eq!(byte(&m, FILE + 137), Some(7));
    c.pc = 0x801d_9e78;
    assert_eq!(renamed(&mut c, &mut m), Some(0x801d_9e88));
    assert_eq!(removed(&mut c, &mut m), Some(0x801d_9ebc));
    assert_eq!(m.ram(FILE + 137, 2).unwrap(), &[9, 4]);
    for i in 0..128 {
        assert_eq!(byte(&m, FILE + 8 + i), Some(i));
    }
}

#[test]
fn partial_records_are_retryable() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[29] = 0x8180_0000 - 138;
    decline(removed, &mut c, &mut m);
    c.gpr[28] = 0x817f_fffc;
    decline(paths::header, &mut c, &mut m);
    c.gpr[1] = 0x8180_0000 - 44;
    decline(temporary_directory, &mut c, &mut m);
}
