//! `dDvdErrorWideMsg_c`: 4 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;


/// Clears the message record and the two sub-records it owns.
///
/// # Original
/// - Ghidra: `FUN_80107890` at `0x80107890` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107890_FUN_80107890.c`
///
/// # Arguments
/// * `this` - message record; `+0xE0` is the mode record and `+0xF4` the
///   language pointer table.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Resets `+0xE0` through [`fn_80107c70`], installs the pointer table through
/// [`fn_80107ad0`], then clears `0xE0` bytes starting at `+0x00`.
///
/// # Safety
/// `this` must be writable for `0x150` bytes.
///
/// # Confidence
/// high - the two calls and the two interleaved clear loops are literal; the
/// loops cover `0x00..0xE0` exactly.
pub unsafe fn fn_80107890(this: usize) -> usize {
    fn_80107c70(this + 0xE0);
    crate::platform::in_frame(0x8010_7AD0, || fn_80107ad0(this + 0xF4));
    let mut i = 0usize;
    while i < 7 {
        let pair = this + 0xA8 + i * 8;
        platform::write_u32(pair, 0);
        platform::write_u32(pair + 4, 0);
        let six = this + i * 0x18;
        let mut j = 0usize;
        while j < 6 {
            platform::write_u32(six + j * 4, 0);
            j += 1;
        }
        i += 1;
    }
    this
}

/// Copies fourteen words of the message table and rebuilds all string slots.
///
/// # Original
/// - Ghidra: `FUN_80107920` at `0x80107920` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107920_FUN_80107920.c`
/// - Removed: the modelled `0x802DCD74` pair call. It is the outlined
///   `_savegpr_27` prologue helper, which preserves the incoming `r3`/`r4`; the
///   owner and source are now the live parameters.
///
/// # Arguments
/// * `param_1` - the dispenser owner, writable for at least `0x100` bytes
///   (incoming `r3`).
/// * `param_2` - the fourteen-word message source (incoming `r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies fourteen words from the source to `owner + 0xA8`, calls
/// [`fn_801079e0`] for each of the three columns, then installs the mode record
/// through [`fn_80107c90`].
///
/// # Safety
/// `param_1` must be writable for at least `0x100` bytes and `param_2` must be a
/// readable source of fourteen words.
///
/// # Confidence
/// medium - the loop bounds, copy and three calls are literal; the
/// `(owner, source)` roles are the incoming `r3`/`r4` arguments.
pub unsafe fn fn_80107920(param_1: u32, param_2: u32) {
    let owner = param_1 as usize;
    let source = param_2 as usize;
    let mut i = 0usize;
    while i < 0x0E {
        let value = platform::read_u32(source + i * 4);
        platform::write_u32(owner + 0xA8 + i * 4, value);
        let mut column = 0u32;
        while column < 3 {
            crate::platform::in_frame(0x8010_79E0, || fn_801079e0(owner, i as u32, column));
            column += 1;
        }
        i += 1;
    }
    crate::platform::in_frame(0x8010_7C90, || fn_80107c90(owner + 0xE0, 1, (owner + 0xF4) as u32));
}

/// Returns one string-slot word for a message column.
///
/// # Original
/// - Ghidra: `FUN_801079B0` at `0x801079B0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801079b0_FUN_801079b0.c`
///
/// # Arguments
/// * `this` - message record.
/// * `column` - column index `0..=4`; `4` returns the shared language table.
///
/// # Returns
/// For `column == 4` the address `r13 - 0x65D8`; otherwise the word at
/// `this + 0xE0 + mode * 0xC + column * 4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The computed address must be readable.
///
/// # Confidence
/// medium - the arithmetic is literal; the meaning of the `+0xE0` selector is
/// inferred from [`fn_80107c90`], which writes the same record.
pub unsafe fn fn_801079b0(this: usize, column: u32) -> u32 {
    if column == 4 {
        return (SDA_BASE - 0x65D8) as u32;
    }
    let mode = platform::read_u32(this + 0xE0) as usize;
    platform::read_u32(this + 0xE0 + mode * 0xC + column as usize * 4)
}

/// Tests whether a column uses generated slot text.
///
/// # Original
/// - Ghidra: `FUN_80107AB0` at `0x80107AB0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107ab0_FUN_80107ab0.c`
///
/// # Arguments
/// * `_owner` - unused by the export.
/// * `column` - string column.
///
/// # Returns
/// `1` for columns `0` and `2`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only compares its second argument.
///
/// # Confidence
/// high - the two comparisons and the constant result are literal.
pub unsafe fn fn_80107ab0(_owner: usize, column: u32) -> u32 {
    if column == 0 || column == 2 {
        1
    } else {
        0
    }
}
