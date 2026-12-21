//! `dSaveMng_c`: 2 functions.
//!
//! Moved from `src/game/scene.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::scene::*;


/// Loads the save manager's four per-record fields into the global tables.
///
/// In plain English: reset the save header at `manager + 0x20`, take the record
/// array, ask `0x800CE110` for one shared value, then for each of the four
/// records store its slot order and its three `u8` fields into the four global
/// tables.  Finally run the two scene-side hooks.
///
/// # Original
/// - Ghidra: `FUN_800e1840` at `0x800E1840` (256 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1840_FUN_800e1840.c`
/// - Sibling: [`save_record_copy`] (`0x800E1940`) operates on the same object.
///
/// # Arguments
/// * `manager` - save-manager object; the header starts at `+0x20`.
/// * `arg` - second argument, forwarded verbatim to `0x800CE5F0`
///   (`// inferred:` from `extraout_r4`; Ghidra typed the function `void`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * calls `0x800CE5F0`, `0x800E0380`, `0x800CE110`, `0x800CE070`,
///   `0x800CE090`, `0x800CE0B0`, `0x800CE0D0`, `0x800CE0F0`;
/// * writes `0x80429CC0` and the five tables at `0x80354E60..0x80354EB0`;
/// * calls `0x80060EF0` and `0x80102A80`.
///
/// # Safety
/// `manager` must be a live save manager; the global tables are BSS.
///
/// # Confidence
/// medium - every store and call is visible; the `arg` binding is recovered
/// from `extraout_r4` and the table meanings are `// unknown:`.
pub unsafe fn save_manager_init(manager: usize, arg: i32) {
    // 0x800E1850: header reset on the sub-object at +0x20 (`extsb r4`).
    platform::call2(0x800C_E5F0, (manager + 0x20) as u32, arg as i8 as i32 as u32);

    // 0x800E1858: the record array (`0xFFFFFFFF` = "all records").
    let record = platform::call2(0x800E_0380, manager as u32, 0xFFFF_FFFF);

    // 0x800E1860: shared value published in BSS.
    // observed: the record array is still in r3; 0x800CE110 reads its `+0x68`.
    let shared = platform::call1(0x800C_E110, record);
    platform::write_u32(G_SAVE_MANAGER_STATE, shared);

    let mut i: u32 = 0;
    while i < 4 {
        // Slot order: the first table is a word array indexed by the value
        // the record itself returns (`stwx r24,r26,slot*4`).
        let slot = platform::call2(0x800C_E070, record, i);
        platform::write_u32(SAVE_TABLE_SLOT_ORDER + slot as usize * 4, i);

        let a = platform::call2(0x800C_E090, record, i);
        platform::write_u32(SAVE_TABLE_A + i as usize * 4, a & 0xFF);

        let c = platform::call2(0x800C_E0B0, record, i);
        platform::write_u32(SAVE_TABLE_C + i as usize * 4, c & 0xFF);

        let b = platform::call2(0x800C_E0D0, record, i);
        platform::write_u32(SAVE_TABLE_B + i as usize * 4, b & 0xFF);

        // Observed: `char` result sign-extended into the word table.
        let d = platform::call2(0x800C_E0F0, record, i) as i8;
        platform::write_i32(SAVE_TABLE_D + i as usize * 4, d as i32);

        i += 1;
    }

    platform::call0(0x8006_0EF0);
    platform::call0(0x8010_2A80);
}

/// Copies one 0x980-byte save record over another.
///
/// In plain English: reset the header at `manager + 0x20`, fetch record `-1`
/// from both accessors (`0x800E03B0` source, `0x800E0380` destination) and copy
/// 0x980 bytes.
///
/// # Original
/// - Ghidra: `FUN_800e1940` at `0x800E1940` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1940_FUN_800e1940.c`
///
/// # Arguments
/// * `manager` - save-manager object.
/// * `arg` - forwarded to `0x800CE5F0` (the function's second argument).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies 0x980 bytes into the record returned by `0x800E0380`.
///
/// # Safety
/// Both records must be live and 0x980 bytes long.
///
/// # Confidence
/// high - the copy direction and length are explicit; the meaning of `arg` is
/// `// unknown:` but its position is observed.
pub unsafe fn save_record_copy(manager: usize, arg: i32) {
    platform::call2(0x800C_E5F0, (manager + 0x20) as u32, arg as i8 as i32 as u32);
    let src = platform::call2(0x800E_03B0, manager as u32, 0xFFFF_FFFF);
    let dst = platform::call2(0x800E_0380, manager as u32, 0xFFFF_FFFF);
    platform::call3(0x8000_4364, dst, src, 0x980);
}
