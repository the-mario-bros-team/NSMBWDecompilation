//! E1 storage block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // set_global_sda_48a0_b236_802b1c80
        (0x802b_1c80, 3) => (
            0xc796_af19_96bb_7a0b,
            shared::store_return_3::<0x48c0, 0x48a0>,
        ),
        // set_global_sda_4898_b236_802b1d50
        (0x802b_1d50, 3) => (
            0xd434_4c18_20b8_6453,
            shared::store_return_3::<0x48c0, 0x4898>,
        ),
        // ct
        (0x802b_4d30, 21) => (0xda42_a987_05ac_0d93, storage::construct),
        (0x802b_4d84, 2) => (
            0x50f2_64e7_77ff_b49b,
            shared::setup_call_4::<31, 4, 3, 0x801c_04d0>,
        ),
        (0x802b_4d8c, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // bind
        (0x802b_62a0, 3) => (
            0xe592_d717_e9aa_dda5,
            shared::inspect_next_3::<3, 4, 0, 5, 0x802b_62c8>,
        ),
        (0x802b_62b0, 3) => (
            0x9bec_2ad7_1a55_2d64,
            shared::inspect_branch_23::<5, 4, 3, 0x802b_62c4>,
        ),
        (0x802b_62bc, 2) => (0x3865_0836_7a4e_caad, shared::setup_return_3::<5>),
        (0x802b_62c4, 3) => (
            0x91df_468b_f607_7750,
            shared::inspect_branch_24::<5, 0, 0x802b_62b0>,
        ),
        (0x802b_62c8, 2) => (
            0xb005_a81b_117e_8f0f,
            shared::test_branch_4::<5, 0, 0x802b_62b0>,
        ),
        (0x802b_62d0, 2) => (0x70c5_385f_517c_34d3, shared::setup_return_2),
        (0x802b_62e0, 3) => (
            0xe592_df17_e9aa_eb3d,
            shared::inspect_next_3::<3, 4, 0, 5, 0x802b_6310>,
        ),
        (0x802b_62f0, 5) => (0x7264_5875_27ec_8743, storage::bind),
        (0x802b_6304, 2) => (0x3865_0836_7a4e_caad, shared::setup_return_3::<5>),
        (0x802b_630c, 3) => (
            0x91df_1e8b_f607_3358,
            shared::inspect_branch_24::<5, 0, 0x802b_62f0>,
        ),
        (0x802b_6310, 2) => (
            0xb005_801b_117e_4b17,
            shared::test_branch_4::<5, 0, 0x802b_62f0>,
        ),
        (0x802b_6318, 2) => (0x70c5_385f_517c_34d3, shared::setup_return_2),
        // ct
        (0x802b_63f0, 4) => (0xc0ca_b448_5035_46d2, storage::construct_2),
        // find_name_resource
        (0x802b_6410, 12) => (0x60a0_cd1e_6e02_7cfe, storage::find_name_resource),
        (0x802b_6444, 3) => (
            0xa587_c3c3_847f_e735,
            shared::inspect_branch_7::<1, 16, 0, 0x802b_6484>,
        ),
        (0x802b_6484, 3) => (
            0xc9d6_0327_71b2_3e0a,
            shared::inspect_call_9::<1, 20, 3, 30, 4, 0x802e_886c>,
        ),
        (0x802b_6490, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802b_64a0>),
        (0x802b_6498, 2) => (
            0x7e69_b600_dfba_53b5,
            shared::inspect_next_2::<1, 12, 31, 0x802b_64b4>,
        ),
        (0x802b_64a0, 3) => (
            0x28e1_ea18_786a_c201,
            shared::setup_call_16::<24, 1, 8, 0x8019_ff80>,
        ),
        (0x802b_64ac, 2) => (0xad46_dea9_20d7_0445, result::<false, 0x802b_6444>),
        (0x802b_64b4, 2) => (
            0xfc7d_4064_055d_0347,
            shared::setup_call_4::<1, 24, 3, 0x801a_0040>,
        ),
        (0x802b_64bc, 8) => (
            0xb7c7_b469_d81f_098f,
            shared::inspect_return_9::<60, 56, 52, 68, 64, 31>,
        ),
        // ct
        (0x802b_6620, 6) => (0x6130_6ea2_e470_2234, shared::store_call_2::<0x802b_63f0>),
        (0x802b_6638, 15) => (0x3ff8_c009_5b36_5583, storage::construct_3),
        (0x802b_7380, 6) => (0xd732_df8d_7918_1b8c, shared::store_call_2::<0x802b_a2d0>),
        (0x802b_7398, 11) => (0x9a4b_95a0_a266_f1d9, storage::construct_4),
        (0x802b_73c4, 2) => (0x1ed4_b222_76fc_c21a, resume::<31, 0x802b_7540>),
        (0x802b_73cc, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // init_handle
        (0x802b_7460, 10) => (0x62b9_cdef_ce34_0be2, storage::init_handle),
        (0x802b_7488, 4) => (0x0db0_4363_dae2_1633, storage::init_handle_2),
        (0x802b_7498, 2) => (
            0x745d_c3c1_a7dd_d3b8,
            shared::store_next::<30, 16, 31, 0x802b_74a8>,
        ),
        (0x802b_74a8, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // find_archive
        (0x802b_74c0, 11) => (0xfa7c_8857_fb7b_54be, storage::find_archive),
        (0x802b_74ec, 3) => (
            0x37a4_ebfb_b15a_b67c,
            storage::find_archive_2::<0x802b_750c>,
        ),
        (0x802b_74f8, 3) => (
            0x715b_4b01_dd20_3702,
            shared::inspect_branch_15::<3, 24, 29, 0, 0x802b_750c>,
        ),
        (0x802b_750c, 2) => (
            0x363f_c19b_dda2_f7eb,
            shared::setup_call_4::<31, 0x3860, 3, 0x8022_8ff0>,
        ),
        (0x802b_7514, 3) => (
            0x443a_f3bc_d585_78e2,
            shared::test_branch_17::<3, 4, 0x802b_74f8>,
        ),
        (0x802b_7520, 8) => (
            0xf5bc_f4c2_d6e3_c7d7,
            shared::inspect_return_9::<28, 24, 20, 36, 32, 30>,
        ),
        // append_list
        (0x802b_7540, 8) => (0x645d_6b34_2628_3c82, storage::append_list),
        (0x802b_7578, 4) => (0x73d6_a861_a8e6_9a2f, storage::append_list_2),
        (0x802b_7588, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // mount
        (0x802b_75b0, 11) => (0x436e_a3d8_cfed_de43, shared::store_call_6::<0x802b_74c0>),
        (0x802b_75dc, 3) => (
            0xe62f_743a_701f_97fc,
            shared::test_branch_17::<3, 31, 0x802b_764c>,
        ),
        (0x802b_75e8, 4) => (0x03c2_82d5_5e6b_7829, storage::mount),
        (0x802b_75f8, 3) => (
            0x524b_7047_c1f4_a425,
            shared::test_branch_3::<3, 31, 3, 0x802b_760c>,
        ),
        (0x802b_7608, 5) => (0x70de_2069_17e1_4306, storage::mount_2),
        (0x802b_761c, 2) => (0xb0a3_40a9_23b2_7f46, result::<false, 0x802b_7658>),
        (0x802b_7658, 9) => (0x61b9_99af_16db_fd67, shared::inspect_return_5::<31>),
        // ct
        (0x802b_7b00, 11) => (0x67d8_43b4_7970_001b, storage::construct_5),
        (0x802b_7b2c, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // dt
        (0x802b_7b50, 9) => (
            0x6f7e_cce2_ec68_dd5b,
            shared::store_branch_8::<16, 20, 12, 8, 3, 0x802b_7b9c>,
        ),
        (0x802b_7b74, 6) => (0xff7c_77ab_829f_73fe, storage::destroy),
        (0x802b_7b8c, 2) => (
            0x9152_7c29_dcb6_ebe3,
            shared::test_branch_18::<31, 0x802b_7b9c>,
        ),
        (0x802b_7b9c, 7) => (0x89be_991e_ef30_2753, shared::inspect_return_2),
        // initiate
        (0x802b_7bc0, 8) => (0xbfe4_1588_8d1c_cae3, storage::initiate),
        (0x802b_7be0, 2) => (
            0xe505_e368_1907_fe37,
            shared::setup_call_4::<31, 32, 3, 0x801b_2e20>,
        ),
        (0x802b_7be8, 4) => (
            0x07ff_49d7_ff1b_b6ec,
            shared::setup_call_15::<31, 160, 31, 192, 0x801b_2390>,
        ),
        (0x802b_7bf8, 4) => (
            0x38f1_552b_427d_e3dc,
            shared::setup_call_15::<31, 124, 31, 156, 0x801b_2390>,
        ),
        (0x802b_7c08, 8) => (0xafed_4177_1702_dd26, shared::store_return_7::<196, 56>),
        // open
        (0x802b_7c30, 8) => (
            0x57c8_79e7_0451_934b,
            shared::store_branch_2::<4, 0x802b_7c90>,
        ),
        (0x802b_7c50, 2) => (
            0xc646_a01b_cc5e_f5b0,
            shared::test_branch_27::<4, 0x802b_7c90>,
        ),
        (0x802b_7c58, 3) => (
            0xf243_e30c_5f49_7b7c,
            shared::setup_call::<31, 60, 3, 4, 4, 0x801c_a990>,
        ),
        (0x802b_7c64, 5) => (0x10bf_4839_c56c_3caf, storage::open),
        (0x802b_7c78, 4) => (0x67e8_99bf_5938_016a, storage::open_2),
        (0x802b_7c88, 2) => (
            0xaef9_4a17_e243_d47d,
            shared::setup_call_4::<31, 60, 3, 0x801c_ee90>,
        ),
        (0x802b_7c90, 6) => (0x27b0_844a_0024_907b, storage::open_3),
        // forward_converted_value_802b7cb0
        (0x802b_7cb0, 7) => (0x9f72_eaa0_8562_f7ac, storage::forward_converted_value),
        (0x802b_7ccc, 6) => (
            0x203b_07f9_0882_bca8,
            shared::inspect_call_5::<31, 32, 4, 3, 3, 31>,
        ),
        (0x802b_7ce4, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // close
        (0x802b_7d10, 8) => (0xda74_21de_c1bc_821e, storage::close),
        (0x802b_7d30, 2) => (
            0xadee_3463_2238_fc63,
            shared::setup_call_4::<3, 60, 3, 0x801c_aa00>,
        ),
        (0x802b_7d38, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x802b_7d58>),
        (0x802b_7d40, 6) => (0x4352_9069_7be8_d630, storage::close_2),
        (0x802b_7d58, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // run_locked_job_802b7d70
        (0x802b_7d70, 13) => (0xf18b_ca2c_4718_0e2e, storage::run_locked_job),
        (0x802b_7da4, 3) => (
            0x9e7e_3089_9c19_8b02,
            shared::inspect_branch_7::<28, 196, 0, 0x802b_7dc0>,
        ),
        (0x802b_7dc4, 10) => (0x01f7_d43a_06a1_f70b, storage::run_locked_job_2),
        (0x802b_7dec, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x802b_7e00>),
        (0x802b_7df4, 2) => (0x50aa_e3c0_e36a_188f, resume::<28, 0x802b_7e50>),
        (0x802b_7dfc, 5) => (
            0x55b1_8ea0_4850_03eb,
            shared::store_call_16::<28, 196, 28, 8, 31, 3, 3, 0x801b_2f40>,
        ),
        (0x802b_7e10, 9) => (0x2c0f_fcc2_8bfe_2e87, storage::run_locked_job_3),
        // sync
        (0x802b_7e50, 7) => (0xe591_24d6_e48f_493b, storage::sync),
        (0x802b_7e6c, 4) => (
            0xcb8d_338e_2a06_8daf,
            shared::setup_call_15::<31, 160, 1, 8, 0x801b_24c0>,
        ),
        (0x802b_7e7c, 4) => (0xc06a_b714_bb25_8530, storage::sync_2),
        (0x802b_7e8c, 6) => (0x7ea4_5394_ee7f_9839, storage::sync_3),
        // dvd_file_done_process_802b7eb0
        (0x802b_7eb0, 5) => (0x301d_3822_c928_a163, storage::dvd_file_done_process),
        // load_to_main_ram
        (0x802b_7ed0, 5) => (0x6c1b_9148_305f_a123, enter::<256, 0x802d_cd6c>),
        (0x802b_7ee4, 9) => (0x5236_08cd_0b8c_5e77, storage::load_to_main_ram),
        (0x802b_7f08, 3) => (
            0xe27c_4bc2_28ff_16ce,
            shared::setup_call_9::<1, 8, 4, 25, 0x802b_7c30>,
        ),
        (0x802b_7f14, 2) => (0xb0a3_20a9_23b2_48e6, result::<false, 0x802b_7f30>),
        (0x802b_7f30, 8) => (0x1b43_4efd_805a_f8de, storage::load_to_main_ram_2),
        (0x802b_7f50, 4) => (0xb132_012a_e869_ee38, storage::load_to_main_ram_3),
        (0x802b_7f60, 3) => (
            0x5588_b290_1a9a_8774,
            shared::setup_call::<1, 0x100, 3, 31, 11, 0x802d_cdb8>,
        ),
        (0x802b_7f6c, 4) => (0x4f39_6c1c_6845_8ac2, finish::<256>),
        (0x802b_7f80, 5) => (0x4ccf_b54a_d1fb_1f44, enter::<144, 0x802d_cd64>),
        (0x802b_7f94, 11) => (0x75e9_2ce0_956f_7f15, storage::load_to_main_ram_4),
        (0x802b_7fec, 5) => (0x72ed_0d39_775c_b6c0, callback::<30, 28>),
        (0x802b_8000, 2) => (
            0x04b0_c8dd_c207_1f53,
            shared::test_branch::<27, 0x802b_800c>,
        ),
        (0x802b_8008, 5) => (0xe7f7_867b_c570_0e84, storage::load_to_main_ram_5),
        (0x802b_801c, 4) => (0x26fb_a2b8_19e7_8364, storage::load_to_main_ram_6),
        (0x802b_802c, 3) => (0x98c4_1733_412f_922c, storage::load_to_main_ram_7),
        (0x802b_8030, 2) => (
            0x1c4a_0a07_123f_bba4,
            shared::setup_call_11::<5, 23, 0x802b_8cc0>,
        ),
        (0x802b_8038, 4) => (0x4831_18da_7fd0_0908, storage::load_to_main_ram_8),
        (0x802b_8050, 2) => (
            0xb1fb_43f2_794e_0efd,
            shared::test_branch::<25, 0x802b_80c4>,
        ),
        (0x802b_80c4, 7) => (0xec81_a1a8_1bd8_ced1, storage::load_to_main_ram_9),
        (0x802b_80e0, 2) => (0x9f50_6ea9_19e2_bf1c, shared::test_branch_8::<0x802b_8120>),
        (0x802b_8120, 2) => (
            0xdde8_f07d_9a4f_168c,
            shared::test_branch::<26, 0x802b_812c>,
        ),
        (0x802b_8128, 4) => (0xca45_f143_9b36_6b0e, storage::load_to_main_ram_10),
        (0x802b_8138, 4) => (0x8e3b_6648_dcce_02fa, finish::<144>),
        // load_to_main_ramdecomp
        (0x802b_8150, 5) => (0x8d42_b213_55ef_7362, enter::<64, 0x802d_cd58>),
        (0x802b_8164, 12) => (0x9ada_09e8_18df_b106, storage::load_to_main_ramdecomp),
        (0x802b_8194, 4) => (0x2fbc_971d_c58f_4f25, storage::load_to_main_ramdecomp_2),
        (0x802b_81a4, 6) => (0x5d76_3959_e022_b228, storage::load_to_main_ramdecomp_3),
        (0x802b_81bc, 2) => (
            0x7736_99e7_f4a4_fbb2,
            shared::test_branch::<20, 0x802b_81c8>,
        ),
        (0x802b_81c8, 5) => (0xfe28_55ed_8a62_3905, callback::<25, 28>),
        (0x802b_81dc, 5) => (0x2eed_f27c_5a57_895f, storage::load_to_main_ramdecomp_4),
        (0x802b_81f4, 5) => (0xcf7f_4bbc_bf23_0448, callback::<26, 16>),
        (0x802b_8208, 7) => (
            0xb3f0_1ee8_9215_54cb,
            shared::inspect_call_6::<28, 20, 4, 3, 3, 28, 5, 22>,
        ),
        (0x802b_8224, 3) => (
            0xbefe_ce3a_7572_da2d,
            shared::test_branch_17::<3, 20, 0x802b_8238>,
        ),
        (0x802b_8238, 5) => (0xcf7f_4bbc_bf23_0448, callback::<26, 16>),
        (0x802b_824c, 6) => (0x9cc8_e13b_57f8_f910, storage::load_to_main_ramdecomp_5),
        (0x802b_8264, 6) => (0x978e_e339_6298_d557, storage::load_to_main_ramdecomp_6),
        (0x802b_827c, 2) => (0x5e7d_dc5d_75ce_906f, storage::load_to_main_ramdecomp_7),
        (0x802b_8284, 6) => (
            0xf919_20ea_0480_d339,
            shared::inspect_call_5::<26, 20, 3, 26, 4, 20>,
        ),
        (0x802b_829c, 2) => (
            0x11e0_98e5_d3bb_9c5e,
            shared::setup_next_6::<24, 3, 0x802b_82ac>,
        ),
        (0x802b_82ac, 6) => (
            0x6b05_cd47_73f6_fbcb,
            shared::inspect_call_5::<28, 24, 3, 28, 4, 20>,
        ),
        (0x802b_82c4, 2) => (
            0x1750_c732_2434_c7a3,
            shared::test_branch::<31, 0x802b_82e4>,
        ),
        (0x802b_82e4, 2) => (
            0xdde0_f4d0_9772_9072,
            shared::test_branch_16::<27, 0x802b_830c>,
        ),
        (0x802b_82ec, 7) => (
            0xbc6b_69d1_b685_e0e0,
            shared::inspect_call_6::<28, 20, 3, 28, 4, 24, 5, 23>,
        ),
        (0x802b_8308, 3) => (
            0x76a4_9cfb_a66f_9380,
            shared::test_branch_17::<3, 27, 0x802b_831c>,
        ),
        (0x802b_831c, 7) => (
            0x61e3_946a_6182_4248,
            shared::inspect_call_6::<28, 20, 3, 28, 4, 30, 5, 22>,
        ),
        (0x802b_8338, 3) => (
            0xa5d9_6636_f39c_1f80,
            shared::test_branch_3::<3, 20, 3, 0x802b_8404>,
        ),
        (0x802b_8344, 8) => (0x22d1_e50b_c955_4b0c, storage::load_to_main_ramdecomp_8),
        (0x802b_8364, 5) => (0x3ab3_2755_2e07_e5bb, storage::load_to_main_ramdecomp_9),
        (0x802b_8378, 6) => (0xcf8c_30c9_65bf_ea8c, storage::load_to_main_ramdecomp_10),
        (0x802b_837c, 5) => (0x3f00_1fee_ddbc_9153, storage::load_to_main_ramdecomp_11),
        (0x802b_8390, 3) => (0x590f_fc40_f7f9_ac43, storage::load_to_main_ramdecomp_12),
        (0x802b_839c, 7) => (
            0xc80a_8242_dfbb_4753,
            shared::inspect_call_6::<26, 12, 3, 26, 4, 20, 5, 23>,
        ),
        (0x802b_83b8, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802b_83c8>),
        (0x802b_83c0, 2) => (0xf9f0_6689_f0f3_b802, storage::load_to_main_ramdecomp_13),
        (0x802b_83c8, 6) => (
            0x6b05_cd47_73f6_fbcb,
            shared::inspect_call_5::<28, 24, 3, 28, 4, 20>,
        ),
        (0x802b_83e0, 2) => (
            0x1750_e332_2434_f737,
            shared::test_branch::<31, 0x802b_8404>,
        ),
        (0x802b_8404, 3) => (
            0x59ec_66d4_3e73_fa2a,
            shared::setup_call::<1, 64, 3, 27, 11, 0x802d_cda4>,
        ),
        (0x802b_8410, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // init
        (0x802b_8420, 7) => (0x3c00_660b_1715_23e0, storage::init),
        (0x802b_843c, 5) => (0x72d7_0d8a_a9d0_d2a1, shared::inspect_return_10),
        // decomp
        (0x802b_8450, 5) => (0x2f98_5fd7_caca_12c7, storage::decomp),
        (0x802b_8464, 6) => (0x7808_5b0c_3c27_4d90, storage::decomp_2),
        // forward_to_cx_get_uncompressed_size_802b8a50
        (0x802b_8a50, 2) => (
            0xca17_e380_3d03_8369,
            shared::setup_next_6::<3, 4, 0x801d_8150>,
        ),
        // return_32_802b8a60
        (0x802b_8a60, 2) => (0xdae8_930f_a78e_7bb3, storage::return_32),
        // ct
        (0x802b_8a70, 17) => (0x1a97_7c18_3353_2b4e, storage::construct_6),
        (0x802b_8ab4, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // dt
        (0x802b_8ad0, 7) => (0x245b_d81c_a0ab_5fc6, shared::store_branch_4::<0x802b_8af8>),
        (0x802b_8aec, 2) => (
            0xfe92_1c46_36e6_e392,
            shared::test_branch_18::<4, 0x802b_8af8>,
        ),
        (0x802b_8af8, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // relay_fields_802b8b10
        (0x802b_8b10, 5) => (0x0c54_97fe_329a_ba1a, storage::relay_fields),
        // initialize
        (0x802b_8b40, 7) => (0x49c1_1039_4e3b_d4ae, storage::initialize),
        (0x802b_8b5c, 3) => (0xa622_9bb8_fe56_4e81, storage::initialize_2::<0x801b_2e20>),
        (0x802b_8b68, 6) => (0xffe8_b275_4bfb_d011, storage::initialize_3),
        // ct
        (0x802b_8b80, 8) => (0x8a94_a34b_2f4c_2655, shared::store_call_8::<0x802b_a2d0>),
        (0x802b_8ba0, 13) => (0x1646_4a12_c4ff_727b, storage::construct_7),
        (0x802b_8bd4, 3) => (0x5d2e_1831_d4e1_2592, storage::construct_8),
        (0x802b_8be0, 4) => (0x1d9c_c6a8_42b0_c0e1, storage::construct_9),
        (0x802b_8bf0, 2) => (
            0x3e28_d6e5_54bd_3462,
            shared::setup_call_4::<31, 0x3890, 3, 0x801b_2f40>,
        ),
        (0x802b_8bf8, 7) => (0x89be_991e_ef30_2753, shared::inspect_return_2),
        // alloc
        (0x802b_8cc0, 5) => (0x8d62_8213_560b_8561, enter::<64, 0x802d_cd70>),
        (0x802b_8cd4, 7) => (0x38be_daaf_1a43_b710, storage::alloc),
        (0x802b_8cf4, 4) => (
            0x1a4f_0254_6460_4554,
            storage::alloc_2::<0x4844, 0, 31, 0x802b_8d08>,
        ),
        (0x802b_8d08, 2) => (
            0x1750_cb32_2434_ce6f,
            shared::test_branch::<31, 0x802b_8d24>,
        ),
        (0x802b_8d10, 3) => (
            0x1b45_250d_7008_9bf7,
            shared::inspect_branch_7::<31, 60, 0, 0x802b_8d24>,
        ),
        (0x802b_8d24, 3) => (
            0xac06_be94_52aa_65e8,
            shared::inspect_branch_26::<0x4868, 6, 0x802b_8df0>,
        ),
        (0x802b_8df0, 2) => (
            0xc74d_81c8_c37a_6f3f,
            shared::test_branch_16::<28, 0x802b_8dfc>,
        ),
        (0x802b_8df8, 4) => (0x3a4f_3dfa_f6dc_0239, storage::alloc_3),
        (0x802b_8dfc, 3) => (
            0xe8f8_ca59_b60d_ed81,
            shared::test_branch_15::<28, 29, 0x802b_8e28>,
        ),
        (0x802b_8e08, 7) => (
            0x56a4_7621_63c2_6079,
            shared::inspect_call_6::<28, 20, 3, 28, 4, 26, 5, 27>,
        ),
        (0x802b_8e24, 4) => (
            0x804d_f97f_b30c_d8d3,
            storage::alloc_2::<0x4860, 12, 29, 0x802b_8e58>,
        ),
        (0x802b_8e58, 3) => (
            0xccca_927e_059c_3464,
            shared::setup_call::<1, 64, 3, 29, 11, 0x802d_cdbc>,
        ),
        (0x802b_8e64, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // find_heap
        (0x802b_8e80, 11) => (0x2798_6d48_9550_56b9, storage::find_heap),
        (0x802b_8eac, 3) => (
            0x626f_31cb_129f_8246,
            shared::inspect_branch_26::<0x486c, 0, 0x802b_8eec>,
        ),
        (0x802b_8eb8, 3) => (
            0x37a4_ebfb_b15a_b67c,
            storage::find_archive_2::<0x802b_8ed8>,
        ),
        (0x802b_8ec4, 3) => (
            0x646a_2d3d_f4e6_544a,
            shared::inspect_branch_15::<3, 16, 29, 0, 0x802b_8ed8>,
        ),
        (0x802b_8ed0, 2) => (
            0xd3ce_ad67_355d_3674,
            shared::setup_next_6::<30, 4, 0x802b_8eec>,
        ),
        (0x802b_8ed8, 2) => (
            0x1f41_69b7_300a_9984,
            shared::setup_call_4::<31, 0x3880, 3, 0x8022_8ff0>,
        ),
        (0x802b_8ee0, 3) => (
            0x443a_f3bc_d585_78e2,
            shared::test_branch_17::<3, 4, 0x802b_8ec4>,
        ),
        (0x802b_8eec, 3) => (0xa61a_e7b8_fe4e_fdf7, storage::initialize_2::<0x801b_2f40>),
        (0x802b_8ef8, 8) => (
            0xf5bc_f4c2_d6e3_c7d7,
            shared::inspect_return_9::<28, 24, 20, 36, 32, 30>,
        ),
        // find_contain_heap
        (0x802b_8f30, 6) => (0xeb56_2d59_3437_6027, storage::find_contain_heap),
        (0x802b_8f48, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x802b_8f58>),
        (0x802b_8f54, 7) => (0x7978_61c9_182d_8ff1, storage::find_contain_heap_2),
        (0x802b_8f58, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // free
        (0x802b_8f70, 9) => (
            0x98a7_6d66_ca94_8edb,
            shared::store_branch_11::<32, 36, 28, 24, 0x802b_8fb0>,
        ),
        (0x802b_8fb0, 3) => (
            0x7075_dd28_fbbf_b80b,
            shared::inspect_branch_26::<0x485c, 12, 0x802b_8fd8>,
        ),
        (0x802b_8fd8, 6) => (
            0x886e_4c95_39fe_ecbb,
            shared::inspect_call_5::<31, 24, 3, 31, 4, 30>,
        ),
        (0x802b_8ff0, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        _ => return None,
    })
}
