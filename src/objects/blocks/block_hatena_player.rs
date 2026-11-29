//! `daEnBlockHatenaPlayer_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Class-X per-frame step: runs the contact handler while the actor has not
/// reached state `3`, then the effect/scan step when a carrier is attached.
///
/// # Original
/// - Ghidra: `FUN_80a20e70` at `0x80A20E70` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20e70_FUN_80a20e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x6FC`, carrier at `+0x6F8`.
///
/// # Side effects
/// Calls [`fn_80a20bd0`] and, when a carrier is attached, `0x80A20900`.
///
/// # Safety
/// `this` must be a live class-X instance.
///
/// # Confidence
/// medium - the two guards and both calls are literal; `0x80A20900` is not
/// translated (its export carries GQR conversion artifacts).
pub unsafe fn fn_80a20e70(this: usize) {
    if platform::read_u32(this + 0x6FC) != 3 {
        fn_80a20bd0(this);
        if platform::read_u32(this + 0x6F8) != 0 {
            call1(crate::platform::rel(EN58_FN_80A20900), this as u32);
        }
    }
}
