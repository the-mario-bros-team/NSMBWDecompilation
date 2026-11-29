//! `dMakeShadowTex_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8008B2E0 and 0x8008B500
// ---------------------------------------------------------------------------

/// Spawns a stage block whose clip value is `0.0f`.
///
/// A 12-byte tail wrapper: it loads the `0.0f` at `r2-0x70D8` into `f1` and
/// branches to [`stage_block_spawn`], so every register argument except `f1`
/// is forwarded unchanged.
///
/// # Original
/// - Ghidra: `FUN_8008b2e0` at `0x8008B2E0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008b2e0_FUN_8008b2e0.c`
/// - observed: `FUN_8008b030((double)*(float *)(unaff_r2 + -0x70d8));` and
///   `return;` - a tail call with only `f1` materialised.
///
/// # Arguments
/// - `this`, `resource`, `a3`, `a4`, `a5`, `a6`: forwarded unchanged.
///
/// # Returns
/// Whatever [`stage_block_spawn`] returns.
///
/// # Side effects
/// Those of [`stage_block_spawn`].
///
/// # Safety
/// The same requirements as [`stage_block_spawn`].
///
/// # Confidence
/// medium - the load of `r2-0x70D8` and the branch are literal; the six
/// forwarded arguments are the documented signature of `0x8008B030`, which the
/// export does not print here.
pub unsafe fn fn_8008b2e0(
    this: usize,
    resource: u32,
    a3: u32,
    a4: i32,
    a5: i32,
    a6: u8,
) -> u32 {
    stage_block_spawn(this, resource, a3, read_f32(W108_F_ZERO_C), a4, a5, a6)
}
