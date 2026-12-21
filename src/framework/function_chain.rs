//! `FunctionChain`: 1 function.
//!
//! Moved from `src/game/task.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::task::*;


/// Initialises a task-list header.
///
/// In plain English: store the table pointer, the entry count and reset the
/// current index to zero - the exact three fields [`run_task_list`] walks.
///
/// # Original
/// - Ghidra: `FUN_8015f600` at `0x8015F600` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f600_FUN_8015f600.c`
///
/// # Arguments
/// * `header` - writable header address.
/// * `table` - pointer to the array of task functions.
/// * `count` - number of entries in the table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x00` (table), `+0x04` (`u16` count), `+0x06` (`u16` index).
///
/// # Safety
/// `header` must be writable for 8 bytes.
///
/// # Confidence
/// high - the three stores are the whole body.
pub unsafe fn task_list_init(header: usize, table: u32, count: u16) {
    platform::write_u32(header, table);
    platform::write_u16(header + 4, count);
    platform::write_u16(header + 6, 0);
}
