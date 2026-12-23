//! `dPyAnm_HIO_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8005dc80RecordArr};
use crate::game::layouts::{DPyAnmHIOCEntry, DPyAnmHIOCRecord};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005DCA0 - seed one 12-byte entry from a 36-byte record
// ---------------------------------------------------------------------------

/// Stores `index` in the entry's first byte and copies the first two words of
/// record `index` from the `0x802F1364` table into `entry + 4` and `entry + 8`.
///
/// # Original
/// - Ghidra: `FUN_8005DCA0` at `0x8005DCA0` (40 bytes)
/// - Symbol: `dPyAnm_HIO_c::resetParam(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005dca0_FUN_8005dca0.c`
///
/// # Arguments
/// - `entry`: 12-byte table entry to seed.
/// - `index`: record index; its low byte is also the entry tag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte and two words in `entry`.
///
/// # Safety
/// `entry` must be writable for 12 bytes and `index` must name a record in the
/// `0x802F1364` table.
///
/// # Confidence
/// medium - the byte/word stores and table stride are exact; the record fields
/// are copied without an identified role.
pub unsafe fn d_py_anm_hio_reset_param(entry: usize, index: u32) {
    DPyAnmHIOCEntry::at(entry).set_unk_0(index as u8);
    let record = TRACK_RECORD_TABLE_802F1364 + (index as usize) * TRACK_RECORD_STRIDE;
    DPyAnmHIOCEntry::at(entry).set_unk_4(DPyAnmHIOCRecord::at(record as usize).unk_0());
    DPyAnmHIOCEntry::at(entry).set_unk_8(DPyAnmHIOCRecord::at(record as usize).unk_4());
}

// ---------------------------------------------------------------------------
// 0x8005DC80 - seed a small record with one shared word
// ---------------------------------------------------------------------------

/// Writes `0` at `+0` and the word at `0x8042BA54` at `+4` and `+8`.
///
/// # Original
/// - Ghidra: `FUN_8005DC80` at `0x8005DC80` (24 bytes)
/// - Symbol: `dPyAnm_HIO_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005dc80_FUN_8005dc80.c`
///
/// # Arguments
/// - `record`: writable record of at least twelve bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three stores.
///
/// # Safety
/// `record` must be writable.
///
/// # Confidence
/// high - all three stores and the shared source word are literal.
pub unsafe fn d_py_anm_hio_ctor(record: usize) {
    let word = platform::read_u32(W91_PAIR_WORD_8042BA54);
    ActUnk8005dc80RecordArr::at(record).set_unk_0(0);
    DPyAnmHIOCRecord::at(record).set_unk_4(word);
    DPyAnmHIOCRecord::at(record).set_unk_8(word);
}
