//! `daWaterAllRail_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Acquires the owner actor and switches to the "riding the rail" state.
///
/// # Original
/// - Ghidra: `FUN_80754740` at `0x80754740` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754740_FUN_80754740.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the found owner, resolves it, and triggers interface event
/// `0x80832090`.
///
/// # Safety
/// The actor manager and the interface at `+0x394` must be valid.
///
/// # Confidence
/// high - the three local calls and the event address are literal.
pub unsafe fn fn_80754740(actor: usize) {
    let owner = fn_80754670();
    if owner != 0 {
        fn_807546b0(actor, owner);
        fn_807546c0(actor);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_2090));
    }
}

/// Advances the rail path while the owner is alive.
///
/// # Original
/// - Ghidra: `FUN_807547D0` at `0x807547D0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807547d0_FUN_807547d0.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Leaves to event `0x808320D0` when the owner is gone; otherwise adds the
/// height delta from `0x80754620` to `+0x1A4AC`, writes it through
/// [`fn_807545c0`] and advances the 7-bit phase counter `+0x1A4B8`.
///
/// # Safety
/// `actor` must be live and the world pointer valid.
///
/// # Confidence
/// medium - the sequence is literal; `0x80754620` is a paired-single body that
/// is only called here by address, so its internals are not reconstructed.
pub unsafe fn fn_807547d0(actor: usize) {
    if !fn_807546c0(actor) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_20D0));
    }
    // unknown: 0x80754620 is the GQR-damaged height-delta body.
    let delta = call_u32_f64(crate::platform::rel(0x8075_4620), actor as u32) as f32;
    fn_807545c0(platform::read_f32(actor + 0x1A4AC) + delta, actor);
    let phase = platform::read_u16(actor + 0x1A4B8).wrapping_add(1) & 0x7F;
    platform::write_u16(actor + 0x1A4B8, phase);
}

/// Advances the preserved rail height by one frame.
///
/// # Original
/// - Ghidra: `FUN_80754870` at `0x80754870` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754870_FUN_80754870.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the height delta from `0x80754620` to `+0x1A498`, writes the result
/// through [`fn_807545c0`] and advances the 7-bit phase counter `+0x1A4B8`.
///
/// # Safety
/// `actor` must be live and the world pointer valid.
///
/// # Confidence
/// medium - same shape as [`fn_807547d0`] without the owner check; the delta
/// callee is called by address only.
pub unsafe fn fn_80754870(actor: usize) {
    let delta = call_u32_f64(crate::platform::rel(0x8075_4620), actor as u32) as f32;
    fn_807545c0(platform::read_f32(actor + 0x1A498) + delta, actor);
    let phase = platform::read_u16(actor + 0x1A4B8).wrapping_add(1) & 0x7F;
    platform::write_u16(actor + 0x1A4B8, phase);
}
