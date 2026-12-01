//! `daEnLiftHammerBros_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `jump_st` clip to the actor's second holder and resets its scale.
///
/// # Original
/// - Ghidra: `FUN_80ab9030` at `0x80AB9030` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9030_FUN_80ab9030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with model holder `+0x540`, clip holder `+0x544` and the
///   second holder at `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Attaches the `jump_st` clip, applies the blend and rate constants
/// (`0x80B2FEE0` = `0.0`, `0x80B2FF08` = `1.0`) and writes `+0xE8..+0xF0`.
///
/// # Safety
/// Both holders and the animation bank must be initialised.
///
/// # Confidence
/// high - the clip name at `0x80B56468`, the two constants and every store are
/// literal.
pub unsafe fn fn_80ab9030(actor: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B5_6468)); // "jump_st"
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_FEE0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(FN_801680E0, read_f32(crate::platform::rel(0x80B2_FF08)) as f64, (actor + 0x584) as u32);

    let value = read_f32(crate::platform::rel(0x80B2_FEE0));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(value);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(value);
}
