//! `daWmSinkShip_c`: the sinking ship of the world map, 4 functions.
//!
//! Start at [`da_wm_sink_ship_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmSinkShip`] view of guest memory
//! (`layouts/worldmap/daWmSinkShip_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DaWmSinkShip};

/// `"cobSunkenShip"`
const STR_COBSUNKENSHIP: usize = 0x8081_7DD0;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_7DC0;
/// `daWmSinkShip_c`'s vtable.
const VTABLE: u32 = 0x8081_7DE0;


/// Constructs the `+0x184`-family class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_807794a0` at `0x807794A0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807794a0_FUN_807794a0.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the actor base constructor `0x800F5FD0`, writes `-1` at `+0x184`,
/// installs vtable `0x8081_7DE0` at `+0x60`, initialises the model interface at
/// `+0x188` and the animation object at `+0x1A4`.
///
/// # Safety
/// `actor` must be aligned and at least `0x1A8` bytes large.
///
/// # Confidence
/// high - base constructor, both stores, the vtable literal and the two member
/// constructors are all explicit.
pub unsafe fn da_wm_sink_ship_ctor(actor: usize) -> usize {
    let sink_ship = DaWmSinkShip::at(actor);
    // observed: 0x800F5FD0 is the shared actor base constructor; Ghidra drops
    // its `this`, which is still `r3` at the call site.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    sink_ship.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmSinkShip::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, sink_ship.heap_allocator_addr());
    abi_call1!(SMDL_CT, sink_ship.model_addr());
    actor
}


/// Loads the `cobSunkenShip` model for a world-map sand pillar.
///
/// Creates the resource accessor at `+0x188`, loads
/// `g3d/model.brres` and binds the `cobSunkenShip` resource into the model
/// adapter at `+0x1A4`, then releases the temporary accessor.
///
/// # Original
/// `FUN_807796C0`, `0x807796C0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/807796c0_FUN_807796c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - `daWmSandPillar_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the accessor/model binding, writes `+0x1A4`, and calls
/// `0x800F2A20`/`0x800690E0`.
///
/// # Safety
/// `actor` must be live and the archive/resource system initialised.
///
/// # Confidence
/// medium - the calls and strings are explicit; the class name is
/// `// inferred:` from the adjacent `daWmSandPillar_c` state table.
pub unsafe fn da_wm_sink_ship_create_model(actor: usize) {
    let sink_ship = DaWmSinkShip::at(actor);
    // unknown: 0x800690C0 constructs a resource accessor; G_GAME_HEAP is a
    // main.dol allocator/arena handle and 0x20 the alignment.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        sink_ship.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads the BRRES whose archive path is 0x80817DC0.
    let mut binding = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBSUNKENSHIP),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
    )]);
    let mut model_name = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_MDL,
        (binding.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(STR_COBSUNKENSHIP),
    ));
    // unknown: 0x8016A3A0 constructs one model-part adapter (0x20 = animation).
    abi_call6!(
        SMDL_CREATE,
        sink_ship.model_addr(),
        (model_name.as_mut_ptr() as *mut u32) as u32,
        sink_ship.heap_allocator_addr(),
        0x20,
        1,
        0,
    );
    abi_call1!(0x800F_2A20, sink_ship.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, sink_ship.heap_allocator_addr());
}

/// Registers an unnamed class object.
///
/// # Original
/// `FUN_80779820`, `0x80779820`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/80779820_FUN_80779820.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80817D9C..0x80817DB0` and `0x80832B9C`; calls [`push_registry_node_80600160`]
/// with node `0x80832B90`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn register_class_object_80779820() {
    platform::write_u32(crate::platform::rel(0x8081_7D9C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_7DA8), platform::read_u32(crate::platform::rel(0x807C_F59C)));
    platform::write_u32(crate::platform::rel(0x8081_7DAC), platform::read_u32(crate::platform::rel(0x807C_F5A0)));
    platform::write_u32(crate::platform::rel(0x8081_7DB0), platform::read_u32(crate::platform::rel(0x807C_F5A4)));
    push_registry_node_80600160(0, crate::platform::rel(0x8077_98B0), crate::platform::rel(0x8083_2B90));
    platform::write_u32(crate::platform::rel(0x8083_2B9C), platform::read_u32(0x8042_CF84));
}

/// Rebuilds the actor matrix and binds it to the `+0x1A4` holder.
///
/// # Original
/// - Ghidra: `FUN_80779770` at `0x80779770` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779770_FUN_80779770.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; position `+0xAC`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, holder `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the transform, applies the three rotations, copies the transform and
/// `+0xDC` node into the `+0x1A4` holder and enables its draw adapter.
///
/// # Safety
/// `this` must be live and the holder at `+0x1A4` initialised.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`da_wm_sand_pillar_calc_model`] with the holder base
/// changed to `+0x1A4`.
pub unsafe fn da_wm_sink_ship_calc_model(this: usize) {
    let sink_ship = DaWmSinkShip::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let mut angle_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut angle_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut angle_z = crate::platform::GuestLocal::new(body.angle().z() as u16);

    call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());

    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, sink_ship.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, sink_ship.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, sink_ship.model_addr(), 0);
}
