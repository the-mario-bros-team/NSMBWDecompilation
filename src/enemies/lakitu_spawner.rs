//! `daEnWakiJugem_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Probes the four player slots and dispatches on the class word.
///
/// # Original
/// - Ghidra: `FUN_80b19fa0` at `0x80B19FA0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19fa0_FUN_80b19fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x524` is the class word handed to `0x80162D00`.
///
/// # Side effects
/// Calls [`fn_80b19ee0`] when a player is inside, otherwise [`fn_80b19f50`].
///
/// # Safety
/// The player table and the actor must be live.
///
/// # Confidence
/// high - the signed `i != 4` loop guard, the two guards and both arms are
/// literal; the three in-REL callees are already translated.
pub unsafe fn fn_80b19fa0(this: usize) {
    let class = call1(W135_FN_80162D00, platform::read_u32(this + 0x524));

    let mut found = false;
    let mut index: i32 = 0;
    while index != 4 {
        let player = call1(W135_FN_8005F900, index as u32) as usize;
        if player != 0 && call2(crate::platform::rel(W135_FN_80B19CB0), this as u32, player as u32) != 0 {
            found = true;
            break;
        }
        index += 1;
    }

    if found {
        fn_80b19ee0(this, class as i32);
    } else {
        fn_80b19f50(this, class as usize);
    }
}
