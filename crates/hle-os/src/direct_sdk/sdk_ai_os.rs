//! Checked E1 AI, ARC, AX reverb, PPC register, console and OS init blocks.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{after_store, branch, byte, pop, push, result, store, word, Cpu, Mem, Native};
use guest_cpu::{MSR_FP, MSR_FP_FORCE, XER_CA};

mod ai;
mod arc;
#[cfg(test)]
mod archive_tests;
mod ax;
mod os_console;
mod os_init;
mod ppc;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // AI, ARC and the EGG archive wrapper
        (0x8019_f0b0, 8) => (0x368d_dcae_6cba_8a85, ai::reg_cb_enter),
        (0x8019_f0d0, 2) => (0x95df_f983_9dc0_cfff, ai::reg_cb_store),
        (0x8019_f0d8, 7) => (0x9ecc_a547_0f01_542b, ai::reg_cb_exit),
        (0x8019_f100, 8) => (0x8210_7a4b_2a83_cf3d, ai::init_dma_enter),
        (0x8019_f120, 17) => (0x3cd8_7f11_8010_9ec6, ai::init_dma_mmio),
        (0x8019_f164, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8019_f180, 5) => (0xa8a5_bbe3_15ae_eceb, ai::start_dma),
        (0x8019_f1a0, 4) => (0xf608_c114_2edf_3e0a, ai::dma_bytes_left),
        (0x8019_f1f0, 10) => (0xab76_f47c_3618_2280, ai::init_enter),
        (0x8019_f218, 2) => (0x896c_1e7f_5a83_c0f8, ai::init_version),
        (0x8019_f220, 32) => (0x5d1a_f8ab_1ad0_d940, ai::init_timers_a),
        (0x8019_f2a0, 23) => (0xdcc0_6196_c331_c6d0, ai::init_timers_b),
        (0x8019_f2fc, 4) => (0xb006_302e_ef62_7e35, ai::init_clear_rate),
        (0x8019_f30c, 2) => (0x5258_d13c_34e3_bd1b, mr_call::<29, 3, 0x8019_f490>),
        (0x8019_f314, 5) => (0x81e5_9f1f_b495_b08a, ai::init_set_rate),
        (0x8019_f328, 7) => (0xdf21_3ef9_d05f_5d46, ai::init_irq_handler),
        (0x8019_f344, 2) => (0x9e2a_b485_83b2_3d73, ai::init_unmask),
        (0x8019_f34c, 9) => (0xa832_f714_87b1_68f0, ai::init_finish),
        (0x8019_f370, 13) => (0x1fb9_3741_ab41_c197, ai::aid_enter),
        (0x8019_f3a4, 2) => (0xa7c1_9710_ef3e_b728, ai::aid_set_ctx),
        (0x8019_f3ac, 3) => (0x67a2_c298_c8f3_d39a, ai::aid_check_cb),
        (0x8019_f3b8, 3) => (0xa291_36e1_7bbf_ed02, ai::aid_check_active),
        (0x8019_f3c4, 5) => (0x019e_8344_69e9_2ae9, ai::aid_check_stack),
        (0x8019_f3e0, 3) => (0x30af_5644_59ea_723c, ai::aid_invoke_cb),
        (0x8019_f3ec, 4) => (0xedf6_fe9b_f3ce_465f, ai::aid_clear_active),
        (0x8019_f3fc, 2) => (0x1f5b_ea22_776f_07da, ai::aid_restore_ctx),
        (0x8019_f404, 5) => (0xb3d4_b164_66cb_f064, pop::<0x2e0, 31>),
        (0x8019_f490, 5) => (0x44ae_780b_96ad_544a, enter::<32, 0x802d_cd74>),
        (0x8019_f4a4, 7) => (0xf850_ccb0_63b4_d98e, ai::src_init_regs),
        (0x8019_f4c0, 18) => (0x0715_99fb_4fdc_6b33, ai::src_wait_a),
        (0x8019_f4f8, 4) => (0x93d5_8255_967f_e87f, ai::src_poll),
        (0x8019_f50c, 17) => (0x2e4a_b593_6858_50b0, ai::src_wait_b),
        (0x8019_f540, 4) => (0x93d5_8255_967f_e87f, ai::src_poll),
        (0x8019_f554, 21) => (0xf655_7f1b_0d61_8c04, ai::src_compare),
        (0x8019_f5a8, 4) => (0xf806_a97c_00ae_bd5e, ai::src_accept),
        (0x8019_f614, 2) => (0x5d41_733f_c01b_e878, ai::src_loop_check),
        (0x8019_f61c, 3) => (0xc985_eb1f_ce6c_ef30, ai::src_deadline),
        (0x8019_f628, 7) => (0xc3c8_1124_c620_84e2, ai::src_spin),
        (0x8019_f644, 2) => (0x3d4b_d526_f5b9_e63a, leave::<32, 0x802d_cdc0>),
        (0x8019_f64c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8019_f660, 11) => (0x0001_a4fc_16ca_127f, ai::arc_init_check),
        (0x8019_f6a4, 23) => (0x5131_9551_3afb_4d43, arc::mount),
        (0x8019_f700..=0x8019_fe90 | 0x802b_76c0..=0x802b_7740, n) => arc::lookup(pc, n)?,
        // AX reverb callback (0x801a_5c10..0x801a_5e84)
        (0x801a_5c10, 5) => (0x2143_1f13_a9fa_a8eb, enter::<64, 0x802d_cd58>),
        (0x801a_5c24, 3) => (0x30c6_599b_d771_06de, ax::check_active),
        (0x801a_5c30, 3) => (0xc2e8_cbb9_104a_6d52, ax::clear_active),
        (0x801a_5c3c, 8) => (0x2f96_3eb1_05f9_2052, ax::load_ptrs),
        (0x801a_5c68, 3) => (0x6a2e_56de_849f_b898, ax::check_pre_delay),
        (0x801a_5c80, 14) => (0x3269_4fc3_aac0_1f83, ax::begin_loop),
        (0x801a_5de4, 19) => (0x017a_c521_c265_aeee, ax::write_samples),
        (0x801a_5e70, 2) => (0x0262_0d15_f67b_c9aa, leave::<64, 0x802d_cda4>),
        (0x801a_5e78, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // PPC register helpers (0x801a_9b20..0x801a_9d3c)
        (0x801a_9b20, 2) => (0x8983_675b_e284_86f1, ppc::mfmsr),
        (0x801a_9b30, 2) => (0x71ee_843e_9be3_8d42, ppc::mtmsr),
        (0x801a_9b40, 2) => (0xd11d_7911_9cd6_16eb, ppc::mfspr::<1008>),
        (0x801a_9b50, 2) => (0xb304_0e99_357e_c486, ppc::mtspr::<1008>),
        (0x801a_9b60, 2) => (0xe44f_c6ea_7cd5_fb98, ppc::mfspr::<1017>),
        (0x801a_9b70, 2) => (0x8e00_3eb6_2738_698d, ppc::mtspr::<1017>),
        (0x801a_9b80, 2) => (0xd031_4c61_bd6d_2200, ppc::mtdec),
        (0x801a_9bc0, 2) => (0x6b16_5df1_2a9e_33be, ppc::mtspr::<952>),
        (0x801a_9bd0, 2) => (0xaa35_1fba_4222_234a, ppc::mtspr::<956>),
        (0x801a_9be0, 2) => (0x737c_e604_9785_fc3d, ppc::mtspr::<953>),
        (0x801a_9bf0, 2) => (0x44fd_a9ea_d26a_d844, ppc::mtspr::<954>),
        (0x801a_9c00, 2) => (0x379e_b635_f120_89b9, ppc::mtspr::<957>),
        (0x801a_9c10, 2) => (0x9ee8_ee4c_765c_3d00, ppc::mtspr::<958>),
        (0x801a_9c20, 8) => (0x7edb_7650_7b35_e306, ppc::mffpscr),
        (0x801a_9c40, 10) => (0x1c56_5011_e73e_0c5c, ppc::mtfpscr),
        (0x801a_9c70, 2) => (0x9caf_62be_744c_f4db, ppc::mfspr::<920>),
        (0x801a_9c80, 2) => (0x2552_c9a7_72aa_4cf6, ppc::mtspr::<920>),
        (0x801a_9c90, 3) => (0x731d_b322_de02_841c, ppc::mfspr::<921>),
        (0x801a_9ca0, 2) => (0xb72d_0aa0_0678_bd25, ppc::mtspr::<921>),
        (0x801a_9cb0, 4) => (0x060f_d7f1_d50a_8b89, push_call::<16, 32, 0x801a_9b40>),
        (0x801a_9cc0, 2) => (0x6433_de88_8d0d_43cd, ppc::enable_spec),
        (0x801a_9cc8, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801a_9ce0, 2) => (0x6121_4ad5_f220_93d8, ppc::enable_ni),
        (0x801a_9cf0, 7) => (0x0721_9a41_de66_3d18, ppc::mthid4_enter),
        (0x801a_9d0c, 2) => (0xf942_f112_9d68_f391, ppc::mthid4_store),
        (0x801a_9d2c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // OS console, arena clear and banner report (0x801a_9e70..0x801a_a7f0)
        (0x801a_9e70, 27) => (0xc33a_f109_b632_c321, os_console::decode_ios_date),
        (0x801a_9ee0, 7) => (0xdebd_1d0b_d8ca_a3b8, os_console::type_enter),
        (0x801a_9efc, 3) => (0x6009_a63c_c3bb_7fe2, os_console::type_check_field),
        (0x801a_9f14, 5) => (0xbc0d_681c_b5d0_6d3c, os_console::type_check_flag),
        (0x801a_a040, 2) => (0x1750_db32_2434_e99f, cmp_eq_s::<31, 0, 0x801a_a06c>),
        (0x801a_a048, 2) => (0x36be_d973_8cfb_71e0, cmp_eq_u::<31, 1, 0x801a_a088>),
        (0x801a_a050, 2) => (0x4f84_4cb3_b255_7c35, cmp_eq_u::<31, 2, 0x801a_a0a4>),
        (0x801a_a058, 2) => (0x34f3_2101_910d_83af, cmp_eq_u::<31, 0x10, 0x801a_a0c0>),
        (0x801a_a060, 2) => (0xab28_3020_49f1_003c, cmp_eq_u::<31, 0x11, 0x801a_a0dc>),
        (0x801a_a0dc, 5) => (0xde45_bc70_8836_3a5c, os_console::type_rev_check),
        (0x801a_a0f0, 2) => (0x6596_87cd_2fcb_9e3e, os_console::type_rev_33),
        (0x801a_a120, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801a_a140, 6) => (0x538d_f6ec_a031_2ee6, push_call::<16, 30, 0x801b_3c90>),
        (0x801a_a158, 2) => (0x68ca_dd27_55bb_da09, os_console::arena_sign_bit),
        (0x801a_a164, 2) => (0xb887_9008_cccf_a935, mr_call::<31, 3, 0x801a_beb0>),
        (0x801a_a16c, 2) => (0x25e2_2c9c_e775_186d, os_console::arena_sub::<0x801a_beb0>),
        (0x801a_a174, 3) => (0x3404_5926_08ee_3457, os_console::arena_cap_check),
        (0x801a_a180, 3) => (0xf7ce_be3e_901a_191c, os_console::arena_tail_ptr),
        (0x801a_a190, 2) => (0xd5bb_d599_817d_b1cd, mr_call::<4, 31, 0x801a_c530>),
        (0x801a_a198, 3) => (0x2538_0e2d_8c79_da59, os_console::arena_flush),
        (0x801a_a304, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801a_a320, 6) => (0x5395_52ec_a037_e9e8, push_call::<16, 30, 0x801b_3c90>),
        (0x801a_a338, 2) => (0x68ca_dd27_55bb_da09, os_console::arena_sign_bit),
        (0x801a_a344, 2) => (0xb88e_7c08_ccd5_a5e7, mr_call::<31, 3, 0x801a_bea0>),
        (0x801a_a34c, 2) => (0x25e9_089c_e77a_f9ef, os_console::arena_sub::<0x801a_bea0>),
        (0x801a_a354, 3) => (0x3404_5926_08ee_3457, os_console::arena_cap_check),
        (0x801a_a360, 3) => (0xf7ce_be3e_901a_191c, os_console::arena_tail_ptr),
        (0x801a_a370, 2) => (0xd5b5_b199_8179_08f3, mr_call::<4, 31, 0x801a_c530>),
        (0x801a_a378, 3) => (0x2530_422d_8c72_6107, os_console::arena_flush),
        (0x801a_a4ec, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801a_a510, 3) => (0x8de6_980b_caaf_483e, os_console::app_flag_check),
        (0x801a_a520, 7) => (0x0caf_f68f_99b5_0960, os_console::set_sim_flag),
        (0x801a_a550, 9) => (0x5af1_f724_5f84_cc0c, os_console::banner_enter),
        (0x801a_a578, 4) => (0x1206_5992_3746_b1a9, os_console::banner_header),
        (0x801a_a58c, 2) => (0xa9d1_7489_ac7e_0665, os_console::report_str::<31, 136>),
        (0x801a_a59c, 2) => (0x7b65_6eb5_23ac_d743, os_console::banner_top_nibble),
        (0x801a_a5c0, 2) => (0x57d3_4921_5b12_d348, cmp_eq_u::<3, 0x11, 0x801a_a5e4>),
        (0x801a_a5c8, 2) => (0x1af8_bc82_cb4d_c951, cmp_eq_u::<3, 0x12, 0x801a_a5f4>),
        (0x801a_a5d0, 2) => (0xc02b_9b5f_b538_5707, cmp_eq_u::<3, 0x20, 0x801a_a604>),
        (0x801a_a5d8, 2) => (0x12a4_d4fc_cf29_efb2, cmp_eq_u::<3, 0x100, 0x801a_a614>),
        (0x801a_a624, 3) => (0xa41b_44e4_df02_389a, os_console::banner_type_arg),
        (0x801a_a70c, 8) => (0x587d_ad18_9bb1_0cfe, os_console::banner_ios_ver),
        (0x801a_a730, 18) => (0x3bad_564f_a9c0_ce00, os_console::banner_ios_date),
        (0x801a_a780, 2) => (0x6062_1186_eb9d_d479, mr_call::<30, 3, 0x801b_25c0>),
        (0x801a_a788, 4) => (0x80ea_270b_e8ba_ad48, os_console::banner_mem_mb),
        (0x801a_a7a0, 2) => (0x5f00_c186_ea71_c231, mr_call::<30, 3, 0x801a_be90>),
        (0x801a_a7a8, 4) => (0x7813_8885_6b06_5408, os_console::banner_arena::<440>),
        (0x801a_a7c0, 2) => (0x5f00_f186_ea72_13c1, mr_call::<30, 3, 0x801a_bea0>),
        (0x801a_a7c8, 4) => (0x8496_901c_3349_d054, os_console::banner_arena::<468>),
        (0x801a_a7dc, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // OS exception vectors, Hollywood rev and game name (0x801a_ad60..0x801a_b250)
        (0x801a_ad60, 5) => (0x202c_7313_a90d_e5c9, enter::<64, 0x802d_cd58>),
        (0x801a_ad74, 13) => (0xad98_4c00_c473_5ca5, os_init::exc_check_syscall),
        (0x801a_ada8, 2) => (0x062b_bd74_6889_00c6, os_console::report_str::<30, 1036>),
        (0x801a_adb4, 8) => (0x8c3d_2525_3a43_edbd, os_init::exc_copy_syscall),
        (0x801a_add4, 3) => (0x0df8_8eed_71d8_3fcf, os_init::exc_flush_syscall),
        (0x801a_ade0, 4) => (0x7bce_7fbc_9897_74be, os_init::exc_icache_syscall),
        (0x801a_adf0, 12) => (0xb7b5_dd45_3e69_ce0e, os_init::exc_loop_init),
        (0x801a_ae14, 3) => (0x60fb_a50a_b008_453f, os_init::exc_check_hook),
        (0x801a_ae50, 4) => (0x1659_f0b2_167e_08f0, os_init::exc_patch_num),
        (0x801a_ae60, 2) => (0xd772_e0b6_4e46_b5cb, result::<true, 0x801a_ae8c>),
        (0x801a_ae8c, 5) => (0xc333_f91b_41a5_618e, os_init::exc_nop_setup),
        (0x801a_aea0, 3) => (0x83d9_aef6_98e4_e035, os_init::exc_nop_unroll),
        (0x801a_aedc, 4) => (0x0ae8_ac52_ca65_55c0, os_init::exc_nop_step),
        (0x801a_aeec, 7) => (0xef92_8f23_d070_d0d0, os_init::exc_copy_vec),
        (0x801a_af08, 3) => (0x7d4b_310c_1f57_2de3, os_init::exc_flush_vec),
        (0x801a_af14, 4) => (0x84d4_34f1_c554_4c5c, os_init::exc_icache_vec),
        (0x801a_af24, 3) => (0x1087_ffde_6416_0bd3, os_init::exc_loop_next),
        (0x801a_af30, 32) => (0x1f08_cdb7_d4a7_1b48, os_init::exc_fill_table),
        (0x801a_afb0, 5) => (0xe7f3_7782_96df_fc57, os_init::exc_finish_table),
        (0x801a_afc8, 2) => (0x0159_a115_f59b_b0a4, leave::<64, 0x802d_cda4>),
        (0x801a_afd0, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x801a_b020, 5) => (0xfa79_3e11_b835_755d, os_init::set_exc_handler),
        (0x801a_b040, 4) => (0x49fb_48b3_aee7_5dba, os_init::get_exc_handler),
        (0x801a_b1b0, 4) => (0x0950_4d07_7372_0cc6, os_init::hollywood_rev),
        (0x801a_b1c0, 3) => (0x2c2f_e8fa_4ca7_9032, os_init::register_version),
        (0x801a_b1d0, 5) => (0xd787_fcde_6181_64b6, os_init::gamename_init),
        (0x801a_b1ec, 4) => (0x40ae_e129_b14b_2bd3, os_init::gamename_check),
        (0x801a_b218, 15) => (0x9d1c_9b3e_811e_e41f, os_init::gamename_copy),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn add3(a: u32, b: u32, c: u32) -> (u32, bool) {
    let wide = u64::from(a) + u64::from(b) + u64::from(c);
    (wide as u32, wide > 0xffff_ffff)
}

fn set_ca(c: &mut Cpu, ca: bool) {
    c.xer = (c.xer & !XER_CA) | if ca { XER_CA } else { 0 };
}

fn mulhwu(a: u32, b: u32) -> u32 {
    ((u64::from(a) * u64::from(b)) >> 32) as u32
}

fn cmp_eq_u<const REG: usize, const IMM: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG];
    branch(c, v.cmp(&IMM), v == IMM, TARGET, 8)
}

fn cmp_eq_s<const REG: usize, const IMM: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&IMM), v == IMM, TARGET, 8)
}

fn mr_call<const DST: usize, const SRC: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[DST] = c.gpr[SRC];
    call(c, TARGET, c.pc + 8)
}

fn push_call<const SIZE: u32, const FIRST: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let len = (32 - FIRST as u32 + 4) * 4;
    push::<SIZE, FIRST>(c, m)?;
    call(c, TARGET, c.pc + len)
}
