//! `daLiftRideOff_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Switches state when a rider joins the chain.
///
/// # Original
/// - Ghidra: `FUN_806d6e90` at `0x806D6E90` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6e90_FUN_806d6e90.c`
///
/// # Arguments
/// * `actor` - number-panel lift actor; interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the frame prolog `0x8006CD40`, then switches to `0x8082D7D0` when
/// [`fn_806d6890`] reports a rider.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the prolog, the gate and the state object are literal.
pub unsafe fn fn_806d6e90(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    if fn_806d6890(actor) != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D7D0));
    }
}

/// Rising-count state: redraws the panel and switches when the count grows.
///
/// # Original
/// - Ghidra: `FUN_806d6f20` at `0x806D6F20` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6f20_FUN_806d6f20.c`
///
/// # Arguments
/// * `actor` - number-panel lift actor; previous count `+0xF0A`, cached count
///   `+0xF0B`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the frame prolog `0x8006CD40`, recomputes the count with
/// [`fn_806d6b70`], redraws through `0x806D6680`, switches to `0x8082D810` when
/// the count increased, and caches the new count byte.
///
/// # Safety
/// `actor` must be live and the number panel constructed.
///
/// # Confidence
/// medium - the comparison and the three stores are literal; the redraw callee
/// `0x806D6680` is only identifiable as the panel updater from its `+0xF0B`
/// read.
pub unsafe fn fn_806d6f20(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    let count = fn_806d6b70(actor);
    let previous = platform::read_u8(actor + 0xF0A);
    abi_call2!(crate::platform::rel(0x806D_6680), actor, count);
    if (previous as u32) < count {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D810));
    }
    platform::write_u8(actor + 0xF0B, count as u8);
}

/// Falling-count state: redraws the panel and switches when the count drops.
///
/// # Original
/// - Ghidra: `FUN_806d6fd0` at `0x806D6FD0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6fd0_FUN_806d6fd0.c`
///
/// # Arguments
/// * `actor` - number-panel lift actor; previous count `+0xF0A`, cached count
///   `+0xF0B`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the frame prolog `0x8006CD40`, recomputes the count with
/// [`fn_806d6b70`], redraws through `0x806D6680`, switches to `0x8082D7D0` when
/// `count <= previous`, and caches the new count byte.
///
/// # Safety
/// `actor` must be live and the number panel constructed.
///
/// # Confidence
/// medium - identical to [`fn_806d6f20`] except for the sense of the
/// comparison and the target state; both are literal.
pub unsafe fn fn_806d6fd0(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    let count = fn_806d6b70(actor);
    let previous = platform::read_u8(actor + 0xF0A);
    abi_call2!(crate::platform::rel(0x806D_6680), actor, count);
    if count <= previous as u32 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D7D0));
    }
    platform::write_u8(actor + 0xF0B, count as u8);
}
