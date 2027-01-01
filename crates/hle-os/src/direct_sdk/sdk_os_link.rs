//! Checked E1 OS link, message queue, memory protection, mutex, shutdown and
//! SRAM blocks (`0x801b_1c30..0x801b_4310`).

use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, fingerprint, pop, push, result, store, word, Cpu, Mem, Native};

mod link;
mod memory_mutex;
mod message;
mod reset_sram;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // OSLink / Link / __OSModuleInit (`0x801b_1c30..0x801b_2390`, 42 blocks).
        (0x801b_1c30, 15) => (0xe63c_2c10_f410_a399, link::enter_link),
        (0x801b_1c6c, 2) => (0x4751_464f_d9af_678c, link::check_ver_lt2),
        (0x801b_1c74, 3) => (0xd540_99d7_788c_25d4, link::load_align::<0x40, 0x801b_1c90>),
        (0x801b_1c80, 4) => (
            0xcf45_a690_428a_9d83,
            link::check_align::<3, false, 0x801b_1cac>,
        ),
        (0x801b_1c90, 3) => (0xbbb2_2fc1_5808_baa8, link::load_align::<0x44, 0x801b_1cb4>),
        (0x801b_1c9c, 4) => (
            0xdf3f_b06e_8257_1497,
            link::check_align::<4, true, 0x801b_1cb4>,
        ),
        (0x801b_1cb4, 4) => (0xfb24_c5c8_02a9_3d72, link::load_tail),
        (0x801b_1cc4, 2) => (0x70e0_9107_44e3_5316, link::store_head),
        (0x801b_1cd0, 17) => (0xd07e_d46d_7f46_9c2c, link::reloc_header),
        (0x801b_1d14, 6) => (0x399a_f695_fb66_d564, link::reloc_v3_and_init),
        (0x801b_1d30, 5) => (0x60b9_38d1_cf27_c924, link::section_check_offset),
        (0x801b_1d44, 3) => (0x4c59_a656_9ec8_1eee, link::section_add_base),
        (0x801b_1d50, 3) => (0x829a_6a15_ddec_d617, link::section_check_size),
        (0x801b_1d5c, 7) => (0x4a4c_bfa1_6d93_723f, link::section_next::<true, true>),
        (0x801b_1d64, 5) => (0x875e_bd12_c1eb_a382, link::section_next::<false, true>),
        (0x801b_1d6c, 3) => (0x311a_d063_8fea_9064, link::section_next::<false, false>),
        (0x801b_1d78, 2) => (0x58fc_1a5a_69da_b198, link::imp_loop_init),
        (0x801b_1d80, 9) => (0x3ae8_d7a4_bd88_032f, link::imp_reloc::<true>),
        (0x801b_1d90, 5) => (0xdf3b_fc36_04e1_ce8a, link::imp_reloc::<false>),
        (0x801b_1da4, 3) => (0xd3b4_f08d_ad82_cf5b, link::check_prolog),
        (0x801b_1db0, 10) => (
            0x2519_51c2_3586_8efb,
            link::reloc_entry_next::<0x34, 0x31, 0x801b_1df4>,
        ),
        (0x801b_1dd8, 10) => (
            0x8b1d_2d9c_7779_b24e,
            link::reloc_entry_next::<0x38, 0x32, 0x801b_1e1c>,
        ),
        (0x801b_1e00, 11) => (0x8aff_eb2c_5aca_4d79, link::reloc_unresolved),
        (0x801b_1e2c, 6) => (0xd02f_0661_e574_1c19, link::reloc_name_and_self),
        (0x801b_1e44, 3) => (0x8a40_44cc_4f16_f677, link::load_head_iter),
        (0x801b_1e50, 3) => (0x0e1e_e4fc_8a09_28ea, link::reloc_other),
        (0x801b_1e5c, 2) => (0x1896_812b_04b2_9ffa, link::check_self_iter),
        (0x801b_1e70, 3) => (0x4e99_d4fc_d2f8_a717, link::reloc_iter::<true>),
        (0x801b_1e74, 2) => (0xc3eb_c7c8_c09b_a608, link::reloc_iter::<false>),
        (0x801b_1e7c, 2) => (0x1750_8732_2434_5ae3, cmp_reg_zero::<31, true, 0x801b_1edc>),
        (0x801b_1e84, 10) => (0x79cd_d943_40c5_75e7, link::imp_trim_init),
        (0x801b_1eac, 4) => (0xb6e0_3d0c_18a8_06b0, link::imp_scan_id::<16>),
        (0x801b_1eb0, 3) => (0xcb91_771d_3f86_9aa0, link::imp_scan_id::<12>),
        (0x801b_1ebc, 3) => (0x6694_8e10_662c_ecd5, link::imp_match_id),
        (0x801b_1ec8, 3) => (0xed96_857a_296b_8fe6, link::imp_store_size),
        (0x801b_1ed4, 2) => (0x4ce1_a202_265f_ec23, link::imp_scan_next),
        (0x801b_1edc, 4) => (0xac8d_b9c1_ca60_1a37, link::zero_bss),
        (0x801b_1eec, 2) => (0x7c11_f542_7682_d46f, call_reg::<29, 0x801b_1910>),
        (0x801b_1ef4, 9) => (0x6c70_f82a_0e37_ae31, ret_one_pop28),
        (0x801b_1f30, 3) => (0xc7a5_8976_2dfa_860f, link::os_link_check_ver),
        (0x801b_1f3c, 2) => (0x96db_7400_86f4_9c98, link::os_link_tail),
        (0x801b_2370, 6) => (0xe3f5_06a1_7c21_aa22, link::module_init),

        // OSInitMessageQueue / OSSendMessage / OSReceiveMessage / mem sizes (`0x801b_2390..0x801b_25e0`, 25 blocks).
        (0x801b_2390, 10) => (0x95ef_9c6c_348a_71e1, message::init_enter),
        (0x801b_23b8, 2) => (0x4526_67e7_fdcd_ad5a, call_add::<29, 8, 0x801b_4b20>),
        (0x801b_23c0, 12) => (0x697a_5768_5967_4bb6, message::init_finish),
        (0x801b_23f0, 11) => (0x3ed4_fd42_dd23_ed3b, message::send_enter),
        (0x801b_241c, 3) => (
            0xa83c_4507_0023_26df,
            message::save_irq_mask_flag::<30, 31, 0x801b_2448>,
        ),
        (0x801b_2428, 2) => (
            0x99fc_0f29_e19f_1356,
            cmp_reg_zero::<31, false, 0x801b_2440>,
        ),
        (0x801b_2430, 2) => (0x68a2_6628_e8d6_272c, call_reg::<30, 0x801b_1180>),
        (0x801b_2438, 2) => (0x0578_2472_71e7_2571, message::send_full_ret0),
        (0x801b_2448, 4) => (0x234a_c0fd_8ae3_bf47, message::send_check_space),
        (0x801b_2458, 13) => (0x4def_c559_c7bd_4fcc, message::send_enqueue),
        (0x801b_248c, 2) => (0x689e_d628_e8d2_fca5, call_reg::<30, 0x801b_1180>),
        (0x801b_2494, 9) => (0x6c70_f82a_0e37_ae31, ret_one_pop28),
        (0x801b_2498, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801b_24c0, 11) => (0xdc32_506a_8602_c3f7, message::recv_enter),
        (0x801b_24ec, 3) => (
            0x5228_25f3_2881_a039,
            message::save_irq_mask_flag::<29, 30, 0x801b_2518>,
        ),
        (0x801b_24f8, 2) => (
            0x61f8_6689_1894_6751,
            cmp_reg_zero::<30, false, 0x801b_2510>,
        ),
        (0x801b_2510, 2) => (0xbd1e_34a8_3f3c_d5a0, call_add::<31, 8, 0x801b_5c90>),
        (0x801b_2518, 3) => (
            0x6dc1_8972_7c46_0dbc,
            load_cmp_zero::<31, 0x1c, true, 0x801b_24f8>,
        ),
        (0x801b_2524, 2) => (0x49f8_e1c0_80e4_e3ba, cmp_reg_zero::<28, true, 0x801b_2540>),
        (0x801b_252c, 17) => (0xff95_167d_d725_39e2, message::recv_dequeue),
        (0x801b_2570, 2) => (0x7bd4_dd42_764e_fd89, call_reg::<29, 0x801b_1180>),
        (0x801b_2578, 9) => (0x6c70_f82a_0e37_ae31, ret_one_pop28),
        (0x801b_25b0, 3) => (0xc175_97ef_911d_5f97, message::load_low_word::<0x3118>),
        (0x801b_25c0, 3) => (0x8ee4_eb02_ea32_3e43, message::load_low_word::<0x3104>),
        (0x801b_25d0, 3) => (0xf15c_c907_52e7_a2eb, message::load_low_word::<0x311c>),

        // RealMode / __OSInitMemoryProtection / Mutex / Cond (`0x801b_2bc0..0x801b_3230`, 45 blocks).
        (0x801b_2bc0, 6) => (0xea9f_c106_b647_bb4f, memory_mutex::real_mode),
        (0x801b_2be0, 11) => (0x14d2_5683_ce0b_62f9, memory_mutex::config_mem_enter),
        (0x801b_2c30, 3) => (
            0x6ce2_95e1_6a6f_3633,
            memory_mutex::cmpl_lis_gt::<31, 0x0180_0000, 0x801b_2c48>,
        ),
        (0x801b_2c3c, 3) => (
            0x7926_6750_4777_8270,
            call_imm32::<0x801b_2740, 0x801b_2bc0, 12>,
        ),
        (0x801b_2c48, 6) => (0x826f_66b0_7d7c_5c2b, memory_mutex::check_mem2_size),
        (0x801b_2c60, 3) => (
            0x63cd_ddcb_a1e6_aec1,
            memory_mutex::cmpl_lis_gt::<3, 0x9340_0000, 0x801b_2c7c>,
        ),
        (0x801b_2c6c, 3) => (
            0x2a83_0c8a_0a11_4d20,
            call_imm32::<0x801b_27c0, 0x801b_2bc0, 12>,
        ),
        (0x801b_2cdc, 3) => (0x2364_901d_b614_161d, memory_mutex::check_magic),
        (0x801b_2ce8, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801b_2d50, 8) => (0x0332_8cb0_ba4d_1d03, memory_mutex::mem_prot_enter),
        (0x801b_2d74, 8) => (0xc248_ef53_931d_72bf, memory_mutex::mem_prot_hw),
        (0x801b_2d94, 4) => (
            0x976f_22a6_3278_eb01,
            memory_mutex::set_mem_handler::<true, 0>,
        ),
        (0x801b_2da4, 3) => (
            0x5d2c_1364_6679_d448,
            memory_mutex::set_mem_handler::<false, 1>,
        ),
        (0x801b_2db0, 3) => (
            0xa215_fe79_f49d_7636,
            memory_mutex::set_mem_handler::<false, 2>,
        ),
        (0x801b_2dbc, 3) => (
            0xe5b6_8d42_c391_d57d,
            memory_mutex::set_mem_handler::<false, 3>,
        ),
        (0x801b_2dc8, 3) => (
            0xef09_d125_ebf6_a6f4,
            memory_mutex::set_mem_handler::<false, 4>,
        ),
        (0x801b_2dd4, 3) => (
            0x4c08_35d5_4935_62d8,
            call_imm32::<0x8033_3ae8, 0x801b_32d0, 12>,
        ),
        (0x801b_2de0, 3) => (
            0x3f0b_e886_9772_ac57,
            call_imm32::<0x000b_a2cf, 0x801b_2be0, 12>,
        ),
        (0x801b_2dec, 2) => (
            0x41fd_93b7_00ff_71f7,
            call_imm32::<0x0800_0000, 0x801b_1590, 8>,
        ),
        (0x801b_2df4, 4) => (0x5a0c_a5d7_1bec_b47e, memory_mutex::mem_prot_finish),
        (0x801b_2e04, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801b_2e20, 6) => (0xd6f3_2f8d_78e2_bf87, memory_mutex::mutex_init_enter),
        (0x801b_2e38, 8) => (0x2d6b_be77_d240_f60e, memory_mutex::mutex_init_finish),
        (0x801b_3080, 8) => (0x927f_84ab_5586_de43, memory_mutex::trylock_enter),
        (0x801b_30a0, 2) => (0xb892_0c08_ccd8_d06e, memory_mutex::save_irq_get_thread),
        (0x801b_30a8, 3) => (
            0xfb77_a562_7db9_1720,
            load_cmp_zero::<29, 8, false, 0x801b_30f4>,
        ),
        (0x801b_30b4, 7) => (0x4537_02cf_8775_0954, memory_mutex::trylock_claim),
        (0x801b_30d8, 7) => (0x5723_2d5a_d431_f936, memory_mutex::trylock_link_tail),
        (0x801b_3114, 2) => (0x6a0a_c93d_697d_9531, call_reg::<31, 0x801b_1180>),
        (0x801b_311c, 8) => (0xf5bc_f4c2_d6e3_c7d7, memory_mutex::trylock_return),
        (0x801b_3150, 5) => (0x3934_3f0b_8f60_c0b9, enter::<0x20, 0x802d_cd74>),
        (0x801b_3164, 3) => (0x3519_bace_8922_af9e, memory_mutex::wait_cond_save),
        (0x801b_3170, 2) => (0xb895_9c08_ccdb_faf5, memory_mutex::save_irq_get_thread),
        (0x801b_3178, 4) => (0xf038_e29e_c79d_f7d2, memory_mutex::wait_cond_check_owner),
        (0x801b_3188, 7) => (0xac6a_ee3a_2ed7_86b0, memory_mutex::wait_cond_unlink_head),
        (0x801b_31a4, 2) => (0xb203_e0d4_0601_ec2e, memory_mutex::wait_cond_set_tail),
        (0x801b_31b0, 2) => (0x2dec_25e6_fb09_53c0, cmp_reg_zero::<5, false, 0x801b_31c0>),
        (0x801b_31b8, 2) => (0xfdb2_622f_a85e_7662, memory_mutex::wait_cond_set_head),
        (0x801b_31c4, 6) => (0x4936_3d28_3e6e_d089, memory_mutex::wait_cond_clear_owner),
        (0x801b_31ec, 2) => (0x5064_2bc0_e32e_9044, call_reg::<28, 0x801b_5d80>),
        (0x801b_31f8, 2) => (0x754e_8335_41bd_e5f5, call_reg::<27, 0x801b_5c90>),
        (0x801b_3200, 2) => (0x50e9_a2dd_5e7b_0671, call_reg::<28, 0x801b_2e60>),
        (0x801b_3208, 3) => (0x8a91_057e_f96a_91ed, memory_mutex::wait_cond_restore),
        (0x801b_3214, 2) => (0x4640_4626_fae1_bf61, leave::<0x20, 0x802d_cdc0>),
        (0x801b_321c, 4) => (0x14e4_0812_7a44_b65a, finish::<0x20>),

        // OSRegisterShutdownFunction / OSGetResetCode / __OSInitSram / UnlockSram (`0x801b_32d0..0x801b_4300`, 36 blocks).
        (0x801b_32d0, 2) => (0x92c2_b2dd_9322_966e, reset_sram::shutdown_head),
        (0x801b_32d8, 3) => (0xef1a_cb9f_666e_08fa, reset_sram::shutdown_iter::<true>),
        (0x801b_32dc, 2) => (0xf08c_bdef_64df_0afd, reset_sram::shutdown_iter::<false>),
        (0x801b_32e4, 4) => (0x399d_02c3_d9c6_7d97, reset_sram::shutdown_cmp_prio),
        (0x801b_32f4, 2) => (0x2dec_59e6_fb09_ac1c, cmp_reg_zero::<5, false, 0x801b_3330>),
        (0x801b_32fc, 4) => (0xf400_372d_8b46_c38c, reset_sram::shutdown_check_tail),
        (0x801b_330c, 2) => (0x5059_6ea3_5ddf_8abe, reset_sram::shutdown_set_head),
        (0x801b_3318, 6) => (0x01f2_81ab_2417_ad54, reset_sram::shutdown_append_tail),
        (0x801b_3330, 6) => (0x4867_ce04_7109_8207, reset_sram::shutdown_insert_before),
        (0x801b_3348, 2) => (0xe536_fe73_cc9c_9da0, reset_sram::shutdown_ret_head),
        (0x801b_3350, 2) => (0xce96_36d9_71ae_ee6f, reset_sram::shutdown_ret_prev),
        (0x801b_3c90, 4) => (0x3c63_62cb_ba8b_cc25, reset_sram::reset_code_check),
        (0x801b_3cb0, 4) => (0x2b61_e4e8_e8e3_a625, reset_sram::reset_code_read),
        (0x801b_3e20, 13) => (0xc775_2fea_bc8e_b5ee, reset_sram::sram_init_enter),
        (0x801b_3e54, 4) => (
            0xd884_c736_1961_8752,
            reset_sram::exi_call3::<0, 0x801b_9d70>,
        ),
        (0x801b_3e64, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801b_3e74>),
        (0x801b_3e74, 4) => (
            0xc899_cebc_1a18_c0f3,
            reset_sram::exi_call3::<3, 0x801b_95c0>,
        ),
        (0x801b_3e84, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801b_3e9c>),
        (0x801b_3e9c, 9) => (0x1ffd_a174_8c97_81a9, reset_sram::sram_exi_cmd),
        (0x801b_3ec0, 4) => (0x7e35_725d_412d_0384, reset_sram::sram_exi_sync1),
        (0x801b_3ed0, 9) => (0xbcb1_780c_9db5_199c, reset_sram::sram_exi_dma),
        (0x801b_3ef4, 5) => (0xb350_22ea_abc6_3d8f, reset_sram::exi_accum::<0x801b_8f50>),
        (0x801b_3f08, 5) => (0xb367_56ea_abd9_74cc, reset_sram::exi_accum::<0x801b_96f0>),
        (0x801b_3f1c, 5) => (0xb34c_baea_abc3_5700, reset_sram::exi_accum::<0x801b_9e70>),
        (0x801b_3f30, 8) => (0x0dfd_6465_b9d0_ea62, reset_sram::sram_finish_read),
        (0x801b_3f50, 3) => (
            0x6f20_e070_7b4c_2f7f,
            load_cmp_zero::<31, 0x48, true, 0x801b_3f68>,
        ),
        (0x801b_3f68, 8) => (0x73d9_b2ad_eb7f_3bce, reset_sram::sram_read_flags),
        (0x801b_3f88, 3) => (
            0x417c_36b2_ebbc_449b,
            reset_sram::mask_cmpli::<0x7c00, 0x5000, true, 0x801b_3fa0>,
        ),
        (0x801b_3f94, 3) => (
            0x3cbd_bfeb_8153_5934,
            reset_sram::mask_cmpli::<0x00c0, 0x00c0, false, 0x801b_3fa4>,
        ),
        (0x801b_3fa8, 5) => (0x023c_8152_3a48_6cd1, reset_sram::sram_relock_check),
        (0x801b_3fc8, 8) => (0xde2a_ac3d_cb7b_390a, reset_sram::sram_verify_flags),
        (0x801b_3fe8, 3) => (0xad3e_a60b_613f_a40e, reset_sram::sram_unlock_no_commit),
        (0x801b_4008, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801b_4020, 8) => (0xd224_f3ea_e180_f4d2, reset_sram::unlock_enter),
        (0x801b_42c8, 6) => (0x22ce_49e5_ed59_b04c, reset_sram::unlock_release),
        (0x801b_42e0, 8) => (0x3c5f_4ecd_8702_bd1f, reset_sram::unlock_return),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

fn cmp_reg_zero<const R: usize, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&0), (v == 0) == EQ, TARGET, 8)
}

fn load_cmp_zero<const BASE: usize, const OFF: u32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let r0 = word(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), (r0 == 0) == EQ, TARGET, 12)
}

fn call_reg<const R: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R];
    call(c, TARGET, c.pc + 8)
}

fn call_add<const R: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[R].wrapping_add(OFF);
    call(c, TARGET, c.pc + 8)
}

fn call_imm32<const ARG: u32, const TARGET: u32, const NEXT: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = ARG;
    call(c, TARGET, c.pc + NEXT)
}

fn ret_one_pop28(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = pop::<32, 28>(c, m)?;
    c.gpr[3] = 1;
    Some(next)
}

/// Exact PowerPC `divw` semantics matching `guest_cpu::interp::op31`.
fn divw(a: u32, b: u32) -> u32 {
    let (sa, sb) = (a as i32, b as i32);
    if sb == 0 || (sa == i32::MIN && sb == -1) {
        if sa < 0 {
            u32::MAX
        } else {
            0
        }
    } else {
        (sa / sb) as u32
    }
}
