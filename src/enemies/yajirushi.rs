//! `daEnYajirushi_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0x550`-byte actor of the `0x80B29xxx` block.
///
/// # Original
/// - Ghidra: `FUN_80b29dd0` at `0x80B29DD0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29dd0_FUN_80b29dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x550` bytes, runs the base actor constructor, installs the BSS
/// vtable `0x80B6DF28` at `+0x60`, initialises `+0x524`, clears `+0x540` and
/// constructs the owner object at `+0x544`.
///
/// # Safety
/// The allocator and both base constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable, the three field offsets and the four calls are
/// literal.
pub unsafe fn fn_80b29dd0() -> usize {
    let base = call1(FN_801628C0, 0x0550) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(W129_VT_80B6DF28));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_8016A2F0, (base + 0x544) as u32);
    }
    base
}
