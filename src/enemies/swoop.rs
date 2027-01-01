//! daEnBasa_c: the Basa swooping enemy (unit swoop, 33 functions). It is a dEn_c actor of 0x8A8 bytes with a wait model, a fly model and an eye model, each with its own clip and texture-pattern controllers.
//! Its states are Wait (0x80B6EC58), Drop (0x80B6EC98), Fly (0x80B6ECD8), Escape (0x80B6ED18) and GroupWait (0x80B6ED58), entered through the state vtable slot 0xD4.
//! Construction is da_en_basa_c_class_init_80a0a3c0; model loading is basa_load_wait_fly_eye_models_80a0a6c0 with basa_load_wait_model_and_clips_80a0a730, basa_load_fly_model_and_clips_80a0a8a0 and basa_load_eye_model_and_clips_80a0aa10.
//! Start at da_en_basa_execute_state_wait (wait handler) and da_en_basa_execute_state_group_wait (appear handler) for the wait and appear machines, then da_en_basa_initialize_state_fly, da_en_basa_execute_state_drop and da_en_basa_execute_state_fly for fly entry, dive and escape.
//! Target latching and side selection are in basa_copy_latched_slot_from_non_waiting_target_80a0b7f0, basa_latched_player_side_80a0b770 and basa_search_peer_by_key_recursive_80a0b8a0.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;

/// Module data at `0x80B6_ED58`.
const STATE_80B6ED58: usize = 0x80B6_ED58;
/// Module data at `0x80B3_4894`.
const STR_CLIP_WAIT: usize = 0x80B3_4894;
/// Module data at `0x80B2_AC64`.
const DATA_80B2AC64: usize = 0x80B2_AC64;
/// Module data at `0x80B2_AC34`.
const DATA_80B2AC34: usize = 0x80B2_AC34;
/// Module data at `0x80B3_48C0`.
const STR_EYE_WAIT_48C0: usize = 0x80B3_48C0;
/// Module data at `0x80B2_AC38`.
const DATA_80B2AC38: usize = 0x80B2_AC38;
/// Module data at `0x80B2_AC30`.
const DATA_80B2AC30: usize = 0x80B2_AC30;
/// Module data at `0x80B2_AC88`.
const DATA_80B2AC88: usize = 0x80B2_AC88;
/// Module data at `0x80B2_AC8C`.
const DATA_80B2AC8C: usize = 0x80B2_AC8C;
/// Module data at `0x80B6_EC98`.
const STATE_80B6EC98: usize = 0x80B6_EC98;
/// Module data at `0x80B3_48CC`.
const STR_EYE_FALL_48CC: usize = 0x80B3_48CC;
/// Module data at `0x80B2_AC90`.
const DATA_80B2AC90: usize = 0x80B2_AC90;
/// Module data at `0x80B2_AC94`.
const DATA_80B2AC94: usize = 0x80B2_AC94;
/// Module data at `0x80B6_ECD8`.
const STATE_80B6ECD8: usize = 0x80B6_ECD8;
/// Module data at `0x80B2_AC98`.
const DATA_80B2AC98: usize = 0x80B2_AC98;
/// Module data at `0x80B3_48AC`.
const STR_CLIP_FLY: usize = 0x80B3_48AC;
/// Module data at `0x80B3_48D8`.
const STR_EYE_FLY_48D8: usize = 0x80B3_48D8;
/// Module data at `0x80B2_AC00`.
const DATA_80B2AC00: usize = 0x80B2_AC00;
/// Module data at `0x80B2_AC9C`.
const DATA_80B2AC9C: usize = 0x80B2_AC9C;
/// Module data at `0x80B2_ACA0`.
const DATA_80B2ACA0: usize = 0x80B2_ACA0;
/// Module data at `0x80B6_ED18`.
const STATE_80B6ED18: usize = 0x80B6_ED18;
/// Module data at `0x80B2_AC2C`.
const DATA_80B2AC2C: usize = 0x80B2_AC2C;
/// Module data at `0x80B6_EC58`.
const TOKEN_80B6EC58: u32 = 0x80B6_EC58;
/// Module data at `0x80B6_EC98`.
const TOKEN_80B6EC98: u32 = 0x80B6_EC98;
/// Module data at `0x80B3_4878`.
const STR_BASABASA_4878: usize = 0x80B3_4878;
/// Module data at `0x80B3_4864`.
const STR_BASABASA_BRRES: usize = 0x80B3_4864;
/// Module data at `0x80B3_4884`.
const STR_BASABASA_WAIT_4884: usize = 0x80B3_4884;
/// Module data at `0x80B3_489C`.
const STR_BASABASA_FLY_489C: usize = 0x80B3_489C;
/// Module data at `0x80B3_48B0`.
const STR_EYE_MODEL: usize = 0x80B3_48B0;
/// Module data at `0x80B2_AC3C`.
const DATA_80B2AC3C: usize = 0x80B2_AC3C;
/// Module data at `0x80B2_AC40`.
const DATA_80B2AC40: usize = 0x80B2_AC40;
/// Module data at `0x80B2_AC44`.
const DATA_80B2AC44: usize = 0x80B2_AC44;
/// Module data at `0x80B2_AC48`.
const DATA_80B2AC48: usize = 0x80B2_AC48;
/// Module data at `0x80B2_AC4C`.
const DATA_80B2AC4C: usize = 0x80B2_AC4C;
/// Module data at `0x80B2_AC50`.
const DATA_80B2AC50: usize = 0x80B2_AC50;
/// Module data at `0x80B2_AC6C`.
const DATA_80B2AC6C: usize = 0x80B2_AC6C;
/// Module data at `0x80B2_AC70`.
const DATA_80B2AC70: usize = 0x80B2_AC70;
/// Module data at `0x80B2_AC74`.
const DATA_80B2AC74: usize = 0x80B2_AC74;
/// Module data at `0x80B6_EC58`.
const STATE_80B6EC58: usize = 0x80B6_EC58;
/// Module data at `0x8042_BB18`.
const DATA_8042BB18: usize = 0x8042_BB18;
/// Module data at `0x8042_C1A8`.
const TBL_8042C1A8: usize = 0x8042_C1A8;
/// Module data at `0x8042_9E00`.
const DATA_80429E00: usize = 0x8042_9E00;
/// Module data at `0x80B2_AC08`.
const DATA_80B2AC08: usize = 0x80B2_AC08;
/// Module data at `0x8042_BB18`.
const DATA_EXT_8042BB18: usize = 0x8042_BB18;
/// Module data at `0x8035_7BF4`.
const WORD_80357BF4: u32 = 0x8035_7BF4;
/// Module data at `0x8035_7BB4`.
const WORD_80357BB4: u32 = 0x8035_7BB4;
/// Module data at `0x80B3_48E8`.
const VTABLE_80B348E8: u32 = 0x80B3_48E8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: u32 = 0x8032_9548;
/// Module data at `0x8032_9958`.
const VTABLE_80329958: u32 = 0x8032_9958;
/// Module data at `0x8042_C1B0`.
const TBL_8042C1B0: usize = 0x8042_C1B0;
/// Module data at `0x80B2_AC78`.
const DATA_80B2AC78: usize = 0x80B2_AC78;
/// Module data at `0x80B2_AC7C`.
const DATA_80B2AC7C: usize = 0x80B2_AC7C;
/// Module data at `0x80B2_AC80`.
const DATA_80B2AC80: usize = 0x80B2_AC80;
/// Module data at `0x80B2_AC84`.
const DATA_80B2AC84: usize = 0x80B2_AC84;
use crate::game::layouts::{DActor, DActorMultiState, DBase, DBaseActor, DEn, DaEnBasa, SwoopObject, SwoopPeer};

/// `dBc_c::checkBg( float, float, unsigned char, unsigned char, unsigned long )`.
const D_BC_CHECK_BG: usize = 0x8007_09C0;
/// `m3d::scnLeaf_c::setPriorityDraw( int, int )`.
const SCN_LEAF_SET_PRIORITY_DRAW: usize = 0x8016_A2A0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_GROUP_WAIT: usize = STATE_80B6ED58;
const STR_WAIT: usize = STR_CLIP_WAIT;
const F_2: usize = DATA_80B2AC64;
const F_1: usize = DATA_80B2AC34;
const STR_EYE_WAIT: usize = STR_EYE_WAIT_48C0;
const F_0: usize = DATA_80B2AC38;
const F_24: usize = DATA_80B2AC30;
const F_80: usize = DATA_80B2AC88;
const F_128: usize = DATA_80B2AC8C;
const STATE_DROP: usize = STATE_80B6EC98;
const STR_EYE_FALL: usize = STR_EYE_FALL_48CC;
const F_NEG_2: usize = DATA_80B2AC90;
const F_40: usize = DATA_80B2AC94;
const STATE_FLY: usize = STATE_80B6ECD8;
const F_56: usize = DATA_80B2AC98;
const STR_FLY: usize = STR_CLIP_FLY;
const STR_EYE_FLY: usize = STR_EYE_FLY_48D8;
const F_1_2: usize = DATA_80B2AC00;
const F_NEG_0_08: usize = DATA_80B2AC9C;
const F_0_03125: usize = DATA_80B2ACA0;
const STATE_ESCAPE: usize = STATE_80B6ED18;
const F_32: usize = DATA_80B2AC2C;
const STATE_WAIT: u32 = TOKEN_80B6EC58;
const STATE_DROP_2: u32 = TOKEN_80B6EC98;
const STR_BASABASA: usize = STR_BASABASA_4878;
const STR_G3D_BASABASA_BRRES: usize = STR_BASABASA_BRRES;
const STR_BASABASA_WAIT: usize = STR_BASABASA_WAIT_4884;
const STR_BASABASA_FLY: usize = STR_BASABASA_FLY_489C;
const STR_BASA_EYE_LIGHT: usize = STR_EYE_MODEL;
const F_8: usize = DATA_80B2AC3C;
const F_NEG_8: usize = DATA_80B2AC40;
const F_7250: usize = DATA_80B2AC44;
const F_16: usize = DATA_80B2AC48;
const F_4: usize = DATA_80B2AC4C;
const F_NEG_4: usize = DATA_80B2AC50;
const F_0_2: usize = DATA_80B2AC6C;
const F_NEG_4_2: usize = DATA_80B2AC70;
const F_NEG_0_1875: usize = DATA_80B2AC74;
const STATE_WAIT_2: usize = STATE_80B6EC58;


/// Starts the wait animation on the body and eye models, unless the actor is already in its
/// group-wait state.
///
/// # Original
/// - Ghidra: `FUN_80a0b910` at `0x80A0B910` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b910_FUN_80a0b910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Drives the wait and eye holders and re-reads `+0x714`.
///
/// # Safety
/// Both holders, the eye controller and the `+0x394` sub-object must be valid.
///
/// # Confidence
/// medium - the bind sequence is literal; the two virtual slots (`+0x2C`,
/// `+0x14`) and the state word are identified by shape only.
pub unsafe fn da_en_basa_initialize_state_wait(this: usize) {
    let basa = DaEnBasa::at(this);
    let multi = DActorMultiState::at(this);
    let sub = multi.state_mgr_addr() as usize;
    let current = call1(vmethod(sub, 0, 0x2C), sub as u32) as usize;
    if object_has_name(current, rel(STATE_GROUP_WAIT), 0x14) != 0 {
        return;
    }

    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(STR_WAIT) as u32);
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        basa.wait_clip_addr(),
        (this + 0x54C) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_2) as f64,
        (this + 0x54C) as u32,
        basa.wait_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        basa.wait_clip_addr(),
    );

    if basa.has_eye() == 0 {
        return;
    }
    let eye_clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x548) as u32, rel(STR_EYE_WAIT) as u32);
    let mut eye_clip_slot = GuestLocal::new([eye_clip]);
    call4(
        ANM_CHR_SET_ANM,
        basa.eye_clip_addr(),
        (this + 0x69C) as u32,
        eye_clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_2) as f64,
        (this + 0x69C) as u32,
        basa.eye_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        basa.eye_clip_addr(),
    );

    let track = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (this + 0x548) as u32, rel(STR_EYE_WAIT) as u32);
    basa.set_eye_track(track);
    let mut track_slot = GuestLocal::new([track]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        (this + 0x718) as u32,
        (this + 0x69C) as u32,
        track_slot.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        (this + 0x69C) as u32,
        (this + 0x718) as u32,
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(F_1) as f64,
        (this + 0x718) as u32,
        0,
    );
}

/// Per-frame wait handler: runs a ground probe and falls back to the hit reset when it fails;
/// otherwise it steps the models and, when the target is in range and below, sets the facing,
/// latches the target slot and enters the drop state.
///
/// # Original
/// - Ghidra: `FUN_80a0ba80` at `0x80A0BA80` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ba80_FUN_80a0ba80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Steps the holders, may write `+0x348`/`+0x74C` and changes state.
///
/// # Safety
/// The holders, the class vtable and the player objects must be valid.
///
/// # Confidence
/// medium - the gate, the radius pair and the state change are literal; the
/// meaning of the two `0x80064740` floats is inferred from the sign test.
pub unsafe fn da_en_basa_execute_state_wait(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let gate = call5_f64x2(
        D_BC_CHECK_BG,
        body.pos().x() as f64,
        (ro_f32(F_24) + body.pos().y()) as f64,
        act.layer() as u32,
        platform::read_u8(basa.unk_391() as usize + DATA_8042BB18) as u32,
        0x859,
    );
    if gate == 0 {
        platform::in_frame(rel(0x80A0_B690u32), || basa_set_death_fall_params_80a0b690(this));
        return;
    }

    invoke_slot(this + DaEnBasa::OFFSET_WAIT_MODEL, 0x1C);
    if basa.has_eye() != 0 {
        invoke_slot(this + DaEnBasa::OFFSET_EYE_MODEL, 0x1C);
        invoke_slot(this + DaEnBasa::OFFSET_EYE_PAT, 0x14);
    }

    let mut offset = GuestLocal::new([0f32; 2]);
    let target = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, offset.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }
    let mut limit = ro_f32(F_80);
    if basa.has_eye() != 0 {
        limit = ro_f32(F_128);
    }
    if offset[1] < ro_f32(F_0) && offset[0].abs() < limit {
        let side = if offset[0] < ro_f32(F_0) {
            1
        } else {
            0
        };
        act.set_facing(side);
        let index = w89_class_slot(target, 0x6C) as usize;
        basa.set_latched_slot(platform::read_u8(index));
        switch_state(this, rel(STATE_DROP));
    }
}

/// Binds the wait animation to both models, as the wait start does, then sets the action state to
/// 1.
///
/// # Original
/// - Ghidra: `FUN_80a0bbe0` at `0x80A0BBE0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0bbe0_FUN_80a0bbe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Drives the wait and eye holders and writes `+0x360`.
///
/// # Safety
/// Both holders, the eye controller and the string table must be valid.
///
/// # Confidence
/// medium - the bind sequence is literal; the `+0x360` word's meaning is not
/// established.
pub unsafe fn da_en_basa_initialize_state_group_wait(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(STR_WAIT) as u32);
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        basa.wait_clip_addr(),
        (this + 0x54C) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_2) as f64,
        (this + 0x54C) as u32,
        basa.wait_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        basa.wait_clip_addr(),
    );

    if basa.has_eye() != 0 {
        let eye_clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x548) as u32, rel(STR_EYE_WAIT) as u32);
        let mut eye_clip_slot = GuestLocal::new([eye_clip]);
        call4(
            ANM_CHR_SET_ANM,
            basa.eye_clip_addr(),
            (this + 0x69C) as u32,
            eye_clip_slot.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_2) as f64,
            (this + 0x69C) as u32,
            basa.eye_clip_addr(),
        );
        call2_f64(
            BANM_SET_RATE,
            ro_f32(F_1) as f64,
            basa.eye_clip_addr(),
        );

        let track = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (this + 0x548) as u32, rel(STR_EYE_WAIT) as u32);
        basa.set_eye_track(track);
        let mut track_slot = GuestLocal::new([track]);
        call5(
            ANM_TEX_PAT_SET_ANM,
            (this + 0x718) as u32,
            (this + 0x69C) as u32,
            track_slot.as_mut_ptr() as u32,
            0,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_0) as f64,
            (this + 0x69C) as u32,
            (this + 0x718) as u32,
        );
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(F_1) as f64,
            (this + 0x718) as u32,
            0,
        );
    }
    act.set_action_state(1);
}

/// Starts the dive: plays the eye fall animation, plays the dive sound at the actor's position,
/// sets the heading to half a turn and the fall speed limit to -2.0.
///
/// # Original
/// - Ghidra: `FUN_80a0bef0` at `0x80A0BEF0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0bef0_FUN_80a0bef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Emits sound `0x1F0`, writes `+0x102` and `+0x118`, drives the eye holder.
///
/// # Safety
/// The eye holder and the sound manager must be valid.
///
/// # Confidence
/// medium - the clip name, the sound id and the two stores are literal; the
/// `-2.0` word is quoted as raw data, its unit is not established.
pub unsafe fn da_en_basa_initialize_state_drop(this: usize) {
    let basa = DaEnBasa::at(this);
    let body = DBaseActor::at(this);
    if basa.has_eye() != 0 {
        let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x548) as u32, rel(STR_EYE_FALL) as u32);
        let mut clip_slot = GuestLocal::new([clip]);
        call4(
            ANM_CHR_SET_ANM,
            basa.eye_clip_addr(),
            (this + 0x69C) as u32,
            clip_slot.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_0) as f64,
            (this + 0x69C) as u32,
            basa.eye_clip_addr(),
        );
        call2_f64(
            BANM_SET_RATE,
            ro_f32(F_1) as f64,
            basa.eye_clip_addr(),
        );
    }

    let mut position = GuestLocal::new([0u8; 20]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1F0,
        position.as_mut_ptr() as u32,
        0,
    );

    call2_f64(
        FANM_SET_FRAME,
        ro_f32(F_0) as f64,
        basa.eye_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_0) as f64,
        basa.eye_clip_addr(),
    );
    body.angle().set_y((0x8000 as u16) as i16);
    body.set_fall_speed_limit(ro_f32(F_NEG_2));
}

/// Per-frame dive handler: steps the models, turns the heading by the table step for the facing
/// side, and enters the fly state when a latched target is at most 40 units below or the ground
/// probe hits; otherwise it checks the stage bound.
///
/// # Original
/// - Ghidra: `FUN_80a0bfe0` at `0x80A0BFE0` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0bfe0_FUN_80a0bfe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor in the dive state.
///
/// # Side effects
/// Writes `+0x102`, may change state.
///
/// # Safety
/// The holders and the player objects must be valid.
///
/// # Confidence
/// medium - every branch and the table read are literal; the dropped argument
/// of `0x8005F900` is inferred from [`basa_latched_player_side_80a0b770`].
pub unsafe fn da_en_basa_execute_state_drop(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if basa.has_eye() != 0 {
        invoke_slot(this + 0x69C, 0x1C);
        invoke_slot(this + 0x718, 0x14);
    }
    call1(D_BASE_ACTOR_CALC_FALL_SPEED, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    let side = act.facing() as usize;
    let delta = read_i16(TBL_8042C1A8 + side * 2).wrapping_mul(4);
    body.angle().set_y(((body.angle().y() as u16).wrapping_add(delta as u16)) as i16);

    let slot = basa.latched_slot() as i8;
    if slot >= 0 {
        let target = call1(DA_PY_MNG_GET_PLAYER, (slot as i32) as u32) as usize;
        if target != 0
            && body.pos().y() - SwoopPeer::at(target).pos_y() <= ro_f32(F_40)
        {
            switch_state(this, rel(STATE_FLY));
            return;
        }
    }

    let ground = call4_f64x2(
        D_BC_CHECK_WATER,
        body.pos().x() as f64,
        (body.pos().y() - ro_f32(F_56)) as f64,
        act.layer() as u32,
        0,
    );
    if ground == 0 {
        let bound = ro_f32(F_56)
            + (read_f32(platform::read_u32(DATA_80429E00) as usize + 0x3C) - read_f32(platform::read_u32(DATA_80429E00) as usize + 0x44));
        if body.pos().y() <= bound {
            switch_state(this, rel(STATE_FLY));
        }
    } else {
        switch_state(this, rel(STATE_FLY));
    }
}

/// Entry of the fly state: starts the fly animation on both models, chooses the facing from the
/// side returned by basa_latched_player_side_80a0b770, sets the approach speed, heading, gravity and acceleration, and
/// plays the fly-entry sound.
///
/// # Original
/// - Ghidra: `FUN_80a0c160` at `0x80A0C160` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0c160_FUN_80a0c160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Writes the side byte and eleven motion words and emits sound `0x1F1`.
///
/// # Safety
/// The holders and the sound manager must be valid.
///
/// # Confidence
/// medium - every store and the table indices are literal; the two side tables
/// are reproduced through their addresses, not as invented values.
pub unsafe fn da_en_basa_initialize_state_fly(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x544) as u32, rel(STR_FLY) as u32);
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        basa.fly_clip_addr(),
        basa.fly_model_addr(),
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        basa.fly_model_addr(),
        basa.fly_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        basa.fly_clip_addr(),
    );

    if basa.has_eye() != 0 {
        let eye_clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x548) as u32, rel(STR_EYE_FLY) as u32);
        let mut eye_clip_slot = GuestLocal::new([eye_clip]);
        call4(
            ANM_CHR_SET_ANM,
            basa.eye_clip_addr(),
            (this + 0x69C) as u32,
            eye_clip_slot.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_0) as f64,
            (this + 0x69C) as u32,
            basa.eye_clip_addr(),
        );
        call2_f64(
            BANM_SET_RATE,
            ro_f32(F_1) as f64,
            basa.eye_clip_addr(),
        );
    }

    let side = platform::in_frame(rel(0x80A0_B770u32), || basa_latched_player_side_80a0b770(this)) as u8;
    act.set_facing(side);
    body.speed_target().set_x(f32::from_bits(crate::game::layouts::AgTblF12::at(rel(F_1_2)).item_0(side as usize)));
    body.set_fall_speed_limit(ro_f32(F_0));
    body.angle().set_x(0x4000 as i16);
    body.angle().set_y((crate::game::layouts::AgTblData80b2ac08::at(rel(DATA_80B2AC08)).item_0_u16(side as usize)) as i16);
    act.cc().set_unk_20(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_NEG_2));
    body.center_offset().set_x(ro_f32(F_0));
    body.center_offset().set_y(ro_f32(F_0));
    body.center_offset().set_z(ro_f32(F_0));
    body.set_gravity(ro_f32(F_NEG_0_08));
    body.set_accel(ro_f32(F_0_03125));

    let mut position = GuestLocal::new([0u8; 20]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1F1,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Per-frame escape handler: steps the models, unwinds the heading toward zero, and once it is
/// level and stopped it picks a new side from the latched player or at random, entering the escape
/// state when the side changes.
///
/// # Original
/// - Ghidra: `FUN_80a0c2d0` at `0x80A0C2D0` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0c2d0_FUN_80a0c2d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Writes `+0x100`, may write `+0x348` and changes state.
///
/// # Safety
/// The holders and the player objects must be valid.
///
/// # Confidence
/// medium - the clamp, the random pick and the comparison are literal; the
/// `+0x100` halfword is described as an angle because the same field feeds the
/// matrix builders, not because a name survives.
pub unsafe fn da_en_basa_execute_state_fly(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    invoke_slot(basa.fly_model_addr() as usize, 0x1C);
    if basa.has_eye() != 0 {
        invoke_slot(this + 0x69C, 0x1C);
        invoke_slot(this + 0x718, 0x14);
    }
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_FALL_SPEED, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    let angle = body.angle().x().wrapping_sub(0x400);
    body.angle().set_x((angle as u16) as i16);
    if angle < 0 {
        body.angle().set_x(0);
    }

    if body.angle().x() != 0 || body.speed().y() != ro_f32(F_0) {
        return;
    }

    let mut side = (call1(D_GAME_COM_RND_INT, 2) & 0xFF) as u8;
    let slot = basa.latched_slot();
    if slot < 4 {
        let target = call1(DA_PY_MNG_GET_PLAYER, (slot as i8 as i32) as u32) as usize;
        if target != 0 {
            let mut target_position = GuestLocal::new([0f32; 3]);
            let mut self_position = GuestLocal::new([0f32; 3]);
            call2(
                D_BASE_ACTOR_GET_CENTER_POS,
                target_position.as_mut_ptr() as u32,
                target as u32,
            );
            call2(
                D_BASE_ACTOR_GET_CENTER_POS,
                self_position.as_mut_ptr() as u32,
                this as u32,
            );
            // observed 0x80A0C3D4..E8: `dx = target.x - self.x`, `cror 2,1,2`
            // and the `cntlzw` fold give side 1 for dx < 0 or NaN.
            side = if target_position[0] - self_position[0] >= ro_f32(F_0) {
                0
            } else {
                1
            };
        }
    }
    if side != act.facing() {
        switch_state(this, rel(STATE_ESCAPE));
    }
}

/// Runs the two base frame helpers and then steps the fly model.
///
/// # Original
/// - Ghidra: `FUN_80a0c470` at `0x80A0C470` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0c470_FUN_80a0c470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Three calls; the second base helper receives `this`.
///
/// # Safety
/// The `+0x58C` holder and the base helpers must be valid.
///
/// # Confidence
/// medium - the call order and the single-argument shapes are literal; the two
/// base helpers are identified by address only.
pub unsafe fn da_en_basa_execute_state_escape(this: usize) {
    let basa = DaEnBasa::at(this);
    call1(D_BASE_ACTOR_CALC_FALL_SPEED, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    invoke_slot(basa.fly_model_addr() as usize, 0x1C);
}

/// Per-frame appear handler: runs the ground probe (falling back to the hit reset on failure),
/// steps the models, and in the appear state looks for a target to latch. Once latched it waits for
/// the found object to resolve, copies its latched slot, sets the facing and enters the drop state;
/// if the target is lost it returns to the wait state.
///
/// # Original
/// - Ghidra: `FUN_80a0bd20` at `0x80A0BD20` (460 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a0bd20_FUN_80a0bd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the appear actor; `+0x360` is the two-state selector, `+0x75C`
///   the found object id, `+0x74C` the copied animation byte, `+0x348` the
///   direction byte and `+0x750` the optional child slot.
///
/// # Side effects
/// Runs the ground probe `0x800709C0` with the direction byte from the
/// `0x8042BB18` table, and in state 1 arms/aborts the appear while in state 2
/// copies the found object's `+0x74C` byte and refreshes `+0x348`.
///
/// # Safety
/// The `+0x54C`/`+0x69C`/`+0x718` vtable owners and the `0x8042BB18` table
/// must be live.
///
/// # Confidence
/// medium - the control flow and every offset are exact, but the indexed
/// direction byte comes from the `main.dol` table at `0x8042BB18`, so the
/// probe argument is only as exact as that table.
pub unsafe fn da_en_basa_execute_state_group_wait(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let direction = platform::read_u8(
        DATA_EXT_8042BB18 + basa.unk_391() as usize,
    );
    let probe = call5_f64x2(
        D_BC_CHECK_BG,
        body.pos().x() as f64,
        (body.pos().y() + ro_f32(F_24)) as f64,
        act.layer() as u32,
        direction as u32,
        0x859,
    );
    if probe == 0 {
        call1(rel(W130_FN_80A0B690), this as u32);
        return;
    }

    let vtable = basa.wait_model() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32);
    if basa.has_eye() != 0 {
        let vtable = basa.eye_model() as usize;
        let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32);
        let vtable = basa.eye_pat() as usize;
        let _ = call1(platform::read_u32(vtable + vslot::M3D_ANM_TEX_PAT_RUN_INDEXED_HELPER_LOOP) as usize, (this + DaEnBasa::OFFSET_EYE_PAT) as u32);
    }

    let state = act.action_state();
    if state == 1 {
        // 0x80A0BDDC: first try to latch the found object.
        let found = call2(rel(W130_FN_80A0B8A0), this as u32, 0) as usize;
        if found != 0 {
            basa.set_target_id(SwoopPeer::at(found).id());
            act.set_action_state(2);
            return;
        }
        let mut offset = GuestLocal::new([0f32; 2]);
        if call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, offset.as_mut_ptr() as u32) == 0 {
            return;
        }
        if read_f32(offset.as_ptr() as usize).abs() < ro_f32(F_32) {
            w130_state_call(this, rel(STATE_WAIT));
        }
        return;
    }
    if state == 2 {
        // 0x80A0BE5C: the found object resolves the appear.
        let other = call1(F_MANAGER_SEARCH_BASE_BY_ID, basa.target_id()) as usize;
        if other == 0 {
            w130_state_call(this, rel(STATE_WAIT));
            return;
        }
        if call1(rel(W130_FN_80A0B7F0), this as u32) == 0 {
            return;
        }
        basa.set_latched_slot(SwoopPeer::at(other).latched_slot());
        act.set_facing(call1(rel(W130_FN_80A0B770), this as u32) as u8);
        w130_state_call(this, rel(STATE_DROP_2));
    }
}


/// Frees one object (base teardown, and heap release when the mode is positive) and returns it.
///
/// # Original
/// - Ghidra: `FUN_80a0cf90` at `0x80A0CF90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0cf90_FUN_80a0cf90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base teardown `0x8015F800(this, 0)` and, for a positive `mode`, the
/// heap release `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal.
pub unsafe fn s_f_state_id_da_en_basa_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Same teardown as s_f_state_id_da_en_basa_destruct, returning the object.
///
/// # Original
/// - Ghidra: `FUN_80a0cff0` at `0x80A0CFF0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0cff0_FUN_80a0cff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Same two calls as [`s_f_state_id_da_en_basa_destruct`].
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - byte-identical body to [`s_f_state_id_da_en_basa_destruct`]; the export prints the same
/// guard and calls.
pub unsafe fn s_f_state_virtual_id_da_en_basa_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Returns the shared state record word that other state tables also use.
///
/// # Original
/// - Ghidra: `FUN_80a0d050` at `0x80A0D050` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d050_FUN_80a0d050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements; the function only materialises a constant.
///
/// # Confidence
/// high - the returned constant is the whole body.
pub unsafe fn get_word_80a0d050() -> u32 {
    WORD_80357BF4
}

/// Returns the sibling shared state record word.
///
/// # Original
/// - Ghidra: `FUN_80a0d060` at `0x80A0D060` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d060_FUN_80a0d060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the returned constant is the whole body.
pub unsafe fn get_word_80a0d060() -> u32 {
    WORD_80357BB4
}

/// Walks up to five child links, returning the object before the first child whose predicate
/// answers true; if none does, it continues the walk from the fifth child.
///
/// # Original
/// - Ghidra: `FUN_80a0d150` at `0x80A0D150` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d150_FUN_80a0d150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The last object whose predicate returned non-zero, or the recursive result
/// past the five-link window.
///
/// # Side effects
/// Calls virtual methods; performs no writes of its own.
///
/// # Safety
/// Every `+0x30` link and its vtable must be readable; the recursion depth is
/// bounded only by the chain length.
///
/// # Confidence
/// high - the five unrolled checks, the predicate slot and the recursion are
/// literal.
pub unsafe fn s_f_state_virtual_id_da_en_basa_super_id(mut object: usize) -> usize {
    // observed: five inlined predicate checks followed by one recursion.
    for _ in 0..5 {
        let child = SwoopObject::at(object).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = SwoopObject::at(object).unk_30() as usize;
    }
    platform::in_frame(rel(0x80A0_D150u32), || s_f_state_virtual_id_da_en_basa_super_id(object))
}

/// Returns whether the part of the given name after its last colon matches the part of the object's
/// own name after its last colon.
///
/// # Original
/// - Ghidra: `FUN_80a0d230` at `0x80A0D230` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d230_FUN_80a0d230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through virtual slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string-helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable readable. When
/// the second search finds no colon the original still adds one to the null
/// result; that oddity is preserved.
///
/// # Confidence
/// medium - the control flow is explicit, but the string-helper identities are
/// inferred from their use.
pub unsafe fn s_f_state_id_da_en_basa_is_same_name(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(STRRCHR, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(STRRCHR, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(STRCMP, (second + 1) as u32, rhs as u32) == 0
}

/// Forwards its two arguments to the interface call, passing the second argument twice and the
/// first argument last.
///
/// # Original
/// - Ghidra: `FUN_80a0d2f0` at `0x80A0D2F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d2f0_FUN_80a0d2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_basa_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Same forwarder as s_f_state_id_da_en_basa_execute_state, through the second interface slot.
///
/// # Original
/// - Ghidra: `FUN_80a0d320` at `0x80A0D320` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d320_FUN_80a0d320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`s_f_state_id_da_en_basa_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_basa_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Allocates and constructs one swoop actor: heap, wait and fly models, animation holders, clip
/// records, effect and state fields. Returns the new actor, or 0 when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a0a3c0` at `0x80A0A3C0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a3c0_FUN_80a0a3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDBC` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair.
///
/// # Returns
/// The new actor, or `0` when the allocator fails. `mr r3,r27` before
/// `_restgpr_26` publishes the allocation as the return value.
///
/// # Side effects
/// Allocates `0x8A8` bytes, registers the actor and writes the class word.
///
/// # Safety
/// The allocator, the registration pair and every initialiser must be callable.
///
/// # Confidence
/// high - the size, the class vtable and all three initialiser groups are
/// literal.
pub unsafe fn da_en_basa_c_class_init_80a0a3c0() -> usize {
    let object = call1(F_BASE_NW, 0x8A8) as usize;
    let object_obj = SwoopObject::at(object as usize);
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        object_fbase.set_unk_60(rel(VTABLE_80B348E8));
        call1(D_HEAP_ALLOCATOR_CT, object_obj.unk_524_addr());
        object_obj.set_unk_540(0);
        object_obj.set_unk_544(0);
        object_obj.set_unk_548(0);
        call1(MDL_CT, object_obj.unk_54c_addr());
        call1(MDL_CT, object_obj.unk_58c_addr());
        call1(FANM_CT, (object + SwoopObject::OFFSET_UNK_5CC) as u32);
        object_obj.set_unk_5cc(rel(VTABLE_80B330E0));
        call1(FANM_CT, (object + SwoopObject::OFFSET_UNK_604) as u32);
        object_obj.set_unk_604(rel(VTABLE_80B330E0));
        object_obj.set_unk_63c(0);
        object_obj.set_unk_640(VTABLE_803295D8);
        object_obj.set_unk_644(0);
        object_obj.set_unk_648(0);
        call1(M_ALLOCATOR_CT, object_obj.unk_64c_addr());
        object_obj.set_unk_640(VTABLE_80329548);
        object_obj.set_unk_668(0);
        object_obj.set_unk_66c(0);
        object_obj.set_unk_670(VTABLE_803295D8);
        object_obj.set_unk_674(0);
        object_obj.set_unk_678(0);
        call1(M_ALLOCATOR_CT, object_obj.unk_67c_addr());
        object_obj.set_unk_670(VTABLE_80329548);
        object_obj.set_unk_698(0);
        call1(MDL_CT, object_obj.unk_69c_addr());
        call1(FANM_CT, (object + SwoopObject::OFFSET_UNK_6DC) as u32);
        object_obj.set_unk_6dc(rel(VTABLE_80B330E0));
        object_obj.set_unk_714(0);
        object_obj.set_unk_718(VTABLE_803295D8);
        object_obj.set_unk_71c(0);
        object_obj.set_unk_720(0);
        call1(M_ALLOCATOR_CT, object_obj.unk_724_addr());
        object_obj.set_unk_718(VTABLE_80329548);
        object_obj.set_unk_740(0);
        object_obj.set_unk_74c(0xFF);
        object_obj.set_unk_75c(0);
        call1(EFFECT_CT, (object + SwoopObject::OFFSET_UNK_77C) as u32);
        object_obj.set_unk_77c(VTABLE_80329958);
        object_obj.set_unk_890(0);
        object_obj.set_unk_894(0);
        object_obj.set_unk_898(0);
        object_obj.set_unk_899(0);
        object_obj.set_unk_89c(0);
        object_obj.set_unk_8a0(0);
    }
    object
}

/// Loads all three models (body, fly and eye) into the actor's heap, then finishes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a0a6c0` at `0x80A0A6C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a6c0_FUN_80a0a6c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Resets the model block, loads the three models and finishes the block.
///
/// # Safety
/// The actor's model block and the resource manager must be initialised.
///
/// # Confidence
/// medium - the three binder calls are literal; the reset arguments
/// (`0xFFFFFFFF`, the `0x80377C48` word, `0x20`) are engine data whose roles
/// are not established.
pub unsafe fn basa_load_wait_fly_eye_models_80a0a6c0(this: usize) {
    let basa = DaEnBasa::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        basa.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    platform::in_frame(rel(0x80A0_A730u32), || basa_load_wait_model_and_clips_80a0a730(this));
    platform::in_frame(rel(0x80A0_A8A0u32), || basa_load_fly_model_and_clips_80a0a8a0(this));
    platform::in_frame(rel(0x80A0_AA10u32), || basa_load_eye_model_and_clips_80a0aa10(this));
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, basa.heap_addr());
}

/// Loads the wait model with its wait animation, clip and texture pattern, and sets the pattern
/// frame according to whether the eye is present.
///
/// # Original
/// - Ghidra: `FUN_80a0a730` at `0x80A0A730` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a730_FUN_80a0a730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with an initialised `+0x524` model block.
///
/// # Side effects
/// Allocates the wait model and writes `+0x540`, `+0x54C`, `+0x5CC`, `+0x63C`
/// and `+0x640`.
///
/// # Safety
/// The resource manager and the animation holders must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the clip and animation names are
/// read from the module's string table, while the internal roles of
/// `0x80166830`/`0x80166BD0` are inferred from their argument shapes.
pub unsafe fn basa_load_wait_model_and_clips_80a0a730(this: usize) {
    let basa = DaEnBasa::at(this);
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_BASABASA) as u32,
        rel(STR_G3D_BASABASA_BRRES) as u32,
    );
    basa.set_wait_res(model);

    let animation = call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnBasa::OFFSET_WAIT_RES) as u32,
        rel(STR_BASABASA_WAIT) as u32,
    );
    let mut animation_slot = GuestLocal::new([animation]);
    call6(
        MDL_CREATE,
        (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32,
        animation_slot.as_mut_ptr() as u32,
        basa.heap_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32);

    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnBasa::OFFSET_WAIT_RES) as u32, rel(STR_WAIT) as u32);
    // observed 0x80A0A7C4 `stw r31,0x14(r1)` stores the 0x80239E30 animation
    // into the first pointer's slot; the pair is animation then clip.
    let mut animation_and_clip = GuestLocal::new([animation, clip]);
    call5(
        ANM_CHR_CREATE,
        basa.wait_clip_addr(),
        animation_and_clip.as_mut_ptr() as u32,
        (animation_and_clip.as_mut_ptr() as u32) + 4,
        basa.heap_addr(),
        0,
    );

    let track = call2(
        RES_FILE_GET_RES_ANM_TEX_PAT,
        (this + DaEnBasa::OFFSET_WAIT_RES) as u32,
        rel(STR_BASABASA_WAIT) as u32,
    );
    basa.set_wait_track(track);
    let mut animation_and_track = GuestLocal::new([animation, track]);
    let mut track_slot = GuestLocal::new([track]);
    call6(
        ANM_TEX_PAT_CREATE,
        basa.wait_pat_addr(),
        animation_and_track.as_mut_ptr() as u32,
        track_slot.as_mut_ptr() as u32,
        basa.heap_addr(),
        0,
        1,
    );
    call5(
        ANM_TEX_PAT_SET_ANM,
        basa.wait_pat_addr(),
        (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32,
        track_slot.as_mut_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32,
        basa.wait_pat_addr(),
    );
    if basa.has_eye() == 0 {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(F_0) as f64,
            basa.wait_pat_addr(),
            0,
        );
    } else {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(F_1) as f64,
            basa.wait_pat_addr(),
            0,
        );
    }
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(F_0) as f64,
        basa.wait_pat_addr(),
        0,
    );
}

/// Loads the fly model with its fly animation, clip and texture pattern, and sets the pattern frame
/// the same way as the wait loader.
///
/// # Original
/// - Ghidra: `FUN_80a0a8a0` at `0x80A0A8A0` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a8a0_FUN_80a0a8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Allocates a second model resource and writes `+0x544`, `+0x58C`, `+0x604`,
/// `+0x66C` and `+0x670`.
///
/// # Safety
/// The resource manager and the animation holders must be valid.
///
/// # Confidence
/// medium - the body is the fly twin of [`basa_load_wait_model_and_clips_80a0a730`]; the `0x8023A200`
/// lookup literally reads `+0x540` (the wait model) rather than the `+0x544`
/// model it just stored, and that quirk is reproduced as observed.
pub unsafe fn basa_load_fly_model_and_clips_80a0a8a0(this: usize) {
    let basa = DaEnBasa::at(this);
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_BASABASA) as u32,
        rel(STR_G3D_BASABASA_BRRES) as u32,
    );
    basa.set_fly_res(model);

    let animation = call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnBasa::OFFSET_FLY_RES) as u32,
        rel(STR_BASABASA_FLY) as u32,
    );
    let mut animation_slot = GuestLocal::new([animation]);
    call6(
        MDL_CREATE,
        basa.fly_model_addr(),
        animation_slot.as_mut_ptr() as u32,
        basa.heap_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, basa.fly_model_addr());

    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnBasa::OFFSET_FLY_RES) as u32, rel(STR_FLY) as u32);
    let mut animation_and_clip = GuestLocal::new([animation, clip]);
    call5(
        ANM_CHR_CREATE,
        basa.fly_clip_addr(),
        animation_and_clip.as_mut_ptr() as u32,
        (animation_and_clip.as_mut_ptr() as u32) + 4,
        basa.heap_addr(),
        0,
    );

    // observed: the export reads `+0x540` here, not the `+0x544` model.
    let track = call2(
        RES_FILE_GET_RES_ANM_TEX_PAT,
        (this + DaEnBasa::OFFSET_WAIT_RES) as u32,
        rel(STR_BASABASA_FLY) as u32,
    );
    basa.set_fly_track(track);
    let mut animation_and_track = GuestLocal::new([animation, track]);
    let mut track_slot = GuestLocal::new([track]);
    call6(
        ANM_TEX_PAT_CREATE,
        basa.fly_pat_addr(),
        animation_and_track.as_mut_ptr() as u32,
        track_slot.as_mut_ptr() as u32,
        basa.heap_addr(),
        0,
        1,
    );
    call5(
        ANM_TEX_PAT_SET_ANM,
        basa.fly_pat_addr(),
        basa.fly_model_addr(),
        track_slot.as_mut_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        basa.fly_model_addr(),
        basa.fly_pat_addr(),
    );
    if basa.has_eye() == 0 {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(F_0) as f64,
            basa.fly_pat_addr(),
            0,
        );
    } else {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(F_1) as f64,
            basa.fly_pat_addr(),
            0,
        );
    }
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(F_0) as f64,
        basa.fly_pat_addr(),
        0,
    );
}

/// Loads the eye model with its eye animation, clip and texture pattern, and sets the eye pattern's
/// range.
///
/// # Original
/// - Ghidra: `FUN_80a0aa10` at `0x80A0AA10` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0aa10_FUN_80a0aa10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Allocates the eye model and writes `+0x548`, `+0x69C`, `+0x6DC`, `+0x714`
/// and `+0x718`.
///
/// # Safety
/// The resource manager and the eye holder must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the `-1`/`0x8C` range arguments of
/// `0x8016A2A0` are engine values whose meaning is not established.
pub unsafe fn basa_load_eye_model_and_clips_80a0aa10(this: usize) {
    let basa = DaEnBasa::at(this);
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_BASABASA) as u32,
        rel(STR_G3D_BASABASA_BRRES) as u32,
    );
    basa.set_eye_res(model);

    let animation = call2(RES_FILE_GET_RES_MDL, (this + DaEnBasa::OFFSET_EYE_RES) as u32, rel(STR_BASA_EYE_LIGHT) as u32);
    let mut animation_slot = GuestLocal::new([animation]);
    call6(
        MDL_CREATE,
        (this + DaEnBasa::OFFSET_EYE_MODEL) as u32,
        animation_slot.as_mut_ptr() as u32,
        basa.heap_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32);

    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnBasa::OFFSET_EYE_RES) as u32, rel(STR_EYE_WAIT) as u32);
    let mut animation_and_clip = GuestLocal::new([animation, clip]);
    call5(
        ANM_CHR_CREATE,
        basa.eye_clip_addr(),
        animation_and_clip.as_mut_ptr() as u32,
        (animation_and_clip.as_mut_ptr() as u32) + 4,
        basa.heap_addr(),
        0,
    );

    let track = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (this + DaEnBasa::OFFSET_EYE_RES) as u32, rel(STR_EYE_WAIT) as u32);
    basa.set_eye_track(track);
    let mut animation_and_track = GuestLocal::new([animation, track]);
    let mut track_slot = GuestLocal::new([track]);
    call6(
        ANM_TEX_PAT_CREATE,
        (this + DaEnBasa::OFFSET_EYE_PAT) as u32,
        animation_and_track.as_mut_ptr() as u32,
        track_slot.as_mut_ptr() as u32,
        basa.heap_addr(),
        0,
        1,
    );
    call3(SCN_LEAF_SET_PRIORITY_DRAW, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32, 0xFFFF_FFFF, 0x8C);
}

/// Places the body model from the actor's position and angles, refreshes the two node positions,
/// and when the eye is present and not hidden places the eye: on the wait model's second node if
/// the actor is in the drop state, otherwise at a fixed offset above the actor facing away from its
/// heading.
///
/// # Original
/// - Ghidra: `FUN_80a0adc0` at `0x80A0ADC0` (548 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0adc0_FUN_80a0adc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with live `+0x54C` and `+0x69C` holders.
///
/// # Side effects
/// Rebuilds the `+0x7C` matrix, writes both model holders, reads `+0x390`,
/// `+0x394`, `+0x750`, and calls the `+0x394` sub-object twice.
///
/// # Safety
/// The holders, the matrix scratch and the `+0x394` sub-object must be valid.
///
/// # Confidence
/// medium - the matrix sequence and the two branches are literal; the
/// `+0x394` sub-object slot `+0x28` and the state test are identified by shape
/// only.
pub unsafe fn basa_place_wait_model_and_nodes_80a0adc0(this: usize) {
    let basa = DaEnBasa::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let mut position = GuestLocal::at_frame(0x24, [x, y, z]);
    let mut rotation = GuestLocal::at_frame(0x1C, [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    // observed: convert the world position + rotation into a matrix.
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

    let mut yaw = GuestLocal::at_frame(0x18, [rotation[1]]);
    call2(M_MTX_YROT_M, body.matrix_addr(), yaw.as_mut_ptr() as u32);

    let mut scratch = GuestLocal::at_frame_unwritten(0x60, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        ro_f32(F_8) as f64,
        ro_f32(F_0) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let mut pitch = GuestLocal::at_frame(0x14, [rotation[0]]);
    call2(M_MTX_XROT_M, body.matrix_addr(), pitch.as_mut_ptr() as u32);

    let mut scratch = GuestLocal::at_frame_unwritten(0x30, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        ro_f32(F_NEG_8) as f64,
        ro_f32(F_0) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let mut roll = GuestLocal::at_frame(0x10, [rotation[2]]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), roll.as_mut_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32, 0);

    platform::in_frame(rel(0x80A0_B210u32), || basa_copy_wait_node0_pos_80a0b210(this));
    platform::in_frame(rel(0x80A0_B260u32), || basa_copy_wait_node2_pos_80a0b260(this));

    if basa.has_eye() != 0 && !act.unk_390() {
        let sub = multi.state_mgr_addr() as usize;
        let query = call1(vmethod(sub, 0, 0x28), sub as u32) as usize;
        let mut matrix = GuestLocal::at_frame_unwritten(0x90, [0f32; 12]);
        if object_has_name(query, rel(STATE_DROP), 0x14) != 0 {
            call3(
                BMDL_GET_NODE_WORLD_MTX,
                (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32,
                2,
                matrix.as_mut_ptr() as u32,
            );
            // observed 0x80A0AF50/0x80A0AF54: the module constant at
            // `0x80B2AC44` (`0x6C` off the `0x80B2ABD8` base) is stored into
            // word 11 of the 48-byte matrix before it is copied out.
            matrix[11] = ro_f32(F_7250);
        } else {
            call4_f64x3(
                PSMTX_TRANS,
                x as f64,
                (ro_f32(F_16) + y) as f64,
                ro_f32(F_7250) as f64,
                matrix.as_mut_ptr() as u32,
            );
            let mut opposite = GuestLocal::at_frame(0xC, [rotation[1].wrapping_sub(0x8000)]);
            call2(
                M_MTX_YROT_M,
                matrix.as_mut_ptr() as u32,
                opposite.as_mut_ptr() as u32,
            );
            let mut half = GuestLocal::at_frame(8, [0x8000u16]);
            call2(
                M_MTX_ZROT_M,
                matrix.as_mut_ptr() as u32,
                half.as_mut_ptr() as u32,
            );
        }
        call2(SCN_LEAF_SET_LOCAL_MTX, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32, matrix.as_ptr() as u32);
        call2(SCN_LEAF_SET_SCALE, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32, body.scale().addr);
        call2(SCN_LEAF_CALC, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32, 0);
    }
}

/// Places the fly model from the actor's position and angles, refreshes the node positions, and
/// when the eye is present and not hidden places the eye at a fixed offset from the fly model.
///
/// # Original
/// - Ghidra: `FUN_80a0b080` at `0x80A0B080` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b080_FUN_80a0b080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with live `+0x58C` and `+0x69C` holders.
///
/// # Side effects
/// Rebuilds the `+0x7C` matrix and writes both holders.
///
/// # Safety
/// The holders and the matrix scratch must be valid.
///
/// # Confidence
/// medium - the sequence is literal; the reason the eye branch has no state
/// test here (unlike [`basa_place_wait_model_and_nodes_80a0adc0`]) is not established.
pub unsafe fn basa_place_fly_model_80a0b080(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let mut position = GuestLocal::at_frame(0x1C, [x, y, z]);
    let mut rotation = GuestLocal::at_frame(0x14, [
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

    let mut yaw = GuestLocal::at_frame(0x10, [rotation[1]]);
    call2(M_MTX_YROT_M, body.matrix_addr(), yaw.as_mut_ptr() as u32);

    let mut scratch = GuestLocal::at_frame_unwritten(0x58, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        ro_f32(F_4) as f64,
        ro_f32(F_0) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let mut pitch = GuestLocal::at_frame(0xC, [rotation[0]]);
    call2(M_MTX_XROT_M, body.matrix_addr(), pitch.as_mut_ptr() as u32);

    let mut scratch = GuestLocal::at_frame_unwritten(0x28, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        ro_f32(F_NEG_4) as f64,
        ro_f32(F_0) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let mut roll = GuestLocal::at_frame(8, [rotation[2]]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), roll.as_mut_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, basa.fly_model_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, basa.fly_model_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, basa.fly_model_addr(), 0);

    platform::in_frame(rel(0x80A0_B2B0u32), || basa_copy_fly_node0_pos_80a0b2b0(this));

    if basa.has_eye() != 0 && !act.unk_390() {
        let mut matrix = GuestLocal::at_frame_unwritten(0x88, [0f32; 12]);
        call3(
            BMDL_GET_NODE_WORLD_MTX,
            basa.fly_model_addr(),
            0,
            matrix.as_mut_ptr() as u32,
        );
        // observed 0x80A0B1CC/0x80A0B1D4: the module constant at `0x80B2AC44`
        // (`0x6C` off the `0x80B2ABD8` base) patches word 11 of the 48-byte
        // matrix before the copy.
        matrix[11] = ro_f32(F_7250);
        call2(SCN_LEAF_SET_LOCAL_MTX, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32, matrix.as_ptr() as u32);
        call2(SCN_LEAF_SET_SCALE, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32, body.scale().addr);
        call2(SCN_LEAF_CALC, (this + DaEnBasa::OFFSET_EYE_MODEL) as u32, 0);
    }
}

/// Copies the wait model's first node position into the actor's node-0 position.
///
/// # Original
/// - Ghidra: `FUN_80a0b210` at `0x80A0B210` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b210_FUN_80a0b210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Reads the `+0x54C` holder and writes 48 bytes at `+0x770`.
///
/// # Safety
/// The holder and the `+0x770` scratch must be valid.
///
/// # Confidence
/// medium - the two calls are literal; the role of `+0x770` is inferred from
/// its use as a matrix source in the same family.
pub unsafe fn basa_copy_wait_node0_pos_80a0b210(this: usize) {
    let basa = DaEnBasa::at(this);
    let mut scratch = GuestLocal::at_frame_unwritten(8, [0u8; 52]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32,
        0,
        scratch.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        scratch.as_mut_ptr() as u32,
        basa.node0_pos().addr,
    );
}

/// Copies the wait model's third node position into the actor's node-2 position.
///
/// # Original
/// - Ghidra: `FUN_80a0b260` at `0x80A0B260` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b260_FUN_80a0b260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Reads the `+0x54C` holder at slot `2` and writes 48 bytes at `+0x764`.
///
/// # Safety
/// The holder and the `+0x764` scratch must be valid.
///
/// # Confidence
/// medium - the two calls are literal; the meaning of the slot-2 matrix is not
/// established.
pub unsafe fn basa_copy_wait_node2_pos_80a0b260(this: usize) {
    let basa = DaEnBasa::at(this);
    let mut scratch = GuestLocal::at_frame_unwritten(8, [0u8; 52]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (this + DaEnBasa::OFFSET_WAIT_MODEL) as u32,
        2,
        scratch.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        scratch.as_mut_ptr() as u32,
        basa.joint2_pos().addr,
    );
}

/// Copies the fly model's first node position into the actor's node-0 position.
///
/// # Original
/// - Ghidra: `FUN_80a0b2b0` at `0x80A0B2B0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b2b0_FUN_80a0b2b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Reads the `+0x58C` holder and writes 48 bytes at `+0x770`.
///
/// # Safety
/// The holder and the `+0x770` scratch must be valid.
///
/// # Confidence
/// medium - the two calls are literal; the role of `+0x770` is inferred.
pub unsafe fn basa_copy_fly_node0_pos_80a0b2b0(this: usize) {
    let basa = DaEnBasa::at(this);
    let mut scratch = GuestLocal::at_frame_unwritten(8, [0u8; 52]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        basa.fly_model_addr(),
        0,
        scratch.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        scratch.as_mut_ptr() as u32,
        basa.node0_pos().addr,
    );
}

/// Releases an object, running the heap release for a non-null object and a positive mode, and
/// returns it.
///
/// # Original
/// - Ghidra: `FUN_80a0b5a0` at `0x80A0B5A0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b5a0_FUN_80a0b5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to release; may be null.
/// - `mode` - when positive, the heap release runs.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// For a non-null `this` and positive `mode`, calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// medium - the guard and the release are literal; the argument of
/// `0x802B9280` is dropped by the decompiler here (the sibling copies pass
/// `this`).
pub unsafe fn basa_release_object_if_positive_80a0b5a0(this: usize, mode: i32) -> usize {
    if this != 0 && mode > 0 {
        call1(DL, this as u32);
    }
    this
}

/// Switches the fly model to its fly clip with zero blend, sets the frame to 2.0, clears the
/// actor's X angle and sets its Y heading from the facing side.
///
/// # Original
/// - Ghidra: `FUN_80a0b5e0` at `0x80A0B5E0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b5e0_FUN_80a0b5e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor whose fly model is loaded.
///
/// # Side effects
/// Writes `+0x100` and `+0x102` and drives the fly holder.
///
/// # Safety
/// The fly model, the `+0x604` record and the holder must be valid.
///
/// # Confidence
/// medium - the bind sequence is literal; the heading table's two entries
/// (`0x1560`, `-0x1560`) are raw angle units, not degrees.
pub unsafe fn basa_set_fly_clip_frame2_80a0b5e0(this: usize) {
    let basa = DaEnBasa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnBasa::OFFSET_FLY_RES) as u32, rel(STR_FLY) as u32);
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        basa.fly_clip_addr(),
        basa.fly_model_addr(),
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        basa.fly_model_addr(),
        basa.fly_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_0) as f64,
        basa.fly_clip_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        ro_f32(F_2) as f64,
        basa.fly_clip_addr(),
    );
    body.angle().set_x(0);
    let side = act.facing() as usize;
    body.angle().set_y((crate::game::layouts::AgTblData80b2ac08::at(rel(DATA_80B2AC08)).item_0_u16((side) as usize)) as i16);
}

/// Installs the default hit record on the actor: the nearest-player index, the death speed and fall
/// limits, acceleration, state, and the killer slot.
///
/// # Original
/// - Ghidra: `FUN_80a0b690` at `0x80A0B690` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b690_FUN_80a0b690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with a writable `+0x414..+0x432` block.
///
/// # Side effects
/// Writes the nine-word hit record; no calls with observable output.
///
/// # Safety
/// `this` must be writable and the player table must be mapped.
///
/// # Confidence
/// medium - every store and the table index are literal; the record layout is
/// the one already documented for [`install_default_attack_block`], but its field meanings are
/// still unresolved.
pub unsafe fn basa_set_death_fall_params_80a0b690(this: usize) {
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let index = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;

    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(crate::game::layouts::AgTblTbl8042c1b0::at(TBL_8042C1B0).item_0(index as usize)));
    en.set_death_speed_y(ro_f32(F_0_2));
    en.set_death_fall_limit(ro_f32(F_NEG_4_2));
    en.set_death_accel(ro_f32(F_NEG_0_1875));
    en.set_death_state(platform::read_u32(rel(DATA_80B2AC78)));
    en.set_death_unk_428(platform::read_u32(rel(DATA_80B2AC7C)));
    en.set_death_unk_42c(platform::read_u32(rel(DATA_80B2AC80)));
    en.set_death_variant(index);
    en.set_death_killer_slot((platform::read_u32(rel(DATA_80B2AC84)) >> 16) as u8);
}

/// Returns the side (0 or 1) of the latched player relative to the actor, or of the nearest player
/// when no player is latched.
///
/// # Original
/// - Ghidra: `FUN_80a0b770` at `0x80A0B770` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b770_FUN_80a0b770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Returns
/// The side byte: `0` when the player is to the right, `1` otherwise.
///
/// # Side effects
/// One player lookup and, on the slow path, one nearest-player query.
///
/// # Safety
/// The actor and the returned player must be readable.
///
/// # Confidence
/// medium - the comparison and the `clz` are literal; the naming of the side
/// as left/right follows [`da_en_basa_initialize_state_fly`], which stores `1.0`/`-1.0` from the
/// same index.
pub unsafe fn basa_latched_player_side_80a0b770(this: usize) -> u32 {
    let basa = DaEnBasa::at(this);
    let body = DBaseActor::at(this);
    let slot = basa.latched_slot() as i8;
    if slot < 0 {
        return call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) & 0xFF;
    }
    let target = call1(DA_PY_MNG_GET_PLAYER, (slot as i32) as u32) as usize;
    if target == 0 {
        return call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) & 0xFF;
    }
    // observed 0x80A0B7BC..D8: f1 = player.x, f0 = this.x, `cror 2,1,2` then
    // the `cntlzw` fold returns 1 when player.x < this.x or either is NaN.
    if SwoopPeer::at(target).pos_x() >= body.pos().x() {
        0
    } else {
        1
    }
}

/// Latches the found target when its own state is not the wait state: copies its latched slot into
/// this actor and returns 1; otherwise returns 0.
///
/// # Original
/// - Ghidra: `FUN_80a0b7f0` at `0x80A0B7F0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b7f0_FUN_80a0b7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Returns
/// `1` when the slot was latched, `0` otherwise.
///
/// # Side effects
/// May write `+0x74C` and performs two virtual calls.
///
/// # Safety
/// The target handle, the target actor and its `+0x394` vtable must be valid.
///
/// # Confidence
/// medium - the guards and the copy are literal; the argument of the dropped
/// `+0x28` virtual call is inferred from the identical call in
/// [`basa_place_wait_model_and_nodes_80a0adc0`].
pub unsafe fn basa_copy_latched_slot_from_non_waiting_target_80a0b7f0(this: usize) -> u32 {
    let basa = DaEnBasa::at(this);
    let handle = basa.target_id();
    if handle != 0 {
        let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
        if target != 0 {
            let sub = SwoopPeer::at(target).state_sub_addr() as usize;
            let query = call1(vmethod(sub, 0, 0x28), sub as u32) as usize;
            if object_has_name(query, rel(STATE_WAIT_2), 0x14) == 0 {
                basa.set_latched_slot(SwoopPeer::at(target).latched_slot());
                return 1;
            }
        }
    }
    0
}

// --- The eleven specification bodies ----------------------------------------

/// Walks the actor list for profile 0x83 after the cursor and returns the first entry whose search
/// key matches this actor's and whose flag is set, or 0.
///
/// # Original
/// - Ghidra: `FUN_80a0b8a0` at `0x80A0B8A0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b8a0_FUN_80a0b8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x754` class word is matched.
/// - `cursor`: lookup cursor; `0` starts the walk.
///
/// # Returns
/// The first node whose `+0x754` matches and whose `+0x758` is non-zero, or `0`.
///
/// # Side effects
/// Calls `0x80162D50(0x83, cursor)`; recurses with `cursor = found`.
///
/// # Safety
/// `this` must be live and the class list must be walkable.
///
/// # Confidence
/// high - the guard, both loads and the recursive `bl` (with `r4 = found`) are
/// literal in the export.
pub unsafe fn basa_search_peer_by_key_recursive_80a0b8a0(this: usize, cursor: usize) -> usize {
    let basa = DaEnBasa::at(this);
    let found = call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x83, cursor as u32) as usize;
    if found == 0 {
        return 0;
    }
    if basa.search_key() == SwoopPeer::at(found).search_key()
        && SwoopPeer::at(found).search_flag() != 0
    {
        return found;
    }
    platform::in_frame(rel(0x80A0_B8A0u32), || basa_search_peer_by_key_recursive_80a0b8a0(this, found))
}
