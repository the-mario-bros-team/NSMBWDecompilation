//! `daWmPeachCastle_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `peach` actor and its three-slot pane pool.
///
/// # Original
/// - Ghidra: `FUN_80776df0` at `0x80776df0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776df0_FUN_80776df0.c`
///
/// # Arguments
/// * `this` - storage for the new actor.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs `0x800F5FD0`, installs vtable `0x808176C0` at `+0x60`, `-1` at
/// `+0x184`, builds the wrapper at `+0x188`, clears `+0x1A4`, initialises
/// `+0x1A8`, and builds a 3-entry `0x38`-stride pane pool at `+0x1E8`.
/// The interface vtable group at `+0x290` is finished with `0x803295D8`
/// then `0x807FEF40`.
///
/// # Safety
/// `this` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call, vtable and store is literal.
pub unsafe fn fn_80776df0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x184, 0xFFFF_FFFF);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_76C0));
    abi_call1!(0x8006_9020, this + 0x188);
    platform::write_u32(this + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, this + 0x1A8);
    abi_call5!(0x802D_C9A0, this + 0x1E8, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 3);
    platform::write_u32(this + 0x294, 0);
    platform::write_u32(this + 0x290, 0x8032_95D8);
    platform::write_u32(this + 0x298, 0);
    abi_call1!(0x8016_A5E0, this + 0x29C);
    platform::write_u32(this + 0x290, crate::platform::rel(0x807F_EF40));
    this
}
