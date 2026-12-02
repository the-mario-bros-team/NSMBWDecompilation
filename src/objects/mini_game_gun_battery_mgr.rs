//! `daMiniGameGunBatteryMgr_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates the `0x398`-byte object and constructs it.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f8a70` at `0x806F8A70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8a70_FUN_806f8a70.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor's result is discarded, matching the C.
///
/// # Side effects
/// Calls the allocator `0x801628C0` and, on success, [`fn_806f8ad0`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - the size and the constructor call are explicit.
pub unsafe fn fn_806f8a70() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806F_8AD0u32), || fn_806f8ad0(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}
