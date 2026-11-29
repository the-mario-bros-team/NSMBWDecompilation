//! `daWmNote_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the `0x1A0`-byte sub-object pair of a course-side actor.
///
/// # Original
/// - Ghidra: `FUN_807760b0` at `0x807760B0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807760b0_FUN_807760b0.c`
///
/// # Arguments
/// - `this`: object being constructed.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, stores the constant `0x808173C8`
/// into `+0x60`, passes the same constant to `0x80069020(this + 0x184, ..)`
/// and initialises `this + 0x1A0` through `0x8016A2F0`.
///
/// # Safety
/// `this` must point to zeroed storage of at least `0x1A0` bytes.
///
/// # Confidence
/// medium - the store order and every argument are literal; the three callees
/// are named by address only and `0x808173C8` is a `.data` descriptor.
pub unsafe fn fn_807760b0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_73C8));
    abi_call2!(0x8006_9020, this + 0x184, crate::platform::rel(0x8081_73C8u32));
    abi_call1!(0x8016_A2F0, this + 0x1A0);
    this
}
