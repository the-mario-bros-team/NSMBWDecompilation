//! `dEffectProcBase_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80092C00
// ---------------------------------------------------------------------------

/// Creates a render buffer and applies the two fill selectors.
///
/// # Original
/// - Ghidra: `FUN_80092c00` at `0x80092C00` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092c00_FUN_80092c00.c`
/// - observed: `thunk_FUN_80164fd0(param_1,param_2,0)`; on failure returns `0`;
///   otherwise `FUN_8016a2a0(param_1,param_3,param_4)` runs and each negative
///   selector sets flag 6 or 7 through `FUN_8016a0f0`.
///
/// # Arguments
/// - `buffer`: buffer object passed to all three helpers.
/// - `resource`: resource handle.
/// - `param_3`: first fill selector; negative sets flag `6`.
/// - `param_4`: second fill selector; negative sets flag `7`.
///
/// # Returns
/// `1` when the buffer was created, otherwise `0`.
///
/// # Safety
/// `buffer` must be a live buffer object.
///
/// # Confidence
/// high - three calls, two sign tests and three returns are literal.
pub unsafe fn stage_block_bind_buffer(
    buffer: u32,
    resource: u32,
    param_3: i32,
    param_4: i32,) -> u32 {
    let created = platform::call3(TILEMAP_CREATE_BUFFER, buffer, resource, 0);
    if created == 0 {
        return 0;
    }
    platform::call3(TILEMAP_APPLY_FILLS, buffer, param_3 as u32, param_4 as u32);
    if param_3 < 0 {
        platform::call3(TILEMAP_SET_FLAG, buffer, 6, 1);
    }
    if param_4 < 0 {
        platform::call3(TILEMAP_SET_FLAG, buffer, 7, 1);
    }
    1
}
