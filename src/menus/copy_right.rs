//! `daCopyRight_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Raises the actor's height by the current player's `+0x3F8` speed.
///
/// # Original
/// - Ghidra: `FUN_80652410` at `0x80652410` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652410_FUN_80652410.c`
///
/// # Arguments
/// * `actor` - actor whose height lives at `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the current player through `0x80162590` and adds its `+0x3F8` float to
/// `actor + 0xB0`.
///
/// # Safety
/// The player getter must return a live player; `actor` must be live.
///
/// # Confidence
/// medium - the addend offset is literal, but `0x80162590` is called without
/// arguments by the export; its identity as the player getter is `// inferred:`
/// from every other call site in this REL.
pub unsafe fn fn_80652410(actor: usize) {
    let player = abi_call1!(0x8016_2590, actor) as usize;
    let height = platform::read_f32(actor + 0xB0) + platform::read_f32(player + 0x3F8);
    platform::write_f32(actor + 0xB0, height);
}
