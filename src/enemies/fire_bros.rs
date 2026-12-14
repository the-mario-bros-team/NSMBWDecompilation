//! `daEnFireBros_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Emits the `+0x5EC` sample through the `0x6B` effect class.
///
/// # Original
/// - Ghidra: `FUN_80a55cb0` at `0x80A55CB0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a55cb0_FUN_80a55cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `center_firebar` actor.
///
/// # Side effects
/// Fills a 20-byte stack sample and emits one effect.
///
/// # Safety
/// `+0x5EC` must be a live sample source; the effect helper must be callable.
///
/// # Confidence
/// high - the sample call, the class `0x6B` and the facing mask are literal.
pub unsafe fn fn_80a55cb0(actor: usize) {
    // `addi r4,r1,8`: `0x80064610` keeps this slot's address in `0x80429D98`,
    // so it must be the original's own stack slot.
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        FN_8016F130,
        (actor + 0x5EC) as u32,
        sample.as_mut_ptr() as u32,
    );
    call5(
        FN_80064610,
        0x6B,
        (platform::read_u8(actor + 0x348) & 1) as u32,
        sample.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Seeds the `+0x6DC` countdown from the `0x6E` timer plus ten.
///
/// # Original
/// - Ghidra: `FUN_80a55de0` at `0x80A55DE0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a55de0_FUN_80a55de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `center_firebar` actor.
///
/// # Side effects
/// Writes `+0x6DC`.
///
/// # Safety
/// The actor must be writable and the timer helper callable.
///
/// # Confidence
/// high - the call, the `+10` and the store are literal.
pub unsafe fn fn_80a55de0(actor: usize) {
    let timer = call1(FN_800B2EE0, 0x6E) as i32;
    platform::write_u32(actor + 0x6DC, (timer + 10) as u32);
}
