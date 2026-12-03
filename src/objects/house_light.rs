//! `daHouseLight_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Releases the `+0x3D0` accessor, `+0x3F0` model and `+0x430` clip holder.
///
/// # Original
/// - Ghidra: `FUN_8072D8F0` at `0x8072D8F0` (128 bytes)
/// - Extent: `0x8072D8F0..0x8072D970` (128 bytes), closing `blr` at `0x8072D96C`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072d8f0_FUN_8072d8f0.c`
///
/// # Arguments
/// * `object` - actor whose three holders are released.
/// * `free` - when positive, returns the block to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the clip holder, the model and the accessor, runs the base
/// destructor, and optionally frees the block.
///
/// # Safety
/// `object` must be live and its holders valid.
///
/// # Confidence
/// high - the three releases, the guard and the free are literal.
pub unsafe fn fn_8072d8f0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_76A0, object + 0x430, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, object + 0x3F0, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, object + 0x3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}


/// Registers the single `daHouseLight_c` state.
///
/// The state is `StateID_Wait...`; the descriptor is `0x80830998`, the nine
/// parameter words start at `0x8080CAF8`, and the state vtable is
/// `0x8080CB3C`.
///
/// # Original
/// `FUN_8072D970`, `0x8072D970`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072d970_FUN_8072d970.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one state descriptor and links its node at `0x80830988`.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - the name, descriptor, parameter block and vtable are explicit.
pub unsafe fn fn_8072d970() {
    register_state_desc(
        crate::platform::rel(0x8083_0998),
        crate::platform::rel(0x8080_CB1C),
        crate::platform::rel(0x8080_CB3C),
        crate::platform::rel(0x8080_CAF8),
        crate::platform::rel(0x8072_DA80),
        crate::platform::rel(0x8083_0988),
    );
}

/// Destroys one registered `daHouseLight_c` state object.
///
/// # Original
/// `FUN_8072DA80`, `0x8072DA80`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072da80_FUN_8072da80.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn fn_8072da80(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8072dba0` at `0x8072DBA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dba0_FUN_8072dba0.c`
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
/// - Ghidra: `FUN_8072dba0` at `0x8072DBA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dba0_FUN_8072dba0.c`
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
pub unsafe fn fn_8072dba0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8072dbd0` at `0x8072DBD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dbd0_FUN_8072dbd0.c`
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
/// - Ghidra: `FUN_8072dbd0` at `0x8072DBD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dbd0_FUN_8072dbd0.c`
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
pub unsafe fn fn_8072dbd0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
