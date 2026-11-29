//! `dKinokoKasaColorDraw_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800BC460
// ---------------------------------------------------------------------------

/// Hands the five `0x2C`-stride slots at `+0xCC` to `0x80166EF0`.
///
/// # Original
/// - Ghidra: `FUN_800bc460` at `0x800BC460` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bc460_FUN_800bc460.c`
/// - observed: `uVar1 = param_2 + 0xcc; do { FUN_80166ef0(param_1, uVar1, 0);
///   uVar1 = uVar1 + 0x2c; } while (uVar1 < param_2 + 0x150U);`.
///
/// # Arguments
/// - `owner`: the first argument of every submit call.
/// - `record`: base of the `0x2C`-stride array; the walk starts at `+0xCC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three submit calls on `0x80166EF0`, the last `0x2C` block ending at
/// `+0x124`.
///
/// # Safety
/// Every visited address must be a live object.
///
/// # Confidence
/// high - the stride, the start and the bound are literal.
pub unsafe fn fn_800bc460(owner: u32, record: usize) {
    let mut slot = record + 0xcc;
    while slot < record + 0x150 {
        platform::call3(0x8016_6EF0, owner, slot as u32, 0);
        slot += 0x2c;
    }
}
