//! E1 NAND requests. Paths are guest buffers. The existing ISFS calls,
//! error reporting and completion functions stay separate dispatcher steps.
use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, result, store, word, Cpu, Mem, Native};

mod errors;
mod file;
mod path;
mod paths;
mod permissions;
mod records;
mod safe;
mod service;
mod sync;
#[cfg(test)]
mod tests;
mod transaction;

pub use paths::banner;
pub use permissions::{compose, split_fields as split};
pub use records::{File, Request};
pub use sync::status;
pub use transaction::file_paths;

const INITIALIZED: u32 = 0x801d_a550;
const ERROR: u32 = 0x801d_a570;
const ABSOLUTE: u32 = 0x801d_a6e0;
const PRIVATE: u32 = 0x801d_a4b0;
const STRLEN: u32 = 0x802d_c69c;
const STRCPY: u32 = 0x802e_1938;
const STRNCMP: u32 = 0x802e_1bd0;
const STATE: u32 = 0x8034_35e0;
const CURRENT_DIR: u32 = STATE + 96;
const STATUS: u32 = 0x4c40;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_89f0, 10) => (0x9575_cc6c_3423_6735, file::begin),
        (0x801d_8a18, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x801d_8a38>),
        (0x801d_8a20, 4) => (0x1f65_0bce_1722_1554, file::read),
        (0x801d_8a3c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801d_8a60, 5) => (0x28b7_790b_8646_cfdc, enter::<32, 0x802d_cd74>),
        (0x801d_8a74, 6) => (0x7e83_f811_e7d0_c15a, file::begin_async),
        (0x801d_8a8c, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_8a9c>),
        (0x801d_8a9c, 8) => (0x2fc1_8f0e_4f24_12ee, file::read_async),
        (0x801d_8ac0, 2) => (0x37c0_2826_f377_05f6, leave::<32, 0x802d_cdc0>),
        (0x801d_8ac8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801d_9040, 11) => (0xb0ff_4898_3dda_c160, file::length),
        (0x801d_906c, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_907c>),
        (0x801d_907c, 3) => (0x216b_ccfe_213d_1ef9, file::stats),
        (0x801d_9088, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x801d_90a8>),
        (0x801d_9090, 2) => (0x1750_cf32_2434_d53b, test::<31, 0, true, 0x801d_90a8>),
        (0x801d_9098, 3) => (0xf141_d81e_d359_6d5b, file::write_length),
        (0x801d_90ac, 7) => (0xcfb9_b68b_9b5f_6c1f, unwind::<30>),
        (0x801d_9130..=0x801d_91ac, _) => return permissions::select(pc, words),
        (0x801d_94a0, 5) => (0x41ae_551a_f4c2_ce6f, enter::<96, 0x802d_cd74>),
        (0x801d_94b4, 25) => (0x2820_6e88_36cc_1c58, file::prepare),
        (0x801d_9518, 2) => (0x61f8_5e89_1894_59b9, test::<30, 0, false, 0x801d_9538>),
        (0x801d_9520, 2) => (0xa86b_6f10_efce_f32e, file::private::<1>),
        (0x801d_9528, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9538>),
        (0x801d_9538, 2) => (0x6149_1a72_d409_98b6, test::<27, 3, true, 0x801d_9554>),
        (0x801d_9540, 2) => (0x2545_781d_c5ca_e474, test::<27, 1, true, 0x801d_955c>),
        (0x801d_9554, 2) => (0x19e7_3c93_a0a8_a3c3, file::mode::<3>),
        (0x801d_955c, 2) => (0x32ef_bb6d_fea3_3401, file::mode::<1>),
        (0x801d_9568, 2) => (0x1dca_8216_d89f_3759, test::<29, 0, true, 0x801d_958c>),
        (0x801d_9570, 6) => (0x2122_2182_9ed7_0cfd, file::submit),
        (0x801d_9598, 2) => (0x5f74_caf1_610a_30c8, leave::<96, 0x802d_cdc0>),
        (0x801d_95a0, 4) => (0xddc8_ac2e_c01c_fbda, finish::<96>),
        (0x801d_96d0, 5) => (0x2a3e_bd0b_8793_9cfd, enter::<32, 0x802d_cd74>),
        (0x801d_96e4, 6) => (0x7ead_2011_e7f4_0a66, file::begin_async),
        (0x801d_96fc, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_970c>),
        (0x801d_970c, 8) => (0x44d3_f176_41ee_2e94, file::open::<false>),
        (0x801d_9730, 2) => (0x3636_1826_f228_5b5a, leave::<32, 0x802d_cdc0>),
        (0x801d_9738, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801d_9750, 5) => (0x2a3e_3d0b_8792_c37d, enter::<32, 0x802d_cd74>),
        (0x801d_9764, 6) => (0x7eb1_a811_e7f8_da55, file::begin_async),
        (0x801d_977c, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_978c>),
        (0x801d_978c, 8) => (0x82c7_1095_4655_0d46, file::open::<true>),
        (0x801d_97b0, 2) => (0x3636_9826_f229_34da, leave::<32, 0x802d_cdc0>),
        (0x801d_97b8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801d_97d0, 7) => (0xa61c_77d6_de72_97c0, file::completion::<true>),
        (0x801d_97ec, 12) => (0xd1c6_4fec_875e_163d, file::opened),
        (0x801d_9824, 4) => (0xd979_84ef_147c_b593, file::callback),
        (0x801d_9834, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801d_98c0, 10) => (0x959a_9c6c_3442_31e2, file::begin),
        (0x801d_98e8, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_98f8>),
        (0x801d_98f8, 3) => (0x9fd7_ce36_ff02_3fd0, file::close_mode::<1, true>),
        (0x801d_990c, 7) => (0x157e_6f87_8d6c_2522, file::close),
        (0x801d_992c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801d_9950, 3) => (0x6aa3_f3d5_2fa3_a532, safe::simple),
        (0x801d_9960, 5) => (0xb224_ab4a_7aba_e444, enter::<144, 0x802d_cd6c>),
        (0x801d_9974, 8) => (0xe460_6d4a_929e_533e, safe::begin),
        (0x801d_9994, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_99a4>),
        (0x801d_99a4, 2) => (0x1750_cf32_2434_d53b, test::<31, 0, true, 0x801d_99bc>),
        (0x801d_99ac, 2) => (0x8d53_05ce_921f_2a44, safe::size),
        (0x801d_99bc, 6) => (0x43ad_22bf_f173_b3c3, safe::path),
        (0x801d_99d4, 2) => (0xa089_7c86_0424_b965, test::<26, 0, false, 0x801d_99f4>),
        (0x801d_99dc, 2) => (0xd52c_bc1a_2466_1530, file::private::<28>),
        (0x801d_99e4, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_99f4>),
        (0x801d_99f4, 2) => (0x0ea9_2ba5_3e20_1c2d, safe::mode),
        (0x801d_99fc, 3) => (0x2c20_dc21_aae4_2a2a, safe::read_only),
        (0x801d_9a08, 2) => (0xe8c5_c2b6_5816_9125, safe::error),
        (0x801d_9a10, 5) => (0xc0fe_f1be_54a5_ff77, safe::opened),
        (0x801d_9a30, 4) => (0xbb83_74a8_93b0_5eea, safe::ready),
        (0x801d_9cf0, 2) => (0x6f20_140e_0cfa_dc50, leave::<144, 0x802d_cdb8>),
        (0x801d_9cf8, 4) => (0x8e3b_6648_dcce_02fa, finish::<144>),
        (0x801d_9d10, 2) => (0x4c56_47bb_18fb_325e, safe::simple_close),
        (0x801d_9d20, 26) => (0xa748_958a_c303_c107, safe::prepare_close),
        (0x801d_9d88, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_9d98>),
        (0x801d_9d98, 3) => (0x5930_4894_4fd6_debf, file::close_mode::<3, false>),
        (0x801d_9dac, 2) => (0xc69a_6371_8bde_5fdc, safe::simple_mode),
        (0x801d_9db4, 2) => (0x61f8_6e89_1894_74e9, test::<30, 0, false, 0x801d_9dc4>),
        (0x801d_9dc4, 3) => (0xbe46_d9de_d2e5_2b96, safe::access),
        (0x801d_9dd0, 2) => (0x4340_501a_7382_d3cd, safe::close),
        (0x801d_9dd8, 2) => (0xb0a3_50a9_23b2_9a76, result::<false, 0x801d_9e04>),
        (0x801d_9de0, 4) => (0x7d90_4b2f_8f29_57ec, safe::closed),
        (0x801d_9dfc, 3) => (0xc4d6_fa0b_8422_89e6, safe::finish_close),
        (0x801d_9ed8, 7) => (0x6ce6_5e59_e9db_58fe, pop::<96, 29>),
        (0x801d_9f00, 7) => (0x8b49_61da_42da_0457, file::completion::<false>),
        (0x801d_9f1c, 7) => (0xae6f_6588_7cea_1ced, file::closed),
        (0x801d_9f38, 4) => (0xd979_84ef_147c_b593, file::callback),
        (0x801d_9f48, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801d_a1f0, 5) => (0x29e2_990b_8745_0124, enter::<32, 0x802d_cd74>),
        (0x801d_a204, 6) => (0x12d2_44e5_890c_8b55, path::start),
        (0x801d_a21c, 4) => (0xfaaf_3299_a2ec_d7f0, path::head),
        (0x801d_a26c, 2) => (0x876f_a34c_ed8c_6aff, test::<0, 0, false, 0x801d_a294>),
        (0x801d_a274, 4) => (0xe127_a816_70a1_2e3b, path::copy),
        (0x801d_a284, 4) => (0x424f_60af_c1fc_cadf, path::terminate),
        (0x801d_a294, 4) => (0xcc11_5c63_3d7b_d74f, path::advance),
        (0x801d_a29c, 2) => (0xcf18_aa28_6e32_be70, path::length),
        (0x801d_a2a4, 2) => (0x1d67_1311_721f_c5cf, path::within),
        (0x801d_a2ac, 2) => (0x3692_4026_f276_fdff, leave::<32, 0x802d_cdc0>),
        (0x801d_a2b4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801d_a370, 11) => (0xee50_817f_4628_5152, path::convert),
        (0x801d_a39c, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801d_a3b4>),
        (0x801d_a3a4, 3) => (0xa540_d92f_47c9_5682, path::current),
        (0x801d_a3b4, 4) => (0x3e2e_5bc6_83af_5619, path::split),
        (0x801d_a3c4, 3) => (0xa5fe_e772_4762_e611, path::component::<0x5fec>),
        (0x801d_a3d0, 2) => (0xb0a3_20a9_23b2_48e6, result::<false, 0x801d_a3ec>),
        (0x801d_a3ec, 3) => (0x89bc_1e9d_d31b_efc5, path::component::<0x5fe8>),
        (0x801d_a3f8, 2) => (0xb0a3_5ca9_23b2_aeda, result::<false, 0x801d_a420>),
        (0x801d_a420, 3) => (0x3939_a4e4_8e70_d7ec, path::empty),
        (0x801d_a42c, 3) => (0x2b56_32a0_ec5e_e47e, path::root),
        (0x801d_a438, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x801d_a458>),
        (0x801d_a458, 5) => (0x7f1d_c3e0_18a6_9729, path::join),
        (0x801d_a470, 4) => (0x7c6f_5b74_3fe7_928a, path::recurse),
        (0x801d_a490, 7) => (0x4c36_077d_f617_9a64, pop::<544, 29>),
        (0x801d_a4b0, 7) => (0xca39_79c3_5e7d_a754, path::private),
        (0x801d_a4cc, 6) => (0x7808_5b0c_3c27_4d90, path::matches),
        (0x801d_a550, 5) => (0x9750_da69_70ef_e609, service::initialized),
        (0x801d_a570, 23) => (0xccb5_c4d7_950f_92e9, errors::begin),
        (0x801d_a5b8, 5) => (0x2d01_b3c9_57a9_e078, errors::pair),
        (0x801d_a5cc, 4) => (0x2b41_ded0_99da_20d6, errors::sign),
        (0x801d_a5dc, 2) => (0x44e2_3d28_2004_5cf4, errors::success),
        (0x801d_a5e4, 6) => (0x5599_1b46_9139_29c4, errors::lookup::<true>),
        (0x801d_a5f0, 3) => (0xff3c_492f_4c8b_7ea7, errors::lookup::<false>),
        (0x801d_a5fc, 2) => (0x1a63_15ed_6861_b572, test::<3, -114, true, 0x801d_a624>),
        (0x801d_a604, 2) => (0xdbb5_67c3_7501_2e80, test::<3, -116, true, 0x801d_a624>),
        (0x801d_a60c, 2) => (0x7dbb_4ba8_a79a_07cd, test::<3, -117, true, 0x801d_a624>),
        (0x801d_a614, 2) => (0x1d44_4ed7_d80b_e619, test::<3, -9, true, 0x801d_a624>),
        (0x801d_a61c, 2) => (0x1a15_f3a9_ec85_c281, test::<3, -12, false, 0x801d_a648>),
        (0x801d_a648, 2) => (0x5143_fa1c_0b74_0e32, errors::range),
        (0x801d_a650, 6) => (0xa20e_06e8_d5de_dc2b, errors::mapped),
        (0x801d_a668, 3) => (0xd23a_8abc_2403_ebb3, errors::advance),
        (0x801d_a6b8, 8) => (0x3b7d_5fc4_d674_9355, unwind::<29>),
        (0x801d_a6e0, 9) => (0x9cb9_5f2b_ad6e_c010, path::absolute),
        (0x801d_a704, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801d_a71c>),
        (0x801d_a71c, 3) => (0xcff0_e424_193f_5707, path::slash::<31>),
        (0x801d_a728, 2) => (0xb271_6591_9182_ed8d, path::rooted),
        (0x801d_a730, 3) => (0x1982_6524_86f4_8349, path::relative),
        (0x801d_a734, 2) => (0x609f_eb3f_c2f8_0bb2, test::<0, 0, true, 0x801d_a754>),
        (0x801d_a73c, 5) => (0xe781_6b92_9eef_3c9c, path::resolve),
        (0x801d_a754, 3) => (0x4714_2617_1059_667e, path::direct),
        (0x801d_a760, 2) => (0xc9f7_e30b_836d_1908, path::measure),
        (0x801d_a768, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_a790>),
        (0x801d_a770, 4) => (0xfd17_b32d_7ea6_e2af, path::trailing),
        (0x801d_a790, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801d_a860, 8) => (0xa449_7b49_1d8d_7cc9, service::begin),
        (0x801d_a880, 3) => (0xb309_61f3_3c31_50b8, service::status),
        (0x801d_a898, 2) => (0xe73c_f4f3_1e8f_30a9, test::<0, 2, false, 0x801d_a8ac>),
        (0x801d_a8a4, 2) => (0x0578_b472_71e8_1a21, service::ready),
        (0x801d_a8ac, 3) => (0x7e9d_e551_9098_61b1, service::set::<1>),
        (0x801d_a8bc, 3) => (0xf5bb_725a_0b00_eb6f, service::check::<0x801d_a95c>),
        (0x801d_a8cc, 3) => (0xf5bb_fa5a_0b01_d287, service::check::<0x801d_a8e4>),
        (0x801d_a8d8, 2) => (0x74aa_4206_0138_1dc1, service::title),
        (0x801d_a8e0, 3) => (0xe0e5_7fd3_ac33_7210, service::check::<0x801d_a904>),
        (0x801d_a8ec, 5) => (0xa663_4dc7_a5d4_f7dc, service::home),
        (0x801d_a900, 3) => (0xe0e5_87d3_ac33_7fa8, service::check::<0x801d_a91c>),
        (0x801d_a90c, 4) => (0xfc87_a9bb_b64e_0699, service::copy),
        (0x801d_a920, 2) => (0xf5dc_d27b_c6c0_0be0, test::<30, 0, true, 0x801d_a934>),
        (0x801d_a934, 2) => (0x9a6f_d42e_0067_52f2, service::register),
        (0x801d_a940, 3) => (0x4c4e_95e5_b6e9_2b54, service::set::<2>),
        (0x801d_a94c, 2) => (0x3a32_c284_135f_95f1, service::version),
        (0x801d_a954, 2) => (0x0577_e472_71e6_b8b1, service::ready),
        (0x801d_a974, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801d_ab50, 6) => (0x1b8c_4240_2021_a2b3, service::callback),
        (0x801d_ab68, 4) => (0xd979_84ef_147c_b593, file::callback),
        (0x801d_ab78, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801d_ab90, 5) => (0x309e_f8b7_3799_572a, enter::<112, 0x802d_cd74>),
        (0x801d_aba4, 6) => (0x53b4_fe5f_e5c9_cb7e, service::query),
        (0x801d_abbc, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_abcc>),
        (0x801d_abcc, 2) => (0x1dc7_4416_d89c_9828, test::<29, 0, true, 0x801d_acd8>),
        (0x801d_acd8, 19) => (0xfd2c_0d10_a18e_daee, service::buffer),
        (0x801d_ad24, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801d_ad3c>),
        (0x801d_ad3c, 3) => (0xf023_b5a0_dfdd_f5bb, path::slash::<27>),
        (0x801d_ad50, 3) => (0x1982_6524_86f4_8349, path::relative),
        (0x801d_ad5c, 5) => (0xf2ed_5562_3b89_ba30, service::resolve),
        (0x801d_adb4, 2) => (0x99fb_cb29_e19e_9fca, test::<31, 0, false, 0x801d_ae00>),
        (0x801d_adbc, 5) => (0x4655_9c67_e30e_54d2, service::private),
        (0x801d_add0, 2) => (0xb0a3_20a9_23b2_48e6, result::<false, 0x801d_adec>),
        (0x801d_adec, 3) => (0x7521_3229_17a9_bcca, service::allowed),
        (0x801d_ae00, 6) => (0xd433_bb42_8ef4_269e, service::directory),
        (0x801d_ae18, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_ae28>),
        (0x801d_ae20, 2) => (0x3edc_9d4c_5d2a_7fab, test::<3, -102, false, 0x801d_ae38>),
        (0x801d_ae38, 2) => (0x8608_e248_12ba_eff4, test::<3, -101, false, 0x801d_ae4c>),
        (0x801d_ae40, 5) => (0x5b85_6eb2_2254_77ee, service::file),
        (0x801d_ae54, 4) => (0xdf64_1b36_16ef_f4ba, finish::<112>),
        (0x801d_ae70, 6) => (0xc99c_03e5_458d_5607, service::get_type),
        (0x801d_ae90, 4) => (0x31d5_a877_030f_65cc, service::submit),
        (0x801d_aea4, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801d_9a48..=0x801d_9ce0 | 0x801d_9e0c..=0x801d_9ec4, _) => {
            return transaction::select(pc, words)
        }
        (
            0x801d_8e20..=0x801d_901c
            | 0x801d_a2d0..=0x801d_a350
            | 0x801d_aaf0..=0x801d_ab34
            | 0x801d_afa0..=0x801d_b05c,
            _,
        ) => return paths::select(pc, words),
        _ => return sync::select(pc, words),
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn test<const REG: usize, const VALUE: i32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, TARGET, 8)
}

fn zero_path(m: &mut Mem, start: u32) -> Option<()> {
    m.ram(start, 64)?;
    for offset in (0..64).step_by(4) {
        m.write_u32(start + offset, 0).unwrap();
    }
    Some(())
}

// The length and error routines align down from the incoming stack.
// The subtraction of the low bits from a negative constant sets CA.
fn aligned<const SIZE: u32, const MASK: u32, const FIRST: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<()> {
    let top = c.gpr[1];
    let size = SIZE + (top & MASK);
    let sp = top.wrapping_sub(size);
    m.ram(sp, size as usize + 8)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    for r in (FIRST..32).rev() {
        m.write_u32(top - 4 * (32 - r) as u32, c.gpr[r]).unwrap();
    }
    c.gpr[11] = size.wrapping_neg();
    c.gpr[12] = top;
    c.xer |= 1 << 29;
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    Some(())
}

fn unwind<const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = word(m, c.gpr[1])?;
    let lr = word(m, top.wrapping_add(4))?;
    let start = top.wrapping_sub(4 * (32 - FIRST) as u32);
    m.ram(start, 4 * (32 - FIRST))?;
    for r in (FIRST..32).rev() {
        c.gpr[r] = word(m, top.wrapping_sub(4 * (32 - r) as u32)).unwrap();
    }
    c.gpr[10] = top;
    c.gpr[0] = lr;
    c.gpr[1] = top;
    c.lr = lr;
    Some(lr & !3)
}
