//! daEnIgaKuribo_c: the Iga Kuribo world-map enemy (unit iga_kuribo; "kuribo_iga" is its model). Its file holds 29 functions.
//! States: KyoroSt (0x80B733B8), Kyoro, Sleep, IgaWalk and IgaTurn, plus the Jump state whose entry is da_en_iga_kuribo_initialize_state_jump and step is da_en_iga_kuribo_execute_state_jump.
//! Kyoro (da_en_iga_kuribo_execute_state_kyoro) watches the walk holder and goes to Sleep; Sleep (da_en_iga_kuribo_initialize_state_sleep entry, da_en_iga_kuribo_execute_state_sleep step) swings and returns to KyoroSt when its timer runs out.
//! The two attack states are da_en_iga_kuribo_execute_state_iga_walk (to IgaTurn) and da_en_iga_kuribo_execute_state_iga_turn (to IgaWalk); the damage entry is da_en_iga_kuribo_initialize_state_die_fumi.
//! Start at alloc_icicle_actor (the constructor) and iga_kuribo_build_model_and_holders_80a7f930 (the model and its four animation holders); da_en_iga_kuribo_create_ice_actor builds the effect request.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl8042C1A4};
use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnIgaKuribo};
use crate::game::layouts::{DActorMultiState, DBaseActor};

/// `m3d::bmdl_c::removeAnm( nw4r::g3d::ScnMdlSimple::AnmObjType )`.
const BMDL_REMOVE_ANM: usize = 0x8016_8520;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = W128_DAT_80B2E2F8;
const STR_DAMAGE: usize = W128_STR_DAMAGE;
const STATE_KYORO: u32 = W128_STATE_80B733F8;
const STR_LOOK: usize = W128_STR_LOOK;
const STATE_SLEEP: u32 = W128_STATE_80B73438;
const F_2: usize = W128_DAT_80B2E304;
const STATE_IGA_TURN: u32 = W128_STATE_80B734F8;
const STATE_IGA_WALK: u32 = W128_STATE_80B734B8;
const STR_WALK: usize = W128_STR_WALK;
const F_3: usize = W128_DAT_80B2E328;
const STR_WAKE_UP: usize = W128_STR_WAKE_UP;
const F_6: usize = W128_DAT_80B2E2E8;
const F_NEG_0_275: usize = W128_DAT_80B2E32C;
const F_0_2: usize = 0x80B2_E2F8;
const F_NEG_0_5: usize = 0x80B2_E334;
const F_NEG_0_1875: usize = 0x80B2_E330;
const F_2_2: usize = 0x80B2_E304;
const STR_WALK_2: u32 = 0x80B4_D760;
const STATE_IGA_WALK_2: u32 = 0x80B7_34B8;
const F_0_003906: usize = W153_F32_80B2E320;
const F_1280: usize = W153_F32_80B2E324;
const STATE_KYORO_ST: u32 = W153_STATE_80B733B8;
const STR_KURIBO_IGA: u32 = 0x80B4_D754;
const STR_G3D_KURIBO_IGA_BRRES: u32 = 0x80B4_D73C;
const STR_WAKE_UP_2: u32 = 0x80B4_D768;
const F_8: usize = W128_DAT_80B2E2FC;
const F_1_8: usize = W128_DAT_80B2E30C;
const STR_WM_EN_ATITISMOKE: usize = W128_STR_WM_EN_ATITISMOKE;
const F_1_2: usize = W128_DAT_80B2E31C;
const F_2_9: usize = W128_DAT_80B2E318;
const F_1_25: usize = W128_DAT_80B2E310;
const F_1_5: usize = W128_DAT_80B2E314;
const STR_WM_EN_IGAFIREHIT: usize = W128_STR_WM_EN_IGAFIREHIT;
const F_10: usize = W131_DAT_80B2E300;


/// Damage entry: binds the damage clip on the body and walk holders, stops the actor's speed,
/// resets its tilt and releases its shared holder.
///
/// # Original
/// - Ghidra: `FUN_80a808d0` at `0x80A808D0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a808d0_FUN_80a808d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Runs the `damage` bind of [`iga_kuribo_bind_named_chr_clip_and_blend_80a80710`]/[`iga_kuribo_bind_vis_clip_and_commit_80a80780`], zeroes the three
/// velocity words `+0xE8..+0xF0`, releases the `+0x148` holder and clears the
/// tilt angle at `+0x102`.
///
/// # Safety
/// The clip holders and the `+0x148` holder must be live.
///
/// # Confidence
/// high - the two binds, the three zero stores and the release are literal.
pub unsafe fn da_en_iga_kuribo_initialize_state_die_fumi(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(rel(0x80A8_0710u32), || iga_kuribo_bind_named_chr_clip_and_blend_80a80710(ro_f32(F_0) as f64, actor, rel(STR_DAMAGE), 1));
    platform::in_frame(rel(0x80A8_0780u32), || iga_kuribo_bind_vis_clip_and_commit_80a80780(actor, rel(STR_DAMAGE), 1));

    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_0));
    body.speed().set_z(ro_f32(F_0));
    call1(D_CC_RELEASE, act.cc().addr);
    body.angle().set_y(0);
}

/// Base frame step of the Kyoro-St state: runs the three base updates and switches to the Kyoro
/// state when the swing angle clamp reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80a809f0` at `0x80A809F0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a809f0_FUN_80a809f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls `0x8006CDE0`, `0x800955F0` and `0x80096E60`, clamps `+0x100` against
/// `0` with mask `0x600`, and switches state through vtable slot `+0xD4`.
///
/// # Safety
/// The actor, its class vtable and the two clamp callees must be valid.
///
/// # Confidence
/// high - the three calls, the clamp and the guarded switch are literal.
pub unsafe fn da_en_iga_kuribo_execute_state_kyoro_st(actor: usize) {
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(D_EN_EN_BG_CHECK, actor as u32);

    if call3(S_LIB_CHASE_ANGLE, body.angle().addr, 0, 0x600) != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_KYORO),
        );
    }
}

/// Look entry: rebinds the look clips on the body, walk, wake and texture holders, then plays sound
/// 498 at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a80a60` at `0x80A80A60` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80a60_FUN_80a80a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Binds `look` into `+0x584`, `+0x5BC`, `+0x624` and `+0x5F4`, then plays
/// sound `0x1F2` at the `+0xAC` position.
///
/// # Safety
/// Every clip holder and the sound manager must be live.
///
/// # Confidence
/// high - the four binds and the sound request are literal.
pub unsafe fn da_en_iga_kuribo_initialize_state_kyoro(actor: usize) {
    let body = DBaseActor::at(actor);
    platform::in_frame(rel(0x80A8_0710u32), || iga_kuribo_bind_named_chr_clip_and_blend_80a80710(ro_f32(F_0) as f64, actor, rel(STR_LOOK), 1));
    platform::in_frame(rel(0x80A8_0780u32), || iga_kuribo_bind_vis_clip_and_commit_80a80780(actor, rel(STR_LOOK), 1));
    platform::in_frame(rel(0x80A8_0860u32), || iga_kuribo_bind_tex_pat_clip_and_blend_80a80860(actor, rel(STR_LOOK), 1));
    platform::in_frame(rel(0x80A8_07F0u32), || iga_kuribo_bind_mat_clr_clip_and_commit_80a807f0(actor, rel(STR_LOOK), 1));

    let mut point = GuestLocal::new([0u32; 4]);
    let sound = platform::read_u32(ENEMY_SOUND);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        0x1F2,
        point.as_ptr() as u32,
        0,
    );
}

/// Frame step of the Kyoro state: steps the four clip holders and the body model, updates the
/// actor, and when the walk holder reports it has stopped it plays sound 499 and switches to the
/// Sleep state.
///
/// # Original
/// - Ghidra: `FUN_80a80b10` at `0x80A80B10` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80b10_FUN_80a80b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls slot `+0x14` of `+0x5F4`, `+0x5BC` and `+0x624`, slot `+0x1C` of
/// `+0x544`, `0x80096E60`, and on a `0x80169020` hit plays sound `499` and
/// switches state through vtable slot `+0xD4`.
///
/// # Safety
/// Every holder's vtable, the class vtable and the sound manager must be live.
///
/// # Confidence
/// high - the four slot calls, the guard, the sound and the switch are literal.
pub unsafe fn da_en_iga_kuribo_execute_state_kyoro(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    let body = DBaseActor::at(actor);
    let holder = actor + 0x5F4;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let holder = iga.vis_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let holder = iga.tex_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let model = actor + 0x544;
    call1(vmethod(model, 0, 0x1C), model as u32);

    call1(D_EN_EN_BG_CHECK, actor as u32);
    if call1(FANM_IS_STOP, iga.walk_anm_addr()) != 0 {
        let mut point = GuestLocal::new([0u32; 4]);
        // 0x80A80B98: the sound object is loaded before the conversion.
        let manager = platform::read_u32(ENEMY_SOUND);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            manager,
            499,
            point.as_ptr() as u32,
            0,
        );
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_SLEEP),
        );
    }
}

/// Frame step of the first attack state: steps the holders and the body model, runs the base
/// updates, jumps with vertical speed 2.0 on button 1 when the input helper accepts it, and
/// switches to the IgaTurn state on button 4.
///
/// # Original
/// - Ghidra: `FUN_80a80c60` at `0x80A80C60` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80c60_FUN_80a80c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls slot `+0x14` of `+0x5BC`/`+0x624` and slot `+0x1C` of `+0x544`, the
/// three base updates, then on button bit `1` plus a `0x8006A200(1)` hit sets
/// `+0xEC = 2.0`; on bit `4` it switches to `0x80B734F8`.
///
/// # Safety
/// Every holder's vtable, the class vtable and the input helper must be live.
///
/// # Confidence
/// high - the slot calls, the two bit tests and the stores are literal. The
/// `stfd` pair at `0x80B2E304` also writes `5500.0` to `+0xF0`, which the body
/// keeps.
pub unsafe fn da_en_iga_kuribo_execute_state_iga_walk(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    let body = DBaseActor::at(actor);
    let holder = iga.vis_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let holder = iga.tex_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let model = actor + 0x544;
    call1(vmethod(model, 0, 0x1C), model as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    let buttons = call1(D_EN_EN_BG_CHECK, actor as u32);

    if buttons & 1 != 0 && call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 1) != 0 {
        body.speed().set_y(ro_f32(F_2));
    }
    if buttons & 4 != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_IGA_TURN),
        );
    }
}

/// Frame step of the second attack state: steps the holders and the body model, runs the base
/// updates, jumps on button 1, then turns the actor's second angle toward a side-dependent target
/// and switches to the IgaWalk state when the turn completes.
///
/// # Original
/// - Ghidra: `FUN_80a80d60` at `0x80A80D60` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80d60_FUN_80a80d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Re-binds `+0x5BC`/`+0x624`/`+0x544`, runs the three base updates, jumps on
/// button `1` plus a `0x8006A200(1)` hit, clamps `+0x102` toward the per-side
/// entry of `0x8042C1A4` with mask `0x200`, and switches to `0x80B734B8`.
///
/// # Safety
/// Every holder's vtable, the class vtable and the input helper must be live.
///
/// # Confidence
/// high - the side table index, the mask and the guarded switch are literal;
/// the `stfd` pair at `0x80B2E304` also writes `5500.0` to `+0xF0`.
pub unsafe fn da_en_iga_kuribo_execute_state_iga_turn(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let holder = iga.vis_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let holder = iga.tex_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let model = actor + 0x544;
    call1(vmethod(model, 0, 0x1C), model as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    let buttons = call1(D_EN_EN_BG_CHECK, actor as u32);

    if buttons & 1 != 0 && call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 1) != 0 {
        body.speed().set_y(ro_f32(F_2));
    }

    let side = act.facing() as usize;
    let angle = Tbl8042C1A4::at(DAT_8042C1A4).arr_0(side) as i16 as i32 as u32;
    if call3(S_LIB_CHASE_ANGLE, (actor + 0x102) as u32, angle, 0x200) != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_IGA_WALK),
        );
    }
}

/// Jump entry: binds the wakeUp and walk clips, sets the body rate to 3.0, starts the actor with
/// upward speed 6.0 and the gravity term, stores the side it faces from the side probe and raises
/// the two effects.
///
/// # Original
/// - Ghidra: `FUN_80a81050` at `0x80A81050` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81050_FUN_80a81050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Binds `walk`/`wakeUp`, blends `3.0` onto `+0x584`, writes the velocity
/// `{0.0, 6.0, 0.0}`, stores the side byte from `0x80096240`, sets `+0x114` to
/// `-0.275` and `+0x100` to `0xE000`, then calls [`iga_kuribo_set_164_to_170_clear_flag_200_play_sound_500_80a803f0`] and
/// [`iga_kuribo_spawn_igafirehit_effect_80a806b0`].
///
/// # Safety
/// The clip holders, the sound manager and the `0x80096240` probe must be
/// valid.
///
/// # Confidence
/// high - every call, store and constant is literal.
pub unsafe fn da_en_iga_kuribo_initialize_state_jump(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(rel(0x80A8_0710u32), || iga_kuribo_bind_named_chr_clip_and_blend_80a80710(ro_f32(F_0) as f64, actor, rel(STR_WALK), 0));
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_3) as f64,
        iga.walk_anm_addr(),
    );
    platform::in_frame(rel(0x80A8_07F0u32), || iga_kuribo_bind_mat_clr_clip_and_commit_80a807f0(actor, rel(STR_WAKE_UP), 1));
    platform::in_frame(rel(0x80A8_0860u32), || iga_kuribo_bind_tex_pat_clip_and_blend_80a80860(actor, rel(STR_WAKE_UP), 1));
    platform::in_frame(rel(0x80A8_0780u32), || iga_kuribo_bind_vis_clip_and_commit_80a80780(actor, rel(STR_WALK), 0));

    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_6));
    body.speed().set_z(ro_f32(F_0));

    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr);
    act.set_facing(side as u8);
    body.set_gravity(ro_f32(F_NEG_0_275));
    body.angle().set_x((0xE000 as u16) as i16);

    platform::in_frame(rel(0x80A8_03F0u32), || iga_kuribo_set_164_to_170_clear_flag_200_play_sound_500_80a803f0(actor));
    platform::in_frame(rel(0x80A8_06B0u32), || iga_kuribo_spawn_igafirehit_effect_80a806b0(actor));
}

// --- 131b.2 `0x80A81150` descent step that lands into `walk` ----------------

/// Jump step: steps the holders and the body model, applies the bounce and gravity to the vertical
/// speed, turns the actor toward its side's target while it falls, and on landing binds the walk
/// clip, re-keys the body model's holder and switches to the IgaWalk state.
///
/// # Original
/// - Ghidra: `FUN_80a81150` at `0x80A81150` (456 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81150_FUN_80a81150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the walker; `+0xEC` vertical speed, `+0x114` descent term,
///   `+0x274` class flag word, `+0x348` side byte, `+0x1EC` physics block,
///   `+0x5F4`/`+0x624`/`+0x5BC`/`+0x544`/`+0x584` holders.
///
/// # Side effects
/// Runs five sub-object methods, rewrites `+0x114`, `+0xEC`, `+0x100`,
/// `+0x102` and `+0x544`, and may dispatch state `0x80B734B8`.
///
/// # Safety
/// Every holder pointer and its vtable must be valid.
///
/// # Confidence
/// high - the mask, the squared-speed form `f * (-0.5 * f)`, the per-side turn
/// table and the landing block are all literal; the pre-helper `+0xEC` value is
/// kept exactly where the prologue saves `f31`.
pub unsafe fn da_en_iga_kuribo_execute_state_jump(this: usize) {
    let iga = DaEnIgaKuribo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed: `f31` is saved before the helpers overwrite `+0xEC`.
    let previous_speed = body.speed().y();

    for holder in [0x5F4usize, 0x624, 0x5BC] {
        call1(vmethod(this + holder, 0, 0x14), (this + holder) as u32);
    }
    let vtable = iga.body_mdl() as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x544) as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK, this as u32);
    platform::in_frame(rel(0x80A8_0470u32), || iga_kuribo_raise_atitismoke_via_holder_80a80470(this));

    let zero = ro_f32(F_0_2);
    let speed = body.speed().y();
    if speed > zero && (act.bc().unk_88() & 0x3C00_0000) != 0 {
        let scale = ro_f32(F_NEG_0_5) * speed;
        body.set_gravity(ro_f32(F_NEG_0_1875));
        body.speed().set_y(speed * scale);
    }
    if previous_speed > zero && body.speed().y() <= zero {
        body.set_gravity(ro_f32(F_NEG_0_1875));
    }
    if body.speed().y() < zero {
        let side = act.facing() as usize;
        call3(
            S_LIB_CHASE_ANGLE,
            (this + 0x102) as u32,
            read_i16(0x8042_C1A4 + side * 2) as i32 as u32,
            0x600,
        );
        call3(S_LIB_CHASE_ANGLE, body.angle().addr, 0, 0x200);
    }

    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0_2));
        call2_f64(BANM_SET_RATE, ro_f32(F_2_2) as f64, iga.walk_anm_addr());
        platform::in_frame(rel(0x80A8_0860u32), || iga_kuribo_bind_tex_pat_clip_and_blend_80a80860(this, rel(STR_WALK_2 as usize), 0));
        let vtable = iga.wake_anm() as usize;
        let handle = call1(platform::read_u32(vtable + 0xC) as usize, (this + 0x5F4) as u32);
        call2(BMDL_REMOVE_ANM, (this + 0x544) as u32, handle);
        call2(vmethod(this, 0x60, 0xD4), this as u32, rel(STATE_IGA_WALK_2));
    }
}

// --- 135b.5 `0x80A80F40` `daEnIgaKuribo_c` swing/heading step ----------------

/// Sleep step: advances the swing phase with a ramping amplitude, writes the resulting angle to the
/// actor, and counts the swing timer down, switching to the KyoroSt state when it runs out.
///
/// # Original
/// - Ghidra: `FUN_80a80f40` at `0x80A80F40` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80f40_FUN_80a80f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x658` amplitude, `+0x65A` phase, `+0x65C`
///   countdown, `+0x100` the written heading, `+0x60` the actor vtable.
///
/// # Side effects
/// Writes `+0x658`, `+0x65A`, `+0x65C`, `+0x100` and may switch state.
///
/// # Safety
/// `this` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - both ramp arms, the `qr3` widen (`GQR3 = 0x00050005`), the `fctiwz`
/// truncation and the `+0xD4` dispatch are literal; `0x8006CDE0` receives
/// `this` in `r3` in the raw stream even though Ghidra prints no argument.
pub unsafe fn da_en_iga_kuribo_execute_state_sleep(this: usize) {
    let iga = DaEnIgaKuribo::at(this);
    let body = DBaseActor::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK, this as u32);

    let phase = (iga.swing_phase() as u16) as i16;
    // observed: `addi r0,r3,0x4000`, `rlwinm 0,16,31`, `cmpli 0x7FFF`, and the
    // branch to the decay arm only when the result is above `0x7FFF`.
    if phase.wrapping_add(0x4000) as u16 <= 0x7FFF {
        let raised = ((iga.swing_amp() as u16) as i16).wrapping_add(16);
        iga.set_swing_amp((raised as u16) as i16);
        // observed: `extsh` of the stored halfword, then `cmpwi 0x300`.
        if raised as i32 > 0x300 {
            iga.set_swing_amp(0x300 as i16);
        }
    } else {
        let lowered = ((iga.swing_amp() as u16) as i16).wrapping_sub(16);
        iga.set_swing_amp((lowered as u16) as i16);
        if (lowered as i32) < 0xD0 {
            iga.set_swing_amp(0xD0 as i16);
        }
    }

    let phase = ((iga.swing_phase() as u16) as i16)
        .wrapping_add((iga.swing_amp() as u16) as i16);
    iga.set_swing_phase((phase as u16) as i16);

    // observed: `sth r0,8(r1)` then `psq_l f1,0(r1+8),3,1`: with
    // `GQR3 = 0x00050005` this is exactly `(f32)(u16)phase`.
    let turns = (phase as u16) as f32 * ro_f32(F_0_003906);
    let sine = w147_sin16(turns);
    let amplitude = ro_f32(F_1280) * sine;
    body.angle().set_x(((amplitude as i32) as u16) as i16);

    // observed: `addic.` on the counter, the store, then the dispatch.
    let next = ((iga.swing_timer() as u32) as i32).wrapping_sub(1);
    iga.set_swing_timer((next as u32) as i32);
    if next < 1 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let switch_state = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
        call2(switch_state, this as u32, rel(STATE_KYORO_ST));
    }
}

// --- 136b.4 `0x80A80E50` `daEnIgaKuribo_c` `Kyoro` state entry ---------------

/// Sleep entry: binds the walk and look clips, clears the velocity, seeds the swing phase,
/// amplitude and first angle, and draws a random timer of 300 to 389 frames.
///
/// # Original
/// - Ghidra: `FUN_80a80e50` at `0x80A80E50` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80e50_FUN_80a80e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnIgaKuribo_c` actor; `+0x540`/`+0x544` the model bank,
///   `+0x584`/`+0x5BC` the two clip holders, `+0x100` the swing angle.
///
/// # Side effects
/// Binds two clips, clears three velocities, writes `+0x658`, `+0x65A`,
/// `+0x100` and `+0x65C`, and consumes one random draw.
///
/// # Safety
/// The model bank and both clip holders must be constructed.
///
/// # Confidence
/// high - every store, both clip names, the `qr3` reduction
/// `(f32)(u16)0xC000 / 256` and the `rand + 300` timer are literal;
/// `0x800B2EE0` is used as value-returning exactly as the rest of this module
/// already does.
pub unsafe fn da_en_iga_kuribo_initialize_state_sleep(this: usize) {
    let iga = DaEnIgaKuribo::at(this);
    let body = DBaseActor::at(this);
    platform::in_frame(rel(0x80A8_0710u32), || iga_kuribo_bind_named_chr_clip_and_blend_80a80710(0.0, this, rel(STR_WALK), 0));
    platform::in_frame(rel(0x80A8_0780u32), || iga_kuribo_bind_vis_clip_and_commit_80a80780(this, rel(STR_LOOK), 1));
    call2_f64(FANM_SET_FRAME, 0.0, iga.vis_anm_addr());

    let zero = ro_f32(F_0);
    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);

    iga.set_swing_amp(0x00D0 as i16);
    iga.set_swing_phase(0xC000u16 as i16);

    // observed: `sth r0,8(r1)` + `psq_l f1,0(r4),3,1` with `GQR3 = 0x00050005`
    // is the unsigned 16-bit widen, then `fmuls` by the `1/256` at `0x80B2E320`.
    let turns = 0xC000u16 as f32 * ro_f32(F_0_003906);
    let sine = w141_sin16(turns);
    body.angle().set_x(((ro_f32(F_1280) * sine) as i32 as u16) as i16);

    iga.set_swing_timer((call1(D_GAME_COM_RND_INT, 90).wrapping_add(300)) as i32);
}


/// Allocates and constructs one actor object of this class (0x798 bytes): base constructor, heap,
/// body model, the animation holders and the smoke effect holder.
///
/// # Original
/// - Ghidra: `FUN_80a7f6f0` at `0x80A7F6F0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f6f0_FUN_80a7f6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnIcicle_c` state table.
pub unsafe fn alloc_icicle_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x798) as usize;
    let iga = DaEnIgaKuribo::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(0x80B4_D7A8));
        call1(D_HEAP_ALLOCATOR_CT, iga.heap_addr());
        platform::write_u32(iga.res_file_addr() as usize, 0);
        call1(MDL_CT, (actor + 0x544) as u32);
        call1(FANM_CT, iga.walk_anm_addr());
        platform::write_u32(iga.walk_anm_addr() as usize, rel(0x80B3_30E0));
        call1(FANM_CT, iga.vis_anm_addr());
        platform::write_u32(iga.vis_anm_addr() as usize, rel(0x80B3_54B8));
        iga.set_wake_anm(0x8032_95D8);
        iga.set_unk_5f8(0);
        iga.set_unk_5fc(0);
        call1(M_ALLOCATOR_CT, (actor + 0x600) as u32);
        iga.set_wake_anm(0x8032_9518);
        iga.set_unk_61c(0);
        iga.set_texpat_clip(0);
        platform::write_u32(iga.tex_anm_addr() as usize, 0x8032_95D8);
        platform::write_u32(actor + 0x628, 0);
        platform::write_u32(actor + 0x62C, 0);
        call1(M_ALLOCATOR_CT, (actor + 0x630) as u32);
        platform::write_u32(iga.tex_anm_addr() as usize, 0x8032_9548);
        iga.set_unk_64c(0);
        iga.set_owner_probe_on(1);
        call1(EFFECT_CT, iga.smoke_fx_addr());
        platform::write_u32(iga.smoke_fx_addr() as usize, 0x8032_9958);
        iga.set_unk_780(0);
        iga.set_unk_784(0);
        iga.set_unk_788(0);
        iga.set_unk_789(0);
        iga.set_unk_78c(0);
        iga.set_unk_790(0);
    }
    actor
}

/// Builds the kuribo_iga model from its resource archive and binds its four animation holders to
/// the body and clip resources.
///
/// # Original
/// - Ghidra: `FUN_80a7f930` at `0x80A7F930` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f930_FUN_80a7f930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose model block starts at `+0x524`.
///
/// # Side effects
/// Allocates a model, four animation holders and one extra clip pointer;
/// writes `+0x540`, `+0x544`, `+0x584`, `+0x5BC`, `+0x5F4`, `+0x620`, `+0x624`.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - the two asset strings and every holder store are explicit.
pub unsafe fn iga_kuribo_build_model_and_holders_80a7f930(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        iga.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        // "kuribo_iga"
        rel(STR_KURIBO_IGA),
        // "g3d/kuribo_iga.brres"
        rel(STR_G3D_KURIBO_IGA_BRRES),
    );
    platform::write_u32(iga.res_file_addr() as usize, model);

    let body = call2(
        RES_FILE_GET_RES_MDL,
        iga.res_file_addr(),
        // "kuribo_iga"
        rel(STR_KURIBO_IGA),
    );
    let mut body_slot = GuestLocal::new([body, 0, 0, 0]);
    call6(
        MDL_CREATE,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        iga.heap_addr(),
        0x17B,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (actor + 0x544) as u32);

    // "walk"
    let walk = call2(RES_FILE_GET_RES_ANM_CHR, iga.res_file_addr(), rel(STR_WALK_2));
    let mut body_ref = GuestLocal::new([body]);
    let mut walk_slot = GuestLocal::new([walk]);
    call5(
        ANM_CHR_CREATE,
        iga.walk_anm_addr(),
        body_ref.as_mut_ptr() as u32,
        walk_slot.as_mut_ptr() as u32,
        iga.heap_addr(),
        0,
    );

    // "walk"
    let second = call2(RES_FILE_GET_RES_ANM_TEX_PAT, iga.res_file_addr(), rel(STR_WALK_2));
    iga.set_texpat_clip(second);
    let mut body_ref = GuestLocal::new([body]);
    let mut second_slot = GuestLocal::new([second]);
    call6(
        ANM_TEX_PAT_CREATE,
        iga.tex_anm_addr(),
        body_ref.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        iga.heap_addr(),
        0,
        1,
    );

    // "wakeUp"
    let wake = call2(RES_FILE_GET_RES_ANM_CLR, iga.res_file_addr(), rel(STR_WAKE_UP_2));
    let mut body_ref = GuestLocal::new([body]);
    let mut wake_slot = GuestLocal::new([wake]);
    call6(
        ANM_MAT_CLR_CREATE,
        (actor + 0x5F4) as u32,
        body_ref.as_mut_ptr() as u32,
        wake_slot.as_mut_ptr() as u32,
        iga.heap_addr(),
        0,
        1,
    );

    // "walk"
    let fourth = call2(RES_FILE_GET_RES_ANM_VIS, iga.res_file_addr(), rel(STR_WALK_2));
    let mut body_ref = GuestLocal::new([body]);
    let mut fourth_slot = GuestLocal::new([fourth]);
    call5(
        ANM_VIS_CREATE,
        iga.vis_anm_addr(),
        body_ref.as_mut_ptr() as u32,
        fourth_slot.as_mut_ptr() as u32,
        iga.heap_addr(),
        0,
    );

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, iga.heap_addr());
}

/// Copies the translation of the body model's first matrix node into the effect position.
///
/// # Original
/// - Ghidra: `FUN_80a7fce0` at `0x80A7FCE0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7fce0_FUN_80a7fce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the holder at `+0x544`.
///
/// # Side effects
/// Writes three floats at `+0x660`.
///
/// # Safety
/// The holder must be valid and the matrix index 0 must exist.
///
/// # Confidence
/// high - the matrix read, the extraction offsets and the destination are
/// explicit.
pub unsafe fn iga_kuribo_copy_node0_translation_80a7fce0(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    let mut matrix = GuestLocal::new([0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (actor + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        iga.effect_pos().addr,
    );
}

/// Dispose callback of the state descriptor: runs the engine destructor on a non-null object and
/// frees it when asked; returns the pointer unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a819e0` at `0x80A819E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a819e0_FUN_80a819e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object to dispose; may be null.
/// * `mode` - positive when the storage must also be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the engine destructor and, for `mode > 0`, frees the object.
///
/// # Safety
/// `this` must be null or a live object of the class.
///
/// # Confidence
/// high - the null guard, both calls and the returned pointer are literal.
pub unsafe fn s_f_state_id_da_en_iga_kuribo_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Second dispose callback of the state descriptor: same behaviour as s_f_state_id_da_en_iga_kuribo_destruct.
///
/// # Original
/// - Ghidra: `FUN_80a81a40` at `0x80A81A40` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81a40_FUN_80a81a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object to dispose; may be null.
/// * `mode` - positive when the storage must also be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same as [`s_f_state_id_da_en_iga_kuribo_destruct`].
///
/// # Safety
/// `this` must be null or a live object of the class.
///
/// # Confidence
/// high - the body is the same guard and two calls as the sibling.
pub unsafe fn s_f_state_virtual_id_da_en_iga_kuribo_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Returns the address of the shared death-state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a81aa0` at `0x80A81AA0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81aa0_FUN_80a81aa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The state descriptor address `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single returned constant is literal.
pub unsafe fn return_data_80357bb4_80a81aa0() -> u32 {
    0x8035_7BB4
}

/// Walks up to five owner links, returning the owner whose child answers the probe, and recurses
/// from the fifth link when none does.
///
/// # Original
/// - Ghidra: `FUN_80a81b90` at `0x80A81B90` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81b90_FUN_80a81b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object whose `+0x30` chain is walked.
///
/// # Returns
/// The owner whose child accepted the probe, or the result of the recursive
/// call once the five inline levels are exhausted.
///
/// # Side effects
/// Calls the `+0x0C` slot of up to five objects per level.
///
/// # Safety
/// Every object on the chain must be live and expose a vtable at `+0x00`.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are literal.
pub unsafe fn iga_kuribo_find_chain_node_before_vslot_0c_hit_80a81b90(this: usize) -> usize {
    let mut owner = this;
    let mut level = 0;
    while level < 5 {
        let child = platform::read_u32(owner + 0x30) as usize;
        if invoke_slot(child, 0x0C) != 0 {
            return owner;
        }
        owner = platform::read_u32(owner + 0x30) as usize;
        level += 1;
    }
    platform::in_frame(rel(0x80A8_1B90u32), || iga_kuribo_find_chain_node_before_vslot_0c_hit_80a81b90(owner))
}

/// Name predicate: compares the part of an object's name after its last colon with the candidate
/// name's part after its last colon, and returns true when they are equal.
///
/// # Original
/// - Ghidra: `FUN_80a81c70` at `0x80A81C70` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81c70_FUN_80a81c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object exposing the name through vtable `+0x20`.
/// * `name` - the candidate name, with or without a `:` prefix.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// Calls the name slot and the two string helpers; no writes.
///
/// # Safety
/// `name` must be a NUL-terminated string and the object live.
///
/// # Confidence
/// high - both helpers are already named in this file and the slot is literal.
pub unsafe fn s_f_state_id_da_en_iga_kuribo_is_same_name(this: usize, name: u32) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name, 0x3A);
    if colon != 0 {
        suffix = colon + 1;
    }
    let own = invoke_slot(this, 0x20);
    let own_colon = call2(STRRCHR, own, 0x3A);
    call2(STRCMP, own_colon + 1, suffix) == 0
}

/// Forwarder: calls the interface method at offset 0x18 of the first object's embedded descriptor
/// with the second value and the first value as arguments.
///
/// # Original
/// - Ghidra: `FUN_80a81d30` at `0x80A81D30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81d30_FUN_80a81d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the C export drops `r12`; `interface_call` supplies it from the
/// binary's `addi r12` offset, so only the target's role is uncertain.
pub unsafe fn s_f_state_id_da_en_iga_kuribo_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwarder: calls the interface method at offset 0x24 of the first object's embedded descriptor
/// with the same argument order as s_f_state_id_da_en_iga_kuribo_execute_state.
///
/// # Original
/// - Ghidra: `FUN_80a81d60` at `0x80A81D60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81d60_FUN_80a81d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_iga_kuribo_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_iga_kuribo_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Resets the effect radius words to 0.0 and 8.0, sets the mode byte to 2, clears one flag bit in
/// the actor's flag word, and plays sound 500 at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a803f0` at `0x80A803F0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a803f0_FUN_80a803f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Writes `+0x164 = 0.0` and `+0x168..+0x170 = 8.0`, sets the byte at `+0x36D`
/// to `2`, clears bit `0x200` of `+0x120`, then plays sound `500` at the
/// `+0xAC` position through the manager at `0x80429D5C`.
///
/// # Safety
/// `actor` must be a live actor and the sound manager a valid handle.
///
/// # Confidence
/// high - the mask, the byte store, the four values and the sound request are
/// all literal. The four value stores are `stfd` pairs in the raw code; the
/// last pair also lands on `+0x174` with the untouched constant word `10.0`
/// (`0x80B2E300`), which the body keeps as a comment because the export names
/// only the quad `+0x164..+0x170`.
pub unsafe fn iga_kuribo_set_164_to_170_clear_flag_200_play_sound_500_80a803f0(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    write_f32(actor + 0x164, ro_f32(F_0));
    write_f32(actor + 0x168, ro_f32(F_8));
    write_f32(actor + 0x16C, ro_f32(F_8));
    write_f32(actor + 0x170, ro_f32(F_8));
    act.set_unk_36d(2);
    body.set_flags_120(body.flags_120() & 0xFFFF_FDFF);

    let mut point = GuestLocal::new([0u32; 4]);
    // 0x80A80440: the sound object is loaded before the conversion.
    let manager = platform::read_u32(ENEMY_SOUND);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        manager,
        500,
        point.as_ptr() as u32,
        0,
    );
}

/// Raises the Wm_en_atitismoke effect through the effect holder, placing it at the effect position
/// with scale 5500.0.
///
/// # Original
/// - Ghidra: `FUN_80a80470` at `0x80A80470` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80470_FUN_80a80470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Invokes slot `+0xA0` of the holder at `+0x66C` with the effect name and a
/// four-word record: `{+0x660, +0x664, 5500.0, 1.8}`.
///
/// # Safety
/// The holder at `+0x66C` and its vtable must be valid.
///
/// # Confidence
/// high - the vtable slot, the name and the record words are literal. The
/// fourth word comes from the `lfd` pair at `0x80B2E308`; the export prints the
/// first three only.
pub unsafe fn iga_kuribo_raise_atitismoke_via_holder_80a80470(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    let mut point = GuestLocal::new([0u32; 4]);
    point[0] = iga.effect_pos().x().to_bits();
    point[1] = iga.effect_pos().y().to_bits();
    point[2] = platform::read_u32(rel(W128_DAT_80B2E308));
    point[3] = ro_u32(F_1_8);

    let holder = iga.smoke_fx_addr() as usize;
    call6(
        vmethod(holder, 0, 0xA0),
        holder as u32,
        rel(STR_WM_EN_ATITISMOKE) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

/// Builds the 15-word effect request from the actor position and a scale pair, picking the scale
/// from the owner's state test when the owner flag is set, then submits it to the actor's effect
/// pool and starts its 60-frame callback.
///
/// # Original
/// - Ghidra: `FUN_80a804d0` at `0x80A804D0` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a804d0_FUN_80a804d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Returns
/// The result of the `0x800B8700` pool submit.
///
/// # Side effects
/// Reads the owner probe at `+0x394` (slot `+0x28`, then slot `+0x14` with the
/// `0x80B733F8` state) when `+0x650` is set, then submits the record and
/// starts the `0x3C`-frame `0x80A0B5A0` callback.
///
/// # Safety
/// The owner probe object and its vtable must be live; the `+0x484` pool must
/// accept a fifteen-word record.
///
/// # Confidence
/// medium - the record layout and the two constant branches are literal; the
/// receiver of the `+0x28` probe slot is not printed by the export and the
/// probe's own fields are unknown.
pub unsafe fn da_en_iga_kuribo_create_ice_actor(actor: usize) -> u32 {
    let iga = DaEnIgaKuribo::at(actor);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    let (x, y, z, scale_a, scale_b) = if iga.owner_probe_on() == 0 {
        (
            body.pos().x().to_bits(),
            body.pos().y() - ro_f32(F_2),
            body.pos().z().to_bits(),
            ro_f32(F_1_2),
            ro_f32(F_1_2),
        )
    } else {
        let owner = multi.state_mgr_addr() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0x28 slot returns the probe object; the +0x14 slot is
        // then asked about the 0x80B733F8 state, exactly as the sibling
        // `0x80A7FB50` does.
        let probe = call1(platform::read_u32(vtable + 0x28) as usize, owner as u32) as usize;
        let hit = call2(
            vmethod(probe, 0, 0x14),
            probe as u32,
            rel(STATE_KYORO),
        );
        (
            body.pos().x().to_bits(),
            body.pos().y() - ro_f32(F_2_9),
            body.pos().z().to_bits(),
            ro_f32(F_1_8),
            if hit != 0 {
                ro_f32(F_1_25)
            } else {
                ro_f32(F_1_5)
            },
        )
    };

    let mut block = GuestLocal::new([0u32; 15]);
    block[0] = 0;
    block[1] = x;
    block[2] = y.to_bits();
    block[3] = z;
    block[4] = scale_a.to_bits();
    block[5] = scale_b.to_bits();
    block[6] = scale_a.to_bits();

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        (actor + 0x484) as u32,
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

/// Raises the Wm_en_igafirehit effect at the effect position with the third word 5500.0.
///
/// # Original
/// - Ghidra: `FUN_80a806b0` at `0x80A806B0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a806b0_FUN_80a806b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls the named effect spawner `0x8016C890(name, 0, record, 0, 0)` with the
/// four-word record `{+0x660, +0x664, 5500.0, 1.8}`.
///
/// # Safety
/// The effect spawner must be callable with a stack record.
///
/// # Confidence
/// high - the name, the call shape and the record words are literal.
pub unsafe fn iga_kuribo_spawn_igafirehit_effect_80a806b0(actor: usize) {
    let iga = DaEnIgaKuribo::at(actor);
    let mut point = GuestLocal::new([0u32; 4]);
    point[0] = iga.effect_pos().x().to_bits();
    point[1] = iga.effect_pos().y().to_bits();
    point[2] = platform::read_u32(rel(W128_DAT_80B2E308));
    point[3] = ro_u32(F_1_8);

    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_IGAFIREHIT) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

/// Binds the named body clip into the walk holder, blends it onto the body model with the given
/// blend time, and attaches the walk holder.
///
/// # Original
/// - Ghidra: `FUN_80a80710` at `0x80A80710` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80710_FUN_80a80710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `blend`: the `f64` blend time, passed in `f1` by every caller.
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`).
/// - `flag`: forwarded as the fourth argument of `0x801651F0`.
///
/// # Side effects
/// Looks up the clip on the model holder `+0x540`, attaches it to `+0x584`
/// through the model record `+0x544`, then applies the blend with
/// `0x80169F80`.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the raw `lwz`/`fmr` sequence shows `r3` is the actor, `r4` the name
/// and `r5` the flag; all three calls are literal.
pub unsafe fn iga_kuribo_bind_named_chr_clip_and_blend_80a80710(blend: f64, actor: usize, name: usize, flag: u32) {
    let iga = DaEnIgaKuribo::at(actor);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, iga.res_file_addr(), name as u32);
    let mut clip_ref = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        iga.walk_anm_addr(),
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        blend,
        (actor + 0x544) as u32,
        iga.walk_anm_addr(),
    );
}

/// Binds the named visibility clip into the vis holder and commits it to the body model.
///
/// # Original
/// - Ghidra: `FUN_80a80780` at `0x80A80780` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80780_FUN_80a80780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`), forwarded in `r4` to `0x8023A120`.
/// - `flag`: fourth argument of `0x80167D60`.
///
/// # Side effects
/// Attaches the clip to `+0x5BC`, then calls slot `+0x18` of the `+0x544`
/// model record with that holder.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the three calls and the two arguments are literal.
pub unsafe fn iga_kuribo_bind_vis_clip_and_commit_80a80780(actor: usize, name: usize, flag: u32) {
    let iga = DaEnIgaKuribo::at(actor);
    let clip = call2(RES_FILE_GET_RES_ANM_VIS, iga.res_file_addr(), name as u32);
    let mut clip_ref = GuestLocal::new([clip]);
    call4(
        ANM_VIS_SET_ANM,
        iga.vis_anm_addr(),
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        flag,
    );

    let model = actor + 0x544;
    call2(
        vmethod(model, 0, 0x18),
        model as u32,
        iga.vis_anm_addr(),
    );
}

/// Binds the named material colour clip into the wake holder and commits it to the body model.
///
/// # Original
/// - Ghidra: `FUN_80a807f0` at `0x80A807F0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a807f0_FUN_80a807f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`), forwarded in `r4` to `0x8023A190`.
/// - `flag`: fifth argument of `0x80165FD0`.
///
/// # Side effects
/// Attaches the clip to `+0x5F4` with a zero fourth argument, then calls slot
/// `+0x18` of the `+0x544` model record with that holder.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the five-argument attach, the zero and the slot call are literal.
pub unsafe fn iga_kuribo_bind_mat_clr_clip_and_commit_80a807f0(actor: usize, name: usize, flag: u32) {
    let iga = DaEnIgaKuribo::at(actor);
    let clip = call2(RES_FILE_GET_RES_ANM_CLR, iga.res_file_addr(), name as u32);
    let mut clip_ref = GuestLocal::new([clip]);
    call5(
        ANM_MAT_CLR_SET_ANM,
        (actor + 0x5F4) as u32,
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        0,
        flag,
    );

    let model = actor + 0x544;
    call2(
        vmethod(model, 0, 0x18),
        model as u32,
        (actor + 0x5F4) as u32,
    );
}

/// Binds the named texture pattern clip into the texture holder, stores its handle, and applies the
/// zero blend to the body model.
///
/// # Original
/// - Ghidra: `FUN_80a80860` at `0x80A80860` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80860_FUN_80a80860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`).
/// - `flag`: fifth argument of `0x80166BD0`.
///
/// # Side effects
/// Stores the clip word at `+0x620`, attaches it to `+0x624`, then blends it
/// onto `+0x544` with the `f64 0.0` read at `0x80B2E2F8`.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the store, the attach and the blend are literal.
pub unsafe fn iga_kuribo_bind_tex_pat_clip_and_blend_80a80860(actor: usize, name: usize, flag: u32) {
    let iga = DaEnIgaKuribo::at(actor);
    let clip = call2(RES_FILE_GET_RES_ANM_TEX_PAT, iga.res_file_addr(), name as u32);
    iga.set_texpat_clip(clip);
    let mut clip_ref = GuestLocal::new([clip]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        iga.tex_anm_addr(),
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        0,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        (actor + 0x544) as u32,
        iga.tex_anm_addr(),
    );
}

/// Rebuilds the model matrix from the actor's position and three angles, with a scale chosen by a
/// state test, and copies it into the body model together with its offset.
///
/// # Original
/// - Ghidra: `FUN_80a7fb50` at `0x80A7FB50` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7fb50_FUN_80a7fb50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the icicle; `+0xAC..+0xB4` is the position, `+0x100..+0x104` the
///   three angles, `+0x394` the kind-test owner, `+0x7C` the scratch matrix,
///   `+0x544` the render holder and `+0xDC` the offset vector.
///
/// # Side effects
/// Rebuilds `+0x7C` from the Euler-to-vector result, applies yaw, a
/// `(0, +scale, 0)` translate, pitch, a `(0, -scale, 0)` translate and roll, in
/// that order, then copies the matrix into `+0x544` with its offset.
///
/// # Safety
/// The actor, its `+0x394` owner object and the render holder must be live.
///
/// # Confidence
/// medium - the instruction stream is literal; the two scale values are chosen
/// by a `vt[0x28]`/`vt[0x14]` kind test whose token is only passed through.
pub unsafe fn iga_kuribo_update_model_matrix_about_y_pivot_by_sleep_state_80a7fb50(this: usize) {
    let multi = DActorMultiState::at(this);
    let body = DBaseActor::at(this);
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
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    let mut scale = ro_f32(F_10);
    let owner = call1(
        vmethod(multi.state_mgr_addr() as usize, 0, 0x28),
        multi.state_mgr_addr(),
    ) as usize;
    let kind = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        rel(STATE_SLEEP),
    );
    if kind != 0 {
        scale = ro_f32(F_2);
    }

    call4_f64_f64_f64(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        body.matrix_addr(),
    );

    // observed: yaw comes from the middle angle, pitch from the first and roll
    // from the third.
    w130_rotate(body.matrix_addr() as usize, M_MTX_YROT_M, angles[1]);

    let mut scale_up = GuestLocal::new([0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        scale as f64,
        ro_f32(F_0) as f64,
        scale_up.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scale_up.as_ptr() as u32,
        body.matrix_addr(),
    );

    w130_rotate(body.matrix_addr() as usize, M_MTX_XROT_M, angles[0]);

    let mut scale_down = GuestLocal::new([0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        ro_f32(F_0) as f64,
        -scale as f64,
        ro_f32(F_0) as f64,
        scale_down.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scale_down.as_ptr() as u32,
        body.matrix_addr(),
    );

    w130_rotate(body.matrix_addr() as usize, M_MTX_ZROT_M, angles[2]);

    call2(SCN_LEAF_SET_LOCAL_MTX, (this + 0x544) as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, (this + 0x544) as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, (this + 0x544) as u32, 0);
}

/// State `IgaWalk`, entry: sets the walk speed `+0xE8` for the side in `+0x348`,
/// the fall speed and gravity `+0xEC..+0xFC`, and clears `+0x100`.
///
/// # Original
/// - Address: `0x80A80BF0` (`d_enemiesNP`), 96 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_iga_kuribo_initialize_state_iga_walk(this: usize) {
    let speed = crate::platform::read_f32(crate::platform::rel(0x80B2_E2E4));
    let fall = crate::platform::read_f32(crate::platform::rel(0x80B2_E2F8));
    let gravity = crate::platform::read_f32(crate::platform::rel(0x80B2_E2F4));
    let speeds = [speed, -speed];
    let side = crate::platform::read_u8(this + 0x348) as usize;
    crate::platform::write_u16(this + 0x100, 0);
    crate::platform::write_f32(this + 0xE8, speeds[side]);
    crate::platform::write_f32(this + 0xEC, fall);
    crate::platform::write_f32(this + 0xF0, fall);
    crate::platform::write_f32(this + 0xF4, fall);
    crate::platform::write_f32(this + 0xF8, gravity);
    crate::platform::write_f32(this + 0xFC, fall);
}
