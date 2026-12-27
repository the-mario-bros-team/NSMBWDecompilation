//! `dEffBlockFrag_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800910C0
// ---------------------------------------------------------------------------

/// Frees a stage-block model object when a positive size is supplied.
///
/// # Original
/// - Ghidra: `FUN_800910c0` at `0x800910C0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800910c0_FUN_800910c0.c`
/// - observed: `if (param_1 != 0 && 0 < param_2) FUN_802B9280();` with the
///   object still in `r3`; returns `param_1`.
///
/// # Arguments
/// - `object`: allocation to release.
/// - `size`: positive means "destroy".
///
/// # Returns
/// The same `object` pointer.
///
/// # Safety
/// `object` must be null or a live allocation.
///
/// # Confidence
/// high - the guard and the delete call are literal.
pub unsafe fn stage_block_model_free(object: usize, size: i32) -> usize {
    if object != 0 && size > 0 {
        platform::call1(0x802B_9280, object as u32);
    }
    object
}
