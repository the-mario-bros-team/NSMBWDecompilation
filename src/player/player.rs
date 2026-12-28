//! `dAcPy_c`, the playable character (Mario, Luigi and the Toads): its actions,
//! its states and its demo (cutscene) states.
//!
//! Start at [`d_ac_py_ctor`], the constructor, then the `initializeState_*`,
//! `executeState_*` and `finalizeState_*` functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md), where it was first
//! taken for world-map code; constants and helpers they share are still there.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80141a60PartnerArr, ActUnkDAcPyCcCallBackThemArr};
use crate::game::layouts::{ActUnk80133950PositionArr, ActUnk8013aba0VecPtrArr, ActUnk8013b610ActorArr, ActUnk80142030TableArr, ActUnk80142660TableArr, RecAcpyAAnimTable, RecScaleConstants, RecW102Dat80370e20, RecW102Dat80370e44, RecW102Dat8037115c, RecW102Dat803713c0, RecW102Dat803713cc, RecW102Dat803713d8, RecW102Dat80371450, RecW102Dat8037145c, RecW102Dat80371468, RecW98Vec0, RecW98Vec13380371408, RecW98Vec1608037154c, RecW98Vec3180370f40, RecW98Vec3280370f4c};
use crate::game::layouts::{ActUnk80132340VtableView, ActUnk801336e0PositionView, ActUnk801386b0PositionView, ActUnk801396c0VtableView, ActUnk8013bb90VtableView, ActUnk8013ce00VtableView, ActUnk8013d3b0VtableView, ActUnk80140670VtableView, ActUnk80140cd0VtableView, ActUnk80140db0VtableView, ActUnk80141140VtableView, ActUnk80141640VtableView, ActUnk801416f0VtableView, ActUnk801436f0VtableView, ActUnk80145bd0VtableView, ActUnk80145cc0VtableView, ActUnk801461d0VtableView, ActUnk80147250VtableView, ActUnkAcpyAAnimVtableView, ActUnkAcpyAK64AddrView, ActUnkDAcPyEndDemoDokanCannonPositionView, ActUnkDAcPyVineActionAttackVtableView};
use crate::game::layouts::{DAcPyCBank, DAcPyCBase, DAcPyCCurrentVtable, DAcPyCCurve, DAcPyCEntry, DAcPyCFirst, DAcPyCHandle, DAcPyCHolder, DAcPyCObjectVtable, DAcPyCPartnerVtable, DAcPyCPort, DAcPyCPortVtable, DAcPyCProbe, DAcPyCRecord, DAcPyCRide, DAcPyCSecond, DAcPyCSlot, DAcPyCSource, DAcPyCSrc, DAcPyCSub, DAcPyCSubVtable, DAcPyCVelocity};
use crate::game::layouts::{JmpInf, PlUnk1508Member28, PlUnk388};
use crate::game::layouts::{SFStateVirtualID};
use crate::game::layouts::{PlUnk100c, PlUnk1508};
use crate::game::layouts::{DBgCtr, DCc};
use crate::game::layouts::{DaYoshi, PlUnk80429fc0};
use crate::game::layouts::{DBg, DBgParameter, DPyMdlBase, DPyMdlMng, DScStage, DaPyDemoMng};
use crate::game::worldmap::*;
use crate::game::layouts::{DAcPy, DActor, DBaseActor, DaPlBase, FBase};


// ===========================================================================
// Motion table and controller slot
// ===========================================================================
/// Returns the table of the player's collision sensor points for his size and
/// state.
///
/// # Original
/// - Ghidra: `FUN_80142580` at `0x80142580` (220 bytes)
/// - Symbol: `dAcPy_c::getBgPointData()`
/// - Evidence: `work/ghidra/main-gb/export/80142580_FUN_80142580.c`
///
/// # Arguments
/// * `wm` - player.
///
/// # Returns
/// Pointer to the selected animation table entry:
/// * `0x802F5500` when status flag `0x3C` is clear or flag `0x3E` is set;
/// * `0x802F5540` when flag `0x3B` is set;
/// * otherwise `0x80142510(player_index, kind)` with `kind` decoded from the
///   controller button word at `controller+0x160`.
///
/// # Side effects
/// None - pure selection.
///
/// # Safety
/// `wm` must be live and `+0x2A64` must point at a readable controller.
///
/// # Confidence
/// high - the table arithmetic is fully visible in `0x80142510`; only the
/// button-bit meanings (`1/4/0x10`, and `+0x154 == 0x75`) are inferred.
pub unsafe fn wm_motion_table(wm: usize) -> usize {
    if !flag_test(wm, 0x3C) || flag_test(wm, 0x3E) {
        if !flag_test(wm, 0x3B) {
            let controller = crate::game::layouts::DAcPy::at(wm as usize).model() as usize;
            let buttons = DPyMdlBase::at(controller).unk_160();
            // inferred: decode the button word into a 0..=4 motion kind. The
            // priority order is exactly the original's nested if/else chain.
            let kind = if buttons & 1 == 0 {
                if buttons & 4 == 0 {
                    if buttons & 0x10 == 0 {
                        // unknown: controller+0x154 == 0x75 selects kind 4;
                        // the field looks like a mode id but is not proven.
                        if DPyMdlBase::at(controller).unk_154() == 0x75 {
                            4
                        } else {
                            0
                        }
                    } else {
                        3
                    }
                } else {
                    2
                }
            } else if crate::game::layouts::DaPlBase::at(wm).powerup() != 3 {
                1
            } else {
                0
            };
            platform::call3(
                ANIM_TABLE_SELECT,
                wm as u32,
                crate::game::layouts::DaPlBase::at(wm).powerup(),
                kind,
            ) as usize
        } else {
            ANIM_TABLE_FLAG_3B
        }
    } else {
        ANIM_TABLE_SPECIAL
    }
}

// ===========================================================================
// Long animation start/stop
// ===========================================================================
/// Starts the star power on a player for the given number of frames.
///
/// # Original
/// - Ghidra: `FUN_80145bd0` at `0x80145bd0` (128 bytes)
/// - Symbol: `dAcPy_c::setStarBase(daPlBase_c::StarSet_e, int)`
/// - Evidence: `work/ghidra/main-gb/export/80145bd0_FUN_80145bd0.c`
///
/// # Arguments
/// * `wm` - player.
/// * `immediate` - when `0`, first plays actor effect `0x37`.
/// * `anim_id` - animation id; `0` leaves the actor untouched.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * May call the actor's vtable slot `+0x434` with `(0x37, 0)`.
/// * Stores `anim_id` at `+0x1070`.
/// * For ids above `0x3B`, starts the shared audio state.
/// * Calls the controller object's vtable slot `+0x40`.
///
/// # Safety
/// `wm` must be live; `+0x2A64` must point at a valid controller object.
///
/// # Confidence
/// medium - field roles are inferred; the calls and stores are exact.
pub unsafe fn wm_start_anim(wm: usize, immediate: u32, anim_id: u32) {
    if immediate == 0 {
        // observed: effect id 0x37, second argument 0. The actor virtual base
        // is a member at +0x60, so `this` stays the actor pointer.
        let vtable = platform::read_u32(wm + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let entry = ActUnk80145bd0VtableView::at(vtable).unk_434() as usize;
        let _ = platform::call3(entry, wm as u32, 0x37, 0);
    }
    if anim_id != 0 {
        crate::game::layouts::DaPlBase::at(wm as usize).set_unk_1070(anim_id);
        if (anim_id as i32) >= 0x3C {
            platform::call0(AUDIO_LONG_ANIM_START);
        }
        let controller = crate::game::layouts::DAcPy::at(wm as usize).model() as usize;
        let _ = vcall0(controller, 0x40);
    }
}

/// Ends the player's star power.
///
/// # Original
/// - Ghidra: `FUN_80145c50` at `0x80145c50` (104 bytes)
/// - Symbol: `dAcPy_c::endStar()`
/// - Evidence: `work/ghidra/main-gb/export/80145c50_FUN_80145c50.c`
///
/// # Arguments
/// * `wm` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x1070` is non-zero: clears it, calls controller vtable slots
/// `+0x44` and `+0x4C`, then calls the shared audio stop helper.
///
/// # Safety
/// `wm` must be live; `+0x2A64` must point at a valid controller object.
///
/// # Confidence
/// medium - same inference level as [`wm_start_anim`].
pub unsafe fn wm_stop_anim(wm: usize) {
    if crate::game::layouts::DaPlBase::at(wm as usize).unk_1070() != 0 {
        crate::game::layouts::DaPlBase::at(wm as usize).set_unk_1070(0);
        let controller = crate::game::layouts::DAcPy::at(wm as usize).model() as usize;
        let _ = vcall0(controller, 0x44);
        let _ = vcall0(controller, 0x4C);
        platform::call0(AUDIO_LONG_ANIM_STOP);
    }
}

// ===========================================================================
// Held-item state
//// The player can carry another actor.
///
/// `+0x244` holds a holder whose
// first word is the carried actor; this helper clears the "action" flags and
// re-derives whether the carried object still counts as active.
// ===========================================================================
/// Updates the object the actor is holding.
///
/// # Original
/// - Ghidra: `FUN_80144030` at `0x80144030` (204 bytes)
/// - Symbol: `dAcPy_c::clearJumpActionInfo(int)`
/// - Evidence: `work/ghidra/main-gb/export/80144030_FUN_80144030.c`
///
/// # Arguments
/// * `wm` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * Clears status flags `0xA7`, `0x0E`, `0x4D`.
/// * Sets flag `0xB7` when the held object is not an active carried item.
/// * In mode `2` or `4` (`+0x153C`), calls `0x80147250(wm, 0)`.
/// * Calls `0x801299B0(wm)` at the end.
///
/// # Safety
/// `wm` must be live; `+0x244` must be `0` or point at a holder whose first
/// word is `0` or a live actor.
///
/// # Confidence
/// medium - the flag writes are exact; the "held item" semantics of `+0x244`
/// and the `0x97` type id are inferred from the shape. The function stayed in
/// the staging lane until the final pass, when it was accepted as the only
/// inferred-role member of the player group.
pub unsafe fn wm_update_held_item(wm: usize) {
    flag_clear(wm, 0xA7);
    flag_clear(wm, 0x0E);
    flag_clear(wm, 0x4D);
    let mut active = false;
    let holder = crate::game::layouts::DActor::at(wm as usize).bc().unk_58() as usize;
    if holder != 0 {
        let actor = crate::game::layouts::DBgCtr::at(holder).owner() as usize;
        if actor != 0 {
            // observed: type id 0x97 at +8, and bits 0x10/0x20 at +0x120,
            // mark the held object as active.
            active = FBase::at(actor as usize).profile_name() == 0x97;
            let flags = DBaseActor::at(actor as usize).flags_120();
            if flags & 0x10 != 0 || flags & 0x20 != 0 {
                active = true;
            }
        }
    }
    if !active {
        flag_set(wm, 0xB7);
    }
    let mode = DAcPy::at(wm).unk_153c();
    if mode == 4 || mode == 2 {
        platform::call2(SET_MODE, wm as u32, 0);
    }
    // unknown: 0x801299B0 is outside this lane and not translated here.
    platform::call1(FUN_801299B0, wm as u32);
}

/// Resets the actor's timer and effect fields.
///
/// Returns immediately when status flag `4` is set. Otherwise it calls
/// `0x80056D50`, clears two pending action values through `0x801472F0`,
/// resets the timer fields at `+0x1070`, `+0x1DD4`, `+0x17C8`, `+0x27C8`,
/// `+0x1538`, `+0x27FC`, `+0x2070` and `+0x1DE8` through `0x80052ED0`,
/// decrements the two bytes at `+0x1568`/`+0x1569`, resets the five
/// `0x2A84..0x2A92` counters through `0x8012CAD0`, and finally releases
/// `+0xEA4` when the `+0x2A88` counter reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80143790` at `0x80143790` (236 bytes)
/// - Symbol: `dAcPy_c::calcTimerProc()`
/// - Evidence: `work/ghidra/main-gb/export/80143790_FUN_80143790.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Many writes through the listed helpers; see the body.
///
/// # Safety
/// `actor` must be live and all offsets valid for the field set above.
///
/// # Confidence
/// high - the call order and offsets are explicit.
pub unsafe fn wm_actor_reset_effects(actor: usize) {
    if flag_test(actor, 4) {
        return;
    }
    platform::call1(FUN_80056D50, actor as u32);
    platform::call1(FUN_801472F0, actor as u32);
    platform::call1(FUN_80052ED0, (actor + 0x1070) as u32);
    platform::call1(FUN_8012CAD0, (actor + 0x2A84) as u32);
    wm_countdown_byte(actor + 0x1568);
    wm_countdown_byte(actor + 0x1569);
    platform::call1(FUN_80052ED0, (actor + 0x1DD4) as u32);
    platform::call1(FUN_8012CAD0, (actor + 0x2A8A) as u32);
    platform::call1(FUN_8012CAD0, (actor + 0x2A86) as u32);
    platform::call1(FUN_80052ED0, (actor + 0x17C8) as u32);
    platform::call1(FUN_80052ED0, (actor + 0x27C8) as u32);
    platform::call1(FUN_8012CAD0, (actor + 0x2A8E) as u32);
    platform::call1(FUN_80052ED0, (actor + 0x1538) as u32);
    platform::call1(FUN_8012CAD0, (actor + 0x2A90) as u32);
    platform::call1(FUN_8012CAD0, (actor + 0x2A92) as u32);
    platform::call1(FUN_80052ED0, (actor + 0x27FC) as u32);
    platform::call1(FUN_80052ED0, (actor + 0x2070) as u32);
    platform::call1(FUN_80052ED0, (actor + 0x1DE8) as u32);
    if (crate::game::layouts::DAcPy::at(actor as usize).unk_2a88() as i16) != 0
        && (platform::call1(FUN_8012CAD0, (actor + 0x2A88) as u32) as u16 as i16) == 0
    {
        platform::call1(FUN_8005E790, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32);
    }
}

/// Counts the player's star timer down and ends the star when it runs out.
///
/// Calls controller vtable slot `+0x4C` unconditionally. When `+0x1070` is
/// zero it calls actor vtable slot `+0x3E4`. Otherwise it copies the actor's
/// `+0x1544` value into controller `+0x144`, `+0x148` and `+0x14C`, calls
/// controller slots `+0x48` (when the animation id is above `0x19` and flags
/// `0xBB`/`0x5E` are clear) and `+0x44` (when below `10`), remaps id `0x78` to
/// `0x77` with two sound calls, and stops the shared audio state when the
/// current id is below `0x3C`.
///
/// # Original
/// - Ghidra: `FUN_80145CC0` at `0x80145CC0` (300 bytes)
/// - Symbol: `dAcPy_c::calcStarTimer()`
/// - Evidence: `work/ghidra/main-gb/export/80145cc0_FUN_80145cc0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Controller fields `+0x144..0x14C`, actor `+0x1070`, virtual calls, and two
/// sound calls `0x80057E70(actor, 0xAD/0xAE, 0)`.
///
/// # Safety
/// `actor + 0x2A64` must point at a live controller and `+0x60` must be the
/// actor virtual base.
///
/// # Confidence
/// medium - the Ghidra virtual calls omit their implicit `this`; the
/// controller/actor pointers are inferred from the field layout.
pub unsafe fn wm_anim_frame_update(actor: usize) {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let _ = vcall0(controller, 0x4C);
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1070() == 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let entry = ActUnk80145cc0VtableView::at(vtable).unk_3e4() as usize;
        let _ = platform::call1(entry, actor as u32);
        return;
    }
    let shared = crate::game::layouts::DAcPy::at(actor as usize).unk_1544().to_bits();
    DPyMdlBase::at(controller).set_unk_144(shared);
    DPyMdlBase::at(controller).set_unk_148(shared);
    DPyMdlBase::at(controller).set_unk_14c(shared);
    if platform::call2(0x8005_6CF0, actor as u32, 0xBB) == 0
        && platform::call2(0x8005_6CF0, actor as u32, 0x5E) == 0
        && crate::game::layouts::DaPlBase::at(actor).unk_1070() as i32 > 0x19
    {
        let _ = vcall0(controller, 0x48);
    }
    if (crate::game::layouts::DaPlBase::at(actor).unk_1070() as i32) < 10 {
        let _ = vcall0(controller, 0x44);
    }
    if crate::game::layouts::DaPlBase::at(actor).unk_1070() == 0x78 {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1070(0x77);
        platform::call3(FUN_80057E70, actor as u32, 0xAD, 0);
        platform::call3(FUN_80057E70, actor as u32, 0xAE, 0);
    }
    if (crate::game::layouts::DaPlBase::at(actor).unk_1070() as i32) < 0x3C {
        platform::call0(AUDIO_LONG_ANIM_STOP);
    }
}

/// Sets status flag `0xC1` for an active actor unless `+0x10D4` bit `0x4000`
/// is set.
///
/// # Original
/// - Ghidra: `FUN_80145E40` at `0x80145E40` (76 bytes)
/// - Symbol: `dAcPy_c::setWaterWalkFlag()`
/// - Evidence: `work/ghidra/main-gb/export/80145e40_FUN_80145e40.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May set status bit `0xC1`.
///
/// # Safety
/// `actor` must be live; `0x80056BD0` receives the actor in `r3`.
///
/// # Confidence
/// high - the guard and single flag set are explicit.
pub unsafe fn wm_set_flag_c1_if_active(actor: usize) {
    if platform::call1(FUN_80056BD0, actor as u32) != 0
        && (crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 0x4000) == 0
    {
        flag_set(actor, 0xC1);
    }
}

/// Copies four scale/limit constants into the actor.
///
/// Writes `0x802F57C0`, `0x802F57C4`, `0x802F57C8` and `0x802F57CC` to actor
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`. The source values are `0`,
/// `20.0`, `15.0` and `22.0` in `main.elf`.
///
/// # Original
/// - Ghidra: `FUN_801466D0` at `0x801466D0` (44 bytes)
/// - Symbol: `dAcPy_c::setPlayerData()`
/// - Evidence: `work/ghidra/main-gb/export/801466d0_FUN_801466d0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four words.
///
/// # Safety
/// `actor` must be writable through `+0x324`.
///
/// # Confidence
/// high - four direct copies.
pub unsafe fn wm_set_scale_constants(actor: usize) {
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(f32::from_bits(platform::read_u32(SCALE_CONSTANTS)));
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(f32::from_bits(RecScaleConstants::at(SCALE_CONSTANTS).unk_4()));
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(f32::from_bits(RecScaleConstants::at(SCALE_CONSTANTS).unk_8()));
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(f32::from_bits(RecScaleConstants::at(SCALE_CONSTANTS).unk_c()));
}

/// Points the player at his two speed tables, chosen by his power-up (`+0x1090`).
///
/// Reads `0x802F57D0[player] & 0xFF`, multiplies by `0xF0`, and stores
/// `0x803768B0 + offset` at `+0x1060` and `0x80376928 + offset` at `+0x1064`.
///
/// # Original
/// - Ghidra: `FUN_80146700` at `0x80146700` (56 bytes)
/// - Symbol: `dAcPy_c::setSpeedData()`
/// - Evidence: `work/ghidra/main-gb/export/80146700_FUN_80146700.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1060` and `+0x1064`.
///
/// # Safety
/// `actor + 0x1090` must hold a player index in `0..=3`.
///
/// # Confidence
/// high - the table lookup and stride are explicit.
pub unsafe fn wm_set_anim_table_pointers(actor: usize) {
    let player = crate::game::layouts::DaPlBase::at(actor).powerup() as usize;
    let offset = (platform::read_u32(ANIM_TABLE_INDEX + player * 4) & 0xFF) as usize * 0xF0;
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1060((ANIM_TABLE_A + offset) as u32);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1064((ANIM_TABLE_B + offset) as u32);
}

/// Points `+0x1068` at the normal or special motion table.
///
/// Player index `3` selects `0x802F5660` (base + `0x48`), every other player
/// selects `0x802F5618`.
///
/// # Original
/// - Ghidra: `FUN_80146740` at `0x80146740` (48 bytes)
/// - Symbol: `dAcPy_c::setModeGravity()`
/// - Evidence: `work/ghidra/main-gb/export/80146740_FUN_80146740.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1068`.
///
/// # Safety
/// `actor` must be writable at `+0x1068`.
///
/// # Confidence
/// high - one compare and one store.
pub unsafe fn wm_set_motion_table(actor: usize) {
    let offset = if crate::game::layouts::DaPlBase::at(actor).powerup() == 3 {
        0x48
    } else {
        0
    };
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1068((MOTION_TABLE_NORMAL + offset) as u32);
}

/// Returns the normal or special motion table for the current actor.
///
/// Calls `0x80056BD0(actor)`; a non-zero result selects `0x802F5660`, otherwise
/// `0x802F5618`. The actor parameter is inferred: Ghidra shows a no-argument
/// function, but `0x80056BD0` reads `actor + 0x1090`.
///
/// # Original
/// - Ghidra: `FUN_80146770` at `0x80146770` (56 bytes)
/// - Symbol: `dAcPy_c::getGravityData()`
/// - Evidence: `work/ghidra/main-gb/export/80146770_FUN_80146770.c`
///
/// # Arguments
/// * `actor` - player, passed through to `0x80056BD0`.
///
/// # Returns
/// Address of the selected motion table.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the actor argument is inferred from the callee's field access.
pub unsafe fn wm_get_motion_table(actor: usize) -> usize {
    if platform::call1(FUN_80056BD0, actor as u32) != 0 {
        MOTION_TABLE_SPECIAL
    } else {
        MOTION_TABLE_NORMAL
    }
}

/// Writes the actor mode byte, forcing `1` when the vtable vetoes.
///
/// Calls the actor virtual slot `+0xE0` with the actor as `this`. When the
/// result is zero it stores `mode` at `+0x153C`; otherwise it stores `1`.
///
/// # Original
/// - Ghidra: `FUN_80147250` at `0x80147250` (92 bytes)
/// - Symbol: `dAcPy_c::setScrollMode(signed char)`
/// - Evidence: `work/ghidra/main-gb/export/80147250_FUN_80147250.c`
///
/// # Arguments
/// * `actor` - player.
/// * `mode` - requested mode byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x153C`.
///
/// # Safety
/// `actor + 0x60` must be the actor virtual base and slot `+0xE0` callable.
///
/// # Confidence
/// high - the branch and byte store are explicit.
pub unsafe fn wm_set_mode_byte(actor: usize, mode: u8) {
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let entry = ActUnk80147250VtableView::at(vtable).unk_e0() as usize;
    let veto = platform::call1(entry, actor as u32);
    DAcPy::at(actor).set_unk_153c(if veto == 0 { mode } else { 1 });
}

/// Stores two action words and triggers the sound state.
///
/// Writes `a` to `+0x27F4`, `b` to `+0x27EC`, then calls
/// `0x8005E3B0(actor + 0xEA4, 1)`.
///
/// # Original
/// - Ghidra: `FUN_801472D0` at `0x801472D0` (20 bytes)
/// - Symbol: `dAcPy_c::setInvalidKeyTimer_LR(int, int)`
/// - Evidence: `work/ghidra/main-gb/export/801472d0_FUN_801472d0.c`
///
/// # Arguments
/// * `actor` - player.
/// * `a`, `b` - action words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two words and calls the sound helper.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - two stores and one call.
pub unsafe fn wm_set_action_and_sound(actor: usize, a: u32, b: u32) {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_27f4(a);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_27ec(b);
    platform::call2(FUN_8005E3B0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
}

/// Scales the actor's three axis values by `+0x1544` into `out`.
///
/// The original reads `+0x1544` first, then `+0xE0`, then `+0xDC`, and stores
/// `out[2]`, `out[0]`, `out[1]` in that order. The order is preserved.
///
/// # Original
/// - Ghidra: `FUN_80145980` at `0x80145980` (44 bytes)
/// - Symbol: `dAcPy_c::getModelScaleBase()`
/// - Evidence: `work/ghidra/main-gb/export/80145980_FUN_80145980.c`
///
/// # Arguments
/// * `out` - three-float destination vector.
/// * `actor` - object whose `+0xDC`, `+0xE0`, `+0xE4` are the axis values and
///   whose `+0x1544` is the scalar.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three floats at `out`.
///
/// # Safety
/// `out..out+12` must be writable and the actor fields readable.
///
/// # Confidence
/// high - five loads, three multiplies and three stores in fixed order; the
/// axis/scale roles are inferred from the arithmetic.
pub unsafe fn wm_actor_scaled_vector(out: usize, actor: usize) {
    let scale = DAcPy::at(actor as usize).unk_1544();
    let y = DBaseActor::at(actor as usize).scale().y();
    let z = DBaseActor::at(actor as usize).scale().x();
    let scaled_z = DBaseActor::at(actor as usize).scale().z() * scale;
    write_f32(out + 8, scaled_z);
    write_f32(out, z * scale);
    write_f32(out + 4, y * scale);
}

/// Releases a map child object and optionally frees it.
///
/// Calls `0x8015F800(object, 0)` whenever `object` is non-null, then calls
/// `0x802B9280(object)` only when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_8014A260` at `0x8014A260` (88 bytes)
/// - Symbol: `sFStateID_c<dAcPy_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8014a260_FUN_8014a260.c`
///
/// # Arguments
/// * `object` - map child object, or `0` for no-op.
/// * `free` - only a positive value releases the object's storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Detaches the object and may free its allocation.
///
/// # Safety
/// `object` must be null or a live map child.
///
/// # Confidence
/// high - the null test, call order and signed free test are explicit.
pub unsafe fn wm_map_object_free(object: usize, free: i32) -> usize {
    if object != 0 {
        platform::call2(FUN_8015F800, object as u32, 0);
        if free > 0 {
            platform::call1(FUN_802B9280, object as u32);
        }
    }
    object
}

/// Second release entry point, byte-identical to [`wm_map_object_free`].
///
/// # Original
/// - Ghidra: `FUN_8014A2C0` at `0x8014A2C0` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<dAcPy_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8014a2c0_FUN_8014a2c0.c`
///
/// # Arguments
/// * `object` - map child object, or `0`.
/// * `free` - only a positive value frees the object.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Same as [`wm_map_object_free`].
///
/// # Safety
/// `object` must be null or a live map child.
///
/// # Confidence
/// high - the evidence body is identical to `0x8014A260`.
pub unsafe fn wm_map_object_free_b(object: usize, free: i32) -> usize {
    if object != 0 {
        platform::call2(FUN_8015F800, object as u32, 0);
        if free > 0 {
            platform::call1(FUN_802B9280, object as u32);
        }
    }
    object
}

/// Walks up to five `+0x30` child links and returns the first node whose child
/// has a non-zero virtual slot `+0x0C`.
///
/// The original checks the child returned by `+0x30` *before* descending; when
/// all five checks return zero it recurses on the sixth link.
///
/// # Original
/// - Ghidra: `FUN_8014A4F0` at `0x8014A4F0` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<dAcPy_c>::superID() const`
/// - Evidence: `work/ghidra/main-gb/export/8014a4f0_FUN_8014a4f0.c`
///
/// # Arguments
/// * `node` - first node in the child chain.
///
/// # Returns
/// The parent node whose child passed the slot test, or the recursive result.
///
/// # Side effects
/// Calls virtual slot `+0x0C` up to five times per recursion level.
///
/// # Safety
/// Every reachable `+0x30` link must point at a live object whose vtable has a
/// slot at `+0x0C`.
///
/// # Confidence
/// high - the unrolled five checks and the tail recursion are explicit.
pub unsafe fn wm_map_child_chain(node: usize) -> usize {
    let mut current = node;
    let mut checked = 0;
    while checked < 5 {
        let child = SFStateVirtualID::at(current as usize).unk_30() as usize;
        if vcall0(child, 0x0C) != 0 {
            return current;
        }
        current = child;
        checked += 1;
    }
    wm_map_child_chain(SFStateVirtualID::at(current as usize).unk_30() as usize)
}

/// Compares a map object's name with a supplied name after the last `:`.
///
/// `0x802E1C40(text, ':')` is the `strrchr`-shaped search; both sides skip the
/// separator when it is present, then `0x802E1AB4` compares them.
///
/// # Original
/// - Ghidra: `FUN_8014A5D0` at `0x8014A5D0` (136 bytes)
/// - Symbol: `sFStateID_c<dAcPy_c>::isSameName(const char*) const`
/// - Evidence: `work/ghidra/main-gb/export/8014a5d0_FUN_8014a5d0.c`
///
/// # Arguments
/// * `object` - map object whose virtual slot `+0x20` returns its name.
/// * `name` - candidate NUL-terminated name.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// Two name scans and one comparison; no writes.
///
/// # Safety
/// `object` must be live and both names must be NUL-terminated.
///
/// # Confidence
/// high - both searches and the comparison are explicit.
pub unsafe fn wm_map_object_name_matches(object: usize, name: usize) -> bool {
    let sep = platform::call2(FUN_802E1C40, name as u32, 0x3A);
    let candidate = if sep == 0 {
        name as u32
    } else {
        sep.wrapping_add(1)
    };
    let own = vcall0(object, 0x20);
    let own_suffix = platform::call2(FUN_802E1C40, own, 0x3A);
    platform::call2(FUN_802E1AB4, own_suffix.wrapping_add(1), candidate) == 0
}

/// Plays the two spin-down effects on the actor's `+0x1570` and `+0x1698`
/// sub-objects.
///
/// # Original
/// - Ghidra: `FUN_801268F0` at `0x801268F0` (120 bytes)
/// - Symbol: `dAcPy_c::setSpinHipAttackEffect()`
/// - Evidence: `work/ghidra/main-gb/export/801268f0_FUN_801268f0.c`
///
/// # Arguments
/// * `actor` - player playing the effects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two effect spawns at the actor's `+0xAC` position.
///
/// # Safety
/// `actor` and both sub-objects must be live.
///
/// # Confidence
/// high - both calls and all seven arguments are explicit.
pub unsafe fn wm_spindown_effects(actor: usize) {
    platform::call7(
        FUN_8008FBA0,
        crate::game::layouts::DActor::at(actor as usize).owner_player() as i32 as u32,
        (actor + 0x1570) as u32,
        WM_NAME_SPINDOWN as u32,
        0,
        (actor + 0xAC) as u32,
        0,
        0,
    );
    platform::call7(
        FUN_8008FBA0,
        crate::game::layouts::DActor::at(actor as usize).owner_player() as i32 as u32,
        (actor + 0x1698) as u32,
        WM_NAME_SPINDOWNLINE as u32,
        0,
        (actor + 0xAC) as u32,
        0,
        0,
    );
}

/// Plays the wall-slip effect with a side-dependent X offset.
///
/// Calls `0x80057F60(actor, 0xEB, 0)`. When the actor's `+0xE8` slot returns a
/// value below `3`, it computes `index = (facing ^ 1) + 2 * slot` (masked to a
/// byte), fetches the position from `0x800D5790(controller, 0xE)`, and shifts X
/// by `signed(+0x10C0) / 4096` toward the facing side. The effect name comes
/// from the six-entry table at `0x80324BC8`.
///
/// # Original
/// - Ghidra: `FUN_80128830` at `0x80128830` (328 bytes)
/// - Symbol: `dAcPy_c::setWallSlideEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80128830_FUN_80128830.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn one effect; always calls the `0xEB` sound/state helper.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live; the `0x80324BC8` table
/// must hold valid string pointers.
///
/// # Confidence
/// medium - the signed conversion is reconstructed from the paired-single
/// `0x4330000080000000` double constant; the table index is explicit.
pub unsafe fn wm_wallslip_effect(actor: usize) {
    platform::call3(FUN_80057F60, actor as u32, 0xEB, 0);
    if (vcall60_1(actor, 0xE8, 0xFFFF_FFFF) as u8) < 3 {
        let slot = vcall60_1(actor, 0xE8, 0xFFFF_FFFF);
        let index = ((crate::game::layouts::DActor::at(actor as usize).facing() ^ 1) as u32
            + (slot & 0xFF) * 2)
            & 0xFF;
        if index < 6 {
            let mut position = crate::platform::GuestLocal::at_frame(8, [0u8; 16]);
            platform::call3(
                FUN_800D5790,
                crate::game::layouts::DAcPy::at(actor as usize).model(),
                position.as_mut_ptr() as u32,
                0xE,
            );
            let delta = ((crate::game::layouts::DaPlBase::at(actor as usize).unk_10c0() as u32) as i32) as f32 / 4096.0;
            let x = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + delta
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - delta
            };
            write_f32(position.as_mut_ptr() as usize, x);
            let name = platform::read_u32(WM_WALLSLIP_TABLE + index as usize * 4) as usize;
            platform::call7(
                FUN_8008FBA0,
                DActor::at(actor).owner_player() as i32 as u32,
                (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_6F8) as u32,
                name as u32,
                0,
                position.as_ptr() as u32,
                0,
                0,
            );
        }
    }
}

/// Plays the wall-kick effect and snaps the actor into the wall side.
///
/// Sets/clears status bits `0x97` and `0xA7`, calls `0x80145E40(actor)`, flips
/// the facing byte, and stores a fresh `+0x444` angle. The effect position is
/// computed from the signed `+0x10C0 / 4096` offset and the side table at
/// `0x8042B840`; `0x80075FD0`/`0x80075CA0` probe the ground height before the
/// effect from `0x80324C58` is spawned. `0x8005E460(+0xEA4, 3)` and
/// `+0x2A88 = 0x23` finish the action.
///
/// # Original
/// - Ghidra: `FUN_80128B00` at `0x80128B00` (532 bytes)
/// - Symbol: `dAcPy_c::initializeState_WallJump()`
/// - Evidence: `work/ghidra/main-gb/export/80128b00_FUN_80128b00.c`
///
/// # Arguments
/// * `actor` - player performing the wall kick.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One facing flip, three state words, up to one gauge store, two probe calls,
/// and one effect spawn.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live; the `0x80324C58` table
/// must hold valid string pointers.
///
/// # Confidence
/// medium - the signed conversion and probe layout are explicit, but the
/// meaning of the `0x8042B840` side table is inferred.
pub unsafe fn wm_wallkick_effect(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x97);
    platform::call2(FUN_80056CB0, actor as u32, 0xA7);
    platform::call1(FUN_80145E40, actor as u32);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
    let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32) as u16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle) as i16);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(zero));
    if (vcall60_1(actor, 0xE8, 0xFFFF_FFFF) as u8) < 3 {
        let slot = vcall60_1(actor, 0xE8, 0xFFFF_FFFF);
        let side = crate::game::layouts::DActor::at(actor as usize).facing();
        let index = (side as u32 + (slot & 0xFF) * 2) & 0xFF;
        if index < 6 {
            let scale = ((crate::game::layouts::DaPlBase::at(actor as usize).unk_10c0() as u32) as i32) as f32 / 4096.0;
            let side_scale =
                read_f32(G_SIDE_TABLE_8042B840 + side as usize * 4);
            let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - scale * side_scale;
            let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
            let z = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();
            let mut probe = crate::platform::GuestLocal::new( [0u8; 12]);
            write_f32(
                probe.as_mut_ptr() as usize,
                x - read_f32(R2_58D0_EIGHT) * side_scale,
            );
            write_f32(probe.as_mut_ptr() as usize + 4, y);
            platform::write_u32(probe.as_mut_ptr() as usize + 8, z);
            let mut spawn = crate::platform::GuestLocal::new( [0u8; 12]);
            write_f32(spawn.as_mut_ptr() as usize, x);
            write_f32(spawn.as_mut_ptr() as usize + 4, y);
            platform::write_u32(spawn.as_mut_ptr() as usize + 8, z);
            let mut ground = crate::platform::GuestLocal::<f32>::new( 0f32);
            let hit = platform::call6(
                FUN_80075FD0,
                (actor + 0xAC) as u32,
                probe.as_ptr() as u32,
                0,
                crate::game::layouts::DActor::at(actor as usize).layer() as u32,
                crate::game::layouts::DaPlBase::at(actor as usize).unk_1035() as u32,
                0,
            );
            if hit == 0 {
                let mut height = y + read_f32(R2_58D0_EIGHT);
                let found = platform::call4(
                    FUN_80075CA0,
                    probe.as_ptr() as u32,
                    ((ground.as_mut_ptr() as *mut f32)) as u32,
                    crate::game::layouts::DActor::at(actor as usize).layer() as u32,
                    crate::game::layouts::DaPlBase::at(actor as usize).unk_1035() as u32,
                );
                if found != 0 && *ground < y + crate::game::layouts::DaPlBase::at(actor as usize).unk_1030() {
                    height = read_f32(R2_58D0_EIGHT) + *ground;
                }
                write_f32(spawn.as_mut_ptr() as usize + 4, height);
            }
            let name = platform::read_u32(WM_WALLKICK_TABLE + index as usize * 4) as usize;
            platform::call6(
                FUN_8008FB60,
                crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
                name as u32,
                0,
                spawn.as_ptr() as u32,
                0,
                0,
            );
        }
    }
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a88(0x23);
}

/// Plays the half-spin effect and tracks its lifetime.
///
/// Returns immediately when `0x8012DBE0(actor)` found no attached target. When
/// `force` is set, or `+0x2764` is already non-zero, the body grabs the current
/// transform from the controller, spawns `Wm_mr_halfspin` on `+0x264C` when
/// `force == 1`, and otherwise polls that sub-object's `+0xB0` slot until it
/// reports completion.
///
/// # Original
/// - Ghidra: `FUN_80129220` at `0x80129220` (272 bytes)
/// - Symbol: `dAcPy_c::setMissSpinJumpEffect(int)`
/// - Evidence: `work/ghidra/main-gb/export/80129220_FUN_80129220.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
/// * `force` - `1` starts a new half-spin; otherwise an existing one is polled.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn one effect, write `+0x2764`, and poll one virtual slot.
///
/// # Safety
/// `actor` and its `+0x2A64`/`+0x264C` objects must be live.
///
/// # Confidence
/// high - the recursion, both gates, and the virtual call are explicit.
pub unsafe fn wm_halfspin_effect(actor: usize, force: i32) {
    let attached = platform::call1(FUN_8012DBE0, actor as u32) as usize;
    if attached == 0 {
        if force != 0 || crate::game::layouts::DAcPy::at(actor as usize).unk_2764() != 0 {
            let mut transform = crate::platform::GuestLocal::new( [0u8; 20]);
            platform::call3(
                FUN_800D5790,
                crate::game::layouts::DAcPy::at(actor as usize).model(),
                transform.as_mut_ptr() as u32,
                1,
            );
            let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
            let index = DPyMdlBase::at(controller).unk_152() as usize;
            let value = platform::read_u32(G_80370DA8 + index * 4);
            let mut color = crate::platform::GuestLocal::new( [value, value, value]);
            if force == 1 {
                platform::call7(
                    FUN_8008FBF0,
                    crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
                    (actor + crate::game::layouts::DAcPy::OFFSET_UNK_264C) as u32,
                    WM_NAME_HALFSPIN as u32,
                    0,
                    transform.as_ptr() as u32,
                    0,
                    color.as_mut_ptr() as u32,
                );
                crate::game::layouts::DAcPy::at(actor as usize).set_unk_2764(1);
            } else if crate::game::layouts::DAcPy::at(actor as usize).unk_2764() != 0
                && vcall4(
                    actor + crate::game::layouts::DAcPy::OFFSET_UNK_264C,
                    0xB0,
                    transform.as_ptr() as u32,
                    0,
                    color.as_mut_ptr() as u32,
                ) == 0
            {
                crate::game::layouts::DAcPy::at(actor as usize).set_unk_2764(0);
            }
        }
    } else {
        wm_halfspin_effect(attached, force);
    }
}

/// Plays the water/swim effect chosen by the actor's `+0x111C` mode.
///
/// The body is gated on status bit 0 of `+0x10D4`. Position is
/// `(+0xAC, +0x1138, +0xB4)`; the second vector at `0x8008FBA0` is the rotation
/// triple whose middle halfword becomes `0x8000` when facing the other way.
/// Mode `5` uses `Wm_mr_waterswim` plus `Wm_en_cmnwater02`; other modes use the
/// `0x80324D1C` table, with `Wm_mr_p_snowslip` for mode `1` and
/// `Wm_mr_p_iceslip` for mode `3`.
///
/// # Original
/// - Ghidra: `FUN_8012BBA0` at `0x8012BBA0` (384 bytes)
/// - Symbol: `dAcPy_c::setPenguinSlideEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012bba0_FUN_8012bba0.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two effect spawns and one controller lookup.
///
/// # Safety
/// `actor` and its `+0xDE8` controller must be live; the effect tables must
/// hold valid string pointers.
///
/// # Confidence
/// high - the status gate, the mode chain, and all seven-argument calls are
/// explicit.
pub unsafe fn wm_water_effect(actor: usize) {
    if (crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1) == 0 {
        return;
    }
    let mut rotation = crate::platform::GuestLocal::new( [0u8; 6]);
    if crate::game::layouts::DActor::at(actor as usize).facing() == 1 {
        rotation[2..4].copy_from_slice(&0x8000u16.to_be_bytes());
    }
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    if crate::game::layouts::DaPlBase::at(actor as usize).state() == 5 {
        position[0..4].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits().to_be_bytes());
        position[4..8].copy_from_slice(&crate::game::layouts::DaPlBase::at(actor as usize).unk_1138().to_bits().to_be_bytes());
        position[8..12].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits().to_be_bytes());
        platform::call7(
            FUN_8008FBA0,
            crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
            (actor + 0x1A28) as u32,
            WM_NAME_WATERSWIM as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        platform::call7(
            FUN_8008FBA0,
            crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
            (actor + crate::game::layouts::DAcPy::OFFSET_UNK_1B50) as u32,
            WM_NAME_EN_CMNWATER02 as u32,
            0,
            position.as_ptr() as u32,
            rotation.as_ptr() as u32,
            0,
        );
    } else {
        let controller = platform::read_u32(crate::game::layouts::DaPlBase::at(actor as usize).model_mng() as usize + 4);
        platform::call3(
            FUN_800D5790,
            controller,
            position.as_mut_ptr() as u32,
            1,
        );
        let mode = crate::game::layouts::DaPlBase::at(actor as usize).state() as usize;
        let name = platform::read_u32(WM_PENGUIN_TABLE + mode * 4) as usize;
        platform::call7(
            FUN_8008FBA0,
            crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
            (actor + 0x1A28) as u32,
            name as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        if crate::game::layouts::DaPlBase::at(actor as usize).state() == 1 {
            platform::call7(
                FUN_8008FBA0,
                crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
                (actor + crate::game::layouts::DAcPy::OFFSET_UNK_1B50) as u32,
                WM_NAME_P_SNOWSLIP as u32,
                0,
                position.as_ptr() as u32,
                rotation.as_ptr() as u32,
                0,
            );
        } else if crate::game::layouts::DaPlBase::at(actor as usize).state() == 3 {
            platform::call7(
                FUN_8008FBA0,
                crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
                (actor + crate::game::layouts::DAcPy::OFFSET_UNK_1B50) as u32,
                WM_NAME_P_ICESLIP as u32,
                0,
                position.as_ptr() as u32,
                rotation.as_ptr() as u32,
                0,
            );
        }
    }
}

/// Plays the landing/wall-kick splash effect.
///
/// When bit `0x40000` of `+0x10DC` is clear, the body selects scale `1.0`,
/// `0.8`, or `0.6` from the actor's `+0x1090` mode and submits it through
/// `0x800D2CF0`, followed by `0x80078410` and cue `0x149` or `0x165`. When the
/// bit is set it posts cue `0x145` and spawns `Wm_mr_wfloatsplash` above
/// `+0x114C`.
///
/// # Original
/// - Ghidra: `FUN_8012FCF0` at `0x8012FCF0` (352 bytes)
/// - Symbol: `dAcPy_c::setWaterOutEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012fcf0_FUN_8012fcf0.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two sound calls, one channel write, and possibly one effect spawn.
///
/// # Safety
/// `actor` must be live; the SDA channel/scale words must be initialised.
///
/// # Confidence
/// high - both branches and all constants are explicit in the evidence.
pub unsafe fn wm_land_effect(actor: usize) {
    if (crate::game::layouts::DaPlBase::at(actor as usize).unk_10dc() & 0x40000) == 0 {
        let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
        let y = f32::from_bits(DaPlBase::at(actor).unk_113c());
        let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
        position[0..4].copy_from_slice(&x.to_bits().to_be_bytes());
        position[4..8].copy_from_slice(&y.to_bits().to_be_bytes());
        position[8..12].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits().to_be_bytes());
        if crate::game::layouts::DaPlBase::at(actor as usize).unk_1140() == 3 {
            let mut scale = read_f32(R2_58FC_ONE);
            let channel = if crate::game::layouts::DaPlBase::at(actor as usize).powerup() == 3 {
                1
            } else {
                if crate::game::layouts::DaPlBase::at(actor as usize).powerup() == 0 {
                    scale = read_f32(R2_58A8_0_8);
                }
                0
            };
            call_f64_u32_u32_u32_u32(
                FUN_800D2CF0,
                scale as f64,
                platform::read_u32(SDA_5690_WORD),
                channel,
                position.as_ptr() as u32,
                crate::game::layouts::DActor::at(actor as usize).layer() as u32,
            );
            call_f64_f64_u32_u32(
                FUN_80078410,
                x as f64,
                y as f64,
                platform::read_u32(SDA_58B0_WORD),
                3,
            );
            platform::call3(FUN_80057E70, actor as u32, 0x149, 0);
        } else {
            let mut scale = read_f32(R2_58FC_ONE);
            if crate::game::layouts::DaPlBase::at(actor as usize).powerup() == 3 {
                scale = read_f32(R2_5838_0_6);
            } else if crate::game::layouts::DaPlBase::at(actor as usize).powerup() == 0 {
                scale = read_f32(R2_58A8_0_8);
            }
            call_f64_u32_u32_u32_u32(
                FUN_800D2CF0,
                scale as f64,
                platform::read_u32(SDA_5690_WORD),
                4,
                position.as_ptr() as u32,
                crate::game::layouts::DActor::at(actor as usize).layer() as u32,
            );
            platform::call3(FUN_80057E70, actor as u32, 0x165, 0);
            call_f64_f64_u32_u32(
                FUN_80078410,
                x as f64,
                y as f64,
                platform::read_u32(SDA_58B0_WORD),
                2,
            );
        }
    } else {
        platform::call3(FUN_80057E70, actor as u32, 0x145, 0);
        let angle = -(crate::game::layouts::DaPlBase::at(actor as usize).unk_1158() as i16);
        let mut rotation = crate::platform::GuestLocal::new( [0u8; 6]);
        rotation[2..4].copy_from_slice(&angle.to_be_bytes());
        platform::call6(
            FUN_8008FB60,
            crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
            WM_NAME_WFLOATSPLASH as u32,
            0,
            (actor + 0x114C) as u32,
            rotation.as_ptr() as u32,
            0,
        );
    }
}

/// Plays the two swimming-paddle effects.
///
/// Fetches the paddle positions for modes `0xB` and `0xE` from the controller
/// and submits `Wm_mr_swimpaddle` on `+0x2074` and `+0x219C`.
///
/// # Original
/// - Ghidra: `FUN_8012FE50` at `0x8012FE50` (156 bytes)
/// - Symbol: `dAcPy_c::setPaddleSwimEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012fe50_FUN_8012fe50.c`
///
/// # Arguments
/// * `actor` - player playing the effects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two controller reads and two effect spawns.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// high - both mode values and both calls are explicit.
pub unsafe fn wm_swimpaddle_effects(actor: usize) {
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u8; 16]);
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        0xB,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_2074) as u32,
        WM_NAME_SWIMPADDLE as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        0xE,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_219C) as u32,
        WM_NAME_SWIMPADDLE as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Plays the water-swim effect once the actor is within four units of the
/// water surface.
///
/// `0x800552D0(actor)` returns the surface height. When
/// `+0x1138 - 4.0 <= surface`, the body builds the position
/// `(+0xAC, +0x1138, +0xB4)`, obtains the `0x802F4E58` colour triple from the
/// actor's `+0xE8` slot, and submits `Wm_mr_waterswim` plus
/// `Wm_en_cmnwater02`.
///
/// # Original
/// - Ghidra: `FUN_8012FF40` at `0x8012FF40` (252 bytes)
/// - Symbol: `dAcPy_c::setWaterSurfaceSwimEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012ff40_FUN_8012ff40.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May make one virtual call and spawn two effects.
///
/// # Safety
/// `actor` must be live and the `0x802F4E58` table must be readable.
///
/// # Confidence
/// high - the distance test and all call arguments are explicit.
pub unsafe fn wm_waterswim_effect(actor: usize) {
    let surface = call_u32_f64(FUN_800552D0, actor as u32);
    if ((crate::game::layouts::DaPlBase::at(actor as usize).unk_1138() - read_f32(R2_5914_FOUR)) as f64) > surface {
        return;
    }
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    position[0..4].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits().to_be_bytes());
    position[4..8].copy_from_slice(&crate::game::layouts::DaPlBase::at(actor as usize).unk_1138().to_bits().to_be_bytes());
    position[8..12].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits().to_be_bytes());
    let mut rotation = crate::platform::GuestLocal::new( [0u8; 6]);
    if crate::game::layouts::DActor::at(actor as usize).facing() == 1 {
        rotation[2..4].copy_from_slice(&0x8000u16.to_be_bytes());
    }
    let slot = vcall60_1(actor, 0xE8, 0xFFFF_FFFF);
    let color = platform::read_u32(G_TABLE_802F4E58 + (slot & 0xFF) as usize * 4);
    let color = crate::platform::GuestLocal::new( [color, color, color]);
    platform::call7(
        FUN_8008FBA0,
        crate::game::layouts::DActor::at(actor as usize).owner_player() as i32 as u32,
        (actor + 0x22C4) as u32,
        WM_NAME_WATERSWIM as u32,
        0,
        position.as_ptr() as u32,
        0,
        color.as_ptr() as u32,
    );
    platform::call7(
        FUN_8008FBA0,
        crate::game::layouts::DActor::at(actor as usize).owner_player() as i32 as u32,
        (actor + 0x23EC) as u32,
        WM_NAME_EN_CMNWATER02 as u32,
        0,
        position.as_ptr() as u32,
        rotation.as_ptr() as u32,
        color.as_ptr() as u32,
    );
}

/// Plays the two flutter-kick effects.
///
/// Fetches the kick positions for modes `4` and `7` from the controller and
/// submits `Wm_mr_flutterkick` on `+0x2074` and `+0x219C`.
///
/// # Original
/// - Ghidra: `FUN_80130040` at `0x80130040` (156 bytes)
/// - Symbol: `dAcPy_c::setFlutterKickEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80130040_FUN_80130040.c`
///
/// # Arguments
/// * `actor` - player playing the effects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two controller reads and two effect spawns.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// high - both mode values and both calls are explicit.
pub unsafe fn wm_flutterkick_effects(actor: usize) {
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u8; 16]);
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        4,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_2074) as u32,
        WM_NAME_FLUTTERKICK as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        7,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_219C) as u32,
        WM_NAME_FLUTTERKICK as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Plays the `Wm_mr_sealandsmk_ss` effect selected by the actor's `+0xE8` slot.
///
/// # Original
/// - Ghidra: `FUN_80130A00` at `0x80130A00` (104 bytes)
/// - Symbol: `dAcPy_c::setSeaLandSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80130a00_FUN_80130a00.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and one effect spawn at `+0xAC`.
///
/// # Safety
/// `actor` and the `0x80324E50` table must be readable.
///
/// # Confidence
/// high - the table index and all six call arguments are explicit.
pub unsafe fn wm_sealand_smoke_effect(actor: usize) {
    let slot = vcall60_1(actor, 0xE8, 0xFFFF_FFFF);
    let name =
        platform::read_u32(WM_SEALANDSMK_TABLE + (slot & 0xFF) as usize * 4) as usize;
    platform::call6(
        FUN_8008FC40,
        // 0x80130A40: `extsb r3,r3`.
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
        name as u32,
        0,
        (actor + 0xAC) as u32,
        0,
        0,
    );
}

/// Plays the first move-cliff effect pair (modes `4` and `7`).
///
/// Does nothing while `+0x2048 == 1`. Otherwise it submits `Wm_mr_movecliff`
/// twice on `+0x1DF8` at the positions from controller modes `4` and `7`.
///
/// # Original
/// - Ghidra: `FUN_80134C80` at `0x80134C80` (168 bytes)
/// - Symbol: `dAcPy_c::setKaniWalkEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80134c80_FUN_80134c80.c`
///
/// # Arguments
/// * `actor` - player playing the effects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two controller reads and two effect spawns when enabled.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// high - the guard and both calls are explicit.
pub unsafe fn wm_movecliff_effect_a(actor: usize) {
    if crate::game::layouts::DAcPy::at(actor as usize).unk_2048() == 1 {
        return;
    }
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u8; 16]);
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        4,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_1DF8) as u32,
        WM_NAME_MOVECLIFF as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        7,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_1DF8) as u32,
        WM_NAME_MOVECLIFF as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Plays the second move-cliff effect pair (modes `0xB` and `0xE`).
///
/// Same guard and target as [`wm_movecliff_effect_a`], with controller modes
/// `0xB` and `0xE`.
///
/// # Original
/// - Ghidra: `FUN_80134D30` at `0x80134D30` (168 bytes)
/// - Symbol: `dAcPy_c::setKaniHangEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80134d30_FUN_80134d30.c`
///
/// # Arguments
/// * `actor` - player playing the effects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two controller reads and two effect spawns when enabled.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// high - the guard and both calls are explicit.
pub unsafe fn wm_movecliff_effect_b(actor: usize) {
    if crate::game::layouts::DAcPy::at(actor as usize).unk_2048() == 1 {
        return;
    }
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u8; 16]);
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        0xB,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_1DF8) as u32,
        WM_NAME_MOVECLIFF as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        0xE,
    );
    platform::call7(
        FUN_8008FBA0,
        DActor::at(actor).owner_player() as i32 as u32,
        (actor + crate::game::layouts::DAcPy::OFFSET_UNK_1DF8) as u32,
        WM_NAME_MOVECLIFF as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Plays the spin-smoke effect when the ground is close enough.
///
/// Builds `(+0xAC, +0xB0 + 10.0, +0xB4)`, optionally replaces Z with `2000.0`,
/// probes the ground with `0x800757B0`, and spawns `Wm_mr_spinsmoke` on
/// `+0x17D4` when the probe succeeds and the actor is below the returned
/// surface plus `64.0`.
///
/// # Original
/// - Ghidra: `FUN_8013D060` at `0x8013D060` (216 bytes)
/// - Symbol: `dAcPy_c::setPropelSpinSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8013d060_FUN_8013d060.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One probe call and possibly one effect spawn.
///
/// # Safety
/// `actor` must be live and the probe must accept the stack vector.
///
/// # Confidence
/// medium - `0x800757B0` is declared `void` by Ghidra but its result is used as
/// a boolean here; the Rust keeps the `r3` return.
pub unsafe fn wm_spinsmoke_effect(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    position[0..4].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits().to_be_bytes());
    let height = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(R2_5900_TEN);
    position[4..8].copy_from_slice(&height.to_bits().to_be_bytes());
    position[8..12].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits().to_be_bytes());
    if call0_u32(FUN_800CD2C0) != 0
        && crate::game::layouts::DActor::at(actor as usize).layer() == 0
        && crate::game::layouts::DaPlBase::at(actor as usize).unk_1035() == 1
    {
        position[8..12].copy_from_slice(&platform::read_u32(R2_5728_2000).to_be_bytes());
    }
    let mut surface = crate::platform::GuestLocal::<f32>::new( 0f32);
    let hit = platform::call5(
        FUN_800757B0,
        position.as_ptr() as u32,
        ((surface.as_mut_ptr() as *mut f32)) as u32,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    if hit != 0 && crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < read_f32(R2_5764_64) + *surface {
        write_f32(position.as_mut_ptr() as usize + 4, *surface);
        platform::call7(
            FUN_8008FBA0,
            crate::game::layouts::DActor::at(actor as usize).owner_player() as i32 as u32,
            (actor + 0x17D4) as u32,
            WM_NAME_SPINSMOKE as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Plays the spin-depart effect while status bit 0 of `+0x10D4` is set.
///
/// The position is `(+0xAC, +0xB0, +0xB4)`; Z becomes `2000.0` when the actor
/// is in the spin state (`+0x38F == 0`, `+0x1035 == 1`, and `0x800CD2C0`
/// non-zero). `Wm_mr_spindepart` is submitted at `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_8013D140` at `0x8013D140` (156 bytes)
/// - Symbol: `dAcPy_c::setStartPropelJumpEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8013d140_FUN_8013d140.c`
///
/// # Arguments
/// * `actor` - player playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect spawn when the status bit is set.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate, state tests, and call are explicit.
pub unsafe fn wm_spindepart_effect(actor: usize) {
    if (crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1) == 0 {
        return;
    }
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    position[0..4].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits().to_be_bytes());
    position[4..8].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits().to_be_bytes());
    position[8..12].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits().to_be_bytes());
    if call0_u32(FUN_800CD2C0) != 0
        && crate::game::layouts::DActor::at(actor as usize).layer() == 0
        && crate::game::layouts::DaPlBase::at(actor as usize).unk_1035() == 1
    {
        position[8..12].copy_from_slice(&platform::read_u32(R2_5728_2000).to_be_bytes());
    }
    platform::call6(
        FUN_8008FB60,
        crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
        WM_NAME_SPINDEPART as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Advances the spin-jump effect state machine.
///
/// Decrements `+0x1A14` when non-zero. For states `1..=3` at `+0x1A10`, checks
/// status bit `0x29`; state `1` spawns `Wm_mr_spinjump_re` on `+0x18FC` and
/// moves to state `2` or `3` depending on the attached-target test. State `3`
/// without a target calls `0x8013D3B0` and returns `0`; otherwise the sub-object
/// slot `+0xB0` is polled. Any unfinished path moves to state `4` with a
/// `0x14`-frame timer, and state `4` with a zero timer returns to state `0`.
///
/// # Original
/// - Ghidra: `FUN_8013D230` at `0x8013D230` (384 bytes)
/// - Symbol: `dAcPy_c::calcPropelFallSpinEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8013d230_FUN_8013d230.c`
///
/// # Arguments
/// * `actor` - player running the spin-jump action.
///
/// # Returns
/// `1` while the spin-jump is active, otherwise `0`.
///
/// # Side effects
/// Writes `+0x1A10`/`+0x1A14`, may spawn one effect, and polls one virtual slot.
///
/// # Safety
/// `actor` and its `+0x18FC` sub-object must be live.
///
/// # Confidence
/// high - every state, timer, call, and return is explicit.
pub unsafe fn wm_spinjump_effect(actor: usize) -> u32 {
    if crate::game::layouts::DAcPy::at(actor as usize).unk_1a14() != 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a14(crate::game::layouts::DAcPy::at(actor as usize).unk_1a14().wrapping_sub(1));
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_1a10().wrapping_sub(1) < 3 {
        if platform::call2(FUN_80056CF0, actor as u32, 0x29) != 0 {
            let attached = platform::call1(FUN_8012DBE0, actor as u32) as usize;
            let mut transform = crate::platform::GuestLocal::new( [0u8; 16]);
            if attached == 0 {
                platform::call3(
                    FUN_800D5790,
                    crate::game::layouts::DAcPy::at(actor as usize).model(),
                    transform.as_mut_ptr() as u32,
                    1,
                );
            } else {
                // observed: `r3` still holds the `0x8012DBE0` result here, so the
                // controller comes from the attached target, not from `actor`.
                let controller = platform::call1(FUN_80056E30, attached as u32);
                platform::call3(
                    FUN_800D5790,
                    controller,
                    transform.as_mut_ptr() as u32,
                    1,
                );
            }
            if crate::game::layouts::DAcPy::at(actor as usize).unk_1a10() == 1 {
                platform::call7(
                    FUN_8008FBF0,
                    crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
                    (actor + crate::game::layouts::DAcPy::OFFSET_UNK_18FC) as u32,
                    WM_NAME_SPINJUMP as u32,
                    0,
                    transform.as_ptr() as u32,
                    0,
                    0,
                );
                let next = if attached == 0 { 2 } else { 3 };
                crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a10(next);
                return 1;
            }
            if crate::game::layouts::DAcPy::at(actor as usize).unk_1a10() == 3 && attached == 0 {
                platform::call1(FUN_8013D3B0, actor as u32);
                return 0;
            }
            if vcall4(
                actor + crate::game::layouts::DAcPy::OFFSET_UNK_18FC,
                0xB0,
                transform.as_ptr() as u32,
                0,
                0,
            ) != 0
            {
                return 1;
            }
        }
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a10(4);
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a14(0x14);
    } else if crate::game::layouts::DAcPy::at(actor as usize).unk_1a10() == 4
        && crate::game::layouts::DAcPy::at(actor as usize).unk_1a14() == 0
    {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a10(0);
    }
    0
}

/// Runs the magma-wave transition and the atiti-smoke tail.
///
/// The body first calls `0x8013D7E0(actor)`. When `+0x1149 == 7` it chooses
/// between `Wm_en_cmnmagmawave` and `Wm_mr_magmawave` using the global player's
/// `(0x120C, 0x120D, 0x120E)` bytes, then calls `0x80078410`. It follows with
/// `0x8013D400`, the actor's `+0x428` slot with `3000.0`, cues `0x147` and
/// `0x13B`, a sound call, and `0x8013D8F0`.
///
/// # Original
/// - Ghidra: `FUN_8013E000` at `0x8013E000` (352 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoFireDown()`
/// - Evidence: `work/ghidra/main-gb/export/8013e000_FUN_8013e000.c`
///
/// # Arguments
/// * `actor` - player running the magma action.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One optional effect, two position calls, two cues, one sound dispatch, and
/// the state updates performed by `0x8013D7E0`/`0x8013D400`/`0x8013D8F0`.
///
/// # Safety
/// `actor` and the SDA player/sound/scene pointers must be live.
///
/// # Confidence
/// high - the mode tests and every call are explicit; only the effect names'
/// gameplay meaning is inferred.
pub unsafe fn wm_magmawave_transition(actor: usize) {
    let stage = platform::read_u32(SDA_54B8_OBJECT) as usize;
    platform::call1(FUN_8013D7E0, actor as u32);
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1149() == 7 {
        let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
        position[0..4].copy_from_slice(&crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits().to_be_bytes());
        position[4..8].copy_from_slice(&crate::game::layouts::DaPlBase::at(actor as usize).unk_1138().to_bits().to_be_bytes());
        position[8..12].copy_from_slice(&platform::read_u32(R2_570C_6500).to_be_bytes());
        if stage != 0 {
            let special = (crate::game::layouts::DScStage::at(stage).unk_120c() == 7
                && crate::game::layouts::DScStage::at(stage).unk_120d() == 2)
                || (crate::game::layouts::DScStage::at(stage).unk_120c() == 7
                    && crate::game::layouts::DScStage::at(stage).unk_120d() == 0x17
                    && crate::game::layouts::DScStage::at(stage).unk_120e() == 3);
            let name = if special {
                WM_NAME_EN_CMNMAGMAWAVE_A
            } else {
                WM_NAME_MR_MAGMAWAVE
            };
            platform::call6(
                FUN_8008FB60,
                crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
                name as u32,
                0,
                position.as_ptr() as u32,
                0,
                0,
            );
        }
        call_f64_f64_u32_u32(
            FUN_80078410,
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64,
            crate::game::layouts::DaPlBase::at(actor as usize).unk_1138() as f64,
            platform::read_u32(SDA_58B0_WORD),
            0xD,
        );
    }
    platform::call1(FUN_8013D400, actor as u32);
    vcall60_f64(actor, 0x428, read_f32(R2_5708_3000) as f64);
    platform::call3(FUN_80057E70, actor as u32, 0x147, 0);
    platform::call3(FUN_80057E70, actor as u32, 0x13B, 0);
    platform::call5(
        FUN_800D8BB0,
        platform::read_u32(SDA_5678_WORD),
        crate::game::layouts::DActor::at(actor as usize).owner_player() as i8 as i32 as u32,
        4,
        0,
        0,
    );
    platform::call1(FUN_8013D8F0, actor as u32);
}

/// Runs the atiti-smoke action and its three sub-states.
///
/// State `0` initialises the effect, sets `+0x145C = 0x50`, calls the actor's
/// `+0x434`/`+0x428`/controller slots, and seeds the transform fields. State `1`
/// advances `0x8013D600` and moves to state `2` once the height/floor test
/// succeeds. State `2` keeps calling `0x8013D600`. While `+0x1458` is non-zero,
/// `Wm_mr_atitismoke` is spawned at `+0x6F8`; `0x80055810` closes the update.
///
/// # Original
/// - Ghidra: `FUN_8013E170` at `0x8013E170` (528 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoFireDown()`
/// - Evidence: `work/ghidra/main-gb/export/8013e170_FUN_8013e170.c`
///
/// # Arguments
/// * `actor` - player running the atiti action.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State writes, several virtual calls, an optional effect, and the sound/state
/// updates performed by the callees.
///
/// # Safety
/// `actor`, its `+0x2A64` controller, and the scene pointer at
/// `r13-0x5880` must be live.
///
/// # Confidence
/// high - the three states and all call arguments are explicit; the BSS spin
/// angles are read at runtime.
pub unsafe fn wm_atitismoke_effect(actor: usize) {
    let state = crate::game::layouts::DaPlBase::at(actor as usize).unk_1458();
    if state == 0 {
        if crate::game::layouts::DaPlBase::at(actor as usize).unk_145c() == 0 {
            platform::call1(
                FUN_800607D0,
                crate::game::layouts::DActor::at(actor as usize).owner_player() as i32 as u32,
            );
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(0x50);
            vcall60_2(actor, 0x434, 0x2D, 0);
            platform::call3(FUN_80057E70, actor as u32, 0x13D, 0);
            vcall60_f64(actor, 0x428, read_f32(R2_5724_5000) as f64);
            vcall_f64_f64_f64_u32(
                crate::game::layouts::DAcPy::at(actor as usize).model() as usize,
                0x5C,
                read_f32(G_80371198) as f64,
                read_f32(G_8037119C) as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x51,
            );
            let zero = platform::read_u32(R2_5928_ZERO);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_5720_3_25)));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(R2_571C_NEG0_125)));
            let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32) as u16;
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle) as i16);
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(1);
            platform::call1(FUN_8013D9F0, actor as u32);
        }
    } else if state == 1 {
        platform::call1(FUN_8013D600, actor as u32);
        if crate::game::layouts::DAcPy::at(actor as usize).unk_1554() == 0 {
            let scene = platform::read_u32(SDA_5880_PTR) as usize;
            let floor = DBgParameter::at(scene).y() - DBgParameter::at(scene).height();
            let height = crate::game::layouts::DBaseActor::at(actor as usize).pos().y()
                + crate::game::layouts::DActor::at(actor as usize).visible_offset().y()
                + crate::game::layouts::DActor::at(actor as usize).visible_size().y();
            if height < floor - read_f32(R2_57AC_24) {
                platform::call1(FUN_8013D670, actor as u32);
                crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(2);
            }
        } else if crate::game::layouts::DaPlBase::at(actor as usize).unk_145c() == 0 {
            platform::call1(FUN_8013D670, actor as u32);
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(2);
        }
    } else if state == 2 {
        platform::call1(FUN_8013D600, actor as u32);
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1458() != 0 {
        let mut rotation = platform::read_u32(R2_58FC_ONE);
        if crate::game::layouts::DaPlBase::at(actor as usize).powerup() == 3 {
            rotation = platform::read_u32(R2_5838_0_6);
        }
        let color = crate::platform::GuestLocal::new( [rotation, rotation, rotation]);
        platform::call7(
            FUN_8008FBA0,
            crate::game::layouts::DActor::at(actor as usize).owner_player() as i32 as u32,
            (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_6F8) as u32,
            WM_NAME_ATITISMOKE as u32,
            0,
            (actor + 0xAC) as u32,
            0,
            color.as_ptr() as u32,
        );
    }
    platform::call1(FUN_80055810, actor as u32);
}

/// Tests whether the player may start the spin action.
///
/// Reads the controller mode word at `controller+0x154`. Mode `0x75` always
/// refuses, and mode `0xB` refuses while the ground probe at
/// `0x80169020(controller+0x28)` fails. Every other mode is allowed.
///
/// # Original
/// - Ghidra: `FUN_801298B0` at `0x801298B0` (88 bytes)
/// - Symbol: `dAcPy_c::isMissSpinEnableAnm()`
/// - Evidence: `work/ghidra/main-gb/export/801298b0_FUN_801298b0.c`
///
/// # Arguments
/// * `actor` - player; its controller pointer is at `+0x2A64`.
///
/// # Returns
/// `1` when the spin action may start, otherwise `0`.
///
/// # Side effects
/// Reads the controller object and calls the ground probe `0x80169020`.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// high - every branch and call argument is explicit.
pub unsafe fn wm_action_allowed(actor: usize) -> u32 {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let mode = DPyMdlBase::at(controller).unk_154();
    if mode == 0x75 {
        return 0;
    }
    if mode == 0xB && platform::call1(FUN_80169020, (controller + 0x28) as u32) == 0 {
        return 0;
    }
    1
}

/// Returns the signed spin timer after the action gate.
///
/// When [`wm_action_allowed`] refuses, the result is `0`; otherwise the signed
/// halfword at `+0x2534` is returned sign-extended.
///
/// # Original
/// - Ghidra: `FUN_80129910` at `0x80129910` (64 bytes)
/// - Symbol: `dAcPy_c::getMissSpinAngle()`
/// - Evidence: `work/ghidra/main-gb/export/80129910_FUN_80129910.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// The timer value, or `0` when the action is not allowed.
///
/// # Side effects
/// Only the gate call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_801298b0()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly.
pub unsafe fn wm_spin_timer_value(actor: usize) -> i32 {
    if wm_action_allowed(actor) == 0 {
        return 0;
    }
    crate::game::layouts::DAcPy::at(actor as usize).unk_2534() as i16 as i32
}

/// Starts the short spin in the air after a shake: sets the timer at `+0x2534` to
/// `0x1400`.
///
/// Seeds the 16-bit timer at `+0x2534` with `0x1400`, requests animation/state
/// `0x110`, and, only when [`wm_action_allowed`] accepts, calls the half-spin
/// helper `0x80129220(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80129950` at `0x80129950` (88 bytes)
/// - Symbol: `dAcPy_c::setMissSpin()`
/// - Evidence: `work/ghidra/main-gb/export/80129950_FUN_80129950.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer, requests state `0x110`, and may start the half-spin
/// effect through [`wm_halfspin_effect`].
///
/// # Safety
/// `actor` must be live; the half-spin path dereferences `+0x264C`.
///
/// # Confidence
/// high - the timer seed, state id and conditional call are explicit.
pub unsafe fn wm_spin_timer_start(actor: usize) {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2534(0x1400);
    platform::call3(FUN_80057E70, actor as u32, 0x110, 1);
    if platform::call1(0x8012_98B0, actor as u32) != 0 {
        platform::call2(0x8012_9220, actor as u32, 1);
    }
}

/// One frame of the air spin: adds `0x1400` to the timer at `+0x2534`.
///
/// A zero timer returns immediately. The new value is stored back with 16-bit
/// wrapping. When the old value was negative and the new one is not, the timer
/// is clamped to `0` and no status bit is cancelled; every other non-zero step
/// cancels status bit `0x2D`.
///
/// # Original
/// - Ghidra: `FUN_801299C0` at `0x801299C0` (52 bytes)
/// - Symbol: `dAcPy_c::updateMissSpin()`
/// - Evidence: `work/ghidra/main-gb/export/801299c0_FUN_801299c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2534` and may cancel status bit `0x2D`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the wrapping add, sign test and bit cancel are explicit.
pub unsafe fn wm_spin_timer_advance(actor: usize) {
    let old = crate::game::layouts::DAcPy::at(actor as usize).unk_2534() as i16;
    if old == 0 {
        return;
    }
    let new = old.wrapping_add(0x1400);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2534(new as u16);
    if old < 0 && new >= 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_2534(0);
        return;
    }
    platform::call2(FUN_80056C70, actor as u32, 0x2D);
}

/// Cancels the eleven landing/slide status bits and clears `+0x100`.
///
/// The cancelled bits are `0xA`, `0x48`, `0x9B`, `0x9C`, `0x9D`, `0x9E`,
/// `0x9F`, `0x88`, `0x8F`, `0xD` and `0xA2`. The halfword at `+0x100` is
/// zeroed first.
///
/// # Original
/// - Ghidra: `FUN_8012A0C0` at `0x8012A0C0` (176 bytes)
/// - Symbol: `dAcPy_c::finalizeState_KaniJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a0c0_FUN_8012a0c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One halfword store and eleven status-word updates through `0x80056CB0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the store and every bit id are explicit.
pub unsafe fn wm_clear_action_bits(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    platform::call2(FUN_80056CB0, actor as u32, 0x0A);
    platform::call2(FUN_80056CB0, actor as u32, 0x48);
    platform::call2(FUN_80056CB0, actor as u32, 0x9B);
    platform::call2(FUN_80056CB0, actor as u32, 0x9C);
    platform::call2(FUN_80056CB0, actor as u32, 0x9D);
    platform::call2(FUN_80056CB0, actor as u32, 0x9E);
    platform::call2(FUN_80056CB0, actor as u32, 0x9F);
    platform::call2(FUN_80056CB0, actor as u32, 0x88);
    platform::call2(FUN_80056CB0, actor as u32, 0x8F);
    platform::call2(FUN_80056CB0, actor as u32, 0xD);
    platform::call2(FUN_80056CB0, actor as u32, 0xA2);
}

/// Clamps the horizontal slide speed and cancels the slide status bits.
///
/// The limit is the float at `+0x8` of the object returned by `0x80057650`;
/// `+0x10C` is clamped into `[-limit, limit]` with the two comparisons in the
/// original order. Then six status bits (`0x7F`, `0x11`, `0xBD`, `0x88`,
/// `0x8E`, `0x7A`) are cancelled, the `+0xEA4` sub-object receives events `1`
/// and `4`, and `+0x100` is zeroed.
///
/// # Original
/// - Ghidra: `FUN_8012A370` at `0x8012A370` (188 bytes)
/// - Symbol: `dAcPy_c::finalizeState_CannonJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a370_FUN_8012a370.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clamp `+0x10C`, cancels six status bits, and sends two sub-object
/// events.
///
/// # Safety
/// `actor` and the object returned by `0x80057650(actor)` must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_80057650()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly.
pub unsafe fn wm_clamp_slide_speed(actor: usize) {
    let source = platform::call1(FUN_80057650, actor as u32) as usize;
    let limit = DAcPyCSource::at(source).unk_8();
    if limit < crate::game::layouts::DBaseActor::at(actor as usize).forward_speed() {
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(limit);
    }
    if crate::game::layouts::DBaseActor::at(actor as usize).forward_speed() < -limit {
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(-limit);
    }
    platform::call2(FUN_80056CB0, actor as u32, 0x7F);
    platform::call2(FUN_80056CB0, actor as u32, 0x11);
    platform::call2(FUN_80056CB0, actor as u32, 0xBD);
    platform::call2(FUN_80056CB0, actor as u32, 0x88);
    platform::call2(FUN_80056CB0, actor as u32, 0x8E);
    platform::call2(FUN_80056CB0, actor as u32, 0x7A);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
}

/// Cancels the two idle status bits and sends event `3` to `+0xEA4`.
///
/// Bits `0x7F` and `0x7A` are cancelled before the sub-object event.
///
/// # Original
/// - Ghidra: `FUN_8012A8D0` at `0x8012A8D0` (72 bytes)
/// - Symbol: `dAcPy_c::finalizeState_BlockJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a8d0_FUN_8012a8d0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two status-word updates and one sub-object event.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the bit ids and event id are explicit.
pub unsafe fn wm_clear_idle_bits(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x7F);
    platform::call2(FUN_80056CB0, actor as u32, 0x7A);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
}

/// Cancels status bits `0x9F`/`0xA2` and stops the `+0x494` sub-object.
///
/// After the two cancels, `0x8004D210(actor)` runs the sub-object's `+0x14`
/// slot only when `+0x5AC` is `1`, then clears that byte.
///
/// # Original
/// - Ghidra: `FUN_8012D0C0` at `0x8012D0C0` (68 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Turn()`
/// - Evidence: `work/ghidra/main-gb/export/8012d0c0_FUN_8012d0c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two status-word updates and the sub-object stop path.
///
/// # Safety
/// `actor` must be live; `+0x494` must be a live object when `+0x5AC` is set.
///
/// # Confidence
/// high - the two ids and the wrapper call are explicit.
pub unsafe fn wm_clear_sound_bits(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x9F);
    platform::call2(FUN_80056CB0, actor as u32, 0xA2);
    platform::call1(FUN_8004D210, actor as u32);
}

/// Brake and turn smoke: takes the position of a joint of the player model and
/// starts both effects.
///
/// `0x800D5790(controller, buffer, 7)` fills a 20-byte transform from the
/// controller object, `0x8004CFD0(actor, buffer)` submits it as the actor's
/// effect transform, and `0x8004D040(actor)` closes the update.
///
/// # Original
/// - Ghidra: `FUN_8012D200` at `0x8012D200` (76 bytes)
/// - Symbol: `dAcPy_c::setTurnSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012d200_FUN_8012d200.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the stack transform and runs the two submit/update helpers.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// medium - `0x800D5790` is declared with two parameters but three are passed
/// at this site; the Rust keeps the call as printed.
pub unsafe fn wm_copy_controller_transform(actor: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u8; 20]);
    let transform_ptr = transform.as_mut_ptr() as u32;
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        transform_ptr,
        7,
    );
    platform::call2(FUN_8004CFD0, actor as u32, transform_ptr);
    platform::call1(FUN_8004D040, actor as u32);
}

/// Returns the actor selected by `+0x2A78` when its type byte is `1`.
///
/// The selection handle is resolved with `0x80162D00`; a null result or a
/// `+0x38C` byte other than `1` yields `0`.
///
/// # Original
/// - Ghidra: `FUN_8012DBE0` at `0x8012DBE0` (64 bytes)
/// - Symbol: `dAcPy_c::getCarryPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8012dbe0_FUN_8012dbe0.c`
///
/// # Arguments
/// * `actor` - player holding the selection handle.
///
/// # Returns
/// The selected object pointer, or `0`.
///
/// # Side effects
/// Only the resolver call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two tests are explicit.
pub unsafe fn wm_find_actor_state_one(actor: usize) -> usize {
    let selected = platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(actor as usize).unk_2a78()) as usize;
    if selected == 0 || DActor::at(selected).kind() != 1 {
        return 0;
    }
    selected
}

/// Returns the actor selected by `+0x2A78` when its object id is `0x19D`.
///
/// The id is the halfword at `+0x8` of the resolved object.
///
/// # Original
/// - Ghidra: `FUN_8012DC20` at `0x8012DC20` (64 bytes)
/// - Symbol: `dAcPy_c::getCarryPropelBlock()`
/// - Evidence: `work/ghidra/main-gb/export/8012dc20_FUN_8012dc20.c`
///
/// # Arguments
/// * `actor` - player holding the selection handle.
///
/// # Returns
/// The selected object pointer, or `0`.
///
/// # Side effects
/// Only the resolver call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the id test is explicit.
pub unsafe fn wm_find_actor_id_19d(actor: usize) -> usize {
    let selected = platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(actor as usize).unk_2a78()) as usize;
    if selected == 0 || FBase::at(selected).profile_name() != 0x19D {
        return 0;
    }
    selected
}

/// Returns the selected actor when it is a type-`1` object in state `4`, or
/// an object with id `0x19D`.
///
/// The two tests are alternatives: the type byte at `+0x38C` selects the
/// first branch, otherwise the halfword id at `+0x8` is compared with `0x19D`.
///
/// # Original
/// - Ghidra: `FUN_8012DC60` at `0x8012DC60` (92 bytes)
/// - Symbol: `dAcPy_c::getCarryPropelActor()`
/// - Evidence: `work/ghidra/main-gb/export/8012dc60_FUN_8012dc60.c`
///
/// # Arguments
/// * `actor` - player holding the selection handle.
///
/// # Returns
/// The selected object pointer, or `0`.
///
/// # Side effects
/// Only the resolver call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both branches are explicit.
pub unsafe fn wm_find_selected_actor(actor: usize) -> usize {
    let selected = platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(actor as usize).unk_2a78()) as usize;
    if selected == 0 {
        return 0;
    }
    if DActor::at(selected).kind() == 1 {
        if DaPlBase::at(selected).powerup() == 4 {
            return selected;
        }
    } else if FBase::at(selected).profile_name() == 0x19D {
        return selected;
    }
    0
}

/// Returns the selected actor when its object id is `0x19C` or `0x19D`.
///
/// The original is the unsigned range check
/// `(u16)(id - 0x19C) <= 1`, which is kept with `wrapping_sub`.
///
/// # Original
/// - Ghidra: `FUN_8012DCC0` at `0x8012DCC0` (76 bytes)
/// - Symbol: `dAcPy_c::getCarryHardBlock()`
/// - Evidence: `work/ghidra/main-gb/export/8012dcc0_FUN_8012dcc0.c`
///
/// # Arguments
/// * `actor` - player holding the selection handle.
///
/// # Returns
/// The selected object pointer, or `0`.
///
/// # Side effects
/// Only the resolver call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the range check is explicit.
pub unsafe fn wm_find_actor_id_19c_range(actor: usize) -> usize {
    let selected = platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(actor as usize).unk_2a78()) as usize;
    if selected == 0 {
        return 0;
    }
    let id = FBase::at(selected).profile_name().wrapping_sub(0x19C) as u16;
    if id > 1 {
        return 0;
    }
    selected
}

/// Reports whether the actor's current action is still running.
///
/// Returns `1` only when slot `+0x3CC` returns non-zero and slot `+0x454`
/// returns zero; either the finished or the blocked result maps to `0`.
///
/// # Original
/// - Ghidra: `FUN_8012DDB0` at `0x8012DDB0` (104 bytes)
/// - Symbol: `dAcPy_c::isLiftUpExceptMame()`
/// - Evidence: `work/ghidra/main-gb/export/8012ddb0_FUN_8012ddb0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when the action continues, otherwise `0`.
///
/// # Side effects
/// Two virtual calls on the actor.
///
/// # Safety
/// `actor` must be live and the two vtable slots must exist.
///
/// # Confidence
/// medium - the slot roles are inferred from the control flow; the calls and
/// results are explicit.
pub unsafe fn wm_action_finish_check(actor: usize) -> u32 {
    if vcall60_0(actor, 0x3CC) == 0 {
        return 0;
    }
    if vcall60_0(actor, 0x454) != 0 {
        return 0;
    }
    1
}

/// Scales the actor field `+0x27DC` by an id-selected table entry.
///
/// Virtual slot `+0xE8` is called with `-1`; the low byte of its result
/// selects a 12-byte record in [`G_80325364`], and the record's first float
/// multiplies `+0x27DC`. The multiply is single precision, then widened to
/// `f64` as in the original.
///
/// # Original
/// - Ghidra: `FUN_8012DE20` at `0x8012DE20` (92 bytes)
/// - Symbol: `dAcPy_c::getLiftUpOffset()`
/// - Evidence: `work/ghidra/main-gb/export/8012de20_FUN_8012de20.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// The scaled value in `f1`, widened to `f64`.
///
/// # Side effects
/// One virtual call; reads the runtime table.
///
/// # Safety
/// `actor` must be live and the table must be initialised.
///
/// # Confidence
/// medium - the table record stride is inferred from the `* 3` index and the
/// three floats visible in `main.elf`; the multiply and call are explicit.
pub unsafe fn wm_scale_by_id_table(actor: usize) -> f64 {
    let id = vcall60_1(actor, 0xE8, 0xFFFF_FFFF) & 0xFF;
    let factor = platform::read_f32(G_80325364 + id as usize * 12);
    (crate::game::layouts::DAcPy::at(actor as usize).unk_27dc() * factor) as f64
}

/// Cancels three movement status bits and runs the actor's `+0x430` slot.
///
/// Bits `0x35`, `0x97` and `0x9F` are cancelled before the virtual call.
///
/// # Original
/// - Ghidra: `FUN_80134AB0` at `0x80134AB0` (92 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Pole()`
/// - Evidence: `work/ghidra/main-gb/export/80134ab0_FUN_80134ab0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three status-word updates and one virtual call.
///
/// # Safety
/// `actor` must be live and the `+0x430` slot must exist.
///
/// # Confidence
/// medium - the bits and call are explicit; the movement role is inferred
/// from the neighbouring move-cliff helpers at `0x80134C80`/`0x80134D30`.
pub unsafe fn wm_clear_move_bits(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x35);
    platform::call2(FUN_80056CB0, actor as u32, 0x97);
    platform::call2(FUN_80056CB0, actor as u32, 0x9F);
    vcall60_0(actor, 0x430);
}

/// Enters the spin action: requests state `0x11A` and raises `+0x1A10`.
///
/// The state word at `+0x1A10` is set to `1` only when it is still zero, so a
/// repeated call keeps the already-running spin state.
///
/// # Original
/// - Ghidra: `FUN_8013D1E0` at `0x8013D1E0` (72 bytes)
/// - Symbol: `dAcPy_c::setPropelFallSpinEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8013d1e0_FUN_8013d1e0.c`
///
/// # Arguments
/// * `actor` - player starting the spin.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Requests state `0x11A` (id `0x11A`, flag `0`) and may write `+0x1A10`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the state request and conditional store are explicit.
pub unsafe fn wm_spin_enter(actor: usize) {
    platform::call3(FUN_80057E70, actor as u32, 0x11A, 0);
    if crate::game::layouts::DAcPy::at(actor as usize).unk_1a10() == 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a10(1);
    }
}

/// Releases the spin sub-object at `+0x18FC` and clears the spin state.
///
/// The sub-object is stored inline, so its vtable is the word at
/// `actor+0x18FC`; slot `+0x18` is called with `this = actor+0x18FC`. Both
/// `+0x1A14` and `+0x1A10` are then cleared.
///
/// # Original
/// - Ghidra: `FUN_8013D3B0` at `0x8013D3B0` (72 bytes)
/// - Symbol: `dAcPy_c::stopPropelFallSpinEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8013d3b0_FUN_8013d3b0.c`
///
/// # Arguments
/// * `actor` - player owning the spin sub-object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and two state-word stores.
///
/// # Safety
/// `actor+0x18FC` must hold a valid vtable.
///
/// # Confidence
/// high - the inline object, slot and stores are explicit.
pub unsafe fn wm_spin_release(actor: usize) {
    let sub_object = actor + crate::game::layouts::DAcPy::OFFSET_UNK_18FC;
    let vtable = platform::read_u32(sub_object) as usize;
    let entry = ActUnk8013d3b0VtableView::at(vtable).unk_18() as usize;
    platform::call1(entry, sub_object as u32);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a14(0);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1a10(0);
}

/// Chooses the spin-exit event: finish the action or fall back to the
/// four-player presence test.
///
/// Slot `+0xE0` decides whether the actor is still busy; a non-zero result
/// runs the generic release `0x80162510`. Otherwise a zero `+0x1554` runs
/// `0x80138E60`, and a set `+0x1554` waits for status bit `5` to clear before
/// cancelling it and choosing event `9` (no player slot is live) or event `3`.
///
/// # Original
/// - Ghidra: `FUN_8013D670` at `0x8013D670` (364 bytes)
/// - Symbol: `dAcPy_c::checkRest()`
/// - Evidence: `work/ghidra/main-gb/export/8013d670_FUN_8013d670.c`
///
/// # Arguments
/// * `actor` - player leaving the spin.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call, the status-bit update, and `0x80102260` with four
/// arguments.
///
/// # Safety
/// `actor` must be live and the four-word tables at `0x80354E50..0x80354E9C`
/// must be readable.
///
/// # Confidence
/// high - the nested presence tests, the bit id and both event ids are
/// explicit; the player-slot meaning is inferred from the four tables.
pub unsafe fn wm_spin_exit_choose(actor: usize) {
    if vcall60_0(actor, 0xE0) != 0 {
        platform::call1(FUN_80162510, actor as u32);
        return;
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_1554() == 0 {
        platform::call1(FUN_80138E60, actor as u32);
        return;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 5) != 0 {
        return;
    }
    platform::call2(FUN_80056C70, actor as u32, 5);
    let no_player = !wm_player_slot_live(0)
        && !wm_player_slot_live(1)
        && !wm_player_slot_live(2)
        && !wm_player_slot_live(3);
    if no_player {
        platform::call4(FUN_80102260, 9, 0, 1, 2);
    } else {
        platform::call4(FUN_80102260, 3, 0, 1, 2);
    }
}

/// Clears the per-player spin flags after the spin action.
///
/// A busy slot `+0xE0` returns without touching state. A zero `+0x1554`
/// calls `0x8004E050(actor)`. A set `+0x1554` writes the actor's signed
/// player index into the global player's `+0x84`, sets the low nibble of the
/// `r13-0x5988` flag byte, then walks the four player objects from
/// `0x8005F900`/`0x8005FA60`: every non-null object whose status bit `0x53`
/// is clear and whose `+0xE0` slot reports idle has bit `1` of `+0x38E`
/// cleared, and the secondary object has the same bit cleared unconditionally.
/// The flag byte finally receives mask `0xD`.
///
/// # Original
/// - Ghidra: `FUN_8013D8F0` at `0x8013D8F0` (256 bytes)
/// - Symbol: `dAcPy_c::stopOtherDownDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8013d8f0_FUN_8013d8f0.c`
///
/// # Arguments
/// * `actor` - player leaving the spin.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the global player's `+0x84`, the SDA flag byte, and up to eight
/// `+0x38E` bytes.
///
/// # Safety
/// The global player pointer at `r13-0x59EC` must be live when `+0x1554` is
/// set; `actor` must be live.
///
/// # Confidence
/// medium - `0x8005F900` is declared `void` by Ghidra but its `r3` result is
/// used here; the Rust keeps the returned word, as in wave 12's ground probe.
pub unsafe fn wm_spin_clear_player_flags(actor: usize) {
    if vcall60_0(actor, 0xE0) != 0 {
        return;
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_1554() == 0 {
        platform::call1(FUN_8004E050, actor as u32);
        return;
    }
    let global = platform::read_u32(SDA_59EC_PTR) as usize;
    DaPyDemoMng::at(global).set_unk_84((crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32);
    platform::write_u8(SDA_5988_BYTE, platform::read_u8(SDA_5988_BYTE) | 0x0F);
    let mut index = 0u32;
    loop {
        let primary = platform::call1(FUN_8005F900, index) as usize;
        if primary != 0
            && platform::call2(FUN_80056CF0, primary as u32, 0x53) == 0
            && vcall60_0(primary, 0xE0) == 0
        {
            DActor::at(primary).set_exec_stop_mask(DActor::at(primary).exec_stop_mask() & 0xFD);
        }
        let secondary = platform::call1(FUN_8005FA60, index) as usize;
        if secondary != 0 {
            DActor::at(secondary).set_exec_stop_mask(DActor::at(secondary).exec_stop_mask() & 0xFD);
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
    platform::write_u8(SDA_5988_BYTE, platform::read_u8(SDA_5988_BYTE) | 0x0D);
}

/// Runs the spin reset when the global player slot is still unassigned.
///
/// All three tests must hold: the busy slot `+0xE0` returns `0`, the global
/// player's `+0x84` word is `-1`, and `+0x1554` is zero. Only then does
/// `0x8004E100(actor)` run.
///
/// # Original
/// - Ghidra: `FUN_8013D9F0` at `0x8013D9F0` (100 bytes)
/// - Symbol: `dAcPy_c::playOtherDownDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8013d9f0_FUN_8013d9f0.c`
///
/// # Arguments
/// * `actor` - player leaving the spin.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and the reset call when the conditions hold.
///
/// # Safety
/// The global player pointer at `r13-0x59EC` must be live.
///
/// # Confidence
/// high - the three tests and the call are explicit.
pub unsafe fn wm_spin_reset_if_idle(actor: usize) {
    if vcall60_0(actor, 0xE0) != 0 {
        return;
    }
    let global = platform::read_u32(SDA_59EC_PTR) as usize;
    if (DaPyDemoMng::at(global).unk_84()) as i32 == -1 && crate::game::layouts::DAcPy::at(actor as usize).unk_1554() == 0 {
        platform::call1(FUN_8004E100, actor as u32);
    }
}

/// Sets the landing condition word at `+0x2A80`.
///
/// The word is cleared first. Action state `0xC` always sets it; otherwise it
/// is set only when slot `+0x3D4` returns `0` and the variant word at
/// `+0x1090` is `0` or `3`.
///
/// # Original
/// - Ghidra: `FUN_8013E380` at `0x8013E380` (124 bytes)
/// - Symbol: `dAcPy_c::setPlayerEatDie()`
/// - Evidence: `work/ghidra/main-gb/export/8013e380_FUN_8013e380.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2A80` and performs one virtual call.
///
/// # Safety
/// `actor` must be live and the `+0x3D4` slot must exist.
///
/// # Confidence
/// high - the state tests and the store are explicit.
pub unsafe fn wm_land_condition_set(actor: usize) {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a80(0);
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1454() == 0xC {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a80(1);
        return;
    }
    if vcall60_0(actor, 0x3D4) == 0 {
        let variant = crate::game::layouts::DaPlBase::at(actor as usize).powerup();
        if variant == 0 || variant == 3 {
            crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a80(1);
        }
    }
}

/// Stops two action states through `0x80056CB0`: `0xBB` and `4`.
///
/// # Original
/// - Ghidra: `FUN_8013E470` at `0x8013E470` (60 bytes)
/// - Symbol: `dAcPy_c::finalizeState_DemoEatDie()`
/// - Evidence: `work/ghidra/main-gb/export/8013e470_FUN_8013e470.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two status-word updates.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both ids are explicit.
pub unsafe fn wm_stop_two_states(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0xBB);
    platform::call2(FUN_80056CB0, actor as u32, 4);
}

/// Starts the map player's slide/skid action.
///
/// Cancels eight action bits, copies the surface byte `+0x348` into `+0x27CC`,
/// zeroes `+0xF4`, seeds the action timer `+0x14A8` with `0x1E`, sends event
/// `4` to the `+0xEA4` sub-object and refreshes the angle halfword `+0x102`
/// through virtual slot `+0x444`. The horizontal speed `+0x10C` becomes
/// `-1.0 * side_table[+0x348]`, and the four-word record
/// `{0x803089B0, 2.85, 0, 1}` is handed to `0x80127FC0`. Finally state `0x15E`
/// is requested.
///
/// # Original
/// - Ghidra: `FUN_80129A00` at `0x80129A00` (292 bytes)
/// - Symbol: `dAcPy_c::initializeState_RideOffJump()`
/// - Evidence: `work/ghidra/main-gb/export/80129a00_FUN_80129a00.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight action-bit updates, six field writes, two sub-object calls, one
/// virtual call and one state request.
///
/// # Safety
/// `actor` must be live, and `+0x348` must index the eight-entry side table at
/// `0x8042B840`.
///
/// # Confidence
/// medium - every call, store and bit id is explicit; the "slide" role is
/// inferred from the speed and surface fields shared with the two siblings.
pub unsafe fn wm_slide_begin(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x9B);
    platform::call2(FUN_80056C70, actor as u32, 0x9C);
    platform::call2(FUN_80056C70, actor as u32, 0x9D);
    platform::call2(FUN_80056C70, actor as u32, 0x9E);
    platform::call2(FUN_80056C70, actor as u32, 0x10);
    platform::call2(FUN_80056C70, actor as u32, 0x97);
    platform::call2(FUN_80056C70, actor as u32, 10);
    platform::call2(FUN_80056C70, actor as u32, 0xA1);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_27cc(crate::game::layouts::DActor::at(actor as usize).facing());
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(0.0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a8(0x1E);
    platform::call2(FUN_8005E3B0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
    let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(R2_58BC_NEG1) * read_f32(G_SIDE_TABLE_8042B840 + side * 4));
    // The original fills the four-word record in the order +4, +0, +8, +0xC.
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[1] = platform::read_u32(R2_58B8_2_85);
    record[0] = G_803089B0 as u32;
    record[2] = 0;
    record[3] = 1;
    platform::call2(FUN_80127FC0, actor as u32, record.as_ptr() as u32);
    platform::call3(FUN_80057E70, actor as u32, 0x15E, 0);
}

/// Cancels the slide/skid action and stops the events it started.
///
/// Clears `+0x100`, refreshes `+0x102` through virtual slot `+0x444`, cancels
/// twelve action bits and sends events `3` and `4` to `+0xEA4`.
///
/// # Original
/// - Ghidra: `FUN_80129B30` at `0x80129B30` (240 bytes)
/// - Symbol: `dAcPy_c::finalizeState_RideOffJump()`
/// - Evidence: `work/ghidra/main-gb/export/80129b30_FUN_80129b30.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twelve action-bit updates, two halfword writes and two event calls.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every bit id and both events are explicit.
pub unsafe fn wm_slide_cancel(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
    platform::call2(FUN_80056CB0, actor as u32, 10);
    platform::call2(FUN_80056CB0, actor as u32, 0x48);
    platform::call2(FUN_80056CB0, actor as u32, 0x9B);
    platform::call2(FUN_80056CB0, actor as u32, 0x9C);
    platform::call2(FUN_80056CB0, actor as u32, 0x9D);
    platform::call2(FUN_80056CB0, actor as u32, 0x9E);
    platform::call2(FUN_80056CB0, actor as u32, 0x9F);
    platform::call2(FUN_80056CB0, actor as u32, 0x88);
    platform::call2(FUN_80056CB0, actor as u32, 0x8F);
    platform::call2(FUN_80056CB0, actor as u32, 0x10);
    platform::call2(FUN_80056CB0, actor as u32, 0x97);
    platform::call2(FUN_80056CB0, actor as u32, 0xA1);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
}

/// Per-frame slide/skid update.
///
/// Runs the four shared movement helpers, cancels bits `0x9F`/`0x8F` once the
/// action timer `+0x14A8` reaches zero, then runs `0x801278E0`.
///
/// # Original
/// - Ghidra: `FUN_80129C20` at `0x80129C20` (124 bytes)
/// - Symbol: `dAcPy_c::executeState_RideOffJump()`
/// - Evidence: `work/ghidra/main-gb/export/80129c20_FUN_80129c20.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five calls, a virtual `+0x44C` call and at most two bit updates.
///
/// # Safety
/// `actor` must be live and the `+0x44C` slot must exist.
///
/// # Confidence
/// medium - Ghidra prints the first call without its argument, but the callee
/// `0x8004C480` declares `int param_1` and `r3` still holds the actor.
pub unsafe fn wm_slide_update(actor: usize) {
    platform::call1(FUN_8004C480, actor as u32);
    vcall60_0(actor, 0x44C);
    platform::call1(FUN_8004B730, actor as u32);
    platform::call1(FUN_8004C310, actor as u32);
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a8() == 0 {
        platform::call2(FUN_80056C70, actor as u32, 0x9F);
        platform::call2(FUN_80056C70, actor as u32, 0x8F);
    }
    platform::call1(FUN_801278E0, actor as u32);
}

/// Cancels the second movement action (swim/dive family) and stops its events.
///
/// Clears `+0x100`, refreshes `+0x102` through virtual slot `+0x444`, cancels
/// thirteen action bits and sends events `3` and `4` to `+0xEA4`.
///
/// # Original
/// - Ghidra: `FUN_80129DA0` at `0x80129DA0` (252 bytes)
/// - Symbol: `dAcPy_c::finalizeState_SitJump()`
/// - Evidence: `work/ghidra/main-gb/export/80129da0_FUN_80129da0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Thirteen action-bit updates, two halfword writes and two event calls.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every bit id and both events are explicit.
pub unsafe fn wm_swim_cancel(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
    platform::call2(FUN_80056CB0, actor as u32, 10);
    platform::call2(FUN_80056CB0, actor as u32, 0x48);
    platform::call2(FUN_80056CB0, actor as u32, 0x9B);
    platform::call2(FUN_80056CB0, actor as u32, 0x9C);
    platform::call2(FUN_80056CB0, actor as u32, 0x9D);
    platform::call2(FUN_80056CB0, actor as u32, 0x9E);
    platform::call2(FUN_80056CB0, actor as u32, 0x9F);
    platform::call2(FUN_80056CB0, actor as u32, 0x88);
    platform::call2(FUN_80056CB0, actor as u32, 0x8F);
    platform::call2(FUN_80056CB0, actor as u32, 0xF);
    platform::call2(FUN_80056CB0, actor as u32, 0xA0);
    platform::call2(FUN_80056CB0, actor as u32, 0xA1);
    platform::call2(FUN_80056CB0, actor as u32, 0xAA);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
}

/// Starts the second movement action (swim/dive family).
///
/// Cancels eight action bits, hands `{0x803089B0, 3.0, 1, 1}` to `0x80127FC0`,
/// then zeroes `+0xF4` and the angle halfword `+0x102`.
///
/// # Original
/// - Ghidra: `FUN_8012A000` at `0x8012A000` (192 bytes)
/// - Symbol: `dAcPy_c::initializeState_KaniJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a000_FUN_8012a000.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight action-bit updates, one parameter call and two field writes.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the calls and stores are explicit; the action role shares the
/// parameter record and bit list with [`wm_slide_begin`].
pub unsafe fn wm_swim_begin(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x9B);
    platform::call2(FUN_80056C70, actor as u32, 0x9C);
    platform::call2(FUN_80056C70, actor as u32, 0x9D);
    platform::call2(FUN_80056C70, actor as u32, 0x9F);
    platform::call2(FUN_80056C70, actor as u32, 0x9E);
    platform::call2(FUN_80056C70, actor as u32, 0x8F);
    platform::call2(FUN_80056C70, actor as u32, 0xD);
    platform::call2(FUN_80056C70, actor as u32, 0xA2);
    // The original fills the four-word record in the order +4, +0, +8, +0xC.
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[1] = platform::read_u32(R2_5904_THREE);
    record[0] = G_803089B0 as u32;
    record[2] = 1;
    record[3] = 1;
    platform::call2(FUN_80127FC0, actor as u32, record.as_ptr() as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
}

/// Per-frame update for the second movement action.
///
/// Runs `0x8004C480`, virtual slot `+0x44C`, `0x80135070(actor, 1)`, cancels
/// bit `0x10`, runs `0x801278E0`, and re-requests state through virtual slot
/// `+0x294` when the actor is more than `4.0` below `+0x1120`.
///
/// # Original
/// - Ghidra: `FUN_8012A170` at `0x8012A170` (152 bytes)
/// - Symbol: `dAcPy_c::executeState_KaniJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a170_FUN_8012a170.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five calls, one virtual call and the conditional state request.
///
/// # Safety
/// `actor` must be live and the `+0x44C` slot must exist.
///
/// # Confidence
/// medium - the first call drops its argument in the Ghidra listing; the
/// callee declares `int param_1` and the actor is still in `r3`.
pub unsafe fn wm_swim_update(actor: usize) {
    platform::call1(FUN_8004C480, actor as u32);
    vcall60_0(actor, 0x44C);
    platform::call2(FUN_80135070, actor as u32, 1);
    platform::call2(FUN_80056C70, actor as u32, 10);
    platform::call1(FUN_801278E0, actor as u32);
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < f32::from_bits(DaPlBase::at(actor).unk_1120()) - read_f32(R2_5914_FOUR) {
        vcall60_2(actor, 0x294, G_80375CAC as u32, 0);
    }
}

/// Per-frame update for the second movement action's drift state.
///
/// Runs the same four helpers as [`wm_swim_update`], then selects one of three
/// state-request branches from `+0x14A4` and `+0x14A8`. The middle branch first
/// cancels bit `0x7F` and then checks bit `2` of `+0x10D4`.
///
/// # Original
/// - Ghidra: `FUN_8012A920` at `0x8012A920` (264 bytes)
/// - Symbol: `dAcPy_c::executeState_BlockJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a920_FUN_8012a920.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four helper calls, one bit update and zero to three state requests.
///
/// # Safety
/// `actor` must be live and the `+0x44C` slot must exist.
///
/// # Confidence
/// medium - the first call drops its argument in the Ghidra listing, as in
/// [`wm_swim_update`]; every branch is otherwise explicit.
pub unsafe fn wm_swim_drift_update(actor: usize) {
    platform::call1(FUN_8004C480, actor as u32);
    vcall60_0(actor, 0x44C);
    platform::call1(FUN_8004B730, actor as u32);
    platform::call1(FUN_8004C310, actor as u32);
    platform::call1(FUN_801278E0, actor as u32);
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4() == 0 {
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < read_f32(R2_5928_ZERO) {
            vcall60_2(actor, 0x294, G_80375CAC as u32, 0);
        }
        if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a8() == 0 {
            platform::call2(FUN_80056CB0, actor as u32, 0x7F);
            if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 2 != 0 {
                vcall60_2(actor, 0x294, G_80375CAC as u32, 0);
            }
        }
    } else if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a8() == 0 {
        vcall60_2(actor, 0x294, G_80375CAC as u32, 0);
    }
}

/// Starts the water-entry action.
///
/// Saves the current height in `+0x1120`, clears `+0x14A4`, plays controller
/// sound `0x75`, stores the `0x8004B460` height in `+0x110`, writes the
/// vertical speeds `-3.0`/`2.0`, sets the action timer `+0x14A8` to `4`, seeds
/// `+0x2A84` with `10`, runs `0x801472D0(actor, 10, 1)`, calls `0x8012E5A0`,
/// cancels seven action bits and sends event `3`.
///
/// # Original
/// - Ghidra: `FUN_8012AC90` at `0x8012AC90` (264 bytes)
/// - Symbol: `dAcPy_c::initializeState_RollSlip()`
/// - Evidence: `work/ghidra/main-gb/export/8012ac90_FUN_8012ac90.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two sound/action calls, eight field writes and eight bit/event updates.
///
/// # Safety
/// `actor` must be live and `0x801472D0` must be the translated
/// [`wm_set_action_and_sound`].
///
/// # Confidence
/// medium - the sound ids and stores are explicit; the water-entry role is
/// inferred from the `-3.0` vertical speed shared with the swim code.
pub unsafe fn wm_water_begin(actor: usize) {
    DaPlBase::at(actor).set_unk_1120((crate::game::layouts::DBaseActor::at(actor as usize).pos().y()).to_bits());
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371348) as f64,
        read_f32(G_8037134C) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x75,
    );
    let height = call_u32_f32(FUN_8004B460, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(height);
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(read_f32(R2_58AC_NEG3));
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_156c(read_f32(R2_5918_TWO));
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a8(4);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a84(10);
    wm_set_action_and_sound(actor, 10, 1);
    platform::call1(FUN_8012E5A0, actor as u32);
    platform::call2(FUN_80056C70, actor as u32, 0x32);
    platform::call2(FUN_80056C70, actor as u32, 0x97);
    platform::call2(FUN_80056C70, actor as u32, 0x8F);
    platform::call2(FUN_80056C70, actor as u32, 0x31);
    platform::call2(FUN_80056C70, actor as u32, 0x88);
    platform::call2(FUN_80056C70, actor as u32, 0x4D);
    platform::call2(FUN_80056C70, actor as u32, 0xA1);
    platform::call2(FUN_8005E3B0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
}

/// Cancels the water-entry action.
///
/// Cancels seven action bits, clears `+0x2A84` and `+0x43C`, sends event `3`,
/// and clamps the horizontal speed `+0x10C` to the side-table entry when its
/// absolute value is still above `1.0`.
///
/// # Original
/// - Ghidra: `FUN_8012ADA0` at `0x8012ADA0` (192 bytes)
/// - Symbol: `dAcPy_c::finalizeState_RollSlip()`
/// - Evidence: `work/ghidra/main-gb/export/8012ada0_FUN_8012ada0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven bit updates, two field writes, one event call and one speed write.
///
/// # Safety
/// `actor` must be live and `+0x348` must index the `0x8042B840` table.
///
/// # Confidence
/// high - the clamp test and all stores are explicit.
pub unsafe fn wm_water_cancel(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x32);
    platform::call2(FUN_80056CB0, actor as u32, 0x9F);
    platform::call2(FUN_80056CB0, actor as u32, 0x8F);
    platform::call2(FUN_80056CB0, actor as u32, 0x31);
    platform::call2(FUN_80056CB0, actor as u32, 0x88);
    platform::call2(FUN_80056CB0, actor as u32, 0x4D);
    platform::call2(FUN_80056CB0, actor as u32, 0xA1);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a84(0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_43c(0);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
    if read_f32(R2_58FC_ONE) < crate::game::layouts::DBaseActor::at(actor as usize).forward_speed().abs() {
        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(G_SIDE_TABLE_8042B840 + side * 4));
    }
}

/// Stops the landing sound on both the actor and its selected target.
///
/// Resolves the selection through [`wm_find_selected_actor`]; when that returns
/// an object, the same `0x800D8510(sound, id)` call runs for it and then for
/// the actor itself. The id is the signed halfword at `+0x17CE`.
///
/// # Original
/// - Ghidra: `FUN_8013D010` at `0x8013D010` (76 bytes)
/// - Symbol: `dAcPy_c::endPropelFlyPartsMove()`
/// - Evidence: `work/ghidra/main-gb/export/8013d010_FUN_8013d010.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two `0x800D8510` calls.
///
/// # Safety
/// `actor` must be live; a non-zero selection must own a sound object at
/// `+0x388`.
///
/// # Confidence
/// high - both calls and the null test are explicit.
pub unsafe fn wm_landing_sound_stop(actor: usize) {
    let sound_id = (crate::game::layouts::DAcPy::at(actor as usize).unk_17ce() as i16) as i32 as u32;
    let selected = wm_find_selected_actor(actor);
    if selected != 0 {
        platform::call2(
            FUN_800D8510,
            DActor::at(selected as usize).unk_388(),
            sound_id,
        );
    }
    platform::call2(
        FUN_800D8510,
        crate::game::layouts::DActor::at(actor as usize).unk_388(),
        sound_id,
    );
}

/// Commits the landing: optional ground probe, controller sound and speed reset.
///
/// When controller word `+0x160` has bit `2` set, `0x800582F0` projects the
/// actor transform into a three-float buffer and the buffer's second word is
/// copied into the height `+0xB0`. The controller then receives sound `0x54`
/// with the three BSS parameters, the horizontal speed is cleared, the three
/// angle halfwords `+0x100..+0x104` are zeroed, `+0xB0` gains `2.0`, slot
/// `+0x428` is called with `5000.0`, five motion words are cleared and
/// `0x80145650` runs.
///
/// # Original
/// - Ghidra: `FUN_8013D400` at `0x8013D400` (216 bytes)
/// - Symbol: `dAcPy_c::initDemo_DownPose()`
/// - Evidence: `work/ghidra/main-gb/export/8013d400_FUN_8013d400.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One stack projection, two controller/actor virtual calls, eight field
/// writes and one external call.
///
/// # Safety
/// `actor` must be live, and `+0x2A64` must point at the controller object.
///
/// # Confidence
/// medium - the branch and stores are explicit; the first two controller sound
/// parameters come from BSS words installed at start-up.
pub unsafe fn wm_landing_commit(actor: usize) {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    if DPyMdlBase::at(controller).unk_160() & 4 != 0 {
        let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call2(FUN_800582F0, probe.as_mut_ptr() as u32, actor as u32);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(probe[1]));
    }
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803711BC) as f64,
        read_f32(G_803711C0) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x54,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(R2_5918_TWO));
    vcall60_f64(actor, 0x428, read_f32(R2_5724_5000) as f64);
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(0.0);
    platform::call1(FUN_80145650, actor as u32);
}

/// Chooses the landing sound and motion values from the action state.
///
/// Action state `+0x1454` selects sound `0x2F` (`2`/`3`), `0x29` (`0`), or
/// `0x2A`/`0x2B` (`1`, split by the player-count word at `r13-0x59B8`).
/// The controller then receives sound `0x53`, and `+0xE8`/`+0xEC`/`+0xF0`
//// `+0x114`/`+0x118` receive `0.0`/`3.25`/`0.0`/`-0.125`/`-4.0`.
///
/// # Original
/// - Ghidra: `FUN_8013D4E0` at `0x8013D4E0` (276 bytes)
/// - Symbol: `dAcPy_c::initDemo_DownFall()`
/// - Evidence: `work/ghidra/main-gb/export/8013d4e0_FUN_8013d4e0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual event call, one controller sound call and five field writes.
///
/// # Safety
/// `actor` must be live and `+0x2A64` must point at the controller object.
///
/// # Confidence
/// high - every state test, sound id and store is explicit.
pub unsafe fn wm_landing_state_sound(actor: usize) {
    let state = crate::game::layouts::DaPlBase::at(actor as usize).unk_1454();
    if state.wrapping_sub(2) < 2 {
        vcall60_2(actor, 0x434, 0x2F, 0);
    } else if state == 0 {
        vcall60_2(actor, 0x434, 0x29, 0);
    } else if state == 1 {
        if platform::read_i32(SDA_59B8_WORD) < 2 {
            vcall60_2(actor, 0x434, 0x2A, 0);
        } else {
            vcall60_2(actor, 0x434, 0x2B, 0);
        }
    }
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803711B0) as f64,
        read_f32(G_803711B4) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x53,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(R2_5720_3_25));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(read_f32(R2_781C_NEG4));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(R2_571C_NEG0_125));
}

/// Scales the landing descent by four speed thresholds.
///
/// Compares `+0xEC` with `2.5`, `0.5` and `-0.5` and stores `-0.1`, `-0.047`,
/// `-0.25` or `-0.06` in `+0x114`, then adds `+0xEC` to the height
/// `+0xB0` and calls `0x8006CE70(actor)`.
///
/// # Original
/// - Ghidra: `FUN_8013D600` at `0x8013D600` (104 bytes)
/// - Symbol: `dAcPy_c::exeDemo_DownFall()`
/// - Evidence: `work/ghidra/main-gb/export/8013d600_FUN_8013d600.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One scale write, one height write and one external call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four branches and their constants are explicit.
pub unsafe fn wm_landing_speed_scale(actor: usize) {
    let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
    if !(speed > read_f32(R2_587C_2_5)) {
        if !(speed > read_f32(R2_591C_HALF)) {
            if !(speed > read_f32(R2_58B4_NEG0_5)) {
                crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(R2_5710_NEG0_1));
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(R2_5714_NEG0_047));
            }
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(R2_57C4_NEG0_25));
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(R2_5718_NEG0_06));
    }
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DBaseActor::at(actor as usize).speed().y());
    platform::call1(FUN_8006CE70, actor as u32);
}

/// Starts the player's death: takes a life and lets go of what he carries, then
/// sets the status, events and timer.
///
/// Clears `+0x1554`, sets it to `1` when `0x8005FE30(player_index)` is
/// non-zero and the global word at `r13-0x59E0` is zero, then posts the
/// `0x8035421C` event through virtual slot `+0x294`, runs `0x8012E5A0` and
/// `0x801299B0`, calls virtual slot `+0x3DC`, sets mode byte `3`, cancels bit
/// `4`, clears the animation ids `+0x1074`/`+0x1070`, raises `+0x124`, and
/// when slot `+0xE0` returns `0`, takes one life (`0x80060600`,
/// `daPyMng_c::decRest`) and, if lives remain and `+0x1554` is set, plays the
/// audio cue. The timer `+0x145C` becomes `0x1E`.
///
/// # Original
/// - Ghidra: `FUN_8013D7E0` at `0x8013D7E0` (272 bytes)
/// - Symbol: `dAcPy_c::initPlayerDownCommon()`
/// - Evidence: `work/ghidra/main-gb/export/8013d7e0_FUN_8013d7e0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls, four external calls, eight field writes and the
/// conditional audio cue.
///
/// # Safety
/// `actor` must be live; the global pointer at `r13-0x51D8` must be null or a
/// live audio object when the cue runs.
///
/// # Confidence
/// medium - the sound object is read through the shared BSS pointer; all
/// branches and stores are explicit.
pub unsafe fn wm_spin_setup(actor: usize) {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1554(0);
    let player = (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32;
    if platform::call1(FUN_8005FE30, player) != 0
        && platform::read_u32(SDA_59E0_WORD) == 0
    {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1554(1);
    }
    vcall60_2(actor, 0x294, G_8035421C as u32, 0);
    platform::call1(FUN_8012E5A0, actor as u32);
    platform::call1(FUN_801299B0, actor as u32);
    vcall60_0(actor, 0x3DC);
    wm_set_mode_byte(actor, 3);
    platform::call2(FUN_80056C70, actor as u32, 4);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1074(0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1070(0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_draw_enabled(true);
    if vcall60_0(actor, 0xE0) == 0 {
        // The result of 0x80060600 is not tested.
        platform::call1(FUN_80060600, player);
        if crate::game::layouts::DAcPy::at(actor as usize).unk_1554() != 0 {
            platform::call2(FUN_8019BD20, platform::read_u32(SDA_51D8_PTR), 1);
        }
    }
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(0x1E);
}

/// Enters the landing action.
///
/// Runs [`wm_spin_setup`], plays controller sound `6`, clears `+0x114`,
/// `+0x10C`, five words at `+0x10C4..+0x10D0`, `+0xEC` and `+0x102`, calls slot
/// `+0x428` with `5000.0`, and re-requests state `0x13B` when the actor is
/// within `96.0` of the scene's floor span. It then clears the spin player
/// flags, cancels bit `0xBB` and drops `+0x124`.
///
/// # Original
/// - Ghidra: `FUN_8013DE40` at `0x8013DE40` (248 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoFallDown()`
/// - Evidence: `work/ghidra/main-gb/export/8013de40_FUN_8013de40.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine field writes, three virtual calls, two external calls and the
/// conditional state request.
///
/// # Safety
/// `actor` must be live; `r13-0x5880` must be the live scene pointer.
///
/// # Confidence
/// medium - `0x80082240` is declared `double` by Ghidra but returns a promoted
/// float; the range test keeps both `f64` intermediate values literally.
pub unsafe fn wm_landing_enter(actor: usize) {
    // `bl 0x8013D7E0`: its callees run one frame lower, in its own frame.
    platform::in_frame(0x8013_D7E0, || wm_spin_setup(actor));
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(R2_58FC_ONE) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        6,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(0.0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_10c4(0.0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_10c8(0.0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_10cc(0.0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_10d0(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    vcall60_f64(actor, 0x428, read_f32(R2_5724_5000) as f64);
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let span = call_f64_u32_f32(
        FUN_80082240,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64,
        scene as u32,
    ) as f64;
    let low = (span - read_f32(R2_575C_96) as f64) as f32;
    let mid = (span + DBgParameter::at(scene).width() as f64) as f32;
    let high = (read_f32(R2_575C_96) as f64 + mid as f64) as f32;
    let height = crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    if low <= height && height < high {
        platform::call3(FUN_80057E70, actor as u32, 0x13B, 0);
    }
    wm_spin_clear_player_flags(actor);
    platform::call2(FUN_80056C70, actor as u32, 0xBB);
    crate::game::layouts::DBaseActor::at(actor as usize).set_draw_enabled(false);
}

/// Advances the two-state landing timer.
///
/// State `+0x1458` `0` starts the landing when the `+0x145C` timer is zero:
/// it becomes `1`, `0x800607D0(player_index)` runs, and the timer becomes `0x32`
/// (`+0x1554` clear) or `0x50`. State `1` with a zero timer runs
/// [`wm_spin_exit_choose`] and becomes `2`. `0x80055810(actor)` always runs.
///
/// # Original
/// - Ghidra: `FUN_8013DF50` at `0x8013DF50` (172 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoFallDown()`
/// - Evidence: `work/ghidra/main-gb/export/8013df50_FUN_8013df50.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four field writes and up to three external calls.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two-state structure and every branch are explicit.
pub unsafe fn wm_landing_update(actor: usize) {
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1458() == 0 {
        if crate::game::layouts::DaPlBase::at(actor as usize).unk_145c() == 0 {
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(1);
            platform::call1(
                FUN_800607D0,
                (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
            );
            if crate::game::layouts::DAcPy::at(actor as usize).unk_1554() == 0 {
                wm_spin_reset_if_idle(actor);
                crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(0x32);
            } else {
                crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(0x50);
            }
        }
    } else if crate::game::layouts::DaPlBase::at(actor as usize).unk_1458() == 1
        && crate::game::layouts::DaPlBase::at(actor as usize).unk_145c() == 0
    {
        wm_spin_exit_choose(actor);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(2);
    }
    platform::call1(FUN_80055810, actor as u32);
}

/// Finishes the landing and resets the motion values.
///
/// Runs [`wm_land_condition_set`] and, when `+0x2A80` became non-zero, the full
/// [`wm_spin_setup`]. It then clears `+0x100C`, `+0x10C`, `+0x118`, `+0xE8`,
/// `+0xEC`, `+0xF0`, `+0x114` and the state word `+0x1458`.
///
/// # Original
/// - Ghidra: `FUN_8013E400` at `0x8013E400` (104 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoEatDie()`
/// - Evidence: `work/ghidra/main-gb/export/8013e400_FUN_8013e400.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight field writes and up to two helper calls.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the conditional call and every cleared field are explicit.
pub unsafe fn wm_landing_finish(actor: usize) {
    wm_land_condition_set(actor);
    if crate::game::layouts::DAcPy::at(actor as usize).unk_2a80() != 0 {
        wm_spin_setup(actor);
    }
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_100c(0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(0.0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(0);
}

/// Dispatches the landing state machine.
///
/// State `< 2` releases when the stored handle `+0x100C` is zero or no longer
/// resolves through `0x80162D00`. State `2` waits for `+0x145C`, then either
/// requests state `0x13B` (`+0x2A80` set) or, when slot `+0x3D4` is idle,
/// chooses the `0x80141580` argument from `+0x1090`, requests state `0x111`
/// and sets `+0x1074`. State `3` with a zero timer leaves through
/// [`wm_spin_exit_choose`] and becomes `4`.
///
/// # Original
/// - Ghidra: `FUN_8013E4B0` at `0x8013E4B0` (272 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoEatDie()`
/// - Evidence: `work/ghidra/main-gb/export/8013e4b0_FUN_8013e4b0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to five calls and four field writes.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - Ghidra drops the argument of `0x80162D00`; the value just tested at
/// `+0x100C` is passed, as the sibling `0x8013E850` stores a handle there.
pub unsafe fn wm_landing_state_machine(actor: usize) {
    let state = crate::game::layouts::DaPlBase::at(actor as usize).unk_1458();
    if state < 2 {
        let handle = crate::game::layouts::DaPlBase::at(actor as usize).unk_100c();
        if handle == 0 || platform::call1(FUN_80162D00, handle) == 0 {
            wm_landing_idle_release(actor);
        }
    } else if state == 2 {
        if crate::game::layouts::DaPlBase::at(actor as usize).unk_145c() == 0 {
            if crate::game::layouts::DAcPy::at(actor as usize).unk_2a80() == 0 {
                if vcall60_0(actor, 0x3D4) == 0 {
                    let kind: u32 = if crate::game::layouts::DaPlBase::at(actor as usize).powerup() == 1 {
                        0
                    } else {
                        1
                    };
                    platform::call2(FUN_80141580, actor as u32, kind);
                    platform::call3(FUN_80057E70, actor as u32, 0x111, 0);
                    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1074(0x7F);
                }
            } else {
                platform::call3(FUN_80057E70, actor as u32, 0x13B, 0);
            }
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(1);
        }
    } else if state == 3 && crate::game::layouts::DaPlBase::at(actor as usize).unk_145c() == 0 {
        wm_spin_exit_choose(actor);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(4);
    }
}

/// Releases the landing when the actor is idle.
///
/// When slot `+0xE0` reports idle and `+0x1554` is set, cue `1` is posted to the
/// shared audio object at `r13-0x51D8`. `0x8004E1A0(actor)` and
/// `0x80055FF0(actor)` always run.
///
/// # Original
/// - Ghidra: `FUN_8013E5C0` at `0x8013E5C0` (104 bytes)
/// - Symbol: `dAcPy_c::releaseEatDie()`
/// - Evidence: `work/ghidra/main-gb/export/8013e5c0_FUN_8013e5c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call, two external calls and the conditional audio cue.
///
/// # Safety
/// `actor` must be live; the BSS pointer at `r13-0x51D8` must be null or a
/// live audio object when the cue runs.
///
/// # Confidence
/// high - the condition and both calls are explicit.
pub unsafe fn wm_landing_idle_release(actor: usize) {
    if vcall60_0(actor, 0xE0) == 0 && crate::game::layouts::DAcPy::at(actor as usize).unk_1554() != 0 {
        platform::call2(FUN_8019BC50, platform::read_u32(SDA_51D8_PTR), 1);
    }
    platform::call1(FUN_8004E1A0, actor as u32);
    platform::call1(FUN_80055FF0, actor as u32);
}

/// Tests the `+0x1418` sub-object gate and starts the `3`/`0x50` state.
///
/// Calls sub-object slot `+0x28`, then compares the returned object through its
/// own slot `+0x10` with `0x803767F0`. A match runs
/// `0x800607D0(player_index)` and sets `+0x1458 = 3`, `+0x145C = 0x50`.
///
/// # Original
/// - Ghidra: `FUN_8013E6C0` at `0x8013E6C0` (132 bytes)
/// - Symbol: `dAcPy_c::setEatDieFadeOut()`
/// - Evidence: `work/ghidra/main-gb/export/8013e6c0_FUN_8013e6c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `true` when the gate matched, `false` otherwise.
///
/// # Side effects
/// Two virtual calls, one external call and two field writes on a match.
///
/// # Safety
/// `actor+0x1418` must hold a valid vtable and the returned object must be
/// live.
///
/// # Confidence
/// high - both virtual slots and the data word are explicit.
pub unsafe fn wm_landing_gate_test(actor: usize) -> bool {
    let sub = actor + 0x1418;
    let sub_vtable = DAcPyCSub::at(sub as usize).unk_0() as usize;
    let get_port = DAcPyCSubVtable::at(sub_vtable).unk_28() as usize;
    let port = platform::call1(get_port, sub as u32) as usize;
    let port_vtable = DAcPyCPort::at(port).unk_0() as usize;
    let compare = DAcPyCPortVtable::at(port_vtable).unk_10() as usize;
    let matched =
        platform::call2(compare, port as u32, G_803767F0 as u32) != 0;
    if matched {
        platform::call1(
            FUN_800607D0,
            (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
        );
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(3);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(0x50);
    }
    matched
}

/// Tests the `+0x1418` gate and starts the `2`/`0x1E` timeout state.
///
/// Same two virtual calls as [`wm_landing_gate_test`]; on a match it cancels
/// action `0x31` through slot `+0x434` and sets `+0x1458 = 2`,
/// `+0x145C = 0x1E`.
///
/// # Original
/// - Ghidra: `FUN_8013E7C0` at `0x8013E7C0` (136 bytes)
/// - Symbol: `dAcPy_c::setEatDieScreamVoice()`
/// - Evidence: `work/ghidra/main-gb/export/8013e7c0_FUN_8013e7c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls and two field writes on a match.
///
/// # Safety
/// `actor+0x1418` must hold a valid vtable.
///
/// # Confidence
/// high - both virtual slots and the data word are explicit.
pub unsafe fn wm_landing_gate_timeout(actor: usize) {
    let sub = actor + 0x1418;
    let sub_vtable = DAcPyCSub::at(sub as usize).unk_0() as usize;
    let get_port = DAcPyCSubVtable::at(sub_vtable).unk_28() as usize;
    let port = platform::call1(get_port, sub as u32) as usize;
    let port_vtable = DAcPyCPort::at(port).unk_0() as usize;
    let compare = DAcPyCPortVtable::at(port_vtable).unk_10() as usize;
    if platform::call2(compare, port as u32, G_803767F0 as u32) != 0 {
        vcall60_2(actor, 0x434, 0x31, 0);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(2);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(0x1E);
    }
}

/// Runs the recovery half of the landing.
///
/// Cancels bit `0xBB`, writes `0xFF` to `+0x154C`, posts the `0x80375C2C`
/// event with argument `1`, plays controller sound `0x85`, clears `+0x102`,
/// calls slot `+0x428` with `2800.0` (or `-2000.0` when `+0x38F` is set), sets
/// `+0x1074 = 0x23`, runs `0x8013E850`, and finally writes state `2` when
/// `0x8005D090(global_player, player_index)` returns zero, otherwise state `0`.
///
/// # Original
/// - Ghidra: `FUN_8013E920` at `0x8013E920` (264 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoInDoor()`
/// - Evidence: `work/ghidra/main-gb/export/8013e920_FUN_8013e920.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls, three external calls, four field writes and the
/// two-way state choice.
///
/// # Safety
/// `actor` must be live; the global player pointer at `r13-0x59EC` must be
/// readable.
///
/// # Confidence
/// medium - the sound parameters are BSS words; the branches and stores are
/// explicit.
pub unsafe fn wm_landing_recover(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0xBB);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_154c(0xFF);
    vcall60_2(actor, 0x294, G_80375C2C as u32, 1);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371408) as f64,
        read_f32(G_8037140C) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x85,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    if crate::game::layouts::DActor::at(actor as usize).layer() == 0 {
        vcall60_f64(actor, 0x428, read_f32(R2_5704_2800) as f64);
    } else {
        vcall60_f64(actor, 0x428, read_f32(R2_5700_NEG2000) as f64);
    }
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1074(0x23);
    platform::call1(FUN_8013E850, actor as u32);
    let global = platform::read_u32(SDA_59EC_PTR) as usize;
    let player = (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32;
    if platform::call2(FUN_8005D090, global as u32, player) == 0 {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(2);
    } else {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(0);
    }
}

/// Releases the landing state: cancels bit `0xBB` and seeds the next timer.
///
/// # Original
/// - Ghidra: `FUN_8013EA50` at `0x8013EA50` (64 bytes)
/// - Symbol: `dAcPy_c::setDemoInDoor_Walk()`
/// - Evidence: `work/ghidra/main-gb/export/8013ea50_FUN_8013ea50.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One action-bit update and two field writes.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - all three writes are explicit.
pub unsafe fn wm_landing_release(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0xBB);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(4);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(10);
}

/// Seeds the landing speed from the side table and plays controller sound `5`.
///
/// Cancels bit `0xBB`, sets `+0x145C = 0x1E`, sends sound `5`, copies the low
/// byte of `+0x1454` into `+0x348`, sets `+0x10C` and `+0x110` to
/// `0.5 * side_table[+0x1454 & 0xFF]`, stores `4.2` (variant `3`) or `5.0` in
/// `+0xEC`, stores `-4.0` in `+0x118`, runs `0x8004C560(actor)` and refreshes
/// `+0x102` through slot `+0x444`.
///
/// # Original
/// - Ghidra: `FUN_8013ED10` at `0x8013ED10` (216 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoInJump()`
/// - Evidence: `work/ghidra/main-gb/export/8013ed10_FUN_8013ed10.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven field writes, two virtual calls and one external call.
///
/// # Safety
/// `actor` must be live and `+0x1454 & 0xFF` must index the `0x8042B840`
/// table.
///
/// # Confidence
/// high - the table index, both variants and every store are explicit.
pub unsafe fn wm_landing_setup_speed(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0xBB);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_145c(0x1E);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370E08) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        5,
    );
    let variant = crate::game::layouts::DaPlBase::at(actor as usize).unk_1454();
    let side = (variant & 0xFF) as usize;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side as u8);
    let speed = read_f32(R2_591C_HALF) * read_f32(G_SIDE_TABLE_8042B840 + side * 4);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(speed);
    if crate::game::layouts::DaPlBase::at(actor as usize).powerup() == 3 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(R2_56FC_4_2));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(R2_5868_FIVE));
    }
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(read_f32(R2_781C_NEG4));
    platform::call1(FUN_8004C560, actor as u32);
    let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
}

/// May the player go through a door now?
///
/// Four conditions must hold: slot `+0x128` returns non-zero,
/// `0x8005E890(+0xEA4)` returns non-zero, the `+0x1418` sub-object reports
/// `0x8035476C` through its two virtual slots, bit `0` of `+0x10DC` is set, and
/// the integer part of the height `+0xB0` has zero low four bits.
///
/// # Original
/// - Ghidra: `FUN_8013F100` at `0x8013F100` (188 bytes)
/// - Symbol: `dAcPy_c::isDoorDemoEnable()`
/// - Evidence: `work/ghidra/main-gb/export/8013f100_FUN_8013f100.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when all conditions hold, `0` otherwise.
///
/// # Side effects
/// Three virtual calls and one external call.
///
/// # Safety
/// `actor` must be live and `actor+0x1418` must hold a valid vtable.
///
/// # Confidence
/// high - all five tests and the data word are explicit; the height test keeps
/// the float-to-integer truncation of the original.
pub unsafe fn wm_landing_gate_passed(actor: usize) -> u32 {
    if vcall60_0(actor, 0x128) == 0 {
        return 0;
    }
    if platform::call1(FUN_8005E890, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    let sub = actor + 0x1418;
    let sub_vtable = DAcPyCSub::at(sub as usize).unk_0() as usize;
    let get_port = DAcPyCSubVtable::at(sub_vtable).unk_28() as usize;
    let port = platform::call1(get_port, sub as u32) as usize;
    let port_vtable = DAcPyCPort::at(port).unk_0() as usize;
    let compare = DAcPyCPortVtable::at(port_vtable).unk_10() as usize;
    if platform::call2(compare, port as u32, G_8035476C as u32) == 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_10dc() & 1 == 0 {
        return 0;
    }
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() as i32 as u32 & 0xF != 0 {
        return 0;
    }
    1
}
/// Enters action state `3` with controller sound `0x89`.
///
/// Sets the `0x80` bit of `controller+0x17C`, sends sound `0x89` with the
/// [`G_80371438`] sample and two zeroes, sends `0.0` through slot `+0x84`,
/// refreshes `+0x102` through slot `+0x444` with the facing byte at `+0x348`,
/// mirrors that byte to `+0x27CC`, and writes state `3` to `+0x14A4`.
///
/// # Original
/// - Ghidra: `FUN_8013A920` at `0x8013A920` (168 bytes)
/// - Symbol: `dAcPy_c::setCarryPlayerMode_Fire()`
/// - Evidence: `work/ghidra/main-gb/export/8013a920_FUN_8013a920.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ors `controller+0x17C`, two controller virtual calls, one actor virtual
/// call, and three field writes.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// high - every store and both sound arguments are explicit.
pub unsafe fn d_ac_py_set_carry_player_mode_fire(actor: usize) {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    DPyMdlBase::at(controller).set_unk_17c(DPyMdlBase::at(controller).unk_17c() | 0x80);
    let zero = read_f32(R2_5928_ZERO) as f64;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371438) as f64,
        zero,
        zero,
        0x89,
    );
    vcall_f64(controller, 0x84, zero);
    let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_27cc(crate::game::layouts::DActor::at(actor as usize).facing());
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(3);
}

/// Enters action state `1` with controller sound `0x15`.
///
/// Sets the `0x80` bit of `controller+0x17C`, sends sound `0x15` with the
/// `3.0` sample and two zeroes, writes state `1` to `+0x14A4`, and sets
/// status bit `0x51`.
///
/// # Original
/// - Ghidra: `FUN_8013A9D0` at `0x8013A9D0` (112 bytes)
/// - Symbol: `dAcPy_c::setCarryPlayerMode_Crouch()`
/// - Evidence: `work/ghidra/main-gb/export/8013a9d0_FUN_8013a9d0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ors `controller+0x17C`, one controller virtual call, one field write and
/// one status-word update.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - both sound arguments and the bit id are explicit.
pub unsafe fn d_ac_py_set_carry_player_mode_crouch(actor: usize) {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    DPyMdlBase::at(controller).set_unk_17c(DPyMdlBase::at(controller).unk_17c() | 0x80);
    let zero = read_f32(R2_5928_ZERO) as f64;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(R2_5904_THREE) as f64,
        zero,
        zero,
        0x15,
    );
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(1);
    platform::call2(FUN_80056C70, actor as u32, 0x51);
}

/// Sets status bit `0x2B` when `0x51` is clear.
///
/// # Original
/// - Ghidra: `FUN_8013AA40` at `0x8013AA40` (68 bytes)
/// - Symbol: `dAcPy_c::initRideSpinMove()`
/// - Evidence: `work/ghidra/main-gb/export/8013aa40_FUN_8013aa40.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one status-word update through `0x80056C70`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the single test and bit id are explicit.
pub unsafe fn d_ac_py_init_ride_spin_move(actor: usize) {
    if platform::call2(FUN_80056CF0, actor as u32, 0x51) == 0 {
        platform::call2(FUN_80056C70, actor as u32, 0x2B);
    }
}

/// Clears status bit `0x2B`.
///
/// # Original
/// - Ghidra: `FUN_8013AA90` at `0x8013AA90` (8 bytes)
/// - Symbol: `dAcPy_c::endRideSpinMove()`
/// - Evidence: `work/ghidra/main-gb/export/8013aa90_FUN_8013aa90.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One status-word update through `0x80056CB0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the single call is the whole body.
pub unsafe fn d_ac_py_end_ride_spin_move(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x2B);
}

/// Returns the actor linked through `+0x1008` when bit `0x45` is set.
///
/// Returns `0` when `0x80056CF0(actor, 0x45)` is zero, otherwise resolves the
/// `+0x1008` handle through `0x80162D00`.
///
/// # Original
/// - Ghidra: `FUN_8013AAA0` at `0x8013AAA0` (72 bytes)
/// - Symbol: `dAcPy_c::getRidePlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8013aaa0_FUN_8013aaa0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// The linked actor pointer, or `0`.
///
/// # Side effects
/// Only the flag test and the resolver call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both branches are explicit.
pub unsafe fn d_ac_py_get_ride_player(actor: usize) -> u32 {
    if platform::call2(FUN_80056CF0, actor as u32, 0x45) == 0 {
        return 0;
    }
    platform::call1(FUN_80162D00, crate::game::layouts::DaPlBase::at(actor as usize).unk_1008())
}

/// Copies the linked actor's position into `actor` and eases `+0xB0`.
///
/// When [`FUN_80139950`] resolves a target, reads the target's transform
/// through `0x80056E30` slot `+0x50`, builds the base through `0x801C0BD0`
/// and composes it through `0x801C0540`, extracts the second word through
/// `0x8016F130`, then sets `+0xAC` from the target, `+0xB0` to that word
/// minus `8.0`, and `+0x348` from the target.
///
/// # Original
/// - Ghidra: `FUN_8013AAF0` at `0x8013AAF0` (172 bytes)
/// - Symbol: `dAcPy_c::setYoshiBackPos()`
/// - Evidence: `work/ghidra/main-gb/export/8013aaf0_FUN_8013aaf0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0x348`; runs the three transform helpers
/// and one virtual call.
///
/// # Safety
/// `actor` must be live; the `0x80056E30` object and the stack buffers must
/// be valid.
///
/// # Confidence
/// medium - Ghidra prints `FUN_80139950()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly.
pub unsafe fn d_ac_py_set_yoshi_back_pos(actor: usize) {
    let target = platform::call1(FUN_80139950, actor as u32) as usize;
    if target == 0 {
        return;
    }
    // observed: `r3` is still the target at `bl 0x80056E30`.
    let obj = platform::call1(FUN_80056E30, target as u32) as usize;
    let mut buf_a = crate::platform::GuestLocal::new( [0u8; 48]);
    let buf_a_ptr = buf_a.as_mut_ptr() as u32;
    vcall2(obj, 0x50, buf_a_ptr, 8);
    let mut buf_b = crate::platform::GuestLocal::new( [0u8; 48]);
    let buf_b_ptr = buf_b.as_mut_ptr() as u32;
    let zero = read_f32(R2_5928_ZERO) as f64;
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        zero,
        read_f32(R2_5730_WORD) as f64,
        zero,
        buf_b_ptr,
    );
    platform::call3(FUN_801C0540, buf_a_ptr, buf_b_ptr, buf_a_ptr);
    let mut out = crate::platform::GuestLocal::new( [0u8; 12]);
    let out_ptr = out.as_mut_ptr() as u32;
    platform::call2(FUN_8016F130, buf_a_ptr, out_ptr);
    let height = platform::read_f32(out_ptr as usize + 4);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(DBaseActor::at(target).pos().x());
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(height - read_f32(R2_58D0_EIGHT));
    crate::game::layouts::DActor::at(actor as usize).set_facing(DActor::at(target).facing());
}

/// Copies the `0x8013AAA0` link target's position vectors into the actor.
///
/// Reads three words through `0x8012DFB0`, mirrors them into `+0xB8..+0xC0`
/// and `+0xAC..+0xB4` (keeping the actor's own `+0xB4` in the third slot),
/// and, when bit `0x97` is set, copies the target's facing byte and adds the
/// target's spin timer to the angle word.
///
/// # Original
/// - Ghidra: `FUN_8013ABA0` at `0x8013ABA0` (172 bytes)
/// - Symbol: `dAcPy_c::setPlayerHandPos()`
/// - Evidence: `work/ghidra/main-gb/export/8013aba0_FUN_8013aba0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC..+0xC0`, maybe `+0x348` and `+0x102`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_8013AAA0()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly and calls the
/// `d_ac_py_get_ride_player` body directly.
pub unsafe fn d_ac_py_set_player_hand_pos(actor: usize) {
    let target = d_ac_py_get_ride_player(actor) as usize;
    if target == 0 {
        return;
    }
    let mut vec = crate::platform::GuestLocal::new( [0u8; 12]);
    let vec_ptr = vec.as_mut_ptr() as u32;
    platform::call2(FUN_8012DFB0, vec_ptr, target as u32);
    let old_b4 = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();
    crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().set_x(f32::from_bits(platform::read_u32(vec_ptr as usize)));
    crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().set_y(f32::from_bits(ActUnk8013aba0VecPtrArr::at(vec_ptr as usize).unk_4()));
    crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().set_z(f32::from_bits(old_b4));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(vec_ptr as usize)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(ActUnk8013aba0VecPtrArr::at(vec_ptr as usize).unk_4()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(old_b4));
    if platform::call2(FUN_80056CF0, actor as u32, 0x97) != 0 {
        crate::game::layouts::DActor::at(actor as usize).set_facing(DActor::at(target).facing());
        let timer = wm_spin_timer_value(target) as i16;
        let angle = DBaseActor::at(target).angle().y();
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((angle + timer) as u16) as i16);
    }
}

/// Enters the `+0x368` link state and seeds the velocity fields.
///
/// Runs `0x8012E5A0` and `0x801474F0`, sets bits
/// `0x97`/`0xAA`/`0x7A`/`0x7E`/`0x81`/`0xC8`, calls `0x8013B0B0(actor, 0)`
/// when the `+0x368` handle does not resolve, sets bit `0xCA`, sends
/// controller sound `0x75`, zeroes `+0x10C`/`+0x114`/`+0xEC` and clears
/// `+0x2770`.
///
/// # Original
/// - Ghidra: `FUN_8013B230` at `0x8013B230` (232 bytes)
/// - Symbol: `dAcPy_c::initializeState_PlayerEat()`
/// - Evidence: `work/ghidra/main-gb/export/8013b230_FUN_8013b230.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six status-word updates, two absolute calls, one controller virtual call
/// and four field writes.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_8012E5A0()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly.
pub unsafe fn d_ac_py_initialize_state_player_eat(actor: usize) {
    platform::call1(FUN_8012E5A0, actor as u32);
    platform::call1(FUN_801474F0, actor as u32);
    platform::call2(FUN_80056C70, actor as u32, 0x97);
    platform::call2(FUN_80056C70, actor as u32, 0xAA);
    platform::call2(FUN_80056C70, actor as u32, 0x7A);
    platform::call2(FUN_80056C70, actor as u32, 0x7E);
    platform::call2(FUN_80056C70, actor as u32, 0x81);
    platform::call2(FUN_80056C70, actor as u32, 200);
    if platform::call1(FUN_80162D00, crate::game::layouts::DActor::at(actor as usize).unk_368()) == 0 {
        platform::call2(FUN_8013B0B0, actor as u32, 0);
    }
    platform::call2(FUN_80056C70, actor as u32, 0xCA);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371348) as f64,
        read_f32(G_8037134C) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x75,
    );
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2770(0);
}

/// Clears the `+0x368` link and eight status bits, then closes the update.
///
/// # Original
/// - Ghidra: `FUN_8013B320` at `0x8013B320` (164 bytes)
/// - Symbol: `dAcPy_c::finalizeState_PlayerEat()`
/// - Evidence: `work/ghidra/main-gb/export/8013b320_FUN_8013b320.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two field writes, nine status-word updates and one absolute call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every bit id and both stores are explicit.
pub unsafe fn d_ac_py_finalize_state_player_eat(actor: usize) {
    crate::game::layouts::DActor::at(actor as usize).set_unk_36c(0);
    crate::game::layouts::DActor::at(actor as usize).set_unk_368(0);
    platform::call2(FUN_80056CB0, actor as u32, 0x97);
    platform::call2(FUN_80056CB0, actor as u32, 0xAA);
    platform::call2(FUN_80056CB0, actor as u32, 0x7A);
    platform::call2(FUN_80056CB0, actor as u32, 0x7E);
    platform::call2(FUN_80056CB0, actor as u32, 0x81);
    platform::call2(FUN_80056CB0, actor as u32, 0xBB);
    platform::call2(FUN_80056CB0, actor as u32, 200);
    platform::call2(FUN_80056CB0, actor as u32, 0xC9);
    platform::call2(FUN_80056CB0, actor as u32, 0xCA);
    platform::call1(FUN_80055D00, actor as u32);
}

/// Decrements `+0x14AC` and confirms the `+0x368` link target.
///
/// When the handle does not resolve, posts [`G_80375C6C`] with argument `0`.
/// Otherwise decrements `+0x14AC` when non-zero and, when `0x8005E780` and
/// `0x8014EEF0` both succeed, writes `1` to `+0x2770`.
///
/// # Original
/// - Ghidra: `FUN_8013B3D0` at `0x8013B3D0` (168 bytes)
/// - Symbol: `dAcPy_c::executeState_PlayerEat()`
/// - Evidence: `work/ghidra/main-gb/export/8013b3d0_FUN_8013b3d0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call or two absolute calls and the `+0x14AC`/`+0x2770`
/// writes.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the branch structure and both callees are explicit.
pub unsafe fn d_ac_py_execute_state_player_eat(actor: usize) {
    let target = platform::call1(FUN_80162D00, crate::game::layouts::DActor::at(actor as usize).unk_368());
    if target == 0 {
        vcall60_2(actor, 0x294, G_80375C6C as u32, 0);
        return;
    }
    let timer = crate::game::layouts::DaPlBase::at(actor as usize).unk_14ac();
    if timer != 0 {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14ac(timer.wrapping_sub(1));
    }
    if platform::call1(FUN_8005E780, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        if platform::call2(FUN_8014EEF0, target, actor as u32) != 0 {
            crate::game::layouts::DAcPy::at(actor as usize).set_unk_2770(1);
        }
    }
}

/// Sets `+0x36D` when the actor is idle.
///
/// Clears `+0x36D`, then sets it to `1` only when `0x8004DD00` returns
/// zero, slot `+0x120` returns zero, `+0x1074`/`+0x1078`/`+0x2A84` are
/// zero, and bits `0xB9`/`4`/`6`/`8` are all clear.
///
/// # Original
/// - Ghidra: `FUN_8013B480` at `0x8013B480` (208 bytes)
/// - Symbol: `dAcPy_c::setPlayerEatReact()`
/// - Evidence: `work/ghidra/main-gb/export/8013b480_FUN_8013b480.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x36D`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_8004DD00()` without its argument; the Rust
/// keeps the call as printed.
pub unsafe fn d_ac_py_set_player_eat_react(actor: usize) {
    crate::game::layouts::DActor::at(actor as usize).set_unk_36d(0);
    let idle = platform::call1(FUN_8004DD00, actor as u32);
    if idle != 0 {
        return;
    }
    if vcall60_0(actor, 0x120) != 0 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1074() != 0 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1078() != 0 {
        return;
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_2a84() != 0 {
        return;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 0xB9) != 0 {
        return;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 4) != 0 {
        return;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 6) != 0 {
        return;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 8) != 0 {
        return;
    }
    crate::game::layouts::DActor::at(actor as usize).set_unk_36d(1);
}

/// Claims the `+0x1008` link slot when free.
///
/// Returns `true` and posts [`G_803765F0`] only when `+0x1008` is `0`;
/// otherwise returns `false` without touching the slot.
///
/// # Original
/// - Ghidra: `FUN_8013B550` at `0x8013B550` (88 bytes)
/// - Symbol: `dAcPy_c::setRideJrCrown(const dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8013b550_FUN_8013b550.c`
///
/// # Arguments
/// * `actor` - player.
/// * `src` - pointer to the handle word to store.
///
/// # Returns
/// `true` when the slot was free and is now claimed.
///
/// # Side effects
/// Writes `+0x1008` and posts one virtual event when free.
///
/// # Safety
/// `actor` and `src` must be live.
///
/// # Confidence
/// high - the test, store and event are explicit.
pub unsafe fn d_ac_py_set_ride_jr_crown(actor: usize, src: usize) -> bool {
    let free = crate::game::layouts::DaPlBase::at(actor as usize).unk_1008() == 0;
    if free {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1008(DAcPyCSrc::at(src).unk_0());
        vcall60_2(actor, 0x294, G_803765F0 as u32, 0);
    }
    free
}

/// Copies twelve words into `+0x2798` when bit `0x4F` is set.
///
/// # Original
/// - Ghidra: `FUN_8013B610` at `0x8013B610` (164 bytes)
/// - Symbol: `dAcPy_c::setRideJrCrownMtx(const mMtx_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8013b610_FUN_8013b610.c`
///
/// # Arguments
/// * `actor` - player.
/// * `src` - pointer to twelve words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes twelve words starting at `+0x2798`.
///
/// # Safety
/// `actor` and `src` must be live and `src` must hold twelve readable words.
///
/// # Confidence
/// high - the gate and all twelve stores are explicit.
pub unsafe fn d_ac_py_set_ride_jr_crown_mtx(actor: usize, src: usize) {
    if platform::call2(FUN_80056CF0, actor as u32, 0x4F) == 0 {
        return;
    }
    for i in 0..12 {
        ActUnk8013b610ActorArr::at(actor).set_arr_2798_x4(i, platform::read_u32(src + i * 4));
    }
}

/// Extracts the `+0x2798` record into `+0xAC` when bit `0x4F` is set.
///
/// # Original
/// - Ghidra: `FUN_8013B6C0` at `0x8013B6C0` (68 bytes)
/// - Symbol: `dAcPy_c::setJrCrownPos()`
/// - Evidence: `work/ghidra/main-gb/export/8013b6c0_FUN_8013b6c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only the extraction call `0x8016F130`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate and the call are explicit.
pub unsafe fn d_ac_py_set_jr_crown_pos(actor: usize) {
    if platform::call2(FUN_80056CF0, actor as u32, 0x4F) != 0 {
        platform::call2(FUN_8016F130, (actor + 0x2798) as u32, (actor + 0xAC) as u32);
    }
}

/// Enters the `0x4F` slot state with controller sound `0x9F`.
///
/// Runs `0x8012E5A0`, sets bits `0x4F`/`0x7E`/`0x93`/`0x4D`, zeroes
/// `+0x114`/`+0x10C`/`+0x110`, sends sound `0x9F` with the two BSS words,
/// and ors bit `4` into `+0x30C`.
///
/// # Original
/// - Ghidra: `FUN_8013B7A0` at `0x8013B7A0` (160 bytes)
/// - Symbol: `dAcPy_c::initializeState_JrCrown()`
/// - Evidence: `work/ghidra/main-gb/export/8013b7a0_FUN_8013b7a0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four status-word updates, one controller virtual call and four field
/// writes.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_8012E5A0()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly.
pub unsafe fn d_ac_py_initialize_state_jr_crown(actor: usize) {
    platform::call1(FUN_8012E5A0, actor as u32);
    platform::call2(FUN_80056C70, actor as u32, 0x4F);
    platform::call2(FUN_80056C70, actor as u32, 0x7E);
    platform::call2(FUN_80056C70, actor as u32, 0x93);
    platform::call2(FUN_80056C70, actor as u32, 0x4D);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(f32::from_bits(zero));
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371540) as f64,
        read_f32(G_80371544) as f64,
        0x9F,
    );
    crate::game::layouts::DActor::at(actor as usize).rc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).rc().unk_30() | 4);
}

/// Clears the `0x4F` slot and the `+0x1008` link.
///
/// Clears bits `0x4F`/`0x50`/`0x7E`/`0x93`/`0x4D`, zeroes `+0x1008`, and
/// clears bit `4` of `+0x30C`.
///
/// # Original
/// - Ghidra: `FUN_8013B840` at `0x8013B840` (116 bytes)
/// - Symbol: `dAcPy_c::finalizeState_JrCrown()`
/// - Evidence: `work/ghidra/main-gb/export/8013b840_FUN_8013b840.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five status-word updates and two field writes.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every bit id and both stores are explicit.
pub unsafe fn d_ac_py_finalize_state_jr_crown(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x4F);
    platform::call2(FUN_80056CB0, actor as u32, 0x50);
    platform::call2(FUN_80056CB0, actor as u32, 0x7E);
    platform::call2(FUN_80056CB0, actor as u32, 0x93);
    platform::call2(FUN_80056CB0, actor as u32, 0x4D);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1008(0);
    crate::game::layouts::DActor::at(actor as usize).rc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).rc().unk_30() & 0xFB);
}

/// Advances the `0x4F` slot state machine driven by `+0x14A4`.
///
/// State `0` clears bit `0x50`. State `1` waits for `0x80137B20` to return
/// zero, then sends slot `+0x450` with `(0, 1)` and enters state `2`. State
/// `2` returns to state `0` and sends controller sound `0x9F` with a zero
/// third sample.
///
/// # Original
/// - Ghidra: `FUN_8013B8C0` at `0x8013B8C0` (188 bytes)
/// - Symbol: `dAcPy_c::executeState_JrCrown()`
/// - Evidence: `work/ghidra/main-gb/export/8013b8c0_FUN_8013b8c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One absolute call, one virtual call or one controller virtual call, and
/// the state write.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_80137B20()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly.
pub unsafe fn d_ac_py_execute_state_jr_crown(actor: usize) {
    let state = crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4();
    if state == 0 {
        platform::call2(FUN_80056CB0, actor as u32, 0x50);
    } else if state == 1 {
        if platform::call1(FUN_80137B20, actor as u32) == 0 {
            vcall60_2(actor, 0x450, 0, 1);
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(2);
        }
    } else if state == 2 {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
        let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_80371540) as f64,
            read_f32(G_80371544) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x9F,
        );
    }
}

/// Restarts the `0x4F` slot in state `1`.
///
/// Sets bit `0x50`, runs `0x80137A90`, and writes `1` to `+0x14A4`.
///
/// # Original
/// - Ghidra: `FUN_8013B980` at `0x8013B980` (64 bytes)
/// - Symbol: `dAcPy_c::setJrCrownElecDamage()`
/// - Evidence: `work/ghidra/main-gb/export/8013b980_FUN_8013b980.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One status-word update, one absolute call and one field write.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - Ghidra prints `FUN_80137A90()` without its argument; the actor is
/// still in `r3`, so the Rust passes `actor` explicitly.
pub unsafe fn d_ac_py_set_jr_crown_elec_damage(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x50);
    platform::call1(FUN_80137A90, actor as u32);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(1);
}

/// Tests whether the player's skill gate is open.
///
/// Returns `0` unless `0x8005E690(+0xEA4)` and slot `+0x3C8` both allow it,
/// then checks the player variant: variant `2` uses `0x8011AF20`, variants
/// `5..6` use `0x801245C0`, with the player byte at `+0x38D` as the first
/// argument and `0` as the second.
///
/// # Original
/// - Ghidra: `FUN_8013B9C0` at `0x8013B9C0` (184 bytes)
/// - Symbol: `dAcPy_c::checkSetFireBall()`
/// - Evidence: `work/ghidra/main-gb/export/8013b9c0_FUN_8013b9c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when the gate passes, otherwise `0`.
///
/// # Side effects
/// Only the three reads and two absolute calls.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both variant branches and the unsigned range check are explicit.
pub unsafe fn d_ac_py_check_set_fire_ball(actor: usize) -> u32 {
    if platform::call1(FUN_8005E690, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if vcall60_0(actor, 0x3C8) != 0 {
        return 0;
    }
    let variant = crate::game::layouts::DaPlBase::at(actor as usize).powerup();
    let player = (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32;
    if variant == 2 {
        if platform::call2(FUN_8011AF20, player, 0) != 0 {
            return 1;
        }
    } else if variant.wrapping_sub(5) < 2 {
        if platform::call2(FUN_801245C0, player, 0) != 0 {
            return 1;
        }
    }
    0
}

/// Posts [`G_803760B0`] when the skill gate passes.
///
/// Returns `0` when bit `0x9E` is clear or [`d_ac_py_check_set_fire_ball`] fails; otherwise
/// posts the event with argument `0` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8013BA80` at `0x8013BA80` (116 bytes)
/// - Symbol: `dAcPy_c::setFireBallAction()`
/// - Evidence: `work/ghidra/main-gb/export/8013ba80_FUN_8013ba80.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when the event is posted, otherwise `0`.
///
/// # Side effects
/// At most one virtual event.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate and the event are explicit.
pub unsafe fn d_ac_py_set_fire_ball_action(actor: usize) -> u32 {
    if platform::call2(FUN_80056CF0, actor as u32, 0x9E) == 0 {
        return 0;
    }
    if d_ac_py_check_set_fire_ball(actor) == 0 {
        return 0;
    }
    vcall60_2(actor, 0x294, G_803760B0 as u32, 0);
    1
}

/// Enters the `0x8005E6F0` branch taken when flag `+0x10D4` bit `0` is set.
///
/// When `+0x10D4` bit `0` is clear or `0x8005E6F0(+0xEA4)` fails, returns `0`.
/// Otherwise runs `0x80145E90(actor, 1)` and `0x801275B0` when bit `0x4000`
/// is clear, or stores [`R2_7824_WORD`] to `+0xEC` when it is set, then runs
/// `0x80127F10` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8013BB00` at `0x8013BB00` (132 bytes)
/// - Symbol: `dAcPy_c::checkFireJump()`
/// - Evidence: `work/ghidra/main-gb/export/8013bb00_FUN_8013bb00.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when the branch is taken, otherwise `0`.
///
/// # Side effects
/// Two absolute calls, or one field write, plus `0x80127F10`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both sub-branches and the tail call are explicit.
pub unsafe fn d_ac_py_check_fire_jump(actor: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1 == 0 {
        return 0;
    }
    if platform::call1(FUN_8005E6F0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 0x4000 == 0 {
        wm_set_sound_by_mode(actor, 1);
        platform::call1(FUN_801275B0, actor as u32);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_7824_WORD)));
    }
    platform::call1(FUN_80127F10, actor as u32);
    1
}

/// Enters state `0` with controller sound `0x1E`.
///
/// Writes `0` to `+0x14A4`, sends sound `0x1E` with the two BSS words and a
/// zero, refreshes `+0x102` through slot `+0x444` with the facing byte,
/// mirrors that byte to `+0x27CC`, and sets bits `0xA0`/`0xA6`/`0x9F`.
///
/// # Original
/// - Ghidra: `FUN_8013BDD0` at `0x8013BDD0` (164 bytes)
/// - Symbol: `dAcPy_c::initializeState_Fire()`
/// - Evidence: `work/ghidra/main-gb/export/8013bdd0_FUN_8013bdd0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One controller virtual call, one actor virtual call, three status-word
/// updates and three field writes.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - every store, the sound id and the three bit ids are explicit.
pub unsafe fn d_ac_py_initialize_state_fire(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370F34) as f64,
        read_f32(G_80370F38) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x1E,
    );
    let angle = vcall60_1(actor, 0x444, crate::game::layouts::DActor::at(actor as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_27cc(crate::game::layouts::DActor::at(actor as usize).facing());
    platform::call2(FUN_80056C70, actor as u32, 0xA0);
    platform::call2(FUN_80056C70, actor as u32, 0xA6);
    platform::call2(FUN_80056C70, actor as u32, 0x9F);
}

/// Clears eight status bits.
///
/// Bits `0x9F`/`0xA0`/`0x8F`/`0x9B`/`0x9C`/`0x9D`/`0xA6`/`0xA1` are cleared
/// through `0x80056CB0`, in the original order.
///
/// # Original
/// - Ghidra: `FUN_8013BE80` at `0x8013BE80` (132 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Fire()`
/// - Evidence: `work/ghidra/main-gb/export/8013be80_FUN_8013be80.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight status-word updates.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - all eight ids are explicit.
pub unsafe fn d_ac_py_finalize_state_fire(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x9F);
    platform::call2(FUN_80056CB0, actor as u32, 0xA0);
    platform::call2(FUN_80056CB0, actor as u32, 0x8F);
    platform::call2(FUN_80056CB0, actor as u32, 0x9B);
    platform::call2(FUN_80056CB0, actor as u32, 0x9C);
    platform::call2(FUN_80056CB0, actor as u32, 0x9D);
    platform::call2(FUN_80056CB0, actor as u32, 0xA6);
    platform::call2(FUN_80056CB0, actor as u32, 0xA1);
}

/// Propagates the facing mirror through the `0x8012DBE0` chain.
///
/// When slot `+0x3C8` returns zero, runs the variant skill checks with
/// argument `1` and, on success, calls `0x8013BB90(actor, 1)`. Otherwise
/// resolves the chain head through `0x8012DBE0`, copies `+0x27CC` into it,
/// and recurses on that head.
///
/// # Original
/// - Ghidra: `FUN_8013C1B0` at `0x8013C1B0` (196 bytes)
/// - Symbol: `dAcPy_c::setSpinFireBall()`
/// - Evidence: `work/ghidra/main-gb/export/8013c1b0_FUN_8013c1b0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call, one absolute call, at most one `0x8013BB90` call, or
/// one chain copy plus the recursion.
///
/// # Safety
/// `actor` must be live; the chain head must be live when reached.
///
/// # Confidence
/// medium - Ghidra prints the recursive `FUN_8013C1B0()` without its
/// argument; the Rust recurses on the resolved head, which matches the
/// `+0x27CC` copy immediately before it.
pub unsafe fn d_ac_py_set_spin_fire_ball(actor: usize) {
    if vcall60_0(actor, 0x3C8) == 0 {
        let variant = crate::game::layouts::DaPlBase::at(actor as usize).powerup();
        let player = (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32;
        if variant == 2 {
            if platform::call2(FUN_8011AF20, player, 1) != 0 {
                platform::call2(FUN_8013BB90, actor as u32, 1);
            }
        } else if variant.wrapping_sub(5) < 2 {
            if platform::call2(FUN_801245C0, player, 1) != 0 {
                platform::call2(FUN_8013BB90, actor as u32, 1);
            }
        }
    } else {
        let head = platform::call1(FUN_8012DBE0, actor as u32) as usize;
        if head != 0 {
            DAcPy::at(head).set_unk_27cc(crate::game::layouts::DAcPy::at(actor as usize).unk_27cc());
            d_ac_py_set_spin_fire_ball(head);
        }
    }
}

/// Posts the `0x80376230` event when the `0x17CC` gate is armed.
///
/// Returns `0` and posts [`G_803762F0`] when bit `0x2C` is set or the
/// `+0x10D4` mask `0x18000000` is non-zero. Otherwise returns `0` unless
/// `+0x17CC == 1`; then notifies `0x800B3780` when `0x8012DC20` fails and the
/// `r13-0x5460` word is zero, posts [`G_80376230`] with argument `0` or `2`
/// depending on `+0x10D4` bit `0`, and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8013C280` at `0x8013C280` (256 bytes)
/// - Symbol: `dAcPy_c::setPropelAction()`
/// - Evidence: `work/ghidra/main-gb/export/8013c280_FUN_8013c280.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when the armed event is posted, otherwise `0`.
///
/// # Side effects
/// At most one virtual event and one absolute notify call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - all three tests and both event ids are explicit.
pub unsafe fn d_ac_py_set_propel_action(actor: usize) -> u32 {
    if platform::call2(FUN_80056CF0, actor as u32, 0x2C) != 0 {
        vcall60_2(actor, 0x294, G_803762F0 as u32, 0);
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 0x18000000 != 0 {
        vcall60_2(actor, 0x294, G_803762F0 as u32, 0);
        return 0;
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_17cc() != 1 {
        return 0;
    }
    let target = platform::call1(FUN_8012DC20, actor as u32);
    if target == 0 && platform::read_u32(SDA_5460_WORD) == 0 {
        let player = (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32;
        platform::call2(FUN_800B3780, player, 1);
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1 == 0 {
        vcall60_2(actor, 0x294, G_80376230 as u32, 0);
    } else {
        vcall60_2(actor, 0x294, G_80376230 as u32, 2);
    }
    1
}

/// Arms the `+0x17CC` halfword once.
///
/// Returns without writing when `+0x17CC` is non-zero; otherwise writes `1`.
///
/// # Original
/// - Ghidra: `FUN_8013C380` at `0x8013C380` (24 bytes)
/// - Symbol: `dAcPy_c::resetPropelFlyTime()`
/// - Evidence: `work/ghidra/main-gb/export/8013c380_FUN_8013c380.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one halfword store.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard and the store are the whole body.
pub unsafe fn d_ac_py_reset_propel_fly_time(actor: usize) {
    if crate::game::layouts::DAcPy::at(actor as usize).unk_17cc() != 0 {
        return;
    }
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17cc(1);
}

/// Clamps `+0x17C4` to `10` when bit `0x27` is set.
///
/// # Original
/// - Ghidra: `FUN_8013C3A0` at `0x8013C3A0` (76 bytes)
/// - Symbol: `dAcPy_c::clearPropelFlyUpTime()`
/// - Evidence: `work/ghidra/main-gb/export/8013c3a0_FUN_8013c3a0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one field write.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard, the signed compare and the store are explicit.
pub unsafe fn d_ac_py_clear_propel_fly_up_time(actor: usize) {
    if platform::call2(FUN_80056CF0, actor as u32, 0x27) != 0 {
        if (crate::game::layouts::DAcPy::at(actor as usize).unk_17c4() as i32) > 10 {
            crate::game::layouts::DAcPy::at(actor as usize).set_unk_17c4(10);
        }
    }
}
/// Spawns the two `0xE`/`0xB` mode effects with a shared scale vector.
///
/// Reads the actor's `+0xE8` slot, looks up a scale in the `0x802F4EB8` table,
/// builds a three-float vector from that scale, then for controller modes `0xB`
/// and `0xE`: fills a position through `0x800D5790`, overwrites its vertical
/// word with `+0xB0`, and submits it to `0x8008FB60`.
///
/// # Original
/// - Ghidra: `FUN_80134DE0` at `0x80134DE0` (228 bytes)
/// - Symbol: `dAcPy_c::setKaniCliffCatchEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80134de0_FUN_80134de0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `+0xE8` virtual call, two `0x800D5790` calls and two `0x8008FB60`
/// effect spawns.
///
/// # Safety
/// `actor`, its `+0x2A64` controller and the `r13 - 0x6308` table must be
/// readable through the entry selected by `+0x2048`.
///
/// # Confidence
/// medium - the calls and stores are literal; the effect-name table at
/// `r13 - 0x6308` and the `+0x2048` index are inferred from the call shape.
pub unsafe fn d_ac_py_set_kani_cliff_catch_effect(actor: usize) {
    let slot = vcall60_1(actor, 0xE8, 0xFFFF_FFFF);
    let scale = read_f32(G_802F4EB8 + (slot & 0xFF) as usize * 4);
    let mut vector = crate::platform::GuestLocal::at_frame(0x14, [0u8; 12]);
    write_f32(vector.as_mut_ptr() as usize, scale);
    write_f32(vector.as_mut_ptr() as usize + 4, scale);
    write_f32(vector.as_mut_ptr() as usize + 8, scale);
    let name = platform::read_u32(
        SDA_6308_TABLE + crate::game::layouts::DAcPy::at(actor as usize).unk_2048() as usize * 4,
    );
    let mut position = crate::platform::GuestLocal::at_frame(0x08, [0u8; 12]);
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        0xB,
    );
    platform::write_u32(position.as_mut_ptr() as usize + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::call6(
        FUN_8008FB60,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as i8) as i32 as u32,
        name,
        0,
        position.as_ptr() as u32,
        0,
        vector.as_ptr() as u32,
    );
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DAcPy::at(actor as usize).model(),
        position.as_mut_ptr() as u32,
        0xE,
    );
    platform::write_u32(position.as_mut_ptr() as usize + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::call6(
        FUN_8008FB60,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as i8) as i32 as u32,
        name,
        0,
        position.as_ptr() as u32,
        0,
        vector.as_ptr() as u32,
    );
}

/// Empty virtual hook.
///
/// # Original
/// - Ghidra: `FUN_80135180` at `0x80135180` (4 bytes)
/// - Symbol: `dAcPy_c::setKaniHangStartEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80135180_FUN_80135180.c`
///
/// # Arguments
/// * `_actor` - passed in `r3` by every caller; the empty body ignores it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None - the function consists only of `return`.
///
/// # Safety
/// Safe to call; it touches no memory.
///
/// # Confidence
/// high - the whole export is an empty body.
pub unsafe fn d_ac_py_set_kani_hang_start_effect(_actor: usize) {}
/// Stops horizontal motion and returns to action state `0`.
///
/// Clears the angle halfword `+0x102`, recomputes `+0x110` through
/// `0x80135070(actor, 1)`, then clamps `+0x10C` towards `+0x110`: it is set to
/// `+0x110` when the latter is zero, raised when it is below, and only lowered
/// when it is above.
///
/// # Original
/// - Ghidra: `FUN_80135190` at `0x80135190` (132 bytes)
/// - Symbol: `dAcPy_c::setKaniAction_Walk()`
/// - Evidence: `work/ghidra/main-gb/export/80135190_FUN_80135190.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102`, `+0x10C`, `+0x14A4` and calls `0x80135070`.
///
/// # Safety
/// `actor` must be live and writable through `+0x110`.
///
/// # Confidence
/// high - every comparison and store is literal.
pub unsafe fn d_ac_py_set_kani_action_walk(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    platform::call2(FUN_80135070, actor as u32, 1);
    let speed = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed_target();
    let zero = read_f32(R2_5928_ZERO);
    if speed == zero {
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(zero);
    } else if zero <= speed {
        if speed < crate::game::layouts::DBaseActor::at(actor as usize).forward_speed() {
            crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(speed);
        }
    } else if crate::game::layouts::DBaseActor::at(actor as usize).forward_speed() < speed {
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(speed);
    }
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
}

/// Enters action state `1` with controller sound `0x3E`.
///
/// Refreshes the controller state, flips the angle halfword to `0x8000`,
/// zeroes `+0x10C`, sends sound `0x3E`, posts event `0x22`, writes action
/// state `1` and raises status bit `0x38`.
///
/// # Original
/// - Ghidra: `FUN_80135220` at `0x80135220` (148 bytes)
/// - Symbol: `dAcPy_c::setKaniAction_Hang()`
/// - Evidence: `work/ghidra/main-gb/export/80135220_FUN_80135220.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8012E5A0`, one controller virtual call, one actor virtual call,
/// `0x80056C70`, and writes five fields.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// medium - the sound id and stores are literal; the two doubles come from
/// BSS words read at runtime, so their values are not fixed here.
pub unsafe fn d_ac_py_set_kani_action_hang(actor: usize) {
    platform::call1(FUN_8012E5A0, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0x8000 as u16) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(R2_5928_ZERO));
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let slot = platform::read_u32(platform::read_u32(controller) as usize + 0x5C) as usize;
    let apply = crate::platform::guest_fn!(slot, fn(f64, f64, f64, usize, u32));
    apply(
        read_f32(G_803710B4) as f64,
        read_f32(G_803710B8) as f64,
        read_f32(R2_5928_ZERO) as f64,
        controller,
        0x3E,
    );
    vcall60_2(actor, 0x434, 0x22, 0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(1);
    platform::call2(FUN_80056C70, actor as u32, 0x38);
}

/// Enters action state `2` with controller sound `0x46` and the `0xB`/`0xE`
/// effects.
///
/// # Original
/// - Ghidra: `FUN_801352C0` at `0x801352C0` (144 bytes)
/// - Symbol: `dAcPy_c::setKaniAction_JumpHang()`
/// - Evidence: `work/ghidra/main-gb/export/801352c0_FUN_801352c0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8012E5A0`, one controller virtual call, [`d_ac_py_set_kani_cliff_catch_effect`], one actor
/// virtual call, and writes `+0x102`, `+0x10C`, `+0x14A4`.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - all calls and stores are literal; the sound doubles are BSS words.
pub unsafe fn d_ac_py_set_kani_action_jump_hang(actor: usize) {
    platform::call1(FUN_8012E5A0, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0x8000 as u16) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(R2_5928_ZERO));
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let slot = platform::read_u32(platform::read_u32(controller) as usize + 0x5C) as usize;
    let apply = crate::platform::guest_fn!(slot, fn(f64, f64, f64, usize, u32));
    apply(
        read_f32(G_80371114) as f64,
        read_f32(G_80371118) as f64,
        0.0f64,
        controller,
        0x46,
    );
    crate::platform::in_frame(0x8013_4DE0, || d_ac_py_set_kani_cliff_catch_effect(actor));
    vcall60_2(actor, 0x434, 0x20, 0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(2);
}

/// Enters action state `4` with controller sound `0x40`.
///
/// # Original
/// - Ghidra: `FUN_80135350` at `0x80135350` (92 bytes)
/// - Symbol: `dAcPy_c::setKaniAction_HangFall()`
/// - Evidence: `work/ghidra/main-gb/export/80135350_FUN_80135350.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One controller virtual call and one store to `+0x14A4`.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the call and store are literal; the sound doubles are BSS words.
pub unsafe fn d_ac_py_set_kani_action_hang_fall(actor: usize) {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803710CC) as f64,
        read_f32(G_803710D0) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x40,
    );
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(4);
}

/// Advances to action state `5` with controller sound `0x3F` and event `0x21`.
///
/// # Original
/// - Ghidra: `FUN_801353B0` at `0x801353B0` (140 bytes)
/// - Symbol: `dAcPy_c::setKaniAction_HangUp()`
/// - Evidence: `work/ghidra/main-gb/export/801353b0_FUN_801353b0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8012E5A0`, [`d_ac_py_set_kani_hang_start_effect`], one controller virtual call, one actor
/// virtual call, and writes `+0x10C`, `+0x14A4`.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the calls and stores are literal; the sound doubles are BSS words.
pub unsafe fn d_ac_py_set_kani_action_hang_up(actor: usize) {
    platform::call1(FUN_8012E5A0, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(R2_5928_ZERO));
    d_ac_py_set_kani_hang_start_effect(actor);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803710C0) as f64,
        read_f32(G_803710C4) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x3F,
    );
    vcall60_2(actor, 0x434, 0x21, 0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(5);
}

/// Enters action state `2` with sound `0x46` and the `0xB`/`0xE` effects.
///
/// When bit `0x400` of `+0x10D8` is set, `+0x2048` is raised to `1` first.
/// The controller call then uses three doubles (the first from BSS, the other
/// two zero).
///
/// # Original
/// - Ghidra: `FUN_80135440` at `0x80135440` (140 bytes)
/// - Symbol: `dAcPy_c::setKaniAction_HangHand()`
/// - Evidence: `work/ghidra/main-gb/export/80135440_FUN_80135440.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8012E5A0`, one controller virtual call, [`d_ac_py_set_kani_cliff_catch_effect`], and
/// writes `+0x2048`, `+0x102`, `+0x10C`, `+0x14A4`.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the branch and stores are literal; the sound doubles are BSS words.
pub unsafe fn d_ac_py_set_kani_action_hang_hand(actor: usize) {
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d8() & 0x400 != 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_2048(1);
    }
    platform::call1(FUN_8012E5A0, actor as u32);
    let zero = read_f32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0x8000 as u16) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(zero);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371114) as f64,
        zero as f64,
        zero as f64,
        0x46,
    );
    platform::call1(0x8013_4DE0, actor as u32);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(2);
}

/// Enters action state `6` with controller sound `0x40` and a `0.5` double.
///
/// # Original
/// - Ghidra: `FUN_801354D0` at `0x801354D0` (92 bytes)
/// - Symbol: `dAcPy_c::setKaniAction_HangUpVine()`
/// - Evidence: `work/ghidra/main-gb/export/801354d0_FUN_801354d0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8012E5A0`, one controller virtual call, and writes `+0x10C`,
/// `+0x14A4`.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - the three doubles are `0.5`, `0.0`, `0.0` from verified r2 constants.
pub unsafe fn d_ac_py_set_kani_action_hang_up_vine(actor: usize) {
    platform::call1(FUN_8012E5A0, actor as u32);
    let zero = read_f32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(zero);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(R2_591C_HALF) as f64,
        zero as f64,
        zero as f64,
        0x40,
    );
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(6);
}

/// Switches to action state `3` when the controller reports a landing.
///
/// Clears status bit `0x37`. If `0x80169020(controller + 0x28)` is non-zero it
/// calls [`d_ac_py_set_kani_hang_start_effect`], writes state `3`, sends sound `0x40` and clears bit
/// `0x38`.
///
/// # Original
/// - Ghidra: `FUN_80135720` at `0x80135720` (140 bytes)
/// - Symbol: `dAcPy_c::KaniAction_HangInit()`
/// - Evidence: `work/ghidra/main-gb/export/80135720_FUN_80135720.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two status-bit updates, one controller virtual call, one `0x80169020` call
/// and writes `+0x14A4`.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the bit ids and stores are literal; the sound doubles are BSS words.
pub unsafe fn d_ac_py_kani_action_hang_init(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x37);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    if platform::call1(FUN_80169020, (controller + 0x28) as u32) != 0 {
        d_ac_py_set_kani_hang_start_effect(actor);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(3);
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_803710CC) as f64,
            read_f32(R2_5928_ZERO) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x40,
        );
        platform::call2(FUN_80056CB0, actor as u32, 0x38);
    }
}

/// Updates the slide probes and chooses the next slide action.
///
/// # Original
/// - Ghidra: `FUN_80135C20` at `0x80135C20` (124 bytes)
/// - Symbol: `dAcPy_c::KaniAction_HangFall()`
/// - Evidence: `work/ghidra/main-gb/export/80135c20_FUN_80135c20.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears status bit `0x37`, calls the two GQR-based probes
/// (`0x80135810`, `0x801358E0`), then either `0x80135070(actor, 0)` plus a
/// `+0x10C` copy or [`d_ac_py_set_kani_action_jump_hang`].
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the branch tree is literal; the two probes are called by address
/// because their own exports need the GQR base.
pub unsafe fn d_ac_py_kani_action_hang_fall(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x37);
    if platform::call1(FUN_80135810, actor as u32) != 0 {
        return;
    }
    if platform::call1(FUN_801358E0, actor as u32) != 0 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1 == 0 {
        platform::call2(FUN_80135070, actor as u32, 0);
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(crate::game::layouts::DBaseActor::at(actor as usize).forward_speed_target());
    } else {
        d_ac_py_set_kani_action_jump_hang(actor);
    }
}

/// Posts slide sound `0x127`/`299` and event `0x1C`.
///
/// The sound depends on `+0x1DEC`: values `0` and `2` use `0x127`, any other
/// value uses `299` (`0x12B`).
///
/// # Original
/// - Ghidra: `FUN_80135E70` at `0x80135E70` (120 bytes)
/// - Symbol: `dAcPy_c::setCatchRopeSE()`
/// - Evidence: `work/ghidra/main-gb/export/80135e70_FUN_80135e70.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80057E70` and virtual slot `+0x434`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both sound ids and the virtual call are explicit.
pub unsafe fn d_ac_py_set_catch_rope_se(actor: usize) {
    let kind = crate::game::layouts::DAcPy::at(actor as usize).unk_1dec();
    if kind == 0 || kind == 2 {
        platform::call3(FUN_80057E70, actor as u32, 0x127, 0);
    } else {
        platform::call3(FUN_80057E70, actor as u32, 299, 0);
    }
    vcall60_2(actor, 0x434, 0x1C, 0);
}

/// Posts slide sound `300` or `0x128` depending on `+0x1DEC`.
///
/// # Original
/// - Ghidra: `FUN_80135EF0` at `0x80135EF0` (44 bytes)
/// - Symbol: `dAcPy_c::setClimbRopeSE()`
/// - Evidence: `work/ghidra/main-gb/export/80135ef0_FUN_80135ef0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80057E70` call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both sound ids are explicit.
pub unsafe fn d_ac_py_set_climb_rope_se(actor: usize) {
    let kind = crate::game::layouts::DAcPy::at(actor as usize).unk_1dec();
    if kind != 0 && kind != 2 {
        platform::call3(FUN_80057E70, actor as u32, 300, 0);
        return;
    }
    platform::call3(FUN_80057E70, actor as u32, 0x128, 0);
}

/// Posts slide sound `0x12D` or `0x129` depending on `+0x1DEC`.
///
/// # Original
/// - Ghidra: `FUN_80135F20` at `0x80135F20` (44 bytes)
/// - Symbol: `dAcPy_c::setSlideRopeSE()`
/// - Evidence: `work/ghidra/main-gb/export/80135f20_FUN_80135f20.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80057F60` call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both sound ids are explicit.
pub unsafe fn d_ac_py_set_slide_rope_se(actor: usize) {
    let kind = crate::game::layouts::DAcPy::at(actor as usize).unk_1dec();
    if kind != 0 && kind != 2 {
        platform::call3(FUN_80057F60, actor as u32, 0x12D, 0);
        return;
    }
    platform::call3(FUN_80057F60, actor as u32, 0x129, 0);
}

/// Posts slide sound `0xDD` when either ground threshold is met.
///
/// Tests `0x801690E0(10.0, controller + 0x28)` and then
/// `0x801690E0(30.0, controller + 0x28)`; if either is non-zero the sound is
/// posted.
///
/// # Original
/// - Ghidra: `FUN_80135F50` at `0x80135F50` (104 bytes)
/// - Symbol: `dAcPy_c::setRopeHasigoSE()`
/// - Evidence: `work/ghidra/main-gb/export/80135f50_FUN_80135f50.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two `0x801690E0` calls and one `0x80057E70` call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - both thresholds and the sound id are explicit.
pub unsafe fn d_ac_py_set_rope_hasigo_se(actor: usize) {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let probe = (controller + 0x28) as u32;
    if call_f64_u32(FUN_801690E0, read_f32(R2_5900_TEN) as f64, probe) != 0
        || call_f64_u32(FUN_801690E0, read_f32(R2_583C_THIRTY) as f64, probe) != 0
    {
        platform::call3(FUN_80057E70, actor as u32, 0xDD, 0);
    }
}

/// Releases the slide sub-object at `+0x14FC` and clears `+0x1529`.
///
/// # Original
/// - Ghidra: `FUN_80135FC0` at `0x80135FC0` (56 bytes)
/// - Symbol: `dAcPy_c::releasePoleCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80135fc0_FUN_80135fc0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800D2200` call and one byte store.
///
/// # Safety
/// `actor + 0x14FC` must be a live sub-object.
///
/// # Confidence
/// high - the call and store are literal.
pub unsafe fn d_ac_py_release_pole_check(actor: usize) {
    platform::call1(FUN_800D2200, (actor + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1529(0);
}

/// Tests the two slide attach gates and returns `1` when one fires.
///
/// # Original
/// - Ghidra: `FUN_80136000` at `0x80136000` (388 bytes)
/// - Symbol: `dAcPy_c::setTarzanRopeAction()`
/// - Evidence: `work/ghidra/main-gb/export/80136000_FUN_80136000.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when a gate posts an event, otherwise `0`.
///
/// # Side effects
/// May poll three virtual slots, call `0x80056CF0`, `0x800D1510`,
/// `0x8005E500` and [`d_ac_py_release_pole_check`], and posts `0x803764F0` with argument
/// `0`, `1` or `2`.
///
/// # Safety
/// `actor`, its controller and the object at `+0x1508` must be live.
///
/// # Confidence
/// medium - the guards and calls are literal; the `+0x1508` object's role is
/// inferred from the `+0x20` kind byte it exposes.
pub unsafe fn d_ac_py_set_tarzan_rope_action(actor: usize) -> u32 {
    if vcall60_0(actor, 0x3C8) != 0 || crate::game::layouts::DAcPy::at(actor as usize).unk_1de8() != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 0x9C) != 0
        && platform::call2(FUN_800D1510, (actor + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32, 0) != 0
    {
        let object = crate::game::layouts::DAcPy::at(actor as usize).unk_1508() as usize;
        if PlUnk1508::at(object).unk_20() != 3 {
            vcall60_2(actor, 0x294, G_803764F0 as u32, 0);
            return 1;
        }
        let inner = PlUnk1508::at(object).unk_28() as usize;
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y() < PlUnk1508Member28::at(inner).unk_4() {
            vcall60_2(actor, 0x294, G_803764F0 as u32, 1);
            return 1;
        }
        d_ac_py_release_pole_check(actor);
    }
    if platform::call2(FUN_80056CF0, actor as u32, 0xA3) != 0
        && platform::call1(FUN_8005E500, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        && platform::call2(FUN_800D1510, (actor + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32, 0) != 0
    {
        let object = crate::game::layouts::DAcPy::at(actor as usize).unk_1508() as usize;
        if PlUnk1508::at(object).unk_20() == 3 {
            vcall60_2(actor, 0x294, G_803764F0 as u32, 2);
            return 1;
        }
        d_ac_py_release_pole_check(actor);
    }
    0
}

/// Selects the slide approach pose and posts its sound.
///
/// Clears status bits `0x97`, `0x7F` and `0x36`, zeroes seven motion fields,
/// calls slot `+0x42C` with `400.0`, then branches on `+0x14A0`:
/// * `0` - refresh the angle from `0x80047520`, send sound `0x2B`, set
///   `+0x1DEC` from the `+0x1508` kind byte, enter state `0` and post sound
///   `0x127`;
/// * `1` - set angle `0x8000`, kind `2`, state `4` and post sound `0x127`;
/// * `2` - clear bit `0x36`, release `+0x14FC`, set angle `0x8000`, send sound
///   `0x3E`, post event `0x22`, set kind `2` and state `5`.
///
/// # Original
/// - Ghidra: `FUN_80136190` at `0x80136190` (428 bytes)
/// - Symbol: `dAcPy_c::initializeState_TarzanRope()`
/// - Evidence: `work/ghidra/main-gb/export/80136190_FUN_80136190.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven float stores, two virtual calls, one controller call, two sound
/// posts and three state writes.
///
/// # Safety
/// `actor`, its controller and the object at `+0x1508` must be live.
///
/// # Confidence
/// medium - the branch tree and stores are literal; the `+0x14A0` selector
/// and `+0x1508` kind byte are inferred from their comparisons.
pub unsafe fn d_ac_py_initialize_state_tarzan_rope(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x97);
    platform::call2(FUN_80056C70, actor as u32, 0x7F);
    platform::call2(FUN_80056C70, actor as u32, 0x36);
    let zero = read_f32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1df0(zero);
    vcall60_f64(actor, 0x42C, read_f32(R2_57A0_400) as f64);
    let selector = crate::game::layouts::DaPlBase::at(actor as usize).unk_14a0();
    if selector == 0 {
        let angle = platform::call2(
            FUN_80047520,
            actor as u32,
            crate::game::layouts::DActor::at(actor as usize).facing() as u32,
        ) as u16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle) as i16);
        let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_80370FD0) as f64,
            read_f32(G_80370FD4) as f64,
            zero as f64,
            0x2B,
        );
        let kind = crate::game::layouts::PlUnk1508::at(crate::game::layouts::DAcPy::at(actor as usize).unk_1508() as usize).unk_20();
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dec(if kind == 2 { 1 } else { 0 });
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
        d_ac_py_set_catch_rope_se(actor);
    } else if selector == 1 {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0x8000 as u16) as i16);
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dec(2);
        d_ac_py_set_tarzan_rope_action_hasigo_move(actor);
        d_ac_py_set_catch_rope_se(actor);
    } else if selector == 2 {
        platform::call2(FUN_80056CB0, actor as u32, 0x36);
        d_ac_py_release_pole_check(actor);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0x8000 as u16) as i16);
        let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_803710B4) as f64,
            read_f32(G_803710B8) as f64,
            zero as f64,
            0x3E,
        );
        vcall60_2(actor, 0x434, 0x22, 0);
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dec(2);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(5);
    }
}

/// Cancels the slide bits and zeroes the two `+0x2A6C`/`+0x2A70` words.
///
/// # Original
/// - Ghidra: `FUN_80136340` at `0x80136340` (124 bytes)
/// - Symbol: `dAcPy_c::finalizeState_TarzanRope()`
/// - Evidence: `work/ghidra/main-gb/export/80136340_FUN_80136340.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three status-bit clears, one `0x800D2200` call, one `+0x430` virtual call
/// and four field writes.
///
/// # Safety
/// `actor` and `+0x14FC` must be live.
///
/// # Confidence
/// high - every bit, store and call is explicit.
pub unsafe fn d_ac_py_finalize_state_tarzan_rope(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x97);
    platform::call2(FUN_80056CB0, actor as u32, 0x7F);
    platform::call2(FUN_80056CB0, actor as u32, 0x36);
    platform::call1(FUN_800D2200, (actor + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32);
    let zero = read_f32(R2_5928_ZERO);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a6c(zero);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a70(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    vcall60_0(actor, 0x430);
}

/// Ages the halfword position record and reports whether it is valid.
///
/// Copies `+0x1DDC` to `+0x1DDE`, samples `0x800D2270(+0x14FC)` into `+0x1DDC`,
/// copies `+0x1DD8` to `+0x1DDA`, and when the `+0x1508` kind byte is `1` or
/// `2` refreshes `+0x1DD8` from `target + 0x34 + index*2`.
///
/// # Original
/// - Ghidra: `FUN_80136650` at `0x80136650` (136 bytes)
/// - Symbol: `dAcPy_c::updateRopeAngle()`
/// - Evidence: `work/ghidra/main-gb/export/80136650_FUN_80136650.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when `+0x1DD8` was refreshed, otherwise `0`.
///
/// # Side effects
/// Four halfword writes and one `0x800D2270` call.
///
/// # Safety
/// `actor` and the object at `+0x1508` (when non-null) must be readable.
///
/// # Confidence
/// medium - the copies and the kind test are literal; the `+0x1508` role is
/// inferred from the same kind byte used by [`d_ac_py_set_tarzan_rope_action`].
pub unsafe fn d_ac_py_update_rope_angle(actor: usize) -> u32 {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dde(crate::game::layouts::DAcPy::at(actor as usize).unk_1ddc());
    let sample = platform::call1(FUN_800D2270, (actor + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32) as u16;
    let target = crate::game::layouts::DAcPy::at(actor as usize).unk_1508() as usize;
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1ddc(sample);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dda(crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8());
    if target == 0 {
        return 0;
    }
    let kind = PlUnk1508::at(target).unk_20();
    if kind != 1 && kind != 2 {
        return 0;
    }
    let index = (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32;
    let offset = index * 2 + 0x34;
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dd8(platform::read_u16(((target as u32).wrapping_add(offset as u32)) as usize));
    1
}

/// Sends controller sound `0x7E` and forces controller mode `1`.
///
/// # Original
/// - Ghidra: `FUN_801366E0` at `0x801366E0` (44 bytes)
/// - Symbol: `dAcPy_c::setRopeSwingAnm(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/801366e0_FUN_801366e0.c`
///
/// # Arguments
/// * `a` - first double forwarded to the controller.
/// * `b` - third double forwarded to the controller.
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `controller + 0x154` and issues one controller virtual call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - Ghidra reports an unrecovered jump table for the virtual call, but
/// the store and the five call arguments are literal.
pub unsafe fn d_ac_py_set_rope_swing_anm(a: f64, b: f64, actor: usize) {
    let controller = DAcPy::at(actor as usize).model() as usize;
    DPyMdlBase::at(controller).set_unk_154(1);
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        a,
        read_f32(R2_5900_TEN) as f64,
        b,
        0x7E,
    );
}

/// Starts a slide move when the two halfword positions cross.
///
/// Tests `0x802DE514(+0x1DD8) > 0x80` and `< 0x802DE514(+0x1DDA)`, then
/// requires the facing-scaled position to be non-negative. On success it sets
/// `+0x1DE4 = 1`, sends sound `0x7E` with a `1.0` double and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80136710` at `0x80136710` (200 bytes)
/// - Symbol: `dAcPy_c::checkStartSwingUp()`
/// - Evidence: `work/ghidra/main-gb/export/80136710_FUN_80136710.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when the move starts, otherwise `0`.
///
/// # Side effects
/// Up to two `0x802DE514` calls, one [`d_ac_py_set_rope_swing_anm`] call and one state write.
///
/// # Safety
/// `actor` and its controller must be live; `+0x348` must index the
/// `0x8042B840` side table.
///
/// # Confidence
/// high - the signed-to-float bias (`0x4330000080000000`) and the two
/// comparisons are literal.
pub unsafe fn d_ac_py_check_start_swing_up(actor: usize) -> u32 {
    let first = crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16;
    let converted = platform::call1(FUN_802DE514, first as i32 as u32) as i32;
    if converted > 0x80 {
        let second = platform::call1(
            FUN_802DE514,
            (crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32 as u32,
        ) as i32;
        if converted < second {
            let facing = crate::game::layouts::DActor::at(actor as usize).facing();
            let scaled = first as f32 * read_f32(G_SIDE_TABLE_8042B840 + facing as usize * 4);
            if read_f32(R2_5928_ZERO) <= scaled {
                crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(1);
                d_ac_py_set_rope_swing_anm(
                    read_f32(R2_58FC_ONE) as f64,
                    read_f32(R2_58FC_ONE) as f64,
                    actor,
                );
                return 1;
            }
        }
    }
    0
}

/// Starts the second slide move when the facing test succeeds.
///
/// Same two halfword comparisons as [`d_ac_py_check_start_swing_up`], but the facing-scaled
/// position must be non-positive and the `+0xEA4` state must also report the
/// opposite facing. On success it sets `+0x1DE4 = 7`, sends sound `0x7E` with
/// `1.0`/`64.0` doubles and returns `1`; otherwise it clears `+0x1DE4`.
///
/// # Original
/// - Ghidra: `FUN_801367E0` at `0x801367E0` (260 bytes)
/// - Symbol: `dAcPy_c::checkStartSwingDown()`
/// - Evidence: `work/ghidra/main-gb/export/801367e0_FUN_801367e0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `1` when the move starts, otherwise `0`.
///
/// # Side effects
/// Up to three `0x802DE514` calls, one `0x8005E7A0` call, one [`d_ac_py_set_rope_swing_anm`]
/// call and one or two state writes.
///
/// # Safety
/// `actor`, its controller and `+0xEA4` must be live.
///
/// # Confidence
/// high - the comparisons, the bias conversion and the stores are literal.
pub unsafe fn d_ac_py_check_start_swing_down(actor: usize) -> u32 {
    let first = crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16;
    let converted = platform::call1(FUN_802DE514, first as i32 as u32) as i32;
    if converted > 0x80 {
        let second = platform::call1(
            FUN_802DE514,
            (crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32 as u32,
        ) as i32;
        if converted < second {
            let facing = crate::game::layouts::DActor::at(actor as usize).facing();
            let scaled = first as f32 * read_f32(G_SIDE_TABLE_8042B840 + facing as usize * 4);
            if scaled <= read_f32(R2_5928_ZERO) {
                let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
                let mut opposite = false;
                if platform::call2(FUN_8005E7A0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, record.as_mut_ptr() as u32)
                    != 0
                    && record[0] != facing as u32
                {
                    opposite = true;
                }
                if opposite {
                    d_ac_py_set_rope_swing_anm(
                        read_f32(R2_58FC_ONE) as f64,
                        read_f32(R2_5764_64) as f64,
                        actor,
                    );
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(7);
                    return 1;
                }
                crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(0);
            }
        }
    }
    0
}

/// Runs the ten-case slide position state machine.
///
/// States `1`, `3`, `5`, `7` wait for a ground check at `32`, `64`, `86` and
/// `96` units; on success they zero the controller vertical speed and fall
/// through into the matching move state (`2`, `4`, `6`, `8`). The move states
/// start or continue the `0x7E` sound and advance to `3`, `10`, `9`. States
/// `9` and `10` retry [`d_ac_py_check_start_swing_up`], and a final state `0` sends sound
/// `0x2C`.
///
/// # Original
/// - Ghidra: `FUN_801368F0` at `0x801368F0` (616 bytes)
/// - Symbol: `dAcPy_c::updateRopeSwingAnm()`
/// - Evidence: `work/ghidra/main-gb/export/801368f0_FUN_801368f0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x801690E0`/`0x80169020` probes, up to three [`d_ac_py_set_rope_swing_anm`]
/// calls, one [`d_ac_py_check_start_swing_up`] call, one controller virtual call and several
/// `+0x1DE4` writes.
///
/// # Safety
/// `actor`, its controller and `+0xEA4` must be live.
///
/// # Confidence
/// medium - every case and fallthrough is literal; [`d_ac_py_set_rope_swing_anm`] is called
/// by raw body because its own export has an unrecovered jump-table warning.
pub unsafe fn d_ac_py_update_rope_swing_anm(actor: usize) {
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let probe = (controller + 0x28) as u32;
    if d_ac_py_update_rope_angle(actor) == 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(0);
    } else {
        let state = crate::game::layouts::DAcPy::at(actor as usize).unk_1de4();
        match state {
            0 => {
                d_ac_py_check_start_swing_up(actor);
            }
            1 => {
                if call_f64_u32(FUN_801690E0, read_f32(R2_5760_32) as f64, probe) != 0 {
                    vcall_f64(controller, 0x8C, read_f32(R2_5928_ZERO) as f64);
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(2);
                }
                // observed: case 1 falls through into case 2.
                if ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16) as i32) * ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32) < 1 {
                    d_ac_py_set_rope_swing_anm(
                        read_f32(R2_58FC_ONE) as f64,
                        read_f32(R2_5760_32) as f64,
                        actor,
                    );
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(3);
                }
            }
            2 => {
                if ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16) as i32) * ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32) < 1 {
                    d_ac_py_set_rope_swing_anm(
                        read_f32(R2_58FC_ONE) as f64,
                        read_f32(R2_5760_32) as f64,
                        actor,
                    );
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(3);
                }
            }
            3 => {
                if call_f64_u32(FUN_801690E0, read_f32(R2_5764_64) as f64, probe) != 0 {
                    vcall_f64(controller, 0x8C, read_f32(R2_5928_ZERO) as f64);
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(4);
                }
                // observed: case 3 falls through into case 4.
                d_ac_py_check_start_swing_down(actor);
            }
            4 => {
                d_ac_py_check_start_swing_down(actor);
            }
            5 => {
                if call_f64_u32(FUN_801690E0, read_f32(R2_5758_86) as f64, probe) != 0 {
                    vcall_f64(controller, 0x8C, read_f32(R2_5928_ZERO) as f64);
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(6);
                }
                // observed: case 5 falls through into case 6.
                if ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16) as i32) * ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32) < 1 {
                    d_ac_py_set_rope_swing_anm(
                        read_f32(R2_58B4_NEG0_5) as f64,
                        read_f32(R2_5758_86) as f64,
                        actor,
                    );
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(9);
                }
            }
            6 => {
                if ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16) as i32) * ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32) < 1 {
                    d_ac_py_set_rope_swing_anm(
                        read_f32(R2_58B4_NEG0_5) as f64,
                        read_f32(R2_5758_86) as f64,
                        actor,
                    );
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(9);
                }
            }
            7 => {
                if call_f64_u32(FUN_801690E0, read_f32(R2_575C_96) as f64, probe) != 0 {
                    vcall_f64(controller, 0x8C, read_f32(R2_5928_ZERO) as f64);
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(8);
                }
                // observed: case 7 falls through into case 8.
                if ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16) as i32) * ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32) < 1 {
                    d_ac_py_set_rope_swing_anm(
                        read_f32(R2_58FC_ONE) as f64,
                        read_f32(R2_575C_96) as f64,
                        actor,
                    );
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(10);
                }
            }
            8 => {
                if ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8() as i16) as i32) * ((crate::game::layouts::DAcPy::at(actor as usize).unk_1dda() as i16) as i32) < 1 {
                    d_ac_py_set_rope_swing_anm(
                        read_f32(R2_58FC_ONE) as f64,
                        read_f32(R2_575C_96) as f64,
                        actor,
                    );
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(10);
                }
            }
            9 => {
                if call_f64_u32(FUN_801690E0, read_f32(R2_5764_64) as f64, probe) != 0 {
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(0);
                }
                d_ac_py_check_start_swing_up(actor);
            }
            10 => {
                if platform::call1(FUN_80169020, probe) != 0 {
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(0);
                }
                d_ac_py_check_start_swing_up(actor);
            }
            _ => {}
        }
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_1de4() == 0 {
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_80370FDC) as f64,
            read_f32(R2_5900_TEN) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x2C,
        );
    }
}

/// Arms the slide state machine and clears its position history.
///
/// # Original
/// - Ghidra: `FUN_80136BB0` at `0x80136BB0` (88 bytes)
/// - Symbol: `dAcPy_c::setTarzanRopeActionWait()`
/// - Evidence: `work/ghidra/main-gb/export/80136bb0_FUN_80136bb0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`d_ac_py_update_rope_angle`] and writes `+0x14A4`, `+0x1DF0`, `+0x1DDE`, `+0x1DDA`,
/// `+0x1DE4`, `+0x1DE0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the stores are literal; the argument-less `FUN_80136650()` call in
/// the export still leaves the actor in `r3`.
pub unsafe fn d_ac_py_set_tarzan_rope_action_wait(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(1);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1df0(read_f32(R2_5928_ZERO));
    d_ac_py_update_rope_angle(actor);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dde(crate::game::layouts::DAcPy::at(actor as usize).unk_1ddc());
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dda(crate::game::layouts::DAcPy::at(actor as usize).unk_1dd8());
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de4(0);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1de0(0);
}

/// Enters action state `2` with controller sound `0x2D`.
///
/// # Original
/// - Ghidra: `FUN_80136C90` at `0x80136C90` (52 bytes)
/// - Symbol: `dAcPy_c::setTarzanRopeActionUp()`
/// - Evidence: `work/ghidra/main-gb/export/80136c90_FUN_80136c90.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store to `+0x14A4` and one controller virtual call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - Ghidra reports an unrecovered jump table for the virtual call, but
/// the store and the five call arguments are literal.
pub unsafe fn d_ac_py_set_tarzan_rope_action_up(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(2);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370FE8) as f64,
        read_f32(G_80370FEC) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x2D,
    );
}

/// Enters action state `3` with controller sound `0x2E`.
///
/// # Original
/// - Ghidra: `FUN_80136DD0` at `0x80136DD0` (52 bytes)
/// - Symbol: `dAcPy_c::setTarzanRopeActionDown()`
/// - Evidence: `work/ghidra/main-gb/export/80136dd0_FUN_80136dd0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store to `+0x14A4` and one controller virtual call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - same unrecovered jump-table warning as [`d_ac_py_set_tarzan_rope_action_up`], with the
/// store and all five call arguments literal.
pub unsafe fn d_ac_py_set_tarzan_rope_action_down(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(3);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370FF4) as f64,
        read_f32(G_80370FF8) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x2E,
    );
}

/// Enters action state `4`.
///
/// # Original
/// - Ghidra: `FUN_80136EA0` at `0x80136EA0` (12 bytes)
/// - Symbol: `dAcPy_c::setTarzanRopeActionHasigoMove()`
/// - Evidence: `work/ghidra/main-gb/export/80136ea0_FUN_80136ea0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store to `+0x14A4`.
///
/// # Safety
/// `actor + 0x14A4` must be writable.
///
/// # Confidence
/// high - a single literal store.
pub unsafe fn d_ac_py_set_tarzan_rope_action_hasigo_move(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(4);
}

/// Raises the actor onto the ground and enters action state `6`.
///
/// Copies `+0xAC`/`+0xB0`/`+0xB4` into a stack position, adds `8.0` plus the
/// value from `0x80132530` to the vertical component, probes the ground with
/// `0x800757B0`, and raises `+0xB0` when the probe reports a higher surface.
/// Then writes `+0x1538 = 10`, state `6`, clears `+0x1DF4`, sends sound `0x40`,
/// posts event `0x21`, clears bit `0x36` and releases `+0x14FC`.
///
/// # Original
/// - Ghidra: `FUN_80137130` at `0x80137130` (256 bytes)
/// - Symbol: `dAcPy_c::setTarzanRopeActionHasigoHangUp()`
/// - Evidence: `work/ghidra/main-gb/export/80137130_FUN_80137130.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls, one `0x80056CB0` clear, one ground probe and up to five
/// field writes.
///
/// # Safety
/// `actor`, its controller and the `0x800757B0` probe must be usable.
///
/// # Confidence
/// medium - the position layout and stores are literal; the `0x80132530` role
/// is inferred from its per-player height return.
pub unsafe fn d_ac_py_set_tarzan_rope_action_hasigo_hang_up(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    let z = crate::game::layouts::DBaseActor::at(actor as usize).pos().z();
    let lift = (read_f32(R2_58D0_EIGHT) as f64 + call_u32_f64(FUN_80132530, actor as u32)) as f32;
    write_f32(position.as_mut_ptr() as usize, x);
    write_f32(position.as_mut_ptr() as usize + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + lift);
    write_f32(position.as_mut_ptr() as usize + 8, z);
    let mut surface = crate::platform::GuestLocal::<f32>::new( 0f32);
    let hit = platform::call5(
        FUN_800757B0,
        position.as_ptr() as u32,
        ((surface.as_mut_ptr() as *mut f32)) as u32,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    if hit != 0 && crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < *surface {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(*surface);
    }
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1538(10);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(6);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1df4(0);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803710CC) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x40,
    );
    vcall60_2(actor, 0x434, 0x21, 0);
    platform::call2(FUN_80056CB0, actor as u32, 0x36);
    d_ac_py_release_pole_check(actor);
}

/// Advances the three-state landing hand-off.
///
/// State `0` sends sound `0x3F` and moves to `1`; state `1` waits for
/// `0x80169020(controller + 0x28)`, sends sound `0x3B`, zeroes `+0x102` and
/// moves to `2`; state `2` posts `0x80375C2C` with argument `1`.
///
/// # Original
/// - Ghidra: `FUN_80137230` at `0x80137230` (240 bytes)
/// - Symbol: `dAcPy_c::TarzanRopeActionHasigoHangUp()`
/// - Evidence: `work/ghidra/main-gb/export/80137230_FUN_80137230.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two controller virtual calls, one actor virtual call, one
/// `0x80169020` call and writes `+0x102`, `+0x1DF4`.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the states and calls are literal; the sound doubles are BSS words.
pub unsafe fn d_ac_py_tarzan_rope_action_hasigo_hang_up(actor: usize) {
    let state = crate::game::layouts::DAcPy::at(actor as usize).unk_1df4();
    if state == 0 {
        let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_803710C0) as f64,
            read_f32(G_803710C4) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x3F,
        );
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1df4(1);
    } else if state == 1 {
        let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
        if platform::call1(FUN_80169020, (controller + 0x28) as u32) != 0 {
            vcall_f64_f64_f64_u32(
                controller,
                0x5C,
                read_f32(G_80371090) as f64,
                read_f32(R2_5928_ZERO) as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x3B,
            );
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
            crate::game::layouts::DAcPy::at(actor as usize).set_unk_1df4(2);
        }
    } else if state == 2 {
        vcall60_2(actor, 0x294, 0x8037_5C2C, 1);
    }
}
/// Resets `+0xEC`, runs the shared landing helper and seeds `+0x2060`.
///
/// Stores the raw `r2 - 0x7824` word at `+0xEC`, calls the state helper
/// `0x80130500` with flag `1`, posts event `0x13E` through `0x80057E70` and
/// writes byte `0x14` at `+0x2060`.
///
/// # Original
/// - Ghidra: `FUN_80130BC0` at `0x80130BC0` (80 bytes)
/// - Symbol: `dAcPy_c::setWaterGroundJump()`
/// - Evidence: `work/ghidra/main-gb/export/80130bc0_FUN_80130bc0.c`
///
/// # Arguments
/// * `actor` - object owning the `+0xEC` speed, the `+0xEA4` event state and
///   the `+0x2060` timer byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word store, one byte store, one absolute call and one event post.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every store and call is literal; only the `r2 - 0x7824` word role is
/// marked unknown.
pub unsafe fn d_ac_py_set_water_ground_jump(actor: usize) {
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_7824_WORD)));
    platform::call2(FUN_80130500, actor as u32, 1);
    platform::call3(FUN_80057E70, actor as u32, 0x13E, 0);
    DAcPy::at(actor as usize).set_unk_2060(0x14);
}

/// Per-frame dispatch for the `+0x1090 == 5` variant of the same object.
///
/// When `+0x1090` is `5` the body calls [`d_ac_py_set_swim_action_penguin`] with flag `1`.
/// Otherwise it runs `0x80131990`, calls slot `+0x448`, and then either
/// finishes through `0x80130500` (no event pending), runs `0x80130A70` when
/// `+0x10D4` bit `0` set and slot `+0x390` reports idle, or runs
/// `0x80130340` and, when that returns `0`, [`d_ac_py_set_water_ground_jump`].
///
/// # Original
/// - Ghidra: `FUN_80130C10` at `0x80130C10` (196 bytes)
/// - Symbol: `dAcPy_c::SwimAction_Walk()`
/// - Evidence: `work/ghidra/main-gb/export/80130c10_FUN_80130c10.c`
///
/// # Arguments
/// * `actor` - object updated once per frame.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four absolute calls and two virtual calls, plus the writes performed
/// by the callees.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the branch tree is literal, but `0x80131990` is printed without
/// its argument and the callees are identified only by address.
pub unsafe fn d_ac_py_swim_action_walk(actor: usize) {
    // observed: the calls below set only r3 (r4 only where shown), so each one
    // sees the r4 the previous call left; the helpers are called by address.
    let call = |addr: usize, r3: u32, r4: Option<u32>| {
        match r4 {
            Some(r4) => platform::call_registers(addr, &[r3, r4], &[]),
            None => platform::call_registers(addr, &[r3], &[]),
        }
        .expect("swim walk call")
    };
    let slot = |offset: usize| {
        let vtable = platform::read_u32((actor as u32).wrapping_add(0x60) as usize);
        platform::read_u32(vtable.wrapping_add(offset as u32) as usize) as usize
    };
    if DaPlBase::at(actor as usize).powerup() == 5 {
        // `li r4,1` / `bl 0x80130DA0`.
        call(0x8013_0DA0, actor as u32, Some(1));
        return;
    }
    let r = call(FUN_80131990, actor as u32, None);
    let r = call(slot(0x448), actor as u32, Some(r.r4));
    let r = call(FUN_8005E6F0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, Some(r.r4));
    if r.r3 == 0 {
        if DaPlBase::at(actor as usize).flags_10d4() & 1 == 0 {
            call(FUN_80130500, actor as u32, Some(1));
        } else {
            let r = call(slot(0x390), actor as u32, Some(r.r4));
            if r.r3 == 0 {
                call(FUN_80130A70, actor as u32, Some(r.r4));
            }
        }
        return;
    }
    let r = call(FUN_80130340, actor as u32, Some(r.r4));
    if r.r3 == 0 {
        call(0x8013_0BC0, actor as u32, Some(r.r4));
    }
}

/// Starts the `+0x1A/0x22`-sound variant of the `+0x1090 == 5` mode.
///
/// Sets `+0x14A4 = 2` and clears `+0x2060`. When `+0x2058` is zero it asks the
/// `+0x1464` object (slot `+0x2C`) for a named child and, if the name at
/// `0x80375E2C` does not match, seeds `+0x2064` with `1.0f` when either speed
/// `+0x10C`/`+0xEC` exceeds `0.1f` (else `0.0f`), sets byte `+0x2061`, and
/// emits controller sound `0x22`: the first value is the word at `0x80370F64`,
/// and `flag == 1` selects the word at `0x80370F68` as the second value instead
/// of `0.0f`. When `+0x2058` is set, or the child is absent,
/// it clears `+0x2058`, emits the same sound, sets `+0x14A8 = 0xF` and clears
/// byte `+0x2061`.
///
/// # Original
/// - Ghidra: `FUN_80130DA0` at `0x80130DA0` (412 bytes)
/// - Symbol: `dAcPy_c::setSwimAction_Penguin(daPlBase_c::AnmBlend_e)`
/// - Evidence: `work/ghidra/main-gb/export/80130da0_FUN_80130da0.c`
///
/// # Arguments
/// * `actor` - object entering the sound variant.
/// * `flag` - `1` selects the two-nonzero-argument form of sound `0x22`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three field writes on the early path, two on the fallback path, two vtable
/// hops and up to two controller sound calls.
///
/// # Safety
/// `+0x1464` must point at an object whose slot `+0x2C` returns a live object,
/// and `+0x2A64` must be a live controller.
///
/// # Confidence
/// medium - the control flow is literal; the `+0x1464` child role and the
/// `+0x2061` byte meaning are inferred from the call shape.
pub unsafe fn d_ac_py_set_swim_action_penguin(actor: usize, flag: u32) {
    DaPlBase::at(actor as usize).set_unk_14a4(2);
    DAcPy::at(actor as usize).set_unk_2060(0);
    if DAcPy::at(actor).unk_2058() == 0 {
        // observed 0x80130DD8: `lwzu r12,0x1464(r3)` - the object is embedded at
        // `actor+0x1464` (r3 becomes the receiver, r12 its vtable word).
        let child = vcall0(actor + 0x1464, 0x2C) as usize;
        if vcall1(child, 0x14, DATA_80375E2C as u32) == 0 {
            let limit = read_f32(R2_5920_0_1);
            if DBaseActor::at(actor as usize).forward_speed() > limit || DBaseActor::at(actor as usize).speed().y() > limit {
                DAcPy::at(actor as usize).set_unk_2064(f32::from_bits(platform::read_u32(R2_58FC_ONE)));
            } else {
                DAcPy::at(actor as usize).set_unk_2064(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
            }
            DAcPy::at(actor as usize).set_unk_2061(1);
            let controller = DAcPy::at(actor as usize).model() as usize;
            let third = if flag == 1 {
                read_f32(G_80370F68)
            } else {
                read_f32(R2_5928_ZERO)
            };
            vcall_f64_f64_f64_u32(
                controller,
                0x5C,
                read_f32(G_80370F64) as f64,
                third as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x22,
            );
            return;
        }
    }
    DAcPy::at(actor).set_unk_2058(0);
    let controller = DAcPy::at(actor as usize).model() as usize;
    let third = if flag == 1 {
        read_f32(G_80370F68)
    } else {
        read_f32(R2_5928_ZERO)
    };
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370F64) as f64,
        third as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x22,
    );
    DaPlBase::at(actor as usize).set_unk_14a8(0xF);
    DAcPy::at(actor as usize).set_unk_2061(0);
}

/// Clears `+0x2A70`, resets the mode byte and runs the exit hook.
///
/// # Original
/// - Ghidra: `FUN_80134100` at `0x80134100` (88 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Hang()`
/// - Evidence: `work/ghidra/main-gb/export/80134100_FUN_80134100.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes the float at `+0x2A70`, sets mode `0` through [`wm_set_mode_byte`],
/// clears status bit `0x34` and calls virtual slot `+0x430`.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - four literal statements.
pub unsafe fn d_ac_py_finalize_state_hang(actor: usize) {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a70(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    wm_set_mode_byte(actor, 0);
    platform::call2(FUN_80056CB0, actor as u32, 0x34);
    let _ = vcall60_0(actor, 0x430);
}

/// Eases the heading toward the mirrored facing selected by `0x80047520`.
///
/// `0x80047520(actor, +0x348 ^ 1)` returns the target angle; `0x8015F340`
/// then moves the halfword heading at `+0x102` toward it with step `0x2000`.
///
/// # Original
/// - Ghidra: `FUN_80134160` at `0x80134160` (72 bytes)
/// - Symbol: `dAcPy_c::setPoleTurnAngle()`
/// - Evidence: `work/ghidra/main-gb/export/80134160_FUN_80134160.c`
///
/// # Arguments
/// * `actor` - player whose facing byte is at `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One halfword write at `+0x102` through `0x8015F340`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both calls and the step constant are literal.
pub unsafe fn d_ac_py_set_pole_turn_angle(actor: usize) {
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() ^ 1;
    let target = platform::call2(FUN_80047520, actor as u32, facing as u32);
    platform::call3(FUN_8015F340, (actor + 0x102) as u32, target, 0x2000);
}

/// Clears five status bits and resets the `+0xEA4` event state.
///
/// # Original
/// - Ghidra: `FUN_801380D0` at `0x801380D0` (108 bytes)
/// - Symbol: `dAcPy_c::finalizeState_FlyDamage()`
/// - Evidence: `work/ghidra/main-gb/export/801380d0_FUN_801380d0.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bits `0x9B`/`0x9C`/`0x9D`/`0xA1`/`0x3F`, then calls
/// `0x8005E460(actor + 0xEA4, 1)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - six literal calls, no branch.
pub unsafe fn d_ac_py_finalize_state_fly_damage(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x9B);
    platform::call2(FUN_80056CB0, actor as u32, 0x9C);
    platform::call2(FUN_80056CB0, actor as u32, 0x9D);
    platform::call2(FUN_80056CB0, actor as u32, 0xA1);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    platform::call2(FUN_80056CB0, actor as u32, 0x3F);
}

/// Raises status bit `5` and posts the four-argument event once.
///
/// Returns `true` only when bit `5` was clear: it then sets the bit and calls
/// `0x80102260(3, 0, 1, 2)`. When the bit was already set the body is a pure
/// test and returns `false`.
///
/// # Original
/// - Ghidra: `FUN_80139180` at `0x80139180` (100 bytes)
/// - Symbol: `dAcPy_c::checkAllBalloonFade()`
/// - Evidence: `work/ghidra/main-gb/export/80139180_FUN_80139180.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// `true` when the bit was newly set.
///
/// # Side effects
/// One status-bit write and one event call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard, the bit write and the four constants are literal.
pub unsafe fn d_ac_py_check_all_balloon_fade(actor: usize) -> bool {
    let was_clear = platform::call2(FUN_80056CF0, actor as u32, 5) == 0;
    if was_clear {
        platform::call2(FUN_80056C70, actor as u32, 5);
        platform::call4(FUN_80102260, 3, 0, 1, 2);
    }
    was_clear
}

/// Stores a height value into `+0x2A6C` when status bit `7` is set.
///
/// # Original
/// - Ghidra: `FUN_801393D0` at `0x801393D0` (72 bytes)
/// - Symbol: `dAcPy_c::setShakeIce(float)`
/// - Evidence: `work/ghidra/main-gb/export/801393d0_FUN_801393d0.c`
///
/// # Arguments
/// * `value` - new height, narrowed to `f32`.
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One float store at `+0x2A6C`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - Ghidra prints `(double, int)`, but the second parameter is the
/// object in `r3`; the Rust signature follows the observed caller
/// `0x8014AC10`, which passes the double in `f1` and the actor in `r3`.
pub unsafe fn d_ac_py_set_shake_ice(value: f64, actor: usize) {
    if platform::call2(FUN_80056CF0, actor as u32, 7) != 0 {
        DAcPy::at(actor as usize).set_unk_2a6c(value as f32);
    }
}

/// Resets the `+0xEA4` event state and seeds the two 10-frame timers.
///
/// Runs `0x80060830`, re-arms `0x8005E3B0(actor + 0xEA4, 1)`, sets bits
/// `0x7A`/`0x7E`/`0x93`/`0x81`, zeroes `+0x114` and writes `10` to both
/// `+0x14A8` and `+0x1538`.
///
/// # Original
/// - Ghidra: `FUN_80139A10` at `0x80139A10` (124 bytes)
/// - Symbol: `dAcPy_c::initializeState_RideYoshi()`
/// - Evidence: `work/ghidra/main-gb/export/80139a10_FUN_80139a10.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six calls and three word writes.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the sequence is literal; `0x80060830` takes no argument.
pub unsafe fn d_ac_py_initialize_state_ride_yoshi(actor: usize) {
    platform::call0(FUN_80060830);
    platform::call2(FUN_8005E3B0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    platform::call2(FUN_80056C70, actor as u32, 0x7A);
    platform::call2(FUN_80056C70, actor as u32, 0x7E);
    platform::call2(FUN_80056C70, actor as u32, 0x93);
    platform::call2(FUN_80056C70, actor as u32, 0x81);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a8(10);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1538(10);
}

/// Tests whether two objects point at each other through their link slots.
///
/// Returns `1` only when `a + 0x2A78` equals `*b` and `b + 0x1008` equals
/// `*a`; otherwise `0`.
///
/// # Original
/// - Ghidra: `FUN_8013A150` at `0x8013A150` (48 bytes)
/// - Symbol: `dAcPy_c::checkCarryActor(dAcPy_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8013a150_FUN_8013a150.c`
///
/// # Arguments
/// * `a` - first object; its `+0x2A78` handle is compared with `*b`.
/// * `b` - second object; its `+0x1008` handle is compared with `*a`.
///
/// # Returns
/// `1` for a mutual link, `0` otherwise.
///
/// # Side effects
/// None - two pairs of reads.
///
/// # Safety
/// Both objects and their link handles must be readable.
///
/// # Confidence
/// high - the two comparisons are the whole body.
pub unsafe fn d_ac_py_check_carry_actor(a: usize, b: usize) -> u32 {
    if DAcPy::at(a).unk_2a78() == FBase::at(b).id()
        && DaPlBase::at(b).unk_1008() == FBase::at(a).id()
    {
        1
    } else {
        0
    }
}

/// Recomputes the spin forward speed and the `+0x110` turn value.
///
/// The facing probe `0x8005E7A0(actor + 0xEA4, buffer)` fills four bytes; when
/// it succeeds byte `buffer[3]` becomes `+0x348`. Status bit `0x27` decides the
/// speed source: when clear, `+0x11C` gets `0.07f` of `0.11f` (the larger value
/// only when the probe succeeded and `+0x10C * sign(+0x348) < 0.0`), and the
/// `+0x110` base is `1.5f`, or `2.5f` when bit `0x27` is set. When the probe
/// fails, `+0x11C` is `0.05f` and `+0x110` becomes the smaller of the base and
/// `abs(+0x10C)`. A facing byte of `1` negates the result.
///
/// # Original
/// - Ghidra: `FUN_8013C3F0` at `0x8013C3F0` (304 bytes)
/// - Symbol: `dAcPy_c::calcPropelMoveSpeedF()`
/// - Evidence: `work/ghidra/main-gb/export/8013c3f0_FUN_8013c3f0.c`
///
/// # Arguments
/// * `actor` - spinning actor; `+0x10C` is the current forward speed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three word writes (`+0x11C`, `+0x348`, `+0x110`) and two status-bit
/// tests.
///
/// # Safety
/// `actor + 0xEA4` must be a live event state, and `+0x348` must index the
/// two-entry sign table.
///
/// # Confidence
/// medium - the arithmetic and the table are literal; the meaning of the
/// `+0x11C`/`+0x110` pair (speed and turn rate) is inferred from the callers.
pub unsafe fn d_ac_py_calc_propel_move_speed_f(actor: usize) {
    let mut probe = crate::platform::GuestLocal::new( [0u8; 4]);
    let probed = platform::call2(
        FUN_8005E7A0,
        (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        probe.as_mut_ptr() as u32,
    ) as u8;
    if probed != 0 {
        crate::game::layouts::DActor::at(actor as usize).set_facing(probe[3]);
    }
    let base_speed: f32;
    if platform::call2(FUN_80056CF0, actor as u32, 0x27) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(G_802F5714)));
        if probed != 0 {
            let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
            let sign = read_f32(DIRECTION_SIGN_TABLE + facing * 4);
            if crate::game::layouts::DBaseActor::at(actor as usize).forward_speed() * sign < read_f32(R2_5928_ZERO) {
                crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(G_802F5718)));
            }
        }
        base_speed = if platform::call2(FUN_80056CF0, actor as u32, 0x29) != 0 {
            read_f32(G_802F572C)
        } else {
            read_f32(G_802F5730)
        };
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(G_802F5710)));
        base_speed = read_f32(G_802F5734);
    }
    let mut turn = base_speed;
    if probed == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(R2_57D4_0_05)));
        turn = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed().abs();
        if base_speed < turn.abs() {
            turn = base_speed;
        }
    }
    if crate::game::layouts::DActor::at(actor as usize).facing() == 1 {
        turn = -turn;
    }
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(turn);
}

/// Initialises one spin attempt: counters, heading timer and controller sound.
///
/// Writes `+0x17CC = 0`, `+0x17C8 = 0x19`, raises status bit `0x2B`, sets the
/// heading delta `+0x17CE = 12000` and direction `+0x17D0 = 0`, calls virtual
/// slot `+0x434` with event `0x1A`, posts event `0x118`, emits controller
/// sound `0x86` with the two BSS parameters, then clears `+0x114` and stores
/// `-1.25f` at `+0x118`.
///
/// # Original
/// - Ghidra: `FUN_8013C520` at `0x8013C520` (196 bytes)
/// - Symbol: `dAcPy_c::setPropelActionFlyInit()`
/// - Evidence: `work/ghidra/main-gb/export/8013c520_FUN_8013c520.c`
///
/// # Arguments
/// * `actor` - spinning actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five field writes, one status-bit set, one event post, one virtual call and
/// one controller sound.
///
/// # Safety
/// `actor` and its `+0x60`/`+0x2A64` objects must be live.
///
/// # Confidence
/// high - every store and argument is explicit; the sound parameters live in
/// BSS and are only passed through.
pub unsafe fn d_ac_py_set_propel_action_fly_init(actor: usize) {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17cc(0);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17c8(0x19);
    platform::call2(FUN_80056C70, actor as u32, 0x2B);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17ce(12000);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17d0(0);
    let _ = vcall60_2(actor, 0x434, 0x1A, 0);
    platform::call3(FUN_80057E70, actor as u32, 0x118, 0);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371414) as f64,
        read_f32(G_80371418) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x86,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(G_802F5720)));
}

/// Leaves state `2` and plays the spin-depart effect.
///
/// Runs [`d_ac_py_set_propel_action_fly_init`], sets `+0x14A4 = 0`, seeds `+0xEC` with `0.5f`,
/// writes `0x26` at `+0x17C4`, spawns [`wm_spindepart_effect`] and passes the
/// `0x803250B8` record to virtual slot `+0x440`.
///
/// # Original
/// - Ghidra: `FUN_8013C5F0` at `0x8013C5F0` (104 bytes)
/// - Symbol: `dAcPy_c::setPropelActionBigFly()`
/// - Evidence: `work/ghidra/main-gb/export/8013c5f0_FUN_8013c5f0.c`
///
/// # Arguments
/// * `actor` - spinning actor leaving state `2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three field writes, one effect spawn and one virtual call.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the call order and all four constants are literal.
pub unsafe fn d_ac_py_set_propel_action_big_fly(actor: usize) {
    // `bl 0x8013C520` / `bl 0x8013D140`: the helpers run in their own frames.
    platform::in_frame(0x8013_C520, || d_ac_py_set_propel_action_fly_init(actor));
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_591C_HALF)));
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17c4(0x26);
    platform::in_frame(0x8013_D140, || wm_spindepart_effect(actor));
    let _ = vcall60_1(actor, 0x440, DATA_803250B8 as u32);
}

/// Leaves state `0` and plays the first spin event record.
///
/// Runs [`d_ac_py_set_propel_action_fly_init`], sets `+0x14A4 = 1` and `+0x17C4 = 0x32`, then passes
/// the `0x803250EC` record to virtual slot `+0x440`.
///
/// # Original
/// - Ghidra: `FUN_8013C660` at `0x8013C660` (88 bytes)
/// - Symbol: `dAcPy_c::setPropelActionFly()`
/// - Evidence: `work/ghidra/main-gb/export/8013c660_FUN_8013c660.c`
///
/// # Arguments
/// * `actor` - spinning actor leaving state `0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two field writes plus one virtual call after the shared initialisation.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - two literal stores and one literal record address.
pub unsafe fn d_ac_py_set_propel_action_fly(actor: usize) {
    // `bl 0x8013C520`: the helper runs in its own frame.
    platform::in_frame(0x8013_C520, || d_ac_py_set_propel_action_fly_init(actor));
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(1);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17c4(0x32);
    let _ = vcall60_1(actor, 0x440, DATA_803250EC as u32);
}

/// Leaves state `1`: clears the spin bit, emits sound `0x86` and re-seeds the
/// heading delta.
///
/// Clears status bit `0x2B`, emits controller sound `0x86` with `30.0f` as the
/// second value, runs `0x80057860`, sets `+0x14A4 = 2`, `+0x17CE = 3000`,
/// `+0x17D0 = 1` and stores `-0.1f` at `+0x114`.
///
/// # Original
/// - Ghidra: `FUN_8013C7C0` at `0x8013C7C0` (140 bytes)
/// - Symbol: `dAcPy_c::setPropelActionFall()`
/// - Evidence: `work/ghidra/main-gb/export/8013c7c0_FUN_8013c7c0.c`
///
/// # Arguments
/// * `actor` - spinning actor leaving state `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four field writes, one status-bit clear, one controller sound and two
/// absolute calls.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - the stores and the `30.0f` constant are explicit.
pub unsafe fn d_ac_py_set_propel_action_fall(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x2B);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371414) as f64,
        read_f32(R2_583C_THIRTY) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x86,
    );
    platform::call1(FUN_80057860, actor as u32);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(2);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17ce(3000);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17d0(1);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(G_802F5728)));
}

/// Dispatches to the spin-exit variant selected by `+0x14A0`.
///
/// Clears `+0x17C4`, then calls [`d_ac_py_set_propel_action_fly`] (`0`), [`d_ac_py_set_propel_action_fall`] (`1`)
/// or [`d_ac_py_set_propel_action_big_fly`] (`2`). It clears `+0x10D4` bit `0`, raises bits
/// `0x26`/`0x27`/`0x9B`/`0x9C`/`0x9D`/`0xA0`/`0xA8`/`0x8F`, sets `+0x14AC`
/// from `0x8012DC60(actor) != 0` and ends with mode `2`.
///
/// # Original
/// - Ghidra: `FUN_8013CA80` at `0x8013CA80` (260 bytes)
/// - Symbol: `dAcPy_c::initializeState_Propel()`
/// - Evidence: `work/ghidra/main-gb/export/8013ca80_FUN_8013ca80.c`
///
/// # Arguments
/// * `actor` - spinning actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One dispatch call, nine status-word updates, three field writes and one
/// mode change.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three-way dispatch and both flag masks are literal.
pub unsafe fn d_ac_py_initialize_state_propel(actor: usize) {
    let variant = crate::game::layouts::DaPlBase::at(actor as usize).unk_14a0();
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17c4(0);
    if variant == 0 {
        d_ac_py_set_propel_action_fly(actor);
    } else if variant == 1 {
        d_ac_py_set_propel_action_fall(actor);
    } else if variant == 2 {
        d_ac_py_set_propel_action_big_fly(actor);
    }
    let flags = crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4();
    if flags & 1 != 0 {
        crate::game::layouts::DaPlBase::at(actor as usize).set_flags_10d4(flags & 0xFFFF_FFFE);
    }
    platform::call2(FUN_80056C70, actor as u32, 0x26);
    platform::call2(FUN_80056C70, actor as u32, 0x27);
    platform::call2(FUN_80056C70, actor as u32, 0x9B);
    platform::call2(FUN_80056C70, actor as u32, 0x9C);
    platform::call2(FUN_80056C70, actor as u32, 0x9D);
    platform::call2(FUN_80056C70, actor as u32, 0xA0);
    platform::call2(FUN_80056C70, actor as u32, 0xA8);
    platform::call2(FUN_80056C70, actor as u32, 0x8F);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14ac(0);
    if platform::call1(FUN_8012DC60, actor as u32) != 0 {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14ac(1);
    }
    wm_set_mode_byte(actor, 2);
}

/// Fully cancels the spin: stops both sounds, clears twelve status bits and
/// restores the heading.
///
/// Runs [`wm_landing_sound_stop`] and [`wm_spin_release`], zeroes the delta
/// `+0x17CE` and the heading `+0x100`, asks virtual slot `+0x444` for the
/// heading of the current facing byte and stores its halfword at `+0x102`.
/// Clears bits `0x26`/`0x27`/`0x2B`/`0x9B`/`0x9C`/`0x9D`/`0xA0`/`0xA8`/`0xA9`
//// `0x8F`/`0x29`/`0x92` and resets the mode to `0`.
///
/// # Original
/// - Ghidra: `FUN_8013CB90` at `0x8013CB90` (248 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Propel()`
/// - Evidence: `work/ghidra/main-gb/export/8013cb90_FUN_8013cb90.c`
///
/// # Arguments
/// * `actor` - spinning actor being cancelled.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two effect/sound calls, fifteen status or mode updates and three halfword
/// writes.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the bit list, the two callees and the `+0x444` call are literal.
pub unsafe fn d_ac_py_finalize_state_propel(actor: usize) {
    wm_landing_sound_stop(actor);
    wm_spin_release(actor);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_17ce(0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as u32;
    let heading = vcall60_1(actor, 0x444, facing) as u16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((heading) as i16);
    platform::call2(FUN_80056CB0, actor as u32, 0x26);
    platform::call2(FUN_80056CB0, actor as u32, 0x27);
    platform::call2(FUN_80056CB0, actor as u32, 0x2B);
    platform::call2(FUN_80056CB0, actor as u32, 0x9B);
    platform::call2(FUN_80056CB0, actor as u32, 0x9C);
    platform::call2(FUN_80056CB0, actor as u32, 0x9D);
    platform::call2(FUN_80056CB0, actor as u32, 0xA0);
    platform::call2(FUN_80056CB0, actor as u32, 0xA8);
    platform::call2(FUN_80056CB0, actor as u32, 0xA9);
    platform::call2(FUN_80056CB0, actor as u32, 0x8F);
    platform::call2(FUN_80056CB0, actor as u32, 0x29);
    platform::call2(FUN_80056CB0, actor as u32, 0x92);
    wm_set_mode_byte(actor, 0);
}

/// Per-frame spin update: heading delta, effect, collision refresh and the
/// ground helper.
///
/// Clears bit `0x92`, bails out through slot `+0x294` when `+0x14AC` is zero
/// and `+0x1090 != 4`, or when `+0x14AC` is set and `0x8012DC60` reports idle.
/// Otherwise it adds the signed delta `+0x17CE` to `+0x102`, subtracts `200`
/// (direction `0`) or `0x50` (direction `1`) per frame, clamps the delta at
/// zero and re-reads the heading through slot `+0x444`. It then posts
/// `0x80325120`, runs [`d_ac_py_calc_propel_move_speed_f`], refreshes the 0x100-word block through
/// `0x8015F200`, and calls `0x801266B0` when `0x8012E760` reports idle.
///
/// # Original
/// - Ghidra: `FUN_8013CC90` at `0x8013CC90` (368 bytes)
/// - Symbol: `dAcPy_c::executeState_Propel()`
/// - Evidence: `work/ghidra/main-gb/export/8013cc90_FUN_8013cc90.c`
///
/// # Arguments
/// * `actor` - spinning actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two halfword headings, the delta counter, several absolute calls and
/// one post-update record.
///
/// # Safety
/// `actor`, its `+0x60` vtable and `+0x100..+0x200` must be live.
///
/// # Confidence
/// high - the early-out pair, the delta arithmetic and the call list are all
/// literal in the export.
pub unsafe fn d_ac_py_execute_state_propel(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x92);
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_14ac() == 0 {
        if crate::game::layouts::DaPlBase::at(actor as usize).powerup() != 4 {
            let _ = vcall60_2(actor, 0x294, DATA_80375CAC as u32, 0);
            return;
        }
    } else if platform::call1(FUN_8012DC60, actor as u32) == 0 {
        let _ = vcall60_2(actor, 0x294, DATA_80375CAC as u32, 0);
        return;
    }
    let delta = crate::game::layouts::DAcPy::at(actor as usize).unk_17ce() as i16;
    if delta != 0 {
        let heading = crate::game::layouts::DBaseActor::at(actor as usize).angle().y();
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((heading + delta) as u16) as i16);
        if crate::game::layouts::DAcPy::at(actor as usize).unk_17d0() == 0 {
            crate::game::layouts::DAcPy::at(actor as usize).set_unk_17ce((delta - 200) as u16);
        } else {
            crate::game::layouts::DAcPy::at(actor as usize).set_unk_17ce((delta - 0x50) as u16);
        }
    }
    if (crate::game::layouts::DAcPy::at(actor as usize).unk_17ce() as i16) < 1 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_17ce(0);
        let facing = crate::game::layouts::DActor::at(actor as usize).facing() as u32;
        let heading = vcall60_1(actor, 0x444, facing) as u16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((heading) as i16);
        platform::call2(FUN_80056CB0, actor as u32, 0x2B);
    }
    let _ = interface_call2::<u32>(
        DATA_80325120,
        actor as u32,
        crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4().wrapping_mul(12),
        DATA_80325120 as u32,
    );
    d_ac_py_calc_propel_move_speed_f(actor);
    platform::call5(
        FUN_8015F200,
        (actor + 0x100) as u32,
        0,
        0x100,
        0x2000,
        0x200,
    );
    if platform::call1(FUN_8012E760, actor as u32) == 0 {
        platform::call1(FUN_801266B0, actor as u32);
    }
}

/// Synchronises the animation state word at `+0x388` with the controller.
///
/// Chooses state `4` (no status `0x70`), `5` (status `0x70`) or `3` (slot
/// `+0x3CC` busy) for the record at `+0x388`; when bit `0x26` is set it calls
/// [`d_ac_py_update_propel_fly_parts_move`] instead. It then fills a 52-byte buffer from controller
/// slot `+0x54`, applies it through `0x800D82A0`, asks `0x800D84F0` for state
/// `3`, and forwards `+0xC` (or zero) through slot `+0x94` plus slot `+0x9C`
/// and `+0x10` through slot `+0xA4`.
///
/// # Original
/// - Ghidra: `FUN_8013CE00` at `0x8013CE00` (364 bytes)
/// - Symbol: `dAcPy_c::updatePropelParts()`
/// - Evidence: `work/ghidra/main-gb/export/8013ce00_FUN_8013ce00.c`
///
/// # Arguments
/// * `actor` - spinning actor; `+0x388` is the animation record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two record writes, one 52-byte buffer, three absolute calls and three
/// controller virtual calls.
///
/// # Safety
/// `+0x388` must be a live animation record and `+0x2A64` a live controller
/// whose slot `+0x54` accepts a 52-byte buffer.
///
/// # Confidence
/// medium - the branch tree and the record offsets are literal; the buffer
/// layout is opaque because Ghidra prints the virtual fill call without a
/// prototype.
pub unsafe fn d_ac_py_update_propel_parts(actor: usize) {
    if platform::call2(FUN_80056CF0, actor as u32, 0x45) == 0 {
        if platform::call2(FUN_80056CF0, actor as u32, 0x26) == 0 {
            if vcall60_0(actor, 0x3CC) == 0 {
                let state = if platform::call2(FUN_80056CF0, actor as u32, 0x70) == 0 {
                    4
                } else {
                    5
                };
                PlUnk388::at(crate::game::layouts::DActor::at(actor as usize).unk_388() as usize).set_unk_8(state);
            } else {
                PlUnk388::at(crate::game::layouts::DActor::at(actor as usize).unk_388() as usize).set_unk_8(3);
            }
        } else {
            d_ac_py_update_propel_fly_parts_move(actor);
        }
    }
    // The listing loads the model (+0x2A64) and the record (+0x388) again for
    // every use (0x8013CEB8, 0x8013CEC4, 0x8013CEEC, 0x8013CF0C, 0x8013CF24, 0x8013CF3C).
    let model = || crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let record = || crate::game::layouts::DActor::at(actor as usize).unk_388();
    let controller = model();
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 52]);
    let vtable = platform::read_u32(controller) as usize;
    let entry = ActUnk8013ce00VtableView::at(vtable).unk_54() as usize;
    let fill = crate::platform::guest_fn!(entry, fn(usize, *mut u8));
    fill(controller, buffer.as_mut_ptr());
    platform::call2(FUN_800D82A0, record(), buffer.as_ptr() as u32);
    let state = platform::call2(FUN_800D84F0, record(), 3);
    if state == 0 && platform::call2(FUN_80056CF0, actor as u32, 0x2A) == 0 {
        let angle = (PlUnk388::at(record() as usize).unk_c()) as i16 as i32 as u32;
        let _ = vcall1(model(), 0x94, angle);
    } else {
        let _ = vcall1(model(), 0x94, 0);
        let _ = vcall1(model(), 0x9C, 0);
    }
    let _ = vcall_f64(model(), 0xA4, PlUnk388::at(record() as usize).unk_10() as f64);
}

/// Selects the animation state word for the current spin phase.
///
/// Starts from `4`; when status bit `0x26` is set the state is `0` for
/// `+0x14A4 < 2`, `1` for `+0x14A4 >= 2` with `+0x17CE < 3000`, else `2`.
/// `0x8012DC60` decides where it lands: the actor's record `+0x388 + 8` gets
/// the chosen state when it reports idle, otherwise the record gets `3` and
/// the returned object's record gets the chosen state.
///
/// # Original
/// - Ghidra: `FUN_8013CF70` at `0x8013CF70` (156 bytes)
/// - Symbol: `dAcPy_c::updatePropelFlyPartsMove()`
/// - Evidence: `work/ghidra/main-gb/export/8013cf70_FUN_8013cf70.c`
///
/// # Arguments
/// * `actor` - spinning actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two word writes at record `+8`.
///
/// # Safety
/// `+0x388` must be a live animation record; the `0x8012DC60` result, when
/// non-zero, must also carry a live `+0x388` record.
///
/// # Confidence
/// high - the selection ladder and the two destinations are literal.
pub unsafe fn d_ac_py_update_propel_fly_parts_move(actor: usize) {
    let mut state = 4u32;
    if platform::call2(FUN_80056CF0, actor as u32, 0x26) != 0 {
        if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4() < 2 {
            state = 0;
        } else {
            state = 2;
            if (crate::game::layouts::DAcPy::at(actor as usize).unk_17ce() as i16) < 3000 {
                state = 1;
            }
        }
    }
    let other = platform::call1(FUN_8012DC60, actor as u32) as usize;
    if other == 0 {
        let record = crate::game::layouts::DActor::at(actor as usize).unk_388() as usize;
        PlUnk388::at(record).set_unk_8(state);
    } else {
        let record = crate::game::layouts::DActor::at(actor as usize).unk_388() as usize;
        PlUnk388::at(record).set_unk_8(3);
        let other_record = DActor::at(other).unk_388() as usize;
        PlUnk388::at(other_record).set_unk_8(state);
    }
}

/// Enters the first approach state when no timer is running.
///
/// # Original
/// - Ghidra: `FUN_8013F950` at `0x8013F950` (80 bytes)
/// - Symbol: `dAcPy_c::exeDemoOutDoor_WaitEnter()`
/// - Evidence: `work/ghidra/main-gb/export/8013f950_FUN_8013f950.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x145C` timer gates the transition.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x124` with `1` and writes state `5` at `+0x1458`.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the guard, the slot and the state value are literal.
pub unsafe fn d_ac_py_exe_demo_out_door_wait_enter(actor: usize) {
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_145c() == 0 {
        let _ = vcall60_1(actor, 0x124, 1);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(5);
    }
}

/// Posts the `0x803251CC` record whenever the approach state is not `5`.
///
/// # Original
/// - Ghidra: `FUN_8013F9A0` at `0x8013F9A0` (64 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoOutDoor()`
/// - Evidence: `work/ghidra/main-gb/export/8013f9a0_FUN_8013f9a0.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x1458` state is tested.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One post-update record through `0x802DCBFC`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - one comparison and one record address.
pub unsafe fn d_ac_py_execute_state_demo_out_door(actor: usize) {
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_1458() != 5 {
        let _ = interface_call2::<u32>(
            DATA_803251CC,
            actor as u32,
            crate::game::layouts::DaPlBase::at(actor as usize).unk_1458().wrapping_mul(12),
            DATA_803251CC as u32,
        );
    }
}

/// Tests whether the holder's child is named `0x80376830` and bit `0xBB` is set.
///
/// Resolves `actor + 0x1418` through slot `+0x28`, asks the result's slot
/// `+0x10` whether its name matches `0x80376830`, and returns `true` only when
/// both that test and status bit `0xBB` succeed.
///
/// # Original
/// - Ghidra: `FUN_8013FAC0` at `0x8013FAC0` (124 bytes)
/// - Symbol: `dAcPy_c::isDokanCannonIn()`
/// - Evidence: `work/ghidra/main-gb/export/8013fac0_FUN_8013fac0.c`
///
/// # Arguments
/// * `actor` - actor owning the `+0x1418` holder and the status words.
///
/// # Returns
/// `true` when the name matches and bit `0xBB` is set.
///
/// # Side effects
/// Two virtual calls and one status-bit test.
///
/// # Safety
/// `+0x1418` must be a live holder whose slot `+0x28` returns a named object.
///
/// # Confidence
/// medium - the two vtable hops are literal; the object and name roles are
/// inferred from the call shape.
pub unsafe fn d_ac_py_is_dokan_cannon_in(actor: usize) -> bool {
    let holder = actor + 0x1418;
    let object = vcall0(holder, 0x28) as usize;
    let named = vcall1(object, 0x10, DATA_80376830 as u32) != 0;
    named && platform::call2(FUN_80056CF0, actor as u32, 0xBB) != 0
}

/// Raises status bit `0x5A` and emits controller sound `0` with `85.0f`.
///
/// # Original
/// - Ghidra: `FUN_8013FB40` at `0x8013FB40` (108 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoDokanCannon()`
/// - Evidence: `work/ghidra/main-gb/export/8013fb40_FUN_8013fb40.c`
///
/// # Arguments
/// * `actor` - actor whose `+0xDE8` object owns the controller at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One status-bit set, one three-double controller call with id `0`, then
/// virtual slot `+0x280`.
///
/// # Safety
/// `+0xDE8` and its `+0x04` controller must be live.
///
/// # Confidence
/// high - the bit, the three arguments and the id are literal; the `85.0f`
/// constant is verified from `main.elf`.
pub unsafe fn d_ac_py_initialize_state_demo_dokan_cannon(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x5A);
    let owner = crate::game::layouts::DaPlBase::at(actor as usize).model_mng() as usize;
    let controller = DPyMdlMng::at(owner).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5868_FIVE) as f64,
        read_f32(R2_7734_85) as f64,
        0,
    );
    let _ = vcall60_0(actor, 0x280);
}

/// Clears status bits `0x5A` and `0xBB`.
///
/// # Original
/// - Ghidra: `FUN_8013FBB0` at `0x8013FBB0` (60 bytes)
/// - Symbol: `dAcPy_c::finalizeState_DemoDokanCannon()`
/// - Evidence: `work/ghidra/main-gb/export/8013fbb0_FUN_8013fbb0.c`
///
/// # Arguments
/// * `actor` - actor whose status words are updated.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two status-word updates through `0x80056CB0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - two literal calls.
pub unsafe fn d_ac_py_finalize_state_demo_dokan_cannon(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x5A);
    platform::call2(FUN_80056CB0, actor as u32, 0xBB);
}

/// Steps the three-phase approach along X then Y, then finishes.
///
/// State `0` eases `+0xAC` toward `+0x3FC` with the `0x8015F480` thunk
/// (step `1.0f`) and, once the difference is `<= 0.0f`, sets mode `4` unless
/// `+0x1540 == 2`, then advances the state. State `1` eases `+0xB0` toward
/// `+0x400 - 32.0f` with step `0.75f`; success sets bit `0xBB` and advances.
/// State `2` calls `0x80055FF0`.
///
/// # Original
/// - Ghidra: `FUN_8013FBF0` at `0x8013FBF0` (228 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoDokanCannon()`
/// - Evidence: `work/ghidra/main-gb/export/8013fbf0_FUN_8013fbf0.c`
///
/// # Arguments
/// * `actor` - actor following the approach path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Position updates, one status-bit set, and up to two calls.
///
/// # Safety
/// `actor` must be live; the thunk writes through `actor + 0xAC` / `+0xB0`.
///
/// # Confidence
/// medium - the state ladder and constants are literal; `0x8015F480` is
/// identified only as the thunk target Ghidra prints, and its return value is
/// used as a boolean.
pub unsafe fn d_ac_py_execute_state_demo_dokan_cannon(actor: usize) {
    let step = crate::platform::guest_fn!(FUN_8015F480, fn(f64, f64, u32) -> u32);
    let state = crate::game::layouts::DaPlBase::at(actor as usize).unk_1458();
    if state == 0 {
        step(
            crate::game::layouts::DaPlBase::at(actor as usize).unk_3fc() as f64,
            read_f32(R2_7740_ONE) as f64,
            (actor + 0xAC) as u32,
        );
        let delta = (crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - crate::game::layouts::DaPlBase::at(actor as usize).unk_3fc()).abs();
        if delta <= read_f32(R2_773C_ZERO) {
            if crate::game::layouts::DAcPy::at(actor as usize).unk_1540() != 2 {
                wm_set_mode_byte(actor, 4);
            }
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(state + 1);
        }
    } else if state == 1 {
        let done = step(
            (crate::game::layouts::DaPlBase::at(actor as usize).unk_400() - read_f32(R2_5760_32)) as f64,
            read_f32(R2_7738_0_75) as f64,
            (actor + 0xB0) as u32,
        );
        if done != 0 {
            platform::call2(FUN_80056C70, actor as u32, 0xBB);
            crate::game::layouts::DaPlBase::at(actor as usize).set_unk_1458(state + 1);
        }
    } else if state == 2 {
        platform::call1(FUN_80055FF0, actor as u32);
    }
}

/// Hands the actor's target off to another actor.
///
/// Posts `0x80375F30` through slot `+0x294`, applies `0x80354BAC` through
/// `0x8004E290` with flag `1`, then copies `+0x430`, `+0x434`, `+0x3FC`,
/// `+0x400` and `+0x404` from `source`.
///
/// # Original
/// - Ghidra: `FUN_8013FD70` at `0x8013FD70` (140 bytes)
/// - Symbol: `dAcPy_c::setOffYoshiInGoal(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8013fd70_FUN_8013fd70.c`
///
/// # Arguments
/// * `actor` - receiving actor.
/// * `source` - actor whose five words are copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two record calls and five word copies.
///
/// # Safety
/// Both actors must be live.
///
/// # Confidence
/// high - the two records and all five offsets are literal.
pub unsafe fn d_ac_py_set_off_yoshi_in_goal(actor: usize, source: usize) {
    let _ = vcall60_2(actor, 0x294, DATA_80375F30 as u32, 0);
    platform::call3(FUN_8004E290, actor as u32, DATA_80354BAC as u32, 1);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_430(DaPlBase::at(source).unk_430());
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_434(DaPlBase::at(source).unk_434());
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_3fc(DaPlBase::at(source).unk_3fc());
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_400(DaPlBase::at(source).unk_400());
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_404(DaPlBase::at(source).unk_404());
}

/// Plays the sea-land smoke effect or runs the plain `0x80048C70` chain.
///
/// # Original
/// - Ghidra: `FUN_80126630` at `0x80126630` (128 bytes)
/// - Symbol: `dAcPy_c::setHipAttackEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80126630_FUN_80126630.c`
///
/// # Arguments
/// * `object` - player; `+0x10D4` bit `0x4000` selects the branch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * bit clear: one `0x80048C70(object)` call;
/// * bit set: `Wm_mr_sealandsmk_ss` via `0x80130A00`, then sound/event
///   `0x153` plus `0x107` (player `3`) or `0x105`.
///
/// # Safety
/// `object` and its effect tables must be live.
///
/// # Confidence
/// medium - the two sound calls are literal; the `0x80130A00` call is printed
/// without its argument, and that body reads the actor at `+0xAC`/`+0xE8`, so
/// the actor is passed.
pub unsafe fn d_ac_py_set_hip_attack_effect(object: usize) {
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4000 == 0 {
        platform::call1(FUN_80048C70, object as u32);
    } else {
        wm_sealand_smoke_effect(object);
        platform::call3(FUN_80057E70, object as u32, 0x153, 0);
        if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 3 {
            platform::call3(FUN_80057E70, object as u32, 0x107, 0);
        } else {
            platform::call3(FUN_80057E70, object as u32, 0x105, 0);
        }
    }
}

/// Tests the input/air gate and posts one of two "unavailable" event records.
///
/// # Original
/// - Ghidra: `FUN_801266b0` at `0x801266B0` (248 bytes)
/// - Symbol: `dAcPy_c::setHipAttackAction()`
/// - Evidence: `work/ghidra/main-gb/export/801266b0_FUN_801266b0.c`
///
/// # Arguments
/// * `object` - player; the action bits live at `+0x10D4`/`+0x10D8`.
///
/// # Returns
/// `1` when one of the two event records was posted, `0` when a gate failed.
///
/// # Side effects
/// Up to four input/state queries and one `0x294` event post.
///
/// # Safety
/// `object` and the `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// high - every gate, both event records and the virtual slot are literal.
pub unsafe fn d_ac_py_set_hip_attack_action(object: usize) -> u32 {
    if platform::call2(FUN_80056CF0, object as u32, 0xA7) != 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1 != 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d8() & 0x40 != 0 {
        return 0;
    }
    if platform::call1(FUN_8005E300, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if platform::call2(FUN_8004DB40, object as u32, 6) != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x26) != 0 {
        vcall60_2(object, 0x294, G_80375F70 as u32, 0);
        return 1;
    }
    if vcall60_0(object, 0x3C8) == 0 {
        vcall60_2(object, 0x294, DATA_80375E2C as u32, 0);
        return 1;
    }
    0
}

/// Clears ten action inputs and resets the `+0xEA4` sub-controller.
///
/// # Original
/// - Ghidra: `FUN_80126e90` at `0x80126E90` (176 bytes)
/// - Symbol: `dAcPy_c::finalizeState_SpinHipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/80126e90_FUN_80126e90.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0x17C0`, clears inputs
/// `0x2B/0x1F/0x20/0x21/0xA8/0xAA/0x9F/0x22/0x8F`, clears sub-controller
/// state `4`, then runs `0x80147250(object, 0)`.
///
/// # Safety
/// `object` and its `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// high - the ten input ids, the state id and the mode call are literal.
pub unsafe fn d_ac_py_finalize_state_spin_hip_attack(object: usize) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_17c0(0);
    for input in [0x2B, 0x1F, 0x20, 0x21, 0xA8, 0xAA, 0x9F, 0x22, 0x8F] {
        platform::call2(FUN_80056CB0, object as u32, input);
    }
    platform::call2(FUN_8005E460, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
    platform::call2(FUN_80147250, object as u32, 0);
}

/// Runs the shared frame chain and the `0x80134B10` follow-up gate.
///
/// # Original
/// - Ghidra: `FUN_801270f0` at `0x801270F0` (124 bytes)
/// - Symbol: `dAcPy_c::executeState_Fall()`
/// - Evidence: `work/ghidra/main-gb/export/801270f0_FUN_801270f0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80047D60`, `0x8004C4F0`, vtable slot `0x44C`, `0x8004B730` and
/// `0x8004C450`; when `0x80134B10(object)` is `0`, also runs `0x801278E0`
/// and `0x800578D0`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the sequence and the virtual slot are literal; the first
/// `0x80047D60` call is printed without arguments although its prototype
/// takes the actor.
pub unsafe fn d_ac_py_execute_state_fall(object: usize) {
    platform::call1(FUN_80047D60, object as u32);
    platform::call1(FUN_8004C4F0, object as u32);
    vcall60_0(object, 0x44C);
    platform::call1(FUN_8004B730, object as u32);
    platform::call1(FUN_8004C450, object as u32);
    if platform::call1(FUN_80134B10, object as u32) == 0 {
        platform::call1(FUN_801278E0, object as u32);
        platform::call1(FUN_800578D0, object as u32);
    }
}

/// Counts the `+0x1564` frame counter up to three while input `0xAB` is clear.
///
/// # Original
/// - Ghidra: `FUN_80127410` at `0x80127410` (84 bytes)
/// - Symbol: `dAcPy_c::calcJumpCount()`
/// - Evidence: `work/ghidra/main-gb/export/80127410_FUN_80127410.c`
///
/// # Arguments
/// * `object` - player; `+0x1564` is the three-frame counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments `+0x1564` and wraps it to `0` after `2`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the gate, the increment and the wrap are literal.
pub unsafe fn d_ac_py_calc_jump_count(object: usize) {
    if platform::call2(FUN_80056CF0, object as u32, 0xAB) == 0 {
        let next = (crate::game::layouts::DAcPy::at(object as usize).unk_1564() as i32) + 1;
        crate::game::layouts::DAcPy::at(object as usize).set_unk_1564((next) as u32);
        if next > 2 {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_1564((0) as u32);
        }
    }
}

/// Scales `+0xEC` by a five-entry table while input `0xAC` is held.
///
/// # Original
/// - Ghidra: `FUN_80127f10` at `0x80127F10` (164 bytes)
/// - Symbol: `dAcPy_c::setJumpCommonBase()`
/// - Evidence: `work/ghidra/main-gb/export/80127f10_FUN_80127f10.c`
///
/// # Arguments
/// * `object` - player; `+0xEC` is the air/fall scale.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Multiplies `+0xEC` by `0x802F4E14[level - 1]` (level clamped to `1..=5`),
/// clears bit `0` of `+0x10D4`, then runs `0x80057860`, `0x8004C4F0` and
/// vtable slot `0x44C`.
///
/// # Safety
/// `object` and the `0x802F4E14` table must be readable.
///
/// # Confidence
/// high - the clamp, the table index and all four calls are literal.
pub unsafe fn d_ac_py_set_jump_common_base(object: usize) {
    if platform::call2(FUN_80056CF0, object as u32, 0xAC) != 0 {
        let mut level = platform::call1(FUN_80057CC0, object as u32) as i32 - 1;
        if level < 0 {
            level = 0;
        }
        if level > 4 {
            level = 4;
        }
        let scale = read_f32(DATA_802F4E14 + level as usize * 4);
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(crate::game::layouts::DBaseActor::at(object as usize).speed().y() * scale);
    }
    crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0xFFFF_FFFE);
    platform::call1(FUN_80057860, object as u32);
    platform::call1(FUN_8004C4F0, object as u32);
    vcall60_0(object, 0x44C);
}

/// Clears three inputs, reads the `0x3C4` slot and stores its first word.
///
/// # Original
/// - Ghidra: `FUN_801287b0` at `0x801287B0` (120 bytes)
/// - Symbol: `dAcPy_c::finalizeState_WallSlide()`
/// - Evidence: `work/ghidra/main-gb/export/801287b0_FUN_801287b0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears inputs `0x13/0x9F/0x8F`, clears bit `2` of `+0x2A8`, copies the
/// first word returned by vtable slot `0x3C4` to `+0x114`, and writes byte `4`
/// at `+0x1569`.
///
/// # Safety
/// `object` and the `0x3C4` slot result must be readable.
///
/// # Confidence
/// high - the three input ids, the bit clear and the slot call are literal.
pub unsafe fn d_ac_py_finalize_state_wall_slide(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0x13);
    platform::call2(FUN_80056CB0, object as u32, 0x9F);
    platform::call2(FUN_80056CB0, object as u32, 0x8F);
    crate::game::layouts::DActor::at(object as usize).bc().set_unk_bc(crate::game::layouts::DActor::at(object as usize).bc().unk_bc() & 0xFD);
    let source = vcall60_0(object, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(f32::from_bits(DAcPyCSource::at(source).unk_0()));
    crate::game::layouts::DAcPy::at(object as usize).set_unk_1569(4);
}

/// Copies the first word returned by vtable slot `0x3C4` to `+0x114`.
///
/// # Original
/// - Ghidra: `FUN_80128d20` at `0x80128D20` (64 bytes)
/// - Symbol: `dAcPy_c::finalizeState_WallJump()`
/// - Evidence: `work/ghidra/main-gb/export/80128d20_FUN_80128d20.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and one word store.
///
/// # Safety
/// `object` and the slot result must be readable.
///
/// # Confidence
/// medium - the export omits the actor argument of the virtual call; the
/// byte-identical call in [`d_ac_py_finalize_state_wall_slide`] shows the `(object)` form.
pub unsafe fn d_ac_py_finalize_state_wall_jump(object: usize) {
    let source = vcall60_0(object, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(f32::from_bits(DAcPyCSource::at(source).unk_0()));
}

/// Dispatches the `+0x2A78` link to `0x80129050`, or releases the trigger.
///
/// # Original
/// - Ghidra: `FUN_80128fc0` at `0x80128FC0` (136 bytes)
/// - Symbol: `dAcPy_c::setSpinJumpEffect(int)`
/// - Evidence: `work/ghidra/main-gb/export/80128fc0_FUN_80128fc0.c`
///
/// # Arguments
/// * `object` - player.
/// * `value` - second word forwarded to `0x80129050`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * input `0x2B` clear: `0x801291F0(object)`;
/// * otherwise resolves `+0x2A78` through `0x80162D00`; when that is `0`, the
///   actor itself is formatted, otherwise the linked actor returned by
///   `0x8012DBE0` is formatted (only when it is non-zero).
///
/// # Safety
/// `object` and the resolved link must be live.
///
/// # Confidence
/// high - the gate, both resolver calls and both `0x80129050` sites are literal.
pub unsafe fn d_ac_py_set_spin_jump_effect(object: usize, value: u32) {
    if platform::call2(FUN_80056CF0, object as u32, 0x2B) == 0 {
        platform::call1(FUN_801291F0, object as u32);
    } else if platform::call1(
        FUN_80162D00,
        crate::game::layouts::DAcPy::at(object as usize).unk_2a78(),
    ) == 0
    {
        platform::call2(FUN_80129050, object as u32, value);
    } else {
        let linked = platform::call1(FUN_8012DBE0, object as u32) as usize;
        if linked != 0 {
            platform::call2(FUN_80129050, linked as u32, value);
        }
    }
}

/// Clears ten action inputs and realigns the actor heading.
///
/// # Original
/// - Ghidra: `FUN_80129790` at `0x80129790` (276 bytes)
/// - Symbol: `dAcPy_c::finalizeState_SpinJump()`
/// - Evidence: `work/ghidra/main-gb/export/80129790_FUN_80129790.c`
///
/// # Arguments
/// * `object` - player; `+0x348` is the side/controller byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0x251C`/`+0x252C`, clears ten inputs, clears sub-controller
/// states `3/4/1/0/5`, stores vtable slot `0x444(object, side)` at `+0x102`,
/// then clears input `0x2B` on the linked actor.
///
/// # Safety
/// `object`, its `+0x60` vtable and the linked actor must be live.
///
/// # Confidence
/// medium - the input ids, states and heading store are literal; the
/// `0x8013AA90` argument is printed as no argument, and the sibling
/// [`d_ac_py_set_spin_jump_effect`] confirms the linked actor is the receiver.
pub unsafe fn d_ac_py_finalize_state_spin_jump(object: usize) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_251c(0);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_252c(0);
    for input in [0x9B, 0x9C, 0x9D, 0x9F, 0x2B, 0x92, 0xA9, 0x8F, 10, 0xA1] {
        platform::call2(FUN_80056CB0, object as u32, input);
    }
    for state in [3, 4, 1, 0, 5] {
        platform::call2(FUN_8005E460, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, state);
    }
    let heading = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32) as u16;
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((heading) as i16);
    let linked = platform::call1(FUN_8012DBE0, object as u32) as usize;
    if linked != 0 {
        d_ac_py_end_ride_spin_move(linked);
    }
}

/// Clears the `+0x2534` halfword.
///
/// # Original
/// - Ghidra: `FUN_801299b0` at `0x801299B0` (12 bytes)
/// - Symbol: `dAcPy_c::resetMissSpin()`
/// - Evidence: `work/ghidra/main-gb/export/801299b0_FUN_801299b0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One halfword store.
///
/// # Safety
/// `object+0x2534..+0x2536` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn d_ac_py_reset_miss_spin(object: usize) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2534(0);
}

/// Runs the pre-update step and the height guard.
///
/// # Original
/// - Ghidra: `FUN_8012ab40` at `0x8012AB40` (52 bytes)
/// - Symbol: `dAcPy_c::setSlipEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012ab40_FUN_8012ab40.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8004CF20(object)` then `0x8012AB00(object)`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// medium - both calls are literal; the first is printed without arguments
/// although `0x8004CF20` takes one.
pub unsafe fn d_ac_py_set_slip_effect(object: usize) {
    platform::call1(FUN_8004CF20, object as u32);
    platform::call1(FUN_8012AB00, object as u32);
}

/// Applies mode `0` and posts event `0x164` in sub-mode `5`.
///
/// # Original
/// - Ghidra: `FUN_8012bd20` at `0x8012BD20` (76 bytes)
/// - Symbol: `dAcPy_c::setPenguinSlideLandEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012bd20_FUN_8012bd20.c`
///
/// # Arguments
/// * `object` - player; `+0x111C` is the sub-mode word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8004CB30(object, 0)`; when `+0x111C == 5`, `0x80057E70(object, 0x164, 0)`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the mode call and the conditional event are literal.
pub unsafe fn d_ac_py_set_penguin_slide_land_effect(object: usize) {
    platform::call2(FUN_8004CB30, object as u32, 0);
    if (crate::game::layouts::DaPlBase::at(object as usize).state() as i32) == 5 {
        platform::call3(FUN_80057E70, object as u32, 0x164, 0);
    }
}

/// Reports whether the `0x800000` action bit allows the current state.
///
/// # Original
/// - Ghidra: `FUN_8012c5e0` at `0x8012C5E0` (96 bytes)
/// - Symbol: `dAcPy_c::isIceSlipAnmPlay()`
/// - Evidence: `work/ghidra/main-gb/export/8012c5e0_FUN_8012c5e0.c`
///
/// # Arguments
/// * `object` - player; `+0x10D4` and `+0x1090` gate the answer.
///
/// # Returns
/// `1` when bit `0x800000` is set, the `+0xEA4` query is zero and the player
/// index is not `5`; `0` otherwise.
///
/// # Side effects
/// One `0x8005E7A0` query.
///
/// # Safety
/// `object` and its sub-controller must be live.
///
/// # Confidence
/// high - the three-way `||` and the complement are literal.
pub unsafe fn d_ac_py_is_ice_slip_anm_play(object: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x0080_0000 == 0 {
        return 0;
    }
    if platform::call2(FUN_8005E7A0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0) != 0 {
        return 0;
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 5 {
        return 0;
    }
    1
}

/// Gates the action ladder and posts `0x80376330` or `0x80375D2C`.
///
/// # Original
/// - Ghidra: `FUN_8012d490` at `0x8012D490` (276 bytes)
/// - Symbol: `dAcPy_c::checkCrouch()`
/// - Evidence: `work/ghidra/main-gb/export/8012d490_FUN_8012d490.c`
///
/// # Arguments
/// * `object` - player; the action bits live at `+0x10D4`.
///
/// # Returns
/// `1` when an event was posted, `0` when a gate failed.
///
/// # Side effects
/// Three input queries, one action-bit test, vtable slot `0x3C8`, the
/// `0x8005E500` thunk and one `0x294` event post.
///
/// # Safety
/// `object` and the `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// high - every gate and both event records are literal; the called thunk
/// is `thunk_FUN_8005e500` at `0x8005E830`.
pub unsafe fn d_ac_py_check_crouch(object: usize) -> u32 {
    if platform::call2(FUN_80056CF0, object as u32, 0x51) != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x0F) != 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x1800_0000 != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0xBE) != 0 {
        return 0;
    }
    if vcall60_0(object, 0x3C8) != 0 {
        return 0;
    }
    if platform::call1(FUN_8005E830, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 5
        && platform::call2(FUN_80056CF0, object as u32, 0x0B) != 0
    {
        vcall60_2(object, 0x294, G_80376330 as u32, 0);
        return 1;
    }
    vcall60_2(object, 0x294, G_80375D2C as u32, 0);
    1
}

/// Keeps the nearest eligible target in `+0x27D4`/`+0x27D8`.
///
/// # Original
/// - Ghidra: `FUN_8012e140` at `0x8012E140` (176 bytes)
/// - Symbol: `dAcPy_c::checkSpinLiftUpReserve(dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8012e140_FUN_8012e140.c`
///
/// # Arguments
/// * `object` - player; `+0x27D4`/`+0x27D8` cache the current pick.
/// * `target` - candidate record whose `+0x04` points at the embedded object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the candidate passes both gates and is closer along `x`, stores its
/// id at `+0x27D4` and the distance at `+0x27D8`.
///
/// # Safety
/// `target` and `target->+0x04` must be live; `0x8012E400` must accept them.
///
/// # Confidence
/// medium - all loads, calls and stores are literal; the virtual entry is
/// reached through the embedded record's `+0x60` word, reproduced as
/// [`vcall60_0`] on that record.
pub unsafe fn d_ac_py_check_spin_lift_up_reserve(object: usize, target: usize) {
    let source = DCc::at(target).owner() as usize;
    if source == 0 {
        return;
    }
    if vcall60_0(source, 0x74) == 0 {
        return;
    }
    if platform::call3(FUN_8012E400, object as u32, source as u32, 0) == 0 {
        return;
    }
    let other_x = call_u32_f64(FUN_8008C570, target as u32);
    let distance = (crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64 - other_x) as f32;
    let distance = distance.abs();
    if distance < crate::game::layouts::DAcPy::at(object as usize).unk_27d8() {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_27d4(FBase::at(source).id());
        crate::game::layouts::DAcPy::at(object as usize).set_unk_27d8(distance);
    }
}

/// Lets go of the carried actor, if there is one.
///
/// # Original
/// - Ghidra: `FUN_8012e5a0` at `0x8012E5A0` (172 bytes)
/// - Symbol: `dAcPy_c::releaseCarryActor()`
/// - Evidence: `work/ghidra/main-gb/export/8012e5a0_FUN_8012e5a0.c`
///
/// # Arguments
/// * `object` - player; `+0x2A78` is the linked-actor handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When vtable slot `0x3C8` agrees, resolves `+0x2A78` through `0x80162D00`
/// and either copies (state byte `+0x38C == 1`) or attaches with slot `0x7C`,
/// sets bit `0` of `+0x12C` and copies the side byte to `+0x130`; always ends
/// with `0x8012E510(object, linked)`.
///
/// # Safety
/// `object` and the resolved link must be live.
///
/// # Confidence
/// high - the state test, both branches and the trailing call are literal.
pub unsafe fn d_ac_py_release_carry_actor(object: usize) {
    if vcall60_0(object, 0x3C8) == 0 {
        return;
    }
    let linked = platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(object as usize).unk_2a78()) as usize;
    if linked != 0 {
        if DActor::at(linked).kind() == 1 {
            platform::call2(FUN_8012E650, linked as u32, object as u32);
        } else {
            vcall60_2(linked, 0x7C, object as u32, 0x14);
            DActor::at(linked).set_unk_12c(DActor::at(linked).unk_12c() | 1);
            DActor::at(linked).set_unk_130(crate::game::layouts::DActor::at(object as usize).facing());
        }
    }
    platform::call2(FUN_8012E510, object as u32, linked as u32);
}

/// Reports whether the linked actor is still eligible.
///
/// # Original
/// - Ghidra: `FUN_8012e6e0` at `0x8012E6E0` (124 bytes)
/// - Symbol: `dAcPy_c::checkEnableThrow()`
/// - Evidence: `work/ghidra/main-gb/export/8012e6e0_FUN_8012e6e0.c`
///
/// # Arguments
/// * `object` - player; `+0x2A78` is the linked-actor handle.
///
/// # Returns
/// `1` when the link exists and `0x8005E5D0(object + 0xEA4)` is non-zero;
/// `0` otherwise (and the link is released through `0x8012E510(object, 0)`).
///
/// # Side effects
/// One vtable query, one resolver and one optional release call.
///
/// # Safety
/// `object` and the `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// medium - the `countLeadingZeros` is a boolean "value != 0"; the thunk is
/// `thunk_FUN_8005e5d0` at `0x8005E680`, called at that address.
pub unsafe fn d_ac_py_check_enable_throw(object: usize) -> u32 {
    if vcall60_0(object, 0x3C8) == 0 {
        return 0;
    }
    let linked = platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(object as usize).unk_2a78());
    if linked == 0 {
        platform::call2(FUN_8012E510, object as u32, 0);
        return 0;
    }
    let flag = platform::call1(FUN_8005E680, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32);
    (flag == 0) as u32
}

/// Compares the `+0x1464` name record and posts one of two event records.
///
/// # Original
/// - Ghidra: `FUN_8012e760` at `0x8012E760` (188 bytes)
/// - Symbol: `dAcPy_c::checkCarryThrow()`
/// - Evidence: `work/ghidra/main-gb/export/8012e760_FUN_8012e760.c`
///
/// # Arguments
/// * `object` - player; `+0x1464` is the embedded name component.
///
/// # Returns
/// `1` when an event was posted, `0` when [`d_ac_py_check_enable_throw`] failed.
///
/// # Side effects
/// Resolves the name record, compares it with `0x80376230`, then posts
/// `0x80376130` (mismatch) or `0x80376170` (match) through slot `0x294`.
///
/// # Safety
/// `object` and the `+0x1464` record must be live.
///
/// # Confidence
/// medium - the name compare and both records are literal; the argument of
/// [`d_ac_py_check_enable_throw`] is dropped by the export, and the actor is the only object
/// in scope.
pub unsafe fn d_ac_py_check_carry_throw(object: usize) -> u32 {
    if platform::in_frame(0x8012_E6E0, || d_ac_py_check_enable_throw(object)) == 0 {
        return 0;
    }
    let record = vcall0(object + 0x1464, 0x28) as usize;
    if vcall1(record, 0x10, G_80376230 as u32) == 0 {
        vcall60_2(object, 0x294, G_80376130 as u32, 0);
    } else {
        vcall60_2(object, 0x294, G_80376170 as u32, 0);
    }
    1
}

/// Clears input `0x18`.
///
/// # Original
/// - Ghidra: `FUN_8012e990` at `0x8012E990` (8 bytes)
/// - Symbol: `dAcPy_c::finalizeThrowCommonBase()`
/// - Evidence: `work/ghidra/main-gb/export/8012e990_FUN_8012e990.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80056CB0(object, 0x18)` call.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the single call and its arguments are literal.
pub unsafe fn d_ac_py_finalize_throw_common_base(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0x18);
}

/// Runs the normal or the `0x80131990` frame chain.
///
/// # Original
/// - Ghidra: `FUN_8012f060` at `0x8012F060` (108 bytes)
/// - Symbol: `dAcPy_c::executeState_Throw()`
/// - Evidence: `work/ghidra/main-gb/export/8012f060_FUN_8012f060.c`
///
/// # Arguments
/// * `object` - player; `+0x10D4` bit `0x4000` selects the branch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Bit clear: `0x8004C480`, vtable slot `0x44C`, `0x8004B9A0`, `0x8004C450`.
/// Bit set: `0x80131990`. Both end with `0x8012EE20(object)`.
///
/// # Safety
/// `object` and its vtable must be live.
///
/// # Confidence
/// medium - the branch, the virtual slot and the trailing call are literal;
/// `0x8004C480` is printed without its actor argument.
pub unsafe fn d_ac_py_execute_state_throw(object: usize) {
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4000 == 0 {
        platform::call1(FUN_8004C480, object as u32);
        vcall60_0(object, 0x44C);
        platform::call1(FUN_8004B9A0, object as u32);
        platform::call1(FUN_8004C450, object as u32);
    } else {
        platform::call1(FUN_80131990, object as u32);
    }
    platform::call1(FUN_8012EE20, object as u32);
}

/// Starts action state `1` when the `+0x1464` name matches `0x80375E6C`.
///
/// # Original
/// - Ghidra: `FUN_8012f970` at `0x8012F970` (136 bytes)
/// - Symbol: `dAcPy_c::setUzuSwimAction()`
/// - Evidence: `work/ghidra/main-gb/export/8012f970_FUN_8012f970.c`
///
/// # Arguments
/// * `object` - player; `+0x14A4` is the action state.
///
/// # Returns
/// `1` when the state was started, `0` otherwise.
///
/// # Side effects
/// One name resolution/compare through the `+0x1464` record, then
/// `0x80130500(object, 1)`.
///
/// # Safety
/// `object` and the `+0x1464` record must be live.
///
/// # Confidence
/// medium - the gate, the state test and the call are literal; the argument
/// of the `0x28` slot is dropped by the export but the record is the only
/// receiver, matching [`d_ac_py_check_carry_throw`].
pub unsafe fn d_ac_py_set_uzu_swim_action(object: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4000 != 0 {
        let record = vcall0(object + 0x1464, 0x28) as usize;
        if vcall1(record, 0x10, G_80375E6C as u32) != 0
            && (crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32) == 1
        {
            platform::call2(FUN_80130500, object as u32, 1);
            return 1;
        }
    }
    0
}

/// Chooses the `0x80375E6C` event priority for the current action bits.
///
/// # Original
/// - Ghidra: `FUN_8012fa00` at `0x8012FA00` (264 bytes)
/// - Symbol: `dAcPy_c::setSwimAction()`
/// - Evidence: `work/ghidra/main-gb/export/8012fa00_FUN_8012fa00.c`
///
/// # Arguments
/// * `object` - player; `+0x10D4`/`+0x10DC` hold the action bits.
///
/// # Returns
/// `1` when the event was posted, `0` when a gate failed.
///
/// # Side effects
/// Three input queries, two action-bit tests and one `0x294` event post with
/// argument `0`, `1` or `2`.
///
/// # Safety
/// `object` and its vtable must be live.
///
/// # Confidence
/// high - the gates, the bit tests and all three posts are literal.
pub unsafe fn d_ac_py_set_swim_action(object: usize) -> u32 {
    if platform::call2(FUN_80056CF0, object as u32, 0x45) != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0xAA) != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x3A) != 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4000 == 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(object as usize).unk_10dc() & 0x4000 == 0 {
        if platform::call2(FUN_80056CF0, object as u32, 0xA6) == 0 {
            vcall60_2(object, 0x294, G_80375E6C as u32, 1);
        } else {
            vcall60_2(object, 0x294, G_80375E6C as u32, 2);
        }
    } else {
        vcall60_2(object, 0x294, G_80375E6C as u32, 0);
    }
    1
}

/// Runs the `+0x10` slot on the two embedded records at `+0x2074`/`+0x219C`.
///
/// # Original
/// - Ghidra: `FUN_8012fef0` at `0x8012FEF0` (80 bytes)
/// - Symbol: `dAcPy_c::resetPaddleSwimEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012fef0_FUN_8012fef0.c`
///
/// # Arguments
/// * `object` - player holding both embedded records.
/// * `r4` - the caller's live `r4`. `main.dol` never writes `r4` here: the
///   `+0x2074` call gets it, and the `+0x219C` call gets whatever the first
///   callee left (given the caller's `r4` here as well).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls; no other store.
///
/// # Safety
/// Both embedded records must hold readable vtables.
///
/// # Confidence
/// high - both receivers and slots are literal.
pub unsafe fn d_ac_py_reset_paddle_swim_effect(object: usize, r4: u32) {
    let first = object + crate::game::layouts::DAcPy::OFFSET_UNK_2074;
    #[cfg(feature = "guest-memory")]
    let r4 = {
        let table = platform::read_u32(first) as usize;
        let method = platform::read_u32(table + 0x10) as usize;
        platform::call_registers(method, &[first as u32, r4], &[])
            .expect("first swim effect reset failed")
            .r4
    };
    #[cfg(not(feature = "guest-memory"))]
    vcall1(first, 0x10, r4);
    vcall1(
        object + crate::game::layouts::DAcPy::OFFSET_UNK_219C,
        0x10,
        r4,
    );
}
/// Resets the sea-land actor to action state `0` and re-arms the controller.
///
/// Clears `+0x2061`, writes state `0` to `+0x14A4`, seeds the `+0x205C` mode
/// word with `4` and the `+0x2060` timer byte with `0`. The controller is then
/// given sound `0x24` with the two BSS samples at `0x80370F7C`/`0x80370F80`
/// (both replaced by `0.0` unless `mode == 1`). Finally the heading halfword
/// at `+0x100` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80130500` at `0x80130500` (172 bytes)
/// - Symbol: `dAcPy_c::setSwimAction_Swim(daPlBase_c::AnmBlend_e)`
/// - Evidence: `work/ghidra/main-gb/export/80130500_FUN_80130500.c`
///
/// # Arguments
/// * `actor` - player.
/// * `mode` - `1` selects the full two-sample sound; any other value zeroes
///   the second and third sample.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One controller virtual call plus five field writes.
///
/// # Safety
/// `actor` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// medium - the stores and the sound id are literal; the BSS sample roles are
/// not recoverable from the export.
pub unsafe fn d_ac_py_set_swim_action_swim(actor: usize, mode: u32) {
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2061(0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_205c(4);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2060(0);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let second = if mode == 1 {
        read_f32(G_80370F80)
    } else {
        read_f32(R2_5928_ZERO)
    };
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370F7C) as f64,
        second as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x24,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
}

/// Plays the sea-land slide sound with a speed-dependent sample.
///
/// When `+0x10C` is non-zero and works against the `+0x110` vertical speed,
/// the sample starts at `1.0` and grows by `|speed| - 0.5625`, clamped to
/// `[1.0, 2.0]`. It is sent as sound `0x26` with `10.0` as the second sample.
/// A zero speed instead sends sound `0x27` with the two BSS samples.
///
/// # Original
/// - Ghidra: `FUN_80130A70` at `0x80130A70` (172 bytes)
/// - Symbol: `dAcPy_c::setSwimActionWalkAnm()`
/// - Evidence: `work/ghidra/main-gb/export/80130a70_FUN_80130a70.c`
///
/// # Arguments
/// * `actor` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One controller virtual call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the arithmetic and clamp are literal; the sound selection is
/// inferred from the constant pairing used by the sibling bodies.
pub unsafe fn d_ac_py_set_swim_action_walk_anm(actor: usize) {
    let speed = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed();
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    if speed != 0.0 {
        let vertical = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed_target();
        let mut sample = 1.0f64;
        // 0x80130AB8: `fmuls f0,f2,f0` (speed, vertical), then
        // `fsubs`/`fadds`; a candidate not below 1.0 is clamped to 2.0.
        if vertical != 0.0 && platform::fmuls(speed as f64, vertical as f64) < 0.0 {
            let excess = platform::fsubs(speed.abs() as f64, read_f32(R2_782C_0_5625) as f64);
            let candidate = platform::fadds(read_f32(R2_58FC_ONE) as f64, excess as f64) as f64;
            let limit = read_f32(R2_5918_TWO) as f64;
            if !(candidate < 1.0) {
                sample = if candidate > limit { limit } else { candidate };
            }
        }
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            sample,
            read_f32(R2_5900_TEN) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x26,
        );
        return;
    }
    // 0x80130A80: the tail call keeps `f3` = 0.0 (loaded at 0x80130A74).
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370FA0) as f64,
        read_f32(G_80370FA4) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x27,
    );
}

/// Starts action state `1`, optionally through the speed-dependent sound.
///
/// When `+0x10DC` bit `0` is clear the sea-land smoke effect runs first. The
/// body then clears `+0x2061`, writes state `1` to `+0x14A4` and, for
/// `flag == 1`, calls [`d_ac_py_set_swim_action_walk_anm`]; otherwise it sends sound `0x27` with the
/// two BSS samples and a `0.0` third sample.
///
/// # Original
/// - Ghidra: `FUN_80130B20` at `0x80130B20` (148 bytes)
/// - Symbol: `dAcPy_c::setSwimAction_Walk(daPlBase_c::AnmBlend_e)`
/// - Evidence: `work/ghidra/main-gb/export/80130b20_FUN_80130b20.c`
///
/// # Arguments
/// * `actor` - player.
/// * `flag` - `1` reuses the speed-dependent sound.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One optional effect spawn, one optional controller call and two stores.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the branch tree is literal; the effect call identity is taken from
/// the existing `0x80130A00` translation.
pub unsafe fn d_ac_py_set_swim_action_walk(actor: usize, flag: u32) {
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_10dc() & 1 == 0 {
        // 0x80130A00 has its own 16-byte frame: its callees (0x8008FC40 ->
        // 0x8008F9F0 builds the effect name in a 40-byte stack buffer that
        // `strncpy` fills only 30 bytes of) must see the stack the original's
        // did, or the leftover bytes they pass on differ.
        platform::in_frame(0x8013_0A00, || wm_sealand_smoke_effect(actor));
    }
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2061(0);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(1);
    if flag == 1 {
        d_ac_py_set_swim_action_walk_anm(actor);
        return;
    }
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370FA0) as f64,
        read_f32(G_80370FA4) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x27,
    );
}

/// Clears the two slide status bits, ages the `+0x1C9C` timer and posts the
/// slide transition.
///
/// # Original
/// - Ghidra: `FUN_801335D0` at `0x801335D0` (112 bytes)
/// - Symbol: `dAcPy_c::executeState_Vine()`
/// - Evidence: `work/ghidra/main-gb/export/801335d0_FUN_801335d0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two status-bit clears, one timer decrement and one transition post.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every call and the guarded decrement are literal.
pub unsafe fn d_ac_py_execute_state_vine(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 0x49);
    platform::call2(FUN_80056CB0, actor as u32, 0x4A);
    let timer = crate::game::layouts::DAcPy::at(actor as usize).unk_1c9c();
    if timer != 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c9c(timer - 1);
    }
    let _ = interface_call2::<u32>(
        DATA_80324EB0,
        actor as u32,
        crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4().wrapping_mul(12),
        DATA_80324EB0 as u32,
    );
}

/// Starts action state `3` when the slope name matches and the probe is far.
///
/// Resolves the `+0x1464` name component, compares it with `0x80375FF0`, then
/// requires `+0x14A4 == 2` and `10.0 <= 0x80168080(controller+0x28)` before
/// writing state `3` and clearing `+0x1C94`.
///
/// # Original
/// - Ghidra: `FUN_80133640` at `0x80133640` (160 bytes)
/// - Symbol: `dAcPy_c::checkNetPunch()`
/// - Evidence: `work/ghidra/main-gb/export/80133640_FUN_80133640.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// `1` when the state was started, `0` otherwise.
///
/// # Side effects
/// Two field writes when the state starts.
///
/// # Safety
/// `actor`, its `+0x1464` record and its controller must be live.
///
/// # Confidence
/// medium - the name compare and the gate are literal; the `+0x1C94` flag
/// meaning is inferred from its paired `0`/`1` writes in the siblings.
pub unsafe fn d_ac_py_check_net_punch(actor: usize) -> u32 {
    let name_record =
        vcall0(actor + 0x1464, 0x28) as usize;
    if vcall1(name_record, 0x10, DATA_80375FF0 as u32) == 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4() != 2 {
        return 0;
    }
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    let height = call_u32_f32(FUN_80168080, (controller + 0x28) as u32);
    if read_f32(R2_5900_TEN) > height {
        return 0;
    }
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(3);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c94(0);
    1
}

/// Enters action state `3` and records the slope contact point.
///
/// Requires the `0x80375FF0` name on the `+0x1464` component. If the state is
/// not already `3` it writes state `3`, sets `+0x1C94 = 1` and sends sound
/// `0x34`. The contact point `position` is then mirrored into `+0x1C7C`,
/// `+0x1C80`, `+0x1C84`; the heading `+0x102` is copied to `+0x1C90`; the
/// height delta `+0xAC - position.x` goes to `+0x1C88`; and `0.7f` seeds the
/// `+0x1C8C` slope field.
///
/// # Original
/// - Ghidra: `FUN_801336E0` at `0x801336E0` (248 bytes)
/// - Symbol: `dAcPy_c::setAmiRollAction(mVec3_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801336e0_FUN_801336e0.c`
///
/// # Arguments
/// * `actor` - sliding player.
/// * `position` - pointer to three `f32` contact coordinates.
///
/// # Returns
/// `1` on a valid contact, `0` when the name test fails.
///
/// # Side effects
/// One controller call and up to nine field writes.
///
/// # Safety
/// `position` must point at 12 readable bytes; `actor` and its controller must
/// be live.
///
/// # Confidence
/// medium - the stores are literal; the `+0x1C94` flag and the `+0x1C88`
/// delta are inferred from their use by the sibling bodies.
pub unsafe fn d_ac_py_set_ami_roll_action(actor: usize, position: usize) -> u32 {
    let name_record =
        vcall0(actor + 0x1464, 0x28) as usize;
    if vcall1(name_record, 0x10, DATA_80375FF0 as u32) == 0 {
        return 0;
    }
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4() != 3 {
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(3);
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c94(1);
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_8037103C) as f64,
            read_f32(G_80371040) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x34,
        );
    }
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    let x = read_f32(position);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c7c(x);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c80(ActUnk801336e0PositionView::at(position).unk_4());
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c84(ActUnk801336e0PositionView::at(position).unk_8());
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c90(crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c88(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - x);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1c8c(read_f32(R2_58C0_0_7));
    1
}

/// Reports whether the `0x80375FF0` slope contact is active in state `3`.
///
/// # Original
/// - Ghidra: `FUN_801337E0` at `0x801337E0` (116 bytes)
/// - Symbol: `dAcPy_c::isAmiRollAction()`
/// - Evidence: `work/ghidra/main-gb/export/801337e0_FUN_801337e0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// `1` when the name matches and `+0x14A4 == 3`, `0` otherwise.
///
/// # Side effects
/// None - the name compare is read-only.
///
/// # Safety
/// `actor` and its `+0x1464` record must be live.
///
/// # Confidence
/// high - the two tests are literal.
pub unsafe fn d_ac_py_is_ami_roll_action(actor: usize) -> u32 {
    let name_record =
        vcall0(actor + 0x1464, 0x28) as usize;
    let matched = vcall1(name_record, 0x10, DATA_80375FF0 as u32) != 0;
    (matched && crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4() == 3) as u32
}

/// Clears the slope status bits and restarts the `+0x114` curve pointer.
///
/// # Original
/// - Ghidra: `FUN_80133A60` at `0x80133A60` (124 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Vine()`
/// - Evidence: `work/ghidra/main-gb/export/80133a60_FUN_80133a60.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call, four status-bit clears and two field writes.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the call, the four bits and the byte mask are literal.
pub unsafe fn d_ac_py_finalize_state_vine(actor: usize) {
    let curve = vcall60_0(actor, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(DAcPyCCurve::at(curve).unk_0()));
    platform::call2(FUN_80056CB0, actor as u32, 0x33);
    platform::call2(FUN_80056CB0, actor as u32, 0x7A);
    platform::call2(FUN_80056CB0, actor as u32, 0x49);
    platform::call2(FUN_80056CB0, actor as u32, 0x4A);
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_bc(crate::game::layouts::DActor::at(actor as usize).bc().unk_bc() & 0xFE);
}

/// Converts the `+0x10A0` fixed-point timer and stores the new slide height.
///
/// Sets bit `2` of `+0x10D8`, computes `timer / 4096.0` from the signed
/// `+0x10A0` word, and stores `value - timer/4096` at `+0xB0`. The `0x80376030`
/// event is posted afterwards.
///
/// # Original
/// - Ghidra: `FUN_80133AE0` at `0x80133AE0` (116 bytes)
/// - Symbol: `dAcPy_c::setCarryPlayerHang(float)`
/// - Evidence: `work/ghidra/main-gb/export/80133ae0_FUN_80133ae0.c`
///
/// # Arguments
/// * `value` - new height as the original receives it in `f1`.
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One action-bit set, one float store and one event post.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the bias pair and the `4096.0` divisor were read from `main.elf`;
/// the field names are inferred from the height arithmetic.
pub unsafe fn d_ac_py_set_carry_player_hang(value: f64, actor: usize) {
    DaPlBase::at(actor as usize).set_flags_10d8(DaPlBase::at(actor as usize).flags_10d8() | 4);
    let timer = unsigned_to_double(DaPlBase::at(actor as usize).unk_10a0())
        - read_f64(R2_58E0_BIAS);
    let fraction = (timer / read_f32(R2_58E8_4096) as f64) as f32;
    DBaseActor::at(actor as usize).pos().set_y((value - fraction as f64) as f32);
    vcall60_2(actor, 0x294, DATA_80376030 as u32, 0);
}

/// Resets the slope hand-off fields and sends the `0x2F` slide sound.
///
/// # Original
/// - Ghidra: `FUN_80133CB0` at `0x80133CB0` (212 bytes)
/// - Symbol: `dAcPy_c::initializeState_Hang()`
/// - Evidence: `work/ghidra/main-gb/export/80133cb0_FUN_80133cb0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One status-bit set, six zero stores, one table-selected store, one
/// controller call and two virtual calls.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// medium - the table index and the `0x802F4E9C` values are literal; the
/// `+0x2A70` speed role is inferred.
pub unsafe fn d_ac_py_initialize_state_hang(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x34);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a70(f32::from_bits(zero));
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_14d4().wrapping_sub(2) < 2 {
        let index = crate::game::layouts::DaPlBase::at(actor as usize).powerup() as usize;
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_2a70(f32::from_bits(platform::read_u32(DATA_802F4E9C + index * 4)));
    }
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80371000) as f64,
        read_f32(G_80371004) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x2F,
    );
    vcall60_f64(actor, 0x42C, read_f32(R2_57A0_400) as f64);
    vcall60_2(actor, 0x434, 0x1C, 0);
}

/// Starts or continues the slide contact and chooses the follow-up state.
///
/// The horizontal speed at `+0x10C` is `factor * table[+0x348]`, where the
/// factor is `0.875` when `0x8005E610(actor+0xEA4)` is zero and `1.125`
/// otherwise; the controller receives `1.0` or `1.5` through slot `+0x8C`.
/// When `0x80169020(controller+0x28)` reports contact, the body dispatches to
/// `0x80133E10` (no `+0xEA4` action) or `0x80133EC0`.
///
/// # Original
/// - Ghidra: `FUN_80133F50` at `0x80133F50` (244 bytes)
/// - Symbol: `dAcPy_c::HangActionMove()`
/// - Evidence: `work/ghidra/main-gb/export/80133f50_FUN_80133f50.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One float store, one controller call, one probe and one state call.
///
/// # Safety
/// `actor`, its controller and its `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// medium - the two callee identities are literal; `0x80133E10`/`0x80133EC0`
/// are called by raw address because their tail arguments are unrecoverable.
pub unsafe fn d_ac_py_hang_action_move(actor: usize) {
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let sign = read_f32(WM_FACING_SCALE_TABLE + facing * 4);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    if platform::call1(FUN_8005E610, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(R2_57BC_0_875) * sign);
        vcall_f64(controller, 0x8C, read_f32(R2_58FC_ONE) as f64);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(R2_5788_1_125) * sign);
        vcall_f64(controller, 0x8C, read_f32(R2_58A4_1_5) as f64);
    }
    if platform::call1(FUN_80169020, (controller + 0x28) as u32) != 0 {
        let busy = platform::call1(FUN_8005E520, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
            || platform::call1(FUN_8005E510, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0;
        if busy {
            // unknown: the tail arguments of 0x80133EC0 are lost to an
            // unrecovered jump table; the state argument is not visible.
            platform::call1(0x8013_3EC0, actor as u32);
        } else {
            platform::call1(0x8013_3E10, actor as u32);
        }
    }
}

/// Posts the exit event when the slide is over or the sub-controller is busy.
///
/// When `+0x10D8` bit `2` is clear, or `0x8005E500(actor+0xEA4)` reports an
/// active action, the body posts `0x80375CAC` with no argument and calls
/// virtual slot `+0x434(0x1D, 0)`. Otherwise it calls `0x80047530` and posts
/// the `0x80324EE0` transition.
///
/// # Original
/// - Ghidra: `FUN_80134050` at `0x80134050` (172 bytes)
/// - Symbol: `dAcPy_c::executeState_Hang()`
/// - Evidence: `work/ghidra/main-gb/export/80134050_FUN_80134050.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls, or one actor call and one transition post.
///
/// # Safety
/// `actor`, its `+0x60` vtable and its `+0xEA4` state must be live.
///
/// # Confidence
/// high - both branches and all four calls are literal.
pub unsafe fn d_ac_py_execute_state_hang(actor: usize) {
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d8() & 4 == 0
        || platform::call1(FUN_8005E500, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
    {
        vcall60_2(actor, 0x294, G_80375CAC as u32, 0);
        vcall60_2(actor, 0x434, 0x1D, 0);
        return;
    }
    platform::call1(FUN_80047530, actor as u32);
    let _ = interface_call2::<u32>(
        DATA_80324EE0,
        actor as u32,
        crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4().wrapping_mul(12),
        DATA_80324EE0 as u32,
    );
}

/// Reports whether the slide can start once `+0x9D` is set.
///
/// Requires `+0x1DD4 == 0`, virtual slot `+0x3C8` idle, `+0xEC <= 3.0`,
/// `0x8005E4F0(actor+0xEA4)` non-zero and `+0x10D8` bit `0x800` set. On success
/// it posts `0x80376070` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_801341B0` at `0x801341B0` (196 bytes)
/// - Symbol: `dAcPy_c::setPoleAction()`
/// - Evidence: `work/ghidra/main-gb/export/801341b0_FUN_801341b0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// `1` when the event was posted, `0` otherwise.
///
/// # Side effects
/// One virtual call and, on success, one event post.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - every test, the threshold and the event record are literal.
pub unsafe fn d_ac_py_set_pole_action(actor: usize) -> u32 {
    if platform::call2(FUN_80056CF0, actor as u32, 0x9D) == 0 {
        return 0;
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_1dd4() != 0 || vcall60_0(actor, 0x3C8) != 0 {
        return 0;
    }
    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() > read_f32(R2_5904_THREE) {
        return 0;
    }
    if platform::call1(FUN_8005E4F0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d8() & 0x800 == 0 {
        return 0;
    }
    vcall60_2(actor, 0x294, DATA_80376070 as u32, 0);
    1
}

/// Resets the sled actor, converts its height and selects the landing branch.
///
/// Sets status bits `0x35`/`0x97`/`0x9F`, zeroes the six motion words, faces
/// the `+0x348` direction and writes the scaled `+0xAC` height into `+0x1DCC`
/// (`8.0 + 16.0 * floor(height * 0.0625)`). The `+0x42C` virtual call receives
/// `400.0`. If `+0x10D4` bit `0` is clear the body sends sound `0x2B`, posts
/// event `0x124`, calls slot `+0x434(0x1C, 0)` and clears `+0x14A4`; otherwise
/// [`d_ac_py_set_pole_action_up`] runs, `+0xEC` becomes `1.0`, the action bit is cleared, the
/// facing byte is flipped and status bit `0x97` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80134280` at `0x80134280` (396 bytes)
/// - Symbol: `dAcPy_c::initializeState_Pole()`
/// - Evidence: `work/ghidra/main-gb/export/80134280_FUN_80134280.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six status-bit writes, ten field writes, one controller call, three virtual
/// calls and one event post.
///
/// # Safety
/// `actor`, its controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the control flow is literal; the fixed-point height conversion was
/// resolved from `main.elf` (`0x8042D7A0` bias, `0.0625`, `16.0`, `8.0`), but
/// the `+0x1DCC` role as the slide height is inferred.
pub unsafe fn d_ac_py_initialize_state_pole(actor: usize) {
    platform::call2(FUN_80056C70, actor as u32, 0x35);
    platform::call2(FUN_80056C70, actor as u32, 0x97);
    platform::call2(FUN_80056C70, actor as u32, 0x9F);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize)
        .set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize)
        .speed()
        .set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize)
        .speed()
        .set_y(f32::from_bits(zero));
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as u32;
    let heading = platform::call2(FUN_80047520, actor as u32, facing);
    crate::game::layouts::DBaseActor::at(actor as usize)
        .angle()
        .set_y((heading as u16) as i16);
    let scaled = acpy_a_fctiwz(
        (crate::game::layouts::DBaseActor::at(actor as usize)
            .pos()
            .x()
            * read_f32(R2_57E4_0_0625)) as f64,
    );
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dcc(
        read_f32(R2_58D0_EIGHT)
            + read_f32(R2_584C_16) * signed_to_double(scaled, R2_58E0_BIAS) as f32,
    );
    vcall60_f64(actor, 0x42C, read_f32(R2_57A0_400) as f64);
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d8() & 0x800 != 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dd0(
            crate::game::layouts::DBaseActor::at(actor as usize)
                .pos()
                .y()
                .to_bits(),
        );
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1 == 0 {
        let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_80370FD0) as f64,
            read_f32(G_80370FD4) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x2B,
        );
        platform::call3(FUN_80057E70, actor as u32, 0x124, 0);
        vcall60_2(actor, 0x434, 0x1C, 0);
        crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(0);
        return;
    }
    platform::call1(0x8013_45C0, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize)
        .speed()
        .set_y(read_f32(R2_58FC_ONE));
    crate::game::layouts::DaPlBase::at(actor as usize)
        .set_flags_10d4(crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & !1);
    crate::game::layouts::DActor::at(actor as usize)
        .set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
    platform::call2(FUN_80056CB0, actor as u32, 0x97);
}

/// Enters action state `1` with controller sound `0x2C`.
///
/// # Original
/// - Ghidra: `FUN_801344E0` at `0x801344E0` (52 bytes)
/// - Symbol: `dAcPy_c::setPoleActionWait()`
/// - Evidence: `work/ghidra/main-gb/export/801344e0_FUN_801344e0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state write and one controller virtual call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - one store and one call, all arguments literal.
pub unsafe fn d_ac_py_set_pole_action_wait(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(1);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370FDC) as f64,
        read_f32(G_80370FE0) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x2C,
    );
}

/// Enters action state `2` with controller sound `0x2D`.
///
/// # Original
/// - Ghidra: `FUN_801345C0` at `0x801345C0` (52 bytes)
/// - Symbol: `dAcPy_c::setPoleActionUp()`
/// - Evidence: `work/ghidra/main-gb/export/801345c0_FUN_801345c0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state write and one controller virtual call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - one store and one call, all arguments literal.
pub unsafe fn d_ac_py_set_pole_action_up(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(2);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370FE8) as f64,
        read_f32(G_80370FEC) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x2D,
    );
}

/// Enters action state `3` with controller sound `0x2E`.
///
/// # Original
/// - Ghidra: `FUN_80134700` at `0x80134700` (52 bytes)
/// - Symbol: `dAcPy_c::setPoleActionDown()`
/// - Evidence: `work/ghidra/main-gb/export/80134700_FUN_80134700.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state write and one controller virtual call.
///
/// # Safety
/// `actor` and its controller must be live.
///
/// # Confidence
/// high - one store and one call, all arguments literal.
pub unsafe fn d_ac_py_set_pole_action_down(actor: usize) {
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(3);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_80370FF4) as f64,
        read_f32(G_80370FF8) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x2E,
    );
}

/// Stops the slide, marks `+0x1DD4 = 5` and re-seeds the horizontal speed.
///
/// # Original
/// - Ghidra: `FUN_80134850` at `0x80134850` (152 bytes)
/// - Symbol: `dAcPy_c::setPoleJump()`
/// - Evidence: `work/ghidra/main-gb/export/80134850_FUN_80134850.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls, one field write and one speed store.
///
/// # Safety
/// `actor`, its `+0x60` vtable and its `+0x348` facing byte must be readable.
///
/// # Confidence
/// medium - the calls and stores are literal; `0x80057650` is only known to be
/// the source of the base speed.
pub unsafe fn d_ac_py_set_pole_jump(actor: usize) {
    vcall60_2(actor, 0x434, 0x1D, 0);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dd4(5);
    vcall60_2(actor, 0x294, G_80375C6C as u32, 0);
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let base = platform::call1(FUN_80057650, actor as u32) as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(DAcPyCBase::at(base).unk_0() * read_f32(WM_FACING_SCALE_TABLE + facing * 4));
}

/// Probes the slide contact with the facing-scaled base speed.
///
/// Runs the `0x801396C0` probe with `3.628` and
/// `base_speed * facing_sign`. On contact it calls slot `+0x434(0x1D, 0)` and
/// writes `+0x1DD4 = 5`.
///
/// # Original
/// - Ghidra: `FUN_801348F0` at `0x801348F0` (148 bytes)
/// - Symbol: `dAcPy_c::setPoleShakeJump()`
/// - Evidence: `work/ghidra/main-gb/export/801348f0_FUN_801348f0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// `true` when the probe reported contact.
///
/// # Side effects
/// One virtual call and one field write on contact.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the arguments and stores are literal; the probe's internal role is
/// outside this lane.
pub unsafe fn d_ac_py_set_pole_shake_jump(actor: usize) -> bool {
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let base = platform::call1(FUN_80057650, actor as u32) as usize;
    let speed = DAcPyCBase::at(base).unk_0() * read_f32(WM_FACING_SCALE_TABLE + facing * 4);
    let hit = call_f64_f64_u32_ret(
        FUN_801396C0,
        read_f32(R2_7838_3_628) as f64,
        speed as f64,
        actor as u32,
    ) != 0;
    if hit {
        vcall60_2(actor, 0x434, 0x1D, 0);
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dd4(5);
    }
    hit
}

/// Advances the slide position or hands off to the sideways branches.
///
/// With `+0x10D4` bit `0` clear the body either returns to the slope when
/// `+0x14A4 != 0` and `0x8005E6F0(actor+0xEA4)` is active, or copies the
/// `+0x1DCC` height back to `+0xAC`, saves `+0xB0` into `+0x1DD0` when bit
/// `0x800` of `+0x10D8` is set, posts the `0x80324F08` transition and adds
/// `+0x13FC` to `+0xB0`. Bit `0x180000` of `+0x10D4` flips the facing and
/// posts `0x80375CAC`; bit `0` flips the facing and posts `0x80375C2C` with
/// argument `1`.
///
/// # Original
/// - Ghidra: `FUN_80134990` at `0x80134990` (276 bytes)
/// - Symbol: `dAcPy_c::executeState_Pole()`
/// - Evidence: `work/ghidra/main-gb/export/80134990_FUN_80134990.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two field writes, one event post, one transition post and one
/// sub-controller query per frame.
///
/// # Safety
/// `actor`, its `+0x60` vtable and its `+0xEA4` state must be live.
///
/// # Confidence
/// high - every branch, record and offset is literal.
pub unsafe fn d_ac_py_execute_state_pole(actor: usize) {
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1 == 0 {
        if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 0x180000 == 0 {
            if !d_ac_py_set_pole_shake_jump(actor) {
                if crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4() != 0
                    && platform::call1(FUN_8005E6F0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
                {
                    d_ac_py_set_pole_jump(actor);
                    return;
                }
                crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DAcPy::at(actor as usize).unk_1dcc().to_bits()));
                if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d8() & 0x800 != 0 {
                    crate::game::layouts::DAcPy::at(actor as usize).set_unk_1dd0(crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
                }
                let _ = interface_call2::<u32>(
                    DATA_80324F08,
                    actor as u32,
                    crate::game::layouts::DaPlBase::at(actor as usize).unk_14a4().wrapping_mul(12),
                    DATA_80324F08 as u32,
                );
                crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DaPlBase::at(actor as usize).unk_13fc());
            }
        } else {
            crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
            vcall60_2(actor, 0x294, G_80375CAC as u32, 0);
        }
        return;
    }
    crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
    vcall60_2(actor, 0x294, G_80375C2C as u32, 1);
}

/// Reports whether the slide can turn after a fast fall/landing exchange.
///
/// Requires virtual slot `+0x3C8` idle, `+0x10D4` bit `0` clear,
/// `+0xEC < 0.0`, `+0x10E0` bits `0x600` clear and `+0x10D8` bits `0x600`
/// set. On success it restores `+0xB0` from `+0x115C`, posts `0x80375EAC` with
/// argument `5` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80134B10` at `0x80134B10` (176 bytes)
/// - Symbol: `dAcPy_c::setKaniActionInitHangHand()`
/// - Evidence: `work/ghidra/main-gb/export/80134b10_FUN_80134b10.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// `1` when the event was posted, `0` otherwise.
///
/// # Side effects
/// One virtual call and, on success, one float restore and one event post.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - all five tests and both stores are literal.
pub unsafe fn d_ac_py_set_kani_action_init_hang_hand(actor: usize) -> u32 {
    if vcall60_0(actor, 0x3C8) != 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1 != 0 {
        return 0;
    }
    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() >= read_f32(R2_5928_ZERO) {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_10e0() & 0x600 != 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d8() & 0x600 == 0 {
        return 0;
    }
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(crate::game::layouts::DaPlBase::at(actor as usize).unk_115c().to_bits()));
    vcall60_2(actor, 0x294, DATA_80375EAC as u32, 5);
    1
}

/// Reports whether one of the two landing hints can be posted.
///
/// Needs `+0x10D8` bit `0x100` and a non-positive `+0xEC`. With status bit
/// `0xA1` the body posts `0x80375EAC` with argument `2`; with bit `0xA2` it
/// posts the same record with argument `0`.
///
/// # Original
/// - Ghidra: `FUN_80134BC0` at `0x80134BC0` (192 bytes)
/// - Symbol: `dAcPy_c::setKaniHangAction()`
/// - Evidence: `work/ghidra/main-gb/export/80134bc0_FUN_80134bc0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// `1` when an event was posted, `0` otherwise.
///
/// # Side effects
/// Up to two status queries and one event post.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the two hints and their arguments are literal.
pub unsafe fn d_ac_py_set_kani_hang_action(actor: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(actor as usize).flags_10d8() & 0x100 == 0 {
        return 0;
    }
    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() > read_f32(R2_5928_ZERO) {
        return 0;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 0xA1) != 0 {
        vcall60_2(actor, 0x294, DATA_80375EAC as u32, 2);
        return 1;
    }
    if platform::call2(FUN_80056CF0, actor as u32, 0xA2) != 0 {
        vcall60_2(actor, 0x294, DATA_80375EAC as u32, 0);
        return 1;
    }
    0
}

/// Clears the countdown and re-arms the actor for the next state.
///
/// Zeroes `+0x10C`/`+0x110`/`+0x114`/`+0xEC`, clears the heading at `+0x102`,
/// sends sound `0x52`, sets status bit `8`, disarms `+0xEA4`, calls slot
/// `+0x434(0x33, 0)` and slot `+0x43C(6)`, writes `8` to `+0x2518` and copies
/// `+0x14A0` into `+0x14A4`.
///
/// # Original
/// - Ghidra: `FUN_801376D0` at `0x801376D0` (200 bytes)
/// - Symbol: `dAcPy_c::initializeState_Quake()`
/// - Evidence: `work/ghidra/main-gb/export/801376d0_FUN_801376d0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four zero stores, one heading clear, one controller call, two status/state
/// calls, two virtual calls and two field writes.
///
/// # Safety
/// `actor`, its controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - every call and store is literal.
pub unsafe fn d_ac_py_initialize_state_quake(actor: usize) {
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803711A4) as f64,
        read_f32(G_803711A8) as f64,
        0x52,
    );
    platform::call2(FUN_80056C70, actor as u32, 8);
    platform::call2(FUN_8005E3B0, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0);
    vcall60_2(actor, 0x434, 0x33, 0);
    vcall60_1(actor, 0x43C, 6);
    crate::game::layouts::DAcPy::at(actor as usize).set_unk_2518(8);
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a4(crate::game::layouts::DaPlBase::at(actor as usize).unk_14a0());
}

/// Disarms the countdown state and re-faces the actor.
///
/// Runs `0x8005E460(actor+0xEA4, 0)`, asks virtual slot `+0x444` for the
/// heading of `+0x348`, stores it at `+0x102` and clears status bit `8`.
///
/// # Original
/// - Ghidra: `FUN_801377A0` at `0x801377A0` (92 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Quake()`
/// - Evidence: `work/ghidra/main-gb/export/801377a0_FUN_801377a0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state call, one virtual call, one halfword store and one bit clear.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the call order and arguments are literal.
pub unsafe fn d_ac_py_finalize_state_quake(actor: usize) {
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0);
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as u32;
    let heading = vcall60_1(actor, 0x444, facing);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((heading as u16) as i16);
    platform::call2(FUN_80056CB0, actor as u32, 8);
}

/// Ages the `+0x2518` timer and runs the countdown update.
///
/// Decrements `+0x2518` when non-zero; at zero it reloads `5` and calls virtual
/// slot `+0x43C(8)`. It then runs the `0x801378B0` effect emitter and, when both
/// `+0x14AC` and `+0x14A8` are zero, posts `0x80375C2C` with argument `1`.
///
/// # Original
/// - Ghidra: `FUN_80137800` at `0x80137800` (168 bytes)
/// - Symbol: `dAcPy_c::executeState_Quake()`
/// - Evidence: `work/ghidra/main-gb/export/80137800_FUN_80137800.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One timer update, up to two virtual calls and one event post.
///
/// # Safety
/// `actor` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the timer and branch are literal; the emitter is called by raw
/// address because `0x801378B0` builds an unmodelled 24-byte stack record.
pub unsafe fn d_ac_py_execute_state_quake(actor: usize) {
    let timer = crate::game::layouts::DAcPy::at(actor as usize).unk_2518();
    if timer != 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_2518(timer - 1);
    }
    if crate::game::layouts::DAcPy::at(actor as usize).unk_2518() == 0 {
        crate::game::layouts::DAcPy::at(actor as usize).set_unk_2518(5);
        vcall60_1(actor, 0x43C, 8);
    }
    platform::call1(FUN_801378B0, actor as u32);
    if crate::game::layouts::DaPlBase::at(actor as usize).unk_14ac() == 0
        && crate::game::layouts::DaPlBase::at(actor as usize).unk_14a8() == 0
    {
        vcall60_2(actor, 0x294, G_80375C2C as u32, 1);
    }
}

/// Clears status bit `6` and disarms the `+0xEA4` state.
///
/// # Original
/// - Ghidra: `FUN_801379B0` at `0x801379B0` (60 bytes)
/// - Symbol: `dAcPy_c::finalizeState_ElecShock()`
/// - Evidence: `work/ghidra/main-gb/export/801379b0_FUN_801379b0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One status-bit clear and one state call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - two literal calls.
pub unsafe fn d_ac_py_finalize_state_elec_shock(actor: usize) {
    platform::call2(FUN_80056CB0, actor as u32, 6);
    platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0);
}

/// Posts the countdown event when the `+0x14A8` timer has run out.
///
/// When the `0x80137B20` gate returns zero the body posts `0x80375C2C` with
/// argument `1`, sends sound `0x52` with the two BSS samples and calls virtual
/// slot `+0x450(0, 1)`.
///
/// # Original
/// - Ghidra: `FUN_801379F0` at `0x801379F0` (156 bytes)
/// - Symbol: `dAcPy_c::executeState_ElecShock()`
/// - Evidence: `work/ghidra/main-gb/export/801379f0_FUN_801379f0.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls, one controller call and one event post.
///
/// # Safety
/// `actor`, its `+0x60` vtable and its controller must be live.
///
/// # Confidence
/// high - the gate, the record and all arguments are literal.
pub unsafe fn d_ac_py_execute_state_elec_shock(actor: usize) {
    if platform::call1(FUN_80137B20, actor as u32) != 0 {
        return;
    }
    vcall60_2(actor, 0x294, G_80375C2C as u32, 1);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803711A4) as f64,
        read_f32(G_803711A8) as f64,
        0x52,
    );
    vcall60_2(actor, 0x450, 0, 1);
}

/// Fires the `0x13C` event and seeds the `+0x14A8` countdown.
///
/// Calls virtual slot `+0x434(0x30, 0)`, posts event `0x13C`, sends sound `0x52`
/// with the two BSS samples and writes `0x3C` to `+0x14A8`.
///
/// # Original
/// - Ghidra: `FUN_80137A90` at `0x80137A90` (132 bytes)
/// - Symbol: `dAcPy_c::initElecShock()`
/// - Evidence: `work/ghidra/main-gb/export/80137a90_FUN_80137a90.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call, one event post, one controller call and one state write.
///
/// # Safety
/// `actor`, its `+0x60` vtable and its controller must be live.
///
/// # Confidence
/// high - every call and the countdown value are literal.
pub unsafe fn d_ac_py_init_elec_shock(actor: usize) {
    vcall60_2(actor, 0x434, 0x30, 0);
    platform::call3(FUN_80057E70, actor as u32, 0x13C, 0);
    let controller = crate::game::layouts::DAcPy::at(actor as usize).model() as usize;
    vcall_f64_f64_u32(
        controller,
        0x5C,
        read_f32(G_803711A4) as f64,
        read_f32(G_803711A8) as f64,
        0x52,
    );
    crate::game::layouts::DaPlBase::at(actor as usize).set_unk_14a8(0x3C);
}

/// Ticks the countdown effect and reports whether `+0x14A8` is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80137B20` at `0x80137B20` (60 bytes)
/// - Symbol: `dAcPy_c::executeElecShock()`
/// - Evidence: `work/ghidra/main-gb/export/80137b20_FUN_80137b20.c`
///
/// # Arguments
/// * `actor` - sliding player.
///
/// # Returns
/// `1` while the `+0x14A8` countdown is non-zero, `0` at zero.
///
/// # Side effects
/// One call to the `0x80137B60` emitter.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the `(-x | x) >> 31` normalisation is literal; `0x80137B60` is
/// called by raw address for the same stack-record reason as `0x801378B0`.
pub unsafe fn d_ac_py_execute_elec_shock(actor: usize) -> u32 {
    platform::call1(FUN_80137B60, actor as u32);
    (crate::game::layouts::DaPlBase::at(actor as usize).unk_14a8() != 0) as u32
}
/// Toggles the special-move hook for the status-bit `0x72` case.
///
/// # Original
/// - Ghidra: `FUN_80140590` at `0x80140590` (72 bytes)
/// - Symbol: `dAcPy_c::initializeDemoControl()`
/// - Evidence: `work/ghidra/main-gb/export/80140590_FUN_80140590.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8012E5A0`, then `0x8013C3A0(object)` when status bit `0x72` is set.
///
/// # Safety
/// `object` must be live and its status words readable.
///
/// # Confidence
/// medium - the bit test and both calls are literal, but Ghidra prints
/// `0x8012E5A0` with no argument although `object` is still in `r3`.
pub unsafe fn d_ac_py_initialize_demo_control(object: usize) {
    platform::call1(FUN_8012E5A0, object as u32);
    if platform::call2(FUN_80056CF0, object as u32, 0x72) != 0 {
        platform::call1(W90_FUN_8013C3A0, object as u32);
    }
}

/// Resets one colour record and its controller fields.
///
/// # Original
/// - Ghidra: `FUN_80140670` at `0x80140670` (108 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoCannonWarp()`
/// - Evidence: `work/ghidra/main-gb/export/80140670_FUN_80140670.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the controller's `+0x5C` slot with three floats and `0x7F`, then
/// writes `+0x114` (`0.0`), `+0x118` (`-4.0`) and `+0x1550` (`0x3C`).
///
/// # Safety
/// `object + 0x2A64` must point at a live controller with a readable vtable.
///
/// # Confidence
/// medium - the slot call, the two constant stores and the timer are literal;
/// the two data symbols are read as floats because the export casts them to
/// `double`.
pub unsafe fn d_ac_py_initialize_state_demo_cannon_warp(object: usize) {
    let controller = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let vtable = platform::read_u32(controller) as usize;
    let slot = ActUnk80140670VtableView::at(vtable).unk_5c() as usize;
    let apply = crate::platform::guest_fn!(slot, fn(f64, f64, f64, usize, u32));
    apply(
        read_f32(W90_DATA_803713C0) as f64,
        read_f32(W90_DATA_803713C4) as f64,
        read_f32(R2_5928_ZERO) as f64,
        controller,
        0x7F,
    );
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    crate::game::layouts::DAcPy::at(object as usize).set_unk_1550(0x3C);
}

/// Runs the special-move contact path for one input mode.
///
/// # Original
/// - Ghidra: `FUN_80140AF0` at `0x80140AF0` (312 bytes)
/// - Symbol: `dAcPy_c::setDokanIn(daPlBase_c::DokanDir_e)`
/// - Evidence: `work/ghidra/main-gb/export/80140af0_FUN_80140af0.c`
///
/// # Arguments
/// * `object` - player.
/// * `mode` - `0` or `1`; other values fall through the two contact branches.
///
/// # Returns
/// The contact dispatcher's result (`0` or `1`), or `0` when status bit
/// `0x7E` is set.
///
/// # Side effects
/// May call `0x8004F300`, `0x8005E500`/`0x8005E4F0`, `0x800714D0`
//// `0x800717A0` and `0x8004F480`, and may copy the `+0x3FC..+0x404` triple
/// from the partner actor.
///
/// # Safety
/// `object` and its `+0x1EC`/`+0x3FC` sub-records must be live; `mode == 0`
/// additionally needs the `0x8012DBE0` partner object.
///
/// # Confidence
/// medium - every branch and store is literal, but `0x8005E4F0` is called on
/// `0x8012DBE0`'s result while `0x800714D0` keeps using `object`, which the
/// export leaves implicit.
pub unsafe fn d_ac_py_set_dokan_in(object: usize, mode: i32) -> u32 {
    if platform::call2(FUN_80056CF0, object as u32, 0x7E) != 0 {
        return 0;
    }
    let partner = platform::call1(FUN_8012DBE0, object as u32) as usize;
    if partner == 0 {
        return platform::call2(W90_FUN_8004F300, object as u32, mode as u32);
    }
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 3]);
    if mode == 1 {
        if platform::call1(FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
            && platform::call3(
                W90_FUN_800714D0,
                (object + 0x1EC) as u32,
                (object + 0x3FC) as u32,
                scratch.as_mut_ptr() as u32,
            ) != 0
            && platform::call3(W90_FUN_8004F480, object as u32, scratch[0], 1) != 0
        {
            return 1;
        }
    } else if mode == 0
        && platform::call1(FUN_8005E4F0, (partner + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        && platform::call3(
            W90_FUN_800717A0,
            (object + 0x1EC) as u32,
            (object + 0x3FC) as u32,
            scratch.as_mut_ptr() as u32,
        ) != 0
    {
        DaPlBase::at(partner).set_unk_3fc(crate::game::layouts::DaPlBase::at(object as usize).unk_3fc());
        DaPlBase::at(partner).set_unk_400(crate::game::layouts::DaPlBase::at(object as usize).unk_400());
        DaPlBase::at(partner).set_unk_404(crate::game::layouts::DaPlBase::at(object as usize).unk_404());
        if platform::call3(W90_FUN_8004F480, partner as u32, scratch[0], 0) != 0 {
            return 1;
        }
    }
    0
}

/// Leaves the special-move state and restores the vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80140CD0` at `0x80140CD0` (116 bytes)
/// - Symbol: `dAcPy_c::initialSwim()`
/// - Evidence: `work/ghidra/main-gb/export/80140cd0_FUN_80140cd0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts the `0x80375E6C` event through the `+0x294` slot, calls
/// `0x8004E290`, `0x8004DE50` and `0x800543E0(object, 0)`, and stores `-1.0`
/// at `+0xEC`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - all calls and the `-1.0` store are literal.
pub unsafe fn d_ac_py_initial_swim(object: usize) {
    let vtable = platform::read_u32(object + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let slot = ActUnk80140cd0VtableView::at(vtable).unk_294() as usize;
    let post = crate::platform::guest_fn!(slot, fn(usize, u32, u32));
    post(object, W90_DATA_80375E6C as u32, 0);
    platform::call3(FUN_8004E290, object as u32, W90_DATA_8035476C as u32, 0);
    platform::call1(W90_FUN_8004DE50, object as u32);
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_58BC_NEG1)));
    platform::call2(W90_FUN_800543E0, object as u32, 0);
}

/// Posts the second special-move exit event.
///
/// # Original
/// - Ghidra: `FUN_80140DB0` at `0x80140DB0` (96 bytes)
/// - Symbol: `dAcPy_c::initialBlockJumpBelow()`
/// - Evidence: `work/ghidra/main-gb/export/80140db0_FUN_80140db0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8004E100`, posts `0x803765B0` through the `+0x294` slot with
/// argument `1`, then calls `0x8004E290(object, 0x80354BEC, 0)`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the event post and the name call are literal; Ghidra prints
/// `0x8004E100()` without the actor, which the listing passes in `r3`.
pub unsafe fn d_ac_py_initial_block_jump_below(object: usize) {
    // observed 0x80140DC4: `r3` is still the actor.
    platform::call1(FUN_8004E100, object as u32);
    let vtable = platform::read_u32(object + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let slot = ActUnk80140db0VtableView::at(vtable).unk_294() as usize;
    let post = crate::platform::guest_fn!(slot, fn(usize, u32, u32));
    post(object, W90_DATA_803765B0 as u32, 1);
    platform::call3(FUN_8004E290, object as u32, W90_DATA_80354BEC as u32, 0);
}

/// Raises the shared flag byte and runs the per-character contact path.
///
/// # Original
/// - Ghidra: `FUN_80140E10` at `0x80140E10` (208 bytes)
/// - Symbol: `dAcPy_c::setCreateAction(int)`
/// - Evidence: `work/ghidra/main-gb/export/80140e10_FUN_80140e10.c`
///
/// # Arguments
/// * `object` - player.
/// * `arg` - forwarded unchanged to `0x8004DB00`.
///
/// # Returns
/// Nothing; returns early when both the character test and `0x80138DD0`
/// accept the actor.
///
/// # Side effects
/// ORs `9` into the `r13 - 0x5988` player byte. In the `0x80354E80` bit-`1`
/// case it calls `0x8005FC40`/`0x8005E9A0` and writes the contacted object's
/// `+0x1564`; otherwise it calls `0x8004DB00`.
///
/// # Safety
/// `object` must be live; the contact handle returned by `0x8005E9A0` must be
/// writable at `+0x1564`.
///
/// # Confidence
/// medium - the flag write and both tables are literal; the sign-extended
/// character id is used as a word index, which is only valid for the four
/// player ids.
pub unsafe fn d_ac_py_set_create_action(object: usize, arg: u32) {
    platform::write_u8(SDA_5988_BYTE, platform::read_u8(SDA_5988_BYTE) | 9);
    let character = (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8;
    if platform::call1(W90_FUN_80061110, character as i32 as u32) != 0
        && platform::call1(W90_FUN_80138DD0, object as u32) != 0
    {
        return;
    }
    let index = platform::read_u32(G_80354E60 + character as i32 as usize * 4) as usize;
    if platform::read_u32(W90_MASK_80354E80 + index * 4) & 2 == 0 {
        platform::call2(W90_FUN_8004DB00, object as u32, arg);
    } else {
        let handle = crate::platform::call1(W90_FUN_8005FC40, character as u8 as u32);
        let contacted = platform::call3(
            W90_FUN_8005E9A0,
            (object + 0xAC) as u32,
            handle,
            object as u32,
        ) as usize;
        if contacted != 0 {
            let kind = platform::call1(W90_FUN_8005FC50, (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as u32);
            DAcPy::at(contacted).set_unk_1564(kind);
        }
    }
}

/// Refreshes the contact state for status bit `0x65`.
///
/// # Original
/// - Ghidra: `FUN_80140EE0` at `0x80140EE0` (88 bytes)
/// - Symbol: `dAcPy_c::initChangeInit()`
/// - Evidence: `work/ghidra/main-gb/export/80140ee0_FUN_80140ee0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8004E100(object)` when the bit is clear and `0x800511A0(object)`
/// otherwise, then `0x8006A7F0` with the sign-extended character id.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// medium - the branch and the calls are literal, but `0x8004E100` is
/// declared void and receives `object` here while [`d_ac_py_initial_block_jump_below`] calls it
/// with no argument.
pub unsafe fn d_ac_py_init_change_init(object: usize) {
    if platform::call2(FUN_80056CF0, object as u32, 0x65) == 0 {
        platform::call1(FUN_8004E100, object as u32);
    } else {
        platform::call1(W90_FUN_800511A0, object as u32);
    }
    platform::call1(
        W90_FUN_8006A7F0,
        (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
    );
}

/// Applies the special-move class table and starts the matching sound.
///
/// # Original
/// - Ghidra: `FUN_80141140` at `0x80141140` (476 bytes)
/// - Symbol: `dAcPy_c::initChangeNormal()`
/// - Evidence: `work/ghidra/main-gb/export/80141140_FUN_80141140.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing; every path ends in one `0x80057E70` sound or a bare return.
///
/// # Side effects
/// Writes `+0x153E = 0x1E` and `+0x153F = class`, adjusts `+0xB0` by the
/// height-table delta, and calls `0x80057E70` with sound `0x111`..`0x115`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - both vtable calls, the height delta, the class table and the whole
/// sound ladder are literal.
pub unsafe fn d_ac_py_init_change_normal(object: usize) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_153e(0x1E);
    let vtable = platform::read_u32(object + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let slot = ActUnk80141140VtableView::at(vtable).unk_e8() as usize;
    let select = crate::platform::guest_fn!(slot, fn(usize, i32) -> u32);
    let first = select(object, crate::game::layouts::DAcPy::at(object as usize).unk_14dc() as u8 as i8 as i32);
    let second = select(object, -1);
    if platform::call2(FUN_80056CF0, object as u32, 0x34) != 0 {
        let delta = read_f32(W90_TBL_802F4FB8 + (second & 0xFF) as usize * 4)
            - read_f32(W90_TBL_802F4FB8 + (first & 0xFF) as usize * 4);
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(crate::game::layouts::DBaseActor::at(object as usize).pos().y() + delta);
    }
    let class = platform::read_u32(
        W90_DATA_802F4FC4
            + (second & 0xFF) as usize * 4
            + (first & 0xFF) as usize * 0xC,
    ) as u8 as i8;
    crate::game::layouts::DAcPy::at(object as usize).set_unk_153f(class as u8);
    let class = class as i32 as u32;
    if class > 1 {
        if class.wrapping_sub(5) < 2 {
            let kind = crate::game::layouts::DaPlBase::at(object as usize).powerup();
            if kind == 4 {
                platform::call3(FUN_80057E70, object as u32, 0x114, 0);
                return;
            }
            if kind == 5 {
                platform::call3(FUN_80057E70, object as u32, 0x115, 0);
                return;
            }
            if kind != 2 && kind != 6 {
                platform::call3(FUN_80057E70, object as u32, 0x111, 0);
                return;
            }
            platform::call3(FUN_80057E70, object as u32, 0x112, 0);
            return;
        }
        if class != 3 {
            if class != 2 && class != 4 {
                return;
            }
            platform::call3(FUN_80057E70, object as u32, 0x113, 0);
            return;
        }
    }
    let kind = crate::game::layouts::DaPlBase::at(object as usize).powerup();
    if kind == 4 {
        platform::call3(FUN_80057E70, object as u32, 0x114, 0);
    } else if kind == 5 {
        platform::call3(FUN_80057E70, object as u32, 0x115, 0);
    } else {
        platform::call3(FUN_80057E70, object as u32, 0x112, 0);
    }
}

/// Stores the special-move mode and runs the two dependent refreshes.
///
/// # Original
/// - Ghidra: `FUN_80141460` at `0x80141460` (92 bytes)
/// - Symbol: `dAcPy_c::setChange(int)`
/// - Evidence: `work/ghidra/main-gb/export/80141460_FUN_80141460.c`
///
/// # Arguments
/// * `object` - player.
/// * `mode` - stored at `+0x153D` and forwarded to `0x802DCBFC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x153D`, calls `0x802DCBFC(object, mode, 0x80325230)`, then
/// `0x801414C0` and `0x80142030`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the store and the three calls are literal.
pub unsafe fn d_ac_py_set_change(object: usize, mode: u32) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_153d(mode as u8);
    // observed 0x80141470..0x80141490: sign-extended low byte of `mode`
    // indexes the 0x80325230 table; r4 keeps `mode` and r5 the table base.
    let _ = interface_call3::<u32>(
        W90_DATA_80325230,
        object as u32,
        ((mode as u8 as i8 as i32).wrapping_mul(12)) as u32,
        mode,
        W90_DATA_80325230 as u32,
    );
    // observed: `bl 0x801414C0`; its guest calls run in its own frame.
    platform::in_frame(0x8014_14C0, || d_ac_py_update_change(object));
    platform::call1(W90_FUN_80142030, object as u32);
}

/// Advances the special-move countdown and starts the move when it expires.
///
/// # Original
/// - Ghidra: `FUN_801414C0` at `0x801414C0` (188 bytes)
/// - Symbol: `dAcPy_c::updateChange()`
/// - Evidence: `work/ghidra/main-gb/export/801414c0_FUN_801414c0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// `1` when the move started, otherwise `0`.
///
/// # Side effects
/// Decrements the byte at `+0x153E` while `+0x153D` is below `2`; on a
/// successful `0x802DCBFC(object, 0x80325248)` test it writes `+0x124 = 1`,
/// calls `0x80142660` and `0x800543E0(object, 1)` and clears `+0x3B0`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the signed comparison, the countdown and the success ladder are
/// literal.
pub unsafe fn d_ac_py_update_change(object: usize) -> u32 {
    if (crate::game::layouts::DAcPy::at(object as usize).unk_153d() as i8) < 2 {
        if crate::game::layouts::DAcPy::at(object as usize).unk_153e() != 0 {
            let value = crate::game::layouts::DAcPy::at(object as usize).unk_153e().wrapping_sub(1);
            crate::game::layouts::DAcPy::at(object as usize).set_unk_153e(value);
        }
        // observed 0x80141508..0x80141524: index +0x153D, table 0x80325248.
        let probe = interface_call2::<u32>(
            W90_DATA_80325248,
            object as u32,
            ((crate::game::layouts::DAcPy::at(object as usize).unk_153d() as i8 as i32).wrapping_mul(12)) as u32,
            W90_DATA_80325248 as u32,
        );
        if probe == 0 {
            return 0;
        }
        crate::game::layouts::DBaseActor::at(object as usize).set_draw_enabled(true);
        platform::call2(W90_FUN_80142660, object as u32, 0);
        platform::call2(W90_FUN_800543E0, object as u32, 1);
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_3b0(0);
        1
    } else {
        d_ac_py_set_change(object, 0);
        0
    }
}

/// Posts the special-move event for one mode and raises a sound request.
///
/// # Original
/// - Ghidra: `FUN_80141640` at `0x80141640` (168 bytes)
/// - Symbol: `dAcPy_c::setFireBallDamage(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80141640_FUN_80141640.c`
///
/// # Arguments
/// * `object` - player.
/// * `mode` - `1` posts `0x2D`, `2` posts `0x2E`, anything else `0x35`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `+0x434` vtable post, then `0x800D8BB0(r13-0x5678, char, 7, 0, 0)`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live; the shared sound object at
/// `r13 - 0x5678` must exist.
///
/// # Confidence
/// high - the three-way event choice and the five-argument sound call are
/// literal.
pub unsafe fn d_ac_py_set_fire_ball_damage(object: usize, mode: i32) {
    let vtable = platform::read_u32(object + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let slot = ActUnk80141640VtableView::at(vtable).unk_434() as usize;
    let post = crate::platform::guest_fn!(slot, fn(usize, u32, u32));
    let event = if mode == 1 {
        0x2D
    } else if mode == 2 {
        0x2E
    } else {
        0x35
    };
    post(object, event, 0);
    platform::call5(
        FUN_800D8BB0,
        platform::read_u32(SDA_5678_WORD),
        (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
        7,
        0,
        0,
    );
}
/// Runs the player's special-move contact dispatcher.
///
/// The two incoming records supply both actors; the move id from `+0x2D` then
/// selects the `0x13`/`0x1`/`0x7`/`0xD`/`0x8` ladders. Every exit publishes
/// `0`, `1` or `3` in `r3`.
///
/// # Original
/// - Ghidra: `FUN_801416F0` at `0x801416F0` (872 bytes)
/// - Symbol: `dAcPy_c::ccCheckAttack(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801416f0_FUN_801416f0.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3`/`r4` are the two records
///   the export printed as that helper's "return". `r3` is set explicitly to
///   `result` before the epilogue `bl`.
///
/// # Arguments
/// * `second` - incoming `r3`, the player record whose `+0xA1` bit is
///   set by the successful ladders.
/// * `first` - incoming `r4`, the contact record carrying `+0x2C`/`+0x2D`.
///
/// # Returns
/// `0`, `1` or `3`, the value published in `r3` on every exit.
///
/// # Side effects
/// May post moves through vtable slots `+0x3F0`/`+0x3F4`, write `+0x2A84`,
/// `+0x10C` and the `0x8042B840` height word.
///
/// # Safety
/// Both actor records and their `+0x60` vtables must be live.
///
/// # Confidence
/// medium - the whole ladder and the register roles are literal, but the
/// meaning of the `+0x2D` move ids is inferred.
pub unsafe fn d_ac_py_cc_check_attack(second: usize, first: usize) -> u32 {
    let object = DCc::at(first).owner() as usize;
    let partner = DCc::at(second).owner() as usize;
    let result: u32 = 'done: {
        if DCc::at(first).unk_2c() < 2 {
            if DAcPy::at(partner).unk_2a84() != 0 {
                break 'done 0;
            }
            if DActor::at(object as usize).kind() as i8 == 1 {
                if DAcPy::at(object as usize).unk_2a84() != 0 {
                    break 'done 0;
                }
                if platform::call2(W90_FUN_80047580, partner as u32, object as u32) != 0 {
                    break 'done 0;
                }
            }
        }
        if DCc::at(first).unk_2d() == 0x0B {
            if DActor::at(object as usize).kind() as i8 == 1 {
                if platform::call2(W90_FUN_8013A150, object as u32, partner as u32) == 0 {
                    platform::call2(W90_FUN_8013A150, partner as u32, object as u32);
                }
            }
            break 'done 1;
        }
        let vtable = platform::read_u32(partner + DAcPy::OFFSET_VPTR) as usize;
        if platform::call1(ActUnk801416f0VtableView::at(vtable).unk_3f0() as usize, partner as u32) != 0 {
            break 'done 0;
        }
        let move_id = DCc::at(first).unk_2d() as u32;
        if move_id.wrapping_sub(0x13) < 3 {
            let object_vtable = platform::read_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
            let get_object_char = crate::platform::guest_fn!(DAcPyCObjectVtable::at(object_vtable).unk_6c() as usize, fn(usize) -> usize);
            let object_char = platform::read_u8(get_object_char(object)) as i8;
            let partner_vtable = platform::read_u32(partner + DAcPy::OFFSET_VPTR) as usize;
            let get_partner_char = crate::platform::guest_fn!(DAcPyCPartnerVtable::at(partner_vtable).unk_6c() as usize, fn(usize) -> usize);
            let partner_char = platform::read_u8(get_partner_char(partner)) as i8;
            if partner_char != object_char
                && platform::call2(FUN_80056CF0, partner as u32, 0x2C) == 0
            {
                if platform::call2(FUN_80056CF0, partner as u32, 0x51) == 0 {
                    DAcPy::at(partner).set_unk_2a84(0x1E);
                    let current_vtable = platform::read_u32(partner + DAcPy::OFFSET_VPTR) as usize;
                    let slot = DAcPyCCurrentVtable::at(current_vtable).unk_3f4() as usize;
                    let start = crate::platform::guest_fn!(slot, fn(usize, u32, u32) -> u32);
                    if start(partner, DCc::at(first).owner(), 6) == 0 {
                        break 'done 0;
                    }
                } else {
                    let side = DActor::at(object as usize).facing() as usize;
                    DBaseActor::at(partner).set_forward_speed(f32::from_bits(platform::read_u32(G_SIDE_TABLE_8042B840 + side * 4)));
                    DAcPy::at(partner).set_unk_2a84(0);
                }
                d_ac_py_set_fire_ball_damage(
                    partner,
                    DCc::at(first).unk_2d() as i32,
                );
            }
            break 'done 1;
        }
        if move_id.wrapping_sub(1) < 2 {
            let object_vtable = platform::read_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
            let get_object_char = crate::platform::guest_fn!(DAcPyCObjectVtable::at(object_vtable).unk_6c() as usize, fn(usize) -> usize);
            let object_char = platform::read_u8(get_object_char(object)) as i8;
            let partner_vtable = platform::read_u32(partner + DAcPy::OFFSET_VPTR) as usize;
            let get_partner_char = crate::platform::guest_fn!(DAcPyCPartnerVtable::at(partner_vtable).unk_6c() as usize, fn(usize) -> usize);
            let partner_char = platform::read_u8(get_partner_char(partner)) as i8;
            if partner_char != object_char
                && platform::call2(FUN_80056CF0, partner as u32, 0x2C) == 0
            {
                d_ac_py_set_fire_ball_damage(
                    partner,
                    DCc::at(first).unk_2d() as i32,
                );
            }
            break 'done 1;
        }
        if move_id == 7 || move_id == 0x0D {
            let boosted = platform::call2(FUN_80056CF0, partner as u32, 0x36) != 0
                || platform::call2(FUN_80056CF0, partner as u32, 0x33) != 0
                || platform::call2(FUN_80056CF0, partner as u32, 0x34) != 0
                || platform::call2(FUN_80056CF0, partner as u32, 0x37) != 0
                || platform::call2(FUN_80056CF0, partner as u32, 0x35) != 0;
            let level = if boosted { 5 } else { 3 };
            let vtable = platform::read_u32(partner + DAcPy::OFFSET_VPTR) as usize;
            let start = crate::platform::guest_fn!(ActUnk801416f0VtableView::at(vtable).unk_3f4() as usize, fn(usize, usize, u32) -> u32);
            if start(partner, object, level) != 0 {
                if DCc::at(first).unk_2d() == 7 {
                    platform::call1(W90_FUN_80048C40, object as u32);
                }
                platform::call2(W90_FUN_80054230, partner as u32, object as u32);
            }
            break 'done 1;
        }
        if move_id == 8 {
            let vtable = platform::read_u32(partner + DAcPy::OFFSET_VPTR) as usize;
            let start = crate::platform::guest_fn!(ActUnk801416f0VtableView::at(vtable).unk_3f4() as usize, fn(usize, u32, u32) -> u32);
            start(partner, DCc::at(first).owner(), 5);
            break 'done 1;
        }
        0
    };
    result
}

/// Sideways push between two players who touch.
///
/// # Original
/// - Ghidra: `FUN_80141BF0` at `0x80141BF0` (212 bytes)
/// - Symbol: `dAcPy_c::ccCheckSideHit(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80141bf0_FUN_80141bf0.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3`/`r4` are the two actor
///   records the export printed as that helper's "return". `r3` is set
///   explicitly to `1` before the epilogue `bl`.
///
/// # Arguments
/// * `second` - incoming `r3`, the parent record whose `+0x04` is the partner.
/// * `first` - incoming `r4`, the contact record whose `+0x04` is the object.
///
/// # Returns
/// `1`, the value published in `r3` on every exit.
///
/// # Side effects
/// Calls `0x8004DD00(first object)`. On a zero result it reads slot `+0xE8`
/// from both actors and submits the height from the `0x802F510C` table through
/// `0x80053940`; otherwise it submits `1.0`.
///
/// # Safety
/// Both actors and their vtable slots must be live.
///
/// # Confidence
/// medium - the two branches and the table lookup are literal, but the
/// table base `0x802F510C` and the `0x80053940` argument order are inferred
/// from the folded address expression.
pub unsafe fn d_ac_py_cc_check_side_hit(second: usize, first: usize) -> u32 {
    let object = DCc::at(first).owner() as usize;
    let partner = DCc::at(second).owner() as usize;
    let submit = crate::platform::guest_fn!(W90_FUN_80053940, fn(f64, u32, u32, u32, u32));
    if platform::call1(FUN_8004DD00, object as u32) == 0 {
        let partner_vtable = platform::read_u32(partner + DAcPy::OFFSET_VPTR) as usize;
        let partner_slot = crate::platform::guest_fn!(DAcPyCPartnerVtable::at(partner_vtable).unk_e8() as usize, fn(usize, u32) -> u32);
        let partner_side = partner_slot(partner, (-1i32) as u32);
        let object_vtable = platform::read_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
        let object_slot = crate::platform::guest_fn!(DAcPyCObjectVtable::at(object_vtable).unk_e8() as usize, fn(usize, u32) -> u32);
        let object_side = object_slot(object, (-1i32) as u32);
        let height = read_f32(
            W90_TBL_802F510C
                + (object_side & 0xFF) as usize * 4
                + (partner_side & 0xFF) as usize * 0xC,
        );
        submit(height as f64, partner as u32, second as u32, first as u32, 0);
    } else {
        submit(
            read_f32(R2_58FC_ONE) as f64,
            partner as u32,
            second as u32,
            first as u32,
            0,
        );
    }
    1
}

/// Copies one colour record selected by the player variant.
///
/// # Original
/// - Ghidra: `FUN_80141E30` at `0x80141E30` (96 bytes)
/// - Symbol: `dAcPy_c::setCcDataDirect()`
/// - Evidence: `work/ghidra/main-gb/export/80141e30_FUN_80141e30.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14E4`/`+0x164`, the Y value at `+0x14E8`/`+0x168` (record Y plus
/// `+0x2A74` and `+0x2A70`), and the two words at `+0x16C`/`+0x170`.
///
/// # Safety
/// `object` must be live and the `0x80325260` pointer table must be
/// initialised.
///
/// # Confidence
/// medium - the index chain and the three stores are literal, but the role of
/// the `0x802F50A8` table (a second index level) is inferred.
pub unsafe fn d_ac_py_set_cc_data_direct(object: usize) {
    let variant = crate::game::layouts::DaPlBase::at(object).powerup() as usize;
    let index =
        platform::read_u32(W90_TBL_802F50A8 + variant * 4) as usize;
    let record = platform::read_u32(W90_PTR_80325260 + index * 4) as usize;
    let first = DAcPyCRecord::at(record).unk_0().to_bits();
    crate::game::layouts::DAcPy::at(object as usize).set_unk_14e4(f32::from_bits(first));
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_1c(f32::from_bits(first));
    let y = crate::game::layouts::DAcPy::at(object as usize).unk_2a74() + DAcPyCRecord::at(record).unk_4() + crate::game::layouts::DAcPy::at(object as usize).unk_2a70();
    crate::game::layouts::DAcPy::at(object as usize).set_unk_14e8(y);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_20(y);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_24(DAcPyCRecord::at(record).unk_8());
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_28(DAcPyCRecord::at(record).unk_c());
}

/// Builds the colour record from the model's face word.
///
/// # Original
/// - Ghidra: `FUN_80141E90` at `0x80141E90` (80 bytes)
/// - Symbol: `dAcPy_c::setCcAtNetPunch()`
/// - Evidence: `work/ghidra/main-gb/export/80141e90_FUN_80141e90.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1235 = 8` and the four words `+0x1224..+0x1230` scaled by the
/// `0x80370DA8` factor for the model's `+0x152` byte.
///
/// # Safety
/// `object + 0x2A64` must point at the model record.
///
/// # Confidence
/// high - the three constants (`8`, `16`, `12`), the table read and the four
/// stores are literal.
pub unsafe fn d_ac_py_set_cc_at_net_punch(object: usize) {
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let face = DPyMdlBase::at(model).unk_152() as usize;
    let scale = read_f32(G_80370DA8 + face * 4);
    let depth = read_f32(W90_R2_5848_TWELVE) * scale;
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1235(8);
    DaPlBase::at(object).set_unk_122c(depth.to_bits());
    DaPlBase::at(object).set_unk_1224((read_f32(R2_58D0_EIGHT) * scale).to_bits());
    DaPlBase::at(object).set_unk_1228((read_f32(R2_584C_16) * scale).to_bits());
    DaPlBase::at(object).set_unk_1230(depth.to_bits());
}

/// Builds the stretched colour record used by the airborne move.
///
/// # Original
/// - Ghidra: `FUN_80141EE0` at `0x80141EE0` (96 bytes)
/// - Symbol: `dAcPy_c::setCcAtSpin()`
/// - Evidence: `work/ghidra/main-gb/export/80141ee0_FUN_80141ee0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1224`/`+0x1228`/`+0x122C`/`+0x1230`, ORs `2` into `+0x1238`,
/// sets `+0x1235 = 0x0B`, `+0x123C = 0x800` and clears bit `0xA` of `+0x17C`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// medium - every store is literal, but the vertical stretch formula's intent
/// (a `4.0 + +0x1030` half-scaled value) is described rather than named.
pub unsafe fn d_ac_py_set_cc_at_spin(object: usize) {
    let stretch = (read_f32(R2_5914_FOUR) + crate::game::layouts::DaPlBase::at(object as usize).unk_1030())
        * read_f32(R2_591C_HALF);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1224(crate::game::layouts::DActor::at(object as usize).cc().unk_1c().to_bits());
    DaPlBase::at(object).set_unk_1228(stretch.to_bits());
    DaPlBase::at(object).set_unk_122c((read_f32(W90_R2_58C8_3_5) * crate::game::layouts::DActor::at(object as usize).cc().unk_24()).to_bits());
    DaPlBase::at(object).set_unk_1230(stretch.to_bits());
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1238(crate::game::layouts::DaPlBase::at(object as usize).unk_1238() | 2);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1235(0x0B);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_123c(0x800);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_34(crate::game::layouts::DActor::at(object as usize).cc().unk_34() & 0xFFFF_F7FF);
}

/// Resets the colour record to the default horizontal move.
///
/// # Original
/// - Ghidra: `FUN_80141F40` at `0x80141F40` (44 bytes)
/// - Symbol: `dAcPy_c::setCcAtSpinFall()`
/// - Evidence: `work/ghidra/main-gb/export/80141f40_FUN_80141f40.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0.0`, `10.0`, `12.0`, `10.0` at `+0x1224..+0x1230`, sets
/// `+0x1235 = 0x0D` and calls `0x80053650(object, 0x0D)`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the four constant stores and the call are literal.
pub unsafe fn d_ac_py_set_cc_at_spin_fall(object: usize) {
    let ten = platform::read_u32(R2_5900_TEN);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1224(platform::read_u32(R2_5928_ZERO));
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1228(ten);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_122c(platform::read_u32(W90_R2_5848_TWELVE));
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1230(ten);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1235(0x0D);
    platform::call2(W90_FUN_80053650, object as u32, 0x0D);
}

/// Fills a caller-supplied four-word colour record for the current variant.
///
/// # Original
/// - Ghidra: `FUN_80141F70` at `0x80141F70` (88 bytes)
/// - Symbol: `dAcPy_c::getCcBounds(sRangeDataF* bounds)`
/// - Evidence: `work/ghidra/main-gb/export/80141f70_FUN_80141f70.c`
///
/// # Arguments
/// * `object` - player.
/// * `out` - four-word destination, or `0` to skip the write.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0] = 0.0`, `out[1] = out[3] = (4.0 + +0x1030) * 0.5` and
/// `out[2] = 18.0`, `8.0` or `16.0` for variants other than `3`/`0`.
///
/// # Safety
/// `out` must be null or point at four writable words.
///
/// # Confidence
/// high - the three variant constants and the null guard are literal.
pub unsafe fn d_ac_py_get_cc_bounds(object: usize, out: usize) {
    let variant = crate::game::layouts::DaPlBase::at(object).powerup();
    let mut height = platform::read_u32(W90_R2_56D4_18);
    if variant == 3 {
        height = platform::read_u32(R2_58D0_EIGHT);
    } else if variant == 0 {
        height = platform::read_u32(R2_584C_16);
    }
    if out == 0 {
        return;
    }
    let stretch = (read_f32(R2_5914_FOUR) + crate::game::layouts::DaPlBase::at(object as usize).unk_1030())
        * read_f32(R2_591C_HALF);
    platform::write_u32(out, platform::read_u32(R2_5928_ZERO));
    crate::game::layouts::AgCcBounds::at(out).set_unk_8(height);
    crate::game::layouts::AgCcBounds::at(out).set_unk_4(stretch);
    crate::game::layouts::AgCcBounds::at(out).set_unk_c(stretch);
}

/// Applies the colour record built by [`d_ac_py_get_cc_bounds`] and tags the state.
///
/// # Original
/// - Ghidra: `FUN_80141FD0` at `0x80141FD0` (96 bytes)
/// - Symbol: `dAcPy_c::setCcAtSpinLiftUp()`
/// - Evidence: `work/ghidra/main-gb/export/80141fd0_FUN_80141fd0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the four words to `+0x1224..+0x1230`, sets `+0x1235 = 0x12` and
/// calls `0x8012E360`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the local record, the four stores and the call are literal.
pub unsafe fn d_ac_py_set_cc_at_spin_lift_up(object: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    d_ac_py_get_cc_bounds(object, record.as_mut_ptr() as usize);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1224(record[0]);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1228(record[1]);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_122c(record[2]);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1230(record[3]);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1235(0x12);
    platform::call1(W90_FUN_8012E360, object as u32);
}

/// Forwards two constant records to `0x800534B0`.
///
/// # Original
/// - Ghidra: `FUN_801434C0` at `0x801434C0` (20 bytes)
/// - Symbol: `dAcPy_c::initCcData()`
/// - Evidence: `work/ghidra/main-gb/export/801434c0_FUN_801434c0.c`
///
/// # Arguments
/// * `object` - first argument of `0x800534B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x800534B0(object, 0x802F50C4, 0x802F50E8)`.
///
/// # Safety
/// `object` must be a record `0x800534B0` accepts.
///
/// # Confidence
/// high - the body is a single call with two literal data addresses.
pub unsafe fn d_ac_py_init_cc_data(object: usize) {
    platform::call3(
        W90_FUN_800534B0,
        object as u32,
        W90_DATA_802F50C4 as u32,
        W90_DATA_802F50E8 as u32,
    );
}

/// Resets the contact record and the four action words.
///
/// # Original
/// - Ghidra: `FUN_801434E0` at `0x801434E0` (80 bytes)
/// - Symbol: `dAcPy_c::initBcData()`
/// - Evidence: `work/ghidra/main-gb/export/801434e0_FUN_801434e0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CFE0(object + 0x1EC)` and `0x80142660(object, 1)`, then clears
/// `+0x10D4`, `+0x10D8`, `+0x10DC` and `+0x10E0`.
///
/// # Safety
/// `object` and its `+0x1EC` record must be live.
///
/// # Confidence
/// high - both calls and the four clears are literal.
pub unsafe fn d_ac_py_init_bc_data(object: usize) {
    platform::call1(W90_FUN_8006CFE0, (object + 0x1EC) as u32);
    platform::call2(W90_FUN_80142660, object as u32, 1);
    crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d8(0);
    crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d4(0);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_10e0(0);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_10dc(0);
}

/// Selects the vertical speed from the special-move availability test.
///
/// # Original
/// - Ghidra: `FUN_80143530` at `0x80143530` (72 bytes)
/// - Symbol: `dAcPy_c::maxFallSpeedSet()`
/// - Evidence: `work/ghidra/main-gb/export/80143530_FUN_80143530.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x118`: `-4.0` when `0x80056BD0` returns zero, `-2.5` otherwise.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the guard and both constant stores are literal.
pub unsafe fn d_ac_py_max_fall_speed_set(object: usize) {
    let value = if crate::platform::call1(FUN_80056BD0, object as u32) == 0 {
        platform::read_u32(R2_781C_NEG4)
    } else {
        platform::read_u32(W90_R2_5754_NEG2_5)
    };
    crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(f32::from_bits(value));
}

/// Starts the glitter that follows the player: after a 1-Up (kind `1`,
/// `Wm_mr_1upkira`) or a checkpoint (kind `2`, `Wm_mr_flaggetkira`).
///
/// # Original
/// - Ghidra: `FUN_801435E0` at `0x801435E0` (272 bytes)
/// - Symbol: `dAcPy_c::setFollowEffect(int)`
/// - Evidence: `work/ghidra/main-gb/export/801435e0_FUN_801435e0.c`
///
/// # Arguments
/// * `object` - player.
/// * `kind` - `0` detaches, `1`/`2` select the two effect tables.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `+0x27F8 = kind`; for a non-zero kind it builds a 20-byte matrix
/// frame and a three-word colour record, then calls `0x8008FCD0` or
/// `0x8008FBF0` with the per-kind descriptor.
///
/// # Safety
/// `object + 0x2A64` must be a live model record; the effect tables
/// `0x803252DC`/`0x80325328` must hold three readable words.
///
/// # Confidence
/// medium - the frame/colour construction and both calls are literal, but the
/// folded table addresses are reconstructed from the raw constants.
pub unsafe fn d_ac_py_set_follow_effect(object: usize, kind: i32) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27f8(kind as u32);
    if kind == 0 {
        return;
    }
    let variant = if crate::game::layouts::DaPlBase::at(object).powerup() == 0 {
        1usize
    } else if crate::game::layouts::DaPlBase::at(object).powerup() == 3 {
        2usize
    } else {
        0usize
    };
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let mut frame = crate::platform::GuestLocal::new( [0u8; 20]);
    platform::call3(
        FUN_800D5790,
        model as u32,
        frame.as_mut_ptr() as u32,
        0,
    );
    // 0x80143638: the model is loaded again after the call.
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let face = DPyMdlBase::at(model).unk_152() as usize;
    let colour = platform::read_u32(G_80370DA8 + face * 4);
    let mut record = crate::platform::GuestLocal::new( [colour, colour, colour]);
    if crate::game::layouts::DAcPy::at(object as usize).unk_27f8() == 1 {
        platform::call7(
            W90_FUN_8008FCD0,
            (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
            (object + 0x2A94) as u32,
            platform::read_u32(W90_DATA_803252DC + variant * 4),
            0,
            frame.as_mut_ptr() as u32,
            0,
            record.as_mut_ptr() as u32,
        );
    } else if crate::game::layouts::DAcPy::at(object as usize).unk_27f8() == 2 {
        platform::call7(
            FUN_8008FBF0,
            (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
            (object + 0x2A94) as u32,
            platform::read_u32(W90_DATA_80325328 + variant * 4),
            0,
            frame.as_mut_ptr() as u32,
            0,
            record.as_mut_ptr() as u32,
        );
    }
}

/// Moves that glitter with the player and clears it when it ends.
///
/// # Original
/// - Ghidra: `FUN_801436F0` at `0x801436F0` (156 bytes)
/// - Symbol: `dAcPy_c::updateFollowEffect()`
/// - Evidence: `work/ghidra/main-gb/export/801436f0_FUN_801436f0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing; the body is skipped when `+0x27F8` is zero.
///
/// # Side effects
/// Rebuilds the 24-byte frame and colour record, calls the `+0xB0` slot of the
/// `+0x2A94` receiver with them, and clears `+0x27F8` when the slot returns
/// zero.
///
/// # Safety
/// `+0x2A94` must be a live receiver with a readable vtable.
///
/// # Confidence
/// medium - the attach call is literal, but its four arguments are passed by
/// address and the receiver's role is inferred from the surrounding slots.
pub unsafe fn d_ac_py_update_follow_effect(object: usize) {
    if crate::game::layouts::DAcPy::at(object as usize).unk_27f8() == 0 {
        return;
    }
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let mut frame = crate::platform::GuestLocal::new( [0u8; 24]);
    platform::call3(
        FUN_800D5790,
        model as u32,
        frame.as_mut_ptr() as u32,
        0,
    );
    let face = DPyMdlBase::at(model).unk_152() as usize;
    let colour = platform::read_u32(G_80370DA8 + face * 4);
    let mut record = crate::platform::GuestLocal::new( [colour, colour, colour]);
    let receiver = object + 0x2A94;
    let vtable = platform::read_u32(receiver) as usize;
    let slot = ActUnk801436f0VtableView::at(vtable).unk_b0() as usize;
    let update = crate::platform::guest_fn!(slot, fn(usize, usize, u32, usize) -> u32);
    if update(
        receiver,
        frame.as_mut_ptr() as usize,
        0,
        record.as_mut_ptr() as usize,
    ) == 0
    {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_27f8(0);
    }
}

/// Damage that does not ask the invulnerability timers.
///
/// # Original
/// - Ghidra: `FUN_801461D0` at `0x801461D0` (204 bytes)
/// - Symbol: `dAcPy_c::setForcedDamage(dActor_c*, daPlBase_c::DamageType_e)`
/// - Evidence: `work/ghidra/main-gb/export/801461d0_FUN_801461d0.c`
///
/// # Arguments
/// * `object` - player.
/// * `arg2` - forwarded to the `+0x450` vtable slot.
/// * `arg3` - forwarded to the `+0x450` vtable slot.
///
/// # Returns
/// `1` when the action ran, otherwise `0`.
///
/// # Side effects
/// Requires `0x8004DD00` to return zero, `+0x1090 == +0x14E0` and the
/// `+0x120` slot to accept; a successful `+0x450` call posts sound `4` through
/// `0x800D8BB0`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the three vtable slots and the sound post are literal, but
/// `0x8004DD00` is printed without its argument.
pub unsafe fn d_ac_py_set_forced_damage(object: usize, arg2: u32, arg3: u32) -> u32 {
    if platform::call1(FUN_8004DD00, object as u32) == 0
        && crate::game::layouts::DaPlBase::at(object).powerup() == crate::game::layouts::DAcPy::at(object as usize).unk_14e0()
    {
        let vtable = platform::read_u32(object + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let test = crate::platform::guest_fn!(ActUnk801461d0VtableView::at(vtable).unk_120() as usize, fn(usize) -> u32);
        if test(object) == 0 {
            let perform = crate::platform::guest_fn!(ActUnk801461d0VtableView::at(vtable).unk_450() as usize, fn(usize, u32, u32) -> u32);
            if perform(object, arg2, arg3) != 0 {
                platform::call5(
                    FUN_800D8BB0,
                    platform::read_u32(SDA_5678_WORD),
                    (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
                    4,
                    0,
                    0,
                );
                return 1;
            }
        }
    }
    0
}

/// Builds the moving colour record from the seven-float table.
///
/// # Original
/// - Ghidra: `FUN_801465D0` at `0x801465D0` (252 bytes)
/// - Symbol: `dAcPy_c::setCenterOffset()`
/// - Evidence: `work/ghidra/main-gb/export/801465d0_FUN_801465d0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the table value at `+0x1030`, scales it by `0.5`, `-0.5` or `0.25`
/// depending on bits `0`/`2` of the model's `+0x160` word, writes the
/// `+0xD0`/`+0xD4`/`+0xD8` triple, and calls `0x8015F480` with the per-variant
/// height and `0.1`.
///
/// # Safety
/// `object + 0x2A64` must be a live model record.
///
/// # Confidence
/// medium - the scale ladder is literal, but the export also copies three
/// table words (`0x802F57B0..B8`) into an unused frame tail; they are not read
/// and are omitted.
pub unsafe fn d_ac_py_set_center_offset(object: usize) {
    let zero = platform::read_u32(R2_5928_ZERO);
    let variant = crate::game::layouts::DaPlBase::at(object).powerup() as u32;
    let table = crate::platform::GuestLocal::at_frame(
        0x14,
        core::array::from_fn::<u32, 7, _>(|i| platform::read_u32(W90_DATA_802F57A0 + i * 4)),
    );
    let mut value = read_f32((table.as_ptr() as u32).wrapping_add(variant << 2) as usize);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1030(value);
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let flags = DPyMdlBase::at(model).unk_160();
    if flags & 1 == 0 {
        if flags & 4 == 0 {
            value *= read_f32(R2_591C_HALF);
        } else {
            value = -(value * read_f32(R2_591C_HALF));
        }
    } else {
        value *= read_f32(W90_R2_56C0_0_25);
    }
    crate::game::layouts::DBaseActor::at(object as usize)
        .center_offset()
        .set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(object as usize)
        .center_offset()
        .set_y(value);
    crate::game::layouts::DBaseActor::at(object as usize)
        .center_offset()
        .set_z(f32::from_bits(zero));
    let base = if crate::game::layouts::DaPlBase::at(object).powerup() == 3 {
        read_f32(R2_58D0_EIGHT)
    } else {
        read_f32(R2_584C_16)
    };
    let interpolate = crate::platform::guest_fn!(FUN_8015F470, fn(f64, f64, u32));
    interpolate(
        base as f64,
        read_f32(R2_5920_0_1) as f64,
        (object + 0x3EC) as u32,
    );
}

/// Clears eight inputs and runs the standard landing update chain.
///
/// # Original
/// - Ghidra: `FUN_80126F40` at `0x80126F40` (264 bytes)
/// - Symbol: `dAcPy_c::initializeState_Fall()`
/// - Evidence: `work/ghidra/main-gb/export/80126f40_FUN_80126f40.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80047C40`, clears inputs `0x9B..0x9F`, `0x92`, `0x8F` and `0xA1`,
/// calls `0x80145E40` when `+0x10D4` bit `0x8000` is clear, zeroes `+0xF4`,
/// clears the `+0x1564` counter, sets `+0x14A4 = 1`, runs `0x80057860`, writes
/// `0.5` to `+0xEC` when input `0xC2` is set, then runs the
/// `0x8004C4F0`/slot-`0x44C`/`0x8004B730`/`0x8004C450` chain.
///
/// # Safety
/// `object` and its sub-controller must be live.
///
/// # Confidence
/// medium - every call, input id and store is literal; the landing-state role
/// is inferred from the surrounding action helpers.
pub unsafe fn d_ac_py_initialize_state_fall(object: usize) {
    platform::call1(W91_FUN_80047C40, object as u32);
    for input in [0x9Bu32, 0x9C, 0x9D, 0x9E, 0x9F, 0x92, 0x8F, 0xA1] {
        platform::call2(FUN_80056C70, object as u32, input);
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x8000) == 0 {
        wm_set_flag_c1_if_active(object);
    }
    crate::game::layouts::DBaseActor::at(object as usize).speed_target().set_x(read_f32(R2_5928_ZERO));
    crate::game::layouts::DAcPy::at(object as usize).set_unk_1564(0);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(1);
    platform::call1(FUN_80057860, object as u32);
    if platform::call2(FUN_80056CF0, object as u32, 0xC2) != 0 {
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(W91_R2_591C_HALF));
    }
    platform::call1(FUN_8004C4F0, object as u32);
    let _ = vcall60_0(object, 0x44C);
    platform::call1(FUN_8004B730, object as u32);
    platform::call1(FUN_8004C450, object as u32);
}

/// Counts down `+0x2530`, clears input `0xA8` and runs the update chain.
///
/// # Original
/// - Ghidra: `FUN_80127340` at `0x80127340` (196 bytes)
/// - Symbol: `dAcPy_c::executeState_Jump()`
/// - Evidence: `work/ghidra/main-gb/export/80127340_FUN_80127340.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80047AC0`, decrements `+0x2530` and clears input `0x9F` at zero,
/// clears input `0xA8` when `+0xEC < 2.0`, and runs the
/// `0x8004C480`/slot-`0x44C`/`0x8004B730`/`0x8004C310` chain before
/// [`d_ac_py_jump_common`] when `0x80134B10` returns zero.
///
/// # Safety
/// `object` and its sub-controller must be live.
///
/// # Confidence
/// medium - all calls and stores are literal; the `2.0` gate is inferred to be
/// the airborne test.
pub unsafe fn d_ac_py_execute_state_jump(object: usize) {
    // observed: `r3` is still `this` at `bl 0x80047AC0`.
    platform::call1(W91_FUN_80047AC0, object as u32);
    if crate::game::layouts::DAcPy::at(object as usize).unk_2530() != 0 {
        let next = crate::game::layouts::DAcPy::at(object as usize).unk_2530() - 1;
        crate::game::layouts::DAcPy::at(object as usize).set_unk_2530(next);
        if next == 0 {
            platform::call2(FUN_80056C70, object as u32, 0x9F);
        }
    }
    if platform::call2(FUN_80056CF0, object as u32, 0xA8) != 0
        && crate::game::layouts::DBaseActor::at(object as usize).speed().y() < read_f32(W91_R2_5918_TWO)
    {
        platform::call2(FUN_80056CB0, object as u32, 0xA8);
    }
    platform::call1(FUN_8004C480, object as u32);
    let _ = vcall60_0(object, 0x44C);
    platform::call1(FUN_8004B730, object as u32);
    platform::call1(FUN_8004C310, object as u32);
    if platform::call1(FUN_80134B10, object as u32) == 0 {
        // Run in 0x801278E0's own frame so its guest calls sit at the
        // original's depth: 0x800579C0, reached below it, stores the address
        // of a record at its own `r1+8` in +0x14A0.
        platform::call1(0x8012_78E0, object as u32);
    }
}

/// Runs the action gates and forwards to the empty transition record.
///
/// # Original
/// - Ghidra: `FUN_801278E0` at `0x801278E0` (176 bytes)
/// - Symbol: `dAcPy_c::jump_common()`
/// - Evidence: `work/ghidra/main-gb/export/801278e0_FUN_801278e0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// `1` when `0x8012E760` or `0x801266B0` accepts the actor, otherwise `0`.
///
/// # Side effects
/// Sets sub-controller state `1` when `+0x10D4` has bit `0x20` or `0x40`, state
/// `3` when `+0xEC <= 0`, and calls `0x802DCBFC(object, 0x80324B38)`.
///
/// # Safety
/// `object` and its sub-controller must be live.
///
/// # Confidence
/// medium - the call order and stores are literal; the two state values are
/// inferred from the sibling action helpers.
pub unsafe fn d_ac_py_jump_common(object: usize) -> u32 {
    if platform::call1(0x8012_E760, object as u32) != 0 {
        return 1;
    }
    if platform::in_frame(0x8012_66B0, || d_ac_py_set_hip_attack_action(object)) != 0 {
        return 1;
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x60) != 0 {
        platform::call2(FUN_8005E460, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    }
    if crate::game::layouts::DBaseActor::at(object as usize).speed().y() <= read_f32(R2_5928_ZERO) {
        platform::call2(FUN_8005E460, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
    }
    // observed: a member-function-pointer call: `r12` = the `+0x14A4` row of
    // the table, `r3` = this, `r4` = the table; resolved like `0x802DCBFC`.
    let _ = interface_call2::<u32>(
        W91_DATA_80324B38,
        object as u32,
        crate::game::layouts::DaPlBase::at(object as usize).unk_14a4().wrapping_mul(12),
        W91_DATA_80324B38 as u32,
    );
    0
}

/// Resets the model pose at the end of action state `1` and clears eight inputs.
///
/// # Original
/// - Ghidra: `FUN_80128220` at `0x80128220` (188 bytes)
/// - Symbol: `dAcPy_c::initializeState_Land()`
/// - Evidence: `work/ghidra/main-gb/export/80128220_FUN_80128220.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In state `1` zeroes `+0x10C` and calls the `+0x2A64` model slot `0x5C` with
/// `(2.0, 0.0, 0.0, model, 10)`; then clears inputs `0x9B`, `0x9D`, `0x9E`,
/// `0x9F`, `0x92`, `0xA0`, `0xA2` and `0xA3`.
///
/// # Safety
/// `object` and its model record must be live.
///
/// # Confidence
/// medium - the call shape, constants and input ids are literal; the pose
/// meaning is inferred from the sibling reset helpers.
pub unsafe fn d_ac_py_initialize_state_land(object: usize) {
    if crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() == 1 {
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(R2_5928_ZERO));
        w91_vcall_f64x3_u32_u32(
            model,
            0x5C,
            read_f32(W91_R2_5918_TWO) as f64,
            0.0,
            0.0,
            model as u32,
            10,
        );
    }
    for input in [0x9Bu32, 0x9D, 0x9E, 0x9F, 0x92, 0xA0, 0xA2, 0xA3] {
        platform::call2(FUN_80056C70, object as u32, input);
    }
}

/// Ten-part eligibility gate returning `0`, `1` or `2`.
///
/// # Original
/// - Ghidra: `FUN_801284C0` at `0x801284C0` (268 bytes)
/// - Symbol: `dAcPy_c::checkWallSlideEnable(int)`
/// - Evidence: `work/ghidra/main-gb/export/801284c0_FUN_801284c0.c`
///
/// # Arguments
/// * `object` - player.
/// * `param2` - side/input id compared with the `+0x348` byte.
///
/// # Returns
/// `2` when any blocker is present; otherwise `0` when the side mask already
/// contains an action bit, else `1`.
///
/// # Side effects
/// Only queries: `0x80056CF0` inputs `0x33`/`0xA8`, the `0x80070740` height
/// query, slot `0x3C8`, and the `r2 - 0x58F0` mask table.
///
/// # Safety
/// `object`, its height handle and its vtable must be live.
///
/// # Confidence
/// medium - the ten guards and return ladder are literal; the mask table is
/// treated as four per-side action masks.
pub unsafe fn d_ac_py_check_wall_slide_enable(object: usize, param2: u32) -> u32 {
    let flags = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (flags & 0x4000) == 0
        && crate::game::layouts::DAcPy::at(object as usize).unk_1569() == 0
        && platform::call2(FUN_80056CF0, object as u32, 0x33) == 0
        && platform::call2(FUN_80056CF0, object as u32, 0xA8) == 0
        && (crate::game::layouts::DaPlBase::at(object as usize).flags_10d8() & 0x40) == 0
        && (flags & 1) == 0
        && crate::game::layouts::DaPlBase::at(object as usize).unk_1148() == 0
        && (platform::call2(
            W91_FUN_80070740,
            (object + 0x1EC) as u32,
            param2,
        ) as u16)
            != 7
        && (flags & 2) == 0
        && vcall60_0(object, 0x3C8) == 0
    {
        let mask = platform::read_u32(
            W91_R2_58F0_MASKS + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4,
        );
        if (flags & mask) != 0 && param2 == crate::game::layouts::DActor::at(object as usize).facing() as u32 {
            return 0;
        }
        return 1;
    }
    2
}

/// Runs the two sub-controller gates and posts one of the two action events.
///
/// # Original
/// - Ghidra: `FUN_801285D0` at `0x801285D0` (252 bytes)
/// - Symbol: `dAcPy_c::checkWallJump()`
/// - Evidence: `work/ghidra/main-gb/export/801285d0_FUN_801285d0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// `1` when `0x803761F0` or `0x803761B0` was posted, otherwise `0`.
///
/// # Side effects
/// Rejects input `0x13`; otherwise reads one record through `0x8005E7A0`,
/// applies [`d_ac_py_check_wall_slide_enable`], then posts `0x803761F0` when input `0xA9` is clear
/// and `+0xEC < 0`, or `0x803761B0` when `0x8005E6F0` is set.
///
/// # Safety
/// `object`, its sub-controller and the event slot must be live.
///
/// # Confidence
/// medium - the guards, stores and event ids are literal; the record word is
/// treated as the side id used by [`d_ac_py_check_wall_slide_enable`].
pub unsafe fn d_ac_py_check_wall_jump(object: usize) -> u32 {
    if platform::call2(FUN_80056CF0, object as u32, 0x13) != 0 {
        return 0;
    }
    let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
    if platform::call2(
        FUN_8005E7A0,
        (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        record.as_mut_ptr() as u32,
    ) != 0
        && (crate::game::layouts::DaPlBase::at(object as usize).flags_10d8() & 0x40) == 0
        && d_ac_py_check_wall_slide_enable(object, record[0]) == 0
    {
        if platform::call2(FUN_80056CF0, object as u32, 0xA9) == 0
            && crate::game::layouts::DBaseActor::at(object as usize).speed().y() < 0.0
        {
            vcall60_2(object, 0x294, W91_DATA_803761F0 as u32, 0);
            return 1;
        }
        if platform::call1(FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
            vcall60_2(object, 0x294, W91_DATA_803761B0 as u32, 0);
            return 1;
        }
    }
    0
}

/// Starts the `+0x14A8` countdown after checking the action gate and record.
///
/// # Original
/// - Ghidra: `FUN_80137590` at `0x80137590` (180 bytes)
/// - Symbol: `dAcPy_c::setQuakeActionLocal(int, dAcPy_c::QuakeMode_e)`
/// - Evidence: `work/ghidra/main-gb/export/80137590_FUN_80137590.c`
///
/// # Arguments
/// * `this` - player.
/// * `delay` - value stored at `+0x14A8` when the record test succeeds.
/// * `event_value` - second payload word of the `+0x294` post.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns early when `0x8004DD00()` is non-zero, when input bit 0 of
/// `+0x10D4` is clear, or when the record `0x803763B0` is already present.
/// Otherwise posts `0x803763B0` on `+0x60` and stores `delay` at `+0x14A8`.
///
/// # Safety
/// `this`, its `+0x1464` sub-object and the event vtable must be live.
///
/// # Confidence
/// high - both guards, the record lookup and both stores are literal.
pub unsafe fn d_ac_py_set_quake_action_local(this: usize, delay: u32, event_value: u32) {
    if crate::platform::call1(FUN_8004DD00, this as u32) != 0 {
        return;
    }
    if (crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1) == 0 {
        return;
    }
    let record = vcall0(this + 0x1464, 0x28) as usize;
    if vcall1(record, 0x10, DATA_803763B0 as u32) != 0 {
        return;
    }
    let _ = vcall60_2(this, 0x294, DATA_803763B0 as u32, event_value);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8(delay);
}

/// Emits the actor's position frame with a colour selected by the `+0xE8` slot.
///
/// # Original
/// - Ghidra: `FUN_801378B0` at `0x801378B0` (152 bytes)
/// - Symbol: `dAcPy_c::setQuakeNumbEffect()`
/// - Evidence: `work/ghidra/main-gb/export/801378b0_FUN_801378b0.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a 24-byte stack frame through `0x8006CED0`, reads a colour from
/// `0x802F4EC4` by the low byte of `slot(+0xE8, -1)`, then calls
/// `0x8008FBA0` with the `r13 - 0x6300` argument selected by `+0x14A4`.
///
/// # Safety
/// `this` and the `r13 - 0x6300` table must be readable.
///
/// # Confidence
/// medium - the calls and stores are literal; the table/cue roles are
/// inferred from the call shape.
pub unsafe fn d_ac_py_set_quake_numb_effect(this: usize) {
    let mut frame = crate::platform::GuestLocal::new( [0u32; 6]);
    platform::call2(FUN_8006CED0, frame.as_mut_ptr() as u32, this as u32);
    let slot = (vcall60_1(this, 0xE8, 0xFFFF_FFFF) & 0xFF) as usize;
    let colour = platform::read_u32(W93_TBL_802F4EC4 + slot * 4);
    let mut triple = crate::platform::GuestLocal::new( [colour, colour, colour]);
    let cue = platform::read_u32(
        W93_SDA_6300_TABLE + crate::game::layouts::DaPlBase::at(this as usize).unk_14a4() as usize * 4,
    );
    platform::call7(
        FUN_8008FBA0,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        (this + crate::game::layouts::DaPlBase::OFFSET_UNK_6F8) as u32,
        cue,
        0,
        frame.as_ptr() as u32,
        0,
        triple.as_ptr() as u32,
    );
}

/// Clears the motion words and the action record after a trick-state reset.
///
/// # Original
/// - Ghidra: `FUN_80137950` at `0x80137950` (96 bytes)
/// - Symbol: `dAcPy_c::initializeState_ElecShock()`
/// - Evidence: `work/ghidra/main-gb/export/80137950_FUN_80137950.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80137A90`, stores `0.0f` at `+0x10C`, `+0x110`, `+0x114` and
/// `+0xEC`, clears the halfword at `+0x102`, sets input mode `6` and clears
/// the `+0xEA4` record.
///
/// # Safety
/// `this` and its `+0xEA4` record must be live.
///
/// # Confidence
/// high - the four identical stores and both calls are literal.
pub unsafe fn d_ac_py_initialize_state_elec_shock(this: usize) {
    d_ac_py_init_elec_shock(this);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    platform::call2(FUN_80056C70, this as u32, 6);
    platform::call2(FUN_8005E3B0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0);
}

/// Electric shock effect held at a joint of the player, the small or normal one by
/// power-up.
///
/// # Original
/// - Ghidra: `FUN_80137B60` at `0x80137B60` (168 bytes)
/// - Symbol: `dAcPy_c::setElecEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80137b60_FUN_80137b60.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the 24-byte frame through `0x800D5790`, picks a colour from
/// `0x80370DA8` by `model+0x152`, selects argument 0 or 1 when `+0x1090` is
/// `3` or `0`, and calls `0x8008FBA0` with the `r13 - 0x62F8` entry.
///
/// # Safety
/// `this`, its `+0x2A64` model and the `r13 - 0x62F8` table must be live.
///
/// # Confidence
/// medium - the slot selection and calls are literal; the cue roles are
/// inferred.
pub unsafe fn d_ac_py_set_elec_effect(this: usize) {
    let mut frame = crate::platform::GuestLocal::new( [0u32; 6]);
    let model = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    platform::call3(
        FUN_800D5790,
        model as u32,
        frame.as_mut_ptr() as u32,
        1,
    );
    let index = DPyMdlBase::at(model).unk_152() as usize;
    let colour = platform::read_u32(G_80370DA8 + index * 4);
    let player = crate::game::layouts::DaPlBase::at(this as usize).powerup() as i32;
    let slot = if player == 3 || player == 0 { 1 } else { 0 };
    let mut triple = crate::platform::GuestLocal::new( [colour, colour, colour]);
    platform::call7(
        FUN_8008FBA0,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        (this + crate::game::layouts::DaPlBase::OFFSET_UNK_6F8) as u32,
        platform::read_u32(W93_SDA_62F8_TABLE + slot * 4),
        0,
        frame.as_ptr() as u32,
        0,
        triple.as_ptr() as u32,
    );
}

/// Tests an incoming body and posts the trick-result word.
///
/// # Original
/// - Ghidra: `FUN_80137C10` at `0x80137C10` (528 bytes)
/// - Symbol: `dAcPy_c::setFlyDamageAction(int, dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80137c10_FUN_80137c10.c`
///
/// # Arguments
/// * `this` - player.
/// * `mode` - action mode `2..=6`.
/// * `other` - candidate body object, or `0`.
///
/// # Returns
/// `1` when the record `0x80376430` was absent and the result was posted,
/// otherwise `0`.
///
/// # Side effects
/// In mode `4` moves the actor by `12.0f` and `4.0f * side`; otherwise
/// compares the candidate's `+0x38C`/`+0xE8`/`+0xB8`/`+0x348` fields. The
/// resulting `0..=5` (plus `0x100` in mode `6`) is posted on `+0x294`.
///
/// # Safety
/// `this`, its `+0x1464` sub-object and `other` when non-zero must be live.
///
/// # Confidence
/// medium - the guard, stores and post are literal; the `mode`/candidate
/// roles are inferred from the surrounding state machine.
pub unsafe fn d_ac_py_set_fly_damage_action(this: usize, mode: u32, other: usize) -> u32 {
    let record = vcall0(this + 0x1464, 0x28) as usize;
    if vcall1(record, 0x10, W93_DATA_80376430 as u32) != 0 {
        return 0;
    }
    let mut matched = false;
    if other != 0 {
        if mode == 4 {
            let step = read_f32(R2_5914_FOUR);
            let side =
                read_f32(G_SIDE_TABLE_8042B840 + crate::game::layouts::DActor::at(this as usize).facing() as usize * 4);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(W90_R2_5848_TWELVE));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() - step * side);
        } else if DActor::at(other).kind() == 1
            || DActor::at(other).kind() == 3
        {
            let side =
                read_f32(G_SIDE_TABLE_8042B840 + crate::game::layouts::DActor::at(this as usize).facing() as usize * 4);
            let delta = (DBaseActor::at(other).prev_pos().x() - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x()) * side;
            if FBase::at(other).profile_name() == 0xC6 {
                let same_side = (DBaseActor::at(other).speed().x() < read_f32(R2_5928_ZERO)) as u32
                    == crate::game::layouts::DActor::at(this as usize).facing() as u32;
                if same_side && delta < read_f32(R2_5928_ZERO) {
                    matched = true;
                }
            } else if delta < read_f32(R2_5928_ZERO) {
                matched = true;
            }
        } else if crate::game::layouts::DActor::at(this as usize).facing() == DActor::at(other).facing() {
            matched = true;
        }
    }
    let flag = mode == 6;
    let base = if mode == 2 {
        2
    } else if mode == 3 || mode == 4 {
        4
    } else {
        0
    };
    let mut value = base + matched as u32;
    if flag {
        value |= 0x100;
    }
    let _ = vcall60_2(this, 0x294, W93_DATA_80376430 as u32, value);
    1
}

/// Runs the five-state trick/landing ladder on `+0x14A4`.
///
/// # Original
/// - Ghidra: `FUN_80138140` at `0x80138140` (976 bytes)
/// - Symbol: `dAcPy_c::executeState_FlyDamage()`
/// - Evidence: `work/ghidra/main-gb/export/80138140_FUN_80138140.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C` (`0.08f`, or `0.15f` at state 5 when the probe is closer
/// than `0.0`), mirrors `+0x10C` into `+0x110`, then advances states `0..=5`:
/// input `0xA1`, the `0x80375CAC`/`0x80375C2C` posts, the `+0x14AC` ten-frame
/// countdown, and the `17.0f` distance test around `0x80168080`/`0x80169020`.
///
/// # Safety
/// `this`, its `+0x2A64` model and the `r2 - 0x5748` byte table must be live.
///
/// # Confidence
/// medium - all stores, counters and posts are literal; the meaning of the
/// `+0x2514` byte table and the BSS float at `0x80370E14` is inferred.
pub unsafe fn d_ac_py_execute_state_fly_damage(this: usize) {
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(W93_R2_5740_0_08)));
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    if (crate::game::layouts::DaPlBase::at(this as usize).unk_14a4() as i32) == 5
        && platform::call2(
            FUN_8005E7A0,
            (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
            record.as_mut_ptr() as u32,
        ) != 0
        && crate::game::layouts::DBaseActor::at(this as usize).forward_speed()
            * read_f32(G_SIDE_TABLE_8042B840 + record[0] as usize * 4)
            < read_f32(R2_5928_ZERO)
    {
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(W93_R2_58F8_0_15)));
    }
    platform::call2(W93_FUN_8004C1E0, this as u32, 0);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed_target(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).forward_speed().to_bits()));
    if (crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed_target(f32::from_bits(zero));
    }
    match crate::game::layouts::DaPlBase::at(this as usize).unk_14a4() as i32 {
        0 => {
            platform::call2(FUN_80056C70, this as u32, 0xA1);
            if (crate::game::layouts::DaPlBase::at(this as usize).powerup() as i32) == 3 {
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
            } else {
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(2);
            }
        }
        1 => {
            if (crate::game::layouts::DaPlBase::at(this as usize).unk_14a8() as i32) == 0
                || (crate::game::layouts::DaPlBase::at(this as usize).powerup() as i32) != 3
            {
                let _ = vcall60_2(this, 0x294, G_80375CAC as u32, 0);
            }
        }
        2 => {
            let sub = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
            let distance = call_u32_f32(FUN_80168080, (sub + 0x28) as u32) as f64;
            let index = crate::game::layouts::DAcPy::at(this as usize).unk_2514() as usize;
            let raw = platform::read_u8(W93_R2_5748_BYTES + index) as u32;
            let bits = 0x4330_0000_0000_0000u64 | raw as u64;
            let converted =
                (f64::from_bits(bits) - read_f64(W93_R2_57A8_2P52)) as f32 as f64;
            if converted <= distance {
                let _ = vcall_f64(sub, 0x8C, read_f32(R2_5928_ZERO) as f64);
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(3);
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14ac(10);
            }
        }
        3 => {
            if (crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1) != 0 {
                let count = crate::game::layouts::DaPlBase::at(this as usize).unk_14ac();
                if count != 0 {
                    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14ac(count - 1);
                }
                if crate::game::layouts::DaPlBase::at(this as usize).unk_14ac() == 0 {
                    platform::call2(FUN_80056C70, this as u32, 0x9B);
                    platform::call2(FUN_80056C70, this as u32, 0x9C);
                    platform::call2(FUN_80056C70, this as u32, 0x9D);
                    if platform::call1(W93_FUN_80057AD0, this as u32) != 0 {
                        return;
                    }
                }
                if crate::game::layouts::DBaseActor::at(this as usize).forward_speed().abs() < read_f32(R2_591C_HALF) {
                    let sub = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
                    let _ = vcall_f64(sub, 0x8C, read_f32(R2_58FC_ONE) as f64);
                    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(4);
                }
            }
        }
        4 => {
            if (crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1) == 0 {
                let _ = vcall60_2(this, 0x294, G_80375CAC as u32, 0);
            } else {
                let sub = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
                if platform::call1(W93_FUN_80057AD0, this as u32) == 0
                    && platform::call1(FUN_80169020, (sub + 0x28) as u32) != 0
                {
                    let _ = vcall60_2(this, 0x294, G_80375C2C as u32, 1);
                }
            }
        }
        5 => {
            let sub = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
            if (crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1) == 0 {
                let distance = call_u32_f32(FUN_80168080, (sub + 0x28) as u32) as f64;
                if (read_f32(W93_R2_573C_17) as f64) < distance {
                    let _ = vcall_f64_f64_f64_u32(
                        sub,
                        0x5C,
                        read_f32(W93_DATA_80370E14) as f64,
                        read_f32(R2_5900_TEN) as f64,
                        read_f32(R2_5928_ZERO) as f64,
                        6,
                    );
                    let _ = vcall60_2(this, 0x294, G_80375CAC as u32, 0);
                }
            } else {
                let distance = call_u32_f32(FUN_80168080, (sub + 0x28) as u32) as f64;
                if (read_f32(W93_R2_573C_17) as f64) < distance {
                    if platform::call1(W93_FUN_80057AD0, this as u32) != 0 {
                        return;
                    }
                    if platform::call2(FUN_8005E7A0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0) != 0 {
                        let _ = vcall60_2(this, 0x294, G_80375C2C as u32, 1);
                        return;
                    }
                }
            }
            if platform::call1(FUN_80169020, (sub + 0x28) as u32) != 0 {
                let _ = vcall60_2(this, 0x294, G_80375C2C as u32, 1);
            }
        }
        _ => {}
    }
}

/// Copies a supplied position into the actor, with a per-player Y offset.
///
/// # Original
/// - Ghidra: `FUN_801386B0` at `0x801386B0` (148 bytes)
/// - Symbol: `dAcPy_c::setDrawBalloonInPlayer(mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/801386b0_FUN_801386b0.c`
///
/// # Arguments
/// * `this` - player.
/// * `position` - three-word source vector; its Y word is updated in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When input `0x53` is set, consumes it as `0x54`, adds
/// `0x802F4ED0[+0x1090]` to `position[1]`, and copies the triple to
/// `+0xB8..+0xC0` and `+0xAC..+0xB4`.
///
/// # Safety
/// `this` and `position` must be live; `+0x1090` must be `0..=3`.
///
/// # Confidence
/// medium - the input pair, offset table and six stores are literal; the
/// vector role is inferred.
pub unsafe fn d_ac_py_set_draw_balloon_in_player(this: usize, position: usize) {
    if platform::call2(FUN_80056CF0, this as u32, 0x53) != 0 {
        platform::call2(FUN_80056C70, this as u32, 0x54);
        let first = platform::read_u32(position);
        let player = crate::game::layouts::DaPlBase::at(this as usize).powerup() as usize;
        let second = ActUnk801386b0PositionView::at(position).unk_4() + read_f32(W93_TBL_802F4ED0 + player * 4);
        ActUnk801386b0PositionView::at(position).set_unk_4(second);
        let third = ActUnk801386b0PositionView::at(position).unk_8();
        crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_x(f32::from_bits(first));
        crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_y(f32::from_bits(second.to_bits()));
        crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_z(f32::from_bits(third));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(first));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(second.to_bits()));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(third));
    }
}

/// Tests whether the per-player table entry selected by `+0x38D` is usable.
///
/// # Original
/// - Ghidra: `FUN_80138750` at `0x80138750` (56 bytes)
/// - Symbol: `dAcPy_c::isNotBalloonCourse()`
/// - Evidence: `work/ghidra/main-gb/export/80138750_FUN_80138750.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// The `countLeadingZeros`-based boolean: `true` when the selected word is
/// zero or has bit 31 set, `false` otherwise.
///
/// # Side effects
/// None; two table reads.
///
/// # Safety
/// `+0x38D` must index `0x80354E60` and the resulting index must index
/// `0x80354E90`.
///
/// # Confidence
/// high - the two table loads and the shift/or sequence are literal.
pub unsafe fn d_ac_py_is_not_balloon_course(this: usize) -> bool {
    let side = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as usize;
    let slot = platform::read_u32(G_80354E60 + side * 4) as usize;
    let word = platform::read_u32(G_80354E90 + slot * 4);
    let zeros = word.leading_zeros() & 0x1F;
    // observed: the original shifts `1U >> (0x20 - zeros)`, which PowerPC
    // turns into zero when the count is 32.
    let low = if zeros == 0 {
        0
    } else {
        1u32 >> (0x20 - zeros)
    };
    ((1u32 << zeros) | low) & 1 != 0
}

/// Resets the actor for a new trick attempt and refreshes its per-player
/// selectors.
///
/// # Original
/// - Ghidra: `FUN_80138790` at `0x80138790` (512 bytes)
/// - Symbol: `dAcPy_c::initializeState_Balloon()`
/// - Evidence: `work/ghidra/main-gb/export/80138790_FUN_80138790.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets status bit `0x40` of `+0x120`, runs the `+0x40C`/`0x3DC`/`0x5C`
/// virtuals, consumes eight input ids, seeds `+0x114`/`+0x11C`/`+0xEC`
//// `+0x10C` with `0.0f` and `+0x118` with `-4.0f`, then restores `+0x14A4`
/// from `+0x14A0` and applies the state-0/state-3 entry rules.
///
/// # Safety
/// `this`, its `+0x2A64` model and the `r13 - 0x59E0`/`-0x59B4` slots must be
/// valid.
///
/// # Confidence
/// medium - the stores, input ids and virtual slots are literal; the meaning
/// of the two global words is inferred.
pub unsafe fn d_ac_py_initialize_state_balloon(this: usize) {
    let _ = vcall60_1(this, 0x40C, 1);
    platform::call1(FUN_8012E5A0, this as u32);
    let _ = vcall60_0(this, 0x3DC);
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(crate::game::layouts::DBaseActor::at(this as usize).flags_120() | 0x40);
    let sub = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let _ = vcall_f64_f64_f64_u32(
        sub,
        0x5C,
        read_f32(W93_DATA_803714C8) as f64,
        read_f32(W93_DATA_803714CC) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x95,
    );
    for id in [0x7Eu32, 0x7A, 0xAA, 0xBB, 4, 0x2A, 3] {
        platform::call2(FUN_80056C70, this as u32, id);
    }
    let state = crate::game::layouts::DaPlBase::at(this as usize).unk_14a0() as i32;
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(state as u32);
    if state == 0 {
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8(0x96);
        if d_ac_py_is_not_balloon_course(this) {
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(4);
        }
    } else if state == 3 {
        platform::call3(FUN_80057E70, this as u32, 0x154, 0);
    }
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2790(0);
    platform::call1(
        FUN_8005FE30,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
    );
    if platform::read_u32(SDA_59E0_WORD) == 0 {
        platform::call2(FUN_80056C70, this as u32, 0x57);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2794(0xD2);
        platform::write_u32(SDA_59B4_WORD, 1);
    }
    if crate::game::layouts::DaPlBase::at(this as usize).unk_14d4() == 0
        && DPyMdlBase::at(sub).unk_151() == 0
    {
        platform::call2(W93_FUN_800CAA10, sub as u32, 0);
    }
    let player = crate::game::layouts::DaPlBase::at(this as usize).powerup() as i32;
    if player != 0 && player != 3 {
        crate::game::layouts::DAcPy::at(this as usize).set_unk_1544(f32::from_bits(platform::read_u32(W93_R2_5738_0_9)));
    }
    platform::call2(FUN_80147250, this as u32, 1);
    let _ = vcall60_f64(this, 0x428, read_f32(W93_R2_5734_8000) as f64);
    platform::call2(
        W93_FUN_800D70C0,
        (this + crate::game::layouts::DAcPy::OFFSET_UNK_2CE8) as u32,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
    );
}

/// Releases the trick state and clears the actor's input records.
///
/// # Original
/// - Ghidra: `FUN_80138990` at `0x80138990` (256 bytes)
/// - Symbol: `dAcPy_c::finalizeState_Balloon()`
/// - Evidence: `work/ghidra/main-gb/export/80138990_FUN_80138990.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit `0x40` of `+0x120` and bit `0x4` of `+0x180`, consumes nine
/// input ids, releases the per-player record through `0x8005FDB0`, stores
/// `1.0f` at `+0x1544`, sets `+0x1074 = 0x7F`, runs the `+0x430` virtual and
/// sets this player's bit in `r13 - 0x59B0`.
///
/// # Safety
/// `this` and the `r13 - 0x59B0` mask must be live.
///
/// # Confidence
/// high - every clear, store and input id is literal.
pub unsafe fn d_ac_py_finalize_state_balloon(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(crate::game::layouts::DBaseActor::at(this as usize).flags_120() & !0x40);
    for id in [0x53u32, 0x54, 0x95, 0x7E, 0x7A, 0xAA, 0xBB, 4, 0x2A] {
        platform::call2(FUN_80056CB0, this as u32, id);
    }
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_38(crate::game::layouts::DActor::at(this as usize).cc().unk_38() & 0xFFFB);
    platform::call1(
        W93_FUN_8005FDB0,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
    );
    crate::game::layouts::DAcPy::at(this as usize).set_unk_1544(f32::from_bits(platform::read_u32(R2_58FC_ONE)));
    platform::call2(FUN_80147250, this as u32, 0);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1074(0x7F);
    let _ = vcall60_0(this, 0x430);
    let owner = crate::game::layouts::DActor::at(this).owner_player();
    let bit = 1u32.checked_shl(owner as u32 & 63).unwrap_or(0);
    platform::write_u32(
        W93_SDA_59B0_WORD,
        platform::read_u32(W93_SDA_59B0_WORD) | bit,
    );
}

/// State of a player inside a bubble, stepped by `+0x14A4`.
///
/// # Original
/// - Ghidra: `FUN_80138A90` at `0x80138A90` (680 bytes)
/// - Symbol: `dAcPy_c::executeState_Balloon()`
/// - Evidence: `work/ghidra/main-gb/export/80138a90_FUN_80138a90.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the stored effect on input `0x57`, ticks the `+0x2790`/`+0x2794`
/// timers, and advances states `0..=4` with input ids `0x53`/`0x95`/`0x54`
//// `0xBB`, the `0x800A74C0` cue and the `r13 - 0x59B0` mask.
///
/// # Safety
/// `this`, the `r13 - 0x5240` manager and the `r13 - 0x5770` cue object must
/// be live.
///
/// # Confidence
/// medium - all guards, counters and calls are literal; the cue modes are
/// inferred from their arguments.
pub unsafe fn d_ac_py_execute_state_balloon(this: usize) {
    if platform::call2(FUN_80056CF0, this as u32, 0x57) != 0 {
        let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
        if vcall0(manager, 0x10) == 1 {
            platform::call1(
                W93_FUN_8019C370,
                platform::read_u32(SDA_51D8_PTR),
            );
        }
    }
    platform::call1(FUN_80052ED0, (this + 0x2790) as u32);
    let timer = crate::game::layouts::DAcPy::at(this as usize).unk_2794();
    if timer != 0 {
        let next = timer - 1;
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2794(next);
        if next == 0 {
            d_ac_py_check_all_balloon_fade(this);
        }
    }
    let state = crate::game::layouts::DaPlBase::at(this as usize).unk_14a4() as i32;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    if state == 2 {
        let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
        if vcall0(manager, 0x10) == 1 {
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
            let frames = platform::call1(FUN_800B2EE0, 5).wrapping_mul(0x1E);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8(frames);
        }
    } else if state == 0 {
        if crate::game::layouts::DaPlBase::at(this as usize).unk_14a8() == 0 {
            if d_ac_py_is_not_balloon_course(this) {
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(4);
            } else {
                platform::call2(FUN_80056C70, this as u32, 0x53);
                platform::call2(FUN_80056C70, this as u32, 0x95);
                crate::game::layouts::DAcPy::at(this as usize).set_unk_2790(600);
                platform::call2(FUN_80056CB0, this as u32, 4);
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
                platform::call4(
                    W93_FUN_800A74C0,
                    platform::read_u32(SDA_5770_OBJECT),
                    (this + 0xAC) as u32,
                    0,
                    (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
                );
            }
        }
    } else if state == 3 {
        platform::call2(FUN_80056C70, this as u32, 0x53);
        platform::call2(FUN_80056C70, this as u32, 0x95);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2790(0xB4);
        platform::call2(FUN_80056CB0, this as u32, 4);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
        platform::call4(
            W93_FUN_800A74C0,
            platform::read_u32(SDA_5770_OBJECT),
            (this + 0xAC) as u32,
            2,
            (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        );
    } else if state == 1 {
        platform::call2(FUN_80056C70, this as u32, 0xBB);
        if platform::call2(FUN_80056CF0, this as u32, 0x54) != 0 {
            platform::call2(FUN_80056CB0, this as u32, 0xBB);
            platform::call2(FUN_80056CB0, this as u32, 0x54);
        }
    } else if state == 4 {
        platform::call1(W93_FUN_800D70E0, (this + crate::game::layouts::DAcPy::OFFSET_UNK_2CE8) as u32);
        // `extsb` then `slw`: a shift of 32 or more (player -1) gives no bit.
        let shift = crate::game::layouts::DActor::at(this as usize).owner_player() as i8 as u32 & 0x3F;
        let bit = 1u32.checked_shl(shift).unwrap_or(0);
        platform::write_u32(
            W93_SDA_59B0_WORD,
            platform::read_u32(W93_SDA_59B0_WORD) & !bit,
        );
        if !d_ac_py_is_not_balloon_course(this) {
            let _ = vcall60_2(this, 0x434, 0x11, 0);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8(0x3C);
            platform::write_u32(
                W93_SDA_59B0_WORD,
                platform::read_u32(W93_SDA_59B0_WORD) | bit,
            );
        }
    }
}

/// The "Help!" call from inside the bubble: only in step `1`, with `120` frames
/// between two calls.
///
/// # Original
/// - Ghidra: `FUN_80138D40` at `0x80138D40` (136 bytes)
/// - Symbol: `dAcPy_c::setBalloonHelpVoice()`
/// - Evidence: `work/ghidra/main-gb/export/80138d40_FUN_80138d40.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When input `0x53` is set, the state is `1`, input `0xB9` is clear and the
/// `+0x2A92` halfword is zero, posts action `0x26` and seeds `+0x2A92 = 0x78`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the four guards, post and halfword store are literal.
pub unsafe fn d_ac_py_set_balloon_help_voice(this: usize) {
    if platform::call2(FUN_80056CF0, this as u32, 0x53) != 0
        && (crate::game::layouts::DaPlBase::at(this as usize).unk_14a4() as i32) == 1
        && platform::call2(FUN_80056CF0, this as u32, 0xB9) == 0
        && crate::game::layouts::DAcPy::at(this as usize).unk_2a92() == 0
    {
        let _ = vcall60_2(this, 0x434, 0x26, 0);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2a92(0x78);
    }
}

/// Accepts the trick input and posts result `2`.
///
/// # Original
/// - Ghidra: `FUN_80138DD0` at `0x80138DD0` (144 bytes)
/// - Symbol: `dAcPy_c::setBalloonInNextgoto()`
/// - Evidence: `work/ghidra/main-gb/export/80138dd0_FUN_80138dd0.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// `1` when `0x8005FFB0()` is not `1` and input `0x53` is clear, else `0`.
///
/// # Side effects
/// Consumes `0x8035476C` with mode `1` and posts `0x80376570` with payload
/// `2`.
///
/// # Safety
/// `this` and the event vtable must be live.
///
/// # Confidence
/// high - the `countLeadingZeros` gate and all three calls are literal.
pub unsafe fn d_ac_py_set_balloon_in_nextgoto(this: usize) -> u32 {
    if call0_u32(W93_FUN_8005FFB0).wrapping_sub(1).leading_zeros() < 32
        && platform::call2(FUN_80056CF0, this as u32, 0x53) == 0
    {
        platform::call3(FUN_8004E290, this as u32, G_8035476C as u32, 1);
        let _ = vcall60_2(this, 0x294, W93_DATA_80376570 as u32, 2);
        1
    } else {
        0
    }
}

/// Accepts the trick input and posts result `0` after the global check.
///
/// # Original
/// - Ghidra: `FUN_80138E60` at `0x80138E60` (224 bytes)
/// - Symbol: `dAcPy_c::setBalloonInDamage()`
/// - Evidence: `work/ghidra/main-gb/export/80138e60_FUN_80138e60.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// `1` when `r13 - 0x59E0` is set, `0x8005FFB0()` is not `1` and input
/// `0x53` is clear, else `0`.
///
/// # Side effects
/// Consumes `0x8035476C`, calls `0x80141580`, and posts `0x80376570` with
/// payload `0` when the record is absent.
///
/// # Safety
/// `this`, its `+0x1464` sub-object and the `r13 - 0x59E0` word must be live.
///
/// # Confidence
/// medium - the guards and calls are literal; the global word role is
/// inferred from its neighbours.
pub unsafe fn d_ac_py_set_balloon_in_damage(this: usize) -> u32 {
    if platform::read_u32(SDA_59E0_WORD) == 0 {
        return 0;
    }
    if call0_u32(W93_FUN_8005FFB0).wrapping_sub(1).leading_zeros() >= 32 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, this as u32, 0x53) != 0 {
        return 0;
    }
    platform::call3(FUN_8004E290, this as u32, G_8035476C as u32, 0);
    hash_41_af0_d15_b6263789(this, 0);
    let record = vcall0(this + 0x1464, 0x28) as usize;
    if vcall1(record, 0x10, W93_DATA_80376570 as u32) == 0 {
        let _ = vcall60_2(this, 0x294, W93_DATA_80376570 as u32, 0);
    }
    1
}

/// Runs the long trick-input gate chain and posts result `3`.
///
/// # Original
/// - Ghidra: `FUN_80138F40` at `0x80138F40` (564 bytes)
/// - Symbol: `dAcPy_c::setBalloonButtonA()`
/// - Evidence: `work/ghidra/main-gb/export/80138f40_FUN_80138f40.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// `1` when every guard passes and `0x80057CC0` reports zero, else `0`.
///
/// # Side effects
/// Checks the input record, `+0x18` of the `r13 - 0x56C0` object, bit `0x40`
/// of `r13 - 0x5700`, ten input ids, [`d_ac_py_is_not_balloon_course`], `+0x15C` of
/// `r13 - 0x5770`, `r13 - 0x5460` and byte `+0x120D` of `r13 - 0x54B8`.
/// On success consumes `0x8035476C` and posts `0x80376570` with `3`.
///
/// # Safety
/// `this`, the four `r13` objects and the event vtable must be live.
///
/// # Confidence
/// medium - every guard and call is literal; the four global roles are
/// inferred.
pub unsafe fn d_ac_py_set_balloon_button_a(this: usize) -> u32 {
    if platform::call1(W93_FUN_8005E4C0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    let global = platform::read_u32(W93_SDA_56C0_OBJECT) as usize;
    if PlUnk80429fc0::at(global).unk_18() != 0 {
        return 0;
    }
    if (platform::read_u32(W93_SDA_5700_FLAGS) & 0x40) != 0 {
        return 0;
    }
    if call0_u32(W93_FUN_8005FFB0).wrapping_sub(1).leading_zeros() >= 32 {
        return 0;
    }
    if platform::call1(W93_FUN_8004DDE0, this as u32) != 0 {
        return 0;
    }
    for id in [0xCAu32, 0x56, 4, 6, 0x50, 8, 0x53, 0x60] {
        if platform::call2(FUN_80056CF0, this as u32, id) != 0 {
            return 0;
        }
    }
    if d_ac_py_is_not_balloon_course(this) {
        return 0;
    }
    let cue = platform::read_u32(SDA_5770_OBJECT) as usize;
    if crate::game::layouts::PlUnk80429f10::at(cue).unk_15c().wrapping_sub(1) < 2 {
        return 0;
    }
    if platform::read_u32(SDA_5460_WORD) != 0 {
        return 0;
    }
    let other = platform::read_u32(SDA_54B8_OBJECT) as usize;
    if DScStage::at(other).unk_120d().wrapping_sub(0x27) < 3 {
        return 0;
    }
    if platform::call1(FUN_80057CC0, this as u32) != 0 {
        platform::call3(FUN_80057E70, this as u32, 0x1FD, 0);
        return 0;
    }
    platform::call3(FUN_8004E290, this as u32, G_8035476C as u32, 0);
    let record = vcall0(this + 0x1464, 0x28) as usize;
    if vcall1(record, 0x10, W93_DATA_80376570 as u32) == 0 {
        let _ = vcall60_2(this, 0x294, W93_DATA_80376570 as u32, 3);
    }
    1
}

/// Handles the partner attach/selection for one interaction mode.
///
/// # Original
/// - Ghidra: `FUN_801391F0` at `0x801391F0` (448 bytes)
/// - Symbol: `dAcPy_c::setBalloonInDispOutByYoshi(int)`
/// - Evidence: `work/ghidra/main-gb/export/801391f0_FUN_801391f0.c`
///
/// # Arguments
/// * `this` - player.
/// * `mode` - interaction mode; `0` and `2` take the local branch.
///
/// # Returns
/// `1` when the hand-off completed, `0` when a guard rejected it.
///
/// # Side effects
/// Rejects input `0x5A`/`0xB8` and the `r13 - 0x58B0` camera lock, forwards
/// `mode` to the partner's `+0x11C`, consumes `0xB8`, then runs the `+0x118`
/// or `+0x278` virtuals. Modes `0`/`2` also post `0x2C` and call
/// `0x800D8BB0`.
///
/// # Safety
/// `this`, its partner and the `r13 - 0x5678`/`-0x58B0` objects must be live.
///
/// # Confidence
/// medium - the guards and calls are literal; the camera/partner roles are
/// inferred from the called helpers.
pub unsafe fn d_ac_py_set_balloon_in_disp_out_by_yoshi(this: usize, mode: u32) -> u32 {
    platform::call3(0x8013_9210, this as u32, mode, 1)
}

/// Accumulates the source actor's position and two offsets into `out`.
///
/// # Original
/// - Ghidra: `FUN_80139420` at `0x80139420` (52 bytes)
/// - Symbol: `dAcPy_c::getIceDrawPos()`
/// - Evidence: `work/ghidra/main-gb/export/80139420_FUN_80139420.c`
///
/// # Arguments
/// * `out` - destination three-float vector.
/// * `source` - actor whose `+0xAC`/`+0xB0`/`+0xB4` and `+0x2A6C`..`+0x2A74`
///   fields are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[2]`, `out[1]`, `out[0]` in that order.
///
/// # Safety
/// `out` must be writable for three floats and `source` readable.
///
/// # Confidence
/// high - the five loads and three stores are literal and in order.
pub unsafe fn d_ac_py_get_ice_draw_pos(out: usize, source: usize) {
    let y_base = DBaseActor::at(source).pos().y();
    let y_first = DAcPy::at(source).unk_2a70();
    let y_second = DAcPy::at(source).unk_2a74();
    let x_base = DBaseActor::at(source).pos().x();
    let x_offset = DAcPy::at(source).unk_2a6c();
    write_f32(out + 8, DBaseActor::at(source).pos().z());
    write_f32(out + 4, (y_second + y_base) + y_first);
    write_f32(out, x_base + x_offset);
}

/// Starts the trick action: clears motion, consumes six inputs and creates
/// the `0x19F` record.
///
/// # Original
/// - Ghidra: `FUN_801394A0` at `0x801394A0` (288 bytes)
/// - Symbol: `dAcPy_c::initializeState_IceDamage()`
/// - Evidence: `work/ghidra/main-gb/export/801394a0_FUN_801394a0.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0x10C`/`+0x110`/`+0x114`/`+0xEC`, sets `+0x14A8 = 300`, posts
/// action `0x2E`, consumes six inputs, creates the record through
/// `0x80064680`, stores its first word at `+0x108C`, starts the `+0x2CE8`
/// selector, and resets the `+0x2A64` model twice (`+0x5C` with `5`, `+0x84`).
///
/// # Safety
/// `this`, its `+0x2A64` model and the `+0xAC` position must be live.
///
/// # Confidence
/// medium - all stores and calls are literal; the created record layout is
/// inferred from the single word that is kept.
pub unsafe fn d_ac_py_initialize_state_ice_damage(this: usize) {
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8(300);
    let _ = vcall60_2(this, 0x434, 0x2E, 0);
    for id in [0x7Eu32, 0x7A, 6, 7, 2, 3] {
        platform::call2(FUN_80056C70, this as u32, id);
    }
    let record = platform::call6(
        W93_FUN_80064680,
        0x19F,
        this as u32,
        0,
        (this + 0xAC) as u32,
        0,
        0,
    ) as usize;
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_108c(DAcPyCRecord::at(record).unk_0().to_bits());
    platform::call5(
        FUN_800D8BB0,
        platform::read_u32(SDA_5678_WORD),
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        4,
        0,
        0,
    );
    let sub = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let value = read_f32(R2_5928_ZERO) as f64;
    let _ = vcall_f64_f64_f64_u32(sub, 0x5C, value, value, value, 5);
    let _ = vcall_f64(sub, 0x84, value);
}

/// Releases the trick inputs and clears the motion offset.
///
/// # Original
/// - Ghidra: `FUN_801395C0` at `0x801395C0` (124 bytes)
/// - Symbol: `dAcPy_c::finalizeState_IceDamage()`
/// - Evidence: `work/ghidra/main-gb/export/801395c0_FUN_801395c0.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0.0f` at `+0x2A6C`, consumes six inputs and sets `+0x1074` to
/// `0x7F`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the store, six input ids and the final store are literal.
pub unsafe fn d_ac_py_finalize_state_ice_damage(this: usize) {
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2a6c(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    for id in [0x7Eu32, 0x7A, 6, 7, 2, 3] {
        platform::call2(FUN_80056CB0, this as u32, id);
    }
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1074(0x7F);
}

/// Clears the trick action or runs the map-object exit effect.
///
/// # Original
/// - Ghidra: `FUN_80139640` at `0x80139640` (120 bytes)
/// - Symbol: `dAcPy_c::executeState_IceDamage()`
/// - Evidence: `work/ghidra/main-gb/export/80139640_FUN_80139640.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x108C` resolves to no record, consumes input `3` and posts
/// `0x80375C2C` with `0`. When input bits `0x180000` are set, calls the
/// map-object exit effect `0x8014AEF0`.
///
/// # Safety
/// `this`, its `+0x108C` handle and the event vtable must be live.
///
/// # Confidence
/// high - the record test, both branches and their calls are literal.
pub unsafe fn d_ac_py_execute_state_ice_damage(this: usize) {
    let held = platform::call1(FUN_80162D00, crate::game::layouts::DaPlBase::at(this as usize).unk_108c());
    if held == 0 {
        platform::call2(FUN_80056CB0, this as u32, 3);
        let _ = vcall60_2(this, 0x294, G_80375C2C as u32, 0);
    } else if (crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 0x180000) != 0 {
        platform::call1(W93_FUN_8014AEF0, held);
    }
}

/// Attempts to start the partner interaction and hands the mode over.
///
/// # Original
/// - Ghidra: `FUN_801397D0` at `0x801397D0` (372 bytes)
/// - Symbol: `dAcPy_c::setRideOffYoshiJump(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801397d0_FUN_801397d0.c`
///
/// # Arguments
/// * `this` - player.
/// * `other` - candidate partner object.
///
/// # Returns
/// `1` when the attempt was accepted, `0` when a guard rejected it.
///
/// # Side effects
/// Requires `0x8014E9D0`, input `4` and the `+0xEA4` record. Without input
/// bit 0 it stores `+0x2530 = 10`, calls the `+0x3FC` and `+0x434` virtuals;
/// with the bit set it writes `+0x10C`/`+0xEC`, posts `0x80375F30` and sets
/// record mode `3`. Always calls `0x80055D00`.
///
/// # Safety
/// `this`, `other` and the event vtable must be live.
///
/// # Confidence
/// medium - the guards, stores and virtual slots are literal; the cached
/// `+0x2530` word role is inferred.
pub unsafe fn d_ac_py_set_ride_off_yoshi_jump(this: usize, other: usize) -> u32 {
    if platform::call1(W93_FUN_8014E9D0, other as u32) == 0 {
        return 0;
    }
    if platform::call1(FUN_8005E780, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if platform::call1(FUN_8004DD00, this as u32) != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, this as u32, 4) != 0 {
        return 0;
    }
    if (DaPlBase::at(other).flags_10d4() & 1) == 0 {
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2530(10);
        let _ = vcall60_f64_f64_u32_u32_u32(
            this,
            0x3FC,
            (read_f32(R2_5920_0_1) + read_f32(R2_7838_3_628)) as f64,
            DBaseActor::at(other).forward_speed() as f64,
            1,
            1,
            1,
        );
        let _ = vcall60_2(this, 0x434, 0x17, 0);
    } else {
        let magnitude = DBaseActor::at(other).forward_speed().abs();
        let mut speed = platform::read_u32(R2_5928_ZERO);
        if magnitude < read_f32(R2_58A4_1_5) {
            speed = if DActor::at(other).facing() == 1 {
                platform::read_u32(R2_58FC_ONE)
            } else {
                platform::read_u32(W93_R2_58BC_NEG1)
            };
        }
        let base = read_f32(R2_7838_3_628);
        let offset = read_f32(W93_R2_589C_0_2);
        crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(speed));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(base - offset);
        let _ = vcall60_2(this, 0x294, DATA_80375F30 as u32, 0);
        platform::call2(FUN_8005E3B0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
    }
    platform::call1(FUN_80055D00, this as u32);
    1
}

/// Returns the partner object when input `0x4B` is held.
///
/// # Original
/// - Ghidra: `FUN_80139950` at `0x80139950` (72 bytes)
/// - Symbol: `dAcPy_c::getRideYoshi()`
/// - Evidence: `work/ghidra/main-gb/export/80139950_FUN_80139950.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// The `0x80162D00(+0x1008)` partner, or `0` when input `0x4B` is clear.
///
/// # Side effects
/// One input test and one record lookup.
///
/// # Safety
/// `this` must be live; `+0x1008` may be null, which the callee accepts.
///
/// # Confidence
/// high - the input test and the two calls are literal.
pub unsafe fn d_ac_py_get_ride_yoshi(this: usize) -> u32 {
    if platform::call2(FUN_80056CF0, this as u32, 0x4B) == 0 {
        return 0;
    }
    platform::call1(FUN_80162D00, crate::game::layouts::DaPlBase::at(this as usize).unk_1008())
}

/// Stores the first attach handle and posts the attach event.
///
/// # Original
/// - Ghidra: `FUN_801399A0` at `0x801399A0` (100 bytes)
/// - Symbol: `dAcPy_c::setRideOnYoshi(daYoshi_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801399a0_FUN_801399a0.c`
///
/// # Arguments
/// * `this` - player.
/// * `handle` - pointer to the handle word to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x1008` is still zero, stores `*handle`, consumes input `0x4B` and
/// posts `0x803762B0` with `0`.
///
/// # Safety
/// `this` and `handle` must be readable; the event vtable must be live.
///
/// # Confidence
/// high - the null test, store and two calls are literal.
pub unsafe fn d_ac_py_set_ride_on_yoshi(this: usize, handle: usize) {
    if crate::game::layouts::DaPlBase::at(this as usize).unk_1008() == 0 {
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_1008(DAcPyCHandle::at(handle).unk_0());
        platform::call2(FUN_80056C70, this as u32, 0x4B);
        let _ = vcall60_2(this, 0x294, W93_DATA_803762B0 as u32, 0);
    }
}

/// Detaches the current partner and clears the attach inputs.
///
/// # Original
/// - Ghidra: `FUN_80139A90` at `0x80139A90` (232 bytes)
/// - Symbol: `dAcPy_c::finalizeState_RideYoshi()`
/// - Evidence: `work/ghidra/main-gb/export/80139a90_FUN_80139a90.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x100`, detaches `+0x1008` through `0x8014EB80` (with input
/// `0xB5` when `+0x6F4 == 1`), copies the partner's `+0x1080` byte, clears
/// the handle, resets the `+0xEA4` record, consumes five inputs, seeds
/// `+0x2A84 = 10` and calls `0x80060860` when input `0xC5` is clear.
///
/// # Safety
/// `this`, a non-null `+0x1008` partner and the event vtable must be live.
///
/// # Confidence
/// medium - every store and call is literal; the partner byte copy role is
/// inferred.
pub unsafe fn d_ac_py_finalize_state_ride_yoshi(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0) as i16);
    let partner = platform::call1(FUN_80162D00, crate::game::layouts::DaPlBase::at(this as usize).unk_1008()) as usize;
    if partner != 0 {
        if (crate::game::layouts::DaPlBase::at(this as usize).unk_6f4() as i32) == 1 {
            platform::call2(FUN_80056C70, partner as u32, 0xB5);
        }
        platform::call1(W93_FUN_8014EB80, partner as u32);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_1080(DaPlBase::at(partner).unk_1080());
    }
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1008(0);
    platform::call2(FUN_8005E460, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    for id in [0x4Bu32, 0x7A, 0x7E, 0x93, 0x81] {
        platform::call2(FUN_80056CB0, this as u32, id);
    }
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2a84(10);
    if platform::call2(FUN_80056CF0, this as u32, 0xC5) == 0 {
        platform::call0(W93_FUN_80060860);
    }
    platform::call1(FUN_80055D00, this as u32);
}

/// Runs the partner-dependent trick branch.
///
/// # Original
/// - Ghidra: `FUN_80139B80` at `0x80139B80` (196 bytes)
/// - Symbol: `dAcPy_c::executeState_RideYoshi()`
/// - Evidence: `work/ghidra/main-gb/export/80139b80_FUN_80139b80.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Consumes input `3`; when [`d_ac_py_get_ride_yoshi`] returns no partner, posts
/// `0x80375C6C` with `0`. Otherwise runs the `+0x448` virtual, and either
/// consumes input `3` again (partner input `0xB3` set) or falls through to
/// [`d_ac_py_set_ride_off_yoshi_jump`] when `+0x14A8` is zero.
///
/// # Safety
/// `this` and the partner returned by [`d_ac_py_get_ride_yoshi`] must be live.
///
/// # Confidence
/// medium - the branches and calls are literal; the partner input role is
/// inferred.
pub unsafe fn d_ac_py_execute_state_ride_yoshi(this: usize) {
    platform::call2(FUN_80056CB0, this as u32, 3);
    let partner = d_ac_py_get_ride_yoshi(this) as usize;
    if partner == 0 {
        let _ = vcall60_2(this, 0x294, G_80375C6C as u32, 0);
    } else {
        let _ = vcall60_0(this, 0x448);
        if platform::call2(FUN_80056CF0, partner as u32, 0xB3) == 0 {
            if crate::game::layouts::DaPlBase::at(this as usize).unk_14a8() == 0 {
                let _ = d_ac_py_set_ride_off_yoshi_jump(this, partner);
            }
        } else {
            platform::call2(FUN_80056C70, this as u32, 3);
        }
    }
}

/// Copies one four-word record selected by `+0x14D4`/`+0x1090`.
///
/// # Original
/// - Ghidra: `FUN_80139D00` at `0x80139D00` (128 bytes)
/// - Symbol: `dAcPy_c::getCloudOffsetY()`
/// - Evidence: `work/ghidra/main-gb/export/80139d00_FUN_80139d00.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clamps `+0x14D4 & 0xFF` through `0x8005DC20`, reads the four words of the
/// `0x44`-stride record at `0x80371648`, and passes them with `+0x1090 & 0xFF`
/// to `0x8005DC40`. The callee's `f64` result is not used by the caller.
///
/// # Safety
/// `this` must be live; the `0x80371648` table must be readable.
///
/// # Confidence
/// medium - the clamp, record copy and call are literal; the record layout is
/// inferred from the stride.
pub unsafe fn d_ac_py_get_cloud_offset_y(this: usize) {
    let player = crate::game::layouts::DaPlBase::at(this as usize).powerup();
    let selector = platform::call2(
        W93_FUN_8005DC20,
        W93_DATA_80370DA0 as u32,
        crate::game::layouts::DaPlBase::at(this as usize).unk_14d4() & 0xFF,
    ) & 0xFF;
    let base = selector as usize * 0x44;
    let mut values = crate::platform::GuestLocal::new( [0u32; 4]);
    for (index, slot) in values.iter_mut().enumerate() {
        *slot = platform::read_u32(W93_DATA_80371648 + base + index * 4);
    }
    let _ = call_u32_ptr_u32_f64(
        W93_FUN_8005DC40,
        W93_DATA_80370DA0 as u32,
        values.as_ptr(),
        player & 0xFF,
    );
}

/// Posts sound/action `0` on the model and enters state `1`.
///
/// # Original
/// - Ghidra: `FUN_80139D80` at `0x80139D80` (92 bytes)
/// - Symbol: `dAcPy_c::setCloudStateMove()`
/// - Evidence: `work/ghidra/main-gb/export/80139d80_FUN_80139d80.c`
///
/// # Arguments
/// * `this` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls slot `+0x5C` of `+0x2A64` with the `0x80370DCC`/`0x80370DD0` floats
/// and id `0`, then stores state `1` at `+0x14A4`.
///
/// # Safety
/// `this` and its `+0x2A64` model must be live.
///
/// # Confidence
/// medium - the call and store are literal; the two data floats are read at
/// runtime and their values are not in the loaded image.
pub unsafe fn d_ac_py_set_cloud_state_move(this: usize) {
    let sub = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let _ = vcall_f64_f64_f64_u32(
        sub,
        0x5C,
        read_f32(W93_DATA_80370DCC) as f64,
        read_f32(W93_DATA_80370DD0) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0,
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
}

/// Stores the two motion values and refreshes the ground-facing byte.
///
/// Copies `param_1` into `+0xEC` and `param_2` into both `+0x10C` and
/// `+0x110`. The byte at `+0x348` becomes `1` when `param_2` is at or below the
/// `r2 - 0x5928` zero float, otherwise `0`, and event `0x803764B0` is posted
/// with `param_4`.
///
/// # Original
/// - Ghidra: `FUN_80146E20` at `0x80146E20` (108 bytes)
/// - Symbol: `dAcPy_c::setCannonJump(float, float, int)`
/// - Evidence: `work/ghidra/main-gb/export/80146e20_FUN_80146e20.c`
///
/// # Arguments
/// * `param_1` - value written to `+0xEC`.
/// * `param_2` - value written to `+0x10C` and `+0x110`.
/// * `param_3` - player.
/// * `param_4` - event argument.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes three floats, the `+0x348` byte and posts one `+0x294` event.
///
/// # Safety
/// `param_3` must be a live actor with a readable `+0x60` vtable.
///
/// # Confidence
/// high - the three stores, the sign test and the single event are literal.
pub unsafe fn d_ac_py_set_cannon_jump(param_1: f64, param_2: f64, param_3: usize, param_4: u32) -> u32 {
    DBaseActor::at(param_3).set_forward_speed(param_2 as f32);
    DBaseActor::at(param_3).set_forward_speed_target(param_2 as f32);
    DBaseActor::at(param_3).speed().set_y(param_1 as f32);
    if (param_2 as f32) <= read_f32(R2_5928_ZERO) {
        DActor::at(param_3).set_facing(1);
    } else {
        DActor::at(param_3).set_facing(0);
    }
    wm_actor_vcall2(param_3, 0x294, W95_DATA_803764B0 as u32, param_4);
    1
}

/// Tests whether the actor's action kind equals one.
///
/// The guard requires the `+0x27C8` cooldown to be zero, action bit `0x4000`
/// clear and action `0x9F` set. Then, unless `0x8004DD00` or action `0x87`
/// claim the frame, returns the `countLeadingZeros(kind - 1) >> 5` idiom, which
/// is `1` exactly when `0x80146FA0` reports kind `1`.
///
/// # Original
/// - Ghidra: `FUN_80146F00` at `0x80146F00` (152 bytes)
/// - Symbol: `dAcPy_c::isEnablePropelJump()`
/// - Evidence: `work/ghidra/main-gb/export/80146f00_FUN_80146f00.c`
///
/// # Arguments
/// * `param_1` - player.
///
/// # Returns
/// `1` when the kind is one, otherwise `0`.
///
/// # Side effects
/// None beyond the two query calls.
///
/// # Safety
/// `param_1` must be a live actor and `0x80146FA0` must be usable.
///
/// # Confidence
/// high - the guard and the leading-zero idiom are literal.
pub unsafe fn d_ac_py_is_enable_propel_jump(param_1: usize) -> u32 {
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_27c8() != 0
        || (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 0x4000) != 0
        || platform::call2(FUN_80056CF0, param_1 as u32, 0x9F) == 0
    {
        return 0;
    }
    if platform::call1(FUN_8004DD00, param_1 as u32) == 0
        && platform::call2(FUN_80056CF0, param_1 as u32, 0x87) == 0
    {
        let kind = d_ac_py_get_spin_action_mode(param_1);
        return kind.wrapping_sub(1).leading_zeros() >> 5;
    }
    0
}

/// Classifies the actor's current action into the `4`-versus-other kind.
///
/// Starts from the signed `+0x1090` state byte. When `0x8012DC60` is zero it
/// prefers the kind of the object returned by `0x8012DBE0`; if that is also
/// zero, state `4` is remapped to `1` only when the actor's `+0x3CC` slot
/// accepts the request. `0x8012DC60` itself forces kind `4`. The
/// `countLeadingZeros(kind - 4) >> 5` idiom returns `1` exactly for kind `4`.
///
/// # Original
/// - Ghidra: `FUN_80146FA0` at `0x80146FA0` (156 bytes)
/// - Symbol: `dAcPy_c::getSpinActionMode()`
/// - Evidence: `work/ghidra/main-gb/export/80146fa0_FUN_80146fa0.c`
///
/// # Arguments
/// * `param_1` - player.
///
/// # Returns
/// `1` when the resolved kind is `4`, otherwise `0`.
///
/// # Side effects
/// Calls `0x8012DC60`, `0x8012DBE0` and the actor's `+0x3CC` slot.
///
/// # Safety
/// `param_1` must be live and the returned object, when non-zero, must hold a
/// readable `+0x1090` word.
///
/// # Confidence
/// medium - the ladder is literal; the semantic meaning of kind `4` is not
/// named by the export.
pub unsafe fn d_ac_py_get_spin_action_mode(param_1: usize) -> u32 {
    let mut kind = (crate::game::layouts::DaPlBase::at(param_1 as usize).powerup() as u8 as i8) as i32;
    let first = crate::platform::call1(FUN_8012DC60, param_1 as u32);
    if first == 0 {
        let second = platform::call1(W95_FUN_8012DBE0, param_1 as u32) as usize;
        if second == 0 {
            if kind == 4 && vcall60_0(param_1, 0x3CC) != 0 {
                kind = 1;
            }
        } else {
            kind = (DaPlBase::at(second).powerup() as u8 as i8) as i32;
        }
    } else {
        kind = 4;
    }
    kind.wrapping_sub(4).leading_zeros() >> 5
}

/// Finishes the actor's `2` action when its sub-controller allows it.
///
/// Requests event `2` from the `+0xEA4` sub-controller, re-issues event `2`
/// when `+0x1090` is already `4`, and then, provided the `+0x27C8` cooldown is
/// clear, the sub-controller reports idle, action bit `0x4000` is clear and
/// action `0x9F` is set, optionally runs `0x80141FD0`/`0x8012E120` for action
/// bit `0`, posts action `0x8A` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80147040` at `0x80147040` (188 bytes)
/// - Symbol: `dAcPy_c::setSpinActionReq()`
/// - Evidence: `work/ghidra/main-gb/export/80147040_FUN_80147040.c`
///
/// # Arguments
/// * `param_1` - player.
///
/// # Returns
/// `1` when the action was completed, otherwise `0`.
///
/// # Side effects
/// Calls `0x8005E460`, `0x8005E3B0`, `0x8005E780`, `0x80056CF0`,
/// `0x80141FD0` and `0x8012E120`; posts action `0x8A`.
///
/// # Safety
/// `param_1` and its `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// medium - every guard and call is literal; the two `0x8014xxxx` callees are
/// only identified by address.
pub unsafe fn d_ac_py_set_spin_action_req(param_1: usize) -> u32 {
    platform::call2(FUN_8005E460, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 2);
    if crate::game::layouts::DaPlBase::at(param_1 as usize).powerup() == 4 {
        platform::call2(FUN_8005E3B0, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 2);
    }
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_27c8() == 0
        && platform::call1(FUN_8005E780, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        && (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 0x4000) == 0
        && platform::call2(FUN_80056CF0, param_1 as u32, 0x9F) != 0
    {
        if (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 1) != 0 {
            platform::call1(W95_FUN_80141FD0, param_1 as u32);
            platform::call1(W95_FUN_8012E120, param_1 as u32);
        }
        platform::call2(FUN_80056C70, param_1 as u32, 0x8A);
        return 1;
    }
    0
}

/// Starts the player's spin after a shake (action `0x8A`).
///
/// Requires actions `4`, `6`, `8` and `0x87` to be clear while `0x8A` is set,
/// and `0x80047F10` to report idle. With action bit `2` clear it seeds the
/// `+0x27C8` cooldown with `0x1E`, calls `0x801299B0`, and either posts event
/// `0x803762F0` with argument `0` (bit `1` set, kind `0`) or runs
/// `0x8013C280`. The fall-through calls `0x80129950` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80147100` at `0x80147100` (324 bytes)
/// - Symbol: `dAcPy_c::setSpinAction()`
/// - Evidence: `work/ghidra/main-gb/export/80147100_FUN_80147100.c`
///
/// # Arguments
/// * `param_1` - player.
///
/// # Returns
/// `1` when the action step ran, otherwise `0`.
///
/// # Side effects
/// Calls `0x8004DD00`, `0x80056CF0` five times, `0x80047F10`, `0x801299B0`,
/// [`d_ac_py_get_spin_action_mode`], `d_ac_py_set_propel_action`, `0x80129950` and one `+0x294` slot; writes
/// `+0x27C8`.
///
/// # Safety
/// `param_1` must be a live actor.
///
/// # Confidence
/// medium - the guards and the two exits are literal; the action semantics are
/// inferred from the surrounding action-bit code.
pub unsafe fn d_ac_py_set_spin_action(param_1: usize) -> u32 {
    if platform::call1(FUN_8004DD00, param_1 as u32) == 0
        && platform::call2(FUN_80056CF0, param_1 as u32, 4) == 0
        && platform::call2(FUN_80056CF0, param_1 as u32, 6) == 0
        && platform::call2(FUN_80056CF0, param_1 as u32, 8) == 0
        && platform::call2(FUN_80056CF0, param_1 as u32, 0x87) == 0
        && platform::call2(FUN_80056CF0, param_1 as u32, 0x8A) != 0
        && platform::call1(W95_FUN_80047F10, param_1 as u32) == 0
    {
        if (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 2) == 0 {
            crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_27c8(0x1E);
            d_ac_py_reset_miss_spin(param_1);
            if d_ac_py_get_spin_action_mode(param_1) == 0 {
                if (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 1) != 0 {
                    wm_actor_vcall2(param_1, 0x294, G_803762F0 as u32, 0);
                    return 1;
                }
            } else if d_ac_py_set_propel_action(param_1) != 0 {
                return 1;
            }
            platform::call1(W95_FUN_80129950, param_1 as u32);
            return 1;
        }
    }
    0
}

/// Seeds the actor's `0x5A`-frame latch.
///
/// # Original
/// - Ghidra: `FUN_801474B0` at `0x801474B0` (20 bytes)
/// - Symbol: `dAcPy_c::setItemGetEffect()`
/// - Evidence: `work/ghidra/main-gb/export/801474b0_FUN_801474b0.c`
///
/// # Arguments
/// * `param_1` - actor owning the two fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x5A` at `+0x27FC` and `0` at `+0x2800`.
///
/// # Safety
/// `param_1 + 0x27FC..+0x2804` must be writable.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn d_ac_py_set_item_get_effect(param_1: usize) {
    crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_27fc(0x5A);
    crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2800(0);
}

/// Cancels the `0x5A` latch and closes the two effect slots.
///
/// When `+0x27FC` is non-zero it first ticks the `+0x2804` effect record and,
/// if `+0x2800` is still zero, ticks the `+0x292C` slot. The latch is cleared at
/// the end either way.
///
/// # Original
/// - Ghidra: `FUN_801474F0` at `0x801474F0` (108 bytes)
/// - Symbol: `dAcPy_c::endPowerUpEffect()`
/// - Evidence: `work/ghidra/main-gb/export/801474f0_FUN_801474f0.c`
///
/// # Arguments
/// * `param_1` - actor owning the latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls one `+0x10` slot on each effect record and writes `+0x27FC`.
///
/// # Safety
/// `+0x2804` and `+0x292C` must each hold a live vtable pointer when the latch
/// is non-zero.
///
/// # Confidence
/// medium - the latch test and slot offsets are literal; the slot arity is
/// taken from the export, which prints no arguments.
pub unsafe fn d_ac_py_end_power_up_effect(param_1: usize) {
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_27fc() != 0 {
        let _ = vcall0(param_1 + crate::game::layouts::DAcPy::OFFSET_UNK_2804, 0x10);
        if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2800() == 0 {
            let _ = vcall0(param_1 + crate::game::layouts::DAcPy::OFFSET_UNK_292C, 0x10);
        }
    }
    crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_27fc(0);
}

/// Draws the two `itemget` effects while the `0x5A` latch runs.
///
/// Builds a `0x18`-byte transform at `auStack_1C` through `0x8006CED0`, picks
/// the colour word from `r2 - 0x58FC` (`1.0f`) or, in state `3`, from
/// `r2 - 0x58C0` (`0.7f`), and posts `Wm_mr_itemget01` on the `+0x2804` record.
/// When `+0x2800` is zero it also sets the alpha/colour through the `+0x58`
/// slot, calls `0x8016CFD0` and posts `Wm_mr_itemget02` on `+0x292C`.
///
/// # Original
/// - Ghidra: `FUN_80147560` at `0x80147560` (276 bytes)
/// - Symbol: `dAcPy_c::updateItemGetEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80147560_FUN_80147560.c`
///
/// # Arguments
/// * `param_1` - actor owning the two effect records.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CED0`, four `+0xA0`/`+0x58` slot methods and `0x8016CFD0`.
///
/// # Safety
/// `+0x2804`/`+0x292C` must be live effect records and `+0x27FC` the running
/// latch.
///
/// # Confidence
/// medium - the two colour constants and the two names are literal; the slot
/// argument lists are taken from the export.
pub unsafe fn d_ac_py_update_item_get_effect(param_1: usize) {
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_27fc() == 0 {
        return;
    }
    let mut transform = crate::platform::GuestLocal::new( [0f32; 6]);
    platform::call2(
        FUN_8006CED0,
        transform.as_mut_ptr() as u32,
        param_1 as u32,
    );
    let mut colour = platform::read_u32(R2_58FC_ONE);
    if crate::game::layouts::DaPlBase::at(param_1 as usize).powerup() == 3 {
        colour = platform::read_u32(R2_58C0_0_7);
    }
    let mut colour_record = crate::platform::GuestLocal::new( [colour; 3]);
    vcall6(
        param_1 + crate::game::layouts::DAcPy::OFFSET_UNK_2804,
        0xA0,
        W95_NAME_80325400 as u32,
        0,
        transform.as_mut_ptr() as u32,
        0,
        colour_record.as_mut_ptr() as u32,
    );
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2800() == 0 {
        let mut alpha = crate::game::layouts::DAcPy::at(param_1 as usize).unk_27fc() << 3;
        if alpha > 0xFF {
            alpha = 0xFF;
        }
        vcall6(
            param_1 + crate::game::layouts::DAcPy::OFFSET_UNK_2804,
            0x58,
            0xFF,
            0xFF,
            0xFF,
            alpha & 0xFF,
            3,
        );
        platform::call1(W95_FUN_8016CFD0, (param_1 + crate::game::layouts::DAcPy::OFFSET_UNK_2804) as u32);
        vcall6(
            param_1 + crate::game::layouts::DAcPy::OFFSET_UNK_292C,
            0xA0,
            W95_NAME_80325410 as u32,
            0,
            transform.as_mut_ptr() as u32,
            0,
            colour_record.as_mut_ptr() as u32,
        );
    }
}

/// Tracks the item-pickup approach and its two effect timers.
///
/// Decrements `+0x2A54` and `+0x2A5C`. When the actor's `+0xE0` slot reports
/// idle it validates the pickup with [`d_ac_py_is_drawing_fukidashi`], [`d_ac_py_is_enable_propel_jump`] and
/// `0x8012DC20`, seeding `+0x2A54` with `3` on failure; otherwise it measures
/// the target with `0x80147700` and compares the distance against
/// `r2 - 0x56A8`/`r2 - 0x56A4`. The `+0x2A58` latch then drives the `0x800B3600`
/// / `0x800B3750` per-player calls and the `0x1E0`/`0xF0` cooldowns.
///
/// # Original
/// - Ghidra: `FUN_80147820` at `0x80147820` (608 bytes)
/// - Symbol: `dAcPy_c::managePropelFukidashi()`
/// - Evidence: `work/ghidra/main-gb/export/80147820_FUN_80147820.c`
///
/// # Arguments
/// * `param_1` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80147A80`, `0x80146F00`, `0x8012DC20`, `0x80147700`,
/// `0x800B3600`/`0x800B3750` and two `+0x60` slots; writes `+0x2A54`,
/// `+0x2A58` and `+0x2A5C`.
///
/// # Safety
/// `param_1` must be a live actor and `0x80147700` must fill a four-float
/// buffer.
///
/// # Confidence
/// medium - the whole ladder is literal; the distance buffer is a four-float
/// local in the export and only entry `0` is read here.
pub unsafe fn d_ac_py_manage_propel_fukidashi(param_1: usize) {
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a54() != 0 {
        crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a54(crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a54() - 1);
    }
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a5c() != 0 {
        crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a5c(crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a5c() - 1);
    }
    if vcall60_0(param_1, 0xE0) == 0 {
        let mut latch = false;
        if d_ac_py_is_drawing_fukidashi(param_1) == 0
            || d_ac_py_is_enable_propel_jump(param_1) == 0
            || platform::call1(W95_FUN_8012DC20, param_1 as u32) != 0
        {
            crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a54(3);
        } else if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a54() == 0 {
            latch = true;
        }
        if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a58() == 0 {
            if latch {
                crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a58(1);
                crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a5c(0x1E0);
            }
        } else if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a5c() == 0 && hash_9_b640_b6_c_7736_ff3_e() == 0 {
            platform::call3(
                FUN_800B3750,
                (crate::game::layouts::DActor::at(param_1 as usize).owner_player() as u8) as i8 as i32 as u32,
                1,
                0,
            );
        } else if latch {
            platform::call2(
                W95_FUN_800B3600,
                (crate::game::layouts::DActor::at(param_1 as usize).owner_player() as u8) as i8 as i32 as u32,
                1,
            );
        } else {
            platform::call3(
                FUN_800B3750,
                (crate::game::layouts::DActor::at(param_1 as usize).owner_player() as u8) as i8 as i32 as u32,
                1,
                0,
            );
        }
        return;
    }
    let mut distance = crate::platform::GuestLocal::new( [0f32; 4]);
    let mut latch = false;
    if vcall60_0(param_1, 0x74) != 0
        && platform::call2(
            W95_FUN_80147700,
            param_1 as u32,
            distance.as_mut_ptr() as u32,
        ) != 0
    {
        if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a58() == 0 {
            if distance[0] < read_f32(W95_R2_56A8) {
                latch = true;
            }
        } else if distance[0] < read_f32(W95_R2_56A4) {
            latch = true;
        }
    }
    if latch {
        if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a54() != 0 {
            latch = false;
        }
    } else {
        crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a54(3);
    }
    if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a58() == 0 {
        if latch {
            crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a58(1);
            platform::call2(
                W95_FUN_800B3600,
                (crate::game::layouts::DActor::at(param_1 as usize).owner_player() as u8) as i8 as i32 as u32,
                8,
            );
            crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a5c(0xF0);
        }
    } else {
        if crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a5c() == 0 {
            platform::call3(
                FUN_800B3750,
                (crate::game::layouts::DActor::at(param_1 as usize).owner_player() as u8) as i8 as i32 as u32,
                8,
                0,
            );
        }
        if !latch {
            crate::game::layouts::DAcPy::at(param_1 as usize).set_unk_2a58(0);
            platform::call3(
                FUN_800B3750,
                (crate::game::layouts::DActor::at(param_1 as usize).owner_player() as u8) as i8 as i32 as u32,
                8,
                0,
            );
        }
    }
}

/// Tests the player's `+0x120D` byte against the `0x27` base value.
///
/// Requires an idle `+0xE0` slot, action `0x9F` set, `0x8004DDE0` clear, no
/// `+0x27C8` cooldown, action bit `0x4000` clear, actions `0x65` and `4` clear,
/// and `r13 - 0x5460` zero. The result is the decompiler's
/// `(value << clz(value ^ 2)) >> 31` bit test on `+0x120D - 0x27`.
///
/// # Original
/// - Ghidra: `FUN_80147A80` at `0x80147A80` (212 bytes)
/// - Symbol: `dAcPy_c::isDrawingFukidashi()`
/// - Evidence: `work/ghidra/main-gb/export/80147a80_FUN_80147a80.c`
///
/// # Arguments
/// * `param_1` - player.
///
/// # Returns
/// `1` when the shifted bit is set, otherwise `0`.
///
/// # Side effects
/// None beyond the query calls.
///
/// # Safety
/// `param_1` must be live and `r13 - 0x54B8` must hold a player.
///
/// # Confidence
/// medium - the guard is literal; the bit test is reproduced with
/// `wrapping_shl` because the decompiler's shift-by-32 case is undefined in C.
pub unsafe fn d_ac_py_is_drawing_fukidashi(param_1: usize) -> u32 {
    if wm_actor_vcall0(param_1, 0xE0) != 0
        || platform::call2(FUN_80056CF0, param_1 as u32, 0x9F) == 0
        || platform::call1(W95_FUN_8004DDE0, param_1 as u32) != 0
        || crate::game::layouts::DAcPy::at(param_1 as usize).unk_27c8() != 0
        || (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 0x4000) != 0
        || platform::call2(FUN_80056CF0, param_1 as u32, 0x65) != 0
        || platform::call2(FUN_80056CF0, param_1 as u32, 4) != 0
        || platform::read_u32(SDA_5460_WORD) != 0
    {
        return 0;
    }
    let stage = platform::read_u32(SDA_54B8_OBJECT) as usize;
    let value = (crate::game::layouts::DScStage::at(stage).unk_120d() as u32).wrapping_sub(0x27);
    let shift = (value ^ 2).leading_zeros();
    (value.wrapping_shl(shift)) >> 31
}

/// Tests whether a nearby target is close enough to interact with.
///
/// Chains [`d_ac_py_is_drawing_fukidashi`], the `+0x1EC` collision query `0x80070CB0` and
/// `0x80162D00` on the `+0x2A78` target record; all three must pass.
///
/// # Original
/// - Ghidra: `FUN_80147B60` at `0x80147B60` (96 bytes)
/// - Symbol: `dAcPy_c::isDrawingCarryFukidashi()`
/// - Evidence: `work/ghidra/main-gb/export/80147b60_FUN_80147b60.c`
///
/// # Arguments
/// * `param_1` - player.
///
/// # Returns
/// `1` when every test passes, otherwise `0`.
///
/// # Side effects
/// Calls `0x80147A80`, `0x80070CB0` and `0x80162D00`.
///
/// # Safety
/// `param_1 + 0x1EC` must be a live collision record and `+0x2A78` a live
/// target.
///
/// # Confidence
/// medium - the three-way chain is literal; the export drops the
/// `0x80147A80` argument, so `param_1` is passed explicitly.
pub unsafe fn d_ac_py_is_drawing_carry_fukidashi(param_1: usize) -> u32 {
    if d_ac_py_is_drawing_fukidashi(param_1) == 0
        || platform::call1(FUN_80070CB0, (param_1 + 0x1EC) as u32) == 0
        || platform::call1(
            FUN_80162D00,
            crate::game::layouts::DAcPy::at(param_1 as usize).unk_2a78(),
        ) != 0
    {
        return 0;
    }
    1
}

/// Starts the held-item pose and clears the `+0x14A4` state.
///
/// Posts stream event `0x4B` with the `0x80371150`/`0x80371154` float pair,
/// clears actions `0x1F`, `0xA8`, `0x8F` and `0x2B`, sets the `+0xEA4`
/// sub-controller to mode `4`, zeroes `+0x10C`/`+0x110`/`+0x114`, and either
/// leaves `+0x14AC` clear with `+0x118 = 0x802F5740` or, when `+0x14A0` is
/// set, stores `-6.0f` into `+0xEC`/`+0x118` and sets `+0x14AC = 1`. Finally
/// seeds `+0x17C0`, `+0x14A8` and `+0x14A4` and forces mode `2`.
///
/// # Original
/// - Ghidra: `FUN_80126970` at `0x80126970` (264 bytes)
/// - Symbol: `dAcPy_c::initializeState_SpinHipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/80126970_FUN_80126970.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six action queries, one stream event, one sub-controller mode write and
/// eleven field stores.
///
/// # Safety
/// `object + 0x2A64` must hold a live model/stream controller.
///
/// # Confidence
/// high - every query, store and the single stream event are literal.
pub unsafe fn d_ac_py_initialize_state_spin_hip_attack(object: usize) {
    let stream = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(0);
    vcall_f64_f64_f64_u32(
        stream,
        0x5C,
        read_f32(W96_DATA_80371150) as f64,
        read_f32(W96_DATA_80371154) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x4B,
    );
    platform::call2(FUN_80056C70, object as u32, 0x1F);
    platform::call2(FUN_80056C70, object as u32, 0xA8);
    platform::call2(FUN_80056C70, object as u32, 0x8F);
    platform::call2(FUN_80056C70, object as u32, 0x2B);
    platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(f32::from_bits(zero));
    if crate::game::layouts::DaPlBase::at(object as usize).unk_14a0() == 0 {
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(0);
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(W96_DATA_802F5740)));
    } else {
        let negative = platform::read_u32(W96_R2_5924_NEG6);
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(1);
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(negative));
        crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(f32::from_bits(negative));
    }
    crate::game::layouts::DAcPy::at(object as usize).set_unk_17c0(0x1000);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a8(10);
    platform::call2(SET_MODE, object as u32, 2);
}

/// Recomputes the movement mode and refreshes the action gates.
///
/// Runs [`wm_set_flag_c1_if_active`], clears the pose halfword `+0x100`,
/// clears action `0x88`, mirrors the `+0x3D4` query into action `0x0C` and
/// raises action `0x0E` for the `0x18000000` bits. It then decides whether
/// `+0x1564` stays `0`, updates the `0x47`/`0x48` action pair, copies the
/// record height (or the `+0xEC` height when the record height is zero),
/// calls `0x80127600` with the two record words, refreshes `+0x102` and
/// finishes with [`d_ac_py_set_jump_common_base`].
///
/// # Original
/// - Ghidra: `FUN_80127FC0` at `0x80127FC0` (460 bytes)
/// - Symbol: `dAcPy_c::_jumpSet(daPlBase_c::jmpInf_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80127fc0_FUN_80127fc0.c`
///
/// # Arguments
/// * `object` - player.
/// * `record` - Optional five-word record: `+0x04` height, `+0x08` mode word,
///   `+0x0C` extra word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Many action writes, one virtual slot call with one argument (`0x444`),
/// and one `0x80127600` call.
///
/// # Safety
/// `object` must be live; when non-zero, `record` must hold at least four
/// readable words.
///
/// # Confidence
/// medium - the guard ladder and stores are literal; the export drops the
/// arguments of `0x80145E40` and `0x801275B0`, so the actor is passed and the
/// two calls are made by raw address.
pub unsafe fn d_ac_py_jump_set(object: usize, record: usize) {
    wm_set_flag_c1_if_active(object);
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_x((0) as i16);
    platform::call2(FUN_80056CB0, object as u32, 0x88);
    if vcall60_0(object, 0x3D4) == 0 {
        platform::call2(FUN_80056CB0, object as u32, 0x0C);
    } else {
        platform::call2(FUN_80056C70, object as u32, 0x0C);
    }
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (bits & 0x1800_0000) != 0 {
        platform::call2(FUN_80056C70, object as u32, 0x0E);
    }
    let mut mode = 1u32;
    if record != 0 {
        mode = JmpInf::at(record).unk_8();
    }
    if platform::call2(FUN_80056CF0, object as u32, 0xC0) != 0 {
        mode = 0;
    }
    // observed: 0x80128070 reads the flags again.
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (bits & 0x1800_0000) != 0
        || crate::game::layouts::DAcPy::at(object as usize).unk_1568() == 0
        || vcall60_0(object, 0x3C8) != 0
        || crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() < read_f32(R2_5904_THREE)
        || mode == 0
    {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_1564(0);
    }
    if wm_find_actor_state_one(object) != 0
        && platform::call2(FUN_80056CF0, object as u32, 0x47) != 0
    {
        platform::call2(FUN_80056C70, object as u32, 0x48);
    }
    if record == 0 {
        platform::call1(FUN_801275B0, object as u32);
    } else if JmpInf::at(record).unk_4() == read_f32(R2_5928_ZERO) {
        platform::call1(FUN_801275B0, object as u32);
    } else {
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(JmpInf::at(record).unk_4());
    }
    let extra = if record != 0 {
        JmpInf::at(record).unk_c()
    } else {
        1
    };
    platform::call3(W96_FUN_80127600, object as u32, mode, extra);
    let angle = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((angle as u16) as i16);
    d_ac_py_set_jump_common_base(object);
}

/// Clears the current action and resets the four motion fields.
///
/// Posts stream event `0x1D`, clears actions `0x97`, `0x13`, `0x9F` and
/// `0x8F`, sets bit `2` of the `+0x2A8` byte, copies the `+0x3C4` record's
/// first word into `+0x114`, stores the `+0x444` result at `+0x102` and zeroes
/// `+0x110`, `+0x10C` and `+0x11C`.
///
/// # Original
/// - Ghidra: `FUN_801286D0` at `0x801286D0` (216 bytes)
/// - Symbol: `dAcPy_c::initializeState_WallSlide()`
/// - Evidence: `work/ghidra/main-gb/export/801286d0_FUN_801286d0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One stream event, four action clears, one byte flag, one record read and
/// one virtual call with one argument.
///
/// # Safety
/// `object + 0x2A64` must hold a live stream controller and `+0x3C4` must
/// return a readable record.
///
/// # Confidence
/// high - every call, store and mask is literal.
pub unsafe fn d_ac_py_initialize_state_wall_slide(object: usize) {
    let stream = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        stream,
        0x5C,
        read_f32(W96_DATA_80370F28) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x1D,
    );
    platform::call2(FUN_80056C70, object as u32, 0x97);
    platform::call2(FUN_80056C70, object as u32, 0x13);
    platform::call2(FUN_80056C70, object as u32, 0x9F);
    platform::call2(FUN_80056C70, object as u32, 0x8F);
    crate::game::layouts::DActor::at(object as usize).bc().set_unk_bc(crate::game::layouts::DActor::at(object as usize).bc().unk_bc() | 2);
    let record = vcall60_0(object, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(DAcPyCRecord::at(record).unk_0());
    let angle = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32);
    let zero = platform::read_u32(R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((angle as u16) as i16);
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(zero));
}

/// Starts the lift action when the `+0x1464` name record matches.
///
/// Resolves the embedded name record at `+0x1464`, compares it with
/// `0x803762F0`, and when the name matches and the `0x2C` action is clear and
/// `+0x2A86` is zero, seeds `+0xEC`/`+0x10C` from the two float arguments,
/// resets the `+0xEA4` sub-controller to mode `0`, loads the six pose words,
/// clears action bit `0` and posts render event `7` through `0x800D8BB0`.
///
/// # Original
/// - Ghidra: `FUN_80128EA0` at `0x80128EA0` (276 bytes)
/// - Symbol: `dAcPy_c::setSpinSpeed(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/80128ea0_FUN_80128ea0.c`
///
/// # Arguments
/// * `object` - player.
/// * `first` - Value stored at `+0x10C`.
/// * `second` - Value stored at `+0xEC`.
///
/// # Returns
/// `1` when the action started, `0` when the name or the guards rejected it.
///
/// # Side effects
/// One name compare, one sub-controller reset, one render event and nine
/// field stores.
///
/// # Safety
/// `object + 0x1464` and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the guard chain and stores are literal; the name-record receiver
/// and the single-argument `0x800D8BB0` call are reconstructed from the
/// surrounding pattern.
pub unsafe fn d_ac_py_set_spin_speed(object: usize, first: f32, second: f32) -> u32 {
    let name = vcall0(object + 0x1464, 0x28) as usize;
    if vcall1(name, 0x10, G_803762F0 as u32) == 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x2C) != 0
        || crate::game::layouts::DAcPy::at(object as usize).unk_2a86() != 0
    {
        return 0;
    }
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(second);
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(first);
    platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2a86(0x1E);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_251c(0x1E);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2520(0x2000);
    crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0xFFFF_FFFE);
    let sound = platform::read_u32(W96_SDA_5678);
    let bank = vcall60_0(object, 0x6C) as usize;
    platform::call5(
        FUN_800D8BB0,
        sound,
        DAcPyCBank::at(bank).unk_0() as u32,
        7,
        0,
        0,
    );
    1
}

/// Clears the `+0x2760` handle and notifies the `+0x2538` sub-object.
///
/// # Original
/// - Ghidra: `FUN_801291F0` at `0x801291F0` (36 bytes)
/// - Symbol: `dAcPy_c::endSpinJumpEffect()`
/// - Evidence: `work/ghidra/main-gb/export/801291f0_FUN_801291f0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x2760` and calls slot `0x18` of the embedded `+0x2538` object.
///
/// # Safety
/// `object + 0x2538` must hold a live embedded object with a readable vtable.
///
/// # Confidence
/// medium - the guard, the store and the slot dispatch are literal; the export
/// drops the dispatch's argument list, so only the receiver is reconstructed.
pub unsafe fn d_ac_py_end_spin_jump_effect(object: usize) {
    if crate::game::layouts::DAcPy::at(object as usize).unk_2760() == 0 {
        return;
    }
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2760(0);
    let _ = vcall0(object + crate::game::layouts::DAcPy::OFFSET_UNK_2538, 0x18);
}

/// Starts the thrown/held action and seeds the `+0x251C` pose timer.
///
/// Copies the `+0x348` facing byte to `+0x27CC`, clears eight actions, resets
/// `+0x252C`/`+0x251C`/`+0x2520`, calls [`d_ac_py_set_spin_jump_effect`] with `1`, and then
/// either raises event `0x10F` or, when the `0x2C` action is set, posts stream
/// event `0x47`. In the normal branch it sets the `+0xEA4` mode to `3`, builds
/// a four-word record whose height is `3.628f - 0.4f` (or `- 0.7f` under the
/// high jump bits) and passes it to [`d_ac_py_jump_set`]. Finishes with
/// `0x8004CD80` and, when the link is live, [`d_ac_py_init_ride_spin_move`].
///
/// # Original
/// - Ghidra: `FUN_80129330` at `0x80129330` (456 bytes)
/// - Symbol: `dAcPy_c::initializeState_SpinJump()`
/// - Evidence: `work/ghidra/main-gb/export/80129330_FUN_80129330.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight action clears, one sub-controller mode, one stream event and two
/// helper calls.
///
/// # Safety
/// `object + 0x2A64` must hold a live stream controller.
///
/// # Confidence
/// medium - the decision ladder and both heights are literal; the export drops
/// the argument of `0x8013AA40`, so the actor is passed.
pub unsafe fn d_ac_py_initialize_state_spin_jump(object: usize) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27cc(crate::game::layouts::DActor::at(object as usize).facing());
    platform::call2(FUN_80056C70, object as u32, 0x9B);
    platform::call2(FUN_80056C70, object as u32, 0x9C);
    platform::call2(FUN_80056C70, object as u32, 0x9D);
    platform::call2(FUN_80056C70, object as u32, 0x92);
    platform::call2(FUN_80056C70, object as u32, 0xA9);
    platform::call2(FUN_80056C70, object as u32, 0x8F);
    platform::call2(FUN_80056C70, object as u32, 0xA1);
    platform::call2(FUN_80056C70, object as u32, 0x2B);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_252c(0);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_251c(0x1E);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2520(0x2000);
    d_ac_py_set_spin_jump_effect(object, 1);
    let variant = crate::game::layouts::DaPlBase::at(object as usize).unk_14a0();
    if variant < 2 {
        platform::call3(FUN_80057E70, object as u32, 0x10F, 1);
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x2C) == 0 {
        platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
        let base = read_f32(R2_7838_3_628);
        let mut height = crate::game::layouts::DBaseActor::at(object as usize).speed().y();
        if variant == 0 {
            height = base - read_f32(W96_R2_58C4_0_4);
        }
        let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
        if (bits & 0x1800_0000) != 0
            && ((bits & 0x1000_0000) != 0
                || crate::game::layouts::DBaseActor::at(object as usize).pos().y() < crate::game::layouts::DaPlBase::at(object as usize).unk_1144() - read_f32(R2_5914_FOUR))
        {
            height = base - read_f32(R2_58C0_0_7);
        }
        let record = crate::platform::GuestLocal::new( [
            G_803089B0 as u32,
            height.to_bits(),
            0,
            1,
        ]);
        d_ac_py_jump_set(object, record.as_ptr() as usize);
    } else {
        let stream = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            stream,
            0x5C,
            read_f32(W96_DATA_80371120) as f64,
            read_f32(R2_5928_ZERO) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x47,
        );
    }
    platform::call2(W96_FUN_8004CD80, object as u32, 1);
    if wm_find_actor_state_one(object) != 0 {
        d_ac_py_init_ride_spin_move(object);
    }
}

/// Advances the thrown-object pose and its countdown pair.
///
/// Adds `+0x2520` to the `+0x102` angle, runs [`d_ac_py_set_cc_at_spin`], decrements
/// `+0x252C` and `+0x251C`, and at countdown `0x15`/`0x0F` calls
/// `0x8013C1B0` (toggling `+0x27CC` at `0x0F` and reloading `+0x252C` with
/// `0x14`). The `0x2C` action branch refreshes the four motion helpers and,
/// for action bit `0`, posts stream event `0x48` plus `0x80375CEC`. The other
/// branch resets the `+0xEA4` controller and calls `0x8015F480` with the
/// `+0x2528` height.
///
/// # Original
/// - Ghidra: `FUN_80129500` at `0x80129500` (652 bytes)
/// - Symbol: `dAcPy_c::executeState_SpinJump()`
/// - Evidence: `work/ghidra/main-gb/export/80129500_FUN_80129500.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Countdown stores, four motion-helper calls, two stream events and one
/// `0x8015F480` height update.
///
/// # Safety
/// `object + 0x2A64` must hold a live stream controller and `+0xEA4` a live
/// sub-controller.
///
/// # Confidence
/// medium - the whole ladder is literal; the export drops the argument of
/// `0x8013C1B0`, so the actor is passed.
pub unsafe fn d_ac_py_execute_state_spin_jump(object: usize) {
    crate::game::layouts::DBaseActor::at(object as usize)
        .angle()
        .set_y(
            crate::game::layouts::DBaseActor::at(object as usize)
                .angle()
                .y()
                .wrapping_add(crate::game::layouts::DAcPy::at(object as usize).unk_2520() as i16),
        );
    platform::call1(0x8014_1EE0, object as u32);
    if crate::game::layouts::DAcPy::at(object as usize).unk_252c() != 0 {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_252c(
            crate::game::layouts::DAcPy::at(object as usize)
                .unk_252c()
                .wrapping_sub(1),
        );
    }
    if crate::game::layouts::DAcPy::at(object as usize).unk_251c() != 0 {
        let remaining = crate::game::layouts::DAcPy::at(object as usize)
            .unk_251c()
            .wrapping_sub(1);
        crate::game::layouts::DAcPy::at(object as usize).set_unk_251c(remaining);
        if crate::game::layouts::DAcPy::at(object as usize).unk_252c() == 0 {
            if remaining == 0x15 {
                platform::call1(W96_FUN_8013C1B0, object as u32);
            } else if remaining == 0x0F {
                crate::game::layouts::DAcPy::at(object as usize)
                    .set_unk_27cc(crate::game::layouts::DAcPy::at(object as usize).unk_27cc() ^ 1);
                platform::call1(W96_FUN_8013C1B0, object as u32);
                crate::game::layouts::DAcPy::at(object as usize).set_unk_252c(0x14);
            }
        }
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x2C) == 0 {
        platform::call1(FUN_8004C4F0, object as u32);
        let _ = vcall60_0(object, 0x44C);
        platform::call1(FUN_8004B730, object as u32);
        platform::call1(FUN_8004C310, object as u32);
        platform::call2(FUN_80056C70, object as u32, 10);
        let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
        if (bits & 2) != 0 {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_251c(0);
        }
        if (bits & 1) != 0 {
            platform::call2(W96_FUN_8004CE00, object as u32, 1);
            let stream = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
            vcall_f64_f64_f64_u32(
                stream,
                0x5C,
                read_f32(W96_DATA_8037112C) as f64,
                read_f32(R2_5928_ZERO) as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x48,
            );
            vcall60_2(object, 0x294, W96_DATA_80375CEC as u32, 0);
        }
    } else {
        platform::call2(
            FUN_8005E3B0,
            (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
            5,
        );
        if platform::call1(
            FUN_8005E780,
            (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        ) != 0
            && (crate::game::layouts::DAcPy::at(object as usize).unk_251c() as i32) < 10
        {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_251c(0x1E);
            crate::game::layouts::DAcPy::at(object as usize).set_unk_2520(0x2000);
        }
        let zero = platform::read_u32(R2_5928_ZERO);
        crate::game::layouts::DBaseActor::at(object as usize)
            .speed()
            .set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(object as usize)
            .set_forward_speed(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(object as usize).set_gravity(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(zero));
        call_f64_f64_u32(
            FUN_8015F470,
            crate::game::layouts::DAcPy::at(object as usize).unk_2528() as f64,
            read_f32(R2_58FC_ONE) as f64,
            (object + 0xAC) as u32,
        );
        if platform::call1(W96_FUN_80057AD0, object as u32) == 0 {
            let mode = platform::call2(
                FUN_8005E7A0,
                (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
                0,
            );
            if mode == 0
                || (platform::call1(
                    W96_FUN_8005E560,
                    (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
                ) == 0
                    && platform::call1(
                        W96_FUN_8005E550,
                        (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
                    ) == 0)
            {
                if crate::game::layouts::DAcPy::at(object as usize).unk_251c() == 0 {
                    let stream = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
                    vcall_f64_f64_f64_u32(
                        stream,
                        0x5C,
                        read_f32(W96_DATA_8037112C) as f64,
                        read_f32(W96_DATA_80371130) as f64,
                        read_f32(R2_5928_ZERO) as f64,
                        0x48,
                    );
                    vcall60_2(object, 0x294, W96_DATA_80375CEC as u32, 0);
                }
            } else {
                vcall60_2(object, 0x294, G_80375C2C as u32, 1);
            }
        }
    }
}

/// Resets the thrown-object state and seeds the height.
///
/// Clears actions `0x7F` and `0x7A`, copies `+0x14A0` into `+0x14A4` and
/// either passes a `3.628f` record to [`d_ac_py_jump_set`] or loads `+0x14A8` with
/// `10`. Then stores `0.5f` at `+0x10C`, sets the `+0xEA4` mode to `3` and
/// raises event `0x43C` when the `+0xE0` query succeeds.
///
/// # Original
/// - Ghidra: `FUN_8012A800` at `0x8012A800` (200 bytes)
/// - Symbol: `dAcPy_c::initializeState_BlockJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a800_FUN_8012a800.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two action clears, one record call, one mode write and one event.
///
/// # Safety
/// `object` must be live and `+0xE0` must hold a valid vtable when set.
///
/// # Confidence
/// high - every call, record and store is literal.
pub unsafe fn d_ac_py_initialize_state_block_jump(object: usize) {
    platform::call2(FUN_80056C70, object as u32, 0x7F);
    platform::call2(FUN_80056C70, object as u32, 0x7A);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(crate::game::layouts::DaPlBase::at(object as usize).unk_14a0());
    if crate::game::layouts::DaPlBase::at(object as usize).unk_14a0() == 0 {
        let record = crate::platform::GuestLocal::new( [
            G_803089B0 as u32,
            platform::read_u32(R2_7838_3_628),
            0,
            1,
        ]);
        d_ac_py_jump_set(object, record.as_ptr() as usize);
    } else {
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a8(10);
    }
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(f32::from_bits(platform::read_u32(R2_591C_HALF)));
    platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
    if vcall60_0(object, 0xE0) != 0 {
        platform::call3(FUN_80057E70, object as u32, 0x43C, 0);
    }
}

/// Clears the throw action set and resets the pose fields.
///
/// Clears actions `0x30`, `0x9F`, `0xA2`, `0x3C`, `0x88`, `0x3E` and `0xC3`,
/// stores `0.0f` at `+0x2A70`, clears the `+0x100` halfword and loads `10`
/// into `+0x2070`.
///
/// # Original
/// - Ghidra: `FUN_8012B3B0` at `0x8012B3B0` (144 bytes)
/// - Symbol: `dAcPy_c::finalizeState_PenguinSlide()`
/// - Evidence: `work/ghidra/main-gb/export/8012b3b0_FUN_8012b3b0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven action clears plus three field stores.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - every action id and store is literal.
pub unsafe fn d_ac_py_finalize_state_penguin_slide(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0x30);
    platform::call2(FUN_80056CB0, object as u32, 0x9F);
    platform::call2(FUN_80056CB0, object as u32, 0xA2);
    platform::call2(FUN_80056CB0, object as u32, 0x3C);
    platform::call2(FUN_80056CB0, object as u32, 0x88);
    platform::call2(FUN_80056CB0, object as u32, 0x3E);
    platform::call2(FUN_80056CB0, object as u32, 0xC3);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2a70(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_x((0) as i16);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2070(10);
}

/// Refreshes the per-frame movement anchors and the two action gates.
///
/// Runs `0x800477B0`, copies the `+0x3C4` record word into `+0x114`, calls the
/// `0x44C` slot, `0x8004B730`/`0x8004BA50`, then mirrors the `0xC2` action
/// from the `0x20000` bit and the `0x8F` action from the `0x18000000` bits.
/// When the `0x374` query fails it dispatches `+0x14A4` state `0`/`1` to the
/// `0x384`/`0x38C` slots and releases the `+0x17C` bit `0x40` through stream
/// slot `0x68`.
///
/// # Original
/// - Ghidra: `FUN_8012CCD0` at `0x8012CCD0` (356 bytes)
/// - Symbol: `dAcPy_c::executeState_Walk()`
/// - Evidence: `work/ghidra/main-gb/export/8012ccd0_FUN_8012ccd0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five helper calls, two action writes, two state dispatches and one stream
/// call.
///
/// # Safety
/// `object + 0x2A64` must hold a live stream controller.
///
/// # Confidence
/// medium - the ladder is literal; the export drops the argument of
/// `0x800477B0`, whose only parameter is the actor it forwards to `0x80056CF0`.
pub unsafe fn d_ac_py_execute_state_walk(object: usize) {
    platform::call1(W96_FUN_800477B0, object as u32);
    let record = vcall60_0(object, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(DAcPyCRecord::at(record).unk_0());
    let _ = vcall60_0(object, 0x44C);
    platform::call1(FUN_8004B730, object as u32);
    platform::call1(FUN_8004BA50, object as u32);
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (bits & 1) != 0 {
        if (bits & 0x20000) == 0 {
            platform::call2(FUN_80056CB0, object as u32, 0xC2);
        } else {
            platform::call2(FUN_80056C70, object as u32, 0xC2);
        }
    }
    platform::call2(FUN_80056CB0, object as u32, 0x8F);
    if (bits & 0x1800_0000) != 0 {
        platform::call2(FUN_80056C70, object as u32, 0x8F);
    }
    if vcall60_0(object, 0x374) == 0 {
        match crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() {
            0 => {
                let _ = vcall60_0(object, 0x384);
            }
            1 => {
                let _ = vcall60_0(object, 0x38C);
            }
            _ => {}
        }
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        if (DPyMdlBase::at(model).unk_160() & 0x1000) == 0
            && (DPyMdlBase::at(model).unk_17c() & 0x40) != 0
        {
            DPyMdlBase::at(model).set_unk_17c(DPyMdlBase::at(model).unk_17c() & !0x40);
            let _ = vcall_f64(model, 0x68, read_f32(R2_5928_ZERO) as f64);
        }
    }
}

/// Posts the `0x20000`-bit effect onto the facing render group.
///
/// # Original
/// - Ghidra: `FUN_8012CF30` at `0x8012CF30` (64 bytes)
/// - Symbol: `dAcPy_c::setRunOnWaterEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012cf30_FUN_8012cf30.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One seven-argument `0x8008FBA0` call.
///
/// # Safety
/// `object + 0x6F8` and `+0xAC` must be readable; the `r13 - 0x6310` table
/// must have an entry for the `+0x348` byte.
///
/// # Confidence
/// high - the guard, the table index and all seven arguments are literal.
pub unsafe fn d_ac_py_set_run_on_water_effect(object: usize) {
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x20000) == 0 {
        return;
    }
    let facing = crate::game::layouts::DActor::at(object as usize).facing() as usize;
    let group = platform::read_u32(W96_SDA_6310 + facing * 4);
    platform::call7(
        FUN_8008FBA0,
        (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
        (object + crate::game::layouts::DaPlBase::OFFSET_UNK_6F8) as u32,
        group,
        0,
        (object + 0xAC) as u32,
        0,
        0,
    );
}

/// Chooses the movement direction and refreshes the `+0x11C` word.
///
/// Derives a direction from the sign of `+0x10C` (or the `+0x348` byte when
/// the value is zero), fills four candidate records with `0x8004C0D0`, and
/// selects one into `+0x11C`: the first candidate when `0x8004B1A0` fails,
/// otherwise the second/third depending on `0x80070820`; state `2` uses the
/// fourth. Action `0x89` multiplies the selected word by `3.0f`.
///
/// # Original
/// - Ghidra: `FUN_8012D110` at `0x8012D110` (240 bytes)
/// - Symbol: `dAcPy_c::turnPowerSet()`
/// - Evidence: `work/ghidra/main-gb/export/8012d110_FUN_8012d110.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a four-word stack record and writes `+0x11C`.
///
/// # Safety
/// `object` must be live and `0x8004C0D0` must accept the actor plus the
/// four-word output buffer.
///
/// # Confidence
/// high - the sign ladder, the four candidates and the multiplier are literal.
pub unsafe fn d_ac_py_turn_power_set(object: usize) {
    let direction = if crate::game::layouts::DBaseActor::at(object as usize).forward_speed() < read_f32(R2_5928_ZERO) {
        1u8
    } else if crate::game::layouts::DBaseActor::at(object as usize).forward_speed() > read_f32(R2_5928_ZERO) {
        0
    } else {
        crate::game::layouts::DActor::at(object as usize).facing()
    };
    let mut values = crate::platform::GuestLocal::new( [0u32; 4]);
    platform::call2(
        W96_FUN_8004C0D0,
        object as u32,
        values.as_mut_ptr() as u32,
    );
    let state = crate::game::layouts::DaPlBase::at(object as usize).unk_14a4();
    if state < 2 {
        if platform::call1(W96_FUN_8004B1A0, object as u32) == 0 {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(values[0]));
        } else if platform::call2(
            W96_FUN_80070820,
            (object + 0x1EC) as u32,
            direction as u32,
        ) == 1
        {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(values[1]));
        } else {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(values[2]));
        }
        if platform::call2(FUN_80056CF0, object as u32, 0x89) != 0 {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W96_R2_7810_THREE) * crate::game::layouts::DBaseActor::at(object as usize).accel());
        }
    } else if state == 2 {
        crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(values[3]));
    }
}

/// Smoke while moving crouched: starts the brake smoke at a joint and the sliding
/// sound.
///
/// When `+0x10C` is non-zero and the `0x4000` bit is clear, samples the
/// `+0x2A64` controller into a five-word stack record and passes it to
/// `0x8004CFD0`; then calls [`d_ac_py_set_slip_se`].
///
/// # Original
/// - Ghidra: `FUN_8012D5B0` at `0x8012D5B0` (104 bytes)
/// - Symbol: `dAcPy_c::setCrouchSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012d5b0_FUN_8012d5b0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two calls plus [`d_ac_py_set_slip_se`].
///
/// # Safety
/// `object + 0x2A64` must hold a live controller.
///
/// # Confidence
/// medium - the guard and calls are literal; `0x800D5790` needs the third
/// selector argument that its own export drops, and the call site shows `1`.
pub unsafe fn d_ac_py_set_crouch_smoke_effect(object: usize) {
    if crate::game::layouts::DBaseActor::at(object as usize).forward_speed() == read_f32(R2_5928_ZERO) {
        return;
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4000) == 0 {
        let mut buffer = crate::platform::GuestLocal::new( [0u8; 20]);
        platform::call3(
            FUN_800D5790,
            crate::game::layouts::DAcPy::at(object as usize).model(),
            buffer.as_mut_ptr() as u32,
            1,
        );
        platform::call2(
            FUN_8004CFD0,
            object as u32,
            buffer.as_mut_ptr() as u32,
        );
    }
    platform::call1(FUN_8012AB00, object as u32);
}

/// Clears the target cache.
///
/// # Original
/// - Ghidra: `FUN_8012E120` at `0x8012E120` (20 bytes)
/// - Symbol: `dAcPy_c::clearSpinLiftUpReserve()`
/// - Evidence: `work/ghidra/main-gb/export/8012e120_FUN_8012e120.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x27D4` and the `256.0f` bit pattern to `+0x27D8`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - both stores and the shared constant are literal.
pub unsafe fn d_ac_py_clear_spin_lift_up_reserve(object: usize) {
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27d4(0);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27d8(f32::from_bits(platform::read_u32(W96_R2_5858_256)));
}

/// Acquires the nearest lock-on target and starts the hold action.
///
/// Short-circuits through six action queries, resolves the candidate at
/// `+0x27D4` through `0x80162D00`, and when the candidate's `0x74` slot
/// accepts it stores the link word at `+0x2A78`, sets the `4` bit, optionally
/// copies the `0x80056E30` handle into the model's `+0x24`, posts
/// `0x803760F0` and render event `7`, and calls the candidate's `0x78` slot
/// with the actor. Always clears the target cache afterwards.
///
/// # Original
/// - Ghidra: `FUN_8012E1F0` at `0x8012E1F0` (364 bytes)
/// - Symbol: `dAcPy_c::setSpinLiftUpReserve()`
/// - Evidence: `work/ghidra/main-gb/export/8012e1f0_FUN_8012e1f0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six action queries, one link store, one event and two candidate callbacks.
///
/// # Safety
/// `object + 0x2A64` must hold a live model/stream controller; a non-zero
/// candidate must have a readable `+0x60` vtable.
///
/// # Confidence
/// medium - the guard chain and stores are literal; the candidate's callbacks
/// are reconstructed with the record as receiver, and `0x8012E120` is called
/// by name.
pub unsafe fn d_ac_py_set_spin_lift_up_reserve(object: usize) {
    if platform::call2(FUN_80056CF0, object as u32, 0x7A) == 0
        && platform::call1(FUN_8004DD00, object as u32) == 0
        && vcall60_0(object, 0x3C8) == 0
        && platform::call2(FUN_80056CF0, object as u32, 4) == 0
        && platform::call2(FUN_80056CF0, object as u32, 6) == 0
        && platform::call2(FUN_80056CF0, object as u32, 8) == 0
    {
        let candidate =
            platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(object as usize).unk_27d4()) as usize;
        if candidate != 0 && wm_actor_vcall0(candidate, 0x74) != 0 {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_2a78(FBase::at(candidate as usize).id());
            crate::game::layouts::DAcPy::at(object as usize).set_unk_27e0(0);
            let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
            DPyMdlBase::at(model).set_unk_17c(DPyMdlBase::at(model).unk_17c() | 4);
            if DActor::at(candidate as usize).kind() == 1 {
                DPyMdlBase::at(model).set_unk_24(platform::call1(FUN_80056E30, candidate as u32));
            }
            vcall60_2(object, 0x294, W96_DATA_803760F0 as u32, 0);
            let sound = platform::read_u32(W96_SDA_5678);
            platform::call5(
                FUN_800D8BB0,
                sound,
                (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
                7,
                0,
                0,
            );
            let _ = wm_actor_vcall1(candidate, 0x78, object as u32);
        }
        d_ac_py_clear_spin_lift_up_reserve(object);
    }
}

/// Releases the grab link when the record matches.
///
/// Resolves `+0x2A78` through `0x80162D00`; when the result is the supplied
/// record (or the record is `0`), clears the controller's `2`/`4` bits, calls
/// its `0x68` slot with `0.0f`, zeroes `+0x24` and clears `+0x2A78`.
///
/// # Original
/// - Ghidra: `FUN_8012E510` at `0x8012E510` (144 bytes)
/// - Symbol: `dAcPy_c::cancelCarry(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8012e510_FUN_8012e510.c`
///
/// # Arguments
/// * `object` - player.
/// * `target` - Record returned by the previous lookup, or `0` for "any".
///
/// # Returns
/// `1` when the link was released, `0` when the record did not match.
///
/// # Side effects
/// One stream call and two field stores.
///
/// # Safety
/// `object + 0x2A64` must hold a live stream controller.
///
/// # Confidence
/// high - the compare, the mask and the stream call are literal.
pub unsafe fn d_ac_py_cancel_carry(object: usize, target: u32) -> u32 {
    let other = platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(object as usize).unk_2a78());
    if other != target && target != 0 {
        return 0;
    }
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    DPyMdlBase::at(model).set_unk_17c(DPyMdlBase::at(model).unk_17c() & 0xFFFF_FFF9);
    let _ = vcall_f64(model, 0x68, read_f32(R2_5928_ZERO) as f64);
    DPyMdlBase::at(model).set_unk_24(0);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2a78(0);
    1
}

/// Copies the facing byte and starts the turn event.
///
/// Copies `+0xB0` to `+0x1120`, copies the source actor's `+0x348` facing
/// byte into the actor, reads the matching `0x8042B840` scale into `+0x10C`,
/// advances `+0xAC` by `5.0f * scale`, posts `0x80375CAC` and raises action
/// `0x4D`.
///
/// # Original
/// - Ghidra: `FUN_8012E650` at `0x8012E650` (136 bytes)
/// - Symbol: `dAcPy_c::setCarryOffFall(const dAcPy_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8012e650_FUN_8012e650.c`
///
/// # Arguments
/// * `object` - player.
/// * `source` - Actor whose facing byte is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four field stores, one event and one action.
///
/// # Safety
/// `source + 0x348` must be readable and the facing byte must index the
/// `0x8042B840` table.
///
/// # Confidence
/// high - the table index, the multiply and the event are literal.
pub unsafe fn d_ac_py_set_carry_off_fall(object: usize, source: usize) {
    let gain = read_f32(R2_5868_FIVE);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_1120(crate::game::layouts::DBaseActor::at(object as usize).pos().y().to_bits());
    let facing = DActor::at(source).facing();
    crate::game::layouts::DActor::at(object as usize).set_facing(facing);
    let scale = read_f32(W96_DATA_8042B840 + facing as usize * 4);
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(scale);
    crate::game::layouts::DBaseActor::at(object as usize).pos().set_x(crate::game::layouts::DBaseActor::at(object as usize).pos().x() + gain * scale);
    vcall60_2(object, 0x294, G_80375CAC as u32, 0);
    platform::call2(FUN_80056C70, object as u32, 0x4D);
}

/// Starts the grab reaction and selects one of three stream events.
///
/// Puts the `0x434` slot into mode `0x13`; when the `0x4000` bit is clear it
/// looks up the `+0x2A78` link and posts event `0x6F` for the `+0x38C == 1`
/// class or `0x1B` otherwise; with the bit set it posts event `0x25` with the
/// `0x80370F88`/`0x80370F8C` float pair. Finishes by refreshing `+0x102` and
/// raising action `0x18`.
///
/// # Original
/// - Ghidra: `FUN_8012E820` at `0x8012E820` (276 bytes)
/// - Symbol: `dAcPy_c::initializeThrowCommonBase()`
/// - Evidence: `work/ghidra/main-gb/export/8012e820_FUN_8012e820.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state slot, one stream event, one angle refresh and one action.
///
/// # Safety
/// `object + 0x2A64` must hold a live stream controller; the link lookup must
/// return a readable record in the `0x4000`-clear branch.
///
/// # Confidence
/// high - all three event paths and the tail actions are literal.
pub unsafe fn d_ac_py_initialize_throw_common_base(object: usize) {
    vcall60_2(object, 0x434, 0x13, 0);
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    if (bits & 0x4000) == 0 {
        let target =
            platform::call1(FUN_80162D00, crate::game::layouts::DAcPy::at(object as usize).unk_2a78()) as usize;
        if DActor::at(target as usize).kind() == 1 {
            vcall_f64_f64_f64_u32(
                model,
                0x5C,
                read_f32(W96_DATA_80371300) as f64,
                read_f32(R2_5928_ZERO) as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x6F,
            );
        } else {
            vcall_f64_f64_f64_u32(
                model,
                0x5C,
                read_f32(W96_DATA_80370F10) as f64,
                read_f32(R2_5928_ZERO) as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x1B,
            );
        }
    } else {
        vcall_f64_f64_f64_u32(
            model,
            0x5C,
            read_f32(W96_DATA_80370F88) as f64,
            read_f32(W96_DATA_80370F8C) as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x25,
        );
    }
    let angle = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((angle as u16) as i16);
    platform::call2(FUN_80056C70, object as u32, 0x18);
}

/// Drives the three-state grab machine.
///
/// Mirrors action `0x8F` from the action bit and then advances `+0x14A4`:
/// state `0` either waits for the `0x25` model event at `20.0f` (entering
/// state `2`) or, for the normal model, runs the sound/pose re-entry pair and
/// waits at `5.0f` before entering state `1`; state `1` selects the
/// `0x80375CAC`/`0x80375C2C` events from the lock distance `20.0f`; state `2`
/// posts `0x80375E6C` once the model reports completion.
///
/// # Original
/// - Ghidra: `FUN_8012EE20` at `0x8012EE20` (532 bytes)
/// - Symbol: `dAcPy_c::executeThrowCommon()`
/// - Evidence: `work/ghidra/main-gb/export/8012ee20_FUN_8012ee20.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two events and the `+0x14A4` state writes.
///
/// # Safety
/// `object + 0x2A64` must hold a live model/stream controller.
///
/// # Confidence
/// medium - the state ladder is literal; `0x80168080` is a jump-table helper
/// whose float result is inferred from the call site's `(double)` cast.
pub unsafe fn d_ac_py_execute_throw_common(object: usize) {
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (bits & 1) == 0 {
        platform::call2(FUN_80056C70, object as u32, 0x8F);
    } else {
        platform::call2(FUN_80056CB0, object as u32, 0x8F);
    }
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let state = crate::game::layouts::DaPlBase::at(object as usize).unk_14a4();
    if state == 0 {
        if DPyMdlBase::at(model).unk_154() == 0x25 {
            if call_f64_u32(
                FUN_801690E0,
                // observed 0x8012EE84: `lfs f1,0xffffa7b8(r2)` = 0x8042D838 = 12.0.
                read_f32(0x8042_D838) as f64,
                (model + 0x28) as u32,
            ) != 0
            {
                crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(2);
                platform::call1(W96_FUN_8012EA10, object as u32);
            }
        } else {
            if (bits & 1) != 0
                && platform::call1(FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
            {
                wm_set_sound_by_mode(object, 1);
                platform::call1(FUN_801275B0, object as u32);
                d_ac_py_set_jump_common_base(object);
            }
            if call_f64_u32(
                FUN_801690E0,
                read_f32(R2_5868_FIVE) as f64,
                (model + 0x28) as u32,
            ) != 0
            {
                crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(1);
                platform::call1(W96_FUN_8012EA10, object as u32);
                platform::call2(FUN_80056C70, object as u32, 0x92);
            }
        }
    } else if state == 1 {
        if (bits & 1) == 0 || platform::call1(W96_FUN_80057AD0, object as u32) == 0 {
            let distance =
                call_u32_f32(FUN_80168080, (model + 0x28) as u32) as f64;
            if read_f32(W96_R2_5844_TWENTY) as f64 <= distance {
                if (bits & 1) == 0 {
                    vcall60_2(object, 0x294, G_80375CAC as u32, 0);
                } else if crate::game::layouts::DBaseActor::at(object as usize).forward_speed() != read_f32(R2_5928_ZERO) {
                    vcall60_2(object, 0x294, G_80375C2C as u32, 1);
                    return;
                }
            }
            if platform::call1(FUN_80169020, (model + 0x28) as u32) != 0 {
                vcall60_2(object, 0x294, G_80375C2C as u32, 1);
            }
        }
    } else if state == 2
        && platform::call1(FUN_80169020, (model + 0x28) as u32) != 0
    {
        vcall60_2(object, 0x294, G_80375E6C as u32, 0);
    }
}

/// Refreshes the two motion anchors and then the grab machine.
///
/// When action bit `0` is clear and the `+0xEA4` query succeeds, copies
/// `0x802F5728`/`0x802F5720` into `+0x114`/`+0x118`; otherwise uses the
/// `+0x3C4` record word and `-4.0f`. Copies the `0x80057650` result's `+0x20`
/// word into `+0x11C`, clears `+0x110` and calls [`d_ac_py_execute_throw_common`].
///
/// # Original
/// - Ghidra: `FUN_8012F0F0` at `0x8012F0F0` (164 bytes)
/// - Symbol: `dAcPy_c::executeState_PropelThrow()`
/// - Evidence: `work/ghidra/main-gb/export/8012f0f0_FUN_8012f0f0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three field stores and one state-machine call.
///
/// # Safety
/// `object` must be live; `0x80057650` must return a readable record.
///
/// # Confidence
/// high - both branches and the three stores are literal.
pub unsafe fn d_ac_py_execute_state_propel_throw(object: usize) {
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (bits & 1) == 0
        && platform::call1(FUN_8005E740, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
    {
        crate::game::layouts::DBaseActor::at(object as usize).set_gravity(f32::from_bits(platform::read_u32(G_802F5728)));
        crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(G_802F5720)));
    } else {
        let record = vcall60_0(object, 0x3C4) as usize;
        crate::game::layouts::DBaseActor::at(object as usize).set_gravity(DAcPyCRecord::at(record).unk_0());
        crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    }
    let holder = platform::call1(FUN_80057650, object as u32) as usize;
    crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(DAcPyCHolder::at(holder).unk_20()));
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    d_ac_py_execute_throw_common(object);
}

/// Switches into the throw sub-state and seeds the pose timer.
///
/// Clears action `0x8A`, raises `0x97`/`0x46`, zeroes `+0x27DC`, calls
/// [`wm_find_actor_state_one`], passes its result to the `0x3E0` slot and puts
/// the `0x434` slot into mode `0x12` or `0x14`. Raises event `0x14B`, posts
/// stream event `0x6C`, clears `+0x10C`, stores `0.3f` at `+0xEC`, seeds the
/// `+0x2520` angle step and clears `+0x27E4`.
///
/// # Original
/// - Ghidra: `FUN_8012F340` at `0x8012F340` (284 bytes)
/// - Symbol: `dAcPy_c::initializeState_LiftUp()`
/// - Evidence: `work/ghidra/main-gb/export/8012f340_FUN_8012f340.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two state slots, one event, one stream event and five field stores.
///
/// # Safety
/// `object + 0x2A64` must hold a live stream controller.
///
/// # Confidence
/// high - every branch, event id and store is literal.
pub unsafe fn d_ac_py_initialize_state_lift_up(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0x8A);
    platform::call2(FUN_80056C70, object as u32, 0x97);
    platform::call2(FUN_80056C70, object as u32, 0x46);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27dc(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    let link = wm_find_actor_state_one(object) as u32;
    let _ = vcall60_1(object, 0x3E0, link);
    if link == 0 {
        vcall60_2(object, 0x434, 0x12, 0);
    } else {
        vcall60_2(object, 0x434, 0x14, 0);
    }
    platform::call3(FUN_80057E70, object as u32, 0x14B, 0);
    let stream = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        stream,
        0x5C,
        read_f32(W96_DATA_803712DC) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x6C,
    );
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(platform::read_u32(W96_R2_5840_0_3)));
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2520(10000);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27e4(0);
}

/// Clears two actions, starts the timer and refreshes the angle.
///
/// # Original
/// - Ghidra: `FUN_8012F460` at `0x8012F460` (96 bytes)
/// - Symbol: `dAcPy_c::finalizeState_LiftUp()`
/// - Evidence: `work/ghidra/main-gb/export/8012f460_FUN_8012f460.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two action clears, one `1.0f` store and one virtual call with the facing
/// byte.
///
/// # Safety
/// `object + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - both calls, the constant and the slot are literal.
pub unsafe fn d_ac_py_finalize_state_lift_up(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0x97);
    platform::call2(FUN_80056CB0, object as u32, 0x46);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27dc(f32::from_bits(platform::read_u32(R2_58FC_ONE)));
    let angle = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((angle as u16) as i16);
}

/// Advances the `0x27E4` timer and the coil pose.
///
/// Increments `+0x27E4`, writes `count / 30.0f` clamped to `1.0f` into
/// `+0x27DC`, and calls `0x8015F340` on the `+0x2520` angle step. When that
/// step is zero it dispatches the `0x448` slot, otherwise it adds the step to
/// `+0x102`. After [`d_ac_py_set_cc_at_spin`] and `0x8004C480`, it runs `0x8004C450` and
/// either clears `+0x110` (before frame `0x13`) or resolves the
/// `+0x1094`/`+0x10B4` transform pair through [`hash_9_f038_c8_a_aeac8976`] and
/// `0x801430E0` and raises action `0x48`.
///
/// # Original
/// - Ghidra: `FUN_8012F4C0` at `0x8012F4C0` (524 bytes)
/// - Symbol: `dAcPy_c::executeState_LiftUp()`
/// - Evidence: `work/ghidra/main-gb/export/8012f4c0_FUN_8012f4c0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8015F340` call, one `0x80141EE0` call, three motion helpers, one
/// transform pair call and one action.
///
/// # Safety
/// `object + 0x60` and `+0xEA4` must be live; the `0x8005E7A0` output buffer
/// must have room for one word.
///
/// # Confidence
/// medium - the ladder is literal; `0x801430E0` is called by raw address and
/// the stack record is modelled as two separate four-word blocks.
pub unsafe fn d_ac_py_execute_state_lift_up(object: usize) {
    let count = crate::game::layouts::DAcPy::at(object as usize)
        .unk_27e4()
        .wrapping_add(1);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27e4(count);
    let mut step =
        ((unsigned_to_double(count) - read_f64(R2_58E0_BIAS)) as f32) / read_f32(R2_583C_THIRTY);
    if read_f32(R2_58FC_ONE) < step {
        step = read_f32(R2_58FC_ONE);
    }
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27dc(step);
    platform::call3(FUN_8015F340, (object + 0x2520) as u32, 0, 0xFA);
    if (crate::game::layouts::DAcPy::at(object as usize).unk_2520() as i16) == 0 {
        let _ = vcall60_0(object, 0x448);
    } else {
        crate::game::layouts::DBaseActor::at(object as usize)
            .angle()
            .set_y(
                crate::game::layouts::DBaseActor::at(object as usize)
                    .angle()
                    .y()
                    .wrapping_add(
                        crate::game::layouts::DAcPy::at(object as usize).unk_2520() as i16
                    ),
            );
    }
    platform::call1(0x8014_1EE0, object as u32);
    platform::call1(FUN_8004C480, object as u32);
    let _ = vcall60_0(object, 0x44C);
    if (crate::game::layouts::DAcPy::at(object as usize).unk_27e4() as i32) < 0x13 {
        crate::game::layouts::DBaseActor::at(object as usize)
            .set_forward_speed_target(f32::from_bits(platform::read_u32(R2_5928_ZERO)));
        platform::call1(FUN_8004C450, object as u32);
    } else {
        platform::call1(FUN_8004B9A0, object as u32);
        platform::call1(FUN_8004C450, object as u32);
        if platform::call1(0x8012_E760, object as u32) != 0 {
            let mut slot = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 1]);
            if platform::call2(
                FUN_8005E7A0,
                (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
                slot.as_mut_ptr() as u32,
            ) == 0
            {
                return;
            }
            crate::game::layouts::DActor::at(object as usize).set_facing(slot[0] as u8);
            let angle = vcall60_1(object, 0x444, slot[0] & 0xFF);
            crate::game::layouts::DBaseActor::at(object as usize)
                .angle()
                .set_y((angle as u16) as i16);
            return;
        }
        if platform::call1(W96_FUN_80057AD0, object as u32) != 0 {
            let mut first = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 4]);
            first[0] = crate::game::layouts::DaPlBase::at(object as usize).unk_10b4();
            first[1] = crate::game::layouts::DaPlBase::at(object as usize).unk_10b8();
            first[2] = crate::game::layouts::DaPlBase::at(object as usize).unk_10bc();
            first[3] = crate::game::layouts::DaPlBase::at(object as usize).unk_10c0() as u32;
            let mut second = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 4]);
            second[0] = crate::game::layouts::DaPlBase::at(object as usize).unk_1094();
            second[1] = crate::game::layouts::DaPlBase::at(object as usize).unk_1098();
            second[2] = crate::game::layouts::DaPlBase::at(object as usize).unk_109c();
            second[3] = crate::game::layouts::DaPlBase::at(object as usize).unk_10a0();
            platform::call4(
                0x8014_2F20,
                object as u32,
                first.as_mut_ptr() as u32,
                second.as_mut_ptr() as u32,
                1,
            );
            if platform::call3(
                W96_FUN_801430E0,
                object as u32,
                first.as_mut_ptr() as u32,
                second.as_mut_ptr() as u32,
            ) == 0
            {
                return;
            }
            platform::call2(FUN_80056C70, object as u32, 0x48);
            return;
        }
    }
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    if platform::call1(FUN_80169020, (model + 0x28) as u32) != 0 {
        vcall60_2(object, 0x294, G_80375C2C as u32, 1);
    }
}

/// Advances the coil height while the actor is nearly still.
///
/// Stores the float argument in a one-word buffer; when `|+0x10C|` is below
/// `2.0f` it calls `0x8012F6D0` with the `+0x2068` height scale, raises action
/// `0x41` when the scaled delta crosses zero and adds the delta to `+0x10C`.
///
/// # Original
/// - Ghidra: `FUN_8012F8E0` at `0x8012F8E0` (132 bytes)
/// - Symbol: `dAcPy_c::setUzuSpeedF(float)`
/// - Evidence: `work/ghidra/main-gb/export/8012f8e0_FUN_8012f8e0.c`
///
/// # Arguments
/// * `object` - player.
/// * `value` - Initial delta stored in the working buffer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8012F6D0` call, one possible action and one field update.
///
/// # Safety
/// `object + 0x2068` must be readable and `0x8012F6D0` must accept
/// `(f64, actor, float*)`.
///
/// # Confidence
/// medium - the guard and stores are literal; `0x8012F6D0` is called by raw
/// address because its export carries a GQR reconstruction.
pub unsafe fn d_ac_py_set_uzu_speed_f(object: usize, value: f32) {
    let mut delta = crate::platform::GuestLocal::new( [value]);
    if crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() < read_f32(R2_5918_TWO) {
        crate::game::stage::call_f64_f64_u32_u32(
            W96_FUN_8012F6D0,
            crate::game::layouts::DAcPy::at(object as usize).unk_2068() as f64,
            crate::game::layouts::DBaseActor::at(object as usize).forward_speed() as f64,
            object as u32,
            delta.as_mut_ptr() as u32,
        );
        if delta[0] * crate::game::layouts::DAcPy::at(object as usize).unk_2068() < read_f32(R2_5928_ZERO) {
            platform::call2(FUN_80056C70, object as u32, 0x41);
        }
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(crate::game::layouts::DBaseActor::at(object as usize).forward_speed() + delta[0]);
    }
}

/// Clamps the ride's lean magnitude and converts it into a signed 16-bit angle.
///
/// Reads `+0x2068` (a lean/speed magnitude), raises it to `0.1` when its
/// absolute value is smaller, pokes both sub-controller predicates, and passes
/// the magnitude plus `+0x206C` to `0x801611C0`. The returned short is
/// mirrored around `0x4000` (`0x4000 - value`), so a straight-ahead result of
/// `0x4000` becomes `0`.
///
/// # Original
/// - Ghidra: `FUN_80130CE0` at `0x80130CE0` (184 bytes)
/// - Symbol: `dAcPy_c::getPenguinSwinAngleX()`
/// - Evidence: `work/ghidra/main-gb/export/80130ce0_FUN_80130ce0.c`
///
/// # Arguments
/// * `this` - actor whose `+0xEA4` sub-controller and `+0x2068`/`+0x206C`
///   floats are read.
///
/// # Returns
/// The mirrored signed angle widened to `i32`.
///
/// # Side effects
/// Two sub-controller calls; no memory writes.
///
/// # Safety
/// `this + 0xEA4` must be the live sub-controller and `this + 0x206C` readable.
///
/// # Confidence
/// medium - the clamp, both calls and the mirroring are literal; the export
/// also prints the paired-single `GQR0` save/restore pair, which is decompiler
/// noise around scalar code and is not reproduced.
pub unsafe fn d_ac_py_get_penguin_swin_angle_x(this: usize) -> i32 {
    // observed: `ABS(+0x2068)` clamped up to 0.1.
    let mut magnitude = crate::game::layouts::DAcPy::at(this as usize).unk_2068().abs();
    let floor = read_f32(W98_R2_5920_TENTH);
    if magnitude < floor {
        magnitude = floor;
    }
    platform::call1(W98_FUN_8005E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32);
    platform::call1(W98_FUN_8005E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32);
    let angle = w98_call_f64_f64_i16(
        W98_FUN_801611C0,
        magnitude as f64,
        crate::game::layouts::DAcPy::at(this as usize).unk_206c() as f64,
    );
    // observed: `return (int)(short)-(angle + -0x4000)`.
    (0x4000i32 - angle as i32) as i16 as i32
}

/// Marks the ride as "mounted" and applies vector entry 160.
///
/// When the `+0xEA4` sub-controller reports that the action is active, the
/// handler writes phase `2` to `+0x2061`, applies the vector entry 160
/// (`0x8037154C`) to the `+0x2A64` ride object through its `+0x5C` slot with
/// id `0xA0`, plays sound `0x120` and sets flag `0x40`.
///
/// # Original
/// - Ghidra: `FUN_801313D0` at `0x801313D0` (148 bytes)
/// - Symbol: `dAcPy_c::setPenguinPaddleSwim()`
/// - Evidence: `work/ghidra/main-gb/export/801313d0_FUN_801313d0.c`
///
/// # Arguments
/// * `this` - actor whose `+0xEA4` sub-controller is queried.
///
/// # Returns
/// `true` when the sub-controller reported the action as active.
///
/// # Side effects
/// Writes `+0x2061`, calls the ride object's `+0x5C` slot, one sound and one
/// flag write.
///
/// # Safety
/// `this + 0x2A64` must hold the live ride object and its vtable must have the
/// `+0x5C` entry.
///
/// # Confidence
/// high - the guard, the store, the five-argument virtual call and both helper
/// ids are literal.
pub unsafe fn d_ac_py_set_penguin_paddle_swim(this: usize) -> bool {
    let active = platform::call1(W98_FUN_8005E6F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0;
    if active {
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2061(2);
        let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            ride,
            0x5C,
            read_f32(W98_VEC160_8037154C) as f64,
            RecW98Vec1608037154c::at(W98_VEC160_8037154C).unk_4() as f64,
            read_f32(W98_R2_5928_ZERO) as f64,
            0xA0,
        );
        platform::call3(W98_FUN_80057E70, this as u32, 0x120, 0);
        platform::call2(W98_FUN_80056C70, this as u32, 0x40);
    }
    active
}

/// Enters ride state `3` and applies vector entry 31 with id `0x1F`.
///
/// Writes state `3` to `+0x14A4` and phase `1` to `+0x2061`, resets the attach
/// state through `0x8013BB90`, applies vector entry 31 with a `4.0` height and
/// id `0x1F`, then caches the facing angle: `+0x102` receives the result of the
/// actor's `+0x444` slot for `+0x348`, and `+0x27CC` copies the facing byte.
///
/// # Original
/// - Ghidra: `FUN_80131700` at `0x80131700` (144 bytes)
/// - Symbol: `dAcPy_c::setInitSwimAction_FireBall()`
/// - Evidence: `work/ghidra/main-gb/export/80131700_FUN_80131700.c`
///
/// # Arguments
/// * `this` - actor entering the ride.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4`, `+0x2061`, `+0x102` and `+0x27CC`; one attach reset and
/// two virtual calls.
///
/// # Safety
/// `this + 0x2A64` must hold the ride object; the `+0x444` slot must accept
/// `(this, facing)` and return the angle in its low halfword.
///
/// # Confidence
/// high - every store and both call sites are literal; the state numbers are
/// the same ones wave 93 documented for this `+0x14A4` word.
pub unsafe fn d_ac_py_set_init_swim_action_fire_ball(this: usize) {
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(3);
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2061(1);
    platform::call2(W98_FUN_8013BB90, this as u32, 0);
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        ride,
        0x5C,
        read_f32(W98_VEC31_80370F40) as f64,
        RecW98Vec3180370f40::at(W98_VEC31_80370F40).unk_4() as f64,
        read_f32(W98_R2_660C_FOUR) as f64,
        0x1F,
    );
    let facing = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    let angle = vcall60_1(this, 0x444, facing);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
    crate::game::layouts::DAcPy::at(this as usize).set_unk_27cc(crate::game::layouts::DActor::at(this as usize).facing());
}

/// Posts the "landed" event `0x80375FF0` when the actor touches down.
///
/// Requires action `0x9B`, a clear `+0x3C8` veto, `+0xEC <= 0.0`, an active
/// `+0xEA4` sub-controller and input bit `0x4000` of `+0x10D8`. The event data
/// argument is `2` when `+0x2B8 == 1` and `0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80132440` at `0x80132440` (232 bytes)
/// - Symbol: `dAcPy_c::setVineAction()`
/// - Evidence: `work/ghidra/main-gb/export/80132440_FUN_80132440.c`
///
/// # Arguments
/// * `this` - actor being tested.
///
/// # Returns
/// `1` when the event was posted, `0` otherwise.
///
/// # Side effects
/// One event post through slot `+0x294`; no field writes.
///
/// # Safety
/// `this + 0x60` must hold the actor vtable and `this + 0xEA4` the live
/// sub-controller.
///
/// # Confidence
/// high - the four-way guard, the bit mask and both event arguments are
/// literal.
pub unsafe fn d_ac_py_set_vine_action(this: usize) -> u32 {
    if platform::call2(W98_FUN_80056CF0, this as u32, 0x9B) == 0 {
        return 0;
    }
    if vcall60_0(this, 0x3C8) != 0 {
        return 0;
    }
    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= read_f32(W98_R2_5928_ZERO)
        && platform::call1(W98_FUN_8005E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        && crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 0x4000 != 0
    {
        let argument = if crate::game::layouts::DActor::at(this as usize).bc().unk_cc() == 1 { 2 } else { 0 };
        vcall60_2(this, 0x294, DATA_80375FF0 as u32, argument);
        return 1;
    }
    0
}

/// Height of the hands above the player while hanging, by power-up.
///
/// The table is `0x802F4E64` while `+0x14D4` is `0` or `1`, and `0x802F4E80`
/// otherwise; the mode word is used as a float index into that table.
///
/// # Original
/// - Ghidra: `FUN_80132530` at `0x80132530` (68 bytes)
/// - Symbol: `dAcPy_c::getHangBcOffsetY()`
/// - Evidence: `work/ghidra/main-gb/export/80132530_FUN_80132530.c`
///
/// # Arguments
/// * `this` - actor whose `+0x14D4` selector and `+0x1090` index are read.
///
/// # Returns
/// The selected table entry widened to `f64`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `+0x1090` must index inside the selected six-entry table.
///
/// # Confidence
/// high - both table bases, the index scale and the selector test are literal.
pub unsafe fn d_ac_py_get_hang_bc_offset_y(this: usize) -> f64 {
    let selector = DaPlBase::at(this as usize).unk_14d4();
    let index = DaPlBase::at(this as usize).powerup() as usize;
    let table = if selector == 0 || selector == 1 {
        W98_TABLE_802F4E64
    } else {
        W98_TABLE_802F4E80
    };
    read_f32(table + index * 4) as f64
}

/// Snaps the actor onto the tile grid and reports whether the ride moved.
///
/// When the `+0xEA4` sub-controller is active, the handler builds a query
/// record from `+0x14EC..+0x14F8` plus a `4096.0 * speed` Y from
/// [`d_ac_py_get_hang_bc_offset_y`], asks `0x80071DC0` about `+0x1EC`, and on a hit rounds the
/// actor's `+0xB0` down to a `0x10` grid and asks `0x80070BF0` about the tile at
/// `+0xAC`. A surface id of `8` advances the actor by one speed step, writes
/// timer `10` to `+0x1538` and posts `0x80375EAC` with argument `4`.
///
/// # Original
/// - Ghidra: `FUN_801326B0` at `0x801326B0` (312 bytes)
/// - Symbol: `dAcPy_c::setVineToKaniHangAction()`
/// - Evidence: `work/ghidra/main-gb/export/801326b0_FUN_801326b0.c`
///
/// # Arguments
/// * `this` - actor whose ride contact is tested.
///
/// # Returns
/// `1` when the surface id was `8`, `0` otherwise.
///
/// # Side effects
/// Writes `+0x1538` and `+0xB0`; one event post.
///
/// # Safety
/// `+0x1EC` must hold a live contact record and `+0xEA4` the sub-controller.
///
/// # Confidence
/// medium - the guard, the record copy and the two queries are literal, but
/// the export prints the integer-to-double temporaries as dead stack slots; the
/// body keeps only the values that reach the calls.
pub unsafe fn d_ac_py_set_vine_to_kani_hang_action(this: usize) -> u32 {
    if platform::call1(W98_FUN_8005E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    // observed: the query record is the four words at `+0x14EC..+0x14F8`, with
    // Y replaced by `(int)(4096.0 * speed)`.
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = crate::game::layouts::DAcPy::at(this as usize).unk_14ec();
    record[1] = crate::game::layouts::DAcPy::at(this as usize).unk_14f0();
    record[2] = crate::game::layouts::DAcPy::at(this as usize).unk_14f4();
    record[3] = crate::game::layouts::DAcPy::at(this as usize).unk_14f8();
    let speed = d_ac_py_get_hang_bc_offset_y(this);
    record[1] = (read_f32(W98_R2_58E8_4096) as f64 * speed) as i32 as u32;
    let hit = platform::call2(
        W98_FUN_80071DC0,
        (this + 0x1EC) as u32,
        record.as_ptr() as u32,
    );
    if hit & 3 != 0 {
        return 0;
    }
    // observed: `(int)((double)+0xB0 + speed)`, then rounded to the `0x10` grid
    // with a `0x10` bias, exactly as the export prints the two steps.
    let speed = d_ac_py_get_hang_bc_offset_y(this);
    let snapped = (crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64 + speed) as i32;
    let grid = (snapped as u16 & 0xFFF0) as i32 - 0x10;
    let height = read_f32(W98_R2_58FC_ONE) + w98_s32_to_f64(grid as i16 as i32 as u32) as f32;
    let surface = call_f64_f64_u32_ret(
        W98_FUN_80070BF0,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        height as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
    if (surface >> 0x10) & 0xFF == 8 {
        let step = d_ac_py_get_hang_bc_offset_y(this);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_1538(10);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64 + step) as f32);
        vcall60_2(this, 0x294, DATA_80375EAC as u32, 4);
        return 1;
    }
    0
}

/// Resets the ride actor and posts the per-variant "mount" vector.
///
/// Calls `0x80147250(this, 2)`, sets action `0x33`, clears the six motion words
/// `+0x114`, `+0x10C`, `+0x11C`, `+0x110`, `+0xE8`, `+0xEC` and `+0x1C9C`, and
/// seeds `+0x1C98`/`+0x102` with `0x8000` when `+0x1035 == 1` (otherwise `0`).
/// It then sets bit `0` of `+0x2A8` and, on `+0x14A0` and `+0x2B8`, applies one
/// of five vector entries and writes the resulting `+0x14A4`/`+0x14AC` pair.
///
/// # Original
/// - Ghidra: `FUN_801327F0` at `0x801327F0` (644 bytes)
/// - Symbol: `dAcPy_c::initializeState_Vine()`
/// - Evidence: `work/ghidra/main-gb/export/801327f0_FUN_801327f0.c`
///
/// # Arguments
/// * `this` - ride actor being reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x114`/`+0x10C`/`+0x11C`/`+0x110`/`+0xE8`/`+0xEC`/`+0x1C9C`
//// `+0x1C98`/`+0x102`/`+0x2A8`/`+0x14A4`/`+0x14AC`; calls `0x80147250`, two
/// sounds and up to two virtual slots.
///
/// # Safety
/// `this + 0x2A64` must hold the ride object with its `+0x5C` slot.
///
/// # Confidence
/// high - every branch, store and vector address is literal; the `+0x14A0`
/// values `0..3` are the same variant selector wave 93 documented.
pub unsafe fn d_ac_py_initialize_state_vine(this: usize) {
    wm_set_mode_byte(this, 2);
    platform::call2(W98_FUN_80056C70, this as u32, 0x33);
    let zero = platform::read_u32(W98_R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DAcPy::at(this as usize).set_unk_1c9c(0);
    if crate::game::layouts::DaPlBase::at(this as usize).unk_1035() == 1 {
        crate::game::layouts::DAcPy::at(this as usize).set_unk_1c98(0x8000);
    } else {
        crate::game::layouts::DAcPy::at(this as usize).set_unk_1c98(0);
    }
    let variant = crate::game::layouts::DaPlBase::at(this as usize).unk_14a0();
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::DAcPy::at(this as usize).unk_1c98()) as i16);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_bc(crate::game::layouts::DActor::at(this as usize).bc().unk_bc() | 1);
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    if variant == 0 || variant == 2 {
        vcall60_2(this, 0x434, 0x1C, 0);
        match crate::game::layouts::DActor::at(this as usize).bc().unk_cc() {
            0 => {
                platform::call3(W98_FUN_80057E70, this as u32, 0x122, 0);
                if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1 == 0 {
                    w98_apply_ride_vector(ride, W98_VEC57_80371078, 0x39);
                    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
                    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14ac(0);
                } else {
                    w98_apply_ride_vector(ride, W98_VEC58_80371084, 0x3A);
                    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
                    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14ac(1);
                }
            }
            1 => {
                w98_apply_ride_vector(ride, W98_VEC52_8037103C, 0x34);
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
            }
            2 => {
                platform::call3(W98_FUN_80057E70, this as u32, 0x139, 0);
                w98_apply_ride_vector(ride, W98_VEC52_8037103C, 0x34);
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
            }
            _ => {}
        }
    } else if variant == 1 {
        w98_apply_ride_vector(ride, W98_VEC58_80371084, 0x3A);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14ac(1);
    } else if variant == 3 {
        // observed: only the X component of entry 52 is forwarded.
        vcall_f64_f64_f64_u32(
            ride,
            0x5C,
            read_f32(W98_VEC52_8037103C) as f64,
            0.0,
            0.0,
            0x34,
        );
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
    }
}

/// Caches the facing angle and posts the "mount"/"idle" event.
///
/// The entry guard is input bit `0x2000` of `+0x10D8`: when it is set the
/// function returns `0` unless `+0x10D4` bit `0` is also clear or the `+0xEA4`
/// sub-controller reports idle, in which case it falls through to the shared
/// tail. The tail caches the `+0x444` slot result in `+0x102`, then posts
/// `0x80375EAC` with argument `3` when `+0x10D8` bit `0x100` is set and
/// `0x80375C2C` with argument `0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80132C70` at `0x80132C70` (204 bytes)
/// - Symbol: `dAcPy_c::checkVineEnd()`
/// - Evidence: `work/ghidra/main-gb/export/80132c70_FUN_80132c70.c`
///
/// # Arguments
/// * `this` - actor whose input words are tested.
///
/// # Returns
/// `1` when the tail ran, `0` when the entry guard rejected the frame.
///
/// # Side effects
/// Writes `+0x102` and posts one event.
///
/// # Safety
/// `this + 0x60` must hold the actor vtable.
///
/// # Confidence
/// high - the two masks, the sub-controller gate and both event ids are literal.
pub unsafe fn d_ac_py_check_vine_end(this: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 0x2000 != 0 {
        if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1 == 0 {
            return 0;
        }
        if platform::call1(W98_FUN_8005E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
            return 0;
        }
    }
    let facing = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    let angle = vcall60_1(this, 0x444, facing);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 0x100 == 0 {
        vcall60_2(this, 0x294, G_80375C2C as u32, 0);
    } else {
        vcall60_2(this, 0x294, DATA_80375EAC as u32, 3);
    }
    1
}

/// Posts a per-variant sound when the ride object is within range.
///
/// Calls `0x801690E0(10.0, ride + 0x28)` and, when that returns zero, the same
/// test with `30.0`. If either succeeds the function plays sound `0x123`
/// (`+0x2B8 == 0`), `0x134` (`+0x2B8 == 2`) or `0xC9` (`+0x2B8 == 1`); other
/// variants play nothing.
///
/// # Original
/// - Ghidra: `FUN_80132D40` at `0x80132D40` (176 bytes)
/// - Symbol: `dAcPy_c::setVineWalkSE()`
/// - Evidence: `work/ghidra/main-gb/export/80132d40_FUN_80132d40.c`
///
/// # Arguments
/// * `this` - actor whose `+0x2A64` ride object is tested.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two proximity queries and at most one sound.
///
/// # Safety
/// `this + 0x2A64` must hold the ride object with a live `+0x28` sub-record.
///
/// # Confidence
/// high - both thresholds, both calls and the three sound ids are literal.
pub unsafe fn d_ac_py_set_vine_walk_se(this: usize) {
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let mut in_range = call_f64_u32(
        W98_FUN_801690E0,
        read_f32(W98_R2_5900_TEN) as f64,
        (ride + 0x28) as u32,
    ) != 0;
    if !in_range {
        in_range = call_f64_u32(
            W98_FUN_801690E0,
            read_f32(W98_R2_583C_30) as f64,
            (ride + 0x28) as u32,
        ) != 0;
    }
    if !in_range {
        return;
    }
    match crate::game::layouts::DActor::at(this as usize).bc().unk_cc() {
        0 => {
            platform::call3(W98_FUN_80057E70, this as u32, 0x123, 0);
        }
        2 => {
            platform::call3(W98_FUN_80057E70, this as u32, 0x134, 0);
        }
        1 => {
            platform::call3(W98_FUN_80057E70, this as u32, 0xC9, 0);
        }
        _ => {}
    }
}

/// Advances the ride's come-back state machine.
///
/// The frame is skipped when the `0x801396C0` proximity test, `0x800579C0` or
/// [`d_ac_py_check_vine_end`] report activity. Otherwise `0x80132A80` runs, then:
/// * `+0x14AC == 0`: `0x80169020(ride + 0x28)` increments `+0x14AC`;
/// * `+0x14AC != 0` with both `+0xE8` and `+0xEC` at `0.0`: applies vector
///   entry 58 with id `0x3A` and writes `3` to `+0x1C9C`;
/// * otherwise: the sideways step is `1.5` (or `1.875` when the `+0xEA4`
///   sub-controller is active), negated while `+0xEC < 0.0`, applied through
///   slot `+0x5C` with id `0x38`, and the two ride step helpers run when
///   `+0x2B8` and `+0x1C9C` are both zero.
///
/// # Original
/// - Ghidra: `FUN_80132DF0` at `0x80132DF0` (360 bytes)
/// - Symbol: `dAcPy_c::VineActionIvy()`
/// - Evidence: `work/ghidra/main-gb/export/80132df0_FUN_80132df0.c`
///
/// # Arguments
/// * `this` - ride actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14AC`/`+0x1C9C` and drives the `+0x5C` slot; calls six helpers.
///
/// # Safety
/// `+0x2A64` must hold the ride object and `+0xEA4` its sub-controller.
///
/// # Confidence
/// medium - the branch order, both float constants and the vector ids are
/// literal; the role of `+0x14AC` (a come-back latch) is inferred from the two
/// stores.
pub unsafe fn d_ac_py_vine_action_ivy(this: usize) {
    // observed 0x80132E0C: `bl 0x801396C0` runs with `r3` still `this`
    // (`0x801396EC addi r3,r3,0xEA4`), so the object is the third argument.
    if call_f64_f64_u32_ret(
        W98_FUN_801396C0,
        read_f32(W98_R2_7838_3_628) as f64,
        read_f32(W98_R2_5928_ZERO) as f64,
        this as u32,
    ) != 0
    {
        return;
    }
    if platform::call3(W98_FUN_800579C0, this as u32, 0, 1) != 0 {
        return;
    }
    if d_ac_py_check_vine_end(this) != 0 {
        return;
    }
    platform::call1(W98_FUN_80132A80, this as u32);
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    if crate::game::layouts::DaPlBase::at(this as usize).unk_14ac() == 0 {
        if platform::call1(W98_FUN_80169020, (ride + 0x28) as u32) != 0 {
            let latch = crate::game::layouts::DaPlBase::at(this as usize).unk_14ac();
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14ac(latch.wrapping_add(1));
        }
    } else if crate::game::layouts::DBaseActor::at(this as usize).speed().x() == read_f32(W98_R2_5928_ZERO)
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y() == read_f32(W98_R2_5928_ZERO)
    {
        w98_apply_ride_vector(ride, W98_VEC58_80371084, 0x3A);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_1c9c(3);
    } else {
        let magnitude = if platform::call1(W98_FUN_8005E610, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            read_f32(W98_R2_58A4_1_5)
        } else {
            read_f32(W98_R2_57B8_1_875)
        };
        let mut step = magnitude as f64;
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(W98_R2_5928_ZERO) {
            step = -step;
        }
        vcall_f64_f64_f64_u32(
            ride,
            0x5C,
            step,
            read_f32(W98_R2_5928_ZERO) as f64,
            read_f32(W98_R2_5928_ZERO) as f64,
            0x38,
        );
        if crate::game::layouts::DActor::at(this as usize).bc().unk_cc() == 0 && crate::game::layouts::DAcPy::at(this as usize).unk_1c9c() == 0 {
            platform::call1(W98_FUN_80132340, this as u32);
            d_ac_py_set_vine_walk_se(this);
        }
    }
}

/// Selects the next ride vector from the direction table.
///
/// Writes state `2` to `+0x14A4` and looks the actor's `+0x1DC8` direction byte
/// up in the `r2-0x5790` table. The table's low byte is the vector entry index;
/// the entry's X and Y are applied to the ride object through slot `+0x5C` with
/// a zero Z and no trailing id. The direction byte is then toggled and sound
/// `0x12F` plays.
///
/// # Original
/// - Ghidra: `FUN_80133EC0` at `0x80133EC0` (144 bytes)
/// - Symbol: `dAcPy_c::setHangActionMove()`
/// - Evidence: `work/ghidra/main-gb/export/80133ec0_FUN_80133ec0.c`
///
/// # Arguments
/// * `this` - actor whose `+0x1DC8` direction byte selects the vector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4` and `+0x1DC8`; one virtual call and one sound.
///
/// # Safety
/// `+0x1DC8` must index the direction table and the resulting vector entry must
/// lie inside [`WM_VECTOR_TABLE`].
///
/// # Confidence
/// medium - the store, the table read, the `^ 1` toggle and the sound id are
/// literal; the vector-index meaning of the table's low byte is inferred from
/// the two `* 12` scales in the same expression.
pub unsafe fn d_ac_py_set_hang_action_move(this: usize) {
    let zero = read_f32(W98_R2_5928_ZERO);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(2);
    let direction = crate::game::layouts::DAcPy::at(this as usize).unk_1dc8() as usize;
    let entry = (platform::read_u32(W98_R2_5790_DIR_TABLE + direction * 4) & 0xFF) as usize;
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    w98_vcall_f64x3(
        ride,
        0x5C,
        read_f32(WM_VECTOR_TABLE + entry * 12) as f64,
        read_f32(WM_VECTOR_TABLE + entry * 12 + 4) as f64,
        zero as f64,
    );
    crate::game::layouts::DAcPy::at(this as usize).set_unk_1dc8(crate::game::layouts::DAcPy::at(this as usize).unk_1dc8() ^ 1);
    platform::call3(W98_FUN_80057E70, this as u32, 0x12F, 0);
}

/// Enters ride state `2` after the sub-controller reports the end of the move.
///
/// Requires the `+0xEA4` predicate `0x8005E500` and a clear `+0x3C8` veto. On
/// success it sets action `0x51`, applies vector entry 21 with id `0x15` and
/// writes state `2`.
///
/// # Original
/// - Ghidra: `FUN_80139DE0` at `0x80139DE0` (168 bytes)
/// - Symbol: `dAcPy_c::checkCloudStateCrouch()`
/// - Evidence: `work/ghidra/main-gb/export/80139de0_FUN_80139de0.c`
///
/// # Arguments
/// * `this` - ride actor.
///
/// # Returns
/// `1` when the transition ran, `0` otherwise.
///
/// # Side effects
/// Writes `+0x14A4`, one action id and one virtual slot call.
///
/// # Safety
/// `+0x2A64` must hold the ride object and `+0xEA4` its sub-controller.
///
/// # Confidence
/// high - the two guards, the vector id and the state store are literal; the
/// export reaches `0x8005E500` through its `thunk_` alias.
pub unsafe fn d_ac_py_check_cloud_state_crouch(this: usize) -> u32 {
    if platform::call1(W98_FUN_8005E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if vcall60_0(this, 0x3C8) != 0 {
        return 0;
    }
    platform::call2(W98_FUN_80056C70, this as u32, 0x51);
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    w98_apply_ride_vector(ride, W98_VEC21_80370EC8, 0x15);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(2);
    1
}

/// Applies vector entry 30 and closes the state with `+0x14A4 = 4`.
///
/// Applies entry 30 with id `0x1E`, clears the ride object's `+0x84` offset with
/// `0.0`, caches the facing angle in `+0x102`/`+0x27CC` and writes state `4`.
///
/// # Original
/// - Ghidra: `FUN_80139E90` at `0x80139E90` (152 bytes)
/// - Symbol: `dAcPy_c::setCloudStateFireCreate()`
/// - Evidence: `work/ghidra/main-gb/export/80139e90_FUN_80139e90.c`
///
/// # Arguments
/// * `this` - ride actor leaving the state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102`, `+0x27CC` and `+0x14A4`; three virtual calls.
///
/// # Safety
/// `+0x2A64` must hold the ride object with the `+0x5C`/`+0x84` slots.
///
/// # Confidence
/// high - the vector id, the `+0x84` call, the facing cache and the state store
/// are literal.
pub unsafe fn d_ac_py_set_cloud_state_fire_create(this: usize) {
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let zero = read_f32(W98_R2_5928_ZERO);
    w98_apply_ride_vector(ride, W98_VEC30_80370F34, 0x1E);
    vcall_f64(ride, 0x84, zero as f64);
    let facing = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    let angle = vcall60_1(this, 0x444, facing);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
    crate::game::layouts::DAcPy::at(this as usize).set_unk_27cc(crate::game::layouts::DActor::at(this as usize).facing());
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(4);
}

/// Turns the "ride pressed against me" reaction into one of three outcomes.
///
/// Uses the leader returned by [`d_ac_py_get_ride_player`]. When the leader holds input bit
/// `0` and action `10` is clear it tests action `0x46`:
/// * on `0x46` with input bit `1` it applies the sideways offset through slot
///   `+0x3FC` (X `0.0`, Y half the leader's `+0x10C`) and plays action `0x4D`;
/// * otherwise it samples two contact points `4.0` above both actors through
///   `0x80075FD0`/`0x80075CA0` and, when the probed height is below
///   `2.0 + ownY + |entry/4096|`, repeats the same slot call and action;
/// * when `0x46` is clear it either steps sideways by `3.0` with the lead
///   actor's `+0xEC` as X (input bits `0x1000`/`0x40`, `1.0`/`-1.0` Y) or
///   pushes `0.0`/`0.0` when input bit `0x2000000` is set.
///
/// # Original
/// - Ghidra: `FUN_8013A180` at `0x8013A180` (688 bytes)
/// - Symbol: `dAcPy_c::setDropCarryPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8013a180_FUN_8013a180.c`
///
/// # Arguments
/// * `this` - reacting actor; its `+0x2A64` ride object is not used here.
///
/// # Returns
/// `1` when one of the reaction branches ran, `0` otherwise.
///
/// # Side effects
/// May write `+0xAC`; posts action `0x4D` and up to three `+0x3FC` slot calls.
///
/// # Safety
/// The leader must be live, `+0x38F`/`+0x1035` must be valid collision layers
/// and `+0x1090` must index the animation table.
///
/// # Confidence
/// medium - the branch order, every constant and both query calls are literal;
/// the `+0x3FC` slot is an actor-side kick/recoil whose exact role is inferred.
pub unsafe fn d_ac_py_set_drop_carry_player(this: usize) -> u32 {
    let leader = d_ac_py_get_ride_player(this) as usize;
    if leader == 0 {
        return 0;
    }
    if DaPlBase::at(leader).flags_10d4() & 1 != 0
        && platform::call2(W98_FUN_80056CF0, leader as u32, 10) == 0
    {
        if platform::call2(W98_FUN_80056CF0, leader as u32, 0x46) != 0 {
            let half_turn = (DBaseActor::at(leader).forward_speed() * read_f32(W98_R2_591C_HALF)) as f64;
            if DaPlBase::at(leader).flags_10d4() & 2 != 0 {
                vcall60_f64_f64_u32_u32_u32(
                    this,
                    0x3FC,
                    read_f32(W98_R2_5928_ZERO) as f64,
                    half_turn,
                    1,
                    0,
                    0,
                );
                platform::call2(W98_FUN_80056C70, this as u32, 0x4D);
                return 1;
            }
            // observed: the two contact points are the actors' positions lifted
            // by 4.0; `a` comes from the leader, `b` from the reacting actor.
            let mut a = crate::platform::GuestLocal::new( [0f32; 3]);
            a[0] = DBaseActor::at(leader).pos().x();
            a[1] = read_f32(W98_R2_5914_FOUR) + DBaseActor::at(leader).pos().y();
            a[2] = DBaseActor::at(leader).pos().z();
            let mut b = crate::platform::GuestLocal::new( [0f32; 3]);
            b[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
            b[1] = read_f32(W98_R2_5914_FOUR) + crate::game::layouts::DBaseActor::at(this as usize).pos().y();
            b[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z();
            let mut probed = crate::platform::GuestLocal::<f32>::new( 0f32);
            if platform::call6(
                W98_FUN_80075FD0,
                a.as_ptr() as u32,
                b.as_ptr() as u32,
                0,
                crate::game::layouts::DActor::at(this as usize).layer() as u32,
                crate::game::layouts::DaPlBase::at(this as usize).unk_1035() as u32,
                0,
            ) == 0
                && platform::call4(
                    W98_FUN_80075CA0,
                    b.as_ptr() as u32,
                    ((probed.as_mut_ptr() as *mut f32)) as u32,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                    crate::game::layouts::DaPlBase::at(this as usize).unk_1035() as u32,
                ) != 0
            {
                let entry = wm_anim_table_entry(this, crate::game::layouts::DaPlBase::at(this as usize).powerup(), 1);
                let limit = read_f32(W98_R2_5918_TWO)
                    + crate::game::layouts::DBaseActor::at(this as usize).pos().y()
                    + w98_s32_to_f64(DAcPyCEntry::at(entry as usize).unk_1c()) as f32
                        / read_f32(W98_R2_58E8_4096);
                if *probed < limit {
                    vcall60_f64_f64_u32_u32_u32(
                        this,
                        0x3FC,
                        read_f32(W98_R2_5928_ZERO) as f64,
                        half_turn,
                        1,
                        0,
                        0,
                    );
                    platform::call2(W98_FUN_80056C70, this as u32, 0x4D);
                    return 1;
                }
            }
        }
        if platform::call2(W98_FUN_80056CF0, leader as u32, 0x46) == 0 {
            let flags = DaPlBase::at(leader).flags_10d4();
            if flags & 0x1000 != 0 && flags & 0x2000 == 0 {
                let step;
                if flags & 0x40 == 0 {
                    step = read_f32(W98_R2_58FC_ONE);
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + read_f32(W98_R2_5904_THREE));
                } else {
                    step = read_f32(W98_R2_58BC_NEG1);
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() - read_f32(W98_R2_5904_THREE));
                }
                vcall60_f64_f64_u32_u32_u32(
                    this,
                    0x3FC,
                    DBaseActor::at(leader).speed().y() as f64,
                    step as f64,
                    1,
                    0,
                    0,
                );
                platform::call2(W98_FUN_80056C70, this as u32, 0x4D);
                return 1;
            }
            if flags & 0x2000000 != 0 {
                vcall60_f64_f64_u32_u32_u32(
                    this,
                    0x3FC,
                    read_f32(W98_R2_5928_ZERO) as f64,
                    read_f32(W98_R2_5928_ZERO) as f64,
                    1,
                    0,
                    0,
                );
                platform::call2(W98_FUN_80056C70, this as u32, 0x4D);
            }
        }
    }
    0
}

/// Starts the ride entry: clears seven actions and applies vector entry 0.
///
/// Clears actions `0x45`, `0x97`, `0x7F`, `0x93`, `0x4D`, `0x9C` and `0x81`,
/// zeroes `+0x114`/`+0x10C`, applies vector entry 0 with id `0`, writes timer
/// `0x37` to `+0x14A8` and state `0` to `+0x14A4`. When the actor's `+0xE0`
/// slot accepts, the global `r13-0x5994` counter is bumped (capped at `2`) and,
/// once it exceeds `1`, voice effect `8` plays for `+0x38D`.
///
/// # Original
/// - Ghidra: `FUN_8013A430` at `0x8013A430` (260 bytes)
/// - Symbol: `dAcPy_c::initializeState_CarryPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8013a430_FUN_8013a430.c`
///
/// # Arguments
/// * `this` - actor starting the ride.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven action clears, two field clears, two stores, one slot call and possibly
/// one global counter update plus one voice.
///
/// # Safety
/// `+0x2A64` must hold the ride object; `+0x38D` must be a valid player index.
///
/// # Confidence
/// medium - every id, store and the capped counter are literal; the counter is
/// a global retry latch whose exact owner is not printed by the export.
pub unsafe fn d_ac_py_initialize_state_carry_player(this: usize) {
    for action in [0x45u32, 0x97, 0x7F, 0x93, 0x4D, 0x9C, 0x81] {
        platform::call2(W98_FUN_80056C70, this as u32, action);
    }
    let zero = platform::read_u32(W98_R2_5928_ZERO);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(zero));
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    // observed: this call forwards only two floats, then the receiver and id.
    vcall_f64_f64_u32(
        ride,
        0x5C,
        read_f32(W98_VEC0) as f64,
        RecW98Vec0::at(W98_VEC0).unk_4() as f64,
        0,
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8(0x37);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
    if vcall60_0(this, 0xE0) != 0 {
        let mut count = platform::read_u32(W98_SDA_5994_COUNT);
        if (count as i32) < 2 {
            count = count.wrapping_add(1);
            platform::write_u32(W98_SDA_5994_COUNT, count);
        }
        if (count as i32) >= 2 {
            platform::call2(
                W98_FUN_800B3780,
                (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as u32,
                8,
            );
        }
    }
}

/// Clears the ride entry state and applies vector entry 6.
///
/// Clears the `+0x100` halfword, unlinks any partner through
/// [`d_ac_py_cancel_carry`], clears nine actions (`0x45`, `0x97`, `0x7F`, `0x18`, `0x93`,
/// `0x4D`, `0x51`, `0x9C`, `0x81`), calls the actor's `+0x430` slot, writes
/// `0x14` to `+0x2A84`, clears bit `0x80` of the ride object's `+0x17C`, applies
/// vector entry 6 with id `6`, clears `+0x1008` and resets the `+0xEA4`
/// sub-controller to state `1`.
///
/// # Original
/// - Ghidra: `FUN_8013A540` at `0x8013A540` (292 bytes)
/// - Symbol: `dAcPy_c::finalizeState_CarryPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8013a540_FUN_8013a540.c`
///
/// # Arguments
/// * `this` - actor leaving the ride.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine action clears, five field writes, one ride flag clear, one slot call and
/// three helper calls.
///
/// # Safety
/// `+0x2A64` must hold the ride object and `+0xEA4` the sub-controller.
///
/// # Confidence
/// high - every id, mask and store is literal; the partner unlink is the
/// translated [`d_ac_py_cancel_carry`].
pub unsafe fn d_ac_py_finalize_state_carry_player(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0) as i16);
    let leader = d_ac_py_get_ride_player(this);
    if leader != 0 {
        d_ac_py_cancel_carry(leader as usize, this as u32);
    }
    for action in [0x45u32, 0x97, 0x7F, 0x18, 0x93, 0x4D, 0x51, 0x9C, 0x81] {
        platform::call2(W98_FUN_80056CB0, this as u32, action);
    }
    let _ = vcall60_0(this, 0x430);
    let zero = read_f32(W98_R2_5928_ZERO);
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2a84(0x14);
    DPyMdlBase::at(ride).set_unk_17c(DPyMdlBase::at(ride).unk_17c() & 0xFFFF_FF7F);
    vcall_f64_f64_f64_u32(
        ride,
        0x5C,
        read_f32(W98_VEC6_80370E14) as f64,
        zero as f64,
        zero as f64,
        6,
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1008(0);
    platform::call2(W98_FUN_8005E460, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    platform::call1(W98_FUN_80055D00, this as u32);
}

/// Advances the mount state against the leader's contact state.
///
/// Returns to the idle event `0x80375CAC` when [`d_ac_py_get_ride_player`] fails or the
/// leader's `+0x2A78` id does not resolve to `this`. Otherwise it forwards the
/// leader's `+0xB4` to the actor's `+0x42C` slot, runs [`d_ac_py_set_drop_carry_player`], copies
/// the collision layer when input bit `0x2000` is set, and then follows the
/// `+0x14A4` state word:
/// * `2`/`4`: [`FUN_8013A880`] with `0.0` when the ride goal is reached;
/// * `3`: when `0x801690E0(4.0, ride+0x28)` succeeds, resets the attach state
///   and enters state `4`;
/// * `1`: applies vector entry 20 when the goal is reached, then finishes with
///   [`FUN_8013A880`] at `10.0` and clears action `0x51`;
/// * `0` and the fall-through of `2`/`4`: [`d_ac_py_check_set_fire_ball`] selects
///   [`d_ac_py_set_carry_player_mode_fire`] or [`d_ac_py_set_carry_player_mode_crouch`].
///
/// # Original
/// - Ghidra: `FUN_8013A670` at `0x8013A670` (524 bytes)
/// - Symbol: `dAcPy_c::executeState_CarryPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8013a670_FUN_8013a670.c`
///
/// # Arguments
/// * `this` - mounted actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One event post, one `+0x42C` call, one `+0x5C` call and up to six helper
/// calls; writes `+0x1035` and `+0x14A4`.
///
/// # Safety
/// `+0x2A64` must hold the ride object, `+0x2A78` the leader id and `+0x60` the
/// actor vtable.
///
/// # Confidence
/// medium - all branches and ids are literal; the role of the `+0x2A78` id
/// check (an ownership test) is inferred from the comparison with `this`.
pub unsafe fn d_ac_py_execute_state_carry_player(this: usize) {
    let leader = d_ac_py_get_ride_player(this) as usize;
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    if leader == 0
        || platform::call1(W98_FUN_80162D00, DAcPy::at(leader).unk_2a78()) != this as u32
    {
        vcall60_2(this, 0x294, G_80375CAC as u32, 0);
        return;
    }
    vcall60_f64(this, 0x42C, DBaseActor::at(leader).pos().z() as f64);
    if d_ac_py_set_drop_carry_player(this) != 0 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 0x2000 != 0 {
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_1035(DaPlBase::at(leader).unk_1035());
    }
    // observed: when action `0x46` is set the proximity test is skipped.
    let proceed = platform::call2(W98_FUN_80056CF0, leader as u32, 0x46) != 0
        || call_f64_f64_u32_ret(
            W98_FUN_801396C0,
            (read_f32(W98_R2_7838_3_628) - read_f32(W98_R2_589C_0_2)) as f64,
            read_f32(W98_R2_5928_ZERO) as f64,
            this as u32,
        ) == 0;
    if !proceed {
        return;
    }
    let state = crate::game::layouts::DaPlBase::at(this as usize).unk_14a4();
    if state == 4 || state == 2 {
        if platform::call1(W98_FUN_80169020, (ride + 0x28) as u32) != 0 {
            call_f64_u32(
                W98_FUN_8013A880,
                read_f32(W98_R2_5928_ZERO) as f64,
                this as u32,
            );
        }
    } else if state != 0 {
        if state == 3 {
            if call_f64_u32(
                W98_FUN_801690E0,
                read_f32(W98_R2_660C_FOUR) as f64,
                (ride + 0x28) as u32,
            ) == 0
            {
                return;
            }
            platform::call2(W98_FUN_8013BB90, this as u32, 0);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(4);
            return;
        }
        if state != 1 {
            return;
        }
        if platform::call1(W98_FUN_80169020, (ride + 0x28) as u32) != 0 {
            w98_apply_ride_vector(ride, W98_VEC20_80370EBC, 0x14);
        }
        if platform::call2(W98_FUN_80056CF0, leader as u32, 0x47) != 0 {
            return;
        }
        call_f64_u32(
            W98_FUN_8013A880,
            read_f32(W98_R2_5900_TEN) as f64,
            this as u32,
        );
        platform::call2(W98_FUN_80056CB0, this as u32, 0x51);
        return;
    }
    if d_ac_py_check_set_fire_ball(this) == 0 {
        if platform::call2(W98_FUN_80056CF0, leader as u32, 0x47) != 0 {
            d_ac_py_set_carry_player_mode_crouch(this);
        }
    } else {
        d_ac_py_set_carry_player_mode_fire(this);
    }
}

/// Per-frame ride controller: chooses the attach state from the input word.
///
/// Runs the frame preamble `0x8004C480`, `+0x44C`, `0x8004B9A0`,
/// `0x8004C450`, then sets (input bit `0` clear) or clears (bit `0` set) the
/// five actions `0x8F`, `0x9B`, `0x9C`, `0x9D`, `0xA1`. State `0` refreshes the
/// attach through `0x8013BB00` and enters state `1` once the ride goal is within
/// `4.0`, clearing action `0xA6`. State `1` either completes the attach when
/// [`d_ac_py_check_set_fire_ball`] succeeds, or posts `0x80375CAC`/`0x80375C2C` when the ride
/// height and the goal test allow it.
///
/// # Original
/// - Ghidra: `FUN_8013BF10` at `0x8013BF10` (668 bytes)
/// - Symbol: `dAcPy_c::executeState_Fire()`
/// - Evidence: `work/ghidra/main-gb/export/8013bf10_FUN_8013bf10.c`
///
/// # Arguments
/// * `this` - mounted actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five action updates, at most four field writes and three event posts.
///
/// # Safety
/// `+0x2A64` must hold the ride object and `+0x60` the actor vtable.
///
/// # Confidence
/// medium - all branches, ids and masks are literal; the export prints
/// `FUN_8004C480()` without its argument, but the callee's own export declares
/// `param_1`, so `this` is forwarded.
pub unsafe fn d_ac_py_execute_state_fire(this: usize) {
    platform::call1(W98_FUN_8004C480, this as u32);
    let _ = vcall60_0(this, 0x44C);
    platform::call1(W98_FUN_8004B9A0, this as u32);
    platform::call1(W98_FUN_8004C450, this as u32);
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1 == 0 {
        for action in [0x8Fu32, 0x9B, 0x9C, 0x9D, 0xA1] {
            platform::call2(W98_FUN_80056C70, this as u32, action);
        }
    } else {
        for action in [0x8Fu32, 0x9B, 0x9C, 0x9D, 0xA1] {
            platform::call2(W98_FUN_80056CB0, this as u32, action);
        }
    }
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let state = crate::game::layouts::DaPlBase::at(this as usize).unk_14a4();
    if state == 0 {
        platform::call1(W98_FUN_8013BB00, this as u32);
        if call_f64_u32(
            W98_FUN_801690E0,
            read_f32(W98_R2_660C_FOUR) as f64,
            (ride + 0x28) as u32,
        ) != 0
        {
            platform::call2(W98_FUN_8013BB90, this as u32, 0);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(1);
            platform::call2(W98_FUN_80056CB0, this as u32, 0xA6);
        }
        return;
    }
    if state != 1 {
        return;
    }
    if d_ac_py_check_set_fire_ball(this) != 0 {
        crate::game::layouts::DAcPy::at(this as usize).set_unk_27cc(crate::game::layouts::DActor::at(this as usize).facing());
        let facing = crate::game::layouts::DActor::at(this as usize).facing() as u32;
        let angle = vcall60_1(this, 0x444, facing);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
        w98_apply_ride_vector(ride, W98_VEC30_80370F34, 0x1E);
        vcall_f64(ride, 0x84, read_f32(W98_R2_5928_ZERO) as f64);
        return;
    }
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1 == 0 {
        let height = call_u32_f32(W98_FUN_80168080, (ride + 0x28) as u32) as f64;
        if 10.0 <= height
            || (platform::call1(W98_FUN_80169020, (ride + 0x28) as u32) != 0
                && crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= read_f32(W98_R2_5928_ZERO))
        {
            vcall60_2(this, 0x294, G_80375CAC as u32, 0);
        }
        return;
    }
    if platform::call1(W98_FUN_80057AD0, this as u32) != 0 {
        return;
    }
    let height = call_u32_f32(W98_FUN_80168080, (ride + 0x28) as u32) as f64;
    if (10.0 <= height && crate::game::layouts::DBaseActor::at(this as usize).forward_speed() != read_f32(W98_R2_5928_ZERO))
        || platform::call1(W98_FUN_80169020, (ride + 0x28) as u32) != 0
    {
        vcall60_2(this, 0x294, G_80375C2C as u32, 1);
    }
}

/// Drives the partner/course sequence through the `+0x1458` phase word.
///
/// Without a `+0x100C` partner the function either runs `0x8013E850` (when the
/// `r13-0x5240` manager's `+0x10` slot is not `1`) or releases the actor through
/// `0x8004E1A0`. With a partner, phases `0`, `1`, `2`, `4`, `5` and `6`:
/// phase `0` waits for the manager and marks the partner's `+0x5D4`/`+0x5CC`,
/// phase `1` completes when the partner's `+0x5D0` is set, phase `2` polls
/// `0x8005D090`, phase `4` resets `+0x154C` and then splits on `0x8005D0C0`
/// (`-1` selects phase `5`, anything else phase `6`), phase `5` waits for the
/// partner's `+0x280` slot, and phase `6` closes the sequence through
/// `0x800474E0`.
///
/// # Original
/// - Ghidra: `FUN_8013EA90` at `0x8013EA90` (636 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoInDoor()`
/// - Evidence: `work/ghidra/main-gb/export/8013ea90_FUN_8013ea90.c`
///
/// # Arguments
/// * `this` - actor following the sequence.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the local phase `+0x1458`, the partner's `+0x5D4`/`+0x5CC` and the
/// facing cache; posts `0x80375CAC` in phase `6`.
///
/// # Safety
/// `+0x100C` must be zero or a resolvable link, `+0x154C` writable and the
/// `r13-0x59EC`/`r13-0x5240` globals initialised.
///
/// # Confidence
/// medium - every phase and call is literal; the export prints
/// `FUN_80162D00()` without its argument in phase `4`, and the `+0x100C` link is
/// forwarded there.
pub unsafe fn d_ac_py_execute_state_demo_in_door(this: usize) {
    let mut partner = 0u32;
    if crate::game::layouts::DaPlBase::at(this as usize).unk_100c() != 0 {
        partner = platform::call1(W98_FUN_80162D00, crate::game::layouts::DaPlBase::at(this as usize).unk_100c());
    }
    if partner == 0 {
        let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
        let slot = vcall0(manager, 0x10);
        if slot.wrapping_sub(1).leading_zeros() >> 5 == 0 {
            platform::call1(W98_FUN_8013E850, this as u32);
        } else {
            platform::call1(W98_FUN_8004E1A0, this as u32);
        }
        return;
    }
    let partner = partner as usize;
    let phase = crate::game::layouts::DaPlBase::at(this as usize).unk_1458();
    if phase == 0 {
        let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
        let slot = vcall0(manager, 0x10);
        if slot.wrapping_sub(1).leading_zeros() >> 5 != 0 {
            PlUnk100c::at(partner).set_unk_5d4(1);
            if PlUnk100c::at(partner).unk_5cc() == 0 {
                PlUnk100c::at(partner).set_unk_5cc(2);
            }
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(phase + 1);
        }
    } else if phase == 1 {
        if PlUnk100c::at(partner).unk_5d0() != 0 {
            platform::call1(W98_FUN_8013EA50, this as u32);
        }
    } else if phase == 2 {
        let ready = platform::call2(
            W98_FUN_8005D090,
            platform::read_u32(SDA_59EC_PTR),
            (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as u32,
        );
        if ready != 0 {
            platform::call1(W98_FUN_8013EA50, this as u32);
        }
    } else if phase == 4 {
        platform::call3(W98_FUN_8015F3C0, (this + 0x154C) as u32, 0, 0xF);
        platform::call2(W98_FUN_80056C70, this as u32, 0x79);
        if crate::game::layouts::DaPlBase::at(this as usize).unk_145c() == 0 {
            let result = platform::call1(W98_FUN_8005D0C0, platform::read_u32(SDA_59EC_PTR));
            if result == 0xFFFF_FFFF {
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(5);
                if crate::game::layouts::DaPlBase::at(this as usize).unk_100c() != 0 {
                    // observed: the export drops the repeated link argument of
                    // this second `0x80162D00` call; the `+0x100C` id is meant.
                    let linked =
                        platform::call1(W98_FUN_80162D00, crate::game::layouts::DaPlBase::at(this as usize).unk_100c()) as usize;
                    if linked != 0 {
                        let state = crate::game::layouts::PlUnk100c::at(linked).unk_5cc();
                        if state.wrapping_sub(1) < 2 {
                            crate::game::layouts::PlUnk100c::at(linked).set_unk_5cc(3);
                        }
                    }
                }
            } else {
                crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(6);
            }
        }
    } else if phase == 5 {
        platform::call3(W98_FUN_8015F3C0, (this + 0x154C) as u32, 0, 0xF);
        platform::call2(W98_FUN_80056C70, this as u32, 0x79);
        if vcall60_0(partner, 0x280) != 0 {
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(6);
        }
    } else if phase == 6 {
        platform::call3(W98_FUN_8015F3C0, (this + 0x154C) as u32, 0, 0xF);
        platform::call2(W98_FUN_80056C70, this as u32, 0x79);
        let facing = crate::game::layouts::DActor::at(this as usize).facing() as u32;
        let angle = vcall60_1(this, 0x444, facing) as i16;
        if platform::call3(W98_FUN_800474E0, this as u32, angle as i32 as u32, 10) == 0 {
            platform::call1(W98_FUN_8005D0D0, platform::read_u32(SDA_59EC_PTR));
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
            platform::call1(W98_FUN_8004E1A0, this as u32);
        }
    }
}

/// Runs the short cutscene sequence keyed by the `+0x1458` phase word.
///
/// Phase `0` waits for `0x8005D090` and arms the `0x1E`-frame timer, phase `1`
/// waits for its expiry and plays the `0x18` step when the player is in one of
/// the modes `3`/`5`/`7` with byte `0x25`, and phase `2` advances `+0xB0` by
/// `1.0`, runs `0x80132340`/`0x80132D40` and posts `0x80375FF0` with argument `1`
/// once the timer reaches zero.
///
/// # Original
/// - Ghidra: `FUN_8013EE00` at `0x8013EE00` (324 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoInJump()`
/// - Evidence: `work/ghidra/main-gb/export/8013ee00_FUN_8013ee00.c`
///
/// # Arguments
/// * `this` - actor running the sequence.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1458`/`+0x145C`/`+0xB0`; up to six helper calls and one event.
///
/// # Safety
/// The `r13-0x59EC`/`r13-0x54B8` globals must be initialised.
///
/// # Confidence
/// high - all three phases, the mode test and the event argument are literal.
pub unsafe fn d_ac_py_execute_state_demo_in_jump(this: usize) {
    let phase = crate::game::layouts::DaPlBase::at(this as usize).unk_1458();
    if phase == 0 {
        if crate::game::layouts::DaPlBase::at(this as usize).unk_145c() == 0
            && platform::call2(
                W98_FUN_8005D090,
                platform::read_u32(SDA_59EC_PTR),
                (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as u32,
            ) != 0
        {
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_145c(0x1E);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(phase + 1);
        }
    } else if phase == 1 {
        if crate::game::layouts::DaPlBase::at(this as usize).unk_145c() == 0 {
            platform::call1(W98_FUN_8005D0D0, platform::read_u32(SDA_59EC_PTR));
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_145c(0x5F);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(phase + 1);
            let stage = platform::read_u32(SDA_54B8_OBJECT) as usize;
            let mode = crate::game::layouts::DScStage::at(stage).unk_120c() as i8;
            if (mode == 3 || mode == 5 || mode == 7)
                && crate::game::layouts::DScStage::at(stage).unk_120d() == 0x25
            {
                vcall60_2(this, 0x434, 0x18, 0);
            }
        }
    } else if phase == 2 {
        platform::call1(W98_FUN_8004C560, this as u32);
        platform::call1(W98_FUN_8006CD50, this as u32);
        platform::call1(W98_FUN_8006CD40, this as u32);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(W98_R2_5928_ZERO) {
            platform::call1(W98_FUN_8004E1A0, this as u32);
            vcall60_2(this, 0x294, G_80375CAC as u32, 0);
        }
    }
}

/// Applies vector entry 56 and reports the sequence hand-over.
///
/// Applies entry 56 with id `0x38`, clears action `0xBB`, writes a `0x1E`-frame
/// timer to `+0x145C`, clears `+0x348`, sets `+0x102` to `0x8000` and copies the
/// actor's `+0xAC` position into the `r13-0x5770` manager.
///
/// # Original
/// - Ghidra: `FUN_8013EF50` at `0x8013EF50` (132 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoInVine()`
/// - Evidence: `work/ghidra/main-gb/export/8013ef50_FUN_8013ef50.c`
///
/// # Arguments
/// * `this` - actor handing over.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three stores, one action clear, one vector call and one position copy.
///
/// # Safety
/// `+0x2A64` must hold the ride object and `r13-0x5770` the live manager.
///
/// # Confidence
/// high - every constant and call is literal.
pub unsafe fn d_ac_py_initialize_state_demo_in_vine(this: usize) {
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let zero = read_f32(W98_R2_5928_ZERO);
    vcall_f64_f64_f64_u32(
        ride,
        0x5C,
        read_f32(W98_VEC56_8037106C) as f64,
        zero as f64,
        zero as f64,
        0x38,
    );
    platform::call2(W98_FUN_80056CB0, this as u32, 0xBB);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_145c(0x1E);
    crate::game::layouts::DActor::at(this as usize).set_facing(0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x8000 as u16) as i16);
    platform::call2(
        W98_FUN_800A7690,
        platform::read_u32(SDA_5770_OBJECT),
        (this + 0xAC) as u32,
    );
}

/// Places the actor on the contact point and binds the partner record.
///
/// After [`wm_landing_gate_passed`], snaps the actor's `+0xB0` height to an
/// integer, queries the contact table through `0x800CFEA0` with the partner's
/// `+0xAC` X and `1.0 + snapped` Y, and - when the contact exists and the two
/// follow-up queries allow it - writes `+0x3F8`, `+0x100C`, `+0x3FC..+0x404` and
/// `+0x1548`, binds `0x80376730` through `0x8004E290` and posts `0x8035421C`.
///
/// # Original
/// - Ghidra: `FUN_8013F1C0` at `0x8013F1C0` (388 bytes)
/// - Symbol: `dAcPy_c::setDoorDemo(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8013f1c0_FUN_8013f1c0.c`
///
/// # Arguments
/// * `this` - actor being placed.
/// * `param_2` - four-word partner record; word `0` becomes the `+0x100C` link,
///   the float at `+0xAC` the contact X and the halfword at `+8` the variant.
///
/// # Returns
/// `1` when the placement ran, `0` otherwise.
///
/// # Side effects
/// Up to six field writes, three collision queries and two posts.
///
/// # Safety
/// `param_2` must be a readable record with id, position and variant; the
/// `r13-0x56C0`/`r13-0x54B8`/`r13-0x59EC` globals must be live.
///
/// # Confidence
/// medium - every store and query is literal; the export prints
/// `FUN_8013F100()` without its argument, and `this` is forwarded.
pub unsafe fn d_ac_py_set_door_demo(this: usize, param_2: usize) -> u32 {
    if wm_landing_gate_passed(this) == 0 {
        return 0;
    }
    let height = crate::game::layouts::DBaseActor::at(this as usize).pos().y() as i32;
    let contact_x = DBaseActor::at(param_2).pos().x();
    let contact_z = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
    let snapped = w98_s32_to_f64(height as u32) as f32;
    let stage = platform::read_u32(SDA_54B8_OBJECT) as usize;
    let mut entry = crate::platform::GuestLocal::<u32>::new( 0u32);
    if w98_call_f64x2_u32x3(
        W98_FUN_800CFEA0,
        contact_x as f64,
        (read_f32(W98_R2_58FC_ONE) + snapped) as f64,
        platform::read_u32(W93_SDA_56C0_OBJECT),
        crate::game::layouts::DScStage::at(stage).unk_120e() as u32,
        ((entry.as_mut_ptr() as *mut u32)) as u32,
    ) == 0
    {
        return 0;
    }
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_3f8(*entry);
    if platform::call3(
        W98_FUN_800CFDE0,
        platform::read_u32(W93_SDA_56C0_OBJECT),
        crate::game::layouts::DScStage::at(stage).unk_120e() as u32,
        *entry & 0xFF,
    ) != 0
    {
        return 0;
    }
    let global_player = platform::read_u32(SDA_59EC_PTR) as usize;
    if DaPyDemoMng::at(global_player).unk_5c() != 0 {
        return 0;
    }
    platform::call4(
        W98_FUN_800CFCA0,
        platform::read_u32(W93_SDA_56C0_OBJECT),
        crate::game::layouts::DScStage::at(stage).unk_120e() as u32,
        *entry & 0xFF,
        5,
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_100c(FBase::at(param_2).id());
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_3fc(contact_x);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_400(snapped);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_404(f32::from_bits(contact_z));
    crate::game::layouts::DAcPy::at(this as usize).set_unk_1548(0);
    if FBase::at(param_2).profile_name().wrapping_sub(0xE7) < 2 {
        crate::game::layouts::DAcPy::at(this as usize).set_unk_1548(1);
    }
    platform::call3(W98_FUN_8004E290, this as u32, W98_DATA_80376730 as u32, 0);
    vcall60_2(this, 0x294, G_8035421C as u32, 0);
    1
}

/// Seeds the partner ride: phase `0`, yaw step `64.0` and vector entry 0.
///
/// Resets `+0x1458` and the six motion words, derives a yaw step from the
/// `r13-0x59EC` counter (`64.0 * counter`), applies `2800.0` or `-2000.0` on top
/// of it through the actor's `+0x428` slot, applies vector entry 0 with id `0`,
/// clears `+0x100`, runs `0x8004E050` when `r13-0x59E0 == 1` and marks the
/// partner's `+0x5CC` as `1`.
///
/// # Original
/// - Ghidra: `FUN_8013F350` at `0x8013F350` (360 bytes)
/// - Symbol: `dAcPy_c::initializeState_DemoOutDoor()`
/// - Evidence: `work/ghidra/main-gb/export/8013f350_FUN_8013f350.c`
///
/// # Arguments
/// * `this` - actor starting the partner ride.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven field writes, one counter bump, two slot calls and up to three helper
/// calls.
///
/// # Safety
/// `+0x2A64` must hold the ride object and the `r13-0x59EC`/`r13-0x59E0`
/// globals must be live.
///
/// # Confidence
/// medium - the counter derivation and both offsets are literal; the export
/// prints `FUN_80162D00()` without its argument and the `+0x100C` link is
/// forwarded there.
pub unsafe fn d_ac_py_initialize_state_demo_out_door(this: usize) {
    if wm_find_actor_state_one(this) != 0 {
        d_ac_py_release_carry_actor(this);
    }
    let zero = platform::read_u32(W98_R2_5928_ZERO);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed_target(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    let global_player = platform::read_u32(SDA_59EC_PTR) as usize;
    let counter = DaPyDemoMng::at(global_player).unk_88();
    DaPyDemoMng::at(global_player).set_unk_88(counter.wrapping_add(1));
    let yaw = read_f32(W98_R2_5764_64) * w98_s32_to_f64(counter) as f32;
    if crate::game::layouts::DActor::at(this as usize).layer() == 0 {
        vcall60_f64(this, 0x428, (read_f32(W98_R2_5704_2800) + yaw) as f64);
    } else {
        vcall60_f64(this, 0x428, (read_f32(W98_R2_5700_NEG2000) + yaw) as f64);
    }
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    // observed: `lfs f3,-0x5928(r2)` (0.0) is loaded for the `+0x5C` call too.
    let ride_vtable = platform::read_u32(ride);
    let ride_entry = platform::read_u32(ride_vtable.wrapping_add(0x5C) as usize) as usize;
    platform::call_registers(
        ride_entry,
        &[ride as u32, 0],
        &[
            read_f32(W98_VEC0) as f64,
            RecW98Vec0::at(W98_VEC0).unk_4() as f64,
            f32::from_bits(zero) as f64,
        ],
    )
    .expect("+0x5C call");
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0) as i16);
    if platform::read_u32(SDA_59E0_WORD) == 1 {
        platform::call1(W98_FUN_8004E050, this as u32);
    }
    // observed 0x8013F464..0x8013F47C: `+0x3FC`, `+0x400` and 0.0 are stored
    // to the original's `r1+0x20`, `r1+0xC` and `r1+0x1C` (never read back).
    let spill = |offset: u32, value: u32| {
        let slot = platform::GuestLocal::at_frame(offset, value);
        let _ = slot.as_ptr();
    };
    spill(0x20, platform::read_u32(this + 0x3FC));
    spill(0xC, platform::read_u32(this + 0x400));
    spill(0x1C, zero);
    if crate::game::layouts::DaPlBase::at(this as usize).unk_100c() != 0 {
        // observed: the export drops the repeated link argument here.
        let linked = platform::call1(W98_FUN_80162D00, crate::game::layouts::DaPlBase::at(this as usize).unk_100c()) as usize;
        if linked != 0 && PlUnk100c::at(linked).unk_5cc() == 0 {
            PlUnk100c::at(linked).set_unk_5cc(1);
        }
    }
}

/// Starts the distance-driven approach: yaw rate from the X offset.
///
/// Stores timer `10` in `+0x145C`, divides the absolute X distance to `+0x3FC`
/// by `10.0` and clamps it to `1.0`, stores it in `+0x10C`, sets phase `1` and
/// applies `2.0 * rate` (clamped up to `2.0`) through slot `+0x5C` with id `2`.
///
/// # Original
/// - Ghidra: `FUN_8013F570` at `0x8013F570` (172 bytes)
/// - Symbol: `dAcPy_c::initDemoOutDoor_MoveCenter()`
/// - Evidence: `work/ghidra/main-gb/export/8013f570_FUN_8013f570.c`
///
/// # Arguments
/// * `this` - actor starting the approach.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x145C`, `+0x10C`, `+0x1458`; one virtual call.
///
/// # Safety
/// `+0x2A64` must hold the ride object.
///
/// # Confidence
/// medium - the divisor is printed as `4503601774854154.0 - bias`, which is
/// exactly `10.0`, and both clamps are literal; the clamp order makes the
/// forwarded value always `2.0`, which is kept as printed.
pub unsafe fn d_ac_py_init_demo_out_door_move_center(this: usize) {
    // observed: the export prints the divisor as `4503601774854154.0` minus the
    // `r2-0x58E0` bias double, which is exactly `10.0`.
    let rate = (crate::game::layouts::DBaseActor::at(this as usize).pos().x() - crate::game::layouts::DaPlBase::at(this as usize).unk_3fc()).abs() / 10.0;
    let rate = if read_f32(W98_R2_58FC_ONE) < rate {
        read_f32(W98_R2_58FC_ONE)
    } else {
        rate
    };
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_145c(10);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(rate);
    let floor = read_f32(W98_R2_5918_TWO);
    let mut value = floor * rate;
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(1);
    if value < floor {
        value = floor;
    }
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        ride,
        0x5C,
        value as f64,
        read_f32(W98_R2_5928_ZERO) as f64,
        read_f32(W98_R2_5928_ZERO) as f64,
        2,
    );
}

/// Advances the sequence to phase `2` and applies vector entry 133.
///
/// Writes timer `0x1E` to `+0x145C` and phase `2` to `+0x1458`, applies vector
/// entry 133 with id `0x85`, and refreshes the ride through [`d_ac_py_end_power_up_effect`].
///
/// # Original
/// - Ghidra: `FUN_8013F6E0` at `0x8013F6E0` (108 bytes)
/// - Symbol: `dAcPy_c::initDemoOutDoor_MoveInter()`
/// - Evidence: `work/ghidra/main-gb/export/8013f6e0_FUN_8013f6e0.c`
///
/// # Arguments
/// * `this` - actor advancing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two stores, one virtual call and one refresh call.
///
/// # Safety
/// `+0x2A64` must hold the ride object.
///
/// # Confidence
/// high - both stores, the vector id and the refresh call are literal.
pub unsafe fn d_ac_py_init_demo_out_door_move_inter(this: usize) {
    let zero = read_f32(W98_R2_5928_ZERO);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_145c(0x1E);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(2);
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        ride,
        0x5C,
        read_f32(W98_VEC133_80371408) as f64,
        RecW98Vec13380371408::at(W98_VEC133_80371408).unk_4() as f64,
        zero as f64,
        0x85,
    );
    d_ac_py_end_power_up_effect(this);
}

/// Enters ride state `3` and selects vector entry 31 or 32 by `+0x100`.
///
/// Writes state `3` and clears `+0x2061`. When the halfword at `+0x100` is
/// below `0x1801` it applies vector entry 31 with id `0x1F`, otherwise entry 32
/// with id `0x20`. It then clears the ride object's `+0x84` offset with `0.0`
/// and caches the facing angle exactly like [`d_ac_py_set_init_swim_action_fire_ball`].
///
/// # Original
/// - Ghidra: `FUN_80131790` at `0x80131790` (220 bytes)
/// - Symbol: `dAcPy_c::setSwimAction_FireBall()`
/// - Evidence: `work/ghidra/main-gb/export/80131790_FUN_80131790.c`
///
/// # Arguments
/// * `this` - actor entering the ride.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4`, `+0x2061`, `+0x102` and `+0x27CC`; three virtual calls.
///
/// # Safety
/// `this + 0x2A64` must hold the ride object with the `+0x5C`/`+0x84` slots.
///
/// # Confidence
/// high - the `0x1801` threshold, both vector ids and the three calls are
/// literal; the meaning of `+0x100` (a variant/height selector) is inferred.
pub unsafe fn d_ac_py_set_swim_action_fire_ball(this: usize) {
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(3);
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2061(0);
    let ride = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let zero = read_f32(W98_R2_5928_ZERO) as f64;
    if ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16 as i32) < 0x1801 {
        vcall_f64_f64_f64_u32(
            ride,
            0x5C,
            read_f32(W98_VEC31_80370F40) as f64,
            RecW98Vec3180370f40::at(W98_VEC31_80370F40).unk_4() as f64,
            zero,
            0x1F,
        );
    } else {
        vcall_f64_f64_f64_u32(
            ride,
            0x5C,
            read_f32(W98_VEC32_80370F4C) as f64,
            RecW98Vec3280370f4c::at(W98_VEC32_80370F4C).unk_4() as f64,
            zero,
            0x20,
        );
    }
    vcall_f64(ride, 0x84, zero);
    let facing = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    let angle = vcall60_1(this, 0x444, facing);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
    crate::game::layouts::DAcPy::at(this as usize).set_unk_27cc(crate::game::layouts::DActor::at(this as usize).facing());
}

/// Hands the attached partner to a ground probe and re-forwards the update.
///
/// # Original
/// - Ghidra: `FUN_80144110` at `0x80144110` (368 bytes)
/// - Symbol: `dAcPy_c::setPressBgDamage(int, int)`
/// - Evidence: `work/ghidra/main-gb/export/80144110_FUN_80144110.c`
///
/// # Arguments
/// * `object` - player.
/// * `arg2` - first argument of the partner's `+0x60` vtable `+0x118` slot and
///   of the default dispatcher.
/// * `arg3` - `0` selects the detach path; any other value runs the partner
///   snap.
///
/// # Returns
/// `0` on every partner path, otherwise the result of `0x800564F0`.
///
/// # Side effects
/// May move the attached partner onto the probed ground height, then always
/// re-binds the partner through `0x8012E510`.
///
/// # Safety
/// `object` and the partner returned by `0x8012DBE0` must be live and
/// `0x80142510(object, +0x1090, 0)` must return a readable table entry.
///
/// # Confidence
/// medium - every branch and store is literal; `0x8012DBE0` appears both with
/// and without the `object` argument, and the `+0x1C` word is converted through
/// the signed `0x43300000` idiom (see [`signed_to_double`]).
pub unsafe fn d_ac_py_set_press_bg_damage(object: usize, arg2: u32, arg3: u32) -> u32 {
    let partner = platform::call1(FUN_8012DBE0, object as u32) as usize;
    if partner != 0 {
        if arg3 == 0 {
            let detached = platform::call1(FUN_8012DBE0, object as u32) as usize;
            platform::call2(FUN_8012E510, object as u32, detached as u32);
            return 0;
        }
        if crate::game::layouts::DaPlBase::at(object as usize).powerup() != 3
            && DaPlBase::at(partner).powerup() != 3
        {
            let mut position = crate::platform::GuestLocal::new( [
                DBaseActor::at(partner).pos().x(),
                DBaseActor::at(partner).pos().y(),
                DBaseActor::at(partner).pos().z(),
            ]);
            let mut probed = crate::platform::GuestLocal::<f32>::new( 0.0f32);
            if platform::call4(
                FUN_80075CA0,
                position.as_mut_ptr() as u32,
                ((probed.as_mut_ptr() as *mut f32)) as u32,
                crate::game::layouts::DActor::at(object as usize).layer() as u32,
                crate::game::layouts::DaPlBase::at(object as usize).unk_1035() as u32,
            ) != 0
            {
                let entry = platform::call3(
                    W101_FUN_80142510,
                    object as u32,
                    crate::game::layouts::DaPlBase::at(object as usize).powerup(),
                    0,
                ) as usize;
                let diff =
                    signed_to_double((DAcPyCEntry::at(entry).unk_1c()) as i32, R2_58E0_BIAS) as f32;
                position[1] = (*probed - diff / read_f32(R2_58E8_4096))
                    - read_f32(R2_5918_TWO);
                DBaseActor::at(partner).pos().set_x(position[0]);
                DBaseActor::at(partner).pos().set_y(position[1]);
                DBaseActor::at(partner).pos().set_z(position[2]);
            }
            platform::call2(FUN_8012E510, object as u32, partner as u32);
            return 0;
        }
        vcall60_2(partner, 0x118, arg2, arg3);
    }
    platform::call3(W101_FUN_800564F0, object as u32, arg2, arg3)
}

/// `dAcPy_c`'s constructor.
///
/// # Original
/// - Ghidra: `FUN_801442B0` at `0x801442B0` (1,000 bytes)
/// - Symbol: `dAcPy_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/801442b0_FUN_801442b0.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); `r3` is moved to `r30` at entry and used as
///   the object, and the trailing `bl` at `+0x3D4` is the epilogue.
///
/// # Arguments
/// * `this` - storage allocated by [`d_ac_py_c_class_init`], the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800460D0` (base constructor), installs the two vtables, builds the
/// eighteen embedded records, initialises the `+0x2A60` controller, stores the
/// per-player variant words from `0x80354E50..0x80354E80` and binds the player
/// slot through `0x8005F8C0`.
///
/// # Safety
/// `this` must be `0x2D08` writable bytes; the archive/controller helpers and
/// every vtable target must be valid.
///
/// # Confidence
/// medium - every offset and store is literal; Ghidra prints the constructor
/// with no parameter because the register is only moved, never changed.
pub unsafe fn d_ac_py_ctor(this: usize) {
    let object = this;
    // observed: `this` is still in r3 at `bl 0x800460D0` (0x801442C8).
    platform::call1(FUN_800460D0, object as u32);
    platform::write_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR, W101_VTABLE_80325420 as u32);
    DAcPy::at(object as usize).set_unk_14fc(W101_VTABLE_80325878 as u32);
    DAcPy::at(object as usize).set_unk_1508(0);
    w101_init_record(object + 0x1570, VTABLE_80329958);
    w101_init_record(object + 0x1698, VTABLE_80329958);
    w101_init_record(object + 0x17D4, VTABLE_80329958);
    w101_init_record_plain(object + crate::game::layouts::DAcPy::OFFSET_UNK_18FC, W94_DATA_80308A80);
    w101_init_record(object + 0x1A28, VTABLE_80329958);
    w101_init_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_1B50, VTABLE_80329958);
    w101_init_record(object + 0x1CA0, VTABLE_80329958);
    w101_init_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_1DF8, VTABLE_80329958);
    w101_init_record(object + 0x1F20, VTABLE_80329958);
    w101_init_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_2074, VTABLE_80329958);
    w101_init_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_219C, VTABLE_80329958);
    w101_init_record(object + 0x22C4, VTABLE_80329958);
    w101_init_record(object + 0x23EC, VTABLE_80329958);
    w101_init_record_plain(object + crate::game::layouts::DAcPy::OFFSET_UNK_2538, W94_DATA_80308A80);
    w101_init_record_plain(object + crate::game::layouts::DAcPy::OFFSET_UNK_264C, W94_DATA_80308A80);
    w101_init_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_2804, W101_VTABLE_80310ED8);
    w101_init_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_292C, W101_VTABLE_80310ED8);
    let variant = FBase::at(object).params() & 0xF;
    let handle = platform::call1(W101_FUN_8005FBE0, variant);
    platform::call2(W101_FUN_800D6CC0, (object + crate::game::layouts::DAcPy::OFFSET_UNK_2A60) as u32, handle);
    w101_init_record_plain(object + 0x2A94, W94_DATA_80308A80);
    platform::call1(W101_FUN_800D81E0, (object + 0x2BA8) as u32);
    platform::call1(W101_FUN_800D70A0, (object + crate::game::layouts::DAcPy::OFFSET_UNK_2CE8) as u32);
    platform::call2(W101_FUN_800646E0, object as u32, 1);
    DActor::at(object as usize).set_exec_stop_mask(2);
    DaPlBase::at(object as usize).set_model_mng((object + crate::game::layouts::DAcPy::OFFSET_UNK_2A60) as u32);
    platform::write_u32(
        DAcPy::at(object as usize).model() as usize + 0x20,
        object as u32,
    );
    DActor::at(object as usize).set_owner_player((variant as u8) as i8);
    // observed: `0x80354E50..0x80354E8F` are word tables (`lwzx`/`stwx` with
    // `index << 2`).
    let slot = platform::read_u32(W101_TBL_80354E60 + variant as usize * 4) as usize;
    DaPlBase::at(object as usize).set_unk_14d4(platform::read_u32(W101_TBL_80354E60 + variant as usize * 4));
    DaPlBase::at(object as usize).set_powerup(platform::read_u32(W101_TBL_80354E70 + slot * 4));
    DAcPy::at(object as usize).set_unk_14d8(0);
    if platform::read_u32(W101_TBL_80354E80 + slot * 4) & 8 != 0 {
        DAcPy::at(object as usize).set_unk_14d8(1);
        platform::write_u8(
            platform::read_u32(W101_SDA_5704) as usize + 0x6C,
            1,
        );
        DaPlBase::at(object as usize).set_unk_14d4(3);
        let player = (DActor::at(object as usize).owner_player() as u8) as i8 as i32 as usize;
        DaPlBase::at(object as usize).set_powerup(platform::read_u32(W101_SDA_59BC));
        platform::write_u32(W101_TBL_80354E50 + player * 4, 0);
        let special = platform::read_u32(W101_TBL_80354E60 + player * 4) as usize;
        let flags = platform::read_u32(W101_TBL_80354E80 + special * 4) & !8;
        platform::write_u32(W101_TBL_80354E80 + special * 4, flags);
    }
    platform::call2(
        W101_FUN_8005F8C0,
        (DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
        object as u32,
    );
    DaPlBase::at(object).set_unk_1036((DActor::at(object as usize).owner_player() as u8));
}

/// `dAcPy_c`'s destructor.
///
/// # Original
/// - Ghidra: `FUN_801446E0` at `0x801446E0` (956 bytes)
/// - Symbol: `dAcPy_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/801446e0_FUN_801446e0.c`
///
/// # Arguments
/// * `object` - object returned by [`d_ac_py_c_class_init`]; `0` is accepted.
/// * `free_object` - when positive, the storage is released through
///   `0x80162920`.
///
/// # Returns
/// `object`, so the export can be used as a deleting destructor.
///
/// # Side effects
/// Restores the `0x80325420` vtable, unbinds the player slot, releases the
/// `+0x2A60` controller and every embedded record, then optionally frees the
/// object.
///
/// # Safety
/// `object` must be null or a live map object built by [`d_ac_py_ctor`].
///
/// # Confidence
/// high - every vtable word, record offset and release call is literal. The
/// `address != 0` tests on `object + constant` are Ghidra's null checks on the
/// computed address; they are always true for a live object.
pub unsafe fn d_ac_py_dtor(object: usize, free_object: i32) -> usize {
    if object != 0 {
        platform::write_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR, W101_VTABLE_80325420 as u32);
        platform::call2(
            W101_FUN_8005F8C0,
            DActor::at(object as usize).owner_player() as i32 as u32,
            0,
        );
        w101_release_record(object + 0x2BBC);
        w101_release_record_plain(object + 0x2A94);
        platform::call2(W101_FUN_800D6E00, (object + crate::game::layouts::DAcPy::OFFSET_UNK_2A60) as u32, 0xFFFF_FFFF);
        w101_release_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_292C);
        w101_release_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_2804);
        w101_release_record_plain(object + crate::game::layouts::DAcPy::OFFSET_UNK_264C);
        w101_release_record_plain(object + crate::game::layouts::DAcPy::OFFSET_UNK_2538);
        w101_release_record(object + 0x23EC);
        w101_release_record(object + 0x22C4);
        w101_release_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_219C);
        w101_release_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_2074);
        w101_release_record(object + 0x1F20);
        w101_release_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_1DF8);
        w101_release_record(object + 0x1CA0);
        w101_release_record(object + crate::game::layouts::DAcPy::OFFSET_UNK_1B50);
        w101_release_record(object + 0x1A28);
        w101_release_record_plain(object + crate::game::layouts::DAcPy::OFFSET_UNK_18FC);
        w101_release_record(object + 0x17D4);
        w101_release_record(object + 0x1698);
        w101_release_record(object + 0x1570);
        platform::call2(W101_FUN_800467C0, object as u32, 0);
        if free_object > 0 {
            platform::call1(W92_FUN_80162920, object as u32);
        }
    }
    object
}

/// Copies this player's map state into the shared per-player tables.
///
/// # Original
/// - Ghidra: `FUN_80144B20` at `0x80144B20` (552 bytes)
/// - Symbol: `dAcPy_c::setSceneChangeInfo()`
/// - Evidence: `work/ghidra/main-gb/export/80144b20_FUN_80144b20.c`
///
/// # Arguments
/// * `object` - player (or map object) whose `+0x38D` byte is
///   the player slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80354E50..0x80354E80` and the two `r13 - 0x59D0`/`r13 - 0x59C8`
/// halfword arrays; may post sound `0xC5` through `0x80056C70`.
///
/// # Safety
/// `object` must be live and `+0x60` must hold a readable vtable.
///
/// # Confidence
/// medium - every branch is literal; `0x80056E30` is shown without arguments
/// although its result is dereferenced, and `0x80144D50` supplies the mode.
pub unsafe fn d_ac_py_set_scene_change_info(object: usize) {
    let busy = vcall60_0(object, 0xE0);
    if busy == 0 {
        let mut state = crate::game::layouts::DaPlBase::at(object as usize).powerup();
        let mut flags = 0u32;
        let mode = sc_stage_get_exit_mode();
        if mode == 3 {
            let mut test = platform::call2(FUN_80056CF0, object as u32, 0x55);
            if test == 0 || platform::call1(W101_FUN_80138750, object as u32) != 0 {
                test = platform::call2(FUN_80056CF0, object as u32, 0x53);
                if test == 0 {
                    test = platform::call2(FUN_80056CF0, object as u32, 4);
                    if test != 0 {
                        state = 0;
                        flags = 4;
                    }
                } else {
                    flags = 4;
                }
            }
            let partner = platform::call1(FUN_80139950, object as u32) as usize;
            if partner != 0 {
                let word = DaYoshi::at(partner).unk_1564();
                flags = 2;
                // observed: `r3` is still the partner at `bl 0x80056E30`.
                let controller = platform::call1(FUN_80056E30, partner as u32) as usize;
                platform::call3(
                    W101_FUN_8005FC20,
                    (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as u32,
                    DPyMdlBase::at(controller).unk_24c() & 0xFF,
                    word,
                );
                platform::call2(FUN_80056C70, object as u32, 0xC5);
            }
        } else if mode == 2 {
            // observed: `extsb` of the player byte, then word tables
            // (`lwzx` with `player << 2`).
            let player = (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as usize;
            let slot = platform::read_u32(W101_TBL_80354E60 + player * 4) as usize;
            state = platform::read_u32(W101_TBL_80354E70 + slot * 4);
            flags = platform::read_u32(W101_TBL_80354E80 + slot * 4);
        } else if mode == 1 {
            state = 0;
        }
        let player = (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as usize;
        let slot = platform::read_u32(W101_TBL_80354E60 + player * 4) as usize;
        platform::write_u32(W101_TBL_80354E50 + player * 4, 1);
        platform::write_u32(W101_TBL_80354E70 + slot * 4, state);
        platform::write_u32(W101_TBL_80354E80 + slot * 4, flags);
        platform::write_u16(
            W101_SDA_59D0 + player * 2,
            crate::game::layouts::DaPlBase::at(object as usize).unk_1070() as u16,
        );
        platform::write_u16(
            W101_SDA_59C8 + player * 2,
            // observed: `extsb` before the `sthx`.
            crate::game::layouts::DaPlBase::at(object as usize).unk_1081() as i8 as i16 as u16,
        );
    } else {
        let mode = sc_stage_get_exit_mode();
        if mode == 3 {
            let controller = platform::call1(
                W101_FUN_8005FB90,
                (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
            ) as usize;
            if controller != 0
                && platform::call2(FUN_80056CF0, controller as u32, 0x65) == 0
                && platform::call2(FUN_80056CF0, object as u32, 4) == 0
                && platform::call2(FUN_80056CF0, object as u32, 0xB6) == 0
            {
                platform::call2(
                    W101_FUN_8005F570,
                    crate::game::layouts::DaPlBase::at(object as usize).powerup(),
                    (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
                );
            }
        }
    }
}

/// Runs the base object's per-frame update with the map state temporarily
/// replaced by the partner's.
///
/// # Original
/// - Ghidra: `FUN_80145040` at `0x80145040` (84 bytes)
/// - Symbol: `dAcPy_c::preExecute()`
/// - Evidence: `work/ghidra/main-gb/export/80145040_FUN_80145040.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Temporarily copies `+0x38E` from the `0x80139950` partner, calls
/// `0x80046AB0(object)`, then restores the original byte.
///
/// # Safety
/// `object` must be live; the `0x80139950` probe must tolerate `object`.
///
/// # Confidence
/// medium - the save/restore and the call are literal, but Ghidra prints
/// `0x80139950` with no argument even though `object` is still in `r3`.
pub unsafe fn d_ac_py_pre_execute(object: usize) {
    let saved = crate::game::layouts::DActor::at(object as usize).exec_stop_mask();
    let partner = platform::call1(FUN_80139950, object as u32) as usize;
    if partner != 0 {
        crate::game::layouts::DActor::at(object as usize).set_exec_stop_mask(DActor::at(partner).exec_stop_mask());
    }
    platform::call1(FUN_80046AB0, object as u32);
    crate::game::layouts::DActor::at(object as usize).set_exec_stop_mask(saved);
}

/// Chooses the player's next action from the buttons and his state.
///
/// # Original
/// - Ghidra: `FUN_801451F0` at `0x801451F0` (584 bytes)
/// - Symbol: `dAcPy_c::selectAction()`
/// - Evidence: `work/ghidra/main-gb/export/801451f0_FUN_801451f0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing; one early return leaves the function after posting `0x803762B0`.
///
/// # Side effects
/// Drives the `+0x2A7C` idle counter, may clear bits `0x8B`/`0x8C`/`0xB`, may
/// post `0x803762B0` through the `+0x60` `+0x294` slot, call the `+0x404` slot
/// with `4.0`, or start the `0x80137550` timed state.
///
/// # Safety
/// `object`, `+0x60`, `+0x1464` and every gate callee must be live.
///
/// # Confidence
/// medium - the gate chain and every call are literal; the two virtual slots
/// are invoked through the `+0x60` vtable, which [`vcall60_f64`] reproduces.
pub unsafe fn d_ac_py_select_action(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0xB);
    if !(DBaseActor::at(object).forward_speed().abs() >= read_f32(R2_58FC_ONE)) {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_2a7c(0);
    } else {
        let counter = (DAcPy::at(object).unk_2a7c() as i32).wrapping_add(1);
        crate::game::layouts::DAcPy::at(object as usize).set_unk_2a7c((counter) as u32);
        if counter >= 0 {
            platform::call2(FUN_80056C70, object as u32, 0xB);
        }
    }
    let gate = platform::call2(FUN_80056CF0, object as u32, 7);
    if (gate == 0 || d_ac_py_set_spin_action_req(object) == 0)
        && platform::call1(FUN_8004DD00, object as u32) == 0
        && platform::call2(FUN_80056CF0, object as u32, 0x53) == 0
        && platform::call1(W101_FUN_80138F40, object as u32) == 0
    {
        if platform::call2(FUN_80056CF0, object as u32, 0x8B) == 0 {
            if platform::call2(FUN_80056CF0, object as u32, 0x8C) == 0 {
                if platform::call2(FUN_80056CF0, object as u32, 0x4B) != 0 {
                    let holder = vcall0(object + 0x1464, 0x28) as usize;
                    if vcall1(holder, 0x10, W93_DATA_803762B0 as u32) == 0 {
                        vcall60_2(object, 0x294, W93_DATA_803762B0 as u32, 0);
                        return;
                    }
                }
                if platform::call1(W101_FUN_80132440, object as u32) == 0
                    && platform::call1(W101_FUN_80133B60, object as u32) == 0
                    && platform::call1(W101_FUN_801341B0, object as u32) == 0
                    && platform::call1(W101_FUN_80134BC0, object as u32) == 0
                    && platform::call1(W101_FUN_801285D0, object as u32) == 0
                    && d_ac_py_set_spin_action_req(object) == 0
                    && platform::call1(W101_FUN_8012FA00, object as u32) == 0
                    && platform::call1(W101_FUN_8013BA80, object as u32) == 0
                {
                    platform::call1(W101_FUN_80136000, object as u32);
                }
            } else {
                platform::call2(FUN_80056CB0, object as u32, 0x8C);
                if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1 != 0 {
                    vcall60_f64(object, 0x404, read_f32(R2_5914_FOUR) as f64);
                }
            }
        } else {
            platform::call2(FUN_80056CB0, object as u32, 0x8B);
            platform::call3(W101_FUN_80137550, object as u32, 0x3C, 0);
        }
    }
}

/// Runs the jump/attack gate and the first two `+0x14A4` states.
///
/// Clears action `0x21`, and while action `0x1F` is set runs
/// [`d_ac_py_set_cc_at_spin_fall`]. When `+0x10D4` bit `0x4000` is set and `+0x10DC`'s is
/// clear, [`d_ac_py_set_water_in_effect`] posts the splash. If the actor is not in map state
/// `4` and [`wm_find_selected_actor`] finds no target, `0x80375CAC` is posted
/// and the body returns. State `0` seeds `+0x118` (either through `0x8015F480`
/// or from `0x802F7820`), copies the `+0x3C4` word into `+0x114`, and on input
/// bit `0` runs the `0x43C` vtable slot with `7`, the `+0x390` veto, the
/// `0x444` heading slot and stream event `0x4C`, then clears/sets five actions
/// and seeds `+0x14A8 = 0x14`. State `1` runs the `0x200` turn step and waits
/// for `0x80057AD0`/the model.
///
/// # Original
/// - Ghidra: `FUN_80126A80` at `0x80126A80` (1,032 bytes)
/// - Symbol: `dAcPy_c::executeState_SpinHipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/80126a80_FUN_80126a80.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Many action-bit writes, one stream event, `+0x102`/`+0x114`/`+0x118`
//// `+0x14A4`/`+0x14A8` stores and up to three event posts on `+0x60`.
///
/// # Safety
/// `object` must be live with a readable `+0x60` vtable and `+0x2A64` model.
///
/// # Confidence
/// medium - the ladder, the slot calls and the stores are literal; the
/// `0x8015F480` easing call keeps the two operands the export shows.
pub unsafe fn d_ac_py_execute_state_spin_hip_attack(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0x21);
    let has_jump = platform::call2(FUN_80056CF0, object as u32, 0x1F) != 0;
    if has_jump {
        d_ac_py_set_cc_at_spin_fall(object);
    }
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (bits & 0x4000) != 0 && (crate::game::layouts::DaPlBase::at(object as usize).unk_10dc() & 0x4000) == 0 {
        d_ac_py_set_water_in_effect(object);
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) != 4 && wm_find_selected_actor(object) == 0 {
        vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
        return;
    }
    let state = crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32;
    if state == 0 {
        platform::call3(W102_FUN_80057F60, object as u32, 0x119, 0);
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4000) == 0 {
            call_f64_f64_u32(
                W102_FUN_8015F480,
                read_f32(W102_DAT_802F5740) as f64,
                read_f32(R2_5920_0_1) as f64,
                (object + 0x118) as u32,
            );
        } else {
            crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(read_f32(W102_R2_7820));
        }
        let record = vcall60_0(object, 0x3C4) as usize;
        crate::game::layouts::DBaseActor::at(object as usize).set_gravity(DAcPyCRecord::at(record).unk_0());
        platform::call2(FUN_80056C70, object as u32, 0xAA);
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x1_0000) != 0 {
            platform::call2(FUN_80056CB0, object as u32, 0xAA);
        }
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d8() & 0x4000_0000) != 0 {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5928_ZERO));
            crate::game::layouts::DAcPy::at(object as usize).set_unk_17c0(0x1000);
            crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & !1);
        }
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0
            && (crate::game::layouts::DaPlBase::at(object as usize).unk_10e0() & 0x4000_0000) == 0
        {
            vcall60_1(object, 0x43C, 7);
            platform::call3(W102_FUN_80057E70, object as u32, 0x11B, 0);
            if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d8() & 0x100) != 0 {
                vcall60_2(object, 0x294, W102_DAT_8035459C as u32, 2);
                return;
            }
            let saved_turn = crate::game::layouts::DAcPy::at(object as usize).unk_17c0();
            if vcall60_0(object, 0x390) != 0 {
                crate::game::layouts::DAcPy::at(object as usize).set_unk_17c0(saved_turn);
                return;
            }
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(1);
            let heading = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32);
            crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((heading as u16) as i16);
            let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
            vcall_f64_f64_f64_u32(
                model,
                0x5C,
                read_f32(W102_DAT_8037115C) as f64,
                RecW102Dat8037115c::at(W102_DAT_8037115C).unk_4() as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x4C,
            );
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a8(0x14);
            platform::call2(FUN_80056CB0, object as u32, 0x1F);
            platform::call2(FUN_80056CB0, object as u32, 0x2B);
            platform::call2(FUN_80056C70, object as u32, 0x9F);
            platform::call2(FUN_80056C70, object as u32, 0x20);
            platform::call2(FUN_80056C70, object as u32, 0x21);
            return;
        }
        if platform::call1(W102_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
            && (crate::game::layouts::DaPlBase::at(object as usize).unk_14a8() as i32) == 0
        {
            if (crate::game::layouts::DaPlBase::at(object as usize).unk_14ac() as i32) == 0 {
                crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(read_f32(W102_DAT_802F5720));
            }
            vcall60_2(object, 0x294, W102_DAT_80376230 as u32, 1);
            return;
        }
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x8000) == 0 {
            platform::call3(W102_FUN_8015F340, (object + 0x17C0) as u32, 0x2000, 0x400);
        } else {
            platform::call3(W102_FUN_8015F340, (object + 0x17C0) as u32, 0, 0x1000);
        }
        let turn = crate::game::layouts::DAcPy::at(object as usize).unk_17c0() as u16;
        crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((((crate::game::layouts::DBaseActor::at(object as usize).angle().y() as u16) as i16).wrapping_add(turn as i16) as u16) as i16);
        wm_spindown_effects(object);
        platform::call1(W102_FUN_8013D060, object as u32);
    } else if state == 1 {
        platform::call3(W102_FUN_8015F340, (object + 0x17C0) as u32, 0, 0x200);
        let turn = crate::game::layouts::DAcPy::at(object as usize).unk_17c0();
        crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((((crate::game::layouts::DBaseActor::at(object as usize).angle().y() as u16) as i16).wrapping_add(turn as i16) as u16) as i16);
        if platform::call1(W102_FUN_80057AD0, object as u32) != 0 {
            return;
        }
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        if (crate::game::layouts::DaPlBase::at(object as usize).unk_14a8() as i32) == 0
            || platform::call1(W102_FUN_80169020, (model + 0x28) as u32) != 0
            || crate::game::layouts::DBaseActor::at(object as usize).forward_speed().to_bits() != platform::read_u32(R2_5928_ZERO)
        {
            vcall60_2(object, 0x294, W102_DAT_80375C2C as u32, 1);
            return;
        }
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x22) != 0 {
        platform::call2(FUN_80056CB0, object as u32, 0x22);
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_x(f32::from_bits(crate::game::layouts::DaPlBase::at(object as usize).unk_14b0().to_bits()));
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(f32::from_bits(crate::game::layouts::DaPlBase::at(object as usize).unk_14b4().to_bits()));
    }
}

/// Chooses the step scale for the current `|+0x10C|` speed.
///
/// Reads the four thresholds `0x802F56F0..0x802F56F8` and returns the matching
/// entry of `0x802F56FC..0x802F5708`. When the `0x80057650` record's `+0x08`
/// is at or below the speed the top entry wins. The `+0x10D4` bits
/// `0x18000000` then add `3.628f` (`0x802F7838`), `0x10000000` alone supplies
/// `0x802F7834` (plus `0x802F5910` while below `+0x1144 - 4.0`), and both bits
/// supply `0x802F7830`. The result is scaled by `0x802F590C` when
/// `0x80056BD0` reports the actor is on the ground.
///
/// # Original
/// - Ghidra: `FUN_80127470` at `0x80127470` (308 bytes)
/// - Symbol: `dAcPy_c::getJumpSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/80127470_FUN_80127470.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// The selected step as a `double` (the export's `f1` result).
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be live; `+0x10C`, `+0x10D4`, `+0xB0` and `+0x1144` must be
/// readable.
///
/// # Confidence
/// medium - the threshold ladder and both multipliers are literal; the
/// `unaff_GQR0` block's `ldexpf` result is discarded.
pub unsafe fn d_ac_py_get_jump_speed(object: usize) -> f64 {
    let speed = crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs();
    let mut result = if speed < read_f32(W102_DAT_802F56F0) {
        read_f32(W102_DAT_802F56FC) as f64
    } else if speed < read_f32(W102_DAT_802F56F4) {
        read_f32(W102_DAT_802F5700) as f64
    } else if speed < read_f32(W102_DAT_802F56F8) {
        read_f32(W102_DAT_802F5704) as f64
    } else {
        read_f32(W102_DAT_802F5708) as f64
    };
    let magnitude = crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as f64;
    let record = platform::call1(W102_FUN_80057650, object as u32) as usize;
    if DAcPyCRecord::at(record).unk_8() as f64 <= magnitude {
        result = read_f32(W102_DAT_802F5708) as f64;
    }
    let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (bits & 0x1800_0000) == 0 {
        result = (read_f32(R2_7838_3_628) as f64 + result) as f32 as f64;
    } else if (bits & 0x1000_0000) == 0 {
        result = read_f32(W102_R2_7834) as f64;
        if crate::game::layouts::DBaseActor::at(object as usize).pos().y() < crate::game::layouts::DaPlBase::at(object as usize).unk_1144() - read_f32(R2_5914_FOUR) {
            result = (result + read_f32(W102_R2_5910) as f64) as f32 as f64;
        }
    } else {
        result = read_f32(W102_R2_7830) as f64;
    }
    if platform::call1(W102_FUN_80056BD0, object as u32) != 0 {
        result = (result * read_f32(W102_R2_590C) as f64) as f32 as f64;
    }
    result
}

/// Advances the jump/landing action ladder for `+0x1564` pose `2` or others.
///
/// With action `0x0C` set and the `0x3D4` slot clear, clears `0x0C` and posts
/// stream event `6`. Pose `2` posts event `0x0B` when the facing or
/// `+0x10D4` bit `1` changed; other poses run the `0x448` slot while action
/// `0x0D` is clear. Then `0x8004C4F0` and the `0x44C` slot run, action `0x2D`
/// clamps the falling speed by `|0x802F58F8 * +0xEC|` through `0x8015F480`,
/// and the final gate posts `0x80375CEC`/`0x80375D2C`, clears `+0x100`, and
/// either rewrites `+0x10C`, runs `0x8004CE00` and the stream table, or calls
/// [`hash_e2383350_326_d0003`].
///
/// # Original
/// - Ghidra: `FUN_80127B30` at `0x80127B30` (992 bytes)
/// - Symbol: `dAcPy_c::jumpExecAir()`
/// - Evidence: `work/ghidra/main-gb/export/80127b30_FUN_80127b30.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Action writes, three stream events, one `+0x100` store and up to two
/// `+0x394` posts.
///
/// # Safety
/// `object` must be live with a readable `+0x60` vtable and `+0x2A64` model.
///
/// # Confidence
/// medium - every guard and call is literal; the `0x8015F480` easing call keeps
/// the two operands the export shows.
pub unsafe fn d_ac_py_jump_exec_air(object: usize) {
    if platform::call2(FUN_80056CF0, object as u32, 0x0C) != 0 && vcall60_0(object, 0x3D4) == 0
    {
        platform::call2(FUN_80056CB0, object as u32, 0x0C);
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            model,
            0x5C,
            read_f32(W102_DAT_80370E14) as f64,
            read_f32(R2_5900_TEN) as f64,
            read_f32(R2_5928_ZERO) as f64,
            6,
        );
    }
    if (crate::game::layouts::DAcPy::at(object as usize).unk_1564() as i32) == 2 {
        if crate::game::layouts::DaPlBase::at(object).unk_14a4() == 1 {
            vcall60_0(object, 0x448);
            if crate::game::layouts::DActor::at(object).facing() != DAcPy::at(object).unk_27cc()
                || (crate::game::layouts::DaPlBase::at(object).flags_10d4() & 2) != 0
            {
                let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
                vcall_f64_f64_f64_u32(
                    model,
                    0x5C,
                    read_f32(W102_DAT_80370E50) as f64,
                    read_f32(R2_5928_ZERO) as f64,
                    (DPyMdlBase::at(model).unk_50() - read_f32(R2_58FC_ONE)) as f64,
                    0x0B,
                );
            }
        }
    } else if platform::call2(FUN_80056CF0, object as u32, 0x0D) == 0 {
        vcall60_0(object, 0x448);
    }
    platform::call1(W102_FUN_8004C4F0, object as u32);
    vcall60_0(object, 0x44C);
    if platform::call2(FUN_80056CF0, object as u32, 0x2D) != 0 {
        if crate::game::layouts::DBaseActor::at(object as usize).speed().y() < read_f32(R2_5928_ZERO) {
            let scale = read_f32(W102_R2_58F8);
            crate::game::layouts::DBaseActor::at(object as usize).set_gravity(read_f32(R2_5928_ZERO));
            let mut step = (scale * crate::game::layouts::DBaseActor::at(object as usize).speed().y()).abs() as f64;
            if step < read_f32(R2_5920_0_1) as f64 {
                step = read_f32(R2_5920_0_1) as f64;
            }
            if (read_f32(R2_58FC_ONE) as f64) < step {
                step = read_f32(R2_58FC_ONE) as f64;
            }
            call_f64_f64_u32(
                W102_FUN_8015F480,
                read_f32(R2_5928_ZERO) as f64,
                step,
                (object + 0xEC) as u32,
            );
        }
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0
        && platform::call1(W102_FUN_8004B290, object as u32) == 0
        && platform::call1(W102_FUN_80057AD0, object as u32) == 0
        && vcall60_0(object, 0x390) == 0
    {
        crate::game::layouts::DBaseActor::at(object as usize).angle().set_x((0) as i16);
        if platform::call2(FUN_80056CF0, object as u32, 0x0F) == 0 {
            if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) != 3
                && vcall60_0(object, 0x3C8) == 0
                && platform::call2(FUN_80056CF0, object as u32, 10) != 0
                && (crate::game::layouts::DaPlBase::at(object as usize).flags_10d8() & 0x20) != 0
            {
                vcall60_2(object, 0x294, W102_DAT_80375CEC as u32, 1);
                return;
            }
            if (platform::call2(FUN_80056CF0, object as u32, 0x10) != 0
                || (crate::game::layouts::DAcPy::at(object as usize).unk_1564() as i32) == 2)
                && platform::call2(W102_FUN_8005E7A0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0) == 0
            {
                crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(R2_5928_ZERO));
            }
            platform::call2(W102_FUN_8004CE00, object as u32, 0);
            if crate::game::layouts::DBaseActor::at(object as usize).forward_speed() == read_f32(R2_5928_ZERO) {
                if platform::call2(FUN_80056CF0, object as u32, 0x0D) == 0 {
                    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
                    if (crate::game::layouts::DAcPy::at(object as usize).unk_1564() as i32) == 0 {
                        vcall_f64_f64_f64_u32(
                            model,
                            0x5C,
                            read_f32(W102_DAT_80370E20) as f64,
                            RecW102Dat80370e20::at(W102_DAT_80370E20).unk_4() as f64,
                            read_f32(R2_5928_ZERO) as f64,
                            7,
                        );
                    } else {
                        vcall_f64_f64_f64_u32(
                            model,
                            0x5C,
                            read_f32(W102_DAT_80370E44) as f64,
                            RecW102Dat80370e44::at(W102_DAT_80370E44).unk_4() as f64,
                            read_f32(R2_5928_ZERO) as f64,
                            10,
                        );
                    }
                } else {
                    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
                    vcall_f64_f64_f64_u32(
                        model,
                        0x5C,
                        read_f32(W102_DAT_80371108) as f64,
                        read_f32(R2_5900_TEN) as f64,
                        read_f32(R2_5928_ZERO) as f64,
                        0x45,
                    );
                }
                vcall60_2(object, 0x294, W102_DAT_80375CEC as u32, 0);
            } else {
                hash_e2383350_326_d0003(object, 0);
            }
        } else {
            vcall60_2(object, 0x294, W102_DAT_80375D2C as u32, 2);
        }
    }
}

/// Picks the wall-slip reaction and the `+0x118` speed for the current pose.
///
/// Without `+0x10D4` bit `0` it requires `0x8005E6F0` to be clear and
/// [`d_ac_py_set_hip_attack_action`] to fail, then tracks the record returned by `0x8005E7A0`
/// (`+0x14AC` counts it, resetting on the same facing and posting
/// `0x80375CAC` after fifteen frames). [`d_ac_py_check_wall_slide_enable`] either accepts the
/// action (then `+0x118` comes from `0x802F58D4`/`0x802F58D8`,
/// [`wm_wallslip_effect`] runs and `+0x10C` is rewritten from the facing table)
/// or posts `0x80375CAC`. Bit `0` posts `0x80375C2C`, and a busy `0x8005E6F0`
/// posts `0x803761B0`.
///
/// # Original
/// - Ghidra: `FUN_80128980` at `0x80128980` (376 bytes)
/// - Symbol: `dAcPy_c::executeState_WallSlide()`
/// - Evidence: `work/ghidra/main-gb/export/80128980_FUN_80128980.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14AC`, `+0x118` and `+0x10C`; posts one `+0x394` event and one
/// wall-slip effect.
///
/// # Safety
/// `object` must be live; `+0xEA4` must be a live sub-controller.
///
/// # Confidence
/// medium - the ladder, the counter and the table reads are literal.
pub unsafe fn d_ac_py_execute_state_wall_slide(object: usize) {
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
        if platform::call1(W102_FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
            vcall60_2(object, 0x294, W102_DAT_803761B0 as u32, 0);
            return;
        }
        if d_ac_py_set_hip_attack_action(object) != 0 {
            return;
        }
        let mut record = crate::platform::GuestLocal::new( [0xFFFF_FFFFu32; 5]);
        let found = platform::call2(
            W102_FUN_8005E7A0,
            (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
            record.as_mut_ptr() as u32,
        );
        if found == 0 || record[0] == crate::game::layouts::DActor::at(object as usize).facing() as u32 {
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(0);
        } else {
            let count = (crate::game::layouts::DaPlBase::at(object as usize).unk_14ac() as i32) + 1;
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(count as u32);
            if count > 0x0E {
                vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
            }
        }
        if d_ac_py_check_wall_slide_enable(object, crate::game::layouts::DActor::at(object as usize).facing() as u32) == 0 {
            if platform::call1(W102_FUN_80056BD0, object as u32) == 0 {
                crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(read_f32(W102_R2_58D4));
            } else {
                crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(read_f32(W102_R2_58D8));
            }
            wm_wallslip_effect(object);
            crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(G_SIDE_TABLE_8042B840 + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4));
        } else {
            vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
        }
    } else {
        vcall60_2(object, 0x294, W102_DAT_80375C2C as u32, 0);
    }
}

/// Starts the wall-kick state and posts its record.
///
/// Stores `0x802F58CC * facing_scale` into `+0x10C` and `+0x110`, clears action
/// `0x96`, scales `0x802F58C8` by `0x802F590C` when `0x80056BD0` reports the
/// grand state, and posts the four-word record `{0x803089B0, scale, 0, 1}`
/// with event `0x80375C6C`. It then runs the `0x19` pose slot, posts sound
/// `0x108` and stores `0x10` at `+0x1569`.
///
/// # Original
/// - Ghidra: `FUN_80128D60` at `0x80128D60` (244 bytes)
/// - Symbol: `dAcPy_c::executeState_WallJump()`
/// - Evidence: `work/ghidra/main-gb/export/80128d60_FUN_80128d60.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two speed writes, one action clear, one event post, one pose call and one
/// sound post.
///
/// # Safety
/// `object` must be live with a readable `+0x60` vtable.
///
/// # Confidence
/// medium - every store and call is literal; the `unaff_GQR0` block's `ldexpf`
/// result is discarded.
pub unsafe fn d_ac_py_execute_state_wall_jump(object: usize) {
    let speed = read_f32(W102_R2_58CC)
        * read_f32(G_SIDE_TABLE_8042B840 + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4);
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(speed);
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(speed);
    platform::call2(FUN_80056C70, object as u32, 0x96);
    let mut scale = read_f32(W102_R2_58C8);
    if platform::call1(W102_FUN_80056BD0, object as u32) != 0 {
        // 0x80128DC0: fmuls f31,f31,f0
        scale = platform::fmuls(scale as f64, read_f32(W102_R2_590C) as f64);
    }
    // 0x80128DD4..0x80128DF0: the record is at r1+8 of this frame, and slot
    // +0x294 (changeState) keeps its address at +0x14A0: use the original's
    // own stack slot.
    let record = crate::platform::GuestLocal::at_frame(8, [
        W102_DAT_803089B0 as u32,
        scale.to_bits(),
        0,
        1,
    ]);
    vcall60_2(object, 0x294, W102_DAT_80375C6C as u32, record.as_ptr() as u32);
    vcall60_2(object, 0x434, 0x19, 0);
    platform::call3(W102_FUN_80057E70, object as u32, 0x108, 0);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_1569(0x10);
}

/// Toggles the two ground-contact effect records of the player.
///
/// On the first call (the `r13 - 0x5461` latch is clear) it reads the `0x0B`
/// and `0x0E` animation entries and builds the effect position from `+0xAC`,
/// `+0xB4` and `4.0 + 0.5 * (entry_b.y + entry_e.y)`. The colour record takes
/// its three words from `0x802F4E28` or, in map states `2`/`3`, from
/// `0x802F4E34`, indexed by the `0xE8` slot answer. With `arg == 1` and
/// `+0x2760` clear it submits the seven-argument record through `0x8008FBF0`
/// and latches `+0x2760`; otherwise it asks the `+0x2538` object's `0xB0` slot
/// to release the effect and clears `+0x2760`.
///
/// # Original
/// - Ghidra: `FUN_80129050` at `0x80129050` (416 bytes)
/// - Symbol: `dAcPy_c::setSpinJumpEffectSub(int)`
/// - Evidence: `work/ghidra/main-gb/export/80129050_FUN_80129050.c`
///
/// # Arguments
/// * `object` - player.
/// * `arg` - `1` submits the effect, any other value releases it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads two animation entries, may submit one effect record and toggles
/// `+0x2760`.
///
/// # Safety
/// `object` must be live; `+0x2A64` must be a model and `+0x2538` an effect
/// record with a readable vtable.
///
/// # Confidence
/// medium - the record layout and both branches are literal; the `+0x0B`
//// `+0x0E` entry roles are `// inferred:` from the two `0x800D5790` reads.
pub unsafe fn d_ac_py_set_spin_jump_effect_sub(object: usize, arg: u32) {
    if platform::read_u8(W102_SDA_5461) != 0 {
        return;
    }
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let mut entry_b = crate::platform::GuestLocal::new( [0.0f32; 4]);
    let mut entry_e = crate::platform::GuestLocal::new( [0.0f32; 4]);
    platform::call3(W102_FUN_800D5790, model as u32, entry_b.as_mut_ptr() as u32, 0x0B);
    // observed: 0x80129088 loads the model again.
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    platform::call3(W102_FUN_800D5790, model as u32, entry_e.as_mut_ptr() as u32, 0x0E);
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(object as usize).pos().x(),
        read_f32(R2_5914_FOUR) + (entry_e[1] + entry_b[1]) * read_f32(R2_591C_HALF),
        crate::game::layouts::DBaseActor::at(object as usize).pos().z(),
    ]);
    // observed: 0x801290C8 reads the state before the call.
    let table_state = crate::game::layouts::DaPlBase::at(object as usize).unk_14d4() as i32;
    let slot = vcall60_1(object, 0xE8, 0xFFFF_FFFF) & 0xFF;
    let base = if table_state < 2 || table_state > 3 {
        W102_DAT_802F4E28
    } else {
        W102_DAT_802F4E34
    };
    let value = read_f32(base + slot as usize * 4);
    let colour = crate::platform::GuestLocal::new( [value, value, value]);
    if arg == 1 {
        if (crate::game::layouts::DAcPy::at(object as usize).unk_2760() as i32) == 0 {
            platform::call7(
                W102_FUN_8008FBF0,
                (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as u32,
                (object + crate::game::layouts::DAcPy::OFFSET_UNK_2538) as u32,
                platform::read_u32(
                    W102_TBL_SDA_6318
                        + ((crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 5) as usize * 4,
                ),
                0,
                position.as_mut_ptr() as u32,
                0,
                colour.as_ptr() as u32,
            );
            crate::game::layouts::DAcPy::at(object as usize).set_unk_2760(1);
        }
    } else if (crate::game::layouts::DAcPy::at(object as usize).unk_2760() as i32) != 0
        && vcall4(
            object + crate::game::layouts::DAcPy::OFFSET_UNK_2538,
            0xB0,
            position.as_mut_ptr() as u32,
            0,
            colour.as_ptr() as u32,
        ) == 0
    {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_2760(0);
    }
}

/// Aborts the current action and raises the idle/water record.
///
/// Sets actions `0xBD`, `0x11`, `0x88` and `0x7F`, plus `0x7A` when
/// `+0x1540 == 1`, clears both action words `+0x10D8`/`+0x10D4`, emits the
/// `0x800D8BB0` render event `5`, runs pose slot `0x23`, posts stream event
/// `0x7F`, sets sub-controller modes `1` and `4`, copies the `0x444` heading
/// into `+0x102`, and seeds `+0x100`, `+0x14AC` and the `+0x2780` snapshot.
///
/// # Original
/// - Ghidra: `FUN_8012A210` at `0x8012A210` (348 bytes)
/// - Symbol: `dAcPy_c::initializeState_CannonJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a210_FUN_8012a210.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six action writes, two word clears, one render event, one stream event and
/// nine field stores.
///
/// # Safety
/// `object` must be live with a readable `+0x2A64` model.
///
/// # Confidence
/// high - every action, store and call is literal; only `0x801611C0`'s
/// internal formula is external.
pub unsafe fn d_ac_py_initialize_state_cannon_jump(object: usize) {
    platform::call2(FUN_80056C70, object as u32, 0xBD);
    platform::call2(FUN_80056C70, object as u32, 0x11);
    platform::call2(FUN_80056C70, object as u32, 0x88);
    platform::call2(FUN_80056C70, object as u32, 0x7F);
    if (crate::game::layouts::DAcPy::at(object as usize).unk_1540() as i32) == 1 {
        platform::call2(FUN_80056C70, object as u32, 0x7A);
    }
    crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d8(0);
    crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d4(0);
    platform::call5(
        W102_FUN_800D8BB0,
        platform::read_u32(SDA_5678_WORD),
        (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as u32,
        5,
        0,
        0,
    );
    vcall60_2(object, 0x434, 0x23, 0);
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        model,
        0x5C,
        read_f32(W102_DAT_803713C0) as f64,
        RecW102Dat803713c0::at(W102_DAT_803713C0).unk_4() as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x7F,
    );
    platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
    let heading = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((heading as u16) as i16);
    let pitch = w102_call_f64_f64_i16(
        W102_FUN_801611C0,
        crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).speed().y() as f64,
    );
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_x((0x4000u16.wrapping_sub(pitch as u16)) as i16);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(0);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_278c(crate::game::layouts::DaPlBase::at(object as usize).unk_14a0());
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2780(f32::from_bits(crate::game::layouts::DBaseActor::at(object as usize).pos().x().to_bits()));
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2784(f32::from_bits(crate::game::layouts::DBaseActor::at(object as usize).pos().y().to_bits()));
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2788(crate::game::layouts::DBaseActor::at(object as usize).pos().z().to_bits());
}

/// Drives the three-state `+0x14A4` grab/impact machine.
///
/// State `0` runs `0x800537A0`, refreshes `+0x114`/`+0x11C` from the snapshot
/// age `+0x278C`, measures the distance to the `+0x2780` snapshot with
/// `0x801C14C0` and, past `0x802F58D0`, runs the `0x430` slot; `+0x100` is
/// recomputed from `0x801611C0`, and either `0x80375CAC` is posted or stream
/// event `0x80` starts state `1`. State `1` runs `0x8004C480`, the `0x44C`
/// slot, `0x8004C450` and either falls back to state `0` or
/// [`d_ac_py_set_crouch_smoke_effect`] and stream event `0x81` into state `2`. State `2` waits on
/// `+0x10D4` bit `0` and posts `0x80375C2C` once the model finishes.
///
/// # Original
/// - Ghidra: `FUN_8012A430` at `0x8012A430` (972 bytes)
/// - Symbol: `dAcPy_c::executeState_CannonJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012a430_FUN_8012a430.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Many action writes, one distance measure, up to three stream events and one
/// `+0x394` post.
///
/// # Safety
/// `object` must be live with a readable `+0x2A64` model.
///
/// # Confidence
/// medium - the ladder, the snapshot arithmetic and the stores are literal;
/// `0x801C14C0` returns the vector length and `0x801611C0` returns the signed
/// halfword stored at `+0x100`.
pub unsafe fn d_ac_py_execute_state_cannon_jump(object: usize) {
    if platform::call2(FUN_80056CF0, object as u32, 0x8E) != 0 {
        platform::call2(FUN_80056C70, object as u32, 0x8D);
    }
    let state = crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32;
    if state == 0 {
        platform::call1(W102_FUN_800537A0, object as u32);
        if (crate::game::layouts::DAcPy::at(object as usize).unk_278c() as i32) == 0 {
            crate::game::layouts::DBaseActor::at(object as usize).set_gravity(read_f32(R2_58B4_NEG0_5));
            if crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() < read_f32(R2_58FC_ONE) {
                crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(R2_5928_ZERO));
            } else {
                crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W102_R2_58B0));
            }
        } else {
            let zero = platform::read_u32(R2_5928_ZERO);
            crate::game::layouts::DAcPy::at(object as usize).set_unk_278c(((crate::game::layouts::DAcPy::at(object as usize).unk_278c() as i32) - 1) as u32);
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(object as usize).set_gravity(f32::from_bits(zero));
        }
        let mut delta = crate::platform::GuestLocal::new( [
            crate::game::layouts::DAcPy::at(object as usize).unk_2780() - crate::game::layouts::DBaseActor::at(object as usize).pos().x(),
            crate::game::layouts::DAcPy::at(object as usize).unk_2784() - crate::game::layouts::DBaseActor::at(object as usize).pos().y(),
            read_f32(R2_5928_ZERO),
        ]);
        let distance = call_u32_f64(W102_FUN_801C14C0, delta.as_mut_ptr() as u32);
        if read_f32(W102_R2_58D0) as f64 <= distance {
            if platform::call2(FUN_80056CF0, object as u32, 0x8E) == 0 {
                platform::call2(FUN_80056CB0, object as u32, 0x7F);
            }
            vcall60_0(object, 0x430);
        }
        let pitch = w102_call_f64_f64_i16(
            W102_FUN_801611C0,
            crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as f64,
            crate::game::layouts::DBaseActor::at(object as usize).speed().y() as f64,
        );
        crate::game::layouts::DBaseActor::at(object as usize).angle().set_x((0x4000u16.wrapping_sub(pitch as u16)) as i16);
        let bits = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
        if (bits & 2) == 0 && (bits & 0x60) == 0 {
            if crate::game::layouts::DBaseActor::at(object as usize).speed().y() <= read_f32(R2_5928_ZERO)
                && crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() < read_f32(R2_5920_0_1)
            {
                vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
            }
            if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0 {
                let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
                vcall_f64_f64_f64_u32(
                    model,
                    0x5C,
                    read_f32(W102_DAT_803713CC) as f64,
                    RecW102Dat803713cc::at(W102_DAT_803713CC).unk_4() as f64,
                    read_f32(R2_5928_ZERO) as f64,
                    0x80,
                );
                crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(1);
                crate::game::layouts::DBaseActor::at(object as usize).angle().set_x((0) as i16);
                platform::call2(FUN_80056CB0, object as u32, 0xBD);
            }
        } else {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5928_ZERO));
            vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
        }
    } else if state == 1 {
        if crate::game::layouts::DBaseActor::at(object as usize).forward_speed().to_bits() != platform::read_u32(R2_5928_ZERO) {
            platform::call1(W102_FUN_800537A0, object as u32);
        }
        platform::call1(FUN_8004C480, object as u32);
        vcall60_0(object, 0x44C);
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(read_f32(R2_5928_ZERO));
        platform::call1(FUN_8004C450, object as u32);
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(0);
            let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
            vcall_f64_f64_f64_u32(
                model,
                0x5C,
                read_f32(W102_DAT_803713C0) as f64,
                RecW102Dat803713c0::at(W102_DAT_803713C0).unk_4() as f64,
                read_f32(R2_5928_ZERO) as f64,
                0x7F,
            );
        } else {
            d_ac_py_set_crouch_smoke_effect(object);
            if (read_f32(R2_58FC_ONE) <= crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs()
                || platform::call1(W102_FUN_80057AD0, object as u32) == 0)
                && crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() <= read_f32(R2_5920_0_1)
            {
                let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
                vcall_f64_f64_f64_u32(
                    model,
                    0x5C,
                    read_f32(W102_DAT_803713D8) as f64,
                    RecW102Dat803713d8::at(W102_DAT_803713D8).unk_4() as f64,
                    read_f32(R2_5928_ZERO) as f64,
                    0x81,
                );
                crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(2);
                crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(R2_5928_ZERO));
            }
        }
    } else if state == 2 {
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
            vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
        } else {
            let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
            if platform::call1(W102_FUN_80057AD0, object as u32) == 0
                && platform::call1(W102_FUN_80169020, (model + 0x28) as u32) != 0
            {
                vcall60_2(object, 0x294, W102_DAT_80375C2C as u32, 1);
            }
        }
    }
}

/// Sliding sound: while `+0x10C` is not zero, plays the sound of sliding.
///
/// Returns immediately when the speed is exactly zero. With `+0x10D4` bit
/// `0x8000` and map state `3` it posts sound `0xEA`; otherwise it calls
/// `0x8004CA60` (the shared water-motion update).
///
/// # Original
/// - Ghidra: `FUN_8012AB00` at `0x8012AB00` (56 bytes)
/// - Symbol: `dAcPy_c::setSlipSE()`
/// - Evidence: `work/ghidra/main-gb/export/8012ab00_FUN_8012ab00.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sound post or one motion update.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// medium - the guards and stores are literal; the export drops the argument
/// of the `0x8004CA60` tail call, so the actor is passed.
pub unsafe fn d_ac_py_set_slip_se(object: usize) {
    if crate::game::layouts::DBaseActor::at(object as usize).forward_speed() == read_f32(R2_5928_ZERO) {
        return;
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x8000) != 0
        && (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 3
    {
        platform::call3(W102_FUN_80057F60, object as u32, 0xEA, 0);
        return;
    }
    platform::call1(W102_FUN_8004CA60, object as u32);
}

/// Drives the three-state swim/water-entry ladder.
///
/// Clears action `0x4D` when `+0x14A8` is zero, then runs `0x8004C480`,
/// `0x8004B730`, `0x8004C450` and the `0x448` slot. State `0` posts sound
/// `0x14F`, arms `+0x14AC` with `0x802F58A4`, and either runs the model's `0x8C`
/// slot and turns the actor through the `0x84` slot (bit `0x60` of `+0x10D4`)
/// or enters the `0xEA`/`0x84` variant. State `1` runs the `0x8C` slot with
/// `0.5` and picks `0x800484B0`/`0x80048410`. State `2` ramps the `0x8C`
/// argument by `0.5 * |+0x10C|` clamped to `[0.1, 1.0]` with the entry's sign,
/// and the shared tail writes `+0x110` and posts `0x80375D2C` when the model
/// finished. A busy `0x8005E6F0` runs the `0x3FC` slot instead.
///
/// # Original
/// - Ghidra: `FUN_8012AE60` at `0x8012AE60` (868 bytes)
/// - Symbol: `dAcPy_c::executeState_RollSlip()`
/// - Evidence: `work/ghidra/main-gb/export/8012ae60_FUN_8012ae60.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four model slots, one sound, one `+0x394` event and `+0x10C`/`+0x110`
//// `+0x14AC`/`+0x156C` stores.
///
/// # Safety
/// `object` must be live with a readable `+0x2A64` model.
///
/// # Confidence
/// medium - the ladder, the sign test and the clamps are literal; the model's
/// `0x84`/`0x8C` slots take one `f1` operand, supplied at every site.
pub unsafe fn d_ac_py_execute_state_roll_slip(object: usize) {
    if (crate::game::layouts::DaPlBase::at(object as usize).unk_14a8() as i32) == 0 {
        platform::call2(FUN_80056CB0, object as u32, 0x4D);
    }
    platform::call1(FUN_8004C480, object as u32);
    platform::call1(FUN_8004B730, object as u32);
    platform::call1(FUN_8004C450, object as u32);
    vcall60_0(object, 0x448);
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let busy = (crate::game::layouts::DaPlBase::at(object as usize).unk_14ac() as i32) != 0
        && platform::call1(W102_FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0;
    if !busy {
        let state = crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32;
        if state == 0 {
            platform::call3(W102_FUN_80057F60, object as u32, 0x14F, 0);
            let armed = crate::game::layouts::DaPlBase::at(object as usize).unk_14ac() as i32;
            if armed == 0 {
                crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(R2_5928_ZERO));
                crate::game::layouts::DAcPy::at(object as usize).set_unk_156c(f32::from_bits(platform::read_u32(W102_R2_58A4)));
                // observed 0x8012AF68: `lfs f1,-0x58A4(r2)` (1.5) survives into
                // the `0x8C` call, so the slot takes that operand.
                vcall_f64(model, 0x8C, read_f32(W102_R2_58A4) as f64);
                if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
                    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x60) != 0 {
                        let turned = crate::game::layouts::DActor::at(object as usize).facing() ^ 1;
                        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(1);
                        crate::game::layouts::DActor::at(object as usize).set_facing(turned);
                        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(G_SIDE_TABLE_8042B840 + turned as usize * 4));
                        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5928_ZERO));
                        // observed 0x8012AFAC: `lfs f1,-0x5928(r2)` = 0.0.
                        vcall_f64(model, 0x84, read_f32(R2_5928_ZERO) as f64);
                    }
                } else {
                    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(
                            G_SIDE_TABLE_8042B840
                                + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4,
                        ));
                    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(1);
                    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5918_TWO));
                    vcall_f64(model, 0x84, read_f32(R2_5928_ZERO) as f64);
                }
            } else if armed == 1 {
                vcall_f64(model, 0x8C, read_f32(R2_591C_HALF) as f64);
                if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0 {
                    if platform::call1(W102_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
                        platform::call1(W102_FUN_800484B0, object as u32);
                    } else {
                        platform::call1(W102_FUN_80048410, object as u32);
                    }
                }
            } else if armed == 2 {
                if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
                    vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
                    return;
                }
                let mut step = read_f32(R2_591C_HALF) as f64
                    * crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as f64;
                if (read_f32(R2_58FC_ONE) as f64) < step {
                    step = read_f32(R2_58FC_ONE) as f64;
                }
                if step < read_f32(R2_5920_0_1) as f64 {
                    step = read_f32(R2_5920_0_1) as f64;
                }
                if crate::game::layouts::DBaseActor::at(object as usize).forward_speed()
                    * read_f32(
                        G_SIDE_TABLE_8042B840 + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4,
                    )
                    < read_f32(R2_5928_ZERO)
                {
                    step = -step;
                }
                vcall_f64(model, 0x8C, step);
                if crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() < read_f32(W102_R2_58A0) {
                    if platform::call1(W102_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
                        platform::call1(W102_FUN_800484B0, object as u32);
                    } else {
                        platform::call1(W102_FUN_80048410, object as u32);
                    }
                }
            }
        } else if state != 1 {
            if state != 2 {
                return;
            }
            crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(R2_5928_ZERO));
            crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(read_f32(R2_5928_ZERO));
            if platform::call1(W102_FUN_80169020, (model + 0x28) as u32) == 0 {
                return;
            }
            platform::call2(W102_FUN_800488F0, object as u32, 1);
            return;
        }
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(read_f32(R2_5928_ZERO));
        if platform::call1(W102_FUN_80169020, (model + 0x28) as u32) != 0 {
            vcall60_2(object, 0x294, W102_DAT_80375D2C as u32, 1);
        }
    } else {
        w102_vcall60_stage(
            object,
            0x3FC,
            read_f32(R2_7838_3_628) as f64,
            (read_f32(R2_58A8_0_8) * crate::game::layouts::DBaseActor::at(object as usize).forward_speed()) as f64,
            1,
            0,
            1,
        );
    }
}

/// Starts the water-entry state and seeds both `+0x1A1C` timers.
///
/// Zeroes `+0x14A4`, stores the `0x8004B460` result (the entry speed) at
/// `+0x110`, and with `+0x10D4` bit `0` and `0x8004B1C0` clear clamps the
/// projected `+0x1A24` speed between `0x802F5898` and `4.0` before latching
/// `+0x1A20 = 1`. It then clears action `0xC3` when the actor is at or below
/// the `+0x1138 - 4.0` height, seeds `+0x14A8 = 8`, runs [`d_ac_py_release_carry_actor`],
/// raises six actions, posts stream event `0x8B`, runs pose `0x1B` and seeds
/// `+0x1A18 = 0x1E` and `+0x1A1C = (int)0x802F5748`.
///
/// # Original
/// - Ghidra: `FUN_8012B1D0` at `0x8012B1D0` (480 bytes)
/// - Symbol: `dAcPy_c::initializeState_PenguinSlide()`
/// - Evidence: `work/ghidra/main-gb/export/8012b1d0_FUN_8012b1d0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine action writes, one stream event, one pose call and seven field writes.
///
/// # Safety
/// `object` must be live with a readable `+0x2A64` model.
///
/// # Confidence
/// medium - the ladder and stores are literal; the `unaff_GQR0` block's
/// `ldexpf` result is discarded.
pub unsafe fn d_ac_py_initialize_state_penguin_slide(object: usize) {
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(0);
    let speed = call_u32_f64(W102_FUN_8004B460, object as u32) as f32;
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(speed);
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0
        && platform::call1(W102_FUN_8004B1C0, object as u32) == 0
    {
        let magnitude = crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as f64;
        let record = platform::call1(W102_FUN_80057650, object as u32) as usize;
        let mut ratio = read_f32(W102_R2_589C)
            + (magnitude / DAcPyCRecord::at(record).unk_8() as f64) as f32;
        if read_f32(R2_58FC_ONE) < ratio {
            ratio = read_f32(R2_58FC_ONE);
        }
        if ratio < read_f32(R2_591C_HALF) {
            ratio = read_f32(R2_591C_HALF);
        }
        let limit = read_f32(R2_5914_FOUR);
        let mut value = crate::game::layouts::DBaseActor::at(object as usize).forward_speed()
            + ratio
                * read_f32(
                    G_SIDE_TABLE_8042B840 + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4,
                );
        if limit < value {
            value = limit;
        }
        if value < read_f32(W102_R2_5898) {
            value = read_f32(W102_R2_5898);
        }
        crate::game::layouts::DAcPy::at(object as usize).set_unk_1a24(value);
        crate::game::layouts::DAcPy::at(object as usize).set_unk_1a20(1);
    }
    if crate::game::layouts::DaPlBase::at(object as usize).unk_1138() - read_f32(R2_5914_FOUR) <= crate::game::layouts::DBaseActor::at(object as usize).pos().y() {
        platform::call2(FUN_80056C70, object as u32, 0xC3);
    }
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a8(8);
    d_ac_py_release_carry_actor(object);
    for action in [0x30u32, 0x97, 0x9F, 0xA2, 0x3C, 0x88] {
        platform::call2(FUN_80056C70, object as u32, action);
    }
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    vcall_f64_f64_f64_u32(
        model,
        0x5C,
        read_f32(W102_DAT_80371450) as f64,
        RecW102Dat80371450::at(W102_DAT_80371450).unk_4() as f64,
        read_f32(R2_5928_ZERO) as f64,
        0x8B,
    );
    vcall60_2(object, 0x434, 0x1B, 0);
    let frames = read_f32(W102_DAT_802F5748) as i32;
    crate::game::layouts::DAcPy::at(object as usize).set_unk_1a18(0x1E);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_1a1c(frames);
}

/// Commits or cancels the water entry.
///
/// With `+0x10D4` bit `0` set and `0x8005E6F0` busy it needs an entry whose
/// slot differs from `+0x348`: the `0x3FC` slot runs with
/// `(+0x10C * 0.8)`. Otherwise it posts stream event `0x8C`, sound `0x121`,
/// sets action `0x3D`, and recomputes `+0xEC` from `|+0x10C|` with the three
/// `0x802F574C..0x802F5754` constants, clamped between `0x802F574C` and
/// `0x802F5750`.
///
/// # Original
/// - Ghidra: `FUN_8012B440` at `0x8012B440` (368 bytes)
/// - Symbol: `dAcPy_c::checkPenguinSlideJump()`
/// - Evidence: `work/ghidra/main-gb/export/8012b440_FUN_8012b440.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// `0` when the entry is not committed, `1` otherwise.
///
/// # Side effects
/// One stream event, one sound, one action and up to two speed stores.
///
/// # Safety
/// `object` must be live; `+0xEA4` must be a live sub-controller.
///
/// # Confidence
/// medium - the guard ladder and the clamp are literal.
pub unsafe fn d_ac_py_check_penguin_slide_jump(object: usize) -> u32 {
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0
        || platform::call1(W102_FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
    {
        return 0;
    }
    let mut slot = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
    let free = platform::call1(W102_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
        && (platform::call2(
            W102_FUN_8005E7A0,
            (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
            ((slot.as_mut_ptr() as *mut u32)) as u32,
        ) == 0
            || *slot != crate::game::layouts::DActor::at(object as usize).facing() as u32);
    if free {
        w102_vcall60_stage(
            object,
            0x3FC,
            read_f32(R2_7838_3_628) as f64,
            (read_f32(R2_58A8_0_8) * crate::game::layouts::DBaseActor::at(object as usize).forward_speed()) as f64,
            1,
            0,
            1,
        );
    } else {
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        vcall_f64_f64_f64_u32(
            model,
            0x5C,
            read_f32(W102_DAT_8037145C) as f64,
            RecW102Dat8037145c::at(W102_DAT_8037145C).unk_4() as f64,
            read_f32(R2_5928_ZERO) as f64,
            0x8C,
        );
        platform::call3(W102_FUN_80057E70, object as u32, 0x121, 0);
        platform::call2(FUN_80056C70, object as u32, 0x3D);
        let gain = read_f32(W102_DAT_802F5754);
        let base = read_f32(W102_DAT_802F5750);
        let cap = read_f32(W102_DAT_802F574C);
        let start = read_f32(R2_58A4_1_5);
        crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & !1);
        let value = base + (crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() - start) * gain;
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(value);
        if cap < value {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(cap);
        }
        if crate::game::layouts::DBaseActor::at(object as usize).speed().y() < base {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(base);
        }
    }
    1
}

/// Per-frame water/swim state step for the `+0x14A4` ladder.
///
/// Runs the four motion helpers and the `0x448`/`0x44C` slots, decays the
/// `+0x1A1C` and `+0x1A18` timers, recomputes the `+0x100` pitch through
/// `0x8015F200`, and above map state `5` posts `0x80375C2C`. It then drives
/// state `0` (sound `0x14F`, the `0x3E`/`0x3D` action ladder, the
/// `0x80371450`/`0x80371468` stream events, `0x80048630` and sound `0x11D`
//// `0x11E`), state `1` (post `0x80375D2C`) and state `2` (`0x800488F0`). The
/// closing block rewrites `+0x110`/`+0x11C` from `+0x10C` and the
/// `0x802F5748..0x802F5894` constants, and the `+0x1A20` branch clamps
/// `+0x110` to `|+0x1A24|`.
///
/// # Original
/// - Ghidra: `FUN_8012B5B0` at `0x8012B5B0` (1,516 bytes)
/// - Symbol: `dAcPy_c::executeState_PenguinSlide()`
/// - Evidence: `work/ghidra/main-gb/export/8012b5b0_FUN_8012b5b0.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Many action/sound writes, three stream events, one pose call and eight field
/// stores.
///
/// # Safety
/// `object` must be live with a readable `+0x2A64` model.
///
/// # Confidence
/// medium - the ladder, the clamps and the timer seeds are literal; the
/// `0x8004C480` call's argument is dropped by the export, so the actor is
/// passed, and one stream event prints only two of its floats.
pub unsafe fn d_ac_py_execute_state_penguin_slide(object: usize) {
    platform::call1(FUN_8004C480, object as u32);
    vcall60_0(object, 0x44C);
    platform::call1(FUN_8004B730, object as u32);
    platform::call1(FUN_8004C450, object as u32);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2a70(read_f32(R2_5928_ZERO));
    if platform::call2(FUN_80056CF0, object as u32, 0xC3) == 0
        && crate::game::layouts::DaPlBase::at(object as usize).unk_1138() - read_f32(R2_58FC_ONE) <= crate::game::layouts::DBaseActor::at(object as usize).pos().y()
    {
        platform::call2(FUN_80056C70, object as u32, 0xC3);
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x2_0000) != 0 {
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(W102_R2_7818));
    }
    if crate::game::layouts::DAcPy::at(object as usize).unk_1a1c() != 0 {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_1a1c(crate::game::layouts::DAcPy::at(object as usize).unk_1a1c() - 1);
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0 && (crate::game::layouts::DAcPy::at(object as usize).unk_1a18() as i32) != 0 {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_1a18(((crate::game::layouts::DAcPy::at(object as usize).unk_1a18() as i32) - 1) as u32);
    }
    let mut step = 0i32;
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0 {
        step = platform::call2(
            W102_FUN_800708C0,
            (object + 0x1EC) as u32,
            crate::game::layouts::DActor::at(object as usize).facing() as u32,
        ) as i32;
    }
    platform::call5(
        W102_FUN_8015F200,
        (object + 0x100) as u32,
        step as i16 as i32 as u32,
        4,
        0x2000,
        0x40,
    );
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0 {
        let state = crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32;
        let busy = if state == 0 {
            d_ac_py_check_penguin_slide_jump(object) != 0
        } else if state == 1 {
            platform::call1(W102_FUN_80047B70, object as u32) != 0
        } else if state == 2 {
            platform::call1(W102_FUN_80057AD0, object as u32) != 0
        } else {
            false
        };
        if busy {
            return;
        }
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) != 5 {
        vcall60_2(object, 0x294, W102_DAT_80375C2C as u32, 0);
        return;
    }
    if crate::game::layouts::DBaseActor::at(object as usize).forward_speed()
        * read_f32(G_SIDE_TABLE_8042B840 + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4)
        < read_f32(R2_5928_ZERO)
    {
        let turned = crate::game::layouts::DActor::at(object as usize).facing() ^ 1;
        crate::game::layouts::DActor::at(object as usize).set_facing(turned);
    }
    let saved = vcall60_0(object, 0x448);
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let state = crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32;
    if state == 0 {
        if (crate::game::layouts::DaPlBase::at(object as usize).unk_14d4() as i32) == 1 {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_2a70(read_f32(R2_58B4_NEG0_5));
        } else {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_2a70(read_f32(R2_58FC_ONE));
        }
        if platform::call2(FUN_80056CF0, object as u32, 0x76) == 0
            && (crate::game::layouts::DAcPy::at(object as usize).unk_1a18() as i32) == 0
        {
            if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
                platform::call2(FUN_80056CB0, object as u32, 0x3E);
            }
            if platform::call2(FUN_80056CF0, object as u32, 0x3E) == 0
                && ((crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0
                    || crate::game::layouts::DBaseActor::at(object as usize).speed().y() < read_f32(R2_5928_ZERO))
            {
                let mut slot = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
                if platform::call1(W102_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
                    && (platform::call2(
                        W102_FUN_8005E7A0,
                        (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
                        ((slot.as_mut_ptr() as *mut u32)) as u32,
                    ) == 0
                        || *slot != crate::game::layouts::DActor::at(object as usize).facing() as u32)
                {
                    platform::call2(FUN_80056C70, object as u32, 0x52);
                    vcall60_2(object, 0x294, W102_DAT_80375C2C as u32, 0);
                    return;
                }
            }
        }
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
            if platform::call2(FUN_80056CF0, object as u32, 0x3D) != 0
                && crate::game::layouts::DBaseActor::at(object as usize).speed().y() < read_f32(R2_5928_ZERO)
                && (DPyMdlBase::at(model).unk_154()) as i32 != 0x8D
            {
                // observed: the export prints only the two floats here.
                vcall_f64_f64_u32(
                    model,
                    0x5C,
                    read_f32(W102_DAT_80371468) as f64,
                    RecW102Dat80371468::at(W102_DAT_80371468).unk_4() as f64,
                    0x8D,
                );
            }
        } else {
            wm_water_effect(object);
            if (DPyMdlBase::at(model).unk_154()) as i32 != 0x8B {
                vcall_f64_f64_f64_u32(
                    model,
                    0x5C,
                    read_f32(W102_DAT_80371450) as f64,
                    RecW102Dat80371450::at(W102_DAT_80371450).unk_4() as f64,
                    read_f32(R2_5928_ZERO) as f64,
                    0x8B,
                );
            }
            if platform::call2(FUN_80056CF0, object as u32, 0x3D) != 0 {
                platform::call2(FUN_80056CB0, object as u32, 0x3D);
                d_ac_py_set_penguin_slide_land_effect(object);
            }
        }
        platform::call2(W102_FUN_80048630, object as u32, saved);
        if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) != 0 {
            if (crate::game::layouts::DaPlBase::at(object as usize).state() as i32) == 5 {
                platform::call4(
                    W102_FUN_80057FD0,
                    object as u32,
                    0x11E,
                    (crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as i16) as u32,
                    0,
                );
            } else {
                platform::call3(W102_FUN_80057F60, object as u32, 0x11D, 0);
            }
        }
    } else if state == 1 {
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(read_f32(R2_5928_ZERO));
        if platform::call1(W102_FUN_80169020, (model + 0x28) as u32) != 0 {
            vcall60_2(object, 0x294, W102_DAT_80375D2C as u32, 1);
            return;
        }
    } else if state == 2
        && platform::call1(W102_FUN_80169020, (model + 0x28) as u32) != 0
    {
        platform::call2(W102_FUN_800488F0, object as u32, 1);
        return;
    }
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
        crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(R2_5928_ZERO));
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs());
    } else {
        if platform::call1(W102_FUN_8004B1C0, object as u32) == 0 {
            if platform::call2(W102_FUN_8004BF00, object as u32, 1) != 0 {
                crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W102_R2_588C));
            }
            if crate::game::layouts::DAcPy::at(object as usize).unk_1a1c() != 0
                && read_f32(R2_5928_ZERO) == crate::game::layouts::DBaseActor::at(object as usize).forward_speed_target()
            {
                crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(R2_5928_ZERO));
            }
        } else if crate::game::layouts::DBaseActor::at(object as usize).forward_speed_target() * crate::game::layouts::DBaseActor::at(object as usize).forward_speed()
            <= read_f32(R2_5928_ZERO)
        {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_1a20(0);
            if platform::call2(W102_FUN_8004BF00, object as u32, 1) != 0 {
                crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W102_R2_5890));
            }
        } else {
            let frames = read_f32(W102_DAT_802F5748) as i32;
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W102_R2_5894) * crate::game::layouts::DBaseActor::at(object as usize).accel());
            crate::game::layouts::DAcPy::at(object as usize).set_unk_1a1c(frames);
        }
    }
    if (crate::game::layouts::DAcPy::at(object as usize).unk_1a20() as i32) == 1 {
        if platform::call2(FUN_80056CF0, object as u32, 0xAC) != 0
            || crate::game::layouts::DAcPy::at(object as usize).unk_1a24().abs() <= crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs()
        {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_1a20(0);
        } else {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(R2_5920_0_1));
            crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(crate::game::layouts::DAcPy::at(object as usize).unk_1a24());
        }
    }
}

/// Probes the ground under the actor and stores it at `+0x27D0`.
///
/// Builds the probe point `(+0xAC, 4.0 + +0xB0, +0xB4)`, runs `0x80075CA0`
/// with the actor's layer byte `+0x38F`, and keeps the probed height only when
/// the probe succeeded and it is below zero.
///
/// # Original
/// - Ghidra: `FUN_8012E360` at `0x8012E360` (160 bytes)
/// - Symbol: `dAcPy_c::checkSpinLiftUpRoofHeight()`
/// - Evidence: `work/ghidra/main-gb/export/8012e360_FUN_8012e360.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x27D0`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// medium - the probe and both stores are literal; the export also shows a
/// `0x43300000`/`+0x10C0` pair whose value is never read (a dropped argument of
/// the probe), so it is not reproduced.
pub unsafe fn d_ac_py_check_spin_lift_up_roof_height(object: usize) {
    let mut point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(object as usize).pos().x(),
        read_f32(R2_5914_FOUR) + crate::game::layouts::DBaseActor::at(object as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(object as usize).pos().z(),
    ]);
    let mut probed = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let hit = platform::call4(
        W102_FUN_80075CA0,
        point.as_mut_ptr() as u32,
        ((probed.as_mut_ptr() as *mut f32)) as u32,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        1,
    );
    let zero = read_f32(R2_5928_ZERO);
    let mut height = zero;
    if hit != 0 && (*probed as f64) < zero as f64 {
        height = *probed;
    }
    crate::game::layouts::DAcPy::at(object as usize).set_unk_27d0(height);
}

/// Places the grabbed target on the ground and snaps the pair together.
///
/// When the `0x3C8` slot reports a grab, resolves `+0x2A78` through
/// `0x80162D00` and, for a target in state `+0x38C == 1`, posts `0x80375FB0`,
/// seeds the target's `+0xEC` and derives its `+0x10C` from the side table and
/// `0x802F5384..0x802F538C` (raising it by `0x802F5854 * +0x10C` while the
/// actor runs forward). The target's position is then rebuilt from a
/// `0x80075FD0` probe against `0x802F5850`/`0x802F5868`/`0x802F58D0`, an
/// optional `0x800757B0` re-probe for map state `0`, and a `0x80075CA0`
/// ground snap that subtracts the `0xEC` slot's `+0x0C / 4096` offset. Both
/// `+0xAC..+0xB4` and `+0xB8..+0xC0` are written from the result and
/// `0x80055D00` commits the pair. A target in any other state only gets
/// `+0x12C |= 3` and its owner byte. `0x8012E510` releases the link last.
///
/// # Original
/// - Ghidra: `FUN_8012EA10` at `0x8012EA10` (940 bytes)
/// - Symbol: `dAcPy_c::setThrowActor()`
/// - Evidence: `work/ghidra/main-gb/export/8012ea10_FUN_8012ea10.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three ground probes, one target event, two `+0x394`-free streams and
/// eight target-field writes.
///
/// # Safety
/// `object` must be live; `+0x2A64` must be a model and any resolved target
/// must be a live actor with a readable `+0x60` vtable.
///
/// # Confidence
/// medium - the ladder, the probes and the store set are literal; the two
/// `0x43300000` blocks read the `0xEC`/`0xF0` slots' `+0x0C` word and divide by
/// `4096`, and the `unaff_GQR0` scaffolding's `ldexpf` result is discarded.
pub unsafe fn d_ac_py_set_throw_actor(object: usize) {
    if vcall60_0(object, 0x3C8) != 0 {
        let target = platform::call1(W102_FUN_80162D00, crate::game::layouts::DAcPy::at(object as usize).unk_2a78()) as usize;
        if target != 0 {
            if DActor::at(target).kind() == 1 {
                vcall60_2(target, 0x294, W102_DAT_80375FB0 as u32, 0);
                let side = crate::game::layouts::DActor::at(object as usize).facing() as usize;
                let scale = read_f32(G_SIDE_TABLE_8042B840 + side * 4);
                DBaseActor::at(target).speed().set_y(read_f32(W102_DAT_80325384));
                let mut speed = (scale * read_f32(W102_DAT_80325388)) as f64;
                if read_f32(R2_5928_ZERO) <= crate::game::layouts::DBaseActor::at(object as usize).forward_speed() * scale {
                    speed = (speed
                        + (read_f32(W102_R2_5854) * crate::game::layouts::DBaseActor::at(object as usize).forward_speed()) as f64)
                        as f32 as f64;
                    if (read_f32(W102_DAT_8032538C) as f64) < speed {
                        speed = read_f32(W102_DAT_8032538C) as f64;
                    }
                }
                DBaseActor::at(target).set_forward_speed(speed as f32);
                platform::call3(W102_FUN_800541E0, target as u32, object as u32, 10);
                let target_z = DBaseActor::at(target).pos().z();
                let target_y = DBaseActor::at(target).pos().y();
                let mut gap = read_f32(W102_R2_5850);
                let candidate = (speed
                    + (read_f32(W102_R2_5868) * scale) as f64) as f32;
                if gap <= candidate {
                    gap = candidate;
                    if read_f32(R2_58D0_EIGHT) < candidate {
                        gap = read_f32(R2_58D0_EIGHT);
                    }
                }
                let mut position_x = DBaseActor::at(target).pos().x() + gap;
                let mut position_y = target_y;
                let layer = crate::game::layouts::DActor::at(object as usize).layer() as u32;
                // observed: the `0xF0` slot's `+0x0C` word is converted through
                // the unsigned `0x43300000` idiom and divided by 4096.
                let slot = vcall60_0(object, 0xF0) as usize;
                let offset = unsigned_to_double(DAcPyCSlot::at(slot).unk_c())
                    - read_f64(R2_58E0_BIAS);
                let drop = (scale * ((offset as f32) / read_f32(R2_58E8_4096)).abs()) as f64;
                let mut out = crate::platform::GuestLocal::new( [0.0f32; 3]);
                let mut near = crate::platform::GuestLocal::new( [
                    crate::game::layouts::DBaseActor::at(object as usize).pos().x(),
                    target_y,
                    target_z,
                ]);
                let mut far = crate::platform::GuestLocal::new( [
                    position_x + drop as f32,
                    position_y,
                    target_z,
                ]);
                let first = platform::call6(
                    W102_FUN_80075FD0,
                    near.as_mut_ptr() as u32,
                    far.as_mut_ptr() as u32,
                    out.as_mut_ptr() as u32,
                    layer,
                    1,
                    0,
                );
                if first != 0 {
                    let mut found = false;
                    if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 0 {
                        let above = read_f32(W102_R2_584C) + position_y;
                        let mut up = crate::platform::GuestLocal::new( [out[0], above, target_z]);
                        let mut up_out = crate::platform::GuestLocal::new( [0.0f32; 3]);
                        let second = platform::call5(
                            W102_FUN_800757B0,
                            up.as_mut_ptr() as u32,
                            up_out.as_mut_ptr() as u32,
                            layer,
                            1,
                            0xFFFF_FFFF,
                        );
                        let limit = read_f32(W102_R2_584C) + crate::game::layouts::DBaseActor::at(object as usize).pos().y();
                        if second != 0 && up_out[0] <= limit {
                            found = true;
                            position_y = limit;
                        }
                    }
                    if !found {
                        DBaseActor::at(target).set_forward_speed(read_f32(R2_5928_ZERO));
                        position_x = out[0] - drop as f32;
                    }
                }
                let mut snap_y = read_f32(R2_58FC_ONE) + position_y;
                let mut probe = crate::platform::GuestLocal::new( [position_x, snap_y, target_z]);
                let mut ground = crate::platform::GuestLocal::new( [0.0f32; 3]);
                if platform::call4(
                    W102_FUN_80075CA0,
                    probe.as_mut_ptr() as u32,
                    ground.as_mut_ptr() as u32,
                    layer,
                    1,
                ) != 0
                {
                    let slot = vcall60_0(object, 0xEC) as usize;
                    let offset = unsigned_to_double(DAcPyCSlot::at(slot).unk_c())
                        - read_f64(R2_58E0_BIAS);
                    let step = (offset / read_f32(R2_58E8_4096) as f64) as f32;
                    snap_y = ground[0] - step.abs();
                    if snap_y < position_y {
                        DBaseActor::at(target).speed().set_y(read_f32(R2_5928_ZERO));
                        position_y = snap_y;
                    }
                }
                DBaseActor::at(target).pos().set_x(position_x);
                DBaseActor::at(target).pos().set_y(position_y);
                DBaseActor::at(target).pos().set_z(target_z);
                DBaseActor::at(target).prev_pos().set_x(position_x);
                DBaseActor::at(target).prev_pos().set_y(position_y);
                DBaseActor::at(target).prev_pos().set_z(target_z);
                platform::call1(W102_FUN_80055D00, object as u32);
            } else {
                DActor::at(target).set_unk_12c(DActor::at(target).unk_12c() | 3);
                DActor::at(target).set_unk_130(crate::game::layouts::DActor::at(object as usize).facing());
            }
        }
        d_ac_py_cancel_carry(object, target as u32);
    }
}

/// Emits the float-splash effect for the current map state.
///
/// Without `+0x10D4` bit `0x40000` it checks the `r13 - 0x54B8` scene object's
/// `+0x120C..+0x120E` triple (`3`, `0x17`, `1`) and `+0x1140 == 3`, then runs
/// `0x800D2CF0` with either `1.0`/`2`/`3` (posting sound `0x148`/`0x14A`) or
/// `1.0`/`4` (posting `0x164`/`0x166`), each followed by `0x80078410` with the
/// `r13 - 0x58B0` channel. With the bit set it posts sound `0x144` and the
/// `Wm_mr_wfloatsplash` record through `0x8008FB60`.
///
/// # Original
/// - Ghidra: `FUN_8012FB10` at `0x8012FB10` (480 bytes)
/// - Symbol: `dAcPy_c::setWaterInEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8012fb10_FUN_8012fb10.c`
///
/// # Arguments
/// * `object` - player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800D2CF0` placement, one `0x80078410` channel write, one sound and
/// either one `0x8008FB60` record or one effect submission.
///
/// # Safety
/// `object` must be live; `r13 - 0x54B8` must hold the scene object.
///
/// # Confidence
/// medium - the branch ladder, the names and the record are literal; the
/// `unaff_GQR0` block's `ldexpf` result is discarded.
pub unsafe fn d_ac_py_set_water_in_effect(object: usize) {
    let mut on_water = false;
    let scene = platform::read_u32(SDA_54B8_OBJECT) as usize;
    if (crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4_0000) == 0 {
        if DScStage::at(scene).unk_120c() == 3
            && DScStage::at(scene).unk_120d() == 0x17
            && DScStage::at(scene).unk_120e() == 1
        {
            on_water = true;
        }
        let mut record = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(object as usize).pos().x(),
            crate::game::layouts::DaPlBase::at(object as usize).unk_1138(),
            crate::game::layouts::DBaseActor::at(object as usize).pos().z(),
        ]);
        if on_water || (crate::game::layouts::DaPlBase::at(object as usize).unk_1140() as i32) == 3 {
            let mut scale = read_f32(R2_58FC_ONE) as f64;
            let mode;
            if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 3 {
                platform::call3(W102_FUN_80057E70, object as u32, 0x14A, 0);
                mode = 3;
            } else {
                platform::call3(W102_FUN_80057E70, object as u32, 0x148, 0);
                mode = 2;
                if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 0 {
                    scale = read_f32(R2_58A8_0_8) as f64;
                }
            }
            call_f64_u32_u32_u32_u32(
                W102_FUN_800D2CF0,
                scale,
                platform::read_u32(SDA_5690_WORD),
                mode,
                record.as_mut_ptr() as u32,
                crate::game::layouts::DActor::at(object as usize).layer() as u32,
            );
            call_f64_f64_u32_u32(
                W102_FUN_80078410,
                record[0] as f64,
                record[1] as f64,
                platform::read_u32(SDA_58B0_OBJECT),
                1,
            );
        } else {
            let mut scale = read_f32(R2_58FC_ONE) as f64;
            if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 3 {
                scale = read_f32(R2_5838_0_6) as f64;
            } else if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 0 {
                scale = read_f32(R2_58A8_0_8) as f64;
            }
            call_f64_u32_u32_u32_u32(
                W102_FUN_800D2CF0,
                scale,
                platform::read_u32(SDA_5690_WORD),
                4,
                record.as_mut_ptr() as u32,
                crate::game::layouts::DActor::at(object as usize).layer() as u32,
            );
            if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 3 {
                platform::call3(W102_FUN_80057E70, object as u32, 0x166, 0);
            } else {
                platform::call3(W102_FUN_80057E70, object as u32, 0x164, 0);
            }
            call_f64_f64_u32_u32(
                W102_FUN_80078410,
                record[0] as f64,
                record[1] as f64,
                platform::read_u32(SDA_58B0_OBJECT),
                0,
            );
        }
    } else {
        platform::call3(W102_FUN_80057E70, object as u32, 0x144, 0);
        let mut record = crate::platform::GuestLocal::new( [0u16; 3]);
        record[2] = (crate::game::layouts::DaPlBase::at(object as usize).unk_1158() as i16).wrapping_neg() as u16;
        platform::call6(
            W102_FUN_8008FB60,
            (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as u32,
            (W102_STR_80324DD7 + 1) as u32,
            0,
            (object + 0x114C) as u32,
            record.as_ptr() as u32,
            0,
        );
    }
}

/// Runs the ride state machine's `+0x2060` re-arm and event gate.
///
/// # Original
/// - Ghidra: `FUN_80130340` at `0x80130340` (444 bytes)
/// - Symbol: `dAcPy_c::setWaterSurfaceJump()`
/// - Evidence: `work/ghidra/main-gb/export/80130340_FUN_80130340.c`
///
/// # Arguments
/// * `object` - WorldMap ride actor; reads the `+0xEA4` sub-controller, the
///   `+0x14A4` state word, the `+0x1090` variant byte and the `+0x10D4` flags.
///
/// # Returns
/// `1` when the state machine handled the frame, `0` when it did not.
///
/// # Side effects
/// Writes the `+0x2060` re-arm byte, may call `0x8013BB90`, posts
/// `0x80375CAC`/`0x80375C6C` through the `+0x294` slot, and calls
/// `0x8005E3B0(+0xEA4, 3)` and `0x80056C70(object, 0xA8)`.
///
/// # Safety
/// `object`, its `+0xEA4` sub-controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - every branch and store is literal; the two SDA floats are read as
/// the export prints them and the `0x803089B0` record is inferred from the
/// four-word stack frame.
pub unsafe fn d_ac_py_set_water_surface_jump(object: usize) -> u32 {
    let mut handled = platform::call1(W102_FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) as i32;
    if handled != 0 {
        if (crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32) == 2 {
            handled = platform::call1(W98_FUN_8005E4F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) as i32;
            if handled != 0 {
                crate::game::layouts::DAcPy::at(object as usize).set_unk_2060(0x14);
            }
        } else {
            crate::game::layouts::DAcPy::at(object as usize).set_unk_2060(0x14);
        }
    }
    let flags = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if flags & 0x4000 != 0 {
        return 0;
    }
    if flags & 0x8000 == 0 {
        let veto = vcall60_0(object, 0x3C8);
        if veto == 0 || (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) != 3 {
            if (crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32) == 3
                && crate::game::layouts::DAcPy::at(object as usize).unk_2061() == 0
            {
                crate::platform::call2(0x8013_BB90, object as u32, 0);
            }
            vcall60_2(object, 0x294, W102_DAT_80375CAC as u32, 0);
            return 1;
        }
    }
    if crate::game::layouts::DAcPy::at(object as usize).unk_2060() != 0 {
        if (crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32) == 3
            && crate::game::layouts::DAcPy::at(object as usize).unk_2061() == 0
        {
            crate::platform::call2(0x8013_BB90, object as u32, 0);
        }
        let mut speed = read_f32(W102_R2_58C8) as f64;
        if platform::call1(W102_FUN_80056BD0, object as u32) != 0 {
            speed = read_f32(W104_R2_5830) as f64;
        }
        // inferred: the four-word stack record is (name, speed, 1, state != 2).
        let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
        record[0] = W102_DAT_803089B0 as u32;
        record[1] = (speed as f32).to_bits();
        record[2] = 1;
        record[3] = ((crate::game::layouts::DaPlBase::at(object as usize).unk_14a4() as i32) != 2) as u32;
        vcall60_2(object, 0x294, W102_DAT_80375C6C as u32, record.as_ptr() as u32);
        platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 3);
        platform::call2(W98_FUN_80056C70, object as u32, 0xA8);
        return 1;
    }
    0
}

/// Eases the ride's vertical and lateral speed and picks its `+0x11C` state.
///
/// # Original
/// - Ghidra: `FUN_80131990` at `0x80131990` (1,096 bytes)
/// - Symbol: `dAcPy_c::setWaterMoveSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/80131990.c`
///
/// # Arguments
/// * `object` - ride actor; reads `+0xAC..+0xB4`, `+0xEC`, `+0x10C`, `+0x348`,
///   `+0x1030`, `+0x1090`, `+0x10D4`, `+0x1138`, `+0x1464`, `+0x205C` and
///   `+0xEA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0x10C`, `+0x110`, `+0x114`, `+0x118` and `+0x11C`, and
/// calls the `+0x3C4`/`+0x3C8` slots, `0x8015F480`, `0x8005E740`,
/// `0x8005E7A0` and the `+0x1464` record test.
///
/// # Safety
/// `object`, its `+0xEA4` sub-controller and the `+0x1464` record must be live.
///
/// # Confidence
/// medium - the branch ladder, the constants and the two slot calls are
/// literal; the `+0x3C4` call is printed without its receiver, so `object` is
/// forwarded by inference.
pub unsafe fn d_ac_py_set_water_move_speed(object: usize) {
    let ease = crate::platform::guest_fn!(FUN_8015F470, fn(f64, f64, usize) -> u32);
    let mut vertical = read_f32(W104_R2_5834) as f64;
    #[cfg(feature = "guest-memory")]
    let method = |slot: usize| {
        crate::platform::read_u32(crate::platform::read_u32(object + 0x60) as usize + slot) as usize
    };
    #[cfg(feature = "guest-memory")]
    let ret = crate::platform::call_registers(method(0x3c4), &[object as u32], &[])
        .expect("water velocity lookup failed");
    #[cfg(feature = "guest-memory")]
    let velocity = ret.r3 as usize;
    #[cfg(not(feature = "guest-memory"))]
    let velocity = vcall60_0(object, 0x3C4) as usize;
    let mut lateral = DAcPyCVelocity::at(velocity).unk_0() as f64;
    let half = read_f32(W98_R2_591C_HALF);
    let zero = read_f32(W98_R2_5928_ZERO);
    #[cfg(feature = "guest-memory")]
    let moving =
        crate::platform::call_registers(method(0x3c8), &[object as u32, ret.r4], &[ret.f1])
            .expect("water motion test failed")
            .r3;
    #[cfg(not(feature = "guest-memory"))]
    let moving = vcall60_0(object, 0x3c8);
    if moving == 0 {
        if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x4000 != 0 {
            if platform::call2(W103_FUN_80056CF0, object as u32, 0x39) == 0 {
                vertical = if platform::call1(
                    FUN_8005E740,
                    (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
                ) == 0
                {
                    read_f32(W104_R2_5834) as f64
                } else {
                    read_f32(R2_58B4_NEG0_5) as f64
                };
            } else {
                vertical = read_f32(W98_R2_58FC_ONE) as f64;
            }
            if !((crate::game::layouts::DBaseActor::at(object as usize)
                .speed()
                .y() as f64)
                < zero as f64)
            {
                lateral = read_f32(W104_R2_57F8) as f64;
            } else if !((crate::game::layouts::DBaseActor::at(object as usize)
                .speed()
                .y() as f64)
                < vertical)
            {
                lateral = read_f32(W104_R2_57F0) as f64;
            } else {
                lateral = read_f32(W104_R2_57F4) as f64;
            }
        }
    } else {
        let probe = crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .y()
            + crate::game::layouts::DaPlBase::at(object as usize).unk_1030() * half;
        if !((crate::game::layouts::DaPlBase::at(object as usize).unk_1138() - probe).abs()
            < read_f32(W102_R2_589C))
            || !(crate::game::layouts::DBaseActor::at(object as usize)
                .speed()
                .y()
                .abs()
                < read_f32(W98_R2_5920_TENTH))
        {
            if !(crate::game::layouts::DaPlBase::at(object as usize).unk_1138() > probe) {
                vertical = read_f32(W104_R2_5834) as f64;
                lateral = read_f32(W104_R2_57F8) as f64;
                if zero
                    < crate::game::layouts::DBaseActor::at(object as usize)
                        .speed()
                        .y()
                {
                    ease(
                        zero as f64,
                        read_f32(W98_R2_5920_TENTH) as f64,
                        object + 0xEC,
                    );
                }
            } else {
                vertical = read_f32(W98_R2_58FC_ONE) as f64;
                lateral = read_f32(W104_R2_57F8) as f64;
            }
        } else {
            lateral = zero as f64;
            crate::game::layouts::DBaseActor::at(object as usize)
                .speed()
                .set_y(zero);
            vertical = lateral;
        }
    }
    ease(vertical, lateral.abs() as f32 as f64, object + 0xEC);
    crate::game::layouts::DBaseActor::at(object as usize)
        .set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    crate::game::layouts::DBaseActor::at(object as usize)
        .set_gravity(f32::from_bits(platform::read_u32(W98_R2_5928_ZERO)));
    let flags = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 5 {
        vertical = if flags & 1 == 0 {
            read_f32(W104_R2_57E8) as f64
        } else {
            read_f32(W104_R2_57EC) as f64
        };
    } else if flags & 1 == 0 {
        vertical = read_f32(W104_R2_7828) as f64;
        if (crate::game::layouts::DAcPy::at(object as usize).unk_205c() as i32) != 0
            && vertical.abs()
                < crate::game::layouts::DBaseActor::at(object as usize)
                    .forward_speed()
                    .abs() as f64
        {
            ease(vertical, half as f64, object + 0x10C);
        }
    } else {
        vertical = read_f32(R2_782C_0_5625) as f64;
    }

    let mut target = zero as f64;
    if platform::call2(
        W102_FUN_8005E7A0,
        (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        0,
    ) != 0
    {
        let facing = read_f32(
            WM_FACING_SCALE_TABLE
                + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4,
        );
        target = (vertical * facing as f64) as f32 as f64;
    }
    let turn = crate::game::layouts::DBaseActor::at(object).forward_speed();
    let magnitude = turn.abs();
    let flags = crate::game::layouts::DaPlBase::at(object).flags_10d4();
    let tilt = crate::game::layouts::PlUnk8042a100::at(platform::read_u32(W104_SDA_5580) as usize)
        .unk_8c0();
    let speed = (target + (read_f32(W96_R2_5840_0_3) * tilt) as f64) as f32;
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(speed);
    if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 5 {
        if speed == zero {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(
                if w104_record_test(object) == 0 {
                    platform::read_u32(W104_R2_57DC)
                } else {
                    platform::read_u32(W104_R2_57E0)
                },
            ));
        } else if !(turn * speed < zero) {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(
                if !(magnitude > speed.abs()) {
                    platform::read_u32(W104_R2_57E0)
                } else {
                    platform::read_u32(R2_57E4_0_0625)
                },
            ));
        } else {
            crate::game::layouts::DBaseActor::at(object as usize)
                .set_accel(f32::from_bits(platform::read_u32(R2_57E4_0_0625)));
        }
    } else if speed == zero {
        if !(magnitude > speed.abs()) {
            crate::game::layouts::DBaseActor::at(object as usize).set_accel(f32::from_bits(
                if w104_record_test(object) == 0 {
                    platform::read_u32(W104_R2_57C8)
                } else {
                    platform::read_u32(W104_R2_57CC)
                },
            ));
        } else if flags & 1 == 0 {
            crate::game::layouts::DBaseActor::at(object as usize)
                .set_accel(f32::from_bits(platform::read_u32(W104_R2_57D8)));
        } else {
            crate::game::layouts::DBaseActor::at(object as usize)
                .set_accel(f32::from_bits(platform::read_u32(R2_57D4_0_05)));
        }
    } else if !(turn * speed < zero) {
        if !(magnitude > speed.abs()) {
            crate::game::layouts::DBaseActor::at(object as usize)
                .set_accel(f32::from_bits(platform::read_u32(W104_R2_57D0)));
        } else if flags & 1 == 0 {
            crate::game::layouts::DBaseActor::at(object as usize)
                .set_accel(f32::from_bits(platform::read_u32(W104_R2_57D8)));
        } else {
            crate::game::layouts::DBaseActor::at(object as usize)
                .set_accel(f32::from_bits(platform::read_u32(R2_57D4_0_05)));
        }
    } else {
        crate::game::layouts::DBaseActor::at(object as usize)
            .set_accel(f32::from_bits(platform::read_u32(W104_R2_57D8)));
    }
    if platform::call2(
        W102_FUN_8005E7A0,
        (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        0,
    ) != 0
    {
        let facing = read_f32(
            WM_FACING_SCALE_TABLE
                + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4,
        );
        let tilt =
            crate::game::layouts::PlUnk8042a100::at(platform::read_u32(W104_SDA_5580) as usize)
                .unk_8c0();
        let value = crate::game::layouts::DBaseActor::at(object as usize).accel() * facing
            + read_f32(W104_R2_57FC) * tilt;
        crate::game::layouts::DBaseActor::at(object as usize).set_accel(value.abs());
    }
}

/// Places the ride on its two-point ground probe and publishes `+0x2A6C` 
//// `+0x2A70`.
///
/// # Original
/// - Ghidra: `FUN_80131F20` at `0x80131F20` (780 bytes)
/// - Symbol: `dAcPy_c::calcPenguinSwimGroundRev()`
/// - Evidence: `work/ghidra/main-gb/export/80131f20_FUN_80131f20.c`
///
/// # Arguments
/// * `object` - ride actor; `+0xAC..+0xB4` is the position, `+0x100..+0x104`
///   the three halfword angles, `+0x38F` the layer byte and `+0x2A64` the ride
///   object whose slot `+0xF0` supplies the two unsigned offsets.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2A6C`/`+0x2A70` (zero when the class gate fails) and calls
/// `0x801C0BD0`, `0x801C0540`, `0x8016ECB0`/`0x8016EDD0`/`0x8016EEF0`,
/// `0x8016F130`, `0x80075FD0`, `0x800757B0` and `0x8015F480`.
///
/// # Safety
/// `object`, its ride object and the three stack matrices must stay live.
///
/// # Confidence
/// medium - the matrix chain and the two probes are literal; the offsets from
/// the `+0xF0` slot are unsigned-to-double conversions and the probe records
/// are named `// inferred:`.
pub unsafe fn d_ac_py_calc_penguin_swim_ground_rev(object: usize) {
    let zero = platform::read_u32(W98_R2_5928_ZERO);
    if platform::call2(W103_FUN_80056CF0, object as u32, 0x3B) == 0 {
        crate::game::layouts::DAcPy::at(object as usize).set_unk_2a6c(f32::from_bits(zero));
        crate::game::layouts::DAcPy::at(object as usize).set_unk_2a70(f32::from_bits(zero));
        return;
    }
    let mut rotation = crate::platform::GuestLocal::new( [0u8; 0x30]);
    let mut scale = crate::platform::GuestLocal::new( [0u8; 0x30]);
    let mut extra = crate::platform::GuestLocal::new( [0u8; 0x30]);
    let mut lift = crate::platform::GuestLocal::new( [0u8; 0x30]);
    let mut angle = crate::platform::GuestLocal::new( [0u16; 1]);
    let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
    w103_call_f64x3_u32(
        W103_FUN_801C0BD0,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).pos().z() as f64,
        rotation.as_mut_ptr() as u32,
    );
    angle[0] = crate::game::layouts::DBaseActor::at(object as usize).angle().y() as u16;
    platform::call2(
        W103_FUN_8016EDD0,
        rotation.as_ptr() as u32,
        angle.as_mut_ptr() as u32,
    );
    w103_call_f64x3_u32(
        W103_FUN_801C0BD0,
        read_f32(W98_R2_5928_ZERO) as f64,
        read_f32(W102_R2_58D0) as f64,
        read_f32(W98_R2_5928_ZERO) as f64,
        scale.as_mut_ptr() as u32,
    );
    platform::call3(
        W103_FUN_801C0540,
        rotation.as_ptr() as u32,
        scale.as_ptr() as u32,
        rotation.as_ptr() as u32,
    );
    angle[0] = ((crate::game::layouts::DBaseActor::at(object as usize).angle().x() as u16) as i16).wrapping_neg() as u16;
    platform::call2(
        W103_FUN_8016ECB0,
        rotation.as_ptr() as u32,
        angle.as_mut_ptr() as u32,
    );
    w103_call_f64x3_u32(
        W103_FUN_801C0BD0,
        read_f32(W98_R2_5928_ZERO) as f64,
        read_f32(W102_R2_58D0) as f64,
        read_f32(W98_R2_5928_ZERO) as f64,
        extra.as_mut_ptr() as u32,
    );
    platform::call3(
        W103_FUN_801C0540,
        rotation.as_ptr() as u32,
        extra.as_ptr() as u32,
        rotation.as_ptr() as u32,
    );
    angle[0] = crate::game::layouts::DBaseActor::at(object as usize).angle().z() as u16;
    platform::call2(
        W103_FUN_8016EEF0,
        rotation.as_ptr() as u32,
        angle.as_mut_ptr() as u32,
    );
    w103_call_f64x3_u32(
        W103_FUN_801C0BD0,
        read_f32(W98_R2_5928_ZERO) as f64,
        read_f32(W98_R2_5928_ZERO) as f64,
        read_f32(W96_R2_5844_TWENTY) as f64,
        lift.as_mut_ptr() as u32,
    );
    platform::call3(
        W103_FUN_801C0540,
        rotation.as_ptr() as u32,
        lift.as_ptr() as u32,
        rotation.as_ptr() as u32,
    );
    platform::call2(
        W103_FUN_8016F130,
        rotation.as_ptr() as u32,
        point.as_mut_ptr() as u32,
    );
    let mut delta = [0f32; 2];
    let mut moved = 0f64;
    let ride = vcall60_0(object, 0xF0) as usize;
    if ride != 0 {
        let bias = read_f64(W98_R2_58E0_BIAS);
        let scale = read_f32(W98_R2_58E8_4096) as f64;
        delta[0] = ((unsigned_to_double(DAcPyCRide::at(ride).unk_4()) - bias) / scale) as f32;
        delta[1] = ((unsigned_to_double(DAcPyCRide::at(ride).unk_8()) - bias) / scale) as f32;
        let mut index = 0usize;
        while index < 2 {
            // inferred: the probe takes the current point and the lifted one.
            let mut from = crate::platform::GuestLocal::new( [0u32; 3]);
            let mut to = crate::platform::GuestLocal::new( [0u32; 3]);
            from[0] = crate::game::layouts::DBaseActor::at(object as usize).pos().x().to_bits();
            from[1] = (crate::game::layouts::DBaseActor::at(object as usize).pos().y() + delta[index]).to_bits();
            from[2] = crate::game::layouts::DBaseActor::at(object as usize).pos().z().to_bits();
            to[0] = point[0].to_bits();
            to[1] = from[1];
            to[2] = point[2].to_bits();
            let mut ground = crate::platform::GuestLocal::new( [0f32; 5]);
            if platform::call6(
                W98_FUN_80075FD0,
                from.as_ptr() as u32,
                to.as_ptr() as u32,
                ground.as_mut_ptr() as u32,
                crate::game::layouts::DActor::at(object as usize).layer() as u32,
                1,
                0,
            ) != 0
            {
                let hit = ground[0] as f64;
                moved = (hit - point[0] as f64) as f32 as f64;
                let next = if point[0] <= crate::game::layouts::DBaseActor::at(object as usize).pos().x() {
                    hit + read_f32(W98_R2_58FC_ONE) as f64
                } else {
                    hit - read_f32(W98_R2_58FC_ONE) as f64
                };
                point[0] = next as f32;
            }
            index += 1;
        }
    }
    let mut probe_point = crate::platform::GuestLocal::new( [0f32; 3]);
    probe_point[0] = point[0];
    probe_point[1] = read_f32(W98_R2_5914_FOUR) + crate::game::layouts::DBaseActor::at(object as usize).pos().y();
    probe_point[2] = point[2];
    let mut surface = crate::platform::GuestLocal::<f32>::new( 0f32);
    let hit = platform::call5(
        W102_FUN_800757B0,
        probe_point.as_ptr() as u32,
        ((surface.as_mut_ptr() as *mut f32)) as u32,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    let mut lift_value = 0f64;
    if hit != 0 && point[1] < *surface {
        lift_value = (*surface - point[1]) as f64;
    }
    w104_ease(moved, read_f32(W98_R2_58FC_ONE) as f64, object + 0x2A6C);
    w104_ease(lift_value, read_f32(W98_R2_58FC_ONE) as f64, object + 0x2A70);
}

/// Places the `Wm_mr_ivy` effect at the midpoint of two mount points.
///
/// # Original
/// - Ghidra: `FUN_80132340` at `0x80132340` (244 bytes)
/// - Symbol: `dAcPy_c::setIvyHangEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80132340_FUN_80132340.c`
///
/// # Arguments
/// * `object` - player actor; `+0x2A64` is the ride object whose slot `+0x50`
///   resolves the two mount points, `+0x1CA0` the effect matrix.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls slot `+0x50` twice with `0xB` and `0xE`, averages the two points into
/// a position record (z copied from `+0xB4`) and emits `Wm_mr_ivy` through
/// `0x8008FBA0` with the un-halved axis sums as the three float operands.
///
/// # Safety
/// `object`, its ride object and the effect matrix must be live.
///
/// # Confidence
/// medium - the two slot calls, the midpoint arithmetic and the string are
/// literal; the eight-integer/three-float prototype is read from the printed
/// argument list and the incoming `r10` word is preserved unread.
pub unsafe fn d_ac_py_set_ivy_hang_effect(object: usize) {
    let ride = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let vtable = platform::read_u32(ride) as usize;
    let bind = crate::platform::guest_fn!(ActUnk80132340VtableView::at(vtable).unk_50() as usize, fn(usize, usize, u32));
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    let mut first = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0f32; 3]);
    bind(ride, matrix.as_mut_ptr() as usize, 0xB);
    platform::call2(
        W103_FUN_8016F130,
        matrix.as_ptr() as u32,
        first.as_mut_ptr() as u32,
    );
    bind(ride, matrix.as_mut_ptr() as usize, 0xE);
    platform::call2(
        W103_FUN_8016F130,
        matrix.as_ptr() as u32,
        second.as_mut_ptr() as u32,
    );
    let half = read_f32(W98_R2_591C_HALF);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = ((first[0] + second[0]) * half).to_bits();
    position[1] = ((first[1] + second[1]) * half).to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(object as usize).pos().z().to_bits();
    w104_call_u32x8_f64x3(
        FUN_8008FBA0,
        (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as u32,
        (object + 0x1CA0) as u32,
        W104_STR_80324E90 as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
        // unknown: the export prints the incoming `r10` as `in_r10`.
        0,
        (first[0] + second[0]) as f64,
        (first[1] + second[1]) as f64,
        (first[2] + second[2]) as f64,
    );
}

/// Probes forward and backward under the ride and commits a two-point landing.
///
/// # Original
/// - Ghidra: `FUN_80132580` at `0x80132580` (292 bytes)
/// - Symbol: `dAcPy_c::setKaniHangToVineAction()`
/// - Evidence: `work/ghidra/main-gb/export/80132580_FUN_80132580.c`
///
/// # Arguments
/// * `object` - ride actor; `+0x14F8` is the unsigned travel distance and
///   `+0xAC..+0xB4` the current position.
///
/// # Returns
/// `1` when either probe reports the `0x400` contact bit, `0` otherwise.
///
/// # Side effects
/// Calls `0x80070BA0` twice, then writes `+0x1538`, `+0xB0` and posts
/// `0x80375FF0` with argument `3`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the two probes, the unsigned-to-double conversion and the commit
/// are literal; the `0x400` bit is the export's literal mask.
pub unsafe fn d_ac_py_set_kani_hang_to_vine_action(object: usize) -> u32 {
    if platform::call1(W98_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    let raw = crate::game::layouts::DAcPy::at(object as usize).unk_14f8();
    let bias = read_f64(W98_R2_58E0_BIAS);
    let scale = read_f32(W98_R2_58E8_4096) as f64;
    let x = crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64;
    let y = (crate::game::layouts::DBaseActor::at(object as usize).pos().y() - read_f32(W98_R2_58FC_ONE)) as f64;
    let frac = ((unsigned_to_double(raw) - bias) / scale) as f32;
    let ahead = (x + frac as f64) as f32 as f64;
    let behind = (x - (read_f32(W98_R2_58FC_ONE) + frac) as f64) as f32 as f64;
    let layer = crate::game::layouts::DActor::at(object as usize).layer() as u32;
    let first = w104_call_f64x4_u32_ret(W104_FUN_80070BA0, behind, y, x, frac as f64, layer);
    let hit = if first & 0x400 != 0 {
        true
    } else {
        w104_call_f64x4_u32_ret(W104_FUN_80070BA0, ahead, y, x, frac as f64, layer) & 0x400 != 0
    };
    if !hit {
        return 0;
    }
    let drop = call_u32_f64(FUN_80132530, object as u32);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_1538(10);
    crate::game::layouts::DBaseActor::at(object as usize).pos().set_y((crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64 - drop) as f32);
    vcall60_2(object, 0x294, DATA_80375FF0 as u32, 3);
    1
}

/// Selects the ride's forward speed and turn rate for the current variant.
///
/// # Original
/// - Ghidra: `FUN_80132A80` at `0x80132A80` (496 bytes)
/// - Symbol: `dAcPy_c::calcVineSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/80132a80_FUN_80132a80.c`
///
/// # Arguments
/// * `object` - ride actor; `+0x2B8` is the ride variant (`0..2`), `+0x10D8`
///   the input/flag word and `+0xEA4` the sub-controller.
/// * `incoming_f31` - the caller's live `f31`. `main.dol` only saves it
///   (`stfd`/`psq_st` at `0x80132A8C`) and loads a new value for variants
///   `0..2`; any other variant reaches `stfs f31,0xEC` / `fneg f0,f31` with it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC` (vertical speed) and `+0x10C` (turn rate) and may negate
/// them for the two input bits.
///
/// # Safety
/// `object` and its `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// medium - the variant ladder and every constant load are literal; the two
/// SDA floats are kept as raw reads because the export does not name them.
pub unsafe fn d_ac_py_calc_vine_speed(object: usize, incoming_f31: f64) {
    let mut variant = crate::game::layouts::DActor::at(object as usize).bc().unk_cc() as i32;
    let speed: f64 = if variant == 0 || variant == 2 {
        if platform::call1(W98_FUN_8005E610, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            read_f32(W98_R2_58FC_ONE) as f64
        } else {
            read_f32(W98_R2_58A4_1_5) as f64
        }
    } else if variant == 1 {
        if platform::call1(W98_FUN_8005E610, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            read_f32(W104_DAT_803253A0) as f64
        } else {
            read_f32(W104_DAT_803253A4) as f64
        }
    } else {
        incoming_f31
    };
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(platform::read_u32(W98_R2_5928_ZERO)));
    if platform::call1(W98_FUN_8005E4F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        if platform::call1(W98_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(-speed as f32);
        }
    } else {
        let flags = crate::game::layouts::DaPlBase::at(object as usize).flags_10d8();
        if flags & 0x4000 != 0 && flags & 0x1_0000 != 0 {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(speed as f32);
        }
    }
    variant = crate::game::layouts::DActor::at(object as usize).bc().unk_cc() as i32;
    let mut rate = read_f32(W98_R2_5928_ZERO) as f64;
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(W98_R2_5928_ZERO));
    if variant == 0 {
        let factor = if platform::call1(W98_FUN_8005E610, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            read_f32(W98_R2_591C_HALF)
        } else {
            read_f32(R2_58C0_0_7)
        };
        rate = factor as f64;
        if platform::call1(W98_FUN_8005E4F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
            || platform::call1(W98_FUN_8005E500, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        {
            rate = read_f32(W98_R2_5928_ZERO) as f64;
        }
    } else if variant == 1 {
        rate = if platform::call1(W98_FUN_8005E610, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            read_f32(W104_DAT_803253A8) as f64
        } else {
            read_f32(W104_DAT_803253AC) as f64
        };
    } else if variant == 2 {
        rate = if platform::call1(W98_FUN_8005E610, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            read_f32(R2_57BC_0_875) as f64
        } else {
            read_f32(W104_R2_57C0) as f64
        };
    }
    if platform::call1(FUN_8005E510, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        if platform::call1(FUN_8005E520, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
            && crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x40 == 0
        {
            crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(rate as f32);
        }
    } else if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 0x20 == 0 {
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(-rate as f32);
    }
}

/// Sets a ride placement offset and height when the placement gate is open.
///
/// # Original
/// - Ghidra: `FUN_80133950` at `0x80133950` (136 bytes)
/// - Symbol: `dAcPy_c::setAmiRollPos(short, float, mVec3_c&)`
/// - Extent: `0x80133950..0x801339D8` (136 bytes), closing `blr` at `0x801339D4`.
/// - Evidence: `work/ghidra/main-gb/export/80133950_FUN_80133950.c`
///
/// # Arguments
/// * `value` - height stored at `+0x1544`.
/// * `object` - ride actor.
/// * `angle` - signed offset added to the actor halfword at `+0x1C90`.
/// * `position` - three-word position copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102`, `+0xAC..+0xB4` and `+0x1544` when `0x801337E0` reports the
/// placement gate open.
///
/// # Safety
/// `position` must be readable for three words; `object` must be live.
///
/// # Confidence
/// medium - the guard and the five stores are literal; `0x801337E0` is printed
/// without its actor, so `object` is forwarded by inference.
pub unsafe fn d_ac_py_set_ami_roll_pos_80133950(value: f64, object: usize, angle: i16, position: *const u32) {
    if platform::call1(0x8013_37E0, object as u32) == 0 {
        return;
    }
    DBaseActor::at(object as usize).angle().set_y(((DAcPy::at(object as usize).unk_1c90() as i16).wrapping_add(angle) as u16) as i16);
    DBaseActor::at(object as usize).pos().set_x(f32::from_bits(platform::read_u32(position as usize)));
    DBaseActor::at(object as usize).pos().set_y(f32::from_bits(ActUnk80133950PositionArr::at(position as usize).unk_4()));
    DBaseActor::at(object as usize).pos().set_z(f32::from_bits(ActUnk80133950PositionArr::at(position as usize).unk_8()));
    DAcPy::at(object as usize).set_unk_1544(value as f32);
}

/// Slides the ride toward a partner actor when input bit `4` is set.
///
/// # Original
/// - Ghidra: `FUN_80133B60` at `0x80133B60` (324 bytes)
/// - Symbol: `dAcPy_c::setHangAction()`
/// - Evidence: `work/ghidra/main-gb/export/80133b60_FUN_80133b60.c`
///
/// # Arguments
/// * `object` - ride actor; `+0x10D8` is the input word, `+0x10A0` the unsigned
///   travel distance and `+0xEC` the current vertical speed.
///
/// # Returns
/// `1` when either the partner slide or the idle contact fired, `0` otherwise.
///
/// # Side effects
/// Calls `0x8012DBE0`, `0x80056CF0` twice, the `+0x3C8` and `+0x294` slots,
/// `0x8012E5A0` and `0x80133AE0`.
///
/// # Safety
/// `object`, its partner and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the guard ladder and the unsigned-to-double conversion are literal;
/// the partner's identity comes from the `0x8012DBE0` call site.
pub unsafe fn d_ac_py_set_hang_action(object: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d8() & 4 == 0 {
        return 0;
    }
    let partner = platform::call1(W95_FUN_8012DBE0, object as u32) as usize;
    if partner != 0
        && platform::call2(W103_FUN_80056CF0, partner as u32, 0x9C) != 0
        && vcall60_0(partner, 0x3C8) == 0
    {
        let frac = ((unsigned_to_double(crate::game::layouts::DaPlBase::at(object as usize).unk_10a0())
            - read_f64(W98_R2_58E0_BIAS))
            / read_f32(W98_R2_58E8_4096) as f64) as f32;
        let height = (crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64 + frac as f64) as f32 as f64;
        let _ = call_f64_u32(W102_FUN_8012E5A0, frac as f64, object as u32);
        d_ac_py_set_carry_player_hang(height, partner);
        return 1;
    }
    if platform::call2(W103_FUN_80056CF0, object as u32, 0x9C) != 0
        && vcall60_0(object, 0x3C8) == 0
        && read_f32(W98_R2_5928_ZERO) <= crate::game::layouts::DBaseActor::at(object as usize).speed().y()
    {
        vcall60_2(object, 0x294, DATA_80376030 as u32, 0);
        return 1;
    }
    0
}

/// Switches the ride into its trick variant and drives the controller's
/// three-float placement slot.
///
/// # Original
/// - Ghidra: `FUN_80133E10` at `0x80133E10` (76 bytes)
/// - Symbol: `dAcPy_c::setHangActionWait()`
/// - Evidence: `work/ghidra/main-gb/export/80133e10_FUN_80133e10.c`
///
/// # Arguments
/// * `object` - ride actor; `+0x1DC8` indexes the byte table that selects the
///   vector entry, `+0x2A64` is the controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores state `1` at `+0x14A4` and calls controller slot `+0x5C` with one
/// vector entry and `0.0`.
///
/// # Safety
/// `object` and its controller must be live.
///
/// # Confidence
/// low - the export reports an unrecovered jump table at `0x80133E58` and
/// folds an indirect branch into the slot call, so the printed body may be
/// missing a dispatch arm; the store and the vector read are literal.
pub unsafe fn d_ac_py_set_hang_action_wait(object: usize) {
    DaPlBase::at(object as usize).set_unk_14a4(1);
    let index = (platform::read_u32(
        R2_5798_TABLE + DAcPy::at(object as usize).unk_1dc8() as usize * 4,
    ) & 0xFF) as usize;
    let base = WM_VECTOR_TABLE + index * 12;
    let controller = DAcPy::at(object as usize).model() as usize;
    let slot = platform::read_u32(platform::read_u32(controller) as usize + 0x5C) as usize;
    // inferred: the printed operand list carries no receiver, so the controller
    // is forwarded in `r3`.
    let apply = crate::platform::guest_fn!(slot, fn(usize, f64, f64, f64));
    apply(
        controller,
        DAcPyCBase::at(base as usize).unk_0() as f64,
        DAcPyCBase::at(base as usize).unk_4() as f64,
        read_f32(W98_R2_5928_ZERO) as f64,
    );
}

/// Sets the ride's forward speed from the `+0x3D4` gate and the facing table.
///
/// # Original
/// - Ghidra: `FUN_80135070` at `0x80135070` (260 bytes)
/// - Symbol: `dAcPy_c::setKaniMoveSpeed(bool)`
/// - Evidence: `work/ghidra/main-gb/export/80135070_FUN_80135070.c`
///
/// # Arguments
/// * `object` - ride actor; `+0xEA4` is the sub-controller and `+0x348` the
///   facing index.
/// * `mode` - `1` selects the first speed constant, anything else the second.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x110` and calls `0x8005E7A0`, the `+0x3D4` slot, `0x8005E610`
/// and `0x8004BC80`.
///
/// # Safety
/// `object`, its `+0xEA4` sub-controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the gate, the table product and the two constants are literal; the
/// `0x8005E7A0` out-parameter record is a four-word stack array.
pub unsafe fn d_ac_py_set_kani_move_speed(object: usize, mode: i32) {
    let mut speed = read_f32(W98_R2_5928_ZERO) as f64;
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    if platform::call2(
        W102_FUN_8005E7A0,
        (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        record.as_mut_ptr() as u32,
    ) != 0
    {
        let factor = if vcall60_0(object, 0x3D4) == 0 {
            if platform::call1(W98_FUN_8005E610, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
                read_f32(W104_DAT_803253B0)
            } else {
                read_f32(W104_DAT_803253B4)
            }
        } else if platform::call1(W98_FUN_8005E610, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            read_f32(W104_R2_5908)
        } else {
            read_f32(W104_R2_5780)
        };
        let facing =
            read_f32(WM_FACING_SCALE_TABLE + record[0] as usize * 4);
        speed = (factor * facing) as f64;
    }
    let scale = if mode == 1 {
        read_f32(R2_58A8_0_8)
    } else {
        read_f32(W102_R2_5894)
    };
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target((speed * scale as f64) as f32);
    platform::call1(W104_FUN_8004BC80, object as u32);
}

/// Snaps the ride down when the forward ground probe is above the feet.
///
/// # Original
/// - Ghidra: `FUN_80135810` at `0x80135810` (196 bytes)
/// - Symbol: `dAcPy_c::checkCliffHangFootGround()`
/// - Evidence: `work/ghidra/main-gb/export/80135810_FUN_80135810.c`
///
/// # Arguments
/// * `object` - ride actor; `+0xAC..+0xB4` is the position and `+0x38F` the
///   layer byte.
///
/// # Returns
/// `1` when the snap fired, `0` otherwise.
///
/// # Side effects
/// Calls `0x800757B0`, `0x80132530`, `0x80070BF0`, then writes `+0xB0`,
/// `+0x1538` and posts `0x80375C2C`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the probe, the height test and the material test (`>> 16 & 0xFF`)
/// are literal.
pub unsafe fn d_ac_py_check_cliff_hang_foot_ground(object: usize) -> u32 {
    let mut probe = crate::platform::GuestLocal::at_frame(0x08, [0f32; 5]);
    if platform::call5(
        W102_FUN_800757B0,
        (object + 0xAC) as u32,
        probe.as_mut_ptr() as u32,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        1,
        0xFFFF_FFFF,
    ) == 0
    {
        return 0;
    }
    let ground = (crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64 - call_u32_f64(FUN_80132530, object as u32))
        as f32 as f64;
    if ground < probe[0] as f64 {
        let material = crate::game::stage::call_f64_f64_u32(
            W98_FUN_80070BF0,
            crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
            probe[0] as f64,
            crate::game::layouts::DActor::at(object as usize).layer() as u32,
        );
        if (material >> 16) & 0xFF != 8 {
            crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(ground as f32);
            crate::game::layouts::DAcPy::at(object as usize).set_unk_1538(10);
            vcall60_2(object, 0x294, W102_DAT_80375C2C as u32, 0);
            return 1;
        }
    }
    0
}

/// Commits a ride landing when the probe surface is below the feet.
///
/// # Original
/// - Ghidra: `FUN_801358E0` at `0x801358E0` (224 bytes)
/// - Symbol: `dAcPy_c::checkCliffHangWater()`
/// - Evidence: `work/ghidra/main-gb/export/801358e0_FUN_801358e0.c`
///
/// # Arguments
/// * `object` - ride actor; `+0xAC..+0xB4` is the position and `+0x38F` the
///   layer byte.
///
/// # Returns
/// `1` when the landing committed, `0` otherwise.
///
/// # Side effects
/// Calls `0x80132530`, `0x80075270`, `0x800552D0`; on success writes `+0xB0`,
/// sets flag `0x4000` at `+0x10D4`, writes `+0x1538` and posts `0x80375E6C`.
///
/// # Safety
/// `object` and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the probe result, the surface comparison and the flag set are
/// literal; `0x80132530` is printed without its actor and is forwarded by
/// inference.
pub unsafe fn d_ac_py_check_cliff_hang_water(object: usize) -> u32 {
    let ground = (crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64 - call_u32_f64(FUN_80132530, object as u32))
        as f32 as f64;
    let mut probe = crate::platform::GuestLocal::at_frame(0x08, [0f32; 5]);
    let hit = call_f64_f64_u32_u32_ret(
        W102_FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        ground,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        probe.as_mut_ptr() as u32,
    );
    if (hit & 0xFF) != 1 {
        return 0;
    }
    let lift = call_u32_f64(FUN_80132530, object as u32);
    let floor = call_u32_f64(FUN_800552D0, object as u32);
    if (floor - lift) as f32 <= probe[0] {
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(ground as f32);
        let flags = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
        crate::game::layouts::DaPlBase::at(object as usize).set_flags_10d4(flags | 0x4000);
        crate::game::layouts::DAcPy::at(object as usize).set_unk_1538(10);
        vcall60_2(object, 0x294, G_80375E6C as u32, 3);
        return 1;
    }
    0
}

/// Runs the ride's ground/lean frame: three contact probes, then the lean and
/// turn hand-off.
///
/// # Original
/// - Ghidra: `FUN_801359C0` at `0x801359C0` (608 bytes)
/// - Symbol: `dAcPy_c::KaniAction_Hang()`
/// - Evidence: `work/ghidra/main-gb/export/801359c0_FUN_801359c0.c`
///
/// # Arguments
/// * `object` - ride actor; `+0x2A64` is the ride object, `+0x348` the facing
///   index, `+0x10D4` the input word and `+0x2048..+0x2054` the three mounted
///   counters.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80056C70`, `0x80135810`, `0x801358E0`, `0x80132580`, the ride
/// helpers `0x801352C0`/`0x80135350`/`0x801353B0`/`0x80134D30`/`0x80135070`,
/// controller slots `+0x5C`/`+0x8C` and `0x80169020`/`0x801690E0`.
///
/// # Safety
/// `object`, its ride object and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the two `+0x5C` calls differ
/// in float operand count exactly as the export prints them, and the `+0x8C`
/// receiver is forwarded by inference.
pub unsafe fn d_ac_py_kani_action_hang(object: usize) {
    platform::call2(W98_FUN_80056C70, object as u32, 0x37);
    if crate::platform::in_frame(0x8013_5810, || d_ac_py_check_cliff_hang_foot_ground(object)) != 0
        || crate::platform::in_frame(0x8013_58E0, || d_ac_py_check_cliff_hang_water(object)) != 0
        || crate::platform::in_frame(0x8013_2580, || d_ac_py_set_kani_hang_to_vine_action(object)) != 0
    {
        return;
    }
    let flags = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
    if flags & 1 == 0 {
        crate::platform::in_frame(0x8013_5350, || d_ac_py_set_kani_action_hang_fall(object));
        return;
    }
    if crate::game::layouts::DAcPy::at(object as usize).unk_204c() == 1
        && (crate::game::layouts::DAcPy::at(object as usize).unk_2048() as i32) == 0
        && crate::game::layouts::DAcPy::at(object as usize).unk_2054() == 1
    {
        d_ac_py_set_kani_action_jump_hang(object);
        return;
    }
    d_ac_py_set_kani_move_speed(object, 0);
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(crate::game::layouts::DBaseActor::at(object as usize).forward_speed_target());
    let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    if crate::game::layouts::DBaseActor::at(object as usize).forward_speed_target() == read_f32(W98_R2_5928_ZERO) {
        let variant = (DPyMdlBase::at(model).unk_154()) as i32;
        if variant == 0x46 {
            if platform::call1(FUN_80169020, (model + 0x28) as u32) != 0 {
                // inferred: the receiver sits in `r3` and is not printed.
                let slot = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
                let apply = crate::platform::guest_fn!(slot, fn(f64, f64, f64, usize, u32));
                apply(
                    read_f32(G_803710CC) as f64,
                    read_f32(G_803710D0) as f64,
                    read_f32(W98_R2_5928_ZERO) as f64,
                    model,
                    0x40,
                );
            }
        } else if variant != 0x40 {
            let slot = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
            let apply = crate::platform::guest_fn!(slot, fn(f64, f64, f64, usize, u32));
            apply(
                read_f32(G_803710CC) as f64,
                read_f32(G_803710D0) as f64,
                0.0f64,
                model,
                0x40,
            );
        }
    } else {
        wm_movecliff_effect_b(object);
        let mut turn = crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as f64;
        if (crate::game::layouts::DBaseActor::at(object as usize).forward_speed().abs() as f64) < read_f32(W98_R2_591C_HALF) as f64 {
            turn = read_f32(W98_R2_591C_HALF) as f64;
        }
        if (read_f32(W98_R2_58A4_1_5) as f64) < turn {
            turn = read_f32(W98_R2_58A4_1_5) as f64;
        }
        let facing = crate::game::layouts::DActor::at(object as usize).facing() as usize;
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        let anim_id = platform::read_u32(W104_R2_5770 + facing * 4);
        if (DPyMdlBase::at(model).unk_154()) as i32 != anim_id as i32 {
            let slot = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
            let apply = crate::platform::guest_fn!(slot, fn(usize, u32, f64, f64, f64));
            apply(
                model,
                anim_id,
                turn,
                read_f32(W98_R2_5900_TEN) as f64,
                read_f32(W98_R2_5928_ZERO) as f64,
            );
        }
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        let slot = platform::read_u32(platform::read_u32(model) as usize + 0x8C) as usize;
        let apply = crate::platform::guest_fn!(slot, fn(usize, f64));
        apply(model, turn);
        let model = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
        if call_f64_u32(
            FUN_801690E0,
            read_f32(W98_R2_58FC_ONE) as f64,
            (model + 0x28) as u32,
        ) != 0
        {
            platform::call3(W98_FUN_80057E70, object as u32, 0x131, 0);
        }
    }
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 2 == 0 {
        let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
        if platform::call1(W98_FUN_8005E4F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
            || (platform::call2(
                W102_FUN_8005E7A0,
                (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
                record.as_mut_ptr() as u32,
            ) != 0
                && platform::call2(
                    FUN_800557E0,
                    object as u32,
                    (record[0] & 0xFF) as u32,
                ) != 0)
        {
            d_ac_py_set_kani_action_hang_up(object);
        }
    }
}

/// Runs the ride's trick/landing attempt and commits the achieved height.
///
/// # Original
/// - Ghidra: `FUN_801363C0` at `0x801363C0` (644 bytes)
/// - Symbol: `dAcPy_c::setTarzanRopeJump()`
/// - Evidence: `work/ghidra/main-gb/export/801363c0_FUN_801363c0.c`
///
/// # Arguments
/// * `object` - ride actor; `+0x1510`/`+0x1514` are the target and achieved
///   heights, `+0x348` the facing index and `+0x10D4` the input word.
///
/// # Returns
/// `1` when the attempt committed, `0` when the sub-controller released it.
///
/// # Side effects
/// Writes `+0x348`, `+0x106C`, `+0x10C`; calls `0x801396C0`, slots
/// `+0x434`/`+0x294`, `0x80056C70` and `0x8005E510`/`0x8005E520`.
///
/// # Safety
/// `object`, its `+0xEA4` sub-controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the height ladder and every constant are literal; the three SDA
/// values are kept as raw reads because their roles are not proven.
pub unsafe fn d_ac_py_set_tarzan_rope_jump(object: usize) -> u32 {
    if platform::call1(FUN_8005E780, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
        && platform::call1(W102_FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
    {
        return 0;
    }
    let half = read_f32(W98_R2_591C_HALF);
    let zero = read_f32(W98_R2_5928_ZERO);
    let mut height = read_f32(R2_7838_3_628);
    let mut speed = zero as f64;
    if crate::game::layouts::DaPlBase::at(object as usize).flags_10d4() & 2 == 0 {
        let mut target = crate::game::layouts::DAcPy::at(object as usize).unk_1510() as f64;
        if platform::call1(FUN_8005E510, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            if platform::call1(FUN_8005E520, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
                target = (target + read_f32(W98_R2_58A4_1_5) as f64) as f32 as f64;
            }
        } else {
            target = (target - read_f32(W98_R2_58A4_1_5) as f64) as f32 as f64;
        }
        if zero as f64 <= target {
            if target <= zero as f64 {
                let probe = platform::call1(W102_FUN_80057650, object as u32) as usize;
                let facing = read_f32(
                    WM_FACING_SCALE_TABLE + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4,
                );
                speed = (facing * DAcPyCProbe::at(probe).unk_0()) as f64;
            } else {
                speed = read_f32(W98_R2_5914_FOUR) as f64;
                if target <= speed {
                    speed = target;
                    if target < half as f64 {
                        speed = half as f64;
                    }
                }
            }
        } else {
            speed = read_f32(W102_R2_5898) as f64;
            if speed <= target {
                speed = target;
                if (read_f32(R2_58B4_NEG0_5) as f64) < target {
                    speed = read_f32(R2_58B4_NEG0_5) as f64;
                }
            }
        }
        height = crate::game::layouts::DAcPy::at(object as usize).unk_1514();
    }
    let facing =
        read_f32(WM_FACING_SCALE_TABLE + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4);
    if d_ac_py_set_ride_off_player_jump(height as f64, speed, object as u32) == 0 {
        if platform::call1(W102_FUN_8005E6F0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            return 0;
        }
        vcall60_2(object, 0x434, 0x1D, 0);
        if ((speed * facing as f64) as f32) < zero {
            crate::game::layouts::DActor::at(object as usize).set_facing(crate::game::layouts::DActor::at(object as usize).facing() ^ 1);
        }
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_106c(10);
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(speed as f32);
        // inferred: the four-word record is (name, height, 1, 1).
        let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
        record[0] = W102_DAT_803089B0 as u32;
        record[1] = height.to_bits();
        record[2] = 1;
        record[3] = 1;
        vcall60_2(object, 0x294, W102_DAT_80375C6C as u32, record.as_ptr() as u32);
        platform::call2(W98_FUN_80056C70, object as u32, 0x88);
        return 1;
    }
    vcall60_2(object, 0x434, 0x1D, 0);
    if ((speed * facing as f64) as f32) < zero {
        crate::game::layouts::DActor::at(object as usize).set_facing(crate::game::layouts::DActor::at(object as usize).facing() ^ 1);
    }
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_106c(10);
    1
}

/// Forwards the ride's action delay/event to `0x80137590` and clears `+0x14AC`.
///
/// # Original
/// - Ghidra: `FUN_80137550` at `0x80137550` (52 bytes)
/// - Symbol: `dAcPy_c::setQuakeAction(int, dAcPy_c::QuakeMode_e)`
/// - Evidence: `work/ghidra/main-gb/export/80137550_FUN_80137550.c`
///
/// # Arguments
/// * `object` - player.
/// * `delay` - forwarded countdown word.
/// * `event_value` - forwarded second event payload.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`d_ac_py_set_quake_action_local`] and writes `0` at `+0x14AC`.
///
/// # Safety
/// `object`, its `+0x1464` sub-object and the event vtable must be live.
///
/// # Confidence
/// medium - the store is literal; the export prints the `0x80137590` call with
/// no arguments, so the two payload words are forwarded by inference from the
/// callee's signature.
pub unsafe fn d_ac_py_set_quake_action(object: usize, delay: u32, event_value: u32) {
    d_ac_py_set_quake_action_local(object, delay, event_value);
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_14ac(0);
}

/// Applies the ride variant recorded in `+0x14A0` and seeds its rates.
///
/// # Original
/// - Ghidra: `FUN_80137E20` at `0x80137E20` (676 bytes)
/// - Symbol: `dAcPy_c::initializeState_FlyDamage()`
/// - Evidence: `work/ghidra/main-gb/export/80137e20_FUN_80137e20.c`
///
/// # Arguments
/// * `object` - player actor; `+0x14A0` packs the variant in its low byte and
///   the silent flag in bit `0x100`, `+0x348` is the facing index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2514`, `+0x14A4`, `+0x14A8`, `+0x348`, `+0xEC`, `+0x10C`,
/// `+0x110`, `+0x114`, `+0x118` and `+0x102`; calls slots `+0x5C`,
/// `+0x434`, `+0x3C4` and `+0x444`.
///
/// # Safety
/// `object`, its controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the variant ladder and every constant are literal; the two `+0x5C`
/// calls print only float/pointer operands, so the receiver in `r3` is
/// forwarded by inference.
pub unsafe fn d_ac_py_initialize_state_fly_damage(object: usize) {
    let packed = crate::game::layouts::DaPlBase::at(object as usize).unk_14a0();
    let index = packed & 0xFF;
    let zero = read_f32(W98_R2_5928_ZERO);
    crate::game::layouts::DAcPy::at(object as usize).set_unk_2514(index);
    let controller = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let anim_id = platform::read_u8(W104_R2_5750 + index as usize) as u32;
    let base = WM_VECTOR_TABLE + anim_id as usize * 12;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        DAcPyCBase::at(base as usize).unk_0() as f64,
        zero as f64,
        zero as f64,
        anim_id,
    );
    if packed & 0x100 == 0 {
        vcall60_2(object, 0x434, 0x35, 0);
        if index < 2 {
            platform::call3(W98_FUN_80057E70, object as u32, 0x142, 0);
        } else {
            platform::call3(W98_FUN_80057E70, object as u32, 0x143, 0);
        }
    }
    let facing =
        read_f32(WM_FACING_SCALE_TABLE + crate::game::layouts::DActor::at(object as usize).facing() as usize * 4);
    let mirror =
        read_f32(WM_FACING_SCALE_TABLE + ((index ^ 1) & 1) as usize * 4);
    if index < 2 {
        let turn = facing * read_f32(W104_DAT_8032535C);
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(platform::read_u32(W98_R2_5928_ZERO)));
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(5);
        crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(mirror * turn);
    } else {
        platform::call2(FUN_8005E3B0, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(0);
        let speed = (facing * mirror) as f64;
        if (crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32) == 3 {
            vcall_f64_f64_f64_u32(
                controller,
                0x5C,
                read_f32(G_80371348) as f64,
                read_f32(G_8037134C) as f64,
                zero as f64,
                0x75,
            );
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a8(0x1E);
            if zero as f64 <= speed {
                crate::game::layouts::DActor::at(object as usize).set_facing(0);
            } else {
                crate::game::layouts::DActor::at(object as usize).set_facing(1);
            }
        }
        match index {
            2 | 3 => {
                crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed((speed * read_f32(W104_DAT_80325350) as f64) as f32);
                crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(platform::read_u32(W104_DAT_8032534C)));
            }
            4 | 5 => {
                let flags = crate::game::layouts::DaPlBase::at(object as usize).flags_10d4();
                if flags & 1 == 0 {
                    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(speed as f32);
                } else {
                    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed((speed * read_f32(W104_DAT_80325358) as f64) as f32);
                }
                crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(platform::read_u32(W104_DAT_80325354)));
            }
            6 => {
                let vertical = platform::read_u32(W98_R2_5918_TWO);
                crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(speed as f32);
                crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(vertical));
            }
            _ => {}
        }
    }
    crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed_target(f32::from_bits(crate::game::layouts::DBaseActor::at(object as usize).forward_speed().to_bits()));
    let velocity = vcall60_0(object, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(DAcPyCVelocity::at(velocity).unk_0());
    crate::game::layouts::DBaseActor::at(object as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    let angle = vcall60_1(object, 0x444, crate::game::layouts::DActor::at(object as usize).facing() as u32);
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_y((angle as u16) as i16);
}

/// Commits a slide contact and publishes the corrected height.
///
/// # Original
/// - Ghidra: `FUN_801396C0` at `0x801396C0` (268 bytes)
/// - Symbol: `dAcPy_c::setRideOffPlayerJump(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/801396c0_FUN_801396c0.c`
///
/// # Arguments
/// * `height` - incoming height; replaced by `0.0` when the contact lowers the
///   actor.
/// * `speed` - second double forwarded to `0x80146D00`.
/// * `object` - actor whose `+0xAC..+0xC0` position is corrected.
///
/// # Returns
/// The `0x80146D00` result, or `0` when the sub-controller released the frame.
///
/// # Side effects
/// Calls `0x8005E780`, `0x80075CA0`, the `+0xF8` height slot and
/// `0x80055D00`; may write `+0xB0` and `+0xB8..+0xC0`.
///
/// # Safety
/// `object`, its `+0xEA4` sub-controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the probe, the height subtraction and the three position stores are
/// literal; the `+0xF8` slot is read as a double because the export casts the
/// call result directly.
pub unsafe fn d_ac_py_set_ride_off_player_jump(height: f64, speed: f64, object: u32) -> u32 {
    let object = object as usize;
    if platform::call1(FUN_8005E780, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
    record[0] = DBaseActor::at(object as usize).pos().x().to_bits();
    record[1] = (read_f32(W98_R2_58FC_ONE) + DBaseActor::at(object as usize).pos().y()).to_bits();
    record[2] = DBaseActor::at(object as usize).pos().z().to_bits();
    let mut surface = crate::platform::GuestLocal::<f32>::new( 0f32);
    let mut value = height;
    if platform::call4(
        W102_FUN_80075CA0,
        record.as_ptr() as u32,
        ((surface.as_mut_ptr() as *mut f32)) as u32,
        DActor::at(object as usize).layer() as u32,
        1,
    ) != 0
    {
        let vtable = platform::read_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
        let entry = ActUnk801396c0VtableView::at(vtable).unk_f8() as usize;
        let height_of = crate::platform::guest_fn!(entry, fn(usize) -> f64);
        let drop = height_of(object);
        *surface -= (read_f32(W98_R2_58FC_ONE) as f64 + drop) as f32;
        if *surface < DBaseActor::at(object as usize).pos().y() {
            DBaseActor::at(object as usize).pos().set_y(*surface);
            value = read_f32(W98_R2_5928_ZERO) as f64;
            DBaseActor::at(object as usize).prev_pos().set_x(f32::from_bits(DBaseActor::at(object as usize).pos().x().to_bits()));
            DBaseActor::at(object as usize).prev_pos().set_y(*surface);
            DBaseActor::at(object as usize).prev_pos().set_z(f32::from_bits(DBaseActor::at(object as usize).pos().z().to_bits()));
        }
    }
    platform::call1(W102_FUN_80055D00, object as u32);
    call_f64_f64_u32_u32_ret(W104_FUN_80146D00, value, speed, object as u32, 0)
}

/// Clears the ride attach flag and applies the dismount record.
///
/// # Original
/// - Ghidra: `FUN_8013A880` at `0x8013A880` (160 bytes)
/// - Symbol: `dAcPy_c::setCarryPlayerMode_Move(float)`
/// - Evidence: `work/ghidra/main-gb/export/8013a880_FUN_8013a880.c`
///
/// # Arguments
/// * `value` - first float operand of the controller call and of
///   `0x800D6940`.
/// * `object` - ride actor; `+0x2A64` is the controller and `+0xDE8` the attach
///   child.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit `0x80` at `controller+0x17C`, calls slot `+0x5C` with three
/// floats, writes state `0` at `+0x14A4`, calls `0x8013AAA0` and forwards the
/// child's word to `0x800D6940`.
///
/// # Safety
/// `object`, its controller and the attach child must be live.
///
/// # Confidence
/// medium - every store and call is literal; the controller receiver is printed
/// as the fourth operand and is transcribed in that order.
pub unsafe fn d_ac_py_set_carry_player_mode_move(value: f64, object: usize) {
    let controller = DAcPy::at(object as usize).model() as usize;
    let flags = DPyMdlBase::at(controller).unk_17c();
    DPyMdlBase::at(controller).set_unk_17c(flags & !0x80);
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(W93_DATA_80370DCC) as f64,
        value,
        read_f32(W98_R2_5928_ZERO) as f64,
        0,
    );
    DaPlBase::at(object as usize).set_unk_14a4(0);
    let link = d_ac_py_get_ride_player(object);
    if link != 0 {
        let child = DaPlBase::at(link as usize).model_mng() as usize;
        let word = DPyMdlMng::at(child).model();
        let _ = call_f64_u32(W104_FUN_800D6940, value, word);
    }
}

/// Publishes the horizontal ride distance and the mount offsets.
///
/// # Original
/// - Ghidra: `FUN_8013BB90` at `0x8013BB90` (572 bytes)
/// - Symbol: `dAcPy_c::createFireBall(int)`
/// - Evidence: `work/ghidra/main-gb/export/8013bb90_FUN_8013bb90.c`
///
/// # Arguments
/// * `object` - player actor; `+0x2A64` is the ride object, `+0x27CC` the
///   effect slot and `+0x1090` the mode byte.
/// * `variant` - packed into bits `16..` of the event word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the ride slot `+0x50` twice, `0x801C0BD0`, `0x801C0540`,
/// `0x8016F130`, `0x802BE470` (square root), `0x80101AA0` and
/// `0x80064610` with the wrapped position.
///
/// # Safety
/// `object`, its ride object and the two stack matrices must stay live.
///
/// # Confidence
/// medium - the matrix chain, the distance and the event packing are literal;
/// the `0x802BE470` call is read as a square root because it is followed by the
/// `0x80101AA0` wrap.
pub unsafe fn d_ac_py_create_fire_ball(object: usize, variant: u32) {
    let ride = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    let vtable = platform::read_u32(ride) as usize;
    let bind = crate::platform::guest_fn!(
        ActUnk8013bb90VtableView::at(vtable).unk_50() as usize,
        fn(usize, usize, u32)
    );
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x68, [0u8; 0x30]);
    let mut tilt = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u8; 0x30]);
    let mut first = crate::platform::GuestLocal::at_frame_unwritten(0x2C, [0f32; 3]);
    let mut second = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
    bind(ride, matrix.as_mut_ptr() as usize, 0xB);
    w103_call_f64x3_u32(
        W103_FUN_801C0BD0,
        read_f32(R2_58BC_NEG1) as f64,
        read_f32(W98_R2_5914_FOUR) as f64,
        read_f32(W98_R2_5914_FOUR) as f64,
        tilt.as_mut_ptr() as u32,
    );
    platform::call3(
        W103_FUN_801C0540,
        matrix.as_ptr() as u32,
        tilt.as_ptr() as u32,
        matrix.as_ptr() as u32,
    );
    platform::call2(
        W103_FUN_8016F130,
        matrix.as_ptr() as u32,
        first.as_mut_ptr() as u32,
    );
    bind(ride, matrix.as_mut_ptr() as usize, 0);
    platform::call2(
        W103_FUN_8016F130,
        matrix.as_ptr() as u32,
        second.as_mut_ptr() as u32,
    );
    let dx = first[0] - second[0];
    let dz = first[2] - second[2];
    let distance = w104_call_f64_ret(W100_FUN_802BE470, (dx * dx + dz * dz) as f64);
    let slot = crate::game::layouts::DAcPy::at(object as usize).unk_27cc() as usize;
    let loop_x = platform::guest_fn!(0x8010_1AA0usize, fn(f32) -> f32);
    let y = first[1];
    let z = crate::game::layouts::DBaseActor::at(object).pos().z();
    let dx = platform::fmuls(read_f32(WM_FACING_SCALE_TABLE + slot * 4) as f64, distance);
    let wrapped = loop_x(second[0] + dx);
    let mut point = first;
    point[0] = wrapped;
    point[1] = y;
    point[2] = z;
    let packed = (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8
        as u32
        | (crate::game::layouts::DAcPy::at(object as usize).unk_27cc() as u32) << 4
        | (crate::game::layouts::DActor::at(object as usize).layer() as u32) << 8
        | variant << 16
        | (crate::game::layouts::DaPlBase::at(object as usize).unk_1035() as u32) << 12;
    let mode = crate::game::layouts::DaPlBase::at(object as usize).powerup() as i32;
    if mode == 2 {
        platform::call3(W98_FUN_80057E70, object as u32, 0x117, 0);
        platform::call5(FUN_80064610, 0x69, packed, point.as_ptr() as u32, 0, 0);
    } else if (mode as u32).wrapping_sub(5) < 2 {
        platform::call3(W98_FUN_80057E70, object as u32, 0x11F, 0);
        platform::call5(FUN_80064610, 0x68, packed, point.as_ptr() as u32, 0, 0);
    }
}

/// Scans the class-`2` actor list for the nearest ride anchor.
///
/// # Original
/// - Ghidra: `FUN_8013E850` at `0x8013E850` (204 bytes)
/// - Symbol: `dAcPy_c::searchDoorActor()`
/// - Evidence: `work/ghidra/main-gb/export/8013e850_FUN_8013e850.c`
///
/// # Arguments
/// * `object` - player actor; `+0xAC..+0xB0` is the position.
///
/// # Returns
/// `1` when an anchor was found, `0` when the list ended.
///
/// # Side effects
/// Writes the anchor's first word at `+0x100C` (zero when the list ends) and
/// calls `0x80162DB0` repeatedly.
///
/// # Safety
/// `object` must be live and `0x80162DB0` must accept `(2, previous)`.
///
/// # Confidence
/// medium - the loop guard, the two kind tests and both distance tests are
/// literal; `0x80162DB0`'s first argument is the class id printed by the
/// export.
pub unsafe fn d_ac_py_search_door_actor(object: usize) -> u32 {
    let limit = read_f32(W102_R2_584C) as f64;
    let mut candidate: usize = 0;
    loop {
        candidate = platform::call2(W104_FUN_80162DB0, 2, candidate as u32) as usize;
        if candidate == 0 {
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_100c(0);
            return 0;
        }
        let kind = FBase::at(candidate as usize).profile_name();
        let near = limit > (DBaseActor::at(candidate as usize).pos().x() - crate::game::layouts::DBaseActor::at(object as usize).pos().x()).abs() as f64
            && limit > (DBaseActor::at(candidate as usize).pos().y() - crate::game::layouts::DBaseActor::at(object as usize).pos().y()).abs() as f64;
        if (kind.wrapping_sub(0xE6) <= 2 || kind == 0xE4) && near {
            break;
        }
    }
    crate::game::layouts::DaPlBase::at(object as usize).set_unk_100c(FBase::at(candidate as usize).id());
    1
}

/// Advances the three-phase partner sequence at `+0x1458`/`+0x145C`.
///
/// # Original
/// - Ghidra: `FUN_8013EFF0` at `0x8013EFF0` (268 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoInVine()`
/// - Evidence: `work/ghidra/main-gb/export/8013eff0_FUN_8013eff0.c`
///
/// # Arguments
/// * `object` - player actor; `+0x1458` is the phase and `+0x145C` its
///   countdown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Phase `0` seeds `0x1E` when `0x8005D090` reports the partner, phase `1` runs
/// `0x8005D0D0` and seeds `0x5F`, phase `2` raises `+0xB0`, runs
/// [`d_ac_py_set_ivy_hang_effect`] and [`d_ac_py_set_vine_walk_se`], clears `0x8006EF40` and may post
/// `0x80375FF0`.
///
/// # Safety
/// `object`, the `r13 - 0x59EC` manager and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the three phases and every constant are literal; `0x80132340` is
/// printed without its actor and is forwarded by inference.
pub unsafe fn d_ac_py_execute_state_demo_in_vine(object: usize) {
    let phase = crate::game::layouts::DaPlBase::at(object as usize).unk_1458() as i32;
    if phase == 0 {
        if (crate::game::layouts::DaPlBase::at(object as usize).unk_145c() as i32) == 0
            && platform::call2(
                W98_FUN_8005D090,
                platform::read_u32(SDA_59EC_PTR),
                (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as u32,
            ) != 0
        {
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_145c(0x1E);
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_1458((phase + 1) as u32);
        }
    } else if phase == 1 {
        if (crate::game::layouts::DaPlBase::at(object as usize).unk_145c() as i32) == 0 {
            platform::call1(W98_FUN_8005D0D0, platform::read_u32(SDA_59EC_PTR));
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_145c(0x5F);
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_1458((phase + 1) as u32);
        }
    } else if phase == 2 {
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(crate::game::layouts::DBaseActor::at(object as usize).pos().y() + read_f32(W98_R2_58FC_ONE));
        d_ac_py_set_ivy_hang_effect(object);
        d_ac_py_set_vine_walk_se(object);
        platform::call2(W102_FUN_8006EF40, (object + 0x1EC) as u32, 0);
        if (crate::game::layouts::DaPlBase::at(object as usize).unk_145c() as i32) == 0 {
            platform::call1(W98_FUN_8004E1A0, object as u32);
            vcall60_2(object, 0x294, DATA_80375FF0 as u32, 1);
        }
    }
}
/// Pointer-to-member forwarder with the descriptor at `first + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8014A690` at `0x8014A690` (48 bytes)
/// - Symbol: `sFStateID_c<dAcPy_c>::executeState(dAcPy_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/8014a690_FUN_8014a690.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
///   `bl 0x802DCBFC`.
///
/// # Arguments
/// - `first`: descriptor base (`r3`); the `+0x18` record is handed to the
///   dispatcher in place of `r12`.
/// - `second`: object passed in both `r3` and `r4` of the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One dispatched tail call.
///
/// # Safety
/// `first + 0x18` must hold a readable three-word descriptor and `second` must
/// be the object that descriptor adjusts.
///
/// # Confidence
/// high - the four register instructions are literal.
pub unsafe fn s_f_state_id_d_ac_py_execute_state(first: u32, second: u32) {
    let _ = interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second pointer-to-member forwarder: identical to [`s_f_state_id_d_ac_py_execute_state`] except that
/// the descriptor is at `first + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8014A6C0` at `0x8014A6C0` (48 bytes)
/// - Symbol: `sFStateID_c<dAcPy_c>::finalizeState(dAcPy_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/8014a6c0_FUN_8014a6c0.c`
/// - observed: the same body with `addi r12,r5,0x24`.
///
/// # Arguments
/// Same as [`s_f_state_id_d_ac_py_execute_state`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One dispatched tail call.
///
/// # Safety
/// Same requirements as [`s_f_state_id_d_ac_py_execute_state`], with the descriptor at `first + 0x24`.
///
/// # Confidence
/// high - the four register instructions are literal.
pub unsafe fn s_f_state_id_d_ac_py_finalize_state(first: u32, second: u32) {
    let _ = interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Multiplies three scaled axis values by the actor's three-way quad.
///
/// Each output component is the product of one `0x80145980` output component
/// (the `+0xDC..+0xE4` vector scaled by `+0x1544`) and the matching
/// `0x800541C0` component (`(base + +0x39C, base - +0x39C, base + +0x39C)`).
///
/// # Original
/// - Ghidra: `FUN_801459B0` at `0x801459B0` (168 bytes)
/// - Symbol: `dAcPy_c::getModelScale()`
/// - Evidence: `work/ghidra/main-gb/export/801459b0_FUN_801459b0.c`
///
/// # Arguments
/// - `out`: three writable floats.
/// - `actor`: player with `+0xDC`, `+0xE0`, `+0xE4`, `+0x39C` and
///   `+0x1544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `out[0..3]`; the two helpers only write the scratch buffers.
///
/// # Safety
/// `out` must be a live 12-byte buffer and `actor` live.
///
/// # Confidence
/// medium - the three call pairs, the component indices and the multiplies are
/// literal; the export places the two scratch buffers at three overlapping
/// stack slots, so the loop models three explicit pairs rather than one
/// vector op.
pub unsafe fn d_ac_py_get_model_scale(out: usize, actor: usize) {
    let mut scaled = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut quad = crate::platform::GuestLocal::new( [0f32; 3]);
    for component in 0..3usize {
        platform::call2(
            W107_FUN_80145980,
            scaled.as_mut_ptr() as u32,
            actor as u32,
        );
        platform::call2(W107_FUN_800541C0, quad.as_mut_ptr() as u32, actor as u32);
        write_f32(out + component * 4, scaled[component] * quad[component]);
    }
}

/// Retires the actor's two `+0x27E8`/`+0x27F0` state slots.
///
/// For each of the two four-byte slots the mode word at `+0x27E8` decides
/// whether the slot is cleared: mode `2` clears it when the actor is on the
/// ground or bit `0` of `+0x10D4` is set, mode `1` only on that bit. A live
/// slot is stepped through `0x80052ED0` first, and when it was cleared the
/// dispatcher is told to stop sound channel `0` or `1`.
///
/// # Original
/// - Ghidra: `FUN_801472F0` at `0x801472F0` (244 bytes)
/// - Symbol: `dAcPy_c::calcInvalidKeyTimer()`
/// - Evidence: `work/ghidra/main-gb/export/801472f0_FUN_801472f0.c`
///
/// # Arguments
/// - `actor`: player; the slots start at `+0x27E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears slot words, calls `0x80052ED0` on each live slot and
/// `0x8005E460(+0xEA4, channel)` on every slot it retires.
///
/// # Safety
/// `actor` must be live for the whole loop.
///
/// # Confidence
/// medium - every comparison and store is literal; the slot mode/role names
/// are inferred from the two-channel shutdown that follows.
pub unsafe fn d_ac_py_calc_invalid_key_timer(actor: usize) {
    let zero = read_f32(R2_5928_ZERO);
    for slot in 0..2usize {
        let base = actor + slot * 4;
        if DAcPyCBase::at(base as usize).unk_27f0() != 0 {
            let mode = DAcPyCBase::at(base as usize).unk_27e8();
            let grounded = crate::game::layouts::DaPlBase::at(actor as usize).flags_10d4() & 1 != 0;
            if mode == 2 {
                if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= zero || grounded {
                    DAcPyCBase::at(base as usize).set_unk_27f0(0);
                }
            } else if mode == 1 && grounded {
                DAcPyCBase::at(base as usize).set_unk_27f0(0);
            }
            platform::call1(FUN_80052ED0, (actor + 0x27F0 + slot * 4) as u32);
            if DAcPyCBase::at(base as usize).unk_27f0() == 0 {
                platform::call2(FUN_8005E460, (actor + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, slot as u32);
            }
        }
    }
}

/// Reports the nearest of the other live players.
///
/// Players whose bit is set in the `r13 - 0x59D8` mask, that exist, are not
/// the caller and pass `0x80147B60`, are measured in the horizontal plane
/// with `0x802BE470`. The closest distance replaces the `1600.0` sentinel and
/// is published through the `out` pointer.
///
/// # Original
/// - Ghidra: `FUN_80147700` at `0x80147700` (276 bytes)
/// - Symbol: `dAcPy_c::searchKinopioNearPlayer(float*)`
/// - Evidence: `work/ghidra/main-gb/export/80147700_FUN_80147700.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3` is the caller actor and
///   `r4` the `out` pointer the export printed as that helper's "return".
///
/// # Arguments
/// - `actor`: caller actor (incoming `r3`).
/// - `out`: optional float destination (incoming `r4`); written only on a hit,
///   and only when the word is non-zero.
///
/// # Returns
/// `1` when a player closer than `1600.0` was found, otherwise `0`.
///
/// # Side effects
/// Up to four `0x8005F900`/`0x80147B60` pairs, four square roots and one
/// conditional float store.
///
/// # Safety
/// `out` must be `0` or a writable float, and the `r13 - 0x59D8` mask must be
/// readable.
///
/// # Confidence
/// medium - the loop, mask test and comparison are literal; the actor/out
/// roles follow the incoming `r3`/`r4`.
pub unsafe fn d_ac_py_search_kinopio_near_player(actor: usize, out: usize) -> u32 {
    let limit = read_f32(W107_R2_56AC_1600) as f64;
    let mut best = limit;
    let mask = platform::read_u8(SDA_BASE - 0x59D8) as u32;
    for index in 0..4u32 {
        if mask & (1 << index) == 0 {
            continue;
        }
        let other = platform::call1(W107_FUN_8005F900, index) as usize;
        if other == 0 || other == actor || platform::call1(W107_FUN_80147B60, other as u32) == 0 {
            continue;
        }
        let dy = DBaseActor::at(other).pos().y() - crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
        let dx = DBaseActor::at(other).pos().x() - crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
        let distance = call_f64_f64(W107_FUN_802BE470, (dx * dx + dy * dy) as f64);
        if distance < best {
            best = distance;
        }
    }
    if best < limit {
        if out != 0 {
            write_f32(out, best as f32);
        }
        1
    } else {
        0
    }
}

/// Derives the pose byte and the three `+0xDC..+0xE4` scale values from the
/// phase fields.
///
/// The phase byte `+0x153E` is folded into `index = 6 - byte / 6` (clamped at
/// `0`). Phase `0` resets `+0xDC/+0xE0/+0xE4` to `1.0` and `+0x2A74` to `0.0`.
/// Otherwise pose id `+0x153F` selects one of the five-float records at
/// `0x802F4F18`, and the record is blended with the weight
/// `0x802F4EF8[index]` as `value * (1 - w) + next * w`. Flag `0x34` also
/// receives the fifth component into `+0x2A74`.
///
/// # Original
/// - Ghidra: `FUN_80140FF0` at `0x80140FF0` (336 bytes)
/// - Symbol: `dAcPy_c::change_reverse_scale_set()`
/// - Evidence: `work/ghidra/main-gb/export/80140ff0_FUN_80140ff0.c`
///
/// # Arguments
/// - `this`: player with `+0xDC`, `+0xE0`, `+0xE4`, `+0x153E`,
///   `+0x153F` and `+0x2A74`.
///
/// # Returns
/// The clamped phase index `0..=6`; callers use it as the blend selector.
///
/// # Side effects
/// Writes the three scale floats, `+0x2A74` and possibly the pose offset.
///
/// # Safety
/// `this` must be live; `+0x153F` must index the seven pose records.
///
/// # Confidence
/// medium - the ladder, the blend and the stores are literal; the export casts
/// the weight table to `double`, but `0x802F4EF8` was read from `main.elf` and
/// is an array of floats, which the body uses.
pub unsafe fn d_ac_py_change_reverse_scale_set(this: usize) -> i32 {
    let phase = crate::game::layouts::DAcPy::at(this as usize).unk_153e() as i8 as i32;
    let mut index = 6 - phase / 6;
    if index < 0 {
        index = 0;
    }
    if phase == 0 {
        let one = read_f32(R2_58FC_ONE);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2a74(read_f32(R2_5928_ZERO));
    } else {
        let pose = crate::game::layouts::DAcPy::at(this as usize).unk_153f() as i8 as i32;
        if pose != 7 {
            let record = W107_TBL_802F4F18.wrapping_add((pose * 0x14) as isize as usize);
            let weight = read_f32(W107_TBL_802F4EF8 + index as usize * 4) as f64;
            let blend = 1.0 - weight;
            let first = DAcPyCRecord::at(record as usize).unk_0() as f64;
            let second = DAcPyCRecord::at(record as usize).unk_4() as f64;
            let third = DAcPyCRecord::at(record as usize).unk_8() as f64;
            let fourth = DAcPyCRecord::at(record as usize).unk_c() as f64;
            let fifth = DAcPyCRecord::at(record as usize).unk_10() as f64;
            let shared = (third * blend) as f32 + (fourth * weight) as f32;
            crate::game::layouts::DAcPy::at(this as usize).set_unk_2a74(read_f32(R2_5928_ZERO));
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_y((first * blend) as f32 + (second * weight) as f32);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(shared);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(shared);
            if platform::call2(FUN_80056CF0, this as u32, 0x34) != 0 {
                crate::game::layouts::DAcPy::at(this as usize).set_unk_2a74((fifth * blend) as f32);
            }
        }
    }
    index
}

/// Runs one contact hand-off between two contact records.
///
/// Both records carry the actor at `+0x04`. The hand-off only starts when the
/// first actor is grounded (`+0xEC <= 0.0`), does not carry flag `0x4D`, is not
/// in state `4` and does carry flag `0x8F`. When the second actor is in mode
/// `2`, the two vertical spans from `0x8008C4F0`/`0x8008C510` are compared and
/// the `0x8014EA30` carry link is taken if the first actor is above the second
/// and either grounded or in the `0x18000000` band. Otherwise the
/// `0x80053C80` contact test decides, and a successful test either publishes
/// the contact height or hands off to `0x80049C70`.
///
/// # Original
/// - Ghidra: `FUN_80141A60` at `0x80141A60` (388 bytes)
/// - Symbol: `dAcPy_c::ccCheckStamp(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80141a60_FUN_80141a60.c`
///
/// # Arguments
/// - `first`: first contact record; `+0x04` is its actor, `+0x70` its height.
/// - `second`: second contact record; `+0x04` is its actor.
///
/// # Returns
/// `1` when a contact was accepted, otherwise `0`.
///
/// # Side effects
/// May call the carry link `0x8014EA30`, the height publish `0x80053E60` and
/// the state clear `0x80053DF0`.
///
/// # Safety
/// Both records and the actors they point at must be live.
///
/// # Confidence
/// medium - every branch and call is literal; the contact-record roles
/// (`+0x04` actor, `+0x70` height) are inferred from the neighbouring
/// interaction code.
pub unsafe fn d_ac_py_cc_check_stamp(first: usize, second: usize) -> u32 {
    let object = DCc::at(first).owner() as usize;
    let partner = DCc::at(second).owner() as usize;
    if !(DBaseActor::at(object as usize).speed().y() <= read_f32(R2_5928_ZERO)) {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x4D) != 0 {
        return 0;
    }
    if platform::call2(FUN_8004DB40, object as u32, 4) != 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x8F) == 0 {
        return 0;
    }

    if DActor::at(partner).kind() as i8 == 2 {
        let lower = call_u32_f64(W107_FUN_8008C4F0, second as u32);
        let upper = call_u32_f64(W107_FUN_8008C510, first as u32);
        if lower < upper {
            let flags = DaPlBase::at(object as usize).flags_10d4();
            if (flags & 1 == 0 || flags & 0x1800_0000 != 0)
                && ActUnk80141a60PartnerArr::at(partner).unk_1524() == 0
            {
                return platform::call3(W107_FUN_8014EA30, partner as u32, object as u32, 0);
            }
        }
    }

    if platform::call3(
        W107_FUN_80053C80,
        object as u32,
        first as u32,
        second as u32,
    ) != 0
    {
        if platform::call2(FUN_80056CF0, partner as u32, 10) != 0
            && read_f32(R2_5928_ZERO) < DBaseActor::at(partner).speed().y()
        {
            call_f64_u32_u32(
                W107_FUN_80053E60,
                DCc::at(first).unk_70() as f64,
                object as u32,
                1,
            );
            platform::call1(W107_FUN_80053DF0, partner as u32);
            return 1;
        }
        if platform::call2(W107_FUN_80049C70, object as u32, partner as u32) != 0 {
            return 1;
        }
    }
    0
}

/// Selects the pose-table entry and writes the four body-offset words.
///
/// The controller button word `+0x160` and the action flags `0x3A`, `0x3B`,
/// `0x3C` choose an index into the `0x802F50A8` table, which then selects one
/// of the `0x80325260` four-float records. Without flag `0x3B` the record seeds
/// `+0x170`, `+0x14E4`, `+0x14E8`, `+0x16C` and `+0x164`, and `+0x168` either
/// takes the record's Y or, when button `4` is held, the ground-relative span
/// from `0x800582F0`/`0x8016F130`. The `0x8013AAA0` target can override the
/// span for indices `1` and `2`, and flags `0x8E`/`0x4F` toggle bits `0..2` of
/// `+0x178`.
///
/// # Original
/// - Ghidra: `FUN_80142030` at `0x80142030` (1,012 bytes)
/// - Symbol: `dAcPy_c::setCcData()`
/// - Evidence: `work/ghidra/main-gb/export/80142030_FUN_80142030.c`
///
/// # Arguments
/// - `this`: player with `+0x2A64` controller, `+0x1090` variant,
///   `+0x348` side, `+0x2A6C..+0x2A74` offsets and `+0x164..+0x178` outputs.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to nine floats plus the `+0x178` flag word; calls the controller's
/// `+0x0C` and `+0x50` slots and the four matrix helpers.
///
/// # Safety
/// `this`, its controller and the two tables must be live.
///
/// # Confidence
/// medium - the index ladder and every store are literal; the record field
/// roles (forward/back span, height) are inferred from the stores, and the
/// `0x8013AAA0` override constants are taken from `main.elf`.
pub unsafe fn d_ac_py_set_cc_data(this: usize) {
    let controller = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let buttons = DPyMdlBase::at(controller).unk_160();
    let player = crate::game::layouts::DaPlBase::at(this as usize).powerup();
    let mut index =
        platform::read_u32((W107_TBL_802F50A8 as u32).wrapping_add((player as u32) << 2) as usize)
            as i32;

    if buttons & 1 == 0 {
        if buttons & 0x10 == 0 {
            if platform::call2(FUN_80056CF0, this as u32, 0x3C) != 0 {
                index = 10;
            } else if platform::call2(FUN_80056CF0, this as u32, 0x3A) != 0 {
                let player = crate::game::layouts::DaPlBase::at(this).powerup();
                if player != 3 {
                    index = if player == 0 { 8 } else { 9 };
                }
            }
        } else if player != 3 {
            index = if player == 0 { 6 } else { 7 };
        }
    } else if player != 3 {
        index = if player == 0 { 4 } else { 5 };
    }

    if platform::call2(FUN_80056CF0, this as u32, 0x3B) == 0 {
        let table = platform::read_u32(
            (W107_TBL_80325260 as u32).wrapping_add((index as u32) << 2) as usize
        ) as usize;
        let mut forward = read_f32(table);
        if crate::game::layouts::DActor::at(this as usize).facing() as i8 == 1 {
            forward = -forward;
        }
        let vertical = ActUnk80142030TableArr::at(table).unk_4();
        let third = ActUnk80142030TableArr::at(table).unk_8();
        crate::game::layouts::DActor::at(this as usize)
            .cc()
            .set_unk_28(ActUnk80142030TableArr::at(table).unk_c());
        let height = crate::game::layouts::DAcPy::at(this as usize).unk_2a74()
            + (vertical + crate::game::layouts::DAcPy::at(this as usize).unk_2a70());
        crate::game::layouts::DAcPy::at(this as usize).set_unk_14e4(forward);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_14e8(height);
        crate::game::layouts::DActor::at(this as usize)
            .cc()
            .set_unk_24(third);
        crate::game::layouts::DActor::at(this as usize)
            .cc()
            .set_unk_1c(forward);

        let controller = crate::game::layouts::DAcPy::at(this).model() as usize;
        if DPyMdlBase::at(controller).unk_160() & 4 == 0 {
            crate::game::layouts::DActor::at(this as usize)
                .cc()
                .set_unk_20(height);
        } else {
            let sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
            platform::call2(FUN_800582F0, sample.as_mut_ptr() as u32, this as u32);
            let mut limit = (sample[1] - read_f32(R2_5918_TWO)) as f64;
            if (crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .y() as f64)
                < limit
            {
                limit = crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y() as f64;
            }
            let controller = crate::game::layouts::DAcPy::at(this).model() as usize;
            let frames = vcall0(controller, 0xC);
            let controller = crate::game::layouts::DAcPy::at(this).model() as usize;

            let matrix = crate::platform::GuestLocal::at_frame_unwritten(0xc0, [0f32; 12]);
            vcall2(controller, 0x50, matrix.as_mut_ptr() as u32, frames);
            let offset = crate::platform::GuestLocal::at_frame_unwritten(0x30, [0f32; 12]);
            call_f64_f64_f64_u32(
                FUN_801C0BD0,
                0.0,
                read_f32(W107_R2_5898_NEG4) as f64,
                0.0,
                offset.as_mut_ptr() as u32,
            );
            platform::call3(
                FUN_801C0540,
                matrix.as_mut_ptr() as u32,
                offset.as_mut_ptr() as u32,
                matrix.as_mut_ptr() as u32,
            );
            let corner = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
            platform::call2(
                FUN_8016F130,
                matrix.as_mut_ptr() as u32,
                corner.as_mut_ptr() as u32,
            );
            let half = read_f32(R2_591C_HALF);
            crate::game::layouts::DActor::at(this as usize)
                .cc()
                .set_unk_20(
                    ((corner[1] as f64 + limit) as f32) * half
                        - crate::game::layouts::DBaseActor::at(this as usize)
                            .pos()
                            .y(),
                );
            crate::game::layouts::DActor::at(this as usize)
                .cc()
                .set_unk_28((((corner[1] as f64 - limit) as f32) * half).abs());
        }

        let target = platform::call1(W90_FUN_8013AAA0, this as u32) as usize;
        if target != 0 && DaPlBase::at(target).powerup() == 0 {
            if index == 2 {
                crate::game::layouts::DActor::at(this as usize)
                    .cc()
                    .set_unk_20(read_f32(R2_584C_16));
                crate::game::layouts::DActor::at(this as usize)
                    .cc()
                    .set_unk_28(read_f32(R2_58D0_EIGHT));
                crate::game::layouts::DActor::at(this as usize)
                    .cc()
                    .set_unk_24(read_f32(R2_5914_FOUR));
            } else if index == 1 {
                crate::game::layouts::DActor::at(this as usize)
                    .cc()
                    .set_unk_20(read_f32(W107_R2_5824_9));
                crate::game::layouts::DActor::at(this as usize)
                    .cc()
                    .set_unk_28(read_f32(R2_5868_FIVE));
                crate::game::layouts::DActor::at(this as usize)
                    .cc()
                    .set_unk_24(read_f32(R2_5914_FOUR));
            }
        }

        if platform::call2(FUN_80056CF0, this as u32, 0x8E) == 0
            && platform::call2(FUN_80056CF0, this as u32, 0x4F) == 0
        {
            crate::game::layouts::DActor::at(this as usize)
                .cc()
                .set_unk_30(crate::game::layouts::DActor::at(this).cc().unk_30() | 7);
        } else {
            crate::game::layouts::DActor::at(this as usize)
                .cc()
                .set_unk_30(crate::game::layouts::DActor::at(this).cc().unk_30() & !7);
        }
        return;
    }

    platform::call2(FUN_80056C70, this as u32, 0x78);
    let controller = crate::game::layouts::DAcPy::at(this).model() as usize;

    let matrix = crate::platform::GuestLocal::at_frame_unwritten(0xf0, [0f32; 12]);
    platform::call3(
        platform::read_u32(platform::read_u32(controller) as usize + 0x50) as usize,
        controller as u32,
        matrix.as_mut_ptr() as u32,
        1,
    );
    let offset = crate::platform::GuestLocal::at_frame_unwritten(0x90, [0f32; 12]);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        read_f32(R2_5918_TWO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        offset.as_mut_ptr() as u32,
    );
    platform::call3(
        FUN_801C0540,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );
    let corner = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0f32; 3]);
    platform::call2(
        FUN_8016F130,
        matrix.as_mut_ptr() as u32,
        corner.as_mut_ptr() as u32,
    );
    let six = read_f32(W107_R2_56D0_6);
    crate::game::layouts::DActor::at(this as usize)
        .cc()
        .set_unk_24(six);
    crate::game::layouts::DActor::at(this as usize)
        .cc()
        .set_unk_28(six);
    crate::game::layouts::DActor::at(this as usize)
        .cc()
        .set_unk_20(
            corner[1]
                - crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y(),
        );
    crate::game::layouts::DActor::at(this as usize)
        .cc()
        .set_unk_1c(
            corner[0]
                - crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .x(),
        );

    let controller = crate::game::layouts::DAcPy::at(this).model() as usize;
    let frames = vcall0(controller, 0xC);
    let controller = crate::game::layouts::DAcPy::at(this).model() as usize;

    vcall2(controller, 0x50, matrix.as_mut_ptr() as u32, frames);
    let offset = crate::platform::GuestLocal::at_frame_unwritten(0x60, [0f32; 12]);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(W107_R2_5898_NEG4) as f64,
        read_f32(R2_5928_ZERO) as f64,
        offset.as_mut_ptr() as u32,
    );
    platform::call3(
        FUN_801C0540,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );
    platform::call2(
        FUN_8016F130,
        matrix.as_mut_ptr() as u32,
        corner.as_mut_ptr() as u32,
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1188(six);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_118c(six);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1184(
        corner[1]
            - crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .y(),
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1180(
        corner[0]
            - crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x(),
    );
}

/// Turns the slip actor's initial yaw/pitch into the four motion rates, then
/// drives its four-state countdown.
///
/// State `0` seeds `+0xEC`, `+0x10C`, `+0xE8`, `+0xF0` from the yaw `+0x100`
/// and pitch `+0x102` through the `0x80237BD0`/`0x80237C40` pair (scaled by
/// `1/256` and `4.0`), sets `+0x1544` to `1.0`, plays character sound `5` and
/// starts effect `0x24`. State `1` rebuilds the yaw from `0x801611C0`, applies
/// the `-0.125`/`-0.0625`/`0.0` descent step chosen by `+0x1550`, clamps
/// `+0xEC` at `-4.0` and emits the `Wm_mr_slipsmoke` puff through
/// `0x8008FBA0`. State `2` waits `0x1E` frames, then posts
/// `Wm_ob_warpcannonkira` and the `0x2A1` event. State `3` switches to mode `5`
/// and records the character id in the `r13 - 0x59EC` manager.
///
/// # Original
/// - Ghidra: `FUN_801406F0` at `0x801406F0` (828 bytes)
/// - Symbol: `dAcPy_c::executeState_DemoCannonWarp()`
/// - Evidence: `work/ghidra/main-gb/export/801406f0_FUN_801406f0.c`
/// - Extent: the prologue is at `0x801406F0` and the closing `bclr 20,0` is at
///   `0x80140A28`, followed by one zero word and the untabled `0x80140A30`
///   predicate (192 B). That is the `main-gb` row and the recursive-descent
///   measurement. The older `work/ghidra/main/export/functions.tsv` row says
///   `612 B` and ends mid-ladder at `0x80140954`: its stock PowerPC language
///   mis-decodes the `psq_l`/GQR angle reads, so that row is a truncated
///   artefact and must not be quoted as an extent.
///
/// # Arguments
/// - `this`: slip/warp-cannon actor with `+0x100`, `+0x102`, `+0xEC`,
///   `+0x10C`, `+0x114`, `+0x1458`, `+0x145C`, `+0x1544` and `+0x1550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes nine floats/halfwords, plays two effects, posts one event and calls
/// the `+0x434`/`+0xE8` virtual slots.
///
/// # Safety
/// `this`, its controller `+0x2A64` and the `r13` globals must be live.
///
/// # Confidence
/// medium - the state ladder, the constants and every call are literal; the
/// `psq_l` unpacking in the state-0 block is the `GQR3 = 0x00050005`
/// unsigned-16-bit idiom, so the angle reads are plain `(u16)` loads, and the
/// effect-name arguments come from the `0x80325208`/`0x80325218` strings.
pub unsafe fn d_ac_py_execute_state_demo_cannon_warp(this: usize) {
    let state = crate::game::layouts::DaPlBase::at(this as usize).unk_1458();
    if state == 0 {
        if crate::game::layouts::DaPlBase::at(this as usize).unk_145c() != 0 {
            return;
        }
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(R2_5928_ZERO));
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(1);
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as f64;
        let first = call_f64_f64(
            W107_FUN_80237BD0,
            (read_f32(W107_R2_5820_INV256) as f64 * yaw) as f32 as f64,
        );
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y((read_f32(R2_5914_FOUR) as f64 * first) as f32);
        let second = call_f64_f64(
            W107_FUN_80237C40,
            (read_f32(W107_R2_5820_INV256) as f64 * yaw) as f32 as f64,
        );
        crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed((read_f32(R2_5914_FOUR) as f64 * second) as f32);
        let pitch = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as f64;
        let third = call_f64_f64(
            W107_FUN_80237BD0,
            (read_f32(W107_R2_5820_INV256) as f64 * pitch) as f32 as f64,
        );
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x((crate::game::layouts::DBaseActor::at(this as usize).forward_speed() as f64 * third) as f32);
        let fourth = call_f64_f64(
            W107_FUN_80237C40,
            (read_f32(W107_R2_5820_INV256) as f64 * pitch) as f32 as f64,
        );
        crate::game::layouts::DAcPy::at(this as usize).set_unk_1544(read_f32(R2_58FC_ONE));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z((crate::game::layouts::DBaseActor::at(this as usize).forward_speed() as f64 * fourth) as f32);
        platform::call5(
            FUN_800D8BB0,
            platform::read_u32(SDA_5678_WORD),
            (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
            5,
            0,
            0,
        );
        vcall60_2(this, 0x434, 0x24, 0);
        return;
    }

    if state == 1 {
        let angle = w102_call_f64_f64_i16(
            W102_FUN_801611C0,
            crate::game::layouts::DBaseActor::at(this as usize).forward_speed().abs() as f64,
            crate::game::layouts::DBaseActor::at(this as usize).speed().y() as f64,
        );
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0x4000i32 - angle as i32) as i16);
        if crate::game::layouts::DAcPy::at(this as usize).unk_1550() == 0 {
            if read_f32(R2_58FC_ONE) <= crate::game::layouts::DBaseActor::at(this as usize).speed().y() {
                crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(R2_571C_NEG0_125));
            } else {
                crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(W107_R2_56DC_NEG0_0625));
            }
        } else {
            let remaining = crate::game::layouts::DAcPy::at(this as usize).unk_1550() - 1;
            crate::game::layouts::DAcPy::at(this as usize).set_unk_1550(remaining);
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(R2_5928_ZERO));
        }
        let floor = read_f32(R2_781C_NEG4);
        let mut speed = crate::game::layouts::DBaseActor::at(this as usize).speed().y() + crate::game::layouts::DBaseActor::at(this as usize).gravity();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(speed);
        if speed < floor {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(floor);
        }
        platform::call1(FUN_8006CD40, this as u32);
        let mut transform = crate::platform::GuestLocal::new( [0u32; 5]);
        platform::call3(
            FUN_800D5790,
            crate::game::layouts::DAcPy::at(this as usize).model(),
            transform.as_mut_ptr() as u32,
            1,
        );
        let variant = vcall60_1(this, 0xE8, 0xFFFF_FFFF) & 0xFF;
        let scale =
            crate::game::layouts::DAcPy::at(this as usize).unk_1544() * read_f32(W107_TBL_802F4EEC + variant as usize * 4);
        let mut colour = crate::platform::GuestLocal::new( [scale; 3]);
        platform::call7(
            FUN_8008FBA0,
            (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
            (this + 0x820) as u32,
            W107_STR_SLIPSMOKE as u32,
            0,
            transform.as_mut_ptr() as u32,
            0,
            colour.as_mut_ptr() as u32,
        );
        if call_f64_f64_u32_ret(
            W106_FUN_8015F480,
            read_f32(R2_5928_ZERO) as f64,
            read_f32(W107_R2_56D8_0_008) as f64,
            (this + 0x1544) as u32,
        ) != 0
        {
            platform::call2(FUN_80056C70, this as u32, 0xBB);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(2);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_145c(0x1E);
        }
        return;
    }

    if state == 2 {
        if crate::game::layouts::DaPlBase::at(this as usize).unk_145c() == 0 {
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(3);
            crate::game::layouts::DaPlBase::at(this as usize).set_unk_145c(0x5A);
            platform::call6(
                FUN_8008FB60,
                (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
                W107_STR_WARPCANNONKIRA as u32,
                0,
                (this + 0xAC) as u32,
                0,
                0,
            );
            let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
            platform::call2(
                FUN_8006A4B0,
                record.as_mut_ptr() as u32,
                (this + 0xAC) as u32,
            );
            platform::call4(
                FUN_80198C30,
                platform::read_u32(SDA_5920_WORD),
                0x2A1,
                record.as_ptr() as u32,
                0,
            );
        }
        return;
    }

    if state == 3 && crate::game::layouts::DaPlBase::at(this as usize).unk_145c() == 0 {
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_1458(4);
        platform::call4(W107_FUN_80102260, 3, 0, 0, 5);
        let global = platform::read_u32(SDA_59EC_PTR) as usize;
        if ((DaPyDemoMng::at(global).unk_80()) as i32) < 0 {
            DaPyDemoMng::at(global).set_unk_80(((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8) as u32);
        }
    }
}

/// Places and calculates the player's model (position, angles and scale).
///
/// The controller's `+0x38` slot receives the mode word `+0x154C`, and its
/// `+0x17C` status word gets bit `0x400` set or cleared from `+0x10D8` bit
/// `0x10`. When `0x80139950` reports nothing and flag `0x4F` is clear, the
/// position (including the `+0x2A6C..+0x2A74` offsets), the angle triple
/// (`+0x100`, `+0x102 + 0x80129910`, `+0x104`) and the scaled vector from
/// [`d_ac_py_get_model_scale`] go straight to `0x800D6F40`; flag `0x4F` reuses the cached
/// `+0x2798` transform instead. Otherwise a 12-float matrix is built from two
/// interpolated pose records, rotated by the `0xA71D`/`0xC000` halfwords,
/// offset by `+15`, the `0x800541C0` quad, `-15` and the scaled vector, and
/// finally submitted through `0x800D6EB0`.
///
/// # Original
/// - Ghidra: `FUN_80145650` at `0x80145650` (816 bytes)
/// - Symbol: `dAcPy_c::calcModel()`
/// - Evidence: `work/ghidra/main-gb/export/80145650_FUN_80145650.c`
///
/// # Arguments
/// - `this`: slip actor with `+0x2A64` controller, `+0x2A60` model record,
///   `+0x2A6C..+0x2A74` offsets, `+0x10D8`, `+0x1090` and `+0x154C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the controller status word; submits one model transform.
///
/// # Safety
/// The controller, the pose tables and the model record must be live.
///
/// # Confidence
/// medium - every branch, constant and call is literal; the `0x8005DC40`
/// result pair is the interpolated pose, and the `0x80370DA0`/`0x803716xx`
/// records are BSS tables whose element type is inferred from the float
/// interpolation helper.
pub unsafe fn d_ac_py_calc_model(this: usize) {
    let controller = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
    let setter = crate::platform::guest_fn!(platform::read_u32(platform::read_u32(controller) as usize + 0x38) as usize, fn(usize, u32));
    setter(controller, crate::game::layouts::DAcPy::at(this as usize).unk_154c());

    let flags = DPyMdlBase::at(controller).unk_17c();
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 0x10 == 0 {
        DPyMdlBase::at(controller).set_unk_17c(flags & !0x400);
    } else {
        DPyMdlBase::at(controller).set_unk_17c(flags | 0x400);
    }

    let partner = platform::call1(FUN_80139950, this as u32);
    if partner == 0 {
        if platform::call2(FUN_80056CF0, this as u32, 0x4F) == 0 {
            let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
            position[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z();
            // observed: `fadds f3,b0,2a70` then `fadds f2,2a74,f3`.
            position[1] =
                crate::game::layouts::DAcPy::at(this as usize).unk_2a74() + (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DAcPy::at(this as usize).unk_2a70());
            position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DAcPy::at(this as usize).unk_2a6c();
            let extra = platform::call1(W107_FUN_80129910, this as u32) as i16;
            let angles = crate::platform::GuestLocal::new( [
                (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
                crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(extra) as u16,
                (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
            ]);
            let mut transform = crate::platform::GuestLocal::new( [0f32; 3]);
            d_ac_py_get_model_scale(transform.as_mut_ptr() as usize, this);
            platform::call4(
                W107_FUN_800D6F40,
                (this + crate::game::layouts::DAcPy::OFFSET_UNK_2A60) as u32,
                position.as_ptr() as u32,
                angles.as_ptr() as u32,
                transform.as_mut_ptr() as u32,
            );
        } else {
            platform::call2(
                W107_FUN_800D6EB0,
                (this + crate::game::layouts::DAcPy::OFFSET_UNK_2A60) as u32,
                (this + 0x2798) as u32,
            );
        }
        return;
    }

    // observed: `r3` is still the partner at `bl 0x80056E30`.
    let source = platform::call1(FUN_80056E30, partner) as usize;
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    vcall2(source, 0x50, matrix.as_mut_ptr() as u32, 1);

    let player = crate::game::layouts::DaPlBase::at(this as usize).powerup();
    let index = (platform::call2(
        W107_FUN_8005DC20,
        W107_TBL_80370DA0 as u32,
        crate::game::layouts::DaPlBase::at(this as usize).unk_14d4() & 0xFF,
    ) & 0xFF) as usize
        * 0x44;
    let mut first = crate::platform::GuestLocal::new( [0u32; 4]);
    for word in 0..4usize {
        first[word] = platform::read_u32(W107_TBL_80371638 + index + word * 4);
    }
    let a = call_u32_ptr_u32_f64(
        W107_FUN_8005DC40,
        W107_TBL_80370DA0 as u32,
        first.as_ptr(),
        player & 0xFF,
    );
    let index = (platform::call2(
        W107_FUN_8005DC20,
        W107_TBL_80370DA0 as u32,
        crate::game::layouts::DaPlBase::at(this as usize).unk_14d4() & 0xFF,
    ) & 0xFF) as usize
        * 0x44;
    let mut second = crate::platform::GuestLocal::new( [0u32; 4]);
    for word in 0..4usize {
        second[word] = platform::read_u32(W107_TBL_80371628 + index + word * 4);
    }
    let b = call_u32_ptr_u32_f64(
        W107_FUN_8005DC40,
        W107_TBL_80370DA0 as u32,
        second.as_ptr(),
        player & 0xFF,
    );

    // observed: the translation goes to a second stack matrix (`sp+0x140`),
    // which is then concatenated onto the source matrix.
    let mut offset = crate::platform::GuestLocal::new( [0f32; 12]);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        b,
        a,
        read_f32(R2_5928_ZERO) as f64,
        offset.as_mut_ptr() as u32,
    );
    concat_matrix(&mut matrix, &mut offset);
    // observed: the two angles are `s16` stack slots (`sp+0xC`, `sp+0x8`).
    let z = crate::platform::GuestLocal::new([0xA71Du16; 1]);
    platform::call2(
        FUN_8016EEF0,
        matrix.as_mut_ptr() as u32,
        z.as_ptr() as u32,
    );
    let x = crate::platform::GuestLocal::new([0xC000u16; 1]);
    platform::call2(
        FUN_8016EDD0,
        matrix.as_mut_ptr() as u32,
        x.as_ptr() as u32,
    );
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        0.0,
        0.0,
        read_f32(crate::boot::entry::SDA2_BASE - 0x56BC) as f64,
        offset.as_mut_ptr() as u32,
    );
    concat_matrix(&mut matrix, &mut offset);
    let mut quad = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(W107_FUN_800541C0, quad.as_mut_ptr() as u32, this as u32);
    call_f64_f64_f64_u32(
        W107_FUN_801C0C60,
        quad[0] as f64,
        quad[1] as f64,
        quad[2] as f64,
        offset.as_mut_ptr() as u32,
    );
    concat_matrix(&mut matrix, &mut offset);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        0.0,
        0.0,
        read_f32(W107_R2_56B8_NEG15) as f64,
        offset.as_mut_ptr() as u32,
    );
    concat_matrix(&mut matrix, &mut offset);
    let mut scaled = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        W107_FUN_80145980,
        scaled.as_mut_ptr() as u32,
        this as u32,
    );
    call_f64_f64_f64_u32(
        W107_FUN_801C0C60,
        scaled[0] as f64,
        scaled[1] as f64,
        scaled[2] as f64,
        offset.as_mut_ptr() as u32,
    );
    concat_matrix(&mut matrix, &mut offset);
    platform::call2(
        W107_FUN_800D6EB0,
        (this + crate::game::layouts::DAcPy::OFFSET_UNK_2A60) as u32,
        matrix.as_mut_ptr() as u32,
    );
}

/// Builds the actor's four motion-table words and hands them to the renderer.
///
/// The function starts from the `0x80142580` motion table (four four-word
/// groups), sets the "airborne" bit `0x200000` when the actor is neither
/// grounded nor flagged `0x4E`/`0x60`, and then applies the action ladder:
/// flag `0xBD` sets the `0x10900100` mask on three groups plus `+0x2A90 = 5`;
/// `0x34` sets bit `31`; `0x33` sets `0x2000` and pulls the second group's
/// third word down by `0x2000`; `0x1F` sets `0xD00000`; otherwise the
/// `+0x1464` node is asked about `0x80375E2C` and either the flag `0x52` pose
/// record is copied (with the `0x80075CA0`/`0x800709C0` ground pair deciding
/// bit `0x800000`) or the controller command `0x11`/`0x12` picks the
/// `0x500000`/`0x900000` masks.
///
/// A long tail of flag and virtual tests adds the remaining bits
/// (`0x10000`, `0x8`, `0x80000000`, `0x100`, `0x10`, `0x20`, `0x2000000`,
/// `0x4000000`), the two `0x80143410`/`0x801432F0` patches run, and flag `0x3B`
/// rotates the second group's middle words by the pitch/yaw pair. The four
/// groups are then either stored directly (`immediate == 1`) or eased through
/// `0x8015F420` with a `0x1000` step, with the height word re-derived from a
/// ground probe. `0x8006D090` receives the three table pointers, and the two
/// contact-kind bytes plus the `+0x30C` bit are refreshed.
///
/// # Original
/// - Ghidra: `FUN_80142660` at `0x80142660` (2,236 bytes)
/// - Symbol: `dAcPy_c::setBcData(int)`
/// - Evidence: `work/ghidra/main-gb/export/80142660_FUN_80142660.c`
///
/// # Arguments
/// - `this`: player with the motion tables at `+0x1094`, `+0x10B4`
///   and `+0x14EC`, the height word `+0x10A0`, `+0x1090`, `+0x1035`,
///   `+0x2A64`, `+0x2A8A` and `+0x30C`.
/// - `immediate`: `1` stores the new tables outright, otherwise they are eased.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to 19 words of motion table, three single words, three bytes and
/// one status bit.
///
/// # Safety
/// `this`, the `+0x1464` node, the `+0x60` vtable and the `+0x2A64` controller
/// must all be live.
///
/// # Confidence
/// medium - the flag ladder, the masks and the store map are literal; the
/// `GQR3` block is the unsigned-16-bit angle idiom and the pose-table element
/// roles are inferred from the patch helpers.
pub unsafe fn d_ac_py_set_bc_data(this: usize, immediate: u32) {
    platform::call2(FUN_80056CB0, this as u32, 0xB8);
    if vcall60_0(this, 0xE0) != 0 {
        platform::call2(FUN_80056C70, this as u32, 0xB8);
    }

    let table = platform::call1(0x8014_2580, this as u32) as usize;
    let mut first = crate::platform::GuestLocal::at_frame(0x60, [0u32; 4]);
    let mut second = crate::platform::GuestLocal::at_frame(0x50, [0u32; 4]);
    let mut third = crate::platform::GuestLocal::at_frame(0x40, [0u32; 4]);
    let mut fourth = crate::platform::GuestLocal::at_frame(0x30, [0u32; 4]);
    for word in 0..4usize {
        first[word] = ActUnk80142660TableArr::at(table).arr_0_x4(word);
        second[word] = ActUnk80142660TableArr::at(table).arr_10_x4(word);
        third[word] = ActUnk80142660TableArr::at(table).arr_20_x4(word);
        fourth[word] = ActUnk80142660TableArr::at(table).arr_30_x4(word);
    }

    // All four sensor records are on the caller's stack before the status tests.
    let _ = (
        first.as_ptr(),
        second.as_ptr(),
        third.as_ptr(),
        fourth.as_ptr(),
    );
    if platform::call2(FUN_80056BD0, this as u32, fourth[2]) == 0
        && platform::call2(FUN_80056CF0, this as u32, 0x4E) == 0
        && platform::call2(FUN_80056CF0, this as u32, 0x60) == 0
    {
        first[0] |= 0x20_0000;
    }

    let mut sensor_flags = None;
    if platform::call2(FUN_80056CF0, this as u32, 0xBD) != 0 {
        third[0] |= 0x1090_0100;
        sensor_flags = Some(third[0]);
        second[0] |= 0x1090_0100;
        first[0] |= 0x1090_0100;
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2a90(5);
    } else if platform::call2(FUN_80056CF0, this as u32, 0x34) != 0 {
        first[0] |= 0x8000_0000;
    } else if platform::call2(FUN_80056CF0, this as u32, 0x33) != 0 {
        first[0] |= 0x2000;
        // observed: `lwz r3,0x5c(r1)` (second[3]) - 0x2000 into `0x48(r1)` (third[2]).
        third[2] = second[3].wrapping_sub(0x2000);
    } else if platform::call2(FUN_80056CF0, this as u32, 0x1F) != 0 {
        first[0] |= 0xD0_0000;
    } else {
        // observed: the object is embedded at `this + 0x1464` (`addi r3`); its
        // vtable is the word there.
        let owner = this + 0x1464;
        let get = crate::platform::guest_fn!(
            platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize,
            fn(usize) -> usize
        );
        let node = get(owner);
        let test = crate::platform::guest_fn!(
            platform::read_u32(platform::read_u32(node) as usize + 0x10) as usize,
            fn(usize, u32) -> u32
        );
        if test(node, W107_STR_80375E2C as u32) == 0 {
            if platform::call2(FUN_80056CF0, this as u32, 0x52) != 0 {
                second[0] |= 0x400_0000;
                let player = crate::game::layouts::DaPlBase::at(this as usize).powerup();
                let record = platform::call3(ANIM_TABLE_SELECT, this as u32, player, 1) as usize;
                third[0] = DAcPyCRecord::at(record).unk_20();
                third[1] = DAcPyCRecord::at(record).unk_24();
                third[2] = DAcPyCRecord::at(record).unk_28();
                third[3] = DAcPyCRecord::at(record).unk_2c();
                let height = crate::platform::guest_fn!(
                    platform::read_u32(
                        platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR)
                            as usize
                            + 0xF8
                    ) as usize,
                    fn(usize) -> f32
                );
                let reach = height(this);
                let mut probe = crate::platform::GuestLocal::at_frame(0x24, [0f32; 3]);
                probe[2] = crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .z();
                probe[0] = crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .x();
                probe[1] = read_f32(R2_5914_FOUR)
                    + crate::game::layouts::DBaseActor::at(this as usize)
                        .pos()
                        .y();
                // observed: `fadds` then `fsubs`, both single.
                let limit = (crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
                    + reach)
                    - read_f32(R2_58FC_ONE);
                let layer = crate::game::layouts::DActor::at(this as usize).layer();
                let selector = crate::game::layouts::DaPlBase::at(this as usize).unk_1035();
                let ground = crate::platform::GuestLocal::<f32>::at_frame_unwritten(0x14, 0f32);
                let hit = platform::call4(
                    FUN_80075CA0,
                    probe.as_ptr() as u32,
                    ground.as_mut_ptr() as u32,
                    layer as u32,
                    selector as u32,
                );
                if hit != 0 && (*ground as f64) < (limit as f64) {
                    if w106_call_f64_f64_u32_u32_u32_ret(
                        W106_FUN_800709C0,
                        probe[0] as f64,
                        (read_f32(R2_5914_FOUR) + *ground) as f64,
                        crate::game::layouts::DActor::at(this).layer() as u32,
                        crate::game::layouts::DaPlBase::at(this).unk_1035() as u32,
                        0x10,
                    ) == 0
                    {
                        first[0] |= 0x80_0000;
                    }
                }
            }
        } else {
            let controller = crate::game::layouts::DAcPy::at(this as usize).model() as usize;
            let command = DPyMdlBase::at(controller).unk_154();
            if command == 0x11 {
                if crate::game::layouts::DBaseActor::at(this as usize)
                    .speed()
                    .y()
                    < read_f32(R2_5928_ZERO)
                {
                    first[0] |= 0x50_0000;
                    if platform::call2(FUN_80056CF0, this as u32, 0xC4) != 0 {
                        first[0] |= 0x80_0000;
                    }
                }
            } else if command == 0x12 && platform::call2(FUN_80056CF0, this as u32, 0xC4) != 0 {
                first[0] |= 0x90_0000;
            }
        }
    }

    // The 0xBD arm leaves the updated flags in r4 through the indirect call.
    let status = if let Some(flags) = sensor_flags {
        let vtable = platform::read_u32(this + 0x60) as usize;
        platform::call2(
            platform::read_u32(vtable + 0x120) as usize,
            this as u32,
            flags,
        )
    } else {
        vcall60_0(this, 0x120)
    };
    if status != 0 {
        second[0] |= 0x400_0000;
    }
    if platform::call2(FUN_80056CF0, this as u32, 0x30) != 0 {
        first[0] |= 0x1_0000;
    }
    if platform::call2(FUN_80056CF0, this as u32, 0xA4) != 0 {
        first[0] |= 8;
    }
    if platform::call2(FUN_80056CF0, this as u32, 0x7F) != 0 {
        first[0] |= 0x8000_0000;
        third[0] |= 0x8000_0000;
        second[0] |= 0x8000_0000;
    }
    if crate::game::layouts::DAcPy::at(this as usize).unk_2a90() != 0 {
        first[0] |= 0x100;
        third[0] |= 0x100;
        second[0] |= 0x100;
    }
    if crate::game::layouts::DaPlBase::at(this as usize).powerup() == 5 {
        first[0] |= 0x10;
    }
    if platform::call2(FUN_80056CF0, this as u32, 0x5D) != 0 {
        first[0] |= 0x20;
    }
    if vcall60_0(this, 0x3D4) != 0 {
        third[0] |= 0x200_0000;
        second[0] |= 0x200_0000;
    }
    if platform::call2(FUN_80056CF0, this as u32, 0x82) != 0 {
        second[0] |= 0x400_0000;
    }

    platform::call3(
        W107_FUN_80143410,
        this as u32,
        third.as_mut_ptr() as u32,
        second.as_mut_ptr() as u32,
    );
    platform::call3(
        W107_FUN_801432F0,
        this as u32,
        third.as_mut_ptr() as u32,
        second.as_mut_ptr() as u32,
    );

    if platform::call2(FUN_80056CF0, this as u32, 0x3B) != 0 {
        // observed: every product and sum is single (`fmuls`/`fsubs`/`fadds`);
        // the halfwords go through GQR3, which reads them unsigned.
        let inverse = read_f32(W107_R2_5820_INV256);
        let pitch = (crate::game::layouts::DBaseActor::at(this as usize)
            .angle()
            .y() as u16) as f32;
        let wave = |x: f32| call_f64_f64(W107_FUN_80237BD0, x as f64) as f32;
        let mut delta = read_f32(W107_R2_56CC_19456) * wave(inverse * pitch);
        if crate::game::layouts::DBaseActor::at(this as usize)
            .angle()
            .x()
            > 0x2000
        {
            let yaw = (crate::game::layouts::DBaseActor::at(this as usize)
                .angle()
                .x()
                - 0x2000) as u16 as f32;
            let roll = wave(inverse * yaw);
            let pitch = crate::game::layouts::DBaseActor::at(this).angle().y() as u16 as f32;
            let head = wave(inverse * pitch);
            delta -= read_f32(W107_R2_56C8_81920) * (roll * head);
        }
        second[1] = acpy_a_fctiwz(((second[1] as i32 as f32) + delta) as f64) as u32;
        second[2] = acpy_a_fctiwz(((second[2] as i32 as f32) + delta) as f64) as u32;
    }

    if immediate == 1 {
        write_motion_group(this + 0x10A4, &first);
        write_motion_group(this + 0x1094, &second);
        write_motion_group(this + 0x10B4, &third);
        write_motion_group(this + 0x14EC, &fourth);
    } else {
        for (field, value) in [
            (0x10A8usize, first[1]),
            (0x10AC, first[2]),
            (0x10B0, first[3]),
            (0x1098, second[1]),
            (0x109C, second[2]),
            (0x10B8, third[1]),
            (0x10BC, third[2]),
            (0x10C0, third[3]),
            (0x14F0, fourth[1]),
            (0x14F4, fourth[2]),
            (0x14F8, fourth[3]),
        ] {
            platform::call3(0x8015_F410, (this + field) as u32, value, 0x1000);
        }

        let current = crate::game::layouts::DaPlBase::at(this as usize).unk_10a0();
        if (current as i32) < (second[3] as i32) {
            let scale = read_f32(R2_58E8_4096) as f64;
            let mut probe = crate::platform::GuestLocal::at_frame(0x18, [0f32; 3]);
            probe[2] = crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .z();
            probe[0] = crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x();
            probe[1] = read_f32(R2_58FC_ONE)
                + (crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
                    + (signed_to_double(current as i32, R2_58E0_BIAS) / scale) as f32);
            let layer = crate::game::layouts::DActor::at(this as usize).layer();
            let selector = crate::game::layouts::DaPlBase::at(this as usize).unk_1035();
            let ground = crate::platform::GuestLocal::<f32>::at_frame_unwritten(0x10, 0f32);
            let hit = platform::call4(
                FUN_80075CA0,
                probe.as_ptr() as u32,
                ground.as_mut_ptr() as u32,
                layer as u32,
                selector as u32,
            );
            if hit != 0 {
                let ceiling = crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
                    + (signed_to_double(second[3] as i32, R2_58E0_BIAS) / scale) as f32;
                if *ground < ceiling {
                    let mut offset = *ground
                        - crate::game::layouts::DBaseActor::at(this as usize)
                            .pos()
                            .y();
                    if offset < read_f32(R2_5928_ZERO) {
                        offset = read_f32(R2_5928_ZERO);
                    }
                    second[3] = acpy_a_fctiwz((read_f32(R2_58E8_4096) * offset) as f64) as u32;
                }
            }
        }
        platform::call3(0x8015_F410, (this + 0x10A0) as u32, second[3], 0x1000);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_10a4(first[0]);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_1094(second[0]);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_10b4(third[0]);
        crate::game::layouts::DAcPy::at(this as usize).set_unk_14ec(fourth[0]);
    }

    platform::call5(
        FUN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        (this + 0x10A4) as u32,
        (this + 0x1094) as u32,
        (this + 0x10B4) as u32,
    );
    crate::game::layouts::DActor::at(this as usize)
        .bc()
        .set_unk_e5(platform::call1(W107_FUN_80053490, this as u32) as u8);
    crate::game::layouts::DActor::at(this as usize)
        .rc()
        .set_unk_2e(platform::call1(W107_FUN_80053490, this as u32) as u8);
    crate::game::layouts::DActor::at(this as usize)
        .bc()
        .set_unk_ec(crate::game::layouts::DActor::at(this as usize).layer());
    crate::game::layouts::DActor::at(this as usize)
        .rc()
        .set_unk_32(crate::game::layouts::DActor::at(this as usize).layer());
    if crate::game::layouts::DAcPy::at(this as usize).unk_2a8a() == 0 {
        crate::game::layouts::DActor::at(this as usize)
            .rc()
            .set_unk_30(
                crate::game::layouts::DActor::at(this as usize)
                    .rc()
                    .unk_30()
                    & !2,
            );
    } else {
        crate::game::layouts::DActor::at(this as usize)
            .rc()
            .set_unk_30(
                crate::game::layouts::DActor::at(this as usize)
                    .rc()
                    .unk_30()
                    | 2,
            );
    }
}

/// Stores the pose speed, with the `+0x1564 == 2` gain.
///
/// # Original
/// - Ghidra: `FUN_801275B0` at `0x801275B0` (68 bytes)
/// - Symbol: `dAcPy_c::setJumpSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/801275b0_FUN_801275b0.c`
///
/// # Arguments
/// - `object`: player actor; `+0x1564` is the pose index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// `object` must be live and [d_ac_py_get_jump_speed] must accept it.
///
/// # Confidence
/// medium - the multiply, the pose test and the store are literal; the
/// `0x80127470` argument is not printed by Ghidra, but the function's only
/// object is `object` and its result is stored back into `object+0xEC`.
pub unsafe fn d_ac_py_set_jump_speed(object: usize) {
    let jump_speed = crate::platform::guest_fn!(0x8012_7470usize, fn(usize) -> f64);
    let mut value = jump_speed(object);
    if (DAcPy::at(object as usize).unk_1564() as i32) == 2 {
        value = (value * read_f32(W104_R2_5908) as f64) as f32 as f64;
    }
    DBaseActor::at(object as usize).speed().set_y(value as f32);
}

/// Starts or refreshes the pose selected by `+0x1564` when the actor is
/// falling and grounded.
///
/// The fall path runs while status flags `0xC` and `0x10` are clear and
/// `+0xEC < 0`. Inside, flags `0xD`/`0xF` select the `0x44`/`0x77` pose ids;
/// the default path maps `+0x1564` through the
/// `0x802F4E08` word table to a `0x80370DCC` vector and sends it with the
/// table index as the id. It then sets `+0x14A4 = 1` and always ends in
/// [`d_ac_py_jump_exec_air`].
///
/// # Original
/// - Ghidra: `FUN_80127990` at `0x80127990` (412 bytes)
/// - Symbol: `dAcPy_c::jumpExeTakeOff()`
/// - Evidence: `work/ghidra/main-gb/export/80127990_FUN_80127990.c`
///
/// # Arguments
/// - `object`: player actor with `+0x2A64` controller, `+0xEC`, `+0x14A4`
///   and `+0x1564`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4`; calls the controller's `+0x5C` slot and
/// [`d_ac_py_jump_exec_air`].
///
/// # Safety
/// `object` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// medium - the flag ladder and the pose table are literal. The default
/// `+0x5C` call prints only the three float operands, so its receiver and id
/// are restored from the surrounding family: the id is the masked table value
/// used to pick the vector.
pub unsafe fn d_ac_py_jump_exe_take_off(object: usize) {
    let controller = crate::game::layouts::DAcPy::at(object as usize).model() as usize;
    if flag_test(object, 0xC) {
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(1);
    } else if flag_test(object, 0x10) {
        if platform::call1(FUN_80169020, (controller + 0x28) as u32) != 0 {
            w107_vcall_f64x3_ptr_u32(
                controller,
                0x5C,
                read_f32(W102_DAT_80370E14) as f64,
                read_f32(W98_R2_5904_THREE) as f64,
                read_f32(R2_5928_ZERO) as f64,
                controller as u32,
                6,
            );
            crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(1);
        }
    } else if crate::game::layouts::DBaseActor::at(object as usize).speed().y() < read_f32(R2_5928_ZERO) {
        if !flag_test(object, 0xD) {
            if !flag_test(object, 0xF) {
                let pose = crate::game::layouts::DAcPy::at(object as usize).unk_1564() as i32;
                if pose != 2 {
                    let index = platform::read_u32(W108_DAT_802F4E08 + pose as usize * 4);
                    let vector = WM_VECTOR_TABLE + (index & 0xFF) as usize * 12;
                    w107_vcall_f64x3_ptr_u32(
                        controller,
                        0x5C,
                        read_f32(vector) as f64,
                        read_f32(vector + 4) as f64,
                        read_f32(R2_5928_ZERO) as f64,
                        controller as u32,
                        index,
                    );
                }
            } else {
                w107_vcall_f64x3_ptr_u32(
                    controller,
                    0x5C,
                    read_f32(W102_DAT_80371360) as f64,
                    read_f32(W95_DATA_80371364) as f64,
                    read_f32(R2_5928_ZERO) as f64,
                    controller as u32,
                    0x77,
                );
            }
        } else {
            w107_vcall_f64x3_ptr_u32(
                controller,
                0x5C,
                read_f32(W102_DAT_803710FC) as f64,
                read_f32(W98_R2_5900_TEN) as f64,
                read_f32(R2_5928_ZERO) as f64,
                controller as u32,
                0x44,
            );
        }
        crate::game::layouts::DaPlBase::at(object as usize).set_unk_14a4(1);
    }
    platform::call1(0x8012_7B30, object as u32);
}

/// Chooses and sends the landing/cancel pose for the current action state.
///
/// When `0x8012C5E0` reports the action is blocked, the body clears `+0x484`,
/// raises status `0x62` and selects a mode from the `+0x10D4` direction bits or
/// the `80057650` speed record (`2`, `3`, `4` or the controller-gated `0x1A` /
/// `0x6E`). It sends the pose through `+0x5C`/`+0x8C`, using the
/// `0x80370DCC` second component only when `param_3 == 1`. When the action is
/// free, the `+0x484` state machine runs `0x80047920`, the `+0x378` slot and
/// the `0x8037139C`/`0x803713A8` records, then posts sound `0xE6` with the
/// absolute speed.
///
/// # Original
/// - Ghidra: `FUN_8012C640` at `0x8012C640` (824 bytes)
/// - Symbol: `dAcPy_c::setNormalWalkAnm(daPlBase_c::AnmBlend_e, float)`
/// - Evidence: `work/ghidra/main-gb/export/8012c640_FUN_8012c640.c`
///
/// # Arguments
/// - `value`: first pose float (incoming `f1`).
/// - `object`: player actor with `+0x60`, `+0x2A64`, `+0x348`, `+0x484`,
///   `+0x10D4` and `+0x10D8`.
/// - `use_second`: selects the second pose component in the fallback call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x484`; raises status `0x62`; calls the controller's `+0x5C`/
/// `+0x8C` slots, the `+0x378` slot and `0x80057FD0`.
///
/// # Safety
/// `object` and its `+0x2A64` controller must be live.
///
/// # Confidence
/// medium - every branch, constant and store is literal. Two call shapes are
/// wider in the Rust body than in the export: the first-half `+0x5C` call
/// prints only three operands, and the `0x7C`/`0x7D` calls print only two
/// floats, so the receiver, mode id and missing zero double are restored from
/// the same family's five-operand calls; the `unaff_GQR0` blocks are
/// discarded.
pub unsafe fn d_ac_py_set_normal_walk_anm(value: f64, object: usize, use_second: u32) {
    let mut use_second = use_second;
    if platform::call1(0x8012_C5E0, object as u32) == 0 {
        DaPlBase::at(object).set_unk_484(0);
        platform::call2(FUN_80056C70, object as u32, 0x62);
        let mode = if vcall60_0(object, 0x3C8) == 0 {
            let speed = DBaseActor::at(object as usize).forward_speed();
            let zero = read_f32(R2_5928_ZERO);
            let flags = DaPlBase::at(object as usize).flags_10d4();
            if ((flags & 0x4000_0000) != 0 && zero < speed)
                || ((flags & 0x8000_0000) != 0 && speed < zero)
            {
                2
            } else {
                let record = platform::call1(W108_FUN_80057650, object as u32) as usize;
                let magnitude = speed.abs() as f64;
                if !(magnitude <= DAcPyCRecord::at(record).unk_0() as f64) {
                    let record = platform::call1(W108_FUN_80057650, object as u32) as usize;
                    if !(magnitude < DAcPyCRecord::at(record).unk_8() as f64) {
                        4
                    } else {
                        3
                    }
                } else {
                    2
                }
            }
        } else {
            let controller = DAcPy::at(object as usize).model() as usize;
            let blocked = DPyMdlBase::at(controller).unk_17c() & 4 != 0;
            use_second = 0;
            if blocked {
                0x6E
            } else {
                0x1A
            }
        };
        let controller = DAcPy::at(object as usize).model() as usize;
        if (DPyMdlBase::at(controller).unk_154()) as i32 == mode {
            let _ = vcall_f64(controller, 0x8C, value);
        } else {
            let second = if use_second == 1 {
                read_f32(WM_VECTOR_TABLE + mode as usize * 12 + 4)
            } else {
                read_f32(R2_5928_ZERO)
            };
            w107_vcall_f64x3_ptr_u32(
                controller,
                0x5C,
                value,
                second as f64,
                read_f32(R2_5928_ZERO) as f64,
                controller as u32,
                mode as u32,
            );
        }
    } else {
        let state = (DaPlBase::at(object).unk_484()) as i32;
        if state == 0 {
            let flags = DaPlBase::at(object as usize).flags_10d8();
            if (flags & 2) != 0 && read_f32(R2_58FC_ONE) < DActor::at(object).bc().unk_dc().abs()
                || read_f32(W102_R2_585C) < DBaseActor::at(object as usize).forward_speed().abs()
            {
                let side = DBaseActor::at(object as usize).forward_speed()
                    * read_f32(
                        WM_FACING_SCALE_TABLE + DActor::at(object as usize).facing() as usize * 4,
                    );
                let controller = DAcPy::at(object as usize).model() as usize;
                let (first, second, id) = if read_f32(R2_5928_ZERO) <= side {
                    (W102_DAT_8037139C, W108_DAT_803713A0, 0x7C)
                } else {
                    (W102_DAT_803713A8, W108_DAT_803713AC, 0x7D)
                };
                w107_vcall_f64x3_ptr_u32(
                    controller,
                    0x5C,
                    DAcPyCFirst::at(first as usize).unk_0() as f64,
                    DAcPyCSecond::at(second as usize).unk_0() as f64,
                    read_f32(R2_5928_ZERO) as f64,
                    controller as u32,
                    id,
                );
                DaPlBase::at(object).set_unk_484(1);
            } else {
                vcall60_1(object, 0x378, use_second);
            }
        } else if state == 1 {
            platform::call1(W102_FUN_80047920, object as u32);
            let controller = DAcPy::at(object as usize).model() as usize;
            if platform::call1(FUN_80169020, (controller + 0x28) as u32) != 0 {
                vcall60_1(object, 0x378, use_second);
                DaPlBase::at(object).set_unk_484(2);
            }
        } else if state == 2 {
            platform::call1(W102_FUN_80047920, object as u32);
            vcall60_1(object, 0x378, use_second);
        }
        platform::call4(
            W102_FUN_80057FD0,
            object as u32,
            0xE6,
            (acpy_a_fctiwz(DBaseActor::at(object as usize).forward_speed().abs() as f64) as i16)
                as u32,
            0,
        );
    }
}

/// Builds the midpoint of two animation points and lifts it when the
/// controller's attach flag `4` is set.
///
/// Two `0x80056E30` slot `+0x50` records (kinds `0xB` and `0xE`) are
/// transformed into model space through `0x801C0BD0`, `0x801C0540` and
/// `0x8016F130`. The output is the component-wise midpoint at half scale. Its
/// X is wrapped by `0x80101AA0`. With controller flag `4` set the Y becomes
/// `+0xB0 + 0x8012DE20(object)` and is clamped to at least `+0xB0 + 2.0`.
///
/// # Original
/// - Ghidra: `FUN_8012DFB0` at `0x8012DFB0` (356 bytes)
/// - Symbol: `dAcPy_c::getLiftUpPos()`
/// - Evidence: `work/ghidra/main-gb/export/8012dfb0_FUN_8012dfb0.c`
///
/// # Arguments
/// - `out`: three writable floats.
/// - `object`: player actor with `+0x60`, `+0x2A64` and `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`; the two stack matrices are scratch space.
///
/// # Safety
/// `out`, `object` and the two matrix helpers must be live.
///
/// # Confidence
/// medium - the two matrix chains, the midpoint and the clamp are literal. The
/// `0x80101AA0` call prints no operand in the export; it is fed the X
/// midpoint, the only value computed immediately before it and the value it
/// subsequently overwrites.
pub unsafe fn d_ac_py_get_lift_up_pos(out: usize, object: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 56]);
    let mut offset = crate::platform::GuestLocal::new( [0u8; 48]);
    let mut first = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0f32; 3]);
    let handle = platform::call1(FUN_80056E30, object as u32) as usize;
    vcall2(handle, 0x50, matrix.as_mut_ptr() as u32, 0xB);
    call_f64_f64_f64_u32(
        W103_FUN_801C0BD0,
        read_f32(W102_R2_5868) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        offset.as_mut_ptr() as u32,
    );
    platform::call3(
        W103_FUN_801C0540,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );
    platform::call2(
        W103_FUN_8016F130,
        matrix.as_mut_ptr() as u32,
        first.as_mut_ptr() as u32,
    );
    let handle = platform::call1(FUN_80056E30, object as u32) as usize;
    vcall2(handle, 0x50, matrix.as_mut_ptr() as u32, 0xE);
    call_f64_f64_f64_u32(
        W103_FUN_801C0BD0,
        read_f32(W102_R2_5868) as f64,
        read_f32(R2_5928_ZERO) as f64,
        read_f32(R2_5928_ZERO) as f64,
        offset.as_mut_ptr() as u32,
    );
    platform::call3(
        W103_FUN_801C0540,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );
    platform::call2(
        W103_FUN_8016F130,
        matrix.as_mut_ptr() as u32,
        second.as_mut_ptr() as u32,
    );
    let half = read_f32(W98_R2_591C_HALF);
    write_f32(out, (first[0] + second[0]) * half);
    write_f32(out + 4, (first[1] + second[1]) * half);
    write_f32(out + 8, (first[2] + second[2]) * half);
    let wrapped = sc_stage_get_loop_pos_x(read_f32(out) as f64);
    write_f32(out, wrapped as f32);
    let controller = DAcPy::at(object as usize).model() as usize;
    if DPyMdlBase::at(controller).unk_17c() & 4 != 0 {
        let lift = wm_scale_by_id_table(object);
        let y = (DBaseActor::at(object as usize).pos().y() as f64 + lift) as f32;
        write_f32(out + 4, y);
        let floor = read_f32(W98_R2_5918_TWO) + DBaseActor::at(object as usize).pos().y();
        if y < floor {
            write_f32(out + 4, floor);
        }
    }
}

/// Builds the model-space point from the `0x0B`/`0x0E` animation records.
///
/// In plain English: when the actor's `+0x3C8` mode slot reports `0`, copy the
/// `0x0E` animation point and wrap its X with `0x80101AA0`; otherwise average
/// the `0x0B` and `0x0E` points at half scale, wrap the averaged X, and lift Y
/// to `+0xB0 + 0x8012DE20(object)` when the controller's `+0x17C` flag `4` is
/// set.
///
/// # Original
/// - Ghidra: `FUN_8012DE80` at `0x8012DE80` (296 bytes)
/// - Symbol: `dAcPy_c::getCarryPos()`
/// - Evidence: `work/ghidra/main-gb/export/8012de80_FUN_8012de80.c`
///
/// # Arguments
/// - `out`: three writable floats, `[x, y, z]`.
/// - `object`: player with `+0x60`, `+0x2A64`, `+0xB0` and the
///   `+0x3C8` mode slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`; two 12-byte stack records are scratch space.
///
/// # Safety
/// `out` and `object` must be live; `+0x2A64` must be a model whose animation
/// records exist.
///
/// # Confidence
/// medium - every branch, midpoint, wrap and lift is literal. The earlier note
/// that the two animation buffers overlap is incorrect: `0x800D5790` writes
/// three words (12 bytes) at `r1+0x2C` and `r1+0x20`, so the `0x0B` record is
/// `r1+0x2C..0x37` and the `0x0E` record is `r1+0x20..0x2B`. The export's
/// operand-less `0x80101AA0` call takes the X midpoint already in `f1`, the
/// same value the sibling [`d_ac_py_get_lift_up_pos`] wraps. The animation selectors stay
/// `// inferred:` labels for the record kind.
pub unsafe fn d_ac_py_get_carry_pos(out: usize, object: usize) {
    let model = DAcPy::at(object as usize).model() as usize;
    let mut entry_b = crate::platform::GuestLocal::new( [0f32; 4]);
    let mut entry_e = crate::platform::GuestLocal::new( [0f32; 4]);
    platform::call3(
        W102_FUN_800D5790,
        model as u32,
        entry_b.as_mut_ptr() as u32,
        0x0B,
    );
    platform::call3(
        W102_FUN_800D5790,
        model as u32,
        entry_e.as_mut_ptr() as u32,
        0x0E,
    );
    if vcall60_0(object, 0x3C8) == 0 {
        let wrapped = sc_stage_get_loop_pos_x(entry_e[0] as f64);
        write_f32(out, wrapped as f32);
        write_f32(out + 4, entry_e[1]);
        write_f32(out + 8, entry_e[2]);
        return;
    }
    let half = read_f32(W98_R2_591C_HALF);
    let x = (entry_b[0] + entry_e[0]) * half;
    let mut y = (entry_b[1] + entry_e[1]) * half;
    let z = (entry_b[2] + entry_e[2]) * half;
    let wrapped = sc_stage_get_loop_pos_x(x as f64);
    let controller = DAcPy::at(object as usize).model() as usize;
    if DPyMdlBase::at(controller).unk_17c() & 4 != 0 {
        let lift = wm_scale_by_id_table(object);
        y = (DBaseActor::at(object as usize).pos().y() as f64 + lift) as f32;
    }
    write_f32(out, wrapped as f32);
    write_f32(out + 4, y);
    write_f32(out + 8, z);
}

/// Copies the target's world X/Y and stores the offset toward it, split by the
/// target's facing.
///
/// In plain English: ask `0x80152480` for the target's twelve-word transform,
/// copy its X and Y words into `+0xAC`/`+0xB0`, then store
/// `(this.X - target.X) / cos(target.yaw)` at `+0x2774` and
/// `this.Y - target.Y` at `+0x2778`. Dividing the horizontal difference by the
/// cosine turns the world delta back into a distance along the target's
/// heading; the vertical difference needs no correction.
///
/// # Original
/// - Ghidra: `FUN_8013B0B0` at `0x8013B0B0` (200 bytes)
/// - Symbol: `dAcPy_c::setPlayerEatPos(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8013b0b0_FUN_8013b0b0.c`
///
/// # Arguments
/// - `this`: actor receiving the offset; `+0xAC`/`+0xB0` are its own X/Y and
///   `+0x2774`/`+0x2778` the two stored results.
/// - `target`: object whose `+0x14D8` transform, `+0x102` yaw and `+0xAC`/
///   `+0xB0` position are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this+0xAC`, `this+0xB0`, `+0x2774` and `+0x2778`; calls `0x80152480`
/// and `0x80237BD0`.
///
/// # Safety
/// `target` must be non-null, live for `0x110` bytes, and hold a valid
/// `+0x14D8` transform; `this` must be writable through `+0x2778`.
///
/// # Confidence
/// medium - the guard, the two transform copies, the yaw load, the sine/cosine
/// call and both divisions are literal. The transform is laid out as three
/// twelve-word rows with the translation words at index `3`, `7` and `11`, and
/// `0x80237BD0` is read as the cosine member of the module's
/// `0x80237BD0`/`0x80237C40` pair (see [`da_ice_calc_float_speed`]). The export's
/// `psq_l`-related `GQR` branch is the decompiler's rendering of the same
/// halfword-to-`float` load the rest of the module models as
/// `read_i16(..) as u16 as f64`.
pub unsafe fn d_ac_py_set_player_eat_pos(this: usize, target: usize) {
    if target == 0 {
        return;
    }
    let mut transform = crate::platform::GuestLocal::new( [0f32; 12]);
    if platform::call2(
        W113_FUN_80152480,
        target as u32,
        transform.as_mut_ptr() as u32,
    ) == 0
    {
        return;
    }
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(transform[3]);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(transform[7]);
    // observed: `psq_l f1,0(r1+8),0,1` loads the halfword stored by
    // `sth r0,8(r1)` from `lha +0x102`; the two floats the stream copies into
    // the same stack block are never read.
    let yaw = DBaseActor::at(target).angle().y() as u16 as f64;
    let phase = (read_f32(W107_R2_5820_INV256) as f64 * yaw) as f32 as f64;
    let cosine = call_f64_f64(FUN_80237BD0, phase);
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2774(((crate::game::layouts::DBaseActor::at(this as usize).pos().x() - DBaseActor::at(target).pos().x()) as f64 / cosine) as f32);
    crate::game::layouts::DAcPy::at(this as usize).set_unk_2778(crate::game::layouts::DBaseActor::at(this as usize).pos().y() - DBaseActor::at(target).pos().y());
}

/// Resets the ride's action state and starts the mount pose.
///
/// In plain English: clear action `3`, post event `0x27`, play animation
/// `0x157`, emit the `+0x38D` sound event through the `r13-0x5678` audio
/// object, and load the three 30-frame timers at `+0x6EC`, `+0x107C` and
/// `+0x1408`. It then derives two stance angles from the `+0x102` yaw: when
/// `+0x10D4` bit `0x4000` is set it posts `0x80375E6C` and calls the `+0x410`
/// pose slot with `2*sin` and `2*cos`; otherwise it calls the `+0x3FC` slot
/// with `4*cos` and `max(3.628*sin, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80138510` at `0x80138510` (416 bytes)
/// - Symbol: `dAcPy_c::setBreakBalloonJump(unsigned char, short)`
/// - Evidence: `work/ghidra/main-gb/export/80138510_FUN_80138510.c`
///
/// # Arguments
/// - `this`: ride/player actor with the `+0x60` vtable, `+0x38D` sound id and
///   `+0x10D4` action word.
/// - `_control`: the export's `param_2`. The stream overwrites `r4` with `3`
///   before reading it, so the argument is dead and only kept for arity.
/// - `angle`: halfword stance angle, scaled by `1/256` before the trig calls.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three 30-frame timer stores, four calls and one of the two virtual pose
/// slots.
///
/// # Safety
/// `this` must be live with a valid `+0x60` vtable and the audio object at
/// `r13-0x5678` must be initialised.
///
/// # Confidence
/// medium - every store, timer and call is literal, and both pose slots and
/// their argument order are visible. `_control` is dead in the stream; the
/// `psq_l`-`GQR` block is the same halfword-to-`float` conversion used by the
/// rest of the module; the two trig helpers are read as
/// `0x80237C40` = sine and `0x80237BD0` = cosine, matching [`da_ice_calc_float_speed`].
pub unsafe fn d_ac_py_set_break_balloon_jump(this: usize, _control: u32, angle: i16) {
    platform::call2(FUN_80056CB0, this as u32, 3);
    vcall60_2(this, 0x434, 0x27, 0);
    platform::call3(FUN_80057E70, this as u32, 0x157, 0);
    platform::call5(
        FUN_800D8BB0,
        platform::read_u32(SDA_5678_WORD),
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        4,
        0,
        0,
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_6ec(0x1E);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_107c(0x1E);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1408(0x1E);
    let phase = (read_f32(W107_R2_5820_INV256) as f64 * (angle as u16 as f64)) as f32 as f64;
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 0x4000 != 0 {
        vcall60_2(this, 0x294, W113_DATA_80375E6C as u32, 0);
        let sine = call_f64_f64(W106_FUN_80237C40, phase) as f32;
        let cosine = call_f64_f64(FUN_80237BD0, phase) as f32;
        w113_vcall60_f64_f64(
            this,
            0x410,
            (read_f32(R2_5918_TWO) * sine) as f64,
            (read_f32(R2_5918_TWO) * cosine) as f64,
        );
        return;
    }
    let cosine = call_f64_f64(FUN_80237BD0, phase) as f32;
    let sine = call_f64_f64(W106_FUN_80237C40, phase) as f32;
    let mut forward = read_f32(W113_R2_7838_3_628) * sine;
    // observed: `fcmpo cr0,f1,0.0` + branch-if-not-less, so only a negative
    // value is clamped and the result is `max(3.628 * sin, 0)`.
    if forward < read_f32(R2_5928_ZERO) {
        forward = read_f32(R2_5928_ZERO);
    }
    w102_vcall60_stage(
        this,
        0x3FC,
        forward as f64,
        (read_f32(R2_5914_FOUR) * cosine) as f64,
        1,
        1,
        0,
    );
}

/// Advances the ride's steering, pose angles and landing state.
///
/// In plain English: when the `0x36` action is not active the body just posts
/// the `0x80324FF0 + 12*(+0x14A4)` animation entry; otherwise it bails out
/// with `0x80375CAC` when `+0x10D4` has bit `0x180000` set or `+0x1508` is
/// null. It then samples the `+0x14FC` angle, mirrors it when the facing byte
/// `+0x348` is `1`, and either (below `+0x1DEC == 2`) stores the angle at
/// `+0x100` and rebuilds the `+0x2A6C`/`+0x2A70` tilt pair from the
/// `+0x102` yaw, or copies `+0x1DEC` into `+0x104`. Finally it runs the
/// trick/landing attempt `0x801363C0` and, when that declines, re-posts the
/// animation entry and updates the `+0x14FC` motion record.
///
/// # Original
/// - Ghidra: `FUN_80137320` at `0x80137320` (492 bytes)
/// - Symbol: `dAcPy_c::executeState_TarzanRope()`
/// - Evidence: `work/ghidra/main-gb/export/80137320_FUN_80137320.c`
///
/// # Arguments
/// - `this`: ride actor with `+0x348` facing, `+0x10D4`/`+0x14A4`/
///   `+0x1508`/`+0x1DEC` state and the `+0x14FC` motion record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`, `+0x104`, `+0x2A6C` and `+0x2A70`; calls `0x80056CF0`,
/// `0x800D2270`, `0x802DCBFC`, `0x800D1F10` and [`d_ac_py_set_tarzan_rope_jump`]; may post
/// `0x80375CAC` twice.
///
/// # Safety
/// `this` must be live; `+0x1508` must be a live record when the guard passes
/// and `+0x14FC` must be a writable motion record.
///
/// # Confidence
/// medium - every guard, store, `+0x14A4` table index and call is literal.
/// Two spots where the export differs from the stream are marked `// observed:`
/// (the `neg`/`extsb` pair that narrows the sampled angle, and the `+0x104`
/// store, which the stream feeds from `+0x1DEC`). The tilt pair uses the same
/// `0x80237C40`/`0x80237BD0` sine/cosine pair as [`d_ac_py_set_break_balloon_jump`].
pub unsafe fn d_ac_py_execute_state_tarzan_rope(this: usize) {
    if platform::call2(W98_FUN_80056CF0, this as u32, 0x36) == 0 {
        let _ = interface_call2::<u32>(
            W113_DATA_80324FF0,
            this as u32,
            crate::game::layouts::DaPlBase::at(this as usize).unk_14a4().wrapping_mul(12),
            W113_DATA_80324FF0 as u32,
        );
        return;
    }
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 0x180000 != 0
        || crate::game::layouts::DAcPy::at(this as usize).unk_1508() == 0
    {
        vcall60_2(this, 0x294, G_80375CAC as u32, 0);
        return;
    }
    let mut angle = platform::call1(FUN_800D2270, (this + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32) as i16;
    if crate::game::layouts::DAcPy::at(this as usize).unk_1dec() < 2 {
        if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
            // observed 0x801373E4/0x801373E8: `neg r0,r3` / `extsh r30,r0` (XO 922),
            // so the resampled angle is negated and narrowed to 16 bits.
            angle = (-(platform::call1(FUN_800D2270, (this + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32) as i32)) as i16;
        }
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);
        let mut gain = read_f32(W90_R2_5754_NEG2_5);
        if crate::game::layouts::DaPlBase::at(this as usize).powerup() == 0 {
            gain = read_f32(W104_R2_5834);
        }
        let phase = (read_f32(W107_R2_5820_INV256) as f64 * (angle as u16 as f64)) as f32 as f64;
        let sine = call_f64_f64(W106_FUN_80237C40, phase) as f32;
        let yaw = crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16 as f64;
        let yaw_phase =
            (read_f32(W107_R2_5820_INV256) as f64 * yaw) as f32 as f64;
        let cosine = call_f64_f64(FUN_80237BD0, yaw_phase) as f32;
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2a6c(gain * sine * cosine);
        let tilt = call_f64_f64(FUN_80237BD0, phase) as f32;
        crate::game::layouts::DAcPy::at(this as usize).set_unk_2a70(gain * tilt);
    } else {
        // observed 0x8013746C/0x80137470: `neg r0,r3` / `sth r0,0x104(r31)` - the z
        // angle is the negated `0x800D2270` result (the same value as `angle`),
        // not the `+0x1DEC` counter.
        crate::game::layouts::DBaseActor::at(this as usize)
            .angle()
            .set_z(((angle as i32).wrapping_neg() as u16) as i16);
    }
    if d_ac_py_set_tarzan_rope_jump(this) != 0 {
        return;
    }
    // observed: a member-function-pointer call: `r12` = the `+0x14A4` row of
    // the table, `r3` = this, `r4` = the table; resolved like `0x802DCBFC`.
    let _ = interface_call2::<u32>(
        W113_DATA_80324FF0,
        this as u32,
        crate::game::layouts::DaPlBase::at(this as usize).unk_14a4().wrapping_mul(12),
        W113_DATA_80324FF0 as u32,
    );
    let height = crate::game::layouts::DAcPy::at(this as usize).unk_1df0() + crate::game::layouts::DaPlBase::at(this as usize).unk_13fc();
    call_f64_u32(W113_FUN_800D1F10, height as f64, (this + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32);
    if crate::game::layouts::DAcPy::at(this as usize).unk_1526() & 1 != 0 {
        vcall60_2(this, 0x294, G_80375CAC as u32, 0);
    }
}

/// Recomputes the ride's steering rates, easings and tilt gates once per frame.
///
/// In plain English: clear the `+0x2070` counter when the sub-controller cancels
/// it, and derive the `busy`/`riding` booleans from the `+0xEA4`
/// sub-controller. A steering step
/// of `0x3E00` (or `0x2000` while riding, or the negated `+0x2070` counter) is
/// converted to a rate through the `0x80237BD0` cosine and stored at
/// `+0x206C`. Two rate/limit ladders, selected by the variant word and by
/// `busy`/`riding`, pick the `0x802F5748` table entry that eases the
/// vertical value at `+0xEC`; the body then stores `-4.0` at `+0x118`, `0.0`
/// at `+0x114`, the new tilt speed at `+0x2068`, and the two derived values at
/// `+0x110`/`+0x11C`, finally selecting `1.0` or `0.3` for `+0x2064`.
///
/// # Original
/// - Ghidra: `FUN_80130F40` at `0x80130F40` (1160 bytes)
/// - Symbol: `dAcPy_c::setPenWaterMoveSpeed(int)`
/// - Evidence: `work/ghidra/main-gb/export/80130f40_FUN_80130f40.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); the incoming `r3` is the ride and `r4` the
///   variant word the export printed as that helper's "return".
///
/// # Arguments
/// * `ride` - ride object (incoming `r3`).
/// * `variant` - mode/variant word (incoming `r4`), selected by both ladders.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`/`+0x102` (through `0x8015F340`), `+0x110`, `+0x114`,
/// `+0x118`, `+0x11C`, `+0x2064`, `+0x2068`, `+0x206C`, `+0x2070` and `+0xEC`;
/// calls `0x8005E4F0`, `0x8005E500`, `0x8005E7A0`, `0x80056CF0`, `0x8015F140`,
/// `0x801611C0` (through [`d_ac_py_get_penguin_swin_angle_x`]) and the `+0x444` vtable slot.
///
/// # Safety
/// `ride` must be live through `+0x2070`; its `+0x60` vtable must be readable;
/// the `r13-0x5580` tilt object must point at a live record when the `+0x8C0`
/// word is read.
///
/// # Confidence
/// medium - the control flow, the `0x802F5748` table indices, every rate and
/// limit and all stores match the instruction stream. The exported C differs in
/// two places and both are marked `// observed:`: at `0x8013100C` the stream
/// negates and narrows the `+0x2070` word rather than the `0x3E00`/`0x2000`
/// step, and the second `0x8005E7A0`/`0x8005E500` pair is reached only through
/// the `+0x2070 == 0` guard.
pub unsafe fn d_ac_py_set_pen_water_move_speed(ride: usize, variant: u32) {
    if DAcPy::at(ride).unk_2070() != 0
        && platform::call1(
            W113_FUN_8005E540,
            (ride + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        ) != 0
    {
        DAcPy::at(ride).set_unk_2070(0);
    }

    let busy = platform::call1(
        W98_FUN_8005E4F0,
        (ride + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
    ) != 0
        || (DAcPy::at(ride).unk_2070() == 0
            && platform::call1(
                W98_FUN_8005E500,
                (ride + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
            ) != 0);
    let riding = platform::call2(
        W102_FUN_8005E7A0,
        (ride + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        0,
    ) != 0;

    let mut steer: i32 = 0;
    if busy {
        steer = 0x3E00;
        if riding {
            steer = 0x2000;
        }
        if platform::call1(
            W98_FUN_8005E500,
            (ride + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        ) != 0
        {
            // observed 0x8013100C: `neg r0,r29` / `extsh r29,r0`, the step itself
            // negated and narrowed to 16 bits.
            steer = (steer.wrapping_neg() as i16) as i32;
        }
    }

    let facing = DActor::at(ride).facing();
    // observed 0x80131034/0x80131050: `extsh r4,r0` (16-bit) before both approach calls.
    let yaw = vcall60_1(ride, 0x444, facing as u32);
    platform::call3(
        FUN_8015F340,
        (ride + 0x102) as u32,
        (yaw as i16) as i32 as u32,
        0x400,
    );
    let pitch = platform::call1(0x8013_0CE0, ride as u32);
    platform::call3(
        FUN_8015F340,
        (ride + 0x100) as u32,
        (pitch as i16) as i32 as u32,
        0x300,
    );

    let mut yaw_scale = read_f32(W98_R2_5928_ZERO);
    let mut limit = read_f32(W113_DAT_802F576C);
    if variant != 0 {
        if busy {
            yaw_scale = read_f32(W113_DAT_802F5760);
            limit = if platform::call2(W98_FUN_80056CF0, ride as u32, 0x42) != 0 {
                read_f32(W113_DAT_802F5790)
            } else {
                read_f32(W113_DAT_802F5778)
            };
        }
    } else {
        if busy {
            yaw_scale = read_f32(W113_DAT_802F575C);
            limit = read_f32(W113_DAT_802F5774);
        } else if riding {
            limit = read_f32(W113_DAT_802F5780);
        }
        if read_f32(W113_DAT_802F575C) <= DBaseActor::at(ride).speed().y().abs() {
            limit = read_f32(W113_DAT_802F577C);
        }
    }

    let phase = (read_f32(W107_R2_5820_INV256) as f64 * (steer as u16 as f64)) as f32 as f64;
    let cosine = call_f64_f64(FUN_80237BD0, phase) as f32;
    DAcPy::at(ride).set_unk_206c(yaw_scale * cosine);

    let mut target = DAcPy::at(ride).unk_206c() as f64;
    let half_height = DaPlBase::at(ride).unk_1030() * read_f32(W98_R2_591C_HALF);
    if !(DaPlBase::at(ride).unk_1138() <= DBaseActor::at(ride).pos().y() + half_height) {
        if (DBaseActor::at(ride).speed().y() as f64) < -(read_f32(W113_DAT_802F5760) as f64) {
            limit = read_f64(W113_R2_5818_NEG).abs() as f32;
        }
    } else {
        target = read_f32(W104_R2_5834) as f64;
        limit = if DBaseActor::at(ride).speed().y() <= read_f32(W98_R2_5928_ZERO) {
            read_f64(W113_R2_5810_NEG).abs() as f32
        } else {
            read_f64(W113_R2_5818_NEG).abs() as f32
        };
    }
    w102_ease(
        target,
        read_f32(W98_R2_591C_HALF) as f64,
        limit as f64,
        read_f32(W102_R2_5890) as f64,
        ride + 0xEC,
    );

    DBaseActor::at(ride).set_fall_speed_limit(read_f32(W113_R2_781C_NEG4));
    DBaseActor::at(ride).set_gravity(read_f32(W98_R2_5928_ZERO));

    let rate;
    let limit2;
    if variant != 0 {
        rate = read_f32(W113_DAT_802F5768);
        limit2 = if platform::call2(W98_FUN_80056CF0, ride as u32, 0x41) != 0 {
            read_f32(W113_DAT_802F5790)
        } else {
            read_f32(W113_DAT_802F5778)
        };
    } else if riding {
        rate = read_f32(W113_DAT_802F5764);
        limit2 = read_f32(W113_DAT_802F5774);
    } else {
        rate = read_f32(W96_R2_5840_0_3);
        if DBaseActor::at(ride).forward_speed().abs() < read_f32(W96_R2_5840_0_3) {
            limit2 = read_f32(W102_R2_588C);
        } else if busy {
            limit2 = read_f32(W113_DAT_802F5780);
        } else {
            limit2 = read_f32(W113_DAT_802F5770);
        }
    }
    let limit2 = if variant == 0
        && DBaseActor::at(ride).forward_speed().abs() >= read_f32(W113_DAT_802F5764)
    {
        read_f32(W113_DAT_802F577C)
    } else {
        limit2
    };

    let facing_scale = read_f32(W113_FACING_SCALE_TABLE + DActor::at(ride).facing() as usize * 4);
    let yaw_target = limit2 * facing_scale;
    let sine = call_f64_f64(W106_FUN_80237C40, phase) as f32;
    let facing_scale = read_f32(W113_FACING_SCALE_TABLE + DActor::at(ride).facing() as usize * 4);
    let tilt_speed = facing_scale * (rate * sine);
    DAcPy::at(ride).set_unk_2068(tilt_speed);

    let mut tilt = read_f32(W98_R2_5928_ZERO);
    let tilt_object = platform::read_u32(W104_SDA_5580) as usize;
    if crate::game::layouts::PlUnk8042a100::at(tilt_object).unk_8c0() != read_f32(W98_R2_5928_ZERO)
    {
        tilt = read_f32(W113_R2_5808_8_25);
    }
    let mut vertical = tilt_speed + read_f32(W96_R2_5840_0_3) * tilt;
    let mut turn = yaw_target + read_f32(W102_R2_588C) * tilt;
    if tilt_speed * tilt < read_f32(W98_R2_5928_ZERO) {
        if variant != 0 {
            vertical = tilt_speed + read_f32(W98_R2_5920_TENTH) * tilt;
            turn = yaw_target + read_f32(W113_R2_5804_0_0001) * tilt;
        } else if riding {
            vertical = tilt_speed + read_f32(W113_R2_5800_0_13) * tilt;
            // 0x80131348 bge tests !LT, including unordered speed.
            if !(DBaseActor::at(ride).forward_speed().abs() < read_f32(R2_58FC_ONE)) {
                turn = yaw_target + read_f32(W113_R2_57FC_0_003) * tilt;
            }
        }
    }
    DBaseActor::at(ride).set_forward_speed_target(vertical);
    DBaseActor::at(ride).set_accel(turn.abs());
    if busy || riding || variant != 0 {
        DAcPy::at(ride).set_unk_2064(read_f32(R2_58FC_ONE));
    } else {
        DAcPy::at(ride).set_unk_2064(read_f32(W96_R2_5840_0_3));
    }
}

// ===========================================================================
// dAcPy_c: crouch, swim, vine/net, hang and pole actions (batch acpy_a)
// ===========================================================================

/// The SDA2 base (`r2`) of `main.dol`; offsets below are the signed 16-bit
/// displacements of the listings, written as `ACPY_A_SDA2 - N`.
const ACPY_A_SDA2: usize = 0x8043_3080;
/// The animation-rate table the model calls read their two floats from
/// (`lis r5,0x8037; addi r5,r5,0xDA0`).
const ACPY_A_ANIM_TABLE: usize = 0x8037_0DA0;

/// Reads the SDA2 single at `r2 - off`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - one `lfs` from `r2`.
#[inline]
unsafe fn acpy_a_k(off: usize) -> f32 {
    crate::platform::read_f32(ACPY_A_SDA2 - off)
}

/// Reads the SDA2 double at `r2 - off` (`lfd`).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - one `lfd` from `r2`.
#[inline]
unsafe fn acpy_a_k64(off: usize) -> f64 {
    let addr = ACPY_A_SDA2 - off;
    f64::from_bits(
        (u64::from(crate::platform::read_u32(addr)) << 32) | u64::from(ActUnkAcpyAK64AddrView::at(addr as usize).unk_4()),
    )
}

/// Virtual call `(this)` through the actor's vtable at `+0x60`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - `lwz r12,0x60(r3); lwz r12,slot(r12); bctrl`.
#[inline]
unsafe fn acpy_a_vcall60(this: usize, slot: usize) -> u32 {
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let entry = crate::platform::read_u32(vtable + slot) as usize;
    crate::platform::call1(entry, this as u32)
}

/// Virtual call `(this, a)` through the actor's vtable at `+0x60`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - mechanical.
#[inline]
unsafe fn acpy_a_vcall60_1(this: usize, slot: usize, a: u32) -> u32 {
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let entry = crate::platform::read_u32(vtable + slot) as usize;
    crate::platform::call2(entry, this as u32, a)
}

/// Virtual call `(this, a, b)` through the actor's vtable at `+0x60`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - mechanical.
#[inline]
unsafe fn acpy_a_vcall60_2(this: usize, slot: usize, a: u32, b: u32) -> u32 {
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let entry = crate::platform::read_u32(vtable + slot) as usize;
    crate::platform::call3(entry, this as u32, a, b)
}

/// Model (`this+0x2A64`, vtable at `+0`) slot `0x5C`: `(model, id, f1, f2, f3)`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - every caller sets `r4`, `f1`, `f2`, `f3`; `r5` is only the table
/// address some callers happen to leave there (others leave it unset), so it
/// is not an argument.
#[inline]
unsafe fn acpy_a_anim(this: usize, id: u32, f1: f32, f2: f32, f3: f32) {
    let model = DAcPy::at(this as usize).model() as usize;
    let vtable = crate::platform::read_u32(model) as usize;
    let entry = ActUnkAcpyAAnimVtableView::at(vtable).unk_5c() as usize;
    let call = crate::platform::guest_fn!(entry, fn(usize, u32, f32, f32, f32) -> u32);
    let _ = call(model, id, f1, f2, f3);
}

/// [`acpy_a_anim`] with `f1`/`f2` from the animation table row at `row` and
/// `f3 = r2-0x5928`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - `lfs f1,row(r5); lfs f2,row+4(r5); lfs f3,-0x5928(r2)`.
#[inline]
unsafe fn acpy_a_anim_row(this: usize, id: u32, row: usize) {
    acpy_a_anim(
        this,
        id,
        RecAcpyAAnimTable::at(ACPY_A_ANIM_TABLE).arr_0_x1(row),
        RecAcpyAAnimTable::at(ACPY_A_ANIM_TABLE).arr_4_x1(row),
        acpy_a_k(0x5928),
    );
}

/// Model (`this+0x2A64`, vtable at `+0`) slot `slot` with one float: `(model, f1)`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - mechanical.
#[inline]
unsafe fn acpy_a_model_f(this: usize, slot: usize, f1: f32) {
    let model = DAcPy::at(this as usize).model() as usize;
    let vtable = crate::platform::read_u32(model) as usize;
    let entry = crate::platform::read_u32(vtable + slot) as usize;
    let call = crate::platform::guest_fn!(entry, fn(usize, f32) -> u32);
    let _ = call(model, f1);
}

/// `0x80168080(model+0x28)`: the frame, returned in `f1` (kept double).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - mechanical.
#[inline]
unsafe fn acpy_a_frame(this: usize) -> f64 {
    let model = DAcPy::at(this as usize).model() as usize;
    let call = crate::platform::guest_fn!(0x8016_8080usize, fn(usize) -> f64);
    call(model + 0x28)
}

/// `0x80169020(model+0x28)`: non-zero at the animation's end.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - mechanical.
#[inline]
unsafe fn acpy_a_is_end(this: usize) -> u32 {
    let model = DAcPy::at(this as usize).model() as usize;
    crate::platform::call1(0x8016_9020, (model + 0x28) as u32)
}

/// `0x801690E0(model+0x28, f1)`: non-zero when the frame `f1` is reached.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - mechanical.
#[inline]
unsafe fn acpy_a_check_frame(this: usize, frame: f32) -> u32 {
    let model = DAcPy::at(this as usize).model() as usize;
    let call = crate::platform::guest_fn!(0x8016_90E0usize, fn(usize, f32) -> u32);
    call(model + 0x28, frame)
}

/// Broadway's `fctiwz`: truncate toward zero, saturate, NaN gives `0x80000000`.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - the instruction's documented results.
#[inline]
fn acpy_a_fctiwz(value: f64) -> i32 {
    if value.is_nan() {
        i32::MIN
    } else {
        value as i32
    }
}

/// Crouch on the ground: leaves the crouch or keeps it.
///
/// # Original
/// - Address: `0x8012D850`, 228 B
/// - dAcPy_c::CrouchActionGround
///
/// # Confidence
/// high - every branch, call and register read from the listing.
///
/// Symbol: `dAcPy_c::CrouchActionGround()`
pub unsafe fn d_ac_py_crouch_action_ground(this: usize) {
    // observed: `+0x10D4 & 0x18000000` gates the slot-0x394 call.
    if DaPlBase::at(this as usize).flags_10d4() & 0x1800_0000 != 0 && acpy_a_vcall60(this, 0x394) != 0 {
        return;
    }
    if crate::platform::call1(0x8004_7B70, this as u32) != 0 {
        return;
    }
    if crate::platform::call1(0x8004_B2F0, this as u32) != 0 {
        return;
    }
    if DaPlBase::at(this as usize).flags_10d4() & 1 == 0 {
        DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x5928));
        let _ = acpy_a_vcall60_2(this, 0x294, 0x8037_5D6C, 1);
        return;
    }
    crate::platform::call1(0x8012_D5B0, this as u32);
    if crate::platform::call1(0x8005_E830, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 && acpy_a_vcall60(this, 0x394) != 0 {
        return;
    }
    crate::platform::call2(0x8005_6CB0, this as u32, 0xC1);
}

/// Crouch in water: leaves the crouch or keeps it.
///
/// # Original
/// - Address: `0x8012D940`, 276 B
/// - dAcPy_c::CrouchActionWater
///
/// # Confidence
/// high - every branch, call and register read from the listing.
///
/// Symbol: `dAcPy_c::CrouchActionWater()`
pub unsafe fn d_ac_py_crouch_action_water(this: usize) {
    if crate::platform::call1(0x8005_E6F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        if DaPlBase::at(this as usize).flags_10d4() & 0x1_0000 == 0 {
            // observed: the return of `0x80047B70` is not tested here.
            crate::platform::call1(0x8004_7B70, this as u32);
            crate::platform::call2(0x8005_6C70, this as u32, 0xAA);
            return;
        }
        if crate::platform::call1(0x8004_7EE0, this as u32) != 0 {
            return;
        }
        let _ = acpy_a_vcall60_2(this, 0x294, 0x8037_5E6C, 0);
        crate::platform::call1(0x8013_0BC0, this as u32);
        return;
    }
    if DaPlBase::at(this as usize).flags_10d4() & 1 == 0 {
        let _ = acpy_a_vcall60_2(this, 0x294, 0x8037_5E6C, 0);
        return;
    }
    if crate::platform::call1(0x8005_E830, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        return;
    }
    if acpy_a_vcall60(this, 0x394) == 0 {
        return;
    }
    let _ = acpy_a_vcall60_2(this, 0x294, 0x8037_5E6C, 0);
}

/// Adds a whirlpool's vertical speed to `+0xEC`.
///
/// # Original
/// - Address: `0x8012F810`, 208 B
/// - dAcPy_c::setUzuSpeedY
///
/// # Confidence
/// high - the `r1+8` single is the original's own slot, handed to
/// `0x8012F6D0` and read back; every float op is single precision.
///
/// Symbol: `dAcPy_c::setUzuSpeedY(float)`
pub unsafe fn d_ac_py_set_uzu_speed_y(this: usize, speed: f32) {
    let limit = acpy_a_k(0x5918);
    // observed: `stfs f1,8(r1)` and `addi r4,r1,8` -> `0x8012F6D0`.
    let local = crate::platform::GuestLocal::at_frame(8, speed);
    let size = DBaseActor::at(this as usize).speed().y().abs();
    if !(size < limit) {
        return;
    }
    if speed > acpy_a_k(0x5928) {
        if DaPlBase::at(this as usize).flags_10d4() & 1 != 0 {
            crate::platform::call1(0x8012_F970, this as u32);
        }
        if DaPlBase::at(this as usize).flags_10d4() & 2 != 0 {
            return;
        }
    }
    let adjust = crate::platform::guest_fn!(0x8012_F6D0usize, fn(usize, usize, f32, f32));
    adjust(
        this,
        local.as_mut_ptr() as usize,
        DAcPy::at(this as usize).unk_206c(),
        DBaseActor::at(this as usize).speed().y(),
    );
    if *local > acpy_a_k(0x5928) {
        DAcPy::at(this as usize).set_unk_2060(20);
    }
    // observed: `fmuls f1,f2,f1` with f2 = local, f1 = `+0x206C`.
    let product = crate::platform::fmuls(f64::from(*local), f64::from(DAcPy::at(this as usize).unk_206c()));
    if product < acpy_a_k(0x5928) {
        crate::platform::call2(0x8005_6C70, this as u32, 0x42);
    }
    let sum = crate::platform::fadds(
        f64::from(DBaseActor::at(this as usize).speed().y()),
        f64::from(*local),
    );
    DBaseActor::at(this as usize).speed().set_y(sum);
}

/// Swimming: the per-frame swim state machine on `+0x2061`.
///
/// # Original
/// - Address: `0x801305B0`, 1104 B
/// - dAcPy_c::SwimAction_Swim
///
/// # Confidence
/// high - every branch, call and constant from the listing; the model's
/// `0x5C` calls take `(id, f1, f2, f3)` (see [`acpy_a_anim`]).
///
/// Symbol: `dAcPy_c::SwimAction_Swim()`
pub unsafe fn d_ac_py_swim_action_swim(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    if DaPlBase::at(this as usize).powerup() == 5 && acpy_a_vcall60(this, 0x3C8) == 0 {
        crate::platform::call2(0x8013_0DA0, t, 1);
        return;
    }
    crate::platform::call1(0x8013_1990, t);
    let _ = acpy_a_vcall60(this, 0x448);
    if crate::platform::call1(0x8012_E6E0, t) != 0 {
        let _ = acpy_a_vcall60_2(this, 0x434, 0x13, 0);
        crate::platform::call1(0x8012_EA10, t);
        return;
    }
    if crate::platform::call1(0x8013_0340, t) != 0 {
        return;
    }
    if DaPlBase::at(this as usize).flags_10d4() & 1 != 0 && DaPlBase::at(this as usize).powerup() != 5 {
        crate::platform::call2(0x8013_0B20, t, 1);
        return;
    }
    crate::platform::call1(0x8012_FF40, t);
    if DaPlBase::at(this as usize).flags_10d4() & 0x4000 != 0 {
        if crate::platform::call1(0x8005_E6F0, ea4) != 0 {
            crate::platform::call3(0x8005_7E70, t, 0x13E, 0);
            let speed = crate::platform::fadds(
                f64::from(DBaseActor::at(this as usize).speed().y()),
                f64::from(acpy_a_k(0x58FC)),
            );
            DBaseActor::at(this as usize).speed().set_y(speed);
            if speed > acpy_a_k(0x582C) {
                DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x582C));
            }
        }
        if DaPlBase::at(this as usize).flags_10d8() & 0x20_0000 != 0 {
            DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x5828));
        }
    }
    match DAcPy::at(this as usize).unk_2061() {
        0 => {
            if crate::platform::call1(0x8005_E6F0, ea4) != 0 {
                DAcPy::at(this as usize).set_unk_2061(1);
                acpy_a_anim_row(this, 40, 0x20C);
                crate::platform::call2(0x8005_6C70, t, 0x40);
            } else if crate::platform::call1(0x8005_E740, ea4) != 0 {
                DAcPy::at(this as usize).set_unk_2061(3);
                acpy_a_anim_row(this, 35, 0x1D0);
            }
        }
        1 => {
            crate::platform::call1(0x8012_FE50, t);
            if crate::platform::call1(0x8005_E6F0, ea4) != 0
                && acpy_a_frame(this) > f64::from(acpy_a_k(0x5824))
            {
                acpy_a_model_f(this, 0x84, acpy_a_k(0x5928));
                crate::platform::call1(0x8012_FEF0, t);
                crate::platform::call2(0x8005_6C70, t, 0x40);
            }
            if acpy_a_is_end(this) == 0 {
                return;
            }
            if crate::platform::call1(0x8005_E740, ea4) != 0 {
                DAcPy::at(this as usize).set_unk_2061(3);
                acpy_a_anim_row(this, 35, 0x1D0);
            } else {
                DAcPy::at(this as usize).set_unk_2061(2);
                acpy_a_anim_row(this, 41, 0x218);
            }
        }
        3 => {
            acpy_a_model_f(this, 0x8C, acpy_a_k(0x58FC));
            if acpy_a_check_frame(this, acpy_a_k(0x58FC)) != 0 || acpy_a_check_frame(this, acpy_a_k(0x5824)) != 0 {
                crate::platform::call3(0x8005_7E70, t, 0x13F, 0);
            }
            crate::platform::call1(0x8013_0040, t);
            if crate::platform::call1(0x8005_E740, ea4) == 0 {
                DAcPy::at(this as usize).set_unk_2061(2);
                acpy_a_anim_row(this, 41, 0x218);
            }
        }
        2 => {
            if acpy_a_is_end(this) != 0 {
                DAcPy::at(this as usize).set_unk_2061(0);
                acpy_a_anim_row(this, 36, 0x1DC);
            }
        }
        4 => {
            if acpy_a_vcall60(this, 0x3C8) == 0 {
                DAcPy::at(this as usize).set_unk_2061(0);
                acpy_a_anim_row(this, 36, 0x1DC);
            }
        }
        _ => {}
    }
}

/// Swimming as penguin: the per-frame state machine on `+0x2061`.
///
/// # Original
/// - Address: `0x80131470`, 656 B
/// - dAcPy_c::SwimAction_Penguin
///
/// # Confidence
/// high - every branch and call from the listing; the `r1+8` single is the
/// original's slot, handed to `0x8015F470` and read back.
///
/// Symbol: `dAcPy_c::SwimAction_Penguin()`
pub unsafe fn d_ac_py_swim_action_penguin(this: usize) {
    let t = this as u32;
    if DaPlBase::at(this as usize).powerup() != 5 || acpy_a_vcall60(this, 0x3C8) != 0 {
        crate::platform::call2(0x8013_0500, t, 1);
        return;
    }
    if crate::platform::call1(0x8013_0340, t) != 0 {
        return;
    }
    crate::platform::call1(0x8012_FF40, t);
    let mut flag: u32 = 0;
    match DAcPy::at(this as usize).unk_2061() {
        0 => {
            if DaPlBase::at(this as usize).unk_14a8() == 0 {
                DAcPy::at(this as usize).set_unk_2064(acpy_a_k(0x58FC));
                DAcPy::at(this as usize).set_unk_2061(1);
                acpy_a_anim_row(this, 34, 0x1C4);
            }
        }
        1 => {
            if acpy_a_check_frame(this, acpy_a_k(0x58FC)) != 0 || acpy_a_check_frame(this, acpy_a_k(0x5824)) != 0 {
                crate::platform::call3(0x8005_7E70, t, 0x140, 0);
            }
            let model = DAcPy::at(this as usize).model() as usize;
            let rate = crate::platform::guest_fn!(0x8016_80C0usize, fn(usize) -> f64);
            // observed: `stfs f1,8(r1)`; `addi r3,r1,8` -> `0x8015F470`.
            let local = crate::platform::GuestLocal::at_frame(8, rate(model + 0x28) as f32);
            let chase = crate::platform::guest_fn!(0x8015_F470usize, fn(usize, f32, f32) -> u32);
            if acpy_a_k(0x58FC) == DAcPy::at(this as usize).unk_2064() {
                crate::platform::call1(0x8013_0040, t);
                let _ = chase(
                    local.as_mut_ptr() as usize,
                    DAcPy::at(this as usize).unk_2064(),
                    acpy_a_k(0x5920),
                );
            } else {
                // observed: f1 still holds the `+0x2064` load of the compare.
                let _ = chase(
                    local.as_mut_ptr() as usize,
                    DAcPy::at(this as usize).unk_2064(),
                    acpy_a_k(0x58B0),
                );
            }
            acpy_a_model_f(this, 0x8C, *local);
            if crate::platform::call1(0x8013_13D0, t) != 0 {
                return;
            }
        }
        2 => {
            crate::platform::call1(0x8012_FE50, t);
            if acpy_a_frame(this) < f64::from(acpy_a_k(0x5824)) {
                flag = 1;
            }
            if acpy_a_is_end(this) != 0 {
                DAcPy::at(this as usize).set_unk_2061(3);
                acpy_a_anim_row(this, 0xA1, 0x7B8);
            }
        }
        3 => {
            if crate::platform::call1(0x8013_13D0, t) != 0 {
                return;
            }
            if acpy_a_is_end(this) != 0 {
                DAcPy::at(this as usize).set_unk_2064(acpy_a_k(0x58FC));
                DAcPy::at(this as usize).set_unk_2061(1);
                acpy_a_anim_row(this, 34, 0x1C4);
            }
        }
        _ => {}
    }
    crate::platform::call2(0x8005_6C70, t, 0x3B);
    crate::platform::call2(0x8013_0F40, t, flag);
}

/// Throwing a fireball while swimming.
///
/// # Original
/// - Address: `0x80131870`, 288 B
/// - dAcPy_c::SwimAction_FireBall
///
/// # Confidence
/// high - every branch and call from the listing.
///
/// Symbol: `dAcPy_c::SwimAction_FireBall()`
pub unsafe fn d_ac_py_swim_action_fire_ball(this: usize) {
    let t = this as u32;
    if crate::platform::call1(0x8013_0340, t) != 0 {
        return;
    }
    if DaPlBase::at(this as usize).powerup() != 5 {
        crate::platform::call1(0x8013_1990, t);
    } else {
        crate::platform::call2(0x8005_6C70, t, 0x3B);
        crate::platform::call2(0x8013_0F40, t, 0);
    }
    match DAcPy::at(this as usize).unk_2061() {
        0 => {
            if acpy_a_check_frame(this, acpy_a_k(0x660C)) != 0 {
                crate::platform::call2(0x8013_BB90, t, 0);
                DAcPy::at(this as usize).set_unk_2061(1);
            }
        }
        1 => {
            if crate::platform::call1(0x8013_B9C0, t) != 0 {
                crate::platform::call1(0x8013_1790, t);
                return;
            }
            if acpy_a_is_end(this) == 0 {
                return;
            }
            if DaPlBase::at(this as usize).powerup() == 5 {
                crate::platform::call2(0x8013_0DA0, t, 1);
            } else if DaPlBase::at(this as usize).flags_10d4() & 1 != 0 {
                crate::platform::call2(0x8013_0B20, t, 1);
            } else {
                crate::platform::call2(0x8013_0500, t, 1);
            }
        }
        _ => {}
    }
}

/// Climbing a net: moves, turns or plays the idle/climb animations.
///
/// # Original
/// - Address: `0x80132F60`, 876 B
/// - dAcPy_c::VineActionNet
///
/// # Confidence
/// high - every branch and call from the listing. The `xoris`/`0x43300000`
/// conversion's scratch words at `r1+8`/`r1+0xC` are not written (only the
/// value is used, as elsewhere in the port).
///
/// Symbol: `dAcPy_c::VineActionNet()`
pub unsafe fn d_ac_py_vine_action_net(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    if crate::platform::call1(0x8013_2C70, t) != 0 {
        return;
    }
    if DActor::at(this as usize).bc().unk_cc() != 1 {
        let probe = crate::platform::guest_fn!(0x8013_96C0usize, fn(usize, f32, f32) -> u32);
        if probe(this, acpy_a_k(0x7838), acpy_a_k(0x5928)) != 0
            || crate::platform::call3(0x8005_79C0, t, 0, 0) != 0
        {
            let id = match DaPlBase::at(this as usize).powerup() {
                0 => 0x137,
                3 => 0x138,
                _ => 0x136,
            };
            crate::platform::call3(0x8005_7E70, t, id, 0);
            let facing = u32::from(DActor::at(this as usize).facing());
            let angle = acpy_a_vcall60_1(this, 0x444, facing);
            DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
            return;
        }
        if crate::platform::call1(0x8005_E620, ea4) != 0 {
            DaPlBase::at(this as usize).set_unk_14a4(2);
            DaPlBase::at(this as usize).set_unk_14ac(0);
            acpy_a_anim_row(this, 55, 0x2C0);
            DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x5928));
            DBaseActor::at(this as usize).set_forward_speed(acpy_a_k(0x5928));
            crate::platform::call2(0x8005_6C70, t, 0x4A);
            return;
        }
    } else if crate::platform::call1(0x8013_26B0, t) != 0 {
        return;
    }
    crate::platform::call1(0x8013_2A80, t);
    let mut rate = acpy_a_k(0x58FC);
    let other = DActor::at(this as usize).bc().unk_d0() as usize;
    if other != 0 {
        // observed: `lha r3,0xC2(r3)`, `bl 0x802DE514`, `extsh`, capped at 128.
        let half = DBgCtr::at(other).angle_delta() as i16 as i32 as u32;
        let mut amount = crate::platform::call1(0x802D_E514, half) as u16 as i16 as i32;
        if amount > 128 {
            amount = 128;
        }
        let bits = (0x4330_0000u64 << 32) | u64::from((amount as u32) ^ 0x8000_0000);
        let value = crate::platform::fsubs(f64::from_bits(bits), acpy_a_k64(0x58E0));
        let scaled = crate::platform::fmuls(f64::from(acpy_a_k(0x591C)), f64::from(value));
        let product = crate::platform::fmuls(f64::from(scaled), f64::from(acpy_a_k(0x57B4)));
        rate = crate::platform::fadds(f64::from(acpy_a_k(0x58FC)), f64::from(product));
    }
    if crate::platform::call1(0x8005_E4F0, ea4) == 0 {
        DAcPy::at(this as usize).set_unk_1c9c(0);
    }
    let zero = acpy_a_k(0x5928);
    if !(DBaseActor::at(this as usize).speed().y() == zero) {
        let scale = if crate::platform::call1(0x8005_E610, ea4) != 0 {
            acpy_a_k(0x57B8)
        } else {
            acpy_a_k(0x58A4)
        };
        let mut speed = crate::platform::fmuls(f64::from(scale), f64::from(rate));
        if DBaseActor::at(this as usize).speed().y() < acpy_a_k(0x5928) {
            speed = -speed;
        }
        acpy_a_anim(this, 53, speed, acpy_a_k(0x5928), acpy_a_k(0x5928));
        DAcPy::at(this as usize).set_unk_1c9c(5);
        crate::platform::call1(0x8013_2D40, t);
        return;
    }
    if !(DBaseActor::at(this as usize).speed().x() == zero) {
        if DAcPy::at(this as usize).unk_1c9c() == 0 {
            let scale = if crate::platform::call1(0x8005_E610, ea4) != 0 {
                acpy_a_k(0x57B8)
            } else {
                acpy_a_k(0x58A4)
            };
            let speed = crate::platform::fmuls(f64::from(scale), f64::from(rate));
            acpy_a_anim(this, 54, speed, acpy_a_k(0x5928), acpy_a_k(0x5928));
        }
        crate::platform::call1(0x8013_2D40, t);
        return;
    }
    if rate > acpy_a_k(0x58FC) {
        let id = if crate::platform::call1(0x8005_E510, ea4) != 0 || crate::platform::call1(0x8005_E520, ea4) != 0 {
            54
        } else {
            53
        };
        let speed = crate::platform::fmuls(f64::from(acpy_a_k(0x5838)), f64::from(rate));
        acpy_a_anim(this, id, speed, acpy_a_k(0x5928), acpy_a_k(0x5928));
        return;
    }
    // observed: f3 is still the `r2-0x5928` load of the `+0xEC` compare.
    acpy_a_anim_row(this, 52, 0x29C);
}

/// Punching while on a net: spawns the hit effect at the hand joint.
///
/// # Original
/// - Address: `0x801332D0`, 532 B
/// - dAcPy_c::VineActionAttack
///
/// # Confidence
/// high - every branch and call from the listing; the two matrices and the
/// vector are the original's stack slots (`r1+0x48`, `r1+0x18`, `r1+8`). The
/// `fctiwz`/`0x43300000` scratch words at `r1+0x78`/`r1+0x7C` are not written.
///
/// Symbol: `dAcPy_c::VineActionAttack()`
pub unsafe fn d_ac_py_vine_action_attack(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    if crate::platform::call1(0x8013_2C70, t) != 0 {
        return;
    }
    // observed: `fctiwz` of the frame, low word kept in r31.
    let frame = acpy_a_fctiwz(acpy_a_frame(this)) as u32;
    if acpy_a_check_frame(this, acpy_a_k(0x5904)) != 0 {
        crate::platform::call2(0x8005_6C70, t, 0x49);
        let joint = crate::platform::GuestLocal::at_frame_unwritten(0x48, [0u32; 12]);
        let scale = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 12]);
        let point = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u32; 3]);
        let joint_at = joint.as_mut_ptr() as usize as u32;
        let scale_at = scale.as_mut_ptr() as usize as u32;
        let point_at = point.as_mut_ptr() as usize as u32;
        let model = DAcPy::at(this as usize).model() as usize;
        let vtable = crate::platform::read_u32(model) as usize;
        let entry = ActUnkDAcPyVineActionAttackVtableView::at(vtable).unk_50() as usize;
        crate::platform::call3(entry, model as u32, joint_at, 14);
        let make = crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));
        make(scale_at, acpy_a_k(0x5904), acpy_a_k(0x5928), acpy_a_k(0x5928));
        crate::platform::call3(0x801C_0540, joint_at, scale_at, joint_at);
        crate::platform::call2(0x8016_F130, joint_at, point_at);
        // observed: `extsb` of `+0x38D`, r4 = 0x80324E9C, r6 = the vector.
        let player = (DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32;
        crate::platform::call6(0x8008_FC40, player, 0x8032_4E9C, 0, point_at, 0, 0);
        crate::platform::call3(0x8005_7E70, t, 0x13A, 0);
    }
    let low = f64::from_bits(0x4330_0000_0000_0000u64 | u64::from(frame & 0xFFFF));
    if crate::platform::call2(0x8005_6CF0, t, 0x85) == 0 {
        let value = crate::platform::fsubs(low, acpy_a_k64(0x57A8));
        let done = value >= acpy_a_k(0x5848) && crate::platform::call1(0x8005_E4D0, ea4) != 0;
        if done || acpy_a_is_end(this) != 0 {
            DaPlBase::at(this as usize).set_unk_14a4(1);
            return;
        }
        if crate::platform::call1(0x8005_E620, ea4) != 0 {
            DaPlBase::at(this as usize).set_unk_14ac(1);
        }
        let value = crate::platform::fsubs(low, acpy_a_k64(0x57A8));
        if value >= acpy_a_k(0x57B0) && DaPlBase::at(this as usize).unk_14ac() != 0 {
            acpy_a_model_f(this, 0x84, acpy_a_k(0x5928));
            DaPlBase::at(this as usize).set_unk_14ac(0);
        }
    }
    let value = crate::platform::fsubs(low, acpy_a_k64(0x57A8));
    if value < acpy_a_k(0x57AC) {
        crate::platform::call2(0x8005_6C70, t, 0x4A);
        crate::platform::call1(0x8014_1E90, t);
    }
}

/// Rolling over on a net: waits for the roll animation, then climbs.
///
/// # Original
/// - Address: `0x801334F0`, 212 B
/// - dAcPy_c::VineActionRoll
///
/// # Confidence
/// high - every branch and call from the listing.
///
/// Symbol: `dAcPy_c::VineActionRoll()`
pub unsafe fn d_ac_py_vine_action_roll(this: usize) {
    let t = this as u32;
    crate::platform::call2(0x8005_6C70, t, 0x7A);
    match DAcPy::at(this as usize).unk_1c94() {
        0 => {
            if acpy_a_is_end(this) != 0 {
                DAcPy::at(this as usize).set_unk_1c94(1);
                acpy_a_anim_row(this, 52, 0x29C);
            }
        }
        2 => {
            crate::platform::call2(0x8005_6CB0, t, 0x7A);
            acpy_a_anim_row(this, 52, 0x29C);
            DaPlBase::at(this as usize).set_unk_14a4(1);
        }
        _ => {}
    }
}

/// Places the player on the rolling net at `angle` and passes it on.
///
/// # Original
/// - Address: `0x80133860`, 228 B
/// - dAcPy_c::setAmiRollPos
///
/// # Confidence
/// high - `psq_l ...,1,3` is a u16 load (GQR3 = 0x00050005); the two
/// trig results stay double in f31/f7 for their `fmuls`; the vector is the
/// original's `r1+0xC` slot. `0x80237C40`/`0x80237BD0` are inferred to be
/// cosine/sine (as in `src/actors/base/base_actor.rs`). The `sth` scratch
/// halfwords at `r1+8`/`r1+0xA` are not written.
///
/// Symbol: `dAcPy_c::setAmiRollPos(short, float)`
pub unsafe fn d_ac_py_set_ami_roll_pos_80133860(this: usize, angle: u32, f1: f32) {
    let index = f64::from(f32::from(angle as u16));
    let cos = crate::platform::guest_fn!(0x8023_7C40usize, fn(f32) -> f64);
    let c = cos(crate::platform::fmuls(f64::from(acpy_a_k(0x5820)), index));
    let sin = crate::platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f64);
    let s = sin(crate::platform::fmuls(f64::from(acpy_a_k(0x5820)), index));
    let z_size = f64::from(DAcPy::at(this as usize).unk_1c8c());
    let x_size = f64::from(DAcPy::at(this as usize).unk_1c88());
    let x = crate::platform::fadds(
        f64::from(crate::platform::fadds(
            f64::from(DAcPy::at(this as usize).unk_1c7c()),
            f64::from(crate::platform::fmuls(c, x_size)),
        )),
        f64::from(crate::platform::fmuls(s, z_size)),
    );
    let z = crate::platform::fsubs(
        f64::from(crate::platform::fadds(
            f64::from(DAcPy::at(this as usize).unk_1c84()),
            f64::from(crate::platform::fmuls(c, z_size)),
        )),
        f64::from(crate::platform::fmuls(s, x_size)),
    );
    let y = DBaseActor::at(this as usize).pos().y();
    let point = crate::platform::GuestLocal::at_frame(0xC, [x, y, z]);
    let set = crate::platform::guest_fn!(0x8013_3950usize, fn(usize, u32, usize, f32));
    set(this, angle, point.as_mut_ptr() as usize, f1);
}

/// Ends the net roll: advances the angle by `step` and sets the facing.
///
/// # Original
/// - Address: `0x801339E0`, 128 B
/// - dAcPy_c::endAmiRollAction
///
/// # Confidence
/// high - every store from the listing; r4 is still `step` at the
/// `0x801337E0` call, so it is passed through.
///
/// Symbol: `dAcPy_c::endAmiRollAction(short)`
pub unsafe fn d_ac_py_end_ami_roll_action(this: usize, step: u32) {
    if crate::platform::call2(0x8013_37E0, this as u32, step) == 0 {
        return;
    }
    let angle = u32::from(DAcPy::at(this as usize).unk_1c98()).wrapping_add(step);
    DAcPy::at(this as usize).set_unk_1c98(angle as u16);
    DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
    if angle & 0xFFFF == 0x8000 {
        DaPlBase::at(this as usize).set_unk_1035(1);
    } else {
        DaPlBase::at(this as usize).set_unk_1035(2);
    }
    DAcPy::at(this as usize).set_unk_1544(acpy_a_k(0x58FC));
    DAcPy::at(this as usize).set_unk_1c94(2);
}

/// Starting to hang: zeroes the speed, then waits or moves on.
///
/// # Original
/// - Address: `0x80133D90`, 128 B
/// - dAcPy_c::HangActionStart
///
/// # Confidence
/// high - every branch and call from the listing.
///
/// Symbol: `dAcPy_c::HangActionStart()`
pub unsafe fn d_ac_py_hang_action_start(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    DBaseActor::at(this as usize).set_forward_speed(acpy_a_k(0x5928));
    DAcPy::at(this as usize).set_unk_1dc8(0);
    if acpy_a_is_end(this) != 0 {
        crate::platform::call1(0x8013_3E10, t);
        return;
    }
    if crate::platform::call1(0x8005_E520, ea4) != 0 || crate::platform::call1(0x8005_E510, ea4) != 0 {
        crate::platform::call1(0x8013_3EC0, t);
    }
}

/// Grabbing a pole: turns to the input direction or waits.
///
/// # Original
/// - Address: `0x80134410`, 196 B
/// - dAcPy_c::PoleActionStart
///
/// # Confidence
/// high - every branch and call from the listing; the word at `r1+8` is the
/// original's slot, filled by `0x8005E7A0` and stored as a byte.
///
/// Symbol: `dAcPy_c::PoleActionStart()`
pub unsafe fn d_ac_py_pole_action_start(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    if crate::platform::call1(0x8005_E6F0, ea4) != 0 {
        DaPlBase::at(this as usize).set_unk_14ac(1);
    }
    if acpy_a_frame(this) >= f64::from(acpy_a_k(0x5868)) && DaPlBase::at(this as usize).unk_14ac() != 0 {
        let direction = crate::platform::GuestLocal::at_frame_unwritten(8, 0u32);
        if crate::platform::call2(0x8005_E7A0, ea4, direction.as_mut_ptr() as usize as u32) != 0 {
            DActor::at(this as usize).set_facing(*direction as u8);
        }
        crate::platform::call1(0x8013_4850, t);
        return;
    }
    if acpy_a_is_end(this) != 0 {
        crate::platform::call1(0x8013_44E0, t);
        let facing = DActor::at(this as usize).facing() ^ 1;
        DActor::at(this as usize).set_facing(facing);
        crate::platform::call2(0x8005_6CB0, t, 0x97);
    }
}

/// Holding still on a pole.
///
/// # Original
/// - Address: `0x80134520`, 160 B
/// - dAcPy_c::PoleActionWait
///
/// # Confidence
/// high - every branch and call from the listing.
///
/// Symbol: `dAcPy_c::PoleActionWait()`
pub unsafe fn d_ac_py_pole_action_wait(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    if DaPlBase::at(this as usize).flags_10d8() & 0x800 == 0 {
        let facing = DActor::at(this as usize).facing() ^ 1;
        DActor::at(this as usize).set_facing(facing);
        let _ = acpy_a_vcall60_2(this, 0x294, 0x8037_5CAC, 0);
        return;
    }
    crate::platform::call1(0x8013_4160, t);
    DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x5928));
    if crate::platform::call1(0x8005_E500, ea4) != 0 {
        crate::platform::call1(0x8013_4700, t);
    } else if crate::platform::call1(0x8005_E4F0, ea4) != 0 {
        crate::platform::call1(0x8013_45C0, t);
    }
}

/// Climbing up a pole.
///
/// # Original
/// - Address: `0x80134600`, 252 B
/// - dAcPy_c::PoleActionUp
///
/// # Confidence
/// high - every branch and call from the listing.
///
/// Symbol: `dAcPy_c::PoleActionUp()`
pub unsafe fn d_ac_py_pole_action_up(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    crate::platform::call1(0x8013_4160, t);
    if acpy_a_check_frame(this, acpy_a_k(0x5928)) != 0 {
        crate::platform::call3(0x8005_7E70, t, 0x125, 0);
    }
    DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x5928));
    if DaPlBase::at(this as usize).flags_10d8() & 0x800 == 0 {
        DBaseActor::at(this as usize).pos().set_y(f32::from_bits(DAcPy::at(this).unk_1dd0()));
    }
    if crate::platform::call1(0x8005_E500, ea4) != 0 {
        crate::platform::call1(0x8013_4700, t);
        return;
    }
    if crate::platform::call1(0x8005_E4F0, ea4) == 0 {
        crate::platform::call1(0x8013_44E0, t);
        return;
    }
    if crate::platform::call1(0x8005_E610, ea4) != 0 {
        acpy_a_model_f(this, 0x8C, acpy_a_k(0x57B8));
        DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x58A4));
    } else {
        acpy_a_model_f(this, 0x8C, acpy_a_k(0x58A4));
        DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x58FC));
    }
}

/// Sliding down a pole.
///
/// # Original
/// - Address: `0x80134740`, 268 B
/// - dAcPy_c::PoleActionDown
///
/// # Confidence
/// high - every branch and call from the listing.
///
/// Symbol: `dAcPy_c::PoleActionDown()`
pub unsafe fn d_ac_py_pole_action_down(this: usize) {
    let t = this as u32;
    let ea4 = (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32;
    if DaPlBase::at(this as usize).flags_10d8() & 0x800 == 0 {
        let facing = DActor::at(this as usize).facing() ^ 1;
        DActor::at(this as usize).set_facing(facing);
        let _ = acpy_a_vcall60_2(this, 0x294, 0x8037_5CAC, 0);
        return;
    }
    crate::platform::call1(0x8013_4160, t);
    DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x5928));
    if crate::platform::call1(0x8005_E4F0, ea4) != 0 {
        crate::platform::call1(0x8013_45C0, t);
        return;
    }
    if crate::platform::call1(0x8005_E500, ea4) == 0 {
        crate::platform::call1(0x8013_44E0, t);
        return;
    }
    if crate::platform::call1(0x8005_E610, ea4) != 0 {
        // observed: `fmuls f0,f0,f1` with f0 = r2-0x58D4, f1 = r2-0x5784.
        let speed = crate::platform::fmuls(f64::from(acpy_a_k(0x58D4)), f64::from(acpy_a_k(0x5784)));
        DBaseActor::at(this as usize).speed().set_y(speed);
        acpy_a_model_f(this, 0x8C, acpy_a_k(0x5784));
    } else {
        DBaseActor::at(this as usize).speed().set_y(acpy_a_k(0x58D4));
        acpy_a_model_f(this, 0x8C, acpy_a_k(0x58FC));
    }
    crate::platform::call3(0x8005_7F60, t, 0x126, 0);
}

// dAcPy_c bodies, batch "acpy_b": transcribed from main.dol (USA rev 1)
// listings. Paste into src/player/player.rs. Every path is fully qualified.

/// The SDA2 address `r2 + off`, with `off` the listing's signed 16-bit
/// displacement (`0xA6D8` is `r2 - 0x5928`).
///
/// # Original
/// Host-side helper; no binary address (`r2` = `0x80433080`).
///
/// # Confidence
/// high - `r2` is the constant `_SDA2_BASE_`.
const fn acpy_b_r2(off: u16) -> usize {
    0x8043_3080u32.wrapping_add(off as i16 as i32 as u32) as usize
}

/// The SDA address `r13 + off`, with `off` the listing's signed 16-bit
/// displacement (`0xA750` is `r13 - 0x58B0`).
///
/// # Original
/// Host-side helper; no binary address (`r13` = `0x8042F680`).
///
/// # Confidence
/// high - `r13` is the constant `_SDA_BASE_`.
const fn acpy_b_r13(off: u16) -> usize {
    0x8042_F680u32.wrapping_add(off as i16 as i32 as u32) as usize
}

/// An actor's virtual method: the vtable is at `actor + 0x60`.
///
/// # Original
/// Host-side helper; the `lwz r12,0x60(rX)`, `lwz r12,slot(r12)` pair.
///
/// # Confidence
/// high - literal loads.
unsafe fn acpy_b_actor_method(actor: usize, slot: usize) -> usize {
    let vtable = crate::platform::read_u32(actor + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    crate::platform::read_u32(vtable + slot) as usize
}

/// A plain object's virtual method: the vtable is at `object + 0`.
///
/// # Original
/// Host-side helper; the `lwz r12,0(rX)`, `lwz r12,slot(r12)` pair.
///
/// # Confidence
/// high - literal loads.
unsafe fn acpy_b_object_method(object: usize, slot: usize) -> usize {
    let vtable = crate::platform::read_u32(object) as usize;
    crate::platform::read_u32(vtable + slot) as usize
}

/// The player model's (`*(this + 0x2A64)`) slot `0x5C` with `(id, f1, f2, f3)`.
///
/// # Original
/// Host-side helper; the `lwz r12,0x5c(r12)` / `bcctr` calls on the model.
///
/// # Confidence
/// high - registers as the listings set them.
unsafe fn acpy_b_model_anim(model: usize, id: u32, f1: f32, f2: f32, f3: f32) {
    let method = acpy_b_object_method(model, 0x5C);
    let function = crate::platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    let _ = function(model as u32, id, f1, f2, f3);
}

/// The player model's slot `0x8C` with `f1` (the animation rate).
///
/// # Original
/// Host-side helper; the `lwz r12,0x8c(r12)` / `bcctr` calls on the model.
///
/// # Confidence
/// high - registers as the listings set them.
unsafe fn acpy_b_model_rate(model: usize, f1: f32) {
    let method = acpy_b_object_method(model, 0x8C);
    let function = crate::platform::guest_fn!(method, fn(u32, f32) -> u32);
    let _ = function(model as u32, f1);
}

/// `0x801690E0(r3, f1)`: the frame check on `model + 0x28`.
///
/// # Original
/// Host-side helper; `bl 0x801690e0` with `r3` and `f1`.
///
/// # Confidence
/// high - registers as the listings set them.
unsafe fn acpy_b_check_frame(frame: usize, f1: f32) -> u32 {
    let function = crate::platform::guest_fn!(0x8016_90E0usize, fn(u32, f32) -> u32);
    function(frame as u32, f1)
}

/// `0x8015F470(r3 = float *, f1 = target, f2 = step)`.
///
/// # Original
/// Host-side helper; `bl 0x8015f470`.
///
/// # Confidence
/// high - registers as the listings set them.
unsafe fn acpy_b_chase(value: usize, target: f32, step: f32) {
    let function = crate::platform::guest_fn!(0x8015_F470usize, fn(u32, f32, f32) -> u32);
    let _ = function(value as u32, target, step);
}

/// Crab-walk action: walks along the wall, picks the walk animation and its
/// rate from the speed, and plays the step sound on the right frame.
///
/// # Original
/// - Address: `0x80135530`, 496 B
/// - dAcPy_c::KaniAction_Walk
///
/// # Confidence
/// high - every branch and float step is literal (`fsubs`, clamps, `fmuls`,
/// `fadds` kept in `f32`); the anim call passes `f3` = `r2-0x5928` as loaded
/// for the compare.
///
/// Symbol: `dAcPy_c::KaniAction_Walk()`
pub unsafe fn d_ac_py_kani_action_walk(this: usize) {
    crate::platform::call2(0x8005_6C70, this as u32, 25);
    crate::platform::call2(0x8005_6C70, this as u32, 155);
    if DaPlBase::at(this as usize).flags_10d8() & 0x100 == 0 {
        // vtable +0x294 with (this, state 0x80375C2C, 0).
        let method = acpy_b_actor_method(this, 0x294);
        crate::platform::call3(method, this as u32, 0x8037_5C2C, 0);
        return;
    }
    if crate::platform::call1(0x8005_E540, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        crate::platform::call1(0x8013_5220, this as u32);
        return;
    }
    if crate::platform::call1(0x8005_E6F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        let method = acpy_b_actor_method(this, 0x294);
        crate::platform::call3(method, this as u32, 0x8037_6370, 0);
        return;
    }
    crate::platform::call2(0x8013_5070, this as u32, 1);
    let speed = DBaseActor::at(this as usize).forward_speed();
    let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
    if speed == zero {
        let model = DAcPy::at(this as usize).model() as usize;
        if DPyMdlBase::at(model).unk_154() == 59 {
            return;
        }
        let model = DAcPy::at(this as usize).model() as usize;
        let f1 = crate::platform::read_f32(0x8037_0DA0 + 0x2F0);
        let f2 = crate::platform::read_f32(0x8037_0DA0 + 0x2F4);
        acpy_b_model_anim(model, 59, f1, f2, zero);
        return;
    }
    crate::platform::call1(0x8013_4C80, this as u32);
    let speed = DBaseActor::at(this as usize).forward_speed();
    let base = crate::platform::read_f32(acpy_b_r2(0xA6E4));
    let magnitude = speed.abs(); // fabs + frsp
    let low = crate::platform::read_f32(acpy_b_r2(0xA6D8));
    let mut rate = crate::platform::fsubs(magnitude as f64, base as f64);
    if rate < low {
        rate = low;
    }
    let high = crate::platform::read_f32(acpy_b_r2(0xA704));
    if rate > high {
        rate = high;
    }
    let scale = crate::platform::read_f32(acpy_b_r2(0xA6E8));
    // r4 = word table at r2-0x5778, indexed by the byte at +0x348.
    let index = (DActor::at(this as usize).facing() as u32) << 2;
    let rate = crate::platform::fmuls(scale as f64, rate as f64);
    let model = DAcPy::at(this as usize).model() as usize;
    let one = crate::platform::read_f32(acpy_b_r2(0xA704));
    let anim = crate::platform::read_u32((acpy_b_r2(0xA888) as u32).wrapping_add(index) as usize);
    let current = DPyMdlBase::at(model).unk_154();
    let rate = crate::platform::fadds(one as f64, rate as f64);
    if current != anim {
        let model = DAcPy::at(this as usize).model() as usize;
        let f2 = crate::platform::read_f32(acpy_b_r2(0xA700));
        let f3 = crate::platform::read_f32(acpy_b_r2(0xA6D8));
        acpy_b_model_anim(model, anim, rate, f2, f3);
    }
    let model = DAcPy::at(this as usize).model() as usize;
    acpy_b_model_rate(model, rate);
    let model = DAcPy::at(this as usize).model() as usize;
    let frame = crate::platform::read_f32(acpy_b_r2(0xA704));
    if acpy_b_check_frame(model + 0x28, frame) != 0 {
        crate::platform::call3(0x8005_7E70, this as u32, 0x130, 0);
    }
}

/// Crab-walk "hang up vine" action: a tail call into `0x801353B0`.
///
/// # Original
/// - Address: `0x80135d20`, 4 B
/// - dAcPy_c::KaniAction_HangUpVine
///
/// # Confidence
/// high - a single `b 0x801353b0` with `r3` passed through (the callee
/// reads only `r3`).
///
/// Symbol: `dAcPy_c::KaniAction_HangUpVine()`
pub unsafe fn d_ac_py_kani_action_hang_up_vine(this: usize) {
    crate::platform::call1(0x8013_53B0, this as u32);
}

/// Rope (tarzan) wait action: climbs up or down when the stick asks and the
/// rope allows it.
///
/// # Original
/// - Address: `0x80136c10`, 128 B
/// - dAcPy_c::TarzanRopeActionWait
///
/// # Confidence
/// high - literal branches.
///
/// Symbol: `dAcPy_c::TarzanRopeActionWait()`
pub unsafe fn d_ac_py_tarzan_rope_action_wait(this: usize) {
    crate::platform::call1(0x8004_7530, this as u32);
    crate::platform::call1(0x8013_68F0, this as u32);
    if DAcPy::at(this as usize).unk_1526() & 0x4 == 0
        && crate::platform::call1(0x8005_E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
    {
        crate::platform::call1(0x8013_6DD0, this as u32);
        return;
    }
    if DAcPy::at(this as usize).unk_1526() & 0x2 == 0
        && crate::platform::call1(0x8005_E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
    {
        crate::platform::call1(0x8013_6C90, this as u32);
    }
}

/// Rope (tarzan) climb-up action.
///
/// # Original
/// - Address: `0x80136cd0`, 244 B
/// - dAcPy_c::TarzanRopeActionUp
///
/// # Confidence
/// high - literal branches and constant stores.
///
/// Symbol: `dAcPy_c::TarzanRopeActionUp()`
pub unsafe fn d_ac_py_tarzan_rope_action_up(this: usize) {
    crate::platform::call1(0x8004_7530, this as u32);
    if DAcPy::at(this as usize).unk_1dec() == 0 {
        crate::platform::call1(0x8013_2340, this as u32);
    }
    let model = DAcPy::at(this as usize).model() as usize;
    if acpy_b_check_frame(model + 0x28, crate::platform::read_f32(acpy_b_r2(0xA704))) != 0 {
        crate::platform::call1(0x8013_5EF0, this as u32);
    }
    if crate::platform::call1(0x8005_E610, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        let model = DAcPy::at(this as usize).model() as usize;
        acpy_b_model_rate(model, crate::platform::read_f32(acpy_b_r2(0xA848)));
        DAcPy::at(this as usize).set_unk_1df0(crate::platform::read_f32(acpy_b_r2(0xA75C)));
    } else {
        let model = DAcPy::at(this as usize).model() as usize;
        acpy_b_model_rate(model, crate::platform::read_f32(acpy_b_r2(0xA75C)));
        DAcPy::at(this as usize).set_unk_1df0(crate::platform::read_f32(acpy_b_r2(0xA704)));
    }
    if DAcPy::at(this as usize).unk_1526() & 0x4 == 0
        && crate::platform::call1(0x8005_E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
    {
        crate::platform::call1(0x8013_6DD0, this as u32);
        return;
    }
    if crate::platform::call1(0x8005_E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        crate::platform::call1(0x8013_6BB0, this as u32);
    }
}

/// Rope (tarzan) climb-down action.
///
/// # Original
/// - Address: `0x80136e10`, 144 B
/// - dAcPy_c::TarzanRopeActionDown
///
/// # Confidence
/// high - literal branches; the `+0x1DF0` store comes after the `+0x1526`
/// byte read, as in the listing.
///
/// Symbol: `dAcPy_c::TarzanRopeActionDown()`
pub unsafe fn d_ac_py_tarzan_rope_action_down(this: usize) {
    crate::platform::call1(0x8004_7530, this as u32);
    if DAcPy::at(this as usize).unk_1dec() == 0 {
        crate::platform::call1(0x8013_2340, this as u32);
    }
    crate::platform::call1(0x8013_5F20, this as u32);
    let flags = DAcPy::at(this as usize).unk_1526();
    DAcPy::at(this as usize).set_unk_1df0(crate::platform::read_f32(acpy_b_r2(0xA72C)));
    if flags & 0x2 == 0 && crate::platform::call1(0x8005_E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        crate::platform::call1(0x8013_6C90, this as u32);
        return;
    }
    if crate::platform::call1(0x8005_E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        crate::platform::call1(0x8013_6BB0, this as u32);
    }
}

/// Ladder-on-rope move action: climbs with the stick (faster with the
/// run button), or holds still.
///
/// # Original
/// - Address: `0x80136eb0`, 380 B
/// - dAcPy_c::TarzanRopeActionHasigoMove
///
/// # Confidence
/// high - literal branches; `fneg` is Rust's `-` (sign flip).
///
/// Symbol: `dAcPy_c::TarzanRopeActionHasigoMove()`
pub unsafe fn d_ac_py_tarzan_rope_action_hasigo_move(this: usize) {
    if crate::platform::call1(0x8005_E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        && DAcPy::at(this as usize).unk_1526() & 0x2 != 0
    {
        crate::platform::call1(0x8013_7130, this as u32);
        return;
    }
    let speed = if crate::platform::call1(0x8005_E610, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        crate::platform::read_f32(acpy_b_r2(0xA75C))
    } else {
        crate::platform::read_f32(acpy_b_r2(0xA704))
    };
    let rate = if crate::platform::call1(0x8005_E610, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        crate::platform::read_f32(acpy_b_r2(0xA848))
    } else {
        crate::platform::read_f32(acpy_b_r2(0xA75C))
    };
    if crate::platform::call1(0x8005_E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        && DAcPy::at(this as usize).unk_1526() & 0x2 == 0
    {
        DAcPy::at(this as usize).set_unk_1df0(speed);
        let model = DAcPy::at(this as usize).model() as usize;
        let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
        acpy_b_model_anim(model, 53, rate, zero, zero);
        crate::platform::call1(0x8013_5F50, this as u32);
        return;
    }
    if crate::platform::call1(0x8005_E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        && DAcPy::at(this as usize).unk_1526() & 0x4 == 0
    {
        let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
        let model = DAcPy::at(this as usize).model() as usize;
        DAcPy::at(this as usize).set_unk_1df0(-speed);
        acpy_b_model_anim(model, 53, -rate, zero, zero);
        crate::platform::call1(0x8013_5F50, this as u32);
        return;
    }
    let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
    DAcPy::at(this as usize).set_unk_1df0(zero);
    let model = DAcPy::at(this as usize).model() as usize;
    let f1 = crate::platform::read_f32(0x8037_0DA0 + 0x29C);
    let f2 = crate::platform::read_f32(0x8037_0DA0 + 0x2A0);
    acpy_b_model_anim(model, 52, f1, f2, zero);
}

/// Ladder-on-rope hang-down action: when the animation stops, drops onto
/// the rope proper, or changes state when `0x800D1510` refuses.
///
/// # Original
/// - Address: `0x80137030`, 256 B
/// - dAcPy_c::TarzanRopeActionHasigoHangDown
///
/// # Confidence
/// high - `0x80132530` returns `f1` (a table getter), subtracted from `+0xB0`
/// with `fsubs`.
///
/// Symbol: `dAcPy_c::TarzanRopeActionHasigoHangDown()`
pub unsafe fn d_ac_py_tarzan_rope_action_hasigo_hang_down(this: usize) {
    let model = DAcPy::at(this as usize).model() as usize;
    if crate::platform::call1(0x8016_9020, (model + 0x28) as u32) == 0 {
        return;
    }
    let model = DAcPy::at(this as usize).model() as usize;
    let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
    let f1 = crate::platform::read_f32(0x8037_0DA0 + 0x29C);
    acpy_b_model_anim(model, 52, f1, zero, zero);
    let getter = crate::platform::guest_fn!(0x8013_2530usize, fn(u32) -> f32);
    let offset = getter(this as u32);
    let y = DBaseActor::at(this as usize).pos().y();
    DAcPy::at(this as usize).set_unk_1538(10);
    DBaseActor::at(this as usize).pos().set_y(crate::platform::fsubs(y as f64, offset as f64));
    crate::platform::call2(0x8005_6C70, this as u32, 54);
    crate::platform::call1(0x8013_6EA0, this as u32);
    if crate::platform::call2(0x800D_1510, (this + crate::game::layouts::DAcPy::OFFSET_UNK_14FC) as u32, 1) != 0 {
        return;
    }
    DAcPy::at(this as usize).set_unk_1de8(30);
    let model = DAcPy::at(this as usize).model() as usize;
    let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
    let f1 = crate::platform::read_f32(0x8037_0DA0 + 0x74);
    acpy_b_model_anim(model, 6, f1, zero, zero);
    let method = acpy_b_actor_method(this, 0x294);
    crate::platform::call3(method, this as u32, 0x8037_5CAC, 1);
}

/// Puts the player into a bubble (balloon) after leaving the screen; returns
/// whether it did.
///
/// # Original
/// - Address: `0x80139210`, 440 B
/// - dAcPy_c::setBalloonInDispOutBase
///
/// # Confidence
/// high - literal branches. The vtable `+0x278` call gets `r3` only: the
/// `r4` there is whatever `0x80056CF0` left, which the Rust can't
/// reproduce (the slot is a no-argument method in the other callers).
///
/// Symbol: `dAcPy_c::setBalloonInDispOutBase(int, int)`
pub unsafe fn d_ac_py_set_balloon_in_disp_out_base(this: usize, kind: u32, flag: u32) -> u32 {
    if crate::platform::call1(0x8005_0D80, this as u32) == 0 {
        return 0;
    }
    if kind == 2 || kind == 0 {
        if crate::platform::call1(0x8004_DDE0, this as u32) != 0
            && crate::platform::call2(0x8005_6CF0, this as u32, 90) == 0
        {
            return 0;
        }
        if crate::platform::call2(0x8005_6CF0, this as u32, 184) != 0 {
            return 0;
        }
    } else {
        let method = acpy_b_actor_method(this, 0xE0);
        if crate::platform::call1(method, this as u32) != 0 {
            // r13-0x58B0 holds a pointer; the byte is at +0x900C6 (addis 9).
            let base = crate::platform::read_u32(acpy_b_r13(0xA750));
            if crate::platform::read_u8(base.wrapping_add(0x9_00C6) as usize) == 0 {
                return 0;
            }
        }
    }
    if crate::platform::call1(0x8012_DBE0, this as u32) != 0 {
        let other = crate::platform::call1(0x8012_DBE0, this as u32) as usize;
        let method = acpy_b_actor_method(other, 0x11C);
        crate::platform::call2(method, other as u32, kind);
    }
    if flag == 1 {
        crate::platform::call2(0x8005_6C70, this as u32, 184);
    }
    if crate::platform::call2(0x8005_6CF0, this as u32, 185) != 0 {
        let method = acpy_b_actor_method(this, 0x278);
        crate::platform::call1(method, this as u32);
    } else {
        let method = acpy_b_actor_method(this, 0x118);
        crate::platform::call3(method, this as u32, 11, 0);
    }
    if kind == 2 || kind == 0 {
        let method = acpy_b_actor_method(this, 0x434);
        crate::platform::call3(method, this as u32, 44, 0);
        let player = (DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32; // extsb
        let manager = crate::platform::read_u32(acpy_b_r13(0xA988));
        crate::platform::call5(0x800D_8BB0, manager, player, 4, 0, 0);
    }
    1
}

/// Propeller fly action: caps the spin timer, eases the vertical speed and
/// counts down the fly time.
///
/// # Original
/// - Address: `0x8013c6c0`, 248 B
/// - dAcPy_c::PropelActionFly
///
/// # Confidence
/// high - literal; `+0x17CE` is a signed halfword (`lha`).
///
/// Symbol: `dAcPy_c::PropelActionFly()`
pub unsafe fn d_ac_py_propel_action_fly(this: usize) {
    crate::platform::call1(0x8014_1EE0, this as u32);
    crate::platform::call1(0x8013_D060, this as u32);
    if (DAcPy::at(this as usize).unk_17ce() as i16) < 3000 {
        DAcPy::at(this as usize).set_unk_17ce(3000);
    }
    if DaPlBase::at(this as usize).flags_10d4() & 0x2 != 0 {
        DBaseActor::at(this as usize).speed().set_y(crate::platform::read_f32(0x802F_570C + 0x10));
    }
    if DaPlBase::at(this as usize).flags_10d4() & 0x1 != 0 {
        DAcPy::at(this as usize).set_unk_17c4(0);
    }
    if DaPlBase::at(this as usize).unk_14a4() == 0 {
        let target = crate::platform::read_f32(acpy_b_r2(0xA6FC));
        let step = crate::platform::read_f32(acpy_b_r2(0xA740));
        acpy_b_chase(this + 0xEC, target, step);
    } else {
        let target = crate::platform::read_f32(0x802F_570C + 0x2C);
        let step = crate::platform::read_f32(0x802F_570C + 0x30);
        acpy_b_chase(this + 0xEC, target, step);
    }
    let timer = DAcPy::at(this as usize).unk_17c4();
    if timer != 0 {
        DAcPy::at(this as usize).set_unk_17c4(timer.wrapping_sub(1));
    }
    if DAcPy::at(this as usize).unk_17c4() == 0 {
        crate::platform::call1(0x8013_C7C0, this as u32);
        if DaPlBase::at(this as usize).unk_14a4() == 0 {
            DaPlBase::at(this as usize).set_unk_14a8(30);
        } else {
            DaPlBase::at(this as usize).set_unk_14a8(10);
        }
    }
}

/// Propeller fall action: sets the fall speed, lands, slows the spin
/// animation, and spins again on a shake.
///
/// # Original
/// - Address: `0x8013c850`, 556 B
/// - dAcPy_c::PropelActionFall
///
/// # Confidence
/// high - literal branches; `+0x17CE` compares are signed (`lha`).
///
/// Symbol: `dAcPy_c::PropelActionFall()`
pub unsafe fn d_ac_py_propel_action_fall(this: usize) {
    let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
    if DBaseActor::at(this as usize).speed().y() < zero {
        crate::platform::call2(0x8005_6CB0, this as u32, 39);
    }
    if crate::platform::call2(0x8005_6CF0, this as u32, 41) != 0 {
        DBaseActor::at(this as usize).set_fall_speed_limit(crate::platform::read_f32(0x802F_570C + 0x18));
    } else {
        DBaseActor::at(this as usize).set_fall_speed_limit(crate::platform::read_f32(0x802F_570C + 0x14));
    }
    crate::platform::call2(0x8005_6CB0, this as u32, 168);
    crate::platform::call2(0x8005_6C70, this as u32, 169);
    crate::platform::call2(0x8005_6C70, this as u32, 146);
    if DaPlBase::at(this as usize).flags_10d4() & 0x1 != 0 {
        let method = acpy_b_actor_method(this, 0x414);
        crate::platform::call1(method, this as u32);
        let model = DAcPy::at(this as usize).model() as usize;
        let f1 = crate::platform::read_f32(0x8037_0DA0 + 0x80);
        let f2 = crate::platform::read_f32(0x8037_0DA0 + 0x84);
        let f3 = crate::platform::read_f32(acpy_b_r2(0xA6D8));
        acpy_b_model_anim(model, 7, f1, f2, f3);
        let method = acpy_b_actor_method(this, 0x294);
        crate::platform::call3(method, this as u32, 0x8037_5CEC, 0);
        return;
    }
    if (DAcPy::at(this as usize).unk_17ce() as i16) < 2000 {
        crate::platform::call2(0x8005_6CB0, this as u32, 41);
    } else {
        crate::platform::call2(0x8005_6C70, this as u32, 41);
    }
    crate::platform::call1(0x8013_D230, this as u32);
    if (DAcPy::at(this as usize).unk_17ce() as i16) < 1000 {
        DAcPy::at(this as usize).set_unk_17ce(1000);
        let model = DAcPy::at(this as usize).model() as usize;
        if DPyMdlBase::at(model).unk_154() != 158 {
            let model = DAcPy::at(this as usize).model() as usize;
            let f1 = crate::platform::read_f32(0x8037_0DA0 + 0x794);
            let f2 = crate::platform::read_f32(0x8037_0DA0 + 0x798);
            let f3 = crate::platform::read_f32(acpy_b_r2(0xA6D8));
            acpy_b_model_anim(model, 158, f1, f2, f3);
        }
    }
    let model = DAcPy::at(this as usize).model() as usize;
    if DPyMdlBase::at(model).unk_154() == 158 {
        let hit = acpy_b_check_frame(model + 0x28, crate::platform::read_f32(acpy_b_r2(0xA730))) != 0 || {
            let model = DAcPy::at(this as usize).model() as usize;
            acpy_b_check_frame(model + 0x28, crate::platform::read_f32(acpy_b_r2(0xA8D4))) != 0
        };
        if hit {
            crate::platform::call3(0x8005_7E70, this as u32, 284, 0);
        }
    }
    if crate::platform::call1(0x8005_E780, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        DAcPy::at(this as usize).set_unk_17ce(5000);
        let model = DAcPy::at(this as usize).model() as usize;
        DAcPy::at(this as usize).set_unk_17d0(1);
        let f3 = crate::platform::read_f32(acpy_b_r2(0xA6D8));
        let f1 = crate::platform::read_f32(0x8037_0DA0 + 0x674);
        let f2 = crate::platform::read_f32(0x8037_0DA0 + 0x678);
        acpy_b_model_anim(model, 134, f1, f2, f3);
        crate::platform::call1(0x8013_D1E0, this as u32);
    }
}

/// Starts the fall-down (pit death) demo: zeroes the speeds and changes the
/// demo state.
///
/// # Original
/// - Address: `0x8013ddd0`, 104 B
/// - dAcPy_c::setFallDownDemo
///
/// # Confidence
/// high - literal stores in listing order.
///
/// Symbol: `dAcPy_c::setFallDownDemo()`
pub unsafe fn d_ac_py_set_fall_down_demo(this: usize) {
    if crate::platform::call1(0x8005_0D80, this as u32) == 0 {
        return;
    }
    let zero = crate::platform::read_f32(acpy_b_r2(0xA6D8));
    DBaseActor::at(this as usize).set_gravity(zero);
    DBaseActor::at(this as usize).set_forward_speed(zero);
    DaPlBase::at(this as usize).set_unk_10c4(zero);
    DaPlBase::at(this as usize).set_unk_10c8(zero);
    DaPlBase::at(this as usize).set_unk_10cc(zero);
    DaPlBase::at(this as usize).set_unk_10d0(zero);
    DBaseActor::at(this as usize).speed().set_y(zero);
    crate::platform::call3(0x8004_E290, this as u32, 0x8037_6770, 0);
}

/// Hides the player when eaten, if its state machine is in the eaten state;
/// returns whether it did.
///
/// # Original
/// - Address: `0x8013e630`, 144 B
/// - dAcPy_c::setEatDieHide
///
/// # Confidence
/// high - the state machine is embedded at `+0x1418` (its vtable at
/// `+0x1418`); its slot `0x28` returns the state, whose slot `0x10` compares
/// against `0x803767F0`.
///
/// Symbol: `dAcPy_c::setEatDieHide()`
pub unsafe fn d_ac_py_set_eat_die_hide(this: usize) -> u32 {
    let machine = this + 0x1418;
    let method = acpy_b_object_method(machine, 0x28);
    let state = crate::platform::call1(method, machine as u32) as usize;
    let method = acpy_b_object_method(state, 0x10);
    if crate::platform::call2(method, state as u32, 0x8037_67F0) == 0 {
        return 0;
    }
    let model = DAcPy::at(this as usize).model() as usize;
    let method = acpy_b_object_method(model, 0x4C);
    crate::platform::call1(method, model as u32);
    crate::platform::call2(0x8005_6C70, this as u32, 187);
    DaPlBase::at(this as usize).set_unk_1458(1);
    1
}

/// Spits the player out when eaten, if its state machine is in the eaten
/// state; returns whether it did.
///
/// # Original
/// - Address: `0x8013e750`, 112 B
/// - dAcPy_c::setEatDieSpitOut
///
/// # Confidence
/// high - same state check as `setEatDieHide`.
///
/// Symbol: `dAcPy_c::setEatDieSpitOut()`
pub unsafe fn d_ac_py_set_eat_die_spit_out(this: usize) -> u32 {
    let machine = this + 0x1418;
    let method = acpy_b_object_method(machine, 0x28);
    let state = crate::platform::call1(method, machine as u32) as usize;
    let method = acpy_b_object_method(state, 0x10);
    if crate::platform::call2(method, state as u32, 0x8037_67F0) == 0 {
        return 0;
    }
    crate::platform::call1(0x8013_E5C0, this as u32);
    1
}

/// Exit-door demo, door opening: once the door is open, walks to its centre
/// or straight through.
///
/// # Original
/// - Address: `0x8013f4d0`, 152 B
/// - dAcPy_c::exeDemoOutDoor_OpenDoor
///
/// # Confidence
/// high - `li r4,-32768` is `0xFFFF8000`; the distance table at
/// `r2-0x56F8` is read with `lfsx` (4-byte floats).
///
/// Symbol: `dAcPy_c::exeDemoOutDoor_OpenDoor()`
pub unsafe fn d_ac_py_exe_demo_out_door_open_door(this: usize) {
    crate::platform::call3(0x8004_74E0, this as u32, 0xFFFF_8000, 2);
    let door = DaPlBase::at(this as usize).unk_100c();
    if door == 0 {
        return;
    }
    let actor = crate::platform::call1(0x8016_2D00, door) as usize;
    if actor == 0 {
        return;
    }
    if PlUnk100c::at(actor).unk_5d0() == 0 {
        return;
    }
    let x = DBaseActor::at(this as usize).pos().x();
    let centre = DaPlBase::at(this as usize).unk_3fc();
    let index = DAcPy::at(this as usize).unk_1548() << 2;
    let distance = crate::platform::fsubs(x as f64, centre as f64);
    let limit = crate::platform::read_f32((acpy_b_r2(0xA908) as u32).wrapping_add(index) as usize);
    let distance = distance.abs(); // fabs + frsp
    if distance > limit {
        crate::platform::call1(0x8013_F570, this as u32);
    } else {
        crate::platform::call1(0x8013_F6E0, this as u32);
    }
}

/// Exit-door demo, walk to the door's centre.
///
/// # Original
/// - Address: `0x8013f620`, 188 B
/// - dAcPy_c::exeDemoOutDoor_MoveCenter
///
/// # Confidence
/// high - vtable `+0x444` returns the facing angle, sign-extended to 16 bits
/// (`extsh r4,r0`) for `0x800474E0`.
///
/// Symbol: `dAcPy_c::exeDemoOutDoor_MoveCenter()`
pub unsafe fn d_ac_py_exe_demo_out_door_move_center(this: usize) {
    let near = crate::platform::read_f32(acpy_b_r2(0xA704));
    let x = DBaseActor::at(this as usize).pos().x();
    let centre = DaPlBase::at(this as usize).unk_3fc();
    let distance = crate::platform::fsubs(x as f64, centre as f64).abs();
    if distance < near {
        crate::platform::call1(0x8013_F6E0, this as u32);
        return;
    }
    let method = acpy_b_actor_method(this, 0x444);
    let angle = if x < centre {
        crate::platform::call2(method, this as u32, 0)
    } else {
        crate::platform::call2(method, this as u32, 1)
    };
    crate::platform::call3(0x8004_74E0, this as u32, angle as u16 as i16 as i32 as u32, 2);
    let target = DaPlBase::at(this as usize).unk_3fc();
    let step = DBaseActor::at(this as usize).forward_speed();
    acpy_b_chase(this + 0xAC, target, step);
}

/// Exit-door demo, walk into the door: fades the player out, then decides
/// whether to wait for the other players (`+0x1458` = 3 or 4).
///
/// # Original
/// - Address: `0x8013f750`, 360 B
/// - dAcPy_c::exeDemoOutDoor_MoveInter
///
/// # Confidence
/// high - the `0x802DCD74`/`0x802DCDC0` calls are the register save/restore
/// helpers (no state). The player mask byte is at `r13-0x59D8`.
///
/// Symbol: `dAcPy_c::exeDemoOutDoor_MoveInter()`
pub unsafe fn d_ac_py_exe_demo_out_door_move_inter(this: usize) {
    crate::platform::call3(0x8004_74E0, this as u32, 0xFFFF_8000, 2);
    let target = crate::platform::read_f32(acpy_b_r2(0xA6E8));
    let step = crate::platform::read_f32(acpy_b_r2(0xA764));
    acpy_b_chase(this + 0x2A70, target, step);
    crate::platform::call3(0x8015_F3B0, (this + 0x154C) as u32, 255, 15);
    if DAcPy::at(this as usize).unk_1548() == 0 {
        let target = DaPlBase::at(this as usize).unk_3fc();
        let step = crate::platform::read_f32(acpy_b_r2(0xA73C));
        acpy_b_chase(this + 0xAC, target, step);
    }
    if DaPlBase::at(this as usize).unk_145c() != 0 {
        return;
    }
    let mut still_out: u32 = 0; // r30
    let mut entering: u32 = 0; // r29
    let mut index: u32 = 0; // r28
    loop {
        let player = crate::platform::call1(0x8005_FB90, index);
        if player != 0 && player != this as u32 {
            let mask = crate::platform::read_u8(acpy_b_r13(0xA628)) as u32;
            if mask & (1u32 << (index & 0xFF)) != 0 {
                if crate::platform::call2(0x8005_6CF0, player, 100) == 0 {
                    still_out = 1;
                }
            } else if crate::platform::call2(0x8005_6CF0, player, 83) != 0 {
                entering = entering.wrapping_add(1);
            }
        }
        index += 1;
        if (index as i32) >= 4 {
            break;
        }
    }
    if still_out == 0 && entering == 0 {
        let door = DaPlBase::at(this as usize).unk_100c();
        if door != 0 {
            let actor = crate::platform::call1(0x8016_2D00, door) as usize;
            if actor != 0 {
                let state = DaPlBase::at(actor as usize).unk_5cc();
                if state.wrapping_sub(1) <= 1 {
                    DaPlBase::at(actor as usize).set_unk_5cc(3);
                }
                DaPlBase::at(this as usize).set_unk_1458(3);
            }
        }
    } else {
        DaPlBase::at(this as usize).set_unk_1458(4);
    }
    DAcPy::at(this as usize).set_unk_2a70(crate::platform::read_f32(acpy_b_r2(0xA6D8)));
    crate::platform::call2(0x8005_6C70, this as u32, 187);
    DaPlBase::at(this as usize).set_unk_145c(20);
}

/// Exit-door demo, wait for the door to close, then finish the demo.
///
/// # Original
/// - Address: `0x8013f8c0`, 144 B
/// - dAcPy_c::exeDemoOutDoor_WaitClose
///
/// # Confidence
/// high - the door actor's vtable `+0x280` is the "closed" check.
///
/// Symbol: `dAcPy_c::exeDemoOutDoor_WaitClose()`
pub unsafe fn d_ac_py_exe_demo_out_door_wait_close(this: usize) {
    crate::platform::call3(0x8004_74E0, this as u32, 0xFFFF_8000, 2);
    if DaPlBase::at(this as usize).unk_145c() != 0 {
        return;
    }
    let door = DaPlBase::at(this as usize).unk_100c();
    if door == 0 {
        return;
    }
    let actor = crate::platform::call1(0x8016_2D00, door) as usize;
    if actor == 0 {
        return;
    }
    let method = acpy_b_actor_method(actor, 0x280);
    if crate::platform::call1(method, actor as u32) == 0 {
        return;
    }
    let method = acpy_b_actor_method(this, 0x124);
    crate::platform::call2(method, this as u32, 1);
    DaPlBase::at(this as usize).set_unk_1458(5);
}

/// Ends the pipe-cannon demo: moves the player to `position` and changes the
/// demo state.
///
/// # Original
/// - Address: `0x8013faa0`, 32 B
/// - dAcPy_c::endDemoDokanCannon
///
/// # Confidence
/// high - the two `lfs`/`stfs` pairs are copied as bits; the tail call
/// passes `r6` = `0x80350000` as the listing leaves it.
///
/// Symbol: `dAcPy_c::endDemoDokanCannon(mVec3_c&)`
pub unsafe fn d_ac_py_end_demo_dokan_cannon(this: usize, position: usize) {
    DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::platform::read_u32(position)));
    DBaseActor::at(this as usize).pos().set_y(f32::from_bits(ActUnkDAcPyEndDemoDokanCannonPositionView::at(position).unk_4()));
    crate::platform::call4(0x8004_E290, this as u32, 0x8035_476C, 0, 0x8035_0000);
}

/// Power-up change, first step: starts the change from `+0x1090` to
/// `+0x14E0`; returns `0` when there is nothing to change.
///
/// # Original
/// - Address: `0x80140f40`, 168 B
/// - dAcPy_c::executeChangeInit
///
/// # Confidence
/// high - the last call's `r3` (`0x8004E040`) is the return value, as the
/// listing falls into the epilogue; `0x80127470` returns `f1`.
///
/// Symbol: `dAcPy_c::executeChangeInit()`
pub unsafe fn d_ac_py_execute_change_init(this: usize) -> u32 {
    let current = DaPlBase::at(this as usize).powerup();
    let next = DAcPy::at(this as usize).unk_14e0();
    if current == next {
        return 0;
    }
    let method = acpy_b_actor_method(this, 0xE4);
    crate::platform::call3(method, this as u32, next, 0);
    crate::platform::call1(0x8004_E050, this as u32);
    let player = (DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32; // extsb
    crate::platform::call1(0x8006_A7D0, player);
    crate::platform::call2(0x8014_1460, this as u32, 1);
    if DaPlBase::at(this as usize).powerup() == 3 {
        let limit_fn = crate::platform::guest_fn!(0x8012_7470usize, fn(u32) -> f32);
        let limit = limit_fn(this as u32);
        if DBaseActor::at(this as usize).speed().y() > limit {
            DBaseActor::at(this as usize).speed().set_y(limit);
        }
        crate::platform::call1(0x8012_E5A0, this as u32);
    }
    crate::platform::call1(0x8004_E040, this as u32)
}

/// Power-up change, main step: picks the model to show while flickering and
/// its variant.
///
/// # Original
/// - Address: `0x80141320`, 308 B
/// - dAcPy_c::executeChangeNormal
///
/// # Confidence
/// high - `extsb.` tests the byte at `+0x153E`; bit 0 of `0x80140FF0`'s
/// result picks `+0x14DC`; the last call's `r3` falls through as the return.
///
/// Symbol: `dAcPy_c::executeChangeNormal()`
pub unsafe fn d_ac_py_execute_change_normal(this: usize) -> u32 {
    let tick = crate::platform::call1(0x8014_0FF0, this as u32);
    let changing = DAcPy::at(this as usize).unk_153e() as i8;
    let mut kind = DaPlBase::at(this as usize).powerup();
    if changing != 0 {
        if tick & 1 != 0 {
            kind = DAcPy::at(this as usize).unk_14dc();
        }
        if kind == 0 || kind == 3 {
            let current = DaPlBase::at(this as usize).powerup();
            kind = if current == 0 && DAcPy::at(this as usize).unk_14dc() == 3 {
                0
            } else if current == 3 && DAcPy::at(this as usize).unk_14dc() == 0 {
                0
            } else {
                1
            };
        }
    } else {
        crate::platform::call2(0x8014_1460, this as u32, 0);
        DaPlBase::at(this as usize).set_unk_1078(8);
    }
    let model = DAcPy::at(this as usize).model() as usize;
    let method = acpy_b_object_method(model, 0x30);
    crate::platform::call2(method, model as u32, kind);
    let variant = match kind {
        2 => 1,
        6 => 2,
        _ => 0,
    };
    let model = DAcPy::at(this as usize).model() as usize;
    let method = acpy_b_object_method(model, 0x34);
    crate::platform::call2(method, model as u32, variant);
    crate::platform::call1(0x8004_E040, this as u32)
}

/// Leaves the demo start-wait state: a tail call into the empty
/// `0x8004E7A0`.
///
/// # Original
/// - Address: `0x80141630`, 4 B
/// - dAcPy_c::finalizeState_DemoStartWait
///
/// # Confidence
/// high - a single `b 0x8004e7a0` (which is a bare `blr`).
///
/// Symbol: `dAcPy_c::finalizeState_DemoStartWait()`
pub unsafe fn d_ac_py_finalize_state_demo_start_wait(this: usize) {
    crate::platform::call1(0x8004_E7A0, this as u32);
}

/// Body collision callback: ignores the actor's own rider/ridden partner,
/// then lets the hit handlers run and, for a kind-2 hit on a player with
/// `+0x1524` set, pushes back with the speed for the actor's power-up.
///
/// # Original
/// - Address: `0x80141cd0`, 352 B
/// - dAcPy_c::ccCallBack
///
/// # Confidence
/// high - `r3`/`r4` are the two collider records; their owners are at
/// `+4`. The speed table at `0x802F5130` is indexed by
/// `(r3 << 2) & 0x3FC` (`rlwinm r0,r3,2,22,29`).
///
/// Symbol: `dAcPy_c::ccCallBack(dCc_c*, dCc_c*)`
pub unsafe fn d_ac_py_cc_call_back(cc: usize, other: usize) {
    let kind = DCc::at(other).unk_2c();
    let owner = DCc::at(cc).owner() as usize;
    let them = DCc::at(other).owner() as usize;
    if kind == 0 || kind == 2 {
        if owner as u32 == DaPlBase::at(them).unk_3a8() {
            return;
        }
        if them as u32 == DaPlBase::at(owner).unk_3a8() {
            return;
        }
    }
    if crate::platform::call2(0x8014_16F0, cc as u32, other as u32) != 0 {
        return;
    }
    if DCc::at(other).unk_2c() == 0 && DActor::at(them).kind() == 1 {
        if crate::platform::call2(0x8004_7580, owner as u32, them as u32) != 0 {
            return;
        }
        if crate::platform::call2(0x8014_1A60, cc as u32, other as u32) != 0 {
            return;
        }
        if crate::platform::call2(0x8014_1BF0, cc as u32, other as u32) != 0 {
            return;
        }
    }
    if DCc::at(other).unk_2c() != 2 {
        return;
    }
    if crate::platform::call2(0x8004_7580, owner as u32, them as u32) != 0 {
        return;
    }
    if crate::platform::call2(0x8014_1A60, cc as u32, other as u32) != 0 {
        return;
    }
    if ActUnkDAcPyCcCallBackThemArr::at(them).unk_1524() == 0 {
        return;
    }
    let method = acpy_b_actor_method(owner, 0xE8);
    let index = crate::platform::call2(method, owner as u32, 0xFFFF_FFFF);
    let speed = crate::platform::read_f32(0x802F_5130 + ((index << 2) & 0x3FC) as usize);
    let push = crate::platform::guest_fn!(0x8005_3940usize, fn(u32, u32, u32, u32, f32) -> u32);
    let _ = push(owner as u32, cc as u32, other as u32, 2, speed);
}

/// Attack collision callback: a kind-0x12 attack goes to `0x8012E140`;
/// otherwise two kind-10 attacks clash through vtable `+0x3F4`.
///
/// # Original
/// - Address: `0x80142430`, 220 B
/// - dAcPy_c::atCcCallBack
///
/// # Confidence
/// high - `0x8012E140` reads `r4` (the other collider), which the listing
/// leaves set, so it is passed; the vtable `+0x3F0` call also gets that `r4`.
///
/// Symbol: `dAcPy_c::atCcCallBack(dCc_c*, dCc_c*)`
pub unsafe fn d_ac_py_at_cc_call_back(cc: usize, other: usize) {
    let kind = DCc::at(cc).unk_2d();
    let owner = DCc::at(cc).owner() as usize;
    let them = DCc::at(other).owner();
    if kind == 0x12 {
        crate::platform::call2(0x8012_E140, owner as u32, other as u32);
        return;
    }
    let method = acpy_b_actor_method(owner, 0x3F0);
    if crate::platform::call2(method, owner as u32, other as u32) != 0 {
        return;
    }
    if DCc::at(other).unk_2c() == 0 {
        if DAcPy::at(owner).unk_2a84() as i16 != 0 {
            return;
        }
        if DAcPy::at(them as usize).unk_2a84() as i16 != 0 {
            return;
        }
    }
    if DCc::at(cc).unk_2d() != 10 {
        return;
    }
    if DCc::at(other).unk_2d() != 10 {
        return;
    }
    let method = acpy_b_actor_method(owner, 0x3F4);
    crate::platform::call3(method, owner as u32, them, 5);
}

/// Stores the key-lock timer and mode, then tail-calls the key object's
/// `0x8005E3B0` with `0`.
///
/// # Original
/// - Address: `0x801472b0`, 20 B
/// - dAcPy_c::setInvalidKeyTimer
///
/// # Confidence
/// high - the tail call keeps `r5` (the second argument) as the listing
/// leaves it.
///
/// Symbol: `dAcPy_c::setInvalidKeyTimer(int, int)`
pub unsafe fn d_ac_py_set_invalid_key_timer(this: usize, timer: u32, mode: u32) {
    DAcPy::at(this).set_unk_27f0(timer);
    DAcPy::at(this).set_unk_27e8(mode);
    crate::platform::call3(0x8005_E3B0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0, mode);
}

/// Starts the midway-flag power-up effect: 90 frames, flag set.
///
/// # Original
/// - Address: `0x801474d0`, 20 B
/// - dAcPy_c::setChukanPowerUpEffect
///
/// # Confidence
/// high - two literal stores.
///
/// Symbol: `dAcPy_c::setChukanPowerUpEffect()`
pub unsafe fn d_ac_py_set_chukan_power_up_effect(this: usize) {
    DAcPy::at(this as usize).set_unk_27fc(90);
    DAcPy::at(this as usize).set_unk_2800(1);
}
