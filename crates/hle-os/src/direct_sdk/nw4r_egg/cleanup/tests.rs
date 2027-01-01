//! Differential checks for the E1 sound thread, track, channel and voice
//! continuations. Include aliases across the stack and object fields.
use super::*;
use crate::direct_sdk::checks::{check, decline, recorded, NoIo};
use guest_cpu::{MSR_FP, MSR_FP_FORCE};

const STACK: u32 = 0x8004_0200;
const OBJ: u32 = 0x9003_0100;
const TABLE: u32 = 0x8005_0400;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 256, OBJ, TABLE] {
        m.mark_code(addr, 1024).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let shift = i & 3;
    let sp = STACK + shift;
    let p = OBJ + shift;
    let v = [0, 1, 2, 4, 14, 15, 16, 255, u32::MAX, 0x8000_0000, 0, seed][(i % 12) as usize];
    let bits = [
        0,
        0x8000_0000,
        0x3f80_0000,
        0xff80_0000,
        0x7f80_0001,
        1,
        0x7fc0_1234,
        seed,
    ][(i % 8) as usize];
    c.pc = pc;
    c.lr = seed | 3;
    c.xer = seed;
    c.cr = seed.rotate_right(7);
    c.ctr = v;
    c.calls = 2;
    c.cycles = 13;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.fpscr = !seed;
    c.fpr = std::array::from_fn(|j| [single(bits), single(seed.rotate_left(j as u32))]);
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[1] = sp;
    c.gpr[2] = 0x8006_0000;
    c.gpr[3] = p;
    c.gpr[4] = v;
    c.gpr[13] = 0x8008_0000;
    c.gpr[24] = p;
    c.gpr[26] = v;
    c.gpr[28..32].fill(p);
    m.write_u32(c.gpr[2] - 18404, bits).unwrap();
    m.write_u8(c.gpr[13] - 18808, v as u8).unwrap();
    for j in 0..32 {
        m.write_u32(sp + j * 4, seed.rotate_left(j)).unwrap();
    }
    for off in [0, 4, 192, 200, 208, 212, 256] {
        m.write_u32(p + off, v).unwrap();
    }
    for off in [54, 55, 57, 204, 205] {
        m.write_u8(p + off, v as u8).unwrap();
    }
    for off in [22, 24, 162] {
        m.write_u16(p + off, seed as u16).unwrap();
    }
    match pc {
        0x8026_822c if i & 8 != 0 => c.gpr[13] = (p | MIRROR) + 55 + 18808,
        0x8026_86a0 if i & 8 != 0 => c.gpr[3] = (sp - 16 + i % 21) | MIRROR,
        0x8026_86e4 if i & 8 != 0 => c.gpr[31] = (sp + 12 + i % 9) | MIRROR,
        0x8026_e7f4 | 0x8027_1f7c | 0x8027_1fd4 => c.gpr[29] = v,
        0x8026_f4e0 | 0x8027_2e30 if i & 8 != 0 => c.gpr[3] = 0,
        0x8026_f50c | 0x8027_2ea4 | 0x8027_2ed8 | 0x8027_3158 | 0x8027_318c => c.gpr[31] = v,
        0x8026_f5b0 => {
            c.gpr[4] = if i & 8 == 0 {
                p
            } else {
                (sp - 204 + shift) | MIRROR
            }
        }
        0x8026_f5dc => {
            m.write_u32(p, TABLE).unwrap();
            m.write_u32(TABLE + 8, seed).unwrap();
        }
        0x8027_1c50 => {
            m.write_u32(p + 244, TABLE).unwrap();
            m.write_u32(TABLE, TABLE + 64).unwrap();
            m.write_u32(TABLE + 80, seed).unwrap();
        }
        0x8027_2f04 => c.gpr[30] = v,
        0x8028_25dc => {
            let off = (i % 3) * 24;
            let base = if i & 8 == 0 {
                p
            } else {
                (sp + 36 - 176 + shift) | MIRROR
            };
            c.gpr[0] = off;
            c.gpr[28] = base;
            for (j, offset) in [172, 176, off + 52, off + 56].into_iter().enumerate() {
                m.write_u32(
                    base + offset,
                    if j == 0 {
                        bits
                    } else {
                        seed.rotate_right(j as u32)
                    },
                )
                .unwrap();
            }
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
        for r in 0..32 {
            assert_eq!(
                c.fpr[r].map(f64::to_bits),
                expected.fpr[r].map(f64::to_bits),
                "FPR {r} {pc:x} case {i}"
            );
        }
        check(&c, &expected, m, oracle);
    }
}

fn request(pc: u32, words: &[u32]) -> Option<Native> {
    lookup(pc, words.len())?;
    crate::direct_sdk::select(pc, words)
}

#[test]
fn recorded_sound_cleanup() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    // The envelope group occurs on both 6-4 and 7-3.
    let mut count = 0;
    for (start, blocks) in [
        ("80263a48\t", 2),
        ("802681b8\t", 9),
        ("802686a0\t", 87),
        ("80269798\t", 3),
    ] {
        if profile.lines().any(|row| row.starts_with(start)) {
            count += blocks;
        }
    }
    if count > 0 {
        recorded(
            0x8026_3a48..0x8028_25e0,
            count,
            memory,
            request,
            differential,
        );
    }
}

#[test]
fn failed_release_and_dispatch_publish_nothing() {
    let mut m = memory();
    let mut c = setup(0x8026_86e4, 1, &mut m);
    c.gpr[1] = 0x817f_ffec;
    decline(channel::released, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[30] = 0x8180_0000 - 210;
    decline(channel::detach, &mut c, &mut m);
    c.gpr[24] = OBJ;
    m.write_u32(OBJ + 244, TABLE).unwrap();
    m.write_u32(TABLE, 0x817f_fff0).unwrap();
    decline(free_track, &mut c, &mut m);
}

#[test]
fn disabled_fpu_and_quantized_restores_decline() {
    let mut m = memory();
    let mut c = setup(0x8028_25dc, 3, &mut m);
    c.msr = 0;
    decline(voice::resume_mix, &mut c, &mut m);
    decline(channel::hold, &mut c, &mut m);
    decline(channel::voice_param, &mut c, &mut m);
    c.msr = MSR_FP;
    c.spr[SPR_GQR0] = 4 << 16;
    decline(restore, &mut c, &mut m);
    decline(channel::restore, &mut c, &mut m);
}
