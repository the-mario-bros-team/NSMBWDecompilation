//! `daEnGakeNoko_c`: 23 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, CliffKoopaSound, DActor, DBaseActor, DEn, DaEnGakeNoko};

/// Class vtable installed at +0x60 by the allocating constructor (alloc_gabon_actor).
const CLASS_VT: usize = 0x80B4_7DC0;
/// Vtable re-stamped into the animation holder at +0x584 (alloc_gabon_actor).
const ANIM_HOLDER_VT: usize = 0x80B3_30E0;
/// Float added to the actor Y for the sound emit point and used as a probe seed (da_en_gake_noko_execute_state_fool_move, da_en_gake_noko_execute_state_fall, da_en_gake_noko_execute_state_fall2).
const VERTICAL_OFFSET: usize = 0x80B2_D27C;
/// Module data at `0x80B7_1E90`.
const BSS_80B71E90: usize = 0x80B7_1E90;
/// Module data at `0x80B7_1E98`.
const BSS_80B71E98: usize = 0x80B7_1E98;
/// Module data at `0x80B2_D278`.
const DATA_80B2D278: usize = 0x80B2_D278;
/// Module data at `0x80B2_D280`.
const DATA_80B2D280: usize = 0x80B2_D280;
/// Module data at `0x80B2_D230`.
const TABLE_80B2D230: usize = 0x80B2_D230;


/// Gabon `Appear`/`Move` handler: binds the `net_walk2` clip and seeds the
/// per-direction speed and animation rate.
///
/// # Original
/// - Ghidra: `FUN_80a60000` at `0x80A60000` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60000_FUN_80a60000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnGabon_c` instance; direction byte at `+0x348`.
///
/// # Side effects
/// Writes the actor's speed fields and animation state.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the call sequence and table indexing are explicit.
pub unsafe fn da_en_gake_noko_initialize_state_move(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnGakeNoko::OFFSET_MODEL_RESOURCE) as u32, crate::platform::rel(DAT_80B47D8C) as u32);

    let index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    call4(
        ANM_CHR_SET_ANM,
        gake.anim_holder_addr(),
        (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32,
        clip.as_mut_ptr() as u32,
        crate::game::layouts::AgTblDat80b2d230::at(crate::platform::rel(DAT_80B2D230)).item_0((index) as usize),
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32,
        gake.anim_holder_addr(),
    );

    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTblDat80b2d228::at(crate::platform::rel(DAT_80B2D228)).item_0((index) as usize)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(speed);
}

/// Gabon `MoveEd` handler: identical body to [`da_en_gake_noko_initialize_state_move`].
///
/// The export shows the same 156-byte body at a second address, so both states
/// share the clip binding and per-direction speed seed.
///
/// # Original
/// - Ghidra: `FUN_80a601a0` at `0x80A601A0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a601a0_FUN_80a601a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the actor's speed fields and animation state.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the body is byte-for-byte the same shape as `0x80A60000`.
pub unsafe fn da_en_gake_noko_initialize_state_fool_move(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnGakeNoko::OFFSET_MODEL_RESOURCE) as u32, crate::platform::rel(DAT_80B47D8C) as u32);

    let index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    call4(
        ANM_CHR_SET_ANM,
        gake.anim_holder_addr(),
        (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32,
        clip.as_mut_ptr() as u32,
        crate::game::layouts::AgTblDat80b2d230::at(crate::platform::rel(DAT_80B2D230)).item_0((index) as usize),
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32,
        gake.anim_holder_addr(),
    );

    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTblDat80b2d228::at(crate::platform::rel(DAT_80B2D228)).item_0((index) as usize)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(speed);
}

/// Gabon `Move` per-frame handler.
///
/// Lazily initialises the two probe tables at `0x80B71EB0`/`0x80B71EB4` from
/// `0x80B2D284`, `0x80B2D27C` and `0x80B2D288`, runs the base animation update
/// at `+0x1C`, then calls [`cliff_koopa_probe_kind_is_8_80a5fe90`] with the direction-selected probe
/// pair. A zero result switches to `0x80B71DA0`.
///
/// # Original
/// - Ghidra: `FUN_80a60250` at `0x80A60250` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60250_FUN_80a60250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Initialises two BSS tables once, runs the base update and may switch state.
///
/// # Safety
/// The actor's animation holder and vtable must be valid.
///
/// # Confidence
/// high - the table indexing and state switch are explicit.
pub unsafe fn da_en_gake_noko_execute_state_fool_move(actor: usize) {
    if platform::read_u8(crate::platform::rel(DAT_80B71EA8)) == 0 {
        platform::write_u32(crate::platform::rel(DAT_80B71EB0), platform::read_u32(crate::platform::rel(DAT_80B2D284)));
        platform::write_u32(crate::platform::rel(DAT_80B71EB4), platform::read_u32(crate::platform::rel(DAT_80B2D27C)));
        platform::write_u32(crate::platform::rel(DAT_80B71EB8), platform::read_u32(crate::platform::rel(DAT_80B2D288)));
        platform::write_u32(crate::platform::rel(DAT_80B71EBC), platform::read_u32(crate::platform::rel(DAT_80B2D27C)));
        platform::write_u8(crate::platform::rel(DAT_80B71EA8), 1);
    }

    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = crate::game::layouts::DaEnGakeNoko::at(actor as usize).model_holder() as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    position[0] = crate::game::layouts::AgTblDat80b71eb0::at(crate::platform::rel(DAT_80B71EB0)).item_0_by8((index) as usize);
    position[1] = crate::game::layouts::AgTblDat80b71eb4::at(crate::platform::rel(DAT_80B71EB4)).item_0_by8((index) as usize);

    if platform::in_frame(crate::platform::rel(0x80A5_FE90u32), || cliff_koopa_probe_kind_is_8_80a5fe90(actor, position.as_mut_ptr() as usize, position.as_mut_ptr() as usize + 4)) == 0 {
        let switch_state = vmethod(actor, VPTR, 0xD4);
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71DA0) as u32);
    }
}

/// Gabon `MoveEd` timer handler.
///
/// Runs the base animation update, decrements the counter at `+0x5F0`, and
/// switches to `0x80B71D60` when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a60360` at `0x80A60360` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60360_FUN_80a60360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Decrements an actor counter and may switch state.
///
/// # Safety
/// The actor's animation holder and vtable must be valid.
///
/// # Confidence
/// high - the loop and switch are explicit.
pub unsafe fn da_en_gake_noko_execute_state_air(actor: usize) {
    let vtable = crate::game::layouts::DaEnGakeNoko::at(actor as usize).model_holder() as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32);

    let timer = (crate::game::layouts::DaEnGakeNoko::at(actor as usize).timer() as i32) - 1;
    crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(timer as u32);
    if timer < 1 {
        let switch_state = vmethod(actor, VPTR, 0xD4);
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71D60) as u32);
    }
}

/// Gabon `Appear`/`Attack` entry handler.
///
/// Sets a neutral speed, starts the short blend at `0x80B2D238`, arms the
/// thirty-frame timer and marks phase 1.
///
/// # Original
/// - Ghidra: `FUN_80a603d0` at `0x80A603D0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a603d0_FUN_80a603d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes four speed fields, the timer and the phase word.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn da_en_gake_noko_initialize_state_awake(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        gake.anim_holder_addr(),
    );

    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(speed);
    crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(0x1E);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Gabon two-phase attack handler.
///
/// Phase 1 counts down `+0x5F0`; at zero it starts the `0x80B2D268` blend,
/// writes the `0x80B2D28C` vertical speed, rearms for sixty frames and moves to
/// phase 2. Phase 2 counts down again and switches to `0x80B71DA0`.
///
/// # Original
/// - Ghidra: `FUN_80a60440` at `0x80A60440` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60440_FUN_80a60440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Decrements counters, writes speed fields and may switch state.
///
/// # Safety
/// The animation holder and vtable must be valid.
///
/// # Confidence
/// high - both phases are explicit.
pub unsafe fn da_en_gake_noko_execute_state_awake(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = crate::game::layouts::DaEnGakeNoko::at(actor as usize).model_holder() as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let phase = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if phase == 1 {
        let timer = (crate::game::layouts::DaEnGakeNoko::at(actor as usize).timer() as i32) - 1;
        crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(timer as u32);
        if timer < 1 {
            call2_f64(
                BANM_SET_RATE,
                read_f32(crate::platform::rel(DAT_80B2D268)) as f64,
                gake.anim_holder_addr(),
            );
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(DAT_80B2D238)));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2D28C)));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(DAT_80B2D238)));
            crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(0x3C);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if phase == 2 {
        let timer = (crate::game::layouts::DaEnGakeNoko::at(actor as usize).timer() as i32) - 1;
        crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(timer as u32);
        if timer < 1 {
            let switch_state = vmethod(actor, VPTR, 0xD4);
            call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71DA0) as u32);
        }
    }
}

/// Gabon `DieFumi`/`DieFall` entry handler.
///
/// Writes the neutral speed to all three axes, starts the long `0x80B2D290`
/// blend, then immediately resets it with `0x80B2D238`.
///
/// # Original
/// - Ghidra: `FUN_80a60520` at `0x80A60520` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60520_FUN_80a60520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes three speed fields and calls two blend helpers.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn da_en_gake_noko_initialize_state_fall(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(speed);
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(DAT_80B2D290)) as f64,
        gake.anim_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        gake.anim_holder_addr(),
    );
}

/// Gabon `Attack` per-frame handler.
///
/// Runs the base updates, emits the `Wm_mr_sndbrakesmk` sound event at the
/// actor position with the `0x80B2D27C` vertical offset, and switches to
/// `0x80B71E20` when [`cliff_koopa_probe_kind_is_8_80a5fe90`] reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80a60590` at `0x80A60590` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60590_FUN_80a60590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Emits a sound event and may switch state.
///
/// # Safety
/// The actor, its sound object and vtable must be valid.
///
/// # Confidence
/// high - the sound call arguments and state switch are explicit.
pub unsafe fn da_en_gake_noko_execute_state_fall(actor: usize) {
    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = crate::game::layouts::DaEnGakeNoko::at(actor as usize).model_holder() as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    position[1] = (read_f32(crate::platform::rel(DAT_80B2D27C)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y()).to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();

    let sound = crate::game::layouts::DaEnGakeNoko::at(actor as usize).sound_emitter() as usize;
    let sound_obj = CliffKoopaSound::at(sound as usize);
    let emit = sound_obj.unk_a0() as usize;
    call6(
        emit,
        (actor + DaEnGakeNoko::OFFSET_SOUND_EMITTER) as u32,
        crate::platform::rel(DAT_80B47DA0) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if platform::in_frame(crate::platform::rel(0x80A5_FE90u32), || cliff_koopa_probe_kind_is_8_80a5fe90(actor, crate::platform::rel(DAT_80B47D98), crate::platform::rel(DAT_80B47D98) + 4)) != 0 {
        let switch_state = vmethod(actor, VPTR, 0xD4);
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71E20) as u32);
    }
}

/// Gabon `Attack` follow-up handler.
///
/// Writes the neutral speed, starts the short `0x80B2D268` blend and sets a
/// twenty-five-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80a60670` at `0x80A60670` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60670_FUN_80a60670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes three speed fields, the timer and one blend.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn da_en_gake_noko_initialize_state_fall2(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(speed);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DAT_80B2D268)) as f64,
        gake.anim_holder_addr(),
    );
    crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(0x19);
}

/// Gabon delayed attack handler.
///
/// While `+0x5F0` is positive it only decrements. At zero it starts the long
/// `0x80B2D290` blend and resets it with `0x80B2D238`, then emits the
/// `Wm_mr_sndbrakesmk` event. Finally a successful [`cliff_koopa_probe_kind_is_8_80a5fe90`] probe with
/// the `0x80B47DB4`/`0x80B47DB8` offsets switches to `0x80B71E20`.
///
/// # Original
/// - Ghidra: `FUN_80a606e0` at `0x80A606E0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a606e0_FUN_80a606e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Decrements a counter, writes blends, emits a sound event and may switch
/// state.
///
/// # Safety
/// The actor, sound object and vtable must be valid.
///
/// # Confidence
/// high - the branch structure and call arguments are explicit.
pub unsafe fn da_en_gake_noko_execute_state_fall2(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = crate::game::layouts::DaEnGakeNoko::at(actor as usize).model_holder() as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if (crate::game::layouts::DaEnGakeNoko::at(actor as usize).timer() as i32) < 1 {
        call2_f64(
            FANM_SET_FRAME,
            read_f32(crate::platform::rel(DAT_80B2D290)) as f64,
            gake.anim_holder_addr(),
        );
        call2_f64(
            BANM_SET_RATE,
            read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
            gake.anim_holder_addr(),
        );

        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        position[0] = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
        position[1] = (read_f32(crate::platform::rel(DAT_80B2D27C)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y()).to_bits();
        position[2] = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();

        let sound = crate::game::layouts::DaEnGakeNoko::at(actor as usize).sound_emitter() as usize;
        let sound_obj = CliffKoopaSound::at(sound as usize);
        let emit = sound_obj.unk_a0() as usize;
        call6(
            emit,
            (actor + DaEnGakeNoko::OFFSET_SOUND_EMITTER) as u32,
            crate::platform::rel(DAT_80B47DA0) as u32,
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    } else {
        let timer = (crate::game::layouts::DaEnGakeNoko::at(actor as usize).timer() as i32) - 1;
        crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(timer as u32);
    }

    if platform::in_frame(crate::platform::rel(0x80A5_FE90u32), || cliff_koopa_probe_kind_is_8_80a5fe90(actor, crate::platform::rel(DAT_80B47DB4), crate::platform::rel(DAT_80B47DB4) + 4)) != 0 {
        let switch_state = vmethod(actor, VPTR, 0xD4);
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71E20) as u32);
    }
}

/// Gabon `Attack` recovery handler.
///
/// Starts the `0x80B2D288` blend and arms a sixty-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80a60800` at `0x80A60800` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60800_FUN_80a60800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Calls one blend helper and writes the timer.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - both operations are explicit.
pub unsafe fn da_en_gake_noko_initialize_state_hang(actor: usize) {
    let gake = DaEnGakeNoko::at(actor);
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(DAT_80B2D288)) as f64,
        gake.anim_holder_addr(),
    );
    crate::game::layouts::DaEnGakeNoko::at(actor as usize).set_timer(0x3C);
}

/// Flips the actor's side and lateral speed when the lateral probe misses.
///
/// # Original
/// - Ghidra: `FUN_80a600b0` at `0x80A600B0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a600b0_FUN_80a600b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` the side byte, `+0xE8` the lateral speed,
///   `+0x5B8` a per-side mode byte, `+0x544` the animation holder.
///
/// # Side effects
/// Lazily fills the shared `0x80B71E98` table from in-REL constants, updates
/// the holder and the base object, probes the two side-selected offsets and,
/// on a miss, flips `+0x348`, negates `+0xE8` and writes the side's mode byte.
///
/// # Safety
/// The `+0x544` holder must be live; the shared table is written before it is
/// read, so no external datum is needed.
///
/// # Confidence
/// medium - every store, the side arithmetic and the probe call are literal;
/// the roles of `+0xE8` (lateral speed) and `+0x5B8` (per-side mode) are
/// inferred from the values written.
pub unsafe fn da_en_gake_noko_execute_state_move(this: usize) {
    if platform::read_u8(crate::platform::rel(BSS_80B71E90)) == 0 {
        write_f32(crate::platform::rel(BSS_80B71E98), read_f32(crate::platform::rel(DATA_80B2D278)));
        crate::game::layouts::AgTblBss80b71e98::at(crate::platform::rel(BSS_80B71E98)).set_word_4_f32(read_f32(crate::platform::rel(VERTICAL_OFFSET)));
        crate::game::layouts::AgTblBss80b71e98::at(crate::platform::rel(BSS_80B71E98)).set_word_8_f32(read_f32(crate::platform::rel(DATA_80B2D280)));
        crate::game::layouts::AgTblBss80b71e98::at(crate::platform::rel(BSS_80B71E98)).set_word_c_f32(read_f32(crate::platform::rel(VERTICAL_OFFSET)));
        platform::write_u8(crate::platform::rel(BSS_80B71E90), 1);
    }

    w131_vt(this + DaEnGakeNoko::OFFSET_MODEL_HOLDER, 0x1C);
    call1(D_EN_POS_MOVE, this as u32);

    // observed: the two probe floats are the side's 8-byte stride entry.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let mut pair = crate::platform::GuestLocal::new( [
        crate::game::layouts::AgTblBss80b71e98::at(crate::platform::rel(BSS_80B71E98)).item_0_by8_f32((side) as usize),
        crate::game::layouts::AgTblBss80b71e98::at(crate::platform::rel(BSS_80B71E98)).item_4_by8_f32((side) as usize),
    ]);
    let pair_ptr = pair.as_mut_ptr();
    let hit = call3(
        crate::platform::rel(W133_FN_80A5FE90),
        this as u32,
        pair_ptr as u32,
        (pair_ptr as usize + 4) as u32,
    );
    if hit == 0 {
        // observed: the side byte is loaded again after the probe call.
        let flipped = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
        let mode = crate::game::layouts::AgTblTable80b2d230::at(crate::platform::rel(TABLE_80B2D230)).item_0(flipped as usize);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
        crate::game::layouts::DaEnGakeNoko::at(this as usize).set_unk_5b8(mode as u8);
    }
}


/// Allocates and constructs one `daEnGabon_c` actor (size `0x720`).
///
/// Observed layout: class vtable `0x80B47DC0` at `+0x060`, a model block at
/// `+0x524`, a model holder at `+0x544`, an animation holder at `+0x584`
/// rewritten to `0x80B330E0`, a `0x803295D8`/`0x80329548` pair at `+0x5C0`,
/// an animation node at `+0x5F4` rewritten to `0x80329958`, and counter/flag
/// fields at `+0x708..+0x718`.
///
/// # Original
/// - Ghidra: `FUN_80a5f810` at `0x80A5F810` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f810_FUN_80a5f810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable. The result is the actor
/// pointer, or zero when allocation fails.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnGabon_c` state table.
pub unsafe fn alloc_gabon_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x720) as usize;
    let gake = DaEnGakeNoko::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(CLASS_VT as u32));
        call1(D_HEAP_ALLOCATOR_CT, gake.heap_allocator_addr());
        gake.set_model_resource(0);
        call1(MDL_CT, (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32);
        call1(FANM_CT, gake.anim_holder_addr());
        platform::write_u32(gake.anim_holder_addr() as usize, crate::platform::rel(ANIM_HOLDER_VT as u32));
        gake.set_unk_5bc(0);
        gake.set_unk_5c0(0x8032_95D8);
        gake.set_unk_5c4(0);
        gake.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, gake.anm_allocator_addr());
        gake.set_unk_5c0(0x8032_9548);
        gake.set_unk_5e8(0);
        call1(EFFECT_CT, (actor + DaEnGakeNoko::OFFSET_SOUND_EMITTER) as u32);
        gake.set_sound_emitter(0x8032_9958);
        gake.set_unk_708(0);
        gake.set_unk_70c(0);
        gake.set_unk_710(0);
        gake.set_unk_711(0);
        gake.set_unk_714(0);
        gake.set_unk_718(0);
    }
    actor
}

/// Initialises the Gabon attack/probe parameter block on a freshly created
/// actor.
///
/// Writes `+0x432 = 1` first, copies seven words from
/// `0x80B2D248..0x80B2D260` to `+0x414..+0x42C`, stores `slot` at `+0x430`,
/// and stores the upper byte of `0x80B2D264` at `+0x431`.
///
/// # Original
/// - Ghidra: `FUN_80a5fdf0` at `0x80A5FDF0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5fdf0_FUN_80a5fdf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnGabon_c` instance.
/// * `slot` - byte copied from the registration parameter.
///
/// # Side effects
/// Writes ten actor bytes/words.
///
/// # Safety
/// `actor` must point to a writable Gabon object.
///
/// # Confidence
/// high - every store is explicit.
pub unsafe fn cliff_koopa_init_attack_record_80a5fdf0(actor: usize, slot: u8) {
    let en = DEn::at(actor);
    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_D248))));
    en.set_death_speed_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_D24C))));
    en.set_death_fall_limit(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_D250))));
    en.set_death_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_D254))));
    en.set_death_state(platform::read_u32(crate::platform::rel(0x80B2_D258)));
    en.set_death_unk_428(platform::read_u32(crate::platform::rel(0x80B2_D25C)));
    en.set_death_unk_42c(platform::read_u32(crate::platform::rel(0x80B2_D260)));
    en.set_death_variant(slot);
    en.set_death_killer_slot((platform::read_u32(crate::platform::rel(0x80B2_D264)) >> 16) as u8);
}

/// Ground probe shared by the Gabon move/attack handlers.
///
/// Promotes `actor.x + pos[0]` and `actor.z + pos[1]` to `double`, calls
/// `0x80070BF0` with the actor's direction byte `+0x38F`, shifts the result
/// right by 16, masks to a byte, subtracts eight and returns
/// `(value).leading_zeros() >> 5`, i.e. 1 when the unsigned difference is zero
/// or one, else 0.
///
/// # Original
/// - Ghidra: `FUN_80a5fe90` at `0x80A5FE90` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5fe90_FUN_80a5fe90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnGabon_c` instance.
/// * `position` - two `f32` words: x at `+0`, z at `+4`.
///
/// # Side effects
/// None beyond the probe call.
///
/// # Safety
/// `position` must point to at least two readable `f32` values.
///
/// # Confidence
/// high - the arithmetic is explicit.
pub unsafe fn cliff_koopa_probe_kind_is_8_80a5fe90(actor: usize, offset_x: usize, offset_y: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // observed: `lfs f1,0(r4)` and `lfs f0,0(r5)`: two separate pointers
    // (every caller passes `p` and `p + 4`).
    let probe = call3_f64_f64(
        D_BC_GET_UNIT_KIND,
        (body.pos().x() + read_f32(offset_x)) as f64,
        (body.pos().y() + read_f32(offset_y)) as f64,
        act.layer() as u32,
    );
    ((probe >> 16) & 0xFF).wrapping_sub(8).leading_zeros() >> 5
}

/// Destroys a `daEnGabon_c` actor.
///
/// Tears down the animation node at `+0x5F4`, the animation holders at
/// `+0x5C0` and `+0x584`, the model holder at `+0x544`, the model block at
/// `+0x524` and the base object. When `free` is positive it also releases the
/// allocation. Returns the actor pointer.
///
/// # Original
/// - Ghidra: `FUN_80a609a0` at `0x80A609A0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a609a0_FUN_80a609a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor to destroy; zero is accepted and returned unchanged.
/// * `free` - when greater than zero, the allocation is released.
///
/// # Side effects
/// Destroys sub-objects and possibly frees memory.
///
/// # Safety
/// `actor` must be a constructed Gabon object or zero.
///
/// # Confidence
/// high - the teardown chain is explicit.
pub unsafe fn da_en_gake_noko_destruct(actor: usize, free: i32) -> usize {
    let gake = DaEnGakeNoko::at(actor);
    if actor != 0 {
        let animation = actor + DaEnGakeNoko::OFFSET_SOUND_EMITTER;
        platform::write_u32(animation, 0x8032_9958);
        call1(LEVEL_EFFECT_CLEANUP, animation as u32);
        // The original re-tests the non-null pointer; it cannot be null here.
        call2(EFFECT_DT, animation as u32, 0);

        call2(ANM_TEX_PAT_DT, (actor + DaEnGakeNoko::OFFSET_UNK_5C0) as u32, 0xFFFF_FFFF);
        call2(FANM_DT, gake.anim_holder_addr(), 0);
        call2(MDL_DT, (actor + DaEnGakeNoko::OFFSET_MODEL_HOLDER) as u32, 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, gake.heap_allocator_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);

        if free > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// `daEnGesso_c` registration callback (first variant).
///
/// Clears the registered state through `0x8015F800` and, only for a positive
/// `mode`, runs the extra dispose call `0x802B9280`. The state pointer is
/// returned unchanged. This is byte-identical to [`fire_snake_state_dtor_80a5ae30`].
///
/// # Original
/// - Ghidra: `FUN_80a610c0` at `0x80A610C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a610c0_FUN_80a610c0.c`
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
pub unsafe fn s_f_state_id_da_en_gake_noko_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// `daEnGesso_c` registration callback (second variant).
///
/// Byte-for-byte the same flow as [`s_f_state_id_da_en_gake_noko_destruct`]; the class state table
/// installs this copy on one of its records.
///
/// # Original
/// - Ghidra: `FUN_80a61120` at `0x80A61120` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61120_FUN_80a61120.c`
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
/// high - the body is identical to [`s_f_state_id_da_en_gake_noko_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_gake_noko_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Walks up to five `+0x30` child links while a vtable predicate returns zero.
///
/// Every step reads the child at `+0x30`, calls vtable slot `+0x0C` on it,
/// and stops when that predicate becomes non-zero. If five consecutive
/// children fail, the search recurses on the fifth child. This is the same
/// walker as [`s_f_state_virtual_id_da_en_fire_snake_super_id`], duplicated here for the `gesso` class.
///
/// # Original
/// - Ghidra: `FUN_80a61270` at `0x80A61270` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61270_FUN_80a61270.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_gake_noko_super_id(node: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80A6_1270u32), || s_f_state_virtual_id_da_en_gake_noko_super_id(AgOwnerChainNode::at(current as usize).owner() as usize))
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The body calls `strrchr` (`0x802E1C40`) on the supplied name and on the
/// object's own name obtained through vtable `+0x20`, then compares the two
/// suffixes with `strcmp` (`0x802E1AB4`). Same predicate as
/// [`s_f_state_id_da_en_gabon_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80a61350` at `0x80A61350` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61350_FUN_80a61350.c`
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
/// role is inferred from the `daEnGesso_c` callback cluster.
pub unsafe fn s_f_state_id_da_en_gake_noko_is_same_name(object: usize, state_name: usize) -> bool {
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

/// Returns the constant data word `0x80357BB4`.
///
/// Wave 21 left this twelve-byte producer untranslated. It is the same kind
/// of descriptor word as [`return_data_80377a04_80a61540`]: the class table installs the
/// returned constant in one of its records.
///
/// # Original
/// - Ghidra: `FUN_80a61180` at `0x80A61180` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61180_FUN_80a61180.c`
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
pub unsafe fn return_data_80357bb4_80a61180() -> u32 {
    0x8035_7BB4
}

// --- The 0x80A60000 bucket rows ---------------------------------------------

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a61410` at `0x80A61410` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61410_FUN_80a61410.c`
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
pub unsafe fn s_f_state_id_da_en_gake_noko_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a61440` at `0x80A61440` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a61440_FUN_80a61440.c`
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
pub unsafe fn s_f_state_id_da_en_gake_noko_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
