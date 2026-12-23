//! `dPyModel_HIO_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8005ddc0ThisArr};
use crate::game::layouts::{DPyModelHIOC};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005DD80 - construct an entry with slot 0
// ---------------------------------------------------------------------------

/// Calls the table constructor `0x8005DDC0` with `(table, 0)` and returns the
/// table pointer.
///
/// # Original
/// - Ghidra: `FUN_8005DD80` at `0x8005DD80` (52 bytes)
/// - Symbol: `dPyModel_HIO_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005dd80_FUN_8005dd80.c`
///
/// # Arguments
/// - `table`: table object passed to the constructor.
///
/// # Returns
/// `table`, unchanged.
///
/// # Side effects
/// One constructor call.
///
/// # Safety
/// `table` must be a valid constructor argument.
///
/// # Confidence
/// high - the two-argument call and the returned pointer are explicit.
pub unsafe fn d_py_model_hio_ctor(table: usize) -> usize {
    let _ = platform::call2(TRACK_CONSTRUCT_8005DDC0, table as u32, 0);
    table
}

// ---------------------------------------------------------------------------
// 0x8005DDC0 - load one of the three constant sub-records
// ---------------------------------------------------------------------------

/// Writes sub-record number `index` into the `0x44`-byte block at `this`: the
/// index word, four words from the `0x10`-stride table, eight words from the
/// `0x20`-stride table, and four more words from the `0x10`-stride tail table.
///
/// # Original
/// - Ghidra: `FUN_8005DDC0` at `0x8005DDC0` (212 bytes)
/// - Symbol: `dPyModel_HIO_c::resetParam(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005ddc0_FUN_8005ddc0.c`
///
/// # Arguments
/// - `this`: `0x44`-byte sub-record.
/// - `index`: `0..=2`, the record selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seventeen word writes (the index plus sixteen table words).
///
/// # Safety
/// `this` must be `0x44` writable bytes and `index < 3`.
///
/// # Confidence
/// medium - the three strides and all sixteen source words are literal; the
/// export's `ldexpf` guards only cover the paired-single load quantisation and
/// do not change the copied words.
pub unsafe fn d_py_model_hio_reset_param(this: usize, index: u32) {
    DPyModelHIOC::at(this).set_unk_0(index);

    let narrow = W98_RECORD_BASE_802EF0B8 + index as usize * 0x10;
    let mut word = 0usize;
    while word < 4 {
        ActUnk8005ddc0ThisArr::at(this).set_arr_4_x4(word, platform::read_u32(narrow + word * 4));
        word += 1;
    }

    let wide = W98_RECORD_WIDE_802EF0E8 + index as usize * 0x20;
    word = 0;
    while word < 8 {
        ActUnk8005ddc0ThisArr::at(this).set_arr_14_x4(word, platform::read_u32(wide + word * 4));
        word += 1;
    }

    let tail = W98_RECORD_TAIL_802EF148 + index as usize * 0x10;
    word = 0;
    while word < 4 {
        ActUnk8005ddc0ThisArr::at(this).set_arr_34_x4(word, platform::read_u32(tail + word * 4));
        word += 1;
    }
}
