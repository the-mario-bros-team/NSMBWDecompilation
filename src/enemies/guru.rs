//! `daEnGuru_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnGuru};

/// Module data at `0x80B2_DA20`.
const F32_80B2DA20: usize = 0x80B2_DA20;
/// Module data at `0x80B2_DA24`.
const F32_80B2DA24: usize = 0x80B2_DA24;
/// Module data at `0x80B2_DA28`.
const F32_80B2DA28: usize = 0x80B2_DA28;
/// Module data at `0x80B2_DA2C`.
const F32_80B2DA2C: usize = 0x80B2_DA2C;


/// `daEnGuru_c` `rotate` clip binder.
///
/// Looks the `rotate` clip up on the model handle at `+0x540`, attaches it to
/// the `+0x584` rotate object with the body holder at `+0x544`, then applies
/// the two blend rates `0x80B2DA1C` and `0x80B2DA0C`.
///
/// # Original
/// - Ghidra: `FUN_80a6e930` at `0x80A6E930` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e930_FUN_80a6e930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x5D8` `guru` actor built by [`da_en_guru_c_class_init`].
///
/// # Side effects
/// Reads the model at `+0x540`, writes the clip pair into a stack slot bound to
/// `+0x544`/`+0x584`, and starts two animation blends.
///
/// # Safety
/// The actor and its model/animation holders must be valid.
///
/// # Confidence
/// high - the clip name, the three holders and the four calls are explicit.
pub unsafe fn da_en_guru_initialize_state_roll(actor: usize) {
    // observed: only word 0 of the five-word slot is initialised before the
    // attach call; the rest is stack padding in the original frame.
    let mut clip_slot = crate::platform::GuestLocal::new( [0u32; 5]);
    clip_slot[0] = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnGuru::OFFSET_UNK_540) as u32, crate::platform::rel(STR_ROTATE) as u32);

    call4(
        ANM_CHR_SET_ANM,
        (actor + DaEnGuru::OFFSET_UNK_584) as u32,
        (actor + DaEnGuru::OFFSET_UNK_544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2DA1C)) as f64,
        (actor + DaEnGuru::OFFSET_UNK_544) as u32,
        (actor + DaEnGuru::OFFSET_UNK_584) as u32,
    );
    call2_f64(BANM_SET_RATE, read_f32(crate::platform::rel(DAT_80B2DA0C)) as f64, (actor + DaEnGuru::OFFSET_UNK_584) as u32);
}

/// `daEnGuru_c` per-frame step: advance the rotate animation and the angle.
///
/// Calls the `+0x1C` update slot of the `+0x544` holder, adds the signed
/// 16-bit turn rate at `+0x5D4` to the angle at `+0x104`, then hands over to
/// the untranslated orientation routine `0x80A6EA20`.
///
/// # Original
/// - Ghidra: `FUN_80a6e9c0` at `0x80A6E9C0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e9c0_FUN_80a6e9c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `guru` actor.
///
/// # Side effects
/// Advances the animation, wraps the angle in 16-bit arithmetic, and updates
/// the model orientation through `0x80A6EA20`.
///
/// # Safety
/// The holder's vtable must be valid; `0x80A6EA20` dereferences the actor.
///
/// # Confidence
/// high - the call, the `i16` add and the tail call are explicit.
pub unsafe fn da_en_guru_execute_state_roll(actor: usize) {
    let guru = DaEnGuru::at(actor);
    let vtable = guru.unk_544() as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + DaEnGuru::OFFSET_UNK_544) as u32);

    // observed: the turn rate is a signed 16-bit angle increment.
    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16).wrapping_add(guru.unk_5d4());
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle) as i16);

    // unknown: 0x80A6EA20 converts the angle to a model matrix but its export
    // has removed blocks and GQR artefacts, so it is called by address.
    call1(crate::platform::rel(FN_80A6EA20), actor as u32);
}


/// Allocates and constructs one `guru`-model actor (size `0x5D8`).
///
/// The class vtable is `0x80B4A870`. The actor uses the same
/// `+0x524/+0x540/+0x544/+0x584` holder layout as the `bakubaku` block:
/// model holder at `+0x524`, model handle at `+0x540`, animation holder at
/// `+0x544`, and the animation/rotate object at `+0x584`.
///
/// # Original
/// - Ghidra: `FUN_80a6e4d0` at `0x80A6E4D0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e4d0_FUN_80a6e4d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocation size and class vtable are constants.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x5D8` bytes and writes the class vtable plus the embedded
/// holders.
///
/// # Safety
/// The allocator and the sub-object constructors must be callable.
///
/// # Confidence
/// high - allocation size, vtable and every sub-object call are explicit.
pub unsafe fn da_en_guru_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x5D8) as usize;
    let guru = DaEnGuru::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(VTABLE_GURU));
        call1(D_HEAP_ALLOCATOR_CT, guru.unk_524_addr());
        guru.set_unk_540(0);
        call1(MDL_CT, (base + DaEnGuru::OFFSET_UNK_544) as u32);
        call1(FANM_CT, (base + DaEnGuru::OFFSET_UNK_584) as u32);
        guru.set_unk_584(crate::platform::rel(VTABLE_GURU_ROTATE));
    }
    base
}

/// Builds the `guru` model and binds its `rotate` clip.
///
/// Observed assets: archive `g3d/guru.brres`, model `guru`, and animation
/// `rotate`. The model is stored at `+0x540`, bound to the `+0x544` holder,
/// and the clip is attached to the `+0x584` rotate object through
/// `0x801650D0`.
///
/// # Original
/// - Ghidra: `FUN_80a6e680` at `0x80A6E680` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e680_FUN_80a6e680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `guru` actor with an initialised `+0x524` holder.
///
/// # Side effects
/// Loads one brres, binds one model and one clip, and writes
/// `+0x540/+0x544/+0x584`.
///
/// # Safety
/// The actor, the archive manager at `0x8042A038` and the holder must be
/// valid.
///
/// # Confidence
/// high - asset strings, holder offsets and every call are explicit.
pub unsafe fn guru_bind_model_and_rotate_clip_80a6e680(actor: usize) {
    let guru = DaEnGuru::at(actor);
    // observed: reset the model holder at +0x524.
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        guru.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_GURU) as u32,
        crate::platform::rel(STR_G3D_GURU) as u32,
    );
    guru.set_unk_540(model);

    let body = call2(RES_FILE_GET_RES_MDL, (actor + DaEnGuru::OFFSET_UNK_540) as u32, crate::platform::rel(STR_GURU) as u32);
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        MDL_CREATE,
        (actor + DaEnGuru::OFFSET_UNK_544) as u32,
        body_slot.as_mut_ptr() as u32,
        guru.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (actor + DaEnGuru::OFFSET_UNK_544) as u32);

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnGuru::OFFSET_UNK_540) as u32, crate::platform::rel(STR_ROTATE) as u32);
    let mut body_pair = crate::platform::GuestLocal::new( [body]);
    let mut clip_pair = crate::platform::GuestLocal::new( [clip]);
    call5(
        ANM_CHR_CREATE,
        (actor + DaEnGuru::OFFSET_UNK_584) as u32,
        body_pair.as_mut_ptr() as u32,
        clip_pair.as_mut_ptr() as u32,
        guru.unk_524_addr(),
        0,
    );

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, guru.unk_524_addr());
}

/// Shared state-object release callback (first of three copies).
///
/// The body only calls the state destructor `0x8015F800(state, 0)` and, when
/// `mode` is positive, the optional teardown `0x802B9280(state)`.
///
/// # Original
/// - Ghidra: `FUN_80a6ed10` at `0x80A6ED10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ed10_FUN_80a6ed10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; `0` is passed through untouched.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`, and `0x802B9280` when `mode > 0`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_gura_rock_destruct`], which wave 13 tied to three state
/// registrations.
pub unsafe fn guru_state_dtor_80a6ed10(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second copy of the `0x802DCBFC` state-destructor forwarder in this block.
///
/// # Original
/// - Ghidra: `FUN_80a6ee30` at `0x80A6EE30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ee30_FUN_80a6ee30.c`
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
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_guru_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Third copy of the `0x802DCBFC` state-destructor forwarder in this block.
///
/// # Original
/// - Ghidra: `FUN_80a6ee60` at `0x80A6EE60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ee60_FUN_80a6ee60.c`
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
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_guru_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 125k. `0x80A6EA20` 72/32 unit platform offsets --------------------------

/// Publishes the horizontal platform offsets around the actor heading.
///
/// `+0x164/+0x168` is the heading direction at radius `72` with a `-3` bias on
/// the second component only; `+0x5BC/+0x5C0` is the outer point and
/// `+0x5C8/+0x5CC` the inner point at radius `32`. Nothing writes z.
///
/// # Original
/// - Ghidra: `FUN_80a6ea20` at `0x80A6EA20` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ea20_FUN_80a6ea20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the platform actor; `+0x104` the `s16` heading, `+0x0AC/0x0B0` the
///   position.
///
/// # Side effects
/// Writes the four offset words and the four point words.
///
/// # Safety
/// None beyond `this`: the body only reads its own fields.
///
/// # Confidence
/// high - the `72`/`32` radii and the `-3` bias are literal; the `f31` park is
/// cosmetic and is folded into one `cos`/`sin` pair here.
pub unsafe fn guru_set_cc_offset_and_points_from_angle_80a6ea20(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let guru = DaEnGuru::at(this);
    let heading = body.angle().z();
    let angle = (heading as u16) as f32 * read_f32(crate::platform::rel(F32_80B2DA20));
    let cos = w141_cos16(angle);
    let sin = w141_sin16(angle);

    let outer = read_f32(crate::platform::rel(F32_80B2DA24));
    act.cc().set_unk_1c(outer * cos);
    act.cc().set_unk_20(outer * sin - read_f32(crate::platform::rel(F32_80B2DA28)));
    guru.set_unk_5bc(body.pos().x() + outer * cos);
    guru.set_unk_5c0(body.pos().y() + outer * sin);

    let inner = read_f32(crate::platform::rel(F32_80B2DA2C));
    guru.set_unk_5c8(body.pos().x() + inner * cos);
    guru.set_unk_5cc(body.pos().y() + inner * sin);
}
