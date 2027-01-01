//! Checked E1 play-record, CRC32 and EXI blocks (`0x801b_6d60..0x801b_96f0`):
//! `PlayRecordCallback`, `OSStartPlayRecord`, play-time helpers, aligned-stack
//! record scan, nibble-table CRC32, `EXIImm`, `EXIDma`, `EXISync`, `EXIProbe`
//! and `EXISelect`.

use super::transport::{enter, finish};
use super::wpad::call;
use super::{branch, byte, fingerprint, pop, push, result, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;
use std::cmp::Ordering;

mod crc_misc;
mod exi_sync;
mod exi_xfer;
mod play_record;
#[cfg(test)]
mod tests;

const EXI_MMIO_START: u32 = 0xcd00_6800;
const EXI_MMIO_LAST_WORD: u32 = 0xcd00_6838;

const COND_EQ: u8 = 0;
const COND_NE: u8 = 1;
const COND_LT: u8 = 2;
const COND_GE: u8 = 3;
const COND_GT: u8 = 4;
const COND_LE: u8 = 5;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // PlayRecordCallback, OSStartPlayRecord and play-time checks (`0x801b_6d60..0x801b_7c04`).
        (0x801b_6d60, 13) => (0xfe63_3771_de1a_1e60, play_record::callback_entry),
        (0x801b_6da0, 3) => (
            0xcb1a_6449_b6ce_188e,
            play_record::sda_cmp_zero::<0x4f30, false, 0x801b_6fc0>,
        ),
        (0x801b_6dac, 3) => (0x04e1_51c7_2388_b299, play_record::state_bounds),
        (0x801b_6db8, 6) => (0xe1a6_3f19_2af6_ae25, play_record::state_dispatch),
        (0x801b_6dd0, 3) => (0x6075_53ba_7071_eb76, play_record::set_state_one),
        (0x801b_6ddc, 2) => (
            0x64a8_c225_0664_1eeb,
            cmp_s_imm::<3, -10, COND_NE, 0x801b_6e18>,
        ),
        (0x801b_6e18, 2) => (0xb0a3_50a9_23b2_9a76, result::<false, 0x801b_6e44>),
        (0x801b_6e44, 5) => (0x13a8_38b7_5480_b0e6, play_record::mark_error),
        (0x801b_6fc0, 5) => (0x2b56_6f09_fc61_8a58, play_record::step_state),
        (0x801b_6fd8, 2) => (
            0xce17_10ef_9cb7_a348,
            cmp_s_imm::<0, 2, COND_EQ, 0x801b_7028>,
        ),
        (0x801b_6fe4, 2) => (
            0xe542_e5f2_7730_62ce,
            cmp_s_imm::<0, 1, COND_GE, 0x801b_7000>,
        ),
        (0x801b_7000, 8) => (0x6b8a_e08f_0751_7c2d, play_record::open_async),
        (0x801b_7020, 2) => (0x5f3c_cc86_eaa3_d000, play_record::save_status),
        (0x801b_7120, 2) => (
            0xf5dc_927b_c6bf_9f20,
            cmp_s_imm::<30, 0, COND_EQ, 0x801b_71f4>,
        ),
        (0x801b_71f4, 8) => (0xfaff_b541_26cc_7422, play_record::store_status_pop),
        (0x801b_71f8, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801b_7220, 4) => (0x1d57_baf8_bc17_d139, play_record::start_entry),
        (0x801b_7230, 2) => (0xb0a3_48a9_23b2_8cde, result::<false, 0x801b_7264>),
        (0x801b_7238, 11) => (0xfa8e_2673_01b6_a9ca, play_record::start_reset_call),
        (0x801b_7264, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801b_7690, 8) => (0x1592_14ce_1a73_e4d7, play_record::bios_check_entry),
        (0x801b_76b0, 3) => (0x9dcf_87a3_809e_efd6, play_record::check_country_min),
        (0x801b_76bc, 2) => (
            0x9134_e6f2_b17f_1334,
            cmp_u_imm::<0, 9, COND_NE, 0x801b_76c8>,
        ),
        (0x801b_76cc, 2) => (0xd772_ecb6_4e46_ca2f, result::<true, 0x801b_7704>),
        (0x801b_76d8, 3) => (0x2909_61b2_d12c_2272, play_record::report_arg::<0>),
        (0x801b_76ec, 2) => (
            0x9f50_56a9_19e2_9654,
            cmp_s_imm::<3, 0, COND_GE, 0x801b_7704>,
        ),
        (0x801b_76f4, 3) => (0x6675_f5ca_bcf6_2b56, play_record::report_arg::<52>),
        (0x801b_7704, 3) => (
            0x6532_5133_d157_c3b3,
            play_record::sda_cmp_zero::<0x5048, false, 0x801b_7730>,
        ),
        (0x801b_7710, 2) => (0x0578_c372_71e8_339e, play_record::call_zero_7810),
        (0x801b_7718, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x801b_7730>),
        (0x801b_7720, 3) => (0xf623_afab_1f49_ff1a, play_record::report_arg::<104>),
        (0x801b_7730, 5) => (0x0a71_ae36_d514_3b3a, pop::<32, 31>),
        (0x801b_7750, 13) => (0xbbb3_0f18_deeb_fa07, play_record::shutdown_init_entry),
        (0x801b_7784, 3) => (0x35b0_ab1a_4185_206c, play_record::check_fd_open),
        (0x801b_7790, 5) => (0xe2fe_34e3_ee3c_bdba, play_record::prepare_open_path),
        (0x801b_77ac, 2) => (0x1ac1_daba_fd94_3457, play_record::open_mode_one),
        (0x801b_77b4, 3) => (0x2952_822c_add8_aca5, play_record::store_fd_check),
        (0x801b_77c0, 2) => (0xfcdb_4422_e61c_de63, cmp_s_imm_rel::<3, -6, COND_NE, 0x10>),
        (0x801b_77c8, 2) => (0x63ed_d994_c11a_cd58, play_record::set_r31_neg29),
        (0x801b_77dc, 4) => (0x7ba0_0fbb_109d_4ef2, play_record::store_five_check),
        (0x801b_77f0, 6) => (0xf5bc_5a1d_146c_bc8b, ret_reg_pop::<31, 16, 31>),
        (0x801b_7810, 7) => (0xb8c6_f847_a1b7_cf7e, play_record::rtc_sync_entry),
        (0x801b_782c, 2) => (
            0x25f0_2ef7_1b90_3298,
            cmp_u_imm::<3, 2, COND_NE, 0x801b_783c>,
        ),
        (0x801b_783c, 2) => (0xad47_12a9_20d7_5ca1, result::<false, 0x801b_7828>),
        (0x801b_7848, 2) => (0xf1d2_c0f2_acb2_6bd5, play_record::save_r31_call_time),
        (0x801b_7850, 5) => (0x8208_d881_e8c7_c078, play_record::div_bus_clock),
        (0x801b_7864, 4) => (0x4ff2_44c9_4959_1c39, play_record::subfc_zero_branch),
        (0x801b_7878, 5) => (0x52fe_8125_6f84_c79d, play_record::call_rtc_write),
        (0x801b_788c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801b_78b0, 6) => (0x47d3_a9e4_9e3c_7409, play_record::rtc_read_entry),
        (0x801b_78c8, 2) => (0xb0a3_34a9_23b2_6ae2, result_rel::<false, 0x10>),
        (0x801b_78d8, 3) => (0x58ac_f8fc_1ffc_8c08, play_record::zero_bge_rel),
        (0x801b_78e8, 4) => (0x3fe2_8d98_9c10_fa5b, play_record::open_ro::<0x8033_fdf8>),
        (0x801b_78f8, 3) => (0x070e_c45a_14d1_8519, play_record::save_r30_bge_rel),
        (0x801b_7904, 2) => (0xfcdb_4422_e61c_de63, cmp_s_imm_rel::<3, -6, COND_NE, 0x10>),
        (0x801b_790c, 2) => (0x63ed_d994_c11a_cd58, play_record::set_r31_neg29),
        (0x801b_7920, 2) => (
            0x28a4_0932_2e05_461d,
            cmp_s_imm::<31, 0, COND_LT, 0x801b_7994>,
        ),
        (0x801b_7994, 7) => (0x64cf_3692_4d5c_2f4b, ret_reg_pop::<31, 16, 30>),
        (0x801b_7ae0, 10) => (0xb043_8af8_ce19_2450, play_record::rtc_write_entry),
        (0x801b_7b08, 2) => (0xb0a3_34a9_23b2_6ae2, result_rel::<false, 0x10>),
        (0x801b_7b18, 3) => (0x58ac_f8fc_1ffc_8c08, play_record::zero_bge_rel),
        (0x801b_7b28, 4) => (0x35b8_7c61_3482_26c2, play_record::open_ro::<0x8033_fe88>),
        (0x801b_7b38, 3) => (0x070e_c45a_14d1_8519, play_record::save_r30_bge_rel),
        (0x801b_7b44, 2) => (0xfcdb_4422_e61c_de63, cmp_s_imm_rel::<3, -6, COND_NE, 0x10>),
        (0x801b_7b4c, 2) => (0x63ed_d994_c11a_cd58, play_record::set_r31_neg29),
        (0x801b_7b60, 2) => (
            0x28a3_fd32_2e05_31b9,
            cmp_s_imm::<31, 0, COND_LT, 0x801b_7be0>,
        ),
        (0x801b_7be0, 9) => (0x2c0f_fcc2_8bfe_2e87, ret_reg_pop::<31, 32, 28>),

        // Aligned-stack slot scan, config setup and nibble CRC32 (`0x801b_82f0..0x801b_8754`).
        (0x801b_82f0, 18) => (0xadc0_a803_95bd_b5c8, crc_misc::scan_entry),
        (0x801b_834c, 5) => (0x264f_ce0c_f057_273e, crc_misc::scan_query),
        (0x801b_8360, 2) => (
            0xe01c_a3b6_532f_2ece,
            cmp_s_imm::<3, 0, COND_GT, 0x801b_8394>,
        ),
        (0x801b_8370, 3) => (
            0xded6_d171_b350_8c59,
            crc_misc::stack_word_eq_zero::<0x801b_8394>,
        ),
        (0x801b_8394, 2) => (0xb0a6_9ea9_23b5_54d7, result::<false, 0x801b_8498>),
        (0x801b_839c, 9) => (0xe9ab_385b_c0b3_34aa, crc_misc::scan_loop_start),
        (0x801b_83b0, 4) => (0x747b_f9d5_c4b0_2a00, crc_misc::scan_loop_body),
        (0x801b_8410, 2) => (
            0x609f_f73f_c2f8_2016,
            cmp_s_imm::<0, 0, COND_EQ, 0x801b_841c>,
        ),
        (0x801b_841c, 3) => (0x6db9_b7bc_69a0_0dd4, crc_misc::scan_loop_next),
        (0x801b_8428, 2) => (
            0x61f8_6289_1894_6085,
            cmp_s_imm::<30, 0, COND_NE, 0x801b_8444>,
        ),
        (0x801b_8430, 5) => (0x22f2_1494_c3f6_36c9, crc_misc::scan_store_none),
        (0x801b_8498, 9) => (0x1c78_7e4e_dfbc_0c33, crc_misc::aligned_pop::<28>),
        (0x801b_84c0, 14) => (0x644f_aa71_f1a6_6323, crc_misc::config_entry),
        (0x801b_84f8, 2) => (0xd773_00b6_4e46_ec2b, result_rel::<true, 0xc>),
        (0x801b_8504, 3) => (0x8332_06d5_bcee_c8b1, crc_misc::config_read),
        (0x801b_8510, 2) => (
            0x2a1a_8899_dbf3_0506,
            cmp_s_imm::<3, -1017, COND_EQ, 0x801b_8534>,
        ),
        (0x801b_8518, 2) => (0xd773_00b6_4e46_ec2b, result_rel::<true, 0xc>),
        (0x801b_8524, 4) => (0xbd1e_1b9a_da37_d26a, crc_misc::config_call_scan),
        (0x801b_8534, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x801b_8548>),
        (0x801b_8548, 3) => (
            0xded6_8171_b350_0469,
            crc_misc::stack_word_eq_zero::<0x801b_85fc>,
        ),
        (0x801b_8600, 6) => (0x5f05_8d1c_20d6_9ac1, crc_misc::aligned_pop::<31>),
        (0x801b_8620, 5) => (0x28fe_61a2_6d7a_8bb6, crc_misc::crc32_entry),
        (0x801b_8634, 3) => (0x6fa0_7c29_c662_3dfd, crc_misc::crc32_word_count),
        (0x801b_8640, 32) => (0x32d0_a92b_38bb_79e5, crc_misc::crc32_body_lo),
        (0x801b_86c0, 18) => (0x894a_9880_c971_3955, crc_misc::crc32_body_hi),
        (0x801b_8708, 2) => (0x20f3_eb54_aa9b_b51b, crc_misc::crc32_rem_check),
        (0x801b_874c, 2) => (0xfd5d_3a0a_fd02_6a1f, crc_misc::crc32_finish),

        // EXI callback helper, EXIImm and EXIDma (`0x801b_8a30..0x801b_8f48`).
        (0x801b_8a30, 9) => (0x0550_cf81_ab8a_67f1, exi_xfer::intr_entry),
        (0x801b_8a68, 3) => (0xd8c7_3a3c_294e_31bf, exi_xfer::check_r4_word),
        (0x801b_8a74, 3) => (0x8132_029e_651d_a249, exi_xfer::check_ecb2_word),
        (0x801b_8a8c, 2) => (0xd880_406c_c215_4be5, exi_xfer::mask_exi_irq),
        (0x801b_8b04, 5) => (0x373e_0c2a_78eb_db9a, pop::<16, 31>),
        (0x801b_8b20, 5) => (0xce0f_4506_e5e1_962b, enter::<0x30, 0x802d_cd6c>),
        (0x801b_8b34, 10) => (0x96f7_7e7f_ee10_1312, exi_xfer::xfer_setup),
        (0x801b_8b5c, 4) => (
            0x42e7_f174_0663_127d,
            save_irq_test_state::<30, 3, false, 0x1c>,
        ),
        (0x801b_8b6c, 3) => (0x08f1_1fab_8459_c718, test_state_bit_rel::<4, false, 0x1c>),
        (0x801b_8b88, 3) => (0x5ef4_7595_a61e_467b, exi_xfer::store_cb_check_zero),
        (0x801b_8bc4, 5) => (0x9d5e_9bba_6197_e24a, exi_xfer::imm_mark_busy),
        (0x801b_8bd8, 4) => (0xc9db_13ee_7ce4_79f3, exi_xfer::imm_pack_init),
        (0x801b_8be8, 3) => (0x440c_aa22_e006_f6bc, exi_xfer::imm_check_len8),
        (0x801b_8cf4, 5) => (0x6098_2da6_0420_d8d8, exi_xfer::imm_pack_setup),
        (0x801b_8d08, 8) => (0xae6f_590e_1620_aece, exi_xfer::imm_pack_step),
        (0x801b_8d28, 22) => (0xcd15_c502_a064_3710, exi_xfer::imm_start::<true>),
        (0x801b_8d38, 18) => (0x720d_26de_83ca_e828, exi_xfer::imm_start::<false>),
        (0x801b_8d80, 3) => (0x4dd2_9bd6_283c_8df9, ret1_leave::<0x30, 0x802d_cdb8>),
        (0x801b_8d8c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<0x30>),
        (0x801b_8e50, 5) => (0xcef9_b906_e6a8_bf3a, enter::<0x30, 0x802d_cd6c>),
        (0x801b_8e64, 10) => (0x96ed_4e7f_ee07_6cfd, exi_xfer::xfer_setup),
        (0x801b_8e8c, 4) => (
            0x42e7_f174_0663_127d,
            save_irq_test_state::<30, 3, false, 0x1c>,
        ),
        (0x801b_8e9c, 3) => (0x08f1_1fab_8459_c718, test_state_bit_rel::<4, false, 0x1c>),
        (0x801b_8eb8, 3) => (0x5ef4_7595_a61e_467b, exi_xfer::store_cb_check_zero),
        (0x801b_8ef4, 14) => (0xf13e_540c_aae0_7ae4, exi_xfer::dma_start),
        (0x801b_8f2c, 3) => (0x4e7b_fbd6_28cb_fe17, ret1_leave::<0x30, 0x802d_cdb8>),
        (0x801b_8f38, 4) => (0xc36b_dfc5_aa92_96ba, finish::<0x30>),

        // EXISync, EXIProbe and EXISelect (`0x801b_8f50..0x801b_96ec`).
        (0x801b_8f50, 16) => (0xe7e3_ba91_3ac5_c6f9, exi_sync::sync_entry),
        (0x801b_8f90, 3) => (0xd372_7788_2537_c422, exi_sync::sync_poll_cr),
        (0x801b_8fa0, 4) => (
            0xc335_0baf_a60d_0833,
            save_irq_test_state::<28, 4, true, 0x1f0>,
        ),
        (0x801b_8fb0, 3) => (
            0x1852_a100_e281_4ba0,
            test_state_bit::<3, true, 0x801b_910c>,
        ),
        (0x801b_8fbc, 3) => (
            0xd9a4_aad6_ef20_4a56,
            test_state_bit::<2, true, 0x801b_9100>,
        ),
        (0x801b_8fc8, 3) => (0xe611_e710_e781_6f31, exi_sync::sync_check_len),
        (0x801b_8fd4, 6) => (0x8580_e916_42f5_2c00, exi_sync::sync_read_data),
        (0x801b_8fec, 3) => (0x4500_dabb_d248_d2e1, exi_sync::sync_check_len8),
        (0x801b_90d4, 4) => (0xa22b_d06a_114a_de0f, exi_sync::sync_unpack_setup),
        (0x801b_90e4, 7) => (0x5ad0_a039_35b9_fd25, exi_sync::sync_unpack_step),
        (0x801b_9100, 4) => (0x8c95_d313_af05_51ae, exi_sync::sync_clear_busy),
        (0x801b_9110, 2) => (
            0x87ba_0ab2_0ac8_81e3,
            cmp_u_imm::<3, 0xff, COND_NE, 0x801b_918c>,
        ),
        (0x801b_918c, 3) => (0x5a20_901d_b57b_e026, exi_sync::sync_restore_ok),
        (0x801b_919c, 3) => (
            0x05d2_edab_81b3_fec5,
            test_state_bit::<4, false, 0x801b_8f90>,
        ),
        (0x801b_91a8, 9) => (0x17d4_8c98_a9bb_3757, ret_reg_pop::<29, 32, 28>),
        (0x801b_9260, 14) => (0x57b6_8f54_6056_7b03, exi_sync::probe_entry),
        (0x801b_92a0, 2) => (0x0566_3ddd_e74e_8b2e, exi_sync::probe_disable_irq),
        (0x801b_92a8, 8) => (0x0e13_f137_cd3d_fd25, exi_sync::probe_read_cpr),
        (0x801b_92c8, 2) => (
            0x4599_d100_99c5_1d94,
            exi_sync::test_r5_bit::<0x800, 0x801b_92f8>,
        ),
        (0x801b_92f8, 2) => (
            0x1163_6ee9_7e7a_f34f,
            exi_sync::test_r5_bit::<0x1000, 0x801b_9368>,
        ),
        (0x801b_9368, 8) => (0x92a9_491c_8f00_7904, exi_sync::probe_clear_id),
        (0x801b_93b4, 2) => (0x6a1f_0228_ea19_8250, exi_sync::restore_irq_r30),
        (0x801b_93bc, 9) => (0x17d4_8c98_a9bb_3757, ret_reg_pop::<29, 32, 28>),
        (0x801b_95c0, 5) => (0x3a91_bf0b_9089_3bba, enter::<0x20, 0x802d_cd74>),
        (0x801b_95d4, 8) => (0x07e0_475d_404c_1a95, exi_sync::select_setup),
        (0x801b_95f4, 4) => (
            0x9357_0ca8_0cb5_ad89,
            save_irq_test_state::<30, 4, false, 0x54>,
        ),
        (0x801b_9604, 2) => (
            0x9739_d32d_e847_d94d,
            cmp_s_imm::<27, 2, COND_EQ, 0x801b_9658>,
        ),
        (0x801b_960c, 2) => (
            0xc74d_a9c8_c37a_b337,
            cmp_s_imm::<28, 0, COND_NE, 0x801b_9630>,
        ),
        (0x801b_9630, 3) => (
            0x5bf7_a173_daf4_d148,
            test_state_bit::<0x10, true, 0x801b_9648>,
        ),
        (0x801b_963c, 3) => (0x0785_33b6_c5e6_ee93, exi_sync::select_check_dev),
        (0x801b_9658, 18) => (0x4172_a55e_9490_9b95, exi_sync::select_apply),
        (0x801b_96c8, 2) => (0x6a23_1e28_ea1d_9abb, exi_sync::restore_irq_r30),
        (0x801b_96d0, 3) => (0x2b68_86a9_b52e_c72b, ret1_leave::<0x20, 0x802d_cdc0>),
        (0x801b_96dc, 4) => (0x14e4_0812_7a44_b65a, finish::<0x20>),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

pub(super) fn is_exi_mmio(addr: u32) -> bool {
    (EXI_MMIO_START..=EXI_MMIO_LAST_WORD).contains(&addr)
}

pub(super) fn compare_field(c: &mut Cpu, field: u32, order: Ordering) {
    let code = match order {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    let shift = 28 - 4 * field;
    c.cr = (c.cr & !(0xf << shift)) | ((code | (c.xer >> 31)) << shift);
}

pub(super) fn subfic(c: &mut Cpu, a: u32, simm: i16) -> u32 {
    let imm = simm as i32 as u32;
    let wide = u64::from(!a) + u64::from(imm) + 1;
    if wide > 0xffff_ffff {
        c.xer |= XER_CA;
    } else {
        c.xer &= !XER_CA;
    }
    wide as u32
}

pub(super) fn srawi31(c: &mut Cpu, v: u32) -> u32 {
    let neg = (v as i32) < 0;
    if neg && (v << 1) != 0 {
        c.xer |= XER_CA;
    } else {
        c.xer &= !XER_CA;
    }
    ((v as i32) >> 31) as u32
}

pub(super) fn slw(v: u32, shift: u32) -> u32 {
    let n = shift & 0x3f;
    if n > 31 {
        0
    } else {
        v << n
    }
}

pub(super) fn srw(v: u32, shift: u32) -> u32 {
    let n = shift & 0x3f;
    if n > 31 {
        0
    } else {
        v >> n
    }
}

fn cond_match<const COND: u8>(order: Ordering) -> bool {
    match COND {
        COND_EQ => order == Ordering::Equal,
        COND_NE => order != Ordering::Equal,
        COND_LT => order == Ordering::Less,
        COND_GE => order != Ordering::Less,
        COND_GT => order == Ordering::Greater,
        COND_LE => order != Ordering::Greater,
        _ => unreachable!(),
    }
}

fn cmp_s_imm<const REG: usize, const IMM: i32, const COND: u8, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let order = (c.gpr[REG] as i32).cmp(&IMM);
    branch(c, order, cond_match::<COND>(order), TARGET, 8)
}

fn cmp_s_imm_rel<const REG: usize, const IMM: i32, const COND: u8, const REL: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let order = (c.gpr[REG] as i32).cmp(&IMM);
    branch(c, order, cond_match::<COND>(order), c.pc + REL, 8)
}

fn cmp_u_imm<const REG: usize, const IMM: u32, const COND: u8, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let order = c.gpr[REG].cmp(&IMM);
    branch(c, order, cond_match::<COND>(order), TARGET, 8)
}

fn result_rel<const ZERO: bool, const REL: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, c.pc + REL, 8)
}

fn ret_reg_pop<const SRC: usize, const SIZE: u32, const FIRST: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    m.ram(c.gpr[1], SIZE as usize + 8)?;
    let ret = c.gpr[SRC];
    let next = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = ret;
    Some(next)
}

fn ret1_leave<const SIZE: u32, const LOAD: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(SIZE);
    call(c, LOAD, c.pc + 12)
}

fn save_irq_test_state<const DST: usize, const MASK: u32, const ZERO: bool, const REL: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let bit = word(m, c.gpr[31].wrapping_add(0xc))? & MASK;
    c.gpr[DST] = c.gpr[3];
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), (bit == 0) == ZERO, c.pc + REL, 16)
}

fn test_state_bit<const MASK: u32, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let bit = word(m, c.gpr[31].wrapping_add(0xc))? & MASK;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), (bit == 0) == ZERO, TARGET, 12)
}

fn test_state_bit_rel<const MASK: u32, const ZERO: bool, const REL: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let bit = word(m, c.gpr[31].wrapping_add(0xc))? & MASK;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), (bit == 0) == ZERO, c.pc + REL, 12)
}
