//! Checked E1 texture environment, fog and pixel registers.
use super::wpad::call;
use super::{after_store, branch, compare, pop, push, store, word, Cpu, Mem, Native};
use guest_cpu::{fp, XER_CA};

mod blend;
mod color;
mod fog;
mod order;
mod pixel;
#[cfg(test)]
mod tests;

const FIFO: u32 = 0xcc00_8000;
const DEVICE: u32 = FIFO + 0x8000;
const DIRTY: u32 = 0x5fc;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_81f0, 12) => (0xb7e6_6f23_cab9_fcd5, blend::mask::<true>),
        (0x801c_8220, 9) => (0x6834_e4a8_22c2_0a33, blend::mask::<false>),
        (0x801c_8250, 4) => (0xddc5_3c5d_dfb1_a12d, blend::preset),
        (0x801c_8260, 6) => (0x7e67_de2b_dc12_9769, blend::tables),
        (0x801c_828c, 22) => (0x66ac_a825_aac6_a5d2, blend::apply),
        (0x801c_82f0, 16) => (0xdba9_c3e5_51de_1057, blend::inputs::<false>),
        (0x801c_8330, 16) => (0xc907_c7a4_6ec1_51a4, blend::inputs::<true>),
        (0x801c_8370, 7) => (0xc967_9754_0b31_7e7e, blend::operation::<0x180>),
        (0x801c_838c, 3) => (0x19cf_b3a8_0513_a138, blend::bias),
        (0x801c_83a0, 10) => (0x6fe1_14ca_a6cf_427f, blend::output::<0x180>),
        (0x801c_83d0, 7) => (0x926d_138f_1a1c_0fbe, blend::operation::<0x1c0>),
        (0x801c_83ec, 3) => (0x19cf_b3a8_0513_a138, blend::bias),
        (0x801c_8400, 10) => (0x9d2e_b02f_75e9_543f, blend::output::<0x1c0>),
        (0x801c_8430, 24) => (0xd274_b959_a0f7_26f3, color::set::<false>),
        (0x801c_8500, 23) => (0xd703_5179_f43d_9ac9, color::set::<true>),
        (0x801c_8560, 5) => (0x08ed_e510_5921_b7dc, color::pair),
        (0x801c_8574, 4) => (0xfedb_e043_22e0_8028, color::odd::<14>),
        (0x801c_8584, 11) => (0x7140_95a0_9957_bd0a, color::publish::<4>),
        (0x801c_8590, 8) => (0x5ac9_5e79_74b2_d2a9, color::publish::<0>),
        (0x801c_85b0, 5) => (0x08ed_e510_5921_b7dc, color::pair),
        (0x801c_85c4, 4) => (0xf53f_efc0_b5be_4fef, color::odd::<19>),
        (0x801c_85d4, 11) => (0x889a_f2ee_8f7e_de4d, color::publish::<9>),
        (0x801c_85e0, 8) => (0x5ac9_5e79_74b2_d2a9, color::publish::<0>),
        (0x801c_8600, 15) => (0x897c_4bc5_3b7e_1453, color::swap),
        (0x801c_8640, 31) => (0x8337_b8f5_7380_3a13, color::table),
        (0x801c_86c0, 14) => (0x8b6b_062c_3ae7_120e, color::alpha),
        (0x801c_8700, 6) => (0x179b_1a0d_4f27_9f1b, color::depth),
        (0x801c_8718, 2) => (0x3ac4_e676_e53d_23af, equal::<4, 19, 0x801c_8734>),
        (0x801c_8720, 2) => (0xd4c2_f4e6_c0e3_8694, equal::<4, 22, 0x801c_873c>),
        (0x801c_872c, 2) => (0x05fe_8c04_b5e6_9b3d, color::size::<0>),
        (0x801c_873c, 2) => (0xec4b_9635_1ea3_aab7, color::size::<2>),
        (0x801c_8748, 15) => (0x36ee_bb61_54e4_a4a4, color::submit),
        (0x801c_8790, 16) => (0x83b3_1cef_cd86_4399, order::start),
        (0x801c_87d0, 7) => (0xe4cc_4702_5d97_4ca2, order::disable),
        (0x801c_87ec, 7) => (0x17ba_2967_347e_4a50, order::enable),
        (0x801c_8800, 2) => (0xdb9f_e111_111c_5a88, order::parity),
        (0x801c_8808, 6) => (0xe827_04d3_c097_4708, order::input::<12>),
        (0x801c_8820, 2) => (0x56ff_3f93_3f35_61bc, order::no_channel),
        (0x801c_8828, 9) => (0x9290_74bb_2d32_ea37, order::channel::<19, true>),
        (0x801c_8838, 5) => (0xda45_8eae_735a_33ef, order::channel::<19, false>),
        (0x801c_884c, 2) => (0xa33c_26b8_23cb_8183, order::disabled),
        (0x801c_8854, 4) => (0x2509_6f70_dc6f_0fce, order::odd::<true>),
        (0x801c_8858, 3) => (0x5dfb_c2db_b6ef_c0b1, order::odd::<false>),
        (0x801c_8864, 6) => (0xfbd7_1eea_ca30_9ba6, order::input::<0>),
        (0x801c_887c, 2) => (0x56ff_3f93_3f35_61bc, order::no_channel),
        (0x801c_8884, 9) => (0xb6b7_6ca9_6f87_17d0, order::channel::<7, true>),
        (0x801c_8894, 5) => (0x8d80_8728_f00c_c9b8, order::channel::<7, false>),
        (0x801c_88a8, 2) => (0xa33c_26b8_23cb_8183, order::disabled),
        (0x801c_88b0, 15) => (0xf751_7e67_28d6_0900, order::publish::<2>),
        (0x801c_88b4, 14) => (0xcecf_6fbc_d001_31e3, order::publish::<1>),
        (0x801c_88bc, 12) => (0xe5c9_adc0_8865_44d2, order::publish::<0>),
        (0x801c_88f0, 9) => (0xa7ea_3b69_bcba_76a4, order::count),
        (0x801c_8920, 13) => (0x5e4e_6196_8322_3019, fog::begin),
        (0x801c_899c, 2) => (0x3283_c633_2962_4efe, fog::planes),
        (0x801c_89a4, 2) => (0xbfae_59c9_cd86_270d, fog::range),
        (0x801c_89ac, 4) => (0xc585_0a0b_49b3_924e, fog::defaults),
        (0x801c_89bc, 11) => (0xa3f5_02ed_59a8_37d9, fog::perspective),
        (0x801c_89d8, 4) => (0x2b4b_2c82_7c32_1b9a, fog::constants),
        (0x801c_89e8, 4) => (0xf459_2cbd_f9b9_b8fe, fog::normalize::<true>),
        (0x801c_89f0, 2) => (0xc80b_ea36_2156_4574, fog::normalize::<false>),
        (0x801c_89f8, 4) => (0x21cd_2bab_08fa_9cd6, fog::limits),
        (0x801c_8a10, 4) => (0xaea4_bcc4_d8c3_5a8a, fog::condition),
        (0x801c_8a20, 2) => (0xbd56_c336_1ab1_182f, fog::less),
        (0x801c_8a28, 15) => (0xd274_4c8c_900f_96bd, fog::scale),
        (0x801c_8a64, 32) => (0x8d28_fb02_95bf_ed7b, fog::submit),
        (0x801c_8ae4, 26) => (0x8304_3899_0c65_6fb2, fog::finish_frame),
        (0x801c_8cb0, 2) => (0xd772_ccb6_4e46_93cf, equal::<3, 0, 0x801c_8d88>),
        (0x801c_8d88, 14) => (0xefa4_28bc_1a07_6f68, fog::adjust),
        (0x801c_8dc0, 20) => (0x1df9_bddb_7df4_02e8, pixel::blend),
        (0x801c_8e10, 11) => (0xe680_75c0_6312_c59a, pixel::flag::<3>),
        (0x801c_8e40, 11) => (0x9496_7feb_ba4d_5ec1, pixel::flag::<4>),
        (0x801c_8e70, 13) => (0xfc19_e58e_fe1e_f627, pixel::depth),
        (0x801c_8eb0, 12) => (0x60c7_f2e0_61d2_afa6, pixel::flag::<6>),
        (0x801c_8ee0, 12) => (0x31b2_4f42_a63c_eef2, pixel::format),
        (0x801c_8f10, 16) => (0xed01_26ac_5a3f_aa77, pixel::apply::<true>),
        (0x801c_8f44, 3) => (0xef49_f981_48a6_2f77, pixel::apply::<false>),
        (0x801c_8f7c, 3) => (0xf05d_a859_554e_b7fa, pixel::finish_format),
        (0x801c_8f90, 11) => (0xd1b7_da61_5c40_89fc, pixel::flag::<2>),
        (0x801c_8fc0, 12) => (0x962c_4475_b135_5098, pixel::alpha),
        (0x801c_8ff0, 13) => (0xc21f_79dc_aa9f_df91, pixel::mask),
        (0x801c_9030, 17) => (0x09e1_31fc_2609_fef5, pixel::field),
        (0x801c_9074, 4) => (0xfc3f_92a4_0d4d_5f29, pixel::field_mode),
        (0x801c_9084, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),

        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn slot(c: &Cpu) -> u32 {
    c.gpr[2].wrapping_sub(0x4ef8)
}
fn state(c: &Cpu, m: &Mem) -> Option<u32> {
    word(m, slot(c))
}

// Check the final halfword store before any irreversible FIFO command.
struct Marker(u32);
impl Marker {
    fn checked(m: &Mem, gx: u32) -> Option<Self> {
        let address = gx.wrapping_add(2);
        m.ram(address, 2)?;
        Some(Self(address))
    }
    fn clear(self, m: &mut Mem) {
        m.write_u16(self.0, 0).unwrap();
    }
}
fn bp(m: &mut Mem, v: u32) {
    m.write_u8(FIFO, 97).unwrap();
    m.write_u32(FIFO, v).unwrap();
}
fn replace(old: u32, mask: u32, value: u32) -> u32 {
    (old & !mask) | (value & mask)
}
fn port(m: &Mem, base: u32) -> Option<u32> {
    let addr = base.wrapping_sub(0x8000);
    if addr != FIFO {
        m.ram(addr, 4)?;
    }
    Some(addr)
}
fn equal<const R: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}
