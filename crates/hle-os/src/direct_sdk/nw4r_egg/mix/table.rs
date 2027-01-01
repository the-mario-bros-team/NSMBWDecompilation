//! E1 mix block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // calc_mix_param
        (0x8028_2920, 4) => (0xe151_939c_6d10_faa8, shared::store_branch_10::<6, 20>),
        (0x8028_2934, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_296c>,
        ),
        (0x8028_296c, 5) => (0x4314_9471_db31_2f84, shared::store_branch_9::<24, 8>),
        (0x8028_2984, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_29bc>,
        ),
        (0x8028_29bc, 4) => (0xaec9_4bbd_7285_63ad, shared::store_branch_10::<10, 19>),
        (0x8028_29d0, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2a08>,
        ),
        (0x8028_2a08, 4) => (0xadeb_9bf8_d14f_17b4, shared::store_branch_10::<12, 18>),
        (0x8028_2a1c, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2a54>,
        ),
        (0x8028_2a54, 5) => (0x0cdb_96c8_704d_30ae, shared::store_branch_9::<20, 14>),
        (0x8028_2a6c, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2aa4>,
        ),
        (0x8028_2aa4, 5) => (0x7e52_2d43_2e53_e334, shared::store_branch_9::<16, 16>),
        (0x8028_2abc, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2af4>,
        ),
        (0x8028_2af4, 5) => (0xbe0a_ba6b_14e9_fb6a, shared::store_branch_9::<12, 18>),
        (0x8028_2b0c, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2b44>,
        ),
        (0x8028_2b44, 5) => (0x0daa_d35f_cfb6_7658, shared::store_branch_9::<8, 20>),
        (0x8028_2b5c, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2b94>,
        ),
        (0x8028_2b94, 5) => (0x56c6_8da7_a1ad_466a, shared::store_branch_9::<48, 22>),
        (0x8028_2bac, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2be4>,
        ),
        (0x8028_2be4, 7) => (0x81f2_0ae5_87d6_5024, mix::calc_mix_param),
        (0x8028_2c38, 7) => (0xaaf3_d854_c98c_2e50, mix::calc_mix_param_2::<56, 3, 4, 0>),
        (0x8028_2c8c, 7) => (0xdb2c_8fb6_3ee3_7d7c, mix::calc_mix_param_2::<60, 0, 8, 3>),
        (0x8028_2ce0, 32) => (0xfb4d_e936_cb33_cf52, mix::calc_mix_param_3),
        (0x8028_2d60, 11) => (0xf693_c4cd_11bd_f443, mix::calc_mix_param_4),
        // get_instance
        (0x8028_2ef0, 6) => (
            0x7475_ba6f_4958_a499,
            shared::store_branch::<0x4918, 0x8028_2f54>,
        ),
        (0x8028_2f08, 17) => (0x1447_ece5_3bb8_91d8, mix::get_instance),
        (0x8028_2f4c, 8) => (0x33ac_efd9_659d_05da, mix::get_instance_2),
        (0x8028_2f54, 6) => (0x4656_6a8a_cfbf_dff0, mix::get_instance_3),
        // get_required_mem_size
        (0x8028_2fe0, 2) => (0x8325_db75_e4d0_17ee, mix::get_required_mem_size),
        // setup
        (0x8028_2ff0, 5) => (0x7211_9c07_429d_ea81, enter::<48, 0x802d_cd74>),
        (0x8028_3004, 4) => (0xffaf_7b36_f592_a34c, mix::setup),
        (0x8028_3014, 7) => (0x52d4_d485_00d1_6d27, mix::setup_2),
        (0x8028_3030, 2) => (
            0x5eed_7b85_9658_b3cf,
            shared::setup_next::<3, 20, 31, 0x8028_306c>,
        ),
        (0x8028_3038, 3) => (
            0x29b4_ada0_f88f_4732,
            shared::test_branch_3::<29, 5, 29, 0x8028_3050>,
        ),
        (0x8028_3044, 2) => (0x7b7c_8542_7603_f22b, resume::<29, 0x8028_0660>),
        (0x8028_304c, 6) => (0xa3e9_8dc7_a7a8_cfc7, shared::store_call_4::<27, 16, 252>),
        (0x8028_3064, 4) => (0x277a_d0f2_e50f_1c82, mix::setup_3),
        (0x8028_306c, 2) => (
            0xe7c4_b831_12ed_14c3,
            shared::test_branch_19::<28, 30, 0x8028_3038>,
        ),
        (0x8028_3074, 4) => (0x2d5a_0b6c_548a_669c, mix::setup_4),
        (0x8028_3084, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // free_voice
        (0x8028_3260, 10) => (
            0xc885_79f8_db58_903d,
            shared::store_call::<32, 36, 28, 24, 20, 16, 3, 29, 4>,
        ),
        (0x8028_3288, 2) => (
            0xec9d_b3f2_aaba_8e70,
            shared::setup_call_11::<31, 3, 0x8026_8c60>,
        ),
        (0x8028_3290, 2) => (
            0x7566_5e54_a7b3_1e3d,
            shared::setup_call_11::<4, 29, 0x8026_8d80>,
        ),
        (0x8028_329c, 5) => (0x480b_201b_8295_da50, mix::free_voice::<29, 28>),
        (0x8028_32b0, 6) => (0x37c1_529c_57e6_0c72, shared::store_call_5::<28, 20, 8, 16>),
        (0x8028_32c8, 2) => (0x4ea9_1328_da20_93fc, resume::<30, 0x801b_1180>),
        (0x8028_32d0, 2) => (0xd975_1e3d_a843_42ac, resume::<31, 0x801b_1180>),
        (0x8028_32d8, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        // update_all_voices
        (0x8028_3300, 10) => (0x52dc_2919_1fa0_c4e2, mix::update_all_voices),
        (0x8028_3328, 4) => (
            0xbf9c_17a0_8c4a_0410,
            shared::inspect_call_7::<31, 252, 0x8028_0870>,
        ),
        (0x8028_3338, 2) => (
            0x72d4_fee7_515e_5631,
            shared::test_branch_4::<31, 30, 0x8028_3328>,
        ),
        (0x8028_3340, 3) => (
            0x59e0_1cff_f3ee_20e9,
            shared::inspect_next_4::<29, 8, 30, 31, 0x8028_335c>,
        ),
        (0x8028_334c, 4) => (
            0x9cb3_1fac_e031_a4db,
            shared::inspect_call_7::<30, 252, 0x8028_0910>,
        ),
        (0x8028_335c, 2) => (
            0xaae1_8ed7_ec6b_ca7e,
            shared::test_branch_4::<30, 31, 0x8028_334c>,
        ),
        (0x8028_3368, 3) => (0x59fd_0175_cae8_5b3c, mix::update_all_voices_2),
        (0x8028_3374, 4) => (
            0xbf6f_a7a0_8c24_0ad5,
            shared::inspect_call_7::<31, 252, 0x8028_0ba0>,
        ),
        (0x8028_3384, 2) => (
            0x16bf_c38a_c2ed_b4d9,
            shared::test_branch_4::<31, 29, 0x8028_3374>,
        ),
        (0x8028_338c, 2) => (0x4e9f_5f28_da18_c09b, resume::<30, 0x801b_1180>),
        (0x8028_3394, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // notify_voice_update
        (0x8028_33b0, 8) => (0xc15b_05ab_7112_fc05, shared::store_call_11::<0x801b_1140>),
        (0x8028_33d0, 3) => (0x5af0_e065_148c_c1f7, mix::notify_voice_update),
        (0x8028_33dc, 4) => (
            0x9d88_f7ac_e0e7_1bcc,
            shared::inspect_call_7::<30, 252, 0x8028_1e70>,
        ),
        (0x8028_33ec, 2) => (
            0x7496_9631_e8ec_60ee,
            shared::test_branch_4::<30, 29, 0x8028_33dc>,
        ),
        (0x8028_33f4, 2) => (0xd969_da3d_a838_c79b, resume::<31, 0x801b_1180>),
        (0x8028_33fc, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // change_voice_priority
        (0x8028_3420, 5) => (0x721e_8c07_42a8_59ad, enter::<48, 0x802d_cd74>),
        (0x8028_3434, 3) => (
            0xd48a_83ce_5214_673b,
            shared::setup_call_5::<27, 3, 28, 4, 0x801b_1140>,
        ),
        (0x8028_3440, 2) => (
            0xca37_3bf2_974f_89d5,
            shared::setup_call_11::<31, 3, 0x801b_1140>,
        ),
        (0x8028_3448, 5) => (0x3f20_9ae6_e018_d719, mix::free_voice::<28, 27>),
        (0x8028_345c, 6) => (
            0xd90e_5422_6f5b_5e58,
            shared::store_call_5::<27, 20, 12, 16>,
        ),
        (0x8028_3474, 2) => (0x4e9f_6728_da18_ce33, resume::<30, 0x801b_1180>),
        (0x8028_3480, 4) => (0x7482_9d07_26b7_9d36, mix::change_voice_priority),
        (0x8028_3490, 2) => (
            0xd26e_d94c_22ed_4de0,
            shared::setup_next::<27, 8, 3, 0x8028_34b0>,
        ),
        (0x8028_3498, 5) => (0x48bf_c555_ee4e_7287, mix::change_voice_priority_2),
        (0x8028_34ac, 4) => (
            0xc8e4_4d3b_9ad0_c23a,
            shared::inspect_branch_21::<27, 8, 5, 3, 5, 0x8028_3498>,
        ),
        (0x8028_34b0, 3) => (
            0x320e_c637_dc27_5ec4,
            shared::inspect_branch_23::<27, 3, 0, 0x8028_3498>,
        ),
        (0x8028_34bc, 5) => (
            0x16bd_c961_e8fa_5209,
            shared::store_call_10::<8, 3, 27, 4, 29>,
        ),
        (0x8028_34d0, 2) => (0x4ea3_2f28_da1c_57e2, resume::<30, 0x801b_1180>),
        (0x8028_34d8, 2) => (
            0x28b4_f78c_b8c4_b4d7,
            shared::setup_next::<27, 8, 30, 0x8028_3500>,
        ),
        (0x8028_34e0, 4) => (0x704a_1deb_70dd_9605, mix::change_voice_priority_3),
        (0x8028_3500, 2) => (
            0x3162_c2aa_57d9_f99f,
            shared::test_branch_4::<29, 30, 0x8028_34e0>,
        ),
        (0x8028_3508, 2) => (0xd96d_ea3d_a83c_cba2, resume::<31, 0x801b_1180>),
        (0x8028_3510, 2) => (0xc69a_08aa_6cee_7957, leave::<48, 0x802d_cdc0>),
        (0x8028_3518, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // update_all_voices_sync
        (0x8028_3530, 8) => (0x64c6_2351_f39e_7a98, shared::store_call_8::<0x801b_1140>),
        (0x8028_3550, 3) => (
            0xc5a2_e7d7_9fa8_305d,
            shared::inspect_next_3::<30, 8, 0, 4, 0x8028_3580>,
        ),
        (0x8028_3580, 2) => (
            0x764e_18bd_d5ec_be8c,
            shared::test_branch_4::<4, 0, 0x8028_3560>,
        ),
        (0x8028_358c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // calc_pitch_ratio
        (0x8028_35b0, 7) => (0x30e0_c0fa_d5ea_56b5, mix::calc_pitch_ratio),
        (0x8028_35cc, 4) => (0x2509_655f_2531_b23a, mix::calc_pitch_ratio_2),
        (0x8028_35f0, 4) => (0x648e_7aec_4b10_efc2, mix::calc_pitch_ratio_3),
        (0x8028_3600, 5) => (0x564c_0c2e_80ff_3616, mix::calc_pitch_ratio_4),
        (0x8028_3604, 4) => (0xcace_e120_96d9_17d9, mix::calc_pitch_ratio_5),
        (0x8028_3614, 4) => (0xffa0_d7f8_13c1_a0c2, mix::calc_pitch_ratio_6),
        (0x8028_3638, 4) => (0x5d58_fbad_bbba_3ea3, mix::calc_pitch_ratio_7),
        (0x8028_3640, 2) => (
            0x9ba8_b610_fd7f_5b69,
            shared::setup_branch_3::<6, 1, 0x8028_3640>,
        ),
        (0x8028_3648, 5) => (0xdbca_8f89_1a93_45df, mix::calc_pitch_ratio_8),
        (0x8028_364c, 4) => (0xe69b_cb0c_c650_da2c, mix::calc_pitch_ratio_9),
        (0x8028_365c, 4) => (0x685f_cc50_c874_487f, mix::calc_pitch_ratio_10),
        (0x8028_3698, 4) => (0x4367_fe32_5b5d_fdf3, mix::calc_pitch_ratio_11),
        (0x8028_36a0, 2) => (0x2810_3196_cffc_7809, mix::calc_pitch_ratio_12),
        (0x8028_36a8, 5) => (0x6b84_c0ae_9a29_6441, mix::calc_pitch_ratio_13),
        (0x8028_36ac, 4) => (0xbe88_a58b_ae0e_5ab5, mix::calc_pitch_ratio_14),
        (0x8028_36bc, 3) => (
            0xe082_07b8_667f_c009,
            shared::test_branch_25::<4, 0x8028_36f4>,
        ),
        (0x8028_36f4, 3) => (0xf5a8_a751_eae6_56a3, mix::calc_pitch_ratio_15),
        (0x8028_3700, 8) => (0xa827_4027_393e_d04d, mix::calc_pitch_ratio_16),
        (0x8028_3720, 7) => (0x7c4a_8a92_1405_d5e5, mix::calc_pitch_ratio_17),
        (0x8028_3734, 2) => (0x5788_2894_f56f_b5ef, shared::test_branch_7::<3>),
        (0x8028_373c, 6) => (0x4026_b3a6_9deb_6f55, mix::calc_pitch_ratio_18),
        // calc_volume_ratio
        (0x8028_3760, 4) => (
            0x0b55_551b_ab98_8249,
            mix::calc_volume_ratio::<0x4534, 2, 0x8028_3774>,
        ),
        (0x8028_3774, 3) => (
            0x4014_ec7d_35aa_9ae6,
            shared::setup_branch_2::<0x4530, 1, 2, 0x8028_3784>,
        ),
        (0x8028_3784, 13) => (0x92b4_6d90_15a6_4a8c, mix::calc_volume_ratio_2),
        (0x8028_3788, 12) => (0xf848_01fe_e636_e3c0, mix::calc_volume_ratio_3),
        // calc_pan_ratio
        (0x8028_37c0, 4) => (
            0x0417_1074_7103_ecf5,
            mix::calc_volume_ratio::<0x4540, 2, 0x8028_37d4>,
        ),
        (0x8028_37d4, 3) => (
            0x99f5_e520_7b27_689e,
            shared::setup_branch_2::<0x4528, 1, 2, 0x8028_37e4>,
        ),
        (0x8028_37e4, 21) => (0xcb86_1140_48c0_be1b, mix::calc_pan_ratio),
        (0x8028_3840, 3) => (
            0x8a5d_e764_0005_ff1c,
            shared::inspect_branch_2::<3, 5, 0x8028_3874>,
        ),
        (0x8028_3874, 3) => (
            0x1f70_ac70_069d_8304,
            shared::setup_branch_4::<0x453c, 2, 1, 0x8028_3884>,
        ),
        (0x8028_3884, 3) => (
            0x1cee_6a53_37f0_cd43,
            shared::setup_branch_2::<0x4520, 2, 1, 0x8028_3894>,
        ),
        (0x8028_3894, 3) => (0xab71_ea1c_13e2_2fa8, mix::calc_pan_ratio_2),
        // calc_surround_pan_ratio
        (0x8028_38a0, 4) => (
            0x92ca_8710_fde5_2791,
            mix::calc_volume_ratio::<0x453c, 0, 0x8028_38b4>,
        ),
        (0x8028_38b4, 3) => (
            0x77ea_99c3_958d_9446,
            shared::setup_branch_2::<0x4520, 1, 0, 0x8028_38c4>,
        ),
        (0x8028_38c4, 19) => (0xc1a5_711f_7d94_2e29, mix::calc_surround_pan_ratio),
        (0x8028_3914, 3) => (
            0xce2f_4c42_68d6_7659,
            shared::setup_branch_2::<0x4520, 0, 3, 0x8028_3924>,
        ),
        (0x8028_3924, 4) => (0x1ac0_1122_7379_eda4, mix::calc_surround_pan_ratio_2),
        // calc_lpf_freq
        (0x8028_3940, 4) => (
            0x0417_1074_7103_ecf5,
            mix::calc_volume_ratio::<0x4540, 2, 0x8028_3954>,
        ),
        (0x8028_3954, 3) => (
            0x0667_5fa6_7ee6_ec16,
            shared::setup_branch_2::<0x4520, 1, 2, 0x8028_3964>,
        ),
        (0x8028_3964, 4) => (0x7df7_a1a7_0ac6_3687, mix::calc_lpf_freq),
        (0x8028_397c, 3) => (0x1d07_d7ef_fc85_f00d, shared::setup_branch_5::<0x4518, 2>),
        (0x8028_398c, 2) => (0xe44d_44f4_adf7_5a7f, mix::calc_lpf_freq_2),
        (0x8028_39bc, 2) => (0x60dd_d942_28f9_905c, shared::setup_return::<1, 16>),
        // calc_random
        (0x8028_3a30, 9) => (0xa6b6_d866_0cf5_e77b, mix::calc_random),
        // get_data_ref_address_impl
        (0x8028_3a60, 2) => (
            0x6977_13ad_6e22_37c5,
            shared::test_branch_24::<3, 0x8028_3a70>,
        ),
        (0x8028_3a68, 2) => (0x7993_a225_ccff_2cfd, mix::get_data_ref_address_impl),
        (0x8028_3a70, 3) => (0xcc3c_b24d_88d2_2e42, mix::get_data_ref_address_impl_2),
        (0x8028_3a7c, 2) => (0x13e3_44af_1c5e_06f5, shared::setup_return_3::<4>),
        // set_global_sda_4910_b236_802841c0
        (0x8028_41c0, 3) => (
            0x9ee5_d20a_646f_3a1f,
            shared::store_return_3::<0x4980, 0x4910>,
        ),
        // sinit_ef_effectsystem_cpp
        (0x8028_7000, 19) => (0x32bd_0ec3_4789_348a, mix::sinit_ef_effectsystem_cpp),
        (0x8028_704c, 3) => (
            0x2856_78b1_8a0d_0a0e,
            shared::setup_call_9::<29, 48, 30, 29, 0x801c_04d0>,
        ),
        (0x8028_7058, 29) => (0xe64d_d079_4fd2_4144, mix::sinit_ef_effectsystem_cpp_2),
        (0x8028_70cc, 3) => (0xc96b_4329_f53a_a653, mix::sinit_ef_effectsystem_cpp_3),
        (0x8028_70d8, 3) => (0x164d_1d52_d0df_60ec, mix::sinit_ef_effectsystem_cpp_4),
        (0x8028_70e4, 11) => (0x66ec_a3ad_877a_4301, mix::sinit_ef_effectsystem_cpp_5),
        (0x8028_7110, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // calc_global_mtx
        (0x8028_9070, 10) => (0x9d4f_d1a3_a8b7_6f22, mix::calc_global_mtx),
        (0x8028_9098, 3) => (0xb67c_f1c8_1fe2_6ba2, mix::emitter_parent),
        (0x8028_90a4, 4) => (0x6756_bd8b_5c6a_9f63, mix::emitter_root),
        (0x8028_90e8, 4) => (
            0x6f31_0353_460d_54fc,
            mix::emitter_transform::<144, 0x8023_8200>,
        ),
        (0x8028_90f8, 5) => (0x0978_61ee_9863_40a1, mix::emitter_rotation),
        (0x8028_910c, 4) => (0x7168_a9d1_8429_f9fc, mix::emitter_concat),
        (0x8028_911c, 4) => (
            0x6ab5_1f13_e224_e62c,
            mix::emitter_transform::<156, 0x8029_6530>,
        ),
        (0x8028_912c, 4) => (0xda40_4862_0992_3ee4, mix::emitter_clean),
        (0x8028_9134, 2) => (
            0x1750_9732_2434_7613,
            shared::test_branch::<31, 0x8028_91a4>,
        ),
        (0x8028_913c, 26) => (0x7fd4_f01e_7f68_55dc, mix::calc_global_mtx_2),
        (0x8028_91a8, 6) => (0xd81c_f9e6_d799_619e, pop::<112, 30>),
        _ => return None,
    })
}
