//! `mVec3_c`: 1 function.
//!
//! Moved from `src/game/actor.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::actor::*;


/// Conditionally frees an object in the CodeWarrior "release if positive"
/// shape and returns the pointer unchanged.
///
/// The object is freed only when the pointer is non-null **and** the signed
/// second argument is positive, exactly like the sibling helpers at
/// `0x8000FE90`, `0x8000FED0`, `0x8000FFB0` and `0x8000FFF0`.
///
/// # Original
/// - Ghidra: `FUN_8000FBF0` at `0x8000FBF0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000fbf0_FUN_8000fbf0.c`
///
/// # Arguments
/// * `this` - object pointer, returned unchanged.
/// * `release` - signed release flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`, so callers can chain the release.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// A non-null `this` with a positive `release` must be a heap object that
/// `0x802B9280` can free.
///
/// # Confidence
/// high - the two guards and the return are explicit.
pub unsafe fn m_vec3_destroy(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        // observed: Ghidra prints `FUN_802b9280()` without operands; sibling
        // release helpers in `engine/display.rs` pass the object in r3.
        let _ = call1(FN_802B9280, this as u32);
    }
    this
}
