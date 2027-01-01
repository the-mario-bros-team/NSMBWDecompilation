//! Differential, aliasing, FP-unavailable and fault-retry checks for MSL libm
//! trigonometry blocks (`0x802e_5db8..0x802f_0000`).

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, XER_SO};

const STACK: u32 = 0x8002_0100;
const OUTPUT: u32 = 0x8004_0100;
const SDA2: u32 = 0x8005_4000;
const NPIO2_HW: u32 = 0x802f_e138;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(STACK - 0x80, 0x180).unwrap();
    m.mark_code(OUTPUT - 0x40, 0x100).unwrap();
    m.mark_code(SDA2 - 0x3700, 0x300).unwrap();
    m
}

fn samples() -> [f64; 24] {
    [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -0.5,
        std::f64::consts::FRAC_PI_4,
        -std::f64::consts::FRAC_PI_4,
        std::f64::consts::PI,
        -std::f64::consts::PI,
        100.25,
        -100.25,
        1e-9,
        -1e-9,
        1e300,
        -1e300,
        2_147_483_648.0,
        -2_147_483_648.0,
        f64::from_bits(1),
        f64::from_bits(0x8000_0000_0000_0001),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_1234),
        f64::from_bits(0xfff0_0000_0000_0005),
    ]
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let align = i & 3;
    let vals = samples();

    c.pc = pc;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.lr = (seed & !3) | (i & 3);
    c.xer = seed;
    c.cr = !seed;
    c.fpscr = seed;
    c.calls = 11;
    c.cycles = 5;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.fpr = std::array::from_fn(|j| {
        [
            vals[(i as usize * 3 + j) % vals.len()],
            f64::from_bits(0x3ff0_0000_0000_0000u64 ^ ((j as u64) << 12) ^ u64::from(i)),
        ]
    });

    let sp = STACK + align;
    let out = OUTPUT + align;
    let r2 = SDA2 + align;
    c.gpr[1] = sp;
    c.gpr[2] = r2;
    c.gpr[3] = out;

    // Seed stack, output, SDA2 constant pool, and the 32-entry npio2_hw table.
    for (base, count) in [(sp - 0x60, 0x30u32), (out, 8u32), (r2 - 0x36c0, 0x48u32)] {
        for k in 0..count {
            let v = vals[(i as usize + k as usize) % vals.len()];
            m.write_u64(base + k * 8, v.to_bits()).unwrap();
        }
    }
    for k in 0..32u32 {
        let hw = if k == i % 32 {
            c.gpr[6]
        } else {
            0x3ff9_21fbu32.wrapping_add(k.wrapping_mul(0x0010_0000))
        };
        m.write_u32(NPIO2_HW + k * 4, hw).unwrap();
    }

    match pc {
        0x802e_5e00 => {
            let cases = [
                0x3fe9_21fb,
                0x4002_d97b,
                0x4002_d97c,
                0x4002_d97d,
                0x8000_0000,
                0x7fff_ffff,
                0,
                0xffff_ffff,
            ];
            c.gpr[6] = cases[i as usize % cases.len()];
        }
        0x802e_5e10 | 0x802e_5fe4 => {
            let cases = [0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff, 0x3ff0_0000];
            c.gpr[31] = cases[i as usize % cases.len()];
        }
        0x802e_5e18 => {
            let cases = [0x3ff9_21fb, 0x3ff9_21fa, 0x3ff9_21fc, 0, 0xffff_ffff];
            c.gpr[6] = cases[i as usize % cases.len()];
        }
        0x802e_5ec8 => {
            let cases = [
                0x4002_d97c,
                0x4139_21fa,
                0x4139_21fb,
                0x4139_21fc,
                0x8000_0000,
                0x7fff_ffff,
            ];
            c.gpr[6] = cases[i as usize % cases.len()];
        }
        0x802e_5ed8 => {
            // Exercise mirrored stack/SDA2 overlap on the final quarter of cases.
            if i >= 48 {
                c.gpr[2] = ((sp + 0x38) | 0x4000_0000).wrapping_add(0x36a0);
            }
        }
        0x802e_5f30 => {
            c.gpr[5] = (i % 32) + 1;
            if i & 1 == 0 {
                let hw = word(m, NPIO2_HW + (c.gpr[5] - 1) * 4).unwrap();
                c.gpr[6] = hw;
            }
        }
        0x802e_5f58 => {
            let cases = [
                0x4010_0000,
                0x4100_0000,
                0x3ff0_0000,
                0x8000_0000,
                0x8000_0001,
                0xffff_ffff,
                0x8010_0000,
                0x0000_0000,
            ];
            c.gpr[6] = cases[i as usize % cases.len()];
        }
        0x802e_5f78 => {
            c.gpr[4] = [0x3ff, 0x410, 0x430, 0x450, 0xffff_fffe, 0][i as usize % 6];
        }
        0x802e_6174 | 0x802e_61f0 => {
            let cases = [
                0x3e40_0000,
                0x3fd3_3332,
                0x3fd3_3333,
                0x3fd3_3334,
                0x3fe8_ffff,
                0x3fe9_0000,
                0x3fe9_0001,
                0x8000_0000,
            ];
            c.gpr[4] = cases[i as usize % cases.len()];
        }
        0x802e_6208 if i >= 48 => {
            c.gpr[2] = ((sp + 0x10) | 0x4000_0000).wrapping_add(0x3618);
        }
        0x802e_7938 => {
            c.gpr[3] = [0, 1, 2, u32::MAX][i as usize % 4];
        }
        0x802e_7fbc if i >= 48 => {
            c.gpr[2] = (sp.wrapping_sub(0x20) | 0x4000_0000).wrapping_add(0x3520);
        }
        0x802e_84c4 if i >= 48 => {
            c.gpr[2] = (sp.wrapping_sub(0x20) | 0x4000_0000).wrapping_add(0x34d8);
        }
        0x802e_7ff0 | 0x802e_84fc => {
            let cases = [
                0x3fe9_21fc,
                0x7fef_ffff,
                0x7ff0_0000,
                0x7ff8_0000,
                0x8000_0000,
                0,
            ];
            c.gpr[3] = cases[i as usize % cases.len()];
        }
        0x802e_800c | 0x802e_8518 => {
            c.gpr[3] = [0, 1, 2, 3, 4, u32::MAX, 0x8000_0000, 0x1234_5678][i as usize % 8];
        }
        0x802e_8014 | 0x802e_801c | 0x802e_8520 | 0x802e_8528 => {
            c.gpr[0] = [0, 1, 2, 3, u32::MAX, 0x8000_0000][i as usize % 6];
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
            assert_eq!(
                c.fpr[j].map(f64::to_bits),
                expected.fpr[j].map(f64::to_bits),
                "f{j} {pc:x} case {i}"
            );
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.fpscr, expected.fpscr, "fpscr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_msl_math_blocks() {
    recorded(0x802e_5db8..0x802f_0000, 59, memory, select, differential);
}

#[test]
fn fp_unavailable_declines_without_mutation() {
    let mut m = memory();
    let fp_handlers: &[Native] = &[
        rem_pio2::enter,
        rem_pio2::small_pos_sub,
        rem_pio2::small_pos_fast,
        rem_pio2::small_pos_extra,
        rem_pio2::medium_reduce,
        rem_pio2::medium_store_fast,
        rem_pio2::medium_cancel_1,
        rem_pio2::medium_cancel_2,
        rem_pio2::medium_tail,
        kernel_trig::enter::<true, 0x802e_6174>,
        kernel_trig::small_x::<0x18, 0x802e_6174>,
        kernel_trig::cos_one,
        kernel_trig::cos_poly,
        kernel_trig::cos_small_finish,
        kernel_trig::cos_qx_const,
        kernel_trig::cos_finish::<true>,
        kernel_trig::cos_finish::<false>,
        kernel_trig::enter::<false, 0x802e_7938>,
        kernel_trig::small_x::<0x10, 0x802e_7938>,
        kernel_trig::sin_poly,
        kernel_trig::sin_zero_y,
        kernel_trig::sin_with_y,
        trig::enter::<0x3520, 0x802e_7ff0>,
        trig::enter::<0x34d8, 0x802e_84fc>,
        trig::call_kernel_cos,
        trig::call_kernel_sin,
        trig::neg_jump::<0x802e_8074>,
        trig::neg_finish,
    ];
    for &run in fp_handlers {
        let mut c = setup(0x802e_5db8, 2, &mut m);
        c.msr = 0;
        decline(run, &mut c, &mut m);
    }
}

#[test]
fn faulting_memory_declines_without_mutation() {
    let mut m = memory();
    let cases: &[(Native, usize, u32)] = &[
        (rem_pio2::enter, 1, END - 2),
        (rem_pio2::small_pos_sub, 2, END + 0x369c),
        (rem_pio2::small_pos_fast, 3, END - 12),
        (rem_pio2::small_pos_extra, 3, END - 12),
        (rem_pio2::medium_reduce, 1, END - 0x38),
        (rem_pio2::medium_reduce, 2, END + 0x3654),
        (rem_pio2::npio2_table_check, 5, 0x0080_0001),
        (rem_pio2::medium_store_fast, 3, END - 4),
        (rem_pio2::medium_cancel_1, 3, END - 4),
        (rem_pio2::medium_cancel_2, 3, END - 4),
        (rem_pio2::medium_tail, 3, END - 12),
        (rem_pio2::epilogue, 1, END - 0x66),
        (kernel_trig::enter::<true, 0x802e_6174>, 1, END + 0x14),
        (kernel_trig::small_x::<0x18, 0x802e_6174>, 1, END - 0x1c),
        (kernel_trig::cos_one, 2, 0xcc00_0000),
        (kernel_trig::cos_poly, 2, END + 0x3620),
        (kernel_trig::cos_small_finish, 2, END + 0x3614),
        (kernel_trig::cos_qx_const, 1, END - 0x14),
        (kernel_trig::cos_finish::<true>, 2, END + 0x3614),
        (kernel_trig::cos_finish::<false>, 1, END - 0x14),
        (kernel_trig::sin_poly, 2, END + 0x35a4),
        (kernel_trig::sin_zero_y, 2, 0xcc00_0000),
        (kernel_trig::sin_with_y, 2, END + 0x3594),
        (trig::enter::<0x3520, 0x802e_7ff0>, 1, END - 2),
        (trig::enter::<0x3520, 0x802e_7ff0>, 2, END + 0x351c),
        (trig::enter::<0x34d8, 0x802e_84fc>, 2, END + 0x34d4),
        (trig::call_kernel_cos, 1, END - 0x1c),
        (trig::call_kernel_sin, 1, END - 0x1c),
        (trig::neg_finish, 1, END - 0x26),
    ];
    for &(run, reg, bad) in cases {
        let mut c = setup(0x802e_5db8, 0, &mut m);
        c.gpr[reg] = bad;
        decline(run, &mut c, &mut m);
    }
}

#[test]
fn mirrored_stack_and_sda2_alias_in_exact_order() {
    let mut m = memory();
    let mut c = setup(0x802e_7fbc, 0, &mut m);
    c.fpr[1][0] = 1.0;
    let sp = c.gpr[1].wrapping_sub(0x20);
    // Point `cos`'s `0.0` load at the `stwu` back-chain slot via the mirror.
    c.gpr[2] = (sp | 0x4000_0000).wrapping_add(0x3520);
    m.write_u32(sp + 4, 0x1234_5678).unwrap();
    let top = c.gpr[1];
    assert_eq!(
        trig::enter::<0x3520, 0x802e_7ff0>(&mut c, &mut m),
        Some(0x802e_7ff0)
    );
    assert_eq!(c.fpr[2][0].to_bits(), (u64::from(top) << 32) | 0x1234_5678);
}

#[test]
fn srawi_carry_and_nan_helpers_match_semantics() {
    let mut m = memory();
    let mut c = setup(0x802e_5f58, 0, &mut m);
    c.xer = XER_SO;
    c.gpr[6] = 0x8000_0001;
    assert!(rem_pio2::medium_cancel_1(&mut c, &mut m).is_some());
    assert_eq!(c.gpr[4], 0xffff_f800);
    assert_eq!(c.xer, XER_SO | XER_CA);

    c.gpr[6] = 0x8000_0000;
    assert!(rem_pio2::medium_cancel_1(&mut c, &mut m).is_some());
    assert_eq!(c.xer, XER_SO);

    let snan = f64::from_bits(0x7ff0_0000_0000_0001);
    let qnan = f64::from_bits(0xfff8_0000_0000_1234);
    assert_eq!(fadd(snan, qnan).to_bits(), 0x7ff8_0000_0000_0001);
    assert_eq!(fsub(qnan, snan).to_bits(), qnan.to_bits());
    assert_eq!(fmul(snan, 2.0).to_bits(), 0x7ff8_0000_0000_0001);
    assert_eq!(fabs(qnan).to_bits(), 0x7ff8_0000_0000_1234);
    assert_eq!(fneg(snan).to_bits(), 0xfff0_0000_0000_0001);
}
