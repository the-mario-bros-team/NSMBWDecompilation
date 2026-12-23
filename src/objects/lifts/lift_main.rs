//! `daLiftMain_c`: 1 function.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase};
use crate::game::player::*;
use crate::game::layouts::{DaLiftMainOut};


// ---------------------------------------------------------------------------
// 0x800437D0 - clear a three-word vector and read the current angle
// ---------------------------------------------------------------------------

/// Stores the same SDA word in all three words of `out` and writes the angle
/// returned by `0x800665D0` to `angle`.
///
/// # Original
/// - Ghidra: `FUN_800437D0` at `0x800437D0` (72 bytes)
/// - Symbol: `daLiftMain_c::RideLiftInitSet( mVec3_c&, float& )`
/// - Evidence: `work/ghidra/main-gb/export/800437d0_FUN_800437d0.c`
///
/// # Arguments
/// - `out`: three writable words.
/// - `angle`: one writable float.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four stores; no calls that touch this object.
///
/// # Safety
/// `out` must be writable for three words and `angle` for one.
///
/// # Confidence
/// medium - the four stores and the double-to-float conversion are literal; the
/// two globals are known only by address, so their roles stay inferred.
pub unsafe fn ride_lift_init_set(out: usize, angle: usize) {
    let value = platform::read_u32(W92_ZERO_WORD_8042B7AC);
    platform::write_u32(out, value);
    DaLiftMainOut::at(out).set_unk_4(value);
    DaLiftMainOut::at(out).set_unk_8(value);
    let current: f64 = crate::platform::guest_fn!(W92_ANGLE_QUERY_800665D0, fn(u32, u32) -> f64)(platform::read_u32(W92_ANGLE_SOURCE_80429D40), 0);
    FBase::at(angle).set_id((current as f32).to_bits());
}
