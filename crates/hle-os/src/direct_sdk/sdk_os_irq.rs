//! Checked E1 OS font loading, interrupt control/masking/dispatch and REL
//! relocation blocks (`0x801b_0170..0x801b_1c30`).

use super::transport::{enter, finish, leave};
use super::{fingerprint, pop, result, Cpu, Mem, Native};

mod control;
mod dispatch;
mod font;
mod mask;
mod relocate;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // Font ROM reading & encoding checks (21 blocks)
        (0x801b_0170, 5) => (0xcfaa_f906_e73f_caa6, enter::<0x30, 0x802d_cd6c>),
        (0x801b_0184, 5) => (0x5aa8_559e_053a_c862, font::read_args),
        (0x801b_01f0, 5) => (0x7bf3_3c86_a33b_15fd, font::setup_rom),
        (0x801b_0204, 3) => (0x4046_7fda_8fbf_306d, font::chunk_size),
        (0x801b_0210, 6) => (0xb306_6e59_c80c_e927, font::read_chunk::<true>),
        (0x801b_0214, 5) => (0x749f_0b37_1daf_a8f8, font::read_chunk::<false>),
        (0x801b_0228, 2) => (0xd86a_a2b6_4f18_edc0, result::<true, 0x801b_0218>),
        (0x801b_0230, 4) => (0x4ace_b411_eaa2_1762, font::next_chunk::<true>),
        (0x801b_0238, 2) => (0x0c55_55dd_c612_10e9, font::next_chunk::<false>),
        (0x801b_0240, 3) => (0x07a5_388b_3df9_189c, font::check_magic),
        (0x801b_026c, 3) => (0x21ab_24f1_57c4_bb8d, font::clear_size),
        (0x801b_0278, 2) => (0x0574_ae72_71e4_2718, font::return_zero::<0x801b_0468>),
        (0x801b_0468, 2) => (0x8d2c_d7aa_dd37_a733, leave::<0x30, 0x802d_cdb8>),
        (0x801b_0470, 4) => (0xc36b_dfc5_aa92_96ba, finish::<0x30>),
        (0x801b_0d60, 8) => (0x957e_2113_e838_e3be, font::load_encoding),
        (0x801b_0dc0, 4) => (0x1e42_0daa_f460_236e, font::check_encoding),
        (0x801b_0dd0, 2) => (0x220e_d942_d767_c06a, font::is_ansi),
        (0x801b_0de4, 5) => (0xdd47_181b_dc36_d927, font::load_ansi),
        (0x801b_0df8, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801b_0e08>),
        (0x801b_0e00, 2) => (0x0574_7272_71e3_c124, font::return_zero::<0x801b_0f2c>),
        (0x801b_0f2c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),

        // OS interrupt enable/disable/restore, handler table & init (15 blocks)
        (0x801b_1140, 5) => (0x048e_9e3d_231e_7b0a, control::msr_ee::<false>),
        (0x801b_1160, 5) => (0xe8e5_e8e3_8736_37f0, control::msr_ee::<true>),
        (0x801b_1180, 3) => (0xa739_d342_f09d_37f1, control::restore_check),
        (0x801b_118c, 2) => (0xa0c9_f812_ab6e_36ee, control::restore_set),
        (0x801b_1194, 4) => (0x8693_4a7f_a347_906f, control::restore_apply::<true>),
        (0x801b_1198, 3) => (0x38de_5f65_7ed9_5062, control::restore_apply::<false>),
        (0x801b_11b0, 5) => (0x4317_29c1_79a0_6227, control::set_handler),
        (0x801b_11e0, 12) => (0x240f_a160_7372_9798, control::init_enter),
        (0x801b_1210, 11) => (0xa1f2_084f_5e71_175b, control::init_hw),
        (0x801b_123c, 9) => (0x9f49_3979_ad95_1d68, control::init_masks),
        (0x801b_1260, 2) => (0xec68_9a47_0bb2_a5de, control::init_apply_mask),
        (0x801b_1268, 2) => (0xad46_fea9_20d7_3aa5, result::<false, 0x801b_1260>),
        (0x801b_1270, 2) => (0x7c07_dd42_767a_5722, control::init_restore),
        (0x801b_1278, 4) => (0xf131_41ef_9b88_2c68, control::init_exception),
        (0x801b_1288, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),

        // SetInterruptMask, OSMaskInterrupts, OSUnmaskInterrupts (62 blocks)
        (0x801b_12b0, 3) => (0x0b22_94f0_a047_2d81, mask::select_group),
        (0x801b_12bc, 2) => (0xc617_e493_ad74_db6a, mask::cmp_r0_eq::<8, 0x801b_138c>),
        (0x801b_12c8, 2) => (0x1553_dec7_874b_5292, mask::cmp_r0_ge::<5, 0x801b_134c>),
        (0x801b_12d0, 2) => (0x98c2_9d4c_f75c_6f21, mask::cmp_r0_ge::<0, 0x801b_12fc>),
        (0x801b_12dc, 2) => (0xad86_f4c5_6705_0d86, mask::cmp_r0_ge::<17, 0x801b_12f0>),
        (0x801b_12e4, 2) => (0x0d96_3ba0_444c_3405, mask::cmp_r0_ge::<15, 0x801b_1440>),
        (0x801b_12f0, 2) => (0x7c23_9d8e_a187_9a51, mask::cmp_r0_ret),
        (0x801b_12fc, 3) => (0xb110_4f17_fc36_8598, mask::test_init::<0, 0>),
        (0x801b_130c, 2) => (0x976e_d003_9083_3aa6, mask::test_bit::<1, 0>),
        (0x801b_1318, 2) => (0xebae_6c5e_30e6_7a8c, mask::test_bit::<2, 0>),
        (0x801b_1324, 2) => (0xcbe7_c33e_db2e_bf32, mask::test_bit::<3, 0>),
        (0x801b_1330, 2) => (0x0d04_b595_fe51_8b51, mask::test_bit::<4, 0>),
        (0x801b_1338, 5) => (
            0xba2a_f185_d9c3_1362,
            mask::write_half::<0x10, 0xcc00_401c, 0x07ff_ffff>,
        ),
        (0x801b_133c, 4) => (
            0x678d_621e_41af_4721,
            mask::write_half::<0, 0xcc00_401c, 0x07ff_ffff>,
        ),
        (0x801b_134c, 5) => (0xe81b_4771_1652_e692, mask::dsp_begin),
        (0x801b_1360, 3) => (0x3589_c7aa_c81d_9512, mask::test_bit::<6, 0x10>),
        (0x801b_1364, 2) => (0x3e02_dbae_9e21_59dd, mask::test_bit::<6, 0>),
        (0x801b_1370, 2) => (0x6230_e734_2e68_a7b7, mask::test_bit::<7, 0>),
        (0x801b_1378, 5) => (
            0x0fc2_e0ef_c8e4_4fe8,
            mask::write_half::<0x100, 0xcc00_500a, 0xf8ff_ffff>,
        ),
        (0x801b_137c, 4) => (
            0xdd95_8b48_50b5_e51e,
            mask::write_half::<0, 0xcc00_500a, 0xf8ff_ffff>,
        ),
        (0x801b_138c, 6) => (0x5998_d342_48d5_cd5e, mask::ai_begin),
        (0x801b_13a8, 4) => (
            0x854f_575f_053c_827b,
            mask::write_word::<0, 0xcd00_6c00, 0xff7f_ffff>,
        ),
        (0x801b_13b8, 6) => (
            0xd250_008e_800b_b68e,
            mask::exi_begin::<9, 0xcd00_6800, 0xffff_d3f0>,
        ),
        (0x801b_13d4, 2) => (0x4152_8de9_44cb_260a, mask::test_bit::<10, 0>),
        (0x801b_13e0, 2) => (0xb876_9978_a50f_c9e4, mask::test_bit::<11, 0>),
        (0x801b_13ec, 4) => (
            0x0c21_0645_76a2_16d0,
            mask::write_word::<0, 0xcd00_6800, 0xff8f_ffff>,
        ),
        (0x801b_13fc, 6) => (
            0x036d_2c4f_cda1_0ecd,
            mask::exi_begin::<12, 0xcd00_6814, 0xffff_f3f0>,
        ),
        (0x801b_1418, 2) => (0x4cf5_b4f2_f066_2ced, mask::test_bit::<13, 0>),
        (0x801b_1424, 2) => (0xe1a2_a6e6_1977_30bb, mask::test_bit::<14, 0>),
        (0x801b_1430, 4) => (
            0x3835_12bb_da43_fd56,
            mask::write_word::<0, 0xcd00_6814, 0xfff1_ffff>,
        ),
        (0x801b_1440, 5) => (0xf772_edee_5d7d_12ba, mask::exi2_begin),
        (0x801b_1458, 2) => (0xc4bf_76e8_1232_e574, mask::test_bit::<16, 0>),
        (0x801b_1464, 4) => (
            0xce2d_52df_e138_77ab,
            mask::write_word::<0, 0xcd00_6828, 0xfffe_7fff>,
        ),
        (0x801b_1474, 3) => (0x5ab5_7bcc_9465_8362, mask::test_init::<17, 0xf0>),
        (0x801b_1480, 3) => (0xd86b_5cc6_cac5_67b2, mask::test_bit::<20, 0x800>),
        (0x801b_1484, 2) => (0xdd7e_d284_4fda_c415, mask::test_bit::<20, 0>),
        (0x801b_148c, 3) => (0xdd2c_bb81_798d_c4dc, mask::test_bit::<21, 0x8>),
        (0x801b_1490, 2) => (0x0299_734d_6fd5_ee6f, mask::test_bit::<21, 0>),
        (0x801b_149c, 2) => (0x04de_d6ed_e774_0389, mask::test_bit::<22, 0>),
        (0x801b_14a8, 2) => (0x24a5_800d_3d2b_bee3, mask::test_bit::<23, 0>),
        (0x801b_14b4, 2) => (0x3d1d_8781_9db0_a752, mask::test_bit::<24, 0>),
        (0x801b_14bc, 3) => (0x30a9_fbf6_f571_ba9a, mask::test_bit::<25, 0x100>),
        (0x801b_14c0, 2) => (0xb613_2c70_f08b_6f2c, mask::test_bit::<25, 0>),
        (0x801b_14cc, 2) => (0x37e8_592a_901e_52e8, mask::test_bit::<18, 0>),
        (0x801b_14d4, 3) => (0x6437_6a23_e87c_17fb, mask::test_bit::<19, 0x200>),
        (0x801b_14d8, 2) => (0x1821_b00b_3a66_978e, mask::test_bit::<19, 0>),
        (0x801b_14e0, 3) => (0x127e_a201_28bf_5d55, mask::test_bit::<26, 0x400>),
        (0x801b_14e4, 2) => (0xbb02_8be6_4d4b_3bc6, mask::test_bit::<26, 0>),
        (0x801b_14f0, 2) => (0x86ee_30df_7023_59a0, mask::test_bit::<27, 0>),
        (0x801b_14f8, 5) => (
            0x7740_2610_ec1c_fafe,
            mask::write_word::<0x4000, 0xcc00_3004, 0xffff_800f>,
        ),
        (0x801b_14fc, 4) => (
            0xc9f1_e20a_dadc_f9c1,
            mask::write_word::<0, 0xcc00_3004, 0xffff_800f>,
        ),
        (0x801b_1510, 8) => (0x74f1_b364_0a2c_32c5, mask::mask_enter),
        (0x801b_1530, 10) => (0x03ae_33e4_0913_acc6, mask::update_mask::<true>),
        (0x801b_1560, 2) => (0xad46_fea9_20d7_3aa5, result::<false, 0x801b_1558>),
        (0x801b_1568, 2) => (0x6868_f228_e8a5_9cc9, mask::mask_restore),
        (0x801b_1570, 8) => (0x00dd_ed31_9938_4a73, mask::mask_leave),
        (0x801b_1590, 8) => (0x74e1_3364_0a1e_9912, mask::mask_enter),
        (0x801b_15b0, 10) => (0x2497_5d39_e7d4_4f69, mask::update_mask::<false>),
        (0x801b_15d8, 2) => (0x9654_12a0_376c_d594, mask::unmask_apply),
        (0x801b_15e0, 2) => (0xad46_fea9_20d7_3aa5, result::<false, 0x801b_15d8>),
        (0x801b_15e8, 2) => (0x6872_8228_e8ad_32fe, mask::mask_restore),
        (0x801b_15f0, 8) => (0x00dd_ed31_9938_4a73, mask::mask_leave),

        // __OSDispatchInterrupt residual blocks & ExternalInterruptHandler (7 blocks)
        (0x801b_1610, 12) => (0x369e_d6e6_b661_91ea, dispatch::enter),
        (0x801b_16a8, 4) => (0x9e27_bf6a_336a_5af0, dispatch::dsp_status),
        (0x801b_1854, 2) => (0x5248_534e_e230_99f1, dispatch::record_irq),
        (0x801b_185c, 5) => (0x8068_1f6d_be3a_4ebd, dispatch::record_time),
        (0x801b_1870, 5) => (0x4d71_bf0b_85fa_8916, dispatch::invoke_handler),
        (0x801b_188c, 2) => (0x67ae_9a28_e807_c710, dispatch::load_context),
        (0x801b_18c0, 20) => (0xdfc2_866a_9e3d_7bdb, dispatch::external_handler),

        // OSSetStringTable & Relocate (37 blocks)
        (0x801b_1950, 3) => (0xc619_0d79_2106_26cb, relocate::set_string_table),
        (0x801b_1960, 5) => (0xd0d5_0106_e83c_2026, enter::<0x30, 0x802d_cd64>),
        (0x801b_1974, 4) => (0xf6ba_4760_dd14_53fc, relocate::check_lhs),
        (0x801b_1984, 2) => (0x297f_86e5_b316_45fb, relocate::load_lhs_id),
        (0x801b_198c, 10) => (0xc3a5_7e6b_8049_f84f, relocate::init_imp_loop::<true>),
        (0x801b_1990, 9) => (0xd22d_c148_a779_656c, relocate::init_imp_loop::<false>),
        (0x801b_19b4, 4) => (0xdead_3b15_fa1f_d7aa, relocate::check_imp::<true>),
        (0x801b_19b8, 3) => (0x7531_e815_5211_413a, relocate::check_imp::<false>),
        (0x801b_19c4, 2) => (0x7330_2f53_fa33_0b1b, relocate::next_imp),
        (0x801b_19d4, 3) => (0x67e1_a9c7_a76a_608a, relocate::call_hook::<0x801b_1930>),
        (0x801b_19e0, 4) => (0x5059_688e_55cc_1556, relocate::enter_rel_loop),
        (0x801b_19f0, 4) => (0x26cf_a4a4_fd26_5410, relocate::advance_target),
        (0x801b_1a00, 6) => (0x1c6b_813c_369d_3aaa, relocate::load_section),
        (0x801b_1a18, 3) => (
            0x6a01_98c1_f4e2_6828,
            relocate::check_kind_eq::<true, 6, 0x801b_1ae4>,
        ),
        (0x801b_1a1c, 2) => (
            0x072a_ea6a_06cb_6610,
            relocate::check_kind_eq::<false, 6, 0x801b_1ae4>,
        ),
        (0x801b_1a28, 2) => (
            0x3c90_4ee8_e12a_89f0,
            relocate::check_kind_eq::<false, 2, 0x801b_1a94>,
        ),
        (0x801b_1a34, 2) => (
            0x2211_db42_d769_f9a7,
            relocate::check_kind_eq::<false, 0, 0x801b_1bc4>,
        ),
        (0x801b_1a44, 2) => (
            0x45d8_6493_fa2b_94a6,
            relocate::check_kind_eq::<false, 4, 0x801b_1ac0>,
        ),
        (0x801b_1a54, 2) => (
            0xe595_22d8_b522_d95c,
            relocate::check_kind_eq::<false, 201, 0x801b_1bc4>,
        ),
        (0x801b_1a60, 2) => (
            0x4b82_0841_b3a3_e4e8,
            relocate::check_kind_eq::<false, 10, 0x801b_1b1c>,
        ),
        (0x801b_1a78, 2) => (0xc1c1_b2ab_5d61_4879, relocate::check_kind_ge),
        (0x801b_1a84, 4) => (0x1c7b_8d4c_521c_d131, relocate::apply_addr32),
        (0x801b_1ac0, 4) => (0xf926_6898_cae0_63fc, relocate::apply_addr16_lo),
        (0x801b_1ae4, 7) => (0x12b7_b2ab_7e46_8975, relocate::apply_addr16_ha),
        (0x801b_1b1c, 8) => (0xf369_4704_4893_9562, relocate::apply_rel24),
        (0x801b_1b5c, 8) => (0xbd83_f6bc_db8c_0e95, relocate::select_section),
        (0x801b_1b7c, 5) => (0x02c8_5254_03f3_4c59, relocate::flush_section),
        (0x801b_1b90, 3) => (0x1ffc_8852_a165_241b, relocate::invalidate_section),
        (0x801b_1b9c, 3) => (0xfe35_f503_482e_d265, relocate::check_exec),
        (0x801b_1ba8, 2) => (0x2186_c06e_93f6_0eff, relocate::mark_exec::<true>),
        (0x801b_1bb0, 2) => (0x7b34_e252_92ec_8e86, relocate::mark_exec::<false>),
        (0x801b_1bc4, 4) => (0x1feb_ba71_f1c4_bff9, relocate::next_rel::<true>),
        (0x801b_1bc8, 3) => (0x6f95_d518_0b11_798c, relocate::next_rel::<false>),
        (0x801b_1bd4, 2) => (0x1dca_8616_d89f_3e25, relocate::check_tail_flush),
        (0x801b_1bfc, 3) => (0x67e8_7dc7_a770_3474, relocate::call_hook::<0x801b_1940>),
        (0x801b_1c08, 3) => (0x502c_afd6_2a3c_8e9c, relocate::leave_ok),
        (0x801b_1c14, 4) => (0xc36b_dfc5_aa92_96ba, finish::<0x30>),

        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}
