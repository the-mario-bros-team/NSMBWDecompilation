//! `dDrawShadowModel_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DDrawShadowModel};
use crate::game::stage::*;


/// Tests whether the block's render resource is loaded and binds it.
///
/// # Original
/// - Ghidra: `FUN_8008be60` at `0x8008BE60` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008be60_FUN_8008be60.c`
/// - observed: `iVar1 = thunk_FUN_80164fd0(param_1,param_2,0);` on success
///   `FUN_8016a2a0(param_1,param_3,0xFFFFFFFF)` and
///   `FUN_8016a0f0(param_1,7,1)`.
///
/// # Arguments
/// - `this`: block object.
/// - `resource`: buffer/resource handle.
/// - `a3`: selector for `0x8016A2A0`.
///
/// # Returns
/// `1` when the resource was bound.
///
/// # Safety
/// `this` must be a live buffer object.
///
/// # Confidence
/// high - three calls and one predicate.
pub unsafe fn stage_block_resources_ready(this: usize, resource: u32, a3: u32) -> u32 {
    let created = platform::call3(TILEMAP_CREATE_BUFFER, this as u32, resource, 0);
    if created != 0 {
        platform::call3(0x8016_A2A0, this as u32, a3, 0xffff_ffff);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    (created != 0) as u32
}

/// Installs the model dispatcher as the block's render callback.
///
/// # Original
/// - Ghidra: `FUN_8008bed0` at `0x8008BED0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008bed0_FUN_8008bed0.c`
/// - observed: `*(u32*)(param_1+8)=0; FUN_8024d5e0(0x7ff);
///   piVar1 = FUN_80164b10(); (**(code**)(*piVar1+0x1C))(piVar1,
///   FUN_8008bbd0, param_1, 0); FUN_801c9d60(0);`
///
/// # Arguments
/// - `this`: block object registered as the callback argument.
///
/// # Safety
/// `this+8` writable and the global buffer owner live.
///
/// # Confidence
/// high - four calls and one store with literal offsets.
pub unsafe fn stage_block_render_setup(this: usize) {
    DDrawShadowModel::at(this).set_unk_8(0);
    platform::call1(0x8024_D5E0, 0x7ff);
    let owner = call0_ret(0x8016_4B10) as usize;
    let vtable = SVtableObjectS::at(owner as usize).vtable() as usize;
    let register = read_u32(vtable + crate::game::vslot::NW4R_G3D_SCN_ROOT_SEARCH_CHILD_TREE) as usize;
    platform::call4(
        register,
        owner as u32,
        W23_MODEL_DISPATCH as u32,
        this as u32,
        0,
    );
    platform::call1(0x801C_9D60, 0);
}
