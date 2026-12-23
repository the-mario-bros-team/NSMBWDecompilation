//! `daWmBossIggy_c`: Iggy's actor on the world map, 2 functions.
//!
//! The first function spawns profile 649 (`0x289`) and the second destroys the
//! object through the shared base, [`super::boss_base`], which holds all of the
//! class's fields.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Releases class `649` (`0x289`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078a3a0` at `0x8078A3A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a3a0_FUN_8078a3a0.c`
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
pub unsafe fn release_actor_class_649_8078a3a0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 649, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 649, this, arg, 0, 0)
    }
}

/// Destroys the broom class, then frees it when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_8078A410` at `0x8078A410` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a410_FUN_8078a410.c`
///
/// # Arguments
/// - `object`: broom object; null is allowed.
/// - `free`: when `> 0`, the storage is released with `0x80162920`.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`da_wm_boss_base_dtor`]`(object, 0)` and conditionally `0x80162920(object)`.
///
/// # Safety
/// `object` must be null or a live broom instance; `da_wm_boss_base_dtor` requires the
/// same class layout.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn da_wm_boss_iggy_dtor(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || da_wm_boss_base_dtor(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}
