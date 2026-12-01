//! `daObjLarry_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Normalised position of one unsigned halfword inside an interval.
///
/// Returns `0.0` when the probe is outside the interval, `1.0` when it is past
/// the end, and `(probe - start) / (end - start)` otherwise. The two intervals
/// (`start < end` and `end < start`) are handled by mirrored branches. The
/// `^0x80000000` / `0x43300000` construction in the export is the PowerPC signed
/// int-to-double conversion of the halfword difference.
///
/// # Original
/// - Ghidra: `FUN_80713690` at `0x80713690` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80713690_FUN_80713690.c`
///
/// # Arguments
/// * `probe` - address of the halfword being located.
/// * `start` - address of the interval start.
/// * `target` - address of the interval end.
///
/// # Returns
/// The ratio as a double (`0.0`/`1.0` from `0x807CCB80`/`0x807CCB70`).
///
/// # Side effects
/// None; the three words are only read.
///
/// # Safety
/// All three addresses must be readable halfwords.
///
/// # Confidence
/// high - both interval branches and the ratio are literal.
pub unsafe fn fn_80713690(probe: usize, start: usize, target: usize) -> f64 {
    let a = platform::read_u16(probe) as i32;
    let b = platform::read_u16(start) as i32;
    let c = platform::read_u16(target) as i32;
    let zero = platform::read_f32(crate::platform::rel(0x807C_CB80)) as f64;
    let one = platform::read_f32(crate::platform::rel(0x807C_CB70)) as f64;

    if b == c {
        return zero;
    }
    if b < c {
        if b < a {
            if a < c {
                return (a - b) as f64 / (c - b) as f64;
            }
            return one;
        }
        return zero;
    }
    if a < b {
        if c < a {
            return (a - b) as f64 / (c - b) as f64;
        }
        return one;
    }
    zero
}

/// Normalised position of one signed halfword inside an interval.
///
/// Identical to [`fn_80713690`] except that the three halfwords are read as
/// signed values, which is what the sibling angle sampler needs.
///
/// # Original
/// - Ghidra: `FUN_807137a0` at `0x807137A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807137a0_FUN_807137a0.c`
///
/// # Arguments
/// * `probe` - address of the signed halfword being located.
/// * `start` - address of the interval start.
/// * `target` - address of the interval end.
///
/// # Returns
/// The ratio as a double.
///
/// # Side effects
/// None; the three words are only read.
///
/// # Safety
/// All three addresses must be readable signed halfwords.
///
/// # Confidence
/// high - both interval branches and the ratio are literal.
pub unsafe fn fn_807137a0(probe: usize, start: usize, target: usize) -> f64 {
    let a = platform::read_u16(probe) as i16 as i32;
    let b = platform::read_u16(start) as i16 as i32;
    let c = platform::read_u16(target) as i16 as i32;
    let zero = platform::read_f32(crate::platform::rel(0x807C_CB80)) as f64;
    let one = platform::read_f32(crate::platform::rel(0x807C_CB70)) as f64;

    if b == c {
        return zero;
    }
    if b < c {
        if b < a {
            if a < c {
                return (a - b) as f64 / (c - b) as f64;
            }
            return one;
        }
        return zero;
    }
    if a < b {
        if c < a {
            return (a - b) as f64 / (c - b) as f64;
        }
        return one;
    }
    zero
}

/// Steps the `+0x6D6` angle by `0xB6` towards the `+0x6D4` interval and blends
/// the `+0x6D8` scalar into the actor height at `+0xB0`.
///
/// The halfword at `+0x6D6` is advanced by `0xB6` and then measured against the
/// interval anchored at `+0x6D4`: when the advanced value lies in the upper half
/// (`(value + 0x4000) <= 0x7FFF`) the signed sampler [`fn_807137a0`] is called
/// with the endpoints `0x8080_6D3E` (`0x4000`); otherwise the unsigned sampler
/// [`fn_80713690`] sees the two stack copies of the pair against `0x8080_6D40`
/// (`0xC000`). Crossing the interval sets the same flag in both arms. The body
/// then refreshes the `+0x584` clip with `0x801680E0`, dispatches slot `+0x1C` of
/// the `+0x544` interface, and writes
/// `state[0x8082_F8C4] + (y - 160.0) + (32.0 - |y|) * sin(angle / 256.0)` to
/// `+0xB0`, where `y` is `+0x6D8` and `angle` is the unsigned `+0x6D6`.
///
/// # Original
/// - Ghidra: `FUN_80713b00` at `0x80713B00` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80713b00_FUN_80713b00.c`
///
/// # Arguments
/// * `this` - actor: clip `+0x584`, `+0x544` interface, angle pair
///   `+0x6D4`/`+0x6D6`, scalar `+0x6D8`, height `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6D6` (and `+0x6D4` through the sampler), `+0xB0`, advances the
/// clip and dispatches `+0x60` slot `+0xD4` with the `0x8082_F8DC` descriptor on
/// a crossing.
///
/// # Safety
/// `this`, the `+0x544` vtable, the `+0x60` vtable and the two halfwords at
/// `0x8080_6D3E`/`0x8080_6D40` must be readable.
///
/// # Confidence
/// high - every branch, endpoint and constant (`0x807C_CBF8` = `-160.0`,
/// `0x807C_CBFC` = `32.0`, `0x807C_CB74` = `0.00390625`, `0x807C_F38C` = `1.0`)
/// was read out of the REL; the `unaff_GQR3` switch is the `psq_l` of the
/// `+0x6D6` halfword through GQR3 (unsigned 16-bit). `0x8082_F8C4` is a `f32`
/// field of the REL's BSS workspace block at `0x8082_F8C0`; its runtime value is
/// not visible in this REL, so it is read rather than folded.
pub unsafe fn fn_80713b00(this: usize) {
    let old_angle = platform::read_u16(this + 0x6D4);
    let new_angle = platform::read_u16(this + 0x6D6).wrapping_add(0xB6);
    platform::write_u16(this + 0x6D6, new_angle);

    let mut crossed = false;
    if new_angle.wrapping_add(0x4000) <= 0x7FFF {
        let _ = fn_807137a0(this + 0x6D6, crate::platform::rel(0x8080_6D3E), this + 0x6D4);
        if platform::read_u16(this + 0x6D6).wrapping_add(0x4000) > 0x7FFF {
            crossed = true;
        }
    } else {
        // observed: the export keeps two overlapping halfword views of one
        // 4-byte stack slot (`r1+0x0A` old, `r1+0x0C` new) and hands their
        // addresses to the unsigned sampler.
        let mut pair = crate::platform::GuestLocal::new( [0u16; 2]);
        pair[0] = old_angle;
        pair[1] = new_angle;
        let _ = fn_80713690(
            pair.as_ptr().add(1) as usize,
            crate::platform::rel(0x8080_6D40),
            pair.as_ptr() as usize,
        );
        if platform::read_u16(this + 0x6D6).wrapping_add(0x4000) <= 0x7FFF {
            crossed = true;
        }
    }

    abi_call1!(0x8016_80E0, (this + 0x584) as u32);
    let update = ptr_at(ptr_at(this + 0x544) + 0x1C);
    abi_call1!(update, (this + 0x544) as u32);

    let y = platform::read_f32(this + 0x6D8);
    let bias = y + platform::read_f32(crate::platform::rel(0x807C_CBF8)); // -160.0
    let span = platform::read_f32(crate::platform::rel(0x807C_CBFC)) - y.abs(); // 32.0
    let angle = platform::read_u16(this + 0x6D6) as f32;
    let wave = f32_of_f32(
        0x8023_7BD0,
        angle * platform::read_f32(crate::platform::rel(0x807C_CB74)), // 0.00390625
    );
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((platform::read_f32(crate::platform::rel(0x8082_F8C4)) + bias) + span * wave);

    if crossed {
        let dispatch = ptr_at(ptr_at(this + 0x60) + 0xD4);
        abi_call2!(dispatch, this as u32, crate::platform::rel(0x8082_F8DCu32));
    }
}

/// Re-derives the swing scalar `+0x6D8` and height `+0xB0` from the `+0x6D4`
/// angle pair.
///
/// # Original
/// - Ghidra: `FUN_80713250` at `0x8071_3250` (244 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80713250_FUN_80713250.c`
///
/// # Arguments
/// * `this` - actor: angle source `[[+0x6D0]+0xC]`, pair `+0x6D4`/`+0x6D6`,
///   scalar `+0x6D8`, height `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6D4`, `+0x6D6`, `+0x6D8` and `+0xB0`.
///
/// # Safety
/// `this` and `[[+0x6D0]+0xC]` must be readable.
///
/// # Confidence
/// high - the two `u16/256` sine inputs, the `8.0 * (-16.0 - 32.0*sin)` swing
/// scalar and the `state[0x8082_F8C4] + (swing - 160.0) + (32.0 - |swing|)*sin`
/// height match the already translated sibling [`fn_80713b00`]; `0x8082_F8C4`
/// is the BSS `f32` at the `0x8082_F8C0` workspace and is read, not folded.
pub unsafe fn fn_80713250(this: usize) {
    let source = platform::read_u32(this + 0x6D0) as usize;
    let angle = platform::read_u16(source + 0xC) as i16;
    platform::write_u16(this + 0x6D4, angle as u16);
    platform::write_u16(this + 0x6D6, angle as u16);

    // observed: the psq_l/GQR3 switch is the unsigned 16-bit sample of `angle`.
    let first = f32_of_f32(
        0x8023_7BD0,
        (angle as u16 as f32) * platform::read_f32(crate::platform::rel(0x807C_CB74)),
    );
    let swing = platform::read_f32(crate::platform::rel(0x807C_CB78))
        * ((platform::read_f32(crate::platform::rel(0x807C_CBF4)) - platform::read_f32(crate::platform::rel(0x807C_CBF8)))
            - platform::read_f32(crate::platform::rel(0x807C_CBFC)) * first);
    platform::write_f32(this + 0x6D8, swing);

    let span = platform::read_f32(crate::platform::rel(0x807C_CBFC)) - swing.abs();
    let second_angle = platform::read_u16(this + 0x6D6) as i16;
    let second = f32_of_f32(
        0x8023_7BD0,
        (second_angle as u16 as f32) * platform::read_f32(crate::platform::rel(0x807C_CB74)),
    );
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((platform::read_f32(crate::platform::rel(0x8082_F8C4)) + (swing + platform::read_f32(crate::platform::rel(0x807C_CBF8))))
            + span * second);
}
