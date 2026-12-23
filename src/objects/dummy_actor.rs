//! `daDummyActor_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates `0x398` bytes and constructs the `obj_door_obake` actor whose
/// vtable is `0x807EB404`.
///
/// # Original
/// `FUN_80677730`, `0x80677730`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80677730_FUN_80677730.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0` and `0x80064110`; writes `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - allocation and both stores are explicit; the class name is
/// `// inferred:` from the adjacent `obj_door_obake` loader.
pub unsafe fn class_init_80677730() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_B404));
    }
    object
}
