//! `dCaveMask_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DCaveMask};
use crate::game::stage::*;


/// Identical twin of [`d_swing_light_mask_destruct`].
///
/// # Original
/// - Ghidra: `FUN_800cd110` at `0x800CD110` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd110_FUN_800cd110.c`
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
/// medium - same body and same dropped-argument caveat as [`d_swing_light_mask_destruct`].
pub unsafe fn d_cave_mask_destruct(this: usize, owned: i32) -> usize {
    if this != 0 && owned > 0 {
        platform::call1(W71_DELETE_ONE, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CCA70
// ---------------------------------------------------------------------------

/// Reloads the cave texture of the object referenced by `+0x14`.
///
/// The stored `+0x14` handle is forwarded as the receiver of
/// [`d_mask_set_texture`] and the caller's `index` (`r4`) is passed through untouched,
/// which is why the export prints the call with a single argument.
///
/// # Original
/// - Ghidra: `FUN_800cca70` at `0x800CCA70` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cca70_FUN_800cca70.c`
/// - observed: `FUN_800cb630(*(undefined4 *)(param_1 + 0x14));`.
///
/// # Arguments
/// - `this`: object whose `+0x14` is the cave-texture holder.
/// - `index`: texture index, forwarded in `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One archive load through [`d_mask_set_texture`].
///
/// # Safety
/// `this+0x14` must be readable and point at a live holder.
///
/// # Confidence
/// medium - the load and the call are literal; the `r4` pass-through is
/// inferred from [`d_mask_set_texture`]'s two-argument signature.
pub unsafe fn d_cave_mask_set_texture(this: usize, index: u32) {
    d_mask_set_texture(DCaveMask::at(this).unk_14() as usize, index);
}
