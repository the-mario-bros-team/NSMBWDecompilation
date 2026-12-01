//! `daKokoopaThreewayBlitz_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the `0x8006CD40` frame reset, the position call and the ground test.
///
/// # Original
/// - Ghidra: `FUN_806ba660` at `0x806BA660` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba660_FUN_806ba660.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40`, [`fn_806ba630`], then [`fn_806ba5e0`]; when the ground
/// test succeeds it calls the generic teardown `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live and its collision data valid.
///
/// # Confidence
/// high - `r31` preserves the actor across all three calls, and the single
/// branch is the `fn_806ba5e0` result test.
pub unsafe fn fn_806ba660(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    fn_806ba630(actor);
    if fn_806ba5e0(actor) != 0 {
        abi_call1!(0x8016_2510, actor);
    }
}
