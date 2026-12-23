//! `sLib`: 3 functions.
//!
//! Moved from `src/game/task.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::task::*;


// ===========================================================================
// Angle stepping and task-list walking
// (0x8015F200..0x8015F850; three functions)
// ===========================================================================

/// Steps a 16-bit value toward a target using a three-stage speed rule.
///
/// # Original
/// - Ghidra: `FUN_8015f200` at `0x8015f200` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f200_FUN_8015f200.c`
///
/// # Arguments
/// * `value` - in/out 16-bit value (typically a fixed-point angle).
/// * `target` - value to reach.
/// * `divisor` - divides the remaining delta to produce the natural step.
/// * `max_step` - magnitude clamp for that natural step.
/// * `snap_threshold` - when the natural step is at most this, snap directly
///   to `target`.
///
/// # Returns
/// Sign-extended `target - *value` after the update.
///
/// # Side effects
/// Writes the updated value through `value`.
///
/// # Safety
/// `value` must be a valid writable pointer and `divisor` must be non-zero
/// (the PowerPC division would trap otherwise).
///
/// # Confidence
/// high - the arithmetic is reproduced instruction-for-instruction; only the
/// semantic label "angle" is inferred from the fixed-point use.
pub unsafe fn step_angle_toward(
    value: *mut i16,
    target: i16,
    divisor: i16,
    max_step: i16,
    snap_threshold: i16,
) -> i32 {
    let current = platform::read_u16(value as usize) as i16;
    if current != target {
        // observed: `(short)(target - current) / divisor`, truncated to i16.
        let delta = target.wrapping_sub(current);
        // `divw` by zero gives -1 for a negative dividend, 0 otherwise (no trap).
        let step = (delta as i32)
            .checked_div(divisor as i32)
            .unwrap_or(if delta < 0 { -1 } else { 0 }) as i16;
        let step_i = step as i32;
        let threshold_i = snap_threshold as i32;
        if step_i > threshold_i || step_i < -threshold_i {
            // observed: clamp the natural step to +/- max_step. The original
            // reuses the max_step parameter as the advance.
            let mut advance = max_step;
            if step_i <= max_step as i32 {
                advance = step;
                if step_i < -(max_step as i32) {
                    advance = max_step.wrapping_neg();
                }
            }
            platform::write_u16(value as usize, (current.wrapping_add(advance)) as u16);
        } else if target.wrapping_sub(current) < 0 {
            let next = current.wrapping_sub(snap_threshold);
            platform::write_u16(value as usize, (next) as u16);
            if target.wrapping_sub(next) >= 0 {
                platform::write_u16(value as usize, (target) as u16);
            }
        } else {
            let next = current.wrapping_add(snap_threshold);
            platform::write_u16(value as usize, (next) as u16);
            if target.wrapping_sub(next) < 1 {
                platform::write_u16(value as usize, (target) as u16);
            }
        }
    }
    // observed: return `(int)(short)(target - platform::read_u16(value as usize) as i16)`.
    target.wrapping_sub(platform::read_u16(value as usize) as i16) as i32
}

/// Moves a `i16` toward `target` by at most `step`, returning `1` on arrival.
///
/// In plain English: if the value already equals the target, report success.
/// Otherwise add the step (negated when the target is below the current value)
/// and, when the step has reached or passed the target, snap to it.
///
/// # Original
/// - Ghidra: `FUN_8015f340` at `0x8015F340` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f340_FUN_8015f340.c`
/// - Thunk: `0x8015F3B0` is a four-byte thunk to the sibling `0x8015F3C0`.
///
/// # Arguments
/// * `value` - in/out 16-bit value (a fixed-point angle at the observed call
///   sites, e.g. `0x8015F340(player + 0x102, angle, 0x800)`).
/// * `target` - value to reach.
/// * `step` - magnitude added per call; `0` disables the update.
///
/// # Returns
/// `1` when the value is at the target after the update, `0` otherwise.
///
/// # Side effects
/// Writes the updated value through `value`.
///
/// # Safety
/// `value` must be a valid writable pointer.
///
/// # Confidence
/// high - every branch and the two truncations are reproduced.
pub unsafe fn step_short_clamped(value: *mut i16, target: i16, step: i16) -> u32 {
    let current = platform::read_u16(value as usize) as i16;
    let target_wide = target as i32;
    if current as i32 == target_wide {
        return 1;
    }

    let mut delta = step as i32;
    if delta != 0 {
        if target_wide < current as i32 {
            // `neg r0,r5; extsh r5,r0` at 0x8015F370: -(-32768) stays -32768.
            delta = -delta as i16 as i32;
        }
        // observed: `short` add, then `short` step sign-extended again.
        let next = current.wrapping_add(delta as i16);
        platform::write_u16(value as usize, (next) as u16);
        if delta.wrapping_mul((next as i32).wrapping_sub(target_wide)) >= 0 {
            platform::write_u16(value as usize, (target) as u16);
            return 1;
        }
    }
    0
}

/// Moves an `i16` toward a wide target with a wrapped `i16` step.
///
/// Differences from [`step_short_clamped`], both observed: the arrival test
/// compares the value against the *untruncated* `i32` target, and the step is
/// truncated to `i16` before it is negated/stored, which is why the original
/// works on `short` arithmetic while the caller passes an `int`.
///
/// # Original
/// - Ghidra: `FUN_8015f4f0` at `0x8015F4F0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f4f0_FUN_8015f4f0.c`
///
/// # Arguments
/// * `value` - in/out 16-bit value.
/// * `target` - target held in a 32-bit register, truncated for the update.
/// * `step` - step held in a 32-bit register, truncated to `i16`.
///
/// # Returns
/// `1` when the value is at the target after the update, `0` otherwise.
///
/// # Side effects
/// Writes the updated value through `value`.
///
/// # Safety
/// `value` must be a valid writable pointer.
///
/// # Confidence
/// high - all four truncations are visible in the C.
pub unsafe fn step_short_clamped_wrap(value: *mut i16, target: i32, step: i32) -> u32 {
    // observed 0x8015F4F0: `lha r0,0x0(r3)` - a guest halfword load through
    // the platform, not a host dereference of the guest address.
    if platform::read_u16(value as usize) as i16 as i32 == target {
        return 1;
    }

    let mut delta = step;
    if delta != 0 {
        let target_short = target as i16;
        if ((platform::read_u16(value as usize) as i16 as i32).wrapping_sub(target_short as i32) as i16) > 0 {
            // `neg r0,r5; extsh r5,r0` at 0x8015F518.
            delta = delta.wrapping_neg() as i16 as i32;
        }
        let next = (platform::read_u16(value as usize) as i16).wrapping_add(delta as i16);
        platform::write_u16(value as usize, (next) as u16);
        let diff = (next as i32).wrapping_sub(target_short as i32) as i16;
        if delta.wrapping_mul(diff as i32) >= 0 {
            platform::write_u16(value as usize, (target_short) as u16);
            return 1;
        }
    }
    0
}
