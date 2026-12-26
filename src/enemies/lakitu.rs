//! daEnJugem_c: the Lakitu cloud (jugem model, g3d/jugem.brres), a world-map cloud actor of 0x728 bytes.
//! It attaches to a player (da_en_jugem_initialize_state_cloud_move) and releases it (da_en_jugem_finalize_state_cloud_move); the chaser step is da_en_jugem_execute_state_cloud_move.
//! States named by the scan: EntryBlock, EntryJugem, Move, Escape, CloudWait, CloudMove.
//! Dive and rise steps are da_en_jugem_execute_state_entry_jugem and da_en_jugem_execute_state_entry_block; the model and animation are built in lakitu_load_jugem_model_and_clip_80a920d0.
//! Start reading at da_en_jugem_c_class_init (construction) and da_en_jugem_execute_state_cloud_move (per-frame chase).

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl80B2E304, Tbl80B2EB2C, Tbl80B2EB30};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaEnJugem};
use crate::game::layouts::{DActorMultiState, DEn, DaPlBase, FBase, JugemContactRec, JugemEvent, JugemGrid, JugemNode, JugemPlayerSlot, JugemRegion};

/// `daPlBase_c::setCloudOn( dActor_c* )`.
const DA_PL_BASE_SET_CLOUD_ON: usize = 0x8004_A6A0;
/// `daPlBase_c::cancelCloudOn( void )`.
const DA_PL_BASE_CANCEL_CLOUD_ON: usize = 0x8004_A790;
/// `daPlBase_c::getCloudPos( void )`.
const DA_PL_BASE_GET_CLOUD_POS: usize = 0x8004_A7B0;
/// `dAcPyKey_c::buttonUp( void ) const`.
const D_AC_PY_KEY_BUTTON_UP: usize = 0x8005_E4F0;
/// `dAcPyKey_c::buttonDown( void ) const`.
const D_AC_PY_KEY_BUTTON_DOWN: usize = 0x8005_E500;
/// `dAcPyKey_c::buttonLeft( void ) const`.
const D_AC_PY_KEY_BUTTON_LEFT: usize = 0x8005_E510;
/// `dAcPyKey_c::buttonRight( void ) const`.
const D_AC_PY_KEY_BUTTON_RIGHT: usize = 0x8005_E520;
/// `daPyMng_c::getYoshi( int )`.
const DA_PY_MNG_GET_YOSHI: usize = 0x8005_FA60;
/// `dBc_c::getFootAttr( void )`.
const D_BC_GET_FOOT_ATTR: usize = 0x8007_0720;
/// `dCdFile_c::getAreaDataP( unsigned char, sRangeDataF* )`.
const D_CD_FILE_GET_AREA_DATA_P: usize = 0x8008_E410;
/// `dGameCom::getDispCenterX( void )`.
const D_GAME_COM_GET_DISP_CENTER_X: usize = 0x800B_30C0;
/// `sLib::chase( short*, short, short )`.
const S_LIB_CHASE_8015F340: usize = 0x8015_F340;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_16: usize = DAT_80B2EAE8;
const F_2: usize = DAT_80B2EAF0;
const F_NEG_2: usize = DAT_80B2EAEC;
const F_1_25: usize = DAT_80B2EA7C;
const F_0_1: usize = DAT_80B2EB00;
const F_0: usize = DAT_80B2EAD0;
const STATE_MOVE: usize = STATE_80B73FB8;
const F_0_5: usize = DAT_80B2EB04;
const F_NEG_2_2: usize = DAT_80B2EAB4;
const F_2_2: usize = DAT_80B2EAB0;
const F_2048: usize = DAT_80B2EB0C;
const F_0_007813: usize = DAT_80B2EB10;
const F_0_07031: usize = DAT_80B2EB08;
const F_NEG_2048: usize = DAT_80B2EB14;
const F_0_02344: usize = DAT_80B2EB18;
const STATE_ESCAPE: usize = STATE_80B73FF8;
const F_0_01563: usize = DAT_80B2EB1C;
const F_0_0625: usize = DAT_80B2EB20;
const F_0_075: usize = DAT_80B2EB24;
const F_NEG_1_5: usize = DAT_80B2EB28;
const STATE_CLOUD_WAIT: usize = W156_STR_80B74038;
const F_1: usize = W156_F32_80B2EAE0;
const F_NEG_0_0625: usize = W156_F32_80B2EB40;
const F_NEG_0_375: usize = W156_F32_80B2EB44;
const F_NEG_0_125: usize = W156_F32_80B2EB34;
const F_1_625: usize = W156_F32_80B2EB38;
const F_NEG_2_375: usize = W156_F32_80B2EB3C;
const F_0_125: usize = W156_F32_80B2EB48;
const F_24: usize = DAT_80B2EAE4;
const F_0_2: usize = DAT_80B2EA78;
const STATE_CLOUD_MOVE: usize = W118_STATE_80B74078;
const STR_WM_MR_CLOUD_ON: usize = W135_STR_80B508E8;
const STR_WM_EN_MOVECLOUD: u32 = 0x80B5_08F8;


/// Recomputes the hover height from the level of the chosen player entry and records whether the
/// cloud sits above its Y. It clears the rise phase, and when no entry matches it requests the
/// cloud's own deletion.
///
/// # Original
/// - Ghidra: `FUN_80a92450` at `0x80A92450` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92450_FUN_80a92450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object; `+0x349` selects the player entry.
///
/// # Side effects
/// Writes `+0x6F8`, `+0x724`, `+0xEC`, `+0x718` and the yaw through
/// [`lakitu_aim_yaw_or_chase_step_80a923b0`]; may retire the actor.
///
/// # Safety
/// The player table, the resolved entry and the actor must be valid.
///
/// # Confidence
/// medium - the arithmetic is explicit, but the two `u16` entry fields are
/// named only by their position in the player entry array.
pub unsafe fn da_en_jugem_initialize_state_entry_block(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let player_index = platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as usize;
    let mut player = platform::read_u32(DAT_80429E98) as usize + player_index * 0x3B0;
    if JugemPlayerSlot::at(player).live() == 0 {
        player = 0;
    }

    let found = call3(
        D_CD_FILE_GET_AREA_DATA_P,
        player as u32,
        act.unk_349() as u32,
        0,
    ) as usize;
    if found == 0 {
        call1(F_BASE_DELETE_REQUEST, actor as u32);
        return;
    }

    let level = (fbase.params() >> 20) & 0xF;
    let mut height = ro_f32(F_16) * (level as f32 + 10.0);
    jugem.set_hover_height(height);

    height += -(platform::read_u16(found + 2) as f32) - (platform::read_u16(found + 6) as f32);
    jugem.set_hover_height(height);

    jugem.set_hover_above(if body.pos().y() < height { 0 } else { 1 });

    let mut pair = GuestLocal::new([0u32; 2]);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::in_frame(rel(0x80A9_2320u32), || lakitu_search_near_player_write_two_words_80a92320(
        actor,
        pair.as_mut_ptr() as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    platform::in_frame(rel(0x80A9_23B0u32), || lakitu_aim_yaw_or_chase_step_80a923b0(
        f32::from_bits(pair[0]) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    if jugem.hover_above() == 0 {
        body.speed().set_y(ro_f32(F_2));
    } else {
        body.speed().set_y(ro_f32(F_NEG_2));
    }
    jugem.set_rise_phase(0);
}

/// Rise step: while the rise phase is zero, the scale grows by 0.1 per frame up to 1.25 and the
/// phase then switches. Afterwards the cloud moves forward, aims at the player and, when it crosses
/// the hover height, snaps to that height and enters Move. The model animation is updated last.
///
/// # Original
/// - Ghidra: `FUN_80a925c0` at `0x80A925C0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a925c0_FUN_80a925c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object.
///
/// # Side effects
/// Advances the position and animation; may switch state.
///
/// # Safety
/// `actor`, the animation holder at `+0x548` and the contact actor must be
/// valid.
///
/// # Confidence
/// high - all branches and stores are explicit; the two untranslated
/// callees are kept by address.
pub unsafe fn da_en_jugem_execute_state_entry_block(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let body = DBaseActor::at(actor);
    let cap = ro_f32(F_1_25);
    if jugem.rise_phase() == 0 {
        let mut speed = body.scale().x() + ro_f32(F_0_1);
        body.scale().set_x(speed);
        if cap <= speed {
            body.scale().set_x(cap);
            jugem.set_rise_phase(1);
        }
        body.scale().set_y(body.scale().x());
        body.scale().set_z(body.scale().x());
        return;
    }

    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::in_frame(rel(0x80A9_2320u32), || lakitu_search_near_player_write_two_words_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let delta = call0_ret_f64(rel(FN_80A91D70));
    body.pos().set_x((body.pos().x() as f64 + delta) as f32);

    platform::in_frame(rel(0x80A9_23B0u32), || lakitu_aim_yaw_or_chase_step_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    let mut crossed = false;
    if jugem.hover_above() == 0 {
        if jugem.hover_height() < body.pos().y() {
            crossed = true;
        }
    } else if body.pos().y() < jugem.hover_height() {
        crossed = true;
    }

    if crossed {
        body.speed().set_y(ro_f32(F_0));
        body.pos().set_y(jugem.hover_height());
        switch_state(actor, rel(STATE_MOVE));
    }

    call1(rel(FN_80A91F40), actor as u32);
    let holder_vtable = jugem.model() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Starts a dive: clears the dive count, picks the facing from the stage midline, sets the fall
/// speed, the dive step and the acceleration, and plays a sound at the cloud's centre.
///
/// # Original
/// - Ghidra: `FUN_80a92710` at `0x80A92710` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92710_FUN_80a92710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object starting a dive.
///
/// # Side effects
/// Writes `+0x727`, `+0xF4`, `+0xE8`, `+0x11C`, `+0x700`, `+0xB4` and plays
/// sound `0x1B8` at the actor position.
///
/// # Safety
/// The reference object at `0x80429E00`, the sound manager at `0x80429D5C`
/// and the matrix scratch blocks must be valid.
///
/// # Confidence
/// high - every arithmetic step, the matrix helper and the sound id are
/// explicit.
pub unsafe fn da_en_jugem_initialize_state_entry_jugem(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let body = DBaseActor::at(actor);
    jugem.set_dive_count(0);

    let reference = platform::read_u32(DAT_80429E00) as usize;
    let mid_line =
        JugemRegion::at(reference).x_min() + JugemRegion::at(reference).x_span() * ro_f32(F_0_5);
    if body.pos().x() > mid_line {
        body.speed_target().set_x(ro_f32(F_NEG_2_2));
    } else {
        body.speed_target().set_x(ro_f32(F_2_2));
    }

    let height_step =
        (ro_f32(F_2048) + body.pos().z()) * ro_f32(F_0_007813);
    body.speed().set_x(-body.speed_target().x());
    body.set_accel(ro_f32(F_0_07031));
    jugem.set_dive_step(height_step);
    body.pos().set_z(ro_f32(F_NEG_2048));

    let mut matrix = GuestLocal::new([0u32; 7]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, matrix.as_mut_ptr() as u32, actor as u32);
    let mut point = GuestLocal::new([0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, matrix.as_ptr() as u32);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1B8,
        point.as_ptr() as u32,
        0,
    );
}

/// Dive step: advances the position and the dive count (up to three), turns the facing toward the
/// midline and eases the acceleration. It moves the cloud down by the dive step up to the dive
/// limit; when the count is three and the scale passes its cap, the cloud is set to the dive limit
/// and enters Move. The scale and animation are then updated.
///
/// # Original
/// - Ghidra: `FUN_80a92800` at `0x80A92800` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92800_FUN_80a92800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its dive step.
///
/// # Side effects
/// Writes the height, the facing, `+0x727`, `+0x11C`, the speed triplet and
/// the animation; may switch state.
///
/// # Safety
/// `actor` and the reference object must be valid.
///
/// # Confidence
/// high - the flow matches the export; the export's `GQR0`/`ldexpf` lines
/// are compiler paired-single artefacts, not code, and are omitted.
pub unsafe fn da_en_jugem_execute_state_entry_jugem(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let body = DBaseActor::at(actor);
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::in_frame(rel(0x80A9_2320u32), || lakitu_search_near_player_write_two_words_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let delta = call0_ret_f64(rel(FN_80A91D70));
    body.pos().set_x((body.pos().x() as f64 + delta) as f32);

    if body.speed().x() == body.speed_target().x() {
        let frame = jugem.dive_count();
        if frame < 3 {
            jugem.set_dive_count(frame + 1);
        }

        let reference = platform::read_u32(DAT_80429E00) as usize;
        let mid_line =
            JugemRegion::at(reference).x_min() + JugemRegion::at(reference).x_span() * ro_f32(F_0_5);
        if body.pos().x() > mid_line {
            body.speed_target().set_x(ro_f32(F_NEG_2_2));
        } else {
            body.speed_target().set_x(ro_f32(F_2_2));
        }

        let floor = ro_f32(F_0_02344);
        let mut step = body.accel() - floor;
        body.set_accel(step);
        if step < floor {
            body.set_accel(floor);
        }
    }

    platform::in_frame(rel(0x80A9_23B0u32), || lakitu_aim_yaw_or_chase_step_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    let per_frame = ro_f32(F_0_007813);
    let mut height = body.pos().z() + jugem.dive_step();
    body.pos().set_z(height);
    let mut speed = (body.scale().x() + per_frame) as f64;

    if jugem.dive_limit() <= height {
        body.pos().set_z(jugem.dive_limit());
    }

    let cap = ro_f32(F_1_25) as f64;
    if cap < speed {
        speed = cap;
        if jugem.dive_count() == 3 {
            body.pos().set_z(jugem.dive_limit());
            switch_state(actor, rel(STATE_MOVE));
            speed = cap;
        }
    }

    call1(rel(FN_80A91F40), actor as u32);
    body.scale().set_x(speed as f32);
    body.scale().set_y(speed as f32);
    body.scale().set_z(speed as f32);

    let holder_vtable = jugem.model() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Wait entry: finds a contact actor, reads its name byte, sets up the cloud's foot collision and
/// applies the facing for that variant. The acceleration is then reset to its wait value.
///
/// # Original
/// - Ghidra: `FUN_80a929b0` at `0x80A929B0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a929b0_FUN_80a929b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object entering its wait step.
///
/// # Side effects
/// Fills the transform holder `+0x1EC` and writes `+0x11C` and `+0xF4`.
///
/// # Safety
/// The contact actor and its vtable must be valid when one is returned.
///
/// # Confidence
/// high - the query, the name accessor and both stores are explicit.
pub unsafe fn da_en_jugem_initialize_state_move(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    let contact = platform::in_frame(rel(0x80A9_2320u32), || lakitu_search_near_player_write_two_words_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    if contact == 0 {
        return;
    }

    let name = call1(
        vmethod(contact, 0x60, 0x6C),
        contact as u32,
    ) as usize;
    let variant = platform::read_u8(name) as i8;

    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        rel(DAT_80B2EAA4) as u32,
        0,
        0,
    );
    platform::in_frame(rel(0x80A9_21F0u32), || lakitu_set_speed_target_x_by_side_80a921f0(actor, variant as i32));
    body.set_accel(ro_f32(F_0_02344));
}

/// Contact-follow step with an attack branch: advances the position and the foot check, re-aims
/// when the speed has settled, and either enters Escape (when the attack flag and the contact flag
/// are both set) or runs the reset check and the animation.
///
/// # Original
/// - Ghidra: `FUN_80a92a50` at `0x80A92A50` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92a50_FUN_80a92a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its follow step.
///
/// # Side effects
/// Advances position, aim, holder `+0x1EC` and animation; may switch state.
///
/// # Safety
/// The contact actor, `0x80A91D70` and `0x80A91F40` must be valid.
///
/// # Confidence
/// high - the three-way attack branch and every store are explicit.
pub unsafe fn da_en_jugem_execute_state_move(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    let contact = platform::in_frame(rel(0x80A9_2320u32), || lakitu_search_near_player_write_two_words_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    if contact == 0 {
        return;
    }

    let name = call1(
        vmethod(contact, 0x60, 0x6C),
        contact as u32,
    ) as usize;
    let variant = platform::read_u8(name) as i8 as i32;

    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    let delta = call0_ret_f64(rel(FN_80A91D70));
    body.pos().set_x((body.pos().x() as f64 + delta) as f32);
    call1(D_BC_CHECK_FOOT, act.bc().addr);

    if body.speed().x() == body.speed_target().x() {
        platform::in_frame(rel(0x80A9_21F0u32), || lakitu_set_speed_target_x_by_side_80a921f0(actor, variant));
    }

    platform::in_frame(rel(0x80A9_23B0u32), || lakitu_aim_yaw_or_chase_step_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    if jugem.unk_704() == 1 && en.unk_438() as i16 != 0 {
        switch_state(actor, rel(STATE_ESCAPE));
    } else if ((fbase.params() >> 4) & 1) == 0
        || en.unk_438() as i16 == 0
    {
        call1(rel(FN_80A91F40), actor as u32);
        let holder_vtable = jugem.model() as usize;
        call1(
            platform::read_u32(holder_vtable + 0x1C) as usize,
            (actor + 0x548) as u32,
        );
    } else {
        switch_state(actor, rel(STATE_ESCAPE));
    }
}

/// Contact-follow step without the attack branch: advances the position and the foot check, runs
/// the reset check and the animation. It never re-aims and never changes state.
///
/// # Original
/// - Ghidra: `FUN_80a92bc0` at `0x80A92BC0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92bc0_FUN_80a92bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its follow step.
///
/// # Side effects
/// Advances position, holder `+0x1EC` and animation.
///
/// # Safety
/// The contact actor, `0x80A91D70` and `0x80A91F40` must be valid.
///
/// # Confidence
/// high - the body is a strict subset of [`da_en_jugem_execute_state_move`].
pub unsafe fn da_en_jugem_execute_state_escape(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    let contact = platform::in_frame(rel(0x80A9_2320u32), || lakitu_search_near_player_write_two_words_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    if contact == 0 {
        return;
    }

    call1(
        vmethod(contact, 0x60, 0x6C),
        contact as u32,
    );

    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    let delta = call0_ret_f64(rel(FN_80A91D70));
    body.pos().set_x((body.pos().x() as f64 + delta) as f32);
    call1(D_BC_CHECK_FOOT, act.bc().addr);

    platform::in_frame(rel(0x80A9_23B0u32), || lakitu_aim_yaw_or_chase_step_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    call1(rel(FN_80A91F40), actor as u32);
    let holder_vtable = jugem.model() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Descent step: when the countdown has expired the actor is deleted. Otherwise it eases the scale
/// and the velocities toward rest, applies the drift while drift_on is set and the vertical speed
/// is zero, levels the yaw once the level timer is zero, and updates the animation.
///
/// # Original
/// - Ghidra: `FUN_80a92ca0` at `0x80A92CA0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92ca0_FUN_80a92ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its descent step.
///
/// # Side effects
/// Writes `+0xDC`/`+0xE0`/`+0xE4`, `+0xE8`, `+0xEC`, `+0xB0`, `+0x720` and
/// `+0x102`; may retire the actor.
///
/// # Safety
/// The event object at `0x80429D40` and the animation holder must be valid.
///
/// # Confidence
/// medium - every branch is explicit; `0x80A922C0` is printed without its
/// argument, which is forwarded here from `actor`.
pub unsafe fn da_en_jugem_execute_state_cloud_wait(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let body = DBaseActor::at(actor);
    if lakitu_tick_countdown_is_expired_80a922c0(actor) != 0 {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 0);
        return;
    }

    let cap = ro_f32(F_1_25);
    if body.scale().x() < cap {
        let mut speed = body.scale().x() + ro_f32(F_0_01563);
        if cap < speed {
            speed = cap;
        }
        body.scale().set_x(speed);
        body.scale().set_y(speed);
        body.scale().set_z(speed);
    }

    let zero = ro_f32(F_0) as f64;
    if zero != body.speed().x() as f64 {
        call3_f64_f64(
            S_LIB_CHASE,
            zero,
            ro_f32(F_0_0625) as f64,
            body.speed().addr,
        );
    }
    if zero != body.speed().y() as f64 {
        call3_f64_f64(
            S_LIB_CHASE,
            zero,
            ro_f32(F_0_0625) as f64,
            (actor + 0xEC) as u32,
        );
    }

    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    if ro_f32(F_0) == body.speed().y()
        && jugem.drift_on() != 0
    {
        let event = platform::read_u32(PLAYER_MANAGER) as usize;
        let drift = ro_f32(F_0_075);
        if JugemEvent::at(event).drift_flag() == 0 {
            body.pos().set_y(body.pos().y() + drift);
        } else {
            body.pos().set_y(body.pos().y() - drift);
        }
    }

    if jugem.level_timer() == 0 {
        let mut angle = GuestLocal::new((body.angle().y() as u16) as i16);
        call3(S_LIB_CHASE_ANGLE, ((angle.as_mut_ptr() as *mut i16)) as u32, 0, 0xC0);
        body.angle().set_y((*angle as u16) as i16);
    } else {
        let timer = jugem.level_timer() as i16;
        jugem.set_level_timer(timer.wrapping_sub(1) as u16);
    }

    let holder_vtable = jugem.model() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Attaches the cloud to a player: copies the player's position, angles and facing, sets the
/// vertical speed to -1.5 and sets drift_on to 1.
///
/// # Original
/// - Ghidra: `FUN_80a92e10` at `0x80A92E10` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92e10_FUN_80a92e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object being attached.
///
/// # Side effects
/// Copies nine words from the player and writes `+0xEC`/`+0x710`.
///
/// # Safety
/// The player lookup must return a live object; the export has no null test
/// before the copy.
///
/// # Confidence
/// high - the selector, the transform copy and both stores are explicit.
pub unsafe fn da_en_jugem_initialize_state_cloud_move(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let index = jugem.player_index() as i8 as i32;
    let player = if jugem.attach_mode() == 0 {
        call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize
    } else {
        call1(DA_PY_MNG_GET_YOSHI, index as u32) as usize
    };

    let mut position = GuestLocal::new([0u32; 3]);
    call2(
        DA_PL_BASE_GET_CLOUD_POS,
        position.as_mut_ptr() as u32,
        player as u32,
    );
    body.pos().set_x(f32::from_bits(position[0]));
    body.pos().set_y(f32::from_bits(position[1]));
    body.pos().set_z(f32::from_bits(position[2]));

    body.angle().set_x(((DBaseActor::at(player).angle().x() as u16)) as i16);
    body.angle().set_y(((DBaseActor::at(player).angle().y() as u16)) as i16);
    body.angle().set_z(((DBaseActor::at(player).angle().z() as u16)) as i16);
    act.set_facing(DActor::at(player).facing());

    body.speed().set_y(ro_f32(F_NEG_1_5));
    jugem.set_drift_on(1);
}

/// Detaches the cloud from its player: releases the player when one is found, then sets
/// player_index to 0xFF.
///
/// # Original
/// - Ghidra: `FUN_80a92ed0` at `0x80A92ED0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92ed0_FUN_80a92ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object being released.
///
/// # Side effects
/// Calls the player cleanup and writes `+0x726`.
///
/// # Safety
/// The player lookup may return `0`, which is tested.
///
/// # Confidence
/// high - the lookup, the guarded call and the sentinel store are explicit.
pub unsafe fn da_en_jugem_finalize_state_cloud_move(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let index = jugem.player_index() as i8 as i32;
    let player = if jugem.attach_mode() == 0 {
        call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize
    } else {
        call1(DA_PY_MNG_GET_YOSHI, index as u32) as usize
    };

    if player != 0 {
        call1(DA_PL_BASE_CANCEL_CLOUD_ON, player as u32);
    }
    jugem.set_player_index(0xFF);
}

/// Chaser step: resolves the linked player and returns after switching to the clip when the player
/// is gone or replaced. It then ramps the scale, snaps to the player's contact, selects the facing
/// and turn limits, steers the yaw toward the target and clamps the position into the region. The
/// animation is updated last.
///
/// # Original
/// - Ghidra: `FUN_80a92f40` at `0x80A92F40` (1172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92f40_FUN_80a92f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chaser; `+0x60` vtable, `+0xAC/B0/B4` position,
///   `+0xDC/E0/E4` scale, `+0xE8/EC` velocity pair, `+0xF4` turn step,
///   `+0x102` angle, `+0x114/118/11C` facing quartet, `+0x348` facing byte,
///   `+0x548` child object, `+0x70C` "attached" word and `+0x726` player index.
///
/// # Side effects
/// Writes the scale, velocity, facing quartet, angle and position fields, and
/// calls the animation/player helpers and the `+0x548` child's step.
///
/// # Safety
/// `this` and the resolved player must be live; the player manager pointers at
/// `0x80429E00`, `0x80429D40` and `0x80429DD0` must be initialised.
///
/// # Confidence
/// medium - all 293 instructions decode and every constant/offset is literal
/// (the export's `int` fields are the `f32` fields noted above); the four
/// `0x8005E4F0..0x8005E520` predicates and `0x80A922C0` are `main.dol`/module
/// helpers whose contracts are read from this body's use only.
pub unsafe fn da_en_jugem_execute_state_cloud_move(this: usize) {
    let jugem = DaEnJugem::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    // observed: `lwz r0,0x70C(r3)` / `cmpwi` / `bne` then `lbz r3,0x726` /
    // `extsb r3,r3` / `bl 0x8005F900` or `bl 0x8005FA60`.
    let player_index = (jugem.player_index() as i8 as i32) as u32;
    let player = if jugem.attach_mode() == 0 {
        call1(DA_PY_MNG_GET_PLAYER, player_index)
    } else {
        call1(DA_PY_MNG_GET_YOSHI, player_index)
    } as usize;

    if player == 0 {
        // observed: `lwz r12,0x60(r29)` / `lwz r12,0xD4(r12)` / `bctrl` with
        // r3 = this, r4 = 0x80B74038.
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let clip = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
        let _ = call2(clip, this as u32, rel(STATE_CLOUD_WAIT) as u32);
        return;
    }

    // observed: `bl 0x80A922C0` / `cmpwi r3,0` / `beq` continue, else
    // `bl 0x80064D10(this,0)` and return.
    if call1(rel(W156_FN_80A922C0), this as u32) != 0 {
        let _ = call2(D_ACTOR_DELETE_ACTOR, this as u32, 0);
        return;
    }

    // observed: `lwz r3,0x1008(r30)` / `lwz r0,0(r29)` / `cmp` / `beq`.
    if DaPlBase::at(player).unk_1008() != fbase.id() {
        let _ = call1(rel(W156_FN_80A91D10), this as u32);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let clip = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
        let _ = call2(clip, this as u32, rel(STATE_CLOUD_WAIT) as u32);
        return;
    }

    // observed: `lfs f2,0xDC` / `lfs f0,0x98(r31)` = 1.0 / `fcmpo` / `bge`;
    // inside, `fadds` with 0.015625, `fcmpo` against 1.25 and a conditional
    // `fmr` clamp, then three `stfs`.
    if body.scale().x() < ro_f32(F_1) {
        let mut scale = body.scale().x() + ro_f32(F_0_01563);
        if scale > ro_f32(F_1_25) {
            scale = ro_f32(F_1_25);
        }
        body.scale().set_x(scale);
        body.scale().set_y(scale);
        body.scale().set_z(scale);
    }

    // observed: `bl 0x80070CB0` / `cmpwi` / `beq`; then `lfs f1,0xEC` /
    // `fcmpo f1,0.0` / `bge`.
    if call1(D_BC_IS_FOOT, DActor::at(player).bc().addr) != 0
        && body.speed().y() < ro_f32(F_0)
    {
        body.speed().set_y(ro_f32(F_0));
        // observed: `bl 0x80070720` / `rlwinm r0,r3,0,16,31` / `cmpli 3`.
        if (call1(D_BC_GET_FOOT_ATTR, DActor::at(player).bc().addr) as u16) == 3 {
            // observed: `lfs f0,0xB0(r30)` / `fctiwz` / `rlwinm r0,r0,0,0,27`
            // / `xoris 0x8000` / `lfd` / `fsubs` / `stfs f0,0xB0(r29)`.
            // `fctiwz` gives 0x80000000 for NaN; the `as` cast would give 0.
            let y = DBaseActor::at(player).pos().y();
            let truncated = if y.is_nan() { i32::MIN } else { y as i32 } & !0xF;
            body.pos().set_y(truncated as f32);
        } else {
            // observed: `addi r3,r1,0x2C` / `mr r4,r30` / `bl 0x8004A7B0` /
            // `lfs f0,0x30(r1)` / `stfs f0,0xB0(r29)`.
            let mut position = GuestLocal::new([0u32; 3]);
            let _ = call2(DA_PL_BASE_GET_CLOUD_POS, position.as_mut_ptr() as u32, player as u32);
            body.pos().set_y(f32::from_bits(position[1]));
        }
    }

    // observed: `lwz r0,0x10D4(r30)` / `rlwinm r0,r0,0,25,26` / `beq`;
    // `stfs 0.0,0xE8` then `0x8004A7B0(&v,p)` and `v[0] -> +0xAC`.
    let contact = DaPlBase::at(player).flags_10d4();
    if contact & 0x60 != 0 {
        body.speed().set_x(ro_f32(F_0));
        let mut position = GuestLocal::new([0u32; 3]);
        let _ = call2(DA_PL_BASE_GET_CLOUD_POS, position.as_mut_ptr() as u32, player as u32);
        body.pos().set_x(f32::from_bits(position[0]));
    }
    // observed: a fresh `lwz 0x10D4` / `rlwinm 0,30,30` / `beq`; `stfs 0.0,0xEC`
    // and `v[1] -> +0xB0`.
    let contact_y = DaPlBase::at(player).flags_10d4();
    if contact_y & 0x02 != 0 {
        body.speed().set_y(ro_f32(F_0));
        let mut position = GuestLocal::new([0u32; 3]);
        let _ = call2(DA_PL_BASE_GET_CLOUD_POS, position.as_mut_ptr() as u32, player as u32);
        body.pos().set_y(f32::from_bits(position[1]));
    }

    // observed: `lhz r0,0xEA8(r30)` / `cmpwi` / `beq` to the neutral quartet.
    if platform::read_u16(player + 0xEA8) == 0 {
        body.set_accel(ro_f32(F_0_0625));
        body.set_gravity(ro_f32(F_NEG_0_0625));
        body.speed_target().set_x(ro_f32(F_0));
        body.set_fall_speed_limit(ro_f32(F_NEG_0_375));
    } else {
        // observed: `bl 0x8005E4F0` -> -0.125 / 1.625; else `bl 0x8005E500`
        // -> -0.125 / -2.375; else -0.0625 / -0.375.
        if call1(D_AC_PY_KEY_BUTTON_UP, (player + 0xEA4) as u32) != 0 {
            body.set_gravity(ro_f32(F_NEG_0_125));
            body.set_fall_speed_limit(ro_f32(F_1_625));
        } else if call1(D_AC_PY_KEY_BUTTON_DOWN, (player + 0xEA4) as u32) != 0 {
            body.set_gravity(ro_f32(F_NEG_0_125));
            body.set_fall_speed_limit(ro_f32(F_NEG_2_375));
        } else {
            body.set_gravity(ro_f32(F_NEG_0_0625));
            body.set_fall_speed_limit(ro_f32(F_NEG_0_375));
        }
        // observed: `bl 0x8005E510` -> `+0x348 = 1`, 0.125 / -2.0; else
        // `bl 0x8005E520` -> `+0x348 = 0`, 0.125 / 2.0; else 0.0625 / 0.0.
        if call1(D_AC_PY_KEY_BUTTON_LEFT, (player + 0xEA4) as u32) != 0 {
            act.set_facing(1);
            body.set_accel(ro_f32(F_0_125));
            body.speed_target().set_x(ro_f32(F_NEG_2));
        } else if call1(D_AC_PY_KEY_BUTTON_RIGHT, (player + 0xEA4) as u32) != 0 {
            act.set_facing(0);
            body.set_accel(ro_f32(F_0_125));
            body.speed_target().set_x(ro_f32(F_2));
        } else {
            body.set_accel(ro_f32(F_0_0625));
            body.speed_target().set_x(ro_f32(F_0));
        }
    }

    // observed: `lwz r0,0x70C` / `cmpwi` / `bne`; the free arm indexes
    // 0x80B2EB2C by `+0x348` and passes 0x200, the attached arm indexes
    // 0x80B2EB30 by `+0x348` (or the player's `+0x1540`) and passes 0x400/0x800.
    if jugem.attach_mode() == 0 {
        let side = act.facing() as usize;
        let target = Tbl80B2EB2C::at(rel(W156_TABLE_80B2EB2C)).arr_0(side) as i16;
        let _ = call3(S_LIB_CHASE_8015F340, (this + 0x102) as u32, target as i32 as u32, 0x200);
    } else {
        let mut side = act.facing() as usize;
        let mut limit = 0x400;
        if call2(DA_PL_BASE_IS_STATUS, player as u32, 0xB0) != 0 {
            side = platform::read_u8(player + 0x1540) as usize;
            limit = 0x800;
        }
        let target = Tbl80B2EB30::at(rel(W156_TABLE_80B2EB30)).arr_0(side) as i16;
        let _ = call3(S_LIB_CHASE_8015F340, (this + 0x102) as u32, target as i32 as u32, limit);
    }

    let _ = call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    let _ = call1(D_BASE_ACTOR_CALC_FALL_SPEED, this as u32);
    let _ = call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    // observed: `lwz r3,-0x6200(r3=0x80430000)` = 0x80429E00 / `lfs f2,0x38(r3)`
    // / `fcmpo f2,x` / `ble` to the upper-bound arm.
    let region = platform::read_u32(W155_PTR_80429E00) as usize;
    let lower = JugemRegion::at(region).x_min();
    if lower > body.pos().x() {
        body.pos().set_x(lower);
        if body.speed().x() < ro_f32(F_0) {
            body.speed().set_x(ro_f32(F_0));
        }
    } else {
        // observed: `lfs f1,0x40(r3)` / `fadds f2,f2,f1` / `fcmpo f2,x` / `bge`.
        let upper = lower + JugemRegion::at(region).x_span();
        if upper < body.pos().x() {
            body.pos().set_x(upper);
            if body.speed().x() > ro_f32(F_0) {
                body.speed().set_x(ro_f32(F_0));
            }
        }
    }

    // observed: `lwz r3,0x10D4` / `rlwinm 0,12,12` / `bne` then
    // `rlwinm 0,11,11` / `beq` - i.e. the 0x80000 or 0x100000 flag.
    let pushed = DaPlBase::at(player).flags_10d4();
    if pushed & 0x0018_0000 != 0 {
        body.speed().set_x(ro_f32(F_0));
        let mut position = GuestLocal::new([0u32; 3]);
        let _ = call2(DA_PL_BASE_GET_CLOUD_POS, position.as_mut_ptr() as u32, player as u32);
        body.pos().set_x(f32::from_bits(position[0]));
    }

    // observed: `lwz r3,-0x62C0(r3)` = 0x80429D40 / `lfs f2,0x44(r3)` /
    // `fcmpo f2,0.0` / `ble`; `fcmpo x,f2` / `ble`.
    let limit = read_f32(platform::read_u32(W156_PTR_80429D40) as usize + 0x44);
    if ro_f32(F_0) < limit && limit < body.pos().x() {
        body.pos().set_x(limit);
        if body.speed().x() > ro_f32(F_0) {
            body.speed().set_x(ro_f32(F_0));
        }
    }

    // observed: `lfs f2,0xA0(r31)` = 16.0 / `lfs f1,0x3C(r3)` / `fadds` /
    // `fneg f1,f1` / `fcmpo` / `bge`; then the 0x80429DD0 `+0x90038` floor.
    let ceiling = JugemRegion::at(region).y_limit();
    if -ceiling < ro_f32(F_16) + body.pos().y() {
        let rising = body.speed().y() > ro_f32(F_0);
        let floor = read_f32(platform::read_u32(W155_PTR_80429DD0) as usize + 0x90038);
        body.pos().set_y(-floor - ro_f32(F_16));
        if rising {
            body.speed().set_y(ro_f32(F_0));
        }
    }

    // observed: `lwz r12,0x548(r29)` / `addi r3,r29,0x548` /
    // `lwz r12,0x1C(r12)` / `bctrl`.
    let child = jugem.model() as usize;
    let step = platform::read_u32(child + 0x1C) as usize;
    let _ = call1(step, (this + 0x548) as u32);
}


/// Allocates and constructs the cloud actor, installs its vtable and builds its heap, model,
/// animation and effect holders. It clears the reset fields and returns the new actor, or zero when
/// the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a91640` at `0x80A91640` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91640_FUN_80a91640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x728` bytes and runs the embedded constructors.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the size, vtable and every store are explicit; the class label is
/// inferred from the adjacent strings.
pub unsafe fn da_en_jugem_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x728) as usize;
    let jugem = DaEnJugem::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(VT_80B50938) as u32);
        call1(D_HEAP_ALLOCATOR_CT, jugem.heap_addr());
        platform::write_u32(jugem.res_file_addr() as usize, 0);
        call1(MDL_CT, (actor + 0x548) as u32);
        call1(FANM_CT, jugem.anim_addr());
        platform::write_u32(jugem.anim_addr() as usize, rel(DAT_80B330E0) as u32);
        call1(EFFECT_CT, (actor + 0x5C0) as u32);
        jugem.set_emit(0x8032_9958);
        jugem.set_unk_6d4(0);
        jugem.set_unk_6d8(0);
        jugem.set_unk_6dc(0);
        jugem.set_unk_6dd(0);
        jugem.set_unk_6e0(0);
        jugem.set_unk_6e4(0);
    }
    actor
}

/// Per-frame hook: when bit 4 of the flags is set, it finds the base named by base_id and sets that
/// base's visibility word to 0xFF when the enemy flag is zero, otherwise to zero. It always returns
/// 1.
///
/// # Original
/// - Ghidra: `FUN_80a91b40` at `0x80A91B40` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91b40_FUN_80a91b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x728`-byte world-map cloud actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One object lookup and one `u16` store in the resolved child.
///
/// # Safety
/// The child must be live when the lookup succeeds.
///
/// # Confidence
/// high - the flag mask, lookup, two-way store and return are explicit.
pub unsafe fn da_en_jugem_do_delete(actor: usize) -> u32 {
    let jugem = DaEnJugem::at(actor);
    let en = DEn::at(actor);
    let fbase = FBase::at(actor);
    if (fbase.params() >> 4) & 1 != 0 {
        let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, jugem.base_id()) as usize;
        if child != 0 {
            let value = if en.unk_438() == 0 {
                0xFF
            } else {
                0
            };
            platform::write_u16(child + 0x500, value);
        }
    }
    1
}

/// Event forwarder: passes the event's target to the cloud state switch with mode 0, and does
/// nothing when the target is null.
///
/// # Original
/// - Ghidra: `FUN_80a91ea0` at `0x80A91EA0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91ea0_FUN_80a91ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - actor.
/// * `_param_2` - unused second event word.
/// * `param_3` - event record whose `+0x4` word is the target.
///
/// # Side effects
/// Calls the untranslated `0x80A91DA0` state helper.
///
/// # Safety
/// `param_3` must be a readable event record.
///
/// # Confidence
/// high - the null guard and the forward are explicit; the callee body is
/// outside this run and is called by address.
pub unsafe fn da_en_jugem_normal_vs_pl_hit_check(param_1: u32, _param_2: u32, param_3: usize) {
    let target = JugemContactRec::at(param_3).target();
    if target == 0 {
        return;
    }
    // unknown: 0x80A91DA0 is not translated in this pass.
    call3(rel(0x80A9_1DA0), param_1, target, 0);
}

/// Event forwarder: passes the event's target to the cloud state switch with mode 1, and does
/// nothing when the target is null.
///
/// # Original
/// - Ghidra: `FUN_80a91ec0` at `0x80A91EC0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91ec0_FUN_80a91ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - actor.
/// * `_param_2` - unused second event word.
/// * `param_3` - event record whose `+0x4` word is the target.
///
/// # Side effects
/// Calls the untranslated `0x80A91DA0` state helper.
///
/// # Safety
/// `param_3` must be a readable event record.
///
/// # Confidence
/// high - the null guard and the forward are explicit.
pub unsafe fn da_en_jugem_normal_vs_yoshi_hit_check(param_1: u32, _param_2: u32, param_3: usize) {
    let target = JugemContactRec::at(param_3).target();
    if target == 0 {
        return;
    }
    // unknown: 0x80A91DA0 is not translated in this pass.
    call3(rel(0x80A9_1DA0), param_1, target, 1);
}

/// Resets the cloud for a new state: configures and links its contact node, clears the three idle
/// speeds and switches to CloudWait.
///
/// # Original
/// - Ghidra: `FUN_80a92050` at `0x80A92050` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92050_FUN_80a92050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - world-map cloud actor.
///
/// # Side effects
/// Fills and links one list node, clears three speed words, switches state.
///
/// # Safety
/// The node, the descriptor and the class vtable must be valid.
///
/// # Confidence
/// high - both node calls, the descriptor and all stores are explicit.
pub unsafe fn lakitu_reset_to_cloud_wait_80a92050(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call3(
        D_CC_SET,
        act.cc().addr,
        actor as u32,
        rel(DAT_80B2EA80) as u32,
    );
    call1(D_CC_ENTRY, act.cc().addr);

    let zero = ro_u32(F_0);
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
    switch_state(actor, rel(STATE_CLOUD_WAIT));
}

/// Builds the jugem model and the cloud_wait animation: creates the heap, loads g3d/jugem.brres,
/// binds the jugem model and the cloud_wait clip, applies the blend and finishes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a920d0` at `0x80A920D0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a920d0_FUN_80a920d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - world-map cloud actor whose model is being created.
///
/// # Side effects
/// Allocates/loads model assets and initialises four holders.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, ids, stores and helper calls are explicit.
pub unsafe fn lakitu_load_jugem_model_and_clip_80a920d0(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        jugem.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_80B50918) as u32,
        rel(STR_80B50908) as u32,
    );
    platform::write_u32(jugem.res_file_addr() as usize, resource);

    let model = call2(RES_FILE_GET_RES_MDL, jugem.res_file_addr(), rel(STR_80B50920) as u32);
    let mut model_slot = GuestLocal::new([model, 0, 0, 0]);
    call6(
        MDL_CREATE,
        (actor + 0x548) as u32,
        model_slot.as_mut_ptr() as u32,
        jugem.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (actor + 0x548) as u32);

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, jugem.res_file_addr(), rel(STR_80B50928) as u32);
    let pair = GuestLocal::new([model, clip]);
    let clip_slot = GuestLocal::new([clip]);
    call5(
        ANM_CHR_CREATE,
        jugem.anim_addr(),
        pair.as_ptr() as u32,
        clip_slot.as_ptr() as u32,
        jugem.heap_addr(),
        0,
    );

    let clip_ids = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        jugem.anim_addr(),
        (actor + 0x548) as u32,
        clip_ids.as_ptr() as u32,
        0,
    );

    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        (actor + 0x548) as u32,
        jugem.anim_addr(),
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, jugem.heap_addr());
}

/// Sets the facing word from the player's X and the cloud's X relative to the stage midline,
/// choosing +2.0 or -2.0 from the table.
///
/// # Original
/// - Ghidra: `FUN_80a921f0` at `0x80A921F0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a921f0_FUN_80a921f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object; `+0xAC` is its X.
/// * `player_index` - signed player index (the export passes a `char`).
///
/// # Side effects
/// Writes the `+0xF4` word.
///
/// # Safety
/// The player returned by `0x8005F900` must exist; the export has no null
/// test.
///
/// # Confidence
/// high - every comparison, both tables and the store are explicit.
pub unsafe fn lakitu_set_speed_target_x_by_side_80a921f0(actor: usize, player_index: i32) {
    let body = DBaseActor::at(actor);
    let player = call1(DA_PY_MNG_GET_PLAYER, player_index as i8 as i32 as u32) as usize;
    let reference = call0_ret_f64(D_GAME_COM_GET_DISP_CENTER_X);
    let margin = ro_f32(F_24) as f64;
    let player_x = DBaseActor::at(player).pos().x();
    let actor_x = body.pos().x();

    let side: u32 = if player_x <= (reference - margin) as f32 {
        (actor_x > (reference + margin) as f32) as u32
    } else if player_x >= (reference + margin) as f32 {
        (actor_x > (reference - margin) as f32) as u32
    } else {
        (actor_x as f64 > reference) as u32
    };

    body.speed_target().set_x(f32::from_bits(Tbl80B2E304::at(rel(F_2_2)).arr_0(side as usize)));
}

/// Counts down the countdown and advances tick_flags on each call, mirrors one flag bit to a base
/// field, and returns 1 once the countdown has expired.
///
/// # Original
/// - Ghidra: `FUN_80a922c0` at `0x80A922C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a922c0_FUN_80a922c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object holding the countdown and flags.
///
/// # Returns
/// `1` when the countdown has expired, `0` otherwise.
///
/// # Side effects
/// Writes `+0x708`, `+0x124` and `+0x722`.
///
/// # Safety
/// `actor` must be a live carrier object.
///
/// # Confidence
/// high - the two branches and all three stores are explicit.
pub unsafe fn lakitu_tick_countdown_is_expired_80a922c0(actor: usize) -> u32 {
    let jugem = DaEnJugem::at(actor);
    let body = DBaseActor::at(actor);
    let countdown = jugem.countdown() - 1;
    jugem.set_countdown(countdown);

    if countdown < 0x5A {
        let flags = jugem.tick_flags() as i16;
        if (flags & 2) == 0 {
            body.set_draw_enabled(false);
        } else {
            body.set_draw_enabled(true);
        }
        jugem.set_tick_flags(flags.wrapping_add(1) as u16);
        // observed: the export re-reads `+0x708` for the expiry test.
        if jugem.countdown() < 1 {
            return 1;
        }
    }
    0
}

/// Finds the nearest contact actor, returns it, and writes its two proximity values to the caller's
/// outputs (zeros when there is no contact).
///
/// # Original
/// - Ghidra: `FUN_80a92320` at `0x80A92320` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92320_FUN_80a92320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object whose position is queried.
/// * `first_out` - address of the first output word, or `0`.
/// * `second_out` - address of the second output word, or `0`.
///
/// # Returns
/// The contact actor, or `0`. The export declares `void`, but all three call
/// sites in this pass dereference the result through the class vtable at
/// `+0x60`, so the register is part of the contract (`// inferred:`).
///
/// # Side effects
/// Writes the two output words when they are non-null.
///
/// # Safety
/// `actor` must be live; `first_out`/`second_out` must be writable or `0`.
///
/// # Confidence
/// medium - the flow is explicit; the return value is recovered from the
/// caller shape, not from the callee signature.
pub unsafe fn lakitu_search_near_player_write_two_words_80a92320(actor: usize, first_out: usize, second_out: usize) -> usize {
    let mut scratch = GuestLocal::new([0u32; 2]);
    let contact = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;

    if contact == 0 {
        let zero = ro_u32(F_0);
        if first_out != 0 {
            platform::write_u32(first_out, zero);
        }
        if second_out != 0 {
            platform::write_u32(second_out, zero);
        }
    } else {
        if first_out != 0 {
            platform::write_u32(first_out, scratch[0]);
        }
        if second_out != 0 {
            platform::write_u32(second_out, scratch[1]);
        }
    }
    contact
}

/// Aims the yaw: when the two reference constants are equal it aims at the angle given by the two
/// proximity values; otherwise it turns the yaw by a fixed step whose sign follows the horizontal
/// speed.
///
/// # Original
/// - Ghidra: `FUN_80a923b0` at `0x80A923B0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a923b0_FUN_80a923b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - first proximity word (already widened to `f64`).
/// * `second` - second proximity word (already widened to `f64`).
/// * `actor` - carrier object; `+0x102` is the yaw.
///
/// # Side effects
/// Writes `+0x102`.
///
/// # Safety
/// `actor` must be live. `0x8015F2E0`/`0x8015F4F0` are called by address.
///
/// # Confidence
/// high - the compare, both branches and the two angle helpers are explicit;
/// only the meaning of the two words is unknown.
pub unsafe fn lakitu_aim_yaw_or_chase_step_80a923b0(first: f64, second: f64, actor: usize) {
    if ro_f32(F_0_2) == ro_f32(F_0) {
        let angle = call2_f64_f64(C_M_ATAN2S, first, -second);
        call4(
            FN_8015F2E0,
            (actor + 0x102) as u32,
            angle as i32 as u32,
            0x10,
            0x200,
        );
    } else {
        let delta: i32 = if DBaseActor::at(actor).speed().x() < ro_f32(F_0) {
            0x4000
        } else {
            -0x4000
        };
        let mut angle = GuestLocal::new(DBaseActor::at(actor).angle().y());
        call3(S_LIB_CHASE_ANGLE, ((angle.as_mut_ptr() as *mut i16)) as u32, delta as u32, 0x100);
        DBaseActor::at(actor).angle().set_y((*angle) as i16);
    }
}

/// Arms a list node: when the node is not null it clears the node's first flag and, for a positive
/// count, runs the second registration step. It returns the node.
///
/// # Original
/// - Ghidra: `FUN_80a93990` at `0x80A93990` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93990_FUN_80a93990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - both calls and the `count > 0` test are explicit.
pub unsafe fn s_f_state_virtual_id_da_en_jugem_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if 0 < count {
            call1(DL, node as u32);
        }
    }
    node
}

/// Rebuilds the cloud's transform from its position and angles (halving the pitch in CloudMove when
/// mode is 1), copies the scale and the matrix into the model, and stores the translation of node 0
/// as node0_pos.
///
/// # Original
/// - Ghidra: `FUN_80a91bb0` at `0x80A91BB0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91bb0_FUN_80a91bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: world-map cloud actor; angles `+0x100..+0x104`, matrix `+0x7C`.
///
/// # Side effects
/// Rewrites `+0x7C`, the `+0x548` holder and `+0x6EC..+0x6F4`.
///
/// # Safety
/// `actor` and the `+0x394` sub-object must be live and the holder valid.
///
/// # Confidence
/// medium - every call, angle store and matrix index is literal; the
/// `+0x70C == 1` pitch rule and the `+0x394` state test are inferred from the
/// neighbouring contact helpers.
pub unsafe fn lakitu_rebuild_cloud_transform_80a91bb0(actor: usize) {
    let jugem = DaEnJugem::at(actor);
    let en = DEn::at(actor);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ];
    let yaw = (body.angle().x() as u16);
    let mut pitch = body.angle().y();
    let roll = (body.angle().z() as u16);

    if state_has_name(controller_state(multi.state_mgr_addr() as usize), rel(STATE_CLOUD_MOVE)) != 0
        && jugem.attach_mode() == 1
    {
        pitch >>= 1;
    }

    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    // 0x8016EDD0/ECB0/EEF0 each take the matrix and one halfword.
    let mut value = GuestLocal::new([pitch as u16]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        value.as_mut_ptr() as u32,
    );
    let mut value = GuestLocal::new([yaw]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        value.as_mut_ptr() as u32,
    );
    let mut value = GuestLocal::new([roll]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        value.as_mut_ptr() as u32,
    );

    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        (actor + 0x548) as u32,
        body.matrix_addr(),
    );
    let mut vector = GuestLocal::new([
        en.boyo_scale().x().to_bits(),
        en.boyo_scale().y().to_bits(),
        en.boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        (actor + 0x548) as u32,
        vector.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, (actor + 0x548) as u32, 0);

    let mut matrix = GuestLocal::new([0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (actor + 0x548) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    jugem.node0_pos().set_x(f32::from_bits(matrix[3]));
    jugem.node0_pos().set_y(f32::from_bits(matrix[7]));
    jugem.node0_pos().set_z(f32::from_bits(matrix[11]));
}

/// Returns the region's x_min minus the grid's scroll_x as a horizontal step; the callers add it to
/// the cloud's X each frame.
///
/// # Original
/// - Ghidra: `FUN_80a91d70` at `0x80A91D70` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91d70_FUN_80a91d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `(reference[+0x38] - grid[+0x8FEA8]) as f64`.
///
/// # Side effects
/// None; two global reads.
///
/// # Safety
/// Both global pointers must reference live objects.
///
/// # Confidence
/// high - the two pointer dereferences and the subtraction are explicit.
///
/// `+0x8FEA8` is the screen's left edge that `dBg_c` saved before it last
/// moved the screen, so the difference is how far the screen went sideways.
pub unsafe fn lakitu_get_region_x_min_minus_grid_8fea8_80a91d70() -> f64 {
    let reference = platform::read_u32(DAT_80429E00) as usize;
    let grid = platform::read_u32(DAT_80429DD0) as usize;
    (JugemRegion::at(reference).x_min() - JugemGrid::at(grid).unk_8fea8()) as f64
}

/// Handles a contact event on the cloud. While the controller is in CloudWait it clears the
/// target's class word, runs the contact test and, on success, latches the class byte and the mode,
/// plays the cloud-on effect and switches to CloudMove. It returns 1 whenever the controller was in
/// CloudWait.
///
/// # Original
/// - Ghidra: `FUN_80a91da0` at `0x80A91DA0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91da0_FUN_80a91da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: cloud actor whose state machine is being gated.
/// - `target`: contacting actor.
/// - `mode`: value stored at `+0x70C`.
///
/// # Returns
/// `1` when the state matched (whether or not the contact was accepted),
/// `0` otherwise.
///
/// # Side effects
/// May clear one `+0x504` word, write `+0x726`/`+0x70C`, call
/// [`lakitu_spawn_cloud_on_effect_80a91d10`] and switch state.
///
/// # Safety
/// `target + 0x60` must hold a class vtable; `actor` must be writable.
///
/// # Confidence
/// medium - the flow and the class-byte indexing are literal; `0x8004A6A0`'s
/// role is inferred from the latch it guards.
pub unsafe fn lakitu_try_cloud_on_if_cloud_wait_80a91da0(actor: usize, target: usize, mode: u32) -> u32 {
    let jugem = DaEnJugem::at(actor);
    let multi = DActorMultiState::at(actor);
    if state_has_name(controller_state(multi.state_mgr_addr() as usize), rel(STATE_CLOUD_WAIT)) == 0 {
        return 0;
    }

    let name = call1(vmethod(target, 0x60, 0x6C), target as u32) as usize;
    // observed 0x80A91E28 `extsb r31,r31` + 0x80A91E2C `rlwinm r0,r31,1,0,30`: the
    // class byte indexes the halfword array signed.
    let class = platform::read_u8(name) as i8 as isize;
    platform::write_u16((actor as isize + class * 2 + 0x504) as usize, 0);

    if call2(DA_PL_BASE_SET_CLOUD_ON, target as u32, actor as u32) != 0 {
        jugem.set_player_index(class as u8);
        jugem.set_attach_mode(mode);
        // observed: 0x80A91D10 spawns `Wm_mr_cloud_on` at `actor + 0x6EC`.
        call1(rel(W118_FN_80A91D10), actor as u32);
        switch_state(actor, rel(STATE_CLOUD_MOVE));
    }
    1
}

/// Reset check: calls the reset (lakitu_reset_to_cloud_wait_80a92050) when the cloud has no connected child, or when a
/// child is in one of two states or has its hold word set.
///
/// # Original
/// - Ghidra: `FUN_80a91f40` at `0x80A91F40` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91f40_FUN_80a91f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the receiver is the incoming
///   `r3` (`mr r26,r3`).
///
/// # Arguments
/// - `actor`: the cloud actor, passed in `r3`.
///
/// # Side effects
/// May rewrite the actor's state, node and three speed words through
/// [`lakitu_reset_to_cloud_wait_80a92050`].
///
/// # Safety
/// The list entries must be live actors with a `+0x394` controller.
///
/// # Confidence
/// medium - the loop, both name tests and the `+0x814` test are literal.
pub unsafe fn lakitu_reset_if_no_child_or_blocked_80a91f40(actor: usize) {
    let mut any = false;
    let mut blocked = false;

    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
    if node != 0 {
        any = true;
        loop {
            if state_has_name(controller_state(node + 0x394), rel(W118_STATE_80B74174)) != 0 {
                blocked = true;
            } else if state_has_name(controller_state(node + 0x394), rel(STATE_80B74134)) != 0
                || JugemNode::at(node).hold() != 0
            {
                blocked = true;
            }
            node = call1(W118_FN_801625D0, node as u32) as usize;
            if node == 0 {
                break;
            }
        }
    }

    if !any || blocked {
        platform::in_frame(rel(0x80A9_2050u32), || lakitu_reset_to_cloud_wait_80a92050(actor));
    }
}

/// Trampoline: calls the +0x18 entry of the state object passed first, using the second argument as
/// the receiver.
///
/// # Original
/// - Ghidra: `FUN_80a93ab0` at `0x80A93AB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93ab0_FUN_80a93ab0.c`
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
pub unsafe fn s_f_state_id_da_en_jugem_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Trampoline: calls the +0x24 entry of the state object passed first, using the second argument as
/// the receiver.
///
/// # Original
/// - Ghidra: `FUN_80a93ae0` at `0x80A93AE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93ae0_FUN_80a93ae0.c`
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
pub unsafe fn s_f_state_id_da_en_jugem_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Spawns the Wm_mr_cloud_on effect at node0_pos.
///
/// # Original
/// - Ghidra: `FUN_80a91d10` at `0x80A91D10` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91d10_FUN_80a91d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x6EC` is the node/position handed to the effect spawner.
///
/// # Side effects
/// Calls `0x8016C890(0x80B508E8, 0, this + 0x6EC, 0, 0)` and returns through the
/// callee's tail.
///
/// # Safety
/// The actor and the effect system must be live.
///
/// # Confidence
/// high - the name literal, the four zero/immediate arguments and the `+0x6EC`
/// displacement are literal. Ghidra stopped at the out-of-REL tail `b`, which is
/// why the export is `halt_baddata`; the stream itself is intact.
pub unsafe fn lakitu_spawn_cloud_on_effect_80a91d10(this: usize) {
    let jugem = DaEnJugem::at(this);
    // observed: tail `b 0x8016C890`; `r3` is the address of the name string.
    let _ = call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_MR_CLOUD_ON) as u32,
        0,
        jugem.node0_pos().addr,
        0,
        0,
    );
}

// --- 130c.1 `0x80A91D30` `Wm_en_movecloud` tail emit ------------------------

/// Emits the Wm_en_movecloud render item once the countdown is 90 or more, by calling the holder's
/// emit slot with the cloud's position and scale.
///
/// # Original
/// - Ghidra: `FUN_80a91d30` at `0x80A91D30` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91d30_FUN_80a91d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the cloud actor; `+0x708` counter, `+0x5C0` holder, `+0xAC`
///   position and `+0xDC` scale.
///
/// # Side effects
/// One virtual emit call; no writes.
///
/// # Safety
/// `this` and the holder's vtable must be live.
///
/// # Confidence
/// high - the two basic blocks and the `0x4E800420` tail branch are literal;
/// Ghidra's "could not recover jumptable" warning is the tail `bcctr`.
pub unsafe fn lakitu_emit_movecloud_if_countdown_80a91d30(this: usize) {
    let jugem = DaEnJugem::at(this);
    let body = DBaseActor::at(this);
    if jugem.countdown() < 0x5A {
        return;
    }
    let vtable = jugem.emit() as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (this + 0x5C0) as u32,
        rel(STR_WM_EN_MOVECLOUD),
        0,
        body.pos().addr,
        0,
        body.scale().addr,
    );
}

// --- 137c.4 `0x80A933E0` `block_cloud` splash request, factory id `0x54` ----

/// Creates a block_cloud splash object at the given position, packing the two small kind fields
/// into the creation word.
///
/// # Original
/// - Ghidra: `FUN_80a933e0` at `0x80A933E0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a933e0_FUN_80a933e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the position the factory reads; the caller passes `&position[0]`.
/// - `field_a`: value packed into resource bits 20-23 (`kind & 0xF` at the
///   only call site).
/// - `field_b`: value packed into resource bits 16-19 (`kind >> 4 & 0xF`).
///
/// # Returns
/// The spawned object returned by `0x80064610` in `r3`.
///
/// # Side effects
/// Tail-branches to the five-argument factory `0x80064610(id, resource, out,
/// 0, 0)`, which allocates and registers one object.
///
/// # Safety
/// `out` must point at three readable `f32` words and the factory must be
/// callable.
///
/// # Confidence
/// high - nine literal instructions, and the packed-word layout is confirmed by
/// the existing caller's argument construction.
pub unsafe fn forward_to_d_actor_construct_80a933e0(out: usize, field_a: u32, field_b: u32) -> usize {
    // observed: `rlwinm r4,r4,20,0,11` and `rlwinm r0,r5,16,0,15`.
    let packed = (field_a.wrapping_shl(20) & 0xFFF0_0000) | (field_b.wrapping_shl(16) & 0xFFFF_0000);
    // observed: `li r3,0x54` / `or r5,r6,r6` / `li r6,0` / `li r7,0`.
    call5(D_ACTOR_CONSTRUCT, 0x54, packed, out as u32, 0, 0) as usize
}
