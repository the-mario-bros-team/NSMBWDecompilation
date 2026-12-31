//! Checked E1 video retrace, timing, initialization and display configuration.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

mod burst;
mod configure;
#[cfg(test)]
mod display_tests;
mod flush;
mod frame;
mod horizontal;
mod init;
mod mode;
mod polling;
mod retrace;
#[cfg(test)]
mod tests;
mod timing;
mod upload;
mod vertical;
mod window;

const DEVICE: u32 = 0xcc00_0000;
const VI: u32 = DEVICE + 0x2000;
const SCAN: u32 = 0x8038_f9f0;
const VALUES: u32 = SCAN + 0x78;
const DISPLAY: u32 = SCAN + 0xf0;
const BOOT: u32 = 0x8000_00cc;
const COUNT: u32 = 0x4e14;
const CALLBACK: u32 = 0x4e40;
const QUEUE: u32 = 0x4e38;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801b_bbd0, 5) => (0x3a5e_62e7_b8e7_2516, enter::<752, 0x802d_cd70>),
        (0x801b_bbe4, 8) => (0x2bfa_4034_0d6c_3001, retrace::begin),
        (0x801b_bc04, 7) => (0x8483_e8c4_b7c8_a41d, retrace::sample::<1, true>),
        (0x801b_bc10, 4) => (0x6f73_1c34_9cfc_27b9, retrace::sample::<1, false>),
        (0x801b_bc20, 7) => (0xbc8b_5050_d96c_cabb, retrace::sample::<2, true>),
        (0x801b_bc2c, 4) => (0x86b2_5188_1423_4565, retrace::sample::<2, false>),
        (0x801b_bc48, 4) => (0x467f_079c_ec1f_a571, retrace::sample::<3, false>),
        (0x801b_bc64, 4) => (0x8111_6e5e_eaf4_f078, retrace::position),
        (0x801b_bc74, 2) => (0x3336_298c_34b4_f7ae, retrace::field),
        (0x801b_bcf8, 5) => (0x33cc_d732_4436_2f22, retrace::tick),
        (0x801b_bd0c, 2) => (0xf8b4_1abc_4a98_8c7f, retrace::context::<0x801a_cd40>),
        (0x801b_bd14, 3) => (0x0814_491a_e483_9949, retrace::callback),
        (0x801b_bd20, 3) => (0x33c1_7d61_a626_940d, retrace::invoke),
        (0x801b_bd2c, 3) => (
            0x3c12_c20d_440f_ef2c,
            status::<0x4eb8, 0, true, 0x801b_bd8c>,
        ),
        (0x801b_bd8c, 3) => (
            0x382e_e287_b346_9ac1,
            status::<0x4e18, 0, true, 0x801b_bec8>,
        ),
        (0x801b_bd98, 3) => (0x3df9_a724_c07a_98ca, retrace::change),
        (0x801b_be00, 4) => (0x44d5_7b64_e110_027e, upload::begin),
        (0x801b_be10, 6) => (0x0932_ae6f_cf88_d68d, upload::index),
        (0x801b_be2c, 10) => (0x1e2a_329e_f3fc_628d, upload::submit::<true>),
        (0x801b_be34, 8) => (0xb569_f886_174b_6df5, upload::submit::<false>),
        (0x801b_be54, 12) => (0x9c0e_0f04_cbc0_d81a, upload::pending::<true>),
        (0x801b_be74, 4) => (0xc62c_5441_94cd_13b0, upload::pending::<false>),
        (0x801b_be84, 11) => (0x8ff3_adc9_e4a6_438e, upload::commit),
        (0x801b_beb4, 2) => (0x74c4_162e_2020_5668, signed::<6, 0, true, 0x801b_bec8>),
        (0x801b_bebc, 3) => (0xb63f_974e_59b2_1c7c, upload::complete),
        (0x801b_becc, 4) => (0x470a_45d8_cdec_4e07, mode::cable),
        (0x801b_bedc, 4) => (0xd1fe_89be_c73c_5c8d, mode::changed),
        (0x801b_beec, 2) => (0x2377_2e6e_f72c_b90d, mode::select),
        (0x801b_bef4, 2) => (0xff61_a72e_692b_a12c, mode::publish),
        (0x801b_befc, 3) => (0xdc70_c2bb_f369_9e6e, mode::format::<0x801b_bf34>),
        (0x801b_bf08, 6) => (0x5978_215b_7443_0b8e, jump::<5, 0x8034_0350>),
        (0x801b_bf20, 2) => (0x7b34_e252_92ec_8e86, mode::standard::<29, 0x801b_bf34>),
        (0x801b_bf38, 3) => (0x72a8_3328_68b2_3614, mode::cached),
        (0x801b_bf44, 2) => (0x3d94_f53f_6415_06b7, mode::is::<29, 5, 0x801b_bf58>),
        (0x801b_bf58, 2) => (0x05c2_d772_7226_8e14, mode::filter),
        (0x801b_bf60, 2) => (0x0d83_a46a_53f9_816b, mode::is::<29, 1, 0x801b_bfb4>),
        (0x801b_bfb4, 3) => (
            0xf0d4_2602_6f60_cff3,
            status::<0x4e28, 1, true, 0x801b_bfcc>,
        ),
        (0x801b_bfc0, 2) => (0xce17_44ef_9cb7_fba4, signed::<0, 2, true, 0x801b_bfdc>),
        (0x801b_bfec, 12) => (0x1c97_cbd1_4e01_131a, mode::timers::<true>),
        (0x801b_c00c, 4) => (0x549e_172b_4575_36ee, mode::timers::<false>),
        (0x801b_c01c, 2) => (0x8a38_edd7_58ba_30fd, mode::start),
        (0x801b_c024, 6) => (0x74b8_ee67_8d1a_2286, mode::highest),
        (0x801b_c040, 2) => (0xbcc9_e101_5cad_d350, signed::<26, 4, true, 0x801b_c0a4>),
        (0x801b_c04c, 2) => (0xc367_f6d7_908d_1fba, signed::<26, 2, true, 0x801b_c09c>),
        (0x801b_c0d0, 6) => (0x51e4_86e8_6011_86ce, mode::pending::<true>),
        (0x801b_c0dc, 3) => (0xdbf2_2c6e_4fa5_f056, mode::pending::<false>),
        (0x801b_c0e8, 5) => (0x34e3_f62d_85c1_0ab6, mode::post),
        (0x801b_c0f0, 3) => (
            0xb6e8_7f84_d020_4c64,
            status::<0x4e44, 0, true, 0x801b_c114>,
        ),
        (0x801b_c114, 2) => (0x85fb_7e2e_6dd5_5cf2, retrace::wake),
        (0x801b_c11c, 2) => (0xf85c_4ebc_4a4e_6f05, retrace::context::<0x801a_cf80>),
        (0x801b_c124, 2) => (0x5046_66dd_5df0_3f2d, retrace::restore),
        (0x801b_c12c, 3) => (
            0xaf2f_5501_6bd2_8882,
            status::<0x4eb4, 1, false, 0x801b_c15c>,
        ),
        (0x801b_c138, 4) => (0xf99a_30a7_9960_23b0, polling::query),
        (0x801b_c148, 2) => (0x6977_27ad_6e22_59c1, signed::<3, 1, false, 0x801b_c15c>),
        (0x801b_c150, 9) => (0x4bae_b040_5b43_11f9, polling::start::<true>),
        (0x801b_c15c, 6) => (0x76c4_7c87_03df_c7fd, polling::start::<false>),
        (0x801b_c168, 3) => (0x67f4_fa0e_dee1_eebe, polling::test),
        (0x801b_c174, 3) => (0xe1fd_d7ec_cdc9_5056, polling::reset),
        (0x801b_c180, 2) => (0xc66e_0351_cb6d_fc49, polling::next),
        (0x801b_c188, 3) => (
            0x1060_8293_c9cb_5bb8,
            status::<0x4e2c, 0, true, 0x801b_c200>,
        ),
        (0x801b_c194, 3) => (
            0x2002_3b35_fdc7_0050,
            status::<0x4e30, 0, true, 0x801b_c200>,
        ),
        (0x801b_c1a0, 3) => (0x5c5b_985a_951f_57f5, polling::ready),
        (0x801b_c1ac, 3) => (
            0x1f25_9056_22ae_0166,
            status::<0x4e20, 1, false, 0x801b_c1d4>,
        ),
        (0x801b_c1d4, 3) => (
            0x71f8_3dcd_ac34_5ebe,
            status::<0x4e24, 1, false, 0x801b_c240>,
        ),
        (0x801b_c200, 4) => (0x2f3b_504f_5876_7fe5, polling::below::<false, 0x801b_c218>),
        (0x801b_c218, 4) => (0x8d71_c883_b17a_8b25, polling::below::<true, 0x801b_c22c>),
        (0x801b_c22c, 9) => (0x697f_419e_eb6c_79e0, polling::cached::<true, false>),
        (0x801b_c240, 4) => (0x12de_9da2_decd_a8e0, polling::cached::<false, false>),
        (0x801b_c250, 3) => (
            0xd7f9_8b5a_6d1d_fddd,
            status::<0x4e20, 0, false, 0x801b_c274>,
        ),
        (0x801b_c25c, 4) => (0x2f3b_504f_5876_7fe5, polling::below::<false, 0x801b_c274>),
        (0x801b_c274, 8) => (0x7d52_a653_47a7_15c8, polling::expired::<true, false>),
        (0x801b_c284, 4) => (0xa093_aa47_0c10_dbda, polling::expired::<false, false>),
        (0x801b_c29c, 3) => (
            0x3819_8c17_f768_e864,
            status::<0x4e60, 0, true, 0x801b_c2cc>,
        ),
        (0x801b_c2cc, 3) => (
            0x8aec_018f_80ee_e694,
            status::<0x4e64, 0, true, 0x801b_c300>,
        ),
        (0x801b_c300, 4) => (0x596d_f2ae_0f25_425c, polling::cached::<false, true>),
        (0x801b_c310, 3) => (
            0x7bfc_f123_4461_b945,
            status::<0x4e24, 0, false, 0x801b_c330>,
        ),
        (0x801b_c31c, 4) => (0x8d71_c883_b17a_8b25, polling::below::<true, 0x801b_c330>),
        (0x801b_c330, 6) => (0x852a_5d8c_9c88_28f0, polling::expired::<true, true>),
        (0x801b_c338, 4) => (0xa845_0680_4d13_6286, polling::expired::<false, true>),
        (0x801b_c358, 22) => (0x6d80_8551_09a2_5dfb, polling::commit),
        (0x801b_c3b0, 3) => (
            0x26fd_9587_6e9c_2fc1,
            status::<0x4e9c, 0, false, 0x801b_c3c4>,
        ),
        (0x801b_c3bc, 4) => (0xf1dd_1f36_569a_2c65, polling::restore),
        (0x801b_c3cc, 4) => (0x5eb8_d551_cb05_0e26, finish::<752>),
        (0x801b_c3e0, 8) => (0xfe55_460d_ea20_efd6, retrace::save),
        (0x801b_c400, 2) => (0x6569_b756_6fe3_9dac, retrace::swap),
        (0x801b_c408, 7) => (0x9ecc_a547_0f01_542b, retrace::previous),
        (0x801b_c480, 2) => (0xe236_4eb4_b4c2_2205, timing::range),
        (0x801b_c488, 6) => (0xd668_24b7_18b1_d54a, jump::<3, 0x8034_0374>),
        (0x801b_c4a0, 3) => (0xd3e8_5c5b_2f97_3532, timing::record),
        (0x801b_c5a0, 10) => (0x20e1_b9c2_0d94_ef7a, timing::begin),
        (0x801b_c5c8, 6) => (0x2c7c_f1b7_1e86_d4ee, timing::reset),
        (0x801b_c5e0, 6) => (0x6c96_9ed1_edeb_7c78, timing::settle::<true>),
        (0x801b_c5ec, 3) => (0xf2b6_cdb8_6fe2_e82b, timing::settle::<false>),
        (0x801b_c5f8, 20) => (0xca4b_446a_a099_ee97, timing::horizontal),
        (0x801b_c648, 32) => (0x74a0_15d3_7064_0c5f, timing::vertical),
        (0x801b_c6c8, 32) => (0xc997_78f4_acee_f22b, timing::blanking),
        (0x801b_c748, 5) => (0x1859_0568_251b_3cd9, timing::interrupt),
        (0x801b_c75c, 7) => (0xb9d0_cf62_d315_3905, timing::control),
        (0x801b_c788, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801b_c7a0, 5) => (0xcee4_c106_e696_70c8, enter::<48, 0x802d_cd68>),
        (0x801b_c7b4, 3) => (
            0x6132_0e2f_6b70_8168,
            status::<0x4ec0, 0, false, 0x801b_ccd0>,
        ),
        (0x801b_c7c0, 2) => (0x7218_a328_04a1_b763, init::register),
        (0x801b_c7c8, 6) => (0xfdbe_0f9d_2331_e48b, init::enabled),
        (0x801b_c7e0, 2) => (0xe8a4_2c76_66f6_2479, init::setup),
        (0x801b_c7e8, 32) => (0xdd32_b2b1_d5ba_48e5, init::coefficients),
        (0x801b_c868, 32) => (0xef31_8923_8172_3ce2, init::middle),
        (0x801b_c8e8, 22) => (0xa4ce_400d_1a4a_e08a, init::last),
        (0x801b_c940, 7) => (0x0daa_16d0_f7e2_6760, init::offsets),
        (0x801b_c95c, 4) => (0xcb58_5875_03d6_f87f, init::clock),
        (0x801b_c974, 6) => (0x9874_f007_5c75_7495, init::field),
        (0x801b_c98c, 7) => (0x3abf_a1f8_2033_8070, init::display),
        (0x801b_c9a8, 2) => (0x2547_0bc4_0a7e_b9f8, mode::is::<24, 1, 0x801b_c9c8>),
        (0x801b_c9c8, 12) => (0xd9ad_2c39_f230_7d57, init::lookup),
        (0x801b_c9f8, 26) => (0x6485_f0b0_5549_ea64, window::begin),
        (0x801b_ca64, 17) => (0x041e_af66_87ef_a4d2, window::origin),
        (0x801b_caac, 32) => (0x9591_c31d_aed5_f0cd, window::clamp),
        (0x801b_cb2c, 32) => (0xf1e1_91be_774b_3da7, window::dimensions),
        (0x801b_cbac, 6) => (0x58b9_446f_aed0_e69a, window::queue),
        (0x801b_cbc4, 13) => (0xea82_935a_e44f_7ad2, init::install),
        (0x801b_cbf8, 2) => (0xe7b5_e9b9_f517_5e5d, init::unmask),
        (0x801b_cc00, 3) => (0x1eab_52b5_9064_94a4, init::shutdown),
        (0x801b_cc10, 3) => (0xdc70_c2bb_f369_9e6e, mode::format::<0x801b_cc48>),
        (0x801b_cc1c, 6) => (0x1cb2_1aba_908e_f079, jump::<5, 0x8034_0400>),
        (0x801b_cc34, 2) => (0x282e_4f71_b288_a166, mode::standard::<28, 0x801b_cc48>),
        (0x801b_cc4c, 2) => (0x0d53_4dc5_de0e_01d0, mode::is::<28, 1, 0x801b_cc70>),
        (0x801b_cc70, 16) => (0x697e_50df_4a08_9cbe, init::timers),
        (0x801b_ccb0, 2) => (0x1fb6_2102_a378_94d8, init::check),
        (0x801b_ccb8, 6) => (0x5043_a4aa_ecd1_164f, init::start),
        (0x801b_ccd0, 2) => (0x8fd8_97aa_df7d_2342, leave::<48, 0x802d_cdb4>),
        (0x801b_ccd8, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801b_ccf0, 6) => (0x465d_d5e4_9cfe_d86b, frame::mask::<16, 30, false>),
        (0x801b_cd08, 4) => (0xaa69_a08b_9ab4_5fc2, frame::wait),
        (0x801b_cd18, 3) => (0x0c36_8540_8ce5_1459, frame::changed),
        (0x801b_cd24, 2) => (0x68b7_013d_685c_f45d, frame::restore::<31>),
        (0x801b_cd2c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801b_cd50, 16) => (0xa0c1_5fbf_ca70_58a1, frame::base),
        (0x801b_cd94, 8) => (0x8abf_d5d5_d1e3_a618, frame::second),
        (0x801b_cdc0, 9) => (0x2b76_170c_e022_0343, frame::physical),
        (0x801b_ce64, 4) => (0xe067_2c9a_a9b3_3271, frame::wide),
        (0x801b_cea0, 3) => (0x5db9_8b1e_87c1_2082, frame::enable),
        (0x801b_ceac, 32) => (0x178f_2a37_e5c6_396a, frame::upper),
        (0x801b_cf2c, 18) => (0xbc7e_932b_2e9e_6f57, frame::lower),
        (0x801b_cfec, 3) => (0x92db_4b04_fa6f_e47c, frame::finish),
        (0x801b_d000, 23) => (0xd120_b41c_cbcf_69f5, horizontal::width),
        (0x801b_d06c, 29) => (0xc923_2446_eded_d3d3, horizontal::blank),
        (0x801b_d0e0, 10) => (0x2440_2dcf_2cab_8cca, vertical::begin),
        (0x801b_d114, 7) => (0x649d_6154_0848_d509, vertical::parity),
        (0x801b_d130, 14) => (0xbed0_9001_5a25_b44f, vertical::lines),
        (0x801b_d19c, 4) => (0x1d67_ec7b_6e23_fbbc, vertical::height),
        (0x801b_d1ac, 32) => (0x4e16_71fe_e9a9_68dc, vertical::black),
        (0x801b_d1d8, 32) => (0x573b_cbe9_56f8_6eb8, vertical::visible),
        (0x801b_d22c, 18) => (0x24e9_da41_3e83_99d3, vertical::end::<true>),
        (0x801b_d258, 7) => (0xe009_ac48_abc1_8514, vertical::end::<false>),
        (0x801b_d280, 5) => (0xc513_c806_e0b3_89f2, enter::<48, 0x802d_cd74>),
        (0x801b_d294, 4) => (0x4fa2_f616_82f6_b4a6, configure::begin),
        (0x801b_d2a4, 8) => (0xdeb7_3945_8bd0_860d, configure::field),
        (0x801b_d2d0, 6) => (0x5607_8fd4_d12d_6231, configure::format),
        (0x801b_d350, 2) => (
            0xf583_dfa1_bc49_9114,
            configure::equal::<27, 1, 0x801b_d370>,
        ),
        (0x801b_d358, 2) => (
            0x1bf7_1ec7_c42e_a278,
            configure::equal::<27, 5, 0x801b_d370>,
        ),
        (0x801b_d360, 2) => (
            0xcff3_d9ce_47e3_a4a9,
            configure::equal::<28, 1, 0x801b_d390>,
        ),
        (0x801b_d368, 2) => (
            0x0559_324d_2242_b425,
            configure::equal::<28, 5, 0x801b_d390>,
        ),
        (0x801b_d370, 2) => (
            0xf583_cfa1_bc49_75e4,
            configure::equal::<27, 1, 0x801b_d380>,
        ),
        (0x801b_d378, 2) => (0xde97_fad0_2e04_cd41, mode::is::<27, 5, 0x801b_d3ac>),
        (0x801b_d3ac, 2) => (0x49f8_cdc0_80e4_c1be, signed::<28, 0, true, 0x801b_d3bc>),
        (0x801b_d3bc, 4) => (0x8d31_a468_6108_fd07, configure::boot),
        (0x801b_d3d8, 7) => (0xe9d0_747b_c858_36ee, configure::left),
        (0x801b_d400, 20) => (0x17ae_3ec2_d973_a73b, configure::record),
        (0x801b_d454, 2) => (0x813d_38e3_d186_c145, mode::is::<9, 3, 0x801b_d460>),
        (0x801b_d460, 2) => (0xb0a3_30a9_23b2_6416, signed::<3, 0, false, 0x801b_d46c>),
        (0x801b_d46c, 12) => (0x2719_8fbe_4caf_3339, configure::timing),
        (0x801b_d49c, 11) => (0x78b6_8dfe_719a_aca7, configure::offset),
        (0x801b_d4cc, 17) => (0xff9c_908d_b4e9_944a, configure::origin),
        (0x801b_d510, 32) => (0x42a3_5ea3_2a7c_9488, configure::trim),
        (0x801b_d590, 17) => (0xeb4f_d1aa_8989_a565, configure::finish),
        (0x801b_d5d4, 2) => (0xe077_55eb_67c6_4002, configure::width),
        (0x801b_d5e0, 26) => (0xab0d_3394_58c3_24b5, horizontal::irq),
        (0x801b_d670, 14) => (0x218f_18ee_ae89_5851, horizontal::mode),
        (0x801b_d6b0, 20) => (0x1feb_2d23_6eb4_38ec, horizontal::clock),
        (0x801b_d704, 3) => (0xcd3d_834d_ccc2_c94b, horizontal::compare),
        (0x801b_d710, 20) => (0xc768_bba8_c167_ea34, horizontal::scale),
        (0x801b_d784, 5) => (0xf1e4_0fcf_72ea_ab9c, horizontal::update),
        (0x801b_d798, 32) => (0x70cf_063c_d0f8_7aab, burst::first),
        (0x801b_d818, 20) => (0x0424_a741_adb5_c970, burst::second),
        (0x801b_d870, 29) => (0xda9a_6ba8_b4ac_20af, burst::stride),
        (0x801b_d8f8, 13) => (0x2267_db69_292a_b160, vertical::configure),
        (0x801b_d92c, 2) => (0x7b3f_9142_75d0_5871, frame::restore::<29>),
        (0x801b_d934, 2) => (0x7451_18aa_cf74_cd0b, leave::<48, 0x802d_cdc0>),
        (0x801b_d93c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801b_dcb0, 5) => (0x2eff_f20b_8928_cdcc, enter::<32, 0x802d_cd74>),
        (0x801b_dcc4, 3) => (0xb82c_650e_b7fe_ed83, flush::begin),
        (0x801b_dcd0, 19) => (0x8a82_57ba_66ac_65e6, flush::merge),
        (0x801b_dd1c, 6) => (0x3e54_80eb_c9de_d0ac, flush::index),
        (0x801b_dd38, 9) => (0x26ff_b7e5_62e0_bc74, flush::submit::<true>),
        (0x801b_dd40, 7) => (0x336b_cc38_b1e5_61fc, flush::submit::<false>),
        (0x801b_dd5c, 12) => (0x62aa_263a_4682_112e, flush::pending::<true>),
        (0x801b_dd7c, 4) => (0x39ad_bf8b_b3e8_f67c, flush::pending::<false>),
        (0x801b_dd8c, 8) => (0x0031_1130_606f_7b53, flush::complete),
        (0x801b_ddac, 2) => (0x2e0e_2726_edae_c217, leave::<32, 0x802d_cdc0>),
        (0x801b_ddb4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801b_ddd0, 7) => (0x9522_1b2d_56ec_1fb9, frame::mask::<16, 30, true>),
        (0x801b_ddec, 12) => (0x1137_55cc_24f1_c974, frame::publish),
        (0x801b_de1c, 2) => (0x68f7_f93d_6894_7dba, frame::restore::<31>),
        (0x801b_de24, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801b_de50, 7) => (0x5e0d_561f_8ea3_227c, frame::mask::<32, 30, true>),
        (0x801b_de6c, 15) => (0x821d_ad37_3143_d4d0, vertical::set_black),
        (0x801b_dea8, 2) => (0x68f4_413d_6891_0f3b, frame::restore::<31>),
        (0x801b_deb0, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801b_ded0, 2) => (0xb08c_3d37_88de_c1f5, frame::count),
        (0x801b_e010, 5) => (0x9bbf_ed02_7509_0eca, frame::mask::<16, 31, false>),
        (0x801b_e024, 3) => (0x948d_5f60_d02d_d39b, frame::format),
        (0x801b_e030, 6) => (0x0d5c_5fc4_6b40_9c33, jump::<31, 0x8034_0578>),
        (0x801b_e048, 2) => (0x2940_1393_0319_b80e, mode::standard::<31, 0x801b_e054>),
        (0x801b_e058, 6) => (0xf5bc_5a1d_146c_bc8b, frame::result::<false>),
        (0x801b_e070, 5) => (0x9bbc_e902_7506_d227, frame::mask::<16, 31, false>),
        (0x801b_e084, 4) => (0x0dce_f553_0e21_fb1a, frame::status),
        (0x801b_e094, 6) => (0xc847_3d4f_29e2_6221, frame::result::<true>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn sda(c: &Cpu, off: u32) -> u32 {
    c.gpr[13].wrapping_sub(off)
}
fn get(c: &Cpu, m: &Mem, off: u32) -> Option<u32> {
    word(m, sda(c, off))
}
fn check_words(c: &Cpu, m: &Mem, offsets: &[u32]) -> Option<()> {
    for &off in offsets {
        m.ram(sda(c, off), 4)?;
    }
    Some(())
}
fn write(c: &Cpu, m: &mut Mem, off: u32, value: u32) {
    m.write_u32(sda(c, off), value).unwrap();
}
fn carry(c: &mut Cpu, set: bool) {
    c.xer = (c.xer & !XER_CA) | if set { XER_CA } else { 0 };
}

// Only the known VI bank can perform device accesses. Test and redirected
// buffers must resolve to RAM before the first observable operation.
struct Registers(u32);
impl Registers {
    fn checked(m: &Mem, base: u32, first: u32, last: u32) -> Option<Self> {
        let addr = base.wrapping_add(0x2000);
        if addr != VI {
            m.ram(addr.wrapping_add(first), (last - first + 2) as usize)?;
        }
        Some(Self(addr))
    }
    fn read(&self, m: &mut Mem, off: u32) -> u32 {
        m.read_u16(self.0.wrapping_add(off)).unwrap().into()
    }
    fn write(&self, m: &mut Mem, off: u32, value: u32) {
        m.write_u16(self.0.wrapping_add(off), value as u16).unwrap();
    }
}
fn signed<const R: usize, const VALUE: i32, const EQ: bool, const DEST: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, DEST, 8)
}
fn status<const OFF: u32, const VALUE: i32, const EQ: bool, const DEST: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = get(c, m, OFF)? as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, DEST, 12)
}
fn jump<const R: usize, const TABLE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[R] << 2;
    let target = word(m, TABLE.wrapping_add(off))?;
    c.gpr[0] = off;
    c.gpr[4] = target;
    c.ctr = target;
    Some(target & !3)
}
