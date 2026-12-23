//! `SndObjctEmy`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800984B0
// ---------------------------------------------------------------------------

/// Releases the `+0x74` callback pair and optionally frees the object.
///
/// # Original
/// - Ghidra: `FUN_800984b0` at `0x800984B0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800984b0_FUN_800984b0.c`
/// - observed: the `param_1 != 0` guard,
///   `FUN_802dca98(param_1 + 0x74,FUN_80046490,8,6)`,
///   `FUN_80197380(param_1,0)`, the `0 < param_2` guard around
///   `FUN_802b9280(param_1)`, and `return param_1;`.
///
/// # Arguments
/// - `this`: object to tear down.
/// - `size`: when positive, the object is handed to the freeing helper
///   `0x802B9280`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Unregisters the callback pair at `+0x74`, releases `this` and (for a positive
/// `size`) frees it.
///
/// # Safety
/// `this` must be null or a live object of at least `0x84` bytes.
///
/// # Confidence
/// high - the guard, both calls and the conditional free are literal.
pub unsafe fn snd_objct_emy_destruct(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call4(0x802D_CA98, (this + 0x74) as u32, 0x8004_6490, 8, 6);
        platform::call2(0x8019_7380, this as u32, 0);
        if size > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}
