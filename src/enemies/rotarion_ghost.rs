//! `daEnRotarionGhost_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnRotarionGhost, RotarionGhostProbe};

/// Module data at `0x80B6_4058`.
const STR_80B64058: usize = 0x80B6_4058;
/// Module data at `0x80B3_14D8`.
const FLOAT_80B314D8: usize = 0x80B3_14D8;
/// Module data at `0x80B3_14D4`.
const FLOAT_80B314D4: usize = 0x80B3_14D4;
/// Module data at `0x80B3_14C4`.
const FLOAT_80B314C4: usize = 0x80B3_14C4;
/// Module data at `0x80B3_14E0`.
const FLOAT_80B314E0: usize = 0x80B3_14E0;
/// Module data at `0x8037_7C48`.
const WORD_80377C48: usize = 0x8037_7C48;
/// Module data at `0x80B6_404C`.
const STR_80B6404C: usize = 0x80B6_404C;
/// Module data at `0x80B6_4038`.
const STR_80B64038: usize = 0x80B6_4038;
/// Module data at `0x80B6_3FB0`.
const TBL_80B63FB0: usize = 0x80B6_3FB0;
/// Module data at `0x80B6_4014`.
const TBL_80B64014: usize = 0x80B6_4014;
/// Module data at `0x80B3_14CC`.
const FLOAT_80B314CC: usize = 0x80B3_14CC;
/// Module data at `0x80B6_4054`.
const STR_80B64054: usize = 0x80B6_4054;
/// Module data at `0x80B3_1488`.
const DATA_80B31488: usize = 0x80B3_1488;
/// Module data at `0x80B3_148C`.
const DATA_80B3148C: usize = 0x80B3_148C;


/// Places the actor on the marked point and replies the tail clip.
///
/// # Original
/// - Ghidra: `FUN_80af7330` at `0x80AF7330` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7330_FUN_80af7330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; marked-point index `+0x7E4`, tail holder `+0x664`.
///
/// # Side effects
/// Copies the marked world position into `+0xAC`/`+0xB0`, binds
/// `Wm_en_teresatail` through the `+0x664` slot `+0xA0`, runs
/// [`rotarion_ghost_turn_toward_nearest_player_80af7240`] and steps the `+0x544` holder.
///
/// # Safety
/// The manager returned by `0x80162590` and the `+0x664` holder must be
/// valid when present.
///
/// # Confidence
/// medium - the index, the clip name and the slot offsets are literal; the
/// `0x80162590` manager identity is not established.
pub unsafe fn da_en_rotarion_ghost_execute_state_rotetion_move(this: usize) {
    let rotarion_ghost = DaEnRotarionGhost::at(this);
    let manager = crate::platform::call1(F_BASE_GET_CONNECT_PARENT, this as u32);
    if manager != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call3(
            crate::platform::rel(EN88_FN_80732AD0),
            manager,
            rotarion_ghost.unk_7e4(),
            position.as_mut_ptr() as u32,
        );
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(position[0]));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(position[1]));
    }
    let holder_vtable = rotarion_ghost.unk_664() as usize;
    let bind_tail = platform::read_u32(holder_vtable + 0xA0) as usize;
    call6(
        bind_tail,
        (this + DaEnRotarionGhost::OFFSET_UNK_664) as u32,
        crate::platform::rel(STR_80B64058) as u32,
        0,
        (this + DaEnRotarionGhost::OFFSET_UNK_7CC) as u32,
        0,
        0,
    );
    platform::in_frame(crate::platform::rel(0x80AF_7240u32), || rotarion_ghost_turn_toward_nearest_player_80af7240(this));
    release_via_slot(rotarion_ghost.unk_544_addr() as usize, 0x1C);
}


/// Registers the single `daEnRotarionGhost_c` state, `Rot...` (a truncated
/// rotation state), with vtable `0x80B64358` and callback `0x80AF7630`.
///
/// # Original
/// - Ghidra: `FUN_80af7520` at `0x80AF7520` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7520_FUN_80af7520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and link node.
///
/// # Safety
/// Writable BSS/data and readable parameter block/name string.
///
/// # Confidence
/// high - one `daEnRotarionGhost_c::StateID_*` string; the suffix is truncated.
pub unsafe fn register_rotarion_ghost_states() {
    register_state(
        crate::platform::rel(0x80B7_7BE0),
        crate::platform::rel(0x80B7_7BF0),
        crate::platform::rel(0x80B6_432C), // StateID_Rot (truncated)
        crate::platform::rel(0x80B6_4358),
        crate::platform::rel(0x80B6_4308),
        crate::platform::rel(0x80AF_7630),
        None,
    );
}

// ---------------------------------------------------------------------------
// 13c. Per-state callbacks installed by already-translated state tables.
// ---------------------------------------------------------------------------

/// `daEnRotarionGhost_c` state callback.
///
/// Installed by [`register_rotarion_ghost_states`] at `0x80AF7520`.
///
/// # Original
/// - Ghidra: `FUN_80af7630` at `0x80AF7630` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7630_FUN_80af7630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the callback shape is identical to the other translated tables.
pub unsafe fn s_f_state_virtual_id_da_en_rotarion_ghost_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Deleting-destructor forwarder of the `daEnRotarionGhost_c` block.
///
/// # Original
/// - Ghidra: `FUN_80af7750` at `0x80AF7750` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7750_FUN_80af7750.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_rotarion_ghost_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the `daEnRotarionGhost_c` deleting-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80af7780` at `0x80AF7780` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7780_FUN_80af7780.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_rotarion_ghost_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Releases both animation holders and reports success.
///
/// # Original
/// - Ghidra: `FUN_80af6840` at `0x80AF6840` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6840_FUN_80af6840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; holders at `+0x544` and `+0x584`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls vtable slot `+0x14` of both holders with the holder as `this`.
///
/// # Safety
/// Both holders must be bound and carry a callable `+0x14` slot.
///
/// # Confidence
/// high - both receiver registers and both slot offsets are printed.
pub unsafe fn rotarion_ghost_release_members_544_584_80af6840(this: usize) -> u32 {
    let rotarion_ghost = DaEnRotarionGhost::at(this);
    release_via_slot(rotarion_ghost.unk_544_addr() as usize, 0x14);
    release_via_slot(rotarion_ghost.unk_584_addr() as usize, 0x14);
    1
}

/// Registers a fifteen-word ground-effect record at the actor position.
///
/// The record is `{0, x, y - 4.0, z, 1.2, 1.2, 1.2, 0.0 x 8}`; the three
/// `1.2` words are the record's scale and the eight zeroes its speed.
///
/// # Original
/// - Ghidra: `FUN_80af6b50` at `0x80AF6B50` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6b50_FUN_80af6b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; position `+0xAC..+0xB4`, layer at `+0x484`.
///
/// # Returns
/// The word returned by `0x800B8700`.
///
/// # Side effects
/// Calls `0x800B8700` and arms the record with `0x802DCA98` for `0x3C`
/// frames.
///
/// # Safety
/// `this` and the `+0x484` collision layer must be valid.
///
/// # Confidence
/// high - every field value, the `0x3C` lifetime and the callback are literal.
pub unsafe fn rotarion_ghost_create_ice_80af6b50(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let rotarion_ghost = DaEnRotarionGhost::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[0] = 0;
    record[1] = body.pos().x().to_bits();
    record[2] = (body.pos().y() - read_f32(crate::platform::rel(FLOAT_80B314D8))).to_bits();
    record[3] = body.pos().z().to_bits();
    record[4] = platform::read_u32(crate::platform::rel(FLOAT_80B314D4));
    record[5] = platform::read_u32(crate::platform::rel(FLOAT_80B314D4));
    record[6] = platform::read_u32(crate::platform::rel(FLOAT_80B314D4));
    for word in record.iter_mut().skip(7) {
        *word = platform::read_u32(crate::platform::rel(FLOAT_80B314C4));
    }
    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        rotarion_ghost.unk_484_addr(),
        record.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        record.as_mut_ptr() as u32,
        crate::platform::rel(EN88_FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// Rebuilds the two holder transforms from the actor's position and angles.
///
/// The first holder `+0x544` gets the matrix at `+0x7C` built from
/// `+0xAC..+0xB4` and the three halfword angles at `+0x100..+0x104`; the
/// second holder `+0x584` gets a copy built from the first holder's slot-3
/// output (`+0x7CC..+0x7D4`) lowered by `24.0`. Both outputs are also stored
/// at `+0x7CC`/`+0x7D8`.
///
/// # Original
/// - Ghidra: `FUN_80af6cd0` at `0x80AF6CD0` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6cd0_FUN_80af6cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; holders `+0x544`/`+0x584`, two transform records.
///
/// # Side effects
/// Writes the `+0x7C` matrix, both holders, and `+0x7CC..+0x7E0`.
///
/// # Safety
/// Both holders must be bound and the animation state readable.
///
/// # Confidence
/// medium - every call and offset is literal; the roles of the holder
/// setters `0x8016A220`/`0x8016A1A0` are inferred from their call order.
pub unsafe fn rotarion_ghost_rebuild_holder_matrices_80af6cd0(this: usize) {
    let body = DBaseActor::at(this);
    let rotarion_ghost = DaEnRotarionGhost::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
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
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, rotarion_ghost.unk_544_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, rotarion_ghost.unk_544_addr(), body.scale().addr);
    call2(EN88_FN_8016A220, rotarion_ghost.unk_544_addr(), 0);
    call2(SCN_LEAF_CALC, rotarion_ghost.unk_544_addr(), 0);
    call1(BMDL_GET_RES_MDL, rotarion_ghost.unk_544_addr());

    // observed 0x80168180 fills a 12-word matrix; the translation words are
    // 3/7/11 (`0x80AF6DBC lfs 0x64(r1)` from base `r1+0x38`).
    let mut out = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        rotarion_ghost.unk_544_addr(),
        3,
        out.as_mut_ptr() as u32,
    );
    rotarion_ghost.set_unk_7cc(f32::from_bits(out[3]));
    rotarion_ghost.set_unk_7d0(f32::from_bits(out[7]));
    rotarion_ghost.set_unk_7d4(f32::from_bits(out[11]));

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        rotarion_ghost.unk_544_addr(),
        0,
        out.as_mut_ptr() as u32,
    );
    rotarion_ghost.set_unk_7d8(out[3]);
    rotarion_ghost.set_unk_7dc(out[7]);
    rotarion_ghost.set_unk_7e0(out[11]);

    let mut position = crate::platform::GuestLocal::new( [
        rotarion_ghost.unk_7cc(),
        rotarion_ghost.unk_7d0(),
        rotarion_ghost.unk_7d4() - read_f32(crate::platform::rel(FLOAT_80B314E0)),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        angle.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, rotarion_ghost.unk_584_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, rotarion_ghost.unk_584_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, rotarion_ghost.unk_584_addr(), 0);
}

/// Binds the `teresa`, `fog` and `Wm_en_teresatail` layers to the actor.
///
/// The variant index is `+0x7E4 % 9`. The first animation layer at `+0x544`
/// uses the per-variant clip names from `0x80B63FB0`/`0x80B64014`; the second
/// at `+0x584` and the material layer at `+0x790` both use `fog`. All three
/// blends are set to `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80af6ed0` at `0x80AF6ED0` (572 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6ed0_FUN_80af6ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`lwz r8,0x7E4(r3)`).
///
/// # Arguments
/// * `actor` - the teresa actor; the incoming `r3`.
///
/// # Side effects
/// Allocates `g3d/teresa.brres`, binds three animation holders, the nine
/// per-variant clips and the `fog` material.
///
/// # Safety
/// The model holder and every animation holder must be writable.
///
/// # Confidence
/// medium - every call, name and field is literal; the three binder signatures
/// are inferred from their call shapes.
pub unsafe fn rotarion_ghost_bind_models_and_anims_80af6ed0(actor: usize) {
    let rotarion_ghost = DaEnRotarionGhost::at(actor);
    let variant = (rotarion_ghost.unk_7e4() % 9) as usize;

    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        rotarion_ghost.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(WORD_80377C48 as usize),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(DAT_8042A038) + 4) as u32,
        crate::platform::rel(STR_80B6404C) as u32,
        crate::platform::rel(STR_80B64038) as u32,
    );
    rotarion_ghost.set_unk_540(model);

    let clip_name = platform::read_u32(crate::platform::rel(TBL_80B63FB0) + variant * 4);
    let animation = call2(RES_FILE_GET_RES_MDL, (actor + DaEnRotarionGhost::OFFSET_UNK_540) as u32, clip_name);
    let mut animation_word = crate::platform::GuestLocal::new( [animation]);
    call6(
        MDL_CREATE,
        rotarion_ghost.unk_544_addr(),
        animation_word.as_mut_ptr() as u32,
        rotarion_ghost.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, rotarion_ghost.unk_544_addr());

    let animation_name = platform::read_u32(crate::platform::rel(TBL_80B64014) + variant * 4);
    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnRotarionGhost::OFFSET_UNK_540) as u32, animation_name);
    let mut front = crate::platform::GuestLocal::new( [animation]);
    let mut back = crate::platform::GuestLocal::new( [clip]);
    call5(
        ANM_CHR_CREATE,
        rotarion_ghost.unk_5c4_addr(),
        front.as_mut_ptr() as u32,
        back.as_mut_ptr() as u32,
        rotarion_ghost.unk_524_addr(),
        0,
    );
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        rotarion_ghost.unk_5c4_addr(),
        rotarion_ghost.unk_544_addr(),
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B314CC)) as f64,
        rotarion_ghost.unk_544_addr(),
        rotarion_ghost.unk_5c4_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B314CC)) as f64,
        rotarion_ghost.unk_5c4_addr(),
    );

    let fog_animation = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnRotarionGhost::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_80B64054) as u32,
    );
    let mut fog_word = crate::platform::GuestLocal::new( [fog_animation]);
    call6(
        MDL_CREATE,
        rotarion_ghost.unk_584_addr(),
        fog_word.as_mut_ptr() as u32,
        rotarion_ghost.unk_524_addr(),
        0x224,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, rotarion_ghost.unk_584_addr());

    let fog_clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnRotarionGhost::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_80B64054) as u32,
    );
    let mut front = crate::platform::GuestLocal::new( [fog_animation]);
    let mut back = crate::platform::GuestLocal::new( [fog_clip]);
    call5(
        ANM_CHR_CREATE,
        rotarion_ghost.unk_5fc_addr(),
        front.as_mut_ptr() as u32,
        back.as_mut_ptr() as u32,
        rotarion_ghost.unk_524_addr(),
        0,
    );
    let mut clip_word = crate::platform::GuestLocal::new( [fog_clip]);
    call4(
        ANM_CHR_SET_ANM,
        rotarion_ghost.unk_5fc_addr(),
        rotarion_ghost.unk_584_addr(),
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B314CC)) as f64,
        rotarion_ghost.unk_584_addr(),
        rotarion_ghost.unk_5fc_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B314CC)) as f64,
        rotarion_ghost.unk_5fc_addr(),
    );

    let material = call2(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        (actor + DaEnRotarionGhost::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_80B64054) as u32,
    );
    let mut animation_arg = crate::platform::GuestLocal::new( [fog_animation]);
    let mut material_arg = crate::platform::GuestLocal::new( [material]);
    call6(
        ANM_TEX_SRT_CREATE,
        rotarion_ghost.unk_790_addr(),
        animation_arg.as_mut_ptr() as u32,
        material_arg.as_mut_ptr() as u32,
        rotarion_ghost.unk_524_addr(),
        0,
        1,
    );
    let mut material_word = crate::platform::GuestLocal::new( [material]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        rotarion_ghost.unk_790_addr(),
        rotarion_ghost.unk_584_addr(),
        material_word.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B314CC)) as f64,
        rotarion_ghost.unk_584_addr(),
        rotarion_ghost.unk_790_addr(),
    );

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, rotarion_ghost.unk_524_addr());
}

/// Reports `1` once the side-change probe has fired and clears `+0x7F0`.
///
/// # Original
/// - Ghidra: `FUN_80af7110` at `0x80AF7110` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7110_FUN_80af7110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; latch at `+0x7F0`.
///
/// # Returns
/// `1` when the latch was cleared or was already clear, otherwise `0`.
///
/// # Side effects
/// Calls the probe `0x80097B30` and clears the halfword at `+0x7F0`.
///
/// # Safety
/// `this` must be live and the probe data at `0x80B31488` readable.
///
/// # Confidence
/// high - the test, the clearing store and both returns are literal; only the
/// probe's name is unknown.
pub unsafe fn rotarion_ghost_check_and_clear_side_latch_80af7110(this: usize) -> u32 {
    let rotarion_ghost = DaEnRotarionGhost::at(this);
    if rotarion_ghost.unk_7f0() != 0 {
        let hit = call3(
            FN_80097B30,
            this as u32,
            crate::platform::rel(DATA_80B31488) as u32,
            crate::platform::rel(DATA_80B3148C) as u32,
        );
        if hit != 0 {
            rotarion_ghost.set_unk_7f0(0);
        }
        if rotarion_ghost.unk_7f0() == 0 {
            return 1;
        }
    }
    0
}

/// Converts a direction into a side-aware aim angle and accumulates it into
/// `+0x100`.
///
/// For side `0` the angle is `atan2(x, y) - 0x4000`; for side `1` it is
/// `atan2(x, -y) + 0x4000`. The result is clamped to `+-0xE38` before
/// `0x8015F4F0` adds it to the heading at `+0x100`.
///
/// # Original
/// - Ghidra: `FUN_80af7180` at `0x80AF7180` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7180_FUN_80af7180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; side at `+0x348`, heading at `+0x100`.
/// - `direction`: two `f32` words (x, y).
/// - `flags`: third argument of `0x8015F4F0`.
///
/// # Returns
/// The clamped signed angle.
///
/// # Side effects
/// Updates the heading halfword at `+0x100`.
///
/// # Safety
/// `direction` must point to at least two readable `f32` words.
///
/// # Confidence
/// medium - the branch, the clamp and the two constants are literal; the role
/// of `0x801611C0` as `atan2` is inferred from its two-float signature.
pub unsafe fn rotarion_ghost_aim_side_angle_80af7180(this: usize, direction: usize, flags: u32) -> i32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let angle = if act.facing() == 0 {
        let raw = call2_f64_f64(
            C_M_ATAN2S,
            read_f32(direction) as f64,
            read_f32(direction + 4) as f64,
        ) as u16 as i16;
        raw.wrapping_sub(0x4000)
    } else {
        let raw = call2_f64_f64(
            C_M_ATAN2S,
            read_f32(direction) as f64,
            -(read_f32(direction + 4) as f64),
        ) as u16 as i16;
        raw.wrapping_add(0x4000)
    };
    let mut clamped = angle as i32;
    if clamped < -0xE37 {
        clamped = -0xE38;
    }
    if clamped > 0xE37 {
        clamped = 0xE38;
    }
    let mut heading = crate::platform::GuestLocal::new( [(body.angle().x() as u16)]);
    call3(
        S_LIB_CHASE_ANGLE,
        heading.as_mut_ptr() as u32,
        clamped as u32,
        flags,
    );
    body.angle().set_x((heading[0]) as i16);
    clamped
}

/// Turns the actor towards the object under the `0x80064740` probe.
///
/// When the probe returns an object, the offset between the probe position
/// and the actor's spawn offset is aimed through [`rotarion_ghost_aim_side_angle_80af7180`]. A sign
/// change of the probe's first output flips the side byte `+0x348` and arms
/// `+0x7F0`.
///
/// # Original
/// - Ghidra: `FUN_80af7240` at `0x80AF7240` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7240_FUN_80af7240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; offsets `+0xD0..+0xD8`, side `+0x348`.
///
/// # Side effects
/// Writes `+0x348`, `+0x7F0` and the heading through [`rotarion_ghost_aim_side_angle_80af7180`].
///
/// # Safety
/// `this` must be live; the probe must be valid.
///
/// # Confidence
/// medium - the probe call, the side flip and the aim call are literal; the
/// probe's two outputs are only known by their use as a height and a sign.
pub unsafe fn rotarion_ghost_turn_toward_nearest_player_80af7240(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let rotarion_ghost = DaEnRotarionGhost::at(this);
    let mut surface = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let probe = call2(
        D_ACTOR_SEARCH_NEAR_PLAYER,
        this as u32,
        surface.as_mut_ptr() as u32,
    ) as usize;
    let probe_obj = RotarionGhostProbe::at(probe as usize);
    if probe == 0 {
        return;
    }
    let target_x = probe_obj.unk_ac() + body.center_offset().x();
    let target_y = probe_obj.unk_b0() + body.center_offset().y();
    let dx = target_x - body.pos().x();
    let dy = target_y - body.pos().y();
    let mirrored = surface[0] < 0.0;
    if (act.facing() != 0) != mirrored {
        act.set_facing(mirrored as u8);
        rotarion_ghost.set_unk_7f0(1);
    }
    let mut direction = crate::platform::GuestLocal::new( [dx, dy]);
    platform::in_frame(crate::platform::rel(0x80AF_7180u32), || rotarion_ghost_aim_side_angle_80af7180(this, direction.as_mut_ptr() as usize, 0x200));
    platform::in_frame(crate::platform::rel(0x80AF_7110u32), || rotarion_ghost_check_and_clear_side_latch_80af7110(this));
}
