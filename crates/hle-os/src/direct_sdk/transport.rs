//! E1 WPAD command transmission and connection setup. Match the full
//! block through its terminator and return to dispatch on every call.
use super::speaker::{lock, queue_advance, queue_count, queue_room, queue_transfer, Command};
use super::wpad::{call, TABLE};
use super::{compare, store, word, Cpu, Mem, Native};

mod attach;
mod send;
#[cfg(test)]
mod tests;

const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const COPY: u32 = 0x8000_4364;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_dd20, 5) => (0x3fc0_e207_2695_c372, enter::<0x30, 0x802d_cd68>),
        (0x801d_dd34, 10) => (0xe834_e044_23f9_532e, send::header),
        (0x801d_dd5c, 5) => (0x7421_7af4_aab3_24ce, send::link),
        (0x801d_dd78, 7) => (0x1c10_9cfc_3067_e07a, send::busy),
        (0x801d_dd94, 2) => (0x2adf_b1c9_20d6_2cad, send::restore_state),
        (0x801d_dd9c, 2) => (0x6771_a9ce_ab4c_7f3a, send::other_kind),
        (0x801d_ddb8, 2) => (0xff06_7d30_088d_b199, send::kind::<0x16, 0x801d_de1c>),
        (0x801d_ddc0, 2) => (0xc916_5c74_f450_734a, send::kind::<0x17, 0x801d_ddd4>),
        (0x801d_ddc8, 2) => (0x8d12_d61f_e611_ee9c, send::kind::<0x15, 0x801d_ddf8>),
        (0x801d_ddd4, 9) => (0x724b_0643_8bd6_a8cd, send::read_request),
        (0x801d_ddf8, 6) => (0xe5be_ac34_7f1b_7d12, send::report),
        (0x801d_de10, 7) => (0x8921_f833_58c4_3202, send::schedule::<true>),
        (0x801d_de1c, 4) => (0x0831_73ef_dc64_7d84, send::schedule::<false>),
        (0x801d_de2c, 11) => (0x501a_51e7_eab9_295d, send::deadline),
        (0x801d_de50, 2) => (0x588b_d73d_5f88_63bc, send::unlock),
        (0x801d_de58, 5) => (0xab71_3486_e386_7a69, send::trace),
        (0x801d_de70, 3) => (0x9745_5f20_ea39_f434, send::allocate),
        (0x801d_de7c, 12) => (0x28ad_054c_bb99_64df, send::buffer),
        (0x801d_deac, 2) => (0xf5dc_d67b_c6c0_12ac, send::selector),
        (0x801d_deb4, 4) => (0xb877_d743_06e6_0c0a, send::mark),
        (0x801d_dec4, 6) => (0x3905_9bac_a7be_dd87, send::post::<true>),
        (0x801d_ded0, 3) => (0x4317_a2a5_aa11_cf2d, send::post::<false>),
        (0x801d_dedc, 2) => (0x943f_0aaa_50dd_8a37, leave::<0x30, 0x802d_cdb4>),
        (0x801d_dee4, 4) => (0xc36b_dfc5_aa92_96ba, finish::<0x30>),
        (0x801d_fe00, 5) => (0x6dbb_4307_0ccf_5f8b, enter::<0x280, 0x802d_cd70>),
        (0x801d_fe14, 8) => (0x465f_e0aa_9e9a_5c15, attach::controller),
        (0x801d_fe38, 6) => (0x0f8b_d5a4_3342_5cd9, attach::connected),
        (0x801d_fe50, 3) => (0x4403_b07d_d26e_2610, attach::length),
        (0x801d_fe60, 11) => (0x277f_b37c_90c3_f598, attach::version),
        (0x801d_fe98, 4) => (0xeae7_43f2_f451_81a4, attach::device),
        (0x801d_fea8, 8) => (0x0f99_b4d5_f352_7aaf, attach::reset),
        (0x801d_fec8, 31) => (0x7fd8_8d97_fbb4_00c6, attach::control::<true>),
        (0x801d_ff44, 2) => (0x8ed2_5a9d_d655_7c36, lock::<30>),
        (0x801d_ff4c, 5) => (0x55e8_224a_d753_2e04, queue_count::<29, 26>),
        (0x801d_ff70, 4) => (0x35d1_1052_8465_bf52, queue_room::<29, 26>),
        (0x801d_ff8c, 8) => (0x4e58_d403_b9ed_8807, queue_transfer::<29, 0>),
        (0x801d_ffac, 8) => (0x2906_b1a7_607e_eb46, queue_transfer::<29, 0x230>),
        (0x801d_ffcc, 13) => (0x5e43_1a48_6f25_8d02, queue_advance::<29, 30>),
        (0x801e_0000, 32) => (0xbe8f_33f0_7db6_505b, attach::control::<false>),
        (0x801e_0080, 2) => (0x8ece_9a9d_d652_001f, lock::<30>),
        (0x801e_0088, 5) => (0x55e8_224a_d753_2e04, queue_count::<29, 26>),
        (0x801e_00ac, 4) => (0x35d1_1052_8465_bf52, queue_room::<29, 26>),
        (0x801e_00c8, 8) => (0x4e5f_4403_b9f2_b205, queue_transfer::<29, 0>),
        (0x801e_00e8, 8) => (0x2154_2cbf_71d0_5524, queue_transfer::<29, 0x1d0>),
        (0x801e_0108, 13) => (0x5e3e_fa48_6f21_6dcb, queue_advance::<29, 30>),
        (0x801e_013c, 15) => (0xe1e9_3f8a_a82c_3b87, attach::prepare::<0x140>),
        (0x801e_0178, 4) => (0x8fd0_2d74_0ace_e15d, attach::size::<0x140>),
        (0x801e_0188, 29) => (0x6078_2b0f_69c4_8a43, attach::read::<0x140>),
        (0x801e_01fc, 2) => (0x8f00_c69d_d67b_f17c, lock::<30>),
        (0x801e_0204, 5) => (0x55e8_224a_d753_2e04, queue_count::<29, 26>),
        (0x801e_0228, 4) => (0x35d1_1052_8465_bf52, queue_room::<29, 26>),
        (0x801e_0244, 8) => (0x4e62_cc03_b9f5_cef4, queue_transfer::<29, 0>),
        (0x801e_0264, 8) => (0xde62_7e38_764d_42e6, queue_transfer::<29, 0x170>),
        (0x801e_0284, 13) => (0x5ea4_e248_6f77_f835, queue_advance::<29, 30>),
        (0x801e_02b8, 15) => (0x1a18_f041_f765_4f3d, attach::prepare::<0xe0>),
        (0x801e_02f4, 4) => (0x192f_86a4_9751_500f, attach::size::<0xe0>),
        (0x801e_0304, 29) => (0x7bad_93dd_911d_a127, attach::read::<0xe0>),
        (0x801e_0378, 2) => (0x8efa_769d_d676_fdde, lock::<30>),
        (0x801e_0380, 5) => (0x55e8_224a_d753_2e04, queue_count::<29, 26>),
        (0x801e_03a4, 4) => (0x35d1_1052_8465_bf52, queue_room::<29, 26>),
        (0x801e_03c0, 8) => (0x4e69_0c03_b9fa_a762, queue_transfer::<29, 0>),
        (0x801e_03e0, 8) => (0x9628_2672_a010_2fdd, queue_transfer::<29, 0x110>),
        (0x801e_0400, 13) => (0x5ea2_0e48_6f76_0d22, queue_advance::<29, 30>),
        (0x801e_0434, 13) => (0xade0_cf9a_49a7_e046, attach::prepare::<0x80>),
        (0x801e_0468, 4) => (0x9eea_6297_18fb_48bf, attach::size::<0x80>),
        (0x801e_0478, 29) => (0x87cc_e8d6_ec9f_1c51, attach::read::<0x80>),
        (0x801e_04ec, 2) => (0xf4f2_3aae_3427_8b2b, lock::<26>),
        (0x801e_04f4, 5) => (0x0bbc_26cd_753d_1e2f, queue_count::<29, 27>),
        (0x801e_0518, 4) => (0x53c7_ea8f_f9f9_450a, queue_room::<29, 27>),
        (0x801e_0534, 8) => (0x4e6d_9003_b9ff_7085, queue_transfer::<29, 0>),
        (0x801e_0554, 8) => (0xb262_3866_3560_5112, queue_transfer::<29, 0xb0>),
        (0x801e_0574, 13) => (0xb6e0_c8fb_4ebc_44d4, queue_advance::<29, 26>),
        (0x801e_05a8, 30) => (0xb6a7_d8d9_e16d_c862, attach::request),
        (0x801e_0620, 2) => (0xf50a_36ae_343c_1640, lock::<26>),
        (0x801e_0628, 5) => (0x0bbc_26cd_753d_1e2f, queue_count::<29, 27>),
        (0x801e_064c, 4) => (0x53c7_ea8f_f9f9_450a, queue_room::<29, 27>),
        (0x801e_0668, 8) => (0x4e70_6003_ba01_54cc, queue_transfer::<29, 0>),
        (0x801e_0688, 8) => (0xb1dd_42eb_fccb_35b3, queue_transfer::<29, 0x50>),
        (0x801e_06a8, 13) => (0xb6dd_20fb_4eb8_f185, queue_advance::<29, 26>),
        (0x801e_06dc, 2) => (0x4cf4_54d2_6a67_1245, leave::<0x280, 0x802d_cdbc>),
        (0x801e_06e4, 4) => (0x6c2e_18e8_1f60_ea06, finish::<0x280>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

pub(super) fn enter<const SIZE: u32, const SAVE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(SIZE);
    m.ram(sp, SIZE as usize + 8)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    c.gpr[11] = top;
    call(c, SAVE, c.pc + 20)
}

pub(super) fn leave<const SIZE: u32, const LOAD: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(SIZE);
    call(c, LOAD, c.pc + 8)
}

pub(super) fn finish<const SIZE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1].wrapping_add(SIZE);
    let saved = word(m, top.wrapping_add(4))?;
    c.gpr[0] = saved;
    c.gpr[1] = top;
    c.lr = saved;
    Some(saved & !3)
}

pub(super) fn half(m: &Mem, addr: u32) -> Option<u16> {
    Some(u16::from_be_bytes(m.ram(addr, 2)?.try_into().ok()?))
}
