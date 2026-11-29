//! `daIceCube_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Re-binds the model to the animation block at `+0x434` with unit scale.
///
/// # Original
/// - Ghidra: `FUN_80693080` at `0x80693080` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693080_FUN_80693080.c`
///
/// # Arguments
/// - `actor`: actor with model `+0x3F0` and animation block `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the animation block to frame `0` and binds it with scale `1.0`.
///
/// # Safety
/// `actor` must be live and both sub-objects constructed.
///
/// # Confidence
/// high - the two calls and the `1.0f` argument (`0x807C9E10`) are literal.
pub unsafe fn fn_80693080(actor: usize) {
    abi_call3!(0x8016_7B60, actor + 0x434, 0, 0);
    call_f32_u32x2(
        0x8016_9F80,
        1.0,
        (actor + 0x3F0) as u32,
        (actor + 0x434) as u32,
    );
}

/// Arms the actor's 60-frame timer and derives its per-frame velocities.
///
/// # Original
/// - Ghidra: `FUN_806930F0` at `0x806930F0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806930f0_FUN_806930f0.c`
///
/// # Arguments
/// - `actor`: actor with travel `+0xDC..+0xE4`, velocities `+0x544..+0x54C`
///   and timer `+0x550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes timer `60`, three velocities and then clears the flag bit `0x2` of
/// `+0x554` through `0x80693060`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the decompiler renders the divisor as a `2^52` double subtraction;
/// re-reading the pool shows the constant is `60.0`, so the factor is `1/60`,
/// but that reconstruction is an interpretation of the magic sequence.
pub unsafe fn fn_806930f0(actor: usize) {
    // observed: `1.0 / (float)(4503601774854204.0 - DAT_807c9e38)`; the pool
    // word is the high half of the `2^52 + 2^31` conversion double, so the
    // difference is `60.0` and the factor is one frame at 60 Hz.
    let step = 1.0 / 60.0;
    platform::write_u32(actor + 0x550, 0x3C);
    platform::write_f32(actor + 0x544, platform::read_f32(actor + 0xDC) * step);
    platform::write_f32(actor + 0x548, platform::read_f32(actor + 0xE0) * step);
    platform::write_f32(actor + 0x54C, platform::read_f32(actor + 0xE4) * step);

    // unknown: `0x80693060` only shows `+0x554 &= ~2` before Ghidra halts on
    // bad instruction data; it is called by address.
    abi_call1!(crate::platform::rel(0x8069_3060), actor);
}
