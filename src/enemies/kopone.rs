//! `daEnKopone_c`, the fish bone (38 functions).
//!
//! It swims a span around its spawn point (`Swim`, `Turn`), lunges at a player ahead of it
//! (`Attack_wait`, `Attack_swim`, `AttackRevivalWait`) and breaks into four pieces when it hits a
//! wall (`Die`). Start at [`da_en_kopone_create`] (create), then the state handlers; [`kopone_try_acquire_target_player_80ab1b10`]
//! picks the target and [`kopone_load_models_and_anims_80ab1510`] builds the models.
//!
//! Fields: `layouts/enemies-hz/daEnKopone_c.json`.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl80B2FB10, Tbl80B2FB50, Tbl80B54C00};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};

/// `m3d::anmMatClr_c::getFrameMax( long ) const`.
const ANM_MAT_CLR_GET_FRAME_MAX: usize = 0x8016_6360;
/// `m3d::bmdl_c::getResMat( unsigned long ) const`.
const BMDL_GET_RES_MAT: usize = 0x8016_8480;
/// `m3d::bmdl_c::setTevColor( unsigned long, _GXTevRegID, _GXColor, bool )`.
const BMDL_SET_TEV_COLOR: usize = 0x8016_85E0;
/// `m3d::bmdl_c::setTevKColor( unsigned long, _GXTevKColorID, _GXColor, bool )`.
const BMDL_SET_TEV_K_COLOR: usize = 0x8016_8880;
/// `m3d::scnLeaf_c::setPriorityDraw( int, int )`.
const SCN_LEAF_SET_PRIORITY_DRAW: usize = 0x8016_A2A0;
/// `nw4r::g3d::ResMdl::GetResMatNumEntries( void ) const`.
const RES_MDL_GET_RES_MAT_NUM_ENTRIES: usize = 0x8023_B8C0;
/// `nw4r::g3d::ResMatTevColor::GXGetTevKColor( _GXTevKColorID, _GXColor* ) const`.
const RES_MAT_TEV_COLOR_GX_GET_TEV_K_COLOR: usize = 0x8023_D460;
use super::common_ag::*;
use crate::game::layouts::{Ang3, DActor, DActorMultiState, DaEnKopone, FBase, Vec3};
use crate::platform::rel;

// Constants the code reads from the module's data (values in the comments), and the addresses of
// its strings, tables and state ID objects.
const ZERO: usize = EN86_FLOAT_80B2FAE4; // 0.0
const ONE: usize = EN86_FLOAT_80B2FAF0; // 1.0
const CEILING_MARGIN: usize = EN86_FLOAT_80B2FADC; // 16.0
const HALF: usize = EN86_FLOAT_80B2FB4C; // 0.5
const TWO: usize = EN86_FLOAT_80B54BA4; // 2.0
const ATTACK_RANGE: usize = EN86_FLOAT_80B54BAC; // 128.0
const QUARTER_TURN_HALF: usize = EN86_HALF_80B54BB8; // 0x4000 (halfword)
const F32_80B2FA74: usize = EN86_F32_80B2FA74; // the halfword pair 0x4000, 0xC000 (passed by address)
const PROBE_BLOCK: usize = EN86_DAT_80B2FA78; // block passed by address to the contact probe
const STATE_TURN: usize = EN86_DAT_80B75010; // daEnKopone_c::StateID_Turn
const STATE_ATTACK_WAIT: usize = EN86_DAT_80B75050; // daEnKopone_c::StateID_Attack_wait
const STATE_DIE: usize = EN86_DAT_80B75110; // daEnKopone_c::StateID_Die
const EFFECT_BURST_1: usize = EN86_STR_80B54C9C; // "Wm_en_burst_water01"
const EFFECT_BURST_2: usize = EN86_STR_80B54CB0; // "Wm_en_burst_water02"
const MODEL_NAME: u32 = W129_STR_FISHBONE; // "fishbone"
const PATH_ARCHIVE: u32 = W129_STR_FISHBONE_BRRES; // "g3d/fishbone.brres"
const CLIP_SWIM: u32 = W129_STR_SWIM; // "swim"
const CLIP_ATTACK_START: u32 = W129_STR_ATTACK_ST; // "attack_st"
const MODEL_EYE_LIGHT: u32 = W129_STR_FISH_BONE_EYE_LIGHT; // "fish_bone_eye_light"
const MODEL_EYE_LIGHT_MASK: u32 = W129_STR_FISH_BONE_EYE_LIGHT_MASK; // "fish_bone_eye_light_mask"
const CALLBACK_BLOCK: u32 = W131_DAT_80A0B5A0; // code bytes passed as the callback block
const EMITTER_Y_OFFSET: usize = W131_DAT_80B2FB00; // 10.5
const F0_9: usize = W131_DAT_80B2FB04; // 0.9
const F32_32: usize = W131_DAT_80B2FB0C; // 32.0
const MIN_SPEED_SCALE: usize = W131_DAT_80B54BA8; // 1.2
const SPEED_SCALE_DECAY: usize = W131_DAT_80B54BB0; // 0.025
const STATE_REVIVAL_WAIT: u32 = W131_TOKEN_80B750D0; // daEnKopone_c::StateID_AttackRevivalWait
const EIGHT: usize = W132_DAT_80B2FAE8; // 8.0
const PIECE_DRAG: usize = W132_DAT_80B2FB88; // 0.015
const TABLE_PIECE_SPEED_X: usize = W132_TABLE_80B2FB5C; // f32[4] = -0.25, 0.1, 0.5, -0.3
const TABLE_PIECE_SPEED_Y: usize = W132_TABLE_80B2FB74; // f32[4] = 1.0, 1.5, 1.0, 1.5
const AIM_STEP: usize = W133_DAT_80B54BBA; // 128 (halfword)
const STATE_ATTACK_SWIM: u32 = W133_TOKEN_80B75090; // daEnKopone_c::StateID_Attack_swim
const NEG_1_4096: usize = W137_DAT_80B2FB38; // -1/4096
const F3_4096: usize = W137_DAT_80B2FB3C; // 3/4096
const INT_TO_F64_BIAS: usize = W137_DAT_80B2FB40; // 2^52 + 2^31 (double)
const TABLE_EFFECT_OFFSET: usize = W139_TABLE_80B2FB30; // f32[2] = 6.0, -6.0
const NEG_4: usize = W143_F32_80B2FAE0; // -4.0
const TWELVE: usize = W143_F32_80B2FAEC; // 12.0
const ANGLE_SCALE: usize = W143_F32_80B2FB48; // 1/256
const STATE_SWIM: usize = W144_DAT_80B74FD0; // daEnKopone_c::StateID_Swim
const SWIM_SPEED: usize = W144_F32_80B54BA0; // 0.3
const TABLE_CLIP_FLAGS: usize = W153_U32_80B2FB20; // u32[3] = 0, 0, 0 (loop flags)
const TABLE_CLIP_NAMES: usize = W153_U32_80B54C90; // u32[3] = "swim", "attack_st", "attack"
const TABLE_DIRECTION: usize = 0x80B2_FB50; // f32[2] = 1.0, -1.0, by facing
const ROW_ORIGIN_Y: usize = 0x80B2_FAD8; // 1532.0
const MODEL_SCALE: usize = 0x80B5_4B9C; // 1.0
const LIGHT_FADE_STEP: usize = 0x80B5_4BB4; // 5.0
const CC_DATA: usize = 0x80B2_FA90; // zero block passed to the collision setup
const BC_DATA_1: usize = 0x80B2_FAB4; // zero block passed to the block-collision setup
const BC_DATA_2: usize = 0x80B2_FAC0; // second block
const BC_DATA_3: usize = 0x80B2_FACC; // third block
const VISIBLE_OFFSET_X: usize = 0x80B2_FA80; // 0.0
const VISIBLE_OFFSET_Y: usize = 0x80B2_FA84; // 0.0
const VISIBLE_WIDTH: usize = 0x80B2_FA88; // 32.0
const VISIBLE_HEIGHT: usize = 0x80B2_FA8C; // 16.0
const ACCEL: usize = 0x80B2_FAF4; // 0.03125

impl DaEnKopone {
    /// Position of broken piece `i` (0..4).
    fn piece_position(&self, i: usize) -> Vec3 {
        Vec3 { addr: self.piece_pos_addr() + i as u32 * 0xC }
    }

    /// Velocity of broken piece `i` (0..4).
    fn piece_velocity(&self, i: usize) -> Vec3 {
        Vec3 { addr: self.piece_speed_addr() + i as u32 * 0xC }
    }

    /// Rotation of broken piece `i` (0..4).
    fn piece_rotation(&self, i: usize) -> Ang3 {
        Ang3 { addr: self.piece_angle_addr() + i as u32 * 6 }
    }

    /// Address of the x speed target of broken piece `i` (0..4).
    fn piece_target_addr(&self, i: usize) -> usize {
        self.piece_target_speed_addr() as usize + i * 4
    }
}



/// `StateID_Swim` execute: swim along, straightening up, turn around at the end of the span and
/// start an attack when a player is in the aim window.
///
/// # Original
/// - Ghidra: `FUN_80ab2050` at `0x80AB2050` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2050_FUN_80ab2050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Runs the base per-frame step `0x800955F0`, recentres the `+0x100` heading
/// toward `0` at rate `0x200`, dispatches `0x80B75010` when the actor has
/// passed its X limit, asks the owner object at `+0x394` whether the actor is
/// still relevant (dispatch `0x80B75050` when it is not), then runs
/// [`kopone_call_model_vslot_1c_80ab1df0`] and the `0x40`-frame countdown.
///
/// # Safety
/// `this` must be live, and the two holder vtable chains (`+0x394` and
/// `+0x544`) must be valid.
///
/// # Confidence
/// medium - every call and offset is literal; the `result == 0` test is the
/// export's `(-result | result) >> 31 == 0`, and the roles of the two
/// dispatched state records come from their use as virtual-call arguments.
pub unsafe fn da_en_kopone_execute_state_swim(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let kopone = DaEnKopone::at(this);
    call1(D_EN_POS_MOVE, this as u32);
    if platform::in_frame(rel(0x80AB_1EC0u32), || kopone_try_break_on_bg_check_80ab1ec0(this)) != 0 {
        return;
    }
    let mut heading = GuestLocal::new(DBaseActor::at(this).angle().x());
    call3(S_LIB_CHASE_ANGLE, heading.as_mut_ptr() as u32, 0, 0x200);
    DBaseActor::at(this).angle().set_x(*heading);
    if DActor::at(this).facing() == 0 {
        if kopone.anchor_pos().x() + kopone.span_right() < pos.x() {
            change_actor_state(this, STATE_TURN);
        }
    } else if pos.x() < kopone.anchor_pos().x() + kopone.span_left() {
        change_actor_state(this, STATE_TURN);
    }
    if actor_state_is(this, STATE_TURN) == 0 && platform::in_frame(rel(0x80AB_1B10u32), || kopone_try_acquire_target_player_80ab1b10(this)) != 0 {
        change_actor_state(this, STATE_ATTACK_WAIT);
    }
    kopone_call_model_vslot_1c_80ab1df0(this);
    call1(rel(EN86_FN_80AB1830), this as u32);
}

/// `StateID_Attack_wait` initialize: play `swim` and wait 40 frames.
///
/// # Original
/// - Ghidra: `FUN_80ab2280` at `0x80AB2280` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2280_FUN_80ab2280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Rebinds the variant clip through `0x80AB1780` with blend rate `1.0` and
/// arms the `0x28`-frame timer at `+0x998`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// medium - the variant index, the blend rate and the timer are literal; the
/// callee itself is not translated (its export carries GQR artefacts).
pub unsafe fn da_en_kopone_initialize_state_attack_wait(this: usize) {
    let kopone = DaEnKopone::at(this);
    call3_f64(
        rel(EN86_FN_80AB1780),
        ro_f32(ONE) as f64,
        this as u32,
        1,
    );
    kopone.set_frame_timer(0x28);
}

/// `StateID_Attack_swim` initialize: play `attack` and set the lunge speed to 2.0 for 10 frames.
///
/// # Original
/// - Ghidra: `FUN_80ab23f0` at `0x80AB23F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab23f0_FUN_80ab23f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Rebinds the variant clip through `0x80AB1780` with blend rate `1.0`, stores
/// `2.0` at `+0x958`, `1` at `+0x994` and arms the `10`-frame timer at
/// `+0x998`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// medium - the three stores and the variant index are literal; the `+0x958`
/// and `+0x994` roles are inferred from [`da_en_kuribo_execute_state_born_split2`]'s consumers.
pub unsafe fn da_en_kopone_initialize_state_attack_swim(this: usize) {
    let kopone = DaEnKopone::at(this);
    call3_f64(
        rel(EN86_FN_80AB1780),
        ro_f32(ONE) as f64,
        this as u32,
        2,
    );
    kopone.set_speed_scale(ro_f32(TWO));
    kopone.set_unk_994(1);
    kopone.set_frame_timer(10);
}

/// `StateID_Attack_swim` execute: swim along the aim direction, slowing to 1.2; once off screen,
/// hide and go to `StateID_AttackRevivalWait`.
///
/// # Original
/// - Ghidra: `FUN_80ab2460` at `0x80AB2460` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2460_FUN_80ab2460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the water-burst actor; `+0x998` is the `u16` frame timer,
///   `+0x8B4/+0x8B8` the two cached displacement floats, `+0x958` the rate,
///   `+0xE8..+0xF0` the velocity, `+0x73C`/`+0x794` the two effect holders,
///   `+0x988` the second-holder gate and `+0xAC` the position.
///
/// # Side effects
/// Decrements the timer, may dispatch the hidden state at `+0x60` slot `+0xD4`,
/// normalises the displacement, ramps the rate down to `1.2`, writes the
/// velocity, runs the base update with `(0, vy, vx)`, and on the active path
/// emits sound cue `0x208`, the two holder slot-`0x14` calls, the angle sweep
/// and the `0x40`-frame countdown.
///
/// # Safety
/// The actor, its `+0x60` vtable, both holders and the sound manager at
/// `0x80429D5C` must be live.
///
/// # Confidence
/// high - every field, constant and call is literal in the export; the `f1`
/// operand of `0x8006CD40` is the literal `0.0` (not `v[2]*rate`).
pub unsafe fn da_en_kopone_execute_state_attack_swim(this: usize) {
    let speed = DBaseActor::at(this).speed();
    let kopone = DaEnKopone::at(this);
    // 0x80AB247C: tick the `u16` frame timer.
    if kopone.frame_timer() != 0 {
        kopone.set_frame_timer(kopone.frame_timer() - 1);
    }

    // 0x80AB2498: the expired timer gates the hidden-state path.
    if kopone.frame_timer() == 0 && call1(rel(W131_FN_80AB1CE0), this as u32) == 0 {
        change_actor_state(this, STATE_REVIVAL_WAIT);
        return;
    }

    // 0x80AB24CC: three-float direction from the two cached displacements.
    let mut direction = GuestLocal::new([
        kopone.aim_dir().x().to_bits(),
        kopone.aim_dir().y().to_bits(),
        ro_u32(ZERO),
    ]);
    call1(W131_FN_80170A00, direction.as_mut_ptr() as u32);

    // 0x80AB24F0: decrement the rate and clamp it to the floor.
    let mut rate = kopone.speed_scale() - ro_f32(SPEED_SCALE_DECAY);
    kopone.set_speed_scale(rate);
    if rate <= ro_f32(MIN_SPEED_SCALE) {
        rate = ro_f32(MIN_SPEED_SCALE);
        kopone.set_speed_scale(rate);
    }

    // 0x80AB251C: scale the unit vector; the z slot is a literal zero.
    let vx = f32::from_bits(direction[0]) * rate;
    let vy = f32::from_bits(direction[1]) * rate;
    speed.set_x(vx);
    speed.set_y(vy);
    speed.set_z(ro_f32(ZERO));

    // 0x80AB255C: note the argument order - `f1` is the zero z slot.
    call4_f64_f64_f64(
        D_BASE_ACTOR_POS_MOVE,
        ro_f32(ZERO) as f64,
        vy as f64,
        vx as f64,
        this as u32,
    );

    if call1(rel(W131_FN_80AB1EC0), this as u32) != 0 {
        return;
    }

    // 0x80AB2580: height clamp only while the timer still runs.
    if kopone.frame_timer() != 0 {
        call1(rel(W131_FN_80AB1CA0), this as u32);
    }

    // 0x80AB2598: sound position record and cue `0x208`.
    let mut position = GuestLocal::new([0u32; 4]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        DBaseActor::at(this).pos().addr,
    );
    call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        platform::read_u32(W131_PTR_80429D5C),
        0x208,
        FBase::at(this).id(),
        position.as_ptr() as u32,
        0,
    );

    call1(rel(W131_FN_80AB1FA0), this as u32);

    // 0x80AB25CC: refresh both effect holders.
    w131_vt(kopone.light_anim_addr() as usize, 0x14);
    if kopone.has_eye_light() == 1 {
        w131_vt(kopone.light_mask_anim_addr() as usize, 0x14);
    }

    call1(rel(W131_FN_80AB1DF0), this as u32);
    call1(rel(W131_FN_80AB1830), this as u32);
}

/// `StateID_Die` initialize: the fish breaks into four pieces; sets their positions, speeds, spins
/// and the fall.
///
/// # Original
/// - Ghidra: `FUN_80ab2840` at `0x80AB2840` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2840_FUN_80ab2840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail owner; `+0xAC..+0xB4` is the current position, `+0x8CC`
///   the four samples, `+0x908`/`+0x968` the `u` copies with `v` at `+0x90C`
///   and `w` at `+0x910`, `+0x93E` the four three-halfword blocks, `+0x95C` the
///   sample rate, `+0x960`/`+0x978` the two ext seeds, `+0x988` the gate for the
///   last helper.
///
/// # Side effects
/// Writes 4 x 12 position bytes, 4 x 3 texture coordinates, 4 x 3 halfwords,
/// the two `+0x968` copies and the six scalar fields at `+0xF8`, `+0xEC`,
/// `+0x114`, `+0x978`, `+0x960` and `+0x95C`, then calls `0x8008C380`,
/// `0x80AB1A00` and, when `+0x988 == 1`, `0x80166340`.
///
/// # Safety
/// The actor and the two holders reached by the calls must be live.
///
/// # Confidence
/// high - the loop body, the four tables, the ext words and all three calls are
/// literal; only the `u`/`v`/`w` field *names* are inferred from the sibling
/// four-sample writers.
pub unsafe fn da_en_kopone_initialize_state_die(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let kopone = DaEnKopone::at(this);
    let eight = ro_f32(EIGHT);
    let zero = ro_f32(ZERO);

    for k in 0..4 {
        let position = kopone.piece_position(k);
        let (x, y, z) = (pos.x(), pos.y(), pos.z());
        position.set_x(x);
        // observed: the raw y is stored first, then overwritten by `y + 8.0`.
        position.set_y(y);
        position.set_z(z);
        position.set_y(y + eight);
        let speed_x = read_f32(rel(TABLE_PIECE_SPEED_X) + k * 4);
        let speed_y = read_f32(rel(TABLE_PIECE_SPEED_Y) + k * 4);
        let velocity = kopone.piece_velocity(k);
        velocity.set_x(speed_x);
        write_f32(kopone.piece_target_addr(k), speed_x);
        velocity.set_y(speed_y);
        velocity.set_z(zero);
        let rotation = kopone.piece_rotation(k);
        rotation.set_x(0);
        rotation.set_y(0x4000);
        rotation.set_z(0);
    }

    // 0x80AB2940: the six scalar seeds, in the original store order.
    DBaseActor::at(this).speed_target().set_y(read_f32(W132_DAT_8042C1C0));
    DBaseActor::at(this).speed().set_y(read_f32(W132_DAT_8042C1BC));
    DBaseActor::at(this).set_gravity(read_f32(W132_DAT_8042C1B8));
    kopone.set_piece_fall_limit(read_f32(W132_DAT_8042C1C0));
    kopone.set_piece_gravity(read_f32(W132_DAT_8042C1B8));
    kopone.set_piece_drag(ro_f32(PIECE_DRAG));

    call1(D_CC_RELEASE, DActor::at(this).cc().addr);
    call1(rel(W132_FN_80AB1A00), this as u32);
    if kopone.has_eye_light() == 1 {
        call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.light_mask_anim_addr(), 3, 0);
    }
}

/// `StateID_Attack_wait` execute: once the wait is over and the fish points at the player, start
/// the lunge (`StateID_Attack_swim`).
///
/// # Original
/// - Ghidra: `FUN_80ab22d0` at `0x80AB22D0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab22d0_FUN_80ab22d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the fishbone actor; `+0x998` is a frame countdown, `+0x8B4` the
///   aim block, `+0x73C`/`+0x794` the two pad sub-objects and `+0x988` the pad
///   selector.
///
/// # Side effects
/// Decrements the countdown (never below zero), plays cue `519` at the actor
/// position, dispatches `+0xD4` with `0x80B75090` when the aim succeeds with a
/// zero timer, updates both pad sub-objects and runs the two chain tails.
///
/// # Safety
/// The sound system at `0x80429D5C`, the actor's class vtable and both pad
/// sub-objects must be live.
///
/// # Confidence
/// medium - every store, branch and call site is literal; the roles of the aim
/// block and the two pad sub-objects are inferred from the sibling chain steps.
pub unsafe fn da_en_kopone_execute_state_attack_wait(this: usize) {
    let kopone = DaEnKopone::at(this);
    // observed: a load/compare/store triple, not `addic.`.
    let timer = kopone.frame_timer();
    if timer != 0 {
        kopone.set_frame_timer(timer - 1);
    }

    call1(rel(W133_FN_80AB1B10), this as u32);

    let id = FBase::at(this).id();
    let system = platform::read_u32(W132_PTR_80429D5C);
    let mut position = GuestLocal::new([0u32; 3]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, DBaseActor::at(this).pos().addr);
    call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        system,
        0x207,
        id,
        position.as_mut_ptr() as u32,
        0,
    );

    let angle = (platform::read_u16(rel(AIM_STEP)) as i16) as i32 as u32;
    let aimed = call3(rel(W133_FN_80AB1D60), this as u32, kopone.aim_dir().addr, angle);
    if aimed != 0 && kopone.frame_timer() == 0 {
        change_actor_state(this, STATE_ATTACK_SWIM);
    }

    call1(rel(W133_FN_80AB1900), this as u32);
    w131_vt(kopone.light_anim_addr() as usize, 0x14);
    if kopone.has_eye_light() == 1 {
        w131_vt(kopone.light_mask_anim_addr() as usize, 0x14);
    }
    call1(rel(W133_FN_80AB1DF0), this as u32);
    call1(rel(W133_FN_80AB1830), this as u32);
}

/// `StateID_AttackRevivalWait` initialize: restart the eye light animations and play `attack_st`.
///
/// # Original
/// - Ghidra: `FUN_80ab2620` at `0x80AB2620` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2620_FUN_80ab2620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x73C` and `+0x794` are pad sub-objects.
///
/// # Side effects
/// Two `0x80166340(record, 3, 0)` stores, one conditional on `+0x988 == 1`,
/// then `0x80AB1780(1.0f, this, 1)` and `+0x104 = 0`.
///
/// # Safety
/// `this` and the two pad records must be live.
///
/// # Confidence
/// high - the `0x988` guard, both calls and both stores are literal.
pub unsafe fn da_en_kopone_initialize_state_attack_revival_wait(this: usize) {
    let kopone = DaEnKopone::at(this);
    let _ = call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.light_anim_addr(), 3, 0);
    if kopone.has_eye_light() == 1 {
        let _ = call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.light_mask_anim_addr(), 3, 0);
    }
    let _ = call3_f64(
        rel(W137_FN_80AB1780),
        ro_f32(ONE) as f64,
        this as u32,
        1,
    );
    DBaseActor::at(this).angle().set_z(0);
}

// --- 126b.5 `0x80AB21D0` `daEnKopone_c` state step ---------------------------

/// `StateID_Turn` execute: keep swimming with the new heading until it has turned, then go back to
/// `StateID_Swim`.
///
/// # Original
/// - Ghidra: `FUN_80ab21d0` at `0x80AB21D0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab21d0_FUN_80ab21d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnKopone_c` actor; `+0x60` the vtable, `+0x102` the `s16`
///   yaw (read only), `+0x0E8` the yaw speed.
///
/// # Side effects
/// Writes `+0x0E8`; may call the `+0xD4` vtable slot with `0x80B74FD0`, plus
/// `0x800955F0`, `0x80AB1890`, `0x80AB1DF0` and `0x80AB1830`.
///
/// # Safety
/// The actor and its vtable must be live; `0x80B74FD0` is a `main.dol` record
/// the callee expects.
///
/// # Confidence
/// high - the probe gate, the `0.3` gain, the `0x80B74FD0` argument and the
/// three-way sub-step branch are literal; the `qr3` load is the pinned widen.
pub unsafe fn da_en_kopone_execute_state_turn(this: usize) {
    if platform::in_frame(rel(0x80AB_1A10u32), || kopone_try_take_armed_contact_80ab1a10(this)) != 0 {
        change_actor_state(this, STATE_SWIM);
    }

    let yaw = DBaseActor::at(this).angle().y();
    DBaseActor::at(this).speed().set_x(ro_f32(SWIM_SPEED)
            * w141_sin16((yaw as u16) as f32 * ro_f32(ANGLE_SCALE)));

    let _ = call1(D_EN_POS_MOVE, this as u32);
    if platform::in_frame(rel(0x80AB_1EC0u32), || kopone_try_break_on_bg_check_80ab1ec0(this)) == 0 {
        kopone_set_collision_offsets_from_yaw_80ab1890(this);
        kopone_call_model_vslot_1c_80ab1df0(this);
        kopone_tick_light_effect_timer_80ab1830(this);
    }
}

// --- 131b.7 `0x80AB26A0` two-clause arrival gate into the dash state --------

/// `StateID_AttackRevivalWait` execute: when the player is back in range and the fish points at it,
/// set off at 0.3 and return to `StateID_Swim`.
///
/// # Original
/// - Ghidra: `FUN_80ab26a0` at `0x80AB26A0` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab26a0_FUN_80ab26a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy; `+0x100` heading, `+0x348` side byte,
///   `+0x73C`/`+0x794` element holders, `+0x988` variant flag, `+0x890` snapshot.
///
/// # Side effects
/// Two holder methods, one range test, the aim step, two holder commits, the
/// `+0x890..+0x898` snapshot and possibly a state dispatch.
///
/// # Safety
/// Both holders, their vtables and the `+0x73C` element table must be live.
///
/// # Confidence
/// high - the two clauses, the `+-0.3` latch, the three-word snapshot and the
/// `8.0` rebind are literal; `kopone_step_angle_x_toward_direction_80ab1d60`'s dropped return is recovered by
/// [`w149_aim`].
pub unsafe fn da_en_kopone_execute_state_attack_revival_wait(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let speed = DBaseActor::at(this).speed();
    let kopone = DaEnKopone::at(this);
    if kopone.has_eye_light() == 1 {
        call1(vmethod(kopone.light_mask_anim_addr() as usize, 0, 0x14), kopone.light_mask_anim_addr());
    }
    call1(vmethod(kopone.light_anim_addr() as usize, 0, 0x14), kopone.light_anim_addr());

    let mut arrived: i32 = if call2(ANM_MAT_CLR_IS_STOP, kopone.light_anim_addr(), 0) != 0 {
        1
    } else {
        0
    };
    kopone_call_model_vslot_1c_80ab1df0(this);

    let mut direction = GuestLocal::new([0u32; 3]);
    let base = direction.as_mut_ptr() as usize;
    platform::write_u32(
        base,
        Tbl80B2FB50::at(rel(TABLE_DIRECTION)).arr_0(DActor::at(this).facing() as usize),
    );
    platform::write_u32(base + 4, platform::read_u32(rel(ZERO)));
    platform::write_u32(base + 8, platform::read_u32(rel(ZERO)));

    // observed: `bl 0x80AB1D60`; `w149_aim` is its body, so its calls run in
    // that function's frame.
    let rate = read_i16(rel(AIM_STEP)) as i32;
    if crate::platform::in_frame(rel(0x80AB_1D60u32), || w149_aim(this, base, rate)) != 0 {
        arrived += 1;
    }
    platform::in_frame(rel(0x80AB_1900u32), || kopone_place_collision_along_tilt_80ab1900(this));

    if arrived == 2 {
        if DActor::at(this).facing() == 0 {
            speed.set_x(read_f32(rel(SWIM_SPEED)));
        } else {
            speed.set_x(-read_f32(rel(SWIM_SPEED)));
        }
        DBaseActor::at(this).speed_target().set_x(speed.x());
        speed.set_y(f32::from_bits(platform::read_u32(rel(ZERO))));
        kopone.anchor_pos().set_x(pos.x());
        kopone.anchor_pos().set_y(pos.y());
        kopone.anchor_pos().set_z(pos.z());
        call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.light_anim_addr(), 1, 0);
        if kopone.has_eye_light() == 1 {
            call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.light_mask_anim_addr(), 1, 0);
        }
        call3_f64(rel(EN86_FN_80AB1780), read_f32(rel(EIGHT)) as f64, this as u32, 0);
        change_actor_state(this, STATE_SWIM);
    }
    kopone_tick_light_effect_timer_80ab1830(this);
}

// --- 131b.10 `0x80AB29C0` 5-link chain integrator ---------------------------

/// `StateID_Die` execute: move and spin the four pieces and fade the eye light.
///
/// # Original
/// - Ghidra: `FUN_80ab29c0` at `0x80AB29C0` (376 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab29c0_FUN_80ab29c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain actor; `+0x8C0` link positions, `+0x900` velocities,
///   `+0x938` angle triples, `+0x964` per-axis targets, `+0x768`/`+0x794`
///   holders, `+0x988` variant flag, `+0x9A0` timer.
///
/// # Side effects
/// Advances every moving link and may finalise both holders.
///
/// # Safety
/// Both holders and their vtables must be valid; the link arrays must hold four
/// entries past their base.
///
/// # Confidence
/// high - the biased pointer bases are de-biased to `+0x8CC`, `+0x93E` and
/// `+0x968`, only the second and third halfword of each triple move, and the
/// timer is an exact `-5` with a `0` floor.
pub unsafe fn da_en_kopone_execute_state_die(this: usize) {
    let kopone = DaEnKopone::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    let zero = read_f32(rel(ZERO));
    for axis in 1..5usize {
        let piece = axis - 1;
        let rotation = kopone.piece_rotation(piece);
        let spin_x = rotation.x();
        rotation.set_x(spin_x.wrapping_add(0x400));
        let spin_y = rotation.y();
        rotation.set_y(spin_y.wrapping_add(0x200));
        kopone_add_piece_gravity_to_speed_y_clamped_80ab1f70(this, axis);
        kopone_step_piece_speed_x_toward_target_80ab1f10(this, axis);
        if kopone.piece_velocity(piece).y() < zero {
            write_f32(kopone.piece_target_addr(piece), zero);
        }
        for lane in 0..3usize {
            let target = kopone.piece_position(piece).addr as usize + lane * 4;
            let velocity = kopone.piece_velocity(piece).addr as usize + lane * 4;
            write_f32(target, read_f32(target) + read_f32(velocity));
        }
    }

    call1(vmethod(kopone.pieces_anim_addr() as usize, 0, 0x14), kopone.pieces_anim_addr());

    if kopone.has_eye_light() == 1 {
        call1(vmethod(kopone.light_mask_anim_addr() as usize, 0, 0x14), kopone.light_mask_anim_addr());
        let timer = kopone.light_level();
        if timer != 0 {
            // observed: the `2^52+2^31` fold then `fctiw`; the value is integral
            // so the truncating cast is exact.
            let next = (timer as f32 - read_f32(rel(LIGHT_FADE_STEP))) as i32;
            kopone.set_light_level(next as u32);
            if next < 1 {
                kopone.set_light_level(0);
            }
        }
    }
}


/// Destructor: frees the object when the flag asks for it.
///
/// # Original
/// - Ghidra: `FUN_80ab3100` at `0x80AB3100` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3100_FUN_80ab3100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to release; zero is accepted.
/// - `free_flag`: positive values free the block through `0x802B9280`.
///
/// # Returns
/// `this`, so a caller can chain the release.
///
/// # Side effects
/// Calls the destructor `0x8015F800` and possibly the heap release.
///
/// # Safety
/// `this` must be a live instance of this class or zero.
///
/// # Confidence
/// high - both guards and both calls are literal; the comma operator in the
/// export means the destructor always runs before the flag test.
pub unsafe fn s_f_state_virtual_id_da_en_kopone_destruct(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if free_flag > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Destructor thunk for the second base class.
///
/// # Original
/// - Ghidra: `FUN_80ab3220` at `0x80AB3220` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3220_FUN_80ab3220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: enclosing object (`param_1`).
/// - `state`: state record forwarded twice (`param_2`).
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand of `0x802DCBFC` is modelled by `interface_call`.
///
/// # Confidence
/// medium - the visible call is exact, the hidden operand is not.
pub unsafe fn s_f_state_id_da_en_kopone_execute_state(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as call_interface_slot_24_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x18);
}

/// Destructor thunk for the third base class.
///
/// # Original
/// - Ghidra: `FUN_80ab3250` at `0x80AB3250` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3250_FUN_80ab3250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: enclosing object.
/// - `state`: state record forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kopone_execute_state`].
///
/// # Confidence
/// medium - byte-for-byte identical to [`s_f_state_id_da_en_kopone_execute_state`].
pub unsafe fn s_f_state_id_da_en_kopone_finalize_state(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as call_interface_slot_24_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x24);
}


/// Looks for an attack target: a player in the right state, within 128 units and ahead of the fish;
/// stores the direction and the player.
///
/// # Original
/// - Ghidra: `FUN_80ab1b10` at `0x80AB1B10` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1b10_FUN_80ab1b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `Wm_en_burst_water` actor.
///
/// # Returns
/// `1` when a player passed every gate and the snapshot was stored, else `0`.
///
/// # Side effects
/// Writes `+0x8B4..+0x8BC` and `+0x99C`.
///
/// # Safety
/// `this` must be live; the player object returned by `0x80064740` must still
/// be valid when its character byte is read through vtable slot `+0x6C`.
///
/// # Confidence
/// medium - every gate and store is literal. The export prints the angle limit
/// as `(int)DAT_80b54bb8 ^ 0x80000000`; the REL bytes are `lha` of the signed
/// halfword `0x4000` followed by `oris r6,r6,0x8000` and the `1.5 * 2^52`
/// subtraction, i.e. the signed-int-to-double idiom, so the limit is
/// `16384 * 0.5 = 8192`. The field roles are inferred from the callers.
pub unsafe fn kopone_try_acquire_target_player_80ab1b10(this: usize) -> u32 {
    let kopone = DaEnKopone::at(this);
    let mut scratch = GuestLocal::new([0u32; 2]);
    let player = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, scratch.as_mut_ptr() as u32) as usize;
    if player == 0 {
        return 0;
    }
    if call2(DA_PL_BASE_IS_STATUS, player as u32, 0x3A) == 0 {
        return 0;
    }
    let mut delta = GuestLocal::new([0f32; 3]);
    kopone_write_offset_to_player_80ab1a80(this, player, delta.as_mut_ptr() as usize);
    let mut aim = call2_f64_f64(C_M_ATAN2S, delta[0].abs() as f64, -(delta[1] as f64)) as i16;
    aim = (aim as i32 - 0x4000) as i16;
    // observed: signed halfword 0x4000 scaled by 0.5 -> 8192 (45 degrees).
    let limit = (platform::read_u16(rel(QUARTER_TURN_HALF)) as i16 as f64
        * ro_f32(HALF) as f64) as i32;
    let limit = limit as i16 as i32;
    let dx = delta[0];
    let zero = ro_f32(ZERO);
    if DActor::at(this).facing() == 0 {
        if dx < zero {
            return 0;
        }
    } else if zero < dx {
        return 0;
    }
    if dx.abs() > ro_f32(ATTACK_RANGE) || (aim as i32) < -limit || limit < (aim as i32) {
        return 0;
    }
    kopone.aim_dir().set_x(delta[0]);
    kopone.aim_dir().set_y(delta[1]);
    kopone.aim_dir().set_z(delta[2]);
    let vtable = platform::read_u32(player + 0x60) as usize;
    let getter = platform::read_u32(vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
    let kind = call1(getter, player as u32) as usize;
    kopone.set_target_player(platform::read_u8(kind));
    1
}

/// Writes the vector from the fish to a player (with the player's probe offset) into `out`.
///
/// # Original
/// - Ghidra: `FUN_80ab1a80` at `0x80AB1A80` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1a80_FUN_80ab1a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
/// - `other`: the player. Its probe offset block is at `+0xD0..+0xD8`.
/// - `out`: three `f32` words to receive the difference.
///
/// # Returns
/// Nothing; the result is written through `out`.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must point at 12 writable bytes.
///
/// # Confidence
/// high - the twelve loads, six subtractions and three stores are literal; the
/// `+0xD0` block is the player's probe offset, inferred from the callers.
pub unsafe fn kopone_write_offset_to_player_80ab1a80(this: usize, other: usize, out: usize) {
    let pos = DBaseActor::at(this).pos();
    let x = (DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x()) - pos.x();
    let y = (DBaseActor::at(other).pos().y() + DBaseActor::at(other).center_offset().y()) - pos.y();
    let z = (DBaseActor::at(other).pos().z() + DBaseActor::at(other).center_offset().z()) - pos.z();
    write_f32(out, x);
    write_f32(out + 4, y);
    write_f32(out + 8, z);
}

/// Returns 1 once when an armed contact probe hits.
///
/// # Original
/// - Ghidra: `FUN_80ab1a10` at `0x80AB1A10` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1a10_FUN_80ab1a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` when the flag was still set and the probe reported contact, else `0`.
///
/// # Side effects
/// Clears the byte at `+0x99A`.
///
/// # Safety
/// `this` must be live; the probe `0x80097B30` takes the two static argument
/// blocks at `0x80B2FA74`/`0x80B2FA78`.
///
/// # Confidence
/// high - the guard order, the three-argument probe and the flag clear are
/// literal.
pub unsafe fn kopone_try_take_armed_contact_80ab1a10(this: usize) -> u32 {
    let kopone = DaEnKopone::at(this);
    if !kopone.contact_armed() {
        return 0;
    }
    let contact = call3(
        FN_80097B30,
        this as u32,
        rel(F32_80B2FA74) as u32,
        rel(PROBE_BLOCK) as u32,
    );
    if contact == 0 {
        return 0;
    }
    kopone.set_contact_armed(false);
    1
}

/// Keeps the fish 16 units under the water surface limit; returns 1 when it had to.
///
/// # Original
/// - Ghidra: `FUN_80ab1ca0` at `0x80AB1CA0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1ca0_FUN_80ab1ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` when the height was clamped, `0` when it already sat below the ceiling.
///
/// # Side effects
/// Writes `+0xB0`.
///
/// # Safety
/// The stage object at `0x80429DD0` and its `+0x8FEC4` ground word must be
/// live.
///
/// # Confidence
/// high - the compare, the store and the `16.0` subtraction are literal; the
/// `+0x8FEC4` stage field is the one already recorded by waves 51 and 84.
pub unsafe fn kopone_clamp_to_ceiling_if_above_80ab1ca0(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let stage = platform::read_u32(DAT_80429DD0) as usize;
    let ceiling = read_f32(stage + 0x8FEC4) - ro_f32(CEILING_MARGIN);
    if ceiling <= pos.y() {
        pos.set_y(ceiling);
        return 1;
    }
    0
}

/// Returns 1 while the remembered target player is still attackable; forgets it otherwise.
///
/// # Original
/// - Ghidra: `FUN_80ab1ce0` at `0x80AB1CE0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1ce0_FUN_80ab1ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` while the cached player still reports state `0x3A`, else `0`.
///
/// # Side effects
/// Writes `0xFF` into `+0x99C` on failure.
///
/// # Safety
/// `this` must be live and `+0x99C` must hold a valid player index when it is
/// not `0xFF`.
///
/// # Confidence
/// medium - the structure is literal. The export prints the player lookup
/// `0x8005F900` without an argument; the preceding `lbz`/`extsb` of `+0x99C`
/// leaves that index in `r3`, so the index is passed explicitly here.
pub unsafe fn kopone_is_target_still_valid_80ab1ce0(this: usize) -> u32 {
    let kopone = DaEnKopone::at(this);
    if kopone_clamp_to_ceiling_if_above_80ab1ca0(this) != 0 {
        kopone.set_target_player(0xFF);
        return 0;
    }
    if kopone.target_player() != 0xFF {
        let index = kopone.target_player() as i8 as i32;
        let player = call1(DA_PY_MNG_GET_PLAYER, index as u32);
        if call2(DA_PL_BASE_IS_STATUS, player, 0x3A) != 0 {
            return 1;
        }
        kopone.set_target_player(0xFF);
    }
    0
}

/// Turns the body's pitch one step toward `direction`; returns non-zero once it points there.
///
/// # Original
/// - Ghidra: `FUN_80ab1d60` at `0x80AB1D60` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1d60_FUN_80ab1d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy (`+0x100` heading, `+0x348` side byte).
/// - `direction`: two `f32` words, `x` then `y`.
/// - `rate`: step handed to the angle interpolator, `128` at both call sites.
///
/// # Returns
/// What `0x8015F4F0` returns: non-zero once the heading has arrived. The original leaves it in
/// `r3` (`bl 0x8015f4f0` at `0x80AB1DC8`, then an epilogue that does not write `r3`) and both
/// callers test it (`cmpi cr0,3,r3,0` at `0x80AB234C` and `0x80AB2748`).
///
/// # Side effects
/// Advances the halfword at `+0x100` through `0x8015F4F0`.
///
/// # Safety
/// `direction` must point at 8 readable bytes.
///
/// # Confidence
/// medium - the aim call, the `0x4000` quarter-turn offset and the
/// interpolator call are literal; `rate` is the caller's constant.
pub unsafe fn kopone_step_angle_x_toward_direction_80ab1d60(this: usize, direction: usize, rate: i32) -> u32 {
    let dx = read_f32(direction) as f64;
    let dy = read_f32(direction + 4) as f64;
    let aim = if DActor::at(this).facing() == 0 {
        call2_f64_f64(C_M_ATAN2S, dx, dy) as i16 as i32 - 0x4000
    } else {
        call2_f64_f64(C_M_ATAN2S, dx, -dy) as i16 as i32 + 0x4000
    };
    let mut heading = GuestLocal::new(DBaseActor::at(this).angle().x());
    let target = aim as i16 as i32;
    let arrived = call3(
        S_LIB_CHASE_ANGLE,
        heading.as_mut_ptr() as u32,
        target as u32,
        rate as u32,
    );
    DBaseActor::at(this).angle().set_x(*heading);
    arrived
}

/// Draws the whole fish model.
///
/// # Original
/// - Ghidra: `FUN_80ab1df0` at `0x80AB1DF0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1df0_FUN_80ab1df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy; its holder vtable pointer is at `+0x544`.
///
/// # Returns
/// Whatever the holder method returns; the export types the body `void`.
///
/// # Side effects
/// One indirect call with `this` as the receiver.
///
/// # Safety
/// `[+0x544]` must be a valid vtable whose slot `+0x1C` is a code address.
///
/// # Confidence
/// medium - the REL bytes are `lwz r12,0x544(r3); lwz r12,0x1c(r12); bctr`,
/// so the slot is exact, but Ghidra could not recover the callee's body and
/// types the call with no arguments.
pub unsafe fn kopone_call_model_vslot_1c_80ab1df0(this: usize) {
    let kopone = DaEnKopone::at(this);
    let holder = platform::read_u32(kopone.model_addr() as usize) as usize;
    let slot = platform::read_u32(holder + 0x1C) as usize;
    // observed: `lwzu r12,0x544(r3)`: r3 = kopone.model_addr() as usize at the `bctr`.
    call1(slot, kopone.model_addr());
}

/// Breaks the fish: water burst effects, sound and `StateID_Die`.
///
/// # Original
/// - Ghidra: `FUN_80ab1e00` at `0x80AB1E00` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1e00_FUN_80ab1e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Sets `+0x99B`, requests sound `0x209` at the actor position, spawns
/// `Wm_en_burst_water01` and `Wm_en_burst_water02` at `+0x8A8`, and dispatches
/// the state at `0x80B75110`.
///
/// # Safety
/// The sound manager at `0x80429D5C` and the effect manager must be live.
///
/// # Confidence
/// high - the sound id, both effect names and the dispatch argument are
/// literal; `+0x8A8` is the effect origin record filled by the two spawns.
pub unsafe fn kopone_break_spawn_effects_and_die_80ab1e00(this: usize) {
    let kopone = DaEnKopone::at(this);
    kopone.set_broken(true);
    let mut position = GuestLocal::new([0u8; 16]);
    let sound = platform::read_u32(DAT_80429D5C);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, DBaseActor::at(this).pos().addr);
    call4(SND_OBJCT_CMN_EMY_START_SOUND, sound, 0x209, position.as_mut_ptr() as u32, 0);
    call5(
        M_EF_CREATE_EFFECT,
        rel(EFFECT_BURST_1) as u32,
        0,
        kopone.splash_pos().addr,
        0,
        0,
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(EFFECT_BURST_2) as u32,
        0,
        kopone.splash_pos().addr,
        0,
        0,
    );
    change_actor_state(this, STATE_DIE);
}

/// Breaks the fish if the block or water test at `0x80096E60` says so; returns that answer.
///
/// # Original
/// - Ghidra: `FUN_80ab1ec0` at `0x80AB1EC0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1ec0_FUN_80ab1ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` when the query was non-zero, else `0`.
///
/// # Side effects
/// On a positive query, runs [`kopone_break_spawn_effects_and_die_80ab1e00`].
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the guard, the call and the returned predicate are literal. The
/// export prints `0x80096E60` without an argument; `r3` still holds `this`.
pub unsafe fn kopone_try_break_on_bg_check_80ab1ec0(this: usize) -> u32 {
    let visible = call1(D_EN_EN_BG_CHECK, this as u32);
    if visible != 0 {
        platform::in_frame(rel(0x80AB_1E00u32), || kopone_break_spawn_effects_and_die_80ab1e00(this));
    }
    (visible != 0) as u32
}

/// Moves one piece's x speed toward its target by `piece_drag`.
///
/// # Original
/// - Ghidra: `FUN_80ab1f10` at `0x80AB1F10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1f10_FUN_80ab1f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy. `+0x964 + axis*4` holds the target,
///   `+0x95C` the step, and `+0x8FC + axis*0xC` the current value.
/// - `axis`: `0..3`.
///
/// # Side effects
/// Writes the stepped value back.
///
/// # Safety
/// `axis` must be below `4`; the blocks at `+0x8FC` and `+0x964` must be live
/// arrays.
///
/// # Confidence
/// high - the two branches, the step word and the clamp are literal.
pub unsafe fn kopone_step_piece_speed_x_toward_target_80ab1f10(this: usize, axis: usize) {
    let kopone = DaEnKopone::at(this);
    let velocity = kopone.piece_velocity(axis - 1);
    let target = read_f32(kopone.piece_target_addr(axis - 1));
    let step = kopone.piece_drag();
    let mut current = velocity.x();
    if target <= current {
        if target < current {
            current -= step;
            if current < target {
                current = target;
            }
        }
    } else {
        current += step;
        if target < current {
            current = target;
        }
    }
    velocity.set_x(current);
}

/// Adds gravity to one piece's y speed, down to `piece_fall_limit`.
///
/// # Original
/// - Ghidra: `FUN_80ab1f70` at `0x80AB1F70` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1f70_FUN_80ab1f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy. `+0x960` is the acceleration and `+0x978`
///   the floor.
/// - `axis`: `0..3`; the value lives at `+0x900 + axis*0xC`.
///
/// # Side effects
/// Writes the integrated value back.
///
/// # Safety
/// `axis` must be below `4`.
///
/// # Confidence
/// high - the add, the floor compare and the store are literal.
pub unsafe fn kopone_add_piece_gravity_to_speed_y_clamped_80ab1f70(this: usize, axis: usize) {
    let kopone = DaEnKopone::at(this);
    let velocity = kopone.piece_velocity(axis - 1);
    let mut value = kopone.piece_gravity() + velocity.y();
    let floor = kopone.piece_fall_limit();
    if value < floor {
        value = floor;
    }
    velocity.set_y(value);
}

/// Rocks the fish about its z axis, reversing at about 35 degrees.
///
/// # Original
/// - Ghidra: `FUN_80ab1fa0` at `0x80AB1FA0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1fa0_FUN_80ab1fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy. `+0x990` is the sweep direction, `+0x104`
///   the swept angle and `+0x99D` the four-value variant byte.
///
/// # Side effects
/// Writes `+0x104`, `+0x990` at each reversal and `+0x99D` on reversal.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both directions, the two clamps (`0x18E2` and `0xE71E`, the
/// two's-complement form of `-0x18E2`) and the masked increment are literal.
pub unsafe fn kopone_sweep_angle_z_reverse_80ab1fa0(this: usize) {
    let kopone = DaEnKopone::at(this);
    let mut reversed = false;
    let mut angle = DBaseActor::at(this).angle().z();
    if kopone.sweep_reversed() == 0 {
        angle = angle.wrapping_add(0xD4);
        DBaseActor::at(this).angle().set_z(angle);
        if angle > 0x18E1 {
            DBaseActor::at(this).angle().set_z(0x18E2);
            reversed = true;
            kopone.set_sweep_reversed(1);
        }
    } else {
        angle = angle.wrapping_sub(0xD4);
        DBaseActor::at(this).angle().set_z(angle);
        if angle < -0x18E1 {
            DBaseActor::at(this).angle().set_z(0xE71Eu16 as i16);
            reversed = true;
            kopone.set_sweep_reversed(0);
        }
    }
    if !reversed {
        return;
    }
    let variant = kopone.sweep_count().wrapping_add(1) & 3;
    kopone.set_sweep_count(variant);
}

/// Loads `g3d/fishbone.brres` and builds the models and animations (the eye light only when
/// `has_eye_light`).
///
/// # Original
/// - Ghidra: `FUN_80ab1510` at `0x80AB1510` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1510_FUN_80ab1510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being constructed; the model holder is `+0x540`, the
///   animation holder `+0x544`, the swim/attack holders `+0x704`/`+0x73C`,
///   and the optional eye-light nodes `+0x6C4`/`+0x684`.
///
/// # Side effects
/// Loads `g3d/fishbone.brres`, binds `swim` and `attack_st`, and when
/// `+0x988 == 1` adds `fish_bone_eye_light` and its mask.
///
/// # Safety
/// The archive handle at `0x8042A038` and the model/archive managers must be
/// live.
///
/// # Confidence
/// high - every name is an in-REL string and each call's register order is
/// literal; `0x80377C48` is the only external operand.
pub unsafe fn kopone_load_models_and_anims_80ab1510(this: usize) {
    let kopone = DaEnKopone::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        kopone.allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(W129_PTR_80377C48),
        0,
        0x20,
    );

    let archive = platform::read_u32(W129_PTR_8042A038);
    let model = call3(
        D_RES_GET_RES,
        archive + 4,
        rel(MODEL_NAME),
        rel(PATH_ARCHIVE),
    );
    platform::write_u32(kopone.res_file_addr() as usize, model);

    let mut node = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, kopone.res_file_addr(), rel(MODEL_NAME)));
    call6(
        MDL_CREATE,
        kopone.model_addr(),
        node.as_mut_ptr() as u32,
        kopone.allocator_addr(),
        0x128,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kopone.model_addr());
    call1(rel(W129_FN_80AB13E0), this as u32);

    let mut anim = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CHR, kopone.res_file_addr(), rel(CLIP_SWIM)));
    call5(
        ANM_CHR_CREATE,
        kopone.body_anim_addr(),
        node.as_ptr() as u32,
        anim.as_mut_ptr() as u32,
        kopone.allocator_addr(),
        0,
    );
    call4(
        ANM_CHR_SET_ANM,
        kopone.body_anim_addr(),
        kopone.model_addr(),
        anim.as_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ONE) as f64,
        kopone.model_addr(),
        kopone.body_anim_addr(),
    );

    let mut clip = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CLR, kopone.res_file_addr(), rel(CLIP_ATTACK_START)));
    call6(
        ANM_MAT_CLR_CREATE,
        kopone.light_anim_addr(),
        node.as_ptr() as u32,
        clip.as_mut_ptr() as u32,
        kopone.allocator_addr(),
        0,
        1,
    );
    let _ = call2(
        vmethod(kopone.model_addr() as usize, 0, 0x18),
        kopone.model_addr(),
        kopone.light_anim_addr(),
    );
    call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.light_anim_addr(), 1, 0);
    call3_f64(
        ANM_MAT_CLR_SET_FRAME,
        ro_f32(ZERO) as f64,
        kopone.light_anim_addr(),
        0,
    );

    if kopone.has_eye_light() == 1 {
        let mut eye = GuestLocal::new(call2(
            RES_FILE_GET_RES_MDL,
            kopone.res_file_addr(),
            rel(MODEL_EYE_LIGHT),
        ));
        call6(
            MDL_CREATE,
            kopone.light_model_addr(),
            eye.as_mut_ptr() as u32,
            kopone.allocator_addr(),
            0x128,
            1,
            0,
        );
        let mut eye_clip = GuestLocal::new(call2(
            RES_FILE_GET_RES_ANM_CLR,
            kopone.res_file_addr(),
            rel(MODEL_EYE_LIGHT),
        ));
        call6(
            ANM_MAT_CLR_CREATE,
            kopone.light_mask_anim_addr(),
            eye.as_ptr() as u32,
            eye_clip.as_mut_ptr() as u32,
            kopone.allocator_addr(),
            0,
            1,
        );
        let _ = call2(
            vmethod(kopone.light_model_addr() as usize, 0, 0x18),
            kopone.light_model_addr(),
            kopone.light_mask_anim_addr(),
        );
        call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.light_mask_anim_addr(), 1, 0);
        call3_f64(
            ANM_MAT_CLR_SET_FRAME,
            ro_f32(ZERO) as f64,
            kopone.light_mask_anim_addr(),
            0,
        );

        let mut mask = GuestLocal::new(call2(
            RES_FILE_GET_RES_MDL,
            kopone.res_file_addr(),
            rel(MODEL_EYE_LIGHT_MASK),
        ));
        call6(
            MDL_CREATE,
            kopone.light_mask_model_addr(),
            mask.as_mut_ptr() as u32,
            kopone.allocator_addr(),
            0x120,
            1,
            0,
        );
        call3(SCN_LEAF_SET_PRIORITY_DRAW, kopone.light_mask_model_addr(), 0xFFFF_FFFF, 0x88);
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, kopone.allocator_addr());
}

/// Registers the fish with the effect emitter at `+0x484`.
///
/// # Original
/// - Ghidra: `FUN_80ab0c00` at `0x80AB0C00` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0c00_FUN_80ab0c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter; `+0x98C` selects the arm, `+0xAC..+0xB4` is the
///   position and `+0x484` the owning effect slot.
///
/// # Returns
/// The word returned by `0x800B8700` for the committed record.
///
/// # Side effects
/// Writes the 15-word record (type `2`, position, the scale triplet, eight zero
/// words), commits it at `+0x484`, and registers the callback block
/// `0x80A0B5A0` for `0x3C` bytes / one record.
///
/// # Safety
/// The effect slot at `+0x484` must be live.
///
/// # Confidence
/// high - all three state arms are byte-identical (verified word for word), so
/// the empty guard is exact; every store and both calls are literal.
pub unsafe fn da_en_teresa_create_ice_actor(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let kopone = DaEnKopone::at(this);
    // 0x80AB0C18: every arm (`+0x98C` 0, 1 or anything else) executes the same
    // 13 stores, so the switch only contributes its read.
    let _state = kopone.anim_index();

    let mut record = GuestLocal::new([0u32; 15]);
    record[0] = 2; // record type/count
    record[1] = pos.x().to_bits();
    record[2] = (pos.y() - ro_f32(EMITTER_Y_OFFSET)).to_bits();
    record[3] = pos.z().to_bits();
    record[4] = ro_u32(ONE);
    record[5] = ro_u32(F0_9);
    record[6] = ro_u32(ONE);
    // 0x80AB0D60: the eight trailing words are zeroed in a loop; in the
    // original they are written before the type and position words.
    for word in record.iter_mut().skip(7) {
        *word = ro_u32(ZERO);
    }

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        (this + 0x484) as u32,
        record.as_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        record.as_ptr() as u32,
        rel(CALLBACK_BLOCK),
        0x3C,
        1,
    );
    result
}

/// Places the two eye light models and writes their brightness.
///
/// # Original
/// - Ghidra: `FUN_80ab1160` at `0x80AB1160` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1160_FUN_80ab1160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x89C..+0x8A4` is the source position, `+0x7C` the
///   scratch matrix, `+0xDC` the offset vector, `+0x6C4`/`+0x684` the two
///   render holders and `+0x9A0` the variant word.
///
/// # Side effects
/// Rebuilds `+0x7C` twice (the second pass adds another `32.0` to z only) and
/// copies it into both holders, then calls `0x80AB12E0(this, 1, 0, variant)`.
///
/// # Safety
/// The actor and both holders must be live.
///
/// # Confidence
/// high - the `+32.0` operand is the third component only and all nine rotation
/// arguments are literal zeros.
pub unsafe fn kopone_place_eye_light_models_80ab1160(this: usize) {
    let kopone = DaEnKopone::at(this);
    let mut position = GuestLocal::new([
        kopone.node_pos().x().to_bits(),
        kopone.node_pos().y().to_bits(),
        (kopone.node_pos().z() + ro_f32(F32_32)).to_bits(),
    ]);
    let mut angles = GuestLocal::new([0u16; 3]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    // --- first holder: `+0x6C4`, at z + 32.
    call4_f64_f64_f64(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        DBaseActor::at(this).matrix_addr(),
    );
    w130_rotate(DBaseActor::at(this).matrix_addr() as usize, M_MTX_YROT_M, angles[1]);
    w130_rotate(DBaseActor::at(this).matrix_addr() as usize, M_MTX_XROT_M, angles[0]);
    w130_rotate(DBaseActor::at(this).matrix_addr() as usize, M_MTX_ZROT_M, angles[2]);
    call2(SCN_LEAF_SET_LOCAL_MTX, kopone.light_model_addr(), DBaseActor::at(this).matrix_addr());
    call2(SCN_LEAF_SET_SCALE, kopone.light_model_addr(), DBaseActor::at(this).scale().addr);
    call2(SCN_LEAF_CALC, kopone.light_model_addr(), 0);

    // --- second holder: `+0x684`, at z + 64.
    position[2] = (f32::from_bits(position[2]) + ro_f32(F32_32)).to_bits();
    call4_f64_f64_f64(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        DBaseActor::at(this).matrix_addr(),
    );
    // observed: the second pass re-reads the angle words from fresh zero slots
    // (`r1+0x10/0x0C/0x08`); the values are the same three zeros.
    w130_rotate(DBaseActor::at(this).matrix_addr() as usize, M_MTX_YROT_M, angles[1]);
    w130_rotate(DBaseActor::at(this).matrix_addr() as usize, M_MTX_XROT_M, angles[0]);
    w130_rotate(DBaseActor::at(this).matrix_addr() as usize, M_MTX_ZROT_M, angles[2]);
    call2(SCN_LEAF_SET_LOCAL_MTX, kopone.light_mask_model_addr(), DBaseActor::at(this).matrix_addr());
    call2(SCN_LEAF_SET_SCALE, kopone.light_mask_model_addr(), DBaseActor::at(this).scale().addr);
    call2(SCN_LEAF_CALC, kopone.light_mask_model_addr(), 0);

    call4(
        rel(W131_FN_80AB12E0),
        this as u32,
        1,
        0,
        // observed: `lwz r0,0x9A0` / `clrlwi r6,r0,24`: the word's low byte.
        kopone.light_level() & 0xFF,
    );
}

/// Sets the collision offsets from the yaw.
///
/// # Original
/// - Ghidra: `FUN_80ab1890` at `0x80AB1890` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1890_FUN_80ab1890.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x102` is the signed halfword angle.
///
/// # Side effects
/// `+0x164 = v / 4096.0` and `+0x7DC = -3v / 4096.0`, both rounded to `f32` by
/// the shipped `stfs`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the `xoris` bias pair, both `lfs` constants and both stores are
/// literal; the `s16` conversion is exact, so the two products round only once.
pub unsafe fn kopone_set_collision_offsets_from_yaw_80ab1890(this: usize) {
    let kopone = DaEnKopone::at(this);
    let value = DBaseActor::at(this).angle().y() as i32;
    // observed: `lis 0x4330` + `xoris` + the stacked word form the exact
    // integer-to-double conversion `2^52 + (v ^ 0x80000000) - (2^52 + 2^31)`.
    let biased = (0x4330_0000u64 << 32) | (((value as u32) ^ 0x8000_0000) as u64);
    let converted = (f64::from_bits(biased) - read_f64(rel(INT_TO_F64_BIAS))) as f32;

    DActor::at(this).cc().set_unk_1c(-(ro_f32(NEG_1_4096) * converted));
    kopone.cc_2().set_unk_1c(-(ro_f32(F3_4096) * converted));
}

// --- 121a. `docs/SPEC_WAVE138_ENEMIES.md` ranks 1-12 ------------------------

/// Spawns the eye light effect every 64 frames, 6 units in front of the eyes.
///
/// # Original
/// - Ghidra: `FUN_80ab1830` at `0x80AB1830` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1830_FUN_80ab1830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the fishbone actor; `+0x984` is the countdown, `+0x348` the side
///   byte and `+0x884`/`+0x888` the effect position.
///
/// # Side effects
/// Writes `+0x984`, then tail-branches to `0x80078470` with
/// `f1 = +0x884 + f32[0x80B2FB30 + 4*side]`, `f2 = +0x888`,
/// `r3 = *(u32*)0x80429DD0`, `r4 = 1` and `r5 = 1`.
///
/// # Safety
/// The actor and the effect manager must be live. The side byte is not
/// bounds-checked: the shipped `rlwinm r0,r0,2,0,29` allows `0..255`, so
/// indices `>= 4` read past the table and the port keeps that behaviour.
///
/// # Confidence
/// high - the countdown, the `li r6,64` reload and the tail call are literal in
/// the ELF (the Ghidra export truncates at the tail with `halt_baddata`).
pub unsafe fn kopone_tick_light_effect_timer_80ab1830(this: usize) {
    let kopone = DaEnKopone::at(this);
    let timer = kopone.light_effect_timer();
    if timer != 0 {
        kopone.set_light_effect_timer(timer - 1);
    }
    // observed: the second test reads the *new* value, so the effect fires on the
    // call that finds the field at zero and reloads it.
    if kopone.light_effect_timer() != 0 {
        return;
    }

    let side = DActor::at(this).facing() as usize;
    kopone.set_light_effect_timer(64);
    let x = kopone.light_effect_pos().x() + read_f32(rel(TABLE_EFFECT_OFFSET) + side * 4);
    let y = kopone.light_effect_pos().y();
    let manager = platform::read_u32(W139_PTR_80429DD0);
    // observed: `li r4,1` / `li r5,1` are literals, not field-derived.
    let _ = w139_call5_f32x2(W139_FN_80078470, x, y, manager, 1, 1);
}

/// Unregisters the second collision record.
///
/// # Original
/// - Ghidra: `FUN_80ab1a00` at `0x80AB1A00` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1a00_FUN_80ab1a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7C0` is the area word.
///
/// # Side effects
/// Calls the ledgered `collision_area_unregister(this + 0x7C0)`.
///
/// # Safety
/// The area must currently be registered (the helper unlinks it).
///
/// # Confidence
/// high - the offset and the import addend `0x8008C380` are literal, and
/// `0x8008C380` is the ledgered unregister in `game::stage`.
pub unsafe fn forward_to_8008c380_80ab1a00(this: usize) {
    let kopone = DaEnKopone::at(this);
    let _ = call1(D_CC_RELEASE, kopone.cc_2().addr);
}

// --- 125c. `0x80AB1900` mirrored direction pair ------------------------------

/// Places both collision records along the body's tilt.
///
/// # Original
/// - Ghidra: `FUN_80ab1900` at `0x80AB1900` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1900_FUN_80ab1900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x100` the `s16` heading, `+0x348` the side byte.
///
/// # Side effects
/// Writes `+0x164`, `+0x168`, `+0x7DC` and `+0x7E0`.
///
/// # Safety
/// None beyond the `this` pointer: the body reads and writes only its own
/// fields and calls the two global trig helpers.
///
/// # Confidence
/// high - the `-0x4000` and the `-4.0`/`12.0` amplitudes are literal, and the
/// export's four `qr3` loads all widen the same re-staged halfword.
pub unsafe fn kopone_place_collision_along_tilt_80ab1900(this: usize) {
    let kopone = DaEnKopone::at(this);
    let mut angle16 = DBaseActor::at(this).angle().x().wrapping_sub(0x4000);
    if DActor::at(this).facing() != 0 {
        angle16 = angle16.wrapping_neg();
    }

    let angle = (angle16 as u16) as f32 * ro_f32(ANGLE_SCALE);
    let sin = w141_sin16(angle);
    let cos = w141_cos16(angle);

    DActor::at(this).cc().set_unk_1c(ro_f32(NEG_4) * sin);
    DActor::at(this).cc().set_unk_20(ro_f32(NEG_4) * cos);
    kopone.cc_2().set_unk_1c(ro_f32(TWELVE) * sin);
    kopone.cc_2().set_unk_20(ro_f32(TWELVE) * cos);
}

// --- 129b.4 `0x80AB0570` lane-ladder actor initialiser ----------------------

/// `create`: reads the spawn settings (side, row, swim span), places the fish, loads its models and
/// enters `StateID_Swim`.
///
/// # Original
/// - Ghidra: `FUN_80ab0570` at `0x80AB0570` (664 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0570_FUN_80ab0570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+4` descriptor, `+0xAC`/`+0xB0`/`+0xB4` position,
///   `+0x148` and `+0x7C0` holders, `+0x1EC` matrix block.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the lane/span/side fields, both holder blocks, the colour triple
/// and the state through `+0xD4`.
///
/// # Safety
/// `this` must be the fully allocated actor and the `+0x60` class vtable
/// must be constructed.
///
/// # Confidence
/// high - every store, nibble, table and local callee is literal;
/// `0x80B74FD0` is a BSS state descriptor passed by address.
pub unsafe fn da_en_kopone_create(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let speed = DBaseActor::at(this).speed();
    let kopone = DaEnKopone::at(this);
    kopone.set_has_eye_light(0);
    if call0_ret_u32(0x800C_D250) != 0 {
        kopone.set_has_eye_light(1);
        kopone.set_light_level(0xFF);
    }

    let word = FBase::at(this).params();
    let lane = (word >> 8) & 0xF;
    let count = (word & 0xF) + 1;
    let origin = read_f32(rel(ROW_ORIGIN_Y));
    let spacing = read_f32(rel(CEILING_MARGIN));
    let y = origin - spacing * lane as f32;
    pos.set_z(y);
    DActor::at(this).set_facing(((word >> 4) & 0xF) as u8);
    kopone.set_span_left(spacing * -(count as f32));
    kopone.set_span_right(spacing * count as f32);
    kopone.anchor_pos().set_x(pos.x());
    kopone.anchor_pos().set_y(pos.y());
    kopone.anchor_pos().set_z(y);
    kopone.set_target_player(0xFF);

    platform::in_frame(rel(0x80AB_1510u32), || kopone_load_models_and_anims_80ab1510(this));
    DBaseActor::at(this).angle().set_y(
        platform::read_u16(rel(F32_80B2FA74) + DActor::at(this).facing() as usize * 2) as i16,
    );

    let colour = read_f32(rel(MODEL_SCALE));
    DBaseActor::at(this).scale().set_x(colour);
    DBaseActor::at(this).scale().set_y(colour);
    DBaseActor::at(this).scale().set_z(colour);

    call3(
        D_CC_SET,
        DActor::at(this).cc().addr,
        this as u32,
        rel(CC_DATA) as u32,
    );
    let minus_four = read_f32(rel(NEG_4));
    let zero = read_f32(rel(ZERO));
    let eight = read_f32(rel(EIGHT));
    write_f32(kopone.unk_864_addr() as usize, minus_four);
    write_f32(kopone.unk_864_addr() as usize + 4, zero);
    write_f32(kopone.unk_864_addr() as usize + 8, eight);
    write_f32(kopone.unk_864_addr() as usize + 12, eight);
    DActor::at(this).cc().set_unk_1c(minus_four);
    DActor::at(this).cc().set_unk_20(zero);
    DActor::at(this).cc().set_unk_24(eight);
    DActor::at(this).cc().set_unk_28(eight);
    DActor::at(this).cc().set_unk_9e(1);
    call1(D_CC_ENTRY, DActor::at(this).cc().addr);

    call3(
        D_CC_SET,
        kopone.cc_2().addr,
        this as u32,
        rel(CC_DATA) as u32,
    );
    let twelve = read_f32(rel(TWELVE));
    write_f32(kopone.unk_874_addr() as usize, twelve);
    write_f32(kopone.unk_874_addr() as usize + 4, zero);
    write_f32(kopone.unk_874_addr() as usize + 8, eight);
    write_f32(kopone.unk_874_addr() as usize + 12, eight);
    kopone.cc_2().set_unk_1c(twelve);
    kopone.cc_2().set_unk_20(zero);
    kopone.cc_2().set_unk_24(eight);
    kopone.cc_2().set_unk_28(eight);
    kopone.cc_2().set_unk_9e(1);
    kopone.cc_2().set_unk_a0(platform::read_u8(0x8042_9D28));
    call1(D_CC_ENTRY, kopone.cc_2().addr);

    kopone_set_collision_offsets_from_yaw_80ab1890(this);
    DActor::at(this).set_unk_36d(0);
    call5(
        D_BC_SET,
        DActor::at(this).bc().addr,
        this as u32,
        rel(BC_DATA_1) as u32,
        rel(BC_DATA_2) as u32,
        rel(BC_DATA_3) as u32,
    );

    DActor::at(this).visible_offset().set_x(read_f32(rel(VISIBLE_OFFSET_X)));
    DActor::at(this).visible_offset().set_y(read_f32(rel(VISIBLE_OFFSET_Y)));
    DActor::at(this).visible_size().set_x(read_f32(rel(VISIBLE_WIDTH)));
    DActor::at(this).visible_size().set_y(read_f32(rel(VISIBLE_HEIGHT)));
    call3_f64(
        rel(EN86_FN_80AB1780),
        read_f32(rel(ONE)) as f64,
        this as u32,
        0,
    );

    let tilt = read_f32(rel(SWIM_SPEED));
    if DActor::at(this).facing() == 0 {
        speed.set_x(tilt);
        speed.set_y(zero);
        speed.set_z(zero);
    } else {
        speed.set_x(-tilt);
        speed.set_y(zero);
        speed.set_z(zero);
    }

    DBaseActor::at(this).speed_target().set_x(speed.x());
    DBaseActor::at(this).set_accel(read_f32(rel(ACCEL)));
    switch_state(this, rel(STATE_SWIM));
    1
}

// --- 129b.5 `0x80AB0EE0` five-slot world-matrix refresh ---------------------

/// Builds the model matrix from the position and rotation and gives it to the fish model, or to the
/// four piece models once broken.
///
/// # Original
/// - Ghidra: `FUN_80ab0ee0` at `0x80AB0EE0` (640 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0ee0_FUN_80ab0ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x99B` mode byte, `+0x7C` matrix, `+0x544` holder,
///   `+0x8CC` record array, `+0x93E` angle array.
///
/// # Side effects
/// Rewrites `+0x7C`, publishes it into one or four holders and writes the
/// bone translations.
///
/// # Safety
/// `this` and every holder must be constructed.
///
/// # Confidence
/// high - both modes, the record/angle strides and the `i == 1` bone publish
/// are literal. The export's stack-slot names for the bone buffer are a
/// Ghidra artefact: the raw stream passes `r1+0x78` (mode A) and `r1+0x48`
/// (mode B) and reads the translation column at `+0xC/+0x1C/+0x2C`.
pub unsafe fn kopone_update_model_matrices_80ab0ee0(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let kopone = DaEnKopone::at(this);
    let mut bone = GuestLocal::new([0u32; 12]);

    if !kopone.broken() {
        let mut origin = GuestLocal::new([
            pos.x().to_bits(),
            pos.y().to_bits(),
            pos.z().to_bits(),
        ]);
        let mut rot = GuestLocal::new([
            DBaseActor::at(this).angle().x() as u16,
            DBaseActor::at(this).angle().y() as u16,
            DBaseActor::at(this).angle().z() as u16,
        ]);
        call3(
            D_ACTOR_CHANGE_POS_ANGLE,
            origin.as_mut_ptr() as u32,
            rot.as_mut_ptr() as u32,
            1,
        );
        call4_f64x3(
            PSMTX_TRANS,
            f32::from_bits(origin[0]) as f64,
            f32::from_bits(origin[1]) as f64,
            f32::from_bits(origin[2]) as f64,
            DBaseActor::at(this).matrix_addr(),
        );
        w130_rotate(DBaseActor::at(this).matrix_addr() as usize, 0x8016_EDD0, rot[1]);
        w130_rotate(DBaseActor::at(this).matrix_addr() as usize, 0x8016_ECB0, rot[0]);
        w130_rotate(DBaseActor::at(this).matrix_addr() as usize, 0x8016_EEF0, rot[2]);

        call2(SCN_LEAF_SET_LOCAL_MTX, kopone.model_addr(), DBaseActor::at(this).matrix_addr());
        call2(SCN_LEAF_SET_SCALE, kopone.model_addr(), DBaseActor::at(this).scale().addr);
        call2(SCN_LEAF_CALC, kopone.model_addr(), 0);

        call3(
            BMDL_GET_NODE_WORLD_MTX,
            kopone.model_addr(),
            4,
            bone.as_mut_ptr() as u32,
        );
        kopone.node_pos().set_x(f32::from_bits(bone[3]));
        kopone.node_pos().set_y(f32::from_bits(bone[7]));
        kopone.node_pos().set_z(f32::from_bits(bone[11]));
        call3(
            BMDL_GET_NODE_WORLD_MTX,
            kopone.model_addr(),
            0,
            bone.as_mut_ptr() as u32,
        );
        kopone.splash_pos().set_x(f32::from_bits(bone[3]));
        kopone.splash_pos().set_y(f32::from_bits(bone[7]));
        kopone.splash_pos().set_z(f32::from_bits(bone[11]));
        call3(
            BMDL_GET_NODE_WORLD_MTX,
            kopone.model_addr(),
            5,
            bone.as_mut_ptr() as u32,
        );
        kopone.light_effect_pos().set_x(f32::from_bits(bone[3]));
        kopone.light_effect_pos().set_y(f32::from_bits(bone[7]));
        kopone.light_effect_pos().set_z(f32::from_bits(bone[11]));
    } else {
        for i in 1..5 {
            let record = kopone.piece_position(i - 1).addr as usize;
            let angles = kopone.piece_rotation(i - 1).addr as usize;
            let mut origin = GuestLocal::new([
                platform::read_u32(record),
                platform::read_u32(record + 4),
                platform::read_u32(record + 8),
            ]);
            let mut rot = GuestLocal::new([
                platform::read_u16(angles),
                platform::read_u16(angles + 2),
                platform::read_u16(angles + 4),
            ]);
            call3(
                D_ACTOR_CHANGE_POS_ANGLE,
                origin.as_mut_ptr() as u32,
                rot.as_mut_ptr() as u32,
                1,
            );
            call4_f64x3(
                PSMTX_TRANS,
                f32::from_bits(origin[0]) as f64,
                f32::from_bits(origin[1]) as f64,
                f32::from_bits(origin[2]) as f64,
                DBaseActor::at(this).matrix_addr(),
            );
            w130_rotate(DBaseActor::at(this).matrix_addr() as usize, 0x8016_EDD0, rot[1]);
            w130_rotate(DBaseActor::at(this).matrix_addr() as usize, 0x8016_ECB0, rot[0]);
            w130_rotate(DBaseActor::at(this).matrix_addr() as usize, 0x8016_EEF0, rot[2]);

            let holder = kopone.piece_models_addr() as usize + (i - 1) * 0x40;
            call2(SCN_LEAF_SET_LOCAL_MTX, holder as u32, DBaseActor::at(this).matrix_addr());
            call2(SCN_LEAF_SET_SCALE, holder as u32, DBaseActor::at(this).scale().addr);
            call2(SCN_LEAF_CALC, holder as u32, 0);

            if i == 1 {
                call3(
                    BMDL_GET_NODE_WORLD_MTX,
                    holder as u32,
                    1,
                    bone.as_mut_ptr() as u32,
                );
                kopone.node_pos().set_x(f32::from_bits(bone[3]));
                kopone.node_pos().set_y(f32::from_bits(bone[7]));
                kopone.node_pos().set_z(f32::from_bits(bone[11]));
            }
        }
    }
}

// --- 133b.12 `0x80AB13E0` `fishbone` four-node binder ------------------------

/// Binds the four `fishbone_break` models and starts `attack_st` on the first.
///
/// # Original
/// - Ghidra: `FUN_80ab13e0` at `0x80AB13E0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab13e0_FUN_80ab13e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` owner record, `+0x540` model, `+0x584` the four
///   `0x40`-byte matrix nodes, `+0x768` the animation group holder.
///
/// # Side effects
/// Initialises and commits four matrix nodes and binds one animation group.
///
/// # Safety
/// The model at `+0x540` must contain the four named nodes and `+0x584` must be
/// `0x100` writable bytes.
///
/// # Confidence
/// high - the loop, the two constant tables, the descriptor words and the five
/// animation calls are literal in the export.
pub unsafe fn kopone_create_break_piece_models_80ab13e0(this: usize) {
    let kopone = DaEnKopone::at(this);
    for index in 0..4usize {
        let node = call2(
            RES_FILE_GET_RES_MDL,
            kopone.res_file_addr(),
            Tbl80B54C00::at(rel(0x80B5_4C00)).arr_0(index),
        );
        let mut node_word = GuestLocal::new([node]);
        call6(
            MDL_CREATE,
            (kopone.piece_models_addr() as usize + 0x40 * index) as u32,
            node_word.as_mut_ptr() as u32,
            kopone.allocator_addr(),
            Tbl80B2FB10::at(rel(0x80B2_FB10)).arr_0(index),
            1,
            0,
        );
        call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (kopone.piece_models_addr() as usize + 0x40 * index) as u32);

        if index == 0 {
            let attack = call2(RES_FILE_GET_RES_ANM_CLR, kopone.res_file_addr(), rel(0x80B5_4C10));
            let mut attack_word = GuestLocal::new([attack]);
            call6(
                ANM_MAT_CLR_CREATE,
                kopone.pieces_anim_addr(),
                node_word.as_mut_ptr() as u32,
                attack_word.as_mut_ptr() as u32,
                kopone.allocator_addr(),
                0,
                1,
            );
            call2(
                vmethod(kopone.piece_models_addr() as usize, 0, 0x18),
                kopone.piece_models_addr(),
                kopone.pieces_anim_addr(),
            );
            call3(ANM_MAT_CLR_SET_PLAY_MODE, kopone.pieces_anim_addr(), 3, 0);
            // observed: 0x80166360 returns a frame in f1 and 0x801662F0 takes it.
            let end = crate::platform::guest_fn!(ANM_MAT_CLR_GET_FRAME_MAX, fn(u32, u32) -> f32)(kopone.pieces_anim_addr(), 0);
            crate::platform::guest_fn!(ANM_MAT_CLR_SET_FRAME, fn(u32, u32, f32) -> u32)(kopone.pieces_anim_addr(), 0, end);
            call3_f64(ANM_MAT_CLR_SET_RATE, read_f32(rel(ONE)) as f64, kopone.pieces_anim_addr(), 0);
        }
    }
}

// --- 135b.12 `0x80AB12E0` per-section texcoord/colour override ---------------

/// Writes `mode` into the low byte of every texture coordinate of the light mask material.
///
/// # Original
/// - Ghidra: `FUN_80ab12e0` at `0x80AB12E0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab12e0_FUN_80ab12e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x684` its section dictionary.
/// - `tex_res`: texcoord resource word.
/// - `color_res`: colour resource word.
/// - `mode`: byte written over the texcoord word's low byte.
///
/// # Side effects
/// One texcoord and one colour submit per section.
///
/// # Safety
/// The dictionary must be built and each section's payload must be readable.
///
/// # Confidence
/// high - nine direct calls, the `+0x3C`/`+0x20` pair and the byte patch
/// (`stb r30,19(r1)` over the word at `16(r1)`) are literal.
pub unsafe fn kopone_set_light_mask_tev_color_alpha_80ab12e0(this: usize, tex_res: u32, color_res: u32, mode: u8) {
    let kopone = DaEnKopone::at(this);
    let mut dictionary = GuestLocal::new([call1(BMDL_GET_RES_MDL, kopone.light_mask_model_addr())]);
    let mut index = 0u32;
    while index < call1(RES_MDL_GET_RES_MAT_NUM_ENTRIES, dictionary.as_mut_ptr() as u32) {
        let section = call2(BMDL_GET_RES_MAT, kopone.light_mask_model_addr(), index) as usize;
        let payload = platform::read_u32(section + 0x3C);
        // observed: a zero offset writes `0` and then adds `0x20`, so the
        // attribute pointer is `0x20` rather than a null.
        let base = if payload != 0 {
            section.wrapping_add(payload as usize)
        } else {
            0
        };
        let mut attribute = GuestLocal::new((base + 0x20) as u32);

        let mut texcoord = GuestLocal::new([0u32; 1]);
        call3(
            RES_MAT_TEV_COLOR_GX_GET_TEV_COLOR,
            (attribute.as_mut_ptr() as *mut u32) as u32,
            tex_res,
            texcoord.as_mut_ptr() as u32,
        );
        // observed: `stw r0,16(r1)`, `stb r30,19(r1)`, `lwz r0,16(r1)`.
        let patched = GuestLocal::new((texcoord[0] & 0xFFFF_FF00) | mode as u32);
        call5(
            BMDL_SET_TEV_COLOR,
            kopone.light_mask_model_addr(),
            index,
            tex_res,
            (patched.as_ptr() as *const u32) as u32,
            0,
        );

        let mut color = GuestLocal::new([0u32; 1]);
        call3(
            RES_MAT_TEV_COLOR_GX_GET_TEV_K_COLOR,
            (attribute.as_mut_ptr() as *mut u32) as u32,
            color_res,
            color.as_mut_ptr() as u32,
        );
        call5(
            BMDL_SET_TEV_K_COLOR,
            kopone.light_mask_model_addr(),
            index,
            color_res,
            color.as_ptr() as u32,
            0,
        );
        index += 1;
    }
}

// --- 135c.1 `0x80AB0870` per-mode holder release -----------------------------

/// Updates the model matrices, draws the whole fish or its four pieces, and the eye light; returns
/// 1.
///
/// # Original
/// - Ghidra: `FUN_80ab0870` at `0x80AB0870` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0870_FUN_80ab0870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x99B` the mode byte, `+0x988` the two-matrix gate.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Releases one or four holders and, in the `+0x988 == 1` mode, two more; the
/// frame update rewrites the actor's matrices.
///
/// # Safety
/// Every holder released must be constructed.
///
/// # Confidence
/// medium - the mode branches, the four-iteration stride and the four slot
/// `+0x14` dispatches are literal; the role of each holder comes from the
/// sibling [`kopone_update_model_matrices_80ab0ee0`] / [`kopone_place_eye_light_models_80ab1160`] translations.
pub unsafe fn kopone_update_matrices_and_draw_80ab0870(this: usize) -> u32 {
    let kopone = DaEnKopone::at(this);
    platform::in_frame(rel(0x80AB_0EE0u32), || kopone_update_model_matrices_80ab0ee0(this));

    if !kopone.broken() {
        w131_vt(kopone.model_addr() as usize, 0x14);
    } else {
        let mut holder = kopone.piece_models_addr() as usize;
        for _ in 1..5 {
            w131_vt(holder, 0x14);
            holder += 0x40;
        }
    }

    if kopone.has_eye_light() == 1 {
        platform::in_frame(rel(0x80AB_1160u32), || kopone_place_eye_light_models_80ab1160(this));
        w131_vt(kopone.light_model_addr() as usize, 0x14);
        w131_vt(kopone.light_mask_model_addr() as usize, 0x14);
    }

    1
}

// --- 135c.2 `0x80AB1780` three-clip binder -----------------------------------

/// Starts body clip 0 (`swim`), 1 (`attack_st`) or 2 (`attack`) at `rate` and remembers which.
///
/// # Original
/// - Ghidra: `FUN_80ab1780` at `0x80AB1780` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1780_FUN_80ab1780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540` the animation bank, `+0x544` the shared
///   holder, `+0x704` the clip element and `+0x98C` the selected index.
/// - `index`: `0..2`, the entry of both tables.
/// - `rate`: blend rate in `f1` (Ghidra prints it as `param_1`).
///
/// # Side effects
/// Rebinds `+0x704`, sets its blend rate and frame, and stores `+0x98C`.
///
/// # Safety
/// The bank and both holders must be constructed.
///
/// # Confidence
/// medium - the three names, the zero loop flags, the `1.0f` frame and the
/// `+0x98C` store are literal; the clip roles are inferred from the actor
/// family that [`da_en_kopone_initialize_state_attack_revival_wait`] belongs to.
pub unsafe fn kopone_set_body_clip_by_index_80ab1780(this: usize, index: u32, rate: f32) {
    let kopone = DaEnKopone::at(this);
    let name = platform::read_u32(rel(TABLE_CLIP_NAMES) + index as usize * 4);
    let mut animation = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, kopone.res_file_addr(), name)]);
    let loop_flag = platform::read_u32(rel(TABLE_CLIP_FLAGS) + index as usize * 4);
    call4(
        ANM_CHR_SET_ANM,
        kopone.body_anim_addr(),
        kopone.model_addr(),
        animation.as_mut_ptr() as u32,
        loop_flag,
    );
    call3_f64(
        MDL_SET_ANM,
        rate as f64,
        kopone.model_addr(),
        kopone.body_anim_addr(),
    );
    w142_set_anim_rate(kopone.body_anim_addr(), ro_f32(ONE));
    kopone.set_anim_index(index);
}
