//! `dYoshiModel_HIO_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecW91RecordWords8042ba58};
use crate::game::layouts::{DYoshiModelHIOCRecord};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005DEA0 - fill the record and return it
// ---------------------------------------------------------------------------

/// Fills `record` through [`d_yoshi_model_hio_reset_param`] and returns the record address.
///
/// # Original
/// - Ghidra: `FUN_8005DEA0` at `0x8005DEA0` (48 bytes)
/// - Symbol: `dYoshiModel_HIO_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005dea0_FUN_8005dea0.c`
///
/// # Arguments
/// - `record`: record to fill.
///
/// # Returns
/// `record`.
///
/// # Side effects
/// Calls [`d_yoshi_model_hio_reset_param`].
///
/// # Safety
/// `record` must be writable for sixteen bytes.
///
/// # Confidence
/// medium - the call and the pass-through return are literal; Ghidra drops the
/// argument, which is passed as `record` because `r3` still holds it.
pub unsafe fn d_yoshi_model_hio_ctor(record: u32) -> u32 {
    d_yoshi_model_hio_reset_param(record as usize);
    record
}

// ---------------------------------------------------------------------------
// 0x8005DED0 - copy the four shared words into the record
// ---------------------------------------------------------------------------

/// Copies the four words at `0x8042BA58..0x8042BA64` into `record[0..4]`.
///
/// # Original
/// - Ghidra: `FUN_8005DED0` at `0x8005DED0` (36 bytes)
/// - Symbol: `dYoshiModel_HIO_c::resetParam()`
/// - Evidence: `work/ghidra/main-gb/export/8005ded0_FUN_8005ded0.c`
///
/// # Arguments
/// - `record`: writable record of four words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four stores.
///
/// # Safety
/// `record` must be writable.
///
/// # Confidence
/// high - the four source words and the four stores are literal.
pub unsafe fn d_yoshi_model_hio_reset_param(record: usize) {
    DYoshiModelHIOCRecord::at(record).set_unk_0(platform::read_u32(W91_RECORD_WORDS_8042BA58));
    DYoshiModelHIOCRecord::at(record).set_unk_4(RecW91RecordWords8042ba58::at(W91_RECORD_WORDS_8042BA58).unk_4());
    DYoshiModelHIOCRecord::at(record).set_unk_8(RecW91RecordWords8042ba58::at(W91_RECORD_WORDS_8042BA58).unk_8());
    DYoshiModelHIOCRecord::at(record).set_unk_c(RecW91RecordWords8042ba58::at(W91_RECORD_WORDS_8042BA58).unk_c());
}
