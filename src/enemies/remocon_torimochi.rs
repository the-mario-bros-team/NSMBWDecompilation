//! `daEnRemoconTorimochi_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `0x528`-byte `obj_tobira` actor.
///
/// # Original
/// - Ghidra: `FUN_80af4d70` at `0x80AF4D70` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4d70_FUN_80af4d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x528` bytes and installs class vtable `0x80B63180` at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - allocation size, base call and vtable store are literal.
pub unsafe fn da_en_remocon_torimochi_c_class_init() -> usize {
    let base = call1(FN_801628C0, 0x528) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B6_3180));
    }
    base
}
