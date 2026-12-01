//! `daEnHelpos_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `daEnHanachan_c` actor (size `0x528`).
///
/// # Original
/// - Ghidra: `FUN_80a73260` at `0x80A73260` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73260_FUN_80a73260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base actor constructor.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size, constructor and vtable `0x80B4B4E4` are explicit.
pub unsafe fn alloc_hanachan_actor() -> usize {
    let base = call1(FN_801628C0, 0x528) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B4_B4E4));
    }
    base
}
