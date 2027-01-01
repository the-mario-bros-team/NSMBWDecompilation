//! Checked E1 `EGG` archive player, audio manager, remote speaker and effect blocks.
use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, result, word, Cpu, Mem, Native};

mod arc_player;
mod audio_mgr;
mod audio_sys;
mod effect;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // EGG::ArcPlayer (0x802d_39b0..0x802d_41dc)
        (0x802d_39b0, 5) => (0xa076_390b_39c3_994c, enter::<32, 0x802d_cd74>),
        (0x802d_39c4, 4) => (0x05de_e364_1911_7cdc, arc_player::open_check_heap),
        (0x802d_39d4, 4) => (0x9470_9f6a_13b1_9d89, arc_player::open_default_heap),
        (0x802d_39ec, 4) => (0x2dd1_efeb_6e1b_8ab6, arc_player::open_init_arc),
        (0x802d_39fc, 2) => (0xd76f_6ab6_4e43_b772, result::<true, 0x802d_3b28>),
        (0x802d_3a04, 9) => (0x0d4e_19c7_9378_2c57, arc_player::open_alloc_header),
        (0x802d_3a28, 5) => (0x51ac_3638_57e5_929f, arc_player::open_load_header),
        (0x802d_3a3c, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x802d_3a54>),
        (0x802d_3a54, 3) => (0xe603_1761_a1b6_08e9, byte_eq_zero::<31, 6, 0x802d_3a88>),
        (0x802d_3a60, 6) => (0xdfd9_aa4c_c4ce_db61, arc_player::open_alloc_strings),
        (0x802d_3a78, 4) => (0x18ec_46d1_1fda_566a, arc_player::open_load_strings),
        (0x802d_3a88, 3) => (0x162f_20ab_e0f3_7815, arc_player::open_mem_size),
        (0x802d_3a94, 7) => (0xa5e4_c9a6_22de_b25d, arc_player::open_alloc_player),
        (0x802d_3ab0, 4) => (0x52e8_edca_67b1_242b, arc_player::open_stream_size),
        (0x802d_3ac0, 7) => (0x68e6_403c_de7d_cdd0, arc_player::open_alloc_stream),
        (0x802d_3adc, 7) => (0xe6a3_9481_b98b_9d33, arc_player::open_setup_player),
        (0x802d_3af8, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x802d_3b10>),
        (0x802d_3b10, 6) => (0x088a_161e_7416_8887, arc_player::open_finish),
        (0x802d_3b2c, 2) => (0xc368_e427_42df_eb3a, leave::<32, 0x802d_cdc0>),
        (0x802d_3b34, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x802d_3e90, 15) => (0xd92f_ad62_fcbd_eb76, arc_player::load_group_enter),
        (0x802d_3ed4, 2) => (0x2dec_29e6_fb09_5a8c, cmp_reg_zero::<5, false, 0x802d_3ee0>),
        (0x802d_3edc, 4) => (0xc187_46a5_1bf0_5a0d, arc_player::load_group_default_heap),
        (0x802d_3ef4, 2) => (0x818b_e38b_0c25_e8d1, arc_player::load_group_is_setup),
        (0x802d_3efc, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802d_3f0c>),
        (0x802d_3f0c, 7) => (0x3021_cc34_56ed_f902, arc_player::load_group_call),
        (0x802d_3f28, 13) => (0xf04f_cd25_3723_2c67, arc_player::load_group_exit),
        (0x802d_41d0, 3) => (0x9303_197a_c7de_fcc6, arc_player::calc_check),
        (0x802d_41dc, 2) => (0x8169_8e8b_0c08_71fc, arc_player::calc_tail),
        // EGG::SimpleAudioMgr and EGG::AudioFxMgr (0x802d_46e0..0x802d_5054)
        (0x802d_46e0, 7) => (0xa7f1_8247_9852_3dbb, ctor_entry::<30, 0x802d_6210>),
        (0x802d_46fc, 3) => (0x59c6_3189_ab4c_c47c, audio_mgr::simple_ctor_3d),
        (0x802d_4708, 8) => (0x94b2_fcfe_745b_dcf2, audio_mgr::simple_ctor_listeners),
        (0x802d_4728, 6) => (0xda89_a46c_6d7b_7de4, audio_mgr::simple_ctor_fx),
        (0x802d_4740, 14) => (0x8019_4107_4d35_284c, audio_mgr::simple_ctor_exit),
        (0x802d_4830, 6) => (0xd703_a38d_78f0_44d6, ctor_entry::<31, 0x802d_61c0>),
        (0x802d_4848, 30) => (0x9fb9_5c99_21d5_4de3, audio_mgr::arg_ctor_finish),
        (0x802d_48c0, 5) => (0xa0b0_490b_39f5_2cc3, enter::<32, 0x802d_cd74>),
        (0x802d_48d4, 3) => (0xc683_dfb0_adf2_4154, audio_mgr::init_call_base),
        (0x802d_48e0, 3) => (0xd6a8_b403_3364_941b, byte_eq_zero::<27, 4, 0x802d_4994>),
        (0x802d_48ec, 3) => (0x1283_ea36_3288_155c, audio_mgr::init_arg_check),
        (0x802d_48f8, 12) => (0xa4a0_4f32_842c_adbe, audio_mgr::init_3d_begin),
        (0x802d_491c, 3) => (
            0x594c_1c72_940a_9853,
            audio_mgr::lfs_r30_call::<0x4, 0x8027_50c0>,
        ),
        (0x802d_4928, 3) => (
            0x2388_399f_265f_6457,
            audio_mgr::lfs_r30_call::<0x14, 0x8027_50d0>,
        ),
        (0x802d_4934, 3) => (
            0x6a76_8967_fcb7_3c1b,
            audio_mgr::lfs_r30_call::<0x24, 0x8027_50e0>,
        ),
        (0x802d_4940, 5) => (0x2706_7e09_7802_5d16, audio_mgr::init_3d_next),
        (0x802d_4954, 7) => (0x7549_ae56_f2e4_2920, audio_mgr::init_publish_3d),
        (0x802d_4970, 2) => (0x49f8_d1c0_80e4_c88a, cmp_reg_zero::<28, true, 0x802d_497c>),
        (0x802d_4978, 5) => (0x9c40_d1e1_f152_1bf8, audio_mgr::init_fx_call),
        (0x802d_498c, 2) => (0x49dc_aa6b_921e_2460, addi_call::<27, 12, 0x8027_a410>),
        (0x802d_4994, 2) => (0xc32b_0027_42aa_b9b0, leave::<32, 0x802d_cdc0>),
        (0x802d_499c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x802d_49b0, 13) => (0xeb06_6656_0487_a0b4, audio_mgr::open_arc_enter),
        (0x802d_49e4, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x802d_49f4>),
        (0x802d_49f4, 5) => (0x376f_624e_fad8_1bea, audio_mgr::open_arc_forward),
        (0x802d_4a08, 3) => (0xf1c7_fb99_cb20_3f9b, audio_mgr::open_arc_result),
        (0x802d_4a14, 4) => (0x5640_da81_e66b_355e, audio_mgr::open_arc_3d_check),
        (0x802d_4a24, 3) => (0xd48c_b465_2e42_a836, audio_mgr::open_arc_3d_size),
        (0x802d_4a30, 7) => (0xa4b4_2a30_7c8b_768d, audio_mgr::open_arc_3d_alloc),
        (0x802d_4a4c, 5) => (0x9750_c167_22d2_2650, audio_mgr::open_arc_3d_setup),
        (0x802d_4a60, 9) => (0x34f3_c8ae_6a2a_bfb7, audio_mgr::open_arc_exit),
        (0x802d_4be0, 5) => (0xc223_4923_99d9_f7fa, audio_mgr::fx_ctor),
        (0x802d_4c70, 9) => (0x981e_dfbf_bcac_ff2c, audio_mgr::fx_init_enter),
        (0x802d_4c94, 4) => (0x63c5_429c_203b_05f8, audio_mgr::fx_init_heap),
        (0x802d_4ca4, 8) => (0x2f9b_d66e_f4eb_0949, audio_mgr::fx_init_exit),
        (0x802d_4f00, 12) => (0x9fbe_ed66_1c0e_4748, audio_mgr::fx_mgr_ctor),
        (0x802d_4f30, 4) => (0x350f_d323_a519_b629, audio_mgr::fx_mgr_report_prep),
        (0x802d_4f44, 6) => (0xf5bc_5a1d_146c_bc8b, pop_ret_r31::<16>),
        (0x802d_4fd0, 14) => (0x8bae_6296_d774_416f, audio_mgr::fx_mgr_init_enter),
        (0x802d_4ffc, 3) => (
            0xe2cd_2b8c_14d6_d7df,
            word_reg_cmp_zero::<31, 4, 0, true, 0x802d_5040>,
        ),
        (0x802d_5008, 5) => (0xc63c_b4c0_8c14_44e5, audio_mgr::fx_mgr_alloc),
        (0x802d_501c, 3) => (0x5f05_956d_2dd6_f962, audio_mgr::fx_mgr_alloc_check),
        (0x802d_5030, 4) => (0xb9b4_73e1_704b_8e10, audio_mgr::fx_mgr_init_slot),
        (0x802d_5040, 5) => (0x7adf_a7a5_f127_90b9, audio_mgr::fx_mgr_next),
        (0x802d_5054, 9) => (0x6c70_f82a_0e37_ae31, pop_ret_imm::<32, 28, 1>),
        // EGG::ExpAudioMgrBase, remote speaker and EGG::AudioSystem (0x802d_5fb0..0x802d_7148)
        (0x802d_5fb0, 32) => (0xb12a_4ad1_ec05_fb6b, audio_sys::sinit_fx_defaults_0),
        (0x802d_6030, 32) => (0x07fd_684a_06b9_f709, audio_sys::sinit_fx_defaults_1),
        (0x802d_60b0, 21) => (0xa199_6140_c7db_463b, audio_sys::sinit_fx_defaults_2),
        (0x802d_6110, 10) => (0xf095_f2b9_7fa2_a29e, audio_sys::heap_create_enter),
        (0x802d_6138, 6) => (0xe941_4f7e_1c8a_4f8c, audio_sys::heap_create_alloc),
        (0x802d_6150, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x802d_6168>),
        (0x802d_6158, 4) => (0xcdbf_8d33_73e5_d8e8, audio_sys::heap_create_attach),
        (0x802d_6168, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x802d_6190, 12) => (0x6fba_6041_0a95_e5cc, audio_sys::arg_base_ctor),
        (0x802d_61c0, 6) => (0x6128_72a2_e468_5752, ctor_entry::<31, 0x802d_6190>),
        (0x802d_61d8, 11) => (0x88f9_d00a_8224_3abe, audio_sys::arg_ctor_exit),
        (0x802d_6210, 14) => (0x3151_7786_5ae5_633f, audio_sys::exp_ctor_enter),
        (0x802d_6248, 4) => (0xdb8b_b082_2469_a71f, audio_sys::init_queue::<104, 136>),
        (0x802d_6258, 4) => (0xd732_155b_d0c4_350f, audio_sys::init_queue::<152, 184>),
        (0x802d_6268, 4) => (0xeecd_e08d_c6af_00bf, audio_sys::init_queue::<200, 232>),
        (0x802d_6278, 4) => (0x4c3b_e997_0f74_ec82, audio_sys::exp_ctor_arc_player),
        (0x802d_6288, 2) => (0x3355_7afb_2349_659c, addi_call::<30, 1488, 0x802d_7010>),
        (0x802d_6290, 10) => (0x19b7_61db_8d24_bcb9, audio_sys::exp_ctor_vtables),
        (0x802d_62b8, 14) => (0x3c36_e8a4_a6f9_fab1, audio_sys::exp_ctor_exit),
        (0x802d_6400, 10) => (0xcd3f_2232_419e_d541, audio_sys::exp_init_enter),
        (0x802d_642c, 3) => (
            0x8e4d_bf67_e8b9_1125,
            word_reg_cmp_zero::<29, 0, 0x1c, true, 0x802d_646c>,
        ),
        (0x802d_6438, 3) => (
            0x188a_7b38_fb4f_6ca1,
            word_reg_cmp_zero::<29, 4, 0, true, 0x802d_646c>,
        ),
        (0x802d_6444, 3) => (0x92f2_ddd4_0f9e_5eba, audio_sys::exp_init_alloc_ctor),
        (0x802d_6450, 4) => (0xa9a3_7841_a696_b9f5, audio_sys::exp_init_heap_call),
        (0x802d_6460, 3) => (0xe201_8642_671e_61f0, audio_sys::exp_init_alloc_dtor),
        (0x802d_646c, 3) => (
            0x7489_ecdc_ae7e_3b85,
            word_reg_cmp_zero::<29, 3, 0x10, false, 0x802d_6494>,
        ),
        (0x802d_6478, 3) => (
            0x6155_56c0_cd2e_0de4,
            word_reg_cmp_zero::<29, 0, 0x14, false, 0x802d_6494>,
        ),
        (0x802d_6484, 3) => (0x3eb9_7a36_85ec_56a1, audio_sys::exp_init_snd_sys),
        (0x802d_6528, 3) => (0x7d78_ff9e_dfc0_5b75, audio_sys::exp_init_arc_blocks),
        (0x802d_6534, 11) => (0xf8a6_18bb_9b4d_c554, audio_sys::exp_init_exit),
        (0x802d_6560, 7) => (0x3895_d03e_77ac_cf2d, audio_sys::exp_calc_enter),
        (0x802d_657c, 3) => (
            0x23b3_1d79_3caa_0309,
            word_cmp_imm::<31, 0x5d4, 2, false, 0x802d_6590>,
        ),
        (0x802d_6590, 2) => (0xb256_0c17_7129_00ed, addi_call::<31, 248, 0x802d_41d0>),
        (0x802d_6598, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x802d_65b0, 2) => (0xefe9_14b3_aff7_6439, addi_b::<248, 0x802d_39b0>),
        (0x802d_65f0, 2) => (0xf007_72b3_b011_0182, addi_b::<248, 0x802d_3e90>),
        (0x802d_66b0, 5) => (0xf641_9b3e_4f9b_b8f4, audio_sys::rmt_task_enter),
        (0x802d_66c4, 8) => (0x4178_34be_5ac0_f5c1, audio_sys::rmt_task_check_cb),
        (0x802d_66f0, 2) => (0xc36e_0ada_f065_dda3, audio_sys::rmt_task_store_res),
        (0x802d_6714, 11) => (0x8983_c482_b5b4_c88a, audio_sys::rmt_task_exit),
        (0x802d_6930, 6) => (0x1dfe_106e_f9e8_cc6a, audio_sys::rmt_calc_enter),
        (0x802d_6948, 4) => (0x7cee_b188_2a2a_ffde, audio_sys::rmt_calc_queue_empty),
        (0x802d_69e4, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x802d_6a60, 10) => (0x3b8b_d1ec_71ab_02c9, audio_sys::rmt_disconnect_enter),
        (0x802d_6a88, 2) => (0xfa67_c77c_a854_ade6, audio_sys::rmt_disconnect_probe),
        (0x802d_6a90, 2) => (0x8011_6456_dd65_7419, audio_sys::rmt_disconnect_check),
        (0x802d_6aa8, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x802d_6c30, 8) => (0x2279_28b8_a746_7d7b, audio_sys::rmt_disconnect_all_enter),
        (0x802d_6c44, 3) => (0x0e89_0cf0_d51d_5d1f, audio_sys::rmt_disconnect_all_call),
        (0x802d_6c50, 3) => (0xc93b_79ab_6367_9bb3, audio_sys::rmt_disconnect_all_next),
        (0x802d_6c5c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x802d_6c80, 6) => (0xd6e4_ff8d_78d6_309b, ctor_entry::<31, 0x802d_6cb0>),
        (0x802d_6c98, 6) => (0xf5bc_5a1d_146c_bc8b, pop_ret_r31::<16>),
        (0x802d_6cb0, 4) => (0xbabf_174c_4a0a_7b0f, audio_sys::rmt_clear_work),
        (0x802d_6cc0, 4) => (0xf0b5_7270_2dcb_8929, audio_sys::rmt_setup_globals),
        (0x802d_7000, 3) => (0xc7a9_3505_fc6e_a418, audio_sys::sinit_rmt_ctor),
        (0x802d_7010, 7) => (0x4f34_6c89_b266_4bfb, audio_sys::sys_ctor),
        (0x802d_707c, 5) => (0xea1f_3dbe_e7ba_315c, audio_sys::sys_calc_save),
        (0x802d_7090, 4) => (0xf85c_f30b_69b7_80f0, audio_sys::sys_calc_fade_cmp),
        (0x802d_70a0, 2) => (0x7faa_2728_75f7_b4a7, audio_sys::sys_calc_load_vol),
        (0x802d_70f0, 3) => (
            0x828b_86fc_c4c2_5281,
            word_cmp_imm::<31, 8, 1, false, 0x802d_711c>,
        ),
        (0x802d_711c, 3) => (
            0x8310_2255_cb27_248d,
            word_cmp_imm::<31, 8, 2, true, 0x802d_7148>,
        ),
        (0x802d_7128, 3) => (
            0x3d0b_f53e_1adc_2261,
            word_cmp_imm::<31, 4, 1, false, 0x802d_7148>,
        ),
        (0x802d_7148, 7) => (0xf5c2_aa12_995f_99c2, audio_sys::sys_calc_exit),
        // EGG::Effect and EGG::ExEffectParam (0x802d_7aa0..0x802d_c570)
        (0x802d_7aa0, 13) => (0x0ea5_ce88_9ca1_4833, effect::effect_ctor_enter),
        (0x802d_7ad4, 2) => (0xdec5_b5a6_f57c_7094, addi_call::<30, 124, 0x802d_bb70>),
        (0x802d_7adc, 7) => (0xc258_2427_1cbc_d82c, effect::effect_ctor_clear),
        (0x802d_7af8, 7) => (0x89be_991e_ef30_2753, effect::effect_ctor_exit),
        (0x802d_8840, 17) => (0xf67b_ac88_01d9_abfe, effect::effect_clear_enter),
        (0x802d_8884, 3) => (0x7f4d_2db5_b74c_1b25, effect::effect_clear_mtx),
        (0x802d_8890, 5) => (0xb4ec_1b55_8bd7_d883, vcall::<0x7c, 124>),
        (0x802d_88a4, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x802d_88c0, 2) => (0xd3ce_7786_8b6b_056f, effect::sinit_default_vec),
        (0x802d_bb70, 14) => (0x91bd_710a_742d_bf6e, effect::ex_param_ctor_enter),
        (0x802d_bba8, 5) => (0x18a6_9bb7_e730_a611, effect::ex_param_ctor_count),
        (0x802d_bbbc, 3) => (0xae32_0137_ba4d_1a1c, effect::ex_param_ctor_zero),
        (0x802d_bbc8, 10) => (0xea85_1f74_557e_2fd7, effect::ex_param_ctor_sub),
        (0x802d_bbf0, 5) => (0x5d13_375f_13e0_b30f, vcall::<0, 0>),
        (0x802d_bc04, 6) => (0xf5bc_5a1d_146c_bc8b, pop_ret_r31::<16>),
        (0x802d_c4f0, 32) => (0xcc46_9bdf_9e98_f320, effect::ex_param_reset_0),
        (0x802d_c570, 21) => (0x7735_c6f6_06eb_6ac3, effect::ex_param_reset_1),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn cmp_reg_zero<const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}

fn addi_call<const SRC: usize, const ADD: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC].wrapping_add(ADD);
    call(c, TARGET, c.pc + 8)
}

fn addi_b<const ADD: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(ADD);
    Some(TARGET)
}

fn byte_eq_zero<const BASE: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, TARGET, 12)
}

fn word_reg_cmp_zero<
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

fn word_cmp_imm<
    const BASE: usize,
    const OFF: u32,
    const IMM: i32,
    const EQ: bool,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[0] = v;
    let s = v as i32;
    branch(c, s.cmp(&IMM), (s == IMM) == EQ, TARGET, 12)
}

fn ctor_entry<const FIRST: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, FIRST>(c, m)?;
    c.gpr[FIRST] = c.gpr[3];
    let len = (32 - FIRST as u32 + 5) * 4;
    call(c, TARGET, c.pc + len)
}

fn pop_ret_r31<const SIZE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[31];
    let next = pop::<SIZE, 31>(c, m)?;
    c.gpr[3] = v;
    Some(next)
}

fn pop_ret_imm<const SIZE: u32, const FIRST: usize, const VAL: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let next = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = VAL;
    Some(next)
}

fn vcall<const OFF: u32, const ADD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let vtbl = word(m, base.wrapping_add(OFF))?;
    let target = word(m, vtbl.wrapping_add(0xc))?;
    c.gpr[3] = base.wrapping_add(ADD);
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 20)
}
