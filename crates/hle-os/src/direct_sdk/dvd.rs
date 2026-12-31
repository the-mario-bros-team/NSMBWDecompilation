//! Low-level E1 DVD dispatch. Command and completion rings have independent
//! cursors. The host never keeps guest pointers across IOS calls.
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, result, store, word, Cpu, Mem, Native};

mod command;
mod completion;
mod init;
#[cfg(test)]
mod tests;

const CONTEXTS: u32 = 0x8039_5be0;
const STRIDE: u32 = 32;
const MAGIC: u32 = 0xfeeb_daed;
const MESSAGES: u32 = 0x8034_24d0;
const COMPLETION: u32 = 0x801d_1060;
const INQUIRY: u32 = 0x12;
const READ: u32 = 0x71;
const CLEAR: u32 = 0x86;

// Offsets below the small-data base.
const HANDLE: u32 = 0x6038;
const BUSY: u32 = 0x4c98;
const CALLBACK: u32 = 0x4c97;
const COMMAND_INDEX: u32 = 0x4c94;
const CONTEXT_INDEX: u32 = 0x4c90;
const READY: u32 = 0x4c8c;
const STARTED: u32 = 0x4c8b;
const LAST_READ: u32 = 0x4c84;
const DEVICE: u32 = 0x4c80;
const COMMANDS: u32 = 0x4c7c;
const PENDING: u32 = 0x4c78;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_1060, 9) => (0x959b_aa62_6a03_cf97, completion::begin),
        (0x801d_10a4, 5) => (0x333d_3898_c969_45fe, completion::callback),
        (0x801d_10b8, 5) => (0xbecc_fa2c_c526_73c0, completion::flags),
        (0x801d_10d4, 2) => (0xdb9f_bd11_111c_1d5c, completion::success),
        (0x801d_10dc, 5) => (0xe25f_922b_741b_fac6, completion::invoke),
        (0x801d_10f0, 10) => (0x662f_dc72_08ea_0cc0, completion::release::<true>),
        (0x801d_10f8, 8) => (0x540e_8a51_744a_28cf, completion::release::<false>),
        (0x801d_1230, 10) => (0xea5a_36cf_871a_159b, init::begin),
        (0x801d_1258, 3) => (0x160c_aa49_16d3_794c, init::start),
        (0x801d_1264, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x801d_1284>),
        (0x801d_1288, 2) => (0x449d_6a86_db61_8c2c, init::limit),
        (0x801d_1290, 2) => (0x9466_e9df_1100_31f2, init::aligned),
        (0x801d_12a0, 3) => (0xd62d_f3c5_b2f1_0320, init::fits::<128>),
        (0x801d_12bc, 2) => (0x5626_c7f0_4c65_f96f, init::reserve::<128>),
        (0x801d_12c4, 3) => (0x082a_e8a7_0953_2e9a, init::publish::<COMMANDS>),
        (0x801d_12e8, 2) => (0x449d_ca86_db62_2f4c, init::limit),
        (0x801d_12f0, 2) => (0x9466_e9df_1100_31f2, init::aligned),
        (0x801d_1300, 3) => (0xa471_482f_5c5c_75c0, init::fits::<32>),
        (0x801d_131c, 2) => (0x69b2_ad61_fb7c_e8ef, init::reserve::<32>),
        (0x801d_1324, 3) => (0xd2c5_6028_2ef3_cd8e, init::publish::<DEVICE>),
        (0x801d_1344, 3) => (0x005c_d521_051d_84a4, init::available),
        (0x801d_1358, 3) => (0x0356_7831_b0b5_5a77, init::ready),
        (0x801d_1364, 32) => (0x3a14_15f2_6e5a_17ab, init::contexts),
        (0x801d_13e8, 3) => (0x1206_845f_2527_d451, init::open),
        (0x801d_13f4, 3) => (0x929b_58ee_8945_f05d, init::handle),
        (0x801d_1400, 2) => (0xfb73_811c_d9b9_e61a, init::done),
        (0x801d_147c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801d_2470, 20) => (0x1898_9f64_d2ea_de34, command::inquiry),
        (0x801d_24e4, 4) => (0x576a_3ce8_7a52_3ab0, magic::<6, 5>),
        (0x801d_2504, 7) => (0xfd3a_9e89_aa32_c22a, command::claim::<6, 4, 10, 9>),
        (0x801d_2528, 9) => (0x13ad_dd7d_6509_14d5, command::advance::<false, false>),
        (0x801d_2554, 17) => (0xfdac_997d_36a3_5db1, command::submit::<INQUIRY, false>),
        (0x801d_2598, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_25c0>),
        (0x801d_25c0, 7) => (0x33c8_c9b8_5f78_c245, command::done),
        (0x801d_2f20, 9) => (0x5f77_1b02_1542_7fef, command::read),
        (0x801d_2f58, 13) => (0x2d0d_023a_9487_214d, command::read_context),
        (0x801d_2fac, 4) => (0x1bea_ef19_a4e0_6364, magic::<8, 7>),
        (0x801d_2fcc, 7) => (0xcd2d_559f_e81c_180e, command::claim::<8, 6, 12, 11>),
        (0x801d_2fe8, 12) => (0xb2bc_a35f_40aa_6cf9, command::advance::<true, true>),
        (0x801d_2ff0, 10) => (0x1b73_7b26_a7a4_2c39, command::advance::<true, false>),
        (0x801d_3018, 29) => (0x7f20_14e8_da12_7f96, command::submit::<READ, true>),
        (0x801d_3020, 27) => (0x3dc5_693b_a6bd_1822, command::submit::<READ, false>),
        (0x801d_308c, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_30b4>),
        (0x801d_30b4, 7) => (0x33c8_c9b8_5f78_c245, command::done),
        (0x801d_36e0, 2) => (0xe6ab_012b_1225_7434, command::ack),
        (0x801d_36f0, 2) => (0xe6ab_012b_1225_7434, command::ack),
        (0x801d_3700, 12) => (0x8e63_f217_bd5a_9585, command::cover),
        (0x801d_3738, 17) => (0x19ae_6d1a_dc44_ba8b, command::cover_context),
        (0x801d_379c, 4) => (0x576a_3ce8_7a52_3ab0, magic::<6, 5>),
        (0x801d_37bc, 7) => (0xa69d_4e7a_4ca3_f445, command::claim::<6, 3, 9, 4>),
        (0x801d_37e0, 17) => (0x4938_31ec_0242_eb54, command::submit::<CLEAR, false>),
        (0x801d_3824, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_384c>),
        (0x801d_384c, 7) => (0x33c8_c9b8_5f78_c245, command::done),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn sda(c: &Cpu, offset: u32) -> u32 {
    c.gpr[13].wrapping_sub(offset)
}

fn magic<const BASE: usize, const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tag = word(m, c.gpr[BASE].wrapping_add(12))?;
    // Preserve the adjusted high half and unsigned comparison on corrupt slots.
    let adjusted = tag.wrapping_add(0x0115_0000);
    c.gpr[REG] = tag;
    c.gpr[0] = adjusted;
    branch(
        c,
        adjusted.cmp(&(MAGIC & 0xffff)),
        tag == MAGIC,
        c.pc + 32,
        16,
    )
}
