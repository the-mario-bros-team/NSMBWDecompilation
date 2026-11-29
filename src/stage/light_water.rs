//! `daLightWater_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Dispatches virtual slot `+0x14` on the two embedded objects `+0x430` and
/// `+0x45C`.
///
/// # Original
/// - Ghidra: `FUN_8073b240` at `0x8073_B240` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b240_FUN_8073b240.c`
///
/// # Arguments
/// * `this` - object with interface sub-objects at `+0x430` and `+0x45C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `*(*(this+0x430) + 0x14)(this+0x430)` and the same for `+0x45C`.
///
/// # Safety
/// Both embedded vtables must contain a valid `+0x14` slot.
///
/// # Confidence
/// high - the two `lwz r12,0x430/0x45C` + `lwz r12,0x14` dispatches and their
/// receiver-adjusted `addi` arguments are literal.
pub unsafe fn fn_8073b240(this: usize) {
    vmethod0(this + 0x430, 0x14);
    vmethod0(this + 0x45C, 0x14);
}
