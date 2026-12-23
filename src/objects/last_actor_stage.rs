//! `daLastActorStage_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates a `0x84`-byte helper object and installs vtable `0x807F8068`.
///
/// # Original
/// `FUN_806C3010`, `0x806C3010`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c3010_FUN_806c3010.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints a `void` prototype and returns the new object.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Calls `0x801628C0(0x84)`, then the base constructor `0x8006C420` on it and
/// installs vtable `0x807F8068` at `+0x60`.
///
/// # Safety
/// The heap allocator must be initialised.
///
/// # Confidence
/// high - the size and the vtable word are explicit. `// observed:`
/// `0x806C3034` calls the base constructor with the new pointer still in `r3`.
pub unsafe fn class_init_806c3010() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x84) as usize;
    if object != 0 {
        abi_call1!(0x8006_C420, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_8068));
    }
    object
}
