//! Checked E1 EXI, Serial Interface (SI) and DB blocks (`0x801b_96f0..0x801f_0000`):
//! `EXIDeselect`, `EXIInit`, `EXILock`, `EXIUnlock`, `EXIGetID`, SI transfer
//! completion and interrupts, `SIInit`, `__SITransfer`, `SISetXY`, `SITransfer`,
//! `SIGetTypeAsync`, `SISetSamplingRate`, `DBIsDebuggerPresent` and `DBPrintf`.

use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, fingerprint, pop, push, put, result, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

mod exi;
mod si_irq;
mod si_poll;
mod si_transfer;
#[cfg(test)]
mod tests;

pub(super) const EXI_BASE: u32 = 0xcd00_6800;
pub(super) const SI_BASE: u32 = 0xcd00_6400;
pub(super) const VI_DTV: u32 = 0xcc00_206c;
pub(super) const EXI_CTRL: u32 = 0x8038_f710;
pub(super) const SI_CTRL: u32 = 0x8033_ff90;
pub(super) const SI_TYPE: u32 = 0x8033_ffa8;
pub(super) const SI_PACKET: u32 = 0x8038_f7d0;
pub(super) const DISABLE_IRQ: u32 = 0x801b_1140;
pub(super) const RESTORE_IRQ: u32 = 0x801b_1180;
pub(super) const SET_IRQ_HANDLER: u32 = 0x801b_11b0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // EXI deselect, init, lock, unlock and ID probe (`0x801b_96f0..0x801b_a328`).
        (0x801b_96f0, 13) => (0x06e6_1405_eaae_84dd, exi::channel_entry),
        (0x801b_9724, 4) => (
            0x9ef5_791a_0542_f5e8,
            exi::check_state_bit::<29, 31, 4, false, 0x801b_9740>,
        ),
        (0x801b_9740, 12) => (0x9574_7f40_7e7e_62d8, exi::deselect_mmio),
        (0x801b_9798, 2) => (0x7a6a_2142_751b_9238, call_reg::<29, RESTORE_IRQ>),
        (0x801b_97a0, 2) => (
            0x0df5_3b6b_72a6_28ac,
            cmp_reg_imm::<28, 2, true, 0x801b_97c8>,
        ),
        (0x801b_97a8, 2) => (0xc787_0ebd_73c1_7de4, exi::deselect_check_ext),
        (0x801b_97c8, 9) => (0xe9f1_cfec_5fa5_8491, ret_one_pop::<32, 28>),
        (0x801b_9ba0, 12) => (0x2a95_c937_0e6a_da0c, exi::init_entry),
        (0x801b_9bd0, 4) => (0xc6e6_1240_846b_45f6, exi::init_poll_chan::<0x6820>),
        (0x801b_9be0, 4) => (0x957f_04ba_64e5_65d2, exi::init_poll_chan::<0x6834>),
        (0x801b_9bf0, 3) => (0x30db_8167_a7be_4ef0, exi::init_mask_irqs),
        (0x801b_9bfc, 11) => (0xb108_8b5d_cdf9_360c, exi::init_reset_and_irq9),
        (0x801b_9c28, 4) => (
            0x4743_1094_9377_959e,
            exi::init_set_irq_hi::<10, 30, -26448>,
        ),
        (0x801b_9c38, 4) => (
            0xf134_3e62_9f8a_4df4,
            exi::init_set_irq_hi::<11, 31, -25904>,
        ),
        (0x801b_9c48, 3) => (0x9c9c_d534_874e_5e1d, exi::init_set_irq::<12, 29, -26640>),
        (0x801b_9c54, 3) => (0x3d45_9fc9_c90e_5c44, exi::init_set_irq::<13, 30, -26448>),
        (0x801b_9c60, 3) => (0x1777_1219_4c82_03dc, exi::init_set_irq::<14, 31, -25904>),
        (0x801b_9c6c, 3) => (0x06de_b86b_6ce4_3778, exi::init_set_irq::<15, 29, -26640>),
        (0x801b_9c78, 3) => (0x4353_ddbd_2202_6483, exi::init_set_irq::<16, 30, -26448>),
        (0x801b_9c84, 4) => (0x5ef0_6301_fef0_ce90, exi::init_get_id_sda),
        (0x801b_9c94, 3) => (
            0xe7dd_c12b_8ec2_535e,
            exi::check_sda_zero::<0x5048, 0x801b_9cd0>,
        ),
        (0x801b_9cd0, 4) => (0xe783_6f67_1f0b_eabf, exi::init_get_id_stack::<0>),
        (0x801b_9ce0, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801b_9d08>),
        (0x801b_9d08, 4) => (0x853e_f9ec_788e_4260, exi::init_get_id_stack::<1>),
        (0x801b_9d18, 2) => (0xd772_d8b6_4e46_a833, result::<true, 0x801b_9d3c>),
        (0x801b_9d3c, 2) => (0x19ed_a8fa_505c_6621, call_sda::<0x6128, 0x801a_b1c0>),
        (0x801b_9d44, 8) => (0x818d_11dc_a5cb_1f9a, pop::<32, 28>),
        (0x801b_9d70, 5) => (0x3a41_5f0b_9045_f472, enter::<32, 0x802d_cd74>),
        (0x801b_9d84, 8) => (0xb379_0cc3_8b5f_036f, exi::lock_disable),
        (0x801b_9da4, 4) => (
            0x0173_0710_a730_0a6b,
            exi::check_state_bit::<29, 30, 0x10, true, 0x801b_9e2c>,
        ),
        (0x801b_9e2c, 7) => (0x93e2_c507_3130_53fb, exi::lock_acquire),
        (0x801b_9e48, 2) => (0x7a47_7542_74fd_878e, call_reg::<29, RESTORE_IRQ>),
        (0x801b_9e50, 3) => (0x2bbd_2aa9_b576_6ad6, leave_imm::<1, 32, 0x802d_cdc0>),
        (0x801b_9e5c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801b_9e70, 13) => (0x06cb_2405_ea97_d855, exi::channel_entry),
        (0x801b_9ea4, 4) => (
            0x644e_c281_abda_2340,
            exi::check_state_bit::<30, 31, 0x10, false, 0x801b_9ec0>,
        ),
        (0x801b_9ec0, 6) => (0x6a88_3b16_d123_f8ad, exi::unlock_clear::<28, 31>),
        (0x801b_9ed8, 3) => (
            0x3866_0cf6_e3aa_563a,
            exi::unlock_check_items::<31, 0x801b_9f1c>,
        ),
        (0x801b_9f1c, 2) => (0x6a3e_4228_ea34_9f9f, call_reg::<30, RESTORE_IRQ>),
        (0x801b_9f24, 9) => (0xe9f1_cfec_5fa5_8491, ret_one_pop::<32, 28>),
        (0x801b_9f80, 5) => (0x1767_6213_a40e_2084, enter::<64, 0x802d_cd64>),
        (0x801b_9f94, 9) => (0xb250_a9c4_9b05_3d9a, exi::get_id_setup),
        (0x801b_9fb8, 2) => (0x5088_1ac2_e81e_be75, exi::get_id_check_dev2),
        (0x801b_9fc0, 3) => (
            0x6427_ae7d_0274_9c44,
            exi::check_sda_zero::<0x4ef8, 0x801b_9fd8>,
        ),
        (0x801b_9fd8, 2) => (0x64d2_1cd7_e1a0_2166, cmp_ge_imm::<3, 2, 0x801b_a0c4>),
        (0x801b_9fe0, 2) => (
            0xf5e9_8946_3200_6f1f,
            cmp_reg_imm::<4, 0, false, 0x801b_a0c4>,
        ),
        (0x801b_9fe8, 2) => (0x2b0a_0700_fd0a_c20b, call_reg::<25, 0x801b_9260>),
        (0x801b_9ff0, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801b_a000>),
        (0x801b_9ff8, 2) => (0x057b_6a72_71e9_d23a, ret_imm_jump::<0, 0x801b_a310>),
        (0x801b_a0c8, 6) => (0x76ef_24f5_e3b0_c40a, exi::get_id_locked),
        (0x801b_a0e0, 2) => (
            0xa089_8886_0424_cdc9,
            cmp_reg_imm::<26, 0, false, 0x801b_a0ec>,
        ),
        (0x801b_a0ec, 3) => (0x9129_921b_5f69_1a0a, exi::get_id_check_cache),
        (0x801b_a104, 3) => (0x95d7_ad61_5b57_f368, exi::get_id_err_branch::<0x801b_a238>),
        (0x801b_a110, 4) => (0xc791_31c2_076a_5351, exi::get_id_select),
        (0x801b_a120, 3) => (0x95da_7f61_5b59_db15, exi::get_id_err_branch::<0x801b_a1b8>),
        (0x801b_a12c, 8) => (0x429f_b353_2393_b421, exi::get_id_send_cmd),
        (0x801b_a14c, 5) => (0x5ce0_92c3_4c85_e625, exi::get_id_acc_call::<0x801b_8f50>),
        (0x801b_a160, 9) => (0xd29f_901d_a0e0_3711, exi::get_id_recv),
        (0x801b_a184, 5) => (0x5ce0_5ac3_4c85_86fd, exi::get_id_acc_call::<0x801b_8f50>),
        (0x801b_a198, 5) => (0x5d31_46c3_4cc9_bc29, exi::get_id_acc_call::<0x801b_96f0>),
        (0x801b_a1ac, 4) => (0x6043_4ff3_5deb_0eda, exi::get_id_acc_disable),
        (0x801b_a1bc, 4) => (
            0x59e2_80f7_9573_1781,
            exi::check_state_bit::<23, 29, 0x10, false, 0x801b_a1d4>,
        ),
        (0x801b_a1d4, 6) => (0x718a_4ce8_7826_805e, exi::unlock_clear::<25, 29>),
        (0x801b_a1ec, 3) => (
            0x56da_d959_114a_bfec,
            exi::unlock_check_items::<29, 0x801b_a230>,
        ),
        (0x801b_a230, 2) => (0xa67d_3ffa_8166_e7df, call_reg::<23, RESTORE_IRQ>),
        (0x801b_a238, 2) => (0x4efc_eadd_5cd8_7402, call_reg::<28, RESTORE_IRQ>),
        (0x801b_a240, 2) => (0xe74f_8f95_1ea8_ff2c, cmp_ge_imm::<25, 2, 0x801b_a308>),
        (0x801b_a248, 2) => (
            0xa089_1c86_0424_1645,
            cmp_reg_imm::<26, 0, false, 0x801b_a308>,
        ),
        (0x801b_a308, 4) => (0x7e9f_d0cd_b2b0_e8fd, exi::get_id_return),
        (0x801b_a310, 2) => (0x0954_8615_f9ee_4798, leave::<64, 0x802d_cdb0>),
        (0x801b_a318, 4) => (0x5d54_2790_333b_3dda, finish::<64>),

        // SI completion, interrupt handler and init (`0x801b_a800..0x801b_afac`).
        (0x801b_a800, 16) => (0x14d5_0cf8_9f7e_decd, si_irq::complete_entry),
        (0x801b_a844, 13) => (0x9976_8c48_e530_1d63, si_irq::complete_store_time),
        (0x801b_a924, 5) => (0x3b52_73b2_3a24_800f, si_irq::complete_rem_bytes),
        (0x801b_a938, 6) => (0x50a6_7c82_398d_3a8d, si_irq::complete_load_tail),
        (0x801b_a950, 3) => (0x3ab6_5a4e_fe60_5eb9, si_irq::complete_check_len8),
        (0x801b_aa14, 4) => (0xb553_42af_e204_800b, si_irq::complete_tail_setup),
        (0x801b_aa24, 7) => (0xe539_5a78_104a_20f5, si_irq::complete_tail_step),
        (0x801b_aa40, 4) => (0x63e7_5e7d_a14e_d99d, si_irq::complete_check_comerr),
        (0x801b_aa50, 8) => (0xef0e_8dbc_3698_6ac3, si_irq::complete_extract_err),
        (0x801b_aa70, 6) => (0xe547_e139_2154_bef5, si_irq::complete_check_type),
        (0x801b_aa90, 2) => (
            0x99fc_2f29_e19f_49b6,
            cmp_reg_imm::<31, 0, false, 0x801b_aac8>,
        ),
        (0x801b_aac8, 11) => (0x0ec4_e3e6_43c5_c98b, si_irq::complete_return),
        (0x801b_ab00, 5) => (0x2972_3c2d_117d_596b, enter::<80, 0x802d_cd4c>),
        (0x801b_ab14, 10) => (0x0ddb_2a0e_c165_0fa0, si_irq::handler_read_csr),
        (0x801b_ab3c, 3) => (0x9469_4710_a39f_1544, si_irq::handler_complete),
        (0x801b_ab48, 19) => (0x9501_c035_0f45_c7bc, si_irq::handler_scan_init),
        (0x801b_ab68, 11) => (0xa0ae_04ff_2c2e_1d9c, si_irq::handler_scan_step),
        (0x801b_ab98, 9) => (0xf1f2_350b_b15b_5cc6, si_irq::handler_compare_time),
        (0x801b_abbc, 7) => (0xe2a0_24b0_ec1b_82d0, si_irq::handler_start_next),
        (0x801b_abd8, 2) => (0xd772_e4b6_4e46_bc97, result::<true, 0x801b_ac08>),
        (0x801b_abe0, 4) => (0x817e_ce60_5be6_9361, si_irq::handler_cancel_alarm),
        (0x801b_abf0, 3) => (0x1d72_feab_00aa_a244, si_irq::handler_clear_slot),
        (0x801b_abfc, 3) => (0xf29a_03ef_6fa2_07db, si_irq::handler_scan_next),
        (0x801b_ac08, 2) => (
            0x8ddd_f367_36b8_ab9a,
            cmp_reg_imm::<24, 0, true, 0x801b_ac28>,
        ),
        (0x801b_ac10, 6) => (0x7104_4227_46a0_e641, si_irq::handler_callback),
        (0x801b_ac28, 14) => (0x8b84_3ca3_cd99_d8e1, si_irq::handler_clear_status),
        (0x801b_acdc, 4) => (0x7af5_f5a3_9a27_2da8, si_irq::handler_check_rdst),
        (0x801b_aed4, 2) => (0x5181_0b99_dd54_71f8, leave::<80, 0x802d_cd98>),
        (0x801b_aedc, 4) => (0x80c8_f543_e281_6d7a, finish::<80>),
        (0x801b_aef0, 6) => (0xe261_07df_fd0e_925a, si_irq::init_entry),
        (0x801b_af08, 2) => (0xd364_2f25_9bc4_39ff, call_sda::<0x6120, 0x801a_b1c0>),
        (0x801b_af10, 13) => (0x74ae_0e48_7ab0_4976, si_irq::init_reset_tables),
        (0x801b_af44, 4) => (0x483b_a710_11f2_621a, si_irq::init_wait_tstart),
        (0x801b_af54, 7) => (0x498c_48e0_b1fd_c7f5, si_irq::init_install_irq),
        (0x801b_af70, 2) => (0x40ed_0a67_ccfa_dc52, call_imm::<2048, 0x801b_1590>),
        (0x801b_af78, 2) => (0x056d_bb72_71de_1e81, call_imm::<0, 0x801b_b680>),
        (0x801b_af80, 2) => (0xfb79_fa1c_d9bf_1f63, call_imm::<1, 0x801b_b680>),
        (0x801b_af88, 2) => (0xebb0_99a2_da92_8eb2, call_imm::<2, 0x801b_b680>),
        (0x801b_af90, 2) => (0xe1b9_cc4d_4271_4559, call_imm::<3, 0x801b_b680>),
        (0x801b_af98, 6) => (0x9d0d_5a1a_bc95_e387, si_irq::init_finish),

        // SI transfer, poll XY and type callbacks (`0x801b_afb0..0x801b_b670`).
        (0x801b_afb0, 5) => (0x3aeb_270b_90d6_1548, enter::<32, 0x802d_cd70>),
        (0x801b_afc4, 7) => (0xd4f7_4f5a_e939_68cb, si_transfer::raw_save_args),
        (0x801b_afe0, 4) => (0x376e_9e42_4a4d_a4f2, si_transfer::raw_check_busy),
        (0x801b_aff4, 2) => (0x0574_5a72_71e3_985c, ret_imm_jump::<0, 0x801b_b148>),
        (0x801b_affc, 16) => (0xc8e6_f31a_6ddd_b521, si_transfer::raw_prepare),
        (0x801b_b03c, 3) => (0xd5aa_a0a5_7c6b_bb2d, si_transfer::raw_check_words8),
        (0x801b_b0b4, 9) => (0xefcf_ef2f_ae58_f86f, si_transfer::raw_copy_setup),
        (0x801b_b0d8, 5) => (0x3729_5e4c_69a1_5ad0, si_transfer::raw_copy_step),
        (0x801b_b0ec, 22) => (0xd480_272c_1646_c431, si_transfer::raw_start_csr),
        (0x801b_b144, 3) => (0x2bf7_2aa9_b5a7_e31d, leave_imm::<1, 32, 0x802d_cdbc>),
        (0x801b_b148, 2) => (0x47e1_ee26_fc44_4b26, leave::<32, 0x802d_cdbc>),
        (0x801b_b150, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801b_b160, 8) => (0xe8ae_62af_b4f1_de98, si_transfer::set_xy_entry),
        (0x801b_b180, 9) => (0x47d4_eede_f2c1_7e4c, si_transfer::set_xy_write),
        (0x801b_b1a4, 6) => (0xf5bc_5a1d_146c_bc8b, si_transfer::set_xy_return),
        (0x801b_b250, 5) => (0x1735_3a13_a3e4_35f3, enter::<64, 0x802d_cd5c>),
        (0x801b_b264, 14) => (0x24be_e5f5_5a92_b7d3, si_transfer::transfer_save_args),
        (0x801b_b29c, 4) => (0xdf1b_3330_d028_ddfb, si_transfer::transfer_check_slot),
        (0x801b_b2ac, 4) => (0x08fd_c0c3_4cac_dc91, si_transfer::transfer_check_chan),
        (0x801b_b2d0, 3) => (0x1c2b_0bd7_1049_6ffb, si_transfer::transfer_check_delay),
        (0x801b_b2e8, 14) => (0xfb53_20de_67a3_5947, si_transfer::transfer_compare_fire),
        (0x801b_b344, 7) => (0xb9e3_60d3_483e_8f18, si_transfer::transfer_dispatch),
        (0x801b_b360, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x801b_b378>),
        (0x801b_b368, 2) => (0x69a8_6e28_e9b5_136f, call_reg::<30, RESTORE_IRQ>),
        (0x801b_b370, 2) => (0xfb73_391c_d9b9_6bc2, ret_imm_jump::<1, 0x801b_b3a4>),
        (0x801b_b378, 10) => (0x0f15_a01c_7a0c_5309, si_transfer::transfer_queue_packet),
        (0x801b_b3a0, 3) => (0xc1da_0bf9_5f9a_6ddf, leave_imm::<1, 64, 0x802d_cda8>),
        (0x801b_b3a4, 2) => (0x098b_7215_fa1d_680c, leave::<64, 0x802d_cda8>),
        (0x801b_b3ac, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x801b_b3c0, 5) => (0x3af7_af0b_90df_d3bc, enter::<32, 0x802d_cd70>),
        (0x801b_b3d4, 12) => (0x2578_5d02_a4fd_8893, si_transfer::type_cb_entry),
        (0x801b_b404, 14) => (0x19b2_6dad_c9f9_942d, si_transfer::type_cb_record),
        (0x801b_b45c, 3) => (0x6222_f33b_3ee7_eeed, si_transfer::type_cb_notify),
        (0x801b_b468, 9) => (0xa7d0_8dbe_d827_37e7, si_transfer::type_cb_loop_init),
        (0x801b_b480, 3) => (0x8326_c59e_b1b8_24a5, si_transfer::type_cb_loop_load),
        (0x801b_b4a0, 4) => (0xb8f5_04f8_aabd_cbfe, si_transfer::type_cb_loop_next),
        (0x801b_b65c, 2) => (0x4800_1a26_fc5d_9379, leave::<32, 0x802d_cdbc>),
        (0x801b_b664, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),

        // SI type probing, sampling rate and DB helpers (`0x801b_b680..0x801b_ba30`).
        (0x801b_b680, 5) => (0x3afb_5b0b_90e3_2dd7, enter::<32, 0x802d_cd74>),
        (0x801b_b694, 2) => (0x2d18_7822_25f5_cc24, si_poll::get_type_disable),
        (0x801b_b69c, 11) => (0x7088_4b47_4b13_1dc6, si_poll::get_type_setup),
        (0x801b_b6c8, 11) => (0x671c_7c5d_d6c2_eb3a, si_poll::get_type_elapsed),
        (0x801b_b724, 16) => (0x57b8_1779_71b5_6bed, si_poll::get_type_check_50ms),
        (0x801b_b764, 2) => (0xae49_7a15_d063_4b82, si_poll::get_type_check_err),
        (0x801b_b77c, 9) => (0xf0bc_768d_1cd3_782e, si_poll::get_type_check_75ms),
        (0x801b_b7a0, 3) => (0xb2b6_4c93_b08c_e8fb, si_poll::get_type_mark_no_resp),
        (0x801b_b7bc, 21) => (0x7fed_02d3_94bb_bcb3, si_poll::get_type_start_xfer),
        (0x801b_b810, 2) => (0x79fc_9942_74bd_d940, call_reg::<29, RESTORE_IRQ>),
        (0x801b_b818, 3) => (0x71f3_1fd6_9108_35ae, si_poll::get_type_leave),
        (0x801b_b824, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801b_b840, 11) => (0x3447_3e36_2131_cd4b, si_poll::set_rate_entry),
        (0x801b_b874, 3) => (0x6cc6_8e93_e074_0de5, si_poll::set_rate_store_and_tv),
        (0x801b_b880, 2) => (0xd772_d8b6_4e46_a833, result::<true, 0x801b_b8a4>),
        (0x801b_b8a4, 2) => (0x1dce_ac5f_3fd5_bb80, si_poll::set_rate_select_ntsc),
        (0x801b_b8c8, 10) => (0x4958_b9e9_4849_6f3d, si_poll::set_rate_apply_xy),
        (0x801b_b8f0, 2) => (0x69bd_4a28_e9c7_324d, call_reg::<30, RESTORE_IRQ>),
        (0x801b_b8f8, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801b_b920, 2) => (0xa99d_f8a4_71fa_25ba, si_poll::refresh_rate),
        (0x801b_b9c0, 6) => (0xec07_041b_9e67_6f63, si_poll::db_check_flag),
        (0x801b_b9e0, 2) => (0xd2e9_d9ea_c619_a66b, si_poll::db_printf_entry),
        (0x801b_ba08, 10) => (0xd20d_8c12_b34e_76f9, si_poll::db_printf_finish),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

#[inline]
pub(super) const fn mask(mb: u32, me: u32) -> u32 {
    let a = u32::MAX >> mb;
    let b = u32::MAX << (31 - me);
    if mb <= me {
        a & b
    } else {
        a | b
    }
}

#[inline]
pub(super) const fn rlwimi(ra: u32, rs: u32, sh: u32, mb: u32, me: u32) -> u32 {
    let m = mask(mb, me);
    (rs.rotate_left(sh) & m) | (ra & !m)
}

#[inline]
pub(super) const fn add3(a: u32, b: u32, carry: u32) -> (u32, bool) {
    let wide = a as u64 + b as u64 + carry as u64;
    (wide as u32, wide > 0xffff_ffff)
}

#[inline]
pub(super) fn set_ca(c: &mut Cpu, ca: bool) {
    c.xer = if ca { c.xer | XER_CA } else { c.xer & !XER_CA };
}

#[inline]
pub(super) const fn srw(rs: u32, rb: u32) -> u32 {
    let n = rb & 0x3f;
    if n > 31 {
        0
    } else {
        rs >> n
    }
}

#[inline]
pub(super) const fn slw(rs: u32, rb: u32) -> u32 {
    let n = rb & 0x3f;
    if n > 31 {
        0
    } else {
        rs << n
    }
}

#[inline]
pub(super) const fn sraw_calc(rs: u32, n: u32) -> (u32, bool) {
    let n = n & 0x3f;
    let neg = (rs as i32) < 0;
    if n > 31 {
        (if neg { u32::MAX } else { 0 }, neg)
    } else if n == 0 {
        (rs, false)
    } else {
        (((rs as i32) >> n) as u32, neg && (rs << (32 - n)) != 0)
    }
}

#[inline]
pub(super) fn is_exi(addr: u32) -> bool {
    (EXI_BASE..EXI_BASE + 0x40).contains(&addr)
}

#[inline]
pub(super) fn is_si(addr: u32) -> bool {
    (SI_BASE..SI_BASE + 0x100).contains(&addr)
}

pub(super) fn call_reg<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, TARGET, c.pc + 8)
}

pub(super) fn call_imm<const VAL: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VAL;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn call_sda<const OFF: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(OFF))?;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn cmp_reg_imm<const REG: usize, const IMM: i32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&IMM), (v == IMM) == EQ, TARGET, 8)
}

pub(super) fn cmp_ge_imm<const REG: usize, const IMM: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&IMM), v >= IMM, TARGET, 8)
}

pub(super) fn ret_imm_jump<const VAL: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = VAL;
    Some(TARGET)
}

pub(super) fn leave_imm<const VAL: u32, const SIZE: u32, const LOAD: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = VAL;
    c.gpr[11] = c.gpr[1].wrapping_add(SIZE);
    call(c, LOAD, c.pc + 12)
}

pub(super) fn ret_one_pop<const SIZE: u32, const FIRST: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    m.ram(c.gpr[1], SIZE as usize + 8)?;
    c.gpr[3] = 1;
    pop::<SIZE, FIRST>(c, m)
}
