//! `daWmKinoko1up_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a sibling actor on top of the shared base constructor.
///
/// # Original
/// - Ghidra: `FUN_8076b210` at `0x8076B210` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b210_FUN_8076b210.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Runs [`fn_8076b3f0`], installs vtable `0x80816418` and clears `+0x290`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - the base call, the vtable and the store are literal.
pub unsafe fn fn_8076b210(actor: usize) -> usize {
    crate::platform::in_frame(crate::platform::rel(0x8076_B3F0u32), || fn_8076b3f0(actor));
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_6418));
    platform::write_u32(actor + 0x290, 0);
    actor
}
