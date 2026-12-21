//! `daWmGrid_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// In-place constructor: base class, class vtable, then two interface blocks.
///
/// # Original
/// - Ghidra: `FUN_80764350` at `0x80764350` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764350_FUN_80764350.c`
///
/// # Arguments
/// * `this` - storage to construct, at least `0x154` bytes plus its tail.
///
/// # Returns
/// `this`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls the base constructor `0x800F_2710(this)`, stores the class vtable
/// `0x8081_58C0` at `+0x60`, then constructs `0x8006_9020(this + 0x138)` and
/// `0x8016_A2F0(this + 0x154)`.
///
/// # Safety
/// `this` must point at zeroed, aligned storage of the full object size.
///
/// # Confidence
/// high - every store and call is literal; the base constructor is called with
/// `r3 = this` straight from the entry register, and Ghidra's missing argument
/// on `0x80069020` is the same dropped-`r4` rendering documented for
/// [`fn_8075a6c0`].
pub unsafe fn fn_80764350(this: usize) -> usize {
    abi_call1!(0x800F_2710, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_58C0));
    abi_call1!(0x8006_9020, this + 0x138);
    abi_call1!(0x8016_A2F0, this + 0x154);
    this
}
