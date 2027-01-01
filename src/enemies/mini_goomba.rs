//! daEnBeansKuribo_c: the kuriboMini bean Goomba enemy (unit mini_goomba), a dEn_c with a 0x618-byte object.
//! Four states: Walk, Turn, Around and DieFall, registered by register_beans_kuribo_states.
//! Walk (init da_en_beans_kuribo_initialize_state_walk, step da_en_beans_kuribo_execute_state_walk) bounces three times, then pauses; it switches to Turn on a side change or a wall.
//! Turn (step da_en_beans_kuribo_execute_state_turn) switches back to Walk when its band test passes.
//! Around (init da_en_beans_kuribo_initialize_state_around, step da_en_beans_kuribo_execute_state_around) hops and orbits the player on an eight-unit circle, claims a stage pad and releases it.
//! Start at da_en_beans_kuribo_c_class_init_80a0d350 for construction, mini_goomba_create_model_and_walk_anim_80a0ddd0 for the model, and da_en_beans_kuribo_execute_state_around for the orbit step.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl8042C1B0};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaEnBeansKuribo};
use crate::game::layouts::{BeansKuriboHit, DActorMultiState, DBase, DEn};

/// `daPlBase_c::onFollowMameKuribo( void )`.
const DA_PL_BASE_ON_FOLLOW_MAME_KURIBO: usize = 0x8005_7C40;
/// `daPlBase_c::getFollowMameKuribo( void )`.
const DA_PL_BASE_GET_FOLLOW_MAME_KURIBO: usize = 0x8005_7CC0;
/// `dAcPyKey_c::triggerDown( void ) const`.
const D_AC_PY_KEY_TRIGGER_DOWN: usize = 0x8005_E540;
/// `dAcPyKey_c::triggerLeft( void ) const`.
const D_AC_PY_KEY_TRIGGER_LEFT: usize = 0x8005_E550;
/// `dAcPyKey_c::triggerRight( void ) const`.
const D_AC_PY_KEY_TRIGGER_RIGHT: usize = 0x8005_E560;
/// `dAcPyKey_c::triggerTwo( void ) const`.
const D_AC_PY_KEY_TRIGGER_TWO: usize = 0x8005_E570;
/// `dAcPyKey_c::triggerOne( void ) const`.
const D_AC_PY_KEY_TRIGGER_ONE: usize = 0x8005_E590;
/// `dAcPyKey_c::triggerShakeJump( void ) const`.
const D_AC_PY_KEY_TRIGGER_SHAKE_JUMP: usize = 0x8005_E780;
/// `dBeansKuriboMng_c::getBeansKuriboRandamInfo( fBaseID_e, int, unsigned short, signed char )`.
const D_BEANS_KURIBO_MNG_GET_BEANS_KURIBO_RANDAM_INFO: usize = 0x8007_6DC0;
/// `dQuake_c::startShock( signed char, dQuake_c::TYPE_SHOCK_e, int, int, bool )`.
const D_QUAKE_START_SHOCK: usize = 0x800D_8B00;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0_4: usize = EN112_DAT_80B34DC0;
const F_1: usize = EN112_DAT_80B2AD58;
const F_0: u32 = EN112_DAT_80B2AD18;
const STATE_TURN: usize = EN112_STATE_80B6EE58;
const F_1_5: u32 = EN112_DAT_80B34DC4;
const F_2_5: u32 = EN112_DAT_80B34DC8;
const F_0_4_2: usize = EN112_DAT_80B2AD5C;
const STATE_WALK: usize = EN112_STATE_80B6EE18;
const F_4: usize = W133_DAT_80B2AD10;
const F_0_15: usize = W133_DAT_80B2AD60;
const F_0_2: usize = W142_F32_80B2AD18;
const F_0_003906: usize = W142_F32_80B2AD64;
const F_8: usize = W142_F32_80B2AD68;
const STATE_WALK_2: u32 = 0x80B6_EE18;
const STR_DA_EN_BEANS_KURIBO_C_STATE_ID_WALK: u32 = 0x80B3_5130;
const STATE_TURN_2: u32 = 0x80B6_EE58;
const STR_DA_EN_BEANS_KURIBO_C_STATE_ID_TURN: u32 = 0x80B3_5150;
const STATE_AROUND: u32 = 0x80B6_EE98;
const STR_DA_EN_BEANS_KURIBO_C_STATE_ID_AROUND: u32 = 0x80B3_5170;
const STR_DA_EN_BEANS_KURIBO_C_STATE_ID_DIE_FALL: u32 = 0x80B3_5194;
const STATE_AROUND_2: usize = EN112_DAT_80B6EE98;
const F_NEG_3: u32 = EN112_DAT_80B2AD20;
const F_3: u32 = EN112_DAT_80B2AD1C;
const F_3_2: u32 = EN112_DAT_80B2AD3C;
const F_NEG_4: u32 = EN112_DAT_80B2AD40;
const F_NEG_0_1875: u32 = EN112_DAT_80B2AD44;
const STR_KURIBO_MINI: usize = EN112_NAME_KURIBOMINI;
const STR_G3D_KURIBO_MINI_BRRES: usize = EN112_PATH_KURIBOMINI;
const STR_WALK: usize = EN112_NAME_80B34DFC;
const F_60: usize = EN112_DAT_80B34DCC;
const F_3_3: usize = EN112_DAT_80B34DD4;
const F_8_2: usize = EN112_DAT_80B34DD0;


/// Initialises the Walk state: sets the horizontal speed to plus or minus 0.4 by facing, sets the
/// animation rate to 1.0, and clears bounce_count, side_check and the pause timer.
///
/// # Original
/// - Ghidra: `FUN_80a0e190` at `0x80A0E190` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e190_FUN_80a0e190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x348` side byte, `+0x584` animation
///   holder, `+0x5F0`/`+0x60C` counters, `+0x500` timer.
///
/// # Side effects
/// Writes `+0xE8` (positive or negated `0x80B34DC0`), rewinds `+0x584`, clears
/// `+0x5F0`, `+0x60C` and `+0x500`.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - the side test, the negation and the four stores are literal.
pub unsafe fn da_en_beans_kuribo_initialize_state_walk(actor: usize) {
    let kuribo = DaEnBeansKuribo::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if act.facing() == 0 {
        body.speed().set_x(ro_f32(F_0_4));
    } else {
        body.speed().set_x(-ro_f32(F_0_4));
    }
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        kuribo.anm_addr(),
    );
    kuribo.set_bounce_count(0 as i32);
    kuribo.set_side_check(0);
    en.set_timer_0(0);
}

/// Runs the Walk step. On ground contact it first handles a pending side_check: if the facing has
/// changed it switches to Turn. Otherwise it counts a bounce in bounce_count, sets the vertical
/// speed to 1.5, or to 2.5 on the third bounce, which also resets the count, sets side_check and
/// arms the 60-frame pause timer. A wall contact also switches to Turn. The body is then committed
/// and the shared update runs.
///
/// # Original
/// - Ghidra: `FUN_80a0e220` at `0x80A0E220` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e220_FUN_80a0e220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x45D` blocks the counter.
///
/// # Side effects
/// Writes `+0xEC`, `+0x5F0`, `+0x500`, `+0x60C`; may switch state twice.
///
/// # Safety
/// `actor + 0x1EC` must be a live sub-object and the vtable valid.
///
/// # Confidence
/// medium - the flow is literal; the state and side roles are inferred.
pub unsafe fn da_en_beans_kuribo_execute_state_walk(actor: usize) {
    let kuribo = DaEnBeansKuribo::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(rel(F_0) as usize));
        if kuribo.side_check() != 0 {
            let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr);
            kuribo.set_side_check(0);
            if act.facing() as u32 != side {
                switch_state(actor, rel(STATE_TURN));
                return;
            }
        }
        if en.timer_0() == 0 && !en.in_water() {
            let count = ((kuribo.bounce_count() as u32) as i32) + 1;
            kuribo.set_bounce_count((count as u32) as i32);
            if count < 3 {
                body.speed().set_y(read_f32(rel(F_1_5) as usize));
            } else {
                body.speed().set_y(read_f32(rel(F_2_5) as usize));
                kuribo.set_bounce_count(0 as i32);
                en.set_timer_0(0x3C);
                kuribo.set_side_check(1);
            }
        }
    }

    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        switch_state(actor, rel(STATE_TURN));
    }
    call_indirect_80a0def0(actor);
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_0_4_2) as f64,
        actor as u32,
        body.pos().addr,
    );
}

/// Runs the Turn step: runs both base updates and the ground query, switches to Walk when the band
/// test passes, then commits the body and runs the shared update.
///
/// # Original
/// - Ghidra: `FUN_80a0e3b0` at `0x80A0E3B0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e3b0_FUN_80a0e3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Runs both base updates, the [`mini_goomba_check_foot_and_wall_zero_speed_y_if_grounded_80a0e0f0`] ground query, the
/// `0x80097B30` band test, the holder commit and the position snap; may switch
/// to `0x80B6EE18`.
///
/// # Safety
/// The `+0x1EC` and `+0x544` sub-objects must be live.
///
/// # Confidence
/// medium - the calls are literal; the band test's two data words are not
/// identified by the export.
pub unsafe fn da_en_beans_kuribo_execute_state_turn(actor: usize) {
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    platform::in_frame(rel(0x80A0_E0F0u32), || mini_goomba_check_foot_and_wall_zero_speed_y_if_grounded_80a0e0f0(actor));
    if call3(
        FN_80097B30,
        actor as u32,
        EN112_DAT_8042C1A4 as u32,
        EN112_DAT_8042C1A8 as u32,
    ) != 0
    {
        switch_state(actor, rel(STATE_WALK));
    }
    call_indirect_80a0def0(actor);
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_0_4_2) as f64,
        actor as u32,
        body.pos().addr,
    );
}

/// Initialises the Around state: releases the collision area, and stores the smaller of two
/// absolute height gaps in hop_height, one between the actor and the player, the other between the
/// actor and a probe point above the player. It claims the stage pad for the player slot, sets
/// hop_velocity to 0.15, zeroes the orbit angle, the hop direction and the counters, then starts
/// the screen shock for the player slot.
///
/// # Original
/// - Ghidra: `FUN_80a0e450` at `0x80A0E450` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e450_FUN_80a0e450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x614` is the signed player index, `+0x5E8` the
///   running minimum height difference, `+0x610` the pad word, `+0x5EC` and
///   `+0x5F4..+0x608` the timer/velocity block, `+0x148` the collision area.
///
/// # Side effects
/// Unregisters the collision area, stores the smaller of two absolute height
/// differences in `+0x5E8`, re-queries the pad, zeroes the eight tail fields
/// and calls `0x80A0E160`.
///
/// # Safety
/// `0x8005F900` must resolve for the stored player index and the returned
/// actor's class vtable must be live.
///
/// # Confidence
/// high - the two absolute differences, the smaller-of comparison, the pad
/// query and the eight unconditional stores are literal; the dead stack copies
/// of the position are not reproduced.
pub unsafe fn da_en_beans_kuribo_initialize_state_around(this: usize) {
    let kuribo = DaEnBeansKuribo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(D_CC_RELEASE, act.cc().addr);

    // observed: `lbz` + `extsb` of `+0x614`, then `0x8005F900(index)`.
    let index = (kuribo.player_slot() as i8) as i32 as u32;
    let player = call1(DA_PY_MNG_GET_PLAYER, index) as usize;

    let player_y = DBaseActor::at(player).pos().y();
    let mut best = (player_y - body.pos().y()).abs();
    kuribo.set_hop_height(best);

    // observed: the `+0x3C0` slot of the player's class vtable (`+0x60`) is
    // called with `r3 = player`.
    let probe = call1(vmethod(player, 0x60, 0x3C0), player as u32) as usize;
    let near = ((read_f32(probe + 4) - ro_f32(F_4)) - player_y).abs();
    if best >= near {
        best = near;
        kuribo.set_hop_height(best);
    }

    let pad = call3(
        W133_FN_80076D70,
        platform::read_u32(W133_PTR_80429DC0),
        platform::read_u32(this),
        index,
    );
    kuribo.set_pad_id(pad as u16);
    kuribo.set_hop_dir(0);
    kuribo.set_hop_velocity(ro_f32(F_0_15));
    kuribo.set_orbit_angle(0);
    kuribo.set_claim_count(0 as i32);
    kuribo.set_button_bits(0);
    kuribo.set_press_count(0 as i32);
    kuribo.set_last_button_bits(0);
    kuribo.set_change_count(0 as i32);
    kuribo.set_stomp_timer(0 as i32);

    call1(rel(W133_FN_80A0E160), this as u32);
}

// --- 124a. `daEnBeansKuribo_c` orbit/hop step -------------------------------

/// Runs the Around step. It advances hop_height by hop_velocity and bounces it between the
/// player-relative gap and 0.0, flipping hop_dir and negating hop_velocity at each bounce. It then
/// places the actor on an eight-unit circle around the player, advancing orbit_angle by 0x400 per
/// frame. A mode taken from the player's scratch word, together with player status flags, decides
/// whether the pad is claimed through claim_count, and a flag leads to facing the actor toward the
/// player, copying the attack record, and on flag 2 giving the score. The claimed pad is then
/// released, and the body is committed.
///
/// # Original
/// - Ghidra: `FUN_80a0e580` at `0x80A0E580` (968 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e580_FUN_80a0e580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnBeansKuribo_c` actor; `+0x000` is the owner handle,
///   `+0x0AC/0x0B0/0x0B4` the position, `+0x100/0x102/0x104` the `s16` angles,
///   `+0x348` the side byte, `+0x510` the animation holder, `+0x5E8` the hop
///   height, `+0x5EC` the hop velocity, `+0x5F4` the pad counter, `+0x610` the
///   pad id (`0xFFFF` = none), `+0x612` the orbit angle, `+0x614` the `s8`
///   player slot and `+0x615` the hop-direction flip.
///
/// # Side effects
/// Writes the position, the angles, `+0x348`, `+0x5E8`/`+0x5EC`, `+0x5F4`,
/// `+0x610`, `+0x612` and `+0x615`; plays cues `0x1FC` and `0x1FA`; may claim
/// and release a stage pad and push one animation pose.
///
/// # Safety
/// The player slot must be live (the body dereferences the player's vtable and
/// position without a null test), and the two manager globals plus the player
/// vtable slots `0x3C0`/`0x3D4` must be valid.
///
/// # Confidence
/// high - the hop ping-pong, the `0x400` orbit steps, the `8.0` radius, the
/// three-band contact word and every call argument are literal in the export;
/// the two `qr3` loads are the pinned u16 widening.
pub unsafe fn da_en_beans_kuribo_execute_state_around(this: usize) {
    let kuribo = DaEnBeansKuribo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let owner = platform::read_u32(this);
    let slot = kuribo.player_slot() as i8;
    let player = call1(DA_PY_MNG_GET_PLAYER, slot as i32 as u32) as usize;
    let px = DBaseActor::at(player).pos().x();
    let py = DBaseActor::at(player).pos().y();
    let pz = DBaseActor::at(player).pos().z();

    // 1. hop integrator + target height.
    kuribo.set_hop_height(kuribo.hop_height() + kuribo.hop_velocity());
    // observed: `lwz r12,0x60(r3)`: the actor's vtable at `+0x60`.
    let probe = w144_actor_vcall(player as u32, 0x3C0) as usize;
    let qy = read_f32(probe + 4) - ro_f32(F_4);
    let dy = (qy - py).abs();
    let hop = kuribo.hop_height();
    if hop >= dy {
        kuribo.set_hop_height(dy);
        kuribo.set_hop_dir(kuribo.hop_dir() ^ 1);
        kuribo.set_hop_velocity(-kuribo.hop_velocity());
    } else if hop < ro_f32(F_0_2) {
        kuribo.set_hop_height(ro_f32(F_0_2));
        kuribo.set_hop_dir(kuribo.hop_dir() ^ 1);
        kuribo.set_hop_velocity(-kuribo.hop_velocity());
    }

    // 2. orbit around the player.
    body.angle().set_y((body.angle().y().wrapping_add(0x400) as u16) as i16);
    let orbit = ((kuribo.orbit_angle() as u16) as i16).wrapping_add(0x400);
    kuribo.set_orbit_angle((orbit as u16) as i16);
    let y = py + kuribo.hop_height();
    let a = w142_qr3_u16(this + 0x612) * ro_f32(F_0_003906);
    body.pos().set_x(px + ro_f32(F_8) * w141_cos16(a));
    let a = w142_qr3_u16(this + 0x612) * ro_f32(F_0_003906);
    let z = pz + ro_f32(F_8) * w141_sin16(a);
    body.pos().set_y(y);
    body.pos().set_z(z);

    // 3. contact mode, pad bookkeeping and the touch cue.
    let scratch = call1(DA_PL_BASE_GET_FOLLOW_MAME_KURIBO, player as u32);
    let mode = if scratch.wrapping_sub(4) < 5 {
        2
    } else if (scratch as i32) > 8 {
        3
    } else {
        1
    };
    let _ = call1(DA_PL_BASE_ON_FOLLOW_MAME_KURIBO, player as u32);
    // observed: `0x8006A4B0` fills two floats at `r1+0x18` (and later at
    // `r1+0x10`), the original's own slots.
    let pos = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0f32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, pos.as_mut_ptr() as u32, body.pos().addr);
    let _ = call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1FC,
        owner,
        pos.as_mut_ptr() as u32,
        0,
    );

    // 4. flag word.
    let mut flags = 0u32;
    if call2(DA_PL_BASE_IS_STATUS, player as u32, 4) != 0 {
        flags = 3;
    }
    let world = call1(D_AC_PY_GET_RIDE_PLAYER, player as u32);
    if world != 0 && call2(DA_PL_BASE_IS_STATUS, world, 0x2B) != 0 {
        flags = 1;
    }
    if call2(DA_PL_BASE_IS_STATUS, player as u32, 0x1D) != 0 {
        flags = 1;
    }
    if call1(D_AC_PY_KEY_TRIGGER_SHAKE_JUMP, (player + 0xEA4) as u32) != 0
        || platform::in_frame(rel(0x80A0_DF00u32), || mini_goomba_is_button_count_limit_reached_after_update_80a0df00(this, player)) != 0
    {
        let pad = kuribo.pad_id() as u32;
        if call5(
            D_BEANS_KURIBO_MNG_GET_BEANS_KURIBO_RANDAM_INFO,
            platform::read_u32(W142_PTR_80429DC0),
            owner,
            scratch,
            pad,
            slot as i32 as u32,
        ) != 0
        {
            flags = 1;
        } else {
            let count = (kuribo.claim_count() as u32);
            kuribo.set_claim_count((count.wrapping_add(1)) as i32);
            if (count.wrapping_add(1) as i32) >= mode {
                flags = 1;
            }
        }
    }

    if w144_actor_vcall(player as u32, 0x3D4) != 0 {
        flags = 2;
    }
    if flags == 0 {
        call_indirect_80a0def0(this);
        return;
    }

    // 5. side byte, pose push and release.
    act.set_facing(if body.pos().x() >= px { 0 } else { 1 });
    platform::in_frame(rel(0x80A0_DCC0u32), || mini_goomba_fill_death_record_and_release_cc_80a0dcc0(this, player));
    if flags == 2 {
        let anim = call2(
            D_EN_COMBO_GET_COMBO_SCORE,
            (this + 0x510) as u32,
            call1(D_EN_COMBO_CALC_PL_STAR_CNT, player as u32),
        );
        let _ = call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            this as u32,
            anim,
            slot as i32 as u32,
        );
    }
    let pos = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0f32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, pos.as_mut_ptr() as u32, body.pos().addr);
    let _ = call4(SND_OBJCT_CMN_EMY_START_SOUND, platform::read_u32(ENEMY_SOUND), 0x1FA, pos.as_mut_ptr() as u32, 0);
    let pad = kuribo.pad_id();
    if pad != 0xFFFF {
        let _ = call2(W142_FN_80076FB0, platform::read_u32(W142_PTR_80429DC0), pad as u32);
    }
    kuribo.set_pad_id(0xFFFF);
    call_indirect_80a0def0(this);
}


// ===========================================================================
// 2. State tables
//
// Every function below runs once during module/actor initialisation and leaves
// its records in the global list at 0x80B6E500. Ghidra emits a call to
// 0x802DCDxx at the start and end of each table; those are the *prologue and
// epilogue save blocks* of the function itself (the C bodies only spill
// r22..r31), not real calls, so they are omitted here.
// ===========================================================================

/// Registers the four kuriboMini states, Walk, Turn, Around and DieFall, each with its state
/// record, name, parameter block and free callback. DieFall also takes an extra value.
///
/// # Original
/// - Ghidra: `FUN_80a0eb10` at `0x80A0EB10` (852 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0eb10_FUN_80a0eb10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and four link nodes; pushes each onto the
/// global state list.
///
/// # Safety
/// Writable BSS and data; the state parameter blocks must be readable.
///
/// # Confidence
/// high - all four names appear verbatim in the state strings.
pub unsafe fn register_beans_kuribo_states() {
    register_state(
        rel(0x80B6_EE08),
        rel(STATE_WALK_2 as usize),
        rel(STR_DA_EN_BEANS_KURIBO_C_STATE_ID_WALK as usize),
        rel(0x80B3_51EC),
        rel(0x80B3_50A0),
        rel(0x80A0_EE70),
        None,
    );
    register_state(
        rel(0x80B6_EE48),
        rel(STATE_TURN_2 as usize),
        rel(STR_DA_EN_BEANS_KURIBO_C_STATE_ID_TURN as usize),
        rel(0x80B3_51EC),
        rel(0x80B3_50C4),
        rel(0x80A0_EE70),
        None,
    );
    register_state(
        rel(0x80B6_EE88),
        rel(STATE_AROUND as usize),
        rel(STR_DA_EN_BEANS_KURIBO_C_STATE_ID_AROUND as usize),
        rel(0x80B3_51EC),
        rel(0x80B3_50E8),
        rel(0x80A0_EE70),
        None,
    );
    register_state(
        rel(0x80B6_EEC8),
        rel(0x80B6_EED4),
        rel(STR_DA_EN_BEANS_KURIBO_C_STATE_ID_DIE_FALL as usize),
        rel(0x80B3_51B8),
        rel(0x80B3_510C),
        rel(0x80A0_EED0),
        Some(call0_ret_u32(rel(0x80A0_EF30))),
    );
}

/// Constructs one kuriboMini actor: allocates it, runs the base constructor, sets its class vtable,
/// creates the heap allocator, the body model, the animation holder and the allocator, and clears
/// the owner words. Returns the actor, or 0 when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a0d350` at `0x80A0D350` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d350_FUN_80a0d350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x618` bytes and writes the vtable and the offsets listed above.
///
/// # Safety
/// The allocator, the base constructor and all five holder initialisers must be
/// callable.
///
/// # Confidence
/// high - the allocation size, the class vtable and every store are literal.
pub unsafe fn da_en_beans_kuribo_c_class_init_80a0d350() -> usize {
    let object = call1(F_BASE_NW, 0x618) as usize;
    let kuribo = DaEnBeansKuribo::at(object);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(EN83_VT_80B34E08));
        call1(D_HEAP_ALLOCATOR_CT, kuribo.heap_alloc_addr());
        platform::write_u32(kuribo.res_file_addr() as usize, 0);
        call1(MDL_CT, (object + 0x544) as u32);
        call1(FANM_CT, kuribo.anm_addr());
        platform::write_u32(kuribo.anm_addr() as usize, rel(EN83_VT_80B330E0));
        kuribo.set_unk_5bc(ANM_BASE_VTABLE as u32);
        kuribo.set_unk_5c0(0);
        kuribo.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, kuribo.allocator_addr());
        kuribo.set_unk_5bc(EN83_WORD_80329548);
        kuribo.set_unk_5e4(0);
    }
    object
}

// --- `0x80A0EE70..0x80A0F220`: a single-producer copy of the shell. ---

/// Destroys one object of this family if it is not null and returns it. When the mode is positive
/// it also frees the memory.
///
/// # Original
/// - Ghidra: `FUN_80a0ee70` at `0x80A0EE70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ee70_FUN_80a0ee70.c`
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
/// Calls `0x8015F800(this, 0)` and, for a positive `mode`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - guard, both calls and the returned pointer are literal.
pub unsafe fn s_f_state_id_da_en_beans_kuribo_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Second copy of the destructor s_f_state_id_da_en_beans_kuribo_destruct, with the same behaviour.
///
/// # Original
/// - Ghidra: `FUN_80a0eed0` at `0x80A0EED0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0eed0_FUN_80a0eed0.c`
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
/// Same two calls as [`s_f_state_id_da_en_beans_kuribo_destruct`].
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - byte-identical body to [`s_f_state_id_da_en_beans_kuribo_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_beans_kuribo_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Returns the fixed shared record that is passed as DieFall's extra value.
///
/// # Original
/// - Ghidra: `FUN_80a0ef30` at `0x80A0EF30` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ef30_FUN_80a0ef30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the returned constant is the whole body.
pub unsafe fn get_en83_word_80a0ef30() -> u32 {
    EN83_WORD_80357BF4
}

/// Walks a chain of linked objects through their first links. It returns the object before the
/// first link whose predicate matches, checking five links at a time and continuing the walk past
/// them.
///
/// # Original
/// - Ghidra: `FUN_80a0f020` at `0x80A0F020` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f020_FUN_80a0f020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The matching object, or the recursive result past five links.
///
/// # Side effects
/// Virtual calls only.
///
/// # Safety
/// Every link and its vtable must be readable.
///
/// # Confidence
/// high - the unrolled window, the predicate slot and the recursion are
/// literal.
pub unsafe fn mini_goomba_find_before_matching_link_80a0f020(mut object: usize) -> usize {
    // observed: five inlined predicate checks followed by one recursion.
    for _ in 0..5 {
        let child = platform::read_u32(object + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = platform::read_u32(object + 0x30) as usize;
    }
    platform::in_frame(rel(0x80A0_F020u32), || mini_goomba_find_before_matching_link_80a0f020(object))
}

/// Name predicate: returns true when the part of the given name after its colon equals the part of
/// the object's own name after its colon.
///
/// # Original
/// - Ghidra: `FUN_80a0f100` at `0x80A0F100` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f100_FUN_80a0f100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through virtual slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// One virtual call and two string-helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated; the object's vtable must be readable.
///
/// # Confidence
/// medium - the flow is literal, but the two string helpers are identified by
/// their call shape rather than by name.
pub unsafe fn s_f_state_id_da_en_beans_kuribo_is_same_name(object: usize, name: usize) -> bool {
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

/// Forwards to a shared interface call on the second object, passing the second object twice and
/// the first object as the interface holder.
///
/// # Original
/// - Ghidra: `FUN_80a0f1c0` at `0x80A0F1C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f1c0_FUN_80a0f1c0.c`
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
pub unsafe fn s_f_state_id_da_en_beans_kuribo_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second forwarder of s_f_state_id_da_en_beans_kuribo_execute_state, using a different interface slot.
///
/// # Original
/// - Ghidra: `FUN_80a0f1f0` at `0x80A0F1F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f1f0_FUN_80a0f1f0.c`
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
/// low - identical to [`s_f_state_id_da_en_beans_kuribo_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_beans_kuribo_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Rebuilds the actor's model matrix from its position and its three angles, sets the body model's
/// local matrix, scale and calc, and commits the body holder. Returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a0d5b0` at `0x80A0D5B0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d5b0_FUN_80a0d5b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x7C` matrix, `+0x544` holder, `+0x464`
///   the scale triple.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Rewrites `+0x7C` and the `+0x544` holder.
///
/// # Safety
/// The actor's matrix and holder must be constructed.
///
/// # Confidence
/// high - every call, argument and store is literal.
pub unsafe fn da_en_beans_kuribo_draw_80a0d5b0(actor: usize) -> u32 {
    let kuribo = DaEnBeansKuribo::at(actor);
    let en = DEn::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([0u32; 3]);
    position[0] = body.pos().x().to_bits();
    position[1] = body.pos().y().to_bits();
    position[2] = body.pos().z().to_bits();

    let mut angles = GuestLocal::new([0u16; 3]);
    angles[0] = body.angle().x() as u16;
    angles[1] = body.angle().y() as u16;
    angles[2] = body.angle().z() as u16;
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        body.matrix_addr(),
    );

    let mut single = GuestLocal::new([0u16; 1]);
    single[0] = angles[1];
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        single.as_mut_ptr() as u32,
    );
    single[0] = angles[0];
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        single.as_mut_ptr() as u32,
    );
    single[0] = angles[2];
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        single.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, (actor + 0x544) as u32, body.matrix_addr());

    let mut scale = GuestLocal::new([0u32; 3]);
    scale[0] = en.boyo_scale().x().to_bits();
    scale[1] = en.boyo_scale().y().to_bits();
    scale[2] = en.boyo_scale().z().to_bits();
    call2(
        SCN_LEAF_SET_SCALE,
        (actor + 0x544) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, (actor + 0x544) as u32, 0);

    let holder = kuribo.body_mdl() as usize;
    call1(platform::read_u32(holder + 0x14) as usize, (actor + 0x544) as u32);
    1
}

/// Plays sound effect 0x1F9 at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a0d8a0` at `0x80A0D8A0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d8a0_FUN_80a0d8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0xAC` is its position.
///
/// # Side effects
/// Packs the position and plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - the event id and the argument order are literal.
pub unsafe fn mini_goomba_play_sound_1f9_80a0d8a0(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut vector = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1F9,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Plays sound effect 0x1FA at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a0d8f0` at `0x80A0D8F0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d8f0_FUN_80a0d8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - one event id, three literal arguments.
pub unsafe fn mini_goomba_play_sound_1fa_80a0d8f0(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut vector = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Second copy of mini_goomba_play_sound_1fa_80a0d8f0: plays sound effect 0x1FA at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a0d940` at `0x80A0D940` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d940_FUN_80a0d940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - byte-identical to [`mini_goomba_play_sound_1fa_80a0d8f0`].
pub unsafe fn mini_goomba_play_sound_1fa_80a0d940(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut vector = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Third copy of mini_goomba_play_sound_1fa_80a0d8f0: plays sound effect 0x1FA at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a0d990` at `0x80A0D990` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d990_FUN_80a0d990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - byte-identical to [`mini_goomba_play_sound_1fa_80a0d8f0`].
pub unsafe fn mini_goomba_play_sound_1fa_80a0d990(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut vector = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Fourth copy of mini_goomba_play_sound_1fa_80a0d8f0: plays sound effect 0x1FA at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a0d9e0` at `0x80A0D9E0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d9e0_FUN_80a0d9e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - byte-identical to [`mini_goomba_play_sound_1fa_80a0d8f0`].
pub unsafe fn mini_goomba_play_sound_1fa_80a0d9e0(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut vector = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Contact handler: asks the body holder for its hit record and queries that record against a fixed
/// state value. When the query reports no match it forwards the contact to the hit callback.
/// Returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a0da30` at `0x80A0DA30` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0da30_FUN_80a0da30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x394` is the state holder.
/// - `first`, `second` - the two words forwarded unchanged.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x800A0150` when the state query is negative.
///
/// # Safety
/// The `+0x394` holder and its vtable must be live.
///
/// # Confidence
/// medium - the double dispatch is literal; the meaning of `0x80B6EE98` is not
/// established by the export.
pub unsafe fn mini_goomba_forward_to_800a0150_if_not_around_state_80a0da30(actor: usize, first: u32, second: u32) -> u32 {
    let multi = DActorMultiState::at(actor);
    let holder = multi.state_mgr_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    let get_record = platform::read_u32(vtable + 0x28) as usize;
    let record = call1(get_record, multi.state_mgr_addr()) as usize;

    let record_vtable = platform::read_u32(record) as usize;
    let query = platform::read_u32(record_vtable + 0x14) as usize;
    if call2(query, record as u32, rel(STATE_AROUND_2) as u32) == 0 {
        call3(EN112_FN_800A0150, actor as u32, first, second);
    }
    1
}

/// Contact callback: plays sound effect 0x1FB at the actor position, passes the attacker from the
/// contact record to mini_goomba_set_speed_x_by_side_then_switch_state_80a0db40, and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a0dac0` at `0x80A0DAC0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0dac0_FUN_80a0dac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
/// - `other` - unused by the body; kept for the callback signature.
/// - `record` - contact record; the word at `+0x04` is the attacker.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Plays sound event `0x1FB` at the actor position and calls [`mini_goomba_set_speed_x_by_side_then_switch_state_80a0db40`].
///
/// # Safety
/// `record` must be a live contact record.
///
/// # Confidence
/// high - the sound call and the record dereference are literal.
pub unsafe fn mini_goomba_play_sound_1fb_and_call_80a0db40_80a0dac0(actor: usize, _other: u32, record: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let mut vector = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1FB,
        vector.as_mut_ptr() as u32,
        0,
    );
    mini_goomba_set_speed_x_by_side_then_switch_state_80a0db40(actor, BeansKuriboHit::at(record).attacker() as usize);
    1
}

/// Sets the horizontal speed to plus 3.0 when the attacker is left of the actor and to minus 3.0
/// otherwise, then switches the actor to a shared state outside this file.
///
/// # Original
/// - Ghidra: `FUN_80a0db40` at `0x80A0DB40` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0db40_FUN_80a0db40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0xE8` is its vertical speed.
/// - `other` - attacker; only its `+0xAC` height is read.
///
/// # Side effects
/// Writes `+0xE8` and switches state.
///
/// # Safety
/// `other` must be a live actor.
///
/// # Confidence
/// low - the height comparison and the two stores are literal, but the export
/// cannot recover the jump table at `0x80A0DB80`; the tail below is its
/// best-effort reading (a state switch with record `0x80358044`).
pub unsafe fn mini_goomba_set_speed_x_by_side_then_switch_state_80a0db40(actor: usize, other: usize) {
    let body = DBaseActor::at(actor);
    // observed: `fcmpo other.x, actor.x` / `bge`: a NaN takes the `0x80B2AD20` arm.
    if !(DBaseActor::at(other).pos().x() < body.pos().x()) {
        // observed: `lfs`/`stfs`: the float at the address, not the address.
        body.speed().set_x(f32::from_bits(platform::read_u32(rel(F_NEG_3) as usize)));
    } else {
        body.speed().set_x(f32::from_bits(platform::read_u32(rel(F_3) as usize)));
    }
    // observed: the `bctr` at `0x80A0DB80` is the `+0x60` vtable's `+0xD4` tail call.
    switch_state(actor, EN112_DAT_80358044);
}

/// Copies the attack record for the current side into the actor's hit record: a table entry for the
/// side, fixed attack values, the side byte and the attacker's player byte. It then releases the
/// collision area.
///
/// # Original
/// - Ghidra: `FUN_80a0dcc0` at `0x80A0DCC0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0dcc0_FUN_80a0dcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x348` side byte, `+0x414` record.
/// - `other` - attacker whose `vtable +0x6C` getter returns the player byte.
///
/// # Side effects
/// Writes ten words/bytes and resets `+0x148`.
///
/// # Safety
/// `other` must be a live actor with a valid vtable.
///
/// # Confidence
/// medium - every store is literal; the table and record roles are inferred
/// from the attack-record shape shared with the surrounding classes.
pub unsafe fn mini_goomba_fill_death_record_and_release_cc_80a0dcc0(actor: usize, other: usize) {
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let side = act.facing() as usize;
    let first = Tbl8042C1B0::at(EN112_DAT_8042C1B0).arr_0(side);

    let vtable = DBase::at(other).unk_60() as usize;
    let get_player = platform::read_u32(vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
    let player = platform::read_u8(call1(get_player, other as u32) as usize);

    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(first));
    // observed: the words are copied from the 0x80B2AD38 record (`lwzu`/`lwz`
    // into a stack copy, then `stfs`/`stw`), not the record's addresses.
    en.set_death_speed_y(f32::from_bits(platform::read_u32(rel(F_3_2) as usize)));
    en.set_death_fall_limit(f32::from_bits(platform::read_u32(rel(F_NEG_4) as usize)));
    en.set_death_accel(f32::from_bits(platform::read_u32(rel(F_NEG_0_1875) as usize)));
    en.set_death_state(platform::read_u32(rel(EN112_DAT_80B2AD48) as usize));
    en.set_death_unk_428(platform::read_u32(rel(EN112_DAT_80B2AD4C) as usize));
    en.set_death_unk_42c(platform::read_u32(rel(EN112_DAT_80B2AD50) as usize));
    en.set_death_variant(side as u8);
    en.set_death_killer_slot(player);
    call1(D_CC_RELEASE, act.cc().addr);
}

/// Loads the kuriboMini model resource, creates the body model and its walk animation on the heap,
/// applies the animation blend, and finishes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a0ddd0` at `0x80A0DDD0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ddd0_FUN_80a0ddd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `0x618`-byte `kuriboMini` actor built by [`da_en_beans_kuribo_c_class_init_80a0d350`].
///
/// # Side effects
/// Allocates and writes the model, node and clip handles.
///
/// # Safety
/// The resource manager and the three holders must be usable.
///
/// # Confidence
/// high - the resource path, the node name and every holder offset are literal.
pub unsafe fn mini_goomba_create_model_and_walk_anim_80a0ddd0(actor: usize) {
    let kuribo = DaEnBeansKuribo::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        kuribo.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP as usize),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_KURIBO_MINI) as u32,
        rel(STR_G3D_KURIBO_MINI_BRRES) as u32,
    );
    platform::write_u32(kuribo.res_file_addr() as usize, model);

    let resolved = call2(RES_FILE_GET_RES_MDL, kuribo.res_file_addr(), rel(STR_KURIBO_MINI) as u32);
    let mut node_arg = GuestLocal::new([resolved]);
    call6(
        MDL_CREATE,
        (actor + 0x544) as u32,
        node_arg.as_mut_ptr() as u32,
        kuribo.heap_alloc_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (actor + 0x544) as u32);

    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        kuribo.res_file_addr(),
        rel(STR_WALK) as u32,
    );
    let mut node_ptr = GuestLocal::new([resolved]);
    let mut clip_ptr = GuestLocal::new([clip]);
    call5(
        ANM_CHR_CREATE,
        kuribo.anm_addr(),
        node_ptr.as_mut_ptr() as u32,
        clip_ptr.as_mut_ptr() as u32,
        kuribo.heap_alloc_addr(),
        0,
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        kuribo.anm_addr(),
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        (actor + 0x544) as u32,
        kuribo.anm_addr(),
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, kuribo.heap_alloc_addr());
}

/// Commits the body holder through its update slot.
///
/// # Original
/// - Ghidra: `FUN_80a0def0` at `0x80A0DEF0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0def0_FUN_80a0def0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x544` is the body holder.
///
/// # Side effects
/// Everything the holder's virtual commit does.
///
/// # Safety
/// `actor + 0x544` must be a live holder with a valid vtable.
///
/// # Confidence
/// medium - the export drops the object argument; the three frame steps pass
/// the actor in `r3` and the slot is the one the other holders use.
pub unsafe fn call_indirect_80a0def0(actor: usize) {
    let kuribo = DaEnBeansKuribo::at(actor);
    // inferred: Ghidra prints no argument, but `+0x544` is still live in r3.
    let holder = kuribo.body_mdl() as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);
}

/// Stomp counter: reads the six player buttons into a mask and arms stomp_timer at 60 when
/// last_button_bits is clear and a mask is held. It counts presses of one button in press_count and
/// changes of the mask in change_count, and returns 1 when either count reaches its limit, clearing
/// the counters. A timer that reaches 1 clears the block and returns 0.
///
/// # Original
/// - Ghidra: `FUN_80a0df00` at `0x80A0DF00` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0df00_FUN_80a0df00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x5F8`/`+0x5FC`/`+0x600`/`+0x604`/`+0x608`
///   are the counter block.
/// - `player` - player object; its `+0xEA4` input block is queried.
///
/// # Returns
/// `1` when the counter trips, `0` otherwise.
///
/// # Side effects
/// Updates the five counter words and may clear them.
///
/// # Safety
/// `player + 0xEA4` must be a live input block.
///
/// # Confidence
/// medium - the six predicates and the arithmetic are literal; the individual
/// button meanings are not named by the export.
pub unsafe fn mini_goomba_is_button_count_limit_reached_after_update_80a0df00(actor: usize, player: usize) -> u32 {
    let kuribo = DaEnBeansKuribo::at(actor);
    let mut timer = kuribo.stomp_timer();
    if timer != 0 {
        timer = timer.wrapping_sub(1);
        kuribo.set_stomp_timer(timer);
    }

    let mut bits = 0u32;
    if call1(EN112_FN_8005E530, (player + 0xEA4) as u32) != 0 {
        bits = 8;
    }
    if call1(D_AC_PY_KEY_TRIGGER_DOWN, (player + 0xEA4) as u32) != 0 {
        bits |= 4;
    }
    if call1(D_AC_PY_KEY_TRIGGER_LEFT, (player + 0xEA4) as u32) != 0 {
        bits |= 2;
    }
    if call1(D_AC_PY_KEY_TRIGGER_RIGHT, (player + 0xEA4) as u32) != 0 {
        bits |= 1;
    }
    if call1(D_AC_PY_KEY_TRIGGER_ONE, (player + 0xEA4) as u32) != 0 {
        bits |= 0x10;
    }
    if call1(D_AC_PY_KEY_TRIGGER_TWO, (player + 0xEA4) as u32) != 0 {
        bits |= 0x20;
    }

    if kuribo.stomp_timer() == 1 {
        kuribo.set_button_bits(0);
        kuribo.set_press_count(0 as i32);
        kuribo.set_change_count(0 as i32);
        kuribo.set_last_button_bits(0);
        kuribo.set_stomp_timer(0 as i32);
        return 0;
    }
    if bits == 0 {
        return 0;
    }

    let mut fire = false;
    if (kuribo.last_button_bits() as i32) == 0 {
        kuribo.set_stomp_timer(ro_f32(F_60) as i32);
    }
    if (bits & 0x20) != 0 {
        kuribo.set_button_bits(bits);
        let count = kuribo.press_count().wrapping_add(1);
        kuribo.set_press_count(count);
        if ((ro_f32(F_1) + ro_f32(F_3_3)) as i32) <= count {
            fire = true;
        }
    }
    if (bits & kuribo.last_button_bits()) == 0 {
        kuribo.set_last_button_bits(bits);
        let count = kuribo.change_count().wrapping_add(1);
        kuribo.set_change_count(count);
        if ((ro_f32(F_1) + ro_f32(F_8_2)) as i32) <= count {
            fire = true;
        }
    }
    if fire {
        kuribo.set_press_count(0 as i32);
        kuribo.set_button_bits(0);
        kuribo.set_change_count(0 as i32);
        kuribo.set_last_button_bits(0);
        kuribo.set_stomp_timer(0 as i32);
        return 1;
    }
    0
}

/// Ground query for the fall: checks foot contact, zeroes the vertical speed on contact, always
/// releases the wall query, and returns whether the actor touched ground.
///
/// # Original
/// - Ghidra: `FUN_80a0e0f0` at `0x80A0E0F0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e0f0_FUN_80a0e0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x1EC` is the ground sub-object.
///
/// # Returns
/// `1` when the ground query reported a contact, `0` otherwise.
///
/// # Side effects
/// On contact writes `0x80B2AD18` into `+0xEC`, then always releases the query
/// through `0x8006FA40`.
///
/// # Safety
/// `actor + 0x1EC` must be a live sub-object.
///
/// # Confidence
/// high - the two calls and the conditional store are literal.
pub unsafe fn mini_goomba_check_foot_and_wall_zero_speed_y_if_grounded_80a0e0f0(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let hit = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if hit != 0 {
        // `lfs`/`stfs`: the float at `0x80B2AD18`, not its address.
        body.speed().set_y(f32::from_bits(platform::read_u32(rel(F_0) as usize)));
    }
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);
    if hit != 0 {
        1
    } else {
        0
    }
}

/// Starts the screen shock for the actor's player slot.
///
/// # Original
/// - Ghidra: `FUN_80a0e160` at `0x80A0E160` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e160_FUN_80a0e160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x614` is the player byte.
///
/// # Side effects
/// Tail-branches to `0x800D8B00` with `r3 = *(u32*)0x8042A008`,
/// `r4 = (i8)*(u8*)(this+0x614)`, `r5 = 7`, `r6 = 2`, `r7 = 0`, `r8 = 0`.
///
/// # Safety
/// The shared display object must exist.
///
/// # Confidence
/// high - the nine words are decoded from the ELF (the export is
/// `halt_baddata`); `li r5,7` is a literal row and `extsb` is the signed form
/// the ledgered callee re-narrows to `u8`.
pub unsafe fn mini_goomba_start_quake_shock_80a0e160(this: usize) {
    let kuribo = DaEnBeansKuribo::at(this);
    let player = kuribo.player_slot() as i8 as i32 as u32;
    let object = platform::read_u32(W139_DAT_8042A008);
    let _ = call6(D_QUAKE_START_SHOCK, object, player, 7, 2, 0, 0);
}
