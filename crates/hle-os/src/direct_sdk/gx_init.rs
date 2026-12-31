//! E1 GX initialization. Each setter returns to the dispatcher before
//! the next one starts, including interrupt and register-save calls.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, store, word, Cpu, Mem, Native};
use guest_cpu::fp;

mod cache;
mod display;
mod stages;
#[cfg(test)]
mod tests;

const FIFO: u32 = 0xcc00_8000;
const BUFFER: u32 = 0x8038_fb80;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_1db0, 5) => (0x2ff8_060b_89fb_9117, enter::<32, 0x802d_cd70>),
        (0x801c_1dc4, 4) => (0x5669_d2aa_4ad4_cffb, driver),
        (0x801c_1dd4, 11) => (0xb7a1_ed21_3443_f4dc, state),
        (0x801c_1e00, 9) => (0xe8bf_c9b0_a93e_5791, devices),
        (0x801c_1e24, 5) => (0x0ebf_6e80_ed85_16ac, fifo),
        (0x801c_1e38, 2) => (0x0ce4_1166_da62_8d49, |c, _| {
            args(c, 0x801c_2e70, &[c.gpr[28].wrapping_sub(0x480)])
        }),
        (0x801c_1e40, 2) => (0x0cdd_6566_da5c_fd57, |c, _| {
            args(c, 0x801c_3050, &[c.gpr[28].wrapping_sub(0x480)])
        }),
        (0x801c_1e48, 3) => (0xc561_50f6_49ec_aabe, installed),
        (0x801c_1e54, 3) => (0x503b_c97b_f247_f637, |c, _| {
            invoke(c, 0x801b_32d0, &[0x8034_0e10], 12)
        }),
        (0x801c_1e60, 2) => (0xf54b_747b_fa81_42c0, install),
        (0x801c_1e6c, 4) => (0x059c_5855_397e_4fe5, gather),
        (0x801c_1e7c, 2) => (0xc7a1_7a30_0cfb_4cb3, |c, _| {
            args(c, 0x801a_9c80, &[c.gpr[28] | 0x4000_0000])
        }),
        (0x801c_1e84, 32) => (0xf272_8943_5622_1f1b, stages::begin),
        (0x801c_1ec8, 32) => (0xd9a7_2ccf_b12f_ce0a, stages::even),
        (0x801c_1f04, 32) => (0xa8d9_e68b_c3cc_6ff8, stages::pair),
        (0x801c_1f48, 18) => (0xfd7d_e9d1_8bd5_691f, stages::odd),
        (0x801c_1f84, 3) => (0x3ad0_29dd_2d5e_dfba, stages::finish),
        (0x801c_1f90, 32) => (0x0419_d8b5_d9df_a142, stages::texture::<true>),
        (0x801c_1fac, 32) => (0x59a8_ceef_4754_e38f, stages::texture::<false>),
        (0x801c_2010, 9) => (0x5bb5_20e9_3660_1a70, stages::advance::<true>),
        (0x801c_202c, 2) => (0xc263_96ce_b152_616d, stages::advance::<false>),
        (0x801c_206c, 28) => (0x6268_ef4c_3095_cfb3, stages::clock),
        (0x801c_20dc, 8) => (0x4bd1_9e75_fb0d_e2fa, stages::refresh),
        (0x801c_20fc, 9) => (0xe004_9d49_4c83_e489, stages::interval),
        (0x801c_2120, 13) => (0x4118_0f79_6bba_a50e, cache::begin),
        (0x801c_2138, 7) => (0x4373_1aca_8ba9_f426, cache::region::<29, 0>),
        (0x801c_2154, 7) => (0x3027_ec23_f0ce_dbe2, cache::region::<27, 64>),
        (0x801c_2170, 7) => (0x00cb_46bf_6881_dc3d, cache::region::<30, 128>),
        (0x801c_218c, 7) => (0xe1c9_ae79_a086_d3f3, cache::next),
        (0x801c_21a8, 7) => (0x2ec0_155b_df2d_5b2e, cache::palette::<true, false>),
        (0x801c_21b4, 4) => (0xbc18_d43c_9503_d203, cache::palette::<false, false>),
        (0x801c_21c4, 5) => (0x54f7_2ac7_ed84_818c, cache::advance::<false>),
        (0x801c_21d8, 9) => (0xbb41_f975_96c1_0ffb, cache::palette::<true, true>),
        (0x801c_21e4, 6) => (0x4ffe_43ca_59c0_33dc, cache::palette::<false, true>),
        (0x801c_21fc, 5) => (0x9ede_b460_a5f4_acc4, cache::advance::<true>),
        (0x801c_2210, 30) => (0x9f40_0a09_7b8f_1d58, cache::flush),
        (0x801c_2288, 2) => (0xeb0a_55a2_da05_83ff, |c, _| args(c, 0x801c_7a40, &[2])),
        (0x801c_2294, 4) => (0xb81d_a822_caa5_0ef9, restore),
        (0x801c_22a4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801c_22c0, 5) => (0x5a4a_1e07_ff0f_f4b2, enter::<160, 0x802d_cd74>),
        (0x801c_22d4, 9) => (0xbf86_4fe4_34cc_7f62, display::begin),
        (0x801c_22f8, 2) => (0x1620_6ee0_41a7_065d, display::mode::<2, 0x801c_2344>),
        (0x801c_2304, 2) => (0xd773_10b6_4e47_075b, display::mode::<0, 0x801c_2320>),
        (0x801c_2320, 3) => (0x54d4_61a9_ced0_3aec, display::standard),
        (0x801c_2358, 5) => (0xd2bb_ec5e_9b14_cb29, display::clear),
        (0x801c_236c, 7) => (0x21d2_8200_2364_8a87, display::coordinate::<0>),
        (0x801c_2388, 7) => (0xdf48_7177_dbf2_4fb3, display::coordinate::<1>),
        (0x801c_23a4, 7) => (0xae78_ba82_3164_953f, display::coordinate::<2>),
        (0x801c_23c0, 7) => (0x1595_84cd_6f2d_4ac4, display::coordinate::<3>),
        (0x801c_23dc, 7) => (0xe8b6_33f5_8547_dd60, display::coordinate::<4>),
        (0x801c_23f8, 7) => (0xcfaa_dbac_d495_6c34, display::coordinate::<5>),
        (0x801c_2414, 7) => (0xad0f_9d58_826c_c7d8, display::coordinate::<6>),
        (0x801c_2430, 7) => (0xe24d_0f53_2a99_08cc, display::coordinate::<7>),
        (0x801c_244c, 2) => (0xfb18_161c_d96c_849c, |c, _| args(c, 0x801c_4a20, &[1])),
        (0x801c_245c, 5) => (0x4778_7366_3636_f523, display::array::<true>),
        (0x801c_2460, 4) => (0x60bb_161a_69a6_ea8f, display::array::<false>),
        (0x801c_2470, 3) => (0x778d_87f5_cb6d_eda9, display::next::<25, 0x801c_2460>),
        (0x801c_247c, 4) => (0xc895_e582_ddbd_5025, display::format::<true>),
        (0x801c_2480, 3) => (0x245d_260e_f6f6_5e2a, display::format::<false>),
        (0x801c_248c, 3) => (0x592b_496f_1dcb_6c13, display::next::<8, 0x801c_2480>),
        (0x801c_2498, 3) => (0x6be6_5919_5288_1053, |c, _| args(c, 0x801c_57a0, &[6, 0])),
        (0x801c_24a4, 3) => (0x6be6_4d19_5287_fbef, |c, _| args(c, 0x801c_57e0, &[6, 0])),
        (0x801c_24b0, 4) => (0x4731_e39d_863d_9b2d, display::indirect::<0>),
        (0x801c_24c0, 4) => (0x5864_d739_57a0_2ca2, display::indirect::<1>),
        (0x801c_24d0, 4) => (0xeac6_420f_ac69_c99b, display::indirect::<2>),
        (0x801c_24e0, 4) => (0x9fc4_1a4f_2472_1198, display::indirect::<3>),
        (0x801c_24f0, 4) => (0x074d_2622_00ee_d6f9, display::indirect::<4>),
        (0x801c_2500, 4) => (0x460c_edc6_d6c4_e9fe, display::indirect::<5>),
        (0x801c_2510, 4) => (0xfaf0_2206_4eb7_0697, display::indirect::<6>),
        (0x801c_2520, 4) => (0x2ae4_eae2_43ba_3c19, display::indirect::<7>),
        (0x801c_2530, 17) => (0x8dbc_577a_f003_fa8a, display::identity),
        (0x801c_2574, 3) => (0xed0f_75f3_94f6_f265, |c, _| {
            args(c, 0x801c_99c0, &[c.gpr[1].wrapping_add(64), 0])
        }),
        (0x801c_2580, 2) => (0x06e6_a372_731e_11f2, |c, _| args(c, 0x801c_9a60, &[0])),
        (0x801c_2588, 4) => (0xcab6_0fd2_179f_95c1, |c, _| {
            args(c, 0x801c_9a80, &[c.gpr[1].wrapping_add(64), 60, 0])
        }),
        (0x801c_2598, 4) => (0x4e7f_5b74_d777_af76, |c, _| {
            args(c, 0x801c_9a80, &[c.gpr[1].wrapping_add(64), 125, 0])
        }),
        (0x801c_25a8, 14) => (0xc548_95c2_ded4_fa46, display::viewport),
        (0x801c_25e0, 2) => (0x3271_3c9b_cd2e_82e9, |c, _| {
            args(c, 0x801c_98b0, &[c.gpr[28].wrapping_add(0x150)])
        }),
        (0x801c_25ec, 2) => (0x0622_9b72_7278_6fa4, |c, _| args(c, 0x801c_58b0, &[0])),
        (0x801c_25f4, 2) => (0xec61_15a2_db28_4d12, |c, _| args(c, 0x801c_5860, &[2])),
        (0x801c_25fc, 2) => (0x06ea_3f72_7321_50dd, |c, _| args(c, 0x801c_9d60, &[0])),
        (0x801c_2604, 5) => (0x8662_7f5e_fc03_6742, display::rect::<0x801c_9c60, true>),
        (0x801c_2618, 3) => (0x115f_44bd_ff2d_29a5, |c, _| args(c, 0x801c_9d20, &[0, 0])),
        (0x801c_2624, 2) => (0x0644_5f72_7294_f016, |c, _| args(c, 0x801c_6ac0, &[0])),
        (0x801c_262c, 8) => (0x3aa8_a5e4_1e96_f94f, |c, _| {
            args(c, 0x801c_6af0, &[4, 0, 0, 1, 0, 0, 2])
        }),
        (0x801c_264c, 4) => (0x03b3_8f23_266f_dc33, display::color::<4, 24, true>),
        (0x801c_265c, 4) => (0xa350_d644_d95f_9fe6, display::color::<4, 20, false>),
        (0x801c_266c, 8) => (0xc63b_9825_d703_ca2c, |c, _| {
            args(c, 0x801c_6af0, &[5, 0, 0, 1, 0, 0, 2])
        }),
        (0x801c_268c, 4) => (0x09ab_807b_ec1e_f794, display::color::<5, 16, true>),
        (0x801c_269c, 4) => (0xa4fa_a503_d40a_a8c1, display::color::<5, 12, false>),
        (0x801c_26b0, 3) => (0x1d29_9f12_f4ec_b312, |c, _| {
            invoke(c, 0x801c_7710, &[0x801c_19f0], 12)
        }),
        (0x801c_26bc, 3) => (0xc378_f781_444a_56bd, |c, _| {
            invoke(c, 0x801c_7730, &[0x801c_1ae0], 12)
        }),
        (0x801c_26c8, 9) => (0x4c09_bf51_d6ff_7027, display::image),
        (0x801c_26ec, 3) => (0xed29_6631_ea98_b7f0, display::texture::<0>),
        (0x801c_26f8, 3) => (0xfa77_f731_4b4e_fdf3, display::texture::<1>),
        (0x801c_2704, 3) => (0xd171_9062_519e_5f22, display::texture::<2>),
        (0x801c_2710, 3) => (0xe2ad_e961_b5ab_0895, display::texture::<3>),
        (0x801c_271c, 3) => (0xbb49_8d5c_d8f3_ef54, display::texture::<4>),
        (0x801c_2728, 3) => (0xc6c1_6f37_d601_be5f, display::texture::<5>),
        (0x801c_2734, 3) => (0xa3b9_d707_dfdd_91f6, display::texture::<6>),
        (0x801c_2740, 3) => (0xabcf_305d_7666_c3f1, display::texture::<7>),
        (0x801c_274c, 5) => (0x4f6e_5ac4_edd5_e44a, display::order::<0>),
        (0x801c_2760, 5) => (0xc8e5_2b1b_67eb_fa61, display::order::<1>),
        (0x801c_2774, 5) => (0x864e_6cfb_a2c5_5c6c, display::order::<2>),
        (0x801c_2788, 5) => (0x597d_0b8b_5610_9f84, display::order::<3>),
        (0x801c_279c, 5) => (0x35ed_0058_3f44_8421, display::order::<4>),
        (0x801c_27b0, 5) => (0x4c1c_8994_d08b_ccba, display::order::<5>),
        (0x801c_27c4, 5) => (0x2073_e7ca_3e50_69d7, display::order::<6>),
        (0x801c_27d8, 5) => (0x64ff_11fa_c242_ab98, display::order::<7>),
        (0x801c_27ec, 5) => (0xeec6_f8f9_4e45_a020, display::order::<8>),
        (0x801c_2800, 5) => (0x50a5_d128_943e_738f, display::order::<9>),
        (0x801c_2814, 5) => (0x4cd5_8636_98e7_309a, display::order::<10>),
        (0x801c_2828, 5) => (0xc92b_7f75_955d_d6f1, display::order::<11>),
        (0x801c_283c, 5) => (0xf193_70b1_663a_ae3c, display::order::<12>),
        (0x801c_2850, 5) => (0x18ba_be42_6789_3bf3, display::order::<13>),
        (0x801c_2864, 5) => (0xb144_5efb_7ffd_0a96, display::order::<14>),
        (0x801c_2878, 5) => (0xcd09_e978_c01e_42a5, display::order::<15>),
        (0x801c_288c, 2) => (0xfa2c_6a1c_d8a3_4965, |c, _| args(c, 0x801c_88f0, &[1])),
        (0x801c_2894, 3) => (0xee7a_488e_0926_ecb6, |c, _| args(c, 0x801c_8250, &[0, 3])),
        (0x801c_28a0, 6) => (0xcb90_9185_24f7_467c, |c, _| {
            args(c, 0x801c_86c0, &[7, 0, 0, 7, 0])
        }),
        (0x801c_28b8, 4) => (0xec42_825b_dc32_37ab, |c, _| {
            args(c, 0x801c_8700, &[0, 17, 0])
        }),
        (0x801c_28c8, 4) => (0x2d1e_ab44_a01a_aec2, display::index::<0x801c_8560, true>),
        (0x801c_28cc, 3) => (0x49d6_e807_3738_1d51, display::index::<0x801c_8560, false>),
        (0x801c_28d8, 3) => (0x65de_d9d6_d075_49db, |c, _| {
            args(c, 0x801c_85b0, &[c.gpr[31], 0])
        }),
        (0x801c_28e4, 4) => (0xecd6_5e75_ffc0_7526, |c, _| {
            args(c, 0x801c_8600, &[c.gpr[31], 0, 0])
        }),
        (0x801c_28f4, 3) => (0x28fd_5973_5e89_518f, display::next::<16, 0x801c_28cc>),
        (0x801c_2900, 6) => (0x175f_9732_a177_87d7, |c, _| {
            args(c, 0x801c_8640, &[0, 0, 1, 2, 3])
        }),
        (0x801c_2918, 6) => (0x078b_6153_8465_2141, |c, _| {
            args(c, 0x801c_8640, &[1, 0, 0, 0, 3])
        }),
        (0x801c_2930, 6) => (0x1365_477e_1dd6_1ada, |c, _| {
            args(c, 0x801c_8640, &[2, 1, 1, 1, 3])
        }),
        (0x801c_2948, 6) => (0xea30_8dd3_67e5_442c, |c, _| {
            args(c, 0x801c_8640, &[3, 2, 2, 2, 3])
        }),
        (0x801c_2960, 3) => (0x2522_060b_1d33_4f37, display::index::<0x801c_8130, true>),
        (0x801c_2964, 2) => (0x1dbd_5622_760e_d3e8, display::index::<0x801c_8130, false>),
        (0x801c_296c, 3) => (0x28fd_3973_5e89_1b2f, display::next::<16, 0x801c_2964>),
        (0x801c_2978, 2) => (0x067d_2b72_72c4_5d01, |c, _| args(c, 0x801c_8110, &[0])),
        (0x801c_2980, 4) => (0x4863_8f9d_8741_2607, display::indirect_order::<0>),
        (0x801c_2990, 4) => (0x5732_4339_569b_1790, display::indirect_order::<1>),
        (0x801c_29a0, 4) => (0xea52_e60f_ac07_efb9, display::indirect_order::<2>),
        (0x801c_29b0, 4) => (0x9f42_ae4f_2403_df2a, display::indirect_order::<3>),
        (0x801c_29c0, 8) => (0xcec5_89ee_3ef0_0a2d, display::fog),
        (0x801c_29e0, 4) => (0x47d9_7f9d_86cc_ee68, |c, _| {
            args(c, 0x801c_8cb0, &[0, 0, 0])
        }),
        (0x801c_29f0, 5) => (0x6d72_f03e_d42d_9bbe, |c, _| {
            args(c, 0x801c_8dc0, &[0, 4, 5, 0])
        }),
        (0x801c_2a04, 2) => (0xfa3a_6a1c_d8af_86c1, |c, _| args(c, 0x801c_8e10, &[1])),
        (0x801c_2a0c, 2) => (0xfa3a_321c_d8af_2799, |c, _| args(c, 0x801c_8e40, &[1])),
        (0x801c_2a14, 4) => (0xc6dc_7e38_3c73_817b, |c, _| {
            args(c, 0x801c_8e70, &[1, 3, 1])
        }),
        (0x801c_2a24, 2) => (0xfa39_ea1c_d8ae_ad41, |c, _| args(c, 0x801c_8eb0, &[1])),
        (0x801c_2a2c, 2) => (0xfa3d_661c_d8b1_b5cc, |c, _| args(c, 0x801c_8f90, &[1])),
        (0x801c_2a34, 3) => (0x118f_5cbd_ff56_762f, |c, _| args(c, 0x801c_8fc0, &[0, 0])),
        (0x801c_2a40, 3) => (0x1191_d4bd_ff57_c4ee, |c, _| args(c, 0x801c_8ee0, &[0, 0])),
        (0x801c_2a4c, 3) => (0x5ab1_9717_b7be_d5a7, |c, _| args(c, 0x801c_8ff0, &[1, 1])),
        (0x801c_2a58, 5) => (0x99f8_7a9f_8d0a_4c82, display::lines),
        (0x801c_2a74, 3) => (0xf045_aeb6_1999_afca, display::field),
        (0x801c_2a80, 5) => (0x86ea_235e_fc76_6486, display::rect::<0x801c_5920, true>),
        (0x801c_2a94, 3) => (0xc58c_c899_6380_f2cf, display::rect::<0x801c_59a0, false>),
        (0x801c_2aa0, 11) => (0x9dc8_84cf_bc2a_d6a4, display::scale),
        (0x801c_2acc, 2) => (0xe1f6_944d_42a4_944f, |c, _| args(c, 0x801c_5b00, &[3])),
        (0x801c_2ad4, 5) => (0x93ac_52ba_bfc2_c857, display::filter),
        (0x801c_2ae8, 2) => (0x0614_0772_726b_36cc, |c, _| args(c, 0x801c_6130, &[0])),
        (0x801c_2af0, 2) => (0x05be_b372_7222_6811, |c, _| args(c, 0x801c_5ae0, &[0])),
        (0x801c_2afc, 2) => (0xfb17_961c_d96b_ab1c, |c, _| args(c, 0x801c_5050, &[1])),
        (0x801c_2b04, 2) => (0xfb14_2a1c_d968_bdc1, |c, _| args(c, 0x801c_4fd0, &[1])),
        (0x801c_2b0c, 2) => (0x05d3_3372_7233_ea9b, |c, _| args(c, 0x801c_5090, &[0])),
        (0x801c_2b14, 5) => (0x8478_e0ec_5681_4250, |c, _| {
            args(c, 0x801c_4ff0, &[0, 0, 1, 15])
        }),
        (0x801c_2b28, 3) => (0x4bec_66ec_3418_5b7f, |c, _| args(c, 0x801c_4fa0, &[7, 0])),
        (0x801c_2b34, 2) => (0xfb13_7a1c_d967_92b1, |c, _| args(c, 0x801c_4fb0, &[1])),
        (0x801c_2b3c, 3) => (0x1268_84be_000e_aae7, |c, _| args(c, 0x801c_5070, &[0, 0])),
        (0x801c_2b48, 4) => (0x6a7f_bd3a_f32c_1f96, |c, _| {
            args(c, 0x801c_50b0, &[1, 7, 1])
        }),
        (0x801c_2b58, 3) => (0xad02_7ab4_da77_80af, |c, _| {
            args(c, 0x801c_9e20, &[35, 22])
        }),
        (0x801c_2b68, 2) => (0x87dc_ec65_9766_59a5, leave::<160, 0x802d_cdc0>),
        (0x801c_2b70, 4) => (0x4bca_5265_6cc3_d35a, finish::<160>),
        (0x801c_2ce0, 20) => (0xfd82_2374_8522_33c2, fifo_base),
        (0x801c_2d30, 5) => (0xeed1_3c48_e53d_0464, fifo_cursors),
        (0x801c_2d50, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn invoke(c: &mut Cpu, target: u32, values: &[u32], bytes: u32) -> Option<u32> {
    c.gpr[3..3 + values.len()].copy_from_slice(values);
    call(c, target, c.pc + bytes)
}

// The short setters assign one word per argument, then branch.
fn args(c: &mut Cpu, target: u32, values: &[u32]) -> Option<u32> {
    invoke(c, target, values, 4 * (values.len() as u32 + 1))
}

fn single(bits: u32) -> [f64; 2] {
    [f64::from_bits(fp::single_to_double(bits)); 2]
}

fn driver(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let object = word(m, c.gpr[13].wrapping_sub(0x60d8))?;
    c.gpr[27] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    invoke(c, 0x801a_b1c0, &[object], 16)
}

fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = word(m, c.gpr[2].wrapping_sub(0x4ef8))?;
    m.ram(gx, 0x5fb)?;
    for (i, v) in [0, 1, 1].into_iter().enumerate() {
        m.write_u8(gx + 0x5f8 + i as u32, v).unwrap();
    }
    m.write_u32(gx + 0x5e4, 0).unwrap();
    m.write_u32(gx + 0x5e8, 0).unwrap();
    c.gpr[31] = gx;
    c.gpr[0] = 0;
    c.gpr[29] = 1;
    invoke(c, 0x801c_4a50, &[1, 0], 44)
}

fn devices(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = c.gpr[13].wrapping_sub(0x4df0);
    m.ram(table, 16)?;
    let cp = 0xcc00_0000;
    let pi = cp + 0x3000;
    let pe = cp + 0x1000;
    let vi = cp + 0x4000;
    for (off, base) in [(4, cp), (0, pi), (8, pe), (12, vi)] {
        m.write_u32(table + off, base).unwrap();
    }
    c.gpr[0] = vi;
    invoke(c, 0x801c_3540, &[pe, cp, pi], 36)
}

fn fifo(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = 0x8039_0000;
    invoke(c, 0x801c_2ce0, &[BUFFER, c.gpr[27], c.gpr[26]], 20)
}

fn installed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[13].wrapping_sub(0x4dcc))? as i32;
    c.gpr[0] = flag as u32;
    branch(c, flag.cmp(&0), flag != 0, 0x801c_1e64, 12)
}

fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4dcc), c.gpr[29])?;
    call(c, 0x801c_5280, c.pc + 8)
}

fn gather(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[3];
    invoke(c, 0x801a_9ca0, &[0x0c00_8000, 0x0c01_0000], 16)
}

fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    invoke(c, 0x802d_cdbc, &[BUFFER], 16)
}

struct BufferBounds {
    start: u32,
    end: u32,
    size: u32,
    high: u32,
    low: u32,
}

impl BufferBounds {
    fn new(start: u32, size: u32) -> Self {
        Self {
            start,
            end: start.wrapping_add(size).wrapping_sub(4),
            size,
            high: size.wrapping_sub(0x4000),
            low: (size >> 1) & !31,
        }
    }
}

fn fifo_base(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[3];
    let bounds = BufferBounds::new(c.gpr[4], c.gpr[5]);
    m.ram(dest, 32)?;
    push::<32, 29>(c, m)?;
    for (off, value) in [
        (0, bounds.start),
        (4, bounds.end),
        (8, bounds.size),
        (28, 0),
        (12, bounds.high),
        (16, bounds.low),
    ] {
        m.write_u32(dest + off, value).unwrap();
    }
    c.gpr[0] = bounds.low;
    c.gpr[7] = bounds.end;
    c.gpr[6] = bounds.high;
    c.gpr[31] = 0;
    c.gpr[30] = bounds.start;
    c.gpr[29] = dest;
    call(c, 0x801b_1140, c.pc + 80)
}

fn fifo_cursors(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[29].wrapping_add(20);
    m.ram(dest, 12)?;
    m.write_u32(dest, c.gpr[30]).unwrap();
    m.write_u32(dest + 4, c.gpr[30]).unwrap();
    m.write_u32(dest + 8, c.gpr[31]).unwrap();
    let count = c.gpr[31] as i32;
    branch(c, count.cmp(&0), count >= 0, 0x801c_2d4c, 20)
}
