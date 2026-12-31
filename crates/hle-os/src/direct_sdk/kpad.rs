//! Checked E1 controller status, KPAD channel setup and sampling.
//! Keep each callback separate. A report can replace the ring or its limits.
use super::transport::{enter, finish, half, leave};
use super::wpad::{call, TABLE};
use super::{compare, word, Cpu, Mem, Native};
use guest_cpu::{fp, MSR_FP, MSR_FP_FORCE};

mod init;
mod report;
mod sample;
#[cfg(test)]
mod tests;

const CHANNELS: u32 = 0x803a_1ac8;
const STRIDE: u32 = 0x578;
const SLOT: u32 = 56;
const INLINE: u32 = 16;
const SAVE_OFFSET: u32 = 0x60;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801e_6d10, 5) => (0x73d2_7713_47af_5592, enter::<0x40, 0x802d_cd58>),
        (0x801e_6d24, 11) => (0x75c5_b847_5030_d70b, report::begin),
        (0x801e_6d58, 4) => (0x2006_7ba5_3195_231b, report::enabled),
        (0x801e_6d70, 27) => (0x93ca_2bcf_5fa1_51d4, report::decode),
        (0x801e_6de8, 3) => (0x9f74_03f3_fea9_603e, report::extension),
        (0x801e_6df4, 3) => (0xb8ef_9383_2cd6_2d9a, report::set_kind),
        (0x801e_6e40, 3) => (0x83df_4817_24e9_43d5, report::connected),
        (0x801e_6f1c, 5) => (0x2c9d_c77a_91ae_8e3f, report::detach),
        (0x801e_6f30, 5) => (0xfed9_abac_90bb_bbac, report::format),
        (0x801e_6f44, 2) => (0x4b0_c0dd_c207_11bb, report::previous),
        (0x801e_6f78, 3) => (0x1094_2534_ae7e_a5c8, report::destination),
        (0x801e_6f84, 3) => (0x1e2f_9a2b_7302_5a56, report::copy),
        (0x801e_6f90, 12) => (0xee81_a1f0_dd10_2175, report::snapshot::<true>),
        (0x801e_6f98, 10) => (0x8fb5_519d_06b2_245e, report::snapshot::<false>),
        (0x801e_6fc0, 11) => (0xe75a_2bfc_c3cb_30c8, report::buttons),
        (0x801e_6ff8, 3) => (0x45b3_4602_79ed_7360, report::callback),
        (0x801e_7004, 3) => (0x8871_c386_1fdb_9135, report::pending),
        (0x801e_7010, 4) => (0xbe81_111b_ba97_9bce, report::invoke),
        (0x801e_7020, 6) => (0x5e71_2d63_d8f7_3895, report::unlock::<true>),
        (0x801e_7028, 4) => (0xfbf3_aace_8651_b5be, report::unlock::<false>),
        (0x801e_7038, 2) => (0x22d3_ed16_083c_a088, leave::<0x40, 0x802d_cda4>),
        (0x801e_7040, 4) => (0x5d54_2790_333b_3dda, finish::<0x40>),
        (0x801e_daf0, 15) => (0x9c2f_2e8d_4d75_e5bb, init::frame),
        (0x801e_db2c, 7) => (0x1958_347e_393f_ab76, init::ready),
        (0x801e_db4c, 4) => (0x241f_bbcb_a951_6638, init::clear),
        (0x801e_db60, 31) => (0x6cec_58fd_ccc7_d61c, init::period),
        (0x801e_dbd0, 3) => (0x9254_6354_0301_15bc, init::connect),
        (0x801e_dbdc, 4) => (0x6515_6fcb_0642_2c3f, init::sample),
        (0x801e_dbec, 19) => (0xb154_2b76_47fb_4c4d, init::filters),
        (0x801e_dc38, 24) => (0xcacc_565d_9ea9_ec64, init::geometry),
        (0x801e_dc98, 4) => (0x4b26_b557_965f_2ef4, init::horizontal),
        (0x801e_dcb0, 4) => (0x99d1_c11e_c498_06ba, init::vertical),
        (0x801e_dcc8, 3) => (0x901e_6de0_c121_f597, init::minimum),
        (0x801e_dcd8, 28) => (0x1a4b_a3d3_f7fa_b0aa, init::defaults),
        (0x801e_dd48, 2) => (0xc4d2_ee61_ec19_21df, init::bank),
        (0x801e_dd50, 5) => (0x2011_3105_8195_4b25, init::allocate),
        (0x801e_dd6c, 19) => (0x2706_43b6_0de1_8d1e, init::slots),
        (0x801e_ddb8, 8) => (0x7186_3264_b703_c883, init::invalidate),
        (0x801e_ddcc, 3) => (0x78ab_1c98_5f28_a871, init::capacity),
        (0x801e_ddd8, 5) => (0x625d_a0f6_7b8a_b354, init::advance),
        (0x801e_ddec, 2) => (0xa0c3_3510_b40e_4205, init::enable),
        (0x801e_ddf4, 2) => (0xeb3a_f0a1_6909_98db, init::lock),
        (0x801e_ddfc, 6) => (0x3e8b_b580_be78_798a, init::rate),
        (0x801e_de14, 5) => (0x2b83_a526_2bbd_cbe4, init::start),
        (0x801e_de28, 2) => (0x5d85_062d_6fff_7c5b, init::mode),
        (0x801e_de3c, 4) => (0x8d05_6138_fe70_1318, init::mark),
        (0x801e_de4c, 12) => (0xefec_7790_ea2c_38ae, init::matrix),
        (0x801e_de7c, 6) => (0x7b9_0ffa_6cb1_866b, init::cosine::<true>),
        (0x801e_de94, 10) => (0xf98_9921_e516_5b8e, init::sine),
        (0x801e_debc, 6) => (0x9451_a7ac_daee_cdf1, init::cosine::<false>),
        (0x801e_ded4, 8) => (0x94e7_6c47_92ea_5830, init::register),
        (0x801e_def4, 12) => (0xb684_d881_ec67_eca8, restore::<5>),
        (0x801e_df24, 4) => (0xfa52_2a18_9d11_b3ba, finish::<0xb0>),
        (0x801e_e240, 5) => (0x2b45_c6a9_27ac_c27f, sample::frame),
        (0x801e_e254, 15) => (0xe4ee_d5bf_af4b_6206, sample::probe),
        (0x801e_e290, 2) => (0x800a_7056_dd5f_69cf, sample::link),
        (0x801e_e298, 5) => (0x722d_3aea_7ebc_fc68, sample::head),
        (0x801e_e2ac, 3) => (0x7cfc_193d_f75c_05aa, sample::index::<true>),
        (0x801e_e2b0, 2) => (0x5b90_792a_e22d_918d, sample::index::<false>),
        (0x801e_e2b8, 5) => (0x3b1d_fff0_1b0c_74ed, sample::external),
        (0x801e_e2cc, 6) => (0xd706_3210_1c58_8dc2, sample::receive::<true>),
        (0x801e_e2d8, 3) => (0x78_fba0_69e9_8248, sample::receive::<false>),
        (0x801e_e2e4, 2) => (0x4fd2_aadd_5d8d_c22b, sample::format),
        (0x801e_e2ec, 8) => (0x9a86_56d7_3275_2c12, sample::publish),
        (0x801e_e30c, 6) => (0xba16_552c_e869_6242, sample::increment),
        (0x801e_e334, 3) => (0x25ef_2a95_ce09_52a8, sample::flag::<0x574, 0x801e_e460>),
        (0x801e_e460, 3) => (0xff78_3bff_247e_511d, sample::flag::<0x55c, 0x801e_e520>),
        (0x801e_e520, 3) => (0xe4ae_be31_31e4_5535, sample::kind),
        (0x801e_e530, 2) => (0xce17_00ef_9cb7_8818, sample::test::<0, 2, 0x801e_e590>),
        (0x801e_e53c, 2) => (0x60a0_3f3f_c2f8_9a6e, sample::test::<0, 0, 0x801e_e580>),
        (0x801e_e580, 2) => (0xd27d_b8bb_ed02_ef2e, sample::standard),
        (0x801e_e5ac, 3) => (0x4442_c5aa_6130_f7eb, sample::flag::<0x556, 0x801e_e5bc>),
        (0x801e_e5bc, 2) => (0x4fc8_9edd_5d85_5942, sample::query),
        (0x801e_e5c4, 2) => (0xd773_04b6_4e46_f2f7, sample::test::<3, 0, 0x801e_e5d4>),
        (0x801e_e5d4, 8) => (0xd6f_14a2_cae1_d200, sample::selector),
        (0x801e_e66c, 4) => (0x3ee5_fef3_63d8_e161, sample::matches),
        (0x801e_e684, 3) => (0xf132_f032_5db1_996b, sample::device),
        (0x801e_e958, 3) => (0xa7f6_c7ac_8a0f_adf0, sample::callback),
        (0x801e_e970, 6) => (0xa689_60e5_2cae_587e, restore::<2>),
        (0x801e_e988, 4) => (0xddc8_ac2e_c01c_fbda, finish::<0x60>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn byte(m: &Mem, addr: u32) -> Option<u32> {
    Some(u32::from(m.ram(addr, 1)?[0]))
}

fn available(c: &Cpu) -> Option<()> {
    (c.msr & (MSR_FP | MSR_FP_FORCE) != 0).then_some(())
}

fn single(m: &Mem, addr: u32) -> Option<f64> {
    Some(f64::from_bits(fp::single_to_double(word(m, addr)?)))
}

// Destination ranges are checked before any frame or channel writes.
fn put(m: &mut Mem, addr: u32, value: f64) {
    m.write_u32(addr, fp::double_to_single(value.to_bits()))
        .unwrap();
}

fn save(c: &Cpu, m: &mut Mem, start: u32, count: usize) -> Option<()> {
    available(c)?;
    if c.gqr(0) & 7 >= 4 {
        return None;
    }
    m.ram(start, count * 16)?;
    for (i, pair) in c.fpr[32 - count..].iter().enumerate().rev() {
        let addr = start + 16 * i as u32;
        m.write_u64(addr, pair[0].to_bits()).unwrap();
        put(m, addr + 8, pair[0]);
        put(m, addr + 12, pair[1]);
    }
    Some(())
}

fn restore<const COUNT: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    if (c.gqr(0) >> 16) & 7 >= 4 {
        return None;
    }
    let (offset, load) = if COUNT == 5 {
        (SAVE_OFFSET, 0x802d_cd8c)
    } else {
        (0x40, 0x802d_cdc0)
    };
    let start = c.gpr[1].wrapping_add(offset);
    m.ram(start, 16 * COUNT)?;
    for (i, pair) in c.fpr[32 - COUNT..].iter_mut().enumerate().rev() {
        let addr = start + 16 * i as u32;
        *pair = [
            f64::from_be_bytes(m.ram(addr, 8).unwrap().try_into().unwrap()),
            single(m, addr + 12).unwrap(),
        ];
    }
    c.gpr[11] = start;
    call(c, load, c.pc + 8 * COUNT as u32 + 8)
}
