//! `dStage`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatStageResourceTables, RecStageResourcesReadyIds};
use crate::game::layouts::{RecStageResourcesReady};
use crate::game::layouts::{StageResList};
use crate::game::stage::*;


/// Returns one 8-byte stage-resource table header selected by id.
///
/// # Original
/// - Ghidra: `FUN_800e3640` at `0x800E3640` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e3640_FUN_800e3640.c`
/// - observed: id `1` is replaced by the byte at `r13-0x5618`; the result is
///   `*(r13 + (id & 0xFF) * 8 - 0x6F34)`.
///
/// # Arguments
/// - `id`: table selector.
///
/// # Returns
/// The first word of the selected table header.
///
/// # Safety
/// `r13-0x6F34 + (id&0xFF)*8` must be readable.
///
/// # Confidence
/// high - the remap, mask and scaled load are explicit.
pub unsafe fn stage_resource_table_entry(id: u32) -> u32 {
    let id = if id == 1 {
        read_u8(G_STAGE_RESOURCE_KEY) as u32
    } else {
        id
    };
    DatStageResourceTables::at(STAGE_RESOURCE_TABLES).unk_0_by_8((id & 0xff) as usize)
}

/// Checks that every dDyl id of the selected stage-resource table is ready.
///
/// # Original
/// - Ghidra: `FUN_800e3660` at `0x800E3660` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e3660_FUN_800e3660.c`
/// - observed: `table = FUN_800e3640(*(u8*)(r13-0x5617))`; each header's
///   `+4` pointer leads to an 8-byte entry list; entries with type `3` test
///   every `u16` id in `[entry+4, entry+4+count*2)` through `0x8008F620`.
///   A failing id sets the result to 0 but the outer scan continues.
///
/// # Returns
/// `1` when every scanned id was ready, `0` otherwise.
///
/// # Safety
/// The selected table and its entry lists must be readable.
///
/// # Confidence
/// medium - the original is `void`; Ghidra passes the accumulator to the
/// restore helper (`FUN_802dcdb8`), which is reproduced as the return value.
/// `0x8008F620` ignores its argument, so the id is passed only to keep the
/// original `r3`.
pub unsafe fn stage_resources_ready() -> u32 {
    let table = platform::call1(0x800E_3640, read_u8(G_STAGE_RESOURCE_SELECT) as u32) as usize;
    let table_view = RecStageResourcesReady::at(table);
    let mut ready = 1u32;
    let mut index = 0u32;
    let mut offset = 0usize;
    loop {
        if (table_view.unk_0() as u32) <= index {
            return ready;
        }
        let entry_list = table_view.unk_4() as usize;
        let entry = entry_list + offset;
        let entry_view = StageResList::at(entry);
        if entry_view.kind() == 3 {
            let ids = entry_view.ids() as usize;
            let mut i = 0usize;
            while i < entry_view.id_count() as usize {
                let id = RecStageResourcesReadyIds::at(ids).unk_0_by_2(i) as u32;
                if platform::call1(DDYL_READY, id) != 1 {
                    ready = 0;
                    break;
                }
                i += 1;
            }
        }
        offset += 8;
        index += 1;
    }
}
