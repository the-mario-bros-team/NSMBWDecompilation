//! `daWakiWoodBox_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Ticks the box-iron-machine hit-effect timer.
///
/// # Original
/// `FUN_8074EA10`, `0x8074EA10`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074ea10_FUN_8074ea10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - box-iron-machine object; timer `+0x51C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements the halfword timer when non-zero; at zero it reloads the timer
/// from the float constant at `0x807CE6B0` and calls [`fn_8074e980`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the timer reload is the C's `(short)(int)` conversion of the constant.
pub unsafe fn fn_8074ea10(actor: usize) {
    let mut timer = platform::read_u16(actor + 0x51C);
    if timer != 0 {
        timer = timer.wrapping_sub(1);
        platform::write_u16(actor + 0x51C, timer);
    }
    if timer == 0 {
        platform::write_u16(
            actor + 0x51C,
            platform::read_f32(crate::platform::rel(0x807C_E6B0)) as i32 as u16,
        );
        fn_8074e980(actor);
    }
}
