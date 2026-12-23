//! `daKinokoLiftParent_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Builds a minimal `0x398`-byte object and installs vtable `0x807F5744`.
///
/// # Original
/// `FUN_806b4870`, `0x806b4870`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b4870_FUN_806b4870.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Runs the base constructor `0x80064110` and writes the vtable at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be ready.
///
/// # Confidence
/// high - the allocation, base call and vtable are explicit; the class name is
/// `// unknown:`.
pub unsafe fn class_init_806b4870() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x398) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110.
        abi_call1!(0x8006_4110, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_5744));
    }
    actor
}
