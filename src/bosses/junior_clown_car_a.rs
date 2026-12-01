//! `daJrClownA_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the base constructor and installs the `0x807F_0E18` vtable at
/// `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_80697840` at `0x80697840` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697840_FUN_80697840.c`
///
/// # Arguments
/// * `this` - object under construction.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800A_2D20(this)` and stores `0x807F_0E18` at `+0x60`.
///
/// # Safety
/// `this` must be a live object with room for the vtable word.
///
/// # Confidence
/// high - the base call, the `lis`/`addi` vtable address and the `stw` are
/// literal.
pub unsafe fn fn_80697840(this: usize) -> usize {
    abi_call1!(0x800A_2D20, this);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_0E18));
    this
}
