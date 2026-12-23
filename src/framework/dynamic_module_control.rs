//! `dDynamicModuleControl`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDdylLoaderConstruct};
use crate::game::stage::*;


/// Constructs the loader wrapper and installs its vtable at `+0xC`.
///
/// # Original
/// - Ghidra: `FUN_8008f870` at `0x8008F870` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f870_FUN_8008f870.c`
/// - observed: `FUN_80160080(); *(u32*)(this+0xC) = &DAT_80310e98;
///   return this;`
///
/// # Arguments
/// - `this`: address of the wrapper.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be a live, writable wrapper object and the base constructor must
/// accept it in `r3`.
///
/// # Confidence
/// high - the call and the vtable store are explicit; Ghidra prints the base
/// constructor without arguments because `r3` is unchanged.
pub unsafe fn ddyl_loader_construct(this: usize, r4: u32, r5: u32) -> usize {
    let rec_ddyl_loader_construct = RecDdylLoaderConstruct::at(this);
    // observed: r4/r5 pass straight through to the base constructor, which
    // keeps both.
    platform::call3(DDYL_BASE_CONSTRUCT, this as u32, r4, r5);
    rec_ddyl_loader_construct.set_unk_c(DDYL_LOADER_VTABLE as u32);
    this
}

/// Releases a dDyl path record and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8008f810` at `0x8008F810` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f810_FUN_8008f810.c`
/// - observed: `if (this != 0) { 0x80160110(this, 0); if (0 < size)
///   0x802B9280(this); } return this;`
///
/// # Arguments
/// - `this`: path record, or `0`.
/// - `size`: when positive, the storage is released.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be a live path record.
///
/// # Confidence
/// high - the comma expression and both guards are explicit.
pub unsafe fn ddyl_path_delete(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(DDYL_PATH_RELEASE, this as u32, 0);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}
