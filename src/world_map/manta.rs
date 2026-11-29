//! `daWmManta_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the ship actor's resource holder and animation group.
///
/// # Original
/// - Ghidra: `FUN_80770fd0` at `0x80770fd0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770fd0_FUN_80770fd0.c`
///
/// # Arguments
/// * `this` - storage for the whole object.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, installs vtable `0x80816FA0` at
/// `+0x60`, builds the holder `+0x188` (`0x80069020`), clears `+0x1A4`,
/// builds the animation group `+0x1A8` (`0x80169CD0`) and the one-element
/// `0x38`-stride pool `+0x1E8` with constructor `0x806F0060` and destructor
/// `0x8064B270`.
///
/// # Safety
/// `this` must point to writable object storage and the NW4R/allocator helpers
/// must be initialised.
///
/// # Confidence
/// high - the vtable, the pool arguments and every call are literal.
pub unsafe fn fn_80770fd0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_6FA0));
    abi_call1!(0x8006_9020, this + 0x188);
    platform::write_u32(this + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, this + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        this + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    this
}
