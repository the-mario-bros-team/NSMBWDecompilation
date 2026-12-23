//! `daEnFixationIcicle_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaEnFixationIcicle, FixationIcicleContact};

/// Vtable of daEnFixationIcicle_c, stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B4_7118;
/// Vtable used by the fixation icicle state registered in register_fixation_icicle_states.
const STATE_VTABLE: usize = 0x80B4_73E0;


/// Registers the single `daEnFixationIcicle_c` state.
///
/// The visible name is `Wa...` (truncated); the state uses vtable
/// `0x80B473E0` and callback [`CB_FIXATION_ICICLE`].
///
/// # Original
/// - Ghidra: `FUN_80a5b900` at `0x80A5B900` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b900_FUN_80a5b900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and one link node.
///
/// # Safety
/// Writable BSS/data; the parameter block must be readable.
///
/// # Confidence
/// high - the registration is explicit; the name is truncated.
pub unsafe fn register_fixation_icicle_states() {
    register_state(
        crate::platform::rel(0x80B7_1A78),
        crate::platform::rel(0x80B7_1A88),
        crate::platform::rel(0x80B4_73BC),
        crate::platform::rel(STATE_VTABLE as u32),
        crate::platform::rel(0x80B4_7398),
        crate::platform::rel(CB_FIXATION_ICICLE),
        None,
    );
}

/// Allocates and constructs one `daEnFireSnake_c` actor (size `0x5B8`).
///
/// Observed layout: class vtable `0x80B47118` at `+0x060`, a `0x80069020`
/// model at `+0x524`, an `0x80169CD0` owner at `+0x544`, and an
/// `0x8016A5E0` sub-object at `+0x590` behind a `0x803295D8`/`0x80329578`
/// pair.
///
/// # Original
/// - Ghidra: `FUN_80a5b1e0` at `0x80A5B1E0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b1e0_FUN_80a5b1e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size, vtable and every field are explicit.
pub unsafe fn alloc_fire_snake_actor() -> usize {
    let base = call1(F_BASE_NW, 0x5B8) as usize;
    let base_icicle = DaEnFixationIcicle::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
        call1(D_HEAP_ALLOCATOR_CT, base_icicle.model_holder_addr());
        base_icicle.set_model(0);
        call1(MDL_CT, base_icicle.holder_addr());
        platform::write_u32(base_icicle.anim_holder_addr() as usize, 0x8032_95D8);
        base_icicle.set_unk_588(0);
        base_icicle.set_unk_58c(0);
        call1(M_ALLOCATOR_CT, base_icicle.unk_590_addr());
        platform::write_u32(base_icicle.anim_holder_addr() as usize, 0x8032_9578);
        base_icicle.set_unk_5ac(0);
    }
    base
}

/// FireSnake contact callback: forwards to the other actor's vtable.
///
/// The contact record's `+4` word is the other actor. Its class vtable slot
/// `+0x3F0` is queried first; when that returns zero, slot `+0x3F4` is called
/// with `(other, self, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80a5b420` at `0x80A5B420` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b420_FUN_80a5b420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the FireSnake actor receiving the contact.
/// * `contact` - contact record; `+4` is the other actor.
///
/// # Side effects
/// May run two virtual methods on the other actor.
///
/// # Safety
/// `contact + 4` must point at a live actor with a live vtable. The export has
/// no null check on that actor.
///
/// # Confidence
/// high - the two vtable slots and the argument order are explicit.
pub unsafe fn fixation_icicle_contact_vslot3f0_else_3f4_80a5b420(actor: usize, contact: usize) {
    let contact_view = FixationIcicleContact::at(contact);
    let other = contact_view.other() as usize;
    let vtable = platform::read_u32(other + VPTR) as usize;
    // observed: the export dereferences `other` without a null test.
    if call1(platform::read_u32(vtable + 0x3F0) as usize, other as u32) == 0 {
        call3(
            platform::read_u32(vtable + 0x3F4) as usize,
            other as u32,
            actor as u32,
            0,
        );
    }
}

/// Rebuilds the FireSnake model matrix from its position and angles.
///
/// The position at `+0xAC..+0xB4` and the angle triple at `+0x100..+0x104`
/// are rotated through `0x80064AF0`; `0x801C0BD0` builds the matrix at `+0x7C`;
/// `0x8016EDD0` applies the middle angle, `0x8016ECB0` the first and
/// `0x8016EEF0` the third. The holder at `+0x544` then receives the matrix and
/// the vector at `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_80a5b620` at `0x80A5B620` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b620_FUN_80a5b620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - FireSnake actor with matrix storage at `+0x7C`.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and commits it to the holder at `+0x544`.
///
/// # Safety
/// The actor, its angle triple and the holder must be valid.
///
/// # Confidence
/// high - the same flow is already translated as the first half of
/// [`clampy_commit_body_matrix_and_snapshot_nodes_80a00940`]; every call and store is explicit.
pub unsafe fn fixation_icicle_rebuild_model_matrix_80a5b620(actor: usize) {
    let body = DBaseActor::at(actor);
    let icicle = DaEnFixationIcicle::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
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
    call4_f64x3(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        body.matrix_addr(),
    );

    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, icicle.holder_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, icicle.holder_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, icicle.holder_addr(), 0);
}

/// Loads the `obj_turara_kotei` model and binds its body/damage animations.
///
/// The body re-initialises the model holder at `+0x524`, allocates
/// `obj_turara_kotei`/`g3d/obj_turara_kotei.brres`, selects the two clip
/// tables by the variant word at `+0x5B0`, binds them into `+0x544` and
/// `+0x584`, and finishes the model setup.
///
/// # Original
/// - Ghidra: `FUN_80a5b700` at `0x80A5B700` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b700_FUN_80a5b700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - FireSnake actor with the model at `+0x540` and the variant at
///   `+0x5B0` (the last word of the `0x5B8`-byte object).
///
/// # Side effects
/// Allocates/loads one model, rebinds two animation holders and writes the
/// model pointer at `+0x540`.
///
/// # Safety
/// The actor's model/animation holders must be unbound or valid, and the
/// variant word must index the two clip tables.
///
/// # Confidence
/// high - the model name, path, variant indexing and every bind call are
/// explicit; the class label comes from the adjacent `daEnFireSnake_c` table.
pub unsafe fn fixation_icicle_bind_turara_model_and_anims_80a5b700(actor: usize) {
    let icicle = DaEnFixationIcicle::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        icicle.model_holder_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_OBJ_TURARA_KOTEI_80B47104) as u32,
        crate::platform::rel(STR_G3D_TURARA_KOTEI_80B470E8) as u32,
    ) as usize;
    icicle.set_model(model as u32);

    let variant = icicle.variant() as usize;
    let body_clip = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnFixationIcicle::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(PTR_TURARA_KOTEI_BODY_80B470D8) + variant * 4),
    ) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    call6(
        MDL_CREATE,
        icicle.holder_addr(),
        body_slot.as_mut_ptr() as u32,
        icicle.model_holder_addr(),
        0x224,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, icicle.holder_addr());

    let damage_clip = call2(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        (actor + DaEnFixationIcicle::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(PTR_TURARA_KOTEI_DAMAGE_80B470E0) + variant * 4),
    ) as usize;
    let mut first_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut second_slot = crate::platform::GuestLocal::new( [damage_clip as u32]);
    call6(
        ANM_TEX_SRT_CREATE,
        icicle.anim_holder_addr(),
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        icicle.model_holder_addr(),
        0,
        1,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [damage_clip as u32]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        icicle.anim_holder_addr(),
        icicle.holder_addr(),
        clip_slot.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(DAT_80B2D09C)) as f64,
        icicle.holder_addr(),
        icicle.anim_holder_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        platform::read_f32(crate::platform::rel(DAT_80B2D0B8)) as f64,
        icicle.anim_holder_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, icicle.model_holder_addr());
}

/// Registration callback used by the `daEnFixationIcicle_c` state table.
///
/// Identical to [`release_object_and_free_80a7cf70`] and [`s_f_state_virtual_id_da_en_ibaramushi_destruct`]: the state is cleared
/// through `0x8015F800`, and a positive mode runs the extra dispose helper.
///
/// # Original
/// - Ghidra: `FUN_80a5ba10` at `0x80A5BA10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ba10_FUN_80a5ba10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record; zero is returned unchanged.
/// * `mode` - positive values run `0x802B9280`.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - the flow is explicit and the state table names this callback.
pub unsafe fn fixation_icicle_state_dtor_80a5ba10(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5bb30` at `0x80A5BB30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5bb30_FUN_80a5bb30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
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
pub unsafe fn s_f_state_id_da_en_fixation_icicle_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5bb60` at `0x80A5BB60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5bb60_FUN_80a5bb60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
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
pub unsafe fn s_f_state_id_da_en_fixation_icicle_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
