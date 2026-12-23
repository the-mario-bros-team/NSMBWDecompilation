//! `daWallInsectMgr_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Constructs the warp-cannon actor.
///
/// # Original
/// `FUN_8074EDB0`, `0x8074EDB0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074edb0_FUN_8074edb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x528` bytes, runs the shared base constructor and installs
/// vtable `0x808120C0`.
///
/// # Safety
/// The heap and the shared base constructor `0x80094E80` must be ready.
///
/// # Confidence
/// high - allocation, base constructor and vtable are explicit; the
/// `warp_cannon` role is `// inferred:` from [`load_warp_cannon_resources_8074f1a0`].
pub unsafe fn class_init_8074edb0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x528) as usize;
    if object != 0 {
        // observed: Ghidra prints `func_0x80094e80()` without a `this`
        // argument; the surrounding constructors pass the new object.
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8081_20C0));
    }
    object
}
