//! Checked E1 nw4r::snd player, DSP mixer, routing and AxManager blocks.
use super::gx_transform::{available, double, emit, paired, single};
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, result, store, word, Cpu, Mem, Native};
use std::cmp::Ordering;

mod ax_init;
mod ax_update;
mod mixer;
mod player;
mod routing;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // Sound player init and selection sort (0x8025_8b68..0x8025_9e60)
        (0x8025_8b68, 3) => (0x74f0_1e0e_c493_acca, player::check_kind),
        (0x8025_8bac, 2) => (0x69c7_393d_6944_86b5, mr_call::<31, 0x8025_7fc0>),
        (0x8025_8bb4, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8025_8bd0, 6) => (0xaccf_ea35_5928_ccaf, player::get_channel_enter),
        (0x8025_8be8, 2) => (0x715f_19f6_91e1_6d15, player::get_channel_limit),
        (0x8025_8bf0, 5) => (0xb9e1_1079_d763_72a8, player::get_channel_call),
        (0x8025_8c04, 2) => (0x2a64_e726_aee6_5d20, player::get_channel_deref),
        (0x8025_8c1c, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8025_90f0, 7) => (0xc263_2066_527a_ee7f, player::vcall_tail),
        (0x8025_93e0, 5) => (0x033d_7b07_0458_6c56, enter::<48, 0x802d_cd68>),
        (0x8025_93f4, 10) => (0x04f5_d4d7_6559_ba35, player::ctor_args),
        (0x8025_941c, 16) => (0x34e1_4e6a_b7b8_2584, player::ctor_fields),
        (0x8025_945c, 7) => (0xa130_b72d_0318_8ee1, player::ctor_loop1_init),
        (0x8025_9468, 4) => (
            0x028f_2d93_8ff0_7f3e,
            player::ctor_loop_call::<12, 248, 0x8025_37d0>,
        ),
        (0x8025_9478, 2) => (0xb281_e588_8b21_bc34, stack_ptr_call::<12, 0x8025_37e0>),
        (0x8025_9480, 4) => (
            0x04ac_ec68_8ddc_4b24,
            player::ctor_loop_step::<268, 0x8025_9468>,
        ),
        (0x8025_9490, 6) => (0x97f6_36a0_3383_6e03, player::ctor_loop2_init),
        (0x8025_9498, 4) => (
            0x8f10_2cc6_6e04_fa73,
            player::ctor_loop_call::<8, 8824, 0x8025_f2b0>,
        ),
        (0x8025_94a8, 2) => (0xa978_5310_f0b3_c0f3, stack_ptr_call::<8, 0x8025_f2c0>),
        (0x8025_94b0, 4) => (
            0xe678_beb9_e3b3_48f5,
            player::ctor_loop_step::<48, 0x8025_9498>,
        ),
        (0x8025_94c0, 3) => (0xc627_fee0_2d77_6411, leave_ret::<48, 24, 0x802d_cdb4>),
        (0x8025_94cc, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8025_9ae0, 5) => (0x0325_7f07_0443_e141, enter::<48, 0x802d_cd6c>),
        (0x8025_9af4, 10) => (0xe978_5e5f_c370_b626, player::sort_setup),
        (0x8025_9b1c, 2) => (0x8d98_93dd_7a36_6032, player::sort_size_check),
        (0x8025_9b24, 2) => (
            0x1dbf_d15f_1c60_3da0,
            player::cmpl_regs::<27, 28, true, 0x8025_9e48>,
        ),
        (0x8025_9b2c, 2) => (0xdc27_cfc8_4a5b_d3e9, player::sort_last),
        (0x8025_9b34, 3) => (0x1123_0420_906e_1a7a, player::sort_outer_head),
        (0x8025_9b40, 2) => (0x6a25_66b3_8267_25c7, player::sort_inner_init),
        (0x8025_9b48, 5) => (0x192d_797c_f315_af26, player::sort_compare_call),
        (0x8025_9b5c, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8025_9b68>),
        (0x8025_9b64, 4) => (0x4e16_6460_0319_2176, player::sort_inner_step::<true>),
        (0x8025_9b68, 3) => (0xfba4_64d6_4e01_1727, player::sort_inner_step::<false>),
        (0x8025_9b6c, 2) => (
            0x7f9d_7a00_16d2_3f6e,
            player::cmpl_regs::<26, 28, false, 0x8025_9b48>,
        ),
        (0x8025_9b74, 2) => (
            0x9f40_7ef9_7260_9a93,
            player::cmpl_regs::<31, 27, true, 0x8025_9b8c>,
        ),
        (0x8025_9b7c, 7) => (0x685c_d554_46ae_982f, player::sort_swap_step),
        (0x8025_9b8c, 3) => (0xca45_c6af_133d_f2cf, player::sort_outer_step),
        (0x8025_9b90, 2) => (
            0x66b6_9885_b644_1551,
            player::cmpl_regs::<27, 30, false, 0x8025_9b34>,
        ),
        (0x8025_9e48, 2) => (0xaedb_edaa_601e_7367, leave::<48, 0x802d_cdb8>),
        (0x8025_9e50, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // DSP GQR init, mixer params and send setters (0x8025_eeb0..0x8025_f5f0, 0x8025_fd50..0x8025_fe20)
        (0x8025_eeb0, 7) => (0x79c0_5cd1_c442_9f5a, mixer::init_enter),
        (0x8025_eecc, 2) => (0x1750_b732_2434_ac73, cmp_reg_zero::<31, true, 0x8025_eedc>),
        (0x8025_eee0, 19) => (0x7af0_aefa_7ed4_6759, mixer::init_gqrs),
        (0x8025_ef2c, 2) => (0xd772_d8b6_4e46_a833, result::<true, 0x8025_ef50>),
        (0x8025_ef50, 3) => (0x0000_3fbb_4867_372c, mixer::init_default_name),
        (0x8025_ef8c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8025_efa0, 2) => (0xf4f4_4073_2afc_2b48, mixer::tail_2047),
        (0x8025_f2b0, 2) => (0x8670_1fc5_8e01_0a0a, mixer::store_ptr_ret),
        (0x8025_f2c0, 3) => (0x9367_c7e8_eeba_ee6a, mixer::deref_beqlr),
        (0x8025_f2cc, 25) => (0x7552_0e28_81f3_9061, mixer::clear_params),
        (0x8025_f420, 5) => (0x3250_8bdd_aaa3_f799, mixer::reset_fx_buf),
        (0x8025_f440, 8) => (0x1001_1363_444f_2849, mixer::set_fx_param),
        (0x8025_f460, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8025_f470, 7) => (0x809a_167d_5fda_8635, mixer::fx_wrap_enter::<0x801c_66e0>),
        (0x8025_f48c, 8) => (0x6a93_a1db_6ea1_cd93, mixer::fx_wrap_exit::<0>),
        (0x8025_f4b0, 7) => (0x809a_067d_5fda_6b05, mixer::fx_wrap_enter::<0x801c_6710>),
        (0x8025_f4cc, 9) => (0xf6f4_f2db_8013_0e04, mixer::fx_wrap_exit::<1>),
        (0x8025_f530, 7) => (0x8059_427d_5fa3_3a04, mixer::fx_wrap_enter::<0x801c_6450>),
        (0x8025_f54c, 9) => (0xf6f4_f2db_8013_0e04, mixer::fx_wrap_exit::<1>),
        (0x8025_f5b0, 7) => (0x8056_4e7d_5fa1_1891, mixer::fx_wrap_enter::<0x801c_6460>),
        (0x8025_f5cc, 9) => (0xf6f4_f2db_8013_0e04, mixer::fx_wrap_exit::<1>),
        (0x8025_fd50, 4) => (
            0x5b05_de88_1f6f_1886,
            mixer::check_first_ptr::<7, 6, 0x8025_fd70>,
        ),
        (0x8025_fd60, 3) => (0xf64f_4453_8f93_0517, word_eq_zero::<3, 4, 0x8025_fd70>),
        (0x8025_fd6c, 3) => (
            0xad30_2a6c_7c6b_58bb,
            mixer::li_one_cmp_zero::<6, 0x8025_fdb8>,
        ),
        (0x8025_fd78, 2) => (0x99ec_a5f3_f14e_e4bd, mixer::check_send_index),
        (0x8025_fd80, 2) => (
            0x3f3f_0fe7_04d9_3cb2,
            mixer::cmp_reg_ge_zero::<5, 0x8025_fd9c>,
        ),
        (0x8025_fd88, 5) => (0xed11_4997_990d_919f, mixer::store_send_neg1),
        (0x8025_fd9c, 3) => (
            0x4f32_983a_2f51_831f,
            mixer::cmp_half_ge::<7, 5, 0x8025_fdb8>,
        ),
        (0x8025_fda8, 4) => (0xfe37_3db5_eb45_2194, mixer::store_send_val),
        (0x8025_fdc0, 4) => (
            0xb87b_d025_f214_66a5,
            mixer::check_first_ptr::<6, 5, 0x8025_fde0>,
        ),
        (0x8025_fdd0, 3) => (0xf64f_4453_8f93_0517, word_eq_zero::<3, 4, 0x8025_fde0>),
        (0x8025_fddc, 3) => (
            0xe6b8_441e_e9e7_a5fe,
            mixer::li_one_cmp_zero::<5, 0x8025_fe20>,
        ),
        (0x8025_fde8, 2) => (
            0x073b_9746_3bce_e23d,
            mixer::cmp_reg_ge_zero::<4, 0x8025_fe04>,
        ),
        (0x8025_fe04, 3) => (
            0x0ee5_47a9_7902_7f7f,
            mixer::cmp_half_ge::<6, 4, 0x8025_fe20>,
        ),
        (0x8025_fe10, 4) => (0x48b8_7c44_a223_0baa, mixer::store_main_send),
        // FX routing table initialization (0x8025_f6d0..0x8025_fac8)
        (0x8025_f6d0, 5) => (0x7479_aaac_2477_82d1, enter::<336, 0x802d_cd64>),
        (0x8025_f6e4, 10) => (0x22b9_8f68_5aee_376f, routing::init_header),
        (0x8025_f70c, 16) => (0x9c40_1dd7_b818_df4b, routing::clear_entry_loop),
        (0x8025_f740, 3) => (0x1760_120d_ee85_702a, routing::clear_entry_test),
        (0x8025_f74c, 18) => (0x5158_0554_e1e9_7e4a, routing::setup_defaults),
        (0x8025_f794, 4) => (0x7c5c_a3f1_2c74_80f6, routing::zero_stack_buf::<0xa0, 164>),
        (0x8025_f7a4, 4) => (0xf472_6dd9_8444_57fe, routing::zero_stack_buf::<0x5c, 96>),
        (0x8025_f7b4, 4) => (0x2175_9e0f_962d_9786, routing::zero_stack_buf::<0x18, 28>),
        (0x8025_f7c4, 5) => (0x7e4d_0f1d_a747_7291, routing::load_base_param),
        (0x8025_f7d8, 5) => (0x86d2_7af3_d5a5_5e73, routing::set_scale_call::<232>),
        (0x8025_f7ec, 8) => (0x2857_28ab_a499_cd62, routing::set_delay_call::<0xe4, 232>),
        (0x8025_f80c, 8) => (0xecfd_0ef4_48be_5c1b, routing::set_bus0_stage1),
        (0x8025_f82c, 9) => (0x68a1_1773_b0d6_b2f3, routing::set_bus0_stage2),
        (0x8025_f850, 8) => (
            0xf38f_8374_d1ad_1a05,
            routing::mark_and_copy::<0xe4, 164, 12, 5>,
        ),
        (0x8025_f870, 5) => (0x33fc_2f41_c06b_b607, routing::set_scale_call::<164>),
        (0x8025_f884, 8) => (
            0x02fd_46eb_4802_9525,
            routing::mark_and_copy::<0xa0, 96, 8, 4>,
        ),
        (0x8025_f8a4, 5) => (0xd317_8034_5bee_2c87, routing::set_scale_call::<96>),
        (0x8025_f8b8, 8) => (0x67dc_2fdb_6956_209b, routing::set_delay_call::<0x5c, 96>),
        (0x8025_f8d8, 12) => (0x6cbe_5323_5b6c_4609, routing::set_bus2_filter),
        (0x8025_f908, 10) => (0x1cc8_1a3b_dadb_b1be, routing::finish_bus_flags),
        (0x8025_f930, 4) => (
            0xcc83_d5cc_05fc_fff8,
            routing::check_slot_ptr::<0, 228, 0x8025_f958>,
        ),
        (0x8025_f940, 6) => (0x644c_6fc9_97a9_fbc8, routing::copy_slot::<0xe4, 232>),
        (0x8025_f958, 12) => (
            0x4d43_4585_22b1_cb51,
            routing::copy_four_and_cmp::<0, 1, 0x8025_f9d8>,
        ),
        (0x8025_f988, 5) => (
            0x8316_47ef_1cc5_1141,
            routing::check_slot_ptr::<68, 160, 0x8025_f9b4>,
        ),
        (0x8025_f99c, 6) => (0x3142_b903_1cdb_17b4, routing::copy_slot::<0xa0, 164>),
        (0x8025_f9b4, 12) => (
            0x9dc6_e3c9_6490_5768,
            routing::copy_four_and_cmp::<4, 2, 0x8025_fa34>,
        ),
        (0x8025_f9e4, 5) => (
            0x4ab4_2dc8_44a4_8191,
            routing::check_slot_ptr::<136, 92, 0x8025_fa10>,
        ),
        (0x8025_f9f8, 6) => (0xdf81_b423_ba25_0400, routing::copy_slot::<0x5c, 96>),
        (0x8025_fa10, 18) => (0x98e1_f4d4_cee6_ebe7, routing::copy_bus2_and_init_loop),
        (0x8025_fa58, 4) => (0xe218_f777_1ba9_0cd9, routing::loop_check_slot),
        (0x8025_fa68, 6) => (0x0063_4541_dc1a_7bdd, routing::copy_slot::<0x18, 28>),
        (0x8025_fa80, 12) => (0x9d2a_296d_4054_d5ae, routing::loop_copy_and_step),
        (0x8025_faa4, 3) => (0xc388_7089_5ced_3593, routing::loop_test),
        (0x8025_fab0, 3) => (0x4bd4_2133_ddbb_c843, leave_ret::<336, 31, 0x802d_cdb0>),
        (0x8025_fabc, 4) => (0x92c7_bc23_3d64_c9c2, finish::<336>),
        // AxManager ctor, singleton and initialization (0x8026_05d0..0x8026_0a74)
        (0x8026_05d0, 32) => (0x861a_08f9_ea1c_097b, ax_init::ctor_part1),
        (0x8026_0650, 7) => (0xaa45_4556_d687_bdc1, ax_init::ctor_part2),
        (0x8026_066c, 5) => (
            0x46a4_1d0a_17be_aba4,
            ax_init::ramp_loop_setup::<7, 0x8026_0698>,
        ),
        (0x8026_0680, 6) => (
            0x85c3_31fb_388a_f821,
            ax_init::ramp_loop_body::<7, 6, 0x8026_0680>,
        ),
        (0x8026_0698, 10) => (0x1f83_755d_ab02_7766, ax_init::ctor_ramp2_head),
        (0x8026_06c0, 5) => (
            0xd336_9e2f_4747_72a3,
            ax_init::ramp_loop_setup::<6, 0x8026_06ec>,
        ),
        (0x8026_06d4, 6) => (
            0x7f4d_6d44_0e74_d7e2,
            ax_init::ramp_loop_body::<6, 5, 0x8026_06d4>,
        ),
        (0x8026_06ec, 8) => (0x1272_cc6d_a576_bcc5, ax_init::ctor_array_call),
        (0x8026_070c, 32) => (0x965b_9cf1_5d72_bb44, ax_init::ctor_part3),
        (0x8026_078c, 21) => (0xcc31_b916_e726_689a, ax_init::ctor_part4),
        (0x8026_07e0, 6) => (0xedd6_2fe3_80a5_8a03, ax_init::list_ctor),
        (0x8026_0860, 7) => (0x812a_d504_1aef_862d, ax_init::singleton_enter),
        (0x8026_087c, 3) => (0x590c_1aa8_6cdc_27b7, ax_init::singleton_construct),
        (0x8026_0888, 6) => (0x8df0_917a_bf8b_d185, ax_init::singleton_dtor),
        (0x8026_08a0, 9) => (0x6492_f812_484d_eb1d, ax_init::singleton_exit::<true>),
        (0x8026_08a8, 7) => (0x573d_6be2_067e_d38b, ax_init::singleton_exit::<false>),
        (0x8026_0950, 10) => (0x88b0_827e_3d6c_e009, ax_init::init_enter),
        (0x8026_0978, 5) => (0x7751_80fb_4328_f8a8, ax_init::init_zero_buf),
        (0x8026_098c, 3) => (0x9b18_6ad8_56a4_628a, ax_init::init_flush_buf),
        (0x8026_0998, 4) => (0x26b5_af8d_d663_a9aa, ax_init::init_disable_irq),
        (0x8026_09a8, 4) => (0x33df_2f82_4ad5_8d46, ax_init::init_save_irq_aux0),
        (0x8026_09b8, 3) => (
            0x330c_94f4_f7df_b735,
            ax_init::aux_pair_call::<220, 232, 0x801a_0e10>,
        ),
        (0x8026_09c4, 3) => (
            0xdc62_edc5_d969_f721,
            ax_init::aux_pair_call::<224, 236, 0x801a_0e30>,
        ),
        (0x8026_09d0, 3) => (
            0xf389_eacb_030f_7b33,
            ax_init::zero_pair_call::<0x801a_0ca0>,
        ),
        (0x8026_09dc, 3) => (
            0xf38c_f2cb_0311_bea2,
            ax_init::zero_pair_call::<0x801a_0d10>,
        ),
        (0x8026_09e8, 3) => (
            0xf38c_86cb_0311_071e,
            ax_init::zero_pair_call::<0x801a_0d80>,
        ),
        (0x8026_09f4, 3) => (0xabcc_fe8b_6898_622a, ax_init::init_register_cb),
        (0x8026_0a00, 6) => (0xb45c_4719_75bd_7f1e, ax_init::init_clear_table),
        (0x8026_0a18, 15) => (0x8d0b_ded8_7fa5_847b, ax_init::init_fill_table),
        (0x8026_0a54, 2) => (0xad65_a2af_6c40_f41a, ax_init::init_restore_irq),
        (0x8026_0a5c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // AxManager volume update and callback append (0x8026_0a80..0x8026_0f18)
        (0x8026_0a80, 5) => (0x7370_f0c9_67b3_921c, ax_update::get_vol_check),
        (0x8026_0a94, 2) => (
            0xd63c_4522_6ebd_3588,
            ax_update::lfs_branch::<3, 1, 0x20, 0x8026_0ae4>,
        ),
        (0x8026_0ae4, 2) => (0x1583_755f_dabd_206c, ax_update::get_vol_ret),
        (0x8026_0af0, 29) => (0x15cf_8e69_38e4_d52e, ax_update::update_enter::<true>),
        (0x8026_0b00, 25) => (0x8d9d_f965_bf86_63de, ax_update::update_enter::<false>),
        (0x8026_0b50, 5) => (0x04a7_0d01_fd9a_a444, ax_update::aux_loop_check1),
        (0x8026_0b80, 4) => (
            0xe593_87d2_06d8_f078,
            ax_update::cmp_pair_ge::<31, 0x60, 0x5c, 0x8026_0bc8>,
        ),
        (0x8026_0bc8, 2) => (0x2212_2342_d76a_73ff, cmp_reg_zero::<4, true, 0x8026_0d00>),
        (0x8026_0d00, 4) => (0x69e3_7ff7_3370_8bc5, ax_update::aux_loop_step),
        (0x8026_0d10, 4) => (
            0xe84a_e9e3_fe07_22b4,
            ax_update::cmp_pair_ge::<29, 0x28, 0x24, 0x8026_0d44>,
        ),
        (0x8026_0d44, 4) => (
            0x4bba_6387_9e9e_95d8,
            ax_update::cmp_pair_ge::<29, 0x48, 0x44, 0x8026_0d6c>,
        ),
        (0x8026_0d6c, 4) => (
            0xca24_f0b6_1de5_2d98,
            ax_update::cmp_pair_ge::<29, 0x38, 0x34, 0x8026_0d94>,
        ),
        (0x8026_0d94, 4) => (
            0xdbd7_be25_93fe_6ca0,
            ax_update::cmp_pair_lt::<29, 0x34, 0x38, 0x8026_0dac>,
        ),
        (0x8026_0da4, 2) => (
            0x7bc8_0122_fb2f_620e,
            ax_update::lfs_branch::<29, 5, 0x30, 0x8026_0de8>,
        ),
        (0x8026_0de8, 4) => (
            0x3d71_8d90_26e1_1880,
            ax_update::cmp_pair_lt::<29, 0x44, 0x48, 0x8026_0e00>,
        ),
        (0x8026_0df8, 2) => (
            0x5d4c_9808_01d4_f2fe,
            ax_update::lfs_branch::<29, 0, 0x40, 0x8026_0e3c>,
        ),
        (0x8026_0e3c, 4) => (0x5edb_077a_b1aa_3ae2, ax_update::clamp_max),
        (0x8026_0e50, 3) => (0x6357_5dc9_10bb_51a4, ax_update::clamp_min),
        (0x8026_0e60, 8) => (0x92b5_68cd_ea63_1d0d, ax_update::set_master_vol),
        (0x8026_0e80, 15) => (0x1cc7_de49_e3e4_680e, ax_update::update_exit),
        (0x8026_0ec0, 2) => (0x0f46_5200_b4b0_bb46, ax_update::get_zero_buf),
        (0x8026_0ed0, 10) => (0x2b03_cb76_c879_b510, ax_update::append_enter),
        (0x8026_0ef8, 8) => (0x0587_2341_a38c_bf37, ax_update::append_body),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// Predict a 32-bit RAM read after pending writes before committing any of them,
// handling cached/uncached mirrors and partial overlap.
fn word_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<u32> {
    let src = m.ram(addr, 4)?;
    let mut bytes: [u8; 4] = src.try_into().ok()?;
    for &(dst, data) in writes {
        let target = m.ram(dst, data.len())?;
        for (i, b) in target.iter().enumerate() {
            if let Some(j) = src.iter().position(|p| std::ptr::eq(p, b)) {
                bytes[j] = data[i];
            }
        }
    }
    Some(u32::from_be_bytes(bytes))
}

fn cmp_reg_zero<const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}

fn mr_call<const SRC: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    call(c, TARGET, c.pc + 8)
}

fn stack_ptr_call<const OFF: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(OFF);
    call(c, TARGET, c.pc + 8)
}

fn leave_ret<const SIZE: u32, const REG: usize, const LOAD: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(SIZE);
    c.gpr[3] = c.gpr[REG];
    call(c, LOAD, c.pc + 12)
}

fn word_eq_zero<const BASE: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, TARGET, 12)
}
