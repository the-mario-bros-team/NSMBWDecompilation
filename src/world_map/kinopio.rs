//! `daWmKinopio_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the base constructor and installs the `0x8081_6968` vtable at
/// `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8076c270` at `0x8076C270` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076c270_FUN_8076c270.c`
///
/// # Arguments
/// * `this` - object under construction.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800F_5FD0(this)` and stores `0x8081_6968` at `+0x60`.
///
/// # Safety
/// `this` must be a live object with room for the vtable word.
///
/// # Confidence
/// high - the base call, the `lis`/`addi` vtable address and the `stw` are
/// literal.
pub unsafe fn fn_8076c270(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_6968));
    this
}
