//! `daEnDokanFPakkunRight_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DBaseActor};

/// Module data at `0x80B4_3AFC`.
const VTABLE_80B43AFC: u32 = 0x80B4_3AFC;


/// Allocates and constructs the second `0x760`-byte actor of this run.
///
/// Same three steps as [`da_en_dokan_f_pakkun_left_c_class_init`]; the class vtable is `0x80B43AFC`.
///
/// # Original
/// - Ghidra: `FUN_80a4e400` at `0x80A4E400` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4e400_FUN_80a4e400.c`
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
pub unsafe fn da_en_dokan_f_pakkun_right_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x760) as usize;
    if actor != 0 {
        // inferred: 0x800281C0 receives the new actor in r3 with no printed
        // argument.
        call1(DA_EN_DFPAKKUN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B43AFC));
    }
    actor
}

/// Tests whether the actor is **not** at the position returned by `0x800962A0`.
///
/// The helper receives the actor and the three-float point at `+0xAC`, and the
/// caller inverts its answer with an exclusive-or against `1`. It is now
/// translated as [`crate::game::stage::probe_second_float_is_negative`], whose second output float
/// test this body inverts; the first register is not read by the helper, so the
/// two-argument shape is kept.
///
/// # Original
/// - Ghidra: `FUN_80a4ea00` at `0x80A4EA00` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ea00_FUN_80a4ea00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor whose `+0xAC` point is passed to the helper.
///
/// # Returns
/// `1` when `0x800962A0` returned `0`, otherwise `0`.
///
/// # Side effects
/// Whatever `0x800962A0` does; nothing local.
///
/// # Safety
/// `this` must be a live actor and the point at `+0xAC` readable for 8 bytes.
///
/// # Confidence
/// high - the call, the point and the `^ 1` are literal, and the helper's role is
/// now read from its own translated body.
pub unsafe fn da_en_dokan_f_pakkun_right_finalize_state(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    u32::from(platform::in_frame(0x8009_62A0u32, || crate::game::stage::probe_second_float_is_negative(
        this as u32,
        body.pos().addr as usize,
    ))) ^ 1
}

/// Deleting destructor of the third state skeleton of this run.
///
/// Byte-identical to [`s_f_state_virtual_id_da_en_dokan_f_pakkun_down_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a4ec30` at `0x80A4EC30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ec30_FUN_80a4ec30.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_right_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Third copy of the `+0x30` owner-chain walker.
///
/// # Original
/// - Ghidra: `FUN_80a4ed80` at `0x80A4ED80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ed80_FUN_80a4ed80.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_right_super_id(object: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80A4_ED80u32), || s_f_state_virtual_id_da_en_dokan_f_pakkun_right_super_id(current))
}

/// Third copy of the `:`-suffix name predicate.
///
/// # Original
/// - Ghidra: `FUN_80a4ee60` at `0x80A4EE60` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ee60_FUN_80a4ee60.c`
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
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_right_is_same_name(object: usize, name: usize) -> bool {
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

/// First argument-swapping forwarder of the third skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4ef20` at `0x80A4EF20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ef20_FUN_80a4ef20.c`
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
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_right_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder of the third skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4ef50` at `0x80A4EF50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ef50_FUN_80a4ef50.c`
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
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_right_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Returns the shared descriptor word `0x80358084`.
///
/// # Original
/// - Ghidra: `FUN_80a4ec90` at `0x80A4EC90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ec90_FUN_80a4ec90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80358084`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - `lis`/`addi`/`blr` and the returned word are literal, and the Ghidra
/// export prints the same value.
pub unsafe fn return_data_80358084_80a4ec90() -> u32 {
    0x8035_8084
}
