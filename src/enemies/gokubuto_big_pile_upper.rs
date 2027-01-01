//! `daEnGokubutoBigPileUpper_c`: 17 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DBaseActor, DaEnGokubutoBigPileUpper, FBase, GokubutoUpperScene, GokubutoUpperVec3};


/// Allocates and constructs the second `daikonbouBig` actor.
///
/// Same layout and holder sequence as [`da_en_gokubuto_big_pile_under_c_class_init`], but the final class
/// table is `0x80B49CB4`. The body is otherwise byte-identical.
///
/// # Original
/// - Ghidra: `FUN_80a6a650` at `0x80A6A650` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a650_FUN_80a6a650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or zero when allocation fails.
///
/// # Side effects
/// Allocates heap memory and initialises every embedded holder in place.
///
/// # Safety
/// The allocator, base constructor and holder constructors must be live.
///
/// # Confidence
/// high - only the final class table differs from [`da_en_gokubuto_big_pile_under_c_class_init`].
pub unsafe fn da_en_gokubuto_big_pile_upper_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6A8) as usize;
    let pile = DaEnGokubutoBigPileUpper::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, DAT_80305F10 as u32);
        call1(D_HEAP_ALLOCATOR_CT, pile.model_sub_addr());
        pile.set_model(0);
        call1(MDL_CT, pile.body_holder_addr());
        pile.set_spine_clip(0);
        platform::write_u32(pile.spine_holder_addr() as usize, DAT_803295D8 as u32);
        pile.set_unk_58c(0);
        pile.set_unk_590(0);
        call1(M_ALLOCATOR_CT, pile.unk_594_addr());
        platform::write_u32(pile.spine_holder_addr() as usize, DAT_80329578 as u32);
        pile.set_unk_5b0(0);
        pile.set_anim_clip(0);
        platform::write_u32(pile.anim_holder_addr() as usize, DAT_803295D8 as u32);
        pile.set_unk_5bc(0);
        pile.set_unk_5c0(0);
        call1(M_ALLOCATOR_CT, pile.unk_5c4_addr());
        platform::write_u32(pile.anim_holder_addr() as usize, DAT_80329548 as u32);
        pile.set_unk_5e0(0);
        call1(D_CC_CT, pile.list_owner_addr());
        platform::write_u32(actor + VPTR, crate::platform::rel(DAT_80B49CB4) as u32);
    }
    actor
}

/// Binds the `daikonbouBig` model to the second-variant actor.
///
/// Same model, node and holder sequence as [`gokubuto_big_pile_under_bind_model_and_anim_80a69270`]; the blend weights
/// come from `0x80B2D7C8`/`0x80B2D7CC` and the final spine weight is the
/// non-zero one.
///
/// # Original
/// - Ghidra: `FUN_80a6a730` at `0x80A6A730` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a730_FUN_80a6a730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - second-variant `daikonbouBig` actor from [`da_en_gokubuto_big_pile_upper_c_class_init`].
///
/// # Side effects
/// Loads a BRRES archive, binds model/animation holders and writes
/// `+0x540`, `+0x584` and the holder tables.
///
/// # Safety
/// `actor` must be the live actor created by [`da_en_gokubuto_big_pile_upper_c_class_init`].
///
/// # Confidence
/// high - every model name, holder offset and call is explicit in the export.
pub unsafe fn gokubuto_big_pile_upper_bind_model_and_anim_80a6a730(actor: usize) {
    let fbase = FBase::at(actor);
    let pile = DaEnGokubutoBigPileUpper::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        pile.model_sub_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(DAT_8042A038) + 4) as u32,
        crate::platform::rel(DAT_80B49C9C) as u32,
        crate::platform::rel(DAT_80B49C84) as u32,
    );
    pile.set_model(model);
    let model_root = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_MDL, (actor + DaEnGokubutoBigPileUpper::OFFSET_MODEL) as u32, crate::platform::rel(DAT_80B49C9C) as u32));
    call6(
        MDL_CREATE,
        pile.body_holder_addr(),
        (model_root.as_ptr() as *const u32) as usize as u32,
        pile.model_sub_addr(),
        0x227,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, pile.body_holder_addr());

    let animation = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_TEX_PAT, (actor + DaEnGokubutoBigPileUpper::OFFSET_MODEL) as u32, crate::platform::rel(DAT_80B49C9C) as u32));
    pile.set_anim_clip(*animation);
    call6(
        ANM_TEX_PAT_CREATE,
        pile.anim_holder_addr(),
        (model_root.as_ptr() as *const u32) as usize as u32,
        (animation.as_ptr() as *const u32) as usize as u32,
        pile.model_sub_addr(),
        0,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2D7C8)) as f64,
        pile.body_holder_addr(),
        pile.anim_holder_addr(),
    );
    let mut animation_model = crate::platform::GuestLocal::new( [pile.anim_clip()]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        pile.anim_holder_addr(),
        pile.body_holder_addr(),
        animation_model.as_mut_ptr() as usize as u32,
        0,
        1,
    );
    if (fbase.params() >> 17) & 1 == 1 {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            read_f32(crate::platform::rel(DAT_80B2D7C8)) as f64,
            pile.anim_holder_addr(),
            0,
        );
    } else {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            read_f32(crate::platform::rel(DAT_80B2D7CC)) as f64,
            pile.anim_holder_addr(),
            0,
        );
    }

    let spine = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_TEX_SRT, (actor + DaEnGokubutoBigPileUpper::OFFSET_MODEL) as u32, crate::platform::rel(DAT_80B49CAC) as u32));
    pile.set_spine_clip(*spine);
    call6(
        ANM_TEX_SRT_CREATE,
        pile.spine_holder_addr(),
        (model_root.as_ptr() as *const u32) as usize as u32,
        (spine.as_ptr() as *const u32) as usize as u32,
        pile.model_sub_addr(),
        0,
        1,
    );
    let mut spine_model = crate::platform::GuestLocal::new( [pile.spine_clip()]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        pile.spine_holder_addr(),
        pile.body_holder_addr(),
        spine_model.as_mut_ptr() as usize as u32,
        0,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2D7CC)) as f64,
        pile.body_holder_addr(),
        pile.spine_holder_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        read_f32(crate::platform::rel(DAT_80B2D7C8)) as f64,
        pile.spine_holder_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, pile.model_sub_addr());
}

/// Tests whether the second-variant actor is inside the scene's front band.
///
/// The query `0x800954A0` must return non-zero; the actor's `+0xAC` x must lie
/// inside `scene_x - 80.0 .. scene_x + 80.0 + scene_depth`, where the scene is
/// the object pointed to by `0x80429E00`.
///
/// # Original
/// - Ghidra: `FUN_80a6a9c0` at `0x80A6A9C0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a9c0_FUN_80a6a9c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - second-variant actor.
///
/// # Returns
/// `1` inside the band, `0` otherwise.
///
/// # Safety
/// The scene pointer at `0x80429E00` must be live.
///
/// # Confidence
/// medium - the bounds are explicit; the scene object and `0x800954A0` role
/// are inferred from neighbouring code.
pub unsafe fn da_en_gokubuto_big_pile_upper_pre_draw(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    if crate::platform::call1(D_EN_PRE_DRAW, actor as u32) == 0 {
        return 0;
    }
    let scene = platform::read_u32(DAT_80429E00) as usize;
    let scene_view = GokubutoUpperScene::at(scene as usize);
    let x = body.pos().x();
    let centre = scene_view.scene_x();
    let margin = read_f32(crate::platform::rel(DAT_80B2D7E0));
    if x < centre - margin {
        return 0;
    }
    if centre + scene_view.scene_depth() + margin < x {
        return 0;
    }
    1
}

/// Returns the second-variant actor's distance outside a 96-unit band.
///
/// The body is identical to [`gokubuto_big_pile_under_band_distance_80a69600`]; it exists as its own export
/// because the second class table installs a separate callback.
///
/// # Original
/// - Ghidra: `FUN_80a6aa60` at `0x80A6AA60` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6aa60_FUN_80a6aa60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0xAC` x coordinate defines the band centre.
///
/// # Returns
/// The non-negative distance outside the band as an `f64`.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - both branches and the band constant are explicit.
pub unsafe fn gokubuto_big_pile_upper_band_distance_80a6aa60(actor: usize) -> f64 {
    let body = DBaseActor::at(actor);
    let probe = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X) as f64;
    let centre = body.pos().x();
    let band = read_f32(crate::platform::rel(DAT_80B2D7E4));
    let zero = read_f32(crate::platform::rel(DAT_80B2D7CC)) as f64;
    let upper = (centre + band) as f64;
    if probe >= upper {
        (probe - upper) as f32 as f64
    } else {
        let lower = (centre - band) as f64;
        if probe <= lower {
            (lower - probe) as f32 as f64
        } else {
            zero
        }
    }
}

/// Returns the second-variant actor's height above the ground probe.
///
/// Same clamp as [`gokubuto_big_pile_under_height_above_display_center_80a695a0`], but the zero comes from
/// `0x80B2D7CC`.
///
/// # Original
/// - Ghidra: `FUN_80a6aad0` at `0x80A6AAD0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6aad0_FUN_80a6aad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0xB0` height is measured.
///
/// # Returns
/// The non-negative height difference as an `f64`.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the only call and the clamp are explicit.
pub unsafe fn gokubuto_big_pile_upper_depth_below_display_center_80a6aad0(actor: usize) -> f64 {
    let body = DBaseActor::at(actor);
    let probe = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y) as f64;
    let difference = (probe - body.pos().y() as f64) as f32 as f64;
    let zero = read_f32(crate::platform::rel(DAT_80B2D7CC)) as f64;
    if difference < zero {
        zero
    } else {
        difference
    }
}

/// Spawns the second-variant landing/speed effect.
///
/// The second copy of [`gokubuto_big_pile_under_play_sound_2e4_or_2df_80a69670`]; divisors and weights come from
/// `0x80B2D7E8`/`0x80B2D7EC`/`0x80B2D7F0`, effect ids stay `0x2E4`/`0x2DF`.
///
/// # Original
/// - Ghidra: `FUN_80a6ab30` at `0x80A6AB30` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ab30_FUN_80a6ab30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - second-variant actor whose position feeds the effect.
///
/// # Side effects
/// Builds two stack vectors and calls the effect manager at `0x80429D60`.
///
/// # Safety
/// `actor` and the effect manager must be live.
///
/// # Confidence
/// high - the branch, both divisors and both effect ids are explicit.
pub unsafe fn gokubuto_big_pile_upper_play_sound_2e4_or_2df_80a6ab30(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if (fbase.params() >> 0x14) & 1 == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        write_f32(base, call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X));
        GokubutoUpperVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUpperVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_AAD0u32), || gokubuto_big_pile_upper_depth_below_display_center_80a6aad0(actor)) / read_f32(crate::platform::rel(DAT_80B2D7EC)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D7E8)) * ratio) as i32;
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        // 80A6AB90: read before the position conversion.
        let sound = platform::read_u32(DAT_80429D60);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            out.as_mut_ptr() as usize as u32,
            base as u32,
        );
        call5(
            FN_80198FC0,
            sound,
            0x2E4,
            out.as_ptr() as usize as u32,
            (amount as i16) as i32 as u32,
            0,
        );
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        platform::write_u32(base, body.pos().x().to_bits());
        GokubutoUpperVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUpperVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_AA60u32), || gokubuto_big_pile_upper_band_distance_80a6aa60(actor)) / read_f32(crate::platform::rel(DAT_80B2D7F0)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D7E8)) * ratio) as i32;
        if (amount as i16) < 600 {
            let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
            // 80A6AC18: read before the position conversion.
            let sound = platform::read_u32(DAT_80429D60);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                out.as_mut_ptr() as usize as u32,
                base as u32,
            );
            call5(
                FN_80198FC0,
                sound,
                0x2DF,
                out.as_ptr() as usize as u32,
                (amount as i16) as i32 as u32,
                0,
            );
        }
    }
}

/// Spawns the second-variant effect attached to one actor id.
///
/// The second copy of [`gokubuto_big_pile_under_play_sound_2e5_or_2e0_80a697a0`] with ids `0x2E5`/`0x2E0`.
///
/// # Original
/// - Ghidra: `FUN_80a6ac60` at `0x80A6AC60` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ac60_FUN_80a6ac60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose first word is the effect owner id.
///
/// # Side effects
/// Spawns an effect through `0x801995A0`.
///
/// # Safety
/// `actor` and the effect manager must be live.
///
/// # Confidence
/// high - the owner word, both ids and both divisors are explicit.
pub unsafe fn gokubuto_big_pile_upper_play_sound_2e5_or_2e0_80a6ac60(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if (fbase.params() >> 0x14) & 1 == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        write_f32(base, call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X));
        GokubutoUpperVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUpperVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_AAD0u32), || gokubuto_big_pile_upper_depth_below_display_center_80a6aad0(actor)) / read_f32(crate::platform::rel(DAT_80B2D7EC)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D7E8)) * ratio) as i32;
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        // 80A6ACC4: read before the position conversion.
        let owner = platform::read_u32(actor);
        let sound = platform::read_u32(DAT_80429D60);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            out.as_mut_ptr() as usize as u32,
            base as u32,
        );
        call6(
            FN_801995A0,
            sound,
            0x2E5,
            owner,
            out.as_ptr() as usize as u32,
            (amount as i16) as i32 as u32,
            0,
        );
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        platform::write_u32(base, body.pos().x().to_bits());
        GokubutoUpperVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUpperVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_AA60u32), || gokubuto_big_pile_upper_band_distance_80a6aa60(actor)) / read_f32(crate::platform::rel(DAT_80B2D7F0)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D7E8)) * ratio) as i32;
        if (amount as i16) < 600 {
            let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
            // 80A6AD50: read before the position conversion.
            let owner = platform::read_u32(actor);
            let sound = platform::read_u32(DAT_80429D60);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                out.as_mut_ptr() as usize as u32,
                base as u32,
            );
            call6(
                FN_801995A0,
                sound,
                0x2E0,
                owner,
                out.as_ptr() as usize as u32,
                (amount as i16) as i32 as u32,
                0,
            );
        }
    }
}

/// Spawns the second-variant effect pair `0x2E7`/`0x2E2`.
///
/// The third copy of the effect template; only the ids differ from
/// [`gokubuto_big_pile_upper_play_sound_2e5_or_2e0_80a6ac60`].
///
/// # Original
/// - Ghidra: `FUN_80a6aec0` at `0x80A6AEC0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6aec0_FUN_80a6aec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose first word is the effect owner id.
///
/// # Side effects
/// Spawns an effect through `0x801995A0`.
///
/// # Safety
/// `actor` and the effect manager must be live.
///
/// # Confidence
/// high - only the two ids differ from the preceding function.
pub unsafe fn gokubuto_big_pile_upper_play_sound_2e7_or_2e2_80a6aec0(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if (fbase.params() >> 0x14) & 1 == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        write_f32(base, call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X));
        GokubutoUpperVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUpperVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_AAD0u32), || gokubuto_big_pile_upper_depth_below_display_center_80a6aad0(actor)) / read_f32(crate::platform::rel(DAT_80B2D7EC)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D7E8)) * ratio) as i32;
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        // 80A6AF24: read before the position conversion.
        let owner = platform::read_u32(actor);
        let sound = platform::read_u32(DAT_80429D60);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            out.as_mut_ptr() as usize as u32,
            base as u32,
        );
        call6(
            FN_801995A0,
            sound,
            0x2E7,
            owner,
            out.as_ptr() as usize as u32,
            (amount as i16) as i32 as u32,
            0,
        );
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        platform::write_u32(base, body.pos().x().to_bits());
        GokubutoUpperVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUpperVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_AA60u32), || gokubuto_big_pile_upper_band_distance_80a6aa60(actor)) / read_f32(crate::platform::rel(DAT_80B2D7F0)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D7E8)) * ratio) as i32;
        if (amount as i16) < 600 {
            let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
            // 80A6AFB0: read before the position conversion.
            let owner = platform::read_u32(actor);
            let sound = platform::read_u32(DAT_80429D60);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                out.as_mut_ptr() as usize as u32,
                base as u32,
            );
            call6(
                FN_801995A0,
                sound,
                0x2E2,
                owner,
                out.as_ptr() as usize as u32,
                (amount as i16) as i32 as u32,
                0,
            );
        }
    }
}

/// Destroys a second-variant `daikonbouBig` actor.
///
/// Releases the list owner at `+0x5F0`, the three animation holders at
/// `+0x5B8`, `+0x588` and `+0x544`, the model holder at `+0x524`, then calls
/// the base release `0x80095130`. A positive `mode` also frees the actor
/// through `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_80a6b420` at `0x80A6B420` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6b420_FUN_80a6b420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor to release; zero skips the body.
/// * `mode` - positive values free the storage after release.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Destroys every embedded holder and may free the actor.
///
/// # Safety
/// `actor` must be null or a live second-variant actor.
///
/// # Confidence
/// high - every release call and the free guard are explicit.
pub unsafe fn da_en_gokubuto_big_pile_upper_destruct(actor: usize, mode: i32) -> usize {
    let pile = DaEnGokubutoBigPileUpper::at(actor);
    if actor != 0 {
        call2(D_CC_DT, pile.list_owner_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_PAT_DT, pile.anim_holder_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, pile.spine_holder_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, pile.body_holder_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, pile.model_sub_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// Second record-clear teardown; byte-identical to [`s_f_state_virtual_id_da_en_gokubuto_big_pile_under_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a6b6a0` at `0x80A6B6A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6b6a0_FUN_80a6b6a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `mode` - positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and possibly the storage release.
///
/// # Safety
/// `object` must be null or a live object of this family.
///
/// # Confidence
/// high - the guard, the clear and the release are literal.
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_upper_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Third record-clear teardown; byte-identical to [`s_f_state_id_da_en_gokubuto_big_pile_upper_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a6b700` at `0x80A6B700` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6b700_FUN_80a6b700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `mode` - positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and possibly the storage release.
///
/// # Safety
/// `object` must be null or a live object of this family.
///
/// # Confidence
/// high - the guard, the clear and the release are literal.
pub unsafe fn s_f_state_virtual_id_da_en_gokubuto_big_pile_upper_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Returns the class word `0x80353C64`.
///
/// # Original
/// - Ghidra: `FUN_80a6b760` at `0x80A6B760` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6b760_FUN_80a6b760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353C64`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn return_data_80353c64_80a6b760() -> u32 {
    0x8035_3C64
}

/// Returns the class word `0x80353BE4`.
///
/// # Original
/// - Ghidra: `FUN_80a6b770` at `0x80A6B770` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6b770_FUN_80a6b770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353BE4`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn return_data_80353be4_80a6b770() -> u32 {
    0x8035_3BE4
}

/// Walks the `+0x30` owner chain of the daikonbou support object.
///
/// Five unrolled steps invoke the `+0x0C` slot of `owner = *(object + 0x30)`;
/// when all five report zero the function re-enters on the fifth owner. Same
/// shape as [`s_f_state_virtual_id_da_en_gesso_child_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a6b860` at `0x80A6B860` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6b860_FUN_80a6b860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the recursive result.
///
/// # Side effects
/// Invokes the `+0x0C` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must stay valid for the walk.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the slot argument is
/// inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_gokubuto_big_pile_upper_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        step += 1;
        if step == 5 {
            return platform::in_frame(crate::platform::rel(0x80A6_B860u32), || s_f_state_virtual_id_da_en_gokubuto_big_pile_upper_super_id(AgOwnerChainNode::at(current as usize).owner() as usize));
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
    current
}

/// Compares the daikonbou support object's `:`-suffixed name with a candidate.
///
/// Both strings are trimmed at their first `:`, the object name comes from its
/// `+0x20` slot, and the suffixes are compared with `0x802E1AB4`. Same shape as
/// [`s_f_state_id_da_en_gesso_child_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80a6b940` at `0x80A6B940` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6b940_FUN_80a6b940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose `+0x20` slot returns its name.
/// * `name` - candidate C string.
///
/// # Returns
/// `1` when both suffixes compare equal, `0` otherwise.
///
/// # Side effects
/// None beyond the two string walks and the `+0x20` slot.
///
/// # Safety
/// Both name strings must be NUL-terminated; the object vtable must be live.
///
/// # Confidence
/// high - the two trims, the slot and the compare are literal.
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_upper_is_same_name(object: usize, name: usize) -> u32 {
    let mut candidate = name;
    let found = call2(STRRCHR, name as u32, 0x3A) as usize;
    if found != 0 {
        candidate = found + 1;
    }
    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_suffix = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    // observed: the export adds 1 unconditionally, even when the search failed.
    let result = call2(STRCMP, (own_suffix + 1) as u32, candidate as u32);
    (result == 0) as u32
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a6ba00` at `0x80A6BA00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ba00_FUN_80a6ba00.c`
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
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_upper_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a6ba30` at `0x80A6BA30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ba30_FUN_80a6ba30.c`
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
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_upper_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
