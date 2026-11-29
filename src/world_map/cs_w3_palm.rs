//! `daWmCsW3Palm_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the actor that owns the `0x807E3E98` six-word sub-object.
///
/// # Original
/// - Ghidra: `FUN_8078d290` at `0x8078D290` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078d290_FUN_8078d290.c`
///
/// # Arguments
/// * `actor` - writable actor storage; vtable slot `+0x60`, kill id `+0x184`,
///   model instance `+0x18C`, byte `+0x1A8`, motion object `+0x1AC`,
///   animation sub-object `+0x1B8`.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, installs vtable
/// `0x8081A418`, builds the model at `+0x18C` (`0x80069020`), zeroes `+0x1A8`,
/// builds the motion block at `+0x1AC` (`0x8016A2F0`) and the six-word animation
/// block at `+0x1B8` (`0x80168D10`), then overwrites its first word with
/// `0x807E3E98`.
///
/// # Safety
/// `actor` must provide the full object size and be aligned.
///
/// # Confidence
/// high - every offset, vtable and call target is literal; the base
/// constructor's lost `this` is restored the same way as the other 52 call
/// sites in this export (`fn_8075a6c0`).
pub unsafe fn fn_8078d290(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_A418));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1AC);
    abi_call1!(0x8016_8D10, actor + 0x1B8);
    platform::write_u32(actor + 0x1B8, crate::platform::rel(0x807E_3E98));
    actor
}
