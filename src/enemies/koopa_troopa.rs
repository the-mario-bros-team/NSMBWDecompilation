//! Koopa Troopa actor, class daEnNoko_c (model g3d/nokonokoA.brres, with a shell variant).
//! Spawn: da_en_noko_c_class_init allocates and constructs the actor; da_en_noko_create_80acf950 is the spawn initializer (variant from the spawn word); koopa_troopa_load_model_and_anms_80acfc20 binds the model and animations.
//! Controller states (names in the shared state table): Walk 0x80B763B0, Turn 0x80B763F0, WindTurn 0x80B76430, BgmDance 0x80B764B0, BgmDanceEd 0x80B764F0. Entry states without names: BlockAppear and SpitOut_Ready.
//! Per-frame code: walk da_en_noko_execute_state_walk, turn da_en_noko_execute_state_turn, wind turn da_en_noko_execute_state_wind_turn, BGM dance da_en_noko_execute_state_bgm_dance, BGM dance end da_en_noko_execute_state_bgm_dance_ed; draw hook da_en_noko_draw_80ad0070.
//! Start reading at da_en_noko_initialize_state_walk (walk entry), then da_en_noko_execute_state_walk (walk step).
//! Field names are in koopa_troopa.layout; offsets below 0x524 belong to the base classes.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl8042BB18, Tbl8042BB20, Tbl8042C1A0, Tbl80B30818, Tbl80B3081C, Tbl80B30850, Tbl80B5B0F8};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DEn};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnNoko};
use crate::game::layouts::{DActorMultiState, FBase};

/// `daEnShell_c::createShell( const char*, const char*, const char*, const char*, float )`.
const DA_EN_SHELL_CREATE_SHELL: usize = 0x8003_81B0;
/// `daEnShell_c::calcShellMdl( void )`.
const DA_EN_SHELL_CALC_SHELL_MDL: usize = 0x8003_8360;
/// `daEnShell_c::drawShell( void )`.
const DA_EN_SHELL_DRAW_SHELL: usize = 0x8003_87D0;
/// `daEnShell_c::setSlideThrowSpeed( dActor_c* )`.
const DA_EN_SHELL_SET_SLIDE_THROW_SPEED: usize = 0x8003_A240;
/// `dActor_c::clrComboCnt( void )`.
const D_ACTOR_CLR_COMBO_CNT: usize = 0x8006_5CB0;
/// `dAudio::isBgmAccentSign( unsigned char )`.
const D_AUDIO_IS_BGM_ACCENT_SIGN: usize = 0x8006_A200;
/// `dBc_c::getFootAttr( void )`.
const D_BC_GET_FOOT_ATTR: usize = 0x8007_0720;
/// `dBc_c::getUnitKind( float, float, unsigned char )`.
const D_BC_GET_UNIT_KIND: usize = 0x8007_0BF0;
/// `dBc_c::checkGround( const mVec3_c*, float*, unsigned char, unsigned char, signed char )`.
const D_BC_CHECK_GROUND: usize = 0x8007_57B0;
/// `dCc_c::set( dActor_c*, sCcDatNewF*, unsigned char )`.
const D_CC_SET_8008C440: usize = 0x8008_C440;
/// `dEn_c::preExecute( void )`.
const D_EN_PRE_EXECUTE: usize = 0x8009_5240;
/// `dEn_c::EnBgCheck( void )`.
const D_EN_EN_BG_CHECK: usize = 0x8009_6E60;
/// `DoStuffAndMarkDead`.
const DO_STUFF_AND_MARK_DEAD: usize = 0x8009_7170;
/// `fManager_c::searchBaseByProfName( unsigned short, const fBase_c* )`.
const F_MANAGER_SEARCH_BASE_BY_PROF_NAME: usize = 0x8016_2D50;
/// `m3d::anmTexPat_c::setPlayMode( m3d::playMode_e, long )`.
const ANM_TEX_PAT_SET_PLAY_MODE: usize = 0x8016_6F40;
/// `m3d::fanm_c::setFrame( float )`.
const FANM_SET_FRAME: usize = 0x8016_8FE0;
/// `mMtx_c::ZXYrotM( mAng, mAng, mAng )`.
const M_MTX_ZX_YROT_M: usize = 0x8016_EF50;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_TURN: usize = DAT_80B763F0;
const STATE_WALK: usize = DAT_80B763B0;
const STATE_WIND_TURN: usize = DAT_80B76430;
const F_1: usize = DAT_80B30820;
const F_0_5: usize = DAT_80B30810;
const F_0: usize = DAT_80B30824;
const F_0_475: usize = DAT_80B30890;
const F_8: usize = DAT_80B30828;
const F_0_25: usize = DAT_80B30894;
const F_3: usize = DAT_80B30898;
const STATE_BGM_DANCE_ED: usize = DAT_80B764F0;
const F_4: usize = DAT_80B3086C;
const F_5500: usize = DAT_80B30848;
const F_NEG_2500: usize = DAT_80B3084C;
const STATE_BGM_DANCE: usize = DAT_80B764B0;
const F_NEG_2: usize = DAT_80B30860;
const F_2: usize = DAT_80B30868;
const F_2_5: usize = DAT_80B30878;
const F_5: usize = DAT_80B30880;
const STR_NOKONOKO_A: u32 = W134_STR_NOKONOKO_A;
const STR_G3D_NOKONOKO_A_BRRES: u32 = W134_STR_G3D_NOKONOKO_A;
const STR_NOKONOKO_SHELL: u32 = W134_STR_NOKONOKO_SHELL;
const STR_TNOKONOKO_SHELL: u32 = W134_STR_TNOKONOKO_SHELL;
const F_16: usize = W134_DAT_80B3082C;
const F_28: usize = W134_DAT_80B30830;
const F_32: usize = W134_DAT_80B30834;
const F_0_2: usize = W134_DAT_80B307E8;
const F_8_2: usize = W134_DAT_80B307EC;
const F_9: usize = W134_DAT_80B307F0;
const F_8_3: usize = W134_DAT_80B307F4;
const STR_WALK_A: u32 = W134_STR_WALK_A;


/// Enters the walk state once the controller reports the expected state names. It binds the walk
/// animation, sets the gravity, acceleration and speed values for the facing direction, and sets
/// `mode_flag`.
///
/// # Original
/// - Ghidra: `FUN_80ad10a0` at `0x80AD10A0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad10a0_FUN_80ad10a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds `walkA`, writes `+0x77C`, `+0x114`, `+0x11C`, `+0xF4..+0xFC`,
/// `+0x620`, `+0x624`, `+0x628`, `+0x62C`, `+0xE8` and `+0x8C8`.
///
/// # Safety
/// The controller list and both holder objects must be valid.
///
/// # Confidence
/// high - the four compares and every store are literal.
pub unsafe fn da_en_noko_initialize_state_walk(this: usize) {
    let koopa = DaEnNoko::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if object_has_name(
        controller_slot(multi.state_mgr_addr() as usize, 0x2C),
        rel(STATE_TURN),
        0x18,
    ) != 0
        && object_has_name(
            controller_slot(multi.state_mgr_addr() as usize, 0x2C),
            rel(STATE_WALK),
            0x18,
        ) != 0
        && object_has_name(
            controller_slot(multi.state_mgr_addr() as usize, 0x2C),
            rel(STATE_WIND_TURN),
            0x18,
        ) != 0
        && object_has_name(
            controller_slot(multi.state_mgr_addr() as usize, 0x2C),
            STATE_80353B24,
            0x18,
        ) != 0
    {
        platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(
            ro_f32(F_1) as f64,
            this,
            rel(STR_WALK_A) as u32,
            0,
        ));
    }

    let direction = act.facing() as usize;
    let forward = platform::read_u32(rel(F_0_5) + direction * 4);
    let turn = platform::read_u32(rel(DAT_80B30884));
    let clamp = platform::read_u32(rel(DAT_80B30888));
    let speed = platform::read_u32(rel(DAT_80B3088C));
    let zero = ro_u32(F_0);

    koopa.set_mode_flag(1);
    body.set_gravity(f32::from_bits(turn));
    body.set_accel(f32::from_bits(clamp));
    body.speed_target().set_x(f32::from_bits(forward));
    body.speed_target().set_y(f32::from_bits(speed));
    body.speed_target().set_z(f32::from_bits(zero));
    koopa.set_unk_620(1);
    koopa.set_unk_624(0xFFFF_C000);
    koopa.set_unk_628(0x4000);
    koopa.set_unk_62c(0);
    body.speed().set_x(f32::from_bits(forward));
    koopa.set_unk_8c8(0);
}

/// Per-frame walk. It steps the model, sets the forward speed from the distance to the target, and
/// when the target is far either switches to the wind-turn state or stops. It then runs the ground
/// checks, falls back to the turn state at an edge, and switches to the turn state when the side
/// collision mask trips.
///
/// # Original
/// - Ghidra: `FUN_80ad1240` at `0x80AD1240` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1240_FUN_80ad1240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0xF4`, `+0xEC`, `+0x44C`; may change state twice.
///
/// # Safety
/// The holder, controller and ground probe objects must be valid.
///
/// # Confidence
/// medium - the float math is literal; the `0x8042C1A0` sign table is the
/// documented per-side `{+1, -1}` pair, and the `0x43300000` sequence is the
/// standard signed-int to `double` conversion.
pub unsafe fn da_en_noko_execute_state_walk(this: usize) {
    let koopa = DaEnNoko::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(koopa.model_addr() as usize, 0, 0x1C),
        koopa.model_addr(),
    );

    let distance = platform::in_frame(rel(0x80AD_0E00u32), || koopa_troopa_read_f32_of_profile_121_80ad0e00(this));
    let direction = act.facing() as usize;
    if !(distance.abs() > ro_f32(F_0_475)) {
        body.speed_target().set_x(f32::from_bits(platform::read_u32(rel(F_0_5) + direction * 4)));
    } else {
        // observed: signed-byte to double, biased by 2^52 (0x80B30840).
        let sign = Tbl8042C1A0::at(DAT_8042C1A0).arr_0(direction) as i8 as i32 as u32;
        let biased = f64::from_bits(
            (0x4330_0000u64 << 32) | ((sign ^ 0x8000_0000) as u64),
        ) - read_f64(rel(DAT_80B30840));
        let scaled = ((biased as f32) as f64 * distance as f64) as f32;
        if ro_f32(F_0) <= scaled {
            switch_state(this, rel(STATE_WIND_TURN));
            return;
        }
        body.speed_target().set_x(ro_f32(F_0));
    }

    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    let was_grounded = call1(D_BC_IS_FOOT, act.bc().addr);
    call1(D_EN_EN_BG_CHECK, this as u32);
    let grounded = call1(D_BC_IS_FOOT, act.bc().addr);

    if grounded == 0 {
        if was_grounded != 0
            && !en.in_water()
            && body.speed().y() <= ro_f32(F_0)
        {
            let raised = en.unk_44c().x() + act.unk_310().x();
            en.unk_44c().set_x(raised);
        }
    } else {
        body.speed().set_y(ro_f32(F_0));
        if koopa.variant() == 1 && platform::in_frame(rel(0x80AD_0F20u32), || koopa_troopa_is_ground_ahead_in_y_window_80ad0f20(this)) == 0 {
            switch_state(this, rel(STATE_TURN));
            return;
        }
    }

    let mask = 0x15u32.checked_shl(act.facing() as u32 & 63).unwrap_or(0);
    if (act.bc().unk_88() & mask) != 0 {
        switch_state(this, rel(STATE_TURN));
    }
}

/// Restarts the alternate animation `alt_anm` at its first frame and resets two base motion values.
///
/// # Original
/// - Ghidra: `FUN_80ad1490` at `0x80AD1490` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1490_FUN_80ad1490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Calls `0x80168FE0` on `+0x588`, writes 0.0 to `+0x164` and the constant at
/// `0x80B30828` to `+0x16C`.
///
/// # Safety
/// The holder at `+0x588` must be live.
///
/// # Confidence
/// high - the single call and the three stores are literal.
pub unsafe fn da_en_noko_finalize_state_wakeup(this: usize) {
    let koopa = DaEnNoko::at(this);
    let act = DActor::at(this);
    call2_f64(
        FANM_SET_FRAME,
        ro_f32(F_0) as f64,
        koopa.alt_anm_addr(),
    );
    act.cc().set_unk_1c(ro_f32(F_0));
    act.cc().set_unk_24(ro_f32(F_8));
}

/// Per-frame turn. It steps the model, runs the base motion and ground checks, and returns to the
/// walk state when the controller's contact check succeeds.
///
/// # Original
/// - Ghidra: `FUN_80ad16a0` at `0x80AD16A0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad16a0_FUN_80ad16a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Runs five engine steps and may change state.
///
/// # Safety
/// The holder, probe and class vtable must be valid.
///
/// # Confidence
/// high - the call sequence, the flag test and the state word are literal.
pub unsafe fn da_en_noko_execute_state_turn(this: usize) {
    let koopa = DaEnNoko::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(koopa.model_addr() as usize, 0, 0x1C),
        koopa.model_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let flags = call1(D_EN_EN_BG_CHECK, this as u32);
    if (flags & 1) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_1) as f64,
        this as u32,
        body.pos().addr,
    );

    let contact = call1(vmethod(this, 0x60, 0x2E4), this as u32);
    if contact != 0 {
        switch_state(this, rel(STATE_WALK));
    }
}

/// Per-frame wind turn. It runs the base motion and switches to the turn state once the target is
/// closer than a fixed distance.
///
/// # Original
/// - Ghidra: `FUN_80ad17a0` at `0x80AD17A0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad17a0_FUN_80ad17a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Runs the base steps and may change to `0x80B763F0`.
///
/// # Safety
/// The holder and class vtable must be valid.
///
/// # Confidence
/// high - the compare and the state word are literal.
pub unsafe fn da_en_noko_execute_state_wind_turn(this: usize) {
    let koopa = DaEnNoko::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(koopa.model_addr() as usize, 0, 0x1C),
        koopa.model_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let flags = call1(D_EN_EN_BG_CHECK, this as u32);
    if (flags & 1) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    call1(vmethod(this, 0x60, 0x2E4), this as u32);

    if platform::in_frame(rel(0x80AD_0E00u32), || koopa_troopa_read_f32_of_profile_121_80ad0e00(this)).abs() < ro_f32(F_0_25) {
        switch_state(this, rel(STATE_TURN));
    }
}

/// Prepares the block-appear phase. It binds the walk animation, sets the countdown timer to 40 and
/// releases the collision block.
///
/// # Original
/// - Ghidra: `FUN_80ad1860` at `0x80AD1860` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1860_FUN_80ad1860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds `walkA`, writes `+0x500` and resets the block at `+0x148`.
///
/// # Safety
/// The holder pair and the `+0x148` block must be valid.
///
/// # Confidence
/// high - the clip name, the constant and the reset call are literal.
pub unsafe fn da_en_noko_initialize_state_block_appear(this: usize) {
    let en = DEn::at(this);
    let act = DActor::at(this);
    platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(
        ro_f32(F_1) as f64,
        this,
        rel(STR_WALK_A) as u32,
        0,
    ));
    en.set_timer_0(0x28);
    call1(D_CC_RELEASE, act.cc().addr);
}

/// Spit-out ready state. When a source object is set, it attaches to that object, copies a byte the
/// source reports into the owner-player field, and enters the spit-out state. Without a source it
/// clears the reference.
///
/// # Original
/// - Ghidra: `FUN_80ad1920` at `0x80AD1920` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1920_FUN_80ad1920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; source pointer at `+0x368`.
///
/// # Side effects
/// May run the cleanup, attach the source, copy one byte and change state.
///
/// # Safety
/// The source object and its class vtable must be valid.
///
/// # Confidence
/// medium - the resolve-by-pointer call `0x80162D00` is modelled with the one
/// argument its call site prints, although another caller in the file uses it
/// with none.
pub unsafe fn da_en_noko_execute_state_spit_out_ready(this: usize) {
    let act = DActor::at(this);
    if act.unk_368() != 0 {
        let source = call1(
            F_MANAGER_SEARCH_BASE_BY_ID,
            act.unk_368(),
        ) as usize;
        if source == 0 {
            call1(F_BASE_DELETE_REQUEST, this as u32);
        } else {
            call2(DA_EN_SHELL_SET_SLIDE_THROW_SPEED, this as u32, source as u32);
            let byte = call1(
                vmethod(source, 0x60, 0x6C),
                source as u32,
            ) as usize;
            act.set_owner_player((platform::read_u8(byte)) as i8);
            switch_state(this, STATE_80353A64);
        }
    }
}

/// Starts the BGM dance. It binds the walk clip selected by `clip_index`, zeroes the forward speed,
/// sets `turn_steps` to 3 and computes `turn_step` from the facing magnitude.
///
/// # Original
/// - Ghidra: `FUN_80ad19c0` at `0x80AD19C0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad19c0_FUN_80ad19c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds one clip, writes `+0xE8`, `+0x8CC` and `+0x8D0`.
///
/// # Safety
/// The holder pair must be valid and `+0x8D4` in range.
///
/// # Confidence
/// high - the table read, the countdown and the two stores are literal.
pub unsafe fn da_en_noko_initialize_state_bgm_dance(this: usize) {
    let koopa = DaEnNoko::at(this);
    let body = DBaseActor::at(this);
    let index = koopa.clip_index() as usize;
    platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(
        ro_f32(F_3) as f64,
        this,
        Tbl80B5B0F8::at(rel(PTR_BGM_WALK_A)).arr_0(index),
        1,
    ));
    body.speed().set_x(ro_f32(F_0));
    koopa.set_turn_steps(3 as i32);

    let magnitude = call1(
        ABS,
        body.angle().y() as i32 as u32,
    ) as i32;
    let divisor = koopa.turn_steps();
    koopa.set_turn_step((magnitude / divisor) as i16);
}

/// BGM dance step. It steps the model, counts `turn_steps` down while chasing the facing angle by
/// `turn_step`, and enters the BGM dance end state when the `anm` animation reports it has stopped.
///
/// # Original
/// - Ghidra: `FUN_80ad1a50` at `0x80AD1A50` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1a50_FUN_80ad1a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x102`, `+0x8CC`; may change state.
///
/// # Safety
/// The holder and the angle step `0x8015F4F0` must be valid.
///
/// # Confidence
/// high - the countdown and both angle writes are literal.
pub unsafe fn da_en_noko_execute_state_bgm_dance(this: usize) {
    let koopa = DaEnNoko::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(koopa.model_addr() as usize, 0, 0x1C),
        koopa.model_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let flags = call1(D_EN_EN_BG_CHECK, this as u32);
    if (flags & 1) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    if koopa.turn_steps() < 1 {
        body.angle().set_y(0);
    } else {
        koopa.set_turn_steps(koopa.turn_steps() - 1);
        call3(
            S_LIB_CHASE_ANGLE,
            (this + 0x102) as u32,
            0,
            koopa.turn_step() as i32 as u32,
        );
    }

    if call1(FANM_IS_STOP, koopa.anm_addr()) != 0 {
        switch_state(this, rel(STATE_BGM_DANCE_ED));
    }
}

/// Starts the BGM dance ending. It binds the walk clip, zeroes the forward speed, sets `turn_steps`
/// to 4 and computes `turn_step` from the target facing angle.
///
/// # Original
/// - Ghidra: `FUN_80ad1b20` at `0x80AD1B20` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1b20_FUN_80ad1b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds `walkA`, writes `+0xE8`, `+0x8CC` and `+0x8D0`.
///
/// # Safety
/// The holder pair must be valid.
///
/// # Confidence
/// high - every table read and store is literal.
pub unsafe fn da_en_noko_initialize_state_bgm_dance_ed(this: usize) {
    let koopa = DaEnNoko::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::in_frame(rel(0x80AD_0E40u32), || koopa_troopa_set_main_anm_clip_80ad0e40(
        ro_f32(F_4) as f64,
        this,
        rel(STR_WALK_A) as u32,
        1,
    ));
    body.speed().set_x(ro_f32(F_0));

    let direction = act.facing() as usize;
    let target = Tbl80B3081C::at(rel(DAT_80B3081C)).arr_0_i16x2(direction);
    koopa.set_turn_steps(4 as i32);

    let magnitude = call1(ABS, target as i32 as u32) as i32;
    let divisor = koopa.turn_steps();
    koopa.set_turn_step((magnitude / divisor) as i16);
}

/// BGM dance ending step. It steps the model and moves the facing angle toward its target by
/// `turn_step` while `turn_steps` runs. At the end it snaps to the target and enters the walk
/// state.
///
/// # Original
/// - Ghidra: `FUN_80ad1bb0` at `0x80AD1BB0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1bb0_FUN_80ad1bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x102`, `+0x8CC`; may change state.
///
/// # Safety
/// The holder and `0x8015F4F0` must be valid.
///
/// # Confidence
/// high - the decrement, the angle step and the final snap are literal.
pub unsafe fn da_en_noko_execute_state_bgm_dance_ed(this: usize) {
    let koopa = DaEnNoko::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(koopa.model_addr() as usize, 0, 0x1C),
        koopa.model_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let flags = call1(D_EN_EN_BG_CHECK, this as u32);
    if (flags & 1) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    if koopa.turn_steps() > 0 {
        let remaining = koopa.turn_steps() - 1;
        koopa.set_turn_steps(remaining);

        let direction = act.facing() as usize;
        let target = Tbl80B3081C::at(rel(DAT_80B3081C)).arr_0_i16x2(direction);
        call3(
            S_LIB_CHASE_ANGLE,
            (this + 0x102) as u32,
            target as i32 as u32,
            koopa.turn_step() as i32 as u32,
        );

        if remaining < 1 {
            body.angle().set_y((target as u16) as i16);
            switch_state(this, rel(STATE_WALK));
        }
    }
}


/// Draw hook. It draws the shell model when `mode_flag` is clear or the controller is in the shell
/// state, then steps the model holder.
///
/// # Original
/// - Ghidra: `FUN_80ad0070` at `0x80AD0070` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0070_FUN_80ad0070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; state flag at `+0x77C`, holder at `+0x7FC`.
///
/// # Returns
/// The word returned by `0x800387D0` on the retire paths, otherwise 1.
///
/// # Side effects
/// Calls `0x800387D0`, releases the animation holder and may change state.
///
/// # Safety
/// The controller, state and holder vtables must be valid.
///
/// # Confidence
/// high - both branches, every offset and the two vtable slots are literal.
pub unsafe fn da_en_noko_draw_80ad0070(this: usize) -> u32 {
    let koopa = DaEnNoko::at(this);
    let multi = DActorMultiState::at(this);
    if koopa.mode_flag() == 0 {
        // observed: r3 still holds `this` at this call site though Ghidra
        // prints no arguments.
        return call1(DA_EN_SHELL_DRAW_SHELL, this as u32);
    }

    let state = controller_slot(multi.state_mgr_addr() as usize, 0x28);
    if object_has_name(state, STATE_80353AA4, 0x14) != 0 {
        call1(DA_EN_SHELL_DRAW_SHELL, this as u32);
    }

    let holder = koopa.model_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);
    1
}

/// Returns 1 when the actor stands on a ground type with code 3 and the flag bit set, using the
/// foot probe and two ground queries.
///
/// # Original
/// - Ghidra: `FUN_80ad01b0` at `0x80AD01B0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad01b0_FUN_80ad01b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; probe at `+0x1EC`, direction byte at `+0x38F`.
///
/// # Returns
/// 1 when the ground word is quicksand-flagged and the ground code is 3.
///
/// # Side effects
/// Calls the probe, position query and two ground queries.
///
/// # Safety
/// The probe object and the two query helpers must be valid.
///
/// # Confidence
/// high - the mask, the code compare and the early return are literal.
pub unsafe fn koopa_troopa_is_ground_flag_kind3_80ad01b0(this: usize) -> u32 {
    let act = DActor::at(this);
    let hit = call1(D_BC_IS_FOOT, act.bc().addr);
    if hit != 0 {
        let mut position = GuestLocal::new([0f32; 2]);
        call2(
            D_BASE_ACTOR_GET_CENTER_POS,
            position.as_mut_ptr() as u32,
            this as u32,
        );
        let direction = act.layer() as u32;
        let ground = call3_f64_f64(
            D_BC_GET_UNIT_TYPE,
            position[0] as f64,
            position[1] as f64,
            direction,
        );
        let height = call3_f64_f64(
            D_BC_GET_UNIT_KIND,
            position[0] as f64,
            position[1] as f64,
            direction,
        );
        if (ground & 0x8000) != 0 && ((height >> 16) & 0xFF) == 3 {
            return 1;
        }
    }
    0
}

/// Spawns the Wm_en_quicksand effect at the actor position through the effect owner `effect`.
///
/// # Original
/// - Ghidra: `FUN_80ad0240` at `0x80AD0240` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0240_FUN_80ad0240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; effect owner at `+0x8D8`.
///
/// # Side effects
/// Reads the actor position and spawns one `Wm_en_quicksand` effect.
///
/// # Safety
/// The effect owner vtable and the position query must be valid.
///
/// # Confidence
/// high - the block layout, the string and the slot are literal.
pub unsafe fn koopa_troopa_spawn_quicksand_effect_80ad0240(this: usize) {
    let koopa = DaEnNoko::at(this);
    let mut position = GuestLocal::new([0f32; 2]);
    call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        position.as_mut_ptr() as u32,
        this as u32,
    );
    let effect = GuestLocal::new([
        position[0],
        position[1],
        ro_f32(F_5500),
    ]);
    let owner = koopa.effect_addr() as usize;
    call6(
        vmethod(owner, 0, 0xA0),
        owner as u32,
        rel(STR_WM_QUICKSAND) as u32,
        0,
        effect.as_ptr() as u32,
        0,
        0,
    );
}

/// Rebuilds the model matrix. It refreshes the shell model, reads the position from the base class,
/// builds the rotation from the rotation words, and applies the model position, scale and calc
/// step.
///
/// # Original
/// - Ghidra: `FUN_80ad0440` at `0x80AD0440` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0440_FUN_80ad0440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; matrix `+0x7C`, rotation `+0x100`.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and updates the holder at `+0x7FC`.
///
/// # Safety
/// `this` must be a live actor and the matrix helpers callable.
///
/// # Confidence
/// medium - every call and offset is literal; the roles of `0x8016EF50` and
/// `0x80038360` follow their call shape only.
pub unsafe fn koopa_troopa_rebuild_model_matrix_80ad0440(this: usize) {
    let koopa = DaEnNoko::at(this);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    // unknown: engine begin/reset call; no parameters are printed.
    call1(DA_EN_SHELL_CALC_SHELL_MDL, this as u32);

    let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        platform::read_u32(vtable + vslot::DA_EN_NOKO_GET_POS) as usize,
        position.as_mut_ptr() as u32,
        this as u32,
    );

    let rotation = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    // observed: position + rotation -> matrix input.
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    call4(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        ((rotation.as_ptr().add(0) as *const u16)) as u32,
        ((rotation.as_ptr().add(1) as *const u16)) as u32,
        ((rotation.as_ptr().add(2) as *const u16)) as u32,
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, koopa.model_addr(), body.matrix_addr());

    // observed: the three words are copied in ascending offset order.
    let offset = GuestLocal::new([
        en.boyo_scale().x().to_bits(),
        en.boyo_scale().y().to_bits(),
        en.boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        koopa.model_addr(),
        offset.as_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, koopa.model_addr(), 0);
}

/// Turns the actor toward the other object's side. When the side changes and the actor is active,
/// it stores the new side, sets the facing angle, negates `side_angle` and calls the class turn
/// hook.
///
/// # Original
/// - Ghidra: `FUN_80ad0690` at `0x80AD0690` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0690_FUN_80ad0690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
/// * `other` - object whose X position selects the side.
///
/// # Returns
/// 1 when the actor turned, 0 when it was already facing that way or idle.
///
/// # Side effects
/// Writes `+0x348`, `+0x102` and negates the halfword at `+0x8A8`.
///
/// # Safety
/// Both objects must be live; the class vtable must expose `+0x30C`.
///
/// # Confidence
/// medium - the stores are literal; `0x80064A30`'s exact direction encoding is
/// inferred from its use as a table index.
pub unsafe fn koopa_troopa_try_face_toward_other_80ad0690(this: usize, other: usize) -> u32 {
    let koopa = DaEnNoko::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x()) as f64,
        (body.pos().x() + body.center_offset().x()) as f64,
    ) as u8;

    if act.facing() == side
        || (koopa.mode_flag() & 0xFF) == 0
    {
        return 0;
    }

    act.set_facing(side);
    body.angle().set_y((Tbl80B3081C::at(rel(DAT_80B3081C)).arr_0(side as usize)) as i16);
    let flipped = koopa.side_angle().wrapping_neg();
    koopa.set_side_angle(flipped as i16);
    call1(vmethod(this + DActor::OFFSET_VPTR, 0, 0x30C), this as u32);
    1
}

/// Installs the collision box and sensor blocks for the actor and registers them with the collision
/// binder.
///
/// # Original
/// - Ghidra: `FUN_80ad0740` at `0x80AD0740` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0740_FUN_80ad0740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes eleven words and calls the collision binder `0x8006D090`.
///
/// # Safety
/// The probe at `+0x1EC` must be a live collision object.
///
/// # Confidence
/// high - every constant and the single call are literal.
pub unsafe fn koopa_troopa_init_collision_blocks_80ad0740(this: usize) {
    let koopa = DaEnNoko::at(this);
    let act = DActor::at(this);
    koopa.set_unk_614(0);
    koopa.set_unk_618(0);
    koopa.set_unk_61c(0xC000);
    koopa.set_unk_630(1);
    koopa.set_unk_634(0x6000);
    koopa.set_unk_638(0x9000);
    koopa.set_unk_63c(0x6000);
    koopa.set_unk_620(1);
    koopa.set_unk_624(0xFFFF_C000);
    koopa.set_unk_628(0x4000);
    koopa.set_unk_62c(0);

    call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
}

/// Reverses direction. In the turn state it switches to the walk state; otherwise it negates the
/// forward speed.
///
/// # Original
/// - Ghidra: `FUN_80ad07d0` at `0x80AD07D0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad07d0_FUN_80ad07d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Either changes state or writes the negated speed at `+0xE8`.
///
/// # Safety
/// The controller/state vtable must be valid.
///
/// # Confidence
/// high - the compare, the state word and the negation are literal.
pub unsafe fn koopa_troopa_switch_turn_to_walk_else_negate_speed_x_80ad07d0(this: usize) {
    let multi = DActorMultiState::at(this);
    let body = DBaseActor::at(this);
    let state = controller_slot(multi.state_mgr_addr() as usize, 0x28);
    if object_has_name(state, rel(STATE_TURN), 0x14) != 0 {
        switch_state(this, rel(STATE_WALK));
    } else {
        let speed = body.speed().x();
        body.speed().set_x(-speed);
    }
}

/// Steps the facing angle toward the target for the current side at the rate the class reports. It
/// returns whether the target was reached this frame.
///
/// # Original
/// - Ghidra: `FUN_80ad0860` at `0x80AD0860` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0860_FUN_80ad0860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Returns
/// `true` when the clamp was reached on this frame.
///
/// # Side effects
/// Adds the returned delta to `+0x102` and may write the target angle.
///
/// # Safety
/// The class vtable slot `+0x304` must be callable.
///
/// # Confidence
/// high - the delta add, the table lookup and the clamp compare are literal;
/// `0x802DE514` is the documented integer absolute value.
pub unsafe fn koopa_troopa_step_angle_to_side_target_80ad0860(this: usize) -> bool {
    let body = DBaseActor::at(this);
    let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
    let mut index = GuestLocal::new([0u32; 1]);
    let mut delta = GuestLocal::new([0u16; 1]);
    call3(
        platform::read_u32(vtable + vslot::DA_EN_NOKO_GET_FACING_AND_TABLE_ANGLE) as usize,
        this as u32,
        index.as_mut_ptr() as u32,
        delta.as_mut_ptr() as u32,
    );

    let current = body.angle().y().wrapping_add(delta[0] as i16);
    body.angle().set_y(current as i16);

    let target = Tbl80B3081C::at(rel(DAT_80B3081C)).arr_0_i16x2(index[0] as usize);
    let target_abs = call1(ABS, target as i32 as u32) as i32;
    let current_abs = call1(ABS, current as i32 as u32) as i32;
    if target_abs <= current_abs {
        body.angle().set_y(target as i16);
    }
    target_abs <= current_abs
}

/// Reports the current side index and the matching target angle through two output words.
///
/// # Original
/// - Ghidra: `FUN_80ad0900` at `0x80AD0900` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0900_FUN_80ad0900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; direction byte at `+0x348`.
/// * `out_index` - receives the direction byte as a word.
/// * `out_angle` - receives the halfword at `0x80B30818 + index * 2`.
///
/// # Side effects
/// Writes the two caller out-parameters.
///
/// # Safety
/// Both out pointers must be writable.
///
/// # Confidence
/// high - the two stores are literal.
pub unsafe fn koopa_troopa_get_facing_and_table_angle_80ad0900(this: usize, out_index: usize, out_angle: usize) {
    let act = DActor::at(this);
    let direction = act.facing();
    platform::write_u32(out_index, direction as u32);
    platform::write_u16(
        out_angle,
        Tbl80B30818::at(rel(DAT_80B30818)).arr_0(direction as usize),
    );
}

/// Sets the actor height. With the flag clear it places the actor at `surface_height` plus a
/// per-variant offset; otherwise it uses a fixed low height.
///
/// # Original
/// - Ghidra: `FUN_80ad0920` at `0x80AD0920` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0920_FUN_80ad0920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; variant at `+0x391`, surface at `+0x8C4`.
///
/// # Side effects
/// Writes the height word at `+0xB4`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - both branches and the table address are literal.
pub unsafe fn koopa_troopa_set_z_by_layer_80ad0920(this: usize) {
    let koopa = DaEnNoko::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if act.layer() == 0 {
        let offset = Tbl8042BB20::at(DAT_8042BB20).arr_0(platform::read_u8(this + 0x391) as usize);
        body.pos().set_z(koopa.surface_height() + offset);
    } else {
        body.pos().set_z(ro_f32(F_NEG_2500));
    }
}

/// Builds a 15-word spawn parameter block from the actor position and `mode_flag`, spawns the
/// associated object with the spawn helper, and releases the block through the array helper.
///
/// # Original
/// - Ghidra: `FUN_80ad0ab0` at `0x80AD0AB0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0ab0_FUN_80ad0ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; flag at `+0x77C`, block at `+0x484`.
///
/// # Returns
/// The word returned by the effect spawner `0x800B8700`.
///
/// # Side effects
/// Fills the stack block, spawns the effect and registers the callback.
///
/// # Safety
/// The controller list and both spawn helpers must be valid.
///
/// # Confidence
/// medium - the block layout is literal, but four table words are copied
/// without a proven field role.
pub unsafe fn koopa_troopa_create_ice_80ad0ab0(this: usize) -> u32 {
    let koopa = DaEnNoko::at(this);
    let multi = DActorMultiState::at(this);
    let body = DBaseActor::at(this);
    let listed = object_has_name(
        controller_slot(multi.state_mgr_addr() as usize, 0x3C),
        rel(STATE_BGM_DANCE),
        0x14,
    );
    let index = koopa.mode_flag() as usize * 4;

    let (orientation, tail, x, y, z) = if listed == 0 {
        (
            platform::read_u32(rel(DAT_80B30858) + index),
            platform::read_u32(rel(DAT_80B30870)),
            body.pos().x().to_bits(),
            body.pos().y() + read_f32(rel(F_NEG_2) + index),
            body.pos().z(),
        )
    } else {
        (
            1,
            platform::read_u32(rel(DAT_80B30874)),
            body.pos().x().to_bits(),
            body.pos().y() - ro_f32(F_4),
            body.pos().z() + ro_f32(F_2),
        )
    };

    let mut block = GuestLocal::new([0u32; 15]);
    block[0] = orientation;
    block[1] = x;
    block[2] = y.to_bits();
    block[3] = z.to_bits();
    block[4] = platform::read_u32(rel(DAT_80B30870));
    block[5] = ro_u32(F_1);
    block[6] = tail;
    let zero = ro_u32(F_0);
    for word in block.iter_mut().skip(7) {
        *word = zero;
    }

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        (this + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        block.as_mut_ptr() as u32,
        rel(FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// Hit reaction used when neither controller state name is present. It latches `hit_latch`, saves
/// the forward speed to `saved_speed_x`, zeroes the velocity, then enters the hit state or sets the
/// animation rate.
///
/// # Original
/// - Ghidra: `FUN_80ad0c90` at `0x80AD0C90` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0c90_FUN_80ad0c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0x8A4`, `+0x8B8`, `+0xE8`, `+0xEC`, `+0xF0`; may change state or
/// run the blend helper.
///
/// # Safety
/// The controller/state vtables and the holder at `+0x83C` must be valid.
///
/// # Confidence
/// high - both name compares, the five stores and the branch are literal.
pub unsafe fn koopa_troopa_latch_hit_and_stop_if_not_in_states_80ad0c90(this: usize) {
    let koopa = DaEnNoko::at(this);
    let multi = DActorMultiState::at(this);
    let body = DBaseActor::at(this);
    if object_has_name(
        controller_slot(multi.state_mgr_addr() as usize, 0x28),
        STATE_80353A24,
        0x14,
    ) == 0
        && object_has_name(
            controller_slot(multi.state_mgr_addr() as usize, 0x28),
            STATE_80358004,
            0x14,
        ) == 0
    {
        let zero = ro_u32(F_0);
        koopa.set_hit_latch(1);
        koopa.set_saved_speed_x(body.speed().x());
        body.speed().set_x(f32::from_bits(zero));
        body.speed().set_y(f32::from_bits(zero));
        body.speed().set_z(f32::from_bits(zero));

        if koopa.mode_flag() == 0 {
            switch_state(this, STATE_803539E4);
        } else {
            call2_f64(
                BANM_SET_RATE,
                ro_f32(F_2) as f64,
                koopa.anm_addr(),
            );
        }
    }
}

/// Returns a float from the first object found by profile id 121, or zero when there is none. The
/// first parameter is unused.
///
/// # Original
/// - Ghidra: `FUN_80ad0e00` at `0x80AD0E00` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0e00_FUN_80ad0e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `_this` - passed by every caller in `r3`; unused by the original body.
///
/// # Returns
/// The `f32` field at `+0x394` of the looked-up object, or 0.0.
///
/// # Side effects
/// Calls the object lookup.
///
/// # Safety
/// The lookup must return either 0 or a readable object.
///
/// # Confidence
/// high - the lookup, the field and the fallback constant are literal.
pub unsafe fn koopa_troopa_read_f32_of_profile_121_80ad0e00(_this: usize) -> f32 {
    let object = call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x79, 0) as usize;
    if object != 0 {
        read_f32(object + 0x394)
    } else {
        ro_f32(F_0)
    }
}

/// Binds the named animation to the main model pair, then applies the frame and play mode.
///
/// # Original
/// - Ghidra: `FUN_80ad0e40` at `0x80AD0E40` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0e40_FUN_80ad0e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - promoted `f64` frame value (`undefined8` in the export).
/// * `actor` - quicksand actor.
/// * `_param_3` - printed but unused by the body.
/// * `flag` - loop/play flag for the binder.
///
/// # Side effects
/// Rebinds the holder at `+0x7FC` and applies the frame.
///
/// # Safety
/// Both holders must be live and the clip-name lookup must succeed.
///
/// # Confidence
/// high - the three calls and their argument shapes are literal.
pub unsafe fn koopa_troopa_set_main_anm_clip_80ad0e40(frame: f64, actor: usize, name: u32, flag: u32) {
    let mut clip = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, (actor + 0x7F8) as u32, name)]);
    call4(
        ANM_CHR_SET_ANM,
        (actor + 0x83C) as u32,
        (actor + 0x7FC) as u32,
        clip.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        frame,
        (actor + 0x7FC) as u32,
        (actor + 0x83C) as u32,
    );
}

/// Binds the named animation to the alternate model pair (`alt_model` and `alt_anm`), then applies
/// the frame.
///
/// # Original
/// - Ghidra: `FUN_80ad0eb0` at `0x80AD0EB0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0eb0_FUN_80ad0eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - promoted `f64` frame value.
/// * `actor` - quicksand actor.
/// * `_param_3` - printed but unused.
/// * `flag` - loop/play flag.
///
/// # Side effects
/// Rebinds the holder at `+0x548` and applies the frame.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// high - identical to [`koopa_troopa_set_main_anm_clip_80ad0e40`] with the second holder pair.
pub unsafe fn koopa_troopa_set_alt_anm_clip_80ad0eb0(frame: f64, actor: usize, name: u32, flag: u32) {
    let mut clip = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, (actor + 0x544) as u32, name)]);
    call4(
        ANM_CHR_SET_ANM,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        frame,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
}

/// Returns 1 when the ground one step ahead is walkable and lies within the vertical window of the
/// actor.
///
/// # Original
/// - Ghidra: `FUN_80ad0f20` at `0x80AD0F20` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0f20_FUN_80ad0f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; direction byte at `+0x348`.
///
/// # Returns
/// 1 when the forward ground is walkable and within the Y window.
///
/// # Side effects
/// Runs two ground queries; no actor memory is written.
///
/// # Safety
/// `this` must be a live actor and the probe helpers callable.
///
/// # Confidence
/// high - both compares and the two ground calls are literal.
pub unsafe fn koopa_troopa_is_ground_ahead_in_y_window_80ad0f20(this: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let direction = act.facing() as usize;
    let mut position = GuestLocal::at_frame(0xC, [
        body.pos().x() + read_f32(rel(F_2_5) + direction * 4),
        ro_f32(F_4) + body.pos().y(),
        body.pos().z(),
    ]);

    let code = call3_f64_f64(
        D_BC_GET_UNIT_KIND,
        position[0] as f64,
        (body.pos().y() - ro_f32(F_2)) as f64,
        act.layer() as u32,
    );
    if ((code >> 16) & 0xFF) == 8 {
        return 0;
    }

    let mut ground = GuestLocal::at_frame(8, ro_f32(F_0));
    let hit = call5(
        D_BC_CHECK_GROUND,
        position.as_mut_ptr() as u32,
        ((ground.as_mut_ptr() as *mut f32)) as u32,
        act.layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    u32::from(hit != 0 && *ground < position[1] && *ground > body.pos().y() - ro_f32(F_5))
}

/// Plays the landing smoke effect. It uses the soft variant when the ground reports code 12 and the
/// standard variant otherwise.
///
/// # Original
/// - Ghidra: `FUN_80ad1010` at `0x80AD1010` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1010_FUN_80ad1010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; ground probe at `+0x1EC`.
///
/// # Side effects
/// Spawns one effect through `0x8016C890`.
///
/// # Safety
/// The ground probe and effect spawner must be valid.
///
/// # Confidence
/// high - the two strings, the block layout and the code compare are literal.
pub unsafe fn koopa_troopa_spawn_landing_smoke_80ad1010(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let position = GuestLocal::new([
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        ro_u32(F_5500),
    ]);
    // observed: the ground object reports a small state code through 0x80070720.
    let code = call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16;
    let name = if code == 0xC {
        rel(STR_WM_SND_LANDSMK)
    } else {
        rel(STR_WM_LANDSMOKE)
    };
    call5(
        M_EF_CREATE_EFFECT,
        name as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// If the controller is in the walk state, switches the actor to the turn state.
///
/// # Original
/// - Ghidra: `FUN_80ad1df0` at `0x80AD1DF0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1df0_FUN_80ad1df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// May enter `0x80B763F0`.
///
/// # Safety
/// The controller/state vtable must be valid.
///
/// # Confidence
/// high - the single compare and state change are literal.
pub unsafe fn koopa_troopa_switch_walk_to_turn_80ad1df0(this: usize) {
    let multi = DActorMultiState::at(this);
    if object_has_name(
        controller_slot(multi.state_mgr_addr() as usize, 0x28),
        rel(STATE_WALK),
        0x14,
    ) != 0
    {
        switch_state(this, rel(STATE_TURN));
    }
}

/// Deleting destructor. It runs the base destructor and frees the object when the delete flag is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_80ad2660` at `0x80AD2660` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2660_FUN_80ad2660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy.
/// - `flags` - if positive, the memory is released after the base destructor.
///
/// # Returns
/// `this`, as the deleting-destructor calling convention expects.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and may call the heap release `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, the base-destructor call and the flag test are
/// literal.
pub unsafe fn s_f_state_id_da_en_noko_destruct(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if flags > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Second deleting destructor with the same behaviour as the first.
///
/// # Original
/// - Ghidra: `FUN_80ad26c0` at `0x80AD26C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad26c0_FUN_80ad26c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - identical statement sequence to `0x80AD2660`.
pub unsafe fn s_f_state_virtual_id_da_en_noko_destruct(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if flags > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Returns a fixed state descriptor used by the controller name checks.
///
/// # Original
/// - Ghidra: `FUN_80ad2720` at `0x80AD2720` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2720_FUN_80ad2720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The analysis address `0x80353B24`.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn get_en65_state_80ad2720() -> u32 {
    EN65_STATE_80353B24
}

/// Returns a second fixed state descriptor used by the controller name checks.
///
/// # Original
/// - Ghidra: `FUN_80ad2730` at `0x80AD2730` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2730_FUN_80ad2730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The analysis address `0x80353AA4`.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - single constant return.
pub unsafe fn get_en65_state_80ad2730() -> u32 {
    EN65_STATE_80353AA4
}

/// Walks a chain of linked objects and returns the object before the first link that passes a
/// virtual test. If none passes, it recurses from the end of the chain.
///
/// # Original
/// - Ghidra: `FUN_80ad2820` at `0x80AD2820` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2820_FUN_80ad2820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - head of the chain; `+0x30` is the link.
///
/// # Returns
/// The last object whose child was accepted, or the recursive result.
///
/// # Side effects
/// Calls one virtual predicate per visited link.
///
/// # Safety
/// Every `+0x30` link and its vtable must be readable; the recursion is
/// bounded only by the chain length.
///
/// # Confidence
/// medium - the shape matches `0x80A05AC0` exactly, but the predicate's
/// meaning and the owner class are not established.
pub unsafe fn koopa_troopa_find_chain_link_before_match_80ad2820(object: usize) -> usize {
    // observed: five inlined predicate checks, then one tail recursion.
    let mut current = object;
    for _ in 0..5 {
        let child = ChainNode::at(current).child() as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
    }
    platform::in_frame(rel(0x80AD_2820u32), || koopa_troopa_find_chain_link_before_match_80ad2820(current))
}

/// Returns true when the part of an object's name after its colon equals the part of the given name
/// after its colon.
///
/// # Original
/// - Ghidra: `FUN_80ad2900` at `0x80AD2900` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2900_FUN_80ad2900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through vtable slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// One virtual call and two string helpers; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable readable.
///
/// # Confidence
/// medium - flow is explicit; the string-helper identities are inferred.
pub unsafe fn s_f_state_id_da_en_noko_is_same_name(object: usize, name: usize) -> bool {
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

/// Forwards a payload word to an interface method of the first object.
///
/// # Original
/// - Ghidra: `FUN_80ad29c0` at `0x80AD29C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad29c0_FUN_80ad29c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the `(second, second, first)` reshuffle is literal; neither the
/// target's role nor the meaning of the two words is established.
pub unsafe fn s_f_state_id_da_en_noko_execute_state(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards a payload word to a second interface method of the first object.
///
/// # Original
/// - Ghidra: `FUN_80ad29f0` at `0x80AD29F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad29f0_FUN_80ad29f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - identical literal reshuffle; target role unknown.
pub unsafe fn s_f_state_id_da_en_noko_finalize_state(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Probes the ground on both sides of the actor and stores the result byte: 1 when raised, 2 when
/// raised with the flag set, and 3 when clear.
///
/// # Original
/// - Ghidra: `FUN_80ad0960` at `0x80AD0960` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0960_FUN_80ad0960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC`/`+0xB0` the position, `+0x164..+0x16C` the
///   probe offsets, `+0x38F` the probe layer, `+0x391` the raised flag and
///   `+0x1E7` the result byte.
///
/// # Side effects
/// Writes `+0x1E7` on every path (`1` raised, `2` raised-flagged, `3` clear).
///
/// # Safety
/// The ground-probe helpers must be callable for the actor's layer.
///
/// # Confidence
/// high - both probes, the `0x400` bit test, the `>= 2` comparisons and the
/// three result stores are literal; the only `psq` pairs are the `qr0` spills.
pub unsafe fn koopa_troopa_probe_both_sides_set_cc_byte_80ad0960(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let base_x = body.pos().x() + act.cc().unk_1c();
    let base_y = body.pos().y() + act.cc().unk_20();
    let dz = act.cc().unk_24();
    let layer = act.layer() as u32;

    let forward_bits = w132_call_ffu(D_BC_GET_UNIT_TYPE, base_x + dz, base_y, layer);
    let forward_code = w132_call_ffu(D_BC_GET_UNIT_KIND, base_x + dz, base_y, layer) as u8;
    let backward_bits = w132_call_ffu(D_BC_GET_UNIT_TYPE, base_x - dz, base_y, layer);
    let backward_code = w132_call_ffu(D_BC_GET_UNIT_KIND, base_x - dz, base_y, layer) as u8;

    let hit = (forward_bits & 0x400 != 0 && forward_code >= 2)
        || (backward_bits & 0x400 != 0 && backward_code >= 2);
    if hit {
        if !act.unk_391() {
            act.cc().set_unk_9f(1);
        } else {
            act.cc().set_unk_9f(2);
        }
    } else {
        act.cc().set_unk_9f(3);
    }
}

/// Allocates and constructs a new actor. It sets the class, the heap, the model and animation
/// holders, the texture animation and the callback, and returns the actor or zero when allocation
/// fails.
///
/// # Original
/// - Ghidra: `FUN_80acf800` at `0x80ACF800` (272 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acf800_FUN_80acf800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Builds the class word at `+0x60`, the model holder at `+0x7DC`, the two
/// animation holders at `+0x7FC`/`+0x83C`, the clip pair at `+0x878`, the
/// callback member at `+0x8D8` (its class word is installed and its `+0x98`
/// slot dispatched) and the `+0xA10`/`+0xA14` back-pointer pair.
///
/// # Safety
/// The class words and vtable at `0x8032989C` must be live REL data.
///
/// # Confidence
/// high - the allocation size, all sixteen stores, the three holder builders
/// and the single slot dispatch are literal; the base constructor receives the
/// still-live `r3`, which Ghidra prints as a zero-argument call.
pub unsafe fn da_en_noko_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0xA18) as usize;
    let koopa = DaEnNoko::at(actor);
    if actor == 0 {
        return 0;
    }

    let _ = call1(W134_FN_80037EF0, actor as u32);
    platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W134_VT_80B5B10C));
    let _ = call1(D_HEAP_ALLOCATOR_CT, koopa.heap_addr());
    platform::write_u32(koopa.model_file_addr() as usize, 0);
    let _ = call1(MDL_CT, koopa.model_addr());
    let _ = call1(FANM_CT, koopa.anm_addr());
    platform::write_u32(koopa.anm_addr() as usize, rel(W134_VT_80B330E0));

    koopa.set_tex_clip(0);
    platform::write_u32(koopa.tex_anm_addr() as usize, ANM_BASE_VTABLE as u32);
    koopa.set_unk_87c(0);
    koopa.set_unk_880(0);
    let _ = call1(M_ALLOCATOR_CT, koopa.tex_allocator_addr());

    // observed: `+0x878` is written twice; the first word is observable to the
    // `+0x884` constructor above.
    platform::write_u32(koopa.tex_anm_addr() as usize, W134_WORD_80329548);
    koopa.set_unk_8a0(0);
    let _ = call1(EFFECT_CT, koopa.effect_addr());

    platform::write_u32(actor + 0x9EC, 0);
    platform::write_u32(actor + 0x9F0, 0);
    platform::write_u8(actor + 0x9F4, 0);
    platform::write_u8(actor + 0x9F5, 0);
    platform::write_u32(actor + 0x9F8, 0);
    platform::write_u32(actor + 0x9FC, 0);
    platform::write_u32(koopa.effect_addr() as usize, W134_WORD_8032989C);
    w131_vt(koopa.effect_addr() as usize, 0x98);

    platform::write_u32(koopa.model_callback_addr() as usize, rel(W134_WORD_80B5B440));
    platform::write_u32(actor + 0xA14, actor as u32);
    actor
}

/// Deleting thunk. It frees the object when the pointer is non-null and the flag is positive, and
/// returns the pointer.
///
/// # Original
/// - Ghidra: `FUN_80acf910` at `0x80ACF910` (64 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acf910_FUN_80acf910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the object, or `0`.
/// - `flag`: only a positive value frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x802B9280(this)` when `this != 0 && flag > 0`.
///
/// # Safety
/// A non-null `this` must be an allocated object.
///
/// # Confidence
/// high - the two guards and the single call are the whole body.
pub unsafe fn koopa_troopa_free_if_flag_positive_80acf910(this: u32, flag: i32) -> u32 {
    if this != 0 && flag > 0 {
        let _ = call1(DL, this);
    }
    this
}

/// Spawn initializer. It picks `variant` from the spawn word, binds the model and animations, sets
/// the scales and positions, installs the collision record and the effect counter phase, and calls
/// the class spawn hook.
///
/// # Original
/// - Ghidra: `FUN_80acf950` at `0x80ACF950` (720 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acf950_FUN_80acf950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the new actor; bit 0 of `+4` selects the shell variant, bit 16
///   seeds `+0x391`, bits 14-15 select the `z` table entry.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// Binds the model (via [`koopa_troopa_load_model_and_anms_80acfc20`]), loads the shell nodes, writes the
/// `+0xD0..+0xE4` and `+0x318..+0x324` extent words, seeds the position copies
/// at `+0x8AC`, installs the `+0x5F0` collision record and registers the area at
/// `+0x148`, writes the `+0x8C4` phase from the shared 4-bit counter, dispatches
/// the class `+0x320` slot and commits the `0x8006D090` block.
///
/// # Safety
/// The actor must be a live instance and the two `main.dol` tables
/// (`0x8042BB18`, `0x8042BB20`) must be mapped; `0x80429D40` must be live.
///
/// # Confidence
/// medium - every store, constant and call is literal, but the `0x8042BB18`
/// byte and the `0x8042BB20` float are read at run time instead of transcribed,
/// and the `0x802DCD68`/`0x802DCDB4` pair are the `_savegpr`/`_restgpr` helpers
/// that preserve `r3`.
pub unsafe fn da_en_noko_create_80acf950(this: usize) -> u32 {
    let koopa = DaEnNoko::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let spawn = fbase.params();
    let variant = spawn & 1;
    koopa.set_variant(variant as u8);

    platform::in_frame(rel(0x80AC_FC20u32), || koopa_troopa_load_model_and_anms_80acfc20(this));

    // observed: `2^52` idiom for `(f32)variant`, then `fsubs` into `f1`.
    let variant_f = (f64::from_bits(0x4330_0000_0000_0000 | koopa.variant() as u64)
        - read_f64(rel(W134_DAT_80B30838))) as f32;
    let _ = w130_call6_f64(
        DA_EN_SHELL_CREATE_SHELL,
        variant_f as f64,
        this as u32,
        rel(STR_NOKONOKO_A),
        rel(STR_G3D_NOKONOKO_A_BRRES),
        rel(STR_NOKONOKO_SHELL),
        rel(STR_TNOKONOKO_SHELL),
    );

    let one = ro_f32(F_1);
    let zero = ro_f32(F_0);
    let eight = ro_f32(F_8);
    let sixteen = ro_f32(F_16);
    let twenty_eight = ro_f32(F_28);
    let thirty_two = ro_f32(F_32);

    body.scale().set_x(one);
    body.scale().set_y(one);
    body.scale().set_z(one);
    body.center_offset().set_x(zero);
    body.center_offset().set_y(eight);
    body.center_offset().set_z(zero);
    act.visible_offset().set_x(zero);
    act.visible_offset().set_y(sixteen);
    act.visible_size().set_x(twenty_eight);
    act.visible_size().set_y(thirty_two);

    let _ = call2(MDL_SET_CALLBACK, koopa.model_addr(), koopa.model_callback_addr());
    let _ = call1(D_ACTOR_CLR_COMBO_CNT, this as u32);

    let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;
    // observed: `+4` is re-read here and again for the `z` index below.
    let other = ((fbase.params() >> 16) & 1) as u8;
    let yaw = Tbl80B3081C::at(rel(W134_TABLE_80B3081C)).arr_0(side as usize);
    // observed: `lfsx` of the per-spawn `z`, index `(spawn >> 14) & 4`.
    let z_index = (fbase.params() >> 14) & 4;
    let z = read_f32(W134_TABLE_8042BB20 + z_index as usize);

    let x = body.pos().x();
    let y = body.pos().y();
    let old_z = body.pos().z();

    DEn::at(this).set_unk_4fc(DEn::at(this).unk_4fc() | 0x1_0000);
    act.set_facing(side);
    platform::write_u8(this + 0x391, other);
    body.angle().set_y(yaw as i16);
    koopa.set_spawn_x(x);
    koopa.set_spawn_y(y);
    koopa.set_spawn_z(old_z);
    body.pos().set_z(z);

    let _ = call3(ANM_TEX_PAT_SET_PLAY_MODE, koopa.tex_anm_addr(), 1, 0);
    let _ = call3_f64(
        MDL_SET_ANM,
        zero as f64,
        koopa.model_addr(),
        koopa.tex_anm_addr(),
    );
    let variant_f = (f64::from_bits(0x4330_0000_0000_0000 | koopa.variant() as u64)
        - read_f64(rel(W134_DAT_80B30838))) as f32;
    let _ = call3_f64(ANM_TEX_PAT_SET_FRAME, variant_f as f64, koopa.tex_anm_addr(), 0);
    let _ = call3_f64(ANM_TEX_PAT_SET_RATE, zero as f64, koopa.tex_anm_addr(), 0);

    // observed: the store order of the two records is not ascending.
    koopa.set_unk_614(0);
    koopa.set_unk_618(0);
    koopa.set_unk_61c(0xC000);
    koopa.set_unk_630(1);
    koopa.set_unk_634(0x6000);
    koopa.set_unk_638(0x9000);
    koopa.set_unk_63c(0x6000);
    koopa.set_unk_620(1);
    koopa.set_unk_624(0xFFFF_C000);
    koopa.set_unk_628(0x4000);
    koopa.set_unk_62c(0);

    write_f32(koopa.cc_dat_addr() as usize, ro_f32(F_0_2));
    write_f32(this + 0x5F4, ro_f32(F_8_2));
    DEn::at(this).set_unk_5f8((ro_f32(F_9)).to_bits());
    write_f32(this + 0x5FC, ro_f32(F_8_3));
    platform::write_u8(this + 0x600, 3);
    platform::write_u8(this + 0x601, 0);
    platform::write_u32(this + 0x604, 0x4F);
    platform::write_u32(this + 0x608, 0xFFBA_FFFE);
    platform::write_u16(this + 0x60C, 0);
    platform::write_u32(this + 0x610, platform::read_u32(rel(W134_WORD_80B30808)));

    let other = platform::read_u8(this + 0x391);
    let kind = Tbl8042BB18::at(W134_TABLE_8042BB18).arr_0(other as usize) as u32;
    let _ = call4(
        D_CC_SET_8008C440,
        act.cc().addr,
        this as u32,
        koopa.cc_dat_addr(),
        kind,
    );
    let _ = call1(D_CC_ENTRY, act.cc().addr);

    // observed: `xoris r0,r0,0x8000` + `lfd` - the same `2^52 + 2^31` idiom on
    // the shared 4-bit effect counter.
    let effect_mgr = platform::read_u32(W134_PTR_80429D40) as usize;
    let counter = platform::read_u32(effect_mgr + 0x28);
    let phase = (f64::from_bits(0x4330_0000_0000_0000 | (counter ^ 0x8000_0000) as u64)
        - read_f64(rel(W134_DAT_80B30840))) as f32;
    koopa.set_surface_height(ro_f32(F_16) * phase);
    let effect_mgr = platform::read_u32(W134_PTR_80429D40) as usize;
    platform::write_u32(
        effect_mgr + 0x28,
        platform::read_u32(effect_mgr + 0x28).wrapping_add(1) & 0xF,
    );

    let _ = w134_class_slot1(this, 0x320);
    let _ = call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
    act.bc().set_unk_4c(body.pos().x());
    1
}

/// Binds the model and its animations. It creates the frame heap, loads the model resource, creates
/// the model and walk animation, creates the texture animation, and runs the class hook.
///
/// # Original
/// - Ghidra: `FUN_80acfc20` at `0x80ACFC20` (332 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acfc20_FUN_80acfc20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7DC` is the model holder, `+0x7F8` the model,
///   `+0x7FC` the record, `+0x83C` the clip pair, `+0x878` the second clip
///   holder, `+0x874` its animation word.
///
/// # Side effects
/// Resets the holder, loads `g3d/nokonokoA.brres`, binds the `0x23`-byte
/// record, attaches `walkA`, builds the material animation and the second clip
/// pair, dispatches the class `+0x324` slot, finishes the holder and commits
/// `0x80166BD0`.
///
/// # Safety
/// The actor and the archive at `0x8042A038` must be live.
///
/// # Confidence
/// high - the two record sizes (`0x23` and the `0x80166830` blend `1`), all
/// three name lookups, the store order and the seven calls are literal.
pub unsafe fn koopa_troopa_load_model_and_anms_80acfc20(this: usize) {
    let koopa = DaEnNoko::at(this);
    let _ = call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        koopa.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(W134_PTR_8042A038) + 4,
        rel(STR_NOKONOKO_A),
        rel(STR_G3D_NOKONOKO_A_BRRES),
    );
    platform::write_u32(koopa.model_file_addr() as usize, model);

    let model_handle = call2(RES_FILE_GET_RES_MDL, koopa.model_file_addr(), rel(STR_NOKONOKO_A));
    let node = GuestLocal::at_frame(0x1c, model_handle);
    let _ = call6(
        MDL_CREATE,
        koopa.model_addr(),
        ((node.as_ptr() as *const u32)) as u32,
        koopa.heap_addr(),
        0x23,
        1,
        0,
    );
    let _ = call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, koopa.model_addr());

    let mut anim = GuestLocal::at_frame(0x14, call2(RES_FILE_GET_RES_ANM_CHR, koopa.model_file_addr(), rel(STR_WALK_A)));
    let node = GuestLocal::at_frame(0x18, model_handle);
    let _ = call5(
        ANM_CHR_CREATE,
        koopa.anm_addr(),
        ((node.as_ptr() as *const u32)) as u32,
        ((anim.as_ptr() as *const u32)) as u32,
        koopa.heap_addr(),
        0,
    );

    let mut shell = GuestLocal::at_frame(0xc, call2(RES_FILE_GET_RES_ANM_TEX_PAT, koopa.model_file_addr(), rel(STR_NOKONOKO_A)));
    koopa.set_tex_clip(*shell);
    let node = GuestLocal::at_frame(0x10, model_handle);
    let _ = call6(
        ANM_TEX_PAT_CREATE,
        koopa.tex_anm_addr(),
        ((node.as_ptr() as *const u32)) as u32,
        shell.as_mut_ptr() as u32,
        koopa.heap_addr(),
        0,
        1,
    );

    let _ = w134_class_slot1(this, 0x324);
    let _ = call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, koopa.heap_addr());

    let mut clip = GuestLocal::at_frame(8, koopa.tex_clip());
    let _ = call5(
        ANM_TEX_PAT_SET_ANM,
        koopa.tex_anm_addr(),
        koopa.model_addr(),
        clip.as_mut_ptr() as u32,
        0,
        1,
    );
}

/// Chooses the controller mode. It returns 0 when preExecute fails. Otherwise it passes mode 0, 1
/// or 2 to the class hook, depending on which BGM accent sign is set.
///
/// # Original
/// - Ghidra: `FUN_80acfe60` at `0x80ACFE60` (220 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acfe60_FUN_80acfe60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x60` is the class vtable, slots `+0x314` and
///   `+0x318` are the arming test and the mode setter.
///
/// # Returns
/// `0` when the scene query fails, otherwise `1`.
///
/// # Side effects
/// Dispatches `+0x314`, then `+0x318` with `0`, `1` or `2` depending on which of
/// the keys `2`, `4`, `8` is held (highest priority first).
///
/// # Safety
/// The class vtable and the input system must be live.
///
/// # Confidence
/// high - the nested three-way ladder and its modes are literal; the two
/// zero-argument exports (`0x80095240`, `0x8006A200`) are called with the
/// still-live `r3`/`r4` in the stream.
pub unsafe fn da_en_noko_pre_execute(this: usize) -> u32 {
    if call1(D_EN_PRE_EXECUTE, this as u32) == 0 {
        return 0;
    }
    if w134_class_slot1(this, 0x314) == 0 {
        return 1;
    }
    if call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 2) != 0 {
        let _ = w134_class_slot2(this, 0x318, 0);
    } else if call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 4) != 0 {
        let _ = w134_class_slot2(this, 0x318, 1);
    } else if call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 8) != 0 {
        let _ = w134_class_slot2(this, 0x318, 2);
    }
    1
}

// --- 122a. `docs/SPEC_WAVE139_ENEMIES.md` ranks 1-12 ------------------------

/// Steps `side_angle` toward its target for the current side at a fixed rate.
///
/// # Original
/// - Ghidra: `FUN_80ad0a90` at `0x80AD0A90` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0a90_FUN_80ad0a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side index and `+0x8A8` the `i16`
///   destination angle.
///
/// # Returns
/// The callee's arrival flag: `1` when `+0x8A8` reached the target, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F4F0(this + 0x8A8, target, 0x400)`, which rewrites
/// the angle field.
///
/// # Safety
/// The actor must be live. The side byte is not bounds-checked: the shipped
/// `lhax` allows `0..255`, so a synthetic actor with a larger byte reads
/// deterministically into the following float block, as the original does.
///
/// # Confidence
/// high - all eight words are decoded from the ELF, the tail target is the
/// module-0 import addend `0x8015F4F0`, and the sibling at `0x80AE2530` uses
/// the same shape with `{-16384, +16384}` and a `0x1000` step.
pub unsafe fn koopa_troopa_chase_side_angle_80ad0a90(this: usize) -> u32 {
    let act = DActor::at(this);
    let side = act.facing() as usize;
    // observed: `lhax r4,r4,r0` with r4 = 2 * side reads the s16 table entry.
    let target = Tbl80B30850::at(rel(W140_TABLE_80B30850)).arr_0(side) as i32;
    call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x8A8) as u32,
        target as u32,
        0x400,
    )
}
