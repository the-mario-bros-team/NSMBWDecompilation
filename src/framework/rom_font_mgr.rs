//! `dRomFontMgr_c`: 2 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::DRomFontMgr;
use crate::game::worldmap::*;


/// Allocates and binds a `0x24`-byte anim-transform object.
///
/// Calls `0x802B9240(0x24, tag, 4)`. When allocation succeeds it runs the
/// constructor `0x8022B4C0(object)` and clears `+0x1C` and the byte at
/// `+0x20`. The pointer is stored in [`ANIM_TRANSFORM_CURRENT`] even when the
/// allocation failed (the original does not guard that store), then
/// [`wm_anim_transform_bind`] is called.
///
/// # Original
/// - Ghidra: `FUN_80106DF0` at `0x80106DF0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106df0_FUN_80106df0.c`
///
/// # Arguments
/// * `source` - object passed to the allocator as its tag argument and later
///   bound by [`wm_anim_transform_bind`]. The same value serves both roles in
///   the original.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates 0x24 bytes, writes the SDA pointer, and calls two helpers.
///
/// # Safety
/// The allocator and `0x8022B4C0` must accept the arguments shown. A null
/// allocation is forwarded to the binder exactly as in the original.
///
/// # Confidence
/// high - raw instructions at `0x80106DF0..0x80106E5C` show `r3` preserved
/// across the allocation and reused as the binder's first argument.
pub unsafe fn wm_anim_transform_create(source: usize) {
    let object = platform::call3(FUN_802B9240, 0x24, source as u32, 4) as usize;
    if object != 0 {
        // inferred: the constructor receives the freshly allocated object in
        // r3; Ghidra drops the argument because the callee has no prototype.
        platform::call1(FUN_8022B4C0, object as u32);
        let manager = DRomFontMgr::at(object);
        manager.set_resource(0);
        manager.set_loaded(0);
    }
    platform::write_u32(ANIM_TRANSFORM_CURRENT, object as u32);
    crate::platform::in_frame(0x8010_6E60, || wm_anim_transform_bind(object, source));
}

/// Binds a source object into an allocated anim-transform object.
///
/// `0x8022B680()` returns a default descriptor. The source's virtual slot
/// `+0x14` is called with `(source, descriptor, 0x20)`, the result is handed to
/// `0x8022B5A0(object, result)`, and the same result is stored at `object+0x1C`.
/// The object pointer is published in [`ANIM_TRANSFORM_BOUND`] and `+0x20` is
/// set to 1.
///
/// # Original
/// - Ghidra: `FUN_80106E60` at `0x80106E60` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106e60_FUN_80106e60.c`
///
/// # Arguments
/// * `object` - allocated transform object, or 0 when allocation failed.
/// * `source` - object whose vtable slot `+0x14` creates the transform.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls two helpers and writes four fields plus one SDA pointer.
///
/// # Safety
/// `source` must be live; a null `object` is written through exactly as in the
/// original and will fault.
///
/// # Confidence
/// high - the virtual call, its three arguments and the store order are
/// explicit in the raw instructions.
pub unsafe fn wm_anim_transform_bind(object: usize, source: usize) {
    let descriptor = call0_u32(FUN_8022B680);
    let vtable = platform::read_u32(source) as usize;
    let entry = platform::read_u32(vtable + crate::game::vslot::EGG_HEAP_ALLOC) as usize;
    let bound = platform::call3(entry, source as u32, descriptor, 0x20);
    platform::call2(FUN_8022B5A0, object as u32, bound);
    let manager = DRomFontMgr::at(object);
    manager.set_resource(bound);
    platform::write_u32(ANIM_TRANSFORM_BOUND, object as u32);
    manager.set_loaded(1);
}
