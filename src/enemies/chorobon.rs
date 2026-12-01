//! `daEnChorobon_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Steps the `chorobon` holder and then the model-follow helper.
///
/// # Original
/// - Ghidra: `FUN_80a35470` at `0x80A35470` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35470_FUN_80a35470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `chorobon` actor.
///
/// # Side effects
/// Slot `+0x1C` of `+0x544`, then `0x80A35170`.
///
/// # Safety
/// The holder must exist; `0x80A35170` is a real REL function but was not
/// translated in this lane.
///
/// # Confidence
/// medium - the two calls are literal; the second callee is named only by
/// address.
pub unsafe fn fn_80a35470(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    call1(crate::platform::rel(W99_FN_80A35170), this as u32);
}

/// Binds the `run` clip and starts it at a random frame offset.
///
/// # Original
/// - Ghidra: `FUN_80a35370` at `0x80A35370` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35370_FUN_80a35370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`/`+0x544`/`+0x584` are the model, model record
///   and animation holder, `+0x5AC` is the total frame count.
///
/// # Side effects
/// Attaches `run`, sets the rate and blend to `1.0` and seeks to
/// `(s32)(+0x5AC) / 10 * rand(10)` (the quotient, not the raw frame, is the
/// multiplier).
///
/// # Safety
/// The three holders must be live.
///
/// # Confidence
/// high - the clip bind, both `1.0` arguments and the signed divide-by-ten
/// magic sequence are literal; the `0x800B2ED0(10)` value is used as a `0..9`
/// count because only its range is provable.
pub unsafe fn fn_80a35370(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(W132_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W133_STR_RUN));

    call4(
        W132_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call2_f64(
        W132_FN_801680E0,
        read_f32(crate::platform::rel(W133_DAT_80B2C090)) as f64,
        (this + 0x584) as u32,
    );
    call3_f64(
        W132_FN_80169F80,
        read_f32(crate::platform::rel(W133_DAT_80B2C090)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );

    let jitter = call1(W133_FN_800B2ED0, 10);
    // observed: `fctiwz` of `+0x5AC`, then the signed divide-by-ten magic
    // (`mulhw 0x66666667` / `srawi 2` / sign fix) which truncates toward zero.
    let frames = crate::game::layouts::DaEnChorobon::at(this as usize).unk_5ac() as i32;
    let quotient = frames / 10;
    let offset = (quotient as f32) * (jitter as i32 as f32);
    call2_f64(W133_FN_80168FE0, offset as f64, (this + 0x584) as u32);
}
