//! `daEnGuru_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnGuru_c` `rotate` clip binder.
///
/// Looks the `rotate` clip up on the model handle at `+0x540`, attaches it to
/// the `+0x584` rotate object with the body holder at `+0x544`, then applies
/// the two blend rates `0x80B2DA1C` and `0x80B2DA0C`.
///
/// # Original
/// - Ghidra: `FUN_80a6e930` at `0x80A6E930` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e930_FUN_80a6e930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x5D8` `guru` actor built by [`fn_80a6e4d0`].
///
/// # Side effects
/// Reads the model at `+0x540`, writes the clip pair into a stack slot bound to
/// `+0x544`/`+0x584`, and starts two animation blends.
///
/// # Safety
/// The actor and its model/animation holders must be valid.
///
/// # Confidence
/// high - the clip name, the three holders and the four calls are explicit.
pub unsafe fn fn_80a6e930(actor: usize) {
    // observed: only word 0 of the five-word slot is initialised before the
    // attach call; the rest is stack padding in the original frame.
    let mut clip_slot = crate::platform::GuestLocal::new( [0u32; 5]);
    clip_slot[0] = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_ROTATE) as u32);

    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f64(crate::platform::rel(DAT_80B2DA1C)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(FN_801680E0, read_f64(crate::platform::rel(DAT_80B2DA0C)), (actor + 0x584) as u32);
}

/// `daEnGuru_c` per-frame step: advance the rotate animation and the angle.
///
/// Calls the `+0x1C` update slot of the `+0x544` holder, adds the signed
/// 16-bit turn rate at `+0x5D4` to the angle at `+0x104`, then hands over to
/// the untranslated orientation routine `0x80A6EA20`.
///
/// # Original
/// - Ghidra: `FUN_80a6e9c0` at `0x80A6E9C0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e9c0_FUN_80a6e9c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `guru` actor.
///
/// # Side effects
/// Advances the animation, wraps the angle in 16-bit arithmetic, and updates
/// the model orientation through `0x80A6EA20`.
///
/// # Safety
/// The holder's vtable must be valid; `0x80A6EA20` dereferences the actor.
///
/// # Confidence
/// high - the call, the `i16` add and the tail call are explicit.
pub unsafe fn fn_80a6e9c0(actor: usize) {
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);

    // observed: the turn rate is a signed 16-bit angle increment.
    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16).wrapping_add(platform::read_u16(actor + 0x5D4));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle) as i16);

    // unknown: 0x80A6EA20 converts the angle to a model matrix but its export
    // has removed blocks and GQR artefacts, so it is called by address.
    call1(crate::platform::rel(FN_80A6EA20), actor as u32);
}
