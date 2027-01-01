//! E1 players block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // create
        (0x8026_a010, 5) => (0x8516_f607_4dde_7343, enter::<48, 0x802d_cd70>),
        (0x8026_a024, 6) => (0x27b5_c2db_f487_a12b, players::create),
        (0x8026_a0e4, 5) => (0xcbbe_9a38_b060_961f, players::create_2),
        (0x8026_a100, 3) => (0x683b_ec43_fe87_cd8c, players::create_3),
        (0x8026_a10c, 3) => (0x21ac_8340_2fb0_6a24, players::create_4),
        (0x8026_a120, 3) => (0xaf69_015f_09e5_ee5c, players::create_5),
        (0x8026_a12c, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8026_a13c>),
        (0x8026_a13c, 2) => (
            0x86d8_8778_0186_08de,
            shared::setup_branch::<5, 0x8026_a168>,
        ),
        (0x8026_a144, 14) => (0x4fc1_f47f_ebd2_e5f3, players::create_6::<26>),
        (0x8026_a17c, 3) => (
            0x005c_d521_051d_84a4,
            shared::test_branch_10::<0, 0x8026_a190>,
        ),
        (0x8026_a190, 3) => (
            0x050d_9cd6_9065_4c9a,
            shared::setup_call_10::<48, 0x802d_cdbc>,
        ),
        (0x8026_a19c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // alloc
        (0x8026_a2a0, 5) => (0x852f_2a07_4df3_5d80, enter::<48, 0x802d_cd74>),
        (0x8026_a2b4, 10) => (0x0065_605a_282a_824a, players::alloc),
        (0x8026_a2dc, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8026_a2ec>),
        (0x8026_a2ec, 3) => (0x8e61_1fba_fb87_f9c8, players::alloc_2),
        (0x8026_a2f8, 13) => (0x4869_6f29_5240_e373, players::alloc_3),
        (0x8026_a32c, 3) => (
            0x6cca_6f65_b239_472a,
            shared::setup_call::<1, 48, 3, 31, 11, 0x802d_cdc0>,
        ),
        (0x8026_a338, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // save_state
        (0x8026_a350, 8) => (0x3f35_65d7_74ee_6379, players::save_state),
        (0x8026_a370, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8026_a380>),
        (0x8026_a380, 4) => (0x2c05_7c74_dd08_2746, players::save_state_2),
        (0x8026_a390, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8026_a3a0>),
        (0x8026_a3a0, 2) => (
            0x86d8_8778_0186_08de,
            shared::setup_branch::<5, 0x8026_a3cc>,
        ),
        (0x8026_a3a8, 14) => (0x10fa_6ada_3fb5_def1, players::create_6::<31>),
        (0x8026_a3e0, 3) => (
            0x005c_e121_051d_9908,
            shared::test_branch_10::<0, 0x8026_a400>,
        ),
        (0x8026_a400, 7) => (0xe160_c640_f970_6408, players::save_state_3),
        // process_effect_channels_8026b560
        (0x8026_b560, 7) => (0x7444_be33_4cde_7df3, players::process_effect_channels),
        (0x8026_b57c, 2) => (
            0xa62d_8471_f33b_52ac,
            shared::test_branch_12::<8, 0x8026_b5a8>,
        ),
        (0x8026_b584, 9) => (0xb558_0c0a_a353_2f39, players::process_effect_channels_2),
        (0x8026_b5a8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // create_impl
        (0x8026_d860, 12) => (0x4b4d_c89e_0f50_d1c6, players::create_impl),
        (0x8026_d890, 9) => (0xd729_5893_a293_45ff, players::create_impl_2),
        (0x8026_d8b4, 3) => (0x6d61_516a_7318_3559, players::create_impl_3),
        (0x8026_d8c0, 5) => (0xb9b8_ce44_2848_763f, players::create_impl_4),
        (0x8026_d8d4, 32) => (0x749d_c361_79cc_163f, players::create_impl_5),
        (0x8026_d958, 4) => (0x78a5_b81c_b3d8_1177, players::create_impl_6),
        (0x8026_d968, 5) => (0x389b_348b_625d_3c42, players::create_impl_7),
        (0x8026_d980, 9) => (0x6d0f_47ba_75a6_098f, shared::inspect_return_5::<30>),
        // alloc_impl
        (0x8026_daa0, 7) => (
            0x3563_302d_208f_a7b5,
            shared::store_call_7::<30, 0x801b_1140>,
        ),
        (0x8026_dabc, 3) => (
            0x83fc_f4da_8b59_cd37,
            shared::inspect_branch::<30, 31, 0x8026_dad4>,
        ),
        (0x8026_dad4, 3) => (0x9b85_fd8e_cef3_a2b4, players::alloc_impl),
        (0x8026_dae0, 7) => (0x64cf_3692_4d5c_2f4b, players::alloc_impl_2),
        // free_impl
        (0x8026_db00, 8) => (0x5261_0151_e8e6_7c77, shared::store_call_8::<0x801b_1140>),
        (0x8026_db20, 4) => (0x99f5_8547_92f8_2af5, players::free_impl),
        (0x8026_db30, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // update
        (0x8026_dba0, 5) => (0x861f_7718_359b_d91a, players::update),
        (0x8026_dbd4, 25) => (0x585b_8cad_6ed0_5797, players::update_2),
        // get_value
        (0x8026_dc40, 5) => (0x9f11_480c_ac2a_739a, players::get_value),
        (0x8026_dd50, 2) => (0x1583_755f_dabd_206c, shared::setup_return::<1, 32>),
        // ct
        (0x8026_dd60, 6) => (0xd847_0f8d_7a03_8923, shared::store_call_2::<0x8027_5640>),
        (0x8026_dd78, 7) => (0xce0a_7857_5ca3_745e, players::construct),
        (0x8026_dd94, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // forward_to_step_sequence_tracks_8026e2a0
        (0x8026_e2a0, 2) => (
            0x331d_1895_7526_c09e,
            shared::setup_next_3::<192, 0x8026_e200>,
        ),
        // ct
        (0x8026_f690, 6) => (0xd7d6_bf8d_79a3_f97c, shared::store_call_2::<0x8027_5640>),
        (0x8026_f6a8, 5) => (0x31e5_5ea1_c3b5_450d, players::construct_2),
        (0x8026_f6bc, 8) => (0xe002_6fad_3020_1497, shared::store_return_2::<0x1d8>),
        (0x8027_0120, 18) => (0x21e6_87ef_e18b_af56, players::construct_3),
        (0x8027_0168, 3) => (
            0x66c5_8bed_3129_d32c,
            shared::setup_call_9::<31, 64, 4, 31, 0x801a_ba70>,
        ),
        (0x8027_0174, 2) => (
            0x99de_ee28_ae5c_d7ac,
            shared::setup_call_4::<31, 112, 3, 0x801a_b2e0>,
        ),
        (0x8027_017c, 3) => (
            0x99ea_5bf2_9f74_e0dd,
            shared::setup_call_9::<31, 112, 4, 31, 0x801a_ba70>,
        ),
        (0x8027_0188, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // update
        (0x8027_0330, 3) => (0xcd3e_3308_5f56_7999, players::update_3),
        (0x8027_033c, 3) => (
            0xfa3c_ca26_8b52_c8b3,
            shared::inspect_branch_7::<3, 12, 4, 0x8027_034c>,
        ),
        (0x8027_034c, 5) => (0x5058_5dde_6209_a94c, players::update_4),
        (0x8027_0350, 4) => (0xd5e6_90cd_755b_bbbd, players::update_5),
        // remote_speaker_exec_command_80270370
        (0x8027_0370, 2) => (
            0x52ab_7a54_2162_5ba1,
            shared::test_branch_11::<4, 0x8027_038c>,
        ),
        (0x8027_0378, 2) => (
            0x3c90_0ae8_e12a_1664,
            shared::test_branch_12::<4, 0x8027_03b0>,
        ),
        (0x8027_0380, 2) => (
            0x6d2c_5bfa_2b24_29ab,
            shared::test_branch_14::<4, 0x8027_03d8>,
        ),
        (0x8027_038c, 9) => (0x37e2_c57e_049d_af97, players::remote_speaker_exec_command),
        (0x8027_03b0, 10) => (
            0xd22a_3d71_4144_158e,
            players::remote_speaker_exec_command_2,
        ),
        // update_stream_data
        (0x8027_0410, 5) => (0xafef_fe13_6996_2fdc, enter::<64, 0x802d_cd6c>),
        (0x8027_0424, 5) => (0x8770_b51d_36e1_f5e8, players::update_stream_data),
        (0x8027_0438, 4) => (
            0x3581_2b80_bc26_dabd,
            shared::inspect_branch_11::<3, 2, 30, 0x8027_0538>,
        ),
        (0x8027_0448, 9) => (0x50d6_306d_a819_ea9d, players::update_stream_data_2),
        (0x8027_0460, 3) => (
            0x0afe_8066_6907_d6cc,
            shared::inspect_branch_12::<6, 0, 0x8027_0474>,
        ),
        (0x8027_0474, 3) => (
            0xc7aa_34fe_cd06_1e98,
            shared::inspect_branch_7::<6, 4, 0, 0x8027_0488>,
        ),
        (0x8027_0488, 3) => (
            0x72ac_9130_359b_d144,
            shared::inspect_branch_7::<6, 8, 0, 0x8027_049c>,
        ),
        (0x8027_049c, 3) => (
            0xb82c_06ee_df81_d1d0,
            shared::inspect_branch_7::<6, 12, 0, 0x8027_04b0>,
        ),
        (0x8027_04b0, 3) => (
            0x9828_d63a_cab8_8cfc,
            shared::inspect_branch_7::<6, 16, 0, 0x8027_04c4>,
        ),
        (0x8027_04c4, 3) => (
            0xa7ca_8adc_feb4_2ac8,
            shared::inspect_branch_7::<6, 20, 0, 0x8027_04d8>,
        ),
        (0x8027_04d8, 3) => (
            0x4125_24c1_db79_ff34,
            shared::inspect_branch_7::<6, 24, 0, 0x8027_04ec>,
        ),
        (0x8027_04ec, 3) => (
            0xf17b_589d_0e52_ea80,
            shared::inspect_branch_7::<6, 28, 0, 0x8027_0500>,
        ),
        (0x8027_0500, 3) => (
            0x36fa_ee5b_b839_216c,
            shared::inspect_branch_7::<6, 32, 0, 0x8027_0514>,
        ),
        (0x8027_0514, 3) => (
            0xf3a6_a2f4_1c37_6938,
            shared::inspect_branch_7::<6, 36, 0, 0x8027_0528>,
        ),
        (0x8027_0528, 3) => (0x1009_7eae_0e9d_0a29, players::update_stream_data_3),
        (0x8027_053c, 2) => (0xf08c_c1ef_64df_11c9, shared::test_branch::<5, 0x8027_0548>),
        (0x8027_0544, 5) => (0xc40a_87b6_4cfa_5ba5, players::update_stream_data_4),
        (0x8027_0558, 2) => (
            0xf5dc_ea7b_c6c0_34a8,
            shared::test_branch::<30, 0x8027_0564>,
        ),
        (0x8027_0564, 3) => (
            0x4ba9_2423_b31d_d379,
            shared::test_branch_15::<0, 31, 0x8027_057c>,
        ),
        (0x8027_057c, 2) => (
            0xf5dc_3a7b_c6bf_0998,
            shared::test_branch::<30, 0x8027_0638>,
        ),
        (0x8027_0638, 2) => (
            0xdde8_e07d_9a4e_fb5c,
            shared::test_branch::<26, 0x8027_06b4>,
        ),
        (0x8027_06b4, 2) => (
            0x1750_7f32_2434_4d4b,
            shared::test_branch::<31, 0x8027_06fc>,
        ),
        (0x8027_06fc, 3) => (0x1fb1_e93d_39b1_0ccb, players::update_stream_data_5),
        (0x8027_0708, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // speaker_on_callback
        (0x8027_0720, 9) => (0x7701_0e1b_a92e_323f, shared::store_call_9::<0x8027_0ad0>),
        (0x8027_0744, 2) => (
            0xd281_ca4e_938c_5d4e,
            shared::setup_call_11::<4, 29, 0x8027_0b70>,
        ),
        (0x8027_074c, 3) => (
            0xb78e_f1c9_919e_c3e6,
            shared::test_branch_3::<30, 31, 3, 0x8027_0774>,
        ),
        (0x8027_0774, 6) => (0x95a3_50e2_3b51_93d3, players::speaker_on_callback),
        (0x8027_078c, 4) => (0x21e2_0257_5e08_f0b7, players::speaker_on_callback_2),
        (0x8027_07c8, 2) => (
            0xf5dc_be7b_c6bf_e9e4,
            shared::test_branch::<30, 0x8027_0808>,
        ),
        (0x8027_0808, 9) => (0x7a59_6eca_e5c2_9d18, players::speaker_on_callback_3),
        // speaker_play_callback
        (0x8027_0830, 9) => (0x7704_821b_a931_2d32, shared::store_call_9::<0x8027_0ad0>),
        (0x8027_0854, 2) => (
            0xd292_9a4e_939a_7ef1,
            shared::setup_call_11::<4, 29, 0x8027_0b70>,
        ),
        (0x8027_085c, 3) => (
            0xb78e_f1c9_919e_c3e6,
            shared::test_branch_3::<30, 31, 3, 0x8027_0884>,
        ),
        (0x8027_0884, 3) => (0xe5ea_3ec8_e164_d880, players::speaker_play_callback),
        (0x8027_08bc, 2) => (0xea3e_1304_556d_a26d, players::speaker_play_callback_2),
        (0x8027_08c4, 3) => (
            0x9017_e1e7_14f9_87df,
            shared::inspect_branch_2::<3, 4, 0x8027_08f4>,
        ),
        (0x8027_08d0, 3) => (
            0xe5d9_faf7_df4a_8756,
            shared::inspect_branch_7::<3, 56, 12, 0x8027_08f4>,
        ),
        (0x8027_08dc, 4) => (0x7ae6_9876_b6e2_086e, players::speaker_play_callback_3),
        (0x8027_08ec, 11) => (0xbe73_f79c_29dc_3c29, players::speaker_play_callback_4),
        // get_instance
        (0x8027_0ad0, 9) => (
            0xec5f_dd6f_4d9d_d451,
            players::get_instance::<32, 36, 28, 24, 20, 0x8027_0b44>,
        ),
        (0x8027_0af4, 8) => (0x67fe_5a57_0a9c_9ab6, players::get_instance_2),
        (0x8027_0b0c, 2) => (0x7be9_3d42_7660_49b3, resume::<29, 0x8027_0120>),
        (0x8027_0b14, 3) => (0x1b5d_54f4_cd2e_b7ec, players::get_instance_3),
        (0x8027_0b20, 18) => (0x0ddd_7961_0ec2_03ed, players::get_instance_4),
        (0x8027_0b44, 9) => (0xa074_418c_090d_17e2, players::get_instance_5),
        // setup
        (0x8027_0b80, 8) => (0x1474_467f_6850_03df, players::setup),
        (0x8027_0ba0, 2) => (
            0x0e40_4bc9_cf68_891e,
            shared::setup_call_4::<3, 8, 3, 0x801a_b2e0>,
        ),
        (0x8027_0bac, 21) => (0x4321_8700_4b12_1059, players::setup_2),
        (0x8027_0c00, 7) => (0x923d_ced7_2389_e770, players::setup_3),
        // remote_speaker_alarm_proc
        (0x8027_0c20, 9) => (
            0x855d_6070_34b8_7cc1,
            players::get_instance::<112, 116, 108, 104, 100, 0x8027_0c94>,
        ),
        (0x8027_0c94, 3) => (0xbb98_7caf_9d15_24c0, players::remote_speaker_alarm_proc),
        (0x8027_0ca0, 2) => (0x725a_7e82_14ac_5c09, players::remote_speaker_alarm_proc_2),
        (0x8027_0ca8, 5) => (0xc0e0_8a5e_c3cb_a93b, players::remote_speaker_alarm_proc_3),
        (0x8027_0cb0, 3) => (0x3c96_bcb7_06d6_1251, players::remote_speaker_alarm_proc_4),
        (0x8027_0cbc, 4) => (0x417b_241d_4667_2659, players::remote_speaker_alarm_proc_5),
        (0x8027_0ccc, 3) => (
            0x2f2f_1356_0575_b285,
            shared::setup_call::<1, 8, 3, 29, 4, 0x8027_0410>,
        ),
        (0x8027_0cd8, 2) => (0x7be9_8142_7660_bd3f, resume::<29, 0x8027_0330>),
        (0x8027_0ce0, 5) => (0xcd82_c4e8_7254_669a, players::remote_speaker_alarm_proc_6),
        (0x8027_0cf4, 2) => (0xd73e_625a_6ce1_c34c, shared::setup_call_12::<0x801a_2120>),
        (0x8027_0cfc, 7) => (0x3790_b16c_f369_baae, pop::<112, 29>),
        // init_seq_player
        (0x8027_0e60, 19) => (0x0c27_de21_32dd_8521, players::init_seq_player),
        // parse_next_tick
        (0x8027_1bb0, 5) => (0x7e1a_8507_4a63_ae68, enter::<48, 0x802d_cd68>),
        (0x8027_1bc4, 3) => (
            0xb9c7_622f_f32e_baa7,
            shared::setup_call_5::<24, 3, 25, 4, 0x8027_b5f0>,
        ),
        (0x8027_1bd0, 2) => (
            0xdc79_3d36_cfa9_05a5,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_1bd8, 8) => (0x7d3c_78ef_515a_e49f, players::parse_next_tick),
        (0x8027_1be8, 4) => (0x1cc9_41c7_bc03_b0aa, players::parse_next_tick_2),
        (0x8027_1bf8, 2) => (0x50d8_1bc0_e391_65a2, resume::<28, 0x8027_31d0>),
        (0x8027_1c00, 3) => (
            0xf7c7_a648_484c_b195,
            shared::setup_call_5::<3, 28, 4, 25, 0x8027_32a0>,
        ),
        (0x8027_1c0c, 2) => (0x9f50_1aa9_19e2_3060, shared::test_branch_8::<0x8027_1c78>),
        (0x8027_1c78, 3) => (
            0x69a4_682f_cd09_4b3d,
            shared::inspect_branch_2::<28, 5, 0x8027_1c88>,
        ),
        (0x8027_1c84, 5) => (0x0948_b317_2ed8_f779, players::parse_next_tick_3),
        (0x8027_1c88, 4) => (0xd0a4_2b5a_56c9_a635, players::parse_next_tick_4),
        (0x8027_1c98, 2) => (
            0xdde1_28d0_9772_e8ce,
            shared::test_branch_16::<27, 0x8027_1cb4>,
        ),
        (0x8027_1cb8, 2) => (
            0xdc79_4536_cfa9_133d,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_1cc0, 3) => (0xb4f8_2c13_171f_7b12, players::parse_next_tick_5),
        (0x8027_1ccc, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // step_sequence_tracks_80271d20
        (0x8027_1d20, 7) => (
            0xa9af_2247_99cd_36a0,
            shared::store_call_7::<30, 0x8027_b5f0>,
        ),
        (0x8027_1d3c, 2) => (
            0xdc76_7936_cfa7_35c2,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_1d44, 3) => (
            0xd038_0399_5536_17fd,
            shared::inspect_branch_9::<30, 204, 0x8027_1d60>,
        ),
        (0x8027_1d60, 3) => (
            0xe648_ae40_a899_ccea,
            shared::inspect_branch_9::<30, 205, 0x8027_1d7c>,
        ),
        (0x8027_1d7c, 3) => (
            0xd6fe_725d_8a4c_2895,
            shared::inspect_branch_13::<30, 220, 0, 0x8027_1d98>,
        ),
        (0x8027_1d88, 4) => (0x69b3_9840_133b_a3f0, players::step_sequence_tracks),
        (0x8027_1da4, 3) => (
            0xcf83_ab85_e803_b9bb,
            shared::inspect_branch_9::<30, 206, 0x8027_1dbc>,
        ),
        (0x8027_1db0, 3) => (0x4184_b6d5_66b1_c2ba, shared::setup_call_6::<0x8027_1e30>),
        (0x8027_1dc0, 2) => (
            0xdc73_8936_cfa5_1b1b,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>,
        ),
        (0x8027_1dc8, 3) => (0x675e_2b1e_97e3_c151, players::step_sequence_tracks_2),
        (0x8027_1dcc, 2) => (0xd8c7_d453_4013_000a, players::step_sequence_tracks_3),
        (0x8027_1ddc, 3) => (
            0x81cf_85bc_6d83_cc24,
            shared::inspect_branch_7::<30, 0x100, 3, 0x8027_1dec>,
        ),
        (0x8027_1dec, 4) => (0x6eb1_074a_59c4_e646, players::step_sequence_tracks_4),
        (0x8027_1e00, 2) => (
            0xdc76_6d36_cfa7_215e,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_1e0c, 2) => (
            0xdc76_6936_cfa7_1a92,
            shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>,
        ),
        (0x8027_1e14, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // update_tick
        (0x8027_1e30, 32) => (0xe9a9_87c6_ef89_f3ee, players::update_tick),
        (0x8027_1eb0, 3) => (0x7a95_ee1e_4b0e_1c15, players::update_tick_2),
        (0x8027_1ebc, 9) => (0x1b40_6be5_dffa_3d9a, players::update_tick_3),
        (0x8027_1ee0, 4) => (0x11b2_0f1d_033f_37a4, players::update_tick_4),
        (0x8027_1ef0, 2) => (0xd76f_92b6_4e43_fb6a, result::<true, 0x8027_1ff4>),
        (0x8027_1ff4, 16) => (0xc599_284b_bf6a_6fc3, players::update_tick_5),
        _ => return None,
    })
}
