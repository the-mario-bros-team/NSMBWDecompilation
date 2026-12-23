//! `dDrawShadowProjMap_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


/// Second entry point of the [`d_make_shadow_tex_create`] tail wrapper (`0x8008B500`).
///
/// # Original
/// - Ghidra: `FUN_8008b500` at `0x8008B500` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008b500_FUN_8008b500.c`
/// - observed: the same `FUN_8008b030((double)*(float *)(r2-0x70d8));` tail
///   call as `0x8008B2E0`.
///
/// # Arguments
/// - `this`, `resource`, `a3`, `a4`, `a5`: forwarded unchanged.
/// - `a6`: ignored; the original overwrites the register with `1`
///   (`li r8,1` at `0x8008B504`).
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
/// medium - identical body to [`d_make_shadow_tex_create`]; the forwarded arguments are
/// inferred from the callee's signature.
pub unsafe fn d_draw_shadow_proj_map_create(
    this: usize,
    resource: u32,
    a3: u32,
    a4: i32,
    a5: i32,
    _a6: u8,
) -> u32 {
    stage_block_spawn(this, resource, a3, read_f32(W108_F_ZERO_C), a4, a5, 1)
}
