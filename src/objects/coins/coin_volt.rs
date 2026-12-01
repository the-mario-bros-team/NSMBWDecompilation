//! `daEnCoinVolt_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Re-scans for a class-`0x23C` match and, if one exists, re-applies its
/// lane offset and switches to state `0x80353930`.
///
/// # Original
/// - Ghidra: `FUN_80a45780` at `0x80A45780` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45780_FUN_80a45780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; key byte at `+0xADC`, class vtable at `+0x60`.
///
/// # Side effects
/// Calls [`fn_80a45650`], then [`fn_80a456b0`] and [`fn_80a456c0`] with the
/// match, then the class `+0xD4` set-state method.
///
/// # Safety
/// The class vtable must be valid.
///
/// # Confidence
/// medium - the guard and all three calls are literal; the export prints
/// [`fn_80a45650`] with no argument, so `this` is passed by inference.
pub unsafe fn fn_80a45780(this: usize) {
    let found = fn_80a45650(this);
    if found != 0 {
        fn_80a456b0(this, found);
        fn_80a456c0(this);
        let set_state =
            platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, EN59_STATE_80353930);
    }
}
