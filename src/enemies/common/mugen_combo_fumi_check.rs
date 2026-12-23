//! `MugenComboFumiCheck_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B09E0
// ---------------------------------------------------------------------------

/// Releases an object when the release count is positive.
///
/// The export prints `FUN_802b9280()` without operands; both sibling release
/// bodies (`0x800b0440`, `0x800b1610`) pass the object, so the argument is
/// restored here.
///
/// # Original
/// - Ghidra: `FUN_800b09e0` at `0x800B09E0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b09e0_FUN_800b09e0.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }`.
///
/// # Arguments
/// - `this`: object to release.
/// - `release`: positive to call the release helper.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May call `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object.
///
/// # Confidence
/// medium - the guard is literal; the dropped callee argument is restored from
/// the sibling release bodies.
pub unsafe fn mugen_combo_fumi_check_destruct(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        // observed 0x800B0A04: the body never writes `r4`, so the release
        // helper is entered with `r4` = `release`.
        platform::call2(0x802B_9280, this as u32, release as u32);
    }
    this
}
