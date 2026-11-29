//! `daWmTogezo_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds a `togezo` (spiny) course actor in caller-provided storage.
///
/// Runs the shared base constructor `0x800F5FD0`, installs vtable
/// `0x80818A20`, initialises the model instance at `+0x188`, clears the
/// resource handle at `+0x1A4`, builds the animation object at `+0x1A8` and
/// creates one animation slot at `+0x1E8` with the shared callbacks
/// `0x806F0060`/`0x8064B270`.
///
/// # Original
/// - Ghidra: `FUN_807840f0` at `0x807840F0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807840f0_FUN_807840f0.c`
///
/// # Arguments
/// * `actor` - writable `togezo` actor storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0` and `0x802DC9A0` and writes
/// the vtable, the resource slot and the animation setup.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - the vtable, every offset and the animation-slot count are literal.
pub unsafe fn fn_807840f0(actor: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor; its `this`
    // argument is dropped in every export, so the actor is passed explicitly.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8A20));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}
