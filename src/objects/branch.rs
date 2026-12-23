//! `daBranch_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates and constructs a plain `0x398`-byte actor.
///
/// Same shape as [`class_init_806537e0`] with vtable `0x807E8304`.
///
/// # Original
/// - Ghidra: `FUN_806677e0` at `0x806677E0` (76 bytes)
/// - Symbol: `daBranch_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806677e0_FUN_806677e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x398` bytes through `0x801628C0`, runs the base constructor
/// `0x80064110` with the new object in `r3`, and installs the vtable
/// `0x807E8304` at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - size, base call, vtable store and the `r3` register reuse are
/// literal.
pub unsafe fn class_init_806677e0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object == 0 {
        return 0;
    }

    abi_call1!(0x8006_4110, object);
    platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_8304));

    object
}
