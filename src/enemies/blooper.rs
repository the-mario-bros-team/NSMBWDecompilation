//! `daEnGesso_c`: 51 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgHolder, AgOwnerChainNode, DActor, DBaseActor, DEn, DaEnGesso, DaEnGessoOther, FBase};

/// The float 0.0.
const ZERO: usize = 0x80B2_D3D8;
/// The float 1.0 used as the clip blend rate.
const BLEND: usize = 0x80B2_D380;
/// The float 2.0; also the body-length height correction.
const TWO: usize = 0x80B2_D3E8;
/// The float 0.5; the x step of the walk states.
const WALK_STEP: usize = 0x80B2_D480;
/// The float 4.0; the margin kept from the walk limit.
const WALK_MARGIN: usize = 0x80B2_D484;
/// The float 48.0; the turn amount and the base of the probe distance.
const TURN_AMOUNT: usize = 0x80B2_D47C;
/// The float 96.0; the first forward probe distance.
const PROBE_NEAR: usize = 0x80B2_D2E4;
/// The float 18.0; the clip frame whose upward crossing latches the speeds.
const CROSS_FRAME: usize = 0x80B2_D468;
/// The float 0.06; written to the accel by the turn-state entries.
const ACCEL_TURN: usize = 0x80B2_D2C0;
/// The float 0.125; written to the gravity by the turn-state entries.
const GRAVITY_TURN: usize = 0x80B2_D2C4;
/// State record SwimWait of daEnGesso_c.
const STATE_SWIMWAIT: usize = 0x80B7_1F50;
/// State record CancelSetUp_Normal of daEnGesso_c.
const STATE_CANCELSETUP_NORMAL: usize = 0x80B7_21D0;
/// State record CancelSetUp_Right of daEnGesso_c.
const STATE_CANCELSETUP_RIGHT: usize = 0x80B7_2210;
/// State record CancelSetUp_Left of daEnGesso_c.
const STATE_CANCELSETUP_LEFT: usize = 0x80B7_2250;
/// State record ShootReady of daEnGesso_c.
const STATE_SHOOTREADY: usize = 0x80B7_22D0;
/// Module data at `0x80B2_D454`.
const DATA_80B2D454: usize = 0x80B2_D454;
/// Module data at `0x80B2_D2B0`.
const DATA_80B2D2B0: usize = 0x80B2_D2B0;
/// Module data at `0x80B2_D2B8`.
const DATA_80B2D2B8: usize = 0x80B2_D2B8;
/// Module data at `0x80B2_D2BC`.
const DATA_80B2D2BC: usize = 0x80B2_D2BC;
/// Module data at `0x80B2_D2B4`.
const DATA_80B2D2B4: usize = 0x80B2_D2B4;
/// Module data at `0x8042_9DD0`.
const PTR_80429DD0: usize = 0x8042_9DD0;
/// Module data at `0x80B2_D3E4`.
const DATA_80B2D3E4: usize = 0x80B2_D3E4;


/// State-entry helper A: binds clip 2 and clears the motion words.
///
/// The body binds the `break` table entry `2` with frame `20.0` and blend
/// `1.0`, clears `+0x114`, `+0xE8`, `+0xF4`, `+0xF8` and `+0xFC`, then runs
/// class-vtable slot `+0x2AC` on the actor.
///
/// # Original
/// - Ghidra: `FUN_80a62750` at `0x80A62750` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62750_FUN_80a62750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and clears five float fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, both rates and every store are explicit; the state
/// record owned by this entry is not named in the export.
pub unsafe fn da_en_gesso_initialize_state_swim_ready(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D448)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        2,
        1,
    ));
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(zero);
    call1(vmethod(actor, VPTR, 0x2AC), actor as u32);
}

/// Per-frame handler A.
///
/// The body runs the shared animation/timer/ground steps, clears the y speed
/// when the physics contact reports a hit, and waits for the current clip to
/// finish. On the last frame (`100.0`) it derives the turn rate from the
/// absolute y speed over `6.0`. When the clip has finished, it runs class
/// slot `+0x2A8` and switches to `0x80B71F10`.
///
/// # Original
/// - Ghidra: `FUN_80a627f0` at `0x80A627F0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a627f0_FUN_80a627f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers, may write `+0xEC`/`+0x114`, and may
/// switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the frame test, the division and both state branches are explicit.
pub unsafe fn da_en_gesso_execute_state_swim_ready(actor: usize) {
    let act = DActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(actor));
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    gesso_damp_y_speed_toward_target_80a61e60(actor);
    call1(D_EN_POS_MOVE, actor as u32);
    if call1(D_BC_CHECK_FOOT, act.bc().addr) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2D3D8)));
    }
    if call1(FANM_IS_STOP, gesso.anim_holder_addr()) == 0 {
        let frame = call1_ret_f32(BANM_GET_FRAME, gesso.anim_holder_addr());
        if frame == read_f32(crate::platform::rel(DAT_80B2D44C)) {
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(crate::game::layouts::DBaseActor::at(actor as usize).speed().y().abs() / read_f32(crate::platform::rel(DAT_80B2D450)));
        }
    } else {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call1(platform::read_u32(vtable + 0x2A8) as usize, actor as u32);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B71F10) as u32,
        );
    }
}

/// State-entry helper B: binds clip 5 and sets the turn speeds.
///
/// The body binds the break table entry `5` with frame `0.0` and blend
/// `1.0`, writes `0.06` to `+0x11C` and `0.125` to `+0x114`, clears
/// `+0xF4`, `+0xF8` and `+0xFC`, then runs class-vtable slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a62b70` at `0x80A62B70` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62b70_FUN_80a62b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes five motion fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, rates and stores are explicit.
pub unsafe fn da_en_gesso_initialize_state_swim_wait(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        5,
        1,
    ));
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(read_f32(crate::platform::rel(DAT_80B2D2C0)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(crate::platform::rel(DAT_80B2D2C4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(zero);
    call1(vmethod(actor, VPTR, 0x2B0), actor as u32);
}

/// Per-frame handler B.
///
/// The body runs the shared animation/ground steps and, when the clip has
/// finished and both horizontal speeds are below `0.125`/`0.06`, clears the
/// three speed words and chooses `0x80B71F90` when the participant is close
/// (or absent), otherwise `0x80B71F10`.
///
/// # Original
/// - Ghidra: `FUN_80a62c10` at `0x80A62C10` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62c10_FUN_80a62c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers, may clear `+0xE8..+0xF0`, and may
/// switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - every threshold, branch and store is explicit.
pub unsafe fn da_en_gesso_execute_state_swim_wait(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    crate::platform::call1(crate::platform::rel(0x80A6_1B60usize), actor as u32);
    platform::call1(crate::platform::rel(0x80A6_1B20usize), actor as u32);
    let holder = platform::read_u32(
        crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize,
    ) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    platform::call1(crate::platform::rel(0x80A6_1E60usize), actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    crate::platform::call1(crate::platform::rel(0x80A6_1D90usize), actor as u32);

    if call1(FANM_IS_STOP, gesso.anim_holder_addr()) != 0
        && crate::game::layouts::DBaseActor::at(actor as usize)
            .speed()
            .y()
            .abs()
            < read_f32(crate::platform::rel(DAT_80B2D2C4))
        && crate::game::layouts::DBaseActor::at(actor as usize)
            .speed()
            .x()
            .abs()
            < read_f32(crate::platform::rel(DAT_80B2D2C0))
    {
        let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
        let other = call2(
            D_ACTOR_SEARCH_NEAR_PLAYER,
            actor as u32,
            scratch.as_mut_ptr() as u32,
        ) as usize;
        let other_body = DBaseActor::at(other as usize);
        let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
        crate::game::layouts::DBaseActor::at(actor as usize)
            .speed()
            .set_x(zero);
        crate::game::layouts::DBaseActor::at(actor as usize)
            .speed()
            .set_y(zero);
        crate::game::layouts::DBaseActor::at(actor as usize)
            .speed()
            .set_z(zero);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let target = if other != 0
            && other_body.pos().y()
                >= read_f32(crate::platform::rel(DAT_80B2D438)) + DBaseActor::at(actor).pos().y()
        {
            crate::platform::rel(DESC_80B71F10)
        } else {
            crate::platform::rel(DESC_80B71F90)
        };
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            target as u32,
        );
    }
}

/// State-entry helper C: binds clip 6 and sets the downward speed.
///
/// The body binds the break table entry `6` with frame `0.0` and blend `1.0`
/// through [`gesso_set_clip_by_index_with_frame_and_rate_80a61a80`], applies `1.0` to the animation holder through
/// `0x80168FE0`, writes a `-0.5` y target, `0.125` y step and zero x/z
/// speeds, seeds the `+0x733` timer with `0x12`, and runs class slot `+0x2AC`.
///
/// # Original
/// - Ghidra: `FUN_80a62d70` at `0x80A62D70` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62d70_FUN_80a62d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder, writes six motion fields and `+0x733`.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, blend and speed constants are explicit.
pub unsafe fn da_en_gesso_initialize_state_swim_down(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        6,
        0,
    ));
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(DAT_80B2D3E0)) as f64,
        gesso.anim_holder_addr(),
    );
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(-read_f32(crate::platform::rel(DAT_80B2D2D4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(crate::platform::rel(DAT_80B2D2D8)));
    crate::game::layouts::DaEnGesso::at(actor as usize).set_timer(0x12);
    call1(vmethod(actor, VPTR, 0x2AC), actor as u32);
}

/// Per-frame handler C with a timer and landing branch.
///
/// The body runs the shared animation/ground steps. While the physics
/// contact is clear it either counts `+0x733` down (when non-zero) and runs
/// class slot `+0x2A4` at zero, or - when the timer is already zero - checks
/// [`gesso_is_below_near_participant_80a61eb0`] and class slot `+0x2A0` and switches to `0x80B71FD0` on
/// either. A contact switches to `0x80B72010`.
///
/// # Original
/// - Ghidra: `FUN_80a62e20` at `0x80A62E20` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62e20_FUN_80a62e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the timer, both predicates and each state target are explicit.
pub unsafe fn da_en_gesso_execute_state_swim_down(actor: usize) {
    let act = DActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(actor));
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    gesso_damp_y_speed_toward_target_80a61e60(actor);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(D_BC_CHECK_FOOT, act.bc().addr) == 0 {
        call2(D_BC_CHECK_WALL, act.bc().addr, 0);
        if crate::game::layouts::DaEnGesso::at(actor as usize).timer() == 0 {
            if platform::in_frame(crate::platform::rel(0x80A6_1EB0u32), || gesso_is_below_near_participant_80a61eb0(actor))
                || call1(platform::read_u32(vtable + 0x2A0) as usize, actor as u32) != 0
            {
                call2(
                    platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                    actor as u32,
                    crate::platform::rel(DESC_80B71FD0) as u32,
                );
            }
        } else {
            let next = crate::game::layouts::DaEnGesso::at(actor as usize).timer().wrapping_sub(1);
            crate::game::layouts::DaEnGesso::at(actor as usize).set_timer(next);
            if next == 0 {
                call1(platform::read_u32(vtable + 0x2A4) as usize, actor as u32);
            }
        }
    } else {
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72010) as u32,
        );
    }
}

/// Per-frame handler D: tests the clip and the `+0x2A0` predicate.
///
/// The body runs the shared animation/ground steps. With no contact it
/// clears the physics flag and, when the clip has finished, switches to
/// `0x80B71ED0` if class slot `+0x2A0` is clear, otherwise to
/// `0x80B7238C`. A contact switches to `0x80B72010`.
///
/// # Original
/// - Ghidra: `FUN_80a62f80` at `0x80A62F80` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62f80_FUN_80a62f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the contact, clip and predicate branches are explicit.
pub unsafe fn da_en_gesso_execute_state_swim_down_fin(actor: usize) {
    let act = DActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(actor));
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    gesso_damp_y_speed_toward_target_80a61e60(actor);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(D_BC_CHECK_FOOT, act.bc().addr) == 0 {
        call2(D_BC_CHECK_WALL, act.bc().addr, 0);
        if call1(FANM_IS_STOP, gesso.anim_holder_addr()) != 0 {
            let target = if call1(platform::read_u32(vtable + 0x2A0) as usize, actor as u32) == 0 {
                crate::platform::rel(DESC_80B71ED0)
            } else {
                crate::platform::rel(DESC_80B7238C)
            };
            call2(
                platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                actor as u32,
                target as u32,
            );
        }
    } else {
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72010) as u32,
        );
    }
}

/// Per-frame handler E with target-height and clip tests.
///
/// The body runs the shared animation/ground steps, then switches to
/// `0x80B71F10` immediately when a participant exists at least `16.0`
/// above the actor. Otherwise it clears the y speed on contact, clears the
/// physics flag, and switches to `0x80B72050` when the clip has finished.
///
/// # Original
/// - Ghidra: `FUN_80a630d0` at `0x80A630D0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a630d0_FUN_80a630d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and any returned participant must be valid.
///
/// # Confidence
/// high - the comparison, early return and later branches are explicit.
pub unsafe fn da_en_gesso_execute_state_rest_ready(actor: usize) {
    let act = DActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(actor));
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    gesso_damp_y_speed_toward_target_80a61e60(actor);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
    let other = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    let other_body = DBaseActor::at(other as usize);
    if other != 0 && read_f32(crate::platform::rel(DAT_80B2D438)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= other_body.pos().y() {
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B71F10) as u32,
        );
        return;
    }

    if call1(D_BC_CHECK_FOOT, act.bc().addr) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2D3D8)));
    }
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);
    if call1(FANM_IS_STOP, gesso.anim_holder_addr()) != 0 {
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B72050) as u32,
        );
    }
}

/// State-entry helper D: binds clip 0 and starts the phase timer.
///
/// The body binds break table entry `0` with frame `0.0` and blend `1.0`,
/// writes `0x20` to `+0x733`, clears `+0xE8..+0xF0`, sets the phase word
/// `+0x360` to `1`, and runs class-vtable slot `+0x2AC`.
///
/// # Original
/// - Ghidra: `FUN_80a631e0` at `0x80A631E0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a631e0_FUN_80a631e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes five fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, timer and stores are explicit.
pub unsafe fn da_en_gesso_initialize_state_rest(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        0,
        0,
    ));
    crate::game::layouts::DaEnGesso::at(actor as usize).set_timer(0x20);
    let zero = read_f32(crate::platform::rel(DAT_80B2D3D8));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    call1(vmethod(actor, VPTR, 0x2AC), actor as u32);
}

/// Per-frame handler F with a two-phase timer.
///
/// The body runs the shared animation/ground steps. Without contact it
/// switches to `0x80B71F10`. With contact it clears the y speed and:
/// in phase `1` counts `+0x733` down and advances `+0x360` to `2` at zero;
/// in phase `2` switches to `0x80B71F10` when [`gesso_is_below_near_participant_tol8_80a61f20`] fires.
///
/// # Original
/// - Ghidra: `FUN_80a63270` at `0x80A63270` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63270_FUN_80a63270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Runs the animation/ground helpers and may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the phase word, timer and both state targets are explicit.
pub unsafe fn da_en_gesso_execute_state_rest(actor: usize) {
    let act = DActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(actor));
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    gesso_damp_y_speed_toward_target_80a61e60(actor);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let vtable = || platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(D_BC_CHECK_FOOT, act.bc().addr) == 0 {
        call2(
            platform::read_u32(vtable() + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B71F10) as u32,
        );
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2D3D8)));
        if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
            let next = crate::game::layouts::DaEnGesso::at(actor as usize).timer().wrapping_sub(1);
            crate::game::layouts::DaEnGesso::at(actor as usize).set_timer(next);
            if next == 0 {
                crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
            }
        } else if crate::game::layouts::DActor::at(actor as usize).action_state() == 2 && platform::in_frame(crate::platform::rel(0x80A6_1F20u32), || gesso_is_below_near_participant_tol8_80a61f20(actor)) {
            call2(
                platform::read_u32(vtable() + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                actor as u32,
                crate::platform::rel(DESC_80B71F10) as u32,
            );
        }
    }
}

/// State-entry helper E: binds clip 6 and clears the loiter timer.
///
/// The body binds break table entry `6` with frame `1.0` and blend `1.0`,
/// clears `+0x708`, and runs class-vtable slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a633a0` at `0x80A633A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a633a0_FUN_80a633a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and clears `+0x708`.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, rates and store are explicit.
pub unsafe fn da_en_gesso_initialize_state_hide(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D3E0)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        6,
        1,
    ));
    crate::game::layouts::DaEnGesso::at(actor as usize).set_grow_scale(read_f32(crate::platform::rel(DAT_80B2D3D8)));
    call1(vmethod(actor, VPTR, 0x2B0), actor as u32);
}

/// State-entry helper F: resets the three scale words.
///
/// The body writes `1.0` to `+0xDC`, `+0xE0` and `+0xE4`, registers the
/// object at `+0x148` through `0x8008C330`, and runs class-vtable slot
/// `+0x298`.
///
/// # Original
/// - Ghidra: `FUN_80a63410` at `0x80A63410` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63410_FUN_80a63410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Writes three scale words and registers `+0x148` with the engine.
///
/// # Safety
/// The actor and its `+0x148` object must be valid.
///
/// # Confidence
/// high - the three stores, registration call and vtable slot are explicit.
pub unsafe fn da_en_gesso_finalize_state_hide(actor: usize) {
    let act = DActor::at(actor);
    let one = read_f32(crate::platform::rel(DAT_80B2D3E0));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(one);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(one);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(one);
    call1(D_CC_ENTRY, act.cc().addr);
    call1(vmethod(actor, VPTR, 0x298), actor as u32);
}

/// Grows the actor's three scale words while the attack input is held.
///
/// The body runs the shared timer/animation prelude, then tests the `+0x358`
/// and `+0x35C` input words against the two masks at `0x8042A078`. While
/// either matches it sets the `+0x72D` latch once and adds `0.0625` to
/// `+0x708`; below `1.0` the new value is copied into the scale words
/// `+0xDC..+0xE4`, at or above `1.0` the actor switches to `0x80B71F90`.
///
/// # Original
/// - Ghidra: `FUN_80a63480` at `0x80A63480` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63480_FUN_80a63480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Writes `+0x72D`, `+0x708` and possibly `+0xDC..+0xE4`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the mask test, the `0.0625` step, the `1.0` breakpoint and the
/// state target are all explicit.
pub unsafe fn da_en_gesso_execute_state_hide(actor: usize) {
    let act = DActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(actor));
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );

    // observed: the two input words are the low/high halves of the engine
    // mask table at `0x8042A078` (the same pair used by the rumble path).
    let masks = platform::read_u32(DAT_8042A078) as usize;
    let low_mask = platform::read_u32(masks);
    let high_mask = platform::read_u32(masks + 4);
    if (platform::read_u32(actor + DActor::OFFSET_UNK_358 + 4) & high_mask) != 0
        || (platform::read_u32(act.unk_358_addr() as usize) & low_mask) != 0
    {
        if crate::game::layouts::DaEnGesso::at(actor as usize).grow_latch() == 0 {
            crate::game::layouts::DaEnGesso::at(actor as usize).set_grow_latch(1);
        }
        let grown = crate::game::layouts::DaEnGesso::at(actor as usize).grow_scale() + read_f32(crate::platform::rel(DAT_80B2D46C));
        crate::game::layouts::DaEnGesso::at(actor as usize).set_grow_scale(grown);
        if grown < read_f32(crate::platform::rel(DAT_80B2D3E0)) {
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(grown);
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(grown);
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(grown);
        } else {
            call2(
                vmethod(actor, VPTR, 0xD4),
                actor as u32,
                crate::platform::rel(DESC_80B71F90) as u32,
            );
        }
    }
}

/// Turns the `+0x104` angle towards `+0x728` and leaves on arrival.
///
/// The body advances the animation timer, runs the holder's `+0x1C` step and
/// calls `0x8015F4F0(actor+0x104, (s16)+0x728, 0x80)`. That helper returns
/// non-zero exactly when the angle reaches the target, which switches the
/// actor to `0x80B72290`.
///
/// # Original
/// - Ghidra: `FUN_80a63b70` at `0x80A63B70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63b70_FUN_80a63b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the angle at `+0x104`.
///
/// # Side effects
/// Advances `+0x104`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - the step call and arrival test are explicit; the role of the
/// angle pair is inferred from its neighbours.
pub unsafe fn da_en_gesso_execute_state_cancel_set_up_normal(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    let target = (crate::game::layouts::DaEnGesso::at(actor as usize).turn_target() as i16) as i32;
    if call3(S_LIB_CHASE_ANGLE, (actor + DBaseActor::OFFSET_ANGLE + 4) as u32, target as u32, 0x80) != 0 {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(DESC_80B72290) as u32,
        );
    }
}

/// Moves the actor forward at `0.5` per frame until the `+0x71C` limit.
///
/// The angle step runs first; then `+0xAC` grows by `0.5` and is clamped down
/// to `+0x71C` when it overshoots. When the angle step also reports arrival
/// and the position has reached the limit, the actor switches to
/// `0x80B72290`.
///
/// # Original
/// - Ghidra: `FUN_80a63c10` at `0x80A63C10` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63c10_FUN_80a63c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the position at `+0xAC` and the limit at
///   `+0x71C`.
///
/// # Side effects
/// Writes `+0xAC`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - the arithmetic, clamp and switch are explicit; the meaning of the
/// limit is inferred from the clamp.
pub unsafe fn da_en_gesso_execute_state_cancel_set_up_right(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    let target = (crate::game::layouts::DaEnGesso::at(actor as usize).turn_target() as i16) as i32;
    let arrived = call3(S_LIB_CHASE_ANGLE, (actor + DBaseActor::OFFSET_ANGLE + 4) as u32, target as u32, 0x80) != 0;

    let moved = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + read_f32(crate::platform::rel(DAT_80B2D480));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(moved);
    if crate::game::layouts::DaEnGesso::at(actor as usize).move_limit() < moved {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DaEnGesso::at(actor as usize).move_limit());
    }

    if arrived && crate::game::layouts::DaEnGesso::at(actor as usize).move_limit() <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(DESC_80B72290) as u32,
        );
    }
}

/// Moves the actor backward at `0.5` per frame until the `+0x71C` limit.
///
/// Mirror of [`da_en_gesso_execute_state_cancel_set_up_right`]: `+0xAC` decreases by `0.5`, is clamped up to
/// `+0x71C`, and the state changes to `0x80B72290` when the angle step has
/// arrived and the position is at or below the limit.
///
/// # Original
/// - Ghidra: `FUN_80a63ce0` at `0x80A63CE0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63ce0_FUN_80a63ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the position at `+0xAC` and the limit at
///   `+0x71C`.
///
/// # Side effects
/// Writes `+0xAC`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - identical shape to [`da_en_gesso_execute_state_cancel_set_up_right`] with the opposite step.
pub unsafe fn da_en_gesso_execute_state_cancel_set_up_left(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    let target = (crate::game::layouts::DaEnGesso::at(actor as usize).turn_target() as i16) as i32;
    let arrived = call3(S_LIB_CHASE_ANGLE, (actor + DBaseActor::OFFSET_ANGLE + 4) as u32, target as u32, 0x80) != 0;

    let moved = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(DAT_80B2D480));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(moved);
    if moved < crate::game::layouts::DaEnGesso::at(actor as usize).move_limit() {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DaEnGesso::at(actor as usize).move_limit());
    }

    if arrived && crate::game::layouts::DBaseActor::at(actor as usize).pos().x() <= crate::game::layouts::DaEnGesso::at(actor as usize).move_limit() {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(DESC_80B72290) as u32,
        );
    }
}

/// Counts the `+0x733` byte down and leaves when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a63dd0` at `0x80A63DD0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63dd0_FUN_80a63dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the countdown at `+0x733`.
///
/// # Side effects
/// Decrements `+0x733`; switches to `0x80B720D0` at zero.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the decrement, wrap behaviour and state target are explicit.
pub unsafe fn da_en_gesso_execute_state_in_dokan_ready(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    let next = crate::game::layouts::DaEnGesso::at(actor as usize).timer().wrapping_sub(1);
    crate::game::layouts::DaEnGesso::at(actor as usize).set_timer(next);
    if next == 0 {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(DESC_80B720D0) as u32,
        );
    }
}

/// Turns the `+0x104` angle towards `+0x728` and leaves for `0x80B72310`.
///
/// Same angle step as [`da_en_gesso_execute_state_cancel_set_up_normal`], but the arrival target is the
/// `0x80B72310` record instead of `0x80B72290`.
///
/// # Original
/// - Ghidra: `FUN_80a63e60` at `0x80A63E60` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63e60_FUN_80a63e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the angle at `+0x104`.
///
/// # Side effects
/// Advances `+0x104`; may switch state.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// medium - the step call is explicit; only the state target differs from
/// [`da_en_gesso_execute_state_cancel_set_up_normal`].
pub unsafe fn da_en_gesso_execute_state_shoot_ready(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    gesso_step_countdown_and_angle_80a61b20(actor);
    let holder = platform::read_u32(crate::game::layouts::DaEnGesso::at(actor as usize).body_holder_addr() as usize) as usize;
    let holder_holder_obj = AgHolder::at(holder as usize);
    call1(
        holder_holder_obj.unk_1c() as usize,
        gesso.body_holder_addr(),
    );
    let target = (crate::game::layouts::DaEnGesso::at(actor as usize).turn_target() as i16) as i32;
    if call3(S_LIB_CHASE_ANGLE, (actor + DBaseActor::OFFSET_ANGLE + 4) as u32, target as u32, 0x80) != 0 {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(DESC_80B72310) as u32,
        );
    }
}

/// State entry: binds clip 4, seeds the x speed and arms the stance flag.
///
/// The body binds `break` entry `4` with frame `2.0` and blend `0.0`, applies
/// `16.0` to the animation holder through `0x80168FE0`, writes `0x0C` to the
/// `+0x733` timer, seeds `+0x10C` with `4.0` and `+0x70C` with `4.0 / 48.0`,
/// runs class slot `+0x2B4`, then sets `+0x360 = 1`, `+0x72F = 1` and runs
/// class slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a63ee0` at `0x80A63EE0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63ee0_FUN_80a63ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes seven motion/state fields.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, both rates, the division and every store are
/// explicit; the state record that owns this entry is not named.
pub unsafe fn da_en_gesso_initialize_state_shoot(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D3E8)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D3D8)) as f64,
        actor,
        4,
        1,
    ));
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(DAT_80B2D438)) as f64,
        gesso.anim_holder_addr(),
    );
    let speed = read_f32(crate::platform::rel(DAT_80B2D2E8));
    crate::game::layouts::DaEnGesso::at(actor as usize).set_timer(0x0C);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(speed);
    crate::game::layouts::DaEnGesso::at(actor as usize).set_decel(speed / read_f32(crate::platform::rel(DAT_80B2D47C)));

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2B4) as usize, actor as u32);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    crate::game::layouts::DaEnGesso::at(actor as usize).set_stance_flag(1);
    let vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize; // 80A63F64, loaded again
    call1(platform::read_u32(vtable + 0x2B0) as usize, actor as u32);
}

/// State entry: binds clip 5 and resets the phase word.
///
/// The body binds `break` entry `5` with frame `0.0` and blend `1.0`, writes
/// `1` to the `+0x360` phase word and runs class slot `+0x2B0`.
///
/// # Original
/// - Ghidra: `FUN_80a64180` at `0x80A64180` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a64180_FUN_80a64180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Side effects
/// Rebinds the animation holder and writes `+0x360`.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the clip index, both rates, the phase store and the vtable slot are
/// explicit.
pub unsafe fn da_en_gesso_initialize_state_shoot_ed(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(DAT_80B2D380)) as f64,
        actor,
        5,
        1,
    ));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    call1(vmethod(actor, VPTR, 0x2B0), actor as u32);
}

/// Side-scaled speed initialiser: runs the kind test, binds the clip and seeds
/// the velocity block.
///
/// # Original
/// - Ghidra: `FUN_80a628f0` at `0x80A628F0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a628f0_FUN_80a628f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` the kind-test owner, `+0x60` the class vtable,
///   `+0x348` the side byte and `+0xE8..+0xF8` the velocity/speed block.
///
/// # Side effects
/// Dispatches `+0x394` slot `+0x2C` and the result's slot `+0x14`, calls
/// `0x80A61A80`, reads the side from `0x80A61F90`, and writes the side, the
/// three zero velocity components, `0.25`, `0.35`, the scaled speed and `2.7`,
/// then dispatches class slot `+0x2B0`.
///
/// # Safety
/// The two vtables, the actor and `0x8042C1A0` must be readable.
///
/// # Confidence
/// medium - everything except one datum is literal: the byte read at
/// `0x8042C1A0 + side` lives in `main.dol` and is consumed arithmetically, so
/// its contents must be read before a byte-exact comparison. The port reads the
/// shipped address at run time instead of inventing the table.
pub unsafe fn da_en_gesso_initialize_state_swim_up(this: usize) {
    let default_scale = read_f32(crate::platform::rel(DATA_80B2D454));
    let owner_vtable = platform::read_u32(this + STATE_MGR) as usize;
    let owner = call1(
        platform::read_u32(owner_vtable + 0x2C) as usize,
        (this + STATE_MGR) as u32,
    ) as usize;
    let object_vtable = platform::read_u32(owner) as usize;
    let kind = call2(
        platform::read_u32(object_vtable + 0x14) as usize,
        owner as u32,
        crate::platform::rel(W132_TOKEN_80B71ED0),
    );
    let scale = if kind != 0 {
        read_f32(crate::platform::rel(TWO))
    } else {
        default_scale
    };

    crate::platform::guest_fn!(
        crate::platform::rel(0x80A6_1A80usize),
        fn(f64, f64, usize, u32, u32)
    )(
        scale as f64,
        read_f32(crate::platform::rel(BLEND)) as f64,
        this,
        4,
        1,
    );

    let side = crate::platform::call1(crate::platform::rel(0x80A6_1F90usize), this as u32) as u8;
    // **(ext)** `main.dol` byte table (`01 ff`): `lbzx`, `extsb r4,r4`, then the
    // signed `xoris 0x8000` int-to-float, so side 1 is `-1.0`.
    let count = crate::game::layouts::AgTblW132Table8042c1a0::at(W132_TABLE_8042C1A0)
        .item_0_u8(side as usize) as i8 as i32;
    let biased = 0x4330_0000_0000_0000u64 | u64::from((count as u32) ^ 0x8000_0000);
    let count = (f64::from_bits(biased) - read_f64(crate::platform::rel(0x80B2_D458))) as f32;
    let speed = count * read_f32(crate::platform::rel(DATA_80B2D2B0));

    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    let zero = read_f32(crate::platform::rel(ZERO));
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize)
        .set_accel(read_f32(crate::platform::rel(DATA_80B2D2B8)));
    crate::game::layouts::DBaseActor::at(this as usize)
        .set_gravity(read_f32(crate::platform::rel(DATA_80B2D2BC)));
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed_target()
        .set_x(speed);
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed_target()
        .set_y(read_f32(crate::platform::rel(DATA_80B2D2B4)));

    let _ = w144_actor_vcall(this as u32, 0x2B0);
}

// --- 124g. `daEnGesso_c` two-phase bob ------------------------------------

/// Runs the `daEnGesso_c` two-phase swim bob.
///
/// The sibling phase step and the `+0x544` node tick run first. In state 1 the
/// bob phase `+0x72A` advances by `0x1000` and the pitch becomes
/// `+0x728 + 1024 * sin`; a full turn (`+0x72A == 0`) counts one of three
/// state-1 frames down in `+0x734` and, on the last one, re-arms `+0x733 = 30`,
/// restores the pitch and switches to state 2. State 2 counts `+0x733` down and
/// returns to state 1 with `+0x734 = 3`. A `144.0`-unit pad query then fans out
/// to the three phase messages, driven by the bytes at `+0x72E` and `+0x731`.
///
/// # Original
/// - Ghidra: `FUN_80a635d0` at `0x80A635D0` (488 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a635d0_FUN_80a635d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gesso; `+0x104` the `s16` pitch, `+0x360` the state,
///   `+0x544` the matrix node, `+0x728` the base pitch, `+0x72A` the bob phase,
///   `+0x72E` the message flag, `+0x731` the message mode and `+0x733`/`+0x734`
///   the two `u8` timers.
///
/// # Side effects
/// Writes `+0x104`, `+0x360`, `+0x72A`, `+0x733` and `+0x734`; may send one of
/// the three `0x80B721xx` messages.
///
/// # Safety
/// The node and the `+0x60` vtable must be live.
///
/// # Confidence
/// high - the amplitude, both reload counts, the truncating conversion and the
/// `48.0 + 96.0` range are literal; the only inferred item is that the pad
/// query's first argument is a `f32` range.
pub unsafe fn da_en_gesso_execute_state_in_dokan(this: usize) {
    let gesso = DaEnGesso::at(this);
    gesso_step_countdown_and_angle_80a61b20(this);
    let _ = w141_vcall0(gesso.body_holder_addr(), 0x1C);

    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        let phase = (crate::game::layouts::DaEnGesso::at(this as usize).bob_phase() as i16).wrapping_add(0x1000);
        crate::game::layouts::DaEnGesso::at(this as usize).set_bob_phase(phase as u16);
        let theta = (phase as u16) as f32 * read_f32(crate::platform::rel(W142_F32_80B2D474));
        let value = (crate::game::layouts::DaEnGesso::at(this as usize).turn_target() as i16) as f32
            + read_f32(crate::platform::rel(W142_F32_80B2D478)) * w141_sin16(theta);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((value as i32 as i16 as u16) as i16);
        if phase == 0 {
            let left = crate::game::layouts::DaEnGesso::at(this as usize).bob_count().wrapping_sub(1);
            crate::game::layouts::DaEnGesso::at(this as usize).set_bob_count(left);
            if left == 0 {
                crate::game::layouts::DaEnGesso::at(this as usize).set_timer(0x1E);
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_z(((crate::game::layouts::DaEnGesso::at(this as usize).turn_target() as i16) as u16) as i16);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
    } else if state == 2 {
        let left = crate::game::layouts::DaEnGesso::at(this as usize).timer().wrapping_sub(1);
        crate::game::layouts::DaEnGesso::at(this as usize).set_timer(left);
        if left == 0 {
            crate::game::layouts::DaEnGesso::at(this as usize).set_bob_count(3);
            crate::game::layouts::DActor::at(this as usize).set_action_state(1);
        }
    }

    let range = read_f32(crate::platform::rel(W142_F32_80B2D47C)) + read_f32(crate::platform::rel(W142_F32_80B2D2E4));
    if w142_query_range(range, this as u32) == 0 {
        return;
    }
    if crate::game::layouts::DaEnGesso::at(this as usize).message_flag() != 0 {
        crate::game::enemies::switch_state(this, crate::platform::rel(W142_MSG_80B72110) as usize);
    } else {
        match crate::game::layouts::DaEnGesso::at(this as usize).message_mode() {
            1 => crate::game::enemies::switch_state(this, crate::platform::rel(W142_MSG_80B72110) as usize),
            2 => crate::game::enemies::switch_state(this, crate::platform::rel(W142_MSG_80B72150) as usize),
            3 => crate::game::enemies::switch_state(this, crate::platform::rel(W142_MSG_80B72190) as usize),
            _ => {}
        }
    }
}

// --- 124h. `daEnGesso_c` drifting jet -------------------------------------

/// Drives the `daEnGesso_c` drifting jet until the coast state takes over.
///
/// Both sibling phase steps and the node tick run first. The direction is
/// `yaw + 90` degrees (`+0x104 + 0x4000`): x takes `speed*cos` and y
/// `speed*sin`, added on top of the stored velocity. In state 1 a `+0x733`
/// countdown, on expiry, restores the animation rate to `1.0`, snaps z to
/// `+0x724` and switches to state 2. State 2 decays the speed by `+0x70C` and
/// raises the arrival message once the animation holder reports finished.
///
/// # Original
/// - Ghidra: `FUN_80a63ff0` at `0x80A63FF0` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63ff0_FUN_80a63ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gesso; `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8/0x0EC/0x0F0`
///   the velocity, `+0x104` the `s16` yaw, `+0x10C` the speed, `+0x360` the
///   state, `+0x544` the node, `+0x584` the animation holder, `+0x70C` the
///   deceleration, `+0x724` the z clamp and `+0x733` the `u8` timer.
///
/// # Side effects
/// Writes the position, the speed and `+0x360`, and calls `0x801680E0` /
/// `0x80169020`.
///
/// # Safety
/// The node, the animation holder and the `+0x60` vtable must be live.
///
/// # Confidence
/// high - the quarter-turn offset, the three velocity terms and both state arms
/// are literal; the `0.0` z term is the shipped `0x80B2D3D8` word.
pub unsafe fn da_en_gesso_execute_state_shoot(this: usize) {
    let gesso = DaEnGesso::at(this);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(this));
    gesso_step_countdown_and_angle_80a61b20(this);
    let _ = w141_vcall0(gesso.body_holder_addr(), 0x1C);

    let theta = (crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(0x4000) as u16) as f32
        * read_f32(crate::platform::rel(W142_F32_80B2D474));
    let speed = crate::game::layouts::DBaseActor::at(this as usize).forward_speed();
    let vx = speed * w141_cos16(theta);
    let vy = speed * w141_sin16(theta);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x() + vx);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y() + vy);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + crate::game::layouts::DBaseActor::at(this as usize).speed().z() + read_f32(crate::platform::rel(W142_F32_80B2D3D8)));

    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        let left = crate::game::layouts::DaEnGesso::at(this as usize).timer().wrapping_sub(1);
        crate::game::layouts::DaEnGesso::at(this as usize).set_timer(left);
        if left == 0 {
            w142_set_anim_rate(gesso.anim_holder_addr(), read_f32(crate::platform::rel(W142_F32_80B2D3E0)));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DaEnGesso::at(this as usize).z_clamp());
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if state == 2 {
        crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() - crate::game::layouts::DaEnGesso::at(this as usize).decel());
        if call1(FANM_IS_STOP, gesso.anim_holder_addr()) != 0 {
            crate::game::enemies::switch_state(this, crate::platform::rel(W142_MSG_80B72350) as usize);
        }
    }
}

// --- 124i. `daEnGesso_c` coast stop ---------------------------------------

/// Coasts the `daEnGesso_c` to a stop and raises the stop message.
///
/// The body mirrors the drifting jet but sends the sine to y instead of z and
/// decays the speed by `+0x70C` every frame, flooring it at `0.0`. When the yaw
/// has reached `0` (128 units/frame), the speed has reached the floor and the
/// animation holder reports finished, the stop message fires.
///
/// # Original
/// - Ghidra: `FUN_80a641f0` at `0x80A641F0` (380 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a641f0_FUN_80a641f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gesso; `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8/0x0EC/0x0F0`
///   the velocity, `+0x104` the `s16` yaw, `+0x10C` the speed, `+0x544` the
///   node, `+0x584` the animation holder and `+0x70C` the deceleration.
///
/// # Side effects
/// Writes the position, the speed and the yaw; calls `0x8015F4F0` and
/// `0x80169020`.
///
/// # Safety
/// The node, the animation holder and the `+0x60` vtable must be live.
///
/// # Confidence
/// high - the floor test, the `128` yaw step and the three-way gate are
/// literal; `0x80B2D3D8` is the shipped `0.0`.
pub unsafe fn da_en_gesso_execute_state_shoot_ed(this: usize) {
    let gesso = DaEnGesso::at(this);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(this));
    gesso_step_countdown_and_angle_80a61b20(this);
    let _ = w141_vcall0(gesso.body_holder_addr(), 0x1C);

    let theta = (crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(0x4000) as u16) as f32
        * read_f32(crate::platform::rel(W142_F32_80B2D474));
    let speed = crate::game::layouts::DBaseActor::at(this as usize).forward_speed();
    let vx = speed * w141_cos16(theta);
    let vy = speed * w141_sin16(theta);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x() + vx);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y() + vy);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + crate::game::layouts::DBaseActor::at(this as usize).speed().z() + read_f32(crate::platform::rel(W142_F32_80B2D3D8)));

    let floor = read_f32(crate::platform::rel(W142_F32_80B2D3D8));
    let mut next = crate::game::layouts::DBaseActor::at(this as usize).forward_speed() - crate::game::layouts::DaEnGesso::at(this as usize).decel();
    if next <= floor {
        next = floor;
    }
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(next);

    let arrived = call3(S_LIB_CHASE_ANGLE, (this + DBaseActor::OFFSET_ANGLE + 4) as u32, 0, 0x80);
    if arrived != 0
        && crate::game::layouts::DBaseActor::at(this as usize).forward_speed() <= floor
        && call1(FANM_IS_STOP, gesso.anim_holder_addr()) != 0
    {
        crate::game::enemies::switch_state(this, crate::platform::rel(W142_MSG_80B71F90) as usize);
    }
}

// --- 132b.9 `0x80A62A30` clip-frame crossing at frame 18.0 ------------------

/// Latches four speed words when the `gesso` clip frame crosses `18.0`.
///
/// [`gesso_seed_countdown_on_bgm_accent_80a61b60`] and [`gesso_step_countdown_and_angle_80a61b20`] run first, the `+0x584` clip frame is
/// sampled, the `+0x544` owner steps through its `+0x1C` slot, and the frame is
/// sampled again. When the frame crosses `18.0` upward (`after >= 18.0` and
/// `before < 18.0`) the four words `+0x11C`, `+0x114`, `+0xF4` and `+0xF8` are
/// latched, with `+0xF4` scaled by the signed side table behind `0x8042C1A0`.
/// The two base steps and the two `0x8006CDxx` guards then run, and a finished
/// clip dispatches the BSS state `0x80B71F50`.
///
/// # Original
/// - Ghidra: `FUN_80a62a30` at `0x80A62A30` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a62a30_FUN_80a62a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `gesso` actor; `+0x348` side byte, `+0x584` clip holder,
///   `+0x544` owner, `+0x60` vtable.
///
/// # Side effects
/// May write `+0x114`/`+0x11C`/`+0xF4`/`+0xF8`, steps four helpers and may
/// dispatch the `0x80B71F50` state.
///
/// # Safety
/// Both holders and the side table must be mapped; `0x8042C1A0` is `main.dol`.
///
/// # Confidence
/// high - the two comparison directions, the `s8` table read, the four latched
/// values and the `-0.55` negation are literal.
pub unsafe fn da_en_gesso_execute_state_swim_up(this: usize) {
    let gesso = DaEnGesso::at(this);
    platform::in_frame(crate::platform::rel(0x80A6_1B60u32), || gesso_seed_countdown_on_bgm_accent_80a61b60(this));
    gesso_step_countdown_and_angle_80a61b20(this);

    // fmr f31,f1 keeps the full return register across the virtual call.
    #[cfg(feature = "guest-memory")]
    let get_frame = platform::guest_fn!(BANM_GET_FRAME, fn(u32) -> f64);
    #[cfg(not(feature = "guest-memory"))]
    let get_frame = |holder| f64::from(call1_ret_f32(BANM_GET_FRAME, holder));
    let before = get_frame(gesso.anim_holder_addr());
    let owner_vtable = platform::read_u32(crate::game::layouts::DaEnGesso::at(this as usize).body_holder_addr() as usize) as usize;
    call1(platform::read_u32(owner_vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, gesso.body_holder_addr());
    let after = get_frame(gesso.anim_holder_addr());

    let threshold = f64::from(read_f32(crate::platform::rel(CROSS_FRAME)));
    if after >= threshold && before < threshold {
        // observed: `lbzx` + `extsb` on the side table, so the entry is signed.
        let side = platform::read_u8(
            0x8042_C1A0 + crate::game::layouts::DActor::at(this as usize).facing() as usize,
        ) as i8;
        // The signed conversion spills the biased double at r1+8.
        let conversion = platform::GuestLocal::at_frame(8, [0x4330_0000, (side as i32 as u32) ^ 0x8000_0000]);
        let _ = conversion.as_ptr();
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(ACCEL_TURN)));
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(GRAVITY_TURN)));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(side as f32 * read_f32(crate::platform::rel(0x80B2_D2C8)));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(-read_f32(crate::platform::rel(0x80B2_D2CC)));
    }

    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    gesso_damp_y_speed_toward_target_80a61e60(this);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    platform::in_frame(crate::platform::rel(0x80A6_1D90u32), || gesso_set_angles_from_height_diff_80a61d90(this));

    if call1(FANM_IS_STOP, gesso.anim_holder_addr()) != 0 {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(STATE_SWIMWAIT as u32),
        );
    }
}

// --- 132b.17 `0x80A638F0` left-edge x walk with two forward probes ----------

/// Steps the actor 0.5 units left, clamps to `+0x71C - 4.0`, then probes.
///
/// [`gesso_step_countdown_and_angle_80a61b20`] and the `+0x544` owner step run first. The x position is
/// moved left by `0.5` and clamped upward to `*(f32 *)(this + 0x71C) - 4.0`.
/// The `+0x104` angle is then turned toward the `+0x728` `s16` target with
/// amount `48.0` and rate `0x80`, and two forward probes at `96.0` and `144.0`
/// select the state: a hit at `96.0` dispatches `0x80B722D0`, a miss at both
/// distances dispatches `0x80B72210`.
///
/// # Original
/// - Ghidra: `FUN_80a638f0` at `0x80A638F0` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a638f0_FUN_80a638f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `gesso`-block actor; `+0xAC` x, `+0x71C` the walk limit,
///   `+0x104` the roll angle, `+0x728` the target angle, `+0x544` the owner.
///
/// # Side effects
/// Writes `+0xAC` (twice at most) and `+0x104`, and may dispatch one of two
/// state objects.
///
/// # Safety
/// The owner vtable, the `main.dol` wall query and the state objects must be
/// live.
///
/// # Confidence
/// high - the two offsets, both probe distances, the clamp direction and the two
/// state words are literal.
pub unsafe fn da_en_gesso_execute_state_set_up_right(this: usize) {
    let gesso = DaEnGesso::at(this);
    gesso_step_countdown_and_angle_80a61b20(this);
    let owner_vtable = platform::read_u32(crate::game::layouts::DaEnGesso::at(this as usize).body_holder_addr() as usize) as usize;
    call1(platform::read_u32(owner_vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, gesso.body_holder_addr());

    let moved = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - read_f32(crate::platform::rel(WALK_STEP));
    let limit = crate::game::layouts::DaEnGesso::at(this as usize).move_limit() - read_f32(crate::platform::rel(WALK_MARGIN));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(moved);
    if moved < limit {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(limit);
    }

    let near = read_f32(crate::platform::rel(PROBE_NEAR));
    let base = read_f32(crate::platform::rel(TURN_AMOUNT));
    let far = (base as f64 + near as f64) as f32;
    call4_f64(
        S_LIB_CHASE_ANGLE,
        base as f64,
        (this + DBaseActor::OFFSET_ANGLE + 4) as u32,
        crate::game::layouts::DaEnGesso::at(this as usize).turn_target() as i16 as i32 as u32,
        0x80,
    );

    if call2_f64(W142_FN_80097800, near as f64, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(STATE_SHOOTREADY as u32));
    } else if call2_f64(W142_FN_80097800, far as f64, this as u32) == 0 {
        w130_state_call(this, crate::platform::rel(STATE_CANCELSETUP_RIGHT as u32));
    }
}

// --- 132b.18 `0x80A63A30` right-edge twin of the x walk ---------------------

/// Right-edge twin of [`da_en_gesso_execute_state_set_up_right`]: `+0.5` step, `+4.0` limit, other state.
///
/// The x position moves right by `0.5` and is clamped **downward** to
/// `*(f32 *)(this + 0x71C) + 4.0`. The angle, the two probes and the hit state
/// `0x80B722D0` are shared with the left twin; the miss state is
/// `0x80B72250`.
///
/// # Original
/// - Ghidra: `FUN_80a63a30` at `0x80A63A30` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a63a30_FUN_80a63a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the same actor layout as [`da_en_gesso_execute_state_set_up_right`].
///
/// # Side effects
/// Writes `+0xAC` and `+0x104`, and may dispatch one of two state objects.
///
/// # Safety
/// Same requirements as the left twin.
///
/// # Confidence
/// high - instruction-for-word identical to the left twin apart from the two
/// documented sign changes and the miss state.
pub unsafe fn da_en_gesso_execute_state_set_up_left(this: usize) {
    let gesso = DaEnGesso::at(this);
    gesso_step_countdown_and_angle_80a61b20(this);
    let owner_vtable = platform::read_u32(crate::game::layouts::DaEnGesso::at(this as usize).body_holder_addr() as usize) as usize;
    call1(platform::read_u32(owner_vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, gesso.body_holder_addr());

    let moved = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + read_f32(crate::platform::rel(WALK_STEP));
    let limit = read_f32(crate::platform::rel(WALK_MARGIN)) + crate::game::layouts::DaEnGesso::at(this as usize).move_limit();
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(moved);
    if limit < moved {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(limit);
    }

    let near = read_f32(crate::platform::rel(PROBE_NEAR));
    let base = read_f32(crate::platform::rel(TURN_AMOUNT));
    let far = (base as f64 + near as f64) as f32;
    call4_f64(
        S_LIB_CHASE_ANGLE,
        base as f64,
        (this + DBaseActor::OFFSET_ANGLE + 4) as u32,
        crate::game::layouts::DaEnGesso::at(this as usize).turn_target() as i16 as i32 as u32,
        0x80,
    );

    if call2_f64(W142_FN_80097800, near as f64, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(STATE_SHOOTREADY as u32));
    } else if call2_f64(W142_FN_80097800, far as f64, this as u32) == 0 {
        w130_state_call(this, crate::platform::rel(STATE_CANCELSETUP_LEFT as u32));
    }
}

// --- 136b.2 `0x80A637E0` `daEnGesso_c` near-player state select --------------

/// Steps the `gesso` angle and picks one of two swim states from the x band.
///
/// The `+0x737` countdown [`gesso_step_countdown_and_angle_80a61b20`] and the `+0x544` owner step run
/// first, then `+0x104` is turned toward the `(s16)` target at `+0x728` by
/// `0x80` through [`FN_8015F4F0`]. The `0x80097800` x-only player probe is run
/// at `96.0` and then, only on a miss, at `144.0 = 48.0 + 96.0`: a hit at `96`
/// selects `0x80B722D0`, a miss at both selects `0x80B721D0`, and the middle
/// band leaves the state untouched.
///
/// # Original
/// - Ghidra: `FUN_80a637e0` at `0x80A637E0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a637e0_FUN_80a637e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `gesso` actor; `+0x544` the animation owner, `+0x104` the
///   roll angle, `+0x728` the target angle.
///
/// # Side effects
/// Advances `+0x104` and may dispatch one of two BSS state objects through the
/// `+0x60`/`+0xD4` slot.
///
/// # Safety
/// The `+0x544` owner, its vtable and both state objects must be live.
///
/// # Confidence
/// high - both bands, the `48 + 96` sum, the `0x80` step and the two state
/// words are literal; both `main.dol` helpers are decoded in the spec.
pub unsafe fn da_en_gesso_execute_state_set_up_normal(this: usize) {
    let gesso = DaEnGesso::at(this);
    gesso_step_countdown_and_angle_80a61b20(this);
    let owner = platform::read_u32(crate::game::layouts::DaEnGesso::at(this as usize).body_holder_addr() as usize) as usize;
    let owner_holder_obj = AgHolder::at(owner as usize);
    call1(owner_holder_obj.unk_1c() as usize, gesso.body_holder_addr());

    let target = (crate::game::layouts::DaEnGesso::at(this as usize).turn_target() as i16) as i32;
    call3(S_LIB_CHASE_ANGLE, (this + DBaseActor::OFFSET_ANGLE + 4) as u32, target as u32, 0x80);

    let near = read_f32(crate::platform::rel(W154_F32_80B2D2E4));
    let far = read_f32(crate::platform::rel(W154_F32_80B2D47C)) + near;
    if call2_f64(W142_FN_80097800, near as f64, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(STATE_SHOOTREADY as u32));
    } else if call2_f64(W142_FN_80097800, far as f64, this as u32) == 0 {
        w130_state_call(this, crate::platform::rel(STATE_CANCELSETUP_NORMAL as u32));
    }
}


/// Allocates and constructs the `0x738`-byte `gesso` actor.
///
/// The body allocates `0x738` bytes, runs the base actor constructor
/// (`0x80094E80`), installs class vtable `0x80B48348` at `+0x60`, then
/// initialises the model holder at `+0x524`, the body holder at `+0x544`,
/// the animation holder at `+0x584`, the small polymorphic helper at
/// `+0x5BC`, and clears the fields `+0x6D0`, `+0x6D4`, `+0x6D8`, `+0x6D9`,
/// `+0x6DC`, `+0x6E0` and `+0x732`.
///
/// # Original
/// - Ghidra: `FUN_80a61470` at `0x80A61470` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61470_FUN_80a61470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or zero on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]: the allocator and base
/// constructors must be live.
///
/// # Confidence
/// high - size, vtable and every offset/store are explicit; the `gesso` class
/// label is inferred from the model bound by [`gesso_bind_model_and_anim_holders_80a61830`].
pub unsafe fn alloc_gesso_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x738) as usize;
    let gesso = DaEnGesso::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(DAT_80B48348) as u32);
        call1(D_HEAP_ALLOCATOR_CT, gesso.model_holder_addr());
        gesso.set_model(0);
        call1(MDL_CT, gesso.body_holder_addr());
        call1(FANM_CT, gesso.anim_holder_addr());
        platform::write_u32(gesso.anim_holder_addr() as usize, crate::platform::rel(DAT_80B330E0) as u32);
        call1(EFFECT_CT, gesso.helper_addr());
        platform::write_u32(gesso.helper_addr() as usize, DAT_80329958);
        gesso.set_unk_6d0(0);
        gesso.set_unk_6d4(0);
        gesso.set_unk_6d8(0);
        gesso.set_unk_6d9(0);
        gesso.set_unk_6dc(0);
        gesso.set_unk_6e0(0);
        gesso.set_phase_counter(0);
    }
    actor
}

/// Returns the constant data word `0x80377A04`.
///
/// The class state table uses this producer for a descriptor's tenth word,
/// the same pattern as [`return_data_80357bf4_80a5f510`] in the `daEnGabon_c` block.
///
/// # Original
/// - Ghidra: `FUN_80a61540` at `0x80A61540` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61540_FUN_80a61540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn return_data_80377a04_80a61540() -> u32 {
    0x8037_7A04
}

/// Binds the `gesso` model and its two animation clips.
///
/// The body clears the clip-index byte at `+0x735`, resets the model holder
/// at `+0x524`, loads `g3d/gesso.brres` under the name `gesso`, stores the
/// model at `+0x540`, attaches the `gesso` body clip to `+0x544`, looks up
/// the `break` clip from the table at [`PTR_BREAK_80B2D360`], binds the body
/// and break clips into `+0x584`, and finishes the holder setup.
///
/// # Original
/// - Ghidra: `FUN_80a61830` at `0x80A61830` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61830_FUN_80a61830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the model block at `+0x524`.
///
/// # Side effects
/// Loads one model, rewrites three holders and stores the model at `+0x540`.
///
/// # Safety
/// The holders must be unbound or valid, and the resource manager at
/// `0x8042A038` must be live.
///
/// # Confidence
/// high - both asset names, the clip table and every bind call are explicit.
pub unsafe fn gesso_bind_model_and_anim_holders_80a61830(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    gesso.set_clip_index(0);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        gesso.model_holder_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_GESSO) as u32,
        crate::platform::rel(STR_G3D_GESSO_BRRES) as u32,
    ) as usize;
    gesso.set_model(model as u32);

    let body_clip = call2(RES_FILE_GET_RES_MDL, (actor + DaEnGesso::OFFSET_MODEL) as u32, crate::platform::rel(STR_GESSO) as u32) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    call6(
        MDL_CREATE,
        gesso.body_holder_addr(),
        body_slot.as_mut_ptr() as u32,
        gesso.model_holder_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, gesso.body_holder_addr());

    let break_clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnGesso::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(PTR_BREAK_80B2D360)),
    ) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut break_slot = crate::platform::GuestLocal::new( [break_clip as u32]);
    call5(
        ANM_CHR_CREATE,
        gesso.anim_holder_addr(),
        body_slot.as_mut_ptr() as u32,
        break_slot.as_mut_ptr() as u32,
        gesso.model_holder_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, gesso.model_holder_addr());
}

/// Runs class-vtable slot `+0x294` on the actor and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a61a40` at `0x80A61A40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61a40_FUN_80a61a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose class vtable is at `+0x60`.
///
/// # Returns
/// Always `1`; the slot's own result is discarded.
///
/// # Side effects
/// One virtual call.
///
/// # Safety
/// The vtable and the slot must be valid.
///
/// # Confidence
/// medium - the dispatch is explicit; the slot's role is outside this lane.
pub unsafe fn da_en_gesso_do_delete(actor: usize) -> u32 {
    call1(vmethod(actor, VPTR, 0x294), actor as u32);
    1
}

/// Binds one `break`-family clip and applies two blend rates.
///
/// The body writes the clip index to `+0x735`, looks the indexed name up in
/// the table at [`PTR_BREAK_80B2D360`], attaches it to the animation holder
/// `+0x584` with the body holder `+0x544`, applies `frame` through
/// `0x80169F80`, then applies `blend` through `0x801680E0`.
///
/// # Original
/// - Ghidra: `FUN_80a61a80` at `0x80A61A80` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61a80_FUN_80a61a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - first animation rate (the export prints it as a promoted
///   `undefined8`, i.e. the `f64` in `f1`).
/// * `blend` - second rate, applied after the clip is attached.
/// * `actor` - `gesso` actor.
/// * `index` - entry of the break-clip table at `0x80B2D360`.
/// * `flag` - loop flag for `0x801651F0`.
///
/// # Side effects
/// Rebinds `+0x584` and writes `+0x735`.
///
/// # Safety
/// The model and animation holders must be valid and `index` must be in the
/// table.
///
/// # Confidence
/// high - both rates, the table index and every call are explicit.
pub unsafe fn gesso_set_clip_by_index_with_frame_and_rate_80a61a80(frame: f64, blend: f64, actor: usize, index: u32, flag: u32) {
    let gesso = DaEnGesso::at(actor);
    gesso.set_clip_index(index as u8);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnGesso::OFFSET_MODEL) as u32,
        crate::game::layouts::AgTblPtrBreak80b2d360::at(crate::platform::rel(PTR_BREAK_80B2D360)).item_0(index as usize),
    ) as usize;
    let mut clip_slot = crate::platform::GuestLocal::at_frame(8, [clip as u32]);
    call4(
        ANM_CHR_SET_ANM,
        gesso.anim_holder_addr(),
        gesso.body_holder_addr(),
        clip_slot.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        frame,
        gesso.body_holder_addr(),
        gesso.anim_holder_addr(),
    );
    call2_f64(BANM_SET_RATE, blend, gesso.anim_holder_addr());
}

/// Advances the `+0x737` countdown and steps the `+0x102` angle.
///
/// When the byte at `+0x737` is non-zero it is decremented. A resulting zero
/// clears the halfword angle at `+0x102`; any other value adds `0x800` to
/// that angle. The body returns immediately when the counter is already
/// zero.
///
/// # Original
/// - Ghidra: `FUN_80a61b20` at `0x80A61B20` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61b20_FUN_80a61b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the countdown at `+0x737`.
///
/// # Side effects
/// Writes `+0x737` and `+0x102`.
///
/// # Safety
/// The actor must be valid.
///
/// # Confidence
/// high - the guard, decrement and both stores are explicit; only the role of
/// the angle is inferred.
pub unsafe fn gesso_step_countdown_and_angle_80a61b20(actor: usize) {
    let body = DBaseActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    let count = gesso.countdown();
    if count == 0 {
        return;
    }
    let next = count.wrapping_sub(1);
    if next == 0 {
        body.angle().set_y(0);
    } else {
        let angle = (body.angle().y()).wrapping_add(0x800);
        body.angle().set_y((angle) as i16);
    }
    gesso.set_countdown(next);
}

/// Seeds the `+0x737` countdown when the horizontal input is held.
///
/// If the countdown is zero and `0x8006A200(1)` reports the input bit, the
/// counter is set to `0x20`.
///
/// # Original
/// - Ghidra: `FUN_80a61b60` at `0x80A61B60` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61b60_FUN_80a61b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the countdown at `+0x737`.
///
/// # Side effects
/// May write `+0x737`; calls the input query.
///
/// # Safety
/// The input manager used by `0x8006A200` must be live.
///
/// # Confidence
/// medium - the branch and store are explicit; the exact input bit is
/// inferred from the shared `0x8006A200(1)` call.
pub unsafe fn gesso_seed_countdown_on_bgm_accent_80a61b60(actor: usize) {
    if crate::game::layouts::DaEnGesso::at(actor as usize).countdown() == 0 && call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 1) != 0 {
        crate::game::layouts::DaEnGesso::at(actor as usize).set_countdown(0x20);
    }
}

/// Snapshots clip matrix 0 into the actor vector at `+0x710`.
///
/// The body reads animation matrix index `0` through `0x80168180` and copies
/// its three translation words into `+0x710..+0x718` through `0x8016F130`.
///
/// # Original
/// - Ghidra: `FUN_80a61bb0` at `0x80A61BB0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61bb0_FUN_80a61bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the animation holder at `+0x544`.
///
/// # Side effects
/// Writes three words at `+0x710`.
///
/// # Safety
/// The animation holder and its clip must be valid.
///
/// # Confidence
/// high - the matrix index and the three-word copy are explicit.
pub unsafe fn gesso_snapshot_node0_world_position_80a61bb0(actor: usize) {
    let gesso = DaEnGesso::at(actor);
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        gesso.body_holder_addr(),
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        (actor + DaEnGesso::OFFSET_SNAPSHOT_X) as u32,
    );
}

/// Rebuilds the actor matrix with a yaw offset and the three animation angles.
///
/// The body rotates the position at `+0xAC..+0xB4` and angles at
/// `+0x100..+0x104` through `0x80064AF0`, builds the base matrix at `+0x7C`
/// with `0x801C0BD0`, multiplies in a `+0xD4` yaw, applies the `+0x104`
/// angle, multiplies in the negated yaw, applies the `+0x102` and `+0x100`
/// angles, commits the matrix and vector at `+0x464..+0x46C` to the
/// animation holder `+0x544`, and finally snapshots clip matrix 0.
///
/// # Original
/// - Ghidra: `FUN_80a61c00` at `0x80A61C00` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61c00_FUN_80a61c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the position, angles and yaw fields.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, commits it to `+0x544`, and updates the
/// `+0x710` snapshot through [`gesso_snapshot_node0_world_position_80a61bb0`].
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - every matrix call, angle source and commit order is explicit.
pub unsafe fn gesso_rebuild_model_matrix_with_pivoted_roll_80a61c00(actor: usize) {
    let body = DBaseActor::at(actor);
    let en = DEn::at(actor);
    let gesso = DaEnGesso::at(actor);
    let mut position = crate::platform::GuestLocal::at_frame(0x28, [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::at_frame(0x14, [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);

    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    call4_f64x3(
        PSMTX_TRANS,
        x as f64,
        y as f64,
        z as f64,
        body.matrix_addr(),
    );

    // observed: the yaw at `+0xD4` is applied twice, once positive and once
    // negative, bracketing the `+0x104` angle.
    let mut yaw_matrix = crate::platform::GuestLocal::at_frame_unwritten(0x68, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        0.0,
        body.center_offset().y() as f64,
        0.0,
        yaw_matrix.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        yaw_matrix.as_mut_ptr() as u32,
        body.matrix_addr(),
    );
    let mut third_angle = crate::platform::GuestLocal::at_frame(0x10, [angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    let mut yaw_matrix = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        0.0,
        -(body.center_offset().y() as f64),
        0.0,
        yaw_matrix.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        yaw_matrix.as_mut_ptr() as u32,
        body.matrix_addr(),
    );
    let mut middle_angle = crate::platform::GuestLocal::at_frame(0xC, [angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::at_frame(8, [angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first_angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, gesso.body_holder_addr(), body.matrix_addr());
    let mut vector = crate::platform::GuestLocal::at_frame(0x1C, [
        en.boyo_scale().x().to_bits(),
        en.boyo_scale().y().to_bits(),
        en.boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        gesso.body_holder_addr(),
        vector.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, gesso.body_holder_addr(), 0);
    platform::in_frame(crate::platform::rel(0x80A6_1BB0u32), || gesso_snapshot_node0_world_position_80a61bb0(actor));
}

/// Turns the height difference from `+0x714` into the angle words at
/// `+0x704`, `+0x6EC` and `+0x6F8`.
///
/// The body first calls [`gesso_rebuild_model_matrix_with_pivoted_roll_80a61c00`], then scales
/// `(+0x714 - +0xB0)` by `4096.0` and stores the integer as `+0x704`, its
/// `+0x8000` shifted copy as `+0x6EC`, and its `-0x8000` shifted copy as
/// `+0x6F8`. It finishes by enabling the physics flag `0x8006EF40` and
/// clearing the contact state through `0x8006FA40`.
///
/// # Original
/// - Ghidra: `FUN_80a61d90` at `0x80A61D90` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61d90_FUN_80a61d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the reference height at `+0x714`.
///
/// # Side effects
/// Writes three angle words and touches the physics record at `+0x1EC`.
///
/// # Safety
/// The actor and its physics record must be valid.
///
/// # Confidence
/// medium - the arithmetic and stores are explicit; the angle word roles are
/// inferred from the `0x8000` half-turn offsets.
pub unsafe fn gesso_set_angles_from_height_diff_80a61d90(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    platform::in_frame(crate::platform::rel(0x80A6_1C00u32), || gesso_rebuild_model_matrix_with_pivoted_roll_80a61c00(actor));
    let angle = crate::rel_fill::fctiwz(
        read_f32(crate::platform::rel(DAT_80B2D3EC)) * (gesso.snapshot_height() - body.pos().y()),
    ) as i32;
    gesso.set_angle_base(angle);
    gesso.set_angle_plus(angle.wrapping_add(0x8000));
    gesso.set_angle_minus(angle.wrapping_sub(0x8000));
    call2(D_BC_CHECK_HEAD, act.bc().addr, 0);
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);
}

/// Damps the y speed at `+0xEC` towards `+0xF8` by the step at `+0x114`.
///
/// The body moves the current speed one step towards the target and clamps
/// it so it never overshoots. It is the same helper shape as `0x8006CD90`
/// but uses the `+0x114` step and `+0xF8` target.
///
/// # Original
/// - Ghidra: `FUN_80a61e60` at `0x80A61E60` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61e60_FUN_80a61e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the speed at `+0xEC`.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// The actor must be valid.
///
/// # Confidence
/// high - the two clamp branches are explicit.
pub unsafe fn gesso_damp_y_speed_toward_target_80a61e60(actor: usize) {
    let body = DBaseActor::at(actor);
    let target = body.speed_target().y();
    let mut current = body.speed().y();
    if current < target {
        current += body.gravity();
        if current > target {
            current = target;
        }
    } else if current > target {
        current -= body.gravity();
        if current < target {
            current = target;
        }
    }
    body.speed().set_y(current);
}

/// Tests whether the actor is strictly below a nearby participant.
///
/// The body resolves the participant through `0x80064740` and compares the
/// actor's `+0xB0` height with the participant's `+0xB0` plus its `+0x1030`
/// height offset and the `48.0` tolerance. It returns false when no
/// participant is found.
///
/// # Original
/// - Ghidra: `FUN_80a61eb0` at `0x80A61EB0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61eb0_FUN_80a61eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Returns
/// `true` when the participant is more than `48.0` above the actor.
///
/// # Side effects
/// The spatial query writes its five-word scratch buffer only.
///
/// # Safety
/// The actor and any returned participant must be live.
///
/// # Confidence
/// medium - the comparison is explicit; `0x80064740`'s return is modelled
/// from its callers because the export declares it `void`.
pub unsafe fn gesso_is_below_near_participant_80a61eb0(actor: usize) -> bool {
    let body = DBaseActor::at(actor);
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
    let other = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    let other_obj = DaEnGessoOther::at(other as usize);
    let other_body = DBaseActor::at(other as usize);
    if other == 0 {
        false
    } else {
        body.pos().y()
            < other_body.pos().y() + other_obj.unk_1030() + read_f32(crate::platform::rel(DAT_80B2D2DC))
    }
}

/// Tests whether the actor is strictly below a nearby participant with the
/// `8.0` tolerance.
///
/// Same flow as [`gesso_is_below_near_participant_80a61eb0`] but uses the constant at
/// [`DAT_80B2D2E0`] instead of `48.0`.
///
/// # Original
/// - Ghidra: `FUN_80a61f20` at `0x80A61F20` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61f20_FUN_80a61f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor.
///
/// # Returns
/// `true` when the participant is more than `8.0` above the actor.
///
/// # Side effects
/// None beyond the spatial query scratch buffer.
///
/// # Safety
/// The actor and any returned participant must be live.
///
/// # Confidence
/// medium - identical flow to [`gesso_is_below_near_participant_80a61eb0`]; only the tolerance differs.
pub unsafe fn gesso_is_below_near_participant_tol8_80a61f20(actor: usize) -> bool {
    let body = DBaseActor::at(actor);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    let other = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    let other_obj = DaEnGessoOther::at(other as usize);
    let other_body = DBaseActor::at(other as usize);
    if other == 0 {
        false
    } else {
        body.pos().y()
            < other_body.pos().y() + other_obj.unk_1030() + read_f32(crate::platform::rel(DAT_80B2D2E0))
    }
}

/// Chooses which side/variant the actor should use for this phase.
///
/// The body advances the two-bit phase counter at `+0x732`, resolves the
/// nearest participant, and returns, in order: the actor's own `+0x348`
/// byte when no participant exists; the participant's `+0x348` byte when
/// the actor flag word `+0x4` has bit 0 set; `0x800B2EE0(2)` on the phase
/// `3`; otherwise whether the query's first float is below zero.
///
/// # Original
/// - Ghidra: `FUN_80a61f90` at `0x80A61F90` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61f90_FUN_80a61f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the phase byte at `+0x732`.
///
/// # Returns
/// The selected variant/side value.
///
/// # Side effects
/// Writes `+0x732`; may call `0x800B2EE0`.
///
/// # Safety
/// The actor and any returned participant must be live.
///
/// # Confidence
/// medium - every branch is explicit; `0x800B2EE0` and the role of the
/// variant byte are outside this lane.
pub unsafe fn gesso_choose_facing_variant_80a61f90(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let fbase = FBase::at(actor);
    let gesso = DaEnGesso::at(actor);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(8, [0.0f32; 5]);
    let other = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    let other_obj = DActor::at(other as usize);
    let phase = gesso.phase_counter().wrapping_add(1) & 3;
    gesso.set_phase_counter(phase);

    if other == 0 {
        return act.facing() as u32;
    }
    if (fbase.params() & 1) == 1 {
        return other_obj.facing() as u32;
    }
    if phase == 3 {
        return call1(D_GAME_COM_RND_INT, 2);
    }
    (scratch[0] < read_f32(crate::platform::rel(DAT_80B2D3D8))) as u32
}

/// Stores the model snapshot offsets at `+0x164` and `+0x168`.
///
/// The forward offset is `+0x710 - +0xAC`. The height offset is
/// `(+0x714 - 2.0) - +0xB0`, i.e. the reference height one body length above
/// the current y position. Both destinations are floats.
///
/// # Original
/// - Ghidra: `FUN_80a61d60` at `0x80A61D60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61d60_FUN_80a61d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gesso` actor with the position at `+0xAC..+0xB4` and the
///   snapshot height at `+0x714`.
///
/// # Side effects
/// Writes two floats at `+0x164` and `+0x168`.
///
/// # Safety
/// The actor must be valid.
///
/// # Confidence
/// high - both differences and the only two stores are explicit; the `2.0`
/// height correction is read from `0x80B2D3E8`.
pub unsafe fn gesso_store_snapshot_offsets_80a61d60(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let gesso = DaEnGesso::at(actor);
    act.cc().set_unk_20((gesso.snapshot_height() - read_f32(crate::platform::rel(DAT_80B2D3E8))) - body.pos().y());
    act.cc().set_unk_1c(gesso.snapshot_x() - body.pos().x());
}

// ---------------------------------------------------------------------------
// The `gessoMini` child block (`0x80A65350..0x80A66C40`)
//
// `0x80A65850` binds the model `gessoMini` from `g3d/gessoMini.brres`, the
// same two-call pattern as the parent binder [`gesso_bind_model_and_anim_holders_80a61830`]. The class table
// therefore labels this block `// inferred: gessoMini`; no `StateID` string is
// referenced by its code, so the handlers keep `fn_<address>` names.
// ---------------------------------------------------------------------------

/// `gessoMini` registration callback (first variant).
///
/// Clears the registered state through `0x8015F800` and, only for a positive
/// `mode`, runs the extra dispose call `0x802B9280`; the state pointer is
/// returned unchanged. Byte-identical to [`s_f_state_id_da_en_gake_noko_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a65350` at `0x80A65350` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65350_FUN_80a65350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the guard, comma-evaluated call and `> 0` test are explicit.
pub unsafe fn release_object_and_free_80a65350(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// `gessoMini` registration callback (second variant).
///
/// Byte-for-byte the same flow as [`release_object_and_free_80a65350`]; the class state table
/// installs this copy on another record.
///
/// # Original
/// - Ghidra: `FUN_80a653b0` at `0x80A653B0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a653b0_FUN_80a653b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the body is identical to [`release_object_and_free_80a65350`].
pub unsafe fn s_f_state_virtual_id_da_en_gesso_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the constant data word `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80a65410` at `0x80A65410` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65410_FUN_80a65410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn return_data_80357bf4_80a65410() -> u32 {
    0x8035_7BF4
}

/// Walks up to five `+0x30` child links while a vtable predicate returns zero.
///
/// Every step reads the child at `+0x30`, calls vtable slot `+0x0C` on it,
/// and stops when that predicate becomes non-zero. If five consecutive
/// children fail, the search recurses on the next child. This is the
/// `gessoMini` copy of [`s_f_state_virtual_id_da_en_gake_noko_super_id`]; the export prints it as five nested
/// `if` blocks instead of a loop.
///
/// # Original
/// - Ghidra: `FUN_80a65500` at `0x80A65500` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65500_FUN_80a65500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first node of the chain.
///
/// # Returns
/// The last node whose child failed the predicate, or the recursive result.
///
/// # Side effects
/// Up to five virtual predicate calls per level.
///
/// # Safety
/// Every reachable child and its vtable must be valid.
///
/// # Confidence
/// medium - the five-step unrolling is explicit; the predicate owner is
/// outside this lane.
pub unsafe fn s_f_state_virtual_id_da_en_gesso_super_id(node: usize) -> usize {
    let mut current = node;
    for _ in 0..4 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }

    let child = AgOwnerChainNode::at(current as usize).owner() as usize;
    let vtable = platform::read_u32(child) as usize;
    if call1(platform::read_u32(vtable + 0xC) as usize, child as u32) != 0 {
        return current;
    }
    platform::in_frame(crate::platform::rel(0x80A6_5500u32), || s_f_state_virtual_id_da_en_gesso_super_id(AgOwnerChainNode::at(current as usize).owner() as usize))
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The body calls `strrchr` (`0x802E1C40`) on the supplied name and on the
/// object's own name obtained through vtable `+0x20`, then compares the two
/// suffixes with `strcmp` (`0x802E1AB4`). Same predicate as
/// [`s_f_state_id_da_en_gake_noko_is_same_name`], duplicated for the `gessoMini` table.
///
/// # Original
/// - Ghidra: `FUN_80a655e0` at `0x80A655E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a655e0_FUN_80a655e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose first word is a vtable.
/// * `state_name` - NUL-terminated state name, with or without a `:` prefix.
///
/// # Returns
/// `true` when the suffixes match.
///
/// # Side effects
/// None; both helpers only read strings.
///
/// # Safety
/// Both names must be valid NUL-terminated strings and the vtable slot must
/// return a valid string pointer.
///
/// # Confidence
/// medium - the flow and both string helpers are explicit; the state-name
/// role is inferred from the neighbouring callbacks.
pub unsafe fn s_f_state_id_da_en_gesso_is_same_name(object: usize, state_name: usize) -> bool {
    let mut suffix = state_name as u32;
    let colon = call2(STRRCHR, state_name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = (colon + 1) as u32;
    }

    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix) == 0
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a656a0` at `0x80A656A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a656a0_FUN_80a656a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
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
pub unsafe fn s_f_state_id_da_en_gesso_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a656d0` at `0x80A656D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a656d0_FUN_80a656d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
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
pub unsafe fn s_f_state_id_da_en_gesso_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Frame gate: bumps the `+0x736` byte and, every 64th frame, tail-calls
/// `0x80078470`.
///
/// # Original
/// - Ghidra: `FUN_80a61e10` at `0x80A61E10` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61e10_FUN_80a61e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x736` is the frame-counter byte.
///
/// # Side effects
/// Stores `+0x736 = byte + 1`. When the new value passes `& 0x3F == 0` the body
/// tail-branches to `0x80078470` with `r3 = *(u32*)0x80429DD0`, `r4 = 1`,
/// `r5 = 1`, `f1 = 2.0 + 8.0` and `f2 = *(f32*)(r3 + 0x714)` (`256.0` in the
/// shipped image).
///
/// # Safety
/// The counter, the global holder at `0x80429DD0` and the callee's state must
/// be valid.
///
/// # Confidence
/// medium - the sixteen words are exact (the export truncates at the tail
/// branch), but `0x80078470` has no `functions.tsv` row and no export, so it is
/// called by address and its role is inferred from the `(r3..r5, f1, f2)` shape.
pub unsafe fn gesso_every_64_frames_call_80078470_80a61e10(this: usize) {
    let counter = crate::game::layouts::DaEnGesso::at(this as usize).frame_counter().wrapping_add(1);
    crate::game::layouts::DaEnGesso::at(this as usize).set_frame_counter(counter);
    // observed: `rlwinm. r0,r0,0,26,31` + `bnelr` - return unless the low six
    // bits of the new counter are zero.
    if counter & 0x3F != 0 {
        return;
    }

    // observed: r3 is replaced by the global before the tail branch, so the
    // callee's first argument is the global, not `this`.
    let owner = platform::read_u32(PTR_80429DD0) as usize;
    // observed 0x80A61E2C/0x80A61E44: `lfs f0,0x710(r7)` / `lfs f2,0x714(r7)` with
    // r7 = this, so the addend and the scale are the actor snapshot fields.
    let fade = read_f32(crate::platform::rel(DATA_80B2D3E4)) + crate::game::layouts::DaEnGesso::at(this as usize).snapshot_x();
    let scale = crate::game::layouts::DaEnGesso::at(this as usize).snapshot_height();
    call5_f64x2(
        W138_FN_80078470,
        fade as f64,
        scale as f64,
        owner as u32,
        1,
        1,
    );
}
