//! E1 AX auxiliary banks, callback registration and output frames.
//! Mirrors the interfaces in src/audio/ax.rs. A checked helper stops at
//! each call or poll, including when a callback can redirect the buffers.
use super::{compare, store, word, Cpu, Mem, Native};

mod bus;
mod output;
use bus::*;
use output::*;
#[cfg(test)]
mod tests;

const FRAME_CALLBACK: u32 = 0x50dc;
const TIME: u32 = 0x801b_5f80;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801a_06d0, 3) => (0xcd24_dde1_f0a9_846f, present::<0>),
        (0x801a_06dc, 7) => (0x08b5_0860_c60f_9d76, pointer::<0, true>),
        (0x801a_06f8, 3) => (0xddab_fbe8_0033_e302, null),
        (0x801a_0710, 7) => (0xcd78_887b_e392_4a52, pointer::<0, false>),
        (0x801a_07b0, 3) => (0x2b95_91af_23d1_eb6b, present::<1>),
        (0x801a_07bc, 7) => (0xf95b_0081_e1bb_0b28, pointer::<1, true>),
        (0x801a_07d8, 3) => (0xddab_fbe8_0033_e302, null),
        (0x801a_07f0, 7) => (0x5b60_8389_46d7_d6e4, pointer::<1, false>),
        (0x801a_0890, 3) => (0x6ee9_e516_bfd3_b137, present::<2>),
        (0x801a_089c, 7) => (0x95b9_0a15_534c_3f5c, pointer::<2, true>),
        (0x801a_08b8, 3) => (0xddab_fbe8_0033_e302, null),
        (0x801a_08d0, 7) => (0xe593_98e3_8447_bb20, pointer::<2, false>),
        (0x801a_08f0, 32) => (0x1af3_e8bd_8720_a17b, enter_aux),
        (0x801a_0970, 3) => (0x19d8_a043_83e4_adb0, layout::<0>),
        (0x801a_09d0, 10) => (0x213a_b35a_3477_ae9c, prepare::<0>),
        (0x801a_09f8, 5) => (0x817d_c7ba_1c88_72ad, invoke::<0>),
        (0x801a_0a0c, 3) => (0x739a_a81a_abd3_1003, sync::<0>),
        (0x801a_0a1c, 5) => (0x53fb_b02b_a43a_db49, dirty::<0>),
        (0x801a_0a30, 6) => (0xdb2f_f95f_c023_4016, clear::<0>),
        (0x801a_0a48, 3) => (0x4d74_25ab_d01f_46fb, flush::<0>),
        (0x801a_0a54, 6) => (0xf3d6_ed89_7e46_db7f, probe::<1, true>),
        (0x801a_0a60, 3) => (0x2b96_19af_23d2_d283, probe::<1, false>),
        (0x801a_0a6c, 3) => (0x19d8_a443_83e4_b47c, layout::<1>),
        (0x801a_0ad0, 11) => (0x42f8_4d72_d517_ff3d, prepare::<1>),
        (0x801a_0afc, 5) => (0x4966_4a5c_460b_8011, invoke::<1>),
        (0x801a_0b10, 3) => (0xfd83_e2cc_053e_8bb0, sync::<1>),
        (0x801a_0b20, 5) => (0xb75f_89a0_4a9e_e4b9, dirty::<1>),
        (0x801a_0b34, 7) => (0x46a6_7b3a_06a9_f672, clear::<1>),
        (0x801a_0b50, 3) => (0x4d7e_6dab_d028_15d8, flush::<1>),
        (0x801a_0b5c, 6) => (0x59fe_7226_ca45_2fbb, probe::<2, true>),
        (0x801a_0b68, 3) => (0x6ee9_a516_bfd3_4477, probe::<2, false>),
        (0x801a_0b74, 3) => (0x32fe_9c47_05bc_63d9, layout::<2>),
        (0x801a_0b80, 11) => (0xba5c_3d5f_be7a_579c, prepare::<2>),
        (0x801a_0bac, 5) => (0x80c5_4398_dfa6_90c5, invoke::<2>),
        (0x801a_0bc0, 3) => (0x6cfb_a32e_a2f4_e9fc, sync::<2>),
        (0x801a_0bd0, 3) => (0xf194_c90e_7d3d_52fe, recheck),
        (0x801a_0bdc, 5) => (0xb37d_a5e6_6603_b065, dirty::<2>),
        (0x801a_0bf0, 7) => (0x5959_026e_9cf7_c869, clear::<2>),
        (0x801a_0c0c, 3) => (0x3f69_6007_4eb7_2f3f, flush::<2>),
        (0x801a_0c18, 32) => (0x7abd_0602_e1b6_53d7, rotate::<true>),
        (0x801a_0c24, 30) => (0x64b1_c5d6_c5fe_fc25, rotate::<false>),
        (0x801a_0ca0, 8) => (0xed60_0bfa_e717_d8b1, register::<false>),
        (0x801a_0cc0, 5) => (0x4b0d_27ad_8705_3834, install::<0>),
        (0x801a_0cd4, 4) => (0xd10b_0db8_8a5e_eb15, mark::<0>),
        (0x801a_0ce4, 2) => (0x276c_2f22_7bd4_9df8, restore),
        (0x801a_0cec, 6) => (0x0280_b9c9_e958_a81e, return_pair::<false>),
        (0x801a_0d10, 8) => (0xed60_9bfa_e718_cd61, register::<false>),
        (0x801a_0d30, 5) => (0x3faa_a883_a981_cad4, install::<1>),
        (0x801a_0d44, 4) => (0x21a1_c292_3e2e_1e09, mark::<1>),
        (0x801a_0d54, 2) => (0x276c_9f22_7bd5_5c48, restore),
        (0x801a_0d5c, 6) => (0x0280_b9c9_e958_a81e, return_pair::<false>),
        (0x801a_0d80, 8) => (0xed6a_1bfa_e720_4866, register::<false>),
        (0x801a_0da0, 5) => (0xcfd6_a29f_5e59_0cf4, install::<2>),
        (0x801a_0db4, 4) => (0x5cea_4633_0f4a_3aa8, mark::<2>),
        (0x801a_0dc4, 2) => (0x2770_9722_7bd9_3787, restore),
        (0x801a_0dcc, 6) => (0x0280_b9c9_e958_a81e, return_pair::<false>),
        (0x801a_0df0, 5) => (0x47c8_c48f_4438_46b2, read_pair::<0>),
        (0x801a_0e10, 5) => (0x3a88_c533_83e9_1242, read_pair::<1>),
        (0x801a_0e30, 5) => (0x7953_fc51_b368_b6c2, read_pair::<2>),
        (0x801a_0e50, 2) => (0x0201_7f9c_b44b_ee8a, command_cycles),
        (0x801a_0e60, 12) => (0x28fc_ac5d_2180_1a9d, command_buffer),
        (0x801a_1940, 9) => (0xbfd4_890c_25c3_a506, enter_output),
        (0x801a_1964, 4) => (0x63fd_08ff_6d0c_1d57, start_time),
        (0x801a_1974, 6) => (0x222c_8f47_39cb_4db9, budget),
        (0x801a_1998, 2) => (0xef16_122b_a34d_2cd4, set_budget),
        (0x801a_19a8, 4) => (0xf714_3702_1d28_ed1a, send_header),
        (0x801a_19bc, 2) => (0xad47_02a9_20d7_4171, poll),
        (0x801a_19c4, 2) => (0x5eb2_f128_2e97_8fe3, send_buffer),
        (0x801a_19d0, 2) => (0xad47_02a9_20d7_4171, poll),
        (0x801a_19e0, 4) => (0xf93c_1d12_a9d2_c019, stamp_and_call::<8, 0x801a_08f0>),
        (0x801a_19f4, 3) => (0xb5d5_b4b2_9887_49a4, after_aux),
        (0x801a_1a00, 5) => (0x4894_5a01_eb8d_27fb, check_frame_callback),
        (0x801a_1a14, 2) => (0xffb2_1942_eb59_43fb, invoke_frame),
        (0x801a_1a20, 18) => (0xcfd6_e0e5_4b28_b685, routes),
        (0x801a_1a68, 5) => (0x7c88_210b_862d_f699, cursors::<true>),
        (0x801a_1a6c, 4) => (0x6a7a_4f42_4760_73a1, cursors::<false>),
        (0x801a_1a7c, 3) => (0x3649_3f21_02ac_1ad2, overrun),
        (0x801a_1a88, 9) => (0xeb90_b799_acc8_5f2f, mix::<true>),
        (0x801a_1a8c, 8) => (0x7325_6ce0_c462_e5aa, mix::<false>),
        (0x801a_1aac, 6) => (0x2661_8d57_3edb_550a, advance),
        (0x801a_1ae8, 8) => (0x3734_a91a_def0_4809, program_dma),
        (0x801a_1b0c, 4) => (0x7fdb_b6cb_49c9_84ee, stamp_and_call::<40, 0x801a_25b0>),
        (0x801a_1b1c, 2) => (0xc423_af15_b1b6_3bc9, counter),
        (0x801a_1b24, 2) => (0xd773_50b6_4e47_741b, check_trace),
        (0x801a_1b80, 8) => (0xc193_fa53_3782_7ec7, leave_output),
        (0x801a_1ba0, 6) => (0x8c85_90de_3294_813a, interrupt::<false>),
        (0x801a_1bb8, 3) => (0xb742_0cc4_21a2_bdc4, state),
        (0x801a_1bc4, 3) => (0xf146_c2b4_5890_e5bd, dispatch),
        (0x801a_1be8, 3) => (0xaf79_e384_4cf3_0398, mode),
        (0x801a_1c40, 4) => (0xa871_f178_9ae4_82fa, return_interrupt::<false>),
        (0x801a_1c50, 3) => (0xf9ea_88f6_4980_8d58, initialized),
        (0x801a_1c60, 6) => (0x810d_ae2d_fcae_13a6, interrupt::<true>),
        (0x801a_1c9c, 6) => (0x037a_03b3_3297_1e25, return_interrupt::<true>),
        (0x801a_1fd0, 8) => (0x6066_72f8_6b1d_e52e, register::<true>),
        (0x801a_1ff0, 2) => (0x96c2_22e4_f8c3_8fa0, install_frame),
        (0x801a_1ff8, 7) => (0x9ecc_a547_0f01_542b, return_pair::<true>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn sda(c: &Cpu, offset: u32) -> u32 {
    c.gpr[13].wrapping_sub(offset)
}

fn call(c: &mut Cpu, target: u32, bytes: u32) -> Option<u32> {
    c.lr = c.pc + bytes;
    c.calls += 1;
    Some(target)
}

fn save<const N: usize>(c: &mut Cpu, m: &mut Mem, size: u32) -> Option<()> {
    let sp = c.gpr[1].wrapping_sub(size);
    m.ram(sp, size as usize + 8)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + size + 4, c.lr).unwrap();
    for i in 0..N {
        m.write_u32(sp + size - 4 * (i as u32 + 1), c.gpr[31 - i])
            .unwrap();
    }
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    Some(())
}

fn restore_frame<const N: usize>(c: &mut Cpu, m: &Mem, size: u32) -> Option<u32> {
    let top = c.gpr[1].wrapping_add(size);
    let saved = top.wrapping_sub(4 * N as u32);
    m.ram(saved, 4 * N + 8)?;
    let link = word(m, top.wrapping_add(4))?;
    for i in 0..N {
        c.gpr[32 - N + i] = word(m, saved + 4 * i as u32).unwrap();
    }
    c.gpr[1] = top;
    c.gpr[0] = link;
    c.lr = link;
    Some(link & !3)
}

fn register<const FRAME: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = sda(c, FRAME_CALLBACK);
    if FRAME {
        m.ram(slot, 4)?;
    }
    save::<2>(c, m, 16)?;
    if FRAME {
        c.gpr[30] = c.gpr[3];
        c.gpr[31] = word(m, slot).unwrap();
    } else {
        c.gpr[30] = c.gpr[4];
        c.gpr[31] = c.gpr[3];
    }
    call(c, 0x801b_1140, 32)
}

fn install_frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, FRAME_CALLBACK), c.gpr[30])?;
    call(c, 0x801b_1180, 8)
}

fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_1180, 8)
}

fn return_pair<const FRAME: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let previous = c.gpr[31];
    let target = restore_frame::<2>(c, m, 16)?;
    if FRAME {
        c.gpr[3] = previous;
    }
    Some(target)
}

fn command_cycles(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, sda(c, 0x511c))?;
    Some(c.lr & !3)
}

fn command_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const BASE: u32 = 0x8037_bea0;
    let ptr = sda(c, 0x5114);
    m.ram(ptr, 8)?;
    let i = word(m, ptr + 4)?;
    let next = i.wrapping_add(1) & 1;
    let current = i << 7;
    let following = BASE + (next << 7);
    m.write_u32(ptr + 4, next).unwrap();
    m.write_u32(ptr, following).unwrap();
    c.gpr[0] = following;
    c.gpr[3] = BASE.wrapping_add(current);
    c.gpr[4] = BASE;
    c.gpr[5] = current;
    Some(c.lr & !3)
}
