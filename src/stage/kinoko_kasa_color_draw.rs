//! `dKinokoKasaColorDraw_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DKinokoKasaColorDraw};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800BC460
// ---------------------------------------------------------------------------

/// Hands the five `0x2C`-stride slots at `+0xCC` to `0x80166EF0`.
///
/// # Original
/// - Ghidra: `FUN_800bc460` at `0x800BC460` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bc460_FUN_800bc460.c`
/// - observed (listing): `r31 = this + 0xcc`, `r30 = this + 0x150`; each pass
///   calls `0x80166EF0(r3 = r31, r4 = 0, f1 = frame)` (Ghidra's `param_1` is
///   `f1`, so its arguments are shifted).
///
/// # Arguments
/// - `this`: base of the `0x2C`-stride array; the walk starts at `+0xCC`.
/// - `frame`: the incoming `f1`, handed to every call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three submit calls on `0x80166EF0`, the last `0x2C` block ending at
/// `+0x124`.
///
/// # Safety
/// Every visited address must be a live object.
///
/// # Confidence
/// high - the stride, the start and the bound are literal.
pub unsafe fn d_kinoko_kasa_color_draw_set_frame(this: usize, frame: f32) {
    let set_frame = crate::platform::guest_fn!(0x8016_6EF0usize, fn(u32, u32, f32));
    let mut slot = this + DKinokoKasaColorDraw::OFFSET_UNK_CC;
    while slot < this + DKinokoKasaColorDraw::OFFSET_UNK_150 {
        set_frame(slot as u32, 0, frame);
        slot += 0x2c;
    }
}
