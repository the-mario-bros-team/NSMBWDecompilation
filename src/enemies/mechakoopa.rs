//! `daEnMechaKoopa_c`: the Mecha Koopa, a walking mechanical enemy (`g3d/mecha_koopa.brres`) that also kicks, slides and recovers.
//! States: Walk (da_en_mecha_koopa_execute_state_walk, entry da_en_mecha_koopa_initialize_state_walk), Turn (da_en_mecha_koopa_execute_state_turn), Sleep (da_en_mecha_koopa_execute_state_sleep), Slide (da_en_mecha_koopa_execute_state_slide), Kick (da_en_mecha_koopa_execute_state_kick), Recover (da_en_mecha_koopa_execute_state_recover).
//! Walk turns when the contact mask fires or a partner is probed behind it; Recover returns to Walk when the body animation stops.
//! Kick and Slide leave for Recover when attack_timer runs out, or for Sleep when the horizontal speed reaches zero.
//! Sleep leaves for Recover when attack_timer runs out; Turn hands over to the state the owner names.
//! Start at mechakoopa_create_body_model_and_anims_80ac16d0 (model and anims) and mechakoopa_bind_variant_anim_80ac1800 (clip binder); the attack timer is mechakoopa_tick_attack_timer_80ac1e10 and the contact pair handler is da_en_mecha_koopa_hit_callback_shell.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl8042C1B0, Tbl80B30210, Tbl80B3022C, Tbl80B30280, Tbl80B30318, Tbl80B30340};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DEn};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DAcPy, DActor, DActorMultiState, DaEnMechaKoopa, FBase};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_TURN: usize = EN84_DAT_80B759E0;
const F_2: usize = DAT_80B30228;
const F_1: usize = DAT_80B30224;
const F_3: usize = EN84_FLOAT_80B30320;
const F_0: usize = DAT_80B3027C;
const STATE_RECOVER: usize = EN84_DAT_80B75B20;
const F_0_5: usize = DAT_80B302B4;
const STATE_SLEEP: usize = EN84_DAT_80B75A20;
const F_2_2: usize = EN84_DAT_80B30348;
const F_NEG_0_1875: usize = EN84_DAT_80B3034C;
const STATE_WALK: usize = EN84_DAT_80B759A0;
const F_0_2: usize = DAT_80B30290;
const F_3_2: usize = DAT_80B30294;
const F_NEG_4: usize = DAT_80B30298;
const F_NEG_0_1875_2: usize = DAT_80B3029C;
const F_0_1875: usize = DAT_80B302B0;

/// `mAllocatorDummyHeap_c::getInstance( void )`.
const M_ALLOCATOR_DUMMY_HEAP_GET_INSTANCE: usize = 0x8016_A5D0;


/// Enters the walk state. If the owner reports the actor inside the turn region, the body is
/// rebound to variant 0, and the horizontal speed is then set from the facing side.
///
/// # Original
/// - Ghidra: `FUN_80ac2dc0` at `0x80AC2DC0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2dc0_FUN_80ac2dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// May call the untranslated variant binder `0x80AC1800` and writes the `+0xE8`
/// speed word.
///
/// # Safety
/// The owner object at `+0x394`, its vtable slot `+0x2C` result and the object
/// vtable slot `+0x18` must be valid.
///
/// # Confidence
/// medium - the two vtable hops, the region word and the table read are literal;
/// the binder body is untranslated, so its float ABI is the one wave 55 used.
pub unsafe fn da_en_mecha_koopa_initialize_state_walk(this: usize) {
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let owner_vtable = platform::read_u32(multi.state_mgr_addr() as usize) as usize;
    let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
    let object = call1(get_object, multi.state_mgr_addr()) as usize;

    let object_vtable = platform::read_u32(object) as usize;
    let contains = platform::read_u32(object_vtable + 0x18) as usize;
    if call2(contains, object as u32, rel(STATE_TURN) as u32) != 0 {
        call5_f64x2(
            rel(FN_80AC1800),
            ro_f32(F_2) as f64,
            ro_f32(F_1) as f64,
            this as u32,
            0,
            0,
        );
    }

    let side = act.facing() as usize;
    body.speed().set_x(f32::from_bits(Tbl80B30318::at(rel(EN84_TBL_80B30318)).arr_0(side)));
}

/// Per-frame walk step. It releases the body animation holders, plays the step sound when the
/// anm_chr clip reaches its mark, runs the floor, head and wall checks, and when probe_timer runs
/// out it looks for a partner that makes the actor turn.
///
/// # Original
/// - Ghidra: `FUN_80ac2e70` at `0x80AC2E70` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2e70_FUN_80ac2e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases the `+0x5C0`/`+0x548` holders, may emit sound event `0x20E`, writes
/// `+0xEC`, `+0x5FA` and possibly switches to the `0x80B759E0` state.
///
/// # Safety
/// `this`, both holders, the `+0x1EC` controller and the sound manager must be
/// valid.
///
/// # Confidence
/// medium - every call, offset and the `0x28` reload are literal; the roles of
/// the `+0x588` threshold and of the contact probe are inferred.
pub unsafe fn da_en_mecha_koopa_execute_state_walk(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    release_via_slot(mecha.anm_tex_addr() as usize, 0x14);
    release_via_slot(mecha.body_addr() as usize, 0x1C);

    let clip = call1_ret_f32(BANM_GET_FRAME, mecha.anm_chr_addr());
    if ro_f32(F_3) == clip {
        let mut position = GuestLocal::at_frame_unwritten(8, [0f32; 3]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(ENEMY_SOUND),
            0x20E,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let contact = call1(D_BC_IS_FOOT, act.bc().addr);
    if contact != 0 {
        body.speed().set_y(ro_f32(F_0));
    }
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        act.bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    let side = act.facing() as u32;
    let mut turn = (act.bc().unk_88() & 0x15u32.checked_shl(side & 63).unwrap_or(0)) != 0;

    let countdown = mecha.probe_timer().wrapping_sub(1);
    mecha.set_probe_timer(countdown);
    if countdown == 0 {
        mecha.set_probe_timer(0x28);
        // observed: `bl 0x80AC1CD0`, the body `probe_contact` repeats.
        let partner = crate::platform::in_frame(rel(0x80AC_1CD0u32), || probe_contact(this));
        if partner != 0 {
            let partner_behind = DBaseActor::at(partner).pos().x() < body.pos().x();
            // observed 0x80AC2F9C `cmpl r3,r0`: the 0/1 CR0.LT result is compared
            // against the raw facing byte, not against `side != 0`.
            if (partner_behind as u32) != side {
                turn = true;
            }
        }
    }

    if turn {
        switch_state(this, rel(STATE_TURN));
    }
}

/// Per-frame turn step. It runs the same animation and check sequence as the walk step, rotates the
/// angle toward the target for its facing side, and when it arrives it hands over to the state the
/// owner names.
///
/// # Original
/// - Ghidra: `FUN_80ac3020` at `0x80AC3020` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3020_FUN_80ac3020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases both holders, may emit sound `0x20E`, writes `+0x102`/`+0xEC`, and
/// may switch to `0x80B75B20` with the object returned by the owner vtable.
///
/// # Safety
/// As [`da_en_mecha_koopa_execute_state_walk`]; the owner vtable slots `+0x2C` and `+0xD4` must exist.
///
/// # Confidence
/// medium - the call order and the `0x400` blend mode are literal; the meaning
/// of the `0x8015F4F0` completion result and of the handed-over object is
/// inferred.
pub unsafe fn da_en_mecha_koopa_execute_state_turn(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    release_via_slot(mecha.anm_tex_addr() as usize, 0x14);
    release_via_slot(mecha.body_addr() as usize, 0x1C);

    let clip = call1_ret_f32(BANM_GET_FRAME, mecha.anm_chr_addr());
    if ro_f32(F_3) == clip {
        let mut position = GuestLocal::new([0f32; 3]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(ENEMY_SOUND),
            0x20E,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let contact = call1(D_BC_IS_FOOT, act.bc().addr);
    if contact != 0 {
        body.speed().set_y(ro_f32(F_0));
    }
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        act.bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    let side = act.facing() as usize;
    let target = Tbl80B3022C::at(rel(EN84_TBL_80B3022C)).arr_0(side) as i16 as i32 as u32;
    let reached = call3(S_LIB_CHASE_ANGLE, (this + 0x102) as u32, target, 0x400);
    if reached != 0 {
        let owner_vtable = platform::read_u32(multi.state_mgr_addr() as usize) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, multi.state_mgr_addr());
        switch_state(this, object as usize);
    }
}

/// Per-frame sleep step. It releases the holders, runs the shared frame helpers and the
/// attack_timer step, and goes to the recover state when attack_timer runs out.
///
/// # Original
/// - Ghidra: `FUN_80ac31a0` at `0x80AC31A0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac31a0_FUN_80ac31a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases `+0x5C0`/`+0x548`, runs [`mechakoopa_step_physics_with_foot_sound_80ac1d50`], reads and decrements the
/// `+0x5F8` countdown through [`mechakoopa_tick_attack_timer_80ac1e10`], and may switch state.
///
/// # Safety
/// `this` and both holders must be live.
///
/// # Confidence
/// high - only four calls, one helper and one guard; all are literal.
pub unsafe fn da_en_mecha_koopa_execute_state_sleep(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    release_via_slot(mecha.anm_tex_addr() as usize, 0x14);
    release_via_slot(mecha.body_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    platform::in_frame(rel(0x80AC_1D50u32), || mechakoopa_step_physics_with_foot_sound_80ac1d50(this));
    if platform::in_frame(rel(0x80AC_1E10u32), || mechakoopa_tick_attack_timer_80ac1e10(this)) == 0 {
        switch_state(this, rel(STATE_RECOVER));
    }
}

/// Per-frame slide step. When the button mask is pressed it flips the facing, turns the angle
/// around and halves the horizontal speed; it then goes to recover when attack_timer runs out, or
/// to sleep when the horizontal speed reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80ac3650` at `0x80AC3650` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3650_FUN_80ac3650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Writes `+0x348`, `+0x102` and `+0xE8`; runs [`mechakoopa_step_physics_with_foot_sound_80ac1d50`] and
/// [`mechakoopa_tick_attack_timer_80ac1e10`]; may switch state once.
///
/// # Safety
/// `this` and both holders must be live; the `0x80B302B4` factor must be
/// readable.
///
/// # Confidence
/// medium - the mask, the flip, the angle table and the speed negation are
/// literal; the factor's gameplay meaning is inferred.
pub unsafe fn da_en_mecha_koopa_execute_state_slide(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    release_via_slot(mecha.anm_tex_addr() as usize, 0x14);
    release_via_slot(mecha.body_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    platform::in_frame(rel(0x80AC_1D50u32), || mechakoopa_step_physics_with_foot_sound_80ac1d50(this));

    let side = act.facing() as u32;
    if (act.bc().unk_88() & 0x15u32.checked_shl(side & 63).unwrap_or(0)) != 0 {
        let next = (side ^ 1) as u8;
        act.set_facing(next);
        body.angle().set_y((Tbl80B3022C::at(rel(EN84_TBL_80B3022C)).arr_0(next as usize)) as i16);
        let speed = body.speed().x() * -ro_f32(F_0_5);
        body.speed().set_x(speed);
    }

    if platform::in_frame(rel(0x80AC_1E10u32), || mechakoopa_tick_attack_timer_80ac1e10(this)) == 0 {
        switch_state(this, rel(STATE_RECOVER));
    } else if body.speed().x() == ro_f32(F_0) {
        switch_state(this, rel(STATE_SLEEP));
    }
}

/// Enters the kick state. It sets the busy bit, plays the kick sound, seeds speed, gravity and
/// angle from the facing side, sets the collision bits, and re-arms attack_timer through the
/// variant binder.
///
/// # Original
/// - Ghidra: `FUN_80ac3770` at `0x80AC3770` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3770_FUN_80ac3770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Writes `+0x120`, `+0xE8`, `+0xEC`, `+0xF0`, `+0x102`, `+0x114`, `+0x134`,
/// `+0x175`, `+0x178` and calls [`mechakoopa_bind_variant_1_and_set_attack_timer_80ac1d00`].
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - every constant, table base and store is literal; only the `0x90`
/// flag bits' meaning is unknown.
pub unsafe fn da_en_mecha_koopa_initialize_state_kick(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    body.set_flags_120(body.flags_120() | 4);

    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x20A,
        position.as_mut_ptr() as u32,
        0,
    );

    let side = act.facing() as usize;
    body.speed().set_x(f32::from_bits(Tbl80B30340::at(rel(EN84_TBL_80B30340)).arr_0(side)));
    body.speed().set_y(ro_f32(F_2_2));
    body.speed().set_z(ro_f32(F_0));
    body.angle().set_y((Tbl80B3022C::at(rel(EN84_TBL_80B3022C)).arr_0(side)) as i16);
    act.set_unk_134(0);
    body.set_gravity(ro_f32(F_NEG_0_1875));
    act.cc().set_unk_2d(9);
    act.cc().set_unk_30(act.cc().unk_30() | 0x90);
    platform::in_frame(rel(0x80AC_1D00u32), || mechakoopa_bind_variant_1_and_set_attack_timer_80ac1d00(this));
}

/// Per-frame kick step. When the button mask is pressed it plays a sound, flips the facing and
/// reverses the horizontal speed; it leaves for recover when attack_timer runs out, or for sleep
/// when the speed reaches zero, clearing the owner-player byte on either exit.
///
/// # Original
/// - Ghidra: `FUN_80ac3870` at `0x80AC3870` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3870_FUN_80ac3870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases both holders, may emit sound `0x20B`, writes `+0x348`, `+0x102`,
/// `+0xE8` and `+0x38D`, and may switch to `0x80B75B20`/`0x80B75A20`.
///
/// # Safety
/// As [`da_en_mecha_koopa_execute_state_slide`].
///
/// # Confidence
/// medium - the mask, the flip and the two transitions are literal; the `0xFF`
/// written to `+0x38D` is an "unset" marker inferred from [`mechakoopa_enter_carried_state_80ac2370`].
pub unsafe fn da_en_mecha_koopa_execute_state_kick(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    release_via_slot(mecha.anm_tex_addr() as usize, 0x14);
    release_via_slot(mecha.body_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    platform::in_frame(rel(0x80AC_1D50u32), || mechakoopa_step_physics_with_foot_sound_80ac1d50(this));

    let side = act.facing() as u32;
    if (act.bc().unk_88() & 0x15u32.checked_shl(side & 63).unwrap_or(0)) != 0 {
        let mut position = GuestLocal::at_frame_unwritten(8, [0f32; 3]);
        let sound = platform::read_u32(ENEMY_SOUND);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            sound,
            0x20B,
            position.as_mut_ptr() as u32,
            0,
        );

        let next = act.facing() ^ 1;
        let speed = -body.speed().x();
        act.set_facing(next);
        body.angle().set_y((Tbl80B3022C::at(rel(EN84_TBL_80B3022C)).arr_0(next as usize)) as i16);
        body.speed().set_x(speed);
    }

    if platform::in_frame(rel(0x80AC_1E10u32), || mechakoopa_tick_attack_timer_80ac1e10(this)) == 0 {
        act.set_owner_player((0xFF as u8) as i8);
        switch_state(this, rel(STATE_RECOVER));
    } else if body.speed().x() == ro_f32(F_0) {
        act.set_owner_player((0xFF as u8) as i8);
        switch_state(this, rel(STATE_SLEEP));
    }
}

/// Leaves the attack state. It clears the busy bit, plays the recover sound, and rebinds the body
/// clip to variant 3.
///
/// # Original
/// - Ghidra: `FUN_80ac39c0` at `0x80AC39C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac39c0_FUN_80ac39c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Writes `+0x120`, emits sound `0x20D`, and calls the untranslated binder.
///
/// # Safety
/// `this` must be live and the sound manager valid.
///
/// # Confidence
/// high - the mask clear, the event id and the binder arguments are literal.
pub unsafe fn da_en_mecha_koopa_initialize_state_recover(this: usize) {
    let body = DBaseActor::at(this);
    body.set_flags_120(body.flags_120() & 0xFFFF_FFFB);

    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x20D,
        position.as_mut_ptr() as u32,
        0,
    );

    call5_f64x2(
        rel(FN_80AC1800),
        ro_f32(F_2) as f64,
        ro_f32(F_1) as f64,
        this as u32,
        3,
        1,
    );
}

/// Per-frame recover step. It runs the movement and check sequence and goes back to walk when the
/// anm_chr animation reports that it has stopped.
///
/// # Original
/// - Ghidra: `FUN_80ac3a60` at `0x80AC3A60` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3a60_FUN_80ac3a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases both holders, runs the shared frame helpers and may switch state.
///
/// # Safety
/// `this` and both holders must be live.
///
/// # Confidence
/// medium - the call order is literal; the `0x80169020` result role is inferred
/// from its guard.
pub unsafe fn da_en_mecha_koopa_execute_state_recover(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    release_via_slot(mecha.anm_tex_addr() as usize, 0x14);
    release_via_slot(mecha.body_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let contact = call1(D_BC_IS_FOOT, act.bc().addr);
    if contact != 0 {
        body.speed().set_y(ro_f32(F_0));
    }
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        act.bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    if call1(FANM_IS_STOP, mecha.anm_chr_addr()) != 0 {
        switch_state(this, rel(STATE_WALK));
    }
}


// ---------------------------------------------------------------------------
// Wave 69: `0x80AC0000` bucket continuation.
//
// Three state-descriptor skeletons and the actor constructors they front:
// `0x80AC4410..0x80AC47D0` (the `g3d/met.brres` actor family),
// `0x80AC6BA0..0x80AC6F80` (the `g3d/huhu.brres` actor) and
// `0x80ACD5E0..0x80ACD9A0` (the `net_walk` / rail-poly-child family).
// Each skeleton is the same five-entry shape seen in waves 46, 54, 55 and 68:
// two normalisers, N constant producers, the `+0x30` chain walker, the
// `:`-suffix name predicate and two 48-byte deleting-destructor forwarders.
// ---------------------------------------------------------------------------

/// Resets a state descriptor and, when the mode is positive, runs its second cleanup; returns the
/// same descriptor.
///
/// # Original
/// - Ghidra: `FUN_80ac4410` at `0x80AC4410` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4410_FUN_80ac4410.c`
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
pub unsafe fn s_f_state_id_da_en_mecha_koopa_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Resets a state descriptor and optionally runs its second cleanup, the same as the first
/// descriptor reset; returns the descriptor.
///
/// # Original
/// - Ghidra: `FUN_80ac4470` at `0x80AC4470` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4470_FUN_80ac4470.c`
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
/// Same as [`s_f_state_id_da_en_mecha_koopa_destruct`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`s_f_state_id_da_en_mecha_koopa_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_mecha_koopa_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the shared fixed state descriptor used by the base state family.
///
/// # Original
/// - Ghidra: `FUN_80ac44d0` at `0x80AC44D0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac44d0_FUN_80ac44d0.c`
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
pub unsafe fn return_data_80357bf4_80ac44d0() -> u32 {
    0x8035_7BF4
}

/// Returns a second shared fixed state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80ac44e0` at `0x80AC44E0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac44e0_FUN_80ac44e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80352DB4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80352db4_80ac44e0() -> u32 {
    0x8035_2DB4
}

/// Walks the chain of linked objects and returns the last node before the first child that reports
/// ready.
///
/// # Original
/// - Ghidra: `FUN_80ac45d0` at `0x80AC45D0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac45d0_FUN_80ac45d0.c`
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
pub unsafe fn mechakoopa_find_node_before_matching_link_80ac45d0(node: usize) -> usize {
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

/// Tests whether an object's type name matches a given name after both are reduced to the part
/// after their last colon.
///
/// # Original
/// - Ghidra: `FUN_80ac46b0` at `0x80AC46B0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac46b0_FUN_80ac46b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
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
pub unsafe fn s_f_state_id_da_en_mecha_koopa_is_same_name(name_object: usize, other: usize) -> bool {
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

/// Forwards a deleting destructor call to a state object through its interface.
///
/// # Original
/// - Ghidra: `FUN_80ac4770` at `0x80AC4770` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4770_FUN_80ac4770.c`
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
pub unsafe fn s_f_state_id_da_en_mecha_koopa_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a deleting destructor call through a second interface slot of a state object.
///
/// # Original
/// - Ghidra: `FUN_80ac47a0` at `0x80AC47A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac47a0_FUN_80ac47a0.c`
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
pub unsafe fn s_f_state_id_da_en_mecha_koopa_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Builds one variant of the mecha koopa: it latches the variant, creates the heap, loads the
/// mecha_koopa model, creates the body model and both animation holders with the variant's clip,
/// and closes the heap.
///
/// # Original
/// - Ghidra: `FUN_80ac16d0` at `0x80AC16D0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac16d0_FUN_80ac16d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
/// * `variant` - index into the clip table `0x80B30210`.
///
/// # Side effects
/// Allocates one model and three holders; writes `+0x5FC`, `+0x544`, `+0x548`,
/// `+0x588` and `+0x5C0`.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid; `variant`
/// must be in range for the clip table.
///
/// # Confidence
/// high - both strings, the clip table, every holder offset and all six call
/// shapes are literal.
pub unsafe fn mechakoopa_create_body_model_and_anims_80ac16d0(this: usize, variant: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    mecha.set_variant(variant as u8);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        mecha.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_80B58CF8) as u32,
        rel(STR_80B58CE0) as u32,
    );
    platform::write_u32(mecha.res_file_addr() as usize, model);

    let node = call2(RES_FILE_GET_RES_MDL, mecha.res_file_addr(), rel(STR_80B58CF8) as u32);
    let mut node_word = GuestLocal::new([node]);
    call6(
        MDL_CREATE,
        mecha.body_addr(),
        node_word.as_mut_ptr() as u32,
        mecha.heap_alloc_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, mecha.body_addr());

    let clip_name = Tbl80B30210::at(rel(TBL_80B30210)).arr_0(variant);
    let clip_a = call2(RES_FILE_GET_RES_ANM_CHR, mecha.res_file_addr(), clip_name);
    let mut body_a = GuestLocal::new([node]);
    let mut clip_a_word = GuestLocal::new([clip_a]);
    call5(
        ANM_CHR_CREATE,
        mecha.anm_chr_addr(),
        body_a.as_mut_ptr() as u32,
        clip_a_word.as_mut_ptr() as u32,
        mecha.heap_alloc_addr(),
        0,
    );

    let clip_b = call2(RES_FILE_GET_RES_ANM_TEX_PAT, mecha.res_file_addr(), clip_name);
    let mut body_b = GuestLocal::new([node]);
    let mut clip_b_word = GuestLocal::new([clip_b]);
    call6(
        ANM_TEX_PAT_CREATE,
        mecha.anm_tex_addr(),
        body_b.as_mut_ptr() as u32,
        clip_b_word.as_mut_ptr() as u32,
        mecha.heap_alloc_addr(),
        0,
        1,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, mecha.heap_alloc_addr());
}

/// Rebuilds the body transform from its position and three angles. When the actor is inside the
/// carry region it first repositions it from carry_offset, then applies the transform and the scale
/// to body.
///
/// # Original
/// - Ghidra: `FUN_80ac1920` at `0x80AC1920` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1920_FUN_80ac1920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Writes the position at `+0xAC`/`+0xB0`, the matrix at `+0x7C`, and the
/// three holders/transforms driven through `0x8016A170`, `0x8016A150` and
/// `0x8016A1A0`.
///
/// # Safety
/// `this`, its owner at `+0x394` and the holder at `+0x548` must be live; the
/// region object `0x80B75A5C` and the basis vector must be readable.
///
/// # Confidence
/// medium - every call and offset is literal; the semantics of the `+0x14`
/// predicate and of `0x80097A20` are inferred from the surrounding matrix
/// work.
pub unsafe fn mechakoopa_update_body_matrix_80ac1920(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let multi = DActorMultiState::at(this);
    let body = DBaseActor::at(this);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);

    // `lwzu r12,0x394(r3)`: `+0x394` is an embedded object whose vtable is
    // its first word; it is passed as `this`.
    let owner = multi.state_mgr_addr() as usize;
    let get_object = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let object = call1(get_object, owner as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let contains = platform::read_u32(object_vtable + 0x14) as usize;
    if call2(contains, object as u32, rel(DAT_80B75A5C) as u32) != 0 {
        let mut snapshot = GuestLocal::new([0f32; 4]);
        call3(
            D_EN_CALC_CARRY_POS,
            snapshot.as_mut_ptr() as u32,
            this as u32,
            mecha.carry_offset().addr,
        );
        position[0] = snapshot[0];
        position[1] = snapshot[1];
        position[2] = snapshot[2];
        body.pos().set_x(snapshot[0]);
        body.pos().set_y(snapshot[1]);
    }

    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    // `bl 0x801C0BD0` builds the translation into `+0x7C` first.
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );
    // `lhz r0,0x12(r1)`: the Y rotation takes the second angle.
    let mut yaw = GuestLocal::new([angles[1]]);
    call2(M_MTX_YROT_M, body.matrix_addr(), yaw.as_mut_ptr() as u32);

    let mut basis = GuestLocal::new([0u32; 13]);
    call4_f64x3(
        PSMTX_TRANS,
        platform::read_f32(rel(DAT_80B75978)) as f64,
        platform::read_f32(rel(DAT_80B7597C)) as f64,
        platform::read_f32(rel(DAT_80B75980)) as f64,
        basis.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        basis.as_mut_ptr() as u32,
        body.matrix_addr(),
    );

    // `lhz r0,0x10(r1)`: the X rotation takes the first angle.
    let mut pitch = GuestLocal::new([angles[0]]);
    call2(M_MTX_XROT_M, body.matrix_addr(), pitch.as_mut_ptr() as u32);

    let mut inverse = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        -(platform::read_f32(rel(DAT_80B75978)) as f64),
        -(platform::read_f32(rel(DAT_80B7597C)) as f64),
        -(platform::read_f32(rel(DAT_80B75980)) as f64),
        inverse.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        inverse.as_mut_ptr() as u32,
        body.matrix_addr(),
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, mecha.body_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, mecha.body_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, mecha.body_addr(), 0);
}

/// Stores the table value selected by the facing side in a base-class scalar field.
///
/// # Original
/// - Ghidra: `FUN_80ac1ae0` at `0x80AC1AE0` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1ae0_FUN_80ac1ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose variant byte lives at `+0x348`.
///
/// # Side effects
/// Writes one word at `+0x164`.
///
/// # Safety
/// `this` must be readable and the variant table must be in range.
///
/// # Confidence
/// high - the table base, index expression and store are literal.
pub unsafe fn set_cc_unk_1c_from_facing_80ac1ae0(this: usize) {
    let act = DActor::at(this);
    let variant = act.facing() as usize;
    act.cc().set_unk_1c(f32::from_bits(Tbl80B30280::at(rel(TBL_80B30280)).arr_0(variant)));
}

/// Spawns the attack-impact effect at the body's current transform; the first call also sets up the
/// shared effect scale.
///
/// # Original
/// - Ghidra: `FUN_80ac1b00` at `0x80AC1B00` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1b00_FUN_80ac1b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Spawns effect `Wm_en_comattack`; may write the three scale words and the
/// latch at `0x80B75B90` on the first call.
///
/// # Safety
/// `this` and the holder at `+0x548` must be live.
///
/// # Confidence
/// high - the effect name, the latch logic and every offset are literal.
pub unsafe fn mechakoopa_spawn_comattack_effect_80ac1b00(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let mut frame = GuestLocal::new([0u8; 56]);
    let mut transform = GuestLocal::new([0u8; 16]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        mecha.body_addr(),
        0,
        frame.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        frame.as_mut_ptr() as u32,
        transform.as_mut_ptr() as u32,
    );

    if platform::read_u8(rel(DAT_80B75B90)) == 0 {
        let scale = platform::read_u32(rel(DAT_80B30288));
        platform::write_u32(rel(DAT_80B75B94), scale);
        platform::write_u32(rel(DAT_80B75B98), scale);
        platform::write_u32(rel(DAT_80B75B9C), scale);
        platform::write_u8(rel(DAT_80B75B90), 1);
    }

    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_80B58D08) as u32,
        0,
        transform.as_mut_ptr() as u32,
        0,
        rel(DAT_80B75B94) as u32,
    );
}

/// Spawns the hard-hit effect at the body's current transform.
///
/// # Original
/// - Ghidra: `FUN_80ac1b90` at `0x80AC1B90` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1b90_FUN_80ac1b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Spawns effect `Wm_mr_hardhit`.
///
/// # Safety
/// `this` and the holder at `+0x548` must be live.
///
/// # Confidence
/// high - the effect name and both transform calls are literal.
pub unsafe fn mechakoopa_spawn_hardhit_effect_80ac1b90(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let mut frame = GuestLocal::new([0u8; 56]);
    let mut transform = GuestLocal::new([0u8; 16]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        mecha.body_addr(),
        0,
        frame.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        frame.as_mut_ptr() as u32,
        transform.as_mut_ptr() as u32,
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_80B58D18) as u32,
        0,
        transform.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Fills the attack record from a fixed template, the actor's variant, and the mode byte read
/// through the holder.
///
/// # Original
/// - Ghidra: `FUN_80ac1bf0` at `0x80AC1BF0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1bf0_FUN_80ac1bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the record.
/// * `holder` - object whose vtable slot `+0x6C` returns the mode byte.
///
/// # Side effects
/// Writes seven words and three bytes starting at `+0x414`.
///
/// # Safety
/// `this` must be writable and `holder` must expose a readable vtable with a
/// valid slot `+0x6C`.
///
/// # Confidence
/// medium - every constant and store is literal; the meaning of the accessor
/// result is inferred from its position in the record.
pub unsafe fn mechakoopa_set_death_params_from_other_80ac1bf0(this: usize, holder: usize) {
    let en = DEn::at(this);
    let act = DActor::at(this);
    let variant = act.facing();
    let vtable = platform::read_u32(holder + 0x60) as usize;
    let accessor = platform::read_u32(vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
    let source = call1(accessor, holder as u32) as usize;
    let mode = platform::read_u8(source);

    en.set_death_pending(1);
    en.set_death_speed_x(ro_f32(F_0_2));
    en.set_death_speed_y(ro_f32(F_3_2));
    en.set_death_fall_limit(ro_f32(F_NEG_4));
    en.set_death_accel(ro_f32(F_NEG_0_1875_2));
    en.set_death_state(platform::read_u32(rel(DAT_80B302A0)));
    en.set_death_unk_428(platform::read_u32(rel(DAT_80B302A4)));
    en.set_death_unk_42c(platform::read_u32(rel(DAT_80B302A8)));
    en.set_death_variant(variant);
    en.set_death_killer_slot(mode);
}

/// Runs the nearby-player search for the actor and returns the partner it finds.
///
/// # Original
/// - Ghidra: `FUN_80ac1cd0` at `0x80AC1CD0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1cd0_FUN_80ac1cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor passed through to `0x80064740`.
///
/// # Side effects
/// Calls `0x80064740(this, &scratch)`.
///
/// # Safety
/// `this` must be acceptable to `0x80064740`.
///
/// # Confidence
/// medium - the call and scratch size are literal; the callee role is
/// inferred from its use in the state machine.
pub unsafe fn forward_to_d_actor_search_near_player_80ac1cd0(this: usize) -> u32 {
    let mut scratch = GuestLocal::new([0u32; 2]);
    call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, scratch.as_mut_ptr() as u32)
}

/// Enters the attack phase: rebinds the body clip to variant 1 and arms attack_timer at its start
/// value.
///
/// # Original
/// - Ghidra: `FUN_80ac1d00` at `0x80AC1D00` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1d00_FUN_80ac1d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor entering the attack.
///
/// # Side effects
/// Calls the (untranslated) variant binder and writes the countdown at
/// `+0x5F8`.
///
/// # Safety
/// `this` must be a live actor; the binder contract is described at
/// [`FN_80AC1800`].
///
/// # Confidence
/// medium - the two constants and the store are literal; the binder body is
/// untranslated, so the float argument ABI is inferred.
pub unsafe fn mechakoopa_bind_variant_1_and_set_attack_timer_80ac1d00(this: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    call5_f64x2(
        rel(FN_80AC1800),
        ro_f32(F_2) as f64,
        ro_f32(F_1) as f64,
        this as u32,
        1,
        1,
    );
    mecha.set_attack_timer(0x1FF);
}

/// Shared per-frame physics step: updates the controller and bounds, runs the floor and wall
/// checks, and plays a sound when the actor is on the floor with a positive vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80ac1d50` at `0x80AC1D50` (192 bytes)
/// - Extent: `0x80AC1D50..0x80AC1E10` (192 bytes), closing `blr` at `0x80AC1E0C`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1d50_FUN_80ac1d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Runs `0x800955F0`/`0x800957B0`/`0x80096F60`/`0x80097050` frame helpers,
/// advances the controller at `+0x1EC`, and may emit one sound event.
///
/// # Safety
/// `this`, the controller at `+0x1EC` and the sound manager at `0x80429D5C`
/// must be valid.
///
/// # Confidence
/// medium - every call, offset and the threshold comparison is literal; the
/// frame-helper roles are inferred from their position.
pub unsafe fn mechakoopa_step_physics_with_foot_sound_80ac1d50(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(D_EN_POS_MOVE, this as u32);
    let saved = call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    call4_f64x3(
        D_EN_BOUND,
        ro_f32(F_0_1875) as f64,
        ro_f32(F_0_5) as f64,
        ro_f32(F_0_5) as f64,
        this as u32,
    );

    let contact = call1(D_BC_IS_FOOT, act.bc().addr);
    if contact != 0
        && ro_f32(F_0) < body.speed().y()
    {
        let mut position = GuestLocal::at_frame_unwritten(8, [0f32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(ENEMY_SOUND),
            0x20B,
            position.as_mut_ptr() as u32,
            0,
        );
    }
    call2(D_BC_CHECK_HEAD, act.bc().addr, saved);
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);
}

/// Counts attack_timer down by one, plays a sound while it is in its final phase, rebinds variant 2
/// when it reaches the switch point, and returns the new count.
///
/// # Original
/// - Ghidra: `FUN_80ac1e10` at `0x80AC1E10` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1e10_FUN_80ac1e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose countdown is advanced.
///
/// # Returns
/// The decremented count (`old - 1` as a 32-bit value).
///
/// # Side effects
/// Writes `+0x5F8`, may emit one sound event and may call the variant binder
/// [`FN_80AC1800`] with `(2, 0)`.
///
/// # Safety
/// `this` must be a live actor and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// medium - the arithmetic, the `0x61` boundary and the event id are literal;
/// the binder body is untranslated.
pub unsafe fn mechakoopa_tick_attack_timer_80ac1e10(this: usize) -> u32 {
    let mecha = DaEnMechaKoopa::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    // observed 0x80AC1E30/0x80AC1E34/0x80AC1EA4: `lhz`, `addi r0,r29,-1`,
    // and the return is the full 32-bit `old - 1`, so keep it as `u32`.
    let old = mecha.attack_timer() as u32;
    let next = old.wrapping_sub(1);
    mecha.set_attack_timer(next as u16);

    let sound = platform::read_u32(ENEMY_SOUND);
    if next < 0x61 {
        let actor_id = fbase.id();
        let mut position = GuestLocal::at_frame_unwritten(8, [0f32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call5(
            SND_OBJCT_CMN_EMY_HOLD_SOUND,
            sound,
            0x20C,
            actor_id,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    if old == 0x61 {
        call5_f64x2(
            rel(FN_80AC1800),
            ro_f32(F_2) as f64,
            ro_f32(F_1) as f64,
            this as u32,
            2,
            0,
        );
    }
    next
}

/// Sends a hit at the actor's offset position, plays a sound, and fills the attack record from the
/// variant and a fixed template.
///
/// # Original
/// - Ghidra: `FUN_80ac1ed0` at `0x80AC1ED0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1ed0_FUN_80ac1ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the record.
///
/// # Side effects
/// Writes the record at `+0x414..+0x432` and emits one sound event.
///
/// # Safety
/// `this` must be writable, the variant byte in range for `0x8042C1B0`, and
/// the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// medium - every table base and store is literal; the record field roles are
/// inferred from the template layout.
pub unsafe fn mechakoopa_play_hit_effect_and_set_death_params_80ac1ed0(this: usize) {
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x() + body.center_offset().x();
    let y = body.pos().y() + body.center_offset().y();
    let mut record = GuestLocal::new([x.to_bits(), y.to_bits(), platform::read_u32(rel(DAT_80B302D8))]);
    call2(D_EN_HITDAMAGE_EFFECT, this as u32, record.as_mut_ptr() as u32);

    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x17B,
        position.as_mut_ptr() as u32,
        0,
    );

    let variant = act.facing() as usize;
    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(Tbl8042C1B0::at(TBL_8042C1B0).arr_0(variant)));
    en.set_death_speed_y(f32::from_bits(platform::read_u32(DAT_8042C2D4)));
    en.set_death_fall_limit(f32::from_bits(platform::read_u32(DAT_8042C2D8)));
    en.set_death_accel(f32::from_bits(platform::read_u32(DAT_8042C2D0)));
    en.set_death_state(platform::read_u32(rel(DAT_80B302C8)));
    en.set_death_unk_428(platform::read_u32(rel(DAT_80B302CC)));
    en.set_death_unk_42c(platform::read_u32(rel(DAT_80B302D0)));
    en.set_death_variant(variant as u8);
    en.set_death_killer_slot((platform::read_u32(rel(DAT_80B302D4)) >> 16) as u8);
}

/// Cancels carrying for any player holding this actor, and releases the body holders when a
/// recorded word no longer matches the current allocator instance.
///
/// # Original
/// - Ghidra: `FUN_80ac2220` at `0x80AC2220` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2220_FUN_80ac2220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor whose contact is reported.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May call `0x8012E510` once per owning player and releases up to three
/// holders.
///
/// # Safety
/// `this` must be a live actor; the player table behind `0x8005F900`, the
/// `+0x588`/`+0x548`/`+0x5C0` holders and their vtables must be valid.
///
/// # Confidence
/// medium - the four-slot loop, the owner comparison and all three release
/// slots are literal; the player/contact roles of `0x8012E510` and `0x80162D00`
/// are inferred from their call shape.
pub unsafe fn da_en_mecha_koopa_do_delete(this: usize) -> u32 {
    let mecha = DaEnMechaKoopa::at(this);
    let mut index = 0usize;
    while index < 4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize;
        if player != 0 {
            let owner = call1(F_MANAGER_SEARCH_BASE_BY_ID, DAcPy::at(player).unk_2a78()) as usize;
            if owner == this {
                call2(D_AC_PY_CANCEL_CARRY, player as u32, this as u32);
            }
        }
        index += 1;
    }

    let generation = call0_ret_u32(M_ALLOCATOR_DUMMY_HEAP_GET_INSTANCE);
    if mecha.unk_53c() != generation {
        release_via_slot(mecha.anm_chr_addr() as usize, 0x10);
        release_via_slot(mecha.body_addr() as usize, 0x10);
        release_via_slot(mecha.anm_tex_addr() as usize, 0x10);
    }
    1
}

/// Enters the carried state: copies the other object's player byte into the owner-player field,
/// clears carry_offset, and switches to the next state.
///
/// # Original
/// - Ghidra: `FUN_80ac2370` at `0x80AC2370` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2370_FUN_80ac2370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor being initialised.
/// * `other` - object whose `+0x60` vtable slot `+0x6C` yields the slot byte.
///
/// # Side effects
/// Writes `+0x38D`, `+0x5EC`, `+0x5F0`, `+0x5F4` and switches the actor to the
/// `0x80B75A5C` region through the class vtable slot `+0xD4`.
///
/// # Safety
/// `this` must be writable and `other` must expose a readable vtable whose
/// slot `+0x6C` returns a readable pointer.
///
/// # Confidence
/// medium - every store and both vtable slots are literal; the identity of the
/// `+0x6C` accessor result is inferred from its single-byte read.
pub unsafe fn mechakoopa_enter_carried_state_80ac2370(this: usize, other: usize) {
    let mecha = DaEnMechaKoopa::at(this);
    let act = DActor::at(this);
    let vtable = platform::read_u32(other + DBaseActor::OFFSET_VPTR) as usize;
    let accessor = platform::read_u32(vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
    let source = call1(accessor, other as u32) as usize;
    let slot = platform::read_u8(source);

    let zero = ro_u32(F_0);
    act.set_owner_player((slot) as i8);
    mecha.carry_offset().set_x(f32::from_bits(zero));
    mecha.carry_offset().set_y(f32::from_bits(zero));
    mecha.carry_offset().set_z(f32::from_bits(zero));

    switch_state(this, rel(DAT_80B75A5C));
}

/// Handles a shell-style contact with a partner: works out the partner's side, updates the
/// partner's counter and combo score, and fills the contact record on the frame owner.
///
/// # Original
/// - Ghidra: `FUN_80ac2a50` at `0x80AC2A50` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2a50_FUN_80ac2a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`), whose
///   pretended 64-bit return was split into owner/token, and the `_restgpr_25`
///   epilogue call (`0x802DCDB8`). `r3`, `r4` and `r5` are the incoming owner,
///   token and record owner (`mr r28,r3`, `mr r26,r4`, `lwz r25,4(r5)`); the
///   `li r3,1` before the epilogue is the return.
///
/// # Arguments
/// * `owner` - the frame owner (`r3`).
/// * `token` - the frame token (`r4`).
/// * `this` - actor that owns the record at `+0x414` (`r5`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x80026CA0` once, may advance `other + 0x134` and call
/// `0x80065B80`/`0x8009F710`, or emit sound event `0x17B`; writes the whole
/// `+0x414..+0x432` record.
///
/// # Safety
/// `this` must be writable, the frame owner and `*(this + 4)` must be live
/// actors, and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// medium - every store, table base and call is literal; the record field roles
/// are taken from [`mechakoopa_play_hit_effect_and_set_death_params_80ac1ed0`] and the `0x80026C00`/`0x80065B80` semantics
/// are inferred from the branch they guard.
pub unsafe fn da_en_mecha_koopa_hit_callback_shell(owner: usize, token: u32, this: usize) -> u32 {
    let partner = platform::read_u32(this + 4) as usize;

    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (DBaseActor::at(owner).pos().x() + DBaseActor::at(owner).center_offset().x()) as f64,
        (DBaseActor::at(partner).pos().x() + DBaseActor::at(partner).center_offset().x()) as f64,
    ) as u8;

    let target = call2(DA_EN_CARRY_ACM_SHELL_PLAYER_NO, owner as u32, partner as u32);
    call3(DA_EN_CARRY_SHELL_DAMAGE_EFFECT, owner as u32, token, partner as u32);

    let mut slot = 0xFFFF_FFFFu32;
    if target < 4 {
        call3(
            D_ACTOR_SLIDE_COMBO_SE,
            partner as u32,
            DActor::at(partner).unk_134(),
            (DEn::at(owner).unk_510() == 2) as u32,
        );
        let next = DActor::at(partner).unk_134().wrapping_add(1);
        DActor::at(partner).set_unk_134(next);
        if next as i32 >= 8 {
            DActor::at(partner).set_unk_134(8);
        }
        slot = call2(
            D_EN_COMBO_GET_COMBO_SCORE,
            (owner + 0x510) as u32,
            DActor::at(partner).unk_134(),
        );
    } else {
        let mut position = GuestLocal::new([0f32; 3]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            DBaseActor::at(owner).pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(ENEMY_SOUND),
            0x17B,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    DEn::at(owner).set_death_pending(1);
    DEn::at(owner).set_death_speed_x(f32::from_bits(Tbl8042C1B0::at(TBL_8042C1B0).arr_0(side as usize)));
    DEn::at(owner).set_death_speed_y(f32::from_bits(platform::read_u32(DAT_8042C2D4)));
    DEn::at(owner).set_death_fall_limit(f32::from_bits(platform::read_u32(DAT_8042C2D8)));
    DEn::at(owner).set_death_accel(f32::from_bits(platform::read_u32(DAT_8042C2D0)));
    DEn::at(owner).set_death_state(platform::read_u32(rel(EN84_DAT_80B30308)));
    DEn::at(owner).set_death_unk_428(slot);
    DEn::at(owner).set_death_unk_42c(platform::read_u32(rel(EN84_DAT_80B30310)));
    DEn::at(owner).set_death_variant(side);
    DEn::at(owner).set_death_killer_slot(target as u8);
    // dead: the export also packs `DAT_80B30314` and the two bytes above into a
    // quadword local that nothing reads.
    1
}

// --- 135b.2 `0x80AC1800` `daEnMechaKoopa_c` clip binder ----------------------

/// Binds one clip variant into the body's four holder layers: the chr and tex-pat animations over
/// the shared model, with the given loop flag, rate and frame.
///
/// # Original
/// - Ghidra: `FUN_80ac1800` at `0x80AC1800` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1800_FUN_80ac1800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` the animation bank, `+0x548` the shared
///   holder, `+0x588` the chr element, `+0x5C0` the tex-pat element.
/// - `variant`: `0..3`, the entry of the name table.
/// - `loop_flag`: forwarded as the fifth/sixth argument of both binders.
/// - `rate`: chr blend rate.
/// - `frame`: frame written into both holders.
///
/// # Side effects
/// Rebinds both holder chains, sets `+0x5FC` and writes two animation frames.
///
/// # Safety
/// The four holders and the animation bank must be constructed.
///
/// # Confidence
/// high - eight direct calls, the four-entry table and both float constants
/// are literal; the only judgement call is naming `variant`, which the table
/// supplies.
pub unsafe fn mechakoopa_bind_variant_anim_80ac1800(
    this: usize,
    variant: u32,
    loop_flag: u32,
    rate: f32,
    frame: f32,
) {
    let mecha = DaEnMechaKoopa::at(this);
    // observed: `rlwinm r0,r4,2,0,29` then `lwzx` over `0x80B30210`.
    let name = Tbl80B30210::at(rel(TBL_80B30210)).arr_0(variant as usize);
    mecha.set_variant(variant as u8);

    let mut chr = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, mecha.res_file_addr(), name)]);
    call4(
        ANM_CHR_SET_ANM,
        mecha.anm_chr_addr(),
        mecha.body_addr(),
        chr.as_mut_ptr() as u32,
        loop_flag,
    );
    call3_f64(
        MDL_SET_ANM,
        rate as f64,
        mecha.body_addr(),
        mecha.anm_chr_addr(),
    );
    w142_set_anim_rate(mecha.anm_chr_addr(), frame);

    let mut pat = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_TEX_PAT, mecha.res_file_addr(), name)]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        mecha.anm_tex_addr(),
        mecha.body_addr(),
        pat.as_mut_ptr() as u32,
        0,
        loop_flag,
    );
    let zero = ro_f32(F_0);
    call3_f64(
        MDL_SET_ANM,
        zero as f64,
        mecha.body_addr(),
        mecha.anm_tex_addr(),
    );
    call3_f64(ANM_TEX_PAT_SET_FRAME, zero as f64, mecha.anm_tex_addr(), 0);
    call3_f64(ANM_TEX_PAT_SET_RATE, frame as f64, mecha.anm_tex_addr(), 0);
}
