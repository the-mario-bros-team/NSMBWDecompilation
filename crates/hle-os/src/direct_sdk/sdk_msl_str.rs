//! Checked E1 MSL C/C++ runtime, stdio and string blocks
//! (`0x802d_c69c..0x802e_0bf0`): `strlen`, `__va_arg`, global object
//! registration, `__construct_array`, floating-point unsigned conversion,
//! 64-bit left shift, C++ exception registration, `fwrite`/buffer helpers,
//! `memchr`/`__memrchr`/`memcmp`, `parse_format` and `long2str`.

use super::wpad::call;
use super::{branch, byte, compare, fingerprint, pop, put, result, store, word, Cpu, Mem, Native};
use std::cmp::Ordering;

mod file_io;
mod long2str;
mod mem_ops;
mod printf_fmt;
mod runtime;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // strlen, __va_arg, C++ runtime, FP-to-u32, 64-bit shift and static init.
        (0x802d_c69c, 6) => (0xab17_b627_f6b9_62a4, runtime::strlen_entry),
        (0x802d_c6a4, 4) => (0xef2e_0c37_7db9_0bbd, runtime::strlen_loop),
        (0x802d_c6b8, 11) => (0x68a6_2cda_0c85_729f, runtime::va_arg_entry),
        (0x802d_c6fc, 2) => (
            0xff30_e2f1_4b00_3a61,
            cmp_reg_imm::<4, 2, false, 0x802d_c71c>,
        ),
        (0x802d_c71c, 2) => (0x62f8_7fa5_cbf9_19a8, runtime::va_arg_cmp_limit),
        (0x802d_c724, 8) => (0xf99d_c38f_8406_95c3, runtime::va_arg_reg_slot),
        (0x802d_c76c, 2) => (
            0xf5e8_b146_31ff_0017,
            cmp_reg_imm::<4, 0, false, 0x802d_c778>,
        ),
        (0x802d_c778, 2) => (0x3865_0836_7a4e_caad, ret_reg::<5>),
        (0x802d_c780, 6) => (0x639b_fb97_e009_5874, runtime::register_global_object),
        (0x802d_c9a0, 18) => (0x02a4_0fdc_63eb_dca5, runtime::construct_array_entry),
        (0x802d_c9e8, 5) => (0x32cd_7106_83e2_4f11, runtime::construct_array_call),
        (0x802d_c9fc, 7) => (0x9be3_0cad_6a86_8642, runtime::construct_array_next),
        (0x802d_ca0c, 3) => (0xf375_f9ef_fe64_1450, runtime::construct_array_check),
        (0x802d_ca18, 3) => (0xe00d_d380_5200_453a, runtime::construct_array_done),
        (0x802d_ca78, 8) => (0xc299_8ff8_0d74_9b7a, pop::<48, 28>),
        (0x802d_cb90, 8) => (0x182e_c3f4_fa9a_a951, runtime::check_triple_zero),
        (0x802d_cc4c, 10) => (0x1ea9_2f51_e32d_f8ac, runtime::cvt_fp2unsigned_entry),
        (0x802d_cc74, 2) => (0x259c_3f26_1bac_e972, runtime::cvt_fp2unsigned_max),
        (0x802d_cc7c, 3) => (0xc678_afbb_222f_5d5c, runtime::cvt_fp2unsigned_cmp_half),
        (0x802d_cc8c, 4) => (0x46c5_ceff_d808_8096, runtime::cvt_fp2unsigned_trunc),
        (0x802d_cca0, 2) => (0x60dd_d942_28f9_905c, runtime::leave_16),
        (0x802d_d1ec, 9) => (0x8c46_e8ad_9138_163d, runtime::shl2i),
        (0x802d_d2e0, 6) => (0x9e5d_df93_5a90_8eab, runtime::init_cpp_exc_entry),
        (0x802d_d2f8, 4) => (0x2f72_dd6e_24b1_0163, runtime::init_cpp_exc_call),
        (0x802d_d308, 5) => (0xc89e_a68e_d263_b604, runtime::init_cpp_exc_leave),
        (0x802d_d350, 8) => (0x70d7_92d8_8d25_d6f7, runtime::register_fragment_entry),
        (0x802d_d370, 6) => (0x5bd3_355f_27c4_473d, runtime::register_fragment_store),

        // MSL stdio: __prep_buffer, __flush_buffer and fwrite.
        (0x802d_e534, 10) => (0xa8e7_e583_5eac_466a, file_io::prep_buffer),
        (0x802d_e55c, 11) => (0x5528_3511_d947_b9d6, file_io::flush_buffer_entry),
        (0x802d_e588, 8) => (0x5875_cc6e_525c_925b, file_io::flush_buffer_call),
        (0x802d_e5a8, 2) => (
            0x1750_b732_2434_ac73,
            cmp_reg_imm::<31, 0, true, 0x802d_e5b8>,
        ),
        (0x802d_e5b8, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x802d_e5c4>),
        (0x802d_e5fc, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x802d_e614, 11) => (0x6d11_ee51_3833_53e2, file_io::fwrite_entry),
        (0x802d_e640, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x802d_e654>),
        (0x802d_e654, 2) => (0xabba_8fda_f6c3_c12c, file_io::fwrite_total_bytes),
        (0x802d_e65c, 3) => (
            0x2eb9_8d3c_c700_60ad,
            load_byte_cmp::<28, 0xa, 0, 0, false, 0x802d_e674>,
        ),
        (0x802d_e668, 3) => (
            0x10fe_8ef4_a75f_7fe9,
            file_io::test_file_bits::<4, 10, 7, 0x802d_e67c>,
        ),
        (0x802d_e674, 2) => (0x057f_2c72_71ed_51b7, file_io::fwrite_zero_exit),
        (0x802d_e67c, 2) => (
            0x65d1_f4ec_2f6d_e7e5,
            cmpl_reg_imm::<0, 2, false, 0x802d_e688>,
        ),
        (0x802d_e688, 5) => (0xb470_c368_a7ba_3e04, file_io::fwrite_check_unbuffered),
        (0x802d_e6a8, 3) => (0xc632_cf81_146d_8774, file_io::fwrite_set_always_buffer),
        (0x802d_e6c8, 3) => (
            0xc058_e0fe_9f2a_3f45,
            file_io::test_file_bits::<8, 3, 7, 0x802d_e724>,
        ),
        (0x802d_e6d4, 4) => (0xc43d_57b3_eadf_0d73, file_io::fwrite_check_writable),
        (0x802d_e6e4, 2) => (0x2421_a0d5_8bbe_1650, file_io::fwrite_check_append),
        (0x802d_e70c, 6) => (0x87c2_a46d_0a88_1684, file_io::fwrite_enter_write_state),
        (0x802d_e724, 4) => (0x042c_0db0_ce5f_bd80, file_io::fwrite_is_writing),
        (0x802d_e74c, 3) => (0x0c58_8daf_b816_bbb6, file_io::fwrite_loop_init),
        (0x802d_e758, 4) => (0x1b6b_9b79_1003_e16b, file_io::fwrite_buf_empty_check),
        (0x802d_e768, 2) => (
            0x174d_4d32_2431_c27e,
            cmp_reg_imm::<31, 0, true, 0x802d_e87c>,
        ),
        (0x802d_e770, 9) => (0x1ad6_94c7_8c24_0fd9, file_io::fwrite_chunk_size),
        (0x802d_e794, 6) => (0xa79d_3b0d_362b_61fe, file_io::fwrite_clamp_and_mode),
        (0x802d_e7ac, 2) => (
            0xf08c_e1ef_64df_4829,
            cmp_reg_imm::<5, 0, true, 0x802d_e7d8>,
        ),
        (0x802d_e7b4, 3) => (0x0980_fd4e_4feb_ae75, call_mr_li::<26, 10, 0x802d_f06c>),
        (0x802d_e7c0, 3) => (0x7d02_abe8_c53e_7bb7, file_io::fwrite_check_newline),
        (0x802d_e7cc, 6) => (0x5335_634c_767c_6ea5, file_io::fwrite_newline_chunk),
        (0x802d_e7d8, 3) => (0x931c_3e5d_8d02_a342, file_io::fwrite_reload_chunk),
        (0x802d_e7e4, 3) => (0x1b65_883f_9fce_aa50, file_io::fwrite_call_memcpy),
        (0x802d_e7f0, 13) => (0xf03c_b0ed_6239_c808, file_io::fwrite_advance_buffer),
        (0x802d_e824, 2) => (
            0x45e0_0be5_277a_4fe0,
            cmp_reg_imm::<25, 0, false, 0x802d_e838>,
        ),
        (0x802d_e82c, 3) => (
            0x4d4c_e7ad_d2b4_7a75,
            file_io::test_file_bits::<4, 7, 3, 0x802d_e864>,
        ),
        (0x802d_e838, 3) => (0x1730_93a3_b802_ac04, call_mr_li::<28, 0, 0x802d_e55c>),
        (0x802d_e844, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x802d_e864>),
        (0x802d_e84c, 6) => (0x516b_078a_ddf6_9613, file_io::fwrite_mark_error),
        (0x802d_e864, 4) => (0xabe6_28de_0fde_1a45, file_io::fwrite_accum_written),
        (0x802d_e87c, 2) => (
            0xf5dd_0e7b_c6c0_71d4,
            cmp_reg_imm::<30, 0, true, 0x802d_e8ec>,
        ),
        (0x802d_e8ec, 4) => (0x9523_7615_4bd2_4125, file_io::fwrite_check_full_buf),
        (0x802d_e8fc, 8) => (0xa48f_235d_00e8_41d8, file_io::fwrite_clear_and_leave),
        (0x802d_e908, 5) => (0x3b27_7c3b_fef1_abfa, file_io::fwrite_leave),

        // MSL memchr, __memrchr and memcmp.
        (0x802d_f040, 4) => (0xe680_9456_4fb9_153e, mem_ops::memchr_setup),
        (0x802d_f050, 3) => (0x05ac_8f3a_7229_98d4, mem_ops::memchr_step::<1>),
        (0x802d_f05c, 2) => (0xffb1_f5dd_b883_04f9, mem_ops::dec_loop::<5, 0x802d_f050>),
        (0x802d_f064, 2) => (0x70c5_385f_517c_34d3, ret_imm::<0>),
        (0x802d_f06c, 4) => (0x2a28_e0ed_7f13_0176, mem_ops::memrchr_setup),
        (0x802d_f07c, 3) => (0x97ff_a4e5_1223_1485, mem_ops::memchr_step::<-1>),
        (0x802d_f088, 2) => (0xffb1_f5dd_b883_04f9, mem_ops::dec_loop::<5, 0x802d_f07c>),
        (0x802d_f090, 2) => (0x70c5_385f_517c_34d3, ret_imm::<0>),
        (0x802d_f098, 4) => (0xf728_022a_2f84_dcc4, mem_ops::memcmp_setup),
        (0x802d_f0a8, 4) => (0x31b8_0266_c676_3d34, mem_ops::memcmp_step),
        (0x802d_f0b8, 5) => (0xfb93_59b0_e598_5dd9, mem_ops::memcmp_diff),
        (0x802d_f0cc, 2) => (0xa9a4_a2fe_d298_1c3d, ret_imm::<-1>),
        (0x802d_f0d4, 2) => (0x661e_1a19_7a8d_63de, mem_ops::dec_loop::<4, 0x802d_f0a8>),
        (0x802d_f0dc, 2) => (0x70c5_385f_517c_34d3, ret_imm::<0>),

        // MSL parse_format and printf init.
        (0x802d_f4a8, 4) => (0xf3f8_9f5c_7ed8_af23, printf_fmt::set_default_handler),
        (0x802d_f4b8, 22) => (0x2bfd_abbf_47fe_8972, printf_fmt::parse_format_entry),
        (0x802d_f534, 4) => (0x2df3_a95e_462b_0cbe, printf_fmt::flag_minus),
        (0x802d_f544, 2) => (
            0x333c_c833_24c3_7f29,
            cmp_reg_imm::<6, 43, true, 0x802d_f570>,
        ),
        (0x802d_f54c, 2) => (
            0x0aa0_837d_ca0d_b060,
            cmp_reg_imm::<6, 32, true, 0x802d_f578>,
        ),
        (0x802d_f554, 2) => (
            0x7740_aae4_2246_d045,
            cmp_reg_imm::<6, 35, true, 0x802d_f58c>,
        ),
        (0x802d_f55c, 2) => (
            0x3d08_1101_0ff4_df24,
            cmp_reg_imm::<6, 48, true, 0x802d_f594>,
        ),
        (0x802d_f5a8, 3) => (0x9097_2067_dc18_bf82, li_r4_zero_beq::<0x802d_f5c0>),
        (0x802d_f5c0, 2) => (
            0x7ff4_fb2a_1d5e_c7d3,
            cmp_reg_imm::<6, 42, false, 0x802d_f600>,
        ),
        (0x802d_f600, 4) => (0xd842_8d39_93fe_5090, printf_fmt::load_ctype_table),
        (0x802d_f62c, 3) => (0xea8d_c7c7_892d_80af, printf_fmt::check_ascii_range),
        (0x802d_f638, 3) => (0x7521_3229_17a9_bcca, printf_fmt::ascii_in_range),
        (0x802d_f64c, 6) => (0x3a7f_c813_35f3_cdc6, printf_fmt::check_isdigit),
        (0x802d_f664, 3) => (0x8789_2195_9961_227a, printf_fmt::check_width_limit),
        (0x802d_f69c, 2) => (
            0xf409_feb0_2afd_4cab,
            cmp_reg_imm::<6, 46, false, 0x802d_f750>,
        ),
        (0x802d_f6a4, 6) => (0x20a0_ae08_ce17_2cbe, printf_fmt::precision_dot),
        (0x802d_f6bc, 3) => (0xb37a_4825_235b_5545, call_mr_li::<29, 1, 0x802d_c6b8>),
        (0x802d_f6c8, 4) => (0x9b21_5981_7b62_30eb, printf_fmt::store_star_precision),
        (0x802d_f6e0, 3) => (0x0c48_7fa3_6266_4e9e, printf_fmt::advance_after_star),
        (0x802d_f750, 3) => (0xf078_1c20_e266_eca7, printf_fmt::length_mod_h),
        (0x802d_f75c, 2) => (
            0x6828_7983_8372_6e88,
            cmp_reg_imm::<6, 108, true, 0x802d_f7b4>,
        ),
        (0x802d_f764, 2) => (
            0xd24b_7033_d984_0b7c,
            cmp_reg_imm::<6, 76, true, 0x802d_f7e0>,
        ),
        (0x802d_f76c, 2) => (
            0x7db8_c4b2_89cb_e89e,
            cmp_reg_imm::<6, 106, true, 0x802d_f7ec>,
        ),
        (0x802d_f774, 2) => (
            0xde93_65b7_c6dc_0e1c,
            cmp_reg_imm::<6, 116, true, 0x802d_f7f8>,
        ),
        (0x802d_f77c, 2) => (
            0xb574_b5df_99f7_3de6,
            cmp_reg_imm::<6, 122, true, 0x802d_f804>,
        ),
        (0x802d_f810, 3) => (0x9097_1467_dc18_ab1e, li_r4_zero_beq::<0x802d_f824>),
        (0x802d_f824, 4) => (0x6a6a_9c1c_62b1_6363, printf_fmt::specifier_range),
        (0x802d_f834, 6) => (0xe0ab_dd3f_633c_6308, printf_fmt::specifier_switch),
        (0x802d_f84c, 3) => (
            0xb222_aec7_eedb_372b,
            load_byte_cmp::<1, 0xc, 0, 9, false, 0x802d_f864>,
        ),
        (0x802d_f864, 3) => (
            0xfa8e_c19c_61fc_58ee,
            load_byte_cmp::<1, 0xa, 0, 0, false, 0x802d_f87c>,
        ),
        (0x802d_f870, 3) => (0x72f6_e943_d3ea_b1dc, printf_fmt::default_precision_one),
        (0x802d_f9e8, 3) => (
            0x55f3_bb1f_1d61_09f9,
            load_byte_cmp::<1, 0xc, 0, 3, false, 0x802d_fa00>,
        ),
        (0x802d_fa00, 2) => (
            0x60a0_0f3f_c2f8_48de,
            cmp_reg_imm::<0, 0, true, 0x802d_fa34>,
        ),
        (0x802d_fa34, 16) => (0xf5ef_e2a4_3549_5334, printf_fmt::parse_format_leave),

        // MSL long2str.
        (0x802d_fa74, 6) => (0x54ce_73d5_d592_e98a, long2str::entry),
        (0x802d_fab8, 3) => (
            0x377d_1678_8e73_b200,
            load_byte_cmp::<5, 5, 9, 100, true, 0x802d_faf0>,
        ),
        (0x802d_fac4, 2) => (
            0x4def_fbd5_3017_558e,
            cmp_reg_imm::<9, 105, true, 0x802d_faf0>,
        ),
        (0x802d_facc, 2) => (
            0x4751_f5fe_fc38_2454,
            cmp_reg_imm::<9, 111, true, 0x802d_fb1c>,
        ),
        (0x802d_fad4, 2) => (
            0x5046_4083_65e3_0c9e,
            cmp_reg_imm::<9, 117, true, 0x802d_fb2c>,
        ),
        (0x802d_fadc, 2) => (
            0x0ccc_ea0e_a23d_8461,
            cmp_reg_imm::<9, 120, true, 0x802d_fb3c>,
        ),
        (0x802d_faf0, 3) => (0x0f71_8f6c_2107_612e, long2str::decimal_setup),
        (0x802d_fb3c, 9) => (0xd3c3_d790_fe49_ccc0, long2str::hex_digit_step),
        (0x802d_fb48, 6) => (0x0641_7b2c_72d9_ca94, long2str::digit_step),
        (0x802d_fb60, 2) => (0xd4df_34b1_0d4d_75e9, long2str::ascii_decimal_digit),
        (0x802d_fb68, 4) => (0x2280_669e_cdf7_a790, long2str::ascii_hex_case),
        (0x802d_fb78, 7) => (0x359b_bf41_9faf_f294, long2str::emit_digit::<true>),
        (0x802d_fb80, 5) => (0xd4c4_c277_fefb_9cfa, long2str::emit_digit::<false>),
        (0x802d_fb94, 2) => (
            0xf712_e5ed_2bf1_c077,
            cmpl_reg_imm::<0, 8, false, 0x802d_fbc0>,
        ),
        (0x802d_fbc0, 3) => (
            0xd71c_2f46_7fe1_c067,
            load_byte_cmp::<5, 0, 3, 2, false, 0x802d_fc14>,
        ),
        (0x802d_fc14, 5) => (0x9abb_2e3a_6071_f064, long2str::check_precision_limit),
        (0x802d_fc30, 2) => (0x23f3_5d8d_6b41_42f1, long2str::zero_pad_init),
        (0x802d_fc40, 3) => (0xa025_2c43_505e_5da1, long2str::zero_pad_check),
        (0x802d_fc4c, 2) => (
            0xce49_2e18_ee40_9fa7,
            cmpl_reg_imm::<0, 16, false, 0x802d_fc70>,
        ),
        (0x802d_fc54, 3) => (
            0xa8ee_c1fe_e40a_6614,
            load_byte_cmp::<5, 3, 0, 0, true, 0x802d_fc70>,
        ),
        (0x802d_fc70, 2) => (
            0x38b6_0ec2_197b_3326,
            cmp_reg_imm::<8, 0, true, 0x802d_fc84>,
        ),
        (0x802d_fc84, 3) => (
            0xb629_6725_c747_5b48,
            load_byte_cmp::<5, 1, 0, 1, false, 0x802d_fc9c>,
        ),
        (0x802d_fc9c, 2) => (
            0x65d1_f0ec_2f6d_e119,
            cmpl_reg_imm::<0, 2, false, 0x802d_fcac>,
        ),
        (0x802d_fcac, 2) => (0xc7c4_8fc2_1a5c_00e5, ret_reg::<6>),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

pub(super) fn set_cr(c: &mut Cpu, field: u32, order: Ordering) {
    let code = match order {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    set_cr_raw(c, field, code | (c.xer >> 31));
}

pub(super) fn set_cr_raw(c: &mut Cpu, field: u32, nibble: u32) {
    let shift = 28 - 4 * field;
    c.cr = (c.cr & !(0xf << shift)) | ((nibble & 0xf) << shift);
}

fn cmp_reg_imm<const REG: usize, const IMM: i32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&IMM), (v == IMM) == EQ, TARGET, 8)
}

fn cmpl_reg_imm<const REG: usize, const IMM: u32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG];
    branch(c, v.cmp(&IMM), (v == IMM) == EQ, TARGET, 8)
}

// A loaded unsigned byte is in 0..=255, so cmpwi and cmplwi agree for 0..=255.
fn load_byte_cmp<
    const BASE: usize,
    const OFF: u32,
    const DST: usize,
    const IMM: u32,
    const EQ: bool,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[DST] = v;
    branch(c, v.cmp(&IMM), (v == IMM) == EQ, TARGET, 12)
}

fn ret_reg<const SRC: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    Some(c.lr & !3)
}

fn ret_imm<const VAL: i32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VAL as u32;
    Some(c.lr & !3)
}

fn call_mr_li<const SRC: usize, const IMM: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    c.gpr[4] = IMM;
    call(c, TARGET, c.pc + 12)
}

fn li_r4_zero_beq<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0;
    compare(c, Ordering::Equal);
    Some(TARGET)
}
