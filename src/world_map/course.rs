//! `daWmCourse_c`: a course node's model on the world map (`cobCourse`), 17
//! functions.
//!
//! Start at [`da_wm_course_ctor`] (the constructor). The fields are typed by the
//! [`DaWmCourse`] view of guest memory (`layouts/worldmap/daWmCourse_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DCsSeqMng, DInfo, DWmActor, DWmDemoActor, DaWmCourse, FBase, Rec80761260Door, Rec807616e0Manager, Ret800F9BE0};
use super::engine::*;

/// Data table at `0x807C_EDC4`, indexed by `da_wm_course_create_model`.
const TBL_807CEDC4: usize = 0x807C_EDC4;

/// Data table at `0x8081_5070`, indexed by `da_wm_course_create_model`.
const TBL_80815070: usize = 0x8081_5070;

/// `"cobCourse"`
const STR_COBCOURSE: usize = 0x8081_5090;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_5080;


/// Constructs the `cobCourse` door object.
///
/// # Original
/// - Ghidra: `FUN_807605C0` at `0x807605C0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807605c0_FUN_807605c0.c`
///
/// # Arguments
/// - `door`: storage for the object; the caller allocates it.
///
/// # Returns
/// `door`.
///
/// # Side effects
/// Runs the base actor constructor (`0x800F5FD0`), installs the class vtable
/// `0x808150A0` at `+0x60`, sets the class id `+0x184` to `-1`, initialises the
/// `0x20`-byte holder at `+0x188`, the animated part at `+0x1A8`, the
/// three-element `0x2C` array at `+0x1B4` (`0x802DC9A0`) and clears `+0x244`.
///
/// # Safety
/// `door` must point to at least `0x248` writable bytes.
///
/// # Confidence
/// high - the vtable, both sizes and every store are literal.
pub unsafe fn da_wm_course_ctor(door: usize) -> usize {
    let course = DaWmCourse::at(door);
    abi_call1!(D_WM_DEMO_ACTOR_CT, door);
    course.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(door + DaWmCourse::OFFSET_VPTR, crate::platform::rel(0x8081_50A0));
    abi_call1!(D_HEAP_ALLOCATOR_CT, door + 0x188);
    course.set_unk_1a4(0);
    abi_call1!(SMDL_CT, door + 0x1A8);
    // unknown: 0x802DC9A0 builds an inline array of three 0x2C-byte animation
    // slots at +0x1B4 with the constructor/destructor pair given.
    abi_call5!(
        CONSTRUCT_ARRAY,
        door + 0x1B4,
        crate::platform::rel(0x806F_3080u32),
        0x8016_5E70,
        0x2C,
        3
    );
    course.set_unk_244(0);
    door
}


/// Per-frame driver for the `cobCourse` door.
///
/// # Original
/// - Ghidra: `FUN_80760A80` at `0x80760A80` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760a80_FUN_80760a80.c`
///
/// # Arguments
/// - `door`: the door object.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Dispatches the class callback `+0x60` with the current player object and its
/// character byte, advances the state word (`advance_course_open_counter_80760ff0`), publishes the
/// position when the object is not the local player's, rebuilds the transform
/// (`da_wm_course_calc_model`), runs the cue fade (`0x80761880`, GQR-rejected so called by
/// address), ticks the active animation slot and the part.
///
/// # Safety
/// `door` must be live and the player manager `0x8042A1AC` initialised.
///
/// # Confidence
/// medium - the calls are literal, but two of them (`0x801015E0`,
/// `0x801006C0`) have hidden receivers and `0x80761880` stays an address call.
pub unsafe fn run_course_node_frame_80760a80(door: usize) -> u32 {
    let course = DaWmCourse::at(door);
    let body = DBaseActor::at(door);
    let fbase = FBase::at(door);
    let players = platform::read_u32(0x8042_A1AC) as usize;
    let seq_mng = DCsSeqMng::at(players);
    let current = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, players as u32);
    let dispatch = ptr_at(ptr_at(door + DaWmCourse::OFFSET_VPTR) + 0x60);
    abi_call3!(
        dispatch,
        door as u32,
        current,
        seq_mng.unk_164() as u32
    );

    advance_course_open_counter_80760ff0(door);
    if platform::read_u32(0x8042_CF84) != fbase.params() {
        // unknown: 0x801006C0 pushes the object's position into the scene
        // collision manager at 0x8042A18C.
        abi_call3!(
            0x8010_06C0,
            platform::read_u32(0x8042_A18C),
            course.unk_184(),
            body.pos().addr
        );
    }
    crate::platform::in_frame(crate::platform::rel(0x8076_0F40u32), || da_wm_course_calc_model(door));
    // observed: 0x80761880 is a paired-single body; it is called by address.
    abi_call1!(crate::platform::rel(0x8076_1880), door);

    let slot = course.unk_238() as i32;
    vmethod0(door + slot as usize * 0x2C + 0x1B4, 0x14);
    vmethod0(door + 0x1A8, 0x1C);
    1
}

/// Releases the `cobCourse` door's animated part.
///
/// # Original
/// - Ghidra: `FUN_80760B50` at `0x80760B50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760b50_FUN_80760b50.c`
///
/// # Arguments
/// - `door`: the door object; part at `+0x1A8`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls vtable slot `+0x14` of the part.
///
/// # Safety
/// `door + 0x1A8` must hold a live part with a valid vtable.
///
/// # Confidence
/// high - single virtual call, literal slot.
pub unsafe fn call_member_1a8_slot_14_80760b50(door: usize) -> u32 {
    vmethod0(door + 0x1A8, 0x14);
    1
}

/// Loads the model of a world-map course point (`cobCourse`) and its colour
/// animations.
///
/// # Original
/// - Ghidra: `FUN_80760B90` at `0x80760B90` (932 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760b90_FUN_80760b90.c`
///
/// # Arguments
/// - `door`: the course point object; the receiver is hidden behind `0x802DCD6C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts the stage archive entry `cobCourse` (`0x80815090`) with the
/// `g3d/model.brres` member (`0x80815080`), attaches the model to `+0x1A4`, the
/// part to `+0x1A8` (size `0x128`), builds the three `0x2C`-byte animation
/// slots at `+0x1B4` from the `cobCourseClear` name table `0x80815070`, sets
/// their rates from `0x807CEDC4`/`0x807CEDD0`, stores the character id in
/// `+0x238` as `0xFF`, and then selects the visible variant through
/// [`switch_door_animation_slot_80761260`] using the player/game-mode queries.
///
/// # Safety
/// `door` must be live and writable; the archive must be mounted.
///
/// # Confidence
/// medium - the archive/pane strings, loop bound and stores are literal, but
/// the many one-word queries (`0x800FD7E0`, `0x800FD800`, `0x800FD2E0`,
/// `0x800FC370`, `0x800FB1A0`) have hidden receivers and their roles are
/// inferred from the branch structure.
pub unsafe fn da_wm_course_create_model(door: usize) {
    let course = DaWmCourse::at(door);
    let fbase = FBase::at(door);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        door + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    let holder = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBCOURSE),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    course.set_unk_1a4(holder);

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_MDL, door + 0x1A4, crate::platform::rel(STR_COBCOURSE))]);
    abi_call6!(
        SMDL_CREATE,
        door + 0x1A8,
        model.as_mut_ptr() as u32,
        door + 0x188,
        0x128,
        1,
        0
    );

    let part = abi_call1!(BMDL_GET_RES_MDL, door + 0x1A8);
    for index in 0..3usize {
        let slot = door + index * 0x2C + 0x1B4;
        // observed: the three clip names are reached through the pointer table
        // at 0x80815070.
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(
            RES_FILE_GET_RES_ANM_CLR,
            door + 0x1A4,
            platform::read_u32(crate::platform::rel(TBL_80815070) + index * 4)
        )]);
        let mut part_copy = crate::platform::GuestLocal::new( [part]);
        abi_call6!(
            ANM_MAT_CLR_CREATE,
            slot as u32,
            part_copy.as_mut_ptr() as u32,
            clip.as_mut_ptr() as u32,
            door + 0x188,
            0,
            1
        );
        call_f32_u32x2(
            ANM_MAT_CLR_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_EDD0)),
            slot as u32,
            0,
        );
        call_f32_u32x2(
            ANM_MAT_CLR_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_EDD0)),
            slot as u32,
            0,
        );
        abi_call3!(
            ANM_MAT_CLR_SET_PLAY_MODE,
            slot as u32,
            platform::read_u32(crate::platform::rel(TBL_807CEDC4) + index * 4),
            0
        );
    }

    // inferred: 0x800F9840 maps the character byte to the player class id; 4 is
    // the Yoshi/Luigi-class group used by the variant choices below.
    let character_class = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, fbase.params() & 0xFF);
    course.set_unk_238(0xFF);

    if platform::read_u32(crate::platform::rel(0x8083_267C)) == fbase.params() {
        if abi_call1!(0x800F_D8A0, door) == 0 {
            crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                platform::read_f32(crate::platform::rel(0x807C_EDB4)),
                platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                door,
                2,
            ));
        } else {
            crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                door,
                0,
            ));
        }
    } else {
        // unknown: 0x800FD7E0 reports the current game-mode state; the body
        // reproduces its five-way branch order literally.
        let mode = abi_call1!(0x800F_D7E0, door);
        if mode.wrapping_sub(2) < 2 {
            let step = abi_call1!(0x800F_D800, door);
            if step.wrapping_sub(1) < 3 {
                if character_class == 4 {
                    crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                        platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                        platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                        door,
                        0,
                    ));
                } else {
                    crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                        platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                        platform::read_f32(crate::platform::rel(0x807C_EDD4)),
                        door,
                        0,
                    ));
                }
            } else if step == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                    platform::read_f32(crate::platform::rel(0x807C_EDB4)),
                    platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                    door,
                    2,
                ));
                let same = abi_call2!(
                    D_WM_LIB_IS_COURSE_URA_OTASUKE_CLEAR_SIMPLE,
                    platform::read_u8(0x8042_A24D) as u32,
                    fbase.params() & 0xFF
                );
                if same != 0 {
                    crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                        platform::read_f32(crate::platform::rel(0x807C_EDD4)),
                        platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                        door,
                        1,
                    ));
                }
            } else if step == 4 {
                crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                    platform::read_f32(crate::platform::rel(0x807C_EDD4)),
                    platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                    door,
                    1,
                ));
            } else {
                let same = abi_call2!(
                    D_WM_LIB_IS_COURSE_URA_OTASUKE_CLEAR_SIMPLE,
                    platform::read_u8(0x8042_A24D) as u32,
                    fbase.params() & 0xFF
                );
                if same != 0 {
                    crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                        platform::read_f32(crate::platform::rel(0x807C_EDD4)),
                        platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                        door,
                        1,
                    ));
                }
            }
        } else {
            // observed: the three terminal branches of the export (mode 0,
            // mode 1 and any other value) all select slot 0 with the same pair
            // of rates, so the decompiled duplicates are collapsed here.
            crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                door,
                0,
            ));
        }
    }

    if call0_ret(0x800F_D2E0) != 0 && character_class == 4 {
        crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
            platform::read_f32(crate::platform::rel(0x807C_EDD0)),
            platform::read_f32(crate::platform::rel(0x807C_EDD4)),
            door,
            0,
        ));
    }
    if platform::read_u8(0x8042_A24D) == 0 && (fbase.params() & 0xFF) == 0x28 {
        crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
            platform::read_f32(crate::platform::rel(0x807C_EDD0)),
            platform::read_f32(crate::platform::rel(0x807C_EDD4)),
            door,
            0,
        ));
    }

    if call0_ret(0x800F_C370) != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8076_1680u32), || reset_course_animation_for_low_variant_80761680(door));
    }
    // observed: 0x807616E0 is a paired-single body; it is called by address.
    abi_call2!(crate::platform::rel(0x8076_16E0), door, 0);

    abi_call1!(0x800F_2A20, door + 0x1A8);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, door + 0x188);
}

/// Writes the `cobCourse` door transform into its animated part.
///
/// # Original
/// - Ghidra: `FUN_80760F40` at `0x80760F40` (176 bytes)
/// - Extent: `0x80760F40..0x80760FF0` (176 bytes), closing `blr` at `0x80760FEC`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760f40_FUN_80760f40.c`
///
/// # Arguments
/// - `door`: the door object; position `+0xAC..+0xB4`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, colour `+0xDC`, part `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same pipeline as [`da_wm_cloud_calc_model`], with the part at `+0x1A8`.
///
/// # Safety
/// `door` must be live and writable at `+0x7C..+0x1A8`.
///
/// # Confidence
/// high - the three calls and the angle/position reads are literal.
pub unsafe fn da_wm_course_calc_model(door: usize) {
    let body = DBaseActor::at(door);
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

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, door + 0x1A8, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, door + 0x1A8, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, door + 0x1A8, 0);
}

/// Advances the door's three-state open counter.
///
/// # Original
/// - Ghidra: `FUN_80760FF0` at `0x80760FF0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760ff0_FUN_80760ff0.c`
///
/// # Arguments
/// - `door`: the door object; state word `+0x240`, arm byte `+0x23C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0` advances to `1` only when `+0x23C` is set; `1` advances to `2`; `2`
/// advances to `3`; any other value is left alone.
///
/// # Safety
/// `door + 0x23C..+0x244` must be readable/writable.
///
/// # Confidence
/// high - the four branches and three stores are literal.
pub unsafe fn advance_course_open_counter_80760ff0(door: usize) {
    let course = DaWmCourse::at(door);
    match course.unk_240() as i32 {
        0 => {
            if course.unk_23c() == 0 {
                return;
            }
            course.set_unk_240(1);
        }
        1 => course.set_unk_240(2),
        2 => course.set_unk_240(3),
        _ => {}
    }
}

/// Handles the two cue events (`0x5E`, `0x93`) and the open event (`3`).
///
/// # Original
/// - Ghidra: `FUN_80761040` at `0x80761040` (544 bytes)
/// - Extent: `0x80761040..0x80761260` (544 bytes), closing `blr` at `0x8076125C`;
///   the event-dispatch arms and shared tail are all inside it.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761040_FUN_80761040.c`
///
/// # Arguments
/// - `door`: the door object.
/// - `event`: event/cue id (`3`, `0x5E`, `0x93`, or `-1` for none).
/// - `flag`: nonzero when the event is a "start" rather than an "end" pulse.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The start pulse arms the delay word `+0x248` (`10`, `0x1F` or `0`), the open
/// event advances the state machine through [`run_course_open_sequence_80761310`] or the class
/// callback `+0x68`, both cue events count the delay down and, at `1`, call
/// [`dispatch_door_animation_start_807616e0`]; event `0x93` also spawns the `0x21` effect, plays cue
/// `0x1F` and sets the "opened" byte `+0x250`. Any other event sets `+0x139`.
///
/// # Safety
/// `door` must be live; the effect/sound managers `0x8042A26C`/`0x8042A27C`
/// must be initialised.
///
/// # Confidence
/// high - every comparison, delay value, effect id and store is literal.
pub unsafe fn handle_course_node_cut_80761040(door: usize, event: i32, flag: i32) {
    let course = DaWmCourse::at(door);
    let demo = DWmDemoActor::at(door);
    let body = DBaseActor::at(door);
    if event == -1 {
        return;
    }

    if flag != 0 {
        if event == 0x5E {
            course.set_unk_248(0);
            if check_course_special_case_80761930(door)
                && (platform::read_u8(platform::read_u32(0x8042_9F7C) as usize + 0x380) == 0
                    || abi_call1!(0x800F_D840, door) != 0)
            {
                course.set_unk_248(10);
            }
        } else if event == 0x93 {
            course.set_unk_248(0);
            if check_course_special_case_80761930(door) {
                course.set_unk_248(0x1F);
            }
            if platform::read_u8(platform::read_u32(0x8042_9F7C) as usize + 0x380) == 0 {
                course.set_unk_248(0);
            }
            if abi_call1!(0x800F_D840, door) != 0 {
                course.set_unk_248(0);
            }
        }
    }

    if event == 3 {
        if crate::platform::in_frame(crate::platform::rel(0x8076_1310u32), || run_course_open_sequence_80761310(door)) != 0 {
            let dispatch = ptr_at(ptr_at(door + DaWmCourse::OFFSET_VPTR) + 0x68);
            abi_call1!(dispatch, door as u32);
        }
    } else if event == 0x5E {
        if (course.unk_248() as i32) < 1 {
            let dispatch = ptr_at(ptr_at(door + DaWmCourse::OFFSET_VPTR) + 0x68);
            abi_call1!(dispatch, door as u32);
        } else {
            if (course.unk_248() as i32) == 1 {
                // observed: 0x807616E0 is a paired-single body; address call.
                abi_call2!(crate::platform::rel(0x8076_16E0), door, 1);
            }
            course.set_unk_248(((course.unk_248() as i32) - 1) as u32);
        }
    } else if event == 0x93 {
        if (course.unk_248() as i32) < 1 {
            let dispatch = ptr_at(ptr_at(door + DaWmCourse::OFFSET_VPTR) + 0x68);
            abi_call1!(dispatch, door as u32);
        } else {
            if (course.unk_248() as i32) == 1
                && platform::read_u8(platform::read_u32(0x8042_9F7C) as usize + 0x380) != 0
            {
                abi_call2!(crate::platform::rel(0x8076_16E0), door, 1);
                // observed: 0x80103310 spawns effect 0x21 against the part and
                // the "cobCourse" model name.
                abi_call6!(
                    0x8010_3310,
                    platform::read_u32(0x8042_A26C),
                    0x21,
                    (door + 0x1A8) as u32,
                    crate::platform::rel(STR_COBCOURSE),
                    0,
                    0
                );
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    0x1F,
                    body.pos().addr,
                    1
                );
                course.set_unk_250(1);
            }
            course.set_unk_248(((course.unk_248() as i32) - 1) as u32);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Changes the colour animation of a course point on the map (animation, speed and
/// frame).
///
/// # Original
/// - Ghidra: `FUN_80761260` at `0x80761260` (168 bytes)
/// - Extent: `0x80761260..0x80761308` (168 bytes), closing `blr` at `0x80761304`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761260_FUN_80761260.c`
///
/// # Arguments
/// - `rate`: first clip rate.
/// - `start`: second clip rate.
/// - `door`: the course point object; part `+0x1A8`, slot array `+0x1B4`.
/// - `slot`: slot index (`0..2`), also stored in `+0x238`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the part loop mode (`0x80168520`), binds the slot through vtable
/// `+0x18`, applies both rates and records the slot in `+0x238`.
///
/// # Safety
/// `door` must be live and `slot` in range.
///
/// # Confidence
/// medium - the export types both rates as `undefined8`; the call sites pass
/// `(double)<f32 pool word>` and `0x80166310`/`0x801662F0` are the same rate
/// setters used by the f32 loaders in this file, so they are reconstructed as
/// `f32`.
pub unsafe fn switch_door_animation_slot_80761260(rate: f32, start: f32, door: usize, slot: i32) {
    // unknown: 0x80168520 selects the part's loop mode; 2 is the value the
    // loader path uses.
    abi_call2!(BMDL_REMOVE_ANM, door + 0x1A8, 2);
    let entry = door + slot as usize * 0x2C + 0x1B4;
    vmethod1(door + 0x1A8, 0x18, entry as u32);
    call_f32_u32x2(ANM_MAT_CLR_SET_RATE, rate, entry as u32, 0);
    call_f32_u32x2(ANM_MAT_CLR_SET_FRAME, start, entry as u32, 0);
    Rec80761260Door::at(door).set_unk_238(slot);
}

/// Runs the door's four-state open sequence.
///
/// # Original
/// - Ghidra: `FUN_80761310` at `0x80761310` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761310_FUN_80761310.c`
///
/// # Arguments
/// - `door`: the door object; state word `+0x244`, part `+0x1A8`, effect anchor
///   `+0x20C`.
///
/// # Returns
/// `1` when the caller may proceed (no qualifying player, or state `4`), `0`
/// while the sequence runs.
///
/// # Side effects
/// For a player in the qualifying state the sequence advances `0` -> `1` ->
/// `3` -> `4`: state `1` spawns effect `0x21`, plays cue `0x1F` and selects
/// animation slot `2`; state `3` waits on the `0x20C` timer and then runs the
/// GQR body `0x80761510`.
///
/// # Safety
/// `door` must be live and the effect/sound managers initialised.
///
/// # Confidence
/// medium - the state stores and effect calls are literal; the timer constant is
/// the decompiler's folded `2^52` integer-to-float sequence, so it is
/// reproduced with an explicit note instead of a symbolic value.
pub unsafe fn run_course_open_sequence_80761310(door: usize) -> u32 {
    let course = DaWmCourse::at(door);
    let body = DBaseActor::at(door);
    let fbase = FBase::at(door);
    if abi_call1!(0x800F_D7E0, door) == 1
        || (platform::read_u8(0x8042_A24D) == 7
            && (fbase.params() & 0xFF) == 0x17
            && call0_ret(crate::platform::rel(0x8079_1CE0)) != 0)
    {
        match course.unk_244() as i32 {
            0 => course.set_unk_244(1),
            1 => {
                abi_call6!(
                    0x8010_3310,
                    platform::read_u32(0x8042_A26C),
                    0x21,
                    (door + 0x1A8) as u32,
                    crate::platform::rel(STR_COBCOURSE),
                    0,
                    0
                );
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    0x1F,
                    body.pos().addr,
                    1
                );
                crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
                    platform::read_f32(crate::platform::rel(0x807C_EDB4)),
                    platform::read_f32(crate::platform::rel(0x807C_EDD0)),
                    door,
                    2,
                ));
                course.set_unk_244(3);
            }
            3 => {
                // unknown: Ghidra folds the tick-rate conversion of the word at
                // 0x807CEDD8 into `(float)(4503601774854204.0 - DAT)`, the
                // standard `2^52` integer-to-float sequence. The expression is
                // reproduced literally rather than guessed.
                let rate = (4_503_601_774_854_204.0f64 - read_f64(crate::platform::rel(0x807C_EDD8))) as f32;
                if call_f32_u32x2(0x8016_6330, rate, (door + 0x20C) as u32, 0) != 0 {
                    // observed: the C prints a stray `1` although 0x80761510 is
                    // declared `void (void)`.
                    abi_call1!(crate::platform::rel(0x8076_1510), 1);
                    course.set_unk_244(4);
                }
            }
            4 => return 1,
            _ => {}
        }
        0
    } else {
        1
    }
}

/// Finds the first live actor that still needs the door's clear animation.
///
/// # Original
/// - Ghidra: `FUN_80761480` at `0x80761480` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761480_FUN_80761480.c`
///
/// # Arguments
/// None; the search uses the global actor list.
///
/// # Returns
/// The first actor of type `0x27E` whose type byte is not `0x28`, whose
/// game-mode state is `2` or `3` and which is not in the "clear" state, or `0`.
///
/// # Side effects
/// None; only reads through `0x800F9BE0`, `0x800FD7E0` and `0x800FD8A0`.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// medium - the loop bound and the three predicates are literal; the receivers
/// of the two one-word queries are lost in the export and are supplied as the
/// candidate actor.
pub unsafe fn find_actor_needing_clear_anim_80761480() -> usize {
    for index in 0..0xC0u32 {
        let actor = abi_call2!(0x800F_9BE0, 0x27E, index) as usize;
        let actor_obj = Ret800F9BE0::at(actor);
        if actor == 0 {
            continue;
        }
        if (actor_obj.unk_4() & 0xFF) == 0x28 {
            continue;
        }
        let mode = abi_call1!(0x800F_D7E0, actor as u32);
        if mode.wrapping_sub(2) > 1 {
            continue;
        }
        if abi_call1!(0x800F_D8A0, actor as u32) != 0 {
            continue;
        }
        return actor;
    }
    0
}

/// Clears the door's animation selection for low-numbered variants.
///
/// # Original
/// - Ghidra: `FUN_80761680` at `0x80761680` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761680_FUN_80761680.c`
///
/// # Arguments
/// - `door`: the door object; type byte at `+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the type byte is below `10` and `0x800FC470` returns `0`, selects
/// animation slot `0` with both rates `0x807CEDD0`.
///
/// # Safety
/// `door` must be live.
///
/// # Confidence
/// medium - the guard and the call are literal; `0x800FC470` takes no visible
/// argument and its predicate is inferred.
pub unsafe fn reset_course_animation_for_low_variant_80761680(door: usize) {
    let fbase = FBase::at(door);
    // r3 = the low byte of +4 (0x80761698).
    if (fbase.params() & 0xFF) < 10
        && platform::call1(D_WM_LIB_IS_SPECIAL_WORLD_COURSE_OPEN, fbase.params() & 0xFF) == 0
    {
        crate::platform::in_frame(crate::platform::rel(0x8076_1260u32), || switch_door_animation_slot_80761260(
            platform::read_f32(crate::platform::rel(0x807C_EDD0)),
            platform::read_f32(crate::platform::rel(0x807C_EDD0)),
            door,
            0,
        ));
    }
}

/// Tests whether the door is in the World-2, character-3 special case.
///
/// # Original
/// - Ghidra: `FUN_80761930` at `0x80761930` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761930_FUN_80761930.c`
///
/// # Arguments
/// - `door`: the door object; type byte at `+4`.
///
/// # Returns
/// `true` when the type byte is `3` and the world byte `0x8042A24D` is `2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `door` must be readable at `+4`.
///
/// # Confidence
/// high - both comparisons and both return values are literal.
pub unsafe fn check_course_special_case_80761930(door: usize) -> bool {
    let fbase = FBase::at(door);
    if (fbase.params() & 0xFF) != 3 {
        return false;
    }
    platform::read_u8(0x8042_A24D) == 2
}

/// Dispatches one of three door-animation starts from two "is pushed" probes.
///
/// The gate is `(*(u32*)(this+4) & 0xFF) == 3` plus the door byte at
/// `0x8042A24D == 2`; a second byte at `[0x80429F7C] + 0x380` picks which probe
/// pair (`0x800FD980`/`0x800FD9A0` or `0x800FD960`/`0x800FD940`) is asked. The
/// three arms call `0x80761260` with slots 0, 1 and 2.
///
/// # Original
/// - Ghidra: `FUN_807616e0` at `0x807616E0` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807616e0_FUN_807616e0.c`
///
/// # Arguments
/// * `this` - door actor: kind byte `+4`, pushed interface behind the probes.
/// * `mirrored` - the start rate is `1.0` when this is zero and `0.0` otherwise.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one `0x80761260` call, with rate/start floats and slot `0..2`.
///
/// # Safety
/// `this` must be a live door actor and the door manager loaded.
///
/// # Confidence
/// medium - every operand and branch is explicit; the `2^31` start value comes
/// from the unsigned widen ladder (`0x4330000080000000 - 2^52`), so it is
/// written as an explicit computation rather than a cast.
pub unsafe fn dispatch_door_animation_start_807616e0(this: usize, mirrored: u32) {
    let fbase = FBase::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x807C_EDD0)); // 0.0
    let one = platform::read_f32(crate::platform::rel(0x807C_EDD4)); // 1.0
    let rate = if mirrored != 0 { zero } else { one };

    if fbase.params() & 0xFF != 3 || platform::read_u8(0x8042_A24D) != 2 {
        return;
    }

    // observed 0x807617A4..0x807617CC: the stored double is `2^52 + 2^31` and
    // `lfd 0x807CEDD8` is `43300000_80000000`, so `fsubs` yields exactly 0.0.
    let huge = 0.0f32;
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    if Rec807616e0Manager::at(manager).unk_380() == 0 {
        if abi_call1!(0x800F_D980, this) != 0 {
            call_f32x2_u32x2(crate::platform::rel(0x8076_1260), zero, one, this as u32, 0);
        } else if abi_call1!(0x800F_D9A0, this) != 0 {
            call_f32x2_u32x2(crate::platform::rel(0x8076_1260), one, zero, this as u32, 1);
        } else {
            call_f32x2_u32x2(crate::platform::rel(0x8076_1260), rate, huge, this as u32, 2);
        }
    } else if abi_call1!(0x800F_D960, this) != 0 {
        call_f32x2_u32x2(crate::platform::rel(0x8076_1260), zero, one, this as u32, 0);
    } else if abi_call1!(0x800F_D940, this) != 0 {
        call_f32x2_u32x2(crate::platform::rel(0x8076_1260), one, zero, this as u32, 1);
    } else {
        call_f32x2_u32x2(crate::platform::rel(0x8076_1260), rate, huge, this as u32, 2);
    }
}

/// Raises or clears the ring-burst scale on every node of resource `0x27E`.
///
/// Scans the 192 registry slots of resource `638` (`0x27E`) for an actor whose
/// type byte is neither `40` nor the "bursting" test `0x800FD7E0`, accepting
/// either that test or the stage-7/type-23 combination. When any actor matches,
/// every node of the same resource gets its `+0x20C` pane set to `1.0` when
/// `this` is non-null, or rate `0.0` and frame `60.0` when `this` is null.
///
/// # Original
/// - Ghidra: `FUN_80761510` at `0x80761510` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761510_FUN_80761510.c`
///
/// # Arguments
/// * `this` - only tested for zero; it selects the `1.0` arm instead of the
///   clear arm. The save helper `0x802DCD70` leaves it in `r3`/`r26`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to 192 `0x800F9BE0` registry probes, a `0x80162D50` node walk and one or
/// two `0x80166310`/`0x801662F0` pane writes per node.
///
/// # Safety
/// The registry and the node list must be live; `this` is not dereferenced.
///
/// # Confidence
/// high - the four guards, the two filter values and both scale arms are
/// literal. Only the setters' contracts are unknown.
pub unsafe fn set_course_color_anim_rate_80761510(this: usize) {
    let mut found = false;
    let mut index = 0u32;
    while index < 192 {
        // observed: 0x800F9BE0(type, index) walks the shared actor registry;
        // the body is [`crate::engine::dsys::find_payload_by_index_800f9be0`].
        let object = abi_call2!(0x800F_9BE0, 638, index) as usize;
        let object_obj = Ret800F9BE0::at(object);
        if object != 0 && (object_obj.unk_4() & 0xFF) != 40 {
            // unknown: 0x800FD7E0(object) is the "is bursting" predicate.
            if abi_call1!(0x800F_D7E0, object) == 1 {
                found = true;
            } else if platform::read_u8(0x8042_A24D) == 7
                && (object_obj.unk_4() & 0xFF) == 23
                // observed: the shipped `bl` leaves `r3` at the previous
                // call's result; 0x80791CE0 takes no argument and ignores it.
                && call0_ret(crate::platform::rel(0x8079_1CE0)) != 0
            {
                found = true;
            }
        }
        index += 1;
    }
    if !found {
        return;
    }

    // unknown: 0x80162D50(type, previous) walks the node list of resource 638.
    let mut node = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 638, 0) as usize;
    while node != 0 {
        if this == 0 {
            // unknown: the two pane-scale setters on `node + 0x20C`.
            call_f32_u32x2(ANM_MAT_CLR_SET_RATE, 0.0, (node + 0x20C) as u32, 0);
            // observed 0x807615C4/0x80761610..0x80761628: `li r0,60` converted to
            // a float (`xoris 0x8000`, `lfd`, `fsubs` with 0x807CEDD8): frame 60.
            call_f32_u32x2(ANM_MAT_CLR_SET_FRAME, 60.0, (node + 0x20C) as u32, 0);
        } else {
            call_f32_u32x2(ANM_MAT_CLR_SET_RATE, 1.0, (node + 0x20C) as u32, 0);
        }
        node = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 638, node) as usize;
    }
}

/// Clears a deferred gate byte once a peer actor's timer matches its own.
///
/// While `+0x250` is set, asks [`find_actor_needing_clear_anim_80761480`] for a pending peer: with no peer
/// the gate is cleared immediately, otherwise it is cleared only when the peer's
/// `+0x20C` timer equals this actor's `+0x20C` timer. Clearing writes `1.0` into
/// the timer object and zeroes the byte.
///
/// # Original
/// - Ghidra: `FUN_80761880` at `0x80761880` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761880_FUN_80761880.c`
///
/// # Arguments
/// * `this` - actor: gate byte `+0x250`, timer object at `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two timer writes through `0x80166310` and one byte store.
///
/// # Safety
/// `this` must be a live actor and the timer helpers must be initialised.
///
/// # Confidence
/// medium - the guard, both arms and the equality test are literal; the two
/// `void`-typed wrappers are known to return their float in `f1` because the
/// body compares it, and `0x80761670` was decoded from the REL as
/// `li r4,0; addi r3,r3,0x20C; b 0x801662E0`.
pub unsafe fn clear_deferred_gate_on_match_80761880(this: usize) {
    let course = DaWmCourse::at(this);
    if course.unk_250() == 0 {
        return;
    }

    let peer = crate::platform::in_frame(crate::platform::rel(0x8076_1480u32), || find_actor_needing_clear_anim_80761480());
    if peer == 0 {
        // observed: f1 = 1.0 (0x807CEDB4), r3 = this+0x20C, r4 = 0.
        call_f32_u32x2(ANM_MAT_CLR_SET_RATE, 1.0, (this + 0x20C) as u32, 0);
        course.set_unk_250(0);
        return;
    }

    // observed: 0x80761670 forwards `peer` (the value left in r3 by the call
    // above), not `this`; the raw stream does not reload r3 from r31.
    let peer_timer = call_u32x2_f32(ANM_MAT_CLR_GET_FRAME, (peer + 0x20C) as u32, 0);
    let own_timer = call_u32x2_f32(ANM_MAT_CLR_GET_FRAME, (this + 0x20C) as u32, 0);
    if own_timer == peer_timer {
        call_f32_u32x2(ANM_MAT_CLR_SET_RATE, 1.0, (this + 0x20C) as u32, 0);
        course.set_unk_250(0);
    }
}

/// Runs the `cobCourse` door's post-load enter/attach handler.
///
/// Re-mounts the door parts, writes the transform, snapshots the rest pose, then
/// chooses between the two course-exit actors from the world byte at
/// `0x8042A24D`, the actor id and four door-state predicates. It mirrors the
/// spawn position onto the world-map marker when the corresponding predicate is
/// set and posts one of five cues.
///
/// # Original
/// - Ghidra: `FUN_80760700` at `0x80760700` (896 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80760700_FUN_80760700.c`
///
/// # Arguments
/// * `this` - door object; position `+0xAC..+0xB4`, rest pose `+0x128..+0x134`,
///   reset object `+0x1A8`, cleared byte `+0x250`, actor id at `+0x04`.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// Writes the rest-pose block, spawns `0x284` (variant `3`/`4`) or `0x29F`, may
/// copy the spawn position onto `0x8042A1A0`, posts cues `0x22`, `0x24`, `0x25`,
/// `0x2B`, `0x30` through `0x801016B0`, and resets `this + 0x1A8`.
///
/// # Safety
/// `this` must be a live door object; the `main.dol` BSS pointers at
/// `0x8042A1A0`/`0x8042A1AC`/`0x80429F7C` must be mapped when their arms run.
///
/// # Confidence
/// high - all 224 words decode, every cue/spawn id is an immediate and the only
/// indirection is through the two BSS pointers, which are dereferenced but never
/// branched on.
pub unsafe fn run_door_post_load_80760700(this: usize) -> u32 {
    let course = DaWmCourse::at(this);
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    platform::call1(crate::platform::rel(0x8076_0B90), this as u32);
    abi_call1!(crate::platform::rel(0x8076_0F40), this);
    course.set_unk_250(0);
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    // observed: 0x807CEDC0 = f32 80.0, the rest-pose height.
    wm.set_unk_134(platform::read_f32(crate::platform::rel(0x807C_EDC0)));

    if call0_ret(0x800F_C370) == 0
        && abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, fbase.params() & 0xFF) == 8
    {
        // observed: 0x8042A24D is the world byte; it is compared with 7.
        let world = platform::read_u8(0x8042_A24D);
        if call0_ret(0x800F_BFB0) == 0 {
            // observed: no-special arm - spawn 0x29F, cue 0x25 on the predicate.
            door_spawn_800f2a00(0x29F, this, 0, 8);
            if abi_call1!(0x800F_D920, this) != 0 {
                cue_801016b0(0x25);
            }
        } else {
            let a = abi_call1!(0x800F_D8A0, this);
            let b = if a != 0 {
                abi_call1!(0x800F_D8C0, this)
            } else {
                0
            };
            if a == 0 || b != 0 {
                // observed: variant 4 needs the second predicate and world != 7.
                let variant = if abi_call1!(0x800F_D8C0, this) != 0 && world != 7 {
                    4
                } else {
                    3
                };
                let child = door_spawn_800f2a00(0x284, this, variant, 0x2C);
                if world == 7 {
                    // observed: the world byte selects through the nine-entry
                    // table at 0x807CFA78; on this arm it is 7.
                    if abi_call1!(0x800F_D8C0, this) != 0 {
                        let mode = abi_call1!(crate::platform::rel(0x8078_9B10), 7u32);
                        abi_call3!(crate::platform::rel(0x8078_9A80), mode, 0u32, 4u32);
                        marker_copy_position(child);
                        cue_801016b0(0x2B);
                    }
                } else if abi_call1!(0x800F_D920, this) != 0 {
                    marker_copy_position(child);
                    cue_801016b0(0x24);
                }
            } else if abi_call1!(0x800F_D8A0, this) != 0 {
                if world == 7 {
                    door_spawn_800f2a00(0x284, this, 3, 0x20);
                    let save = platform::read_u32(0x8042_9F7C) as usize;
                    let info = DInfo::at(save);
                    if (fbase.params() & 0xFF) == 0x25
                        && info.unk_54() == 0x25
                        && info.unk_60().wrapping_sub(2) < 4
                    {
                        cue_801016b0(0x30);
                    }
                } else {
                    door_spawn_800f2a00(0x29F, this, 0, 0x14);
                }
            }
            // observed: the closing cue belongs to this arm only; the
            // no-special arm above never reaches it.
            if abi_call1!(0x800F_D900, this) != 0
                && (abi_call1!(0x800F_D8A0, this) == 0 || world == 7)
            {
                cue_801016b0(0x22);
            }
        }
    }

    abi_call3!(SCN_LEAF_SET_PRIORITY_DRAW, this + 0x1A8, 0u32, 0u32);
    1
}

/// Queries the `+0x20C` member through `0x801662E0`.
///
/// # Original
/// - Ghidra: `FUN_80761670` at `0x80761670` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761670_FUN_80761670.c`
///
/// # Arguments
/// * `this` - object whose `+0x20C` member is passed by address.
///
/// # Returns
/// The callee's `f32` value.
///
/// # Side effects
/// None beyond the callee.
///
/// # Safety
/// `this + 0x20C` must be a live query object.
///
/// # Confidence
/// high - `li r4,0`, `addi r3,r3,0x20C` and the tail `b` are literal.
pub unsafe fn forward_to_anm_mat_clr_get_frame_80761670(this: usize) -> f32 {
    call_u32x2_f32(ANM_MAT_CLR_GET_FRAME, (this + 0x20C) as u32, 0)
}
