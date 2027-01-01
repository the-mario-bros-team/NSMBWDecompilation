//! E1 channels block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // set_mix
        (0x8026_3768, 3) => (0xf0e4_43c0_f3a2_ad82, channels::set_mix::<18, 0x8026_377c>),
        (0x8026_377c, 2) => (
            0xfa3b_c46c_c2fe_b0f6,
            channels::set_mix_2::<48, 0x8026_3794>,
        ),
        (0x8026_3794, 3) => (0xaac5_8ba7_b8fe_4bec, channels::set_mix::<20, 0x8026_37a8>),
        (0x8026_37a8, 2) => (
            0xe332_9a72_10dd_2660,
            channels::set_mix_2::<50, 0x8026_37c0>,
        ),
        (0x8026_37c0, 3) => (0xef5c_e794_730b_a5d6, channels::set_mix::<22, 0x8026_37d4>),
        (0x8026_37d4, 2) => (
            0xca2a_3b97_b2e2_cc82,
            channels::set_mix_2::<52, 0x8026_37ec>,
        ),
        (0x8026_37ec, 2) => (0x7fa6_0d99_67dc_2338, resume::<16, 0x801b_1180>),
        (0x8026_37f4, 3) => (
            0x7412_2537_d28a_0c40,
            shared::setup_call::<1, 128, 3, 19, 11, 0x802d_cd94>,
        ),
        (0x8026_3800, 4) => (0xcb55_cdc6_dfe2_155a, finish::<128>),
        // set_src
        (0x8026_38a0, 13) => (0x964b_e613_4779_5994, channels::set_src),
        (0x8026_38d4, 4) => (
            0xec3e_b75d_8fc2_6d17,
            channels::set_src_2::<31, 0, 30, 0x8026_38ec>,
        ),
        (0x8026_38ec, 2) => (
            0x49f9_0dc0_80e5_2e7e,
            shared::test_branch::<28, 0x8026_39bc>,
        ),
        (0x8026_39bc, 12) => (0x0f39_7ba4_decf_c647, channels::set_src_3),
        (0x8026_39ec, 4) => (
            0x02b7_51ec_4688_8741,
            channels::set_src_2::<31, 28, 29, 0x8026_3a04>,
        ),
        (0x8026_3a04, 3) => (0x8d5d_067f_a0e6_f6c1, shared::setup_call_2::<0x4870, 31>),
        (0x8026_3a10, 7) => (0x631c_0941_e74e_7881, channels::set_src_4),
        (0x8026_3a2c, 4) => (0x5304_b053_cc92_a638, channels::set_src_5),
        (0x8026_3a3c, 2) => (0x1be5_c128_bdb7_e017, resume::<30, 0x801b_1180>),
        (0x8026_3a44, 10) => (
            0x10c9_f9b3_6724_2192,
            shared::inspect_return::<68, 48, 44, 40, 36, 32, 64>,
        ),
        // set_ve
        (0x8026_3a70, 15) => (0x8656_5bf7_81e9_ddd3, channels::set_ve),
        (0x8026_3aac, 4) => (
            0x1eab_70a5_40e0_5f31,
            channels::set_src_2::<28, 0, 31, 0x8026_3ac4>,
        ),
        (0x8026_3ac4, 13) => (0x6ac8_6277_0316_b93d, channels::set_ve_2),
        (0x8026_3afc, 6) => (0x49d3_82c1_1ba7_27cd, channels::set_ve_3),
        (0x8026_3b18, 3) => (0xdf8c_0e04_06d4_650a, channels::set_ve_4),
        (0x8026_3b24, 3) => (
            0x3712_7f89_bc4c_a993,
            shared::inspect_branch::<28, 0, 0x8026_3b38>,
        ),
        (0x8026_3b38, 3) => (
            0xc76e_4f8b_6ba2_b1e6,
            shared::inspect_branch_2::<28, 12, 0x8026_3b50>,
        ),
        (0x8026_3b50, 2) => (0xf1ad_dbb3_9406_4dd2, channels::set_ve_5),
        (0x8026_3b58, 2) => (0xa6ea_c43d_8c0a_4676, resume::<31, 0x801b_1180>),
        (0x8026_3b60, 12) => (0x8af9_4eae_0a09_7aea, channels::set_ve_6),
        // set_lpf
        (0x8026_3b90, 10) => (
            0xe847_f6d3_d826_62aa,
            shared::store_call::<48, 52, 44, 40, 36, 32, 4, 31, 3>,
        ),
        (0x8026_3bb8, 4) => (0x26e2_9121_55b9_ab57, channels::set_lpf),
        (0x8026_3bd0, 2) => (0xea99_46ba_b247_5e42, channels::set_lpf_2),
        (0x8026_3bd8, 4) => (0xf219_ca19_358e_1966, channels::set_lpf_3),
        (0x8026_3be8, 4) => (
            0x5091_4b73_dca9_1a92,
            channels::set_src_2::<31, 4, 29, 0x8026_3c00>,
        ),
        (0x8026_3c00, 4) => (0x47cf_7306_a326_11e1, channels::set_lpf_4),
        (0x8026_3c10, 5) => (0xcfac_185b_283c_04ed, channels::set_lpf_5),
        (0x8026_3cf8, 2) => (0x1bf0_ad28_bdc1_c5a0, resume::<30, 0x801b_1180>),
        (0x8026_3d00, 8) => (0xc299_8ff8_0d74_9b7a, pop::<48, 28>),
        // sync
        (0x8026_4220, 6) => (0x9eb9_1da3_078b_1f53, shared::store_call_2::<0x801b_1140>),
        (0x8026_4238, 3) => (
            0x85ef_4fa4_72ac_3e45,
            shared::inspect_branch::<31, 5, 0x8026_424c>,
        ),
        (0x8026_424c, 18) => (0x52aa_7b67_6842_c18e, channels::sync),
        (0x8026_4294, 9) => (0x98f2_7366_1ad3_953c, channels::sync_2),
        (0x8026_4298, 8) => (0x1b64_6baa_d8a2_c04f, channels::sync_3),
        (0x8026_42b8, 3) => (0xbe59_cbf9_98d3_c4c6, channels::sync_4),
        (0x8026_42bc, 2) => (0xdc22_8011_709b_9946, channels::sync_5),
        (0x8026_42c4, 3) => (0xa94b_532a_1c5d_88b5, channels::sync_6),
        (0x8026_42c8, 2) => (
            0x3072_7e79_385d_f989,
            shared::test_branch_2::<0, 4, 0x8026_42dc>,
        ),
        (0x8026_42d0, 3) => (0x967a_453d_b924_eb6d, channels::sync_7),
        (0x8026_42dc, 8) => (0x84b0_f396_7849_6ecb, channels::sync_8),
        (0x8026_42e4, 6) => (0x87b0_2693_37b4_09f6, channels::sync_9),
        (0x8026_4324, 4) => (0x8b7f_155d_caca_9b07, channels::sync_10),
        (0x8026_4358, 4) => (0x7e18_dec9_6ca6_3d62, channels::sync_11),
        (0x8026_4368, 3) => (0x8722_275e_592e_15d0, channels::sync_12),
        (0x8026_4374, 17) => (0xe4b9_fe5c_cfb7_25de, channels::sync_13),
        (0x8026_437c, 15) => (0xccb8_22b4_7460_0f2f, channels::sync_14),
        (0x8026_43b8, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // set_voice_mix
        (0x8026_4400, 10) => (
            0xfb65_2af9_b079_f6d8,
            shared::store_call_3::<32, 36, 28, 24, 20, 4, 30, 3, 31, 5, 0x801b_1140>,
        ),
        (0x8026_4428, 3) => (
            0xcaf5_17b9_b619_e5cf,
            shared::inspect_branch::<30, 6, 0x8026_443c>,
        ),
        (0x8026_443c, 6) => (0xd64a_b5d8_fe04_a3e3, channels::set_voice_mix),
        (0x8026_4454, 6) => (0x7d71_5c7e_e9d6_0132, channels::set_voice_mix_2),
        (0x8026_4458, 5) => (0xbf03_bf69_32ae_c7c1, channels::set_voice_mix_3),
        (0x8026_4470, 4) => (0xc103_4ded_6655_bf99, channels::set_voice_mix_4),
        (0x8026_4480, 5) => (0x2818_4db4_fd80_d663, channels::set_voice_mix_5),
        (0x8026_4484, 4) => (
            0x6224_c9da_9c02_947d,
            channels::set_voice_mix_6::<2, 4, 6, 0x8026_4498>,
        ),
        (0x8026_4498, 4) => (
            0x58ae_cf53_693d_d439,
            channels::set_voice_mix_6::<4, 6, 6, 0x8026_44ac>,
        ),
        (0x8026_44ac, 4) => (
            0x648b_9a90_9346_c445,
            channels::set_voice_mix_6::<6, 8, 6, 0x8026_44c0>,
        ),
        (0x8026_44c0, 4) => (
            0x0eb4_fa9a_ebf8_fd49,
            channels::set_voice_mix_6::<8, 10, 6, 0x8026_44d4>,
        ),
        (0x8026_44d4, 4) => (
            0x2637_7616_f33a_394d,
            channels::set_voice_mix_6::<10, 12, 6, 0x8026_44e8>,
        ),
        (0x8026_44e8, 4) => (
            0x8c37_01ff_c2c5_7249,
            channels::set_voice_mix_6::<12, 14, 6, 0x8026_44fc>,
        ),
        (0x8026_44fc, 4) => (
            0xf21e_7806_b18c_9205,
            channels::set_voice_mix_6::<14, 16, 6, 0x8026_4510>,
        ),
        (0x8026_4510, 4) => (
            0x8626_e053_6718_f699,
            channels::set_voice_mix_6::<16, 18, 6, 0x8026_4524>,
        ),
        (0x8026_4524, 4) => (
            0x96fa_b7f1_7baf_74fd,
            channels::set_voice_mix_6::<18, 20, 6, 0x8026_4538>,
        ),
        (0x8026_4538, 4) => (
            0x2271_2a0c_e35e_19b9,
            channels::set_voice_mix_6::<20, 22, 6, 0x8026_454c>,
        ),
        (0x8026_454c, 4) => (
            0xdce5_2902_412c_55c5,
            channels::set_voice_mix_6::<22, 24, 6, 0x8026_4560>,
        ),
        (0x8026_4560, 4) => (
            0x6f87_56a7_1ad7_2869,
            channels::set_voice_mix_6::<24, 26, 6, 0x8026_4574>,
        ),
        (0x8026_4574, 4) => (
            0x63b1_0eb7_73a8_d3ed,
            channels::set_voice_mix_6::<26, 28, 6, 0x8026_4588>,
        ),
        (0x8026_4588, 4) => (
            0x308c_fe66_bfdc_4e69,
            channels::set_voice_mix_6::<28, 30, 6, 0x8026_459c>,
        ),
        (0x8026_459c, 4) => (
            0x6a78_0678_5f72_2385,
            channels::set_voice_mix_6::<30, 32, 6, 0x8026_45b0>,
        ),
        (0x8026_45b0, 4) => (
            0x318f_92a3_e7f8_b8d9,
            channels::set_voice_mix_6::<32, 34, 6, 0x8026_45c4>,
        ),
        (0x8026_45c4, 4) => (
            0x5c1e_4a57_7c72_abfd,
            channels::set_voice_mix_6::<34, 36, 6, 0x8026_45d8>,
        ),
        (0x8026_45d8, 4) => (
            0x5747_1823_c30a_fa39,
            channels::set_voice_mix_6::<36, 38, 6, 0x8026_45ec>,
        ),
        (0x8026_45ec, 4) => (
            0xebb8_57d8_8d47_ee45,
            channels::set_voice_mix_6::<38, 40, 6, 0x8026_4600>,
        ),
        (0x8026_4600, 4) => (
            0x429e_ca62_6d69_5689,
            channels::set_voice_mix_6::<40, 42, 6, 0x8026_4614>,
        ),
        (0x8026_4614, 4) => (
            0xe221_1498_3187_22ab,
            channels::set_voice_mix_6::<42, 44, 4, 0x8026_4628>,
        ),
        (0x8026_4628, 4) => (0xc7c4_ab0e_84c1_776d, channels::set_voice_mix_7),
        (0x8026_4638, 5) => (0x3a3c_47ee_074a_4ce9, channels::set_voice_mix_8),
        (0x8026_464c, 4) => (0x7972_9f16_b522_cb10, channels::set_voice_mix_9),
        (0x8026_465c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // get_instance
        (0x8026_4ae0, 6) => (
            0x5d53_3ffe_feda_3541,
            shared::store_branch::<0x4990, 0x8026_4b54>,
        ),
        (0x8026_4af8, 21) => (0xd17b_3abe_2aaa_c91c, channels::get_instance),
        (0x8026_4b4c, 8) => (0x0c5b_950b_1e5c_8ee0, channels::get_instance_2),
        (0x8026_4b54, 6) => (0x785a_ba47_0c0d_dfc6, channels::get_instance_3),
        // get_required_mem_size
        (0x8026_4c00, 3) => (0x63d3_0968_8409_68bb, channels::get_required_mem_size),
        // setup
        (0x8026_4c10, 11) => (0xbcc9_db57_9ea8_ce82, channels::setup),
        (0x8026_4c3c, 8) => (0x3f89_c6e8_8f84_e014, channels::setup_2),
        (0x8026_4c5c, 2) => (
            0x2e86_4b35_e997_e7b3,
            shared::setup_next::<3, 16, 31, 0x8026_4c98>,
        ),
        (0x8026_4c64, 3) => (
            0xa580_be09_3e93_8f07,
            shared::test_branch_3::<30, 5, 30, 0x8026_4c7c>,
        ),
        (0x8026_4c70, 2) => (0x6824_ca28_e86b_8c05, resume::<30, 0x8026_1d60>),
        (0x8026_4c78, 6) => (0xbcbe_8218_9a64_fe91, shared::store_call_4::<28, 12, 64>),
        (0x8026_4c90, 5) => (
            0xa71e_d759_a76b_08ce,
            shared::inspect_branch_3::<30, 72, 29, 28, 40, 0x8026_4c64>,
        ),
        (0x8026_4c98, 3) => (
            0x4a89_6284_b138_efec,
            shared::inspect_branch_4::<28, 40, 29, 0x8026_4c64>,
        ),
        (0x8026_4ca4, 10) => (0x58c1_efd7_224f_2321, channels::setup_3),
        // free_ax_voice
        (0x8026_4f90, 10) => (
            0xfb0c_1bf8_f78e_1df4,
            shared::store_call::<32, 36, 28, 24, 20, 16, 3, 29, 4>,
        ),
        (0x8026_4fb8, 4) => (0x92fc_c8ff_4a64_61e3, channels::free_ax_voice),
        (0x8026_4fc8, 2) => (0x5a0d_3f0d_fc02_9498, channels::free_ax_voice_2),
        (0x8026_4fd0, 3) => (0x3bea_56ef_76bb_c6de, channels::free_ax_voice_3),
        (0x8026_4fe0, 4) => (
            0x8b30_4987_8562_e303,
            shared::inspect_branch_5::<29, 29, 30, 0x8026_5004>,
        ),
        (0x8026_5004, 4) => (
            0x6242_ca33_a292_fa0d,
            shared::setup_call_3::<29, 64, 3, 28, 4, 29, 0x8022_9190>,
        ),
        (0x8026_5014, 6) => (0xe288_663c_335e_0c33, shared::store_call_5::<28, 16, 8, 12>),
        (0x8026_502c, 2) => (0x1c15_c528_bde1_0aa5, resume::<30, 0x801b_1180>),
        (0x8026_5034, 2) => (0xa717_103d_8c30_0285, resume::<31, 0x801b_1180>),
        (0x8026_503c, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        // free_all_reserved_ax_voice
        (0x8026_5100, 5) => (0xb8be_cf13_6e9d_dce6, enter::<64, 0x802d_cd60>),
        (0x8026_5114, 4) => (
            0xb177_4a2c_b628_1460,
            shared::inspect_branch_6::<3, 24, 0, 31, 0x8026_5250>,
        ),
        (0x8026_5250, 2) => (0x67f0_5116_2f54_6002, leave::<64, 0x802d_cdac>),
        (0x8026_5258, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // get_fx_send
        (0x8026_5f60, 4) => (0x78c0_311c_ef61_6a37, channels::get_fx_send::<52>),
        // get_remote_out_volume
        (0x8026_5fa0, 4) => (0xccc4_10ac_8344_86bb, channels::get_fx_send::<64>),
        (0x8026_5fa8, 2) => (0xd765_ae5e_f83f_761a, channels::get_remote_out_volume),
        // update
        (0x8026_67f0, 11) => (0x0b71_f9d6_7ef5_7599, channels::update),
        (0x8026_681c, 4) => (
            0xb012_6b3e_63e9_2841,
            shared::inspect_branch_5::<29, 134, 31, 0x8026_6898>,
        ),
        (0x8026_6898, 4) => (0x9edc_0b15_8a0c_d9f4, channels::update_2),
        (0x8026_68a8, 3) => (
            0xe84b_61c9_f6f6_d231,
            shared::inspect_branch_2::<29, 132, 0x8026_6d58>,
        ),
        (0x8026_6d58, 7) => (0x7eda_140b_14f0_23be, pop::<160, 29>),
        // clear_global_sda_4980_c235_802677f0
        (0x8026_77f0, 3) => (0x78ac_3cb0_47b1_bc26, shared::store_return::<0x4980>),
        // get_instance
        (0x8026_7c40, 6) => (
            0x1456_6064_b9c7_efc1,
            shared::store_branch::<0x4978, 0x8026_7c9c>,
        ),
        (0x8026_7c58, 15) => (0x625f_4174_9606_5745, channels::get_instance_4),
        (0x8026_7c94, 8) => (0x5c79_204b_a9e5_330c, channels::get_instance_5),
        (0x8026_7c9c, 6) => (0xcf19_14bf_df31_8a42, channels::get_instance_6),
        // get_required_mem_size
        (0x8026_7d20, 3) => (0xf7e4_e657_11fc_359c, channels::get_required_mem_size_2),
        // setup
        (0x8026_7d30, 11) => (0x7f94_c2d8_f1dd_8c83, shared::store_call_6::<0x801b_1140>),
        (0x8026_7d5c, 4) => (
            0xc8f1_85e4_0f86_a464,
            shared::inspect_branch_5::<28, 16, 31, 0x8026_7d74>,
        ),
        (0x8026_7d74, 5) => (0x48d9_12dd_4b87_5bee, channels::setup_4),
        (0x8026_7d88, 7) => (0x5c95_dbec_52fc_c728, channels::setup_5),
        (0x8026_7da4, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        // update_all_channel
        (0x8026_7dd0, 8) => (0x641f_6354_2b16_16ba, channels::update_all_channel),
        (0x8026_7df0, 5) => (0x53ee_0a47_b945_f8c1, channels::update_all_channel_2),
        (0x8026_7e04, 2) => (
            0x72d5_02e7_515e_5cfd,
            shared::test_branch_4::<31, 30, 0x8026_7df0>,
        ),
        (0x8026_7e0c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // update
        (0x8026_7f40, 32) => (0x66ff_7d04_ed44_0416, channels::update_3),
        (0x8026_7f50, 30) => (0x862a_dfb1_c062_9487, channels::update_4),
        (0x8026_7fc0, 2) => (0x7a75_4677_8108_add8, channels::update_5),
        (0x8026_7fc8, 3) => (
            0x7fb4_db80_0587_ab60,
            shared::inspect_branch_2::<3, 53, 0x8026_7fd8>,
        ),
        (0x8026_7fd8, 2) => (
            0xb2b0_4225_4638_5083,
            shared::setup_call_4::<3, 28, 3, 0x8026_dc40>,
        ),
        (0x8026_7fe0, 5) => (0x7645_361b_c525_67bd, channels::update_6),
        (0x8026_7ffc, 9) => (0x9f34_9c0b_43e2_b9dd, channels::update_7),
        (0x8026_8020, 2) => (
            0x3548_8900_7636_1d78,
            shared::inspect_next::<161, 0x8026_8044>,
        ),
        (0x8026_8044, 10) => (0x73e6_089b_c674_f7db, channels::update_8),
        (0x8026_8070, 4) => (0x0d1b_b983_2203_8078, channels::update_9::<29, 0x8026_8090>),
        (0x8026_8090, 3) => (0x19dc_aff1_12ba_ca1f, channels::update_10),
        (0x8026_809c, 3) => (
            0x6489_a5f7_c4dd_7935,
            shared::inspect_branch_7::<30, 192, 0, 0x8026_81a8>,
        ),
        (0x8026_80a8, 3) => (0x12fe_95f2_0675_889f, channels::update_11),
        (0x8026_80b4, 3) => (
            0x027f_5663_132d_48a1,
            shared::inspect_branch_7::<30, 208, 3, 0x8026_85b0>,
        ),
        (0x8026_80c4, 2) => (
            0x49f9_0226_b1cb_3004,
            shared::inspect_call::<30, 208, 3, 0x8028_10a0>,
        ),
        (0x8026_80cc, 7) => (0xa8ce_3844_55c4_b52a, channels::update_12),
        (0x8026_80e8, 5) => (0x4675_2421_f062_f3e8, shared::inspect_call_2::<196>),
        (0x8026_80fc, 3) => (
            0xc6f7_6e5d_d66c_a5b9,
            shared::inspect_branch_7::<30, 200, 3, 0x8026_811c>,
        ),
        (0x8026_811c, 3) => (
            0xbecc_7ca3_fab0_a675,
            shared::inspect_branch_2::<30, 55, 0x8026_85b0>,
        ),
        (0x8026_8128, 5) => (0x24e7_c507_29c9_0a8d, channels::update_13),
        (0x8026_817c, 5) => (0xdb92_1251_950a_5f7a, channels::update_14),
        (0x8026_8190, 2) => (
            0xf5ea_5e7b_c6cb_8420,
            shared::test_branch::<30, 0x8026_85b0>,
        ),
        (0x8026_8198, 3) => (
            0x290a_2077_d8a3_b10a,
            shared::setup_call_5::<3, 31, 4, 30, 0x8026_db00>,
        ),
        (0x8026_81a8, 4) => (0xe6e3_9318_a6ad_6716, channels::update_15),
        (0x8026_82ac, 14) => (0xcbf2_af2b_82d6_7beb, channels::update_16),
        (0x8026_82e8, 4) => (0x6e45_3c70_f5b3_fadc, channels::update_17),
        (0x8026_82fc, 17) => (0xc990_931d_71a5_8b1d, channels::update_18),
        (0x8026_8328, 6) => (0xdd94_1cd7_6e25_e247, channels::update_19),
        (0x8026_8340, 12) => (0xa734_4fb7_c7d5_1286, channels::update_20),
        (0x8026_8370, 9) => (0x4ff2_2ee1_d5f6_2f92, channels::update_21),
        (0x8026_8398, 32) => (0x911b_bafb_1691_1819, channels::update_22),
        (0x8026_8418, 8) => (0xc5f0_5cbd_be53_b0f9, channels::update_23),
        (0x8026_8438, 3) => (
            0x6576_4603_a899_d660,
            shared::inspect_branch_2::<30, 56, 0x8026_8460>,
        ),
        (0x8026_8460, 3) => (0xdfb7_c5b9_ebd2_9bea, channels::update_24),
        (0x8026_846c, 3) => (0x4155_1ed5_6689_4fb0, shared::setup_call_6::<0x8026_9740>),
        (0x8026_8478, 2) => (
            0x4756_1457_4a39_8d4f,
            shared::setup_call_4::<30, 28, 3, 0x8026_dc40>,
        ),
        (0x8026_8480, 4) => (0xd7e6_8bfb_bea9_be8c, channels::update_25),
        (0x8026_8494, 4) => (0x2100_dd68_c3a6_84e0, channels::update_9::<22, 0x8026_84b4>),
        (0x8026_84b4, 3) => (
            0x0271_4663_1320_f015,
            shared::inspect_branch_7::<30, 208, 3, 0x8026_85b0>,
        ),
        (0x8026_84c0, 2) => (
            0xb407_68c6_a3fb_f473,
            shared::inspect_call::<30, 180, 4, 0x8028_1570>,
        ),
        (0x8026_84c8, 3) => (
            0xd6d1_8d74_de58_701d,
            channels::update_26::<184, 0x8028_1590>,
        ),
        (0x8026_84d4, 3) => (
            0xccce_3b34_cccb_049c,
            channels::update_27::<30, 0x8028_14a0>,
        ),
        (0x8026_84e0, 4) => (0x326e_f1e2_4676_cc28, channels::update_28),
        (0x8026_84f0, 3) => (
            0x661e_dda3_0d01_57ef,
            channels::update_27::<28, 0x8028_1550>,
        ),
        (0x8026_84fc, 3) => (
            0x7cc0_c64f_0d8f_255b,
            channels::update_27::<27, 0x8028_15b0>,
        ),
        (0x8026_8508, 3) => (
            0x4f0c_70a2_06c8_7f8f,
            channels::update_27::<31, 0x8028_15d0>,
        ),
        (0x8026_8514, 3) => (
            0x1a67_3b07_95e7_8b0b,
            channels::update_27::<26, 0x8028_15f0>,
        ),
        (0x8026_8520, 4) => (0x2b9c_c365_ee43_2a9e, channels::update_29),
        (0x8026_8528, 2) => (0x380b_4aee_934b_348b, channels::update_30),
        (0x8026_8530, 3) => (
            0xc03d_f6ff_d511_47fe,
            shared::inspect_call_3::<208, 31, 0x8028_1680>,
        ),
        (0x8026_853c, 3) => (
            0xef96_2ebb_74bc_6574,
            channels::update_26::<88, 0x8028_16c0>,
        ),
        (0x8026_8548, 3) => (
            0x1b36_579d_4045_85f2,
            channels::update_27::<25, 0x8028_16e0>,
        ),
        (0x8026_8554, 3) => (
            0x6833_3f0b_1717_389e,
            channels::update_27::<24, 0x8028_1710>,
        ),
        (0x8026_8560, 6) => (
            0x25f2_56e8_b043_87f4,
            channels::update_31::<24, 0x8028_1750>,
        ),
        (0x8026_8568, 4) => (0x9a64_f1f3_d081_fc2b, channels::update_32::<0x8028_1750>),
        (0x8026_8578, 4) => (
            0x7a5a_deb9_3a50_1694,
            shared::test_branch_5::<29, 31, 4, 0x8026_8568>,
        ),
        (0x8026_8588, 6) => (0x0fd9_341a_6616_b7ac, channels::update_31::<8, 0x8028_1790>),
        (0x8026_8590, 4) => (0x9a64_c9f3_d081_b833, channels::update_32::<0x8028_1790>),
        (0x8026_8598, 2) => (0xb57c_dab1_d7cc_f931, channels::update_33),
        (0x8026_85a0, 4) => (
            0x1225_7801_d7ad_214d,
            shared::test_branch_6::<29, 31, 0x8026_8590>,
        ),
        (0x8026_85b0, 27) => (0x4183_f3c7_eeb2_4a56, channels::update_34),
        // note_off
        (0x8026_8710, 8) => (
            0x6a49_dcf3_b364_2275,
            shared::store_branch_2::<58, 0x8026_8770>,
        ),
        (0x8026_8730, 3) => (
            0x155b_4aec_3193_a2af,
            shared::inspect_branch_8::<3, 0x8026_8768>,
        ),
        (0x8026_873c, 3) => (
            0xc596_1ae4_fc45_12ab,
            shared::inspect_branch_7::<3, 208, 4, 0x8026_8760>,
        ),
        (0x8026_8748, 3) => (
            0xcb4e_915b_6b55_9001,
            shared::inspect_branch_9::<3, 57, 0x8026_8760>,
        ),
        (0x8026_8754, 3) => (
            0x223b_f863_62d8_7b8c,
            shared::setup_call_7::<4, 0x8028_1820>,
        ),
        (0x8026_8760, 9) => (0xfb24_5555_05f3_0ea9, channels::note_off),
        // update_sweep
        (0x8026_88c0, 6) => (0xee44_54cc_0bd7_f601, channels::update_sweep),
        (0x8026_88d8, 2) => (0xcf34_884e_ef7a_4a02, channels::update_sweep_2),
        // set_biquad_filter
        (0x8026_8900, 3) => (0xf6ab_ba37_226c_24be, channels::set_biquad_filter),
        // voice_callback_func
        (0x8026_8910, 8) => (0xd771_fadb_92d8_ee54, channels::voice_callback_func),
        (0x8026_894c, 2) => (
            0x16db_f73e_0bf3_d327,
            shared::setup_call_8::<31, 0x8028_10a0>,
        ),
        (0x8026_8970, 3) => (
            0xb9b7_cffe_28cd_a665,
            shared::inspect_branch_7::<30, 192, 12, 0x8026_8990>,
        ),
        (0x8026_8990, 3) => (
            0xc6f7_6e5d_d66c_a5b9,
            shared::inspect_branch_7::<30, 200, 3, 0x8026_89b0>,
        ),
        (0x8026_89b0, 8) => (0xaaac_59a7_4159_711a, channels::voice_callback_func_2),
        (0x8026_8a10, 5) => (0xdb6c_5e51_94ea_1161, channels::update_14),
        (0x8026_8a24, 2) => (
            0xf5dc_d27b_c6c0_0be0,
            shared::test_branch::<30, 0x8026_8a38>,
        ),
        (0x8026_8a2c, 3) => (
            0x2921_9077_d8b7_4e3b,
            shared::setup_call_5::<3, 31, 4, 30, 0x8026_db00>,
        ),
        (0x8026_8a38, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // free_channel
        (0x8026_8c40, 2) => (0x5788_2894_f56f_b5ef, shared::test_branch_7::<3>),
        (0x8026_8c48, 4) => (0x1863_f699_3ab9_05af, channels::free_channel),
        // get_instance
        (0x8026_8c60, 6) => (0x1882_1ce4_824c_ce7e, channels::get_instance_7),
        (0x8026_8c78, 4) => (0x3326_b3c0_8a16_9168, channels::get_instance_8),
        (0x8026_8c88, 12) => (0x020e_2053_660b_da4e, channels::get_instance_9),
        (0x8026_8cb8, 6) => (0x6a4c_39e2_3e59_2d85, channels::get_instance_10),
        (0x8026_8cc0, 4) => (0xfb8f_1d40_c4f9_87e7, channels::get_instance_11),
        (0x8026_8cd0, 7) => (0x89be_991e_ef30_2753, shared::inspect_return_2),
        // register_dispose_callback
        (0x8026_8d50, 8) => (0xc049_e1e1_ab75_a054, channels::register_dispose_callback),
        (0x8026_8d70, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        // ct
        (0x8026_8ff0, 6) => (0xd96a_638d_7afa_4119, shared::store_call_2::<0x8027_5640>),
        (0x8026_9008, 5) => (0xee77_d090_c25c_ec5f, channels::construct),
        (0x8026_901c, 8) => (0xffc8_29ea_6c93_ff47, shared::store_return_2::<0x188>),
        // open
        (0x8026_90d0, 10) => (
            0xeed1_3fbc_8582_5c40,
            shared::store_call_3::<0x180, 0x184, 0x17c, 0x178, 0x174, 3, 3, 4, 30, 4, 0x801c_a680>,
        ),
        (0x8026_90f8, 2) => (0x9f50_3ea9_19e2_6d8c, shared::test_branch_8::<0x8026_9108>),
        (0x8026_9108, 2) => (
            0xf7ea_5668_63d9_acc9,
            shared::setup_call_4::<29, 0x14c, 4, 0x801c_a990>,
        ),
        (0x8026_9110, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8026_9120>),
        (0x8026_9120, 10) => (0x4cf8_d3e0_2cb2_96b8, channels::open),
        (0x8026_9148, 2) => (0x7f16_d379_cdde_8b73, shared::test_branch_9::<0x8026_9158>),
        (0x8026_9158, 3) => (
            0xc348_8a53_4622_cc88,
            shared::setup_call_9::<29, 0x108, 4, 31, 0x8027_5d70>,
        ),
        (0x8026_9164, 3) => (
            0x45f5_da49_cccc_3ed8,
            shared::setup_call::<29, 0x108, 3, 29, 4, 0x8027_56d0>,
        ),
        (0x8026_9170, 3) => (
            0x005c_d521_051d_84a4,
            shared::test_branch_10::<0, 0x8026_9184>,
        ),
        (0x8026_9184, 2) => (0x4c45_360b_cd55_cc8b, resume::<30, 0x802d_c69c>),
        (0x8026_918c, 5) => (0x40fa_f0c5_c902_10d4, channels::open_2),
        (0x8026_91a0, 4) => (0x08bd_96c3_70c2_5e71, channels::open_3),
        (0x8026_91b0, 2) => (0x18f3_2266_db38_27b3, channels::open_4),
        (0x8026_91b8, 2) => (0x1e73_b524_6cae_0360, channels::open_5),
        (0x8026_91c8, 4) => (0xf073_5793_56b6_9e6f, channels::open_6),
        (0x8026_91d8, 5) => (0x61ce_b02f_1af0_c719, channels::open_7),
        (0x8026_91f0, 3) => (0x479c_6a7d_f88b_5537, channels::open_8),
        (0x8026_91fc, 8) => (
            0x2f27_7142_f7e7_8884,
            shared::inspect_return_3::<0x184, 0x17c, 0x178, 0x174, 0x180>,
        ),
        // window_stream_init_from_open_file_80269270
        (0x8026_9270, 13) => (
            0xc367_8a07_68cc_e410,
            channels::window_stream_init_from_open_file,
        ),
        (0x8026_92ac, 2) => (
            0xa8e1_7fca_4ba0_af82,
            channels::window_stream_init_from_open_file_2,
        ),
        (0x8026_92bc, 2) => (0x220e_b142_d767_7c72, shared::test_branch::<4, 0x8026_92f8>),
        (0x8026_92c4, 4) => (
            0x9bcc_553a_3d0f_494a,
            channels::window_stream_init_from_open_file_3,
        ),
        (0x8026_92d4, 9) => (
            0x7126_ce6b_6f27_2d73,
            channels::window_stream_init_from_open_file_4,
        ),
        (0x8026_92f8, 8) => (0x1082_8707_7a05_3b9f, shared::inspect_return_4::<29>),
        // window_stream_read_clamped_80269510
        (0x8026_9510, 7) => (0xe46f_b8f7_aa52_8397, channels::window_stream_read_clamped),
        // window_stream_seek_clamped_80269540
        (0x8026_9540, 2) => (0xf08c_b1ef_64de_f699, shared::test_branch::<5, 0x8026_955c>),
        (0x8026_955c, 3) => (0xc63f_2ab5_f49a_2be2, channels::window_stream_seek_clamped),
        (0x8026_958c, 3) => (
            0xa305_5846_d678_1d18,
            shared::inspect_branch_10::<3, 112, 4, 5, 0x8026_95a0>,
        ),
        (0x8026_95a0, 4) => (
            0xc9eb_d68e_3acb_7d2a,
            channels::window_stream_seek_clamped_2,
        ),
        (0x8026_95b4, 2) => (
            0xed2b_4810_0969_5b8c,
            shared::setup_next_2::<5, 0x8022_a440>,
        ),
        // get_unk_74_802695c0
        (0x8026_95c0, 2) => (0x59c8_536e_1061_97b6, channels::get_unk_74),
        // get_value
        (0x8026_9710, 3) => (
            0x67f4_fe0e_dee1_f58a,
            shared::inspect_branch::<3, 0, 0x8026_972c>,
        ),
        (0x8026_971c, 4) => (0x56a7_9457_77c4_12e6, channels::get_value),
        (0x8026_972c, 4) => (0x2572_c486_8889_56ff, channels::get_value_2),
        // update
        (0x8026_9740, 4) => (0x822d_d852_8359_8557, channels::update_35),
        (0x8026_9750, 2) => (
            0x400b_47ff_bf34_5af5,
            shared::test_branch_11::<0, 0x8026_97bc>,
        ),
        (0x8026_9758, 2) => (
            0xce16_c4ef_9cb7_2224,
            shared::test_branch_12::<0, 0x8026_97f4>,
        ),
        (0x8026_9760, 2) => (
            0x9608_edbe_9d5a_71e3,
            shared::test_branch_13::<0, 0x8026_9864>,
        ),
        (0x8026_976c, 4) => (0xdb84_c6b8_736d_e197, channels::update_36),
        (0x8026_977c, 7) => (0xbbe6_33d6_0e41_2ee4, channels::update_37),
        (0x8026_9780, 6) => (0x4221_ddc2_3f0d_01b4, channels::update_38),
        (0x8026_97f4, 24) => (0xa972_973e_d0be_3757, channels::update_39),
        (0x8026_9864, 14) => (0x98cb_aa22_b280_12f8, channels::update_40),
        (0x8026_9870, 11) => (0xb67a_0a55_966e_67c4, channels::update_41),
        (0x8026_9894, 2) => (0x1583_755f_dabd_206c, shared::setup_return::<1, 32>),
        // ct
        (0x8026_9ee0, 7) => (0x96c7_3c9e_3873_6f62, channels::construct_2),
        _ => return None,
    })
}
