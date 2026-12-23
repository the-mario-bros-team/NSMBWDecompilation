//! `daWakiSearchMagKiller_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use crate::game::layouts::{DBase};

/// Class vtable installed at +0x60 by da_waki_search_mag_killer_c_class_init.
const CLASS_VT: usize = 0x8081_1A70;

/// Allocates and constructs a member of the `0x3D8`-byte family.
///
/// Requests `0x3D8` bytes, runs `0x80066FC0` and installs vtable `0x80811A70`
/// at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8074d1c0` at `0x8074D1C0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d1c0_FUN_8074d1c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when allocation fails.
///
/// # Side effects
/// Allocates memory; calls `0x80066FC0`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - size, vtable and the null guard are explicit.
pub unsafe fn da_waki_search_mag_killer_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3D8) as usize;
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        object_fbase.set_unk_60(crate::platform::rel(CLASS_VT as u32));
    }
    object
}

/// Twin of [`s_f_state_virtual_id_da_waki_parabom_destruct`] (separate REL entry).
///
/// # Original
/// - Ghidra: `FUN_8074d520` at `0x8074D520` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d520_FUN_8074d520.c`
///
/// # Arguments
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Safety
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Confidence
/// high - same instruction sequence as [`s_f_state_virtual_id_da_waki_parabom_destruct`] with only the branch
/// displacements differing.
pub unsafe fn s_f_state_virtual_id_da_waki_search_mag_killer_destruct(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8074d640` at `0x8074D640` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d640_FUN_8074d640.c`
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
/// - Ghidra: `FUN_8074d640` at `0x8074D640` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d640_FUN_8074d640.c`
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
pub unsafe fn s_f_state_id_da_waki_search_mag_killer_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074d670` at `0x8074D670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d670_FUN_8074d670.c`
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
/// - Ghidra: `FUN_8074d670` at `0x8074D670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d670_FUN_8074d670.c`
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
pub unsafe fn s_f_state_id_da_waki_search_mag_killer_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
