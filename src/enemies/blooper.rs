//! `daEnGesso_c`: 28 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// State-entry helper A: binds clip 2 and clears the motion words.
///
/// The body binds the `break` table entry `2` with frame `20.0` and blend
/// `1.0`, clears `+0x114`, `+0xE8`, `+0xF4`, `+0xF8` and `+0xFC`, then runs
/// class-vtable slot `+0x2AC` on the actor.
///
/// # Original
/// - Ghidra: `FUN_80a62750` at `0x80A62750` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62750_FUN_80a62750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and clears five float fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, both rates and every store are explicit; the state
/// record owned by this entry is not named in the export.
pub unsafe fn fn_80a62750(actor: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D448)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        2,
        1,
    );
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(zero);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2AC) as usize, actor as u32);
}

/// Per-frame handler A.
///
/// The body runs the shared animation/timer/ground steps, clears the y speed
/// when the physics contact reports a hit, and waits for the current clip to
/// finish. On the last frame (`100.0`) it derives the turn rate from the
/// absolute y speed over `6.0`. When the clip has finished, it runs class
/// slot `+0x2A8` and switches to `0x80B71F10`.
///
/// # Original
/// - Ghidra: `FUN_80a627f0` at `0x80A627F0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a627f0_FUN_80a627f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers, may write `+0xEC`/`+0x114`, and may
/// switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the frame test, the division and both state branches are explicit.
pub unsafe fn fn_80a627f0(actor: usize) {
    fn_80a61b60(actor);
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80a61e60(actor);
    call1(FN_800955F0, actor as u32);
    if call1(FN_8006DB30, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2D3D8)));
    }
    if call1(FN_80169020, (actor + 0x584) as u32) == 0 {
        let frame = call1_ret_f32(FN_80168080, (actor + 0x584) as u32);
        if frame == read_f32(crate::platform::rel(DAT_80B2D44C)) {
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(crate::game::layouts::DBaseActor::at(actor as usize).speed().y().abs() / read_f32(crate::platform::rel(DAT_80B2D450)));
        }
    } else {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call1(platform::read_u32(vtable + 0x2A8) as usize, actor as u32);
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B71F10) as u32,
        );
    }
}

/// State-entry helper B: binds clip 5 and sets the turn speeds.
///
/// The body binds the break table entry `5` with frame `0.0` and blend
/// `1.0`, writes `0.06` to `+0x11C` and `0.125` to `+0x114`, clears
/// `+0xF4`, `+0xF8` and `+0xFC`, then runs class-vtable slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a62b70` at `0x80A62B70` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62b70_FUN_80a62b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes five motion fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, rates and stores are explicit.
pub unsafe fn fn_80a62b70(actor: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        5,
        1,
    );
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(read_f32(crate::platform::rel(DAT_80B2D2C0)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(crate::platform::rel(DAT_80B2D2C4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(zero);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2B0) as usize, actor as u32);
}

/// Per-frame handler B.
///
/// The body runs the shared animation/ground steps and, when the clip has
/// finished and both horizontal speeds are below `0.125`/`0.06`, clears the
/// three speed words and chooses `0x80B71F90` when the participant is close
/// (or absent), otherwise `0x80B71F10`.
///
/// # Original
/// - Ghidra: `FUN_80a62c10` at `0x80A62C10` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62c10_FUN_80a62c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers, may clear `+0xE8..+0xF0`, and may
/// switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - every threshold, branch and store is explicit.
pub unsafe fn fn_80a62c10(actor: usize) {
    fn_80a61b60(actor);
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CD90, actor as u32);
    fn_80a61e60(actor);
    call1(FN_8006CD40, actor as u32);
    fn_80a61d90(actor);

    if call1(FN_80169020, (actor + 0x584) as u32) != 0
        && crate::game::layouts::DBaseActor::at(actor as usize).speed().y().abs() < read_f32(crate::platform::rel(DAT_80B2D2C4))
        && crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() < read_f32(crate::platform::rel(DAT_80B2D2C0))
    {
        let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
        let other = call2(FN_80064740, actor as u32, scratch.as_mut_ptr() as u32) as usize;
        let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let target = if other == 0
            || read_f32(other + 0xB0) < read_f32(crate::platform::rel(DAT_80B2D438)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y()
        {
            crate::platform::rel(DESC_80B71F90)
        } else {
            crate::platform::rel(DESC_80B71F10)
        };
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            target as u32,
        );
    }
}

/// State-entry helper C: binds clip 6 and sets the downward speed.
///
/// The body binds the break table entry `6` with frame `0.0` and blend `1.0`
/// through [`fn_80a61a80`], applies `1.0` to the animation holder through
/// `0x80168FE0`, writes a `-0.5` y target, `0.125` y step and zero x/z
/// speeds, seeds the `+0x733` timer with `0x12`, and runs class slot `+0x2AC`.
///
/// # Original
/// - Ghidra: `FUN_80a62d70` at `0x80A62D70` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62d70_FUN_80a62d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder, writes six motion fields and `+0x733`.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, blend and speed constants are explicit.
pub unsafe fn fn_80a62d70(actor: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        6,
        0,
    );
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(DAT_80B2D3E0)) as f64,
        (actor + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(-read_f32(crate::platform::rel(DAT_80B2D2D4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(crate::platform::rel(DAT_80B2D2D8)));
    platform::write_u8(actor + 0x733, 0x12);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2AC) as usize, actor as u32);
}

/// Per-frame handler C with a timer and landing branch.
///
/// The body runs the shared animation/ground steps. While the physics
/// contact is clear it either counts `+0x733` down (when non-zero) and runs
/// class slot `+0x2A4` at zero, or - when the timer is already zero - checks
/// [`fn_80a61eb0`] and class slot `+0x2A0` and switches to `0x80B71FD0` on
/// either. A contact switches to `0x80B72010`.
///
/// # Original
/// - Ghidra: `FUN_80a62e20` at `0x80A62E20` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62e20_FUN_80a62e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the timer, both predicates and each state target are explicit.
pub unsafe fn fn_80a62e20(actor: usize) {
    fn_80a61b60(actor);
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CD90, actor as u32);
    fn_80a61e60(actor);
    call1(FN_8006CD40, actor as u32);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(FN_8006DB30, (actor + 0x1EC) as u32) == 0 {
        call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);
        if platform::read_u8(actor + 0x733) == 0 {
            if fn_80a61eb0(actor)
                || call1(platform::read_u32(vtable + 0x2A0) as usize, actor as u32) != 0
            {
                call2(
                    platform::read_u32(vtable + 0xD4) as usize,
                    actor as u32,
                    crate::platform::rel(DESC_80B71FD0) as u32,
                );
            }
        } else {
            let next = platform::read_u8(actor + 0x733).wrapping_sub(1);
            platform::write_u8(actor + 0x733, next);
            if next == 0 {
                call1(platform::read_u32(vtable + 0x2A4) as usize, actor as u32);
            }
        }
    } else {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72010) as u32,
        );
    }
}

/// Per-frame handler D: tests the clip and the `+0x2A0` predicate.
///
/// The body runs the shared animation/ground steps. With no contact it
/// clears the physics flag and, when the clip has finished, switches to
/// `0x80B71ED0` if class slot `+0x2A0` is clear, otherwise to
/// `0x80B7238C`. A contact switches to `0x80B72010`.
///
/// # Original
/// - Ghidra: `FUN_80a62f80` at `0x80A62F80` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62f80_FUN_80a62f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the contact, clip and predicate branches are explicit.
pub unsafe fn fn_80a62f80(actor: usize) {
    fn_80a61b60(actor);
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CD90, actor as u32);
    fn_80a61e60(actor);
    call1(FN_8006CD40, actor as u32);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(FN_8006DB30, (actor + 0x1EC) as u32) == 0 {
        call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);
        if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
            let target = if call1(platform::read_u32(vtable + 0x2A0) as usize, actor as u32) == 0 {
                crate::platform::rel(DESC_80B71ED0)
            } else {
                crate::platform::rel(DESC_80B7238C)
            };
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                target as u32,
            );
        }
    } else {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72010) as u32,
        );
    }
}

/// Per-frame handler E with target-height and clip tests.
///
/// The body runs the shared animation/ground steps, then switches to
/// `0x80B71F10` immediately when a participant exists at least `16.0`
/// above the actor. Otherwise it clears the y speed on contact, clears the
/// physics flag, and switches to `0x80B72050` when the clip has finished.
///
/// # Original
/// - Ghidra: `FUN_80a630d0` at `0x80A630D0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a630d0_FUN_80a630d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and any returned participant must be valid.
///
/// # Confidence
/// high - the comparison, early return and later branches are explicit.
pub unsafe fn fn_80a630d0(actor: usize) {
    fn_80a61b60(actor);
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CD90, actor as u32);
    fn_80a61e60(actor);
    call1(FN_8006CD40, actor as u32);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
    let other = call2(FN_80064740, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    if other != 0 && read_f32(crate::platform::rel(DAT_80B2D438)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= read_f32(other + 0xB0) {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B71F10) as u32,
        );
        return;
    }

    if call1(FN_8006DB30, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2D3D8)));
    }
    call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);
    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72050) as u32,
        );
    }
}

/// State-entry helper D: binds clip 0 and starts the phase timer.
///
/// The body binds break table entry `0` with frame `0.0` and blend `1.0`,
/// writes `0x20` to `+0x733`, clears `+0xE8..+0xF0`, sets the phase word
/// `+0x360` to `1`, and runs class-vtable slot `+0x2AC`.
///
/// # Original
/// - Ghidra: `FUN_80a631e0` at `0x80A631E0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a631e0_FUN_80a631e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes five fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, timer and stores are explicit.
pub unsafe fn fn_80a631e0(actor: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        0,
        0,
    );
    platform::write_u8(actor + 0x733, 0x20);
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2AC) as usize, actor as u32);
}

/// Per-frame handler F with a two-phase timer.
///
/// The body runs the shared animation/ground steps. Without contact it
/// switches to `0x80B71F10`. With contact it clears the y speed and:
/// in phase `1` counts `+0x733` down and advances `+0x360` to `2` at zero;
/// in phase `2` switches to `0x80B71F10` when [`fn_80a61f20`] fires.
///
/// # Original
/// - Ghidra: `FUN_80a63270` at `0x80A63270` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63270_FUN_80a63270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the phase word, timer and both state targets are explicit.
pub unsafe fn fn_80a63270(actor: usize) {
    fn_80a61b60(actor);
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80a61e60(actor);
    call1(FN_8006CD40, actor as u32);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(FN_8006DB30, (actor + 0x1EC) as u32) == 0 {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B71F10) as u32,
        );
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2D3D8)));
        if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
            let next = platform::read_u8(actor + 0x733).wrapping_sub(1);
            platform::write_u8(actor + 0x733, next);
            if next == 0 {
                crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
            }
        } else if crate::game::layouts::DActor::at(actor as usize).action_state() == 2 && fn_80a61f20(actor) {
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(DESC_80B71F10) as u32,
            );
        }
    }
}

/// State-entry helper E: binds clip 6 and clears the loiter timer.
///
/// The body binds break table entry `6` with frame `1.0` and blend `1.0`,
/// clears `+0x708`, and runs class-vtable slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a633a0` at `0x80A633A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a633a0_FUN_80a633a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and clears `+0x708`.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, rates and store are explicit.
pub unsafe fn fn_80a633a0(actor: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D3E0)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        6,
        1,
    );
    write_f32(actor + 0x708, read_f32(crate::platform::rel(DAT_80B2D3D8)));
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2B0) as usize, actor as u32);
}

/// State-entry helper F: resets the three scale words.
///
/// The body writes `1.0` to `+0xDC`, `+0xE0` and `+0xE4`, registers the
/// object at `+0x148` through `0x8008C330`, and runs class-vtable slot
/// `+0x298`.
///
/// # Original
/// - Ghidra: `FUN_80a63410` at `0x80A63410` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63410_FUN_80a63410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Writes three scale words and registers `+0x148` with the engine.
///
/// # Safety
/// The actor and its `+0x148` object must be valid.
///
/// # Confidence
/// high - the three stores, registration call and vtable slot are explicit.
pub unsafe fn fn_80a63410(actor: usize) {
    let one = read_f32(crate::platform::rel(DAT_80B2D3E0));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(one);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(one);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(one);
    call1(FN_8008C330, (actor + 0x148) as u32);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x298) as usize, actor as u32);
}

/// Grows the actor's three scale words while the attack input is held.
///
/// The body runs the shared timer/animation prelude, then tests the `+0x358`
/// and `+0x35C` input words against the two masks at `0x8042A078`. While
/// either matches it sets the `+0x72D` latch once and adds `0.0625` to
/// `+0x708`; below `1.0` the new value is copied into the scale words
/// `+0xDC..+0xE4`, at or above `1.0` the actor switches to `0x80B71F90`.
///
/// # Original
/// - Ghidra: `FUN_80a63480` at `0x80A63480` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63480_FUN_80a63480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Writes `+0x72D`, `+0x708` and possibly `+0xDC..+0xE4`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the mask test, the `0.0625` step, the `1.0` breakpoint and the
/// state target are all explicit.
pub unsafe fn fn_80a63480(actor: usize) {
    fn_80a61b60(actor);
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    // observed: the two input words are the low/high halves of the engine
    // mask table at `0x8042A078` (the same pair used by the rumble path).
    let low_mask = platform::read_u32(DAT_8042A078);
    let high_mask = platform::read_u32(DAT_8042A078 + 4);
    if (platform::read_u32(actor + 0x35C) & high_mask) != 0
        || (platform::read_u32(actor + 0x358) & low_mask) != 0
    {
        if platform::read_u8(actor + 0x72D) == 0 {
            platform::write_u8(actor + 0x72D, 1);
        }
        let grown = read_f32(actor + 0x708) + read_f32(crate::platform::rel(DAT_80B2D46C));
        write_f32(actor + 0x708, grown);
        if grown < read_f32(crate::platform::rel(DAT_80B2D3E0)) {
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(grown);
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(grown);
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(grown);
        } else {
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(DESC_80B71F90) as u32,
            );
        }
    }
}

/// Turns the `+0x104` angle towards `+0x728` and leaves on arrival.
///
/// The body advances the animation timer, runs the holder's `+0x1C` step and
/// calls `0x8015F4F0(actor+0x104, (s16)+0x728, 0x80)`. That helper returns
/// non-zero exactly when the angle reaches the target, which switches the
/// actor to `0x80B72290`.
///
/// # Original
/// - Ghidra: `FUN_80a63b70` at `0x80A63B70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63b70_FUN_80a63b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the angle at `+0x104`.
///
/// # Side effects
/// Advances `+0x104`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - the step call and arrival test are explicit; the role of the
/// angle pair is inferred from its neighbours.
pub unsafe fn fn_80a63b70(actor: usize) {
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let target = (platform::read_u16(actor + 0x728) as i16) as i32;
    if call3(FN_8015F4F0, (actor + 0x104) as u32, target as u32, 0x80) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72290) as u32,
        );
    }
}

/// Moves the actor forward at `0.5` per frame until the `+0x71C` limit.
///
/// The angle step runs first; then `+0xAC` grows by `0.5` and is clamped down
/// to `+0x71C` when it overshoots. When the angle step also reports arrival
/// and the position has reached the limit, the actor switches to
/// `0x80B72290`.
///
/// # Original
/// - Ghidra: `FUN_80a63c10` at `0x80A63C10` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63c10_FUN_80a63c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the position at `+0xAC` and the limit at
///   `+0x71C`.
///
/// # Side effects
/// Writes `+0xAC`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - the arithmetic, clamp and switch are explicit; the meaning of the
/// limit is inferred from the clamp.
pub unsafe fn fn_80a63c10(actor: usize) {
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let target = (platform::read_u16(actor + 0x728) as i16) as i32;
    let arrived = call3(FN_8015F4F0, (actor + 0x104) as u32, target as u32, 0x80) != 0;

    let moved = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + read_f32(crate::platform::rel(DAT_80B2D480));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(moved);
    if read_f32(actor + 0x71C) < moved {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(actor + 0x71C));
    }

    if arrived && read_f32(actor + 0x71C) <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72290) as u32,
        );
    }
}

/// Moves the actor backward at `0.5` per frame until the `+0x71C` limit.
///
/// Mirror of [`fn_80a63c10`]: `+0xAC` decreases by `0.5`, is clamped up to
/// `+0x71C`, and the state changes to `0x80B72290` when the angle step has
/// arrived and the position is at or below the limit.
///
/// # Original
/// - Ghidra: `FUN_80a63ce0` at `0x80A63CE0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63ce0_FUN_80a63ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the position at `+0xAC` and the limit at
///   `+0x71C`.
///
/// # Side effects
/// Writes `+0xAC`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - identical shape to [`fn_80a63c10`] with the opposite step.
pub unsafe fn fn_80a63ce0(actor: usize) {
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let target = (platform::read_u16(actor + 0x728) as i16) as i32;
    let arrived = call3(FN_8015F4F0, (actor + 0x104) as u32, target as u32, 0x80) != 0;

    let moved = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(DAT_80B2D480));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(moved);
    if moved < read_f32(actor + 0x71C) {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(actor + 0x71C));
    }

    if arrived && crate::game::layouts::DBaseActor::at(actor as usize).pos().x() <= read_f32(actor + 0x71C) {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72290) as u32,
        );
    }
}

/// Counts the `+0x733` byte down and leaves when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a63dd0` at `0x80A63DD0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63dd0_FUN_80a63dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the countdown at `+0x733`.
///
/// # Side effects
/// Decrements `+0x733`; switches to `0x80B720D0` at zero.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the decrement, wrap behaviour and state target are explicit.
pub unsafe fn fn_80a63dd0(actor: usize) {
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let next = platform::read_u8(actor + 0x733).wrapping_sub(1);
    platform::write_u8(actor + 0x733, next);
    if next == 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B720D0) as u32,
        );
    }
}

/// Turns the `+0x104` angle towards `+0x728` and leaves for `0x80B72310`.
///
/// Same angle step as [`fn_80a63b70`], but the arrival target is the
/// `0x80B72310` record instead of `0x80B72290`.
///
/// # Original
/// - Ghidra: `FUN_80a63e60` at `0x80A63E60` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63e60_FUN_80a63e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the angle at `+0x104`.
///
/// # Side effects
/// Advances `+0x104`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - the step call is explicit; only the state target differs from
/// [`fn_80a63b70`].
pub unsafe fn fn_80a63e60(actor: usize) {
    fn_80a61b20(actor);
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let target = (platform::read_u16(actor + 0x728) as i16) as i32;
    if call3(FN_8015F4F0, (actor + 0x104) as u32, target as u32, 0x80) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72310) as u32,
        );
    }
}

/// State entry: binds clip 4, seeds the x speed and arms the stance flag.
///
/// The body binds `break` entry `4` with frame `2.0` and blend `0.0`, applies
/// `16.0` to the animation holder through `0x80168FE0`, writes `0x0C` to the
/// `+0x733` timer, seeds `+0x10C` with `4.0` and `+0x70C` with `4.0 / 48.0`,
/// runs class slot `+0x2B4`, then sets `+0x360 = 1`, `+0x72F = 1` and runs
/// class slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a63ee0` at `0x80A63EE0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63ee0_FUN_80a63ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes seven motion/state fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, both rates, the division and every store are
/// explicit; the state record that owns this entry is not named.
pub unsafe fn fn_80a63ee0(actor: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D3E8)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D3D8)) as f64,
        actor,
        4,
        1,
    );
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(DAT_80B2D438)) as f64,
        (actor + 0x584) as u32,
    );
    let speed = read_f32(crate::platform::rel(DAT_80B2D2E8));
    platform::write_u8(actor + 0x733, 0x0C);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(speed);
    write_f32(actor + 0x70C, speed / read_f32(crate::platform::rel(DAT_80B2D47C)));

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2B4) as usize, actor as u32);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    platform::write_u8(actor + 0x72F, 1);
    call1(platform::read_u32(vtable + 0x2B0) as usize, actor as u32);
}

/// State entry: binds clip 5 and resets the phase word.
///
/// The body binds `break` entry `5` with frame `0.0` and blend `1.0`, writes
/// `1` to the `+0x360` phase word and runs class slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a64180` at `0x80A64180` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a64180_FUN_80a64180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes `+0x360`.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, both rates, the phase store and the vtable slot are
/// explicit.
pub unsafe fn fn_80a64180(actor: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        5,
        1,
    );
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2B0) as usize, actor as u32);
}

/// Side-scaled speed initialiser: runs the kind test, binds the clip and seeds
/// the velocity block.
///
/// # Original
/// - Ghidra: `FUN_80a628f0` at `0x80A628F0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a628f0_FUN_80a628f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` the kind-test owner, `+0x60` the class vtable,
///   `+0x348` the side byte and `+0xE8..+0xF8` the velocity/speed block.
///
/// # Side effects
/// Dispatches `+0x394` slot `+0x2C` and the result's slot `+0x14`, calls
/// `0x80A61A80`, reads the side from `0x80A61F90`, and writes the side, the
/// three zero velocity components, `0.25`, `0.35`, the scaled speed and `2.7`,
/// then dispatches class slot `+0x2B0`.
///
/// # Safety
/// The two vtables, the actor and `0x8042C1A0` must be readable.
///
/// # Confidence
/// medium - everything except one datum is literal: the byte read at
/// `0x8042C1A0 + side` lives in `main.dol` and is consumed arithmetically, so
/// its contents must be read before a byte-exact comparison. The port reads the
/// shipped address at run time instead of inventing the table.
pub unsafe fn fn_80a628f0(this: usize) {
    let owner_vtable = platform::read_u32(this + 0x394) as usize;
    let owner = call1(
        platform::read_u32(owner_vtable + 0x2C) as usize,
        (this + 0x394) as u32,
    ) as usize;
    let object_vtable = platform::read_u32(owner) as usize;
    let kind = call2(
        platform::read_u32(object_vtable + 0x14) as usize,
        owner as u32,
        crate::platform::rel(W132_TOKEN_80B71ED0),
    );
    let scale = if kind != 0 {
        read_f32(crate::platform::rel(W132_DAT_80B2D3E8))
    } else {
        read_f32(crate::platform::rel(W132_DAT_80B2D454))
    };

    fn_80a61a80(
        scale as f64,
        read_f32(crate::platform::rel(W132_DAT_80B2D380)) as f64,
        this,
        4,
        1,
    );

    let side = fn_80a61f90(this) as u8;
    // **(ext)** `main.dol` byte table; the shipped code loads it unsigned.
    let count = platform::read_u8(W132_TABLE_8042C1A0 + side as usize) as f32;
    let speed = count * read_f32(crate::platform::rel(W132_DAT_80B2D2B0));

    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    let zero = read_f32(crate::platform::rel(W132_DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W132_DAT_80B2D2B8)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W132_DAT_80B2D2BC)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(W132_DAT_80B2D2B4)));

    w131_vt(this, 0x2B0);
}

// --- 124g. `daEnGesso_c` two-phase bob ------------------------------------

/// Runs the `daEnGesso_c` two-phase swim bob.
///
/// The sibling phase step and the `+0x544` node tick run first. In state 1 the
/// bob phase `+0x72A` advances by `0x1000` and the pitch becomes
/// `+0x728 + 1024 * sin`; a full turn (`+0x72A == 0`) counts one of three
/// state-1 frames down in `+0x734` and, on the last one, re-arms `+0x733 = 30`,
/// restores the pitch and switches to state 2. State 2 counts `+0x733` down and
/// returns to state 1 with `+0x734 = 3`. A `144.0`-unit pad query then fans out
/// to the three phase messages, driven by the bytes at `+0x72E` and `+0x731`.
///
/// # Original
/// - Ghidra: `FUN_80a635d0` at `0x80A635D0` (488 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a635d0_FUN_80a635d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gesso; `+0x104` the `s16` pitch, `+0x360` the state,
///   `+0x544` the matrix node, `+0x728` the base pitch, `+0x72A` the bob phase,
///   `+0x72E` the message flag, `+0x731` the message mode and `+0x733`/`+0x734`
///   the two `u8` timers.
///
/// # Side effects
/// Writes `+0x104`, `+0x360`, `+0x72A`, `+0x733` and `+0x734`; may send one of
/// the three `0x80B721xx` messages.
///
/// # Safety
/// The node and the `+0x60` vtable must be live.
///
/// # Confidence
/// high - the amplitude, both reload counts, the truncating conversion and the
/// `48.0 + 96.0` range are literal; the only inferred item is that the pad
/// query's first argument is a `f32` range.
pub unsafe fn fn_80a635d0(this: usize) {
    fn_80a61b20(this);
    let _ = w141_vcall0((this + 0x544) as u32, 0x1C);

    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        let phase = (crate::game::layouts::DaEnGesso::at(this as usize).unk_72a() as i16).wrapping_add(0x1000);
        crate::game::layouts::DaEnGesso::at(this as usize).set_unk_72a(phase as u16);
        let theta = (phase as u16) as f32 * read_f32(crate::platform::rel(W142_F32_80B2D474));
        let value = (crate::game::layouts::DaEnGesso::at(this as usize).unk_728() as i16) as f32
            + read_f32(crate::platform::rel(W142_F32_80B2D478)) * w141_sin16(theta);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((value as i32 as i16 as u16) as i16);
        if phase == 0 {
            let left = crate::game::layouts::DaEnGesso::at(this as usize).unk_734().wrapping_sub(1);
            crate::game::layouts::DaEnGesso::at(this as usize).set_unk_734(left);
            if left == 0 {
                crate::game::layouts::DaEnGesso::at(this as usize).set_unk_733(0x1E);
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_z(((crate::game::layouts::DaEnGesso::at(this as usize).unk_728() as i16) as u16) as i16);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
    } else if state == 2 {
        let left = crate::game::layouts::DaEnGesso::at(this as usize).unk_733().wrapping_sub(1);
        crate::game::layouts::DaEnGesso::at(this as usize).set_unk_733(left);
        if left == 0 {
            crate::game::layouts::DaEnGesso::at(this as usize).set_unk_734(3);
            crate::game::layouts::DActor::at(this as usize).set_action_state(1);
        }
    }

    let range = read_f32(crate::platform::rel(W142_F32_80B2D47C)) + read_f32(crate::platform::rel(W142_F32_80B2D2E4));
    if w142_query_range(range, this as u32) == 0 {
        return;
    }
    if crate::game::layouts::DaEnGesso::at(this as usize).unk_72e() != 0 {
        w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B72110));
    } else {
        match crate::game::layouts::DaEnGesso::at(this as usize).unk_731() {
            1 => w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B72110)),
            2 => w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B72150)),
            3 => w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B72190)),
            _ => {}
        }
    }
}

// --- 124h. `daEnGesso_c` drifting jet -------------------------------------

/// Drives the `daEnGesso_c` drifting jet until the coast state takes over.
///
/// Both sibling phase steps and the node tick run first. The direction is
/// `yaw + 90` degrees (`+0x104 + 0x4000`): x takes `speed*cos` and y
/// `speed*sin`, added on top of the stored velocity. In state 1 a `+0x733`
/// countdown, on expiry, restores the animation rate to `1.0`, snaps z to
/// `+0x724` and switches to state 2. State 2 decays the speed by `+0x70C` and
/// raises the arrival message once the animation holder reports finished.
///
/// # Original
/// - Ghidra: `FUN_80a63ff0` at `0x80A63FF0` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63ff0_FUN_80a63ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gesso; `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8/0x0EC/0x0F0`
///   the velocity, `+0x104` the `s16` yaw, `+0x10C` the speed, `+0x360` the
///   state, `+0x544` the node, `+0x584` the animation holder, `+0x70C` the
///   deceleration, `+0x724` the z clamp and `+0x733` the `u8` timer.
///
/// # Side effects
/// Writes the position, the speed and `+0x360`, and calls `0x801680E0` /
/// `0x80169020`.
///
/// # Safety
/// The node, the animation holder and the `+0x60` vtable must be live.
///
/// # Confidence
/// high - the quarter-turn offset, the three velocity terms and both state arms
/// are literal; the `0.0` z term is the shipped `0x80B2D3D8` word.
pub unsafe fn fn_80a63ff0(this: usize) {
    fn_80a61b60(this);
    fn_80a61b20(this);
    let _ = w141_vcall0((this + 0x544) as u32, 0x1C);

    let theta = (crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(0x4000) as u16) as f32
        * read_f32(crate::platform::rel(W142_F32_80B2D474));
    let speed = crate::game::layouts::DBaseActor::at(this as usize).forward_speed();
    let vx = speed * w141_cos16(theta);
    let vy = speed * w141_sin16(theta);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x() + vx);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y() + vy);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + crate::game::layouts::DBaseActor::at(this as usize).speed().z() + read_f32(crate::platform::rel(W142_F32_80B2D3D8)));

    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        let left = crate::game::layouts::DaEnGesso::at(this as usize).unk_733().wrapping_sub(1);
        crate::game::layouts::DaEnGesso::at(this as usize).set_unk_733(left);
        if left == 0 {
            w142_set_anim_rate((this + 0x584) as u32, read_f32(crate::platform::rel(W142_F32_80B2D3E0)));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DaEnGesso::at(this as usize).unk_724());
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if state == 2 {
        crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() - crate::game::layouts::DaEnGesso::at(this as usize).unk_70c());
        if call1(FN_80169020, (this + 0x584) as u32) != 0 {
            w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B72350));
        }
    }
}

// --- 124i. `daEnGesso_c` coast stop ---------------------------------------

/// Coasts the `daEnGesso_c` to a stop and raises the stop message.
///
/// The body mirrors the drifting jet but sends the sine to y instead of z and
/// decays the speed by `+0x70C` every frame, flooring it at `0.0`. When the yaw
/// has reached `0` (128 units/frame), the speed has reached the floor and the
/// animation holder reports finished, the stop message fires.
///
/// # Original
/// - Ghidra: `FUN_80a641f0` at `0x80A641F0` (380 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a641f0_FUN_80a641f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gesso; `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8/0x0EC/0x0F0`
///   the velocity, `+0x104` the `s16` yaw, `+0x10C` the speed, `+0x544` the
///   node, `+0x584` the animation holder and `+0x70C` the deceleration.
///
/// # Side effects
/// Writes the position, the speed and the yaw; calls `0x8015F4F0` and
/// `0x80169020`.
///
/// # Safety
/// The node, the animation holder and the `+0x60` vtable must be live.
///
/// # Confidence
/// high - the floor test, the `128` yaw step and the three-way gate are
/// literal; `0x80B2D3D8` is the shipped `0.0`.
pub unsafe fn fn_80a641f0(this: usize) {
    fn_80a61b60(this);
    fn_80a61b20(this);
    let _ = w141_vcall0((this + 0x544) as u32, 0x1C);

    let theta = (crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(0x4000) as u16) as f32
        * read_f32(crate::platform::rel(W142_F32_80B2D474));
    let speed = crate::game::layouts::DBaseActor::at(this as usize).forward_speed();
    let vx = speed * w141_cos16(theta);
    let vy = speed * w141_sin16(theta);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x() + vx);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y() + vy);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + crate::game::layouts::DBaseActor::at(this as usize).speed().z() + read_f32(crate::platform::rel(W142_F32_80B2D3D8)));

    let floor = read_f32(crate::platform::rel(W142_F32_80B2D3D8));
    let mut next = crate::game::layouts::DBaseActor::at(this as usize).forward_speed() - crate::game::layouts::DaEnGesso::at(this as usize).unk_70c();
    if next <= floor {
        next = floor;
    }
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(next);

    let arrived = call3(FN_8015F4F0, (this + 0x104) as u32, 0, 0x80);
    if arrived != 0
        && crate::game::layouts::DBaseActor::at(this as usize).forward_speed() <= floor
        && call1(FN_80169020, (this + 0x584) as u32) != 0
    {
        w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B71F90));
    }
}

// --- 132b.9 `0x80A62A30` clip-frame crossing at frame 18.0 ------------------

/// Latches four speed words when the `gesso` clip frame crosses `18.0`.
///
/// [`fn_80a61b60`] and [`fn_80a61b20`] run first, the `+0x584` clip frame is
/// sampled, the `+0x544` owner steps through its `+0x1C` slot, and the frame is
/// sampled again. When the frame crosses `18.0` upward (`after >= 18.0` and
/// `before < 18.0`) the four words `+0x11C`, `+0x114`, `+0xF4` and `+0xF8` are
/// latched, with `+0xF4` scaled by the signed side table behind `0x8042C1A0`.
/// The two base steps and the two `0x8006CDxx` guards then run, and a finished
/// clip dispatches the BSS state `0x80B71F50`.
///
/// # Original
/// - Ghidra: `FUN_80a62a30` at `0x80A62A30` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62a30_FUN_80a62a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `gesso` actor; `+0x348` side byte, `+0x584` clip holder,
///   `+0x544` owner, `+0x60` vtable.
///
/// # Side effects
/// May write `+0x114`/`+0x11C`/`+0xF4`/`+0xF8`, steps four helpers and may
/// dispatch the `0x80B71F50` state.
///
/// # Safety
/// Both holders and the side table must be mapped; `0x8042C1A0` is `main.dol`.
///
/// # Confidence
/// high - the two comparison directions, the `s8` table read, the four latched
/// values and the `-0.55` negation are literal.
pub unsafe fn fn_80a62a30(this: usize) {
    fn_80a61b60(this);
    fn_80a61b20(this);

    let before = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
    let owner_vtable = crate::game::layouts::DaEnGesso::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(owner_vtable + 0x1C) as usize, (this + 0x544) as u32);
    let after = call1_ret_f32(FN_80168080, (this + 0x584) as u32);

    let threshold = read_f32(crate::platform::rel(0x80B2_D468));
    if after >= threshold && before < threshold {
        // observed: `lbzx` + `extsb` on the side table, so the entry is signed.
        let side = platform::read_u8(
            0x8042_C1A0 + crate::game::layouts::DActor::at(this as usize).facing() as usize,
        ) as i8;
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(0x80B2_D2C0)));
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(0x80B2_D2C4)));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(side as f32 * read_f32(crate::platform::rel(0x80B2_D2C8)));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(-read_f32(crate::platform::rel(0x80B2_D2CC)));
    }

    call1(FN_8006CD90, this as u32);
    fn_80a61e60(this);
    call1(FN_8006CD40, this as u32);
    fn_80a61d90(this);

    if call1(FN_80169020, (this + 0x584) as u32) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_1F50),
        );
    }
}

// --- 132b.17 `0x80A638F0` left-edge x walk with two forward probes ----------

/// Steps the actor 0.5 units left, clamps to `+0x71C - 4.0`, then probes.
///
/// [`fn_80a61b20`] and the `+0x544` owner step run first. The x position is
/// moved left by `0.5` and clamped upward to `*(f32 *)(this + 0x71C) - 4.0`.
/// The `+0x104` angle is then turned toward the `+0x728` `s16` target with
/// amount `48.0` and rate `0x80`, and two forward probes at `96.0` and `144.0`
/// select the state: a hit at `96.0` dispatches `0x80B722D0`, a miss at both
/// distances dispatches `0x80B72210`.
///
/// # Original
/// - Ghidra: `FUN_80a638f0` at `0x80A638F0` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a638f0_FUN_80a638f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `gesso`-block actor; `+0xAC` x, `+0x71C` the walk limit,
///   `+0x104` the roll angle, `+0x728` the target angle, `+0x544` the owner.
///
/// # Side effects
/// Writes `+0xAC` (twice at most) and `+0x104`, and may dispatch one of two
/// state objects.
///
/// # Safety
/// The owner vtable, the `main.dol` wall query and the state objects must be
/// live.
///
/// # Confidence
/// high - the two offsets, both probe distances, the clamp direction and the two
/// state words are literal.
pub unsafe fn fn_80a638f0(this: usize) {
    fn_80a61b20(this);
    let owner_vtable = crate::game::layouts::DaEnGesso::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(owner_vtable + 0x1C) as usize, (this + 0x544) as u32);

    let moved = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - read_f32(crate::platform::rel(0x80B2_D480));
    let limit = crate::game::layouts::DaEnGesso::at(this as usize).unk_71c() - read_f32(crate::platform::rel(0x80B2_D484));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(moved);
    if moved < limit {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(limit);
    }

    let near = read_f32(crate::platform::rel(0x80B2_D2E4));
    let base = read_f32(crate::platform::rel(0x80B2_D47C));
    let far = (base as f64 + near as f64) as f32;
    call4_f64(
        FN_8015F4F0,
        base as f64,
        (this + 0x104) as u32,
        crate::game::layouts::DaEnGesso::at(this as usize).unk_728() as i16 as i32 as u32,
        0x80,
    );

    if call2_f64(W142_FN_80097800, near as f64, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(0x80B7_22D0));
    } else if call2_f64(W142_FN_80097800, far as f64, this as u32) == 0 {
        w130_state_call(this, crate::platform::rel(0x80B7_2210));
    }
}

// --- 132b.18 `0x80A63A30` right-edge twin of the x walk ---------------------

/// Right-edge twin of [`fn_80a638f0`]: `+0.5` step, `+4.0` limit, other state.
///
/// The x position moves right by `0.5` and is clamped **downward** to
/// `*(f32 *)(this + 0x71C) + 4.0`. The angle, the two probes and the hit state
/// `0x80B722D0` are shared with the left twin; the miss state is
/// `0x80B72250`.
///
/// # Original
/// - Ghidra: `FUN_80a63a30` at `0x80A63A30` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63a30_FUN_80a63a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the same actor layout as [`fn_80a638f0`].
///
/// # Side effects
/// Writes `+0xAC` and `+0x104`, and may dispatch one of two state objects.
///
/// # Safety
/// Same requirements as the left twin.
///
/// # Confidence
/// high - instruction-for-word identical to the left twin apart from the two
/// documented sign changes and the miss state.
pub unsafe fn fn_80a63a30(this: usize) {
    fn_80a61b20(this);
    let owner_vtable = crate::game::layouts::DaEnGesso::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(owner_vtable + 0x1C) as usize, (this + 0x544) as u32);

    let moved = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + read_f32(crate::platform::rel(0x80B2_D480));
    let limit = read_f32(crate::platform::rel(0x80B2_D484)) + crate::game::layouts::DaEnGesso::at(this as usize).unk_71c();
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(moved);
    if limit < moved {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(limit);
    }

    let near = read_f32(crate::platform::rel(0x80B2_D2E4));
    let base = read_f32(crate::platform::rel(0x80B2_D47C));
    let far = (base as f64 + near as f64) as f32;
    call4_f64(
        FN_8015F4F0,
        base as f64,
        (this + 0x104) as u32,
        crate::game::layouts::DaEnGesso::at(this as usize).unk_728() as i16 as i32 as u32,
        0x80,
    );

    if call2_f64(W142_FN_80097800, near as f64, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(0x80B7_22D0));
    } else if call2_f64(W142_FN_80097800, far as f64, this as u32) == 0 {
        w130_state_call(this, crate::platform::rel(0x80B7_2250));
    }
}

// --- 136b.2 `0x80A637E0` `daEnGesso_c` near-player state select --------------

/// Steps the `gesso` angle and picks one of two swim states from the x band.
///
/// The `+0x737` countdown [`fn_80a61b20`] and the `+0x544` owner step run
/// first, then `+0x104` is turned toward the `(s16)` target at `+0x728` by
/// `0x80` through [`FN_8015F4F0`]. The `0x80097800` x-only player probe is run
/// at `96.0` and then, only on a miss, at `144.0 = 48.0 + 96.0`: a hit at `96`
/// selects `0x80B722D0`, a miss at both selects `0x80B721D0`, and the middle
/// band leaves the state untouched.
///
/// # Original
/// - Ghidra: `FUN_80a637e0` at `0x80A637E0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a637e0_FUN_80a637e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `gesso` actor; `+0x544` the animation owner, `+0x104` the
///   roll angle, `+0x728` the target angle.
///
/// # Side effects
/// Advances `+0x104` and may dispatch one of two BSS state objects through the
/// `+0x60`/`+0xD4` slot.
///
/// # Safety
/// The `+0x544` owner, its vtable and both state objects must be live.
///
/// # Confidence
/// high - both bands, the `48 + 96` sum, the `0x80` step and the two state
/// words are literal; both `main.dol` helpers are decoded in the spec.
pub unsafe fn fn_80a637e0(this: usize) {
    fn_80a61b20(this);
    let owner = crate::game::layouts::DaEnGesso::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(owner + 0x1C) as usize, (this + 0x544) as u32);

    let target = (crate::game::layouts::DaEnGesso::at(this as usize).unk_728() as i16) as i32;
    call3(FN_8015F4F0, (this + 0x104) as u32, target as u32, 0x80);

    let near = read_f32(crate::platform::rel(W154_F32_80B2D2E4));
    let far = read_f32(crate::platform::rel(W154_F32_80B2D47C)) + near;
    if call2_f64(W142_FN_80097800, near as f64, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W154_STATE_80B722D0));
    } else if call2_f64(W142_FN_80097800, far as f64, this as u32) == 0 {
        w130_state_call(this, crate::platform::rel(W154_STATE_80B721D0));
    }
}
