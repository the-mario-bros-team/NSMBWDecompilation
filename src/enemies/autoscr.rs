//! `daEnAutoscr_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `0x528`-byte actor.
///
/// Only two stores survive in the export: the base actor constructor
/// `0x80094E80` and the class vtable `0x80B333E8` at `+0x060`. The class name
/// is not in this export; the object is much smaller than the `bakubaku` actor
/// that follows it, so it is kept as its own constructor.
///
/// # Original
/// - Ghidra: `FUN_80a032d0` at `0x80A032D0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a032d0_FUN_80a032d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x528` bytes, runs the base constructor and writes the vtable.
///
/// # Safety
/// Must run on the target ABI with the REL image mapped at the synthetic base.
///
/// # Confidence
/// high - allocation size, base constructor and vtable store are explicit.
pub unsafe fn fn_80a032d0() -> usize {
    let base = call1(FN_801628C0, 0x528) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_33E8));
    }
    base
}
