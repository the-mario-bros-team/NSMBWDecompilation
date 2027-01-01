//! Verify the remaining E1 controller, AX and EGG message blocks against
//! the interpreter. Faults must not consume a sample or publish half a list.
use super::*;
use crate::direct_sdk::checks::{check, decline, recorded, NoIo};

const STACK: u32 = 0x8003_0100;
const BUF: u32 = 0x9004_0100;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(STACK - 64, 128).unwrap();
    m.mark_code(BUF, 0x1000).unwrap();
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let offset = i & 3;
    let v = [
        0,
        1,
        2,
        19,
        20,
        74,
        75,
        79,
        80,
        81,
        85,
        86,
        100,
        101,
        u32::MAX,
        seed,
    ][(i % 16) as usize];
    let p = BUF + offset;
    let sp = STACK + offset;
    c.pc = pc;
    c.gpr = std::array::from_fn(|r| seed.rotate_left(r as u32));
    c.cr = seed.rotate_right(7);
    c.xer = seed;
    c.lr = !seed;
    c.cycles = 21;
    c.gpr[1] = sp;
    c.gpr[0] = v;
    c.gpr[3] = v;
    c.gpr[5] = v;
    c.gpr[7] = p;
    m.write_u8(p + 2253, (i & 1) as u8).unwrap();
    m.write_u8(p + 2254, v as u8).unwrap();
    m.write_u8(p + 2435, seed as u8).unwrap();
    m.write_u16(p + 2436, v as u16).unwrap();
    if pc < 0x801d_0000 {
        c.gpr[3] = p;
        c.gpr[4] = p + 128;
        c.gpr[5] = if i & 4 == 0 {
            p + 256
        } else {
            (p + 128 + offset) | MIRROR
        };
        c.gpr[6] = (i % 32) * 4;
        let slot = c.gpr[5] + c.gpr[6];
        let next = if i & 8 == 0 {
            p + 48
        } else {
            (slot - 4 + offset) | MIRROR
        };
        m.write_u32(slot, seed).unwrap();
        m.write_u32(p, next).unwrap();
    } else if pc >= 0x802d_0000 {
        c.gpr[31] = p;
        c.gpr[3] = if i & 8 == 0 {
            p + 32
        } else {
            (p + 8 + offset) | MIRROR
        };
        m.write_u32(sp + 12, seed).unwrap();
        m.write_u32(sp + 20, !seed).unwrap();
        m.write_u32(p + 8, seed).unwrap();
        m.write_u32(c.gpr[3], v).unwrap();
    }
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..256 {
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
        0x801a_0298 | 0x801a_02b0 | 0x801d_df1c..=0x801d_e000 | 0x802d_7860 | 0x802d_7878 => {
            crate::direct_sdk::select(pc, words)
        }
        _ => None,
    }
}

#[test]
fn recorded_radio_and_lists() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let has = |prefix| profile.lines().any(|row| row.starts_with(prefix));
    if !has("801ddf1c\t") {
        return;
    }
    recorded(
        0x801a_0298..0x802d_787c,
        if has("801ddf6c\t") { 17 } else { 7 },
        memory,
        request,
        differential,
    );
}

#[test]
fn average_keeps_the_intermediate_sixteen_bit_wrap() {
    for sensitivity in 0..=u8::MAX {
        for copies in [0, 1, 2, 3, 12, 1310, 1311, 65535] {
            let sample = RadioSample {
                sensitivity,
                copies,
            };
            let total = (u32::from(sensitivity) * 9 + u32::from(copies) * 50) & 0xffff;
            assert_eq!(sample.average(), total / 10);
        }
    }
}

#[test]
fn inaccessible_record_can_be_retried() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[7] = 0x8180_0000 - 2437;
    decline(publish::<false>, &mut c, &mut m);
    decline(sensitivity, &mut c, &mut m);
    c.gpr[7] = 0x8180_0000 - 2254;
    decline(quality::<true>, &mut c, &mut m);
}
