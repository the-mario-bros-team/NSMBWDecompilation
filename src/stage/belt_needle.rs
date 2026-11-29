//! `daBeltNeedle_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the path index and snaps the actor onto the path vertices.
///
/// Adds the per-layer delta `0x807C86E8[layer]` to `+0x3FC`, wraps it, copies
/// the vertex's two floats into `+0xAC`/`+0xB0`, then measures the tangent by
/// wrapping one step ahead and one step back (`0x807C86F0[+0x400]`) and feeding
/// the (dy, dx) pair to the `atan2` helper `0x801611C0`, whose halfword lands in
/// the facing angle `+0x104`.
///
/// # Original
/// - Ghidra: `FUN_8064e1d0` at `0x8064E1D0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064e1d0_FUN_8064e1d0.c`
///
/// # Arguments
/// * `this` - path actor; layer `+0x348`, index `+0x3FC`, side `+0x400`,
///   vertex array `+0x410`, span `+0x40C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, the position lanes `+0xAC`/`+0xB0` and the angle `+0x104`.
///
/// # Safety
/// `this` must be live and the vertex array at `+0x410` must hold at least
/// `+0x40C` eight-byte vertices.
///
/// # Confidence
/// high - the two `0x807C86E8`/`0x807C86F0` tables, both [`fn_8064e180`] calls
/// and the `fsubs`/`0x801611C0` order are literal. The export drops the float
/// arguments; the raw `fsubs f1,f0,f3` / `fsubs f2,f2,f4` pass (dy, dx), and
/// the six stack floats it spills are never read.
pub unsafe fn fn_8064e1d0(this: usize) {
    let layer = platform::read_u8(this + 0x348) as usize;
    let index = platform::read_i32(this + 0x3FC) + platform::read_i32(crate::platform::rel(0x807C_86E8) + layer * 4);
    let index = fn_8064e180(this, index);
    platform::write_i32(this + 0x3FC, index);

    let array = platform::read_u32(this + 0x410) as usize;
    let current = array + index as usize * 8;
    platform::write_f32(this + 0xAC, platform::read_f32(current));
    let step = platform::read_i32(crate::platform::rel(0x807C_86F0) + platform::read_i32(this + 0x400) as usize * 4);
    platform::write_f32(this + 0xB0, platform::read_f32(current + 4));

    let next = fn_8064e180(this, index + step) as usize;
    let previous = fn_8064e180(this, index - step) as usize;
    let ahead = array + next * 8;
    let behind = array + previous * 8;
    let dy = platform::read_f32(ahead + 4) - platform::read_f32(behind + 4);
    let dx = platform::read_f32(ahead) - platform::read_f32(behind);
    platform::write_u16(this + 0x104, call_f32x2(0x8016_11C0, dy, dx) as u16);
}
