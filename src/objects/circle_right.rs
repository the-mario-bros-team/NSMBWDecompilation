//! `daCircleRight_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates `0x420` bytes and constructs the small effect-tracker actor.
///
/// Installs vtable `0x807EB0F4` at `+0x60`, constructs the `+0x3E8` sub-object
/// with `0x8016A740`, and installs the `0x80317860` interface at `+0x404` with
/// the `0x807C9288` value at `+0x414` and two cleared words after it.
///
/// # Original
/// - Ghidra: `FUN_80676220` at `0x80676220` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80676220_FUN_80676220.c`
///
/// # Arguments
/// None; the export prints a `void` prototype.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x420` bytes and initialises the base class, the `+0x3E8`
/// sub-object and the `+0x404` interface.
///
/// # Safety
/// The allocator, base constructor and NW4R helper must be ready.
///
/// # Confidence
/// high - the size, both vtables and every offset are literal.
pub unsafe fn fn_80676220() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x420) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_B0F4));
        abi_call1!(0x8016_A740, object + 0x3E8);
        platform::write_u32(object + 0x404, 0x8031_7860);
        platform::write_u32(object + 0x414, platform::read_u32(crate::platform::rel(0x807C_9288)));
        platform::write_u32(object + 0x418, 0);
        platform::write_u32(object + 0x41C, 0);
    }
    object
}
