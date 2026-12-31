//! E1 DVD file system, read scheduling and command completion. Each
//! handler stops at the recorded boundary, including interrupt transitions.
use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, result, store, word, Cpu, Mem, Native};

mod completion;
mod file;
mod init;
mod lookup;
mod queue;
mod request;
mod state;
#[cfg(test)]
mod tests;

const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const BUSY: u32 = 0x801c_dd30;
const CALLBACK: u32 = 0x801c_e2e0;
const HISTORY: u32 = 0x8039_5a40;
const TABLE: u32 = 0x4d78;
const HISTORY_INDEX: u32 = 0x4d60;
const PAUSED: u32 = 0x4d5c;
const ACTIVE: u32 = 0x4cd0;
const COMMAND: u32 = 0x4cdc;
const WAITERS: u32 = 0x4d88;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_a650, 6) => (0x1f8f_9a51_f201_d10a, lookup::boot),
        (0x801c_a668, 6) => (0xd085_62ec_84f7_4b39, lookup::strings),
        (0x801c_a680, 5) => (0xc5df_b806_e160_d526, enter::<48, 0x802d_cd64>),
        (0x801c_a694, 9) => (0xfa72_53b8_344e_1d4d, lookup::begin),
        (0x801c_a6ac, 3) => (0xff20_0d4f_863a_4b6d, lookup::character),
        (0x801c_a6c0, 2) => (0xb4c1_f8ef_f806_3b6a, signed::<0, 47, false, 0x801c_a6d4>),
        (0x801c_a6c8, 3) => (0x7813_8747_11e7_81a5, lookup::root),
        (0x801c_a6d4, 2) => (0xc171_541a_7556_71b5, signed::<0, 46, false, 0x801c_a750>),
        (0x801c_a750, 3) => (0xe3f3_f760_097f_bdeb, flag::<0x6078, 0, false, 0x801c_a804>),
        (0x801c_a804, 2) => (0x8ebf_78ad_cbbc_b11c, lookup::start),
        (0x801c_a810, 4) => (0xf29b_23b7_1ac6_8aa7, lookup::scan::<true>),
        (0x801c_a814, 3) => (0xe5a6_b177_d7e3_a233, lookup::scan::<false>),
        (0x801c_a820, 2) => (0xb7e0_feef_faad_6bf9, signed::<0, 47, false, 0x801c_a810>),
        (0x801c_a828, 14) => (0x51c1_2f9f_299b_211b, lookup::directory),
        (0x801c_a860, 4) => (0x223d_fd80_8d73_a820, lookup::entry),
        (0x801c_a870, 2) => (0x7eb5_8b0c_4a33_3fb2, signed::<25, 1, true, 0x801c_a930>),
        (0x801c_a878, 4) => (0x9653_a433_08b8_9395, lookup::name),
        (0x801c_a888, 6) => (0xe3d7_132e_aa58_9623, lookup::disc_byte),
        (0x801c_a8a0, 3) => (0x3aad_da05_efc7_0576, lookup::valid::<29>),
        (0x801c_a8b0, 8) => (0x13b9_3d35_d15a_6883, lookup::path_byte),
        (0x801c_a8d0, 3) => (0x865e_75ac_889b_a549, lookup::valid::<23>),
        (0x801c_a8e0, 4) => (0xe7bd_a14c_a7d4_d6b0, lookup::equal),
        (0x801c_a8f0, 2) => (0x3b1b_d7fd_dbeb_e158, lookup::matched::<0>),
        (0x801c_a8f8, 3) => (0x3b23_9dd1_5b01_ea47, lookup::end),
        (0x801c_a904, 4) => (0x330c_b93d_9190_aa19, lookup::slash),
        (0x801c_a914, 2) => (0x9789_7370_0d1a_4544, signed::<9, 0, false, 0x801c_a924>),
        (0x801c_a91c, 2) => (0x4a74_e2fd_3e5d_4dff, lookup::matched::<1>),
        (0x801c_a928, 2) => (0x298d_5e67_2cf5_4ce6, signed::<9, 1, true, 0x801c_a954>),
        (0x801c_a930, 2) => (0x74c4_022e_2020_346c, signed::<6, 0, true, 0x801c_a940>),
        (0x801c_a938, 2) => (0x3a48_e2be_20c3_78b6, lookup::skip),
        (0x801c_a940, 3) => (0x62fd_bc58_be33_4820, lookup::next::<true>),
        (0x801c_a944, 2) => (0x3225_fbcb_5a45_3596, lookup::next::<false>),
        (0x801c_a94c, 2) => (0x14f2_0aeb_b22d_ba5b, lookup::missing),
        (0x801c_a954, 2) => (0x45e0_23e5_277a_78a8, signed::<25, 0, false, 0x801c_a960>),
        (0x801c_a960, 4) => (0x1d85_bcf1_2e45_2738, lookup::descend),
        (0x801c_a970, 2) => (0x7561_4caa_d05c_5897, leave::<48, 0x802d_cdb0>),
        (0x801c_a978, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801c_a990, 2) => (0xe8c5_d2b6_5816_ac55, lookup::negative),
        (0x801c_a998, 3) => (0xb63d_6d9a_3827_84f1, lookup::bounds),
        (0x801c_a9a4, 5) => (0x7a52_8f5f_d1e8_b448, lookup::file),
        (0x801c_a9c0, 14) => (0x6a4f_8f22_bc0b_fb8b, lookup::open),
        (0x801c_aa00, 4) => (0x2df6_48f8_c54e_4954, file::close),
        (0x801c_aa10, 5) => (0x72d7_0d8a_a9d0_d2a1, return_value::<16, 32, 1>),
        (0x801c_aa30, 5) => (0x31b9_7e0b_8b7a_2edb, enter::<32, 0x802d_cd70>),
        (0x801c_aa44, 8) => (0x50a7_e235_f00b_b83c, file::begin::<true>),
        (0x801c_aa64, 3) => (0x4a8b_7230_3f12_666d, file::offset),
        (0x801c_aa88, 2) => (0x360c_143a_4cb8_f15a, file::end::<29, 28>),
        (0x801c_aa90, 4) => (0x3f64_355e_ecdb_4553, file::limit::<26>),
        (0x801c_aab8, 11) => (0xe6ce_e069_293a_528a, file::submit::<true>),
        (0x801c_aae4, 3) => (0x4cf6_64b6_0ceb_a81a, file::accepted),
        (0x801c_aaf0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801c_ab00, 3) => (0x1dd9_7df8_67ca_1a5f, file::callback),
        (0x801c_ab0c, 2) => (0xffb2_1842_eb59_4248, file::invoke),
        (0x801c_ab20, 5) => (0x31bc_f60b_8b7d_309a, enter::<32, 0x802d_cd74>),
        (0x801c_ab34, 7) => (0xc7a0_f191_d96a_0140, file::begin::<false>),
        (0x801c_ab50, 3) => (0x4a8b_7230_3f12_666d, file::offset),
        (0x801c_ab74, 2) => (0x268b_44b5_6b11_08e8, file::end::<31, 29>),
        (0x801c_ab7c, 4) => (0x4cdf_abc2_b413_3a7c, file::limit::<27>),
        (0x801c_aba4, 10) => (0xf249_f31b_17dd_b456, file::submit::<false>),
        (0x801c_abcc, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801c_abdc>),
        (0x801c_abe0, 4) => (0x665c_35c0_ba9a_5500, file::wait::<true>),
        (0x801c_abe4, 3) => (0x82eb_ebf4_d5de_a0c6, file::wait::<false>),
        (0x801c_abf0, 2) => (0xbe6a_5c7e_a36b_714b, file::transferred),
        (0x801c_abf8, 2) => (0x4abc_fbcf_6dc2_dce1, signed::<0, -1, false, 0x801c_ac08>),
        (0x801c_ac08, 2) => (0x4f5d_f61b_ee2c_1945, signed::<0, 10, false, 0x801c_ac18>),
        (0x801c_ac18, 2) => (0xf773_6cdc_7c67_374a, file::sleep),
        (0x801c_ac24, 2) => (0x72bf_263d_6e6f_6867, unlock::<31>),
        (0x801c_ac2c, 3) => (0x1cea_4b61_cf73_3d03, file::resume),
        (0x801c_ac38, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801c_ac50, 2) => (0xf770_8fdc_7c65_3cec, file::wake),
        (0x801c_ad30, 8) => (0xb722_88c0_b5e2_659c, init::begin),
        (0x801c_ad50, 2) => (0x31bf_d09f_07fd_0bab, init::version),
        (0x801c_ad58, 3) => (0x6fa5_53d0_55aa_c0d8, init::start),
        (0x801c_ad64, 3) => (0x6532_9533_d158_373f, flag::<0x5048, 0, false, 0x801c_adcc>),
        (0x801c_ad70, 4) => (0xae85_c7ad_4f7c_77da, init::boot_flag),
        (0x801c_add4, 7) => (0x69e0_2584_e750_760b, init::waiters),
        (0x801c_adf8, 5) => (0x3751_e8c0_f1e8_cf1a, init::disc),
        (0x801c_ae0c, 3) => (0x755c_d0be_6e31_0928, init::legacy),
        (0x801c_ae20, 5) => (0xb216_430f_8356_84df, init::clear),
        (0x801c_ae34, 5) => (0x78ac_0c76_1c84_0601, init::copy),
        (0x801c_ae48, 9) => (0x3cf1_d3aa_da66_5959, init::id),
        (0x801c_ae6c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801c_da10, 7) => (0x9c0d_1c99_aaf3_d014, state::ready),
        (0x801c_da44, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801c_da58>),
        (0x801c_da4c, 3) => (0xa6ad_1372_1b39_b403, state::idle),
        (0x801c_da5c, 4) => (0x9ec8_6c16_d972_ac77, state::activate),
        (0x801c_daa4, 5) => (0xddb9_42a8_0246_0bdb, state::begin),
        (0x801c_dab8, 3) => (
            0xb1ec_3392_a8c7_17f0,
            state::kind::<0, 14, true, 0x801c_dad0>,
        ),
        (0x801c_dac4, 3) => (
            0x3724_dd4e_2685_5d7a,
            state::kind::<0, 35, false, 0x801c_dad8>,
        ),
        (0x801c_dad0, 5) => (0xa67b_deae_06c2_593b, state::reset),
        (0x801c_dad8, 3) => (0xf7de_0dc8_d9fb_c4d6, flag::<0x4d4c, 0, true, 0x801c_dcc0>),
        (0x801c_dcc0, 3) => (0x126a_92d6_ee82_b7d8, state::resume),
        (0x801c_dccc, 2) => (0x60a0_0f3f_c2f8_48de, signed::<0, 0, true, 0x801c_dd00>),
        (0x801c_dd00, 4) => (0xb2b6_6019_9756_afb8, state::dispatch),
        (0x801c_dd18, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801c_dd30, 5) => (0xba6c_f706_da1b_2c2b, enter::<48, 0x802d_cd70>),
        (0x801c_dd44, 7) => (0xd9b9_197b_6bb4_07cb, state::busy),
        (0x801c_dd60, 6) => (0x7311_7d22_4ad4_4a86, state::jump::<30, 4, 0x8034_1884>),
        (0x801c_dd78, 3) => (0xb812_1e95_32b6_eef4, state::range),
        (0x801c_dd84, 4) => (0x30e1_7670_8435_e0a8, state::index),
        (0x801c_dd9c, 15) => (0x1f1d_ee86_b5cc_53b6, state::log::<false, false>),
        (0x801c_ddd8, 9) => (0x9c36_24c3_0e41_7dc5, state::timestamp),
        (0x801c_ddfc, 3) => (0x5b1d_5cad_9b74_27f6, state::check),
        (0x801c_de08, 6) => (0xc99f_6765_f75d_fd3e, state::jump::<0, 3, 0x8034_17d8>),
        (0x801c_de44, 3) => (0x6155_6ec0_cd2e_36ac, state::empty),
        (0x801c_de88, 2) => (0x066c_4b72_72b6_202e, state::clear),
        (0x801c_de90, 6) => (0x7116_6665_0651_3c73, state::remaining),
        (0x801c_dea8, 8) => (0x7028_67f1_f0db_51bc, state::chunk::<true>),
        (0x801c_deac, 7) => (0xfef7_fa32_fc71_2ca7, state::chunk::<false>),
        (0x801c_dec8, 4) => (0x30e1_7670_8435_e0a8, state::index),
        (0x801c_ded8, 17) => (0xe706_8469_b3ba_c836, state::log::<true, true>),
        (0x801c_dee0, 15) => (0xbd4f_c106_bcac_cdff, state::log::<true, false>),
        (0x801c_df1c, 9) => (0x9c38_d4c3_0e43_2bac, state::timestamp),
        (0x801c_df40, 10) => (0xec55_a07c_167d_ccee, state::read),
        (0x801c_dfd8, 2) => (0x067d_7b72_72c4_e4f1, state::clear),
        (0x801c_dfe0, 6) => (0x78cb_7562_88d0_d6a7, state::inquiry),
        (0x801c_e2c8, 2) => (0x7f06_35aa_d619_e952, leave::<48, 0x802d_cdbc>),
        (0x801c_e2d0, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801c_e2e0, 10) => (0x4c13_bb5c_7436_adfd, completion::begin),
        (0x801c_e308, 3) => (
            0x7185_a193_3ea9_2b9a,
            flag::<HISTORY_INDEX, 0, false, 0x801c_e324>,
        ),
        (0x801c_e324, 8) => (0x7975_0ff9_b82c_92de, completion::log),
        (0x801c_e344, 2) => (
            0xb79e_c8f9_4e78_7282,
            unsigned::<31, 16, false, 0x801c_e364>,
        ),
        (0x801c_e364, 2) => (
            0x2c07_dba6_0b6d_8d52,
            unsigned::<31, 32, false, 0x801c_e384>,
        ),
        (0x801c_e384, 3) => (
            0xf67a_e27f_e028_9eab,
            state::kind::<0, 3, true, 0x801c_e39c>,
        ),
        (0x801c_e390, 3) => (
            0x115c_8675_7d4f_521b,
            state::kind::<0, 15, false, 0x801c_e4e0>,
        ),
        (0x801c_e4e0, 3) => (
            0xff58_6f8b_7ab5_61a5,
            state::kind::<4, 1, true, 0x801c_e50c>,
        ),
        (0x801c_e4ec, 2) => (0xfca6_c9b9_81c5_8dce, unsigned::<4, 4, true, 0x801c_e50c>),
        (0x801c_e4f4, 2) => (0xd968_3ea4_98e0_478d, unsigned::<4, 5, true, 0x801c_e50c>),
        (0x801c_e4fc, 2) => (0x930e_0745_6591_2431, unsigned::<4, 33, true, 0x801c_e50c>),
        (0x801c_e504, 2) => (0xc747_861d_dadf_b251, unsigned::<4, 14, false, 0x801c_e514>),
        (0x801c_e50c, 2) => (0xa318_9292_2f11_e00e, completion::transfer),
        (0x801c_e52c, 2) => (0x60a0_1b3f_c2f8_5d42, signed::<0, 0, true, 0x801c_e55c>),
        (0x801c_e534, 2) => (0x7a6a_fbbe_7e41_9c46, completion::bits::<9, 0x801c_e548>),
        (0x801c_e53c, 3) => (0x3acf_2527_2ba0_c818, completion::size),
        (0x801c_e54c, 7) => (0x3347_19c5_327d_4d0d, completion::advance),
        (0x801c_e5c8, 2) => (0xff54_0fe6_4138_cc3e, completion::bits::<1, 0x801c_eb64>),
        (0x801c_e5d0, 5) => (0xd359_8919_d8ea_344a, completion::reset),
        (0x801c_e640, 3) => (
            0xe406_dad2_72d2_b9b7,
            state::kind::<0, 32, false, 0x801c_e694>,
        ),
        (0x801c_e694, 3) => (0x3d60_4587_83e3_91df, flag::<0x4d50, 0, true, 0x801c_e700>),
        (0x801c_e700, 3) => (0x9bfb_b436_4247_c7da, completion::normal),
        (0x801c_e70c, 3) => (
            0x22b3_a8fc_6631_c409,
            state::kind::<0, 38, false, 0x801c_e7c8>,
        ),
        (0x801c_e7c8, 3) => (
            0x196b_c751_4d31_11af,
            state::kind::<0, 36, false, 0x801c_e840>,
        ),
        (0x801c_e840, 3) => (
            0x9fff_3221_754b_e252,
            state::kind::<0, 40, false, 0x801c_e958>,
        ),
        (0x801c_e958, 3) => (
            0x95fd_f4cb_dd21_8624,
            state::kind::<0, 41, false, 0x801c_e9b4>,
        ),
        (0x801c_e9b4, 3) => (
            0xff58_6f8b_7ab5_61a5,
            state::kind::<4, 1, true, 0x801c_e9e0>,
        ),
        (0x801c_e9c0, 2) => (0xfca6_c9b9_81c5_8dce, unsigned::<4, 4, true, 0x801c_e9e0>),
        (0x801c_e9c8, 2) => (0xd968_3ea4_98e0_478d, unsigned::<4, 5, true, 0x801c_e9e0>),
        (0x801c_e9d0, 2) => (0x930e_0745_6591_2431, unsigned::<4, 33, true, 0x801c_e9e0>),
        (0x801c_e9d8, 2) => (0xc747_861d_dadf_b251, unsigned::<4, 14, false, 0x801c_e9e8>),
        (0x801c_e9e0, 2) => (0xa318_9292_2f11_e00e, completion::transfer),
        (0x801c_ea00, 2) => (0x60a0_333f_c2f8_860a, signed::<0, 0, true, 0x801c_ea58>),
        (0x801c_ea08, 5) => (0x515b_a3e8_f9db_0e6a, completion::progress),
        (0x801c_ea24, 7) => (0xcc6f_2d97_6212_8f6a, completion::finish),
        (0x801c_ea40, 4) => (0x4d08_97ac_05e6_1e95, completion::invoke),
        (0x801c_eca4, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801c_ecc0, 19) => (0xb73b_1428_3d9d_964d, request::begin::<false>),
        (0x801c_ed0c, 2) => (0xf7f6_3b5b_90cd_f266, unsigned::<9, 1, true, 0x801c_ed34>),
        (0x801c_ed34, 3) => (0xb438_a415_7232_7fdb, request::invalidate::<29>),
        (0x801c_ed44, 6) => (0x0fb0_1881_175c_6af2, request::enqueue::<false>),
        (0x801c_ed5c, 4) => (0x9d7c_053c_c769_41b5, request::active::<false>),
        (0x801c_ed6c, 3) => (0xeab7_ba17_5095_5af2, flag::<PAUSED, 0, false, 0x801c_ed7c>),
        (0x801c_ed7c, 2) => (0x7258_9f28_eea2_b30a, unlock::<30>),
        (0x801c_ed84, 8) => (0x1703_74d5_1a8b_802f, return_reg::<32, 29, 31>),
        (0x801c_edb0, 17) => (0x81b7_4eba_187b_dc5c, request::begin::<true>),
        (0x801c_edf4, 2) => (0x63fc_899b_00bb_7c40, unsigned::<7, 1, true, 0x801c_ee1c>),
        (0x801c_edfc, 2) => (0xc9fe_b32b_2515_7883, unsigned::<7, 4, true, 0x801c_ee1c>),
        (0x801c_ee04, 2) => (0x940e_5270_10d7_cd74, unsigned::<7, 5, true, 0x801c_ee1c>),
        (0x801c_ee0c, 2) => (0xf9d9_16ea_aaa9_0c98, unsigned::<7, 33, true, 0x801c_ee1c>),
        (0x801c_ee14, 2) => (0xa8d8_f2cb_b3f9_f834, unsigned::<7, 14, false, 0x801c_ee28>),
        (0x801c_ee1c, 3) => (0x6d6b_7a81_4efa_5cac, request::invalidate::<31>),
        (0x801c_ee2c, 6) => (0x06c9_877f_5c89_cbf6, request::enqueue::<true>),
        (0x801c_ee44, 4) => (0x9d7c_053c_c769_41b5, request::active::<true>),
        (0x801c_ee54, 3) => (0xeab7_ba17_5095_5af2, flag::<PAUSED, 0, false, 0x801c_ee64>),
        (0x801c_ee64, 2) => (0x724e_6728_ee99_ff5d, unlock::<30>),
        (0x801c_ee6c, 7) => (0x9ecc_a547_0f01_542b, return_reg::<16, 30, 31>),
        (0x801c_ee90, 8) => (0x9dae_81ab_5c93_2066, request::lock::<false>),
        (0x801c_eeb0, 4) => (0xf963_2619_bedd_82f4, request::status::<true>),
        (0x801c_eec8, 3) => (0xd6e6_6af0_b22d_4a3b, request::status::<false>),
        (0x801c_eedc, 5) => (0xb085_0022_ebc0_9dd9, request::dummy),
        (0x801c_ef2c, 3) => (0x974a_2527_5d71_2c30, request::report),
        (0x801c_ef38, 8) => (0x1703_74d5_1a8b_802f, return_reg::<32, 29, 31>),
        (0x801c_ef60, 6) => (0x4e89_32e4_a17b_5f09, request::drive),
        (0x801c_ef78, 4) => (0x4825_bfb3_fea4_a8f1, request::paused),
        (0x801c_ef90, 3) => (0x7911_f05c_0146_4f4f, flag::<0x4d58, 0, true, 0x801c_efa4>),
        (0x801c_efa4, 3) => (0xd250_4b2b_3a0e_aada, flag::<ACTIVE, 3, false, 0x801c_efb8>),
        (0x801c_efb0, 2) => (0xd0e5_a508_5872_8b82, request::idle),
        (0x801c_efd8, 2) => (0x71d7_5a3d_6da9_dfa7, unlock::<31>),
        (0x801c_efe0, 7) => (0x89be_991e_ef30_2753, return_reg::<16, 30, 30>),
        (0x801c_f060, 9) => (0x5ef3_ce07_0ea9_6ff9, request::lock::<true>),
        (0x801c_f084, 5) => (0x5604_227c_c8b8_9821, request::cancel_state),
        (0x801c_f098, 6) => (0xe2eb_08fa_f2bc_efa8, state::jump::<0, 4, 0x8034_19e8>),
        (0x801c_f0b0, 2) => (0xf5e4_967b_c6c7_779a, signed::<30, 0, true, 0x801c_f39c>),
        (0x801c_f0b8, 5) => (0x5c71_fdf3_0c96_c9f3, request::callback),
        (0x801c_f39c, 2) => (0x726d_9e3d_6e2a_2a27, unlock::<31>),
        (0x801c_f3a4, 8) => (0x4e41_1d0b_37d5_256d, return_value::<32, 29, 1>),
        (0x801c_f3d0, 10) => (0x2128_a621_5ddb_bc5c, request::cancel),
        (0x801c_f3f8, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801c_f408>),
        (0x801c_f40c, 5) => (0x74e3_ad64_2977_6967, request::poll),
        (0x801c_f468, 2) => (0x71cd_5728_ee2c_6943, unlock::<30>),
        (0x801c_f470, 8) => (0x697d_3ee0_8bdb_aa06, return_value::<32, 29, 0>),
        (0x801c_f490, 2) => (0xf648_f5dc_7b6a_252d, file::wake),
        (0x801c_fa70, 14) => (0x1e3a_2792_466b_3a78, queue::init),
        (0x801c_fab0, 8) => (0xfbea_ab51_b7f8_a7c5, queue::push_lock),
        (0x801c_fad0, 11) => (0x1bde_5446_53d6_64b8, queue::insert),
        (0x801c_fafc, 7) => (0xc1ac_01ef_21e1_17fd, return_value::<16, 30, 1>),
        (0x801c_fb20, 5) => (0xa451_ae02_79dc_f286, queue::lock::<true>),
        (0x801c_fb34, 8) => (0x3c9e_f207_da71_a5fc, queue::scan::<true, true>),
        (0x801c_fb48, 3) => (0x7bde_b4be_877e_2aa2, queue::scan::<true, false>),
        (0x801c_fb5c, 10) => (0x3830_13e8_1cd5_0341, queue::unlink),
        (0x801c_fb84, 5) => (0x88ca_7895_92c6_f690, queue::detach),
        (0x801c_fb98, 3) => (0xb7c3_2b1c_c9f5_38bd, queue::next::<true>),
        (0x801c_fbac, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801c_fbc0, 4) => (0x0fa3_60f1_dab9_05f1, queue::lock::<false>),
        (0x801c_fbd0, 7) => (0x0011_b5bc_15b7_44a7, queue::scan::<false, true>),
        (0x801c_fbe0, 3) => (0x7bde_6cbe_877d_b04a, queue::scan::<false, false>),
        (0x801c_fbf0, 2) => (0xfb73_151c_d9b9_2e96, queue::found),
        (0x801c_fbf8, 2) => (0x1d1d_e9bb_c1cc_f110, queue::next::<false>),
        (0x801c_fc04, 5) => (0xcdfd_cc8f_c217_cda2, return_value::<16, 32, 0>),
        (0x801c_fc08, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801d_08d0, 6) => (0x6b96_bba2_ead1_bbba, init::fatal),
        (0x801d_08e8, 7) => (0x5e16_0feb_d205_4963, init::previous),
        (0x801d_0904, 4) => (0x38f0_ebc1_7d4b_e850, init::install),
        (0x801d_0914, 6) => (0xf5bc_5a1d_146c_bc8b, return_reg::<16, 31, 31>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn sda(c: &Cpu, offset: u32) -> u32 {
    c.gpr[13].wrapping_sub(offset)
}
fn field(m: &Mem, base: u32, offset: u32) -> Option<u32> {
    word(m, base.wrapping_add(offset))
}

fn signed<const R: usize, const K: i32, const EQ: bool, const DEST: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&K), (v == K) == EQ, DEST, 8)
}
fn unsigned<const R: usize, const K: u32, const EQ: bool, const DEST: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R];
    branch(c, v.cmp(&K), (v == K) == EQ, DEST, 8)
}
fn flag<const FIELD: u32, const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = word(m, sda(c, FIELD))?;
    c.gpr[REG] = value;
    branch(c, (value as i32).cmp(&0), (value == 0) == ZERO, TARGET, 12)
}
fn unlock<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R];
    call(c, RESTORE, c.pc + 8)
}
fn return_reg<const SIZE: u32, const FIRST: usize, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG];
    let target = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = value;
    Some(target)
}
fn return_value<const SIZE: u32, const FIRST: usize, const VALUE: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let target = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = VALUE;
    Some(target)
}

// Predict an address reload after one store before committing either
// change. Physical byte identity covers mirrors and partial overlap.
fn after_store(m: &Mem, source: u32, dest: u32, value: u32) -> Option<u32> {
    let src = m.ram(source, 4)?;
    let dst = m.ram(dest, 4)?;
    let mut bytes: [u8; 4] = src.try_into().ok()?;
    for (i, b) in dst.iter().enumerate() {
        if let Some(j) = src.iter().position(|p| std::ptr::eq(p, b)) {
            bytes[j] = value.to_be_bytes()[i];
        }
    }
    Some(u32::from_be_bytes(bytes))
}
