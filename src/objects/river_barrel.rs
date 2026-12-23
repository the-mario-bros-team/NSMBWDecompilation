//! `daRiverBarrel_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates and constructs the small `0x3D0`-byte actor with vtable `0x8080BB28`.
///
/// # Original
/// - Ghidra: `FUN_8072ae50` at `0x8072AE50` (76 bytes)
/// - Symbol: `daRiverBarrel_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ae50_FUN_8072ae50.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls the shared base constructor `0x80066FC0` and writes the vtable word at
/// `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the size, the base call and the vtable are explicit; the class name
/// stays `// unknown:`.
pub unsafe fn class_init_8072ae50() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3D0) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_BB28));
    }
    object
}
