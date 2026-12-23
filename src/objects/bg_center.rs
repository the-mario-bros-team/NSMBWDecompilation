//! `daBgCenter_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates `0x398` bytes and constructs the `BGM_anim_dummy` actor whose
/// vtable is `0x807E483C`.
///
/// # Original
/// `FUN_8064E5F0`, `0x8064E5F0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064e5f0_FUN_8064e5f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0` and `0x80064110`; writes `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - allocation and both stores are explicit; the class name is
/// `// inferred:` from the adjacent `BGM_anim_dummy` loader.
pub unsafe fn class_init_8064e5f0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_483C));
    }
    object
}

/// Resets the object, then releases it with the small allocator.
///
/// # Original
/// - Ghidra: `FUN_8064e6c0` at `0x8064E6C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e6c0_FUN_8064e6c0.c`
///
/// # Arguments
/// * `this` - object to destroy.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x800642B0(this, 0)` (a reset) and, when `free > 0`, the `0x80162920`
/// release - a different allocator from `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object owned by the `0x80162920` allocator.
///
/// # Confidence
/// high - the comma-expression guard, the reset and the release are literal.
pub unsafe fn destruct_and_fbase_delete_when_flagged_8064e6c0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8006_42B0, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}
