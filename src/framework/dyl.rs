//! `dDyl`: 5 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDdylResourceTableBuildIds};
use crate::game::layouts::{RecDdylResourceTableBuild};
use crate::game::layouts::{DDylDynamicNameT, MDvdToMainRam};
use crate::game::stage::*;


/// Returns `1` when the global dDyl-ready word is non-zero.
///
/// The original computes the value with the branch-free
/// `(-word | word) >> 31` idiom, which is `word != 0`.
///
/// # Original
/// - Ghidra: `FUN_8008f620` at `0x8008F620` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f620_FUN_8008f620.c`
/// - observed: `return (-*(u32*)(r13-0x57BC) | *(u32*)(r13-0x57BC)) >> 31;`
///
/// # Returns
/// `1` when `*(r13-0x57BC)` is non-zero, `0` otherwise.
///
/// # Safety
/// The global word must be readable (it is BSS, so always readable).
///
/// # Confidence
/// high - the idiom is fully visible.
pub unsafe fn ddyl_slot_is_ready() -> u32 {
    let word = read_u32(G_DDYL_READY);
    (word.wrapping_neg() | word) >> 31
}

/// Finishes the global dDyl loader: `1` when idle, `0` while pending.
///
/// Returns `1` when no handle is recorded. When the handle exists but its
/// `+0x08` completion byte is zero the load is still pending and `0` is
/// returned; otherwise the handle is released, the global cleared and `1`
/// returned.
///
/// # Original
/// - Ghidra: `FUN_8008f7b0` at `0x8008F7B0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f7b0_FUN_8008f7b0.c`
/// - observed: `handle = *(int*)(r13-0x57B8); if (handle == 0) return 1;
///   if (*(u8*)(handle+8) == 0) return 0; FUN_8016b7e0();
///   *(r13-0x57B8) = 0; return 1;`
///
/// # Returns
/// `1` when the global loader is idle or was just released, `0` while pending.
///
/// # Side effects
/// Releases the loader handle and clears the global.
///
/// # Safety
/// A non-null handle must be a live loader handle.
///
/// # Confidence
/// high - both guards and the release path are explicit; Ghidra prints the
/// release call without arguments, and `r3` still holds the handle.
pub unsafe fn ddyl_slot_finish() -> u32 {
    let handle = read_u32(G_DDYL_LOADER_HANDLE);
    if handle == 0 {
        return 1;
    }
    if MDvdToMainRam::at(handle as usize).done() == 0 {
        return 0;
    }
    platform::call1(DDYL_LOADER_RELEASE, handle);
    write_u32(G_DDYL_LOADER_HANDLE, 0);
    1
}

// ---------------------------------------------------------------------------
// 0x8008F460
// ---------------------------------------------------------------------------

/// Builds the stage dDyl resource table.
///
/// Allocates one `count*0x10 + extra*0x48` block through the archive loader,
/// swaps the root heap to it, allocates a `count*4` id-pointer array, and walks
/// `count` 8-byte descriptors `{u16 id; u16 pad; char* name;}`. A descriptor
/// with a name is matched against every already-built record through the
/// record's virtual `+0xC` string getter and `strcmp`; when a match exists the
/// pointer is copied to `array[id]`, otherwise a 0x48-byte record is allocated
/// and constructed with `0x80160080`. The table's virtual `+0x2C` is called
/// before the heap is restored.
///
/// # Original
/// - Ghidra: `FUN_8008f460` at `0x8008F460` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f460_FUN_8008f460.c`
/// - observed: the prologue helper returns `(r3, r4)`: `r3` is `count`, `r4`
///   the descriptor table. The globals `r13-0x57C0/-57C4/-57C8/-57CC/-57D0`
///   receive the table, count, id array, extra count and source descriptors.
///   `FUN_8016e630(size, heap, &DAT_80310e50, 0x20, 0)` allocates the table.
///
/// # Arguments
/// - `count`: number of 8-byte descriptors in `entries`.
/// - `entries`: descriptor table.
/// - `extra`: number of 0x48-byte records reserved after the 0x10-byte slots.
/// - `heap`: heap passed to the archive loader.
///
/// # Side effects
/// Allocates two blocks, may allocate up to `count` 0x48-byte records, copies
/// pointers into `array[id]`, swaps the root heap and calls the table's
/// virtual `+0x2C`.
///
/// # Safety
/// `entries` must contain `count` readable descriptors; every non-zero name
/// must be a C string and every non-null array entry a live record.
///
/// # Confidence
/// high - the allocation size, the two loops and every global store are
/// explicit; the record/table roles are inferred from the `0x80310E50`
/// vtable.
pub unsafe fn ddyl_resource_table_build(count: u32, entries: usize, extra: u32, heap: u32) -> u32 {
    let size = count
        .wrapping_mul(0x10)
        .wrapping_add(extra.wrapping_mul(0x48));
    let table = platform::call5(
        RES_LOAD,
        size,
        heap,
        DDYL_TABLE_VTABLE as u32,
        0x20,
        0,
    );
    write_u32(G_DDYL_TABLE, table);
    let saved_heap = platform::call1(HEAP_SWAP_ROOT, table);
    write_u32(G_DDYL_TABLE_COUNT, count);
    let ids = platform::call1(NEW_ALIGN4, count << 2);
    write_u32(G_DDYL_TABLE_IDS, ids);
    platform::call3(MEMSET_WRAPPER, ids, 0, count << 2);
    write_u32(G_DDYL_TABLE_ENTRIES, entries as u32);
    write_u32(G_DDYL_TABLE_EXTRA, extra);
    // observed: the outer loop bound is the *extra* count (`r13-0x57CC`), not
    // the id-table size (`r13-0x57C4`); the shipped call passes 1 descriptor.
    // observed: the entry table, both counts and the id table are loaded from
    // their globals on every use (`0x8008F4E4`, `0x8008F504`, `0x8008F55C`,
    // `0x8008F5B4`), and the descriptor's fields after each call.
    let mut index = 0i32;
    while index < read_u32(G_DDYL_TABLE_EXTRA) as i32 {
        let descriptor = read_u32(G_DDYL_TABLE_ENTRIES) as usize + index as usize * 8;
        let entry = DDylDynamicNameT::at(descriptor);
        if entry.name() != 0 {
            let mut probe = 0i32;
            while probe < read_u32(G_DDYL_TABLE_COUNT) as i32 {
                let ids = read_u32(G_DDYL_TABLE_IDS);
                let existing = RecDdylResourceTableBuildIds::at(ids as usize).unk_0_by_4(probe as usize) as usize;
                let existing_view = RecDdylResourceTableBuild::at(existing);
                if existing != 0 {
                    let vtable = existing_view.unk_c() as usize;
                    let getter = read_u32(vtable + crate::game::vslot::DYNAMIC_MODULE_CONTROL_GET_MODULE_NAME) as usize;
                    let existing_name = platform::call1(getter, existing as u32);
                    if platform::call2(STRCMP, entry.name(), existing_name) == 0 {
                        let id = entry.profile() as usize;
                        let ids = read_u32(G_DDYL_TABLE_IDS);
                        let value = RecDdylResourceTableBuildIds::at(ids as usize).unk_0_by_4(probe as usize);
                        RecDdylResourceTableBuildIds::at(ids as usize).set_unk_0_by_4(id, value);
                        break;
                    }
                }
                probe += 1;
            }
            let id = entry.profile() as usize;
            if RecDdylResourceTableBuildIds::at(read_u32(G_DDYL_TABLE_IDS) as usize).unk_0_by_4(id) == 0 {
                let object = platform::call1(NEW_DEFAULT, 0x48) as usize;
                let mut handle = 0u32;
                if object != 0 {
                    handle = platform::call3(DDYL_BASE_CONSTRUCT, object as u32, entry.name(), 0);
                }
                let id = entry.profile() as usize;
                let ids = read_u32(G_DDYL_TABLE_IDS);
                RecDdylResourceTableBuildIds::at(ids as usize).set_unk_0_by_4(id, handle);
            }
        }
        index += 1;
    }
    let table = read_u32(G_DDYL_TABLE);
    let vtable = read_u32(table as usize) as usize;
    let finish = read_u32(vtable + 0x2c) as usize;
    platform::call1(finish, table);
    platform::call1(HEAP_SWAP_ROOT, saved_heap);
    1
}

// ---------------------------------------------------------------------------
// 0x8008F760
// ---------------------------------------------------------------------------

/// Starts the stage dDyl resource table load.
///
/// Builds the 0x2EE-entry table from the descriptor table at
/// `r2-0x7038`, then starts the asynchronous loader with
/// [`ddyl_resource_complete`] as its callback. The returned handle is stored at
/// `*(r13-0x57B8)`, the slot consumed by [`ddyl_slot_finish`].
///
/// # Original
/// - Ghidra: `FUN_8008f760` at `0x8008F760` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f760_FUN_8008f760.c`
/// - observed: `FUN_8008f460(0x2ee, r2-0x7038, 1, *(r13-0x522c));`
///   `uVar1 = FUN_8016b8d0(FUN_8008f640, *(r13-0x522c));`
///   `*(r13-0x57b8) = uVar1;`.
///
/// # Side effects
/// Allocates and fills the dDyl table and starts one asynchronous load.
///
/// # Safety
/// The descriptor table must hold 0x2EE readable entries and the resource heap
/// must be valid.
///
/// # Confidence
/// high - all three arguments and both global stores are explicit.
pub unsafe fn ddyl_resource_start() {
    let heap = read_u32(G_STAGE_RESOURCE_HEAP);
    ddyl_resource_table_build(0x2ee, STAGE_RESOURCE_DESCRIPTORS, 1, heap);
    let handle = platform::call2(
        DDYL_ASYNC_START,
        0x8008_F640,
        heap,
    );
    write_u32(G_DDYL_LOADER_HANDLE, handle);
}

// ---------------------------------------------------------------------------
// 0x8008F610
// ---------------------------------------------------------------------------

/// Reports that the dDyl stage resource is always "present".
///
/// # Original
/// - Ghidra: `FUN_8008f610` at `0x8008F610` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f610_FUN_8008f610.c`
/// - observed: the whole body is `return 1;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn d_dyl_unlink() -> u32 {
    1
}
