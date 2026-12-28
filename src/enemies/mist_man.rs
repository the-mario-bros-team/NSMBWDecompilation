//! daEnMistMan_c: the Mist Man enemy (huhu model, g3d/huhu.brres), based on dEn_c. Its file holds 31 functions and the actor block is 0xBE0 bytes.
//! States: Wait (wait clip, da_en_mist_man_initialize_state_wait/da_en_mist_man_execute_state_wait), Mist_St (da_en_mist_man_initialize_state_mist_st/da_en_mist_man_execute_state_mist_st), Mist (da_en_mist_man_initialize_state_mist/da_en_mist_man_execute_state_mist), Mist_Ed (da_en_mist_man_initialize_state_mist_ed/da_en_mist_man_execute_state_mist_ed).
//! Death and damage states: FumiDmg (dead_01, da_en_mist_man_initialize_state_fumi_dmg/da_en_mist_man_execute_state_fumi_dmg), Vanish (dead_02, da_en_mist_man_initialize_state_vanish/da_en_mist_man_execute_state_vanish), IceBreak (dead_02 second entry, da_en_mist_man_initialize_state_ice_break/da_en_mist_man_execute_state_ice_break).
//! Breath, haze and float effects are EGG::Effect sub-objects on the actor; the death record at +0x414 is filled by mist_man_fill_death_record_scaled_speed_80ac8850, mist_man_fill_death_record_kind_80ac8980 or mist_man_fill_death_record_no_kind_80ac8a90.
//! Start at da_en_mist_man_create_80ac8140 (entry, enters Mist), da_en_mist_man_c_class_init (construction) and mist_man_load_model_and_anims_80ac82b0 (resources).

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl8042C1A4, Tbl80B30540, Tbl80B30558, Tbl80B30600, Tbl80B30610};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DActor, DaEnMistMan};
use crate::game::layouts::{DEn, EGGEffectInit, EffectInst};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_5: usize = W102_DAT_80B305F4;
const STR_WAIT: usize = W102_STR_80B59C94;
const F_0: usize = W102_DAT_80B30544;
const STR_WM_EN_HUHUHAZE: usize = W102_STR_80B59D08;
const STR_WM_EN_HUHUFLOAT: usize = W102_STR_80B59D18;
const STATE_MIST_ST: usize = W102_STATE_80B75E70;
const STR_DEAD_01: usize = EN114_STR_80B59D58;
const STR_WM_EN_HUHUDAMAGE01: usize = EN114_STR_80B59D60;
const STR_DEAD_02: usize = W102_STR_80B59CA0;
const STR_WM_EN_HUHUDAMAGE02: usize = EN114_STR_80B59D74;
const F_1: usize = EN114_DAT_80B3050C;
const F_74: usize = W130_DAT_80B305FC;
const STR_WM_EN_HUHUBREATH: u32 = W130_STR_WM_EN_HUHUBREATH;
const STR_WM_EN_HUHUBREATHSTART: u32 = W130_STR_WM_EN_HUHUBREATHSTART;
const STR_WM_EN_HUHUHAZE_2: u32 = W130_STR_WM_EN_HUHUSHAZE;
const STR_WM_EN_HUHUFLOAT_2: u32 = W130_STR_WM_EN_HUHUHLOAT;
const STATE_MIST: u32 = W130_TOKEN_80B75EB0;
const STATE_WAIT: u32 = W131_TOKEN_80B75E30;
const F_5500: usize = W145_F32_80B305F8;
const STR_WM_EN_HUHUHAZE_3: u32 = 0x80B5_9D08;
const STR_WM_EN_HUHUFLOAT_3: u32 = 0x80B5_9D18;
const STATE_MIST_ED: u32 = W145_TOKEN_80B75EF0;
const STR_WM_EN_HUHUBREATH_2: u32 = 0x80B5_9D28;
const F_1_3: usize = W102_DAT_80B30504;
const F_16: usize = W102_DAT_80B30548;
const F_8: usize = W102_DAT_80B3054C;
const STATE_MIST_2: usize = W102_STATE_80B75EB0;
const STR_HUHU: usize = W102_STR_80B59C8C;
const STR_G3D_HUHU_BRRES: usize = W102_STR_80B59C7C;
const F_1_2: usize = W102_DAT_80B30550;
const F_0_2: usize = W102_DAT_80B30588;
const F_0_3: usize = W102_DAT_80B3058C;
const F_0_4: usize = W102_DAT_80B30590;
const F_0_5: usize = W102_DAT_80B30594;
const F_0_6: usize = W102_DAT_80B305A8;
const F_0_7: usize = W102_DAT_80B305AC;
const F_0_8: usize = W102_DAT_80B305B0;
const F_NEG_0_1875: usize = W102_DAT_80B305B4;
const F_7: usize = W102_DAT_80B305CC;
const F_6: usize = W102_DAT_80B305F0;
const F_1_4: usize = 0x80B3_0558;
const F_0_4_2: usize = 0x80B3_0580;
const F_2: usize = 0x80B3_0564;
const F_NEG_6: usize = 0x80B3_0568;
const F_NEG_0_1875_2: usize = 0x80B3_056C;


/// Starts the Wait state: plays the wait clip and sets wait_timer to 180 frames.
///
/// # Original
/// - Ghidra: `FUN_80ac9380` at `0x80AC9380` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9380_FUN_80ac9380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`/`+0x544`/`+0x584` must be bound.
///
/// # Side effects
/// Binds the `wait` clip and writes `+0x5EC`.
///
/// # Safety
/// `this` must be a live actor with the model bound.
///
/// # Confidence
/// high - the name word, the rate and the timer value are literal.
pub unsafe fn da_en_mist_man_initialize_state_wait(this: usize) {
    let mist = DaEnMistMan::at(this);
    platform::in_frame(rel(0x80AC_9020u32), || mist_man_play_chr_anim_80ac9020(
        ro_f32(F_5) as f64,
        this,
        rel(STR_WAIT) as u32,
        0,
    ));
    mist.set_wait_timer(0xB4 as i32);
}

/// Wait per-frame step: runs the base steps, turns the actor toward the player by 20 degrees,
/// spawns the haze and float effects at haze_pos and float_pos, counts wait_timer down, and enters
/// Mist_St when it runs out and the turn is complete.
///
/// # Original
/// - Ghidra: `FUN_80ac93e0` at `0x80AC93E0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac93e0_FUN_80ac93e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x348`, `+0x102` and `+0x5EC`, and spawns two effects
/// through the `+0x878`/`+0x9A0` sub-object vtables.
///
/// # Safety
/// `this` must be live with both sub-objects constructed.
///
/// # Confidence
/// medium - every call, vector and store is literal; the two effect vectors
/// mix two captured coordinates with the `5500.0` default z.
pub unsafe fn da_en_mist_man_execute_state_wait(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let holder = this + 0x544;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;
    act.set_facing(side);
    let turned = call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x102) as u32,
        Tbl80B30540::at(rel(W102_SIDE_ANGLE_SMALL)).arr_0(side as usize) as i32 as u32,
        0x400,
    );

    // observed: local_1c holds {+0x610, +0x614, 5500.0} and is passed to the
    // +0x878 haze object; local_28 holds {+0x604, +0x608, 5500.0}.
    let haze_point = GuestLocal::new([
        mist.haze_pos().x().to_bits(),
        mist.haze_pos().y().to_bits(),
        platform::read_u32(rel(W102_DAT_80B305F8)),
    ]);
    let haze_vtable = mist.haze_fx() as usize;
    call6(
        platform::read_u32(haze_vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + 0x878) as u32,
        rel(STR_WM_EN_HUHUHAZE) as u32,
        0,
        haze_point.as_ptr() as u32,
        0,
        0,
    );

    let float_point = GuestLocal::new([
        mist.float_pos().x().to_bits(),
        mist.float_pos().y().to_bits(),
        platform::read_u32(rel(W102_DAT_80B305F8)),
    ]);
    let float_vtable = mist.float_fx() as usize;
    call6(
        platform::read_u32(float_vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + 0x9A0) as u32,
        rel(STR_WM_EN_HUHUFLOAT) as u32,
        0,
        float_point.as_ptr() as u32,
        0,
        0,
    );

    let timer = ((mist.wait_timer() as u32) as i32) - 1;
    mist.set_wait_timer((timer as u32) as i32);
    if timer < 1 && turned != 0 {
        call2(
            vmethod(this, 0x60, 0xD4),
            this as u32,
            rel(STATE_MIST_ST) as u32,
        );
    }
}

/// Enters Mist_St: starts the attack_st clip at rate 0, zeroes the speed, and plays the attack
/// sound at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ac9540` at `0x80AC9540` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9540_FUN_80ac9540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0` and spawns sound event `0x226` at `+0xAC`.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - every call and store is literal; only the wrapper's `f64` rate is
/// restored from the `0.0` constant the sibling entries use.
pub unsafe fn da_en_mist_man_initialize_state_mist_st(this: usize) {
    let body = DBaseActor::at(this);
    platform::in_frame(rel(0x80AC_9230u32), || mist_man_play_attack_st_clip_80ac9230(ro_f32(F_0) as f64, this));
    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);

    let sound = platform::read_u32(ENEMY_SOUND);
    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        0x226,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Enters Mist: starts the attack_md clip at rate 0, zeroes the speed, sets breath_timer to 180
/// frames, clears dead_flag and sets the action state to 1.
///
/// # Original
/// - Ghidra: `FUN_80ac97f0` at `0x80AC97F0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac97f0_FUN_80ac97f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0x5F4`, `+0x5F0` and `+0x360`.
///
/// # Safety
/// `this` must be live with bound animation holders.
///
/// # Confidence
/// high - every store is literal; only the wrapper's `f64` rate is restored
/// from the `0.0` constant.
pub unsafe fn da_en_mist_man_initialize_state_mist(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::in_frame(rel(0x80AC_92A0u32), || mist_man_play_attack_md_clip_80ac92a0(ro_f32(F_0) as f64, this));
    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
    mist.set_dead_flag(0);
    mist.set_breath_timer(0xB4 as i32);
    act.set_action_state(1);
}

/// Enters Mist_Ed: starts the attack_ed clip at rate 0 and zeroes the speed.
///
/// # Original
/// - Ghidra: `FUN_80ac9a40` at `0x80AC9A40` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9a40_FUN_80ac9a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`.
///
/// # Safety
/// `this` must be live with bound animation holders.
///
/// # Confidence
/// high - every store is literal; only the wrapper's `f64` rate is restored
/// from the `0.0` constant.
pub unsafe fn da_en_mist_man_initialize_state_mist_ed(this: usize) {
    let body = DBaseActor::at(this);
    platform::in_frame(rel(0x80AC_9310u32), || mist_man_play_attack_ed_clip_80ac9310(ro_f32(F_0) as f64, this));
    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
}

/// Enters FumiDmg: plays dead_01 with the damage sound and effect, sets dead_flag, releases the
/// collision, zeroes the speed and plays the hit sound.
///
/// # Original
/// - Ghidra: `FUN_80ac9c20` at `0x80AC9C20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9c20_FUN_80ac9c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Writes `+0x5F4` and `+0xE8..+0xF0`, spawns one effect and one sound.
///
/// # Safety
/// `this` must be live with the `+0x5` holders bound and the sound manager
/// at `+0x80429D5C` valid.
///
/// # Confidence
/// high - every call, store and the two constants are literal.
pub unsafe fn da_en_mist_man_initialize_state_fumi_dmg(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::in_frame(rel(0x80AC_9020u32), || mist_man_play_chr_anim_80ac9020(
        ro_f32(F_0) as f64,
        this,
        rel(STR_DEAD_01) as u32,
        1,
    ));
    mist.set_dead_flag(1);
    let point = GuestLocal::new([
        mist.float_pos().x().to_bits(),
        mist.float_pos().y().to_bits(),
        platform::read_u32(rel(W102_DAT_80B305F8)),
    ]);
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_HUHUDAMAGE01) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
    call1(D_CC_RELEASE, act.cc().addr);

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);

    let sound = platform::read_u32(ENEMY_SOUND);
    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        0x223,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// FumiDmg per-frame step: advances the model holder and deletes the actor when the dead_01
/// animation has ended.
///
/// # Original
/// - Ghidra: `FUN_80ac9d00` at `0x80AC9D00` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9d00_FUN_80ac9d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Advances the model holder and may call the retire path `0x80162510`.
///
/// # Safety
/// `this` must be live with `+0x544` and `+0x584` bound.
///
/// # Confidence
/// high - the vtable slot, the play test and the guarded call are literal.
pub unsafe fn da_en_mist_man_execute_state_fumi_dmg(this: usize) {
    let mist = DaEnMistMan::at(this);
    let holder = this + 0x544;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    if call1(FANM_IS_STOP, mist.anim_addr()) != 0 {
        call1(F_BASE_DELETE_REQUEST, this as u32);
    }
}

/// Enters Vanish: plays dead_02 on both holders, sets dead_flag, takes the speed and gravity from
/// the death record, sets the facing and angle, runs the death effect when the killer slot is
/// valid, spawns the damage effect and plays the death sound.
///
/// # Original
/// - Ghidra: `FUN_80ac9d60` at `0x80AC9D60` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9d60_FUN_80ac9d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Writes `+0xE8..+0x11C`, `+0x348`, `+0x102`, `+0x459` and `+0x5F4`;
/// spawns `Wm_en_huhudamage02` and sound `0x224`.
///
/// # Safety
/// `this` must be live with both animation holders and the `+0xAC8` breath
/// sub-object constructed.
///
/// # Confidence
/// medium - every store and call is literal; the two floating-point arguments
/// of `0x800E20A0` are read as `f32` globals cast to `f64`, which is what the
/// export's `(double)` casts show.
pub unsafe fn da_en_mist_man_initialize_state_vanish(this: usize) {
    let mist = DaEnMistMan::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::in_frame(rel(0x80AC_9020u32), || mist_man_play_chr_anim_80ac9020(
        ro_f32(F_0) as f64,
        this,
        rel(STR_DEAD_02) as u32,
        1,
    ));
    platform::in_frame(rel(0x80AC_90B0u32), || mist_man_play_mat_clr_anim_80ac90b0(this, rel(STR_DEAD_02) as u32, 1));
    mist.set_dead_flag(1);

    call1(vmethod(this, 0x60, 0x98), this as u32);

    let zero = ro_f32(F_0);
    body.speed().set_x(en.death_speed_x());
    body.speed().set_y(en.death_speed_y());
    body.speed().set_z(zero);
    body.speed_target().set_x(zero);
    body.speed_target().set_y(en.death_fall_limit());
    body.speed_target().set_z(zero);
    en.set_unk_459(en.death_variant());
    body.set_accel(zero);
    body.set_gravity(en.death_accel());

    if ((body.angle().y() as u16) as i16) < 0 {
        act.set_facing(1);
    } else {
        act.set_facing(0);
    }
    let side = act.facing() as usize;
    body.angle().set_y((Tbl8042C1A4::at(W102_SIDE_ANGLE_LARGE).arr_0(side)) as i16);

    if (en.death_unk_428() as i32) != -1 && en.death_killer_slot() < 4 {
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set; the
        // callee reads both.
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(EN114_DAT_8042CC88) as f64,
            read_f32(EN114_DAT_8042CC8C) as f64,
            platform::read_u32(EN114_DAT_8042A050),
            this as u32,
            en.death_unk_428(),
            en.death_killer_slot() as i8 as i32 as u32,
        );
    }

    let point = GuestLocal::new([
        mist.float_pos().x().to_bits(),
        mist.float_pos().y().to_bits(),
        platform::read_u32(rel(W102_DAT_80B305F8)),
    ]);
    let slot = mist.damage_fx_addr() as usize;
    call6(
        vmethod(slot, 0, 0xA0),
        slot as u32,
        rel(STR_WM_EN_HUHUDAMAGE02) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );

    let sound = platform::read_u32(ENEMY_SOUND);
    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        0x224,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Vanish per-frame step: advances both holders, steps the yaw toward its limit, pushes the float
/// point into the damage effect, and deletes the actor when the dead_02 animation has ended.
///
/// # Original
/// - Ghidra: `FUN_80ac9f10` at `0x80AC9F10` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9f10_FUN_80ac9f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Advances both holders, steps `+0x102` towards the `0x80B30600` limit with a
/// `0x600` step, pushes a point into the `+0xAC8` sub-object and may call the
/// retire path.
///
/// # Safety
/// `this` must be live with all three holders and `+0xAC8` constructed.
///
/// # Confidence
/// high - the vtable slots, the angle call and the guarded retire are literal.
pub unsafe fn da_en_mist_man_execute_state_vanish(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let holder = this + 0x544;
    call1(vmethod(holder, 0, 0x1C), holder as u32);

    let bank = mist.mat_clr_addr() as usize;
    call1(vmethod(bank, 0, 0x14), bank as u32);

    call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x102) as u32,
        Tbl80B30600::at(rel(EN114_DAT_80B30600)).arr_0(act.facing() as usize) as i32 as u32,
        0x600,
    );

    let point = GuestLocal::new([
        mist.float_pos().x().to_bits(),
        mist.float_pos().y().to_bits(),
        platform::read_u32(rel(W102_DAT_80B305F8)),
    ]);
    let slot = mist.damage_fx_addr() as usize;
    call4(
        vmethod(slot, 0, 0xB0),
        slot as u32,
        point.as_ptr() as u32,
        0,
        0,
    );

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if call1(FANM_IS_STOP, mist.anim_addr()) != 0 {
        call1(F_BASE_DELETE_REQUEST, this as u32);
    }
}

/// Enters IceBreak: plays dead_02 on both holders at rate 0, sets their blend, sets dead_flag, and
/// runs the same death setup, damage effect and sound as Vanish.
///
/// # Original
/// - Ghidra: `FUN_80ac9ff0` at `0x80AC9FF0` (460 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9ff0_FUN_80ac9ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Binds `dead_02` on both holders, writes `+0x5F4`, `+0x348`, `+0x102`,
/// spawns `Wm_en_huhudamage02` and sound `0x224`.
///
/// # Safety
/// `this` must be live with the `+0xAC8` sub-object constructed.
///
/// # Confidence
/// medium - the conversion, both rate calls and the effect are literal; the
/// integer source word's role is inferred from the conversion idiom.
pub unsafe fn da_en_mist_man_initialize_state_ice_break(this: usize) {
    let mist = DaEnMistMan::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed 0x80ACA03C..0x80ACA080: both conversions pass the `li r29,0` zero
    // against the 0x43300000_80000000 bias at 0x80B30608, so the rate is 0.0.
    let rate = 0.0f64;
    platform::in_frame(rel(0x80AC_9020u32), || mist_man_play_chr_anim_80ac9020(
        ro_f32(F_0) as f64,
        this,
        rel(STR_DEAD_02) as u32,
        1,
    ));
    platform::in_frame(rel(0x80AC_90B0u32), || mist_man_play_mat_clr_anim_80ac90b0(this, rel(STR_DEAD_02) as u32, 1));
    call2_f64(FANM_SET_FRAME, rate, mist.anim_addr());
    call3_f64(ANM_MAT_CLR_SET_FRAME, rate, mist.mat_clr_addr(), 0);

    let blend = ro_f32(F_1) as f64;
    call2_f64(BANM_SET_RATE, blend, mist.anim_addr());
    call3_f64(ANM_MAT_CLR_SET_RATE, blend, mist.mat_clr_addr(), 0);

    mist.set_dead_flag(1);
    call1(vmethod(this, 0x60, 0x98), this as u32);

    if ((body.angle().y() as u16) as i16) < 0 {
        act.set_facing(1);
    } else {
        act.set_facing(0);
    }
    let side = act.facing() as usize;
    body.angle().set_y((Tbl8042C1A4::at(W102_SIDE_ANGLE_LARGE).arr_0(side)) as i16);

    if (en.death_unk_428() as i32) != -1 && en.death_killer_slot() < 4 {
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set; the
        // callee reads both.
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(EN114_DAT_8042CC88) as f64,
            read_f32(EN114_DAT_8042CC8C) as f64,
            platform::read_u32(EN114_DAT_8042A050),
            this as u32,
            en.death_unk_428(),
            en.death_killer_slot() as i8 as i32 as u32,
        );
    }

    let point = GuestLocal::new([
        mist.float_pos().x().to_bits(),
        mist.float_pos().y().to_bits(),
        platform::read_u32(rel(W102_DAT_80B305F8)),
    ]);
    let slot = mist.damage_fx_addr() as usize;
    call6(
        vmethod(slot, 0, 0xA0),
        slot as u32,
        rel(STR_WM_EN_HUHUDAMAGE02) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );

    let sound = platform::read_u32(ENEMY_SOUND);
    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        0x224,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// IceBreak per-frame step: advances both holders, steps the yaw toward its limit, and deletes the
/// actor once the dead_02 animation has stopped.
///
/// # Original
/// - Ghidra: `FUN_80aca1d0` at `0x80ACA1D0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aca1d0_FUN_80aca1d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Advances both holders, steps `+0x102` towards the `0x80B30610` limit with a
/// `0x600` step, and calls `0x80064D10(this, 1)` once the animator stopped.
///
/// # Safety
/// `this` must be live with both holders bound.
///
/// # Confidence
/// high - both vtable slots, the angle call and the teardown are literal.
pub unsafe fn da_en_mist_man_execute_state_ice_break(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let holder = this + 0x544;
    call1(vmethod(holder, 0, 0x1C), holder as u32);

    let bank = mist.mat_clr_addr() as usize;
    call1(vmethod(bank, 0, 0x14), bank as u32);

    call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x102) as u32,
        Tbl80B30610::at(rel(EN114_DAT_80B30610)).arr_0(act.facing() as usize) as i32 as u32,
        0x600,
    );

    if call1(FANM_IS_STOP, mist.anim_addr()) != 0 {
        call2(D_ACTOR_DELETE_ACTOR, this as u32, 1);
    }
}

/// Mist_St per-frame step: runs the base steps, spawns a breath effect when the animation reaches
/// frame 74, updates the breath and haze effects, turns the actor toward the player, restarts the
/// attack clip when the yaw changes sign, and enters Mist once the animation has ended.
///
/// # Original
/// - Ghidra: `FUN_80ac95d0` at `0x80AC95D0` (540 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ac95d0_FUN_80ac95d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Huhu actor; `+0x544` is the model holder, `+0x584` the
///   animation holder, `+0x628`/`+0x750`/`+0x878`/`+0x9A0` the four effect
///   slots, `+0x604..+0x614` the two haze positions and `+0x348` the direction
///   byte.
///
/// # Side effects
/// Runs the two base steps, spawns effect `0x148` when the `+0x584` blend
/// query succeeds, re-binds the four effect slots, writes the direction byte,
/// writes the direction-dependent angle to `+0x102`, and raises the retire
/// token when the animation holder reports an end.
///
/// # Safety
/// The four effect slot vtables, the `+0x584` holder and the sound manager
/// must be live.
///
/// # Confidence
/// high - all four strings, the `s16` pair and every call are literal. The
/// branch at `0x80AC978C` tests the `mullw.` product of the yaw before and
/// after the angle write (`r29` latched at `0x80AC96DC`), not the new sign.
pub unsafe fn da_en_mist_man_execute_state_mist_st(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // 0x80AC9600: the model holder's per-frame slot.
    let vtable = mist.model() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x544) as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call2_f64(
        FANM_CHECK_FRAME,
        ro_f32(F_74) as f64,
        mist.anim_addr(),
    ) != 0
    {
        // 0x80AC9638: `r4` is 0x30 when `+0x624` is set, 0x10 otherwise.
        let mode = if mist.spawn_bit() != 0 { 0x30 } else { 0x10 };
        let effect = call5(D_ACTOR_CONSTRUCT, 0x148, mode, body.pos().addr, 0, 0) as usize;
        if effect != 0 {
            EffectInst::at(effect).set_unk_9a4c(platform::read_u32(this));
        }
    }

    // 0x80AC9698 / 0x80AC96C0: the two breath slots share the record at
    // `+0x5F8` and the angle block at `+0x100`.
    let vtable = mist.breath_fx() as usize;
    let _ = call6(
        platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + 0x628) as u32,
        rel(STR_WM_EN_HUHUBREATH),
        0,
        mist.breath_pos().addr,
        body.angle().addr,
        0,
    );
    let vtable = mist.breath_start_fx() as usize;
    let _ = call6(
        platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + 0x750) as u32,
        rel(STR_WM_EN_HUHUBREATHSTART),
        0,
        mist.breath_pos().addr,
        body.angle().addr,
        0,
    );

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    // 0x80AC96E8: the contact byte selects the `+0x102` angle from the table.
    // observed 0x80AC96DC: the previous yaw is latched into `r29` before the call.
    let previous_yaw = body.angle().y() as i16 as i32;
    let direction = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;
    act.set_facing(direction);
    let index = ((direction as u32) << 1) & 0x1FE;
    let angle = platform::read_u16(rel(W130_TABLE_80B30540) + index as usize) as i16 as i32;
    call3(S_LIB_CHASE_ANGLE, (this + 0x102) as u32, angle as u32, 0x400);

    // 0x80AC9708: two haze vectors; the second pair is `+0x610/+0x614`.
    let mut haze = GuestLocal::new([
        mist.haze_pos().x().to_bits(),
        mist.haze_pos().y().to_bits(),
        platform::read_u32(rel(W130_DAT_80B305F8)),
    ]);
    let mut float = GuestLocal::new([
        mist.float_pos().x().to_bits(),
        mist.float_pos().y().to_bits(),
        platform::read_u32(rel(W130_DAT_80B305F8)),
    ]);
    let vtable = mist.haze_fx() as usize;
    let _ = call6(
        platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + 0x878) as u32,
        rel(STR_WM_EN_HUHUHAZE_2),
        0,
        haze.as_mut_ptr() as u32,
        0,
        0,
    );
    let vtable = mist.float_fx() as usize;
    let _ = call6(
        platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + 0x9A0) as u32,
        rel(STR_WM_EN_HUHUFLOAT_2),
        0,
        float.as_mut_ptr() as u32,
        0,
        0,
    );

    // observed 0x80AC9788/0x80AC978C: `mullw. r0,r29,r0` then `bc 12,1`
    // skips the block when the product is positive, so it runs for
    // `prev_yaw * yaw <= 0`.
    let yaw = body.angle().y() as i16 as i32;
    if previous_yaw.wrapping_mul(yaw) <= 0 {
        // observed: the frame 0x80168080 returns is still in f1 for 0x80AC9230.
        let frame = call1_ret_f32(BANM_GET_FRAME, mist.anim_addr());
        platform::in_frame(rel(0x80AC_9230u32), || mist_man_play_attack_st_clip_80ac9230(frame as f64, this));
    }
    if call1(FANM_IS_STOP, mist.anim_addr()) != 0 {
        w130_state_call(this, rel(STATE_MIST));
    }
}

/// Mist_Ed per-frame step: runs the base steps, turns the actor toward the player by the table
/// step, updates the haze and float effects, restarts the attack clip when the yaw changes sign,
/// and enters Wait once the animation has ended.
///
/// # Original
/// - Ghidra: `FUN_80ac9aa0` at `0x80AC9AA0` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9aa0_FUN_80ac9aa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544`/`+0x584` the holders, `+0x348` the side byte,
///   `+0x102` the yaw, `+0x1EC` a body object, `+0x878`/`+0x9A0` two effect
///   emitters and `+0x604..+0x618` two three-float positions.
///
/// # Side effects
/// Runs the base steps, zeroes `+0xEC` on body contact, stores the queried side
/// and starts the per-side turn, emits both effect records at z `5500.0`, and
/// when the old/new yaw product is `<= 0` resets the animation and runs
/// `0x80AC9310`.
///
/// # Safety
/// The actor, both holders and both effect emitters must be live.
///
/// # Confidence
/// medium - every call, token and record word is literal; the emitter and
/// position roles are inferred from the call shapes.
pub unsafe fn da_en_mist_man_execute_state_mist_ed(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    w131_vt(this + 0x544, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    let previous_yaw = body.angle().y();
    let side = (call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) & 0xFF) as u8;
    act.set_facing(side);
    let target = Tbl80B30540::at(rel(W131_TABLE_80B30540)).arr_0(side as usize);
    call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x102) as u32,
        target as i32 as u32,
        0x400,
    );

    // 0x80AC9B50: first effect record, from `+0x610/+0x614`.
    let mut first = GuestLocal::new([
        mist.haze_pos().x().to_bits(),
        mist.haze_pos().y().to_bits(),
        platform::read_u32(rel(W131_DAT_80B305F8)),
    ]);
    // 0x80AC9B60: second effect record, from `+0x604/+0x608`; both are filled
    // before the first effect call.
    let mut second = GuestLocal::new([
        mist.float_pos().x().to_bits(),
        mist.float_pos().y().to_bits(),
        platform::read_u32(rel(W131_DAT_80B305F8)),
    ]);
    w131_emit_effect(this + 0x878, rel(STR_WM_EN_HUHUHAZE_2), first.as_mut_ptr() as u32);
    w131_emit_effect(this + 0x9A0, rel(STR_WM_EN_HUHUFLOAT_2), second.as_mut_ptr() as u32);

    // 0x80AC9BB4 `mullw.` - the product of the old and new yaw.
    let product = (previous_yaw as i32).wrapping_mul(body.angle().y() as i32);
    if product <= 0 {
        // observed: the frame is still in f1 for 0x80AC9310.
        let frame = call1_ret_f32(BANM_GET_FRAME, mist.anim_addr());
        platform::in_frame(rel(0x80AC_9310u32), || mist_man_play_attack_ed_clip_80ac9310(frame as f64, this));
    }

    if call1(FANM_IS_STOP, mist.anim_addr()) != 0 {
        w130_state_call(this, rel(STATE_WAIT));
    }
}

// --- 127b.14 `0x80AC9870` learner breathe/haze effect step -------------------

/// Mist per-frame step: runs the base steps, turns the actor by the table step, plays the mist
/// sound, updates the haze and float effects, spawns the breath effect while breath_timer is at
/// least 25, counts breath_timer down, and enters Mist_Ed when it runs out.
///
/// # Original
/// - Ghidra: `FUN_80ac9870` at `0x80AC9870` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9870_FUN_80ac9870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x102` the turn angle, `+0x1EC` the ground slot,
///   `+0x5F0` the breathe countdown, `+0x604..0x614` the two effect anchors.
///
/// # Side effects
/// Emits SE `0x225`, spawns up to three effect records, writes `+0x348`,
/// `+0x102`, `+0xEC` and `+0x5F0`, and may switch state through vtable `+0xD4`.
///
/// # Safety
/// Both effect holders, the `+0x544` holder and the vtable must be live.
///
/// # Confidence
/// medium - every offset, argument and table address is literal, but the three
/// `0x80B59Dxx` objects are effect name strings; the
/// `+0xA0` slot contract is not established anywhere in the module.
pub unsafe fn da_en_mist_man_execute_state_mist(this: usize) {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }

    let previous = body.angle().y();
    let facing = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;
    act.set_facing(facing);
    let step = Tbl80B30540::at(rel(W145_TABLE_80B30540)).arr_0(facing as usize) as u32;
    call3(S_LIB_CHASE_ANGLE, (this + 0x102) as u32, step, 0x400);

    let angle = body.angle().y();
    if (previous as i32).wrapping_mul(angle as i32) <= 0 {
        // observed: the frame is still in f1 for 0x80AC92A0.
        let frame = call1_ret_f32(BANM_GET_FRAME, mist.anim_addr());
        platform::in_frame(rel(0x80AC_92A0u32), || mist_man_play_attack_md_clip_80ac92a0(frame as f64, this));
    }

    // The original's stack slots: `r1 + 8`, `r1 + 0x1C` and `r1 + 0x10`.
    let sound = platform::read_u32(ENEMY_SOUND);
    let sound_owner = platform::read_u32(this);
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 8]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        sound,
        0x225,
        sound_owner,
        position.as_mut_ptr() as u32,
        0,
    );

    let mut haze = crate::platform::GuestLocal::at_frame(0x1C, [0f32; 3]);
    haze[0] = mist.haze_pos().x();
    haze[1] = mist.haze_pos().y();
    haze[2] = ro_f32(F_5500);
    // Both records are filled before the first effect call.
    let mut float = crate::platform::GuestLocal::at_frame(0x10, [0f32; 3]);
    float[0] = mist.float_pos().x();
    float[1] = mist.float_pos().y();
    float[2] = ro_f32(F_5500);
    let haze_holder = this + 0x878;
    let haze_vtable = platform::read_u32(haze_holder) as usize;
    let haze_call = platform::read_u32(haze_vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    call6(
        haze_call,
        haze_holder as u32,
        // observed: `lis r30,0x80b6; addi r30,r30,-0x6390` is 0x80B59C70
        // (+0x98, +0xA8, +0xB8), not 0x80B69C70.
        rel(STR_WM_EN_HUHUHAZE_3),
        0,
        haze.as_ptr() as u32,
        0,
        0,
    );

    let float_holder = this + 0x9A0;
    let float_vtable = platform::read_u32(float_holder) as usize;
    let float_call = platform::read_u32(float_vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    call6(
        float_call,
        float_holder as u32,
        rel(STR_WM_EN_HUHUFLOAT_3),
        0,
        float.as_ptr() as u32,
        0,
        0,
    );

    let remaining = (mist.breath_timer() as u32).wrapping_sub(1);
    mist.set_breath_timer(remaining as i32);
    let remaining = remaining as i32;
    if remaining <= 0 {
        // observed: `lwz r12,0x60(r27)`: the actor's vtable at `+0x60`.
        let _ = w144_actor_vcall1(this as u32, 0xD4, rel(STATE_MIST_ED));
    } else if remaining >= 0x19 {
        let holder = this + 0x628;
        let vtable = platform::read_u32(holder) as usize;
        let slot = platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
        call6(
            slot,
            holder as u32,
            rel(STR_WM_EN_HUHUBREATH_2),
            0,
            mist.breath_pos().addr,
            body.angle().addr,
            0,
        );
    }
}


/// Entry step of a new Mist Man: sets the scale and the visible and center values, faces the actor
/// toward the player, latches spawn_bit, starts the collision and the animation setup, spawns the
/// haze effect (in the mode chosen by spawn_bit) and enters the Mist state.
///
/// # Original
/// - Ghidra: `FUN_80ac8140` at `0x80AC8140` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8140_FUN_80ac8140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the freshly allocated actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0xD0..+0xD8`, `+0xDC..+0xE4`, `+0x318..+0x32C`, `+0x348`,
/// `+0x102`, `+0x624`, `+0x5F4` and `+0x36D`, starts clips, rebuilds the
/// matrix and spawns one effect.
///
/// # Safety
/// `this` must be the object returned by [`da_en_mist_man_c_class_init`] and the effect and
/// archive managers must be live.
///
/// # Confidence
/// medium - every store and call is literal; the field roles are named from
/// the bound/scale values, and the binders at `0x80AC82B0`/`0x80AC84D0`
/// take `this` implicitly through `r3` in the export.
pub unsafe fn da_en_mist_man_create_80ac8140(this: usize) -> u32 {
    let mist = DaEnMistMan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed: 0x80AC82B0 is printed with no arguments; `this` is still in
    // r3 at the call site.
    call1(rel(0x80AC_82B0), this as u32);

    let scale = ro_f32(F_1_3);
    body.scale().set_x(scale);
    body.scale().set_y(scale);
    body.scale().set_z(scale);

    let zero = ro_f32(F_0);
    act.visible_size().set_x(f32::from_bits(0));
    act.visible_size().set_y(f32::from_bits(0));
    act.visible_offset().set_x(f32::from_bits(0));
    act.visible_offset().set_y(ro_f32(F_16));
    act.unk_328().set_x(read_f32(W102_DAT_8042BB08));
    act.unk_328().set_y(read_f32(W102_DAT_8042BB0C));

    let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;
    act.set_facing(side);
    body.angle().set_y((Tbl80B30540::at(rel(W102_SIDE_ANGLE_SMALL)).arr_0_u16x2(side as usize)) as i16);
    mist.set_spawn_bit(platform::read_u32(this + 4) & 1);
    mist.set_dead_flag(0);

    body.center_offset().set_x(zero);
    body.center_offset().set_y(ro_f32(F_8));
    body.center_offset().set_z(zero);

    call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        rel(W102_DAT_80B30510) as u32,
        0,
        0,
    );
    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        rel(W102_DAT_80B3051C) as u32,
    );
    call1(D_CC_ENTRY, act.cc().addr);
    act.set_unk_36d(2);

    call1(rel(0x80AC_84D0), this as u32);

    let effect_scale = if mist.spawn_bit() != 0 {
        0x30
    } else {
        0x10
    };
    let effect = call5(
        D_ACTOR_CONSTRUCT,
        0x148,
        effect_scale,
        body.pos().addr,
        0,
        0,
    );
    if effect != 0 {
        EffectInst::at(effect as usize).set_unk_9a4c(platform::read_u32(this));
    }

    call2(
        vmethod(this, 0x60, 0xD4),
        this as u32,
        rel(STATE_MIST_2) as u32,
    );
    1
}

/// Loads the huhu resource file, creates the model and the wait and dead_02 animations, and binds
/// them to the anim and mat_clr holders.
///
/// # Original
/// - Ghidra: `FUN_80ac82b0` at `0x80AC82B0` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac82b0_FUN_80ac82b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524`, `+0x540`, `+0x544`, `+0x584` and `+0x5BC`
///   must already be constructed.
///
/// # Side effects
/// Loads the BRRES, binds the model and three clips and starts two of them.
///
/// # Safety
/// `this` must be the object returned by [`da_en_mist_man_c_class_init`] and the archive
/// manager must be initialised.
///
/// # Confidence
/// high - both resource names, both node words and every holder offset are
/// literal.
pub unsafe fn mist_man_load_model_and_anims_80ac82b0(this: usize) {
    let mist = DaEnMistMan::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        mist.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP as usize),
        0,
        0x20,
    );

    let archive = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        rel(STR_HUHU) as u32,
        rel(STR_G3D_HUHU_BRRES) as u32,
    );
    mist.set_res_file(archive);

    let model = call2(
        RES_FILE_GET_RES_MDL,
        (this + 0x540) as u32,
        rel(STR_HUHU) as u32,
    );
    let mut model_word = GuestLocal::new([model]);
    call6(
        MDL_CREATE,
        (this + 0x544) as u32,
        model_word.as_mut_ptr() as u32,
        mist.heap_addr(),
        0x128,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + 0x544) as u32);

    let node = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + 0x540) as u32,
        rel(STR_WAIT) as u32,
    );
    let mut node_word = GuestLocal::new([node]);
    let mut model_word = GuestLocal::new([model]);
    call5(
        ANM_CHR_CREATE,
        mist.anim_addr(),
        model_word.as_mut_ptr() as u32,
        node_word.as_mut_ptr() as u32,
        mist.heap_addr(),
        0,
    );
    let mut clip_word = GuestLocal::new([node]);
    call4(
        ANM_CHR_SET_ANM,
        mist.anim_addr(),
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1_2) as f64,
        (this + 0x544) as u32,
        mist.anim_addr(),
    );

    let dead = call2(
        RES_FILE_GET_RES_ANM_CLR,
        (this + 0x540) as u32,
        rel(STR_DEAD_02) as u32,
    );
    let mut dead_word = GuestLocal::new([dead]);
    let mut model_word = GuestLocal::new([model]);
    call6(
        ANM_MAT_CLR_CREATE,
        mist.mat_clr_addr(),
        model_word.as_mut_ptr() as u32,
        dead_word.as_mut_ptr() as u32,
        mist.heap_addr(),
        0,
        1,
    );

    let holder_vtable = mist.model() as usize;
    call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        (this + 0x544) as u32,
        mist.mat_clr_addr(),
    );
    call3(ANM_MAT_CLR_SET_PLAY_MODE, mist.mat_clr_addr(), 1, 0);
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, mist.heap_addr());
}

/// Rebuilds the actor's transform from its position and angles, applies the 1.3 scale to the model,
/// and refreshes the node snapshots.
///
/// # Original
/// - Ghidra: `FUN_80ac84d0` at `0x80AC84D0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac84d0_FUN_80ac84d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x7C` matrix is rebuilt.
///
/// # Side effects
/// Writes the `+0x7C` matrix, `+0xDC..+0xE4`, and the three snapshot vectors
/// through [`mist_man_update_breath_float_haze_positions_80ac8f70`].
///
/// # Safety
/// `this` and the `+0x544` holder must be live.
///
/// # Confidence
/// high - every call and store is literal; the setter order is the export's
/// own and matches the convention used by [`da_en_gura_yuka_draw`].
pub unsafe fn mist_man_rebuild_matrix_and_scale_80ac84d0(this: usize) {
    let body = DBaseActor::at(this);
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
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    // observed: the export feeds the three setters rotation[1], rotation[0]
    // and rotation[2] in that order.
    let mut yaw = GuestLocal::new([rotation[1], 0]);
    call2(M_MTX_YROT_M, body.matrix_addr(), yaw.as_ptr() as u32);
    let mut pitch = GuestLocal::new([rotation[0], 0]);
    call2(M_MTX_XROT_M, body.matrix_addr(), pitch.as_ptr() as u32);
    let mut roll = GuestLocal::new([rotation[2], 0]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), roll.as_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, (this + 0x544) as u32, body.matrix_addr());
    let scale = ro_f32(F_1_3);
    body.scale().set_x(scale);
    body.scale().set_y(scale);
    body.scale().set_z(scale);
    call2(SCN_LEAF_SET_SCALE, (this + 0x544) as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, (this + 0x544) as u32, 0);
    call1(rel(0x80AC_8F70), this as u32);
}

/// Creates an ice effect at the actor's position with a scale of 1.15 and attaches a callback that
/// runs after 60 frames.
///
/// # Original
/// - Ghidra: `FUN_80ac8640` at `0x80AC8640` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8640_FUN_80ac8640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose position seeds the block.
///
/// # Returns
/// The value returned by `0x800B8700` (the effect handle).
///
/// # Side effects
/// Allocates or starts an effect at `+0x484` and registers a callback.
///
/// # Safety
/// `this` must be live and the effect manager initialised.
///
/// # Confidence
/// medium - all fifteen words and both calls are literal; the meaning of the
/// six trailing zeros is not established by the export.
pub unsafe fn mist_man_create_ice_at_position_80ac8640(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let mut block = GuestLocal::new([0u32; 15]);
    block[0] = 1;
    // observed 0x80AC8670/0x80AC8674/0x80AC8678 load f5/f4/f3 from +0xB4/+0xB0/+0xAC
    // and 0x80AC86CC/0x80AC86D0/0x80AC86D4 store f3/f4/f5 to the record at
    // +0x4/+0x8/+0xC, i.e. x, y, z.
    block[1] = body.pos().x().to_bits();
    block[2] = body.pos().y().to_bits();
    block[3] = body.pos().z().to_bits();
    block[4] = platform::read_u32(rel(W102_DAT_80B30554));
    block[5] = ro_u32(F_1_2);
    block[6] = ro_u32(F_1_2);

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        (this + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        block.as_mut_ptr() as u32,
        rel(W102_CALLBACK_80A0B5A0),
        0x3C,
        1,
    );
    result
}

/// Fills the death record from a contact with another actor using a fixed template, storing the
/// caller's kind value and the contact side.
///
/// # Original
/// - Ghidra: `FUN_80ac8980` at `0x80AC8980` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8980_FUN_80ac8980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor that owns the record.
/// - `other`: the partner actor used for the side test and the type byte.
/// - `kind`: forwarded into `+0x428` unchanged.
///
/// # Side effects
/// Writes the nine-word record `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live; `other` must have a valid class vtable.
///
/// # Confidence
/// medium - every store and the two callees are literal; the record field
/// roles follow [`da_en_mecha_koopa_hit_callback_shell`], which builds the same layout.
pub unsafe fn mist_man_fill_death_record_kind_80ac8980(this: usize, other: usize, kind: u32) {
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (body.pos().x() + body.center_offset().x()) as f64,
        (DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x()) as f64,
    ) as u8;

    let other_vtable = FBase::at(other).unk_60() as usize;
    let accessor = platform::read_u32(other_vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
    let slot = platform::read_u8(call1(accessor, other as u32) as usize);

    en.set_death_pending(1);
    en.set_death_speed_x(ro_f32(F_0_2));
    en.set_death_speed_y(ro_f32(F_0_3));
    en.set_death_fall_limit(ro_f32(F_0_4));
    en.set_death_accel(ro_f32(F_0_5));
    en.set_death_state(platform::read_u32(rel(W102_PTR_80B30598)));
    en.set_death_unk_428(kind);
    en.set_death_unk_42c(platform::read_u32(rel(W102_DAT_80B305A0)));
    en.set_death_variant(side);
    en.set_death_killer_slot(slot);
}

/// Fills the death record from a contact with another actor using a second fixed template with no
/// kind value.
///
/// # Original
/// - Ghidra: `FUN_80ac8a90` at `0x80AC8A90` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8a90_FUN_80ac8a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor that owns the record.
/// - `other`: the partner actor used for the side test and the type byte.
///
/// # Side effects
/// Writes the nine-word record `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live; `other` must have a valid class vtable.
///
/// # Confidence
/// medium - every store and the two callees are literal; the record field
/// roles follow [`da_en_mecha_koopa_hit_callback_shell`].
pub unsafe fn mist_man_fill_death_record_no_kind_80ac8a90(this: usize, other: usize) {
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (body.pos().x() + body.center_offset().x()) as f64,
        (DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x()) as f64,
    ) as u8;

    let other_vtable = FBase::at(other).unk_60() as usize;
    let accessor = platform::read_u32(other_vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
    let slot = platform::read_u8(call1(accessor, other as u32) as usize);

    en.set_death_pending(1);
    en.set_death_speed_x(ro_f32(F_0_6));
    en.set_death_speed_y(ro_f32(F_0_7));
    en.set_death_fall_limit(ro_f32(F_0_8));
    en.set_death_accel(ro_f32(F_NEG_0_1875));
    en.set_death_state(platform::read_u32(rel(W102_PTR_80B305B8)));
    en.set_death_unk_428(0xFFFF_FFFF);
    en.set_death_unk_42c(platform::read_u32(rel(W102_DAT_80B305C0)));
    en.set_death_variant(side);
    en.set_death_killer_slot(slot);
}

/// Refreshes the three node snapshots (breath_pos, float_pos and haze_pos) from the model's node
/// transforms.
///
/// # Original
/// - Ghidra: `FUN_80ac8f70` at `0x80AC8F70` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8f70_FUN_80ac8f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` is the animation holder.
///
/// # Side effects
/// Updates the animation and writes three vectors of three floats.
///
/// # Safety
/// `this` must be live and the `+0x544` holder bound.
///
/// # Confidence
/// medium - every call is literal; that `0x8016F130` keeps only the position
/// triple is taken from its `main.dol` export.
pub unsafe fn mist_man_update_breath_float_haze_positions_80ac8f70(this: usize) {
    let mist = DaEnMistMan::at(this);
    call1(BMDL_GET_RES_MDL, (this + 0x544) as u32);

    let mut matrix = GuestLocal::new([0f32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (this + 0x544) as u32,
        10,
        matrix.as_mut_ptr() as u32,
    );
    let zero = ro_f32(F_0);
    let mut offset = GuestLocal::new([0f32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        zero as f64,
        zero as f64,
        ro_f32(F_7) as f64,
        offset.as_mut_ptr() as u32,
    );
    // observed: 0x801C0540 writes its product back over the first matrix, so
    // both arguments point at the same scratch block.
    let matrix_ptr = matrix.as_mut_ptr() as u32;
    let offset_ptr = offset.as_mut_ptr() as u32;
    call3(PSMTX_CONCAT, matrix_ptr, offset_ptr, matrix_ptr);
    call2(M_MTX_MULT_VEC_ZERO, matrix_ptr, mist.breath_pos().addr);

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (this + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(M_MTX_MULT_VEC_ZERO, matrix.as_mut_ptr() as u32, mist.float_pos().addr);

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (this + 0x544) as u32,
        4,
        matrix.as_mut_ptr() as u32,
    );
    call2(M_MTX_MULT_VEC_ZERO, matrix.as_mut_ptr() as u32, mist.haze_pos().addr);
}

/// Plays one named animation on the anim holder at the given rate and flag, then blends it in at
/// rate 1.0.
///
/// # Original
/// - Ghidra: `FUN_80ac9020` at `0x80AC9020` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9020_FUN_80ac9020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: playback rate, passed in `f1` and preserved by the export.
/// - `this`: the actor; `+0x540`, `+0x544` and `+0x584` must be bound.
/// - `node_name`: the clip name word looked up in the model.
/// - `flags`: forwarded to `0x801651F0` as its fourth argument.
///
/// # Side effects
/// Attaches and starts one clip; blends the animator.
///
/// # Safety
/// `this` must be live and the model bound.
///
/// # Confidence
/// medium - every call is literal; the name argument of `0x8023A0B0` is
/// dropped by the export and recovered from the unused `param_3`.
pub unsafe fn mist_man_play_chr_anim_80ac9020(rate: f64, this: usize, node_name: u32, flags: u32) {
    let node = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, node_name);
    let mut node_word = GuestLocal::new([node]);
    call4(
        ANM_CHR_SET_ANM,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        node_word.as_mut_ptr() as u32,
        flags,
    );
    call3_f64(
        MDL_SET_ANM,
        rate,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1_2) as f64,
        (this + 0x584) as u32,
    );
}

/// Registers one named color animation on the mat_clr bank, hands it to the model, and starts it at
/// rate 1.0.
///
/// # Original
/// - Ghidra: `FUN_80ac90b0` at `0x80AC90B0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac90b0_FUN_80ac90b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`, `+0x544` and `+0x5BC` must be bound.
/// - `node_name`: the animation name word looked up in the model.
/// - `flags`: forwarded to `0x80165FD0` as its fifth argument.
///
/// # Side effects
/// Registers and starts one animation.
///
/// # Safety
/// `this` must be live and the model bound.
///
/// # Confidence
/// medium - every call is literal; the name argument of `0x8023A190` is
/// dropped by the export and recovered from the unused `param_2`.
pub unsafe fn mist_man_play_mat_clr_anim_80ac90b0(this: usize, node_name: u32, flags: u32) {
    let mist = DaEnMistMan::at(this);
    let anim = call2(RES_FILE_GET_RES_ANM_CLR, (this + 0x540) as u32, node_name);
    let mut anim_word = GuestLocal::new([anim]);
    call5(
        ANM_MAT_CLR_SET_ANM,
        mist.mat_clr_addr(),
        (this + 0x544) as u32,
        anim_word.as_mut_ptr() as u32,
        0,
        flags,
    );
    let holder_vtable = mist.model() as usize;
    call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        (this + 0x544) as u32,
        mist.mat_clr_addr(),
    );
    call3_f64(
        ANM_MAT_CLR_SET_RATE,
        ro_f32(F_1_2) as f64,
        mist.mat_clr_addr(),
        0,
    );
}

/// Starts the attack_st clip, choosing the left or right variant from the sign of the yaw, at the
/// given rate.
///
/// # Original
/// - Ghidra: `FUN_80ac9230` at `0x80AC9230` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9230_FUN_80ac9230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: the animator rate handed to `0x80168FE0`.
/// - `this`: the actor; `+0x102` selects the side.
///
/// # Side effects
/// Binds and starts one attack clip, then sets its rate.
///
/// # Safety
/// `this` must be a live actor with bound animation holders.
///
/// # Confidence
/// medium - the table, the index expression and both calls are literal; the
/// `f64` rate is dropped from the Ghidra call site and restored by the caller.
pub unsafe fn mist_man_play_attack_st_clip_80ac9230(rate: f64, this: usize) {
    platform::in_frame(rel(0x80AC_9020u32), || mist_man_play_chr_anim_80ac9020(
        ro_f32(F_6) as f64,
        this,
        platform::read_u32(rel(W102_ATTACK_ST) + w102_attack_index(this)),
        1,
    ));
    call2_f64(FANM_SET_FRAME, rate, (this + 0x584) as u32);
}

/// Starts the attack_md clip, choosing the left or right variant from the sign of the yaw, at the
/// given rate.
///
/// # Original
/// - Ghidra: `FUN_80ac92a0` at `0x80AC92A0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac92a0_FUN_80ac92a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: the animator rate handed to `0x80168FE0`.
/// - `this`: the actor; `+0x102` selects the side.
///
/// # Side effects
/// Binds and starts one attack clip, then sets its rate.
///
/// # Safety
/// `this` must be a live actor with bound animation holders.
///
/// # Confidence
/// medium - identical to [`mist_man_play_attack_st_clip_80ac9230`] except for the table and the `0`
/// flag.
pub unsafe fn mist_man_play_attack_md_clip_80ac92a0(rate: f64, this: usize) {
    platform::in_frame(rel(0x80AC_9020u32), || mist_man_play_chr_anim_80ac9020(
        ro_f32(F_6) as f64,
        this,
        platform::read_u32(rel(W102_ATTACK_MD) + w102_attack_index(this)),
        0,
    ));
    call2_f64(FANM_SET_FRAME, rate, (this + 0x584) as u32);
}

/// Starts the attack_ed clip, choosing the left or right variant from the sign of the yaw, at the
/// given rate.
///
/// # Original
/// - Ghidra: `FUN_80ac9310` at `0x80AC9310` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9310_FUN_80ac9310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: the animator rate handed to `0x80168FE0`.
/// - `this`: the actor; `+0x102` selects the side.
///
/// # Side effects
/// Binds and starts one attack clip, then sets its rate.
///
/// # Safety
/// `this` must be a live actor with bound animation holders.
///
/// # Confidence
/// medium - identical to [`mist_man_play_attack_st_clip_80ac9230`] except for the table.
pub unsafe fn mist_man_play_attack_ed_clip_80ac9310(rate: f64, this: usize) {
    platform::in_frame(rel(0x80AC_9020u32), || mist_man_play_chr_anim_80ac9020(
        ro_f32(F_6) as f64,
        this,
        platform::read_u32(rel(W102_ATTACK_ED) + w102_attack_index(this)),
        1,
    ));
    call2_f64(FANM_SET_FRAME, rate, (this + 0x584) as u32);
}

/// Allocates the actor block, runs the dEn_c constructor, and builds its heap, model, animation,
/// mat_clr bank, allocator and the five effect sub-objects, returning the new actor or nothing if
/// the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ac7fd0` at `0x80AC7FD0` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7fd0_FUN_80ac7fd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates `0xBE0` bytes and initialises the whole object graph.
///
/// # Safety
/// The allocator and the `main.dol` sub-object constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable and every store are literal.
pub unsafe fn da_en_mist_man_c_class_init() -> usize {
    // observed: 0x802DCD74/0x802DCDC0 are the section prologue/epilogue
    // fragments, not functions; they only save and restore the frame.
    let object = call1(F_BASE_NW, 0xBE0) as usize;
    let mist = DaEnMistMan::at(object);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(W102_VT_80B59D88));

        call1(D_HEAP_ALLOCATOR_CT, mist.heap_addr());
        mist.set_res_file(0);
        call1(MDL_CT, (object + 0x544) as u32);
        call1(FANM_CT, mist.anim_addr());
        platform::write_u32(mist.anim_addr() as usize, rel(W102_VT_80B330E0));
        platform::write_u32(mist.mat_clr_addr() as usize, ANM_BASE_VTABLE as u32);
        mist.set_unk_5c0(0);
        mist.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, (object + 0x5C8) as u32);
        platform::write_u32(mist.mat_clr_addr() as usize, W102_WORD_80329518);
        mist.set_unk_5e4(0);

        let breath = object + 0x628;
        call1(EFFECT_CT, breath as u32);
        EGGEffectInit::at(breath).set_vtable(W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        let breath = object + 0x750;
        call1(EFFECT_CT, breath as u32);
        EGGEffectInit::at(breath).set_vtable(W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        let breath = object + 0x878;
        call1(EFFECT_CT, breath as u32);
        EGGEffectInit::at(breath).set_vtable(W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        let breath = object + 0x9A0;
        call1(EFFECT_CT, breath as u32);
        EGGEffectInit::at(breath).set_vtable(W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        // observed: the fifth slot ends 0x118 bytes before the block does,
        // so the compiler emits only the vtable store for it.
        let breath = mist.damage_fx_addr() as usize;
        call1(EFFECT_CT, breath as u32);
        EGGEffectInit::at(breath).set_vtable(rel(W102_VT_80B4C310));
    }
    object // r3: the new actor, or 0 (`mr r3,r29`)
}

/// Clears one link of a chain and deletes it when the count is positive; returns the link
/// unchanged.
///
/// # Original
/// - Ghidra: `FUN_80aca9a0` at `0x80ACA9A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aca9a0_FUN_80aca9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the link to detach; may be null.
/// - `count`: only a positive value re-arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - the null guard, both calls and the identity return are literal.
pub unsafe fn s_f_state_virtual_id_da_en_mist_man_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// Forwards its second argument through the draw slot of the first argument's interface descriptor.
///
/// # Original
/// - Ghidra: `FUN_80acaac0` at `0x80ACAAC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acaac0_FUN_80acaac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_mist_man_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards its second argument through the preDraw slot of the first argument's interface
/// descriptor.
///
/// # Original
/// - Ghidra: `FUN_80acaaf0` at `0x80ACAAF0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acaaf0_FUN_80acaaf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_mist_man_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_mist_man_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 132b.12 `0x80AC8850` side-based hit-record builder ---------------------

/// Fills the death record from a contact with another actor: the knock-back speed depends on the
/// contact side and the other actor's horizontal speed, and the record stores the other actor's
/// player index.
///
/// # Original
/// - Ghidra: `FUN_80ac8850` at `0x80AC8850` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8850_FUN_80ac8850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the record owner; `+0xAC`/`+0xD0` x and x-velocity, `+0x414` the
///   record base.
/// - `other`: the tracked actor; `+0xAC`/`+0xD0` its x pair, `+0xE8` its x speed,
///   `+0x60` vtable.
/// - `param`: stored verbatim at `+0x428`.
/// - `scale`: incoming multiplier (the export loses it as `extraout_f1`).
///
/// # Side effects
/// Writes the nine record words at `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live; `other`'s vtable slot `+0x6C` must return a
/// readable byte.
///
/// # Confidence
/// medium - the record, the template words and the multiply order are literal,
/// but `docs/SPEC_WAVE149_ENEMIES.md` attributes the speed to `this+0xE8`; the
/// raw stream (`lfs f0,0xE8(r28)`, `r28 = r4`) reads `other+0xE8`, which is what
/// this body does.
pub unsafe fn mist_man_fill_death_record_scaled_speed_80ac8850(this: usize, other: usize, param: u32, scale: f32) {
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    // observed: f1 = this.x + this.vx, f2 = other.x + other.vx.
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (body.pos().x() + body.center_offset().x()) as f64,
        (DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x()) as f64,
    ) as u8;

    let player_ptr = call1(
        vmethod(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    let player = platform::read_u8(player_ptr);

    let base = Tbl80B30558::at(rel(F_1_4)).arr_0(side as usize);
    let value = (base + ro_f32(F_0_4_2) * DBaseActor::at(other).speed().x()) * scale;

    en.set_death_pending(1);
    en.set_death_speed_x(value);
    en.set_death_speed_y(ro_f32(F_2));
    en.set_death_fall_limit(ro_f32(F_NEG_6));
    en.set_death_accel(ro_f32(F_NEG_0_1875_2));
    en.set_death_state(platform::read_u32(rel(0x80B3_0570)));
    en.set_death_unk_428(param);
    en.set_death_unk_42c(0xFFFF_FFFF);
    en.set_death_variant(side);
    en.set_death_killer_slot(player);
}
