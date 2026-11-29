//! `daWmSinkShip_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `+0x184`-family class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_807794a0` at `0x807794A0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807794a0_FUN_807794a0.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the actor base constructor `0x800F5FD0`, writes `-1` at `+0x184`,
/// installs vtable `0x8081_7DE0` at `+0x60`, initialises the model interface at
/// `+0x188` and the animation object at `+0x1A4`.
///
/// # Safety
/// `actor` must be aligned and at least `0x1A8` bytes large.
///
/// # Confidence
/// high - base constructor, both stores, the vtable literal and the two member
/// constructors are all explicit.
pub unsafe fn fn_807794a0(actor: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor; Ghidra drops
    // its `this`, which is still `r3` at the call site.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_7DE0));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    actor
}
