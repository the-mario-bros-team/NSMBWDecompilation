//! `dFlagCtrl_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{SFlagDataEntryS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B0FD0
// ---------------------------------------------------------------------------

/// Looks up one 16-byte entry in a 32-entry table.
///
/// Each entry is four `u16` fields `(tag, x, y, value)`; the first entry whose
/// `(tag, x, y)` triple matches returns its `value`. The scan covers eight
/// blocks of four entries; a miss returns `0`.
///
/// # Original
/// - Ghidra: `FUN_800b0fd0` at `0x800B0FD0` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0fd0_FUN_800b0fd0.c`
/// - observed: the three-field compare over `puVar3[0..3]`, `[4..7]`, `[8..11]`
///   and `[0xc..0xf]`, the `puVar3 += 0x10` (32 bytes) step and the
///   `iVar5 = 8` block counter.
///
/// # Arguments
/// - `x`: first coordinate, truncated to 16 bits.
/// - `y`: second coordinate, truncated to 16 bits.
/// - `table`: entry array.
/// - `tag`: entry tag.
///
/// # Returns
/// The matching entry's fourth `u16`, or `0` when no entry matches.
///
/// # Side effects
/// None; the function only reads `table`.
///
/// # Safety
/// `table` must cover 32 entries (1024 bytes).
///
/// # Confidence
/// high - the stride, field order and return index are literal.
pub unsafe fn d_flag_ctrl_get_flag_data(x: f64, y: f64, table: usize, tag: u32) -> u16 {
    let want_x = (x as i32 as u32) & 0xFFFF;
    let want_y = (y as i32 as u32) & 0xFFFF;
    let mut block = 0usize;
    while block < 8 {
        let mut entry = 0usize;
        while entry < 4 {
            let base = table + (block * 4 + entry) * 8;
            if tag == SFlagDataEntryS::at(base).unk_0() as u32
                && want_x == SFlagDataEntryS::at(base as usize).x() as u32
                && want_y == SFlagDataEntryS::at(base as usize).y() as u32
            {
                return read_u16(table + ((block * 4 + entry) * 4 + 3) * 2);
            }
            entry += 1;
        }
        block += 1;
    }
    0
}
