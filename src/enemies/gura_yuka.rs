//! `daEnGuraYuka_c`: 16 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DaEnGuraYuka, FBase, GuraYukaLink, GuraYukaNode, GuraYukaRiderList};

/// daEnGuraYuka_c::StateID_Wait (states.txt).
const STATE_GURA_YUKA_WAIT: usize = 0x80B7_28D0;
/// Vertical pos_change threshold (-0.125) at or below which the lift plays sound 0x2C6 (da_en_gura_yuka_execute_state_wait).
const SOUND_FALL_SPEED: usize = 0x80B2_D9C8;
/// Float added to the lift offset for each accepted neighbour (-0.1, gura_yuka_accumulate_rider_offsets_80a6d780).
const LIFT_STEP: usize = 0x80B2_D974;
/// The float 0.0: the lift offset seed (gura_yuka_accumulate_listed_actors_into_roll_and_spring_80a6d950) and the spring zero (gura_yuka_damp_spring_speed_and_offset_80a6dae0).
const ZERO: usize = 0x80B2_D978;
/// Lower clamp (-2.0) for the spring speed, the spring term and the height offset.
const CLAMP_LOW: usize = 0x80B2_D97C;
/// Upper clamp (+2.0) for the spring speed, the spring term and the height offset.
const CLAMP_HIGH: usize = 0x80B2_D980;
/// Fraction (0.05) removed from the spring speed each frame (gura_yuka_damp_spring_speed_and_offset_80a6dae0).
const SPEED_DAMP: usize = 0x80B2_D984;
/// Lower speed threshold (-0.0625) below which the spring offset is not stepped (gura_yuka_damp_spring_speed_and_offset_80a6dae0).
const SPEED_LOW: usize = 0x80B2_D988;
/// The 0.0625 threshold and step: the offset steps by it toward zero (gura_yuka_damp_spring_speed_and_offset_80a6dae0).
const SPEED_STEP: usize = 0x80B2_D98C;
/// Lower clamp (-64.0) for the spring offset (gura_yuka_integrate_spring_and_set_y_80a6db60).
const OFFSET_LOW: usize = 0x80B2_D990;
/// Upper clamp (+64.0) for the spring offset (gura_yuka_integrate_spring_and_set_y_80a6db60).
const OFFSET_HIGH: usize = 0x80B2_D994;
/// Gain (-0.0024) turning the spring offset into the spring term (gura_yuka_integrate_spring_and_set_y_80a6db60).
const SPRING_GAIN: usize = 0x80B2_D998;
/// The 4.0 subtracted from the world Y for the second holder matrix (da_en_gura_yuka_draw).
const MATRIX_Y_OFFSET: usize = 0x80B2_D9C4;


/// Main per-frame update of the lift actor.
///
/// Observed order:
/// 1. play sound `0x2C6` when `+0xC8 <= -0.125`, using the position vector
///    built by `0x8006A4B0`;
/// 2. add `+0x494` to the wobble `+0x496` and clamp it to `[-0x7F, 0x7F]`;
/// 3. call [`gura_yuka_decay_wobble_and_tilt_80a6da70`], fold `+0x496` into the tilt `+0x490`, clamp the
///    tilt to `+/-+0x492`, and run [`gura_yuka_set_roll_feedback_from_tilt_80a6d6e0`];
/// 4. copy the tilt into the roll `+0x104` and run [`gura_yuka_integrate_spring_and_set_y_80a6db60`];
/// 5. resample neighbours with [`gura_yuka_accumulate_listed_actors_into_roll_and_spring_80a6d950`]; when the returned bitmask
///    differs from `+0x498`, copy `+0x47A` into the latch `+0x46C` and store
///    the new mask at `+0x498`.
///
/// # Original
/// - Ghidra: `FUN_80a6e080` at `0x80A6E080` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e080_FUN_80a6e080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor in the `Wait`/`Still` states.
///
/// # Side effects
/// May issue sound `0x2C6`; writes the wobble, tilt, roll, spring and
/// neighbour-snapshot fields.
///
/// # Safety
/// The actor, its sound manager at `0x80429D60` and its neighbour list must be
/// valid.
///
/// # Confidence
/// medium - the flow and every store are explicit; the sound trigger and the
/// bitmask meaning are inferred from the fields around them.
pub unsafe fn da_en_gura_yuka_execute_state_wait(actor: usize) {
    let body = DBaseActor::at(actor);
    let lift = DaEnGuraYuka::at(actor);
    if crate::game::layouts::DBaseActor::at(actor as usize)
        .pos_change()
        .y()
        <= read_f32(crate::platform::rel(SOUND_FALL_SPEED))
    {
        let mut position = crate::platform::GuestLocal::new([0u8; 16]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call5(
            SND_OBJCT_CMN_MAP_HOLD_SOUND,
            platform::read_u32(DAT_80429D60),
            0x2C6,
            platform::read_u32(actor),
            position.as_mut_ptr() as u32,
            0,
        );
    }

    let mut wobble = lift.wobble().wrapping_add(lift.roll_feedback());
    lift.set_wobble((wobble) as i16);
    if wobble < -0x7F {
        wobble = -0x7F;
        lift.set_wobble((wobble) as i16);
    } else if wobble > 0x7F {
        wobble = 0x7F;
        lift.set_wobble((wobble) as i16);
    }

    gura_yuka_decay_wobble_and_tilt_80a6da70(actor);

    let limit = lift.tilt_limit() as i32;
    let mut tilt = lift.tilt().wrapping_add(lift.wobble());
    lift.set_tilt((tilt) as i16);
    if limit < tilt as i32 {
        lift.set_tilt((limit) as i16);
    } else if (tilt as i32) < -limit {
        lift.set_tilt((-limit) as i16);
    }

    gura_yuka_set_roll_feedback_from_tilt_80a6d6e0(actor);
    crate::game::layouts::DBaseActor::at(actor as usize)
        .angle()
        .set_z((lift.tilt() as u16) as i16);
    crate::platform::call1(crate::platform::rel(0x80A6_DB60usize), actor as u32);

    let flags = crate::platform::call1(crate::platform::rel(0x80A6_D950usize), actor as u32);
    if flags != lift.neighbour_mask() as u32 {
        platform::write_u16(
            actor + DEn::OFFSET_BOYO_SCALE + 8,
            platform::read_u16(actor + DEn::OFFSET_BOYO_UNK_14 + 2),
        );
    }
    lift.set_neighbour_mask(flags as u8);
}


/// Registers the single `daEnGuraYuka_c` state.
///
/// The name is not truncated in the export: `Wait`. It uses vtable
/// `0x80B4A80C` and callback [`CB_GURA_YUKA`].
///
/// # Original
/// - Ghidra: `FUN_80a6e240` at `0x80A6E240` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e240_FUN_80a6e240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and one link node.
///
/// # Safety
/// Writable BSS/data; the parameter block must be readable.
///
/// # Confidence
/// high - complete `StateID_Wait` string and explicit stores.
pub unsafe fn register_gura_yuka_states() {
    register_state(
        crate::platform::rel(0x80B7_28C0),
        crate::platform::rel(STATE_GURA_YUKA_WAIT),
        crate::platform::rel(0x80B4_A7EC),
        crate::platform::rel(0x80B4_A80C),
        crate::platform::rel(0x80B4_A7C8),
        crate::platform::rel(CB_GURA_YUKA),
        None,
    );
}

/// Allocates and constructs one `daEnGuraYuka_c` actor (size `0x4A0`).
///
/// The class vtable is `0x80B4A6E8`. The object layout matches
/// `daEnGuraRock_c`: model holder at `+0x3D4`, model handle at `+0x3F0`, two
/// animation holders and the auxiliary object at `+0x40C`.
///
/// # Original
/// - Ghidra: `FUN_80a6d580` at `0x80A6D580` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d580_FUN_80a6d580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocation size and class vtable are constants.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x4A0` bytes and writes the class vtable plus the embedded
/// holders.
///
/// # Safety
/// The allocator and the sub-object constructors must be callable.
///
/// # Confidence
/// high - allocation size, vtable and every sub-object call are explicit.
pub unsafe fn da_en_gura_yuka_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x4A0) as usize;
    if base != 0 {
        call1(D_ACTOR_STATE_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(VTABLE_GURA_YUKA));
        call1(D_HEAP_ALLOCATOR_CT, (base + DActorMultiState::OFFSET_STATE_MGR + 64) as u32);
        platform::write_u32(base + DActorMultiState::OFFSET_STATE_MGR + 92, 0);
        call1(SMDL_CT, (base + DActorMultiState::OFFSET_STATE_MGR + 96) as u32);
        call1(SMDL_CT, (base + DActorMultiState::OFFSET_STATE_MGR + 108) as u32);
        call1(FN_800DB130, (base + DActorMultiState::OFFSET_STATE_MGR + 120) as u32);
    }
    base
}

/// Builds the `lift_guraYuka` model and its two animation holders.
///
/// Observed assets: archive `g3d/lift_guraYuka.brres`, model `lift_guraYuka`,
/// clip `lift_guraYuka_A` (bound to `+0x3F4`) and clip `lift_guraYuka_B`
/// (bound to `+0x400`).
///
/// # Original
/// - Ghidra: `FUN_80a6d600` at `0x80A6D600` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d600_FUN_80a6d600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnGuraYuka_c` instance with an initialised `+0x3D4` holder.
///
/// # Side effects
/// Loads one brres, binds two clips, and writes `+0x3F0/+0x3F4/+0x400`.
///
/// # Safety
/// The actor, the archive manager at `0x8042A038` and the holder must be
/// valid.
///
/// # Confidence
/// high - asset strings, holder offsets and every call are explicit.
pub unsafe fn gura_yuka_bind_lift_models_80a6d600(actor: usize) {
    // observed: reset the model holder at +0x3D4.
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 64) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_LIFT_GURA_YUKA) as u32,
        crate::platform::rel(STR_G3D_LIFT_GURA_YUKA) as u32,
    );
    platform::write_u32(actor + DActorMultiState::OFFSET_STATE_MGR + 92, model);

    let clip_a = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 92) as u32,
        crate::platform::rel(STR_LIFT_GURA_YUKA_A) as u32,
    );
    let mut clip_a_slot = crate::platform::GuestLocal::new( [clip_a, 0, 0, 0]);
    call6(
        SMDL_CREATE,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 96) as u32,
        clip_a_slot.as_mut_ptr() as u32,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 64) as u32,
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (actor + DActorMultiState::OFFSET_STATE_MGR + 96) as u32);

    let clip_b = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 92) as u32,
        crate::platform::rel(STR_LIFT_GURA_YUKA_B) as u32,
    );
    let mut clip_b_slot = crate::platform::GuestLocal::new( [clip_b, 0, 0, 0]);
    call6(
        SMDL_CREATE,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 108) as u32,
        clip_b_slot.as_mut_ptr() as u32,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 64) as u32,
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (actor + DActorMultiState::OFFSET_STATE_MGR + 108) as u32);

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, (actor + DActorMultiState::OFFSET_STATE_MGR + 64) as u32);
}

/// Converts the tilt angle at `+0x490` into the roll feedback at `+0x494`.
///
/// Observed: `+0x494 = clamp((-(i16)+0x490) >> 8, -0x40, 0x40)`.
///
/// # Original
/// - Ghidra: `FUN_80a6d6e0` at `0x80A6D6E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d6e0_FUN_80a6d6e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor with a valid `+0x490` angle.
///
/// # Side effects
/// Writes the signed `+0x494` roll feedback.
///
/// # Safety
/// `actor` must be readable and writable at those offsets.
///
/// # Confidence
/// high - negation, shift and both clamps are explicit.
pub unsafe fn gura_yuka_set_roll_feedback_from_tilt_80a6d6e0(actor: usize) {
    let lift = DaEnGuraYuka::at(actor);
    let mut roll = (-(lift.tilt() as i32)) >> 8;
    if roll < -0x40 {
        roll = -0x40;
    } else if roll > 0x40 {
        roll = 0x40;
    }
    lift.set_roll_feedback((roll) as i16);
}

/// Tests whether `item` already appears in a caller-owned word array.
///
/// Observed: a count above `0x7F` (the fixed array capacity) or a zero item
/// returns `1` immediately; otherwise the first `count` words are scanned.
/// The `1` result means "already present / do not append".
///
/// # Original
/// - Ghidra: `FUN_80a6d710` at `0x80A6D710` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d710_FUN_80a6d710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `item` - word to search for.
/// * `list` - base of the word array.
/// * `count` - number of valid words in the array.
///
/// # Returns
/// `1` when the item is present or the input is invalid, `0` otherwise.
///
/// # Side effects
/// None; the array is only read.
///
/// # Safety
/// `list` must contain at least `count` readable words when `count <= 0x7F`.
///
/// # Confidence
/// high - the capacity guard and the scan are explicit.
pub unsafe fn gura_yuka_item_already_listed_80a6d710(item: u32, list: usize, count: u32) -> u32 {
    if count > 0x7F {
        return 1;
    }
    if item == 0 {
        return 1;
    }
    let mut index = 0u32;
    while index < count {
        if item == platform::read_u32(list + index as usize * 4) {
            return 1;
        }
        index += 1;
    }
    0
}

/// Walks the lift/neighbour tree and accumulates the lateral and vertical
/// offsets of the first `0x80` distinct candidates.
///
/// Observed per node:
///
/// 1. types `0x19B` and `0x1A1` carry their rider list at `+0x460` and `+0x4CC`;
///    each new id is appended to the caller array and counted;
/// 2. a node without such a list is considered when its type byte at `+0x38C`
///    is `1` and its class vtable `+0x6C` returns a type index below `4`;
/// 3. the candidate must not already be in the bitmask at `*seen`;
/// 4. on acceptance, `*yaw` gains `((owner_x - node_x) * 0xC0) >> 8`,
///    `*lift` gains `-0.1`, and the node's linked object at `+0x2A78` is
///    resolved through `0x80162D00` and visited recursively;
/// 5. rider lists are walked through `+0xC` (head) / `+4` (node) / `+0x6C`
///    (next link).
///
/// # Original
/// - Ghidra: `FUN_80a6d780` at `0x80A6D780` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d780_FUN_80a6d780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner whose X coordinate is the reference.
/// * `node` - current tree node; `0` ends the walk.
/// * `yaw_offset` - pointer to the accumulated integer yaw offset.
/// * `lift_offset` - pointer to the accumulated float height offset.
/// * `seen` - pointer to the bitmask of already-counted type indices.
/// * `ids` - word array that receives the accepted ids.
/// * `count` - number of words already stored in `ids`.
///
/// # Returns
/// The updated `count`.
///
/// # Side effects
/// Reads the whole actor tree; writes the three accumulators and up to `0x80`
/// id words.
///
/// # Safety
/// Every visited node must be a valid actor; `ids` must have room for
/// `0x80` words. `0x802DCD64`/`0x802DCDB0` are compiler prologue/epilogue
/// fragments and are omitted.
///
/// # Confidence
/// medium - the code is complete, but the actor/tree fields are unnamed and
/// the two entry arguments come from Ghidra's split prologue save.
pub unsafe fn gura_yuka_accumulate_rider_offsets_80a6d780(
    actor: usize,
    node: usize,
    yaw_offset: usize,
    lift_offset: usize,
    seen: usize,
    ids: usize,
    count: u32,
) -> u32 {
    let node_obj = GuraYukaNode::at(node);
    let body = DBaseActor::at(actor);
    let node_body = DBaseActor::at(node);
    let node_fbase = FBase::at(node);
    let node_neighbour = DActor::at(node);
    // observed: 0x802DCD64 saves r23-r31; the live values are `actor` (r3) and
    // `node` (r4), so Ghidra's split return is replaced by the parameters.
    let mut count = count;
    if node != 0 {
        let mut rider_list = 0usize;
        let node_type = node_fbase.profile_name();

        if node_type == 0x19B || node_type == 0x1A1 {
            if crate::platform::call3(
                crate::platform::rel(0x80A6_D710usize),
                platform::read_u32(node) as u32,
                ids as u32,
                count as u32,
            ) == 0
            {
                rider_list = if node_type == 0x19B {
                    node_obj.unk_460_addr() as usize
                } else {
                    node_obj.unk_4cc_addr() as usize
                };
                platform::write_u32(ids + count as usize * 4, platform::read_u32(node));
                count = count.wrapping_add(1);
            }
        }

        if rider_list == 0 {
            if node_neighbour.kind() == 1 {
                let type_ptr = call1(vmethod(node, VPTR, 0x6C), node as u32) as usize;
                let type_index = platform::read_u8(type_ptr);
                if type_index < 4 {
                    let bit = 1u32 << type_index;
                    if platform::read_u32(seen) & bit == 0 {
                        platform::write_u32(seen, platform::read_u32(seen) | bit);
                        let delta =
                            ((body.pos().x() - node_body.pos().x()) as i32).wrapping_mul(0xC0) >> 8;
                        let yaw = platform::read_u32(yaw_offset) as i32;
                        platform::write_u32(yaw_offset, yaw.wrapping_add(delta) as u32);
                        write_f32(
                            lift_offset,
                            read_f32(lift_offset) + read_f32(crate::platform::rel(LIFT_STEP)),
                        );

                        let linked =
                            call1(F_MANAGER_SEARCH_BASE_BY_ID, node_obj.unk_2a78()) as usize;
                        count = crate::platform::call7(
                            crate::platform::rel(0x80A6_D780usize),
                            actor as u32,
                            linked as u32,
                            yaw_offset as u32,
                            lift_offset as u32,
                            seen as u32,
                            ids as u32,
                            count as u32,
                        );
                    }
                }
            }
        } else {
            let mut link = GuraYukaRiderList::at(rider_list as usize).head() as usize;
            while link != 0 {
                let child = GuraYukaLink::at(link as usize).item() as usize;
                count = crate::platform::call7(
                    crate::platform::rel(0x80A6_D780usize),
                    actor as u32,
                    child as u32,
                    yaw_offset as u32,
                    lift_offset as u32,
                    seen as u32,
                    ids as u32,
                    count as u32,
                );
                link = GuraYukaLink::at(link as usize).unk_6c() as usize;
            }
        }
    }
    count
}

/// Samples the neighbour list and folds the result into the lift attitude.
///
/// Observed: for every entry in the `+0x41C` list, skip it when `+0x38C == 1`
/// and `0x8013AAA0` reports it as ignored; otherwise call [`gura_yuka_accumulate_rider_offsets_80a6d780`].
/// The returned yaw offset is added to `+0x494` (clamped to `+/-0x40`), the
/// returned height offset is added to `+0x48C` (clamped to `+/-2.0`), and the
/// bitmask is returned so the caller can notice a new set of neighbours.
///
/// # Original
/// - Ghidra: `FUN_80a6d950` at `0x80A6D950` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d950_FUN_80a6d950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor whose `+0x41C` list is sampled.
///
/// # Returns
/// The bitmask of accepted neighbour type indices.
///
/// # Side effects
/// Writes `+0x494` and `+0x48C`; reads the whole neighbour list.
///
/// # Safety
/// The list links must be valid; `0x802DCD74`/`0x802DCDC0` are compiler
/// save/restore fragments and are omitted.
///
/// # Confidence
/// medium - the flow is complete; the bitmask return and the list roles are
/// inferred from the only caller at `0x80A6E080`.
pub unsafe fn gura_yuka_accumulate_listed_actors_into_roll_and_spring_80a6d950(actor: usize) -> u32 {
    let en = DEn::at(actor);
    let lift = DaEnGuraYuka::at(actor);
    // observed: 0x802DCD74 is the prologue save; the actor is live in r3.
    let mut seen = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut lift_offset = crate::platform::GuestLocal::new( read_f32(crate::platform::rel(ZERO)));
    let mut yaw_offset = crate::platform::GuestLocal::<i32>::new( 0i32);
    let mut count = 0u32;
    let mut ids = crate::platform::GuestLocal::new( [0u32; 134]);

    let mut link = en.death_fall_limit().to_bits() as usize;
    while link != 0 {
        let other = GuraYukaLink::at(link as usize).item() as usize;
        let other_neighbour = DActor::at(other as usize);
        let ignored = other_neighbour.kind() == 1
            && call1(D_AC_PY_GET_RIDE_PLAYER, other as u32) != 0;
        if !ignored {
            count = platform::in_frame(crate::platform::rel(0x80A6_D780u32), || gura_yuka_accumulate_rider_offsets_80a6d780(
                actor,
                other,
                (yaw_offset.as_mut_ptr() as *mut i32) as usize,
                (lift_offset.as_mut_ptr() as *mut f32) as usize,
                (seen.as_mut_ptr() as *mut u32) as usize,
                ids.as_mut_ptr() as usize,
                count,
            ));
        }
        link = GuraYukaLink::at(link as usize).next() as usize;
    }

    let mut roll = lift.roll_feedback().wrapping_add(*yaw_offset as i16);
    lift.set_roll_feedback((roll) as i16);
    if roll < -0x40 {
        roll = -0x40;
        lift.set_roll_feedback((roll) as i16);
    } else if roll > 0x40 {
        roll = 0x40;
        lift.set_roll_feedback((roll) as i16);
    }

    let mut height = lift.spring_term() + *lift_offset;
    lift.set_spring_term(height);
    if height < read_f32(crate::platform::rel(CLAMP_LOW)) {
        height = read_f32(crate::platform::rel(CLAMP_LOW));
        lift.set_spring_term(height);
    } else if height > read_f32(crate::platform::rel(CLAMP_HIGH)) {
        height = read_f32(crate::platform::rel(CLAMP_HIGH));
        lift.set_spring_term(height);
    }

    *seen
}

/// Decays the wobble angle and steps the tilt angle back toward zero.
///
/// Observed: `+0x496 -= +0x496 >> 5`; while the wobble is inside
/// `[-7, 7]` (the unsigned `+7 > 0xE` test), `+0x490` is moved eight units per
/// frame toward zero and snapped to `0` when it crosses.
///
/// # Original
/// - Ghidra: `FUN_80a6da70` at `0x80A6DA70` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6da70_FUN_80a6da70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor with the two signed angles.
///
/// # Side effects
/// Writes `+0x496` and possibly `+0x490`.
///
/// # Safety
/// `actor` must be readable and writable at those offsets.
///
/// # Confidence
/// high - the decay, the range test and both step directions are explicit.
pub unsafe fn gura_yuka_decay_wobble_and_tilt_80a6da70(actor: usize) {
    let lift = DaEnGuraYuka::at(actor);
    let mut wobble = lift.wobble() as i32;
    wobble -= wobble >> 5;
    lift.set_wobble((wobble) as i16);

    if (wobble as i16 as u16).wrapping_add(7) > 0xE {
        return;
    }

    let mut tilt = lift.tilt() as i32;
    if tilt < 0 {
        tilt += 8;
        lift.set_tilt((tilt) as i16);
        if (tilt as i16) < 1 {
            return;
        }
        lift.set_tilt(0);
        return;
    }
    if tilt < 1 {
        return;
    }
    tilt -= 8;
    lift.set_tilt((tilt) as i16);
    if (tilt as i16) >= 0 {
        return;
    }
    lift.set_tilt(0);
}

/// Damps the vertical speed and walks the spring offset back to zero.
///
/// Observed: `+0x488 -= 0.05 * +0x488`; if the speed is small enough
/// (`|speed| < 0.0625`) the offset `+0x484` is stepped by `0.0625` toward zero
/// and snapped to zero when it crosses.
///
/// # Original
/// - Ghidra: `FUN_80a6dae0` at `0x80A6DAE0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6dae0_FUN_80a6dae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor with the speed and offset fields.
///
/// # Side effects
/// Writes `+0x488` and possibly `+0x484`.
///
/// # Safety
/// `actor` must be readable and writable at those offsets.
///
/// # Confidence
/// high - the damping factor, threshold and both step directions are explicit.
pub unsafe fn gura_yuka_damp_spring_speed_and_offset_80a6dae0(actor: usize) {
    let lift = DaEnGuraYuka::at(actor);
    let mut speed = lift.spring_speed();
    speed -= read_f32(crate::platform::rel(SPEED_DAMP)) * speed;
    lift.set_spring_speed(speed);

    if speed.is_nan() || speed <= read_f32(crate::platform::rel(SPEED_LOW)) {
        return;
    }
    if speed >= read_f32(crate::platform::rel(SPEED_STEP)) {
        return;
    }

    let zero = read_f32(crate::platform::rel(ZERO));
    let step = read_f32(crate::platform::rel(SPEED_STEP));
    let mut offset = lift.spring_offset();
    if offset < zero {
        offset += step;
        lift.set_spring_offset(offset);
        if offset <= zero {
            return;
        }
        lift.set_spring_offset(zero);
        return;
    }
    if offset.is_nan() || offset <= zero {
        return;
    }
    offset -= step;
    lift.set_spring_offset(offset);
    if zero <= offset {
        return;
    }
    lift.set_spring_offset(zero);
}

/// Integrates the vertical spring and writes the resulting world Y.
///
/// Observed order:
/// 1. `+0x488 += +0x48C`, clamped to `[-2, 2]`;
/// 2. [`gura_yuka_damp_spring_speed_and_offset_80a6dae0`] damps the speed;
/// 3. `+0x484 += +0x488`, clamped to `[-64, 64]`;
/// 4. `+0x48C = -0.0024 * +0x484`, clamped to `[-2, 2]`;
/// 5. `+0xB0 = +0x480 + +0x484`.
///
/// # Original
/// - Ghidra: `FUN_80a6db60` at `0x80A6DB60` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6db60_FUN_80a6db60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor with the spring state.
///
/// # Side effects
/// Writes `+0x488`, `+0x484`, `+0x48C` and the world Y at `+0xB0`.
///
/// # Safety
/// `actor` must be readable and writable at those offsets.
///
/// # Confidence
/// high - every add, clamp and store is explicit.
pub unsafe fn gura_yuka_integrate_spring_and_set_y_80a6db60(actor: usize) {
    let body = DBaseActor::at(actor);
    let lift = DaEnGuraYuka::at(actor);
    let low = read_f32(crate::platform::rel(CLAMP_LOW));
    let high = read_f32(crate::platform::rel(CLAMP_HIGH));

    let mut speed = lift.spring_speed() + lift.spring_term();
    lift.set_spring_speed(speed);
    if speed < low {
        lift.set_spring_speed(low);
    } else if speed > high {
        lift.set_spring_speed(high);
    }

    gura_yuka_damp_spring_speed_and_offset_80a6dae0(actor);

    let low_offset = read_f32(crate::platform::rel(OFFSET_LOW));
    let high_offset = read_f32(crate::platform::rel(OFFSET_HIGH));
    let mut offset = lift.spring_offset() + lift.spring_speed();
    lift.set_spring_offset(offset);
    if offset < low_offset {
        lift.set_spring_offset(low_offset);
    } else if offset > high_offset {
        lift.set_spring_offset(high_offset);
    }

    let mut accel = read_f32(crate::platform::rel(SPRING_GAIN)) * lift.spring_offset();
    lift.set_spring_term(accel);
    body.pos().set_y(lift.base_height() + lift.spring_offset());
    if accel < low {
        lift.set_spring_term(low);
    } else if accel > high {
        lift.set_spring_term(high);
    }
}

/// Builds both model matrices for the lift and commits them to the holders.
///
/// Observed: the world position `+0xAC..+0xB4` and rotation `+0x100..+0x104`
/// are converted to a matrix at `+0x7C` through `0x80064AF0`/`0x801C0BD0`,
/// the yaw reference `+0x46E` and roll `+0x104` are applied through
/// `0x8016ECB0`/`0x8016EEF0`, and the matrix is copied into the `+0x3F4`
/// holder. A second matrix using `y - 4.0` is copied into the `+0x400` holder
/// with the extra `0x8016A1A0` call.
///
/// # Original
/// - Ghidra: `FUN_80a6de90` at `0x80A6DE90` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6de90_FUN_80a6de90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor with a valid matrix scratch block at `+0x7C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, both holder transforms, and advances both
/// holder vtables.
///
/// # Safety
/// The actor, the scratch matrix and both holders must be valid.
///
/// # Confidence
/// high - every position, angle and matrix call is explicit.
pub unsafe fn da_en_gura_yuka_draw(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    let mut yaw = crate::platform::GuestLocal::new( platform::read_u16(actor + DEn::OFFSET_BOYO_SCALE + 10));
    call2(M_MTX_XROT_M, body.matrix_addr(), (yaw.as_mut_ptr() as *mut u16) as u32);
    let mut roll = crate::platform::GuestLocal::new( rotation[2]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), (roll.as_mut_ptr() as *mut u16) as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, (actor + DActorMultiState::OFFSET_STATE_MGR + 96) as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, (actor + DActorMultiState::OFFSET_STATE_MGR + 96) as u32, body.scale().addr);
    let vtable = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR + 96) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 96) as u32,
    );

    position[0] = body.pos().x();
    position[1] = body.pos().y() - read_f32(crate::platform::rel(MATRIX_Y_OFFSET));
    position[2] = body.pos().z();
    rotation[0] = body.angle().x() as u16;
    rotation[1] = body.angle().y() as u16;
    rotation[2] = body.angle().z() as u16;
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, (actor + DActorMultiState::OFFSET_STATE_MGR + 108) as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, (actor + DActorMultiState::OFFSET_STATE_MGR + 108) as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, (actor + DActorMultiState::OFFSET_STATE_MGR + 108) as u32, 0);
    let vtable = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR + 108) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + DActorMultiState::OFFSET_STATE_MGR + 108) as u32,
    );

    1
}

/// Releases one lift actor and optionally frees its memory.
///
/// Observed order: release `+0x40C`, release both animation holders
/// `+0x400`/`+0x3F4`, release the model holder `+0x3D4`, run the base
/// destructor `0x800671B0(this, 0)`, then call `0x80162920(this)` when the
/// caller's free flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80a6e1b0` at `0x80A6E1B0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e1b0_FUN_80a6e1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor to release; may be `0`.
/// * `free_flag` - positive values also free the allocation.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Releases four embedded objects and may free `actor`.
///
/// # Safety
/// `actor` must be null or a fully constructed lift actor.
///
/// # Confidence
/// high - every release call and the free guard are explicit.
pub unsafe fn da_en_gura_yuka_destruct(actor: usize, free_flag: i32) -> usize {
    if actor != 0 {
        if (actor as u32).wrapping_add(0x40C) != 0 {
            call2(
                D_RIDE_CTR_DT,
                (actor + DActorMultiState::OFFSET_STATE_MGR + 120) as u32,
                0,
            );
        }
        call2(
            SMDL_DT,
            (actor + DActorMultiState::OFFSET_STATE_MGR + 108) as u32,
            0xFFFF_FFFF,
        );
        call2(
            SMDL_DT,
            (actor + DActorMultiState::OFFSET_STATE_MGR + 96) as u32,
            0xFFFF_FFFF,
        );
        call2(
            D_HEAP_ALLOCATOR_DT,
            (actor + DActorMultiState::OFFSET_STATE_MGR + 64) as u32,
            0xFFFF_FFFF,
        );
        call2(D_ACTOR_STATE_DT, actor as u32, 0);
        if free_flag > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// `daEnGuraYuka_c::StateID_Wait` state callback.
///
/// Installed by [`register_gura_yuka_states`] at `0x80A6E240`.
///
/// # Original
/// - Ghidra: `FUN_80a6e350` at `0x80A6E350` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e350_FUN_80a6e350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the installer names this address and the body matches the shared
/// state-callback shape.
pub unsafe fn s_f_state_id_da_en_gura_yuka_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Fourth copy of the `0x802DCBFC` state-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a6e470` at `0x80A6E470` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e470_FUN_80a6e470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_gura_yuka_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Fifth copy of the `0x802DCBFC` state-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a6e4a0` at `0x80A6E4A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e4a0_FUN_80a6e4a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_gura_yuka_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
