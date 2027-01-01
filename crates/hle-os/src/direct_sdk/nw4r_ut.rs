//! Checked E1 `nw4r::ut` filesystem wrapper, list, stream, font and console blocks.
use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, pop, push, result, store, Cpu, Mem, Native};

mod font;
mod fs_io;
mod list;
mod stream;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // Filesystem / NAND work-buffer wrappers (0x8022_75a0..0x8022_7cb4)
        (0x8022_75a0, 12) => (0x8663_d355_e4c3_2a34, fs_io::sync_enter),
        (0x8022_75d0, 2) => (0xdf03_1850_54fa_f0a9, call_r4::<64, 0x8022_4390>),
        (0x8022_75d8, 3) => (0x6069_5661_5f24_6acc, fs_io::check_name_len),
        (0x8022_75ec, 4) => (0x7ac9_1c79_0a3f_42b5, fs_io::alloc_work),
        (0x8022_75fc, 3) => (0xf5bb_de5a_0b01_a2f3, save_r3_branch::<30, false, 0x14>),
        (0x8022_7610, 3) => (0x8f7e_3c52_1f98_6e21, fs_io::sync_copy_path),
        (0x8022_761c, 3) => (0x4785_1362_187e_a777, fs_io::sync_call),
        (0x8022_7628, 3) => (0x1bf0_2b94_71f7_6b0e, fs_io::sync_check_work),
        (0x8022_7638, 3) => (0x38d0_3410_fd0e_9360, fs_io::free_work),
        (0x8022_7644, 9) => (0x61b9_99af_16db_fd67, ret_pop::<32, 28, 31>),
        (0x8022_7670, 5) => (0x7456_c00b_208a_3224, enter::<32, 0x802d_cd70>),
        (0x8022_7684, 6) => (0x6ca3_f6e3_ee43_a42f, fs_io::async_path_check),
        (0x8022_769c, 2) => (0xdf07_4850_54ff_2b10, call_r4::<64, 0x8022_4390>),
        (0x8022_76a4, 3) => (0x6069_5661_5f24_6acc, fs_io::check_name_len),
        (0x8022_76b8, 4) => (0x7ac4_e879_0a3b_0182, fs_io::alloc_work),
        (0x8022_76c8, 3) => (0xf5bb_de5a_0b01_a2f3, save_r3_branch::<30, false, 0x14>),
        (0x8022_76dc, 7) => (0xaf1a_1e14_e5d2_c20c, fs_io::async_copy_path),
        (0x8022_76f8, 6) => (0x6b34_3cbb_e929_0f4b, fs_io::async_open_call),
        (0x8022_7710, 2) => (0x85fa_6927_1fda_5b2f, leave::<32, 0x802d_cdbc>),
        (0x8022_7718, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8022_7730, 11) => (0x06a3_4738_05fa_89a0, fs_io::stat_enter),
        (0x8022_775c, 2) => (0x3a9c_ab8f_077f_0bf9, fs_io::check_align32),
        (0x8022_776c, 4) => (0x7ac5_1479_0a3b_4c46, fs_io::alloc_work),
        (0x8022_777c, 3) => (0xf5bb_de5a_0b01_a2f3, save_r3_branch::<30, false, 0x14>),
        (0x8022_7790, 7) => (0x90ef_9788_e2e1_1272, fs_io::stat_ioctl),
        (0x8022_77ac, 3) => (0xe62f_c83a_7020_26b8, save_r3_branch::<31, false, 0x1c>),
        (0x8022_77b8, 4) => (0x4fbb_8a41_bbf8_9510, fs_io::stat_copy_out),
        (0x8022_77c8, 2) => (0xf5dc_d67b_c6c0_12ac, cmp_zero::<30, true, 0x8022_77e0>),
        (0x8022_77d4, 3) => (0x38ca_8c10_fd0a_bd3a, fs_io::free_work),
        (0x8022_77e0, 8) => (0x1703_74d5_1a8b_802f, ret_pop::<32, 29, 31>),
        (0x8022_78a0, 2) => (0x220e_dd42_d767_c736, cmp_zero::<4, true, 0x8022_78b0>),
        (0x8022_78a8, 2) => (0x3a9c_ab8f_077f_0bf9, fs_io::check_align32),
        (0x8022_78c0, 5) => (0x7451_000b_2086_3336, enter::<32, 0x802d_cd74>),
        (0x8022_78d4, 7) => (0x01c6_e8c2_4c72_30a4, fs_io::read_async_check),
        (0x8022_78f0, 2) => (0x3a9c_ab8f_077f_0bf9, fs_io::check_align32),
        (0x8022_7900, 4) => (0x7abe_9c79_0a36_14b0, fs_io::alloc_work),
        (0x8022_7910, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8022_7920>),
        (0x8022_7920, 11) => (0xf8d6_439d_a6a1_d7b0, fs_io::read_async_call),
        (0x8022_794c, 2) => (0x8601_0d27_1fdf_dd89, leave::<32, 0x802d_cdc0>),
        (0x8022_7954, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8022_7a50, 13) => (0xeb4f_4a29_2f30_d59d, fs_io::close_async_enter),
        (0x8022_7a84, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8022_7a94>),
        (0x8022_7a94, 9) => (0x1128_95d5_f757_9d68, fs_io::close_async_call),
        (0x8022_7ab8, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8022_7c70, 4) => (0xfe31_eaf1_d0cf_318c, push_call::<16, 32, 0x801a_9ee0>),
        (0x8022_7c80, 2) => (0xc869_6a24_a391_794e, fs_io::check_sys_flag),
        (0x8022_7c88, 4) => (0x4ac6_0ada_f90e_c209, fs_io::clear_sys_state),
        (0x8022_7ca8, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),

        // nw4r::ut::List and nw4r::ut::LinkListImpl (0x8022_8dd0..0x8022_91bc)
        (0x8022_8dd0, 6) => (0xe1a9_41e5_f6f5_b315, list::init),
        (0x8022_8df0, 3) => (0x67f5_1a0e_dee2_251e, list::append_check),
        (0x8022_8dfc, 11) => (0xcf90_7f89_97c0_b636, list::append_empty),
        (0x8022_8e28, 14) => (0x6202_e1e5_73db_0c73, list::append_nonempty),
        (0x8022_8f80, 5) => (0xa858_fe9a_5486_c408, list::remove_prev_check),
        (0x8022_8f94, 3) => (0x7403_a7d3_eb02_2672, list::remove_set_first),
        (0x8022_8fac, 3) => (0x0cd1_28fd_a292_fb8a, list::remove_next_check),
        (0x8022_8fb8, 3) => (0x566b_e332_a8b2_4032, list::remove_set_last),
        (0x8022_8fd0, 7) => (0xa7a7_2fdd_7f89_ba21, list::remove_finish),
        (0x8022_8ff0, 2) => (0xf5e8_ad46_31fe_f94b, cmp_zero::<4, false, 0x8022_9000>),
        (0x8022_8ff8, 2) => (0x95b2_4313_8e7b_e6da, list::get_first),
        (0x8022_9000, 4) => (0x13b8_466e_5c14_8357, list::get_next),
        (0x8022_90c0, 4) => (0x0116_febc_65b1_692b, list::link_erase_range_init),
        (0x8022_90d0, 12) => (0x8664_48dc_6021_a590, list::link_erase_range_step),
        (0x8022_90f8, 2) => (0x09fa_8fcf_6dae_e64e, list::link_erase_range_test),
        (0x8022_9100, 2) => (0x3865_0836_7a4e_caad, list::link_erase_range_ret),
        (0x8022_9160, 11) => (0x55d8_d2c6_d56b_221c, list::link_insert),
        (0x8022_9190, 12) => (0x08fa_1c96_a206_a6d9, list::link_erase_node),

        // nw4r::ut::IOStream, FilePosition, DvdFileStream, DvdLockedFileStream (0x8022_9360..0x8022_a9b8)
        (0x8022_9360, 4) => (0xa7eb_ca61_5b23_b3dd, stream::set_vtable::<0x8034_cc2c>),
        (0x8022_9810, 4) => (0x94cb_c9a6_64dd_b661, stream::set_vtable::<0x8034_cc18>),
        (0x8022_9d30, 3) => (0x6f7a_75ad_b15d_eaed, stream::clear_rtti_root),
        (0x8022_9d60, 2) => (0x220e_9142_d767_4612, cmp_zero::<4, true, 0x8022_9dbc>),
        (0x8022_9d68, 10) => (0xe611_6578_cafb_3969, stream::pos_clamp_high),
        (0x8022_9d94, 7) => (0x6584_0665_d485_fe04, stream::pos_clamp_low),
        (0x8022_9db4, 4) => (0x0b05_4fd9_cc84_a2aa, stream::pos_store_load),
        (0x8022_9e20, 2) => (0xf08c_b9ef_64df_0431, cmp_zero::<5, true, 0x8022_9e34>),
        (0x8022_9e34, 3) => (0x9328_e7fc_c19c_317c, stream::pos_zero),
        (0x8022_9e48, 2) => (0xa1f9_7964_303e_977e, stream::pos_seek_zero_ret),
        (0x8022_9e50, 10) => (0xe611_6578_cafb_3969, stream::pos_clamp_high),
        (0x8022_9e7c, 7) => (0x6584_0665_d485_fe04, stream::pos_clamp_low),
        (0x8022_9e9c, 3) => (0xd210_d6a0_7b3c_2bb7, stream::pos_store_ret),
        (0x8022_9ec0, 3) => (0x9c2f_f726_981c_e917, link_rtti::<0x4a70, 0x4a68>),
        (0x8022_9ff0, 5) => (0x1c66_f207_125c_ed77, enter::<48, 0x802d_cd60>),
        (0x8022_a004, 23) => (0x9c28_b0ac_12e8_b740, stream::dvd_ctor_fields),
        (0x8022_a064, 32) => (0x057c_1fa3_bbc8_ba49, stream::dvd_ctor_copy_info),
        (0x8022_a0e4, 3) => (0x8d46_10d4_8826_c705, stream::dvd_ctor_seek),
        (0x8022_a0f0, 8) => (0x0fab_8318_67aa_9567, stream::dvd_ctor_leave),
        (0x8022_a110, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8022_a1a0, 8) => (0xfc38_6191_55fd_4688, stream::dvd_close_enter),
        (0x8022_a1dc, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8022_a1f0, 15) => (0xc4e9_9602_34be_f760, stream::dvd_read_enter),
        (0x8022_a238, 3) => (0xb744_2d3e_c7b8_ffb3, stream::dvd_read_call),
        (0x8022_a244, 3) => (0x002c_3d3a_7ed8_2985, stream::dvd_read_check),
        (0x8022_a250, 3) => (0x7b7d_8ff4_b037_eb6d, stream::dvd_read_advance),
        (0x8022_a25c, 7) => (0x9ecc_a547_0f01_542b, ret_pop::<16, 30, 31>),
        (0x8022_a440, 2) => (0x684b_3547_0a7a_495f, stream::dvd_seek),
        (0x8022_a510, 2) => (0xe6ab_012b_1225_7434, stream::ret_one),
        (0x8022_a520, 2) => (0xe6ab_012b_1225_7434, stream::ret_one),
        (0x8022_a580, 3) => (0x6113_a50b_2a0a_8ce7, link_rtti::<0x4a68, 0x4a60>),
        (0x8022_a620, 7) => (0x95d9_bf2d_5788_40bf, push_save_call::<16, 30, 0x8022_9ff0>),
        (0x8022_a63c, 6) => (0x9f64_ce23_d880_b808, stream::locked_ctor_vtable),
        (0x8022_a654, 4) => (0x4b44_59e8_3150_0123, stream::locked_ctor_init_check),
        (0x8022_a664, 3) => (0x60c4_0ecf_8aa7_9b55, call_r3::<0x803d_a0c0, 0x801b_2e20>),
        (0x8022_a670, 2) => (0xf32f_f843_4d4c_ba83, call_sda::<0x4a50, 0x801b_4b20>),
        (0x8022_a678, 4) => (0x8c92_20f5_fe90_aebb, stream::locked_ctor_mark_init),
        (0x8022_a680, 2) => (0x84bf_d83d_78d3_5b06, call_reg::<31, 0x801b_1180>),
        (0x8022_a688, 7) => (0x89be_991e_ef30_2753, ret_pop::<16, 30, 30>),
        (0x8022_a710, 6) => (0x6132_aea2_e471_11cb, push_save_call::<16, 31, 0x8022_a1a0>),
        (0x8022_a728, 7) => (0xcc23_a38e_d990_4502, stream::locked_close_exit),
        (0x8022_a750, 5) => (0x7420_dc0b_205c_d248, enter::<32, 0x802d_cd74>),
        (0x8022_a764, 4) => (0x5e29_424b_f205_44bd, stream::locked_read_disable),
        (0x8022_a774, 3) => (0x8958_ffec_5cfc_52ad, stream::locked_read_loop_init),
        (0x8022_a7a4, 2) => (0x0370_3aae_949d_59a8, stream::locked_read_trylock),
        (0x8022_a7ac, 2) => (0xd86a_deb6_4f19_53b4, result::<true, 0x8022_a780>),
        (0x8022_a7b4, 2) => (0x83b6_8128_f87c_95e9, call_reg::<30, 0x801b_1180>),
        (0x8022_a7bc, 3) => (0x005c_d521_051d_84a4, stream::locked_read_acquired),
        (0x8022_a7d0, 4) => (0x5694_8d26_497e_638c, stream::locked_read_dispatch),
        (0x8022_a7e0, 2) => (0xfdef_91f2_b488_affe, stream::locked_read_save_disable),
        (0x8022_a7e8, 4) => (0x18c6_011f_ef98_06f5, stream::locked_read_unlock),
        (0x8022_a7f8, 2) => (0xf2fb_e443_4d1f_8bee, call_sda::<0x4a50, 0x801b_5d80>),
        (0x8022_a800, 2) => (0x83b5_d528_f87b_71a5, call_reg::<30, 0x801b_1180>),
        (0x8022_a808, 3) => (0x81f1_3092_aed2_a16d, stream::locked_read_leave),
        (0x8022_a814, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8022_a9a0, 2) => (0xbbbc_9f13_d215_4905, stream::locked_rtti_ptr),
        (0x8022_a9b0, 3) => (0x3e18_5f5e_4204_5497, link_rtti::<0x4a60, 0x4a58>),

        // RomFont, ResFont, static init, DirectPrint and Console (0x8022_b220..0x8023_3e10)
        (0x8022_b220, 3) => (0x21bb_ffb6_981e_28c7, link_rtti::<0x4a68, 0x4a40>),
        (0x8022_b230, 10) => (0x54fd_1951_1095_a742, font::nand_lock_enter),
        (0x8022_b258, 3) => (0x30d6_d361_78da_7ead, font::nand_lock_check),
        (0x8022_b268, 4) => (0x2d14_a600_8208_b7e5, font::nand_lock_mark_unlock),
        (0x8022_b278, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8022_b3f0, 6) => (0x4fef_9832_e007_76fb, font::nand_mutex_init),
        (0x8022_b4c0, 21) => (0x2139_e52f_6ecc_3830, font::rom_font_ctor),
        (0x8022_b5a0, 11) => (0xb75a_5594_cc2f_b6f9, font::rom_font_load_enter),
        (0x8022_b5d4, 2) => (0x83bc_1d28_f880_57ab, call_reg::<30, 0x801b_0d60>),
        (0x8022_b5dc, 3) => (0x524b_4c47_c1f4_66f9, save_r3_branch::<31, true, 0x70>),
        (0x8022_b64c, 10) => (0x8b48_4b03_8b90_785c, font::rom_font_load_exit),
        (0x8022_b680, 4) => (0xfda9_eaf1_d05b_97f4, push_call::<16, 32, 0x801b_00a0>),
        (0x8022_b690, 2) => (0x72fd_c803_a9a9_0013, font::rom_font_buf_check),
        (0x8022_b6a4, 3) => (0xab64_601b_e603_638b, font::rom_font_buf_default),
        (0x8022_b6c0, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8022_bb80, 21) => (0x5b0c_2752_d0e7_22ae, font::res_font_base_ctor),
        (0x8022_c300, 6) => (0x6139_c2a2_e477_5275, push_save_call::<16, 31, 0x8022_bb80>),
        (0x8022_c318, 9) => (0x5eb0_6ec4_826d_e5e7, font::res_font_ctor_exit),
        (0x8023_3110, 6) => (0xd83b_4305_5a1f_ca3a, font::sinit_check_first),
        (0x8023_3128, 2) => (0x46cb_4b78_3f78_083c, call_sda::<0x4a2c, 0x8022_9360>),
        (0x8023_3130, 6) => (
            0x55c6_a333_6d8b_b6ea,
            font::register_dtor::<0x4a2c, 0x8022_9370, 0x803d_a108>,
        ),
        (0x8023_3148, 5) => (0xcbcc_51ec_c34a_9027, font::sinit_check_second),
        (0x8023_315c, 2) => (0x3675_4d7c_f8e3_df4c, call_sda::<0x4a24, 0x8022_9810>),
        (0x8023_3164, 6) => (
            0xa297_f9ba_6dd1_baa5,
            font::register_dtor::<0x4a24, 0x8022_9820, 0x803d_a114>,
        ),
        (0x8023_317c, 6) => (0xdb34_a8ce_1128_6da8, font::sinit_exit),
        (0x8023_31a0, 7) => (0x0fc2_aa43_72f5_7e7d, font::direct_print_init_enter),
        (0x8023_31bc, 32) => (0xce2a_3367_f58e_6dab, font::direct_print_init_body),
        (0x8023_323c, 6) => (0x566f_54aa_7497_9cf6, font::direct_print_pop::<true>),
        (0x8023_3240, 5) => (0x0e1f_ac18_7551_6678, font::direct_print_pop::<false>),
        (0x8023_3420, 13) => (0xc4b4_a50b_a835_a3cc, font::direct_print_change_xfb),
        (0x8023_3d10, 5) => (0x6979_e30b_19c4_3089, enter::<32, 0x802d_cd70>),
        (0x8023_3d24, 9) => (0xa198_48b7_c2e4_a237, font::console_init_check),
        (0x8023_3d48, 3) => (0x48ab_7119_faba_5b8a, call_r3::<0x803d_a148, 0x801b_2e20>),
        (0x8023_3d54, 22) => (0x9c44_a6f0_4880_d010, font::console_init_fields),
        (0x8023_3dac, 2) => (0xd773_10b6_4e47_075b, result::<true, 0x8023_3dc8>),
        (0x8023_3db4, 3) => (0x48ab_5d19_faba_398e, call_r3::<0x803d_a148, 0x801b_2e60>),
        (0x8023_3dc0, 2) => (0xa318_9692_2f11_e6da, font::console_mark_locked),
        (0x8023_3ddc, 2) => (0x60a0_0b3f_c2f8_4212, cmp_zero::<0, true, 0x8023_3e1c>),
        (0x8023_3de8, 7) => (0x5389_81fe_5377_256c, font::console_reset_cursor),
        (0x8023_3e08, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x8023_3e1c>),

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

fn half_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<u16> {
    Some(u16::from_be_bytes(bytes_after::<2>(m, addr, writes)?))
}

fn word_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<u32> {
    Some(u32::from_be_bytes(bytes_after::<4>(m, addr, writes)?))
}

fn cmp_zero<const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}

fn save_r3_branch<const DST: usize, const ZERO: bool, const OFF: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[3] as i32;
    c.gpr[DST] = c.gpr[3];
    branch(c, v.cmp(&0), (v == 0) == ZERO, c.pc + OFF, 12)
}

fn call_r3<const VALUE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VALUE;
    call(c, TARGET, c.pc + 12)
}

fn call_r4<const VALUE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = VALUE;
    call(c, TARGET, c.pc + 8)
}

fn call_reg<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, TARGET, c.pc + 8)
}

fn call_sda<const OFF: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[13].wrapping_sub(OFF);
    call(c, TARGET, c.pc + 8)
}

fn push_call<const SIZE: u32, const FIRST: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    push::<SIZE, FIRST>(c, m)?;
    let len = (32 - FIRST as u32 + 4) * 4;
    call(c, TARGET, c.pc + len)
}

fn push_save_call<const SIZE: u32, const FIRST: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    push::<SIZE, FIRST>(c, m)?;
    c.gpr[FIRST] = c.gpr[3];
    let len = (32 - FIRST as u32 + 5) * 4;
    call(c, TARGET, c.pc + len)
}

fn ret_pop<const SIZE: u32, const FIRST: usize, const SRC: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let val = c.gpr[SRC];
    let next = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = val;
    Some(next)
}

fn link_rtti<const PARENT: u32, const SELF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let parent = c.gpr[13].wrapping_sub(PARENT);
    store(m, c.gpr[13].wrapping_sub(SELF), parent)?;
    c.gpr[0] = parent;
    Some(c.lr & !3)
}
