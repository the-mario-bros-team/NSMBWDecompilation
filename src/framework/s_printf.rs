//! `sPrintf`: 2 functions.
//!
//! Moved from `src/game/task.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::task::*;


/// Returns the installed global task callback.
///
/// # Original
/// - Ghidra: `FUN_8015f6d0` at `0x8015F6D0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f6d0_FUN_8015f6d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The word at `0x80429408` (`r13 - 0x6278`); `0` when nothing installed.
///
/// # Side effects
/// None.
///
/// # Safety
/// None beyond the target address space.
///
/// # Confidence
/// high - single load; the `// unknown:` writer is outside this batch.
pub unsafe fn task_callback() -> u32 {
    platform::read_u32(G_TASK_CALLBACK)
}

/// Forwards two arguments to the global task callback.
///
/// # Original
/// - Ghidra: `FUN_8015f6e0` at `0x8015F6E0` (76 bytes, including the tail of
///   the save/restore sequence)
/// - Evidence: `work/ghidra/main-gb/export/8015f6e0_FUN_8015f6e0.c`
/// - Thunk: `0x8015F7B0` jumps here.
///
/// # Arguments
/// * `a`, `b` - forwarded unchanged to the callback.
///
/// # Returns
/// Nothing; the callback's result is discarded.
///
/// # Side effects
/// Calls whatever [`task_callback`] returns (no null check in the original).
///
/// # Safety
/// A callback must have been installed; otherwise this calls address `0`.
///
/// # Confidence
/// high - one indirect call with both registers visible.
pub unsafe fn invoke_task_callback(a: u32, b: u32) {
    let callback = task_callback() as usize;
    platform::call2(callback, a, b);
}
