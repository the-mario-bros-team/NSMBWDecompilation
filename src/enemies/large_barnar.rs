//! daEnLargeBarnar_c: the large Barnar enemy actor (unit large_barnar, file d_enemiesNP), 0xBE8 bytes, built on dEn_c.
//! Its own fields start at 0x524: a heap allocator, two model and texture-SRT holder blocks, a background counter and four effect sub-objects.
//! The one state function in this unit is the fire-state entry (da_en_large_barnar_initialize_state_fire), which arms the animation holder and sets the fire timer.
//! The state objects (destruct, is-same-name, execute and finalize) belong to the state table, not to the actor.
//! Start at da_en_large_barnar_c_class_init for the layout and at da_en_large_barnar_destruct for teardown.

#![allow(unused_imports)]

use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnLargeBarnar};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = DAT_80B2FDE0;


/// Fire-state entry: sets the animation holder's frame to zero, sets the fire timer to ninety
/// frames and moves the actor to state one.
///
/// # Original
/// - Ghidra: `FUN_80ab6f30` at `0x80AB6F30` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6f30_FUN_80ab6f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xBE8`-byte actor whose holder is at `+0x5F8`.
///
/// # Side effects
/// Calls `0x80167B20(0.0, actor + 0x5F8, 0)`, writes `u16 0x5A` at `+0x994`
/// and word `1` at `+0x360`.
///
/// # Safety
/// `actor` and its holder must be valid.
///
/// # Confidence
/// high - the constant, the three-argument call and both stores are literal.
pub unsafe fn da_en_large_barnar_initialize_state_fire(actor: usize) {
    let barnar = DaEnLargeBarnar::at(actor);
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        ro_f32(F_0) as f64,
        barnar.tex_srt_b_addr(),
        0,
    );
    barnar.set_fire_timer(0x5A);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}


/// Allocates the actor and constructs its base and every holder block (heap, models, texture SRT,
/// allocators, background counter and the four effects), then sets its final vtable; returns the
/// actor, or zero if the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ab6bd0` at `0x80AB6BD0` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6bd0_FUN_80ab6bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The `mr r3,r28` before the
///   epilogue is the return of the freshly allocated actor.
///
/// # Returns
/// The constructed `0xBE8`-byte actor (`r3` at the epilogue), or `0` when the
/// allocation fails.
///
/// # Side effects
/// Runs the base constructors, installs vtable `0x80B33F5C`, initialises four
/// holder sub-objects (`+0x544`, `+0x5B4`, `+0x744`, `+0x86C`, `+0x998`,
/// `+0xAC0`), then installs the final vtable `0x80B55AB0`.
///
/// # Safety
/// The allocator, base constructor and registration helpers must be callable;
/// the returned object is heap memory.
///
/// # Confidence
/// high - all sizes, vtables, offsets and store values are literal. The
/// export prints `0x80094E80()` without an argument; the receiver is the
/// allocation in `r3`, as in every other constructor in this file.
pub unsafe fn da_en_large_barnar_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x0BE8) as usize;
    let barnar = DaEnLargeBarnar::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(0x80B3_3F5C));
        call1(D_HEAP_ALLOCATOR_CT, barnar.heap_addr());
        barnar.set_unk_540(0);

        call1(MDL_CT, barnar.model_a_addr());
        barnar.set_unk_584(0);
        platform::write_u32(barnar.tex_srt_a_addr() as usize, 0x8032_95D8);
        barnar.set_unk_58c(0);
        barnar.set_unk_590(0);
        call1(M_ALLOCATOR_CT, barnar.alloc_a_addr());
        platform::write_u32(barnar.tex_srt_a_addr() as usize, 0x8032_9578);
        barnar.set_unk_5b0(0);

        call1(MDL_CT, barnar.model_b_addr());
        barnar.set_unk_5f4(0);
        platform::write_u32(barnar.tex_srt_b_addr() as usize, 0x8032_95D8);
        barnar.set_unk_5fc(0);
        barnar.set_unk_600(0);
        call1(M_ALLOCATOR_CT, barnar.alloc_b_addr());
        platform::write_u32(barnar.tex_srt_b_addr() as usize, 0x8032_9578);
        barnar.set_unk_620(0);

        call1(D_BG_CTR_CT, barnar.bg_ctr().addr);
        call1(EFFECT_CT, barnar.effect_a_addr());
        platform::write_u32(barnar.effect_a_addr() as usize, 0x8032_9958);
        platform::write_u32(base + 0x858, 0);
        platform::write_u32(base + 0x85C, 0);
        platform::write_u8(base + 0x860, 0);
        platform::write_u8(base + 0x861, 0);
        platform::write_u32(base + 0x864, 0);
        platform::write_u32(base + 0x868, 0);
        call1(EFFECT_CT, barnar.effect_b_addr());
        platform::write_u32(barnar.effect_b_addr() as usize, 0x8032_9958);

        platform::write_u32(base + 0x980, 0);
        platform::write_u32(base + 0x984, 0);
        platform::write_u8(base + 0x988, 0);
        platform::write_u8(base + 0x989, 0);
        platform::write_u32(base + 0x98C, 0);
        platform::write_u32(base + 0x990, 0);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(0x80B5_5AB0));

        call1(EFFECT_CT, barnar.effect_c_addr());
        platform::write_u32(barnar.effect_c_addr() as usize, 0x8032_9958);
        platform::write_u32(base + 0xAAC, 0);
        platform::write_u32(base + 0xAB0, 0);
        platform::write_u8(base + 0xAB4, 0);
        platform::write_u8(base + 0xAB5, 0);
        platform::write_u32(base + 0xAB8, 0);
        platform::write_u32(base + 0xABC, 0);

        call1(EFFECT_CT, barnar.effect_d_addr());
        platform::write_u32(barnar.effect_d_addr() as usize, 0x8032_9958);
        platform::write_u32(base + 0xBD4, 0);
        platform::write_u32(base + 0xBD8, 0);
        platform::write_u8(base + 0xBDC, 0);
        platform::write_u8(base + 0xBDD, 0);
        platform::write_u32(base + 0xBE0, 0);
        platform::write_u32(base + 0xBE4, 0);
    }
    base
}

/// Forwards the destruction of an object to the record table entry selected by its index byte.
///
/// # Original
/// - Ghidra: `FUN_80ab6df0` at `0x80AB6DF0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6df0_FUN_80ab6df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object being destroyed.
///
/// # Side effects
/// Calls `0x802DCBFC(object, &0x80B2FDB0)`.
///
/// # Safety
/// `object + 0x348` must be readable and the selected 12-byte record live.
///
/// # Confidence
/// high - `r4 = 0x80B2FDB0`, `r0 = *(object + 0x348)`, `mulli r0,r0,12`,
/// `add r12,r4,r0`, `bl 0x802DCBFC` are all literal.
pub unsafe fn large_barnar_dispatch_table_entry_by_byte_348_80ab6df0(object: u32) {
    // observed 0x80AB6DF8..0x80AB6E10: index +0x348, table 0x80B2FDB0 in r4.
    let _ = interface_call2::<u32>(
        rel(0x80B2_FDB0),
        object,
        (DActor::at(object as usize).facing() as u32).wrapping_mul(12),
        rel(0x80B2_FDB0),
    );
}

/// Full destructor: releases the four effects, the texture SRT and model holders, the allocators
/// and the background counter, then the base; frees the storage when the flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80ab7210` at `0x80AB7210` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7210_FUN_80ab7210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object to tear down (may be null).
/// * `free_flag` - positive values free the allocation.
///
/// # Returns
/// `actor`, or 0 when the input was null.
///
/// # Side effects
/// Releases the four compound sub-objects at `+0xAC0`, `+0x998`, `+0x86C`
/// and `+0x744`, then the holder block at `+0x524..+0x62C`.
///
/// # Safety
/// `actor` must be a valid instance or null; every holder must have been
/// constructed.
///
/// # Confidence
/// high - all four repeated teardown groups and the final holder releases are
/// literal. The export's per-group non-null tests are redundant (the address
/// `actor + offset` cannot be null for a live object) and are not repeated.
pub unsafe fn da_en_large_barnar_destruct(actor: usize, free_flag: i32) -> usize {
    let barnar = DaEnLargeBarnar::at(actor);
    if actor != 0 {
        for offset in [0xAC0usize, 0x998, 0x86C, 0x744] {
            platform::write_u32(actor + offset, 0x8032_9958);
            call1(LEVEL_EFFECT_CLEANUP, (actor + offset) as u32);
            call2(EFFECT_DT, (actor + offset) as u32, 0);
        }
        call2(D_BG_CTR_DT, barnar.bg_ctr().addr, 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, barnar.tex_srt_b_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, barnar.model_b_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, barnar.tex_srt_a_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, barnar.model_a_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, barnar.heap_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);
        if free_flag > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// State destructor step: when the state is non-null it is torn down, and freed when the mode is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_80ab7570` at `0x80AB7570` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7570_FUN_80ab7570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object, or null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)`, then `0x802B9280(state)` when `mode > 0`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - byte-identical to [`goomba_state_dtor_80ab4fc0`] and [`s_f_state_virtual_id_da_en_land_barrel_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_large_barnar_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Same as fn_80ab7570: clears the state's entry and, when the mode is positive, makes the second
/// engine call.
///
/// # Original
/// - Ghidra: `FUN_80ab75d0` at `0x80AB75D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab75d0_FUN_80ab75d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object, or null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)`, then `0x802B9280(state)` when `mode > 0`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_virtual_id_da_en_large_barnar_destruct`].
pub unsafe fn da_en_large_barnar_create_80ab75d0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the address of the static descriptor table at 0x80B6E994.
///
/// # Original
/// - Ghidra: `FUN_80ab7630` at `0x80AB7630` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7630_FUN_80ab7630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The BSS address `0x80B6E994`. The table's contents are not named by the
/// export.
///
/// # Side effects
/// None; the address is a link-time constant.
///
/// # Safety
/// The returned address is only valid while the module's BSS is mapped.
///
/// # Confidence
/// high - the returned address is literal.
pub unsafe fn get_static_80b6e994_80ab7630() -> usize {
    rel(0x80B6_E994)
}

/// Returns the address of the static descriptor table at 0x80B6E954.
///
/// # Original
/// - Ghidra: `FUN_80ab7640` at `0x80AB7640` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7640_FUN_80ab7640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The BSS address `0x80B6E954`.
///
/// # Side effects
/// None; the address is a link-time constant.
///
/// # Safety
/// The returned address is only valid while the module's BSS is mapped.
///
/// # Confidence
/// high - the returned address is literal.
pub unsafe fn get_static_80b6e954_80ab7640() -> usize {
    rel(0x80B6_E954)
}

/// Walks the chain of parent links up to five steps, returning the last node whose child fails the
/// predicate test; if the walk runs past the fifth link it recurses from that fifth link.
///
/// # Original
/// - Ghidra: `FUN_80ab7730` at `0x80AB7730` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7730_FUN_80ab7730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object whose `+0x30` word starts the chain.
///
/// # Returns
/// The first chain node whose predicate returns non-zero, or the result of
/// recursing once the five-link window is exhausted.
///
/// # Side effects
/// Up to five virtual predicate calls plus one recursive descent; no stores.
///
/// # Safety
/// The chain must terminate (the original has no cycle guard either); every
/// `+0x30` word and vtable must be readable.
///
/// # Confidence
/// medium - the five-link unrolled window and the recursive fallback are
/// literal; the `+0x30` role is inferred from the repeated access.
pub unsafe fn large_barnar_find_node_before_matching_link_80ab7730(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let child = ChainNode::at(node).child() as usize;
        let test = platform::read_u32(platform::read_u32(child) as usize + 0xC) as usize;
        if call1(test, child as u32) != 0 {
            return node;
        }
        node = ChainNode::at(node).child() as usize;
    }
    // observed 0x80AB77E4/0x80AB77E8: the recursive call is entered with
    // `lwz r3,0x30(r31)` with r31 = the fourth link: the fifth link.
    platform::in_frame(rel(0x80AB_7730u32), || {
        large_barnar_find_node_before_matching_link_80ab7730(node)
    })
}

/// Reports whether the state's own name, after its last colon, equals the candidate name after its
/// last colon.
///
/// # Original
/// - Ghidra: `FUN_80ab7810` at `0x80AB7810` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7810_FUN_80ab7810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object whose vtable `+0x20` returns its name.
/// - `name`: candidate name, with or without a `Class:` prefix.
///
/// # Returns
/// `true` when the suffix after the last `':'` of both names is identical.
///
/// # Side effects
/// One virtual call; the names are only read.
///
/// # Safety
/// `this` must have a readable vtable whose `+0x20` slot is callable, and both
/// names must be valid NUL-terminated strings.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` skips and the `strcmp` are literal.
pub unsafe fn s_f_state_id_da_en_large_barnar_is_same_name(this: usize, name: usize) -> bool {
    let mut wanted = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        wanted = colon as usize + 1;
    }

    let own_name = call1(vmethod(this, 0, 0x20), this as u32);
    let own_colon = call2(STRRCHR, own_name, 0x3A);
    call2(STRCMP, own_colon + 1, wanted as u32) == 0
}

/// Forwards the state's execute call to the state's own dispatch table, passing the second argument
/// twice and the first last.
///
/// # Original
/// - Ghidra: `FUN_80ab78d0` at `0x80AB78D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab78d0_FUN_80ab78d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: state object base, passed as the third argument.
/// - `second`: argument forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_large_barnar_execute_state(first: u32, second: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards the state's finalize call in the same way as execute, using the finalize slot of the
/// dispatch table.
///
/// # Original
/// - Ghidra: `FUN_80ab7900` at `0x80AB7900` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7900_FUN_80ab7900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: state object base, passed as the third argument.
/// - `second`: argument forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is identical to [`s_f_state_id_da_en_large_barnar_execute_state`].
pub unsafe fn s_f_state_id_da_en_large_barnar_finalize_state(first: u32, second: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
