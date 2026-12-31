//! E1 texture objects, texture memory regions and indirect coordinate setup.
use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{after_store, branch, byte, pop, push, put, store, word, Cpu, Mem, Native};
use guest_cpu::fp;

mod cache;
mod coords;
mod indirect;
mod load;
mod lod;
mod object;
#[cfg(test)]
mod tests;

const FIFO: u32 = 0xcc00_8000;
const DEVICE: u32 = FIFO + 0x8000;
const DIRTY: u32 = 0x5fc;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_6d90, 5) => (0x0f01_e513_9f5f_eb3f, enter::<64, 0x802d_cd68>),
        (0x801c_6da4, 11) => (0xd698_a4fc_0f10_f845, object::begin),
        (0x801c_6dd0, 7) => (0x5ab7_af58_7cf9_b7ec, object::wrap),
        (0x801c_6e78, 17) => (0x0ae2_63df_f319_444f, object::image),
        (0x801c_6ebc, 6) => (0x4073_e241_dd48_8e8a, object::lookup),
        (0x801c_6efc, 5) => (0x3ae5_9849_3d67_bb68, object::tile::<2>),
        (0x801c_6f10, 5) => (0xd91d_e02a_d38f_7f17, object::tile::<3>),
        (0x801c_6f48, 17) => (0xa9fe_aed9_2569_7b8a, object::finish_image),
        (0x801c_6f8c, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x801c_6ff0, 4) => (0x1921_0de8_1f64_75d7, lod::begin),
        (0x801c_7008, 3) => (0x58cf_e87d_1864_0369, lod::limit),
        (0x801c_701c, 23) => (0xd30b_d380_5561_ba98, lod::bias),
        (0x801c_7080, 3) => (0x9bff_e119_6a2b_430e, lod::upper::<1, 0x801c_7090>),
        (0x801c_7090, 8) => (0xa6af_182c_783b_d5e6, lod::minimum),
        (0x801c_70b8, 3) => (0x06d6_547f_667e_57a3, lod::upper::<2, 0x801c_70c8>),
        (0x801c_70c8, 11) => (0xd2d2_9319_3e05_50cd, lod::maximum),
        (0x801c_7220, 2) => (0x41ad_e383_fa97_f0d6, object::format),
        (0x801c_7250, 3) => (0xd7f3_e6bf_8762_9f8b, object::mipmap),
        (0x801c_7350, 32) => (0xc7d0_3838_8cbf_f01d, load::begin),
        (0x801c_73d0, 24) => (0xbfc5_b620_a9fe_8430, load::publish),
        (0x801c_7464, 20) => (0x3bc9_211d_8a22_c79f, load::finish_load),
        (0x801c_74c0, 11) => (0x610c_7f24_d647_43c7, load::callback),
        (0x801c_74ec, 4) => (0x4ba1_1186_f152_668f, load::preloaded),
        (0x801c_74fc, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801c_75f0, 2) => (0x74c4_0e2e_2020_48d0, equal::<6, 0, 0x801c_760c>),
        (0x801c_75f8, 2) => (0xfbe5_873a_821b_f50f, equal::<6, 1, 0x801c_7614>),
        (0x801c_760c, 2) => (0xde04_4b57_0cc3_4dec, cache::size::<3, 0x801c_7620>),
        (0x801c_7614, 2) => (0xd3ff_7c01_7495_c3d1, cache::size::<4, 0x801c_7620>),
        (0x801c_7620, 7) => (0x54fa_c21d_f9ef_de22, cache::even),
        (0x801c_763c, 2) => (0x12cd_b7d8_4b74_86f5, equal::<8, 1, 0x801c_7660>),
        (0x801c_7644, 2) => (0xa62d_8c71_f33b_6044, equal::<8, 2, 0x801c_7668>),
        (0x801c_764c, 2) => (0x2d4f_057e_5537_0c83, equal::<8, 3, 0x801c_7670>),
        (0x801c_7658, 2) => (0xde04_5357_0cc3_5b84, cache::size::<3, 0x801c_7674>),
        (0x801c_7660, 2) => (0xd3ff_8401_7495_d169, cache::size::<4, 0x801c_7674>),
        (0x801c_7670, 10) => (0x170b_ecf6_e2ee_ef90, cache::odd::<true>),
        (0x801c_7674, 9) => (0xeb8b_b8e2_e122_8ad8, cache::odd::<false>),
        (0x801c_76a0, 8) => (0x9e44_7d20_233d_e8df, cache::palette),
        (0x801c_76c0, 4) => (0x2ec8_ecf8_c601_3212, cache::begin),
        (0x801c_76d0, 10) => (0x0559_11b9_349f_dbf6, cache::invalidate),
        (0x801c_76f8, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801c_7710, 5) => (0x66b6_e614_0d3a_0e37, cache::callback::<0x518>),
        (0x801c_7730, 5) => (0xa891_4aaa_868b_d647, cache::callback::<0x51c>),
        (0x801c_7750, 10) => (0x7b66_51fa_ca8d_d715, coords::manual),
        (0x801c_77d0, 14) => (0x3cb8_4163_ce7f_644c, coords::bias),
        (0x801c_7840, 32) => (0xb02f_8e5e_0115_fec9, coords::setup),
        (0x801c_78c0, 4) => (0x0cd5_bb90_0c29_1549, coords::finish_setup),
        (0x801c_78d0, 5) => (0xc763_f406_e2ab_5ed8, enter::<48, 0x802d_cd64>),
        (0x801c_78e4, 4) => (0x67a2_875f_622c_41bc, coords::mask),
        (0x801c_78f4, 7) => (0xf24d_36d5_433b_a0e3, coords::counts),
        (0x801c_7990, 2) => (0xe8ec_9e01_051c_6027, coords::indirect),
        (0x801c_7998, 6) => (0x41b7_1e6c_e8a4_11cc, coords::begin),
        (0x801c_79b0, 5) => (0xd740_8010_9e86_76d2, coords::stage),
        (0x801c_79d0, 4) => (0xb61f_ebc7_6082_4679, coords::index),
        (0x801c_79e0, 4) => (0x91d8_110c_a1c2_97b4, coords::skip::<false>),
        (0x801c_79f0, 4) => (0x89ec_4820_cc71_d94e, coords::skip::<true>),
        (0x801c_7a00, 3) => (0xab19_43c4_ccfb_9863, coords::apply),
        (0x801c_7a0c, 4) => (0x51ec_7c56_df5b_b1d9, coords::next::<true>),
        (0x801c_7a14, 2) => (0x88ee_c8eb_c188_1bfe, coords::next::<false>),
        (0x801c_7a1c, 2) => (0x7688_a8aa_d157_06fc, leave::<48, 0x802d_cdb0>),
        (0x801c_7a24, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801c_7a40, 5) => (0x9c39_521c_7633_9ef1, cache::frame),
        (0x801c_7a60, 32) => (0xa5a4_ca79_d951_c099, cache::first),
        (0x801c_7ae0, 32) => (0xb336_df6f_a712_90bb, cache::middle),
        (0x801c_7b60, 3) => (0x1a9d_5889_48c1_f04f, cache::last),
        (0x801c_7d80, 4) => (0xd321_2bec_b63b_c618, cache::restore),
        (0x801c_7d90, 26) => (0x60e2_e39f_65b5_63cd, indirect::stage),
        (0x801c_7e00, 4) => (0x9dd0_828e_1a3e_0dd5, indirect::begin),
        (0x801c_7e3c, 32) => (0xaef2_31ef_ffaa_27e7, indirect::convert),
        (0x801c_7ebc, 32) => (0x518d_525b_45c9_3eac, indirect::publish),
        (0x801c_7f40, 2) => (0xd772_d8b6_4e46_a833, equal::<3, 0, 0x801c_7f64>),
        (0x801c_7f48, 2) => (0xa6d6_33a5_044c_0630, equal::<3, 1, 0x801c_7f98>),
        (0x801c_7f50, 2) => (0x1620_5ee0_41a6_eb2d, equal::<3, 2, 0x801c_7fcc>),
        (0x801c_7f58, 2) => (0xe02f_9a25_2d68_9632, equal::<3, 3, 0x801c_8000>),
        (0x801c_7f64, 13) => (0x7d8e_3bd5_6da4_4aa7, indirect::scale::<0>),
        (0x801c_7f98, 13) => (0xd357_897c_4281_2417, indirect::scale::<1>),
        (0x801c_7fcc, 13) => (0xbad3_0be5_820c_f33e, indirect::scale::<2>),
        (0x801c_8000, 16) => (0x2ab4_4f60_83f2_5898, indirect::scale::<3>),
        (0x801c_8030, 4) => (0xf110_2332_0806_beaf, indirect::finish_scale),
        (0x801c_8110, 8) => (0x42ce_ce68_3c9a_ba3f, indirect::count),
        (0x801c_8130, 14) => (0xed28_0d55_65b2_c63a, indirect::direct),
        (0x801c_8168, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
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

fn equal<const R: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}

fn port(m: &Mem, base: u32) -> Option<u32> {
    let addr = base.wrapping_sub(0x8000);
    if addr != FIFO {
        m.ram(addr, 4)?;
    }
    Some(addr)
}

fn send(m: &mut Mem, addr: u32, cmd: u32, value: u32) {
    m.write_u8(addr, cmd as u8).unwrap();
    m.write_u32(addr, value).unwrap();
}

fn bp(m: &mut Mem, value: u32) {
    send(m, FIFO, 97, value)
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

fn product(scale: f64, value: f64) -> f64 {
    fp::round_single(scale * fp::force25(value))
}

fn shift(value: u32, count: u32) -> u32 {
    value.checked_shl(count & 63).unwrap_or(0)
}

fn tag(word: u32, id: u32) -> u32 {
    (word & 0xff_ffff) | (id << 24)
}
