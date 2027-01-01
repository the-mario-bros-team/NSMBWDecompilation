//! daEnTogeMet_c: the spike top enemy (unit spike_top, file src/enemies/spike_top.rs). It is a dEn_c actor with a body model, an animation, a shell model and a trail of 64 point pairs.
//! Its states are Walk (da_en_toge_met_execute_state_walk), Turn (da_en_toge_met_execute_state_turn), WindTurn (da_en_toge_met_execute_state_wind_turn) and DieBreak (da_en_toge_met_execute_state_die_break); the entry functions are da_en_toge_met_initialize_state_walk, da_en_toge_met_initialize_state_die_break and met_toge_handle_hit_by_other_80b11a70 (hit reaction).
//! The trail is kept in the words from +0x5EC to +0x7E4 and is pushed and popped by met_toge_push_trail_point_by_lane_80b11300, met_toge_shift_trail_into_lane0_80b11360 and met_toge_shift_trail_into_lane1_80b11480.
//! Start at da_en_toge_met_execute_state_walk for the frame logic and da_en_toge_met_c_class_init_80b0fd70 and met_toge_create_models_80b0ff50 for construction and models.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B7_8B28`.
const NAME_80B78B28: usize = 0x80B7_8B28;
/// Module data at `0x80B7_8B68`.
const NAME_80B78B68: usize = 0x80B7_8B68;
/// Module data at `0x80B6_8BDC`.
const STR_80B68BDC: usize = 0x80B6_8BDC;
/// Module data at `0x80B7_8AE8`.
const NAME_80B78AE8: usize = 0x80B7_8AE8;
/// Module data at `0x80B3_2008`.
const DATA_80B32008: usize = 0x80B3_2008;
/// Module data at `0x80B3_208C`.
const DATA_80B3208C: usize = 0x80B3_208C;
/// Module data at `0x80B3_2090`.
const DATA_80B32090: usize = 0x80B3_2090;
/// Module data at `0x80B3_2080`.
const DATA_80B32080: usize = 0x80B3_2080;
/// Module data at `0x80B3_2084`.
const DATA_80B32084: usize = 0x80B3_2084;
/// Module data at `0x80B3_2004`.
const F32_80B32004: usize = 0x80B3_2004;
/// Module data at `0x80B7_8BA8`.
const NAME_80B78BA8: usize = 0x80B7_8BA8;
/// Module data at `0x80B6_8BD0`.
const STR_80B68BD0: usize = 0x80B6_8BD0;
/// Module data at `0x80B6_8BBC`.
const STR_80B68BBC: usize = 0x80B6_8BBC;
/// Module data at `0x80B6_8BE4`.
const STR_80B68BE4: usize = 0x80B6_8BE4;
/// Module data at `0x8042_C1A4`.
const DATA_8042C1A4: usize = 0x8042_C1A4;
/// Module data at `0x8042_C2DC`.
const I16_8042C2DC: usize = 0x8042_C2DC;
/// Module data at `0x80B3_2094`.
const TABLE_80B32094: usize = 0x80B3_2094;
/// Module data at `0x80B7_8BE4`.
const NAME_80B78BE4: usize = 0x80B7_8BE4;
/// Module data at `0x80B7_8C58`.
const FLAG_80B78C58: usize = 0x80B7_8C58;
/// Module data at `0x80B7_8C60`.
const TBL_80B78C60: usize = 0x80B7_8C60;
/// Module data at `0x8042_9F10`.
const DATA_80429F10: usize = 0x8042_9F10;
/// Module data at `0x8042_A050`.
const DATA_8042A050: usize = 0x8042_A050;
/// Module data at `0x8042_C1A0`.
const DATA_8042C1A0: usize = 0x8042_C1A0;
/// Module data at `0x80B7_8C80`.
const FLAG_80B78C80: usize = 0x80B7_8C80;
/// Module data at `0x80B7_8C88`.
const TBL_80B78C88: usize = 0x80B7_8C88;
/// Module data at `0x80B7_8AB8`.
const TBL_80B78AB8: usize = 0x80B7_8AB8;
/// Module data at `0x80B7_8CA8`.
const FLAG_80B78CA8: usize = 0x80B7_8CA8;
/// Module data at `0x80B7_8CB0`.
const TBL_80B78CB0: usize = 0x80B7_8CB0;
/// Module data at `0x80B7_8CD0`.
const FLAG_80B78CD0: usize = 0x80B7_8CD0;
/// Module data at `0x80B7_8CD8`.
const TBL_80B78CD8: usize = 0x80B7_8CD8;
/// Module data at `0x80B7_8D18`.
const FLAG_80B78D18: usize = 0x80B7_8D18;
/// Module data at `0x80B7_8D20`.
const TBL_80B78D20: usize = 0x80B7_8D20;
/// Module data at `0x80B3_2040`.
const TBL_80B32040: usize = 0x80B3_2040;
/// Module data at `0x80B7_8D40`.
const FLAG_80B78D40: usize = 0x80B7_8D40;
/// Module data at `0x80B7_8D48`.
const TBL_80B78D48: usize = 0x80B7_8D48;
/// Module data at `0x8042_CC8C`.
const DATA_8042CC8C: usize = 0x8042_CC8C;
/// Module data at `0x80B6_8BF8`.
const VTABLE_80B68BF8: u32 = 0x80B6_8BF8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x80A2_FC30`.
const DATA_80A2FC30: usize = 0x80A2_FC30;
use crate::game::layouts::{AgOwnerChainNode, DActor, DActorMultiState, DBase, DBaseActor, DEn, DEnemyMng, DaEnTogeMet, SpikeTopEntry, SpikeTopHead, SpikeTopHolder, SpikeTopObject, SpikeTopTail, TogeHit};

/// `dBc_c::checkObjBg( float, float, unsigned char, unsigned char )`.
const D_BC_CHECK_OBJ_BG: usize = 0x8007_6630;
/// `dCc_c::getTopPos( void )`.
const D_CC_GET_TOP_POS: usize = 0x8008_C4D0;
/// `dCc_c::getUnderPos( void )`.
const D_CC_GET_UNDER_POS: usize = 0x8008_C4F0;
/// `dCc_c::getRightPos( void )`.
const D_CC_GET_RIGHT_POS: usize = 0x8008_C530;
/// `dCc_c::getLeftPos( void )`.
const D_CC_GET_LEFT_POS: usize = 0x8008_C550;
/// `dGameCom::checkRectangleOverlap( mVec3_c*, mVec3_c*, mVec3_c*, mVec3_c*, float )`.
const D_GAME_COM_CHECK_RECTANGLE_OVERLAP: usize = 0x800B_3100;
/// `nw4r::math::CosFIdx( float )`.
const MATH_COS_F_IDX: usize = 0x8023_7C40;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_TURN: usize = NAME_80B78B28;
const STATE_WIND_TURN: usize = NAME_80B78B68;
const STR_WALK: usize = STR_80B68BDC;
const STATE_WALK: usize = NAME_80B78AE8;
const F_0: usize = DATA_80B32008;
const F_NEG_3: usize = DATA_80B3208C;
const F_NEG_0_1875: usize = DATA_80B32090;
const F_NEG_384: usize = DATA_80B32080;
const F_4500: usize = DATA_80B32084;
const F_1: usize = F32_80B32004;
const STATE_DIE_BREAK: usize = NAME_80B78BA8;
const STR_MET_TOGE: usize = STR_80B68BD0;
const STR_G3D_MET_TOGE_BRRES: usize = STR_80B68BBC;
const STR_MET_TOGE_SHELL: usize = STR_80B68BE4;
const F_0_2: usize = 0x80B3_2008;
const F_10: usize = 0x80B3_2048;
const F_11: usize = 0x80B3_204C;


/// Enters the walk state: it reattaches the walk animation to the model when the first two parent
/// state names match, then sets the speed from the current side.
///
/// # Original
/// - Ghidra: `FUN_80b11bf0` at `0x80B11BF0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11bf0_FUN_80b11bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x584` placement and `+0xE8`/`+0xEC`; calls four callees.
///
/// # Safety
/// Both holders must be initialised and the node name must exist in the model.
///
/// # Confidence
/// medium - the two tests, the node name and all four calls are literal; the
/// meaning of a non-zero `+0x18` slot result is inferred as "name matches".
pub unsafe fn da_en_toge_met_initialize_state_walk(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let multi = DActorMultiState::at(this);
    let object = invoke_slot(multi.state_mgr_addr() as usize, 0x28) as usize;
    if w96_slot2(object, 0x18, rel(STATE_TURN) as u32) != 0 {
        let object = invoke_slot(multi.state_mgr_addr() as usize, 0x28) as usize;
        if w96_slot2(object, 0x18, rel(STATE_WIND_TURN) as u32) != 0 {
            let node = GuestLocal::new([call2(
                RES_FILE_GET_RES_ANM_CHR,
                (this + 0x540) as u32,
                rel(STR_WALK) as u32,
            )]);
            call4(
                ANM_CHR_SET_ANM,
                tog.anm_addr(),
                (this + 0x544) as u32,
                node.as_ptr() as u32,
                0,
            );
            call3_f64(
                MDL_SET_ANM,
                2.0,
                (this + 0x544) as u32,
                tog.anm_addr(),
            );
            call2_f64(BANM_SET_RATE, 1.0, tog.anm_addr());
        }
    }
    met_toge_set_speed_from_side_table_80b10ce0(this);
}

/// Runs the walk state each frame: it restores the saved position, refreshes the trail and the
/// heading, then either checks for contact, probes ahead for a ledge, or advances the trail and
/// checks the floor to enter the turn state; when the speed is fast it switches to the wind-turn
/// state if the actor moved with its speed.
///
/// # Original
/// - Ghidra: `FUN_80b11cf0` at `0x80B11CF0` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11cf0_FUN_80b11cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, the trail and possibly the `+0x394` holder; enters
/// a state on two paths.
///
/// # Safety
/// The whole actor must be initialised and its holders must carry vtables.
///
/// # Confidence
/// medium - the branch order, both thresholds and every call are literal; the
/// `+0x7EC` word is a speed only by its use.
pub unsafe fn da_en_toge_met_execute_state_walk(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let multi = DActorMultiState::at(this);
    let body = DBaseActor::at(this);
    invoke_slot(this + 0x544, 0x1C);
    let previous_x = body.pos().x();
    body.pos().set_x(tog.saved_x());
    body.pos().set_y(tog.saved_y());
    platform::in_frame(rel(0x80B1_0F80u32), || met_toge_set_heading_from_lane_vector_80b10f80(this));
    platform::in_frame(rel(0x80B1_1020u32), || met_toge_set_collision_offsets_80b11020(this));
    let speed = tog.trail_speed();
    if !(w96_abs(speed) > 0.525) {
        let mut hit = GuestLocal::new([0u32; 1]);
        if platform::in_frame(rel(0x80B1_0440u32), || met_toge_find_overlapping_profile_3b_or_47_actor_80b10440(this, hit.as_mut_ptr() as usize)) != 0 {
            platform::in_frame(rel(0x80B1_1A70u32), || met_toge_handle_hit_by_other_80b11a70(this, hit[0] as usize));
        } else if platform::in_frame(rel(0x80B1_0BE0u32), || met_toge_is_front_point_free_80b10be0(this)) {
            platform::in_frame(rel(0x80B1_0940u32), || met_toge_start_death_step_80b10940(this));
        } else {
            let mut point = GuestLocal::new([0u32; 2]);
            platform::in_frame(rel(0x80B1_10F0u32), || met_toge_step_trail_point_with_floor_turn_80b110f0(point.as_mut_ptr() as usize, this));
            platform::in_frame(rel(0x80B1_1300u32), || met_toge_push_trail_point_by_lane_80b11300(this, point.as_ptr() as usize));
            let lane = tog.lane() as usize;
            // observed: `lwzx` from the word table at `0x80B32070` (also
            // `{0, 63}`) by `lane * 4`, unchecked, then `<< 3` and `add`.
            let entry = (this as u32)
                .wrapping_add(platform::read_u32(rel(0x80B3_2070usize) + lane * 4) << 3)
                as usize;
            let entry_obj = SpikeTopEntry::at(entry as usize);
            let inside = call4_f64x2(
                D_BC_CHECK_OBJ_BG,
                entry_obj.unk_5ec() as f64,
                entry_obj.unk_5f0() as f64,
                1,
                0,
            );
            if inside != 0 {
                switch_state(this, rel(STATE_TURN));
            }
        }
    } else if 0.0 < speed * (body.pos().x() - previous_x) {
        switch_state(this, rel(STATE_WIND_TURN));
        invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
    }
}

/// Runs the turn state: it turns the actor away from its current side by a fixed step and enters
/// the walk state once the turn reaches its target.
///
/// # Original
/// - Ghidra: `FUN_80b11ec0` at `0x80B11EC0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11ec0_FUN_80b11ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Turns `+0x102` and may enter the `0x80B78AE8` state.
///
/// # Safety
/// The angle step table must be readable and the `+0x394` holder valid.
///
/// # Confidence
/// medium - the index, the turn call and the state entry are literal; the
/// table's signed entries are `main.dol` data whose values are not in this REL.
pub unsafe fn da_en_toge_met_execute_state_turn(this: usize) {
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    invoke_slot(this + 0x544, 0x1C);
    let index = (act.facing() ^ 1) as usize;
    let step = read_i16(DATA_8042C1A4 + index * 2) as i32;
    if call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x102) as u32,
        step as u32,
        0x400,
    ) != 0
    {
        switch_state(this, rel(STATE_WALK));
        invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
    }
}

/// Runs the wind-turn state in two phases: the first turns one way and moves to the second phase
/// once the speed has nearly stopped, and the second turns the other way and enters the walk state
/// when that turn completes.
///
/// # Original
/// - Ghidra: `FUN_80b11f80` at `0x80B11F80` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11f80_FUN_80b11f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x360`, turns `+0x102` and may enter the `0x80B78AE8` state.
///
/// # Safety
/// The angle step table must be readable and the `+0x394` holder valid.
///
/// # Confidence
/// high - the phase word, both indices and all three stores are literal.
pub unsafe fn da_en_toge_met_execute_state_wind_turn(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    invoke_slot(this + 0x544, 0x1C);
    let phase = act.action_state();
    if phase == 1 {
        let index = (act.facing() ^ 1) as usize;
        let step = read_i16(DATA_8042C1A4 + index * 2) as i32;
        call3(
            S_LIB_CHASE_ANGLE,
            (this + 0x102) as u32,
            step as u32,
            0x400,
        );
        if w96_abs(tog.trail_speed()) < 0.25 {
            act.set_action_state(2);
        }
    } else if phase == 2 {
        let index = act.facing() as usize;
        let step = read_i16(DATA_8042C1A4 + index * 2) as i32;
        if call3(
            S_LIB_CHASE_ANGLE,
            (this + 0x102) as u32,
            step as u32,
            0x400,
        ) != 0
        {
            switch_state(this, rel(STATE_WALK));
            invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
        }
    }
}

/// Starts the die-break state: it resets the collision, zeroes the speeds and gravity, and sets the
/// height from the side the actor is on.
///
/// # Original
/// - Ghidra: `FUN_80b123d0` at `0x80B123D0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b123d0_FUN_80b123d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x148` is a slot object, `+0x391` the variant byte
///   and `+0x274` a node handle.
///
/// # Side effects
/// Refreshes `+0x148`, clears `+0x274` and `+0x5CC`, writes the six float
/// constants (`0x80B32008` three times, `0x80B3208C`, `0x80B32090`) and sets
/// `+0xB4` from `0x80B32080` or `0x80B32084` depending on `+0x391 == 1`.
///
/// # Safety
/// The `+0x148` slot object must be live.
///
/// # Confidence
/// high - the eight stores in address order and the two-way select are literal.
pub unsafe fn da_en_toge_met_initialize_state_die_break(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(D_CC_RELEASE, act.cc().addr);

    act.bc().set_unk_88(0);
    body.speed_target().set_x(ro_f32(F_0));
    body.speed_target().set_y(ro_f32(F_NEG_3));
    body.speed_target().set_z(ro_f32(F_0));
    body.set_accel(ro_f32(F_0));
    body.set_gravity(ro_f32(F_NEG_0_1875));
    tog.set_sidestep_angle(0);
    if tog.unk_391() == 1 {
        body.pos().set_z(ro_f32(F_NEG_384));
    } else {
        body.pos().set_z(ro_f32(F_4500));
    }
}

// --- 125m. `0x80B12470` side-dependent sidestep and frame tail ----------------

/// Runs the die-break state each frame: it steps the side-dependent sidestep angle, refreshes the
/// speed and position, turns the actor by a side-dependent amount and runs the common frame update.
///
/// # Original
/// - Ghidra: `FUN_80b12470` at `0x80B12470` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12470_FUN_80b12470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` the side byte, `+0x459` the state/side index,
///   `+0x5CC` the `s16` sidestep and `+0x102` the `s16` pitch.
///
/// # Side effects
/// Writes `+0x5CC` and `+0x102`; calls `0x8006CDE0`, `0x800955F0` and
/// `0x80097170`.
///
/// # Safety
/// The actor must be live for the two frame calls and the placement call.
///
/// # Confidence
/// medium - the side test, both `lha`/`sth` pairs and the table displacement
/// are literal in the raw stream, but the `+0x459` role (side/state index) is
/// inferred from its two uses; `0x8042C2DC` reads `0x0C00` and the table's two
/// used entries are `0x0100`/`0xFF00`.
pub unsafe fn da_en_toge_met_execute_state_die_break(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if act.facing() == en.unk_459() {
        let next = ((tog.sidestep_angle() as u16) as i16).wrapping_add(read_i16(I16_8042C2DC));
        tog.set_sidestep_angle((next as u16) as i16);
    } else {
        let next = ((tog.sidestep_angle() as u16) as i16).wrapping_sub(read_i16(I16_8042C2DC));
        tog.set_sidestep_angle((next as u16) as i16);
    }

    let _ = call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    let _ = call1(D_EN_POS_MOVE, this as u32);

    let index = en.unk_459() as usize;
    let step = read_i16(rel(TABLE_80B32094) + index * 2);
    body.angle().set_y((body.angle().y().wrapping_add(step) as u16) as i16);
    let _ = call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_1) as f64,
        this as u32,
        body.pos().addr,
    );
}


/// Releases a state object: when given a state it runs its deletion routine and, if the mode asks
/// for it, frees the object, then returns the state.
///
/// # Original
/// - Ghidra: `FUN_80b12bc0` at `0x80B12BC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12bc0_FUN_80b12bc0.c`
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
/// high - the callback shape is identical to the other translated pairs.
pub unsafe fn s_f_state_id_da_en_toge_met_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Releases a state object the same way as the walk-state release above; it is a second copy of the
/// same deletion routine.
///
/// # Original
/// - Ghidra: `FUN_80b12c20` at `0x80B12C20` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12c20_FUN_80b12c20.c`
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
/// high - the instruction sequence matches [`s_f_state_id_da_en_toge_met_destruct`] exactly.
pub unsafe fn s_f_state_virtual_id_da_en_toge_met_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns a fixed address constant; the listing has no other effect.
///
/// # Original
/// - Ghidra: `FUN_80b12c80` at `0x80B12C80` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12c80_FUN_80b12c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80357bf4_80b12c80() -> u32 {
    0x8035_7BF4
}

/// Returns a fixed address constant; the listing has no other effect.
///
/// # Original
/// - Ghidra: `FUN_80b12c90` at `0x80B12C90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12c90_FUN_80b12c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80358004_80b12c90() -> u32 {
    0x8035_8004
}

/// Walks a chain of child nodes starting from the given node and returns the node just before the
/// first child that satisfies a probe.
///
/// # Original
/// - Ghidra: `FUN_80b12d80` at `0x80B12D80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12d80_FUN_80b12d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_toge_met_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
}

/// Tests whether an object's own name ends with the same suffix as the given name, after the last
/// colon of each.
///
/// # Original
/// - Ghidra: `FUN_80b12e60` at `0x80B12E60` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12e60_FUN_80b12e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `name_object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `other` - candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export does not
/// check the `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established
/// `strrchr`/`strcmp`, but the `+0x20` name accessor is inferred from the
/// call shape.
pub unsafe fn s_f_state_id_da_en_toge_met_is_same_name(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(STRRCHR, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(STRRCHR, own_name, 0x3A);
    call2(STRCMP, own_colon + 1, tail) == 0
}

/// Forwards a draw request to the object's draw entry through the interface thunk.
///
/// # Original
/// - Ghidra: `FUN_80b12f20` at `0x80B12F20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12f20_FUN_80b12f20.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_toge_met_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a pre-draw request to the object's pre-draw entry through the interface thunk.
///
/// # Original
/// - Ghidra: `FUN_80b12f50` at `0x80B12F50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12f50_FUN_80b12f50.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_toge_met_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Calls the first state slot of the walk holder at +0x544 with the holder as argument.
///
/// # Original
/// - Ghidra: `FUN_80b10110` at `0x80B10110` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10110_FUN_80b10110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tail-calls the `+0x544` holder's vtable slot `+0x14`.
///
/// # Safety
/// `this + 0x544` must hold a vtable pointer whose slot `+0x14` is callable.
///
/// # Confidence
/// medium - the loads and the tail call are literal; the argument is the actor
/// only because `r3` is never reloaded before `bctr`.
pub unsafe fn met_toge_call_model_vslot14_80b10110(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let holder = tog.model() as usize;
    let holder_obj = SpikeTopHolder::at(holder as usize);
    let slot = holder_obj.unk_14() as usize;
    // observed: `lwzu r12,0x544(r3)`: r3 = this + 0x544 at the `bctr`.
    call1(slot, (this + DaEnTogeMet::OFFSET_MODEL) as u32);
}

/// Calls the first state slot of the shell holder at +0x5BC with the holder as argument.
///
/// # Original
/// - Ghidra: `FUN_80b10120` at `0x80B10120` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10120_FUN_80b10120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tail-calls the `+0x5BC` holder's vtable slot `+0x14`.
///
/// # Safety
/// `this + 0x5BC` must hold a vtable pointer whose slot `+0x14` is callable.
///
/// # Confidence
/// medium - the two loads and the tail call are literal; the argument rests on
/// the same `r3` observation as [`met_toge_call_model_vslot14_80b10110`].
pub unsafe fn met_toge_call_shell_vslot14_80b10120(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let holder = tog.shell() as usize;
    let holder_obj = SpikeTopHolder::at(holder as usize);
    let slot = holder_obj.unk_14() as usize;
    // observed: `lwzu r12,0x5bc(r3)`: r3 = this + 0x5BC at the `bctr`.
    call1(slot, (this + DaEnTogeMet::OFFSET_SHELL) as u32);
}

/// Reacts to a collision with another object: a hit on the special type reverses the actor,
/// otherwise the actor switches to the turn state when the state holder is not already in a turn or
/// die state and the two sides face each other.
///
/// # Original
/// - Ghidra: `FUN_80b102a0` at `0x80B102A0` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b102a0_FUN_80b102a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `other` - the other actor in the contact.
/// * `hit` - hit record; `+4` points at the record body and `body + 8` is the
///   kind halfword.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May enter a state through class slot `+0xD4`; calls two virtual methods of
/// the `+0x394` holder's object.
///
/// # Safety
/// `hit + 4` must be a readable pointer, and both holders must carry valid
/// vtables.
///
/// # Confidence
/// medium - the control flow and both constants are literal; the two name
/// tests are `== 0` comparisons on a `strcmp`-shaped slot, which is inferred.
pub unsafe fn met_toge_turn_on_opposing_collision_80b102a0(this: usize, other: usize, hit: usize) {
    let tog = DaEnTogeMet::at(this);
    let multi = DActorMultiState::at(this);
    let body = DBaseActor::at(this);
    if platform::read_u16(TogeHit::at(hit).owner_ptr() as usize + 8) == 0x3B {
        call1(vmethod(this, 0x60, 0x12C), this as u32);
        return;
    }
    let object = invoke_slot(multi.state_mgr_addr() as usize, 0x28) as usize;
    if w96_slot2(object, 0x14, rel(STATE_TURN) as u32) != 0 {
        return;
    }
    let object = invoke_slot(multi.state_mgr_addr() as usize, 0x28) as usize;
    if w96_slot2(object, 0x14, rel(NAME_80B78BE4) as u32) != 0 {
        return;
    }
    let node = tog.side();
    if node == 1 || node == 3 {
        if w96_opposite(tog.unk_ec_addr() as usize, DBaseActor::at(other).matrix_addr() as usize) {
            switch_state(this, rel(STATE_TURN));
        }
    } else if w96_opposite(body.speed().addr as usize, other + 0x5C) {
        switch_state(this, rel(STATE_TURN));
    }
}

/// Searches the enemy list for an object of the trail kind that overlaps the actor's box, and
/// returns one when it finds it; the search checks the second kind last.
///
/// # Original
/// - Ghidra: `FUN_80b10440` at `0x80B10440` (560 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10440_FUN_80b10440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor; its `+0x148` transform builds the probe.
/// * `out` - optional `u32*`; receives the matching actor when non-zero.
///
/// # Returns
/// `1` when a candidate was found, `0` otherwise.
///
/// # Side effects
/// Writes `*out` on success; calls one virtual method per candidate through
/// `0x80162D50`'s returned objects.
///
/// # Safety
/// `out` must be null or a writable word. Every actor returned by `0x80162D50`
/// must have readable `+0xB`, `+0xAC..+0xB4` and `+0xEC`.
///
/// # Confidence
/// medium - the two-pass scan, both filters and the box are literal; the four
/// `+0x148` accessors are not identified, so the probe corners are named only
/// by the order they are read in.
pub unsafe fn met_toge_find_overlapping_profile_3b_or_47_actor_80b10440(this: usize, out: usize) -> u32 {
    let act = DActor::at(this);
    let first = call1_ret_f32(D_CC_GET_UNDER_POS, act.cc().addr);
    let second = call1_ret_f32(D_CC_GET_LEFT_POS, act.cc().addr);
    let third = call1_ret_f32(D_CC_GET_TOP_POS, act.cc().addr);
    let fourth = call1_ret_f32(D_CC_GET_RIGHT_POS, act.cc().addr);
    let corner_a = GuestLocal::new([second - 1.0f32, first - 1.0f32]);
    let corner_b = GuestLocal::new([fourth + 1.0f32, third + 1.0f32]);
    let mut kind = 0x3Bu32;
    loop {
        let mut actor = call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, kind, 0) as usize;
        while actor != 0 {
            let hidden = DaEnTogeMet::at(actor as usize).unk_b() != 0;
            let skip = hidden || (kind != 0x47 && DBaseActor::at(actor).speed().y() == 0.0);
            if !skip {
                let box_a = GuestLocal::new([DBaseActor::at(actor).pos().x() - 8.0f32, DBaseActor::at(actor).pos().y()]);
                let box_b = GuestLocal::new([
                    DBaseActor::at(actor).pos().x() + 8.0f32,
                    DBaseActor::at(actor).pos().y() + 16.0f32,
                ]);
                let hit = call5_f64(
                    D_GAME_COM_CHECK_RECTANGLE_OVERLAP,
                    0.0,
                    corner_a.as_ptr() as u32,
                    corner_b.as_ptr() as u32,
                    box_a.as_ptr() as u32,
                    box_b.as_ptr() as u32,
                );
                if hit != 0 {
                    if out != 0 {
                        platform::write_u32(out, actor as u32);
                    }
                    return 1;
                }
            }
            actor = call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, kind, actor as u32) as usize;
        }
        if kind == 0x47 {
            return 0;
        }
        kind = 0x47;
    }
}

/// Starts the death step: it plays the breakdown sound and a score entry, sets the speeds from the
/// side the actor is on, enters the die-break state and calls the common death slot.
///
/// # Original
/// - Ghidra: `FUN_80b10940` at `0x80B10940` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10940_FUN_80b10940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`, `+0x5CB`, `+0xE8..+0xF0` and `+0x390`, appends to the
/// global frame manager, spawns an effect and enters a state.
///
/// # Safety
/// `0x80429F10` must hold a valid manager pointer, and the `+0x394` holder
/// must carry a vtable.
///
/// # Confidence
/// medium - every store and both constants are literal; the effect's argument
/// roles and the `0x8042C1A0` table content (`main.dol`) are inferred.
pub unsafe fn met_toge_start_death_step_80b10940(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if platform::read_u8(rel(FLAG_80B78C58)) == 0 {
        write_f32(rel(TBL_80B78C60), 0.0);
        // observed 0x80B10984 `lfs r1,0x4c(r31)` (0x80B32014 = 8.0), stored at +4/+0x18.
    crate::game::layouts::AgTblTbl80b78c60::at(rel(TBL_80B78C60)).set_word_4_f32(8.0);
        crate::game::layouts::AgTblTbl80b78c60::at(rel(TBL_80B78C60)).set_word_8_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78c60::at(rel(TBL_80B78C60)).set_word_c_f32(0.0);
        crate::game::layouts::AgTblTbl80b78c60::at(rel(TBL_80B78C60)).set_word_10_f32(0.0);
        crate::game::layouts::AgTblTbl80b78c60::at(rel(TBL_80B78C60)).set_word_14_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78c60::at(rel(TBL_80B78C60)).set_word_18_f32(8.0);
        crate::game::layouts::AgTblTbl80b78c60::at(rel(TBL_80B78C60)).set_word_1c_f32(0.0);
        platform::write_u8(rel(FLAG_80B78C58), 1);
    }
    let manager = platform::read_u32(DATA_80429F10) as usize;
    let count = DEnemyMng::at(manager).unk_158();
    call3(
        D_ENEMY_MNG_BREAKDOWN_SE,
        manager as u32,
        count,
        body.pos().addr,
    );
    DEnemyMng::at(manager).set_unk_158(count.wrapping_add(1));
    let frames = DEnemyMng::at(manager).unk_158() as i32;
    let frames = if frames > 8 { 8 } else { frames };
    if frames >= 0 {
        crate::game::stage::call2_f64_3u32(
            D_SCORE_MNG_UN_KNOWN_SCORE_SET,
            0.0,
            24.0,
            platform::read_u32(DATA_8042A050),
            this as u32,
            frames as u32,
        );
    }
    let cell = (body.pos().x() * 0.0625) as i32;
    let fraction = body.pos().x() - 16.0 * (cell as f32);
    let side = if 8.0 <= fraction { 0u8 } else { 1u8 };
    body.set_forward_speed(0.0);
    let mut velocity_x = 0.0f32;
    let mut velocity_z = 0.0f32;
    let wrapped = (body.angle().x() as u16).wrapping_add(0xDFFF);
    if 0xBFFE < wrapped {
        velocity_x =
            platform::read_u8(DATA_8042C1A0 + side as usize) as i8 as f32;
        velocity_z = 3.0;
    }
    tog.set_unk_5cb(side);
    body.speed().set_x(velocity_x);
    body.speed().set_y(velocity_z);
    body.speed().set_z(0.0);
    act.set_unk_390(true);
    switch_state(this, rel(STATE_DIE_BREAK));
    invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
}

/// Tests whether the point just beside the actor on its current side is blocked, using the side's
/// offset in the step table.
///
/// # Original
/// - Ghidra: `FUN_80b10b20` at `0x80B10B20` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10b20_FUN_80b10b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// `true` when bits `0x803D` of the probe mask are set.
///
/// # Side effects
/// Initialises the `0x80B78C88` table on the first call.
///
/// # Safety
/// The probe helper must accept the two doubles and the `+0x38F` byte.
///
/// # Confidence
/// high - the offsets, the index and the mask are literal.
pub unsafe fn met_toge_is_side_point_blocked_80b10b20(this: usize) -> bool {
    let tog = DaEnTogeMet::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if platform::read_u8(rel(FLAG_80B78C80)) == 0 {
        write_f32(rel(TBL_80B78C88), 0.0);
        // observed 0x80B10B50 `lfs r1,0x68(r7)` (0x80B32030 = -16.0).
    crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).set_word_4_f32(-16.0);
        crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).set_word_8_f32(16.0);
        crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).set_word_c_f32(0.0);
        crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).set_word_10_f32(0.0);
        crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).set_word_14_f32(16.0);
        crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).set_word_18_f32(-16.0);
        crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).set_word_1c_f32(0.0);
        platform::write_u8(rel(FLAG_80B78C80), 1);
    }
    let side = tog.side() as usize;
    let x = body.pos().x() + crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).item_0_by8_f32((side) as usize);
    let y = body.pos().y() + crate::game::layouts::AgTblTbl80b78c88::at(rel(TBL_80B78C88)).item_4_by8_f32((side) as usize);
    let mask = call3_f64_f64(
        D_BC_GET_UNIT_TYPE,
        x as f64,
        y as f64,
        act.layer() as u32,
    );
    (mask & 0x803D) != 0
}

/// Tests whether the point in front of the actor, rotated by its heading, is free of collision.
///
/// # Original
/// - Ghidra: `FUN_80b10be0` at `0x80B10BE0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10be0_FUN_80b10be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// `true` when the probe mask has none of the bits `0x803D` set.
///
/// # Side effects
/// None; both callees are queries.
///
/// # Safety
/// The trig helpers and the probe helper must be callable.
///
/// # Confidence
/// medium - the offsets and mask are literal; the two trigonometric callees are
/// identified only by the unit-vector use.
pub unsafe fn met_toge_is_front_point_free_80b10be0(this: usize) -> bool {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // `sth` then `psq_l ..,1,3`: the halfword is widened unsigned.
    let angle = (body.angle().x().wrapping_sub(0x4000) as u16) as f32 * W96_ANGLE_UNIT;
    let sine = call1_f64_ret_f64(MATH_COS_F_IDX, angle as f64) as f32;
    let cosine = call1_f64_ret_f64(MATH_SIN_F_IDX, angle as f64) as f32;
    let (x, y) = if act.facing() == 0 {
        (
            body.pos().x() - 8.0 * sine,
            body.pos().y() + 8.0 * cosine,
        )
    } else {
        (
            body.pos().x() + 8.0 * sine,
            body.pos().y() + 8.0 * cosine,
        )
    };
    let mask = call3_f64_f64(
        D_BC_GET_UNIT_TYPE,
        x as f64,
        y as f64,
        act.layer() as u32,
    );
    (mask & 0x803D) == 0
}

/// Sets the speed from the table entry for the current side, negating both components when the
/// actor faces the other way.
///
/// # Original
/// - Ghidra: `FUN_80b10ce0` at `0x80B10CE0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10ce0_FUN_80b10ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8` and `+0xEC`.
///
/// # Safety
/// The `0x80B78AB8` table must hold four `(x, y)` pairs.
///
/// # Confidence
/// high - both loads, the negation and the index are literal.
pub unsafe fn met_toge_set_speed_from_side_table_80b10ce0(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let side = tog.side() as usize;
    let x = crate::game::layouts::AgTblTbl80b78ab8::at(rel(TBL_80B78AB8)).item_0_by8_f32((side) as usize);
    let y = crate::game::layouts::AgTblTbl80b78ab8::at(rel(TBL_80B78AB8)).item_4_by8_f32((side) as usize);
    if act.facing() == 0 {
        body.speed().set_x(x);
        body.speed().set_y(y);
    } else {
        body.speed().set_x(-x);
        body.speed().set_y(-y);
    }
}

/// Fills 64 trail point pairs at +0x5EC, walking from a start point built from the side and row
/// offsets.
///
/// # Original
/// - Ghidra: `FUN_80b10d50` at `0x80B10D50` (556 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10d50_FUN_80b10d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC..+0x7EB` (128 floats) and initialises both lazy tables.
///
/// # Safety
/// The actor must own the whole `+0x5EC..+0x7EB` range.
///
/// # Confidence
/// high - both tables, the index arithmetic and all 128 stores are literal; the
/// four-fold unrolling only changes how the loop is written.
pub unsafe fn met_toge_fill_trail_points_80b10d50(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let body = DBaseActor::at(this);
    if platform::read_u8(rel(FLAG_80B78CA8)) == 0 {
        write_f32(rel(TBL_80B78CB0), 0.0);
        crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).set_word_4_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).set_word_8_f32(8.0);
        crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).set_word_c_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).set_word_10_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).set_word_14_f32(8.0);
        crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).set_word_18_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).set_word_1c_f32(0.0);
        platform::write_u8(rel(FLAG_80B78CA8), 1);
    }
    if platform::read_u8(rel(FLAG_80B78CD0)) == 0 {
        write_f32(rel(TBL_80B78CD8), 8.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_4_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_8_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_c_f32(8.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_10_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_14_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_18_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_1c_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_20_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_24_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_28_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_2c_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_30_f32(8.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_34_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_38_f32(0.0);
        crate::game::layouts::AgTblTbl80b78cd8::at(rel(TBL_80B78CD8)).set_word_3c_f32(8.0);
        platform::write_u8(rel(FLAG_80B78CD0), 1);
    }
    let side = tog.side() as usize;
    let row = tog.row() as usize;
    let corner = rel(TBL_80B78CD8) + row * 0x20 + side * 8;
    let mut x = body.pos().x()
        + crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).item_0_by8_f32((side) as usize)
        + read_f32(corner);
    let mut y = body.pos().y()
        + crate::game::layouts::AgTblTbl80b78cb0::at(rel(TBL_80B78CB0)).item_4_by8_f32((side) as usize)
        + read_f32(corner + 4);
    let step_x = read_f32(corner) * 0.03125;
    let step_y = read_f32(corner + 4) * 0.03125;
    let mut dst = this + DaEnTogeMet::OFFSET_TRAIL;
    for _ in 0..4 {
        for _ in 0..16 {
            write_f32(dst, x);
            write_f32(dst + 4, y);
            dst += 8;
            x -= step_x;
            y -= step_y;
        }
    }
}

/// Sets the heading from the vector between the lane's two trail heads, mirroring the x part when
/// the actor faces the other way.
///
/// # Original
/// - Ghidra: `FUN_80b10f80` at `0x80B10F80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10f80_FUN_80b10f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x100` angle halfword.
///
/// # Safety
/// Both trail records must be inside `+0x5EC..+0x7EB`.
///
/// # Confidence
/// medium - the record selection, the negation and the store are literal; the
/// `0x801611C0` role is inferred from the atan-shaped argument order.
pub unsafe fn met_toge_set_heading_from_lane_vector_80b10f80(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let lane = tog.lane() as usize;
    let other = (lane ^ 1) & 0xFF;
    // observed: `lwzx` from the word table at `0x80B31FF8` (`W96_TRAIL_LANE`)
    // by `lane * 4`, unchecked, then `<< 3` and a 32-bit `add`.
    let lane_word = |n: usize| platform::read_u32(rel(0x80B3_1FF8usize) + n * 4);
    let head = (this as u32).wrapping_add(lane_word(lane) << 3) as usize;
    let head_obj = SpikeTopHead::at(head as usize);
    let tail = (this as u32).wrapping_add(lane_word(other) << 3) as usize;
    let tail_obj = SpikeTopTail::at(tail as usize);
    let mut delta_x = head_obj.unk_5ec() - tail_obj.unk_5ec();
    if act.facing() != 0 {
        delta_x = -delta_x;
    }
    let delta_y = head_obj.unk_5f0() - tail_obj.unk_5f0();
    let angle = call2_f64_f64(C_M_ATAN2S, -delta_y as f64, delta_x as f64);
    body.angle().set_x((angle as u16) as i16);
}

/// Sets the collision offsets from the heading, mirrored by facing.
///
/// # Original
/// - Ghidra: `FUN_80b11020` at `0x80B11020` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11020_FUN_80b11020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x164` and `+0x168`.
///
/// # Safety
/// The trig helpers must be callable.
///
/// # Confidence
/// medium - both stores and the constants are literal; the sine/cosine roles
/// are inferred from the perpendicular use.
pub unsafe fn met_toge_set_collision_offsets_80b11020(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // `sth` then `psq_l ..,1,3`: the halfword is widened unsigned.
    let angle = (body.angle().x().wrapping_add(0x4000) as u16) as f32 * W96_ANGLE_UNIT;
    let sine = call1_f64_ret_f64(MATH_COS_F_IDX, angle as f64) as f32;
    let cosine = call1_f64_ret_f64(MATH_SIN_F_IDX, angle as f64) as f32;
    if act.facing() == 0 {
        act.cc().set_unk_1c(-8.0 * sine);
        act.cc().set_unk_20(8.0 * cosine);
    } else {
        act.cc().set_unk_1c(8.0 * sine);
        act.cc().set_unk_20(8.0 * cosine);
    }
}

/// Advances the trail point for the next frame: it picks the step for the row, tests the floor on
/// the two sides, turns the side when the floor test fails, and writes the new trail point
/// position.
///
/// # Original
/// - Ghidra: `FUN_80b110f0` at `0x80B110F0` (524 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b110f0_FUN_80b110f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The image reads the pair from
///   the incoming `r3`/`r4` (`mr r26,r3`, `mr r27,r4`): **`r3` is the output
///   buffer and `r4` the actor** (every field is read from `r27`, and the two
///   results are stored through `r26`). The caller `0x80B11CF0` passes
///   `addi r3,r1,16` and `mr r4,r30` at `0x80B11DFC`/`0x80B11E00` (call at
///   `0x80B11E04`).
///
/// # Arguments
/// * `out` - two-float output; `r3` at the entry.
/// * `this` - the trail actor; `r4` at the entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x5C9`, `+0xE8` and `+0xEC`, and writes the two output floats.
///
/// # Safety
/// `out` must address two writable floats and both trail-end records must be
/// readable.
///
/// # Confidence
/// medium - the probe sequence and every table index are literal.
pub unsafe fn met_toge_step_trail_point_with_floor_turn_80b110f0(out: usize, this: usize) {
    let speed = DBaseActor::at(this).speed();
    if platform::read_u8(rel(FLAG_80B78D18)) == 0 {
        write_f32(rel(TBL_80B78D20), 0.0);
        crate::game::layouts::AgTblTbl80b78d20::at(rel(TBL_80B78D20)).set_word_4_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78d20::at(rel(TBL_80B78D20)).set_word_8_f32(8.0);
        crate::game::layouts::AgTblTbl80b78d20::at(rel(TBL_80B78D20)).set_word_c_f32(0.0);
        crate::game::layouts::AgTblTbl80b78d20::at(rel(TBL_80B78D20)).set_word_10_f32(0.0);
        crate::game::layouts::AgTblTbl80b78d20::at(rel(TBL_80B78D20)).set_word_14_f32(8.0);
        crate::game::layouts::AgTblTbl80b78d20::at(rel(TBL_80B78D20)).set_word_18_f32(-8.0);
        crate::game::layouts::AgTblTbl80b78d20::at(rel(TBL_80B78D20)).set_word_1c_f32(0.0);
        platform::write_u8(rel(FLAG_80B78D18), 1);
    }
    let lane = crate::game::layouts::DaEnTogeMet::at(this as usize).lane() as usize;
    // observed: `lwzx r28,r3,r0` - a word table at `0x80B32040` indexed by
    // `+0x5C8 * 4` (negated with `neg` when the lane is set).
    let mut step = platform::read_i32(
        rel(TBL_80B32040) + crate::game::layouts::DaEnTogeMet::at(this as usize).row() as usize * 4,
    );
    if lane != 0 {
        step = step.wrapping_neg();
    }
    // observed: `lwzx` from `0x80B31FF8` (`W96_TRAIL_LANE`) by `lane * 4`,
    // unchecked, then `<< 3`.
    let entry = (platform::read_u32(rel(0x80B3_1FF8usize) + lane * 4) << 3) as usize;
    let base_x = speed.x() + read_f32(this + DaEnTogeMet::OFFSET_TRAIL + entry);
    let base_y = speed.y() + read_f32(this + DaEnTogeMet::OFFSET_UNK_5F0 + entry);
    let mut side = crate::game::layouts::DaEnTogeMet::at(this as usize).side() as i32;
    let before = side;
    let mask = call3_f64_f64(
        D_BC_GET_UNIT_TYPE,
        (base_x + read_f32(rel(TBL_80B78D20) + side as usize * 8)) as f64,
        (base_y + read_f32(rel(TBL_80B78D20) + side as usize * 8 + 4)) as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
    if (mask & 0x803D) == 0 {
        side = (side + step) & 3;
    } else {
        let mask = call3_f64_f64(
            D_BC_GET_UNIT_TYPE,
            (base_x - read_f32(rel(TBL_80B78D20) + side as usize * 8)) as f64,
            (base_y - read_f32(rel(TBL_80B78D20) + side as usize * 8 + 4)) as f64,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
        );
        if (mask & 0x3D) != 0 {
            side = (side - step) & 3;
        }
    }
    if side != before {
        crate::game::layouts::DaEnTogeMet::at(this as usize).set_side(side as u8);
        w96_store_side(this, side as u8);
    }
    write_f32(out, speed.x() + read_f32(this + DaEnTogeMet::OFFSET_TRAIL + entry));
    write_f32(out + 4, speed.y() + read_f32(this + DaEnTogeMet::OFFSET_UNK_5F0 + entry));
}

/// Pushes a new trail point onto the lane chosen by the lane flag.
///
/// # Original
/// - Ghidra: `FUN_80b11300` at `0x80B11300` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11300_FUN_80b11300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `source` - two floats to insert.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shifts the 64-record trail and writes one record, through
/// [`met_toge_shift_trail_into_lane0_80b11360`] or [`met_toge_shift_trail_into_lane1_80b11480`].
///
/// # Safety
/// `source` must address two readable floats.
///
/// # Confidence
/// high - the dispatch byte and both callees are literal.
pub unsafe fn met_toge_push_trail_point_by_lane_80b11300(this: usize, source: usize) {
    let tog = DaEnTogeMet::at(this);
    let pair = GuestLocal::new([platform::read_u32(source), platform::read_u32(source + 4)]);
    if tog.lane() == 0 {
        met_toge_shift_trail_into_lane0_80b11360(this, pair.as_ptr() as usize);
    } else {
        met_toge_shift_trail_into_lane1_80b11480(this, pair.as_ptr() as usize);
    }
}

/// Shifts the trail words up by one point and stores the new point at the head of lane zero.
///
/// # Original
/// - Ghidra: `FUN_80b11360` at `0x80B11360` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11360_FUN_80b11360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `source` - the record to insert, two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5F4..+0x7EB` and then `+0x5EC`/`+0x5F0`.
///
/// # Safety
/// The actor must own `+0x5EC..+0x7EB`; `source` must be readable.
///
/// # Confidence
/// high - the descending 126-word copy and the final pair are literal.
pub unsafe fn met_toge_shift_trail_into_lane0_80b11360(this: usize, source: usize) {
    let tog = DaEnTogeMet::at(this);
    for index in (0..126usize).rev() {
        let word = crate::game::layouts::DaEnTogeMet::at(this).trail_at(index as usize);
        crate::game::layouts::DaEnTogeMet::at(this).set_unk_5f4_at(index as usize, word);
    }
    tog.set_trail(platform::read_u32(source));
    tog.set_unk_5f0(platform::read_u32(source + 4));
}

/// Shifts the trail words down by one point and stores the new point at the far end of lane one.
///
/// # Original
/// - Ghidra: `FUN_80b11480` at `0x80B11480` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11480_FUN_80b11480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `source` - the record to insert, two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC..+0x7E3` and then `+0x7E4`/`+0x7E8`.
///
/// # Safety
/// The actor must own `+0x5EC..+0x7EB`; `source` must be readable.
///
/// # Confidence
/// high - the ascending 126-word copy and the final pair are literal.
pub unsafe fn met_toge_shift_trail_into_lane1_80b11480(this: usize, source: usize) {
    let tog = DaEnTogeMet::at(this);
    for index in 0..126usize {
        let word = crate::game::layouts::DaEnTogeMet::at(this).unk_5f4_at(index);
        crate::game::layouts::DaEnTogeMet::at(this).set_trail_at(index, word);
    }
    tog.set_trail_far_x(f32::from_bits(platform::read_u32(source)));
    tog.set_trail_far_y(f32::from_bits(platform::read_u32(source + 4)));
}

/// Computes the actor's rotated bounding box from its corner table and heading, and stores its
/// centre, bottom, width and height.
///
/// # Original
/// - Ghidra: `FUN_80b11780` at `0x80B11780` (680 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11780_FUN_80b11780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5D0`, `+0x5D4`, `+0x5D8`, `+0x5DC`, `+0x5E0` and `+0x5E4`.
///
/// # Safety
/// The trig helpers must be callable and the lazy table writable.
///
/// # Confidence
/// high - the eight products, the reduction chain and all six stores are
/// literal; only the sine/cosine naming is inferred.
pub unsafe fn met_toge_compute_rotated_bounds_80b11780(this: usize) {
    let tog = DaEnTogeMet::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if platform::read_u8(rel(FLAG_80B78D40)) == 0 {
        write_f32(rel(TBL_80B78D48), -10.0);
        crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).set_word_4_f32(18.0);
        crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).set_word_8_f32(10.0);
        crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).set_word_c_f32(18.0);
        crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).set_word_10_f32(-10.0);
        crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).set_word_14_f32(-2.0);
        crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).set_word_18_f32(10.0);
        crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).set_word_1c_f32(-2.0);
        platform::write_u8(rel(FLAG_80B78D40), 1);
    }
    let angle = if act.facing() == 1 {
        body.angle().x()
    } else {
        body.angle().x().wrapping_neg()
    };
    // `sth r30` then `psq_l ..,1,3`: the halfword is widened unsigned.
    let sine = call1_f64_ret_f64(MATH_COS_F_IDX, ((angle as u16) as f32 * W96_ANGLE_UNIT) as f64) as f32;
    let cosine =
        call1_f64_ret_f64(MATH_SIN_F_IDX, ((angle as u16) as f32 * W96_ANGLE_UNIT) as f64) as f32;
    let corner_0x = read_f32(rel(TBL_80B78D48));
    let corner_0y = crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).word_4_f32();
    let corner_1x = crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).word_8_f32();
    let corner_1y = crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).word_c_f32();
    let corner_2x = crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).word_10_f32();
    let corner_2y = crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).word_14_f32();
    let corner_3x = crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).word_18_f32();
    let corner_3y = crate::game::layouts::AgTblTbl80b78d48::at(rel(TBL_80B78D48)).word_1c_f32();
    let x_1 = sine * corner_1x - cosine * corner_1y;
    let y_1 = cosine * corner_0x + sine * corner_0y;
    let x_0 = sine * corner_0x - cosine * corner_0y;
    let y_0 = cosine * corner_1x + sine * corner_1y;
    let x_2 = sine * corner_2x - cosine * corner_2y;
    let y_2 = cosine * corner_2x + sine * corner_2y;
    let x_3 = sine * corner_3x - cosine * corner_3y;
    let y_3 = cosine * corner_3x + sine * corner_3y;
    let mut max_x = x_0;
    if max_x < x_1 {
        max_x = x_1;
    }
    if max_x < x_2 {
        max_x = x_2;
    }
    if max_x < x_3 {
        max_x = x_3;
    }
    let mut min_x = x_0;
    if x_1 < min_x {
        min_x = x_1;
    }
    if x_2 < min_x {
        min_x = x_2;
    }
    if x_3 < min_x {
        min_x = x_3;
    }
    let mut max_y = y_0;
    if max_y < y_1 {
        max_y = y_1;
    }
    if max_y < y_2 {
        max_y = y_2;
    }
    if max_y < y_3 {
        max_y = y_3;
    }
    let mut min_y = y_0;
    if y_1 < min_y {
        min_y = y_1;
    }
    if y_2 < min_y {
        min_y = y_2;
    }
    if y_3 < min_y {
        min_y = y_3;
    }
    let centre_x = 0.5 * (max_x + min_x);
    tog.set_saved_pos_z_bits(body.pos().z().to_bits());
    tog.set_box_bottom_y(body.pos().y() + min_y);
    tog.set_box_centre_x(body.pos().x() + centre_x);
    tog.set_box_width(max_x - min_x);
    tog.set_box_height(max_y - min_y);
    tog.set_unk_5e4(32.0);
}

/// Returns the speed of the first actor of kind 0x79 found in the list, or zero when there is none.
///
/// # Original
/// - Ghidra: `FUN_80b11a30` at `0x80B11A30` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11a30_FUN_80b11a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The word at `+0x394` of the first kind-`0x79` actor, or `0.0` when there is
/// none. The export prints a `double` return because the value is widened on
/// the way out.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80162D50` must be callable.
///
/// # Confidence
/// high - the lookup, the fallback and the load are literal.
pub unsafe fn met_toge_read_float_of_first_kind79_actor_80b11a30() -> f32 {
    let actor = call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x79, 0) as usize;
    if actor != 0 {
        read_f32(actor + crate::enemies::common_ag::STATE_MGR)
    } else {
        0.0
    }
}

/// Handles a hit by the other actor: it adds a score, plays the hit effect at the box position and
/// the hit sound, sets the side away from the other actor, sets the speed and switches to the
/// die-break state.
///
/// # Original
/// - Ghidra: `FUN_80b11a70` at `0x80B11A70` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11a70_FUN_80b11a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `other` - the actor that hit it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reports damage, rewrites the position and velocity, plays a sound and
/// enters a state.
///
/// # Safety
/// `0x8042CC8C` and `0x80429D5C` must be valid, and the sound call must accept
/// the converted position.
///
/// # Confidence
/// medium - every store and constant is literal; the sound call's four
/// arguments are read literally but their roles are inferred.
pub unsafe fn met_toge_handle_hit_by_other_80b11a70(this: usize, other: usize) {
    let tog = DaEnTogeMet::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let behind = DBaseActor::at(other).pos().x() <= body.pos().x();
    w90_call6_f64x2(
        D_SCORE_MNG_SCORE_SET,
        24.0,
        read_f32(DATA_8042CC8C) as f64,
        platform::read_u32(DATA_8042A050),
        this as u32,
        1,
        0,
    );
    platform::in_frame(rel(0x80B1_1780u32), || met_toge_compute_rotated_bounds_80b11780(this));
    let position = GuestLocal::new([
        tog.box_centre_x(),
        tog.box_bottom_y() + 0.5 * tog.box_height(),
        5500.0f32,
    ]);
    call2(
        D_EN_HITDAMAGE_EFFECT,
        this as u32,
        position.as_ptr() as u32,
    );
    let sound = platform::read_u32(ENEMY_SOUND);
    let mut vector = GuestLocal::new([0u32; 2]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        vector.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        0x17B,
        vector.as_mut_ptr() as u32,
        0,
    );
    let side = if behind { 0u8 } else { 1u8 };
    tog.set_unk_5cb(side);
    body.speed().set_x(platform::read_u8(DATA_8042C1A0 + side as usize) as i8 as f32);
    body.speed().set_y(3.0);
    body.speed().set_z(0.0);
    act.set_unk_390(true);
    switch_state(this, rel(STATE_DIE_BREAK));
    invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
}

/// Creates the actor: it allocates the object, constructs its base, heap, model, animation, shell
/// model and trail arrays, and returns the object or zero.
///
/// # Original
/// - Ghidra: `FUN_80b0fd70` at `0x80B0FD70` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fd70_FUN_80b0fd70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x7F8` bytes and writes `+0x60`, `+0x540`, `+0x584`, `+0x5CA`
/// and the `+0x5EC` pool header.
///
/// # Safety
/// The allocator, the three holder constructors and the pool builder must be
/// callable.
///
/// # Confidence
/// high - the size, the vtable, the pool parameters and every call are
/// literal.
pub unsafe fn da_en_toge_met_c_class_init_80b0fd70() -> usize {
    let object = call1(F_BASE_NW, 0x7F8) as usize;
    let object_obj = SpikeTopObject::at(object as usize);
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        object_fbase.set_unk_60(rel(VTABLE_80B68BF8));
        call1(D_HEAP_ALLOCATOR_CT, object_obj.unk_524_addr());
        object_obj.set_unk_540(0);
        call1(MDL_CT, object_obj.unk_544_addr());
        call1(FANM_CT, (object + SpikeTopObject::OFFSET_UNK_584) as u32);
        object_obj.set_unk_584(rel(VTABLE_80B330E0));
        call1(SMDL_CT, object_obj.unk_5bc_addr());
        object_obj.set_unk_5ca(0);
        call5(
            CONSTRUCT_ARRAY,
            object_obj.unk_5ec_addr(),
            rel(DATA_80A2FC30) as u32,
            rel(EN115_FN_80A00240) as u32,
            8,
            0x40,
        );
    }
    object
}

/// Builds the actor's models: it creates the heap, loads the body resource and its animation and
/// the shell model, sets the soft light on both, and adjusts the heap.
///
/// # Original
/// - Ghidra: `FUN_80b0ff50` at `0x80B0FF50` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ff50_FUN_80b0ff50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `met_toge` actor.
///
/// # Side effects
/// Loads the archive and writes `+0x540`, `+0x544`, `+0x584` and `+0x5BC`.
///
/// # Safety
/// `this` must be the freshly constructed object.
///
/// # Confidence
/// high - both node names, the archive name, the loader and the clip pair are
/// literal.
pub unsafe fn met_toge_create_models_80b0ff50(this: usize) {
    let tog = DaEnTogeMet::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        tog.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_MET_TOGE) as u32,
        rel(STR_G3D_MET_TOGE_BRRES) as u32,
    );
    tog.set_res_file(model);
    let node = call2(RES_FILE_GET_RES_MDL, (this + DaEnTogeMet::OFFSET_RES_FILE) as u32, rel(STR_MET_TOGE) as u32);
    let mut nodes = GuestLocal::new([node]);
    call6(
        MDL_CREATE,
        (this + DaEnTogeMet::OFFSET_MODEL) as u32,
        nodes.as_mut_ptr() as u32,
        tog.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + DaEnTogeMet::OFFSET_MODEL) as u32);

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnTogeMet::OFFSET_RES_FILE) as u32, rel(STR_WALK) as u32);
    let mut clip_word = GuestLocal::new([clip]);
    let mut pair = GuestLocal::new([node, clip]);
    call5(
        ANM_CHR_CREATE,
        tog.anm_addr(),
        pair.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        tog.heap_addr(),
        0,
    );
    let shell = call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnTogeMet::OFFSET_RES_FILE) as u32,
        rel(STR_MET_TOGE_SHELL) as u32,
    );
    let mut shell_word = GuestLocal::new([shell]);
    call6(
        SMDL_CREATE,
        (this + DaEnTogeMet::OFFSET_SHELL) as u32,
        shell_word.as_mut_ptr() as u32,
        tog.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + DaEnTogeMet::OFFSET_SHELL) as u32);
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, tog.heap_addr());
}

// --- 130b.11 `0x80B115A0` yaw-pitch-yaw spawn matrix ------------------------

/// Builds the spawn transform: it composes yaw, two yaw corrections around the side's base yaw,
/// pitch and roll with a lift, takes the translated point, and passes the matrix and a scale to the
/// spawn routine at 0x800B8700 and then 0x802DCA98.
///
/// # Original
/// - Ghidra: `FUN_80b115a0` at `0x80B115A0` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b115a0_FUN_80b115a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` position, `+0x100`/`+0x102`/`+0x104`
///   pitch/yaw/roll, `+0x348` side, `+0x484` render-item builder.
///
/// # Returns
/// The flag returned by `0x800B8700`.
///
/// # Side effects
/// Builds two matrices and a 60-byte descriptor, then destroys the descriptor
/// through `0x802DCA98`.
///
/// # Safety
/// `this` and the render-item builder must be live.
///
/// # Confidence
/// high - all six rotation operands, the three vectors, the `1.15` triple and
/// the `0x3C` temporary stride are literal; the rotation order is preserved.
pub unsafe fn met_toge_create_ice_from_transform_80b115a0(this: usize) -> u32 {
    let toge_met = DaEnTogeMet::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let mut matrix = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        body.pos().x() as f64,
        body.pos().y() as f64,
        body.pos().z() as f64,
        matrix.as_mut_ptr() as u32,
    );

    let yaw = GuestLocal::new([(body.angle().y() as u16), 0]);
    call2(M_MTX_YROT_M, matrix.as_mut_ptr() as u32, yaw.as_ptr() as u32);

    let side = act.facing() as usize;
    let side_yaw = read_i16(rel(0x80B3_1FF0) + side * 2);
    let relative = GuestLocal::new([side_yaw.wrapping_sub(body.angle().y()) as u16, 0]);
    call2(M_MTX_YROT_M, matrix.as_mut_ptr() as u32, relative.as_ptr() as u32);

    let pitch = GuestLocal::new([(body.angle().x() as u16), 0]);
    call2(M_MTX_XROT_M, matrix.as_mut_ptr() as u32, pitch.as_ptr() as u32);

    let inverse = GuestLocal::new([body.angle().y().wrapping_sub(side_yaw) as u16, 0]);
    call2(M_MTX_YROT_M, matrix.as_mut_ptr() as u32, inverse.as_ptr() as u32);

    let roll = GuestLocal::new([(body.angle().z() as u16), 0]);
    call2(M_MTX_ZROT_M, matrix.as_mut_ptr() as u32, roll.as_ptr() as u32);

    let mut lift = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_0_2) as f64,
        ro_f32(F_10) as f64,
        ro_f32(F_0_2) as f64,
        lift.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        matrix.as_ptr() as u32,
        lift.as_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut point = GuestLocal::new([0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        point.as_mut_ptr() as u32,
    );
    let base = point.as_mut_ptr() as usize;
    write_f32(base + 4, read_f32(base + 4) - ro_f32(F_11));

    let mut descriptor = GuestLocal::new([0u32; 15]);
    let desc = descriptor.as_mut_ptr() as usize;
    platform::write_u32(desc, 0);
    platform::write_u32(desc + 4, point[0]);
    platform::write_u32(desc + 8, platform::read_u32(base + 4));
    platform::write_u32(desc + 0x0C, point[2]);
    let scale = platform::read_u32(rel(0x80B3_2050));
    descriptor[4] = scale;
    descriptor[5] = scale;
    descriptor[6] = scale;
    for entry in descriptor.iter_mut().skip(7) {
        *entry = 0;
    }

    let result = call3(D_ICE_MNG_CREATE_ICE, toge_met.unk_484_addr(), desc as u32, 1);
    call4(DESTROY_ARR, desc as u32, rel(0x80A0_B5A0), 0x3C, 1);
    result
}
