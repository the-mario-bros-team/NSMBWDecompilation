//! `daElasticKinokoParent_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Constructs a `daElasticKinoko_c` spring mushroom (`0x3E0` bytes).
///
/// Runs the base constructor `0x80066FC0` and installs the class vtable
/// `0x807EBBD8` at `+0x60`.
///
/// # Original
/// `FUN_80679A70`, `0x80679A70`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80679a70_FUN_80679a70.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls the base constructor.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daElasticKinoko_c` state table and the vtable neighbourhood.
pub unsafe fn fn_80679a70() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3E0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_BBD8));
    }
    actor
}

/// Releases a live effect object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80679C60` at `0x80679C60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679c60_FUN_80679c60.c`
///
/// # Arguments
/// * `object` - object to release; zero is accepted.
/// * `count` - when positive the storage is freed with `0x80162920`.
///
/// # Returns
/// The same `object`.
///
/// # Side effects
/// Calls `0x800671B0(object, 0)` and, for a positive `count`, `0x80162920`.
///
/// # Safety
/// `object` must be a live object or zero.
///
/// # Confidence
/// high - the null test, the comma operator and the count test are literal.
pub unsafe fn fn_80679c60(object: usize, count: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_71B0, object, 0);
        if count > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases a live effect object through the generic base release.
///
/// # Original
/// - Ghidra: `FUN_80679E80` at `0x80679E80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679e80_FUN_80679e80.c`
///
/// # Arguments
/// * `object` - object to release; zero is accepted.
/// * `count` - when positive the storage is freed with `0x802B9280`.
///
/// # Returns
/// The same `object`.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, for a positive `count`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or zero.
///
/// # Confidence
/// high - the body is byte-for-byte the same shape as [`fn_806760a0`].
pub unsafe fn fn_80679e80(object: usize, count: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80679fa0` at `0x80679FA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679fa0_FUN_80679fa0.c`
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
/// - Ghidra: `FUN_80679fa0` at `0x80679FA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679fa0_FUN_80679fa0.c`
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
pub unsafe fn fn_80679fa0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80679fd0` at `0x80679FD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679fd0_FUN_80679fd0.c`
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
/// - Ghidra: `FUN_80679fd0` at `0x80679FD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679fd0_FUN_80679fd0.c`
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
pub unsafe fn fn_80679fd0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
