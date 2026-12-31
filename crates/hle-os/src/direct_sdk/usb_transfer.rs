//! E1 USB device setup, asynchronous transfer wrappers and completion.
//! Follow the boundaries in src/runtime/input.rs. Local records own their
//! fields for one block only, since a call may update the guest record.
use super::{compare, store, word, Cpu, Mem, Native};

mod request;
use request::*;
#[cfg(test)]
mod tests;

const MESSAGES: u32 = 0x8034_5788;
const FLUSH: u32 = 0x801a_c470;
const INVALIDATE: u32 = 0x801a_c440;
const COMPLETE: u32 = 0x801e_ec10;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801e_eb00, 10) => (0xee73_20fe_28a3_d0f1, open_library),
        (0x801e_eb28, 4) => (0x307f_19d0_5d95_0b55, heap_ready),
        (0x801e_eb48, 3) => (0x0537_5977_7673_e7e0, arena_ready),
        (0x801e_eb58, 2) => (0xfb85_6f9f_ec5b_dff8, start),
        (0x801e_eb60, 6) => (0xb248_6300_beac_7574, size),
        (0x801e_eb7c, 5) => (0x94de_90ea_2396_6922, fits),
        (0x801e_eba8, 3) => (0x4a08_bb2b_82a0_aba1, create_heap),
        (0x801e_ebb4, 3) => (0x7780_e7e5_8e9a_d309, save_heap),
        (0x801e_ebd0, 2) => (0x724f_3442_70ac_8a1d, restore),
        (0x801e_ebd8, 8) => (0xf5bc_f4c2_d6e3_c7d7, library_return),
        (0x801e_ec10, 5) => (0x8c59_930b_2d95_3d88, enter::<32, 0x802d_cd70>),
        (0x801e_ec24, 7) => (0x33c0_c301_7b06_c5dc, completed),
        (0x801e_ec44, 3) => (0xcb0b_4a12_0093_f160, log_count),
        (0x801e_ec54, 4) => (0xb520_997c_d120_2789, count),
        (0x801e_ec64, 2) => (0x295f_d19f_63e9_32a2, seven),
        (0x801e_ec84, 3) => (0x296d_dda3_7faf_8d41, begin),
        (0x801e_ec90, 4) => (0xea87_d64e_91d9_4cbe, log_buffer),
        (0x801e_eca4, 3) => (0x4da1_cd9f_d084_0604, release_buffer),
        (0x801e_ecb0, 3) => (0x9af0_8603_1dd0_be7e, free::<30>),
        (0x801e_ecbc, 2) => (0x9f50_4ea9_19e2_88bc, free_result::<0x801e_ecdc>),
        (0x801e_ecdc, 5) => (0xeae5_7560_72ba_a9e6, more::<true>),
        (0x801e_ece4, 3) => (0xc017_ce67_17ea_7f8a, more::<false>),
        (0x801e_ecf0, 6) => (0xfc40_c0c1_1ed5_1391, log_callback),
        (0x801e_ed0c, 3) => (0xc435_7ff8_c2e5_60b2, callback),
        (0x801e_ed18, 4) => (0x6dce_5b1e_d711_e7c3, invoke),
        (0x801e_ed5c, 2) => (0x04b0_c0dd_c207_11bb, zero::<27, 0x801e_ed90, 0x801e_ed64>),
        (0x801e_ed64, 3) => (0xf824_88d9_c4cc_e5ad, free::<27>),
        (0x801e_ed70, 2) => (0x9f50_4ea9_19e2_88bc, free_result::<0x801e_ed90>),
        (0x801e_ed90, 3) => (0xb2ee_beba_d336_bd27, leave::<26, 32, 0x802d_cdbc>),
        (0x801e_ed9c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801e_edb0, 5) => (0x8cb1_ef0b_2de0_4fb2, enter::<32, 0x802d_cd70>),
        (0x801e_edc4, 9) => (0x53e7_eb00_0d0a_2c31, device),
        (0x801e_edf0, 4) => (0xb427_0f11_b0bd_2610, allocate::<128>),
        (0x801e_ee00, 3) => (0x7473_0791_888a_255a, allocated::<29, 0x801e_ee24>),
        (0x801e_ee24, 2) => (0x5b2a_020e_6ec9_a8e4, zero::<29, 0x801e_ee2c, 0x801e_ee40>),
        (0x801e_ee40, 4) => (0xbdf3_18f9_a619_2397, clear::<29>),
        (0x801e_ee50, 7) => (0xf63e_d164_6245_8520, format_name),
        (0x801e_ee70, 3) => (0x686d_69f8_91b4_4f57, log_name),
        (0x801e_ee80, 3) => (0x2dd0_b05f_2fe7_f811, open_device),
        (0x801e_ee8c, 4) => (0xfe61_bd44_ff6e_8a89, log_result::<30, 0x1c4>),
        (0x801e_eea0, 3) => (0xf100_6242_80c8_9dca, publish),
        (0x801e_eeac, 3) => (0xb9b9_794c_e1cf_d220, free::<29>),
        (0x801e_eeb8, 2) => (0x9f50_4ea9_19e2_88bc, free_result::<0x801e_eed8>),
        (0x801e_eed8, 3) => (0xb517_93ce_c460_6a0d, leave::<30, 32, 0x802d_cdbc>),
        (0x801e_eee4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801e_f390, 5) => (0x673d_c213_3f72_6798, enter::<64, 0x802d_cd58>),
        (0x801e_f3a4, 14) => (0xd022_18b0_b206_d6b2, block_args),
        (0x801e_f3dc, 3) => (0x7473_0791_888a_255a, allocated::<29, 0x801e_f400>),
        (0x801e_f400, 4) => (0x3616_e9cb_0862_ad3a, allocate::<32>),
        (0x801e_f410, 3) => (0x02c0_77e6_17e2_f115, allocated::<28, 0x801e_f434>),
        (0x801e_f434, 4) => (0x3616_15cb_0861_44fe, allocate::<32>),
        (0x801e_f444, 3) => (0xa926_d1b6_7a6a_68d4, allocated::<27, 0x801e_f468>),
        (0x801e_f468, 2) => (0x1dca_b616_d89f_8fb5, zero::<29, 0x801e_f480, 0x801e_f470>),
        (0x801e_f470, 2) => (0x49f8_cdc0_80e4_c1be, zero::<28, 0x801e_f480, 0x801e_f478>),
        (0x801e_f478, 2) => (0xdde1_28d0_9772_e8ce, zero::<27, 0x801e_f480, 0x801e_f494>),
        (0x801e_f494, 13) => (0x47f6_2589_e2ec_0e62, block_vectors),
        (0x801e_f4c8, 3) => (0x7782_7696_c5b8_92aa, flush::<27, 32>),
        (0x801e_f4d4, 3) => (0x52d9_0d37_427f_829e, flush::<29, 96>),
        (0x801e_f4e0, 2) => (0xa089_a486_0424_fd5d, zero::<26, 0x801e_f4e8, 0x801e_f518>),
        (0x801e_f518, 4) => (0xb475_0b11_b0ff_4095, allocate::<128>),
        (0x801e_f528, 3) => (0xd2e4_4839_3b93_5347, allocated::<26, 0x801e_f54c>),
        (0x801e_f54c, 2) => (0xa089_7886_0424_b299, zero::<26, 0x801e_f554, 0x801e_f568>),
        (0x801e_f568, 4) => (0xd998_f9fb_520c_b2e2, clear::<26>),
        (0x801e_f578, 6) => (0x8250_ac89_36e3_66f1, bind::<false>),
        (0x801e_f594, 16) => (0x5959_24ff_858e_51bd, submit_block),
        (0x801e_f5d4, 3) => (0x070f_b05a_14d3_161d, submitted),
        (0x801e_f6cc, 3) => (0xfc9e_b1c0_ffdb_5371, leave::<30, 64, 0x802d_cda4>),
        (0x801e_f6d8, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x801e_f6f0, 5) => (0x8c92_bb0b_2dc5_46c7, enter::<32, 0x802d_cd70>),
        (0x801e_f704, 9) => (0xa15b_ee03_e95a_a3ba, prepare::<INVALIDATE>),
        (0x801e_f728, 9) => (0xc56b_4891_91ab_867f, request::<2>),
        (0x801e_f74c, 2) => (0x6c0b_8a27_112d_e1a0, unwind::<32, 0x802d_cdbc>),
        (0x801e_f754, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801e_f770, 5) => (0x8c9e_2b0b_2dd0_0c9c, enter::<32, 0x802d_cd70>),
        (0x801e_f784, 9) => (0xa157_ea03_e956_b417, prepare::<INVALIDATE>),
        (0x801e_f7a8, 2) => (0xe7a7_9b93_94fc_c05d, short_length),
        (0x801e_f7b0, 9) => (0x91ec_d301_ca0f_3e21, request::<1>),
        (0x801e_f7f8, 2) => (0x6c01_4627_1125_198f, unwind::<32, 0x802d_cdbc>),
        (0x801e_f800, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801e_f810, 5) => (0x8c9d_8b0b_2dce_fcbc, enter::<32, 0x802d_cd70>),
        (0x801e_f824, 9) => (0xa158_9a03_e957_df27, prepare::<FLUSH>),
        (0x801e_f848, 2) => (0xe7a7_9b93_94fc_c05d, short_length),
        (0x801e_f850, 9) => (0x91ec_3301_ca0e_2e41, request::<1>),
        (0x801e_f898, 2) => (0x6c00_e627_1124_766f, unwind::<32, 0x802d_cdbc>),
        (0x801e_f8a0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801e_f8b0, 5) => (0x8f8e_702d_4acd_d9d9, enter::<80, 0x802d_cd40>),
        (0x801e_f8c4, 14) => (0x0aae_9216_9485_b42d, control_args),
        (0x801e_f904, 2) => (0x77f0_da6d_54c5_5ab8, aligned),
        (0x801e_f920, 4) => (0x581f_a51e_a6d4_d309, allocate::<224>),
        (0x801e_f930, 3) => (0xf5bb_ee5a_0b01_be23, allocated::<30, 0x801e_f954>),
        (0x801e_f954, 4) => (0x35fe_edcb_084e_2225, allocate::<32>),
        (0x801e_f964, 3) => (0x7473_0791_888a_255a, allocated::<29, 0x801e_f988>),
        (0x801e_f988, 4) => (0x35fe_b1cb_084d_bc31, allocate::<32>),
        (0x801e_f998, 3) => (0x02c0_77e6_17e2_f115, allocated::<28, 0x801e_f9bc>),
        (0x801e_f9bc, 4) => (0x3602_79cb_0851_45e0, allocate::<32>),
        (0x801e_f9cc, 3) => (0xa926_d1b6_7a6a_68d4, allocated::<27, 0x801e_f9f0>),
        (0x801e_f9f0, 4) => (0x3602_d5cb_0851_e234, allocate::<32>),
        (0x801e_fa00, 3) => (0xd2e4_4839_3b93_5347, allocated::<26, 0x801e_fa24>),
        (0x801e_fa24, 4) => (0x3602_a1cb_0851_89d8, allocate::<32>),
        (0x801e_fa34, 3) => (0x5632_efdb_9aaa_159e, allocated::<25, 0x801e_fa58>),
        (0x801e_fa58, 4) => (0x3601_ddcb_0850_3ccc, allocate::<32>),
        (0x801e_fa68, 3) => (0x8dfb_6035_1201_8c59, allocated::<24, 0x801e_fa8c>),
        (0x801e_fa8c, 2) => (0x1dca_9616_d89f_5955, zero::<29, 0x801e_fac4, 0x801e_fa94>),
        (0x801e_fa94, 2) => (0x49f8_edc0_80e4_f81e, zero::<28, 0x801e_fac4, 0x801e_fa9c>),
        (0x801e_fa9c, 2) => (0x04b0_b4dd_c206_fd57, zero::<27, 0x801e_fac4, 0x801e_faa4>),
        (0x801e_faa4, 2) => (0xdde8_fc7d_9a4f_2af0, zero::<26, 0x801e_fac4, 0x801e_faac>),
        (0x801e_faac, 2) => (0xb1fb_9ff2_794e_ab51, zero::<25, 0x801e_fac4, 0x801e_fab4>),
        (0x801e_fab4, 2) => (0x8ddd_e367_36b8_906a, zero::<24, 0x801e_fac4, 0x801e_fabc>),
        (0x801e_fabc, 2) => (0x61f8_6289_1894_6085, zero::<30, 0x801e_fac4, 0x801e_fad8>),
        (0x801e_fad8, 26) => (0x7cf1_4da1_1207_2b9e, control_vectors),
        (0x801e_fb40, 3) => (0x1dcb_c27b_8ad6_5428, flush::<28, 32>),
        (0x801e_fb4c, 3) => (0x777b_1696_c5b1_d0dc, flush::<27, 32>),
        (0x801e_fb58, 3) => (0x1d72_a1ec_e621_8090, flush::<26, 32>),
        (0x801e_fb64, 3) => (0x645b_e066_022c_0834, flush::<25, 32>),
        (0x801e_fb70, 3) => (0x5e11_fd60_7901_7ba5, flush::<24, 32>),
        (0x801e_fb7c, 3) => (0x0c89_1eb8_6330_94f9, flush::<30, 224>),
        (0x801e_fb88, 2) => (0x60ab_a20a_2e36_bbf1, zero::<14, 0x801e_fb90, 0x801e_fbb0>),
        (0x801e_fbb0, 4) => (0xb449_5311_b0da_8002, allocate::<128>),
        (0x801e_fbc0, 3) => (0xef8d_a189_4259_4e53, allocated::<14, 0x801e_fbe4>),
        (0x801e_fbe4, 2) => (0x60ab_ce0a_2e37_06b5, zero::<14, 0x801e_fbec, 0x801e_fc00>),
        (0x801e_fc00, 4) => (0xdeac_9478_aa62_2ff7, clear::<14>),
        (0x801e_fc10, 6) => (0x7f83_14dc_b99d_c53a, bind::<true>),
        (0x801e_fc2c, 20) => (0x10a0_7d1a_5dc2_17a6, submit_control),
        (0x801e_fc7c, 4) => (0xae97_47bd_65dd_5b70, log_result::<15, 0x514>),
        (0x801e_fc90, 2) => (0x8cb3_5254_b7b7_19a9, control_result),
        (0x801e_fe38, 3) => (0x8873_9fa5_018f_7bca, leave::<15, 80, 0x802d_cd8c>),
        (0x801e_fe44, 4) => (0x80c8_f543_e281_6d7a, finish::<80>),
        (0x801e_fe60, 5) => (0x6777_fe13_3fa4_45d3, enter::<64, 0x802d_cd64>),
        (0x801e_fe74, 12) => (0x7c29_54ee_44f0_a26d, prepare_control),
        (0x801e_fea4, 12) => (0x7515_ba83_562e_f4e8, request_control),
        (0x801e_fed4, 2) => (0x2b9b_ae16_0d3e_13b4, unwind::<64, 0x802d_cdb0>),
        (0x801e_fedc, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn call(c: &mut Cpu, target: u32, bytes: u32) -> Option<u32> {
    c.lr = c.pc + bytes;
    c.calls += 1;
    Some(target)
}

// The following variadic call is a separate dispatch. Clear only CR bit 6.
fn trace(c: &mut Cpu, bytes: u32) -> Option<u32> {
    c.cr &= !(1 << 25);
    Some(c.pc + bytes)
}

fn enter<const FRAME: u32, const SAVE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(FRAME);
    m.ram(sp, FRAME as usize + 8)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + FRAME + 4, c.lr).unwrap();
    c.gpr[0] = c.lr;
    c.gpr[11] = c.gpr[1];
    c.gpr[1] = sp;
    call(c, SAVE, 20)
}

fn leave<const RESULT: usize, const FRAME: u32, const RESTORE: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[RESULT];
    c.gpr[11] = c.gpr[1].wrapping_add(FRAME);
    call(c, RESTORE, 12)
}

fn unwind<const FRAME: u32, const RESTORE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(FRAME);
    call(c, RESTORE, 8)
}

fn finish<const FRAME: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_add(FRAME);
    let lr = word(m, sp.wrapping_add(4))?;
    c.gpr[0] = lr;
    c.gpr[1] = sp;
    c.lr = lr;
    Some(lr & !3)
}

fn zero<const R: usize, const YES: u32, const NO: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[R] as i32;
    compare(c, value.cmp(&0));
    Some(if value == 0 { YES } else { NO })
}

fn heap(c: &Cpu, m: &Mem) -> Option<u32> {
    word(m, c.gpr[13].wrapping_sub(0x5de0))
}

fn open_library(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(32);
    m.ram(sp, 40)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + 36, c.lr).unwrap();
    for i in (29..=31).rev() {
        m.write_u32(sp + 20 + (i - 29) as u32 * 4, c.gpr[i])
            .unwrap();
    }
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    c.gpr[30] = 0;
    c.gpr[31] = MESSAGES;
    call(c, 0x801b_1140, 40)
}

fn heap_ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = heap(c, m)?;
    c.gpr[29] = c.gpr[3];
    c.gpr[4] = id;
    compare(c, (id as i32).cmp(&-1));
    Some(if id == u32::MAX {
        0x801e_eb48
    } else {
        0x801e_eb38
    })
}

fn arena_ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = word(m, c.gpr[13].wrapping_sub(0x4b60))?;
    zero::<0, 0x801e_eb54, 0x801e_eba8>(c, m)
}

fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4b60), c.gpr[3])?;
    call(c, 0x8022_4360, 8)
}

fn size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = word(m, c.gpr[13].wrapping_sub(0x4b60))?;
    store(m, c.gpr[13].wrapping_sub(0x4b5c), c.gpr[3])?;
    c.gpr[6] = c.gpr[3];
    c.gpr[3] = c.gpr[31].wrapping_add(0x3c);
    c.gpr[4] = 128;
    c.gpr[5] = base;
    trace(c, 24)
}

fn fits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let end = word(m, c.gpr[13].wrapping_sub(0x4b60))?.wrapping_add(0x4000);
    let limit = word(m, c.gpr[13].wrapping_sub(0x4b5c))?;
    c.gpr[0] = limit;
    c.gpr[3] = end;
    compare(c, end.cmp(&limit));
    Some(if end > limit {
        0x801e_eb90
    } else {
        0x801e_eba4
    })
}

fn create_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x4b60))?;
    c.gpr[4] = 0x4000;
    call(c, 0x8022_5d80, 12)
}

fn save_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x5de0), c.gpr[3])?;
    let id = c.gpr[3] as i32;
    compare(c, id.cmp(&0));
    Some(if id < 0 { 0x801e_ebc0 } else { 0x801e_ebd0 })
}

fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, 0x801b_1180, 8)
}

fn library_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let saved = [
        word(m, sp.wrapping_add(20))?,
        word(m, sp.wrapping_add(24))?,
        word(m, sp.wrapping_add(28))?,
    ];
    let target = finish::<32>(c, m)?;
    c.gpr[3] = c.gpr[30];
    c.gpr[29..].copy_from_slice(&saved);
    Some(target)
}

fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[6];
    c.gpr[29] = 0;
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = MESSAGES;
    zero::<6, 0x801e_ede8, 0x801e_edf0>(c, m)
}

fn allocate<const SIZE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = heap(c, m)?;
    c.gpr[4] = SIZE;
    c.gpr[5] = 32;
    call(c, 0x8022_60b0, 16)
}

fn allocated<const R: usize, const SUCCESS: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[3] as i32;
    c.gpr[R] = result as u32;
    compare(c, result.cmp(&0));
    Some(if result == 0 { c.pc + 12 } else { SUCCESS })
}

fn clear<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R];
    c.gpr[4] = 0;
    c.gpr[5] = 128;
    call(c, 0x8000_46b4, 16)
}

fn format_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(64);
    c.gpr[4] = 64;
    c.gpr[5] = c.gpr[31].wrapping_add(0x19c);
    c.gpr[6] = c.gpr[26];
    c.gpr[7] = c.gpr[27];
    c.gpr[8] = c.gpr[30];
    trace(c, 28)
}

fn log_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0x1b0);
    c.gpr[4] = c.gpr[29].wrapping_add(64);
    trace(c, 12)
}

fn open_device(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(64);
    c.gpr[4] = 0;
    call(c, 0x8022_4c70, 12)
}

fn log_result<const R: usize, const OFFSET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[R] = c.gpr[3];
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = c.gpr[31].wrapping_add(OFFSET);
    trace(c, 16)
}

fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[28], c.gpr[30])?;
    zero::<29, 0x801e_eed8, 0x801e_eeac>(c, m)
}

fn completed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    c.gpr[31] = MESSAGES;
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = MESSAGES + 0x88;
    trace(c, 28)
}

fn buffer_count(c: &Cpu, m: &Mem) -> Option<u32> {
    word(m, c.gpr[27].wrapping_add(0x34))
}

fn log_count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = buffer_count(c, m)?;
    c.gpr[3] = c.gpr[31].wrapping_add(0xa8);
    trace(c, 12)
}

fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = buffer_count(c, m)?;
    let index = n.wrapping_sub(2);
    c.gpr[3] = n;
    c.gpr[0] = index;
    compare(c, index.cmp(&2));
    Some(if index <= 2 { 0x801e_ec84 } else { 0x801e_ec64 })
}

fn seven(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[3];
    compare(c, n.cmp(&7));
    Some(if n == 7 { 0x801e_ec84 } else { 0x801e_ec6c })
}

fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = 0;
    c.gpr[29] = c.gpr[27];
    Some(0x801e_ece4)
}

fn log_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[5] = word(m, c.gpr[29].wrapping_add(0x14))?;
    c.gpr[4] = c.gpr[28];
    c.gpr[3] = c.gpr[31].wrapping_add(0xf0);
    trace(c, 16)
}

fn release_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[30] = word(m, c.gpr[29].wrapping_add(0x14))?;
    zero::<30, 0x801e_ecdc, 0x801e_ecb0>(c, m)
}

fn free<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = heap(c, m)?;
    c.gpr[4] = c.gpr[R];
    call(c, 0x8022_60c0, 12)
}

fn free_result<const SUCCESS: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[3] as i32;
    compare(c, result.cmp(&0));
    Some(if result < 0 { c.pc + 8 } else { SUCCESS })
}

fn more<const ADVANCE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = buffer_count(c, m)?;
    if ADVANCE {
        c.gpr[28] = c.gpr[28].wrapping_add(1);
        c.gpr[29] = c.gpr[29].wrapping_add(4);
    }
    c.gpr[0] = n;
    let index = c.gpr[28];
    compare(c, index.cmp(&n));
    Some(if index < n { 0x801e_ec90 } else { 0x801e_ecf0 })
}

struct Callback {
    target: u32,
    argument: u32,
}

impl Callback {
    fn read(m: &Mem, record: u32) -> Option<Self> {
        Some(Self {
            target: word(m, record)?,
            argument: word(m, record.wrapping_add(8))?,
        })
    }
    fn publish(&self, m: &mut Mem, record: u32) -> Option<()> {
        m.ram(record, 12)?;
        m.write_u32(record, self.target).unwrap();
        m.write_u32(record + 8, self.argument).unwrap();
        Some(())
    }
}

fn log_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let record = c.gpr[27];
    let info = Callback::read(m, record)?;
    store(m, record.wrapping_add(0x34), 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[31].wrapping_add(0x128);
    c.gpr[4] = info.target;
    c.gpr[5] = info.argument;
    trace(c, 24)
}

// Tracing can update the callback. The following call uses the newly
// selected target in r12 and separately samples its live argument.
fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[12] = word(m, c.gpr[27])?;
    zero::<12, 0x801e_ed2c, 0x801e_ed18>(c, m)
}

fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = word(m, c.gpr[27].wrapping_add(8))?;
    c.gpr[3] = c.gpr[26];
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, 16)
}
