//! `LangLocString`: 1 function.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecSetNameNamesAddr};
use crate::game::layouts::LangLocString;
use crate::game::worldmap::*;

impl LangLocString {
    /// Stores the `i`-th of the 45 name pointers.
    pub unsafe fn set_name(&self, i: usize, name: u32) {
        RecSetNameNamesAddr::at(self.names_addr() as usize).set_unk_0_by_4(i, name);
    }
}

/// Installs the 45 static pointers of the message record.
///
/// # Original
/// - Ghidra: `FUN_80107AD0` at `0x80107AD0` (404 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107ad0_FUN_80107ad0.c`
/// - Removed: the modelled `0x802DCD40` table query and the `0x802DCD8C`
///   epilogue call. They are the outlined `_savegpr_14`/`_restgpr_14` pair; the
///   table is the live `r3` parameter.
///
/// # Arguments
/// * `table` - the caller's record address (incoming `r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 45 pointers `r13 - offset` to `table`.
///
/// # Safety
/// `table` must be writable for at least `0xB4` bytes.
///
/// # Confidence
/// medium - every offset is literal; the record base is the incoming `r3`.
pub unsafe fn lang_loc_string_construct(table: usize) {
    let offsets: [u16; 45] = [
        0x65D0, 0x65C8, 0x65C0, 0x65B8, 0x65B0, 0x65A8, 0x65A0, 0x6598, 0x6590, 0x6588,
        0x6580, 0x6578, 0x6570, 0x6568, 0x6560, 0x6558, 0x6550, 0x6548, 0x6540, 0x6538,
        0x6530, 0x6528, 0x6520, 0x6518, 0x6510, 0x6508, 0x6500, 0x64F8, 0x64F0, 0x64EC,
        0x64E8, 0x64E4, 0x64E0, 0x64DC, 0x64D8, 0x64D4, 0x64D0, 0x64CC, 0x64C8, 0x64C4,
        0x64C0, 0x64BC, 0x64B8, 0x64B4, 0x64B0,
    ];
    let mut i = 0usize;
    while i < offsets.len() {
        LangLocString::at(table).set_name(i, (SDA_BASE - offsets[i] as usize) as u32);
        i += 1;
    }
}
