//! `daKawangare_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates `0x398` bytes, runs the base constructor `0x80064110`, and writes
/// the vtable `0x807F4C84`.
///
/// # Original
/// `FUN_806B0270`, `0x806b0270`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b0270_FUN_806b0270.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x80064110` with the new object and stores the class vtable at
/// `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the body is one allocation, one base call and one store.
pub unsafe fn class_init_806b0270() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x398) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110.
        abi_call1!(0x8006_4110, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_4C84));
    }
    actor
}
