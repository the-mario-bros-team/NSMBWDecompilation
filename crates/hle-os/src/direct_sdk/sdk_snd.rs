//! Checked E1 sound manager, voice driver and scene playback blocks.
use super::wpad::call;
use super::{branch, byte, pop, push, result, word, Cpu, Mem, Native};
use std::cmp::Ordering;

mod driver;
mod manager;
mod playback;
mod scene;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // Sound static init, voice driver and channel update loops (0x8019_0f00..0x8019_4608)
        (0x8019_0f00, 9) => (0x1840_242e_9f6b_5946, driver::sinit_entry),
        (0x8019_0f24, 3) => (
            0xc7c2_e671_9c9e_52b8,
            driver::init_ctor::<30, 0x8037_8064, 0x8018_b080>,
        ),
        (0x8019_0f30, 6) => (
            0x8949_a902_a06e_4b0c,
            driver::register_dtor::<30, 32668, 0x8018_b090, 0x8037_8048>,
        ),
        (0x8019_0f48, 6) => (0x31c1_639a_1e2d_bbf3, driver::sinit_second),
        (0x8019_0f60, 3) => (
            0x01c5_d0f2_907e_a07c,
            driver::init_ctor::<31, 0x8037_806c, 0x8018_b5e0>,
        ),
        (0x8019_0f6c, 6) => (
            0x7527_48eb_2693_33ea,
            driver::register_dtor::<31, 32660, 0x8018_b5f0, 0x8037_8054>,
        ),
        (0x8019_0f84, 8) => (0x0edc_3ad2_1f45_1728, driver::sinit_exit),
        (0x8019_1d20, 9) => (0xd61d_d17f_9ecc_8506, driver::voice_enter),
        (0x8019_1d44, 15) => (0x4469_15f7_8961_b878, driver::voice_probe::<true>),
        (0x8019_1d68, 6) => (0x7055_bd0d_e177_886b, driver::voice_probe::<false>),
        (0x8019_27fc, 2) => (0x5203_5520_1c6f_973b, driver::voice_next),
        (0x8019_2804, 5) => (0x0e1f_ac18_7551_6678, driver::voice_exit),
        (0x8019_2a70, 8) => (0x14af_5b41_7d46_0878, driver::update_enter),
        (0x8019_2a90, 3) => (0x2452_860b_1c82_d97c, driver::update_first),
        (0x8019_2a94, 2) => (0x1e8c_b622_76bf_1343, mr_call::<31, 0x8019_3f00>),
        (0x8019_2a9c, 3) => (0x3124_7fad_83c6_8b0b, driver::update_step),
        (0x8019_2aa8, 3) => (0x3c55_a472_4460_4d78, driver::update_list),
        (0x8019_2ac0, 2) => (
            0x9912_7529_e0d9_5cb5,
            cmp_reg_zero::<31, false, 0x8019_2ab4>,
        ),
        (0x8019_2ac8, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8019_3f00, 12) => (0xa81a_59cf_a659_8b9f, driver::channel_entry),
        (0x8019_3fd8, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8019_44a0, 13) => (0x900b_0907_de72_5337, driver::list_enter),
        (0x8019_4600, 2) => (
            0x61d7_5689_1879_18bb,
            cmp_reg_zero::<30, false, 0x8019_44dc>,
        ),
        (0x8019_4608, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        // SndAudioMgr creation, setup and frame calc (0x8019_4950..0x8019_4d24)
        (0x8019_4950, 6) => (
            0x0b48_c07f_4b4b_6be5,
            singleton_check::<0x51f8, 0x8019_4988>,
        ),
        (0x8019_4968, 2) => (0xf426_38ce_2ce7_f859, li_call::<2416, 0x802b_9210>),
        (0x8019_4970, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8019_497c>),
        (0x8019_497c, 8) => (0x9bb0_a829_2857_edb2, singleton_store::<0x51f8, 2268>),
        (0x8019_49b0, 7) => (0x23e3_5b47_4cec_0320, ctor_entry::<30, 0x802d_46e0>),
        (0x8019_49cc, 10) => (0x1d06_98de_675d_81b2, manager::ctor_vtables),
        (0x8019_49f4, 32) => (0xc97d_2334_f0b3_59d0, manager::ctor_fields),
        (0x8019_4a74, 13) => (0x6a16_00a6_44d2_12a1, manager::ctor_finish),
        (0x8019_4b90, 10) => (0x9de6_1de1_a961_a467, manager::setup_enter),
        (0x8019_4bb8, 3) => (0x5e8a_b117_1cec_751b, manager::setup_base),
        (0x8019_4bcc, 3) => (0x7af3_b16b_568a_d917, manager::setup_mode),
        (0x8019_4bf0, 5) => (0xbdd7_5236_37b9_4b5c, manager::setup_heap),
        (0x8019_4c04, 2) => (0x5ea8_101c_80aa_95b5, li_call::<1, 0x802b_9210>),
        (0x8019_4c0c, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8019_4c18>),
        (0x8019_4c18, 2) => (0xc060_242f_fef4_ba8d, manager::setup_store),
        (0x8019_4c20, 3) => (0x6e12_86c7_b095_c175, manager::setup_volume),
        (0x8019_4c2c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8019_4c50, 7) => (0x4040_fe47_5daa_516c, ctor_entry::<30, 0x802d_6560>),
        (0x8019_4c6c, 2) => (0xb004_04c2_bbb1_f305, sda_call::<0x51d0, 0x8019_df40>),
        (0x8019_4c78, 2) => (0x5460_330b_d1c4_efd6, mr_call::<30, 0x8019_55f0>),
        (0x8019_4c80, 3) => (
            0xd744_8435_f90a_12a0,
            field_cr1_eq::<30, 3, 0x910, 0x8019_4cc0>,
        ),
        (0x8019_4c8c, 3) => (
            0x3271_af81_6f8e_d7ee,
            byte_eq_zero::<30, 0x8f2, 0x8019_4cc0>,
        ),
        (0x8019_4c98, 2) => (0x62ff_b5db_8d2e_1ab5, manager::calc_cr1_branch),
        (0x8019_4ca4, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8019_4cb0>),
        (0x8019_4cb0, 2) => (
            0x99fc_0729_e19f_05be,
            cmp_reg_zero::<31, false, 0x8019_4cc0>,
        ),
        (0x8019_4cb8, 2) => (0xa318_8692_2f11_cbaa, manager::calc_flag_true),
        (0x8019_4cc0, 3) => (0x9bf0_f636_423e_307b, li_zero_cmp::<false, 0x8019_4cd8>),
        (0x8019_4cc4, 2) => (0x876f_cf4c_ed8c_b5c3, cmp_reg_zero::<0, false, 0x8019_4cd8>),
        (0x8019_4ccc, 3) => (
            0xeabf_e58b_1a54_bca9,
            word_eq_zero::<30, 0x908, 0x8019_4ce8>,
        ),
        (0x8019_4cd8, 2) => (0xb029_70c2_bbd1_c6c6, sda_call::<0x51d0, 0x8019_ea20>),
        (0x8019_4ce0, 2) => (0xa747_634f_9628_7f3a, manager::calc_store_flag),
        (0x8019_4ce8, 4) => (0xbb10_992c_34b7_886d, manager::calc_clear_flag),
        (0x8019_4cf0, 2) => (0x541b_bb0b_d18a_5722, mr_call::<30, 0x8019_6af0>),
        (0x8019_4cf8, 2) => (0x544f_9f0b_d1b7_3427, mr_call::<30, 0x8019_5990>),
        (0x8019_4d00, 3) => (0x1b37_83db_5231_2aed, manager::calc_update_mode),
        (0x8019_4d0c, 2) => (0x5452_5f0b_d1b8_fd3e, mr_call::<30, 0x8019_5a20>),
        (0x8019_4d14, 2) => (0x5426_2b0b_d193_69f7, mr_call::<30, 0x8019_6580>),
        (0x8019_4d1c, 2) => (0x5407_5b0b_d179_0af8, mr_call::<30, 0x8019_6470>),
        (0x8019_4d24, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // Playback state, handles and countdown helpers (0x8019_55f0..0x8019_72d0)
        (0x8019_55f0, 8) => (0x085f_6ed6_fead_7174, playback::timer_enter),
        (0x8019_574c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8019_5990, 9) => (0x174f_e8d0_1f61_8e75, playback::pause_enter),
        (0x8019_59b4, 4) => (0xa182_bf61_8f10_b980, playback::pause_handle),
        (0x8019_59c4, 4) => (0x06d8_e394_b9b6_0e06, playback::pause_vcall),
        (0x8019_59d4, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8019_59e0>),
        (0x8019_59e0, 2) => (0x1750_c732_2434_c7a3, cmp_reg_zero::<31, true, 0x8019_5a00>),
        (0x8019_5a00, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8019_5a20, 10) => (
            0x8ac2_9e41_87c6_eb93,
            playback::push_cr1_eq::<48, 29, 31, 0x910, 0x8019_5a80>,
        ),
        (0x8019_5a48, 3) => (0x1138_258c_c845_acbd, byte_eq_zero::<3, 0x8f2, 0x8019_5a80>),
        (0x8019_5a80, 3) => (0x7524_d429_17ad_05e7, li_zero_cmp::<true, 0x8019_5bd0>),
        (0x8019_5bd0, 7) => (0x0b66_2552_6ed4_a1ee, pop::<48, 29>),
        (0x8019_6410, 8) => (0x1689_7bb2_439a_fa6a, playback::handle_enter),
        (0x8019_6430, 3) => (0x1c6b_175e_4210_5b35, word_eq_zero::<1, 8, 0x8019_6448>),
        (0x8019_643c, 3) => (0x05f5_9f99_758e_c885, playback::handle_flag),
        (0x8019_644c, 2) => (0xb805_1510_f828_6866, stack_ptr_call::<8, 0x8027_fd50>),
        (0x8019_6454, 6) => (0xfb2d_f251_bbc4_44fb, pop_ret_r31::<32>),
        (0x8019_6470, 6) => (0x6128_62a2_e468_3c22, ctor_entry::<31, 0x8019_6410>),
        (0x8019_6488, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x8019_64a8>),
        (0x8019_64a8, 2) => (0x69de_d53d_6958_6eaa, mr_call::<31, 0x8019_6410>),
        (0x8019_64b0, 2) => (0xb0a3_20a9_23b2_48e6, result::<false, 0x8019_64cc>),
        (0x8019_64b8, 3) => (
            0xc4ee_b2dc_c593_13fa,
            byte_eq_zero::<31, 0x96c, 0x8019_64cc>,
        ),
        (0x8019_64cc, 2) => (0x69de_b13d_6958_317e, mr_call::<31, 0x8019_6410>),
        (0x8019_64d4, 6) => (0x1188_5a2a_2fa4_44d2, playback::handle_store_exit),
        (0x8019_6580, 4) => (0xc06f_29d7_4e21_7085, playback::countdown_step),
        (0x8019_6690, 9) => (
            0xcf77_37ff_23db_7c4c,
            playback::push_cr1_eq::<16, 30, 30, 0x904, 0x8019_66ec>,
        ),
        (0x8019_66ec, 3) => (0x9bf1_3236_423e_966f, li_zero_cmp::<false, 0x8019_6750>),
        (0x8019_66f8, 3) => (
            0xd744_8435_f90a_12a0,
            field_cr1_eq::<30, 3, 0x910, 0x8019_6738>,
        ),
        (0x8019_6738, 3) => (0x9bf0_f636_423e_307b, li_zero_cmp::<false, 0x8019_6750>),
        (0x8019_6744, 3) => (
            0xeabf_bd8b_1a54_78b1,
            word_eq_zero::<30, 0x908, 0x8019_6778>,
        ),
        (0x8019_6778, 7) => (0x1aeb_5ca2_dd2c_e4c6, pop_ret_imm::<16, 30, 0>),
        (0x8019_6820, 2) => (0xfc39_68ee_c203_de77, playback::read_flag),
        (0x8019_6830, 9) => (
            0xe467_3e97_439e_eeb8,
            playback::push_cr1_eq::<32, 30, 30, 0x910, 0x8019_688c>,
        ),
        (0x8019_688c, 3) => (0x7521_3629_17a9_c396, li_zero_cmp::<true, 0x8019_68a4>),
        (0x8019_68a4, 2) => (0x0578_d872_71e8_574d, li_r3_zero_b::<0x8019_6990>),
        (0x8019_6990, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x8019_69b0, 9) => (0x847b_e637_94fb_ddd4, playback::scene_id_check),
        (0x8019_69e0, 2) => (0x0578_c072_71e8_2e85, li_r3_zero_b::<0x8019_6ad4>),
        (0x8019_6ad4, 5) => (0x0a71_ae36_d514_3b3a, pop::<32, 31>),
        (0x8019_6af0, 3) => (0x6f2d_6907_fb88_d89a, byte_eq_zero::<3, 0x940, 0x8019_6b24>),
        (0x8019_6b24, 3) => (0x44d2_0c42_0943_972c, playback::clear_flag_ret),
        (0x8019_6b90, 2) => (0x220e_d542_d767_b99e, cmp_reg_zero::<4, true, 0x8019_6ba8>),
        (0x8019_6ba8, 3) => (0xd6c2_8479_58fd_9830, playback::mode_flag_ret),
        (0x8019_72d0, 2) => (0xc866_053e_80da_6590, playback::thunk_base),
        // Scene sound singletons, start/stop and fade updates (0x8019_b180..0x8019_e8c0)
        (0x8019_b180, 6) => (
            0xad0d_83b4_1a75_2521,
            singleton_check::<0x51e0, 0x8019_b1b4>,
        ),
        (0x8019_b198, 2) => (0xc068_9b9f_ccbf_b301, li_call::<16, 0x802b_9210>),
        (0x8019_b1a0, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8019_b1ac>),
        (0x8019_b1ac, 7) => (0xbff3_1508_6824_5457, singleton_store::<0x51e0, 0>),
        (0x8019_b1e0, 6) => (0x6762_f88d_c9e4_fd50, ctor_entry::<31, 0x802b_a2d0>),
        (0x8019_b1f8, 4) => (0xfcd0_aa3b_c291_f490, scene::ctor_a_vtbl),
        (0x8019_b208, 6) => (0xf5bc_5a1d_146c_bc8b, pop_ret_r31::<16>),
        (0x8019_b440, 6) => (
            0xe36a_664e_679d_7ef9,
            singleton_check::<0x51d8, 0x8019_b474>,
        ),
        (0x8019_b458, 2) => (0x6e04_dd9b_16f4_5938, li_call::<88, 0x802b_9210>),
        (0x8019_b460, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8019_b46c>),
        (0x8019_b46c, 7) => (0x1598_96b6_78b7_f69f, singleton_store::<0x51d8, 0>),
        (0x8019_b4a0, 6) => (0x66fd_3c8d_c98e_bdaa, ctor_entry::<31, 0x802b_a2d0>),
        (0x8019_b4b8, 5) => (0x975a_534c_85f1_7ba5, scene::ctor_b_vtbl),
        (0x8019_b4cc, 6) => (0xf5bc_5a1d_146c_bc8b, pop_ret_r31::<16>),
        (0x8019_b4f0, 27) => (0x2360_27f6_f645_83b5, scene::ctor_b_fields),
        (0x8019_b660, 18) => (0x65ed_9c80_04b2_4c1c, scene::start_enter),
        (0x8019_b6ac, 9) => (0x1f00_470d_69cc_8dfc, scene::start_vcall),
        (0x8019_b6d0, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8019_b6e0>),
        (0x8019_b6e0, 3) => (0xe751_8efe_c519_f03f, scene::start_player),
        (0x8019_b6ec, 2) => (0xb0a6_8ea9_23b5_39a7, result::<false, 0x8019_b860>),
        (0x8019_b860, 8) => (0x4e41_1d0b_37d5_256d, pop_ret_imm::<32, 29, 1>),
        (0x8019_b9c0, 5) => (0x9986_081a_723a_e987, scene::guard_enter),
        (0x8019_b9d8, 5) => (0x72d7_0d8a_a9d0_d2a1, scene::guard_exit),
        (0x8019_bba0, 9) => (0xcd01_3856_bb64_0946, scene::stop_enter),
        (0x8019_bbc4, 2) => (0xb0a3_44a9_23b2_8612, result::<false, 0x8019_bc04>),
        (0x8019_bbcc, 10) => (0x2ff3_f4ce_75dd_b203, scene::stop_vcall),
        (0x8019_bbf4, 3) => (0x7bb1_b4da_f224_d0ed, scene::stop_notify),
        (0x8019_bc00, 6) => (0xecd1_cfdc_2ccb_727f, scene::stop_exit),
        (0x8019_bc30, 5) => (0xf5a1_340e_7340_b96c, scene::clear_scene_flag),
        (0x8019_ddd0, 6) => (
            0x7668_2dda_d0c5_c3f1,
            singleton_check::<0x51d0, 0x8019_de04>,
        ),
        (0x8019_dde8, 2) => (0x6ec2_e9c3_e7c0_6e89, li_call::<108, 0x802b_9210>),
        (0x8019_ddf0, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8019_ddfc>),
        (0x8019_ddfc, 7) => (0xcbfd_d9ae_7c7a_6fc7, singleton_store::<0x51d0, 0>),
        (0x8019_de30, 6) => (0x678c_888d_ca08_f714, ctor_entry::<31, 0x802b_a2d0>),
        (0x8019_de48, 29) => (0xcb90_c908_41bd_3ff6, scene::ctor_c_fields),
        (0x8019_e800, 9) => (0x0ff5_aad2_c6a6_6a2f, scene::fade_enter),
        (0x8019_e824, 3) => (0x3051_11ae_ca94_ef0a, scene::fade_decrement),
        (0x8019_e830, 4) => (0x7be0_076e_fcb3_51bb, scene::lock_handle::<12, 2320>),
        (0x8019_e840, 4) => (0xa9b1_d189_b765_3fb7, scene::lock_handle::<8, 2312>),
        (0x8019_e850, 4) => (0x960c_4431_0976_036d, scene::fade_select),
        (0x8019_e864, 5) => (0xa977_f062_ede2_9712, scene::fade_first),
        (0x8019_e878, 2) => (0x71c8_e71d_9fed_e420, scene::fade_call::<0x51a8>),
        (0x8019_e880, 6) => (0x2912_e0ab_a57a_b57a, scene::fade_second),
        (0x8019_e898, 2) => (0x5beb_3877_ebe3_449b, scene::fade_call::<0x51a4>),
        (0x8019_e8a0, 6) => (0x9d92_c524_ab57_dc33, scene::fade_commit),
        (0x8019_e8b8, 2) => (0xc93b_6c92_4626_216f, stack_ptr_call::<12, 0x8027_fd50>),
        (0x8019_e8c0, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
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

// Predict a 32-bit RAM read after a sequence of pending writes before
// committing any of them, accounting for mirrors and partial overlaps.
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

fn li_call<const VAL: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VAL;
    call(c, TARGET, c.pc + 8)
}

fn sda_call<const OFF: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(OFF))?;
    call(c, TARGET, c.pc + 8)
}

fn stack_ptr_call<const OFF: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(OFF);
    call(c, TARGET, c.pc + 8)
}

fn li_r3_zero_b<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(TARGET)
}

fn li_zero_cmp<const ZERO: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    branch(c, Ordering::Equal, ZERO, TARGET, 12)
}

fn field_cr1_eq<const BASE: usize, const DST: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[DST] = v;
    compare_field::<1>(c, (v as i32).cmp(&0));
    Some(if v == 0 { TARGET } else { c.pc + 12 })
}

fn byte_eq_zero<const BASE: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, TARGET, 12)
}

fn word_eq_zero<const BASE: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[BASE].wrapping_add(OFF))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, TARGET, 12)
}

fn singleton_check<const OFF: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(OFF);
    m.ram(addr, 4)?;
    push::<16, 32>(c, m)?;
    let v = word(m, addr).unwrap();
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, TARGET, 24)
}

fn singleton_store<const OFF: u32, const SECOND_ADD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = c.gpr[13].wrapping_sub(OFF);
    let b = a.wrapping_add(4);
    let sp = c.gpr[1];
    let lr_slot = sp.wrapping_add(20);
    m.ram(a, 4)?;
    m.ram(b, 4)?;
    m.ram(lr_slot, 4)?;
    let val = c.gpr[3];
    m.write_u32(a, val).unwrap();
    m.write_u32(b, val.wrapping_add(SECOND_ADD)).unwrap();
    let saved = word(m, lr_slot).unwrap();
    c.gpr[3] = word(m, a).unwrap();
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = sp.wrapping_add(16);
    Some(saved & !3)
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
