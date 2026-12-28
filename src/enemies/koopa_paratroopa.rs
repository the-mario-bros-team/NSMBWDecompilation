//! Koopa Paratroopa: the winged Koopa enemy, class daEnPata_c (class from the daEnPata_c::StateID strings; the Rust file calls the actor wing_pata).
//! Its four registered states are UDfly (up-down flight), LRfly (left-right flight), PataJ (dive) and PataJTurn (jump turn); register_pata_states names them.
//! The state word is 4 in UDfly, 3 in LRfly and 2 in the dive; each state's init function sets it.
//! Models: a body model with the flyA clip and skl_root_shell node, plus a wing model with the wing_pata clip, each with an animation holder.
//! Per-frame code: da_en_pata_execute_state_u_dfly (UDfly), da_en_pata_execute_state_l_rfly (LRfly), da_en_pata_execute_state_pata_j (dive) and da_en_pata_execute_state_pata_j_turn (jump turn); the speed steps are koopa_paratroopa_step_speed_x_to_side_limit_80ae22c0, koopa_paratroopa_step_speed_x_to_zero_80ae2330, koopa_paratroopa_step_speed_y_to_side_limit_80ae23a0 and koopa_paratroopa_step_speed_y_to_zero_80ae2410, and the wing swing is koopa_paratroopa_bob_height_by_sine_80ae2250.
//! Start at da_en_pata_execute_state_u_dfly and da_en_pata_execute_state_pata_j for the state logic, and at da_en_pata_c_class_init for construction.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl80B3081C};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnPata};
use crate::game::layouts::{DActorMultiState, DBaseActor, DEn, FBase, RootShellNode};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_1: usize = W89_F32_ONE;
const STR_FLY_A: usize = W89_STR_FLYA;
const STR_WING_PATA: usize = W89_STR_WING_PATA;
const F_1_2: usize = W89_SIDE_SPEED;
const F_0: usize = W89_F32_ZERO;
const STATE_PATA_JTURN: usize = W89_STATE_B;
const F_NEG_0_1406: usize = 0x80B3_0DC0;
const F_0_6875: usize = W89_SIDE_OFFSET;
const F_NEG_4: usize = 0x80B3_0DC4;
const F_8: usize = 0x80B3_0D88;
const F_3_563: usize = 0x80B3_0DA0;
const STATE_PATA_J: usize = W89_STATE_A;
const STATE_UDFLY: u32 = 0x80B7_6ED0;
const STR_DA_EN_PATA_C_STATE_ID_UDFLY: u32 = 0x80B6_02C8;
const STATE_LRFLY: u32 = 0x80B7_6F10;
const STR_DA_EN_PATA_C_STATE_ID_LRFLY: u32 = 0x80B6_02E4;
const STATE_PATA_J_2: u32 = 0x80B7_6F50;
const STR_DA_EN_PATA_C_STATE_ID_PATA_J: u32 = 0x80B6_0300;
const STATE_PATA_JTURN_2: u32 = 0x80B7_6F90;
const STR_DA_EN_PATA_C_STATE_ID_PATA_JTURN: u32 = 0x80B6_031C;
const STR_SKL_ROOT_SHELL: usize = W89_STR_SKL_ROOT_SHELL;
const F_0_01563: usize = 0x80B3_0DAC;
const F_0_003906: usize = W145_F32_80B30DA4;
const F_1_5: usize = W145_F32_80B30DA8;


/// Starts the up-down flight: binds the flyA and wing_pata clips, sets the state to 4, and sets the
/// timer and vertical speed for the spawn direction, a short timer with a spawn speed or a long
/// timer with zero vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80ae25e0` at `0x80AE25E0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae25e0_FUN_80ae25e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state `+0x77C`, side `+0xA94`, timer
///   `+0xA96`, speeds `+0xEC`/`+0x118`, phase `+0x360`.
///
/// # Side effects
/// Binds both clips and writes the state, timer and speeds.
///
/// # Safety
/// `this` must be live with both holders and the clip/model pointers bound.
///
/// # Confidence
/// medium - every store and table is literal; the role of bit 8 of `+0x4` is
/// inferred as the reversed-spawn direction.
pub unsafe fn da_en_pata_initialize_state_u_dfly(this: usize) {
    let pata = DaEnPata::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(ro_f32(F_1) as f64, this, rel(STR_FLY_A) as u32, 0));
    platform::in_frame(rel(0x80AE_2570u32), || koopa_paratroopa_set_clip_by_name_with_blend_80ae2570(
        ro_f32(F_1) as f64,
        this,
        rel(STR_WING_PATA) as u32,
        0,
    ));
    pata.set_state(4 as i32);

    let side = pata.side() as usize;
    if (fbase.params() >> 8) & 1 == 0 {
        let speed = read_f32(rel(F_1_2) + 4 * side);
        pata.set_timer(0x20);
        body.speed().set_y(speed);
        body.set_fall_speed_limit(speed);
        act.set_action_state(1);
    } else {
        let speed = read_f32(rel(F_1_2) + 4 * side);
        pata.set_timer(0x80);
        body.speed().set_y(ro_f32(F_0));
        body.set_fall_speed_limit(speed);
        act.set_action_state(1);
    }
}

/// Runs the up-down flight each frame: steps both models, releases the effect latch once the wing
/// clip has finished, and runs the phase machine. Phase 1 decelerates the vertical speed and counts
/// the timer down, phase 2 settles the vertical speed to zero and starts the wait timer for 30
/// frames, and phase 3 flips the side and returns to phase 1 with a long timer once the wait timer
/// runs out.
///
/// # Original
/// - Ghidra: `FUN_80ae26c0` at `0x80AE26C0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae26c0_FUN_80ae26c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders `+0x7FC`/`+0xA1C`/`+0x83C`, latch
///   `+0xAA4`, timer `+0xA96`, countdown `+0x500`, phase `+0x360`.
///
/// # Side effects
/// Releases the latch, steps both holders and rewrites `+0x360`/`+0xA96`/
/// `+0x500`.
///
/// # Safety
/// `this` must be live with all holders bound.
///
/// # Confidence
/// high - the three phases, the timers and the latch release are literal.
pub unsafe fn da_en_pata_execute_state_u_dfly(this: usize) {
    let pata = DaEnPata::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    invoke_slot(pata.model_addr() as usize, 0x1C);
    invoke_slot(pata.wing_model_addr() as usize, 0x1C);

    if pata.effect_latch() != 0
        && call1(FANM_IS_STOP, pata.anm_addr()) != 0
    {
        platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(ro_f32(F_1) as f64, this, rel(STR_FLY_A) as u32, 0));
        pata.set_effect_latch(0);
    }

    let phase = act.action_state();
    if phase == 1 {
        koopa_paratroopa_step_speed_y_to_side_limit_80ae23a0(this);
        call1(D_BASE_ACTOR_POS_MOVE, this as u32);
        let timer = pata.timer() - 1;
        pata.set_timer(timer as i16);
        if timer < 1 {
            act.set_action_state(2);
        }
    } else if phase == 2 {
        koopa_paratroopa_step_speed_y_to_zero_80ae2410(this);
        call1(D_BASE_ACTOR_POS_MOVE, this as u32);
        if body.speed().y() == ro_f32(F_0) {
            en.set_timer_0(0x1E);
            act.set_action_state(3);
        }
    } else if phase == 3 && (en.timer_0() as i16) == 0 {
        pata.set_timer(0x80);
        let side = pata.side() ^ 1;
        pata.set_side(side);
        act.set_action_state(1);
    }
}

/// Starts the left-right flight: binds the flyA and wing_pata clips, sets the state to 3, and
/// either sets a short timer with a spawn speed or flips the side and sets a long timer with zero
/// lateral speed. It then sets the Y angle from the per-side angle table.
///
/// # Original
/// - Ghidra: `FUN_80ae2800` at `0x80AE2800` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2800_FUN_80ae2800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state `+0x77C`, side `+0xA94`/`+0x348`,
///   timer `+0xA96`, speeds `+0xE8`/`+0xF4`, angle `+0x102`, phase `+0x360`.
///
/// # Side effects
/// Binds both clips, flips the side and writes the timer, speeds and angle.
///
/// # Safety
/// `this` must be live with both holders and the clip/model pointers bound.
///
/// # Confidence
/// medium - the tables, the flip and every store are literal; the role of bit
/// 8 of `+0x4` is inferred as the reversed-spawn direction.
pub unsafe fn da_en_pata_initialize_state_l_rfly(this: usize) {
    let pata = DaEnPata::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(ro_f32(F_1) as f64, this, rel(STR_FLY_A) as u32, 0));
    platform::in_frame(rel(0x80AE_2570u32), || koopa_paratroopa_set_clip_by_name_with_blend_80ae2570(
        ro_f32(F_1) as f64,
        this,
        rel(STR_WING_PATA) as u32,
        0,
    ));
    pata.set_state(3 as i32);

    if (fbase.params() >> 8) & 1 == 0 {
        let side = pata.side() as usize;
        let speed = read_f32(rel(F_1_2) + 4 * side);
        pata.set_timer(0x20);
        body.speed().set_x(speed);
        body.speed_target().set_x(speed);
        act.set_action_state(1);
    } else {
        let side = (pata.side() ^ 1) as usize;
        pata.set_side(side as u8);
        act.set_facing(side as u8);
        let speed = read_f32(rel(F_1_2) + 4 * side);
        pata.set_timer(0x80);
        body.speed().set_x(ro_f32(F_0));
        body.speed_target().set_x(speed);
        act.set_action_state(1);
    }
    body.speed().set_y(ro_f32(F_0));
    body.angle().set_y((Tbl80B3081C::at(rel(W89_SIDE_ANGLE)).arr_0(pata.side() as usize)) as i16);
}

/// Runs the left-right flight each frame: steps both models, swings the wing, releases the effect
/// latch once the wing clip has finished, and runs the phase machine. Phase 1 decelerates the
/// lateral speed and counts the timer down, phase 2 settles the lateral speed to zero and then
/// flips the side and enters phase 3, and phase 3 returns to phase 1 with a long timer once the
/// controller allows it.
///
/// # Original
/// - Ghidra: `FUN_80ae2910` at `0x80AE2910` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2910_FUN_80ae2910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders `+0x7FC`/`+0xA1C`/`+0x83C`, latch
///   `+0xAA4`, timer `+0xA96`, phase `+0x360`, side `+0xA94`.
///
/// # Side effects
/// Releases the latch, steps both holders, and rewrites the phase, timer and
/// side bytes.
///
/// # Safety
/// `this` must be live with all holders bound and class slot `+0x2E4`
/// callable.
///
/// # Confidence
/// medium - every call and store is literal; `0x80AE2250` is not translated
/// (it is `GQR`-scaled), so its effect on `+0xB0`/`+0xAA8` is not reproduced.
pub unsafe fn da_en_pata_execute_state_l_rfly(this: usize) {
    let pata = DaEnPata::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    invoke_slot(pata.model_addr() as usize, 0x1C);
    invoke_slot(pata.wing_model_addr() as usize, 0x1C);
    call1(rel(W89_FN_80AE2250), this as u32);

    if pata.effect_latch() != 0
        && call1(FANM_IS_STOP, pata.anm_addr()) != 0
    {
        platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(ro_f32(F_1) as f64, this, rel(STR_FLY_A) as u32, 0));
        pata.set_effect_latch(0);
    }

    let phase = act.action_state();
    if phase == 1 {
        koopa_paratroopa_step_speed_x_to_side_limit_80ae22c0(this);
        call1(D_BASE_ACTOR_POS_MOVE, this as u32);
        let timer = pata.timer() - 1;
        pata.set_timer(timer as i16);
        if timer < 1 {
            act.set_action_state(2);
        }
    } else if phase == 2 {
        koopa_paratroopa_step_speed_x_to_zero_80ae2330(this);
        call1(D_BASE_ACTOR_POS_MOVE, this as u32);
        if body.speed().x() == ro_f32(F_0) {
            act.set_action_state(3);
            let side = pata.side() ^ 1;
            pata.set_side(side);
            act.set_facing(side);
        }
    } else if phase == 3 && w89_class_slot(this, 0x2E4) != 0 {
        pata.set_timer(0x80);
        act.set_action_state(1);
    }
}

/// Starts the dive: when the controller's current record is the PataJTurn record, rebinds the flyA
/// and wing_pata clips. It then sets the state to 2, sets gravity, sets the lateral speed from the
/// per-side offset table, sets the vertical speed target to -4.0, and sets a value of 8.0 in the
/// class's control block.
///
/// # Original
/// - Ghidra: `FUN_80ae2a70` at `0x80AE2A70` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2a70_FUN_80ae2a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; controller `+0x394`, state `+0x77C`, side
///   `+0x348`, speeds `+0xE8`/`+0xF8`/`+0x114`/`+0x168`.
///
/// # Side effects
/// May rebind both clips and writes five motion fields.
///
/// # Safety
/// `this` must be live and the controller list callable.
///
/// # Confidence
/// medium - every table and store is literal; the `0x80B76F90` record is
/// identified only by address.
pub unsafe fn da_en_pata_initialize_state_pata_j(this: usize) {
    let pata = DaEnPata::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let node = controller_slot(multi.state_mgr_addr() as usize, 0x2C);
    if object_has_name(node, rel(STATE_PATA_JTURN), 0x18) != 0 {
        platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(ro_f32(F_1) as f64, this, rel(STR_FLY_A) as u32, 0));
        platform::in_frame(rel(0x80AE_2570u32), || koopa_paratroopa_set_clip_by_name_with_blend_80ae2570(
            ro_f32(F_1) as f64,
            this,
            rel(STR_WING_PATA) as u32,
            0,
        ));
    }
    pata.set_state(2 as i32);
    body.set_gravity(ro_f32(F_NEG_0_1406)); // -0.140625
    let side = act.facing() as usize;
    body.speed().set_x(read_f32(rel(F_0_6875) + 4 * side));
    body.speed_target().set_y(ro_f32(F_NEG_4)); // -4.0
    act.cc().set_unk_20(ro_f32(F_8)); // 8.0
}

/// Runs the dive step each frame: steps both models and the base physics, and plays the landing
/// smoke and sets the vertical speed to 3.5625 when the actor lands on ground. A ceiling or floor
/// hit zeroes the vertical speed. A side-wall hit either switches to the PataJTurn record and
/// releases the controller once the landing countdown is spent, or restores the previous horizontal
/// position.
///
/// # Original
/// - Ghidra: `FUN_80ae2b50` at `0x80AE2B50` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2b50_FUN_80ae2b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders, ground probe `+0x1EC`, collision
///   mask `+0x274`, height `+0xAC`, side `+0x348`, countdown `+0xA9A`.
///
/// # Side effects
/// Steps the holders and base systems, may raise the landing smoke and may
/// change state.
///
/// # Safety
/// `this` must be live with all holders, the collision record and the ground
/// probe initialised.
///
/// # Confidence
/// medium - every call, mask and store is literal; the individual base steps
/// are identified only by address, and `+0xB8` is read as the snapped height
/// from its use.
pub unsafe fn da_en_pata_execute_state_pata_j(this: usize) {
    let pata = DaEnPata::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    invoke_slot(pata.model_addr() as usize, 0x1C);
    invoke_slot(pata.wing_model_addr() as usize, 0x1C);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_1) as f64,
        this as u32,
        body.pos().addr,
    );
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        act.bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        platform::in_frame(rel(0x80AD_1010u32), || koopa_troopa_spawn_landing_smoke_80ad1010(this));
        body.speed().set_y(ro_f32(F_3_563)); // 3.5625
    }
    if pata.effect_latch() != 0
        && call1(FANM_IS_STOP, pata.anm_addr()) != 0
    {
        platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(ro_f32(F_1) as f64, this, rel(STR_FLY_A) as u32, 0));
        pata.set_effect_latch(0);
    }

    let mask = act.bc().unk_88();
    if (mask & 0x3C00_0000) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }
    if (mask & 0x15u32.checked_shl(act.facing() as u32 & 63).unwrap_or(0)) != 0 {
        if pata.landing_countdown() < 1 {
            switch_state(this, rel(STATE_PATA_JTURN));
            invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
        } else {
            body.pos().set_x(body.prev_pos().x());
        }
    }
}

/// Runs the jump-turn step each frame: steps both models and the base physics, sets the vertical
/// speed to 3.5625 on ground and zero on a ceiling or floor hit. A side-wall hit reverses the
/// facing and negates the lateral speed. Without a side-wall hit, it switches to the PataJ record
/// once the controller allows it.
///
/// # Original
/// - Ghidra: `FUN_80ae2d00` at `0x80AE2D00` (376 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2d00_FUN_80ae2d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders, ground probe `+0x1EC`, collision
///   mask `+0x274`, speeds `+0xE8`/`+0xEC`, side `+0x348`.
///
/// # Side effects
/// Steps the holders and base systems, may change state or reverse the side.
///
/// # Safety
/// `this` must be live with all holders, the collision record and the ground
/// probe initialised.
///
/// # Confidence
/// medium - every call, mask and store is literal; the individual base steps
/// are identified only by address.
pub unsafe fn da_en_pata_execute_state_pata_j_turn(this: usize) {
    let pata = DaEnPata::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    invoke_slot(pata.model_addr() as usize, 0x1C);
    invoke_slot(pata.wing_model_addr() as usize, 0x1C);

    if pata.effect_latch() != 0
        && call1(FANM_IS_STOP, pata.anm_addr()) != 0
    {
        platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(ro_f32(F_1) as f64, this, rel(STR_FLY_A) as u32, 0));
        pata.set_effect_latch(0);
    }

    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        act.bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_3_563)); // 3.5625
    }
    let mask = act.bc().unk_88();
    if (mask & 0x3C00_0000) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }
    if (mask & 0x15u32.checked_shl(act.facing() as u32 & 63).unwrap_or(0)) == 0 {
        if w89_class_slot(this, 0x2E4) != 0 {
            switch_state(this, rel(STATE_PATA_J));
            invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
        }
    } else {
        let side = act.facing() ^ 1;
        act.set_facing(side);
        body.speed().set_x(-body.speed().x());
    }
}


/// Registers the four states UDfly, LRfly, PataJ and PataJTurn, each with the shared state callback
/// and the same vtable, with their names from the state name strings.
///
/// # Original
/// - Ghidra: `FUN_80ae3080` at `0x80AE3080` (824 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3080_FUN_80ae3080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - four distinct `daEnPata_c::StateID_*` strings.
pub unsafe fn register_pata_states() {
    register_state(
        rel(0x80B7_6EC0),
        rel(STATE_UDFLY as usize),
        rel(STR_DA_EN_PATA_C_STATE_ID_UDFLY as usize), // StateID_UDfly
        rel(0x80B6_033C),
        rel(0x80B6_0238),
        rel(0x80AE_33C0),
        None,
    );
    register_state(
        rel(0x80B7_6F00),
        rel(STATE_LRFLY as usize),
        rel(STR_DA_EN_PATA_C_STATE_ID_LRFLY as usize), // StateID_LRfly
        rel(0x80B6_033C),
        rel(0x80B6_025C),
        rel(0x80AE_33C0),
        None,
    );
    register_state(
        rel(0x80B7_6F40),
        rel(STATE_PATA_J_2 as usize),
        rel(STR_DA_EN_PATA_C_STATE_ID_PATA_J as usize), // StateID_PataJ
        rel(0x80B6_033C),
        rel(0x80B6_0280),
        rel(0x80AE_33C0),
        None,
    );
    register_state(
        rel(0x80B7_6F80),
        rel(STATE_PATA_JTURN_2 as usize),
        rel(STR_DA_EN_PATA_C_STATE_ID_PATA_JTURN as usize), // StateID_PataJTurn
        rel(0x80B6_033C),
        rel(0x80B6_02A4),
        rel(0x80AE_33C0),
        None,
    );
}

/// Allocates and constructs a new Koopa Paratroopa actor: runs the base constructors, creates the
/// heap, the body model, the animation holders, the allocator and the effect, then builds the wing
/// model and its animation holder. It returns the new actor, or zero when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ae15b0` at `0x80AE15B0` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae15b0_FUN_80ae15b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory, writes the whole construction skeleton and makes one
/// virtual call on the `+0x8D8` helper.
///
/// # Safety
/// The allocator, both base constructors and the helper vtables must be
/// callable; the object is only valid while those addresses hold the code the
/// REL shipped.
///
/// # Confidence
/// high - the size, every offset and both helper vtables are literal; the
/// `-0x7FCD6764` literal in the export is the `0x8032989C` vtable.
pub unsafe fn da_en_pata_c_class_init() -> usize {
    let this = call1(F_BASE_NW, 0xAB0) as usize;
    let pata = DaEnPata::at(this);
    if this == 0 {
        return this;
    }
    call1(FN_80037EF0, this as u32);
    platform::write_u32(this + DActor::OFFSET_VPTR, rel(0x80B5_B10C));
    call1(D_HEAP_ALLOCATOR_CT, pata.heap_addr());
    pata.set_unk_7f8(0);
    call1(MDL_CT, pata.model_addr());
    call1(FANM_CT, pata.anm_addr());
    platform::write_u32(pata.anm_addr() as usize, rel(0x80B3_30E0));
    pata.set_unk_874(0);
    pata.set_unk_878(0x8032_95D8);
    pata.set_unk_87c(0);
    pata.set_unk_880(0);
    call1(M_ALLOCATOR_CT, pata.allocator_addr());
    pata.set_unk_878(0x8032_9548);
    pata.set_unk_8a0(0);
    call1(EFFECT_CT, pata.effect_addr());
    pata.set_unk_9ec(0);
    pata.set_unk_9f0(0);
    pata.set_unk_9f4(0);
    pata.set_unk_9f5(0);
    pata.set_unk_9f8(0);
    pata.set_unk_9fc(0);

    platform::write_u32(pata.effect_addr() as usize, 0x8032_989C);
    let helper_vtable = platform::read_u32(pata.effect_addr() as usize) as usize;
    let helper_init = platform::read_u32(helper_vtable + vslot::M_EF_LEVEL_ONE_EFFECT_RESET) as usize;
    call1(helper_init, pata.effect_addr());

    pata.set_unk_a10(rel(0x80B5_B440));
    pata.set_unk_a14(this as u32);
    platform::write_u32(this + DActor::OFFSET_VPTR, rel(0x80B5_FED4));
    platform::write_u32(pata.res_file_addr() as usize, 0);
    call1(MDL_CT, pata.wing_model_addr());
    call1(FANM_CT, pata.wing_anm_addr());
    platform::write_u32(pata.wing_anm_addr() as usize, rel(0x80B3_30E0));
    pata.set_unk_aa0(0);
    pata.set_effect_latch(0);
    pata.set_wing_angle(0);
    this
}

/// Draw entry of the actor: runs the base retire step, then once the state is at least 2 calls one
/// function on the wing model. It returns 1.
///
/// # Original
/// - Ghidra: `FUN_80ae19b0` at `0x80AE19B0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae19b0_FUN_80ae19b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state word `+0x77C`, holder `+0xA1C`.
///
/// # Returns
/// `1`, the value the state machine expects from a handled step.
///
/// # Side effects
/// Runs the base retire step and may release one holder.
///
/// # Safety
/// `this` must be live and the `+0xA1C` holder's slot `+0x14` callable.
///
/// # Confidence
/// medium - the guard, the release and the return are literal; the base call
/// is printed without arguments, so its receiver is inferred from the register
/// it can only still hold at that point.
pub unsafe fn da_en_pata_draw_80ae19b0(this: usize) -> u32 {
    let pata = DaEnPata::at(this);
    platform::in_frame(rel(0x80AD_0070u32), || da_en_noko_draw_80ad0070(this));
    if pata.state() > 1 {
        invoke_slot(pata.wing_model_addr() as usize, 0x14);
    }
    1
}

/// Releases the wing animation holder and the wing model by calling one function on each.
///
/// # Original
/// - Ghidra: `FUN_80ae1a00` at `0x80AE1A00` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1a00_FUN_80ae1a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders `+0xA5C` and `+0xA1C`.
///
/// # Side effects
/// Calls slot `+0x10` on `+0xA5C` and then on `+0xA1C`.
///
/// # Safety
/// Both holders must be live with a callable slot `+0x10`.
///
/// # Confidence
/// high - the two dispatches are the whole function.
pub unsafe fn invoke_slot_10_on_wing_anm_and_model_80ae1a00(this: usize) {
    let pata = DaEnPata::at(this);
    invoke_slot(pata.wing_anm_addr() as usize, 0x10);
    invoke_slot(pata.wing_model_addr() as usize, 0x10);
}

/// Updates the wing matrix each frame: runs the base matrix step and, once the state is at least 2,
/// loads the skeleton root frame into the wing model's transform, applies unit scale and calculates
/// the model.
///
/// # Original
/// - Ghidra: `FUN_80ae1a50` at `0x80AE1A50` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1a50_FUN_80ae1a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state `+0x77C`, model `+0x7FC`, holder
///   `+0xA1C`.
///
/// # Side effects
/// Rewrites the actor matrix and the `+0xA1C` holder.
///
/// # Safety
/// `this` must be live and all three matrix helpers callable.
///
/// # Confidence
/// high - the vector, the three matrix calls and the state guard are literal.
pub unsafe fn koopa_paratroopa_update_model_and_wing_if_state_above_1_80ae1a50(this: usize) {
    let pata = DaEnPata::at(this);
    platform::in_frame(rel(0x80AD_0440u32), || koopa_troopa_rebuild_model_matrix_80ad0440(this));
    if pata.state() > 1 {
        let mut scratch = GuestLocal::new([0u8; 52]);
        let scale = GuestLocal::new([ro_f32(F_1); 3]);
        platform::in_frame(rel(0x80AE_1CC0u32), || koopa_paratroopa_get_root_shell_node_world_mtx_80ae1cc0(this, scratch.as_mut_ptr() as usize));
        call2(
            SCN_LEAF_SET_LOCAL_MTX,
            pata.wing_model_addr(),
            scratch.as_mut_ptr() as u32,
        );
        call2(SCN_LEAF_SET_SCALE, pata.wing_model_addr(), scale.as_ptr() as u32);
        call2(SCN_LEAF_CALC, pata.wing_model_addr(), 0);
    }
}

/// Looks up the skeleton root shell node of the body model, takes its frame value (zero if the node
/// is missing) and fills the caller's buffer with the body model's node world matrix for that
/// frame.
///
/// # Original
/// - Ghidra: `FUN_80ae1cc0` at `0x80AE1CC0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1cc0_FUN_80ae1cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; model holder `+0x7FC`.
/// * `out` - pointer to the 12-word matrix buffer the frame is read into.
///
/// # Side effects
/// Writes `out` and refreshes the holder's cached transform.
///
/// # Safety
/// `out` must point to at least 48 writable bytes and `this` must be live.
///
/// # Confidence
/// medium - the lookup and the frame read are literal, but the `+0xC` field is
/// only established as the node frame by the shape of its use.
pub unsafe fn koopa_paratroopa_get_root_shell_node_world_mtx_80ae1cc0(this: usize, out: usize) {
    let pata = DaEnPata::at(this);
    let mut holder = GuestLocal::new([call1(BMDL_GET_RES_MDL, pata.model_addr())]);
    let node = call2(
        RES_MDL_GET_RES_NODE,
        holder.as_mut_ptr() as u32,
        rel(STR_SKL_ROOT_SHELL) as u32,
    ) as usize;
    let frame = if node == 0 {
        0
    } else {
        RootShellNode::at(node).frame()
    };
    call3(BMDL_GET_NODE_WORLD_MTX, pata.model_addr(), frame, out as u32);
}

/// Checks the controller's current record: if it is the PataJTurn record, switches the actor to the
/// PataJ state; otherwise it runs the shared turn step.
///
/// # Original
/// - Ghidra: `FUN_80ae1d30` at `0x80AE1D30` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1d30_FUN_80ae1d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; controller `+0x394`, vtable `+0x60`.
///
/// # Side effects
/// May change the actor state or its facing.
///
/// # Safety
/// The controller, both state records and the class vtable must be valid.
///
/// # Confidence
/// medium - the dispatch chain is literal; the two BSS records are named only
/// by address because the export never prints their symbols.
pub unsafe fn koopa_paratroopa_switch_to_j_if_jturn_else_turn_or_reverse_80ae1d30(this: usize) {
    let multi = DActorMultiState::at(this);
    let state = controller_slot(multi.state_mgr_addr() as usize, 0x28);
    if object_has_name(state, rel(STATE_PATA_JTURN), 0x14) != 0 {
        switch_state(this, rel(STATE_PATA_J));
    } else {
        platform::in_frame(rel(0x80AD_07D0u32), || koopa_troopa_switch_turn_to_walk_else_negate_speed_x_80ad07d0(this));
    }
}

/// Steps the lateral speed by a small amount: toward -1 when the side is set, toward +1 otherwise,
/// and clamps it at those limits.
///
/// # Original
/// - Ghidra: `FUN_80ae22c0` at `0x80AE22C0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae22c0_FUN_80ae22c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xE8`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xE8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn koopa_paratroopa_step_speed_x_to_side_limit_80ae22c0(this: usize) {
    let pata = DaEnPata::at(this);
    let body = DBaseActor::at(this);
    let step = ro_f32(F_0_01563); // 0.015625
    if pata.side() != 0 {
        let value = body.speed().x() - step;
        body.speed().set_x(value);
        if value < read_f32(rel(F_1_2) + 4) {
            body.speed().set_x(read_f32(rel(F_1_2) + 4)); // -1.0
        }
        return;
    }
    let value = body.speed().x() + step;
    body.speed().set_x(value);
    if value > ro_f32(F_1_2) {
        body.speed().set_x(ro_f32(F_1_2)); // +1.0
    }
}

/// Steps the lateral speed toward zero from either direction, clamping at zero.
///
/// # Original
/// - Ghidra: `FUN_80ae2330` at `0x80AE2330` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2330_FUN_80ae2330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xE8`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xE8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn koopa_paratroopa_step_speed_x_to_zero_80ae2330(this: usize) {
    let pata = DaEnPata::at(this);
    let body = DBaseActor::at(this);
    let step = ro_f32(F_0_01563); // 0.015625
    if pata.side() != 0 {
        let value = body.speed().x() + step;
        body.speed().set_x(value);
        if value > ro_f32(F_0) {
            body.speed().set_x(ro_f32(F_0));
        }
        return;
    }
    let value = body.speed().x() - step;
    body.speed().set_x(value);
    if value < ro_f32(F_0) {
        body.speed().set_x(ro_f32(F_0));
    }
}

/// Steps the vertical speed by a small amount: toward -1 when the side is set, toward +1 otherwise,
/// and clamps it at those limits.
///
/// # Original
/// - Ghidra: `FUN_80ae23a0` at `0x80AE23A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae23a0_FUN_80ae23a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xEC`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn koopa_paratroopa_step_speed_y_to_side_limit_80ae23a0(this: usize) {
    let pata = DaEnPata::at(this);
    let body = DBaseActor::at(this);
    let step = ro_f32(F_0_01563); // 0.015625
    if pata.side() != 0 {
        let value = body.speed().y() - step;
        body.speed().set_y(value);
        if value < read_f32(rel(F_1_2) + 4) {
            body.speed().set_y(read_f32(rel(F_1_2) + 4)); // -1.0
        }
        return;
    }
    let value = body.speed().y() + step;
    body.speed().set_y(value);
    if value > ro_f32(F_1_2) {
        body.speed().set_y(ro_f32(F_1_2)); // +1.0
    }
}

/// Steps the vertical speed toward zero from either direction, clamping at zero.
///
/// # Original
/// - Ghidra: `FUN_80ae2410` at `0x80AE2410` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2410_FUN_80ae2410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xEC`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn koopa_paratroopa_step_speed_y_to_zero_80ae2410(this: usize) {
    let pata = DaEnPata::at(this);
    let body = DBaseActor::at(this);
    let step = ro_f32(F_0_01563); // 0.015625
    if pata.side() != 0 {
        let value = body.speed().y() + step;
        body.speed().set_y(value);
        if value > ro_f32(F_0) {
            body.speed().set_y(ro_f32(F_0));
        }
        return;
    }
    let value = body.speed().y() - step;
    body.speed().set_y(value);
    if value < ro_f32(F_0) {
        body.speed().set_y(ro_f32(F_0));
    }
}

/// Binds a named clip to the wing model and its animation holder, applies the given frame, and sets
/// the play flag.
///
/// # Original
/// - Ghidra: `FUN_80ae2570` at `0x80AE2570` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2570_FUN_80ae2570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - blend frame, printed as an `undefined8` (an `f64` in `f1`).
/// * `actor` - `wing_pata` actor; model `+0xA18`, holders `+0xA1C`/`+0xA5C`.
/// * `name` - the clip-name pointer the caller passes.
/// * `flag` - loop/play flag forwarded to `0x801651F0`.
///
/// # Side effects
/// Binds the clip and applies the frame.
///
/// # Safety
/// `actor` must be live and `name` must point to a valid clip name.
///
/// # Confidence
/// medium - the export prints `0x8023A0B0` with only the holder argument, but
/// the caller passes the clip-name pointer in this slot and the lookup cannot
/// work without it, so it is forwarded; that is the one inference here.
pub unsafe fn koopa_paratroopa_set_clip_by_name_with_blend_80ae2570(frame: f64, actor: usize, name: u32, flag: u32) {
    let clip = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, (actor + 0xA18) as u32, name)]);
    call4(
        ANM_CHR_SET_ANM,
        (actor + 0xA5C) as u32,
        (actor + 0xA1C) as u32,
        clip.as_ptr() as u32,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        frame,
        (actor + 0xA1C) as u32,
        (actor + 0xA5C) as u32,
    );
}

// ===========================================================================
// 85. Wave 104: the `0x80AE0000` bucket
//     (`0x80AE33C0..0x80AE4600` and `0x80AE6D70..0x80AE8F40`)
// ===========================================================================
//
// Two blocks that the earlier passes only reached at their edges.
//
// * `0x80AE3080` (`register_pata_fly_states`, already translated) registers the
//   four `daEnPata_c::StateID_UDfly` / `_LRfly` / `_PataJ` / `_PataJTurn`
//   records. The functions here are the pieces those records use: the shared
//   per-registration callback (`0x80AE33C0`), two deleting-destructor
//   forwarders, the `0x6C8`-byte `daEnPata_c` constructor with the
//   `g3d/poltergeist.brres` binder, the two-holder placement, the shared
//   expiring contact test, the player-box test and two state steps.
// * `0x80AEA530..0x80AEA8E0` is the state-descriptor skeleton that
//   `register_puku_states` (`0x80AE9990`, already translated) names in its
//   `daEnPuku_c` records: the registration callback (its death-record twin at
//   `0x80AEA590` is byte-identical and left out), four constant
//   producers (the extra callback words of `Ice`, `EatOut`, `DieOther` and
//   `DieFall`), the `+0x30` chain walker, the `:`-suffix name predicate and two
//   deleting-destructor forwarders.
// * `0x80AE6D70..0x80AE8F40` continues `daEnPuku_c` itself: the damage-record
//   step, the effect spawner, the attack pursuit pair and the
//   `WaterMove`/`LrSwim`/`LrTurnSwim`/`LrSrcSwim`/`EscapeSwim` steps of the
//   fifteen records registered at `0x80B771C0..0x80B7754C`.
//
// Every address here is a synthetic analysis address (base `0x80A00000`).

/// State callback for the registered states: when given a state object it calls the engine state
/// helper on it, and for a positive mode also calls the second helper. It returns the state object.
///
/// # Original
/// - Ghidra: `FUN_80ae33c0` at `0x80AE33C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae33c0_FUN_80ae33c0.c`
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
/// Calls two engine helpers; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - the guard, the two calls and the `> 0` test are literal, and the
/// callback is installed four times by `0x80AE3080`.
pub unsafe fn s_f_state_virtual_id_da_en_pata_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Forwards one teardown-style call on the actor's embedded interface to a shared thunk, passing
/// the free flag through.
///
/// # Original
/// - Ghidra: `FUN_80ae34e0` at `0x80AE34E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae34e0_FUN_80ae34e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn s_f_state_id_da_en_pata_execute_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Forwards one teardown-style call on the actor's second embedded interface to the same shared
/// thunk, passing the free flag through.
///
/// # Original
/// - Ghidra: `FUN_80ae3510` at `0x80AE3510` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3510_FUN_80ae3510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AE34E0`.
pub unsafe fn s_f_state_id_da_en_pata_finalize_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}

// --- 127b.1 `0x80AE2250` `qr3` wing step ------------------------------------

/// Swings the wing: advances the wing angle by a fixed step and sets the wing height to the base
/// height plus 1.5 times the sine of the angle.
///
/// # Original
/// - Ghidra: `FUN_80ae2250` at `0x80AE2250` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2250_FUN_80ae2250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAA8` the `s16` wing angle in 16-bit turn units,
///   `+0x8B0` the base height, `+0xB0` the output y.
///
/// # Side effects
/// Writes `+0xAA8` and `+0xB0`; calls `0x80237BD0`.
///
/// # Safety
/// None beyond a valid `this` pointer.
///
/// # Confidence
/// high - the `lha`/`sth` round-trip, the one `qr3` widen, the `0xC00` step and
/// the `1.5` amplitude are literal in the raw stream.
pub unsafe fn koopa_paratroopa_bob_height_by_sine_80ae2250(this: usize) {
    let pata = DaEnPata::at(this);
    let body = DBaseActor::at(this);
    let angle = pata.wing_angle();
    let phase = (angle as u16) as f32 * ro_f32(F_0_003906);
    let wing = w141_sin16(phase);

    pata.set_wing_angle((angle.wrapping_add(0xC00)) as i16);
    body.pos().set_y(pata.base_height() + ro_f32(F_1_5) * wing);
}
