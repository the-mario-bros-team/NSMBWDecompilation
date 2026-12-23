//! `daEnCannonBullet_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaEnCannonBullet};

/// Model name 'houdai_ball': the first load argument and the lookup key.
const HOUDAI_BALL_NAME: usize = 0x80B3_CB3C;
/// Resource path 'g3d/houdai_ball.brres': the second load argument.
const HOUDAI_BALL_G3D_PATH: usize = 0x80B3_CB24;


/// Normaliser of the `obj_door_shiroboss` state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a31800` at `0x80A31800` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31800_FUN_80a31800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value runs the second callback.
///
/// # Returns
/// The same `descriptor`, as a word.
///
/// # Side effects
/// Resets the name fields through `0x8015F800` and may free through
/// `0x802B9280`.
///
/// # Safety
/// `descriptor` must be writable when non-zero.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal; the
/// body is the same skeleton as [`chorobon_release_state_descriptor_80a35b10`].
pub unsafe fn cannon_bullet_release_state_descriptor_80a31800(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Deleting-destructor forwarder; the first of this block's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80a31920` at `0x80A31920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31920_FUN_80a31920.c`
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
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_cannon_bullet_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`s_f_state_id_da_en_cannon_bullet_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a31950` at `0x80A31950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31950_FUN_80a31950.c`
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
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_en_cannon_bullet_execute_state`]; the hidden operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_cannon_bullet_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Binds the `houdai_ball` model and clip to the actor's holder chain.
///
/// # Original
/// - Ghidra: `FUN_80a313c0` at `0x80A313C0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a313c0_FUN_80a313c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; model holder `+0x524`, resource `+0x540`, animation
///   holder `+0x544`.
///
/// # Side effects
/// Resets the model holder, loads `g3d/houdai_ball.brres` under the name
/// `houdai_ball`, installs the model, binds its `0x20`-byte record and
/// finishes both holder setups.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - every string, size and call argument is literal; the class that owns
/// the binder is not printed, so it is named by its model only.
pub unsafe fn cannon_bullet_bind_houdai_ball_model_80a313c0(this: usize) {
    let cannon = DaEnCannonBullet::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        cannon.model_holder_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(HOUDAI_BALL_NAME) as u32,
        crate::platform::rel(HOUDAI_BALL_G3D_PATH) as u32,
    );
    cannon.set_resource(resource);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(RES_FILE_GET_RES_MDL, (this + DaEnCannonBullet::OFFSET_RESOURCE) as u32, crate::platform::rel(HOUDAI_BALL_NAME) as u32);
    call6(
        MDL_CREATE,
        cannon.anim_holder_addr(),
        record.as_mut_ptr() as u32,
        cannon.model_holder_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, cannon.anim_holder_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, cannon.model_holder_addr());
}

/// Rebuilds the `+0x7C` matrix from the actor position and rotation, then
/// hands it to the `+0x544` holder.
///
/// # Original
/// - Ghidra: `FUN_80a31190` at `0x80A31190` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31190_FUN_80a31190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; position `+0xAC..+0xB4`, rotation `+0x100..+0x104`,
///   matrix at `+0x7C`, holder at `+0x544`.
///
/// # Side effects
/// Builds a 3-float position and 3-halfword rotation block, calls the
/// `0x80064AF0` transform builder and `0x801C0BD0`, feeds the three angles
/// through `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, then applies the matrix and
/// the `+0xDC` offset to the holder.
///
/// # Safety
/// `this` and the holder at `+0x544` must be live.
///
/// # Confidence
/// high - the six loads, the transform call, the three angle setters and the
/// three holder calls are literal; the `+0x7C` block is named a matrix from
/// its address shape and the `0x801C0BD0` use.
pub unsafe fn cannon_bullet_commit_transform_matrix_80a31190(this: usize) {
    let body = DBaseActor::at(this);
    let cannon = DaEnCannonBullet::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    // observed: the three angles are copied to separate stack slots before
    // `0x80064AF0` runs, so the builder cannot clobber them here.
    let heading = rotation[0];
    let pitch = rotation[1];
    let roll = rotation[2];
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

    let mut pitch_block = crate::platform::GuestLocal::new( [pitch]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        pitch_block.as_mut_ptr() as u32,
    );
    let mut heading_block = crate::platform::GuestLocal::new( [heading]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        heading_block.as_mut_ptr() as u32,
    );
    let mut roll_block = crate::platform::GuestLocal::new( [roll]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        roll_block.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, cannon.anim_holder_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, cannon.anim_holder_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, cannon.anim_holder_addr(), 0);
}
