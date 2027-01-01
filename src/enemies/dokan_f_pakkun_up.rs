//! `daEnDokanFPakkunUp_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DBaseActor, DaEnDokanFPakkunUp};

/// Module data at `0x80B4_3EB4`.
const VTABLE_80B43EB4: u32 = 0x80B4_3EB4;
/// Module data at `0x80B2_CB90`.
const DATA_80B2CB90: usize = 0x80B2_CB90;
/// Module data at `0x80B2_CB78`.
const DATA_80B2CB78: usize = 0x80B2_CB78;
/// Module data at `0x8035_8084`.
const STATE_80358084: u32 = 0x8035_8084;


/// Allocates and constructs the third `0x760`-byte actor of this run.
///
/// Same three steps as [`da_en_dokan_f_pakkun_left_c_class_init`]; the class vtable is `0x80B43EB4`.
///
/// # Original
/// - Ghidra: `FUN_80a4ef80` at `0x80A4EF80` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ef80_FUN_80a4ef80.c`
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
pub unsafe fn da_en_dokan_f_pakkun_up_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x760) as usize;
    if actor != 0 {
        // inferred: 0x800281C0 receives the new actor in r3 with no printed
        // argument.
        call1(DA_EN_DFPAKKUN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B43EB4));
    }
    actor
}

/// Classifies the actor's contact into one of four quadrants.
///
/// `0x80064740` fills the two words of the record passed as its second
/// argument; a zero return means "no contact" and answers `1`. Otherwise the
/// first word's magnitude is compared with `80.0f` (`0x80B2CB90`) and the
/// second with `0.0f` (`0x80B2CB78`), which yields the index `0`, `1`, `2` or
/// `3` reported by the export.
///
/// # Original
/// - Ghidra: `FUN_80a4f250` at `0x80A4F250` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4f250_FUN_80a4f250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor whose contact is classified.
///
/// # Returns
/// `1` for no contact or "near, above"; `0` for "near, below"; `3` for "far,
/// above"; `2` for "far, below".
///
/// # Side effects
/// Only the contact query's own effects.
///
/// # Safety
/// `actor` must be a live actor and `0x80064740` callable.
///
/// # Confidence
/// medium - the four-way branch and both threshold reads are literal; the two
/// record words' roles are inferred as an x offset and a second offset.
pub unsafe fn dokan_f_pakkun_up_classify_nearest_player_offset_80a4f250(actor: usize) -> u32 {
    let mut record = crate::platform::GuestLocal::new( [0f32; 2]);
    let contact = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, record.as_mut_ptr() as u32);

    if contact == 0 {
        return 1;
    }

    let far = read_f32(crate::platform::rel(DATA_80B2CB90)) <= record[0].abs();
    let above = read_f32(crate::platform::rel(DATA_80B2CB78)) <= record[1];

    match (far, above) {
        (true, true) => 3,
        (true, false) => 2,
        (false, true) => 1,
        (false, false) => 0,
    }
}

/// Folds a fresh transform's two axes into the actor's stored offsets.
///
/// `0x80152480` fills an eight-float record from the passed value; the export
/// then rewrites `+0xAC` and `+0xB0` as `record[3] - (stored - current)` and
/// `record[7] - (stored - current)`, i.e. the current offset plus the delta
/// between the new transform and the stored reference at `+0x5E8`/`+0x5EC`.
///
/// # Original
/// - Ghidra: `FUN_80a4f4b0` at `0x80A4F4B0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4f4b0_FUN_80a4f4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the live offsets `+0xAC`/`+0xB0` and the stored
///   reference `+0x5E8`/`+0x5EC`.
/// - `source`: the value handed to `0x80152480`; its role is not printed.
///
/// # Side effects
/// Writes `+0xAC` and `+0xB0`.
///
/// # Safety
/// `this` must be a live actor and `0x80152480` callable.
///
/// # Confidence
/// medium - both arithmetic expressions are literal; the record layout and the
/// `0x80152480` contract are inferred from the two words that are read.
pub unsafe fn da_en_dokan_f_pakkun_up_eat_move(this: usize, source: u32) {
    let body = DBaseActor::at(this);
    let piranha = DaEnDokanFPakkunUp::at(this);
    // observed 0x801524A8..0x80152500: the callee stores twelve floats (0x0..0x2C);
    // the body reads only words 3 and 7.
    let mut record = crate::platform::GuestLocal::new( [0f32; 12]);
    call2(DA_YOSHI_GET_TONGUE_TIP_MTX, source, record.as_mut_ptr() as u32);

    body.pos().set_x(record[3] - (piranha.unk_5e8() - body.pos().x()));
    body.pos().set_y(record[7] - (piranha.unk_5ec() - body.pos().y()));
}

/// Deleting destructor of the fourth state skeleton of this run.
///
/// Byte-identical to [`s_f_state_virtual_id_da_en_dokan_f_pakkun_down_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a4f8e0` at `0x80A4F8E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4f8e0_FUN_80a4f8e0.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_up_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Fourth copy of the shared base-class descriptor producer.
///
/// # Original
/// - Ghidra: `FUN_80a4f940` at `0x80A4F940` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4f940_FUN_80a4f940.c`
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
pub unsafe fn get_state_80a4f940() -> u32 {
    STATE_80358084
}

/// Fourth copy of the `+0x30` owner-chain walker.
///
/// # Original
/// - Ghidra: `FUN_80a4fa30` at `0x80A4FA30` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4fa30_FUN_80a4fa30.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_dokan_f_pakkun_up_super_id(object: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80A4_FA30u32), || s_f_state_virtual_id_da_en_dokan_f_pakkun_up_super_id(current))
}

/// Fourth copy of the `:`-suffix name predicate.
///
/// # Original
/// - Ghidra: `FUN_80a4fb10` at `0x80A4FB10` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4fb10_FUN_80a4fb10.c`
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
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_up_is_same_name(object: usize, name: usize) -> bool {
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

/// First argument-swapping forwarder of the fourth skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4fbd0` at `0x80A4FBD0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4fbd0_FUN_80a4fbd0.c`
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
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_up_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder of the fourth skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4fc00` at `0x80A4FC00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4fc00_FUN_80a4fc00.c`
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
pub unsafe fn s_f_state_id_da_en_dokan_f_pakkun_up_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
