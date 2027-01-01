//! Checked E1 `nw4r::g3d` system, math, TMem, state, camera and scene blocks.

use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, fingerprint, pop, result, word, Cpu, Mem, Native};
use guest_cpu::fp;

mod math;
mod scene;
mod state;
mod sys;
#[cfg(test)]
mod tests;
mod tmem;

const SIGN: u64 = 0x8000_0000_0000_0000;
const QUIET: u64 = 1 << 51;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // System, FIFO/thread registration and callbacks (0x8023_3e10..=0x8023_56d0, 24 blocks)
        (0x8023_3e10, 3) => (0x48a8_3519_fab7_bfbf, call_addr::<0x803d_a148, 0x801b_2f40>),
        (0x8023_3e1c, 3) => (0x48ab_c519_faba_ea46, call_addr::<0x803d_a148, 0x801b_2e60>),
        (0x8023_3e28, 5) => (0x273a_92b7_3846_ec10, sys::list_head),
        (0x8023_3e48, 2) => (0x5baf_06ba_7b6c_1de1, sys::clear_r4_jump),
        (0x8023_3e78, 2) => (
            0xf5e8_b946_31ff_0daf,
            cmp_reg_imm::<4, 0, false, 0x8023_3e8c>,
        ),
        (0x8023_3e80, 3) => (0xf632_b55b_5a04_6121, sys::list_prepend),
        (0x8023_3e98, 3) => (0x48ab_6119_faba_405a, call_addr::<0x803d_a148, 0x801b_2f40>),
        (0x8023_3ea4, 3) => (0x3c95_8a8b_fc4f_6918, sys::list_leave),
        (0x8023_3eb0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8023_4630, 10) => (0x3a2c_0273_d7bc_3028, sys::fifo_init_enter),
        (0x8023_4658, 19) => (0x90d0_3a56_72ed_2b58, sys::fifo_init_thread),
        (0x8023_46a4, 4) => (0x0d75_02ae_e698_bf47, sys::fifo_init_queue),
        (0x8023_46b4, 2) => (0x83ce_243d_7805_a689, mr_call::<31, 0x801b_5860>),
        (0x8023_46bc, 4) => (0x8ad5_b6ef_2995_db31, sys::fifo_init_irq_first),
        (0x8023_46cc, 3) => (0x0ad2_8baa_888c_a974, sys::fifo_init_irq::<3>),
        (0x8023_46d8, 3) => (0xdf90_c4f4_7211_3572, sys::fifo_init_irq::<5>),
        (0x8023_46e4, 3) => (0x079b_93fa_a812_39d0, sys::fifo_init_irq::<15>),
        (0x8023_46f0, 4) => (0x1636_62dc_ed43_0bc9, sys::fifo_init_irq_last),
        (0x8023_4700, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8023_4860, 5) => (0xc5cc_45b4_5f64_7c81, sys::thread_entry),
        (0x8023_4874, 3) => (0x2456_d177_0ce3_4560, sys::thread_mask_fp),
        (0x8023_4880, 6) => (0xe2ec_b006_aadc_5250, sys::thread_recv),
        (0x8023_56b0, 7) => (0x5297_7472_34c6_e718, sys::set_callback_a),
        (0x8023_56d0, 5) => (0xe4a3_1f2a_7e6a_30d7, sys::set_callback_b),

        // Math & matrix helpers (0x8023_7ba0..=0x8023_84b0, 11 blocks)
        (0x8023_7ba0, 9) => (0xe75e_7990_9534_294d, math::fr_sqrt),
        (0x8023_7bd0, 4) => (0x0091_aa61_c3fb_c575, math::trig_enter::<3, 0x8023_7be4>),
        (0x8023_7be4, 2) => (0xdf55_6a6f_e10f_4111, math::fcmpo_gt::<3, 0x8023_7be0>),
        (0x8023_7bec, 18) => (0x6a6a_d726_fca7_328c, math::sin_fidx_body),
        (0x8023_7c34, 3) => (0xdf10_ad00_5fcf_ff40, math::sin_fidx_neg_exit),
        (0x8023_7c38, 2) => (0x60dd_d942_28f9_905c, math::sin_fidx_exit),
        (0x8023_7c40, 4) => (0xb358_4248_3288_19b5, math::trig_enter::<1, 0x8023_7c54>),
        (0x8023_7c54, 2) => (0x6ac8_7559_6844_2d7b, math::fcmpo_gt::<1, 0x8023_7c50>),
        (0x8023_7c5c, 17) => (0x3833_27ce_f966_f639, math::cos_fidx_body),
        (0x8023_8110, 8) => (0x04ca_4afb_0100_3825, math::mtx34_zero),
        (0x8023_84b0, 13) => (0x2ea7_7c5f_ea10_f808, math::mtx44_identity),

        // TMem layout, FastCopy32/FastZero32, LightSetting (0x8024_a1d0..=0x8024_b698, 48 blocks)
        (0x8024_a1d0, 11) => (0xdda0_d739_24a5_375a, tmem::set_layout_enter),
        (0x8024_a1fc, 3) => (0x60c9_561d_c6fa_7ac9, call_addr::<0x8024_a2d0, 0x801c_7710>),
        (0x8024_a208, 2) => (
            0x7306_1985_2928_3238,
            tmem::store_sda_call::<0x49d8, 0x801c_7710>,
        ),
        (0x8024_a210, 3) => (0x13e0_d3ea_91ae_f088, call_addr::<0x8024_a3a0, 0x801c_7730>),
        (0x8024_a21c, 2) => (
            0xf70f_8e86_2d1b_b050,
            tmem::store_sda_call::<0x49d4, 0x801c_7730>,
        ),
        (0x8024_a224, 3) => (0x3bf3_9f7f_14d5_66eb, tmem::set_layout_check_cb),
        (0x8024_a230, 3) => (0x687c_157d_91e0_cbc4, tmem::set_layout_apply),
        (0x8024_a23c, 2) => (0x274f_aec5_ecc5_e2a1, tmem::set_layout_check_mode),
        (0x8024_a250, 2) => (0x77e0_e6f3_94bc_1dd9, tmem::set_layout_restore_tlut),
        (0x8024_a2a8, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x8024_a2d0, 9) => (0xaca8_7f07_3a9a_6cc1, tmem::tex_cb_enter),
        (0x8024_a2f4, 3) => (0x99f1_693f_7cb9_8c0c, tmem::tex_cb_mip),
        (0x8024_a300, 3) => (0x5f41_864c_a7c8_e2ea, tmem::tex_cb_fmt_ci),
        (0x8024_a30c, 2) => (
            0x5df8_9cd4_d360_b0a4,
            cmp_reg_imm::<31, 6, false, 0x8024_a35c>,
        ),
        (0x8024_a35c, 6) => (0xed90_9ed6_f44c_086f, tmem::tex_cb_select_region),
        (0x8024_a378, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8024_a3d0, 5) => (0x0c16_e007_0969_6961, enter::<48, 0x802d_cd64>),
        (0x8024_a3e4, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x8024_a3f8>),
        (0x8024_a3f8, 23) => (0x76f3_7f17_b2ff_a218, tmem::init_regions_enter),
        (0x8024_a438, 7) => (0x0d60_8bbc_bc42_7627, tmem::init_region_single::<29, 0x0>),
        (0x8024_a454, 7) => (0xb409_009a_33d7_7d0d, tmem::init_region_pair::<28, 0x20>),
        (0x8024_a470, 7) => (0xf7a6_0f51_a227_d85f, tmem::init_region_single::<27, 0x60>),
        (0x8024_a48c, 7) => (0x1cbd_49b6_1a10_f0c5, tmem::init_region_pair::<26, 0x80>),
        (0x8024_a4a8, 7) => (0x7416_ef8f_0482_b729, tmem::init_region_pair::<25, 0xc0>),
        (0x8024_a4c4, 7) => (0x3418_5fc0_2b41_e36d, tmem::init_region_pair::<24, 0x100>),
        (0x8024_a4e0, 11) => (0x3555_34fb_82de_fd2a, tmem::init_regions_next),
        (0x8024_a50c, 3) => (0x60d7_261d_c706_6695, call_addr::<0x8024_a2d0, 0x801c_7710>),
        (0x8024_a518, 2) => (0xa570_dcaa_5a92_16fb, leave::<48, 0x802d_cdb0>),
        (0x8024_a520, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8024_a530, 2) => (0xddc6_9722_04c5_af6d, tmem::fast_copy32_enter),
        (0x8024_a538, 3) => (0x1d7a_553c_e1bb_cfb9, tmem::fast_copy32_setup),
        (0x8024_a5d8, 12) => (0xa532_88fe_a329_dbbf, tmem::fast_copy32_loop::<true>),
        (0x8024_a5dc, 11) => (0x1249_3203_e21d_0a25, tmem::fast_copy32_loop::<false>),
        (0x8024_a610, 3) => (0xdf5e_e26a_6af9_2e99, tmem::fast_zero32_enter),
        (0x8024_a61c, 3) => (0xe082_abb8_6680_d6b5, tmem::fast_zero32_setup),
        (0x8024_a6b8, 8) => (0xcaca_770d_727d_b70f, tmem::fast_zero32_loop::<true>),
        (0x8024_a6c0, 6) => (0x1ae3_993f_a61e_5f4d, tmem::fast_zero32_loop::<false>),
        (0x8024_b0d0, 3) => (0xddab_fbe8_0033_e302, tmem::zero_word_ret),
        (0x8024_b610, 5) => (0x621a_0e0b_15f4_4467, enter::<32, 0x802d_cd70>),
        (0x8024_b624, 6) => (0x0532_aa46_198c_8218, tmem::ind_mtx_ctor_begin),
        (0x8024_b63c, 7) => (0xfd9b_96f2_3076_ae20, tmem::ind_mtx_ctor_loop_init),
        (0x8024_b650, 2) => (0xaf94_213d_90f2_1227, mr_call::<31, 0x801c_04d0>),
        (0x8024_b658, 2) => (0x72e7_a728_ef1c_78e8, mr_call::<30, 0x8023_84b0>),
        (0x8024_b660, 2) => (0xbec4_0142_9b8d_5f87, mr_call::<29, 0x801c_04d0>),
        (0x8024_b668, 2) => (0x0a50_6edd_361f_9377, mr_call::<28, 0x801c_04d0>),
        (0x8024_b670, 7) => (0x12ed_37e9_ae10_0d97, tmem::ind_mtx_ctor_next),
        (0x8024_b68c, 3) => (0xf2b6_3dba_f83a_7fa5, tmem::ind_mtx_ctor_leave),
        (0x8024_b698, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),

        // G3DState RenderModeObj, Invalidate, Init (0x8024_d4f0..=0x8024_dcac, 33 blocks)
        (0x8024_d4f0, 5) => (0x34f5_6c13_2372_bc23, enter::<64, 0x802d_cd58>),
        (0x8024_d504, 32) => (0x7ed2_dd1d_7665_65b4, state::set_render_mode_0),
        (0x8024_d584, 12) => (0x0b3a_ae70_096e_f6d5, state::set_render_mode_1),
        (0x8024_d5b4, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x8024_d5d0, 3) => (0x3a2d_c57c_8ebd_63b7, state::get_render_mode),
        (0x8024_d5e0, 4) => (0xc24c_e480_9b1d_22f9, state::invalidate_enter),
        (0x8024_d5f0, 6) => (0x355c_33e6_6a30_0e08, state::invalidate_bit0),
        (0x8024_d608, 5) => (0xcad4_0d29_38b4_9bb2, state::invalidate_bit1),
        (0x8024_d61c, 5) => (0xe8ca_1355_105f_d73b, state::invalidate_bit2),
        (0x8024_d630, 12) => (0xd646_871b_0ee2_86eb, state::invalidate_bit3),
        (0x8024_d660, 7) => (0x620e_2b68_88ab_5173, state::invalidate_bit4),
        (0x8024_d67c, 4) => (0x85bf_a480_7dec_8264, state::invalidate_bit5),
        (0x8024_d68c, 13) => (0x35bf_13d6_c6ef_6819, state::invalidate_bit6),
        (0x8024_d6c0, 5) => (0xe010_7464_5705_7b6e, state::invalidate_bit7),
        (0x8024_d6d4, 4) => (0x5440_b3be_8113_e9c2, state::invalidate_bit8),
        (0x8024_d6e4, 18) => (0x53b4_605f_a7c9_c3b3, state::invalidate_bit9),
        (0x8024_d72c, 8) => (0xd406_9761_413b_4e75, state::invalidate_bit10_exit),
        (0x8024_da70, 24) => (0x7d7f_545b_bfe9_a83b, state::init_enter),
        (0x8024_dad0, 32) => (0xe40c_747b_6c35_d444, state::init_clear_0),
        (0x8024_db50, 19) => (0x01a0_610e_2b8c_8c20, state::init_clear_1),
        (0x8024_db88, 5) => (0xc5fb_e4e0_03eb_7922, state::init_func_loop),
        (0x8024_db9c, 11) => (0x2e36_74a0_7b2d_af93, state::init_fog_begin),
        (0x8024_dbb8, 4) => (0xbdde_f68d_8cfa_6a05, state::init_fog_step),
        (0x8024_dbcc, 4) => (0x5a8d_f806_e120_e7d6, state::init_fog_next),
        (0x8024_dbdc, 8) => (0x584a_0f53_8dae_ae7b, state::init_light_setting),
        (0x8024_dbfc, 8) => (0xb05a_3c9e_e4b1_3d30, state::init_light_array),
        (0x8024_dc1c, 17) => (0x3d26_b560_d380_d927, state::init_ind_mtx),
        (0x8024_dc60, 13) => (0x7222_932c_7ad9_42c8, state::init_camera_begin),
        (0x8024_dc88, 3) => (0xc988_4aba_d1bb_28ff, state::init_camera_loop),
        (0x8024_dc94, 2) => (0x7fe2_3d20_3cbd_a5c0, addi_call::<28, 8, 0x801c_04d0>),
        (0x8024_dc9c, 2) => (0x614f_e8ff_79fb_2ec8, addi_call::<28, 56, 0x801c_04d0>),
        (0x8024_dca4, 2) => (0x95bf_1904_e95f_8b10, addi_call::<28, 104, 0x801c_04d0>),
        (0x8024_dcac, 13) => (0xa1c5_8563_3961_7452, state::init_exit),

        // Camera, ScnObj, ScnGroup, ScnRoot (0x8025_37d0..=0x8025_8b5c, 53 blocks)
        (0x8025_37d0, 2) => (0x8670_1fc5_8e01_0a0a, scene::cam_ctor),
        (0x8025_37e0, 6) => (0x619c_4ea2_e4cb_0ab4, scene::cam_init_enter),
        (0x8025_37f8, 9) => (0x5204_a303_e1fe_9809, scene::cam_init_call),
        (0x8025_381c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8025_3830, 7) => (0xf29a_ef8a_8c0e_a275, scene::cam_init_data_enter),
        (0x8025_384c, 32) => (0x2700_cb90_da06_5a42, scene::cam_init_data_0),
        (0x8025_38cc, 32) => (0x4bc3_b12a_7a2d_06bc, scene::cam_init_data_1),
        (0x8025_3c70, 3) => (0x9367_c7e8_eeba_ee6a, scene::cam_deref_or_ret),
        (0x8025_3c7c, 13) => (0x2a61_4e4e_20a8_33a8, scene::cam_set_ortho),
        (0x8025_3d00, 3) => (0x9367_c7e8_eeba_ee6a, scene::cam_deref_or_ret),
        (0x8025_3d0c, 5) => (0x6120_348b_f797_5dfb, scene::cam_set_scissor),
        (0x8025_40b0, 8) => (0xb01d_a043_8132_7e48, scene::cam_get_matrix),
        (0x8025_40d0, 3) => (
            0xe4ff_0f86_13a1_0b15,
            word_cmp_zero::<3, 31, 0, true, 0x8025_40f8>,
        ),
        (0x8025_40dc, 3) => (0x2fbb_4362_bd99_ceae, scene::cam_matrix_ready),
        (0x8025_40ec, 3) => (0x561b_f48f_e474_da46, scene::cam_copy_matrix),
        (0x8025_40f8, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8025_7100, 24) => (0x0b3e_bff0_bd1a_265b, scene::scn_obj_ctor_enter),
        (0x8025_7160, 2) => (0xa7ff_7917_deca_a259, addi_call::<31, 60, 0x801c_04d0>),
        (0x8025_7168, 2) => (0x8599_c4f7_18c7_8d61, addi_call::<31, 108, 0x801c_04d0>),
        (0x8025_7170, 31) => (0x5dff_8d29_00c1_d5d7, scene::scn_obj_ctor_exit),
        (0x8025_7d20, 5) => (0x5ab2_e10b_121d_a40f, enter::<32, 0x802d_cd74>),
        (0x8025_7d34, 5) => (0xc083_e7a2_497b_e4a5, scene::scn_group_foreach_enter),
        (0x8025_7dc0, 4) => (0x0933_5007_2ed9_f82b, scene::scn_group_foreach_call),
        (0x8025_7dd0, 2) => (0xb0a3_98a9_23b3_14ce, result::<false, 0x8025_7e34>),
        (0x8025_7dd8, 3) => (0x8503_55ab_f837_ea8d, set_pair_b::<30, 31, 0x8025_7e20>),
        (0x8025_7e20, 3) => (
            0xf32d_e012_52a0_921c,
            scene::cmp_u32_field::<27, 30, 0xe4, 0x8025_7de4>,
        ),
        (0x8025_7e2c, 2) => (0x0577_e072_71e6_b1e5, scene::ret_zero_jump),
        (0x8025_7e40, 2) => (0x7b2d_ec27_1921_bce7, leave::<32, 0x802d_cdc0>),
        (0x8025_7e48, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8025_7fc0, 5) => (0x03ed_ab07_04ed_a992, enter::<48, 0x802d_cd70>),
        (0x8025_7fd4, 6) => (0x1b7b_f662_fa6f_4987, scene::scn_group_proc_enter),
        (0x8025_7ff0, 2) => (
            0x3c92_f4e8_e12c_26d9,
            cmp_reg_imm::<4, 2, true, 0x8025_819c>,
        ),
        (0x8025_819c, 3) => (
            0x9426_bebc_22cb_ba63,
            word_cmp_zero::<3, 4, 0xd4, true, 0x8025_81e4>,
        ),
        (0x8025_81e4, 3) => (0x0881_69da_fbbd_1afd, set_pair_b::<28, 27, 0x8025_821c>),
        (0x8025_821c, 3) => (
            0x0986_fc93_69d2_c580,
            scene::cmp_u32_field::<29, 28, 0xe4, 0x8025_81f0>,
        ),
        (0x8025_8228, 3) => (
            0xd4ab_cfcc_fa71_2561,
            word_cmp_zero::<29, 3, 0xd4, true, 0x8025_840c>,
        ),
        (0x8025_840c, 2) => (0xaf5c_11aa_608a_787d, leave::<48, 0x802d_cdbc>),
        (0x8025_8414, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8025_8710, 10) => (0xdf52_14a2_1d10_c1ed, scene::scn_group_ctor_enter),
        (0x8025_8738, 18) => (0xd96f_6403_5338_83ce, scene::scn_group_ctor_exit),
        (0x8025_89e0, 5) => (0x36cd_9413_2503_b0d8, enter::<64, 0x802d_cd60>),
        (0x8025_89f4, 28) => (0xfac0_38b4_dd7b_2c5f, scene::scn_root_construct_sizes),
        (0x8025_8a64, 3) => (0xd632_497b_3410_1d2f, scene::scn_root_store_size),
        (0x8025_8a70, 3) => (0x54cb_642d_00a8_651d, scene::scn_root_alloc),
        (0x8025_8a7c, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8025_8a8c>),
        (0x8025_8a8c, 3) => (0xe6a8_aec5_9a46_3e04, scene::scn_root_check_buf),
        (0x8025_8a98, 16) => (0xe018_918f_5fec_2dc9, scene::scn_root_init_gather),
        (0x8025_8ad8, 8) => (0xebec_9f1b_a544_f5f0, scene::scn_root_call_ctor),
        (0x8025_8af8, 4) => (0x49a8_a6c0_0049_e4e5, scene::scn_root_leave),
        (0x8025_8b08, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x8025_8b20, 7) => (0xcfa0_42ac_3e82_b24f, scene::scn_root_flag_enter),
        (0x8025_8b3c, 6) => (0x9cd7_675c_6bdb_9390, scene::scn_root_flag_test),
        (0x8025_8b5c, 3) => (0x9bf1_3636_423e_9d3b, scene::scn_root_flag_false),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

fn call_addr<const ADDR: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = ADDR;
    call(c, TARGET, c.pc + 12)
}

fn mr_call<const SRC: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    call(c, TARGET, c.pc + 8)
}

fn addi_call<const SRC: usize, const ADD: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC].wrapping_add(ADD);
    call(c, TARGET, c.pc + 8)
}

fn cmp_reg_imm<const REG: usize, const IMM: i32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&IMM), (v == IMM) == EQ, TARGET, 8)
}

fn word_cmp_zero<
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

fn set_pair_b<const R1: usize, const R2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[R1] = 0;
    c.gpr[R2] = 0;
    Some(TARGET)
}

#[inline]
fn fadd(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        f64::from_bits(a.to_bits() | QUIET)
    } else {
        a + b
    }
}

#[inline]
fn fsub(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        f64::from_bits(a.to_bits() | QUIET)
    } else {
        a - b
    }
}

#[inline]
fn fmul(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        f64::from_bits(a.to_bits() | QUIET)
    } else {
        a * b
    }
}

#[inline]
pub(super) fn fadds(a: f64, b: f64) -> f64 {
    fp::round_single(fadd(a, b))
}

#[inline]
pub(super) fn fsubs(a: f64, b: f64) -> f64 {
    fp::round_single(fsub(a, b))
}

#[inline]
pub(super) fn fmuls(a: f64, c: f64) -> f64 {
    fp::round_single(fmul(a, fp::force25(c)))
}
