//! `dScEffectProc_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;
use crate::game::layouts::{UirScEffectProcThis};


// ---------------------------------------------------------------------------
// 0x80092D50
// ---------------------------------------------------------------------------

/// Creates a render buffer through [`stage_block_bind_buffer`] and stores one
/// extra word at `+8`.
///
/// # Original
/// - Ghidra: `FUN_80092d50` at `0x80092D50` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092d50_FUN_80092d50.c`
/// - observed: `FUN_80092C00(); *(u32*)(param_1+8) = in_r7; return 1;` -
///   Ghidra loses the forwarded arguments because the wrapper uses the
///   register-save helper.
///
/// # Arguments
/// - `this`: buffer object.
/// - `resource`: resource handle forwarded to `0x80092C00`.
/// - `fill_a`, `fill_b`: fill selectors forwarded to `0x80092C00`.
/// - `value`: word stored at `+8`.
///
/// # Returns
/// `1`, as the original does even when buffer creation fails.
///
/// # Side effects
/// May create a render buffer; always writes `this+8`.
///
/// # Safety
/// `this+8` must be writable.
///
/// # Confidence
/// medium - the forwarded arguments are reconstructed from `0x80092C00`'s
/// signature and the untouched `r7`; the return value is literal.
pub unsafe fn stage_block_bind_buffer_store(
    this: usize,
    resource: u32,
    fill_a: i32,
    fill_b: i32,
    value: u32,) -> u32 {
    let this_fields = UirScEffectProcThis::at(this);
    stage_block_bind_buffer(this as u32, resource, fill_a, fill_b);
    this_fields.set_unk_8(value);
    1
}
