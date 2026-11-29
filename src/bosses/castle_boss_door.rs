//! `daCastleBossDoor_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `daCannonPipe_c` actor in caller-provided storage.
///
/// Runs the shared base constructor `0x80094E80`, installs vtable `0x807E8E60`
/// at `+0x60`, initialises the model holder at `+0x524`, clears `+0x540`, and
/// builds the two sub-objects at `+0x544` and `+0x594`.
///
/// # Original
/// `FUN_8066B010`, `0x8066B010`, 92 bytes,
/// `work/ghidra/rel-d-basesNP/export/8066b010_FUN_8066b010.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable `daCannonPipe_c` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x80094E80`, `0x80069020`, `0x80169CD0`, `0x8007F7A0` and writes the
/// fields listed above.
///
/// # Safety
/// `actor` must be at least `0x594 + model-holder size` bytes and aligned.
///
/// # Confidence
/// high - the vtable and every field offset are explicit; the base-constructor
/// `this` is reconstructed from `80094e80_FUN_80094e80.c` in the main.dol
/// export.
pub unsafe fn fn_8066b010(actor: usize) -> usize {
    // observed: 0x80094E80 is the actor base constructor; Ghidra loses its
    // `this` argument, so the actor is passed explicitly.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807E_8E60));
    abi_call1!(0x8006_9020, actor + 0x524);
    platform::write_u32(actor + 0x540, 0);
    abi_call1!(0x8016_9CD0, actor + 0x544);
    abi_call1!(0x8007_F7A0, actor + 0x594);
    actor
}
