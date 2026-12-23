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
/// A 12-byte tail wrapper: it loads the `0.0f` at `r2-0x70D8` into `f1`, sets
/// `r8` to `1` (`li r8,1` at `0x8008B2E4`) and branches to [`stage_block_spawn`],
/// so every other argument is forwarded unchanged but `a6` is overridden.
///
/// # Original
/// - Ghidra: `FUN_8008b2e0` at `0x8008B2E0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008b2e0_FUN_8008b2e0.c`
/// - observed: `lfs f1,0xffff8f28(r2)` (= `0x8042BFA8`, `0.0f`), `li r8,1`,
///   then `b 0x8008B030` - a tail call that materialises `f1` and `r8`.
///
/// # Arguments
/// - `this`, `resource`, `a3`, `a4`, `a5`: forwarded unchanged.
/// - `a6`: ignored; the original overwrites the register with `1`.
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
/// medium - the `f1`/`r8` materialisation and the branch are literal; the other
/// arguments are the documented signature of `0x8008B030`.
pub unsafe fn d_make_shadow_tex_create(
    this: usize,
    resource: u32,
    a3: u32,
    a4: i32,
    a5: i32,
    _a6: u8,
) -> u32 {
    stage_block_spawn(this, resource, a3, read_f32(W108_F_ZERO_C), a4, a5, 1)
}
