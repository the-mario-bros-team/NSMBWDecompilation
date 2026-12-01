//! `daEnPukuPukuParent_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// --- 124c. `daEnPukuPukuParent_c::StateID_Move` ----------------------------

/// Solves the `daEnPukuPukuParent_c::StateID_Move` chain of segments.
///
/// The gate `+0x820` disables the whole body. Segment 0 is the body y and the
/// wave phase `+0x830` advances by `0x100` per frame. Three shapes share the
/// same per-segment write:
///
/// - state `0`/`1`: a travelling wave over the sixteen-entry amplitude table,
///   `y + amp - amp/4 + |amp/4| * sin`;
/// - state `2`/`4`: a hanging ramp, `y - 24 i - 8 i * sin`;
/// - state `3`: a standing ramp, `y + 24 i + 8 i * sin`.
///
/// # Original
/// - Ghidra: `FUN_80aeb450` at `0x80AEB450` (700 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb450_FUN_80aeb450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parent; `+0x7D0` the `f32` segment array (index 0 is the body
///   y, `1..=n` the chain), `+0x810` the state, `+0x818` the segment count,
///   `+0x820` the run gate and `+0x830` the `s16` wave phase.
///
/// # Side effects
/// Writes the segment array and `+0x7D0`/`+0x830`; calls `0x80237BD0`.
///
/// # Safety
/// `+0x818` must describe a valid segment count for the parent's `+0x7D0`
/// array; values above `15` read past the amplitude table in the original.
///
/// # Confidence
/// high - every branch and constant is literal. One specification detail was
/// corrected from the stream: modes 0/1 use `sin`, not `cos`.
pub unsafe fn fn_80aeb450(this: usize) {
    if platform::read_u32(this + 0x820) == 0 {
        return;
    }
    let state = platform::read_u32(this + 0x810);
    let wave = read_i16(this + 0x830).wrapping_add(0x100);
    platform::write_u16(this + 0x830, wave as u16);
    write_f32(this + 0x7D0, crate::game::layouts::DBaseActor::at(this as usize).pos().y());

    let n = platform::read_u32(this + 0x818) as i32;
    if n < 1 {
        return;
    }
    let theta = (wave as u16) as f32 * read_f32(crate::platform::rel(W142_TABLE_80B31150) + 0x68);
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let amp_base = crate::platform::rel(W142_TABLE_80B31150) + 0x0C;
    let half = read_f32(crate::platform::rel(W142_TABLE_80B31150) + 0x64);
    let zero = read_f32(crate::platform::rel(W142_TABLE_80B31150) + 0x60);

    if state < 2 {
        // 0, 1: travelling wave.
        let s = w141_sin16(theta);
        let mut i = 1i32;
        while i <= n {
            let amp = read_f32(amp_base + 4 * (i - 1) as usize);
            let h = amp * half;
            let mut wave_term = h.abs() * s;
            if h < zero {
                wave_term = -wave_term;
            }
            write_f32(this + 0x7D0 + 4 * i as usize, wave_term + ((y + amp) - h));
            i += 1;
        }
    } else if state == 2 || state == 4 {
        // 2, 4: hang down.
        let step = read_f32(crate::platform::rel(W142_TABLE_80B31150) + 0x6C);
        let s = w141_sin16(theta);
        let mut i = 1i32;
        while i <= n {
            let f = i as f32;
            let p = step * f;
            let q = p * half;
            write_f32(
                this + 0x7D0 + 4 * i as usize,
                -(q.abs() * s) + ((y + p) - q),
            );
            i += 1;
        }
    } else if state == 3 {
        // 3: stand up.
        let step = read_f32(crate::platform::rel(W142_TABLE_80B31150) + 0x54);
        let s = w141_sin16(theta);
        let mut i = 1i32;
        while i <= n {
            let f = i as f32;
            let p = step * f;
            let q = p * half;
            write_f32(
                this + 0x7D0 + 4 * i as usize,
                (q.abs() * s) + ((y + p) - q),
            );
            i += 1;
        }
    }
}
