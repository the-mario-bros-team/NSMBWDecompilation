//! `daEnJellyFish_c`, the jellyfish that sinks and kicks back up (37 functions).
//!
//! It cycles through three states: `Wait` (bob in place), `MoveDown` (sink toward the dive
//! depth, chasing a player below) and `MoveUp` (kick back to its home height). Each state's
//! handlers use `action_state` for their own steps. Start at [`da_en_jelly_fish_create`] (create), then the
//! state handlers; the eye tracking is [`jellybeam_update_has_target_and_eye_80a8d970`] to [`jellybeam_tick_eye_anim_timer_if_mode_0_80a8e190`]; the glowing light is
//! the block `DaEnJellyFishLight` embedded at `+0x6A8` (the functions whose argument is called
//! `actor` but that take `jelly.light()` work on that block).
//!
//! Fields: `layouts/enemies-hz/daEnJellyFish_c.json` and `daEnJellyFishLight_c.json`.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DBase};

/// `m3d::anmTexPat_c::checkFrame( float, long ) const`.
const ANM_TEX_PAT_CHECK_FRAME: usize = 0x8016_6F30;
/// `m3d::anmTexSrt_c::getFrameMax( long ) const`.
const ANM_TEX_SRT_GET_FRAME_MAX: usize = 0x8016_7B80;
/// `m3d::bmdl_c::setTevColor( unsigned long, _GXTevRegID, _GXColor, bool )`.
const BMDL_SET_TEV_COLOR: usize = 0x8016_85E0;
/// `m3d::scnLeaf_c::setPriorityDraw( int, int )`.
const SCN_LEAF_SET_PRIORITY_DRAW: usize = 0x8016_A2A0;
/// `mHeapAllocator_c::adjustFrmHeap( void )`.
const M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP: usize = 0x8016_A8E0;
/// `nw4r::g3d::ResMdl::GetResMat( const char* ) const`.
const RES_MDL_GET_RES_MAT_8023B760: usize = 0x8023_B760;
/// `nw4r::g3d::ScnMdl::CopiedMatAccess::GetResTexSrt( bool )`.
const COPIED_MAT_ACCESS_GET_RES_TEX_SRT: usize = 0x8025_C470;
/// `nw4r::g3d::ScnMdl::CopiedMatAccess::__ct( nw4r::g3d::ScnMdl*, unsigned long )`.
const COPIED_MAT_ACCESS_CT: usize = 0x8025_C660;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DEn, DaEnJellyFish, DaEnJellyFishLight, FBase};
use crate::platform::rel;

// Constants the code reads from the module's data (values in the comments), and the addresses of
// its strings and state ID objects.
const ZERO: usize = DAT_80B2E768; // 0.0
const SWIM_UP_SPEED: usize = DAT_80B2E774; // 1.0
const SWIM_DOWN_SPEED: usize = DAT_80B2E778; // -0.4
const ONE: usize = DAT_80B2E780; // 1.0
const BLEND_RATE_CAP_F64: usize = DAT_80B2E788; // 0.01 (double)
const BLEND_RATE_CAP: usize = DAT_80B2E790; // 0.01
const BLEND_RATE_FLOOR: usize = DAT_80B2E794; // -0.01
const ZERO_PAIR: usize = DAT_80B2E798; // 0.0
const SPAWN_Z: usize = DAT_80B2E7BC; // 1468.0
const CENTER_Y_OFFSET: usize = DAT_80B2E7C0; // 3.0
const SIZE_OFFSET_Y: usize = DAT_80B2E7C4; // -125.0
const F200: usize = DAT_80B2E7C8; // 200.0
const F500: usize = DAT_80B2E7CC; // 500.0
const DIVE_DEPTH_UNIT: usize = DAT_80B2E7D0; // 16.0
const GLOW_MIN: usize = DAT_80B2E7D4; // 50.0
const F15: usize = DAT_80B2E7D8; // 15.0
const INT_TO_F64_BIAS: usize = DAT_80B2E7E0; // 2^52+2^31 (double)
const MOVE_UP_LIGHT_STEP: usize = DAT_80B2E7EC; // -2.5
const ANIM_BLEND_FRAMES: usize = DAT_80B2E7F0; // 5.0
const F0_2: usize = DAT_80B2E7F4; // 0.2
const LIGHT_STEP_GROWTH: usize = DAT_80B2E7F8; // 1.05
const TWO: usize = DAT_80B2E7FC; // 2.0
const CHASE_SPEED_SCALE: usize = DAT_80B2E800; // 2.5
const LIGHT_BLEND_TARGET: usize = DAT_80B2E804; // 120.0
const CHASE_BLEND_RATE: usize = DAT_80B2E808; // 7.0
const BLEND_DAMPING: usize = DAT_80B2E80C; // 0.95
const IDLE_BLEND_RATE: usize = DAT_80B2E810; // 6.0
const HALF: usize = DAT_80B2E814; // 0.5
const F0_45: usize = DAT_80B2E818; // 0.45
const FOUR: usize = DAT_80B2E81C; // 4.0
const F80: usize = DAT_80B2E820; // 80.0
const F2_4: usize = DAT_80B2E824; // 2.4
const F0_98: usize = DAT_80B2E828; // 0.98
const F17: usize = DAT_80B2E82C; // 17.0
const F10: usize = DAT_80B2E830; // 10.0
const F13: usize = DAT_80B2E834; // 13.0
const F11: usize = DAT_80B2E838; // 11.0
const BOB_DAMPING_F64: usize = DAT_80B2E840; // 0.98 (double)
const F0_08: usize = DAT_80B2E848; // 0.08
const F23: usize = DAT_80B2E84C; // 23.0
const F25: usize = DAT_80B2E85C; // 25.0
const F170: usize = DAT_80B2E860; // 170.0
const F48: usize = DAT_80B2E864; // 48.0
const EYE_YAW_STEP: usize = DAT_80B2E868; // 0.03
const EYE_PITCH_STEP: usize = DAT_80B2E86C; // 0.02
const F0_15: usize = DAT_80B2E870; // 0.15
const F100: usize = DAT_80B2E874; // 100.0
const NEG_0_2: usize = DAT_80B2E878; // -0.2
const NEG_0_15: usize = DAT_80B2E87C; // -0.15
const NEG_0_1: usize = DAT_80B2E880; // -0.1
const F0_1: usize = DAT_80B2E884; // 0.1
const NEG_0_06: usize = DAT_80B2E888; // -0.06
const F0_06: usize = DAT_80B2E88C; // 0.06
const F150: usize = DAT_80B2E890; // 150.0
const F70: usize = DAT_80B2E894; // 70.0
const STATE_WAIT: usize = DAT_80B73CB8; // daEnJellyFish c::StateID Wait
const STATE_MOVE_UP: usize = DAT_80B73CF8; // daEnJellyFish c::StateID MoveUp
const STATE_MOVE_DOWN: usize = DAT_80B73D38; // daEnJellyFish c::StateID MoveDown
const PATH_ARCHIVE: usize = STR_80B4F57C; // "g3d/kurage.brres"
const MODEL_NAME: usize = STR_80B4F590; // "kurage"
const CLIP_WAIT: usize = STR_80B4F610; // "wait"
const CLIP_EYE: usize = STR_80B4F618; // "eye_anim"
const CLIP_BGM: usize = STR_80B4F624; // "BGM_anim"
const CLIP_SWIM_UP_START: usize = STR_80B4F630; // "swim_up_st"
const CLIP_SWIM_UP_END: usize = STR_80B4F63C; // "swim_up_ed"
const CLIP_SWIM_UP: usize = STR_80B4F648; // "swim_up"
const CLIP_SWIM_DOWN_START: usize = STR_80B4F650; // "swim_down_st"
const CLIP_SWIM_DOWN: usize = STR_80B4F660; // "swim_down"
const CLIP_EYE_SEARCH: usize = STR_80B4F670; // "eye_search_anim"
const MATERIAL_EYE: usize = STR_80B4F680; // "mat_kurage_eye"
const MODEL_LIGHT_MASK: usize = W152_STR_80B4F598; // "kurage_light_mask"
const MODEL_LIGHT_DISPLAY: usize = W152_STR_80B4F5AC; // "kurage_light_display"
const MODEL_LIGHT_FOG: usize = W152_STR_80B4F5C4; // "kurage_light_fog"
const CLIP_LIGHT_DISPLAY_ANG: usize = W152_STR_80B4F5D8; // "kurage_light_display_ang"
const CLIP_LIGHT_DISPLAY_NOI: usize = W152_STR_80B4F5F4; // "kurage_light_display_noi"


/// `StateID_MoveUp` initialize: the jellyfish stops sideways, starts upward at 1.0 and plays
/// `swim_up_st`.
///
/// # Original
/// - Ghidra: `FUN_80a8cc20` at `0x80A8CC20` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8cc20_FUN_80a8cc20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Sets the speed, `action_state` 1 and `light_step`; binds the `swim_up_st` clip.
///
/// # Safety
/// The resource at `+0x540` and the holders must be live.
///
/// # Confidence
/// high - every store and clip name is explicit.
pub unsafe fn da_en_jelly_fish_initialize_state_move_up(actor: usize) {
    let speed = DBaseActor::at(actor).speed();
    let jelly = DaEnJellyFish::at(actor);
    speed.set_x(ro_f32(ZERO));
    speed.set_y(ro_f32(SWIM_UP_SPEED));
    speed.set_z(ro_f32(ZERO));
    DActor::at(actor).set_action_state(1);
    jelly.set_light_step(ro_f32(MOVE_UP_LIGHT_STEP));

    play_body_clip(
        jelly.res_file_addr(),
        jelly.model_addr(),
        jelly.body_anim_addr(),
        CLIP_SWIM_UP_START,
        1,
        ANIM_BLEND_FRAMES,
    );
}

/// `StateID_MoveUp` execute: kick upward, brake to a stop, then go back to `StateID_Wait`.
/// `action_state` steps: 1 the light flares and dies, 2 the braking is computed from the distance
/// to the home height, 3 braking with `swim_up` / `swim_up_ed`, 4 wait for the clip to end.
///
/// # Original
/// - Ghidra: `FUN_80a8ccd0` at `0x80A8CCD0` (656 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ccd0_FUN_80a8ccd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Updates the light blend, speed and clips; calls the eye helpers; may change state.
///
/// # Safety
/// The actor, its clip holders and its class vtable must be live.
///
/// # Confidence
/// medium - the flow is explicit, but the target-clear call
/// `FUN_80a8dd80()` lost its receiver and the GQR artefacts hide nothing
/// beyond the paired-single prologue.
pub unsafe fn da_en_jelly_fish_execute_state_move_up(actor: usize) {
    let speed = DBaseActor::at(actor).speed();
    let jelly = DaEnJellyFish::at(actor);
    if !jelly.has_target()
        && jelly.eye_mode() == 1
        && crate::platform::call1(crate::platform::rel(0x80A8_DD80usize), actor as u32) != 0
    {
        platform::in_frame(rel(0x80A8_DE20u32), || jellybeam_reset_eyes_80a8de20(actor));
    }

    let draw = jelly.unk_8c4() + ro_f32(F0_2);
    jelly.set_unk_8c4(draw);
    if ro_f32(F15) <= draw {
        jelly.set_unk_8c4(ro_f32(F15));
    }

    call1(D_EN_POS_MOVE, actor as u32);

    let state = DActor::at(actor).action_state();
    if state == 1 {
        let step = jelly.light_step() * ro_f32(LIGHT_STEP_GROWTH);
        jelly.set_light_step(step);
        let total = jelly.light().blend_value() + step;
        jelly.light().set_blend_value(total);
        if total < ro_f32(ZERO) {
            platform::in_frame(rel(0x80A8_C1C0u32), || {
                jellybeam_reset_light_anim_frames_to_zero_80a8c1c0(jelly.light().addr as usize)
            });
            DActor::at(actor).set_action_state(2);
        }
    } else if state == 2 {
        let rate = speed.y();
        let half = rate / ro_f32(F200);
        DActor::at(actor).set_action_state(3);
        jelly.set_stroke_speed(rate);
        jelly.set_brake_accel(ro_f32(ZERO));
        let gap = jelly.home_pos().y() - DBaseActor::at(actor).pos().y();
        jelly.set_brake_speed(half);
        if ro_f32(ZERO) != gap {
            let diff = half - rate;
            jelly.set_brake_accel((ro_f32(TWO) * rate * diff + diff * diff) / (ro_f32(TWO) * gap));
        }
    } else if state == 3 {
        if jelly.brake_speed().abs() < speed.y().abs() {
            speed.set_y(speed.y() + jelly.brake_accel());
            if call1(FANM_IS_STOP, jelly.body_anim_addr()) != 0 && !jelly.stroke_clip_bound() {
                play_body_clip(
                    jelly.res_file_addr(),
                    jelly.model_addr(),
                    jelly.body_anim_addr(),
                    CLIP_SWIM_UP,
                    0,
                    ANIM_BLEND_FRAMES,
                );
                jelly.set_stroke_clip_bound(true);
            }
        } else {
            // observed: the clip frame is compared to `+0x5AC - 1.0`; the
            // export round-trips the subtraction through `float`.
            let frame = call1_ret_f32(BANM_GET_FRAME, jelly.body_anim_addr()) as f64;
            let expected = ((jelly.body_anim_end() as f64) - ro_f32(ONE) as f64) as f32;
            if frame == expected as f64 {
                play_body_clip(
                    jelly.res_file_addr(),
                    jelly.model_addr(),
                    jelly.body_anim_addr(),
                    CLIP_SWIM_UP_END,
                    1,
                    ANIM_BLEND_FRAMES,
                );
                jelly.set_stroke_clip_bound(false);
                DActor::at(actor).set_action_state(4);
            }
        }
    } else if state == 4 && call1(FANM_IS_STOP, jelly.body_anim_addr()) != 0 {
        speed.set_y(ro_f32(ZERO));
        change_actor_state(actor, STATE_WAIT);
    }
}

/// `StateID_MoveDown` initialize: start sinking at 0.4 per frame (2.5 times that while chasing a
/// player) and flare the light.
///
/// # Original
/// - Ghidra: `FUN_80a8cf60` at `0x80A8CF60` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8cf60_FUN_80a8cf60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Sets the speed and `action_state` 1; restarts the light blend toward 120 at rate 6 (7 while
/// chasing) with damping 0.95.
///
/// # Safety
/// The blend block at `+0x6A8` must be constructed.
///
/// # Confidence
/// high - the two branches and the four constants are explicit.
pub unsafe fn da_en_jelly_fish_initialize_state_move_down(actor: usize) {
    let speed = DBaseActor::at(actor).speed();
    let jelly = DaEnJellyFish::at(actor);
    if !jelly.chasing() {
        speed.set_x(ro_f32(ZERO));
        speed.set_y(ro_f32(SWIM_DOWN_SPEED));
        speed.set_z(ro_f32(ZERO));
    } else {
        speed.set_y(ro_f32(CHASE_SPEED_SCALE) * ro_f32(SWIM_DOWN_SPEED));
        speed.set_x(ro_f32(ZERO));
        speed.set_z(ro_f32(ZERO));
    }
    DActor::at(actor).set_action_state(1);
    platform::in_frame(rel(0x80A8_C1C0u32), || jellybeam_reset_light_anim_frames_to_zero_80a8c1c0(jelly.light().addr as usize));
    if !jelly.chasing() {
        jellybeam_set_light_blend_params_80a8c3b0(
            ro_f32(LIGHT_BLEND_TARGET) as f64,
            ro_f32(IDLE_BLEND_RATE) as f64,
            ro_f32(BLEND_DAMPING) as f64,
            jelly.light().addr as usize,
        );
    } else {
        jellybeam_set_light_blend_params_80a8c3b0(
            ro_f32(LIGHT_BLEND_TARGET) as f64,
            ro_f32(CHASE_BLEND_RATE) as f64,
            ro_f32(BLEND_DAMPING) as f64,
            jelly.light().addr as usize,
        );
    }
}

/// `StateID_MoveDown` execute: sink to the dive depth, brake, hold 15 frames, then go to
/// `StateID_MoveUp`.
/// While not yet chasing it looks for a player below; once chasing it only tracks the eyes.
///
/// # Original
/// - Ghidra: `FUN_80a8d020` at `0x80A8D020` (832 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d020_FUN_80a8d020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Updates speed, height, light, clips and the hit box (cc `+0x20..+0x28`); may change state.
///
/// # Safety
/// The actor, its clip holders and its class vtable must be live.
///
/// # Confidence
/// medium - the flow is explicit, but two callees lost their receiver in the
/// export and the state-4 branch folds three constant loads into the `else if`
/// condition.
pub unsafe fn da_en_jelly_fish_execute_state_move_down(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let speed = DBaseActor::at(actor).speed();
    let jelly = DaEnJellyFish::at(actor);
    if !jelly.chasing() {
        if DActor::at(actor).action_state() == 1 {
            let target = platform::in_frame(rel(0x80A8_DB70u32), || {
                jellybeam_search_player_below_80a8db70(actor)
            });
            jelly.set_has_target(target != 0);
            if target != 0 {
                jelly.set_chasing(true);
                speed.set_x(ro_f32(ZERO));
                speed.set_y(ro_f32(CHASE_SPEED_SCALE) * ro_f32(SWIM_DOWN_SPEED));
                speed.set_z(ro_f32(ZERO));
            }
        }
    } else {
        crate::platform::call1(crate::platform::rel(0x80A8_D970usize), actor as u32);
    }

    call1(D_EN_POS_MOVE, actor as u32);

    let state = DActor::at(actor).action_state();
    if state == 1 {
        jellybeam_step_light_blend_toward_target_80a8c310(jelly.light().addr as usize);
        if pos.y() <= jelly.home_pos().y() - ro_f32(HALF) * jelly.dive_depth() {
            play_body_clip(
                jelly.res_file_addr(),
                jelly.model_addr(),
                jelly.body_anim_addr(),
                CLIP_SWIM_DOWN_START,
                1,
                ANIM_BLEND_FRAMES,
            );
            DActor::at(actor).set_action_state(2);
        }
        let draw = jelly.unk_8c4() - ro_f32(F0_45);
        jelly.set_unk_8c4(draw);
        if draw <= ro_f32(FOUR) {
            jelly.set_unk_8c4(ro_f32(FOUR));
        }
    } else if state == 2 {
        let rate = speed.y();
        let half = rate / ro_f32(F80);
        jelly.set_stroke_speed(rate);
        jelly.set_brake_accel(ro_f32(ZERO));
        jelly.set_brake_speed(half);
        let gap = (jelly.home_pos().y() - jelly.dive_depth()) - pos.y();
        if ro_f32(ZERO) != gap {
            let diff = half - rate;
            jelly.set_brake_accel((ro_f32(TWO) * rate * diff + diff * diff) / (ro_f32(TWO) * gap));
        }
        let frame = call2_ret_f32(ANM_TEX_SRT_GET_FRAME_MAX, jelly.light().mask_anim_addr(), 0);
        jellybeam_set_light_blend_params_80a8c3b0(
            ((frame as f64) - ro_f32(ONE) as f64) as f32 as f64,
            ro_f32(F2_4) as f64,
            ro_f32(F0_98) as f64,
            jelly.light().addr as usize,
        );
        DActor::at(actor).set_action_state(3);
    } else if state == 3 {
        if jelly.brake_speed().abs() < speed.y().abs() {
            speed.set_y(speed.y() + jelly.brake_accel());
            if call1(FANM_IS_STOP, jelly.body_anim_addr()) != 0 && !jelly.stroke_clip_bound() {
                play_body_clip(
                    jelly.res_file_addr(),
                    jelly.model_addr(),
                    jelly.body_anim_addr(),
                    CLIP_SWIM_DOWN,
                    0,
                    ANIM_BLEND_FRAMES,
                );
                jelly.set_stroke_clip_bound(true);
                DActor::at(actor).cc().set_unk_20(ro_f32(FOUR));
                DActor::at(actor).cc().set_unk_24(ro_f32(F17));
                DActor::at(actor).cc().set_unk_28(ro_f32(F10));
            }
            let draw = jelly.unk_8c4() - ro_f32(F0_2);
            jelly.set_unk_8c4(draw);
            if draw <= ro_f32(ZERO) {
                jelly.set_unk_8c4(ro_f32(ZERO));
            }
            jellybeam_step_light_blend_toward_target_80a8c310(jelly.light().addr as usize);
        } else {
            speed.set_y(ro_f32(ZERO));
            pos.set_y(jelly.home_pos().y() - jelly.dive_depth());
            jelly.set_wait_timer(0xF);
            DActor::at(actor).set_action_state(4);
        }
    } else if state == 4 {
        let remaining = (jelly.wait_timer() as i32) - 1;
        jelly.set_wait_timer(remaining as u32);
        if remaining < 1 {
            jelly.set_wait_timer(0);
            jelly.set_stroke_clip_bound(false);
            jelly.set_has_target(false);
            jelly.set_chasing(false);
            DActor::at(actor).cc().set_unk_20(ro_f32(CENTER_Y_OFFSET));
            DActor::at(actor).cc().set_unk_24(ro_f32(F13));
            DActor::at(actor).cc().set_unk_28(ro_f32(F11));
            change_actor_state(actor, STATE_MOVE_UP);
        }
    }
}

/// `StateID_Wait` initialize: play `wait`, draw a new wait of 100 to 299 frames and remember where
/// the bob is centred.
///
/// # Original
/// - Ghidra: `FUN_80a8d370` at `0x80A8D370` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d370_FUN_80a8d370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Sets `wait_timer`, `dive_origin`, `bob_up`, `bob_step`, `eye_mode` and `chasing`.
///
/// # Safety
/// The clip holders must be live.
///
/// # Confidence
/// high - every store and the two clip calls are explicit.
pub unsafe fn da_en_jelly_fish_initialize_state_wait(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let jelly = DaEnJellyFish::at(actor);
    play_body_clip(
        jelly.res_file_addr(),
        jelly.model_addr(),
        jelly.body_anim_addr(),
        CLIP_WAIT,
        0,
        ANIM_BLEND_FRAMES,
    );

    let countdown = call1(D_GAME_COM_GET_RANDOM, 200) as i32 + 100;
    jelly.set_wait_timer(countdown as u32);
    jelly.dive_origin().set_x(pos.x());
    jelly.dive_origin().set_y(pos.y());
    jelly.dive_origin().set_z(pos.z());
    jelly.set_bob_up(false);
    jelly.set_bob_step(ro_f32(F0_2));
    jelly.set_eye_mode(0);
    jelly.set_chasing(false);
}

/// `StateID_Wait` execute: bob 4 units around `dive_origin`; when the wait ends (or a player is
/// found) go to `StateID_MoveDown` from the top or bottom of the bob.
///
/// # Original
/// - Ghidra: `FUN_80a8d430` at `0x80A8D430` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d430_FUN_80a8d430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Moves the height; updates the bob fields and `wait_timer`; may change state.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// medium - the bob flow is explicit, but the dropped receiver of
/// `FUN_80a8d970()` and the `else if` constant loads are inferred.
pub unsafe fn da_en_jelly_fish_execute_state_wait(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let jelly = DaEnJellyFish::at(actor);
    crate::platform::call1(crate::platform::rel(0x80A8_D970usize), actor as u32);

    if !jelly.bob_up() {
        let next = pos.y() - ro_f32(F0_08);
        let floor = jelly.dive_origin().y() - ro_f32(FOUR);
        pos.set_y(next);
        if next <= floor {
            pos.set_y(floor);
            jelly.set_bob_up(true);
        }
    } else {
        let ceiling = ro_f32(FOUR) + jelly.dive_origin().y();
        // observed: `lfd f0,0xD8(r31)` (0x80B2E840, the double 0.98) / `fmul` /
        // `frsp`: a double constant, not the f32 at its first word.
        let step = (jelly.bob_step() as f64 * read_f64(rel(BOB_DAMPING_F64))) as f32;
        jelly.set_bob_step(step);
        let next = pos.y() + step;
        pos.set_y(next);
        if ceiling <= next {
            pos.set_y(ceiling);
            jelly.set_bob_up(false);
            jelly.set_bob_step(ro_f32(F0_2));
        }
    }

    let remaining = (jelly.wait_timer() as i32) - 1;
    jelly.set_wait_timer(remaining as u32);
    if remaining < 1 || jelly.has_target() {
        if !jelly.has_target() {
            jelly.set_chasing(false);
        } else {
            jelly.set_chasing(true);
        }
        if pos.y() == ro_f32(FOUR) + jelly.dive_origin().y()
            || pos.y() == jelly.dive_origin().y() - ro_f32(FOUR)
        {
            jelly.set_wait_timer(0);
            change_actor_state(actor, STATE_MOVE_DOWN);
        }
    }
}

/// The jellyfish leaves the water: play `swim_up_st` from frame 23 and set up the jump out (speed,
/// gravity, angle).
///
/// # Original
/// - Ghidra: `FUN_80a8d580` at `0x80A8D580` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d580_FUN_80a8d580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Binds the clip; writes speed, speed target, gravity, angle, `in_water` and `unk_8c0`.
///
/// # Safety
/// The clip holders must be live.
///
/// # Confidence
/// high - every store is explicit; the three copied globals are kept by
/// address.
pub unsafe fn da_en_jelly_fish_initialize_state_die_fall(actor: usize) {
    let speed = DBaseActor::at(actor).speed();
    let jelly = DaEnJellyFish::at(actor);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, jelly.res_file_addr(), rel(CLIP_SWIM_UP_START) as u32);
    let mut clip_word = GuestLocal::new(clip);
    call4(
        ANM_CHR_SET_ANM,
        jelly.body_anim_addr(),
        jelly.model_addr(),
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(ZERO) as f64,
        jelly.body_anim_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        ro_f32(F23) as f64,
        jelly.body_anim_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ANIM_BLEND_FRAMES) as f64,
        jelly.model_addr(),
        jelly.body_anim_addr(),
    );

    call1(D_EN_INITIALIZE_STATE_DIE_FALL, actor as u32);

    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(DAT_8042C1B8)));
    speed.set_x(DEn::at(actor).death_speed_x());
    speed.set_y(f32::from_bits(platform::read_u32(DAT_8042C1BC)));
    speed.set_z(ro_f32(ZERO));
    DBaseActor::at(actor).speed_target().set_x(ro_f32(ZERO));
    DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(DAT_8042C1C0)));
    DBaseActor::at(actor).speed_target().set_z(ro_f32(ZERO));
    DBaseActor::at(actor).angle().set_x(0);
    DBaseActor::at(actor).angle().set_y(0);
    DBaseActor::at(actor).angle().set_z(0);
    DEn::at(actor).set_in_water(true);
    jelly.set_unk_8c0(false);
}


/// Decides whether the jellyfish has a player to chase and starts or stops the eye search.
/// In `StateID_Wait` it searches for any player below; otherwise it only checks that the followed
/// player is still within reach.
///
/// # Original
/// - Ghidra: `FUN_80a8d970` at `0x80A8D970` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d970_FUN_80a8d970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Sets `has_target` and `eye_mode`; may bind `eye_search_anim` or reset the eyes.
///
/// # Safety
/// The object at `+0x394`, its vtable and the eye holder must be live.
///
/// # Confidence
/// medium - the branch structure is explicit; two virtual receivers are
/// inferred from the surrounding call sites.
pub unsafe fn jellybeam_update_has_target_and_eye_80a8d970(actor: usize) {
    let jelly = DaEnJellyFish::at(actor);
    if actor_state_is(actor, STATE_WAIT) != 0 {
        let found = platform::in_frame(rel(0x80A8_DB70u32), || jellybeam_search_player_below_80a8db70(actor));
        jelly.set_has_target(found != 0);
    } else {
        let found = platform::in_frame(rel(0x80A8_DAE0u32), || jellybeam_is_target_within_200_80a8dae0(actor));
        jelly.set_has_target(found != 0);
    }

    if !jelly.has_target()
        || jelly.eye_mode() != 0
        || jelly.eye_timer() <= ro_f32(ZERO)
    {
        if !jelly.has_target()
            && jelly.eye_mode() == 1
            && platform::in_frame(rel(0x80A8_DD80u32), || jellybeam_step_eyes_toward_center_80a8dd80(actor)) != 0
        {
            platform::in_frame(rel(0x80A8_DE20u32), || jellybeam_reset_eyes_80a8de20(actor));
        }
    } else {
        jelly.set_eye_mode(1);
        let clip = call2(RES_FILE_GET_RES_ANM_TEX_PAT, jelly.res_file_addr(), rel(CLIP_EYE_SEARCH) as u32);
        let mut clip_word = GuestLocal::new(clip);
        call5(
            ANM_TEX_PAT_SET_ANM,
            jelly.eye_anim_addr(),
            jelly.model_addr(),
            clip_word.as_mut_ptr() as u32,
            0,
            4,
        );
        call3(ANM_TEX_PAT_SET_PLAY_MODE, jelly.eye_anim_addr(), 1, 0);
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(ZERO) as f64,
            jelly.eye_anim_addr(),
            0,
        );
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(ZERO) as f64,
            jelly.eye_anim_addr(),
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(ZERO) as f64,
            jelly.model_addr(),
            jelly.eye_anim_addr(),
        );
    }
}

/// Returns 1 when the followed player is within 200 units on both axes.
///
/// # Original
/// - Ghidra: `FUN_80a8dae0` at `0x80A8DAE0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8dae0_FUN_80a8dae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor whose locked slot is `+0x8A8`.
///
/// # Returns
/// `1` when the player exists and both planar distances are below `200.0`;
/// `0` otherwise.
///
/// # Side effects
/// None; the lookup at `0x8005F900` is a pure query.
///
/// # Safety
/// The player table behind `0x8005F900` must be initialised.
///
/// # Confidence
/// high - the two distance tests and the limit are explicit.
pub unsafe fn jellybeam_is_target_within_200_80a8dae0(actor: usize) -> u32 {
    let pos = DBaseActor::at(actor).pos();
    let jelly = DaEnJellyFish::at(actor);
    let target = call1(DA_PY_MNG_GET_PLAYER, jelly.target_slot() as u32) as usize;
    u32::from(
        target != 0
            && (DBaseActor::at(target).pos().y() - pos.y()).abs() < ro_f32(F200)
            && (DBaseActor::at(target).pos().x() - pos.x()).abs() < ro_f32(F200),
    )
}

/// Looks for a player below the jellyfish (the followed one first), and remembers its number in
/// `target_slot`.
/// The height test wants the player more than 25 units below, within 170 vertically and 48
/// sideways.
///
/// # Original
/// - Ghidra: `FUN_80a8db70` at `0x80A8DB70` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8db70_FUN_80a8db70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor doing the search.
///
/// # Returns
/// `1` when a slot was found (and stores it in `+0x8A8`), `0` otherwise.
///
/// # Side effects
/// Sets `target_slot` and `target_locked`.
///
/// # Safety
/// The player table and the candidate vtables must be live.
///
/// # Confidence
/// medium - the loop and every comparison are explicit; the virtual receiver
/// and the first-byte store are inferred from the export's shape.
pub unsafe fn jellybeam_search_player_below_80a8db70(actor: usize) -> u32 {
    let pos = DBaseActor::at(actor).pos();
    let jelly = DaEnJellyFish::at(actor);
    if jelly.target_locked() {
        let target = call1(DA_PY_MNG_GET_PLAYER, jelly.target_slot() as u32) as usize;
        if target != 0
            && DBaseActor::at(target).pos().y()
                < pos.y() - ro_f32(F25)
            && (DBaseActor::at(target).pos().y() - pos.y()).abs()
                < ro_f32(F170)
            && (DBaseActor::at(target).pos().x() - pos.x()).abs()
                < ro_f32(F48)
        {
            return 1;
        }
    }

    for index in 0..4u32 {
        if jelly.target_locked()
            && (jelly.target_slot() as u32) == index
        {
            continue;
        }
        let candidate = call1(DA_PY_MNG_GET_PLAYER, index) as usize;
        if candidate == 0 {
            continue;
        }

        // observed: the export promotes the loop comparisons to `double`,
        // rounding the vertical difference through `float` on the way.
        let below = (DBaseActor::at(candidate).pos().y() as f64)
            < (((pos.y() as f64) - (ro_f32(F25) as f64)) as f32)
                as f64;
        let near_y = ((((DBaseActor::at(candidate).pos().y() as f64)
            - (pos.y() as f64)) as f32)
            .abs() as f64)
            < (ro_f32(F170) as f64);
        let near_x = ((DBaseActor::at(candidate).pos().x() - pos.x()).abs() as f64)
            < (ro_f32(F48) as f64);

        if below && near_y && near_x {
            let vtable = DBase::at(candidate).unk_60() as usize;
            let name = call1(
                platform::read_u32(vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize,
                candidate as u32,
            ) as usize;
            // `extsb r4,r4; stw r4,0x8a8`: the byte is stored sign-extended.
            jelly.set_target_slot(platform::read_u8(name) as i8 as i32);
            jelly.set_target_locked(true);
            return 1;
        }
    }

    jelly.set_target_locked(false);
    0
}

/// Copies the followed player's position into the three words at `out`.
///
/// # Original
/// - Ghidra: `FUN_80a8dd20` at `0x80A8DD20` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8dd20_FUN_80a8dd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `out` - writable three-word buffer.
/// * `actor` - `kurage` actor whose locked slot is `+0x8A8`.
///
/// # Side effects
/// Writes `out[0..2]` when the slot is non-negative and resolves.
///
/// # Safety
/// `out` must be a valid three-word buffer.
///
/// # Confidence
/// high - both guards and the three word copies are explicit.
pub unsafe fn jellybeam_copy_target_pos_80a8dd20(out: usize, actor: usize) {
    let jelly = DaEnJellyFish::at(actor);
    if jelly.target_slot() >= 0 {
        let target = call1(DA_PY_MNG_GET_PLAYER, jelly.target_slot() as u32) as usize;
        if target != 0 {
            platform::write_u32(out, DBaseActor::at(target).pos().x().to_bits());
            platform::write_u32(out + 4, DBaseActor::at(target).pos().y().to_bits());
            platform::write_u32(out + 8, DBaseActor::at(target).pos().z().to_bits());
        }
    }
}

/// Turns the eyes back toward the centre by one step; returns 1 once both angles have arrived.
///
/// # Original
/// - Ghidra: `FUN_80a8dd80` at `0x80A8DD80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8dd80_FUN_80a8dd80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Returns
/// `1` when both axis steps report success, `0` otherwise.
///
/// # Side effects
/// Writes `+0x8AC`/`+0x8B0` and the eye material.
///
/// # Safety
/// The eye material and the slot table must be live.
///
/// # Confidence
/// high - the two calls, their limits and the combined result test are
/// explicit.
pub unsafe fn jellybeam_step_eyes_toward_center_80a8dd80(actor: usize) -> u32 {
    let jelly = DaEnJellyFish::at(actor);
    let yaw = call3_f64_f64(
        S_LIB_CHASE,
        ro_f32(ZERO) as f64,
        ro_f32(EYE_YAW_STEP) as f64,
        (actor + DaEnJellyFish::OFFSET_EYE_YAW) as u32,
    );
    let pitch = call3_f64_f64(
        S_LIB_CHASE,
        ro_f32(ZERO) as f64,
        ro_f32(EYE_PITCH_STEP) as f64,
        (actor + DaEnJellyFish::OFFSET_EYE_PITCH) as u32,
    );
    platform::in_frame(rel(0x80A8_E0A0u32), || jellybeam_write_eye_angles_to_material_80a8e0a0(
        jelly.eye_yaw() as f64,
        jelly.eye_pitch() as f64,
        actor,
    ));
    if yaw != 0 && pitch != 0 {
        1
    } else {
        0
    }
}

/// Resets the eyes: angles and blink timer to zero and the `eye_anim` clip again.
///
/// # Original
/// - Ghidra: `FUN_80a8de20` at `0x80A8DE20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8de20_FUN_80a8de20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes the eye fields and the eye material.
///
/// # Safety
/// The eye holder and the model holder must be live.
///
/// # Confidence
/// medium - the flow is explicit, but the export prints the
/// `FUN_80a8e0a0(dVar2,dVar2)` call without its actor argument.
pub unsafe fn jellybeam_reset_eyes_80a8de20(actor: usize) {
    let jelly = DaEnJellyFish::at(actor);
    jelly.set_eye_yaw(ro_f32(ZERO));
    jelly.set_eye_pitch(ro_f32(ZERO));
    platform::in_frame(rel(0x80A8_E0A0u32), || jellybeam_write_eye_angles_to_material_80a8e0a0(
        ro_f32(ZERO) as f64,
        ro_f32(ZERO) as f64,
        actor,
    ));
    jelly.set_eye_timer(ro_f32(ZERO));
    jelly.set_eye_mode(0);

    let clip = call2(RES_FILE_GET_RES_ANM_TEX_PAT, jelly.res_file_addr(), rel(CLIP_EYE) as u32);
    let mut clip_word = GuestLocal::new(clip);
    call5(
        ANM_TEX_PAT_SET_ANM,
        jelly.eye_anim_addr(),
        jelly.model_addr(),
        clip_word.as_mut_ptr() as u32,
        0,
        4,
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(ONE) as f64,
        jelly.eye_anim_addr(),
        0,
    );
    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        ro_f32(ZERO) as f64,
        jelly.eye_anim_addr(),
        0,
    );
    call3(ANM_TEX_PAT_SET_PLAY_MODE, jelly.eye_anim_addr(), 0, 0);
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ZERO) as f64,
        jelly.model_addr(),
        jelly.eye_anim_addr(),
    );
}

/// Aims the eyes at the followed player while tracking.
/// The sideways angle is narrowed to 0.06 when the vertical one is between 0.1 and 0.2.
///
/// # Original
/// - Ghidra: `FUN_80a8def0` at `0x80A8DEF0` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8def0_FUN_80a8def0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x8AC`/`+0x8B0` and the eye material; no other field changes.
///
/// # Safety
/// The locked player and the eye material must be resolvable.
///
/// # Confidence
/// medium - the arithmetic is explicit, but the export's two GQR blocks are
/// artefacts and the first `jellybeam_copy_target_pos_80a8dd20` output is only used for its X word.
pub unsafe fn jellybeam_aim_eyes_at_target_if_mode_1_80a8def0(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let jelly = DaEnJellyFish::at(actor);
    if jelly.eye_mode() == 1 && jelly.has_target() {
        let mut first = GuestLocal::new([0u32; 3]);
        crate::platform::call2(
            crate::platform::rel(0x80A8_DD20usize),
            first.as_mut_ptr() as u32,
            actor as u32,
        );
        let mut second = GuestLocal::new([0u32; 3]);
        crate::platform::call2(
            crate::platform::rel(0x80A8_DD20usize),
            second.as_mut_ptr() as u32,
            actor as u32,
        );

        let yaw_delta =
            ((ro_f32(F0_15) * (f32::from_bits(first[0]) - pos.x())) / ro_f32(F48)) as f64;
        let pitch_delta = (((ro_f32(F0_2) as f64 * (f32::from_bits(second[1]) - pos.y()) as f64)
            as f32)
            / ro_f32(F100)) as f64;

        let mut pitch = ro_f32(F0_2) as f64;
        if pitch_delta < pitch {
            pitch = pitch_delta;
            if pitch_delta <= ro_f32(NEG_0_2) as f64 {
                pitch = ro_f32(NEG_0_2) as f64;
            }
        }

        let mut yaw = ro_f32(F0_15) as f64;
        if yaw_delta < yaw {
            yaw = yaw_delta;
            if yaw_delta <= ro_f32(NEG_0_15) as f64 {
                yaw = ro_f32(NEG_0_15) as f64;
            }
        }

        let mut out_yaw = yaw;
        if (pitch <= ro_f32(NEG_0_1) as f64 && ro_f32(NEG_0_2) as f64 <= pitch)
            || (ro_f32(F0_1) as f64 <= pitch && pitch <= ro_f32(F0_2) as f64)
        {
            out_yaw = ro_f32(NEG_0_06) as f64;
            if out_yaw < yaw {
                out_yaw = yaw;
                if ro_f32(F0_06) as f64 <= yaw {
                    out_yaw = ro_f32(F0_06) as f64;
                }
            }
        }

        call3_f64_f64(
            S_LIB_CHASE,
            out_yaw,
            ro_f32(EYE_YAW_STEP) as f64,
            (actor + DaEnJellyFish::OFFSET_EYE_YAW) as u32,
        );
        call3_f64_f64(
            S_LIB_CHASE,
            pitch,
            ro_f32(EYE_PITCH_STEP) as f64,
            (actor + DaEnJellyFish::OFFSET_EYE_PITCH) as u32,
        );
        platform::in_frame(rel(0x80A8_E0A0u32), || {
            jellybeam_write_eye_angles_to_material_80a8e0a0(
                jelly.eye_yaw() as f64,
                jelly.eye_pitch() as f64,
                actor,
            )
        });
    }
}

/// Writes the two eye angles into the `mat_kurage_eye` material's texture matrix.
///
/// # Original
/// - Ghidra: `FUN_80a8e0a0` at `0x80A8E0A0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e0a0_FUN_80a8e0a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `yaw` - first eye angle, stored at word 5.
/// * `pitch` - second eye angle, stored at word 6.
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Clears material flag `0x8` and writes two material words.
///
/// # Safety
/// The material list at `+0x548`, its vtable and the material name must be
/// live.
///
/// # Confidence
/// medium - all three material helpers are outside this REL and their exact
/// record layout is inferred from the two writes.
pub unsafe fn jellybeam_write_eye_angles_to_material_80a8e0a0(yaw: f64, pitch: f64, actor: usize) {
    let jelly = DaEnJellyFish::at(actor);
    let mut material_word = GuestLocal::new(call1(BMDL_GET_RES_MDL, jelly.model_addr()));
    let mut tag = GuestLocal::new([VT_802F8FF0 as u32]);
    let mut found = false;
    let holder = jelly.model_scn_obj() as usize;
    if holder != 0 {
        let holder_vtable = platform::read_u32(holder) as usize;
        if call2(
            platform::read_u32(holder_vtable + 8) as usize,
            holder as u32,
            tag.as_mut_ptr() as u32,
        ) != 0
        {
            found = true;
        }
    }
    let target = if found { holder } else { 0 };

    let material = call2(
        RES_MDL_GET_RES_MAT_8023B760,
        material_word.as_mut_ptr() as u32,
        rel(MATERIAL_EYE) as u32,
    ) as usize;
    let mut record = GuestLocal::new([0u32; 17]);
    call3(
        COPIED_MAT_ACCESS_CT,
        record.as_mut_ptr() as u32,
        target as u32,
        platform::read_u32(material + 0xC),
    );
    let out = call2(COPIED_MAT_ACCESS_GET_RES_TEX_SRT, record.as_mut_ptr() as u32, 0) as usize;
    platform::write_u32(out, platform::read_u32(out) & 0xFFFF_FFF7);
    write_f32(out + 20, yaw as f32);
    write_f32(out + 24, pitch as f32);
}

/// Blinking: counts `eye_timer` down and, once the eye clip has finished, draws the next pause.
///
/// # Original
/// - Ghidra: `FUN_80a8e190` at `0x80A8E190` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e190_FUN_80a8e190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// May write `+0x618` and the eye animation holder.
///
/// # Safety
/// The eye holder must be live.
///
/// # Confidence
/// medium - the branches are explicit; one `double` argument is missing from
/// the export.
pub unsafe fn jellybeam_tick_eye_anim_timer_if_mode_0_80a8e190(actor: usize) {
    let jelly = DaEnJellyFish::at(actor);
    if jelly.eye_mode() != 0 {
        return;
    }
    if jelly.eye_timer() < ro_f32(ONE) {
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(ONE) as f64,
            jelly.eye_anim_addr(),
            0,
        );
        if call3_f64(
            ANM_TEX_PAT_CHECK_FRAME,
            ro_f32(ZERO) as f64,
            jelly.eye_anim_addr(),
            0,
        ) != 0
        {
            let interval = call1_f64_ret_f32(D_GAME_COM_RND_F, ro_f32(F150) as f64);
            jelly.set_eye_timer(interval);
        }
    } else {
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(ZERO) as f64,
            jelly.eye_anim_addr(),
            0,
        );
        jelly.set_eye_timer(jelly.eye_timer() - ro_f32(ONE));
    }
}

/// Ramps `glow_value` down from 70 to 50 in steps of 2 after it has been up, once per call while
/// enabled.
///
/// # Original
/// - Ghidra: `FUN_80a8e240` at `0x80A8E240` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e240_FUN_80a8e240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x878`, `+0x87C` and, at the bottom, `+0x89E`.
///
/// # Safety
/// The three words must be writable.
///
/// # Confidence
/// high - both ramps and all three limits are explicit.
pub unsafe fn jellybeam_ramp_glow_value_if_enabled_80a8e240(actor: usize) {
    let jelly = DaEnJellyFish::at(actor);
    if !jelly.glow_enabled() {
        return;
    }
    if jelly.glow_falling() {
        let next = jelly.glow_value() + ro_f32(TWO);
        jelly.set_glow_value(next);
        if next < ro_f32(F70) {
            return;
        }
        jelly.set_glow_value(ro_f32(F70));
        jelly.set_glow_falling(false);
        return;
    }
    let next = jelly.glow_value() - ro_f32(TWO);
    jelly.set_glow_value(next);
    if ro_f32(GLOW_MIN) < next {
        return;
    }
    jelly.set_glow_value(ro_f32(GLOW_MIN));
    jelly.set_glow_falling(true);
    jelly.set_glow_enabled(false);
}

/// State callback: `0x8015F800(state, 0)` plus an optional
/// `0x802B9280(state)` when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80a8e810` at `0x80A8E810` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e810_FUN_80a8e810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object or null.
/// * `mode` - selector; values above zero run the second callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// The two engine callbacks.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - the body is identical to [`delete_ivy_state_80a8b8d0`].
pub unsafe fn s_f_state_virtual_id_da_en_jelly_fish_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second copy of the same state callback.
///
/// # Original
/// - Ghidra: `FUN_80a8e870` at `0x80A8E870` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e870_FUN_80a8e870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object or null.
/// * `mode` - selector; values above zero run the second callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// The two engine callbacks.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - byte-for-byte the same body as [`s_f_state_virtual_id_da_en_jelly_fish_destruct`].
pub unsafe fn jellybeam_destroy_state_id_and_free_if_requested_80a8e870(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Constant producer, returns `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80a8e8d0` at `0x80A8E8D0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e8d0_FUN_80a8e8d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80358004`. // unknown: the object behind it is outside this
/// REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `li`/`blr` body.
pub unsafe fn return_data_80358004_80a8e8d0() -> u32 {
    0x8035_8004
}

/// Constant producer, returns `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80a8e8e0` at `0x80A8E8E0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e8e0_FUN_80a8e8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`. // unknown: the object behind it is outside this
/// REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `li`/`blr` body.
pub unsafe fn return_data_80357bf4_80a8e8e0() -> u32 {
    0x8035_7BF4
}

/// Walks up to five `+0x30` owner links and returns the first node whose
/// parent satisfies the virtual `+0xC` query.
///
/// Each test asks the *parent* (`node + 0x30`) through its vtable slot `+0xC`
/// and returns the current node when the answer is non-zero. After five
/// failed tests the function recurses on the next parent.
///
/// # Original
/// - Ghidra: `FUN_80a8e9d0` at `0x80A8E9D0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e9d0_FUN_80a8e9d0.c`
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
pub unsafe fn jellybeam_find_chain_node_with_passing_child_80a8e9d0(node: usize) -> usize {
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
        current = parent;
    }
    platform::in_frame(rel(0x80A8_E9D0u32), || jellybeam_find_chain_node_with_passing_child_80a8e9d0(current))
}

/// Compares the class name after the last `:` with the requested suffix.
///
/// `0x802E1C40` is a `strchr`-like search for `':'`; both strings advance past
/// their colon before `0x802E1AB4` (a `strcmp`-like compare) runs.
///
/// When the object's name has no colon, the original still passes
/// `result + 1`; that is preserved. // observed: the export prints
/// `iVar1 + 1` unconditionally.
///
/// # Original
/// - Ghidra: `FUN_80a8eab0` at `0x80A8EAB0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8eab0_FUN_80a8eab0.c`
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
pub unsafe fn s_f_state_id_da_en_jelly_fish_is_same_name(this: usize, name: usize) -> bool {
    let colon = call2(STRRCHR, name as u32, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };
    let own = call1(vmethod(this, 0, 0x20), this as u32) as usize;
    let own_colon = call2(STRRCHR, own as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, tail as u32) == 0
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8eb70` at `0x80A8EB70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8eb70_FUN_80a8eb70.c`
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
pub unsafe fn s_f_state_id_da_en_jelly_fish_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8eba0` at `0x80A8EBA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8eba0_FUN_80a8eba0.c`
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
pub unsafe fn s_f_state_id_da_en_jelly_fish_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Releases the three light animations after resetting their blend (part of the light block).
///
/// # Original
/// - Ghidra: `FUN_80a8bfa0` at `0x80A8BFA0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8bfa0_FUN_80a8bfa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor being torn down.
///
/// # Side effects
/// Two blend writes and three virtual releases.
///
/// # Safety
/// The three holders and their vtables must be live.
///
/// # Confidence
/// high - all five calls and the receiver of every one are explicit.
pub unsafe fn jellybeam_set_light_anim_frames_and_call_virtual_14_80a8bfa0(actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        light.blend_value() as f64,
        light.mask_anim_addr(),
        0,
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        light.blend_value() as f64,
        light.display_anim_addr(),
        0,
    );
    call1(
        vmethod(light.mask_anim_addr() as usize, 0, 0x14),
        light.mask_anim_addr(),
    );
    call1(
        vmethod(light.display_anim_addr() as usize, 0, 0x14),
        light.display_anim_addr(),
    );
    call1(
        vmethod(light.fog_anim_addr() as usize, 0, 0x14),
        light.fog_anim_addr(),
    );
}

/// Places the three light models at `mask_pos` and `fog_pos` with unit scale.
///
/// # Original
/// - Ghidra: `FUN_80a8c030` at `0x80A8C030` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c030_FUN_80a8c030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes two scratch matrices and the transforms of three holders.
///
/// # Safety
/// The three holders must be live and the matrix helpers callable.
///
/// # Confidence
/// high - every call, position word and unit scale is explicit.
pub unsafe fn jellybeam_place_light_models_80a8c030(actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    let mut position = GuestLocal::new([
        light.mask_pos().x().to_bits(),
        light.mask_pos().y().to_bits(),
        light.mask_pos().z().to_bits(),
    ]);
    call3(D_ACTOR_CHANGE_POS_ANGLE, position.as_mut_ptr() as u32, 0, 1);

    let mut first = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        first.as_mut_ptr() as u32,
    );
    let mut second = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        light.fog_pos().x() as f64,
        light.fog_pos().y() as f64,
        light.fog_pos().z() as f64,
        second.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, light.mask_model_addr(), first.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, light.display_model_addr(), first.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, light.fog_model_addr(), second.as_mut_ptr() as u32);

    let mut scale = GuestLocal::new([ro_u32(ONE); 3]);
    call2(
        SCN_LEAF_SET_SCALE,
        light.mask_model_addr(),
        scale.as_mut_ptr() as u32,
    );
    call2(
        SCN_LEAF_SET_SCALE,
        light.display_model_addr(),
        scale.as_mut_ptr() as u32,
    );
    call2(
        SCN_LEAF_SET_SCALE,
        light.fog_model_addr(),
        scale.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, light.mask_model_addr(), 0);
    call2(SCN_LEAF_CALC, light.display_model_addr(), 0);
    call2(SCN_LEAF_CALC, light.fog_model_addr(), 0);
}

/// Draws the three light models while the block is visible.
///
/// # Original
/// - Ghidra: `FUN_80a8c150` at `0x80A8C150` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c150_FUN_80a8c150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Three virtual releases when `+0x194` is non-zero.
///
/// # Safety
/// The three holders and their vtables must be live while the flag is set.
///
/// # Confidence
/// high - the guard and the three identical calls are explicit.
pub unsafe fn jellybeam_call_virtual_14_on_light_models_if_visible_80a8c150(actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    if !light.visible() {
        return;
    }
    call1(
        vmethod(light.mask_model_addr() as usize, 0, 0x14),
        light.mask_model_addr(),
    );
    call1(
        vmethod(light.display_model_addr() as usize, 0, 0x14),
        light.display_model_addr(),
    );
    call1(
        vmethod(light.fog_model_addr() as usize, 0, 0x14),
        light.fog_model_addr(),
    );
}

/// Restarts the light blend at frame 0.
///
/// # Original
/// - Ghidra: `FUN_80a8c1c0` at `0x80A8C1C0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c1c0_FUN_80a8c1c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x180` and two animation blends.
///
/// # Safety
/// Both animation holders must be live.
///
/// # Confidence
/// medium - the export prints the first blend call with only two arguments;
/// the missing `double` is the `+0x180` value stored on the line above, which
/// the second call shows explicitly.
pub unsafe fn jellybeam_reset_light_anim_frames_to_zero_80a8c1c0(actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    light.set_blend_value(ro_f32(ZERO));
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        light.blend_value() as f64,
        light.mask_anim_addr(),
        0,
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        light.blend_value() as f64,
        light.display_anim_addr(),
        0,
    );
}

/// Fades the mask light out by 40 per frame and hides the block when it reaches 0.
///
/// # Original
/// - Ghidra: `FUN_80a8c210` at `0x80A8C210` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c210_FUN_80a8c210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes the holder colour, `+0x190` and - at zero - `+0x194`.
///
/// # Safety
/// The holder at `+0x20` must be live.
///
/// # Confidence
/// high - the alpha arithmetic, the byte patch and both calls are explicit.
pub unsafe fn jellybeam_fade_mask_light_out_80a8c210(actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    let mut colour = GuestLocal::new([0u32; 1]);
    call4(
        FN_8000D500,
        colour.as_mut_ptr() as u32,
        light.mask_model_addr(),
        0,
        1,
    );

    let mut alpha = light.alpha() - 0x28;
    light.set_alpha(alpha);
    if alpha < 0 {
        light.set_alpha(0);
        light.set_visible(false);
    }

    // observed: CONCAT31 keeps the top three bytes and replaces the low byte.
    colour[0] = (colour[0] & 0xFFFF_FF00) | ((light.alpha() as u32) & 0xFF);
    call5(
        BMDL_SET_TEV_COLOR,
        light.mask_model_addr(),
        0,
        1,
        colour.as_ptr() as u32,
        0,
    );
}

/// Fades the mask light down by 20 per frame to no less than 100.
///
/// # Original
/// - Ghidra: `FUN_80a8c290` at `0x80A8C290` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c290_FUN_80a8c290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes the holder colour and `+0x190`.
///
/// # Safety
/// The holder at `+0x20` must be live.
///
/// # Confidence
/// high - the clamp and the byte patch are explicit.
pub unsafe fn jellybeam_fade_mask_light_to_floor_100_80a8c290(actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    let mut colour = GuestLocal::new([0u32; 1]);
    call4(
        FN_8000D500,
        colour.as_mut_ptr() as u32,
        light.mask_model_addr(),
        0,
        1,
    );

    let mut alpha = light.alpha() - 0x14;
    light.set_alpha(alpha);
    if alpha < 100 {
        light.set_alpha(100);
    }

    colour[0] = (colour[0] & 0xFFFF_FF00) | ((light.alpha() as u32) & 0xFF);
    call5(
        BMDL_SET_TEV_COLOR,
        light.mask_model_addr(),
        0,
        1,
        colour.as_ptr() as u32,
        0,
    );
}

/// Moves the light blend toward its target, damping the rate each frame.
/// The rate keeps a magnitude of at least 0.01.
///
/// # Original
/// - Ghidra: `FUN_80a8c310` at `0x80A8C310` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c310_FUN_80a8c310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x180`, `+0x188` and, when the target is crossed, `+0x184`.
///
/// # Safety
/// The five blend/rate words must be readable and writable.
///
/// # Confidence
/// high - every comparison and clamp is explicit; `0x80B2E788` is an 8-byte
/// `double` holding `0.01` and is read with [`read_f64`].
pub unsafe fn jellybeam_step_light_blend_toward_target_80a8c310(actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    let rate = light.blend_rate();
    if rate.is_nan() || rate <= ro_f32(ZERO) {
        let next = light.blend_value() + rate;
        light.set_blend_value(next);
        if next < light.blend_target() {
            light.set_blend_value(light.blend_target());
            return;
        }
        let scaled = rate * light.blend_damping();
        light.set_blend_rate(scaled);
        if scaled.is_nan() || scaled <= ro_f32(BLEND_RATE_FLOOR) {
            return;
        }
        light.set_blend_rate(ro_f32(BLEND_RATE_FLOOR));
        return;
    }

    let next = light.blend_value() + rate;
    light.set_blend_value(next);
    if light.blend_target() < next {
        light.set_blend_value(light.blend_target());
        return;
    }
    let scaled = rate * light.blend_damping();
    light.set_blend_rate(scaled);
    if scaled.is_nan() || read_f64(rel(BLEND_RATE_CAP_F64)) <= scaled as f64 {
        return;
    }
    light.set_blend_rate(ro_f32(BLEND_RATE_CAP));
}

/// Gives the light blend a new target, rate and damping.
///
/// # Original
/// - Ghidra: `FUN_80a8c3b0` at `0x80A8C3B0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c3b0_FUN_80a8c3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `target` - value written to `+0x184`.
/// * `rate` - value written to `+0x188`.
/// * `damping` - value written to `+0x18C`.
/// * `actor` - `kurage` actor. The three `double`s travel in `f1..f3`, so the
///   pointer arrives in `r3` after them.
///
/// # Side effects
/// Three float stores.
///
/// # Safety
/// The actor words must be writable.
///
/// # Confidence
/// high - the three stores and the argument order are explicit.
pub unsafe fn jellybeam_set_light_blend_params_80a8c3b0(target: f64, rate: f64, damping: f64, actor: usize) {
    let light = DaEnJellyFishLight::at(actor);
    light.set_blend_target(target as f32);
    light.set_blend_rate(rate as f32);
    light.set_blend_damping(damping as f32);
}

/// `create`: loads the models and clips, sets the sizes and dive depth for the spawn variant and
/// enters `StateID_Wait`.
/// The low two bits of the spawn settings choose a dive of 6, 8, 10 or 12 blocks of 16 units.
///
/// # Original
/// - Ghidra: `FUN_80a8c3c0` at `0x80A8C3C0` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c3c0_FUN_80a8c3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor being initialised.
///
/// # Returns
/// `1` (the actor-state "handled" value).
///
/// # Side effects
/// Writes the movement, timer, depth and eye blocks and performs one virtual
/// state switch; reloads the `kurage` model through [`jellybeam_load_model_and_clips_80a8c550`].
///
/// # Safety
/// The actor must be constructed (`+0x524`, `+0x540`, `+0x544` live) and its
/// class vtable at `+0x060` must be installed.
///
/// # Confidence
/// high - every store, branch and call is explicit; only the dropped receiver
/// of the first call is inferred.
pub unsafe fn da_en_jelly_fish_create(actor: usize) -> u32 {
    let pos = DBaseActor::at(actor).pos();
    let jelly = DaEnJellyFish::at(actor);
    platform::in_frame(rel(0x80A8_C550u32), || jellybeam_load_model_and_clips_80a8c550(actor));

    let one = ro_u32(ONE);
    DBaseActor::at(actor).scale().set_x(f32::from_bits(one));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(one));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(one));

    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, DBaseActor::at(actor).pos().addr) as u8;
    DActor::at(actor).set_facing(side);
    pos.set_z(ro_f32(SPAWN_Z));
    DBaseActor::at(actor).center_offset().set_x(ro_f32(ZERO));
    DBaseActor::at(actor).center_offset().set_y(ro_f32(CENTER_Y_OFFSET));
    DBaseActor::at(actor).center_offset().set_z(ro_f32(ZERO));

    call3(
        D_CC_SET,
        DActor::at(actor).cc().addr,
        actor as u32,
        rel(ZERO_PAIR) as u32,
    );
    call1(D_CC_ENTRY, DActor::at(actor).cc().addr);

    let variant = FBase::at(actor).params() & 3;
    DActor::at(actor).visible_offset().set_x(ro_f32(ZERO));
    DActor::at(actor).visible_offset().set_y(ro_f32(SIZE_OFFSET_Y));
    DActor::at(actor).visible_size().set_x(ro_f32(F200));
    DActor::at(actor).visible_size().set_y(ro_f32(F500));

    jelly.home_pos().set_x(pos.x());
    jelly.home_pos().set_y(pos.y());
    jelly.home_pos().set_z(pos.z());

    // observed: variants 0..3 select depth counts 6/8/10/12. The value is
    // converted with the 2^52+2^31 bias idiom and then scaled by `16.0`.
    let steps: u32 = match variant {
        0 => 6,
        1 => 8,
        2 => 10,
        3 => 12,
        // unknown: unreachable because the value is masked with 3; the export
        // keeps the same fallback as variant 0.
        _ => 6,
    };
    let biased = f64::from_bits(0x4330_0000_0000_0000 | ((steps ^ 0x8000_0000) as u64));
    let depth = biased - read_f64(rel(INT_TO_F64_BIAS));

    jelly.set_glow_value(ro_f32(GLOW_MIN));
    jelly.set_glow_enabled(false);
    jelly.set_eye_mode(2);
    jelly.set_dive_depth(ro_f32(DIVE_DEPTH_UNIT) * depth as f32);

    let seed = call1(D_GAME_COM_GET_RANDOM, 200);
    jelly.set_unk_8bc(seed);
    jelly.set_unk_8c0(true);
    jelly.set_unk_8c4(ro_f32(F15));

    change_actor_state(actor, STATE_WAIT);
    1
}

/// Loads `g3d/kurage.brres`, binds the model, its clips and the light block.
///
/// # Original
/// - Ghidra: `FUN_80a8c550` at `0x80A8C550` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c550_FUN_80a8c550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor whose model holder is `+0x524`.
///
/// # Side effects
/// Allocates a BRRES resource and two animation records, writes
/// `+0x540..+0x620`, and calls the deferred constructor and two virtual slots.
///
/// # Safety
/// The actor and its `+0x524` holder must be constructible; the `0x80A8BD20`
/// callee is not translated and must exist in the mapped image.
///
/// # Confidence
/// high - every call, clip name, index and store is explicit; the two pair
/// pointers mirror the export's stack slots.
pub unsafe fn jellybeam_load_model_and_clips_80a8c550(actor: usize) {
    let jelly = DaEnJellyFish::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        jelly.allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        rel(MODEL_NAME) as u32, // "kurage"
        rel(PATH_ARCHIVE) as u32, // "g3d/kurage.brres"
    );
    platform::write_u32(jelly.res_file_addr() as usize, resource);

    let model = call2(RES_FILE_GET_RES_MDL, jelly.res_file_addr(), rel(MODEL_NAME) as u32);
    let mut model_word = GuestLocal::new(model);
    call6(
        MDL_CREATE,
        jelly.model_addr(),
        model_word.as_mut_ptr() as u32,
        jelly.allocator_addr(),
        0x27,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, jelly.model_addr());

    let wait_clip = call2(RES_FILE_GET_RES_ANM_CHR, jelly.res_file_addr(), rel(CLIP_WAIT) as u32);
    let mut model_pair = GuestLocal::new(model);
    let mut wait_pair = GuestLocal::new(wait_clip);
    call5(
        ANM_CHR_CREATE,
        jelly.body_anim_addr(),
        model_pair.as_mut_ptr() as u32,
        wait_pair.as_mut_ptr() as u32,
        jelly.allocator_addr(),
        0,
    );

    let eye_clip = call2(RES_FILE_GET_RES_ANM_TEX_PAT, jelly.res_file_addr(), rel(CLIP_EYE) as u32);
    jelly.set_eye_anim_res(eye_clip);
    let mut eye_model = GuestLocal::new(model);
    let mut eye_pair = GuestLocal::new(eye_clip);
    call6(
        ANM_TEX_PAT_CREATE,
        jelly.eye_anim_addr(),
        eye_model.as_mut_ptr() as u32,
        eye_pair.as_mut_ptr() as u32,
        jelly.allocator_addr(),
        0,
        1,
    );
    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        ro_f32(ZERO) as f64,
        jelly.eye_anim_addr(),
        0,
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(ZERO) as f64,
        jelly.eye_anim_addr(),
        0,
    );
    call3(ANM_TEX_PAT_SET_PLAY_MODE, jelly.eye_anim_addr(), 0, 0);
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ZERO) as f64,
        jelly.model_addr(),
        jelly.eye_anim_addr(),
    );
    jelly.set_eye_timer(ro_f32(ZERO));

    let second_clip = call2(RES_FILE_GET_RES_ANM_TEX_SRT, jelly.res_file_addr(), rel(MODEL_NAME) as u32);
    jelly.set_body_texture_res(second_clip);
    let mut second_model = GuestLocal::new(model);
    let mut second_pair = GuestLocal::new(second_clip);
    call6(
        ANM_TEX_SRT_CREATE,
        jelly.body_texture_anim_addr(),
        second_model.as_mut_ptr() as u32,
        second_pair.as_mut_ptr() as u32,
        jelly.allocator_addr(),
        0,
        1,
    );
    let mut second_word = GuestLocal::new(jelly.body_texture_res());
    call5(
        ANM_TEX_SRT_SET_ANM,
        jelly.body_texture_anim_addr(),
        jelly.model_addr(),
        second_word.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ONE) as f64,
        jelly.model_addr(),
        jelly.body_texture_anim_addr(),
    );

    let bgm_clip = call2(RES_FILE_GET_RES_ANM_CLR, jelly.res_file_addr(), rel(CLIP_BGM) as u32);
    let mut bgm_model = GuestLocal::new(model);
    let mut bgm_pair = GuestLocal::new(bgm_clip);
    call6(
        ANM_MAT_CLR_CREATE,
        jelly.bgm_anim_addr(),
        bgm_model.as_mut_ptr() as u32,
        bgm_pair.as_mut_ptr() as u32,
        jelly.allocator_addr(),
        0,
        1,
    );

    call2(
        vmethod(jelly.model_addr() as usize, 0, 0x18),
        jelly.model_addr(),
        jelly.bgm_anim_addr(),
    );
    let mut bgm_word = GuestLocal::new(bgm_clip);
    call5(
        ANM_MAT_CLR_SET_ANM,
        jelly.bgm_anim_addr(),
        jelly.model_addr(),
        bgm_word.as_mut_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        ANM_MAT_CLR_SET_RATE,
        ro_f32(ZERO) as f64,
        jelly.bgm_anim_addr(),
        0,
    );
    call3_f64(
        ANM_MAT_CLR_SET_FRAME,
        ro_f32(ZERO) as f64,
        jelly.bgm_anim_addr(),
        0,
    );

    call2(rel(FN_80A8BD20), jelly.light().addr, jelly.allocator_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, jelly.allocator_addr());

    let ring_vtable = platform::read_u32(jelly.unk_85c_addr() as usize) as usize;
    call3(
        platform::read_u32(ring_vtable + 8) as usize,
        jelly.unk_85c_addr(),
        jelly.unk_840_addr(),
        2,
    );
    call1(M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, jelly.unk_840_addr());
}

/// Releases the model, the light block and the ring holder; returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a8ca50` at `0x80A8CA50` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ca50_FUN_80a8ca50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor being disposed.
///
/// # Returns
/// `1` (the actor-state "handled" value).
///
/// # Side effects
/// Two virtual releases and the wave-26 blend-block release.
///
/// # Safety
/// Both holders and their vtables must be live.
///
/// # Confidence
/// high - the two vtable slots and the release call are explicit.
pub unsafe fn jellybeam_call_virtual_14_on_model_and_light_models_80a8ca50(actor: usize) -> u32 {
    let jelly = DaEnJellyFish::at(actor);
    call1(
        vmethod(jelly.model_addr() as usize, 0, 0x14),
        jelly.model_addr(),
    );
    platform::in_frame(rel(0x80A8_C150u32), || jellybeam_call_virtual_14_on_light_models_if_visible_80a8c150(jelly.light().addr as usize));
    call1(
        vmethod(jelly.unk_85c_addr() as usize, 0, 0x10),
        jelly.unk_85c_addr(),
    );
    1
}

// --- 134b.1 `0x80A8BD20` `kurage` constructor -------------------------------

/// Builds the light block: the three `kurage_light_*` models and their animations, fully opaque and
/// visible.
///
/// # Original
/// - Ghidra: `FUN_80a8bd20` at `0x80A8BD20` (640 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8bd20_FUN_80a8bd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `kurage` actor; `+0x1C` resource holder, `+0x20`/`+0x60`/
///   `+0xA0` the three model holders, `+0xE4`/`+0x110`/`+0x13C` blend blocks.
/// - `parent`: owner word forwarded to every holder constructor.
///
/// # Side effects
/// Loads a BRRES archive, builds three model holders and three animation
/// blocks, then writes `+0xE0`, `+0x190 = 0xFF` and `+0x194 = 1`.
///
/// # Safety
/// `actor` must be live through `+0x194`; the archive manager word at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - every model name, holder size, blend call and store is literal; the
/// only indirect call targets a holder created two statements earlier.
pub unsafe fn jellybeam_build_light_block_80a8bd20(actor: usize, parent: u32) {
    let light = DaEnJellyFishLight::at(actor);
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        rel(MODEL_NAME) as u32,
        rel(PATH_ARCHIVE) as u32,
    );
    platform::write_u32(light.res_file_addr() as usize, resource);

    let mut mask = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, light.res_file_addr(), rel(MODEL_LIGHT_MASK) as u32));
    call6(
        MDL_CREATE,
        light.mask_model_addr(),
        (mask.as_ptr() as *const u32) as u32,
        parent,
        0x324,
        1,
        0,
    );

    let mut display = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, light.res_file_addr(), rel(MODEL_LIGHT_DISPLAY) as u32));
    call6(
        MDL_CREATE,
        light.display_model_addr(),
        (display.as_ptr() as *const u32) as u32,
        parent,
        0x224,
        1,
        0,
    );

    let mut fog = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, light.res_file_addr(), rel(MODEL_LIGHT_FOG) as u32));
    call6(
        MDL_CREATE,
        light.fog_model_addr(),
        (fog.as_ptr() as *const u32) as u32,
        parent,
        0x224,
        1,
        0,
    );

    call3(SCN_LEAF_SET_PRIORITY_DRAW, light.mask_model_addr(), 0xFFFF_FFFF, 0x88);

    let mut mask_anim = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_TEX_SRT, light.res_file_addr(), rel(MODEL_LIGHT_MASK) as u32));
    light.set_mask_anim_res(*mask_anim);
    call6(
        ANM_TEX_SRT_CREATE,
        light.mask_anim_addr(),
        (mask.as_ptr() as *const u32) as u32,
        (mask_anim.as_ptr() as *const u32) as u32,
        parent,
        0,
        1,
    );
    let mask_words = GuestLocal::new([*mask_anim]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        light.mask_anim_addr(),
        light.mask_model_addr(),
        mask_words.as_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ONE) as f64,
        light.mask_model_addr(),
        light.mask_anim_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_RATE,
        ro_f32(ZERO) as f64,
        light.mask_anim_addr(),
        0,
    );

    let mut fog_anim = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CLR, light.res_file_addr(), rel(MODEL_LIGHT_FOG) as u32));
    call6(
        ANM_MAT_CLR_CREATE,
        light.fog_anim_addr(),
        (fog.as_ptr() as *const u32) as u32,
        (fog_anim.as_ptr() as *const u32) as u32,
        parent,
        0,
        1,
    );
    let fog_words = GuestLocal::new([*fog_anim]);
    call5(
        ANM_MAT_CLR_SET_ANM,
        light.fog_anim_addr(),
        light.fog_model_addr(),
        fog_words.as_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        ANM_MAT_CLR_SET_RATE,
        ro_f32(ONE) as f64,
        light.fog_anim_addr(),
        0,
    );
    call2(
        vmethod(light.fog_model_addr() as usize, 0, 0x18),
        light.fog_model_addr(),
        light.fog_anim_addr(),
    );

    let mut display_anim = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_TEX_SRT, light.res_file_addr(), rel(CLIP_LIGHT_DISPLAY_ANG) as u32));
    call6(
        ANM_TEX_SRT_CREATE,
        light.display_anim_addr(),
        (display.as_ptr() as *const u32) as u32,
        (display_anim.as_ptr() as *const u32) as u32,
        parent,
        0,
        2,
    );
    let display_words = GuestLocal::new([*display_anim]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        light.display_anim_addr(),
        light.display_model_addr(),
        display_words.as_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        ANM_TEX_SRT_SET_RATE,
        ro_f32(ZERO) as f64,
        light.display_anim_addr(),
        0,
    );
    // observed: the noise clip is looked up and its handle is discarded.
    let _ = call2(RES_FILE_GET_RES_ANM_TEX_SRT, light.res_file_addr(), rel(CLIP_LIGHT_DISPLAY_NOI) as u32);
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ONE) as f64,
        light.display_model_addr(),
        light.display_anim_addr(),
    );

    platform::in_frame(rel(0x80A8_C1C0u32), || jellybeam_reset_light_anim_frames_to_zero_80a8c1c0(actor));
    light.set_alpha(0xFF as i32);
    light.set_visible(true);
}
