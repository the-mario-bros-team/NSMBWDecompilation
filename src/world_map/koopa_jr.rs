//! `daWmKoopaJr_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a second actor subclass on the shared base constructor.
///
/// Same initialisation sequence as the `+0x1E8` block of [`fn_8076b3f0`], but
/// the `0x38`-stride array gets six elements instead of two and the class
/// vtable is `0x80816B08`.
///
/// # Original
/// - Ghidra: `FUN_8076d3b0` at `0x8076D3B0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d3b0_FUN_8076d3b0.c`
/// - Raw words: `bl 0x800F5FD0`; `addi r4,r4,27400` (`0x80816B08`) stored at
///   `0x60`; `bl 0x80069020` on `+0x188`; `stw r0,0x1a4`; `bl 0x80169CD0` on
///   `+0x1A8`; `bl 0x802DC9A0(+0x1E8, 0x806F0060, 0x8064B270, 0x38, 6)`.
///
/// # Arguments
/// * `this` - storage for the new object; resource block `+0x188`, handle
///   `+0x1A4`, animation object `+0x1A8`, six-element array `+0x1E8`.
///
/// # Returns
/// `this`, from the trailing `mr r3,r31`.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0` and `0x802DC9A0`, and writes
/// the vtable, the `+0x1A4` handle and the array descriptor.
///
/// # Safety
/// `this` must be writable storage for the object.
///
/// # Confidence
/// high - every displacement, the `0x38` stride and the count `6` are read from
/// the raw words, and the layout matches the already-translated [`fn_8076b3f0`].
pub unsafe fn fn_8076d3b0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_6B08));
    abi_call1!(0x8006_9020, this + 0x188);
    platform::write_u32(this + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, this + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        this + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    this
}
