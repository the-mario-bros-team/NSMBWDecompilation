//! `daRotBlock_c`: 1 function.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;
use crate::game::layouts::{DActor, DBaseActor, DaRotBlock};


// ---------------------------------------------------------------------------
// 0x800620F0 - diagonal half-extents and position nudge
// ---------------------------------------------------------------------------

/// Nudges the horizontal position and rewrites the diagonal extent record.
///
/// * `+0xAC += 0.5f * a`
/// * `+0xB0 += -0.5f * b`
/// * `+0x318`/`+0x31C = 1.5f * max(a, b)`
/// * `+0x320`/`+0x324 = 0.0f`
/// * `+0x4D0..+0x4DC = (-0.5a, 0.5b, 0.5a, -0.5b)`
/// * `FUN_80062600(this, this + 0x3EC, this + 0x4D0, this + 0x4D0)` stores
///   those three pointers at `+0x3DC`, `+0x3E0`, `+0x3E4`.
///
/// The four floats spilled to `r1+8..r1+0x14` before the call are dead in the
/// image (the callee is 16 bytes and reads only `r3..r6`), so they are not
/// reproduced.
///
/// # Original
/// - Ghidra: `FUN_800620F0` at `0x800620F0` (192 bytes)
/// - Symbol: `daRotBlock_c::rot_block_init( float, float )`
/// - Evidence: `work/ghidra/main-gb/export/800620f0_FUN_800620f0.c`
///
/// # Arguments
/// - `object`: the actor; `+0xAC`/`+0xB0` are the `f32` x/y position.
/// - `a`: first extent (`f1`), the second `fcmpu` operand.
/// - `b`: second extent (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine `f32` field writes and three pointer writes.
///
/// # Confidence
/// high - all four SDA constants were re-read (`0.5`, `-0.5`, `1.5`, `0.0` at
/// `0x8042BAA8..0x8042BAB4`), every `fmuls`/`fadds`/`stfs` operand was decoded
/// from the instructions (the export's `double` parameters are a Ghidra
/// artefact: the arguments arrive in `f1`/`f2` and are used with single
/// precision), and the `fcmpu` + `bc 4,1` pair selects the larger of the two
/// operands (`b` on equality or unordered). Prologue 32 bytes, `blr` at
/// `0x800621AC` (real body 188 bytes; 192 in `functions.tsv` with the pad).
pub unsafe fn rot_block_init(object: usize, a: f32, b: f32) {
    write_f32(
        object + DBaseActor::OFFSET_POS,
        DBaseActor::at(object).pos().x() + F32_HALF_8042BAA8_D * a,
    );
    DBaseActor::at(object).pos().set_y(DBaseActor::at(object).pos().y() + F32_NEG_HALF_8042BAAC_D * b);

    // observed 0x800620FC `fcmpu cr0,f1,f2` + 0x80062128 `bc 4,1`: the branch
    // is taken when `a > b` is false, so `f7 = (a > b) ? a : b`. The `else`
    // arm wins on equality and on unordered (NaN) operands, as `fcmpu` leaves
    // the GT bit clear in both cases.
    let max = if a > b { a } else { b };
    let extent = F32_ONE_AND_HALF_8042BAB0_D * max;
    DActor::at(object).visible_size().set_x(extent);
    DActor::at(object).visible_size().set_y(extent);
    DActor::at(object).visible_offset().set_x(F32_ZERO_8042BAB4_D);
    DActor::at(object).visible_offset().set_y(F32_ZERO_8042BAB4_D);

    // observed 0x80062138/0x80062140: `fneg` of both extents, scaled by 0.5.
    DaRotBlock::at(object).set_unk_4d0(F32_HALF_8042BAA8_D * -a);
    DaRotBlock::at(object).set_unk_4d4(F32_HALF_8042BAA8_D * b);
    DaRotBlock::at(object).set_unk_4d8(F32_HALF_8042BAA8_D * a);
    DaRotBlock::at(object).set_unk_4dc(F32_HALF_8042BAA8_D * -b);

    platform::call4(
        FN_80062600_D,
        object as u32,
        (object + 0x3EC) as u32,
        (object + DaRotBlock::OFFSET_UNK_4D0) as u32,
        (object + DaRotBlock::OFFSET_UNK_4D0) as u32,
    );
}
