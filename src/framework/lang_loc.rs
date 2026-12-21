//! `LangLoc`: 2 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_80107c70(record: usize) {
    platform::write_u32(record + 4, 0xFFFF_FFFF);
    platform::write_u32(record + 8, 0xFFFF_FFFF);
    platform::write_u8(record + 0x0C, 0);
    platform::write_u32(record + 0x10, 0);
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
pub unsafe fn fn_80107c90(record: usize, mode: u32, pointer: u32) {
    platform::write_u32(record + 8, mode);
    platform::write_u32(record + 0x10, pointer);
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
        _ => platform::read_u32(record + 4),
    };
    platform::write_u32(record + 4, language_slot);
    match mode {
        0 => platform::write_u32(record, 0),
        1 => {
            let value = match language_slot {
                1 => 1,
                2 => 3,
                3 => 5,
                _ => 1,
            };
            platform::write_u32(record, value);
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
            platform::write_u32(record, value);
        }
        3 => {
            let value = if language_slot == 8 { 11 } else { 10 };
            platform::write_u32(record, value);
        }
        4 => platform::write_u32(record, 12),
        _ => {}
    }
    platform::write_u8(record + 0x0C, 1);
}
