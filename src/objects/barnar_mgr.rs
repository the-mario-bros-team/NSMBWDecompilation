//! `daBarnarMgr_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8064b910OutLength, ActUnk8064b910OutOffset};
use crate::game::bases::*;
use crate::game::layouts::{DaBarnarMgr};


/// Splits one wrap-around position into its three visible bands.
///
/// # Original
/// - Ghidra: `FUN_8064b910` at `0x8064b910` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b910_FUN_8064b910.c`
///
/// # Arguments
/// * `this` - water-bubble actor; `+0x3A0` is the visible span and `+0x3A4`
///   the gap before the wrap.
/// * `out_offset` - receives the distance inside the current band.
/// * `out_length` - receives the remaining length of the current band.
///
/// # Returns
/// `0` before the span, `2` after the span/gap and `1` inside the gap;
/// [`wrap_timer_to_span_8064baa0`] supplies the wrapped position.
///
/// # Side effects
/// Writes the two out-parameters.
///
/// # Safety
/// Both out-pointers must be writable `u32` cells and `+0x3A0/+0x3A4` readable.
///
/// # Confidence
/// medium - every comparison and store is literal, but the third arm repeats
/// the `value < span` test that the second arm already excluded, so the export
/// keeps a dead half-condition that is preserved verbatim here.
pub unsafe fn split_wrap_position_8064b910(this: usize, out_offset: usize, out_length: usize) -> u32 {
    let value = wrap_timer_to_span_8064baa0(this);
    let span = DaBarnarMgr::at(this).unk_3a0();
    if value < span {
        ActUnk8064b910OutOffset::at(out_offset).set_unk_0(value);
        ActUnk8064b910OutLength::at(out_length).set_unk_0((span as i32) - (value as i32));
        0
    } else if value < span || span + 10 <= value {
        ActUnk8064b910OutOffset::at(out_offset).set_unk_0(value - (span + 10));
        ActUnk8064b910OutLength::at(out_length).set_unk_0((span + DaBarnarMgr::at(this).unk_3a4() + 10) as i32 - (value as i32));
        2
    } else {
        ActUnk8064b910OutOffset::at(out_offset).set_unk_0(value - span);
        ActUnk8064b910OutLength::at(out_length).set_unk_0((span + 10) as i32 - (value as i32));
        1
    }
}

/// Wraps the `+0x394` timer around the visible span plus a ten-unit gap.
///
/// # Original
/// - Ghidra: `FUN_8064baa0` at `0x8064baa0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064baa0_FUN_8064baa0.c`
///
/// # Arguments
/// * `this` - water-bubble actor.
///
/// # Returns
/// `+0x394` modulo `+0x3A0 + +0x3A4 + 10`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x394..0x3A8` must be readable.
///
/// # Confidence
/// high - the modulus and the two added spans are literal; the divisor is at
/// least `10`, so the division cannot trap.
pub unsafe fn wrap_timer_to_span_8064baa0(this: usize) -> u32 {
    let divisor = DaBarnarMgr::at(this).unk_3a0()
        .wrapping_add(DaBarnarMgr::at(this).unk_3a4())
        .wrapping_add(10);
    let value = DaBarnarMgr::at(this).unk_394();
    // `divwu` by a zero divisor gives 0 (no trap).
    value.wrapping_sub(value.checked_div(divisor).unwrap_or(0).wrapping_mul(divisor))
}
