//! E1 stream block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // load_header
        (0x8027_d660, 5) => (0xe77b_91b7_9f72_838f, enter::<112, 0x802d_cd74>),
        (0x8027_d674, 10) => (0x0f0e_bcdb_230d_e4d2, stream::load_header),
        (0x8027_d69c, 3) => (
            0x6805_e266_318f_fbc4,
            shared::store_call_12::<1, 12, 27, 1, 16, 3, 0x8027_be30>,
        ),
        (0x8027_d6a8, 5) => (0xa59c_fcaf_6b7b_25d0, stream::load_header_2),
        (0x8027_d6bc, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x8027_d6dc>),
        (0x8027_d6dc, 3) => (
            0xf3f1_31cc_d874_f461,
            shared::setup_call_16::<12, 29, 192, 0x8027_c430>,
        ),
        (0x8027_d6e8, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x8027_d708>),
        (0x8027_d708, 3) => (
            0x73d3_ee7d_f607_2ac8,
            shared::inspect_branch_13::<29, 0x810, 0, 0x8027_d72c>,
        ),
        (0x8027_d72c, 3) => (
            0xdaa3_b32b_a725_240d,
            shared::setup_next_5::<27, 28, 0x8027_d774>,
        ),
        (0x8027_d738, 5) => (0xd94d_f104_6050_235f, stream::load_header_3),
        (0x8027_d74c, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x8027_d76c>),
        (0x8027_d76c, 5) => (
            0x0924_641f_d64c_662b,
            stream::load_header_4::<56, 0x80c, 0x8027_d738>,
        ),
        (0x8027_d774, 3) => (
            0x7aad_1a79_5bf0_8d29,
            shared::inspect_branch_16::<29, 0x80c, 27, 0, 0x8027_d738>,
        ),
        (0x8027_d780, 5) => (
            0x1a82_9a13_df23_0481,
            stream::load_header_5::<29, 0x8027_d8a8>,
        ),
        (0x8027_d794, 3) => (
            0xdaa3_af2b_a725_1d41,
            shared::setup_next_5::<27, 28, 0x8027_d7e0>,
        ),
        (0x8027_d7a0, 6) => (0x19b6_f83e_64ab_2404, stream::load_header_6),
        (0x8027_d7b8, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x8027_d7d8>),
        (0x8027_d7d8, 5) => (
            0xe7c3_6d2b_d5d9_9187,
            stream::load_header_4::<52, 0x810, 0x8027_d7a0>,
        ),
        (0x8027_d7e0, 3) => (
            0x9d9d_8d97_4bf8_b5b1,
            shared::inspect_branch_16::<29, 0x810, 27, 0, 0x8027_d7a0>,
        ),
        (0x8027_d7ec, 2) => (
            0x1751_6b32_2435_de4f,
            shared::test_branch::<31, 0x8027_d8a8>,
        ),
        (0x8027_d8a8, 2) => (0x44ec_f228_200d_e508, resume::<29, 0x8027_dbd0>),
        (0x8027_d8b0, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x8027_d8d0>),
        (0x8027_d8d0, 4) => (0x9f48_e04d_712a_5bc0, stream::load_header_7),
        (0x8027_d8e0, 2) => (0x4520_0e28_2039_6e35, resume::<29, 0x8027_eaf0>),
        (0x8027_d8e8, 6) => (0x1e48_950b_dd56_9309, stream::load_header_8),
        (0x8027_d900, 4) => (0x4765_ca62_6018_6689, stream::load_header_9),
        (0x8027_d904, 3) => (
            0xe073_d468_f7d9_b048,
            shared::inspect_branch_16::<29, 0x124, 27, 0, 0x8027_d8e0>,
        ),
        (0x8027_d910, 3) => (0xccb2_47ce_dd3b_1176, stream::load_header_10),
        (0x8027_d934, 2) => (0x3890_3162_5f85_7ee1, stream::load_header_11::<0x8027_d944>),
        (0x8027_d93c, 2) => (
            0x7a19_ecaf_4f63_fcb1,
            shared::inspect_call::<1, 8, 3, 0x801b_2f40>,
        ),
        (0x8027_d944, 3) => (
            0x197e_35a0_f281_627c,
            shared::setup_call_10::<112, 0x802d_cdc0>,
        ),
        (0x8027_d950, 4) => (0xdf64_1b36_16ef_f4ba, finish::<112>),
        // load_stream_data
        (0x8027_d960, 5) => (0xe789_4db7_9f7e_4d5f, enter::<112, 0x802d_cd48>),
        (0x8027_d974, 9) => (0xb952_12ea_a243_0217, stream::load_stream_data),
        (0x8027_d998, 5) => (0x8a63_d508_2d91_b4db, callback::<20, 8>),
        (0x8027_d9b0, 2) => (
            0x9c71_a091_a915_b9da,
            shared::test_branch_4::<3, 17, 0x8027_d9c0>,
        ),
        (0x8027_d9b8, 2) => (
            0xa318_8a92_2f11_d276,
            shared::setup_next_4::<0, 0x8027_d9d0>,
        ),
        (0x8027_d9c0, 3) => (
            0x36da_0617_6f5b_cd2c,
            shared::inspect_branch::<3, 3, 0x8027_d9b0>,
        ),
        (0x8027_d9c4, 2) => (0xad47_12a9_20d7_5ca1, result::<false, 0x8027_d9b0>),
        (0x8027_d9d0, 2) => (0x609f_fb3f_c2f8_26e2, shared::test_branch::<0, 0x8027_d9e0>),
        (0x8027_d9d8, 2) => (
            0x4876_f17b_3355_0d85,
            shared::setup_next_6::<3, 20, 0x8027_d9e4>,
        ),
        (0x8027_d9e4, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x8027_d9f4>),
        (0x8027_d9ec, 6) => (0xae6b_e0b8_81f2_e0b0, stream::load_stream_data_2),
        (0x8027_da04, 4) => (0xdd52_f3f0_e0b7_19c9, stream::load_stream_data_3),
        (0x8027_da14, 6) => (0xcbae_7b81_54f1_d0b1, stream::load_stream_data_4),
        (0x8027_da2c, 5) => (0x963b_0063_16ce_0090, stream::load_stream_data_5),
        (0x8027_da44, 8) => (0x924f_e5de_e5f6_9a78, stream::load_stream_data_6),
        (0x8027_da64, 7) => (0xbe50_6745_fa26_1d48, stream::load_stream_data_7),
        (0x8027_da80, 2) => (
            0x3da1_e6c4_12ae_f89f,
            shared::test_branch_21::<25, 0x8027_daa0>,
        ),
        (0x8027_daa0, 4) => (0xaa5f_ad30_5312_2261, stream::load_stream_data_8),
        (0x8027_dab0, 2) => (
            0x448e_8b59_97f4_f3ff,
            shared::test_branch::<23, 0x8027_dac4>,
        ),
        (0x8027_dab8, 13) => (0x3ce7_a8a7_fa2e_afcc, stream::load_stream_data_9),
        (0x8027_dac4, 10) => (0xde41_a56c_0c3c_ea24, stream::load_stream_data_10),
        (0x8027_daec, 3) => (
            0xeaa0_bf1a_d554_d04b,
            shared::setup_call_5::<3, 16, 4, 21, 0x801a_c470>,
        ),
        (0x8027_daf8, 6) => (0x7f92_3465_ef4c_3151, stream::load_stream_data_11),
        (0x8027_db08, 2) => (
            0xdb65_e6a8_167c_161b,
            shared::test_branch_22::<24, 26, 0x8027_dab0>,
        ),
        (0x8027_db10, 4) => (0x1e64_2173_fde2_ba02, stream::load_stream_data_12),
        (0x8027_db14, 3) => (
            0x186a_a34a_a943_de27,
            shared::inspect_branch_16::<19, 0x810, 27, 7, 0x8027_da2c>,
        ),
        (0x8027_db20, 2) => (
            0x448e_cf59_97f5_678b,
            shared::test_branch::<23, 0x8027_db80>,
        ),
        (0x8027_db28, 5) => (
            0x0573_c750_4276_166e,
            stream::load_header_5::<19, 0x8027_db80>,
        ),
        (0x8027_db3c, 5) => (0x6577_048d_0606_1ad7, stream::load_stream_data_13),
        (0x8027_db50, 8) => (0xf944_87ae_7864_077c, stream::load_stream_data_14),
        (0x8027_db68, 2) => (
            0xc4f8_b302_9cdb_ff6d,
            shared::test_branch_2::<8, 7, 0x8027_db78>,
        ),
        (0x8027_db70, 2) => (0x0121_f84a_3bbf_4bb3, stream::load_stream_data_15),
        (0x8027_db78, 5) => (0x2fa1_96a1_3857_5201, stream::load_stream_data_16),
        (0x8027_db80, 3) => (
            0x8a6b_9627_8d0e_599a,
            shared::inspect_branch_9::<19, 0x103, 0x8027_dba4>,
        ),
        (0x8027_db8c, 4) => (0x8e4e_fbf7_3047_fefd, stream::load_stream_data_17),
        (0x8027_db9c, 4) => (0x527a_79c6_f956_efe3, stream::load_stream_data_18),
        (0x8027_dba4, 2) => (0x3890_3162_5f85_7ee1, stream::load_header_11::<0x8027_dbb4>),
        (0x8027_dbac, 2) => (
            0x7a0f_28af_4f5a_5b20,
            shared::inspect_call::<1, 8, 3, 0x801b_2f40>,
        ),
        (0x8027_dbb4, 3) => (
            0x1987_dda0_f289_2179,
            shared::setup_call_10::<112, 0x802d_cd94>,
        ),
        (0x8027_dbc0, 4) => (0xdf64_1b36_16ef_f4ba, finish::<112>),
        // setup_player
        (0x8027_dbd0, 5) => (0x7270_e807_42ef_0029, enter::<48, 0x802d_cd70>),
        (0x8027_dbe4, 11) => (0xc364_e5f9_44de_634c, stream::setup_player),
        (0x8027_dc10, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_dc20>),
        (0x8027_dc20, 11) => (0x27cb_02ec_ec61_2b60, stream::setup_player_2),
        (0x8027_dc54, 4) => (0x8a6f_4edf_e368_b955, stream::setup_player_3),
        (0x8027_dc6c, 2) => (0x7f24_976c_9984_eb52, stream::setup_player_4),
        (0x8027_dc7c, 14) => (0x78b0_c911_929a_3c5a, stream::setup_player_5),
        (0x8027_dcc0, 12) => (0xb624_3fc3_d4ab_b552, stream::setup_player_6),
        (0x8027_dcf4, 4) => (0x9ffe_6a4b_f69d_9484, stream::setup_player_7),
        (0x8027_dd04, 4) => (
            0x95f6_1b42_7374_e42b,
            shared::inspect_branch_17::<31, 0x10f, 30, 0x8027_dda4>,
        ),
        (0x8027_dda4, 2) => (0x46c2_1228_d5de_767e, resume::<30, 0x801b_1180>),
        (0x8027_ddac, 3) => (
            0xf230_42d6_8546_15ec,
            shared::setup_call_10::<48, 0x802d_cdbc>,
        ),
        (0x8027_ddb8, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // update_entry_states_8027dec0
        (0x8027_dec0, 10) => (0xb02e_ff5e_11ac_59e9, stream::update_entry_states),
        (0x8027_dee8, 3) => (
            0x5a72_ac8c_0c5b_abee,
            shared::inspect_branch_2::<3, 0x104, 0x8027_df14>,
        ),
        (0x8027_df14, 3) => (
            0x5194_e0c0_f6a4_2d70,
            shared::inspect_branch_2::<3, 0x102, 0x8027_df70>,
        ),
        (0x8027_df20, 5) => (0x9565_1801_37a8_1337, stream::update_entry_states_2),
        (0x8027_df34, 4) => (0x08b6_27a9_12b0_d1ca, stream::update_entry_states_3),
        (0x8027_df38, 3) => (0x4e6a_3b97_6942_431a, stream::update_entry_states_4),
        (0x8027_df44, 3) => (
            0x7775_cfca_d057_7bf7,
            shared::inspect_branch_13::<4, 4, 0, 0x8027_df68>,
        ),
        (0x8027_df68, 2) => (
            0xbcbf_79c4_4344_6158,
            shared::setup_branch_3::<4, 56, 0x8027_df38>,
        ),
        (0x8027_df70, 3) => (
            0x96ca_33d2_1e4b_d1e1,
            shared::inspect_branch_2::<3, 0x109, 0x8027_e01c>,
        ),
        (0x8027_e01c, 3) => (
            0x5b70_7964_3ddc_d700,
            shared::inspect_branch_2::<31, 0x106, 0x8027_e030>,
        ),
        (0x8027_e030, 3) => (0x4ed8_15ff_1530_04a7, stream::update_entry_states_5),
        (0x8027_e03c, 3) => (
            0x5764_7a21_529f_69d3,
            shared::setup_call_5::<3, 31, 4, 29, 0x8027_e080>,
        ),
        (0x8027_e048, 5) => (
            0xf232_a05b_8575_560e,
            shared::inspect_branch_18::<29, 56, 30, 31, 0x80c, 0x8027_e03c>,
        ),
        (0x8027_e050, 3) => (
            0x70f9_68eb_60d8_a6b0,
            shared::inspect_branch_16::<31, 0x80c, 30, 0, 0x8027_e03c>,
        ),
        (0x8027_e05c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // update_voice_params
        (0x8027_e080, 21) => (0x7413_ac9e_e761_3510, stream::update_voice_params),
        (0x8027_e090, 17) => (0x2cdc_22af_e603_f6bd, stream::update_voice_params_2),
        (0x8027_e0d4, 5) => (0xd84f_30c5_f07c_79d3, stream::update_voice_params_3),
        (0x8027_e0e8, 24) => (0x542d_6e80_ed98_6330, stream::update_voice_params_4),
        (0x8027_e174, 31) => (0x86cd_c0d1_3624_9fed, stream::update_voice_params_5),
        (0x8027_e1e0, 4) => (0x8a7c_8968_21fd_072a, stream::update_voice_params_6),
        (0x8027_e1f0, 7) => (
            0xea08_f97e_cbd0_572d,
            shared::store_branch_3::<30, 0x8027_e1e0>,
        ),
        (0x8027_e20c, 5) => (0xb7ef_8904_44fa_cc14, stream::update_voice_params_7),
        (0x8027_e214, 3) => (
            0xf2fb_9fc3_a117_4183,
            shared::setup_call_5::<3, 31, 4, 27, 0x8026_5fa0>,
        ),
        (0x8027_e220, 5) => (0x5707_dd27_d352_c420, stream::update_voice_params_8),
        (0x8027_e238, 4) => (
            0x96b8_02ef_7841_e10e,
            shared::inspect_branch_6::<26, 4, 27, 30, 0x8027_e344>,
        ),
        (0x8027_e248, 3) => (
            0xd314_b00d_7a0e_55d5,
            shared::setup_call_17::<27, 1, 31, 0x8028_14a0>,
        ),
        (0x8027_e254, 3) => (
            0xc98a_850d_c55b_8841,
            shared::setup_call_17::<27, 1, 30, 0x8028_1550>,
        ),
        (0x8027_e260, 3) => (
            0x456d_220a_77b4_f260,
            shared::setup_call_17::<27, 1, 29, 0x8028_15b0>,
        ),
        (0x8027_e26c, 3) => (
            0x6c4a_0faf_8687_9b8c,
            shared::setup_call_17::<27, 1, 27, 0x8028_15d0>,
        ),
        (0x8027_e278, 3) => (
            0x8ad2_13c2_9bdf_c930,
            shared::setup_call_17::<27, 1, 26, 0x8028_15f0>,
        ),
        (0x8027_e284, 4) => (0xa6e4_4287_e694_1140, stream::update_voice_params_9),
        (0x8027_e294, 3) => (
            0x8371_d50d_4d72_ba88,
            shared::setup_call_5::<3, 27, 4, 28, 0x8028_1680>,
        ),
        (0x8027_e2a0, 3) => (
            0xddc1_91fd_e006_e772,
            shared::inspect_call_9::<31, 32, 3, 27, 4, 0x8028_16c0>,
        ),
        (0x8027_e2ac, 3) => (0xa0d7_5563_576a_2c1a, stream::update_voice_params_10),
        (0x8027_e2b8, 3) => (
            0xdc46_4ffc_4c7c_94af,
            shared::setup_call_17::<27, 1, 24, 0x8028_1710>,
        ),
        (0x8027_e2c4, 6) => (
            0xa8f5_fe81_5437_171f,
            stream::update_voice_params_11::<24, 0x8028_1750>,
        ),
        (0x8027_e2cc, 4) => (
            0x9c31_dd24_2464_f174,
            stream::update_voice_params_12::<0x8028_1750>,
        ),
        (0x8027_e2dc, 4) => (
            0x431f_ae71_5fb2_b1a2,
            shared::test_branch_5::<28, 29, 4, 0x8027_e2cc>,
        ),
        (0x8027_e2ec, 6) => (
            0x61bc_7c77_2808_dea7,
            stream::update_voice_params_11::<8, 0x8028_1790>,
        ),
        (0x8027_e2f4, 4) => (
            0x9c31_7524_2464_40bc,
            stream::update_voice_params_12::<0x8028_1790>,
        ),
        (0x8027_e304, 4) => (
            0x5f98_445f_066a_ef4f,
            shared::test_branch_6::<28, 29, 0x8027_e2f4>,
        ),
        (0x8027_e314, 3) => (0xffe4_71a4_b97c_bee0, stream::update_voice_params_13),
        (0x8027_e320, 4) => (
            0xead0_e042_863a_9af4,
            shared::setup_call_18::<27, 28, 29, 0x8028_17d0>,
        ),
        (0x8027_e330, 5) => (
            0xd99b_6c1d_5461_d8da,
            shared::inspect_branch_19::<29, 24, 28, 31, 0x814, 0, 0x8027_e320>,
        ),
        (0x8027_e338, 3) => (
            0x6f26_4bfb_f0a5_f84a,
            shared::inspect_branch_16::<31, 0x814, 28, 0, 0x8027_e320>,
        ),
        (0x8027_e344, 2) => (0x471d_7628_d62b_cc17, resume::<30, 0x801b_1180>),
        (0x8027_e34c, 18) => (0x99d6_18b5_70c4_9f21, stream::update_voice_params_14),
        (0x8027_e394, 4) => (0xb7af_3f96_d500_8a7a, finish::<208>),
        // redispatch_until_quotient_8027e3b0
        (0x8027_e3b0, 11) => (0x29f1_9f48_9c14_4447, stream::redispatch_until_quotient),
        (0x8027_e3dc, 3) => (
            0x260a_42d9_2b89_235d,
            shared::inspect_branch_2::<3, 0xb58, 0x8027_e564>,
        ),
        (0x8027_e3e8, 3) => (
            0x9cf1_1148_5383_f02f,
            shared::inspect_branch_7::<3, 0xb5c, 31, 0x8027_e564>,
        ),
        (0x8027_e3f4, 4) => (0xa533_8577_44e4_09a0, stream::redispatch_until_quotient_2),
        (0x8027_e404, 4) => (0x70cf_4e03_99e5_94bf, stream::redispatch_until_quotient_3),
        (0x8027_e414, 3) => (
            0x0eeb_99c2_971b_ef3e,
            shared::inspect_branch_20::<6, 0x8027_e424>,
        ),
        (0x8027_e420, 3) => (
            0xe6b8_781e_e9e7_fe5a,
            shared::test_branch_23::<5, 0x8027_e430>,
        ),
        (0x8027_e42c, 3) => (
            0x324b_198e_663f_2f50,
            shared::test_branch_23::<4, 0x8027_e564>,
        ),
        (0x8027_e438, 4) => (0xfa6a_c101_f687_ca41, stream::redispatch_until_quotient_4),
        (0x8027_e448, 5) => (0x159c_c141_3375_955e, callback::<28, 8>),
        (0x8027_e460, 2) => (
            0x2c94_2b1a_822c_c97a,
            shared::test_branch_4::<3, 29, 0x8027_e470>,
        ),
        (0x8027_e468, 2) => (
            0xa318_8a92_2f11_d276,
            shared::setup_next_4::<0, 0x8027_e480>,
        ),
        (0x8027_e470, 3) => (
            0x36da_0617_6f5b_cd2c,
            shared::inspect_branch::<3, 3, 0x8027_e460>,
        ),
        (0x8027_e474, 2) => (0xad47_12a9_20d7_5ca1, result::<false, 0x8027_e460>),
        (0x8027_e480, 2) => (0x609f_f73f_c2f8_2016, shared::test_branch::<0, 0x8027_e48c>),
        (0x8027_e490, 2) => (
            0xc74d_7dc8_c37a_6873,
            shared::test_branch_16::<28, 0x8027_e4a0>,
        ),
        (0x8027_e4a4, 6) => (0x6334_c9f7_7efa_dea4, stream::redispatch_until_quotient_5),
        (0x8027_e4cc, 3) => (
            0x2d6e_3784_ce1f_d43f,
            shared::inspect_branch_9::<30, 0x10d, 0x8027_e564>,
        ),
        (0x8027_e4d8, 3) => (
            0x2fa0_8e2c_482f_c532,
            shared::inspect_branch_9::<30, 0x10a, 0x8027_e564>,
        ),
        (0x8027_e4e4, 3) => (
            0xcc1d_6913_752a_278b,
            shared::inspect_branch_9::<30, 0x109, 0x8027_e564>,
        ),
        (0x8027_e4f0, 2) => (0x1ef9_4a22_771b_2d9f, resume::<31, 0x8028_19d0>),
        (0x8027_e4f8, 3) => (0x9612_2129_fcb5_ccbc, stream::redispatch_until_quotient_6),
        (0x8027_e558, 3) => (0x972e_3095_e2d7_6aeb, stream::redispatch_until_quotient_7),
        (0x8027_e564, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        // update_loading_block_index
        (0x8027_eaf0, 5) => (0x7236_a007_42bd_0d8a, enter::<48, 0x802d_cd70>),
        (0x8027_eb04, 7) => (0xae0b_00bc_50a6_cfdb, stream::update_loading_block_index),
        (0x8027_eb20, 5) => (0x8acb_e99c_5fc5_eddf, stream::update_loading_block_index_2),
        (0x8027_eb34, 2) => (
            0xc609_6ec5_61c2_6c37,
            shared::inspect_next_2::<3, 228, 31, 0x8027_eb40>,
        ),
        (0x8027_eb40, 15) => (0xb0a6_642b_595c_d282, stream::update_loading_block_index_3),
        (0x8027_eb7c, 3) => (0x8e1c_6c54_3751_0493, stream::update_loading_block_index_4),
        (0x8027_eb88, 3) => (
            0xe196_a168_3cc5_07c4,
            shared::setup_call_19::<3, 0x180, 30, 0x8026_daa0>,
        ),
        (0x8027_eb8c, 2) => (
            0xb256_0ad1_c013_3c98,
            shared::setup_call_4::<3, 0x180, 3, 0x8026_daa0>,
        ),
        (0x8027_eb94, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8027_eba4>),
        (0x8027_eba4, 2) => (
            0x55e9_2022_6877_0675,
            shared::setup_branch::<28, 0x8027_ebf0>,
        ),
        (0x8027_ebac, 27) => (0xb682_c6ed_cfe1_fbb2, stream::update_loading_block_index_5),
        (0x8027_ec18, 7) => (0xe635_450b_18bb_8013, stream::update_loading_block_index_6),
        (0x8027_ec34, 4) => (
            0x256c_3770_941a_73c2,
            shared::inspect_branch_11::<29, 0x102, 31, 0x8027_ec48>,
        ),
        (0x8027_ec4c, 3) => (
            0xc981_6036_117d_84fa,
            shared::setup_call_5::<4, 28, 5, 31, 0x8027_ff60>,
        ),
        (0x8027_ec58, 6) => (0x6de3_fbf9_4385_7c1f, stream::update_loading_block_index_7),
        (0x8027_ec9c, 6) => (0x04b6_deff_8af2_6cb5, stream::update_loading_block_index_8),
        (0x8027_ecb4, 16) => (0x475e_a67f_1bf2_2908, stream::update_loading_block_index_9),
        (0x8027_ecf8, 3) => (
            0x0056_e3ec_5027_5d47,
            shared::store_call_13::<29, 0x128, 6, 3, 30, 0x801b_1180>,
        ),
        (0x8027_ecfc, 2) => (0x4709_ba28_d61b_9699, resume::<30, 0x801b_1180>),
        (0x8027_ed04, 2) => (0xc757_a0aa_6d8e_f1a7, leave::<48, 0x802d_cdbc>),
        (0x8027_ed0c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // calc_start_offset
        (0x8027_ede0, 14) => (
            0x5266_98b5_b5be_afb5,
            shared::store_branch_6::<32, 36, 28, 24, 20, 16, 232, 6, 3, 4, 5, 0x8027_ee20>,
        ),
        (0x8027_ee20, 3) => (
            0xf667_b728_0bf6_772b,
            shared::inspect_branch_13::<3, 0x14c, 0, 0x8027_ee34>,
        ),
        (0x8027_ee34, 2) => (
            0xd3ef_f7f2_6d60_7310,
            shared::test_branch_24::<0, 0x8027_ee58>,
        ),
        (0x8027_ee3c, 7) => (0xc8bf_0881_3277_0e22, stream::calc_start_offset),
        (0x8027_ee58, 5) => (0x03d4_2afc_6746_c15b, stream::calc_start_offset_2),
        (0x8027_eea8, 17) => (0x8c5b_3a7c_3f58_b47d, stream::calc_start_offset_3),
        // get_player_track
        (0x8027_f020, 2) => (0xb71c_e01c_d38a_feff, stream::get_player_track),
        (0x8027_f030, 4) => (0x82d6_968c_243f_7b36, stream::get_player_track_2),
        // execute
        (0x8027_f040, 10) => (0xffd0_ef86_6747_2b80, stream::execute),
        (0x8027_f068, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x8027_f07c>),
        (0x8027_f07c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // detach_entry_8027f1a0
        (0x8027_f1a0, 15) => (0xf755_5b3d_3c4e_78a1, stream::detach_entry),
        (0x8027_f1dc, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x8027_f1f0>),
        (0x8027_f1f4, 5) => (0x954b_9851_de21_3034, stream::detach_entry_2),
        (0x8027_f208, 4) => (0x9438_6777_6a2a_fd95, stream::detach_entry_3),
        (0x8027_f218, 6) => (0xe332_3568_e273_06c7, shared::inspect_call_10),
        (0x8027_f230, 3) => (
            0x51a4_dc62_1ea5_110e,
            shared::setup_call_5::<3, 30, 4, 29, 0x8026_db00>,
        ),
        (0x8027_f23c, 6) => (0x7c21_f171_ddf4_e74b, stream::detach_entry_4),
        (0x8027_f254, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // forward_to_8027f3c0_8027f420
        (0x8027_f420, 2) => (
            0xc8cc_5be7_fb0f_996a,
            shared::setup_next_3::<180, 0x8027_f3c0>,
        ),
        // forward_to_8027f3b0_8027f430
        (0x8027_f430, 2) => (
            0xc8cb_7be7_fb0e_1cca,
            shared::setup_next_3::<180, 0x8027_f3b0>,
        ),
        // set_track_volume
        (0x8027_f890, 11) => (
            0x7af7_7244_1214_0e78,
            shared::store_call_14::<112, 116, 64, 96, 80, 0x802d_cd68>,
        ),
        (0x8027_f8bc, 5) => (0xa2cd_803e_119e_f685, stream::set_track_volume),
        (0x8027_f8d0, 8) => (0x7ff1_bc1c_1a8a_0013, stream::set_track_volume_2),
        (0x8027_f8f0, 3) => (
            0x093f_56a2_8c72_dcc6,
            shared::setup_call_9::<24, 0x110, 4, 27, 0x8027_f020>,
        ),
        (0x8027_f8fc, 2) => (0xd772_78b6_4e46_0513, result::<true, 0x8027_f980>),
        (0x8027_f904, 2) => (0x5792_9461_c821_1eb3, stream::set_track_volume_3),
        (0x8027_f90c, 2) => (0xfd54_8222_b0d5_f2ea, stream::set_track_volume_4),
        (0x8027_f918, 4) => (0x9a5c_bb23_4aae_8ec8, stream::set_track_volume_5),
        (0x8027_f930, 25) => (0x4d36_b4ef_f940_0ac6, stream::set_track_volume_6),
        (0x8027_f980, 5) => (0x4699_ae79_d65f_9694, stream::set_track_volume_7),
        (0x8027_f98c, 2) => (0xd8d6_3454_7afb_027c, stream::set_track_volume_8),
        (0x8027_f994, 2) => (
            0x4570_1de5_271b_66bf,
            shared::test_branch_16::<25, 0x8027_f8f0>,
        ),
        (0x8027_f99c, 2) => (0xd164_553d_a3dc_cc42, resume::<31, 0x801b_1180>),
        (0x8027_f9a4, 8) => (
            0x103f_54cf_a89f_dc4c,
            shared::setup_call_20::<64, 96, 80, 0x802d_cdb4>,
        ),
        (0x8027_f9c4, 4) => (0xdf64_1b36_16ef_f4ba, finish::<112>),
        // is_field_e28_set_8027fbd0
        (0x8027_fbd0, 5) => (0x329c_7730_d586_206a, shared::inspect_return_7::<0xe28>),
        // get_addr_110_8027fc00
        (0x8027_fc00, 2) => (0xdb9b_b7d5_c056_505b, shared::setup_return::<3, 0x110>),
        // get_field_213_8027fc20
        (0x8027_fc20, 2) => (0x46de_36d0_bd3a_88b5, stream::get_field_213),
        // get_element_player_list_8027fc30
        (0x8027_fc30, 2) => (0xa58e_a321_c472_44ee, stream::get_element_player_list),
        // set_global_sda_4928_b236_8027fc40
        (0x8027_fc40, 3) => (
            0x4d62_52e6_54a9_0fd7,
            shared::store_return_3::<0x4980, 0x4928>,
        ),
        // ct
        (0x8027_fc50, 11) => (0xc1f2_2019_2d14_4b8d, stream::construct),
        (0x8027_fc80, 3) => (
            0x3d69_5c21_6bae_217a,
            shared::inspect_branch::<4, 30, 0x8027_fc90>,
        ),
        (0x8027_fc90, 2) => (0x21bf_8bc2_2f3d_cb74, stream::construct_2),
        (0x8027_fc98, 5) => (0xbca9_f419_8a99_c384, callback::<30, 8>),
        (0x8027_fcb0, 2) => (
            0x9f75_6e4e_4947_d80a,
            shared::test_branch_4::<3, 31, 0x8027_fcc0>,
        ),
        (0x8027_fcb8, 2) => (
            0xa318_8a92_2f11_d276,
            shared::setup_next_4::<0, 0x8027_fcd0>,
        ),
        (0x8027_fcc4, 2) => (0xad47_12a9_20d7_5ca1, result::<false, 0x8027_fcb0>),
        (0x8027_fcd0, 2) => (0x609f_f73f_c2f8_2016, shared::test_branch::<0, 0x8027_fcdc>),
        (0x8027_fce0, 2) => (
            0xf5dd_227b_c6c0_93d0,
            shared::test_branch::<30, 0x8027_fd24>,
        ),
        (0x8027_fce8, 6) => (0x8642_c050_d5c8_baac, stream::construct_3),
        (0x8027_fd00, 2) => (0xd773_10b6_4e47_075b, result::<true, 0x8027_fd1c>),
        (0x8027_fd1c, 10) => (0xba71_5b3d_9ae4_c3a0, stream::construct_4),
        (0x8027_fd28, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // detach_sound
        (0x8027_fd50, 3) => (
            0x549a_d07c_18c6_8e07,
            shared::inspect_branch_12::<3, 4, 0x8027_fd70>,
        ),
        (0x8027_fd5c, 3) => (
            0x72a7_5f44_9e09_7d65,
            shared::inspect_branch_15::<4, 0xe28, 3, 0, 0x8027_fd70>,
        ),
        (0x8027_fd68, 5) => (0xedf3_eb52_30ab_f249, stream::detach_sound),
        (0x8027_fd70, 3) => (0x655e_f9f5_c8a0_a32f, stream::detach_sound_2),
        (0x8027_fd7c, 3) => (0xddab_fbe8_0033_e302, shared::store_return_6),
        // dt
        (0x8027_fd90, 7) => (0x245b_d81c_a0ab_5fc6, shared::store_branch_4::<0x8027_fdb8>),
        (0x8027_fdac, 2) => (
            0xfe92_1c46_36e6_e392,
            shared::test_branch_18::<4, 0x8027_fdb8>,
        ),
        (0x8027_fdb8, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // get_instance
        (0x8027_fdd0, 7) => (
            0x3ce6_3ffe_cabf_7551,
            shared::store_branch_7::<0x4920, 0x8027_fe50>,
        ),
        (0x8027_fdec, 10) => (0xd51b_54f0_7460_cdad, stream::get_instance),
        (0x8027_fe14, 5) => (0x96ac_d5c3_2fcb_7831, stream::get_instance_2),
        (0x8027_fe28, 2) => (
            0xe2f4_05f6_bdf0_cd05,
            shared::setup_call_4::<31, 52, 3, 0x801b_4b20>,
        ),
        (0x8027_fe30, 6) => (0x76a0_d74d_481e_78e4, stream::get_instance_3),
        (0x8027_fe48, 9) => (0xdf1c_3561_4fea_2515, stream::get_instance_4),
        (0x8027_fe50, 7) => (0x31bb_1419_249b_bd3b, stream::get_instance_5),
        // task_list_ctor_8027ff40
        (0x8027_ff40, 6) => (0xedd6_2fe3_80a5_8a03, stream::task_list_ctor),
        // append_task
        (0x8027_ff60, 10) => (
            0xf6c9_e976_aad2_2619,
            shared::store_call_3::<32, 36, 28, 24, 20, 3, 30, 4, 31, 5, 0x801b_1140>,
        ),
        (0x8027_ff88, 10) => (0x3185_e4d7_3047_022e, stream::append_task),
        (0x8027_ffb0, 2) => (
            0xe146_e4ae_6be1_e736,
            shared::setup_call_4::<29, 44, 3, 0x801b_5d80>,
        ),
        (0x8027_ffb8, 2) => (0xd15c_6d3d_a3d5_235c, resume::<31, 0x801b_1180>),
        (0x8027_ffc0, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // pop_task
        (0x8027_ffe0, 9) => (0x42ab_e68e_4fec_4ee1, stream::pop_task),
        _ => return None,
    })
}
