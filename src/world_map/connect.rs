//! `dWmConnect_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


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
pub unsafe fn fn_80771800(this: usize) -> usize {
    platform::write_u32(this, crate::platform::rel(0x8081_7318));
    abi_call5!(0x802D_C9A0, this + 4, crate::platform::rel(0x8077_1860u32), crate::platform::rel(0x8077_1870u32), 0x54, 0xC0);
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
pub unsafe fn fn_80771870(this: usize, free: i32) -> usize {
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
pub unsafe fn fn_807718b0(this: usize, free: i32) -> usize {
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
pub unsafe fn fn_80772180(this: usize) -> u32 {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let player = platform::read_u32(manager + 0x54) & 0xFF;
    if player == 0xFF {
        return 0;
    }
    // unknown: 0x800F9840 maps a player id to a character/type kind.
    let kind = abi_call1!(0x800F_9840, player);
    if kind == 5 || kind == 7 || kind == 9 {
        return 0;
    }
    let mode = platform::read_u32(this + 0x3388);
    if abi_call2!(0x800F_D310, mode, player) != 0 {
        return 0;
    }
    if mode == 7 && player == 0x25 {
        return 0;
    }
    let player_object = platform::read_u32(manager + 0x44);
    let first = abi_call3!(0x800F_AE80, mode, player, player_object);
    if first == 0 && abi_call3!(0x800F_AF70, mode, player, player_object) == 0 {
        return 0;
    }
    1
}
