//! `MsgRes_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecMsgResConstruct};
use crate::game::layouts::MsgEntry;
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
pub unsafe fn msg_res_construct(this: usize, data: u32) -> usize {
    let rec_msg_res_construct = RecMsgResConstruct::at(this);
    // observed: `r3`/`r4` pass straight through to 0x802D7680.
    platform::call2(0x802D_7680, this as u32, data);
    rec_msg_res_construct.set_unk_1c(0x8031_79A0);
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
pub unsafe fn msg_res_get_scale(this: u32, group: u32, index: u32) -> u16 {
    // observed: `r3..r5` pass straight through to 0x802D79A0.
    let object = platform::call3(0x802D_79A0, this, group, index) as usize;
    MsgEntry::at(object).scale()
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
pub unsafe fn msg_res_get_font(this: u32, group: u32, index: u32) -> u8 {
    // observed: `r3..r5` pass straight through to 0x802D79A0.
    let object = platform::call3(0x802D_79A0, this, group, index) as usize;
    MsgEntry::at(object).font()
}
