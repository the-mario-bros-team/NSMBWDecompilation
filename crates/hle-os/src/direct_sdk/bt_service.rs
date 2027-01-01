//! Checked E1 link utilities, serial registration and service discovery.
use super::bt_l2cap::native;
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, put, result, store, word, Cpu, Mem, Native};
mod discovery;
mod peer;
mod records;
mod service;
#[cfg(test)]
mod tests;
const CONTEXT: u32 = 0x803d_4c40;
const SDP: u32 = 0x803d_5840;
const LAST: u32 = SDP + 0x121c;
const ADD: u32 = 0x8021_ff38;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8021_6b34, 5) => (0xba89_fc67_aba2_dda5, peer::first),
        (0x8021_6b48, 3) => (0xf0ab_6567_81ca_e28b, peer::handle),
        (0x8021_6b54, 2) => (0x13e3_44af_1c5e_06f5, peer::selected),
        (0x8021_6b5c, 3) => (0x9f59_6d49_0e61_8b7a, peer::next),
        (0x8021_6b68, 3) => (0xf0ab_6567_81ca_e28b, peer::handle),
        (0x8021_6b74, 2) => (0x13e3_44af_1c5e_06f5, peer::selected),
        (0x8021_6b7c, 3) => (0x9f59_6d49_0e61_8b7a, peer::next),
        (0x8021_6b88, 3) => (0xf0ab_6567_81ca_e28b, peer::handle),
        (0x8021_6b94, 2) => (0x13e3_44af_1c5e_06f5, peer::selected),
        (0x8021_6b9c, 3) => (0x9f59_6d49_0e61_8b7a, peer::next),
        (0x8021_6ba8, 3) => (0xf0ab_6567_81ca_e28b, peer::handle),
        (0x8021_6bb4, 2) => (0x13e3_44af_1c5e_06f5, peer::selected),
        (0x8021_6bd4, 13) => (0x6935_29b9_fb35_9ce3, peer::allocate),
        (0x8021_6c08, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8021_6c18>),
        (0x8021_6c18, 32) => (0x514d_61f1_ed0a_d12b, peer::header),
        (0x8021_6e58, 15) => (0x5969_c077_dbaf_60ae, peer::connect),
        (0x8021_6e94, 2) => (0xb0a3_54a9_23b2_a142, result::<false, 0x8021_6ec4>),
        (0x8021_6ec4, 20) => (0xa7a9_c469_ed4d_5250, peer::reply),
        (0x8021_6f14, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8021_6ff0, 16) => (0xce59_b465_486c_2f33, peer::request),
        (0x8021_7030, 4) => (0x45a8_0497_5e98_3062, peer::size::<true>),
        (0x8021_7040, 5) => (0x2bfc_6b1d_2a78_adea, peer::size::<false>),
        (0x8021_705c, 3) => (0x2f65_626f_68ea_a19a, flag::<4, 36, 0x8021_7070>),
        (0x8021_7070, 7) => (0xa6d4_e290_e6a1_a29d, peer::build::<false>),
        (0x8021_708c, 3) => (0x5f05_b56d_2dd7_2fc2, peer::allocated::<0x8021_70c0>),
        (0x8021_70c0, 12) => (0x1df5_62b4_b467_94c0, peer::options::<false>),
        (0x8021_70f0, 13) => (0xaba5_feb7_0888_1620, peer::option::<true>),
        (0x8021_7124, 12) => (0x0e2f_41ac_8658_6c3c, peer::option::<false>),
        (0x8021_7254, 3) => (0x7d99_2137_40fd_27bb, flag::<31, 36, 0x8021_72c4>),
        (0x8021_72c4, 3) => (0x50e2_2a32_884e_3a76, peer::send),
        (0x8021_72d0, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8021_72e8, 11) => (0xb06e_3dc0_7372_f8dc, peer::response),
        (0x8021_7318, 3) => (0x1fc3_adcd_34ef_03ce, flag::<4, 32, 0x8021_732c>),
        (0x8021_732c, 3) => (0x458b_cbcc_5389_adf0, flag::<4, 6, 0x8021_7340>),
        (0x8021_7340, 3) => (0x2f65_626f_68ea_a19a, flag::<4, 36, 0x8021_7354>),
        (0x8021_7354, 7) => (0x496b_9814_12f7_81f8, peer::build::<true>),
        (0x8021_7370, 3) => (0x5f05_b56d_2dd7_2fc2, peer::allocated::<0x8021_73a4>),
        (0x8021_73a4, 17) => (0xbbaa_94eb_6646_0217, peer::options::<true>),
        (0x8021_7410, 3) => (0xf6cb_55bb_52e9_86a7, flag::<31, 32, 0x8021_7440>),
        (0x8021_7440, 3) => (0xe5ff_9961_a1b2_fcf8, flag::<31, 6, 0x8021_754c>),
        (0x8021_754c, 3) => (0x7d99_2137_40fd_27bb, flag::<31, 36, 0x8021_75bc>),
        (0x8021_75bc, 3) => (0x50ec_7632_8857_101f, peer::send),
        (0x8021_75c8, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8021_7f88, 3) => (0xf414_586a_6e0a_3c6c, service::bounds),
        (0x8021_7f94, 10) => (0xee96_f6a3_85f9_59ab, service::slot),
        (0x8021_7fc4, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x8021_7fdc>),
        (0x8021_7fcc, 3) => (0x3772_5aff_966f_5848, service::owner),
        (0x8021_7fdc, 2) => (0x3865_0836_7a4e_caad, service::channel),
        (0x8021_7fe4, 9) => (0x4a2e_ab9f_4127_7618, service::first::<true>),
        (0x8021_7ffc, 3) => (0xcbbe_bb9f_abd7_983f, service::occupied),
        (0x8021_8008, 5) => (0x7a04_e704_8c05_b21c, service::claim),
        (0x8021_801c, 3) => (0xa572_81c2_cab8_fb84, service::advance::<0x8021_7ffc>),
        (0x8021_8040, 9) => (0x5080_9f29_4375_22af, service::first::<false>),
        (0x8021_8058, 3) => (0x4e6a_0b97_6941_f18a, flag::<4, 0, 0x8021_8078>),
        (0x8021_8064, 3) => (0x92e8_3e18_b0a0_7749, service::psm),
        (0x8021_8078, 4) => (0xa270_fcea_30b0_410e, service::next),
        (0x8021_809c, 4) => (0xa270_fcea_30b0_410e, service::next),
        (0x8021_80c0, 4) => (0xa270_fcea_30b0_410e, service::next),
        (0x8021_80e4, 3) => (0xa572_edc2_cab9_b308, service::advance::<0x8021_8058>),
        (0x8021_80f0, 2) => (0x70c5_385f_517c_34d3, service::missing),
        (0x8021_8280, 8) => (0x3392_1e56_83e6_db93, service::configure),
        (0x8021_82a0, 4) => (0x6594_d146_2ff6_4578, service::mtu),
        (0x8021_82bc, 3) => (0x458b_e3cc_5389_d6b8, flag::<4, 6, 0x8021_82f8>),
        (0x8021_82f8, 3) => (0x1fc3_41cd_34ee_4c4a, flag::<4, 32, 0x8021_8378>),
        (0x8021_8304, 3) => (0x2d37_5e08_afde_a85c, service::has_flush),
        (0x8021_8310, 6) => (0x275e_8a0e_ce09_5926, service::flush),
        (0x8021_8378, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8021_83d0, 12) => (0x5b91_7b49_12d5_d498, service::reset),
        (0x8021_83f4, 3) => (0x85d4_79a3_4e28_bf00, flag::<30, 0, 0x8021_8414>),
        (0x8021_8414, 4) => (0xfa18_dd2e_53d1_ed82, service::walk),
        (0x8021_8424, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8021_879c, 9) => (0xb23d_fa97_c657_cf13, service::clear),
        (0x8021_87c0, 6) => (0xc4f6_5945_d8c7_990d, service::defaults),
        (0x8021_87d8, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8021_a1c0, 31) => (0xab9d_61b2_a397_b0ed, service::register),
        (0x8021_ec2c, 5) => (0x732f_7c0b_1f8f_ac87, enter::<32, 0x802d_cd70>),
        (0x8021_ec40, 8) => (0xe6ec_c6d1_84d3_0185, discovery::begin),
        (0x8021_ec60, 2) => (0x44c7_e67f_a620_5d68, discovery::minimum),
        (0x8021_ec68, 2) => (0xdef0_3baf_1755_a296, discovery::attributes),
        (0x8021_ec70, 2) => (0x2763_4567_ece1_5d58, discovery::uuids),
        (0x8021_ecb4, 3) => (0x6f85_c1ad_3e5f_e4a1, discovery::clear),
        (0x8021_ecc0, 10) => (0x452e_9b11_4433_ce9b, discovery::init),
        (0x8021_ece8, 4) => (0x4565_1bce_cb93_a5da, discovery::groups),
        (0x8021_ee68, 5) => (0x99be_dc1d_cdbd_aa0c, discovery::remaining),
        (0x8021_ee7c, 16) => (0x1938_3128_0d9a_9dde, discovery::copy),
        (0x8021_eebc, 4) => (0xc692_2660_3c7a_c4e6, discovery::count),
        (0x8021_ef78, 3) => (0x9833_3987_22a6_856d, discovery::sort),
        (0x8021_ef84, 4) => (0x5794_027f_0989_d042, discovery::finish_db),
        (0x8021_ef94, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8021_f260, 15) => (0x3493_614d_8d04_f8df, discovery::device),
        (0x8021_f2a4, 3) => (0x488a_8bb5_f1ea_2451, discovery::primary::<3, 0x8021_f2c8>),
        (0x8021_f2b0, 5) => (0x4f03_5914_284e_0326, discovery::existing),
        (0x8021_f2cc, 3) => (
            0xf5bb_de5a_0b01_a2f3,
            discovery::found::<false, 0x8021_f2e0>,
        ),
        (0x8021_f2e0, 5) => (0xa84e_23ac_8a66_6188, discovery::publish),
        (0x8021_f2f4, 2) => (0x1fb6_2102_a378_94d8, discovery::ok),
        (0x8021_f300, 2) => (
            0x99fc_3b29_e19f_5e1a,
            discovery::status::<false, 0x8021_f33c>,
        ),
        (0x8021_f308, 10) => (0xdc14_5fde_28e3_689f, discovery::spec),
        (0x8021_f330, 2) => (0x1fb6_2102_a378_94d8, discovery::ok),
        (0x8021_f33c, 2) => (
            0x99fb_cf29_e19e_a696,
            discovery::status::<false, 0x8021_f394>,
        ),
        (0x8021_f344, 3) => (0x099e_3c6f_344e_364e, discovery::text::<9>),
        (0x8021_f394, 2) => (
            0x99fb_cf29_e19e_a696,
            discovery::status::<false, 0x8021_f3ec>,
        ),
        (0x8021_f39c, 3) => (0x3124_5df9_7bc0_6cde, discovery::text::<89>),
        (0x8021_f3ec, 2) => (
            0x99fb_cf29_e19e_a696,
            discovery::status::<false, 0x8021_f444>,
        ),
        (0x8021_f3f4, 3) => (0x0e13_ea58_3850_28ee, discovery::text::<169>),
        (0x8021_f444, 2) => (
            0x99fc_3729_e19f_574e,
            discovery::status::<false, 0x8021_f484>,
        ),
        (0x8021_f44c, 11) => (0x9f70_cc9a_45ca_6263, discovery::field::<0, 0x201>),
        (0x8021_f478, 2) => (0x1fb6_2102_a378_94d8, discovery::ok),
        (0x8021_f484, 2) => (
            0x99fc_3729_e19f_574e,
            discovery::status::<false, 0x8021_f4c4>,
        ),
        (0x8021_f48c, 11) => (0x85ba_5e77_1b40_b77e, discovery::field::<4, 0x202>),
        (0x8021_f4b8, 2) => (0x1fb6_2102_a378_94d8, discovery::ok),
        (0x8021_f4c4, 2) => (
            0x99fc_3729_e19f_574e,
            discovery::status::<false, 0x8021_f504>,
        ),
        (0x8021_f4cc, 11) => (0xdba4_58fe_11c1_7949, discovery::field::<6, 0x203>),
        (0x8021_f4f8, 2) => (0x1fb6_2102_a378_94d8, discovery::ok),
        (0x8021_f504, 2) => (
            0x99fc_2b29_e19f_42ea,
            discovery::status::<false, 0x8021_f530>,
        ),
        (0x8021_f50c, 6) => (0x7694_dd95_4af3_2c20, discovery::boolean),
        (0x8021_f524, 2) => (0x1fb6_2102_a378_94d8, discovery::ok),
        (0x8021_f530, 2) => (
            0x99fc_3729_e19f_574e,
            discovery::status::<false, 0x8021_f570>,
        ),
        (0x8021_f538, 11) => (0x5bab_f0dc_0c8d_a4e0, discovery::field::<2, 0x205>),
        (0x8021_f564, 2) => (0x1fb6_2102_a378_94d8, discovery::ok),
        (0x8021_f570, 2) => (
            0x1750_d332_2434_dc07,
            discovery::status::<true, 0x8021_f584>,
        ),
        (0x8021_f584, 3) => (0xf2ca_cfed_7520_865b, discovery::primary::<29, 0x8021_f59c>),
        (0x8021_f590, 12) => (0x168b_327c_8b2f_ad55, discovery::commit),
        (0x8021_f5c0, 13) => (0x8252_c868_ea11_633f, discovery::lookup),
        (0x8021_f5f4, 6) => (0xa58e_b82f_abfa_9815, discovery::last),
        (0x8021_f60c, 3) => (0x7874_d251_c877_9d46, discovery::found::<true, 0x8021_fa44>),
        (0x8021_fa44, 11) => (0xf21a_d6c1_9825_26f3, discovery::missing),
        (0x8021_fa70, 2) => (0xb3e0_b2ae_b032_1bb6, discovery::query),
        (0x8021_fa78, 7) => (0x990f_eae7_d84b_d95f, discovery::level),
        (0x8021_fd44, 10) => (0xee34_5307_1594_2d41, records::create),
        (0x8021_fd6c, 6) => (0xff39_4143_6754_4ca4, records::clear),
        (0x8021_fd84, 3) => (0xec2d_87e8_96ac_b7b5, records::empty),
        (0x8021_fda8, 19) => (0x6106_2de7_4a72_1381, records::first),
        (0x8021_fdf4, 6) => (0x368a_30e0_b217_09e1, records::latest),
        (0x8021_fe10, 5) => (0x0a71_ae36_d514_3b3a, pop::<32, 31>),
        (0x8021_ff38, 5) => (0x1c04_9607_1209_86c8, enter::<48, 0x802d_cd64>),
        (0x8021_ff4c, 11) => (0x8945_eb13_02a7_67da, records::begin),
        (0x8021_ff78, 3) => (0x8a65_0c07_49ab_2b9e, records::handle),
        (0x8021_ff84, 4) => (0x9c9a_b1a9_0ce5_4539, records::list),
        (0x8021_ff94, 3) => (0x8146_233f_41c0_4300, records::attribute),
        (0x8021_ffb4, 5) => (0xb71d_5bf8_9b4d_981b, records::next::<true>),
        (0x8021_ffbc, 3) => (0x2c93_3824_fba1_c756, records::next::<false>),
        (0x8021_ffc8, 3) => (0xa84a_d328_f311_1b49, records::capacity),
        (0x8021_ffdc, 3) => (0x7d54_7faf_28a1_c2a2, records::position),
        (0x8021_ffe8, 4) => (0x3855_cae5_9a15_67f1, records::append),
        (0x8021_fff8, 2) => (0xfa9e_3e48_def4_76a0, records::insert),
        (0x8022_0000, 5) => (0xc55d_8c64_e828_1de5, records::groups),
        (0x8022_0178, 6) => (0x3d00_3e3d_beb3_ebf7, records::remaining),
        (0x8022_0190, 11) => (0x8b41_aaca_4f65_10b3, records::shift),
        (0x8022_01bc, 10) => (0x81f1_6a7b_c6b0_2ccd, records::publish),
        (0x8022_0230, 2) => (0x04b0_90dd_c206_c02b, records::nonzero::<27>),
        (0x8022_0238, 2) => (0x49f9_01c0_80e5_1a1a, records::nonzero::<28>),
        (0x8022_0240, 6) => (0x8dad_5d24_51ac_373b, records::copy),
        (0x8022_0258, 12) => (0x9354_fa7c_753f_e4b5, records::commit),
        (0x8022_0288, 2) => (0xd4f1_4147_bd43_92e3, records::special),
        (0x8022_0290, 4) => (0x0d2a_587f_25cb_fdde, records::mark),
        (0x8022_0298, 2) => (0xfb73_1d1c_d9b9_3c2e, records::success),
        (0x8022_02a8, 3) => (0x8dc5_fb12_4dac_814a, records::search),
        (0x8022_02b8, 2) => (0xb839_8eaa_659f_8727, leave::<48, 0x802d_cdb0>),
        (0x8022_02c0, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn flag<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = match (REG, OFFSET) {
        (4, 0) => native::registered(m, c.gpr[4])?,
        (30, 0) => native::link_active(m, c.gpr[30])?,
        _ => byte(m, c.gpr[REG].wrapping_add(OFFSET))?,
    };
    c.gpr[0] = value;
    branch(c, value.cmp(&0), value == 0, TARGET, 12)
}

fn signed_high(c: &mut Cpu, x: u32) -> u32 {
    c.xer &= !guest_cpu::XER_CA;
    if (x as i32) < 0 && x & 255 != 0 {
        c.xer |= guest_cpu::XER_CA;
    }
    ((x as i32) >> 8) as u32
}
