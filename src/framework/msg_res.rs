//! `MsgRes_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CE700
// ---------------------------------------------------------------------------

/// Initialises a small message object and returns it.
///
/// # Original
/// - Ghidra: `FUN_800ce700` at `0x800CE700` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce700_FUN_800ce700.c`
/// - observed: `FUN_802d7680();`, `*(undefined **)(param_1 + 0x1c) =
///   &DAT_803179a0;` and `return param_1;`.
///
/// # Arguments
/// - `this`: object to initialise.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base initialiser and writes the vtable at `+0x1C`.
///
/// # Safety
/// `this` must be writable at `+0x1C`.
///
/// # Confidence
/// high - the call, the store and the return are literal.
pub unsafe fn fn_800ce700(this: usize) -> usize {
    platform::call0(0x802D_7680);
    write_u32(this + 0x1c, 0x8031_79A0);
    this
}

// ---------------------------------------------------------------------------
// 0x800CE7A0
// ---------------------------------------------------------------------------

/// Reads the sixteen-bit field `+4` of the current message object.
///
/// # Original
/// - Ghidra: `FUN_800ce7a0` at `0x800CE7A0` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce7a0_FUN_800ce7a0.c`
/// - observed: `iVar1 = FUN_802d79a0(); return *(undefined2 *)(iVar1 + 4);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The `u16` at `+4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x802D79A0` must return a live object.
///
/// # Confidence
/// high - two literal operations.
pub unsafe fn fn_800ce7a0() -> u16 {
    let object = call0_ret(0x802D_79A0) as usize;
    read_u16(object + 4)
}

// ---------------------------------------------------------------------------
// 0x800CE7D0
// ---------------------------------------------------------------------------

/// Reads the byte field `+6` of the current message object.
///
/// # Original
/// - Ghidra: `FUN_800ce7d0` at `0x800CE7D0` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce7d0_FUN_800ce7d0.c`
/// - observed: `iVar1 = FUN_802d79a0(); return *(undefined1 *)(iVar1 + 6);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `+6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x802D79A0` must return a live object.
///
/// # Confidence
/// high - two literal operations.
pub unsafe fn fn_800ce7d0() -> u8 {
    let object = call0_ret(0x802D_79A0) as usize;
    read_u8(object + 6)
}
