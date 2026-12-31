//! E1 wireless registration, list updates, stack notifications and HID events.
//! Individual callers retain all their original interrupt and call boundaries.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::wud::{
    repeat, ticks_per_ms, trace, DISABLE, EXTRA, MAIN, RESTORE, STATE, STRIDE, STRINGS,
};
use super::{
    after_store, branch, byte, compare, pop, push, put, result, store, word, Cpu, Mem, Native,
};

mod events;
mod hid;
mod registry;
mod setup;
#[cfg(test)]
mod tests;

const LOOKUP: u32 = 0x801f_47a0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_4030, 10) => (0x94a4_4d36_186b_6845, setup::begin),
        (0x801f_405c, 2) => (0xf5e0_1c7b_c6c2_bf75, signed::<30, 0, 0x801f_41b4>),
        (0x801f_4064, 4) => (0x0c52_1551_2d85_450f, setup::limit),
        (0x801f_4074, 13) => (0xd2c3_4eaa_d65e_6550, setup::address),
        (0x801f_40a8, 3) => (0x6b9c_521b_8269_0f5d, setup::groups),
        (0x801f_40b4, 2) => (0xe02a_c6f7_c0a3_822c, setup::negative),
        (0x801f_40bc, 4) => (0x8373_0309_d792_34dd, setup::bound),
        (0x801f_40cc, 3) => (0x324d_df8e_6641_0299, setup::positive),
        (0x801f_40d8, 7) => (0xa193_ac77_ab14_91c9, setup::bulk),
        (0x801f_40f4, 20) => (0x3d2a_221e_7816_d3e0, setup::copy::<8>),
        (0x801f_4144, 7) => (0x95cc_0abe_9447_83c1, setup::remainder),
        (0x801f_4160, 6) => (0xf821_fb15_f3b8_aae0, setup::copy::<1>),
        (0x801f_4178, 4) => (0x02e0_369f_6bfb_f205, setup::report),
        (0x801f_418c, 9) => (0x732a_8592_27c1_ff8a, setup::submit),
        (0x801f_41cc, 6) => (0xd8f2_69a5_fb02_a53a, pop::<272, 30>),
        (0x801f_4250, 8) => (0x5a75_7fc1_2a3c_27fd, setup::append),
        (0x801f_4274, 26) => (0xcaf7_4da2_379c_bbef, setup::header),
        (0x801f_430c, 2) => (0xe051_6860_2575_89fc, label::<31, 0x928>),
        (0x801f_4318, 8) => (0xf5b4_2dd9_a09b_acb9, setup::prepare),
        (0x801f_4338, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801f_4350, 18) => (0x71d7_a3d9_c4d4_e132, setup::init),
        (0x801f_439c, 2) => (0x74ab_9292_16d6_0d8a, setup::argument::<12, 0x801f_cf68>),
        (0x801f_43a4, 2) => (0xa80d_2f10_ef7f_a4ea, setup::argument::<8, 0x8020_3714>),
        (0x801f_43ac, 3) => (
            0x9163_3cfa_7ece_f5d6,
            setup::callback::<0x801f_59d0, 0x8020_3934>,
        ),
        (0x801f_43b8, 3) => (
            0xb6ab_5ff2_2478_5159,
            setup::callback::<0x801f_5c80, 0x8020_37b4>,
        ),
        (0x801f_43c4, 5) => (0xd761_90cc_6de3_ba17, setup::power),
        (0x801f_43d8, 4) => (0x8950_5c92_4bf3_90dd, setup::mask),
        (0x801f_43e8, 2) => (0xc54f_dd9d_feb9_2e25, setup::constant::<5, 0x8020_0cc8>),
        (0x801f_43f0, 2) => (0xcfef_7e02_3599_3f22, setup::constant::<0xc80, 0x8020_1094>),
        (0x801f_43f8, 6) => (0x453d_e337_c3ca_3d5b, setup::first::<false>),
        (0x801f_4404, 3) => (0x1cc8_57cc_b2f1_082c, setup::probe::<false>),
        (0x801f_4410, 2) => (0x1ed1_7a22_76fa_2d1b, forward::<31, 0x801f_44c0>),
        (0x801f_4418, 5) => (0xc44b_640c_5915_de46, setup::advance::<false>),
        (0x801f_442c, 6) => (0x3f65_6ee7_db72_93bf, setup::first::<true>),
        (0x801f_4438, 3) => (0x179a_4d42_85a5_155a, setup::probe::<true>),
        (0x801f_444c, 5) => (0xa511_7589_4d04_d582, setup::advance::<true>),
        (0x801f_4464, 5) => (0xdfc8_95de_a3d1_fba3, setup::ready),
        (0x801f_447c, 6) => (0x098c_9e83_4b5b_6327, setup::flags),
        (0x801f_4494, 3) => (0x0636_2768_6607_3ec6, setup::enable),
        (0x801f_44a0, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801f_44c0, 13) => (0x5f8d_c95d_8fb8_afb0, registry::begin),
        (0x801f_44f4, 3) => (0xf5d6_e78b_c414_74b2, registry::lookup),
        (0x801f_4500, 6) => (0xa68c_54ef_6855_1280, registry::add),
        (0x801f_4518, 4) => (0xdc8e_198a_cc77_706f, registry::status),
        (0x801f_452c, 4) => (0x10e4_0009_1cf7_ea21, registry::name),
        (0x801f_453c, 2) => (0xd772_e0b6_4e46_b5cb, result::<true, 0x801f_4568>),
        (0x801f_4568, 6) => (0xcc0e_d1ce_414b_1946, registry::descriptor),
        (0x801f_4584, 10) => (0xbda3_d659_ba64_0cbc, registry::register),
        (0x801f_45ac, 3) => (0xdc19_1885_8423_2d5c, registry::category),
        (0x801f_45d0, 4) => (0x10e0_577e_40e4_0577, registry::increment),
        (0x801f_45ec, 2) => (0x7582_7add_73c2_5796, forward::<28, RESTORE>),
        (0x801f_45f4, 8) => (0xc299_8ff8_0d74_9b7a, pop::<48, 28>),
        (0x801f_47a0, 5) => (0x8bfa_5b0b_2d44_49dc, enter::<32, 0x802d_cd70>),
        (0x801f_47b4, 5) => (0xaf7e_a5c2_b0dd_d51b, registry::search),
        (0x801f_47c8, 7) => (0x068a_b379_f991_c61b, registry::start),
        (0x801f_47d4, 4) => (0xe851_f650_9f21_5b3f, registry::compare_slot),
        (0x801f_47e4, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801f_47fc>),
        (0x801f_47ec, 4) => (0xa6ee_12fb_7a98_96b0, registry::found),
        (0x801f_47fc, 4) => (0xc1b2_6745_ba00_8f43, registry::advance),
        (0x801f_480c, 2) => (0xc74d_45c8_c37a_094b, registry::present),
        (0x801f_4854, 2) => (0x66d1_864c_9c38_e7e8, forward::<27, RESTORE>),
        (0x801f_485c, 3) => (0x6f34_a86c_f82d_035a, registry::leave),
        (0x801f_4868, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_4c30, 5) => (0x8bec_770b_2d38_3c14, enter::<32, 0x802d_cd74>),
        (0x801f_4c44, 4) => (0x201e_53fe_3605_afab, registry::promote),
        (0x801f_4c54, 8) => (0xed08_7a6c_1514_53c1, registry::first),
        (0x801f_4c60, 5) => (0xf5fe_0a47_8142_9286, registry::probe),
        (0x801f_4c74, 2) => (0xb0a2_a4a9_23b1_7632, result::<false, 0x801f_4d14>),
        (0x801f_4c7c, 9) => (0x0384_8fd2_1082_4373, registry::head),
        (0x801f_4ca0, 2) => (0xd772_78b6_4e46_0513, result::<true, 0x801f_4d24>),
        (0x801f_4ca8, 11) => (0x5229_40f0_5c3a_636f, registry::unlink),
        (0x801f_4cd4, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x801f_4ce8>),
        (0x801f_4ce8, 11) => (0x8167_0bf1_cc57_2d97, registry::relink),
        (0x801f_4d14, 4) => (0xad0e_f603_1ca7_7d92, registry::next),
        (0x801f_4d24, 2) => (0x9fc1_6d42_8b04_d181, forward::<29, RESTORE>),
        (0x801f_4d2c, 2) => (0x6c99_8227_11a5_d94e, leave::<32, 0x802d_cdc0>),
        (0x801f_4d34, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_5260, 5) => (0xa3d3_8b1a_9acd_669f, enter::<96, 0x802d_cd6c>),
        (0x801f_5274, 9) => (0x57a4_f550_10ee_7b9e, events::begin),
        (0x801f_529c, 2) => (0xafdd_d918_a6a7_d988, events::range),
        (0x801f_52a4, 6) => (0x8a2e_9579_e779_1d0e, dispatch::<25, 3, 0x8034_6c90>),
        (0x801f_52bc, 4) => (0x4973_1c92_db24_e29d, events::copy_local),
        (0x801f_52cc, 2) => (0xf2ea_19e3_9835_9d7c, label::<30, 0xa98>),
        (0x801f_52d8, 8) => (0xab9f_f696_a4bb_9513, events::local),
        (0x801f_52fc, 4) => (0xbdef_af27_be40_d33b, events::install),
        (0x801f_530c, 4) => (0x0510_e6ca_a13c_eca2, events::create),
        (0x801f_5320, 15) => (0xab87_161d_148f_31dc, events::schedule),
        (0x801f_535c, 3) => (0xa704_edff_2142_c233, events::pending),
        (0x801f_5540, 2) => (0x2cb6_6fa8_d816_6649, label::<30, 0xbbc>),
        (0x801f_554c, 8) => (0xebad_a030_e602_3e46, events::remote),
        (0x801f_5570, 2) => (0x510b_8edd_5e97_cadb, forward::<28, LOOKUP>),
        (0x801f_5578, 3) => (0xd2e4_5039_3b93_60df, remember::<26, 0x801f_55a4>),
        (0x801f_55a4, 2) => (0xdde8_fc7d_9a4f_2af0, signed::<26, 0, 0x801f_55c4>),
        (0x801f_55b0, 3) => (0x6c22_e0e6_fde1_5548, events::count),
        (0x801f_55bc, 2) => (0xcf3e_afd0_cb92_f3da, events::full),
        (0x801f_5604, 4) => (0xfc5f_aa7a_a727_6cf5, events::status),
        (0x801f_5618, 5) => (0xd286_410f_9061_1e97, events::opened),
        (0x801f_579c, 2) => (0x94ad_4cf1_7f89_dc9c, leave::<96, 0x802d_cdb8>),
        (0x801f_57a4, 4) => (0xddc8_ac2e_c01c_fbda, finish::<96>),
        (0x801f_5cd0, 5) => (0xa3bf_131a_9abb_f1ad, enter::<96, 0x802d_cd58>),
        (0x801f_5ce4, 8) => (0x0106_8810_23bc_f53c, events::kind),
        (0x801f_5d04, 2) => (0xce1e_48ef_9cbe_211e, signed::<0, 2, 0x801f_5f58>),
        (0x801f_5d20, 2) => (0xfa96_a5a8_094a_e394, label::<30, 0xe7c>),
        (0x801f_5d2c, 7) => (0xe553_83bf_eacb_e0d5, events::records),
        (0x801f_5d48, 2) => (0x7bdb_8142_7654_7fe3, forward::<29, LOOKUP>),
        (0x801f_5d50, 9) => (0x9c59_cf70_89df_ed25, events::peer),
        (0x801f_5d78, 27) => (0x50cc_ed2d_d7b9_405a, events::payload),
        (0x801f_5de8, 2) => (0x99fc_7329_e19f_bd42, events::present),
        (0x801f_5edc, 4) => (0xabc7_b4f0_6105_8c46, events::copy_peer),
        (0x801f_5eec, 4) => (0xceed_7049_16d8_a15f, events::copy_data),
        (0x801f_5efc, 3) => (0x251f_275e_7cf4_f4cc, events::mode),
        (0x801f_5f08, 5) => (0xcf06_8c57_27bc_980a, events::save),
        (0x801f_5f1c, 8) => (0x13ab_b136_77d7_2c4a, events::saved),
        (0x801f_5f40, 5) => (0x8baa_7696_d610_f80e, events::cursor::<true>),
        (0x801f_5f48, 3) => (0xe69e_c2dd_9421_6655, events::cursor::<false>),
        (0x801f_5f58, 2) => (0x31aa_8fd2_744c_f1c9, label::<30, 0xf70>),
        (0x801f_5f64, 5) => (0x2c5b_c89a_74a8_62ae, events::completion),
        (0x801f_5f7c, 3) => (0xe78c_05a2_48f2_d94f, events::idle),
        (0x801f_600c, 2) => (0x9452_10f1_7f3c_cafb, leave::<96, 0x802d_cda4>),
        (0x801f_6014, 4) => (0xddc8_ac2e_c01c_fbda, finish::<96>),
        (0x801f_6030, 14) => (0x0d89_ea7b_cf0f_933a, events::power),
        (0x801f_606c, 3) => (0x69bb_0093_81d8_233d, events::report),
        (0x801f_607c, 2) => (0x50ca_f6dd_5e60_e49e, forward::<28, LOOKUP>),
        (0x801f_6084, 3) => (0xf5bb_ca5a_0b01_80f7, remember::<30, 0x801f_60ec>),
        (0x801f_60ec, 2) => (0x1dca_b216_d89f_88e9, signed::<29, 0, 0x801f_6100>),
        (0x801f_60f4, 2) => (0xdf1c_dfec_e53e_c4cb, signed::<29, 2, 0x801f_610c>),
        (0x801f_610c, 11) => (0x19cc_e3ab_812a_f5f8, events::device::<true>),
        (0x801f_6114, 9) => (0x0400_5ee9_472e_19c2, events::device::<false>),
        (0x801f_613c, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801f_63b0, 6) => (0x5bda_91f4_7673_1112, hid::update),
        (0x801f_63ec, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801f_6440, 5) => (0x6b51_892f_8a2c_374f, hid::write_count::<0x803a_5288>),
        (0x801f_6460, 5) => (0x6db7_a1ae_73f6_d02f, hid::write_count::<0x803a_52a8>),
        (0x801f_6480, 14) => (0x5db4_3c46_c102_bc14, hid::begin),
        (0x801f_64b8, 6) => (0x25c6_e242_51d6_8016, dispatch::<3, 5, 0x8034_7378>),
        (0x801f_64d0, 2) => (0x108a_629b_c351_6ced, label::<31, 0>),
        (0x801f_64dc, 4) => (0x2802_46d1_af37_75c2, hid::enabled),
        (0x801f_64fc, 2) => (0x15cf_a476_358d_cbc5, label::<31, 40>),
        (0x801f_6508, 9) => (0xb235_e1fd_e856_16f5, hid::opening),
        (0x801f_6530, 3) => (0x60c9_322f_5d15_6817, hid::status),
        (0x801f_6540, 5) => (0x7a5b_e631_1be7_744b, hid::compare),
        (0x801f_6554, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x801f_6568>),
        (0x801f_655c, 2) => (0x7bc0_c542_763e_2bb7, forward::<29, LOOKUP>),
        (0x801f_6564, 4) => (0xe536_3c39_43a5_4caa, hid::state),
        (0x801f_6574, 2) => (0xce17_38ef_9cb7_e740, signed::<0, 2, 0x801f_658c>),
        (0x801f_6594, 9) => (0x91b0_6d60_5fb6_95a4, hid::connect),
        (0x801f_65b8, 3) => (0x02c0_67e6_17e2_d5e5, remember::<28, 0x801f_65cc>),
        (0x801f_65cc, 3) => (0x23f9_4d6a_304d_9c9c, hid::associate),
        (0x801f_65d8, 3) => (0x8115_75e0_6545_2ebc, hid::reset::<0x801f_6440>),
        (0x801f_65e4, 3) => (0x8115_61e0_6545_0cc0, hid::reset::<0x801f_6460>),
        (0x801f_65f0, 3) => (0xb6b0_b270_98cd_88a2, hid::category),
        (0x801f_65fc, 2) => (0x4d30_e841_b3fb_9284, hid::standard),
        (0x801f_6614, 2) => (0xd772_e0b6_4e46_b5cb, result::<true, 0x801f_6640>),
        (0x801f_6640, 2) => (0x50d2_4edd_5e67_98d4, forward::<28, 0x801f_4c30>),
        (0x801f_6648, 3) => (0x8fa9_fdab_2a46_c037, hid::interval),
        (0x801f_6654, 3) => (0x674c_c250_d73b_0104, hid::callback),
        (0x801f_6660, 4) => (0xfb7f_28ed_4cfc_57c9, hid::notify),
        (0x801f_6838, 2) => (0xc3cb_900e_966e_e3dd, label::<31, 0xd0>),
        (0x801f_6844, 11) => (0x385c_f67f_d744_7cd7, hid::closing),
        (0x801f_6874, 2) => (0x7b9a_f942_761d_b4d6, forward::<29, LOOKUP>),
        (0x801f_687c, 5) => (0xbdde_8ddf_cdc3_c96d, hid::bind),
        (0x801f_6890, 3) => (0x8103_c1e0_6535_89ad, hid::reset::<0x801f_6440>),
        (0x801f_689c, 3) => (0x8103_ade0_6535_67b1, hid::reset::<0x801f_6460>),
        (0x801f_68ec, 8) => (0xbbba_7c3c_a1db_d48b, hid::limits),
        (0x801f_6920, 3) => (0x9847_5fea_ed6d_ea1c, hid::start),
        (0x801f_692c, 3) => (0x0bf8_16e5_7092_8d04, hid::handle),
        (0x801f_6938, 2) => (0x2787_b11f_1426_0f9d, hid::queued),
        (0x801f_6940, 3) => (0x6347_64bd_441a_dd3b, hid::outstanding),
        (0x801f_694c, 5) => (0xf8d5_75ca_85ba_0257, hid::cursor::<true>),
        (0x801f_6954, 3) => (0x22ca_9659_64b9_f894, hid::cursor::<false>),
        (0x801f_69e0, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801f_6a00, 4) => (0x3822_bdd4_d62c_9f07, hid::protocol),
        (0x801f_6a10, 3) => (0x9bdc_cf27_f0d8_b863, hid::receive),
        (0x801f_6a1c, 2) => (0xffb2_1842_eb59_4248, hid::deliver),
        (0x801f_6a40, 3) => (0x248f_46b4_aba5_9a0a, hid::open),
        (0x801f_6a70, 2) => (0xd2e9_d9ea_c619_a66b, hid::frame),
        (0x801f_6a98, 10) => (0xd20d_8c12_b34e_76f9, hid::arguments),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

struct Address([u8; 6]);
impl Address {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        Some(Self(m.ram(addr, 6)?.try_into().ok()?))
    }
    fn publish(self, c: &mut Cpu, first: usize) {
        for (reg, b) in c.gpr[first..first + 6].iter_mut().zip(self.0) {
            *reg = b.into();
        }
    }
}
fn label<const REG: usize, const OFFSET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    trace(c, c.gpr[REG].wrapping_add(OFFSET), 8)
}
fn forward<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, TARGET, c.pc + 8)
}
fn signed<const REG: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}
fn remember<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    c.gpr[REG] = ptr;
    branch(c, (ptr as i32).cmp(&0), ptr != 0, TARGET, 12)
}
fn dispatch<const INDEX: usize, const REG: usize, const TABLE: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let offset = c.gpr[INDEX].wrapping_mul(4);
    let target = word(m, TABLE.wrapping_add(offset))?;
    c.gpr[REG] = target;
    c.gpr[0] = offset;
    c.ctr = target;
    Some(target & !3)
}
