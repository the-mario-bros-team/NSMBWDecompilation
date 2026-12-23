//! `dDvdErrorWideMsg_c`: 4 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDDvdErrorWideMsgInitializeSource, RecSetStringSlotStringsAddr, RecSetTitleTitlesAddr, RecStringStringsAddr};
use crate::game::layouts::DDvdErrorWideMsg;
use crate::game::worldmap::*;

impl DDvdErrorWideMsg {
    /// Stores the title string of column set `set` (14 sets).
    pub unsafe fn set_title(&self, set: usize, title: u32) {
        RecSetTitleTitlesAddr::at(self.titles_addr() as usize).set_unk_0_by_4(set, title);
    }

    /// Returns the built string of message type `kind` in column set `set` (14 x 3 table).
    pub unsafe fn string(&self, set: usize, kind: usize) -> u32 {
        RecStringStringsAddr::at(self.strings_addr() as usize + set * 0xc).unk_0_by_4(kind)
    }

    /// Stores a string by its flat index into the 14 x 3 table.
    pub unsafe fn set_string_slot(&self, slot: usize, string: u32) {
        RecSetStringSlotStringsAddr::at(self.strings_addr() as usize).set_unk_0_by_4(slot, string);
    }
}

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
/// Resets `+0xE0` through [`lang_loc_construct`], installs the pointer table through
/// [`lang_loc_string_construct`], then clears `0xE0` bytes starting at `+0x00`.
///
/// # Safety
/// `this` must be writable for `0x150` bytes.
///
/// # Confidence
/// high - the two calls and the two interleaved clear loops are literal; the
/// loops cover `0x00..0xE0` exactly.
pub unsafe fn d_dvd_error_wide_msg_construct(this: usize) -> usize {
    let msg = DDvdErrorWideMsg::at(this);
    lang_loc_construct(msg.language().addr() as usize);
    let names = msg.language_names().addr() as usize;
    crate::platform::in_frame(0x8010_7AD0, || lang_loc_string_construct(names));
    // Unrolled by two column sets per pass.
    let mut i = 0usize;
    while i < 7 {
        msg.set_title(i * 2, 0);
        msg.set_title(i * 2 + 1, 0);
        let mut j = 0usize;
        while j < 6 {
            msg.set_string_slot(i * 6 + j, 0);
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
/// [`hash_39103005_6_b6_bb680`] for each of the three columns, then installs the mode record
/// through [`lang_loc_initialize`].
///
/// # Safety
/// `param_1` must be writable for at least `0x100` bytes and `param_2` must be a
/// readable source of fourteen words.
///
/// # Confidence
/// medium - the loop bounds, copy and three calls are literal; the
/// `(owner, source)` roles are the incoming `r3`/`r4` arguments.
pub unsafe fn d_dvd_error_wide_msg_initialize(param_1: u32, param_2: u32) {
    let owner = param_1 as usize;
    let msg = DDvdErrorWideMsg::at(owner);
    let source = param_2 as usize;
    let mut i = 0usize;
    while i < 0x0E {
        let value = RecDDvdErrorWideMsgInitializeSource::at(source).unk_0_by_4(i);
        msg.set_title(i, value);
        let mut column = 0u32;
        while column < 3 {
            crate::platform::in_frame(0x8010_79E0, || hash_39103005_6_b6_bb680(owner, i as u32, column));
            column += 1;
        }
        i += 1;
    }
    let language = msg.language().addr() as usize;
    let names = msg.language_names().addr();
    crate::platform::in_frame(0x8010_7C90, || lang_loc_initialize(language, 1, names));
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
/// inferred from [`lang_loc_initialize`], which writes the same record.
pub unsafe fn d_dvd_error_wide_msg_get(this: usize, column: u32) -> u32 {
    if column == 4 {
        return (SDA_BASE - 0x65D8) as u32;
    }
    let msg = DDvdErrorWideMsg::at(this);
    let set = msg.language().column_set() as usize;
    msg.string(set, column as usize)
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
pub unsafe fn d_dvd_error_wide_msg_is_msg_include_title(_owner: usize, column: u32) -> u32 {
    if column == 0 || column == 2 {
        1
    } else {
        0
    }
}
