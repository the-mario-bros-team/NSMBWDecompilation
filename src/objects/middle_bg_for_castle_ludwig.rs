//! `daMiddleBGForCastleLudwig_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates the `0x768`-byte screen and constructs its base part.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f5220` at `0x806F5220` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5220_FUN_806f5220.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor's result is discarded, matching the C.
///
/// # Side effects
/// Calls the allocator `0x801628C0` and, on success, [`fn_806f52b0`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - the size and the constructor call are explicit.
pub unsafe fn fn_806f5220() {
    let object = abi_call1!(0x8016_28C0, 0x768) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806F_52B0u32), || fn_806f52b0(object));
    }
}
