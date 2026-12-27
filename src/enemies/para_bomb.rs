//! `daEnParaBomhei_c`: the parachute of a para-bomb enemy, a dEn_c actor with a chute model and a root_parachute node.
//!
//! The chute is deployed on spawn and drops the actor with the para_drop clip (Fall state).
//! On contact it switches to ParaEnd (para_receive clip, deployed flag cleared on exit) and then to LandOn (walk clip).
//! If the attached state probe does not match Fall, retry_timer counts down and the actor returns to the base bomb's Sleep state.
//! Start at da_en_para_bomhei_c_class_init_80adc0f0 (constructor), then the Fall pair da_en_para_bomhei_initialize_state_fall/da_en_para_bomhei_execute_state_fall.
//! The chute matrix is rebuilt each frame in para_bomb_update_model_and_deployed_chute_matrix_80adc440, using the node reads of para_bomb_copy_root_parachute_pos_80adc570 and para_bomb_copy_root_parachute_mtx_80adc500.
//! The lean and sway helpers are para_bomb_step_lean_roll_yaw_80adc5f0, para_bomb_step_vertical_speed_80adc720 and para_bomb_shift_roll_history_80adc790.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnParaBomhei};
use crate::game::layouts::{MdlNode};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STR_PARA_DROP: usize = W111_PARA_DROP_CLIP;
const F_1: usize = W111_ONE;
const F_0: usize = W111_PARA_ZERO;
const F_NEG_0_4: usize = W111_PARA_DOWN;
const F_4096: usize = W111_PARA_ROLL_SPAN;
const F_14: usize = W111_PARA_ROLL_SWING;
const STATE_PARA_END: usize = W111_STATE_80B76C68;
const STR_PARA_RECEIVE: usize = W111_PARA_RECEIVE_CLIP;
const STATE_LAND_ON: usize = W111_STATE_80B76CA8;
const STR_WALK: usize = W111_PARA_WALK_CLIP;
const F_2: usize = W111_PARA_WALK_WEIGHT;
const STR_ROOT_PARACHUTE: usize = W111_PARA_ROOT;
const F_NEG_0_32: usize = W111_PARA_UP;
const F_NEG_0_04: usize = W111_PARA_DROP;
const F_NEG_0_005: usize = W111_PARA_RISE;
const STATE_FALL: usize = W111_STATE_80B76C28;
const STATE_SLEEP: usize = W111_STATE_80B6FB68;


/// Starts the drop: binds the para_drop clip to the chute model at blend weight 0 and then 1, sets
/// the fall speed to -0.4 with no sideways speed, resets the scale to 1 and clears the lean state.
///
/// # Original
/// - Ghidra: `FUN_80adc920` at `0x80ADC920` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc920_FUN_80adc920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip, writes the velocity, scale and lean words.
///
/// # Safety
/// The model at `+0x760` must be loaded and the holders bound.
///
/// # Confidence
/// high - the clip name, every constant and every store are literal.
pub unsafe fn da_en_para_bomhei_initialize_state_fall(this: usize) {
    let para = DaEnParaBomhei::at(this);
    let body = DBaseActor::at(this);
    let mut clip = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CHR,
        para.res_file_addr(),
        rel(STR_PARA_DROP) as u32,
    ));
    call4(
        ANM_CHR_SET_ANM,
        para.chute_anm_addr(),
        para.chute_model_addr(),
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        0.0,
        para.chute_model_addr(),
        para.chute_anm_addr(),
    );
    call2_f64(BANM_SET_RATE, f64::from(ro_f32(F_1)), para.chute_anm_addr());

    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_NEG_0_4));
    body.speed().set_z(ro_f32(F_0));
    para.set_scale_x(ro_f32(F_1));
    para.set_scale_y(ro_f32(F_1));
    para.set_scale_z(ro_f32(F_1));
    para.set_lean_dir(0);
    para.set_lean_delta(0x110);
    body.angle().set_y(0);
}

/// Runs one falling frame: ticks the chute animation, steps the lean and sway, updates the roll
/// history and the x position, springs the height, moves the actor and copies the yaw and sway
/// angles. It switches to ParaEnd when the body touches the ground.
///
/// # Original
/// - Ghidra: `FUN_80adca00` at `0x80ADCA00` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adca00_FUN_80adca00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Ticks the holder, rewrites `+0xAC`/`+0xEC`, copies two angles and may change
/// state.
///
/// # Safety
/// The holder at `+0x764` and the physics body at `+0x1EC` must be live.
///
/// # Confidence
/// medium - every store and the ground probe are literal; the `f64` argument of
/// [`para_bomb_step_vertical_speed_80adc720`] is the `+0xAC` value left in `f1` by the store above it, as
/// the export prints the call without an argument.
pub unsafe fn da_en_para_bomhei_execute_state_fall(this: usize) {
    let para = DaEnParaBomhei::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(para.chute_model_addr() as usize, 0, 0x1C),
        para.chute_model_addr(),
    );

    platform::in_frame(rel(0x80AD_C5F0u32), || para_bomb_step_lean_roll_yaw_80adc5f0(this));
    para_bomb_shift_roll_history_80adc790(this, body.angle().z() as u16);

    let roll = f64::from(body.angle().z());
    let ratio = (roll as f32) / ro_f32(F_4096);
    let x = para.base_x()
        + ro_f32(F_14) * ratio;
    body.pos().set_x(x);

    // observed: `f1` still holds the `fdivs` ratio, not the new x.
    para_bomb_step_vertical_speed_80adc720(f64::from(ratio), this);

    call1(D_EN_POS_MOVE, this as u32);
    para.set_yaw_copy(body.angle().y() as u16);
    para.set_sway_copy((para.sway() >> 2).wrapping_neg() as u16);
    call3_f64(DO_STUFF_AND_MARK_DEAD, f64::from(ro_f32(F_1)), this as u32, body.pos().addr);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        w111_switch_state(this, rel(STATE_PARA_END));
    }
}

/// Starts the ParaEnd state: plays the para_receive clip once, clears speed and angles, and sets
/// the deployed flag.
///
/// # Original
/// - Ghidra: `FUN_80adcb00` at `0x80ADCB00` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adcb00_FUN_80adcb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip and clears the velocity, angle and lean words.
///
/// # Safety
/// The model at `+0x760` must be loaded.
///
/// # Confidence
/// high - the clip name, the flag and every store are literal.
pub unsafe fn da_en_para_bomhei_initialize_state_para_end(this: usize) {
    let para = DaEnParaBomhei::at(this);
    let body = DBaseActor::at(this);
    let mut clip = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CHR,
        para.res_file_addr(),
        rel(STR_PARA_RECEIVE) as u32,
    ));
    call4(
        ANM_CHR_SET_ANM,
        para.chute_anm_addr(),
        para.chute_model_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        0.0,
        para.chute_model_addr(),
        para.chute_anm_addr(),
    );
    call2_f64(BANM_SET_RATE, f64::from(ro_f32(F_1)), para.chute_anm_addr());

    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_0));
    body.speed().set_z(ro_f32(F_0));
    body.angle().set_y(0);
    body.angle().set_z(0);
    para.set_yaw_copy(0);
    para.set_sway_copy(0);
    para.set_deployed(1);
}

/// Runs one ParaEnd frame: ticks the chute animation, updates speed and ground contact, stops
/// vertical speed on contact, and switches to LandOn when the receive clip has finished.
///
/// # Original
/// - Ghidra: `FUN_80adcbc0` at `0x80ADCBC0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adcbc0_FUN_80adcbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// May clear `+0xEC`, writes the position and may change state.
///
/// # Safety
/// The holders and the physics body must be live.
///
/// # Confidence
/// high - the four calls, the `+0xEC` store and both branches are literal.
pub unsafe fn da_en_para_bomhei_execute_state_para_end(this: usize) {
    let para = DaEnParaBomhei::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(para.chute_model_addr() as usize, 0, 0x1C),
        para.chute_model_addr(),
    );

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);

    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    call3_f64(DO_STUFF_AND_MARK_DEAD, f64::from(ro_f32(F_1)), this as u32, body.pos().addr);

    if call1(FANM_IS_STOP, para.chute_anm_addr()) != 0 {
        para.set_deployed(0);
        w111_switch_state(this, rel(STATE_LAND_ON));
    }
}

/// Starts the LandOn state: plays the walk clip on the root model at blend weight 2, clears the
/// deployed flag, sets the facing from the side query, and clears the angle and speed.
///
/// # Original
/// - Ghidra: `FUN_80adcc80` at `0x80ADCC80` (176 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80adcc80_FUN_80adcc80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip, writes `+0x7DC`, `+0x348`, `+0x104` and the velocity block.
///
/// # Safety
/// The model at `+0x760` and the `+0x548` record must be bound.
///
/// # Confidence
/// high - the clip name, the weight and every store are literal.
pub unsafe fn da_en_para_bomhei_initialize_state_land_on(this: usize) {
    let para = DaEnParaBomhei::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let mut clip = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CHR,
        para.res_file_addr(),
        rel(STR_WALK) as u32,
    ));
    call4(
        ANM_CHR_SET_ANM,
        para.walk_anm_addr(),
        para.root_model_addr(),
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        f64::from(ro_f32(F_2)),
        para.root_model_addr(),
        para.walk_anm_addr(),
    );
    call2_f64(BANM_SET_RATE, f64::from(ro_f32(F_1)), para.walk_anm_addr());

    para.set_deployed(0);
    let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr);
    act.set_facing(side as u8);
    body.angle().set_z(0);
    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_0));
    body.speed().set_z(ro_f32(F_0));
}


/// Creates a new parachute actor: allocates it, runs the base enemy constructor, sets the vtable,
/// and builds the root and chute model and animation holders plus the effect helper.
///
/// # Original
/// - Ghidra: `FUN_80adc0f0` at `0x80ADC0F0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc0f0_FUN_80adc0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x840` bytes and initialises two five-member holder layers.
///
/// # Safety
/// The allocator, the base constructor and all eight sub-object constructors
/// must be callable.
///
/// # Confidence
/// high - the size, both vtables, both sub-object vtables and every store are
/// literal.
pub unsafe fn da_en_para_bomhei_c_class_init_80adc0f0() -> usize {
    let actor = call1(F_BASE_NW, 0x840) as usize;
    let para = DaEnParaBomhei::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W95_VT_80B3AEF8));
        call1(D_HEAP_ALLOCATOR_CT, para.heap_addr());
        para.set_unk_544(0);
        call1(MDL_CT, para.root_model_addr());
        call1(FANM_CT, para.walk_anm_addr());
        platform::write_u32(para.walk_anm_addr() as usize, rel(W95_DATA_80B330E0));
        platform::write_u32(para.clip_addr() as usize, W95_VT_803295D8);
        para.set_unk_5c4(0);
        para.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, (actor + 0x5CC) as u32);
        platform::write_u32(para.clip_addr() as usize, W95_VT_80329518);
        para.set_unk_5e8(0);
        para.set_retry_timer(0xFFFF_FFFF);
        para.set_unk_5f0(0xFFFF_FFFF);
        para.set_unk_620(3);
        call1(EFFECT_CT, para.effect_addr());
        platform::write_u32(para.effect_addr() as usize, W95_VT_80329958);
        platform::write_u32(actor + 0x74C, 0);
        platform::write_u32(actor + 0x750, 0);
        platform::write_u8(actor + 0x754, 0);
        platform::write_u8(actor + 0x755, 0);
        platform::write_u32(actor + 0x758, 0);
        platform::write_u32(actor + 0x75C, 0);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W95_VT_80B5EE08));
        platform::write_u32(para.res_file_addr() as usize, 0);
        call1(MDL_CT, para.chute_model_addr());
        call1(FANM_CT, para.chute_anm_addr());
        platform::write_u32(para.chute_anm_addr() as usize, rel(W95_DATA_80B330E0));
        para.set_deployed(1);
    }
    actor
}

/// When the chute is deployed, rebuilds the chute model matrix from the root_parachute position,
/// lowered by the lift value, and the lean and sway angles, then commits the matrix, scale and
/// calc.
///
/// # Original
/// - Ghidra: `FUN_80adc440` at `0x80ADC440` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc440_FUN_80adc440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x840`-byte parachute actor.
///
/// # Side effects
/// Writes the `+0x764` holder matrix, scale and commit flag when deployed.
///
/// # Safety
/// The holder at `+0x764` and the scratch matrices must be addressable.
///
/// # Confidence
/// high - the latch, the three angle reads and all six holder calls are literal;
/// the only unnamed part is the callee [`bomhei_update_carry_pos_and_model_matrix_80a26770`], which is translated in
/// this module.
pub unsafe fn para_bomb_update_model_and_deployed_chute_matrix_80adc440(this: usize) {
    let para = DaEnParaBomhei::at(this);
    crate::platform::call1(crate::platform::rel(0x80A2_6770usize), this as u32);
    if para.deployed() == 0 {
        return;
    }

    // observed: the original's slots: position `r1+0x14`, matrix `r1+0x20`,
    // the three angle halves `r1+0x10`, `+0xC` and `+0x8`.
    let position = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
    let position_ptr = position.as_mut_ptr() as usize;
    crate::platform::call2(
        crate::platform::rel(0x80AD_C570usize),
        position_ptr as u32,
        this as u32,
    );

    let matrix = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u8; 0x30]);
    call4_f64x3(
        PSMTX_TRANS,
        f64::from(position[0]),
        f64::from(position[1] - para.lift()),
        f64::from(position[2]),
        matrix.as_mut_ptr() as u32,
    );

    let roll = crate::platform::GuestLocal::at_frame(0x10, para.sway_copy());
    call2(
        M_MTX_ZROT_M,
        matrix.as_mut_ptr() as u32,
        (roll.as_ptr() as *const u16) as u32,
    );
    let pitch = crate::platform::GuestLocal::at_frame(0xC, para.yaw_copy());
    call2(
        M_MTX_YROT_M,
        matrix.as_mut_ptr() as u32,
        (pitch.as_ptr() as *const u16) as u32,
    );
    let yaw = crate::platform::GuestLocal::at_frame(0x8, para.unk_7e6());
    call2(
        M_MTX_XROT_M,
        matrix.as_mut_ptr() as u32,
        (yaw.as_ptr() as *const u16) as u32,
    );

    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        para.chute_model_addr(),
        matrix.as_mut_ptr() as u32,
    );
    call2(
        SCN_LEAF_SET_SCALE,
        para.chute_model_addr(),
        (this + 0x818) as u32,
    );
    call2(SCN_LEAF_CALC, para.chute_model_addr(), 0);
}

/// Copies the matrix of the root_parachute node of the root model into the caller's buffer.
///
/// # Original
/// - Ghidra: `FUN_80adc500` at `0x80ADC500` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc500_FUN_80adc500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the 12-word matrix buffer.
/// - `actor`: the parachute actor; its model record is at `+0x548`.
///
/// # Side effects
/// Writes `out`.
///
/// # Safety
/// `out` must hold at least 48 bytes and the model record must be bound.
///
/// # Confidence
/// medium - the call shape is literal, but the role of the node's `+0x0C` word
/// (node index) is inferred from `0x80168180`'s use.
pub unsafe fn para_bomb_copy_root_parachute_mtx_80adc500(out: usize, actor: usize) {
    // observed: `stw r3,0x8(r1)`: the model word sits in the original's slot.
    let model = crate::platform::GuestLocal::at_frame(0x8, call1(BMDL_GET_RES_MDL, (actor + 0x548) as u32));
    let node = call2(
        RES_MDL_GET_RES_NODE,
        ((model.as_ptr() as *const u32)) as u32,
        rel(STR_ROOT_PARACHUTE) as u32,
    ) as usize;
    let index = if node == 0 {
        0
    } else {
        MdlNode::at(node).index()
    };
    call3(BMDL_GET_NODE_WORLD_MTX, (actor + 0x548) as u32, index, out as u32);
}

/// Reads the root_parachute node position into a three-float buffer.
///
/// # Original
/// - Ghidra: `FUN_80adc570` at `0x80ADC570` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc570_FUN_80adc570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the `f32[3]` position buffer.
/// - `actor`: the parachute actor.
///
/// # Side effects
/// Writes three floats through `out`.
///
/// # Safety
/// `out` must be a writable three-float buffer.
///
/// # Confidence
/// medium - the `actor` argument is recovered from the single caller
/// [`para_bomb_update_model_and_deployed_chute_matrix_80adc440`]; the export's prototype omits it.
pub unsafe fn para_bomb_copy_root_parachute_pos_80adc570(out: usize, actor: usize) {
    // observed: `addi r3,r1,8`: the 0x34-byte scratch is the original's slot.
    let scratch = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u8; 52]);
    let scratch_ptr = scratch.as_mut_ptr() as usize;
    crate::platform::call2(
        crate::platform::rel(0x80AD_C500usize),
        scratch_ptr as u32,
        actor as u32,
    );
    call2(M_MTX_MULT_VEC_ZERO, scratch.as_mut_ptr() as u32, out as u32);
}

/// Steps the lean delta and roll toward a limit, flips the lean direction at the limit, and steps
/// the yaw toward its clamp.
///
/// # Original
/// - Ghidra: `FUN_80adc5f0` at `0x80ADC5F0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc5f0_FUN_80adc5f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Writes `+0x7E0`, `+0x7E2`, `+0x104` and `+0x102`.
///
/// # Safety
/// None beyond a live actor.
///
/// # Confidence
/// high - every constant, clamp and the direction flip are literal.
pub unsafe fn para_bomb_step_lean_roll_yaw_80adc5f0(this: usize) {
    let para = DaEnParaBomhei::at(this);
    let body = DBaseActor::at(this);
    // observed: the export reads the direction as a signed byte; it only ever
    // holds 0 or 1.
    // observed: `lbz` / `extsb` / `slwi 1`: the index is sign-extended.
    let side = (para.lean_dir() as i8 as i32) * 2;
    let limit = read_i16(rel(W111_PARA_ROLL_LIMIT).wrapping_add(side as usize));
    let delta = para.lean_delta()
        .wrapping_add(read_i16(rel(W111_PARA_ROLL_STEP).wrapping_add(side as usize)));
    para.set_lean_delta(delta);
    let bound = call1(ABS, limit as i32 as u32) as i32;
    if call1(ABS, para.lean_delta() as i32 as u32) as i32 >= bound {
        para.set_lean_delta(limit);
    }

    let roll = body.angle().z().wrapping_add(para.lean_delta());
    body.angle().set_z(roll as i16);

    let mut direction = para.lean_dir();
    let limit_reached = para.lean_limit();
    if direction == 0 {
        if limit_reached <= roll {
            direction = 1;
        }
    } else if (roll as i32) <= -(limit_reached as i32) {
        direction ^= 1;
    }
    para.set_lean_dir(direction);

    if direction == 0 {
        let yaw = body.angle().y().wrapping_add(0xC0);
        let yaw = if yaw > 0xAA9 { 0xAAA } else { yaw };
        body.angle().set_y(yaw as i16);
    } else {
        let yaw = body.angle().y().wrapping_sub(0xC0);
        let yaw = if yaw < -0xAA9 { -0xAAA } else { yaw };
        body.angle().set_y(yaw as i16);
    }
}

/// Springs the vertical offset: it falls by 0.04 per frame while the given value is within 1.0, and
/// rises by 0.005 per frame otherwise, clamped between -0.4 and -0.32.
///
/// # Original
/// - Ghidra: `FUN_80adc720` at `0x80ADC720` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc720_FUN_80adc720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `angle`: the value compared against the `1.0` band. At the only call site
///   ([`da_en_para_bomhei_execute_state_fall`]) the export prints the call without it, so it is the
///   `f64` left in `f1` by the preceding `+0xAC` store.
/// - `this`: the parachute actor.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// None beyond a live actor.
///
/// # Confidence
/// medium - the two rates, both clamps and the `1.0` band are literal; the
/// angle argument's producer is read from the calling register, not from an
/// explicit argument list.
pub unsafe fn para_bomb_step_vertical_speed_80adc720(angle: f64, this: usize) {
    let lower = ro_f32(F_NEG_0_4);
    let upper = ro_f32(F_NEG_0_32);
    let offset = DBaseActor::at(this).speed().y();

    // `bc 4,1` (not greater): NaN takes this branch too.
    if !(angle.abs() > f64::from(ro_f32(F_1))) {
        let next = offset + ro_f32(F_NEG_0_04);
        DBaseActor::at(this).speed().set_y(if next < lower { lower } else { next });
    } else {
        let next = offset - ro_f32(F_NEG_0_005);
        DBaseActor::at(this).speed().set_y(if next > upper { upper } else { next });
    }
}

/// Shifts the roll history one slot older and stores the new roll as the newest sample.
///
/// # Original
/// - Ghidra: `FUN_80adc790` at `0x80ADC790` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc790_FUN_80adc790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
/// - `value`: the newest sample (the current `+0x104` roll).
///
/// # Side effects
/// Writes the whole `+0x7EC..+0x812` ring.
///
/// # Safety
/// None beyond a live actor.
///
/// # Confidence
/// high - the export spells out all twenty stores; the loop is the same shift.
pub unsafe fn para_bomb_shift_roll_history_80adc790(this: usize, value: u16) {
    let para = DaEnParaBomhei::at(this);
    let mut addr = 0x812usize;
    while addr > 0x7EC {
        platform::write_u16(this + addr, platform::read_u16(this + addr - 2));
        addr -= 2;
    }
    platform::write_u16(para.roll_history_addr() as usize, value);
}

/// Handles the attached-state probe: if the state matches Fall it sets the two bytes to 0xFF and
/// switches to ParaEnd; otherwise it re-arms the retry countdown, restarts the clip and switches to
/// the base Sleep state.
///
/// # Original
/// - Ghidra: `FUN_80adc830` at `0x80ADC830` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc830_FUN_80adc830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Clears `+0x7DC`, may write `+0x38D`/`+0x284`/`+0x5EC`, and changes state.
///
/// # Safety
/// The class vtable and the `+0x394` sub-object must be live.
///
/// # Confidence
/// medium - the branch, both bytes, the constant `240` and both state words are
/// literal; the meaning of the probe result is not established.
pub unsafe fn para_bomb_clear_deployed_and_land_or_sleep_80adc830(this: usize) {
    let para = DaEnParaBomhei::at(this);
    let act = DActor::at(this);
    para.set_deployed(0);

    if w111_has_state(this, rel(STATE_FALL)) {
        act.set_owner_player((0xFFu8) as i8);
        act.bc().set_unk_98(0xFF);
        w111_switch_state(this, rel(STATE_LAND_ON));
    } else if (para.retry_timer() as i32) < 0 {
        para.set_retry_timer(platform::read_u32(rel(W111_PARA_RETRY)));
        call3_f64(ANM_MAT_CLR_SET_FRAME, 0.0, para.clip_addr(), 0);
        w111_switch_state(this, rel(STATE_SLEEP));
    }
}

/// Forwards a call through the first object's interface table with the second value passed as the
/// argument.
///
/// # Original
/// - Ghidra: `FUN_80add200` at `0x80ADD200` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add200_FUN_80add200.c`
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
/// medium - the body is the literal three-register shuffle and `interface_call`
/// models the hidden `r12` this-adjust pointer, exactly like [`s_f_state_id_da_en_water_paipo_execute_state`].
pub unsafe fn s_f_state_id_da_en_para_bomhei_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Same forwarding as s_f_state_id_da_en_para_bomhei_execute_state, through a different interface slot.
///
/// # Original
/// - Ghidra: `FUN_80add230` at `0x80ADD230` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add230_FUN_80add230.c`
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
/// medium - same shape and same limitation as [`s_f_state_id_da_en_para_bomhei_execute_state`].
pub unsafe fn s_f_state_id_da_en_para_bomhei_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Releases a holder if it is not null, and frees it as well when the count is positive; returns
/// the holder unchanged.
///
/// # Original
/// - Ghidra: `FUN_80add0e0` at `0x80ADD0E0` (88 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add0e0_FUN_80add0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `holder`: the holder pointer; may be null.
/// - `count`: when positive, the holder is torn down after the release.
///
/// # Returns
/// `holder`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(holder, 0)` and, for a positive `count`, `0x802B9280`.
///
/// # Safety
/// A non-null `holder` must be a live holder object.
///
/// # Confidence
/// high - the null guard, the `> 0` test and the unchanged return are literal.
pub unsafe fn s_f_state_virtual_id_da_en_para_bomhei_destruct(holder: usize, count: i32) -> usize {
    if holder != 0 {
        call2(S_STATE_ID_DT, holder as u32, 0);
        if count > 0 {
            call1(DL, holder as u32);
        }
    }
    holder
}
