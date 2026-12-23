//! `dWmConnect_c`: the point-and-route graph of the world map, 3 functions.
//!
//! Start at [`d_wm_connect_ctor`] (its first function). The fields are typed by the
//! [`DWmConnect`] view of guest memory (`layouts/worldmap/dWmConnect_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DInfo, DWmConnect};
use super::engine::*;


/// Constructs one `0x3F08`-byte record of the manager's third inline array.
///
/// # Original
/// - Ghidra: `FUN_80771800` at `0x80771800` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771800_FUN_80771800.c`
///
/// # Arguments
/// * `this` - one `0x3F08`-byte array element.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Installs vtable `0x80817318` at `+0x00` and builds a `0xC0`-entry,
/// `0x54`-stride pool at `+0x04` (slot ctor `0x80771860`, dtor `0x80771870`).
///
/// # Safety
/// `this` must point to a writable `0x3F08`-byte element.
///
/// # Confidence
/// high - the vtable and the pool arguments are literal.
pub unsafe fn d_wm_connect_ctor(this: usize) -> usize {
    platform::write_u32(this, crate::platform::rel(0x8081_7318));
    abi_call5!(CONSTRUCT_ARRAY, this + 4, crate::platform::rel(0x8077_1860u32), crate::platform::rel(0x8077_1870u32), 0x54, 0xC0);
    this
}

/// Destroys one `0x3F08`-record slot, then optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80771870` at `0x80771870` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771870_FUN_80771870.c`
///
/// # Arguments
/// * `this` - slot to release.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Frees `this` when both guards hold.
///
/// # Safety
/// `this` must be null or a live slot.
///
/// # Confidence
/// high - the two guards and the free call are literal.
pub unsafe fn d_pnt_dtor(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys one `0x3F08`-byte record and its inner pool, then optionally frees.
///
/// # Original
/// - Ghidra: `FUN_807718b0` at `0x807718b0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807718b0_FUN_807718b0.c`
///
/// # Arguments
/// * `this` - record to tear down.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Always runs the pool teardown `0x802DCA98(this + 4, 0x80771870, 0x54,
/// 0xC0)` when `this` is non-null, then frees when `free > 0`. The export
/// folds the two conditions into one comma expression.
///
/// # Safety
/// `this` must be null or a live record.
///
/// # Confidence
/// high - the teardown, the stride and the free are literal.
pub unsafe fn d_wm_connect_dtor(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the comma expression always runs the array teardown.
        abi_call4!(0x802D_CA98, this + 4, crate::platform::rel(0x8077_1870u32), 0x54, 0xC0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Decides whether the current player may enter the forest-object trigger.
///
/// # Original
/// - Ghidra: `FUN_80772180` at `0x80772180` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772180_FUN_80772180.c`
///
/// # Arguments
/// * `this` - manager; `+0x3388` is a mode/course word.
///
/// # Returns
/// `1` when the player passes every gate, `0` otherwise (unknown slot, a
/// rejected character kind, a course mismatch or both accessor probes failing).
///
/// # Side effects
/// Reads the player manager `0x80429F7C` (`+0x54` player id, `+0x44` a
/// per-player object) and calls the character/type predicates `0x800F9840`,
/// `0x800FD310`, `0x800FAE80` and `0x800FAF70`. No writes.
///
/// # Safety
/// Both the global manager and `this` must be live.
///
/// # Confidence
/// medium - every branch and call is literal; the callee roles are inferred
/// from their argument shapes.
pub unsafe fn check_saved_course_is_eligible_80772180(this: usize) -> u32 {
    let connect = DWmConnect::at(this);
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(manager);
    let player = info.unk_54() & 0xFF;
    if player == 0xFF {
        return 0;
    }
    // unknown: 0x800F9840 maps a player id to a character/type kind.
    let kind = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, player);
    if kind == 5 || kind == 7 || kind == 9 {
        return 0;
    }
    let mode = connect.unk_3388();
    if abi_call2!(D_WM_LIB_IS_KOOPA_JR_EVENT, mode, player) != 0 {
        return 0;
    }
    if mode == 7 && player == 0x25 {
        return 0;
    }
    let player_object = info.unk_44();
    let first = abi_call3!(D_WM_LIB_IS_COURSE_FIRST_OMOTE_CLEAR, mode, player, player_object);
    if first == 0 && abi_call3!(D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR, mode, player, player_object) == 0 {
        return 0;
    }
    1
}
