//! `daWmTreasureShip_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the `cobTreasureShip` course object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80785c90` at `0x80785C90` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785c90_FUN_80785c90.c`
///
/// # Arguments
/// * `actor` - writable `cobTreasureShip` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x80818DB8`, initialises the
/// model setup at `+0x184` and the model interface at `+0x1A0`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal.
pub unsafe fn fn_80785c90(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8DB8));
    abi_call1!(0x8006_9020, actor + 0x184);
    abi_call1!(0x8016_A2F0, actor + 0x1A0);
    actor
}
