//! `daWmBossMorton_c`: Morton's actor on the world map, 2 functions.
//!
//! The first function spawns profile 651 (`0x28b`) and the second destroys the
//! object through the shared base, [`super::boss_base`], which holds all of the
//! class's fields.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Releases class `651` (`0x28b`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078bc10` at `0x8078BC10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078bc10_FUN_8078bc10.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn release_actor_class_651_8078bc10(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 651, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 651, this, arg, 0, 0)
    }
}

/// Releases a destroyed object of the same class as [`da_wm_boss_larry_dtor`].
///
/// Byte-identical to [`da_wm_boss_larry_dtor`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078bc80` at `0x8078BC80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078bc80_FUN_8078bc80.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`da_wm_boss_base_dtor`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`da_wm_boss_larry_dtor`].
pub unsafe fn da_wm_boss_morton_dtor(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || da_wm_boss_base_dtor(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}
