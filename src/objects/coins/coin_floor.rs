//! `daEnCoinFloor_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Finds a target, validates it and switches to the tracked state.
///
/// `0x80A43660(actor)` searches class `0x261` for a matching marker byte at
/// `+0x912`. If found, `0x80A436C0(actor, target)` decides whether the target
/// is usable: a zero result calls `0x80162510(actor)` (retire), otherwise the
/// model is updated with `0x80A43810`, [`fn_80a43910`] runs and the class
/// state switches through `+0xD4` to `0x80B70BA8`.
///
/// # Original
/// - Ghidra: `FUN_80a439a0` at `0x80A439A0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a439a0_FUN_80a439a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor; the marker byte lives at `+0x912`.
///
/// # Side effects
/// Updates the model and may retire the actor or switch state.
///
/// # Safety
/// The search/match callees and the actor vtable must be valid.
///
/// # Confidence
/// medium - Ghidra prints no argument for `0x80A43660`; the actor is inferred
/// from the live register, while the rest of the flow is explicit.
pub unsafe fn fn_80a439a0(actor: usize) {
    // inferred: Ghidra prints no argument for the class-0x261 search.
    let target = call1(crate::platform::rel(0x80A4_3660), actor as u32);
    if target == 0 {
        return;
    }

    let usable = call2(crate::platform::rel(0x80A4_36C0), actor as u32, target);
    if usable == 0 {
        call1(0x8016_2510, actor as u32);
    } else {
        call1(crate::platform::rel(0x80A4_3810), actor as u32);
        fn_80a43910(actor);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_0BA8),
        );
    }
}

/// Per-frame model/ground update for the coin actor.
///
/// `0x8007F950`/`0x8007FDA0` bracket the model update at `+0x534`,
/// `0x80A43810` recomputes the `+0x8D0` transform, and `0x80036A70` asks the
/// scene whether the coin is over a valid cell. When it is, `0x800777B0`
/// submits the quantised grid coordinates; [`fn_80a43910`] commits the model
/// position last.
///
/// # Original
/// - Ghidra: `FUN_80a43a40` at `0x80A43A40` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43a40_FUN_80a43a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor with model block `+0x534` and grid position `+0x908`.
///
/// # Side effects
/// Runs the model begin/end pair and writes the model transform.
///
/// # Safety
/// The model block and the scene grid object at `0x80429DD0` must be valid.
///
/// # Confidence
/// high - the begin/end pair, the grid query and the quantisation masks are
/// explicit.
pub unsafe fn fn_80a43a40(actor: usize) {
    call1(0x8007_F950, (actor + 0x534) as u32);
    call1(crate::platform::rel(0x80A4_3810), actor as u32);

    if call1(0x8003_6A70, actor as u32) != 0 {
        call4(
            0x8007_77B0,
            platform::read_u32(0x8042_9DD0),
            ((read_f32(actor + 0x908) as i32) & 0xFFFF) as u32,
            (((-read_f32(actor + 0x90C)) as i32) & 0xFFFF) as u32,
            crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        );
    }

    call1(0x8007_FDA0, (actor + 0x534) as u32);
    fn_80a43910(actor);
}
