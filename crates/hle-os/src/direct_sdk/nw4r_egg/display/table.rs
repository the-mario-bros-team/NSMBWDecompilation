//! E1 display block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // scale_bus_clock_802bb000
        (0x802b_b000, 11) => (0x92ad_f128_05bd_f615, display::scale_bus_clock),
        // ct
        (0x802b_b030, 27) => (0x2705_2699_25b2_2bea, display::construct),
        (0x802b_b09c, 6) => (
            0xb905_deea_7b48_602c,
            shared::inspect_call_5::<30, 8, 3, 30, 4, 31>,
        ),
        (0x802b_b0b4, 10) => (0xf3db_cb12_691d_4425, display::construct_2),
        // set_color
        (0x802b_b0f0, 7) => (0x33aa_430a_8e8d_ec76, display::set_color),
        // set_status
        (0x802b_b110, 2) => (
            0xf5e8_c146_31ff_1b47,
            shared::test_branch_16::<4, 0x802b_b12c>,
        ),
        (0x802b_b12c, 2) => (0x664f_baaa_da12_7108, display::set_status),
        (0x802b_b134, 5) => (0x2a9c_195d_9e90_9205, display::set_status_2),
        // step_fade_state_802bb1b0
        (0x802b_b1b0, 4) => (
            0x52bc_92e1_c3aa_7a45,
            display::step_fade_state::<3, 4, 6, 0x802b_b1cc>,
        ),
        (0x802b_b1c0, 3) => (0xbf5f_1800_48e9_ec89, display::step_fade_state_2),
        (0x802b_b28c, 2) => (0xc7c4_8fc2_1a5c_00e5, shared::setup_return_3::<6>),
        // emit_quad_corners_802bb2a0
        (0x802b_b2a0, 13) => (0x326b_0a41_5857_4bdc, display::emit_quad_corners),
        (0x802b_b514, 10) => (
            0x7316_165f_b02d_c692,
            shared::inspect_return::<164, 144, 140, 136, 132, 128, 160>,
        ),
        // pump_state_and_wait_802bb660
        (0x802b_b660, 11) => (0x274a_bd97_6df0_b39b, display::pump_state_and_wait),
        (0x802b_b690, 3) => (0x1d44_5dad_fa59_a46b, display::pump_state_and_wait_2),
        (0x802b_b69c, 2) => (
            0xbd76_50a5_0915_225c,
            shared::setup_call_4::<31, 96, 3, 0x801b_5c90>,
        ),
        (0x802b_b6a4, 6) => (0xda68_f710_61db_fda1, display::pump_state_and_wait_3),
        (0x802b_b6bc, 3) => (
            0x0b34_f5ae_f089_fb85,
            display::pump_state_and_wait_4::<0x802b_b6e8>,
        ),
        (0x802b_b6e8, 4) => (
            0xad59_12d7_2a07_b262,
            display::step_fade_state::<31, 152, 30, 0x802b_b734>,
        ),
        (0x802b_b734, 5) => (0x110e_bcbc_688f_5f12, shared::inspect_call_12::<20>),
        (0x802b_b748, 5) => (0xb228_3c43_7641_d22e, display::pump_state_and_wait_5),
        (0x802b_b75c, 5) => (0x110e_bcbc_688f_5f12, shared::inspect_call_12::<20>),
        (0x802b_b770, 3) => (
            0x2275_7050_34fb_cc36,
            shared::inspect_branch_13::<3, 4, 0, 0x802b_b784>,
        ),
        (0x802b_b784, 2) => (
            0xf5dc_c27b_c6bf_f0b0,
            shared::test_branch::<30, 0x802b_b7a8>,
        ),
        (0x802b_b7a8, 2) => (0x69c3_a53d_6941_5562, resume::<31, 0x802b_aed0>),
        (0x802b_b7b0, 3) => (
            0xc236_67c6_8ecc_16b9,
            shared::inspect_branch_22::<31, 152, 0x802b_b7c4>,
        ),
        (0x802b_b7c4, 8) => (0xfd45_3232_1e31_66e9, display::pump_state_and_wait_6),
        (0x802b_b7e4, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // set_flag_bit20_802bb800
        (0x802b_b800, 3) => (0x58b8_57d7_a78f_9707, display::set_flag_bit20),
        // update_flag_bits_802bb820
        (0x802b_b820, 3) => (0x6bd7_db1f_9567_a0b1, display::update_flag_bits),
        // pre_vretrace
        (0x802b_b840, 7) => (
            0x2229_b8b9_0df2_8b8e,
            shared::store_call_7::<31, 0x801b_5fa0>,
        ),
        (0x802b_b85c, 4) => (0x3b02_d9f4_ae96_d8db, display::pre_vretrace),
        (0x802b_b86c, 8) => (0xe921_4dc1_17a6_c883, display::pre_vretrace_2),
        (0x802b_b88c, 8) => (0x265e_22e3_8856_0c82, display::pre_vretrace_3),
        (0x802b_b8ac, 3) => (
            0x6359_1500_b11d_d522,
            shared::inspect_branch_14::<31, 172, 0x802b_b8c0>,
        ),
        (0x802b_b8b8, 4) => (0x61af_0796_297a_a69b, display::pre_vretrace_4),
        (0x802b_b8c0, 2) => (
            0xbd74_18a5_0914_405d,
            shared::setup_call_4::<31, 96, 3, 0x801b_5d80>,
        ),
        (0x802b_b8c8, 3) => (
            0x03a1_2510_c02b_8710,
            shared::inspect_branch_27::<31, 9, 0x802b_b984>,
        ),
        (0x802b_b8d8, 5) => (0x5fe8_7e3a_d120_5b01, display::pre_vretrace_5),
        (0x802b_b8ec, 3) => (0xed77_cda0_72a8_f95e, display::pre_vretrace_6),
        (0x802b_b8f8, 5) => (0x5a92_adb6_5794_49b6, shared::inspect_call_12::<8>),
        (0x802b_b90c, 6) => (0x9f92_fd9e_f6db_8d47, display::pre_vretrace_7),
        (0x802b_b924, 3) => (
            0xf379_c46a_f26b_c72f,
            shared::inspect_branch_25::<4, 0x802b_b940>,
        ),
        (0x802b_b940, 11) => (0x9870_2a4c_6f22_c7b2, display::pre_vretrace_8),
        (0x802b_b958, 5) => (0x110e_bcbc_688f_5f12, shared::inspect_call_12::<20>),
        (0x802b_b974, 10) => (0x125b_7dcd_d6a4_98f2, display::pre_vretrace_9),
        // clear_efb
        (0x802b_ba30, 5) => (0xf40c_9e88_b8d0_459a, enter::<128, 0x802d_cd68>),
        (0x802b_ba44, 21) => (0xb893_0b58_f20c_4acb, display::clear_efb),
        (0x802b_ba98, 10) => (
            0x6d9a_3965_aaa6_1cb2,
            shared::setup_call_23::<0x3f38, 0x38b8>,
        ),
        (0x802b_bac0, 13) => (0x86b2_cde2_0046_a6e2, display::clear_efb_2),
        (0x802b_baf4, 3) => (
            0x4ec9_dc45_ae3f_f65c,
            shared::setup_call_19::<1, 16, 4, 0x801c_9840>,
        ),
        (0x802b_bb00, 12) => (0x2b37_3607_f814_e38e, display::clear_efb_3),
        (0x802b_bb30, 5) => (0xdb42_c813_324b_532d, display::clear_efb_4),
        (0x802b_bb44, 4) => (0x7386_d6ae_0476_bd36, display::clear_efb_5),
        (0x802b_bb54, 2) => (
            0x87a9_5576_2f8d_6056,
            shared::setup_call_14::<3, 0x801c_9a60>,
        ),
        (0x802b_bb60, 3) => (0x66b3_f732_d1d0_faf5, display::clear_efb_6),
        (0x802b_bb6c, 3) => (0xa2ac_dd2e_62c2_169d, display::clear_efb_7),
        (0x802b_bb78, 6) => (0xfd2b_ccce_cea4_4211, display::clear_efb_8),
        (0x802b_bb90, 6) => (0x7b4b_bd1e_2623_3de8, display::clear_efb_9),
        (0x802b_bba8, 2) => (
            0x87df_d176_2fbb_c27a,
            shared::setup_call_14::<3, 0x801c_6ac0>,
        ),
        (0x802b_bbb0, 8) => (0x268a_0383_2ecd_60f8, display::clear_efb_10),
        (0x802b_bbd0, 8) => (0xf150_c280_07ce_a1db, display::clear_efb_11),
        (0x802b_bbf0, 2) => (
            0x5370_8410_8870_0f98,
            shared::setup_call_24::<3, 0x801c_4a20>,
        ),
        (0x802b_bbf8, 7) => (0x38ca_2017_0185_8747, display::clear_efb_12),
        (0x802b_bc14, 3) => (0x5f9b_1d08_255c_7edc, display::clear_efb_13),
        (0x802b_bc20, 2) => (
            0x528f_8810_87b0_53f6,
            shared::setup_call_24::<3, 0x801c_88f0>,
        ),
        (0x802b_bc28, 5) => (0x4373_842e_55ab_d397, display::clear_efb_14),
        (0x802b_bc3c, 5) => (0x27a8_8af9_c280_d4ff, display::clear_efb_15),
        (0x802b_bc50, 6) => (0x4372_15fe_0b59_022c, display::clear_efb_16),
        (0x802b_bc68, 7) => (0x3cd9_6f9e_3081_dca1, display::clear_efb_17::<0x801c_8370>),
        (0x802b_bc84, 6) => (0x040b_5dbc_b58a_3a31, display::clear_efb_18),
        (0x802b_bc9c, 7) => (0x3cdd_079e_3085_14c0, display::clear_efb_17::<0x801c_83d0>),
        (0x802b_bcb8, 6) => (0xbec2_0afd_ad42_1aff, display::clear_efb_19),
        (0x802b_bcd0, 4) => (0x074f_581f_29c2_476f, display::clear_efb_20),
        (0x802b_bce0, 2) => (
            0x87a1_d576_2f86_6828,
            shared::setup_call_14::<3, 0x801c_8eb0>,
        ),
        (0x802b_bce8, 5) => (0xd48f_4440_7223_5e32, display::clear_efb_21),
        (0x802b_bcfc, 2) => (
            0x52d0_a810_87e8_214b,
            shared::setup_call_24::<3, 0x801c_8e40>,
        ),
        (0x802b_bd04, 3) => (0x778f_d721_607a_ea07, display::clear_efb_22),
        (0x802b_bd10, 4) => (0x6b28_7758_90db_3dd1, display::clear_efb_23),
        (0x802b_bd20, 2) => (
            0x28bd_cb8e_6fd2_ff08,
            shared::setup_call_8::<3, 0x801c_5860>,
        ),
        (0x802b_bd28, 4) => (0xb112_4406_08fd_e371, shared::setup_call_25),
        (0x802b_bd38, 25) => (0x9861_7fa9_2d64_1850, display::emit_clear_quad),
        (0x802b_bd9c, 2) => (
            0x52d0_f810_87e8_a93b,
            shared::setup_call_24::<3, 0x801c_8eb0>,
        ),
        (0x802b_bda4, 3) => (0x805b_ad8e_64d4_f478, display::clear_efb_24),
        (0x802b_bdb0, 2) => (0xbdb3_14e0_b7c3_ec12, leave::<128, 0x802d_cdb4>),
        (0x802b_bdb8, 4) => (0xcb55_cdc6_dfe2_155a, finish::<128>),
        // initialize
        (0x802b_bdd0, 10) => (
            0xff95_7e76_afd7_3758,
            shared::store_call_3::<32, 36, 28, 24, 20, 3, 30, 4, 31, 5, 0x801b_c7a0>,
        ),
        (0x802b_bdf8, 4) => (
            0x8034_b12b_5333_6b38,
            shared::setup_call_18::<29, 30, 31, 0x802b_be30>,
        ),
        (0x802b_be08, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // configure
        (0x802b_be30, 13) => (0xd956_5d69_5bd3_e7e8, display::configure),
        (0x802b_be64, 4) => (0xd3e2_61a7_67d4_5087, display::configure_2),
        (0x802b_be74, 2) => (0x4d2a_2328_41e0_5b1d, resume::<5, 0x802b_bfd0>),
        (0x802b_be7c, 4) => (0x71c1_21fd_3fab_b47c, display::configure_3),
        (0x802b_be8c, 3) => (0x1628_0317_90bb_513a, display::configure_4),
        (0x802b_be98, 2) => (0xc913_343d_9f3f_dc5b, resume::<31, 0x801b_d280>),
        (0x802b_bea8, 9) => (0x9493_7253_82da_34e0, display::configure_5),
        (0x802b_becc, 3) => (
            0xbdc4_1a4b_3493_622f,
            shared::setup_call_17::<28, 31, 1, 0x801c_5b30>,
        ),
        (0x802b_bed8, 6) => (0xf2df_3b95_0825_d9b0, display::configure_6),
        (0x802b_bef0, 3) => (0x4b97_acca_4f50_83df, display::configure_7),
        (0x802b_befc, 2) => (0xcf84_23b5_1e5c_7c87, display::configure_8),
        (0x802b_bf0c, 10) => (0xf372_1d29_91dd_2973, display::configure_9),
        // get_standard_render_mode_obj
        (0x802b_bfd0, 5) => (0xb01d_3b0b_4228_3534, enter::<32, 0x802d_cd74>),
        (0x802b_bfe4, 2) => (
            0xbdd5_6721_e753_1472,
            shared::setup_call_11::<27, 3, 0x801d_d390>,
        ),
        (0x802b_bfec, 5) => (
            0x5a18_4f20_9a1d_1eb5,
            display::get_standard_render_mode_obj::<31, 0x801d_d2b0>,
        ),
        (0x802b_c000, 5) => (
            0xb9ed_dc7e_0211_197d,
            display::get_standard_render_mode_obj::<30, 0x801d_d1d0>,
        ),
        (0x802b_c014, 4) => (
            0x99a4_b2d3_8f7e_350d,
            display::get_standard_render_mode_obj_2,
        ),
        (0x802b_c024, 4) => (
            0x678b_5323_5f52_fe0e,
            display::get_standard_render_mode_obj_3,
        ),
        (0x802b_c034, 2) => (0xd773_10b6_4e47_075b, result::<true, 0x802b_c050>),
        (0x802b_c050, 2) => (
            0xa318_8e92_2f11_d942,
            shared::setup_next_4::<0, 0x802b_c064>,
        ),
        (0x802b_c064, 2) => (
            0x49f8_85c0_80e4_4766,
            shared::test_branch::<28, 0x802b_c0ac>,
        ),
        (0x802b_c0ac, 2) => (0x609f_eb3f_c2f8_0bb2, shared::test_branch::<0, 0x802b_c0cc>),
        (0x802b_c0b4, 2) => (
            0x1dca_ae16_d89f_821d,
            shared::test_branch::<29, 0x802b_c0c4>,
        ),
        (0x802b_c0c4, 2) => (
            0x4585_f001_c7e5_45f0,
            shared::inspect_next_2::<27, 20, 3, 0x802b_c100>,
        ),
        (0x802b_c100, 2) => (0xd2af_4a27_4af1_368a, leave::<32, 0x802d_cdc0>),
        (0x802b_c108, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // is_registerd
        (0x802b_c230, 4) => (0x7068_b61c_7c9d_1f0d, display::is_registerd),
        (0x802b_c240, 2) => (
            0xa168_abc3_0c1a_11d2,
            shared::test_branch_4::<3, 4, 0x802b_c250>,
        ),
        (0x802b_c250, 3) => (
            0x89d5_f3e0_5e35_ae48,
            shared::inspect_branch_15::<3, 12, 0, 3, 0x802b_c240>,
        ),
        (0x802b_c25c, 2) => (0x70c5_385f_517c_34d3, shared::setup_return_2),
        // set_next_frame_buffer
        (0x802b_c440, 8) => (0xc5f5_4a64_a9b2_a721, display::set_next_frame_buffer),
        (0x802b_c460, 3) => (0x8b38_b90c_ea17_c54a, display::set_next_frame_buffer_2),
        (0x802b_c478, 2) => (
            0x139e_3329_ad24_9e6f,
            shared::inspect_call::<5, 4, 3, 0x801b_ddd0>,
        ),
        (0x802b_c484, 5) => (0x98a4_af8e_52e3_fb9b, display::set_next_frame_buffer_3),
        (0x802b_c498, 3) => (0x512d_8fb2_d84e_87a4, display::set_next_frame_buffer_4),
        (0x802b_c4a4, 6) => (0xd179_38cc_beaf_ab06, display::set_next_frame_buffer_5),
        (0x802b_c4bc, 11) => (0x9f8b_b207_a5e3_e2e2, display::set_next_frame_buffer_6),
        (0x802b_c4c4, 9) => (0xc1ab_7245_cc2c_2906, display::set_next_frame_buffer_7),
        (0x802b_c4ec, 3) => (0x0c0d_99a7_b64a_9cf0, display::set_next_frame_buffer_8),
        (0x802b_c524, 3) => (
            0x0b34_f1ae_f089_f4b9,
            display::pump_state_and_wait_4::<0x802b_c54c>,
        ),
        (0x802b_c54c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // create
        (0x802b_c560, 9) => (
            0x5cf8_1e84_e940_2aa3,
            shared::store_branch_11::<16, 20, 12, 8, 0x802b_c588>,
        ),
        (0x802b_c588, 4) => (0xa964_5a37_e4a9_7648, display::create),
        (0x802b_c598, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x802b_c5ac>),
        (0x802b_c5a0, 3) => (
            0xcd78_56e0_4830_217d,
            shared::setup_call_5::<4, 30, 5, 31, 0x802b_c670>,
        ),
        (0x802b_c5ac, 7) => (0x4a55_c819_7943_527a, display::create_2),
        // ct
        (0x802b_c670, 14) => (0x9e2e_d39b_39e2_0856, display::construct_3),
        (0x802b_c6a8, 5) => (0x9084_0716_a9e3_420e, display::construct_4),
        (0x802b_c6bc, 7) => (0xa3f8_8d62_823c_a40a, display::construct_5),
        (0x802b_c7a0, 16) => (0xa37d_eb0d_2601_5087, display::construct_6),
        (0x802b_c7e0, 8) => (0xb17d_0f68_c828_fd69, display::construct_7),
        // scene_reset
        (0x802b_c800, 16) => (0xcaee_63c6_3d52_f0bd, display::scene_reset),
        (0x802b_c840, 2) => (
            0xd93e_beb4_cd74_d5e7,
            shared::setup_call_4::<30, 0xb4c, 3, 0x802b_e540>,
        ),
        (0x802b_c848, 21) => (0x3f73_f1bc_753a_3869, display::scene_reset_2),
        (0x802b_c89c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // get_dpd_raw_pos
        (0x802b_c8c0, 5) => (0xdf70_f3d5_2631_7b6b, display::get_dpd_raw_pos),
        // create_rumble_mgr
        (0x802b_c920, 9) => (0x3e46_9f61_93fd_f918, display::create_rumble_mgr),
        (0x802b_c944, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x802b_c950>),
        (0x802b_c950, 4) => (
            0xfd73_a5a4_f637_43e0,
            shared::store_call_17::<0xb48, 31, 5, 0x802b_dd60>,
        ),
        (0x802b_c960, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // stop_rumble_mgr
        (0x802b_c9c0, 3) => (0x33b4_bea3_b3e5_8a09, display::stop_rumble_mgr),
        // calc_posture_matrix
        (0x802b_c9e0, 9) => (
            0xcc19_7d21_d90b_30c9,
            shared::store_branch_8::<192, 196, 188, 184, 5, 0x802b_ca14>,
        ),
        (0x802b_ca04, 4) => (0x14b5_d3bc_c61b_e352, display::calc_posture_matrix),
        (0x802b_cdbc, 6) => (0x28d8_6a3a_a1e3_975e, pop::<192, 30>),
        // update_pad_state_802bcde0
        (0x802b_cde0, 12) => (0x9782_4049_3749_88cf, display::update_pad_state),
        (0x802b_ce10, 3) => (
            0x2309_9812_10ce_e7e8,
            shared::store_branch_5::<0xb18, 3, 3, 0x802b_ce30>,
        ),
        (0x802b_ce1c, 3) => (0x739b_84e6_6fc1_935a, display::update_pad_state_2),
        (0x802b_ce30, 3) => (0xc5f3_828a_c8b0_1e00, display::update_pad_state_3),
        (0x802b_ce3c, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x802b_ce50>),
        (0x802b_ce44, 2) => (
            0x8011_8456_dd65_aa79,
            shared::test_branch_27::<3, 0x802b_ce7c>,
        ),
        (0x802b_ce7c, 6) => (0x908a_056d_39d3_5d8e, display::update_pad_state_4),
        (0x802b_cf04, 32) => (0x8983_4448_6ac6_d29e, display::update_pad_state_5),
        (0x802b_cf84, 15) => (0xcdde_c624_9225_ffc1, display::update_pad_state_6),
        (0x802b_cfa8, 6) => (0x8c1a_bae8_e5ef_27c5, display::update_pad_state_7),
        (0x802b_cfc0, 6) => (0x4843_e8bb_1168_ac59, display::update_pad_state_8),
        _ => return None,
    })
}
