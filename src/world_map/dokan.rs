//! `daWmDokan_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the minimal variant of the course actor.
///
/// # Original
/// - Ghidra: `FUN_807623D0` at `0x807623D0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807623d0_FUN_807623d0.c`
///
/// # Arguments
/// - `actor`: storage for the object; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x808153A8` at `+0x60`, sets the
/// class id `+0x184` to `-1`, initialises the holder `+0x188` and the part
/// `+0x1A4`.
///
/// # Safety
/// `actor` must point to at least `0x1A8` writable bytes.
///
/// # Confidence
/// high - four calls/stores, all literal.
pub unsafe fn fn_807623d0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_53A8));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    actor
}
