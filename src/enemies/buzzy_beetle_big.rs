//! `daEnBigMet_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame tail of the unnamed `g3d/met` actor: runs the base frame hooks,
/// then the actor's own animation step.
///
/// When the actor's flags word (returned by `0x80096E60`) has bit 2 set, the
/// class vtable slot `+0xD4` is entered with descriptor `0x80B6F218` (a
/// wall/edge reaction). The `+0x544` animation holder's `+0x1C` slot is always
/// stepped last.
///
/// # Original
/// - Ghidra: `FUN_80a14090` at `0x80A14090` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14090_FUN_80a14090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being stepped.
///
/// # Side effects
/// Runs two base hooks (`0x8006CDE0`, `0x8006CD40`), reads the flags word,
/// possibly switches state and steps the animation holder.
///
/// # Safety
/// `this` and its class vtable must be valid; the animation holder at `+0x544`
/// must have a readable vtable.
///
/// # Confidence
/// medium - the flag test, the descriptor pointer and both virtual slots are
/// literal; the semantic name of `0x80096E60`'s bit 2 is inferred.
pub unsafe fn fn_80a14090(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_8006CD40, this as u32);
    let flags = call1(FN_80096E60, this as u32);
    if flags & 4 != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(DESC_80B6F218) as u32,
        );
    }

    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
}

/// Per-frame wall test of the unnamed `g3d/met` actor.
///
/// Converts the absolute `+0x790` rate into a signed angle pair
/// `{v, -v}` and asks `0x80097B30` whether the actor overlaps the object
/// referenced by `0x8042C1A4`. On a hit it switches to descriptor
/// `0x80B6F1D8`, reflects the rate at `+0x790` and mirrors the vertical speed
/// at `+0xE8`.
///
/// # Original
/// - Ghidra: `FUN_80a14140` at `0x80A14140` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14140_FUN_80a14140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being tested.
///
/// # Side effects
/// Runs three base hooks, may switch state through vtable `+0xD4` and writes
/// `+0x790` and `+0xE8`; always steps the `+0x544` animation holder.
///
/// # Safety
/// `this`, its vtable and the animation holder must be valid; `0x80097B30`
/// reads the object at `0x8042C1A4`.
///
/// # Confidence
/// medium - the angle pair, the hit test and the reflection are literal; the
/// meaning of `0x8042C1A4` is inferred from its use as a hit query.
pub unsafe fn fn_80a14140(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_8006CD40, this as u32);
    let _ = call1(FN_80096E60, this as u32);

    let magnitude = (read_f32(crate::platform::rel(DAT_80B2B064)) * crate::game::layouts::DaEnBigMet::at(this as usize).unk_790().abs()) as i32;
    // observed: the export also stores the same value in an unused `longlong`.
    let angle = magnitude as i16;
    let mut pair = crate::platform::GuestLocal::new( [angle, angle.wrapping_neg()]);
    let hit = call3(
        FN_80097B30,
        this as u32,
        DAT_8042C1A4 as u32,
        pair.as_mut_ptr() as u32,
    );
    if hit != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(DESC_80B6F1D8) as u32,
        );
        let rate = crate::game::layouts::DaEnBigMet::at(this as usize).unk_790();
        crate::game::layouts::DaEnBigMet::at(this as usize).set_unk_790(-rate);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-rate);
    }

    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
}
