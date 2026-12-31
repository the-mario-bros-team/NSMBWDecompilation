//! Checked E1 WPAD control block reset, driver initialization and link
//! notification. Each memory copy, time read and lock remains a separate call.
use super::speaker::{lock, queue_advance, queue_count, queue_room, queue_transfer, Command};
use super::transport::{enter, finish, half, leave};
use super::wpad::{call, TABLE};
use super::{compare, store, word, Cpu, Mem, Native};

mod init;
mod link;
mod reset;
#[cfg(test)]
mod tests;

const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const CLEAR: u32 = 0x8000_46b4;
const COPY: u32 = 0x8000_4364;
const RESET: u32 = 0x801d_f570;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_f570, 5) => (0x974b_580b_346d_7265, enter::<0x20, 0x802d_cd70>),
        (0x801d_f584, 32) => (0x8ecf_0f91_5ff0_85d3, reset::begin),
        (0x801d_f604, 2) => (0x69b4_bb11_4d77_745e, reset::clock),
        (0x801d_f60c, 3) => (0xccca_0c75_acd5_b0ff, reset::sample),
        (0x801d_f618, 32) => (0xa995_f4f3_9798_344b, reset::timeouts),
        (0x801d_f69c, 4) => (0xc5ae_ceee_bbe4_c69b, reset::clear::<0x934, 64>),
        (0x801d_f6ac, 4) => (0x8137_3065_6f80_283b, reset::clear::<0x854, 46>),
        (0x801d_f6bc, 4) => (0x1286_7fcd_eda4_b331, reset::clear::<0x882, 26>),
        (0x801d_f6cc, 4) => (0xd4dc_62eb_0876_7bbc, reset::clear::<0x914, 16>),
        (0x801d_f6dc, 4) => (0xead7_a026_cfe6_b594, reset::clear::<0x924, 8>),
        (0x801d_f6ec, 4) => (0x1cca_5e46_47f7_a2bc, reset::clear::<0x92c, 8>),
        (0x801d_f6fc, 4) => (0x1562_0456_13fe_81e9, reset::clear::<0, 56>),
        (0x801d_f70c, 5) => (0xfb25_07cd_3f53_dcfb, reset::reports),
        (0x801d_f720, 6) => (0x396f_03ed_e006_69d6, reset::copy),
        (0x801d_f738, 10) => (0xd28b_d48f_e5f8_313c, reset::rings),
        (0x801d_f760, 8) => (0xc17a_bdca_815e_0c67, reset::flush::<0x160>),
        (0x801d_f780, 2) => (0x6983_db42_6ba7_ded2, reset::unlock),
        (0x801d_f78c, 8) => (0x180d_d64a_e754_a85b, reset::flush::<0x5ec>),
        (0x801d_f7ac, 2) => (0x6983_bf42_6ba7_af3e, reset::unlock),
        (0x801d_f7b4, 2) => (0x24df_a26e_f85f_272f, reset::notify),
        (0x801d_f7bc, 6) => (0xf049_6d78_e9a1_bd95, reset::leave),
        (0x801d_f7d4, 4) => (0x14e4_0812_7a44_b65a, finish::<0x20>),
        (0x801d_f7f0, 5) => (0x401c_8607_26e3_85cb, enter::<0x30, 0x802d_cd68>),
        (0x801d_f804, 3) => (0x8038_68c2_f6d2_b923, init::start),
        (0x801d_f810, 5) => (0x61a9_bd28_20dd_94af, init::enable),
        (0x801d_f824, 21) => (0x4db5_9c7e_9272_286d, init::flags),
        (0x801d_f87c, 12) => (0xb98e_2217_ac1c_2e90, init::publish::<true>),
        (0x801d_f898, 5) => (0x6400_21a2_2e6e_773c, init::publish::<false>),
        (0x801d_f8ac, 2) => (0x0a88_7957_ec15_04d3, init::queue),
        (0x801d_f8b4, 10) => (0x6b05_05dc_e549_7ca0, init::next),
        (0x801d_f8dc, 3) => (0x722f_0aae_f9ae_f4ef, init::default_level),
        (0x801d_f8e8, 2) => (0x7944_efdb_59dd_2723, init::setting),
        (0x801d_f8f0, 2) => (0x4d3c_ec2e_3e89_0cab, init::option),
        (0x801d_f8f8, 3) => (0xa858_6cce_70e1_cae6, init::minimum),
        (0x801d_f908, 2) => (0xe096_e071_9a96_7041, init::maximum),
        (0x801d_f914, 2) => (0x82fa_5d8e_a0b9_8004, init::level),
        (0x801d_f91c, 6) => (0xaae7_7ab3_7f8d_6aa9, init::toggle::<true>),
        (0x801d_f934, 6) => (0x1ce7_f048_2173_4b67, init::toggle::<false>),
        (0x801d_f94c, 3) => (0xa1c9_84bb_05f4_53e1, init::volume),
        (0x801d_f95c, 3) => (0x5a5a_61fa_70fd_4435, init::clamp),
        (0x801d_f96c, 13) => (0x7b46_7e26_4957_f205, init::configure),
        (0x801d_f9a0, 3) => (0xa444_3072_b795_332c, init::hook::<0x4bf8>),
        (0x801d_f9b4, 3) => (0x36da_ca36_6432_3818, init::hook::<0x4bf4>),
        (0x801d_f9c8, 3) => (0x953f_fbb6_d18b_b374, init::hook::<0x4bf0>),
        (0x801d_f9dc, 3) => (0x0485_5ac6_f6f0_0ea0, init::hook::<0x4bec>),
        (0x801d_f9f0, 2) => (0x680c_3b90_0186_c758, init::alarm),
        (0x801d_f9fc, 14) => (0x5fbb_83a8_809b_81ff, init::period),
        (0x801d_fa34, 2) => (0x93fe_66aa_50a6_8f96, leave::<0x30, 0x802d_cdb4>),
        (0x801d_fa3c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<0x30>),
        (0x801e_0820, 5) => (0xe08a_7bf8_6f62_077f, enter::<0xc0, 0x802d_cd74>),
        (0x801e_0834, 9) => (0xeb22_77cf_c72e_e6d1, link::device),
        (0x801e_0858, 2) => (0xec91_36b4_80ee_4906, link::label),
        (0x801e_0864, 2) => (0x49f1_d1c0_80de_a9dc, link::connected),
        (0x801e_086c, 2) => (0x6862_aa28_e8a0_b6c3, link::assign),
        (0x801e_0874, 3) => (0x5180_21dd_b7e8_42ae, link::assigned),
        (0x801e_0880, 4) => (0x3552_c74e_8900_a6a2, link::reset),
        (0x801e_0890, 8) => (0xb27c_9767_dfa1_092c, link::name),
        (0x801e_08b0, 2) => (0xb0a3_2ca9_23b2_5d4a, link::matched),
        (0x801e_08b8, 4) => (0x9c10_824b_3da2_698e, link::format),
        (0x801e_0910, 25) => (0xea59_3c5d_a880_24da, link::prepare),
        (0x801e_0974, 4) => (0x2f8f_5892_9958_8e1c, link::size),
        (0x801e_0984, 29) => (0x5cb6_c09b_e1c8_e532, link::stage),
        (0x801e_09f8, 2) => (0x8f1b_f29d_d693_03f8, lock::<30>),
        (0x801e_0a00, 5) => (0xb082_5fe0_4063_01f3, queue_count::<29, 31>),
        (0x801e_0a24, 4) => (0x91e1_0a52_92c6_db2a, queue_room::<29, 31>),
        (0x801e_0a40, 8) => (0x4d01_c003_b8ca_3038, queue_transfer::<29, 0>),
        (0x801e_0a60, 8) => (0xc579_cbb0_3fed_42cf, queue_transfer::<29, 0x40>),
        (0x801e_0a80, 13) => (0x5e8a_c648_6f62_b3e9, queue_advance::<29, 30>),
        (0x801e_0cbc, 2) => (0x7c21_2254_b185_c87c, leave::<0xc0, 0x802d_cdc0>),
        (0x801e_0cc4, 4) => (0x431d_9c60_7524_bdda, finish::<0xc0>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}
