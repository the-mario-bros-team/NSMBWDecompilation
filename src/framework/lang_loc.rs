//! `LangLoc`: 2 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::LangLoc;
use crate::game::worldmap::*;


/// Resets the `+0xE0` mode record.
///
/// # Original
/// - Ghidra: `FUN_80107C70` at `0x80107C70` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107c70_FUN_80107c70.c`
///
/// # Arguments
/// * `record` - address of the record (the original passes `this + 0xE0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `-1` at `+0x04` and `+0x08`, a zero byte at `+0x0C` and zero at
/// `+0x10`.
///
/// # Safety
/// `record .. record + 0x14` must be writable.
///
/// # Confidence
/// high - four literal stores.
pub unsafe fn lang_loc_construct(record: usize) {
    let loc = LangLoc::at(record);
    loc.set_language(0xFFFF_FFFF);
    loc.set_locale(0xFFFF_FFFF);
    loc.set_ready(0);
    loc.set_strings(0);
}

/// Maps a language id and mode to the message table index.
///
/// # Original
/// - Ghidra: `FUN_80107C90` at `0x80107C90` (560 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107c90_FUN_80107c90.c`
///
/// # Arguments
/// * `record` - `+0x00` result index, `+0x04` language slot, `+0x08` mode,
///   `+0x0C` valid byte, `+0x10` pointer argument.
/// * `mode` - stored at `+0x08` (values `0..=4` select a mapping).
/// * `pointer` - stored at `+0x10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the language id from `0x801DD320`, stores it at `+0x04`, selects the
/// result index at `+0x00` from the `(mode, language)` pair and sets the valid
/// byte at `+0x0C`.
///
/// # Safety
/// `record` must be writable for `0x14` bytes.
///
/// # Confidence
/// high - every table entry of the two-level switch is literal in the export.
pub unsafe fn lang_loc_initialize(record: usize, mode: u32, pointer: u32) {
    let loc = LangLoc::at(record);
    loc.set_locale(mode);
    loc.set_strings(pointer);
    let language = call0_u32(FUN_801DD320) as u8;
    let language_slot = match language {
        0 => 0u32,
        1 => 1,
        2 => 4,
        3 => 2,
        4 => 3,
        5 => 5,
        6 => 6,
        7 => 7,
        8 => 8,
        9 => 9,
        _ => loc.language(),
    };
    loc.set_language(language_slot);
    match mode {
        0 => loc.set_column_set(0),
        1 => {
            let value = match language_slot {
                1 => 1,
                2 => 3,
                3 => 5,
                _ => 1,
            };
            loc.set_column_set(value);
        }
        2 => {
            let value = match language_slot {
                1 => 2,
                2 => 4,
                3 => 6,
                4 => 7,
                5 => 8,
                6 => 9,
                _ => 2,
            };
            loc.set_column_set(value);
        }
        3 => {
            let value = if language_slot == 8 { 11 } else { 10 };
            loc.set_column_set(value);
        }
        4 => loc.set_column_set(12),
        _ => {}
    }
    loc.set_ready(1);
}
