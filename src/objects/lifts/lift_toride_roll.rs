//! `daLiftTorideRoll_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Constructs a `daLiftSpinRotationSync_c` lift helper (`0x438` bytes).
///
/// Installs class vtable `0x807FC808` at `+0x60`, initialises the motion
/// holder at `+0x3D0`, clears `+0x3EC`, and initialises the sub-object at
/// `+0x3F0` with `0x80169CD0`.
///
/// # Original
/// `FUN_806E1240`, `0x806E1240`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e1240_FUN_806e1240.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls the base constructor `0x80066FC0` (Ghidra drops its
/// `this` argument), and initialises sub-objects.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daLiftSpinRotationSync_c` state table and vtable.
pub unsafe fn fn_806e1240() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x438) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_C808));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
    }
    actor
}

/// Second `0x806511D0`-shape state destructor.
///
/// # Original
/// - Ghidra: `FUN_806e1600` at `0x806E1600` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1600_FUN_806e1600.c`
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - identical to [`fn_806e0720`] except the branch words
/// (`0x4BA7E1D9`, `0x4BBD7C49`).
pub unsafe fn fn_806e1600(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Reopens and immediately closes the loader guard around `+0x3D0`.
///
/// Calls `0x800690C0(this + 0x3D0, -1, *(0x80377C48), 0, 0x20)` and then
/// `0x800690E0(this + 0x3D0)`, the same guard pair used by the sibling
/// teardown [`fn_806e0d60`] with a different sub-object offset.
///
/// # Original
/// - Ghidra: `FUN_806e12b0` at `0x806E12B0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e12b0_FUN_806e12b0.c`
///
/// # Arguments
/// * `this` - object owning the loader guard at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens and closes the guard; reads the heap handle at `0x80377C48`.
///
/// # Safety
/// `this` must be live and `0x80377C48` must hold a valid heap handle.
///
/// # Confidence
/// high - the five argument registers (`r4 = -1`, `r5` loaded from
/// `0x80377C48`, `r6 = 0`, `r7 = 0x20`) and the follow-up `0x800690E0` call are
/// literal.
pub unsafe fn fn_806e12b0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    abi_call1!(0x8006_90E0, this + 0x3D0);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e1720` at `0x806E1720` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1720_FUN_806e1720.c`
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
/// - Ghidra: `FUN_806e1720` at `0x806E1720` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1720_FUN_806e1720.c`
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
pub unsafe fn fn_806e1720(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e1750` at `0x806E1750` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1750_FUN_806e1750.c`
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
/// - Ghidra: `FUN_806e1750` at `0x806E1750` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1750_FUN_806e1750.c`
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
pub unsafe fn fn_806e1750(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
