//! `daEnWallInsect_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates `0x528` bytes and installs class vtable `0x80B6B310`.
///
/// # Original
/// - Ghidra: `FUN_80b1c6f0` at `0x80B1C6F0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c6f0_FUN_80b1c6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or 0 when the allocation fails.
///
/// # Side effects
/// Allocates `0x528` bytes, runs the base constructor and stores the vtable.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - size, base constructor and vtable are literal.
pub unsafe fn da_en_wall_insect_c_class_init() -> usize {
    let base = call1(EN66_FN_801628C0, 0x528) as usize;
    if base != 0 {
        call1(EN66_FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(EN66_VT_80B6B310) as u32);
    }
    base
}
