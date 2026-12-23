//! `daEnFireBros_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DaEnFireBros};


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
pub unsafe fn fire_bros_spawn_actor_0x6b_80a55cb0(actor: usize) {
    let act = DActor::at(actor);
    let fb = DaEnFireBros::at(actor);
    // `addi r4,r1,8`: `0x80064610` keeps this slot's address in `0x80429D98`,
    // so it must be the original's own stack slot.
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        fb.sample_source_addr(),
        sample.as_mut_ptr() as u32,
    );
    call5(
        D_ACTOR_CONSTRUCT,
        0x6B,
        (act.facing() & 1) as u32,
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
pub unsafe fn fire_bros_seed_countdown_80a55de0(actor: usize) {
    let fb = DaEnFireBros::at(actor);
    let timer = call1(D_GAME_COM_RND_INT, 0x6E) as i32;
    fb.set_countdown((timer + 10) as u32);
}
