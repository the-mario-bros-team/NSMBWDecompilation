//! `daLiftZenKaihei_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Per-frame composite for the `lift_zen_kaihei` actor.
///
/// # Original
/// - Ghidra: `FUN_806E5680` at `0x806E5680` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5680_FUN_806e5680.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaihei` actor; particle block `+0x428`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the state dispatcher (`0x806E4F10`), the particle update
/// (`0x800D7820`), the state body (`0x806E4F30`) and the position apply
/// [`fn_806e52d0`].
///
/// # Safety
/// `actor` must be live and its state byte `+0x588` valid for the dispatcher.
///
/// # Confidence
/// medium - the four calls are literal; `0x806E4F10` is the jump-table switch
/// whose targets Ghidra could not recover, so it and `0x806E4F30` stay as
/// address-only calls.
pub unsafe fn fn_806e5680(actor: usize) {
    // observed: the export prints `FUN_806e4f10()` and `FUN_806e4f30(param_1)`
    // with the actor dropped from the first call.
    abi_call1!(crate::platform::rel(0x806E_4F10), actor);
    abi_call1!(0x800D_7820, actor + 0x428);
    abi_call1!(crate::platform::rel(0x806E_4F30), actor);
    fn_806e52d0(actor);
}
