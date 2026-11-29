//! `daWmStop_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `+0x138`-family class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8077b110` at `0x8077B110` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b110_FUN_8077b110.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x800F2710`, installs vtable `0x8081_8158` at
/// `+0x60`, initialises `+0x138` and the animation object at `+0x154`.
///
/// # Safety
/// `actor` must be aligned and at least `0x160` bytes large.
///
/// # Confidence
/// high - three calls, one store and the vtable literal; the sibling destructor
/// at `0x8077B160` unwinds the same two members in reverse.
pub unsafe fn fn_8077b110(actor: usize) -> usize {
    abi_call1!(0x800F_2710, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8158));
    abi_call1!(0x8006_9020, actor + 0x138);
    abi_call1!(0x8016_A2F0, actor + 0x154);
    actor
}
