//! `daRotarionGhostParent_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Enters descriptor `0x80830D60` once, then applies the angle step.
///
/// # Original
/// - Ghidra: `FUN_80732c80` at `0x80732C80` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732c80_FUN_80732c80.c`
///
/// # Arguments
/// * `actor` - live actor; state object `+0x394`, latch `+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x440` is still zero, switches the state object to descriptor
/// `0x80830D60`; always runs [`fn_80732c00`].
///
/// # Safety
/// `actor` must be live and `+0x394` a live state object.
///
/// # Confidence
/// high - the latch, the descriptor and the tail call are literal.
pub unsafe fn fn_80732c80(actor: usize) {
    if platform::read_i32(actor + 0x440) == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0D60));
    }
    fn_80732c00(actor);
}

/// Advances the float accumulator up to its upper limit, then steps the angle.
///
/// # Original
/// - Ghidra: `FUN_80732d00` at `0x80732D00` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732d00_FUN_80732d00.c`
///
/// # Arguments
/// * `actor` - live actor; accumulator `+0x454`, upper limit `+0x450`, state
///   object `+0x394`, table index `+0x438`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `DAT_807cd7b8[index]` to `+0x454`; when the result reaches `+0x450` it
/// clamps to the limit and switches to descriptor `0x80830DA0`. Always runs
/// [`fn_80732c00`].
///
/// # Safety
/// `actor` must be live and `+0x438` must index the float table in range.
///
/// # Confidence
/// high - the table, the clamp and the descriptor are literal.
pub unsafe fn fn_80732d00(actor: usize) {
    let step = platform::read_f32(crate::platform::rel(0x807C_D7B8) + platform::read_i32(actor + 0x438) as usize * 4);
    let value = platform::read_f32(actor + 0x454) + step;
    platform::write_f32(actor + 0x454, value);
    if platform::read_f32(actor + 0x450) <= value {
        platform::write_f32(actor + 0x454, platform::read_f32(actor + 0x450));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0DA0));
    }
    fn_80732c00(actor);
}

/// Enters descriptor `0x80830DE0` once, then applies the angle step.
///
/// # Original
/// - Ghidra: `FUN_80732da0` at `0x80732DA0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732da0_FUN_80732da0.c`
///
/// # Arguments
/// * `actor` - live actor; state object `+0x394`, latch `+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x440` is still zero, switches to descriptor `0x80830DE0`; always runs
/// [`fn_80732c00`].
///
/// # Safety
/// `actor` must be live and `+0x394` a live state object.
///
/// # Confidence
/// high - the latch, the descriptor and the tail call are literal.
pub unsafe fn fn_80732da0(actor: usize) {
    if platform::read_i32(actor + 0x440) == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0DE0));
    }
    fn_80732c00(actor);
}

/// Retreats the float accumulator to its lower limit, then steps the angle.
///
/// # Original
/// - Ghidra: `FUN_80732e20` at `0x80732E20` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732e20_FUN_80732e20.c`
///
/// # Arguments
/// * `actor` - live actor; accumulator `+0x454`, lower limit `+0x44C`, state
///   object `+0x394`, table index `+0x438`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `DAT_807cd7b8[index]` from `+0x454`; when the result falls to
/// `+0x44C` it clamps and switches to descriptor `0x80830D20`. Always runs
/// [`fn_80732c00`].
///
/// # Safety
/// `actor` must be live and `+0x438` must index the float table in range.
///
/// # Confidence
/// high - the table, the clamp and the descriptor are literal.
pub unsafe fn fn_80732e20(actor: usize) {
    let step = platform::read_f32(crate::platform::rel(0x807C_D7B8) + platform::read_i32(actor + 0x438) as usize * 4);
    let value = platform::read_f32(actor + 0x454) - step;
    platform::write_f32(actor + 0x454, value);
    if value <= platform::read_f32(actor + 0x44C) {
        platform::write_f32(actor + 0x454, platform::read_f32(actor + 0x44C));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0D20));
    }
    fn_80732c00(actor);
}
