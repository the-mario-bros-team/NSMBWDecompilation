//! `dBoatLog_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBoatLog, SAuxObjectAnimStateS};
use crate::game::stage::*;


/// Adds the per-frame delta to the float at `+0x2C`.
///
/// The original widens both operands to `double`, adds, then narrows back to
/// `float` for the store; the widening is reproduced to keep the rounding the
/// same.
///
/// # Original
/// - Ghidra: `FUN_80088d90` at `0x80088D90` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80088d90_FUN_80088d90.c`
/// - observed: `d = (double)FUN_800d80d0();`
///   `*(float*)(this+0x2C) = (float)((double)*(float*)(this+0x2C) + d);`
///
/// # Arguments
/// - `this`: object whose `+0x2C` float accumulator is advanced.
///
/// # Side effects
/// Writes `this+0x2C`.
///
/// # Safety
/// `this+0x2C` must be readable and writable.
///
/// # Confidence
/// high - the add and the two conversions are explicit; only the callee's
/// meaning is unknown.
pub unsafe fn stage_timer_advance(this: usize) {
    let boat_log = DBoatLog::at(this);
    // observed 0x80088DA0: `mr r31,r3` and r3 kept for `bl 0x800D80D0`,
    // which reads and writes `this+0`/`+4`.
    let delta = call1_f32(FRAME_DELTA, this as u32);
    let sum = boat_log.unk_2c() as f64 + delta as f64;
    boat_log.set_unk_2c(sum as f32);
}

// ---------------------------------------------------------------------------
// 0x80088E80
// ---------------------------------------------------------------------------

/// Advances one animated stage auxiliary object by one frame.
///
/// The object stores a count at `+0x3A`, a current index at `+0x3B`, two
/// `s16` animation phases at `+0x18`/`+0x38` and their per-frame steps at
/// `+0x26`/`+0x56`. The function updates the first phase, smooths the float at
/// `+0x30`, derives `+0x2C` from the first sine, steps the second phase,
/// commits the index, and stores the second sine angle at `+0x34`.
///
/// # Original
/// - Ghidra: `FUN_80088e80` at `0x80088E80` (328 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80088e80_FUN_80088e80.c`
/// - observed: `0x800DF890` advances the phase vector at `+0x18`;
///   `0x8015F140` smooths `+0x30`; `0x80237BD0` is the angle sine; the final
///   angle is truncated into the `s16` at `+0x34`.
///
/// # Arguments
/// - `delta`: frame delta forwarded to `0x800DF890`.
/// - `state`: animated object.
///
/// # Side effects
/// Writes `+0x18`, `+0x2C`, `+0x30`, `+0x34`, `+0x36`, `+0x38` and `+0x3B`.
///
/// # Safety
/// `state+0x18..+0x58` must be readable/writable.
///
/// # Confidence
/// medium - the field arithmetic is literal; the paired-single guards are
/// treated as single-precision loads.
pub unsafe fn stage_aux_object_animate(delta: f64, state: usize) {
    let s_aux_object_anim_state_s = SAuxObjectAnimStateS::at(state);
    let mut value = read_f32(W31_F_ZERO) as f64;
    let count = s_aux_object_anim_state_s.count() as u32;
    if count != 0 {
        value = s_aux_object_anim_state_s.unk_44() as f64;
        if count > 1 {
            let step = (count - 1) as f32;
            value = (value + (read_f32(W31_F_TWO) * step) as f64) as f32 as f64;
        }
    }
    if (s_aux_object_anim_state_s.index() as u32) < count {
        let phase = s_aux_object_anim_state_s.phase() as i16;
        let step = s_aux_object_anim_state_s.step() as i16;
        s_aux_object_anim_state_s.set_phase(phase.wrapping_add(step) as u16);
    }
    call1_f64_ptr(0x800D_F890, delta, (state + SAuxObjectAnimStateS::OFFSET_PHASE) as u32);
    call4_f64_ptr(
        0x8015_F140,
        value,
        s_aux_object_anim_state_s.unk_4c() as f64,
        s_aux_object_anim_state_s.unk_48() as f64,
        s_aux_object_anim_state_s.unk_50() as f64,
        (state + SAuxObjectAnimStateS::OFFSET_UNK_30) as u32,
    );
    let phase = (s_aux_object_anim_state_s.unk_36() as i16).wrapping_add(s_aux_object_anim_state_s.unk_54() as i16);
    s_aux_object_anim_state_s.set_unk_36(phase as u16);
    // observed 0x80088F38: `psq_l` through GQR3 (u16) reads the stored phase
    // back unsigned.
    let angle = (phase as u16 as f64 * read_f32(W31_F_TURN_SCALE) as f64) as f32;
    let sine = call1_f64(0x8023_7BD0, angle as f64);
    s_aux_object_anim_state_s.set_unk_2c((sine * s_aux_object_anim_state_s.unk_3c() as f64) as f32 - s_aux_object_anim_state_s.unk_30());
    stage_timer_advance(state);
    let phase2 = (s_aux_object_anim_state_s.unk_38() as i16).wrapping_add(s_aux_object_anim_state_s.unk_56() as i16);
    s_aux_object_anim_state_s.set_unk_38(phase2 as u16);
    let angle2 = (phase2 as u16 as f64 * read_f32(W31_F_TURN_SCALE) as f64) as f32;
    let sine2 = call1_f64(0x8023_7BD0, angle2 as f64);
    s_aux_object_anim_state_s.set_index(s_aux_object_anim_state_s.count());
    s_aux_object_anim_state_s.set_unk_34(// observed 0x80088F94: `fmuls` rounds to single before `fctiwz`.
        ((sine2 * s_aux_object_anim_state_s.unk_40() as f64) as f32) as i32 as u16,
    );
}
