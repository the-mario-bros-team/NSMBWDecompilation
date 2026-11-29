//! `dStartInfo_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


/// Constructs a stage slot through the one-argument wrapper at
/// `0x800E3AB0`.
///
/// # Original
/// - Ghidra: `FUN_800e3ab0` at `0x800E3AB0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e3ab0_FUN_800e3ab0.c`
/// - observed: `FUN_8008ed70(); return param_1;` - `r3` is passed through
///   unchanged, so the callee receives `this`.
///
/// # Arguments
/// - `this`: stage-slot address.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this..this+0x34` must be writable.
///
/// # Confidence
/// high - the wrapper is one call plus the return of `r3`.
pub unsafe fn stage_slot_construct_thunk(this: usize) -> usize {
    stage_slot_construct(this)
}
