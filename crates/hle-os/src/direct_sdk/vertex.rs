//! Checked E1 GX vertex state. Operate on one descriptor or format
//! record at a time and keep every command write in guest order.
use super::transport::half;
use super::wpad::call;
use super::{after_store, branch, byte, compare, pop, push, put, store, word, Cpu, Mem, Native};

mod descriptor;
mod fifo;
mod format;
#[cfg(test)]
mod tests;

const LOW: u32 = 20;
const HIGH: u32 = 24;
const NORMAL: u32 = 0x524;
const NBT: u32 = 0x525;
const FORMATS: u32 = 0x5fb;
const DIRTY: u32 = 0x5fc;
const FIFO: u32 = 0xcc00_8000;
const VAT_A: u32 = 28;
const VAT_B: u32 = 60;
const VAT_C: u32 = 92;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_37c0, 2) => (0x2dd2_cf70_6c4d_8f43, descriptor::bounds::<0x801c_39d4>),
        (0x801c_37c8, 6) => (0x3112_03ee_547f_5f23, jump::<0x8034_0e50, 3, 5>),
        (0x801c_3894, 5) => (0xd6c1_bfc5_68ad_4606, descriptor::single::<LOW, 9>),
        (0x801c_38a8, 2) => (0x220e_c942_d767_a53a, equal::<4, 0, true, 0x801c_38cc>),
        (0x801c_38b0, 7) => (0xe0ea_d4b6_28b1_c139, descriptor::normal),
        (0x801c_3938, 5) => (0x0c1f_70aa_7ccf_803f, descriptor::single::<HIGH, 0>),
        (0x801c_39d4, 4) => (0x3493_9266_2c45_7075, descriptor::has_normal),
        (0x801c_39e4, 3) => (
            0xcf90_466b_b7fd_535c,
            descriptor::flag::<4, NBT, true, 0x801c_3a08>,
        ),
        (0x801c_39f0, 6) => (0xc680_eb6e_d680_2c9d, descriptor::apply_normal),
        (0x801c_3a08, 7) => (0x8ee2_dadc_277f_7916, descriptor::finish::<4, true>),
        (0x801c_3a14, 4) => (0xd12e_dd3a_b941_fa43, descriptor::finish::<4, false>),
        (0x801c_3a30, 5) => (0x25b1_4e65_b906_7699, descriptor::begin),
        (0x801c_3a48, 4) => (0x64d7_b8a0_ab9a_a997, descriptor::entry),
        (0x801c_3a58, 5) => (0xc07b_826b_f641_7cc3, list_jump::<0xeb8, 4, 6, 9>),
        (0x801c_3a6c, 4) => (0x8f4c_cc91_9323_438f, descriptor::write::<LOW, 0, 1>),
        (0x801c_3a7c, 4) => (0xab3d_5bfa_b80c_c5d1, descriptor::write::<LOW, 1, 1>),
        (0x801c_3a8c, 4) => (0x8595_7a36_f6be_d02b, descriptor::write::<LOW, 2, 1>),
        (0x801c_3a9c, 4) => (0x6f1c_a4d5_a174_b33d, descriptor::write::<LOW, 3, 1>),
        (0x801c_3aac, 4) => (0x75e8_ec7f_3a18_954e, descriptor::write::<LOW, 4, 1>),
        (0x801c_3abc, 4) => (0x0a44_aac8_20e8_1a9c, descriptor::write::<LOW, 5, 1>),
        (0x801c_3acc, 4) => (0x6996_f4de_c1bb_fdc2, descriptor::write::<LOW, 6, 1>),
        (0x801c_3adc, 4) => (0x0735_a0f4_26fb_6790, descriptor::write::<LOW, 7, 1>),
        (0x801c_3aec, 4) => (0xfdf3_04db_26cc_39d8, descriptor::write::<LOW, 8, 1>),
        (0x801c_3afc, 4) => (0xe100_da5f_4167_4de6, descriptor::write::<LOW, 9, 3>),
        (0x801c_3b0c, 2) => (0x609f_f33f_c2f8_194a, equal::<0, 0, true, 0x801c_3b24>),
        (0x801c_3b24, 2) => (0x8c3b_8f69_f207_67ff, descriptor::reset::<NORMAL>),
        (0x801c_3b2c, 2) => (0x609f_f33f_c2f8_194a, equal::<0, 0, true, 0x801c_3b44>),
        (0x801c_3b44, 2) => (0x8236_c814_59d9_eb7c, descriptor::reset::<NBT>),
        (0x801c_3b4c, 4) => (0xa33f_2f79_8bee_b32b, descriptor::write::<LOW, 13, 3>),
        (0x801c_3b5c, 4) => (0xa8b2_88bb_019a_f3d8, descriptor::write::<LOW, 15, 3>),
        (0x801c_3b6c, 4) => (0xe8d3_d9ae_fbe8_de46, descriptor::write::<HIGH, 0, 3>),
        (0x801c_3b7c, 4) => (0x7a70_8492_6edd_a6d2, descriptor::write::<HIGH, 2, 3>),
        (0x801c_3b8c, 4) => (0x54b9_218c_7294_95df, descriptor::write::<HIGH, 4, 3>),
        (0x801c_3b9c, 4) => (0xc747_91d4_bfc9_e0e3, descriptor::write::<HIGH, 6, 3>),
        (0x801c_3bac, 4) => (0x363b_470b_bdf4_23a8, descriptor::write::<HIGH, 8, 3>),
        (0x801c_3bbc, 4) => (0x96d4_3cd7_9c26_a6e4, descriptor::write::<HIGH, 10, 3>),
        (0x801c_3bcc, 4) => (0x44d7_13e2_5b5f_9f29, descriptor::write::<HIGH, 12, 3>),
        (0x801c_3bdc, 7) => (0x502d_4b41_e33e_6ff0, descriptor::write::<HIGH, 14, 3>),
        (0x801c_3be8, 4) => (0x867f_d25b_6218_d408, next::<false, true>),
        (0x801c_3bec, 3) => (0x15a3_f2fd_d0c1_b10d, next::<false, false>),
        (0x801c_3bf8, 3) => (
            0x5c44_7c18_7bef_f2e1,
            descriptor::flag::<5, NORMAL, false, 0x801c_3c10>,
        ),
        (0x801c_3c04, 3) => (
            0x30f8_0c85_5616_b8ab,
            descriptor::flag::<5, NBT, true, 0x801c_3c24>,
        ),
        (0x801c_3c24, 7) => (0x9582_11f2_3dd4_349e, descriptor::finish::<5, true>),
        (0x801c_3c40, 16) => (0x88cc_9758_f20a_f101, fifo::descriptor),
        (0x801c_3c88, 26) => (0xb9fe_c505_49c4_7afb, fifo::spec),
        (0x801c_3cf0, 6) => (0x9592_42a8_d1b3_ec9d, descriptor::save),
        (0x801c_3e10, 3) => (0x92db_4b04_fa6f_e47c, descriptor::restore),
        (0x801c_3e20, 2) => (0x2dc9_3170_6c45_e144, descriptor::bounds::<0x801c_3fc8>),
        (0x801c_3e28, 6) => (0x8a05_0b2d_74b8_969a, jump::<0x8034_0f20, 3, 5>),
        (0x801c_3e40, 4) => (0x5e05_6852_ac24_4b77, descriptor::read::<LOW, 0, 1>),
        (0x801c_3e50, 4) => (0x21d7_993b_fdbd_7eff, descriptor::read::<LOW, 1, 1>),
        (0x801c_3e60, 4) => (0x4f27_8673_a4fc_1807, descriptor::read::<LOW, 2, 1>),
        (0x801c_3e70, 4) => (0x2c52_e850_c434_21af, descriptor::read::<LOW, 3, 1>),
        (0x801c_3e80, 4) => (0x56f8_b9b3_8650_ccd7, descriptor::read::<LOW, 4, 1>),
        (0x801c_3e90, 4) => (0x1235_f2bc_3b15_5b9f, descriptor::read::<LOW, 5, 1>),
        (0x801c_3ea0, 4) => (0xe1bf_0af9_437e_5527, descriptor::read::<LOW, 6, 1>),
        (0x801c_3eb0, 4) => (0x1a07_05fc_1c69_da0f, descriptor::read::<LOW, 7, 1>),
        (0x801c_3ec0, 4) => (0xe98f_fe39_24d2_9d37, descriptor::read::<LOW, 8, 1>),
        (0x801c_3ed0, 4) => (0x7326_ea96_ce08_3f76, descriptor::read::<LOW, 9, 3>),
        (0x801c_3ee0, 4) => (0x1882_2917_7a72_e035, descriptor::read_flag::<NORMAL>),
        (0x801c_3efc, 2) => (0xb271_2191_9182_7a01, descriptor::none),
        (0x801c_3f04, 4) => (0x1d9b_ce20_f326_80be, descriptor::read_flag::<NBT>),
        (0x801c_3f20, 2) => (0xb270_c591_9181_ddad, descriptor::none),
        (0x801c_3f28, 4) => (0x6383_ec17_0b5d_d38e, descriptor::read::<LOW, 13, 3>),
        (0x801c_3f38, 4) => (0xc2c6_8495_9467_684e, descriptor::read::<LOW, 15, 3>),
        (0x801c_3f48, 4) => (0xf7b7_f004_b25f_48ba, descriptor::read::<HIGH, 0, 3>),
        (0x801c_3f58, 4) => (0x0940_9db8_9eaa_951a, descriptor::read::<HIGH, 2, 3>),
        (0x801c_3f68, 4) => (0x016e_fa78_bd55_21fa, descriptor::read::<HIGH, 4, 3>),
        (0x801c_3f78, 4) => (0x1b8c_a00d_4675_131a, descriptor::read::<HIGH, 6, 3>),
        (0x801c_3f88, 4) => (0xbc49_a78e_bd6a_db3a, descriptor::read::<HIGH, 8, 3>),
        (0x801c_3f98, 4) => (0x376e_2254_b7ef_ee9a, descriptor::read::<HIGH, 10, 3>),
        (0x801c_3fa8, 4) => (0x2f9c_ff14_d69b_54fa, descriptor::read::<HIGH, 12, 3>),
        (0x801c_3fb8, 4) => (0xa22c_81fa_344b_c39a, descriptor::read::<HIGH, 14, 3>),
        (0x801c_3fcc, 2) => (0x6d30_44f6_598a_e467, descriptor::publish),
        (0x801c_3fe0, 14) => (0x0493_7410_38e4_0d36, descriptor::first),
        (0x801c_4004, 5) => (0xb2c5_976f_beb5_ed55, descriptor::get),
        (0x801c_4018, 4) => (0xf5ed_2ed2_4341_2c5b, update::<false>),
        (0x801c_4028, 7) => (0x91c2_a5d7_f29f_eb06, descriptor::last),
        (0x801c_4044, 11) => (0x98ed_1ee8_a23f_dbd2, terminate::<false>),
        (0x801c_4070, 13) => (0x9126_9ca1_ce9d_234c, descriptor::clear),
        (0x801c_40b0, 6) => (0x36c8_cb9f_114b_78cb, format::select::<false>),
        (0x801c_40c8, 6) => (0xe149_a1d9_6583_4562, jump::<0x8034_0f88, 0, 4>),
        (0x801c_40e0, 6) => (0xcb7d_ff15_e43d_94a1, format::write::<VAT_A, 0, false>),
        (0x801c_40f8, 5) => (0x7394_63f1_59e5_c570, format::normal::<false>),
        (0x801c_4120, 5) => (0x7873_c63a_6b35_48a2, format::count::<false>),
        (0x801c_4134, 5) => (0x61f8_74ef_8680_71bc, format::write::<VAT_A, 13, false>),
        (0x801c_4148, 5) => (0x4517_40a9_9498_3e36, format::write::<VAT_A, 17, false>),
        (0x801c_415c, 6) => (0x7734_c9cc_9ff0_17e8, format::write::<VAT_A, 21, false>),
        (0x801c_4174, 6) => (0xff58_a735_fa89_64d4, format::write::<VAT_B, 0, false>),
        (0x801c_418c, 6) => (0x1fc8_c7bc_f78a_3861, format::write::<VAT_B, 9, false>),
        (0x801c_41a4, 6) => (0x5062_8240_f6fc_5959, format::write::<VAT_B, 18, false>),
        (0x801c_41bc, 8) => (0x9011_3729_8fa5_3442, format::write::<VAT_B, 27, false>),
        (0x801c_41dc, 6) => (0x5c70_d332_e39c_97cc, format::write::<VAT_C, 5, false>),
        (0x801c_41f4, 6) => (0xc219_f03f_ab3b_ce14, format::write::<VAT_C, 14, false>),
        (0x801c_420c, 17) => (0x5e53_4cdc_c607_fe7c, format::write::<VAT_C, 23, false>),
        (0x801c_4220, 12) => (0x73f6_d17e_44f0_af9d, format::dirty),
        (0x801c_4250, 5) => (0xc602_7782_71d1_a12c, format::list),
        (0x801c_4268, 7) => (0x1ecd_40a5_5c01_43e2, format::entry),
        (0x801c_4284, 5) => (0x0cc9_b3fa_17c2_0fcf, list_jump::<0xfcc, 5, 0, 6>),
        (0x801c_4298, 6) => (0xdc81_1652_e0ab_5ab5, format::write::<VAT_A, 0, true>),
        (0x801c_42b0, 5) => (0xe94d_f97c_7468_5e35, format::normal::<true>),
        (0x801c_42d8, 5) => (0x82a1_c3f8_7c69_a5e7, format::count::<true>),
        (0x801c_42ec, 5) => (0xab8b_5bcf_e130_891c, format::write::<VAT_A, 13, true>),
        (0x801c_4300, 5) => (0x6710_0281_bdc7_d40e, format::write::<VAT_A, 17, true>),
        (0x801c_4314, 6) => (0xbd3a_03ec_5885_6760, format::write::<VAT_A, 21, true>),
        (0x801c_432c, 6) => (0xbb6d_f329_04c2_1650, format::write::<VAT_B, 0, true>),
        (0x801c_4344, 6) => (0x5c25_c95e_2d1b_b921, format::write::<VAT_B, 9, true>),
        (0x801c_435c, 6) => (0x7c4b_afd8_99be_efcd, format::write::<VAT_B, 18, true>),
        (0x801c_4374, 8) => (0x4826_3bd7_957e_9f42, format::write::<VAT_B, 27, true>),
        (0x801c_4394, 6) => (0xbd0f_7cda_aae0_18d4, format::write::<VAT_C, 5, true>),
        (0x801c_43ac, 6) => (0xf1f3_ed5e_5063_59c8, format::write::<VAT_C, 14, true>),
        (0x801c_43c4, 9) => (0x7f3f_29fc_a2b0_d98d, format::write::<VAT_C, 23, true>),
        (0x801c_43d8, 4) => (0xe4e0_14d4_3842_ed30, next::<true, true>),
        (0x801c_43dc, 3) => (0x242d_7191_3fce_e8cc, next::<true, false>),
        (0x801c_43e8, 12) => (0x73f6_d17e_44f0_af9d, format::dirty),
        (0x801c_4420, 8) => (0x8a09_d856_01c8_cf07, fifo::begin),
        (0x801c_4438, 2) => (0x8176_a519_f6f5_dec5, fifo::test),
        (0x801c_4440, 19) => (0x21e3_c10e_5d7f_1a80, fifo::write),
        (0x801c_447c, 4) => (0xa8a0_4ae7_c15c_e926, fifo::advance),
        (0x801c_448c, 5) => (0x9f21_7de9_4d4c_e441, fifo::finish),
        (0x801c_44a0, 6) => (0xfade_2d5a_5be7_32d5, format::select::<true>),
        (0x801c_44b8, 6) => (0xf1cb_fcde_ec92_4a45, jump::<0x8034_1010, 0, 4>),
        (0x801c_44d0, 10) => (0xafcf_c6f9_e48f_403e, format::read::<VAT_A, 0>),
        (0x801c_44f8, 5) => (0xc227_a35c_886d_1f0f, format::get_count),
        (0x801c_4520, 5) => (0xa55d_e4d6_1ce6_c5f7, format::get_kind),
        (0x801c_4534, 2) => (0x015d_b1d5_cbd3_fccb, equal::<0, 3, true, 0x801c_4548>),
        (0x801c_4550, 3) => (0xcdb6_f9e4_2df6_06d6, format::zero),
        (0x801c_455c, 9) => (0xa19a_662e_3360_5e16, format::read::<VAT_A, 13>),
        (0x801c_4580, 9) => (0xdc0b_eafd_5a7c_5156, format::read::<VAT_A, 17>),
        (0x801c_45a4, 10) => (0xcb48_cf28_9eab_f766, format::read::<VAT_A, 21>),
        (0x801c_45cc, 10) => (0x3a7d_17f1_e37e_8b9e, format::read::<VAT_B, 0>),
        (0x801c_45f4, 10) => (0x0e15_7115_e561_29a6, format::read::<VAT_B, 9>),
        (0x801c_461c, 10) => (0x6f7d_0e54_cba3_2aae, format::read::<VAT_B, 18>),
        (0x801c_4644, 10) => (0xcaf0_b245_6a88_095e, format::read::<VAT_B, 27>),
        (0x801c_466c, 10) => (0xafff_06f0_97ee_0926, format::read::<VAT_C, 5>),
        (0x801c_4694, 10) => (0x8bd9_879e_6300_03ae, format::read::<VAT_C, 14>),
        (0x801c_46bc, 10) => (0x73bb_b200_419d_c0f6, format::read::<VAT_C, 23>),
        (0x801c_4700, 16) => (0x37ad_c62a_4338_e5dd, format::first),
        (0x801c_4724, 7) => (0x170a_6aa8_5c33_51cf, format::get),
        (0x801c_4740, 4) => (0xf3f4_07d5_f5d1_6710, update::<true>),
        (0x801c_4750, 9) => (0x5329_1e2e_fcc0_f3ad, terminate::<true>),
        (0x801c_4780, 2) => (0xceee_3901_589d_9f41, equal::<3, 25, false, 0x801c_478c>),
        (0x801c_478c, 13) => (0xf03b_9595_a151_9d01, fifo::array),
        (0x801c_47c0, 4) => (0x4abf_9032_e826_db71, fifo::invalidate),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn state_ptr(c: &Cpu) -> u32 {
    c.gpr[2].wrapping_sub(0x4ef8)
}
fn state(c: &Cpu, m: &Mem) -> Option<u32> {
    word(m, state_ptr(c))
}
fn field(m: &Mem, base: u32, offset: u32) -> Option<u32> {
    word(m, base.wrapping_add(offset))
}

fn jump<const TABLE: u32, const INDEX: usize, const OUT: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let offset = c.gpr[INDEX] << 2;
    let addr = field(m, TABLE, offset)?;
    c.gpr[OUT] = addr;
    c.gpr[0] = offset;
    c.ctr = addr;
    Some(addr & !3)
}

fn list_jump<const TABLE: u32, const BASE: usize, const INDEX: usize, const OUT: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let offset = c.gpr[INDEX] << 2;
    let addr = field(m, c.gpr[BASE].wrapping_add(TABLE), offset)?;
    c.gpr[OUT] = addr;
    c.gpr[INDEX] = offset;
    c.ctr = addr;
    Some(addr & !3)
}

fn equal<const R: usize, const VALUE: i32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, TARGET, 8)
}

// The final entry write may change the next selector through a RAM
// mirror. Preflight it, then reload only after the store.
fn next<const FORMAT: bool, const ADVANCE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let reg = if FORMAT { 4 } else { 3 };
    let size = if FORMAT { 16 } else { 8 };
    let addr = c.gpr[reg].wrapping_add(if ADVANCE { size } else { 0 });
    let tag = word(m, addr)? as i32;
    c.gpr[reg] = addr;
    c.gpr[0] = tag as u32;
    compare(c, tag.cmp(&255));
    Some(match (FORMAT, tag == 255) {
        (false, false) => 0x801c_3a48,
        (false, true) => 0x801c_3bf8,
        (true, false) => 0x801c_4268,
        (true, true) => 0x801c_43e8,
    })
}

fn update<const FORMAT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (index, ptr, size, target) = if FORMAT {
        (31, 30, 16, 0x801c_4724)
    } else {
        (30, 31, 8, 0x801c_4004)
    };
    let value = c.gpr[index].wrapping_add(1);
    c.gpr[index] = value;
    c.gpr[ptr] = c.gpr[ptr].wrapping_add(size);
    branch(c, (value as i32).cmp(&20), (value as i32) <= 20, target, 16)
}

fn terminate<const FORMAT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = if FORMAT {
        c.gpr[30]
    } else {
        c.gpr[29].wrapping_add(c.gpr[30].wrapping_add(1) << 3)
    };
    m.ram(c.gpr[1], 40)?;
    store(m, dest, 255)?;
    if !FORMAT {
        c.gpr[3] = 255;
    }
    pop::<32, 29>(c, m)
}
