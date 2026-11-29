//! `daWmCloud_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// In-place constructor for the `0x80814EF8` actor.
///
/// # Original
/// - Ghidra: `FUN_8075FD00` at `0x8075FD00` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075fd00_FUN_8075fd00.c`
///
/// # Arguments
/// * `actor` - storage for the object.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, writes `-1` to `+0x184`, installs
/// vtable `0x80814EF8`, initialises `+0x18C`, clears `+0x1A8`, initialises the
/// model at `+0x1AC` and the `0x38`-byte array at `+0x1B8`.
///
/// # Safety
/// `actor` must be writable storage of at least `0x1B8 + 3 * 0x38` bytes.
///
/// # Confidence
/// high - the vtable, the constant and all five initialisers are literal.
pub unsafe fn fn_8075fd00(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_4EF8));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1AC);
    abi_call5!(0x802D_C9A0, actor + 0x1B8, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    actor
}
