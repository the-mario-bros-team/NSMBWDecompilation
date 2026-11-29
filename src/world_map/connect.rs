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
