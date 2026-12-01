//! `daEnHammerBros_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Plays the `jump_st` clip and resets the three speed fields.
///
/// # Original
/// - Ghidra: `FUN_80a6f8f0` at `0x80A6F8F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f8f0_FUN_80a6f8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that starts a jump.
///
/// # Side effects
/// Starts the `jump_st` clip and writes `+0xE8`, `+0xEC`, `+0xF0` with
/// `0x80B2DA80`.
///
/// # Safety
/// The actor's model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name and the three identical stores are explicit.
pub unsafe fn fn_80a6f8f0(actor: usize) {
    call4_f64(FN_80024E80, read_f64(crate::platform::rel(DAT_80B2DAB0)), actor as u32, crate::platform::rel(STR_JUMP_ST) as u32, 1);
    let neutral = platform::read_u32(crate::platform::rel(DAT_80B2DA80));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(neutral));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(neutral));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(neutral));
}

// --- 130b.2 `0x80A6FBC0` animation-gated sway ramp --------------------------

/// Per-frame sway step of an actor whose model holder is `+0x544` and whose
/// animation holder is `+0x584`.
///
/// After the holder step and the two shared base steps the body compares the
/// current clip frame (`0x80168080`) against the class branch length
/// (vtable `+0x2CC`): at or past the length it ramps `+0x706` by `0x109` when
/// the frame is also `>= 28.0`, otherwise it ramps `+0x704` by the `494` step
/// of the `+0x85C` variant. Both angles clamp at `-0x1D00`. When the class
/// "clear" slot `+0x300` returns zero the body zeroes the `+0xE8` tilt triple,
/// and then runs the two-state machine on `+0x360`: state 1 waits for the
/// `+0x2C8` length, state 2 handles the `+0x2F0`/`+0x2E8`/`+0xD4` exits.
///
/// # Original
/// - Ghidra: `FUN_80a6fbc0` at `0x80A6FBC0` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6fbc0_FUN_80a6fbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x60` class vtable, `+0x544`/`+0x584` holders,
///   `+0x360` state word, `+0x704`/`+0x706` sway angles, `+0x85C` variant index.
///
/// # Side effects
/// Writes the two sway angles, the tilt triple and the state word; may enter
/// `0x80352CB4` through `+0xD4`.
///
/// # Safety
/// Both holders and the class vtable must be live.
///
/// # Confidence
/// high - every slot number, offset, constant and the `-0x1D00` clamp are
/// literal; the `stfd f31`/`psq_st f31,...,qr0,0` pair is the f31 spill.
pub unsafe fn fn_80a6fbc0(this: usize) {
    let holder = platform::read_u32(this + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (this + 0x544) as u32,
    );
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let branch = call1_ret_f32(
        platform::read_u32(vtable + 0x2CC) as usize,
        this as u32,
    );
    let current = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
    if current >= branch {
        let frame = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
        if frame >= read_f32(crate::platform::rel(0x80B2_DAD0)) {
            let mut angle = read_i16(this + 0x706).wrapping_sub(0x109);
            if angle < -0x1D00 {
                angle = -0x1D00;
            }
            platform::write_u16(this + 0x706, angle as u16);
        }
    } else {
        let index = platform::read_i32(this + 0x85C) as usize;
        // observed: both entries of the two-entry table are `494`.
        let step = read_i16(crate::platform::rel(0x80B2_DACC) + index * 2);
        let mut angle = read_i16(this + 0x704).wrapping_sub(step);
        if angle < -0x1D00 {
            angle = -0x1D00;
        }
        platform::write_u16(this + 0x704, angle as u16);
    }

    let mut clear = false;
    if call1(
        platform::read_u32(vtable + 0x300) as usize,
        this as u32,
    ) == 0
    {
        let zero = platform::read_u32(crate::platform::rel(0x80B2_DA80));
        if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
            clear = true;
        }
        if call2(0x8006_FA40, (this + 0x1EC) as u32, 0) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
        }
    }

    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        let limit = call1_ret_f32(
            platform::read_u32(vtable + 0x2C8) as usize,
            this as u32,
        );
        if call1_ret_f32(FN_80168080, (this + 0x584) as u32) >= limit {
            call1(
                platform::read_u32(vtable + 0x2EC) as usize,
                this as u32,
            );
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if state == 2 {
        let limit = call1_ret_f32(
            platform::read_u32(vtable + 0x2CC) as usize,
            this as u32,
        );
        if call1(FN_801690E0, (this + 0x584) as u32) != 0 {
            call1(
                platform::read_u32(vtable + 0x2F0) as usize,
                this as u32,
            );
        } else {
            let current = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
            if current >= limit {
                if call1(FN_80169020, (this + 0x584) as u32) != 0 && clear {
                    switch_state(this, 0x8035_2CB4);
                }
            } else {
                call1(0x8002_4190, this as u32);
                call1(
                    platform::read_u32(vtable + 0x2E8) as usize,
                    this as u32,
                );
            }
        }
    }
}
