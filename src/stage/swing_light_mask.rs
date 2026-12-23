//! `dSwingLightMask_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CD0D0 / 0x800CD110
// ---------------------------------------------------------------------------

/// Unlinks a mask object and frees it when the caller owns it.
///
/// # Original
/// - Ghidra: `FUN_800cd0d0` at `0x800CD0D0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd0d0_FUN_800cd0d0.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }
///   return param_1;`.
///
/// # Arguments
/// - `this`: object to release; may be null.
/// - `owned`: positive when the object must also be freed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Frees the allocation when `owned > 0`.
///
/// # Safety
/// `this` must be a live allocation when non-null.
///
/// # Confidence
/// medium - the guard and the store are literal; `0x802B9280` is printed with
/// no arguments, so only its first slot (the object) is supplied.
pub unsafe fn d_swing_light_mask_destruct(this: usize, owned: i32) -> usize {
    if this != 0 && owned > 0 {
        platform::call1(W71_DELETE_ONE, this as u32);
    }
    this
}
