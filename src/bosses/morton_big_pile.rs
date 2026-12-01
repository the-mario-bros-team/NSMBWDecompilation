//! `daEnMortonBigPile_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Removes both collision areas and clears the `+0x10C` scalar.
///
/// # Original
/// - Ghidra: `FUN_80a18e30` at `0x80A18E30` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18e30_FUN_80a18e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x148` and `+0x5F0` are the two registered collision
///   areas, `+0x10C` the scalar that is reset.
///
/// # Side effects
/// Unregisters both areas and writes `0x80B2B498` (`u32 0`) to `+0x10C`.
///
/// # Safety
/// Both collision areas must currently be registered.
///
/// # Confidence
/// high - both calls and the single word store are literal.
pub unsafe fn fn_80a18e30(this: usize) {
    call1(W132_FN_8008C380, (this + 0x148) as u32);
    call1(W132_FN_8008C380, (this + 0x5F0) as u32);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W133_DAT_80B2B498))));
}
