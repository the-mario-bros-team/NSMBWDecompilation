//! `daRotDokan_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Same hit-test step as [`fn_80730440`], then switches to the second state.
///
/// # Original
/// - Ghidra: `FUN_807304d0` at `0x807304D0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807304d0_FUN_807304d0.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor; state object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On a hit, runs the same five calls as [`fn_80730440`] and then asks the state
/// object to enter descriptor `0x80830AD8` (the second one registered by
/// [`fn_807306f0`]).
///
/// # Safety
/// `actor` must be a fully constructed actor and the state object `+0x394` live.
///
/// # Confidence
/// medium - the descriptor address and the call order are literal; the callees
/// are untranslated.
pub unsafe fn fn_807304d0(actor: usize) {
    let hit = abi_call2!(crate::platform::rel(0x8072_FB30), actor, 0);
    if hit != 0 {
        abi_call2!(crate::platform::rel(0x8072_FBA0), actor, hit);
        abi_call1!(crate::platform::rel(0x8073_0360), actor);
        abi_call1!(crate::platform::rel(0x8072_FD90), actor);
        abi_call1!(crate::platform::rel(0x8072_FE10), actor);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0AD8));
    }
}

/// Switches the rotating cannon to its third state when the follower turned.
///
/// # Original
/// - Ghidra: `FUN_80730570` at `0x80730570` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730570_FUN_80730570.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor; state object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the local yaw-change test [`fn_8072fc60`] and, when it reports a change,
/// enters descriptor `0x80830B18` (the third one registered by
/// [`fn_807306f0`]).
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// high - the guard, the callee and the descriptor are explicit; the C prints the
/// callee without arguments, but [`fn_8072fc60`] is translated in this file and
/// takes the actor.
pub unsafe fn fn_80730570(actor: usize) {
    // observed: the export prints `FUN_8072fc60()` with the `this` argument
    // dropped; the sibling body fn_8072fc60 takes the actor.
    if fn_8072fc60(actor) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0B18));
    }
}

/// Applies the follower rotation and the shared post-step.
///
/// # Original
/// - Ghidra: `FUN_807305d0` at `0x807305D0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807305d0_FUN_807305d0.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_8072fd20`] (rotates the follower) and `0x8072FE10`.
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// medium - the two calls are literal; the C drops both `this` arguments, so the
/// signatures come from the translated sibling [`fn_8072fd20`] and from the
/// neighbouring call sites.
pub unsafe fn fn_807305d0(actor: usize) {
    // observed: the export prints `FUN_8072fd20()` with the argument dropped.
    fn_8072fd20(actor);
    abi_call1!(crate::platform::rel(0x8072_FE10), actor);
}

/// Re-runs the position writer and switches states when the yaw matched.
///
/// # Original
/// - Ghidra: `FUN_80730610` at `0x80730610` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730610_FUN_80730610.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor; state object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the position writer `0x80730360`, then the local yaw test
/// [`fn_8072fcc0`]; on a match it enters descriptor `0x80830AD8`.
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// medium - the descriptor and the guard are literal; `0x80730360` is a
/// paired-single export and stays an address call.
pub unsafe fn fn_80730610(actor: usize) {
    // observed: the export prints `FUN_80730360()` with the argument dropped.
    abi_call1!(crate::platform::rel(0x8073_0360), actor);
    if fn_8072fcc0(actor) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0AD8));
    }
}
