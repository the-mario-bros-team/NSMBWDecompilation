//! `daFlagOn_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates and constructs the `0x3F8`-byte effect actor with vtable `0x807EC830`.
///
/// The three sibling factories at `0x8067D540`, `0x8067D590` and `0x8067D5E0`
/// are byte-identical copies of this body.
///
/// # Original
/// - Ghidra: `FUN_8067D4F0` at `0x8067D4F0` (76 bytes)
/// - Symbol: `daFlagOn_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067d4f0_FUN_8067d4f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x3F8` bytes, runs the shared base constructor `0x80066FC0`, and
/// writes `0x807EC830` to `+0x60`.
///
/// # Safety
/// The allocator and `0x80066FC0` must be initialised.
///
/// # Confidence
/// high - the size `0x3F8`, the vtable `0x807F0000 - 0x37D0` and the null test
/// are literal.
pub unsafe fn class_init_8067d4f0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3F8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0; the allocator
        // result is still in `r3`, so the constructor receives `object`.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_C830));
    }
    object
}
