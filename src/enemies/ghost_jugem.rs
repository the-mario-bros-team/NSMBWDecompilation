//! `daEnGhostJugem_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;


/// Allocates and constructs the `0x528`-byte `gessoMini`-family actor.
///
/// The constructor is the minimal variant of the family: allocate `0x528`
/// bytes, run the base actor constructor, and install the class table
/// `0x80B49110` at `+0x60`. The class label is `// inferred:` from the shared
/// data block; no model is bound by this body.
///
/// # Original
/// - Ghidra: `FUN_80a66980` at `0x80A66980` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66980_FUN_80a66980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or zero on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor.
///
/// # Safety
/// The allocator and base constructor must be live.
///
/// # Confidence
/// high - allocation size, base call and table store are explicit;
/// ownership of `0x80B49110` is inferred from the neighbouring block.
pub unsafe fn da_en_ghost_jugem_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x528) as usize;
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(DAT_80B49110) as u32);
    }
    actor
}
