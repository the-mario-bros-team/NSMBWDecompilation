//! Checked E1 MSL formatting, string and console I/O blocks
//! (`__pformatter`, `__FileWrite`, `__StringWrite`, `vprintf`, `snprintf`,
//! `sprintf`, `strcpy`, `strncpy`, `strcat`, `strcmp`, `strncmp`, `strchr`,
//! `wcsncpy`, `wcscmp`, `fwide`,
//! `__write_console`).

use super::wpad::call;
use super::{branch, byte, pop, push, put, result, store, word, Cpu, Mem, Native};

mod console;
mod pformatter;
mod printf;
mod string;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // __pformatter (0x802e_0bf0..0x802e_1498)
        (0x802e_0bf0, 18) => (0xca4b_d219_5948_c2e7, pformatter::enter),
        (0x802e_0c38, 3) => (0xaaad_a7d9_50dc_8a21, pformatter::find_percent),
        (0x802e_0c44, 3) => (0x9e00_63e1_0548_8cc5, pformatter::check_percent),
        (0x802e_0c50, 2) => (0x1cb4_b998_f28b_b4b1, mr_call::<15, 0x802d_c69c>),
        (0x802e_0c58, 4) => (0xaf00_fda5_2204_e728, pformatter::tail_count),
        (0x802e_0c68, 5) => (0x5bbb_4aa6_d3d0_d534, pformatter::write_literal),
        (0x802e_0c7c, 2) => (0xb088_0ca9_239b_5f32, result::<false, 0x802e_1484>),
        (0x802e_0c84, 2) => (0x150d_1aeb_b244_9d43, li_r3_b::<{ u32::MAX }, 0x802e_1488>),
        (0x802e_0c8c, 3) => (0xb526_1ec0_56f6_f7eb, pformatter::prefix_count),
        (0x802e_0c98, 5) => (0x5bbb_4aa6_d3d0_d534, pformatter::write_literal),
        (0x802e_0cac, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802e_0cbc>),
        (0x802e_0cb4, 2) => (0x14f5_a0eb_b230_ef14, li_r3_b::<{ u32::MAX }, 0x802e_1488>),
        (0x802e_0cbc, 4) => (0xc876_c677_b536_3000, pformatter::parse_format),
        (0x802e_0ccc, 5) => (0xd1cd_e4be_12f3_5da7, pformatter::check_spec),
        (0x802e_0ce0, 5) => (0x049d_7002_9cc4_cd67, pformatter::switch_spec),
        (0x802e_0cf4, 3) => (0x9912_eb84_b711_3e49, lbz_cmpli_ne::<0x74, 3, 0x802e_0d14>),
        (0x802e_0d14, 2) => (0xd09f_5ac7_240c_2def, cmpli_r0::<4, false, 0x802e_0d34>),
        (0x802e_0d34, 2) => (0x306c_806d_550e_a8d5, cmpli_r0::<6, false, 0x802e_0d54>),
        (0x802e_0d54, 2) => (0xcfe2_751c_a4df_63c6, cmpli_r0::<7, false, 0x802e_0d70>),
        (0x802e_0d70, 2) => (0xf712_d5ed_2bf1_a547, cmpli_r0::<8, false, 0x802e_0d8c>),
        (0x802e_0d8c, 3) => (0xad7b_3edd_f620_7dbf, pformatter::va_arg_word),
        (0x802e_0d98, 4) => (0xdb00_4293_1efa_b944, pformatter::load_int_arg),
        (0x802e_0dac, 2) => (0x4d30_f041_b3fb_a01c, cmpli_r0::<1, false, 0x802e_0db8>),
        (0x802e_0db8, 2) => (0x534a_9abe_e176_6c0a, cmpli_r0::<4, true, 0x802e_0dc8>),
        (0x802e_0dc0, 2) => (0x306c_2c6d_550e_1a19, cmpli_r0::<6, false, 0x802e_0e0c>),
        (0x802e_0e0c, 12) => (0xc826_5863_258c_0e2f, pformatter::format_int::<0x50>),
        (0x802e_0e3c, 3) => (0x40da_3064_ff7a_d246, pformatter::check_formatted),
        (0x802e_0e48, 2) => (0x8108_be0d_078c_3c75, pformatter::finish_int_len),
        (0x802e_0e50, 3) => (0x9912_eb84_b711_3e49, lbz_cmpli_ne::<0x74, 3, 0x802e_0e70>),
        (0x802e_0e70, 2) => (0xd09f_5ac7_240c_2def, cmpli_r0::<4, false, 0x802e_0e90>),
        (0x802e_0e90, 2) => (0x306c_806d_550e_a8d5, cmpli_r0::<6, false, 0x802e_0eb0>),
        (0x802e_0eb0, 2) => (0xcfe2_751c_a4df_63c6, cmpli_r0::<7, false, 0x802e_0ecc>),
        (0x802e_0ecc, 2) => (0xf712_d5ed_2bf1_a547, cmpli_r0::<8, false, 0x802e_0ee8>),
        (0x802e_0ee8, 3) => (0xadaa_a6dd_f648_9f39, pformatter::va_arg_word),
        (0x802e_0ef4, 4) => (0xdb00_4293_1efa_b944, pformatter::load_int_arg),
        (0x802e_0f08, 2) => (0x4d30_f041_b3fb_a01c, cmpli_r0::<1, false, 0x802e_0f14>),
        (0x802e_0f14, 2) => (0x534a_9abe_e176_6c0a, cmpli_r0::<4, true, 0x802e_0f24>),
        (0x802e_0f1c, 2) => (0x306c_2c6d_550e_1a19, cmpli_r0::<6, false, 0x802e_0f68>),
        (0x802e_0f68, 12) => (0xdf55_bd41_9ea6_fd21, pformatter::format_int::<0x30>),
        (0x802e_0f98, 3) => (0x40e1_9864_ff81_a1ac, pformatter::check_formatted),
        (0x802e_0fa4, 2) => (0x80ff_280d_0784_9c0e, pformatter::finish_int_len),
        (0x802e_108c, 3) => (0x6957_2ab3_962a_6aab, lbz_cmpli_ne::<0x74, 5, 0x802e_10f8>),
        (0x802e_10f8, 3) => (0xada4_dadd_f644_8be7, pformatter::va_arg_word),
        (0x802e_1104, 3) => (0xd144_b45d_40e7_5385, pformatter::load_str_arg),
        (0x802e_1130, 2) => (
            0xcdc7_70ad_77e5_3751,
            cmp_reg_zero::<18, false, 0x802e_113c>,
        ),
        (0x802e_113c, 3) => (
            0x706d_07f3_0cb5_f8e8,
            byte_cmpi_zero::<0x73, true, 0x802e_1170>,
        ),
        (0x802e_1170, 3) => (
            0xc91c_fa7f_f1a6_ca13,
            byte_cmpi_zero::<0x72, true, 0x802e_11a0>,
        ),
        (0x802e_117c, 5) => (0x132c_a264_539d_c52d, pformatter::str_memchr),
        (0x802e_1190, 2) => (0xd76f_4ab6_4e43_8112, result::<true, 0x802e_12dc>),
        (0x802e_11a0, 2) => (0x7cfe_7b85_6a37_9c18, mr_call::<18, 0x802d_c69c>),
        (0x802e_11a8, 2) => (0x18cd_ceed_d95c_b612, pformatter::set_str_len),
        (0x802e_12dc, 4) => (0x12cb_124e_7a31_a00d, pformatter::check_justify),
        (0x802e_12ec, 3) => (0x27c3_21ba_6eee_7b5d, pformatter::check_zero_pad),
        (0x802e_12fc, 5) => (0x2272_3a3c_0211_b7e6, pformatter::store_pad_check_plus),
        (0x802e_1310, 2) => (0xc1f5_7b73_7bba_7ea5, cmpi_r0::<45, true, 0x802e_1320>),
        (0x802e_1318, 2) => (0x767a_e06c_949c_86b3, cmpi_r0::<32, false, 0x802e_135c>),
        (0x802e_135c, 3) => (0xc22c_0fbd_d337_22c2, lbz_cmpli_ne::<0x70, 2, 0x802e_13ec>),
        (0x802e_13ec, 3) => (0xa05b_6ceb_618c_89ec, pformatter::check_width),
        (0x802e_13f8, 2) => (0x85c9_992b_68a6_f6c7, cmp_reg_zero::<19, true, 0x802e_1428>),
        (0x802e_1400, 6) => (0x9812_66d4_fdba_fe41, pformatter::write_formatted),
        (0x802e_1418, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802e_1428>),
        (0x802e_1420, 2) => (0x14f2_4eeb_b22e_2de7, li_r3_b::<{ u32::MAX }, 0x802e_1488>),
        (0x802e_1428, 3) => (
            0x8b54_d231_fdf5_d504,
            byte_cmpi_zero::<0x70, false, 0x802e_1474>,
        ),
        (0x802e_1474, 4) => (0xfacc_c624_cc45_f256, pformatter::next_char::<true>),
        (0x802e_1478, 3) => (0x3342_5fa8_e243_113d, pformatter::next_char::<false>),
        (0x802e_1484, 6) => (0x6be9_5d27_49ce_358a, pformatter::exit::<true>),
        (0x802e_1488, 5) => (0xeb1c_3854_9f26_3db2, pformatter::exit::<false>),
        // __FileWrite, __StringWrite, vprintf, snprintf, sprintf (0x802e_149c..0x802e_18ac)
        (0x802e_149c, 11) => (0xe0d0_8bbb_cd64_2b5e, printf::file_write_enter),
        (0x802e_14c8, 2) => (0x5705_13ab_2d9f_5952, printf::file_write_check),
        (0x802e_14d4, 8) => (0xc1c3_23ae_06be_bdb0, printf::file_write_exit::<true>),
        (0x802e_14d8, 7) => (0x89be_991e_ef30_2753, printf::file_write_exit::<false>),
        (0x802e_14f4, 12) => (0xc050_a484_ff9c_04c0, printf::string_write_enter),
        (0x802e_1524, 5) => (0x1e36_181c_803f_bc67, printf::string_write_copy),
        (0x802e_1538, 10) => (0xfd57_36ce_3c31_8007, printf::string_write_exit),
        (0x802e_1560, 13) => (0x31a9_a770_4e30_e07c, printf::vprintf_enter),
        (0x802e_1594, 2) => (0xe8c5_fab6_5816_f04d, printf::vprintf_check),
        (0x802e_15a4, 7) => (0xb991_f2d4_e33e_fb71, printf::vprintf_call),
        (0x802e_15c0, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x802e_16e8, 10) => (0x55de_3207_2ce3_404f, printf::snprintf_enter),
        (0x802e_1730, 25) => (0x32a7_15a7_b3e5_5571, printf::snprintf_call),
        (0x802e_1794, 2) => (0x49f8_e5c0_80e4_ea86, cmp_reg_zero::<28, true, 0x802e_17bc>),
        (0x802e_179c, 2) => (
            0x1b41_351a_785c_cc24,
            printf::check_term_bounds::<29, 0x802e_17ac>,
        ),
        (0x802e_17a4, 2) => (
            0x0a67_206a_3d03_aecd,
            printf::store_nul_b::<28, 0x802e_17bc>,
        ),
        (0x802e_17bc, 8) => (0x153a_cf98_c2fd_f5ba, pop::<0x90, 28>),
        (0x802e_17dc, 6) => (0xcfd2_f4b5_046b_b87a, printf::sprintf_enter),
        (0x802e_1814, 27) => (0xb879_8527_5f22_9af9, printf::sprintf_call),
        (0x802e_1880, 2) => (0x04b0_d8dd_c207_3a83, cmp_reg_zero::<27, true, 0x802e_189c>),
        (0x802e_1888, 2) => (
            0x2376_1af4_53de_2f4c,
            printf::check_term_bounds::<30, 0x802e_1898>,
        ),
        (0x802e_1890, 2) => (
            0x4288_76c6_068c_fea4,
            printf::store_nul_b::<27, 0x802e_189c>,
        ),
        (0x802e_189c, 5) => (0x2f10_f9ea_1031_1ac2, pop::<0xa0, 27>),
        // strcpy, strncpy, strcmp, strncmp, strchr (0x802e_1938..0x802e_1c3c)
        (0x802e_1938, 5) => (0xd5b7_7c74_e7ea_98da, string::strcpy_align),
        (0x802e_194c, 2) => (0xf08d_09ef_64df_8c21, cmp_reg_zero::<5, true, 0x802e_1990>),
        (0x802e_1990, 8) => (0xc4a5_3615_3403_a761, string::strcpy_word_head),
        (0x802e_19b0, 8) => (0x226f_9fae_83a1_ca69, string::strcpy_word_loop::<true>),
        (0x802e_19b4, 7) => (0x0572_25ad_5c21_12df, string::strcpy_word_loop::<false>),
        (0x802e_19d0, 5) => (0x9b24_3a82_bcd5_4e72, string::strcpy_tail_first),
        (0x802e_19d4, 4) => (0x33d4_43b1_0dd3_fcff, string::strcpy_tail),
        (0x802e_19e4, 4) => (
            0xeba2_2196_896f_cf2d,
            string::copy_byte_loop::<7, 0x802e_19e4>,
        ),
        (0x802e_19f8, 4) => (0x327b_aa76_5ebc_30d0, string::strncpy_setup),
        (0x802e_1a08, 4) => (
            0x7b7d_a0ef_28f0_7095,
            string::copy_byte_loop::<6, 0x802e_1a30>,
        ),
        (0x802e_1a18, 2) => (0xb271_6591_9182_ed8d, string::strncpy_zero_init),
        (0x802e_1a20, 3) => (0xdc83_1211_8805_b950, string::strncpy_zero_step),
        (0x802e_1a24, 2) => (0xffb1_fddd_b883_1291, string::dec_loop::<5, 0x802e_1a20>),
        (0x802e_1a30, 2) => (0xffb1_d9dd_b882_d565, string::dec_loop::<5, 0x802e_1a08>),
        (0x802e_1a3c, 5) => (0x2fc5_8efd_a87e_43e5, string::strcat_scan::<true>),
        (0x802e_1a44, 3) => (0xe3a2_4b2d_e420_9774, string::strcat_scan::<false>),
        (0x802e_1a50, 5) => (0xbbf0_35b7_a4fc_65b2, string::strcat_append),
        (0x802e_1a54, 4) => (
            0x007f_6021_edf2_5273,
            string::copy_byte_loop::<5, 0x802e_1a54>,
        ),
        (0x802e_1ab4, 4) => (0x7eb5_6117_9c83_7c7c, string::strcmp_byte_at),
        (0x802e_1ac4, 2) => (0x8259_8c53_41aa_9915, string::ret_r0),
        (0x802e_1acc, 4) => (0x76ac_5aed_024d_635d, string::strcmp_align),
        (0x802e_1adc, 2) => (0x74c3_ce2e_201f_dc10, cmp_reg_zero::<6, true, 0x802e_1b38>),
        (0x802e_1ae4, 2) => (0x2dec_25e6_fb09_53c0, cmp_reg_zero::<5, false, 0x802e_1af4>),
        (0x802e_1af4, 4) => (0x8260_d453_69db_10bb, string::strcmp_align_count),
        (0x802e_1b04, 4) => (0x4e2d_01c1_faa1_4e2c, string::strcmp_byte_inc),
        (0x802e_1b1c, 2) => (0x2dec_25e6_fb09_53c0, cmp_reg_zero::<5, false, 0x802e_1b2c>),
        (0x802e_1b30, 11) => (0x7538_26fd_58c5_66cc, string::strcmp_word_head::<true>),
        (0x802e_1b38, 9) => (0xe464_a157_b86b_9cd9, string::strcmp_word_head::<false>),
        (0x802e_1b60, 6) => (0xad49_1ff3_1ef3_e2ba, string::strcmp_word_step),
        (0x802e_1b78, 2) => (0x4850_6c58_2ed1_5874, string::strcmp_word_eq),
        (0x802e_1b80, 4) => (0x7eb5_6117_9c83_7c7c, string::strcmp_byte_at),
        (0x802e_1b90, 2) => (0x8259_8c53_41aa_9915, string::ret_r0),
        (0x802e_1b98, 2) => (0x2dec_25e6_fb09_53c0, cmp_reg_zero::<5, false, 0x802e_1ba8>),
        (0x802e_1ba0, 2) => (0x70c5_385f_517c_34d3, li_r3_zero_blr),
        (0x802e_1ba8, 4) => (0x4e2d_01c1_faa1_4e2c, string::strcmp_byte_inc),
        (0x802e_1bb8, 2) => (0x8259_8c53_41aa_9915, string::ret_r0),
        (0x802e_1bc0, 2) => (0x2dce_7fe6_faf0_ef1f, cmp_reg_zero::<5, false, 0x802e_1ba8>),
        (0x802e_1bc8, 2) => (0x70c5_385f_517c_34d3, li_r3_zero_blr),
        (0x802e_1bd0, 4) => (0xffe6_105d_8da3_bb0c, string::strncmp_setup),
        (0x802e_1be0, 4) => (0xd89c_5f15_fec8_20e3, string::strncmp_step),
        (0x802e_1bf0, 2) => (0xceb3_a119_cda9_8854, string::strncmp_diff_ret),
        (0x802e_1bf8, 2) => (0x609f_fb3f_c2f8_26e2, cmp_reg_zero::<0, true, 0x802e_1c08>),
        (0x802e_1c00, 2) => (0x967a_4e61_d89f_9ae4, string::dec_loop::<6, 0x802e_1be0>),
        (0x802e_1c08, 2) => (0x70c5_385f_517c_34d3, li_r3_zero_blr),
        (0x802e_1c10, 3) => (0x8a7d_3cfd_ad8a_fc3e, string::strchr_setup),
        (0x802e_1c1c, 2) => (0x7c10_b6d6_eee0_c74e, string::strchr_match),
        (0x802e_1c24, 3) => (0x1a87_65b7_ed8a_ab16, string::strchr_step),
        (0x802e_1c30, 2) => (0xe0b5_2f1e_6a21_050a, string::strchr_nul_ret),
        (0x802e_1c38, 2) => (0x70c5_385f_517c_34d3, li_r3_zero_blr),
        // wcsncpy and wcscmp use Wii 16-bit code units.
        (0x802e_4454, 4) => (0x9ae5_8ca5_8ffc_6230, string::wide_setup),
        (0x802e_4464, 4) => (0xd9b8_22ac_eb47_420d, string::wide_copy),
        (0x802e_4474, 2) => (0xb271_6591_9182_ed8d, string::wide_zero),
        (0x802e_447c, 3) => (0x330f_da4a_dfa8_5169, string::wide_pad),
        (0x802e_4480, 2) => (0xffb1_fddd_b883_1291, string::dec_loop::<5, 0x802e_447c>),
        (0x802e_448c, 2) => (0xffb1_d9dd_b882_d565, string::dec_loop::<5, 0x802e_4464>),
        (0x802e_4498, 3) => (0x3d4e_1d6e_df41_0240, string::wide_compare),
        (0x802e_44a4, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802e_44b4>),
        (0x802e_44ac, 2) => (0x70c5_385f_517c_34d3, li_r3_zero_blr),
        (0x802e_44b4, 4) => (0xa1f8_acb8_6df5_bbbf, string::wide_pair),
        (0x802e_44c4, 2) => (0x6898_495e_7967_fa4f, string::wide_diff),
        // fwide and __write_console (0x802e_44f8..0x802e_463c)
        (0x802e_44f8, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x802e_450c>),
        (0x802e_4500, 3) => (0x9246_43ae_862e_05f0, console::fwide_kind),
        (0x802e_4514, 2) => (0x752e_fcb7_6644_a540, console::fwide_orient),
        (0x802e_451c, 2) => (0xce17_60ef_9cb8_2b38, cmpi_r0::<2, true, 0x802e_455c>),
        (0x802e_4524, 2) => (0x400b_73ff_bf34_a5b9, cmpi_r0::<1, true, 0x802e_4564>),
        (0x802e_4530, 2) => (0xfe92_3046_36e7_058e, console::fwide_mode_le),
        (0x802e_454c, 4) => (0x5d4a_694e_a58d_ce48, console::fwide_set_narrow),
        (0x802e_4564, 3) => (0x46ee_7e9f_865a_40b7, console::fwide_ret_neg1),
        (0x802e_4568, 2) => (0x13e3_44af_1c5e_06f5, console::fwide_ret_r4),
        (0x802e_4570, 12) => (0x6aa8_7feb_8479_ce2b, console::write_console_enter),
        (0x802e_45a0, 2) => (0x415f_1f13_f66c_5c58, console::write_console_flag),
        (0x802e_45a8, 4) => (0x5f0a_e89a_2662_8289, console::write_console_init_flag),
        (0x802e_45b8, 3) => (0x5b3b_1d1e_812c_8e78, console::write_console_init_uart),
        (0x802e_45c4, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802e_45d4>),
        (0x802e_45d4, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x802e_45e4>),
        (0x802e_45dc, 2) => (0xfb73_491c_d9b9_86f2, li_r3_b::<1, 0x802e_4620>),
        (0x802e_4620, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn cmp_reg_zero<const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}

fn cmpi_r0<const IMM: i32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&IMM), (v == IMM) == EQ, TARGET, 8)
}

fn cmpli_r0<const IMM: u32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[0];
    branch(c, v.cmp(&IMM), (v == IMM) == EQ, TARGET, 8)
}

fn li_r3_b<const VAL: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VAL;
    Some(TARGET)
}

fn li_r3_zero_blr(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(c.lr & !3)
}

fn mr_call<const SRC: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    call(c, TARGET, c.pc + 8)
}

fn byte_cmpi_zero<const OFF: u32, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, c.gpr[1].wrapping_add(OFF))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), (v == 0) == ZERO, TARGET, 12)
}

fn lbz_cmpli_ne<const OFF: u32, const IMM: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, c.gpr[1].wrapping_add(OFF))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&IMM), v != IMM, TARGET, 12)
}
