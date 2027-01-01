//! daEnManholeChoropu_c: the manhole choropoo enemy. It rises out of a manhole, turns toward the nearest player and throws a spanner in five throw variants, then sinks back.
//! Its states are Hide, AppearLittle, Search, AppearFull, Attack and Disappear. Death, eat and ice states are registered with the death vtable in register_manhole_choropu_states.
//! da_en_manhole_choropu_c_class_init is the factory, monty_mole_manhole_create_body_model_80abd950 loads choropoo.brres and binds the walk clip, and da_en_manhole_choropu_do_delete is the delete hook.
//! The state step functions are da_en_manhole_choropu_initialize_state_hide to da_en_manhole_choropu_execute_state_disappear (init and exec pairs); the per-frame hook is da_en_manhole_choropu_execute_state_eat_in.
//! The child object (spawned_id or child_id) is positioned by monty_mole_manhole_place_child_and_set_its_speed_80abe130, monty_mole_manhole_set_child_flag_434_and_word_454_80abe450, monty_mole_manhole_place_child_from_hand_80abe4a0 and monty_mole_manhole_try_copy_target_center_80abe630.
//! Start reading at da_en_manhole_choropu_execute_state_appear_little (AppearLittle exec, throw_1 step), which shows the common throw pattern.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl8042C1A0, Tbl8042C1A4};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{MdlNode};
use crate::game::layouts::{DActor, DaEnManholeChoropu};
use crate::game::layouts::{DActorMultiState, DBaseActor, FBase, ManholeChild, ManholePlayer};

/// `dBaseActor_c::calcFallSpeed( void )`.
const D_BASE_ACTOR_CALC_FALL_SPEED: usize = 0x8006_CE70;
/// `dBg_ctr_c::__ct( void )`.
const D_BG_CTR_CT: usize = 0x8007_F7A0;
/// `dBg_ctr_c::entry( void )`.
const D_BG_CTR_ENTRY: usize = 0x8007_F900;
/// `dBg_ctr_c::calc( void )`.
const D_BG_CTR_CALC: usize = 0x8007_FDA0;
/// `dEn_c::Normal_VsYoshiHitCheck( dCc_c*, dCc_c* )`.
const D_EN_NORMAL_VS_YOSHI_HIT_CHECK: usize = 0x8009_5C80;
/// `dEn_c::Enfumi_check( dCc_c*, dCc_c*, int )`.
const D_EN_ENFUMI_CHECK: usize = 0x8009_64A0;
/// `dEn_c::setDeathInfo_YoshiFumi( dActor_c* )`.
const D_EN_SET_DEATH_INFO_YOSHI_FUMI: usize = 0x800A_0FB0;
/// `m3d::banm_c::getFrame( void ) const`.
const BANM_GET_FRAME: usize = 0x8016_8080;
/// `m3d::fanm_c::checkFrame( float ) const`.
const FANM_CHECK_FRAME: usize = 0x8016_90E0;
/// `mAllocatorDummyHeap_c::getInstance( void )`.
const M_ALLOCATOR_DUMMY_HEAP_GET_INSTANCE: usize = 0x8016_A5D0;
/// `mMtx_c::YrotS( mAng )`.
const M_MTX_YROT_S: usize = 0x8016_ED10;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_DISAPPEAR: usize = W120_STATE_80B75818;
const STATE_HIDE: usize = W120_STATE_80B756D8;
const STR_THROW_1: usize = W120_STR_80B58090;
const F_1: usize = W120_DAT_80B300EC;
const F_0: usize = W120_DAT_80B300F4;
const F_0_75: usize = W120_DAT_80B30138;
const F_5: usize = W120_DAT_80B3013C;
const F_3: usize = W120_DAT_80B30140;
const F_11_5: usize = W120_DAT_80B30110;
const F_9: usize = W120_DAT_80B30144;
const STATE_SEARCH: usize = W120_STATE_80B75758;
const STR_THROW_2: usize = W120_STR_80B58098;
const STATE_APPEAR_FULL: usize = W120_STATE_80B75798;
const STR_THROW_3: usize = W120_STR_80B580A0;
const F_1_1: usize = W120_DAT_80B30148;
const F_NEG_0_3: usize = W120_DAT_80B3014C;
const F_7: usize = W120_DAT_80B30150;
const F_14: usize = W120_DAT_80B30154;
const F_NEG_2: usize = W120_DAT_80B30128;
const STATE_ATTACK: usize = W120_STATE_80B757D8;
const STR_THROW_4_LEFT_HAND: usize = W120_STR_80B580A8;
const STR_THROW_4_RIGHT_HAND: usize = W120_STR_80B580BC;
const F_47: usize = W120_DAT_80B30158;
const STR_THROW_5: usize = W120_STR_80B580D0;
const F_1_2: usize = W120_DAT_80B3015C;
const F_NEG_0_1875: usize = W120_DAT_80B30160;
const F_4: usize = W120_DAT_80B30108;
const F_19: usize = W120_DAT_80B30164;
const STR_WM_EN_LANDSMOKE_S: usize = W120_STR_80B580D8;
const STATE_HIDE_2: u32 = 0x80B7_56D8;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_HIDE: u32 = 0x80B5_84F8;
const STATE_APPEAR_LITTLE: u32 = 0x80B7_5718;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_APPEAR_: u32 = 0x80B5_851C;
const STATE_SEARCH_2: u32 = 0x80B7_5758;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_SEARCH: u32 = 0x80B5_8548;
const STATE_APPEAR_FULL_2: u32 = 0x80B7_5798;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_APPEAR__2: u32 = 0x80B5_8570;
const STATE_ATTACK_2: u32 = 0x80B7_57D8;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_ATTACK: u32 = 0x80B5_859C;
const STATE_DISAPPEAR_2: u32 = 0x80B7_5818;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_DISAPPE: u32 = 0x80B5_85C8;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_DIE_FAL: u32 = 0x80B5_85F0;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_DIE_FUM: u32 = 0x80B5_8618;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_EAT_IN: u32 = 0x80B5_8640;
const STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_ICE: u32 = 0x80B5_8664;
const STR_CHOROPOO: usize = W120_STR_80B58048;
const STR_G3D_CHOROPOO_BRRES: usize = W120_STR_80B58034;
const STR_WALK: usize = W120_STR_80B58054;
const STR_MANHOLE: usize = W120_STR_80B58060;
const STR_ARM_SPANNER_LEFT: usize = W120_STR_80B58068;
const STR_ARM_SPANNER_RIGHT: usize = W120_STR_80B5807C;


/// Enters the Hide state. Sets the hide timer from whether the Disappear check matches, and when
/// the actor is in phase 2 or not solid, releases its collision part and enters its background
/// part.
///
/// # Original
/// - Ghidra: `FUN_80abe790` at `0x80ABE790` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe790_FUN_80abe790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Writes the `+0x5F8` timer (`1` when the `+0x394` sub-object reports the
/// `0x80B75818` state, `90` otherwise); when `+0x6FC == 2` or `+0x524 == 0`
/// it releases `+0x148` and `+0x608` and clears `+0x6FC`.
///
/// # Safety
/// The `+0x394` sub-object and both effect subsystems must be live.
///
/// # Confidence
/// medium - both virtual calls and every store are literal; `0x80B75818` is the
/// `StateID_Disappear` entry word from the class table.
pub unsafe fn da_en_manhole_choropu_initialize_state_hide(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let multi = DActorMultiState::at(actor);
    let act = DActor::at(actor);
    let sub = multi.state_mgr_addr() as usize;
    let object = call1(vmethod(sub, 0, 0x2C), sub as u32) as usize;
    let matched = call2(
        vmethod(object, 0, 0x14),
        object as u32,
        rel(STATE_DISAPPEAR) as u32,
    );
    mole.set_timer((if matched == 0 { 1 } else { 0x5A }) as i32);

    if mole.unk_6fc() == 2 || mole.unk_524() == 0 {
        call1(D_CC_RELEASE, act.cc().addr);
        call1(D_BG_CTR_ENTRY, mole.bg_ctr_addr());
        mole.set_unk_6fc(0 as i32);
    }
}

/// Runs one Hide step: steps the body model's update slot and the background, counts the timer
/// down, and switches state when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80abe840` at `0x80ABE840` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe840_FUN_80abe840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Runs the `+0x548` holder's `+0x1C` slot and the `+0x608` step, decrements
/// `+0x5F8`, and switches to `0x80B756D8` at zero.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - the slot, the decrement and the switch are literal.
pub unsafe fn da_en_manhole_choropu_execute_state_hide(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    call1(vmethod(mole.body_addr() as usize, 0, 0x1C), mole.body_addr());
    call1(D_BG_CTR_CALC, mole.bg_ctr_addr());
    let remaining = mole.timer() - 1;
    mole.set_timer(remaining);
    if remaining < 1 {
        switch_state(actor, rel(STATE_APPEAR_LITTLE as usize));
    }
}

/// Enters the AppearLittle state: binds the throw_1 clip, plays the throw sound at the actor's
/// position, and gives the actor its throw_1 speed and phase.
///
/// # Original
/// - Ghidra: `FUN_80abe8b0` at `0x80ABE8B0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe8b0_FUN_80abe8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Attaches the clip with flag `1`, applies the `1.0`/`0.0` blend pair, emits
/// the `0x21F` sound at `+0xAC`, writes the `(0, 0.75, 0)` velocity triple and
/// sets `+0x360 = 1`.
///
/// # Safety
/// The model at `+0x544` and both holders must be bound.
///
/// # Confidence
/// high - every string, call, constant and store is literal.
pub unsafe fn da_en_manhole_choropu_initialize_state_appear_little(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x544) as u32,
        rel(STR_THROW_1) as u32,
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        mole.anim_addr(),
        mole.body_addr(),
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        mole.anim_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        mole.body_addr(),
        mole.anim_addr(),
    );
    let mut sound_position = GuestLocal::new([0u32; 5]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        sound_position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x21F,
        sound_position.as_mut_ptr() as u32,
        0,
    );
    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_0_75));
    body.speed().set_z(ro_f32(F_0));
    act.set_action_state(1);
}

/// Runs one AppearLittle step (throw_1): raises the actor, turns it toward the player's side,
/// clamps it to the landing height, and after a short timer moves to Search once the turn is
/// finished.
///
/// # Original
/// - Ghidra: `FUN_80abe990` at `0x80ABE990` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe990_FUN_80abe990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Updates the side byte, turns `+0x102` toward the `0x8042C1A4` target, clamps
/// `+0xB0`, and switches to `0x80B75758` after the `0x14`-frame timer when the
/// turn finished.
///
/// # Safety
/// The holders, the effect driver and the physics helpers must be usable.
///
/// # Confidence
/// medium - every branch is literal; the state name comes from the class table
/// and the `0x8042C1A4` per-side angle table contents are not established.
pub unsafe fn da_en_manhole_choropu_execute_state_appear_little(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(mole.body_addr() as usize, 0, 0x1C), mole.body_addr());
    call1(D_BG_CTR_CALC, mole.bg_ctr_addr());
    platform::in_frame(rel(0x80AB_DDC0u32), || monty_mole_manhole_try_swap_bg_ctr_for_cc_once_80abddc0(actor));

    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
    act.set_facing(side);
    let target =
        Tbl8042C1A4::at(W120_TBL_8042C1A4).arr_0(side as usize) as i16 as i32;
    let arrived = call3(
        S_LIB_CHASE_ANGLE,
        (actor + 0x102) as u32,
        target as u32,
        0x400,
    );

    if (act.action_state() as i32) == 1 {
        call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
        let limit = ro_f32(F_5) + mole.ground_y();
        if limit <= body.pos().y() {
            body.pos().set_y(limit);
            mole.set_timer(0x14 as i32);
            act.set_action_state(2);
        }
        if ro_f32(F_3) + mole.ground_y() <= body.pos().y() {
            if mole.unk_524() == 0 {
                call1(D_BG_CTR_RELEASE, mole.bg_ctr_addr());
                call1(D_CC_ENTRY, act.cc().addr);
                act.cc().set_unk_20(ro_f32(F_11_5));
                mole.set_unk_6fc(1 as i32);
            } else {
                call1(D_CC_ENTRY, act.cc().addr);
                act.cc().set_unk_20(ro_f32(F_9));
            }
        }
    } else if (act.action_state() as i32) == 2 {
        let remaining = mole.timer() - 1;
        mole.set_timer(remaining);
        if remaining < 1 && arrived != 0 {
            switch_state(actor, rel(STATE_SEARCH));
        }
    }
}

/// Enters the Search state: binds the throw_2 clip and sets the throw phase.
///
/// # Original
/// - Ghidra: `FUN_80abeb00` at `0x80ABEB00` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abeb00_FUN_80abeb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Attaches the clip with flag `0`, applies the `1.0`/`0.0` blend pair and sets
/// `+0x360 = 1`.
///
/// # Safety
/// The model and both holders must be bound.
///
/// # Confidence
/// high - the string and all four calls are literal.
pub unsafe fn da_en_manhole_choropu_initialize_state_search(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x544) as u32,
        rel(STR_THROW_2) as u32,
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        mole.anim_addr(),
        mole.body_addr(),
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        mole.anim_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        mole.body_addr(),
        mole.anim_addr(),
    );
    act.set_action_state(1);
}

/// Runs one Search step (throw_2): turns toward the player and, after a 75 frame wait, moves to
/// AppearFull once the turn is finished.
///
/// # Original
/// - Ghidra: `FUN_80abeb90` at `0x80ABEB90` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abeb90_FUN_80abeb90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Updates the side byte and the `+0x102` turn, starts the `0x4B`-frame timer,
/// and switches to `0x80B75798` when the timer expires and the turn finished.
///
/// # Safety
/// The holders, the effect driver and the physics helpers must be usable.
///
/// # Confidence
/// high - the timer, the turn test and the switch are literal.
pub unsafe fn da_en_manhole_choropu_execute_state_search(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(mole.body_addr() as usize, 0, 0x1C), mole.body_addr());
    call1(D_BG_CTR_CALC, mole.bg_ctr_addr());
    platform::in_frame(rel(0x80AB_DDC0u32), || monty_mole_manhole_try_swap_bg_ctr_for_cc_once_80abddc0(actor));

    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
    act.set_facing(side);
    let target =
        Tbl8042C1A4::at(W120_TBL_8042C1A4).arr_0(side as usize) as i16 as i32;
    let arrived = call3(
        S_LIB_CHASE_ANGLE,
        (actor + 0x102) as u32,
        target as u32,
        0x400,
    );

    if (act.action_state() as i32) == 1 {
        mole.set_timer(0x4B as i32);
        act.set_action_state(2);
    } else if (act.action_state() as i32) == 2 {
        let remaining = mole.timer() - 1;
        mole.set_timer(remaining);
        if remaining < 1 && arrived != 0 {
            switch_state(actor, rel(STATE_APPEAR_FULL));
        }
    }
}

/// Enters the AppearFull state: binds the throw_3 clip, plays the throw sound, and sets the initial
/// speed, gravity and target speed.
///
/// # Original
/// - Ghidra: `FUN_80abec70` at `0x80ABEC70` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abec70_FUN_80abec70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0 = (0, 1.1, 0)`, `+0xF4..+0xFC = (0, 7, 0)`,
/// `+0x114 = -0.3`, clears `+0x6EC` and sets `+0x360 = 1`.
///
/// # Safety
/// The model and both holders must be bound.
///
/// # Confidence
/// high - every string, call, constant and store is literal.
pub unsafe fn da_en_manhole_choropu_initialize_state_appear_full(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x544) as u32,
        rel(STR_THROW_3) as u32,
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        mole.anim_addr(),
        mole.body_addr(),
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        mole.anim_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        mole.body_addr(),
        mole.anim_addr(),
    );
    let mut sound_position = GuestLocal::new([0u32; 5]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        sound_position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x220,
        sound_position.as_mut_ptr() as u32,
        0,
    );
    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_1_1));
    body.speed().set_z(ro_f32(F_0));
    act.set_action_state(1);
    body.set_gravity(ro_f32(F_NEG_0_3));
    body.speed_target().set_x(ro_f32(F_0));
    body.speed_target().set_y(ro_f32(F_7));
    body.speed_target().set_z(ro_f32(F_0));
    mole.set_landed(0);
}

/// Runs one AppearFull step (throw_3): falls toward the landing height, lands and starts a 15 frame
/// timer, then moves to Attack.
///
/// # Original
/// - Ghidra: `FUN_80abed70` at `0x80ABED70` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abed70_FUN_80abed70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Clamps `+0xB0` to `+0x600 + 14`, arms `+0x6EC`/`+0x118`, runs the two base
/// steps, and switches to `0x80B757D8` after the `0x0F`-frame timer.
///
/// # Safety
/// The holders and the physics helpers must be usable.
///
/// # Confidence
/// medium - the clamp, the flag and the timer are literal; the `+0x118` role
/// is unknown.
pub unsafe fn da_en_manhole_choropu_execute_state_appear_full(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(mole.body_addr() as usize, 0, 0x1C), mole.body_addr());
    call1(D_BG_CTR_CALC, mole.bg_ctr_addr());
    platform::in_frame(rel(0x80AB_DDC0u32), || monty_mole_manhole_try_swap_bg_ctr_for_cc_once_80abddc0(actor));

    if (act.action_state() as i32) == 1 {
        let mut limit = ro_f32(F_14) + mole.ground_y();
        if limit <= body.pos().y() && mole.landed() == 0 {
            body.pos().set_y(limit);
            mole.set_landed(1);
            body.set_fall_speed_limit(ro_f32(F_NEG_2));
        }
        call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
        if mole.landed() != 0 {
            call1(D_BASE_ACTOR_CALC_FALL_SPEED, actor as u32);
        }
        limit = ro_f32(F_14) + mole.ground_y();
        if body.pos().y() <= limit && mole.landed() != 0 {
            body.pos().set_y(limit);
            mole.set_timer(0x0F as i32);
            act.set_action_state(2);
        }
    } else if (act.action_state() as i32) == 2 {
        let remaining = mole.timer() - 1;
        mole.set_timer(remaining);
        if remaining < 1 {
            switch_state(actor, rel(STATE_ATTACK));
        }
    }
}

/// Enters the Attack state: binds the throw_4 clip for the left or right hand, picks the nearest
/// player, spawns the child object, positions it and turns on follow.
///
/// # Original
/// - Ghidra: `FUN_80abeeb0` at `0x80ABEEB0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abeeb0_FUN_80abeeb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; side byte at `+0x348`.
///
/// # Side effects
/// Stores the nearest player index at `+0x5F4`, the spawned object at `+0x5F0`,
/// writes the child target, sets `+0x704 = 1` and `+0x360 = 1`.
///
/// # Safety
/// The model, both holders, the player table and the effect system must be
/// usable.
///
/// # Confidence
/// medium - every call and store is literal; the roles of `+0x5F4`/`+0x5F0`
/// come from the two helpers that produce them.
pub unsafe fn da_en_manhole_choropu_initialize_state_attack(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let name = if act.facing() != 0 {
        rel(STR_THROW_4_LEFT_HAND)
    } else {
        rel(STR_THROW_4_RIGHT_HAND)
    };
    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (actor + 0x544) as u32, name as u32);
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        mole.anim_addr(),
        mole.body_addr(),
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        mole.anim_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        mole.body_addr(),
        mole.anim_addr(),
    );

    let player = platform::in_frame(rel(0x80AB_DF80u32), || monty_mole_manhole_find_nearest_front_player_80abdf80(actor));
    mole.set_target_player(player);
    let spawned = platform::in_frame(rel(0x80AB_E3C0u32), || monty_mole_manhole_construct_actor_174_at_hand_with_side_param_80abe3c0(actor));
    mole.set_spawned_id(spawned);
    platform::in_frame(rel(0x80AB_E630u32), || monty_mole_manhole_try_copy_target_center_80abe630(actor));
    let side = if act.facing() != 0 {
        1
    } else {
        0
    };
    platform::in_frame(rel(0x80AB_E4A0u32), || monty_mole_manhole_place_child_from_hand_80abe4a0(actor, side, 0));
    mole.set_follow_child(1);
    act.set_action_state(1);
}

/// Runs one Attack step (throw_4): follows the grab clip; while the clip is early it keeps the
/// child attached, and once the clip reaches its last frame it starts a 10 frame timer and moves to
/// Disappear.
///
/// # Original
/// - Ghidra: `FUN_80abef90` at `0x80ABEF90` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abef90_FUN_80abef90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Reads the `+0x588` clip frame, either re-seats the child (frames below
/// `47.0`) or updates its flags, and switches to `0x80B75818` after the
/// 10-frame timer.
///
/// # Safety
/// The clip holders and the child handle must be usable.
///
/// # Confidence
/// medium - the frame compare and both branches are literal; the two engine
/// queries and the child writes are inferred from their position.
pub unsafe fn da_en_manhole_choropu_execute_state_attack(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    call1(vmethod(mole.body_addr() as usize, 0, 0x1C), mole.body_addr());
    call1(D_BG_CTR_CALC, mole.bg_ctr_addr());
    platform::in_frame(rel(0x80AB_DDC0u32), || monty_mole_manhole_try_swap_bg_ctr_for_cc_once_80abddc0(actor));
    let side = if act.facing() != 0 {
        1
    } else {
        0
    };

    if (act.action_state() as i32) == 1 {
        mole.set_follow_child(0);
        let frame = call1_ret_f32(BANM_GET_FRAME, mole.anim_addr()) as f64;
        if ro_f32(F_47) as f64 <= frame {
            let reached = call2_f64(
                FANM_CHECK_FRAME,
                ro_f32(F_47) as f64,
                mole.anim_addr(),
            );
            if reached == 0 {
                if call1(FANM_IS_STOP, mole.anim_addr()) != 0 {
                    mole.set_timer(10 as i32);
                    act.set_action_state(2);
                }
            } else {
                platform::in_frame(rel(0x80AB_E4A0u32), || monty_mole_manhole_place_child_from_hand_80abe4a0(actor, side, 1));
                platform::in_frame(rel(0x80AB_E450u32), || monty_mole_manhole_set_child_flag_434_and_word_454_80abe450(actor, side));
            }
        } else {
            platform::in_frame(rel(0x80AB_E4A0u32), || monty_mole_manhole_place_child_from_hand_80abe4a0(actor, side, 0));
            mole.set_follow_child(1);
        }
    } else if (act.action_state() as i32) == 2 {
        let remaining = mole.timer() - 1;
        mole.set_timer(remaining);
        if remaining < 1 {
            switch_state(actor, rel(STATE_DISAPPEAR));
        }
    }
}

/// Enters the Disappear state: binds the throw_5 clip and sets the descent speed, gravity and
/// target speed.
///
/// # Original
/// - Ghidra: `FUN_80abf0e0` at `0x80ABF0E0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abf0e0_FUN_80abf0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Applies the `1.2` clip rate, writes `+0xE8..+0xF0 = (0, 0.75, 0)`,
/// `+0xF4..+0xFC = (0, 5, 0)`, `+0x114 = -0.1875` and clears `+0x6EC`.
///
/// # Safety
/// The model and both holders must be bound.
///
/// # Confidence
/// high - every string, call, constant and store is literal.
pub unsafe fn da_en_manhole_choropu_initialize_state_disappear(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let body = DBaseActor::at(actor);
    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x544) as u32,
        rel(STR_THROW_5) as u32,
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        mole.anim_addr(),
        mole.body_addr(),
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1_2) as f64,
        mole.anim_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        mole.body_addr(),
        mole.anim_addr(),
    );
    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_0_75));
    body.speed().set_z(ro_f32(F_0));
    body.set_gravity(ro_f32(F_NEG_0_1875));
    body.speed_target().set_x(ro_f32(F_0));
    body.speed_target().set_y(ro_f32(F_5));
    body.speed_target().set_z(ro_f32(F_0));
    mole.set_landed(0);
}

/// Runs one Disappear step (throw_5): drops toward the ground, snaps to it on landing, plays the
/// landing smoke effect and sound, and moves to Hide.
///
/// # Original
/// - Ghidra: `FUN_80abf1a0` at `0x80ABF1A0` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abf1a0_FUN_80abf1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Clamps `+0xB0`, may release `+0x148`/`+0x608`, and on the final descent
/// raises the `Wm_en_landsmoke` effect, plays sound `0x221` and switches to
/// `0x80B756D8`.
///
/// # Safety
/// The clip holders, the effect system and the physics helpers must be usable.
///
/// # Confidence
/// medium - every branch and store is literal; the six-word smoke argument
/// block mixes the `+0x5FC` word with two image floats whose roles are inferred.
pub unsafe fn da_en_manhole_choropu_execute_state_disappear(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(vmethod(mole.body_addr() as usize, 0, 0x1C), mole.body_addr());
    call1(D_BG_CTR_CALC, mole.bg_ctr_addr());
    platform::in_frame(rel(0x80AB_DDC0u32), || monty_mole_manhole_try_swap_bg_ctr_for_cc_once_80abddc0(actor));

    let limit = ro_f32(F_14) + mole.ground_y();
    if limit <= body.pos().y() && mole.landed() == 0 {
        body.pos().set_y(limit);
        mole.set_landed(1);
        body.set_fall_speed_limit(ro_f32(F_NEG_2));
    }
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    if mole.landed() != 0 {
        call1(D_BASE_ACTOR_CALC_FALL_SPEED, actor as u32);
    }

    let base = mole.ground_y();
    if !(body.pos().y() <= base)
        || mole.landed() == 0
    {
        if body.pos().y() <= ro_f32(F_4) + base
            && mole.unk_524() == 0
        {
            call1(D_CC_RELEASE, act.cc().addr);
            call1(D_BG_CTR_ENTRY, mole.bg_ctr_addr());
            mole.set_unk_6fc(0 as i32);
        }
    } else {
        body.pos().set_y(base);
        if call1(FANM_IS_STOP, mole.anim_addr()) != 0 {
            let mut origin = GuestLocal::new([0u32; 3]);
            origin[0] = mole.smoke_origin_x().to_bits();
            origin[1] = (ro_f32(F_19) + base).to_bits();
            origin[2] = platform::read_u32(rel(W120_DAT_80B30168));
            let mut scale = GuestLocal::new([platform::read_u32(rel(W120_DAT_80B30120)); 3]);
            call5(
                M_EF_CREATE_EFFECT,
                rel(STR_WM_EN_LANDSMOKE_S) as u32,
                0,
                origin.as_mut_ptr() as u32,
                0,
                scale.as_mut_ptr() as u32,
            );
            let mut sound_position = GuestLocal::new([0u32; 5]);
            let sound_object = platform::read_u32(ENEMY_SOUND);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                sound_position.as_mut_ptr() as u32,
                body.pos().addr,
            );
            call4(
                SND_OBJCT_CMN_EMY_START_SOUND,
                sound_object,
                0x221,
                sound_position.as_mut_ptr() as u32,
                0,
            );
            switch_state(actor, rel(STATE_HIDE));
        }
    }
}

/// Per-frame hook: runs one unnamed update call on the actor and, while the follow flag is set,
/// re-seats the child.
///
/// # Original
/// - Ghidra: `FUN_80abf650` at `0x80ABF650` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abf650_FUN_80abf650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Calls `0x800A81E0` and, when `+0x704 != 0`, [`monty_mole_manhole_place_child_from_hand_80abe4a0`] with mode `0`.
///
/// # Safety
/// The actor and the child handle must be live.
///
/// # Confidence
/// medium - the guard and the call are literal; `0x800A81E0` has no
/// established name.
pub unsafe fn da_en_manhole_choropu_execute_state_eat_in(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    call1(W120_FN_800A81E0, actor as u32);
    if mole.follow_child() != 0 {
        let side = if act.facing() != 0 {
            1
        } else {
            0
        };
        platform::in_frame(rel(0x80AB_E4A0u32), || monty_mole_manhole_place_child_from_hand_80abe4a0(actor, side, 0));
    }
}


/// Registers the ten states of the class (Hide, AppearLittle, Search, AppearFull, Attack,
/// Disappear, and the death, eat and ice states) with their names, vtables and callbacks.
///
/// # Original
/// - Ghidra: `FUN_80abfa90` at `0x80ABFA90` (2,028 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abfa90_FUN_80abfa90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates ten `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - ten `daEnManholeChoropu_c::StateID_*` strings, truncated by the
/// export but distinct.
pub unsafe fn register_manhole_choropu_states() {
    register_state(
        rel(0x80B7_56C8),
        rel(STATE_HIDE_2 as usize),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_HIDE as usize), // s__daEnManholeChoropu_c__StateID_H_ + 1
        rel(0x80B5_86BC),
        rel(0x80B5_8390),
        rel(0x80AC_0280),
        None,
    );
    register_state(
        rel(0x80B7_5708),
        rel(STATE_APPEAR_LITTLE as usize),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_APPEAR_ as usize), // StateID_Ap_
        rel(0x80B5_86BC),
        rel(0x80B5_83B4),
        rel(0x80AC_0280),
        None,
    );
    register_state(
        rel(0x80B7_5748),
        rel(STATE_SEARCH_2 as usize),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_SEARCH as usize), // StateID_Se_
        rel(0x80B5_86BC),
        rel(0x80B5_83D8),
        rel(0x80AC_0280),
        None,
    );
    register_state(
        rel(0x80B7_5788),
        rel(STATE_APPEAR_FULL_2 as usize),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_APPEAR__2 as usize), // StateID_Ap_ (second)
        rel(0x80B5_86BC),
        rel(0x80B5_83FC),
        rel(0x80AC_0280),
        None,
    );
    register_state(
        rel(0x80B7_57C8),
        rel(STATE_ATTACK_2 as usize),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_ATTACK as usize), // StateID_At_
        rel(0x80B5_86BC),
        rel(0x80B5_8420),
        rel(0x80AC_0280),
        None,
    );
    register_state(
        rel(0x80B7_5808),
        rel(STATE_DISAPPEAR_2 as usize),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_DISAPPE as usize), // StateID_Di_
        rel(0x80B5_86BC),
        rel(0x80B5_8444),
        rel(0x80AC_0280),
        None,
    );
    register_state(
        rel(0x80B7_5848),
        rel(0x80B7_5854),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_DIE_FAL as usize), // StateID_Di_ (death variant)
        rel(0x80B5_8688),
        rel(0x80B5_8468),
        rel(0x80AC_02E0),
        Some(call0_ret_u32(rel(0x80AC_0370))),
    );
    register_state(
        rel(0x80B7_5888),
        rel(0x80B7_5894),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_DIE_FUM as usize), // StateID_Di_
        rel(0x80B5_8688),
        rel(0x80B5_848C),
        rel(0x80AC_02E0),
        Some(call0_ret_u32(rel(0x80AC_0360))),
    );
    register_state(
        rel(0x80B7_58C8),
        rel(0x80B7_58D4),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_EAT_IN as usize), // StateID_Ea_
        rel(0x80B5_8688),
        rel(0x80B5_84B0),
        rel(0x80AC_02E0),
        Some(call0_ret_u32(rel(0x80AC_0350))),
    );
    register_state(
        rel(0x80B7_5908),
        rel(0x80B7_5914),
        rel(STR_DA_EN_MANHOLE_CHOROPU_C_STATE_ID_ICE as usize), // StateID_Ic_
        rel(0x80B5_8688),
        rel(0x80B5_84D4),
        rel(0x80AC_02E0),
        Some(call0_ret_u32(rel(0x80AC_0340))),
    );
}

/// Normalises a state descriptor: clears it through the state destructor and deletes it when the
/// mode is positive. Returns the same pointer.
///
/// # Original
/// - Ghidra: `FUN_80ac0280` at `0x80AC0280` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0280_FUN_80ac0280.c`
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
pub unsafe fn s_f_state_id_da_en_manhole_choropu_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Same behaviour as s_f_state_id_da_en_manhole_choropu_destruct.
///
/// # Original
/// - Ghidra: `FUN_80ac02e0` at `0x80AC02E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac02e0_FUN_80ac02e0.c`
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
/// Same as [`s_f_state_id_da_en_manhole_choropu_destruct`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`s_f_state_id_da_en_manhole_choropu_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_manhole_choropu_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns a fixed descriptor pointer.
///
/// # Original
/// - Ghidra: `FUN_80ac0340` at `0x80AC0340` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0340_FUN_80ac0340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80358004_80ac0340() -> u32 {
    0x8035_8004
}

/// Returns a fixed descriptor pointer.
///
/// # Original
/// - Ghidra: `FUN_80ac0350` at `0x80AC0350` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0350_FUN_80ac0350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358084`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80358084_80ac0350() -> u32 {
    0x8035_8084
}

/// Returns a fixed descriptor pointer.
///
/// # Original
/// - Ghidra: `FUN_80ac0360` at `0x80AC0360` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0360_FUN_80ac0360.c`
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
pub unsafe fn return_data_80357bb4_80ac0360() -> u32 {
    0x8035_7BB4
}

/// Returns a fixed descriptor pointer.
///
/// # Original
/// - Ghidra: `FUN_80ac0370` at `0x80AC0370` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0370_FUN_80ac0370.c`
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
pub unsafe fn return_data_80357bf4_80ac0370() -> u32 {
    0x8035_7BF4
}

/// Walks the child chain of an object and returns the object whose child reports ready.
///
/// # Original
/// - Ghidra: `FUN_80ac0460` at `0x80AC0460` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0460_FUN_80ac0460.c`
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
pub unsafe fn monty_mole_manhole_find_node_before_child_with_true_vfunc_0c_80ac0460(node: usize) -> usize {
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

/// Compares the part of this object's type name after its last colon with the given name. Returns
/// true when they match.
///
/// # Original
/// - Ghidra: `FUN_80ac0540` at `0x80AC0540` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0540_FUN_80ac0540.c`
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
/// Both strings must be NUL-terminated; the export does not check the
/// `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_manhole_choropu_is_same_name(name_object: usize, other: usize) -> bool {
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

/// Deleting-destructor forwarder for one of the class's secondary bases.
///
/// # Original
/// - Ghidra: `FUN_80ac0600` at `0x80AC0600` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0600_FUN_80ac0600.c`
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
pub unsafe fn s_f_state_id_da_en_manhole_choropu_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Deleting-destructor forwarder for the second secondary base.
///
/// # Original
/// - Ghidra: `FUN_80ac0630` at `0x80AC0630` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0630_FUN_80ac0630.c`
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
pub unsafe fn s_f_state_id_da_en_manhole_choropu_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// ---------------------------------------------------------------------------
// 101. `daEnManholeChoropu_c` model and throw block (`0x80ABD750..0x80ABF650`)
// ---------------------------------------------------------------------------
//
// One contiguous run of the `0x80AB0000` bucket. `register_manhole_choropu_states`
// (`0x80ABFA90`, translated in an earlier wave) already names the class and its
// ten states, so the descriptors this run passes to the vtable slot `+0xD4` can
// be tied to real state names:
//
//   0x80B756D8 = `StateID_Hide` entry          (record 0x80B756C8)
//   0x80B75718 = `StateID_AppearLittle` entry  (record 0x80B75708)
//   0x80B75758 = `StateID_Search` entry        (record 0x80B75748)
//   0x80B75798 = `StateID_AppearFull` entry    (record 0x80B75788)
//   0x80B757D8 = `StateID_Attack` entry        (record 0x80B757C8)
//   0x80B75818 = `StateID_Disappear` entry     (record 0x80B75808)
//
// Each fState record is 0x40 bytes and the registration hands the engine the
// `record + 0x10` word, which is exactly the pointer the state switch uses.
//
// The actor is `0x710` bytes: class vtable at `+0x60`, an animation holder at
// `+0x528`, the model resource at `+0x544`, the body matrix holder at `+0x548`,
// the clip-blend sub-object at `+0x588` (own vtable `0x80B330E0`), the effect
// driver at `+0x608`, the cached spawn point at `+0x6F0`, the throw target
// index at `+0x5F4`, the spawned object handle at `+0x5F0` and the throw phase
// word at `+0x360`. The five "throw" clips (`throw_1..throw_5`) are the
// arm-spanner attacks; `0x80ABE8B0..0x80ABF1A0` are their entry/step pairs.
//
// The bodies recover the actor from the `0x802DCD74` section prologue fragment
// where the export lost the argument; `0x802DCDC0` is the matching epilogue and
// is not a call.

/// Factory: allocates the actor, runs the enemy base constructor, installs the class vtable, and
/// constructs the heap, body model, animation, and background parts. Returns the actor or zero.
///
/// # Original
/// - Ghidra: `FUN_80abd750` at `0x80ABD750` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abd750_FUN_80abd750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Installs class vtable `0x80B580F8` at `+0x60`, initialises the holder at
/// `+0x528`, clears `+0x544`, resets the matrix holder `+0x548`, installs the
/// blend sub-object at `+0x588` (vtable `0x80B330E0`) and resets `+0x608`.
///
/// # Safety
/// The allocator, the base constructor and the three holder initialisers must
/// be usable.
///
/// # Confidence
/// medium - the sizes and stores are literal; the roles of `0x80069020`,
/// `0x80169CD0` and `0x80168D10` are inferred from the binder that follows.
pub unsafe fn da_en_manhole_choropu_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x710) as usize;
    let mole = DaEnManholeChoropu::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W120_VTABLE_80B580F8) as u32);
        call1(D_HEAP_ALLOCATOR_CT, mole.heap_addr());
        mole.set_res_file(0);
        call1(MDL_CT, mole.body_addr());
        call1(FANM_CT, mole.anim_addr());
        platform::write_u32(mole.anim_addr() as usize, rel(W120_VTABLE_80B330E0) as u32);
        call1(D_BG_CTR_CT, mole.bg_ctr_addr());
    }
    actor
}

/// Loads choropoo.brres into a new frame heap, creates the body model and the walk clip, and
/// adjusts the heap.
///
/// # Original
/// - Ghidra: `FUN_80abd950` at `0x80ABD950` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abd950_FUN_80abd950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Resets and re-arms the holder at `+0x528`, stores the model resource at
/// `+0x544`, binds model id `0x20` to the body holder `+0x548` and the `walk`
/// animation to the blend holder `+0x588`.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be usable.
///
/// # Confidence
/// high - both asset strings, the clip name and all six calls are literal.
pub unsafe fn monty_mole_manhole_create_body_model_80abd950(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        mole.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_CHOROPOO) as u32,
        rel(STR_G3D_CHOROPOO_BRRES) as u32,
    );
    mole.set_res_file(resource);

    let model = call2(
        RES_FILE_GET_RES_MDL,
        (actor + 0x544) as u32,
        rel(STR_CHOROPOO) as u32,
    );
    let mut model_slot = GuestLocal::new([model]);
    call6(
        MDL_CREATE,
        mole.body_addr(),
        model_slot.as_mut_ptr() as u32,
        mole.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, mole.body_addr());

    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x544) as u32,
        rel(STR_WALK) as u32,
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call5(
        ANM_CHR_CREATE,
        mole.anim_addr(),
        model_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        mole.heap_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, mole.heap_addr());
}

/// Delete hook: when the owning scene handle no longer matches, runs the release slot of the body
/// model and the animation. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_80abdb00` at `0x80ABDB00` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdb00_FUN_80abdb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; owner word at `+0x53C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// On a mismatch runs the `+0x10` slot of the holders at `+0x548` and `+0x588`.
///
/// # Safety
/// Both holders must hold objects whose `+0x10` slot is callable.
///
/// # Confidence
/// medium - the compare and both virtual calls are literal; `0x8016A5D0` is
/// inferred to be the current scene handle from the door sibling
/// [`reverse_release_holders_on_owner_change_80af5280`], which uses the identical idiom.
pub unsafe fn da_en_manhole_choropu_do_delete(actor: usize) -> u32 {
    let mole = DaEnManholeChoropu::at(actor);
    let scene = call0_ret_u32(M_ALLOCATOR_DUMMY_HEAP_GET_INSTANCE);
    if mole.unk_53c() != scene {
        call1(vmethod(mole.body_addr() as usize, 0, 0x10), mole.body_addr());
        call1(vmethod(mole.anim_addr() as usize, 0, 0x10), mole.anim_addr());
    }
    1
}

/// Rebuilds the body transform from the position, the three angles and the scale, and applies it to
/// the body model.
///
/// # Original
/// - Ghidra: `FUN_80abdb70` at `0x80ABDB70` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdb70_FUN_80abdb70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and the three holder calls at `+0x548`.
///
/// # Safety
/// The holder at `+0x548` and the matrix scratch at `+0x7C` must be valid.
///
/// # Confidence
/// high - the position/angle reads, the matrix calls and the three holder
/// calls are all explicit.
pub unsafe fn monty_mole_manhole_apply_body_transform_80abdb70(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut rotation = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    // observed: 0x80064AF0 converts the world position + rotation into the
    // scratch pair the matrix builder consumes.
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    // observed: the middle angle goes to 0x8016EDD0, the first to 0x8016ECB0
    // and the third to 0x8016EEF0.
    let mut middle = GuestLocal::new([rotation[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle.as_mut_ptr() as u32,
    );
    let mut first = GuestLocal::new([rotation[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first.as_mut_ptr() as u32,
    );
    let mut third = GuestLocal::new([rotation[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, mole.body_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, mole.body_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, mole.body_addr(), 0);
}

/// Reads the world position of the manhole node in the body model and stores it as the spawn point.
///
/// # Original
/// - Ghidra: `FUN_80abdc50` at `0x80ABDC50` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdc50_FUN_80abdc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; body holder `+0x548`.
///
/// # Side effects
/// Writes the translation of the `manhole` node into `+0x6F0..+0x6F8`.
///
/// # Safety
/// The body holder must be bound and the node lookup must return a frame.
///
/// # Confidence
/// medium - the lookup, the `+0xC` frame word and the extraction are literal;
/// the `+0xC` field is only established as the node frame by its use.
pub unsafe fn monty_mole_manhole_store_manhole_node_pos_80abdc50(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let mut holder = GuestLocal::new([call1(BMDL_GET_RES_MDL, mole.body_addr())]);
    let node = call2(
        RES_MDL_GET_RES_NODE,
        holder.as_mut_ptr() as u32,
        rel(STR_MANHOLE) as u32,
    ) as usize;
    let frame = if node == 0 {
        0
    } else {
        MdlNode::at(node).index()
    };
    let mut matrix = GuestLocal::new([0u32; 15]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        mole.body_addr(),
        frame,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as u32,
        mole.spawn_pos().addr,
    );
}

/// Reads the world matrix of the arm spanner node for the current side (left or right hand) into
/// the hand matrix.
///
/// # Original
/// - Ghidra: `FUN_80abdcc0` at `0x80ABDCC0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdcc0_FUN_80abdcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Copies the `arm_spanner_right` frame for side `0` and
/// `arm_spanner_left` for any other side into `+0x5C0..+0x5C8`.
///
/// # Safety
/// The body holder must be bound.
///
/// # Confidence
/// medium - the two names and the side test are literal; the `+0xC` node
/// frame is inferred from the sibling [`monty_mole_manhole_store_manhole_node_pos_80abdc50`].
pub unsafe fn monty_mole_manhole_copy_arm_spanner_matrix_80abdcc0(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let mut holder = GuestLocal::new([call1(BMDL_GET_RES_MDL, mole.body_addr())]);
    let name = if act.facing() != 0 {
        rel(STR_ARM_SPANNER_LEFT)
    } else {
        rel(STR_ARM_SPANNER_RIGHT)
    };
    let node = call2(
        RES_MDL_GET_RES_NODE,
        holder.as_mut_ptr() as u32,
        name as u32,
    ) as usize;
    let frame = if node == 0 {
        0
    } else {
        MdlNode::at(node).index()
    };
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        mole.body_addr(),
        frame,
        mole.hand_mtx().addr,
    );
}

/// On the first hide request, when the actor is not solid and not yet armed, releases the
/// background part, enters the collision part, sets its height to 11.5 and marks the actor armed.
///
/// # Original
/// - Ghidra: `FUN_80abddc0` at `0x80ABDDC0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abddc0_FUN_80abddc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// When `+0x524 == 0` and `+0x6FC == 0` it calls `0x8007F950(+0x608)`,
/// `0x8008C330(+0x148)`, writes `+0x168 = 11.5` and sets `+0x6FC = 1`.
///
/// # Safety
/// The actor must be live and both subsystems usable.
///
/// # Confidence
/// high - the guard, the two calls and the two stores are literal.
pub unsafe fn monty_mole_manhole_try_swap_bg_ctr_for_cc_once_80abddc0(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    if mole.unk_524() == 0 && mole.unk_6fc() == 0 {
        call1(D_BG_CTR_RELEASE, mole.bg_ctr_addr());
        call1(D_CC_ENTRY, act.cc().addr);
        act.cc().set_unk_20(ro_f32(F_11_5));
        mole.set_unk_6fc(1 as i32);
    }
}

/// Collision callback: routes the contact to the normal Yoshi hit check or to the death-info
/// handler, depending on the kind it reports.
///
/// # Original
/// - Ghidra: `FUN_80abdef0` at `0x80ABDEF0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdef0_FUN_80abdef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: shape/owner word, forwarded unchanged.
/// - `second`: contact word, forwarded in the `kind == 0` branch.
/// - `third`: contact record; its `+4` word is used in the `kind == 1` branch.
///
/// # Side effects
/// Calls `0x80095C80` for kind `0` and `0x800A0FB0(first, third[1])` for kind
/// `1`; other kinds do nothing.
///
/// # Safety
/// `third` must be readable when the kind is `1`.
///
/// # Confidence
/// medium - the dispatch is literal; the two callees and the record word have
/// no established names.
pub unsafe fn da_en_manhole_choropu_normal_vs_yoshi_hit_check(first: u32, second: u32, third: usize) {
    let extra = platform::read_u32(third + 4);
    let kind = crate::platform::call4(D_EN_ENFUMI_CHECK, first, second, third as u32, 0);
    if kind == 0 {
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, first, second, third as u32);
    } else if kind == 1 {
        call2(D_EN_SET_DEATH_INFO_YOSHI_FUMI, first, extra);
    }
}

/// Returns the number of the nearest active player that is in front of the actor on its facing
/// side, or -1 when none qualifies.
///
/// # Original
/// - Ghidra: `FUN_80abdf80` at `0x80ABDF80` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdf80_FUN_80abdf80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; side byte at `+0x348`.
///
/// # Returns
/// The `+0x6C` number of the nearest qualifying player, or `-1` when none
/// qualifies.
///
/// # Side effects
/// Four player lookups and one virtual call per qualifying candidate.
///
/// # Safety
/// The player table and each player's vtable must be valid.
///
/// # Confidence
/// medium - the loop, the bit mask and both signed comparisons are literal; the
/// export drops the receiver of the vtable `+0x6C` call and its `GQR0`/`ldexpf`
/// lines are paired-single artefacts that do not reach the comparisons.
pub unsafe fn monty_mole_manhole_find_nearest_front_player_80abdf80(actor: usize) -> i32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut best = read_f32(rel(W120_DAT_80B30114));
    let mut found = -1i32;
    let mut slot = 0u32;
    while slot < 4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot) as usize;
        if player != 0
            && (platform::read_u8(W120_DAT_80429CA8) as u32 & ((1u64 << ((slot & 0xFF) & 63)) as u32)) != 0
        {
            let dx = ManholePlayer::at(player).pos_x() - body.pos().x();
            let in_front = if act.facing() == 0 {
                dx >= 0.0
            } else {
                dx <= 0.0
            };
            let distance = dx.abs();
            if in_front && distance < best {
                let vtable = ManholePlayer::at(player).vtable() as usize;
                // observed: the export prints this virtual call without its
                // receiver; the player object is forwarded here.
                let number = call1(
                    platform::read_u32(vtable + 0x6C) as usize,
                    player as u32,
                ) as usize;
                found = platform::read_u8(number) as i8 as i32;
                best = distance;
            }
        }
        slot += 1;
    }
    found
}

/// Spawns effect 0x177 at the spawn point, records the actor as its owner when empty, and returns
/// its id.
///
/// # Original
/// - Ghidra: `FUN_80abe0b0` at `0x80ABE0B0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe0b0_FUN_80abe0b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Returns
/// The spawned object's first word, or `0` when the spawn failed.
///
/// # Side effects
/// Records `actor + 0` in the object's `+0x444` owner slot when it is empty.
///
/// # Safety
/// The actor must be live and the effect system available.
///
/// # Confidence
/// medium - the id, the owner store and the return are literal; the export
/// extracts the `+0x5C0` translation into a scratch buffer it never reads and
/// passes the cached `+0x6F0` point instead, which is kept as observed.
pub unsafe fn monty_mole_manhole_construct_actor_177_at_spawn_pos_80abe0b0(actor: usize) -> u32 {
    let mole = DaEnManholeChoropu::at(actor);
    let fbase = FBase::at(actor);
    let mut translation = GuestLocal::new([0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        mole.hand_mtx().addr,
        translation.as_mut_ptr() as u32,
    );
    let spawned = call5(
        D_ACTOR_CONSTRUCT,
        0x177,
        0,
        mole.spawn_pos().addr,
        0,
        0,
    ) as usize;
    if spawned == 0 {
        return 0;
    }
    if ManholeChild::at(spawned).unk_444() == 0 {
        ManholeChild::at(spawned).set_unk_444(fbase.id());
    }
    ManholeChild::at(spawned).id()
}

/// Positions the child object from the actor's angles, the spawn point and the given offset triple,
/// and sets its side and follow flags.
///
/// # Original
/// - Ghidra: `FUN_80abe130` at `0x80ABE130` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe130_FUN_80abe130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
/// - `offset`: three words copied to the child's `+0xE8..+0xF0`.
///
/// # Side effects
/// Lazy-initialises the `+0x30`..`+0x34` angle constants, writes the child's
/// roll, position, `+0x410` flag, `+0x454` side and the `+0xE8` triple.
///
/// # Safety
/// The child handle at `+0x700` must be resolvable and `offset` readable.
///
/// # Confidence
/// medium - every read and store is literal; the constant offset triple and
/// the child field roles are inferred, and the second `0x8016F130` extraction
/// is unused in the export.
pub unsafe fn monty_mole_manhole_place_child_and_set_its_speed_80abe130(actor: usize, offset: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if platform::read_u8(rel(W120_DAT_80B75948)) == 0 {
        platform::write_u32(rel(W120_DAT_80B75950), platform::read_u32(rel(W120_DAT_80B30118)));
        platform::write_u32(rel(W120_DAT_80B75954), platform::read_u32(rel(W120_DAT_80B30118)));
        platform::write_u32(rel(W120_DAT_80B75958), platform::read_u32(rel(W120_DAT_80B3011C)));
        platform::write_u32(rel(W120_DAT_80B7595C), platform::read_u32(rel(W120_DAT_80B30118)));
        platform::write_u8(rel(W120_DAT_80B75948), 1);
    }
    let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, mole.child_id()) as usize;
    if child == 0 {
        return;
    }

    // observed: the first and third angle are rewritten with their own value;
    // only the middle angle changes.
    let yaw = ManholeChild::at(child).unk_100();
    let roll = ManholeChild::at(child).unk_104();
    ManholeChild::at(child).set_unk_100(yaw);
    ManholeChild::at(child).set_unk_102((body.angle().y() as u16));
    ManholeChild::at(child).set_unk_104(roll);

    let mut matrix = GuestLocal::new([0u32; 15]);
    let mut middle = GuestLocal::new([(body.angle().y() as u16)]);
    call2(
        M_MTX_YROT_S,
        matrix.as_mut_ptr() as u32,
        middle.as_mut_ptr() as u32,
    );
    let mut first = GuestLocal::new([ManholeChild::at(child).unk_100()]);
    call2(
        M_MTX_XROT_M,
        matrix.as_mut_ptr() as u32,
        first.as_mut_ptr() as u32,
    );

    let mut offset_matrix = GuestLocal::new([0u32; 15]);
    call4_f64x3(
        PSMTX_TRANS,
        ro_f32(F_1) as f64,
        ro_f32(F_1) as f64,
        ro_f32(F_0) as f64,
        offset_matrix.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        matrix.as_mut_ptr() as u32,
        offset_matrix.as_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut composed = GuestLocal::new([0f32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as u32,
        composed.as_mut_ptr() as u32,
    );
    // observed: the export extracts the `+0x5C0` translation into a buffer it
    // then ignores; the position below uses the composed matrix only.
    let mut unused = GuestLocal::new([0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        mole.hand_mtx().addr,
        unused.as_mut_ptr() as u32,
    );

    ManholeChild::at(child).set_pos_x(mole.spawn_pos().x() + composed[0]);
    ManholeChild::at(child).set_pos_y(mole.spawn_pos().y() + composed[1]);
    ManholeChild::at(child).set_pos_z(mole.spawn_pos().z() + composed[2]);
    ManholeChild::at(child).set_unk_410(1);
    let side = if act.facing() != 0 {
        1
    } else {
        0
    };
    ManholeChild::at(child).set_unk_454(side);
    ManholeChild::at(child).set_unk_e8(platform::read_u32(offset));
    ManholeChild::at(child).set_unk_ec(platform::read_u32(offset + 4));
    ManholeChild::at(child).set_unk_f0(platform::read_u32(offset + 8));
}

/// Positions the child with the fixed offset (0, 1.5, 2).
///
/// # Original
/// - Ghidra: `FUN_80abe2d0` at `0x80ABE2D0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe2d0_FUN_80abe2d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Calls [`monty_mole_manhole_place_child_and_set_its_speed_80abe130`] with the `0x80B300F4`, `0x80B30120`, `0x80B30124`
/// words.
///
/// # Safety
/// The child handle at `+0x700` must be resolvable.
///
/// # Confidence
/// high - the two identical local triples and the single call are literal.
pub unsafe fn monty_mole_manhole_place_child_with_const_speed_80abe2d0(actor: usize) {
    let mut offset = GuestLocal::new([
        ro_u32(F_0),
        platform::read_u32(rel(W120_DAT_80B30120)),
        platform::read_u32(rel(W120_DAT_80B30124)),
    ]);
    platform::in_frame(rel(0x80AB_E130u32), || monty_mole_manhole_place_child_and_set_its_speed_80abe130(actor, offset.as_mut_ptr() as usize));
}

/// Positions the child with an offset chosen from the sign of the actor's X speed.
///
/// # Original
/// - Ghidra: `FUN_80abe320` at `0x80ABE320` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe320_FUN_80abe320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Calls [`monty_mole_manhole_place_child_and_set_its_speed_80abe130`] with `+0xE8` `== 0`, `> 0` or `< 0` selecting the
/// `+0x30` word and the x partner; the z word is always
/// `0x80B30124` (`2.0`).
///
/// # Safety
/// The child handle at `+0x700` must be resolvable.
///
/// # Confidence
/// high - the three-way compare and the three constant words are literal; the
/// export's fourth local is a dead stack store.
pub unsafe fn monty_mole_manhole_place_child_with_speed_by_speed_x_sign_80abe320(actor: usize) {
    let body = DBaseActor::at(actor);
    let height = body.speed().x();
    let zero = ro_f32(F_0);
    let (x, y);
    if height <= zero {
        if zero <= height {
            x = zero.to_bits();
            y = platform::read_u32(rel(W120_DAT_80B3010C));
        } else {
            x = ro_u32(F_NEG_2);
            y = platform::read_u32(rel(W120_DAT_80B30120));
        }
    } else {
        x = platform::read_u32(rel(W120_DAT_80B30124));
        y = platform::read_u32(rel(W120_DAT_80B30120));
    }
    let offset = GuestLocal::new([x, y, platform::read_u32(rel(W120_DAT_80B30124))]);
    platform::in_frame(rel(0x80AB_E130u32), || monty_mole_manhole_place_child_and_set_its_speed_80abe130(actor, offset.as_ptr() as usize));
}

/// Spawns effect 0x174 (plus the side) at the hand matrix's translation, records the actor as its
/// owner when empty, and returns its id.
///
/// # Original
/// - Ghidra: `FUN_80abe3c0` at `0x80ABE3C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe3c0_FUN_80abe3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; side byte at `+0x348`.
///
/// # Returns
/// The spawned object's first word, or `0` when the spawn failed.
///
/// # Side effects
/// Records `actor + 0` in the object's `+0x444` owner slot when it is empty.
///
/// # Safety
/// The actor must be live and the effect system available.
///
/// # Confidence
/// medium - the translation, the side-dependent id and the owner store are
/// literal; the two effect ids have no established meaning.
pub unsafe fn monty_mole_manhole_construct_actor_174_at_hand_with_side_param_80abe3c0(actor: usize) -> u32 {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let fbase = FBase::at(actor);
    let side = act.facing();
    let mut translation = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        mole.hand_mtx().addr,
        translation.as_mut_ptr() as u32,
    );
    let spawned = call5(
        D_ACTOR_CONSTRUCT,
        0x174,
        (side as u32) + 0x10,
        translation.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    if spawned == 0 {
        return 0;
    }
    if ManholeChild::at(spawned).unk_444() == 0 {
        ManholeChild::at(spawned).set_unk_444(fbase.id());
    }
    ManholeChild::at(spawned).id()
}

/// Marks the child as active and stores the given side value in it.
///
/// # Original
/// - Ghidra: `FUN_80abe450` at `0x80ABE450` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe450_FUN_80abe450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; child handle at `+0x5F0`.
/// - `value`: word stored at the child's `+0x454`.
///
/// # Side effects
/// Writes `1` to `+0x434` and `value` to `+0x454` of the child.
///
/// # Safety
/// The handle at `+0x5F0` must be resolvable.
///
/// # Confidence
/// high - the guard and the two stores are the whole body.
pub unsafe fn monty_mole_manhole_set_child_flag_434_and_word_454_80abe450(actor: usize, value: u32) {
    let mole = DaEnManholeChoropu::at(actor);
    let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, mole.spawned_id()) as usize;
    if child != 0 {
        ManholeChild::at(child).set_unk_434(1);
        ManholeChild::at(child).set_unk_454(value);
    }
}

/// Positions the child from the actor's angles and hand offset; the value argument selects the
/// offset triple and the mode argument selects whether the actor's middle angle is copied.
///
/// # Original
/// - Ghidra: `FUN_80abe4a0` at `0x80ABE4A0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe4a0_FUN_80abe4a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; the incoming `r4` word of the export's
///   `0x802DCD74` pair is the `value` argument.
/// - `value`: copied to the child's `+0x454`; `0` selects the `(-2, 4, 0)`
///   offset triple, any other value `(1, 1, 0)`.
/// - `mode`: `0` copies the actor's `+0x102` roll to the child, any other value
///   clears the child's roll.
///
/// # Side effects
/// Writes the child's three angles, its position and `+0x454`.
///
/// # Safety
/// The child handle at `+0x5F0` must be resolvable.
///
/// # Confidence
/// medium - the stores and the two offset triples are visible, but the export
/// drops the arguments of `0x801C0BD0` in the `value == 0` branch and its
/// stack locals are the recovered arguments.
pub unsafe fn monty_mole_manhole_place_child_from_hand_80abe4a0(actor: usize, value: u32, mode: i32) {
    let mole = DaEnManholeChoropu::at(actor);
    let body = DBaseActor::at(actor);
    let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, mole.spawned_id()) as usize;
    if child == 0 {
        return;
    }
    ManholeChild::at(child).set_unk_454(value);

    let yaw = ManholeChild::at(child).unk_100();
    let roll = ManholeChild::at(child).unk_104();
    let middle = if mode == 0 {
        (body.angle().y() as u16)
    } else {
        0
    };
    ManholeChild::at(child).set_unk_100(yaw);
    ManholeChild::at(child).set_unk_102(middle);
    ManholeChild::at(child).set_unk_104(roll);

    let mut matrix = GuestLocal::new([0u32; 15]);
    let mut middle_angle = GuestLocal::new([middle]);
    call2(
        M_MTX_YROT_S,
        matrix.as_mut_ptr() as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = GuestLocal::new([yaw]);
    call2(
        M_MTX_XROT_M,
        matrix.as_mut_ptr() as u32,
        first_angle.as_mut_ptr() as u32,
    );

    let mut offset_matrix = GuestLocal::new([0u32; 15]);
    if value == 0 {
        call4_f64x3(
            PSMTX_TRANS,
            ro_f32(F_NEG_2) as f64,
            ro_f32(F_4) as f64,
            ro_f32(F_0) as f64,
            offset_matrix.as_mut_ptr() as u32,
        );
    } else {
        call4_f64x3(
            PSMTX_TRANS,
            ro_f32(F_1) as f64,
            ro_f32(F_1) as f64,
            ro_f32(F_0) as f64,
            offset_matrix.as_mut_ptr() as u32,
        );
    }
    call3(
        PSMTX_CONCAT,
        matrix.as_mut_ptr() as u32,
        offset_matrix.as_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut translation = GuestLocal::new([0f32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as u32,
        translation.as_mut_ptr() as u32,
    );
    let mut base = GuestLocal::new([0f32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        mole.hand_mtx().addr,
        base.as_mut_ptr() as u32,
    );
    ManholeChild::at(child).set_pos_x(base[0] + translation[0]);
    ManholeChild::at(child).set_pos_y(base[1] + translation[1]);
    ManholeChild::at(child).set_pos_z(base[2] + translation[2]);
}

/// When the target player stands on the side the actor faces, copies that player's centre point
/// into the child's target.
///
/// # Original
/// - Ghidra: `FUN_80abe630` at `0x80ABE630` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe630_FUN_80abe630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; target index at `+0x5F4`, child
///   handle at `+0x5F0`.
///
/// # Side effects
/// Lazy-initialises the `+0x60`..`+0x74` angle constants and, when the test
/// passes, copies the player's `0x8006CED0` world point into the child's
/// `+0x438..+0x440`.
///
/// # Safety
/// The target index must be `< 4` or `-1`, and the child handle resolvable.
///
/// # Confidence
/// medium - the one-sided comparison and the store are literal; the export
/// computes a `+0xAC + table[side]` local it never reads, and
/// `0x8042C1A0` is a `main.dol` byte table whose contents are not established.
pub unsafe fn monty_mole_manhole_try_copy_target_center_80abe630(actor: usize) {
    let mole = DaEnManholeChoropu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if platform::read_u8(rel(W120_DAT_80B75960)) == 0 {
        platform::write_u32(rel(W120_DAT_80B75968), platform::read_u32(rel(W120_DAT_80B30118)));
        platform::write_u32(rel(W120_DAT_80B7596C), platform::read_u32(rel(W120_DAT_80B30118)));
        platform::write_u32(rel(W120_DAT_80B75970), platform::read_u32(rel(W120_DAT_80B3011C)));
        platform::write_u32(rel(W120_DAT_80B75974), platform::read_u32(rel(W120_DAT_80B30118)));
        platform::write_u8(rel(W120_DAT_80B75960), 1);
    }
    let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, mole.spawned_id()) as usize;
    if child == 0 {
        return;
    }
    let slot = mole.target_player();
    if slot < 0 {
        return;
    }
    let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
    if player == 0 {
        return;
    }
    // observed: the Metrowerks `0x43300000`/`2^52` pair in the export is the
    // signed-byte-to-double conversion; it reduces to the sign-extended byte.
    let side = act.facing() as usize;
    let scale = Tbl8042C1A0::at(W120_TBL_8042C1A0).arr_0(side) as i8 as f32;
    let dx = ManholePlayer::at(player).pos_x() - body.pos().x();
    if 0.0 <= dx * scale {
        let mut position = GuestLocal::new([0u32; 3]);
        call2(D_BASE_ACTOR_GET_CENTER_POS, position.as_mut_ptr() as u32, player as u32);
        ManholeChild::at(child).set_unk_438(position[0]);
        ManholeChild::at(child).set_unk_43c(position[1]);
        ManholeChild::at(child).set_unk_440(position[2]);
    }
}
