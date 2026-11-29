//! `daEnLiftZenToge_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame animator step: advances the `+0x550` sub-object and re-applies the
/// travelling coordinate.
///
/// # Original
/// - Ghidra: `FUN_80abbcc0` at `0x80ABBCC0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abbcc0_FUN_80abbcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor with the animator at `+0x550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the animator step and writes the axis coordinate.
///
/// # Safety
/// The `+0x550` animator must be initialised.
///
/// # Confidence
/// medium - both calls are literal; `0x800D7820` has a `main.dol` export but no
/// established name.
pub unsafe fn fn_80abbcc0(actor: usize) {
    call1(W72_FN_800D7820, (actor + 0x550) as u32);
    fn_80abb8b0(actor);
}
