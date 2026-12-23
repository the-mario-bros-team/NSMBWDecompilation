//! `daWmCloud_c`: the cloud that carries the cloud world (`CS_W7_Cloud` model),
//! 7 functions.
//!
//! Start at [`da_wm_cloud_ctor`] (the constructor). The fields are typed by the
//! [`DaWmCloud`] view of guest memory (`layouts/worldmap/daWmCloud_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmIntCell;
use crate::game::layouts::{DBaseActor, DaWmCloud, RetResMdlGetResNode8023b2a0};
use super::engine::*;

/// Data table at `0x807C_ED30`, indexed by `update_cloud_node_visibility_807603d0`.
const TBL_807CED30: usize = 0x807C_ED30;

/// Data table at `0x8081_4E60`, indexed by `resolve_cloud_node_ids_80760340`.
const TBL_80814E60: usize = 0x8081_4E60;

/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_4ED0;
/// `"CS_W7_Cloud"`
const STR_CS_W7_CLOUD: usize = 0x8081_4EE8;
/// `daWmCloud_c`'s vtable.
const VTABLE: u32 = 0x8081_4EF8;


/// In-place constructor for the `0x80814EF8` actor.
///
/// # Original
/// - Ghidra: `FUN_8075FD00` at `0x8075FD00` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075fd00_FUN_8075fd00.c`
///
/// # Arguments
/// * `actor` - storage for the object.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, writes `-1` to `+0x184`, installs
/// vtable `0x80814EF8`, initialises `+0x18C`, clears `+0x1A8`, initialises the
/// model at `+0x1AC` and the `0x38`-byte array at `+0x1B8`.
///
/// # Safety
/// `actor` must be writable storage of at least `0x1B8 + 3 * 0x38` bytes.
///
/// # Confidence
/// high - the vtable, the constant and all five initialisers are literal.
pub unsafe fn da_wm_cloud_ctor(actor: usize) -> usize {
    let cloud = DaWmCloud::at(actor);
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    cloud.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmCloud::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, cloud.heap_allocator_addr());
    cloud.set_unk_1a8(0);
    abi_call1!(SMDL_CT, cloud.model_addr());
    abi_call5!(CONSTRUCT_ARRAY, actor + 0x1B8, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    actor
}


// ---------------------------------------------------------------------------
// Wave 114, group 1: the World-7 course props (0x80760070..0x80761930)
//
// Two unnamed sibling classes that load the `CS_W7` archive:
//   * a cloud lift with its model container at `+0x1A8`, its animated part at
//     `+0x1AC` and a 20-entry `group01..` clip table at `+0x1F8` read at
//     `0x80760070..0x807603D0`; and
//   * the `cobCourse` / `cobCourseClear` door object built by [`da_wm_course_ctor`],
//     which owns three inline `0x2C`-byte animation slots at `+0x1B4` plus the
//     state word `+0x248`, the arm counter `+0x244` and the cue byte `+0x250`
//     (`0x807605C0..0x80761930`).
// The class names are inferred from the archive/pane strings; the offsets,
// calls and constants are literal. Start with [`da_wm_course_create_model`] (the loader) and
// [`handle_course_node_cut_80761040`] (the cue handler).
// ---------------------------------------------------------------------------

/// Loads the `CS_W7` cloud model and binds its animated part.
///
/// # Original
/// - Ghidra: `FUN_80760070` at `0x80760070` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760070_FUN_80760070.c`
///
/// # Arguments
/// - `lift`: the cloud lift; the export hides the receiver behind the
///   compiler helper `0x802DCD74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the `0x20`-byte holder at `+0x18C`, mounts the `CS_W7` archive
/// (`0x800DF180`), attaches the `CS_W7_Cloud` model to `+0x1A8`, constructs the
/// animated part at `+0x1AC` (`0x8016A3A0`, size `0x20`) and the clip player at
/// `+0x1B8` (`0x801650D0`), sets the byte `+0x1EC` from the pool word
/// `0x807CED98`, and disables the two shadow/visibility flags through
/// `0x801680E0`/`0x80168FE0`.
///
/// # Safety
/// `lift` must be a live object with a writable `+0x18C..+0x1EC` block and the
/// stage archive mounted.
///
/// # Confidence
/// medium - every call and offset is literal, but the receiver is recovered
/// from `0x802DCD74` and `0x8016A3A0`'s vtable slot `+0x18` is dispatched
/// through the part's own table, so the part identity is inferred.
pub unsafe fn da_wm_cloud_create_model(lift: usize) {
    let cloud = DaWmCloud::at(lift);
    // observed: the two calls below hide `this` in r3; `lift` is recovered
    // from the 0x802DCD74/0x802DCDC0 save/restore pair.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        cloud.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // observed: 0x800DF180 mounts an archive; the names are "CS_W7" and
    // "g3d/model.brres" (0x80814EE0 / 0x80814ED0).
    let holder = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(0x8081_4EE0u32),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    cloud.set_unk_1a8(holder);

    // observed: 0x80239E30 fetches the model named by 0x80814EE8
    // ("CS_W7_Cloud").
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_MDL, lift + 0x1A8, crate::platform::rel(STR_CS_W7_CLOUD))]);
    abi_call6!(
        SMDL_CREATE,
        cloud.model_addr(),
        model.as_mut_ptr() as u32,
        cloud.heap_allocator_addr(),
        0x20,
        1,
        0
    );

    // observed: the clip name is reached through the pointer word at
    // 0x80814EC8.
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        lift + 0x1A8,
        platform::read_u32(crate::platform::rel(0x8081_4EC8))
    )]);
    let mut model_copy = crate::platform::GuestLocal::new( [model[0]]);
    abi_call5!(
        ANM_CHR_CREATE,
        lift + 0x1B8,
        model_copy.as_mut_ptr() as u32,
        clip.as_mut_ptr() as u32,
        cloud.heap_allocator_addr(),
        0
    );

    cloud.set_unk_1ec(platform::read_u8(crate::platform::rel(0x807C_ED98)));
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_ED9C)),
        (lift + 0x1B8) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_ED9C)),
        (lift + 0x1B8) as u32,
    );
    vmethod1(lift + 0x1AC, 0x18, (lift + 0x1B8) as u32);
    abi_call1!(0x800F_2A10, cloud.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, cloud.heap_allocator_addr());
}

/// Writes the cloud lift's transform into its own animated part.
///
/// # Original
/// - Ghidra: `FUN_807601A0` at `0x807601A0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807601a0_FUN_807601a0.c`
///
/// # Arguments
/// - `lift`: cloud lift; position `+0xAC..+0xB4`, Euler angles
///   `+0x100..+0x104`, matrix `+0x7C`, colour `+0xDC`, part `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the `+0x7C` matrix with `0x801C0BD0`/`0x8016EF50`, copies it into
/// the part (`0x8016A170`), copies the colour (`0x8016A150`) and enables the
/// draw adapter (`0x8016A1A0`).
///
/// # Safety
/// `lift` must be live and writable at `+0x7C..+0x1AC`.
///
/// # Confidence
/// high - the transform pipeline is byte-for-byte the same as the neighbouring
/// writers, and every call argument is literal.
pub unsafe fn da_wm_cloud_calc_model(lift: usize) {
    let cloud = DaWmCloud::at(lift);
    let body = DBaseActor::at(lift);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let mut angle_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut angle_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut angle_z = crate::platform::GuestLocal::new(body.angle().z() as u16);

    // observed: 0x801C0BD0 takes the position in f1..f3 and the matrix in r4;
    // Ghidra prints only the matrix argument.
    call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, cloud.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, cloud.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, cloud.model_addr(), 0);
}

/// Resets the cloud lift to the origin and rebinds its animation.
///
/// # Original
/// - Ghidra: `FUN_80760250` at `0x80760250` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760250_FUN_80760250.c`
///
/// # Arguments
/// - `lift`: cloud lift; position `+0xAC..+0xB4`, part `+0x1AC`, clip
///   player `+0x1B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three zero words at `0x80377DC8..0x80377DD0` into the position,
/// sets both clip rates from the pool floats `0x807CEDA0`/`0x807CED9C`, calls
/// `0x8016A2A0` and then [`set_unk_1f4_807602d0`].
///
/// # Safety
/// `lift` must be live and writable.
///
/// # Confidence
/// high - the three stores, two constant loads and the tail call are literal.
pub unsafe fn reset_cloud_lift_80760250(lift: usize) {
    let cloud = DaWmCloud::at(lift);
    let body = DBaseActor::at(lift);
    body.pos().set_x(platform::read_f32(0x8037_7DC8));
    body.pos().set_y(platform::read_f32(0x8037_7DCC));
    body.pos().set_z(platform::read_f32(0x8037_7DD0));

    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EDA0)),
        (lift + 0x1B8) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_ED9C)),
        (lift + 0x1B8) as u32,
    );
    abi_call3!(SCN_LEAF_SET_PRIORITY_DRAW, cloud.model_addr(), 0, 0);
    set_unk_1f4_807602d0(lift);
}

/// Clears the cloud lift's counter at `+0x1F4`.
///
/// # Original
/// - Ghidra: `FUN_807602D0` at `0x807602D0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807602d0_FUN_807602d0.c`
///
/// # Arguments
/// - `lift`: cloud lift; counter word at `+0x1F4` (decimal `500`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to `+0x1F4`.
///
/// # Safety
/// `lift + 0x1F4` must be writable.
///
/// # Confidence
/// high - one store, literal offset.
pub unsafe fn set_unk_1f4_807602d0(lift: usize) {
    let cloud = DaWmCloud::at(lift);
    cloud.set_unk_1f4(0);
}

/// Resolves the twenty `group01..` clip names into the lift's slot array.
///
/// # Original
/// - Ghidra: `FUN_80760340` at `0x80760340` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760340_FUN_80760340.c`
///
/// # Arguments
/// - `lift`: cloud lift; part at `+0x1AC`, twenty result words at
///   `+0x1F8 + i * 4`. The receiver is hidden behind `0x802DCD74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the twenty entries of the pointer table `0x80814E60`, stores the
/// clip handle from `0x80164F00` (or `-1` when the table entry is null).
///
/// # Safety
/// `lift` must be live; the table at `0x80814E60` holds twenty valid or null
/// pointers.
///
/// # Confidence
/// medium - the loop bound, the null test and both stores are literal; the role
/// of `0x80164F00` (clip lookup by name) is inferred from the pair with
/// `0x80168400`.
pub unsafe fn resolve_cloud_node_ids_80760340(lift: usize) {
    let cloud = DaWmCloud::at(lift);
    for index in 0..20usize {
        let name = platform::read_u32(crate::platform::rel(TBL_80814E60) + index * 4);
        if name == 0 {
            WmWordCell::at(lift + DaWmCloud::OFFSET_UNK_1F8 + index * 4).set_value(0xFFFF_FFFF);
        } else {
            // unknown: 0x80168400 returns the animation handle of the part and
            // 0x80164F00 resolves one clip name against it.
            let mut part = crate::platform::GuestLocal::new( [abi_call1!(BMDL_GET_RES_MDL, cloud.model_addr())]);
            let clip = abi_call2!(M3D_GET_NODE_ID, part.as_mut_ptr() as u32, name);
            WmWordCell::at(lift + DaWmCloud::OFFSET_UNK_1F8 + index * 4).set_value(clip);
        }
    }
}

/// Highlights the ground sphere under each resolved `group01..` clip.
///
/// # Original
/// - Ghidra: `FUN_807603D0` at `0x807603D0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807603d0_FUN_807603d0.c`
///
/// # Arguments
/// - `lift`: cloud lift; slot array `+0x1F8 + i * 4`, position record
///   `+0x248..+0x254`. The receiver is hidden behind `0x802DCD70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every non-negative slot, reads the part's current position
/// ([`crate::engine::dsys::forward_to_80168230_c_800fc560`]), stores it with the walk constant at
/// `0x807CED30`, resolves
/// the clip object through `0x8023B2A0`, tests it against the collision sphere
/// set `0x800FE040` and sets or clears bit `0x100` of the clip's `+0x14` flags.
///
/// # Safety
/// `lift` must be live; the clip objects must expose flag word `+0x14`.
///
/// # Confidence
/// medium - the loop, the bit operation and the four stores are literal; the
/// identity of `0x800FE040` (sphere overlap test) and of the `0x807CED30` walk
/// constants is inferred from the collision call.
pub unsafe fn update_cloud_node_visibility_807603d0(lift: usize) {
    let cloud = DaWmCloud::at(lift);
    let collision = platform::read_u32(0x8042_A284) as usize;
    for index in 0..20usize {
        let clip_id = WmIntCell::at(lift + DaWmCloud::OFFSET_UNK_1F8 + index * 4).value();
        if clip_id < 0 {
            break;
        }

        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        // observed: r5 still holds the slot's clip id (the `lwz r5,0x1F8(r30)`
        // of the loop test), and 0x800FC560 binds it.
        abi_call3!(
            0x800F_C560,
            position.as_mut_ptr() as u32,
            cloud.model_addr(),
            clip_id as u32
        );
        cloud.set_unk_248(position[0]);
        cloud.set_unk_24c(position[1]);
        cloud.set_unk_250(position[2]);
        // observed: the fourth word comes from the walk table at 0x807CED30,
        // one entry per slot, starting at +4.
        cloud.set_unk_254(platform::read_u32(crate::platform::rel(TBL_807CED30) + index * 4 + 4));

        let mut part = crate::platform::GuestLocal::new( [abi_call1!(BMDL_GET_RES_MDL, cloud.model_addr())]);
        let clip_object = abi_call2!(RES_MDL_GET_RES_NODE_8023B2A0, part.as_mut_ptr() as u32, clip_id as u32) as usize;
        let clip_object_obj = RetResMdlGetResNode8023b2a0::at(clip_object);
        let overlap =
            abi_call2!(D_WM_VIEW_CLIP_CHECK_CLIP_SPHERE, (collision + 0x4F8) as u32, (lift + 0x248) as u32) != 0;
        if clip_object != 0 {
            let flags = clip_object_obj.unk_14();
            clip_object_obj.set_unk_14(if overlap {
                    flags | 0x100
                } else {
                    flags & !0x100
                });
        }
    }
}
