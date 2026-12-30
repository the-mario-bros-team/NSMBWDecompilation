//! `daEnDokanPakkunUp_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DBaseActor, DaEnDokanPakkunUp};

/// Module data at `0x8035_8084`.
const STATE_80358084: u32 = 0x8035_8084;
/// Module data at `0x8030_3F48`.
const VTABLE_80303F48: u32 = 0x8030_3F48;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8030_4228`.
const VTABLE_80304228: u32 = 0x8030_4228;
/// Module data at `0x80B4_4DEC`.
const VTABLE_80B44DEC: u32 = 0x80B4_4DEC;


/// Deleting destructor of the third `0x80A50000`-bucket state skeleton.
///
/// Byte-identical to [`s_f_state_virtual_id_da_en_dokan_pakkun_down_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a52630` at `0x80A52630` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52630_FUN_80a52630.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_dokan_pakkun_up_destruct(state: usize, mode: i32) -> usize {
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
/// # Original
/// - Ghidra: `FUN_80a52690` at `0x80A52690` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52690_FUN_80a52690.c`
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
pub unsafe fn get_state_80a52690() -> u32 {
    STATE_80358084
}

/// Walks the `+0x30` owner chain of the third skeleton.
///
/// Same five unrolled steps plus recursion as [`s_f_state_virtual_id_da_en_dokan_pakkun_down_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a52780` at `0x80A52780` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52780_FUN_80a52780.c`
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
/// medium - the shape is literal; the slot argument is inferred from `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_dokan_pakkun_up_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        // observed: the owner link is loaded again after the call.
        current = AgOwnerChainNode::at(current).owner() as usize;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A5_2780u32), || s_f_state_virtual_id_da_en_dokan_pakkun_up_super_id(current))
}

/// Compares the third skeleton object's `:`-suffixed name with a candidate.
///
/// Same body as [`s_f_state_id_da_en_dokan_pakkun_down_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80a52860` at `0x80A52860` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52860_FUN_80a52860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the callee roles are inferred.
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_up_is_same_name(object: usize, name: usize) -> bool {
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

/// First forwarder of the third skeleton, identical to [`s_f_state_id_da_en_dokan_pakkun_down_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a52920` at `0x80A52920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52920_FUN_80a52920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - only the argument reshuffle is certain.
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_up_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second forwarder of the third skeleton, identical to [`s_f_state_id_da_en_dokan_pakkun_up_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a52950` at `0x80A52950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52950_FUN_80a52950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_dokan_pakkun_up_execute_state`].
pub unsafe fn s_f_state_id_da_en_dokan_pakkun_up_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Allocates and constructs the third `0x6E8`-byte descriptor object.
///
/// `0x801628C0(0x6E8)`, the base constructor `0x80094E80`, the intermediate
/// vtable `0x80303F48`, then the embedded holders: the render/model block at
/// `+0x524` (`0x80069020`), the cleared word at `+0x540`, the owner object at
/// `+0x544` (`0x80169CD0`), the animation holder at `+0x584` whose vtable is
/// replaced by `0x80B330E0`, the `+0x600` block (`0x8008C200`) and the `+0x6D8`
/// sub-object (`0x80304228`, back-pointer `+0x6DC`). The class vtable
/// `0x80B44DEC` is written to `+0x60` last.
///
/// Byte-identical to [`da_en_dokan_pakkun_left_c_class_init`] except for that final vtable.
///
/// # Original
/// - Ghidra: `FUN_80a51d80` at `0x80A51D80` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a51d80_FUN_80a51d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x6E8` bytes, initialises five holders and installs two vtables.
///
/// # Safety
/// The allocator and every holder constructor must be callable.
///
/// # Confidence
/// medium - the size, all stores and the call order are literal; the base
/// constructor's receiver is only implicit in `r3`.
pub unsafe fn da_en_dokan_pakkun_up_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6E8) as usize;
    let piranha = DaEnDokanPakkunUp::at(actor as usize);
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
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B44DEC));
    }
    actor
}

/// Re-bases the actor position on the translation column of a 3x4 matrix.
///
/// `0x80152480` copies the matrix embedded at `+0x14D8` of `transform` into a
/// caller buffer (12 words, row-major 3x4). The translation column is the
/// fourth word of each row, so `buffer[3]` is the target x and `buffer[7]` the
/// target y. Each output is `target - (cache - current)`, i.e. the actor is
/// moved by the difference between the cached `+0x5E8`/`+0x5EC` origin and its
/// live position.
///
/// # Original
/// - Ghidra: `FUN_80a521f0` at `0x80A521F0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a521f0_FUN_80a521f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: object whose `+0xAC`/`+0xB0` are rewritten.
/// - `transform`: object carrying a 3x4 matrix at `+0x14D8`.
///
/// # Returns
/// Nothing; the export declares `void`.
///
/// # Side effects
/// Writes `+0xAC` and `+0xB0`.
///
/// # Safety
/// `transform` must be live and `actor` must be writable.
///
/// # Confidence
/// medium - the copy, the two subtractions and the two stores are literal; the
/// interpretation of `buffer[3]`/`buffer[7]` as the translation column follows
/// from the 0x30-byte copy size, which the C declaration under-reports.
pub unsafe fn da_en_dokan_pakkun_up_eat_move(actor: usize, transform: usize) {
    let body = DBaseActor::at(actor);
    let piranha = DaEnDokanPakkunUp::at(actor);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call2(DA_YOSHI_GET_TONGUE_TIP_MTX, transform as u32, matrix.as_mut_ptr() as u32);

    let target_x = f32::from_bits(matrix[3]);
    let target_y = f32::from_bits(matrix[7]);
    body.pos().set_x(target_x - (piranha.unk_5e8() - body.pos().x()));
    body.pos().set_y(target_y - (piranha.unk_5ec() - body.pos().y()));
}
