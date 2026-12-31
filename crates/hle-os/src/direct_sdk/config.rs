//! E1 system configuration. Guest addresses remain values, and no borrowed
//! data or decoded record is kept across calls or interrupt transitions.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{compare, store, word, Cpu, Mem, Native};

mod find;
mod item;
mod parse;
mod reload;
mod settings;
#[cfg(test)]
mod tests;

const AREA: u32 = 0x8039_6140;
const BUFFER: u32 = 0x8039_62e0;
const CAPACITY: u32 = 0x4000;
const COUNT: u32 = 0x4c24;
const BIAS: u32 = 0x4c20;
const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const COPY: u32 = 0x8000_4364;
const FILL: u32 = 0x8000_46b4;
const UNPACK: u32 = 0x801d_c100;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_b840, 5) => (0xae3a_ff02_7fd5_00c5, reload::init),
        (0x801d_b854, 3) => (0x9582_4cb2_1036_5c0c, reload::initialized),
        (0x801d_b868, 4) => (0xa9e6_21fe_48cd_2ce1, reload::mark),
        (0x801d_b878, 2) => (0xbe85_9a50_f92f_46ef, reload::version),
        (0x801d_b880, 3) => (0xf41c_2433_c76e_12fb, reload::mount),
        (0x801d_b890, 2) => (0x9c43_2627_fe28_8967, reload::reset_flag),
        (0x801d_b8a0, 2) => (0xb0a3_58a9_23b2_a80e, result::<false, 0x801d_b8c4>),
        (0x801d_b8a8, 5) => (0x4ccf_d5a0_fa42_5ca3, reload::start),
        (0x801d_b8bc, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_b8cc>),
        (0x801d_b8cc, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801d_b8e0, 7) => (0x6af8_58d4_9ff9_4559, reload::status),
        (0x801d_b8fc, 3) => (0x43b4_f23b_75d2_96ae, reload::ready),
        (0x801d_b908, 3) => (0x6325_eed8_602e_562d, reload::busy),
        (0x801d_b914, 5) => (0x7261_8f66_b305_3884, reload::parse_file),
        (0x801d_b928, 2) => (0xb0a3_78a9_23b2_de6e, result::<false, 0x801d_b96c>),
        (0x801d_b934, 6) => (0x18cd_fbee_50ea_ecd3, reload::same_buffer),
        (0x801d_b958, 4) => (0x4eba_87c1_e784_8880, reload::clean),
        (0x801d_b9cc, 3) => (0x38ee_4408_ed8d_115d, reload::idle),
        (0x801d_b9dc, 8) => (0x00dd_ed31_9938_4a73, reload::return_status),
        (0x801d_ba00, 9) => (0x2513_9d00_b23f_a312, reload::request),
        (0x801d_ba2c, 27) => (0xb2ab_d957_2ff0_af40, reload::prepare),
        (0x801d_ba98, 4) => (0xfa0b_20d5_20f4_4d04, reload::signature::<false>),
        (0x801d_baa8, 4) => (0xb232_8772_cd12_1691, reload::signature::<true>),
        (0x801d_bab8, 16) => (0x2c82_900a_049d_d3be, reload::first_open),
        (0x801d_baf8, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801d_bb20, 7) => (0xa1b0_ec24_e341_b067, reload::opened),
        (0x801d_bb3c, 14) => (0x27ea_0b7a_c568_1779, reload::read),
        (0x801d_bb74, 2) => (0xd773_1cb6_4e47_1bbf, result::<true, 0x801d_bbdc>),
        (0x801d_bbdc, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801d_bbf0, 13) => (0xb869_ca70_f8a1_9d30, reload::received),
        (0x801d_bc24, 8) => (0x950d_a893_1206_fe26, reload::close),
        (0x801d_bc44, 2) => (0xd773_34b6_4e47_4487, result::<true, 0x801d_bcc4>),
        (0x801d_bcc4, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801d_bce0, 5) => (0x6ece_8af7_3d91_e255, reload::closed),
        (0x801d_bd5c, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801d_bd70, 17) => (0x40ab_d0f4_a6ae_adc5, reload::advance),
        (0x801d_bdb4, 9) => (0x453f_23f2_2244_f487, reload::next_open),
        (0x801d_bdd8, 2) => (0xad47_2aa9_20d7_8569, result::<false, 0x801d_bd9c>),
        (0x801d_bde4, 3) => (0x435b_ee04_b046_4ccd, reload::error),
        (0x801d_bdf0, 2) => (0x1b7f_c847_3539_d357, reload::complete),
        (0x801d_be40, 8) => (0xee7f_dac4_5251_7d78, reload::callback),
        (0x801d_be70, 9) => (0x75d7_21bf_03eb_7a7d, reload::publish),
        (0x801d_be74, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801d_beb0, 5) => (0x4120_511a_f44a_c25d, enter::<96, 0x802d_cd5c>),
        (0x801d_bec4, 7) => (0x7eb2_4f60_c732_f9d9, parse::bounds),
        (0x801d_bee0, 7) => (0x883a_0f38_6ec2_9e1b, parse::header),
        (0x801d_befc, 2) => (0xb0a6_e2a9_23b5_c863, result::<false, 0x801d_c0dc>),
        (0x801d_bf04, 4) => (0x4226_bb3b_da39_17ac, parse::footer),
        (0x801d_bf14, 2) => (0xb0a6_daa9_23b5_bacb, result::<false, 0x801d_c0dc>),
        (0x801d_bf1c, 2) => (0x87b7_ea9a_5266_9a0b, parse::capacity),
        (0x801d_bf4c, 3) => (0xc285_11bb_0776_eb63, parse::minimum),
        (0x801d_bf60, 6) => (0xbcad_46a2_a463_28ac, parse::count),
        (0x801d_bf78, 8) => (0x267b_b2da_70c6_5ed8, parse::table),
        (0x801d_bf98, 2) => (0xb697_84ce_73b0_1ade, parse::data_end),
        (0x801d_bfa0, 3) => (0xe578_3711_128c_b6f5, parse::index_end),
        (0x801d_bfac, 3) => (0xb23f_748f_32e5_c87e, parse::offset::<false>),
        (0x801d_bfb8, 3) => (0x265f_ef92_ebc0_cac5, parse::unpack),
        (0x801d_bfc4, 2) => (0xd76f_9eb6_4e44_0fce, result::<true, 0x801d_c0dc>),
        (0x801d_bfcc, 6) => (0xd524_1cb2_36e5_7895, parse::next::<true>),
        (0x801d_bfdc, 2) => (0x6cb1_65c3_d86c_8b5a, parse::more::<true>),
        (0x801d_bfe4, 2) => (0xb69a_f6ce_73b3_126b, parse::data_end),
        (0x801d_bfec, 4) => (0xc325_d519_78c0_1b2e, parse::offset::<true>),
        (0x801d_bffc, 4) => (0x362f_5848_388f_e08c, parse::room),
        (0x801d_c00c, 4) => (0x6aba_0b2c_f239_cc2f, parse::clear),
        (0x801d_c01c, 5) => (0x11e4_dc7b_f97f_984e, parse::directory),
        (0x801d_c030, 2) => (0x86e9_7f8e_7fcd_cd40, parse::strlen),
        (0x801d_c038, 4) => (0x6e8d_d88a_1676_0d4f, parse::scan),
        (0x801d_c048, 7) => (0x2576_923b_a19c_289f, parse::match_size),
        (0x801d_c064, 4) => (0x0b10_a953_15a4_3403, parse::match_name),
        (0x801d_c074, 2) => (0xb0a3_5ca9_23b2_aeda, result::<false, 0x801d_c09c>),
        (0x801d_c07c, 8) => (0x2587_98cc_aee3_2ebd, parse::install),
        (0x801d_c09c, 4) => (0x6fa9_e256_8f40_a777, parse::next::<false>),
        (0x801d_c0a4, 2) => (0x6cb1_4dc3_d86c_6292, parse::more::<false>),
        (0x801d_c0ac, 3) => (0x8d83_c7a5_b435_ce82, parse::key::<true>),
        (0x801d_c0b0, 2) => (0x94cf_e6e8_5556_ac00, parse::key::<false>),
        (0x801d_c0b8, 3) => (0x6dfb_acea_74cd_b145, parse::name),
        (0x801d_c0c4, 6) => (0x0cc0_2378_86b4_4d22, parse::commit),
        (0x801d_c0e0, 2) => (0x600b_3af1_618a_c60c, leave::<96, 0x802d_cda8>),
        (0x801d_c0e8, 4) => (0xddc8_ac2e_c01c_fbda, finish::<96>),
        (0x801d_c100, 11) => (0x2478_9aa2_a541_c463, item::init),
        (0x801d_c12c, 12) => (0x27ae_eb0c_1874_95a7, item::decode),
        (0x801d_c15c, 2) => (0x33af_6a48_38c6_ba68, item::kind::<224, 0x801d_c190>),
        (0x801d_c164, 2) => (0x22ba_8f67_dfd6_ad54, item::kind::<128, 0x801d_c19c>),
        (0x801d_c16c, 2) => (0xb897_28b7_89c4_5210, item::kind::<160, 0x801d_c1a8>),
        (0x801d_c174, 2) => (0xf457_c0f3_a6da_4f7c, item::kind::<192, 0x801d_c1b4>),
        (0x801d_c17c, 2) => (0x4661_7fb9_e724_57b8, item::kind::<64, 0x801d_c1c0>),
        (0x801d_c184, 2) => (0x0aa0_b77d_ca0e_08bc, item::kind::<32, 0x801d_c1e4>),
        (0x801d_c190, 3) => (0x193c_b332_f722_41ff, item::scalar::<1>),
        (0x801d_c1a8, 3) => (0x4a35_ba73_787a_9888, item::scalar::<4>),
        (0x801d_c1c0, 9) => (0x28e3_7fa7_82d7_37a4, item::array::<1>),
        (0x801d_c1e4, 12) => (0xc663_2cd5_1ffb_4c72, item::array::<2>),
        (0x801d_c20c, 2) => (0x45af_08c5_43f8_eec0, item::variable),
        (0x801d_c214, 2) => (0x4964_68b3_9528_7191, item::wide),
        (0x801d_c21c, 3) => (0x8320_fde5_7a37_d4cb, item::flag),
        (0x801d_c228, 5) => (0xcee9_0a72_2d07_6c5e, item::copy),
        (0x801d_c23c, 17) => (0x5147_e08a_f446_7282, item::done),
        (0x801d_c6a0, 5) => (0x05e1_0413_9a12_18dd, enter::<64, 0x802d_cd74>),
        (0x801d_c6b4, 5) => (0xa52f_e276_6bed_be06, find::array),
        (0x801d_c6c8, 4) => (0xe69c_cdad_a8f2_6d7e, find::destination),
        (0x801d_c6d8, 5) => (0xd5d6_0f28_d440_8264, find::limit::<true>),
        (0x801d_c6ec, 3) => (0x160a_8b3c_3a8c_995b, find::bias),
        (0x801d_c6f8, 6) => (0xde86_d4ed_916c_67f5, find::slot),
        (0x801d_c710, 4) => (0x407b_94f8_3a10_6a70, find::unpack),
        (0x801d_c728, 2) => (0xd772_e8b6_4e46_c363, result::<true, 0x801d_c75c>),
        (0x801d_c730, 3) => (0xf174_1256_b29c_c8ea, find::variable),
        (0x801d_c73c, 3) => (0x0c7a_8a72_cca8_d8a0, find::length),
        (0x801d_c748, 4) => (0x5fd9_c7c7_166a_8f06, find::copy::<true>),
        (0x801d_c758, 3) => (0x921d_c3c0_8557_0b61, find::success::<true>),
        (0x801d_c764, 3) => (0x8b55_b14e_77db_9733, find::restore),
        (0x801d_c770, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x801d_c8b0, 11) => (0x2421_3cb0_3aef_92f9, find::scalar),
        (0x801d_c8dc, 6) => (0x281b_3a8b_116b_c0f6, find::limit::<false>),
        (0x801d_c8f4, 3) => (0x160a_8b3c_3a8c_995b, find::bias),
        (0x801d_c900, 6) => (0xde86_d4ed_916c_67f5, find::slot),
        (0x801d_c918, 4) => (0x4081_70f8_3a14_98f2, find::unpack),
        (0x801d_c930, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_c958>),
        (0x801d_c938, 3) => (0x83b5_4b31_130f_272c, find::kind::<96>),
        (0x801d_c944, 4) => (0xaeaf_b046_ac91_2490, find::copy::<false>),
        (0x801d_c954, 3) => (0xd6ab_1cd2_885b_027b, find::success::<false>),
        (0x801d_c960, 9) => (0x2590_6909_3844_d48f, find::done),
        (0x801d_c990, 11) => (0x23f4_bcb0_3ac9_7e8e, find::scalar),
        (0x801d_c9bc, 6) => (0x281b_3a8b_116b_c0f6, find::limit::<false>),
        (0x801d_c9d4, 3) => (0x160a_8b3c_3a8c_995b, find::bias),
        (0x801d_c9e0, 6) => (0xde86_d4ed_916c_67f5, find::slot),
        (0x801d_c9f8, 4) => (0x407d_8cf8_3a10_dfaf, find::unpack),
        (0x801d_ca10, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_ca38>),
        (0x801d_ca18, 3) => (0x83b5_4b31_130f_272c, find::kind::<96>),
        (0x801d_ca24, 4) => (0xaea5_a046_ac88_b4db, find::copy::<false>),
        (0x801d_ca34, 3) => (0xd6c3_4cd2_886f_e5ec, find::success::<false>),
        (0x801d_ca40, 9) => (0x2590_6909_3844_d48f, find::done),
        (0x801d_ca70, 11) => (0x23f2_78b0_3ac8_882b, find::scalar),
        (0x801d_ca9c, 6) => (0x281b_3a8b_116b_c0f6, find::limit::<false>),
        (0x801d_cab4, 3) => (0x160a_8b3c_3a8c_995b, find::bias),
        (0x801d_cac0, 6) => (0xde86_d4ed_916c_67f5, find::slot),
        (0x801d_cad8, 4) => (0x407e_6cf8_3a12_5c4f, find::unpack),
        (0x801d_caf0, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_cb18>),
        (0x801d_caf8, 3) => (0xfde0_ef7e_325d_a56c, find::kind::<160>),
        (0x801d_cb04, 4) => (0xaea9_0446_ac8b_949e, find::copy::<false>),
        (0x801d_cb14, 3) => (0xd6bf_40d2_886b_e8b1, find::success::<false>),
        (0x801d_cb20, 9) => (0x2590_6909_3844_d48f, find::done),
        (0x801d_d1d0, 6) => (0xde8b_4775_dd14_ea89, settings::request::<1>),
        (0x801d_d1e8, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d1fc>),
        (0x801d_d1fc, 3) => (0x051f_70cf_5b40_6c86, settings::check::<1>),
        (0x801d_d210, 5) => (0xc96f_1fbf_ba54_4d31, settings::value::<false>),
        (0x801d_d230, 6) => (0xe599_d7b6_67c8_a3f0, settings::request::<5>),
        (0x801d_d248, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d25c>),
        (0x801d_d25c, 4) => (0x1cf2_73ec_9e3f_ef2e, settings::lower),
        (0x801d_d278, 2) => (0x7f24_976c_9984_eb52, settings::upper),
        (0x801d_d288, 7) => (0xf6bd_c70e_448f_12a3, settings::offset),
        (0x801d_d2b0, 6) => (0x3b9c_e3bf_158f_d507, settings::request::<6>),
        (0x801d_d2c8, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d2dc>),
        (0x801d_d2dc, 3) => (0x051f_70cf_5b40_6c86, settings::check::<1>),
        (0x801d_d2f0, 5) => (0xc96f_1fbf_ba54_4d31, settings::value::<false>),
        (0x801d_d320, 6) => (0xdf1a_eaf6_f38b_52dc, settings::request::<11>),
        (0x801d_d338, 2) => (0xb0a3_50a9_23b2_9a76, result::<false, 0x801d_d364>),
        (0x801d_d364, 3) => (0xf094_d52b_8d39_9b5e, settings::check::<9>),
        (0x801d_d378, 5) => (0xc96f_1fbf_ba54_4d31, settings::value::<false>),
        (0x801d_d390, 6) => (0x2c7a_2b55_f671_6faf, settings::request::<14>),
        (0x801d_d3a8, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d3bc>),
        (0x801d_d3bc, 3) => (0x051f_70cf_5b40_6c86, settings::check::<1>),
        (0x801d_d3d0, 5) => (0xc96f_1fbf_ba54_4d31, settings::value::<false>),
        (0x801d_d3f0, 6) => (0x746b_b3f8_9a63_6b6d, settings::request::<15>),
        (0x801d_d408, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d41c>),
        (0x801d_d41c, 3) => (0x051f_70cf_5b40_6c86, settings::check::<1>),
        (0x801d_d428, 7) => (0x2cfc_96ac_6b4c_b1b2, settings::value::<true>),
        (0x801d_d450, 6) => (0x2a4d_d9b1_68c4_d5bf, settings::request::<17>),
        (0x801d_d468, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d47c>),
        (0x801d_d47c, 3) => (0xcf92_f428_31c2_f7c3, settings::check::<2>),
        (0x801d_d490, 5) => (0xc96f_1fbf_ba54_4d31, settings::value::<false>),
        (0x801d_d4b0, 6) => (0x4a2e_493b_b6e4_3929, settings::request::<0>),
        (0x801d_d4c8, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d4dc>),
        (0x801d_d4dc, 5) => (0xb8aa_3c91_6ffb_6669, settings::word_result),
        (0x801d_d4f0, 3) => (0x8837_8a70_9444_3dfd, settings::devices::<28, 0x461>),
        (0x801d_d510, 3) => (0x30a9_9ad7_02fe_c2e0, settings::devices::<29, 0x205>),
        (0x801d_d530, 6) => (0xa4bf_df66_b405_88bf, settings::request::<30>),
        (0x801d_d548, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d55c>),
        (0x801d_d55c, 3) => (0xa55c_3c61_1b9b_8e2d, settings::minimum),
        (0x801d_d574, 2) => (0xe096_e471_9a96_770d, settings::maximum),
        (0x801d_d584, 5) => (0xb8aa_3c91_6ffb_6669, settings::word_result),
        (0x801d_d5a0, 6) => (0xbd23_00ec_30b5_431e, settings::request::<32>),
        (0x801d_d5b8, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d5cc>),
        (0x801d_d5cc, 3) => (0x051f_70cf_5b40_6c86, settings::check::<1>),
        (0x801d_d5e0, 5) => (0xc96f_1fbf_ba54_4d31, settings::value::<false>),
        (0x801d_d610, 6) => (0x0fc1_1831_b7a5_cc25, settings::request::<33>),
        (0x801d_d628, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d63c>),
        (0x801d_d63c, 3) => (0x051f_70cf_5b40_6c86, settings::check::<1>),
        (0x801d_d648, 7) => (0x2cfc_96ac_6b4c_b1b2, settings::value::<true>),
        (0x801d_d670, 6) => (0xecac_2458_dc9a_6027, settings::request::<31>),
        (0x801d_d688, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801d_d69c>),
        (0x801d_d69c, 3) => (0xf451_8343_c351_7614, settings::check::<127>),
        (0x801d_d6b0, 5) => (0xc96f_1fbf_ba54_4d31, settings::value::<false>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn byte(m: &Mem, addr: u32) -> Option<u32> {
    Some(m.ram(addr, 1)?[0].into())
}

fn put(m: &mut Mem, addr: u32, value: u32) -> Option<()> {
    m.ram(addr, 1)?;
    m.write_u8(addr, value as u8).ok()
}

fn branch(
    c: &mut Cpu,
    order: std::cmp::Ordering,
    taken: bool,
    target: u32,
    next: u32,
) -> Option<u32> {
    compare(c, order);
    Some(if taken { target } else { c.pc + next })
}

fn result<const ZERO: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}

// In-line save sequences have no external register helper call.
fn push<const SIZE: u32, const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<()> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(SIZE);
    m.ram(sp, SIZE as usize + 8)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    for r in (FIRST..32).rev() {
        m.write_u32(top - (32 - r) as u32 * 4, c.gpr[r]).unwrap();
    }
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    Some(())
}

fn pop<const SIZE: u32, const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp, SIZE as usize + 8)?;
    let top = sp + SIZE;
    for r in (FIRST..32).rev() {
        c.gpr[r] = word(m, top - (32 - r) as u32 * 4).unwrap();
    }
    finish::<SIZE>(c, m)
}
