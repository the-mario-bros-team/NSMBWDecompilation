//! `daWmStop_c`: the stop marker of the world map, 3 functions.
//!
//! Start at [`da_wm_stop_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmStop`] view of guest memory
//! (`layouts/worldmap/daWmStop_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DaWmStop};

/// `"cobStop"`
const STR_COBSTOP: usize = 0x8081_8150;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_8140;
/// `daWmStop_c`'s vtable.
const VTABLE: u32 = 0x8081_8158;


/// Constructs the `+0x138`-family class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8077b110` at `0x8077B110` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b110_FUN_8077b110.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x800F2710`, installs vtable `0x8081_8158` at
/// `+0x60`, initialises `+0x138` and the animation object at `+0x154`.
///
/// # Safety
/// `actor` must be aligned and at least `0x160` bytes large.
///
/// # Confidence
/// high - three calls, one store and the vtable literal; the sibling destructor
/// at `0x8077B160` unwinds the same two members in reverse.
pub unsafe fn da_wm_stop_ctor(actor: usize) -> usize {
    let stop = DaWmStop::at(actor);
    abi_call1!(D_WM_ACTOR_CT, actor);
    platform::write_u32(actor + DaWmStop::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, actor + 0x138);
    abi_call1!(SMDL_CT, actor + 0x154);
    actor
}


/// Loads the `cobStop` BRRES and binds it to the `+0x154` draw adapter.
///
/// # Original
/// - Ghidra: `FUN_8077b2b0` at `0x8077B2B0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b2b0_FUN_8077b2b0.c`
///
/// # Arguments
/// * `this` - object owning the resource accessor `+0x138` and adapter `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Constructs the `+0x138` accessor (`0x800690C0`) with the `G_GAME_HEAP` arena,
/// loads `g3d/model.brres` for the `cobStop` object through `0x800DF180`,
/// resolves the `cobStop` binding with `0x80239E30`, initialises the `+0x154`
/// adapter with size `0x20` and draw mode `1`, releases the accessor with
/// `0x800690E0`.
///
/// # Safety
/// `this` must be live and the arc/resource system initialised.
///
/// # Confidence
/// high - both strings are read from the REL (`0x80818150` = `cobStop`,
/// `0x80818140` = `g3d/model.brres`), and the call sequence matches the
/// already translated `load_big_shell_model_parts_80650e60`.
pub unsafe fn da_wm_stop_create_model(this: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; G_GAME_HEAP is a
    // main.dol allocator/arena handle, 0x20 the alignment.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this + 0x138,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let mut loaded = crate::platform::GuestLocal::new( abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBSTOP),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
    ));
    let mut binding = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, (loaded.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(STR_COBSTOP)));
    abi_call6!(
        SMDL_CREATE,
        this + 0x154,
        (binding.as_mut_ptr() as *mut u32) as u32,
        this + 0x138,
        0x20,
        1,
        0,
    );
    abi_call1!(0x800F_2A20, this + 0x154);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this + 0x138);
}

/// Rebuilds the `+0x154` part matrix from the position and Euler angles.
///
/// # Original
/// - Ghidra: `FUN_8077b360` at `0x8077B360` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b360_FUN_8077b360.c`
///
/// # Arguments
/// * `this` - object with position `+0xAC..+0xB4`, matrix `+0x7C`, angles
///   `+0x100..+0x104` and draw adapter `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`da_wm_start_calc_model`] but on the `+0x154` adapter.
///
/// # Safety
/// `this` must be live and its `+0x154` adapter constructed.
///
/// # Confidence
/// high - the raw words differ from [`da_wm_start_calc_model`] only in the adapter
/// displacement (`+0x154` instead of `+0x1AC`) and the `bl` encodings.
pub unsafe fn da_wm_stop_calc_model(this: usize) {
    let stop = DaWmStop::at(this);
    let body = DBaseActor::at(this);
    let mut angle_x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_z = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_x[0] = stop.unk_100();
    angle_y[0] = stop.unk_102();
    angle_z[0] = stop.unk_104();

    call_f32x3_u32(
        PSMTX_TRANS,
        stop.unk_ac(),
        stop.unk_b0(),
        stop.unk_b4(),
        body.matrix_addr(),
    );
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32,
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x154, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x154, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, this + 0x154, 0);
}
