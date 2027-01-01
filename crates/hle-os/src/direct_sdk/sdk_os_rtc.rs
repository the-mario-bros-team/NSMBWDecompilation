//! Checked E1 OS ROM/SRAM, thread initialization/scheduling/lifecycle and
//! IOS/STM state blocks (`0x801b_4310..0x801b_6d60`, 152 blocks).

use super::transport::{enter, finish, half};
use super::wpad::call;
use super::{branch, fingerprint, pop, push, result, store, word, Cpu, Mem, Native};
use super::{threads, OsThread};
use guest_cpu::XER_CA;
use std::cmp::Ordering;

mod rom_sram;
mod state_stm;
#[cfg(test)]
mod tests;
mod thread_init;
mod thread_ops;
mod thread_sched;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // __OSReadROM, __OSSetWirelessID, __OSInitSystemCall, OSSetSwitchThreadCallback (27)
        (0x801b_4310, 10) => (0xd2a8_1576_95f0_0225, rom_sram::read_rom_enter),
        (0x801b_4338, 4) => (
            0xd873_b736_1952_f8ef,
            rom_sram::call_imm3::<0, 1, 0, 0x801b_9d70>,
        ),
        (0x801b_4348, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801b_4358>),
        (0x801b_4358, 4) => (
            0xc8aa_2ebc_1a26_2446,
            rom_sram::call_imm3::<0, 1, 3, 0x801b_95c0>,
        ),
        (0x801b_4368, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801b_4380>),
        (0x801b_4380, 8) => (0x8d79_8c9a_ee19_b663, rom_sram::read_rom_cmd),
        (0x801b_43a0, 4) => (0x7e10_f25d_410e_c0c7, rom_sram::read_rom_sync1),
        (0x801b_43b0, 9) => (0xded6_07be_f0ca_aa6d, rom_sram::read_rom_dma),
        (0x801b_43d4, 5) => (
            0xcae9_263a_b6d7_da07,
            rom_sram::read_rom_step::<0x801b_8f50>,
        ),
        (0x801b_43e8, 5) => (
            0xcad1_963a_b6c4_0676,
            rom_sram::read_rom_step::<0x801b_96f0>,
        ),
        (0x801b_43fc, 5) => (
            0xcab6_223a_b6ac_79a2,
            rom_sram::read_rom_step::<0x801b_9e70>,
        ),
        (0x801b_4410, 9) => (0x60d0_70c0_cd8e_ee27, rom_sram::read_rom_finish),
        (0x801b_44c0, 8) => (0x0405_f051_bc68_4568, rom_sram::wireless_enter),
        (0x801b_44e0, 5) => (0x023c_8152_3a48_6cd1, rom_sram::wireless_check_lock),
        (0x801b_4500, 9) => (0x0838_6f57_31b5_a2c9, rom_sram::wireless_compare),
        (0x801b_4538, 3) => (0x3249_2715_ec76_5cb6, rom_sram::wireless_unlock),
        (0x801b_4544, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801b_47b0, 12) => (0x481d_096d_97bc_baac, rom_sram::syscall_copy),
        (0x801b_47e0, 3) => (
            0x22aa_e7ce_4478_7960,
            rom_sram::syscall_cache::<0x801a_c4d0, 0x801b_47ec>,
        ),
        (0x801b_47ec, 4) => (
            0x2bdb_1830_7792_f201,
            rom_sram::syscall_cache::<0x801a_c560, 0x801b_47fc>,
        ),
        (0x801b_47fc, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801b_4820, 7) => (0x960f_cf2d_57b5_eb5f, rom_sram::save_r30_disable),
        (0x801b_483c, 3) => (0x811e_73f0_90df_20c2, rom_sram::switch_cb_load),
        (0x801b_4854, 2) => (0xe90b_b51e_b2cf_351f, rom_sram::switch_cb_store),
        (0x801b_485c, 4) => (
            0x6f19_d6b2_7538_9052,
            check_default_cb::<31, 0x801b_4810, 0x801b_4874>,
        ),
        (0x801b_486c, 2) => (0x0577_f872_71e6_daad, return_zero),
        (0x801b_4878, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),

        // __OSThreadInit (22)
        (0x801b_4890, 29) => (0xbe12_a107_faa7_9c8b, thread_init::enter),
        (0x801b_4904, 2) => (0x6774_1e28_e7d5_7c15, thread_init::set_context),
        (0x801b_490c, 14) => (0x1373_9289_9fd0_206d, thread_init::invoke_switch_cb),
        (0x801b_4944, 2) => (0xfa6a_23e2_f311_fd09, thread_init::store_current),
        (0x801b_494c, 5) => (0xbc84_12c3_a9d7_971c, thread_init::clear_stack_start),
        (0x801b_4960, 7) => (0xca7b_1207_e0b3_6c1d, thread_init::clear_stack_words),
        (0x801b_497c, 2) => (0x9fd6_90d3_3491_39d3, thread_init::clear_stack_cr1),
        (0x801b_4984, 3) => (0x6dbf_b049_3b27_2c13, thread_init::clear_stack_sign_diff),
        (0x801b_4990, 2) => (0xd5af_18d0_3255_8c6d, thread_init::clear_stack_sign_round),
        (0x801b_499c, 2) => (0xf08c_c1ef_64df_11c9, thread_init::clear_stack_flag),
        (0x801b_49a4, 3) => (0xb48f_d706_d00e_1978, thread_init::clear_stack_set_flag),
        (0x801b_49b0, 7) => (0x5d99_24cf_d05c_6bbb, thread_init::clear_bulk_setup),
        (0x801b_49cc, 10) => (0xf74e_0935_a589_b825, thread_init::clear_bulk_loop),
        (0x801b_49f4, 7) => (0x0a54_a001_953f_8e0d, thread_init::clear_tail_setup),
        (0x801b_4a10, 3) => (0x40f4_ea83_35bc_d36d, thread_init::clear_tail_loop),
        (0x801b_4a1c, 32) => (0xec63_2af0_eca3_05b3, thread_init::init_queues_head),
        (0x801b_4a34, 32) => (0x5ec1_48dd_e287_6c25, thread_init::init_queues_body),
        (0x801b_4a9c, 8) => (0x7c92_be25_8084_cc2c, thread_init::init_queues_tail),
        (0x801b_4ab4, 2) => (0xda59_fc23_3722_3510, thread_init::init_queues_next),
        (0x801b_4abc, 6) => (0x472b_1b9a_cb5d_fb2f, thread_init::init_active_head),
        (0x801b_4ad8, 7) => (0xd276_a9a8_8da4_81bb, thread_init::init_active_tail),
        (0x801b_4af4, 8) => (0x86c8_45ed_4166_f8ee, thread_init::finish),

        // Thread queues, scheduler lock, run-queue & priority (27)
        (0x801b_4b20, 4) => (0xfbb2_2984_0b95_84ef, thread_sched::init_queue),
        (0x801b_4b30, 3) => (0xfa8d_762c_bee0_0d2a, thread_sched::current_thread),
        (0x801b_4b70, 5) => (0x9b0e_9502_7471_da96, thread_sched::sched_enter),
        (0x801b_4b84, 4) => (0xbebd_ce56_6d6c_f2b8, thread_sched::sched_adjust::<1>),
        (0x801b_4b94, 6) => (0xf5bc_5a1d_146c_bc8b, thread_sched::sched_return),
        (0x801b_4bb0, 5) => (0x9b0e_d502_7472_4756, thread_sched::sched_enter),
        (0x801b_4bc4, 4) => (0xcdd5_0fdb_97ac_0d95, thread_sched::sched_adjust::<-1>),
        (0x801b_4bd4, 6) => (0xf5bc_5a1d_146c_bc8b, thread_sched::sched_return),
        (0x801b_4bf0, 5) => (0xa953_c8c8_41cb_9ad7, thread_sched::unset_run_enter),
        (0x801b_4c04, 2) => (0xdfd4_ff61_abec_4665, thread_sched::unset_run_tail),
        (0x801b_4c10, 2) => (0x8de9_a231_a1f7_4e41, thread_sched::unset_run_check_prev),
        (0x801b_4c18, 2) => (0x0075_4513_33b6_c0e9, thread_sched::unset_run_head),
        (0x801b_4c24, 3) => (0xd8c7_6a3c_294e_834f, thread_sched::unset_run_empty),
        (0x801b_4c30, 10) => (0x470d_74e8_d026_4e65, thread_sched::unset_run_clear),
        (0x801b_4ca0, 10) => (0x008d_7303_bb85_ad66, thread_sched::set_prio_enter),
        (0x801b_4ce0, 9) => (0xbe48_8436_f4cd_a1a3, enqueue_head::<30, 31, 0x801b_4d0c>),
        (0x801b_4d04, 2) => (0xc2f4_c52e_5885_67ab, store_head::<30, 0x801b_4d10>),
        (0x801b_4d0c, 15) => (0x83cc_8337_f33a_8475, enqueue_tail::<30, 0x801b_4e2c>),
        (0x801b_4d10, 14) => (0x3564_3085_fd5a_9340, enqueue_tail::<30, 0x801b_4e2c>),
        (0x801b_4e2c, 7) => (0x1aeb_5ca2_dd2c_e4c6, pop_const::<16, 30, 0>),
        (0x801b_4e50, 8) => (0x29a8_5f3e_55e6_b111, thread_sched::promote_enter),
        (0x801b_4e70, 3) => (0xf06d_8630_bd9b_15e1, thread_sched::promote_compare),
        (0x801b_4e7c, 2) => (0x964d_d2a0_3767_fd26, thread_sched::promote_call),
        (0x801b_4e84, 2) => (0xad47_26a9_20d7_7e9d, result::<false, 0x801b_4e64>),
        (0x801b_4e8c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801b_50d0, 3) => (0x64ae_22eb_306b_e2c9, thread_sched::resched_check),
        (0x801b_50dc, 2) => (0xe8a4_6776_66f6_88ba, thread_sched::resched_tail),

        // OSCreateThread, OSResumeThread, OSSuspendThread, OSSleepThread, OSGetThreadPriority (40)
        (0x801b_5130, 5) => (0x3b54_230b_912e_f785, enter::<0x20, 0x802d_cd70>),
        (0x801b_5144, 6) => (0x916c_d14e_bb89_c36a, thread_ops::create_save_args),
        (0x801b_515c, 2) => (0x5321_df29_2b83_5c73, thread_ops::create_check_prio),
        (0x801b_516c, 20) => (0x3960_b658_ffd9_d126, thread_ops::create_init_fields),
        (0x801b_51bc, 14) => (0x449f_93c9_24b9_b380, thread_ops::create_setup_stack),
        (0x801b_51f4, 5) => (0xc165_775f_8c0a_9329, thread_ops::create_check_prof),
        (0x801b_534c, 4) => (0x4303_55c6_0c54_5800, thread_ops::create_check_tail),
        (0x801b_5364, 7) => (0x19c2_0f49_0c01_ddf6, thread_ops::create_link_tail),
        (0x801b_5380, 3) => (0x2ab7_52a9_b497_d023, thread_ops::create_leave),
        (0x801b_538c, 4) => (0x14e4_0812_7a44_b65a, finish::<0x20>),
        (0x801b_5860, 8) => (0x9307_94ab_55fa_930b, thread_ops::save_r29_disable),
        (0x801b_5880, 5) => (0xb4bb_f135_1ad4_2528, thread_ops::resume_dec_suspend),
        (0x801b_58a4, 3) => (
            0xdd42_40a7_5a56_d6ec,
            thread_ops::check_state::<1, 0x801b_58bc>,
        ),
        (0x801b_58bc, 3) => (0x5edc_ce85_89fb_f3bd, thread_ops::resume_load_prio),
        (0x801b_58e8, 2) => (0xf68f_7b46_328c_ee7c, thread_ops::resume_check_mutex),
        (0x801b_58f0, 9) => (0x10c6_7895_374f_ea0f, enqueue_head::<29, 5, 0x801b_591c>),
        (0x801b_5914, 2) => (0xc48d_14e1_ed16_314b, store_head::<29, 0x801b_5920>),
        (0x801b_5920, 14) => (0x8376_531a_e676_ce39, enqueue_tail::<29, 0x801b_5ac0>),
        (0x801b_5ac0, 3) => (0x8de9_5754_22ef_a1c1, thread_ops::check_resched),
        (0x801b_5acc, 2) => (0xe890_9476_66e6_2c27, thread_ops::call_select_thread),
        (0x801b_5ad4, 2) => (0x6a9a_853d_69f8_8ceb, restore_from::<31>),
        (0x801b_5adc, 8) => (0xf5bc_f4c2_d6e3_c7d7, thread_ops::resume_return),
        (0x801b_5b00, 8) => (0x931c_18ab_560c_1c61, thread_ops::save_r29_disable),
        (0x801b_5b20, 6) => (0x7e33_66c5_56b9_e2b0, thread_ops::suspend_inc),
        (0x801b_5b38, 3) => (
            0x4f36_5bb7_7cd3_5f05,
            thread_ops::check_state::<2, 0x801b_5b58>,
        ),
        (0x801b_5b58, 4) => (0xc901_3738_057f_f518, thread_ops::suspend_running),
        (0x801b_5c50, 3) => (0x8de9_5754_22ef_a1c1, thread_ops::check_resched),
        (0x801b_5c5c, 2) => (0xe893_e876_66e8_f0ba, thread_ops::call_select_thread),
        (0x801b_5c90, 7) => (0x96c3_5b2d_584d_fac6, rom_sram::save_r30_disable),
        (0x801b_5cac, 8) => (0xd51e_8765_99f9_1406, thread_ops::sleep_setup),
        (0x801b_5cd4, 2) => (
            0xf08c_bdef_64df_0afd,
            thread_ops::sleep_check_r5::<true, 0x801b_5cec>,
        ),
        (0x801b_5cec, 2) => (
            0x2dec_61e6_fb09_b9b4,
            thread_ops::sleep_check_r5::<false, 0x801b_5d20>,
        ),
        (0x801b_5cf4, 3) => (0x32c8_291d_9e98_7384, thread_ops::sleep_load_tail),
        (0x801b_5d00, 2) => (0xf8be_c4db_c955_295b, thread_ops::sleep_store_head),
        (0x801b_5d0c, 5) => (0x14e9_31f9_1deb_4a33, thread_ops::sleep_link_tail),
        (0x801b_5d44, 5) => (0xccbe_6cfe_6ca8_d599, thread_ops::sleep_mark_resched),
        (0x801b_5d58, 2) => (0xe896_d476_66eb_0495, thread_ops::call_select_thread),
        (0x801b_5d60, 2) => (0x6aa0_bd3d_69fd_57c1, restore_from::<31>),
        (0x801b_5d68, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801b_5f70, 2) => (0xf918_9acf_70f8_bdcc, thread_ops::get_priority),

        // IOS version, power/reset callbacks, __OSInitSTM, __OSSetVIForceDimming (36)
        (0x801b_6600, 2) => (0x96ca_14a0_f07a_9928, sda_get::<0x4f70>),
        (0x801b_6610, 2) => (0x672f_f525_00b3_240e, sda_get::<0x6148>),
        (0x801b_6620, 6) => (0xb156_a3bb_32e8_66b9, state_stm::init_ios_ver),
        (0x801b_6640, 8) => (0x75ed_5f64_0b02_2e2f, state_stm::stm_cb_enter),
        (0x801b_6660, 4) => (0xe365_8c6d_4c7f_359a, state_stm::stm_cb_load::<0x4f4c>),
        (0x801b_6670, 2) => (0x6167_82ce_c8bd_d4b1, state_stm::stm_cb_store::<0x4f4c>),
        (0x801b_6684, 3) => (0xb146_ba04_8727_7aac, state_stm::stm_cb_check_hooked),
        (0x801b_66ec, 2) => (0x67cd_0228_e821_7557, restore_from::<30>),
        (0x801b_66f4, 4) => (
            0x5dac_8992_c731_c7fb,
            check_default_cb::<29, 0x801b_6bd0, 0x801b_670c>,
        ),
        (0x801b_6704, 2) => (0x0577_f872_71e6_daad, return_zero),
        (0x801b_6710, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801b_6730, 8) => (0x75f7_5f64_0b0a_82b4, state_stm::stm_cb_enter),
        (0x801b_6750, 4) => (0x8ac5_56f6_596c_70d6, state_stm::stm_cb_load::<0x4f50>),
        (0x801b_6760, 2) => (0x9677_ebd3_0679_352d, state_stm::stm_cb_store::<0x4f50>),
        (0x801b_6774, 3) => (0xb146_ba04_8727_7aac, state_stm::stm_cb_check_hooked),
        (0x801b_67dc, 2) => (0x67d7_2228_e82a_003c, restore_from::<30>),
        (0x801b_67e4, 4) => (
            0x094c_e321_43b3_d2eb,
            check_default_cb::<29, 0x801b_6be0, 0x801b_67fc>,
        ),
        (0x801b_67f4, 2) => (0x0577_f872_71e6_daad, return_zero),
        (0x801b_6800, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801b_6820, 16) => (0x5c60_0f55_2d76_9adc, state_stm::init_stm_enter),
        (0x801b_6868, 5) => (0x988f_0a8b_b6d5_2c2a, state_stm::init_stm_open_imm),
        (0x801b_687c, 3) => (
            0xce5b_0cda_f5bf_fab7,
            state_stm::init_stm_store_fd::<0x4f60, 0x801b_6894>,
        ),
        (0x801b_6894, 4) => (0x5529_8a0a_e1db_881a, state_stm::init_stm_open_event),
        (0x801b_68a4, 3) => (
            0x9e49_7c05_e5a4_08ab,
            state_stm::init_stm_store_fd::<0x4f5c, 0x801b_68bc>,
        ),
        (0x801b_68c0, 13) => (0x005d_5e57_6a21_ef95, state_stm::init_stm_ioctl),
        (0x801b_68f4, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801b_6908>),
        (0x801b_68fc, 3) => (0x6001_5457_c592_4299, state_stm::init_stm_mark_hooked),
        (0x801b_690c, 2) => (0x67d3_4e28_e826_6229, restore_from::<30>),
        (0x801b_6914, 9) => (0xb509_9723_792a_3e45, state_stm::init_stm_finish),
        (0x801b_6a40, 12) => (0xff72_4f11_26a8_b254, state_stm::vi_dim_enter),
        (0x801b_6a7c, 3) => (0x62e2_0fd0_82e2_57cd, state_stm::vi_dim_check_busy),
        (0x801b_6a94, 3) => (0x6346_a1b9_8a10_815a, state_stm::vi_dim_set_busy),
        (0x801b_6aa0, 27) => (0x4ce2_f70b_9561_8961, state_stm::vi_dim_ioctl),
        (0x801b_6b0c, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x801b_6b18>),
        (0x801b_6b18, 8) => (0x4e41_1d0b_37d5_256d, pop_const::<32, 29, 1>),
        (0x801b_6bc0, 4) => (0xde3d_ca44_e3d1_40a4, state_stm::vi_dim_done),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

pub(super) fn compare_field(cpu: &mut Cpu, field: u32, order: Ordering) {
    let code = match order {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    let shift = 28 - 4 * field;
    cpu.cr = (cpu.cr & !(0xf << shift)) | ((code | (cpu.xer >> 31)) << shift);
}

fn return_zero(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(c.pc + 12)
}

fn pop_const<const SIZE: u32, const FIRST: usize, const RET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let next = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = RET;
    Some(next)
}

fn check_default_cb<const REG: usize, const DEFAULT: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = DEFAULT;
    branch(
        c,
        c.gpr[REG].cmp(&DEFAULT),
        c.gpr[REG] != DEFAULT,
        TARGET,
        16,
    )
}

fn restore_from<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, 0x801b_1180, c.pc + 8)
}

fn sda_get<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(OFF))?;
    Some(c.lr & !3)
}

// Both callers check the writable ranges and any later indirect access
// before touching the frame. Leave the existing queue pointer and links alone.
fn initialize_thread(m: &mut Mem, t: u32, entry: Option<(i32, u16)>) {
    let mut thread = OsThread::default();
    thread.initialize(entry);
    m.write_u16(t.wrapping_add(0x2c8), thread.state).unwrap();
    m.write_u16(t.wrapping_add(0x2ca), thread.attr).unwrap();
    m.write_u32(t.wrapping_add(0x2d4), thread.base_priority as u32)
        .unwrap();
    m.write_u32(t.wrapping_add(0x2d0), thread.priority as u32)
        .unwrap();
    m.write_u32(t.wrapping_add(0x2cc), thread.suspend as u32)
        .unwrap();
    m.write_u32(t.wrapping_add(0x2d8), thread.retval).unwrap();
    for off in [0x2f0, 0x2ec, 0x2e8, 0x2f8, 0x2f4] {
        m.write_u32(t.wrapping_add(off), 0).unwrap();
    }
}

fn state(m: &Mem, t: u32) -> Option<u32> {
    OsThread::observe(m, t)
        .map(|r| r.state as u32)
        .or_else(|| half(m, t.wrapping_add(0x2c8)).map(u32::from))
}

fn suspension(m: &Mem, t: u32) -> Option<u32> {
    OsThread::observe(m, t)
        .map(|r| r.suspend as u32)
        .or_else(|| word(m, t.wrapping_add(0x2cc)))
}

fn enqueue_head<const THREAD: usize, const PRIO: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let t = c.gpr[THREAD];
    let prio = c.gpr[PRIO];
    let off = prio << 3;
    let q = 0x8038_ec50u32.wrapping_add(off);
    let a_prio = t.wrapping_add(0x2d0);
    let a_q = t.wrapping_add(0x2dc);
    let a_tail = q.wrapping_add(4);
    m.ram(a_prio, 4)?;
    m.ram(a_q, 4)?;
    m.ram(a_tail, 4)?;
    m.write_u32(a_prio, prio).unwrap();
    m.write_u32(a_q, q).unwrap();
    let tail = threads::queue_tail(m, q).unwrap();
    c.gpr[0] = off;
    c.gpr[3] = q;
    c.gpr[4] = tail;
    let s = tail as i32;
    branch(c, s.cmp(&0), s != 0, TARGET, 36)
}

fn store_head<const THREAD: usize, const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], c.gpr[THREAD])?;
    Some(NEXT)
}

fn enqueue_tail<const THREAD: usize, const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let t = c.gpr[THREAD];
    let mut fields = super::edits::Edits::<6>::new();
    // With a previous tail its link is updated first. That store can
    // change the queue pointer, including via a different RAM mirror.
    if c.pc == 0x801b_4d0c {
        fields.stage(m, c.gpr[4].wrapping_add(0x2e0), 4, t)?;
    }
    let a_prev = t.wrapping_add(0x2e4);
    let a_next = t.wrapping_add(0x2e0);
    let a_prio = t.wrapping_add(0x2d0);
    let (prev, next, last) = OsThread::append(t, c.gpr[4], 0);
    fields.stage(m, a_prev, 4, prev)?;
    let q = u32::from_be_bytes(fields.read(m, t.wrapping_add(0x2dc))?);
    let a_q_tail = q.wrapping_add(4);
    let a_mask = c.gpr[13].wrapping_sub(0x4f78);
    let a_resched = c.gpr[13].wrapping_sub(0x4f7c);
    fields.stage(m, a_next, 4, next)?;
    fields.stage(m, a_q_tail, 4, last)?;
    let prio = u32::from_be_bytes(fields.read(m, a_prio)?);
    let mask = u32::from_be_bytes(fields.read(m, a_mask)?);
    let bit = OsThread::run_bit(1, prio);
    let updated = mask | bit;
    fields.stage(m, a_mask, 4, updated)?;
    fields.stage(m, a_resched, 4, 1u32)?;
    fields.commit(m);
    c.xer = (c.xer & !XER_CA) | if prio <= 31 { XER_CA } else { 0 };
    c.gpr[0] = updated;
    c.gpr[3] = 1;
    c.gpr[4] = mask;
    Some(NEXT)
}
