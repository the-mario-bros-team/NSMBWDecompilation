//! E1 HID configuration and data callbacks. Each lookup step returns to dispatch.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, word, Cpu, Mem, Native};
mod config;
pub(super) mod native;
mod packet;
#[cfg(test)]
mod tests;

pub(super) const POOL: u32 = 0x803d_4838;
pub(super) const STRIDE: u32 = 52;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8021_1260, 21) => (0xf807_bb8a_946d_9737, config::indication),
        (0x8021_12b4, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_12c0, 3) => (0xebe6_f86c_d773_a1ab, matches_id::<3, 4, 20, 0x8021_13a0>),
        (0x8021_12cc, 3) => (0x2dfe_6228_fc51_b651, matches_id::<3, 4, 22, 0x8021_13a0>),
        (0x8021_12d8, 7) => (0x01fe_4af0_b02e_bd3c, next::<31, 5, 4>),
        (0x8021_12f4, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_1300, 3) => (0xebe7_386c_d774_0e6b, matches_id::<3, 4, 20, 0x8021_13a0>),
        (0x8021_130c, 3) => (0x2dfe_2228_fc51_4991, matches_id::<3, 4, 22, 0x8021_13a0>),
        (0x8021_1318, 7) => (0x01fe_4af0_b02e_bd3c, next::<31, 5, 4>),
        (0x8021_1334, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_1340, 3) => (0xebe7_786c_d774_7b2b, matches_id::<3, 4, 20, 0x8021_13a0>),
        (0x8021_134c, 3) => (0x2dfd_e228_fc50_dcd1, matches_id::<3, 4, 22, 0x8021_13a0>),
        (0x8021_1358, 7) => (0x01fe_4af0_b02e_bd3c, next::<31, 5, 4>),
        (0x8021_1374, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_1380, 3) => (0xebe7_b86c_d774_e7eb, matches_id::<3, 4, 20, 0x8021_13a0>),
        (0x8021_138c, 3) => (0x2dfd_a228_fc50_7011, matches_id::<3, 4, 22, 0x8021_13a0>),
        (0x8021_13a0, 3) => (0x0cb1_8590_d513_623d, exhausted::<31>),
        (0x8021_13ac, 7) => (0xebc3_a57c_f95b_32ea, locate::<30, 0x8021_13f8>),
        (0x8021_13f8, 5) => (0x9997_7b47_2d4f_7510, config::trace),
        (0x8021_1424, 3) => (0x86d3_4490_4671_236f, config::has_size),
        (0x8021_1430, 3) => (0x3904_f233_f329_3873, config::size),
        (0x8021_1448, 8) => (0x1d25_2f75_cb8b_6fa4, config::respond),
        (0x8021_1468, 3) => (0x8a2f_e1a0_b877_dab9, config::control::<28, 30>),
        (0x8021_1474, 4) => (0x8da8_2340_73e7_7107, config::mark::<30, 2>),
        (0x8021_1484, 7) => (0x0091_ba5d_d91d_ff2a, config::ready::<30, 8>),
        (0x8021_1490, 4) => (0x1a20_eb72_6cb1_6122, config::ready::<30, 0>),
        (0x8021_14e8, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x8021_1508, 5) => (0x7e84_3d0b_26bc_57f3, enter::<32, 0x802d_cd74>),
        (0x8021_151c, 10) => (0xd025_03c8_e782_a945, config::confirmation),
        (0x8021_155c, 11) => (0x6ab6_76ee_248d_84ae, config::start),
        (0x8021_1588, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_1594, 3) => (0x6b40_3e31_9be6_71f3, matches_id::<27, 4, 20, 0x8021_1674>),
        (0x8021_15a0, 3) => (0x04c6_3d2c_6874_9f19, matches_id::<27, 4, 22, 0x8021_1674>),
        (0x8021_15ac, 7) => (0x2d98_8ee6_267c_bbd3, next::<30, 3, 4>),
        (0x8021_15c8, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_15d4, 3) => (0x6b3f_fe31_9be6_0533, matches_id::<27, 4, 20, 0x8021_1674>),
        (0x8021_15e0, 3) => (0x04c6_7d2c_6875_0bd9, matches_id::<27, 4, 22, 0x8021_1674>),
        (0x8021_15ec, 7) => (0x2d98_8ee6_267c_bbd3, next::<30, 3, 4>),
        (0x8021_1608, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_1614, 3) => (0x6b3f_be31_9be5_9873, matches_id::<27, 4, 20, 0x8021_1674>),
        (0x8021_1620, 3) => (0x04c6_bd2c_6875_7899, matches_id::<27, 4, 22, 0x8021_1674>),
        (0x8021_162c, 7) => (0x2d98_8ee6_267c_bbd3, next::<30, 3, 4>),
        (0x8021_1648, 3) => (0x2e8a_7d75_9af0_2d4e, state::<4>),
        (0x8021_1654, 3) => (0x6b3f_7e31_9be5_2bb3, matches_id::<27, 4, 20, 0x8021_1674>),
        (0x8021_1660, 3) => (0x04c6_fd2c_6875_e559, matches_id::<27, 4, 22, 0x8021_1674>),
        (0x8021_1674, 3) => (0xe692_5de7_6823_939d, exhausted::<30>),
        (0x8021_1680, 7) => (0x938f_bac7_49a8_82d6, locate::<29, 0x8021_16c8>),
        (0x8021_16c8, 3) => (0x5546_3508_4940_2bde, config::result),
        (0x8021_177c, 3) => (0xe4f0_de24_6100_996d, config::control::<27, 29>),
        (0x8021_1788, 4) => (0xec54_2e93_3f3a_fdc1, config::mark::<29, 4>),
        (0x8021_1798, 7) => (0x381f_3b79_ccc0_9a5b, config::ready::<29, 16>),
        (0x8021_17a4, 4) => (0x3bc4_5d13_c766_abcb, config::ready::<29, 0>),
        (0x8021_17b4, 3) => (0x666a_a237_3fd6_bb19, config::opening),
        (0x8021_17c0, 15) => (0x72a7_dbb2_62a9_85ef, config::notify),
        (0x8021_17fc, 2) => (0x5bf4_9027_086a_4b99, leave::<32, 0x802d_cdc0>),
        (0x8021_1804, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8021_1f18, 22) => (0xbb0c_6a26_1768_9b61, packet::receive),
        (0x8021_1f70, 3) => (0xa743_4aff_b51f_03b2, state::<8>),
        (0x8021_1f7c, 3) => (0x3332_4214_4d47_2f5f, matches_id::<3, 8, 20, 0x8021_205c>),
        (0x8021_1f88, 3) => (0x216d_bfaa_3f44_1c4d, matches_id::<3, 8, 22, 0x8021_205c>),
        (0x8021_1f94, 7) => (0xb185_8452_11f5_db41, next::<31, 6, 8>),
        (0x8021_1fb0, 3) => (0xa743_4aff_b51f_03b2, state::<8>),
        (0x8021_1fbc, 3) => (0x3332_8214_4d47_9c1f, matches_id::<3, 8, 20, 0x8021_205c>),
        (0x8021_1fc8, 3) => (0x216d_7faa_3f43_af8d, matches_id::<3, 8, 22, 0x8021_205c>),
        (0x8021_1fd4, 7) => (0xb185_8452_11f5_db41, next::<31, 6, 8>),
        (0x8021_1ff0, 3) => (0xa743_4aff_b51f_03b2, state::<8>),
        (0x8021_1ffc, 3) => (0x3331_c214_4d46_55df, matches_id::<3, 8, 20, 0x8021_205c>),
        (0x8021_2008, 3) => (0x216d_3faa_3f43_42cd, matches_id::<3, 8, 22, 0x8021_205c>),
        (0x8021_2014, 7) => (0xb185_8452_11f5_db41, next::<31, 6, 8>),
        (0x8021_2030, 3) => (0xa743_4aff_b51f_03b2, state::<8>),
        (0x8021_203c, 3) => (0x3332_0214_4d46_c29f, matches_id::<3, 8, 20, 0x8021_205c>),
        (0x8021_2048, 3) => (0x216c_ffaa_3f42_d60d, matches_id::<3, 8, 22, 0x8021_205c>),
        (0x8021_205c, 3) => (0x0cb1_8590_d513_623d, exhausted::<31>),
        (0x8021_2068, 7) => (0xff3b_312f_052f_5ae2, locate::<9, 0x8021_20b8>),
        (0x8021_20b8, 12) => (0x154d_793b_50ed_a8a6, packet::consume),
        (0x8021_21fc, 9) => (0x6ce6_9035_9d96_d605, packet::route),
        (0x8021_2220, 8) => (0xb10f_9ed6_1571_7971, packet::deliver),
        (0x8021_2294, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8021_22b0, 5) => (0x81b5_ea2d_43f2_6cdd, enter::<80, 0x802d_cd4c>),
        (0x8021_22c4, 12) => (0x9f95_6092_8c91_e59c, packet::begin),
        (0x8021_230c, 2) => (0x7dfb_02a1_2e8f_d619, packet::range),
        (0x8021_2320, 2) => (0x4b82_6441_b3a4_813c, packet::is_data),
        (0x8021_2338, 3) => (0x22e9_93b2_31d1_a040, packet::interrupt),
        (0x8021_234c, 2) => (0xd519_f899_6752_db14, packet::kind::<9, 0x8021_235c>),
        (0x8021_235c, 2) => (0x79fb_85c1_c45b_48e7, packet::kind::<4, 0x8021_2370>),
        (0x8021_2370, 6) => (0xd681_bf8a_6e90_9303, packet::fields),
        (0x8021_2388, 2) => (0x7736_c9e7_f4a5_4d42, packet::available),
        (0x8021_23c4, 5) => (0x66fc_2de1_98c0_bf10, packet::room),
        (0x8021_2410, 14) => (0x8933_98a8_e7d4_f634, packet::prepend),
        (0x8021_245c, 2) => (0x220e_b542_d767_833e, packet::no_extra),
        (0x8021_2494, 2) => (0xe045_8c42_e038_c653, packet::extra::<1>),
        (0x8021_24a8, 2) => (0xdf88_ea98_610c_6fb6, packet::extra::<2>),
        (0x8021_24bc, 7) => (0x48cc_ed02_a269_062f, packet::publish),
        (0x8021_24d8, 3) => (0x11cb_9b79_0d67_83a8, packet::send),
        (0x8021_24e4, 2) => (0x1fb6_2502_a378_9ba4, packet::sent),
        (0x8021_24f4, 2) => (0x3c0d_7976_93ea_ca04, packet::remaining::<true>),
        (0x8021_2504, 5) => (0x6e00_2757_39af_9a70, packet::full),
        (0x8021_2520, 2) => (0xfe1f_057e_fd46_b497, packet::remaining::<false>),
        (0x8021_2528, 2) => (0xf3ee_e1f0_36b5_af0d, packet::pending),
        (0x8021_2530, 3) => (0x290c_564f_5558_7d08, packet::finish_send),
        (0x8021_253c, 4) => (0x80c8_f543_e281_6d7a, finish::<80>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn next<const INDEX: usize, const BASE: usize, const SLOT: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let index = c.gpr[INDEX].wrapping_add(1);
    let slot = c.gpr[BASE].wrapping_add((index & 255) * STRIDE);
    let used = native::used(m, slot)?;
    c.gpr[INDEX] = index;
    c.gpr[SLOT] = slot;
    c.gpr[0] = used;
    branch(c, used.cmp(&0), used == 0, c.pc + 64, 28)
}

fn state<const SLOT: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = native::state(m, c.gpr[SLOT])?;
    c.gpr[0] = state;
    branch(c, state.cmp(&0), state == 0, c.pc + 36, 12)
}

fn matches_id<const CID: usize, const SLOT: usize, const OFFSET: u32, const FOUND: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let id = u32::from(native::channel(m, c.gpr[SLOT], OFFSET == 22)?);
    let requested = c.gpr[CID];
    c.gpr[0] = id;
    branch(c, requested.cmp(&id), requested == id, FOUND, 12)
}

fn exhausted<const INDEX: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[INDEX] & 255;
    c.gpr[0] = n;
    branch(c, n.cmp(&16), n == 16, c.pc + 32, 12)
}

fn locate<const STATE: usize, const FOUND: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[0].wrapping_mul(STRIDE);
    let state = POOL.wrapping_add(offset).wrapping_add(16);
    c.gpr[0] = offset;
    c.gpr[3] = POOL;
    c.gpr[STATE] = state;
    branch(c, (state as i32).cmp(&0), state != 0, FOUND, 28)
}
