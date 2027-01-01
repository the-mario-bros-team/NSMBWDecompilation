//! daEnChoropu_c: the Monty Mole enemy (unit monty_mole, file d_enemiesNP, 32 functions). It is a dEn_c-based object whose body is the choropoo model with the walk and go_out clips.
//! Its states are Hide (executeState_Hide), AppearReady, Appear, LandOn, Run, Crash, CrashAfter and SlipTurn; the state tokens are the 0x80B703D8 to 0x80B70558 words.
//! The mole rises through the appear effect, lands, runs along the ground, and on a wall hit crashes; SlipTurn is the drop-and-turn step with its fall, slope and clip-frame fields.
//! Shared effect objects sit at effect_a and effect_b; target_slot picks the player that the turn logic follows.
//! Start at da_en_choropu_c_class_init (construction), then da_en_choropu_execute_state_slip_turn (the main ground loop) and fn_80a36c10 (the appear-phase step).

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl8042C1A4, Tbl8042C1A8};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnChoropu};
use crate::game::layouts::{DBaseActor, FumiRecord};

/// `dBg_c::CoinGetBitSet( unsigned short, unsigned short, int )`.
const D_BG_COIN_GET_BIT_SET: usize = 0x8007_77B0;
/// `dBg_c::CoinGetBitCheck( unsigned short, unsigned short, int )`.
const D_BG_COIN_GET_BIT_CHECK: usize = 0x8007_7810;
/// `dEn_c::Normal_VsPlHitCheck( dCc_c*, dCc_c* )`.
const D_EN_NORMAL_VS_PL_HIT_CHECK: usize = 0x8009_5C20;
/// `dEn_c::setDeathInfo_SpinFumi( dActor_c*, int )`.
const D_EN_SET_DEATH_INFO_SPIN_FUMI: usize = 0x800A_1190;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_APPEAR_READY: usize = W117_STATE_80B703D8;
const STR_GO_OUT_ST: usize = W117_STR_80B3DDE0;
const F_0: usize = W117_DAT_80B2C160;
const F_1: usize = W117_DAT_80B2C158;
const F_5: usize = W117_DAT_80B2C1A0;
const STATE_LAND_ON: usize = W117_STATE_80B70458;
const F_0_8: usize = W117_DAT_80B2C1B4;
const F_1_3: usize = W129_DAT_80B2C1C0;
const F_15: usize = W129_DAT_80B2C1DC;
const F_64: usize = W129_DAT_80B2C1E0;
const F_1_9: usize = W129_DAT_80B2C1E4;
const F_2: usize = W129_DAT_80B2C1D8;
const F_1_2: usize = W129_DAT_80B2C1E8;
const F_0_012: usize = W129_DAT_80B2C1EC;
const F_NEG_0_012: usize = W129_DAT_80B2C1F0;
const STATE_RUN: u32 = W129_TOKEN_80B70498;
const F_8: usize = W129_DAT_80B2C164;
const F_5500: usize = W129_DAT_80B2C1AC;
const STR_WM_EN_CHOROAPPEAR: u32 = W129_STR_WM_EN_CHOROAPPEAR;
const STR_WM_EN_BURST_M: u32 = W129_STR_WM_EN_BURST_M;
const STR_WM_EN_CHOROESCAPE: u32 = W129_STR_WM_EN_CHOROESCAPE;
const STATE_APPEAR: u32 = W129_TOKEN_80B70418;
const F_1_4: usize = W132_DAT_80B2C1C4;
const STR_WM_EN_LANDSMOKE_S: u32 = W132_STR_WM_EN_LANDSMOKE_S;
const STATE_CRASH_AFTER: u32 = W132_TOKEN_80B70518;
const STR_WALK: u32 = W132_STR_WALK;
const STR_GO_OUT_ED: u32 = W133_STR_GO_OUT_ED;
const F_1_7: usize = W133_DAT_80B2C1B0;
const F_2_5: usize = W134_DAT_80B2C1CC;
const F_NEG_0_9: usize = W134_DAT_80B2C1C8;
const F_NEG_3: usize = W134_DAT_80B2C1D0;
const F_3: usize = W134_DAT_80B2C1D4;
const STR_WM_EN_COMATTACK: u32 = W134_STR_WM_EN_COM_ATTACK;
const F_0_007: usize = W146_F32_80B2C1BC;
const STR_WM_EN_LANDSMOKE_S_2: usize = W146_STR_80B3DDF8;
const STATE_CRASH: usize = W146_STATE_80B704D8;
const STATE_SLIP_TURN: usize = W117_STATE_80B70558;
const F_4_5: usize = W117_DAT_80B2C1FC;
const STR_WM_EN_BRAKESMOKE: usize = W117_STR_80B3DE28;
const F_160: usize = W133_DAT_80B2C1A8;
const F_256: usize = W133_DAT_80B2C14C;
const STR_CHOROPOO: u32 = W134_STR_CHOROPOO;
const STR_G3D_CHOROPOO_BRRES: u32 = W134_STR_G3D_CHOROPOO;


/// Hidden-state step: switches to AppearReady at once when the immediate flag is set, otherwise
/// when the proximity probe finds a player.
///
/// # Original
/// - Ghidra: `FUN_80a36b10` at `0x80A36B10` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36b10_FUN_80a36b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; flags at `+0x04`.
///
/// # Side effects
/// May switch to the `0x80B703D8` state through the `+0xD4` slot.
///
/// # Safety
/// `this` and its class vtable must be valid.
///
/// # Confidence
/// medium - the guard and both branches are literal; the export prints
/// `FUN_80a368b0()` without an argument, so the receiver is inferred from `r3`.
pub unsafe fn da_en_choropu_execute_state_hide(this: usize) {
    if platform::read_u32(this + 4) & 1 == 0 {
        // inferred: 0x80A368B0 takes the actor, live in r3 at this call.
        if call1(rel(W117_FN_80A368B0), this as u32) != 0 {
            switch_state(this, rel(STATE_APPEAR_READY));
        }
    } else {
        switch_state(this, rel(STATE_APPEAR_READY));
    }
}

/// Starts the appear-ready phase: sets the phase timer to 30 and the action state to 1, and when
/// the immediate flag is clear it plays the appear sound at the mole's position.
///
/// # Original
/// - Ghidra: `FUN_80a36b90` at `0x80A36B90` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36b90_FUN_80a36b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor.
///
/// # Side effects
/// Writes `+0x5C0` and `+0x360` and emits one sound request.
///
/// # Safety
/// The actor and the sound manager at `0x80429D5C` must be valid.
///
/// # Confidence
/// high - the two stores, the bit test and the sound id are literal.
pub unsafe fn da_en_choropu_initialize_state_appear_ready(this: usize) {
    let mole = DaEnChoropu::at(this);
    mole.set_phase_timer(0x1E);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    if platform::read_u32(this + 4) & 1 == 0 {
        let mut position = GuestLocal::new([0u32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(ENEMY_SOUND),
            0x219,
            position.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Binds the go_out_st clip to the anim, sets the rate to 0 and then the start speed: a rise of 5
/// on the vertical axis when not immediate, otherwise no motion.
///
/// # Original
/// - Ghidra: `FUN_80a36e70` at `0x80A36E70` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36e70_FUN_80a36e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; model `+0x540`, matrix `+0x544`, clip
///   holder `+0x584`.
///
/// # Side effects
/// Binds and starts the clip and writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// The three holders and the clip entry must be valid.
///
/// # Confidence
/// high - the clip name, the binding sequence and both speed branches are
/// literal.
pub unsafe fn da_en_choropu_initialize_state_appear(this: usize) {
    let speed = DBaseActor::at(this).speed();
    let mole = DaEnChoropu::at(this);
    let mut entry = GuestLocal::new([call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + 0x540) as u32,
        rel(STR_GO_OUT_ST) as u32,
    )]);
    call4(
        ANM_CHR_SET_ANM,
        mole.anim_addr(),
        (this + 0x544) as u32,
        entry.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        (this + 0x544) as u32,
        mole.anim_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        mole.anim_addr(),
    );

    let zero = ro_u32(F_0);
    if platform::read_u32(this + 4) & 1 == 0 {
        speed.set_x(f32::from_bits(zero));
        speed.set_y(ro_f32(F_5));
        speed.set_z(f32::from_bits(zero));
    } else {
        speed.set_x(f32::from_bits(zero));
        speed.set_y(f32::from_bits(zero));
        speed.set_z(f32::from_bits(zero));
    }
}

/// Appear step: advances the body model, runs the movement and floor checks, and when the mole is
/// on the ground it zeroes the vertical speed and switches to LandOn.
///
/// # Original
/// - Ghidra: `FUN_80a36f30` at `0x80A36F30` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36f30_FUN_80a36f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; clip object `+0x544`, animation `+0x1EC`.
///
/// # Side effects
/// Calls the `+0x1C` slot of `+0x544`, the two base steps, and may zero
/// `+0xEC` and switch to `0x80B70458`.
///
/// # Safety
/// The clip object, its vtable and the class vtable must be valid.
///
/// # Confidence
/// high - every call, the slot offset and the state word are literal.
pub unsafe fn da_en_choropu_execute_state_appear(this: usize) {
    let mole = DaEnChoropu::at(this);
    let vtable = mole.body() as usize;
    call1(
        platform::read_u32(vtable + 0x1C) as usize,
        (this + 0x544) as u32,
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0));
        switch_state(this, rel(STATE_LAND_ON));
    }
}

/// Sets the anim rate to 0.8, stops all three speed components and sets the action state to 1.
///
/// # Original
/// - Ghidra: `FUN_80a37690` at `0x80A37690` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37690_FUN_80a37690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor.
///
/// # Side effects
/// Sets the `+0x584` blend weight to `0.8`, zeroes `+0xE8..+0xF0` and writes
/// `+0x360`.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - the blend call and the four stores are literal.
pub unsafe fn da_en_choropu_initialize_state_crash_after(this: usize) {
    let speed = DBaseActor::at(this).speed();
    let mole = DaEnChoropu::at(this);
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_0_8) as f64,
        mole.anim_addr(),
    );
    let zero = ro_u32(F_0);
    speed.set_x(f32::from_bits(zero));
    speed.set_y(f32::from_bits(zero));
    speed.set_z(f32::from_bits(zero));
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Ground step of the drop-and-turn behaviour: it runs the wall and floor checks, the ramp of the
/// animation, the drop start, the hold of the recorded clip frame, the facing re-probe and the
/// settle; its action states run from the drop to the run token.
///
/// # Original
/// - Ghidra: `FUN_80a37830` at `0x80A37830` (1148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37830_FUN_80a37830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` is its state word, `+0xE8` the fall/vertical
///   offset, `+0x844/+0x848` the launch height and its `1/15` slope,
///   `+0x84C/+0x850` the horizontal speed and the animation ramp.
///
/// # Side effects
/// Runs the shared base steps, the `+0x584` holder blend, the landing/bounce
/// transition and, in state 6, the `+0xD4` class-vtable call. Every write is
/// listed at its branch below.
///
/// # Safety
/// The actor, its `+0x544` and `+0x60` vtables, and the `+0x584` animation
/// holder must all be valid.
///
/// # Confidence
/// high - the guard chain, all six states and every store are literal in the
/// export; the only elided values are the `f31`/`f30` spill pairs, which the
/// spec identified as `psq_st qr0` saves (no quantisation is involved).
pub unsafe fn da_en_choropu_execute_state_slip_turn(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mole = DaEnChoropu::at(this);
    // 0x80A37860: the model holder's own per-frame slot.
    let holder = mole.body() as usize;
    let _ = call1(platform::read_u32(holder + 0x1C) as usize, (this + 0x544) as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0));
    }

    if call2(D_BC_CHECK_WALL, (this + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(ro_f32(F_0));
        if mole.unk_854() == 0 {
            call2_f64(
                BANM_SET_RATE,
                ro_f32(F_0_8) as f64,
                mole.anim_addr(),
            );
            crate::game::layouts::DActor::at(this as usize).set_action_state(6);
        } else {
            call2_f64(
                BANM_SET_RATE,
                ro_f32(F_1_3) as f64,
                mole.anim_addr(),
            );
        }
    }

    call1(rel(W129_FN_80A38050), this as u32);

    if mole.unk_864() != 0 && mole.unk_854() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(ro_f32(F_0));
        call2_f64(
            BANM_SET_RATE,
            ro_f32(F_0_8) as f64,
            mole.anim_addr(),
        );
        mole.set_unk_864(0);
        crate::game::layouts::DActor::at(this as usize).set_action_state(6);
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            // 0x80A37964: start the drop.
            if call1(rel(W129_FN_80A36A50), this as u32) == 0 {
                return;
            }
            let fall = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
            let slope = fall / ro_f32(F_15);
            mole.set_unk_854(0);
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            mole.set_slip_fall(fall);
            mole.set_slip_speed(0.0);
            mole.set_ramp_rate(0.0);
            mole.set_slip_slope(slope);

            // The anticipation distance is a minimum of one unit when the
            // actor has no fall height at all.
            let offset = if fall == 0.0 {
                ro_f32(F_1)
            } else {
                ro_f32(F_64) * (fall.abs() / ro_f32(F_1_9))
            };

            let position = call1(rel(W129_FN_80A37DE0), this as u32) as usize;
            let anchor = read_f32(position);
            let mut distance = if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
                let raw = -((pos.x()) - (anchor - offset));
                if raw > 0.0 {
                    -raw
                } else {
                    raw
                }
            } else {
                let raw = (offset + anchor) - pos.x();
                if raw < 0.0 {
                    -raw
                } else {
                    raw
                }
            };

            if distance == 0.0 {
                mole.set_slip_speed(0.0);
                mole.set_ramp_rate(0.0);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
            } else {
                let two = ro_f32(F_2);
                let old_fall = mole.slip_fall();
                let target = mole.slip_slope();
                let delta = target - old_fall;
                let speed = (two * old_fall * delta + delta * delta) / (two * distance);
                mole.set_slip_speed(speed);
                let ratio = delta / speed;
                let before = call1_ret_f32(BANM_GET_RATE, mole.anim_addr());
                let after = call1_ret_f32(BANM_GET_RATE, mole.anim_addr());
                mole.set_ramp_rate((ro_f32(F_1_2) * after - before) / ratio);
            }

            // 0x80A37AA4: snap a tiny horizontal speed to the minimum step.
            let speed = mole.slip_speed();
            if speed.abs() <= ro_f32(F_0_012) && speed != 0.0 {
                if speed <= 0.0 {
                    mole.set_slip_speed(ro_f32(F_NEG_0_012));
                } else {
                    mole.set_slip_speed(ro_f32(F_0_012));
                }
            }
        }
        2 => {
            // 0x80A37AE8: ramp the animation while the fall integrates.
            if mole.ramp_rate() > 0.0 {
                let mut blend = mole.ramp_rate()
                    + call1_ret_f32(BANM_GET_RATE, mole.anim_addr());
                if blend >= ro_f32(F_1_3) {
                    blend = ro_f32(F_1_3);
                }
                call2_f64(BANM_SET_RATE, blend as f64, mole.anim_addr());
            }

            let next = crate::game::layouts::DBaseActor::at(this as usize).speed().x() + mole.slip_speed();
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(next);
            if mole.slip_fall().abs() <= next.abs() {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(mole.slip_slope());
            }

            let target = mole.slip_slope();
            if (target > 0.0 && crate::game::layouts::DBaseActor::at(this as usize).speed().x() <= target)
                || (target <= 0.0 && target <= crate::game::layouts::DBaseActor::at(this as usize).speed().x())
            {
                crate::game::layouts::DActor::at(this as usize).set_action_state(3);
                let frame = call1_ret_f32(BANM_GET_RATE, mole.anim_addr());
                mole.set_clip_frame(frame);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
                mole.set_clip_step((frame - ro_f32(F_0_8)) / ro_f32(F_5));
            }
        }
        3 => {
            // 0x80A37BD8: follow the recorded clip frame to its end.
            let done = call3_f64_f64(
                S_LIB_CHASE,
                ro_f32(F_0_8) as f64,
                mole.clip_step() as f64,
                (this + 0x5C4) as u32,
            );
            call2_f64(
                BANM_SET_RATE,
                mole.clip_frame() as f64,
                mole.anim_addr(),
            );
            if done != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(4);
            }
        }
        4 => {
            // 0x80A37C0C: re-probe the facing side; a change starts state 5.
            let old = crate::game::layouts::DActor::at(this as usize).facing();
            mole.set_prev_facing(old);
            let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, (this + 0xAC) as u32) as u8;
            crate::game::layouts::DActor::at(this as usize).set_facing(side);
            crate::game::layouts::DActor::at(this as usize).set_action_state(if side == old { 6 } else { 5 });
        }
        5 => {
            // 0x80A37C4C: wait for the turn predicate, then settle.
            if call1(rel(W129_FN_80A36A50), this as u32) != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(6);
            }
        }
        6 => {
            // 0x80A37C68: hand the 0x80B70498 token to the class vtable.
            let _ = call2(
                vmethod(this, 0x60, 0xD4),
                this as u32,
                rel(STATE_RUN),
            );
        }
        _ => {}
    }
}

/// Appear-ready step: in phase 1 it plays the appear effect and counts the phase timer down; at
/// zero it plays the burst and escape effects and, unless the tile is already marked, spawns the
/// 0x15E actor and marks the tile. Phase 2 counts down and then switches to the Appear state.
///
/// # Original
/// - Ghidra: `FUN_80a36c10` at `0x80A36C10` (608 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36c10_FUN_80a36c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` selects the appear (1) or escape (2) phase,
///   `+0x5C0` is the phase timer.
///
/// # Side effects
/// In the appear phase it spawns `Wm_en_choroappear`, and when the timer
/// expires `Wm_en_burst_m` + `Wm_en_choroescape`, queries the tile grid at
/// `0x80429DD0` and records the `0x21A` effect; the escape phase raises the
/// `0x80B70418` class state.
///
/// # Safety
/// The `+0x5E4` holder vtable and the three `main.dol` managers must be live.
///
/// # Confidence
/// medium - the control flow and every call argument are literal, but the two
/// tile helpers `0x80077810`/`0x800777B0` and the three globals are `main.dol`
/// data whose roles are inferred from the call shape.
pub unsafe fn da_en_choropu_execute_state_appear_ready(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mole = DaEnChoropu::at(this);
    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            let immediate = platform::read_u32(this + 4) & 1 != 0;
            if immediate {
                // 0x80A36C58: already armed, straight to the escape phase.
                call1(D_CC_ENTRY, (this + 0x148) as u32);
                mole.set_unk_5bc(0);
                mole.set_phase_timer(0);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                return;
            }

            let height = pos.y() + ro_f32(F_8);
            let mut effect_pos = GuestLocal::new([
                pos.x(),
                height,
                ro_f32(F_5500),
            ]);
            let vtable = mole.effect_a() as usize;
            let _ = w129_call_f32_6(
                platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
                height,
                (this + 0x5E4) as u32,
                rel(STR_WM_EN_CHOROAPPEAR),
                0,
                effect_pos.as_mut_ptr() as u32,
                0,
                0,
            );

            let next = mole.phase_timer().wrapping_sub(1);
            mole.set_phase_timer(next);
            if (next as i32) > 0 {
                return;
            }

            let mut burst_pos = GuestLocal::new([
                pos.x(),
                pos.y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
                ro_f32(F_5500),
            ]);
            call5(
                M_EF_CREATE_EFFECT,
                rel(STR_WM_EN_BURST_M),
                0,
                burst_pos.as_mut_ptr() as u32,
                0,
                0,
            );
            call5(
                M_EF_CREATE_EFFECT,
                rel(STR_WM_EN_CHOROESCAPE),
                0,
                burst_pos.as_mut_ptr() as u32,
                0,
                0,
            );

            let mut local = GuestLocal::new([0u32; 2]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, local.as_mut_ptr() as u32, (this + 0xAC) as u32);
            call4(
                SND_OBJCT_CMN_EMY_START_SOUND,
                platform::read_u32(W129_PTR_80429D5C),
                0x21A,
                local.as_ptr() as u32,
                0,
            );

            let x = (mole.tile_x() as i32) as u16;
            let z = (-mole.tile_z() as i32) as u16;
            let hit = call4(
                D_BG_COIN_GET_BIT_CHECK,
                platform::read_u32(W129_PTR_80429DD0),
                x as u32,
                z as u32,
                platform::read_u8(W129_PTR_80429D28) as u32,
            );
            // observed 0x80A36D74/0x80A36D78: `bc 4,2` leaves when the flag is set,
            // so the arm runs only for `hit == 0`.
            if (hit as i32) == 0 {
                mole.spawn_pos().set_x(pos.x());
                mole.spawn_pos().set_y(pos.y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y());
                mole.spawn_pos().set_z(0.0);
                call5(D_ACTOR_CONSTRUCT, 0x15E, 0, mole.spawn_pos().addr, 0, 0);
                call4(
                    D_BG_COIN_GET_BIT_SET,
                    platform::read_u32(W129_PTR_80429DD0),
                    x as u32,
                    z as u32,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                );
            }

            call1(D_CC_ENTRY, (this + 0x148) as u32);
            mole.set_unk_5bc(0);
            mole.set_phase_timer(0);
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
        2 => {
            let next = mole.phase_timer().wrapping_sub(1);
            mole.set_phase_timer(next);
            if (next as i32) > 0 {
                return;
            }
            let _ = call2(
                vmethod(this, 0x60, 0xD4),
                this as u32,
                rel(STATE_APPEAR),
            );
        }
        _ => {}
    }
}

/// Crash step: keeps the body animation, stops horizontal motion on a wall, and when the mole lands
/// it plays the landing smoke and sound, zeroes the vertical speed and switches to CrashAfter.
///
/// # Original
/// - Ghidra: `FUN_80a37560` at `0x80A37560` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37560_FUN_80a37560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` the render holder, `+0x1EC` the body object,
///   `+0xAC..+0xB0` the effect position and `+0xE8`/`+0xEC` the two stopped
///   motion slots.
///
/// # Side effects
/// Runs the three base updates, gates on the body queries, spawns the effect at
/// a literal `z = 5500.0` with a `1.4` uniform scale, plays sound cue `0x21B`
/// and dispatches the `+0xD4` class slot with `0x80B70518`.
///
/// # Safety
/// The holder, the body object and the sound manager at `0x80429D5C` must be
/// live.
///
/// # Confidence
/// medium - all stores, constants and calls are literal; the holder/body roles
/// are shared with the sibling walk step.
pub unsafe fn da_en_choropu_execute_state_crash(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let speed = DBaseActor::at(this).speed();
    w131_vt(this + 0x544, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call2(D_BC_CHECK_WALL, (this + 0x1EC) as u32, 0) != 0 {
        speed.set_x(ro_f32(F_0));
    }

    if call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) != 0 {
        // observed: the effect z is the literal 5500.0, not `+0xB4`.
        let mut position = GuestLocal::new([
            pos.x().to_bits(),
            pos.y().to_bits(),
            ro_u32(F_5500),
        ]);
        let scale_value = ro_f32(F_1_4);
        let mut scale = GuestLocal::new([
            scale_value.to_bits(),
            scale_value.to_bits(),
            scale_value.to_bits(),
        ]);

        call5(
            M_EF_CREATE_EFFECT,
            rel(STR_WM_EN_LANDSMOKE_S),
            0,
            position.as_mut_ptr() as u32,
            0,
            scale.as_mut_ptr() as u32,
        );

        let mut sound = GuestLocal::new([0u32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            sound.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(W132_PTR_80429D5C),
            539,
            sound.as_ptr() as u32,
            0,
        );

        speed.set_y(ro_f32(F_0));
        w130_state_call(this, rel(STATE_CRASH_AFTER));
    }
}

/// Landing step: keeps the body animation and the floor state; once the landing timer runs out it
/// sets the facing from the player side and moves on, and in the next phase it turns toward the
/// side and switches to Run with the walk clip when the turn finishes.
///
/// # Original
/// - Ghidra: `FUN_80a370d0` at `0x80A370D0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a370d0_FUN_80a370d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` the render holder, `+0x1EC` the body object,
///   `+0x360` the state word, `+0x5C0` the countdown, `+0x348` the side byte,
///   `+0x540` the model and `+0x584` the animation holder.
///
/// # Side effects
/// Decrements `+0x5C0` (store before the `bgt`), writes the side from
/// `0x80096240`, sets the state to `2`, and on state 2 dispatches the `+0xD4`
/// slot, binds the `walk` clip and applies the `0.0` blend and `0.8` rate.
///
/// # Safety
/// Both holders and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the decrement order, the side store and the clip calls are literal;
/// the state/countdown roles are inferred from the compared values.
pub unsafe fn da_en_choropu_execute_state_land_on(this: usize) {
    let mole = DaEnChoropu::at(this);
    w131_vt(this + 0x544, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0));
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            // 0x80A37140 `addi` + store before `cmpwi`/`bgt`.
            let left = mole.phase_timer().wrapping_sub(1);
            mole.set_phase_timer(left);
            if (left as i32) < 1 {
                let side = (call2(
                    D_EN_GET_PL_L_RFLAG,
                    this as u32,
                    (this + 0xAC) as u32,
                ) & 0xFF) as u8;
                crate::game::layouts::DActor::at(this as usize).set_facing(side);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
        2 => {
            if call1(rel(W132_FN_80A369B0), this as u32) != 0 {
                w130_state_call(this, rel(STATE_RUN));

                let mut clip = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(STR_WALK)));
                call4(
                    ANM_CHR_SET_ANM,
                    mole.anim_addr(),
                    (this + 0x544) as u32,
                    clip.as_mut_ptr() as u32,
                    0,
                );
                call3_f64(
                    MDL_SET_ANM,
                    ro_f32(F_0) as f64,
                    (this + 0x544) as u32,
                    mole.anim_addr(),
                );
                call2_f64(
                    BANM_SET_RATE,
                    ro_f32(F_0_8) as f64,
                    mole.anim_addr(),
                );
            }
        }
        _ => {}
    }
}

/// Post-crash step: phase 1 re-probes the facing side and moves to phase 2 or 3 depending on
/// whether it changed; phase 2 waits for the turn predicate, then phase 3 switches to the Run
/// state.
///
/// # Original
/// - Ghidra: `FUN_80a37700` at `0x80A37700` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37700_FUN_80a37700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` is the state, `+0x348` the side byte, `+0x86C`
///   the previous side, `+0x1EC` the shared body object, `+0x544` the
///   animation holder.
///
/// # Side effects
/// Updates the animation holder and both base objects, clears `+0xEC` when the
/// body reports motion, and moves the state machine to `2`, `3` or dispatches
/// the `+0xD4` slot with `0x80B70498`.
///
/// # Safety
/// The `+0x544` holder's class vtable and the actor's own vtable must be live.
///
/// # Confidence
/// high - the dispatch chain, the side-byte write order and all three branches
/// are literal in the export.
pub unsafe fn da_en_choropu_execute_state_crash_after(this: usize) {
    let mole = DaEnChoropu::at(this);
    w131_vt(this + 0x544, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0));
    }

    // observed: the case order is a compare chain, not a jump table.
    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            let previous = crate::game::layouts::DActor::at(this as usize).facing();
            mole.set_prev_facing(previous);
            let current = call2(D_EN_GET_PL_L_RFLAG, this as u32, (this + 0xAC) as u32) as u8;
            crate::game::layouts::DActor::at(this as usize).set_facing(current);
            crate::game::layouts::DActor::at(this as usize).set_action_state(if current == previous { 3 } else { 2 });
        }
        2 => {
            if call1(rel(W133_FN_80A36A50), this as u32) != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(3);
            }
        }
        3 => w130_state_call(this, rel(STATE_RUN)),
        _ => {}
    }
}

/// Starts the landing: loads the go_out_ed clip, sets the rate to 1.0, plays the landing smoke and
/// sound, and sets the landing timer to 10 and the action state to 1.
///
/// # Original
/// - Ghidra: `FUN_80a36fc0` at `0x80A36FC0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36fc0_FUN_80a36fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`/`+0x544`/`+0x584` are the model, model record
///   and animation holder, `+0xAC..+0xB4` the position.
///
/// # Side effects
/// Attaches and starts the `go_out_ed` clip, emits the ground-smoke effect at
/// `z = 5500.0` with a uniform `1.7` scale, plays cue `539`, then writes
/// `+0x5C0 = 10` and `+0x360 = 1` (the countdown consumed by [`da_en_choropu_execute_state_crash_after`]).
///
/// # Safety
/// The three holders and the sound system must be live.
///
/// # Confidence
/// high - every string, literal, argument and the two tail stores are literal;
/// `m3d_anm_chr_set_anm` receives `r6 = 1` here (its `run` sibling passes `0`).
pub unsafe fn da_en_choropu_initialize_state_land_on(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mole = DaEnChoropu::at(this);
    let mut clip = GuestLocal::new([0u32; 1]);
    clip[0] = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(STR_GO_OUT_ED));

    call4(
        ANM_CHR_SET_ANM,
        mole.anim_addr(),
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        (this + 0x544) as u32,
        mole.anim_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        mole.anim_addr(),
    );

    let scale = ro_f32(F_1_7);
    let mut scale_block = GuestLocal::new([scale; 3]);
    let mut position = GuestLocal::new([0f32; 3]);
    position[0] = pos.x();
    position[1] = pos.y();
    position[2] = ro_f32(F_5500);

    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_LANDSMOKE_S),
        0,
        position.as_mut_ptr() as u32,
        0,
        scale_block.as_mut_ptr() as u32,
    );

    let mut sound = GuestLocal::new([0u32; 3]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, sound.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(W132_PTR_80429D5C),
        0x21B,
        sound.as_mut_ptr() as u32,
        0,
    );

    mole.set_phase_timer(10);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Starts the crash: sets the vertical speed to 2.5, scales the horizontal speed by -0.9, sets the
/// rate to 1.3 and plays the Wm_en_comattack effect offset toward the facing side, with the
/// matching sound.
///
/// # Original
/// - Ghidra: `FUN_80a37460` at `0x80A37460` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37460_FUN_80a37460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the attacking actor; `+0x348` is the side byte, `+0xAC..+0xB4` the
///   position, `+0xD4` the height offset, `+0xE8`/`+0xEC` the clip phase pair,
///   `+0x584` the clip holder.
///
/// # Side effects
/// Writes `2.5` to `+0xEC`, applies `-0.9 * E8` to `+0xE8`, sets the clip rate
/// to `1.3`, then spawns the effect at `x +-3.0`, `y + D4 + 2.0`, `z = 5500.0`
/// and plays cue `0x21C` at the raw actor position.
///
/// # Safety
/// The actor and its clip holder must be live, and `0x80429D5C` must be a live
/// sound system.
///
/// # Confidence
/// high - both float updates, the `+-3.0` side select, the three position
/// components, the effect name and the cue are literal; the two `+0xD4`/`+0xB4`
/// additions were re-read from the raw words.
pub unsafe fn da_en_choropu_initialize_state_crash(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let speed = DBaseActor::at(this).speed();
    let mole = DaEnChoropu::at(this);
    speed.set_y(ro_f32(F_2_5));
    speed.set_x(ro_f32(F_NEG_0_9) * speed.x());
    let _ = call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1_3) as f64,
        mole.anim_addr(),
    );

    // observed: `lbz` + `beq` picks `-3.0` on side 1 and `3.0` on side 0.
    let dx = if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
        ro_f32(F_NEG_3)
    } else {
        ro_f32(F_3)
    };
    let mut pos = GuestLocal::new([
        pos.x() + dx,
        pos.y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y() + ro_f32(F_2),
        ro_f32(F_5500),
    ]);
    let _ = call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_COMATTACK),
        0,
        pos.as_mut_ptr() as u32,
        0,
        0,
    );

    // observed: a separate three-float sound argument, not the effect position.
    let mut se_pos = GuestLocal::new([0f32; 3]);
    let _ = call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        se_pos.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    let _ = call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(W134_PTR_80429D5C),
        0x21C,
        se_pos.as_mut_ptr() as u32,
        0,
    );
}

// --- 128d.4 `0x80A372A0` `brakesmoke` landing step ---------------------------

/// Run step: advances the walk clip with its rate capped at 1.3; while grounded it plays the
/// landing smoke once; it switches to Crash when a wall is hit, and otherwise counts the run timer
/// down and, once it expires and the mole is grounded, calls the turn step.
///
/// # Original
/// - Ghidra: `FUN_80a372a0` at `0x80A372A0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a372a0_FUN_80a372a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `brakesmoke` actor; `+0x584` the clip holder, `+0x544` the
///   animation holder, `+0x1EC` the ground record, `+0x879` the burst latch,
///   `+0x878` the reserve flag, `+0x5C0` the fuse count, `+0xEC` the fall speed,
///   `+0x6C8` the fall ramp, `+0x6A0`/`+0x6BC..+0x6C4` the smoke transform.
///
/// # Side effects
/// Writes the clip frame, up to nine transform words and the fuse counter; emits
/// one effect and one SE, and may switch state.
///
/// # Safety
/// The two holders, the ground record and the class vtable must be live.
///
/// # Confidence
/// medium - the flow, the effect name and every offset are literal; the three
/// `+0x65C` seeds are BSS words that the constructor writes, so the port reads
/// them instead of stating a value.
pub unsafe fn da_en_choropu_execute_state_run(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mole = DaEnChoropu::at(this);
    w141_vcall0((this + 0x544) as u32, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    platform::in_frame(rel(0x80A3_8050u32), || monty_mole_spawn_brakesmoke_80a38050(this));

    let clip = call1_ret_f32(BANM_GET_RATE, mole.anim_addr());
    let mut frame = clip + ro_f32(F_0_007);
    let ceiling = ro_f32(F_1_3);
    if frame >= ceiling {
        frame = ceiling;
    }
    call2_f64(BANM_SET_RATE, frame as f64, mole.anim_addr());

    if call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) == 0 {
        mole.set_smoke_played(0);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0));
        if mole.smoke_played() == 0 {
            let colour = ro_f32(F_1_4);
            let mut position = GuestLocal::new([0u32; 3]);
            position[0] = pos.x().to_bits();
            position[1] = pos.y().to_bits();
            position[2] = ro_f32(F_5500).to_bits();
            let mut tint = GuestLocal::new([0u32; 3]);
            write_f32(tint.as_mut_ptr() as usize, colour);
            write_f32(tint.as_mut_ptr() as usize + 4, colour);
            write_f32(tint.as_mut_ptr() as usize + 8, colour);
            call5(
                M_EF_CREATE_EFFECT,
                rel(STR_WM_EN_LANDSMOKE_S_2) as u32,
                0,
                position.as_ptr() as u32,
                0,
                tint.as_ptr() as u32,
            );
            let mut point = GuestLocal::new([0u32; 4]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
            call4(
                SND_OBJCT_CMN_EMY_START_SOUND,
                platform::read_u32(ENEMY_SOUND),
                0x21B,
                point.as_ptr() as u32,
                0,
            );
            mole.set_smoke_played(1);
        }
    }

    if call2(D_BC_CHECK_WALL, (this + 0x1EC) as u32, 0) == 0 {
        let left = (mole.phase_timer() as i32) - 1;
        mole.set_phase_timer(left as u32);
        if left < 1 && mole.run_timed_out() == 0 {
            mole.set_run_timed_out(1);
            mole.set_phase_timer(0 as u32);
        }
        if mole.run_timed_out() != 0
            && call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) != 0
        {
            platform::in_frame(rel(0x80A3_6A70u32), || monty_mole_update_facing_and_slip_turn_if_changed_80a36a70(this));
        }
    } else {
        switch_state(this, rel(STATE_CRASH));
    }
}


/// Destructor for the state-id helper object (not the mole): tears down the state id and frees it
/// when the mode is positive. Returns the pointer.
///
/// # Original
/// - Ghidra: `FUN_80a38c90` at `0x80A38C90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38c90_FUN_80a38c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn s_f_state_virtual_id_da_en_choropu_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Destructor for another state-id helper object; the body is the same as the one above.
///
/// # Original
/// - Ghidra: `FUN_80a38cf0` at `0x80A38CF0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38cf0_FUN_80a38cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same as [`s_f_state_virtual_id_da_en_choropu_destruct`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`s_f_state_virtual_id_da_en_choropu_destruct`].
pub unsafe fn da_en_choropu_create_80a38cf0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the address of a fixed module data block.
///
/// # Original
/// - Ghidra: `FUN_80a38d50` at `0x80A38D50` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38d50_FUN_80a38d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80357bb4_80a38d50() -> u32 {
    0x8035_7BB4
}

/// Returns the address of another fixed module data block.
///
/// # Original
/// - Ghidra: `FUN_80a38d60` at `0x80A38D60` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38d60_FUN_80a38d60.c`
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
pub unsafe fn return_data_80357bf4_80a38d60() -> u32 {
    0x8035_7BF4
}

/// Walks a chain of child nodes from the given node, probing each child with its vtable probe, and
/// returns the last node before the first child whose probe succeeds.
///
/// # Original
/// - Ghidra: `FUN_80a38e50` at `0x80A38E50` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38e50_FUN_80a38e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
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
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn monty_mole_find_node_before_child_with_true_vfunc_0c_80a38e50(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = ChainNode::at(current).child() as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
    }
}

/// Compares the part of the given object's own name after its last colon with the part of the other
/// name after its last colon; returns whether they are equal.
///
/// # Original
/// - Ghidra: `FUN_80a38f30` at `0x80A38F30` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38f30_FUN_80a38f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two name suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated; the export does not check the
/// `strrchr` result before adding one.
///
/// # Confidence
/// medium - the two library identities are established elsewhere in the module;
/// the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_choropu_is_same_name(name_object: usize, other: usize) -> bool {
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

/// Forwards the execute call through the first object's interface slot 0x18, passing the second
/// object.
///
/// # Original
/// - Ghidra: `FUN_80a38ff0` at `0x80A38FF0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38ff0_FUN_80a38ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_choropu_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards the finalize call through the first object's interface slot 0x24, passing the second
/// object.
///
/// # Original
/// - Ghidra: `FUN_80a39020` at `0x80A39020` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39020_FUN_80a39020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_choropu_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Turn check: saves the old facing, sets the facing from the player side, and when the facing
/// changed it records the nearest-player result as the target slot and switches to the SlipTurn
/// state.
///
/// # Original
/// - Ghidra: `FUN_80a36a70` at `0x80A36A70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36a70_FUN_80a36a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; side byte `+0x348`, saved copy `+0x86C`.
///
/// # Side effects
/// Writes `+0x86C`, `+0x348`, `+0x834` and switches state through the `+0xD4`
/// vtable slot.
///
/// # Safety
/// `this` and its class vtable must be valid.
///
/// # Confidence
/// high - the save/compare/restore sequence and the state word are literal.
pub unsafe fn monty_mole_update_facing_and_slip_turn_if_changed_80a36a70(this: usize) {
    let mole = DaEnChoropu::at(this);
    mole.set_prev_facing(crate::game::layouts::DActor::at(this as usize).facing());
    let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, (this + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    if side != mole.prev_facing() {
        let target = call1(rel(W117_FN_80A37CB0), this as u32);
        mole.set_target_slot(target as i32);
        switch_state(this, rel(STATE_SLIP_TURN));
    }
}

/// Returns the address of the stored target centre; when a target slot is set and that player
/// exists, it first refreshes the centre from that player.
///
/// # Original
/// - Ghidra: `FUN_80a37de0` at `0x80A37DE0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37de0_FUN_80a37de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; slot `+0x834`, position `+0x838..+0x840`.
///
/// # Returns
/// The address of the cached position triple, `this + 0x838`.
///
/// # Side effects
/// Writes the triple when the slot resolves to a live actor.
///
/// # Safety
/// `+0x834` must be `-1` or a valid player-slot index.
///
/// # Confidence
/// high - the signed guard, the lookup and the three stores are literal.
pub unsafe fn monty_mole_refresh_and_get_target_center_80a37de0(this: usize) -> usize {
    let mole = DaEnChoropu::at(this);
    let slot = (mole.target_slot() as u32) as i32;
    if slot >= 0 {
        let actor = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
        if actor != 0 {
            let mut position = GuestLocal::new([0u32; 3]);
            call2(
                D_BASE_ACTOR_GET_CENTER_POS,
                position.as_mut_ptr() as u32,
                actor as u32,
            );
            mole.target_center().set_x(f32::from_bits(position[0]));
            mole.target_center().set_y(f32::from_bits(position[1]));
            mole.target_center().set_z(f32::from_bits(position[2]));
        }
    }
    mole.target_center().addr as usize
}

/// Spawns the brakesmoke effect at the mole's position with a fixed height offset.
///
/// # Original
/// - Ghidra: `FUN_80a38050` at `0x80A38050` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a38050_FUN_80a38050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; effect object `+0x70C`.
///
/// # Side effects
/// Hands a six-argument effect request to the object's `+0xA0` slot.
///
/// # Safety
/// `+0x70C` must hold an object with a callable `+0xA0` slot.
///
/// # Confidence
/// medium - the string, the position and the six arguments are literal; the
/// meaning of the `+0xA0` slot is inferred from the call shape.
pub unsafe fn monty_mole_spawn_brakesmoke_80a38050(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mole = DaEnChoropu::at(this);
    let mut position = GuestLocal::new([0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, pos.x().to_bits());
    write_f32(base + 4, ro_f32(F_4_5) + pos.y());
    platform::write_u32(base + 8, platform::read_u32(rel(W117_DAT_80B2C1AC)));

    let object = mole.effect_b_addr() as usize;
    let vtable = platform::read_u32(object) as usize;
    platform::call6(
        platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        object as u32,
        rel(STR_WM_EN_BRAKESMOKE) as u32,
        0,
        base as u32,
        0,
        0,
    );
}

/// Proximity probe: returns 1 when a player whose slot bit is set in the mask lies within a fixed
/// horizontal and vertical window of the mole, otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80a368b0` at `0x80A368B0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a368b0_FUN_80a368b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0xAC`/`+0xB0` position is the box centre.
///
/// # Returns
/// `1` when at least one active player slot is within the box, else `0`.
///
/// # Side effects
/// None beyond the four `0x8005F900` queries.
///
/// # Safety
/// The player table behind `0x8005F900` must be initialised.
///
/// # Confidence
/// high - the loop, the `1 << i` mask, both absolute distances and both
/// rejection branches are literal. The rejections are `fcmpo` + `bge`, i.e.
/// "not less than", so an unordered distance also falls through to the next
/// slot (reproduced as `!(d < threshold)`).
pub unsafe fn monty_mole_is_player_in_box_80a368b0(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let threshold_y = ro_f32(F_160); // 160.0
    let threshold_x = ro_f32(F_256); // 256.0
    let mask = platform::read_u8(W133_MASK_80429CA8);

    for slot in 0..4u32 {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot) as usize;
        if player == 0 {
            continue;
        }
        if (mask & (1u8 << slot)) == 0 {
            continue;
        }
        let dx = (DBaseActor::at(player).pos().x() - pos.x()).abs();
        if !(dx < threshold_x) {
            continue;
        }
        let dy = (DBaseActor::at(player).pos().y() - pos.y()).abs();
        if !(dy < threshold_y) {
            continue;
        }
        return 1;
    }
    0
}

/// Builds the body: creates the frame heap, loads the choropoo model and the walk clip from the
/// resource, creates the model and the animation objects on the heap, and adjusts the heap.
///
/// # Original
/// - Ghidra: `FUN_80a360d0` at `0x80A360D0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a360d0_FUN_80a360d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` is the model holder, `+0x540` receives the
///   loaded model, `+0x544` the model record, `+0x584` the clip holder.
///
/// # Side effects
/// Resets the holder, loads `g3d/choropoo.brres`, finds the `choropoo` node,
/// binds a `0x20`-byte record, finds the `walk` clip, attaches it and finishes
/// the holder.
///
/// # Safety
/// The actor must be a live instance of the Choropoo class and the archive at
/// `0x8042A038` must be mounted.
///
/// # Confidence
/// high - the reset, the load, the node lookup, the bind mode `0x20`, the clip
/// lookup and the two finish calls are literal in the export and in the raw
/// words; only the two external words are opaque.
pub unsafe fn monty_mole_create_body_model_80a360d0(this: usize) {
    let mole = DaEnChoropu::at(this);
    let _ = call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        mole.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(W134_PTR_8042A038) + 4,
        rel(STR_CHOROPOO),
        rel(STR_G3D_CHOROPOO_BRRES),
    );
    mole.set_res_file(model);

    // observed: the node word is also the first word of the record bound below.
    let mut node = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, (this + 0x540) as u32, rel(STR_CHOROPOO)));
    let _ = call6(
        MDL_CREATE,
        (this + 0x544) as u32,
        ((node.as_ptr() as *const u32)) as u32,
        mole.heap_addr(),
        0x20,
        1,
        0,
    );
    let _ = call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + 0x544) as u32);

    let mut anim = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(STR_WALK)));
    let _ = call5(
        ANM_CHR_CREATE,
        mole.anim_addr(),
        ((node.as_ptr() as *const u32)) as u32,
        ((anim.as_ptr() as *const u32)) as u32,
        mole.heap_addr(),
        0,
    );
    let _ = call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, mole.heap_addr());
}

/// Turns the mole toward its side: sets the facing from the player side, steps the angle by that
/// side's step, clamps it to the side's limit and returns 1 when the limit is reached.
///
/// # Original
/// - Ghidra: `FUN_80a369b0` at `0x80A369B0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a369b0_FUN_80a369b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xAC` is the position, `+0x348` receives the side byte
///   and `+0x102` is the `s16` heading.
///
/// # Returns
/// `1` when the clamp fired, `0` otherwise.
///
/// # Side effects
/// Writes `+0x348`, adds the step to `+0x102` and may overwrite `+0x102` with
/// the limit.
///
/// # Safety
/// The side probe and both `main.dol` tables must be readable.
///
/// # Confidence
/// medium - the probe, the `*2` index, the store order and the two `abs` calls
/// are literal, but `0x8042C1A8` (the per-frame step) is not published yet;
/// the body reads it at run time instead of transcribing it.
pub unsafe fn monty_mole_face_player_and_step_angle_y_to_limit_80a369b0(this: usize) -> u32 {
    let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, (this + 0xAC) as u32) as u8;
    let step = Tbl8042C1A8::at(W135_TABLE_8042C1A8).arr_0_u16x2(side as usize) as i16;
    let limit = Tbl8042C1A4::at(W135_TABLE_8042C1A4).arr_0(side as usize) as i16;

    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    let current = ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((current as u16) as i16);

    let limit_abs = call1(ABS, limit as i32 as u32) as i32;
    let current_abs = call1(ABS, current as i32 as u32) as i32;
    if current_abs >= limit_abs {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((limit as u16) as i16);
        return 1;
    }
    0
}

/// Chases the angle toward the target of the facing side at a fixed rate and returns the chase
/// result.
///
/// # Original
/// - Ghidra: `FUN_80a36a50` at `0x80A36A50` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36a50_FUN_80a36a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side byte and `+0x102` the `i16`
///   facing.
///
/// # Returns
/// The callee's arrival flag: `1` when the facing reaches the target, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F4F0(this + 0x102, target, 0x600)`, which rewrites the
/// facing field.
///
/// # Safety
/// The actor must be live; the facing field must be a valid `i16`.
///
/// # Confidence
/// high - `lhax` (`XO 343`, word `0x7C8402AE`) is a signed halfword load, the
/// table pair and the `0x600` step are literal, and the callee is ledgered.
pub unsafe fn monty_mole_chase_angle_y_to_side_limit_80a36a50(this: usize) -> u32 {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    // observed: `rlwinm r0,r0,1,0,30` doubles the side byte for the i16 table.
    let target = Tbl8042C1A4::at(W139_TABLE_8042C1A4).arr_0_i16x2(side) as i32;
    call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x102) as u32,
        target as u32,
        0x600,
    )
}

// --- 128d.1 `0x80A35ED0` `0x880`-byte actor constructor ----------------------

/// Allocates a mole object, runs the enemy base constructor, installs the class vtable and
/// constructs its heap, body, animation and effect sub-objects. Returns the object, or null when
/// the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a35ed0` at `0x80A35ED0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35ed0_FUN_80a35ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x880` bytes and runs the base constructor plus five holder
/// initialisers; four words are written twice.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size, offset and store is literal; the class label and the two
/// holder tags are inferred from the store sequence shared with the neighbouring
/// constructors.
pub unsafe fn da_en_choropu_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x880) as usize;
    let mole = DaEnChoropu::at(base);
    if base != 0 {
        // inferred: base-actor constructor, receiver in r3 (no visible args).
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(0x80B3_DE3C));
        call1(D_HEAP_ALLOCATOR_CT, mole.heap_addr());
        mole.set_res_file(0);
        call1(MDL_CT, (base + 0x544) as u32);
        call1(FANM_CT, mole.anim_addr());
        platform::write_u32(mole.anim_addr() as usize, rel(0x80B3_30E0));
        mole.set_unk_5bc(1);
        call1(EFFECT_CT, (base + 0x5E4) as u32);
        platform::write_u32(base + 0x6F8, 0);
        platform::write_u32(base + 0x6FC, 0);
        platform::write_u8(base + 0x700, 0);
        platform::write_u8(base + 0x701, 0);
        platform::write_u32(base + 0x704, 0);
        platform::write_u32(base + 0x708, 0);
        mole.set_effect_a(0x8031_0ED8);
        call1(EFFECT_CT, mole.effect_b_addr());
        platform::write_u32(base + 0x820, 0);
        platform::write_u32(base + 0x824, 0);
        platform::write_u8(base + 0x828, 0);
        platform::write_u8(base + 0x829, 0);
        platform::write_u32(base + 0x82C, 0);
        platform::write_u32(base + 0x830, 0);
        platform::write_u32(mole.effect_b_addr() as usize, 0x8031_0ED8);
    }
    base
}

// --- 128d.5 `0x80A365B0` first mode dispatcher -------------------------------

/// Collision dispatcher for the first mode: runs the shared collision check and, by its mode, calls
/// the normal player-hit handler, the fume death setup for mode 1 or the spin death setup for mode
/// 3.
///
/// # Original
/// - Ghidra: `FUN_80a365b0` at `0x80A365B0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a365b0_FUN_80a365b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `a`: first forwarded word (the effect owner slot at the call sites).
/// - `b`: second forwarded word.
/// - `record`: effect record; `+4` is the owner pointer.
///
/// # Side effects
/// One of three `main.dol` effect calls.
///
/// # Safety
/// `record + 4` must hold a live owner when the mode is 1 or 3.
///
/// # Confidence
/// medium - the three arms, the colour pair and the descriptor address are
/// literal; the roles of `a`/`b` and of the mode values are inferred from the
/// call shapes.
pub unsafe fn da_en_choropu_normal_vs_pl_hit_check(a: u32, b: u32, record: usize) {
    let owner = FumiRecord::at(record).owner();
    let mode = crate::platform::call4(D_EN_ENFUMI_CHECK, a, b, record as u32, 0);
    if mode == 0 {
        call3(D_EN_NORMAL_VS_PL_HIT_CHECK, a, b, record as u32);
    } else if mode == 1 {
        let colour = GuestLocal::new([0u32; 2]);
        call5(
            D_EN_SET_DEATH_INFO_FUMI,
            a,
            owner,
            colour.as_ptr() as u32,
            W146_DAT_80357BB4 as u32,
            1,
        );
    } else if mode == 3 {
        call3(D_EN_SET_DEATH_INFO_SPIN_FUMI, a, owner, 1);
    }
}

// --- 128d.6 `0x80A36670` second mode dispatcher ------------------------------

/// Collision dispatcher for the second mode: runs the shared collision check, then either the Yoshi
/// collision handler (mode 0) or the Yoshi death setup (mode 1).
///
/// # Original
/// - Ghidra: `FUN_80a36670` at `0x80A36670` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36670_FUN_80a36670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `a`: first forwarded word.
/// - `b`: second forwarded word.
/// - `record`: effect record; `+4` is the owner pointer.
///
/// # Side effects
/// One of two `main.dol` effect calls.
///
/// # Safety
/// `record + 4` must hold a live owner when the mode is 1.
///
/// # Confidence
/// medium - both arms are literal; the argument roles follow
/// [`da_en_choropu_normal_vs_pl_hit_check`].
pub unsafe fn da_en_choropu_normal_vs_yoshi_hit_check(a: u32, b: u32, record: usize) {
    let owner = FumiRecord::at(record).owner();
    let mode = crate::platform::call4(D_EN_ENFUMI_CHECK, a, b, record as u32, 0);
    if mode == 0 {
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, a, b, record as u32);
    } else if mode == 1 {
        call2(D_EN_SET_DEATH_INFO_YOSHI_FUMI, a, owner);
    }
}

// --- 133b.11 `0x80A37CB0` nearest player on the actor's side -----------------

/// Looks through the players in the mask for the nearest one on the side the mole faces (dx at or
/// beyond zero for facing 0, otherwise at or before zero) and returns the signed byte from that
/// player's slot 0x6C, or -1 when none qualifies.
///
/// # Original
/// - Ghidra: `FUN_80a37cb0` at `0x80A37CB0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37cb0_FUN_80a37cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the searching actor; `+0x348` the side byte (`0` right, else left),
///   `+0xAC` its x.
///
/// # Returns
/// The signed clip/kind byte of the nearest eligible player, or `-1`.
///
/// # Safety
/// The four player objects and the `+0x60` vtable slot `+0x6C` must be valid for
/// every slot the mask marks active.
///
/// # Confidence
/// medium - the mask, the half-plane tests, the `1e7` seed and the vtable byte
/// are literal; the meaning of the returned byte (clip index) is `// inferred:`
/// from the call site that uses it as a target selector.
pub unsafe fn monty_mole_find_nearest_facing_side_player_number_80a37cb0(this: usize) -> i32 {
    let mut best = -1i32;
    let mut nearest = read_f32(rel(0x80B2_C1F4));
    let right_side = crate::game::layouts::DActor::at(this as usize).facing() == 0;

    for slot in 0..4u32 {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot) as usize;
        if player == 0 {
            continue;
        }
        // 0x80A37D0C: `lbz` of the mask on every pass, not hoisted.
        let mask = platform::read_u8(0x8042_9CA8) as u32;
        if mask & ((1u64 << ((slot & 0xFF) & 63)) as u32) == 0 {
            continue;
        }

        let dx = DBaseActor::at(player).pos().x() - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
        let eligible = if right_side { dx >= 0.0 } else { dx <= 0.0 };
        if !eligible {
            continue;
        }
        let distance = dx.abs();
        if distance >= nearest {
            continue;
        }
        nearest = distance;

        let result = call1(vmethod(player, 0x60, 0x6C), player as u32) as usize;
        best = platform::read_u8(result) as i8 as i32;
    }
    best
}
