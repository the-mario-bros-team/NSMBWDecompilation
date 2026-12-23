//! `dRail_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{SStageInfoS, SStageObjectS, SStageSectionEntryS};
use crate::game::stage::*;


/// Finds the stage-object list entry whose first byte matches `id`.
///
/// # Original
/// - Ghidra: `FUN_800d90c0` at `0x800D90C0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800d90c0_FUN_800d90c0.c`
/// - observed: selects the stage object by `stage_info+0x120E`; scans
///   `stage+0xA8` entries of 8 bytes starting at `stage+0x38`; returns the
///   matching entry or 0.
///
/// # Arguments
/// - `id`: wanted byte.
///
/// # Returns
/// Address of the 8-byte entry, or 0.
///
/// # Safety
/// The stage object and its list must be readable.
///
/// # Confidence
/// high - the two loads, the compare and the 8-byte stride are explicit.
pub unsafe fn stage_object_section_entry(id: u32) -> usize {
    let info = read_u32(G_STAGE_INFO) as usize;
    let mut stage = read_u32(G_STAGE_OBJECTS) as usize
        + SStageInfoS::at(info as usize).stage_index() as usize * 0x3b0;
    if SStageObjectS::at(stage as usize).valid() == 0 {
        stage = 0;
    }
    let mut count = SStageObjectS::at(stage as usize).unk_a8() as i32;
    let mut entry = SStageObjectS::at(stage as usize).unk_38() as usize;
    while count != 0 {
        if SStageSectionEntryS::at(entry).unk_0() as u32 == id {
            return entry;
        }
        entry += 8;
        count -= 1;
    }
    0
}
