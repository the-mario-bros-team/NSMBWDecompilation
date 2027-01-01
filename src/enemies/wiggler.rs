//! Unit wiggler: class daEnHanachan_c (src/enemies/wiggler.rs), an enemy built as a chain of segments.
//! The actor is derived from dEn_c (layouts/actor/dEn_c.json); its first segment is stored inline at the segment chain root and the other segments are allocated 0x278-byte objects linked through their next pointer.
//! States, in registration order: Walk, Angry, Dush, Down, Recover, DieFall (register_hanachan_states).
//! Walk (da_en_hanachan_execute_state_walk) and Dush (da_en_hanachan_execute_state_dush) are per-frame heading and ground updates; Angry, Down and Recover (da_en_hanachan_execute_state_angry, da_en_hanachan_execute_state_down, da_en_hanachan_execute_state_recover) are timed phase sequences over the segments.
//! Construction starts at da_en_hanachan_c_class_init; the segment chain is built by wiggler_build_extra_segments_80a707e0, and the render list by wiggler_init_heap_and_segments_80a70770.
//! Start with da_en_hanachan_c_class_init and register_hanachan_states, then the state update functions.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;

/// Module data at `0x80B2_DB50`.
const DATA_80B2DB50: usize = 0x80B2_DB50;
/// Module data at `0x80B2_DBA8`.
const DATA_80B2DBA8: usize = 0x80B2_DBA8;
/// Module data at `0x80B4_B4B0`.
const STR_WM_EN_HANAPETAL_B4B0: usize = 0x80B4_B4B0;
/// Module data at `0x80B2_DBAC`.
const DATA_80B2DBAC: usize = 0x80B2_DBAC;
/// Module data at `0x80B2_DB80`.
const DATA_80B2DB80: usize = 0x80B2_DB80;
/// Module data at `0x80B3_5600`.
const STR_WALK_NORMAL_5600: usize = 0x80B3_5600;
/// Module data at `0x80B3_55F4`.
const STR_WALK_ANGLY_55F4: usize = 0x80B3_55F4;
/// Module data at `0x80B2_DAE4`.
const U16_80B2DAE4: usize = 0x80B2_DAE4;
/// Module data at `0x80B2_DB70`.
const F32_80B2DB70: usize = 0x80B2_DB70;
/// Module data at `0x8042_C1A0`.
const TABLE_8042C1A0: usize = 0x8042_C1A0;
/// Module data at `0x8031_58D8`.
const VTABLE_803158D8: u32 = 0x8031_58D8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8042_C5C8`.
const F32_8042C5C8: usize = 0x8042_C5C8;
/// Module data at `0x8031_5840`.
const VTABLE_80315840: u32 = 0x8031_5840;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: u32 = 0x8032_9548;
use crate::game::layouts::{AgOwnerChainNode, DActor, DActorMultiState, DBaseActor, DEn, DHanaBodyBase, DaEnHanachan, WigglerInfo, WigglerScene};

/// `dBc_c::checkGround( const mVec3_c*, float*, int*, unsigned char, unsigned char, signed char )`.
const D_BC_CHECK_GROUND: usize = 0x8007_57E0;
/// `dCc_c::clear( void )`.
const D_CC_CLEAR: usize = 0x8008_C2C0;
/// `dEn_c::postExecute( fBase_c::MAIN_STATE_e )`.
const D_EN_POST_EXECUTE: usize = 0x8009_5480;
/// `dEn_c::Normal_VsYoshiHitCheck( dCc_c*, dCc_c* )`.
const D_EN_NORMAL_VS_YOSHI_HIT_CHECK: usize = 0x8009_5C80;
/// `dHanaBodyBase_c::setPosAngle( const mVec3_c&, const mAng3_c&, float )`.
const D_HANA_BODY_BASE_SET_POS_ANGLE: usize = 0x800B_6830;
/// `dHanaHead_c::noseBreath( void )`.
const D_HANA_HEAD_NOSE_BREATH: usize = 0x800B_6DF0;
/// `m3d::fanm_c::setFrame( float )`.
const FANM_SET_FRAME: usize = 0x8016_8FE0;
/// `mHeapAllocator_c::createFrmHeapToCurrent( unsigned long, EGG::Heap*, const char*, unsigned long, mHeap::AllocOptBit_t )`.
const M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT: usize = 0x8016_A960;
/// `mHeapAllocator_c::adjustFrmHeapRestoreCurrent( void )`.
const M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT: usize = 0x8016_A9B0;
/// `__nw( unsigned long )`.
const NW: usize = 0x802B_9210;
/// `__nwa( unsigned long )`.
const NWA: usize = 0x802B_9250;
/// `__construct_new_array`.
const CONSTRUCT_NEW_ARRAY: usize = 0x802D_C7E0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_7000: usize = DAT_80B4AFFC;
const F_0: usize = DAT_80B2DAD8;
const F_24: usize = DAT_80B2DBB4;
const STR_A_FF: usize = DATA_80B2DB50;
const F_1500: usize = DATA_80B2DBA8;
const STR_WM_EN_HANAPETAL: usize = STR_WM_EN_HANAPETAL_B4B0;
const F_1_5: usize = DATA_80B2DBAC;
const STATE_WALK: u32 = 0x80B7_29E8;
const STR_DA_EN_HANACHAN_C_STATE_ID_WALK: u32 = 0x80B4_B388;
const STATE_ANGRY: u32 = 0x80B7_2A28;
const STR_DA_EN_HANACHAN_C_STATE_ID_ANGRY: u32 = 0x80B4_B3A8;
const STATE_DUSH: u32 = 0x80B7_2A68;
const STR_DA_EN_HANACHAN_C_STATE_ID_DUSH: u32 = 0x80B4_B3C8;
const STATE_DOWN: u32 = 0x80B7_2AA8;
const STR_DA_EN_HANACHAN_C_STATE_ID_DOWN: u32 = 0x80B4_B3E8;
const STATE_RECOVER: u32 = 0x80B7_2AE8;
const STR_DA_EN_HANACHAN_C_STATE_ID_RECOVER: u32 = 0x80B4_B408;
const STR_DA_EN_HANACHAN_C_STATE_ID_DIE_FALL: u32 = 0x80B4_B428;
const STATE_WALK_2: usize = DAT_80B729E8;
const F_10: usize = DAT_80B2DB88;
const F_14: usize = DAT_80B2DB90;
const F_4: usize = DAT_80B2DB98;
const F_14_2: usize = DAT_80B2DB9C;
const F_1: usize = DAT_80B2DB68;
const STATE_ANGRY_2: usize = STATE_80B72A28;
const F_4_281: usize = DAT_80B2DBA0;
const F_0_003906: usize = DATA_80B2DB80;
const STR_WALK_NORMAL: usize = STR_WALK_NORMAL_5600;
const STR_WALK_ANGLY: usize = STR_WALK_ANGLY_55F4;
const H_4000: usize = U16_80B2DAE4;
const F_NEG_1: usize = F32_80B2DB70;


/// Angry state update. Every segment runs its per-frame hook; in the first phase the segment at
/// grow_index is stepped and grow_index advances one segment every 10 frames, then after the last
/// one the actor waits 70 frames and switches to the Dush state.
///
/// # Original
/// - Ghidra: `FUN_80a71d60` at `0x80A71D60` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71d60_FUN_80a71d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the mode at `+0x360` and the timer at
///   `+0x500`.
///
/// # Side effects
/// Calls several segment virtuals, advances `+0x938`, writes `+0x500` and
/// `+0x360`, and may switch to the `Dush` state.
///
/// # Safety
/// Every segment vtable, the `+0x60` class vtable and the state descriptor
/// must be valid.
///
/// # Confidence
/// high - all three phases and both virtual slots are explicit. The export
/// unrolls the eight-step index walk; the Rust keeps the equivalent loop.
pub unsafe fn da_en_hanachan_execute_state_angry(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let mut segment = wiggler.head_addr() as usize;
    let count = wiggler.extra_segment_count();
    let mut index = 0i32;
    while index < count + 1 {
        let vtable = platform::read_u32(segment) as usize;
        // inferred: the receiver is still live in r3 although the export
        // prints an empty argument list.
        call1(platform::read_u32(vtable + vslot::D_HANA_BODY_BASE_ANGRY_PROC) as usize, segment as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }

    let mode = (act.action_state() as i32);
    if mode == 1 {
        if en.timer_0() == 0 {
            let target_index = wiggler.grow_index();
            let mut segment = wiggler.head_addr() as usize;
            let mut walked = 0i32;
            while walked < target_index {
                segment = DHanaBodyBase::at(segment).next() as usize;
                walked += 1;
            }
            call1(vmethod(segment, 0, 0x18), segment as u32);

            let next = target_index + 1;
            wiggler.set_grow_index(next);
            if next < wiggler.extra_segment_count() + 1 {
                en.set_timer_0(10);
            } else {
                en.set_timer_0(0x46);
                act.set_action_state(2 as u32);
            }
        }
    } else if mode == 2 {
        // observed: the timer test is the second half of one `&&` expression,
        // so the root step always runs while the actor stays in state 2.
        call1(D_HANA_HEAD_NOSE_BREATH, wiggler.head_addr());
        if en.timer_0() == 0 {
            call2(
                vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
                actor as u32,
                rel(STATE_HANACHAN_DUSH) as u32,
            );
        }
    }
}

/// Initializes the Down state. It re-binds the walk_angly clips on the chain, runs one hook on each
/// segment, clears attack_index and returns the actor to phase 1.
///
/// # Original
/// - Ghidra: `FUN_80a72150` at `0x80A72150` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72150_FUN_80a72150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
///
/// # Side effects
/// Calls the untranslated walk binder, one virtual per segment, then clears
/// `+0x93C` and writes `+0x360 = 1`.
///
/// # Safety
/// The walk binder requires a fully constructed chain; every segment vtable
/// must be valid.
///
/// # Confidence
/// medium - the body is explicit, but `0x80A71700` is GQR-damaged in the
/// export and is called by address.
pub unsafe fn da_en_hanachan_initialize_state_down(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let act = DActor::at(actor);
    // observed: `0x80A71700` is the walk binder; its parameter is the incoming
    // `r3`, which is the actor here.
    call1(rel(FN_80A71700), actor as u32);

    let mut segment = wiggler.head_addr() as usize;
    let count = wiggler.extra_segment_count();
    let mut index = 0i32;
    while index < count + 1 {
        call1(vmethod(segment, 0, 0x18), segment as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }

    wiggler.set_attack_index(0);
    act.set_action_state(1 as u32);
}

/// Down state update. Every segment updates its sub-part each frame, and the segments below
/// attack_index also run their attack hook; in phase 1 attack_index advances one segment every 10
/// frames, then after the last one the actor waits 90 frames and switches to the Recover state.
///
/// # Original
/// - Ghidra: `FUN_80a721f0` at `0x80A721F0` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a721f0_FUN_80a721f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the mode at `+0x360`, the timer at `+0x500`
///   and the attack index at `+0x93C`.
///
/// # Side effects
/// Three virtual calls per segment, index and timer writes, and a state
/// switch.
///
/// # Safety
/// The sub-object at every `segment + 8` and all vtables must be valid.
///
/// # Confidence
/// high - every slot, timer value and state target is literal.
pub unsafe fn da_en_hanachan_execute_state_down(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let mut segment = wiggler.head_addr() as usize;
    let mut index = 0i32;
    // observed: 0x80A72254 loads the segment count again on every pass.
    while index < wiggler.extra_segment_count() + 1 {
        let sub = segment + 8;
        call1(vmethod(sub, 0, 0x1C), sub as u32);

        if index < wiggler.attack_index() {
            call1(vmethod(segment, 0, 0x38), segment as u32);
        }

        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }

    let mode = (act.action_state() as i32);
    if mode == 1 {
        if en.timer_0() == 0 {
            let target_index = wiggler.attack_index();
            let mut segment = wiggler.head_addr() as usize;
            let mut walked = 0i32;
            while walked < target_index {
                segment = DHanaBodyBase::at(segment).next() as usize;
                walked += 1;
            }
            call1(vmethod(segment, 0, 0x34), segment as u32);

            // observed: 0x80A72334 loads the index again after the call.
            let next = wiggler.attack_index() + 1;
            wiggler.set_attack_index(next);
            if next < wiggler.extra_segment_count() + 1 {
                en.set_timer_0(10);
            } else {
                en.set_timer_0(0x5A);
                act.set_action_state(2 as u32);
            }
        }
    } else if mode == 2 && en.timer_0() == 0 {
        call2(
            vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
            actor as u32,
            rel(STATE_HANACHAN_RECOVER) as u32,
        );
    }
}

/// Recover state update. Every segment updates its sub-part each frame, and the segments below
/// react_index run their reaction hook; in phase 1 react_index advances one segment every 10
/// frames, then after the last one the actor waits 40 frames and switches to the Dush state.
///
/// # Original
/// - Ghidra: `FUN_80a723f0` at `0x80A723F0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a723f0_FUN_80a723f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with `+0x360`, `+0x500` and `+0x940`.
///
/// # Side effects
/// Two virtual calls per relevant segment and the usual timer/mode writes.
///
/// # Safety
/// All segment vtables and the `+8` sub-objects must be valid.
///
/// # Confidence
/// high - the index gating and the two state targets are literal.
pub unsafe fn da_en_hanachan_execute_state_recover(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let mut segment = wiggler.head_addr() as usize;
    let count = wiggler.extra_segment_count();
    let mut index = 0i32;
    while index < count + 1 {
        let sub = segment + 8;
        call1(vmethod(sub, 0, 0x1C), sub as u32);

        if index < wiggler.react_index() {
            call1(vmethod(segment, 0, 0x3C), segment as u32);
        }

        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }

    let mode = (act.action_state() as i32);
    if mode == 1 {
        if en.timer_0() == 0 {
            let next = wiggler.react_index() + 1;
            wiggler.set_react_index(next);
            if next < count + 1 {
                en.set_timer_0(10);
            } else {
                en.set_timer_0(0x28);
                act.set_action_state(2 as u32);
            }
        }
    } else if mode == 2 && en.timer_0() == 0 {
        call2(
            vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
            actor as u32,
            rel(STATE_HANACHAN_DUSH) as u32,
        );
    }
}

/// Initializes the DieFall state. It re-binds the walk clips, sets every segment's depth to 7000.0,
/// clears attack_index, awards the score for the kill through the score manager when the body id is
/// non-negative (the kind byte picks the call), runs one class hook and returns the actor to phase
/// 1.
///
/// # Original
/// - Ghidra: `FUN_80a72500` at `0x80A72500` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72500_FUN_80a72500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the body id at `+0x428`/`+0x431`.
///
/// # Side effects
/// Calls the walk binder, writes `+0x88` per segment, `+0x93C`, may spawn one
/// effect, and runs the class slot `+0x98`.
///
/// # Safety
/// The walk binder and the class vtable must be valid; `+0x428`/`+0x431`
/// must be readable.
///
/// # Confidence
/// medium - the effect branches are explicit, but the export types the two
/// `main.dol` offset globals as overlapping `f64` words while the sibling
/// branch promotes two `f32` values; both are read as `f32` here.
pub unsafe fn da_en_hanachan_initialize_state_die_fall(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    call1(rel(FN_80A71700), actor as u32);

    let mut segment = wiggler.head_addr() as usize;
    let count = wiggler.extra_segment_count();
    let mut index = 0i32;
    while index < count + 1 {
        DHanaBodyBase::at(segment).pos().set_z(ro_f32(F_7000));
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }

    wiggler.set_attack_index(0);

    if (en.death_unk_428() as i32) >= 0 {
        let kind = en.death_killer_slot();
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set for
        // the callees; `0x800E20A0` reads both, `0x800E23C0` passes r5 on.
        if kind < 4 {
            call6_f64x2(
                D_SCORE_MNG_SCORE_SET,
                read_f32(DAT_8042CC88) as f64,
                read_f32(DAT_8042CC8C) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                en.death_unk_428(),
                kind as i8 as i32 as u32,
            );
        } else if kind == 0x32 {
            call5_f64x2(
                D_SCORE_MNG_UN_KNOWN_SCORE_SET,
                ro_f32(F_0) as f64,
                ro_f32(F_24) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                en.death_unk_428(),
            );
        }
    }

    call1(vmethod(actor + DActor::OFFSET_VPTR, 0, 0x98), actor as u32);
    act.set_action_state(1 as u32);
}

/// Walk state update. It turns the heading toward its target, runs the base speed and ground
/// updates, zeroes the vertical speed on ground contact and reverses the walk side and turn_speed
/// when the turn has finished and a ledge or wall probe reports. Every segment runs its frame step
/// each frame and is shifted in depth by the actor's depth minus 1500.0.
///
/// # Original
/// - Ghidra: `FUN_80a71aa0` at `0x80A71AA0` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71aa0_FUN_80a71aa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the side at `+0x348`, the physics object at
///   `+0x1EC` and the segment chain at `+0x540`/`+0x544`.
///
/// # Side effects
/// May write `+0x348`, `+0x924` and `+0xEC`; one virtual call and one `f32`
/// store per segment.
///
/// # Safety
/// The physics object, the `+0x394` controller and every segment vtable must
/// be valid.
///
/// # Confidence
/// medium - every call and store is literal; the meaning of the `+0x8006FA40`
/// point test is `// inferred:` from the sibling probe, and the `+0x28` slot's
/// role is inferred as the segment frame step.
pub unsafe fn da_en_hanachan_execute_state_walk(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let reached = platform::in_frame(rel(0x80A7_0EB0u32), || wiggler_turn_heading_toward_side_target_80a70eb0(actor));
    platform::in_frame(rel(0x80A7_0F40u32), || wiggler_set_velocity_from_heading_80a70f40(actor));
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let mut contact = false;
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
        if platform::in_frame(rel(0x80A7_0FE0u32), || wiggler_forward_ledge_probe_80a70fe0(actor)) != 0 {
            contact = true;
        }
    }

    // observed: the probe point is the signed {+1, -1} entry of the side
    // table, converted from `int` to `f32` by the usual 2^52 bias trick.
    let side = act.facing() as usize;
    let sign = crate::game::layouts::AgTblDat8042c1a0::at(DAT_8042C1A0).item_0_u8((side) as usize) as i8;
    let mut probe = GuestLocal::new([0u32; 4]);
    probe[0] = (sign as f32).to_bits();

    if reached
        && (contact
            || call2(
                D_BC_CHECK_WALL,
                act.bc().addr,
                probe.as_mut_ptr() as u32,
            ) != 0)
    {
        act.set_facing(act.facing() ^ 1);
        wiggler.set_turn_speed(-wiggler.turn_speed());
    }

    let frame = ro_f32(STR_A_FF) as f64;
    let count = wiggler.extra_segment_count() + 1;
    let mut segment = wiggler.head_addr() as usize;
    let mut previous = 0usize;
    let mut index = 0i32;
    while index < count {
        let vtable = platform::read_u32(segment) as usize;
        call3_f64(
            platform::read_u32(vtable + vslot::D_HANA_BODY_BASE_MOVE_PROC) as usize,
            frame,
            segment as u32,
            previous as u32,
        );
        previous = segment;
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }

    let drop = body.pos().z() - ro_f32(F_1500);
    let mut segment = wiggler.head_addr() as usize;
    let mut index = 0i32;
    while index < count {
        DHanaBodyBase::at(segment).pos().set_z(DHanaBodyBase::at(segment).pos().z() - drop);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Initializes the Angry state. It re-binds the walk_angly clips, spawns the petal effect at
/// effect_pos, zeroes the three velocity components and grow_index, scales turn_speed and
/// turn_timer by 1.5 and returns the actor to phase 1.
///
/// # Original
/// - Ghidra: `FUN_80a71c60` at `0x80A71C60` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71c60_FUN_80a71c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the effect position at `+0x780`.
///
/// # Side effects
/// Binds every segment's clip, spawns one effect and writes five actor fields.
///
/// # Safety
/// The chain and the effect manager (`0x8016C890`) must be valid.
///
/// # Confidence
/// high - every call, constant and store is explicit.
pub unsafe fn da_en_hanachan_initialize_state_angry(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // The callee's guest calls run one original frame lower, as in the
    // original, so `mEf::createEffect` below sees the same stack leftovers.
    platform::call1(rel(0x80A7_1700usize), actor as u32);

    // The original's slot `r1 + 8`.
    let mut position = crate::platform::GuestLocal::at_frame(
        8,
        [
            wiggler.effect_pos().x().to_bits(),
            wiggler.effect_pos().y().to_bits(),
            wiggler.effect_pos().z().to_bits(),
        ],
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_HANAPETAL) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    // observed: the two integer-to-float conversions use the 2^52 bias and the
    // 1.5 scale at 0x80B2DBAC.
    let rate = ro_f32(F_1_5);
    let turn = wiggler.turn_speed() as f32 * rate;
    let timer = wiggler.turn_timer() as f32 * rate;

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
    wiggler.set_grow_index(0 as i32);
    wiggler.set_turn_speed(turn as i32);
    wiggler.set_turn_timer(timer as i32);
    act.set_action_state(1 as u32);
}

/// Dush state update. It runs the same heading, ground and segment steps as the Walk update; while
/// turn_countdown is positive the side reverses at a ledge or wall once the turn has finished, and
/// when the countdown runs out the side reverses only if it differs from the live side before the
/// countdown is reloaded to 75.
///
/// # Original
/// - Ghidra: `FUN_80a71f40` at `0x80A71F40` (520 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71f40_FUN_80a71f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the countdown at `+0x944`.
///
/// # Side effects
/// Writes `+0x348`, `+0x924`, `+0x944` and `+0xEC`; one virtual and one `f32`
/// store per segment.
///
/// # Safety
/// Same requirements as [`da_en_hanachan_execute_state_walk`]; `+0x944` must be mapped.
///
/// # Confidence
/// medium - the countdown and both flips are literal; the `+0x28` slot role is
/// `// inferred:` from the sibling handler.
pub unsafe fn da_en_hanachan_execute_state_dush(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let reached = platform::in_frame(rel(0x80A7_0EB0u32), || wiggler_turn_heading_toward_side_target_80a70eb0(actor));
    platform::in_frame(rel(0x80A7_0F40u32), || wiggler_set_velocity_from_heading_80a70f40(actor));
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let mut contact = false;
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
        if platform::in_frame(rel(0x80A7_0FE0u32), || wiggler_forward_ledge_probe_80a70fe0(actor)) != 0 {
            contact = true;
        }
    }

    if reached {
        let remaining = wiggler.turn_countdown().wrapping_sub(1);
        wiggler.set_turn_countdown(remaining);
        if remaining < 1 {
            let live_side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr);
            if act.facing() as u32 != live_side {
                act.set_facing(act.facing() ^ 1);
                wiggler.set_turn_speed(wiggler.turn_speed().wrapping_neg());
            }
            wiggler.set_turn_countdown(0x4B);
        } else {
            let side = act.facing() as usize;
            let sign = crate::game::layouts::AgTblDat8042c1a0::at(DAT_8042C1A0).item_0_u8((side) as usize) as i8;
            let mut probe = GuestLocal::at_frame(8, [0u32; 1]);
            probe[0] = (sign as f32).to_bits();

            if contact
                || call2(
                    D_BC_CHECK_WALL,
                    act.bc().addr,
                    probe.as_mut_ptr() as u32,
                ) != 0
            {
                act.set_facing(act.facing() ^ 1);
                wiggler.set_turn_speed(wiggler.turn_speed().wrapping_neg());
            }
        }
    }

    let frame = ro_f32(STR_A_FF) as f64;
    let mut segment = wiggler.head_addr() as usize;
    let mut previous = 0usize;
    let mut index = 0i32;
    while index < wiggler.extra_segment_count().wrapping_add(1) {
        let vtable = platform::read_u32(segment) as usize;
        call3_f64(
            platform::read_u32(vtable + vslot::D_HANA_BODY_BASE_MOVE_PROC) as usize,
            frame,
            segment as u32,
            previous as u32,
        );
        previous = segment;
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }

    let drop = body.pos().z() - ro_f32(F_1500);
    let mut segment = wiggler.head_addr() as usize;
    let mut index = 0i32;
    while index < wiggler.extra_segment_count().wrapping_add(1) {
        DHanaBodyBase::at(segment).pos().set_z(DHanaBodyBase::at(segment).pos().z() - drop);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}


/// Registers the six states Walk, Angry, Dush, Down, Recover and DieFall with their names and
/// callbacks. DieFall also gets its own death table, the shared teardown callback and one extra
/// descriptor word.
///
/// # Original
/// - Ghidra: `FUN_80a729e0` at `0x80A729E0` (1,228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a729e0_FUN_80a729e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates six `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - six distinct `daEnHanachan_c::StateID_*` strings.
pub unsafe fn register_hanachan_states() {
    register_state(
        rel(0x80B7_29D8),
        rel(STATE_WALK as usize),
        rel(STR_DA_EN_HANACHAN_C_STATE_ID_WALK as usize), // s__daEnHanachan_c__StateID_Walk_ + 1
        rel(0x80B4_B47C),
        rel(0x80B4_B2B0),
        rel(0x80A7_2EB0),
        None,
    );
    register_state(
        rel(0x80B7_2A18),
        rel(STATE_ANGRY as usize),
        rel(STR_DA_EN_HANACHAN_C_STATE_ID_ANGRY as usize), // StateID_Angry
        rel(0x80B4_B47C),
        rel(0x80B4_B2D4),
        rel(0x80A7_2EB0),
        None,
    );
    register_state(
        rel(0x80B7_2A58),
        rel(STATE_DUSH as usize),
        rel(STR_DA_EN_HANACHAN_C_STATE_ID_DUSH as usize), // StateID_Dush
        rel(0x80B4_B47C),
        rel(0x80B4_B2F8),
        rel(0x80A7_2EB0),
        None,
    );
    register_state(
        rel(0x80B7_2A98),
        rel(STATE_DOWN as usize),
        rel(STR_DA_EN_HANACHAN_C_STATE_ID_DOWN as usize), // StateID_Down
        rel(0x80B4_B47C),
        rel(0x80B4_B31C),
        rel(0x80A7_2EB0),
        None,
    );
    register_state(
        rel(0x80B7_2AD8),
        rel(STATE_RECOVER as usize),
        rel(STR_DA_EN_HANACHAN_C_STATE_ID_RECOVER as usize), // StateID_Recover
        rel(0x80B4_B47C),
        rel(0x80B4_B340),
        rel(0x80A7_2EB0),
        None,
    );
    register_state(
        rel(0x80B7_2B18),
        rel(0x80B7_2B24),
        rel(STR_DA_EN_HANACHAN_C_STATE_ID_DIE_FALL as usize), // StateID_DieFall
        rel(0x80B4_B448),
        rel(0x80B4_B364),
        rel(0x80A7_2F10),
        Some(call0_ret_u32(rel(0x80A7_2F70))),
    );
}

/// Constructs the actor: allocates it, runs the base constructor, builds the root segment and
/// attaches its body, sets up the render heap, the two collision blocks, the effect object and the
/// slot array. Returns the new actor, or zero when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a70500` at `0x80A70500` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70500_FUN_80a70500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size and every vtable are constants.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x988` bytes, attaches one segment body, and creates one
/// five-element container.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL image
/// mapped at the synthetic base.
///
/// # Confidence
/// high - size, vtable stores and every field initialiser are explicit; the
/// class label is `// inferred:` from the shared chain layout.
pub unsafe fn da_en_hanachan_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x988) as usize;
    let hanachan = DaEnHanachan::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(VTABLE_SEGMENTED_988));
        call1(D_HEAP_ALLOCATOR_CT, DaEnHanachan::at(base).render_heap_addr());

        // observed: the three words copied into the first segment are read
        // from the freshly allocated (zeroed) position fields.
        let z = DBaseActor::at(base).pos().z().to_bits();
        let y = DBaseActor::at(base).pos().y().to_bits();
        let x = DBaseActor::at(base).pos().x().to_bits();

        platform::write_u32(DaEnHanachan::at(base).head_addr() as usize, VTABLE_SEGMENT_ROOT);
        DaEnHanachan::at(base).set_unk_548(0);
        call1(MDL_CT, hanachan.unk_54c_addr());
        call1(FANM_CT, (base + DaEnHanachan::OFFSET_UNK_58C) as u32);
        DaEnHanachan::at(base).set_unk_58c(rel(VTABLE_GURU_ROTATE));
        DaEnHanachan::at(base).root_pos().set_x(f32::from_bits(x));
        DaEnHanachan::at(base).root_pos().set_y(f32::from_bits(y));
        DaEnHanachan::at(base).root_pos().set_z(f32::from_bits(z));
        DaEnHanachan::at(base).root_ang().set_x(0);
        DaEnHanachan::at(base).root_ang().set_y(0);
        DaEnHanachan::at(base).root_ang().set_z(0);
        call1(D_CC_CT, hanachan.unk_608_addr());
        call1(D_CC_CT, hanachan.unk_6ac_addr());

        DaEnHanachan::at(base).set_unk_768(base as u32);
        DaEnHanachan::at(base).set_unk_76c(1);
        DaEnHanachan::at(base).set_unk_774(0);
        DaEnHanachan::at(base).set_unk_778(ro_u32(F_0));
        DaEnHanachan::at(base).set_unk_77c(0);

        // observed: attach the first segment body to the root transform.
        call4_f64(
            D_HANA_BODY_BASE_SET_POS_ANGLE,
            read_f32(DAT_8042C5C8) as f64,
            DaEnHanachan::at(base).head_addr(),
            DaEnHanachan::at(base).root_pos().addr,
            DaEnHanachan::at(base).root_ang().addr,
        );
        platform::write_u32(DaEnHanachan::at(base).head_addr() as usize, VTABLE_SEGMENT_BODY);

        call1(FANM_CT, (base + DaEnHanachan::OFFSET_UNK_7BC) as u32);
        DaEnHanachan::at(base).set_unk_7bc(rel(VTABLE_SEGMENT_AUX));
        call1(EFFECT_CT, (base + DaEnHanachan::OFFSET_UNK_7F4) as u32);
        DaEnHanachan::at(base).set_unk_7f4(DAT_80329958);

        DaEnHanachan::at(base).set_unk_908(0);
        DaEnHanachan::at(base).set_unk_90c(0);
        DaEnHanachan::at(base).set_unk_910(0);
        DaEnHanachan::at(base).set_unk_911(0);
        DaEnHanachan::at(base).set_unk_914(0);
        DaEnHanachan::at(base).set_unk_918(0);
        DaEnHanachan::at(base).set_segment_container(0);

        // observed: five-slot container of 0xC-byte elements.
        call5(
            CONSTRUCT_ARRAY,
            DaEnHanachan::at(base).slot_array_addr(),
            rel(DAT_80A2FC50) as u32,
            rel(FN_80A00200) as u32,
            0xC,
            5,
        );
    }
    base
}

/// Rebuilds the actor's render list: opens the render heap frame, runs the segment builder, runs
/// two per-segment helpers and closes the frame.
///
/// # Original
/// - Ghidra: `FUN_80a70770` at `0x80A70770` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70770_FUN_80a70770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x988`-byte actor.
///
/// # Side effects
/// Calls five helpers, two of them translated here ([`wiggler_run_segment_hooks_80a70a70`] and
/// [`wiggler_create_segment_container_80a70b00`]).
///
/// # Safety
/// The actor and its render holder must be valid.
///
/// # Confidence
/// high - the five-call sequence is explicit; the first callee keeps its
/// Ghidra argument count.
pub unsafe fn wiggler_init_heap_and_segments_80a70770(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    call6(
        M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT,
        wiggler.render_heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
        0,
    );
    // unknown: 0x80A707E0 allocates one 0x278-byte object per missing segment,
    // but its export has removed unreachable blocks and GQR artefacts.
    call1(rel(FN_80A707E0), actor as u32);
    crate::platform::call1(crate::platform::rel(0x80A7_0A70usize), actor as u32);
    crate::platform::call1(crate::platform::rel(0x80A7_0B00usize), actor as u32);
    call1(
        M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT,
        wiggler.render_heap_addr(),
    );
}

/// For every segment, runs its model hook with the render heap and then its advance hook.
///
/// # Original
/// - Ghidra: `FUN_80a70a70` at `0x80A70A70` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70a70_FUN_80a70a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
///
/// # Side effects
/// Two virtual calls per segment; no direct stores.
///
/// # Safety
/// Every segment must have a valid vtable and a valid `+0x238` link (the last
/// link may be null only if the loop stops before reading it).
///
/// # Confidence
/// high - loop bound, both slots and the `+0x238` step are explicit.
pub unsafe fn wiggler_run_segment_hooks_80a70a70(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let count = wiggler.extra_segment_count() + 1;
    let mut segment = wiggler.head_addr() as usize;
    let mut index = 0;
    while index < count {
        let vtable = platform::read_u32(segment) as usize;
        call2(
            platform::read_u32(vtable + vslot::D_HANA_BODY_BASE_LOAD_BIND_ASSETS) as usize,
            segment as u32,
            wiggler.render_heap_addr(),
        );
        call1(platform::read_u32(vtable + vslot::D_HANA_BODY_BASE_ANIM_SPEED_ZERO) as usize, segment as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Creates the slot container for the chain, one element per segment including the root, and stores
/// its handle in segment_container.
///
/// # Original
/// - Ghidra: `FUN_80a70b00` at `0x80A70B00` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70b00_FUN_80a70b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root whose `+0x540` word is the extra-segment count.
///
/// # Side effects
/// Allocates memory, writes `+0x91C`.
///
/// # Safety
/// The allocator and container constructor must be valid.
///
/// # Confidence
/// high - the size expression and the five constructor arguments are explicit.
pub unsafe fn wiggler_create_segment_container_80a70b00(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let count = wiggler.extra_segment_count() + 1;
    let raw = call1(NWA, count as u32 * 0xC + 0x10);
    let container = call5(
        CONSTRUCT_NEW_ARRAY,
        raw,
        rel(DAT_80A2FC50) as u32,
        rel(FN_80A00200) as u32,
        0xC,
        count as u32,
    );
    wiggler.set_segment_container(container);
}

/// Teardown: in mode 2 it clears the two collision blocks of every segment, then runs the base
/// teardown with the same mode.
///
/// # Original
/// - Ghidra: `FUN_80a70bd0` at `0x80A70BD0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70bd0_FUN_80a70bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
/// * `mode` - teardown mode forwarded to `0x80095480`.
///
/// # Side effects
/// Resets two blocks per segment and calls the base teardown.
///
/// # Safety
/// Every segment must be live while the loop runs.
///
/// # Confidence
/// high - the mode guard, the loop and the forwarded call are explicit.
pub unsafe fn da_en_hanachan_post_execute(actor: usize, mode: u32) {
    let wiggler = DaEnHanachan::at(actor);
    if mode == 2 {
        let count = wiggler.extra_segment_count() + 1;
        let mut segment = wiggler.head_addr() as usize;
        let mut index = 0;
        while index < count {
            call1(D_CC_CLEAR, (segment + 0xC4) as u32);
            call1(D_CC_CLEAR, (segment + 0x168) as u32);
            segment = DHanaBodyBase::at(segment).next() as usize;
            index += 1;
        }
    }
    call2(D_EN_POST_EXECUTE, actor as u32, mode);
}

/// Turns the heading one step toward the target for the current side and returns true once the
/// heading has reached the target.
///
/// # Original
/// - Ghidra: `FUN_80a70eb0` at `0x80A70EB0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70eb0_FUN_80a70eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x348` variant byte selects the table entry.
///
/// # Returns
/// `true` when the angle reached (or passed) the target this frame.
///
/// # Side effects
/// Writes the angle at `+0x102`.
///
/// # Safety
/// The two tables must be readable; they are module data.
///
/// # Confidence
/// high - the two table reads, the clamp and the `abs` helper are explicit.
pub unsafe fn wiggler_turn_heading_toward_side_target_80a70eb0(actor: usize) -> bool {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let index = act.facing() as usize * 2;
    let target = read_i16(rel(DAT_80B2DAE4) + index);

    let stepped = body.angle().y().wrapping_add(read_i16(rel(DAT_80B2DAE8) + index));
    body.angle().set_y(stepped as i16);

    // observed: 0x802DE514 is the integer absolute value.
    let target_abs = call1(ABS, target as i32 as u32) as i32;
    let current_abs = call1(ABS, body.angle().y() as i32 as u32) as i32;
    if target_abs <= current_abs {
        body.angle().set_y(target as i16);
    }
    target_abs <= current_abs
}

/// Forward ledge probe. It checks the ground ahead of the actor, reaching less far when the
/// controller's marker is present, and returns 1 when no ground is found or the ground is more than
/// 14 units below the actor; otherwise it returns 0.
///
/// # Original
/// - Ghidra: `FUN_80a70fe0` at `0x80A70FE0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70fe0_FUN_80a70fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that wants to step forward.
///
/// # Returns
/// `1` when the step is allowed, `0` when the ground drops away.
///
/// # Side effects
/// Calls one list virtual, one probe, and writes a 3-word position buffer.
///
/// # Safety
/// The `+0x394` controller and its list must have valid vtables.
///
/// # Confidence
/// medium - the probe and both thresholds are explicit; the marker test's
/// gameplay meaning is `// inferred:`.
pub unsafe fn wiggler_forward_ledge_probe_80a70fe0(actor: usize) -> u32 {
    let multi = DActorMultiState::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let controller = (multi.state_mgr_addr() as usize) as usize;
    let list = call1(
        vmethod(controller, 0, 0x28),
        controller as u32,
    ) as usize;
    let marked = call2(
        vmethod(list, 0, 0x14),
        list as u32,
        rel(STATE_WALK_2) as u32,
    );

    let variant = act.facing() as usize;
    let probe_x = if marked != 0 {
        body.pos().x() + crate::game::layouts::AgTblF10::at(rel(F_10)).item_0_f32((variant) as usize)
    } else {
        body.pos().x() + crate::game::layouts::AgTblF14::at(rel(F_14)).item_0_f32((variant) as usize)
    };
    let probe_y = ro_f32(F_4) + body.pos().y();

    let mut position = GuestLocal::at_frame(0x10, [0u32; 3]);
    position[0] = probe_x.to_bits();
    position[1] = probe_y.to_bits();
    position[2] = body.pos().z().to_bits();

    let mut height = GuestLocal::at_frame(0xC, [ro_f32(F_0).to_bits()]);
    let mut hit = GuestLocal::at_frame(8, [0xFFFF_FFFFu32]);
    let probed = call6(
        D_BC_CHECK_GROUND,
        position.as_mut_ptr() as u32,
        height.as_mut_ptr() as u32,
        hit.as_mut_ptr() as u32,
        act.layer() as u32,
        1,
        0xFFFF_FFFF,
    );

    let ground = f32::from_bits(height[0]);
    if probed != 0 && body.pos().y() - ro_f32(F_14_2) <= ground {
        return 0;
    }
    1
}

/// Landing handler. When the falling body lands on this actor it runs the landing hooks on both
/// bodies and switches to the Angry state if the controller's list carries the marker; otherwise it
/// runs the standard collision response.
///
/// # Original
/// - Ghidra: `FUN_80a71290` at `0x80A71290` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71290_FUN_80a71290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that is falling.
/// * `info` - collision info record (flag at `+0x18`, Y offset at `+0x20`).
/// * `collision` - collision record whose word at `+4` is the other actor.
///
/// # Side effects
/// Four virtual calls on success, one base call on failure, and a state switch.
///
/// # Safety
/// All three pointers and both vtables must be valid.
///
/// # Confidence
/// medium - the height test and calls are explicit; the virtual slot names are
/// `// inferred:` from the neighbouring handlers.
pub unsafe fn da_en_hanachan_normal_vs_yoshi_hit_check(actor: usize, info: usize, collision: usize) {
    let info_obj = WigglerInfo::at(info);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    let other = platform::read_u32(collision + 4) as usize;

    let mut landed = false;
    if info_obj.unk_18() == 1 {
        let bottom = body.pos().y() + info_obj.unk_20();
        if bottom - ro_f32(F_1) <= DBaseActor::at(other).pos().y() {
            landed = true;
        }
    }

    if landed {
        // observed: the vtable is loaded again before each of the four calls.
        call1(vmethod(actor, DActor::OFFSET_VPTR, vslot::D_EN_ARM_BOYO_SCALE), actor as u32);
        call2(
            vmethod(actor, DActor::OFFSET_VPTR, vslot::D_EN_FORWARD_SHARED_STUB_24C),
            actor as u32,
            other as u32,
        );
        call2(
            vmethod(actor, DActor::OFFSET_VPTR, vslot::DA_EN_HANACHAN_FORWARD_TO_STATE_MGR),
            actor as u32,
            other as u32,
        );

        let controller = (multi.state_mgr_addr() as usize) as usize;
        let list = call1(
            vmethod(controller, 0, 0x28),
            controller as u32,
        ) as usize;
        let marked = call2(
            vmethod(list, 0, 0x14),
            list as u32,
            rel(STATE_WALK_2) as u32,
        );
        if marked != 0 {
            call2(
                vmethod(actor, DActor::OFFSET_VPTR, vslot::D_ACTOR_HAND_OFF_TO_MEMBER),
                actor as u32,
                rel(STATE_ANGRY_2) as u32,
            );
        }
    } else {
        // observed: the branch reaches the call with r4/r5 still this body's
        // `info`/`collision`; 0x80095C80 reads `collision + 4`.
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, actor as u32, info as u32, collision as u32);
    }
}

/// Body contact handler. Each contact kind has a short cooldown counter; when it is zero the
/// counter is set to 8, the actor runs its landing hook, the other body takes a response and a
/// speed blend, and the actor switches to Angry if the marker is present. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a713b0` at `0x80A713B0` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a713b0_FUN_80a713b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that was hit.
/// * `_unused` - second argument; the original never reads it.
/// * `collision` - collision record whose word at `+4` is the other actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Arms one `i16` counter, calls four virtual slots and may switch state.
///
/// # Safety
/// Both actors and their vtables must be valid; `+0x504` must have room for
/// `2 * id` bytes.
///
/// # Confidence
/// medium - every call and store is explicit; the counter's gameplay meaning
/// is `// inferred:` as a per-body bounce cooldown.
pub unsafe fn da_en_hanachan_hit_callback_hip_attk(actor: usize, _unused: u32, collision: usize) -> u32 {
    let multi = DActorMultiState::at(actor);
    let other = platform::read_u32(collision + 4) as usize;

    let name = call1(
        vmethod(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    // observed: the class-name byte is sign-extended (the export types it as
    // `char`) and doubles as a small per-body index.
    let index = platform::read_u8(name) as i8 as isize;
    let counter = (actor as isize + 0x504 + index * 2) as usize;

    if platform::read_u16(counter) == 0 {
        // observed: the original re-fetches the name before arming the counter.
        let name = call1(
            vmethod(other, 0x60, 0x6C),
            other as u32,
        ) as usize;
        let index = platform::read_u8(name) as i8 as isize;
        platform::write_u16((actor as isize + 0x504 + index * 2) as usize, 8);

        // observed 0x80A71448, 0x80A714C8: the vtable is loaded again before each call.
        call1(vmethod(actor, DActor::OFFSET_VPTR, vslot::D_EN_ARM_BOYO_SCALE), actor as u32);
        call2(
            vmethod(actor, DActor::OFFSET_VPTR, vslot::DA_EN_HANACHAN_FORWARD_TO_STATE_MGR),
            actor as u32,
            other as u32,
        );

        let other_vtable = platform::read_u32(other + DActor::OFFSET_VPTR) as usize;
        call6_f64x2(
            platform::read_u32(other_vtable + 0x3FC) as usize,
            ro_f32(F_4_281) as f64,
            DBaseActor::at(other).forward_speed() as f64,
            other as u32,
            1,
            0,
            0,
        );

        let controller = (multi.state_mgr_addr() as usize) as usize;
        let list = call1(
            vmethod(controller, 0, 0x28),
            controller as u32,
        ) as usize;
        let marked = call2(
            vmethod(list, 0, 0x14),
            list as u32,
            rel(STATE_WALK_2) as u32,
        );
        if marked != 0 {
            call2(
                vmethod(actor, DActor::OFFSET_VPTR, vslot::D_ACTOR_HAND_OFF_TO_MEMBER),
                actor as u32,
                rel(STATE_ANGRY_2) as u32,
            );
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 17a. Chain-actor handler tail (`0x80A71820..0x80A72500`)
// ---------------------------------------------------------------------------

/// Sets up the attack box: writes the attack descriptor (turn speed signed by side) into the
/// collider and gives each segment two fixed offset vectors.
///
/// # Original
/// - Ghidra: `FUN_80a71820` at `0x80A71820` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71820_FUN_80a71820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the side byte at `+0x348`, the physics object
///   at `+0x1EC` and the segment chain at `+0x540`/`+0x544`.
///
/// # Side effects
/// Writes the `+0x920..+0x934` block, calls the attack binder and two segment
/// binders per segment.
///
/// # Safety
/// Every segment and the physics object must be valid; `+0x500` and the
/// per-segment buffers must be writable.
///
/// # Confidence
/// high - every store and call is explicit; the two segment binders keep
/// addresses because their names are outside the export.
pub unsafe fn wiggler_setup_bg_collision_and_turn_fields_80a71820(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let act = DActor::at(actor);
    // observed: the side byte indexes the signed {+1, -1} table at 0x8042C1A0.
    let side = act.facing() as usize;
    let sign = crate::game::layouts::AgTblDat8042c1a0::at(DAT_8042C1A0).item_0_u8((side) as usize) as i8 as i32;
    let turn = platform::read_i32(rel(DAT_80B2DAF0));

    wiggler.set_unk_920(platform::read_u32(rel(DAT_80B2DAEC)));
    wiggler.set_turn_timer(0xA000 as i32);
    wiggler.set_unk_928(platform::read_u32(rel(DAT_80B2DAF4)));
    wiggler.set_unk_92c(0);
    wiggler.set_unk_934(0x4000);
    wiggler.set_turn_speed(turn.wrapping_mul(sign));

    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        (actor + DaEnHanachan::OFFSET_UNK_920) as u32,
        0,
        (actor + DaEnHanachan::OFFSET_UNK_92C) as u32,
    );

    let mut segment = wiggler.head_addr() as usize;
    let count = wiggler.extra_segment_count();
    let mut index = 0i32;
    while index < count + 1 {
        call2(FN_800B66F0, segment as u32, rel(DAT_80B2DB04) as u32);
        call2(FN_800B6790, segment as u32, rel(DAT_80B2DB28) as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Recomputes each segment's two hit offsets from the segment's position and its owner's position.
///
/// # Original
/// - Ghidra: `FUN_80a71910` at `0x80A71910` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71910_FUN_80a71910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root; only `+0x540` and `+0x544` are read.
///
/// # Side effects
/// Writes four `f32` fields per segment.
///
/// # Safety
/// The chain and every `+0x224` owner must be valid pointers.
///
/// # Confidence
/// high - the arithmetic and the two output pairs are literal.
pub unsafe fn wiggler_recompute_segment_offsets_80a71910(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let mut segment = wiggler.head_addr() as usize;
    let count = wiggler.extra_segment_count();
    let mut index = 0i32;
    while index < count + 1 {
        let owner = DHanaBodyBase::at(segment).owner() as usize;

        DHanaBodyBase::at(segment).set_unk_e0(DHanaBodyBase::at(segment).pos().x() + DHanaBodyBase::at(segment).unk_214() - DBaseActor::at(owner).pos().x());
        DHanaBodyBase::at(segment).set_unk_e4(DHanaBodyBase::at(segment).pos().y() + DHanaBodyBase::at(segment).unk_218() - DBaseActor::at(owner).pos().y());
        DHanaBodyBase::at(segment).set_unk_184(DHanaBodyBase::at(segment).pos().x() + DHanaBodyBase::at(segment).unk_21c() - DBaseActor::at(owner).pos().x());
        DHanaBodyBase::at(segment).set_unk_188(DHanaBodyBase::at(segment).pos().y() + DHanaBodyBase::at(segment).unk_220() - DBaseActor::at(owner).pos().y());

        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Releases the two collision blocks of every segment.
///
/// # Original
/// - Ghidra: `FUN_80a719a0` at `0x80A719A0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a719a0_FUN_80a719a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
///
/// # Side effects
/// Two release calls per segment.
///
/// # Safety
/// Both embedded containers must be initialised on every segment.
///
/// # Confidence
/// high - the loop and both call sites are literal.
pub unsafe fn wiggler_release_collision_blocks_80a719a0(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let mut segment = wiggler.head_addr() as usize;
    let count = wiggler.extra_segment_count();
    let mut index = 0i32;
    while index < count + 1 {
        call1(D_CC_RELEASE, (segment + 0xC4) as u32);
        call1(D_CC_RELEASE, (segment + 0x168) as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 17b. `daEnHanachan_c` state callbacks and class helpers
//      (`0x80A72EB0..0x80A744D0`)
// ---------------------------------------------------------------------------

/// Shared state callback: destroys the state object, frees it when the release flag is positive,
/// and returns it.
///
/// # Original
/// - Ghidra: `FUN_80a72eb0` at `0x80A72EB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72eb0_FUN_80a72eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object; `0` is returned untouched.
/// * `mode` - release flag forwarded from the engine; `> 0` frees the object.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// Destroys the state object and may free it.
///
/// # Safety
/// `state` must either be `0` or a live state object.
///
/// # Confidence
/// high - three stores and two calls, byte for byte with the table's use.
pub unsafe fn s_f_state_id_da_en_hanachan_destruct(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(S_STATE_ID_DT, state, 0);
        if mode > 0 {
            call1(DL, state);
        }
    }
    state
}

/// DieFall state callback: the same destroy-and-maybe-free step as the shared state callback.
///
/// # Original
/// - Ghidra: `FUN_80a72f10` at `0x80A72F10` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72f10_FUN_80a72f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object; `0` is returned untouched.
/// * `mode` - release flag; `> 0` frees the object.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// Destroys the state object and may free it.
///
/// # Safety
/// `state` must either be `0` or a live state object.
///
/// # Confidence
/// high - identical body to [`s_f_state_id_da_en_hanachan_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_hanachan_destruct(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(S_STATE_ID_DT, state, 0);
        if mode > 0 {
            call1(DL, state);
        }
    }
    state
}

/// Returns the fixed extra descriptor word used by the DieFall registration.
///
/// # Original
/// - Ghidra: `FUN_80a72f70` at `0x80A72F70` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72f70_FUN_80a72f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single `li` result is printed verbatim.
pub unsafe fn return_data_80357bf4_80a72f70() -> u32 {
    0x8035_7BF4
}

/// Climbs up to five parent links and returns the last ancestor whose child reports a nonzero
/// result; if none does, it repeats the search from the fifth child.
///
/// # Original
/// - Ghidra: `FUN_80a73060` at `0x80A73060` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73060_FUN_80a73060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object whose `+0x30` link chain is probed.
///
/// # Returns
/// The highest probed object whose child passed the `+0xC` test, or the
/// recursion's result after five zero answers.
///
/// # Side effects
/// One virtual call per probed level.
///
/// # Safety
/// Each `+0x30` child must be a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are explicit.
pub unsafe fn s_f_state_virtual_id_da_en_hanachan_super_id(actor: usize) -> usize {
    let mut current = actor;
    let mut level = 0;
    while level < 5 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        // inferred: the child is still in r3 at the call site.
        if call1(platform::read_u32(vtable + 0x0C) as usize, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
        level += 1;
    }
    platform::in_frame(rel(0x80A7_3060u32), || s_f_state_virtual_id_da_en_hanachan_super_id(current))
}

/// Returns true when the class-name suffix of the object (after the last colon) equals the suffix
/// of the given name.
///
/// # Original
/// - Ghidra: `FUN_80a73140` at `0x80A73140` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73140_FUN_80a73140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose virtual slot `+0x20` returns its class name.
/// * `name` - candidate name; its `:`-suffix is compared.
///
/// # Returns
/// `true` when the suffixes are equal.
///
/// # Side effects
/// Two string scans and one comparison.
///
/// # Safety
/// Both strings must be NUL-terminated; `object`'s vtable must be valid.
///
/// # Confidence
/// high - the two `strrchr`/`strcmp` shapes match the helpers already named in
/// this file. `// observed:` the second `strrchr` result is used unchecked,
/// so a name without `:` compares from address `1`; the Rust keeps that.
pub unsafe fn s_f_state_id_da_en_hanachan_is_same_name(object: usize, name: usize) -> bool {
    let mut candidate = name;
    let colon = call2(STRRCHR, candidate as u32, 0x3A);
    if colon != 0 {
        candidate = colon as usize + 1;
    }

    let own = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let own_colon = call2(STRRCHR, own as u32, 0x3A);
    let compared = call2(STRCMP, (own_colon as usize + 1) as u32, candidate as u32);
    compared == 0
}

/// Forwards to the state's first interface entry, with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_80a73200` at `0x80A73200` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73200_FUN_80a73200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_guru_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn s_f_state_id_da_en_hanachan_execute_state(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Forwards to the state's second interface entry, with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_80a73230` at `0x80A73230` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73230_FUN_80a73230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_guru_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn s_f_state_id_da_en_hanachan_finalize_state(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}

// ---------------------------------------------------------------------------
// 102a. Chain-actor walk steps (`0x80A70E20..0x80A71F40`)
// ---------------------------------------------------------------------------

/// Reports whether the point's world x lies inside the stage's horizontal band, both ends
/// inclusive.
///
/// # Original
/// - Ghidra: `FUN_80a70e20` at `0x80A70E20` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70e20_FUN_80a70e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `point` - object the world-position query reads.
///
/// # Returns
/// `true` when the position is inside the stage band (both ends inclusive).
///
/// # Side effects
/// Two world-position queries; no writes.
///
/// # Safety
/// `point` must be a valid query object and the stage record at `0x80429E00`
/// must be mapped.
///
/// # Confidence
/// medium - the compare chain is literal, but the query's exact output layout
/// is only established to "word 0 is x".
pub unsafe fn wiggler_point_in_stage_band_80a70e20(point: usize) -> bool {
    let mut probe = GuestLocal::new([0u32; 6]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, probe.as_mut_ptr() as u32, point as u32);
    let x = f32::from_bits(probe[0]);

    // observed: identical call into a second buffer; its result is never read.
    let mut scratch = GuestLocal::new([0u32; 3]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, scratch.as_mut_ptr() as u32, point as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let scene_obj = WigglerScene::at(scene as usize);
    let origin = scene_obj.unk_38();
    let extent = scene_obj.unk_40();
    if x < origin {
        return false;
    }
    // observed: the export folds the upper test into a `countLeadingZeros`
    // idiom that yields "not (origin + extent < x)", i.e. the unordered case
    // also passes.
    !(x > origin + extent)
}

/// Recomputes the two horizontal velocity components from the heading and the speed.
///
/// # Original
/// - Ghidra: `FUN_80a70f40` at `0x80A70F40` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70f40_FUN_80a70f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the heading at `+0x102`, the speed at `+0x10C` and
///   the two output fields at `+0xE8`/`+0xF0`.
///
/// # Side effects
/// Writes `+0xE8` and `+0xF0`.
///
/// # Safety
/// The two trigonometric helpers must be callable.
///
/// # Confidence
/// medium - both stores and the `1/256` unit are literal; `0x80237C40` is
/// the cosine and `0x80237BD0` the sine (interleaved table at `0x802F74A0`).
pub unsafe fn wiggler_set_velocity_from_heading_80a70f40(actor: usize) {
    let body = DBaseActor::at(actor);
    // observed: `lfs 0x80B2DB80` / `psq_l f1,0(r4),1,qr3` / `fmuls` keep the
    // whole chain in single precision; GQR3 is 0x00050005 (u16), so the
    // halfword converts unsigned.
    let scaled = ro_f32(F_0_003906)
        * (body.angle().y() as u16) as f32;
    let speed = body.forward_speed();

    // observed: `0x80237C40` reads the interleaved table's odd entries (1.0 at
    // index 1), i.e. it is the cosine; `0x80237BD0` reads entry 0 (0.0), the sine.
    // Both take `f1` and return `f1` as single precision (`fabs`/`fmuls`/`fadds`
    // in their own bodies), and the results feed two `fmuls 0x10C` stores.
    let cosine = w141_cos16(scaled);
    let sine = w141_sin16(scaled);

    body.speed().set_z(speed * cosine);
    body.speed().set_x(speed * sine);
}

/// Starts the walk_normal clip on every segment and sets each segment's animation frame from a
/// fixed five-entry table.
///
/// # Original
/// - Ghidra: `FUN_80a715e0` at `0x80A715E0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a715e0_FUN_80a715e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair.
///
/// # Arguments
/// * `actor` - the live chain root (`r3`).
///
/// # Side effects
/// Binds one clip and one frame per segment, then closes the frame.
///
/// # Safety
/// `actor` must be the live chain actor and every segment holder must be
/// constructed.
///
/// # Confidence
/// high - the same five-frame loop and the same `walk_normal` binder are
/// already proven by `wiggler_big_start_walk_clips_80a10730`.
pub unsafe fn wiggler_start_walk_normal_clips_80a715e0(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    // observed: the five stack words the export encodes with the 2^52 bias.
    const FRAMES: [f32; 5] = [0.0, 0.0, 4.0, 8.0, 12.0];

    // observed: the array sits at `r1+8` and the last two bias doubles at
    // `r1+0x20`/`r1+0x28` of the original's frame (as in [`wiggler_start_walk_angly_clips_80a71700`]),
    // so they are written to the same slots.
    let frames = crate::platform::GuestLocal::at_frame(8, FRAMES);
    let bias = crate::platform::GuestLocal::at_frame(
        0x20,
        [0x4330_0000u32, 0x8000_000C, 0x4330_0000, 0x8000_0008],
    );
    let frame_base = frames.as_ptr();
    let _ = (frame_base, bias.as_ptr());

    let mut segment = wiggler.head_addr() as usize;
    let mut index = 0i32;
    while index < wiggler.extra_segment_count().wrapping_add(1) {
        // r29 walks the guest frame, including adjacent slots for extra segments.
        #[cfg(feature = "guest-memory")]
        let frame = platform::read_f32(
            (frame_base as u32).wrapping_add((index as u32).wrapping_mul(4)) as usize,
        );
        #[cfg(not(feature = "guest-memory"))]
        let Some(&frame) = FRAMES.get(index as usize) else {
            break;
        };
        // observed: `lfs f1,-0x2528(r31)`: the clip call gets the 0x80B2DAD8
        // constant; only `0x80168FE0` gets the frame.
        call3_f64(
            W121_FN_800B69F0,
            ro_f32(F_0) as f64,
            segment as u32,
            rel(STR_WALK_NORMAL) as u32,
        );
        call2_f64(FANM_SET_FRAME, frame as f64, (segment + 0x48) as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Starts the walk_angly clip on every segment and sets each segment's animation frame from its own
/// fixed five-entry table.
///
/// # Original
/// - Ghidra: `FUN_80a71700` at `0x80A71700` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71700_FUN_80a71700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair.
///
/// # Arguments
/// * `actor` - the live chain root (`r3`).
///
/// # Side effects
/// Binds one clip and one frame per segment, then closes the frame.
///
/// # Safety
/// Same requirements as [`wiggler_start_walk_normal_clips_80a715e0`].
///
/// # Confidence
/// high - identical flow to [`wiggler_start_walk_normal_clips_80a715e0`]; only the clip name and the four
/// bias-encoded frame words differ.
pub unsafe fn wiggler_start_walk_angly_clips_80a71700(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    // observed: `4503601774854144.0 - bias` through `4503601774854150.0 - bias`
    // in steps of two.
    const FRAMES: [f32; 5] = [0.0, 0.0, 2.0, 4.0, 6.0];

    // observed: the array sits at `r1+8` and the last two bias doubles at
    // `r1+0x20`/`r1+0x28` of the original's frame. They stay there as stack
    // leftovers that `mEf::createEffect` in [`da_en_hanachan_initialize_state_angry`] builds its effect
    // over, so they are written to the same slots.
    let frames = crate::platform::GuestLocal::at_frame(8, FRAMES);
    let bias = crate::platform::GuestLocal::at_frame(
        0x20,
        [0x4330_0000u32, 0x8000_0006, 0x4330_0000, 0x8000_0004],
    );
    let frame_base = frames.as_ptr();
    let _ = (frame_base, bias.as_ptr());

    let mut segment = wiggler.head_addr() as usize;
    let mut index = 0i32;
    while index < wiggler.extra_segment_count().wrapping_add(1) {
        // r29 walks the guest frame, including adjacent slots for extra segments.
        #[cfg(feature = "guest-memory")]
        let frame = platform::read_f32(
            (frame_base as u32).wrapping_add((index as u32).wrapping_mul(4)) as usize,
        );
        #[cfg(not(feature = "guest-memory"))]
        let Some(&frame) = FRAMES.get(index as usize) else {
            break;
        };
        // observed: `lfs f1,-0x2528(r31)`: the clip call gets the 0x80B2DAD8
        // constant; only `0x80168FE0` gets the frame.
        call3_f64(
            W121_FN_800B69F0,
            ro_f32(F_0) as f64,
            segment as u32,
            rel(STR_WALK_ANGLY) as u32,
        );
        call2_f64(FANM_SET_FRAME, frame as f64, (segment + 0x48) as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

// --- 134b.9 `0x80A707E0` chain-segment builder -------------------------------

/// Builds the extra segments: for each step counted by extra_segment_count it allocates one
/// segment, places it along x from root_pos (stepping by the side's direction times 10.4), copies
/// its angles and links it into the chain after the previous segment.
///
/// # Original
/// - Ghidra: `FUN_80a707e0` at `0x80A707E0` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a707e0_FUN_80a707e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the chain owner; `+0x348` side byte, `+0x540` slot count,
///   `+0x544` first link slot, `+0x5C4..+0x5CC` the segment cursor.
///
/// # Side effects
/// Allocates and initialises up to `+0x540` segment objects and rewrites the
/// `+0x238` links.
///
/// # Safety
/// `+0x540` must bound the allocated chain; the side byte must be `0` or `1`.
///
/// # Confidence
/// high - the body is literal from the raw stream; the incoming `r5` is dead
/// (the first use of the halfword is the `lhax` read of `0x80B2DAE4`), so the
/// signature takes only `actor`. `docs/SPEC_WAVE151_ENEMIES.md` guessed a
/// `u16` argument and a write-back there; the stream has neither.
pub unsafe fn wiggler_build_extra_segments_80a707e0(actor: usize) {
    let wiggler = DaEnHanachan::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let side = act.facing() as usize;
    let halved = (crate::game::layouts::AgTblH4000::at(rel(H_4000)).item_0_u16((side) as usize) as i16) / 2;

    let mut angles = GuestLocal::new([0u16; 3]);
    angles[1] = halved as u16;
    call4_f64(
        D_HANA_BODY_BASE_SET_POS_ANGLE,
        ro_f32(STR_A_FF) as f64,
        wiggler.head_addr(),
        body.pos().addr,
        angles.as_mut_ptr() as u32,
    );
    let doubled = halved.wrapping_mul(2) as u16;

    let mut x = wiggler.root_pos().x();
    let y = wiggler.root_pos().y();
    let z = wiggler.root_pos().z();
    let direction = crate::game::layouts::AgTblTable8042c1a0::at(TABLE_8042C1A0).item_0_u8((side ^ 1) as usize) as i8 as f32;
    let step = direction * ro_f32(STR_A_FF);
    let count = (wiggler.extra_segment_count() as u32) as i32;

    let mut link = wiggler.head_addr() as usize;
    for index in 0..count {
        x += step;
        let object = call1(NW, 0x278) as usize;
        if object != 0 {
            DHanaBodyBase::at(object).set_vtable(VTABLE_803158D8);
            DHanaBodyBase::at(object).set_unk_4(0);
            call1(MDL_CT, (object + 8) as u32);
            call1(FANM_CT, (object + 0x48) as u32);
            DHanaBodyBase::at(object).set_anim_vtable(rel(VTABLE_80B330E0));
            DHanaBodyBase::at(object).pos().set_x(x);
            DHanaBodyBase::at(object).pos().set_y(y);
            DHanaBodyBase::at(object).pos().set_z(z);
            DHanaBodyBase::at(object).angle().set_x(angles[0] as i16);
            DHanaBodyBase::at(object).angle().set_y(doubled as i16);
            DHanaBodyBase::at(object).angle().set_z(angles[2] as i16);
            call1(D_CC_CT, (object + 0xC4) as u32);
            call1(D_CC_CT, (object + 0x168) as u32);
            DHanaBodyBase::at(object).set_owner(actor as u32);
            DHanaBodyBase::at(object).set_unk_228(1);
            DHanaBodyBase::at(object).set_unk_230(0);
            DHanaBodyBase::at(object).set_unk_234(ro_f32(F_0));
            DHanaBodyBase::at(object).set_next(0);
            call4_f64(
                D_HANA_BODY_BASE_SET_POS_ANGLE,
                read_f32(F32_8042C5C8) as f64,
                object as u32,
                DHanaBodyBase::at(object).pos().addr,
                DHanaBodyBase::at(object).angle().addr,
            );
            DHanaBodyBase::at(object).set_vtable(VTABLE_80315840);
            DHanaBodyBase::at(object).set_unk_23c(0);
            DHanaBodyBase::at(object).set_unk_240(VTABLE_803295D8);
            DHanaBodyBase::at(object).set_unk_244(0);
            DHanaBodyBase::at(object).set_unk_248(0);
            call1(M_ALLOCATOR_CT, (object + 0x24C) as u32);
            DHanaBodyBase::at(object).set_unk_240(VTABLE_80329548);
            DHanaBodyBase::at(object).set_unk_268(0);
            DHanaBodyBase::at(object).set_unk_26c(ro_f32(F_NEG_1));
            // observed: `stw r28,0x270` - the slot index, not zero.
            DHanaBodyBase::at(object).set_unk_270(index as u32);
            DHanaBodyBase::at(object).set_unk_274(0);
            DHanaBodyBase::at(object).set_unk_275(0);
            DHanaBodyBase::at(object).set_unk_276(0);
        }
        DHanaBodyBase::at(link).set_next(object as u32);
        link = object;
    }
}
