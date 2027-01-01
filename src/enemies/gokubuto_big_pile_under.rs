//! `daEnGokubutoBigPileUnder_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DBaseActor, DaEnGokubutoBigPileUnder, FBase, GokubutoUnderVec3};


/// Allocates and constructs the first `daikonbouBig` actor.
///
/// The body allocates `0x6A8` bytes, runs the base actor constructor, installs
/// the temporary base table `0x80305F10`, initialises the model holder at
/// `+0x524` and the two animation holders at `+0x544`/`+0x594`/`+0x5C4`, the
/// list owner at `+0x5F0`, and finally installs the class table
/// `0x80B49884` at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_80a69190` at `0x80A69190` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69190_FUN_80a69190.c`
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
/// high - the allocation size, every store and the final class table are
/// explicit; the class label is inferred from the model bound by
/// [`gokubuto_big_pile_under_bind_model_and_anim_80a69270`].
pub unsafe fn da_en_gokubuto_big_pile_under_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6A8) as usize;
    let pile = DaEnGokubutoBigPileUnder::at(actor as usize);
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
        platform::write_u32(actor + VPTR, crate::platform::rel(DAT_80B49884) as u32);
    }
    actor
}

/// Binds the `daikonbouBig` model to the first-variant actor.
///
/// Loads `g3d/daikonbouBig.brres`, attaches the `daikonbouBig` model and the
/// `spine` node, then sets the default blend weights through `0x80169F80` and
/// `0x80166EF0`. The `+4` flag bit 17 selects the `1.0` or `0.0` weight.
///
/// # Original
/// - Ghidra: `FUN_80a69270` at `0x80A69270` (472 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69270_FUN_80a69270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - first-variant `daikonbouBig` actor from [`da_en_gokubuto_big_pile_under_c_class_init`].
///
/// # Side effects
/// Loads a BRRES archive, binds model/animation holders and writes
/// `+0x540`, `+0x584` and the holder tables.
///
/// # Safety
/// `actor` must be the live actor created by [`da_en_gokubuto_big_pile_under_c_class_init`].
///
/// # Confidence
/// high - every model name, holder offset and call is explicit in the export.
pub unsafe fn gokubuto_big_pile_under_bind_model_and_anim_80a69270(actor: usize) {
    let fbase = FBase::at(actor);
    let pile = DaEnGokubutoBigPileUnder::at(actor);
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
        crate::platform::rel(DAT_80B4986C) as u32,
        crate::platform::rel(DAT_80B49854) as u32,
    );
    pile.set_model(model);
    let model_root = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_MDL, (actor + DaEnGokubutoBigPileUnder::OFFSET_MODEL) as u32, crate::platform::rel(DAT_80B4986C) as u32));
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

    let animation = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_TEX_PAT, (actor + DaEnGokubutoBigPileUnder::OFFSET_MODEL) as u32, crate::platform::rel(DAT_80B4986C) as u32));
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
        read_f32(crate::platform::rel(DAT_80B2D710)) as f64,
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
            read_f32(crate::platform::rel(DAT_80B2D710)) as f64,
            pile.anim_holder_addr(),
            0,
        );
    } else {
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            read_f32(crate::platform::rel(DAT_80B2D714)) as f64,
            pile.anim_holder_addr(),
            0,
        );
    }

    let spine = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_TEX_SRT, (actor + DaEnGokubutoBigPileUnder::OFFSET_MODEL) as u32, crate::platform::rel(DAT_80B4987C) as u32));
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
        read_f32(crate::platform::rel(DAT_80B2D714)) as f64,
        pile.body_holder_addr(),
        pile.spine_holder_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        read_f32(crate::platform::rel(DAT_80B2D714)) as f64,
        pile.spine_holder_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, pile.model_sub_addr());
}

/// Returns the first-variant actor's height above the ground probe.
///
/// `0x800B30E0` supplies a height; the result is `actor + 0xB0` minus that
/// height, clamped to `0.0`. The narrowing through `f32` matches the export.
///
/// # Original
/// - Ghidra: `FUN_80a695a0` at `0x80A695A0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a695a0_FUN_80a695a0.c`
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
pub unsafe fn gokubuto_big_pile_under_height_above_display_center_80a695a0(actor: usize) -> f64 {
    let body = DBaseActor::at(actor);
    let probe = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y) as f64;
    let difference = (body.pos().y() as f64 - probe) as f32 as f64;
    let zero = read_f32(crate::platform::rel(DAT_80B2D714)) as f64;
    if difference < zero {
        zero
    } else {
        difference
    }
}

/// Returns how far the actor is outside a 96-unit horizontal band.
///
/// `0x800B30C0` supplies a probe coordinate. When it lies inside
/// `actor_x +/- 96.0` the result is `0.0`; otherwise the result is the distance
/// to the nearest band edge. The arithmetic is kept in `f32` until the final
/// return, as in the export.
///
/// # Original
/// - Ghidra: `FUN_80a69600` at `0x80A69600` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69600_FUN_80a69600.c`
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
pub unsafe fn gokubuto_big_pile_under_band_distance_80a69600(actor: usize) -> f64 {
    let body = DBaseActor::at(actor);
    let probe = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X) as f64;
    let centre = body.pos().x();
    let band = read_f32(crate::platform::rel(DAT_80B2D72C));
    let zero = read_f32(crate::platform::rel(DAT_80B2D714)) as f64;
    let upper = (centre + band) as f64;
    if probe < upper {
        let lower = (centre - band) as f64;
        if probe <= lower {
            (lower - probe) as f32 as f64
        } else {
            zero
        }
    } else {
        (probe - upper) as f32 as f64
    }
}

/// Spawns the first-variant landing/speed effect.
///
/// While flag bit 20 of `+4` is clear, the effect id is `0x2E4` and the amount
/// is `100.0 * (height / 1728.0)`. When the flag is set, the height difference
/// from [`gokubuto_big_pile_under_band_distance_80a69600`] is divided by `288.0` and effect `0x2DF` is spawned
/// only while the signed 16-bit amount is below `600`.
///
/// # Original
/// - Ghidra: `FUN_80a69670` at `0x80A69670` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69670_FUN_80a69670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position and height feed the effect.
///
/// # Side effects
/// Builds two stack vectors and calls the effect manager at `0x80429D60`.
///
/// # Safety
/// `actor` and the effect manager must be live.
///
/// # Confidence
/// high - the branch, both divisors and both effect ids are explicit; the
/// stack-vector width is inferred from the contiguous locals.
pub unsafe fn gokubuto_big_pile_under_play_sound_2e4_or_2df_80a69670(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if (fbase.params() >> 0x14) & 1 == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        write_f32(base, call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X));
        GokubutoUnderVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUnderVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_95A0u32), || gokubuto_big_pile_under_height_above_display_center_80a695a0(actor)) / read_f32(crate::platform::rel(DAT_80B2D734)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D730)) * ratio) as i32;
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        // 80A696D0: read before the position conversion.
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
        GokubutoUnderVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUnderVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_9600u32), || gokubuto_big_pile_under_band_distance_80a69600(actor)) / read_f32(crate::platform::rel(DAT_80B2D738)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D730)) * ratio) as i32;
        if (amount as i16) < 600 {
            let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
            // 80A69758: read before the position conversion.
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

/// Spawns the first-variant effect attached to one actor id.
///
/// The same branch as [`gokubuto_big_pile_under_play_sound_2e4_or_2df_80a69670`], but the effect call is `0x801995A0`
/// with `*actor` as the owner and ids `0x2E5`/`0x2E0`.
///
/// # Original
/// - Ghidra: `FUN_80a697a0` at `0x80A697A0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a697a0_FUN_80a697a0.c`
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
pub unsafe fn gokubuto_big_pile_under_play_sound_2e5_or_2e0_80a697a0(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if (fbase.params() >> 0x14) & 1 == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        write_f32(base, call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X));
        GokubutoUnderVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUnderVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_95A0u32), || gokubuto_big_pile_under_height_above_display_center_80a695a0(actor)) / read_f32(crate::platform::rel(DAT_80B2D734)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D730)) * ratio) as i32;
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        // 80A69804: read before the position conversion.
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
        GokubutoUnderVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUnderVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_9600u32), || gokubuto_big_pile_under_band_distance_80a69600(actor)) / read_f32(crate::platform::rel(DAT_80B2D738)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D730)) * ratio) as i32;
        if (amount as i16) < 600 {
            let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
            // 80A69890: read before the position conversion.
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

/// Spawns the second first-variant effect pair (`0x2E7`/`0x2E2`).
///
/// Byte-for-byte the same flow as [`gokubuto_big_pile_under_play_sound_2e5_or_2e0_80a697a0`]; only the two effect ids
/// differ. It is the third copy of the same export template.
///
/// # Original
/// - Ghidra: `FUN_80a69a00` at `0x80A69A00` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69a00_FUN_80a69a00.c`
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
pub unsafe fn gokubuto_big_pile_under_play_sound_2e7_or_2e2_80a69a00(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if (fbase.params() >> 0x14) & 1 == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        write_f32(base, call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X));
        GokubutoUnderVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUnderVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_95A0u32), || gokubuto_big_pile_under_height_above_display_center_80a695a0(actor)) / read_f32(crate::platform::rel(DAT_80B2D734)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D730)) * ratio) as i32;
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        // 80A69A64: read before the position conversion.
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
        GokubutoUnderVec3::at(base as usize).set_y(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y));
        GokubutoUnderVec3::at(base as usize).set_z(body.pos().z());

        let ratio = (platform::in_frame(crate::platform::rel(0x80A6_9600u32), || gokubuto_big_pile_under_band_distance_80a69600(actor)) / read_f32(crate::platform::rel(DAT_80B2D738)) as f64) as f32;
        let amount = (read_f32(crate::platform::rel(DAT_80B2D730)) * ratio) as i32;
        if (amount as i16) < 600 {
            let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
            // 80A69AF0: read before the position conversion.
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

/// Disposes the second `daikonbouBig` state record.
///
/// The second-variant registration callback; the body is identical to
/// [`s_f_state_id_da_en_glpole_destruct`] but is installed on the second class table.
///
/// # Original
/// - Ghidra: `FUN_80a6a290` at `0x80A6A290` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a290_FUN_80a6a290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state record; zero is returned without a call.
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
/// high - the body is identical to the first-variant callback.
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_under_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the constant data word `0x80353C64`.
///
/// # Original
/// - Ghidra: `FUN_80a6a350` at `0x80A6A350` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a350_FUN_80a6a350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80353C64`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn return_data_80353c64_80a6a350() -> u32 {
    0x8035_3C64
}

/// Returns the constant data word `0x80353BE4`.
///
/// # Original
/// - Ghidra: `FUN_80a6a360` at `0x80A6A360` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a360_FUN_80a6a360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80353BE4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn return_data_80353be4_80a6a360() -> u32 {
    0x8035_3BE4
}

/// Walks the `+0x30` child chain until a vtable filter accepts a child.
///
/// At each level the object at `node + 0x30` is loaded, its vtable slot
/// `+0x0C` is called, and when that call returns non-zero the *current* node is
/// returned. Otherwise the walk continues from the child. The export unrolls
/// the first five checks and then recurses; folding them into a loop is exact.
///
/// # Original
/// - Ghidra: `FUN_80a6a450` at `0x80A6A450` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a450_FUN_80a6a450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - first node of the chain.
///
/// # Returns
/// The last node whose child was rejected by the filter, or the accepting
/// child's parent.
///
/// # Safety
/// Every `+0x30` link must point to a live object whose first word is a vtable.
///
/// # Confidence
/// medium - the calls are explicit but the receiver is inferred from the
/// register setup; the chain role is unnamed.
pub unsafe fn s_f_state_virtual_id_da_en_gokubuto_big_pile_under_super_id(actor: usize) -> usize {
    let mut node = actor;
    loop {
        let child = AgOwnerChainNode::at(node as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        let filter = platform::read_u32(vtable + 0x0C) as usize;
        if call1(filter, child as u32) != 0 {
            return node;
        }
        node = AgOwnerChainNode::at(node as usize).owner() as usize;
    }
}

/// Compares the state-name suffix after the last `:`.
///
/// Both `name` and the object's own name (vtable slot `+0x20`) are searched
/// for `':'`; the text after the colon is compared with `0x802E1AB4`. A zero
/// result means equal. This is the class-name predicate used by the second
/// variant.
///
/// # Original
/// - Ghidra: `FUN_80a6a530` at `0x80A6A530` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a530_FUN_80a6a530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name.
/// * `name` - candidate full state name.
///
/// # Returns
/// `true` when the suffixes are equal.
///
/// # Safety
/// `object` must expose a live `+0` vtable and `name` must be a C string.
///
/// # Confidence
/// medium - the comparison flow is explicit; the vtable slot and receiver are
/// inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_under_is_same_name(object: usize, name: usize) -> bool {
    let colon = call2(STRRCHR, name as u32, 0x3A) as usize;
    let suffix = if colon != 0 { colon + 1 } else { name };
    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(STRRCHR, own as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Clears a `0x8015F800` record and optionally releases its storage.
///
/// # Original
/// - Ghidra: `FUN_80a6a2f0` at `0x80A6A2F0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a2f0_FUN_80a6a2f0.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_gokubuto_big_pile_under_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a6a5f0` at `0x80A6A5F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a5f0_FUN_80a6a5f0.c`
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
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_under_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a6a620` at `0x80A6A620` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6a620_FUN_80a6a620.c`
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
pub unsafe fn s_f_state_id_da_en_gokubuto_big_pile_under_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
