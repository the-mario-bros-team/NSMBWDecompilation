//! `DynamicModuleCallback`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8008F640
// ---------------------------------------------------------------------------

/// Completes the asynchronous stage-resource load started by
/// [`ddyl_resource_start`].
///
/// Releases the previous resource at `*(r13-0x522C)`, stores the path buffer in
/// `*(r13-0x6268)`, asks the loader object for `WIIMJ2DNP.str`, allocates the
/// reported size plus `0x1F` (rounded down to 0x20), copies the file into it
/// and posts completion. It then polls `0x80355FB8` until its leading-zero
/// count leaves the `>>5` range, sets `*(r13-0x57BC) = 1` and returns 1.
///
/// # Original
/// - Ghidra: `FUN_8008f640` at `0x8008F640` (268 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f640_FUN_8008f640.c`
/// - observed: `FUN_80160190(*(r13-0x522c)); *(r13-0x6268) = r13 - 0x7c78;`
///   the loader is `*(r13-0x5304)` and the allocator `*(r13-0x52fc)`;
///   `FUN_8015ff40(&DAT_80355fb8)` feeds `countLeadingZeros`; the final store
///   is `*(r13-0x57bc) = 1`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Releases and reallocates the resource buffer, copies the file and writes the
/// global ready word.
///
/// # Safety
/// The loader/allocator objects and the three globals must be valid; the
/// leading-zero loop is unbounded when the polled word is zero, exactly as in
/// the original.
///
/// # Confidence
/// medium - the object fields are observed but their types are opaque; the
/// polling idiom is reproduced literally.
pub unsafe fn ddyl_resource_complete() -> u32 {
    platform::call1(RESOURCE_RELEASE, read_u32(G_STAGE_RESOURCE_HEAP));
    write_u32(G_RESOURCE_PATH, STAGE_RESOURCE_PATH_BUF as u32);
    let loader = read_u32(G_RESOURCE_LOADER) as usize;
    let mut result = call_vtable_slot2(loader, 0xc, STAGE_RESOURCE_STRING as u32);
    if result != 0 {
        // The loader word and its vtable are loaded again for each call.
        let loader = read_u32(G_RESOURCE_LOADER) as usize;
        let loader_vtable = read_u32(loader) as usize;
        let size_query = read_u32(loader_vtable + crate::game::vslot::EGG_DVD_FILE_GET_FILE_SIZE) as usize;
        result = platform::call1(size_query, loader as u32);
        if result != 0 {
            let size = result.wrapping_add(0x1f) & 0xffff_ffe0;
            let allocator = read_u32(G_RESOURCE_ALLOCATOR) as usize;
            let allocator_vtable = read_u32(allocator) as usize;
            let allocate = read_u32(allocator_vtable + crate::game::vslot::EGG_HEAP_ALLOC) as usize;
            let buffer = platform::call3(allocate, allocator as u32, size, 0x20);
            let loader = read_u32(G_RESOURCE_LOADER) as usize;
            let loader_vtable = read_u32(loader) as usize;
            let copy = read_u32(loader_vtable + crate::game::vslot::EGG_DVD_FILE_READ_DATA) as usize;
            platform::call4(copy, loader as u32, buffer, size, 0);
            platform::call1(RESOURCE_POST, buffer);
        }
        let loader = read_u32(G_RESOURCE_LOADER) as usize;
        let loader_vtable = read_u32(loader) as usize;
        let close = read_u32(loader_vtable + crate::game::vslot::EGG_DVD_FILE_CLOSE) as usize;
        platform::call1(close, loader as u32);
    }
    let word = platform::call1(RESOURCE_QUERY, STAGE_RESOURCE_WAIT_WORD as u32);
    let leading = word.leading_zeros();
    loop {
        if leading >> 5 == 0 {
            break;
        }
    }
    write_u32(G_DDYL_READY, 1);
    1
}
