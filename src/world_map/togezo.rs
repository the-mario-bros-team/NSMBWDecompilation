//! `daWmTogezo_c`: the Spiny of the world map (`togezo` model), 6 functions.
//!
//! Start at [`da_wm_togezo_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmTogezo`] view of guest memory
//! (`layouts/worldmap/daWmTogezo_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmPlayer, DaWmTogezo};
use super::engine::*;

/// `"g3d/togezo.brres"`
const STR_G3D_TOGEZO_BRRES: usize = 0x8081_8A00;
/// `"togezo"`
const STR_TOGEZO: usize = 0x8081_8A14;
/// `daWmTogezo_c`'s vtable.
const VTABLE: u32 = 0x8081_8A20;


/// Builds a `togezo` (spiny) course actor in caller-provided storage.
///
/// Runs the shared base constructor `0x800F5FD0`, installs vtable
/// `0x80818A20`, initialises the model instance at `+0x188`, clears the
/// resource handle at `+0x1A4`, builds the animation object at `+0x1A8` and
/// creates one animation slot at `+0x1E8` with the shared callbacks
/// `0x806F0060`/`0x8064B270`.
///
/// # Original
/// - Ghidra: `FUN_807840f0` at `0x807840F0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807840f0_FUN_807840f0.c`
///
/// # Arguments
/// * `actor` - writable `togezo` actor storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0` and `0x802DC9A0` and writes
/// the vtable, the resource slot and the animation setup.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - the vtable, every offset and the animation-slot count are literal.
pub unsafe fn da_wm_togezo_ctor(actor: usize) -> usize {
    let togezo = DaWmTogezo::at(actor);
    // observed: 0x800F5FD0 is the shared actor base constructor; its `this`
    // argument is dropped in every export, so the actor is passed explicitly.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    platform::write_u32(actor + DaWmTogezo::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, togezo.heap_allocator_addr());
    togezo.set_unk_1a4(0);
    abi_call1!(MDL_CT, togezo.model_addr());
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}


/// Loads `g3d/togezo.brres` and binds the `togezo` pane.
///
/// # Original
/// - Ghidra: `FUN_80784360` at `0x80784360` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784360_FUN_80784360.c`
///
/// # Arguments
/// * `actor` - the actor built by [`da_wm_togezo_ctor`]; model setup at `+0x188`,
///   resource handle at `+0x1A4`, animation object at `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens and closes the model archive, stores the resource at `+0x1A4` and
/// binds/plays the animation. Observable audio/streaming side effects live
/// behind `0x800DF180`.
///
/// # Safety
/// `actor` must be a live actor whose `+0x188` model setup is initialised.
///
/// # Confidence
/// high - both resource strings and every offset are literal.
pub unsafe fn da_wm_togezo_create_model(actor: usize) {
    let togezo = DaWmTogezo::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        togezo.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let resource = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_G3D_TOGEZO_BRRES),
        crate::platform::rel(STR_TOGEZO)
    );
    togezo.set_unk_1a4(resource);
    // observed: the archive lookup takes the address of the resource slot.
    let mut pane = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A4, crate::platform::rel(STR_TOGEZO)));
    abi_call6!(
        MDL_CREATE,
        togezo.model_addr(),
        (pane.as_mut_ptr() as *mut u32) as u32,
        togezo.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A30, togezo.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, togezo.heap_allocator_addr());
}

/// Copies the actor transform and rotation into the bound model object.
///
/// The rotation triple at `+0x100..+0x104` is rebuilt through `0x801C0BD0`
/// and `0x8016EF50`, then applied together with the position matrix `+0x7C`
/// and the scale/offset vector `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_80784410` at `0x80784410` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784410_FUN_80784410.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x100..+0x104` rotation words are copied.
/// * `model` - model object that receives the transform.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds `actor + 0x7C` and calls three virtual writers on `model`.
///
/// # Safety
/// Both objects must be live; `model` must expose the `0x8016A1xx` layout.
///
/// # Confidence
/// medium - the word/rotation copies are literal; the three unprototyped
/// `0x8016xxxx` calls are identified as transform writers by argument shape
/// only. The three `+0xAC..+0xB4` copies in the export are dead stores and are
/// omitted.
pub unsafe fn da_wm_togezo_calc_model(actor: usize, model: usize) {
    let body = DBaseActor::at(actor);
    // observed: the three halfwords go to `8`, `0xC` and `0x10(r1)`, whose
    // addresses are handed to `0x8016EF50`.
    let mut rot_x = crate::platform::GuestLocal::at_frame(0x8, body.angle().x() as u16);
    let mut rot_y = crate::platform::GuestLocal::at_frame(0xC, body.angle().y() as u16);
    let mut rot_z = crate::platform::GuestLocal::at_frame(0x10, body.angle().z() as u16);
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
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, model, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, model, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, model, 0);
}

/// Drops the actor from the camera onto a point just below it.
///
/// Zeroes the three speed/offset words at `+0xDC..+0xE4`, copies the camera
/// position (`0x8042A1A0 + 0xAC..+0xB4`) into the actor position and pulls it
/// down by the constant at `0x807CF8D8`.
///
/// # Original
/// - Ghidra: `FUN_807844d0` at `0x807844D0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807844d0_FUN_807844d0.c`
///
/// # Arguments
/// * `actor` - actor that receives the camera position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0xAC..+0xB4` and clears `+0x224`.
///
/// # Safety
/// The global at `0x8042A1A0` must hold a live camera/player object.
///
/// # Confidence
/// medium - all stores are literal; the role of `+0x224` is `// unknown:`.
pub unsafe fn drop_actor_below_camera_807844d0(actor: usize) {
    let togezo = DaWmTogezo::at(actor);
    let body = DBaseActor::at(actor);
    let zero = platform::read_u32(crate::platform::rel(0x807C_F8B0));
    body.scale().set_x(f32::from_bits(zero));
    body.scale().set_y(f32::from_bits(zero));
    body.scale().set_z(f32::from_bits(zero));
    let source = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(source);
    body.pos().set_x(demo.unk_ac());
    let y = demo.unk_b0();
    body.pos().set_z(demo.unk_b4());
    body.pos().set_y(y - platform::read_f32(crate::platform::rel(0x807C_F8D8)));
    togezo.set_unk_224(0);
}

/// Starts the `togezo` actor at an offset from the camera target.
///
/// Stores the previous position at `+0xB8..+0xC0`, then spawns the actor's
/// effect/factory through `0x800F69F0` at a point offset by the constants at
/// `0x807CF8DC` (x) and `0x807CF8E0` (y), scaled by `0x807CF8C0`/`0x807CF8C4`.
///
/// # Original
/// - Ghidra: `FUN_80784650` at `0x80784650` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784650_FUN_80784650.c`
///
/// # Arguments
/// * `actor` - actor being started.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the active flag `+0x124`, clears the rotation word `+0x100`, copies
/// the camera position into `+0xAC..+0xC0` and calls the spawn factory with
/// `0x80377DE0` as the state descriptor.
///
/// # Safety
/// The globals `0x8042A1A0` (camera/player) and `0x8042A18C` (scene) must hold
/// live objects.
///
/// # Confidence
/// medium - the offsets, the flag and the factory address are literal; the
/// spawn argument layout is reconstructed from the eight-argument call and the
/// three float constants.
pub unsafe fn start_togezo_at_offset_80784650(actor: usize) {
    let body = DBaseActor::at(actor);
    body.set_draw_enabled(true);
    body.angle().set_x(0);
    let camera = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(camera);
    let demo = DWmDemoActor::at(camera);
    let x = demo.unk_ac().to_bits();
    let y = demo.unk_b0().to_bits();
    let z = demo.unk_b4().to_bits();
    body.pos().set_x(f32::from_bits(x));
    body.pos().set_y(f32::from_bits(y));
    body.pos().set_z(f32::from_bits(z));
    body.prev_pos().set_x(f32::from_bits(x));
    body.prev_pos().set_y(f32::from_bits(y));
    body.prev_pos().set_z(f32::from_bits(z));
    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        (point.as_mut_ptr() as *mut f32) as u32,
        platform::read_u32(0x8042_A18C),
        wm_player.unk_22c()
    );
    let spawn = crate::platform::GuestLocal::new( [
        point[0] - platform::read_f32(crate::platform::rel(0x807C_F8DC)),
        point[1] + platform::read_f32(crate::platform::rel(0x807C_F8E0)),
        point[2],
    ]);
    let scale = platform::read_f32(crate::platform::rel(0x807C_F8B0));
    call_f32x3_u32x5(
        0x800F_69F0,
        platform::read_f32(crate::platform::rel(0x807C_F8B8)),
        platform::read_f32(crate::platform::rel(0x807C_F8C0)) * scale,
        platform::read_f32(crate::platform::rel(0x807C_F8C4)) * scale,
        actor as u32,
        ((spawn.as_ptr() as *const [f32; 3])) as u32,
        0,
        0x2D,
        0x8037_7DE0,
    );
}

/// Ends the ride when the actor has landed.
///
/// Runs the landing test `0x800F64E0`/`0x800F6AB0`; on success it clears the
/// active flag `+0x124`, emits the two interface events `0x0E`/`0x56` and calls
/// the state slot at vtable `+0x68`.
///
/// # Original
/// - Ghidra: `FUN_80784740` at `0x80784740` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784740_FUN_80784740.c`
///
/// # Arguments
/// * `actor` - actor being ticked.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x124`, signals `0x8042A26C`/`0x8042A27C` and invokes the state
/// handler at vtable offset `+0x68`.
///
/// # Safety
/// `actor` must be live and its vtable resident.
///
/// # Confidence
/// medium - the guard and the two event ids are literal; `0x800F64E0` and
/// `0x800F6AB0` are identified as the landing timer/test by call shape.
pub unsafe fn end_ride_on_landing_80784740(actor: usize) {
    let togezo = DaWmTogezo::at(actor);
    let body = DBaseActor::at(actor);
    abi_call3!(D_WM_DEMO_ACTOR_ROT_DIRECTION_X, actor, 2000, 1);
    if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor) != 0 {
        abi_call1!(0x800F_6CB0, actor);
        body.set_draw_enabled(false);
        abi_call5!(
            D_WM_EFFECT_MANAGER_PLAY_EFFECT,
            platform::read_u32(0x8042_A26C),
            0x0E,
            body.pos().addr,
            0,
            0
        );
        abi_call4!(
            D_WM_SE_MANAGER_PLAY_SOUND,
            platform::read_u32(0x8042_A27C),
            0x56,
            body.pos().addr,
            1
        );
        let vtable = platform::read_u32(actor + DaWmTogezo::OFFSET_VPTR) as usize;
        abi_call1!(platform::read_u32(vtable + 0x68) as usize, actor);
    }
}
