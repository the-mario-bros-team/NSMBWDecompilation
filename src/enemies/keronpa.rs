//! Unit keronpa: class daEnKeronpa_c (src/enemies/keronpa.rs), a keronpa plant actor of 0xA58 bytes derived from dEn_c.
//! The actor owns a model with a body holder, an animation holder and two material/texture holders, plus a 64-entry position trail and a 32-entry sample buffer.
//! It spawns up to four child light objects (Wm_en_keronpalight) and aims them along its heading toward a nearby target.
//! States: Move, AttackSt, AttackMd, AttackMdBoyon, Attack, Explode (registered in register_keronpa_states), and three death states DieFumi, DieFall, DieBigFall.
//! Start with da_en_keronpa_c_class_init (allocation) and da_en_keronpa_da_en_keronpa_c (constructor), then the Move state functions da_en_keronpa_initialize_state_move and da_en_keronpa_execute_state_move.
//! Other state functions: da_en_keronpa_initialize_state_attack_st to da_en_keronpa_execute_state_attack (attack states), da_en_keronpa_execute_state_explode (Explode); da_en_keronpa_execute and da_en_keronpa_draw_80aa44a0 are the per-frame execute and draw.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DaEnKeronpa, FBase, KeronpaChild};

/// `sLib::addCalc( float*, float, float, float, float )`.
const S_LIB_ADD_CALC: usize = 0x8015_F140;
/// `m3d::banm_c::getFrame( void ) const`.
const BANM_GET_FRAME: usize = 0x8016_8080;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_16: usize = 0x80B2_F54C;
const F_1_25: usize = 0x80B2_F538;
const F_32: usize = 0x80B2_F558;
const F_0: usize = 0x80B2_F52C;
const STR_PINCH: u32 = 0x80B5_3380;
const F_16_2: usize = 0x80B2_F4D0;
const F_1: usize = 0x80B2_F4CC;
const STR_WM_EN_KERONPALIGHT: u32 = 0x80B5_3398;
const STATE_EXPLODE: u32 = 0x80B7_4B10;
const STATE_ATTACK_ST: u32 = 0x80B7_4A10;
const STATE_ATTACK_MD: u32 = 0x80B7_4A50;
const STATE_ATTACK: u32 = 0x80B7_4AD0;
const STATE_ATTACK_MD_BOYON: u32 = 0x80B7_4A90;
const F_12: usize = 0x80B2_F55C;
const STATE_MOVE: u32 = 0x80B7_49D0;
const STR_WM_EN_EXPLOSION: u32 = 0x80B5_33B0;
const F_36: usize = 0x80B2_F578;
const F_18: usize = 0x80B2_F57C;
const STR_DA_EN_KERONPA_C_STATE_ID_MOVE: u32 = 0x80B5_379C;
const STR_DA_EN_KERONPA_C_STATE_ID_ATTACK_ST: u32 = 0x80B5_37B8;
const STR_DA_EN_KERONPA_C_STATE_ID_ATTACK_MD: u32 = 0x80B5_37D8;
const STR_DA_EN_KERONPA_C_STATE_ID_ATTACK_MD_BOYON: u32 = 0x80B5_37F8;
const STR_DA_EN_KERONPA_C_STATE_ID_ATTACK: u32 = 0x80B5_3820;
const STR_DA_EN_KERONPA_C_STATE_ID_EXPLODE: u32 = 0x80B5_3840;
const STR_DA_EN_KERONPA_C_STATE_ID_DIE_FUMI: u32 = 0x80B5_3860;
const STR_DA_EN_KERONPA_C_STATE_ID_DIE_FALL: u32 = 0x80B5_3880;
const STR_DA_EN_KERONPA_C_STATE_ID_DIE_BIG_FALL: u32 = 0x80B5_38A0;
const STR_KERONPA: u32 = 0x80B5_3378;
const STR_G3D_KERONPA_BRRES: u32 = 0x80B5_3360;
const F_1_2: usize = 0x80B2_F530;
const F_0_003906: usize = W143_F32_80B2F534;
const F_4: usize = W144_F32_80B2F554;
const F_32_2: usize = W144_F32_80B2F558;
const F_16_3: usize = W152_F32_80B2F54C;


/// Constructor of the keronpa actor: sets its class vtable, builds the render heap, the model, the
/// body and animation holders, the material and texture holders, the trail and sample arrays and
/// the child list, and clears the counters and child ids.
///
/// # Original
/// - Ghidra: `FUN_80aa49a0` at `0x80AA49A0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa49a0_FUN_80aa49a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: freshly allocated `0xA58`-byte block.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Installs two vtables and three holder sub-objects; allocates the two trail
/// arrays and the child list header.
///
/// # Safety
/// `actor` must point at `0xA58` writable bytes and the holder constructors
/// must accept a fresh block.
///
/// # Confidence
/// high - the size, the vtable words and the two array descriptors are all
/// literal; the class name comes from `register_keronpa_states`.
pub unsafe fn da_en_keronpa_da_en_keronpa_c(actor: usize) -> usize {
    let keronpa = DaEnKeronpa::at(actor);
    call1(D_EN_CT, actor as u32);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, rel(0x80B5_33C0));
    call1(D_HEAP_ALLOCATOR_CT, keronpa.render_heap_addr());
    keronpa.set_model(0);
    call1(MDL_CT, keronpa.body_addr());
    call1(FANM_CT, keronpa.anim_addr());
    platform::write_u32(keronpa.anim_addr() as usize, rel(0x80B3_30E0));
    platform::write_u32(keronpa.tex_pat_addr() as usize, 0x8032_95D8);
    keronpa.set_unk_5c0(0);
    keronpa.set_unk_5c4(0);
    call1(M_ALLOCATOR_CT, keronpa.unk_5c8_addr());
    keronpa.set_unk_5e4(0);
    platform::write_u32(keronpa.tex_pat_addr() as usize, 0x8032_9548);
    platform::write_u32(keronpa.mat_clr_addr() as usize, 0x8032_95D8);
    platform::write_u32(actor + 0x5EC, 0);
    platform::write_u32(actor + 0x5F0, 0);
    call1(M_ALLOCATOR_CT, (actor + 0x5F4) as u32);
    platform::write_u32(keronpa.mat_clr_addr() as usize, 0x8032_9518);
    keronpa.set_unk_610(0);
    call5(
        CONSTRUCT_ARRAY,
        keronpa.trail_addr(),
        rel(0x80A2_FC30),
        rel(0x80A0_0240),
        8,
        0x40,
    );
    call5(
        CONSTRUCT_ARRAY,
        keronpa.samples_addr(),
        rel(0x80A2_FC30),
        rel(0x80A0_0240),
        8,
        0x20,
    );
    call1(EFFECT_CT, keronpa.effect_addr());
    platform::write_u32(keronpa.effect_addr() as usize, 0x8032_9958);
    keronpa.set_unk_a38(0);
    keronpa.set_unk_a3c(0);
    keronpa.set_unk_a40(0);
    keronpa.set_unk_a41(0);
    keronpa.set_unk_a44(0);
    keronpa.set_unk_a48(0);
    keronpa.set_child_index(0xFF);
    let mut slot = keronpa.child_ids_addr() as usize;
    while slot < keronpa.effect_addr() as usize {
        platform::write_u32(slot, 0);
        slot += 4;
    }
    actor
}

/// Move entry: sets the visible box from child_index, binds the pinch clip when child_index is
/// negative (otherwise rebinds clip row 0), and sets move_timer to 180.
///
/// # Original
/// - Ghidra: `FUN_80aa4db0` at `0x80AA4DB0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4db0_FUN_80aa4db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Writes the two height words, rebinds clips and resets the timer.
///
/// # Safety
/// `actor` and both animation holders must be live.
///
/// # Confidence
/// medium - the arithmetic and the clip names are literal; the `+0x318` block
/// is described by its shape ("two heights plus two zero words") because its
/// consumer is not in this block, and the record layout of
/// `register_keronpa_states` only proves that this body is the third callback
/// word of the `Move` record (`+0x2C`), not whether it runs on entry or exit.
pub unsafe fn da_en_keronpa_initialize_state_move(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let act = DActor::at(actor);
    let count = keronpa.child_index() as i8 as i32;
    let mut top = ro_f32(F_16);
    let mut bottom = top;
    if count >= 0 {
        let span = (count + 1) as f32 * ro_f32(F_16);
        top = span * ro_f32(F_1_25) + ro_f32(F_32);
        bottom = span * ro_f32(F_1_25) + ro_f32(F_32);
    }
    let zero = ro_f32(F_0);
    act.visible_offset().set_x(zero);
    act.visible_offset().set_y(zero);
    act.visible_size().set_x(top);
    act.visible_size().set_y(bottom);

    if count < 0 {
        platform::in_frame(rel(0x80AA_3580u32), || keronpa_set_chr_anim_4_and_tex_pat_frame_80aa3580(actor));
        let mut clip = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CLR, (actor + 0x540) as u32, rel(STR_PINCH))]);
        call5(
            ANM_MAT_CLR_SET_ANM,
            keronpa.mat_clr_addr(),
            keronpa.body_addr(),
            clip.as_mut_ptr() as u32,
            0,
            0,
        );
        call2(
            vmethod(keronpa.body_addr() as usize, 0, 0x18),
            keronpa.body_addr(),
            keronpa.mat_clr_addr(),
        );
        call3_f64(
            ANM_MAT_CLR_SET_FRAME,
            ro_f32(F_0) as f64,
            keronpa.mat_clr_addr(),
            0,
        );
        keronpa.set_pinch_flag(1);
    } else {
        platform::in_frame(rel(0x80AA_34E0u32), || keronpa_set_chr_anim_by_index_with_blend_and_rate_80aa34e0(
            ro_f32(F_16_2) as f64,
            ro_f32(F_1) as f64,
            actor,
            0,
            0,
        ));
    }
    keronpa.set_move_timer(0xB4);
}

/// Move step: releases the body holder, runs the pinch clip release when pinch_flag is set, steers
/// the heading, updates the engine object, plays a sound and spawns a light when child_index is
/// negative, counts move_timer down, and then switches to Explode, to AttackSt when the contact
/// probe finds nothing, or reloads move_timer to 90.
///
/// # Original
/// - Ghidra: `FUN_80aa4f00` at `0x80AA4F00` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4f00_FUN_80aa4f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases two holders, may play one sound, spawn one light, and switch state.
///
/// # Safety
/// `actor`, both holders and the `+0x924` list must be live.
///
/// # Confidence
/// medium - everything but the two skipped callees is literal; the list vtable
/// slot and the spawn convention are inferred.
pub unsafe fn da_en_keronpa_execute_state_move(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let holder = keronpa.body_addr() as usize;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    if keronpa.pinch_flag() != 0 {
        let clip = keronpa.mat_clr_addr() as usize;
        call1(vmethod(clip, 0, 0x14), clip as u32);
    }
    // partial: 0x80AA35E0 (408 bytes) is not translated; its export carries
    // `unaff_GQR3` conversions around the angle-to-speed step.
    call1(rel(0x80AA_35E0), actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    if (keronpa.child_index() as i8) < 0 {
        let id = fbase.id();
        let mut position = GuestLocal::new([0u8; 12]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
        call5(
            SND_OBJCT_CMN_EMY_HOLD_SOUND,
            platform::read_u32(0x8042_9D5C),
            0x1CA,
            id,
            position.as_mut_ptr() as u32,
            0,
        );
        let list = keronpa.effect_addr() as usize;
        call6(
            vmethod(list, 0, 0xA0),
            list as u32,
            rel(STR_WM_EN_KERONPALIGHT),
            0,
            body.pos().addr,
            0,
            0,
        );
    }

    let timer = keronpa.move_timer() as i16 - 1;
    keronpa.set_move_timer(timer as u16);
    if timer == 0 {
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        if (keronpa.child_index() as i8) < 0 {
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                rel(STATE_EXPLODE),
            );
        } else if call1(rel(0x80AA_4070), actor as u32) == 0 {
            // partial: 0x80AA4070 (444 bytes) wraps 0x80AA3F50 and is not
            // translated for the same `unaff_GQR3` reason; it answers
            // "did the sweep hit anything".
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                rel(STATE_ATTACK_ST),
            );
        } else {
            keronpa.set_move_timer(0x5A);
        }
    }
}

/// AttackSt entry: rebinds clip row 1 with looping, copies the actor heading into the selected
/// child's light_yaw and refills the trail from the heading.
///
/// # Original
/// - Ghidra: `FUN_80aa5060` at `0x80AA5060` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5060_FUN_80aa5060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Rebinds clip row `1`, writes one child halfword and the whole trail.
///
/// # Safety
/// `actor` must own a live child at the selected index.
///
/// # Confidence
/// medium - the clip call and the halfword store are literal; the two callees
/// are invoked by address because their exports are not honest (see the
/// section note), and the record layout only proves this is the third callback
/// word of `AttackSt`, not whether it runs on entry or exit.
pub unsafe fn da_en_keronpa_initialize_state_attack_st(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    platform::in_frame(rel(0x80AA_34E0u32), || keronpa_set_chr_anim_by_index_with_blend_and_rate_80aa34e0(
        ro_f32(F_16_2) as f64,
        ro_f32(F_1) as f64,
        actor,
        1,
        1,
    ));
    // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export; it returns the
    // child object for the given slot index.
    let child = call2(
        rel(0x80AA_39D0),
        actor as u32,
        keronpa.child_index() as i8 as i32 as u32,
    ) as usize;
    if child != 0 {
        KeronpaChild::at(child).set_light_yaw((keronpa.heading()) as i16);
    }
    // partial: 0x80AA37E0 (240 bytes) is not translated; it expands the
    // `+0xA4E` angle into the 32-entry sample buffer with GQR conversions.
    call1(rel(0x80AA_37E0), actor as u32);
}

/// AttackSt step: releases the body, commits the trail, and switches to AttackMd once the animation
/// has finished.
///
/// # Original
/// - Ghidra: `FUN_80aa50e0` at `0x80AA50E0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa50e0_FUN_80aa50e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases one holder, writes the trail and may switch state.
///
/// # Safety
/// `actor` and both holders must be live.
///
/// # Confidence
/// high - the three calls and the state word are literal.
pub unsafe fn da_en_keronpa_execute_state_attack_st(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let holder = keronpa.body_addr() as usize;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    platform::in_frame(rel(0x80AA_38D0u32), || keronpa_ease_trail_toward_samples_80aa38d0(actor));
    if call1(FANM_IS_STOP, keronpa.anim_addr()) != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_ATTACK_MD),
        );
    }
}

/// AttackMd entry: sets the attack timer to 16, rebinds clip row 2 and sets next_step on the
/// selected child.
///
/// # Original
/// - Ghidra: `FUN_80aa5150` at `0x80AA5150` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5150_FUN_80aa5150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Rebinds clip row `2`, writes the timer and one child byte.
///
/// # Safety
/// `actor` must own a live child at the selected index.
///
/// # Confidence
/// high - the constant, the clip row and the child write are literal.
pub unsafe fn da_en_keronpa_initialize_state_attack_md(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let en = DEn::at(actor);
    en.set_timer_0(0x10);
    platform::in_frame(rel(0x80AA_34E0u32), || keronpa_set_chr_anim_by_index_with_blend_and_rate_80aa34e0(
        ro_f32(F_16_2) as f64,
        ro_f32(F_1) as f64,
        actor,
        2,
        0,
    ));
    // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export.
    let child = call2(
        rel(0x80AA_39D0),
        actor as u32,
        keronpa.child_index() as i8 as i32 as u32,
    ) as usize;
    if child != 0 {
        KeronpaChild::at(child).set_next_step(1);
    }
}

/// AttackMd step: releases the body, commits the trail, and when the timer runs out steps
/// child_index down, going to Attack if it goes negative and otherwise saving the index and going
/// to AttackMdBoyon.
///
/// # Original
/// - Ghidra: `FUN_80aa51d0` at `0x80AA51D0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa51d0_FUN_80aa51d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases one holder, writes the trail, saves the index and switches state.
///
/// # Safety
/// `actor` and its holder must be live.
///
/// # Confidence
/// high - the index arithmetic and both state words are literal.
pub unsafe fn da_en_keronpa_execute_state_attack_md(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let en = DEn::at(actor);
    let holder = keronpa.body_addr() as usize;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    platform::in_frame(rel(0x80AA_38D0u32), || keronpa_ease_trail_toward_samples_80aa38d0(actor));
    if en.timer_0() == 0 {
        let next = keronpa.child_index() as i8 as i32 - 1;
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        if next < 0 {
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                rel(STATE_ATTACK),
            );
        } else {
            keronpa.set_saved_child_index(next as u8);
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                rel(STATE_ATTACK_MD_BOYON),
            );
        }
    }
}

/// AttackMdBoyon entry: sets the attack timer to 16 and sets back_step on the child at
/// saved_child_index.
///
/// # Original
/// - Ghidra: `FUN_80aa5270` at `0x80AA5270` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5270_FUN_80aa5270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Writes the timer and one child byte.
///
/// # Safety
/// `actor` must own a live child at the saved index.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn da_en_keronpa_initialize_state_attack_md_boyon(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let en = DEn::at(actor);
    en.set_timer_0(0x10);
    // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export.
    let child = call2(
        rel(0x80AA_39D0),
        actor as u32,
        keronpa.saved_child_index() as i8 as i32 as u32,
    ) as usize;
    if child != 0 {
        KeronpaChild::at(child).set_back_step(1);
    }
}

/// AttackMdBoyon step: the same as the AttackMd step, but steps saved_child_index instead of
/// child_index.
///
/// # Original
/// - Ghidra: `FUN_80aa52c0` at `0x80AA52C0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa52c0_FUN_80aa52c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases one holder, writes the trail, saves the index and switches state.
///
/// # Safety
/// `actor` and its holder must be live.
///
/// # Confidence
/// high - the export is identical to [`da_en_keronpa_execute_state_attack_md`] apart from the two index
/// bytes.
pub unsafe fn da_en_keronpa_execute_state_attack_md_boyon(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let en = DEn::at(actor);
    let holder = keronpa.body_addr() as usize;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    platform::in_frame(rel(0x80AA_38D0u32), || keronpa_ease_trail_toward_samples_80aa38d0(actor));
    if en.timer_0() == 0 {
        let next = keronpa.saved_child_index() as i8 as i32 - 1;
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        if next < 0 {
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                rel(STATE_ATTACK),
            );
        } else {
            keronpa.set_saved_child_index(next as u8);
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                rel(STATE_ATTACK_MD_BOYON),
            );
        }
    }
}

/// Attack step: waits for the animation to finish and then switches to Move; at the right clip time
/// it steps child_index down, plays a sound, aims the released child at the heading point and sets
/// its aim_flag.
///
/// # Original
/// - Ghidra: `FUN_80aa5390` at `0x80AA5390` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5390_FUN_80aa5390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases a holder, plays a sound, moves one child and may switch state.
///
/// # Safety
/// `actor`, its clip holder and the selected child must be live.
///
/// # Confidence
/// medium - the comparisons and the store order are literal; `0x80AA3F50` and
/// `0x80AA39D0` are called by address, and the `12.0` test is a clip-time
/// predicate inferred from the surrounding release logic.
pub unsafe fn da_en_keronpa_execute_state_attack(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let body = DBaseActor::at(actor);
    let holder = keronpa.body_addr() as usize;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    platform::in_frame(rel(0x80AA_38D0u32), || keronpa_ease_trail_toward_samples_80aa38d0(actor));
    if call1(FANM_IS_STOP, keronpa.anim_addr()) == 0 {
        let clip_time = call1_ret_f64(BANM_GET_FRAME, keronpa.anim_addr());
        if clip_time == ro_f32(F_12) as f64 {
            let old = keronpa.child_index() as i8;
            keronpa.set_child_index(old.wrapping_sub(1) as u8);
            // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export.
            let child = call2(rel(0x80AA_39D0), actor as u32, old as i32 as u32) as usize;
            if child != 0 {
                let mut position = GuestLocal::new([0u8; 12]);
                call2(
                    D_AUDIO_CVT_SND_OBJCT_POS,
                    position.as_mut_ptr() as u32,
                    body.pos().addr,
                );
                call4(
                    SND_OBJCT_CMN_EMY_START_SOUND,
                    platform::read_u32(0x8042_9D5C),
                    0x1C9,
                    position.as_mut_ptr() as u32,
                    0,
                );
                let mut point = GuestLocal::new([0u32; 3]);
                // partial: 0x80AA3F50 (200 bytes) is not translated; its export
                // converts `+0xA4E` through `unaff_GQR3`.
                call2(rel(0x80AA_3F50), actor as u32, point.as_mut_ptr() as u32);
                KeronpaChild::at(child).pos().set_x(f32::from_bits(point[0]));
                KeronpaChild::at(child).pos().set_y(f32::from_bits(point[1]));
                KeronpaChild::at(child).pos().set_z(f32::from_bits(point[2]));
                KeronpaChild::at(child).set_aim_flag(1);
            }
        }
    } else {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_MOVE),
        );
    }
}

/// Explode step: in its first mode it releases the body and the pinch clip, updates the engine
/// object, spawns light objects and counts explode_count down; at zero it plays the explosion
/// sound, spawns the explosion effect, resets the box and the collision values, sets the timer to
/// 16 and enters the second mode. In the second mode it deletes the actor once the timer runs out.
///
/// # Original
/// - Ghidra: `FUN_80aa54e0` at `0x80AA54E0` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa54e0_FUN_80aa54e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Plays sounds, spawns an explosion, writes seven words and despawns the actor.
///
/// # Safety
/// `actor`, both holders and the `+0x924` list must be live.
///
/// # Confidence
/// medium - every store and both sound ids are literal; `+0x360` is described
/// as a mode word because only the `1`/`2` comparison is visible here, and the
/// `0x80AA35E0` call is by address.
pub unsafe fn da_en_keronpa_execute_state_explode(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let mode = act.action_state();
    if mode == 1 {
        let holder = keronpa.body_addr() as usize;
        call1(vmethod(holder, 0, 0x1C), holder as u32);
        if keronpa.pinch_flag() != 0 {
            let clip = keronpa.mat_clr_addr() as usize;
            call1(vmethod(clip, 0, 0x14), clip as u32);
        }
        // partial: 0x80AA35E0 (408 bytes) is not translated; its export
        // carries `unaff_GQR3` conversions.
        call1(rel(0x80AA_35E0), actor as u32);
        call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

        let list = keronpa.effect_addr() as usize;
        call6(
            vmethod(list, 0, 0xA0),
            list as u32,
            rel(STR_WM_EN_KERONPALIGHT),
            0,
            body.pos().addr,
            0,
            0,
        );

        let left = keronpa.explode_count().wrapping_sub(1);
        keronpa.set_explode_count(left);
        if left == 0 {
            let mut position = GuestLocal::new([0u8; 12]);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                position.as_mut_ptr() as u32,
                body.pos().addr,
            );
            call4(
                SND_OBJCT_CMN_EMY_START_SOUND,
                platform::read_u32(0x8042_9D5C),
                0x1CB,
                position.as_mut_ptr() as u32,
                0,
            );
            call5(
                M_EF_CREATE_EFFECT,
                rel(STR_WM_EN_EXPLOSION),
                0,
                body.pos().addr,
                0,
                0,
            );
            let zero = ro_f32(F_0);
            act.visible_offset().set_x(zero);
            act.visible_offset().set_y(zero);
            act.visible_size().set_x(ro_f32(F_36));
            act.visible_size().set_y(ro_f32(F_36));
            act.cc().set_unk_34(0);
            act.cc().set_unk_24(ro_f32(F_18));
            act.cc().set_unk_28(ro_f32(F_18));
            en.set_timer_0(0x10);
            act.set_action_state(2);
        } else {
            let id = fbase.id();
            let mut position = GuestLocal::new([0u8; 12]);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                position.as_mut_ptr() as u32,
                body.pos().addr,
            );
            call5(
                SND_OBJCT_CMN_EMY_HOLD_SOUND,
                platform::read_u32(0x8042_9D5C),
                0x1CA,
                id,
                position.as_mut_ptr() as u32,
                0,
            );
        }
    } else if mode == 2 && en.timer_0() == 0 {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
}


/// Seeds three class-default words and registers the nine keronpa state records (Move, AttackSt,
/// AttackMd, AttackMdBoyon, Attack, Explode, DieFumi, DieFall, DieBigFall) with their vtables,
/// parameter blocks and callbacks.
///
/// # Original
/// - Ghidra: `FUN_80aa5790` at `0x80AA5790` (1,848 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5790_FUN_80aa5790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes three class-default words and creates nine `fState` records.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - nine distinct `daEnKeronpa_c::StateID_*` strings.
pub unsafe fn register_keronpa_states() {
    platform::write_u32(rel(0x80B7_49B8), ro_u32(F_1_25));
    platform::write_u32(rel(0x80B7_49BC), ro_u32(F_1_25));
    platform::write_u32(rel(0x80B7_49C0), ro_u32(F_1_25));

    register_state(
        rel(0x80B7_49C4),
        rel(STATE_MOVE as usize),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_MOVE as usize), // s__daEnKeronpa_c__StateID_Move_ + 1
        rel(0x80B5_38F8),
        rel(0x80B5_3658),
        rel(0x80AA_5ED0),
        None,
    );
    register_state(
        rel(0x80B7_4A00),
        rel(STATE_ATTACK_ST as usize),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_ATTACK_ST as usize), // StateID_AttackSt
        rel(0x80B5_38F8),
        rel(0x80B5_367C),
        rel(0x80AA_5ED0),
        None,
    );
    register_state(
        rel(0x80B7_4A40),
        rel(STATE_ATTACK_MD as usize),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_ATTACK_MD as usize), // StateID_AttackMd
        rel(0x80B5_38F8),
        rel(0x80B5_36A0),
        rel(0x80AA_5ED0),
        None,
    );
    register_state(
        rel(0x80B7_4A80),
        rel(STATE_ATTACK_MD_BOYON as usize),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_ATTACK_MD_BOYON as usize), // StateID_AttackMdB
        rel(0x80B5_38F8),
        rel(0x80B5_36C4),
        rel(0x80AA_5ED0),
        None,
    );
    register_state(
        rel(0x80B7_4AC0),
        rel(STATE_ATTACK as usize),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_ATTACK as usize), // StateID_Attack
        rel(0x80B5_38F8),
        rel(0x80B5_36E8),
        rel(0x80AA_5ED0),
        None,
    );
    register_state(
        rel(0x80B7_4B00),
        rel(STATE_EXPLODE as usize),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_EXPLODE as usize), // StateID_Explode
        rel(0x80B5_38F8),
        rel(0x80B5_370C),
        rel(0x80AA_5ED0),
        None,
    );
    register_state(
        rel(0x80B7_4B40),
        rel(0x80B7_4B4C),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_DIE_FUMI as usize), // StateID_DieFumi
        rel(0x80B5_38C4),
        rel(0x80B5_3730),
        rel(0x80AA_5F30),
        Some(call0_ret_u32(rel(0x80AA_5FB0))),
    );
    register_state(
        rel(0x80B7_4B80),
        rel(0x80B7_4B8C),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_DIE_FALL as usize), // StateID_DieFall
        rel(0x80B5_38C4),
        rel(0x80B5_3754),
        rel(0x80AA_5F30),
        Some(call0_ret_u32(rel(0x80AA_5FA0))),
    );
    register_state(
        rel(0x80B7_4BC0),
        rel(0x80B7_4BCC),
        rel(STR_DA_EN_KERONPA_C_STATE_ID_DIE_BIG_FALL as usize), // StateID_DieBigFal (truncated)
        rel(0x80B5_38C4),
        rel(0x80B5_3778),
        rel(0x80AA_5F30),
        Some(call0_ret_u32(rel(0x80AA_5F90))),
    );
}

/// Allocates one keronpa actor block, runs its constructor on it and returns the actor, or zero
/// when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80aa3310` at `0x80AA3310` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3310_FUN_80aa3310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size is a literal.
///
/// # Side effects
/// Allocates `0xA58` bytes and runs the constructor.
///
/// # Safety
/// The heap must be available and `0x80AA49A0` must accept a fresh block.
///
/// # Confidence
/// medium - the size and the two calls are literal, but the export prints the
/// constructor without a receiver; the new block is passed in `r3` by the
/// method convention (`// inferred:`).
pub unsafe fn da_en_keronpa_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0xA58);
    if base != 0 {
        // inferred: the constructor's receiver is the block just allocated.
        call1(rel(0x80AA_49A0), base);
    }
    base as usize // r3: the new actor (the constructor returns it), or 0
}

/// Creates the keronpa model from its resource and binds the body, the attack and pinch clips and
/// the texture and material holders to it.
///
/// # Original
/// - Ghidra: `FUN_80aa3340` at `0x80AA3340` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3340_FUN_80aa3340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - plant actor whose `+0x524` sub-object is initialised.
///
/// # Side effects
/// Allocates the model resource, writes `+0x540`, and binds four holders.
///
/// # Safety
/// The resource manager at `0x8042A038`, the string table at `0x80B2F4A8` and
/// every holder must be valid.
///
/// # Confidence
/// high - every asset name, holder and animation id is explicit.
pub unsafe fn keronpa_create_model_and_bind_clips_80aa3340(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        keronpa.render_heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        // "keronpa"
        rel(STR_KERONPA),
        // "g3d/keronpa.brres"
        rel(STR_G3D_KERONPA_BRRES),
    );
    keronpa.set_model(model);

    // "keronpa"
    let body = call2(RES_FILE_GET_RES_MDL, (actor + 0x540) as u32, rel(STR_KERONPA));
    let mut body_slot = GuestLocal::new([body]);
    call6(
        MDL_CREATE,
        keronpa.body_addr(),
        body_slot.as_mut_ptr() as u32,
        keronpa.render_heap_addr(),
        0x12B,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, keronpa.body_addr());

    // first entry of the 0x80B2F4A8 clip-name table
    let walk = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x540) as u32,
        platform::read_u32(rel(0x80B2_F4A8)),
    );
    let mut body_ref = GuestLocal::new([body]);
    let mut walk_slot = GuestLocal::new([walk]);
    call5(
        ANM_CHR_CREATE,
        keronpa.anim_addr(),
        body_ref.as_mut_ptr() as u32,
        walk_slot.as_mut_ptr() as u32,
        keronpa.render_heap_addr(),
        0,
    );

    // "keronpa"
    let second = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (actor + 0x540) as u32, rel(STR_KERONPA));
    let mut body_ref = GuestLocal::new([body]);
    let mut second_slot = GuestLocal::new([second]);
    call6(
        ANM_TEX_PAT_CREATE,
        keronpa.tex_pat_addr(),
        body_ref.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        keronpa.render_heap_addr(),
        0,
        1,
    );

    let mut second_ref = GuestLocal::new([second]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        keronpa.tex_pat_addr(),
        keronpa.body_addr(),
        second_ref.as_mut_ptr() as u32,
        0,
        1,
    );
    call2(
        platform::read_u32(platform::read_u32(keronpa.body_addr() as usize) as usize + 0x18) as usize,
        keronpa.body_addr(),
        keronpa.tex_pat_addr(),
    );
    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        ro_f32(F_0) as f64,
        keronpa.tex_pat_addr(),
        0,
    );

    // "pinch"
    let pinch = call2(RES_FILE_GET_RES_ANM_CLR, (actor + 0x540) as u32, rel(STR_PINCH));
    let mut body_ref = GuestLocal::new([body]);
    let mut pinch_slot = GuestLocal::new([pinch]);
    call6(
        ANM_MAT_CLR_CREATE,
        keronpa.mat_clr_addr(),
        body_ref.as_mut_ptr() as u32,
        pinch_slot.as_mut_ptr() as u32,
        keronpa.render_heap_addr(),
        0,
        1,
    );

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, keronpa.render_heap_addr());
}

/// Rebinds one clip from the clip table to the animation holder and applies the two blend rates
/// given by the caller.
///
/// # Original
/// - Ghidra: `FUN_80aa34e0` at `0x80AA34E0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa34e0_FUN_80aa34e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - blend rate passed to `0x80169F80`.
/// * `second` - rate passed to `0x801680E0`.
/// * `actor` - plant actor.
/// * `index` - index into the `0x80B2F4A8` clip-name table.
/// * `flag` - loop flag for `0x801651F0`.
///
/// # Side effects
/// Rebinds the `+0x584` clip holder and writes both rates.
///
/// # Safety
/// The holders and the string table must be valid.
///
/// # Confidence
/// medium - the argument roles follow the neighbouring binder; the export
/// prints the two leading `undefined8` parameters without names.
pub unsafe fn keronpa_set_chr_anim_by_index_with_blend_and_rate_80aa34e0(first: f64, second: f64, actor: usize, index: i32, flag: u32) {
    let keronpa = DaEnKeronpa::at(actor);
    let mut clip = GuestLocal::new([call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x540) as u32,
        platform::read_u32(rel(0x80B2_F4A8) + index as usize * 4),
    )]);
    call4(
        ANM_CHR_SET_ANM,
        keronpa.anim_addr(),
        keronpa.body_addr(),
        clip.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        MDL_SET_ANM,
        first,
        keronpa.body_addr(),
        keronpa.anim_addr(),
    );
    call2_f64(BANM_SET_RATE, second, keronpa.anim_addr());
}

/// Fills the whole 64-entry trail with the actor's current position.
///
/// # Original
/// - Ghidra: `FUN_80aa3780` at `0x80AA3780` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3780_FUN_80aa3780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - plant actor.
///
/// # Side effects
/// Writes `0x200` bytes of trail data.
///
/// # Safety
/// The trail block must be writable.
///
/// # Confidence
/// high - the loop bound and the two stored words are literal.
pub unsafe fn keronpa_fill_trail_with_position_80aa3780(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let body = DBaseActor::at(actor);
    let mut cursor = keronpa.trail_addr() as usize;
    while cursor < keronpa.samples_addr() as usize {
        platform::write_u32(cursor, body.pos().x().to_bits());
        platform::write_u32(cursor + 4, body.pos().y().to_bits());
        cursor += 8;
    }
}

/// Appends the actor's current position to the trail ring and advances trail_count.
///
/// # Original
/// - Ghidra: `FUN_80aa37b0` at `0x80AA37B0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa37b0_FUN_80aa37b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - plant actor.
///
/// # Side effects
/// Writes `+0xA56` and one trail pair.
///
/// # Safety
/// The trail block must be writable.
///
/// # Confidence
/// high - the counter increment and the mask are literal.
pub unsafe fn keronpa_append_trail_position_80aa37b0(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let body = DBaseActor::at(actor);
    let count = keronpa.trail_count().wrapping_add(1);
    keronpa.set_trail_count(count);

    let slot = actor + ((count as usize * 8) & 0x1F8);
    platform::write_u32(slot + 0x614, body.pos().x().to_bits());
    platform::write_u32(slot + 0x618, body.pos().y().to_bits());
}

/// Rebinds clip row 4 of the animation holder and sets the texture pattern blend to 1.0.
///
/// # Original
/// - Ghidra: `FUN_80aa3580` at `0x80AA3580` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3580_FUN_80aa3580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Rebinds one clip row of `+0x584` and writes the `+0x5BC` blend.
///
/// # Safety
/// `actor` and its animation holders must be live.
///
/// # Confidence
/// high - both callees and all five arguments are literal in the export.
pub unsafe fn keronpa_set_chr_anim_4_and_tex_pat_frame_80aa3580(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    platform::in_frame(rel(0x80AA_34E0u32), || keronpa_set_chr_anim_by_index_with_blend_and_rate_80aa34e0(
        ro_f32(F_16_2) as f64,
        ro_f32(F_1) as f64,
        actor,
        4,
        0,
    ));
    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        ro_f32(F_1_2) as f64,
        keronpa.tex_pat_addr(),
        0,
    );
}

/// Moves the 32 entries of the sample buffer into the trail ring, filling it backwards from
/// trail_count.
///
/// # Original
/// - Ghidra: `FUN_80aa38d0` at `0x80AA38D0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa38d0_FUN_80aa38d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the actor is the incoming `r3`
///   (`lbz r29,0x2A56(r3)`, `mr r25,r3`).
///
/// # Arguments
/// - `actor`: the trail owner, passed in `r3`.
///
/// # Side effects
/// Writes 32 ring slots and the `+0xA56` cursor.
///
/// # Safety
/// `actor` must be the live owner of the `+0x614` ring and the `+0x814` buffer.
///
/// # Confidence
/// medium - the loop bounds, the mask and the two `0x8015F140` calls are
/// literal; the callee's four float arguments have no proven meaning.
pub unsafe fn keronpa_ease_trail_toward_samples_80aa38d0(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let mut cursor = keronpa.trail_count() as u32;
    let mut src = keronpa.samples_addr() as usize;
    while src < keronpa.child_ids_addr() as usize {
        cursor = cursor.wrapping_sub(1);
        let dst = actor + ((cursor as usize * 8) & 0x1F8) + 0x614;
        call5_f64x4(
            S_LIB_ADD_CALC,
            read_f32(src) as f64,
            0.125,
            1.0,
            0.125,
            dst as u32,
        );
        call5_f64x4(
            S_LIB_ADD_CALC,
            read_f32(src + 4) as f64,
            0.125,
            1.0,
            0.125,
            (dst + 4) as u32,
        );
        src += 8;
    }
}

/// Spawns one light object at the actor position lowered by 16 units and returns its object id, or
/// zero when the spawn fails.
///
/// # Original
/// - Ghidra: `FUN_80aa3960` at `0x80AA3960` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3960_FUN_80aa3960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Returns
/// The first word of the spawn record, or `0` when the spawn failed.
///
/// # Side effects
/// Registers one new child object with the engine.
///
/// # Safety
/// The actor's position and the engine's spawn tables must be valid.
///
/// # Confidence
/// medium - the id, the 16.0 drop and the returned-word read are literal, but
/// the id's object class is inferred from how the callers resolve it.
pub unsafe fn keronpa_construct_child_and_return_id_80aa3960(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        (body.pos().z() - ro_f32(F_16)).to_bits(),
    ]);
    let record = call5(D_ACTOR_CONSTRUCT, 0xE1, 0, position.as_mut_ptr() as u32, 0, 0) as usize;
    if record == 0 {
        0
    } else {
        platform::read_u32(record)
    }
}

/// Releases every child in the child id table that does not have its aim_flag set, then clears the
/// table.
///
/// # Original
/// - Ghidra: `FUN_80aa3a10` at `0x80AA3A10` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3a10_FUN_80aa3a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases up to four child objects and zeroes the slot table.
///
/// # Safety
/// Every non-zero slot must be a live object id while it is resolved.
///
/// # Confidence
/// high - the loop, the guard and the three calls are literal; `+0x50B` is
/// described as a "already released" flag because the sibling
/// [`keronpa_call_virtual_98_on_unflagged_children_80aa3b70`] tests the same byte before a different virtual call.
pub unsafe fn keronpa_delete_unflagged_children_and_clear_ids_80aa3a10(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let mut slot = keronpa.child_ids_addr() as usize;
    while slot < keronpa.effect_addr() as usize {
        let id = platform::read_u32(slot);
        if id != 0 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, id) as usize;
            if child != 0 && KeronpaChild::at(child).aim_flag() == 0 {
                // inferred: the resolved child is still in r3.
                call1(F_BASE_DELETE_REQUEST, child as u32);
            }
            platform::write_u32(slot, 0);
        }
        slot += 4;
    }
}

/// Calls the per-frame virtual update of every child in the child id table that does not have its
/// aim_flag set.
///
/// # Original
/// - Ghidra: `FUN_80aa3b70` at `0x80AA3B70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3b70_FUN_80aa3b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Up to four virtual child calls.
///
/// # Safety
/// Every non-zero slot must resolve to a live object with a valid vtable.
///
/// # Confidence
/// medium - the slot index and the flag test are literal; the virtual slot's
/// meaning and the receiver convention are inferred (Ghidra prints no
/// arguments because the child is still in `r3`).
pub unsafe fn keronpa_call_virtual_98_on_unflagged_children_80aa3b70(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let mut slot = keronpa.child_ids_addr() as usize;
    while slot < keronpa.effect_addr() as usize {
        let id = platform::read_u32(slot);
        if id != 0 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, id) as usize;
            if child != 0 && KeronpaChild::at(child).aim_flag() == 0 {
                let vtable = KeronpaChild::at(child).vtable() as usize;
                // inferred: the child is still in r3, so it is the receiver.
                call1(platform::read_u32(vtable + vslot::D_ACTOR_RELEASE_CC) as usize, child as u32);
            }
        }
        slot += 4;
    }
}

/// Spawns a light for each of the four child slots, zeroes the three speed components, sets
/// child_index to 3 and switches to Move.
///
/// # Original
/// - Ghidra: `FUN_80aa3e30` at `0x80AA3E30` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3e30_FUN_80aa3e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Spawns four children and switches state.
///
/// # Safety
/// `actor` must be constructed and its spawn tables live.
///
/// # Confidence
/// high - the four-slot loop, the three zero stores and the state switch are
/// literal; `Move` is the name `register_keronpa_states` gives `0x80B749D0`.
pub unsafe fn keronpa_spawn_four_children_and_enter_move_80aa3e30(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let body = DBaseActor::at(actor);
    let mut slot = keronpa.child_ids_addr() as usize;
    while slot < keronpa.effect_addr() as usize {
        platform::write_u32(slot, platform::in_frame(rel(0x80AA_3960u32), || keronpa_construct_child_and_return_id_80aa3960(actor)));
        slot += 4;
    }
    let zero = ro_u32(F_0);
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
    keronpa.set_child_index(3);
    call2(
        vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
        actor as u32,
        rel(STATE_MOVE),
    );
}

/// Re-spawns the child slots up to the active child_index and switches to Move.
///
/// # Original
/// - Ghidra: `FUN_80aa3ec0` at `0x80AA3EC0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3ec0_FUN_80aa3ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Spawns up to four children and switches to `Move`.
///
/// # Safety
/// `actor` must be constructed and its spawn tables live.
///
/// # Confidence
/// high - the signed byte, the loop bound and the switch are literal.
pub unsafe fn keronpa_respawn_children_and_enter_move_80aa3ec0(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let count = keronpa.child_index() as i8 as i32 + 1;
    if count > 0 {
        let mut slot = keronpa.child_ids_addr() as usize;
        let end = actor + count as usize * 4 + 0x914;
        while slot < end {
            platform::write_u32(slot, platform::in_frame(rel(0x80AA_3960u32), || keronpa_construct_child_and_return_id_80aa3960(actor)));
            slot += 4;
        }
    }
    call2(
        vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
        actor as u32,
        rel(STATE_MOVE),
    );
}

/// Tests one point against the ground and returns whether it is a solid hit, ignoring three surface
/// codes.
///
/// # Original
/// - Ghidra: `FUN_80aa4020` at `0x80AA4020` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4020_FUN_80aa4020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
/// - `point`: two floats to test.
///
/// # Returns
/// `1` for a hit, `0` for the three accepted miss codes.
///
/// # Side effects
/// None beyond the query.
///
/// # Safety
/// `point` must be readable for two floats.
///
/// # Confidence
/// high - the three accepted codes and the two doubles are literal.
pub unsafe fn keronpa_is_unit_type_at_point_not_ignored_80aa4020(actor: usize, point: usize) -> u32 {
    let act = DActor::at(actor);
    let result = call3_f64_f64(
        D_BC_GET_UNIT_TYPE,
        read_f32(point) as f64,
        read_f32(point + 4) as f64,
        act.layer() as u32,
    );
    if result != 0 && result != 2 && result != 0x2000 {
        1
    } else {
        0
    }
}

/// Execute step: after the out-of-view test it updates the sub-object and, while child_index is
/// non-negative and the child passes its first name test, appends a trail sample only when the four
/// attack-state checks all pass (see notes), then re-seats the children on the trail.
///
/// # Original
/// - Ghidra: `FUN_80aa4300` at `0x80AA4300` (416 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4300_FUN_80aa4300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs one sub-object update, may append a trail sample and may re-seat the
/// children.
///
/// # Safety
/// The sub-object, its vtable and every child must be valid.
///
/// # Confidence
/// medium - every call and comparison is literal; the two vtable slots and the
/// role of `0x80358084` (a `main.dol` name pointer) are inferred.
pub unsafe fn da_en_keronpa_execute(actor: usize) -> u32 {
    let keronpa = DaEnKeronpa::at(actor);
    let multi = DActorMultiState::at(actor);
    if call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, actor as u32, 0) == 0 {
        let sub = multi.state_mgr_addr() as usize;
        call1(vmethod(sub, 0, 0x10), sub as u32);
        if (keronpa.child_index() as i8) >= 0 && keronpa_child_is(actor, 0x8035_8084) {
            if keronpa_child_is(actor, rel(STATE_ATTACK_ST as usize))
                && keronpa_child_is(actor, rel(STATE_ATTACK_MD as usize))
                && keronpa_child_is(actor, rel(STATE_ATTACK_MD_BOYON as usize))
                && keronpa_child_is(actor, rel(STATE_ATTACK as usize))
            {
                keronpa_append_trail_position_80aa37b0(actor);
            }
            // partial: 0x80AA3A90 (216 bytes) is not translated; its export
            // carries `unaff_GQR0` conversions. It copies the trail sample onto
            // every active child, so it is called by address.
            call1(rel(0x80AA_3A90), actor as u32);
        }
    }
    1
}

/// Draw step: when the child is in Explode or explode_count is non-zero, rebuilds the body
/// transform from the position and heading and commits it; always returns one.
///
/// # Original
/// - Ghidra: `FUN_80aa44a0` at `0x80AA44A0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa44a0_FUN_80aa44a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix and commits the `+0x544` holder.
///
/// # Safety
/// `actor` and its transform holder must be live.
///
/// # Confidence
/// high - the angle order matches the existing [`clampy_commit_body_matrix_and_snapshot_nodes_80a00940`] reconstruction
/// of the same five-call sequence; every constant here is literal.
pub unsafe fn da_en_keronpa_draw_80aa44a0(actor: usize) -> u32 {
    let keronpa = DaEnKeronpa::at(actor);
    let body = DBaseActor::at(actor);
    if keronpa_child_is(actor, rel(STATE_EXPLODE as usize)) || keronpa.explode_count() != 0 {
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
        let x = f32::from_bits(position[0]);
        let y = f32::from_bits(position[1]);
        let z = f32::from_bits(position[2]);
        call4_f64x3(PSMTX_TRANS, x as f64, y as f64, z as f64, body.matrix_addr());

        let mut middle = GuestLocal::new([angles[1]]);
        call2(
            M_MTX_YROT_M,
            body.matrix_addr(),
            middle.as_mut_ptr() as u32,
        );
        let mut first = GuestLocal::new([angles[0]]);
        call2(M_MTX_XROT_M, body.matrix_addr(), first.as_mut_ptr() as u32);
        let mut third = GuestLocal::new([angles[2]]);
        call2(M_MTX_ZROT_M, body.matrix_addr(), third.as_mut_ptr() as u32);

        call2(SCN_LEAF_SET_LOCAL_MTX, keronpa.body_addr(), body.matrix_addr());
        call2(SCN_LEAF_SET_SCALE, keronpa.body_addr(), body.scale().addr);
        call1(
            vmethod(keronpa.body_addr() as usize, 0, 0x14),
            keronpa.body_addr(),
        );
    }
    1
}

/// Arm callback for the state records: detaches a non-null state node and re-arms it when the count
/// is positive.
///
/// # Original
/// - Ghidra: `FUN_80aa5ed0` at `0x80AA5ED0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5ed0_FUN_80aa5ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: state link node; may be null.
/// - `count`: arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the same three-part body as [`s_f_state_id_da_en_kanon_destruct`], and the address is
/// written into every `daEnKeronpa_c` state record by `0x80AA5790`.
pub unsafe fn s_f_state_id_da_en_keronpa_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// Arm callback for the death state records, with the same behaviour as the state arm callback.
///
/// # Original
/// - Ghidra: `FUN_80aa5f30` at `0x80AA5F30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5f30_FUN_80aa5f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: state link node; may be null.
/// - `count`: arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the two exports are byte-identical and the address is written into
/// the three death records by `0x80AA5790`.
pub unsafe fn s_f_state_virtual_id_da_en_keronpa_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// Returns the fixed callback word stored in the DieBigFall record.
///
/// # Original
/// - Ghidra: `FUN_80aa5f90` at `0x80AA5F90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5f90_FUN_80aa5f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the call is a constant producer.
///
/// # Confidence
/// high - a single literal return, and `0x80AA5790` shows where the word goes.
pub unsafe fn return_data_80357c34_80aa5f90() -> u32 {
    0x8035_7C34
}

/// Returns the fixed callback word stored in the DieFall record.
///
/// # Original
/// - Ghidra: `FUN_80aa5fa0` at `0x80AA5FA0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5fa0_FUN_80aa5fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the call is a constant producer.
///
/// # Confidence
/// high - a single literal return with a known destination field.
pub unsafe fn return_data_80357bf4_80aa5fa0() -> u32 {
    0x8035_7BF4
}

/// Returns the fixed callback word stored in the DieFumi record.
///
/// # Original
/// - Ghidra: `FUN_80aa5fb0` at `0x80AA5FB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5fb0_FUN_80aa5fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the call is a constant producer.
///
/// # Confidence
/// high - a single literal return with a known destination field.
pub unsafe fn return_data_80357bb4_80aa5fb0() -> u32 {
    0x8035_7BB4
}

/// Walks a chain of links, testing five children in turn, and returns the first link whose child
/// passes the test, recursing on the fifth child when none does.
///
/// # Original
/// - Ghidra: `FUN_80aa60a0` at `0x80AA60A0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa60a0_FUN_80aa60a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: first link of the chain.
///
/// # Returns
/// The last link whose child predicate failed, or the recursion's result.
///
/// # Side effects
/// Up to six virtual predicate calls per level.
///
/// # Safety
/// Every `+0x30` link must be a live object with a valid vtable.
///
/// # Confidence
/// high - byte-identical in shape to [`s_f_state_virtual_id_da_en_kanon_super_id`], which is already
/// reconstructed from the same five-unrolled-probe pattern.
pub unsafe fn keronpa_find_chain_node_with_passing_child_80aa60a0(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = ChainNode::at(current).child() as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0xC) as usize;
        if call1(predicate, child as u32) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(rel(0x80AA_60A0u32), || keronpa_find_chain_node_with_passing_child_80aa60a0(current))
}

/// Returns whether an object's name, after its colon, equals the given state name, after its colon.
///
/// # Original
/// - Ghidra: `FUN_80aa6180` at `0x80AA6180` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6180_FUN_80aa6180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object with a `+0x20` name accessor in its vtable.
/// - `name`: full name, for example `daEnKeronpa_c::StateID_Move`.
///
/// # Returns
/// `true` when the two name tails are equal.
///
/// # Side effects
/// None beyond the three string/helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable must be valid.
///
/// # Confidence
/// high - the body is the same three-call sequence as [`s_f_state_id_da_en_kanon_is_same_name`], whose
/// helper identities were established there.
pub unsafe fn s_f_state_id_da_en_keronpa_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, object as u32) as usize;

    let own_colon = call2(STRRCHR, own as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Forwards a draw call on a state object through the interface thunk.
///
/// # Original
/// - Ghidra: `FUN_80aa6240` at `0x80AA6240` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6240_FUN_80aa6240.c`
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
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kanon_execute_state`].
///
/// # Confidence
/// medium - the three-argument call is literal; the `r12` receiver shuffle is
/// outside the printed body.
pub unsafe fn s_f_state_id_da_en_keronpa_execute_state(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a pre-draw call on a state object through the interface thunk.
///
/// # Original
/// - Ghidra: `FUN_80aa6270` at `0x80AA6270` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6270_FUN_80aa6270.c`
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
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kanon_execute_state`].
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_keronpa_execute_state`]; the call is literal.
pub unsafe fn s_f_state_id_da_en_keronpa_finalize_state(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the child object in the given slot of the child id table, or zero when the index is out
/// of range or the slot is empty.
///
/// # Original
/// - Ghidra: `FUN_80aa39d0` at `0x80AA39D0` (48 bytes; the tail branch at
///   `0x80AA39FC` sits 4 bytes past the TSV extent, so the reachable span is 52)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa39d0_FUN_80aa39d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x914..+0x920` is the four-word slot table.
/// - `index`: slot selector; anything `>= 4` returns `0`.
///
/// # Returns
/// `0x80162D00(slot)` for a non-null slot, otherwise `0`.
///
/// # Side effects
/// The tail call into `0x80162D00` (the class-word lookup used by
/// [`da_en_waki_jugem_execute_state_waki_move`]); no store in this body.
///
/// # Safety
/// The slot table must be readable and the selected slot must be a class word.
///
/// # Confidence
/// high - `cmplwi r4,4` + `blt`, the scaled `lwz 0x914(r3)`, the null test and
/// the `b 0x80162D00` tail branch are literal; the export truncates only at the
/// tail branch.
pub unsafe fn keronpa_get_child_by_slot_80aa39d0(this: usize, index: u32) -> u32 {
    if index >= 4 {
        return 0;
    }
    let slot = platform::read_u32(this + index as usize * 4 + 0x914);
    if slot == 0 {
        return 0;
    }
    call1(F_MANAGER_SEARCH_BASE_BY_ID, slot) as u32
}

/// Sweeps a box from the actor position along its heading and returns one when any of four probe
/// corners hits the ground.
///
/// # Original
/// - Ghidra: `FUN_80aa4070` at `0x80AA4070` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4070_FUN_80aa4070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xA4E` is the facing angle (written by
///   [`bullet_bill_steer_toward_target_and_flip_side_80aa93f0`]'s family) and the rest is the box record the callee fills.
///
/// # Returns
/// `1` when any of the four probes hits, `0` when all four miss.
///
/// # Side effects
/// Calls `0x80AA3F50` and up to four times [`keronpa_is_unit_type_at_point_not_ignored_80aa4020`]; no direct writes.
///
/// # Safety
/// The actor and its swept-box source data must be live.
///
/// # Confidence
/// medium - the sweep, the `Ã‚±1.0` expansion, the four probe order and the
/// `neg`/`or`/`rlwinm` boolean are literal; `0x80AA3F50` is not translated in
/// this file, so its record layout is taken from the specification.
pub unsafe fn keronpa_is_sweep_box_hitting_ground_80aa4070(this: usize) -> u32 {
    let keronpa = DaEnKeronpa::at(this);
    let mut bx = GuestLocal::new([0.0f32; 4]);
    let _ = call2(rel(W141_FN_80AA3F50), this as u32, bx.as_mut_ptr() as u32);

    // observed: `0x80B2F534` = 1/256 and `0x80B2F55C` = 12.0.
    let angle = keronpa.heading();
    let cos = w141_cos16(angle as u16 as f32 * (1.0 / 256.0));
    let sin = w141_sin16(angle as u16 as f32 * (1.0 / 256.0));
    let ax = bx[0] + 12.0 * cos;
    let ay = bx[1] + 12.0 * sin;

    let (mut min_x, mut max_x) = if ax < bx[0] { (ax, bx[0]) } else { (bx[0], ax) };
    let (mut min_y, mut max_y) = if ay < bx[1] { (ay, bx[1]) } else { (bx[1], ay) };
    min_x -= 1.0;
    min_y -= 1.0;
    max_x += 1.0;
    max_y += 1.0;

    // observed: the probes are the frame's `r1+0x28` (min), `r1+0x20` (max),
    // then `r1+0x18` and `r1+0x10`, each stored just before its call.
    let low = crate::platform::GuestLocal::at_frame(0x28, [min_x, min_y]);
    let high = crate::platform::GuestLocal::at_frame(0x20, [max_x, max_y]);
    let low_ptr = low.as_ptr() as usize;
    let high_ptr = high.as_ptr() as usize;
    if platform::in_frame(rel(0x80AA_4020u32), || keronpa_is_unit_type_at_point_not_ignored_80aa4020(this, low_ptr)) != 0 {
        return 1;
    }
    if platform::in_frame(rel(0x80AA_4020u32), || keronpa_is_unit_type_at_point_not_ignored_80aa4020(this, high_ptr)) != 0 {
        return 1;
    }
    let cross = crate::platform::GuestLocal::at_frame(0x18, [max_x, min_y]);
    let cross_ptr = cross.as_ptr() as usize;
    if platform::in_frame(rel(0x80AA_4020u32), || keronpa_is_unit_type_at_point_not_ignored_80aa4020(this, cross_ptr)) != 0 {
        return 1;
    }
    let other = crate::platform::GuestLocal::at_frame(0x10, [min_x, max_y]);
    let other_ptr = other.as_ptr() as usize;
    let hit = platform::in_frame(rel(0x80AA_4020u32), || keronpa_is_unit_type_at_point_not_ignored_80aa4020(this, other_ptr));
    ((-(hit as i32) | hit as i32) as u32) >> 31
}

/// Turns the actor toward the nearest player target, updates its speed components within a 1.25
/// limit and writes the two rotation words that orient the model.
///
/// # Original
/// - Ghidra: `FUN_80aa35e0` at `0x80AA35E0` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa35e0_FUN_80aa35e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xE8`/`+0xEC` are the velocities, `+0xA4E` the facing,
///   `+0x100`/`+0x102` the Q12 pair.
///
/// # Side effects
/// Writes `+0xA4E`, `+0xE8`, `+0xEC`, `+0x100` and `+0x102`. A zero probe
/// result leaves the actor untouched.
///
/// # Safety
/// The actor must be live and the two in-module callees of the probe
/// (`0x80064740`/`0x8006CED0`) must be mapped.
///
/// # Confidence
/// high - the words and the export agree; the Q12 pair's `2^31` bias cancels
/// modulo `2^16` after the `fctiwz`/`sth` truncation, so the port writes
/// `4096.0 * sin` / `4096.0 * cos` directly.
pub unsafe fn keronpa_steer_toward_near_player_if_found_80aa35e0(this: usize) {
    let keronpa = DaEnKeronpa::at(this);
    let body = DBaseActor::at(this);
    let mut probe = GuestLocal::new([0.0f32; 8]);
    let target = call2(
        D_ACTOR_SEARCH_NEAR_PLAYER,
        this as u32,
        probe.as_mut_ptr() as u32,
    );
    if target == 0 {
        return;
    }
    let target = target as usize;

    let mut a = GuestLocal::new([0.0f32; 3]);
    let mut b = GuestLocal::new([0.0f32; 3]);
    let _ = call2(D_BASE_ACTOR_GET_CENTER_POS, a.as_mut_ptr() as u32, target as u32);
    let _ = call2(D_BASE_ACTOR_GET_CENTER_POS, b.as_mut_ptr() as u32, this as u32);

    let angle = w141_angle16((a[1] - b[1]) as f64, (a[0] - b[0]) as f64);
    keronpa.set_heading(angle as i16);

    // observed: the first `0x80237BD0` result is kept in `f31` (sin), the second
    // `0x80237C40` result in `f1` (cos).
    let sin = w141_sin16(angle as u16 as f32 * (1.0 / 256.0));
    let cos = w141_cos16(angle as u16 as f32 * (1.0 / 256.0));

    // observed: `0x80B2F500` = 0.03125, clamped to `0x80B2F538`/`0x80B2F53C`.
    let vx = body.speed().x() + 0.03125 * cos;
    let vx = if vx > 1.25 {
        1.25
    } else if vx < -1.25 {
        -1.25
    } else {
        vx
    };
    body.speed().set_x(vx);

    let vz = body.speed().y() + 0.03125 * sin;
    let vz = if vz > 1.25 {
        1.25
    } else if vz < -1.25 {
        -1.25
    } else {
        vz
    };
    body.speed().set_y(vz);

    // observed: `+0x100` is negated, `+0x102` is not.
    body.angle().set_x((-(4096.0 * sin) as i32) as i16);
    body.angle().set_y((4096.0 * cos) as i32 as i16);
}

// --- 125e. `0x80AA37E0` 32-point trail generator -----------------------------

/// Refills the 32-entry sample buffer with points spaced along the heading from the actor position.
///
/// # Original
/// - Ghidra: `FUN_80aa37e0` at `0x80AA37E0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa37e0_FUN_80aa37e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail owner; `+0xA4E` the `s16` source heading,
///   `+0x0AC`/`+0x0B0` the seed point.
///
/// # Side effects
/// Writes the 32 eight-byte `(x, y)` records at `+0x814..+0x913`.
///
/// # Safety
/// None beyond `this`: the record range is wholly inside the `0x914`-byte
/// object, and both trig calls are global helpers.
///
/// # Confidence
/// high - the mirror formula and the `+0x814`/`+0x914` loop bounds are literal;
/// the two `qr3` loads widen the same staged halfword.
pub unsafe fn keronpa_refill_samples_along_mirrored_heading_80aa37e0(this: usize) {
    let keronpa = DaEnKeronpa::at(this);
    let body = DBaseActor::at(this);
    let mut angle16 = keronpa.heading();
    if angle16 < 0 {
        angle16 = angle16.wrapping_neg();
    }
    // observed: `|a| - 0x8000` is evaluated modulo 2^16, so the i32 form
    // truncates back into the `s16` angle lane.
    let mirror = (angle16 as i32 - 0x8000) as i16;
    let angle = (mirror as u16) as f32 * ro_f32(F_0_003906);
    let cos = w141_cos16(angle);
    let sin = w141_sin16(angle);

    let mut x = body.pos().x();
    let mut y = body.pos().y();
    let mut cursor = keronpa.samples_addr() as usize;
    while cursor < keronpa.child_ids_addr() as usize {
        x += cos;
        y += sin;
        write_f32(cursor, x);
        write_f32(cursor + 4, y);
        cursor += 8;
    }
}

// --- 126b.4 `0x80AA3F50` offset point ---------------------------------------

/// Writes a point four units ahead of the actor along its heading and 32 units above it.
///
/// # Original
/// - Ghidra: `FUN_80aa3f50` at `0x80AA3F50` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3f50_FUN_80aa3f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xA4E` the `s16` heading, `+0x0AC/0x0B0/0x0B4` the
///   position (read only).
/// - `out`: `r4`, three consecutive `f32` written `x`, `y`, `z`.
///
/// # Side effects
/// Writes `out[0..3]`; calls `0x80237C40` and `0x80237BD0`.
///
/// # Safety
/// `out` must be valid for three `f32` writes.
///
/// # Confidence
/// high - both trig calls, the `4.0` radius, the `32.0` height and the store
/// order are literal; both `qr3` loads widen the same re-staged halfword.
pub unsafe fn keronpa_write_point_ahead_80aa3f50(this: usize, out: *mut f32) {
    let keronpa = DaEnKeronpa::at(this);
    let body = DBaseActor::at(this);
    let heading = (keronpa.heading() as u16) as f32 * ro_f32(F_0_003906);
    let radius = ro_f32(F_4);
    let cos = w141_cos16(heading);
    let sin = w141_sin16(heading);

    platform::write_f32(out as usize, body.pos().x() + radius * cos);
    platform::write_f32(out as usize + (1) * 4, body.pos().y() + radius * sin);
    platform::write_f32(out as usize + (2) * 4, ro_f32(F_32_2) + body.pos().z());
}

// --- 134c.2 `0x80AA3A90` slot position writer --------------------------------

/// Places every live child on its trail entry, lowering the height by 16 for each child placed.
///
/// # Original
/// - Ghidra: `FUN_80aa3a90` at `0x80AA3A90` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3a90_FUN_80aa3a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the owner; `+0xA53` slot count, `+0xA56` index seed, `+0x914`
///   handle array, `+0x614` position table and `+0xB4` the start z.
///
/// # Side effects
/// Writes the resolved objects' `+0xAC`/`+0xB0`/`+0xB4`.
///
/// # Safety
/// The slot count must bound the handle array, and every handle must resolve or
/// be zero.
///
/// # Confidence
/// medium - the stride, the `16.0` step and the `& 0x1F8` index mask are
/// literal; the table role is inferred from the eight-byte record stride.
pub unsafe fn keronpa_place_children_on_trail_80aa3a90(actor: usize) {
    let keronpa = DaEnKeronpa::at(actor);
    let body = DBaseActor::at(actor);
    let count = keronpa.child_index() as i8 as i32;
    let mut index = keronpa.trail_count() as u32;
    let end = actor
        .wrapping_add((count.wrapping_add(1) as u32).wrapping_mul(4) as usize)
        .wrapping_add(0x914);
    let mut z = body.pos().z();
    let mut cursor = keronpa.child_ids_addr() as usize;

    while cursor < end {
        index = index.wrapping_sub(8);
        let handle = platform::read_u32(cursor);
        if handle != 0 {
            let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if target != 0 {
                z -= ro_f32(F_16_3);
                let table = (index.wrapping_shl(3) & 0x1F8) as usize;
                KeronpaChild::at(target).pos().set_x(read_f32(actor + 0x614 + table));
                KeronpaChild::at(target).pos().set_y(read_f32(actor + 0x618 + table));
                KeronpaChild::at(target).pos().set_z(z);
            }
        }
        cursor += 4;
    }
}
