//! `dWmBgmSync_c`: 1 function.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;


/// Divides a value by the rate returned by [`hash_62041090_f2_deebf6`].
///
/// # Original
/// - Ghidra: `FUN_80102DB0` at `0x80102DB0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80102db0_FUN_80102db0.c`
///
/// # Arguments
/// * `value` - numerator (incoming `f1`).
/// * `mode` - selector forwarded to [`hash_62041090_f2_deebf6`].
///
/// # Returns
/// `(float)(value / hash_62041090_f2_deebf6(mode))`, widened back to `f64`.
///
/// # Side effects
/// Calls `0x8006A230` once.
///
/// # Safety
/// `0x8006A230` must have no required arguments.
///
/// # Confidence
/// medium - the divide and the result rounding are literal; the leading call's
/// arguments are not printed, and the `GQR0` `ldexpf` result is discarded.
pub unsafe fn d_wm_bgm_sync_get_anm_rate(value: f64, mode: u32) -> f64 {
    platform::call0(W103_FUN_8006A230);
    let divisor = crate::platform::in_frame(0x8010_2E00, || hash_62041090_f2_deebf6(mode as usize));
    (value as f32 / divisor as f32) as f64
}
