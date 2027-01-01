//! Checked E1 NW4R sound manager, AX voice and mix ramp blocks
//! (`0x8026_0f18..0x8026_3768`).

use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, fingerprint, pop, result, word, Cpu, Mem, Native};
use std::cmp::Ordering;

mod ax_mgr;
mod mix;
#[cfg(test)]
mod tests;
mod voice;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // AxManager fade, callback list and aux mixer processing (50 blocks)
        (0x8026_0f18, 2) => (0x9d9d_eb3d_8697_46c1, mr_call::<31, 0x801b_1180>),
        (0x8026_0f20, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8026_0fa0, 5) => (0x8701_2207_4f7f_94f7, enter::<48, 0x802d_cd6c>),
        (0x8026_0fb4, 5) => (0xc8b2_cf7e_74ca_2f62, ax_mgr::mode_check),
        (0x8026_108c, 2) => (0xdbb4_f6aa_79f4_5c70, leave::<48, 0x802d_cdb8>),
        (0x8026_1094, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8026_10b0, 2) => (0x95b2_4313_8e7b_e6da, ax_mgr::load_r3_ret),
        (0x8026_10c0, 6) => (0x68e5_e4a2_3a6a_d834, ax_mgr::fade_enter),
        (0x8026_10dc, 4) => (0x83ac_7bd7_1f7d_a848, ax_mgr::fade_frame_cmp),
        (0x8026_10ec, 2) => (0x0034_0938_e068_4168, ax_mgr::fade_load_target),
        (0x8026_113c, 13) => (0x3089_ceda_3866_a3ca, ax_mgr::fade_commit),
        (0x8026_1174, 2) => (0xe418_7aeb_ea17_0877, ax_mgr::fade_notify),
        (0x8026_117c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8026_1190, 5) => (0x8715_3607_4f90_5ffd, enter::<48, 0x802d_cd6c>),
        (0x8026_11a4, 3) => (0x92ec_024a_aa0c_e7c6, ax_mgr::sda_flag_check::<0x30>),
        (0x8026_11dc, 8) => (0xc938_c9ab_3883_f018, ax_mgr::callback_list_init),
        (0x8026_11fc, 5) => (0xe1f1_da4b_8957_94b8, ax_mgr::callback_invoke),
        (0x8026_1210, 3) => (0x92ec_124a_aa0d_02f6, ax_mgr::sda_flag_check::<0x20>),
        (0x8026_1238, 2) => (0x72d5_1ae7_515e_85c5, cmpl_ne::<31, 30, 0x8026_11fc>),
        (0x8026_1240, 3) => (0x92ec_1e4a_aa0d_175a, ax_mgr::sda_flag_check::<0x2c>),
        (0x8026_1274, 5) => (0x1d08_9f73_f6d0_be92, ax_mgr::next_callback_check),
        (0x8026_12d0, 2) => (0xdbb8_22aa_79f6_dd0b, leave::<48, 0x802d_cdb8>),
        (0x8026_12d8, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8026_1740, 5) => (0xb9ba_8f13_6f73_fa4c, enter::<64, 0x802d_cd64>),
        (0x8026_1754, 3) => (0x188c_b867_e766_e1bd, ax_mgr::aux_enter),
        (0x8026_1760, 4) => (0x82bb_aabe_d075_e608, ax_mgr::aux_save_tick),
        (0x8026_179c, 4) => (0x0001_97b3_3ab2_6d68, ax_mgr::aux_mode_check),
        (0x8026_17d4, 10) => (0x333a_eba1_7804_600f, ax_mgr::aux_copy_ptrs),
        (0x8026_1828, 6) => (0x49c8_4c51_2ebf_08bb, ax_mgr::aux_zero_count_check),
        (0x8026_1840, 3) => (0x92ec_1e4a_aa0d_175a, ax_mgr::sda_flag_check::<0x2c>),
        (0x8026_1874, 6) => (0xad7a_fd3e_537a_a535, ax_mgr::aux_zero_begin),
        (0x8026_188c, 4) => (0xd407_eed6_5b56_eb64, ax_mgr::aux_zero_clear),
        (0x8026_189c, 4) => (0xba05_4fc0_a963_e5b8, ax_mgr::aux_zero_step::<true>),
        (0x8026_18a4, 2) => (0xe3fd_70fb_faae_6fec, ax_mgr::aux_zero_step::<false>),
        (0x8026_18ac, 3) => (0x92ec_024a_aa0c_e7c6, ax_mgr::sda_flag_check::<0x30>),
        (0x8026_18e8, 7) => (0xf2ec_1203_11f7_a27c, ax_mgr::aux_store_elapsed::<false>),
        (0x8026_1904, 3) => (0x92ec_1e4a_aa0d_175a, ax_mgr::sda_flag_check::<0x2c>),
        (0x8026_1938, 7) => (0x785e_5f62_0d5d_5811, ax_mgr::aux_bus_check),
        (0x8026_19d8, 3) => (0x92ec_1e4a_aa0d_175a, ax_mgr::sda_flag_check::<0x2c>),
        (0x8026_1a0c, 7) => (0x649c_2e4c_8b1f_3af5, ax_mgr::aux_list_init),
        (0x8026_1a28, 3) => (0x92ec_124a_aa0d_02f6, ax_mgr::sda_flag_check::<0x20>),
        (0x8026_1a50, 11) => (0xe4a9_5142_b917_559c, ax_mgr::aux_invoke::<true>),
        (0x8026_1a68, 5) => (0x1731_c625_4054_75a2, ax_mgr::aux_invoke::<false>),
        (0x8026_1a7c, 4) => (0xe67b_f07f_d62a_526d, ax_mgr::aux_advance),
        (0x8026_1a80, 3) => (0x92ec_124a_aa0d_02f6, ax_mgr::sda_flag_check::<0x20>),
        (0x8026_1aa8, 2) => (0xcfb7_a004_6ae3_2dfc, cmpl_ne::<28, 27, 0x8026_1a28>),
        (0x8026_1ab0, 3) => (0x92ec_024a_aa0c_e7c6, ax_mgr::sda_flag_check::<0x30>),
        (0x8026_1aec, 8) => (0xf1fc_a7ce_dce5_c204, ax_mgr::aux_store_elapsed::<true>),
        (0x8026_1b04, 2) => (0x6a93_fd16_3191_e867, leave::<64, 0x802d_cdb0>),
        (0x8026_1b0c, 4) => (0x5d54_2790_333b_3dda, finish::<64>),

        // AxVoice init, position/sample calc, param and mix updates (46 blocks)
        (0x8026_1d20, 16) => (0x6f58_c3e3_1b58_ef06, voice::init_sda_tables),
        (0x8026_1d60, 17) => (0x1f1e_524a_18fc_0bee, voice::ctor_fields),
        (0x8026_1db0, 7) => (0x245b_d81c_a0ab_5fc6, voice::dtor_enter),
        (0x8026_1dcc, 2) => (0xfe92_1c46_36e6_e392, voice::dtor_delete_check),
        (0x8026_1dd8, 6) => (0xf5bc_5a1d_146c_bc8b, voice::pop_ret_reg::<16, 31, 31>),
        (0x8026_1e70, 8) => (0xf3b8_c7ab_8d25_bb08, voice::pos_enter),
        (0x8026_1e90, 4) => (0x683d_1d98_971f_b8a2, voice::pos_check_data),
        (0x8026_1eac, 3) => (
            0x188a_8f38_fb4f_8e9d,
            load_cmp_zero::<29, 4, 0, true, 0x8026_1ecc>,
        ),
        (0x8026_1eb8, 5) => (
            0x6315_8062_0851_600c,
            voice::combine_addr::<30, 0x8026_1ed0>,
        ),
        (0x8026_1ed8, 3) => (0x1888_0486_26c0_4abc, voice::pos_load_format),
        (0x8026_1ee4, 4) => (
            0x389f_1d7c_dc94_1802,
            voice::addis_cmp3::<3, 4, 0x8026_1f08>,
        ),
        (0x8026_1f08, 3) => (0x6137_4962_7f95_4ee7, voice::pos_adpcm_start),
        (0x8026_1f20, 3) => (0xb4ab_bb8d_f9a8_d28c, voice::pos_format_cmp3),
        (0x8026_1f40, 2) => (0x5355_207e_a451_6fb7, voice::pos_add_512),
        (0x8026_1f68, 2) => (0x6908_ba35_fc16_2f8b, voice::pos_cmp_lo),
        (0x8026_1f70, 2) => (0x7f80_676e_0337_f52b, voice::pos_cmp_hi),
        (0x8026_1f78, 2) => (0xa749_d43d_8c5a_f62a, mr_call::<31, 0x801b_1180>),
        (0x8026_1f80, 2) => (0xfb73_191c_d9b9_3562, voice::pos_ret_one),
        (0x8026_1f88, 2) => (0xa74c_843d_8c5c_a411, mr_call::<31, 0x801b_1180>),
        (0x8026_1f90, 8) => (0x697d_3ee0_8bdb_aa06, voice::pos_ret_zero),
        (0x8026_1f94, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8026_2540, 7) => (0x34b4_cc2d_1ffa_94f4, voice::sample_enter),
        (0x8026_255c, 4) => (0x7793_1ef1_d2a5_2003, voice::sample_check_vpb),
        (0x8026_2578, 3) => (
            0x95c3_88dd_4054_2d7d,
            load_cmp_zero::<30, 0, 0x10, false, 0x8026_2590>,
        ),
        (0x8026_2590, 2) => (0x6876_ba28_e8b1_7afd, mr_call::<30, 0x8026_1e70>),
        (0x8026_2598, 2) => (0xd772_58b6_4e45_ceb3, result::<true, 0x8026_263c>),
        (0x8026_263c, 3) => (
            0x2532_dea0_1ece_394c,
            load_cmp_zero::<30, 4, 0, true, 0x8026_265c>,
        ),
        (0x8026_2648, 5) => (0x349a_bb44_52f5_429b, voice::combine_addr::<3, 0x8026_2660>),
        (0x8026_2660, 4) => (0x3c97_2b84_5be8_0e16, voice::sample_load_data),
        (0x8026_2670, 4) => (
            0x4aed_8004_3a43_5a5c,
            voice::addis_cmp3::<4, 30, 0x8026_2694>,
        ),
        (0x8026_2694, 8) => (0xa572_ac40_e255_49ac, voice::sample_adpcm_calc),
        (0x8026_26c4, 2) => (0xa764_b83d_8c71_8e4e, mr_call::<31, 0x801b_1180>),
        (0x8026_26cc, 7) => (0xe285_f3dc_8f0b_5e33, voice::pop_ret_reg::<16, 30, 30>),
        (0x8026_27c0, 3) => (0x9367_c7e8_eeba_ee6a, voice::check_vpb_ret),
        (0x8026_2840, 8) => (0x4f97_d551_e688_fe55, voice::set_param_enter),
        (0x8026_2860, 3) => (
            0x914e_8aad_70a2_bd85,
            load_cmp_zero::<30, 4, 0, false, 0x8026_2874>,
        ),
        (0x8026_2874, 5) => (0x78f2_e863_7e15_800c, voice::set_param_commit),
        (0x8026_2888, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8026_28a0, 7) => (0x907c_24e5_a464_4840, voice::update_mix_enter),
        (0x8026_28bc, 4) => (0xec3e_b75d_8fc2_6d17, voice::update_mix_check),
        (0x8026_28d8, 3) => (
            0x0ef3_6b88_ba3f_c0fa,
            load_cmp_zero::<31, 4, 0, false, 0x8026_28ec>,
        ),
        (0x8026_28ec, 16) => (0x4283_51a0_580f_e566, voice::update_mix_sync),
        (0x8026_292c, 32) => (0xdf03_b32b_2a60_d46c, voice::update_mix_pack_lo),
        (0x8026_29ac, 9) => (0xaf3b_1b98_f80d_1dc0, voice::update_mix_pack_hi),
        (0x8026_29d0, 2) => (0x1c88_b528_be42_2d03, mr_call::<30, 0x801b_1180>),
        (0x8026_29d8, 6) => (0x25c4_abdc_d92e_205e, pop::<64, 30>),

        // AxVoice mix volume comparison, delta ramp and writeback (68 blocks)
        (0x8026_2fe0, 4) => (0xb229_1083_0704_a676, mix::cmp_mix_half::<0x00>),
        (0x8026_2ff0, 2) => (0xe6ab_012b_1225_7434, mix::ret_one),
        (0x8026_2ff8, 4) => (0xe6be_efdb_f536_47aa, mix::cmp_mix_half::<0x02>),
        (0x8026_3010, 4) => (0xe102_5106_2cd6_86fe, mix::cmp_mix_half::<0x04>),
        (0x8026_3028, 4) => (0xdf1b_403d_7a73_2caa, mix::cmp_mix_half::<0x06>),
        (0x8026_3040, 4) => (0x2012_97cd_63e2_2a66, mix::cmp_mix_half::<0x08>),
        (0x8026_3058, 4) => (0xe4e2_eb68_b060_536a, mix::cmp_mix_half::<0x0a>),
        (0x8026_3070, 4) => (0x0fcb_87c0_b824_357e, mix::cmp_mix_half::<0x0c>),
        (0x8026_3088, 4) => (0x99bb_9b6f_6764_876a, mix::cmp_mix_half::<0x0e>),
        (0x8026_30a0, 4) => (0x63bb_c063_6794_17d6, mix::cmp_mix_half::<0x10>),
        (0x8026_30b8, 4) => (0x66a2_222d_0bab_57ea, mix::cmp_mix_half::<0x12>),
        (0x8026_30d0, 4) => (0x40d6_fc35_ae5d_31be, mix::cmp_mix_half::<0x14>),
        (0x8026_30e8, 7) => (0x8df2_9684_b689_d938, mix::cmp_mix_last),
        (0x8026_31f0, 5) => (0x1d94_4388_cfd4_b7c1, enter::<128, 0x802d_cd48>),
        (0x8026_3204, 3) => (0x4a7e_771d_f117_23ef, mix::set_mix_enter),
        (0x8026_3210, 4) => (0x5799_ddb7_d5b8_b7db, mix::set_mix_vpb),
        (0x8026_322c, 3) => (0xc07a_8eb2_5e0b_da50, mix::set_mix_pause_flag),
        (0x8026_3238, 2) => (0xa8bd_22af_378e_38d2, mix::set_mix_cr1_branch),
        (0x8026_3240, 3) => (0xd2c4_3265_c688_0fd8, mix::set_mix_state_check),
        (0x8026_324c, 3) => (0x5910_9cfb_9053_3f45, mix::set_mix_playing),
        (0x8026_32c0, 3) => (0x70c8_2be6_a4e1_61f0, mix::set_mix_call_cmp),
        (0x8026_32cc, 28) => (0xb024_f917_ed63_9dcb, mix::set_mix_copy_cur),
        (0x8026_333c, 2) => (0x293f_eb93_0319_7416, mix::zero_delta::<31>),
        (0x8026_3344, 11) => (0xf852_0a5e_b2fb_a44d, mix::ramp_delta::<4, 5, 31, 0x02>),
        (0x8026_3360, 4) => (0xf179_7aa9_beba_d9a4, mix::cmp_channel::<0x02>),
        (0x8026_3370, 2) => (0xd0e5_a108_5872_84b6, mix::zero_delta::<30>),
        (0x8026_3378, 11) => (0x0c1e_227a_f89d_7135, mix::ramp_delta::<0, 4, 30, 0x04>),
        (0x8026_3394, 4) => (0xaffb_ed88_19e3_d5d8, mix::cmp_channel::<0x04>),
        (0x8026_33a4, 2) => (0x7b34_d252_92ec_7356, mix::zero_delta::<29>),
        (0x8026_33c8, 4) => (0x2d46_7b16_426d_1d64, mix::cmp_channel::<0x06>),
        (0x8026_33d8, 2) => (0x282e_7f71_b288_f2f6, mix::zero_delta::<28>),
        (0x8026_33fc, 4) => (0x8446_cfd1_40f0_58f0, mix::cmp_channel::<0x08>),
        (0x8026_340c, 2) => (0xd27d_b0bb_ed02_e196, mix::zero_delta::<27>),
        (0x8026_3430, 4) => (0xa5fa_009a_5493_2894, mix::cmp_channel::<0x0a>),
        (0x8026_3440, 2) => (0x7a23_6631_425b_f236, mix::zero_delta::<26>),
        (0x8026_3464, 4) => (0xbfb0_707b_11e1_dc88, mix::cmp_channel::<0x0c>),
        (0x8026_3474, 2) => (0x2472_977b_7cd5_e0d6, mix::zero_delta::<25>),
        (0x8026_3498, 4) => (0xc98c_aa71_7dc6_e954, mix::cmp_channel::<0x0e>),
        (0x8026_34a8, 2) => (0xd16c_449a_9c72_6076, mix::zero_delta::<24>),
        (0x8026_34cc, 4) => (0x1042_6004_a029_c790, mix::cmp_channel::<0x10>),
        (0x8026_34dc, 2) => (0xf178_b7c4_f7f2_9877, mix::zero_delta::<23>),
        (0x8026_3500, 4) => (0x4bf8_2639_54ad_6c24, mix::cmp_channel::<0x12>),
        (0x8026_3510, 2) => (0x9bc7_e90f_326c_8717, mix::zero_delta::<22>),
        (0x8026_3534, 4) => (0x4de9_8eb3_609e_b8d8, mix::cmp_channel::<0x14>),
        (0x8026_3544, 2) => (0x9a2f_d95b_9ddc_2a37, mix::zero_delta::<21>),
        (0x8026_3568, 4) => (0x08fb_29af_c1e1_c524, mix::cmp_channel::<0x16>),
        (0x8026_3578, 2) => (0x447f_0aa5_d856_18d7, mix::zero_delta::<20>),
        (0x8026_359c, 16) => (0xf552_ae2a_0686_7123, mix::set_mix_store_deltas),
        (0x8026_35dc, 3) => (0xee62_9a4e_5187_9368, mix::check_target_zero::<0x00>),
        (0x8026_35e8, 2) => (0x99fc_0729_e19f_05be, mix::cmp_delta_ne::<31>),
        (0x8026_35f0, 2) => (0xe0dc_81c3_db11_ba14, mix::store_mix_half::<0x1e>),
        (0x8026_3608, 3) => (0x68d7_d757_817f_8672, mix::check_target_zero::<0x02>),
        (0x8026_3614, 2) => (0x61f8_6e89_1894_74e9, mix::cmp_delta_ne::<30>),
        (0x8026_361c, 2) => (0x2f4d_71c4_ee07_d466, mix::store_mix_half::<0x20>),
        (0x8026_3634, 3) => (0xdec0_e5ac_1d8b_f59c, mix::check_target_zero::<0x04>),
        (0x8026_3648, 2) => (0x159a_8bf5_56c4_ff10, mix::store_mix_half::<0x22>),
        (0x8026_3660, 3) => (0x2358_4198_d799_4f86, mix::check_target_zero::<0x06>),
        (0x8026_3674, 2) => (0xfc91_ed1a_f8ca_3872, mix::store_mix_half::<0x24>),
        (0x8026_368c, 3) => (0xbd59_df5d_cea2_fa20, mix::check_target_zero::<0x08>),
        (0x8026_36a0, 2) => (0xe5de_229a_e34d_1b2c, mix::store_mix_half::<0x26>),
        (0x8026_36b8, 3) => (0xd5d9_dfcb_1856_efea, mix::check_target_zero::<0x0a>),
        (0x8026_36cc, 2) => (0xcc2b_14cb_4c0a_01de, mix::store_mix_half::<0x28>),
        (0x8026_36e4, 3) => (0x33e2_300c_fb6d_ca54, mix::check_target_zero::<0x0c>),
        (0x8026_36f8, 2) => (0xb078_b21c_08ed_e2e8, mix::store_mix_half::<0x2a>),
        (0x8026_3710, 3) => (0x6fb3_2b2d_cc59_fd1e, mix::check_target_zero::<0x0e>),
        (0x8026_3724, 2) => (0x96c5_944c_71aa_ae6a, mix::store_mix_half::<0x2c>),
        (0x8026_373c, 3) => (0xba67_4049_ecf9_e9b8, mix::check_target_zero::<0x10>),
        (0x8026_3750, 2) => (0x8011_c9cc_5c2d_9124, mix::store_mix_half::<0x2e>),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

fn compare_field<const FIELD: u32>(c: &mut Cpu, order: Ordering) {
    let code = match order {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    let shift = 28 - FIELD * 4;
    c.cr = (c.cr & !(0xf << shift)) | ((code | (c.xer >> 31)) << shift);
}

fn mr_call<const SRC: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    call(c, TARGET, c.pc + 8)
}

fn cmpl_ne<const A: usize, const B: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let (a, b) = (c.gpr[A], c.gpr[B]);
    branch(c, a.cmp(&b), a != b, TARGET, 8)
}

fn load_cmp_zero<
    const BASE: usize,
    const DST: usize,
    const OFF: u32,
    const ZERO: bool,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[DST] = v;
    branch(c, (v as i32).cmp(&0), (v == 0) == ZERO, TARGET, 12)
}
