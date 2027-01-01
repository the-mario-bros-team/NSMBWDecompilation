//! E1 HID API requests, host event routing and Bluetooth ACL connections.
use super::bt_commands::packet::{self, hh};
use super::bt_devices::{host, HID};
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, result, word, Cpu, Mem, Native};
use native::active;

mod events;
mod links;
pub(super) mod native;
mod policy;
mod report;
mod request;
mod slots;
#[cfg(test)]
mod tests;
const ZERO: u32 = 0x8000_46b4;
const COPY: u32 = 0x8000_4364;
const COPY_ADDRESS: u32 = 0x801f_a3a4;
pub(super) const BTM: u32 = 0x803d_1b78;
const FIRST: u32 = BTM + 52;
pub(super) const STRIDE: u32 = 0x11c;
const FIND: u32 = 0x8020_23a8;
const COMPARE: u32 = 0x802d_f098;

fn count_down(c: &mut Cpu, target: u32, next: u32) -> Option<u32> {
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { target } else { c.pc + next })
}
fn test_zero<const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}
pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_f5a0, 9) => (0x668c_a707_12a9_282e, request::enable),
        (0x801f_f5c4, 3) => (0x394d_d880_f122_a7ca, request::register),
        (0x801f_f5d4, 2) => (0xc187_fc5b_b4f5_2dd5, request::allocate),
        (0x801f_f5dc, 3) => (0x524b_8c47_c1f4_d3b9, request::allocated::<0x801ff60c>),
        (0x801f_f5e8, 3) => (0xdc14_77f5_b35c_9cd9, request::clear::<52>),
        (0x801f_f5f4, 6) => (0x5e2c_c133_4075_dcc5, request::post_enable),
        (0x801f_f60c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_f778, 10) => (0x15c9_6aa2_3b19_31ee, request::write),
        (0x801f_f7a0, 3) => (0x524b_3847_c1f4_44fd, request::allocated::<0x801ff7ec>),
        (0x801f_f7ac, 3) => (0xed0c_2574_2504_02f2, request::clear::<20>),
        (0x801f_f7b8, 13) => (0x2008_ab05_e2bf_4c3c, request::post_write),
        (0x801f_f7ec, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_f808, 5) => (0x821e_6e0b_2757_6fe5, enter::<32, 0x802dcd70>),
        (0x801f_f81c, 7) => (0x164d_7d77_8871_26b2, request::maintenance),
        (0x801f_f838, 3) => (0x524b_3c47_c1f4_4bc9, request::allocated::<0x801ff898>),
        (0x801f_f844, 3) => (0x7efc_cf23_91cb_2b0f, request::clear::<28>),
        (0x801f_f850, 13) => (0xcc67_6b28_0b03_023b, request::fields),
        (0x801f_f884, 3) => (0x3fd2_0bc7_2cc7_7e56, request::peer),
        (0x801f_f890, 2) => (0x6aee_1d3d_6a3e_6932, request::send),
        (0x801f_f898, 2) => (0x519e_7f27_0215_d83a, leave::<32, 0x802dcdbc>),
        (0x801f_f8a0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_f91c, 6) => (0xa191_b205_1d88_f8d5, request::queue),
        (0x801f_f934, 3) => (0x524b_9447_c1f4_e151, request::allocated::<0x801ff95c>),
        (0x801f_f940, 3) => (0xe745_5ca0_4ed7_2034, request::clear::<8>),
        (0x801f_f94c, 4) => (0x151d_8af2_c566_faab, request::post_queue),
        (0x801f_f95c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801f_f970, 5) => (0x6384_d913_3ebd_196f, enter::<64, 0x802dcd70>),
        (0x801f_f984, 10) => (0xf0d0_db92_e0e0_e7d8, events::begin),
        (0x801f_f9ac, 2) => (0xdde4_aed0_9776_0257, test_zero::<27, false, 0x801ffb08>),
        (0x801f_fb08, 4) => (0x50a0_2f04_1e4a_30f8, events::state),
        (0x801f_fb84, 14) => (0x0e31_53a0_4316_0b47, events::transition),
        (0x801f_fbbc, 8) => (0x59e6_82d1_9ee9_36ec, events::dispatch),
        (0x801f_fbdc, 3) => (0x95ed_69ba_8bcd_fe55, events::changed),
        (0x801f_fbe8, 3) => (0x4920_52cb_33d7_4a79, events::trace::<0x801ffcac>),
        (0x801f_fcac, 2) => (0x1326_4315_ffd2_7b7a, leave::<64, 0x802dcdbc>),
        (0x801f_fcb4, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x801f_fcc4, 11) => (0x83ff_5a91_fef0_7b2b, events::receive),
        (0x801f_fcf4, 2) => (
            0xbe51_971e_15b8_f639,
            events::opcode::<0x170c, true, 0x801ffd10>,
        ),
        (0x801f_fd30, 2) => (
            0xfd60_5379_6d7a_f760,
            events::opcode::<0x1700, false, 0x801ffd48>,
        ),
        (0x801f_fd48, 2) => (
            0x12f0_72a8_73d4_26b2,
            events::opcode::<0x170a, false, 0x801ffd84>,
        ),
        (0x801f_fd50, 3) => (0xc42d_3f1c_cdf3_bc1b, events::maintenance),
        (0x801f_fd5c, 2) => (0x1aa5_98ac_ca45_14f6, events::find),
        (0x801f_fd64, 2) => (0x9ba1_b788_1616_8634, events::index),
        (0x801f_fd84, 3) => (0xde89_c783_a3d4_2292, events::handle),
        (0x801f_fd90, 7) => (0x7da8_99ec_6550_7b5d, events::lookup),
        (0x801f_fda0, 3) => (0x1aee_f482_7baf_e3de, events::check_index),
        (0x801f_fdac, 8) => (0x7894_d49a_7efa_3e87, events::control),
        (0x801f_fde4, 4) => (0xc626_8e25_951e_67ab, events::invoke),
        (0x801f_fdf4, 7) => (0xc1ac_01ef_21e1_17fd, events::consumed),
        (0x801f_fec4, 5) => (0x8237_2e0b_276d_4806, enter::<32, 0x802dcd74>),
        (0x801f_fed8, 11) => (0x9759_50c2_f9e7_ba99, slots::first_peer),
        (0x801f_fef0, 5) => (0xc081_95ad_fa52_f8ee, slots::peer),
        (0x801f_ff04, 2) => (0xb0a3_7ca9_23b2_e53a, result::<false, 0x801fff4c>),
        (0x801f_ff4c, 3) => (0x4920_eacb_33d8_4cc1, events::trace::<0x801fff78>),
        (0x801f_ff78, 3) => (0x34c9_d2d6_df18_43af, slots::advance::<28, 0x801ffef0>),
        (0x801f_ff84, 10) => (0x045f_7782_efed_9840, slots::first_free),
        (0x801f_ff98, 5) => (0x035c_d228_edf7_7d07, slots::free),
        (0x801f_ffac, 3) => (0xdf31_08f3_7ee9_9a3a, slots::assign),
        (0x801f_ffbc, 2) => (0x87c6_be16_06e0_7b67, slots::next),
        (0x801f_ffc4, 3) => (0x4920_b6cb_33d7_f465, events::trace::<0x801fffe4>),
        (0x801f_ffe4, 3) => (0x3fee_5d97_f3f4_ec5b, slots::found),
        (0x801f_fff0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_0080, 5) => (0x823c_fa0b_2771_5b58, enter::<32, 0x802dcd70>),
        (0x8020_0094, 9) => (0x0a4c_73a5_12eb_fe6f, slots::arguments),
        (0x8020_00cc, 8) => (0x38eb_7c87_4895_ccbe, slots::install),
        (0x8020_0124, 2) => (0x51ed_3727_0259_3233, leave::<32, 0x802dcdbc>),
        (0x8020_012c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_0190, 11) => (0x00ca_84dd_0984_5df7, slots::start_dump),
        (0x8020_01c8, 6) => (0xe427_7986_8e9e_b41a, slots::table),
        (0x8020_01d4, 3) => (0x4920_eacb_33d8_4cc1, events::trace::<0x80200200>),
        (0x8020_0200, 3) => (0x4920_e6cb_33d8_45f5, events::trace::<0x80200230>),
        (0x8020_0230, 3) => (0x7d72_8ff2_3ac8_772b, slots::advance::<29, 0x802001d4>),
        (0x8020_023c, 3) => (0x4920_becb_33d8_01fd, events::trace::<0x80200254>),
        (0x8020_0254, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8020_0270, 7) => (0x8774_93b2_d9e5_f016, links::init),
        (0x8020_0310, 5) => (0x30a2_7c07_1ea5_ca36, enter::<48, 0x802dcd6c>),
        (0x8020_0324, 12) => (0x23f7_ec33_7566_9c8a, links::created),
        (0x8020_0348, 3) => (0x97ba_bbad_4cad_898b, links::empty::<29, 0x80200370>),
        (0x8020_0354, 4) => (0x4334_2cc4_fada_2da9, links::compare_peer::<29, 30>),
        (0x8020_0364, 2) => (0xb0a3_30a9_23b2_6416, result::<false, 0x80200370>),
        (0x8020_0370, 4) => (0x6540_8536_7e06_0e76, links::advance::<29, 31, 0x80200348>),
        (0x8020_0380, 3) => (0x3aae_1205_efc7_649e, links::missing),
        (0x8020_03d8, 9) => (0x6783_aa30_710c_0deb, links::first_free),
        (0x8020_03f0, 3) => (0x575a_467b_2eca_f31e, links::occupied),
        (0x8020_03fc, 8) => (0xab3b_4184_a4e8_0dee, links::install),
        (0x8020_041c, 4) => (0x4703_5df5_f798_6205, links::copy::<30, 8, 6>),
        (0x8020_042c, 2) => (0xb1fb_9ff2_794e_ab51, test_zero::<25, true, 0x80200444>),
        (0x8020_0434, 4) => (0xa037_f1a2_0f79_73f4, links::copy::<25, 14, 3>),
        (0x8020_0444, 2) => (0xdde9_047d_9a4f_3888, test_zero::<26, true, 0x8020045c>),
        (0x8020_044c, 4) => (0x4413_e0ef_37b4_e388, links::copy::<26, 17, 248>),
        (0x8020_045c, 2) => (0x643b_a14f_eb44_8ee2, links::handle::<0x8020d970>),
        (0x8020_0464, 2) => (0x6437_b14f_eb40_c13b, links::handle::<0x8020d8f4>),
        (0x8020_046c, 2) => (0x7579_e335_41e2_1100, links::device),
        (0x8020_0474, 3) => (0x32db_9b70_886a_9e62, links::found),
        (0x8020_0480, 8) => (0x70c2_80c4_46ec_85fb, links::features::<true>),
        (0x8020_048c, 5) => (0xe551_3435_eb5f_97ed, links::features::<false>),
        (0x8020_05ec, 2) => (0x9ba4_d010_fd7b_9ec0, links::next_feature),
        (0x8020_05f4, 2) => (0x6431_e14f_eb3c_a71d, links::handle::<0x8020d878>),
        (0x8020_0600, 3) => (0x049c_1049_62ca_6db2, links::next_slot),
        (0x8020_060c, 2) => (0x85f6_44aa_49a2_a8c4, leave::<48, 0x802dcdb8>),
        (0x8020_0614, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8020_06e8, 12) => (0x48fa_ff85_68da_7816, links::down),
        (0x8020_070c, 3) => (0x7079_1a7e_b09c_46a1, links::empty::<31, 0x80200724>),
        (0x8020_0724, 4) => (0x01ce_84f5_f7ad_fd40, links::advance::<31, 30, 0x8020070c>),
        (0x8020_0734, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8020_0ad8, 12) => (0x94d3_c282_68a1_3555, policy::begin),
        (0x8020_0b08, 4) => (0x1469_f991_450b_f20e, policy::mask),
        (0x8020_0b18, 2) => (0x5a36_73bb_f7bb_fb2c, policy::first_bit),
        (0x8020_0b20, 3) => (
            0x7688_acaf_2e52_e597,
            policy::capability::<3, 32, 0x80200b58>,
        ),
        (0x8020_0b58, 3) => (0xb21c_9a17_5563_5c3d, policy::bit::<2, 0x80200ba0>),
        (0x8020_0ba0, 3) => (0x2954_5875_52cf_6f97, policy::bit::<4, 0x80200be8>),
        (0x8020_0bac, 3) => (
            0xc7c2_c4b6_4440_e7fb,
            policy::capability::<31, 128, 0x80200be8>,
        ),
        (0x8020_0be8, 3) => (0xe5c4_3c04_da54_08c9, policy::bit::<8, 0x80200c30>),
        (0x8020_0c30, 7) => (0x1ab9_33cc_786e_2a21, policy::first::<31, 0x80200c68>),
        (0x8020_0c40, 3) => (0x7079_2a7e_b09c_61d1, links::empty::<31, 0x80200c68>),
        (0x8020_0c4c, 4) => (0x2c9c_a96a_1c3d_d6a2, links::compare_peer::<31, 28>),
        (0x8020_0c5c, 2) => (0xb0a3_30a9_23b2_6416, result::<false, 0x80200c68>),
        (0x8020_0c68, 4) => (0x01ce_94f5_f7ae_1870, links::advance::<31, 30, 0x80200c40>),
        (0x8020_0c7c, 2) => (0x1750_df32_2434_f06b, test_zero::<31, true, 0x80200ca4>),
        (0x8020_0c84, 3) => (0x89d2_4ffb_8d5d_71ff, policy::set),
        (0x8020_0c90, 3) => (0x5fe4_e572_468e_9e54, policy::status),
        (0x8020_0c9c, 2) => (0xfb73_111c_d9b9_27ca, policy::started),
        (0x8020_0ca8, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x8020_0e68, 13) => (0x8e5a_c6cb_b678_5f7f, report::start),
        (0x8020_0e9c, 10) => (0xf8fb_1168_25fd_68a6, report::handle),
        (0x8020_0eb8, 3) => (0x7075_407e_b098_9e5c, links::empty::<31, 0x8020106c>),
        (0x8020_0ec4, 3) => (0xfe3d_9863_6f42_981b, report::matches),
        (0x8020_0ed0, 18) => (0xc01d_1429_b167_5710, report::features),
        (0x8020_0f18, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x80200f30>),
        (0x8020_0f20, 4) => (0xd1d5_2907_6042_985d, report::save),
        (0x8020_0f30, 9) => (0x65c8_95df_0244_a296, report::packet_types),
        (0x8020_0f54, 8) => (0xdd30_5cae_f5fe_cfa1, report::extended),
        (0x8020_0f8c, 3) => (0x099a_c450_e6ec_d74b, report::update),
        (0x8020_0f98, 2) => (0x38db_a906_254f_85e5, report::status),
        (0x8020_0fa0, 6) => (0xaae3_2467_478c_e16a, report::policy),
        (0x8020_0fb8, 3) => (0x5daf_b7ca_a3e6_01d2, report::apply),
        (0x8020_0fc4, 8) => (0x8f54_af3b_19de_626b, report::timeout),
        (0x8020_0fd8, 3) => (0x97ba_bbad_4cad_898b, links::empty::<29, 0x80201000>),
        (0x8020_0fe4, 4) => (0xeba3_da41_e8a3_fedd, report::compare),
        (0x8020_0ff4, 2) => (0xb0a3_30a9_23b2_6416, result::<false, 0x80201000>),
        (0x8020_1000, 4) => (0x469d_041b_4b0a_8182, links::advance::<29, 30, 0x80200fd8>),
        (0x8020_1014, 2) => (0x1dca_8216_d89f_3759, test_zero::<29, true, 0x80201038>),
        (0x8020_101c, 4) => (0xbe2a_f317_a601_4490, report::role),
        (0x8020_102c, 3) => (0xa1bf_a2bd_2346_db3b, report::set_timeout),
        (0x8020_1038, 5) => (0xe91d_fac0_7c08_e1b7, report::callback),
        (0x8020_104c, 7) => (0xae12_9512_d75b_8fc4, report::notify),
        (0x8020_106c, 2) => (0xd971_7e12_b226_f7e6, report::next),
        (0x8020_1074, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x8020_1320, 5) => (0x306c_0c07_1e77_7c76, enter::<48, 0x802dcd6c>),
        (0x8020_1334, 5) => (0xea7b_f757_70e7_ec28, policy::role),
        (0x8020_1348, 2) => (0x3736_a4a9_5c26_5e7c, policy::address),
        (0x8020_135c, 7) => (0x4266_ffa7_8e19_b39b, policy::first::<29, 0x80201394>),
        (0x8020_136c, 3) => (0x97ba_bbad_4cad_898b, links::empty::<29, 0x80201394>),
        (0x8020_1378, 4) => (0xcd12_22b6_4006_d335, links::compare_peer::<29, 27>),
        (0x8020_1388, 2) => (0xb0a3_30a9_23b2_6416, result::<false, 0x80201394>),
        (0x8020_1394, 4) => (0x469d_041b_4b0a_8182, links::advance::<29, 30, 0x8020136c>),
        (0x8020_13a4, 6) => (0x29e5_376a_c01a_8a9a, policy::missing),
        (0x8020_14fc, 2) => (0x84ea_ccaa_48c0_4583, leave::<48, 0x802dcdb8>),
        (0x8020_1504, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}
