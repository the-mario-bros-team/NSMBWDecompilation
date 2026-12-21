//! `dCircleLightMask_c`: 1 function.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x800414A0 - release an object and return it
// ---------------------------------------------------------------------------

/// Returns `this` unchanged and releases it through the shared deallocator
/// `0x802B9280` when it is non-null and `destroy` is positive.
///
/// # Original
/// - Ghidra: `FUN_800414A0` at `0x800414A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800414a0_FUN_800414a0.c`
///
/// # Arguments
/// - `this`: object to release, or `0`.
/// - `destroy`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May call `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by the deallocator.
///
/// # Confidence
/// high - the guard and the tail call are literal; the deallocator argument is
/// `r3`, the same inference this file already records for `fn_8005dbe0`.
pub unsafe fn fn_800414a0(this: usize, destroy: i32) -> usize {
    if this != 0 && destroy > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}
