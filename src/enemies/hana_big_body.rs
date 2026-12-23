//! `dHanaBigBody_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B7B80
// ---------------------------------------------------------------------------

/// Frees a buffer when it is non-null and the count is positive, then returns
/// it unchanged.
///
/// # Original
/// - Ghidra: `FUN_800b7b80` at `0x800B7B80` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b7b80_FUN_800b7b80.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }` and
///   `return param_1;`.
///
/// # Arguments
/// - `this`: buffer address, returned even after the free.
/// - `count`: size hint; only its sign is used.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases `this` through `0x802B9280` when both guard arms hold.
///
/// # Safety
/// `this` must be either null or a pointer `0x802B9280` can release.
///
/// # Confidence
/// high - both guards, the release call and the return are literal; the
/// argument of `0x802B9280` is dropped by the export and recovered as `this`
/// from the free in `0x800B9230`.
pub unsafe fn d_hana_big_body_c_node_callback_destruct(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}
