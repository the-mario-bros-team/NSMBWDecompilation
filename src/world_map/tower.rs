//! `daWmTower_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the `cobTower` course object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80785830` at `0x80785830` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785830_FUN_80785830.c`
///
/// # Arguments
/// * `actor` - writable `cobTower` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, stores `-1` at `+0x184`, installs vtable
/// `0x80818CE0`, initialises the model setup at `+0x188` and the model
/// interface at `+0x1A4`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal.
pub unsafe fn fn_80785830(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8CE0));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    actor
}
