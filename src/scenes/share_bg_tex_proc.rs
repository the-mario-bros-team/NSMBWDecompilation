//! `dShareBgTexProc_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


/// Configures the buffer owner used by a BG unit.
///
/// # Original
/// - Ghidra: `FUN_800833e0` at `0x800833E0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800833e0_FUN_800833e0.c`
/// - observed: `ok = FUN_8000f270(owner, arg2, arg3)`; when `ok` is non-zero,
///   call `FUN_8016a2a0(owner, 6, -1)` and `FUN_8016a0f0(owner, 7, 1)`;
///   return `ok != 0`.
///
/// # Arguments
/// - `owner`: buffer-owner object.
/// - `value`: second argument forwarded to `FUN_8000F270`.
/// - `size`: third argument forwarded to `FUN_8000F270` (the call site passes
///   a resource handle and a size-like word).
///
/// # Returns
/// `1` when the bind succeeded, `0` otherwise.
///
/// # Safety
/// `owner` must be a live buffer owner; the forwarded words must be valid for
/// `FUN_8000F270`.
///
/// # Confidence
/// medium - Ghidra prints only `owner`; the two forwarded arguments are visible
/// in the call site at `0x80077B40`.
pub unsafe fn bg_buffer_configure(owner: usize, value: u32, size: u32) -> u32 {
    let ok = platform::call3(BUFFER_OWNER_BIND, owner as u32, value, size);
    if ok != 0 {
        platform::call3(TILEMAP_APPLY_FILLS, owner as u32, 6, 0xffff_ffff);
        platform::call3(TILEMAP_SET_FLAG, owner as u32, 7, 1);
    }
    if ok != 0 {
        1
    } else {
        0
    }
}

/// Releases a BG unit's bound buffer and restores two GX state bits.
///
/// # Original
/// - Ghidra: `FUN_80083440` at `0x80083440` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083440_FUN_80083440.c`
/// - observed: `FUN_8000f2e0(owner)`; `FUN_801c8e40(0)`;
///   `FUN_801c8e10(1)`.
///
/// # Arguments
/// - `owner`: buffer owner whose vtable slot `+0x18` is invoked.
///
/// # Side effects
/// Releases the bound buffer and writes two GX state fields.
///
/// # Safety
/// `owner` must be a live buffer owner.
///
/// # Confidence
/// medium - the three calls are observed, but the owner argument is hidden by
/// the Metrowerks prologue and the GX writes are unnamed.
pub unsafe fn bg_buffer_release(owner: usize) {
    platform::call1(BUFFER_OWNER_DETACH, owner as u32);
    platform::call1(GX_STATE_8E40, 0);
    platform::call1(GX_STATE_8E10, 1);
}
