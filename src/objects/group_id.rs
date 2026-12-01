//! `daGroupID_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates and constructs the `0x398`-byte object with vtable `0x807E_F664`.
///
/// Requests `0x398` bytes from `0x8016_28C0`, runs the shared base constructor
/// `0x80064110` on the new object, then overwrites its `+0x60` class vtable.
///
/// # Original
/// - Ghidra: `FUN_8068f0d0` at `0x8068_F0D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8068f0d0_FUN_8068f0d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x398` bytes through `0x8016_28C0`, runs `0x80064110(object)` and
/// writes the class vtable at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the `li r3,0x398` size, the `bl 0x80064110` with `r3` still holding
/// the allocation, and the `0x807E_F664` store are explicit. Same template as
/// [`fn_8064e5f0`]. Ghidra drops the constructor's `this` argument; the raw
/// `mr r3,r31`-free path shows `r3` is the object.
pub unsafe fn fn_8068f0d0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_F664));
    }
    object
}
