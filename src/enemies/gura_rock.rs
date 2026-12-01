//! `daEnGuraRock_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Corrects the lift attitude toward the sampled neighbour offset.
///
/// Observed order: get the weighted lateral error from `0x80A6C9A0`, clamp it
/// to `[-0x40, 0x40]`, add the accumulated turn bias at `+0x486` and clamp the
/// result to `[-0x60, 0x60]`, then add it to the roll at `+0x104`. At
/// `|roll| >= 0x2A00` the roll is clamped and the `Fall` state object
/// `0x80B72850` is entered through vtable slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80a6cf40` at `0x80A6CF40` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6cf40_FUN_80a6cf40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor in the `Wait` state.
///
/// # Side effects
/// Writes `+0x104` and `+0x486`; may switch to the `Fall` state.
///
/// # Safety
/// The actor and the `+0x394` state controller vtable must be valid.
///
/// # Confidence
/// medium - the body is explicit, but Ghidra prints `0x80A6C9A0` without its
/// receiver and that callee is not translated in this lane.
pub unsafe fn fn_80a6cf40(actor: usize) {
    // inferred: Ghidra drops the receiver; the only actor in scope is `actor`.
    let mut bias = call1(crate::platform::rel(0x80A6_C9A0), actor as u32) as i32;
    if bias < -0x40 {
        bias = -0x40;
    } else if bias > 0x40 {
        bias = 0x40;
    }

    let mut turn = (platform::read_u8(actor + 0x486) as i8 as i32) + bias;
    if turn < -0x60 {
        turn = -0x60;
    } else if turn > 0x60 {
        turn = 0x60;
    }

    // observed: the sum is stored through a 16-bit variable before the range
    // test, so the wrap is part of the original behaviour.
    let mut roll = crate::game::layouts::DBaseActor::at(actor as usize).angle().z().wrapping_add(turn as i16) as i32;
    if roll < -0x2A00 {
        roll = -0x2A00;
        let vtable = platform::read_u32(actor + 0x394) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (actor + 0x394) as u32,
            crate::platform::rel(STATE_GURA_ROCK_FALL) as u32,
        );
    } else if roll > 0x29FF {
        roll = 0x2A00;
        let vtable = platform::read_u32(actor + 0x394) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (actor + 0x394) as u32,
            crate::platform::rel(STATE_GURA_ROCK_FALL) as u32,
        );
    }

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((roll as u16) as i16);
    platform::write_u8(actor + 0x486, turn as u8);
}

/// Per-frame `Wait` step: base updates and the ground-to-`Still` transition.
///
/// Observed: `0x8006CDE0(this)`, then `0x8006CD40(this)`, then, when the
/// world Y at `+0xB0` is at or below the rest height `+0x480`, enter the
/// `Still` state object `0x80B72890` through the `+0x394` controller.
///
/// # Original
/// - Ghidra: `FUN_80a6d050` at `0x80A6D050` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d050_FUN_80a6d050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor in `Wait`.
///
/// # Side effects
/// Runs two base updates and may switch to `Still`.
///
/// # Safety
/// The actor and its state-controller vtable must be valid.
///
/// # Confidence
/// medium - the stores and transition are explicit; the receiver of the first
/// base update is inferred because Ghidra prints it with no argument.
pub unsafe fn fn_80a6d050(actor: usize) {
    // inferred: the base update still receives the actor in r3.
    call1(FN_8006CDE0, actor as u32);
    call1(FN_8006CD40, actor as u32);

    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= read_f32(actor + 0x480) {
        let vtable = platform::read_u32(actor + 0x394) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (actor + 0x394) as u32,
            crate::platform::rel(STATE_GURA_ROCK_STILL) as u32,
        );
    }
}
