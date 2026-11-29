//! `daWmCannon_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `cobCannon` actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8075e900` at `0x8075e900` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075e900_FUN_8075e900.c`
///
/// # Arguments
/// * `actor` - writable storage for the whole actor.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, stores `-1` at `+0x184`, installs
/// vtable `0x80814B58` at `+0x60`, runs `0x80069020(+0x188)` and resets the
/// model node `+0x1A4` with `0x8016A2F0`.
///
/// # Safety
/// `actor` must point to writable storage large enough for the class and the
/// render globals used by the base constructor must be initialised.
///
/// # Confidence
/// high - the two stored words and both calls are literal.
pub unsafe fn fn_8075e900(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_4B58));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    actor
}
