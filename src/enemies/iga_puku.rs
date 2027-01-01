//! daEnIgaPuku_c: the Iga Puku water enemy (unit iga_puku; the model is g3d/fugu.brres, node "fugu"). Its file holds 28 functions.
//! States: Swim (da_en_iga_puku_execute_state_swim), Turn (da_en_iga_puku_execute_state_turn), JumpReady (da_en_iga_puku_initialize_state_jump_ready and da_en_iga_puku_execute_state_jump_ready) and Jump (da_en_iga_puku_execute_state_jump).
//! Swim moves along the water and switches to JumpReady when a player is near and the speed gate passes, or to Turn at the edge of the reference window. Turn steps the tilt and returns to Swim.
//! JumpReady waits out its timer and switches to Jump; Jump rises, dives back under band_a and returns to Swim.
//! Start at da_en_iga_puku_c_class_init (the constructor) and iga_puku_build_fugu_model_and_swim_80a82010 (the model and animation); iga_puku_emit_water_dash_and_wave_80a824c0 and iga_puku_splash_by_mode_80a826f0 make the splash effects.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl8042C1A0};
use crate::game::layouts::{ChainNode};
use crate::game::layouts::{DBaseActor};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnIgaPuku};
use crate::game::layouts::{DEn};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0_085: usize = 0x80B2_E384;
const F_2_5: usize = W108_SIDE_SPEEDS;
const F_0_5: usize = 0x80B2_E3D0;
const F_0: usize = 0x80B2_E394;
const F_112: usize = 0x80B2_E3D4;
const STATE_JUMP_READY: usize = W108_STATE_DIVE;
const STATE_TURN: usize = W108_STATE_REVERSE;
const STATE_SWIM: usize = W108_STATE_SWIM;
const F_4: usize = 0x80B2_E3E0;
const STR_JUMP: usize = W108_STR_JUMP;
const F_NEG_0_2: usize = 0x80B2_E3E4;
const F_NEG_2: usize = 0x80B2_E3E8;
const STATE_JUMP: usize = W108_STATE_RISE;
const F_4_875: usize = 0x80B2_E3EC;
const F_1_5: usize = 0x80B2_E3CC;
const F_0_95: usize = 0x80B2_E400;
const F_NEG_0_2531: usize = 0x80B2_E3FC;
const F_0_1: usize = 0x80B2_E404;
const F_6: usize = 0x80B2_E408;
const STR_SWIM: usize = W108_STR_SWIM;
const STR_FUGU: usize = W108_STR_MODEL;
const STR_G3D_FUGU_BRRES: usize = W108_STR_ARCHIVE;
const F_6500: usize = 0x80B2_E3A8;
const STR_WM_EN_CMNWATERDASH: usize = W108_STR_WATERDASH;
const STR_WM_EN_CMNWATER02: usize = W108_STR_WATER;
const F_10: usize = 0x80B2_E3AC;
const F_6016: usize = 0x80B2_E3B0;
const F_1_3: usize = 0x80B2_E3B4;
const F_1: usize = 0x80B2_E390;
const F_0_05: usize = 0x80B2_E3B8;
const F_3: usize = 0x80B2_E3A0;
const F_28: usize = 0x80B2_E3BC;
const F_0_9: usize = 0x80B2_E3C0;
const F_96: usize = 0x80B2_E380;
const F_16: usize = 0x80B2_E3C4;


/// Swim frame step. The model steps, the base updates run and the actor moves along x by the
/// elapsed-time delta; when the lift succeeds it clears lift_mode, raises the water dash and sets
/// the acceleration to 0.085. While swim_hold is zero, swim_mode zero tests the side speed gate
/// and, with a player within 112.0, starts the dive (speed y from the last frame's y change, state
/// JumpReady); swim_mode non-zero switches to Turn once the actor is outside the reference window.
///
/// # Original
/// - Ghidra: `FUN_80a82d30` at `0x80A82D30` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82d30_FUN_80a82d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0xAC`, `+0xEC`, `+0x100`, `+0x102`, `+0x11C`, `+0x5D4`; may switch
/// the state.
///
/// # Safety
/// Every holder, the participant query and the class vtable must be live.
///
/// # Confidence
/// medium - every constant and branch is literal; the per-side sign table
/// `0x8042C1A0` lives in `main.dol`, so its values are read at run time rather
/// than quoted.
pub unsafe fn da_en_iga_puku_execute_state_swim(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let speed = DBaseActor::at(this).speed();
    let puku = DaEnIgaPuku::at(this);
    invoke_slot(puku.body_mdl_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    let delta = platform::in_frame(rel(0x80A8_2880u32), || get_disp_center_x_minus_ref_time_80a82880(this)) as f32;
    pos.set_x(pos.x() + delta);

    if platform::in_frame(rel(0x80A8_28C0u32), || iga_puku_chase_rise_then_chase_y_80a828c0(this)) != 0 {
        puku.set_lift_mode(0);
        platform::in_frame(rel(0x80A8_24C0u32), || iga_puku_emit_water_dash_and_wave_80a824c0(this));
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(ro_f32(F_0_085)); // 0.085
    }

    platform::in_frame(rel(0x80A8_2A30u32), || iga_puku_steer_angle_to_velocity_80a82a30(this, 0x180));

    if puku.swim_hold() == 0 {
        if puku.swim_mode() == 0 {
            let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            let gate = read_f32(rel(F_2_5) + side * 4);
            let sign = Tbl8042C1A0::at(W108_SIDE_SIGNS).arr_0(side) as i8 as f32;
            if ro_f32(F_0_5) * gate.abs() < speed.x() * sign { // 0.5
                let mut probe = GuestLocal::new([ro_f32(F_0); 1]); // 0.0
                let participant = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, probe.as_mut_ptr() as u32);
                if participant != 0 && probe[0].abs() < ro_f32(F_112) {
                    // 112.0
                    speed.set_y(pos.y() - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y());
                    w108_switch_state(this, rel(STATE_JUMP_READY));
                }
            }
        } else if iga_puku_is_x_past_facing_edge_margin_96_80a82a90(this) != 0 {
            w108_switch_state(this, rel(STATE_TURN));
        }
    }
}

/// Turn frame step with the same prefix as the swim step (model step, base updates, x advance,
/// lift, dash, aim step of 384). It steps the tilt towards its per-side limit and returns to Swim
/// when the limit is reached.
///
/// # Original
/// - Ghidra: `FUN_80a82f20` at `0x80A82F20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82f20_FUN_80a82f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Same writes as [`da_en_iga_puku_execute_state_swim`] except the mode bytes; may switch the state.
///
/// # Safety
/// Every holder and the class vtable must be live.
///
/// # Confidence
/// high - the prefix is the literal call sequence and the tail is the single
/// tilt test.
pub unsafe fn da_en_iga_puku_execute_state_turn(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let puku = DaEnIgaPuku::at(this);
    invoke_slot(puku.body_mdl_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    let delta = platform::in_frame(rel(0x80A8_2880u32), || get_disp_center_x_minus_ref_time_80a82880(this)) as f32;
    pos.set_x(pos.x() + delta);

    if platform::in_frame(rel(0x80A8_28C0u32), || iga_puku_chase_rise_then_chase_y_80a828c0(this)) != 0 {
        puku.set_lift_mode(0);
        platform::in_frame(rel(0x80A8_24C0u32), || iga_puku_emit_water_dash_and_wave_80a824c0(this));
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(ro_f32(F_0_085)); // 0.085
    }

    platform::in_frame(rel(0x80A8_2A30u32), || iga_puku_steer_angle_to_velocity_80a82a30(this, 0x180));

    if platform::in_frame(rel(0x80A8_2C20u32), || iga_puku_step_tilt_until_limit_80a82c20(this)) {
        w108_switch_state(this, rel(STATE_SWIM));
    }
}

/// Entry of the JumpReady state. It sets jump_timer to 30 and clears clip_timer, binds the jump
/// clip with a 4.0 blend, and sets gravity to -0.2 and the fall speed limit to -2.0.
///
/// # Original
/// - Ghidra: `FUN_80a82ff0` at `0x80A82FF0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82ff0_FUN_80a82ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5C4`, `+0x5E8`, `+0x114` and `+0x118`, and rebinds a clip.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - every constant and the clip name are literal.
pub unsafe fn da_en_iga_puku_initialize_state_jump_ready(this: usize) {
    let puku = DaEnIgaPuku::at(this);
    puku.set_jump_timer(0x1E);
    puku.set_clip_timer(0);
    platform::in_frame(rel(0x80A8_2BB0u32), || iga_puku_rebind_body_clip_blend_80a82bb0(
        ro_f32(F_4) as f64, // 4.0
        this,
        rel(STR_JUMP) as u32,
        0,
    ));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(ro_f32(F_NEG_0_2)); // -0.2
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(ro_f32(F_NEG_2)); // -2.0
}

/// JumpReady frame step. While clip_timer is above zero it counts down and rebinds the jump clip on
/// the last frame. The model step and the fall and position updates run, jump_timer counts down,
/// and when it drops below one the state switches to Jump. Otherwise the fall speed limit is raised
/// to 4.875 once speed y has reached it, and the aim steps by 1024.
///
/// # Original
/// - Ghidra: `FUN_80a83080` at `0x80A83080` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83080_FUN_80a83080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5E8`, `+0x5C4`, `+0x118`, `+0x100`; may switch the state.
///
/// # Safety
/// The animation holder and the class vtable must be live.
///
/// # Confidence
/// high - every timer step, constant and switch is literal.
pub unsafe fn da_en_iga_puku_execute_state_jump_ready(this: usize) {
    let puku = DaEnIgaPuku::at(this);
    if puku.clip_timer() > 0 {
        let timer = puku.clip_timer() - 1;
        puku.set_clip_timer(timer);
        if timer == 0 {
            platform::in_frame(rel(0x80A8_2BB0u32), || iga_puku_rebind_body_clip_blend_80a82bb0(
                ro_f32(F_4) as f64, // 4.0
                this,
                rel(STR_JUMP) as u32,
                0,
            ));
        }
    }

    invoke_slot(puku.body_mdl_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    call1(D_BASE_ACTOR_CALC_FALL_SPEED, this as u32);

    let timer = puku.jump_timer() - 1;
    puku.set_jump_timer(timer);
    if timer < 1 {
        w108_switch_state(this, rel(STATE_JUMP));
    } else {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() == crate::game::layouts::DBaseActor::at(this as usize).fall_speed_limit() {
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(ro_f32(F_4_875)); // 4.875
        }
        platform::in_frame(rel(0x80A8_2A30u32), || iga_puku_steer_angle_to_velocity_80a82a30(this, 0x400));
    }
}

/// Jump frame step, which rises, then dives and lands. The aim steps by 96 while speed y is at or
/// below 1.5 and by 512 above it. With action state 1, when speed y is below zero and the actor is
/// below band_a, speed y is damped by 0.95, gravity is set to -0.253125, the fall limit is cleared
/// and the action state becomes 2. In action state 2 a speed y within 0.1 of zero ends the dive:
/// lift_mode becomes 1, speed y is cleared, swim_mode becomes 2, the swim clip is bound with a 6.0
/// blend and the state switches to Swim.
///
/// # Original
/// - Ghidra: `FUN_80a83200` at `0x80A83200` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83200_FUN_80a83200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x100`, `+0x114`, `+0x118`, `+0x360`, `+0x5D4`, `+0x5D5`;
/// rebinds a clip and may switch the state.
///
/// # Safety
/// The animation holder and the class vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the sub-state numbering is
/// inferred from the two comparisons.
pub unsafe fn da_en_iga_puku_execute_state_jump(this: usize) {
    let speed = DBaseActor::at(this).speed();
    let puku = DaEnIgaPuku::at(this);
    invoke_slot(puku.body_mdl_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    call1(D_BASE_ACTOR_CALC_FALL_SPEED, this as u32);

    if !(speed.y() > ro_f32(F_1_5)) {
        // 1.5
        platform::in_frame(rel(0x80A8_2A30u32), || iga_puku_steer_angle_to_velocity_80a82a30(this, 0x60));
    } else {
        platform::in_frame(rel(0x80A8_2A30u32), || iga_puku_steer_angle_to_velocity_80a82a30(this, 0x200));
    }

    if (crate::game::layouts::DActor::at(this as usize).action_state() as i32) == 1 {
        if speed.y() < ro_f32(F_0)
            && crate::game::layouts::DBaseActor::at(this as usize).pos().y() < puku.band_a()
        {
            let damped = speed.y() * ro_f32(F_0_95); // 0.95
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(ro_f32(F_NEG_0_2531)); // -0.253125
            speed.set_y(damped);
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(ro_f32(F_0)); // 0.0
            crate::game::layouts::DActor::at(this as usize).set_action_state(2 as u32);
        }
    } else if (crate::game::layouts::DActor::at(this as usize).action_state() as i32) == 2
        && speed.y().abs() < ro_f32(F_0_1)
    {
        // 0.1
        puku.set_lift_mode(1);
        speed.set_y(ro_f32(F_0)); // 0.0
        puku.set_swim_mode(2);
        platform::in_frame(rel(0x80A8_2BB0u32), || iga_puku_rebind_body_clip_blend_80a82bb0(
            ro_f32(F_6) as f64, // 6.0
            this,
            rel(STR_SWIM) as u32,
            0,
        ));
        w108_switch_state(this, rel(STATE_SWIM));
    }
}


/// Constructor. It allocates the actor, runs the dEn_c base constructor, stores the class vtable,
/// and constructs the heap allocator, the model, the body animation holder and the two water effect
/// emitters, clearing their payload fields and the mode bytes.
///
/// # Original
/// - Ghidra: `FUN_80a81d90` at `0x80A81D90` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81d90_FUN_80a81d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The `mr r3,r29` before the
///   epilogue is the return of the freshly allocated object.
///
/// # Returns
/// The constructed object (`r3` at the epilogue), or `0` when the allocation
/// fails.
///
/// # Side effects
/// Allocates `0x848` bytes and initialises three holders, two payload blocks
/// and eleven scalar fields.
///
/// # Safety
/// The allocator and every holder initialiser must be callable on fresh
/// memory.
///
/// # Confidence
/// high - every size, vtable, offset and store value is literal.
pub unsafe fn da_en_iga_puku_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x848) as usize;
    let puku = DaEnIgaPuku::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W108_VT_80B4DD10));

        call1(D_HEAP_ALLOCATOR_CT, puku.heap_addr());
        puku.set_res_file(0);
        call1(MDL_CT, puku.body_mdl_addr());
        call1(FANM_CT, puku.body_anm_addr());
        platform::write_u32(puku.body_anm_addr() as usize, rel(W77_VT_80B330E0));
        puku.set_lift_mode(0);
        puku.set_swim_mode(0);
        puku.set_unk_5d6(0);
        puku.set_swim_hold(0);

        call1(EFFECT_CT, (actor + 0x5F0) as u32);
        puku.set_water_fx_a(W106_VT_80329958);
        puku.set_unk_704(0);
        puku.set_unk_708(0);
        puku.set_unk_70c(0);
        puku.set_unk_70d(0);
        puku.set_unk_710(0);
        puku.set_unk_714(0);

        call1(EFFECT_CT, (actor + 0x718) as u32);
        puku.set_water_fx_b(W106_VT_80329958);
        puku.set_unk_82c(0);
        puku.set_unk_830(0);
        puku.set_unk_834(0);
        puku.set_unk_835(0);
        puku.set_unk_838(0);
        puku.set_unk_83c(0);
    }
    actor
}

/// Binds the fugu model resource and its node, creates the model with the heap, sets its soft
/// light, and creates the swim body animation on the animation holder, then closes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a82010` at `0x80A82010` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82010_FUN_80a82010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Loads assets, fills `+0x540`/`+0x544` and binds `+0x584`.
///
/// # Safety
/// The resource manager and every holder must be valid.
///
/// # Confidence
/// medium - every asset name, offset and call is literal; the role of the
/// `0x80377C48` word is not established and the node/clip pair is passed as the
/// export prints it.
pub unsafe fn iga_puku_build_fugu_model_and_swim_80a82010(this: usize) {
    let puku = DaEnIgaPuku::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        puku.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_FUGU) as u32,
        rel(STR_G3D_FUGU_BRRES) as u32,
    );
    puku.set_res_file(model);

    let node = call2(RES_FILE_GET_RES_MDL, (this + 0x540) as u32, rel(STR_FUGU) as u32);
    let mut node_slot = GuestLocal::new([node]);
    call6(
        MDL_CREATE,
        puku.body_mdl_addr(),
        node_slot.as_mut_ptr() as u32,
        puku.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, puku.body_mdl_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(STR_SWIM) as u32);
    // observed: clip at r1+8, node at r1+0xC; r4 = &node, r5 = &clip,
    // r6 = this+0x524, r7 = 0.
    let mut pair = crate::platform::GuestLocal::at_frame(8, [clip, node]);
    let at = pair.as_mut_ptr() as u32;
    call5(
        ANM_CHR_CREATE,
        puku.body_anm_addr(),
        at + 4,
        at,
        puku.heap_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, puku.heap_addr());
}

/// Collision forwarder of the actor. It asks the Enfumi check whether the pair is a special case
/// and, when it is not, passes the same three words to the base Normal_VsYoshiHitCheck.
///
/// # Original
/// - Ghidra: `FUN_80a82300` at `0x80A82300` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82300_FUN_80a82300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first`, `second`, `third` - the three words forwarded unchanged.
///
/// # Side effects
/// Possibly one collision-response call; no local writes.
///
/// # Safety
/// The three words must be valid for `0x80095C80`.
///
/// # Confidence
/// high - the guard and the forwarded call are literal.
pub unsafe fn da_en_iga_puku_normal_vs_yoshi_hit_check(first: u32, second: u32, third: u32) {
    if crate::platform::call4(D_EN_ENFUMI_CHECK, first, second, third, 1) == 0 {
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, first, second, third);
    }
}

/// Copies the world position of model node 6 into node6_pos.
///
/// # Original
/// - Ghidra: `FUN_80a82470` at `0x80A82470` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82470_FUN_80a82470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5C8..+0x5E4`, the node position reused by
/// [`iga_puku_emit_water_dash_and_wave_80a824c0`] and [`iga_puku_get_water_band_crossing_80a825f0`].
///
/// # Safety
/// The model record at `+0x544` must be live.
///
/// # Confidence
/// high - the node index, the 13-word buffer and both calls are literal.
pub unsafe fn iga_puku_copy_node6_world_pos_80a82470(this: usize) {
    let puku = DaEnIgaPuku::at(this);
    let mut matrix = GuestLocal::new([0u32; 13]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        puku.body_mdl_addr(),
        6,
        matrix.as_mut_ptr() as u32,
    );
    call2(M_MTX_MULT_VEC_ZERO, matrix.as_mut_ptr() as u32, puku.node6_pos().addr);
}

/// Raises the water dash: emits the Wm_en_cmnwaterdash effect at (node6_pos x, band_a, 6500.0) and
/// the Wm_en_cmnwater02 effect at the same point, plays sound 0x1DF at the actor position with
/// volume 10.0 times the absolute x speed, and every sixteenth global frame requests the water wave
/// at (x, band_a) with mode 27.
///
/// # Original
/// - Ghidra: `FUN_80a824c0` at `0x80A824C0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a824c0_FUN_80a824c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Two effect emissions, one sound request, one conditional stage effect.
///
/// # Safety
/// Both emitters and the sound manager must be live.
///
/// # Confidence
/// medium - every offset, name and constant is literal; the third sound
/// argument is the actor's own first word as printed, and the gate word
/// `0x8042A200` is only known to be a global.
pub unsafe fn iga_puku_emit_water_dash_and_wave_80a824c0(this: usize) {
    let puku = DaEnIgaPuku::at(this);
    let x = puku.node6_pos().x();
    let y = puku.band_a();
    let mut point = GuestLocal::at_frame(0x10, [
        x.to_bits(),
        y.to_bits(),
        ro_f32(F_6500).to_bits(), // 6500.0
    ]);

    let emitter_a = (this + 0x5F0) as u32;
    let slot_a = platform::read_u32(puku.water_fx_a() as usize + 0xA0) as usize;
    call6(
        slot_a,
        emitter_a,
        rel(STR_WM_EN_CMNWATERDASH) as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        0,
    );
    let emitter_b = (this + 0x718) as u32;
    let slot_b = platform::read_u32(puku.water_fx_b() as usize + 0xA0) as usize;
    call6(
        slot_b,
        emitter_b,
        rel(STR_WM_EN_CMNWATER02) as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        0,
    );

    let volume = (ro_f32(F_10) * crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs()) as i32; // 10.0
    let mut position = GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call6(
        W108_FN_80198870,
        platform::read_u32(0x8042_9D5C),
        0x1DF,
        platform::read_u32(this),
        position.as_mut_ptr() as u32,
        volume as i16 as u32,
        0,
    );

    if platform::read_u32(FRAME_COUNTER) & 0xF == 0 {
        call4_f64x2(
            D_BG_SET_WATER_IN_WAVE,
            x as f64,
            y as f64,
            platform::read_u32(W108_DAT_80429DD0),
            0x1B,
        );
    }
}

/// Band test of the actor against the water band. Returns 2 when the previous y was at or below
/// band_b and the actor is now above band_a, returns 1 when the actor is now below band_a and the
/// previous y was at or above band_b, and 0 otherwise. While the flag byte of the base class is
/// clear, it first returns 0 unless the owner's current state is JumpReady or Jump.
///
/// # Original
/// - Ghidra: `FUN_80a825f0` at `0x80A825F0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a825f0_FUN_80a825f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `2` below the band, `1` above it, `0` inside it or in an unrelated state.
///
/// # Side effects
/// Two state comparisons; no writes.
///
/// # Safety
/// The owner at `+0x394` and its state object must be live.
///
/// # Confidence
/// medium - the comparisons and the band are literal; the two BSS descriptors
/// are only known from the switches that install them.
pub unsafe fn iga_puku_get_water_band_crossing_80a825f0(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let puku = DaEnIgaPuku::at(this);
    let en = DEn::at(this);
    if en.unk_390_u8() == 0 {
        let state = invoke_slot(this + 0x394, 0x28) as usize;
        let slot = platform::read_u32(platform::read_u32(state) as usize + 0x14) as usize;
        // observed 0x80A82644: `bc 4,2` skips the RISE query when DIVE matched;
        // 0x80A82680 `bc 12,2` returns 0 only when RISE did not match either.
        if call2(slot, state as u32, rel(STATE_JUMP_READY) as u32) == 0 {
            let other = invoke_slot(this + 0x394, 0x28) as usize;
            let slot = platform::read_u32(platform::read_u32(other) as usize + 0x14) as usize;
            if call2(slot, other as u32, rel(STATE_JUMP) as u32) == 0 {
                return 0;
            }
        }
    }

    if crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y() <= puku.band_b()
        && puku.band_a() < pos.y()
    {
        return 2;
    }
    if pos.y() < puku.band_a()
        && puku.band_b() <= crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y()
    {
        return 1;
    }
    0
}

/// Splash selector. Emits the water-splash effect at the actor's x, band_a and 6016.0 with a 1.3
/// parameter triple. When the flag is clear, mode 1 plays sound 0x1DE and the wave effect 4, mode 2
/// plays sound 0x1DD and effect 5; when it is set, sound 0x282 plays instead. Other modes play
/// nothing.
///
/// # Original
/// - Ghidra: `FUN_80a826f0` at `0x80A826F0` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a826f0_FUN_80a826f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
/// * `mode` - `1` or `2` for the two splash kinds.
///
/// # Side effects
/// One sound entry, one sound request and one stage effect.
///
/// # Safety
/// The sound manager and the stage effect manager must be live.
///
/// # Confidence
/// medium - every id, point and constant is literal; the two callees have no
/// export row, so their roles are inferred from the argument shapes.
pub unsafe fn iga_puku_splash_by_mode_80a826f0(this: usize, mode: i32) {
    let puku = DaEnIgaPuku::at(this);
    let en = DEn::at(this);
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = puku.band_a();
    let mut point = GuestLocal::new([x, y, ro_f32(F_6016)]); // 6016.0
    let mut params = GuestLocal::new([ro_f32(F_1_3); 3]); // 1.3
    call5(
        D_EFF_ACTOR_MNG_CREATE_WATER_SPLASH_EFF,
        platform::read_u32(W108_DAT_80429EE8),
        point.as_mut_ptr() as u32,
        (crate::game::layouts::DActor::at(this as usize).layer() as u32) << 16,
        0xFFFF_FFFF,
        params.as_mut_ptr() as u32,
    );

    if en.unk_390_u8() == 0 {
        let sound = match mode {
            1 => 0x1DE,
            2 => 0x1DD,
            _ => return,
        };
        let mut position = GuestLocal::new([0u32; 2]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(0x8042_9D5C),
            sound,
            position.as_mut_ptr() as u32,
            0,
        );
        let effect = if mode == 1 { 4 } else { 5 };
        call4_f64x2(
            D_BG_SET_WATER_IN_WAVE,
            x as f64,
            y as f64,
            platform::read_u32(W108_DAT_80429DD0),
            effect,
        );
    } else {
        let mut position = GuestLocal::new([0u32; 2]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(0x8042_9D5C),
            0x282,
            position.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Returns 1 when the actor's x lies inside the reference window (left edge to left edge plus
/// width), 0 otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a82840` at `0x80A82840` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82840_FUN_80a82840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `1` inside the window, `0` outside.
///
/// # Side effects
/// None.
///
/// # Safety
/// The reference object must be live.
///
/// # Confidence
/// high - both comparisons and the window offsets are literal.
pub unsafe fn iga_puku_is_x_in_reference_window_80a82840(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let reference = platform::read_u32(W108_SCENE_REFERENCE) as usize;
    let left = read_f32(reference + 0x38);
    let right = left + read_f32(reference + 0x40);
    if left <= pos.x() && pos.x() <= right {
        1
    } else {
        0
    }
}

/// Elapsed time since ref_time, as a single-precision value.
///
/// # Original
/// - Ghidra: `FUN_80a82880` at `0x80A82880` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82880_FUN_80a82880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The current time (`0x800B30C0`) minus `+0x5DC`, rounded through `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x800B30C0` must be callable.
///
/// # Confidence
/// high - the subtraction and the `f32` rounding are literal.
pub unsafe fn get_disp_center_x_minus_ref_time_80a82880(this: usize) -> f64 {
    let puku = DaEnIgaPuku::at(this);
    let now = call0_ret_f64(D_GAME_COM_GET_DISP_CENTER_X);
    ((now - puku.ref_time() as f64) as f32) as f64
}

/// Lift step. Chases rise_scalar towards 1.0 by 0.05, then chases the actor's position y towards
/// band_a minus 3.0 with rise_scalar as the step, and returns the arrival flag of that second
/// chase.
///
/// # Original
/// - Ghidra: `FUN_80a828c0` at `0x80A828C0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a828c0_FUN_80a828c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The arrival flag of the second `0x8015F470` call.
///
/// # Side effects
/// Writes `+0x5D8` and `+0xB0`.
///
/// # Safety
/// Both slots must be valid.
///
/// # Confidence
/// medium - the two calls and the constants are literal; the return type is
/// inferred from [`da_en_iga_puku_execute_state_swim`], which tests the result.
pub unsafe fn iga_puku_chase_rise_then_chase_y_80a828c0(this: usize) -> u32 {
    let puku = DaEnIgaPuku::at(this);
    call3_f64_f64(
        S_LIB_CHASE,
        ro_f32(F_1) as f64, // 1.0
        ro_f32(F_0_05) as f64, // 0.05
        (this + 0x5D8) as u32,
    );
    call3_f64_f64(
        S_LIB_CHASE,
        (puku.band_a() - ro_f32(F_3)) as f64, // 3.0
        puku.rise_scalar() as f64,
        (this + 0xB0) as u32,
    )
}

/// Spawns an effect record at the actor position (x, y minus 28.0, z, with 0.9 scale words) on the
/// effect container and registers its callback for 60 frames. Returns the spawned object.
///
/// # Original
/// - Ghidra: `FUN_80a82920` at `0x80A82920` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82920_FUN_80a82920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The spawned object word from `0x800B8700`.
///
/// # Side effects
/// Allocates one effect record and registers its scrolling callback.
///
/// # Safety
/// The effect container at `+0x484` must be live.
///
/// # Confidence
/// medium - the block layout and the constants are literal; the packed id and
/// the two callees are named only by their call shape.
pub unsafe fn iga_puku_create_ice_28_below_pos_80a82920(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let mut block = GuestLocal::new([0u32; 15]);
    block[0] = 0x0001_1103;
    block[1] = pos.x().to_bits();
    block[2] = (pos.y() - ro_f32(F_28)).to_bits(); // 28.0
    block[3] = pos.z().to_bits();
    block[4] = ro_f32(F_0_9).to_bits(); // 0.9
    block[5] = block[4];
    block[6] = block[4];

    let spawned = call3(
        D_ICE_MNG_CREATE_ICE,
        (this + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        block.as_mut_ptr() as u32,
        rel(FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    spawned
}

/// Steers the aim angle at the current velocity: takes the angle of the horizontal speed (negated
/// speed y against absolute speed x) and steps the actor's angle towards it by the given step.
///
/// # Original
/// - Ghidra: `FUN_80a82a30` at `0x80A82A30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82a30_FUN_80a82a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
/// * `step` - the per-frame angle step in 1/65536 turns.
///
/// # Side effects
/// May write `+0x100`.
///
/// # Safety
/// Both velocity slots must be readable.
///
/// # Confidence
/// high - the two calls, the negation and the step are literal.
pub unsafe fn iga_puku_steer_angle_to_velocity_80a82a30(this: usize, step: u32) {
    let speed = DBaseActor::at(this).speed();
    let angle = call2_f64_f64(
        C_M_ATAN2S,
        -(speed.y() as f64),
        speed.x().abs() as f64,
    ) as u16 as i16;
    call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x100) as u32,
        (angle as i32) as u32,
        step,
    );
}

/// Window test by side. Facing right returns 1 when the actor is at or beyond the window's right
/// edge minus 96.0; facing left returns 1 when the actor is at or before the left edge plus 96.0;
/// otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80a82a90` at `0x80A82A90` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82a90_FUN_80a82a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `1` when the actor is outside the window, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The reference object must be live.
///
/// # Confidence
/// high - both branches and the `96.0` margin are literal.
pub unsafe fn iga_puku_is_x_past_facing_edge_margin_96_80a82a90(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let reference = platform::read_u32(W108_SCENE_REFERENCE) as usize;
    let left = read_f32(reference + 0x38);
    let right = left + read_f32(reference + 0x40);
    let margin = ro_f32(F_96); // 96.0
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        if right - margin <= pos.x() {
            return 1;
        }
    } else if pos.x() <= left + margin {
        return 1;
    }
    0
}

/// Ground probe. Probes the water test at the actor's x, starting at its y and stepping down by
/// 16.0 per try, for at most 100 tries, and returns the probe output at the first hit (or the last
/// value).
///
/// # Original
/// - Ghidra: `FUN_80a82b00` at `0x80A82B00` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82b00_FUN_80a82b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The probe output at the hit height, or the last sampled value.
///
/// # Side effects
/// Up to 100 probe calls; writes only the local output slot.
///
/// # Safety
/// The probe must accept the actor's position.
///
/// # Confidence
/// medium - the loop, the step and the limit are literal; the removed
/// unreachable blocks in the export are `GQR` conversion noise.
pub unsafe fn iga_puku_get_water_height_probing_down_80a82b00(this: usize) -> f64 {
    let pos = DBaseActor::at(this).pos();
    let x = pos.x() as f64;
    let mut y = pos.y();
    let mut out = GuestLocal::new([ro_f32(F_0); 1]); // 0.0
    let step = ro_f32(F_16); // 16.0
    let mut attempt = 0;
    loop {
        let probe_y = y as f64;
        if call4_f64x2(
            D_BC_CHECK_WATER,
            x,
            probe_y,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            out.as_mut_ptr() as u32,
        ) != 0
        {
            break;
        }
        attempt += 1;
        y = (probe_y - step as f64) as f32;
        if attempt >= 100 {
            break;
        }
    }
    out[0] as f64
}

/// Rebinds one clip on the body animation holder: looks the named clip up on the model resource,
/// applies it with the given play mode, and sets the model's blend to the given value.
///
/// # Original
/// - Ghidra: `FUN_80a82bb0` at `0x80A82BB0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82bb0_FUN_80a82bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `blend` - the `f64` blend passed to `0x80169F80`.
/// * `this` - the `fugu` actor.
/// * `name` - the clip string (`swim` or `jump`). `// inferred:` the export
///   prints the lookup `0x8023A0B0` with one argument here, but the same
///   callee takes the clip name in [`iga_puku_build_fugu_model_and_swim_80a82010`] and this parameter has no
///   other use, so it is restored as the lookup name.
/// * `mode` - the fourth argument of `0x801651F0`.
///
/// # Side effects
/// Rebinds `+0x584` and `+0x544`.
///
/// # Safety
/// The model holders must be live and `name` a NUL-terminated string.
///
/// # Confidence
/// medium - the three calls and the attach order are literal; only the dropped
/// lookup argument is inferred from the sibling call site.
pub unsafe fn iga_puku_rebind_body_clip_blend_80a82bb0(blend: f64, this: usize, name: u32, mode: u32) {
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, name);
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        mode,
    );
    call3_f64(
        MDL_SET_ANM,
        blend,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
}

/// Steps the actor's tilt angle (the y angle word) by the per-side step and returns true once the
/// absolute tilt has reached the absolute per-side limit, clamping the tilt to that limit.
///
/// # Original
/// - Ghidra: `FUN_80a82c20` at `0x80A82C20` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82c20_FUN_80a82c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `true` when the tilt has reached the limit.
///
/// # Side effects
/// Writes `+0x102`.
///
/// # Safety
/// The side byte `+0x348` must be `0` or `1`.
///
/// # Confidence
/// high - both tables, the clamp and the integer absolute value are literal.
pub unsafe fn iga_puku_step_tilt_until_limit_80a82c20(this: usize) -> bool {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(rel(W108_TILT_LIMITS) + side);
    let step = read_i16(rel(W108_TILT_STEPS) + side);
    let tilt = crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((tilt as u16) as i16);

    let bound = call1(ABS, limit as i32 as u32) as i32;
    let current = crate::game::layouts::DBaseActor::at(this).angle().y();
    let reached = call1(ABS, current as i32 as u32) as i32 >= bound;
    if reached {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((limit as u16) as i16);
    }
    reached
}

/// State-descriptor callback for the state's teardown: when given a state object, clears its record
/// and frees it when the mode is positive. Returns the state.
///
/// # Original
/// - Ghidra: `FUN_80a83a30` at `0x80A83A30` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83a30_FUN_80a83a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the state object, may be zero.
/// - `mode`: `-1` on registration, positive when the state is removed.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `mode > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be a constructed state object or zero.
///
/// # Confidence
/// high - the guard, both calls and the return are literal; the shape is the
/// same as [`state_init_or_teardown`].
pub unsafe fn s_f_state_virtual_id_da_en_iga_puku_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second state-descriptor callback, the same teardown as the first (it has an extra guard that
/// never fails).
///
/// # Original
/// - Ghidra: `FUN_80a83a90` at `0x80A83A90` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83a90_FUN_80a83a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the state object, may be zero.
/// - `mode`: `-1` on registration, positive when the state is removed.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `mode > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be a constructed state object or zero.
///
/// # Confidence
/// high - identical to [`s_f_state_virtual_id_da_en_iga_puku_destruct`] apart from the duplicated mode test.
pub unsafe fn da_en_iga_puku_create_80a83a90(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the class's descriptor word for its state table.
///
/// # Original
/// - Ghidra: `FUN_80a83af0` at `0x80A83AF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83af0_FUN_80a83af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the two `lis`/`addi` instructions are the whole body.
pub unsafe fn get_w128_dat_80a83af0() -> u32 {
    W128_DAT_80357BF4
}

/// Walks the owner chain of a state object through the owner link five times, asking each owner's
/// predicate slot, and recurses on the fifth owner when no predicate stops the walk.
///
/// # Original
/// - Ghidra: `FUN_80a83be0` at `0x80A83BE0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83be0_FUN_80a83be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the result of the
/// recursive walk.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; what the `+0xC` slot
/// means is not printed by the export.
pub unsafe fn iga_puku_find_chain_node_before_vslot_0c_hit_80a83be0(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = ChainNode::at(current).child() as usize;
        if call1(vmethod(owner, 0, 0xC), owner as u32) != 0 {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
        step += 1;
    }
    platform::in_frame(rel(0x80A8_3BE0u32), || iga_puku_find_chain_node_before_vslot_0c_hit_80a83be0(current))
}

/// Compares the object's name, after its colon suffix, with the candidate name after its colon
/// suffix. Returns true when they are equal.
///
/// # Original
/// - Ghidra: `FUN_80a83cc0` at `0x80A83CC0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83cc0_FUN_80a83cc0.c`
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
/// high - the two `strchr` calls, the `+1` adjustment and the `strcmp` are
/// literal.
pub unsafe fn s_f_state_id_da_en_iga_puku_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let own = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let colon = call2(STRRCHR, own as u32, 0x3A);

    call2(STRCMP, colon.wrapping_add(1), suffix as u32) == 0
}

/// Forwards a payload word through the object's embedded interface descriptor (the execute entry).
///
/// # Original
/// - Ghidra: `FUN_80a83d80` at `0x80A83D80` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83d80_FUN_80a83d80.c`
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
/// medium - the reshuffle is literal; the target and the words' roles are not
/// established. `interface_call` models the hidden `r12` this-adjust pointer.
pub unsafe fn s_f_state_id_da_en_iga_puku_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards a payload word through the object's embedded interface descriptor (the finalize entry).
///
/// # Original
/// - Ghidra: `FUN_80a83db0` at `0x80A83DB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83db0_FUN_80a83db0.c`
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
/// medium - identical to [`s_f_state_id_da_en_iga_puku_execute_state`].
pub unsafe fn s_f_state_id_da_en_iga_puku_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
