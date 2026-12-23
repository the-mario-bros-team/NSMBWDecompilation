//! `daIwaoRock_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates `0x3D0` bytes and installs the vtable `0x807F0CF0`.
///
/// # Original
/// `FUN_806976D0`, `0x806976d0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806976d0_FUN_806976d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls the base constructor `0x80066FC0` and writes the vtable
/// `0x807F0CF0` at `+0x60`. No other field is touched.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the complete body is one allocation, one base call and one store.
pub unsafe fn class_init_806976d0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3D0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_0CF0));
    }
    actor
}
