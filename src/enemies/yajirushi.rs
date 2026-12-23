//! `daEnYajirushi_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnYajirushi};

/// Class vtable installed at +0x60 by da_en_yajirushi_c_class_init.
const CLASS_VT: usize = 0x80B6_DF28;
/// Module data at `0x8037_7C48`.
const PTR_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const PTR_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_DF20`.
const STR_ARROW: usize = 0x80B6_DF20;
/// Module data at `0x80B6_DF10`.
const STR_ARROW_BRRES: usize = 0x80B6_DF10;


/// Allocates and constructs the `0x550`-byte actor of the `0x80B29xxx` block.
///
/// # Original
/// - Ghidra: `FUN_80b29dd0` at `0x80B29DD0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29dd0_FUN_80b29dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x550` bytes, runs the base actor constructor, installs the BSS
/// vtable `0x80B6DF28` at `+0x60`, initialises `+0x524`, clears `+0x540` and
/// constructs the owner object at `+0x544`.
///
/// # Safety
/// The allocator and both base constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable, the three field offsets and the four calls are
/// literal.
pub unsafe fn da_en_yajirushi_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x0550) as usize;
    let base_arrow = DaEnYajirushi::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VT as u32));
        call1(D_HEAP_ALLOCATOR_CT, base_arrow.archive_chunk_addr());
        base_arrow.set_model(0);
        call1(SMDL_CT, base_arrow.node_holder_addr());
    }
    base
}


/// `arrow` model binder.
///
/// # Original
/// - Ghidra: `FUN_80b29ee0` at `0x80B29EE0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29ee0_FUN_80b29ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x524` is the archive chunk, `+0x540` the model,
///   `+0x544` the node holder.
///
/// # Side effects
/// Loads `g3d/arrow.brres`, binds the `arrow` node with size `0x20`, and commits
/// the holder through `0x8016A3A0`.
///
/// # Safety
/// The archive handle at `0x8042A038` must be live.
///
/// # Confidence
/// high - both strings and all six calls are literal.
pub unsafe fn yajirushi_bind_arrow_model_80b29ee0(this: usize) {
    let arrow = DaEnYajirushi::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        arrow.archive_chunk_addr(),
        0xFFFF_FFFF,
        platform::read_u32(PTR_80377C48),
        0,
        0x20,
    );
    let archive = platform::read_u32(PTR_8042A038);
    let model = call3(
        D_RES_GET_RES,
        archive + 4,
        crate::platform::rel(STR_ARROW) as u32,
        crate::platform::rel(STR_ARROW_BRRES) as u32,
    );
    arrow.set_model(model);
    let mut node = crate::platform::GuestLocal::new(call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnYajirushi::OFFSET_MODEL) as u32,
        crate::platform::rel(STR_ARROW) as u32,
    ));
    call6(
        SMDL_CREATE,
        arrow.node_holder_addr(),
        node.as_mut_ptr() as u32,
        arrow.archive_chunk_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, arrow.node_holder_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, arrow.archive_chunk_addr());
}

/// Rebuilds the `+0x7C` matrix and commits it to the `+0x544` holder.
///
/// # Original
/// - Ghidra: `FUN_80b2a070` at `0x80B2A070` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b2a070_FUN_80b2a070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xAC..+0xB4` is the position, `+0x100..+0x104` the
///   halfword angle triple.
///
/// # Side effects
/// Folds position and angles through `0x80064AF0`, builds the matrix at `+0x7C`
/// with `0x801C0BD0`, applies the middle/first/third angles, and commits the
/// matrix plus `+0xDC` to the `+0x544` holder.
///
/// # Safety
/// The actor, its angle triple and the holder must be valid.
///
/// # Confidence
/// high - the body is the same flow already translated as [`fixation_icicle_rebuild_model_matrix_80a5b620`];
/// every call and store is explicit.
pub unsafe fn yajirushi_rebuild_arrow_matrix_80b2a070(this: usize) {
    let arrow = DaEnYajirushi::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        arrow.unk_ac(),
        arrow.unk_b0(),
        arrow.unk_b4(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        arrow.unk_100(),
        arrow.unk_102(),
        arrow.unk_104(),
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
        arrow.unk_7c_addr(),
    );

    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    let _ = call2(
        M_MTX_YROT_M,
        arrow.unk_7c_addr(),
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    let _ = call2(
        M_MTX_XROT_M,
        arrow.unk_7c_addr(),
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    let _ = call2(
        M_MTX_ZROT_M,
        arrow.unk_7c_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    let _ = call2(SCN_LEAF_SET_LOCAL_MTX, arrow.node_holder_addr(), arrow.unk_7c_addr());
    let _ = call2(SCN_LEAF_SET_SCALE, arrow.node_holder_addr(), arrow.unk_dc_addr());
    let _ = call2(SCN_LEAF_CALC, arrow.node_holder_addr(), 0);
}
