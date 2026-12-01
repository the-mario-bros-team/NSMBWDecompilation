//! `daEnBirikyu_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Replays the `body_wait` clip on the `+0x584` holder and snaps its first
/// frame into the matrix.
///
/// # Original
/// - Ghidra: `FUN_80a1a200` at `0x80A1A200` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a200_FUN_80a1a200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Rebinds `+0x584` with blend weight `0` and commits one frame.
///
/// # Safety
/// `this` must be live, and `+0x540`/`+0x544` must be constructed.
///
/// # Confidence
/// high - the clip name, the weight and the two commits are literal.
pub unsafe fn fn_80a1a200(this: usize) {
    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN116_STR_80B37900) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f64(crate::platform::rel(EN116_DAT_80B2B4F8)),
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f64(crate::platform::rel(EN116_DAT_80B2B4F8)),
        (this + 0x584) as u32,
    );
}

/// Per-frame step of the `0xD` state: advances the `+0x544` clip and asks the
/// `+0x5F4` effect owner to play `Wm_en_birikyu`.
///
/// # Original
/// - Ghidra: `FUN_80a1a290` at `0x80A1A290` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a290_FUN_80a1a290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One virtual call on `+0x544`, the [`fn_80a19ee0`] bob step, and the `+0xA0`
/// slot of `+0x5F4` with the effect name and the `+0x5E8` matrix.
///
/// # Safety
/// `this` must be live and both holders constructed.
///
/// # Confidence
/// high - the effect name, the slot and the matrix argument are literal.
pub unsafe fn fn_80a1a290(this: usize) {
    let clip_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(clip_vtable + 0x1C) as usize, (this + 0x544) as u32);
    fn_80a19ee0(this);
    let effect_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_5f4() as usize;
    call6(
        platform::read_u32(effect_vtable + 0xA0) as usize,
        (this + 0x5F4) as u32,
        crate::platform::rel(EN116_STR_80B37CE8) as u32,
        0,
        (this + 0x5E8) as u32,
        0,
        0,
    );
}

/// Replays the `body_stop` clip, seeds the `+0x71C` countdown with `0x78` and
/// clears bit `3` of the `+0x38E` flags.
///
/// # Original
/// - Ghidra: `FUN_80a1a300` at `0x80A1A300` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a300_FUN_80a1a300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Rebinds `+0x584` with blend weight `1`, writes `+0x71C` and `+0x38E`.
///
/// # Safety
/// `this` must be live, and `+0x540`/`+0x544` must be constructed.
///
/// # Confidence
/// high - the clip name, the weight, the countdown and the mask are literal.
pub unsafe fn fn_80a1a300(this: usize) {
    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN116_STR_80B3790C) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f64(crate::platform::rel(EN116_DAT_80B2B4F8)),
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f64(crate::platform::rel(EN116_DAT_80B2B4F8)),
        (this + 0x584) as u32,
    );
    crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_71c(0x78);
    crate::game::layouts::DActor::at(this as usize).set_exec_stop_mask(crate::game::layouts::DActor::at(this as usize).exec_stop_mask() & 0xF7);
}

/// Per-frame step of the `0x1E` state: counts down `+0x71C` and leaves the
/// state through the `+0x2C` selector of the `+0x394` node.
///
/// # Original
/// - Ghidra: `FUN_80a1a3a0` at `0x80A1A3A0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a3a0_FUN_80a1a3a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Advances `+0x544`, writes `+0x71C` and, on expiry, calls the `+0xD4` state
/// slot with the selector result.
///
/// # Safety
/// `this` must be live and both node interfaces must be valid.
///
/// # Confidence
/// medium - the export prints the [`fn_80a19ee0`] call without its receiver;
/// the register still holds `this`, so it is passed explicitly.
pub unsafe fn fn_80a1a3a0(this: usize) {
    // inferred: the export drops the argument of FUN_80a19ee0; r3 holds `this`.
    fn_80a19ee0(this);
    let clip_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(clip_vtable + 0x1C) as usize, (this + 0x544) as u32);
    if call1(FN_80169020, (this + 0x584) as u32) != 0 {
        let remaining = (crate::game::layouts::DaEnBirikyu::at(this as usize).unk_71c() as i32) - 1;
        crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_71c((remaining) as u32);
        if remaining == 0 {
            let node_vtable = platform::read_u32(this + 0x394) as usize;
            let state = call1(
                platform::read_u32(node_vtable + 0x2C) as usize,
                (this + 0x394) as u32,
            );
            let own = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(platform::read_u32(own + 0xD4) as usize, this as u32, state);
        }
    }
}
