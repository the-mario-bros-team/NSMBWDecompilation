//! `daEnTrplnWall_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnTrplnWall};

/// One of the three floats passed to the animator installer (trpln_wall_setup_bg_collision_80b15a50).
const ANIM_PARAM_A: usize = 0x80B3_2220;
/// One of the three floats passed to the animator installer (trpln_wall_setup_bg_collision_80b15a50).
const ANIM_PARAM_B: usize = 0x80B3_2224;
/// One of the three floats passed to the animator installer (trpln_wall_setup_bg_collision_80b15a50).
const ANIM_PARAM_C: usize = 0x80B3_2228;
/// Module data at `0x8037_7C48`.
const DATA_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const DATA_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_9B88`.
const STR_TEST_LIFT: usize = 0x80B6_9B88;
/// Module data at `0x80B6_9B74`.
const STR_TEST_LIFT_BRRES: usize = 0x80B6_9B74;
/// Module data at `0x80B1_5AD0`.
const PTR_80B15AD0: usize = 0x80B1_5AD0;


/// Loads `g3d/test_lift.brres` into the door actor's model holder.
///
/// # Original
/// - Ghidra: `FUN_80b159a0` at `0x80B159A0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b159a0_FUN_80b159a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Resets the `+0x524` block, asks the archive at `0x8042A038` for the
/// `test_lift` file (`0x80B69B88`) with the `g3d_test_lift.brres` member
/// (`0x80B69B74`), stores the result at `+0x540` and binds it to `+0x544`
/// with a `0x20`-byte element size.
///
/// # Safety
/// The model archive must be open and `this` a live actor.
///
/// # Confidence
/// high - both strings, the archive pointer and every call argument are literal.
pub unsafe fn trpln_wall_load_test_lift_model_80b159a0(this: usize) {
    let wall = DaEnTrplnWall::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        wall.model_block_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DATA_80377C48 as usize),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DATA_8042A038) + 4,
        crate::platform::rel(STR_TEST_LIFT) as u32,
        crate::platform::rel(STR_TEST_LIFT_BRRES) as u32,
    );
    wall.set_model(model);
    let mut name = crate::platform::GuestLocal::new( [0u32; 4]);
    name[0] = call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnTrplnWall::OFFSET_MODEL) as u32,
        crate::platform::rel(STR_TEST_LIFT) as u32,
    );
    call6(
        SMDL_CREATE,
        wall.model_holder_addr(),
        name.as_ptr() as u32,
        wall.model_block_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, wall.model_holder_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, wall.model_block_addr());
}

/// Installs the `0x8007FA40` animator on the door actor and starts it.
///
/// # Original
/// - Ghidra: `FUN_80b15a50` at `0x80B15A50` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15a50_FUN_80b15a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: playback rate; the export passes its negation to the installer.
/// - `this`: the door actor.
///
/// # Side effects
/// Creates the animator at `+0x558` from the three constants at `0x80B32220`,
/// `0x80B32224` and `0x80B32228`, sets the `+0x628` count to `1` and starts the
/// animator with `0x8007F900`.
///
/// # Safety
/// `this` must be a live door actor.
///
/// # Confidence
/// medium - all arguments are literal, but the three `0x80B322xx` globals are
/// printed as `(double)` casts and their width is inferred.
pub unsafe fn trpln_wall_setup_bg_collision_80b15a50(rate: f64, this: usize) {
    let wall = DaEnTrplnWall::at(this);
    en66_install_animator(
        read_f32(crate::platform::rel(ANIM_PARAM_A)) as f64,
        read_f32(crate::platform::rel(ANIM_PARAM_B)) as f64,
        read_f32(crate::platform::rel(ANIM_PARAM_C)) as f64,
        -rate,
        wall.animator_addr(),
        this as u32,
        0,
        0,
        crate::platform::rel(PTR_80B15AD0) as u32,
        3,
        0,
        0,
    );
    wall.set_unk_628(1);
    call1(D_BG_CTR_ENTRY, wall.animator_addr());
}

/// Places the `+0x544` holder from the position plus a `+0x550` offset.
///
/// # Original
/// - Ghidra: `FUN_80b15c60` at `0x80B15C60` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15c60_FUN_80b15c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC/+0xB0` position, `+0x550/+0x554` the planar
///   offset, `+0x104` the roll angle and `+0xDC` the holder offset vector.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Builds `+0x7C` at `(x + dx, y + dy, z)`, applies the roll, copies the matrix
/// into `+0x544` with its offset and calls the holder's slot `+0x14`.
///
/// # Safety
/// The actor and its render holder must be live.
///
/// # Confidence
/// high - the two additions are only on x/y and every call operand is literal.
pub unsafe fn trpln_wall_place_model_holder_80b15c60(this: usize) -> u32 {
    let wall = DaEnTrplnWall::at(this);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        (wall.unk_ac() + wall.offset_x()) as f64,
        (wall.unk_b0() + wall.offset_y()) as f64,
        wall.unk_b4() as f64,
        wall.scratch_matrix_addr(),
    );
    w130_rotate(
        wall.scratch_matrix_addr() as usize,
        M_MTX_ZROT_M,
        wall.unk_104(),
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, wall.model_holder_addr(), wall.scratch_matrix_addr());
    call2(SCN_LEAF_SET_SCALE, wall.model_holder_addr(), wall.holder_offset_addr());
    call2(SCN_LEAF_CALC, wall.model_holder_addr(), 0);
    w131_vt(wall.model_holder_addr() as usize, 0x14);
    1
}
