//! E1 wireless device setup, allocation and callbacks. Each entry stops at
//! its recorded boundary. Reads and writes use guest RAM exclusively.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, result, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

mod callbacks;
mod devices;
mod slots;
mod stack;
#[cfg(test)]
mod tests;

pub(super) const STATE: u32 = 0x803a_3120;
pub(super) const STRINGS: u32 = 0x8034_5fb8;
pub(super) const MAIN: u32 = 0xe4;
pub(super) const EXTRA: u32 = 0x4a4;
pub(super) const STRIDE: u32 = 96;
pub(super) const DISABLE: u32 = 0x801b_1140;
pub(super) const RESTORE: u32 = 0x801b_1180;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801e_ff00, 8) => (0x3386_6857_cdf5_1cd0, stack::alloc),
        (0x801e_ff24, 6) => (0x7e36_c033_fcc6_2c6e, stack::invoke),
        (0x801e_ff3c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801f_1ca0, 5) => (0x8b46_3b0b_2cab_3ef9, enter::<32, 0x802d_cd74>),
        (0x801f_1cb4, 5) => (0xcaf5_0152_0f66_4770, stack::busy),
        (0x801f_1cc8, 3) => (0xb32b_9480_cb83_017c, stack::first),
        (0x801f_1cd4, 2) => (0x008e_0b48_f887_4439, stack::bank),
        (0x801f_1cdc, 3) => (0xde6e_34ec_4974_4614, stack::main_slot),
        (0x801f_1ce8, 5) => (0xc09f_b646_2ec7_e445, stack::extra_slot),
        (0x801f_1cfc, 3) => (0xc3ef_e1cd_4bdd_9564, stack::occupied),
        (0x801f_1d08, 3) => (0xe1e7_5064_1622_a829, stack::status),
        (0x801f_1d3c, 2) => (0x7ff3_11ce_dcb3_5727, stack::skip),
        (0x801f_1d78, 4) => (0x6de7_dd59_5fa9_c18b, stack::advance),
        (0x801f_1d88, 2) => (0xe1c0_0b4d_4276_1c14, stack::complete),
        (0x801f_1d94, 2) => (0x6c63_6a27_1178_2116, leave::<32, 0x802d_cdc0>),
        (0x801f_1d9c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_1db0, 12) => (0xfcbf_af9b_08aa_0212, stack::open),
        (0x801f_1de0, 2) => (0xce17_0cef_9cb7_9c7c, stack::phase::<2, 0x801f_1e24>),
        (0x801f_1de8, 2) => (0x015e_05d5_cbd4_8b87, stack::phase::<3, 0x801f_1e30>),
        (0x801f_1df4, 3) => (0x7eed_e2dd_6e59_c091, stack::enabled),
        (0x801f_1e00, 6) => (0x8593_fa13_c7c2_51a3, stack::discover),
        (0x801f_1e18, 3) => (0x2e59_0b61_f508_6250, stack::pending),
        (0x801f_1e28, 2) => (0x3b81_018f_da56_5492, stack::checked),
        (0x801f_1e30, 3) => (0xf798_cbf5_a668_bf2f, stack::search),
        (0x801f_1e3c, 2) => (0x6dd7_29ce_f059_7625, stack::stop),
        (0x801f_1e44, 2) => (0xb0d5_5410_f481_c202, stack::version),
        (0x801f_1e4c, 3) => (0x5be0_a684_c75e_b7cf, stack::report::<8, 0x524>),
        (0x801f_1e5c, 3) => (0x56dc_d7c1_e847_8edd, stack::report::<10, 0x53c>),
        (0x801f_1e6c, 3) => (0xd252_4903_a08b_ed1b, stack::report::<12, 0x554>),
        (0x801f_1e7c, 3) => (0x9cf9_7484_fbae_3117, stack::report::<16, 0x56c>),
        (0x801f_1e8c, 3) => (0x0da5_20f5_b98a_e1f1, stack::report::<14, 0x584>),
        (0x801f_1e9c, 4) => (0x4188_29d4_cbdf_9686, stack::revision),
        (0x801f_1eb0, 4) => (0xa621_7137_2208_588c, stack::firmware),
        (0x801f_1ecc, 2) => (0x7cb6_9d98_1a7f_5591, stack::ready),
        (0x801f_1ed8, 7) => (0xf7a8_7577_adf4_23f5, stack::publish),
        (0x801f_1edc, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801f_1f00, 8) => (0x2d4e_a32d_746c_bed9, stack::alarm),
        (0x801f_1f70, 5) => (0xa6ad_a71a_9d39_3cc4, enter::<96, 0x802d_cd40>),
        (0x801f_1f84, 8) => (0x8014_e66c_5931_c1f6, devices::begin),
        (0x801f_1fa4, 4) => (0xb630_2604_6a6f_5f50, clear::<25, 0x1f60, 0x205>),
        (0x801f_1fb4, 4) => (0xdb37_1c55_9b36_ab2d, clear::<1, 8, 6>),
        (0x801f_1fc4, 2) => (0x239f_a253_7df7_cd3d, devices::table::<0x8b8, 0x801d_d4f0>),
        (0x801f_1fcc, 2) => (0x95c9_49de_70fe_5a66, devices::table::<0x1f60, 0x801d_d510>),
        (0x801f_1fd4, 16) => (0x1aca_93a1_eed5_e566, devices::load),
        (0x801f_200c, 2) => (0x61f0_51be_ad59_002f, devices::remaining),
        (0x801f_2014, 4) => (0x7a09_ffdb_aa74_62f6, devices::name),
        (0x801f_2024, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x801f_203c>),
        (0x801f_203c, 4) => (0x81df_1e82_f311_48ed, devices::address),
        (0x801f_204c, 2) => (0xb0a3_84a9_23b2_f2d2, result::<false, 0x801f_20cc>),
        (0x801f_20d0, 4) => (0x362f_c599_e4fd_eeae, devices::mode),
        (0x801f_20e0, 9) => (0x45ee_94fd_fc4a_117d, devices::first),
        (0x801f_20f8, 3) => (0x329a_cf96_e79f_5b20, devices::probe),
        (0x801f_2104, 3) => (0x486a_4d7e_c4a2_8dd7, devices::index),
        (0x801f_2114, 4) => (0x8f66_eb06_52ce_4854, devices::select_slot),
        (0x801f_2124, 3) => (0x1b7d_7b7e_54cf_8ad5, devices::advance),
        (0x801f_213c, 2) => (0x5921_6c9a_58c6_c3a8, devices::restore),
        (0x801f_2144, 2) => (0xf1d9_aa6e_4f3c_fa55, devices::missing),
        (0x801f_214c, 4) => (0x97cb_849a_d810_2674, devices::copy_address),
        (0x801f_215c, 4) => (0xf707_bdf0_fcc9_a9b6, devices::copy_name),
        (0x801f_216c, 15) => (0xf990_9c27_faa5_d10d, devices::publish),
        (0x801f_21ac, 3) => (0xc3a0_1ed2_a220_029c, devices::report),
        (0x801f_21bc, 7) => (0x0fe6_8d31_3c89_f707, devices::next),
        (0x801f_21d8, 3) => (0x8a41_5193_5188_b47c, devices::fallback),
        (0x801f_2378, 16) => (0x73c5_c448_f87c_dbb1, devices::secondary),
        (0x801f_254c, 9) => (0xb03d_3ad2_6bc0_9094, devices::reset),
        (0x801f_2570, 2) => (0x23e9_fa53_7e36_9b3f, devices::table::<0x8b8, 0x801d_d500>),
        (0x801f_2578, 2) => (0x95b5_c9de_70ee_8adc, devices::table::<0x1f60, 0x801d_d520>),
        (0x801f_2580, 3) => (0xaa44_2d16_a111_774e, devices::save),
        (0x801f_258c, 3) => (0x1017_4a1f_ccf7_8f62, devices::done),
        (0x801f_2598, 4) => (0xddc8_ac2e_c01c_fbda, finish::<96>),
        (0x801f_2b80, 10) => (0xa107_879c_3f95_2815, devices::init),
        (0x801f_2ba8, 2) => (0x015d_29d5_cbd3_15b3, stack::phase::<3, 0x801f_2c44>),
        (0x801f_2bb0, 2) => (0x701c_98d4_cf4f_e041, stack::phase::<5, 0x801f_2c4c>),
        (0x801f_2bc4, 2) => (0x8cb2_e994_ea86_1462, devices::time),
        (0x801f_2bcc, 13) => (0x9868_6544_e2eb_c51d, devices::timeout),
        (0x801f_2c04, 2) => (0x769c_d3ef_62e9_a5b4, devices::waiting),
        (0x801f_2c10, 4) => (0x3bdc_16e0_efdf_0e1f, devices::configured),
        (0x801f_2c3c, 2) => (0xc876_eb83_aff3_1e9b, devices::update),
        (0x801f_2c4c, 2) => (0x3d34_1b9f_1c64_e817, devices::stop),
        (0x801f_2c54, 5) => (0xea19_c6ee_8df8_26f7, devices::install),
        (0x801f_2c68, 3) => (0x5ccb_6393_78c2_5776, devices::ready),
        (0x801f_2c7c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801f_2ca0, 8) => (0xad09_0945_d810_5109, devices::alarm),
        (0x801f_2df0, 5) => (0x358a_6907_205d_02ea, enter::<48, 0x802d_cd68>),
        (0x801f_2e04, 6) => (0xc3a9_a0b7_3a44_6432, slots::start),
        (0x801f_2e20, 32) => (0x064d_4229_4cc1_a1f2, slots::first),
        (0x801f_2e3c, 32) => (0x1675_9393_1856_a08c, slots::next),
        (0x801f_2ea0, 24) => (0x34bb_165e_1a58_539b, slots::tail),
        (0x801f_2ebc, 17) => (0xed41_fb76_4e87_aa81, slots::resume),
        (0x801f_2f00, 15) => (0x994f_6824_fe25_a912, slots::extra),
        (0x801f_2f20, 7) => (0x99c4_55d8_b2c6_6932, slots::record),
        (0x801f_2f3c, 2) => (0xb271_4991_9182_bdf9, slots::null::<0x801f_2f54>),
        (0x801f_2f44, 7) => (
            0xcc96_4514_26ad_e430,
            slots::previous::<true, 32, 0x801f_2f68>,
        ),
        (0x801f_2f54, 3) => (0x56bc_a1ee_d992_5783, slots::none::<true, 32, 0x801f_2f68>),
        (0x801f_2f68, 12) => (0x9dbc_6fd8_be9a_34e0, slots::pair::<true>),
        (0x801f_2fa0, 7) => (
            0x3463_b716_46f5_1054,
            slots::previous::<true, 44, 0x801f_2fc4>,
        ),
        (0x801f_2fbc, 2) => (0xb271_4991_9182_bdf9, slots::null::<0x801f_2fd4>),
        (0x801f_2fc4, 8) => (0xee9e_ef03_a840_a18d, slots::advance::<true, true>),
        (0x801f_2fd4, 4) => (0xd2f9_1845_0804_9efb, slots::advance::<true, false>),
        (0x801f_2fe4, 12) => (0xdc1f_202d_55c6_d2a2, slots::main),
        (0x801f_3008, 3) => (0x1468_7afd_e121_280e, slots::device),
        (0x801f_3014, 2) => (0xb271_4991_9182_bdf9, slots::null::<0x801f_302c>),
        (0x801f_301c, 7) => (
            0x82a4_3eaf_6cba_4d90,
            slots::previous::<false, 112, 0x801f_3040>,
        ),
        (0x801f_302c, 3) => (
            0x56dd_27a1_a4c9_badd,
            slots::none::<false, 112, 0x801f_3040>,
        ),
        (0x801f_3040, 9) => (0xccd8_dafd_39e9_6a06, slots::pair::<false>),
        (0x801f_306c, 7) => (
            0x3e4c_b4d7_bfe1_1734,
            slots::previous::<false, 124, 0x801f_3090>,
        ),
        (0x801f_3088, 2) => (0xb271_4991_9182_bdf9, slots::null::<0x801f_30a0>),
        (0x801f_3090, 9) => (0x4527_0f7b_d0e8_8049, slots::advance::<false, true>),
        (0x801f_30a0, 5) => (0x7812_cfb8_17ad_87f1, slots::advance::<false, false>),
        (0x801f_30b4, 21) => (0x6a55_e706_02e4_2048, slots::reset),
        (0x801f_3108, 4) => (0x4a3c_d9d7_6c95_c88d, clear::<30, 0x6fc, 6>),
        (0x801f_3118, 4) => (0x1826_27be_d737_ba13, slots::limits),
        (0x801f_3128, 6) => (0x0b53_9279_6189_72c3, slots::clear_main),
        (0x801f_3140, 4) => (0x07a6_96fb_b014_b20b, clear::<30, 0x4a4, 0x240>),
        (0x801f_3150, 7) => (0x07be_0368_03fd_b02c, slots::counts),
        (0x801f_316c, 2) => (0x9ebd_87aa_5754_072e, leave::<48, 0x802d_cdb4>),
        (0x801f_3174, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801f_3190, 9) => (0x5e07_a036_77ad_6044, callbacks::begin),
        (0x801f_31bc, 3) => (0x5239_7ffc_4f5f_c69e, callbacks::label::<0x8034_6728>),
        (0x801f_31d0, 2) => (0xeb4c_16b9_df50_177d, callbacks::configure::<0x801f_a908>),
        (0x801f_31d8, 2) => (0xd944_f0b9_d4e6_f414, callbacks::configure::<0x8021_3220>),
        (0x801f_31e0, 2) => (0xda3a_68b9_d5b8_2b74, callbacks::configure::<0x8021_fa70>),
        (0x801f_31e8, 3) => (0x2ca7_7313_aedf_91b6, callbacks::label::<0x8034_6740>),
        (0x801f_31f8, 9) => (0x07b9_9026_68a0_9f92, callbacks::reset),
        (0x801f_321c, 3) => (0x8a44_1793_518a_87c5, callbacks::mode),
        (0x801f_323c, 2) => (0x3d54_3f9f_1c81_88d2, callbacks::create),
        (0x801f_3248, 15) => (0x1c0e_b53b_9394_72a4, callbacks::schedule),
        (0x801f_3284, 10) => (0xe01b_b20c_e488_6d96, callbacks::complete),
        (0x801f_32b0, 8) => (0x283c_7851_d15c_4442, callbacks::allocators),
        (0x801f_32d0, 5) => (0xe0c8_9a04_5ca6_8c71, callbacks::bind),
        (0x801f_32e4, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801f_3530, 5) => (0x767c_a502_5f30_7f57, callbacks::query),
        (0x801f_3544, 4) => (0xde07_34e1_760f_0e4b, callbacks::read),
        (0x801f_3554, 6) => (0xa259_0596_458e_53d3, callbacks::signed),
        (0x801f_35c0, 8) => (0x5c77_67a4_031d_76bc, callbacks::prepare),
        (0x801f_35e0, 3) => (0xec79_33f0_5dbc_9968, callbacks::positive),
        (0x801f_35f4, 10) => (0x9492_394e_9c91_f911, callbacks::send),
        (0x801f_361c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_3690, 9) => (0xcd0f_d324_2bbb_0615, callbacks::begin_swap::<0x8034_6780>),
        (0x801f_36bc, 5) => (0x216e_6772_5843_5175, callbacks::swap::<8>),
        (0x801f_36d0, 7) => (0x9ecc_a547_0f01_542b, callbacks::previous),
        (0x801f_3aa0, 13) => (0xd174_4972_36fc_511a, callbacks::channel),
        (0x801f_3ad8, 3) => (0x3367_0a58_d8b0_3ac6, callbacks::valid),
        (0x801f_3af0, 3) => (0x8905_52fa_8836_eef2, callbacks::active),
        (0x801f_3afc, 2) => (0x4587_650b_1d04_5638, callbacks::check),
        (0x801f_3b04, 2) => (0x0c03_4eda_03ff_5db5, callbacks::number),
        (0x801f_3b0c, 3) => (0x9bce_5496_bea9_69c9, callbacks::all),
        (0x801f_3b40, 3) => (0x5dec_1a53_c669_1e52, callbacks::apply),
        (0x801f_3b4c, 5) => (0x7c57_d45a_812d_59b1, callbacks::report),
        (0x801f_3b64, 9) => (0x9a9f_dd1b_0fb5_76d3, callbacks::success),
        (0x801f_3b90, 9) => (0x8686_03ad_3492_8dfe, callbacks::begin_swap::<0x8034_6804>),
        (0x801f_3bbc, 5) => (0x941d_a835_f8e3_69aa, callbacks::swap::<0x6ec>),
        (0x801f_3bd0, 7) => (0x9ecc_a547_0f01_542b, callbacks::previous),
        (0x801f_3bf0, 9) => (0x9756_e9be_922b_2d6a, callbacks::begin_swap::<0x8034_6820>),
        (0x801f_3c1c, 5) => (0x7e3b_778b_7a3c_b5a2, callbacks::swap::<0x6f0>),
        (0x801f_3c30, 7) => (0x9ecc_a547_0f01_542b, callbacks::previous),
        (0x801f_3cb0, 6) => (0x217e_35a7_92de_25b6, callbacks::reboot),
        (0x801f_3cd0, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801f_3ce0, 12) => (0xc7e3_4bfa_1edc_9b42, callbacks::received),
        (0x801f_3d10, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801f_3d20>),
        (0x801f_3d20, 2) => (0xb8f3_6419_2d26_c4c5, callbacks::done),
        (0x801f_3d2c, 3) => (0x5b75_2cfb_82c3_4e74, callbacks::restart),
        (0x801f_3db4, 7) => (0x7485_c9fc_2597_3ccf, pop::<288, 29>),
        (0x801f_3dd0, 10) => (0x4dac_3b83_784d_05dd, callbacks::response),
        (0x801f_3df8, 4) => (0x277b_9bae_0fdf_c323, callbacks::bounds),
        (0x801f_3e08, 7) => (0x7fef_f159_6232_0639, callbacks::count),
        (0x801f_3e24, 9) => (0x0984_f3d1_b8a3_0857, callbacks::copy),
        (0x801f_3e48, 5) => (0xeb54_5a4c_a65f_21ef, callbacks::advance),
        (0x801f_3e60, 9) => (0x0bc5_9517_5d36_a862, callbacks::submit),
        (0x801f_4008, 7) => (0x4c36_077d_f617_9a64, pop::<544, 29>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

pub(super) fn trace(c: &mut Cpu, label: u32, bytes: u32) -> Option<u32> {
    c.gpr[3] = label;
    c.cr &= !(1 << 25);
    Some(c.pc + bytes)
}
pub(super) fn repeat(c: &mut Cpu, target: u32, bytes: u32) -> Option<u32> {
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { c.pc + bytes } else { target })
}
fn carry(c: &mut Cpu, set: bool) {
    c.xer = (c.xer & !XER_CA) | if set { XER_CA } else { 0 };
}
pub(super) fn ticks_per_ms(m: &Mem) -> Option<u32> {
    let clock = word(m, 0x8000_00f8)?;
    Some(((u64::from(clock >> 2) * 0x1062_4dd3) >> 38) as u32)
}
fn zero(c: &mut Cpu, base: u32, len: u32, bytes: u32) -> Option<u32> {
    c.gpr[3] = base;
    c.gpr[4] = 0;
    c.gpr[5] = len;
    call(c, 0x8000_46b4, c.pc + bytes)
}
fn clear<const REG: usize, const OFFSET: u32, const LEN: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    zero(c, c.gpr[REG].wrapping_add(OFFSET), LEN, 16)
}
