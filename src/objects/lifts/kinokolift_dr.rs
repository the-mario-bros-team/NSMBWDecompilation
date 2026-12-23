//! `dKinokoliftDr_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;
use crate::game::layouts::{DKinokoliftDr};


// ---------------------------------------------------------------------------
// 0x800BCA40
// ---------------------------------------------------------------------------

/// Applies one timed scale and state halfword to a large stage object.
///
/// The `+0xDFC` float is `time * r2-0x693C`, the `+0xE00` halfword is the
/// supplied state, and the `+4` transform block is then published.
///
/// # Original
/// - Ghidra: `FUN_800bca40` at `0x800BCA40` (24 bytes)
/// - Symbol: `dKinokoliftDr_c::calc( float, unsigned short )`
/// - Evidence: `work/ghidra/main-gb/export/800bca40_FUN_800bca40.c`
/// - observed: `fVar1 = *(float *)(unaff_r2 + -0x693c);`,
///   `*(undefined2 *)(param_2 + 0xe00) = param_3;`,
///   `*(float *)(param_2 + 0xdfc) = (float)((double)fVar1 * param_1);` and
///   `FUN_8000d820(param_2 + 4);`.
///
/// # Arguments
/// - `time`: un-scaled time value (a `double` in the original ABI).
/// - `this`: object with the `+0xDFC`/`+0xE00` fields.
/// - `state`: halfword written to `+0xE00`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two stores and one transform publication.
///
/// # Safety
/// `this + 4` must be a live transform and `this + 0xDFC` writable.
///
/// # Confidence
/// high - the multiply, both stores and the call are literal.
pub unsafe fn calc(time: f64, this: usize, state: u16) {
    let scale = read_f32(W88_F_693C);
    DKinokoliftDr::at(this).set_unk_e00(state);
    DKinokoliftDr::at(this).set_unk_dfc((scale as f64 * time) as f32);
    // observed 0x800BCA54: a tail call with f1 (`time`) and r4 (`state`)
    // still the entry values (`acm_line(float, unsigned short)`).
    crate::platform::guest_fn!(W88_TRANSFORM_POST, fn(u32, u32, f64))(
        (this + 4) as u32,
        u32::from(state),
        time,
    );
}
