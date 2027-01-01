//! `daEnDokanPakkunDown_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DaEnDokanPakkunDown};

/// Module data at `0x8035_8084`.
const STATE_80358084: u32 = 0x8035_8084;
/// Module data at `0x8030_3F48`.
const VTABLE_80303F48: u32 = 0x8030_3F48;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8030_4228`.
const VTABLE_80304228: u32 = 0x8030_4228;
/// Module data at `0x80B4_4264`.
const VTABLE_80B44264: u32 = 0x80B4_4264;


/// Deleting destructor of the first `0x80A50000`-bucket state skeleton.
///
/// Same guard/teardown shape as [`crowber_state_dtor_80a4c7e0`]: the object is cleared through
/// `0x8015F800(object, 0)` and, when the mode is positive, its storage is
/// released through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a50430` at `0x80A50430` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a50430_FUN_80a50430.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_dokan_pakkun_down_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the fixed state descriptor `0x80358084`.
///
/// The same pointer comes back from [`get_state_80a50f90`], [`get_state_80a52690`] and the
/// unrelated `0x80AC0350`, so it is a shared base-class record and does not
/// name this class.
///
/// # Original
/// - Ghidra: `FUN_80a50490` at `0x80A50490` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a50490_FUN_80a50490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358084`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a50490() -> u32 {
    STATE_80358084
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Five unrolled steps, each invoking the `+0xC` slot of the owner found at
/// `object + 0x30`, then a recursive call on the fifth owner. This is the same
/// algorithm as [`s_f_state_virtual_id_da_en_crow_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a50580` at `0x80A50580` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a50580_FUN_80a50580.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_dokan_pakkun_down_super_id(object: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80A5_0580u32), || s_f_state_virtual_id_da_en_dokan_pakkun_down_super_id(current))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// Same trim-then-compare shape as [`s_f_state_id_da_en_crow_is_same_name`]: `0x802E1C40` searches for
/// `0x3A` (`:`) in each string, and the two suffixes are then compared with
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80a50660` at `0x80A50660` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a50660_FUN_80a50660.c`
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
/// Two vtable/string calls; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the two `main.dol` callees are named only by
/// their role.
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_down_is_same_name(object: usize, name: usize) -> bool {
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

/// First argument-swapping forwarder of the first `0x80A50000` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a50720` at `0x80A50720` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a50720_FUN_80a50720.c`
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
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_down_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`s_f_state_id_da_en_dokan_pakkun_down_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a50750` at `0x80A50750` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a50750_FUN_80a50750.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_dokan_pakkun_down_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_down_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Allocates and constructs the fourth `0x6E8`-byte actor of the run.
///
/// The same sequence as [`da_en_dokan_pakkun_left_c_class_init`]: `0x801628C0(0x6E8)`, the base
/// constructor `0x80094E80`, the intermediate vtable `0x80303F48`, the render
/// block at `+0x524` (`0x80069020`), the cleared `+0x540`, the owner at
/// `+0x544` (`0x80169CD0`), the animation holder at `+0x584` (`0x80168D10`,
/// vtable replaced by `0x80B330E0`), the `+0x600` block (`0x8008C200`) and the
/// `+0x6D8` sub-object (`0x80304228`, back-pointer at `+0x6DC`). Only the class
/// vtable differs: `0x80B44264` instead of `0x80B4463C`.
///
/// # Original
/// - Ghidra: `FUN_80a4fc30` at `0x80A4FC30` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4fc30_FUN_80a4fc30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x6E8` bytes, initialises four holders and installs two vtables.
///
/// # Safety
/// The allocator and every holder constructor must be callable.
///
/// # Confidence
/// medium - the size, all stores and the call order are literal; the base
/// constructor's receiver is only implicit in `r3`.
pub unsafe fn da_en_dokan_pakkun_down_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6E8) as usize;
    let piranha = DaEnDokanPakkunDown::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, VTABLE_80303F48);
        call1(D_HEAP_ALLOCATOR_CT, piranha.heap_allocator_addr());
        piranha.set_res_file(0);
        call1(MDL_CT, piranha.model_addr());
        call1(FANM_CT, piranha.anm_chr_addr());
        platform::write_u32(piranha.anm_chr_addr() as usize, crate::platform::rel(VTABLE_80B330E0));
        call1(D_CC_CT, piranha.unk_600_addr());
        piranha.set_unk_6d8(VTABLE_80304228);
        piranha.set_unk_6dc(actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B44264));
    }
    actor
}
