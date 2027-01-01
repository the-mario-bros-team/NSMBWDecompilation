//! E1 display copy, lighting, channel state and texture dimensions.
//! Keep the hardware register writes and guest frame boundaries visible.
use super::transport::finish;
use super::wpad::call;
use super::{after_store, branch, compare, pop, push, result, store, word, Cpu, Mem, Native};
use guest_cpu::{fp, XER_CA};

mod channel;
mod copy;
pub(super) mod light;
mod scale;
#[cfg(test)]
mod tests;
mod texture;

const FIFO: u32 = 0xcc00_8000;
const DEVICE: u32 = FIFO + 0x8000;
const CONTROL: u32 = 0x23c;
const DIRTY: u32 = 0x5fc;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_5920, 16) => (0x563c_e635_ac8b_8b2d, copy::source),
        (0x801c_59a0, 9) => (0xb04a_7257_e6f7_fb06, copy::stride),
        (0x801c_5ae0, 8) => (0x1a06_3a0a_a990_11dd, copy::field::<false>),
        (0x801c_5b00, 10) => (0xb83f_84c0_8fdd_9088, copy::field::<true>),
        (0x801c_5b30, 8) => (0x19da_67b4_ef3e_0756, scale::unit::<true>),
        (0x801c_5b50, 8) => (0x0525_cdf7_cf88_f012, scale::lines::<false>),
        (0x801c_5b98, 2) => (0x5b06_5106_7abf_3b3b, scale::limit::<0x801c_5ba4>),
        (0x801c_5ba4, 6) => (0xb077_9697_c393_29ad, scale::finish_lines),
        (0x801c_5bc0, 32) => (0xf262_dcb3_9171_17b1, scale::begin),
        (0x801c_5c40, 8) => (0x8d83_4838_ba60_b2f3, scale::lines::<true>),
        (0x801c_5c88, 2) => (0x5b06_5106_7abf_3b3b, scale::limit::<0x801c_5c94>),
        (0x801c_5c94, 3) => (0xd3a4_1da5_e158_242d, scale::constants::<false>),
        (0x801c_5d14, 2) => (0x5e00_6427_b350_aa19, scale::adjust::<true>),
        (0x801c_5d1c, 4) => (0x9453_4314_8259_06ee, scale::constants::<true>),
        (0x801c_5da4, 2) => (0x61ea_4727_b430_c4d2, scale::adjust::<false>),
        (0x801c_5dac, 17) => (0x5736_6775_9329_80ee, scale::restore),
        (0x801c_5df0, 6) => (0x5a56_df90_7dac_eb83, scale::unit::<false>),
        (0x801c_5e08, 28) => (0x1cfd_eeb7_e190_3464, scale::publish),
        (0x801c_5ea0, 2) => (0x5b06_5106_7abf_3b3b, scale::limit::<0x801c_5eac>),
        (0x801c_5eac, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801c_5ec0, 30) => (0x141a_9202_807e_7f03, copy::clear),
        (0x801c_5f40, 2) => (0xd772_b0b6_4e46_643b, result::<true, 0x801c_603c>),
        (0x801c_603c, 26) => (0x9aeb_eb74_3edd_228c, copy::default_samples),
        (0x801c_60a4, 15) => (0x46d1_98cd_8c72_795a, copy::filter),
        (0x801c_60fc, 10) => (0x6a6b_0de6_b3ff_2c7f, copy::send_filter),
        (0x801c_6130, 5) => (0xe51c_452f_2735_132d, copy::gamma),
        (0x801c_6150, 2) => (0x220e_b942_d767_8a0a, equal::<4, 0, 0x801c_6184>),
        (0x801c_6158, 14) => (0x91df_d550_b549_657c, copy::prepare),
        (0x801c_61a8, 6) => (0x39a2_6ebf_bbfe_2e9f, copy::compare_mode),
        (0x801c_61c0, 32) => (0x1c08_11dd_fd63_bb36, copy::submit),
        (0x801c_6240, 3) => (0x05e4_9e9b_d79b_c685, copy::control),
        (0x801c_624c, 8) => (0xb8c0_2a12_7608_f9e6, copy::restore),
        (0x801c_626c, 8) => (0x75e8_1367_6ced_6170, copy::end),
        (0x801c_63f0, 14) => (0xb479_48c3_ed6a_ff1c, copy::bounds),
        (0x801c_6430, 7) => (0xd108_f08c_4eb4_0b27, light::write::<16, 6>),
        (0x801c_6450, 4) => (0x6ce7_34db_5b0e_d5ee, light::write::<16, 3>),
        (0x801c_6460, 4) => (0x9879_33a2_7949_cf22, light::write::<28, 3>),
        (0x801c_6470, 10) => (0x43d4_1d54_1075_ed50, light::spot),
        (0x801c_649c, 3) => (0x8dd2_e078_fc8f_bd66, light::maximum),
        (0x801c_64ac, 5) => (0x3f4c_2e4f_bf0f_7130, light::angle),
        (0x801c_64c0, 3) => (0x2642_10c2_76ee_ec2c, light::round),
        (0x801c_64cc, 2) => (0x5354_9187_3273_bfdd, equal::<31, 2, 0x801c_650c>),
        (0x801c_64d4, 2) => (0x200d_d0a1_0357_2ffa, equal::<31, 3, 0x801c_6528>),
        (0x801c_64dc, 2) => (0x3dc4_9658_2c1a_cdb7, equal::<31, 4, 0x801c_6544>),
        (0x801c_64e4, 2) => (0xb14f_49a1_ffdb_efa4, equal::<31, 5, 0x801c_6570>),
        (0x801c_64ec, 2) => (0x771d_98d8_5536_b3cd, equal::<31, 6, 0x801c_65a0>),
        (0x801c_65dc, 12) => (0xb93b_5540_67f5_c2e4, light::default_attenuation::<true>),
        (0x801c_6610, 3) => (0xa793_b728_8cb6_470d, light::distance),
        (0x801c_6620, 3) => (0x0225_c0ac_2a47_63d9, light::brightness::<false>),
        (0x801c_6630, 3) => (0xc9f8_b335_66f8_feb6, light::brightness::<true>),
        (0x801c_6644, 2) => (0x52ab_7a54_2162_5ba1, equal::<4, 1, 0x801c_6660>),
        (0x801c_664c, 2) => (0x3c90_0ee8_e12a_1d30, equal::<4, 2, 0x801c_6678>),
        (0x801c_6654, 2) => (0x6d2c_6bfa_2b24_44db, equal::<4, 3, 0x801c_669c>),
        (0x801c_66b8, 7) => (0xd919_8033_cf03_3702, light::default_attenuation::<false>),
        (0x801c_66e0, 4) => (0x20d1_6758_6bab_d6a6, light::write::<40, 3>),
        (0x801c_6710, 7) => (0x162f_c8ed_2854_b646, light::direction),
        (0x801c_6870, 3) => (0x8cfc_cfa9_0770_cbd2, light::color),
        (0x801c_6900, 2) => (0xd772_e8b6_4e46_c363, equal::<3, 0, 0x801c_6934>),
        (0x801c_6908, 2) => (0xa6d6_3fa5_044c_1a94, equal::<3, 1, 0x801c_694c>),
        (0x801c_6910, 2) => (0x1620_76e0_41a7_13f5, equal::<3, 2, 0x801c_6964>),
        (0x801c_6918, 2) => (0xe030_5625_2d69_d5a6, equal::<3, 3, 0x801c_697c>),
        (0x801c_6920, 2) => (0x0cd8_3135_28a5_b7af, equal::<3, 4, 0x801c_6994>),
        (0x801c_6928, 2) => (0x2d6d_4475_2c6a_26bc, equal::<3, 5, 0x801c_69a0>),
        (0x801c_6994, 3) => (0x7375_b87e_823d_1e14, channel::load::<0, 0x801c_69b0>),
        (0x801c_69a0, 3) => (0x7d7a_83d4_1a6a_a163, channel::load::<1, 0x801c_69b0>),
        (0x801c_69b0, 10) => (0x2a1d_0bd6_5f61_36c4, channel::color::<false>),
        (0x801c_69e0, 2) => (0xd772_e8b6_4e46_c363, equal::<3, 0, 0x801c_6a14>),
        (0x801c_69e8, 2) => (0xa6d6_3fa5_044c_1a94, equal::<3, 1, 0x801c_6a2c>),
        (0x801c_69f0, 2) => (0x1620_76e0_41a7_13f5, equal::<3, 2, 0x801c_6a44>),
        (0x801c_69f8, 2) => (0xe030_5625_2d69_d5a6, equal::<3, 3, 0x801c_6a5c>),
        (0x801c_6a00, 2) => (0x0cd8_3135_28a5_b7af, equal::<3, 4, 0x801c_6a74>),
        (0x801c_6a08, 2) => (0x2d6d_4475_2c6a_26bc, equal::<3, 5, 0x801c_6a80>),
        (0x801c_6a74, 3) => (0x7375_b87e_823d_1e14, channel::load::<0, 0x801c_6a90>),
        (0x801c_6a80, 3) => (0x7d7a_83d4_1a6a_a163, channel::load::<1, 0x801c_6a90>),
        (0x801c_6a90, 10) => (0x1576_ffa6_5d22_77e9, channel::color::<true>),
        (0x801c_6ac0, 9) => (0xee31_bd71_e079_bf2d, channel::count),
        (0x801c_6af0, 7) => (0x9b67_4549_cf0c_ba61, channel::begin),
        (0x801c_6b10, 21) => (0xd259_2d0f_a5c6_9119, channel::control),
        (0x801c_6b64, 5) => (0x4dd4_36a8_3326_a851, channel::alpha::<false>),
        (0x801c_6b78, 2) => (0x1973_78a3_d715_5941, channel::paired),
        (0x801c_6b80, 5) => (0x8606_17de_3c49_c8a5, channel::alpha::<true>),
        (0x801c_6ba0, 2) => (0x9ea7_4c1b_e607_2340, texture::format),
        (0x801c_6ba8, 6) => (0x0821_ca2a_7970_d198, texture::lookup),
        (0x801c_6bcc, 3) => (0xae3d_04c6_686e_1417, texture::tile::<3>),
        (0x801c_6bd8, 3) => (0xb8dd_5ecc_ed8e_fec8, texture::tile::<2>),
        (0x801c_6bec, 2) => (0xe4c0_d3ef_b61c_d943, texture::wide::<true>),
        (0x801c_6bf4, 2) => (0x8635_5ab5_7b5d_763e, texture::wide::<false>),
        (0x801c_6bfc, 2) => (0xbb73_b131_a4bb_7b9c, texture::double),
        (0x801c_6c04, 3) => (0x69ff_1df7_debf_5657, texture::levels::<true>),
        (0x801c_6c08, 2) => (0x7962_8308_c4a2_8f8a, texture::levels::<false>),
        (0x801c_6c90, 13) => (0xa2f5_aaeb_6996_5cd5, texture::size),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn state(c: &Cpu, m: &Mem) -> Option<u32> {
    word(m, c.gpr[2].wrapping_sub(0x4ef8))
}

fn equal<const R: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}

fn bp(m: &mut Mem, value: u32) {
    m.write_u8(FIFO, 97).unwrap();
    m.write_u32(FIFO, value).unwrap();
}

fn available(c: &Cpu) -> Option<()> {
    (c.msr & (guest_cpu::MSR_FP | guest_cpu::MSR_FP_FORCE) != 0).then_some(())
}

fn single(bits: u32) -> [f64; 2] {
    [f64::from_bits(fp::single_to_double(bits)); 2]
}

fn constant(c: &Cpu, m: &Mem, offset: u32) -> Option<[f64; 2]> {
    Some(single(word(m, c.gpr[2].wrapping_sub(offset))?))
}

fn carry(c: &mut Cpu, set: bool) {
    c.xer = (c.xer & !XER_CA) | if set { XER_CA } else { 0 };
}

fn shift(value: u32, count: u32) -> u32 {
    value.checked_shl(count & 63).unwrap_or(0)
}
