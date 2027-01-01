//! Checked E1 MSL libm trigonometry blocks (`0x802e_5db8..0x802f_0000`):
//! `__ieee754_rem_pio2`, `__kernel_cos`, `__kernel_sin`, `cos`, and `sin`.

use super::gx_transform::{available, double};
use super::transport::finish;
use super::wpad::call;
use super::{branch, fingerprint, word, Cpu, Mem, Native};
use guest_cpu::{fp, XER_CA};

mod kernel_trig;
mod rem_pio2;
#[cfg(test)]
mod tests;
mod trig;

const SIGN: u64 = 0x8000_0000_0000_0000;
const QUIET: u64 = 1 << 51;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // __ieee754_rem_pio2 (16 blocks)
        (0x802e_5db8, 13) => (0x8d6e_afc6_a94e_71a7, rem_pio2::enter),
        (0x802e_5e00, 4) => (
            0x48ce_94fd_417d_364f,
            rem_pio2::range_check::<0x4003_0000, -9860, false, 0x802e_5ec8>,
        ),
        (0x802e_5e10, 2) => (0x9152_ac29_dcb7_3d73, rem_pio2::sign_check),
        (0x802e_5e18, 5) => (0x9fb2_abae_fb21_c575, rem_pio2::small_pos_sub),
        (0x802e_5e2c, 7) => (0x3f2b_e46b_c537_3b0e, rem_pio2::small_pos_fast),
        (0x802e_5e48, 10) => (0x50b4_8df8_33a1_dd72, rem_pio2::small_pos_extra),
        (0x802e_5e68, 2) => (0xfb6b_b51c_d9b2_6cc8, rem_pio2::return_one),
        (0x802e_5ec8, 4) => (
            0x7547_c344_8c5a_256a,
            rem_pio2::range_check::<0x4139_0000, 8699, true, 0x802e_601c>,
        ),
        (0x802e_5ed8, 22) => (0xe1fb_9bd2_0dfc_8320, rem_pio2::medium_reduce),
        (0x802e_5f30, 7) => (0x66b7_a546_0d6f_f124, rem_pio2::npio2_table_check),
        (0x802e_5f4c, 3) => (0x20d0_29fa_5e9b_21ec, rem_pio2::medium_store_fast),
        (0x802e_5f58, 8) => (0x4112_336a_c30f_99bb, rem_pio2::medium_cancel_1),
        (0x802e_5f78, 16) => (0x9ae6_dee6_8720_661c, rem_pio2::medium_cancel_2),
        (0x802e_5fe4, 6) => (0x4bc9_0ac3_8bb3_6544, rem_pio2::medium_tail),
        (0x802e_6014, 2) => (0x4d29_ee28_41e0_010e, rem_pio2::return_n),
        (0x802e_6124, 6) => (0x8ed7_6f2b_850c_43de, rem_pio2::epilogue),

        // __kernel_cos (10 blocks)
        (0x802e_613c, 7) => (
            0xf71e_5da4_338f_f8ad,
            kernel_trig::enter::<true, 0x802e_6174>,
        ),
        (0x802e_6158, 5) => (
            0x5188_411b_d6d8_2699,
            kernel_trig::small_x::<0x18, 0x802e_6174>,
        ),
        (0x802e_616c, 2) => (0xc93d_630d_591c_d18a, kernel_trig::cos_one),
        (0x802e_6174, 22) => (0x3bbe_17cf_8766_f281, kernel_trig::cos_poly),
        (0x802e_61cc, 9) => (0xbb0a_d777_c20f_8001, kernel_trig::cos_small_finish),
        (0x802e_61f0, 3) => (0xd64c_6b01_62d8_894e, kernel_trig::cos_qx_branch),
        (0x802e_61fc, 3) => (0xf45b_9a46_2397_857d, kernel_trig::cos_qx_const),
        (0x802e_6208, 17) => (0x5622_3d2b_be1b_3d95, kernel_trig::cos_finish::<true>),
        (0x802e_6218, 13) => (0xd29e_f306_6d56_3bc6, kernel_trig::cos_finish::<false>),
        (0x802e_6244, 2) => (0x1583_755f_dabd_206c, kernel_trig::epilogue),

        // __kernel_sin (6 blocks)
        (0x802e_7904, 7) => (
            0xa016_def9_7690_45b9,
            kernel_trig::enter::<false, 0x802e_7938>,
        ),
        (0x802e_7920, 5) => (
            0xa62a_d4ac_ec17_d255,
            kernel_trig::small_x::<0x10, 0x802e_7938>,
        ),
        (0x802e_7938, 17) => (0x3cd3_982f_5c45_b767, kernel_trig::sin_poly),
        (0x802e_797c, 6) => (0xbd14_0349_def6_d683, kernel_trig::sin_zero_y),
        (0x802e_7994, 12) => (0x0fa9_b227_1430_dd27, kernel_trig::sin_with_y),
        (0x802e_79bc, 2) => (0x1583_755f_dabd_206c, kernel_trig::epilogue),

        // cos (13 blocks)
        (0x802e_7fbc, 11) => (0x78df_3740_f94e_db0b, trig::enter::<0x3520, 0x802e_7ff0>),
        (0x802e_7ff0, 3) => (0xcfa6_40d6_dd84_d05a, trig::finite_check),
        (0x802e_8004, 2) => (0xf603_16bc_484f_e436, trig::call_rem_pio2),
        (0x802e_800c, 2) => (0x04ae_77db_7fd4_dca0, trig::quadrant_mask),
        (0x802e_8014, 2) => (0x400b_8fff_bf34_d54d, trig::quadrant_eq::<1, 0x802e_8038>),
        (0x802e_801c, 2) => (0xce17_5cef_9cb8_246c, trig::quadrant_eq::<2, 0x802e_8050>),
        (0x802e_8028, 3) => (0xedc2_c304_f90d_7ded, trig::call_kernel_cos),
        (0x802e_8038, 4) => (0x075b_e31d_1c3a_af37, trig::call_kernel_sin),
        (0x802e_8048, 2) => (0x4bdf_8910_b2c9_4111, trig::neg_jump::<0x802e_8074>),
        (0x802e_8050, 3) => (0xedc5_f704_f910_0c20, trig::call_kernel_cos),
        (0x802e_805c, 2) => (0x4bdf_7510_b2c9_1f15, trig::neg_jump::<0x802e_8074>),
        (0x802e_8064, 4) => (0x075b_af1d_1c3a_56db, trig::call_kernel_sin),
        (0x802e_8074, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),

        // sin (14 blocks)
        (0x802e_84c4, 11) => (0xff55_c0e5_47e0_fe62, trig::enter::<0x34d8, 0x802e_84fc>),
        (0x802e_84f0, 2) => (0xe88c_cc76_66e2_a278, trig::sin_small_call),
        (0x802e_84fc, 3) => (0xcfa6_40d6_dd84_d05a, trig::finite_check),
        (0x802e_8510, 2) => (0xf60d_36bc_4858_6f1b, trig::call_rem_pio2),
        (0x802e_8518, 2) => (0x04ae_77db_7fd4_dca0, trig::quadrant_mask),
        (0x802e_8520, 2) => (0x400b_8bff_bf34_ce81, trig::quadrant_eq::<1, 0x802e_8548>),
        (0x802e_8528, 2) => (0xce17_70ef_9cb8_4668, trig::quadrant_eq::<2, 0x802e_8558>),
        (0x802e_8534, 4) => (0x0781_bf1d_1c5b_4148, trig::call_kernel_sin),
        (0x802e_8548, 3) => (0xeda0_1f04_f8ef_80db, trig::call_kernel_cos),
        (0x802e_8558, 4) => (0x0782_231d_1c5b_eb34, trig::call_kernel_sin),
        (0x802e_8568, 2) => (0x4bdf_7510_b2c9_1f15, trig::neg_jump::<0x802e_8580>),
        (0x802e_8570, 3) => (0xed9f_f704_f8ef_3ce3, trig::call_kernel_cos),
        (0x802e_857c, 5) => (0x9dab_07b3_6838_f3c6, trig::neg_finish),
        (0x802e_8580, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),

        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

// Match the interpreter's double-precision operations even when LLVM would
// commute `a + b` or `a * b` across two distinct NaNs.
#[inline]
pub(super) fn fadd(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        f64::from_bits(a.to_bits() | QUIET)
    } else {
        a + b
    }
}

#[inline]
pub(super) fn fsub(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        f64::from_bits(a.to_bits() | QUIET)
    } else {
        a - b
    }
}

#[inline]
pub(super) fn fmul(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        f64::from_bits(a.to_bits() | QUIET)
    } else {
        a * b
    }
}

#[inline]
pub(super) fn fabs(v: f64) -> f64 {
    f64::from_bits(v.to_bits() & !SIGN)
}

#[inline]
pub(super) fn fneg(v: f64) -> f64 {
    f64::from_bits(v.to_bits() ^ SIGN)
}
