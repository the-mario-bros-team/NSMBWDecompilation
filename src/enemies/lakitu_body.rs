//! `daEnJugemBody_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main `jugem` per-frame step: follow the owner, tilt, fade and release.
///
/// The snap [`fn_80a947f0`] and the tilt [`fn_80a950c0`] run first. For the
/// alternate form (`+0x81C == 1`) the owner's state is asked for
/// [`STATE_80B73F38`]; on a miss the carried object `+0x148` is armed once
/// and the fade `+0x810` rises to `0.0`. Independently, a horizontal speed of
/// at least `1.24` arms `+0x148` once. [`fn_80a94bf0`] then decides whether
/// the clip holder `+0x74C` advances.
///
/// # Original
/// - Ghidra: `FUN_80a95150` at `0x80A95150` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95150_FUN_80a95150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
///
/// # Side effects
/// Writes `+0x810`, `+0x82C`; arms `+0x148`; advances the animation.
///
/// # Safety
/// The owner and its state vtable must be valid; `0x80162590` may return `0`.
///
/// # Confidence
/// medium - the flow is explicit, but the owner state check and the fade
/// timer roles are inferred from their guards.
pub unsafe fn fn_80a95150(actor: usize) {
    fn_80a947f0(actor);
    fn_80a950c0(actor);

    if platform::read_i32(actor + 0x81C) == 1 {
        let owner = call1(FN_80162590, actor as u32) as usize;
        let owner_vtable = platform::read_u32(owner + 0x394) as usize;
        let state = call1(
            platform::read_u32(owner_vtable + 0x28) as usize,
            (owner + 0x394) as u32,
        ) as usize;
        let state_vtable = platform::read_u32(state) as usize;
        let matched = call2(
            platform::read_u32(state_vtable + 0x14) as usize,
            state as u32,
            crate::platform::rel(STATE_80B73F38) as u32,
        );

        // observed: `-1 < (int)(-x | x)` is the compiler's `x == 0` test.
        if (0u32.wrapping_sub(matched) | matched) as i32 >= 0
            && platform::read_i32(actor + 0x82C) == 0
        {
            platform::write_u32(actor + 0x82C, 1);
            call1(FN_8008C330, (actor + 0x148) as u32);
        }

        let cap = read_f32(crate::platform::rel(DAT_80B2EBAC));
        if read_f32(actor + 0x810) < cap {
            let mut fade = read_f32(actor + 0x810) + read_f32(crate::platform::rel(DAT_80B2EC34));
            write_f32(actor + 0x810, fade);
            if cap <= fade {
                write_f32(actor + 0x810, cap);
            }
        }
    }

    if read_f32(crate::platform::rel(DAT_80B2EC74)) <= read_f32(actor + 0xDC)
        && platform::read_i32(actor + 0x82C) == 0
    {
        platform::write_u32(actor + 0x82C, 1);
        call1(FN_8008C330, (actor + 0x148) as u32);
    }

    if fn_80a94bf0(actor) != 0 {
        let holder_vtable = platform::read_u32(actor + 0x74C) as usize;
        call1(
            platform::read_u32(holder_vtable + 0x1C) as usize,
            (actor + 0x74C) as u32,
        );
    }
}

/// Enters the `throw_st` clip and clears the attached flag.
///
/// # Original
/// - Ghidra: `FUN_80a95280` at `0x80A95280` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95280_FUN_80a95280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object starting a throw.
///
/// # Side effects
/// Selects clip `1` and writes `+0x824`.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - the clip index and the clear are explicit.
pub unsafe fn fn_80a95280(actor: usize) {
    fn_80a94ad0(actor, 1);
    platform::write_u32(actor + 0x824, 0);
}

/// Per-frame step of the `throw_st` state: follow, run the machine, advance
/// the clip.
///
/// # Original
/// - Ghidra: `FUN_80a952d0` at `0x80A952D0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a952d0_FUN_80a952d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object in the `throw_st` state.
///
/// # Side effects
/// Runs [`fn_80a947f0`] and [`fn_80a94eb0`], then the `+0x74C` animation.
///
/// # Safety
/// The owner and both holders must be valid.
///
/// # Confidence
/// high - the three calls are explicit.
pub unsafe fn fn_80a952d0(actor: usize) {
    fn_80a947f0(actor);
    fn_80a94eb0(actor);
    let holder_vtable = platform::read_u32(actor + 0x74C) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x74C) as u32,
    );
}
