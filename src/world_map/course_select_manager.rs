//! `dCourseSelectManager_c`: the state machine that runs the course select
//! screen, 42 functions.
//!
//! Start at [`d_course_select_manager_ctor`] (its first function). The fields are typed by the
//! [`DCourseSelectManager`] view of guest memory
//! (`layouts/worldmap/dCourseSelectManager_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::GlobTbl80354e60;
use crate::game::layouts::GlobTbl80354e70;
use crate::game::layouts::Obj80429F50;
use crate::game::layouts::RecDCourseSelectManagerExecuteStateContinueEndWaitSource;
use crate::game::layouts::RecDCourseSelectManagerExecuteStateWorldSelectPtrAtThis0xC0;
use crate::game::layouts::FBase;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{CourseSelectManagerUnk52c, CourseSelectManagerUnk530, CourseSelectManagerUnk70, CourseSelectManagerUnkac, CourseSelectManagerUnkb0, CourseSelectManagerUnkb4, CourseSelectManagerUnkc0, CourseSelectManagerUnkc0Unk26c, DCourseSelectManager, DInfo, RecDCourseSelectManagerExecuteStateCharacterChangeWaitPad, RecDCourseSelectManagerExecuteStatePushAnimeEndWaitSub, RecDCourseSelectManagerExecuteStateTitleConfirmationButtonSelectPad, RecDCourseSelectManagerGetPlayerPowerupObject, RetDSaveMngGetSaveGame, RetManageGetInstance};
use super::engine::*;

/// Data table at `0x8035_4E60`, indexed by `d_course_select_manager_execute_state_key_wait`.
const TBL_80354E60: usize = 0x8035_4E60;

/// Data table at `0x8035_4E70`, indexed by `d_course_select_manager_execute_state_key_wait`.
const TBL_80354E70: usize = 0x8035_4E70;

/// Data table at `0x807D_0B88`, indexed by `d_course_select_manager_execute_state_continue_end_wait`.
const TBL_807D0B88: usize = 0x807D_0B88;

/// `"dCourseSelectManager_c::StateID_FadeEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_FADEENDWAIT: usize = 0x8082_1FD4;
/// `"dCourseSelectManager_c::StateID_ContinueCheck"`
const STR_DCOURSESELECTMANAGER_C_STATEID_CONTINUECHECK: usize = 0x8082_2000;
/// `"dCourseSelectManager_c::StateID_ContinueEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_CONTINUEENDWAIT: usize = 0x8082_2030;
/// `"dCourseSelectManager_c::StateID_KeyWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_KEYWAIT: usize = 0x8082_2060;
/// `"dCourseSelectManager_c::StateID_MenuSelect"`
const STR_DCOURSESELECTMANAGER_C_STATEID_MENUSELECT: usize = 0x8082_2088;
/// `"dCourseSelectManager_c::StateID_PushAnimeEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_PUSHANIMEENDWAIT: usize = 0x8082_20B4;
/// `"dCourseSelectManager_c::StateID_StockItemSelectWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_STOCKITEMSELECTWAIT: usize = 0x8082_20E8;
/// `"dCourseSelectManager_c::StateID_CollectionCoinWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_COLLECTIONCOINWAIT: usize = 0x8082_211C;
/// `"dCourseSelectManager_c::StateID_CharacterChangeWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_CHARACTERCHANGEWAIT: usize = 0x8082_2150;
/// `"dCourseSelectManager_c::StateID_SaveWindowOpen"`
const STR_DCOURSESELECTMANAGER_C_STATEID_SAVEWINDOWOPEN: usize = 0x8082_2184;
/// `"dCourseSelectManager_c::StateID_SaveButtonSelect"`
const STR_DCOURSESELECTMANAGER_C_STATEID_SAVEBUTTONSELECT: usize = 0x8082_21B4;
/// `"dCourseSelectManager_c::StateID_SaveWindowClose"`
const STR_DCOURSESELECTMANAGER_C_STATEID_SAVEWINDOWCLOSE: usize = 0x8082_21E8;
/// `"dCourseSelectManager_c::StateID_NowSave"`
const STR_DCOURSESELECTMANAGER_C_STATEID_NOWSAVE: usize = 0x8082_2218;
/// `"dCourseSelectManager_c::StateID_SaveEndWindowOnStage"`
const STR_DCOURSESELECTMANAGER_C_STATEID_SAVEENDWINDOWONSTAGE: usize = 0x8082_2240;
/// `"dCourseSelectManager_c::StateID_SaveEndAnimeWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_SAVEENDANIMEWAIT: usize = 0x8082_2278;
/// `"dCourseSelectManager_c::StateID_InterruptSaveWindowOpen"`
const STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEWINDOWOPEN: usize = 0x8082_22B0;
/// `"dCourseSelectManager_c::StateID_InterruptSaveButtonSelect"`
const STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEBUTTONSELECT: usize = 0x8082_22E8;
/// `"dCourseSelectManager_c::StateID_InterruptSaveWindowClose"`
const STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEWINDOWCLOSE: usize = 0x8082_2324;
/// `"dCourseSelectManager_c::StateID_InterruptNowSave"`
const STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTNOWSAVE: usize = 0x8082_2360;
/// `"dCourseSelectManager_c::StateID_InterruptSaveEndWindowOnStage"`
const STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEENDWINDOWONSTAGE: usize = 0x8082_2394;
/// `"dCourseSelectManager_c::StateID_InterruptSaveEndAnimeWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEENDANIMEWAIT: usize = 0x8082_23D4;
/// `"dCourseSelectManager_c::StateID_WorldSelect"`
const STR_DCOURSESELECTMANAGER_C_STATEID_WORLDSELECT: usize = 0x8082_2410;
/// `"dCourseSelectManager_c::StateID_EasyPairingWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_EASYPAIRINGWAIT: usize = 0x8082_2440;
/// `"dCourseSelectManager_c::StateID_SaveError"`
const STR_DCOURSESELECTMANAGER_C_STATEID_SAVEERROR: usize = 0x8082_2470;
/// `"dCourseSelectManager_c::StateID_TitleConfirmationWindowOpen"`
const STR_DCOURSESELECTMANAGER_C_STATEID_TITLECONFIRMATIONWINDOWOPEN: usize = 0x8082_249C;
/// `"dCourseSelectManager_c::StateID_TitleConfirmationButtonSelect"`
const STR_DCOURSESELECTMANAGER_C_STATEID_TITLECONFIRMATIONBUTTONSELECT: usize = 0x8082_24D8;
/// `"dCourseSelectManager_c::StateID_TitleConfirmationHitAnimeEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_TITLECONFIRMATIONHITANIMEENDWAIT: usize = 0x8082_2518;
/// `"dCourseSelectManager_c::StateID_TitleSceneChangeWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_TITLESCENECHANGEWAIT: usize = 0x8082_255C;
/// `"dCourseSelectManager_c::StateID_MsgOpenAnimeEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_MSGOPENANIMEENDWAIT: usize = 0x8082_2594;
/// `"dCourseSelectManager_c::StateID_MsgDispEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_MSGDISPENDWAIT: usize = 0x8082_25C8;
/// `"dCourseSelectManager_c::StateID_MsgExitAnimeEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_MSGEXITANIMEENDWAIT: usize = 0x8082_25F8;
/// `"dCourseSelectManager_c::StateID_YesNoWindowOpenAnimeEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_YESNOWINDOWOPENANIMEENDWAIT: usize = 0x8082_262C;
/// `"dCourseSelectManager_c::StateID_YesNoWindowDispEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_YESNOWINDOWDISPENDWAIT: usize = 0x8082_2668;
/// `"dCourseSelectManager_c::StateID_YesNoWindowExitAnimeEndWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_YESNOWINDOWEXITANIMEENDWAIT: usize = 0x8082_26A0;
/// `"dCourseSelectManager_c::StateID_LetterWindowWait"`
const STR_DCOURSESELECTMANAGER_C_STATEID_LETTERWINDOWWAIT: usize = 0x8082_26DC;
/// `dCourseSelectManager_c`'s vtable.
const VTABLE: u32 = 0x8082_1988;


/// Constructs a `dCourseSelectManager_c` screen in place (`// inferred:`).
///
/// Runs the actor base constructor, installs class vtable `0x80821988`, builds
/// the interface group at `+0x70..+0x84`, and the NW4R interface wrapper at
/// `+0x88`. The context `0x80834480` is the first `dCourseSelectManager_c`
/// state descriptor registered by [`register_state_descriptors_807c3d70`], which ties this constructor
/// to that class. The interface vtable is replaced by `0x808219D8`, the helper
/// at `+0xC8` is constructed with `0x8000FC30`, the singleton pointer
/// `0x80834470` is set to this object, four words at `+0x518..+0x524` are
/// cleared, and the byte at `+0x53C` is cleared.
///
/// # Original
/// `FUN_807C19D0`, `0x807C19D0`, 200 bytes,
/// `work/ghidra/rel-d_basesNP/export/807c19d0_FUN_807c19d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x8015FC90` and `0x8000FC30`; writes `+0x60`,
/// `+0x70..+0x88`, `+0xC8`, `+0x518..+0x524`, `+0x53C` and the global
/// `0x80834470`.
///
/// # Safety
/// `actor` must point to at least `0x53D` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the descriptor context at `0x80834480`.
pub unsafe fn d_course_select_manager_ctor(actor: usize) -> usize {
    let manager = DCourseSelectManager::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(D_BASE_CT, actor);
    platform::write_u32(actor + DCourseSelectManager::OFFSET_VPTR, crate::platform::rel(VTABLE));
    manager.set_unk_70(crate::platform::rel(0x8082_1A08));
    manager.set_unk_74(crate::platform::rel(0x807D_1018));
    manager.set_unk_78(crate::platform::rel(0x8082_1A38));
    manager.set_unk_7c(crate::platform::rel(0x8082_1A50));
    manager.set_unk_80(actor as u32);
    manager.set_unk_84(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        S_STATE_METHOD_USR_FI_CT,
        actor + 0x88,
        actor + 0x74,
        actor + 0x78,
        crate::platform::rel(0x8083_4480u32)
    );
    manager.set_unk_70(crate::platform::rel(0x8082_19D8));
    // unknown: 0x8000FC30 initialises the helper object at `+0xC8`.
    abi_call1!(D_COURSE_SELECT_GUIDE_CT, manager.guide().addr());
    platform::write_u32(crate::platform::rel(0x8083_4470), actor as u32);
    manager.set_unk_518(0);
    manager.set_unk_51c(0);
    manager.set_unk_520(0);
    manager.set_unk_524(0);
    manager.set_unk_53c(0);
    actor
}

/// Dispatches the pending world-map request and re-syncs the four player
/// records when none is set.
///
/// Tests the eleven request bytes `+0x53D..+0x54D` in a fixed priority order
/// and, for the first one set, either switches the state interface `+0x70` to
/// one of eight BSS state records or performs the `+0x53E` side-effect block
/// first. With no request pending it clears each `+0x549 + i` byte, asks
/// `0x800B4710(i)` whether player `i` is "state 3", and forwards
/// `+0x560 + i*4` through the `0x80354E60` slot table.
///
/// # Original
/// - Ghidra: `FUN_807c22c0` at `0x807C22C0` (576 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c22c0_FUN_807c22c0.c`
///
/// # Arguments
/// * `this` - the actor; state interface `+0x70`, drawn record `+0xAC`,
///   request bytes `+0x53D..+0x54D`, value `+0x550`, player objects
///   `+0x518 + i*4`, player values `+0x560 + i*4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x53D` on one arm, writes the drawn record on another, plays sound
/// ids `0x7C`/`1`/`2`, writes the two `main.dol` slot tables and switches the
/// state record through `+0x70`'s `+0x18` slot.
///
/// # Safety
/// The eight BSS state records must be constructed (`0x807C19D0`), and
/// `0x8042A488`/`0x8042A4A8` must hold sound state objects.
///
/// # Confidence
/// medium - all 144 words decode and every offset, sound id and state record is
/// read; medium because the eleven request flags are set outside this body set
/// and `0x80354E60`/`0x80354E70` are `main.dol` BSS.
pub unsafe fn d_course_select_manager_execute_state_key_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if manager.unk_541() != 0 {
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_44C0));
        return;
    }
    if manager.unk_542() != 0 {
        manager.set_unk_53d(0);
        abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 1);
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_46C0));
        return;
    }
    if manager.unk_544() != 0 {
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4B80));
        return;
    }
    if manager.unk_53e() != 0 {
        let record = manager.unk_ac() as usize;
    let record_obj = CourseSelectManagerUnkac::at(record);
        record_obj.set_unk_271(1);
        record_obj.set_unk_268(manager.unk_550());
        record_obj.set_unk_273(0);
        abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x7C, 1);
        abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 2);
        // observed: the two small setters write `+0x4FF` and `+0x503/+0x505/
        // +0x502`; both stay address-only.
        abi_call1!(crate::platform::rel(0x807C_3AF0), this);
        abi_call1!(crate::platform::rel(0x807C_3A70), this);
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4580));
        return;
    }
    if manager.unk_53f() != 0 {
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_49C0));
        return;
    }
    if manager.unk_547() != 0 {
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4C40));
        return;
    }
    if manager.unk_548() != 0 {
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4600));
        return;
    }
    if manager.unk_54d() != 0 {
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4D00));
        return;
    }

    // 2. four-player resync. `slot` is a word index for both tables and for
    // `this`, with no bound check.
    for i in 0..4usize {
        if WmByteCell::at(this + DCourseSelectManager::OFFSET_UNK_549 + i).value() != 0 {
            WmByteCell::at(this + DCourseSelectManager::OFFSET_UNK_549 + i).set_value(0);
            if abi_call1!(D_GAME_COM_PLAYER_ENTER_CHECK, i as u32) != 0 {
                let slot = GlobTbl80354e60::at(TBL_80354E60).unk_0(i) as usize;
                let value = WmWordCell::at(this + DCourseSelectManager::OFFSET_UNK_560 + i * 4).value();
                GlobTbl80354e70::at(TBL_80354E70).set_unk_0(slot, value);
                abi_call2!(
                    crate::platform::rel(0x8075_9770),
                    WmWordCell::at(this + DCourseSelectManager::OFFSET_UNK_518 + slot * 4).value(),
                    value
                );
            }
        }
    }
}

/// Opens the first half of the `+0x4F0` state pair and captures the clock.
///
/// # Original
/// - Ghidra: `FUN_807c39d0` at `0x807C39D0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c39d0_FUN_807c39d0.c`
///
/// # Arguments
/// * `this` - object with the byte flags at `+0x502..+0x505` and the word
///   latch at `+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x502` is clear: sets `+0x502`/`+0x504`, clears `+0x503`/`+0x505`,
/// and copies the `main.dol` word at `0x8042B150` into `+0x4F0`.
///
/// # Safety
/// `this` must point to the live 0x500-byte state object.
///
/// # Confidence
/// high - seven stores and the global load are literal in the export.
pub unsafe fn open_guide_state_with_clock_807c39d0(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if manager.guide().unk_43a() != 0 {
        return;
    }
    manager.guide().set_unk_43a(1);
    manager.guide().set_unk_43c(1);
    manager.guide().set_unk_43b(0);
    manager.guide().set_unk_428(platform::read_u32(0x8042_B150));
    manager.guide().set_unk_43d(0);
}

/// Opens the first half of the state pair with a zero latch.
///
/// # Original
/// - Ghidra: `FUN_807c3a10` at `0x807C3A10` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3a10_FUN_807c3a10.c`
///
/// # Arguments
/// * `this` - object with the `+0x502..+0x505` flags and `+0x4F0` latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same gate as [`open_guide_state_with_clock_807c39d0`], but the latch is cleared instead of loaded.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - byte-for-byte the sibling of `0x807C39D0` with `li r0,0`.
pub unsafe fn open_guide_state_zero_latch_807c3a10(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if manager.guide().unk_43a() != 0 {
        return;
    }
    manager.guide().set_unk_43a(1);
    manager.guide().set_unk_43c(1);
    manager.guide().set_unk_43b(0);
    manager.guide().set_unk_43d(0);
    manager.guide().set_unk_428(0);
}

/// Opens the first half of the state pair and raises `+0x505`.
///
/// # Original
/// - Ghidra: `FUN_807c3a40` at `0x807C3A40` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3a40_FUN_807c3a40.c`
///
/// # Arguments
/// * `this` - object with the `+0x502..+0x505` flags and `+0x4F0` latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x502`, `+0x504`, `+0x505`; clears `+0x503` and the latch.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - the same guard and six stores are literal.
pub unsafe fn open_guide_state_raise_flag_807c3a40(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if manager.guide().unk_43a() != 0 {
        return;
    }
    manager.guide().set_unk_43a(1);
    manager.guide().set_unk_43c(1);
    manager.guide().set_unk_43b(0);
    manager.guide().set_unk_428(0);
    manager.guide().set_unk_43d(1);
}

/// Resets the first half of the state pair.
///
/// # Original
/// - Ghidra: `FUN_807c3a70` at `0x807C3A70` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3a70_FUN_807c3a70.c`
///
/// # Arguments
/// * `this` - object with the `+0x502`, `+0x503`, `+0x505` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x503`, clears `+0x505` and `+0x502`. Unlike the `+0x39D0` group it
/// has no guard and does not touch `+0x504` or the latch.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - three stores and `blr`, no branch.
pub unsafe fn reset_guide_state_first_half_807c3a70(this: usize) {
    let manager = DCourseSelectManager::at(this);
    manager.guide().set_unk_43b(1);
    manager.guide().set_unk_43d(0);
    manager.guide().set_unk_43a(0);
}

/// Opens the second half of the state pair.
///
/// # Original
/// - Ghidra: `FUN_807c3a90` at `0x807C3A90` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3a90_FUN_807c3a90.c`
///
/// # Arguments
/// * `this` - object with the `+0x4EC` latch and `+0x4FE..+0x501` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Guarded by `+0x4FE`; then sets `+0x4FE`/`+0x500`, clears `+0x4FF`/`+0x501`
/// and the `+0x4EC` latch.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - five stores and the guard are literal.
pub unsafe fn open_guide_second_half_807c3a90(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if manager.guide().unk_436() != 0 {
        return;
    }
    manager.guide().set_unk_436(1);
    manager.guide().set_unk_438(1);
    manager.guide().set_unk_437(0);
    manager.guide().set_unk_439(0);
    manager.guide().set_unk_424(0);
}

/// Opens the second half of the state pair and raises `+0x501`.
///
/// # Original
/// - Ghidra: `FUN_807c3ac0` at `0x807C3AC0` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3ac0_FUN_807c3ac0.c`
///
/// # Arguments
/// * `this` - object with the `+0x4EC` latch and `+0x4FE..+0x501` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x4FE`, `+0x500`, `+0x501`; clears `+0x4FF` and the latch.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - the sibling of `0x807C3A90` with `+0x501` raised.
pub unsafe fn open_guide_second_half_raise_flag_807c3ac0(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if manager.guide().unk_436() != 0 {
        return;
    }
    manager.guide().set_unk_436(1);
    manager.guide().set_unk_438(1);
    manager.guide().set_unk_437(0);
    manager.guide().set_unk_424(0);
    manager.guide().set_unk_439(1);
}

/// Raises the `+0x4FF` flag.
///
/// # Original
/// - Ghidra: `FUN_807c3af0` at `0x807C3AF0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3af0_FUN_807c3af0.c`
///
/// # Arguments
/// * `this` - object with the `+0x4FF` flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to `+0x4FF`.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - one store.
pub unsafe fn set_guide_unk_437_807c3af0(this: usize) {
    let manager = DCourseSelectManager::at(this);
    manager.guide().set_unk_437(1);
}

/// Reads the `+0x500` flag.
///
/// # Original
/// - Ghidra: `FUN_807c3b00` at `0x807C3B00` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3b00_FUN_807c3b00.c`
///
/// # Arguments
/// * `this` - object with the `+0x500` byte.
///
/// # Returns
/// The zero-extended byte at `+0x500`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - a single `lbz` and `blr`.
pub unsafe fn get_guide_unk_438_807c3b00(this: usize) -> u32 {
    let manager = DCourseSelectManager::at(this);
    manager.guide().unk_438() as u32
}

/// Opens the `+0x506` and `+0x50E` state pairs.
///
/// # Original
/// - Ghidra: `FUN_807c3b10` at `0x807C3B10` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3b10_FUN_807c3b10.c`
///
/// # Arguments
/// * `this` - object with the `+0x506..+0x50F` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x506`, `+0x508`, `+0x50E`; clears `+0x507` and `+0x50F`.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - five contiguous stores.
pub unsafe fn open_guide_state_pairs_807c3b10(this: usize) {
    let manager = DCourseSelectManager::at(this);
    manager.guide().set_unk_43e(1);
    manager.guide().set_unk_440(1);
    manager.guide().set_unk_43f(0);
    manager.guide().set_unk_446(1);
    manager.guide().set_unk_447(0);
}

/// Raises the `+0x507` and `+0x50F` flags.
///
/// # Original
/// - Ghidra: `FUN_807c3b30` at `0x807C3B30` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3b30_FUN_807c3b30.c`
///
/// # Arguments
/// * `this` - object with the `+0x507` and `+0x50F` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to both flags.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - two stores.
pub unsafe fn set_fields_507_50f_807c3b30(this: usize) {
    let manager = DCourseSelectManager::at(this);
    manager.guide().set_unk_43f(1);
    manager.guide().set_unk_447(1);
}

/// Raises `+0x53D` and clears `+0x540`.
///
/// # Original
/// - Ghidra: `FUN_807c3b40` at `0x807C3B40` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3b40_FUN_807c3b40.c`
///
/// # Arguments
/// * `this` - object with the `+0x53D`/`+0x540` request bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the request byte and clears the paired byte.
///
/// # Safety
/// `this` must point to the live state object.
///
/// # Confidence
/// high - two stores.
pub unsafe fn set_53d_clear_540_807c3b40(this: usize) {
    let manager = DCourseSelectManager::at(this);
    manager.set_unk_53d(1);
    manager.set_unk_540(0);
}

/// Looks up one player's slot record through the `0x80354E60` index table.
///
/// # Original
/// - Ghidra: `FUN_807c3b60` at `0x807C3B60` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3b60_FUN_807c3b60.c`
///
/// # Arguments
/// * `this` - object whose `+0x518` array holds four slot pointers.
/// * `player` - player index into the `main.dol` word table at `0x80354E60`.
///
/// # Returns
/// The slot's word at `+0x238`, or `0` when the slot pointer is null.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player` must index the four-entry table, and a non-null slot must be live.
///
/// # Confidence
/// high - the two dependent loads and the null test are literal.
pub unsafe fn d_course_select_manager_get_player_powerup(this: usize, player: u32) -> u32 {
    let slot_index = GlobTbl80354e60::at(TBL_80354E60).unk_0(player as usize) as usize;
    let object = WmWordCell::at(this + DCourseSelectManager::OFFSET_UNK_518 + slot_index * 4).value() as usize;
    if object == 0 {
        return 0;
    }
    RecDCourseSelectManagerGetPlayerPowerupObject::at(object).unk_238()
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_807c1ae0` at `0x807C1AE0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1ae0_FUN_807c1ae0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn release_object_if_counted_807c1ae0(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Clears `+0x548` and then runs the two `0x807C3Axx` refreshes.
///
/// # Original
/// - Ghidra: `FUN_807c2810` at `0x807C2810` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2810_FUN_807c2810.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores byte `0` at `+0x548`, then calls `0x807C3A10(this)` and
/// `0x807C3A90(this)`.
///
/// # Safety
/// `this` must be valid for both callees.
///
/// # Confidence
/// high - the byte store, both direct calls and the `mr r3,r31` reloads are
/// literal.
pub unsafe fn d_course_select_manager_finalize_state_stock_item_select_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    manager.set_unk_548(0);
    abi_call1!(crate::platform::rel(0x807C_3A10), this);
    abi_call1!(crate::platform::rel(0x807C_3A90), this);
}

/// Runs `0x800FD1F0` and latches the `+0x530` object twice.
///
/// # Original
/// - Ghidra: `FUN_807c2970` at `0x807C2970` (64 bytes)
/// - Extent: `0x807C2970..0x807C29B0` (64 bytes), closing `blr` at `0x807C29AC`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2970_FUN_807c2970.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800FD1F0(this)`, then writes `1` at
/// `*(*(this + 0x530) + 0x28C)` and byte `1` at
/// `*(*(this + 0x530) + 0x295)`.
///
/// # Safety
/// The `+0x530` member must remain live across both independent reloads.
///
/// # Confidence
/// high - the two `lwz` reloads, the word and byte stores and the call are
/// literal.
pub unsafe fn d_course_select_manager_initialize_state_save_window_open(this: usize) {
    let manager = DCourseSelectManager::at(this);
    abi_call1!(D_WM_LIB_SAVE_PLAYER_POS_INFO, this);
    let object = manager.unk_530() as usize;
    let manager_530 = CourseSelectManagerUnk530::at(object);
    manager_530.set_unk_28c(1);
    manager_530.set_unk_295(1);
}

/// Dispatches one of four `0x8083xxxx` callbacks from `+0x550`.
///
/// # Original
/// - Ghidra: `FUN_807c25b0` at `0x807C25B0` (328 bytes)
/// - Extent: `0x807C25B0..0x807C26F8` (328 bytes), closing `blr` at `0x807C26F4`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c25b0_FUN_807c25b0.c`
///
/// # Arguments
/// * `this` - owner of the `+0x550` state, `+0xBC`/`+0xB0` subobjects and the
///   embedded `+0x70` callback object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State `0` writes `0x807714F0() & 0xFF` and a byte flag; every state runs one
/// `+0x18` virtual with a different descriptor.
///
/// # Safety
/// `this + 0x70` must hold a live vtable.
///
/// # Confidence
/// high - the four descriptors (`0x80834640`, `0x80834680`, `0x808346C0`,
/// `0x80834840`, `0x80834A80`), the `0x7F` sound id and the `0x2` flag test are
/// literal.
pub unsafe fn d_course_select_manager_execute_state_push_anime_end_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let state = manager.unk_550();
    match state {
        0 => {
            abi_call3!(
                SND_AUDIO_MGR_START_SYSTEM_SE,
                platform::read_u32(0x8042_A488),
                0x7F,
                1
            );
            let value = call0_ret(crate::platform::rel(0x8077_14F0)) & 0xFF;
            let sub = manager.unk_bc() as usize;
            RecDCourseSelectManagerExecuteStatePushAnimeEndWaitSub::at(sub).set_unk_b44(value);
            RecDCourseSelectManagerExecuteStatePushAnimeEndWaitSub::at(sub).set_unk_b4d(1);
            vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4640));
        }
        1 => {
            abi_call3!(
                SND_AUDIO_MGR_START_SYSTEM_SE,
                platform::read_u32(0x8042_A488),
                0x7F,
                1
            );
            let sub = manager.unk_b0() as usize;
            RecDCourseSelectManagerExecuteStatePushAnimeEndWaitSub::at(sub).set_unk_67e(1);
            vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4680));
        }
        2 => {
            let handle = abi_call2!(
                D_SAVE_MNG_GET_SAVE_GAME,
                platform::read_u32(0x8042_A040),
                0xFFFF_FFFF
            ) as usize;
            let handle_obj = RetDSaveMngGetSaveGame::at(handle);
            let descriptor = if handle_obj.unk_2() & 2 == 0 {
                crate::platform::rel(0x8083_4840)
            } else {
                crate::platform::rel(0x8083_46C0)
            };
            vmethod1(this + 0x70, 0x18, descriptor);
        }
        3 => {
            vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4A80));
        }
        _ => {}
    }
}

/// First of two state handlers that latch `+0x284` and play `0x80834740`.
///
/// # Original
/// - Ghidra: `FUN_807c2a00` at `0x807C2A00` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2a00_FUN_807c2a00.c`
///
/// # Arguments
/// * `this` - owner of the `+0x530` state object and the `+0x70` callback.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the world flags at `0x80429F50`/`0x8042A464`, allocates through the
/// `0x8042A468` vtable, and optionally sets the `0x1D8` frame bit `0x20`.
///
/// # Safety
/// `this + 0x530` and the global records must be live.
///
/// # Confidence
/// high - the `0x8`/`0x4` flag tests, the `0x900` request, the `0x800B53A0`
/// fallback and the `0x20` frame bit are literal.
pub unsafe fn d_course_select_manager_execute_state_save_button_select(this: usize) {
    course_select_execute_save_button_select_shared(this, crate::platform::rel(0x8083_4740));
}

/// Second copy of [`d_course_select_manager_execute_state_save_button_select`], using descriptor `0x808348C0`.
///
/// # Original
/// - Ghidra: `FUN_807c2e50` at `0x807C2E50` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2e50_FUN_807c2e50.c`
///
/// # Arguments
/// * `this` - owner of the `+0x530` state object and the `+0x70` callback.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_course_select_manager_execute_state_save_button_select`], with descriptor `0x808348C0`.
///
/// # Safety
/// Same as [`d_course_select_manager_execute_state_save_button_select`].
///
/// # Confidence
/// high - byte-for-byte identical to [`d_course_select_manager_execute_state_save_button_select`] apart from the descriptor.
pub unsafe fn d_course_select_manager_execute_state_interrupt_save_button_select(this: usize) {
    course_select_execute_save_button_select_shared(this, crate::platform::rel(0x8083_48C0));
}

/// Destroys the `+0x18` member and optionally releases the object.
///
/// # Original
/// - Ghidra: `FUN_807c1b20` at `0x807C1B20` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1b20_FUN_807c1b20.c`
///
/// # Arguments
/// * `object` - object whose `+0x18` member is released.
/// * `free` - positive when the owning allocator must free `object`.
///
/// # Returns
/// `object` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - the null guard, the `addic.` member test and both direct calls are
/// explicit; the shape matches the already-translated [`destruct_and_free_when_flagged_806511d0`].
pub unsafe fn destroy_member_and_release_807c1b20(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Second copy of the `0x807C1B20` member destructor.
///
/// # Original
/// - Ghidra: `FUN_807c1b80` at `0x807C1B80` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1b80_FUN_807c1b80.c`
///
/// # Arguments
/// * `object` - object whose `+0x18` member is released.
/// * `free` - positive when the owning allocator must free `object`.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_and_release_807c1b20`].
///
/// # Safety
/// `object` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - identical body; the extra `bc 12,2` at `0x807C1BA4` is a redundant
/// re-test of the `object != 0` guard emitted by the compiler.
pub unsafe fn destroy_member_and_release_807c1b80(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Closes both state halves and re-dispatches the `+0x70` pane.
///
/// # Original
/// - Ghidra: `FUN_807c1fe0` at `0x807C1FE0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1fe0_FUN_807c1fe0.c`
///
/// # Arguments
/// * `this` - object with the `+0x53E` flag, the two state halves and the
///   `+0x70` pane vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x53E`, runs [`open_guide_state_zero_latch_807c3a10`] and [`open_guide_second_half_807c3a90`], calls
/// `0x8019CC70(*(0x8042A4A8))`, then runs pane virtual slot `+0x18` with
/// `0x80834540` (`0x8083` is main.dol data, not in the REL image).
///
/// # Safety
/// `this` must be live, the pane vtable valid and the audio handle initialised.
///
/// # Confidence
/// high - the byte store, both block calls, the global load and the
/// `lwz`/`lwz 0x18`/`bcctr` sequence are literal.
pub unsafe fn close_windows_and_enter_key_wait_807c1fe0(this: usize) {
    let manager = DCourseSelectManager::at(this);
    manager.set_unk_53e(0);
    open_guide_state_zero_latch_807c3a10(this);
    open_guide_second_half_807c3a90(this);
    abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
    let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
    abi_call2!(
        manager_70.unk_18() as usize,
        this + 0x70,
        crate::platform::rel(0x8083_4540u32)
    );
}

/// Latches the `+0xAFD` flag from `0x807BB0C0` and re-dispatches the pane.
///
/// # Original
/// - Ghidra: `FUN_807c2070` at `0x807C2070` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2070_FUN_807c2070.c`
///
/// # Arguments
/// * `this` - object with the `+0x70` pane vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807BB0C0()` (which always returns 0) into
/// `*(0x80429F7C) + 0xAFD`, then runs pane virtual slot `+0x18` with
/// `0x80834540`.
///
/// # Safety
/// The `0x80429F7C` global must hold a live object and the pane vtable must be
/// valid.
///
/// # Confidence
/// high - the `lwz -0x6084(r4)` global, the `stb` of `r3` and the
/// `lwz`/`lwz 0x18`/`bcctr` dispatch are literal.
pub unsafe fn d_course_select_manager_execute_state_fade_end_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let object = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(object);
    info.set_unk_afd(return_0_807bb0c0() as u8);
    let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
    abi_call2!(
        manager_70.unk_18() as usize,
        this + 0x70,
        crate::platform::rel(0x8083_4540u32)
    );
}

/// Plays cue `0x79`, restarts the state pair and latches `+0x8DD` on `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_807c2710` at `0x807C2710` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2710_FUN_807c2710.c`
///
/// # Arguments
/// * `this` - object with the `+0xB4` member.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80195380(*(0x8042A488), 0x79, 1)`, then [`set_guide_unk_437_807c3af0`],
/// [`reset_guide_state_first_half_807c3a70`], and finally writes byte `1` at
/// `*(*(this + 0xB4) + 0x8DD)`.
///
/// # Safety
/// `this` and its `+0xB4` member must be live; the audio handle must exist.
///
/// # Confidence
/// high - both direct calls, the `mr r3,r31` reloads, the `0x79`/`1` literals
/// and the `lwz 0xB4`/`stb 0x8DD` pair are literal.
pub unsafe fn d_course_select_manager_initialize_state_stock_item_select_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x79, 1);
    set_guide_unk_437_807c3af0(this);
    reset_guide_state_first_half_807c3a70(this);
    let object = manager.unk_b4() as usize;
    let object_obj = CourseSelectManagerUnkb4::at(object);
    object_obj.set_unk_8dd(1);
}

/// Chooses between closing the state and dispatching a pane event.
///
/// # Original
/// - Ghidra: `FUN_807c2b70` at `0x807C2B70` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2b70_FUN_807c2b70.c`
///
/// # Arguments
/// * `this` - object with the `+0x530` controller, `+0x542` flag and `+0x70`
///   pane vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `*(*(this + 0x530) + 0x295) == 0`: if the controller mode at
/// `+0x284` is `1`, calls [`close_windows_and_enter_key_wait_807c1fe0`] and clears `+0x542`; otherwise runs
/// pane virtual slot `+0x18` with `0x80834780`.
///
/// # Safety
/// `this` and its `+0x530` member must be live and the pane vtable valid.
///
/// # Confidence
/// high - the byte test, the word compare against 1 and both arms are literal;
/// the `lwzu r12,0x70(r3)` pre-increment confirms the `this + 0x70` receiver.
pub unsafe fn d_course_select_manager_execute_state_save_window_close(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let object = manager.unk_530() as usize;
    let manager_530 = CourseSelectManagerUnk530::at(object);
    if manager_530.unk_295() == 0 {
        if manager_530.unk_284() == 1 {
            crate::platform::in_frame(crate::platform::rel(0x807C_1FE0u32), || close_windows_and_enter_key_wait_807c1fe0(this));
            manager.set_unk_542(0);
        } else {
            let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_4780u32)
            );
        }
    }
}

/// Runs `0x800FD1F0` and seeds the `+0x530` controller state.
///
/// # Original
/// - Ghidra: `FUN_807c2db0` at `0x807C2DB0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2db0_FUN_807c2db0.c`
///
/// # Arguments
/// * `this` - object with the `+0x530` controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800FD1F0(this)`, then writes `0xF` at `*(*(this + 0x530) + 0x28C)`
/// and byte `1` at `*(*(this + 0x530) + 0x295)`.
///
/// # Safety
/// The `+0x530` member must remain live across the two `lwz` reloads.
///
/// # Confidence
/// high - the same three stores and reloads as the already-translated
/// [`d_course_select_manager_initialize_state_save_window_open`], with `0x28C = 15` instead of `1`.
pub unsafe fn d_course_select_manager_initialize_state_interrupt_save_window_open(this: usize) {
    let manager = DCourseSelectManager::at(this);
    abi_call1!(D_WM_LIB_SAVE_PLAYER_POS_INFO, this);
    let object = manager.unk_530() as usize;
    let manager_530 = CourseSelectManagerUnk530::at(object);
    manager_530.set_unk_28c(0xF);
    manager_530.set_unk_295(1);
}

/// Arms the `+0xC0` controller, latches `0x807714F0` and plays cue `0x79`.
///
/// # Original
/// - Ghidra: `FUN_807c31f0` at `0x807C31F0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c31f0_FUN_807c31f0.c`
///
/// # Arguments
/// * `this` - object with the `+0xC0` controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets byte `1` at `*(*(this + 0xC0) + 0x2B3)` and at
/// `*(*(*(this + 0xC0) + 0x26C) + 0x229)`, stores the low byte of
/// `0x807714F0()` at `*(*(this + 0xC0) + 0x27C)`, runs [`set_guide_unk_437_807c3af0`] and
/// [`reset_guide_state_first_half_807c3a70`], then `0x80195380(*(0x8042A488), 0x79, 1)`.
///
/// # Safety
/// The `+0xC0` member and its `+0x26C` child must be live; the audio handle
/// must exist.
///
/// # Confidence
/// high - the nested `lwz` chains, the `rlwinm ...,0,24,31` byte mask, the two
/// direct block calls and the `0x79`/`1` literals are literal.
pub unsafe fn d_course_select_manager_initialize_state_world_select(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let object = manager.unk_c0() as usize;
    let object_obj = CourseSelectManagerUnkc0::at(object);
    object_obj.set_unk_2b3(1);
    let child = object_obj.unk_26c() as usize;
    let child_obj = CourseSelectManagerUnkc0Unk26c::at(child);
    child_obj.set_unk_229(1);
    let result = get_global_8042a24d_807714f0();
    let controller = manager.unk_c0() as usize;
    let controller_obj = CourseSelectManagerUnkc0::at(controller);
    controller_obj.set_unk_27c((result & 0xFF) as u32);
    set_guide_unk_437_807c3af0(this);
    reset_guide_state_first_half_807c3a70(this);
    abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x79, 1);
}

/// Clears the `+0x53F` latch and opens both state halves when the `+0x2B3` gate is low.
///
/// # Original
/// - Ghidra: `FUN_807c3260` at `0x807C3260` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3260_FUN_807c3260.c`
///
/// # Arguments
/// * `this` - manager/state object with the sub-object pointer at `+0xC0`, the
///   latch at `+0x53F` and the layout vtable at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `*(u8 *)(*(u32 *)(this + 0xC0) + 0x2B3) == 0` it clears `+0x53F`, runs
/// [`open_guide_second_half_807c3a90`] and [`open_guide_state_zero_latch_807c3a10`] on `this`, and dispatches the `+0x70`
/// layout's virtual slot `+0x18` with `0x8083_4540`.
///
/// # Safety
/// `this` must be a live object of this class; `+0xC0` must point to a readable
/// sub-object and `+0x70` must hold a valid vtable.
///
/// # Confidence
/// high - the guard, both stores and the `lwz`/`lwz`/`bctr` slot pair are
/// literal; `0x807C3A90` is called with the surviving `r3` (`this`) even though
/// its truncated export prints no arguments.
pub unsafe fn d_course_select_manager_execute_state_world_select(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if RecDCourseSelectManagerExecuteStateWorldSelectPtrAtThis0xC0::at(ptr_at(this + 0xC0)).unk_2b3() == 0 {
        manager.set_unk_53f(0);
        open_guide_second_half_807c3a90(this);
        open_guide_state_zero_latch_807c3a10(this);
        // observed: `lwz r12,0x70(r31)` is the vtable word stored at +0x70 and
        // the receiver at the `bctr` is `this+0x70` (same shape as `vmethod1`).
        vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4540));
    }
}

/// Dispatches `dCourseSelectManager_c::StateID_SaveEndWindowOnStage` (or the
/// save-error state) once the course load is no longer running.
///
/// # Original
/// - Ghidra: `FUN_807c2c00` at `0x807C2C00` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2c00_FUN_807c2c00.c`
///
/// # Arguments
/// * `this` - course-select object with the `+0x70` pane vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `0x800E0450(*(0x8042A040))` reports `0`: pushes the pane virtual
/// slot `+0x18` with `0x808347C0`
/// (`StateID_SaveEndWindowOnStage`) when `*(*(0x80429FB8) + 0x78) == 0`,
/// otherwise with `0x80834A40` (`StateID_SaveError`).
///
/// # Safety
/// `this` and its `+0x70` pane must be live, and the `0x8042A040` /
/// `0x80429FB8` `main.dol` globals must be initialised.
///
/// # Confidence
/// high - the loader query, the `+0x78` word test, both descriptor addresses
/// and the two `lwz 0x70`/`lwz 0x18`/`bcctr` dispatches are literal.
pub unsafe fn d_course_select_manager_execute_state_now_save(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if abi_call1!(D_SAVE_MNG_IS_NAND_BUSY, platform::read_u32(0x8042_A040)) == 0 {
        let pending = platform::read_i32(platform::read_u32(0x8042_9FB8) as usize + 0x78);
        let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
        if pending == 0 {
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_47C0u32)
            );
        } else {
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_4A40u32)
            );
        }
    }
}

/// Clears the game's `+0x1D8` bit `0x20`, resets the input system and dispatches
/// `dCourseSelectManager_c::StateID_SaveEndAnimeWait`.
///
/// # Original
/// - Ghidra: `FUN_807c2cc0` at `0x807C2CC0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c2cc0_FUN_807c2cc0.c`
///
/// # Arguments
/// * `this` - course-select object with the `+0x530` controller and the `+0x70`
///   pane vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `*(*(this + 0x530) + 0x297) == 0`: calls `0x80109340` and clears
/// `+0x1D8` bit `0x20` on the game object, calls `0x80107F10` and passes the
/// result with `0` to `0x80108160`, asks allocator `*(0x8042A468)` slot `+0x20`
/// for `0x900` bytes, and on a non-null result pushes pane virtual slot `+0x18`
/// with `0x80834800` (`StateID_SaveEndAnimeWait`).
///
/// # Safety
/// `this`, its `+0x530` controller and the `0x8042A468` allocator must be live.
///
/// # Confidence
/// high - the byte guard, the masked `+0x1D8` store, the two system calls, the
/// `0x900` allocation request and the descriptor dispatch are literal. The
/// `0x80109340` getter takes no argument; its call site still holds `this` in
/// `r3`, and neighbouring bodies likewise pass `0`.
pub unsafe fn d_course_select_manager_execute_state_save_end_window_on_stage(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if CourseSelectManagerUnk530::at(manager.unk_530() as usize).unk_297() == 0 {
        let game = abi_call1!(MANAGE_GET_INSTANCE, 0) as usize;
        let game_obj = RetManageGetInstance::at(game);
        game_obj.set_unk_1d8(game_obj.unk_1d8() & 0xFFFF_FFDF);
        let system = abi_call1!(MANAGE_GET_INSTANCE_80107F10, 0) as usize;
        abi_call2!(MANAGE_ACTIVE_SAVE_WINDOW, system, 0);
        let allocator = platform::read_u32(0x8042_A468) as usize;
        if vmethod1(allocator, 0x20, 0x900) != 0 {
            let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_4800u32)
            );
        }
    }
}

/// Dispatches `dCourseSelectManager_c::StateID_InterruptSaveEndWindowOnStage`
/// (or the save-error state) once the course load is no longer running.
///
/// # Original
/// - Ghidra: `FUN_807c3020` at `0x807C3020` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3020_FUN_807c3020.c`
///
/// # Arguments
/// * `this` - course-select object with the `+0x70` pane vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `0x800E0450(*(0x8042A040)) == 0`: pushes pane virtual slot `+0x18`
/// with `0x80834940` (`StateID_InterruptSaveEndWindowOnStage`) when
/// `*(*(0x80429FB8) + 0x78) == 0`, otherwise with `0x80834A40`
/// (`StateID_SaveError`).
///
/// # Safety
/// `this` and its `+0x70` pane must be live, and the `0x8042A040` /
/// `0x80429FB8` `main.dol` globals must be initialised.
///
/// # Confidence
/// high - the body is the `0x807C2C00` skeleton with the `0x80834940`
/// interrupt-state descriptor; every load, compare and dispatch matches the raw
/// words.
pub unsafe fn d_course_select_manager_execute_state_interrupt_now_save(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if abi_call1!(D_SAVE_MNG_IS_NAND_BUSY, platform::read_u32(0x8042_A040)) == 0 {
        let pending = platform::read_i32(platform::read_u32(0x8042_9FB8) as usize + 0x78);
        let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
        if pending == 0 {
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_4940u32)
            );
        } else {
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_4A40u32)
            );
        }
    }
}

/// Clears the game's `+0x1D8` bit `0x20`, resets the input system and dispatches
/// `dCourseSelectManager_c::StateID_InterruptSaveEndAnimeWait`.
///
/// # Original
/// - Ghidra: `FUN_807c30e0` at `0x807C30E0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c30e0_FUN_807c30e0.c`
///
/// # Arguments
/// * `this` - course-select object with the `+0x530` controller and the `+0x70`
///   pane vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `*(*(this + 0x530) + 0x297) == 0`: clears `+0x1D8` bit `0x20` on
/// the game object, resets the input system through `0x80107F10`/`0x80108160`,
/// requests `0x900` bytes from allocator `*(0x8042A468)` slot `+0x20`, and on a
/// non-null result pushes pane virtual slot `+0x18` with `0x80834980`
/// (`StateID_InterruptSaveEndAnimeWait`).
///
/// # Safety
/// `this`, its `+0x530` controller and the `0x8042A468` allocator must be live.
///
/// # Confidence
/// high - the body is the `0x807C2CC0` skeleton with the `0x80834980`
/// interrupt-state descriptor; all offsets and literals match the raw words.
pub unsafe fn d_course_select_manager_execute_state_interrupt_save_end_window_on_stage(this: usize) {
    let manager = DCourseSelectManager::at(this);
    if CourseSelectManagerUnk530::at(manager.unk_530() as usize).unk_297() == 0 {
        let game = abi_call1!(MANAGE_GET_INSTANCE, 0) as usize;
        let game_obj = RetManageGetInstance::at(game);
        game_obj.set_unk_1d8(game_obj.unk_1d8() & 0xFFFF_FFDF);
        let system = abi_call1!(MANAGE_GET_INSTANCE_80107F10, 0) as usize;
        abi_call2!(MANAGE_ACTIVE_SAVE_WINDOW, system, 0);
        let allocator = platform::read_u32(0x8042_A468) as usize;
        if vmethod1(allocator, 0x20, 0x900) != 0 {
            let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_4980u32)
            );
        }
    }
}

/// Closes the ride when the world object is idle, or raises the pane event.
///
/// When the world object's `+0x680` byte is clear and its `+0x67E` byte is also
/// clear, the body releases controller slots `0..4` through `0x800B4710`, writes
/// `4` to `+0x558`, runs [`close_windows_and_enter_key_wait_807c1fe0`] and writes `-10` to `+0x4D4`. When
/// `+0x680` is set instead, it tests bit `0x10` of the `+0x1C` word of the
/// current pad record (index `0x8042A464` into the pointer table at
/// `0x80429F50`) and, if set, dispatches pane virtual slot `+0x18` with
/// `0x80834A00`.
///
/// # Original
/// - Ghidra: `FUN_807c28a0` at `0x807C_28A0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c28a0_FUN_807c28a0.c`
///
/// # Arguments
/// * `this` - the world-map ride object; world object `+0xB0`, timer `+0x4D4`,
///   mode `+0x558`, pane vtable `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `0x800B4710` calls, the `+0x558`/`+0x4D4` stores with the
/// [`close_windows_and_enter_key_wait_807c1fe0`] reset, or one pane virtual call.
///
/// # Safety
/// `this` and its `+0xB0` member must be live, the pad table must be usable and
/// the `+0x70` pane vtable valid.
///
/// # Confidence
/// high - the nested byte gates, the four-iteration `cmpi 4` loop, the
/// `and 0x10` (`rlwinm 0,27,27` with `Rc`) test, and the `lwzu r12,0x70(r3)` /
/// `lwz 0x18` / `bcctr` dispatch are literal. `0x80429F50` is a pointer global
/// (`lwz` then `add index*4` then `lwz +4`), so the record is read through it
/// rather than from the global address directly.
pub unsafe fn d_course_select_manager_execute_state_character_change_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let world = manager.unk_b0() as usize;
    let world_obj = CourseSelectManagerUnkb0::at(world);

    if world_obj.unk_680() == 0 {
        if world_obj.unk_67e() == 0 {
            for slot in 0..4u32 {
                abi_call1!(D_GAME_COM_PLAYER_ENTER_CHECK, slot);
            }
            manager.set_unk_558(4);
            crate::platform::in_frame(crate::platform::rel(0x807C_1FE0u32), || close_windows_and_enter_key_wait_807c1fe0(this));
            manager.guide().set_unk_40c(-10);
        }
    } else {
        let table = platform::read_u32(0x8042_9F50) as usize;
        let index = platform::read_u32(0x8042_A464) as usize;
        let pad = WmWordCell::at(table + Obj80429F50::OFFSET_UNK_4 + index * 4).value() as usize;
        if RecDCourseSelectManagerExecuteStateCharacterChangeWaitPad::at(pad).unk_1c() & 0x10 != 0 {
            let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
            abi_call2!(
                manager_70.unk_18() as usize,
                this + 0x70,
                crate::platform::rel(0x8083_4A00u32)
            );
        }
    }
}

/// Requests `0x900` bytes and dispatches a course-select state descriptor.
///
/// This is the bare `dCourseSelectManager_c` enter skeleton: the global object
/// at `0x8042A468` is asked for `0x900` bytes through virtual slot `+0x20`
/// (the same request spelled out in [`d_course_select_manager_execute_state_save_end_window_on_stage`] and [`d_course_select_manager_execute_state_interrupt_save_end_window_on_stage`]), and
/// only when the answer is non-null does the pane vtable at `this + 0x70` get
/// slot `+0x18` with the descriptor `0x80834CC0`.
///
/// # Original
/// - Ghidra: `FUN_807c38a0` at `0x807C_38A0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c38a0_FUN_807c38a0.c`
///
/// # Arguments
/// * `this` - course-select object; the pane vtable pointer lives at `+0x70`
///   and the receiver `this + 0x70` is what the slot is called on.
///
/// # Returns
/// Nothing; the allocated pointer is tested and then dropped.
///
/// # Side effects
/// One allocator virtual call and, on success, one pane virtual call. The
/// descriptor `0x80834CC0` is registered in this file as
/// `dCourseSelectManager_c::StateID_YesNoWindowExitAnimeEndWait`
/// (`// observed:` the `0x8083_4CC0` row of the state-registration table built
/// by [`register_state_descriptors_807c3d70`]).
///
/// # Safety
/// `this` must be live and `*(0x8042A468)` must be an initialised allocator.
///
/// # Confidence
/// high - the two dispatches, the `0x900` size and both slot offsets are the
/// literal raw words; the discarded result is exactly what `cmpi`/`beq` test.
pub unsafe fn d_course_select_manager_execute_state_yes_no_window_disp_end_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let allocator = platform::read_u32(0x8042_A468) as usize;
    if vmethod1(allocator, 0x20, 0x900) != 0 {
        let vtable = manager.unk_70() as usize;
    let manager_70 = CourseSelectManagerUnk70::at(vtable);
        abi_call2!(
            manager_70.unk_18() as usize,
            this + 0x70,
            crate::platform::rel(0x8083_4CC0u32)
        );
    }
}

/// Polls the pad for the cancel and confirm edges of the ride.
///
/// Returns immediately when the ride's `+0x297` byte is set. Otherwise it reads
/// the current pad word `[table[index] + 0x1C]` (`index` at `0x8042A464`, table
/// at `0x80429F50`, record at `+4`): bit `8` forces `+0x284 = 1`, bit `4`
/// forces `+0x284 = 0`, and with neither bit set it allocates `0x900` bytes
/// through the scene allocator at `0x8042A468` (vtable slot `0x20`). Success
/// marks `+0x296` and, unless `+0x284` is already `1`, `+0x298`; failure falls
/// back to the pause helper `0x800B53A0(0)` and, when that reports a pause,
/// marks `+0x299` and `+0x284 = 1`. Both paths dispatch pane slot `+0x18` with
/// `0x80834B00`.
///
/// # Original
/// - Ghidra: `FUN_807c3540` at `0x807C_3540` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c3540_FUN_807c3540.c`
/// - Raw words: `rlwinm 0,28,28` / `rlwinm 0,29,29` are the `8`/`4` bit tests;
///   `li r4,0x900` is the allocation size; `li r0,1`/`li r0,0` are the two
///   `+0x284` writes; `lwz r12,0x0(r3)` + `lwz r12,0x20(r12)` and
///   `lwz r12,0x70(r31)` + `lwz r12,0x18(r12)` are the two indirect calls.
///
/// # Arguments
/// * `this` - ride object; state object `+0x530` (bytes `+0x296..+0x299`, word
///   `+0x284`) and pane vtable `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two flag stores on the state object, one `0x900`-byte allocation, one
/// `0x800B53A0` pause poll and one pane virtual call.
///
/// # Safety
/// `this + 0x530`, the pad table, the allocator at `0x8042A468` and the pane
/// vtable must be live.
///
/// # Confidence
/// high - the early byte gate, both bit tests, the allocation slot/size, the
/// nested flag conditions and both dispatch sites are literal; the pad lookup
/// matches [`d_course_select_manager_execute_state_character_change_wait`]'s `0x80429F50`/`0x8042A464` idiom.
pub unsafe fn d_course_select_manager_execute_state_title_confirmation_button_select(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let state = manager.unk_530() as usize;
    let manager_530 = CourseSelectManagerUnk530::at(state);
    if manager_530.unk_297() != 0 {
        return;
    }

    let table = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let pad = WmWordCell::at(table + Obj80429F50::OFFSET_UNK_4 + index * 4).value() as usize;
    let buttons = RecDCourseSelectManagerExecuteStateTitleConfirmationButtonSelectPad::at(pad).unk_1c();

    if buttons & 8 != 0 {
        manager_530.set_unk_284(1);
        return;
    }
    if buttons & 4 != 0 {
        manager_530.set_unk_284(0);
        return;
    }

    // observed: scene allocator object, vtable slot +0x20, size 0x900.
    let allocated = vmethod1(ptr_at(0x8042_A468), 0x20, 0x900);

    if allocated != 0 {
        manager_530.set_unk_296(1);
        if manager_530.unk_284() != 1 {
            manager_530.set_unk_298(1);
        }
        // observed: pane vtable word at +0x70, slot +0x18, argument 0x80834B00.
        let pane_vtable = manager.unk_70() as usize;
        let pane_vtable_obj = CourseSelectManagerUnk70::at(pane_vtable);
        abi_call2!(
            pane_vtable_obj.unk_18() as usize,
            this + 0x70,
            crate::platform::rel(0x8083_4B00u32)
        );
    } else if abi_call1!(D_GAME_COM_CHK_CANCEL_BUTTON, 0) != 0 {
        manager_530.set_unk_299(1);
        manager_530.set_unk_284(1);
        let pane_vtable = manager.unk_70() as usize;
        let pane_vtable_obj2 = CourseSelectManagerUnk70::at(pane_vtable);
        abi_call2!(
            pane_vtable_obj2.unk_18() as usize,
            this + 0x70,
            crate::platform::rel(0x8083_4B00u32)
        );
    }
}

/// Opens the manager's `+0x53C` selection phase exactly once.
///
/// # Original
/// - Ghidra: `FUN_807c1c80` at `0x807C1C80` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1c80_FUN_807c1c80.c`
/// - Raw words: `lbz r0,0x53C(r3)` guard; `addi r3,r3,200` + `bl 0x80010290`
///   is the `+0xC8` helper query built by `0x8000FC30` in [`d_course_select_manager_ctor`];
///   seventeen `stb`/`stw` zero stores from `0x53D` to `0x54D` around the
///   `+0x558` word; `lwz r4,0xFFFF9F7C(r4)` then `stw r0,0xAEC/0xAF0(r4)`.
///
/// # Arguments
/// * `this` - `dCourseSelectManager_c`.
///
/// # Returns
/// `1` when the phase was already open or has just opened, `0` when the
/// `+0xC8` helper answered `0`.
///
/// # Side effects
/// Writes `+0x53C..+0x54D`, `+0x550`, `+0x554`, `+0x558` and the two words
/// `+0xAEC`/`+0xAF0` of the object at `0x80429F7C`.
///
/// # Safety
/// `this` must be a constructed manager with a live `+0xC8` helper.
///
/// # Confidence
/// high - the guard, the query call, all seventeen zero stores and both
/// `0x80429F7C` stores are literal; the compiler interleaved the `+0x558`
/// word between `+0x540` and `+0x541`, which does not change the result.
pub unsafe fn open_selection_phase_807c1c80(this: usize) -> u32 {
    let manager = DCourseSelectManager::at(this);
    if manager.unk_53c() != 0 {
        return 1;
    }
    if abi_call1!(0x8001_0290, manager.guide().addr()) == 0 {
        return 0;
    }

    manager.set_unk_53c(1);
    manager.set_unk_550(0);
    manager.set_unk_554(0);
    manager.set_unk_558(0);
    for offset in 0x53D..=0x54D {
        WmByteCell::at(this + FBase::OFFSET_ID + offset).set_value(0);
    }

    let course = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(course);
    info.set_unk_aec(0);
    info.set_unk_af0(0);
    1
}

/// Hands the four resynced player values to the slot tables and reopens the
/// manager's interface state.
///
/// # Original
/// - Ghidra: `FUN_807c21b0` at `0x807C21B0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c21b0_FUN_807c21b0.c`
/// - Raw words: `lwz r6,0x52C(r3)` then `lbz r0,0x2D7(r6)` guard; `addi r3,r6,0x70`
///   + `bl 0x800C93D0` with `r4=r5=0`; the `lwz r3,0(r29)` / `bl 0x80060110` /
///   `lwzx r4,0x80354E60` / `stwx r3,0x80354E90` ring over
///   `0x807D0B88 = [0,1,3,2]`; `lwz r12,0x70` + `lwz r12,0x18` + `bcctr` is the
///   `+0x70` layout's `+0x18` slot.
///
/// # Arguments
/// * `this` - `dCourseSelectManager_c`; the sub-object at `+0x52C` holds the
///   `+0x2D5..+0x2E0` bytes and four `+0x2B8 + i*4` values.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears three sub-object bytes, resets its `+0x70` interface, copies the four
/// `+0x2B8` words through the `0x80354E60`/`0x80354E90` `main.dol` tables,
/// dispatches `vmethod1(this+0x70, 0x18, 0x80834540)` and sets `+0x516`.
///
/// # Safety
/// `this` must be the live manager with a constructed `+0x52C` player list and
/// a valid `+0x70` vtable.
///
/// # Confidence
/// high - the guard, the four-entry order table, both slot tables and the
/// vtable slot pair are literal (`vmethod1` shape matches [`d_course_select_manager_execute_state_world_select`]).
pub unsafe fn d_course_select_manager_execute_state_continue_end_wait(this: usize) {
    let manager = DCourseSelectManager::at(this);
    let player = manager.unk_52c() as usize;
    let player_obj = CourseSelectManagerUnk52c::at(player);
    if player_obj.unk_2d7() == 0 {
        return;
    }

    player_obj.set_unk_2d5(0);
    player_obj.set_unk_2d6(0);
    player_obj.set_unk_2e0(0);
    abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, player + 0x70, 0, 0);

    for slot in 0..4usize {
        let handle = platform::read_u32(crate::platform::rel(TBL_807D0B88) + slot * 4);
        let index = abi_call1!(DA_PY_MNG_GET_PLAYER_INDEX, handle) as usize;
        let target = GlobTbl80354e60::at(TBL_80354E60).unk_0(index) as usize;
        let source = manager.unk_52c() as usize + slot * 4;
        platform::write_u32(
            0x8035_4E90 + target * 4,
            RecDCourseSelectManagerExecuteStateContinueEndWaitSource::at(source).unk_2b8(),
        );
    }

    vmethod1(this + 0x70, 0x18, crate::platform::rel(0x8083_4540));
    manager.guide().set_unk_44e(1);
}


/// Registers the thirty-five `dCourseSelectManager_c` state descriptors.
///
/// This is the course-select/menu state machine: the fade and continue checks,
/// key/menu selection, stock-item and collection-coin waits, character change,
/// the normal and interrupt save flows, world select, easy pairing, save error,
/// the title confirmation, the message windows, the yes/no window and the
/// letter window. Before the first descriptor the routine copies four
/// configuration words (`0x8042CF6C`, `0x807D0B9C`, `0x807D0BA0`,
/// `0x807D0BA4`) and pushes a descriptor-less registry node with callback
/// `0x807C57D0`; it then copies `0x8042CF84` to `0x8083446C`.
///
/// All thirty-five states use the shared state vtable `0x80822710`, a distinct
/// nine-word parameter block per state starting at `0x80821AE8`, and the destructor
/// [`destroy_state_object_807c57f0`]. The first registry node is `descriptor - 0x0C`; the other
/// thirty-four are `descriptor - 0x10`.
///
/// # Original
/// `FUN_807C3D70`, `0x807C3D70`, 6,744 bytes,
/// `work/ghidra/rel-d_basesNP/export/807c3d70_FUN_807c3d70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80821964`, `0x80821970..0x80821978`, `0x8083446C`, builds 35
/// 0x30-byte descriptors from `0x80834480` through `0x80834D00` (stride 0x40),
/// and pushes each registry node with [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block, vtable and callback are
/// explicit.
pub unsafe fn register_state_descriptors_807c3d70() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    platform::write_u32(crate::platform::rel(0x8082_1964), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8082_1970), platform::read_u32(crate::platform::rel(0x807D_0B9C)));
    platform::write_u32(crate::platform::rel(0x8082_1974), platform::read_u32(crate::platform::rel(0x807D_0BA0)));
    platform::write_u32(crate::platform::rel(0x8082_1978), platform::read_u32(crate::platform::rel(0x807D_0BA4)));
    // unknown: 0x807C57D0 is the callback of the descriptor-less node.
    push_registry_node_80600160(0, crate::platform::rel(0x807C_57D0), crate::platform::rel(0x8083_4460));
    platform::write_u32(crate::platform::rel(0x8083_446C), platform::read_u32(0x8042_CF84));

    register_state_desc(
        crate::platform::rel(0x8083_4480),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_FADEENDWAIT), // dCourseSelectManager_c::StateID_FadeEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1AE8),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4474),
    );
    register_state_desc(
        crate::platform::rel(0x8083_44C0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_CONTINUECHECK), // dCourseSelectManager_c::StateID_ContinueCheck
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1B0C),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_44B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4500),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_CONTINUEENDWAIT), // dCourseSelectManager_c::StateID_ContinueEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1B30),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_44F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4540),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_KEYWAIT), // dCourseSelectManager_c::StateID_KeyWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1B54),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4530),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4580),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_MENUSELECT), // dCourseSelectManager_c::StateID_MenuSelect
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1B78),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4570),
    );
    register_state_desc(
        crate::platform::rel(0x8083_45C0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_PUSHANIMEENDWAIT), // dCourseSelectManager_c::StateID_PushAnimeEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1B9C),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_45B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4600),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_STOCKITEMSELECTWAIT), // dCourseSelectManager_c::StateID_StockItemSelectWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1BC0),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_45F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4640),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_COLLECTIONCOINWAIT), // dCourseSelectManager_c::StateID_CollectionCoinWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1BE4),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4630),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4680),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_CHARACTERCHANGEWAIT), // dCourseSelectManager_c::StateID_CharacterChangeWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1C08),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4670),
    );
    register_state_desc(
        crate::platform::rel(0x8083_46C0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_SAVEWINDOWOPEN), // dCourseSelectManager_c::StateID_SaveWindowOpen
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1C2C),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_46B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4700),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_SAVEBUTTONSELECT), // dCourseSelectManager_c::StateID_SaveButtonSelect
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1C50),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_46F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4740),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_SAVEWINDOWCLOSE), // dCourseSelectManager_c::StateID_SaveWindowClose
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1C74),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4730),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4780),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_NOWSAVE), // dCourseSelectManager_c::StateID_NowSave
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1C98),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4770),
    );
    register_state_desc(
        crate::platform::rel(0x8083_47C0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_SAVEENDWINDOWONSTAGE), // dCourseSelectManager_c::StateID_SaveEndWindowOnStage
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1CBC),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_47B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4800),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_SAVEENDANIMEWAIT), // dCourseSelectManager_c::StateID_SaveEndAnimeWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1CE0),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_47F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4840),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEWINDOWOPEN), // dCourseSelectManager_c::StateID_InterruptSaveWindowOpen
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1D04),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4830),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4880),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEBUTTONSELECT), // dCourseSelectManager_c::StateID_InterruptSaveButtonSelect
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1D28),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4870),
    );
    register_state_desc(
        crate::platform::rel(0x8083_48C0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEWINDOWCLOSE), // dCourseSelectManager_c::StateID_InterruptSaveWindowClose
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1D4C),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_48B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4900),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTNOWSAVE), // dCourseSelectManager_c::StateID_InterruptNowSave
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1D70),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_48F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4940),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEENDWINDOWONSTAGE), // dCourseSelectManager_c::StateID_InterruptSaveEndWindowOnStage
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1D94),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4930),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4980),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_INTERRUPTSAVEENDANIMEWAIT), // dCourseSelectManager_c::StateID_InterruptSaveEndAnimeWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1DB8),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4970),
    );
    register_state_desc(
        crate::platform::rel(0x8083_49C0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_WORLDSELECT), // dCourseSelectManager_c::StateID_WorldSelect
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1DDC),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_49B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4A00),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_EASYPAIRINGWAIT), // dCourseSelectManager_c::StateID_EasyPairingWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1E00),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_49F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4A40),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_SAVEERROR), // dCourseSelectManager_c::StateID_SaveError
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1E24),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4A30),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4A80),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_TITLECONFIRMATIONWINDOWOPEN), // dCourseSelectManager_c::StateID_TitleConfirmationWindowOpen
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1E48),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4A70),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4AC0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_TITLECONFIRMATIONBUTTONSELECT), // dCourseSelectManager_c::StateID_TitleConfirmationButtonSelect
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1E6C),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4AB0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4B00),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_TITLECONFIRMATIONHITANIMEENDWAIT), // dCourseSelectManager_c::StateID_TitleConfirmationHitAnimeEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1E90),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4AF0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4B40),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_TITLESCENECHANGEWAIT), // dCourseSelectManager_c::StateID_TitleSceneChangeWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1EB4),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4B30),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4B80),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_MSGOPENANIMEENDWAIT), // dCourseSelectManager_c::StateID_MsgOpenAnimeEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1ED8),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4B70),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4BC0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_MSGDISPENDWAIT), // dCourseSelectManager_c::StateID_MsgDispEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1EFC),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4BB0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4C00),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_MSGEXITANIMEENDWAIT), // dCourseSelectManager_c::StateID_MsgExitAnimeEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1F20),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4BF0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4C40),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_YESNOWINDOWOPENANIMEENDWAIT), // dCourseSelectManager_c::StateID_YesNoWindowOpenAnimeEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1F44),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4C30),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4C80),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_YESNOWINDOWDISPENDWAIT), // dCourseSelectManager_c::StateID_YesNoWindowDispEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1F68),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4C70),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4CC0),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_YESNOWINDOWEXITANIMEENDWAIT), // dCourseSelectManager_c::StateID_YesNoWindowExitAnimeEndWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1F8C),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4CB0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4D00),
        crate::platform::rel(STR_DCOURSESELECTMANAGER_C_STATEID_LETTERWINDOWWAIT), // dCourseSelectManager_c::StateID_LetterWindowWait
        crate::platform::rel(0x8082_2710),
        crate::platform::rel(0x8082_1FB0),
        crate::platform::rel(0x807C_57F0),
        crate::platform::rel(0x8083_4CF0),
    );
}

/// Destroys one registered `dCourseSelectManager_c` state object.
///
/// If the object pointer is non-null, the routine releases it through
/// `0x8015F800`; when the teardown argument is positive it also frees the
/// storage through `0x802B9280`. The object pointer is returned.
///
/// # Original
/// `FUN_807C57F0`, `0x807C57F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807c57f0_FUN_807c57f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - registered state object, or zero.
/// * `teardown` - positive when the backing storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and, when `teardown > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a valid state object or zero.
///
/// # Confidence
/// high - both calls, the null check and the sign test are explicit.
pub unsafe fn destroy_state_object_807c57f0(object: usize, teardown: i32) -> usize {
    if object != 0 {
        abi_call2!(S_STATE_ID_DT, object, 0);
        if teardown > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807c3d10` at `0x807C3D10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3d10_FUN_807c3d10.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807c3d10` at `0x807C3D10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3d10_FUN_807c3d10.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_807c3d10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807c3d40` at `0x807C3D40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3d40_FUN_807c3d40.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807c3d40` at `0x807C3D40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c3d40_FUN_807c3d40.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_807c3d40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
