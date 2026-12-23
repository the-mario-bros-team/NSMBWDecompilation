//! `daBlockCoin_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;

/// Allocates and constructs the plain `0x398`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80652760` at `0x80652760` (76 bytes)
/// - Symbol: `daBlockCoin_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652760_FUN_80652760.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x398` bytes through `0x801628C0`, runs the base constructor
/// `0x80064110`, and installs the vtable `0x807E56BC` at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - allocation size, base call and vtable store are literal; Ghidra drops
/// the base constructor's `this`, restored as `object`.
pub unsafe fn class_init_80652760() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object == 0 {
        return 0;
    }

    abi_call1!(0x8006_4110, object);
    platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_56BC));

    object
}

/// Destroys one `0x398`-byte actor and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806529C0` at `0x806529C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806529c0_FUN_806529c0.c`
///
/// # Arguments
/// * `object` - actor pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Runs the base destructor `0x800642B0` and, when `free > 0`, frees through
/// `0x80162920`.
///
/// # Safety
/// `object` must be a live actor or null.
///
/// # Confidence
/// high - the guard, the base destructor call and the signed test are literal.
pub unsafe fn destruct_and_fbase_delete_when_flagged_806529c0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_42B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}
