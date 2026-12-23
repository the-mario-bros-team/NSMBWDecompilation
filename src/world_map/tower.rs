//! `daWmTower_c`: the tower on the world map (`cobTower` model), 4 functions.
//!
//! Start at [`da_wm_tower_create_model`] (model loading). The fields are typed by the
//! [`DaWmTower`] view of guest memory (`layouts/worldmap/daWmTower_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DaWmTower};

/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_8CC0;
/// `"cobTower"`
const STR_COBTOWER: usize = 0x8081_8CD0;
/// `daWmTower_c`'s vtable.
const VTABLE: u32 = 0x8081_8CE0;


/// Builds the `cobTower` course object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80785830` at `0x80785830` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785830_FUN_80785830.c`
///
/// # Arguments
/// * `actor` - writable `cobTower` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, stores `-1` at `+0x184`, installs vtable
/// `0x80818CE0`, initialises the model setup at `+0x188` and the model
/// interface at `+0x1A4`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal.
pub unsafe fn da_wm_tower_ctor(actor: usize) -> usize {
    let tower = DaWmTower::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    tower.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmTower::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, tower.heap_allocator_addr());
    abi_call1!(SMDL_CT, tower.model_addr());
    actor
}


/// Registers an unnamed class object.
///
/// # Original
/// `FUN_80785BB0`, `0x80785BB0`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/80785bb0_FUN_80785bb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80818C9C..0x80818CB0` and `0x80832C5C`; calls [`push_registry_node_80600160`]
/// with node `0x80832C50`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn register_class_object_80785bb0() {
    platform::write_u32(crate::platform::rel(0x8081_8C9C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_8CA8), platform::read_u32(crate::platform::rel(0x807C_F924)));
    platform::write_u32(crate::platform::rel(0x8081_8CAC), platform::read_u32(crate::platform::rel(0x807C_F928)));
    platform::write_u32(crate::platform::rel(0x8081_8CB0), platform::read_u32(crate::platform::rel(0x807C_F92C)));
    push_registry_node_80600160(0, crate::platform::rel(0x8078_5C40), crate::platform::rel(0x8083_2C50));
    platform::write_u32(crate::platform::rel(0x8083_2C5C), platform::read_u32(0x8042_CF84));
}

/// Loads `g3d/model.brres` and binds the `cobTower` pane.
///
/// # Original
/// - Ghidra: `FUN_80785a50` at `0x80785A50` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785a50_FUN_80785a50.c`
///
/// # Arguments
/// * `actor` - object built by [`da_wm_tower_ctor`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens/closes the archive, stores the resource at `+0x1A4`, binds the pane
/// and starts the model animation.
///
/// # Safety
/// `actor` must be live with `+0x188`/`+0x1A4` initialised.
///
/// # Confidence
/// high - both resource strings and every offset are literal.
pub unsafe fn da_wm_tower_create_model(actor: usize) {
    let tower = DaWmTower::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        tower.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_COBTOWER)
    ));
    let pane = abi_call2!(
        RES_FILE_GET_RES_MDL,
        (resource.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(STR_COBTOWER)
    );
    let mut root = crate::platform::GuestLocal::new( pane);
    abi_call6!(
        SMDL_CREATE,
        tower.model_addr(),
        (root.as_mut_ptr() as *mut u32) as u32,
        tower.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, tower.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, tower.heap_allocator_addr());
}

/// Copies the `cobTower` transform into its model object.
///
/// # Original
/// - Ghidra: `FUN_80785b00` at `0x80785B00` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785b00_FUN_80785b00.c`
///
/// # Arguments
/// * `actor` - object whose `+0x100..+0x104` rotation is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds `actor + 0x7C` and calls three virtual writers on `actor + 0x1A4`.
///
/// # Safety
/// `actor` must be live and its `+0x1A4` model interface must be initialised.
///
/// # Confidence
/// medium - the rotation copies are literal; the `0x8016xxxx` callees are
/// identified by argument shape only.
pub unsafe fn da_wm_tower_calc_model(actor: usize) {
    let tower = DaWmTower::at(actor);
    let body = DBaseActor::at(actor);
    let mut rot_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut rot_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut rot_z = crate::platform::GuestLocal::new(body.angle().z() as u16);
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        (rot_x.as_mut_ptr() as *mut u16) as u32,
        (rot_y.as_mut_ptr() as *mut u16) as u32,
        (rot_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, tower.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, tower.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, tower.model_addr(), 0);
}
