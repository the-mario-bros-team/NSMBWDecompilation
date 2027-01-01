//! daEnGabon_c: the Gabon rock enemy. The object is 0x668 bytes and derives from dEn_c (0x524 bytes); the model is loaded per variant in gabon_load_model_and_bind_clips_80a5d590.
//! The middle angle is stepped and clamped by a per-side table each frame (gabon_step_turn_angle_clamp_80a5d950). When the turn limit is reached, gabon_rebuild_body_transform_80a5d770 adds a sine delta from gabon_sine_angle_delta_80a5dbc0, built from the wave divisor and turn amplitude.
//! States, registered by register_gabon_states: Appear (init da_en_gabon_initialize_state_appear, exec da_en_gabon_execute_state_appear), Move (init da_en_gabon_initialize_state_move, exec da_en_gabon_execute_state_move), MoveEd (exec da_en_gabon_execute_state_move_ed), Attack (init da_en_gabon_initialize_state_attack, exec da_en_gabon_execute_state_attack), DieFumi and DieFall (callbacks s_f_state_virtual_id_da_en_gabon_destruct and descriptor words return_data_80357bf4_80a5f510 and return_data_80357bb4_80a5f520; no exec functions in this file).
//! The dead clip is entered in da_en_gabon_initialize_state_die_fumi. Attack throws an item that gabon_spawn_actor_0x176_and_set_owner_80a5dca0 spawns and gabon_set_spawned_actor_state_by_variant_80a5dd20 later re-states.
//! Start at da_en_gabon_execute_state_move (Move exec) and da_en_gabon_execute_state_attack (Attack exec) for the logic, and at alloc_gabon_rock_actor and gabon_load_model_and_bind_clips_80a5d590 for construction and model load.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;

/// Module data at `0x80B2_D1C8`.
const F32_80B2D1C8: usize = 0x80B2_D1C8;
/// Module data at `0x80B2_D1F4`.
const F32_80B2D1F4: usize = 0x80B2_D1F4;
/// Module data at `0x80B2_D1BC`.
const F32_80B2D1BC: usize = 0x80B2_D1BC;
/// Module data at `0x8035_8004`.
const U32_80358004: u32 = 0x8035_8004;
/// Module data at `0x80B2_D190`.
const TABLE_80B2D190: usize = 0x80B2_D190;
use crate::game::layouts::{AgBgStage, AgOwnerChainNode, DActor, DActorMultiState, DBaseActor, DaEnGabon, FBase, GabonSpawnedItem, SpikeReference};

/// `dBc_c::getFootAttr( void )`.
const D_BC_GET_FOOT_ATTR: usize = 0x8007_0720;
/// `m3d::fanm_c::checkFrame( float ) const`.
const FANM_CHECK_FRAME: usize = 0x8016_90E0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = DAT_80B2D19C;
const F_24: usize = DAT_80B2D1EC;
const F_0_7: usize = DAT_80B2D1E8;
const F_16: usize = DAT_80B2D1F0;
const F_20: usize = DAT_80B2D1F8;
const F_28: usize = DAT_80B2D1FC;
const F_1: usize = DAT_80B2D198;
const F_4: usize = DAT_80B2D200;
const F_2: usize = DAT_80B2D1E0;
const F_0_2: usize = 0x80B2_D19C;
const F_55: usize = 0x80B2_D204;
const F_1_2: usize = 0x80B2_D198;
const F_104: usize = 0x80B2_D208;
const F_0_7_2: usize = 0x80B2_D1E8;
const STATE_MOVE: u32 = 0x80B7_1B60;
const F_102: usize = 0x80B2_D20C;
const F_99: usize = 0x80B2_D210;
const F_18: usize = 0x80B2_D214;
const F_3: usize = F32_80B2D1C8;
const F_6: usize = F32_80B2D1F4;
const STATE_APPEAR: u32 = 0x80B7_1B20;
const STR_DA_EN_GABON_C_STATE_ID_APPEAR: u32 = 0x80B4_7C40;
const STR_DA_EN_GABON_C_STATE_ID_MOVE: u32 = 0x80B4_7C5C;
const STATE_MOVE_ED: u32 = 0x80B7_1BA0;
const STR_DA_EN_GABON_C_STATE_ID_MOVE_ED: u32 = 0x80B4_7C78;
const STATE_ATTACK: u32 = 0x80B7_1BE0;
const STR_DA_EN_GABON_C_STATE_ID_ATTACK: u32 = 0x80B4_7C94;
const STR_DA_EN_GABON_C_STATE_ID_DIE_FUMI: u32 = 0x80B4_7CB0;
const STR_DA_EN_GABON_C_STATE_ID_DIE_FALL: u32 = 0x80B4_7CD0;
const F_12: usize = DAT_80B2D1A0;
const F_NEG_12: usize = DAT_80B2D1A8;
const F_0_003906: usize = F32_80B2D1BC;


/// Starts the Appear state by binding the wait clip to the body and the clip holders with no blend,
/// and clears the three speed components.
///
/// # Original
/// - Ghidra: `FUN_80a5e360` at `0x80A5E360` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e360_FUN_80a5e360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Rebinds the animation holders and writes three floats.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name and every store are explicit.
pub unsafe fn da_en_gabon_initialize_state_appear(actor: usize) {
    let body = DBaseActor::at(actor);
    call4_f64(
        rel(FN_80A5E1A0),
        ro_f32(F_0) as f64,
        actor as u32,
        rel(STR_WAIT_80B47890) as u32,
        0,
    );
    platform::in_frame(rel(0x80A5_E230u32), || gabon_bind_tex_pat_clip_80a5e230(actor, rel(STR_WAIT_80B47890), 0));
    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
}

/// Per-frame Appear step: updates the clip holders, sets the facing from the flag, runs the turn
/// clamp and the ground check, and on impact plays a landing smoke. It switches to Attack when the
/// actor is inside the attack window.
///
/// # Original
/// - Ghidra: `FUN_80a5e3e0` at `0x80A5E3E0` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e3e0_FUN_80a5e3e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Runs holder updates, may spawn a landing smoke and may switch state.
///
/// # Safety
/// All holders, the `+0x1EC` record and the stage reference must be valid.
///
/// # Confidence
/// high - every call, comparison and state switch is explicit.
///
/// `+0x8FEA8` is the screen's left edge that `dBg_c` saved before it last
/// moved the screen, so the difference is how far the screen went sideways.
pub unsafe fn da_en_gabon_execute_state_appear(actor: usize) {
    let gabon = DaEnGabon::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let animation_vtable = gabon.tex_pat() as usize;
    call1(
        platform::read_u32(animation_vtable + vslot::M3D_ANM_TEX_PAT_RUN_INDEXED_HELPER_LOOP) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = gabon.body_mdl() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if (fbase.params() >> 8) & 1 == 0 {
        let direction = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
        act.set_facing(direction);
    } else {
        act.set_facing(0);
    }

    gabon_step_turn_angle_clamp_80a5d950(actor);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
        // inferred: the first `0x801690E0` call prints without its f64
        // operand; the same helper is called with 0.0 at every other site.
        if call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_0) as f64,
            gabon.clip_anm_addr(),
        ) == 0
        {
            if call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_24) as f64,
                gabon.clip_anm_addr(),
            ) != 0
            {
                platform::in_frame(rel(0x80A5_E2C0u32), || gabon_spawn_landing_smoke_80a5e2c0(
                    ro_f32(F_0_7) as f64,
                    actor,
                    gabon.smoke_pos_b().addr as usize,
                ));
            }
        } else {
            platform::in_frame(rel(0x80A5_E2C0u32), || gabon_spawn_landing_smoke_80a5e2c0(
                ro_f32(F_0_7) as f64,
                actor,
                gabon.smoke_pos_c().addr as usize,
            ));
        }
    }

    let reference = platform::read_u32(DAT_80429E00) as usize;
    let reference_obj = SpikeReference::at(reference as usize);
    let origin = reference_obj.unk_38();
    let field = platform::read_u32(DAT_80429DD0) as usize;
    let rec_field = AgBgStage::at(field as usize);
    if origin - rec_field.unk_8fea8() < ro_f32(F_0) {
        if origin <= ro_f32(F_16) + body.pos().x() {
            call2(
                vmethod(actor, 0x60, 0xD4),
                actor as u32,
                rel(DESC_GABON_ATTACK_80B71BE0) as u32,
            );
        }
    } else if body.pos().x() - ro_f32(F_16)
        <= origin + reference_obj.unk_40()
    {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(DESC_GABON_ATTACK_80B71BE0) as u32,
        );
    }
}

/// Per-frame Move step: updates the clip holders, runs the turn clamp and the ground check, and on
/// impact plays a landing smoke. While the wait timer is at least 1 it counts that timer and the
/// pat countdown down; at 0 or below it checks the attack window and switches to Attack.
///
/// # Original
/// - Ghidra: `FUN_80a5e6a0` at `0x80A5E6A0` (512 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e6a0_FUN_80a5e6a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Holder updates, one state switch, one landing smoke and three counters.
///
/// # Safety
/// All holders and the stage reference must be valid.
///
/// # Confidence
/// high - the timer interlock and every call are explicit.
pub unsafe fn da_en_gabon_execute_state_move(actor: usize) {
    let gabon = DaEnGabon::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let animation_vtable = gabon.tex_pat() as usize;
    call1(
        platform::read_u32(animation_vtable + vslot::M3D_ANM_TEX_PAT_RUN_INDEXED_HELPER_LOOP) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = gabon.body_mdl() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    if call2(ANM_TEX_PAT_IS_STOP, (actor + 0x5C0) as u32, 0) != 0 {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(F_0) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(F_0) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if (fbase.params() >> 8) & 1 == 0 {
        let direction = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
        act.set_facing(direction);
    } else {
        act.set_facing(0);
    }

    if platform::in_frame(rel(0x80A5_D950u32), || gabon_step_turn_angle_clamp_80a5d950(actor)) != 0
        && (call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_0) as f64,
            gabon.clip_anm_addr(),
        ) != 0
            || call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_20) as f64,
                gabon.clip_anm_addr(),
            ) != 0)
    {
        gabon.set_turn_amplitude(0xCB2 as i16);
    }

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
        // inferred: as in [`da_en_gabon_execute_state_appear`], the dropped f64 operand is 0.0.
        if call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_0) as f64,
            gabon.clip_anm_addr(),
        ) == 0
        {
            if call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_24) as f64,
                gabon.clip_anm_addr(),
            ) != 0
            {
                platform::in_frame(rel(0x80A5_E2C0u32), || {
                    gabon_spawn_landing_smoke_80a5e2c0(
                        ro_f32(F_0_7) as f64,
                        actor,
                        gabon.smoke_pos_b().addr as usize,
                    )
                });
            }
        } else {
            platform::in_frame(rel(0x80A5_E2C0u32), || {
                gabon_spawn_landing_smoke_80a5e2c0(
                    ro_f32(F_0_7) as f64,
                    actor,
                    gabon.smoke_pos_c().addr as usize,
                )
            });
        }
    }

    if ((gabon.wait_timer() as u32) as i32) < 1 {
        if (fbase.params() >> 4) & 1 == 0 {
            let reference = platform::read_u32(DAT_80429E00) as usize;
            let reference_obj = SpikeReference::at(reference as usize);
            if reference_obj.unk_3c()
                < ro_f32(F_28) + body.pos().y()
            {
                return;
            }
        }
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(DESC_GABON_ATTACK_80B71BE0) as u32,
        );
    } else {
        let timer = ((gabon.wait_timer() as u32) as i32) - 1;
        gabon.set_wait_timer((timer as u32) as i32);
        if timer > 0x17 && ((gabon.pat_countdown() as u32) as i32) > 0 {
            let count = ((gabon.pat_countdown() as u32) as i32) - 1;
            gabon.set_pat_countdown((count as u32) as i32);
            if count == 0 {
                call3_f64(
                    ANM_TEX_PAT_SET_RATE,
                    ro_f32(F_1) as f64,
                    (actor + 0x5C0) as u32,
                    0,
                );
            }
        }
    }
}

/// Per-frame MoveEd step: updates the clip holders, runs the turn clamp and the ground check, and
/// on impact plays a landing smoke. It switches to Attack when the clip has stopped or reaches
/// frame 20.0.
///
/// # Original
/// - Ghidra: `FUN_80a5e8c0` at `0x80A5E8C0` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e8c0_FUN_80a5e8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Holder updates, one landing smoke and one state switch.
///
/// # Safety
/// All holders and the `+0x1EC` record must be valid.
///
/// # Confidence
/// high - the two clamp branches and the state switch are explicit.
pub unsafe fn da_en_gabon_execute_state_move_ed(actor: usize) {
    let gabon = DaEnGabon::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let animation_vtable = gabon.tex_pat() as usize;
    call1(
        platform::read_u32(animation_vtable + vslot::M3D_ANM_TEX_PAT_RUN_INDEXED_HELPER_LOOP) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = gabon.body_mdl() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    if call2(ANM_TEX_PAT_IS_STOP, (actor + 0x5C0) as u32, 0) != 0 {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(F_0) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(F_0) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if (fbase.params() >> 8) & 1 == 0 {
        let direction = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
        act.set_facing(direction);
    } else {
        act.set_facing(0);
    }

    if gabon_step_turn_angle_clamp_80a5d950(actor) != 0 {
        if act.facing() == 0 {
            if call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_0) as f64,
                gabon.clip_anm_addr(),
            ) != 0
            {
                gabon.set_turn_amplitude(0xCB2 as i16);
            }
        } else if call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_20) as f64,
            gabon.clip_anm_addr(),
        ) != 0
        {
            gabon.set_turn_amplitude(0xCB2 as i16);
        }
    }

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
        // inferred: as in [`da_en_gabon_execute_state_appear`], the dropped f64 operand is 0.0.
        if call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_0) as f64,
            gabon.clip_anm_addr(),
        ) == 0
        {
            if call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_24) as f64,
                gabon.clip_anm_addr(),
            ) != 0
            {
                platform::in_frame(rel(0x80A5_E2C0u32), || gabon_spawn_landing_smoke_80a5e2c0(
                    ro_f32(F_0_7) as f64,
                    actor,
                    gabon.smoke_pos_b().addr as usize,
                ));
            }
        } else {
            platform::in_frame(rel(0x80A5_E2C0u32), || gabon_spawn_landing_smoke_80a5e2c0(
                ro_f32(F_0_7) as f64,
                actor,
                gabon.smoke_pos_c().addr as usize,
            ));
        }
    }

    if call1(FANM_IS_STOP, gabon.clip_anm_addr()) != 0
        || call2_f64(
            FANM_CHECK_FRAME,
            ro_f32(F_20) as f64,
            gabon.clip_anm_addr(),
        ) != 0
    {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(DESC_GABON_ATTACK_80B71BE0) as u32,
        );
    }
}

/// Starts the Attack state by binding the throw clip with a blend of 4.0 and spawns the thrown
/// item.
///
/// # Original
/// - Ghidra: `FUN_80a5ea90` at `0x80A5EA90` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ea90_FUN_80a5ea90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Rebinds the animation holders and spawns one item object.
///
/// # Safety
/// The holders must be valid and the item spawner callable.
///
/// # Confidence
/// high - the clip name, blend time and spawn call are explicit.
pub unsafe fn da_en_gabon_initialize_state_attack(actor: usize) {
    call4_f64(
        rel(FN_80A5E1A0),
        ro_f32(F_4) as f64,
        actor as u32,
        rel(STR_THROW_80B478C0) as u32,
        1,
    );
    platform::in_frame(rel(0x80A5_E230u32), || gabon_bind_tex_pat_clip_80a5e230(actor, rel(STR_THROW_80B478C0), 1));
    platform::in_frame(rel(0x80A5_DCA0u32), || gabon_spawn_actor_0x176_and_set_owner_80a5dca0(actor));
}

/// Starts the dead clip and then retires the object, after which the actor must not be used.
///
/// # Original
/// - Ghidra: `FUN_80a5ecc0` at `0x80A5ECC0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ecc0_FUN_80a5ecc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Rebinds the animation holders and retires the object.
///
/// # Safety
/// The holders must be valid; after `0x800A1470` the actor must not be used.
///
/// # Confidence
/// high - the clip name, blend time and retire call are explicit.
pub unsafe fn da_en_gabon_initialize_state_die_fumi(actor: usize) {
    call4_f64(
        rel(FN_80A5E1A0),
        ro_f32(F_2) as f64,
        actor as u32,
        rel(STR_DEAD_80B478C8) as u32,
        0,
    );
    call1(FN_800A1470, actor as u32);
}

// --- 131b.3 `0x80A5EB00` clip-gated step with land smoke and sound cues -----

/// Per-frame Attack step: updates the clip holders, runs the step toward the target and the ground
/// check, and plays a landing smoke at frame 55.0 or 104.0. When the clip has stopped it switches
/// to Move; at frame 102.0 it hands the thrown item a new state, and at frames 99.0 and 18.0 it
/// plays a sound.
///
/// # Original
/// - Ghidra: `FUN_80a5eb00` at `0x80A5EB00` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5eb00_FUN_80a5eb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xEC` vertical speed, `+0x1EC` physics block,
///   `+0x584` clip holder, `+0x5C0`/`+0x544` holders, `+0x63C`/`+0x644`/`+0x648`
///   the two smoke points.
///
/// # Side effects
/// Two finalisers, three shared steps, up to two smoke emits and up to two
/// sound requests; may dispatch a new state.
///
/// # Safety
/// The holders, the clip holder and the sound manager `0x80429D5C` must be
/// live.
///
/// # Confidence
/// high - every frame constant, both scales, both sound ids and all five gates
/// are literal; `gabon_spawn_landing_smoke_80a5e2c0` reads only the first two words of its point, as
/// the original does.
pub unsafe fn da_en_gabon_execute_state_attack(this: usize) {
    let gabon = DaEnGabon::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let vtable = gabon.tex_pat() as usize;
    call1(platform::read_u32(vtable + vslot::M3D_ANM_TEX_PAT_RUN_INDEXED_HELPER_LOOP) as usize, (this + 0x5C0) as u32);
    let vtable = gabon.body_mdl() as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x544) as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    gabon_chase_turn_angle_to_side_target_80a5d9d0(this);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0_2));
        if call2_f64(FANM_CHECK_FRAME, ro_f32(F_55) as f64, gabon.clip_anm_addr()) != 0 {
            let mut point = GuestLocal::new([0u32; 3]);
            let base = point.as_mut_ptr() as usize;
            platform::write_u32(base, gabon.smoke_pos_a().x().to_bits());
            platform::write_u32(base + 4, body.pos().y().to_bits());
            platform::write_u32(base + 8, gabon.smoke_pos_a().z().to_bits());
            platform::in_frame(rel(0x80A5_E2C0u32), || gabon_spawn_landing_smoke_80a5e2c0(ro_f32(F_1_2) as f64, this, base));
        } else if call2_f64(FANM_CHECK_FRAME, ro_f32(F_104) as f64, gabon.clip_anm_addr()) != 0
        {
            platform::in_frame(rel(0x80A5_E2C0u32), || gabon_spawn_landing_smoke_80a5e2c0(ro_f32(F_0_7_2) as f64, this, gabon.smoke_pos_b().addr as usize));
        }
    }

    if call1(FANM_IS_STOP, gabon.clip_anm_addr()) != 0 {
        call2(vmethod(this, 0x60, 0xD4), this as u32, rel(STATE_MOVE));
    } else if call2_f64(FANM_CHECK_FRAME, ro_f32(F_102) as f64, gabon.clip_anm_addr()) != 0 {
        platform::in_frame(rel(0x80A5_DD20u32), || gabon_set_spawned_actor_state_by_variant_80a5dd20(this));
    } else if call2_f64(FANM_CHECK_FRAME, ro_f32(F_99) as f64, gabon.clip_anm_addr()) != 0 {
        let mut position = GuestLocal::new([0u32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(0x8042_9D5C),
            534,
            position.as_ptr() as u32,
            0,
        );
    } else if call2_f64(FANM_CHECK_FRAME, ro_f32(F_18) as f64, gabon.clip_anm_addr()) != 0 {
        let mut position = GuestLocal::new([0u32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(0x8042_9D5C),
            533,
            position.as_ptr() as u32,
            0,
        );
    }
}

// --- 135b.9 `0x80A5E590` `daEnGabon_c` state entry ---------------------------

/// Starts the Move state: the walk speed is 3.0, or 6.0 when a component of the controller reports
/// the matching id. It binds the wait clips, sets the tex-pat rate to 0.0, zeroes the speed, and
/// sets pat_countdown and wait_timer from random values. It also sets the action state to 1.
///
/// # Original
/// - Ghidra: `FUN_80a5e590` at `0x80A5E590` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e590_FUN_80a5e590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` the controller, `+0x5C0` the tex-pat holder,
///   `+0x638`/`+0x5FC` the timers.
///
/// # Side effects
/// Rebinds both clip holders, writes the velocity triple, both timers and
/// `+0x360`.
///
/// # Safety
/// The controller and its component must be live, and the clip holders must be
/// constructed.
///
/// # Confidence
/// medium - the four call shapes, the three timers and the two speed constants
/// are literal; the component returned by slot `+0x2C` and the BSS id
/// `0x80358004` are not named by this module.
pub unsafe fn da_en_gabon_initialize_state_move(this: usize) {
    let gabon = DaEnGabon::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let mut speed = ro_f32(F_3);
    let component = w133_vt0_ret(multi.state_mgr_addr() as usize, 0x2C) as usize;
    if w133_vt1_ret(component, 0x14, U32_80358004) != 0 {
        speed = ro_f32(F_6);
    }

    platform::in_frame(rel(0x80A5_E1A0u32), || gabon_bind_anm_chr_clip_80a5e1a0(this, rel(STR_WAIT_80B47890), 0, speed));
    platform::in_frame(rel(0x80A5_E230u32), || gabon_bind_tex_pat_clip_80a5e230(this, rel(STR_WAIT_80B47890), 1));
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(F_0) as f64,
        (this + 0x5C0) as u32,
        0,
    );

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);

    let first = (call1(D_GAME_COM_RND_INT, 60) as i32).wrapping_add(12);
    gabon.set_pat_countdown((first as u32) as i32);
    let second = (call1(D_GAME_COM_RND_INT, 60) as i32).wrapping_add(90);
    gabon.set_wait_timer((second as u32) as i32);
    act.set_action_state(1);
}


/// Registers the six Gabon states (Appear, Move, MoveEd, Attack, DieFumi, DieFall) with their
/// descriptors and callbacks.
///
/// # Original
/// - Ghidra: `FUN_80a5ef70` at `0x80A5EF70` (1,244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ef70_FUN_80a5ef70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates six `fState` records and six link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; the state parameter blocks must be readable.
///
/// # Confidence
/// high - all six `daEnGabon_c::StateID_*` strings appear verbatim.
pub unsafe fn register_gabon_states() {
    register_state(
        rel(0x80B7_1B10),
        rel(STATE_APPEAR as usize),
        rel(STR_DA_EN_GABON_C_STATE_ID_APPEAR as usize),
        rel(0x80B4_7D24),
        rel(0x80B4_7B68),
        rel(0x80A5_F450),
        None,
    );
    register_state(
        rel(0x80B7_1B50),
        rel(STATE_MOVE as usize),
        rel(STR_DA_EN_GABON_C_STATE_ID_MOVE as usize),
        rel(0x80B4_7D24),
        rel(0x80B4_7B8C),
        rel(0x80A5_F450),
        None,
    );
    register_state(
        rel(0x80B7_1B90),
        rel(STATE_MOVE_ED as usize),
        rel(STR_DA_EN_GABON_C_STATE_ID_MOVE_ED as usize),
        rel(0x80B4_7D24),
        rel(0x80B4_7BB0),
        rel(0x80A5_F450),
        None,
    );
    register_state(
        rel(0x80B7_1BD0),
        rel(STATE_ATTACK as usize),
        rel(STR_DA_EN_GABON_C_STATE_ID_ATTACK as usize),
        rel(0x80B4_7D24),
        rel(0x80B4_7BD4),
        rel(0x80A5_F450),
        None,
    );
    register_state(
        rel(0x80B7_1C10),
        rel(0x80B7_1C1C),
        rel(STR_DA_EN_GABON_C_STATE_ID_DIE_FUMI as usize),
        rel(0x80B4_7CF0),
        rel(0x80B4_7BF8),
        rel(0x80A5_F4B0),
        Some(call0_ret_u32(rel(0x80A5_F520))),
    );
    register_state(
        rel(0x80B7_1C50),
        rel(0x80B7_1C5C),
        rel(STR_DA_EN_GABON_C_STATE_ID_DIE_FALL as usize),
        rel(0x80B4_7CF0),
        rel(0x80B4_7C1C),
        rel(0x80A5_F4B0),
        Some(call0_ret_u32(rel(0x80A5_F510))),
    );
}

/// Allocates and constructs a new Gabon rock actor, installing the class vtable, the heap
/// allocator, the body and clip holders, and the tex-pat holder.
///
/// # Original
/// - Ghidra: `FUN_80a5d330` at `0x80A5D330` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d330_FUN_80a5d330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object address, or `0` on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base/holder constructors.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - the size, every vtable word and every initialiser are explicit; the
/// class label is inferred from the adjacent `gabon_rock` binder.
pub unsafe fn alloc_gabon_rock_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x668) as usize;
    let gabon = DaEnGabon::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, rel(DAT_80B478D0) as u32);
        call1(D_HEAP_ALLOCATOR_CT, gabon.heap_alloc_addr());
        platform::write_u32(gabon.res_file_addr() as usize, 0);
        call1(MDL_CT, (actor + DaEnGabon::OFFSET_BODY_MDL) as u32);
        call1(FANM_CT, gabon.clip_anm_addr());
        platform::write_u32(gabon.clip_anm_addr() as usize, rel(DAT_80B330E0) as u32);
        gabon.set_pat_res(0);
        gabon.set_tex_pat(ANM_BASE_VTABLE as u32);
        gabon.set_unk_5c4(0);
        gabon.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, gabon.unk_5cc_addr());
        gabon.set_tex_pat(DAT_80329548 as u32);
        gabon.set_unk_5e8(0);
    }
    actor
}

/// Creates the frame heap, loads the model for the variant from the resource file, and binds the
/// body and wait clips to the body model, the clip holder and the tex-pat holder.
///
/// # Original
/// - Ghidra: `FUN_80a5d590` at `0x80A5D590` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d590_FUN_80a5d590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the variant at `+0x634`.
///
/// # Side effects
/// Loads one model and rebinds three animation holders.
///
/// # Safety
/// The holders must be unbound or valid and the variant must index the three
/// pointer tables.
///
/// # Confidence
/// high - the model name, path, variant indexing and bind calls are explicit.
pub unsafe fn gabon_load_model_and_bind_clips_80a5d590(actor: usize) {
    let gabon = DaEnGabon::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        gabon.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let variant = gabon.variant() as usize;
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        platform::read_u32(rel(PTR_GABON_ROCK_80B47850) + variant * 4),
        platform::read_u32(rel(PTR_GABON_ROCK_PATH_80B47880) + variant * 4),
    );
    platform::write_u32(gabon.res_file_addr() as usize, model);

    let body_clip = call2(
        RES_FILE_GET_RES_MDL,
        gabon.res_file_addr(),
        platform::read_u32(rel(PTR_GABON_ROCK_MODEL_80B47888) + variant * 4),
    ) as usize;
    let mut body_slot = GuestLocal::new([body_clip as u32]);
    call6(
        MDL_CREATE,
        (actor + DaEnGabon::OFFSET_BODY_MDL) as u32,
        body_slot.as_mut_ptr() as u32,
        gabon.heap_alloc_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (actor + DaEnGabon::OFFSET_BODY_MDL) as u32);

    let wait_clip = call2(RES_FILE_GET_RES_ANM_CHR, gabon.res_file_addr(), rel(STR_WAIT_80B47890) as u32);
    let mut first_slot = GuestLocal::new([body_clip as u32]);
    let mut second_slot = GuestLocal::new([wait_clip]);
    call5(
        ANM_CHR_CREATE,
        gabon.clip_anm_addr(),
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        gabon.heap_alloc_addr(),
        0,
    );

    let wait_animation = call2(RES_FILE_GET_RES_ANM_TEX_PAT, gabon.res_file_addr(), rel(STR_WAIT_80B47890) as u32);
    gabon.set_pat_res(wait_animation);
    let mut first_damage = GuestLocal::new([body_clip as u32]);
    let mut second_damage = GuestLocal::new([wait_animation]);
    call6(
        ANM_TEX_PAT_CREATE,
        (actor + DaEnGabon::OFFSET_TEX_PAT) as u32,
        first_damage.as_mut_ptr() as u32,
        second_damage.as_mut_ptr() as u32,
        gabon.heap_alloc_addr(),
        0,
        1,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, gabon.heap_alloc_addr());
}

/// Rebuilds the actor's transform from its position and angles, applies the turn-limit offset to
/// the middle angle when it is reached, adds the two 12-unit pitch offsets, and commits the result
/// to the body model along with the scale.
///
/// # Original
/// - Ghidra: `FUN_80a5d770` at `0x80A5D770` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d770_FUN_80a5d770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with matrix storage at `+0x7C`.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the middle angle at `+0x102`, and commits the
/// transform to the holder at `+0x544`.
///
/// # Safety
/// The actor, its holders and the angle table index must be valid.
///
/// # Confidence
/// high - the rotation, both matrix offsets and the holder commits are
/// explicit; [`FN_80A5DBC0`] is only called by address.
pub unsafe fn gabon_rebuild_body_transform_80a5d770(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);

    // inferred: Ghidra prints no operand, but the actor is still live in r3.
    if platform::in_frame(rel(0x80A5_DAF0u32), || gabon_check_turn_limit_in_move_80a5daf0(actor)) != 0 {
        let delta = call1(rel(FN_80A5DBC0), actor as u32) as u16 as i16;
        angles[1] = (angles[1] as i16).wrapping_add(delta) as u16;
    }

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

    let mut middle_angle = GuestLocal::new([angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle_angle.as_mut_ptr() as u32,
    );

    let mut pitch_up = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        ro_f32(F_12) as f64,
        ro_f32(F_0) as f64,
        pitch_up.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        pitch_up.as_ptr() as u32,
        body.matrix_addr(),
    );

    let mut first_angle = GuestLocal::new([angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first_angle.as_mut_ptr() as u32,
    );

    let mut pitch_down = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        ro_f32(F_NEG_12) as f64,
        ro_f32(F_0) as f64,
        pitch_down.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        pitch_down.as_ptr() as u32,
        body.matrix_addr(),
    );

    let mut third_angle = GuestLocal::new([angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, (actor + DaEnGabon::OFFSET_BODY_MDL) as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, (actor + DaEnGabon::OFFSET_BODY_MDL) as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, (actor + DaEnGabon::OFFSET_BODY_MDL) as u32, 0);
}

/// Copies the translations of three body matrix nodes into the three smoke point slots.
///
/// # Original
/// - Ghidra: `FUN_80a5d8d0` at `0x80A5D8D0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d8d0_FUN_80a5d8d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the holder at `+0x544`.
///
/// # Side effects
/// Writes three 12-byte translation triples.
///
/// # Safety
/// The holder must contain matrix nodes 0, 3 and 6.
///
/// # Confidence
/// high - the three indices, scratch buffer and destinations are explicit.
pub unsafe fn gabon_copy_smoke_points_from_nodes_80a5d8d0(actor: usize) {
    let gabon = DaEnGabon::at(actor);
    let mut matrix = GuestLocal::new([0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (actor + DaEnGabon::OFFSET_BODY_MDL) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        gabon.smoke_pos_a().addr,
    );

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (actor + DaEnGabon::OFFSET_BODY_MDL) as u32,
        6,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        gabon.smoke_pos_b().addr,
    );

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (actor + DaEnGabon::OFFSET_BODY_MDL) as u32,
        3,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        gabon.smoke_pos_c().addr,
    );
}

/// Steps the middle angle by the per-side step for the current variant and clamps it to the
/// per-side limit. Returns 1 when the clamp applied, otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80a5d950` at `0x80A5D950` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d950_FUN_80a5d950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object; side byte at `+0x348`, variant at
///   `+0x634`, middle angle at `+0x102`.
///
/// # Returns
/// `1` when the limit was reached, `0` otherwise.
///
/// # Side effects
/// Writes the middle angle at `+0x102`.
///
/// # Safety
/// The index must stay inside the two four-entry tables.
///
/// # Confidence
/// high - the index arithmetic, both comparisons and the store are explicit.
pub unsafe fn gabon_step_turn_angle_clamp_80a5d950(actor: usize) -> u32 {
    let gabon = DaEnGabon::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let side = act.facing() as usize;
    let index = side * 2 + gabon.variant() as usize * 4;
    let current = body.angle().y();
    let mut angle = current.wrapping_add(read_i16(rel(DAT_80B2D1B0) + index));
    let limit = read_i16(rel(DAT_80B2D190) + index);
    let mut clamped = 0;

    if side == 0 {
        if limit <= angle {
            clamped = 1;
            angle = limit;
        }
    } else if current <= limit {
        clamped = 1;
        angle = limit;
    }

    body.angle().set_y(angle as i16);
    clamped
}

/// Reports whether the turn limit has been reached: it queries the controller for the Move state
/// and then compares the absolute limit with the absolute middle angle.
///
/// # Original
/// - Ghidra: `FUN_80a5daf0` at `0x80A5DAF0` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5daf0_FUN_80a5daf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the state node at `+0x394`.
///
/// # Returns
/// `1` when the absolute limit is at or below the absolute current angle,
/// `0` otherwise.
///
/// # Side effects
/// Two virtual calls via the `+0x394` vtable.
///
/// # Safety
/// The `+0x394` object and both vtables must be valid.
///
/// # Confidence
/// medium - the flow and comparison are explicit; the queried state is known
/// from the descriptor, but the node type is outside this lane.
pub unsafe fn gabon_check_turn_limit_in_move_80a5daf0(actor: usize) -> u32 {
    let gabon = DaEnGabon::at(actor);
    let multi = DActorMultiState::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let node = call1(
        vmethod(multi.state_mgr_addr() as usize, 0, 0x28),
        multi.state_mgr_addr(),
    ) as usize;
    if call2(
        vmethod(node, 0, 0x14),
        node as u32,
        rel(DESC_GABON_MOVE_80B71B60) as u32,
    ) == 0
    {
        return 0;
    }

    if gabon.variant() == 0 {
        return 0;
    }

    let side = act.facing() as usize;
    let index = side * 2 + gabon.variant() as usize * 4;
    let limit = call1(ABS, read_i16(rel(DAT_80B2D190) + index) as u32);
    let current = call1(ABS, body.angle().y() as u32);
    // The original keeps the sign-adjust idiom; both inputs are absolute
    // values, so this collapses to `limit <= current`.
    (((current as i32) >> 31)
        + ((limit <= current) as i32 - ((limit as i32) >> 31))) as u32
}

/// Spawns the thrown item at the actor position. It stores the item's id in spawned_id, writes the
/// actor's first word into the item, and activates the item.
///
/// # Original
/// - Ghidra: `FUN_80a5dca0` at `0x80A5DCA0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5dca0_FUN_80a5dca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object; position at `+0xAC`, variant at `+0x634`.
///
/// # Side effects
/// Allocates/spawns one object, writes two words and calls `0x8068B860`.
///
/// # Safety
/// The spawner must accept id `0x176` and the position must be valid.
///
/// # Confidence
/// medium - every operand is explicit; the meaning of effect id `0x176` is
/// not established in this lane.
pub unsafe fn gabon_spawn_actor_0x176_and_set_owner_80a5dca0(actor: usize) {
    let gabon = DaEnGabon::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    let object = call5(
        D_ACTOR_CONSTRUCT,
        0x176,
        (fbase.params() & 0x1000_0000) | gabon.variant(),
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    if object != 0 {
        gabon.set_spawned_id(GabonSpawnedItem::at(object).base_id());
        GabonSpawnedItem::at(object).set_owner_id(fbase.id());
        call1(rel(FN_8068B860), object as u32);
    }
}

/// Finds the thrown item by spawned_id and sets its state to one of two states chosen by the
/// variant.
///
/// # Original
/// - Ghidra: `FUN_80a5dd20` at `0x80A5DD20` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5dd20_FUN_80a5dd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the target handle at `+0x630`.
///
/// # Side effects
/// One lookup and one virtual state write on the target.
///
/// # Safety
/// The handle must be null or a live actor and its `+0x394` vtable valid.
///
/// # Confidence
/// medium - the lookup, variant branch and virtual slot are explicit; the two
/// target state constants are outside this lane.
pub unsafe fn gabon_set_spawned_actor_state_by_variant_80a5dd20(actor: usize) {
    let gabon = DaEnGabon::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, gabon.spawned_id()) as usize;
    if target != 0 {
        let vtable = platform::read_u32(GabonSpawnedItem::at(target).state_addr() as usize) as usize;
        let state = if gabon.variant() == 0 {
            rel(0x8082_ACB0)
        } else {
            rel(0x8082_AC70)
        };
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            GabonSpawnedItem::at(target).state_addr(),
            state,
        );
    }
}

/// Rebinds the named tex-pat clip to the tex-pat holder with the given loop flag, sets the body
/// animation blend to 0.0, and sets the tex-pat rate to 1.0.
///
/// # Original
/// - Ghidra: `FUN_80a5e230` at `0x80A5E230` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e230_FUN_80a5e230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
/// * `name` - animation name passed to the lookup. `// inferred:` the export
///   drops the second argument of `0x8023A200`, but the incoming `r4` still
///   holds this parameter at the call site.
/// * `flag` - forwarded as the last argument of `0x80166BD0`.
///
/// # Side effects
/// Rebinds the `+0x5C0` holder and writes `+0x5BC`.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// medium - the body is explicit; only the dropped `r4` needs the call-site
/// inference.
pub unsafe fn gabon_bind_tex_pat_clip_80a5e230(actor: usize, name: usize, flag: u32) {
    let gabon = DaEnGabon::at(actor);
    let animation = call2(RES_FILE_GET_RES_ANM_TEX_PAT, gabon.res_file_addr(), name as u32);
    gabon.set_pat_res(animation);
    let mut clip_slot = GuestLocal::new([animation]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        (actor + DaEnGabon::OFFSET_TEX_PAT) as u32,
        (actor + DaEnGabon::OFFSET_BODY_MDL) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        (actor + DaEnGabon::OFFSET_BODY_MDL) as u32,
        (actor + DaEnGabon::OFFSET_TEX_PAT) as u32,
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(F_1) as f64,
        (actor + DaEnGabon::OFFSET_TEX_PAT) as u32,
        0,
    );
}

/// Spawns a landing smoke effect at a point at height 5500.0, scaled uniformly. It uses the
/// water-landing effect name when the foot attribute of the actor is 12 and the normal landing
/// effect name otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a5e2c0` at `0x80A5E2C0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e2c0_FUN_80a5e2c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `scale` - uniform effect scale (the export shows it as a promoted `f32`).
/// * `actor` - owner actor; `+0x1EC` is the collision/terrain record.
/// * `point` - two-word x/z source; the y word is the constant `5500.0`.
///
/// # Side effects
/// Spawns one named effect.
///
/// # Safety
/// `point` must be readable and the actor record valid.
///
/// # Confidence
/// high - both names, the fixed z and the scale triple are explicit.
pub unsafe fn gabon_spawn_landing_smoke_80a5e2c0(scale: f64, actor: usize, point: usize) {
    let gabon = DaEnGabon::at(actor);
    let mut position = GuestLocal::new([
        platform::read_u32(point),
        platform::read_u32(point + 4),
        platform::read_u32(rel(DAT_80B2D1E4)),
    ]);
    let mut size = GuestLocal::new([scale as f32; 3]);
    let name = if call1(D_BC_GET_FOOT_ATTR, gabon.unk_1ec_addr()) as u16 == 0xC {
        rel(STR_SNDLANDSMK_80B47898)
    } else {
        rel(STR_LANDSMOKE_80B478AC)
    };
    call5(
        M_EF_CREATE_EFFECT,
        name as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        size.as_mut_ptr() as u32,
    );
}

/// Rebuilds the actor's transform and then refreshes the three smoke points.
///
/// # Original
/// - Ghidra: `FUN_80a5ee80` at `0x80A5EE80` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ee80_FUN_80a5ee80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Writes the matrix and three translation triples.
///
/// # Safety
/// The actor and its holder must be valid.
///
/// # Confidence
/// high - both calls are explicit; the export drops the receiver operand of
/// [`gabon_rebuild_body_transform_80a5d770`], which is still in `r3`.
pub unsafe fn da_en_gabon_final_update(actor: usize) {
    crate::platform::call1(crate::platform::rel(0x80A5_D770usize), actor as u32);
    platform::in_frame(rel(0x80A5_D8D0u32), || {
        gabon_copy_smoke_points_from_nodes_80a5d8d0(actor)
    });
}

/// Returns a constant word used as the tenth word of the DieFumi state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a5f510` at `0x80A5F510` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f510_FUN_80a5f510.c`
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
pub unsafe fn return_data_80357bf4_80a5f510() -> u32 {
    0x8035_7BF4
}

/// Returns a constant word used as the tenth word of the DieFall state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a5f520` at `0x80A5F520` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f520_FUN_80a5f520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn return_data_80357bb4_80a5f520() -> u32 {
    0x8035_7BB4
}

/// Registration callback for the four normal states: releases the state record and, when the mode
/// is positive, frees it.
///
/// # Original
/// - Ghidra: `FUN_80a5f450` at `0x80A5F450` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f450_FUN_80a5f450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the dispose call.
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
/// high - the table names this callback and the body is explicit.
pub unsafe fn s_f_state_id_da_en_gabon_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Registration callback for the two death states: releases the state record and, when the mode is
/// positive, frees it.
///
/// # Original
/// - Ghidra: `FUN_80a5f4b0` at `0x80A5F4B0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f4b0_FUN_80a5f4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the dispose call.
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
/// high - the table names this callback and the body is explicit.
pub unsafe fn s_f_state_virtual_id_da_en_gabon_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Walks down a chain of child links, testing each child with a virtual predicate, and returns the
/// node whose child passed. After five children it recurses into the fifth.
///
/// # Original
/// - Ghidra: `FUN_80a5f610` at `0x80A5F610` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f610_FUN_80a5f610.c`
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
/// medium - the five-step unrolling is explicit; the predicate's owner is
/// outside this lane.
pub unsafe fn s_f_state_virtual_id_da_en_gabon_super_id(node: usize) -> usize {
    let mut current = node;
    for _ in 0..4 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        if call1(vmethod(child, 0, 0xC), child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }

    let child = AgOwnerChainNode::at(current as usize).owner() as usize;
    if call1(vmethod(child, 0, 0xC), child as u32) != 0 {
        return current;
    }
    platform::in_frame(rel(0x80A5_F610u32), || s_f_state_virtual_id_da_en_gabon_super_id(AgOwnerChainNode::at(current as usize).owner() as usize))
}

/// Returns whether the state name of an object, taken after its last colon, equals the given state
/// name.
///
/// # Original
/// - Ghidra: `FUN_80a5f6f0` at `0x80A5F6F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f6f0_FUN_80a5f6f0.c`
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
/// medium - the flow and both string helpers are explicit; the state-name role
/// is inferred from the `daEnGabon_c` callback cluster.
pub unsafe fn s_f_state_id_da_en_gabon_is_same_name(object: usize, state_name: usize) -> bool {
    let mut suffix = state_name as u32;
    let colon = call2(STRRCHR, state_name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = (colon + 1) as u32;
    }

    let own_name = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let own_colon = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix) == 0
}

// --- 122c. `0x80A50000` planner-bucket rows --------------------------------

/// Turns the middle angle toward a target chosen by the variant and the facing side, at a fixed
/// rate of 1024 per step. Returns whether the angle has arrived.
///
/// # Original
/// - Ghidra: `FUN_80a5d9d0` at `0x80A5D9D0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d9d0_FUN_80a5d9d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x634` is the table-row index and `+0x348` the side
///   byte; `+0x102` is the `i16` facing.
///
/// # Returns
/// The callee's arrival flag: `1` when `+0x102` reached the target, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F4F0(this + 0x102, target, 0x400)` on both paths.
///
/// # Safety
/// The actor must be live. The index is not bounds-checked; rows `>= 2` land
/// in the following float block, exactly as the original reads them.
///
/// # Confidence
/// medium - all seventeen words and both literals are decoded from the ELF and
/// the tail target is the import addend `0x8015F4F0`; the meaning of `+0x634`
/// (row index versus a count) is inferred from the `rlwinm r6,r4,2,0,29`
/// scaling and the two populated rows.
pub unsafe fn gabon_chase_turn_angle_to_side_target_80a5d9d0(this: usize) -> u32 {
    let gabon = DaEnGabon::at(this);
    let act = DActor::at(this);
    let index = gabon.variant();
    if index == 0 {
        // observed: `li r4,0` / `li r5,0x400` / `addi r3,r3,0x102`.
        return call3(S_LIB_CHASE_ANGLE, gabon.unk_102_addr(), 0, 0x400);
    }
    let side = act.facing() as usize;
    let target =
        read_i16(rel(TABLE_80B2D190) + index as usize * 4 + side * 2) as i32;
    call3(
        S_LIB_CHASE_ANGLE,
        gabon.unk_102_addr(),
        target as u32,
        0x400,
    )
}

/// Calls the destructor thunk of a state object with the 0x18 this-adjustor, forwarding the second
/// object.
///
/// # Original
/// - Ghidra: `FUN_80a5f7b0` at `0x80A5F7B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f7b0_FUN_80a5f7b0.c`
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
pub unsafe fn s_f_state_id_da_en_gabon_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Calls the destructor thunk of a state object with the 0x24 this-adjustor, forwarding the second
/// object.
///
/// # Original
/// - Ghidra: `FUN_80a5f7e0` at `0x80A5F7E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f7e0_FUN_80a5f7e0.c`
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
pub unsafe fn s_f_state_id_da_en_gabon_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 135b.8 `0x80A5E1A0` single-holder clip binder ---------------------------

/// Binds a named clip into the clip holder over the body holder with the loop flag, applies the
/// rate to the pair, and then sets the clip holder with the fixed value 1.0 through a further
/// holder call.
///
/// # Original
/// - Ghidra: `FUN_80a5e1a0` at `0x80A5E1A0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e1a0_FUN_80a5e1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnGabon_c` actor; `+0x540` the animation bank, `+0x544`
///   the shared holder, `+0x584` the clip element.
/// - `name`: clip-name pointer.
/// - `loop_flag`: fourth argument of the binder.
/// - `rate`: blend rate applied to the pair.
///
/// # Side effects
/// Rebinds `+0x584`, sets its blend rate and its frame.
///
/// # Safety
/// The actors' three holders and the bank must be constructed.
///
/// # Confidence
/// high - the export drops the clip-name argument of `0x8023A0B0`, but the raw
/// stream keeps it in `r4` and uses `+0x540` (bank) / `+0x544` (shared holder);
/// `docs/SPEC_WAVE152_ENEMIES.md` prints `+0x548` for the shared holder.
pub unsafe fn gabon_bind_anm_chr_clip_80a5e1a0(this: usize, name: usize, loop_flag: u32, rate: f32) {
    let gabon = DaEnGabon::at(this);
    let mut animation = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, gabon.res_file_addr(), name as u32)]);
    call4(
        ANM_CHR_SET_ANM,
        gabon.clip_anm_addr(),
        (this + DaEnGabon::OFFSET_BODY_MDL) as u32,
        animation.as_mut_ptr() as u32,
        loop_flag,
    );
    call3_f64(
        MDL_SET_ANM,
        rate as f64,
        (this + DaEnGabon::OFFSET_BODY_MDL) as u32,
        gabon.clip_anm_addr(),
    );
    w142_set_anim_rate(gabon.clip_anm_addr(), ro_f32(F_1));
}

// --- 136b.6 `0x80A5DBC0` `daEnGabon_c` angle step ----------------------------

/// Computes a sine-shaped angle delta: 65536 is divided by the wave divisor, the result is scaled
/// by the clip frame, read as a turn fraction, passed through sine, and multiplied by the turn
/// amplitude.
///
/// # Original
/// - Ghidra: `FUN_80a5dbc0` at `0x80A5DBC0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5dbc0_FUN_80a5dbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnGabon_c` actor; `+0x5AC` the speed divisor, `+0x584` the
///   element whose `+4` object answers slot `+0x20`, `+0x660` the amplitude.
///
/// # Returns
/// The truncated angle delta.
///
/// # Side effects
/// None beyond the two `main.dol` calls.
///
/// # Safety
/// `+0x5AC` must be non-zero and positive, exactly as the original assumes (a
/// zero divisor traps). The `+0x584` element and its slot must be live.
///
/// # Confidence
/// medium - the division, the `qr3` widen, the sine and the amplitude multiply
/// are literal; the `+0x20` slot's meaning is not established. The raw stream
/// sign-extends with `extsh` at `0x80A5DBF8`, not `extsb` as the specification
/// states.
pub unsafe fn gabon_sine_angle_delta_80a5dbc0(this: usize) -> i32 {
    let gabon = DaEnGabon::at(this);
    let speed = gabon.wave_divisor() as i32;
    // observed: `divw r0,r4,r0` with `r4 = 0x10000`, then `extsh r30,r0`.
    // `divw` by zero gives 0 for this positive dividend (no trap).
    let scaled = 0x1_0000i32.checked_div(speed).unwrap_or(0) as i16 as i32;
    let gain = call1_ret_f32(BANM_GET_FRAME, gabon.clip_anm_addr());
    let product = (scaled as f32 * gain) as i32;

    // observed: `sth r0,8(r1)` + `psq_l f1,0(r3),3,1` -> `(f32)(u16)product`.
    let turns = product as u16 as f32 * ro_f32(F_0_003906);
    let sine = w141_sin16(turns);
    let amplitude = ((gabon.turn_amplitude() as u16) as i16) as i32;
    (amplitude as f32 * sine) as i32
}
