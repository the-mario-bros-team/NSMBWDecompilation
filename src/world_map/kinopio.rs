//! `daWmKinopio_c`: the Toad who stands on the world map (`kinopio` model), 10
//! functions.
//!
//! Start at [`da_wm_kinopio_ctor`] (the constructor). The fields are typed by the
//! [`DaWmKinopio`] view of guest memory
//! (`layouts/worldmap/daWmKinopio_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::Obj80429F50;
use crate::game::layouts::{ActorProf2A7, CourseSelectManagerUnk538, DBaseActor, DCourseSelectManager, DWCamera, DWmActor, DaWmKinopio, Rec8076c900Record, Rec8076c900Reference, Rec8076d140Object, Rec8076d1f0Record, Ret80100530, SceneA18C, WmKinopioUnk188, WmKinopioUnk188Unk4};
use super::engine::*;

/// `"kinopio_all_root"`
const STR_KINOPIO_ALL_ROOT: usize = 0x8081_6900;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_68CC;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_68E0;


/// Runs the base constructor and installs the `0x8081_6968` vtable at
/// `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8076c270` at `0x8076C270` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076c270_FUN_8076c270.c`
///
/// # Arguments
/// * `this` - object under construction.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800F_5FD0(this)` and stores `0x8081_6968` at `+0x60`.
///
/// # Safety
/// `this` must be a live object with room for the vtable word.
///
/// # Confidence
/// high - the base call, the `lis`/`addi` vtable address and the `stw` are
/// literal.
pub unsafe fn da_wm_kinopio_ctor(this: usize) -> usize {
    let kinopio = DaWmKinopio::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmKinopio::OFFSET_VPTR, crate::platform::rel(0x8081_6968));
    this
}


/// Runs the nineteen-state "Toad airship / kinopio" scripted sequence.
///
/// A shared head advances the scene and, while the player actor is flagged,
/// emits the position cue sound. The state machine then fences the players in,
/// plays the `kinopio_all_root` actor, toggles the scene flags at
/// `0x80834470+0x544..0x54D`, moves the camera target `+0x19C` through the
/// scene path and exits through the class vtable.
///
/// # Original
/// - Ghidra: `FUN_8076c900` at `0x8076C900` (2,100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076c900_FUN_8076c900.c`
///
/// # Arguments
/// * `this` - sequence actor; `+0x188` player holder (`+4` = actor), `+0x198`
///   timer, `+0x19C..+0x1A4` camera target, `+0x1A8` state, `+0x1AC` counter,
///   `+0x1B0` helper handle, `+0x1B4` flag, `+0x1B8` reference actor,
///   `+0x10C` speed, `+0xAC..+0xB4` position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the scene object `0x80834470`, plays sound ids `0x35`/`0x67`, spawns
/// and releases the `kinopio_all_root` helper, and re-points the camera target
/// records of `0x8042A284`.
///
/// # Safety
/// `this` must be live and the player holder at `+0x188` must contain a live
/// actor at `+4`.
///
/// # Confidence
/// medium - every state, timer, store and call shape is literal (the zero-float
/// pool cells and the `0xBF8` camera-record stride included); `0x8076D280`,
/// `0x8076AF60`, `0x80792A10`/`0x80792A20` and `0x807999D0` are unclaimed
/// helpers invoked with the shapes shown.
pub unsafe fn run_kinopio_sequence_8076c900(this: usize) {
    let kinopio = DaWmKinopio::at(this);
    let body = DBaseActor::at(this);
    let world = platform::read_u32(0x8042_A27C) as usize;
    let manager = platform::read_u32(0x8042_A26C) as usize;
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let players = platform::read_u32(0x8042_A284) as usize;
    let wm_camera = DWCamera::at(players);
    let path = platform::read_u32(crate::platform::rel(0x8081_68BC));

    abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
    abi_call1!(D_BASE_ACTOR_POS_MOVE, this);

    let holder = kinopio.unk_188() as usize;
    let holder_obj = WmKinopioUnk188::at(holder);
    let sub = holder_obj.unk_4() as usize;
    let sub_obj = WmKinopioUnk188Unk4::at(sub);
    if abi_call1!(D_PY_MDL_BASE_IS_FOOT_STEP_TIMING, holder_obj.unk_4()) != 0 {
        let sub152 = sub_obj.unk_152() as u32;
        call_f32_u32x4(
            D_WM_SE_MANAGER_PLAY_PLY_SOUND,
            body.forward_speed(),
            world as u32,
            0x10,
            2,
            sub152,
        );
    }

    match kinopio.unk_1a8() {
        0 => {
            if kinopio.unk_19c() - platform::read_f32(crate::platform::rel(0x807C_F110))
                < body.pos().x()
            {
                // observed: the two `0x43300000` ladders convert the literal 15,
                // so the rate is divided by 15 twice.
                let distance = kinopio.unk_19c() - body.pos().x();
                kinopio.set_unk_194((platform::read_f32(crate::platform::rel(0x807C_F168)) * distance / 15.0f32) / 15.0f32);
                let call = ptr_at(ptr_at(sub) + 0x5C);
                call_f32x3_u32x2(
                    call,
                    platform::read_f32(crate::platform::rel(0x807C_F16C)),
                    platform::read_f32(crate::platform::rel(0x807C_F14C)),
                    platform::read_f32(crate::platform::rel(0x807C_F150)),
                    sub as u32,
                    2,
                );
                let view = abi_call1!(ptr_at(ptr_at(sub) + 0x28), sub);
                kinopio.set_unk_1b0(abi_call6!(0x8010_3410, manager, 2, view, crate::platform::rel(STR_KINOPIO_ALL_ROOT), 0, 0));
                kinopio.set_unk_1a8(1);
            }
        }
        1 => {
            body.set_forward_speed(kinopio.unk_194() + body.forward_speed());
            if kinopio.unk_198() < 1 {
                body.set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_F150)));
                let call = ptr_at(ptr_at(sub) + 0x5C);
                call_f32x2_u32x2(
                    call,
                    platform::read_f32(crate::platform::rel(0x807C_F158)),
                    platform::read_f32(crate::platform::rel(0x807C_F14C)),
                    sub as u32,
                    0xAB,
                );
                kinopio.set_unk_198(10);
                kinopio.set_unk_1a8(2);
                kinopio.set_unk_1ac(0);
                abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, manager, kinopio.unk_1b0());
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world, 0x35, body.pos().addr, 1);
            } else {
                kinopio.set_unk_198(kinopio.unk_198() - 1);
            }
        }
        2 => {
            if kinopio.unk_1ac() > 1 {
                kinopio.set_unk_198(0xB4);
                let g = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let g_obj = DCourseSelectManager::at(g);
                g_obj.set_unk_544(1);
                g_obj.set_unk_546(1);
                g_obj.set_unk_55c(0xD);
                kinopio.set_unk_1a8(4);
            }
        }
        4 => {
            if kinopio.unk_198() < 1 {
                kinopio.set_unk_198(0x78);
                kinopio.set_unk_1a8(5);
            } else {
                kinopio.set_unk_198(kinopio.unk_198() - 1);
            }
        }
        5 => {
            if kinopio.unk_198() > 0 {
                kinopio.set_unk_198(kinopio.unk_198() - 1);
            }
            let index = platform::read_i32(0x8042_A464);
            let record = WmWordCell::at(platform::read_u32(0x8042_9F50) as usize + Obj80429F50::OFFSET_UNK_4 + index as usize * 4).value() as usize;
            let flagged = Rec8076c900Record::at(record).unk_1c() & 0x900 != 0;
            if kinopio.unk_198() == 0 || flagged {
                let g = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let g_obj2 = DCourseSelectManager::at(g);
                g_obj2.set_unk_545(1);
                // observed: both arms of this branch write the same cells.
                let _ = call0_ret(0x800F_C9C0);
                let child = g_obj2.unk_538() as usize;
                let child_obj = CourseSelectManagerUnk538::at(child);
                if child != 0 {
                    child_obj.set_unk_251(1);
                    child_obj.set_unk_254(1);
                }
                g_obj2.set_unk_54d(1);
                kinopio.set_unk_1a8(6);
            }
        }
        6 => {
            let g = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let g_obj3 = DCourseSelectManager::at(g);
            if g_obj3.unk_54d() == 0 {
                kinopio.set_unk_198(0xB4);
                let call = ptr_at(ptr_at(sub) + 0x5C);
                call_f32x2_u32x2(
                    call,
                    platform::read_f32(crate::platform::rel(0x807C_F158)),
                    platform::read_f32(crate::platform::rel(0x807C_F170)),
                    sub as u32,
                    0,
                );
                g_obj3.set_unk_544(1);
                g_obj3.set_unk_546(1);
                g_obj3.set_unk_55c(0xE);
                kinopio.set_unk_1a8(7);
            }
        }
        7 => {
            if kinopio.unk_198() < 1 {
                kinopio.set_unk_198(0x78);
                kinopio.set_unk_1a8(8);
                kinopio.set_unk_1ac(0);
            } else {
                kinopio.set_unk_198(kinopio.unk_198() - 1);
            }
        }
        8 => {
            if kinopio.unk_198() > 0 {
                kinopio.set_unk_198(kinopio.unk_198() - 1);
            }
            let index = platform::read_i32(0x8042_A464);
            let record = WmWordCell::at(platform::read_u32(0x8042_9F50) as usize + Obj80429F50::OFFSET_UNK_4 + index as usize * 4).value() as usize;
            let flagged = Rec8076c900Record::at(record).unk_1c() & 0x900 != 0;
            if kinopio.unk_198() == 0 || flagged {
                let g = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let g_obj4 = DCourseSelectManager::at(g);
                g_obj4.set_unk_545(1);
                kinopio.set_unk_1a8(9);
            }
        }
        9 => {
            kinopio.set_unk_198(0x1E);
            kinopio.set_unk_1a8(0xA);
        }
        0xA => {
            if kinopio.unk_198() < 1 {
                if kinopio.unk_1b8() == 0 {
                    let approach = crate::platform::GuestLocal::new( [
                        platform::read_f32(crate::platform::rel(0x807C_F174)),
                        platform::read_f32(crate::platform::rel(0x807C_F150)),
                        platform::read_f32(crate::platform::rel(0x807C_F150)),
                    ]);
                    abi_call2!(0x800F_6410, this, approach.as_ptr() as u32);
                    body.set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_F178)));
                    let call = ptr_at(ptr_at(sub) + 0x5C);
                    call_f32x3_u32x2(
                        call,
                        platform::read_f32(crate::platform::rel(0x807C_F16C)),
                        platform::read_f32(crate::platform::rel(0x807C_F14C)),
                        platform::read_f32(crate::platform::rel(0x807C_F150)),
                        sub as u32,
                        2,
                    );
                    let view = abi_call1!(ptr_at(ptr_at(sub) + 0x28), sub);
                    kinopio.set_unk_1b0(abi_call6!(0x8010_3410, manager, 2, view, crate::platform::rel(STR_KINOPIO_ALL_ROOT), 0, 0));
                    kinopio.set_unk_1a8(0xB);
                } else {
                    kinopio.set_unk_1a8(0x11);
                }
            } else {
                kinopio.set_unk_198(kinopio.unk_198() - 1);
            }
        }
        0xB => {
            if body.pos().x() < platform::read_f32(crate::platform::rel(0x807C_F148)) {
                abi_call1!(0x800F_6CB0, this);
                abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, manager, kinopio.unk_1b0());
                let call = ptr_at(ptr_at(sub) + 0x5C);
                call_f32x3_u32x2(
                    call,
                    platform::read_f32(crate::platform::rel(0x807C_F158)),
                    platform::read_f32(crate::platform::rel(0x807C_F150)),
                    platform::read_f32(crate::platform::rel(0x807C_F150)),
                    sub as u32,
                    0,
                );
                kinopio.set_unk_1a8(if abi_call1!(crate::platform::rel(0x8076_D280), this) != 0 { 0xE } else { 0x13 });
            }
        }
        0xC => {
            // observed: the first three floats are the scene-path point, the
            // last two overwrite y/z from the camera record at `+0x1A0`.
            let camera_record =
                scene + world_scene.unk_338c() as usize * 0xBF8 + 0x1A0;
            let mut cam = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call2!(0x800F_1160, camera_record, cam.as_mut_ptr() as u32);
            let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(
                DA_WM_MAP_GET_POS,
                point.as_mut_ptr() as u32,
                scene as u32,
                path
            );
            kinopio.set_unk_19c(point[0]);
            kinopio.set_unk_1a0(point[1]);
            kinopio.set_unk_1a4(point[2]);
            kinopio.set_unk_1a0(cam[1]);
            kinopio.set_unk_1a4(cam[2]);

            wm_camera.set_unk_604((2) as i32);
            wm_camera.set_unk_5f4(((this + 0x19C) as u32) as i32);
            wm_camera.set_unk_5f0((0) as i32);
            wm_camera.set_unk_624(0);
            wm_camera.set_unk_608((0) as i32);
            wm_camera.set_unk_71c(crate::platform::rel(0x807C_F120));
            kinopio.set_unk_198(0x3C);
            kinopio.set_unk_1a8(0xD);
        }
        0xD => {
            if (wm_camera.unk_5f4() as u32) == 0 {
                if kinopio.unk_198() < 1 {
                    kinopio.set_unk_1a8(0xE);
                } else {
                    kinopio.set_unk_198(kinopio.unk_198() - 1);
                }
            }
        }
        0xE => {
            let _ = call0_ret(0x800F_CA00);
            let actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x2A7, 0) as usize;
    let actor_obj = ActorProf2A7::at(actor);
            if actor != 0 {
                let found = abi_call3!(0x8010_0530, scene as u32, path, 0) as usize;
                let found_obj = Ret80100530::at(found);
                actor_obj.set_unk_184(if found == 0 {
                        0
                    } else {
                        found_obj.unk_c()
                    });
                let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call3!(
                    DA_WM_MAP_GET_POS,
                    point.as_mut_ptr() as u32,
                    scene as u32,
                    path
                );
                actor_obj.set_unk_ac(point[0]);
                actor_obj.set_unk_b0(point[1]);
                actor_obj.set_unk_b4(point[2]);
            }
            platform::call0(crate::platform::rel(0x8076_AF60));
            abi_call1!(crate::platform::rel(0x8079_99D0), platform::read_u32(0x8042_A1A0));
            kinopio.set_unk_198(0x3C);
            kinopio.set_unk_1a8(0xF);
        }
        0xF => {
            if kinopio.unk_198() < 1 {
                kinopio.set_unk_1a8(0x13);
            } else {
                kinopio.set_unk_198(kinopio.unk_198() - 1);
            }
        }
        0x10 => {
            if (wm_camera.unk_5f4() as u32) == 0 {
                kinopio.set_unk_1a8(0x13);
            }
        }
        0x11 => {
            abi_call1!(crate::platform::rel(0x8079_2A10), (kinopio.unk_1b8() as u32));
            kinopio.set_unk_1a8(0x12);
        }
        0x12 => {
            let reference = (kinopio.unk_1b8() as u32) as usize;
            if kinopio.unk_1b4() == 0
                && Rec8076c900Reference::at(reference).unk_ac() <= body.pos().x()
            {
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world, 0x67, body.pos().addr, 1);
                kinopio.set_unk_1b4(1);
            }
            if kinopio.unk_1b4() != 0 {
                let call = ptr_at(ptr_at(sub) + 0x5C);
                call_f32x3_u32x2(
                    call,
                    platform::read_f32(crate::platform::rel(0x807C_F14C)),
                    platform::read_f32(crate::platform::rel(0x807C_F14C)),
                    platform::read_f32(crate::platform::rel(0x807C_F150)),
                    sub as u32,
                    0x54,
                );
                body.pos().set_x(Rec8076c900Reference::at(reference).unk_ac() - platform::read_f32(crate::platform::rel(0x807C_F170)));
            }
            if abi_call1!(crate::platform::rel(0x8079_2A20), (kinopio.unk_1b8() as u32)) != 0 {
                body.set_draw_enabled(false);
                kinopio.set_unk_1a8(0xE);
            }
        }
        0x13 => {
            let exit = ptr_at(ptr_at(this + DaWmKinopio::OFFSET_VPTR) + 0x68);
            abi_call1!(exit, this);
        }
        _ => {}
    }
}

/// Clears the `+0x190` word of a stage record.
///
/// # Original
/// - Ghidra: `FUN_8076c6b0` at `0x8076C6B0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076c6b0_FUN_8076c6b0.c`
///
/// # Arguments
/// * `this` - record; written word `+0x190`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `this` must be writable at `+0x190`.
///
/// # Confidence
/// high - `li r0,0; stw r0,0x190(r3); blr`.
pub unsafe fn set_unk_190_8076c6b0(this: usize) {
    let kinopio = DaWmKinopio::at(this);
    kinopio.set_unk_190(0);
}

/// Seeds the ship actor's cached transform and its three `+0xDC` floats.
///
/// # Original
/// - Ghidra: `FUN_8076c360` at `0x8076C360` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076c360_FUN_8076c360.c`
/// - Raw words: `lfs` of `0xac`/`0xb0`/`0xb4` into `0x128`/`0x12c`/`0x130`,
///   `lfs r0,0xfffff12c(r4)` (`0x807CF12C` = `100.0`) into `0x134`, then
///   `lfs r0,0xfffff130(r4)` (`0x807CF130` = `1.9`) into `0xdc`/`0xe0`/`0xe4`.
///
/// # Arguments
/// * `this` - the ship actor; source position `+0xAC..+0xB4`, cached copy
///   `+0x128..+0x134`, three scale slots `+0xDC..+0xE4`.
///
/// # Returns
/// `1`, the constant loaded by `li r3,1` at `0x8076C3B0`.
///
/// # Side effects
/// Calls `0x8076C4E0(this)`, `0x8076C580(this)` and `0x8076C620(this)` (none has
/// a Rust body yet) and writes seven floats.
///
/// # Safety
/// `this` must be a live ship actor and the three callees must be callable.
///
/// # Confidence
/// high - the two constant addresses were re-read from the ELF (`100.0` and
/// `1.9`) and every store displacement is explicit in the raw words.
pub unsafe fn create_kinopio_actor_8076c360(this: usize) -> u32 {
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    abi_call1!(crate::platform::rel(0x8076_C4E0), this);
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(platform::read_f32(crate::platform::rel(0x807C_F12C)));
    abi_call1!(crate::platform::rel(0x8076_C580), this);
    abi_call1!(crate::platform::rel(0x8076_C620), this);
    let scale = platform::read_f32(crate::platform::rel(0x807C_F130));
    body.scale().set_x(scale);
    body.scale().set_y(scale);
    body.scale().set_z(scale);
    1
}

/// Reports whether the world is in the "ship route ready" state.
///
/// # Original
/// - Ghidra: `FUN_8076d280` at `0x8076D280` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d280_FUN_8076d280.c`
/// - Raw words: `li r31,0`; `bl 0x800FC9C0`; `beq` past the second call on a
///   zero result; `li r3,0` + `bl 0x800FCA20`; `bne` past the flag; `li r31,1`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `0x800FC9C0()` is non-zero and `0x800FCA20(0)` is zero, else `0`.
///
/// # Side effects
/// Two `main.dol` queries only.
///
/// # Safety
/// Both `main.dol` targets must be callable; `0x8076C4E0` calls this helper.
///
/// # Confidence
/// high - the short-circuit order, the `li r3,0` argument and the two branch
/// conditions are literal.
pub unsafe fn is_first_check_set_and_second_clear_8076d280() -> u32 {
    let mut ready = 0u32;
    if call0_ret(0x800F_C9C0) != 0 && abi_call1!(0x800F_CA20, 0) == 0 {
        ready = 1;
    }
    ready
}

/// Opens the ship model block and creates the `character_SV` graphics object.
///
/// Allocates a `0xC`-byte descriptor (`0x802B9210`), constructs it with
/// `0x800D6CC0(size, 4)`, stores the result at `+0x188` and enables it with
/// `0x800D6DF0(handle, 1, 1, 1)`. Then binds the `character_SV` /
/// `g3d/model.brres` pair through `0x800F6710`, and when [`is_first_check_set_and_second_clear_8076d280`]
/// reports the ship route ready, creates the `0x28F` graphics object with
/// flag `0x10000` and stores it at `+0x1B8`.
///
/// # Original
/// - Ghidra: `FUN_8076c4e0` at `0x8076C4E0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076c4e0_FUN_8076c4e0.c`
/// - Raw words: `li r3,12` + `bl 0x802B9210`; null-guarded `li r4,4` +
///   `bl 0x800D6CC0`; `stw r3,0x188(r31)`; `li r4/r5/r6,1` +
///   `bl 0x800D6DF0`; `bl 0x800F6710(r31, 0x808168CC, 0x808168E0,
///   0x808168CC, 1)`; `bl 0x8076D280`; `beq` past `li r3,0x28F` /
///   `lis r5,1` / `bl 0x800F2A00` / `stw r3,0x1B8(r31)`.
/// - `0x808168CC` = `"character_SV"`, `0x808168E0` = `"g3d/model.brres"`.
///
/// # Arguments
/// * `this` - the ship actor; the descriptor handle lands at `+0x188` and the
///   optional graphics object at `+0x1B8`.
///
/// # Returns
/// Nothing (`r3` is not read by the caller).
///
/// # Side effects
/// One heap allocation, four engine calls and the `+0x188`/`+0x1B8` stores.
///
/// # Safety
/// `this` must be live storage; the allocation and the `0x800D6DF0` target
/// must be callable (the C calls it with a possibly-null handle).
///
/// # Confidence
/// high - the allocation size, the `4` alignment hint, all five
/// `0x800F6710` arguments and the `0x28F`/`0x10000` pair are literal.
pub unsafe fn create_kinopio_model_8076c4e0(this: usize) {
    let kinopio = DaWmKinopio::at(this);
    let storage = abi_call1!(0x802B_9210, 0x0C) as usize;
    let mut handle = 0u32;
    if storage != 0 {
        handle = abi_call2!(D_PY_MDL_MNG_CT, storage, 4);
    }
    kinopio.set_unk_188(handle);
    abi_call4!(D_PY_MDL_MNG_CREATE, handle, 1, 1, 1);
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
    if crate::platform::in_frame(crate::platform::rel(0x8076_D280u32), || is_first_check_set_and_second_clear_8076d280()) != 0 {
        let object = abi_call5!(0x800F_2A00, 0x28F, this, 0x1_0000, 0, 0);
        kinopio.set_unk_1b8((object) as i32);
    }
}

/// Pushes the ship transform, its scale and its three angles into the model.
///
/// Runs `0x800F6910(0.5, 0.8)`, copies the position `+0xAC..+0xB4`, the scale
/// `+0xDC..+0xE4` and the three `s16` angles `+0x100..+0x104` into stack
/// records, passes them to `0x800D6F40(handle, &position, &angles, &scale)`,
/// and finally flushes with `0x800D6E90(handle)`.
///
/// # Original
/// - Ghidra: `FUN_8076c580` at `0x8076C580` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076c580_FUN_8076c580.c`
/// - Raw words: `lfs f1,-0xec0(r5)` with `r5 = 0x807D0000` (`0x807CF140` =
///   `0.5`) and `lfs f2,-0xebc(r4)` (`0x807CF144` = `0.8`) into `0x800F6910`;
///   three `stfs` from `0xAC`/`0xB0`/`0xB4` at `r1+0x1C`; three `stfs` from
///   `0xDC`/`0xE0`/`0xE4` at `r1+0x10`; three `lha`/`sth` from
///   `0x100`/`0x102`/`0x104` at `r1+0x8`; `bl 0x800D6F40(*(+0x188),
///   r1+0x1C, r1+0x8, r1+0x10)`; `bl 0x800D6E90(*(+0x188))`.
///
/// # Arguments
/// * `this` - the ship actor: handle at `+0x188`, position `+0xAC`, scale
///   `+0xDC`, angles `+0x100`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F6910`, `0x800D6F40` and `0x800D6E90`.
///
/// # Safety
/// `this` must be live and `+0x188` must hold the descriptor created by
/// [`create_kinopio_model_8076c4e0`].
///
/// # Confidence
/// high - the argument order of `0x800D6F40` (`r4` position, `r5` angles, `r6`
/// scale) and both constants were re-read from the ELF.
pub unsafe fn push_kinopio_transform_to_model_8076c580(this: usize) {
    let kinopio = DaWmKinopio::at(this);
    let body = DBaseActor::at(this);
    // observed 0x8076C59C..0x8076C5A4: r3 is still `this`
    // (`dWmDemoActor_c::CalcShadow(float, float)`).
    crate::platform::guest_fn!(0x800F_6910usize, fn(u32, f32, f32))(
        this as u32,
        platform::read_f32(crate::platform::rel(0x807C_F140)), // 0.5
        platform::read_f32(crate::platform::rel(0x807C_F144)), // 0.8
    );

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = body.pos().x();
    position[1] = body.pos().y();
    position[2] = body.pos().z();

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[0] = body.angle().x() as u16;
    angles[1] = body.angle().y() as u16;
    angles[2] = body.angle().z() as u16;

    let mut scale = crate::platform::GuestLocal::new( [0f32; 3]);
    scale[0] = body.scale().x();
    scale[1] = body.scale().y();
    scale[2] = body.scale().z();

    let handle = kinopio.unk_188();
    abi_call4!(
        D_PY_MDL_MNG_CALC,
        handle,
        position.as_ptr() as u32,
        angles.as_ptr() as u32,
        scale.as_ptr() as u32
    );
    abi_call1!(D_PY_MDL_MNG_PLAY, handle);
}

/// Resets the ship transform and issues the model's `0x5C` parameter call.
///
/// Writes the three `main.dol` origin words `0x80377DC8`/`0x80377DCC`/
/// `0x80377DD0` into `+0xAC..+0xB4`, overrides `+0xAC` with `-500.0`
/// (`0x807CF148`), then calls the virtual slot `+0x5C` of
/// `*(*(this + 0x188) + 4)` with `(5.0, 5.0, 0.0, 4)`. Clears the byte at
/// `+0x1B4` and tail-runs [`set_unk_190_8076c6b0`].
///
/// # Original
/// - Ghidra: `FUN_8076c620` at `0x8076C620` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076c620_FUN_8076c620.c`
/// - Raw words: `lfs`/`stfs` of `0x80377DC8`/`0x80377DCC`/`0x80377DD0` into
///   `0xAC`/`0xB0`/`0xB4`; `lfs f0,-0xeb8(r6)` with `r6 = 0x807CF110`
///   (`0x807CF148` = `-500.0`) stored again at `0xAC`; `fmr f2,f1` with
///   `f1 = *(0x807CF14C)` = `5.0`; `lfs f3,0x40(r6)` (`0x807CF150` = `0.0`);
///   `lwz r5,0x188(r3)`; `lwz r3,4(r5)`; `lwz r12,0(r3)`; `lwz r12,0x5C(r12)`
///   with `li r4,4`; `stb 0,+0x1B4`; `bl 0x8076C6B0`.
/// - Ghidra prints the three float arguments as `double`; the instructions are
///   `lfs`/`fmr`, so they are single precision in `f1..f3`.
///
/// # Arguments
/// * `this` - the ship actor: position `+0xAC`, descriptor `+0x188`, flag byte
///   `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six float stores, one virtual call and one byte store, then
/// [`set_unk_190_8076c6b0`].
///
/// # Safety
/// `+0x188` must hold the descriptor from [`create_kinopio_model_8076c4e0`] and its second word
/// must point at a live object with vtable slot `+0x5C`.
///
/// # Confidence
/// high - the vtable offset `0x5C`, the `r4 = 4` argument and all three float
/// constants were re-read from the ELF; the `-500.0` override of `+0xAC` is
/// written after the `0x80377DC8` default, exactly as in the raw words.
pub unsafe fn reset_kinopio_transform_8076c620(this: usize) {
    let kinopio = DaWmKinopio::at(this);
    let body = DBaseActor::at(this);
    body.pos().set_x(platform::read_f32(0x8037_7DC8));
    body.pos().set_y(platform::read_f32(0x8037_7DCC));
    body.pos().set_z(platform::read_f32(0x8037_7DD0));
    body.pos().set_x(platform::read_f32(crate::platform::rel(0x807C_F148))); // -500.0

    let sub = WmKinopioUnk188::at(kinopio.unk_188() as usize).unk_4() as usize;
    let amount = platform::read_f32(crate::platform::rel(0x807C_F14C)); // 5.0
    vmethod_f32x3_u32(
        sub,
        0x5C,
        amount,
        amount,
        platform::read_f32(crate::platform::rel(0x807C_F150)), // 0.0
        4,
    );

    kinopio.set_unk_1b4(0);
    set_unk_190_8076c6b0(this);
}

/// Fires the `+0x84` virtual of the `+0x188` sub-object when its animation
/// reaches the last frame, and wraps the `+0x1AC` counter at `1000`.
///
/// # Original
/// - Ghidra: `FUN_8076d140` at `0x8076D140` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d140_FUN_8076d140.c`
/// - Raw words: `lwz r4,0x1a8(r3)` + `addi r0,r4,-2` + `cmpli cr0,0,r0,0x7`
///   is an unsigned `2..=9` window; `lwz r3,0x188(r3)` + `lwz r3,0x4(r3)`
///   reaches the sub-object, `lfs r31,0x50(r3)` its end position and
///   `bl 0x80168080` (`object + 0x28`) its current frame in `f1`;
///   `lfs r0,0xfffff158` is `0x807CF158 = 1.0`, `fc010000` is
///   `fcmpu cr0,f1,f0` and `lfs r1,0xfffff150` is `0x807CF150 = 0.0`, the
///   argument of the indirect `+0x84` call.
///
/// # Arguments
/// * `this` - actor with the state word `+0x1A8`, the sub-object handle
///   `+0x188` and the wrap counter `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80168080(this_sub + 0x28)` every tick of the `2..=9` state window,
/// may call vtable slot `+0x84` of the sub-object with `0.0f`, and may reset
/// `+0x1AC` to `0`.
///
/// # Safety
/// `this` must be live; when the state window matches, `*(this + 0x188) + 4`
/// must be a live object with a vtable.
///
/// # Confidence
/// high - the state window, both float constants, the `0x50`/`0x28` field
/// offsets, the `+0x84` slot and the `1000` wrap are all literal.
pub unsafe fn advance_animation_loop_counter_8076d140(this: usize) {
    let kinopio = DaWmKinopio::at(this);
    if (kinopio.unk_1a8() as u32).wrapping_sub(2) < 8 {
        let object = WmKinopioUnk188::at(kinopio.unk_188() as usize).unk_4() as usize;
        let end = Rec8076d140Object::at(object).unk_50();
        let current = call_f32_1(BANM_GET_FRAME, (object + 0x28) as u32);
        if current == end - 1.0f32 {
            let slot = platform::read_u32(platform::read_u32(object) as usize + 0x84);
            // observed: r3 = object (`lwz r3,0x4(r4)`) at the `bctrl`.
            let set_frame = crate::platform::guest_fn!(slot as usize, fn(u32, f32));
            set_frame(object as u32, 0.0);
            let next = kinopio.unk_1ac() + 1;
            kinopio.set_unk_1ac(next);
        }
    }
    if kinopio.unk_1ac() > 1000 {
        kinopio.set_unk_1ac((0) as i32);
    }
}

/// Re-seeds a sound/effect handle at a world-map route position.
///
/// Reads the three position floats of `record` through the world scene, then
/// re-submits the handle with the record's `+4` value as `f1`, `1.9 * +0xC`
/// and `1.9 * +0x10` as `f2`/`f3`, the record's `+8` halfword as `r6` and the
/// main.dol vector `0x80377DD4` as `r7`.
///
/// # Original
/// - Ghidra: `FUN_8076d1f0` at `0x8076D1F0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076d1f0_FUN_8076d1f0.c`
/// - Raw words: `lwz r3,0xffffa18c(r6)` with `r6 = 0x8043` is the world at
///   `0x8042A18C`; `bl 0x801006e0` writes the position to the 16-byte local;
///   `lfs r3,0xfffff130` is `0x807CF130 = 1.9`, `ec430072`/`ec630032` are the
///   two `fmuls` with that constant, `a8df0008` is the sign-extended halfword
///   at `+8`, and `addi r7,r7,32212` with `r7 = 0x8037` is the address
///   `0x80377DD4` (not a dereference).
///
/// # Arguments
/// * `this` - sound/effect handle owner; `+0x1B4` flag is cleared.
/// * `name` - name/id passed to `0x801006E0` in `r4`.
/// * `record` - five-field config: `f32 +0`, `f32 +4`, `i16 +8`, `f32 +0xC`,
///   `f32 +0x10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x801006E0` position lookup, one `0x800F69F0` submit with three
/// floats and five integer arguments, and `*(u8*)(this + 0x1B4) = 0`.
///
/// # Safety
/// `0x8042A18C` must hold a live scene and `record` must be readable.
///
/// # Confidence
/// high - the `1.9` scale, the `+4`/`+8`/`+0xC`/`+0x10` record layout, the
/// hand-built stack buffer and the `0x80377DD4` address are literal; the
/// meaning of the callee is `// unknown:` beyond its argument shape.
pub unsafe fn start_jump_to_map_node_8076d1f0(this: usize, name: u32, record: usize) {
    let kinopio = DaWmKinopio::at(this);
    let world = platform::read_u32(0x8042_A18C);
    // observed: Ghidra prints a 16-byte local; 0x801006E0 writes the vec3.
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 4]);
    abi_call3!(
        DA_WM_MAP_GET_NODE_POS,
        world,
        name,
        position.as_mut_ptr() as u32
    );
    let scale = platform::read_f32(crate::platform::rel(0x807C_F130));
    call_f32x3_u32x5(
        0x800F_69F0,
        Rec8076d1f0Record::at(record).unk_4(),
        scale * Rec8076d1f0Record::at(record).unk_c(),
        scale * Rec8076d1f0Record::at(record).unk_10(),
        this as u32,
        position.as_mut_ptr() as u32,
        0,
        (Rec8076d1f0Record::at(record).unk_8() as i16) as u32,
        0x8037_7DD4,
    );
    kinopio.set_unk_1b4(0);
}
