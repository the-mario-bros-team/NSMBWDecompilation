//! `daEnDokanPakkunRight_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DaEnDokanPakkunRight};

/// Module data at `0x8030_3F48`.
const VTABLE_80303F48: u32 = 0x8030_3F48;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8030_4228`.
const VTABLE_80304228: u32 = 0x8030_4228;
/// Module data at `0x80B4_4A14`.
const VTABLE_80B44A14: u32 = 0x80B4_4A14;
/// Module data at `0x8035_8084`.
const STATE_80358084: u32 = 0x8035_8084;


/// Allocates and constructs the second `0x6E8`-byte actor of the bucket.
///
/// Byte-identical to [`da_en_dokan_pakkun_left_c_class_init`] except for the final class vtable, which
/// is `0x80B44A14` here.
///
/// # Original
/// - Ghidra: `FUN_80a51280` at `0x80A51280` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51280_FUN_80a51280.c`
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
/// medium - the size and stores are literal; the base constructor's receiver
/// is implicit in `r3`.
pub unsafe fn da_en_dokan_pakkun_right_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6E8) as usize;
    let piranha = DaEnDokanPakkunRight::at(actor as usize);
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
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B44A14));
    }
    actor
}

/// Deleting destructor of the third `0x6E8`-byte descriptor skeleton.
///
/// Byte-identical to [`s_f_state_virtual_id_da_en_dokan_pakkun_down_destruct`]: `0x8015F800(state, 0)` clears the object
/// and a positive `mode` also releases the storage through `0x802B9280`. Only
/// the class vtable of the object it destroys differs.
///
/// # Original
/// - Ghidra: `FUN_80a51a30` at `0x80A51A30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51a30_FUN_80a51a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Clears the object and may release its storage.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, both calls and the mode test are literal.
pub unsafe fn s_f_state_virtual_id_da_en_dokan_pakkun_right_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the shared state descriptor `0x80358084`.
///
/// The same pointer comes back from [`get_state_80a50490`], [`get_state_80a50f90`] and
/// [`get_state_80a52690`], so it names no individual class.
///
/// # Original
/// - Ghidra: `FUN_80a51a90` at `0x80A51A90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51a90_FUN_80a51a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358084`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a51a90() -> u32 {
    STATE_80358084
}

/// Walks the `+0x30` owner chain of the third descriptor skeleton.
///
/// Five unrolled steps, each invoking the `+0xC` slot of the owner found at
/// `object + 0x30`, then a recursive call on the fifth owner. Same algorithm as
/// [`s_f_state_virtual_id_da_en_dokan_pakkun_down_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a51b80` at `0x80A51B80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51b80_FUN_80a51b80.c`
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
/// medium - the five steps and the recursion are literal; the `+0xC` slot's
/// argument is inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_dokan_pakkun_right_super_id(object: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80A5_1B80u32), || s_f_state_virtual_id_da_en_dokan_pakkun_right_super_id(current))
}

/// Compares the skeleton object's `:`-suffixed name with a candidate name.
///
/// Same trim-then-compare shape as [`s_f_state_id_da_en_dokan_pakkun_down_is_same_name`]: `0x802E1C40` searches for
/// `0x3A` (`:`) in each string and the two suffixes are compared with
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80a51c60` at `0x80A51C60` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51c60_FUN_80a51c60.c`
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
/// medium - the shape is literal; the two `main.dol` callees are named by role.
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_right_is_same_name(object: usize, name: usize) -> bool {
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
/// - Ghidra: `FUN_80a51d20` at `0x80A51D20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51d20_FUN_80a51d20.c`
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
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_right_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second forwarder of the third skeleton, identical to [`s_f_state_id_da_en_dokan_pakkun_right_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a51d50` at `0x80A51D50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51d50_FUN_80a51d50.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_dokan_pakkun_right_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_right_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
