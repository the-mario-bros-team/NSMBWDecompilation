//! Check both floating-point lanes, quantization guards and overlapping matrix rows.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, SPR_GQR0};

const STACK: u32 = 0x8002_0100;
const SOURCE: u32 = 0x9001_0200;
const OUTPUT: u32 = 0x8004_0100;
const CONSTANTS: u32 = 0x8005_0100;
const END: u32 = 0x8180_0000;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, SOURCE, OUTPUT, CONSTANTS] {
        m.mark_code(addr - 64, 256).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    c.pc = pc;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.lr = seed | 3;
    c.xer = seed;
    c.cr = !seed;
    c.fpscr = seed;
    c.calls = 7;
    c.cycles = 3;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.spr[SPR_GQR0] = seed & !0x0004_0004;
    let values = [
        0.0,
        -0.0,
        1.0,
        0.5,
        -1.0,
        1.0000000001,
        1e-39,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        2.1,
        -3.75,
        6.23456789123,
    ];
    c.fpr = std::array::from_fn(|j| {
        [
            values[(i as usize + j) % values.len()],
            j as f64 + 0.015625 * i as f64,
        ]
    });
    let src = SOURCE + n;
    let out = OUTPUT + n;
    c.gpr[1] = STACK + n;
    c.gpr[2] = CONSTANTS + n + 0x4f50;
    c.gpr[3] = src;
    c.gpr[4] = out;
    c.gpr[5] = out + 64;
    for addr in [STACK - 48, src, out, CONSTANTS + n] {
        for off in (0..128).step_by(4) {
            let bits = if i < 16 {
                (values[(i as usize + off as usize / 4) % values.len()] as f32).to_bits()
            } else {
                seed.rotate_left(off % 31) ^ off
            };
            m.write_u32(addr + off, bits).unwrap();
        }
    }
    if i % 3 != 1 {
        for (off, v) in [
            (0, 1.0f32),
            (4, 0.0),
            (32, 1.0),
            (36, 2.0),
            (40, 0.0),
            (44, -1.0),
            (56, 0.5),
            (60, 3.0),
        ] {
            m.write_u32(CONSTANTS + n + off, v.to_bits()).unwrap();
        }
    }
    match pc & 0xffff {
        0x09f0 => c.gpr[4] = [88, 89, 90, 120, 121, 122, 255, 0][i as usize % 8],
        0x0a10 | 0x0a18 => c.gpr[0] = [120, 121, 122, 0][n as usize],
        0x0c10 | 0x1470 if i >= 32 => c.gpr[4] = (src + (i % 12) * 4) | 0x4000_0000,
        0x1160 | 0x1530 if i >= 32 => c.gpr[5] = (src + 32 + n) | 0x4000_0000,
        0x04d0 | 0x0bd0 | 0x1350 if i >= 32 => c.gpr[3] = CONSTANTS + n,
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
            assert_eq!(
                c.fpr[j].map(f64::to_bits),
                expected.fpr[j].map(f64::to_bits),
                "f{j} {pc:x} case {i}"
            );
        }
        assert_eq!(c.fpscr, expected.fpscr, "fpscr {pc:x} case {i}");
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}
#[test]
fn recorded_rotation() {
    recorded(0x801c_04d0..0x801c_0bd0, 10, memory, select, differential)
}
#[test]
fn recorded_affine() {
    recorded(0x801c_0bd0..0x801c_1350, 3, memory, select, differential)
}
#[test]
fn recorded_projection() {
    recorded(0x801c_1350..0x801c_1470, 2, memory, select, differential)
}
#[test]
fn recorded_norm() {
    recorded(0x801c_1470..0x801c_1530, 3, memory, select, differential)
}
#[test]
fn recorded_cross() {
    recorded(0x801c_1530..0x801c_19f0, 1, memory, select, differential)
}
#[test]
fn unavailable_fpu_or_integer_format_declines() {
    let mut m = memory();
    let mut c = setup(0x801c_04d0, 0, &mut m);
    c.msr = 0;
    decline(identity, &mut c, &mut m);
    decline(vector::length, &mut c, &mut m);
    c.msr = MSR_FP;
    c.spr[SPR_GQR0] = 4;
    decline(rotation, &mut c, &mut m);
    decline(vector::normalize, &mut c, &mut m);
    c.spr[SPR_GQR0] = 4 << 16;
    decline(apply, &mut c, &mut m);
    decline(vector::magnitude, &mut c, &mut m);
}
#[test]
fn invalid_last_store_preserves_state() {
    let mut m = memory();
    let mut c = setup(0x801c_1160, 0, &mut m);
    c.gpr[5] = END - 8;
    decline(vector::transform, &mut c, &mut m);
    decline(vector::cross, &mut c, &mut m);
    c.gpr[4] = END - 47;
    decline(apply, &mut c, &mut m);
    c.gpr[3] = END - 63;
    decline(orthographic, &mut c, &mut m);
}

#[test]
fn first_nan_keeps_sign_and_payload() {
    let a = single(0xffc1_2345);
    let b = single(0x7fc3_1000);
    assert_eq!(add(a, b).to_bits(), a.to_bits());
    assert_eq!(product(a, b).to_bits(), a.to_bits());
}
#[test]
fn translated_row_observes_prior_mirrored_store() {
    let mut m = memory();
    let mut c = setup(0x801c_0c10, 0, &mut m);
    c.gpr[4] = (SOURCE + 16) | 0x4000_0000;
    for i in 0..12 {
        emit(&mut m, SOURCE + 4 * i, i as f64);
    }
    assert_eq!(apply(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(load(&m, SOURCE + 32), [0.0, 1.0]);
}
#[test]
fn saved_doubles_restore_the_low_lane_exactly() {
    let mut m = memory();
    let mut c = setup(0x801c_0970, 0, &mut m);
    let original = [1.000000000123, 1.999999999];
    c.fpr[31] = original;
    assert_eq!(rotation(&mut c, &mut m), Some(0x802e_84c4));
    c.fpr[31] = [0.0; 2];
    assert_eq!(restore(&mut c, &mut m), Some(0));
    // A paired store truncates the high lane to the float just below 2.
    assert_eq!(c.fpr[31], [original[0], f32::from_bits(0x3fff_ffff) as f64]);
}
#[test]
fn zero_magnitude_returns_without_refinement() {
    let mut m = memory();
    let mut c = setup(0x801c_14c0, 0, &mut m);
    for off in [0, 4, 8] {
        emit(&mut m, SOURCE + off, 0.0);
    }
    assert_eq!(vector::magnitude(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(c.cr >> 28, 2);
    assert_eq!(c.fpscr & 0xf000, 0x2000);
}

#[test]
fn copy_checks_entire_matrix_and_both_quantizers_before_writing() {
    let mut m = memory();
    let mut c = setup(0x801c_0500, 0, &mut m);
    for reg in [3, 4] {
        let original = c.gpr[reg];
        for addr in [END - 47, 0xcc00_8000] {
            c.gpr[reg] = addr;
            decline(copy, &mut c, &mut m);
        }
        c.gpr[reg] = original;
    }
    for format in [4, 4 << 16] {
        c.spr[SPR_GQR0] = format;
        decline(copy, &mut c, &mut m);
    }
    c.spr[SPR_GQR0] = 0;
    c.msr = 0;
    decline(copy, &mut c, &mut m);
}

#[test]
fn recorded_camera_and_copy() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    if !std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .any(|line| line.starts_with("802540b0\t"))
    {
        return;
    }
    recorded(
        0x801c_0500..0x8025_40fc,
        6,
        memory,
        |pc, words| match pc {
            0x801c_0500 | 0x8025_40b0..=0x8025_40f8 => crate::direct_sdk::select(pc, words),
            _ => None,
        },
        |pc, len, run, m, oracle| {
            for i in 0..128 {
                let prepare = |mem: &mut Mem| {
                    let mut c = setup(pc, i, mem);
                    let src = c.gpr[3];
                    c.gpr[31] = src;
                    c.gpr[30] = c.gpr[4];
                    match pc {
                        0x801c_0500 if i >= 32 => {
                            // Both overlap directions, including unaligned mirrors.
                            c.gpr[4] = (src - 48 + (i - 32)) | 0x4000_0000;
                        }
                        0x8025_40b0 if i & 1 == 0 => c.gpr[4] = 0,
                        0x8025_40d0 => {
                            let data = if i & 1 == 0 { 0 } else { OUTPUT };
                            mem.write_u32(src, data).unwrap();
                        }
                        0x8025_40dc => mem.write_u32(src + 112, i).unwrap(),
                        _ => {}
                    }
                    mem.clear_dirty();
                    c
                };
                let mut c = prepare(m);
                let mut expected = prepare(oracle);
                for _ in 0..len {
                    expected.step(oracle).unwrap();
                }
                assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x}, case {i}");
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= len as u64;
                check(&c, &expected, m, oracle);
            }
        },
    );
}
