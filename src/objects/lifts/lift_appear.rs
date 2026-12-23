//! `dLiftAppear_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DLiftAppearC};
use crate::game::stage::*;
use crate::game::layouts::{DLiftAppear};


// ---------------------------------------------------------------------------
// 0x800BFE90
// ---------------------------------------------------------------------------

/// Advances one lift sprite's three-state vertical animation.
///
/// In state `1` the height at `+4` is damped toward the `r2-0x68B8` floor; once
/// it reaches the floor the state becomes `2`. Otherwise the `s16` at `+8` is
/// advanced by `0x1000` and the object's x is computed from the cosine of the
/// scaled angle. State `3` rises the x at `+0` by `r2-0x68A4` and returns to
/// state `0` at the `r2-0x68A0` ceiling.
///
/// # Original
/// - Ghidra: `FUN_800bfe90` at `0x800BFE90` (248 bytes)
/// - Symbol: `dLiftAppear_c::calc_boyon( void )`
/// - Evidence: `work/ghidra/main-gb/export/800bfe90_FUN_800bfe90.c`
/// - observed: the `+10` state byte tests for `1` and `3`,
///   `dVar6 = (double)(param_1[1] - (param_1[1] * [r2-0x68b0] +
///   [r2-0x68ac]));`, the `[r2-0x68b8]` clamp, the `+2` `s16` add of `0x1000`,
///   the `FUN_80237c40` cosine and the `[r2-0x68a4]`/`[r2-0x68a0]` tail.
///
/// # Arguments
/// - `this`: sprite state; byte `+0xA` state, `s16 +8` angle, floats at
///   `+0`/`+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state byte, the angle and the two floats.
///
/// # Safety
/// `this + 0xA` must be readable/writable.
///
/// # Confidence
/// medium - the arithmetic and stores are literal; the GQR fixed-point
/// conversion of the `s16` angle is reproduced as a direct `s16`-to-`f64`
/// conversion.
pub unsafe fn calc_boyon(this: usize) {
    let state = read_u8(this + DLiftAppear::OFFSET_UNK_A);
    if state == 1 {
        let height = read_f32(this + DLiftAppear::OFFSET_UNK_4);
        let floor = read_f32(W100_F_68B8);
        let mut level = height - (height * read_f32(W100_F_68B0) + read_f32(W100_F_68AC));
        if level < floor {
            level = floor;
        }
        let value;
        if level == floor {
            write_u8(this + DLiftAppear::OFFSET_UNK_A, 2);
            value = read_f32(W100_F_68B4);
        } else {
            let angle = (read_u16(this + DLiftAppear::OFFSET_UNK_8) as i16).wrapping_add(0x1000);
            write_u16(this + DLiftAppear::OFFSET_UNK_8, angle as u16);
            // `sth`, `psq_l ..,1,3` (unsigned), then the single `fmuls`.
            let radians = (read_f32(W100_F_68A8) * angle as u16 as f32) as f64;
            let cosine = call1_f64(W100_TRIG_COS, radians) as f32;
            value = read_f32(W100_F_68B4) - level * cosine;
        }
        write_f32(this + DLiftAppear::OFFSET_UNK_4, level);
        DLiftAppearC::at(this).set_unk_0(value);
    } else if state == 3 {
        let mut value = DLiftAppearC::at(this).unk_0() + read_f32(W100_F_68A4);
        if value <= read_f32(W100_F_68A0) {
            write_u8(this + DLiftAppear::OFFSET_UNK_A, 0);
            value = read_f32(W100_F_68B8);
        }
        DLiftAppearC::at(this).set_unk_0(value);
    }
}
