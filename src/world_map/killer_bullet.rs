//! `daWmKillerBullet_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the launcher shell.
///
/// # Original
/// - Ghidra: `FUN_80768800` at `0x80768800` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768800_FUN_80768800.c`
///
/// # Arguments
/// * `actor` - storage for the new launcher.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x8016A2F0`; installs vtable
/// `0x808161C0` at `+0x60` and clears `+0x1D4`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - the vtable, the two helper calls and the store are literal.
pub unsafe fn fn_80768800(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_61C0));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    platform::write_u8(actor + 0x1D4, 0);
    actor
}
