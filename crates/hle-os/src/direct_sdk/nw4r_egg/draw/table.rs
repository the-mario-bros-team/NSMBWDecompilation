//! E1 draw block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // create_display_list
        (0x802c_2700, 22) => (0x3978_4398_080a_ade6, draw::create_display_list),
        (0x802c_2758, 32) => (0xe2c0_de14_6143_a7bb, draw::create_display_list_2),
        (0x802c_27d8, 4) => (0x8dca_b12e_80cf_761a, draw::create_display_list_3),
        (0x802c_27dc, 3) => (
            0xc66b_daf1_3b7e_f564,
            draw::create_display_list_4::<0x801a_c440>,
        ),
        (0x802c_27e8, 3) => (
            0xf939_70f1_57f0_715a,
            draw::create_display_list_4::<0x801c_9470>,
        ),
        (0x802c_27f4, 2) => (0x920d_b067_a8ef_6a7a, draw::create_display_list_5),
        (0x802c_27fc, 4) => (0xf8a4_a599_78a6_1fcc, draw::create_display_list_6),
        (0x802c_280c, 5) => (0x51bb_9d11_c461_fe57, draw::create_display_list_7),
        (0x802c_2820, 4) => (0xfa31_8ef5_3834_381a, draw::create_display_list_8),
        (0x802c_2830, 17) => (
            0x17a4_ecee_5210_87b7,
            draw::create_display_list_9::<36, 0x3e24, 0x3e28, 0x3e34>,
        ),
        (0x802c_2874, 4) => (0xfa2d_d6f5_3830_c99b, draw::create_display_list_8),
        (0x802c_2884, 17) => (
            0x6ee6_8f34_ffb3_03b7,
            draw::create_display_list_9::<32, 0x3e28, 0x3e24, 0x3e30>,
        ),
        (0x802c_28c8, 4) => (0xfa2d_72f5_3830_1faf, draw::create_display_list_8),
        (0x802c_28d8, 13) => (0xb1cf_d106_bcf9_550d, draw::create_display_list_10),
        (0x802c_290c, 4) => (0xf093_70b6_13c2_3b4d, draw::create_display_list_11),
        (0x802c_291c, 6) => (
            0xea87_cdc0_9701_25e2,
            draw::create_display_list_12::<0x802c_1340>,
        ),
        (0x802c_2934, 6) => (
            0xbe35_fd89_b64b_0b7a,
            draw::create_display_list_13::<0x802c_1340>,
        ),
        (0x802c_294c, 6) => (
            0x64e4_2113_c629_743b,
            draw::create_display_list_14::<0x802c_1340>,
        ),
        (0x802c_2964, 6) => (
            0x1f41_a876_ae6c_e85c,
            draw::create_display_list_15::<0x802c_1340>,
        ),
        (0x802c_297c, 6) => (0x1a1e_8d69_b1d5_985d, draw::create_display_list_16),
        (0x802c_2994, 6) => (0x3b32_395b_c35a_b9e6, draw::create_display_list_17),
        (0x802c_29b0, 6) => (
            0xea8b_81c0_9704_8d95,
            draw::create_display_list_12::<0x802c_1370>,
        ),
        (0x802c_29c8, 6) => (
            0xbe36_5189_b64b_9a36,
            draw::create_display_list_13::<0x802c_1370>,
        ),
        (0x802c_29e0, 6) => (
            0x64e4_8d13_c62a_2bbf,
            draw::create_display_list_14::<0x802c_1370>,
        ),
        (0x802c_29f8, 6) => (
            0x1f42_0c76_ae6d_9248,
            draw::create_display_list_15::<0x802c_1370>,
        ),
        (0x802c_2a14, 3) => (0xc5fe_e4e1_dc97_5fd3, draw::create_display_list_18),
        (0x802c_2a24, 3) => (0xc375_c8ae_8c0b_440f, draw::create_display_list_19),
        (0x802c_2a34, 14) => (0xe9bd_6b6c_5bde_f409, draw::create_display_list_20),
        (0x802c_2a6c, 2) => (
            0x4506_1638_1c56_a54f,
            shared::setup_next_2::<18, 0x802c_2ac8>,
        ),
        (0x802c_2a74, 7) => (
            0x0123_f350_a0a3_de0f,
            shared::store_call_18::<18, 0x40cc, 0x40c8, 28, 25, 29, 0x8023_7bd0>,
        ),
        (0x802c_2a90, 8) => (
            0x1da8_6d9b_c3e8_9690,
            shared::store_call_19::<18, 0x40c4, 30, 0x40c0, 28, 25, 29, 0x8023_7c40>,
        ),
        (0x802c_2ab0, 8) => (0xea7a_9518_7998_39de, draw::create_display_list_21),
        (0x802c_2ac8, 2) => (
            0x43be_9259_9216_186d,
            shared::test_branch_22::<18, 20, 0x802c_2a74>,
        ),
        (0x802c_2ad4, 14) => (0x56d6_33b8_62ce_75bd, draw::create_display_list_22),
        (0x802c_2b0c, 2) => (
            0x4505_5e38_1c55_6ca7,
            shared::setup_next_2::<18, 0x802c_2ba0>,
        ),
        (0x802c_2b14, 7) => (
            0xb635_d917_8705_8fe2,
            shared::store_call_18::<18, 0x40c4, 0x40c0, 28, 25, 29, 0x8023_7bd0>,
        ),
        (0x802c_2b30, 8) => (
            0xcc23_0d3a_f934_1425,
            shared::store_call_19::<18, 0x40cc, 30, 0x40c8, 28, 25, 29, 0x8023_7c40>,
        ),
        (0x802c_2b50, 22) => (0xc773_b4f4_2349_f5df, draw::create_display_list_23),
        (0x802c_2ba0, 2) => (
            0x43be_ba59_9216_5c65,
            shared::test_branch_22::<18, 20, 0x802c_2b14>,
        ),
        (0x802c_2ba8, 5) => (0x6289_f174_791e_1a07, draw::create_display_list_24),
        (0x802c_2bbc, 5) => (
            0xe943_bea5_35e4_a42b,
            draw::create_display_list_25::<0x3e28, 9, 144>,
        ),
        (0x802c_2bd0, 2) => (
            0x82d7_0400_27a0_2d03,
            shared::setup_call_4::<1, 144, 3, 0x801c_04d0>,
        ),
        (0x802c_2bd8, 4) => (0x9f8a_7536_e66c_17f4, draw::create_display_list_26::<144>),
        (0x802c_2be8, 6) => (0xeccd_73af_363d_73a3, draw::create_display_list_27),
        (0x802c_2c00, 5) => (
            0xe95b_8aa5_35f8_ddb0,
            draw::create_display_list_25::<0x3e28, 9, 144>,
        ),
        (0x802c_2c18, 2) => (
            0x0d28_3953_6996_c9eb,
            shared::setup_call_4::<1, 96, 3, 0x801c_04d0>,
        ),
        (0x802c_2c20, 5) => (
            0x6fd1_5b2a_623e_4ee2,
            draw::create_display_list_25::<0x3e24, 11, 96>,
        ),
        (0x802c_2c34, 4) => (0xf971_7a61_b97f_a730, draw::create_display_list_26::<96>),
        (0x802c_2c44, 5) => (
            0xd2a2_6b36_9d24_b5e2,
            draw::create_display_list_25::<0x3e28, 11, 96>,
        ),
        (0x802c_2c5c, 2) => (
            0xed67_e00b_07d9_99c7,
            shared::setup_call_4::<1, 48, 3, 0x801c_04d0>,
        ),
        (0x802c_2c64, 4) => (0xaef3_9eda_d2dc_8002, draw::create_display_list_28),
        (0x802c_2c74, 5) => (
            0x3702_66c8_f2c8_ebe6,
            draw::create_display_list_25::<0x3e28, 7, 48>,
        ),
        (0x802c_2c8c, 4) => (0xaebc_a806_0702_978d, shared::setup_call_25),
        (0x802c_2c9c, 4) => (
            0x1a64_de5f_5c7b_7a2b,
            draw::create_display_list_29::<25, 0x802c_2cb0>,
        ),
        (0x802c_2cac, 5) => (
            0x1a9a_e3ff_1cfd_d1bc,
            draw::create_display_list_30::<25, 26, 0x802c_2cc4>,
        ),
        (0x802c_2cb0, 4) => (
            0x9b18_0414_d7aa_258b,
            draw::create_display_list_29::<26, 0x802c_2cc4>,
        ),
        (0x802c_2cc0, 5) => (
            0x5a4c_4b5b_f24d_dffc,
            draw::create_display_list_30::<26, 27, 0x802c_2cd8>,
        ),
        (0x802c_2cc4, 4) => (
            0x3f5d_78cb_567a_3aeb,
            draw::create_display_list_29::<27, 0x802c_2cd8>,
        ),
        (0x802c_2cd4, 5) => (
            0xe71e_47d3_01d8_e7dc,
            draw::create_display_list_30::<27, 28, 0x802c_2dcc>,
        ),
        (0x802c_2cd8, 4) => (
            0x82c3_56aa_cd6f_a1eb,
            draw::create_display_list_29::<28, 0x802c_2dcc>,
        ),
        (0x802c_2ce8, 2) => (0x4d62_6e48_5359_1dde, draw::create_display_list_31),
        (0x802c_2cf0, 4) => (0x709e_d894_f46c_1afe, draw::create_display_list_32),
        (0x802c_2d00, 31) => (0x8ad3_964a_a2bc_90bd, draw::create_display_list_33),
        (0x802c_2d7c, 4) => (0xaee2_9806_0723_4b9a, shared::setup_call_25),
        (0x802c_2d8c, 3) => (
            0x37be_3082_fed1_a30b,
            draw::create_display_list_34::<25, 0x802c_2d9c>,
        ),
        (0x802c_2d98, 4) => (
            0xce90_1c8b_ad0e_793c,
            draw::create_display_list_35::<25, 26, 0x802c_2dac>,
        ),
        (0x802c_2d9c, 3) => (
            0xe24a_dca9_3761_3beb,
            draw::create_display_list_34::<26, 0x802c_2dac>,
        ),
        (0x802c_2da8, 4) => (
            0x5077_2889_bd55_bffc,
            draw::create_display_list_35::<26, 27, 0x802c_2dbc>,
        ),
        (0x802c_2dac, 3) => (
            0xf38c_1f30_9af3_a6cb,
            draw::create_display_list_34::<27, 0x802c_2dbc>,
        ),
        (0x802c_2db8, 4) => (
            0x5c9d_e077_7147_253c,
            draw::create_display_list_35::<27, 28, 0x802c_2dcc>,
        ),
        (0x802c_2dbc, 3) => (
            0xe186_fe3a_f54c_22ab,
            draw::create_display_list_34::<28, 0x802c_2dcc>,
        ),
        (0x802c_2dc8, 2) => (0x2332_1d3f_aef6_53a9, draw::create_display_list_36),
        (0x802c_2dd0, 8) => (0xc93c_f7c7_82d5_b1f6, draw::create_display_list_37),
        (0x802c_2df0, 6) => (0xd3c0_c262_4658_2484, draw::create_display_list_38),
        (0x802c_2e08, 3) => (
            0x129e_4bde_e42f_abbb,
            shared::test_branch_25::<20, 0x802c_2e68>,
        ),
        (0x802c_2e14, 19) => (0xae41_f960_a703_a329, draw::create_display_list_39),
        (0x802c_2e60, 2) => (0x3b5b_d898_ed9f_7941, draw::create_display_list_40),
        (0x802c_2e84, 2) => (
            0x9aa1_1cd9_e95d_e107,
            shared::setup_call_11::<4, 20, 0x801a_c470>,
        ),
        (0x802c_2e8c, 5) => (0x980d_1b53_9eda_980d, draw::create_display_list_41),
        (0x802c_2ea0, 20) => (0x46b4_69e3_dd1f_da26, draw::create_display_list_42),
        (0x802c_2ef0, 4) => (0x5e5a_4662_b926_f8d5, draw::create_display_list_43),
        // draw_dof_pass_by_mode
        (0x802c_3cb0, 9) => (0x5cf8_4a84_e940_7567, draw::begin_pass),
        (0x802c_3cd4, 3) => (0xe6b3_b3a8_541e_6381, draw::pass_gate),
        (0x802c_3ce0, 4) => (0x6b69_19b0_8d93_0c56, draw::pass_flag),
        (0x802c_3cf4, 3) => (0xeb35_797b_2f66_cb1b, draw::pass_kind),
        (0x802c_3d10, 3) => (0xbc42_2616_c1a7_7b97, draw::standard_pass),
        (0x802c_3d1c, 2) => (0xe6b4_5a20_da3a_84c8, draw::pass_mode::<1, 0x802c_3d30>),
        (0x802c_3d24, 2) => (0x5354_9987_3273_cd75, draw::pass_mode::<2, 0x802c_3d4c>),
        (0x802c_3d30, 3) => (0x6b08_51a1_a794_b5db, draw::unregister::<0, 0x802d_2310>),
        (0x802c_3d3c, 3) => (0x42c7_e19c_ca23_5407, draw::unregister::<3, 0x802d_21f0>),
        (0x802c_3d4c, 3) => (
            0xfabb_c992_fa4d_4491,
            shared::inspect_branch_7::<30, 136, 3, 0x802c_3d64>,
        ),
        (0x802c_3d5c, 8) => (0x0beb_9a20_7906_9f28, draw::clear_pane),
        (0x802c_3d64, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // ct
        (0x802c_6a30, 25) => (0x485e_a1b8_24fc_1d4c, draw::construct),
        // store_float_pairs_802c7340
        (0x802c_7340, 9) => (0x0cba_734c_96c4_e9e6, draw::store_float_pairs),
        // ct
        (0x802c_78f0, 30) => (0xe9cf_3257_31fe_e2cf, draw::construct_2),
        (0x802c_7968, 2) => (0xd773_3cb6_4e47_521f, result::<true, 0x802c_79b0>),
        (0x802c_7970, 5) => (0x5a92_adb6_5794_49b6, shared::inspect_call_12::<8>),
        (0x802c_7984, 8) => (0x0e28_604b_63b1_3b4f, draw::construct_3),
        (0x802c_79a4, 8) => (0xe2b7_3d8b_d389_3587, draw::construct_4),
        (0x802c_79c4, 2) => (0xd773_38b6_4e47_4b53, result::<true, 0x802c_7a08>),
        (0x802c_79cc, 5) => (0xbbc4_d5be_4f7d_e26e, shared::inspect_call_12::<16>),
        (0x802c_79e0, 16) => (0xb220_b630_b21f_fbc7, draw::construct_5),
        (0x802c_7a20, 9) => (0xc680_33e2_7914_bd85, draw::construct_6),
        // update
        (0x802c_7d30, 18) => (0x01b8_b092_9f70_3d4f, draw::update),
        (0x802c_7d78, 2) => (0xa840_8905_0d54_6bce, draw::update_2),
        (0x802c_7d80, 3) => (
            0x2790_eade_80f5_fa04,
            shared::setup_branch_4::<0x3c74, 1, 0, 0x802c_7d90>,
        ),
        (0x802c_7d90, 4) => (0xbc1a_e50e_393e_0f48, draw::update_3::<12, 0x802c_7da8>),
        (0x802c_7da8, 3) => (
            0x2790_eade_80f5_fa04,
            shared::setup_branch_4::<0x3c74, 1, 0, 0x802c_7db8>,
        ),
        (0x802c_7db8, 4) => (0xf6c1_f8b9_845a_595c, draw::update_3::<16, 0x802c_7dd0>),
        (0x802c_7dd0, 3) => (
            0x2790_eade_80f5_fa04,
            shared::setup_branch_4::<0x3c74, 1, 0, 0x802c_7de0>,
        ),
        (0x802c_7de0, 17) => (0x72f2_1408_d21d_7e3c, draw::update_4),
        _ => return None,
    })
}
