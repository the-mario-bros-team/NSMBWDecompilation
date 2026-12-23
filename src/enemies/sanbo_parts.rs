//! `daEnSanboParts_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnSanboParts};

/// Class vtable stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B6_5698;
/// Module data at `0x8037_7C48`.
const WORD_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const PTR_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_5690`.
const STR_80B65690: usize = 0x80B6_5690;
/// Module data at `0x80B6_5680`.
const STR_80B65680: usize = 0x80B6_5680;
/// Module data at `0x80B6_5678`.
const PTR_80B65678: usize = 0x80B6_5678;


/// Allocates and constructs one `daEnSanboEl_c` actor (size `0x550`).
///
/// Observed layout: class vtable `0x80B65698` at `+0x060`, a model block at
/// `+0x524`, a counter at `+0x540`, and a model holder at `+0x544`. The holder
/// uses `0x8016A2F0`, not the `0x80169CD0` used by the other five classes.
///
/// # Original
/// - Ghidra: `FUN_80afefd0` at `0x80AFEFD0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afefd0_FUN_80afefd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and one holder
/// initialiser.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnSanboEl_c` state table.
pub unsafe fn alloc_sanbo_el_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x550) as usize;
    let sanbo = DaEnSanboParts::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
        call1(D_HEAP_ALLOCATOR_CT, sanbo.model_block_addr());
        sanbo.set_model(0);
        call1(SMDL_CT, sanbo.model_holder_addr());
    }
    actor
}

/// Binds the `sanbo` model, its `sanbo_body`/`sanbo_head` node and its record.
///
/// # Original
/// - Ghidra: `FUN_80aff0d0` at `0x80AFF0D0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aff0d0_FUN_80aff0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x524` is the model holder, `+0x540` receives the model,
///   `+0x544` the model record and `+4` the per-side selector.
///
/// # Side effects
/// Resets the holder, loads `g3d/sanbo.brres`, picks `sanbo_body` or
/// `sanbo_head` from the low bit of `+4`, builds the record, finishes the holder.
///
/// # Safety
/// The actor must be a live Sanbo instance and the archive at `0x8042A038` must
/// be mounted.
///
/// # Confidence
/// high - the reset, the load, both strings, the `& 1` selector, the record size
/// `0x20` and the four calls are literal.
pub unsafe fn sanbo_bind_model_and_node_80aff0d0(this: usize) {
    let sanbo = DaEnSanboParts::at(this);
    let _ = call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        sanbo.model_block_addr(),
        0xFFFF_FFFF,
        platform::read_u32(WORD_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(PTR_8042A038) + 4,
        crate::platform::rel(STR_80B65690) as u32,
        crate::platform::rel(STR_80B65680) as u32,
    );
    sanbo.set_model(model);

    // observed: the node-name table is indexed by `(*(this + 4) & 1) * 4`.
    let side = (sanbo.side() & 1) as usize;
    let node_name = platform::read_u32(crate::platform::rel(PTR_80B65678) + 4 * side);
    let mut node = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_MDL, (this + DaEnSanboParts::OFFSET_MODEL) as u32, node_name));
    let _ = call6(
        SMDL_CREATE,
        sanbo.model_holder_addr(),
        ((node.as_mut_ptr() as *mut u32)) as u32,
        sanbo.model_block_addr(),
        0x20,
        1,
        0,
    );
    let _ = call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, sanbo.model_holder_addr());
    let _ = call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, sanbo.model_block_addr());
}

/// `daEnSanboEl_c` state callback of the third descriptor shell.
///
/// Byte-identical to [`s_f_state_id_da_en_sanbo_el_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80aff4f0` at `0x80AFF4F0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aff4f0_FUN_80aff4f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: registered state record; zero is returned untouched.
/// - `mode`: positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// `0x8015F800(state, 0)` and, for a positive `mode`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the body is the same five-instruction skeleton as [`s_f_state_id_da_en_sanbo_el_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_sanbo_parts_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        let _ = call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            let _ = call1(DL, state as u32);
        }
    }
    state
}

/// Third `0x802DCBFC` state trampoline, `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80aff610` at `0x80AFF610` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aff610_FUN_80aff610.c`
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
pub unsafe fn s_f_state_id_da_en_sanbo_parts_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Fourth `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80aff640` at `0x80AFF640` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aff640_FUN_80aff640.c`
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
pub unsafe fn s_f_state_id_da_en_sanbo_parts_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Rebuilds the sanbo `+0x7C` matrix from the position/angle triple and commits
/// it to the `+0x544` holder.
///
/// # Original
/// - Ghidra: `FUN_80aff1c0` at `0x80AFF1C0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aff1c0_FUN_80aff1c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xAC..+0xB4` is the position, `+0x100..+0x104` the angle
///   triple, `+0x7C` the scratch matrix, `+0xDC` the frame vector and `+0x544`
///   the matrix holder.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Rotates the position, builds the matrix, sets the three angles and commits
/// the matrix plus the `+0xDC` vector to the holder.
///
/// # Safety
/// The holder and its vtable must be live.
///
/// # Confidence
/// high - the argument order matches [`clampy_commit_body_matrix_and_snapshot_nodes_80a00940`] verbatim, including which
/// angle each of the three setters receives.
pub unsafe fn sanbo_rebuild_transform_and_commit_80aff1c0(this: usize) -> u32 {
    let sanbo = DaEnSanboParts::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        sanbo.unk_ac(),
        sanbo.unk_b0(),
        sanbo.unk_b4(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        sanbo.unk_100(),
        sanbo.unk_102(),
        sanbo.unk_104(),
    ]);

    let _ = call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    let _ = call4_f64x3(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        sanbo.scratch_matrix_addr(),
    );

    // observed: `0x8016EDD0` receives the middle angle, `0x8016ECB0` the first
    // and `0x8016EEF0` the third.
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    let _ = call2(
        M_MTX_YROT_M,
        sanbo.scratch_matrix_addr(),
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    let _ = call2(
        M_MTX_XROT_M,
        sanbo.scratch_matrix_addr(),
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    let _ = call2(
        M_MTX_ZROT_M,
        sanbo.scratch_matrix_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    let _ = call2(SCN_LEAF_SET_LOCAL_MTX, sanbo.model_holder_addr(), sanbo.scratch_matrix_addr());
    let _ = call2(SCN_LEAF_SET_SCALE, sanbo.model_holder_addr(), sanbo.frame_vector_addr());
    let _ = call2(SCN_LEAF_CALC, sanbo.model_holder_addr(), 0);

    let vtable = platform::read_u32(sanbo.model_holder_addr() as usize) as usize;
    let _ = call1(platform::read_u32(vtable + 0x14) as usize, sanbo.model_holder_addr());
    1
}
