//! `daEnIwao_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the small `0x528`-byte class.
///
/// Only the allocation, the base constructor and the class vtable
/// `0x80B4F2F0` are visible; the class identity is `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_80a8ba50` at `0x80A8BA50` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ba50_FUN_80a8ba50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - three stores/calls are explicit; the class name is unknown.
pub unsafe fn da_en_iwao_c_class_init() -> usize {
    let base = call1(FN_801628C0, 0x528) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(VT_80B4F2F0) as u32);
    }
    base
}
