//! Module: daEnJimenPakkun_c, the Jimen Pakkun enemy (Piranha-style plant that spits a three-layer fire).
//! Main class: daEnJimenPakkun_c, built on dEn_c (own fields start at 0x524).
//! Constructor: da_en_jimen_pakkun_c_class_init allocates the actor and sets up its sub-objects.
//! Fire: jimen_pakkun_call_80078470_for_positive_fire_kind_counts_80a90c20 is the only gameplay routine; it reads fire_kind, fire_x and fire_y.
//! States: the state-ID helpers (is_same_name, execute_state, finalize_state) and the release callbacks are shared with the state vtables.
//! Start reading at jimen_pakkun_call_80078470_for_positive_fire_kind_counts_80a90c20, then the constructor.

#![allow(unused_imports)]

use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnJimenPakkun};
use super::common_ag::*;
use crate::platform::rel;


/// Allocates the actor block, runs the base enemy constructor, and sets up the heap, model, anim,
/// alloc and cc sub-objects before storing the final class vtable. Returns the new actor, or 0 if
/// the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a90b40` at `0x80A90B40` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90b40_FUN_80a90b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x778` bytes and runs every embedded constructor.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the size, vtable and every call are explicit.
pub unsafe fn da_en_jimen_pakkun_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x778) as usize;
    let pakkun = DaEnJimenPakkun::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, VT_8030448C as u32);
        call1(D_HEAP_ALLOCATOR_CT, pakkun.heap_addr());
        platform::write_u32(actor + 0x540, 0);
        call1(MDL_CT, pakkun.model_addr());
        call1(FANM_CT, pakkun.anim_addr());
        platform::write_u32(pakkun.anim_addr() as usize, rel(DAT_80B330E0) as u32);
        pakkun.set_unk_5bc(VT_803295D8 as u32);
        pakkun.set_unk_5c0(0);
        pakkun.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, pakkun.alloc_addr());
        pakkun.set_unk_5bc(VT_80329518 as u32);
        pakkun.set_unk_5e4(0);
        call1(D_CC_CT, pakkun.cc_addr());
        call1(D_CC_CT, pakkun.cc_slot_addr());
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(VT_80B504F8) as u32);
    }
    actor
}

/// Spawns the fire effect for the actor's fire_kind: up to three layers, each with its own count,
/// all emitted at fire_x and fire_y.
///
/// # Original
/// - Ghidra: `FUN_80a90c20` at `0x80A90C20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90c20_FUN_80a90c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor whose position is the effect origin.
///
/// # Side effects
/// Emits up to three effect requests; reads the module table only.
///
/// # Safety
/// The effect manager at `0x80429DD0` must be initialised.
///
/// # Confidence
/// medium - the three layer calls are explicit, but the layer meaning of
/// `0x80078470` is inferred from the call shape because it has no export.
pub unsafe fn jimen_pakkun_call_80078470_for_positive_fire_kind_counts_80a90c20(actor: usize) {
    let pakkun = DaEnJimenPakkun::at(actor);
    let record = pakkun.fire_kind() as usize * 0xC;
    let count0 = platform::read_u32(rel(DAT_80B2E9C0) + record);
    let count1 = platform::read_u32(rel(DAT_80B2E9C0) + record + 4);
    let count2 = platform::read_u32(rel(DAT_80B2E9C0) + record + 8);

    let x = pakkun.fire_x() as f64;
    let y = pakkun.fire_y() as f64;
    let manager = platform::read_u32(0x8042_9DD0);

    if (count0 as i32) > 0 {
        call5_f64x2(FN_80078470, x, y, manager, 0, count0 & 0xFF);
    }
    if (count1 as i32) > 0 {
        call5_f64x2(FN_80078470, x, y, manager, 1, count1 & 0xFF);
    }
    if (count2 as i32) > 0 {
        call5_f64x2(FN_80078470, x, y, manager, 2, count2 & 0xFF);
    }
}

/// Releases the given state record when it is non-zero, and runs the second release callback too
/// when the mode is positive. Returns the state.
///
/// # Original
/// - Ghidra: `FUN_80a91280` at `0x80A91280` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91280_FUN_80a91280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - `fState` record.
/// * `mode` - positive values request the second engine callback.
///
/// # Returns
/// The same state pointer.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_jimen_f_pakkun_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_jimen_pakkun_destruct(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(S_STATE_ID_DT, state, 0);
        if mode > 0 {
            call1(DL, state);
        }
    }
    state
}

/// Same behaviour as the destruct callback above: releases the given state record when non-zero,
/// runs the second release callback for positive mode, and returns the state.
///
/// # Original
/// - Ghidra: `FUN_80a912e0` at `0x80A912E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a912e0_FUN_80a912e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - `fState` record.
/// * `mode` - positive values request the second engine callback.
///
/// # Returns
/// The same state pointer.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_jimen_f_pakkun_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_jimen_pakkun_destruct_80a912e0(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(S_STATE_ID_DT, state, 0);
        if mode > 0 {
            call1(DL, state);
        }
    }
    state
}

/// Returns a fixed data table used by the enemy's state setup.
///
/// # Original
/// - Ghidra: `FUN_80a91340` at `0x80A91340` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91340_FUN_80a91340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x803534AC`, a `main.dol` data table.
///
/// # Side effects
/// None.
///
/// # Safety
/// Always safe: no memory is touched.
///
/// # Confidence
/// high - one literal return.
pub unsafe fn return_data_803534ac_80a91340() -> usize {
    0x8035_34AC
}

/// Returns a second fixed data table used by the enemy.
///
/// # Original
/// - Ghidra: `FUN_80a91350` at `0x80A91350` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91350_FUN_80a91350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x8035346C`, a `main.dol` data table.
///
/// # Side effects
/// None.
///
/// # Safety
/// Always safe: no memory is touched.
///
/// # Confidence
/// high - one literal return.
pub unsafe fn return_data_8035346c_80a91350() -> usize {
    0x8035_346C
}

/// Walks up to five parent links from the given node and returns the first node whose parent passes
/// the parent's query. If none passes, it continues the walk from the fifth parent.
///
/// # Original
/// - Ghidra: `FUN_80a91440` at `0x80A91440` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91440_FUN_80a91440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None; the query is read-only.
///
/// # Safety
/// The `+0x30` chain and every vtable must be live.
///
/// # Confidence
/// high - the five unrolled tests and the recursion tail are explicit.
pub unsafe fn jimen_pakkun_find_chain_node_with_passing_child_80a91440(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let parent = ChainNode::at(current).child() as usize;
        if call1(
            vmethod(parent, 0, 0xC),
            parent as u32,
        ) != 0
        {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
    }
    platform::in_frame(rel(0x80A9_1440u32), || jimen_pakkun_find_chain_node_with_passing_child_80a91440(current))
}

/// Returns true when the object's own class name and the requested name match after their colon
/// separators.
///
/// # Original
/// - Ghidra: `FUN_80a91520` at `0x80A91520` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91520_FUN_80a91520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object whose `vtable+0x20` returns its name.
/// * `name` - requested name.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both strings and the object's vtable must be valid.
///
/// # Confidence
/// high - the two string helpers and the compare are explicit.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_is_same_name(this: usize, name: usize) -> bool {
    let colon = call2(STRRCHR, name as u32, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };
    let own = call1(vmethod(this, 0, 0x20), this as u32) as usize;
    let own_colon = call2(STRRCHR, own as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, tail as u32) == 0
}

/// Forwards the execute entry of the given state, with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_80a915e0` at `0x80A915E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a915e0_FUN_80a915e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards the finalize entry of the given state, with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_80a91610` at `0x80A91610` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91610_FUN_80a91610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
