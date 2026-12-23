//! `daEnTarzanrope_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;

/// Class vtable stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B6_7CB0;


/// Allocates and constructs the `0x528`-byte object of the bucket tail.
///
/// The body only installs the class vtable `0x80B67CB0`; every member is
/// created by the per-frame helpers of the owning actor, so no holder
/// constructor is called here.
///
/// # Original
/// - Ghidra: `FUN_80b0b810` at `0x80B0B810` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b810_FUN_80b0b810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x528` bytes and writes the vtable word at `+0x60`.
///
/// # Safety
/// The allocator and the base initialiser must be callable.
///
/// # Confidence
/// high - the size, the initialiser and the vtable are literal.
pub unsafe fn da_en_tarzanrope_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x528) as usize;
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
    }
    object
}
