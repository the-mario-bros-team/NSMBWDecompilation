//! `daEnDokanFPakkunDown_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode};

/// Module data at `0x80B4_338C`.
const VTABLE_80B4338C: u32 = 0x80B4_338C;
/// Module data at `0x8035_8084`.
const STATE_80358084: u32 = 0x8035_8084;


/// Allocates and constructs the bucket's closing `0x760`-byte actor.
///
/// Shortest constructor shape in the module: `0x801628C0(0x760)`, the base
/// constructor `0x800281C0`, then the class vtable `0x80B4338C` at `+0x60`.
/// Ghidra prints no argument for the base constructor even though it builds the
/// same actor.
///
/// # Original
/// - Ghidra: `FUN_80a4cba0` at `0x80A4CBA0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4cba0_FUN_80a4cba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x760` bytes and installs one vtable.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// medium - the size and the vtable store are literal; the base constructor's
/// receiver is only implicit in `r3`.
pub unsafe fn da_en_dokan_f_pakkun_down_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x760) as usize;
    if actor != 0 {
        // inferred: 0x800281C0 receives the new actor in r3 with no printed
        // argument.
        call1(DA_EN_DFPAKKUN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B4338C));
    }
    actor
}

/// Deleting destructor of the first state skeleton of this run.
///
/// The same guard/teardown shape as [`crowber_state_dtor_80a4c7e0`]: the descriptor is cleared
/// through `0x8015F800(object, 0)` and, when the mode is positive, its storage
/// is released through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a4d590` at `0x80A4D590` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4d590_FUN_80a4d590.c`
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
/// high - the null guard, both calls and the mode test are literal.
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_down_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the shared base-class state descriptor `0x80358084`.
///
/// The same word comes back from [`get_state_80a4e110`], `0x80A4EC90`,
/// [`get_state_80a4f940`] and `0x80A50490`, so it identifies no single class.
///
/// # Original
/// - Ghidra: `FUN_80a4d5f0` at `0x80A4D5F0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4d5f0_FUN_80a4d5f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358084`, the same word on every call.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a4d5f0() -> u32 {
    STATE_80358084
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Five unrolled steps, each invoking the `+0xC` slot of the owner found at
/// `object + 0x30`, then a recursive call on the fifth owner. Same algorithm
/// as [`s_f_state_virtual_id_da_en_crow_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a4d6e0` at `0x80A4D6E0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4d6e0_FUN_80a4d6e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the result of the
/// recursive walk.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the `+0xC` slot's
/// argument is inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_down_super_id(object: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80A4_D6E0u32), || s_f_state_virtual_id_da_en_dokan_f_pakkun_down_super_id(current))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// Same trim-then-compare shape as [`s_f_state_id_da_en_crow_is_same_name`]: `0x802E1C40` finds the
/// `0x3A` (`:`) in each string and `0x802E1AB4` compares the two tails.
///
/// # Original
/// - Ghidra: `FUN_80a4d7c0` at `0x80A4D7C0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4d7c0_FUN_80a4d7c0.c`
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
/// medium - the shape is literal; the two `main.dol` callees are named only by
/// their role.
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_down_is_same_name(object: usize, name: usize) -> bool {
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

/// First argument-swapping forwarder of the first skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4d880` at `0x80A4D880` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4d880_FUN_80a4d880.c`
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
/// low - the reshuffle is literal; neither the target's role nor the words'
/// roles are established.
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_down_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, byte-identical to [`s_f_state_id_da_en_dokan_f_pakkun_down_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a4d8b0` at `0x80A4D8B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4d8b0_FUN_80a4d8b0.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_dokan_f_pakkun_down_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_down_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
