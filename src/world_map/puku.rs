//! `daWmPuku_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the `g3d/fugu.brres` actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8079fbd0` at `0x8079FBD0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079fbd0_FUN_8079fbd0.c`
///
/// # Arguments
/// * `this` - pre-allocated actor object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs `0x8031BF68` then `0x8081BFD0` at `+0x60`, initialises the
/// `+0x184` sub-object, the `+0x6E8` animation holder, the `+0x704` pane
/// holder and the single-element `0x38`-byte array at `+0x744`.
///
/// # Safety
/// `this` must point to writable storage of this class.
///
/// # Confidence
/// high - every store and call matches the sibling constructor
/// [`fn_80790470`], with only the class table changed.
pub unsafe fn fn_8079fbd0(this: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, 0x8031_BF68);
    abi_call1!(0x800F_6F40, this + 0x184);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_BFD0));
    abi_call1!(0x8006_9020, this + 0x6E8);
    abi_call1!(0x8016_9CD0, this + 0x704);
    abi_call5!(0x802D_C9A0, this + 0x744, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    this
}
