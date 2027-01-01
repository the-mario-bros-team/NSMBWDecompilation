//! `daEnDokanFPakkunLeft_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode};

/// Module data at `0x80B4_3744`.
const VTABLE_80B43744: u32 = 0x80B4_3744;
/// Module data at `0x8035_8084`.
const STATE_80358084: u32 = 0x8035_8084;


/// Allocates and constructs the first `0x760`-byte actor of this run.
///
/// `0x801628C0(0x760)`, the base constructor `0x800281C0`, then the class
/// vtable `0x80B43744` at `+0x60`. Folded to the shape already described for
/// [`da_en_dokan_f_pakkun_down_c_class_init`].
///
/// # Original
/// - Ghidra: `FUN_80a4d8e0` at `0x80A4D8E0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4d8e0_FUN_80a4d8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x760` bytes and installs one vtable.
///
/// # Safety
/// The allocator and the base constructor must be callable.
///
/// # Confidence
/// medium - the size and the vtable store are literal; the base constructor's
/// receiver is only implicit in `r3`.
pub unsafe fn da_en_dokan_f_pakkun_left_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x760) as usize;
    if actor != 0 {
        // inferred: 0x800281C0 receives the new actor in r3 with no printed
        // argument.
        call1(DA_EN_DFPAKKUN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B43744));
    }
    actor
}

/// Deleting destructor of the second state skeleton of this run.
///
/// Byte-identical to [`s_f_state_virtual_id_da_en_dokan_f_pakkun_down_destruct`]; only the class vtable of the object it
/// destroys differs.
///
/// # Original
/// - Ghidra: `FUN_80a4e0b0` at `0x80A4E0B0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4e0b0_FUN_80a4e0b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_left_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second copy of the shared base-class descriptor producer.
///
/// # Original
/// - Ghidra: `FUN_80a4e110` at `0x80A4E110` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4e110_FUN_80a4e110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358084`, the same word as [`get_state_80a4d5f0`].
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a4e110() -> u32 {
    STATE_80358084
}

/// Second copy of the `+0x30` owner-chain walker.
///
/// # Original
/// - Ghidra: `FUN_80a4e200` at `0x80A4E200` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4e200_FUN_80a4e200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the recursive result.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - identical to [`s_f_state_virtual_id_da_en_dokan_f_pakkun_down_super_id`]; the `+0xC` argument is inferred.
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_left_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3 with no printed
        // argument.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A4_E200u32), || s_f_state_virtual_id_da_en_dokan_f_pakkun_left_super_id(current))
}

/// Second copy of the `:`-suffix name predicate.
///
/// # Original
/// - Ghidra: `FUN_80a4e2e0` at `0x80A4E2E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4e2e0_FUN_80a4e2e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One vtable call and two string calls; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_dokan_f_pakkun_down_is_same_name`].
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_left_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(STRRCHR, own as u32, 0x3A);

    call2(STRCMP, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the second skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4e3a0` at `0x80A4E3A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4e3a0_FUN_80a4e3a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_dokan_f_pakkun_down_execute_state`].
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_left_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder of the second skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4e3d0` at `0x80A4E3D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4e3d0_FUN_80a4e3d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_dokan_f_pakkun_down_execute_state`].
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_left_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
