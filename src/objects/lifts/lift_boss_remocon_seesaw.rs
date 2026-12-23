//! `daLiftBossRemoconSeesaw_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates and constructs the `0x560`-byte `remo_lift` actor.
///
/// # Original
/// `FUN_806D1570`, `0x806D1570`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1570_FUN_806d1570.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the C wrapper discards the new object.
///
/// # Side effects
/// Allocates `0x560` bytes through `0x801628C0` and calls [`da_lift_remocon_seesaw_c`] when
/// the allocation succeeds.
///
/// # Safety
/// The heap allocator and every constructor called by [`da_lift_remocon_seesaw_c`] must be
/// available.
///
/// # Confidence
/// high - the size and the conditional constructor call are explicit. The
/// `remo_lift` name is `// inferred:` from the BRRES loader at `0x806D1B10`.
pub unsafe fn class_init_806d1570() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x560) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806D_15A0u32), || da_lift_remocon_seesaw_c(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}
