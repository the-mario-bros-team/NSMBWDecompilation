//! `daEnObjRotationBlock_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Retargets the actor and re-enters the follow state.
///
/// [`fn_80ad8790`] is called to find a player; when it returns non-zero the
/// target link is written by [`fn_80ad8820`] and the class state switches
/// through virtual slot `+0xD4` to the name word `0x80B767C8`.
///
/// # Original
/// - Ghidra: `FUN_80ad8a60` at `0x80AD8A60` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8a60_FUN_80ad8a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor being retargeted.
///
/// # Side effects
/// Writes the target block and may change state.
///
/// # Safety
/// The class vtable and the target search must be valid.
///
/// # Confidence
/// medium - the search argument is `// inferred:` from the live register, as
/// at the identical coin entry `0x80A42BC0`; the rest of the flow is explicit.
pub unsafe fn fn_80ad8a60(this: usize) {
    // inferred: Ghidra prints no argument for the search, but the actor is
    // still live in r3.
    let target = fn_80ad8790(this);
    if target != 0 {
        fn_80ad8820(this, target);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B767C8),
        );
    }
}
