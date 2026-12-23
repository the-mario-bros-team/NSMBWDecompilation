//! `daEnMadopu_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates a `0x528`-byte actor and installs class vtable `0x80B57AA8`.
///
/// Only the base constructor and the class word are written by this body; the
/// rest of the setup happens in the actor's `Entry` step.
///
/// # Original
/// - Ghidra: `FUN_80abd000` at `0x80ABD000` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abd000_FUN_80abd000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x528` bytes and writes `+0x60`.
///
/// # Safety
/// The allocator and the base constructor must be callable.
///
/// # Confidence
/// high - the size, the vtable and both calls are literal.
pub unsafe fn da_en_madopu_c_class_init() -> usize {
    let object = call1(FN_801628C0, 0x528) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(W101_VT_80B57AA8));
    }
    object
}
