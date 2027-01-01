//! Unit sledge_bro: class daEnHimanBros_c (src/enemies/sledge_bro.rs), a bros-type enemy that walks, turns, throws, jumps and quakes; the name "sledge bro" comes from the unit name, not from the code.
//! Fields below 0x524 belong to the base classes (layouts/actor/dEn_c.json, dActor_c.json, dBaseActor_c.json) and are not listed here.
//! The model is g3d/bros_mega.brres, bound in sledge_bro_bind_bros_mega_model_and_walk_80a735d0; its clips are walk, throw, jump_st, jump_throw, jump_attack, jump_attack_stop and jump_attack_ed.
//! States, registered in register_himan_bros_states: Walk, Turn, Attack, AttackEd, Jump_St, JumpAttack, JumpAttack_Ed, Quake, Quake_Ed, DieFumi, DieFall; the last two are death states.
//! Start with sledge_bro_bind_bros_mega_model_and_walk_80a735d0 (model setup) and register_himan_bros_states (state table), then the Walk handler da_en_himan_bros_execute_state_walk.
//! State update functions: da_en_himan_bros_execute_state_walk, da_en_himan_bros_execute_state_turn, da_en_himan_bros_execute_state_attack, da_en_himan_bros_execute_state_attack_ed, da_en_himan_bros_execute_state_jump_st, da_en_himan_bros_execute_state_jump_attack, da_en_himan_bros_execute_state_jump_attack_ed, da_en_himan_bros_execute_state_quake, da_en_himan_bros_execute_state_quake_ed. State entry functions: da_en_himan_bros_initialize_state_walk, da_en_himan_bros_initialize_state_attack, da_en_himan_bros_initialize_state_jump_st, da_en_himan_bros_initialize_state_jump_attack, da_en_himan_bros_initialize_state_jump_attack_ed, da_en_himan_bros_initialize_state_quake, da_en_himan_bros_initialize_state_quake_ed.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B7_2D68`.
const DESC_80B72D68: usize = 0x80B7_2D68;
/// Module data at `0x80B4_B830`.
const STR_JUMP_ST_B830: usize = 0x80B4_B830;
/// Module data at `0x80B2_DCD0`.
const DATA_80B2DCD0: usize = 0x80B2_DCD0;
/// Module data at `0x80B4_B838`.
const STR_JUMP_ED_B838: usize = 0x80B4_B838;
/// Module data at `0x80B4_B840`.
const STR_JUMP_ATTACK_B840: usize = 0x80B4_B840;
/// Module data at `0x80B2_DCDC`.
const DATA_80B2DCDC: usize = 0x80B2_DCDC;
/// Module data at `0x80B4_B860`.
const STR_JUMP_ATTACK_ED_B860: usize = 0x80B4_B860;
/// Module data at `0x80B2_DC44`.
const DATA_80B2DC44: usize = 0x80B2_DC44;
/// Module data at `0x80B2_DCA8`.
const TBL_80B2DCA8: usize = 0x80B2_DCA8;
/// Module data at `0x80B4_B788`.
const TBL_THROW: usize = 0x80B4_B788;
/// Module data at `0x80B4_B7B0`.
const TBL_JUMP_THROW: usize = 0x80B4_B7B0;
use crate::game::layouts::{AgOwnerChainNode, DActor, DActorMultiState, DBaseActor, DEn, DaEnHimanBros, FBase, SledgeBroEffect, SledgeBroReference, SledgeBroTarget};

/// `dBc_c::getFootAttr( void )`.
const D_BC_GET_FOOT_ATTR: usize = 0x8007_0720;
/// `dEn_c::Normal_VsYoshiHitCheck( dCc_c*, dCc_c* )`.
const D_EN_NORMAL_VS_YOSHI_HIT_CHECK: usize = 0x8009_5C80;
/// `dEn_c::Enfumi_check( dCc_c*, dCc_c*, int )`.
const D_EN_ENFUMI_CHECK: usize = 0x8009_64A0;
/// `dEn_c::setDeathInfo_YoshiFumi( dActor_c* )`.
const D_EN_SET_DEATH_INFO_YOSHI_FUMI: usize = 0x800A_0FB0;
/// `dQuake_c::startShockAll( dQuake_c::TYPE_SHOCK_e, int, int, bool )`.
const D_QUAKE_START_SHOCK_ALL: usize = 0x800D_8C60;
/// `dAcPy_c::startQuakeAction(dAcPy_c::QuakeMode_e)`.
const D_AC_PY_START_QUAKE_ACTION: usize = 0x8013_7510;
/// `dAcPy_c::endQuakeAction( void )`.
const D_AC_PY_END_QUAKE_ACTION: usize = 0x8013_7650;
/// `m3d::banm_c::getFrame( void ) const`.
const BANM_GET_FRAME: usize = 0x8016_8080;
/// `m3d::fanm_c::checkFrame( float ) const`.
const FANM_CHECK_FRAME: usize = 0x8016_90E0;
use super::common_ag::*;
use crate::platform::rel;

/// `lfs` widening of a single to a double register: bit-exact, so a
/// signalling NaN keeps its payload (the host `as f64` would quiet it).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - the PowerPC `lfs` conversion for an all-ones exponent.
#[inline]
fn lfs_f64(value: f32) -> f64 {
    if value.is_nan() {
        let bits = value.to_bits() as u64;
        f64::from_bits(((bits & 0x8000_0000) << 32) | 0x7FF0_0000_0000_0000 | ((bits & 0x007F_FFFF) << 29))
    } else {
        value as f64
    }
}

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = DAT_80B2DC48;
const F_10: usize = DAT_80B2DCB4;
const F_12: usize = DAT_80B2DCB8;
const F_29: usize = DAT_80B2DCBC;
const F_4: usize = DAT_80B2DCB0;
const F_40: usize = DAT_80B2DCC8;
const F_11: usize = DAT_80B2DCCC;
const F_16: usize = DAT_80B2DC4C;
const F_28: usize = DAT_80B2DCD4;
const F_3: usize = DAT_80B2DCD8;
const STATE_TURN: usize = DESC_80B72D68;
const STR_JUMP_ST: usize = STR_JUMP_ST_B830;
const F_5_5: usize = DATA_80B2DCD0;
const STR_JUMP_ED: usize = STR_JUMP_ED_B838;
const STR_JUMP_ATTACK: usize = STR_JUMP_ATTACK_B840;
const F_5_75: usize = DATA_80B2DCDC;
const STR_JUMP_ATTACK_ED: usize = STR_JUMP_ATTACK_ED_B860;
const STATE_ATTACK: u32 = 0x80B7_2B68;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_ATTACK: u32 = 0x80B4_BCA0;
const STATE_ATTACK_ED: u32 = 0x80B7_2BA8;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_ATTACK_ED: u32 = 0x80B4_BCC0;
const STATE_JUMP_ST: u32 = 0x80B7_2BE8;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_JUMP_ST: u32 = 0x80B4_BCE4;
const STATE_JUMP_ATTACK: u32 = 0x80B7_2C28;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_JUMP_ATTACK: u32 = 0x80B4_BD08;
const STATE_JUMP_ATTACK_ED: u32 = 0x80B7_2C68;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_JUMP_ATTACK_: u32 = 0x80B4_BD2C;
const STATE_QUAKE: u32 = 0x80B7_2CA8;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_QUAKE: u32 = 0x80B4_BD54;
const STATE_QUAKE_ED: u32 = 0x80B7_2CE8;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_QUAKE_ED: u32 = 0x80B4_BD74;
const STATE_WALK: u32 = 0x80B7_2D28;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_WALK: u32 = 0x80B4_BD98;
const STATE_TURN_2: u32 = 0x80B7_2D68;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_TURN: u32 = 0x80B4_BDB8;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_DIE_FUMI: u32 = 0x80B4_BDD8;
const STR_DA_EN_HIMAN_BROS_C_STATE_ID_DIE_FALL: u32 = 0x80B4_BDFC;
const F_32: usize = DAT_80B2DC7C;
const F_2: usize = DAT_80B2DC78;
const STR_FFF: usize = DAT_80B2DC9C;
const F_1: usize = DATA_80B2DC44;


// ---------------------------------------------------------------------------
// 18a. `daEnHimanBros_c` per-state handlers (`0x80A746E0..0x80A75520`)
// ---------------------------------------------------------------------------
//
// These nine functions all begin with the `+0x544` holder step
// (`vtable +0x1C`), and most continue with the shared base update
// `0x8006CDE0`, the second base step `0x800955F0` and the `+0x1EC` ground
// probe `0x80072BC0`. That trio is identical in the `daEnHanachan_c` handlers
// translated in wave 15; only the state machine that follows differs.

/// Walk state update. It runs the shared base updates, keeps the walker on the ground, and flips
/// its horizontal speed when x leaves the band around anchor_x. It puts out footstep smoke at clip
/// frames 12 and 29. If the facing no longer matches the side the player is on (getPl_LRflag) it
/// enters Turn; otherwise, while inside the stage bounds, it counts walk_countdown down and chooses
/// the next action at zero.
///
/// # Original
/// - Ghidra: `FUN_80a746e0` at `0x80A746E0` (416 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a746e0_FUN_80a746e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnHimanBros_c` instance with the holders at `+0x544` and
///   `+0x584`, the physics object at `+0x1EC` and the countdown at `+0x67C`.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC` and `+0x67C`; may spawn one smoke effect and change
/// state once.
///
/// # Safety
/// The two holders, the physics object and the class vtable must be valid.
///
/// # Confidence
/// high - every guard, store and call is explicit; the state label comes from
/// the `Walk`/`Turn` registrations in the `0x80A75800` table.
pub unsafe fn da_en_himan_bros_execute_state_walk(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let multi = DActorMultiState::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let grounded = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if grounded != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    let contact = call2(D_BC_CHECK_WALL, act.bc().addr, 0);
    // NaN keeps the sign: the listing flips only on `>=`.
    let inside_tolerance = contact == 0
        && !((body.pos().x() - bros.anchor_x()).abs()
            >= ro_f32(F_10));
    if !inside_tolerance {
        body.speed().set_x(-body.speed().x());
    }

    let at_12 = call2_f64(
        FANM_CHECK_FRAME,
        ro_f32(F_12) as f64,
        bros.anim_addr(),
    );
    let mut point = GuestLocal::new([0u32; 2]);
    if at_12 != 0 {
        point[0] = bros.step_pos_a().x().to_bits();
        point[1] = bros.step_pos_a().y().to_bits();
        platform::in_frame(rel(0x80A7_4410u32), || sledge_bro_landing_smoke_at_point_80a74410(actor, point.as_mut_ptr() as usize));
    } else {
        let at_29 = call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_29) as f64,
            bros.anim_addr(),
        );
        if at_29 != 0 {
            point[0] = bros.step_pos_b().x().to_bits();
            point[1] = bros.step_pos_b().y().to_bits();
            platform::in_frame(rel(0x80A7_4410u32), || sledge_bro_landing_smoke_at_point_80a74410(actor, point.as_mut_ptr() as usize));
        }
    }

    let direction = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr);
    if u32::from(act.facing()) == direction {
        if sledge_bro_is_inside_stage_rect_80a73e20(actor) != 0 {
            let remaining = bros.walk_countdown() - 1;
            bros.set_walk_countdown(remaining);
            if remaining < 1 {
                platform::in_frame(rel(0x80A7_3FD0u32), || sledge_bro_step_jump_countdown_and_change_state_80a73fd0(actor));
            }
        }
    } else {
        switch_state(actor, rel(DESC_HIMAN_TURN));
        call1(
            vmethod(multi.state_mgr_addr() as usize, 0, 0x1C),
            multi.state_mgr_addr(),
        );
    }
}

/// Turn state update. It moves the facing angle toward the walking limit for the current side, puts
/// out the same footstep smoke, and enters Walk once the limit is reached.
///
/// # Original
/// - Ghidra: `FUN_80a748c0` at `0x80A748C0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a748c0_FUN_80a748c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the turn angle at `+0x102` and the side byte at
///   `+0x348`.
///
/// # Side effects
/// Advances and clamps `+0x102`; may emit a smoke and enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544` holder and the two `main.dol` tables must be readable.
///
/// # Confidence
/// high - the clamp and both table reads are explicit.
pub unsafe fn da_en_himan_bros_execute_state_turn(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    let at_12 = call2_f64(
        FANM_CHECK_FRAME,
        ro_f32(F_12) as f64,
        bros.anim_addr(),
    );
    // 0x80A74948: the point is the original's `sp+0x8` triple, z = 5500.0.
    let mut point = GuestLocal::at_frame(0x8, [0u32; 3]);
    if at_12 != 0 {
        point[0] = bros.step_pos_a().x().to_bits();
        point[1] = bros.step_pos_a().y().to_bits();
        point[2] = platform::read_u32(rel(DAT_80B2DC98));
        platform::in_frame(rel(0x80A7_4410u32), || sledge_bro_landing_smoke_at_point_80a74410(actor, point.as_mut_ptr() as usize));
    } else {
        let at_29 = call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_29) as f64,
            bros.anim_addr(),
        );
        if at_29 != 0 {
            point[0] = bros.step_pos_b().x().to_bits();
            point[1] = bros.step_pos_b().y().to_bits();
            point[2] = platform::read_u32(rel(DAT_80B2DC98));
            platform::in_frame(rel(0x80A7_4410u32), || sledge_bro_landing_smoke_at_point_80a74410(actor, point.as_mut_ptr() as usize));
        }
    }

    let side = act.facing() as usize;
    let limit = read_i16(DAT_8042C1A4 + side * 2);
    let angle = body.angle().y().wrapping_add(read_i16(DAT_8042C1A8 + side * 2));
    body.angle().set_y((angle as u16) as i16);

    if call1(ABS, limit as i32 as u32) as i32 <= call1(ABS, angle as i32 as u32) as i32 {
        body.angle().set_y((limit as u16) as i16);
        switch_state(actor, rel(DESC_HIMAN_WALK));
    }
}

/// Attack state update, in three phases. The first waits for the throw frame and creates the hit
/// effect, linking it to the actor and to target_id. The second resolves that target and marks it
/// as hit at a later frame. The third waits for the clip to reach its end and enters AttackEd.
///
/// # Original
/// - Ghidra: `FUN_80a74ac0` at `0x80A74AC0` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74ac0_FUN_80a74ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x360`, the latch at `+0x68C` and the
///   target id at `+0x740`.
///
/// # Side effects
/// Advances and clamps `+0x102`; writes the phase, the latch, the effect link
/// and the target's claim word.
///
/// # Safety
/// The holder, the target actor and the effect object must all be valid.
///
/// # Confidence
/// high - the three phases and every link word are explicit; the state label
/// comes from the `Attack`/`AttackEd` registrations.
pub unsafe fn da_en_himan_bros_execute_state_attack(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);

    let side = act.facing() as usize;
    let limit = read_i16(rel(DAT_80B2DC34) + side * 2);
    let angle = body.angle().y()
        .wrapping_add(read_i16(DAT_8042C1A8 + side * 2) >> 3);
    body.angle().set_y((angle as u16) as i16);
    if call1(ABS, limit as i32 as u32) as i32 <= call1(ABS, angle as i32 as u32) as i32 {
        body.angle().set_y((limit as u16) as i16);
    }

    let phase = act.action_state() as i32;
    if phase == 1 {
        let at_attack = call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_4) as f64,
            bros.anim_addr(),
        );
        if at_attack != 0 && bros.target_latched() == 0 {
            let effect = platform::in_frame(rel(0x80A7_3F20u32), || sledge_bro_spawn_actor_0x75_at_side_80a73f20(actor));
            let effect_obj = SledgeBroEffect::at(effect as usize);
            if effect == 0 {
                bros.set_target_id(0 as u32);
                bros.set_target_latched(0);
                act.set_action_state(3 as u32);
            } else {
                effect_obj.set_unk_410(fbase.id());
                bros.set_target_id(platform::read_u32(effect));
                bros.set_target_latched(1);
                act.set_action_state(2 as u32);
            }
        }
    } else if phase == 2 {
        let target = platform::in_frame(rel(0x80A7_3ED0u32), || sledge_bro_get_latched_target_if_unk414_zero_80a73ed0(actor));
        let target_obj = SledgeBroTarget::at(target as usize);
        if target == 0 {
            bros.set_target_id(0 as u32);
            bros.set_target_latched(0);
            act.set_action_state(3 as u32);
        } else {
            let at_hit = call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_29) as f64,
                bros.anim_addr(),
            );
            if at_hit != 0 {
                target_obj.set_unk_414(1);
                bros.set_target_latched(0);
                act.set_action_state(3 as u32);
            }
        }
    } else if phase == 3 {
        let frame = call1_ret_f32(BANM_GET_FRAME, bros.anim_addr());
        if (ro_f32(F_40) as f64) <= (frame as f64) {
            switch_state(actor, rel(DESC_HIMAN_ATTACK_ED));
        }
    }
}

/// Attack-ending state update. It turns the actor back toward the walking angle and enters Walk
/// once the angle reaches the limit and the animation reports that it has stopped.
///
/// # Original
/// - Ghidra: `FUN_80a74cb0` at `0x80A74CB0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74cb0_FUN_80a74cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the turn angle at `+0x102` and the side byte at
///   `+0x348`.
///
/// # Side effects
/// Writes `+0x102`; may enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544` and `+0x584` holders must be valid.
///
/// # Confidence
/// high - both branches and the clamp constants are explicit.
pub unsafe fn da_en_himan_bros_execute_state_attack_ed(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);

    let upper = read_i16(DAT_8042C1A6);
    let lower = read_i16(DAT_8042C1A4);
    let mut reached = false;

    if act.facing() == 0 {
        let angle = body.angle().y().wrapping_sub(0x200);
        body.angle().set_y((angle as u16) as i16);
        if angle <= lower {
            body.angle().set_y((lower as u16) as i16);
            reached = true;
        }
    } else {
        let angle = body.angle().y().wrapping_add(0x200);
        body.angle().set_y((angle as u16) as i16);
        if upper <= angle {
            body.angle().set_y((upper as u16) as i16);
            reached = true;
        }
    }

    if call1(FANM_IS_STOP, bros.anim_addr()) != 0 && reached {
        switch_state(actor, rel(DESC_HIMAN_WALK));
    }
}

/// Jump start state update. It puts out a smoke at an early frame and, while jump_kind is 1, spawns
/// the hit effect at a later frame. When the clip finishes it enters Quake if jump_kind is 2,
/// otherwise JumpAttack.
///
/// # Original
/// - Ghidra: `FUN_80a74e20` at `0x80A74E20` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74e20_FUN_80a74e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x684` and the effect link at
///   `+0x68C`/`+0x740`.
///
/// # Side effects
/// May emit one smoke and one hit object; may enter `Quake` or `JumpAttack`.
///
/// # Safety
/// The `+0x544` holder and the effect factory must be valid.
///
/// # Confidence
/// high - the two frame tests and both descriptors are explicit.
pub unsafe fn da_en_himan_bros_execute_state_jump_st(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let fbase = FBase::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);

    let at_smoke = call2_f64(
        FANM_CHECK_FRAME,
        ro_f32(F_11) as f64,
        bros.anim_addr(),
    );
    if at_smoke != 0 {
        platform::in_frame(rel(0x80A7_44D0u32), || sledge_bro_landing_smoke_at_landing_pos_80a744d0(actor));
    }

    if bros.jump_kind() == 1 {
        let at_hit = call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_16) as f64,
            bros.anim_addr(),
        );
        if at_hit != 0 {
            let effect = platform::in_frame(rel(0x80A7_3F20u32), || sledge_bro_spawn_actor_0x75_at_side_80a73f20(actor));
            let effect_obj = SledgeBroEffect::at(effect as usize);
            if effect != 0 {
                effect_obj.set_unk_410(fbase.id());
                bros.set_target_id(platform::read_u32(effect));
                bros.set_target_latched(1);
            }
        }
    }

    if call1(FANM_IS_STOP, bros.anim_addr()) != 0 {
        if bros.jump_kind() == 2 {
            switch_state(actor, rel(DESC_HIMAN_QUAKE));
        } else {
            switch_state(actor, rel(DESC_HIMAN_JUMP_ATTACK));
        }
    }
}

/// Jump attack state update, in two phases. The first sweeps the facing angle toward its limit,
/// resolves the target, and marks it as hit at a frame near the end of the swing. The second keeps
/// sweeping the facing angle while airborne and enters JumpAttack_Ed once the actor is grounded.
///
/// # Original
/// - Ghidra: `FUN_80a74fc0` at `0x80A74FC0` (460 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74fc0_FUN_80a74fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x360`, the target latch at `+0x68C`
///   and the angle at `+0x102`.
///
/// # Side effects
/// Writes `+0x102`, `+0x68C`, `+0x360` and the target claim word.
///
/// # Safety
/// The holders, the angle tables and the resolved target must be valid.
///
/// # Confidence
/// medium - all stores are explicit, but the second phase's guard reuses a
/// value the decompiler does not re-load; see the note above.
pub unsafe fn da_en_himan_bros_execute_state_jump_attack(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let grounded = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if grounded != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    let state = act.action_state() as i32;
    if state == 1 {
        let side = act.facing() as usize;
        let limit = read_i16(rel(DAT_80B2DC34) + side * 2);
        let angle = body.angle().y()
            .wrapping_add(read_i16(DAT_8042C1A8 + side * 2) >> 3);
        body.angle().set_y((angle as u16) as i16);
        if call1(ABS, limit as i32 as u32) as i32 <= call1(ABS, angle as i32 as u32) as i32 {
            body.angle().set_y((limit as u16) as i16);
        }

        let target = platform::in_frame(rel(0x80A7_3ED0u32), || sledge_bro_get_latched_target_if_unk414_zero_80a73ed0(actor));
        let target_obj = SledgeBroTarget::at(target as usize);
        if target == 0 {
            bros.set_target_latched(0);
            act.set_action_state(2 as u32);
        } else {
            let at_hit = call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_28) as f64,
                bros.anim_addr(),
            );
            if at_hit != 0 {
                target_obj.set_unk_414(1);
                bros.set_target_latched(0);
                act.set_action_state(2 as u32);
            }
        }
    } else if state == 2 {
        if act.facing() == 0 {
            let angle = body.angle().y().wrapping_sub(0x200);
            body.angle().set_y((angle as u16) as i16);
            if angle <= read_i16(DAT_8042C1A4) {
                body.angle().set_y((platform::read_u16(DAT_8042C1A4)) as i16);
            }
        } else {
            let angle = body.angle().y().wrapping_add(0x200);
            body.angle().set_y((angle as u16) as i16);
            if read_i16(DAT_8042C1A6) <= angle {
                body.angle().set_y((platform::read_u16(DAT_8042C1A6)) as i16);
            }
        }

        if grounded != 0 {
            switch_state(actor, rel(DESC_HIMAN_JUMP_ATTACK_ED));
        }
    }
}

/// Jump attack landing state update. It puts out a landing smoke at landing_pos at one clip frame
/// and enters Walk when the clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80a75210` at `0x80A75210` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75210_FUN_80a75210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose saved landing point is `+0x6B0`/`+0xB0`.
///
/// # Side effects
/// May spawn one effect; may enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544`/`+0x584` holders and the effect name must be valid.
///
/// # Confidence
/// high - the frame, position and scale are explicit.
pub unsafe fn da_en_himan_bros_execute_state_jump_attack_ed(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);

    let at_smoke = call2_f64(
        FANM_CHECK_FRAME,
        ro_f32(F_3) as f64,
        bros.anim_addr(),
    );
    if at_smoke != 0 {
        let position = GuestLocal::new([
            bros.landing_pos().x().to_bits(),
            body.pos().y().to_bits(),
            platform::read_u32(rel(DAT_80B2DC98)),
        ]);
        let scale = GuestLocal::new([platform::read_u32(rel(DAT_80B2DCA0)); 3]);
        // observed: the model step above ends in 0x80248D20, which saves this
        // function's `r30` (the actor) at this frame's `r1-0x48`. It stays there
        // as a stack leftover that `mEf::createEffect` builds its effect over.
        let spill = GuestLocal::at_frame(0xFFFF_FFB8, actor as u32);
        let _ = spill.as_ptr();
        call5(
            M_EF_CREATE_EFFECT,
            rel(STR_WM_EN_LANDSMOKE) as u32,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
    }

    if call1(FANM_IS_STOP, bros.anim_addr()) != 0 {
        switch_state(actor, rel(DESC_HIMAN_WALK));
    }
}

/// Quake state update. Once the actor is grounded it plays the stop clip, puts out the landing
/// smoke, plays the quake sound, triggers the camera quake, latches nearby players, and starts the
/// quake timer. When that timer runs out it enters Quake_Ed.
///
/// # Original
/// - Ghidra: `FUN_80a75360` at `0x80A75360` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75360_FUN_80a75360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x360` and the timer at `+0x500`.
///
/// # Side effects
/// Plays a clip, spawns smoke, requests sound and rumble, latches up to four
/// players and writes `+0xEC`, `+0x500` and `+0x360`.
///
/// # Safety
/// The holders, the sound/camera managers and the player table must be valid.
///
/// # Confidence
/// high - every call and store is explicit; only the `0x1EE` sound id's name is
/// unknown.
pub unsafe fn da_en_himan_bros_execute_state_quake(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let grounded = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if grounded != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    let phase = act.action_state() as i32;
    if phase == 1 {
        if grounded != 0 {
            call4_f64(
                rel(FN_80A74570),
                ro_f32(F_0) as f64,
                actor as u32,
                rel(STR_JUMP_ATTACK_STOP) as u32,
                0,
            );
            platform::in_frame(rel(0x80A7_44D0u32), || sledge_bro_landing_smoke_at_landing_pos_80a744d0(actor));

            let sound = platform::read_u32(ENEMY_SOUND);
            let mut point = GuestLocal::new([0u32; 4]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
            call4(SND_OBJCT_CMN_EMY_START_SOUND, sound, 0x1EE, point.as_ptr() as u32, 0);
            call5(
                D_QUAKE_START_SHOCK_ALL,
                platform::read_u32(DAT_8042A008),
                0,
                1,
                0,
                0,
            );

            platform::in_frame(rel(0x80A7_40A0u32), || sledge_bro_start_quake_on_grounded_players_80a740a0(actor));
            en.set_timer_0(0x3C);
            act.set_action_state(2 as u32);
        }
    } else if phase == 2 && en.timer_0() == 0 {
        switch_state(actor, rel(DESC_HIMAN_QUAKE_ED));
    }
}

/// Quake_Ed state update. It enters Walk when the clip reports that it has stopped.
///
/// # Original
/// - Ghidra: `FUN_80a75520` at `0x80A75520` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75520_FUN_80a75520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the animation holder at `+0x584`.
///
/// # Side effects
/// May enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544` and `+0x584` holders must be valid.
///
/// # Confidence
/// high - the single guard is explicit.
pub unsafe fn da_en_himan_bros_execute_state_quake_ed(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    call1(vmethod(actor + 0x544, 0, 0x1C), bros.model().addr);

    if call1(FANM_IS_STOP, bros.anim_addr()) != 0 {
        switch_state(actor, rel(DESC_HIMAN_WALK));
    }
}

/// Starts the Walk state. If the state list contains the Turn entry it plays the walk clip and
/// seeds walk_countdown with a random delay. It then zeroes the vertical speed and sets the
/// horizontal speed from speed_variant.
///
/// # Original
/// - Ghidra: `FUN_80a74600` at `0x80A74600` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74600_FUN_80a74600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the controller at `+0x394`, the variant at `+0x688`
///   and the timer at `+0x67C`.
///
/// # Side effects
/// Plays one clip, writes `+0x67C`, `+0xEC` and `+0xE8`.
///
/// # Safety
/// The controller, its list vtable and the model holder must be valid.
///
/// # Confidence
/// medium - the list query, the clip and the three stores are literal; the
/// `Turn` descriptor identity comes from the section 18 state table, and the
/// per-variant speed's gameplay meaning is `// inferred:`.
pub unsafe fn da_en_himan_bros_initialize_state_walk(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    let controller = (multi.state_mgr_addr() as usize) as usize;
    let list = call1(
        vmethod(controller, 0, 0x2C),
        controller as u32,
    ) as usize;
    let list_vtable = platform::read_u32(list) as usize;

    if call2(
        platform::read_u32(list_vtable + 0x18) as usize,
        list as u32,
        rel(STATE_TURN) as u32,
    ) != 0
    {
        platform::in_frame(rel(0x80A7_4570u32), || sledge_bro_play_clip_with_blend_80a74570(ro_f32(F_4) as f64, actor, rel(STR_WALK), 0));
        let base = call1(D_GAME_COM_RND_INT, 0xF) as i32;
        bros.set_walk_countdown(base + 0x30);
    }

    body.speed().set_y(ro_f32(F_0));
    let variant = bros.speed_variant() as usize;
    body.speed().set_x(read_f32(rel(TBL_80B2DCA8) + variant * 4));
}

/// Starts the Attack state. It plays the throw clip for the current side, zeroes the speed, and
/// sets action_state to 1.
///
/// # Original
/// - Ghidra: `FUN_80a74a20` at `0x80A74A20` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74a20_FUN_80a74a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the side byte at `+0x348` and the phase at `+0x360`.
///
/// # Side effects
/// Plays one clip and writes four actor fields.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the pointer table, the `4.0` frame and the four stores are explicit.
pub unsafe fn da_en_himan_bros_initialize_state_attack(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let side = act.facing() as usize;
    let clip = crate::game::layouts::AgTblTblThrow::at(rel(TBL_THROW)).item_0((side) as usize) as usize;

    // observed: `4503601774854148.0 - 0x80B2DCC0`, where the subtrahend is the
    // 2^52 + 2^31 integer bias, i.e. exactly 4.0.
    platform::in_frame(rel(0x80A7_4570u32), || sledge_bro_play_clip_with_blend_80a74570(4.0, actor, clip, 1));

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
    act.set_action_state(1 as u32);
}

/// Starts the Jump_St state. It plays the jump_st clip and zeroes the speed.
///
/// # Original
/// - Ghidra: `FUN_80a74da0` at `0x80A74DA0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74da0_FUN_80a74da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor carrying the model and animation holders.
///
/// # Side effects
/// Plays one clip and writes three speed words.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the name and every store are explicit.
pub unsafe fn da_en_himan_bros_initialize_state_jump_st(actor: usize) {
    let body = DBaseActor::at(actor);
    // observed: the same 4.0 bias expression as da_en_himan_bros_initialize_state_attack.
    platform::in_frame(rel(0x80A7_4570u32), || sledge_bro_play_clip_with_blend_80a74570(4.0, actor, rel(STR_JUMP_ST), 1));

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
}

/// Starts the JumpAttack state. It plays the jump-throw clip for the current side, gives the actor
/// an upward speed, zeroes the other speed components, and sets action_state to 1.
///
/// # Original
/// - Ghidra: `FUN_80a74f20` at `0x80A74F20` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74f20_FUN_80a74f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the side byte at `+0x348`.
///
/// # Side effects
/// Plays one clip and writes four actor fields.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - table, frame, constants and stores are all explicit.
pub unsafe fn da_en_himan_bros_initialize_state_jump_attack(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let side = act.facing() as usize;
    let clip = crate::game::layouts::AgTblTblJumpThrow::at(rel(TBL_JUMP_THROW)).item_0((side) as usize) as usize;

    // observed: `4503601774854144.0 - 0x80B2DCC0` is exactly 0.0.
    platform::in_frame(rel(0x80A7_4570u32), || sledge_bro_play_clip_with_blend_80a74570(0.0, actor, clip, 1));

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(ro_f32(F_5_5));
    body.speed().set_z(zero);
    act.set_action_state(1 as u32);
}

/// Starts the JumpAttack_Ed state. It plays the jump_ed clip and zeroes the speed.
///
/// # Original
/// - Ghidra: `FUN_80a75190` at `0x80A75190` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75190_FUN_80a75190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Plays one clip and writes three speed words.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - identical flow to [`da_en_himan_bros_initialize_state_jump_st`].
pub unsafe fn da_en_himan_bros_initialize_state_jump_attack_ed(actor: usize) {
    let body = DBaseActor::at(actor);
    // observed: `4503601774854144.0 - 0x80B2DCC0` is exactly 0.0.
    platform::in_frame(rel(0x80A7_4570u32), || sledge_bro_play_clip_with_blend_80a74570(0.0, actor, rel(STR_JUMP_ED), 1));

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
}

/// Starts the Quake state. It plays the jump_attack clip, sets a vertical speed, zeroes the
/// horizontal speeds, and sets action_state to 1.
///
/// # Original
/// - Ghidra: `FUN_80a752e0` at `0x80A752E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a752e0_FUN_80a752e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Plays one clip and writes four actor fields.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the name, the constant and every store are explicit.
pub unsafe fn da_en_himan_bros_initialize_state_quake(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(rel(0x80A7_4570u32), || sledge_bro_play_clip_with_blend_80a74570(ro_f32(F_0) as f64, actor, rel(STR_JUMP_ATTACK), 1));

    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_5_75));
    body.speed().set_z(ro_f32(F_0));
    act.set_action_state(1 as u32);
}

/// Starts the Quake_Ed state. It plays the jump_attack_ed clip and zeroes the speed.
///
/// # Original
/// - Ghidra: `FUN_80a754b0` at `0x80A754B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a754b0_FUN_80a754b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Plays one clip and writes three speed words.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the four operations are literal.
pub unsafe fn da_en_himan_bros_initialize_state_quake_ed(actor: usize) {
    let body = DBaseActor::at(actor);
    platform::in_frame(rel(0x80A7_4570u32), || sledge_bro_play_clip_with_blend_80a74570(
        ro_f32(F_0) as f64,
        actor,
        rel(STR_JUMP_ATTACK_ED),
        1,
    ));

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
}


/// Creates and registers the eleven sledge bro states with their state descriptors, callbacks, and
/// link nodes.
///
/// # Original
/// - Ghidra: `FUN_80a75800` at `0x80A75800` (2,184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75800_FUN_80a75800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates eleven `fState` records and link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - eleven distinct `daEnHimanBros_c::StateID_*` strings.
pub unsafe fn register_himan_bros_states() {
    register_state(
        rel(0x80B7_2B58),
        rel(STATE_ATTACK as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_ATTACK as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BB10),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2B98),
        rel(STATE_ATTACK_ED as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_ATTACK_ED as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BB34),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2BD8),
        rel(STATE_JUMP_ST as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_JUMP_ST as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BB58),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2C18),
        rel(STATE_JUMP_ATTACK as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_JUMP_ATTACK as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BB7C),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2C58),
        rel(STATE_JUMP_ATTACK_ED as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_JUMP_ATTACK_ as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BBA0),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2C98),
        rel(STATE_QUAKE as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_QUAKE as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BBC4),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2CD8),
        rel(STATE_QUAKE_ED as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_QUAKE_ED as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BBE8),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2D18),
        rel(STATE_WALK as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_WALK as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BC0C),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2D58),
        rel(STATE_TURN_2 as usize),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_TURN as usize),
        rel(0x80B4_BE54),
        rel(0x80B4_BC30),
        rel(0x80A7_6090),
        None,
    );
    register_state(
        rel(0x80B7_2D98),
        rel(0x80B7_2DA4),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_DIE_FUMI as usize),
        rel(0x80B4_BE20),
        rel(0x80B4_BC54),
        rel(0x80A7_60F0),
        Some(call0_ret_u32(rel(0x80A7_6160))),
    );
    register_state(
        rel(0x80B7_2DD8),
        rel(0x80B7_2DE4),
        rel(STR_DA_EN_HIMAN_BROS_C_STATE_ID_DIE_FALL as usize),
        rel(0x80B4_BE20),
        rel(0x80B4_BC78),
        rel(0x80A7_60F0),
        Some(call0_ret_u32(rel(0x80A7_6150))),
    );
}

// ---------------------------------------------------------------------------
// 18b. `daEnHimanBros_c` state callbacks and class helpers
//      (`0x80A76090..0x80A76420`)
// ---------------------------------------------------------------------------

/// State callback shared by nine of the states. It releases the state record through the state-ID
/// destructor and, when the flag is positive, runs a second engine helper on it. It returns the
/// state.
///
/// # Original
/// - Ghidra: `FUN_80a76090` at `0x80A76090` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76090_FUN_80a76090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `flag` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - the visible body is complete and identical to the other class
/// callbacks in this file.
pub unsafe fn s_f_state_id_da_en_himan_bros_destruct(state: usize, flag: u32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if (flag as i32) > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Same flow as s_f_state_id_da_en_himan_bros_destruct, used by the two death states (DieFumi and DieFall). It returns the
/// state.
///
/// # Original
/// - Ghidra: `FUN_80a760f0` at `0x80A760F0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a760f0_FUN_80a760f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `flag` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - byte-for-byte the same flow as [`s_f_state_id_da_en_himan_bros_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_himan_bros_destruct(state: usize, flag: u32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if (flag as i32) > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns a fixed data pointer, used as the extra word of the DieFall state.
///
/// # Original
/// - Ghidra: `FUN_80a76150` at `0x80A76150` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76150_FUN_80a76150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357bf4_80a76150() -> u32 {
    0x8035_7BF4
}

/// Returns a fixed data pointer, used as the extra word of the DieFumi state.
///
/// # Original
/// - Ghidra: `FUN_80a76160` at `0x80A76160` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76160_FUN_80a76160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357bb4_80a76160() -> u32 {
    0x8035_7BB4
}

/// Walks a chain of child links from an object, up to five levels, and returns the parent of the
/// first child that passes a class test. If the fifth child fails the test, it recurses on that
/// fifth child.
///
/// # Original
/// - Ghidra: `FUN_80a76250` at `0x80A76250` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76250_FUN_80a76250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - first object in the `+0x30` chain.
///
/// # Returns
/// The parent of the first child whose `vtable +0x0C` returns non-zero.
///
/// # Side effects
/// One virtual call per tested child.
///
/// # Safety
/// Every `+0x30` link must point at a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are explicit.
pub unsafe fn s_f_state_virtual_id_da_en_himan_bros_super_id(object: usize) -> usize {
    let mut current = object;
    let mut level = 0;
    while level < 5 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        // inferred: the child is still in r3 at the call site.
        if call1(platform::read_u32(vtable + 0x0C) as usize, child as u32) != 0 {
            return current;
        }
        if level == 4 {
            // observed: the recursive call receives the fifth child itself.
            return platform::in_frame(rel(0x80A7_6250u32), || s_f_state_virtual_id_da_en_himan_bros_super_id(AgOwnerChainNode::at(current as usize).owner() as usize));
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
        level += 1;
    }
    current
}

/// Tests whether an object's class name matches a given name, comparing only the part after the
/// last colon.
///
/// # Original
/// - Ghidra: `FUN_80a76330` at `0x80A76330` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76330_FUN_80a76330.c`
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
/// Both strings must be NUL-terminated; the object's vtable must be valid.
///
/// # Confidence
/// high - the body matches [`s_f_state_id_da_en_hanachan_is_same_name`] exactly. `// observed:` the second
/// `strrchr` result is used unchecked, so a name without `:` compares from
/// address `1`; the Rust keeps that.
pub unsafe fn s_f_state_id_da_en_himan_bros_is_same_name(object: usize, name: usize) -> bool {
    let mut candidate = name;
    let colon = call2(STRRCHR, candidate as u32, 0x3A);
    if colon != 0 {
        candidate = colon as usize + 1;
    }

    let own = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let own_colon = call2(STRRCHR, own as u32, 0x3A);
    call2(STRCMP, (own_colon as usize + 1) as u32, candidate as u32) == 0
}

/// Forwards a state's draw call through the engine's dispatcher.
///
/// # Original
/// - Ghidra: `FUN_80a763f0` at `0x80A763F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a763f0_FUN_80a763f0.c`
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
pub unsafe fn s_f_state_id_da_en_himan_bros_execute_state(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Forwards a state's pre-draw call through the engine's dispatcher.
///
/// # Original
/// - Ghidra: `FUN_80a76420` at `0x80A76420` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76420_FUN_80a76420.c`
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
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn s_f_state_id_da_en_himan_bros_finalize_state(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}


/// Sets up the actor's model. It creates the heap for the bros_mega model, loads the model resource
/// and the walk clip, creates the model and animation objects, and closes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a735d0` at `0x80A735D0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a735d0_FUN_80a735d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Hanachan-family actor with the loader at `+0x524` and the three
///   holders at `+0x540`/`+0x544`/`+0x584`.
///
/// # Side effects
/// Allocates and binds one model plus one clip; writes `+0x540`.
///
/// # Safety
/// The loader and holders must be constructed; the archive name must resolve.
///
/// # Confidence
/// high - both asset strings, the ids and every argument are explicit.
pub unsafe fn sledge_bro_bind_bros_mega_model_and_walk_80a735d0(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        bros.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_BROS_MEGA) as u32,
        rel(STR_G3D_BROS_MEGA) as u32,
    );
    bros.set_res_file(model);

    let animation = call2(RES_FILE_GET_RES_MDL, (actor + DaEnHimanBros::OFFSET_RES_FILE) as u32, rel(STR_BROS_MEGA) as u32);
    let holder = GuestLocal::new([animation]);
    call6(
        MDL_CREATE,
        bros.model().addr,
        holder.as_ptr() as u32,
        bros.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, bros.model().addr);

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnHimanBros::OFFSET_RES_FILE) as u32, rel(STR_WALK) as u32);
    // observed: Ghidra lays the clip word below the animation word
    // (`local_28`/`local_24`), but 0x801650D0 receives the animation first.
    let pair = GuestLocal::new([animation, clip]);
    call5(
        ANM_CHR_CREATE,
        bros.anim_addr(),
        pair.as_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        bros.heap_addr(),
        0,
    );

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, bros.heap_addr());
}

/// Builds the actor's transform from its position, its three angles and its scale. It commits that
/// transform to the model, then sets the model scale and runs its update step.
///
/// # Original
/// - Ghidra: `FUN_80a737b0` at `0x80A737B0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a737b0_FUN_80a737b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the pose fields and an initialised `+0x544` holder.
///
/// # Side effects
/// Builds three matrices and writes the holder transform.
///
/// # Safety
/// The holder and the `+0x7C` scratch matrix must be valid.
///
/// # Confidence
/// high - the angle order and all three matrix calls match the wave-5/6
/// transform helpers in this file.
pub unsafe fn sledge_bro_rebuild_model_transform_80a737b0(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let body = DBaseActor::at(actor);
    // Every local sits at the original's own slot (`sp+0x1C`, `+0x14`, `+0x10`,
    // `+0x58`, `+0xC`, `+0x28`, `+0x8`), as in 0x80A737C0..0x80A738A0.
    let mut position = GuestLocal::at_frame(0x1C, [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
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
        lfs_f64(position[0]),
        lfs_f64(position[1]),
        lfs_f64(position[2]),
        body.matrix_addr(),
    );

    let yaw = GuestLocal::at_frame(0x10, rotation[1]);
    call2(M_MTX_YROT_M, body.matrix_addr(), yaw.as_ptr() as u32);

    let zero = lfs_f64(ro_f32(F_0));
    let scale = lfs_f64(body.center_offset().y());
    let mut scratch = GuestLocal::at_frame_unwritten(0x58, [0u32; 12]);

    call4_f64x3(PSMTX_TRANS, zero, scale, zero, scratch.as_mut_ptr() as u32);
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let pitch = GuestLocal::at_frame(0xC, rotation[0]);
    call2(M_MTX_XROT_M, body.matrix_addr(), pitch.as_ptr() as u32);

    // 0x80A7386C: `+0xD4` is reloaded and negated (`fneg`).
    let lowered = -lfs_f64(body.center_offset().y());
    let mut scratch_2 = GuestLocal::at_frame_unwritten(0x28, [0u32; 12]);
    call4_f64x3(PSMTX_TRANS, zero, lowered, zero, scratch_2.as_mut_ptr() as u32);
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch_2.as_ptr() as u32,
        body.matrix_addr(),
    );

    let roll = GuestLocal::at_frame(0x8, rotation[2]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), roll.as_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, bros.model().addr, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, bros.model().addr, body.scale().addr);
    call2(SCN_LEAF_CALC, bros.model().addr, 0);
}

/// Releases the two collision objects owned by the actor.
///
/// # Original
/// - Ghidra: `FUN_80a73980` at `0x80A73980` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73980_FUN_80a73980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object owning the two containers.
///
/// # Side effects
/// Two `0x8008C380` release calls.
///
/// # Safety
/// Both containers must be initialised.
///
/// # Confidence
/// high - two literal calls.
pub unsafe fn sledge_bro_release_collision_objects_80a73980(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let act = DActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);
    call1(D_CC_RELEASE, bros.unk_5d8_addr());
}

/// Samples four node translations from the model into step_pos_a, step_pos_b, landing_pos and a
/// fourth vector, and copies two node matrices into side_mtx.
///
/// # Original
/// - Ghidra: `FUN_80a739c0` at `0x80A739C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a739c0_FUN_80a739c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the `+0x544` holder and the six matrix blocks.
///
/// # Side effects
/// Writes 48 bytes to each of six blocks.
///
/// # Safety
/// The holder and all destination blocks must be writable.
///
/// # Confidence
/// high - the four slots and two matrix indices are literal.
pub unsafe fn sledge_bro_sample_node_positions_80a739c0(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    platform::in_frame(rel(0x80A7_3F80u32), || sledge_bro_read_node_translation_80a73f80(actor, bros.landing_pos().addr as usize, 0));
    platform::in_frame(rel(0x80A7_3F80u32), || sledge_bro_read_node_translation_80a73f80(actor, bros.unk_6bc_addr() as usize, 9));
    platform::in_frame(rel(0x80A7_3F80u32), || sledge_bro_read_node_translation_80a73f80(actor, bros.step_pos_a().addr as usize, 0xD));
    platform::in_frame(rel(0x80A7_3F80u32), || sledge_bro_read_node_translation_80a73f80(actor, bros.step_pos_b().addr as usize, 0x10));
    call3(BMDL_GET_NODE_WORLD_MTX, bros.model().addr, 4, bros.side_mtx_addr());
    call3(BMDL_GET_NODE_WORLD_MTX, bros.model().addr, 8, (actor + DaEnHimanBros::OFFSET_SIDE_MTX + 48) as u32);
}

/// Copies the current target's matrix into side_mtx at the slot for the target's side.
///
/// # Original
/// - Ghidra: `FUN_80a73a50` at `0x80A73A50` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73a50_FUN_80a73a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning the per-side matrix table.
///
/// # Side effects
/// May call `0x806F48A0` once.
///
/// # Safety
/// The resolved target and the destination block must be valid.
///
/// # Confidence
/// medium - the call is explicit, but `0x800A73ED0` is printed with no
/// argument and `0x806F48A0` has no body in this lane.
pub unsafe fn sledge_bro_call_806f48a0_on_target_with_side_matrix_80a73a50(actor: usize) {
    // inferred: the only live receiver at the `FUN_80a73ed0()` call site.
    let target = platform::in_frame(rel(0x80A7_3ED0u32), || sledge_bro_get_latched_target_if_unk414_zero_80a73ed0(actor)) as usize;
    let target_obj = SledgeBroTarget::at(target as usize);
    if target != 0 {
        let side = target_obj.unk_348() as usize;
        call2(
            rel(FN_806F48A0),
            target as u32,
            (actor + side * 0x30 + 0x6E0) as u32,
        );
    }
}

/// Collision callback. It runs the base collision response when the collision test returns 0, and
/// the damage response when it returns 1. Other results do nothing.
///
/// # Original
/// - Ghidra: `FUN_80a73b60` at `0x80A73B60` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73b60_FUN_80a73b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that owns the callback.
/// * `other` - other participant of the collision.
/// * `collision` - collision record whose `+4` word is the victim.
///
/// # Side effects
/// Exactly one call to a response helper.
///
/// # Safety
/// The collision record must have at least eight readable bytes.
///
/// # Confidence
/// medium - the branch values and calls are explicit; `0x800964A0` is
/// printed without arguments, so its operand is implicit.
pub unsafe fn da_en_himan_bros_normal_vs_yoshi_hit_check(actor: u32, other: u32, collision: u32) {
    let victim = platform::read_u32(collision as usize + 4);
    let kind = crate::platform::call4(D_EN_ENFUMI_CHECK, actor, other, collision, 0);
    if kind == 0 {
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, actor, other, collision);
    } else if kind == 1 {
        call2(D_EN_SET_DEATH_INFO_YOSHI_FUMI, actor, victim);
    }
}

/// Returns whether the actor lies inside the stage's bounding rectangle, testing x and y with the
/// actor's half extents.
///
/// # Original
/// - Ghidra: `FUN_80a73e20` at `0x80A73E20` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73e20_FUN_80a73e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with position `+0xAC`/`+0xB0` and extents
///   `+0x318`/`+0x31C`.
///
/// # Returns
/// `1` when the actor is inside the rectangle, `0` otherwise.
///
/// # Side effects
/// None; the last comparison is printed as a `countLeadingZeros` idiom that
/// means "return the negated comparison".
///
/// # Safety
/// The reference object and the actor must be valid.
///
/// # Confidence
/// high - every bound is explicit; the identity of the reference object is
/// outside this lane, but this file already uses it as the stage reference.
pub unsafe fn sledge_bro_is_inside_stage_rect_80a73e20(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let reference = platform::read_u32(DAT_80429E00) as usize;
    let reference_obj = SledgeBroReference::at(reference as usize);
    let x = body.pos().x();
    let y = body.pos().y();
    let half_x = act.visible_size().x();
    let half_y = act.visible_size().y();

    if reference_obj.unk_3c() - ro_f32(F_32) < y {
        return 0;
    }
    if y + ro_f32(F_2) * half_y
        < (reference_obj.unk_3c() - reference_obj.unk_44()) - ro_f32(F_16)
    {
        return 0;
    }
    if x + half_x < reference_obj.unk_38() {
        return 0;
    }

    // observed: `countLeadingZeros(cond) >> 5` is `cond == 0`.
    if reference_obj.unk_38() + reference_obj.unk_40() < x - half_x {
        0
    } else {
        1
    }
}

/// Returns the target when target_latched is set and the target is not already claimed. Otherwise
/// it returns nothing.
///
/// # Original
/// - Ghidra: `FUN_80a73ed0` at `0x80A73ED0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73ed0_FUN_80a73ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the latch at `+0x68C` and the id at `+0x740`.
///
/// # Returns
/// The resolved actor, or `0`.
///
/// # Side effects
/// One id lookup.
///
/// # Safety
/// The id must be resolvable through `0x80162D00`.
///
/// # Confidence
/// high - the three guards are explicit; only the `0x414` flag's meaning is
/// `// inferred:` as "already claimed".
pub unsafe fn sledge_bro_get_latched_target_if_unk414_zero_80a73ed0(actor: usize) -> usize {
    let bros = DaEnHimanBros::at(actor);
    if (bros.target_latched() as u32) == 0 {
        return 0;
    }
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, bros.target_id()) as usize;
    let target_obj = SledgeBroTarget::at(target as usize);
    if target == 0 {
        return 0;
    }
    if target_obj.unk_414() != 0 {
        return 0;
    }
    target
}

/// Spawns the hit effect at the translation of the side's matrix and returns the effect.
///
/// # Original
/// - Ghidra: `FUN_80a73f20` at `0x80A73F20` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73f20_FUN_80a73f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the per-side matrix table and the `+0x348` byte.
///
/// # Returns
/// The effect handle produced by `0x80064610`.
///
/// # Side effects
/// Spawns one effect.
///
/// # Safety
/// The selected matrix block must be valid.
///
/// # Confidence
/// medium - the export declares the function `void`, but every caller uses
/// `r3` as a handle, so the Rust returns the `0x80064610` result.
pub unsafe fn sledge_bro_spawn_actor_0x75_at_side_80a73f20(actor: usize) -> usize {
    let act = DActor::at(actor);
    let side = act.facing() as usize;
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        (actor + side * 0x30 + 0x6E0) as u32,
        position.as_mut_ptr() as u32,
    );
    call5(
        D_ACTOR_CONSTRUCT,
        0x75,
        side as u32,
        position.as_ptr() as u32,
        0,
        0,
    ) as usize
}

/// Reads one node's world matrix from the model and stores its translation in the given vector.
///
/// # Original
/// - Ghidra: `FUN_80a73f80` at `0x80A73F80` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73f80_FUN_80a73f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner of the `+0x544` matrix holder.
/// * `dst` - three-word destination.
/// * `slot` - matrix index passed to `0x80168180`.
///
/// # Side effects
/// Writes three words at `dst`.
///
/// # Safety
/// The holder, the scratch buffer and `dst` must be valid.
///
/// # Confidence
/// high - both helpers and the 12-byte output are explicit.
pub unsafe fn sledge_bro_read_node_translation_80a73f80(actor: usize, dst: usize, slot: u32) {
    let bros = DaEnHimanBros::at(actor);
    let mut matrix = GuestLocal::new([0u32; 12]);
    call3(BMDL_GET_NODE_WORLD_MTX, bros.model().addr, slot, matrix.as_mut_ptr() as u32);
    call2(M_MTX_MULT_VEC_ZERO, matrix.as_ptr() as u32, dst as u32);
}

/// Counts jump_countdown down. When it reaches zero it picks a new jump_kind at random, reloads the
/// countdown, and switches to Jump_St for kinds 1 and 2, or to Attack otherwise. Otherwise it
/// clears jump_kind.
///
/// # Original
/// - Ghidra: `FUN_80a73fd0` at `0x80A73FD0` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73fd0_FUN_80a73fd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the countdown at `+0x680`, the phase at `+0x684`
///   and the class vtable at `+0x60`.
///
/// # Side effects
/// Writes the countdown and phase, draws two random numbers and switches
/// state.
///
/// # Safety
/// The vtable and both state descriptors must be valid.
///
/// # Confidence
/// high - both paths and the unsigned phase test are literal.
pub unsafe fn sledge_bro_step_jump_countdown_and_change_state_80a73fd0(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let remaining = bros.jump_countdown() - 1;
    bros.set_jump_countdown(remaining);

    if remaining == 0 {
        if call1(D_GAME_COM_RND_INT, 2) == 1 {
            bros.set_jump_kind(2);
        } else {
            bros.set_jump_kind(1);
        }
        let next = call1(D_GAME_COM_RND_INT, 2) as i32;
        bros.set_jump_countdown(next + 1);
    } else {
        bros.set_jump_kind(0);
    }

    let phase = bros.jump_kind() as u32;
    let target = if phase.wrapping_sub(1) < 2 {
        rel(DESC_80B72BE8)
    } else {
        rel(DESC_80B72B68)
    };
    call2(
        vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
        actor as u32,
        target as u32,
    );
}

/// Latches up to four nearby players on this actor's side. For each one it starts a quake action,
/// arms player_latch_timer, and sets its quake_slots entry.
///
/// # Original
/// - Ghidra: `FUN_80a740a0` at `0x80A740A0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a740a0_FUN_80a740a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); `r3` is the incoming actor
///   (`mr r25,r3`), not a helper return.
///
/// # Arguments
/// - `actor`: the four-slot owner, passed in `r3`.
///
/// # Side effects
/// Writes the four slot bytes and `+0x690`; may latch up to four players.
///
/// # Safety
/// The getter must return a live actor and the player table must be valid.
///
/// # Confidence
/// medium - all four conditions and writes are explicit; the exact meaning of
/// the `0x80137510` latch is outside this lane.
pub unsafe fn sledge_bro_start_quake_on_grounded_players_80a740a0(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let act = DActor::at(actor);
    let mut slot = 0usize;
    while slot < 4 {
        crate::game::layouts::DaEnHimanBros::at(actor).set_quake_slots_at_u8(slot as usize, 0);

        let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
        let player_act = DActor::at(player as usize);
        if player != 0
            && call1(D_BC_IS_FOOT, player_act.bc().addr) != 0
            && player_act.unk_349() == act.unk_349()
        {
            call2(D_AC_PY_START_QUAKE_ACTION, player as u32, 0);
            bros.set_player_latch_timer(0x78);
            crate::game::layouts::DaEnHimanBros::at(actor).set_quake_slots_at_u8(slot as usize, 1);
        }

        slot += 1;
    }
}

/// Ends the quake action on each player whose quake_slots entry is set.
///
/// # Original
/// - Ghidra: `FUN_80a74140` at `0x80A74140` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74140_FUN_80a74140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning the four slot bytes at `+0x694`.
///
/// # Side effects
/// Up to four release calls.
///
/// # Safety
/// The player table must be valid; `+0x694..+0x697` must be readable.
///
/// # Confidence
/// medium - the loop and guard are explicit; `0x80137650` is printed without
/// arguments and receives the player here by inference.
pub unsafe fn sledge_bro_end_quake_on_latched_players_80a74140(actor: usize) {
    let mut slot = 0usize;
    while slot < 4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32);
        if player != 0 && crate::game::layouts::DaEnHimanBros::at(actor).quake_slots_at_u8(slot as usize) != 0 {
            // inferred: the fetched player is the only candidate receiver.
            call1(D_AC_PY_END_QUAKE_ACTION, player);
        }
        slot += 1;
    }
}

/// Puts out the landing smoke at a given point, provided the actor is on the ground. The effect
/// name depends on the ground type.
///
/// # Original
/// - Ghidra: `FUN_80a74410` at `0x80A74410` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74410_FUN_80a74410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning the `+0x1EC` probe.
/// * `point` - two readable words: x and y.
///
/// # Side effects
/// May spawn one effect.
///
/// # Safety
/// `point` must have eight readable bytes; the probe must be valid.
///
/// # Confidence
/// high - both names, the constants and the branch are explicit.
pub unsafe fn sledge_bro_landing_smoke_at_point_80a74410(actor: usize, point: usize) {
    let act = DActor::at(actor);
    // 0x80A74440..0x80A74454: both triples are the original's frame slots
    // (`sp+0x14` and `sp+0x8`), written before the foot probe.
    let position = GuestLocal::at_frame(0x14, [
        platform::read_u32(point),
        platform::read_u32(point + 4),
        platform::read_u32(rel(DAT_80B2DC98)),
    ]);
    let _ = position.as_ptr();
    let scale = GuestLocal::at_frame(0x8, [ro_u32(STR_FFF); 3]);
    let _ = scale.as_ptr();

    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        let kind = call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16 as i16;
        let name = if kind == 0xC {
            rel(STR_WM_EN_SNDLANDSMK_S)
        } else {
            rel(STR_WM_EN_LANDSMOKE_S)
        };
        call5(
            M_EF_CREATE_EFFECT,
            name as u32,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
    }
}

/// Puts out the landing smoke at landing_pos. The effect name depends on the ground type.
///
/// # Original
/// - Ghidra: `FUN_80a744d0` at `0x80A744D0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a744d0_FUN_80a744d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the saved x at `+0x6B0` and y at `+0xB0`.
///
/// # Side effects
/// Spawns one effect.
///
/// # Safety
/// The actor and its `+0x1EC` probe must be valid.
///
/// # Confidence
/// high - the two names, the constants and the branch are explicit.
pub unsafe fn sledge_bro_landing_smoke_at_landing_pos_80a744d0(actor: usize) {
    let bros = DaEnHimanBros::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let position = GuestLocal::new([
        bros.landing_pos().x().to_bits(),
        body.pos().y().to_bits(),
        platform::read_u32(rel(DAT_80B2DC98)),
    ]);
    let scale = GuestLocal::new([platform::read_u32(rel(DAT_80B2DCA0)); 3]);

    let kind = call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16 as i16;
    let name = if kind == 0xC {
        rel(STR_WM_EN_SNDLANDSMK)
    } else {
        rel(STR_WM_EN_LANDSMOKE)
    };
    call5(
        M_EF_CREATE_EFFECT,
        name as u32,
        0,
        position.as_ptr() as u32,
        0,
        scale.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 102b. `daEnHimanBros_c` jump-clip block (`0x80A74570..0x80A754B0`)
// ---------------------------------------------------------------------------

/// Plays a named clip on the model with the given blend time and attach flag, then sets its
/// playback rate to 1.
///
/// # Original
/// - Ghidra: `FUN_80a74570` at `0x80A74570` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74570_FUN_80a74570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `blend` - frame value handed to the blend helper `0x80169F80`.
/// * `actor` - actor whose model is at `+0x540` and holders at `+0x544`/
///   `+0x584`.
/// * `clip` - NUL-terminated clip name looked up on the model.
/// * `flag` - fourth argument of the attach helper `0x801651F0`.
///
/// # Side effects
/// Rebinds the animation holder and writes its rate.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the four call shapes bind every argument, including the `double`
/// that the export types as `undefined8`.
pub unsafe fn sledge_bro_play_clip_with_blend_80a74570(blend: f64, actor: usize, clip: usize, flag: u32) {
    let bros = DaEnHimanBros::at(actor);
    let mut animation = GuestLocal::new([0u32; 1]);
    animation[0] = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnHimanBros::OFFSET_RES_FILE) as u32, clip as u32);

    call4(
        ANM_CHR_SET_ANM,
        bros.anim_addr(),
        bros.model().addr,
        animation.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        blend,
        bros.model().addr,
        bros.anim_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        bros.anim_addr(),
    );
}
