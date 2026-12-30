//! `dPointResultMulti_c`: 45 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DPointResultMulti};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{PointResultMultiRecord};
use crate::game::layouts::{PointResultMultiRow};
use crate::game::layouts::{PointResultMultiSource};
use crate::game::layouts::{UirPointResultMultiEntry};
use crate::game::layouts::{UirPointResultMultiPane};
use crate::game::layouts::{UirPointResultMultiTable};
use crate::game::layouts::{UirPointResultMultiTable2};
use crate::game::layouts::{UirPointResultMultiGame};
use crate::game::layouts::{PointResultMultiRow1, PointResultMultiRow4};


/// Constructs a `dPointResultDateFileFree_c` object in place.
///
/// Runs base constructor `0x8006C420`, installs class vtable `0x807E0580` at
/// `+0x60`, initialises the layout at `+0x70`, builds the NW4R interface group
/// and clears the byte at `+0x91C`.
///
/// # Original
/// `FUN_8063b370`, `0x8063B370`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063b370_FUN_8063b370.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Writes `+0x60`, `+0x208..+0x21C`, calls `0x8015FC90` on `+0x220`, clears
/// `+0x91C`, then replaces `+0x208` with the final interface vtable.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dPointResultDateFileFree_c` table and vtable family.
pub unsafe fn point_result_multi_construct(actor: usize) -> usize {
    let point_result_multi = DPointResultMulti::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DPointResultMulti::OFFSET_VPTR, crate::platform::rel(0x807E_0580));
    abi_call1!(0x800C_8950, actor + DPointResultMulti::OFFSET_LAYOUT);
    platform::write_u32(point_result_multi.state_mgr_addr() as usize, crate::platform::rel(0x807E_0600));
    UiStateMgr::at(actor + DPointResultMulti::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DPointResultMulti::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807E_0630));
    UiStateMgr::at(actor + DPointResultMulti::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807E_0648));
    UiStateMgr::at(actor + DPointResultMulti::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DPointResultMulti::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DPointResultMulti::OFFSET_STATE_MGR + 0x18,
        actor + DPointResultMulti::OFFSET_STATE_MGR + 0x4,
        actor + DPointResultMulti::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_6FA0u32)
    );
    point_result_multi.set_unk_91c(0);
    platform::write_u32(point_result_multi.state_mgr_addr() as usize, crate::platform::rel(0x807E_05D0));
    actor
}

// ---------------------------------------------------------------------------
// Wave 81: `dPointResultMulti_c` results-screen bodies, 0x8063B680..0x8063D3F0
// ---------------------------------------------------------------------------

/// Loads `pointResultMulti_18.brlyt` and binds the results-screen panes.
///
/// Runs only while the "layout built" byte at `+0x91C` is still clear. The
/// archive is mounted through `0x800C8CB0`, the layout is installed through the
/// `+0x78` virtual slot `+0x14`, the `pointResultMulti_18_inWindow` animation
/// set and the `A00_window` picture set are started, and the named pane groups
/// are bound: twelve `N_posFile1_00` panes at `+0x250`, one `T_title_00`, two
/// `T_subjectS_00` panes at `+0x280` and one `P_subjectBase_00` pane at
/// `+0x288`. The root pane is published at `+0x24C`.
///
/// # Original
/// - Ghidra: `FUN_8063B680` at `0x8063B680` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063b680_FUN_8063b680.c`
///
/// # Arguments
/// * `screen` - results screen; layout at `+0x70`, layout vtable at `+0x78`,
///   built flag `+0x91C`.
///
/// # Returns
/// `0` when the archive could not be mounted, `1` otherwise (including the
/// already-built case).
///
/// # Side effects
/// Mounts the archive, starts two animation/picture sets, writes the root pane
/// word and five pane-group arrays.
///
/// # Safety
/// `screen` must be a live screen whose `+0x78` word points at a valid layout
/// vtable.
///
/// # Confidence
/// high - every string address, pane count and call argument is literal in the
/// export; the archive name at `0x807E0538` is truncated by Ghidra's symbol
/// printer, not by this translation.
pub unsafe fn load_point_result_multi_layout_8063b680(screen: usize) -> u32 {
    let point_result_multi = DPointResultMulti::at(screen);
    if point_result_multi.unk_91c() != 0 {
        return 1;
    }
    if abi_call3!(0x800C_8CB0, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_0538u32), 0) == 0 {
        return 0;
    }
    let layout_vtable = point_result_multi.layout().sub_vtable() as usize;
    let bind_layout = platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(bind_layout, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_0560u32), 0);
    abi_call3!(0x800C_8FB0, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_0388u32), 8);
    abi_call4!(0x800C_90F0, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_03E0u32), crate::platform::rel(0x807C_7FF0u32), 8);
    let root = abi_call1!(0x8000_7220, screen + DPointResultMulti::OFFSET_LAYOUT);
    point_result_multi.set_unk_24c(root);
    abi_call4!(0x800C_8D60, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_04B8u32), screen + 0x250, 0xC);
    abi_call5!(0x800C_8F20, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_04F4u32), crate::platform::rel(0x807C_8010u32), 0x65, 1);
    abi_call4!(0x800C_8EB0, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_0518u32), screen + 0x280, 2);
    abi_call4!(0x800C_8E40, screen + DPointResultMulti::OFFSET_LAYOUT, crate::platform::rel(0x807E_0534u32), screen + 0x288, 1);
    1
}

/// Reads one pane pointer from the per-result pane table.
///
/// The table at `0x807C8018` holds sixteen (row, column) layouts selected by
/// the current result count at `+0x928`; entry `(count - 1, column)` is
/// returned.
///
/// # Original
/// - Ghidra: `FUN_8063B8D0` at `0x8063B8D0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063b8d0_FUN_8063b8d0.c`
///
/// # Arguments
/// * `screen` - results screen; result count at `+0x928`.
/// * `column` - column index inside the selected row.
///
/// # Returns
/// The table word (a pane pointer, `// inferred:` from the call sites).
///
/// # Side effects
/// None.
///
/// # Safety
/// `column` and the count must address one of the four 0x10-byte rows.
///
/// # Confidence
/// high - the index arithmetic and the table base `0x807C8018` are literal.
pub unsafe fn read_point_result_multi_pane_8063b8d0(screen: usize, column: i32) -> u32 {
    let point_result_multi = DPointResultMulti::at(screen);
    let offset = column * 4 + ((point_result_multi.unk_928() as i32) - 1) * 0x10;
    platform::read_u32(crate::platform::rel(0x807C_8018u32).wrapping_add(offset as u32) as usize)
}

/// Advances the results-screen frame counter.
///
/// # Original
/// - Ghidra: `FUN_8063BBA0` at `0x8063BBA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063bba0_FUN_8063bba0.c`
///
/// # Arguments
/// * `screen` - results screen; counter `+0x920`, limit `+0x924`.
///
/// # Returns
/// `0` while the counter is below the limit, `1` when it wrapped.
///
/// # Side effects
/// Increments `+0x920` and clears it on wrap.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the increment, compare and reset are literal.
pub unsafe fn advance_point_result_frame_counter_8063bba0(screen: usize) -> u32 {
    let point_result_multi = DPointResultMulti::at(screen);
    let next = point_result_multi.unk_920() + 1;
    point_result_multi.set_unk_920(next);
    if (next as i32) < (point_result_multi.unk_924() as i32) {
        return 0;
    }
    point_result_multi.set_unk_920(0);
    1
}

/// Writes the result label style into the two text panes.
///
/// The style id at `+0x93C` selects one of two 4-word tables (`0x807C8060` for
/// the split-screen layout, `0x807C8068` otherwise); the selected word is used
/// as the variant argument of `0x800C9A60` for the `+0x280` and `+0x284` panes.
///
/// # Original
/// - Ghidra: `FUN_8063BBD0` at `0x8063BBD0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063bbd0_FUN_8063bbd0.c`
///
/// # Arguments
/// * `screen` - results screen; style id `+0x93C`, panes `+0x280`/`+0x284`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites both panes through `0x800C9A60`.
///
/// # Safety
/// Both pane words must point at live text objects.
///
/// # Confidence
/// high - the two tables, the mask and both calls are literal; only the pane
/// roles are `// inferred:` from the loader [`load_point_result_multi_layout_8063b680`].
pub unsafe fn write_point_result_label_style_8063bbd0(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    let style = call0_ret(0x800C_DC60);
    let index = point_result_multi.unk_93c() as i32;
    let variant = if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
        platform::read_u32(crate::platform::rel(0x807C_8068u32).wrapping_add(index as u32 * 4) as usize)
    } else {
        platform::read_u32(crate::platform::rel(0x807C_8060u32).wrapping_add(index as u32 * 4) as usize)
    };
    abi_call5!(
        0x800C_9A60,
        point_result_multi.unk_280(),
        style,
        0x65,
        variant,
        0
    );
    abi_call5!(
        0x800C_9A60,
        point_result_multi.unk_284(),
        style,
        0x65,
        variant,
        0
    );
}

/// Looks up the ranking bucket of one (character, variant) profile pair.
///
/// The pair is searched in the two profile tables reachable from
/// `0x80429F7C`: entries `0..4` are read from `+0x400`/`+0x408` (normal) or
/// `+0x770`/`+0x778` (split-screen) at a 0x10-byte stride. A match returns
/// `10 - index`; the current profile at `0x80315B9C`/`0x80315B9D` always
/// returns `10000`.
///
/// # Original
/// - Ghidra: `FUN_8063BC90` at `0x8063BC90` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063bc90_FUN_8063bc90.c`
///
/// # Arguments
/// * `_screen` - owner; unused by the export.
/// * `character` - character id byte to find.
/// * `variant` - variant id byte to find.
///
/// # Returns
/// `10000` for the active profile, otherwise `10 - index`; when no entry
/// matches the loop leaves the index at 10 and the result is `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The main.dol profile tables behind `0x80429F7C` must be initialised.
///
/// # Confidence
/// medium - the loop and offsets are literal, but the meaning of the profile
/// pair and the `10 - index` weight are `// inferred:` from [`import_point_result_score_table_8063c160`].
pub unsafe fn lookup_point_result_rank_bucket_8063bc90(_screen: usize, character: u32, variant: u32) -> i32 {
    let active_character = platform::read_u8(0x8031_5B9C) as u32;
    let active_variant = platform::read_u8(0x8031_5B9D) as u32;
    if character == active_character && variant == active_variant {
        return 10000;
    }
    let base = platform::read_u32(0x8042_9F7C) as usize;
    let split = platform::read_u32(0x8042_9F80) & 0x20 != 0;
    // observed: first/second byte of each 8-byte entry, at +0x400 (paired view)
    // or +0x770 (split view).
    let pair_offset = if split { 0x770 } else { 0x400 };
    let mut index = 0i32;
    let mut remaining = 5;
    let mut found: Option<i32> = None;
    loop {
        let entry = base + (index as usize + 100) * 8;
        if character == platform::read_u8(entry + pair_offset) as u32
            && variant == platform::read_u8(entry + pair_offset + 1) as u32
        {
            found = Some(index);
            break;
        }
        let entry = base + (index as usize + 0x65) * 8;
        if character == platform::read_u8(entry + pair_offset) as u32
            && variant == platform::read_u8(entry + pair_offset + 1) as u32
        {
            found = Some(index + 1);
            break;
        }
        index += 2;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    10 - found.unwrap_or(index)
}

/// Raises the best score stored in the table to the highest matching entry.
///
/// All 10 rows x 42 columns of the score table (`+0x28C`, row stride `0xA8`)
/// are scanned. An entry replaces `*best` when it belongs to the same
/// hundred-point bucket, is not the (row, column) pair being edited, and is at
/// least the current value. With no replacement, `*best` is cleared.
///
/// # Original
/// - Ghidra: `FUN_8063BD90` at `0x8063BD90` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063bd90_FUN_8063bd90.c`
///
/// # Arguments
/// * `table` - first row of the 10 x 0xA8 score table.
/// * `best` - score word to raise (and to clear when nothing matched).
/// * `row` - row of the entry being edited (-1 for none).
/// * `column` - column of the entry being edited (-1 for none).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `*best`.
///
/// # Safety
/// `best` must be a writable word and `table` must cover 10 rows of 0xA8
/// bytes.
///
/// # Confidence
/// high - every bound, stride and the three-column step are literal.
pub unsafe fn raise_point_result_best_score_8063bd90(table: usize, best: usize, row: i32, column: i32) {
    let bucket = platform::read_u32(best) / 100;
    let mut replaced = false;
    let mut row_index = 0i32;
    while row_index < 10 {
        let mut entry = table + row_index as usize * 0xA8;
        let mut column_index = 0i32;
        let mut groups = 14;
        while groups != 0 {
            for (offset, slot) in [(0x28Cusize, 0i32), (0x290, 1), (0x294, 2)] {
                if row_index != row || column_index + slot != column {
                    let value = platform::read_u32(entry + offset);
                    if value / 100 == bucket && platform::read_u32(best) <= value {
                        platform::write_u32(best, value);
                        replaced = true;
                    }
                }
            }
            entry += 0xC;
            column_index += 3;
            groups -= 1;
        }
        row_index += 1;
    }
    if !replaced {
        platform::write_u32(best, 0);
    }
}

/// Finds the first score-table entry that is not greater than a threshold.
///
/// Walks rows from `*row` and columns from `*col`: the first entry whose value
/// is `<= score` stops the walk with both indices pointing at it. When a whole
/// row is greater than `score`, the row index advances and the column resets.
///
/// # Original
/// - Ghidra: `FUN_8063BEC0` at `0x8063BEC0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063bec0_FUN_8063bec0.c`
///
/// # Arguments
/// * `table` - first row of the 10 x 0xA8 score table.
/// * `score` - threshold value.
/// * `row_out` - in/out row index.
/// * `col_out` - out column index.
///
/// # Returns
/// Nothing; the search result is left in `row_out`/`col_out`.
///
/// # Side effects
/// Writes both index words.
///
/// # Safety
/// `row_out`/`col_out` must be writable and `table` must cover 10 rows.
///
/// # Confidence
/// high - the two limits (10 rows, 0x2A columns) and the compare are literal.
pub unsafe fn find_point_result_score_entry_8063bec0(table: usize, score: u32, row_out: usize, col_out: usize) {
    loop {
        if platform::read_i32(row_out) > 9 {
            return;
        }
        platform::write_u32(col_out, 0);
        loop {
            let column = platform::read_u32(col_out) as usize;
            if column >= 0x2A {
                break;
            }
            let entry = table + platform::read_i32(row_out) as usize * 0xA8 + column * 4 + 0x28C;
            if platform::read_u32(entry) <= score {
                return;
            }
            platform::write_u32(col_out, column as u32 + 1);
        }
        platform::write_u32(row_out, platform::read_i32(row_out) as u32 + 1);
    }
}

/// Discounts every score-table entry at or below a threshold.
///
/// The entry found by [`find_point_result_score_entry_8063bec0`] is preserved; each other entry whose
/// value is non-zero and `<= score` is scaled by `0x5F / 100`.
///
/// # Original
/// - Ghidra: `FUN_8063BF30` at `0x8063BF30` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063bf30_FUN_8063bf30.c`
///
/// # Arguments
/// * `table` - first row of the 10 x 0xA8 score table.
/// * `score` - threshold value (the export's second parameter).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites score words in place.
///
/// # Safety
/// `table` must cover 10 rows of 0xA8 bytes.
///
/// # Confidence
/// high - the probe call, the 0x5F/100 scale and the 10 x 14 x 3 walk are
/// literal.
pub unsafe fn discount_point_result_scores_8063bf30(table: usize, score: u32) {
    let mut row = crate::platform::GuestLocal::<i32>::new( 0i32);
    let mut column = crate::platform::GuestLocal::<i32>::new( 0i32);
    find_point_result_score_entry_8063bec0(
        table,
        score,
        (row.as_mut_ptr() as *mut i32) as usize,
        (column.as_mut_ptr() as *mut i32) as usize,
    );
    let mut row_index = 0i32;
    while row_index < 10 {
        let mut entry = table + row_index as usize * 0xA8;
        let mut column_index = 0i32;
        let mut groups = 14;
        while groups != 0 {
            for (offset, slot) in [(0x28Cusize, 0i32), (0x290, 1), (0x294, 2)] {
                let value = platform::read_u32(entry + offset);
                if value <= score && value != 0 && (row_index != *row || column_index + slot != *column)
                {
                    platform::write_u32(entry + offset, value * 0x5F / 100);
                }
            }
            entry += 0xC;
            column_index += 3;
            groups -= 1;
        }
        row_index += 1;
    }
}

/// Imports the score table from the save-data result board.
///
/// The result board at `0x8042A040 + 0x20` supplies the raw halfword scores;
/// the current profile's own entry is advanced by 100 (clamped to 10000)
/// first. Each imported value is multiplied by 100, or by `0x5F` when
/// [`lookup_point_result_rank_bucket_8063bc90`] reports a better rank than the stored one.
///
/// # Original
/// - Ghidra: `FUN_8063C160` at `0x8063C160` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c160_FUN_8063c160.c`
///
/// # Arguments
/// * `screen` - results screen; score table at `+0x28C`, row stride `0xA8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 420 score words and one save-data cell.
///
/// # Safety
/// The save board must be initialised and `screen` must hold the full table.
///
/// # Confidence
/// medium - the loops and constants are literal; the save-data accessor roles
/// (`0x800CE600` read, `0x800CE620` write) are `// inferred:` from the call
/// order and argument shapes.
pub unsafe fn import_point_result_score_table_8063c160(screen: usize) {
    let board = platform::read_u32(0x8042_A040) as usize + 0x20;
    let profile = platform::read_u8(0x8031_5B9C) as u32;
    let variant = platform::read_u8(0x8031_5B9D) as u32;
    let stored = abi_call3!(0x800C_E600, board, profile, variant) as i16;
    let mut raised = stored.wrapping_add(100) as u16;
    if raised > 9999 {
        raised = 10000;
    }
    abi_call4!(0x800C_E620, board, profile, variant, raised as u32);
    let mut row = 0usize;
    while row < 10 {
        let mut entry = screen + row * 0xA8;
        let mut column = 0usize;
        while column < 0x2A {
            let value = abi_call3!(0x800C_E600, board, row as u32, column as u32) & 0xFFFF;
            PointResultMultiRow::at(entry).set_unk_28c(value);
            let rank = lookup_point_result_rank_bucket_8063bc90(screen, row as u32, column as u32);
            let current = PointResultMultiRow::at(entry).unk_28c();
            if (rank as u32) < current {
                PointResultMultiRow::at(entry).set_unk_28c(current * 0x5F);
            } else {
                PointResultMultiRow::at(entry).set_unk_28c(current * 100);
            }
            entry += 4;
            column += 1;
        }
        row += 1;
    }
}

/// Tests whether the active profile pair is present in the result tables.
///
/// # Original
/// - Ghidra: `FUN_8063C360` at `0x8063C360` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c360_FUN_8063c360.c`
///
/// # Arguments
/// * `_screen` - owner; unused by the export.
///
/// # Returns
/// `1` when a match is found, `0` after five entries (ten pairs) were checked.
///
/// # Side effects
/// None.
///
/// # Safety
/// The main.dol profile tables behind `0x80429F7C` must be initialised.
///
/// # Confidence
/// high - the five-entry walk, the two byte offsets per view and the early
/// returns are literal.
pub unsafe fn check_point_result_profile_present_8063c360(_screen: usize) -> u32 {
    let base = platform::read_u32(0x8042_9F7C) as usize;
    let pair_offset = if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
        0x400usize
    } else {
        0x770usize
    };
    let character = platform::read_u8(0x8031_5B9C);
    let variant = platform::read_u8(0x8031_5B9D);
    let mut entry = base;
    let mut remaining = 5;
    loop {
        if character == platform::read_u8(entry + pair_offset)
            && variant == platform::read_u8(entry + pair_offset + 1)
        {
            return 1;
        }
        if character == platform::read_u8(entry + pair_offset + 8)
            && variant == platform::read_u8(entry + pair_offset + 9)
        {
            return 1;
        }
        entry += 0x10;
        remaining -= 1;
        if remaining == 0 {
            return 0;
        }
    }
}

/// Selects the pane and animation set of the result card.
///
/// # Original
/// - Ghidra: `FUN_8063C440` at `0x8063C440` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c440_FUN_8063c440.c`
///
/// # Arguments
/// * `screen` - results screen; root pane `+0x24C`, view panes
///   `+0x278`/`+0x27C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shows the root pane, stops animations 4, 5 and 1, starts animation 7, and
/// swaps which of the two view panes is visible depending on the 0x20 global
/// flag.
///
/// # Safety
/// All four pane words must point at live panes.
///
/// # Confidence
/// high - the animation indices and both visibility writes are literal.
pub unsafe fn point_result_multi_initialize_state_on_satge_setup(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    let root = point_result_multi.unk_24c() as usize;
    LytPane::at(root as usize).set_flags_bb(LytPane::at(root as usize).flags_bb() & 0xFE | 1);
    abi_call3!(0x800C_93D0, screen + DPointResultMulti::OFFSET_LAYOUT, 4, 0);
    abi_call3!(0x800C_93D0, screen + DPointResultMulti::OFFSET_LAYOUT, 5, 0);
    abi_call3!(0x800C_93D0, screen + DPointResultMulti::OFFSET_LAYOUT, 1, 0);
    abi_call2!(0x800C_9380, screen + DPointResultMulti::OFFSET_LAYOUT, 7);
    let first = point_result_multi.unk_278() as usize;
    let second = point_result_multi.unk_27c() as usize;
    if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
        LytPane::at(first as usize).set_flags_bb(LytPane::at(first as usize).flags_bb() & 0xFE);
        LytPane::at(second as usize).set_flags_bb(LytPane::at(second as usize).flags_bb() & 0xFE | 1);
    } else {
        LytPane::at(first as usize).set_flags_bb(LytPane::at(first as usize).flags_bb() & 0xFE | 1);
        LytPane::at(second as usize).set_flags_bb(LytPane::at(second as usize).flags_bb() & 0xFE);
    }
}

/// Chooses between the special-mode exit and the normal result entry.
///
/// # Original
/// - Ghidra: `FUN_8063C520` at `0x8063C520` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c520_FUN_8063c520.c`
///
/// # Arguments
/// * `screen` - results screen; interface object at `+0x208`, counter
///   `+0x920`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x80826FE0` in world 9 with the 0x10 flag, or `0x80827020` when the
/// active player count is exactly one.
///
/// # Safety
/// `screen` must be live and `0x8042A440` a valid manager object.
///
/// # Confidence
/// medium - both event pointers are literal; the `countLeadingZeros` idiom is
/// written as `value == 1` and the manager slot is `// inferred:`.
pub unsafe fn point_result_multi_execute_state_on_satge_setup(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    if platform::read_u16(0x8042_8732) as u32 == 9 && platform::read_u32(0x8042_9F80) & 0x10 != 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6FE0));
        return;
    }
    let manager = platform::read_u32(0x8042_A440) as usize;
    // observed: `countLeadingZeros(count - 1) >> 5 != 0` is true only at 1.
    if vmethod0(manager, 0x10) == 1 {
        point_result_multi.set_unk_920(0);
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7020));
    }
}

/// Advances to the next state once the layout animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8063C620` at `0x8063C620` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c620_FUN_8063c620.c`
///
/// # Arguments
/// * `screen` - results screen; layout at `+0x70`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x80827460` when animation 0 is idle.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the idle test and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_back_ground_disp(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DPointResultMulti::OFFSET_LAYOUT, 0) == 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7460));
    }
}

/// Splits the result entry between the paired and the split-screen layout.
///
/// # Original
/// - Ghidra: `FUN_8063C6C0` at `0x8063C6C0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c6c0_FUN_8063c6c0.c`
///
/// # Arguments
/// * `screen` - results screen; style id `+0x93C`, pane `+0x288`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x80827060` in the paired layout, or clears the `+0x288` pane and
/// raises `0x808271A0` in the split-screen layout.
///
/// # Safety
/// `screen` must be live and its interface valid.
///
/// # Confidence
/// high - both branches and the pane write are literal.
pub unsafe fn point_result_multi_execute_state_on_satge_anime_end_check(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    if abi_call2!(0x800C_9610, screen + DPointResultMulti::OFFSET_LAYOUT, 0) != 0 {
        return;
    }
    if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7060));
        return;
    }
    point_result_multi.set_unk_93c(0);
    let pane = point_result_multi.unk_288() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_71A0));
}

/// Advances when animation 1 has finished.
///
/// # Original
/// - Ghidra: `FUN_8063C780` at `0x8063C780` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c780_FUN_8063c780.c`
///
/// # Arguments
/// * `screen` - results screen; layout at `+0x70`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x808270A0` when animation 1 is idle.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the idle test and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_title_on_stage(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DPointResultMulti::OFFSET_LAYOUT, 1) == 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_70A0));
    }
}

/// Starts animation 2 and arms the three-second hold.
///
/// # Original
/// - Ghidra: `FUN_8063C7F0` at `0x8063C7F0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c7f0_FUN_8063c7f0.c`
///
/// # Arguments
/// * `screen` - results screen; layout at `+0x70`, latch `+0x91E`, counter
///   limit `+0x924`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animation 2, clears `+0x91E` and sets the counter limit to `0x3C`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the animation index, latch and constant are literal.
pub unsafe fn point_result_multi_initialize_state_title_disp(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    abi_call3!(0x800C_92F0, screen + DPointResultMulti::OFFSET_LAYOUT, 2, 0);
    point_result_multi.set_unk_91e(0);
    point_result_multi.set_unk_924(0x3C);
}

/// Waits out the counter and raises the result-reveal event.
///
/// # Original
/// - Ghidra: `FUN_8063C840` at `0x8063C840` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c840_FUN_8063c840.c`
///
/// # Arguments
/// * `screen` - results screen; counter `+0x920`, limit `+0x924`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x808270E0` once [`advance_point_result_frame_counter_8063bba0`] reports a wrap.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the counter call and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_title_disp(screen: usize) {
    if advance_point_result_frame_counter_8063bba0(screen) != 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_70E0));
    }
}

/// Stops animations 2 and 3 and disables the hold.
///
/// # Original
/// - Ghidra: `FUN_8063C8A0` at `0x8063C8A0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c8a0_FUN_8063c8a0.c`
///
/// # Arguments
/// * `screen` - results screen; layout at `+0x70`, limit `+0x924`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Finishes animation 2, stops animation 3 and zeroes `+0x924`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the animation indices and the store are literal.
pub unsafe fn point_result_multi_initialize_state_title_exit_anime_end_check(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    abi_call2!(0x800C_9490, screen + DPointResultMulti::OFFSET_LAYOUT, 2);
    abi_call3!(0x800C_92F0, screen + DPointResultMulti::OFFSET_LAYOUT, 3, 0);
    point_result_multi.set_unk_924(0);
}

/// Switches the split-screen layout to the paired result entry.
///
/// # Original
/// - Ghidra: `FUN_8063C8F0` at `0x8063C8F0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c8f0_FUN_8063c8f0.c`
///
/// # Arguments
/// * `screen` - results screen; layout at `+0x70`, style id `+0x93C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the style id and raises `0x808271A0` once animation 3 is idle and
/// the counter wrapped.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - both tests, the store and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_title_exit_anime_end_check(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    if abi_call2!(0x800C_9610, screen + DPointResultMulti::OFFSET_LAYOUT, 3) != 0 {
        return;
    }
    if advance_point_result_frame_counter_8063bba0(screen) == 0 {
        return;
    }
    point_result_multi.set_unk_93c(0);
    vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_71A0));
}

/// Holds the result card until the counter wraps.
///
/// # Original
/// - Ghidra: `FUN_8063C990` at `0x8063C990` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063c990_FUN_8063c990.c`
///
/// # Arguments
/// * `screen` - results screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x80827160` on wrap.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the counter call and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_sub_title_exit_wait(screen: usize) {
    if advance_point_result_frame_counter_8063bba0(screen) != 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7160));
    }
}

/// Advances when animation 6 has finished.
///
/// # Original
/// - Ghidra: `FUN_8063CA00` at `0x8063CA00` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ca00_FUN_8063ca00.c`
///
/// # Arguments
/// * `screen` - results screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x808271A0` when animation 6 is idle.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the idle test and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_sub_title_exit_anime_end_check(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DPointResultMulti::OFFSET_LAYOUT, 6) == 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_71A0));
    }
}

/// Reveals the four player results of the chosen layout.
///
/// Both the paired and the split-screen layouts are prepared: animations 5 and
/// 4 are started, the four per-player panes are shown or hidden from
/// `0x800B4710(slot)`, the result count at `+0x928` is rebuilt, the hold at
/// `+0x924` is armed and the placement writer for the active layout is run
/// (the untranslated `0x8063BA50` / `0x8063B900`). Result sound `0x93` plays in
/// both layouts.
///
/// # Original
/// - Ghidra: `FUN_8063CA70` at `0x8063CA70` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ca70_FUN_8063ca70.c`
///
/// # Arguments
/// * `screen` - results screen; layout at `+0x70`, style id `+0x93C`, pane
///   roots `+0x244`/`+0x248`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts two animations, rewrites eight pane flags, sets the counters and
/// plays sound `0x93`.
///
/// # Safety
/// `screen` must be live and both pane-root words valid.
///
/// # Confidence
/// medium - the branches, slot table `0x80354E6C`, sound cue and store are
/// literal; the two placement writers stay address-only calls because their
/// paired-single bodies are not reconstructable.
pub unsafe fn point_result_multi_initialize_state_sub_title_on_stage_anime_end_check(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    crate::platform::in_frame(crate::platform::rel(0x8063_BBD0u32), || write_point_result_label_style_8063bbd0(screen));
    abi_call3!(0x800C_92F0, screen + DPointResultMulti::OFFSET_LAYOUT, 5, 0);
    if (point_result_multi.unk_93c() as i32) == 0 {
        abi_call3!(0x800C_92F0, screen + DPointResultMulti::OFFSET_LAYOUT, 4, 0);
        point_result_multi.set_unk_924(0);
        point_result_multi.set_unk_928(0);
        // observed: the four player slots live at 0x80354E60..0x80354E6C and
        // are walked downwards by the C, matching slots 3..0.
        let mut entry = 0x8035_4E6Cusize;
        let mut slot = 3i32;
        loop {
            let index = platform::read_i32(entry) as usize * 4;
            let active = abi_call1!(0x800B_4710, slot as u32);
            // observed: the pane pointer is loaded from the layout's table
            // after the call (0x8063CB10, 0x8063CB34, 0x8063CB70, 0x8063CB90).
            let pane = if platform::read_u32(0x8042_9F80) & 0x40 == 0 {
                platform::read_u32(point_result_multi.unk_248() as usize + index + 0x24C)
            } else {
                platform::read_u32(point_result_multi.unk_244() as usize + index + 0x6EC)
            };
            if active == 0 {
                LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
            } else {
                LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
                point_result_multi.set_unk_928(point_result_multi.unk_928() + 1);
            }
            slot -= 1;
            entry -= 4;
            if slot < 0 {
                break;
            }
        }
        if platform::read_u32(0x8042_9F80) & 0x40 == 0 {
            point_result_multi.set_unk_924(0x1E);
            platform::write_u8(point_result_multi.unk_248() as usize + 0x340, 1);
            abi_call1!(crate::platform::rel(0x8063_BA50), screen);
        } else {
            platform::write_u8(point_result_multi.unk_244() as usize + 0x8B0, 1);
            abi_call1!(crate::platform::rel(0x8063_B900), screen);
        }
    } else if (point_result_multi.unk_93c() as i32) == 1 {
        let pane = point_result_multi.unk_288() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
        point_result_multi.set_unk_924(0x28);
    }
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x93, 1);
}

/// Finishes the reveal and picks the follow-up state.
///
/// # Original
/// - Ghidra: `FUN_8063CC40` at `0x8063CC40` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063cc40_FUN_8063cc40.c`
///
/// # Arguments
/// * `screen` - results screen; style id `+0x93C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-runs the placement writer while style `0` is active, then raises
/// `0x80827220`, `0x80827320` or `0x80827360` depending on style and the 0x20
/// flag.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - all three event pointers and both gates are literal.
pub unsafe fn point_result_multi_execute_state_sub_title_on_stage_anime_end_check(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    if (point_result_multi.unk_93c() as i32) == 0 {
        if platform::read_u32(0x8042_9F80) & 0x40 == 0 {
            abi_call1!(crate::platform::rel(0x8063_BA50), screen);
        } else {
            abi_call1!(crate::platform::rel(0x8063_B900), screen);
        }
    }
    if abi_call2!(0x800C_9610, screen + DPointResultMulti::OFFSET_LAYOUT, 5) != 0 {
        return;
    }
    if advance_point_result_frame_counter_8063bba0(screen) == 0 {
        return;
    }
    if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
        if (point_result_multi.unk_93c() as i32) == 0 {
            vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7220));
        } else if (point_result_multi.unk_93c() as i32) == 1 {
            vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7320));
        }
    } else {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7360));
    }
}

/// Resets the four rider placement records to their rise start.
///
/// # Original
/// - Ghidra: `FUN_8063CD50` at `0x8063CD50` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063cd50_FUN_8063cd50.c`
///
/// # Arguments
/// * `screen` - results screen; rise records at `+0x92C`/`+0x940`, pane root
///   `+0x244`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes four rise timers, sets four rise heights from the `+0x950` pair,
/// shows the four panes that have a player and re-runs `0x8063B900`.
///
/// # Safety
/// `screen` must be live and the `0x80354E6C` slot table initialised.
///
/// # Confidence
/// medium - the loop, constants and pane writes are literal; the `+0x950`
/// float pair's role is `// inferred:` from [`point_result_multi_execute_state_ranking_window_on_stage_end_wait`].
pub unsafe fn point_result_multi_initialize_state_ranking_window_on_stage_end_wait(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    point_result_multi.set_unk_950(platform::read_u32(crate::platform::rel(0x807C_8070)));
    point_result_multi.set_unk_954(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8074))));
    point_result_multi.set_unk_928(0);
    let mut entry = 0x8035_4E6Cusize;
    let mut slot = 3i32;
    loop {
        let index = platform::read_i32(entry) as usize * 4;
        PointResultMultiRow1::at(screen + index).set_unk_92c(0);
        let pane = platform::read_u32(
            point_result_multi.unk_244() as usize + index + 0x6EC,
        ) as usize;
        if abi_call1!(0x800B_4710, slot as u32) == 0 {
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        } else {
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
            point_result_multi.set_unk_928(point_result_multi.unk_928() + 1);
        }
        slot -= 1;
        PointResultMultiRow1::at(screen + index).set_unk_940(point_result_multi.unk_950());
        entry -= 4;
        if slot < 0 {
            break;
        }
    }
    platform::write_u8(point_result_multi.unk_244() as usize + 0x8B0, 1);
    abi_call1!(crate::platform::rel(0x8063_B900), screen);
}

/// Steps the eight rise heights of the result panes.
///
/// Each of the three 0x78-byte record groups advances two panes (`+0x7E0` and
/// `+0x81C` slot indices). A record whose countdown at `+0x92C` is zero drops
/// its height at `+0x940` by the step at `+0x954`, clamped to the floor at
/// `0x807C8058`; otherwise the countdown decrements. Four or more panes landing
/// this frame raise `0x80827220`.
///
/// # Original
/// - Ghidra: `FUN_8063CE40` at `0x8063CE40` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ce40_FUN_8063ce40.c`
///
/// # Arguments
/// * `screen` - results screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six to eight height words, decrements countdowns and may raise
/// `0x80827220`.
///
/// # Safety
/// `screen` and its `+0x244` pane table must be live.
///
/// # Confidence
/// medium - the clamp, decrements and the four-landing gate are literal; the
/// `+0x7E0`/`+0x81C` slot indices are `// inferred:` from [`point_result_multi_initialize_state_sub_title_on_stage_anime_end_check`].
pub unsafe fn point_result_multi_execute_state_ranking_window_on_stage_end_wait(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    let floor = platform::read_f32(crate::platform::rel(0x807C_8058));
    let mut landed = 0i32;
    let mut offset = 0usize;
    let mut groups = 2;
    loop {
        for slot_offset in [0x7E0usize, 0x81C] {
            // observed: +0x244 (0x8063CE74, 0x8063CEC0) and +0x954 (0x8063CEA4,
            // 0x8063CEF4) are loaded again for each record.
            let table = point_result_multi.unk_244() as usize;
            let record =
                screen + platform::read_i32(table + offset + slot_offset) as usize * 4;
                let record_view = PointResultMultiRecord::at(record);
            if record_view.unk_92c() == 0 {
                let step = point_result_multi.unk_954();
                let next = record_view.unk_940() - step;
                record_view.set_unk_940(next);
                if next < floor {
                    record_view.set_unk_940(floor);
                    landed += 1;
                }
            } else {
                record_view.set_unk_92c(record_view.unk_92c() - 1);
            }
        }
        offset += 0x78;
        groups -= 1;
        if groups == 0 {
            break;
        }
    }
    abi_call1!(crate::platform::rel(0x8063_B900), screen);
    if landed > 3 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7220));
    }
}

/// Advances when the counter wraps.
///
/// # Original
/// - Ghidra: `FUN_8063CF80` at `0x8063CF80` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063cf80_FUN_8063cf80.c`
///
/// # Arguments
/// * `screen` - results screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x80827260` on wrap.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the counter call and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_coin_add_start_wait(screen: usize) {
    if advance_point_result_frame_counter_8063bba0(screen) != 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7260));
    }
}

/// Advances when the counter wraps (second wait).
///
/// # Original
/// - Ghidra: `FUN_8063D040` at `0x8063D040` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d040_FUN_8063d040.c`
///
/// # Arguments
/// * `screen` - results screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `0x808272E0` on wrap.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the counter call and the event pointer are literal.
pub unsafe fn point_result_multi_execute_state_star_coin_add_start_wait(screen: usize) {
    if advance_point_result_frame_counter_8063bba0(screen) != 0 {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_72E0));
    }
}

/// Commits or discards the result when the confirm button is pressed.
///
/// # Original
/// - Ghidra: `FUN_8063D160` at `0x8063D160` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d160_FUN_8063d160.c`
///
/// # Arguments
/// * `screen` - results screen; pane root `+0x244`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On input `0x900` it clears the `+0x8B1` flag (split layout), and either
/// enables system input and raises `0x808273A0` or plays cue `0xB` and raises
/// `0x80827460`, depending on [`check_point_result_profile_present_8063c360`].
///
/// # Safety
/// `screen` must be live and `0x8042A468` a valid view object.
///
/// # Confidence
/// high - the input mask, both branches and all four calls are literal.
pub unsafe fn point_result_multi_execute_state_goal_de_mo_end_wait(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    let view = platform::read_u32(0x8042_A468) as usize;
    if vmethod1(view, 0x20, 0x900) == 0 {
        return;
    }
    if platform::read_u32(0x8042_9F80) & 0x40 != 0 {
        platform::write_u8(point_result_multi.unk_244() as usize + 0x8B1, 0);
    }
    if check_point_result_profile_present_8063c360(screen) == 0 {
        let system = abi_call1!(0x8010_7F10, 0);
        abi_call2!(0x8010_8160, system, 1);
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_73A0));
    } else {
        abi_call3!(0x800E_1E60, 0xB, 0, 0);
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7460));
    }
}

/// Writes the score table back into the save-data result board.
///
/// # Original
/// - Ghidra: `FUN_8063D2B0` at `0x8063D2B0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d2b0_FUN_8063d2b0.c`
///
/// # Arguments
/// * `screen` - results screen; score table at `+0x28C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores 420 words, divided by 100, through `0x800CE660` (paired view) or
/// `0x800CE620` (split view).
///
/// # Safety
/// The save board at `0x8042A040 + 0x20` must be writable.
///
/// # Confidence
/// medium - the loops and both accessors are literal; which accessor means
/// "write" is `// inferred:` from the read/write split in [`import_point_result_score_table_8063c160`].
pub unsafe fn point_result_multi_finalize_state_play_point_calc(screen: usize) {
    let board = platform::read_u32(0x8042_A040) as usize + 0x20;
    let split = platform::read_u32(0x8042_9F80) & 0x20 != 0;
    let mut row_base = screen;
    let mut row = 0usize;
    while row < 10 {
        let mut entry = row_base;
        let mut column = 0usize;
        while column < 0x2A {
            let value = UirPointResultMultiEntry::at(entry).unk_28c() / 100;
            if split {
                abi_call4!(0x800C_E620, board, row as u32, column as u32, value);
            } else {
                abi_call4!(0x800C_E660, board, row as u32, column as u32, value);
            }
            entry += 4;
            column += 1;
        }
        row_base += 0xA8;
        row += 1;
    }
}

/// Waits for the save-data flush and returns to the results list.
///
/// # Original
/// - Ghidra: `FUN_8063D3F0` at `0x8063D3F0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d3f0_FUN_8063d3f0.c`
///
/// # Arguments
/// * `screen` - results screen; interface at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800E0430` reports the board idle it disables system input, plays cue
/// `0xB` and raises `0x80827460`, or raises `0x80827420` when the `+0x78` word
/// of `0x80429FB8` is non-zero.
///
/// # Safety
/// `screen` must be live and `0x80429FB8` a valid object.
///
/// # Confidence
/// medium - every call and constant is literal; the gate object's `+0x78`
/// word is `// unknown:`.
pub unsafe fn point_result_multi_execute_state_play_count_save(screen: usize) {
    if abi_call1!(0x800E_0430, platform::read_u32(0x8042_A040)) != 0 {
        return;
    }
    if platform::read_i32(platform::read_u32(0x8042_9FB8) as usize + 0x78) == 0 {
        let system = abi_call1!(0x8010_7F10, 0);
        abi_call2!(0x8010_8160, system, 0);
        abi_call3!(0x800E_1E60, 0xB, 0, 0);
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7460));
    } else {
        vmethod1(screen + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7420));
    }
}

/// Releases `this` through `0x802B9280` at a fifth registration site.
///
/// # Original
/// - Ghidra: `FUN_8063b420` at `0x8063B420` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063b420_FUN_8063b420.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - identical shape to [`free_object_when_flagged_806369d0`]; only the `bl` word differs.
pub unsafe fn free_object_when_flagged_8063b420(this: usize, free: i32) -> usize {
    // observed: 0x807E0650 holds this address.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Releases `this` through `0x802B9280` at a sixth registration site.
///
/// # Original
/// - Ghidra: `FUN_8063b460` at `0x8063B460` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063b460_FUN_8063b460.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - identical shape to [`free_object_when_flagged_806369d0`]; only the `bl` word differs.
pub unsafe fn free_object_when_flagged_8063b460(this: usize, free: i32) -> usize {
    // observed: 0x807E0638 holds this address, one slot above free_object_when_flagged_8063b420.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Clears the `+0x18` sub-object, then releases `this`.
///
/// # Original
/// - Ghidra: `FUN_8063b4a0` at `0x8063B4A0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063b4a0_FUN_8063b4a0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object of at least `0x1C` bytes.
///
/// # Confidence
/// high - identical shape to [`destroy_member_then_free_when_flagged_80636a50`]; only the two call words differ.
pub unsafe fn destroy_member_then_free_when_flagged_8063b4a0(this: usize, free: i32) -> usize {
    // observed: 0x807E0608 holds this address.
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Clears the `+0x18` sub-object, then releases `this` (deeper variant).
///
/// # Original
/// - Ghidra: `FUN_8063b500` at `0x8063B500` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063b500_FUN_8063b500.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object of at least `0x1C` bytes.
///
/// # Confidence
/// high - the body is [`destroy_member_then_free_when_flagged_8063b4a0`] plus the redundant duplicate `beq`.
pub unsafe fn destroy_member_then_free_when_flagged_8063b500(this: usize, free: i32) -> usize {
    // observed: 0x807E05D8 holds this address.
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Runs the two `main.dol` teardown calls on the global at `0x8042A040`.
///
/// # Original
/// - Ghidra: `FUN_8063d3b0` at `0x8063D3B0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d3b0_FUN_8063d3b0.c`
///
/// # Arguments
/// None; the object comes from the `main.dol` cell `0x8042A040`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E0470(global)` and `0x800E0C20(global)` with the same pointer
/// read once at entry.
///
/// # Safety
/// `0x8042A040` must hold a live `main.dol` object.
///
/// # Confidence
/// medium - the load, both calls and the single read are literal; the two
/// callees are unnamed `main.dol` routines.
pub unsafe fn point_result_multi_initialize_state_play_count_save() {
    // observed: 0x807E0964 holds this address; r3 is never an argument of the
    // function, it is always the global cell's value.
    let global = platform::read_u32(0x8042_A040);
    abi_call1!(0x800E_0470, global);
    abi_call1!(0x800E_0C20, global);
}

/// Places the active result records on their panes for all four player slots.
///
/// Each of the four 0x1C-byte slot descriptors off the table at `+0x248` holds
/// an index at `+0x2E0`; that index selects a record from the pointer array at
/// `+0x24C` (4-byte stride). Records whose `+0xBB` bit 0 is set are placed:
/// the pane pointer comes from the `+0x250` array using the running ordinal
/// returned by [`read_point_result_multi_pane_8063b8d0`], the record's `+0x2C` gets
/// `pane[0x90] + screen[index*4 + 0x940]`, `+0x30` receives the raw word at
/// `pane + 0xA0`, and `+0x34` is cleared to `0.0` (the `f31` loaded from
/// `0x807C8058`). Finally the byte at `table[0x248] + 0xB8` is copied from
/// `*(screen + 0x274) + 0xB9`.
///
/// # Original
/// - Ghidra: `FUN_8063BA50` at `0x8063BA50` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ba50_FUN_8063ba50.c`
///
/// # Arguments
/// * `screen` - results screen; slot table `+0x248`, pane array `+0x250`,
///   per-slot x offsets `+0x940`, source object `+0x274`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2C`/`+0x30`/`+0x34` of every active result record and one byte
/// at `table[0x248] + 0xB8`.
///
/// # Safety
/// `screen` must be live, the `+0x248` table must hold four valid slot
/// descriptors, and every index at `+0x2E0` must address a valid record word
/// at `+0x24C` (and, for active records, a valid pane and offset word).
///
/// # Confidence
/// high - all offsets, the 4-slot/0x1C loop and the `0.0` constant at
/// `0x807C8058` are literal; the `psq_st`/`psq_l f31` pair on GQR0 is only the
/// scalar `f32` spill of the zero constant, and the stack staging after the
/// `+0x34` store is dead (Ghidra marks it unreachable and nothing reads it).
pub unsafe fn place_point_result_records_8063ba50(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    let table = point_result_multi.unk_248() as usize;
    let table_fields = UirPointResultMultiTable::at(table);
    let mut ordinal = 0i32;
    for slot in 0..4usize {
        let index = UirPointResultMultiTable::at(table).unk_2e0(slot as usize);
        let record = platform::read_u32(table + index as usize * 4 + 0x24C) as usize;
        let record_view = PointResultMultiRecord::at(record);
        if record_view.unk_bb() & 1 == 0 {
            continue;
        }
        let pane = platform::read_u32(
            screen + read_point_result_multi_pane_8063b8d0(screen, ordinal) as usize * 4 + 0x250,
        ) as usize;
        let pane_fields = UirPointResultMultiPane::at(pane);
        ordinal += 1;
        let x = pane_fields.unk_90();
        let offset = PointResultMultiRow4::at(screen + index as usize * 4).unk_940();
        record_view.set_unk_2c(x + offset);
        // observed: the word at pane+0xA0 is copied bit-for-bit (lwz/stw).
        record_view.set_unk_30(pane_fields.unk_a0());
        record_view.set_unk_34(0.0);
    }
    let source = point_result_multi.unk_274() as usize;
    let source_view = PointResultMultiSource::at(source);
    platform::write_u8(
        table_fields.unk_248() as usize + 0xB8,
        source_view.unk_b9(),
    );
}

/// Coin Battle result page: moves the four players' cards every frame and fades
/// them in.
///
/// Split-screen twin of [`place_point_result_records_8063ba50`], which walks the paired layout through
/// `+0x248`. Here the pane root is `+0x244`: the slot loop reads the record
/// index from the `0x3C`-stride index array at `+0x7E0`, takes the result record
/// from the `4`-byte array at `+0x6EC`, and for every record whose `+0xBB` bit 0
/// is set writes `+0x2C` = `pane[0x90] + screen[index*4 + 0x940]`, `+0x30` =
/// the float at `pane + 0xA0`, and `+0x34` = `0.0`. The pane pointer comes from
/// the `+0x250` array through the running ordinal returned by
/// [`read_point_result_multi_pane_8063b8d0`]. Finally the byte at `root[0x6E8] + 0xB8` is copied from
/// `*(screen + 0x274) + 0xB9`.
///
/// # Original
/// - Ghidra: `FUN_8063b900` at `0x8063B900` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063b900_FUN_8063b900.c`
///
/// # Arguments
/// * `screen` - results screen; split pane root `+0x244`, pane array `+0x250`,
///   per-slot x offsets `+0x940`, source object `+0x274`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2C`/`+0x30`/`+0x34` of every active split-screen result record and
/// one byte at `root[0x6E8] + 0xB8`.
///
/// # Safety
/// `screen` must be live, `*(screen + 0x244)` must be the split-screen table,
/// and every index at `table + 0x7E0 + 0x3C*slot` must address a valid record
/// word at `+0x6EC` (and, for active records, a valid pane and offset word).
///
/// # Confidence
/// high - all offsets, the `0x3C`/`4` strides and the `0.0` constant at
/// `0x807C8058` are literal, the body is the structural twin of the already
/// translated [`place_point_result_records_8063ba50`] (only the root/index/record offsets differ), and
/// the `+0x940` indexing agrees with [`point_result_multi_execute_state_ranking_window_on_stage_end_wait`]. The `psq_st`/`psq_l f31`
/// pair on GQR0 is only the scalar `f32` spill of the zero constant; the
/// `0x18..0x44` stack staging after the `+0x34` store is dead (nothing reads
/// it, and Ghidra marks the following block unreachable).
pub unsafe fn place_point_result_split_panes_8063b900(screen: usize) {
    let point_result_multi = DPointResultMulti::at(screen);
    let table = point_result_multi.unk_244() as usize;
    let table_fields = UirPointResultMultiTable2::at(table);
    let mut ordinal = 0i32;
    for slot in 0..4usize {
        let index = UirPointResultMultiTable2::at(table).unk_7e0(slot as usize);
        let record = platform::read_u32(table + index as usize * 4 + 0x6EC) as usize;
        let record_view = PointResultMultiRecord::at(record);
        if record_view.unk_bb() & 1 == 0 {
            continue;
        }
        let pane = platform::read_u32(
            screen + read_point_result_multi_pane_8063b8d0(screen, ordinal) as usize * 4 + 0x250,
        ) as usize;
        let pane_fields = UirPointResultMultiPane::at(pane);
        ordinal += 1;
        let x = pane_fields.unk_90();
        let offset = PointResultMultiRow4::at(screen + index as usize * 4).unk_940();
        record_view.set_unk_2c(x + offset);
        // observed: `lwz`/`stw` stage the word at pane+0xA0 through the frame
        // and `lfs`/`stfs` store it as an `f32`, i.e. a bit-for-bit copy.
        record_view.set_unk_30(pane_fields.unk_a0());
        record_view.set_unk_34(0.0);
    }
    let source = point_result_multi.unk_274() as usize;
    let source_view = PointResultMultiSource::at(source);
    // observed: the tail re-loads `*(screen + 0x244)`; nothing writes it in
    // between, so the cached `table` is the same pointer.
    platform::write_u8(
        table_fields.unk_6e8() as usize + 0xB8,
        source_view.unk_b9(),
    );
}

/// Refreshes the score snapshot and enters the `PlayCountSave` state.
///
/// Runs the score-table preparation at `0x8063C090` and then raises the
/// `dPointResultMulti_c::StateID_PlayCountSave` descriptor on the screen's
/// `+0x208` state machine.
///
/// # Original
/// - Ghidra: `FUN_8063d260` at `0x8063D260` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d260_FUN_8063d260.c`
///
/// # Arguments
/// * `this` - `dPointResultMulti_c` results screen; score table at `+0x28C`,
///   state machine object at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8063C090` walks the ten 168-byte table rows; the state machine's change
/// slot `+0x18` runs with `this + 0x208` as receiver.
///
/// # Safety
/// `this` must be a live results screen and the `+0x208` object must expose a
/// live vtable with a valid `+0x18` entry.
///
/// # Confidence
/// high - the descriptor `0x808273E0` is registered by `register_point_result_multi_states_8063d7a0` as
/// `dPointResultMulti_c::StateID_PlayCountSave`, and the `+0x18` slot with the
/// `this + 0x208` receiver is literal (`lwz r12,0x208(r31)` / `addi r3,r31,520`).
/// Ghidra drops the `this` argument of `0x8063C090`; the raw `bl` still carries
/// `r3 = this`, and the callee indexes `+0x28C` with it, so the call passes it.
pub unsafe fn point_result_multi_execute_state_play_point_calc(this: usize) {
    abi_call1!(crate::platform::rel(0x8063_C090), this);
    // observed: `vmethod1` is exact here because the vtable word sits at `+0x208`
    // and the receiver is that same address.
    vmethod1(this + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_73E0));
}

/// Returns the results screen to the idle state when no board is active.
///
/// The body runs only when the two mode bytes read by [`check_character_change_available_80600510`] are not
/// both set and the game object's `+0xB00` word is below 1. It then re-enables
/// system input, requests sound `(0xB, 0, 0)` and dispatches `0x8082_7460`
/// through the interface at `+0x208`.
///
/// # Original
/// - Ghidra: `FUN_8063d4e0` at `0x8063D4E0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d4e0_FUN_8063d4e0.c`
///
/// # Arguments
/// * `this` - results screen; interface object `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8010_7F10`, `0x8010_8160(system, 0)`, `0x800E_1E60(0xB, 0, 0)` and
/// the `+0x18` virtual of `+0x208`.
///
/// # Safety
/// `this` must be live, `0x8042_A2D8` must hold the game object, and the
/// interface vtable must be valid.
///
/// # Confidence
/// high - the two byte tests, the `lwz +0xB00`/`cmpi ...,1`/`bc 4,0` pair, the
/// three call sites and the descriptor are literal.
pub unsafe fn point_result_multi_execute_state_save_error(this: usize) {
    let game = platform::read_u32(0x8042_A2D8) as usize;
    let game_fields = UirPointResultMultiGame::at(game);
    if check_character_change_available_80600510() || game_fields.unk_b00() >= 1 {
        return;
    }
    let system = abi_call1!(0x8010_7F10, 0);
    abi_call2!(0x8010_8160, system, 0);
    abi_call3!(0x800E_1E60, 0xB, 0, 0);
    vmethod1(this + DPointResultMulti::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7460));
}

/// Rebuilds the hundred-point buckets of the ten-row score table.
///
/// Walks `bucket` from `10000` down to `1`. For each bucket it scans the
/// `10 x 42` score table (`base + row*0xA8 + column*4 + 0x28C`), and on the
/// first entry whose value is non-zero and divides by `100` to the current
/// bucket it calls [`raise_point_result_best_score_8063bd90`] with a pointer to that entry. If the entry
/// is still non-zero afterwards it calls [`discount_point_result_scores_8063bf30`] and abandons the rest
/// of that bucket's scan.
///
/// # Original
/// - Ghidra: `FUN_8063c090` at `0x8063C090` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8063c090_FUN_8063c090.c`
///
/// # Arguments
/// * `base` - first row of the score table; the caller in `point_result_multi_execute_state_play_point_calc`
///   forwards its `dPointResultMulti_c` `this`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites score words in `base` through [`raise_point_result_best_score_8063bd90`]/[`discount_point_result_scores_8063bf30`].
///
/// # Safety
/// `base` must cover ten rows of `0xA8` bytes, and the two score helpers must
/// be callable.
///
/// # Confidence
/// high - the `li 10000` down-counter, the `cmpwi 10`/`cmpwi 42` bounds, the
/// `0xA8` stride, the `0x28C` base offset and the `/100` magic
/// (`0x51EB851F` + `srwi 5`) are literal. Ghidra drops the incoming `r3`
/// because the body opens with the `_savegpr_27` helper at `0x802DCD74`,
/// which preserves `r3`; the raw `bl` sites and the caller `0x8063D260`
/// (`r3 = this`) prove the argument.
pub unsafe fn rebuild_point_result_buckets_8063c090(base: usize) {
    // observed: the do/while counts 10000, 9999, ..., 1; each pass restarts
    // the two scan counters, and the found-bucket exit only leaves the scan.
    for bucket in (1u32..=10000).rev() {
        'scan: for row in 0..10usize {
            for column in 0..0x2Ausize {
                let mut best = crate::platform::GuestLocal::new(
                    platform::read_u32(base + row * 0xA8 + column * 4 + 0x28C));
                if *best != 0 && *best / 100 == bucket {
                    raise_point_result_best_score_8063bd90(
                        base,
                        (best.as_mut_ptr() as *mut u32) as usize,
                        row as i32,
                        column as i32,
                    );
                    if *best != 0 {
                        // observed: `r4` still holds the reloaded best word at
                        // the call, so the threshold argument is real.
                        crate::platform::in_frame(crate::platform::rel(0x8063_BF30u32), || discount_point_result_scores_8063bf30(base, *best));
                        break 'scan;
                    }
                }
            }
        }
    }
}


/// Registers the twenty `dPointResultMulti_c` state descriptors.
///
/// The point-result multi screen covers the background/title/sub-title
/// animations, the ranking window, coin and star-coin add states, the rank
/// change, the goal demo and the play-point/save states. Several names use
/// the original `Satge` spelling. All use the shared state vtable
/// `0x807E0D64` and the destructor [`destroy_point_result_multi_state_8063e6a0`].
///
/// # Original
/// `FUN_8063d7a0`, `0x8063D7A0`, 3,832 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063d7a0_FUN_8063d7a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 20 0x30-byte descriptors from `0x80826FA0` through
/// `0x80827460` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all twenty state strings, the parameter blocks and the
/// shared vtable are explicit.
pub unsafe fn register_point_result_multi_states_8063d7a0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_6FA0),
        crate::platform::rel(0x807E_09B0), // dPointResultMulti_c::StateID_OnSatgeSetup
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_06E0),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_6F90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6FE0),
        crate::platform::rel(0x807E_09DC), // dPointResultMulti_c::StateID_BackGroundDisp
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0704),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_6FD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7020),
        crate::platform::rel(0x807E_0A08), // dPointResultMulti_c::StateID_OnSatgeAnimeEndCheck
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0728),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7010),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7060),
        crate::platform::rel(0x807E_0A3C), // dPointResultMulti_c::StateID_TitleOnStage
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_074C),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7050),
    );
    register_state_desc(
        crate::platform::rel(0x8082_70A0),
        crate::platform::rel(0x807E_0A68), // dPointResultMulti_c::StateID_TitleDisp
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0770),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7090),
    );
    register_state_desc(
        crate::platform::rel(0x8082_70E0),
        crate::platform::rel(0x807E_0A90), // dPointResultMulti_c::StateID_TitleExitAnimeEndCheck
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0794),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_70D0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7120),
        crate::platform::rel(0x807E_0AC4), // dPointResultMulti_c::StateID_SubTitleExitWait
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_07B8),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7110),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7160),
        crate::platform::rel(0x807E_0AF4), // dPointResultMulti_c::StateID_SubTitleExitAnimeEndCheck
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_07DC),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7150),
    );
    register_state_desc(
        crate::platform::rel(0x8082_71A0),
        crate::platform::rel(0x807E_0B2C), // dPointResultMulti_c::StateID_SubTitleOnStageAnimeEndCheck
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0800),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7190),
    );
    register_state_desc(
        crate::platform::rel(0x8082_71E0),
        crate::platform::rel(0x807E_0B68), // dPointResultMulti_c::StateID_RankingWindowOnStageEndWait
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0824),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_71D0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7220),
        crate::platform::rel(0x807E_0BA4), // dPointResultMulti_c::StateID_CoinAddStartWait
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0848),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7210),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7260),
        crate::platform::rel(0x807E_0BD4), // dPointResultMulti_c::StateID_CoinAdd
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_086C),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7250),
    );
    register_state_desc(
        crate::platform::rel(0x8082_72A0),
        crate::platform::rel(0x807E_0BFC), // dPointResultMulti_c::StateID_StarCoinAddStartWait
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0890),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7290),
    );
    register_state_desc(
        crate::platform::rel(0x8082_72E0),
        crate::platform::rel(0x807E_0C30), // dPointResultMulti_c::StateID_StarCoinAdd
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_08B4),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_72D0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7320),
        crate::platform::rel(0x807E_0C5C), // dPointResultMulti_c::StateID_RankChangeWait
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_08D8),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7310),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7360),
        crate::platform::rel(0x807E_0C88), // dPointResultMulti_c::StateID_GoalDeMoEndWait
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_08FC),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7350),
    );
    register_state_desc(
        crate::platform::rel(0x8082_73A0),
        crate::platform::rel(0x807E_0CB8), // dPointResultMulti_c::StateID_PlayPointCalc
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0920),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7390),
    );
    register_state_desc(
        crate::platform::rel(0x8082_73E0),
        crate::platform::rel(0x807E_0CE4), // dPointResultMulti_c::StateID_PlayCountSave
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0944),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_73D0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7420),
        crate::platform::rel(0x807E_0D10), // dPointResultMulti_c::StateID_SaveError
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_0968),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7410),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7460),
        crate::platform::rel(0x807E_0D38), // dPointResultMulti_c::StateID_NothingWait
        crate::platform::rel(0x807E_0D64),
        crate::platform::rel(0x807E_098C),
        crate::platform::rel(0x8063_E6A0),
        crate::platform::rel(0x8082_7450),
    );
}

/// Destroys one registered `dPointResultMulti_c` state object.
///
/// # Original
/// `FUN_8063e6a0`, `0x8063E6A0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063e6a0_FUN_8063e6a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_point_result_multi_state_8063e6a0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8063d740` at `0x8063D740` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d740_FUN_8063d740.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8063d740` at `0x8063D740` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d740_FUN_8063d740.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_8063d740(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8063d770` at `0x8063D770` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d770_FUN_8063d770.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8063d770` at `0x8063D770` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063d770_FUN_8063d770.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_8063d770(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
