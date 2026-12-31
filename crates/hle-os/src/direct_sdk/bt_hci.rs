//! E1 HCI event packets, command queues, replies and controller setup.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, put, result, word, Cpu, Mem, Native};
mod event;
mod init;
mod queue;
mod reply;
#[cfg(test)]
mod tests;
const HCI: u32 = 0x803d_1650;
const BTM: u32 = 0x803d_1b78;
const STATE: u32 = BTM + 0x64e;
const COPY: u32 = 0x8000_4364;
fn zero<const REG: usize, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == EQ, TARGET, 8)
}
fn le(m: &Mem, p: u32) -> Option<u32> {
    let high = byte(m, p.wrapping_add(1))?;
    let low = byte(m, p)?;
    Some(low | (high << 8))
}
fn write_half(m: &mut Mem, p: u32, v: u32) -> Option<()> {
    m.ram(p, 2)?;
    m.write_u16(p, v as u16).ok()
}
// Preserve the original byte traffic if the event overlaps its destination.
fn reverse<const N: u32>(m: &mut Mem, src: u32, dst: u32) -> Option<u32> {
    m.ram(src, N as usize)?;
    m.ram(dst, N as usize)?;
    let mut last = 0;
    for i in 0..N {
        last = byte(m, src + i).unwrap();
        m.write_u8(dst + (N - 1 - i), last as u8).unwrap();
    }
    Some(last)
}
pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8020_a6c0, 16) => (0x0eac_e5fe_eb28_f599, event::begin),
        (0x8020_a700, 2) => (0x18a2_57d4_9581_dbe1, event::reset),
        (0x8020_a710, 2) => (0xd512_6608_1872_4e74, event::is::<20, 0x8020aa74>),
        (0x8020_a71c, 2) => (0x0735_3987_6f32_f75f, event::is::<10, 0x8020a980>),
        (0x8020_a728, 2) => (0x2d70_3e75_2c6c_5261, event::is::<5, 0x8020a874>),
        (0x8020_a734, 2) => (0x161d_3ce0_41a4_7b90, event::is::<2, 0x8020a83c>),
        (0x8020_a74c, 2) => (0xd4b9_1927_f444_8fc5, event::at_least::<4, 0x8020a868>),
        (0x8020_a758, 2) => (0xc87d_955d_7bca_2ce6, event::is::<8, 0x8020a940>),
        (0x8020_a764, 2) => (0xa43a_7aac_542c_93e8, event::at_least::<7, 0x8020a8dc>),
        (0x8020_a770, 2) => (0xb017_7950_1d47_43c8, event::is::<15, 0x8020a9d4>),
        (0x8020_a77c, 2) => (0xcaa6_82f6_2715_9326, event::is::<13, 0x8020a9bc>),
        (0x8020_a788, 2) => (0x18c0_61d8_f1ca_c40a, event::at_least::<12, 0x8020a9b0>),
        (0x8020_a794, 2) => (0xde6b_79b3_3181_c8f7, event::is::<18, 0x8020aa08>),
        (0x8020_a7ac, 2) => (0x39fb_b91f_c90d_4048, event::is::<33, 0x8020ac58>),
        (0x8020_a7b8, 2) => (0xc8c9_ac84_2b18_fec8, event::is::<28, 0x8020ab88>),
        (0x8020_a7c4, 2) => (0x345b_8772_0f9c_5341, event::is::<23, 0x8020ab40>),
        (0x8020_a7d0, 2) => (0xb8fe_7624_c3d4_95f9, event::at_least::<22, 0x8020aafc>),
        (0x8020_a7e8, 2) => (0x04db_d6d9_3964_d77e, event::is::<30, 0x8020abd8>),
        (0x8020_a85c, 2) => (0x21aa_dc27_ff4e_a0f4, event::payload::<0x8020ae04>),
        (0x8020_a868, 2) => (0x21a1_7c27_ff47_5c4f, event::payload::<0x8020aee0>),
        (0x8020_a8bc, 7) => (0x7a64_c5c1_1b29_3dbc, event::auth),
        (0x8020_a8dc, 20) => (0xa737_2316_fe86_27fe, event::name),
        (0x8020_a92c, 4) => (0x4bdc_4e3b_a3cc_fc59, event::notify_name),
        (0x8020_a9a4, 2) => (0x499d_b31d_d601_7627, event::payload::<0x80200e68>),
        (0x8020_a9b0, 2) => (0x499d_4b1d_d600_c56f, event::payload::<0x80200ddc>),
        (0x8020_a9c8, 2) => (0x21d0_e427_ff6f_7dc9, event::payload::<0x8020b2a4>),
        (0x8020_a9d4, 2) => (0x21cd_1027_ff6b_dfb6, event::payload::<0x8020b5bc>),
        (0x8020_aa08, 16) => (0x1af7_c070_9d0d_6833, event::role),
        (0x8020_aa48, 3) => (0x7dd7_fd51_f4fe_7d15, event::update_role),
        (0x8020_aa54, 4) => (0x1e2f_1b45_ac95_2d89, event::notify_role),
        (0x8020_aa68, 2) => (0x208b_0827_fe5a_f855, event::payload::<0x80215368>),
        (0x8020_aa74, 16) => (0x3c90_f134_9113_fa6d, event::mode),
        (0x8020_aab4, 5) => (0xe850_7928_ae95_5b6b, event::notify_mode),
        (0x8020_aac8, 4) => (0xb393_c21e_db98_39dc, event::update_mode),
        (0x8020_aadc, 3) => (0x7da5_44be_7ca6_eafc, event::empty::<true>),
        (0x8020_aae8, 4) => (0x29a2_11c6_a24f_2ad4, event::stored),
        (0x8020_ab88, 3) => (0x118c_a6b1_2ad4_b464, event::empty::<false>),
        (0x8020_ab94, 13) => (0xffb5_94a0_ab04_7133, event::clock),
        (0x8020_abc8, 3) => (0x0df8_ecfc_89e8_6745, event::save_clock),
        (0x8020_ac58, 8) => (0x1e47_d808_4e65_f21a, pop::<64, 28>),
        (0x8020_ac78, 9) => (0x93f4_b905_c73e_d88a, queue::begin),
        (0x8020_ac9c, 5) => (0x5ff1_7792_d0b1_1b7f, queue::waiting),
        (0x8020_acb0, 3) => (0xf732_9f76_791b_2cbf, queue::enqueue),
        (0x8020_acbc, 6) => (0x21b2_01aa_1c14_8c25, queue::credits::<true>),
        (0x8020_acc0, 5) => (0xac06_276e_32c1_4f32, queue::credits::<false>),
        (0x8020_acd4, 5) => (0x9937_1845_7205_b26b, queue::state),
        (0x8020_ace8, 6) => (0x7898_d6dd_8e19_b6f4, queue::refill),
        (0x8020_acf4, 3) => (0xb0ed_2d12_2704_3aca, queue::drain),
        (0x8020_ad00, 2) => (0x99fc_1329_e19f_1a22, zero::<31, false, 0x8020ad14>),
        (0x8020_ad08, 2) => (0x83a6_5510_9d03_8876, queue::pop_packet),
        (0x8020_ad10, 3) => (0xea6e_b440_ff6f_cc4d, queue::received::<31, 0x8020adcc>),
        (0x8020_ad14, 2) => (0x1751_6f32_2435_e51b, zero::<31, true, 0x8020adcc>),
        (0x8020_ad1c, 9) => (0xd585_e409_4362_a145, queue::opcode),
        (0x8020_ad40, 2) => (0x541b_b5c8_4bf1_91b1, queue::special),
        (0x8020_ad48, 2) => (0x5c16_fd8e_8cbb_5381, queue::allocate),
        (0x8020_ad50, 3) => (0xf1c7_e799_cb20_1d9f, queue::received::<29, 0x8020ada4>),
        (0x8020_ad5c, 3) => (0x5b34_d882_58e1_0f1e, queue::header),
        (0x8020_ad68, 8) => (0x0537_8fdc_5e6f_8e97, queue::payload),
        (0x8020_ad88, 3) => (0x5879_058e_e051_ee8d, queue::save),
        (0x8020_ad94, 4) => (0x5c57_875d_188d_7a14, queue::timer),
        (0x8020_ada4, 6) => (0x6bce_0b9d_5f1a_162e, queue::send),
        (0x8020_adbc, 4) => (0x96a4_83f1_79ba_d919, queue::more::<true>),
        (0x8020_adc0, 3) => (0x7156_5f97_d1e1_a112, queue::more::<false>),
        (0x8020_adcc, 2) => (0x1750_cb32_2434_ce6f, zero::<31, true, 0x8020ade8>),
        (0x8020_add4, 5) => (0xac08_a550_155d_0932, queue::defer),
        (0x8020_ade8, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8020_ae04, 27) => (0x31f1_9617_78d9_c979, queue::connected),
        (0x8020_ae70, 4) => (0x7b67_0bf6_dd15_6180, queue::report),
        (0x8020_ae80, 4) => (0x1128_ab9e_ec6c_e255, queue::link),
        (0x8020_aec8, 6) => (0xbdc8_3f37_9665_029e, pop::<48, 30>),
        (0x8020_aee0, 24) => (0x70dd_b4d2_5228_8f1a, queue::request),
        (0x8020_af40, 3) => (0x7dc8_acb6_3c98_18c9, queue::forward),
        (0x8020_af5c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_b14c, 3) => (0xbf6f_e7f7_ca04_083b, reply::command),
        (0x8020_b15c, 2) => (0x01c1_122f_5747_3cf4, event::is::<0xc05, 0x8020b210>),
        (0x8020_b168, 2) => (0xe177_ad17_d673_4fff, event::is::<0x80c, 0x8020b23c>),
        (0x8020_b180, 2) => (0xc45c_2554_8da4_b4e2, event::is::<0xc03, 0x8020b204>),
        (0x8020_b18c, 2) => (0x698e_4c31_778e_09f0, event::is::<0xc11, 0x8020b220>),
        (0x8020_b198, 2) => (0xf2cf_bcd6_84ce_8be8, event::is::<0xc0d, 0x8020b218>),
        (0x8020_b1a4, 2) => (0x3439_488e_d231_e119, event::at_least::<0xc13, 0x8020b284>),
        (0x8020_b1b0, 2) => (0x754f_934d_5593_d0b0, event::is::<0x1009, 0x8020b268>),
        (0x8020_b1bc, 2) => (0x6d4f_62f1_664f_4f06, event::is::<0x1003, 0x8020b250>),
        (0x8020_b1c8, 2) => (0xdac6_5ca1_400e_9bd8, event::is::<0x1001, 0x8020b230>),
        (0x8020_b1d4, 2) => (0x6406_7946_4d4c_dc14, event::is::<0x1005, 0x8020b244>),
        (0x8020_b1e0, 2) => (0x5055_157e_16d6_44fb, event::is::<0x1404, 0x8020b284>),
        (0x8020_b1f8, 2) => (0x3190_4dc5_dd10_f37e, event::at_least::<0x1406, 0x8020b284>),
        (0x8020_b218, 2) => (0x4374_8380_81c7_d676, reply::stored),
        (0x8020_b230, 3) => (0x4388_251a_b474_667b, reply::route::<0x80202f44>),
        (0x8020_b244, 3) => (0x4384_ab1a_b471_6156, reply::route::<0x80202e7c>),
        (0x8020_b250, 3) => (0x4388_c91a_b475_7d27, reply::route::<0x80203000>),
        (0x8020_b268, 3) => (0x4662_db1a_b6e1_424e, reply::route::<0x80203680>),
        (0x8020_b284, 4) => (0x565b_2121_745a_b5a1, reply::group),
        (0x8020_b294, 3) => (0xd1a1_d0d0_3efa_7ec0, reply::vendor),
        (0x8020_b2a4, 20) => (0x4d3b_0f62_c79b_8621, reply::complete),
        (0x8020_b2f4, 2) => (0xb2a6_0a9c_0ea1_4593, reply::special::<30, 0x8020b380>),
        (0x8020_b2fc, 2) => (0xf5dc_627b_c6bf_4d90, zero::<30, true, 0x8020b380>),
        (0x8020_b304, 2) => (0x8005_0b28_9fc2_b35b, reply::pop_packet::<31>),
        (0x8020_b30c, 2) => (0xd772_f4b6_4e46_d7c7, result::<true, 0x8020b34c>),
        (0x8020_b314, 7) => (0x3375_af08_a18f_4098, reply::original),
        (0x8020_b330, 2) => (0x0e8c_31c0_dbaa_0eca, reply::matched),
        (0x8020_b34c, 4) => (0x3a08_3b92_0941_dd7d, reply::remaining::<31>),
        (0x8020_b35c, 2) => (0x1fb6_3102_a378_b008, reply::empty::<0x8020b378>),
        (0x8020_b378, 2) => (0x35f3_7245_af96_6e32, reply::cancel::<31>),
        (0x8020_b380, 5) => (0x343c_0840_cadd_dbcf, reply::dispatch),
        (0x8020_b394, 2) => (0xe8b6_8476_6706_e034, reply::drain),
        (0x8020_b39c, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x8020_b3bc, 9) => (0x0174_9ed9_ef4a_7f86, reply::status),
        (0x8020_b3e4, 2) => (0x70c7_1441_0fa2_7323, event::at_least::<0x801, 0x8020b3f8>),
        (0x8020_b3f0, 2) => (0xbce0_673f_ff7e_f175, event::at_least::<0x807, 0x8020b404>),
        (0x8020_b3f8, 2) => (0x67ba_e228_e811_18c4, reply::power),
        (0x8020_b404, 2) => (0x2211_cb42_d769_de77, zero::<4, true, 0x8020b5a4>),
        (0x8020_b5a4, 6) => (0xbdc8_3f37_9665_029e, pop::<48, 30>),
        (0x8020_b5bc, 5) => (0x84a4_d20b_297d_3363, enter::<32, 0x802dcd74>),
        (0x8020_b5d0, 14) => (0xa10a_f2a8_c3c9_05da, reply::envelope),
        (0x8020_b608, 2) => (0xd2d2_40e4_8d04_0fb5, reply::special::<28, 0x8020b6a4>),
        (0x8020_b610, 2) => (0x49f9_59c0_80e5_afa2, zero::<28, true, 0x8020b6a4>),
        (0x8020_b618, 2) => (0x0544_b6f6_0daa_02f9, reply::pop_packet::<4>),
        (0x8020_b620, 3) => (0x524b_2c47_c1f4_3099, queue::received::<31, 0x8020b670>),
        (0x8020_b62c, 10) => (0x7f82_a2cb_d59f_bdd0, reply::saved),
        (0x8020_b670, 4) => (0xe356_b571_b4ac_3f26, reply::remaining::<30>),
        (0x8020_b680, 2) => (0x1fb6_3102_a378_b008, reply::empty::<0x8020b69c>),
        (0x8020_b69c, 2) => (0x314f_2833_bdd3_0ac5, reply::cancel::<30>),
        (0x8020_b6a4, 4) => (0xd11c_09d8_3b03_d9eb, reply::deliver),
        (0x8020_b6b4, 2) => (0x1750_b732_2434_ac73, zero::<31, true, 0x8020b6c4>),
        (0x8020_b6bc, 2) => (0x73ad_323d_6f39_c995, reply::release),
        (0x8020_b6c4, 2) => (0xe88a_2876_66e1_08f5, reply::drain),
        (0x8020_b6cc, 2) => (0x50c7_9727_015e_9319, leave::<32, 0x802dcdc0>),
        (0x8020_b6d4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_b91c, 4) => (0x0527_dff1_d444_b805, init::core),
        (0x8020_b938, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8020_b948, 9) => (0x22fb_bb37_2320_30f1, init::clear::<false>),
        (0x8020_b96c, 10) => (0x9360_251e_3b21_c122, init::limits),
        (0x8020_b994, 12) => (0xa691_865b_ca09_98dc, init::record),
        (0x8020_b9c4, 2) => (0x72fe_2403_a9a9_9c67, init::result),
        (0x8020_b9cc, 5) => (0xf7aa_c089_12ba_f475, init::buffer),
        (0x8020_b9e0, 8) => (0x43fa_d70c_dad7_9802, init::attach),
        (0x8020_ba00, 2) => (0x72fd_c803_a9a9_0013, init::result),
        (0x8020_ba14, 5) => (0x5af8_a1a9_eff0_dd25, init::service),
        (0x8020_ba28, 12) => (0x6afc_d4e2_e360_06f7, init::attribute),
        (0x8020_ba58, 7) => (0x4897_6ffd_f17a_9f21, init::done),
        (0x8020_ba74, 9) => (0x65b7_cf6a_8be3_d9b2, init::clear::<true>),
        (0x8020_ba98, 10) => (0x0da0_311f_faf3_9615, init::register),
        (0x8020_bac0, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8020_bad4, 28) => (0x4910_5176_a243_85f8, init::callbacks),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}
