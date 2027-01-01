//! E1 archive block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // read_group_info
        (0x8027_6660, 15) => (0xac14_b130_f714_c64d, archive::read_group_info),
        (0x8027_669c, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_66ac>),
        (0x8027_66ac, 3) => (
            0x933e_1ee5_c3c2_9c17,
            archive::read_group_info_2::<30, 0x8027_66c0>,
        ),
        (0x8027_66c0, 6) => (0x4153_330a_58ef_ffd5, archive::read_group_info_3),
        (0x8027_66d8, 3) => (
            0xe0e5_6fd3_ac33_56e0,
            shared::test_branch_17::<3, 30, 0x8027_66ec>,
        ),
        (0x8027_66ec, 4) => (0xc878_91e0_c61d_73f9, archive::read_group_info_4::<32, 36>),
        (0x8027_66fc, 3) => (
            0xe62f_d03a_7020_3450,
            shared::test_branch_17::<3, 31, 0x8027_6710>,
        ),
        (0x8027_6710, 4) => (0xd6a1_ccfc_6f79_df7d, archive::read_group_info_4::<8, 12>),
        (0x8027_6720, 20) => (0x9620_6c50_6089_5768, archive::read_group_info_5),
        // get_group_count
        (0x8027_6980, 7) => (0xa90f_a938_ab11_20f8, archive::get_group_count),
        (0x8027_699c, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_69ac>),
        (0x8027_69ac, 6) => (0xa656_62c3_fff9_dd24, archive::get_group_count_2),
        // ct
        (0x8027_7050, 9) => (0x11aa_2e14_d047_c8d2, archive::construct),
        (0x8027_7074, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // dt
        (0x8027_7090, 7) => (0x245b_d81c_a0ab_5fc6, shared::store_branch_4::<0x8027_70b8>),
        (0x8027_70ac, 2) => (
            0xfe92_1c46_36e6_e392,
            shared::test_branch_18::<4, 0x8027_70b8>,
        ),
        (0x8027_70b8, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // load_group
        (0x8027_70d0, 5) => (0xd605_5c2d_730b_ec15, enter::<80, 0x802d_cd64>),
        (0x8027_70e4, 6) => (0x280e_0f69_1776_f2c7, archive::load_group),
        (0x8027_70fc, 5) => (0xd86e_9cbd_8cbc_77db, archive::load_group_2::<0x8027_5a80>),
        (0x8027_7110, 3) => (
            0x7472_d391_8889_ccfe,
            shared::test_branch_17::<3, 29, 0x8027_7140>,
        ),
        (0x8027_7140, 4) => (0x7cf6_9e26_3075_c8ea, shared::inspect_call_4::<80>),
        (0x8027_7150, 2) => (0xd772_d8b6_4e46_a833, result::<true, 0x8027_7174>),
        (0x8027_7158, 5) => (0xa81f_5395_bc3e_7a61, callback::<29, 44>),
        (0x8027_716c, 2) => (0xb0a3_48a9_23b2_8cde, result::<false, 0x8027_71a0>),
        (0x8027_71a0, 5) => (0x28ab_474e_d0be_e55d, callback::<29, 64>),
        (0x8027_71b4, 6) => (
            0xe5e5_01e5_6452_969e,
            shared::inspect_call_5::<25, 12, 4, 3, 3, 25>,
        ),
        (0x8027_71cc, 3) => (
            0xa926_e5b6_7a6a_8ad0,
            shared::test_branch_17::<3, 27, 0x8027_7204>,
        ),
        (0x8027_7204, 3) => (
            0x3a18_07fb_7939_7f4f,
            shared::store_branch_5::<0x21c, 29, 24, 0x8027_727c>,
        ),
        (0x8027_7210, 5) => (0x28ab_474e_d0be_e55d, callback::<29, 64>),
        (0x8027_7224, 7) => (
            0xb30c_cebc_ffa6_0951,
            shared::inspect_call_6::<29, 20, 4, 27, 5, 3, 3, 29>,
        ),
        (0x8027_7240, 2) => (0x9f50_8ea9_19e2_f57c, shared::test_branch_8::<0x8027_7320>),
        (0x8027_7320, 6) => (0x965f_afd2_ee61_baf9, archive::load_group_3),
        (0x8027_7338, 2) => (0xb0a3_48a9_23b2_8cde, result::<false, 0x8027_736c>),
        (0x8027_736c, 3) => (
            0xcc49_c1bb_9db2_705f,
            shared::inspect_branch_7::<1, 28, 0, 0x8027_7658>,
        ),
        (0x8027_7378, 5) => (0xd871_fcbd_8cbf_50d2, archive::load_group_2::<0x8027_5ba0>),
        (0x8027_738c, 3) => (
            0x02c0_afe6_17e3_503d,
            shared::test_branch_17::<3, 28, 0x8027_73d8>,
        ),
        (0x8027_73d8, 4) => (0x7cf6_9e26_3075_c8ea, shared::inspect_call_4::<80>),
        (0x8027_73e8, 2) => (0xd772_d8b6_4e46_a833, result::<true, 0x8027_740c>),
        (0x8027_73f0, 5) => (0x47ce_3a2b_5bd8_2e62, callback::<28, 44>),
        (0x8027_7404, 2) => (0xb0a3_74a9_23b2_d7a2, result::<false, 0x8027_7454>),
        (0x8027_7454, 5) => (0x2224_7437_8003_eab6, callback::<28, 64>),
        (0x8027_7468, 6) => (
            0xe5e5_01e5_6452_969e,
            shared::inspect_call_5::<25, 12, 4, 3, 3, 25>,
        ),
        (0x8027_7480, 3) => (
            0xd2e4_7839_3b93_a4d7,
            shared::test_branch_17::<3, 26, 0x8027_74d4>,
        ),
        (0x8027_74d4, 3) => (
            0x8fc8_aeb1_3ebf_4cb7,
            shared::store_branch_5::<0x21c, 28, 24, 0x8027_7564>,
        ),
        (0x8027_74e0, 5) => (0x2224_7437_8003_eab6, callback::<28, 64>),
        (0x8027_74f4, 7) => (
            0xa095_f988_68ca_2f02,
            shared::inspect_call_6::<28, 20, 4, 26, 5, 3, 3, 28>,
        ),
        (0x8027_7510, 2) => (0x9f53_98a9_19e5_3c51, shared::test_branch_8::<0x8027_7624>),
        (0x8027_7624, 4) => (0x992a_ed71_00c3_fac0, archive::load_group_4),
        (0x8027_7634, 3) => (0x9723_cd3b_9b30_8200, archive::load_group_5),
        (0x8027_7640, 5) => (0x3ac6_094f_9036_d086, callback::<28, 16>),
        (0x8027_7664, 2) => (
            0x1dca_ba16_d89f_9681,
            shared::test_branch::<29, 0x8027_7680>,
        ),
        (0x8027_766c, 5) => (0x3ad5_e792_84b2_bbcd, callback::<29, 16>),
        (0x8027_7680, 2) => (0xcff8_093d_a2a6_b941, resume::<31, 0x801b_2f40>),
        (0x8027_7688, 3) => (
            0x050e_a550_e515_7a24,
            shared::setup_call::<1, 80, 3, 27, 11, 0x802d_cdb0>,
        ),
        (0x8027_7694, 4) => (0x80c8_f543_e281_6d7a, finish::<80>),
        // ct
        (0x8027_76b0, 32) => (0xc2e1_037b_5b33_78ff, archive::construct_2),
        (0x8027_7730, 5) => (0xda92_b201_2702_b925, archive::construct_3),
        (0x8027_7744, 7) => (
            0x619b_1c3b_3d98_ba2e,
            archive::construct_4::<116, 108, 124, 112, 120>,
        ),
        (0x8027_7760, 7) => (
            0xb94c_45ea_0832_fe72,
            archive::construct_4::<156, 148, 164, 152, 160>,
        ),
        (0x8027_777c, 12) => (0x36f4_241c_4304_97e0, archive::construct_5),
        (0x8027_77ac, 2) => (
            0xb5f6_5f51_bd7e_dad5,
            shared::setup_call_11::<4, 30, 0x8026_8d50>,
        ),
        (0x8027_77b4, 7) => (0x89be_991e_ef30_2753, shared::inspect_return_2),
        // is_available
        (0x8027_7a90, 3) => (
            0x4775_07d0_51c5_f9a7,
            shared::inspect_branch_13::<3, 16, 3, 0x8027_7aa4>,
        ),
        (0x8027_7a9c, 2) => (0x70c5_385f_517c_34d3, shared::setup_return_2),
        // update
        (0x8027_83c0, 5) => (0xac33_68db_bfec_2d1a, enter::<4688, 0x802d_cd70>),
        (0x8027_83d4, 4) => (0x22a5_35f3_5d65_ae07, archive::update),
        (0x8027_83e4, 3) => (0xc628_6543_271f_c5ca, archive::update_2),
        (0x8027_83f0, 5) => (
            0x51b8_2f48_5c38_7ae4,
            shared::inspect_branch_3::<27, 100, 26, 31, 60, 0x8027_83e4>,
        ),
        (0x8027_83f8, 3) => (
            0x370c_d350_b94f_b67c,
            shared::inspect_branch_4::<31, 60, 26, 0x8027_83e4>,
        ),
        (0x8027_8404, 3) => (0x1b39_36cc_6ed9_6736, archive::update_3::<72, 0x8027_8524>),
        (0x8027_8410, 3) => (
            0x2e8b_7c22_0970_c799,
            shared::setup_call_13::<31, 84, 29, 0x801b_2e60>,
        ),
        (0x8027_841c, 8) => (
            0x5cbb_b7ff_8f0a_e631,
            archive::update_4::<0xc38, 0x8027_7850, 0x8027_7870>,
        ),
        (0x8027_8440, 5) => (0xb3d9_6125_98cc_ecf8, archive::update_5::<76, 72, 40, 27>),
        (0x8027_8454, 5) => (
            0xff66_1386_a3b1_cb51,
            archive::update_6::<27, 88, 160, 0x8027_8470>,
        ),
        (0x8027_8470, 10) => (0xb6d4_7057_0f0a_649c, archive::update_7::<0xc38, 44, 27>),
        (0x8027_8498, 3) => (
            0xf03e_f268_3765_5a2d,
            shared::inspect_branch_13::<31, 72, 0, 0x8027_8440>,
        ),
        (0x8027_84a4, 6) => (
            0xe0ba_a45c_b073_5a96,
            archive::update_8::<0xc38, 76, 0x8027_84f4>,
        ),
        (0x8027_84b0, 3) => (
            0xbac1_363e_6e8e_621f,
            shared::inspect_branch_12::<27, 0, 0x8027_84f4>,
        ),
        (0x8027_84c0, 5) => (0x7d9d_0675_065a_8ce7, archive::update_9::<27, 48, 26>),
        (0x8027_84d4, 5) => (
            0xa8c1_79a5_e7a3_5f0d,
            shared::store_call_10::<52, 30, 31, 72, 26>,
        ),
        (0x8027_84e8, 3) => (
            0xe42e_ec3b_11a7_a091,
            shared::inspect_branch::<27, 0, 0x8027_84c0>,
        ),
        (0x8027_84f4, 4) => (0xc4c5_7a12_0f2c_8cb1, archive::update_10::<0x8027_84b0>),
        (0x8027_8504, 6) => (
            0x2114_3d69_bf29_1173,
            archive::update_11::<0xc38, 0x8027_7870>,
        ),
        (0x8027_851c, 2) => (0xe031_3942_ae23_a313, resume::<29, 0x801b_2f40>),
        (0x8027_8524, 3) => (0x1383_0dfc_5604_976e, archive::update_3::<112, 0x8027_8644>),
        (0x8027_8530, 3) => (
            0x0a3c_93a2_825a_42a2,
            shared::setup_call_13::<31, 124, 29, 0x801b_2e60>,
        ),
        (0x8027_853c, 8) => (
            0x7fdf_6c92_8182_684e,
            archive::update_4::<0x638, 0x8027_78d0, 0x8027_78f0>,
        ),
        (0x8027_8560, 5) => (0x915a_905e_125e_92b7, archive::update_5::<116, 112, 24, 26>),
        (0x8027_8574, 5) => (
            0xb5b9_4b1d_ca69_64f1,
            archive::update_6::<26, 88, 160, 0x8027_8590>,
        ),
        (0x8027_8590, 10) => (0x605e_59dd_58a7_7b45, archive::update_7::<0x638, 28, 26>),
        (0x8027_85b8, 3) => (
            0xea05_5998_1fd3_d125,
            shared::inspect_branch_13::<31, 112, 0, 0x8027_8560>,
        ),
        (0x8027_85c4, 6) => (
            0xc0d9_9143_4805_fee4,
            archive::update_8::<0x638, 116, 0x8027_8614>,
        ),
        (0x8027_85d0, 3) => (
            0xbac1_363e_6e8e_621f,
            shared::inspect_branch_12::<27, 0, 0x8027_8614>,
        ),
        (0x8027_85e0, 5) => (0xdc82_34e8_f474_084a, archive::update_9::<27, 32, 26>),
        (0x8027_85f4, 5) => (
            0x7e8f_4bcb_33e3_bd52,
            shared::store_call_10::<36, 30, 31, 112, 26>,
        ),
        (0x8027_8608, 3) => (
            0xe42e_ec3b_11a7_a091,
            shared::inspect_branch::<27, 0, 0x8027_85e0>,
        ),
        (0x8027_8614, 4) => (0xc4c5_7a12_0f2c_8cb1, archive::update_10::<0x8027_85d0>),
        (0x8027_8624, 6) => (
            0xf2e4_7d91_de33_4920,
            archive::update_11::<0x638, 0x8027_78f0>,
        ),
        (0x8027_863c, 2) => (0xe03b_4942_ae2c_12c8, resume::<29, 0x801b_2f40>),
        (0x8027_8644, 3) => (0x8b19_72da_14bf_cb46, archive::update_3::<152, 0x8027_8764>),
        (0x8027_8764, 2) => (0x2977_5386_f919_dd6e, leave::<4688, 0x802d_cdbc>),
        (0x8027_876c, 4) => (0x69d5_d88d_9813_2d06, finish::<4688>),
        // load_group
        (0x8027_9b70, 14) => (
            0x9af5_9d2f_0421_97f1,
            shared::store_branch_6::<
                0x240,
                0x244,
                0x23c,
                0x238,
                0x234,
                0x230,
                16,
                3,
                4,
                5,
                6,
                0x8027_9bb0,
            >,
        ),
        (0x8027_9bb0, 2) => (0xda4f_242d_3ce6_e4b8, resume::<0, 0x8027_56b0>),
        (0x8027_9bb8, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_9bc8>),
        (0x8027_9bc8, 2) => (
            0x12ee_d807_1754_88f7,
            shared::inspect_call::<28, 16, 3, 0x8027_5710>,
        ),
        (0x8027_9bd0, 2) => (
            0x001a_7d69_3bb3_6dff,
            shared::test_branch_19::<29, 3, 0x8027_9be0>,
        ),
        (0x8027_9be0, 3) => (
            0x660e_623c_e0c5_c65a,
            shared::inspect_branch_13::<28, 20, 3, 0x8027_9bf4>,
        ),
        (0x8027_9bf4, 3) => (
            0x34c7_4f7a_c860_439a,
            archive::read_group_info_2::<29, 0x8027_9c08>,
        ),
        (0x8027_9c08, 5) => (0x1f38_a575_a7d5_6d23, archive::load_group_6),
        (0x8027_9c24, 2) => (
            0x61f8_6e89_1894_74e9,
            shared::test_branch_16::<30, 0x8027_9c34>,
        ),
        (0x8027_9c34, 3) => (0x72f6_31d8_ac98_ce7b, archive::load_group_7),
        (0x8027_9c40, 6) => (0x2005_462c_4a54_c1c2, archive::load_group_8),
        (0x8027_9c58, 2) => (0xb0a3_20a9_23b2_48e6, result::<false, 0x8027_9c74>),
        (0x8027_9c74, 3) => (
            0xb1be_fc7a_7076_0ad2,
            shared::inspect_branch_7::<28, 20, 4, 0x8027_9c8c>,
        ),
        (0x8027_9c80, 7) => (0x03ba_3838_ef6d_3c65, archive::load_group_9),
        (0x8027_9c9c, 6) => (0x5a34_644e_dc40_9c2f, archive::load_group_10),
        (0x8027_9cb4, 9) => (
            0x783a_01b1_385d_e25d,
            shared::inspect_return_8::<0x244, 0x23c, 0x238, 0x234, 0x230, 0x240>,
        ),
        // is_loaded_group
        (0x8027_9d50, 3) => (
            0xc0a7_3454_63b2_4afb,
            shared::inspect_branch_13::<3, 20, 3, 0x8027_9d64>,
        ),
        (0x8027_9d64, 3) => (
            0x31cf_b4cd_b3f5_5851,
            archive::read_group_info_2::<4, 0x8027_9d78>,
        ),
        (0x8027_9d78, 7) => (0x9cdf_c188_564d_f4ef, archive::is_loaded_group),
        // ct
        (0x8027_a250, 10) => (0x0aa1_3417_ad4d_2194, archive::construct_6),
        (0x8027_a278, 2) => (
            0x5d31_8de7_7ff3_74b2,
            shared::setup_call_4::<31, 4, 3, 0x801b_2e20>,
        ),
        (0x8027_a280, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // create
        (0x8027_a310, 2) => (
            0x8ecd_3f3a_e141_36c5,
            shared::setup_next::<3, 28, 3, 0x8026_a010>,
        ),
        // alloc_tagged_record_8027a330
        (0x8027_a330, 11) => (0x736a_a387_7e4c_98b6, archive::alloc_tagged_record),
        (0x8027_a35c, 6) => (0x9add_d14e_0a52_b01c, archive::alloc_tagged_record_2),
        (0x8027_a374, 3) => (
            0x43f9_5d36_7c3f_c9df,
            shared::setup_call_5::<30, 3, 3, 31, 0x801b_2f40>,
        ),
        (0x8027_a380, 8) => (
            0xf5bc_f4c2_d6e3_c7d7,
            shared::inspect_return_9::<28, 24, 20, 36, 32, 30>,
        ),
        // alloc
        (0x8027_a3a0, 5) => (0xd33d_af0b_5630_7334, enter::<32, 0x802d_cd74>),
        (0x8027_a3b4, 7) => (0xbb23_4528_b91e_fd19, archive::alloc),
        (0x8027_a3d0, 5) => (0x3a97_9e72_dfcd_d975, archive::alloc_2),
        (0x8027_a3e4, 3) => (
            0x43f9_ed36_7c40_be8f,
            shared::setup_call_5::<30, 3, 3, 31, 0x801b_2f40>,
        ),
        (0x8027_a3f0, 3) => (
            0x6e74_57ce_9bfc_94f6,
            shared::setup_call::<1, 32, 3, 30, 11, 0x802d_cdc0>,
        ),
        (0x8027_a3fc, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // save_state
        (0x8027_a410, 9) => (0xacbf_3c0f_0b03_2277, archive::save_state),
        (0x8027_a434, 2) => (
            0xb8e6_f042_fd5f_65ee,
            shared::setup_call_4::<30, 28, 3, 0x8026_a350>,
        ),
        (0x8027_a43c, 3) => (
            0x43fd_5936_7c43_abea,
            shared::setup_call_5::<30, 3, 3, 31, 0x801b_2f40>,
        ),
        (0x8027_a448, 7) => (0x89be_991e_ef30_2753, shared::inspect_return_2),
        // update
        (0x8027_a750, 8) => (0x7bb6_39b7_cd0a_69fb, shared::store_call_11::<0x8027_b5f0>),
        (0x8027_a770, 2) => (
            0xd5c8_1036_cc6e_9fd0,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_a778, 3) => (
            0x237a_e6cf_da0c_bcb1,
            shared::inspect_next_3::<29, 4, 30, 31, 0x8027_a794>,
        ),
        (0x8027_a784, 4) => (
            0x6969_0e95_6662_5f6e,
            shared::inspect_call_7::<31, 248, 0x8026_67f0>,
        ),
        (0x8027_a794, 2) => (
            0x72d4_fee7_515e_5631,
            shared::test_branch_4::<31, 30, 0x8027_a784>,
        ),
        (0x8027_a79c, 2) => (0x44e9_9228_200b_0c11, resume::<29, 0x8027_aa00>),
        (0x8027_a7a8, 2) => (
            0xd5c4_6c36_cc6b_534d,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_a7b0, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // detail_sort_priority_list
        (0x8027_aa00, 5) => (0x7c96_d507_491a_129a, enter::<48, 0x802d_cd74>),
        (0x8027_aa14, 2) => (
            0xb8c3_bc08_cd01_ef17,
            shared::setup_call_11::<31, 3, 0x8027_b5f0>,
        ),
        (0x8027_aa1c, 2) => (
            0xd5c0_b036_cc67_de02,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_aa24, 3) => (0xd47b_4fed_84f2_0b76, archive::detail_sort_priority_list),
        (0x8027_aa34, 2) => (
            0xd5bd_1436_cc64_9f17,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_aa40, 3) => (0x9747_2b19_360d_525a, archive::detail_sort_priority_list_2),
        (0x8027_aa4c, 9) => (0x06e4_ece5_47f2_0002, archive::detail_sort_priority_list_3),
        (0x8027_aa70, 6) => (0x23a6_27c7_1202_c470, archive::detail_sort_priority_list_4),
        (0x8027_aa88, 5) => (0xb5cf_9c06_de63_94c1, archive::detail_sort_priority_list_5),
        (0x8027_aa90, 3) => (0x95f4_0344_3e09_acb3, archive::detail_sort_priority_list_6),
        (0x8027_aa9c, 5) => (0xf6f4_34d3_96e1_5cb9, archive::update_5::<16, 12, 20, 29>),
        (0x8027_aab0, 5) => (
            0xc229_3e41_1b30_d0dd,
            archive::update_6::<29, 104, 176, 0x8027_aacc>,
        ),
        (0x8027_aacc, 9) => (0x08a6_bde7_5a3b_a3c9, archive::detail_sort_priority_list_7),
        (0x8027_aaf0, 3) => (
            0x4d95_ad74_65e6_d3a5,
            shared::inspect_branch_13::<31, 12, 0, 0x8027_aa9c>,
        ),
        (0x8027_aafc, 7) => (0xe897_cc1e_5f3a_33eb, archive::detail_sort_priority_list_8),
        (0x8027_ab0c, 3) => (
            0xd3cd_9126_929f_ae05,
            shared::inspect_branch_12::<29, 0, 0x8027_ab50>,
        ),
        (0x8027_ab1c, 5) => (0x0607_8b27_e4ed_b14c, archive::update_9::<29, 12, 28>),
        (0x8027_ab30, 5) => (
            0x847f_e224_3d14_790c,
            shared::store_call_10::<8, 30, 31, 12, 28>,
        ),
        (0x8027_ab44, 3) => (
            0x65e0_a719_3f40_2e63,
            shared::inspect_branch::<29, 0, 0x8027_ab1c>,
        ),
        (0x8027_ab50, 4) => (0xf459_558c_db55_91bb, archive::detail_sort_priority_list_9),
        (0x8027_ab64, 2) => (
            0xd5b5_e836_cc5e_35a5,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_ab6c, 2) => (0xe30d_f7aa_7dbe_74a8, leave::<48, 0x802d_cdc0>),
        (0x8027_ab74, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        _ => return None,
    })
}
