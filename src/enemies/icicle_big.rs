//! daEnBigIcicle_c: the falling big icicle (the scan and src/enemies/icicle_big.rs both describe this class).
//! A large icicle that is an aim target, is launched by a projectile, then falls in phases with a sway and a spin.
//! States: ParentWait (aim), ParentChildDel (watch the projectile), AnmWait (growth), DownWait (hit check),
//! Vibration (vanish), DownMove (fall), DownMoveAgain (sway).
//! Start at da_en_big_icicle_execute_state_down_move (fall step) and da_en_big_icicle_execute_state_parent_wait (aim state); the model build is icicle_big_build_model_and_anims_80a11ee0.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl80B2AF20, Tbl80B2AF40, Tbl80B35678};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnBigIcicle};
use crate::game::layouts::{DActorMultiState, DBaseActor, DEn, FBase, IcicleContact, IcicleEffect, IciclePlayer, IcicleProjectile, IcicleTarget};

/// `dBg_ctr_c::calc( void )`.
const D_BG_CTR_CALC: usize = 0x8007_FDA0;
/// `dQuake_c::startShockAll( dQuake_c::TYPE_SHOCK_e, int, int, bool )`.
const D_QUAKE_START_SHOCK_ALL: usize = 0x800D_8C60;
/// `fManager_c::searchBaseByProfName( unsigned short, const fBase_c* )`.
const F_MANAGER_SEARCH_BASE_BY_PROF_NAME: usize = 0x8016_2D50;
/// `SndObjctCmnMap::holdSound( unsigned long, int, const nw4r::math::VEC2&, unsigned long )`.
const SND_OBJCT_CMN_MAP_HOLD_SOUND: usize = 0x8019_9390;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_PARENT_CHILD_DEL: u32 = 0x80B6_EFD8;
const STATE_PARENT_CREATE_WAIT: u32 = 0x80B6_F018;
const F_1: usize = 0x80B2_AEE4;
const F_0_4: usize = 0x80B2_AF50;
const STATE_DOWN_WAIT: u32 = 0x80B6_F098;
const STATE_VIBRATION: u32 = 0x80B6_F0D8;
const STATE_DOWN_MOVE: u32 = 0x80B6_F118;
const F_0: usize = 0x80B2_AEE8;
const STATE_DOWN_MOVE_AGAIN: u32 = 0x80B6_F158;
const F_64: usize = 0x80B2_AEEC;
const F_2: usize = 0x80B2_AF58;
const STR_VL_WM_EN_LANDSMOKE_S: u32 = 0x80B3_567E;
const F_0_7: usize = 0x80B2_AF5C;
const STR_WM_OB_CMNICEKIRA: u32 = 0x80B3_5694;
const F_0_3: usize = 0x80B2_AF60;
const STR_WM_OB_CMNBOXGRAIN: u32 = 0x80B3_56A8;
const F_0_5: usize = 0x80B2_AF68;
const STR_OBJ_TURARA_RAKKA_BIG: u32 = 0x80B3_563C;
const STR_G3D_OBJ_TURARA_RAKKA_BIG_BRRES: u32 = 0x80B3_561C;
const STR_GURA_ANIM: u32 = 0x80B3_5654;
const F_128: usize = 0x80B2_AEA0;
const F_16: usize = 0x80B2_AF28;
const F_3: usize = 0x80B2_AF38;


/// Aim state: spawns the projectile effect when no projectile is held; otherwise, once the state's
/// clear flag is set, switches to the launch state when the aim test passes. The test is the player
/// proximity check or the target window check, chosen by aim_mode.
///
/// # Original
/// - Ghidra: `FUN_80a12420` at `0x80A12420` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12420_FUN_80a12420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// May spawn one effect and may switch the actor state.
///
/// # Safety
/// The actor's vtable and the player lookups must be valid.
///
/// # Confidence
/// high - the two branches and the descriptor address are literal.
pub unsafe fn da_en_big_icicle_execute_state_parent_wait(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let en = DEn::at(actor);
    if icicle.projectile_ref() == 0 {
        platform::in_frame(rel(0x80A1_22F0u32), || icicle_big_construct_actor_229_store_first_word_80a122f0(actor, icicle.spawn_mode()));
        return;
    }

    if en.timer_0() != 0 {
        return;
    }

    let ready = if icicle.aim_mode() == 0 {
        platform::in_frame(rel(0x80A1_2120u32), || icicle_big_is_player_within_x_128_80a12120(actor)) != 0
    } else {
        platform::in_frame(rel(0x80A1_2240u32), || icicle_big_is_found_actor_within_timer_scaled_x_80a12240(actor)) != 0
    };
    if ready {
        switch_state(actor, rel(STATE_PARENT_CHILD_DEL as usize));
    }
}

/// Launch-state entry: looks up the held projectile and sets its hit flag to 1.
///
/// # Original
/// - Ghidra: `FUN_80a124d0` at `0x80A124D0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a124d0_FUN_80a124d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor holding the projectile id.
///
/// # Side effects
/// Writes `1` to the projectile's `+0x9C0` when the lookup succeeds.
///
/// # Safety
/// The id at `+0x918` must name a live object.
///
/// # Confidence
/// high - the lookup and the single store are literal.
pub unsafe fn da_en_big_icicle_initialize_state_parent_child_del(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let projectile = call1(F_MANAGER_SEARCH_BASE_BY_ID, icicle.projectile_ref());
    if projectile != 0 {
        IcicleProjectile::at(projectile as usize).set_hit_flag(1);
    }
}

/// Launch watch: once the projectile no longer exists, clears projectile_ref and either switches to
/// the wait state or deletes the actor, depending on retire_flag.
///
/// # Original
/// - Ghidra: `FUN_80a12520` at `0x80A12520` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12520_FUN_80a12520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Clears `+0x918`, then switches state or calls the retire helper.
///
/// # Safety
/// The id at `+0x918` and the actor vtable must be valid.
///
/// # Confidence
/// high - both branches and the descriptor address are literal.
pub unsafe fn da_en_big_icicle_execute_state_parent_child_del(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let handle = icicle.projectile_ref();
    if handle != 0 && call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) == 0 {
        icicle.set_projectile_ref(0);
        if icicle.retire_flag() == 0 {
            switch_state(actor, rel(STATE_PARENT_CREATE_WAIT as usize));
        } else {
            call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
        }
    }
}

/// Growth state: raises the two scale channels by a fixed step per frame up to a ceiling, sets the
/// depth scale to the ceiling, and switches to the down-wait state once both channels have reached
/// it.
///
/// # Original
/// - Ghidra: `FUN_80a12600` at `0x80A12600` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12600_FUN_80a12600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes `+0xDC`, `+0xE0`, `+0xE4` and may switch state.
///
/// # Safety
/// The actor's vtable must be valid when the switch is taken.
///
/// # Confidence
/// high - the clamp, the two channels and the switch threshold are literal.
pub unsafe fn da_en_big_icicle_execute_state_anm_wait(actor: usize) {
    let body = DBaseActor::at(actor);
    let ceiling = ro_f32(F_1);
    let step = ro_f32(F_0_4);

    let mut x = body.scale().x() + step;
    let mut clamped: u8 = 0;
    if ceiling <= x {
        x = ceiling;
        clamped = 1;
    }

    let mut y = body.scale().y() + step;
    if ceiling <= y {
        y = ceiling;
        clamped = clamped.wrapping_add(1);
    }

    body.scale().set_x(x);
    body.scale().set_y(y);
    body.scale().set_z(ceiling);

    if clamped > 1 {
        switch_state(actor, rel(STATE_DOWN_WAIT as usize));
    }
}

/// Down-wait state: switches to the vibration state when hit_flag is set, then runs the shared tail
/// step.
///
/// # Original
/// - Ghidra: `FUN_80a126f0` at `0x80A126F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a126f0_FUN_80a126f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// May switch state, then calls `0x80A12110`.
///
/// # Safety
/// The actor vtable must be valid; `0x80A12110` is undecodable.
///
/// # Confidence
/// medium - the flag test and the descriptor are exact, but the tail call
/// target has no decodable body.
pub unsafe fn da_en_big_icicle_execute_state_down_wait(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    if icicle.hit_flag() != 0 {
        switch_state(actor, rel(STATE_VIBRATION as usize));
    }
    // unknown: `0x80A12110` exports as undecodable instruction data (8 bytes);
    // the call site itself is explicit in the original.
    call1(rel(0x80A1_2110), actor as u32);
}

/// Vibration state: advances the body model's animation, switches to the falling state when the
/// clip has finished, plays the disappearance sound at the actor's position, then runs the shared
/// tail step.
///
/// # Original
/// - Ghidra: `FUN_80a12770` at `0x80A12770` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12770_FUN_80a12770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Calls a virtual holder step, may switch state, copies the `+0xAC` vector
/// to a stack buffer, emits one sound request and calls `0x80A12110`.
///
/// # Safety
/// The holders at `+0x548`/`+0x91C` must be valid; `0x80A12110` is undecodable.
///
/// # Confidence
/// medium - every visible call and argument is exact, the tail target is not
/// decodable and the `*actor` word's role is inferred.
pub unsafe fn da_en_big_icicle_execute_state_vibration(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    call1(vmethod(icicle.body_mdl_addr() as usize, 0, 0x1C), icicle.body_mdl_addr());

    if call1(FANM_IS_STOP, icicle.anm_addr()) != 0 {
        switch_state(actor, rel(STATE_DOWN_MOVE as usize));
    }

    let owner = fbase.id();
    let mut position = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call5(
        SND_OBJCT_CMN_MAP_HOLD_SOUND,
        platform::read_u32(0x8042_9D60),
        0x2DB,
        owner,
        position.as_mut_ptr() as u32,
        0,
    );

    // unknown: `0x80A12110` exports as undecodable instruction data (8 bytes).
    call1(rel(0x80A1_2110), actor as u32);
}

/// Falling-state entry: zeroes the speed and target speed, sets gravity, resets the fall timers and
/// phase words, starts the sub-object, and selects clip 1.
///
/// # Original
/// - Ghidra: `FUN_80a12820` at `0x80A12820` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12820_FUN_80a12820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes fourteen motion/timer words, resets the holder at `+0x148` and calls
/// [`icicle_big_bind_clip_by_index_80a12070`] with clip `1`.
///
/// # Safety
/// The actor and its holders must be initialised.
///
/// # Confidence
/// high - every store and the clip index are literal.
pub unsafe fn da_en_big_icicle_initialize_state_down_move(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let zero = ro_u32(F_0);
    let damping = platform::read_u32(rel(0x80B2_AF14));
    let lift = platform::read_u32(rel(0x80B2_AF54));

    icicle.set_spin_blend(f32::from_bits(zero));
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
    body.speed_target().set_x(f32::from_bits(zero));
    body.speed_target().set_y(f32::from_bits(damping));
    body.speed_target().set_z(f32::from_bits(zero));
    body.set_gravity(f32::from_bits(lift));

    call1(D_CC_ENTRY, act.cc().addr);

    icicle.set_unk_9a8(0x1E0);
    icicle.set_unk_9c8(0);
    icicle.set_phase_wait(8);
    icicle.set_fall_speed(0);
    icicle.set_effects_done(0);
    icicle.set_fall_phase(0);

    platform::in_frame(rel(0x80A1_2070u32), || icicle_big_bind_clip_by_index_80a12070(actor, 1));
}

/// Falling state: runs the physics steps. With ground contact, it fires the landing effects once
/// and advances the fall phases (wait, accelerate, bounce, settle) using fall_speed and base_yaw.
/// Without contact, it switches to the landed state when applicable and advances the holder
/// animation.
///
/// # Original
/// - Ghidra: `FUN_80a128d0` at `0x80A128D0` (740 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a128d0_FUN_80a128d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Many writes to the motion, tilt and phase fields, three one-shot effects,
/// one sound request and possibly a state switch.
///
/// # Safety
/// The actor's holders, vtable and data tables must be valid; `0x80A12110`
/// is undecodable.
///
/// # Confidence
/// high - the probe branch, the three effects, both phase ramps and their
/// limits are literal; only the `0x80A12110` tail is unknown.
pub unsafe fn da_en_big_icicle_execute_state_down_move(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) == 0 {
        if icicle.unk_9b8() != 2 && icicle.effects_done() != 0 {
            switch_state(actor, rel(STATE_DOWN_MOVE_AGAIN as usize));
        }
        call1(vmethod(icicle.body_mdl_addr() as usize, 0, 0x1C), icicle.body_mdl_addr());
        // unknown: `0x80A12110` exports as undecodable instruction data.
        call1(rel(0x80A1_2110), actor as u32);
        return;
    }

    body.speed().set_y(ro_f32(F_0));

    if icicle.effects_done() == 0 {
        call5(D_QUAKE_START_SHOCK_ALL, platform::read_u32(0x8042_A008), 0, 1, 0, 0);
        icicle.set_effects_done(1);
        icicle.set_spinning(1);

        let mut position = GuestLocal::new([0u8; 16]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
        call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            platform::read_u32(0x8042_9D60),
            0x2DC,
            position.as_mut_ptr() as u32,
            0,
        );

        let effect_position = GuestLocal::new([
            body.pos().x(),
            body.pos().y() - ro_f32(F_64),
            body.pos().z(),
        ]);

        // `s_VlWm_en_landsmoke_s_80b3567e + 2` skips the two-character scene
        // prefix; every effect name in this block starts with `Wm_`.
        let mut smoke_scale = GuestLocal::new([ro_f32(F_2); 3]);
        call5(
            M_EF_CREATE_EFFECT,
            rel(STR_VL_WM_EN_LANDSMOKE_S) + 2,
            0,
            effect_position.as_ptr() as u32,
            0,
            smoke_scale.as_mut_ptr() as u32,
        );

        let mut sparkle_scale = GuestLocal::new([ro_f32(F_0_7); 3]);
        call5(
            M_EF_CREATE_EFFECT,
            rel(STR_WM_OB_CMNICEKIRA), // "Wm_ob_cmnicekira_"
            0,
            effect_position.as_ptr() as u32,
            0,
            sparkle_scale.as_mut_ptr() as u32,
        );

        let mut grain_scale = GuestLocal::new([ro_f32(F_0_3); 3]);
        call5(
            M_EF_CREATE_EFFECT,
            rel(STR_WM_OB_CMNBOXGRAIN), // "Wm_ob_cmnboxgrain_"
            0,
            effect_position.as_ptr() as u32,
            0,
            grain_scale.as_mut_ptr() as u32,
        );
    }

    icicle_big_step_spin_if_spinning_80a12370(actor);

    if icicle.spinning() != 0 || icicle.sway_dir() != 1 {
        return;
    }

    let phase = icicle.fall_phase();
    if phase == 0 {
        if icicle.phase_wait() != 0 {
            let wait = icicle.phase_wait() - 1;
            icicle.set_phase_wait(wait);
        }
        if icicle.phase_wait() == 0 {
            icicle.set_fall_phase(1);
        }
    } else if phase == 1 {
        let speed = (icicle.fall_speed()).wrapping_add(2);
        icicle.set_fall_speed(speed as i16);
        if speed > 0x7FF {
            icicle.set_fall_speed(0x800);
        }

        let tilt = (icicle.base_yaw())
            .wrapping_sub(icicle.fall_speed());
        icicle.set_base_yaw(tilt as i16);
        if tilt < -0x1554 {
            icicle.set_base_yaw(0xEAABu16 as i16);
            icicle.set_fall_phase(2);
            icicle.set_wobble_index(0);
            icicle.set_phase_wait(0);
            let bounce = (icicle.fall_speed()).wrapping_neg();
            icicle.set_fall_speed(bounce as i16);
        }
        icicle_big_copy_base_yaw_fields_80a12350(actor);
    } else if phase == 2 {
        let speed = (icicle.fall_speed()).wrapping_add(0x18);
        icicle.set_fall_speed(speed as i16);
        if speed > 0x7FF {
            icicle.set_fall_speed(0x800);
        }

        let tilt = (icicle.base_yaw())
            .wrapping_sub(icicle.fall_speed());
        icicle.set_base_yaw(tilt as i16);
        if tilt < -0x1554 {
            icicle.set_base_yaw(0xEAABu16 as i16);
            icicle.set_fall_phase(3);
        }
        icicle_big_copy_base_yaw_fields_80a12350(actor);
    }
}

/// Sway state: turns the actor's yaw by a fixed step per frame, adjusts base_yaw by sway_dir when
/// mode is zero, and advances the holder animation.
///
/// # Original
/// - Ghidra: `FUN_80a12be0` at `0x80A12BE0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12be0_FUN_80a12be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes `+0x100`, `+0x9D4`, the four yaw words via [`icicle_big_copy_base_yaw_fields_80a12350`], and
/// calls one virtual holder step.
///
/// # Safety
/// The holder at `+0x548` must carry a valid vtable.
///
/// # Confidence
/// high - both arms, the two constants and the call are literal.
pub unsafe fn da_en_big_icicle_execute_state_down_move_again(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if icicle.unk_9b8() == 0 {
        let yaw = ((body.angle().x() as u16) as i16).wrapping_add(0x80);
        body.angle().set_x((yaw as u16) as i16);

        let tilt = if icicle.sway_dir() == 1 {
            (icicle.base_yaw()).wrapping_sub(0x100)
        } else {
            (icicle.base_yaw()).wrapping_add(0x100)
        };
        icicle.set_base_yaw(tilt as i16);
        icicle_big_copy_base_yaw_fields_80a12350(actor);
    } else {
        let yaw = ((body.angle().x() as u16) as i16).wrapping_sub(0x80);
        body.angle().set_x((yaw as u16) as i16);
    }

    call1(vmethod(icicle.body_mdl_addr() as usize, 0, 0x1C), icicle.body_mdl_addr());
}

/// Landed damping: calls the base die-fall initialiser and halves the vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80a12c80` at `0x80A12C80` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12c80_FUN_80a12c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Runs the shared per-frame step and writes `+0xEC`.
///
/// # Safety
/// The actor must be a valid physics object.
///
/// # Confidence
/// high - the single multiply and the call are literal.
pub unsafe fn da_en_big_icicle_initialize_state_die_fall(actor: usize) {
    let body = DBaseActor::at(actor);
    call1(D_EN_INITIALIZE_STATE_DIE_FALL, actor as u32);
    body.speed().set_y(body.speed().y() * ro_f32(F_0_5));
}


/// Constructor: allocates the object, runs the base constructors, installs the class, sets up the
/// heap, the body model, the four bg_ctrs entries, and the anim and tex-anim objects.
///
/// # Original
/// - Ghidra: `FUN_80a11560` at `0x80A11560` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11560_FUN_80a11560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x9F0` bytes and runs five sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - allocation size, vtable and every sub-object offset are explicit.
pub unsafe fn da_en_big_icicle_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x9F0) as usize;
    let icicle = DaEnBigIcicle::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(0x80B3_56C0));
        call1(D_HEAP_ALLOCATOR_CT, icicle.heap_alloc_addr());
        platform::write_u32(icicle.res_file_addr() as usize, 0);
        call1(MDL_CT, icicle.body_mdl_addr());
        call5(
            CONSTRUCT_ARRAY,
            icicle.bg_ctrs().addr,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            4,
        );
        call1(FANM_CT, icicle.anm_addr());
        platform::write_u32(icicle.anm_addr() as usize, rel(0x80B3_30E0));
        platform::write_u32(icicle.tex_anm_addr() as usize, 0x8032_95D8);
        icicle.set_unk_958(0);
        icicle.set_unk_95c(0);
        call1(M_ALLOCATOR_CT, (base + 0x960) as u32);
        platform::write_u32(icicle.tex_anm_addr() as usize, 0x8032_9578);
        icicle.set_unk_97c(0);
    }
    base
}

/// Destructor: releases the parent base object. When owns_parts is set, it destroys the four
/// bg_ctrs entries and the tex-anim object. It then deletes the actor and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a11a10` at `0x80A11A10` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11a10_FUN_80a11a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Returns
/// `1`, the engine's "handled" value.
///
/// # Side effects
/// Calls three virtual destructors and `0x80064F50(actor, 0)`; frees the
/// holder array entries.
///
/// # Safety
/// `+0x394`, `+0x954` and every `+0x588` entry must contain valid vtables.
///
/// # Confidence
/// high - the guard, the four-step loop and the slot offsets are literal.
pub unsafe fn da_en_big_icicle_execute(actor: usize) -> u32 {
    let icicle = DaEnBigIcicle::at(actor);
    let multi = DActorMultiState::at(actor);
    call1(vmethod(multi.state_mgr_addr() as usize, 0, 0x10), multi.state_mgr_addr());

    if icicle.owns_parts() != 0 {
        let mut entry = icicle.bg_ctrs().addr as usize;
        let mut index = 0;
        while index < 4 {
            call1(D_BG_CTR_CALC, entry as u32);
            index += 1;
            entry += 0xE4;
        }
        call1(vmethod(icicle.tex_anm_addr() as usize, 0, 0x14), icicle.tex_anm_addr());
    }

    call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, actor as u32, 0);
    1
}

/// Contact handler: when the contacted actor is present and its first virtual check reports not
/// handled, it calls the contacted actor's second virtual method with this actor.
///
/// # Original
/// - Ghidra: `FUN_80a11cb0` at `0x80A11CB0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11cb0_FUN_80a11cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor that owns the callback.
/// * `info` - contact record; `info+0x04` holds the other actor.
///
/// # Side effects
/// May call the contacted actor's `+0x3F4` virtual method with
/// `(victim, actor, 0)`.
///
/// # Safety
/// `info` must be readable and the other actor's vtable valid.
///
/// # Confidence
/// medium - the two vtable slots are explicit, their roles are inferred from
/// the zero-test-then-notify shape.
pub unsafe fn icicle_big_call_vslot_3f4_on_contact_if_vslot_3f0_zero_80a11cb0(actor: usize, info: usize) {
    let other = IcicleContact::at(info).other_actor() as usize;
    if other != 0 {
        let vtable = platform::read_u32(other + 0x60) as usize;
        if call1(platform::read_u32(vtable + 0x3F0) as usize, other as u32) == 0 {
            // observed: the export reloads the class vtable for this second
            // call, so the first virtual method may have changed it.
            call3(
                vmethod(other, 0x60, 0x3F4),
                other as u32,
                actor as u32,
                0,
            );
        }
    }
}

/// Contact wrapper: forwards the contact record to the contact handler and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a11e20` at `0x80A11E20` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11e20_FUN_80a11e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
/// * `_unused` - second callback argument; the export never reads it.
/// * `info` - contact record forwarded to [`icicle_big_call_vslot_3f4_on_contact_if_vslot_3f0_zero_80a11cb0`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Same as [`icicle_big_call_vslot_3f4_on_contact_if_vslot_3f0_zero_80a11cb0`].
///
/// # Safety
/// Same as [`icicle_big_call_vslot_3f4_on_contact_if_vslot_3f0_zero_80a11cb0`].
///
/// # Confidence
/// high - the one forwarding call and the constant return are literal.
pub unsafe fn da_en_big_icicle_hit_callback_hip_attk(actor: usize, _unused: u32, info: usize) -> u32 {
    platform::in_frame(rel(0x80A1_1CB0u32), || icicle_big_call_vslot_3f4_on_contact_if_vslot_3f0_zero_80a11cb0(actor, info));
    1
}

/// Model setup: creates the frame heap, loads the body model and the gura_anim and material
/// resources, binds the model and animation objects, applies the default frame and rate, and
/// finishes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a11ee0` at `0x80A11EE0` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11ee0_FUN_80a11ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor with its holders initialised.
///
/// # Side effects
/// Allocates the model, writes `+0x544`, binds both holders and both clips,
/// and applies two animation blends.
///
/// # Safety
/// The holders and the `obj_turara_rakka_Big` resources must exist.
///
/// # Confidence
/// high - both resource names, the node name, the clip name and every
/// argument are explicit.
pub unsafe fn icicle_big_build_model_and_anims_80a11ee0(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        icicle.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        rel(STR_OBJ_TURARA_RAKKA_BIG), // "obj_turara_rakka_Big"
        rel(STR_G3D_OBJ_TURARA_RAKKA_BIG_BRRES), // "g3d/obj_turara_rakka_Big.brres"
    );
    platform::write_u32(icicle.res_file_addr() as usize, model);

    let body = call2(RES_FILE_GET_RES_MDL, icicle.res_file_addr(), rel(STR_OBJ_TURARA_RAKKA_BIG));
    let mut body_slot = GuestLocal::new([body]);
    call6(
        MDL_CREATE,
        icicle.body_mdl_addr(),
        body_slot.as_mut_ptr() as u32,
        icicle.heap_alloc_addr(),
        0x224,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, icicle.body_mdl_addr());

    let animation = call2(RES_FILE_GET_RES_ANM_CHR, icicle.res_file_addr(), rel(STR_GURA_ANIM)); // "gura_anim"
    let mut body_ids = GuestLocal::new([body]);
    let mut animation_ids = GuestLocal::new([animation]);
    call5(
        ANM_CHR_CREATE,
        icicle.anm_addr(),
        body_ids.as_mut_ptr() as u32,
        animation_ids.as_mut_ptr() as u32,
        icicle.heap_alloc_addr(),
        0,
    );

    let mut clip_id = GuestLocal::new([animation]);
    call4(
        ANM_CHR_SET_ANM,
        icicle.anm_addr(),
        icicle.body_mdl_addr(),
        clip_id.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        icicle.body_mdl_addr(),
        icicle.anm_addr(),
    );

    let material = call2(RES_FILE_GET_RES_ANM_TEX_SRT, icicle.res_file_addr(), rel(STR_OBJ_TURARA_RAKKA_BIG));
    let mut material_body = GuestLocal::new([body]);
    let mut material_ids = GuestLocal::new([material]);
    call6(
        ANM_TEX_SRT_CREATE,
        icicle.tex_anm_addr(),
        material_body.as_mut_ptr() as u32,
        material_ids.as_mut_ptr() as u32,
        icicle.heap_alloc_addr(),
        0,
        1,
    );

    let mut material_clip = GuestLocal::new([material]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        icicle.tex_anm_addr(),
        icicle.body_mdl_addr(),
        material_clip.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        icicle.body_mdl_addr(),
        icicle.tex_anm_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        ro_f32(F_0) as f64,
        icicle.tex_anm_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, icicle.heap_alloc_addr());
}

/// Clip select: rebinds the chosen gura_anim clip on the body model, sets its rate to 1, and
/// records the index in clip_index.
///
/// # Original
/// - Ghidra: `FUN_80a12070` at `0x80A12070` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12070_FUN_80a12070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
/// * `clip_index` - index into the clip-name table at `0x80B35678`.
///
/// # Side effects
/// Rebinds `+0x91C`, applies the blend/rate constants and writes `+0x9E8`.
///
/// # Safety
/// `clip_index` must be inside the table bounds; the holders must be valid.
///
/// # Confidence
/// medium - the table and the two parallel data arrays are explicit, the
/// clip names themselves are only named `gura_anim` in the export.
pub unsafe fn icicle_big_bind_clip_by_index_80a12070(actor: usize, clip_index: u32) {
    let icicle = DaEnBigIcicle::at(actor);
    let index = clip_index as usize;
    let animation = call2(
        RES_FILE_GET_RES_ANM_CHR,
        icicle.res_file_addr(),
        Tbl80B35678::at(rel(0x80B3_5678)).arr_0(index),
    );

    let mut clip_id = GuestLocal::new([animation]);
    call4(
        ANM_CHR_SET_ANM,
        icicle.anm_addr(),
        icicle.body_mdl_addr(),
        clip_id.as_mut_ptr() as u32,
        Tbl80B2AF20::at(rel(0x80B2_AF20)).arr_0(index),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        icicle.body_mdl_addr(),
        icicle.anm_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        icicle.anm_addr(),
    );
    icicle.set_clip_index(clip_index);
}

/// Player proximity test (aim mode zero): returns 1 when a present player's X is within 128.0 of
/// the actor's X. It checks up to four player slots enabled by the mask byte.
///
/// # Original
/// - Ghidra: `FUN_80a12120` at `0x80A12120` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12120_FUN_80a12120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor; only its `+0xAC` X is read.
///
/// # Returns
/// `1` when one present player is within reach, otherwise `0`.
///
/// # Side effects
/// Four clamped player lookups; no memory is written.
///
/// # Safety
/// `0x8005F900` must return a valid player actor or zero.
///
/// # Confidence
/// medium - the slot mask and the reach comparison are explicit; the reach
/// constant's value lives in the relocated data image.
pub unsafe fn icicle_big_is_player_within_x_128_80a12120(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let reach = ro_f32(F_128);
    let mut bit: u8 = 1;
    let mut index: i32 = 0;
    loop {
        let mut near = false;
        if (bit & platform::read_u8(0x8042_9CA8)) != 0 {
            let player = call1(DA_PY_MNG_GET_PLAYER, index as u32);
            if player != 0 {
                let delta = (IciclePlayer::at(player as usize).pos_x() - body.pos().x()).abs();
                if delta <= reach {
                    near = true;
                }
            }
        }
        if near {
            return 1;
        }
        index += 1;
        bit = bit.wrapping_shl(1);
        if index > 3 {
            return 0;
        }
    }
}

/// Target lookup: returns the actor with profile id 500, or zero when none exists.
///
/// # Original
/// - Ghidra: `FUN_80a12200` at `0x80A12200` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12200_FUN_80a12200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The registered object, or 0.
///
/// # Side effects
/// One engine lookup.
///
/// # Safety
/// The lookup must be callable from this context.
///
/// # Confidence
/// medium - the constant id and the null check are literal, the object class
/// behind id 500 is not established.
pub unsafe fn forward_to_f_manager_search_base_by_prof_name_80a12200() -> u32 {
    call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 500, 0)
}

/// Target window test (aim mode one): returns 1 when the target's X lies within a window that
/// widens with aim_timer, otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80a12240` at `0x80A12240` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12240_FUN_80a12240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Returns
/// `1` when the target lies inside the widening window, otherwise `0`.
///
/// # Side effects
/// One object lookup; no memory is written.
///
/// # Safety
/// The object returned by [`forward_to_f_manager_search_base_by_prof_name_80a12200`] must be readable at `+0x7A0`.
///
/// # Confidence
/// medium - the comparison and the scale are explicit; the timer role and the
/// target's `+0x7A0` field are inferred.
pub unsafe fn icicle_big_is_found_actor_within_timer_scaled_x_80a12240(actor: usize) -> u32 {
    let icicle = DaEnBigIcicle::at(actor);
    let body = DBaseActor::at(actor);
    let target = platform::in_frame(rel(0x80A1_2200u32), || forward_to_f_manager_search_base_by_prof_name_80a12200());
    if target != 0 {
        let target_x = IcicleTarget::at(target as usize).pos_x();
        let delta = (target_x - body.pos().x()).abs();
        let window =
            ro_f32(F_16) * icicle.aim_timer().wrapping_add(8) as f32;
        if delta <= window {
            return 1;
        }
    }
    0
}

/// Projectile spawn: creates the falling-icicle effect (id 0x229), packs the mode into the top byte
/// of its argument, and stores the effect's first word as projectile_ref.
///
/// # Original
/// - Ghidra: `FUN_80a122f0` at `0x80A122F0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a122f0_FUN_80a122f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
/// * `mode` - packed into the top byte of the effect argument.
///
/// # Side effects
/// Allocates one effect; stores its first word at `+0x918` when non-null.
///
/// # Safety
/// The effect spawner and the actor's `+0x38F` byte must be valid.
///
/// # Confidence
/// medium - every argument is literal; the effect id's meaning is inferred
/// from the cluster.
pub unsafe fn icicle_big_construct_actor_229_store_first_word_80a122f0(actor: usize, mode: u32) {
    let icicle = DaEnBigIcicle::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let effect = call6(
        D_ACTOR_CONSTRUCT_80064680,
        0x229,
        actor as u32,
        (mode << 24) | 0x1000_0000 | fbase.params(),
        body.pos().addr,
        0,
        act.layer() as u32,
    );
    if effect != 0 {
        icicle.set_projectile_ref(IcicleEffect::at(effect as usize).first_word());
    }
}

/// Yaw copy: copies base_yaw into yaw_copy and writes yaw_plus and yaw_minus as base_yaw plus and
/// minus 0x0E00.
///
/// # Original
/// - Ghidra: `FUN_80a12350` at `0x80A12350` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12350_FUN_80a12350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes four 16-bit angle fields.
///
/// # Safety
/// The actor must be writable through `+0x9DA`.
///
/// # Confidence
/// high - the four stores and both offsets are literal.
pub unsafe fn icicle_big_copy_base_yaw_fields_80a12350(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let body = DBaseActor::at(actor);
    let yaw = icicle.base_yaw();
    body.angle().set_z(yaw as i16);
    icicle.set_yaw_copy(yaw as u16);
    icicle.set_yaw_plus(yaw.wrapping_add(0x0E00) as u16);
    icicle.set_yaw_minus(yaw.wrapping_sub(0x0E00) as u16);
}

/// Spin step: while spinning, it advances wobble_index when a spin starts and sets spin_blend from
/// the table. Each frame it adds one table delta to base_yaw. After sixteen steps it ends the spin.
///
/// # Original
/// - Ghidra: `FUN_80a12370` at `0x80A12370` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12370_FUN_80a12370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes `+0x500`, `+0x998`, `+0x9E0`, `+0x9E4`, `+0x9D4` and `+0x9EC`, then
/// calls [`icicle_big_copy_base_yaw_fields_80a12350`].
///
/// # Safety
/// The actor must be writable and both data tables readable.
///
/// # Confidence
/// high - the tables, the sixteen-entry limit and every store are literal.
pub unsafe fn icicle_big_step_spin_if_spinning_80a12370(actor: usize) {
    let icicle = DaEnBigIcicle::at(actor);
    let en = DEn::at(actor);
    if icicle.spinning() == 0 {
        return;
    }

    if en.timer_0() == 0 {
        en.set_timer_0(2);
        let step = icicle.wobble_index().wrapping_add(1);
        icicle.set_wobble_index(step);
        icicle.set_spin_blend(f32::from_bits(platform::read_u32(rel(F_3) + ((step as usize * 4) & 4))));
    }

    let old = icicle.spin_count();
    let count = old.wrapping_add(1);
    let delta = Tbl80B2AF40::at(rel(0x80B2_AF40)).arr_0(old as usize & 7) as i16;
    icicle.set_spin_count(count);

    let yaw = (icicle.base_yaw()).wrapping_add(delta);
    icicle.set_base_yaw(yaw as i16);

    if count as i32 > 0xF {
        icicle.set_spin_blend(ro_f32(F_0));
        icicle.set_spinning(0);
        icicle.set_base_yaw(0);
    }

    icicle_big_copy_base_yaw_fields_80a12350(actor);
}

/// Descriptor normaliser: clears the descriptor's name object and, when mode is positive, calls the
/// second engine callback. Returns the descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a135a0` at `0x80A135A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a135a0_FUN_80a135a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn s_f_state_id_da_en_big_icicle_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Same body as s_f_state_id_da_en_big_icicle_destruct.
///
/// # Original
/// - Ghidra: `FUN_80a13600` at `0x80A13600` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13600_FUN_80a13600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`s_f_state_id_da_en_big_icicle_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_big_icicle_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns a fixed descriptor pointer in the main data section.
///
/// # Original
/// - Ghidra: `FUN_80a13660` at `0x80A13660` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13660_FUN_80a13660.c`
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
pub unsafe fn return_data_80357bf4_80a13660() -> u32 {
    0x8035_7BF4
}

/// Child-chain walk: follows the child links until a child reports ready through its vtable slot,
/// then returns the parent of that child.
///
/// # Original
/// - Ghidra: `FUN_80a13750` at `0x80A13750` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13750_FUN_80a13750.c`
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
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn icicle_big_find_chain_node_before_vslot_0c_hit_80a13750(node: usize) -> usize {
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

/// Name test: compares the object's own class name with another name after removing any scope
/// prefix from both, and returns whether they match.
///
/// # Original
/// - Ghidra: `FUN_80a13830` at `0x80A13830` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13830_FUN_80a13830.c`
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
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_big_icicle_is_same_name(name_object: usize, other: usize) -> bool {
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

/// Deleting-destructor forwarder: calls a virtual slot on a secondary interface of the object.
///
/// # Original
/// - Ghidra: `FUN_80a138f0` at `0x80A138F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a138f0_FUN_80a138f0.c`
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
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_big_icicle_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Deleting-destructor forwarder: same as s_f_state_id_da_en_big_icicle_execute_state with a different interface slot.
///
/// # Original
/// - Ghidra: `FUN_80a13920` at `0x80A13920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13920_FUN_80a13920.c`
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
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_big_icicle_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Tail call: passes a sub-object of the actor to an engine routine that is not identified.
///
/// # Original
/// - Ghidra: `FUN_80a12110` at `0x80A12110` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12110_FUN_80a12110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x98C` is forwarded as the callee's `r3`.
///
/// # Side effects
/// Calls `0x800944C0(this + 0x98C)`.
///
/// # Safety
/// The actor and its `+0x98C` sub-object must be live.
///
/// # Confidence
/// medium - the `addi r3,r3,0x98C` and the import addend `0x800944C0` are
/// exact; the callee has no export, so its role is not established.
pub unsafe fn forward_to_800944c0_80a12110(this: usize) {
    let icicle = DaEnBigIcicle::at(this);
    let _ = call1(W140_FN_800944C0, icicle.unk_98c_addr());
}
