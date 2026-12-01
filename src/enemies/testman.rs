//! `daEnTestman_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `demo_battleA` clip and zeroes the three speed words.
///
/// The clip name is looked up on the model at `+0x540` and attached to the
/// animator at `+0x584`; `0x80169F80` starts it at the shared `1.0` rate and
/// the two blends come from `0x80B31F30` and `0x80B31F40`.
///
/// # Original
/// - Ghidra: `FUN_80b0e8c0` at `0x80B0E8C0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e8c0_FUN_80b0e8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Attaches and starts the clip and writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// `this` must be live with `+0x540` and `+0x584` bound.
///
/// # Confidence
/// high - the name, the four engine calls and the three stores are literal;
/// the stored float is the block's shared zero speed.
pub unsafe fn fn_80b0e8c0(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN115_STR_80B68420) as u32,
    )]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F30)) as f64,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F40)) as f64,
        (this + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(EN115_DAT_80B31F34));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Per-frame step of the `larry` actor with the clip-end state switch.
///
/// The body advances the model holder, runs the two base updates
/// `0x8006CDE0`/`0x800955F0`, stops the horizontal speed when the `+0x1EC`
/// probe succeeds and switches to the `0x80B78A48` state when the animation
/// at `+0x584` has ended.
///
/// # Original
/// - Ghidra: `FUN_80b0e970` at `0x80B0E970` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e970_FUN_80b0e970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Advances the holder, may write `+0xEC` and may call the state switch
/// `vtable[0xD4]`.
///
/// # Safety
/// `this` must be live with `+0x544` and `+0x584` bound.
///
/// # Confidence
/// high - every call, the state pointer and the guard are literal.
pub unsafe fn fn_80b0e970(this: usize) {
    let holder = this + 0x544;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        holder as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31F34)));
    }
    if call1(FN_80169020, (this + 0x584) as u32) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN115_STATE_80B78A48) as u32,
        );
    }
}

/// Binds the `demo_battleA_wait` clip on the same two holders.
///
/// The layout is [`fn_80b0e8c0`] with two differences taken from the export:
/// `0x801651F0` gets flag `0` and the `0x80168FE0` blend call is absent.
///
/// # Original
/// - Ghidra: `FUN_80b0ea10` at `0x80B0EA10` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ea10_FUN_80b0ea10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Attaches and starts the wait clip and writes `+0xE8`, `+0xEC`, `+0xF0`.
///
/// # Safety
/// `this` must be live with `+0x540` and `+0x584` bound.
///
/// # Confidence
/// high - the name, the three engine calls and the three stores are literal.
pub unsafe fn fn_80b0ea10(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN115_STR_80B68430) as u32,
    )]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F30)) as f64,
        (this + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(EN115_DAT_80B31F34));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Per-frame step of the waiting `larry` actor.
///
/// Same body as [`fn_80b0e970`] without the clip-end state switch.
///
/// # Original
/// - Ghidra: `FUN_80b0eab0` at `0x80B0EAB0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0eab0_FUN_80b0eab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Advances the holder and may write `+0xEC`.
///
/// # Safety
/// `this` must be live with `+0x544` bound.
///
/// # Confidence
/// high - every call and the guard are literal.
pub unsafe fn fn_80b0eab0(this: usize) {
    let holder = this + 0x544;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        holder as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31F34)));
    }
}
