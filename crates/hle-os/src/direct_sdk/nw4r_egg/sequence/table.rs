//! E1 sequence block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // update_tick
        (0x8027_2008, 11) => (0xe339_704a_87c5_ef0f, sequence::update_tick),
        (0x8027_2034, 3) => (0xe3bd_c020_3f6d_d8d1, sequence::update_tick_2),
        (0x8027_2038, 2) => (0x9358_1418_794f_daa8, sequence::update_tick_3),
        (0x8027_2040, 21) => (0x15cc_cb30_e6ca_bdbd, sequence::update_tick_4),
        // set_global_sda_4950_c235_80272c30
        (0x8027_2c30, 3) => (
            0x75d7_033f_f5b6_58df,
            shared::store_return_3::<0x4980, 0x4950>,
        ),
        // update_channel_length
        (0x8027_31d0, 7) => (
            0xaa0d_ba47_9a1d_1a6c,
            shared::store_call_7::<30, 0x8027_b5f0>,
        ),
        (0x8027_31ec, 2) => (
            0xd495_9036_cb69_acba,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_31f4, 3) => (
            0xc202_991b_723d_a3a2,
            shared::inspect_branch_9::<30, 5, 0x8027_3210>,
        ),
        (0x8027_3210, 2) => (
            0x6641_bc00_33e8_3324,
            shared::inspect_next_2::<30, 200, 31, 0x8027_3274>,
        ),
        (0x8027_3218, 3) => (
            0xa8d8_aabf_5b04_0c0e,
            shared::inspect_branch_14::<31, 176, 0x8027_322c>,
        ),
        (0x8027_3224, 5) => (0xfc73_af31_7c00_0f04, sequence::update_channel_length),
        (0x8027_322c, 3) => (
            0x20a6_ddf7_96f6_e266,
            shared::inspect_branch_13::<31, 176, 0, 0x8027_3258>,
        ),
        (0x8027_3238, 3) => (
            0x6b54_68cf_b6e8_ee93,
            shared::inspect_branch_8::<31, 0x8027_3258>,
        ),
        (0x8027_3244, 3) => (
            0xc488_5cd3_efb9_c715,
            shared::inspect_branch_9::<30, 76, 0x8027_3258>,
        ),
        (0x8027_3250, 2) => (0x6880_9d3d_682e_bb01, resume::<31, 0x8026_8710>),
        (0x8027_3258, 3) => (
            0xef3e_d6f2_904c_1162,
            shared::inspect_branch_9::<31, 56, 0x8027_3270>,
        ),
        (0x8027_3264, 3) => (
            0xf786_3be9_a5b3_8598,
            shared::setup_call_7::<31, 0x8026_88c0>,
        ),
        (0x8027_3270, 3) => (
            0x4d89_c7c1_b8c4_b6e7,
            shared::inspect_branch_13::<31, 212, 31, 0x8027_3218>,
        ),
        (0x8027_3274, 2) => (
            0x9912_2529_e0d8_d4c5,
            shared::test_branch_16::<31, 0x8027_3218>,
        ),
        (0x8027_3280, 2) => (
            0xd495_c436_cb6a_0516,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_3288, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // parse_next_tick
        (0x8027_32a0, 8) => (0x889d_a34b_2da0_c509, shared::store_call_8::<0x8027_b5f0>),
        (0x8027_32c0, 2) => (
            0xd48b_a436_cb61_7a31,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_32c8, 3) => (
            0xc202_9d1b_723d_aa6e,
            shared::inspect_branch_9::<30, 5, 0x8027_32e8>,
        ),
        (0x8027_32e8, 4) => (
            0xd8ad_7ce0_ea60_9136,
            sequence::parse_next_tick::<116, 114, 0x8027_3300>,
        ),
        (0x8027_3300, 4) => (
            0xd057_05e0_67fb_72e2,
            sequence::parse_next_tick::<122, 120, 0x8027_3318>,
        ),
        (0x8027_3318, 4) => (
            0xa5f5_a9d2_ffef_d8ae,
            sequence::parse_next_tick::<128, 126, 0x8027_3330>,
        ),
        (0x8027_3330, 4) => (
            0x2048_bae1_95be_0612,
            sequence::parse_next_tick::<134, 132, 0x8027_3348>,
        ),
        (0x8027_3348, 3) => (
            0x36dd_a416_0bf6_2b1e,
            shared::inspect_branch_2::<30, 74, 0x8027_337c>,
        ),
        (0x8027_3354, 3) => (
            0xcb6c_d004_bda9_b410,
            shared::inspect_branch_7::<30, 200, 0, 0x8027_3374>,
        ),
        (0x8027_3364, 2) => (
            0xd48b_e836_cb61_edbd,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_336c, 2) => (
            0xfb73_a51c_d9ba_2346,
            shared::setup_next_4::<3, 0x8027_3414>,
        ),
        (0x8027_337c, 3) => (
            0x1900_5ee8_8970_070d,
            shared::inspect_branch_14::<30, 68, 0x8027_33a8>,
        ),
        (0x8027_3388, 3) => (0xeae7_94a5_ec50_9bab, sequence::parse_next_tick_2),
        (0x8027_3398, 2) => (
            0xd48b_cc36_cb61_be29,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_33a0, 2) => (
            0xfb73_791c_d9b9_d882,
            shared::setup_next_4::<3, 0x8027_3414>,
        ),
        (0x8027_3414, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // update_channel_param
        (0x8027_3560, 27) => (0x7da9_4e32_06de_4a86, sequence::update_channel_param),
        (0x8027_3570, 23) => (0x3c16_23dd_e671_affb, sequence::update_channel_param_2),
        (0x8027_35cc, 5) => (0xa855_48f6_de69_56f0, sequence::update_channel_param_3),
        (0x8027_35e0, 2) => (
            0xd487_8436_cb5d_5afa,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_35e8, 3) => (
            0xc202_991b_723d_a3a2,
            shared::inspect_branch_9::<30, 5, 0x8027_3604>,
        ),
        (0x8027_3604, 3) => (
            0x8e0d_4c0d_277f_3bb9,
            shared::inspect_branch_13::<30, 200, 0, 0x8027_3620>,
        ),
        (0x8027_3614, 2) => (
            0xd484_4c36_cb5a_c5fb,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_3620, 5) => (0xf46b_7b54_1c68_5bfb, sequence::update_channel_param_4),
        (0x8027_3634, 2) => (
            0xe72f_b67a_a5af_4048,
            shared::inspect_next::<113, 0x8027_3658>,
        ),
        (0x8027_3658, 31) => (0xb245_96a2_8cdd_c2ca, sequence::update_channel_param_5),
        (0x8027_36d4, 3) => (
            0xae44_c2cb_ba80_bf59,
            sequence::update_channel_param_6::<131, 0x8027_3704>,
        ),
        (0x8027_3704, 23) => (0x8d78_5897_4378_bcd8, sequence::update_channel_param_7),
        (0x8027_3710, 20) => (0x0822_4abd_aa2c_86fb, sequence::update_channel_param_8),
        (0x8027_3760, 3) => (
            0xae2d_2dbc_bfef_423d,
            sequence::update_channel_param_6::<119, 0x8027_3790>,
        ),
        (0x8027_376c, 19) => (0x410b_ab37_a8de_d90b, sequence::update_channel_param_9),
        (0x8027_3790, 10) => (
            0xde84_5147_64b2_1a4d,
            sequence::update_channel_param_10::<36, 32, 0x4678, 0x8027_37bc>,
        ),
        (0x8027_37bc, 3) => (
            0xed68_2015_05b9_1826,
            shared::setup_branch_2::<0x4664, 0, 2, 0x8027_37cc>,
        ),
        (0x8027_37cc, 15) => (0x4df7_da06_9943_3e16, sequence::update_channel_param_11),
        (0x8027_37d0, 14) => (0xa3ff_4913_4e21_b202, sequence::update_channel_param_12),
        (0x8027_3808, 3) => (
            0x3ff5_1b40_04fc_c5fb,
            sequence::update_channel_param_6::<125, 0x8027_3838>,
        ),
        (0x8027_3838, 10) => (
            0xde4b_6c3e_43fa_0e55,
            sequence::update_channel_param_10::<28, 24, 0x4660, 0x8027_3864>,
        ),
        (0x8027_3840, 8) => (0x0db7_24aa_9b57_998e, sequence::update_channel_param_13),
        (0x8027_3864, 3) => (
            0x6066_d5c4_12c3_2f96,
            shared::setup_branch_2::<0x4674, 0, 2, 0x8027_3874>,
        ),
        (0x8027_3874, 16) => (0x920c_c521_2445_5d92, sequence::update_channel_param_14),
        (0x8027_38bc, 30) => (0x9826_8f54_e516_ab0b, sequence::update_channel_param_15),
        (0x8027_3900, 13) => (0xc85b_f9b4_2aed_a09c, sequence::update_channel_param_16),
        (0x8027_3934, 7) => (
            0x0c46_9acb_9fd8_964f,
            shared::store_branch_3::<28, 0x8027_3900>,
        ),
        (0x8027_3950, 5) => (0x0dde_5dcc_5219_a211, sequence::update_channel_param_17),
        (0x8027_3964, 10) => (0xdf77_19e9_25be_7dc2, sequence::update_channel_param_18),
        (0x8027_398c, 16) => (0xbc07_06c9_16de_fb0e, sequence::update_channel_param_19),
        (0x8027_39c0, 3) => (
            0xa080_590f_d46f_ea0f,
            shared::inspect_call_3::<196, 26, 0x8026_5fa0>,
        ),
        (0x8027_39cc, 5) => (0x0260_89bb_1390_befc, sequence::update_channel_param_20),
        (0x8027_39d0, 4) => (0x7753_3a49_8e2d_1d62, sequence::update_channel_param_21),
        (0x8027_39e0, 3) => (
            0x35c8_8bc1_f5bd_37cd,
            shared::setup_next_5::<26, 28, 0x8027_3a08>,
        ),
        (0x8027_39ec, 5) => (0x0f38_b458_7be0_b7d2, sequence::update_channel_param_22),
        (0x8027_3a00, 6) => (0x38f1_372d_5b30_61ef, sequence::update_channel_param_23),
        (0x8027_3a08, 4) => (0xd28e_af61_ca9c_8702, sequence::update_channel_param_24),
        (0x8027_3a18, 17) => (0x4944_4c22_568d_82f8, sequence::update_channel_param_25),
        (0x8027_3a54, 2) => (
            0xdd48_1ed0_96f0_cb05,
            shared::test_branch_16::<27, 0x8027_3964>,
        ),
        (0x8027_3a60, 2) => (
            0xd4af_e436_cb7f_502e,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_3a68, 24) => (0x0549_e26d_ecb0_3f4c, sequence::update_channel_param_26),
        (0x8027_3a6c, 23) => (0x8fc2_6302_3846_ed42, sequence::update_channel_param_27),
        (0x8027_3ac8, 4) => (0xeaf5_20b2_3f5b_37ba, finish::<240>),
        // channel_callback_func
        (0x8027_3b50, 10) => (
            0x96bf_886c_353b_9f20,
            shared::store_call_3::<32, 36, 28, 24, 20, 3, 30, 4, 31, 5, 0x8027_b5f0>,
        ),
        (0x8027_3b78, 2) => (
            0xd4a9_e836_cb7a_eb4c,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_3b80, 2) => (
            0xf5dc_ee7b_c6c0_3b74,
            shared::test_branch::<30, 0x8027_3b90>,
        ),
        (0x8027_3b90, 2) => (0x79de_5d42_74a4_75bd, resume::<29, 0x8026_8c40>),
        (0x8027_3b98, 3) => (
            0x9a3b_bd92_cff0_023e,
            shared::inspect_branch_7::<31, 196, 3, 0x8027_3bb8>,
        ),
        (0x8027_3ba4, 5) => (0x2091_1f04_7a28_a102, sequence::channel_callback_func),
        (0x8027_3bb8, 3) => (
            0x6cd9_21ae_94e6_ab4b,
            shared::inspect_branch_15::<31, 200, 29, 3, 0x8027_3c04>,
        ),
        (0x8027_3be0, 2) => (
            0x0149_7945_3b88_b0af,
            shared::test_branch_4::<0, 29, 0x8027_3c00>,
        ),
        (0x8027_3be8, 3) => (0x4121_d0c8_20d8_f1c6, sequence::channel_callback_func_2),
        (0x8027_3bf4, 2) => (
            0xd4a6_9836_cb78_2d85,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_3c00, 4) => (0x7ef1_6595_098a_e723, sequence::channel_callback_func_3),
        (0x8027_3c04, 3) => (
            0x1086_5d11_c3f5_6471,
            shared::inspect_branch_13::<3, 212, 0, 0x8027_3be0>,
        ),
        (0x8027_3c1c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // calc_angle_and_distance
        (0x8027_4cb0, 12) => (0xa1b2_2609_a2f2_06d9, sequence::calc_angle_and_distance),
        // ct
        (0x8027_5040, 26) => (0x8431_82ed_df52_7e4e, sequence::construct),
        (0x8027_50a8, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // set_interior_size
        (0x8027_50c0, 2) => (0x0a7e_afd7_b1a7_ca82, shared::store_return_4::<72, 1>),
        // set_max_volume_distance
        (0x8027_50d0, 2) => (0xd499_4820_ec52_170e, shared::store_return_4::<76, 1>),
        // set_unit_distance
        (0x8027_50e0, 2) => (0xe15f_c088_d752_805a, shared::store_return_4::<80, 1>),
        // ct
        (0x8027_50f0, 22) => (0x981f_81b4_8a58_b0c9, sequence::construct_2),
        // forward_to_80274cb0_c235_802753b0
        (0x8027_53b0, 3) => (0xb3b1_b4cb_89a0_1746, sequence::forward_to_80274cb0_c235),
        // ct
        (0x8027_5640, 9) => (0xb6b1_e172_b9a3_765d, sequence::construct_3),
        // is_available
        (0x8027_56b0, 5) => (0xb596_73ad_3028_9030, shared::inspect_return_7::<4>),
        // get_group_count
        (0x8027_5710, 2) => (
            0xfae6_39cc_3ba3_66ce,
            shared::inspect_next_2::<3, 4, 3, 0x8027_6980>,
        ),
        // detail_read_group_info
        (0x8027_5800, 2) => (
            0xfad8_09cc_3b96_d7e2,
            shared::inspect_next_2::<3, 4, 3, 0x8027_6660>,
        ),
        // detail_open_group_stream
        (0x8027_5a80, 5) => (0xd015_c30c_0df0_0a2e, enter::<320, 0x802d_cd6c>),
        (0x8027_5a94, 6) => (0x7c86_d1eb_90fb_9e2c, sequence::detail_open_group_stream),
        (0x8027_5aac, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_5abc>),
        (0x8027_5abc, 3) => (
            0x258d_7298_98c7_41fa,
            shared::inspect_branch_7::<1, 12, 28, 0x8027_5b5c>,
        ),
        (0x8027_5b5c, 9) => (
            0x9f19_fd8a_a3c3_6946,
            sequence::detail_open_group_stream_2::<16, 20>,
        ),
        (0x8027_5b80, 2) => (0xb553_4789_1245_4a9d, leave::<320, 0x802d_cdb8>),
        (0x8027_5b88, 4) => (0xf0aa_2594_bd63_5842, finish::<320>),
        // detail_open_group_wave_data_stream
        (0x8027_5ba0, 5) => (0xd01a_230c_0df4_9625, enter::<320, 0x802d_cd6c>),
        (0x8027_5bb4, 6) => (0x7c83_6deb_90f8_be69, sequence::detail_open_group_stream),
        (0x8027_5bcc, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_5bdc>),
        (0x8027_5bdc, 3) => (
            0x258d_7298_98c7_41fa,
            shared::inspect_branch_7::<1, 12, 28, 0x8027_5c7c>,
        ),
        (0x8027_5c7c, 9) => (
            0x249c_a917_f022_edd6,
            sequence::detail_open_group_stream_2::<24, 28>,
        ),
        (0x8027_5ca0, 2) => (0xb54f_d789_1242_5676, leave::<320, 0x802d_cdb8>),
        (0x8027_5ca8, 4) => (0xf0aa_2594_bd63_5842, finish::<320>),
        // ct
        (0x8027_5d40, 9) => (0x7479_0d0f_3b93_d1fe, sequence::construct_4),
        _ => return None,
    })
}
