//! `daLemmyFoothold_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates and in-place-constructs a `0x6A8`-byte axle object.
///
/// # Original
/// - Ghidra: `FUN_806c5d80` at `0x806c5d80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5d80_FUN_806c5d80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructed object is not returned to the caller.
///
/// # Side effects
/// Calls `0x801628C0(0x6A8)` and, on success, [`fn_806c62d0`] with the new
/// pointer.
///
/// # Safety
/// The allocator must be initialised and the constructor's dependencies live.
///
/// # Confidence
/// medium - the allocation and the guard are literal; the export prints the
/// constructor call without arguments, so the `this` argument is `// inferred:`
/// from the still-live first register.
pub unsafe fn fn_806c5d80() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x6A8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x806C62D0.
        crate::platform::in_frame(crate::platform::rel(0x806C_62D0u32), || fn_806c62d0(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}
