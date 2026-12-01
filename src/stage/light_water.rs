//! `daLightWater_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Dispatches virtual slot `+0x14` on the two embedded objects `+0x430` and
/// `+0x45C`.
///
/// # Original
/// - Ghidra: `FUN_8073b240` at `0x8073_B240` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b240_FUN_8073b240.c`
///
/// # Arguments
/// * `this` - object with interface sub-objects at `+0x430` and `+0x45C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `*(*(this+0x430) + 0x14)(this+0x430)` and the same for `+0x45C`.
///
/// # Safety
/// Both embedded vtables must contain a valid `+0x14` slot.
///
/// # Confidence
/// high - the two `lwz r12,0x430/0x45C` + `lwz r12,0x14` dispatches and their
/// receiver-adjusted `addi` arguments are literal.
pub unsafe fn fn_8073b240(this: usize) {
    vmethod0(this + 0x430, 0x14);
    vmethod0(this + 0x45C, 0x14);
}


/// Runs the generic name/state destructor and optionally releases the object.
///
/// # Original
/// - Ghidra: `FUN_8073b440` at `0x8073_B440` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b440_FUN_8073b440.c`
///
/// # Arguments
/// * `this` - object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` for any non-null object and `0x802B9280(this)`
/// when `free > 0`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the null test, the `free > 0` guard (`cmpi cr0,r31,0` + `bge` over the
/// release call) and both calls are explicit.
pub unsafe fn fn_8073b440(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Destroys an object with five inline sub-objects and optionally frees it.
///
/// Tears down the two `0x8016A780` blocks at `+0x488` and `+0x3D0`, the
/// `0x80165E70` block at `+0x45C`, the `0x801676A0` block at `+0x430`, and the
/// `0x80169D20` block at `+0x3F0`, all with `-1`; then runs the base destructor
/// `0x800671B0(object, 0)` and, for `free > 0`, `0x80162920(object)`.
///
/// # Original
/// - Ghidra: `FUN_8073b290` at `0x8073B290` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8073b290_FUN_8073b290.c`
///
/// # Arguments
/// * `object` - zero or a live instance of this class.
/// * `free` - deleting-destructor flag; only a positive value frees.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Runs five sub-object destructors, the base destructor, and possibly the
/// allocator release.
///
/// # Safety
/// `object` must be zero or fully constructed, and every teardown helper must
/// be initialised.
///
/// # Confidence
/// high - the null guard, all five sub-object offsets, the base destructor and
/// the `free > 0` test are explicit; the class name is `// unknown:`.
pub unsafe fn fn_8073b290(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_A780, object + 0x488, 0xFFFF_FFFF);
        abi_call2!(0x8016_5E70, object + 0x45C, 0xFFFF_FFFF);
        abi_call2!(0x8016_76A0, object + 0x430, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, object + 0x3F0, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, object + 0x3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073b560` at `0x8073B560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b560_FUN_8073b560.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073b560` at `0x8073B560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b560_FUN_8073b560.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8073b560(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073b590` at `0x8073B590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b590_FUN_8073b590.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073b590` at `0x8073B590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b590_FUN_8073b590.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8073b590(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
