//! `daWmDirector_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `0x8081A838` actor variant.
///
/// # Original
/// - Ghidra: `FUN_8078d8f0` at `0x8078D8F0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078d8f0_FUN_8078d8f0.c`
///
/// # Arguments
/// * `actor` - writable actor storage; vtable `+0x60`, model instance
///   `+0x188`, flag byte `+0x1D0`.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs `0x800F5FD0`, installs vtable `0x8081A838`, builds the model instance at
/// `+0x188` with `0x80069020` and clears `+0x1D0`.
///
/// # Safety
/// `actor` must provide the full object size and be aligned.
///
/// # Confidence
/// high - the vtable, offsets and call target are literal.
pub unsafe fn fn_8078d8f0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_A838));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u8(actor + 0x1D0, 0);
    actor
}
