//! E1 AX studio, voice lists and record pools. Follow src/audio/ax.rs
//! and init_record_pools_801a2ea0. Keep each nested call and loop boundary.
use super::ax_commands::{call, half, restore, save, sda};
use super::{compare, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

mod pool;
mod voices;
use pool::*;
use voices::*;
#[cfg(test)]
mod tests;

const STUDIO: u32 = 0x8037_cda0;
const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801a_0050, 6) => (0xdddf_17d5_5cac_6f99, init),
        (0x801a_0068, 2) => (0xb7d1_b402_9d03_91b2, init_arg),
        (0x801a_0084, 2) => (0x0582_6b72_71ef_f29b, output),
        (0x801a_008c, 6) => (0x8c52_e82b_03c9_7898, initialized),
        (0x801a_00c0, 5) => (0x1805_b0a7_2cd2_0abf, stack_head),
        (0x801a_00e0, 9) => (0x42d6_f8d7_7de6_d058, callbacks),
        (0x801a_010c, 3) => (0x0bdd_1381_8aa0_813d, empty),
        (0x801a_0168, 2) => (0x5dcd_b00e_7107_34af, more_callbacks),
        (0x801a_0170, 7) => (0xedb9_05a6_9974_103e, finish::<3, 32>),
        (0x801a_0190, 32) => (0x4ba9_61a1_f840_7ef7, stacks),
        (0x801a_01b0, 32) => (0x79c8_dc63_8764_7bde, clear_pairs::<0, 31>),
        (0x801a_0210, 11) => (0x5c1f_2d0f_3a6f_9017, clear_pairs::<24, 32>),
        (0x801a_0230, 3) => (0x99a2_5870_9caa_3464, clear_pairs::<31, 32>),
        (0x801a_0240, 7) => (0x57e7_c7df_f305_fffb, free_push::<false>),
        (0x801a_0270, 10) => (0xec5c_954d_90b9_a046, inspect),
        (0x801a_0298, 4) => (0x5677_fc60_a0f5_d4f4, remove_only),
        (0x801a_02a8, 2) => (0xdcc3_a8e2_229d_bbd6, at_head),
        (0x801a_02b0, 5) => (0x1b6b_477f_d691_90bf, pop_head),
        (0x801a_02c4, 2) => (0x88c5_e52f_60ca_2aae, at_tail),
        (0x801a_02cc, 5) => (0x4ad9_67fc_d991_24ac, pop_tail),
        (0x801a_02e0, 5) => (0x1896_5083_4487_e3e6, unlink),
        (0x801a_0300, 7) => (0x9f9d_0d47_93b2_8941, release),
        (0x801a_031c, 3) => (0xb403_a003_0692_9aa4, remove::<30>),
        (0x801a_0328, 3) => (0xd282_8eb3_a81c_af32, active),
        (0x801a_033c, 2) => (0x53f5_bf0b_d169_8eb1, defaults),
        (0x801a_0344, 8) => (0xccc3_1461_d751_2ae1, free_push::<true>),
        (0x801a_0364, 6) => (0x0280_b9c9_e958_a81e, finish::<2, 16>),
        (0x801a_0510, 9) => (0x6e39_9d1b_a42d_4703, priority),
        (0x801a_0534, 3) => (0x51a5_853f_52ed_0c82, remove::<29>),
        (0x801a_0540, 9) => (0xc318_4412_5d30_5577, prepend),
        (0x801a_0564, 4) => (0x168f_98b8_be63_b96d, replace_head),
        (0x801a_0584, 3) => (0xd181_147e_ee25_0dc7, set_priority),
        (0x801a_0590, 7) => (0xedb9_05a6_9974_103e, finish::<3, 32>),
        (0x801a_05b0, 32) => (0x0a72_d60f_13d5_59dc, auxiliary),
        (0x801a_0608, 31) => (0x1ec4_01ea_4cc9_853d, clear_aux::<0>),
        (0x801a_0630, 21) => (0x8121_47e5_1c0d_6233, clear_aux::<10>),
        (0x801a_0684, 4) => (0x8c50_d737_a52c_4663, dirty::<0>),
        (0x801a_0694, 4) => (0xb042_a1b9_82cf_9a97, dirty::<1>),
        (0x801a_06a4, 4) => (0x93ef_b8c9_1c6a_5afb, dirty::<2>),
        (0x801a_06b4, 4) => (0xa871_f178_9ae4_82fa, finish::<0, 16>),
        (0x801a_2180, 3) => (0x1819_0a03_865e_f983, studio),
        (0x801a_2190, 8) => (0x5d3b_3f68_6946_6d67, fade::<false>),
        (0x801a_21e8, 5) => (0x9187_7de1_8a1b_8709, silence),
        (0x801a_2200, 8) => (0x181d_3da3_a496_4b3a, fade::<true>),
        (0x801a_2258, 5) => (0x9187_7de1_8a1b_8709, silence),
        (0x801a_2270, 9) => (0x184e_777f_cd4c_1a43, channel::<0>),
        (0x801a_2294, 5) => (0xc660_6b98_0d0a_f4a9, channel::<1>),
        (0x801a_22a8, 4) => (0x82c6_1149_8915_704e, channel::<2>),
        (0x801a_22b8, 4) => (0x4a7f_20cb_ced9_77ba, channel::<3>),
        (0x801a_22c8, 4) => (0x818d_2479_cfea_940e, channel::<4>),
        (0x801a_22d8, 4) => (0x0eda_b752_1278_aeba, channel::<5>),
        (0x801a_22e8, 4) => (0x35b0_d898_9714_a59e, channel::<6>),
        (0x801a_22f8, 4) => (0x6ca5_f5fc_e663_249a, channel::<7>),
        (0x801a_2308, 4) => (0xf919_793a_d69f_ecae, channel::<8>),
        (0x801a_2318, 4) => (0xd5b1_7194_3082_2faa, channel::<9>),
        (0x801a_2328, 4) => (0xb772_5ad5_cb70_7c6e, channel::<10>),
        (0x801a_2338, 4) => (0x55d4_8725_9499_f4fa, channel::<11>),
        (0x801a_2348, 4) => (0xdbbc_2328_1699_4bbe, channel::<12>),
        (0x801a_2358, 4) => (0x173c_9abc_9ef9_9e7a, channel::<13>),
        (0x801a_2368, 4) => (0x7a33_3026_c5f8_6b06, channel::<14>),
        (0x801a_2378, 4) => (0x145a_ec54_1cf2_6e22, channel::<15>),
        (0x801a_2388, 4) => (0x03f3_bbe5_f264_8466, channel::<16>),
        (0x801a_2398, 4) => (0xfca7_80db_fa95_dd42, channel::<17>),
        (0x801a_23a8, 4) => (0x85f4_dcc5_b4be_0f4e, channel::<18>),
        (0x801a_23b8, 4) => (0x2721_8475_39fb_036a, channel::<19>),
        (0x801a_23c8, 3) => (0x55dd_7272_0cc6_782f, flush),
        (0x801a_23d4, 5) => (0x9c74_ea87_8186_0f2a, finish::<1, 16>),
        (0x801a_23f0, 22) => (0x6bd1_d27a_9fb1_2043, reset),
        (0x801a_25b0, 2) => (0xc21e_a145_8aa5_b7c7, read_field::<0x5068>),
        (0x801a_2e20, 2) => (0x33de_181d_6279_be37, read_field::<0x5078>),
        (0x801a_2e30, 16) => (0x6d6f_60fc_15f4_5f8f, default_record),
        (0x801a_2e70, 12) => (0xb26b_2505_3b5b_b711, pool_addresses),
        (0x801a_2ea0, 5) => (0xd944_6e06_ecf2_8ec0, enter_pool),
        (0x801a_2eb4, 17) => (0xd9f0_36e4_9ee7_8a07, seed),
        (0x801a_2ef8, 3) => (0xc1dd_7ec9_13e9_8995, groups::<6>),
        (0x801a_2f04, 10) => (0x978b_eb8f_443f_f791, zero_group::<7>),
        (0x801a_2f2c, 2) => (0x7347_cb04_7818_d045, remainder::<6, 0x801a_2f44>),
        (0x801a_2f44, 5) => (0x99bf_cab5_db86_6bac, pair_count),
        (0x801a_2f58, 3) => (0x6c2a_f138_102d_3df5, groups::<5>),
        (0x801a_2f64, 10) => (0xb923_5237_d939_70d0, zero_group::<4>),
        (0x801a_2f8c, 2) => (0xbacb_b199_7c9c_536c, remainder::<5, 0x801a_2fa4>),
        (0x801a_2fa4, 6) => (0xd4bc_f387_ae28_eb23, record_count),
        (0x801a_2fbc, 3) => (0x6c2a_f138_102d_3df5, groups::<5>),
        (0x801a_2fc8, 10) => (0xb923_5237_d939_70d0, zero_group::<4>),
        (0x801a_2ff0, 2) => (0xbacb_b599_7c9c_5a38, remainder::<5, 0x801a_300c>),
        (0x801a_300c, 9) => (0x7280_5b96_f54a_bae4, first),
        (0x801a_3030, 24) => (0xdcbe_8b5d_4919_543e, record),
        (0x801a_3090, 5) => (0x9d2c_a9cd_3a99_f545, last),
        (0x801a_30a4, 18) => (0x7cce_7a1d_dffa_e32f, link::<true>),
        (0x801a_30bc, 12) => (0x2ef1_8931_9412_1f07, link::<false>),
        (0x801a_30ec, 7) => (0x5e86_9525_54aa_210c, next::<true>),
        (0x801a_30fc, 3) => (0x07c4_4ca3_010b_ad4e, next::<false>),
        (0x801a_3108, 3) => (0xc434_ad92_3f8e_2a60, publish),
        (0x801a_3114, 2) => (0x889d_26aa_dbcb_4a49, leave_pool),
        (0x801a_311c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<0, 48>),
        (0x801a_3130, 8) => (0x89d5_f34b_2ea9_d23d, state),
        (0x801a_3150, 3) => (0x2a8f_8e0e_8f04_c4a9, changed),
        (0x801a_3164, 6) => (0x835e_c41d_9202_b61f, change),
        (0x801a_317c, 3) => (0x1ddd_a3d5_dd15_14d8, stop),
        (0x801a_3188, 6) => (0x0280_b9c9_e958_a81e, finish::<2, 16>),
        (0x801a_3360, 2) => (0x03f6_e705_a0af_7ae3, read_field::<0x506c>),
        (0x801a_3370, 3) => (0x212c_f6d9_bd93_3c7a, profile),
        (0x801a_33a8, 2) => (0x70c5_385f_517c_34d3, none),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn finish<const N: usize, const FRAME: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    restore::<N>(c, m, FRAME)
}

fn read_field<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, sda(c, OFFSET))?;
    Some(c.lr & !3)
}

fn studio(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = STUDIO;
    Some(c.lr & !3)
}

// Preserve the signed multiply's discarded bits as well as the rounded
// quotient. The arithmetic shift sets carry only for negative inputs.
struct Fade {
    units: i32,
    correction: u32,
    carry: bool,
}

impl Fade {
    fn from_accumulator(value: i32, remote: bool) -> Self {
        let (factor, shift) = if remote {
            (0x38e3_8e39i64, 2)
        } else {
            (0x2aaa_aaab, 4)
        };
        let high = ((i64::from(value) * factor) >> 32) as i32;
        let shifted = high >> shift;
        let correction = u32::from(shifted < 0);
        Self {
            units: shifted + correction as i32,
            correction,
            carry: high < 0 && high & ((1 << shift) - 1) != 0,
        }
    }
}

fn fade<const REMOTE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let input = word(m, c.gpr[3])?;
    let fade = Fade::from_accumulator(input as i32, REMOTE);
    c.gpr[0] = fade.units as u32;
    c.gpr[6] = fade.correction;
    c.gpr[7] = input;
    c.xer = (c.xer & !XER_CA) | if fade.carry { XER_CA } else { 0 };
    compare(c, fade.units.cmp(&0));
    Some(c.pc + if fade.units == 0 { 88 } else { 32 })
}

fn silence(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let [accumulator, output, step] = [c.gpr[3], c.gpr[4], c.gpr[5]];
    m.ram(accumulator, 4)?;
    m.ram(output, 4)?;
    m.ram(step, 2)?;
    m.write_u32(accumulator, 0).unwrap();
    m.write_u32(output, 0).unwrap();
    m.write_u16(step, 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

fn channel<const I: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if I == 0 {
        save::<1>(c, m, 16)?;
        c.gpr[0] = c.lr;
        c.gpr[31] = 0x8038_0000;
    } else if I == 1 {
        c.gpr[31] = c.gpr[31].wrapping_sub(0x3260);
    }
    // The remote outputs occupy alternating slots in two groups of four.
    let slot = if I < 12 {
        I
    } else {
        12 + (I - 12) % 4 * 2 + (I - 12) / 4
    };
    let base = if I == 0 { STUDIO } else { c.gpr[31] };
    c.gpr[3] = sda(c, 0x507c + 4 * I);
    c.gpr[4] = base.wrapping_add(6 * slot);
    c.gpr[5] = c.gpr[4].wrapping_add(4);
    let bytes = match I {
        0 => 36,
        1 => 20,
        _ => 16,
    };
    call(c, if I < 12 { 0x801a_2190 } else { 0x801a_2200 }, bytes)
}

fn flush(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 120;
    call(c, 0x801a_c470, 12)
}

fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = sda(c, 0x50c8);
    m.ram(start, 80)?;
    for i in 0..20 {
        m.write_u32(start + i * 4, 0).unwrap();
    }
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

fn profile(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, sda(c, 0x5058))?;
    c.gpr[0] = flag;
    compare(c, (flag as i32).cmp(&0));
    Some(if flag == 0 { 0x801a_33a8 } else { 0x801a_337c })
}

fn none(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(c.lr & !3)
}
