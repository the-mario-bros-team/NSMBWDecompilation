//! `daWmAntlionMng_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the shared `+0x188` sub-object and installs the class vtable.
///
/// # Original
/// - Ghidra: `FUN_8075b6b0` at `0x8075B6B0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075b6b0_FUN_8075b6b0.c`
///
/// # Arguments
/// * `this` - the object being constructed; `+0x60` class vtable, `+0x188`
///   sub-object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x800F5FD0(this)`, stores `0x80814568` at `+0x60` and constructs the
/// `+0x188` sub-object through `0x80069020`.
///
/// # Safety
/// `this` must be a writable object of at least `0x18C` bytes.
///
/// # Confidence
/// medium - the vtable word, both offsets and both calls are literal; the class
/// identity behind `0x80814568` and the role of `0x800F5FD0` are not claimed.
pub unsafe fn fn_8075b6b0(this: usize) -> u32 {
    // unknown: 0x800F5FD0 is the shared base hook; it is called with `this`.
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_4568));
    abi_call1!(0x8006_9020, this + 0x188);
    this as u32
}
