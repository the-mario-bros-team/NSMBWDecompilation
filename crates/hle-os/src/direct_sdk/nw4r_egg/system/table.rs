//! E1 system block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // init_sound_system
        (0x8027_b290, 14) => (0x9be6_3fe6_6659_6023, system::init_sound_system),
        (0x8027_b2c8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8027_b360, 5) => (0xd2fc_5b0b_55f8_4d83, enter::<32, 0x802d_cd70>),
        (0x8027_b374, 5) => (0x6d7a_dea7_ed7d_3d10, system::init_sound_system_2),
        (0x8027_b388, 4) => (0x20ed_3d12_1b5d_f137, system::init_sound_system_3),
        (0x8027_b3a8, 2) => (0x75f7_11ef_625d_77e7, system::init_sound_system_4),
        (0x8027_b3b4, 2) => (0x38db_b906_254f_a115, system::init_sound_system_5),
        (0x8027_b3bc, 2) => (
            0x400b_8fff_bf34_d54d,
            shared::test_branch_11::<0, 0x8027_b3e0>,
        ),
        (0x8027_b3e4, 2) => (
            0x5d32_35c7_0038_563c,
            shared::setup_call_14::<4, 0x8026_0fa0>,
        ),
        (0x8027_b414, 6) => (0x85e6_c53f_ab12_5740, system::init_sound_system_6),
        (0x8027_b42c, 3) => (0x8abe_db43_46ac_f540, system::init_sound_system_7),
        (0x8027_b438, 2) => (
            0xb0f0_2fab_aa83_0485,
            shared::inspect_call_8::<0x493c, 4, 0x8026_4c00>,
        ),
        (0x8027_b440, 2) => (
            0xfd99_5eb0_8090_e0d6,
            system::init_sound_system_8::<0x8026_4ae0>,
        ),
        (0x8027_b448, 2) => (
            0xb0ef_dfab_aa82_7c95,
            shared::inspect_call_8::<0x493c, 4, 0x8026_4c00>,
        ),
        (0x8027_b450, 2) => (
            0xed7a_4bf2_ab75_b74f,
            shared::setup_call_11::<31, 3, 0x8026_4ae0>,
        ),
        (0x8027_b458, 3) => (
            0x3354_f42f_7355_1663,
            shared::setup_call_5::<4, 28, 5, 31, 0x8026_4c10>,
        ),
        (0x8027_b464, 2) => (
            0x9013_d4cd_bac9_295c,
            shared::setup_call_11::<28, 30, 0x8028_2ef0>,
        ),
        (0x8027_b46c, 2) => (
            0xd43b_c790_6618_5c34,
            shared::inspect_call_8::<0x493c, 4, 0x8028_2fe0>,
        ),
        (0x8027_b474, 2) => (
            0x74fe_a2b8_2e32_d017,
            system::init_sound_system_8::<0x8028_2ef0>,
        ),
        (0x8027_b47c, 2) => (
            0xd43b_b790_6618_4104,
            shared::inspect_call_8::<0x493c, 4, 0x8028_2fe0>,
        ),
        (0x8027_b484, 2) => (
            0xb824_7008_cc7a_f57a,
            shared::setup_call_11::<31, 3, 0x8028_2ef0>,
        ),
        (0x8027_b48c, 3) => (
            0xca09_9036_11f1_7022,
            shared::setup_call_5::<4, 28, 5, 31, 0x8028_2ff0>,
        ),
        (0x8027_b49c, 2) => (
            0xafea_3bab_a9a4_3a3e,
            shared::inspect_call_8::<0x493c, 4, 0x8026_7d20>,
        ),
        (0x8027_b4a8, 2) => (
            0xafe9_afab_a9a3_4c5a,
            shared::inspect_call_8::<0x493c, 4, 0x8026_7d20>,
        ),
        (0x8027_b4b0, 2) => (
            0xee8d_8ff2_ac5f_93e2,
            shared::setup_call_11::<31, 3, 0x8026_7c40>,
        ),
        (0x8027_b4b8, 3) => (
            0xd1ce_7ed6_9ccd_8aa4,
            shared::setup_call_5::<4, 30, 5, 31, 0x8026_7d30>,
        ),
        (0x8027_b4c8, 6) => (0x985b_1a9c_4efd_b6c6, system::init_sound_system_9),
        (0x8027_b4e4, 4) => (0xd6c9_10e9_c248_6e8f, system::init_sound_system_10),
        (0x8027_b4f4, 2) => (0xb084_9e27_37ba_b7da, leave::<32, 0x802d_cdbc>),
        (0x8027_b4fc, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // construct_and_register_object_8027b5a0
        (0x8027_b5a0, 7) => (0xcffc_8bf3_7b1a_d567, system::construct_and_register_object),
        (0x8027_b5bc, 6) => (
            0x61d8_8ba1_0196_2d67,
            system::construct_and_register_object_2,
        ),
        (0x8027_b5d4, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // get_instance
        (0x8027_b5f0, 7) => (
            0x3f76_ef2a_73c1_8ecd,
            shared::store_branch_7::<0x4938, 0x8027_b68c>,
        ),
        (0x8027_b60c, 20) => (0x53c7_d02e_127b_3c75, system::get_instance),
        (0x8027_b65c, 2) => (
            0xaa69_27a7_49d1_a112,
            shared::setup_call_4::<31, 0x318, 3, 0x801b_4b20>,
        ),
        (0x8027_b664, 2) => (
            0x8e02_09c7_2863_a9c5,
            shared::setup_call_4::<31, 0x354, 3, 0x801b_2e20>,
        ),
        (0x8027_b66c, 6) => (0x88af_1ca6_9039_e50d, system::get_instance_2),
        (0x8027_b684, 9) => (0x201a_4900_f0b9_1cb5, system::get_instance_3),
        (0x8027_b68c, 7) => (0x14e7_fa31_a15c_49e3, system::get_instance_4),
        // create
        (0x8027_b720, 5) => (0xd324_e30b_561a_86af, enter::<32, 0x802d_cd70>),
        (0x8027_b734, 7) => (0x7be7_8c8e_8cf3_bb68, system::create),
        (0x8027_b758, 6) => (0xd6ad_2810_b25b_92a9, system::create_2),
        (0x8027_b7ec, 10) => (0x203e_8548_9867_ba08, system::create_3),
        (0x8027_b814, 3) => (
            0x524b_7047_c1f4_a425,
            shared::test_branch_3::<3, 31, 3, 0x8027_b828>,
        ),
        (0x8027_b820, 2) => (0x3f4a_5d85_d6fb_7ad1, resume::<26, 0x801b_5860>),
        (0x8027_b828, 5) => (0x812b_3e6a_789e_b645, system::create_4),
        (0x8027_b83c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // ax_callback_func
        (0x8027_b850, 8) => (0x4c9c_9937_27ba_5e09, system::ax_callback_func),
        (0x8027_b8f0, 5) => (0xc985_b159_9199_933b, system::ax_callback_func_2),
        (0x8027_b904, 4) => (0x6948_000c_f1d1_e718, system::ax_callback_func_3),
        (0x8027_b914, 2) => (
            0x4d3e_758a_bcc3_b617,
            shared::inspect_next_3::<30, 0x388, 30, 31, 0x8027_b934>,
        ),
        (0x8027_b91c, 6) => (0x7459_afb8_965b_ec89, system::ax_callback_func_4::<31, 16>),
        (0x8027_b934, 2) => (
            0x72d4_f6e7_515e_4899,
            shared::test_branch_4::<31, 30, 0x8027_b91c>,
        ),
        (0x8027_b944, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // sound_thread_func
        (0x8027_b960, 8) => (0x9ecc_f1ab_5d87_4f42, shared::store_call_11::<0x8026_0860>),
        (0x8027_b980, 4) => (0xa128_6c5a_941e_32bd, system::sound_thread_func),
        (0x8027_b990, 4) => (
            0xdffc_3672_561b_f52f,
            shared::setup_call_15::<29, 0x320, 1, 8, 0x801b_24c0>,
        ),
        (0x8027_b9a0, 3) => (0x9409_2661_11cb_5a77, system::sound_thread_func_2),
        (0x8027_b9ac, 2) => (0x44e6_8a28_2008_c8a2, resume::<29, 0x8027_baf0>),
        // frame_process
        (0x8027_baf0, 5) => (0xd317_ff0b_5610_2be7, enter::<32, 0x802d_cd74>),
        (0x8027_bb04, 4) => (
            0x6ea9_c237_28a6_8d69,
            shared::setup_call_3::<3, 0x354, 27, 3, 3, 28, 0x801b_2e60>,
        ),
        (0x8027_bb14, 3) => (
            0x99cf_38ab_2147_2dd9,
            shared::inspect_next_3::<27, 0x37c, 30, 31, 0x8027_bb38>,
        ),
        (0x8027_bb38, 2) => (
            0x72d4_f6e7_515e_4899,
            shared::test_branch_4::<31, 30, 0x8027_bb20>,
        ),
        (0x8027_bb44, 2) => (
            0xf83e_9940_96f7_69f4,
            shared::setup_call_11::<29, 3, 0x8026_4ae0>,
        ),
        (0x8027_bb58, 3) => (
            0x36d6_90c1_1b9d_e061,
            shared::inspect_next_4::<27, 0x388, 30, 31, 0x8027_bb7c>,
        ),
        (0x8027_bb64, 6) => (0xe6a3_d3f4_e66a_8822, system::ax_callback_func_4::<30, 12>),
        (0x8027_bb7c, 2) => (
            0xaae1_86d7_ec6b_bce6,
            shared::test_branch_4::<30, 31, 0x8027_bb64>,
        ),
        (0x8027_bb9c, 5) => (0x8a60_40d3_a14c_eebc, system::frame_process),
        (0x8027_bbc8, 2) => (
            0xaae1_86d7_ec6b_bce6,
            shared::test_branch_4::<30, 31, 0x8027_bbb0>,
        ),
        (0x8027_bbd0, 2) => (0x2e69_0edd_4afa_bd8a, resume::<28, 0x801b_2f40>),
        (0x8027_bbd8, 2) => (0xb066_6a27_37a1_61ef, leave::<32, 0x802d_cdc0>),
        (0x8027_bbe0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // ct
        (0x8027_be30, 4) => (0x1410_f730_3d2f_8c2f, shared::store_return_5),
        // read_strm_info
        (0x8027_be40, 9) => (0x8a21_0d10_6ce9_8f12, system::read_strm_info),
        (0x8027_be64, 3) => (0xd913_3509_7212_14d5, system::read_strm_info_2),
        (0x8027_be84, 2) => (0x8c0f_6c97_7cf0_5c44, system::read_strm_info_3),
        (0x8027_bea0, 32) => (0x09b5_7614_bdf2_0b1c, system::read_strm_info_4),
        (0x8027_bf20, 11) => (0x0965_4b1a_255b_9934, system::read_strm_info_5),
        // read_strm_track_info
        (0x8027_bf50, 14) => (0xe0c4_ae00_f9e1_dde3, system::read_strm_track_info),
        (0x8027_bf88, 3) => (0x7633_b411_b1b0_0eaf, system::read_strm_track_info_2),
        (0x8027_bf9c, 3) => (
            0x4709_67fc_6403_ee8c,
            shared::inspect_branch_2::<3, 1, 0x8027_bfb4>,
        ),
        (0x8027_bfa8, 2) => (
            0x4007_e1ff_bf31_77cc,
            shared::test_branch_11::<0, 0x8027_c0d4>,
        ),
        (0x8027_c0d4, 7) => (
            0x0708_d348_ed96_8928,
            system::read_strm_track_info_3::<30, 29, 4>,
        ),
        (0x8027_c0f0, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_c100>),
        (0x8027_c100, 9) => (0x3f9d_f375_dac6_8c4b, system::read_strm_track_info_4),
        (0x8027_c124, 4) => (0x1634_7ac6_0b73_9c60, system::read_strm_track_info_5),
        (0x8027_c134, 3) => (
            0x2a2a_3fee_41d3_3cf5,
            shared::test_branch_20::<5, 8, 5, 6, 0x8027_c1c8>,
        ),
        (0x8027_c1c8, 4) => (0xab98_3028_66b5_7a37, system::read_strm_track_info_6),
        (0x8027_c1d8, 6) => (0xc4e1_3606_f696_f55e, system::read_strm_track_info_7),
        (0x8027_c1f0, 8) => (
            0x4e41_1d0b_37d5_256d,
            shared::inspect_return_3::<36, 28, 24, 20, 32>,
        ),
        // load_file_header
        (0x8027_c210, 17) => (0x86f4_12ff_7727_7bd4, system::load_file_header),
        (0x8027_c254, 9) => (0x9772_32b4_0b99_e24d, system::load_file_header_2),
        (0x8027_c278, 2) => (0x7f16_d379_cdde_8b73, shared::test_branch_9::<0x8027_c288>),
        (0x8027_c288, 4) => (
            0xb4b9_67b3_36e5_f111,
            system::load_file_header_3::<29, 0x8027_c2a0>,
        ),
        (0x8027_c2a0, 3) => (
            0xeb99_3f80_c332_4835,
            system::load_file_header_4::<29, 0x8027_c2b4>,
        ),
        (0x8027_c2b4, 8) => (0x5eb5_7975_cd29_6a5e, system::load_file_header_5),
        (0x8027_c2dc, 3) => (0x164c_09ff_bbec_d669, system::load_file_header_6),
        (0x8027_c2f0, 10) => (0x431c_52b0_2666_abcf, system::load_file_header_7),
        (0x8027_c318, 7) => (0xaf8f_a11c_f158_addf, system::load_file_header_8),
        (0x8027_c334, 2) => (
            0x5363_db27_acc1_1b2f,
            shared::test_branch_21::<29, 0x8027_c344>,
        ),
        (0x8027_c344, 4) => (
            0xdaf1_e076_c59d_61ab,
            system::load_file_header_3::<31, 0x8027_c35c>,
        ),
        (0x8027_c35c, 3) => (
            0x70f7_399c_6a3c_dbe3,
            system::load_file_header_4::<31, 0x8027_c370>,
        ),
        (0x8027_c370, 8) => (0x328f_1179_27c0_3d4b, system::load_file_header_9),
        (0x8027_c390, 8) => (0x5a44_34fe_1e9c_03d7, system::load_file_header_10),
        (0x8027_c3b0, 9) => (
            0x41d0_46da_35dd_b431,
            shared::inspect_return_8::<132, 124, 120, 116, 112, 128>,
        ),
        // read_strm_info
        (0x8027_c430, 6) => (
            0x7981_67d4_e1b0_52c9,
            system::read_strm_info_6::<0x8027_c450>,
        ),
        (0x8027_c450, 2) => (
            0x0b31_119a_ec52_aa4c,
            shared::setup_call_4::<3, 4, 3, 0x8027_be40>,
        ),
        (0x8027_c458, 5) => (0xc76b_fbd8_1388_3f21, shared::inspect_return_10),
        // read_strm_track_info
        (0x8027_c470, 6) => (
            0x7981_67d4_e1b0_52c9,
            system::read_strm_info_6::<0x8027_c490>,
        ),
        (0x8027_c490, 2) => (
            0x0b27_619a_ec4a_ddb7,
            shared::setup_call_4::<3, 4, 3, 0x8027_bf50>,
        ),
        (0x8027_c498, 5) => (0xc76b_fbd8_1388_3f21, shared::inspect_return_10),
        // read_adpcm_info
        (0x8027_c4b0, 14) => (0xb6ba_0671_464c_fbc1, system::read_adpcm_info),
        (0x8027_c4f0, 4) => (0xfc8e_6f6d_a223_0fca, system::read_adpcm_info_2),
        (0x8027_c500, 3) => (0xeb8b_fcf5_311b_59f4, system::read_adpcm_info_3),
        (0x8027_c50c, 5) => (0xd998_1cb2_87a6_e7db, system::read_adpcm_info_4),
        (0x8027_c520, 3) => (0xbd0a_dc58_d6c5_bd7f, system::read_adpcm_info_5),
        (0x8027_c52c, 7) => (
            0x2b07_2ae4_e01f_db13,
            system::read_strm_track_info_3::<29, 28, 8>,
        ),
        (0x8027_c548, 6) => (0xf119_3ac3_351f_b0a6, system::read_adpcm_info_6),
        (0x8027_c560, 32) => (0x46fd_fe72_4b6e_70c5, system::read_adpcm_info_7),
        (0x8027_c5e0, 7) => (0x8a7b_32c0_dff7_3925, system::read_adpcm_info_8),
        // dt
        (0x8027_c910, 9) => (
            0x6f7e_9ce2_ec68_8bcb,
            shared::store_branch_8::<16, 20, 12, 8, 3, 0x8027_c94c>,
        ),
        (0x8027_c934, 2) => (
            0x5b6b_51ba_7b32_d086,
            shared::setup_call_14::<4, 0x8027_fd90>,
        ),
        (0x8027_c93c, 2) => (
            0x9152_7c29_dcb6_ebe3,
            shared::test_branch_18::<31, 0x8027_c94c>,
        ),
        (0x8027_c94c, 7) => (0x89be_991e_ef30_2753, shared::inspect_return_2),
        _ => return None,
    })
}
