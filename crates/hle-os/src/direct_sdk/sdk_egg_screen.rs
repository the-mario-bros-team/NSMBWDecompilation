//! Checked E1 EGG screen, GX state setup and archive player blocks.
use super::transport::{enter, finish};
use super::wpad::call;
use super::{branch, pop, push, result, Cpu, Mem, Native};

mod arc_player;
mod gx_setup;
mod gx_state;
mod screen;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // EGG::Screen initialization, TV mode and static setup (0x802d_0ae0..0x802d_1d90)
        (0x802d_0ae0, 32) => (0x8942_4a76_dfe5_1216, screen::init_part1),
        (0x802d_0b60, 29) => (0x797a_e892_b4c7_dc80, screen::init_part2),
        (0x802d_0be8, 7) => (0xd343_00f0_115a_6953, screen::init_root_check),
        (0x802d_0c18, 29) => (0x0bce_b180_07df_6ed7, screen::init_root_dims),
        (0x802d_0c94, 5) => (0xfcc6_1ebc_2568_5d94, screen::init_root_commit),
        (0x802d_0ca8, 5) => (0x6b8b_7888_c060_ff0a, pop::<48, 31>),
        (0x802d_0cc0, 30) => (0x3765_29d4_4fff_0d01, screen::ctor_enter),
        (0x802d_0d38, 15) => (0xb88d_1385_6010_2b36, screen::ctor_fields),
        (0x802d_0d74, 6) => (0xd513_d142_a4bb_856b, screen::ctor_exit),
        (0x802d_1250, 2) => (0x220e_e142_d767_ce02, screen::set_parent_null),
        (0x802d_125c, 4) => (0x3446_b624_1c52_b49c, screen::set_parent_same),
        (0x802d_1aa0, 7) => (0x95cc_2523_a284_4df3, screen::set_tv_mode_enter),
        (0x802d_1abc, 30) => (0xdf81_9231_9cb2_b5bb, screen::set_tv_mode_apply),
        (0x802d_1b40, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x802d_1b50, 4) => (0x427b_42f1_f733_5790, screen::set_tv_mode_default_enter),
        (0x802d_1b60, 5) => (0xf246_3b50_75ca_2188, screen::set_tv_mode_default_call),
        (0x802d_1b74, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x802d_1ce0, 32) => (0x41b5_1d89_b573_3fea, screen::sinit_tables),
        (0x802d_1d90, 3) => (0xcb4c_a5d5_1037_f744, screen::sinit_root),

        // EGG::StateGX init, frame init, vertex/color/indirect/texgen resets (0x802d_2610..0x802d_2bfc)
        (0x802d_2610, 22) => (0x933c_7fcc_36ce_95cb, gx_setup::init_enter),
        (0x802d_2668, 2) => (0xd773_38b6_4e47_4b53, result::<true, 0x802d_26ac>),
        (0x802d_2670, 7) => (0x631d_7398_cf52_7890, gx_setup::init_reget_xfb),
        (0x802d_268c, 19) => (0xfc2a_a205_66a4_7e40, gx_setup::init_tex_obj),
        (0x802d_26d8, 10) => (0x2d3a_8776_574b_7c0f, gx_setup::init_tex_lod),
        (0x802d_2708, 4) => (0x879f_4fc6_d02a_1054, gx_setup::init_finish_call),
        (0x802d_2718, 5) => (0x0a71_ae36_d514_3b3a, pop::<32, 31>),
        (0x802d_2730, 9) => (0xe90a_7725_67d9_5db1, gx_setup::frame_init_enter),
        (0x802d_2754, 6) => (0x0c32_79ab_d852_91c4, gx_setup::frame_init_vcall1),
        (0x802d_276c, 2) => (0xd773_3cb6_4e47_521f, result::<true, 0x802d_27b4>),
        (0x802d_2774, 5) => (0xbbc4_d5be_4f7d_e26e, gx_setup::frame_init_vcall2),
        (0x802d_2788, 12) => (0x259e_6435_2161_7b52, gx_setup::frame_init_copy_color),
        (0x802d_27b8, 2) => (0x7032_b476_b2e2_b3de, call_1::<0, 0x801c_9a60>),
        (0x802d_27c0, 2) => (0x7113_0876_b3a1_5208, call_1::<0, 0x801c_58b0>),
        (0x802d_27c8, 2) => (0x7027_5476_b2d8_0939, call_1::<0, 0x801c_9d60>),
        (0x802d_27d8, 3) => (0x6573_719c_c5e5_7d12, gx_setup::frame_init_flag_check),
        (0x802d_27ec, 5) => (0x0a71_ae36_d514_3b3a, pop::<32, 31>),
        (0x802d_2800, 6) => (0x4715_1e7e_7056_4b99, gx_setup::reset_state_cache_enter),
        (0x802d_2838, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x802d_2850, 9) => (0x0121_4719_980d_87a3, gx_setup::reset_vtx_enter),
        (0x802d_2874, 6) => (0x4250_087d_504e_1b3a, call_5::<0, 10, 0, 4, 0, 0x801c_40b0>),
        (0x802d_288c, 6) => (0x00f3_5690_a223_2b05, call_5::<0, 11, 1, 5, 0, 0x801c_40b0>),
        (0x802d_28a4, 6) => (0x045b_faa3_6b26_0b43, call_5::<0, 12, 1, 5, 0, 0x801c_40b0>),
        (0x802d_28bc, 6) => (0x485c_e5f8_3aba_e13b, call_5::<0, 13, 1, 3, 7, 0x801c_40b0>),
        (0x802d_28d4, 6) => (0xa41e_10eb_7bf9_9d96, call_5::<0, 14, 1, 3, 7, 0x801c_40b0>),
        (0x802d_28ec, 6) => (0x6b51_2de7_5704_6a61, call_5::<0, 15, 1, 3, 7, 0x801c_40b0>),
        (0x802d_2904, 6) => (0x2828_46d5_5cf3_cd24, call_5::<0, 16, 1, 3, 7, 0x801c_40b0>),
        (0x802d_291c, 6) => (0xf8f7_de0e_f172_2ce7, call_5::<0, 17, 1, 3, 7, 0x801c_40b0>),
        (0x802d_2934, 6) => (0x6545_d75d_eb06_5332, call_5::<0, 18, 1, 3, 7, 0x801c_40b0>),
        (0x802d_294c, 6) => (0x91d0_0dba_ee60_605d, call_5::<0, 19, 1, 3, 7, 0x801c_40b0>),
        (0x802d_2964, 6) => (0x7991_97ba_d903_42c0, call_5::<0, 20, 1, 3, 7, 0x801c_40b0>),
        (0x802d_297c, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x802d_2990, 6) => (0xb791_e081_1fc4_e3ed, push_call_1::<32, 31, 1, 0x801c_6ac0>),
        (0x802d_29a8, 5) => (0xb6b7_079a_b43f_2f48, gx_setup::reset_color_amb0),
        (0x802d_29bc, 4) => (
            0x36fe_0dec_e6dd_cafb,
            gx_setup::store_r31_call::<16, 5, 0x801c_6900>,
        ),
        (0x802d_29cc, 4) => (
            0x395c_74cb_f246_00c7,
            gx_setup::store_r31_call::<12, 4, 0x801c_69e0>,
        ),
        (0x802d_29dc, 4) => (
            0x9718_0215_5dd4_f8cb,
            gx_setup::store_r31_call::<8, 5, 0x801c_69e0>,
        ),
        (0x802d_29ec, 2) => (0xdd5f_268e_45de_0c74, call_1::<2, 0x801c_5860>),
        (0x802d_29f4, 8) => (
            0x129e_72e1_f887_891c,
            call_7::<4, 0, 0, 0, 0, 2, 2, 0x801c_6af0>,
        ),
        (0x802d_2a14, 8) => (
            0xda3a_2f12_c29b_01d7,
            call_7::<5, 0, 0, 0, 0, 2, 2, 0x801c_6af0>,
        ),
        (0x802d_2a34, 5) => (0x0a71_ae36_d514_3b3a, pop::<32, 31>),
        (0x802d_2a50, 7) => (0x6d01_dd06_8622_24a1, push_call_1::<16, 30, 0, 0x801c_8110>),
        (0x802d_2a6c, 6) => (0x281c_cc55_33d9_4396, gx_setup::reset_ind_mtx::<true>),
        (0x802d_2a74, 4) => (0xab2c_8e08_a93d_d122, gx_setup::reset_ind_mtx::<false>),
        (0x802d_2a84, 3) => (0xbde5_b10e_5bd5_62be, loop_inc::<30, 3, 0x802d_2a74>),
        (0x802d_2a90, 5) => (0x51ea_7761_9ece_9526, gx_setup::reset_ind_scale::<true>),
        (0x802d_2a94, 4) => (0x098a_3fe0_8c65_675d, gx_setup::reset_ind_scale::<false>),
        (0x802d_2aa4, 3) => (0xd50a_4f52_384a_316b, loop_inc::<30, 4, 0x802d_2a94>),
        (0x802d_2ab0, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x802d_2ad0, 8) => (0x3808_28a3_cef3_240a, gx_setup::reset_tex_enter),
        (0x802d_2af0, 3) => (0x5d6f_0bb5_648c_25af, gx_setup::reset_tex_slot::<1>),
        (0x802d_2afc, 3) => (0xa57d_7f1b_179b_c8c2, gx_setup::reset_tex_slot::<2>),
        (0x802d_2b08, 3) => (0xaf52_26ae_1e2d_840d, gx_setup::reset_tex_slot::<3>),
        (0x802d_2b14, 3) => (0x0aa5_d214_6c9b_e198, gx_setup::reset_tex_slot::<4>),
        (0x802d_2b20, 3) => (0xf50c_950d_3e66_6193, gx_setup::reset_tex_slot::<5>),
        (0x802d_2b2c, 3) => (0x8067_a799_2dbb_1b1e, gx_setup::reset_tex_slot::<6>),
        (0x802d_2b38, 3) => (0xaf9d_4efe_40ae_ee81, gx_setup::reset_tex_slot::<7>),
        (0x802d_2b44, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x802d_2b60, 8) => (0xb987_8e18_bcb5_6e06, push_call_1::<32, 29, 1, 0x801c_4a20>),
        (0x802d_2b80, 7) => (0x3d2b_052c_c6a6_c040, gx_setup::reset_tex_mtx::<true>),
        (0x802d_2b8c, 4) => (0xcefa_3bed_5bd1_022d, gx_setup::reset_tex_mtx::<false>),
        (0x802d_2b9c, 4) => (0x1080_1629_8020_1149, gx_setup::reset_tex_mtx_next),
        (0x802d_2bac, 8) => (0x3637_150f_c801_ad63, gx_setup::reset_tex_gen::<true>),
        (0x802d_2bb0, 7) => (0x554d_dcbb_c46d_a0c8, gx_setup::reset_tex_gen::<false>),
        (0x802d_2bcc, 5) => (0x570e_982a_b0dd_a3de, gx_setup::reset_tex_coord_scale),
        (0x802d_2be0, 4) => (0x669b_61b5_e581_d246, gx_setup::reset_tex_coord_bias),
        (0x802d_2bf0, 3) => (0xc310_6678_1c86_3eff, loop_inc::<29, 8, 0x802d_2bb0>),
        (0x802d_2bfc, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),

        // EGG::StateGX TEV, PE, cached pixel/update wrappers (0x802d_2c20..0x802d_3308)
        (0x802d_2c20, 7) => (0xef25_63cd_1e74_059c, push_call_1::<32, 30, 1, 0x801c_88f0>),
        (0x802d_2c3c, 3) => (0xda8c_6af2_ffab_3b72, gx_state::tev_direct::<true>),
        (0x802d_2c40, 2) => (0xde55_dd3d_1a0b_8701, gx_state::tev_direct::<false>),
        (0x802d_2c48, 5) => (0x9bd6_db2f_b38b_04d3, gx_state::tev_order),
        (0x802d_2c5c, 6) => (0xceed_dc6c_5701_8163, gx_state::tev_color_in),
        (0x802d_2c74, 7) => (0x4e59_b3d6_d9fa_f1c5, gx_state::tev_op::<0x801c_8370>),
        (0x802d_2c90, 6) => (0x5019_2b45_fa2c_8007, gx_state::tev_alpha_in),
        (0x802d_2ca8, 7) => (0x4e5c_a3d6_d9fd_0c6c, gx_state::tev_op::<0x801c_83d0>),
        (0x802d_2cc4, 4) => (0x81ab_718f_688e_8b74, gx_state::tev_swap_mode),
        (0x802d_2cd4, 3) => (0x28fc_a573_5e88_1fb3, loop_inc::<31, 16, 0x802d_2c40>),
        (0x802d_2ce0, 6) => (0xbdaa_f783_ed83_6cad, gx_state::tev_kcolor_init),
        (0x802d_2ce8, 4) => (
            0x3906_6ceb_3f57_3936,
            gx_state::tev_color_slot::<12, 0x801c_8500>,
        ),
        (0x802d_2cf8, 3) => (0xd50a_4f52_384a_316b, loop_inc::<30, 4, 0x802d_2ce8>),
        (0x802d_2d04, 5) => (0x040f_bdf2_9e2e_a2b2, gx_state::tev_color_init),
        (0x802d_2d08, 4) => (
            0xa56e_4752_5768_6781,
            gx_state::tev_color_slot::<8, 0x801c_8430>,
        ),
        (0x802d_2d18, 3) => (0xd50a_4f52_384a_316b, loop_inc::<30, 4, 0x802d_2d08>),
        (0x802d_2d24, 6) => (0xacf9_b038_1cdf_de79, call_5::<0, 0, 1, 2, 3, 0x801c_8640>),
        (0x802d_2d3c, 6) => (0xf82d_fa3e_eecd_690e, call_5::<1, 0, 0, 0, 3, 0x801c_8640>),
        (0x802d_2d54, 6) => (0xa737_208a_f53b_2bbc, call_5::<2, 1, 1, 1, 3, 0x801c_8640>),
        (0x802d_2d6c, 6) => (0xb3ea_fab6_3dbd_ae5e, call_5::<3, 2, 2, 2, 3, 0x801c_8640>),
        (0x802d_2d84, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x802d_2da0, 8) => (0x3337_35ac_7bd7_564c, gx_state::reset_pe_enter),
        (0x802d_2dc0, 6) => (0x3878_aa89_67cc_ae70, call_5::<7, 0, 0, 7, 0, 0x801c_86c0>),
        (0x802d_2dd8, 4) => (0x9bad_4243_8522_39e3, call_3::<0, 22, 0, 0x801c_8700>),
        (0x802d_2de8, 4) => (0xb331_7d54_1b98_b97d, call_3::<1, 3, 1, 0x801c_8e70>),
        (0x802d_2df8, 9) => (0xc1d3_9a53_8897_f767, gx_state::reset_pe_fog),
        (0x802d_2e1c, 4) => (0x874c_70a7_ea82_8d96, call_3::<0, 0, 0, 0x801c_8cb0>),
        (0x802d_2e2c, 2) => (0x13db_5110_6396_74d7, call_1::<1, 0x801c_8eb0>),
        (0x802d_2e34, 3) => (0x1c46_d9ca_8980_302d, call_2::<0, 0, 0x801c_8fc0>),
        (0x802d_2e40, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x802d_2e50, 5) => (0xaf82_c73e_41fa_d5a2, push_call_1::<16, 32, 1, 0x802d_2f20>),
        (0x802d_2e64, 2) => (0xfb76_561c_d9bb_d2e0, call_1::<1, 0x802d_2f80>),
        (0x802d_2e6c, 2) => (0xfb76_7e1c_d9bc_16d8, call_1::<1, 0x802d_2fe0>),
        (0x802d_2e74, 3) => (0x1209_ecbd_ffbe_c71b, call_2::<0, 0, 0x802d_3040>),
        (0x802d_2e80, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x802d_2e90, 11) => (0xeb87_3833_a494_e493, gx_state::pixel_fmt_enter),
        (0x802d_2ebc, 3) => (0x303d_7f81_fd70_0425, gx_state::pixel_fmt_check_z),
        (0x802d_2ec8, 3) => (0x9db1_ac47_c7f8_4e59, gx_state::pixel_fmt_call),
        (0x802d_2ed4, 4) => (0x5ba1_3a83_0501_1235, gx_state::pixel_fmt_color),
        (0x802d_2ee4, 2) => (0x2444_ec40_13d7_ac61, gx_state::pixel_fmt_alpha),
        (0x802d_2eec, 9) => (0x1504_59ef_1664_92f2, gx_state::pixel_fmt_commit),
        (0x802d_2ef4, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x802d_2f20, 12) => (
            0x9b64_dcf1_f054_81e5,
            gx_state::cached_flag_enter::<0xc, 0x801c_8e10>,
        ),
        (0x802d_2f50, 9) => (0x83fc_7037_be44_2e61, gx_state::cached_flag_leave::<0xc>),
        (0x802d_2f80, 12) => (
            0x7a1b_dba4_121e_9b3e,
            gx_state::cached_flag_enter::<0xd, 0x801c_8e40>,
        ),
        (0x802d_2fb0, 9) => (0x6e89_f6ef_53a8_1c02, gx_state::cached_flag_leave::<0xd>),
        (0x802d_2fe0, 12) => (
            0xc1a5_ceb9_a27c_790e,
            gx_state::cached_flag_enter::<0xe, 0x801c_8f90>,
        ),
        (0x802d_3010, 9) => (0x1e3e_3c60_2817_66b3, gx_state::cached_flag_leave::<0xe>),
        (0x802d_3040, 9) => (0xff7d_fc67_628f_dce2, gx_state::cached_dst_alpha_enter),
        (0x802d_3064, 10) => (0xdcd0_b3aa_f30b_af6c, gx_state::cached_dst_alpha_leave),
        (0x802d_32f0, 6) => (0x6c81_1ba2_eb98_c2cd, gx_state::reset_efb_enter),
        (0x802d_3308, 23) => (0xc264_8f7c_7e20_bebb, gx_state::reset_efb_commit),

        // EGG::ArcPlayer constructor, heap setup and openArchive (0x802d_3810..0x802d_3990)
        (0x802d_3810, 5) => (0xa07c_dd0b_39c9_1ba6, enter::<32, 0x802d_cd74>),
        (0x802d_3824, 14) => (0xfcfa_cb37_73fa_e63e, arc_player::ctor_init),
        (0x802d_385c, 2) => (
            0x1767_a3ee_8ce0_3a9c,
            arc_player::ctor_member::<408, 0x8026_f690>,
        ),
        (0x802d_3864, 2) => (
            0x91ea_dfa1_6b16_6494,
            arc_player::ctor_member::<884, 0x8026_dd60>,
        ),
        (0x802d_386c, 7) => (0x22ba_0bcc_942d_35cc, arc_player::ctor_finish),
        (0x802d_3888, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x802d_3920, 3) => (0x9ba7_c0d4_46e8_5ab6, arc_player::set_heap_check),
        (0x802d_392c, 3) => (0xf408_c417_889e_2b25, arc_player::set_heap_store),
        (0x802d_3940, 6) => (0x2cd7_204f_2ca8_82f0, arc_player::open_enter),
        (0x802d_3964, 4) => (0x8a6b_1557_8e05_62aa, arc_player::open_vcall),
        (0x802d_3974, 2) => (0x4e44_53e6_ff2c_4e02, arc_player::open_save_res),
        (0x802d_3990, 5) => (0x163c_29a8_b7ac_7b4c, arc_player::open_exit),

        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// Predict a fixed-width RAM read after pending writes before committing any of
// them, preserving exact physical byte identity across mirrors and overlaps.
fn bytes_after<const N: usize>(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<[u8; N]> {
    let src = m.ram(addr, N)?;
    let mut out: [u8; N] = src.try_into().ok()?;
    for &(dst, data) in writes {
        let target = m.ram(dst, data.len())?;
        for (i, b) in target.iter().enumerate() {
            if let Some(j) = src.iter().position(|p| std::ptr::eq(p, b)) {
                out[j] = data[i];
            }
        }
    }
    Some(out)
}

fn byte_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<u8> {
    Some(bytes_after::<1>(m, addr, writes)?[0])
}

fn half_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<u16> {
    Some(u16::from_be_bytes(bytes_after::<2>(m, addr, writes)?))
}

fn word_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<u32> {
    Some(u32::from_be_bytes(bytes_after::<4>(m, addr, writes)?))
}

fn double_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<f64> {
    Some(f64::from_be_bytes(bytes_after::<8>(m, addr, writes)?))
}

fn call_1<const R3: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = R3;
    call(c, TARGET, c.pc + 8)
}

fn call_2<const R3: u32, const R4: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = R3;
    c.gpr[4] = R4;
    call(c, TARGET, c.pc + 12)
}

fn call_3<const R3: u32, const R4: u32, const R5: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = R3;
    c.gpr[4] = R4;
    c.gpr[5] = R5;
    call(c, TARGET, c.pc + 16)
}

fn call_5<
    const R3: u32,
    const R4: u32,
    const R5: u32,
    const R6: u32,
    const R7: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = R3;
    c.gpr[4] = R4;
    c.gpr[5] = R5;
    c.gpr[6] = R6;
    c.gpr[7] = R7;
    call(c, TARGET, c.pc + 24)
}

fn call_7<
    const R3: u32,
    const R4: u32,
    const R5: u32,
    const R6: u32,
    const R7: u32,
    const R8: u32,
    const R9: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = R3;
    c.gpr[4] = R4;
    c.gpr[5] = R5;
    c.gpr[6] = R6;
    c.gpr[7] = R7;
    c.gpr[8] = R8;
    c.gpr[9] = R9;
    call(c, TARGET, c.pc + 32)
}

fn push_call_1<const SIZE: u32, const FIRST: usize, const R3: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    push::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = R3;
    let len = (32 - FIRST as u32 + 5) * 4;
    call(c, TARGET, c.pc + len)
}

fn loop_inc<const REG: usize, const LIMIT: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let next = c.gpr[REG].wrapping_add(1);
    c.gpr[REG] = next;
    branch(c, next.cmp(&LIMIT), next < LIMIT, TARGET, 12)
}
