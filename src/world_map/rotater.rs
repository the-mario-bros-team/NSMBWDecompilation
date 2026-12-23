//! `dWmRotater_c`: the helper that turns a map actor toward a heading, 1
//! function.
//!
//! Start at [`d_wm_rotater_calc_rotate_core`] (its first function). The fields are typed by the
//! [`DWmRotater`] view of guest memory (`layouts/worldmap/dWmRotater_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::{DWmRotater};


/// Advances an angle-based motion state by one step.
///
/// Copies the old position `+0x0C` to `+0x10`, adds the signed 16-bit delta at
/// `+0x1C` to the 16-bit phase at `+0x04` (wrapping to 0 when the sum exceeds
/// `0xFFFF`), accumulates `+0x34` into `+0x38`, and wraps the accumulator by
/// 360.0. The wrapped accumulator is multiplied by `0.7111111` and passed
/// through `0x80237BD0` (double -> double), whose result scales the value at
/// `+0x08` and is added to `+0x2C` to produce the new `+0x0C`.
///
/// `// inferred:` a rotating platform/effect position. `0x80237BD0` is almost
/// certainly a sine-like helper (it uses a table at `0x802F74A0`), but its name
/// is not proven, so it is called by address.
///
/// # Original
/// - Ghidra: `FUN_80103840` at `0x80103840` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103840_FUN_80103840.c`
///
/// # Arguments
/// - `param_1`: mutable state record. Required fields: `+0x04` (i16 phase),
///   `+0x08` (f32 scale), `+0x0C` (f32 position), `+0x10` (f32 previous),
///   `+0x14` (u8 wrapped flag), `+0x1C` (i16 delta), `+0x2C` (f32 base),
///   `+0x34` (f32 increment), `+0x38` (f32 accumulator).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x04`, `+0x0C`, `+0x10`, `+0x14` and `+0x38`; calls `0x80237BD0`.
///
/// # Safety
/// The record must be readable/writable for at least `0x3C` bytes, and
/// `0x80237BD0` must accept and return a double.
///
/// # Confidence
/// high for the body and constants (360.0 and 0.7111111 are resolved r2
/// floats); the motion role is inferred.
pub unsafe fn d_wm_rotater_calc_rotate_core(param_1: usize) {
    let rotater = DWmRotater::at(param_1);
    // observed: signed 16-bit phase + signed 16-bit delta.
    let mut phase = DWmRotater::at(param_1).unk_1c() as i32 + DWmRotater::at(param_1).unk_4() as i32;
    // observed: previous position is the old current position.
    rotater.set_unk_10(rotater.unk_c().to_bits());
    if phase > 0xFFFF {
        phase = 0;
    }
    let mut accumulator = rotater.unk_38() + rotater.unk_34();
    DWmRotater::at(param_1).set_unk_4(phase as i16);
    rotater.set_unk_38(accumulator);
    rotater.set_unk_14(0);
    // observed: wrap at 360.0 and remember that a wrap occurred.
    if 360.0f32 < accumulator {
        rotater.set_unk_14(1);
        accumulator -= 360.0;
        rotater.set_unk_38(accumulator);
    }
    let angle = read_f32(R2_5EDC_0_7111111) * accumulator;
    let wave = call_f64_f64(FUN_80237BD0, angle as f64);
    // observed: `(float)((double)*(float *)(p + 8) * dVar4)`.
    let scale = (rotater.unk_8() as f64 * wave) as f32;
    rotater.set_unk_c(rotater.unk_2c() + scale);
}
