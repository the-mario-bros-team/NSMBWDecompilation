//! `daWmAnchor_c`: the anchor of the airship on the world map (`cobAnchor`
//! model), 6 functions.
//!
//! Start at [`da_wm_anchor_ctor`] (the constructor). The fields are typed by the
//! [`DaWmAnchor`] view of guest memory (`layouts/worldmap/daWmAnchor_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DWmActor, DaWmAnchor, Rec8075ab00Found, SceneA18C};
use super::engine::*;

/// `"cobAnchor"`
const STR_COBANCHOR: usize = 0x8081_4300;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_42F0;
/// `daWmAnchor_c`'s vtable.
const VTABLE: u32 = 0x8081_4310;


/// Constructs a `da2DPlayer_c` actor in caller-provided storage.
///
/// Runs the shared base constructor `0x800F5FD0`, stores `-1` at `+0x184`,
/// installs vtable `0x80814310`, initialises the model instance at `+0x188`,
/// clears `+0x1A4`, builds the animation object at `+0x1A8`, and creates the
/// animation slot at `+0x1B4` with callbacks `0x806F0060`/`0x8064B270`.
///
/// # Original
/// `FUN_8075A6C0`, `0x8075A6C0`, 124 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a6c0_FUN_8075a6c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable `da2DPlayer_c` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x8016A2F0`, `0x802DC9A0` and writes the
/// fields listed above.
///
/// # Safety
/// `actor` must provide the full object size and be aligned.
///
/// # Confidence
/// high - the vtable and all offsets are explicit; the base-constructor `this`
/// at `0x800F5FD0` is reconstructed from the call shape shared by all 52 call
/// sites in the export.
pub unsafe fn da_wm_anchor_ctor(actor: usize) -> usize {
    let anchor = DaWmAnchor::at(actor);
    // observed: 0x800F5FD0 is a shared actor base constructor; all 52 call
    // sites in the export lose its `this`, so the actor is passed explicitly.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    anchor.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmAnchor::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, anchor.heap_allocator_addr());
    anchor.set_unk_1a4(0);
    abi_call1!(SMDL_CT, anchor.model_addr());
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}


/// Rebuilds the actor position and starts the model/animation update.
///
/// Copies the current position (`+0xAC..+0xB4`) into the previous-position
/// words at `+0x128..+0x134`, then calls the model loader, the colour/transform
/// setup and the spawn-position setup.
///
/// # Original
/// `FUN_8075A7F0`, `0x8075A7F0`, 100 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a7f0_FUN_8075a7f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls `0x8075A9A0`, `0x8075AA50`, `0x8075AB00` and writes four position
/// words. Ghidra loses the argument of the first call (`FUN_8075a9a0()`); the
/// Rust passes `actor`, as the callee body requires.
///
/// # Safety
/// `actor` must be live and the model/resource objects initialised.
///
/// # Confidence
/// high - the lost `this` is the only reconstruction.
pub unsafe fn rebuild_anchor_position_8075a7f0(actor: usize) -> u32 {
    let wm = DWmActor::at(actor);
    let body = DBaseActor::at(actor);
    abi_call1!(crate::platform::rel(0x8075_A9A0), actor);
    let previous_w = platform::read_u32(crate::platform::rel(0x807C_EB70));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(previous_w));
    abi_call1!(crate::platform::rel(0x8075_AA50), actor);
    abi_call1!(crate::platform::rel(0x8075_AB00), actor);
    1
}

/// Loads the `cobAnchor` BRRES model for the 2-D player.
///
/// Creates the model instance at `+0x188`, loads `g3d/model.brres` through
/// `0x800DF180`, binds the `cobAnchor` resource at `+0x1A4`, and builds the
/// animation object at `+0x1A8`.
///
/// # Original
/// `FUN_8075A9A0`, `0x8075A9A0`, 172 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a9a0_FUN_8075a9a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800690C0`, `0x800DF180`, `0x80239E30`, `0x8016A3A0`,
/// `0x800F2A20`, `0x800690E0`; writes `+0x1A4` and the model/animation objects.
///
/// # Safety
/// `actor` and the main.dol resource manager at `G_RES_MNG` must be valid.
///
/// # Confidence
/// high - the two string addresses (`0x80814300`, `0x808142F0`) identify the
/// `cobAnchor` resource and `g3d/model.brres` container.
pub unsafe fn da_wm_anchor_create_model(actor: usize) {
    let anchor = DaWmAnchor::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        anchor.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader; its first argument is
    // the resource manager at G_RES_MNG + 4.
    let resource = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBANCHOR),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    anchor.set_unk_1a4(resource);

    // observed: the C takes the address of the resource field, not its value.
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A4, crate::platform::rel(STR_COBANCHOR));
    abi_call6!(
        SMDL_CREATE,
        anchor.model_addr(),
        binding.as_ptr() as u32,
        anchor.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, anchor.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, anchor.heap_allocator_addr());
}

/// Applies the model's halfword source angles and colour to the actor.
///
/// Builds three two-halfword vectors from `+0x100`, `+0x102`, `+0x104`, applies
/// them through `0x8016EF50`, then copies the matrix and colour to the
/// animation object.
///
/// # Original
/// `FUN_8075AA50`, `0x8075AA50`, 176 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075aa50_FUN_8075aa50.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150`, `0x8016A1A0`.
/// Ghidra prints only the matrix argument of `0x801C0BD0`; the three float
/// locals it keeps (`+0xAC`, `+0xB0`, `+0xB4`) are that call's lost position
/// arguments, as the other `0x801C0BD0` call sites in the export show.
///
/// # Safety
/// `actor` must be live and the animation object at `+0x1A8` initialised.
///
/// # Confidence
/// medium - the halfword vectors are explicit, but the exact engine API of
/// `0x8016EF50` is not named.
pub unsafe fn da_wm_anchor_calc_model(actor: usize) {
    let anchor = DaWmAnchor::at(actor);
    let body = DBaseActor::at(actor);
    let source_x = body.angle().x() as u16;
    let source_y = body.angle().y() as u16;
    let source_z = body.angle().z() as u16;

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra lost them and printed only the matrix.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    // observed: each local is a two-halfword slot; the C sets only element 0
    // and leaves the second halfword unspecified.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = source_x;
    y[0] = source_y;
    z[0] = source_z;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, anchor.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, anchor.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, anchor.model_addr(), 0);
}

/// Places the 2-D player at the `cobKoopaShip` spawn or at the fallback point.
///
/// Looks up the `cobKoopaShip` object through the current scene, copies its
/// position into `+0xAC..+0xB4` (or writes a fallback constant), updates the
/// scene range check, and finally sets the colour/scale words at `+0xDC..+0xE4`
/// before calling [`set_unk_1f0_8075abe0`].
///
/// # Original
/// `FUN_8075AB00`, `0x8075AB00`, 220 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075ab00_FUN_8075ab00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80100530`, `0x801006E0`, `0x800F17B0`, `0x8075ABE0`; writes the
/// position and colour fields.
///
/// # Safety
/// The main.dol scene pointer at `0x8042A18C` and the actor must be valid.
///
/// # Confidence
/// medium - the `cobKoopaShip` string names the lookup, but the meaning of the
/// scene offsets `+0x338C` and `0xBF8` stride is inferred.
pub unsafe fn place_anchor_at_spawn_point_8075ab00(actor: usize) {
    let body = DBaseActor::at(actor);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    // observed 0x8075AB28: `lwz r4,0x42A8(0x8081)` - 0x808142A8 holds the pointer to the "cobKoopaShip" C string.
    let found = abi_call3!(0x8010_0530, scene as u32, platform::read_u32(crate::platform::rel(0x8081_42A8usize)), 0);

    if found == 0 {
        let fallback = platform::read_f32(crate::platform::rel(0x807C_EB80));
        body.pos().set_x(fallback);
        body.pos().set_y(fallback);
        body.pos().set_z(fallback);
    } else {
        let found = found as usize;
        let offset = Rec8075ab00Found::at(found).unk_8();
        let position = if offset == 0 {
            0
        } else {
            (found as isize + offset as isize) as usize
        };
        abi_call3!(DA_WM_MAP_GET_NODE_POS, scene as u32, position as u32, body.pos().addr);
    }

    // unknown: 0x800F17B0 updates the scene range object at
    // scene + scene[+0x338C] * 0xBF8 + 0x1A0.
    let index = world_scene.unk_338c() as isize;
    let range = (scene as isize + index * 0xBF8 + 0x1A0) as usize;
    abi_call2!(D_WM_MAP_MODEL_SET_ANCHOR_SHADOW, range as u32, 1);

    let colour = platform::read_f32(crate::platform::rel(0x807C_EB84));
    body.scale().set_x(colour);
    body.scale().set_y(colour);
    body.scale().set_z(colour);
    abi_call1!(crate::platform::rel(0x8075_ABE0), actor);
}

/// Clears the 2-D player reset word at `+0x1F0`.
///
/// # Original
/// `FUN_8075ABE0`, `0x8075ABE0`, 12 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075abe0_FUN_8075abe0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one word.
///
/// # Safety
/// `actor + 0x1F0` must be writable.
///
/// # Confidence
/// high - one store.
pub unsafe fn set_unk_1f0_8075abe0(actor: usize) {
    let anchor = DaWmAnchor::at(actor);
    anchor.set_unk_1f0(0);
}
