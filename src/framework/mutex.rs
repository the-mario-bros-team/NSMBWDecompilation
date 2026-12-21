//! `mMutex`: 1 function.
//!
//! Moved from `src/game/scene.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::scene::*;


/// Releases the save task's factory allocation.
///
/// # Original
/// - Ghidra: `FUN_800ced70` at `0x800CED70` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ced70_FUN_800ced70.c`
///
/// # Arguments
/// * `task` - task pointer; `0` is accepted and returns immediately.
/// * `free` - `>0` asks `0x802B9280` to free the block.
///
/// # Returns
/// `task`, so the caller can chain the release.
///
/// # Side effects
/// Possible `0x802B9280(task)` free.
///
/// # Safety
/// `task` must be a live task or `0`.
///
/// # Confidence
/// high - two-instruction body plus one guarded call.
pub unsafe fn save_task_release(task: usize, free: i32) -> usize {
    if task != 0 && free > 0 {
        platform::call1(0x802B_9280, task as u32);
    }
    task
}
