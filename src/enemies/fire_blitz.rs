//! `daFireBlitz_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Dispatches vtable slot `+0x98` and latches `+0x408 = 10`.
///
/// # Original
/// - Ghidra: `FUN_8067b420` at `0x8067B420` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067b420_FUN_8067b420.c`
///
/// # Arguments
/// * `this` - actor with the `+0x60` vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `*(*(this + 0x60) + 0x98)(this)` and writes `10` at `+0x408`.
///
/// # Safety
/// The `+0x60` vtable must be live.
///
/// # Confidence
/// high - the two-level slot load, the `bctrl`, the `li r0,10` and the store
/// are literal.
pub unsafe fn fn_8067b420(this: usize) {
    vmethod0(this + 0x60, 0x98);
    platform::write_u32(this + 0x408, 10);
}
