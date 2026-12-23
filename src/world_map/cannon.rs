//! `daWmCannon_c`: the warp cannon on the world map (`cobCannon` model), 6
//! functions.
//!
//! Start at [`da_wm_cannon_ctor`] (the constructor). The fields are typed by the
//! [`DaWmCannon`] view of guest memory (`layouts/worldmap/daWmCannon_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DWmActor, DaWmCannon, Rec8075ea40Manager};
use super::engine::*;

/// `"cobCannon"`
const STR_COBCANNON: usize = 0x8081_4B48;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_4B38;
/// `daWmCannon_c`'s vtable.
const VTABLE: u32 = 0x8081_4B58;


/// Constructs the `cobCannon` actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8075e900` at `0x8075e900` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075e900_FUN_8075e900.c`
///
/// # Arguments
/// * `actor` - writable storage for the whole actor.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, stores `-1` at `+0x184`, installs
/// vtable `0x80814B58` at `+0x60`, runs `0x80069020(+0x188)` and resets the
/// model node `+0x1A4` with `0x8016A2F0`.
///
/// # Safety
/// `actor` must point to writable storage large enough for the class and the
/// render globals used by the base constructor must be initialised.
///
/// # Confidence
/// high - the two stored words and both calls are literal.
pub unsafe fn da_wm_cannon_ctor(actor: usize) -> usize {
    let cannon = DaWmCannon::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    cannon.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmCannon::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, cannon.heap_allocator_addr());
    abi_call1!(SMDL_CT, cannon.model_addr());
    actor
}


/// Per-frame execute of the `cobCannon` actor.
///
/// # Original
/// - Ghidra: `FUN_8075ea40` at `0x8075ea40` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ea40_FUN_8075ea40.c`
///
/// # Arguments
/// * `actor` - the cannon object; stage id at `+0x184`, model at `+0x1A4`,
///   position at `+0xAC`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Reads the scene manager `0x8042A1AC`, queries `0x801015E0` for the current
/// value and calls the class virtual at vtable `+0x60` slot `0x60` with
/// `(actor, value, manager[0x164])`; runs virtual `+0x1C` on the model node
/// `+0x1A4`; places the actor with
/// `0x801006C0(0x8042A18C, actor[0x184], position)`; then rebuilds the
/// transform through [`da_wm_cannon_calc_model`].
///
/// # Safety
/// `actor` must be live, its vtable valid and the scene manager initialised.
///
/// # Confidence
/// medium - both virtual slot numbers, the scene pointer and the argument
/// triple are literal; the meaning of the `+0x60` slot is inferred from the
/// three-argument shape.
pub unsafe fn execute_cannon_frame_8075ea40(actor: usize) -> u32 {
    let cannon = DaWmCannon::at(actor);
    let body = DBaseActor::at(actor);
    let manager = platform::read_u32(0x8042_A1AC);
    let value = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, manager);
    let vtable = platform::read_u32(actor + DaWmCannon::OFFSET_VPTR) as usize;
    abi_call3!(
        platform::read_u32(vtable + 0x60) as usize,
        actor,
        value,
        Rec8075ea40Manager::at(manager as usize).unk_164()
    );
    vmethod0(actor + 0x1A4, 0x1C);
    abi_call3!(
        0x8010_06C0,
        platform::read_u32(0x8042_A18C),
        cannon.unk_184(),
        body.pos().addr
    );
    crate::platform::in_frame(crate::platform::rel(0x8075_EBF0u32), || da_wm_cannon_calc_model(actor));
    1
}

/// Advances the `cobCannon` model animation.
///
/// # Original
/// - Ghidra: `FUN_8075ead0` at `0x8075ead0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ead0_FUN_8075ead0.c`
///
/// # Arguments
/// * `actor` - the cannon object; model node at `+0x1A4`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls virtual slot `+0x14` on the node at `+0x1A4` with no extra argument.
///
/// # Safety
/// `+0x1A4` must hold a constructed model node.
///
/// # Confidence
/// high - the slot number and the constant return are literal.
pub unsafe fn call_member_1a4_slot_14_8075ead0(actor: usize) -> u32 {
    vmethod0(actor + 0x1A4, 0x14);
    1
}

/// Copies the cannon position into its previous-position block.
///
/// # Original
/// - Ghidra: `FUN_8075eb10` at `0x8075eb10` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075eb10_FUN_8075eb10.c`
///
/// # Arguments
/// * `actor` - the cannon object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0xAC`/`+0xB0`/`+0xB4` to `+0x128`/`+0x12C`/`+0x130` and stores the
/// word at `0x807CECD4` in `+0x134`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - four literal word copies.
pub unsafe fn save_cannon_previous_position_8075eb10(actor: usize) {
    let wm = DWmActor::at(actor);
    let body = DBaseActor::at(actor);
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_ECD4))));
}

/// Loads `cobCannon` from `g3d/model.brres` and binds its node.
///
/// # Original
/// - Ghidra: `FUN_8075eb40` at `0x8075eb40` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075eb40_FUN_8075eb40.c`
///
/// # Arguments
/// * `actor` - the cannon object; render block at `+0x188`, node at `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the render block, loads `g3d/model.brres`, binds the `cobCannon` pane
/// with `0x8016A3A0` (pass `0x20`), runs `0x800F2A20` on the node and closes
/// the render block.
///
/// # Safety
/// `actor` must be live and the resource manager at `G_RES_MNG` initialised.
///
/// # Confidence
/// high - both strings, the pass id and all four calls are literal.
pub unsafe fn da_wm_cannon_create_model(actor: usize) {
    let cannon = DaWmCannon::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        cannon.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let mut archive = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBCANNON),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    )]);
    let mut pane = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, crate::platform::rel(STR_COBCANNON)));
    abi_call6!(
        SMDL_CREATE,
        cannon.model_addr(),
        (pane.as_mut_ptr() as *mut u32) as u32,
        cannon.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, cannon.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, cannon.heap_allocator_addr());
}

/// Rebuilds the `cobCannon` transform and binds its scale.
///
/// # Original
/// - Ghidra: `FUN_8075ebf0` at `0x8075ebf0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ebf0_FUN_8075ebf0.c`
///
/// # Arguments
/// * `actor` - the cannon object; position at `+0xAC`, angles at `+0x100`,
///   matrix at `+0x7C`, node at `+0x1A4`, scale at `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix with `0x801C0BD0`, applies the three u16 angles with
/// `0x8016EF50`, then binds the matrix and the scale onto node `+0x1A4`.
///
/// # Safety
/// `actor` must be live and node `+0x1A4` constructed by [`da_wm_cannon_create_model`].
///
/// # Confidence
/// high - identical to [`da_wm_board_calc_model`] except for the node offset, which is
/// literal.
pub unsafe fn da_wm_cannon_calc_model(actor: usize) {
    let cannon = DaWmCannon::at(actor);
    let body = DBaseActor::at(actor);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());
    let mut angle_x = crate::platform::GuestLocal::new( [(body.angle().x() as u16)]);
    let mut angle_y = crate::platform::GuestLocal::new( [(body.angle().y() as u16)]);
    let mut angle_z = crate::platform::GuestLocal::new( [(body.angle().z() as u16)]);
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        angle_x.as_mut_ptr(),
        angle_y.as_mut_ptr(),
        angle_z.as_mut_ptr()
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, cannon.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, cannon.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, cannon.model_addr(), 0);
}
