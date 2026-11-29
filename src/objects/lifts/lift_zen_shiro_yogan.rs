//! `daLiftZenShiroYogan_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Releases `+0x3FC` and then runs `0x806E6FE0(this)`.
///
/// # Original
/// - Ghidra: `FUN_806e7450` at `0x806E7450` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7450_FUN_806e7450.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D7820(this + 0x3FC)` then `0x806E6FE0(this)`.
///
/// # Safety
/// `this` must be live and the member valid.
///
/// # Confidence
/// high - the `+0x3FC` add, both direct calls and the `mr r3,r31` reload are
/// literal.
pub unsafe fn fn_806e7450(this: usize) {
    abi_call1!(0x800D_7820, this + 0x3FC);
    abi_call1!(crate::platform::rel(0x806E_6FE0), this);
}
