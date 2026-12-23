//! `dPyAnmMain_HIO_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005DCD0 - clear then re-seed the 177-entry table
// ---------------------------------------------------------------------------

/// Calls `0x8005DC80` on each of the 177 (`0x84C / 0xC`) 12-byte entries, then
/// re-seeds the whole table through [`d_py_anm_main_hio_reset_param`].
///
/// # Original
/// - Ghidra: `FUN_8005DCD0` at `0x8005DCD0` (96 bytes)
/// - Symbol: `dPyAnmMain_HIO_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005dcd0_FUN_8005dcd0.c`
///
/// # Arguments
/// - `table`: first entry of the 12-byte-entry table.
///
/// # Returns
/// `table`, unchanged.
///
/// # Side effects
/// Calls `0x8005DC80` 177 times and [`d_py_anm_main_hio_reset_param`] once.
///
/// # Safety
/// `table` must be writable for `0x84C` bytes.
///
/// # Confidence
/// high - the loop bound, stride and both calls are exact.
pub unsafe fn d_py_anm_main_hio_ctor(table: usize) -> usize {
    let mut entry = table;
    loop {
        let _ = platform::call1(TRACK_CLEAR_8005DC80, entry as u32);
        entry += TRACK_ENTRY_STRIDE;
        if entry >= table + TRACK_TABLE_SPAN {
            break;
        }
    }
    d_py_anm_main_hio_reset_param(table);
    table
}

// ---------------------------------------------------------------------------
// 0x8005DD30 - seed the 177 entries with their index
// ---------------------------------------------------------------------------

/// Calls [`d_py_anm_hio_reset_param`] on each of the 177 12-byte entries, passing the entry's
/// index.
///
/// # Original
/// - Ghidra: `FUN_8005DD30` at `0x8005DD30` (80 bytes)
/// - Symbol: `dPyAnmMain_HIO_c::resetParam()`
/// - Evidence: `work/ghidra/main-gb/export/8005dd30_FUN_8005dd30.c`
///
/// # Arguments
/// - `table`: first entry of the 12-byte-entry table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes every entry through [`d_py_anm_hio_reset_param`].
///
/// # Safety
/// `table` must be writable for `0x84C` bytes.
///
/// # Confidence
/// high - the loop bound and stride are exact.
pub unsafe fn d_py_anm_main_hio_reset_param(table: usize) {
    let mut entry = table;
    let mut index = 0u32;
    while index < TRACK_ENTRY_COUNT {
        d_py_anm_hio_reset_param(entry, index);
        index += 1;
        entry += TRACK_ENTRY_STRIDE;
    }
}
