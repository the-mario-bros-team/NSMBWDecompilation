//! Checked E1 graphics setup, display lists and transform commands.
use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, store, word, Cpu, Mem, Native};
use guest_cpu::fp;

mod list;
mod matrix;
mod metric;
mod setup;
mod sphere;
#[cfg(test)]
mod tests;
mod viewport;

const FIFO: u32 = 0xcc00_8000;
const DEVICE: u32 = FIFO + 0x8000;
const DIRTY: u32 = 0x5fc;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_19f0, 9) => (0x75e0_ce1b_a839_d21c, setup::begin),
        (0x801c_1a14, 3) => (0x5028_ea4c_6788_4019, setup::mip),
        (0x801c_1a20, 8) => (0xcc3f_50d1_79a5_3a20, setup::region),
        (0x801c_1a40, 2) => (0x5df8_98d4_d360_a9d8, setup::format),
        (0x801c_1a8c, 2) => (0x38db_b906_254f_a115, setup::level),
        (0x801c_1aa8, 11) => (0x7093_43a0_b3a3_7f7c, setup::address),
        (0x801c_1c80, 32) => (0x7069_0535_9df4_9392, setup::revision::<true>),
        (0x801c_1c98, 32) => (0xe538_c3e5_02e8_2702, setup::revision::<false>),
        (0x801c_1d00, 24) => (0x74b6_7567_6049_1199, setup::advance::<true>),
        (0x801c_1d18, 18) => (0xacc6_24e1_6ebb_c419, setup::advance::<false>),
        (0x801c_1d60, 20) => (0x8418_74e6_2027_75bf, setup::commit),
        (0x801c_90a0, 31) => (0xd602_6355_e640_1bc8, sphere::begin),
        (0x801c_911c, 20) => (0xed84_442b_f2a5_4368, sphere::steps),
        (0x801c_916c, 3) => (0x9062_bc7d_4b49_841e, sphere::descriptors::<false>),
        (0x801c_9178, 4) => (0x4eba_c8c2_88de_fdb4, sphere::formats::<false>),
        (0x801c_918c, 3) => (0xc3f1_4633_060c_ec2a, sphere::attribute::<9>),
        (0x801c_9198, 3) => (0x39bc_20d9_15ce_f1e3, sphere::attribute::<10>),
        (0x801c_91a4, 6) => (0x2cb0_dd16_1bb3_2fdf, sphere::layout::<9>),
        (0x801c_91bc, 6) => (0x89df_1447_cd5a_d579, sphere::layout::<10>),
        (0x801c_91d4, 3) => (0x1c6a_ef5e_4210_173d, sphere::texture),
        (0x801c_91e0, 3) => (0x33a6_142e_2451_d461, sphere::attribute::<13>),
        (0x801c_91ec, 6) => (0x626e_f2c7_e1ec_3023, sphere::layout::<13>),
        (0x801c_9204, 7) => (0x2b88_90d3_62a2_a5bc, sphere::limits),
        (0x801c_9220, 8) => (0xf65c_fbc7_830c_2dd2, sphere::latitude),
        (0x801c_9240, 4) => (0x944d_ce3d_35a7_98a5, sphere::angle::<23, 21>),
        (0x801c_9250, 4) => (0x7210_4ab0_0759_52d2, sphere::angle::<22, 20>),
        (0x801c_9260, 4) => (0x3811_97d3_d75c_a69a, sphere::angle::<21, 21>),
        (0x801c_9270, 6) => (0x0976_85d4_a378_c51b, sphere::strip),
        (0x801c_9288, 5) => (0x2897_00c2_dcfa_c614, sphere::normals),
        (0x801c_929c, 7) => (0x6e63_c67e_f13e_7f41, sphere::longitude),
        (0x801c_92b8, 3) => (0x6bb0_d333_b9e2_93dc, sphere::sine),
        (0x801c_92c4, 13) => (0x3e98_ed1c_de29_4d0a, sphere::first),
        (0x801c_92f8, 31) => (0xf07f_176a_d228_21d6, sphere::coords::<true>),
        (0x801c_9374, 21) => (0x016b_0473_79e0_c8ac, sphere::coords::<false>),
        (0x801c_93c0, 2) => (0x718e_9f74_235b_3d6d, sphere::column),
        (0x801c_93c8, 3) => (0x0de3_b282_94cf_7b5a, sphere::row::<true>),
        (0x801c_93cc, 2) => (0x474b_379c_93a0_4a2a, sphere::row::<false>),
        (0x801c_93d4, 3) => (0x9046_f47d_4b31_688e, sphere::descriptors::<true>),
        (0x801c_93e0, 4) => (0x4e5e_b0c2_8890_763f, sphere::formats::<true>),
        (0x801c_93f0, 28) => (0x2e12_9125_82e2_b8a6, sphere::restore),
        (0x801c_9460, 4) => (0x00c9_6259_ea0b_a142, finish::<272>),
        (0x801c_9470, 5) => (0x3172_420b_8b3d_c644, enter::<32, 0x802d_cd74>),
        (0x801c_9484, 9) => (0x0a33_c9eb_43bf_2b90, list::begin),
        (0x801c_94ac, 3) => (0x5acc_ee87_e046_f56e, list::save_check),
        (0x801c_94b8, 4) => (0xb4d2_5eee_dedf_949d, list::save),
        (0x801c_94c8, 12) => (0x9872_b4e0_0953_ad79, list::record),
        (0x801c_94f8, 2) => (
            0x79df_92e1_c299_de88,
            list::switch::<31, 0x680, 0x801c_3440>,
        ),
        (0x801c_9500, 2) => (0x715d_0490_06fd_94b4, list::switch::<31, 0, 0x801c_2e70>),
        (0x801c_950c, 2) => (0x2f03_3726_ee7f_48bf, leave::<32, 0x802d_cdc0>),
        (0x801c_9514, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801c_9530, 5) => (0x3171_fe0b_8b3d_52b8, enter::<32, 0x802d_cd70>),
        (0x801c_9544, 3) => (0x9ffb_0bcf_49cf_3410, list::end),
        (0x801c_9550, 2) => (0x734f_2098_4172_dbb4, list::switch::<30, 0, 0x801c_3440>),
        (0x801c_9558, 2) => (0x734b_4c98_416f_3da1, list::switch::<30, 0, 0x801c_34e0>),
        (0x801c_9560, 3) => (0x24cb_61a7_8dfd_0803, list::restore_fifo),
        (0x801c_956c, 4) => (0x46e2_f1cd_0be6_d043, list::restore_check),
        (0x801c_9580, 7) => (0xa279_8a1e_0908_d769, list::restore),
        (0x801c_959c, 3) => (0xa4dc_e41d_b8e9_0eb6, list::restore_flags),
        (0x801c_95a8, 4) => (0x798f_3339_2e36_84ad, list::close),
        (0x801c_95b8, 2) => (0x734b_bc98_416f_fbf1, list::switch::<30, 0, 0x801c_34d0>),
        (0x801c_95c8, 2) => (0x2ee4_ff26_ee65_ec08, leave::<32, 0x802d_cdbc>),
        (0x801c_95d0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801c_97f0, 17) => (0x3d96_a507_3f4b_10cb, matrix::send_projection),
        (0x801c_9840, 12) => (0xc2d9_8c73_44cd_90f1, matrix::projection),
        (0x801c_9870, 5) => (0xd4fb_30ea_54d8_ae2d, matrix::orthographic),
        (0x801c_9894, 4) => (0x4f34_accf_4322_0e1b, matrix::dirty),
        (0x801c_98b0, 4) => (0x19fa_fbee_642b_98dd, matrix::vector_type),
        (0x801c_98c8, 13) => (0xb1c4_20ea_0b60_8cd6, matrix::vector),
        (0x801c_9940, 20) => (0xbbe4_896d_8899_1440, matrix::upload::<false>),
        (0x801c_99c0, 22) => (0x75a1_c0c2_00c4_035e, matrix::upload::<true>),
        (0x801c_9a60, 8) => (0x8ccf_5d9b_0d4e_e244, matrix::current),
        (0x801c_9a80, 2) => (0xe450_f1ae_d692_494c, matrix::bank),
        (0x801c_9a88, 4) => (0xbfeb_aef6_bb59_8bf1, matrix::post),
        (0x801c_9a98, 3) => (0xec64_e367_8441_09f0, matrix::shape::<true>),
        (0x801c_9a9c, 2) => (0x3d45_04e6_5d7a_75a3, matrix::shape::<false>),
        (0x801c_9aac, 10) => (0x6624_2244_0f01_cdd2, matrix::header),
        (0x801c_9ad4, 14) => (0x5e9c_36ff_5db4_4307, matrix::payload),
        (0x801c_9b40, 32) => (0x43dd_b08a_6964_fc41, viewport::begin),
        (0x801c_9bc0, 4) => (0x5fbc_7d5e_50e2_aa07, viewport::end),
        (0x801c_9c10, 11) => (0x2533_0d52_9f9d_1920, viewport::set),
        (0x801c_9c60, 26) => (0x44ed_7686_d1f6_1e7a, viewport::scissor),
        (0x801c_9d20, 15) => (0x734b_365e_2c20_c443, viewport::offset),
        (0x801c_9d60, 10) => (0x4521_6ec0_e908_b99f, viewport::clip),
        (0x801c_9d90, 2) => (0x8835_f282_746e_a007, viewport::bank),
        (0x801c_9d98, 15) => (0xc3ae_c393_18a9_9f7d, viewport::index::<false>),
        (0x801c_9dd4, 17) => (0xc72f_7d49_dc8b_c62b, viewport::index::<true>),
        (0x801c_9e0c, 3) => (0x2e1f_82f7_9fa8_4b20, viewport::marker),
        (0x801c_9e20, 5) => (0xb3a3_bf9f_ac9e_9048, metric::first),
        (0x801c_9e34, 2) => (0x1ffc_0634_435e_2986, metric::range),
        (0x801c_9e50, 8) => (0x1325_a2fe_b13d_0b25, metric::reset_first),
        (0x801c_9e9c, 3) => (0xf5ee_b907_8c52_9e0e, metric::second),
        (0x801c_9ec8, 6) => (0x45dd_c494_8c7a_c2d6, metric::reset_second),
        (0x801c_9f18, 3) => (0x8de0_4465_f35c_d106, metric::set::<true>),
        (0x801c_a33c, 3) => (0xf92b_a285_4e6e_433c, metric::set::<false>),
        (0x801c_a630, 3) => (0x59d0_3e25_190d_653e, metric::marker),
        (0x801c_a640, 4) => (0xa5b7_80dd_327c_8e1f, metric::clear),

        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn state(c: &Cpu, m: &Mem) -> Option<u32> {
    word(m, c.gpr[2].wrapping_sub(0x4ef8))
}
fn port(m: &Mem, base: u32, size: usize) -> Option<u32> {
    let addr = base.wrapping_sub(0x8000);
    if addr != FIFO {
        m.ram(addr, size)?;
    }
    Some(addr)
}
fn xf(m: &mut Mem, header: u32) {
    m.write_u8(FIFO, 16).unwrap();
    m.write_u32(FIFO, header).unwrap();
}
fn bp(m: &mut Mem, value: u32) {
    m.write_u8(FIFO, 97).unwrap();
    m.write_u32(FIFO, value).unwrap();
}
pub(super) fn available(c: &Cpu) -> Option<()> {
    (c.msr & (guest_cpu::MSR_FP | guest_cpu::MSR_FP_FORCE) != 0).then_some(())
}
pub(super) fn paired(c: &Cpu, load: bool, save: bool) -> Option<()> {
    available(c)?;
    let format = c.gqr(0);
    // Integer quantization changes the field size and scale.
    ((!load || ((format >> 16) & 7) < 4) && (!save || format & 7 < 4)).then_some(())
}
pub(super) fn single(bits: u32) -> f64 {
    f64::from_bits(fp::single_to_double(bits))
}
pub(super) fn double(m: &Mem, addr: u32) -> Option<f64> {
    Some(f64::from_be_bytes(m.ram(addr, 8)?.try_into().ok()?))
}
pub(super) fn emit(m: &mut Mem, addr: u32, v: f64) {
    m.write_u32(addr, fp::double_to_single(v.to_bits()))
        .unwrap();
}
fn product(a: f64, b: f64) -> f64 {
    fp::round_single(a * fp::force25(b))
}
fn mark(m: &mut Mem, addr: u32, bits: u32) -> u32 {
    let flags = word(m, addr).unwrap() | bits;
    m.write_u32(addr, flags).unwrap();
    flags
}
