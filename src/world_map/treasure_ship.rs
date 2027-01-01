//! `daWmTreasureShip_c`: the treasure ship of the world map, 11 functions.
//!
//! Start at [`da_wm_treasure_ship_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmTreasureShip`] view of guest memory
//! (`layouts/worldmap/daWmTreasureShip_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{ActorProf296, DBaseActor, DWCamera, DWmActor, DWmDemoActor, DaWmTreasureShip, FBase, Rec80786000Course, Rec80786290Course};
use super::engine::*;

/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_8D98;
/// `"cobTreasureShip"`
const STR_COBTREASURESHIP: usize = 0x8081_8DA8;
/// `daWmTreasureShip_c`'s vtable.
const VTABLE: u32 = 0x8081_8DB8;


/// Builds the `cobTreasureShip` course object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80785c90` at `0x80785C90` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785c90_FUN_80785c90.c`
///
/// # Arguments
/// * `actor` - writable `cobTreasureShip` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x80818DB8`, initialises the
/// model setup at `+0x184` and the model interface at `+0x1A0`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal.
pub unsafe fn da_wm_treasure_ship_ctor(actor: usize) -> usize {
    let treasure_ship = DaWmTreasureShip::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    platform::write_u32(actor + DaWmTreasureShip::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, treasure_ship.heap_allocator_addr());
    abi_call1!(SMDL_CT, treasure_ship.model_addr());
    actor
}


/// Runs the treasure ship's per-frame model update when it is active.
///
/// # Original
/// - Ghidra: `FUN_80785e50` at `0x80785E50` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785e50_FUN_80785e50.c`
///
/// # Arguments
/// * `actor` - live treasure-ship object; active flag `+0x1AC`, model
///   interface `+0x1A0`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls the model-interface slot at `+0x14` when `+0x1AC` is set.
///
/// # Safety
/// `actor` must be live and `+0x1A0` must hold a live interface object.
///
/// # Confidence
/// medium - the flag test and the vtable slot are literal; the export loses
/// the virtual call's arguments, so the interface object is passed as `this`.
pub unsafe fn draw_treasure_ship_model_80785e50(actor: usize) -> u32 {
    let treasure_ship = DaWmTreasureShip::at(actor);
    if treasure_ship.unk_1ac() != 0 {
        let vtable = platform::read_u32(treasure_ship.model_addr() as usize) as usize;
        // inferred: the interface object at +0x1A0 is the `this` pointer that
        // Ghidra dropped from the indirect call.
        abi_call1!(platform::read_u32(vtable + 0x14) as usize, treasure_ship.model_addr());
    }
    1
}

/// Loads `g3d/model.brres` and binds the `cobTreasureShip` pane.
///
/// # Original
/// - Ghidra: `FUN_80785ea0` at `0x80785EA0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785ea0_FUN_80785ea0.c`
///
/// # Arguments
/// * `actor` - object built by [`da_wm_treasure_ship_ctor`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens/closes the archive, stores the resource at `+0x1A0`, binds the pane
/// and starts the model animation.
///
/// # Safety
/// `actor` must be live with `+0x184`/`+0x1A0` initialised.
///
/// # Confidence
/// high - both resource strings and every offset are literal.
pub unsafe fn da_wm_treasure_ship_create_model(actor: usize) {
    let treasure_ship = DaWmTreasureShip::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        treasure_ship.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBTREASURESHIP),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    ));
    let pane = abi_call2!(
        RES_FILE_GET_RES_MDL,
        (resource.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(STR_COBTREASURESHIP)
    );
    let mut root = crate::platform::GuestLocal::new( pane);
    abi_call6!(
        SMDL_CREATE,
        treasure_ship.model_addr(),
        (root.as_mut_ptr() as *mut u32) as u32,
        treasure_ship.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, treasure_ship.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, treasure_ship.heap_allocator_addr());
}

/// Copies the treasure-ship transform into its model object.
///
/// # Original
/// - Ghidra: `FUN_80785f50` at `0x80785F50` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785f50_FUN_80785f50.c`
///
/// # Arguments
/// * `actor` - object whose `+0x100..+0x104` rotation is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds `actor + 0x7C` and calls three virtual writers on `actor + 0x1A0`.
///
/// # Safety
/// `actor` must be live and its `+0x1A0` model interface must be initialised.
///
/// # Confidence
/// medium - the rotation copies are literal; the `0x8016xxxx` callees are
/// identified by argument shape only.
pub unsafe fn da_wm_treasure_ship_calc_model(actor: usize) {
    let treasure_ship = DaWmTreasureShip::at(actor);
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
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, treasure_ship.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, treasure_ship.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, treasure_ship.model_addr(), 0);
}

/// Dispatches a course-object event to the moving-platform actor's handlers.
///
/// Event `0x21` records the target object and snaps the actor to the camera;
/// event `0x22` runs the path update; event `4` either releases the actor or
/// restores its saved position. Every other event just marks the actor done.
///
/// # Original
/// - Ghidra: `FUN_80786000` at `0x80786000` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786000_FUN_80786000.c`
///
/// # Arguments
/// * `actor` - the event receiver; state at `+0x1B0`, flags `+0x1AC`/`+0x1AD`.
/// * `event` - event id; `-1` is ignored.
/// * `flag` - non-zero enables the enter-side handlers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC..+0x1C0`, the global course slots `+0x378`/`+0x37C` and the
/// done flag `+0x139`, and calls `0x80786170`, `0x80786290`, `0x80786330` or
/// `0x80786180`.
///
/// # Safety
/// `actor` must be live; the `0x8042A18C` scene and `0x80429F7C` course objects
/// must be initialised.
///
/// # Confidence
/// medium - every branch and constant is literal; the position call
/// `0x80100200` prints only two arguments here (the third is dropped by the
/// export) and `0x80786180` is called by address because its float-spline
/// body is deferred.
pub unsafe fn d_file_select_vt_0x60(actor: usize, event: i32, flag: i32) {
    let treasure_ship = DaWmTreasureShip::at(actor);
    let demo = DWmDemoActor::at(actor);
    let body = DBaseActor::at(actor);
    if event == -1 {
        return;
    }
    if flag != 0 {
        if event == 0x21 {
            // 0x80786040/0x80786044: both words are loaded before the calls and kept.
            let scene = platform::read_u32(0x8042_A18C);
            let course = platform::read_u32(0x8042_9F7C) as usize;
            treasure_ship.set_unk_1ac(1);
            body.angle().set_y(0x4000);
            let target = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x296, 0) as usize;
            let target_obj = ActorProf296::at(target);
            treasure_ship.set_unk_1c4(target_obj.unk_1b4());
            let point = crate::platform::GuestLocal::at_frame_unwritten(8, [0.0f32; 3]);
            // 0x8078607C loads the target point index into r5.
            abi_call3!(
                0x8010_0200,
                (point.as_mut_ptr() as *mut f32) as u32,
                scene,
                target_obj.unk_1b4()
            );
            treasure_ship.set_unk_1b8(point[0].to_bits());
            treasure_ship.set_unk_1bc(point[1]);
            treasure_ship.set_unk_1c0(point[2].to_bits());
            body.pos().set_x(point[0]);
            body.pos().set_z(point[2]);
            body.pos()
                .set_y(point[1] + platform::read_f32(crate::platform::rel(0x807C_F934)));
            Rec80786000Course::at(course).set_unk_37c(treasure_ship.unk_1c4());
            Rec80786000Course::at(course).set_unk_378(platform::read_u8(0x8042_A24E) as u32);
            treasure_ship.set_unk_1ad(0);
        } else if event == 0x22 {
            set_field_1b0_80786170(actor);
        } else if event == 4 && treasure_ship.unk_1ad() != 0 {
            abi_call1!(crate::platform::rel(0x8078_6290), actor);
        }
    }
    if event == 0x22 {
        abi_call1!(crate::platform::rel(0x8078_6180), actor);
    } else if event == 4 {
        if treasure_ship.unk_1ad() == 0 {
            demo.set_unk_139(1);
        } else {
            restore_saved_treasure_ship_position_80786330(actor);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Sets the moving-platform phase to 5.
///
/// # Original
/// - Ghidra: `FUN_80786170` at `0x80786170` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786170_FUN_80786170.c`
///
/// # Arguments
/// * `actor` - event receiver from [`d_file_select_vt_0x60`]; the export prints no
///   argument but the only caller passes the actor in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the phase word `+0x1B0`.
///
/// # Safety
/// `actor` must be writable at `+0x1B0`.
///
/// # Confidence
/// medium - a single literal store; the argument is recovered from the caller
/// because Ghidra prints the callee as `void f(void)`.
pub unsafe fn set_field_1b0_80786170(actor: usize) {
    let treasure_ship = DaWmTreasureShip::at(actor);
    treasure_ship.set_unk_1b0((5) as i32);
}

/// Restarts the path from a new target object.
///
/// Looks up a position with `0x80772BD0`, stores it at `+0x1B4..+0x1C0`, and
/// publishes it into the global course object for the next frame.
///
/// # Original
/// - Ghidra: `FUN_80786290` at `0x80786290` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786290_FUN_80786290.c`
///
/// # Arguments
/// * `actor` - event receiver; target handle `+0x1C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1B4..+0x1C0`, resets the phase `+0x1B0`, and writes the course
/// slots `+0x378`/`+0x37C` of `0x80429F7C`.
///
/// # Safety
/// The scene `0x8042A18C` and course `0x80429F7C` globals must be live.
///
/// # Confidence
/// medium - all offsets and the call order are literal; `0x80772BD0` is
/// identified as a position lookup by its arguments and result use.
pub unsafe fn restart_path_from_target_80786290(actor: usize) {
    let treasure_ship = DaWmTreasureShip::at(actor);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let target = abi_call3!(crate::platform::rel(0x8077_2BD0), scene, 0, treasure_ship.unk_1c4());
    treasure_ship.set_unk_1b4(target);
    let point = crate::platform::GuestLocal::at_frame_unwritten(8, [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        (point.as_mut_ptr() as *mut f32) as u32,
        scene,
        target
    );
    treasure_ship.set_unk_1b8(point[0].to_bits());
    treasure_ship.set_unk_1bc(point[1]);
    treasure_ship.set_unk_1c0(point[2].to_bits());
    Rec80786290Course::at(course).set_unk_37c(treasure_ship.unk_1b4());
    Rec80786290Course::at(course).set_unk_378(platform::read_u8(0x8042_A24E) as u32);
    treasure_ship.set_unk_1b0((0) as i32);
}

/// Restores the saved position and marks the platform done.
///
/// # Original
/// - Ghidra: `FUN_80786330` at `0x80786330` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786330_FUN_80786330.c`
///
/// # Arguments
/// * `actor` - event receiver.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0x1B4` into `+0x1C4` and `+0x1B8..+0x1C0` into `+0xAC..+0xB4`,
/// then sets the done flag `+0x139`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - five literal copies and one flag store.
pub unsafe fn restore_saved_treasure_ship_position_80786330(actor: usize) {
    let treasure_ship = DaWmTreasureShip::at(actor);
    let demo = DWmDemoActor::at(actor);
    let body = DBaseActor::at(actor);
    treasure_ship.set_unk_1c4(treasure_ship.unk_1b4());
    body.pos().set_x(f32::from_bits(treasure_ship.unk_1b8()));
    body.pos().set_y(treasure_ship.unk_1bc());
    body.pos().set_z(f32::from_bits(treasure_ship.unk_1c0()));
    demo.set_unk_139(1);
}

/// Reads the object id packed into bits `16..23` of the actor flags word.
///
/// # Original
/// - Ghidra: `FUN_80786360` at `0x80786360` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786360_FUN_80786360.c`
///
/// # Arguments
/// * `actor` - object whose `+0x04` flags word is read.
///
/// # Returns
/// The id, or `0xFFFFFFFF` when the byte is `0xFF` (no target).
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be readable at `+0x04`.
///
/// # Confidence
/// high - one shift/mask and one sentinel test.
pub unsafe fn read_packed_object_id_80786360(actor: usize) -> u32 {
    let fbase = FBase::at(actor);
    let value = (fbase.params() >> 0x10) & 0xFF;
    if value == 0xFF {
        return 0xFFFF_FFFF;
    }
    value
}

/// Snaps the platform onto the object named by its packed id.
///
/// When [`read_packed_object_id_80786360`] returns a real id the actor is marked active, moved to
/// that object's position (raised by `0x807CF948`) and remembers the handle at
/// `+0x1C4`; otherwise the active flags are cleared. Either way the rotation
/// word, previous position and speed are reset.
///
/// # Original
/// - Ghidra: `FUN_80786380` at `0x80786380` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786380_FUN_80786380.c`
///
/// # Arguments
/// * `actor` - event receiver.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1AC..+0x1AD`, `+0xAC..+0xB4`, `+0x128..+0x134`, `+0x1C4` and the
/// rotation word `+0x102`.
///
/// # Safety
/// The scene `0x8042A18C` must hold a live object.
///
/// # Confidence
/// medium - every offset and call is literal; the first `0x80786360` call
/// prints with no argument and is re-issued with the actor below.
pub unsafe fn snap_ship_to_object_80786380(actor: usize) {
    let treasure_ship = DaWmTreasureShip::at(actor);
    let wm = DWmActor::at(actor);
    let body = DBaseActor::at(actor);
    let scene = platform::read_u32(0x8042_A18C);
    let target = read_packed_object_id_80786360(actor);
    if target == 0xFFFF_FFFF {
        treasure_ship.set_unk_1ad(0);
        treasure_ship.set_unk_1ac(0);
    } else {
        treasure_ship.set_unk_1ad(1);
        treasure_ship.set_unk_1ac(1);
        let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call3!(0x8010_0200, (point.as_mut_ptr() as *mut f32) as u32, scene, target);
        body.pos().set_x(point[0]);
        body.pos().set_z(point[2]);
        body.pos().set_y(point[1] + platform::read_f32(crate::platform::rel(0x807C_F948)));
        treasure_ship.set_unk_1c4(read_packed_object_id_80786360(actor));
    }
    body.angle().set_y(0x4000);
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F94C))));
}

/// Runs the three-state rail alignment machine of the `cobKoopaShip`-family
/// object.
///
/// State `5` samples the spline `0x8015F140` at `+0x1BC` towards `+0xB0` with
/// `(0.008, 5.0, 1.0)` and enters the countdown when the result is within
/// `FLT_EPSILON`; state `6` counts `+0x1C8` down and then arms the scene's
/// `+0x604`/`+0x5F4`/`+0x5F0`/`+0x624`/`+0x608` hand-over; state `7` sets
/// `+0x139` once the scene's `+0x5F4` pointer is released.
///
/// # Original
/// - Ghidra: `FUN_80786180` at `0x8078_6180` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786180_FUN_80786180.c`
/// - Raw words: `r31 = 0x807CF930` feeds `+0x8`/`+0xC`/`+0x10`/`+0x14`, i.e.
///   `0x807CF938` = 0.008, `0x807CF93C` = 5.0, `0x807CF940` = 1.0 and
///   `0x807CF944` = `FLT_EPSILON`; `bl 0x8015F140` receives `r3 = this + 0xB0`
///   and `f1 = *(this + 0x1BC)`; `4C401382` is the `cror` that folds the
///   `fabs`/`frsp` test; `lwz r6,-0x570C(r4)` is the scene `0x8042A284`.
///
/// # Arguments
/// * `this` - rail-rider object: state `+0x1B0`, spline position `+0x1BC`,
///   countdown `+0x1C8`, position `+0xAC..+0xB4`, active byte `+0x139`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8015F140` and writes the scene hand-over words
/// `0x8042A284 + 0x5F0`, `+0x5F4`, `+0x604`, `+0x608`, `+0x624`.
///
/// # Safety
/// `this` and the scene at `0x8042A284` must be live.
///
/// # Confidence
/// high - the state ids, the four float constants, the branch polarity and all
/// six scene words are literal.
pub unsafe fn run_ship_settle_camera_machine_80786180(this: usize) {
    let treasure_ship = DaWmTreasureShip::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    let scene = platform::read_u32(0x8042_A284) as usize;
    let wm_camera = DWCamera::at(scene);

    match treasure_ship.unk_1b0() {
        5 => {
            let delta = call_f32x4_u32(
                S_LIB_ADD_CALC,
                treasure_ship.unk_1bc(),
                platform::read_f32(crate::platform::rel(0x807C_F938)),
                platform::read_f32(crate::platform::rel(0x807C_F93C)),
                platform::read_f32(crate::platform::rel(0x807C_F940)),
                (this + 0xB0) as u32,
            )
            .abs();
            if delta <= platform::read_f32(crate::platform::rel(0x807C_F944)) {
                treasure_ship.set_unk_1c8(0x3C);
                treasure_ship.set_unk_1b0(6);
            }
        }
        6 => {
            if treasure_ship.unk_1c8() > 0 {
                treasure_ship.set_unk_1c8(treasure_ship.unk_1c8() - 1);
            }
            if treasure_ship.unk_1c8() == 0 {
                wm_camera.set_unk_604(7);
                wm_camera.set_unk_5f4((body.pos().addr) as i32);
                wm_camera.set_unk_5f0((0) as i32);
                wm_camera.set_unk_624(0);
                wm_camera.set_unk_608((0) as i32);
                treasure_ship.set_unk_1b0(7);
            }
        }
        7 => {
            if (wm_camera.unk_5f4() as u32) == 0 {
                demo.set_unk_139(1);
            }
        }
        _ => {}
    }
}
