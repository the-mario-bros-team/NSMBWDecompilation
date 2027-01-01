//! Individual E1 SDK instructions reached at a hook, branch or exception
//! boundary. Never run the rest of a routine from one of these bindings.

use super::wpad::call;
use guest_cpu::direct::{instruction, Step};
use guest_cpu::{fast, interp::quantized_load};

#[cfg(test)]
mod tests;

// Match the entire relative branch, including AA and LK. Keep call targets
// shared with the corresponding multi-instruction SDK paths.
fn transfer<const DEST: u32, const LINK: bool>(pc: u32, word: u32) -> Option<Step> {
    let displacement = DEST.wrapping_sub(pc) & 0x03ff_fffc;
    let expected = (18 << 26) | displacement | u32::from(LINK);
    (word == expected).then_some(Step::Native(|c, _| {
        if LINK {
            call(c, DEST, c.pc + 4)
        } else {
            Some(DEST)
        }
    }))
}

fn condition<const BIT: u32, const SET: bool, const DELTA: u32>(word: u32) -> Option<Step> {
    let bo = if SET { 12 } else { 4 };
    let expected = (16 << 26) | (bo << 21) | (BIT << 16) | DELTA;
    (word == expected).then_some(Step::Native(|c, _| {
        Some(c.pc + if c.cr_bit(BIT) == SET { DELTA } else { 4 })
    }))
}

/// Check one live SDK step by address, exact operands and opcode.
///
/// # Original
/// E1 NAND error handling, SDK and runtime branches, NW4R sound-thread
/// callbacks, channel restoration and voice mixing.
/// # Confidence
/// Differential tests cover both branch outcomes, the link register,
/// checked memory accesses, quantization and unavailable floating point.
pub fn select_step(pc: u32, word: u32) -> Option<Step> {
    match pc {
        0x8019_fae8 => transfer::<0x8019_fad0, false>(pc, word),
        0x801d_85c8 | 0x801d_8b20 | 0x801d_9010 => transfer::<0x801d_a570, true>(pc, word),
        0x801d_8b24 => transfer::<0x801d_8b2c, false>(pc, word),
        0x801d_9014 => transfer::<0x801d_901c, false>(pc, word),
        0x801d_9bc0 => transfer::<0x802e_17dc, true>(pc, word),
        0x801d_9c70 => condition::<0, false, 8>(word),
        0x801d_9ce8 => transfer::<0x801d_9cf0, false>(pc, word),
        0x801d_9ec0 => transfer::<0x801d_9ed8, false>(pc, word),
        0x8022_6808 | 0x8022_6d1c | 0x8022_7118 | 0x8022_7468 => condition::<2, true, 16>(word),
        0x8022_7800 => transfer::<0x8022_5410, false>(pc, word),
        0x8022_7988 => transfer::<0x8022_5220, false>(pc, word),
        0x8026_81c4 => transfer::<0x8028_1390, true>(pc, word),
        0x8026_82a8 => transfer::<0x8026_85b0, false>(pc, word),
        0x8026_82f8 => transfer::<0x8026_8328, false>(pc, word),
        0x8026_e520 | 0x8026_e8bc => transfer::<0x8026_f2d0, true>(pc, word),
        0x8026_efdc => transfer::<0x8026_effc, false>(pc, word),
        0x8026_f010 => condition::<0, false, 88>(word),
        0x8026_f01c => condition::<0, false, 40>(word),
        0x8026_f028 => condition::<0, false, 16>(word),
        0x8026_f374 => transfer::<0x8026_f428, false>(pc, word),
        0x8027_1c14 | 0x8027_1ca0 | 0x8027_1ef8 | 0x8027_1f70 | 0x8027_1f98 | 0x8027_1fe4
        | 0x8027_2e70 | 0x8027_2eac | 0x8027_2eb8 | 0x8027_3124 | 0x8027_3160 | 0x8027_316c
        | 0x8027_33d8 | 0x8027_3404 | 0x8027_35f4 => transfer::<0x8027_b5f0, true>(pc, word),
        0x8027_1c4c => transfer::<0x8027_3100, true>(pc, word),
        0x8027_1fa4 => transfer::<0x8027_1fd4, false>(pc, word),
        0x8027_1ff0 => transfer::<0x8027_204c, false>(pc, word),
        0x8027_33b4 => transfer::<0x8027_33ec, false>(pc, word),
        0x8027_3600 => transfer::<0x8027_3a68, false>(pc, word),
        0x8028_90b4 => transfer::<0x8028_90e8, false>(pc, word),
        0x802c_3cf0 => transfer::<0x802d_2f10, true>(pc, word),
        0x802c_3d2c | 0x802c_3d48 => transfer::<0x802c_3d64, false>(pc, word),
        0x802c_3d58 => transfer::<0x802d_3370, true>(pc, word),
        0x802e_1a64 | 0x802e_4488 if word == 0x4e80_0020 => {
            Some(Step::Native(|c, _| Some(c.lr & !3)))
        }
        _ => sound_step(pc, word),
    }
}

const fn operand(op: u32, reg: u32, base: u32, offset: i16) -> u32 {
    (op << 26) | (reg << 21) | (base << 16) | offset as u16 as u32
}

// Use the checked CPU primitives even for stack and small-data accesses.
// Single steps may trap before the first read or fault on either lane.
fn sound_step(pc: u32, word: u32) -> Option<Step> {
    const SAVED_LR: u32 = operand(32, 0, 1, 68);
    const SAVED_PAIR: u32 = operand(56, 31, 1, 56);
    const PUSH: u32 = operand(37, 1, 1, -352);
    const LINK: u32 = 0x7c08_02a6;
    const MIX_SCALE: u32 = operand(48, 2, 2, -0x4574);
    const INDEX: u32 = operand(7, 0, 29, 24);
    const MIX_LEVEL: u32 = operand(48, 0, 28, 172);
    Some(Step::Checked(match (pc, word) {
        (0x8026_3a44, SAVED_LR) => |c, m| instruction::<true>(c, m, SAVED_LR, fast::lwz),
        (0x8026_3a48, SAVED_PAIR) => |c, m| {
            instruction::<true>(c, m, SAVED_PAIR, |c, m, _| {
                c.fpr[31] = quantized_load(c, m, c.gpr[1].wrapping_add(56), 0, false)?;
                Ok(())
            })
        },
        (0x8028_21e0, PUSH) => |c, m| instruction::<true>(c, m, PUSH, fast::stwu),
        (0x8028_21e4, LINK) => |c, m| instruction::<true>(c, m, LINK, fast::mflr),
        (0x8028_21e8, MIX_SCALE) => |c, m| instruction::<true>(c, m, MIX_SCALE, fast::lfs),
        (0x8028_25d8, INDEX) => |c, m| {
            instruction::<true>(c, m, INDEX, |c, _, _| {
                c.gpr[0] = c.gpr[29].wrapping_mul(24);
                Ok(())
            })
        },
        (0x8028_25dc, MIX_LEVEL) => |c, m| instruction::<true>(c, m, MIX_LEVEL, fast::lfs),
        _ => return None,
    }))
}
