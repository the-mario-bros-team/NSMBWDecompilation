//! `daEnTestman_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DBase, DaEnTestman, TestmanObject};

/// Module data at `0x80B6_8420`.
const STR_80B68420: usize = 0x80B6_8420;
/// Module data at `0x80B3_1F34`.
const DATA_80B31F34: usize = 0x80B3_1F34;
/// Module data at `0x80B3_1F30`.
const DATA_80B31F30: usize = 0x80B3_1F30;
/// Module data at `0x80B3_1F40`.
const DATA_80B31F40: usize = 0x80B3_1F40;
/// Module data at `0x80B7_8A48`.
const STATE_80B78A48: usize = 0x80B7_8A48;
/// Module data at `0x80B6_8430`.
const STR_80B68430: usize = 0x80B6_8430;
/// Module data at `0x80B6_8448`.
const VTABLE_80B68448: u32 = 0x80B6_8448;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8037_7C48`.
const DATA_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const DATA_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_8410`.
const STR_80B68410: usize = 0x80B6_8410;
/// Module data at `0x80B6_8400`.
const STR_80B68400: usize = 0x80B6_8400;
/// Module data at `0x80B6_8418`.
const STR_80B68418: usize = 0x80B6_8418;
/// Module data at `0x80B3_1F38`.
const DATA_80B31F38: usize = 0x80B3_1F38;
/// Module data at `0x80B3_1F3C`.
const DATA_80B31F3C: usize = 0x80B3_1F3C;


/// Binds the `demo_battleA` clip and zeroes the three speed words.
///
/// The clip name is looked up on the model at `+0x540` and attached to the
/// animator at `+0x584`; `0x80169F80` starts it at the shared `1.0` rate and
/// the two blends come from `0x80B31F30` and `0x80B31F40`.
///
/// # Original
/// - Ghidra: `FUN_80b0e8c0` at `0x80B0E8C0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e8c0_FUN_80b0e8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Attaches and starts the clip and writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// `this` must be live with `+0x540` and `+0x584` bound.
///
/// # Confidence
/// high - the name, the four engine calls and the three stores are literal;
/// the stored float is the block's shared zero speed.
pub unsafe fn da_en_testman_initialize_state_ready_st(this: usize) {
    let testman = DaEnTestman::at(this);
    let mut clip = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + DaEnTestman::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_80B68420) as u32,
    )]);
    call4(
        ANM_CHR_SET_ANM,
        testman.unk_584_addr(),
        testman.unk_544_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B31F34)) as f64,
        testman.unk_544_addr(),
        testman.unk_584_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B31F30)) as f64,
        testman.unk_584_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(DATA_80B31F40)) as f64,
        testman.unk_584_addr(),
    );
    let zero = read_f32(crate::platform::rel(DATA_80B31F34));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Per-frame step of the `larry` actor with the clip-end state switch.
///
/// The body advances the model holder, runs the two base updates
/// `0x8006CDE0`/`0x800955F0`, stops the horizontal speed when the `+0x1EC`
/// probe succeeds and switches to the `0x80B78A48` state when the animation
/// at `+0x584` has ended.
///
/// # Original
/// - Ghidra: `FUN_80b0e970` at `0x80B0E970` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e970_FUN_80b0e970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Advances the holder, may write `+0xEC` and may call the state switch
/// `vtable[0xD4]`.
///
/// # Safety
/// `this` must be live with `+0x544` and `+0x584` bound.
///
/// # Confidence
/// high - every call, the state pointer and the guard are literal.
pub unsafe fn da_en_testman_execute_state_ready_st(this: usize) {
    let testman = DaEnTestman::at(this);
    let holder = testman.unk_544_addr() as usize;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        holder as u32,
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if call1(D_BC_CHECK_FOOT_ENM, testman.unk_1ec_addr()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DATA_80B31F34)));
    }
    if call1(FANM_IS_STOP, testman.unk_584_addr()) != 0 {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(STATE_80B78A48) as u32,
        );
    }
}

/// Binds the `demo_battleA_wait` clip on the same two holders.
///
/// The layout is [`da_en_testman_initialize_state_ready_st`] with two differences taken from the export:
/// `0x801651F0` gets flag `0` and the `0x80168FE0` blend call is absent.
///
/// # Original
/// - Ghidra: `FUN_80b0ea10` at `0x80B0EA10` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ea10_FUN_80b0ea10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Attaches and starts the wait clip and writes `+0xE8`, `+0xEC`, `+0xF0`.
///
/// # Safety
/// `this` must be live with `+0x540` and `+0x584` bound.
///
/// # Confidence
/// high - the name, the three engine calls and the three stores are literal.
pub unsafe fn da_en_testman_initialize_state_ready(this: usize) {
    let testman = DaEnTestman::at(this);
    let mut clip = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + DaEnTestman::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_80B68430) as u32,
    )]);
    call4(
        ANM_CHR_SET_ANM,
        testman.unk_584_addr(),
        testman.unk_544_addr(),
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B31F34)) as f64,
        testman.unk_544_addr(),
        testman.unk_584_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B31F30)) as f64,
        testman.unk_584_addr(),
    );
    let zero = read_f32(crate::platform::rel(DATA_80B31F34));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Per-frame step of the waiting `larry` actor.
///
/// Same body as [`da_en_testman_execute_state_ready_st`] without the clip-end state switch.
///
/// # Original
/// - Ghidra: `FUN_80b0eab0` at `0x80B0EAB0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0eab0_FUN_80b0eab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Advances the holder and may write `+0xEC`.
///
/// # Safety
/// `this` must be live with `+0x544` bound.
///
/// # Confidence
/// high - every call and the guard are literal.
pub unsafe fn da_en_testman_execute_state_ready(this: usize) {
    let testman = DaEnTestman::at(this);
    let holder = testman.unk_544_addr() as usize;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        holder as u32,
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if call1(D_BC_CHECK_FOOT_ENM, testman.unk_1ec_addr()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DATA_80B31F34)));
    }
}


/// Allocates and constructs the `0x5C0`-byte `larry` demo actor.
///
/// The class vtable is `0x80B68448`. The body builds the standard holder
/// chain of this bucket: the model-holder base at `+0x524`, a cleared model
/// handle at `+0x540`, the model holder at `+0x544` and the animation holder
/// at `+0x584`, whose vtable is replaced by `0x80B330E0`.
///
/// # Original
/// - Ghidra: `FUN_80b0e490` at `0x80B0E490` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e490_FUN_80b0e490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x5C0` bytes and writes `+0x60`, `+0x540` and `+0x584`.
///
/// # Safety
/// The allocator and the three holder constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable and every call are literal.
pub unsafe fn da_en_testman_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x5C0) as usize;
    let object_obj = TestmanObject::at(object as usize);
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        object_fbase.set_unk_60(crate::platform::rel(VTABLE_80B68448));
        call1(D_HEAP_ALLOCATOR_CT, object_obj.unk_524_addr());
        object_obj.set_unk_540(0);
        call1(MDL_CT, object_obj.unk_544_addr());
        call1(FANM_CT, (object + TestmanObject::OFFSET_UNK_584) as u32);
        object_obj.set_unk_584(crate::platform::rel(VTABLE_80B330E0));
    }
    object
}

/// Binds `g3d/larry.brres`, resolves the `larry` node and starts its clip.
///
/// The loader `0x800DF180` opens the archive at `0x8042A038 + 4`; the model
/// handle goes to `+0x540`, the node handle to `+0x544` and the clip pair to
/// the animator at `+0x584`.
///
/// # Original
/// - Ghidra: `FUN_80b0e5e0` at `0x80B0E5E0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e5e0_FUN_80b0e5e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Loads the archive and writes `+0x540`, `+0x544` and `+0x584`.
///
/// # Safety
/// `this` must be the freshly constructed object.
///
/// # Confidence
/// high - both names, the loader, the node lookup and the clip pair are
/// literal.
pub unsafe fn testman_load_model_and_clip_80b0e5e0(this: usize) {
    let testman = DaEnTestman::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        testman.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DATA_80377C48),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DATA_8042A038) + 4,
        crate::platform::rel(STR_80B68410) as u32,
        crate::platform::rel(STR_80B68400) as u32,
    );
    testman.set_unk_540(model);
    let node = call2(RES_FILE_GET_RES_MDL, (this + DaEnTestman::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B68410) as u32);
    let mut nodes = crate::platform::GuestLocal::new( [node]);
    call6(
        MDL_CREATE,
        testman.unk_544_addr(),
        nodes.as_mut_ptr() as u32,
        testman.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_BOSS, testman.unk_544_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnTestman::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B68418) as u32);
    // observed: &local_28 is the {clip, node} pair and &local_24 its second
    // word, so the two pointers overlap by one word.
    let mut pair = crate::platform::GuestLocal::new( [clip, node]);
    call5(
        ANM_CHR_CREATE,
        testman.unk_584_addr(),
        pair.as_mut_ptr().add(1) as u32,
        pair.as_mut_ptr() as u32,
        testman.unk_524_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, testman.unk_524_addr());
}

/// Rebuilds the actor matrix from its position and facing words.
///
/// `0x80064AF0` normalises the position/facing triple in place, `0x801C0BD0`
/// builds a translation matrix, and the yaw, pitch and roll words at `+0x100`,
/// `+0x102` and `+0x104` are applied one at a time around the two rotation
/// constants at `0x80B31F34..0x80B31F3C`. The result is copied into the model
/// holder at `+0x544` and the reference matrix at `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_80b0e780` at `0x80B0E780` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e780_FUN_80b0e780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the two holder transforms and the model
/// transform.
///
/// # Safety
/// `this` must be live with `+0x544` bound.
///
/// # Confidence
/// high - every call, offset and constant is literal.
pub unsafe fn testman_rebuild_model_matrix_80b0e780(this: usize) {
    let testman = DaEnTestman::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        testman.unk_ac(),
        testman.unk_b0(),
        testman.unk_b4(),
    ]);
    let mut facing = crate::platform::GuestLocal::new( [
        testman.unk_100(),
        testman.unk_102(),
        testman.unk_104(),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        facing.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        testman.unk_7c_addr(),
    );
    let mut yaw = crate::platform::GuestLocal::new( [facing[1]]);
    call2(M_MTX_YROT_M, testman.unk_7c_addr(), yaw.as_mut_ptr() as u32);
    let mut first_rotation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        read_f32(crate::platform::rel(DATA_80B31F34)) as f64,
        read_f32(crate::platform::rel(DATA_80B31F38)) as f64,
        read_f32(crate::platform::rel(DATA_80B31F34)) as f64,
        first_rotation.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        testman.unk_7c_addr(),
        first_rotation.as_mut_ptr() as u32,
        testman.unk_7c_addr(),
    );
    let mut pitch = crate::platform::GuestLocal::new( [facing[0]]);
    call2(M_MTX_XROT_M, testman.unk_7c_addr(), pitch.as_mut_ptr() as u32);
    let mut second_rotation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        read_f32(crate::platform::rel(DATA_80B31F34)) as f64,
        read_f32(crate::platform::rel(DATA_80B31F3C)) as f64,
        read_f32(crate::platform::rel(DATA_80B31F34)) as f64,
        second_rotation.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        testman.unk_7c_addr(),
        second_rotation.as_mut_ptr() as u32,
        testman.unk_7c_addr(),
    );
    let mut roll = crate::platform::GuestLocal::new( [facing[2]]);
    call2(M_MTX_ZROT_M, testman.unk_7c_addr(), roll.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, testman.unk_544_addr(), testman.unk_7c_addr());
    call2(SCN_LEAF_SET_SCALE, testman.unk_544_addr(), testman.unk_dc_addr());
    call2(SCN_LEAF_CALC, testman.unk_544_addr(), 0);
}

/// Clears a chain node and optionally frees its storage (second copy).
///
/// Identical to [`s_f_state_id_da_en_teresa_destruct`]; the export duplicates the helper once per
/// class descriptor.
///
/// # Original
/// - Ghidra: `FUN_80b0ed70` at `0x80B0ED70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ed70_FUN_80b0ed70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the chain node.
/// - `count`: positive to also free the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - identical to the literal body of [`s_f_state_id_da_en_teresa_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_testman_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// First 48-byte state-destructor forwarder of the `0x718`-byte sibling.
///
/// # Original
/// - Ghidra: `FUN_80b0ee90` at `0x80B0EE90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ee90_FUN_80b0ee90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_testman_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second 48-byte state-destructor forwarder of the `0x718`-byte sibling.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_testman_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b0eec0` at `0x80B0EEC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0eec0_FUN_80b0eec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_testman_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_testman_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
