//! E1 texture block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // configure
        (0x802c_0240, 6) => (0xd6c8_ff8d_78bd_b5e3, shared::store_call_2::<0x802c_0b30>),
        (0x802c_0258, 25) => (0x4591_fa43_ce1b_4446, texture::configure),
        // blend_color
        (0x802c_0450, 7) => (0x96b9_79b4_6403_3343, texture::blend_color),
        (0x802c_0494, 3) => (0x39c5_edb5_1343_3cdb, shared::setup_branch_5::<0x3e6c, 1>),
        (0x802c_04c8, 32) => (0x908b_e3ed_7095_02ec, texture::blend_color_2),
        (0x802c_0548, 32) => (0x0fb0_a5ca_55fb_60d9, texture::blend_color_3),
        (0x802c_05c8, 4) => (0xc7d9_a712_2dec_ac6b, texture::blend_color_4),
        // update
        (0x802c_05e0, 9) => (0xea8b_8770_fdea_b8b3, texture::update),
        (0x802c_0604, 8) => (0x128d_b479_617b_90d9, texture::update_2),
        (0x802c_0624, 3) => (
            0x043c_6bb2_da15_2cff,
            shared::test_branch_20::<6, 7, 30, 10, 0x802c_0708>,
        ),
        (0x802c_0630, 2) => (0x644c_72b4_9e45_7b19, texture::update_3::<11, 0x802c_064c>),
        (0x802c_0638, 4) => (
            0x8373_0309_d792_34dd,
            texture::update_4::<30, 3, 0x802c_064c>,
        ),
        (0x802c_0648, 3) => (
            0xda50_f86b_33cb_99e5,
            shared::test_branch_23::<11, 0x802c_0708>,
        ),
        (0x802c_0654, 6) => (0x0f3a_0d7d_e14b_74a0, texture::update_5),
        (0x802c_066c, 32) => (0x0ce6_fab3_ff51_842b, texture::update_6),
        (0x802c_06ec, 7) => (0xd9c6_333f_6c10_5948, texture::update_7::<3, 0x802c_066c>),
        (0x802c_0708, 6) => (
            0x5246_6f39_9eaa_7050,
            texture::update_8::<23, 30, 3, 0x802c_0748>,
        ),
        (0x802c_0720, 10) => (
            0xc261_7736_181c_b9b1,
            texture::update_9::<8, 3, 0x802c_0720>,
        ),
        (0x802c_0748, 4) => (0x869c_1d57_028b_84e8, texture::update_10),
        (0x802c_0758, 4) => (0xcf7d_5573_e7cb_6c68, texture::update_11),
        (0x802c_0768, 5) => (0x0807_31c5_88c8_994b, texture::update_12),
        (0x802c_077c, 4) => (
            0x2ad2_7d29_4d54_a1f4,
            texture::update_4::<5, 8, 0x802c_0790>,
        ),
        (0x802c_078c, 3) => (
            0x848b_a8e7_c55d_d209,
            shared::test_branch_23::<25, 0x802c_07ac>,
        ),
        (0x802c_0798, 4) => (
            0x1d3f_0f37_7066_ee16,
            texture::update_4::<31, 8, 0x802c_07ac>,
        ),
        (0x802c_07a8, 3) => (
            0x650d_48f7_b95d_a32e,
            shared::test_branch_23::<24, 0x802c_07c4>,
        ),
        (0x802c_07b4, 3) => (0xeb98_1f42_8ccb_e277, texture::update_13),
        (0x802c_07c0, 3) => (
            0xe42a_001f_2015_beb8,
            shared::test_branch_23::<12, 0x802c_0800>,
        ),
        (0x802c_07cc, 6) => (0x10d7_1d9f_1b53_8d64, texture::update_14),
        (0x802c_07f4, 2) => (0x38b6_26c2_197b_5bee, shared::test_branch::<8, 0x802c_0800>),
        (0x802c_07fc, 3) => (
            0xda51_706b_33cc_65cd,
            shared::test_branch_23::<11, 0x802c_08c4>,
        ),
        (0x802c_0808, 8) => (0xf136_43e1_fe8e_fc1c, texture::update_15),
        (0x802c_0828, 32) => (0xf71f_2148_a91d_ab9d, texture::update_16),
        (0x802c_08a8, 7) => (0x0550_fc00_ad4e_d2ad, texture::update_7::<8, 0x802c_0828>),
        (0x802c_08c4, 6) => (
            0x2cec_43a6_f202_9f96,
            texture::update_8::<3, 5, 8, 0x802c_0904>,
        ),
        (0x802c_08dc, 10) => (
            0xbb2c_475e_ee37_cab9,
            texture::update_9::<9, 8, 0x802c_08dc>,
        ),
        (0x802c_0904, 8) => (0x2cf6_7df6_ed62_e3f5, texture::update_17),
        (0x802c_0924, 13) => (0x114c_ae4e_656b_441e, texture::update_18),
        (0x802c_0958, 2) => (
            0xc367_bad7_908c_b9c6,
            shared::test_branch_12::<26, 0x802c_098c>,
        ),
        (0x802c_0960, 2) => (
            0x4fdd_278d_bccb_ce39,
            shared::test_branch_14::<26, 0x802c_0998>,
        ),
        (0x802c_0968, 2) => (
            0xbcc9_9d01_5cad_5fc4,
            shared::test_branch_13::<26, 0x802c_09a8>,
        ),
        (0x802c_0970, 2) => (0x43ea_c20d_bea8_7d47, texture::update_19),
        (0x802c_0978, 2) => (0xf8cc_df56_6aeb_70e6, texture::update_20),
        (0x802c_0984, 2) => (0x197c_99b7_ad47_3e70, texture::update_21),
        (0x802c_098c, 3) => (0xa00e_3716_f48a_d691, texture::update_22),
        (0x802c_0998, 4) => (0xe2de_c7b8_8ab6_38cc, texture::update_23),
        (0x802c_09a8, 5) => (0x0d59_a812_d519_45ad, texture::update_24),
        (0x802c_09bc, 5) => (0xcd3c_7383_fb0b_3c27, texture::update_25),
        (0x802c_09e8, 4) => (
            0x02a2_e5df_6fd4_702d,
            shared::setup_call_18::<23, 28, 29, 0x802c_0450>,
        ),
        (0x802c_09f8, 4) => (0x884f_4450_9def_3744, texture::update_26),
        (0x802c_0a00, 2) => (
            0x24bb_6b99_fce6_b199,
            shared::test_branch_22::<30, 31, 0x802c_0924>,
        ),
        (0x802c_0a08, 6) => (0xf25b_25e5_5704_bf00, texture::update_27),
        (0x802c_0a20, 4) => (0xddc8_ac2e_c01c_fbda, finish::<96>),
        // ct
        (0x802c_0a30, 17) => (0x8919_aa40_c369_6216, texture::construct),
        (0x802c_0a80, 16) => (0xa5d3_69d2_f3e7_4a77, texture::construct_2),
        // configure
        (0x802c_0b30, 3) => (0x7413_71b0_3f41_7f61, texture::configure_2),
        // set_buffer
        (0x802c_0b40, 2) => (0x220e_e142_d767_ce02, shared::test_branch::<4, 0x802c_0b4c>),
        (0x802c_0b48, 5) => (0xdb76_194a_396c_ab2d, texture::set_buffer),
        // flush
        (0x802c_0c20, 11) => (0x4c24_bb26_be5b_aa78, texture::flush),
        (0x802c_0c4c, 3) => (
            0xeb47_7601_5b82_514d,
            shared::inspect_call_9::<31, 16, 4, 3, 3, 0x801a_c470>,
        ),
        (0x802c_0c58, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // fill_normal_map_sphere
        (0x802c_0c70, 15) => (0xb521_cd8d_5b4b_6864, texture::fill_normal_map_sphere),
        (0x802c_0cac, 20) => (0xb580_ee75_b3a4_e276, texture::fill_normal_map_sphere_2),
        (0x802c_0cfc, 5) => (0x9492_730b_10b2_b4cb, texture::fill_normal_map_sphere_3),
        (0x802c_0d10, 18) => (0xe5ad_0c6d_313b_a8cd, texture::fill_normal_map_sphere_4),
        (0x802c_0d58, 2) => (0x8205_a2b4_edfd_0d02, texture::fill_normal_map_sphere_5),
        (0x802c_0d60, 3) => (0x19b2_9b79_77b6_51e5, texture::fill_normal_map_sphere_6),
        (0x802c_0d70, 2) => (0x2001_39c6_177b_dee5, texture::fill_normal_map_sphere_7),
        (0x802c_0d7c, 7) => (0x3440_ac74_aa42_458b, texture::fill_normal_map_sphere_8),
        (0x802c_0d88, 4) => (0x2d9c_ce50_8f74_3d94, texture::fill_normal_map_sphere_9),
        (0x802c_0d98, 3) => (
            0x6df1_8ab0_d7af_8ce1,
            shared::setup_call_16::<12, 1, 16, 0x802c_7d30>,
        ),
        (0x802c_0da4, 9) => (0x6691_a814_c237_9d1f, texture::fill_normal_map_sphere_10),
        (0x802c_0dc8, 4) => (
            0x8d8f_1bfd_e8d4_2093,
            texture::fill_normal_map_sphere_11::<23, 30, 0x802c_0d10>,
        ),
        (0x802c_0dcc, 3) => (
            0x70e2_7638_d99f_6367,
            texture::fill_normal_map_sphere_12::<23, 30, 0x802c_0d10>,
        ),
        (0x802c_0dd8, 4) => (
            0x7e01_acb6_1da1_8c9a,
            texture::fill_normal_map_sphere_11::<24, 29, 0x802c_0cfc>,
        ),
        (0x802c_0ddc, 3) => (
            0xb824_b610_c8ed_e97e,
            texture::fill_normal_map_sphere_12::<24, 29, 0x802c_0cfc>,
        ),
        (0x802c_0de8, 2) => (0x50e2_76dd_5e74_9cff, resume::<28, 0x802c_0c20>),
        (0x802c_0df0, 12) => (0x0834_d182_1bba_b0bc, texture::fill_normal_map_sphere_13),
        (0x802c_0e20, 4) => (0xfa52_2a18_9d11_b3ba, finish::<176>),
        // make_linear_gradient
        (0x802c_0e30, 5) => (0xab36_bd33_88a8_dd97, enter::<5184, 0x802d_cd64>),
        (0x802c_0e44, 8) => (0xc970_f5ac_58e3_d1fb, texture::make_linear_gradient),
        (0x802c_0e6c, 3) => (
            0xe312_5d6a_b435_c747,
            shared::test_branch_23::<31, 0x802c_0e80>,
        ),
        (0x802c_0e78, 2) => (
            0x7fc1_f757_9f79_3e17,
            texture::make_linear_gradient_2::<4, 30, 0x802c_0e84>,
        ),
        (0x802c_0e84, 2) => (
            0x1750_b732_2434_ac73,
            shared::test_branch::<31, 0x802c_0e94>,
        ),
        (0x802c_0e8c, 2) => (
            0x97dc_ad73_a22b_802d,
            texture::make_linear_gradient_2::<6, 29, 0x802c_0e98>,
        ),
        (0x802c_0e98, 7) => (0x74aa_5770_6170_95fb, texture::make_linear_gradient_3),
        (0x802c_0eb4, 2) => (
            0x4487_eb59_97ef_7871,
            shared::test_branch::<23, 0x802c_111c>,
        ),
        (0x802c_0ebc, 7) => (0x709e_37de_8958_794e, texture::make_linear_gradient_4),
        (0x802c_0ed8, 3) => (0xf4f0_f2ce_43ac_aecc, texture::make_linear_gradient_5),
        (0x802c_0ee4, 7) => (0x62ef_90d2_0a85_18c1, texture::make_linear_gradient_6),
        (0x802c_0ee8, 6) => (0x690f_ae5b_d430_d88e, texture::make_linear_gradient_7),
        (0x802c_0f00, 8) => (
            0x1b32_b533_a2f5_5ca8,
            texture::make_linear_gradient_8::<1, 0x802c_0f24>,
        ),
        (0x802c_0f04, 7) => (
            0x9ff2_44d2_45a1_508f,
            texture::make_linear_gradient_9::<1, 0x802c_0f24>,
        ),
        (0x802c_0f20, 8) => (
            0xb35c_69dd_92b8_87f8,
            texture::make_linear_gradient_8::<2, 0x802c_0f44>,
        ),
        (0x802c_0f24, 7) => (
            0x1ef3_22fc_31d5_6fb7,
            texture::make_linear_gradient_9::<2, 0x802c_0f44>,
        ),
        (0x802c_0f40, 9) => (0x614e_a22b_451e_48d8, texture::make_linear_gradient_10),
        (0x802c_0f44, 8) => (0xedce_0972_b837_0c83, texture::make_linear_gradient_11),
        (0x802c_0f64, 3) => (0x0e2c_3e15_aa3e_6ba1, texture::make_linear_gradient_12),
        (0x802c_0f70, 3) => (
            0x6b98_cc1b_8265_f5d4,
            shared::test_branch_20::<30, 8, 30, 6, 0x802c_10cc>,
        ),
        (0x802c_0f7c, 2) => (0xeda1_82f7_3743_f908, texture::update_3::<4, 0x802c_0f98>),
        (0x802c_0f84, 4) => (
            0x8373_0309_d792_34dd,
            texture::update_4::<30, 3, 0x802c_0f98>,
        ),
        (0x802c_0f94, 3) => (
            0x324b_198e_663f_2f50,
            shared::test_branch_23::<4, 0x802c_10cc>,
        ),
        (0x802c_0fa0, 7) => (0xa902_9355_1d47_0aae, texture::make_linear_gradient_13),
        (0x802c_0fbc, 32) => (0xe5a9_b24a_935d_7a6b, texture::make_linear_gradient_14),
        (0x802c_103c, 32) => (0x31ad_1785_a905_af95, texture::make_linear_gradient_15),
        (0x802c_10bc, 4) => (0x1f44_d3be_9608_b8d1, texture::make_linear_gradient_16),
        (0x802c_10cc, 9) => (0x5743_18b1_77c9_d012, texture::make_linear_gradient_17),
        (0x802c_10f0, 11) => (0x5d4e_e71d_f692_0005, texture::make_linear_gradient_18),
        (0x802c_111c, 7) => (0xd333_cc56_3f79_8dda, texture::make_linear_gradient_19),
        (0x802c_1138, 4) => (0x9ad2_18b9_b87f_68af, texture::make_linear_gradient_20),
        (0x802c_1148, 3) => (0xce5f_1d39_fc74_0927, texture::make_linear_gradient_21),
        (0x802c_1154, 2) => (
            0x1750_df32_2434_f06b,
            shared::test_branch::<31, 0x802c_117c>,
        ),
        (0x802c_115c, 7) => (0x20f6_203b_7b93_d381, texture::make_linear_gradient_22),
        (0x802c_1198, 4) => (
            0x65ae_8e16_ebf5_d93c,
            texture::make_linear_gradient_23::<30, 29, 0x802c_1154>,
        ),
        (0x802c_119c, 3) => (
            0x8353_2f99_5375_5ac6,
            texture::make_linear_gradient_24::<30, 29, 0x802c_1154>,
        ),
        (0x802c_11a8, 4) => (
            0x03ca_36a7_b778_b6f2,
            texture::make_linear_gradient_23::<28, 27, 0x802c_1148>,
        ),
        (0x802c_11ac, 3) => (
            0x1051_38f2_36e4_f102,
            texture::make_linear_gradient_24::<28, 27, 0x802c_1148>,
        ),
        (0x802c_11b8, 2) => (0x5046_35e4_2b22_3c9b, resume::<24, 0x802c_0c20>),
        (0x802c_11c0, 2) => (0xcfb9_5579_5ff8_ba64, leave::<5184, 0x802d_cdb0>),
        (0x802c_11c8, 4) => (0x657a_41de_21c6_74ea, finish::<5184>),
        // alloc
        (0x802c_11e0, 8) => (0x3b93_e4d3_b5ba_3e75, texture::alloc),
        (0x802c_1208, 7) => (0x7695_f008_93b7_2621, texture::alloc_2),
        (0x802c_1224, 3) => (
            0x2277_e028_5795_bed0,
            shared::setup_call_26::<31, 0x802b_9270>,
        ),
        (0x802c_1230, 4) => (
            0xcb45_d2a0_cf50_cd4d,
            shared::store_call_17::<20, 3, 3, 0x802c_0b40>,
        ),
        (0x802c_1240, 9) => (0x0a62_ef4d_62fc_484a, texture::alloc_3),
        // set_color
        (0x802c_1280, 3) => (0x0223_b090_5c41_4b82, texture::set_color),
        (0x802c_128c, 2) => (0xcbc1_1441_66ec_6690, texture::set_color_2),
        (0x802c_1294, 2) => (
            0x400b_4bff_bf34_61c1,
            shared::test_branch_11::<0, 0x802c_12fc>,
        ),
        (0x802c_12a8, 21) => (0xba3c_2563_a045_003a, texture::set_color_3),
        (0x802c_12fc, 15) => (0x82cc_6867_3409_505c, texture::set_color_4),
        // draw_quad_normal
        (0x802c_1340, 10) => (0x8b90_e4fa_da3c_7b59, texture::draw_quad_normal),
        // draw_quad_line_strip_normal
        (0x802c_1370, 5) => (0xa669_a60b_3c5d_42d9, enter::<32, 0x802d_cd74>),
        (0x802c_1384, 9) => (0x276f_de72_3bd4_5211, texture::draw_quad_line_strip_normal),
        (0x802c_13a8, 13) => (
            0x1243_cc1a_bcac_0a19,
            texture::draw_quad_line_strip_normal_2,
        ),
        (0x802c_13dc, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // draw_circle_ypolygon_fan
        (0x802c_13f0, 17) => (0x5d73_a3ba_3428_0d71, texture::draw_circle_ypolygon_fan),
        (0x802c_1434, 22) => (0xf4db_f2a9_628d_e2bb, texture::draw_circle_ypolygon_fan_2),
        (0x802c_148c, 4) => (
            0x686c_7ecd_f1d2_1d82,
            shared::setup_call_3::<1, 56, 3, 30, 4, 5, 0x801c_1160>,
        ),
        (0x802c_149c, 5) => (0xb970_dbed_5a8a_fde6, texture::draw_circle_ypolygon_fan_3),
        (0x802c_14b0, 16) => (0x6439_7f34_f424_9629, texture::emit_fan_origin),
        (0x802c_14f0, 9) => (0xa0a5_ad43_ae1a_fe97, texture::draw_circle_ypolygon_fan_4),
        (0x802c_1514, 7) => (
            0xf36e_26f3_b8d7_8112,
            shared::store_call_18::<25, 92, 88, 29, 28, 30, 0x8023_7c40>,
        ),
        (0x802c_1530, 8) => (
            0xba41_b8b9_f425_ad3b,
            shared::store_call_19::<25, 84, 31, 80, 29, 28, 30, 0x8023_7bd0>,
        ),
        (0x802c_1550, 8) => (
            0xd512_57e1_8bb9_c2c1,
            texture::draw_circle_ypolygon_fan_5::<44, 48, 44, 52>,
        ),
        (0x802c_1570, 14) => (0x257d_8e8f_a85f_6c0d, texture::draw_circle_ypolygon_fan_6),
        (0x802c_15a8, 9) => (0x62e4_df51_104f_4b2d, texture::draw_circle_ypolygon_fan_7),
        (0x802c_15cc, 12) => (0xfd76_3307_7059_d058, texture::draw_circle_ypolygon_fan_8),
        (0x802c_15fc, 9) => (0xfc9b_cab5_6d02_e433, texture::draw_circle_ypolygon_fan_9),
        (0x802c_1620, 8) => (
            0x9d7f_b541_099e_ade5,
            texture::draw_circle_ypolygon_fan_5::<32, 24, 20, 28>,
        ),
        (0x802c_1640, 4) => (
            0x7970_acfd_9fb6_ad5d,
            shared::setup_call_3::<1, 20, 3, 30, 4, 5, 0x801c_1160>,
        ),
        (0x802c_1650, 18) => (0x1086_dc47_385a_2c6d, texture::draw_circle_ypolygon_fan_10),
        (0x802c_1698, 3) => (
            0xe641_4a16_04aa_7c39,
            shared::setup_call_13::<1, 8, 4, 0x801c_1470>,
        ),
        (0x802c_16a4, 9) => (0x38cd_9f28_be27_44f2, texture::draw_circle_ypolygon_fan_11),
        (0x802c_16c0, 2) => (
            0x74a2_e06d_3732_35f1,
            shared::test_branch_22::<25, 31, 0x802c_1514>,
        ),
        (0x802c_16c8, 14) => (0x21bd_c6a9_e2a0_3901, texture::draw_circle_ypolygon_fan_12),
        (0x802c_1700, 4) => (0xc392_20ff_0206_7bda, finish::<224>),
        // initialize
        (0x802c_1710, 7) => (0xb262_e250_7f93_bbc9, texture::initialize),
        (0x802c_1734, 12) => (0x673c_518d_6dd2_76b9, texture::initialize_2),
        (0x802c_1764, 10) => (
            0x69e2_2fa4_f4e7_13f0,
            shared::setup_call_23::<0x3e28, 0x4678>,
        ),
        (0x802c_178c, 3) => (0x17aa_f65d_3b33_8bf0, texture::initialize_3),
        (0x802c_1798, 2) => (0x5459_1f0b_d1be_af2c, resume::<30, 0x802c_2700>),
        (0x802c_17a0, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        _ => return None,
    })
}
