//! `dMultiCourseSelect_c`: the course select screen of the multiplayer modes,
//! 52 functions.
//!
//! Start at [`d_multi_course_select_ctor`] (its first function). The fields are typed by the
//! [`DMultiCourseSelect`] view of guest memory
//! (`layouts/worldmap/dMultiCourseSelect_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecDMultiCourseSelectSetPlayerPosRow;
use crate::game::layouts::RecCopyRowPaneTransformsBase;
use crate::game::layouts::RecCopyRowPaneTransformsSource;
use crate::game::layouts::RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitRecDMultiCourseSelectFin;
use crate::game::layouts::RecDMultiCourseSelectInitializeStateDispWaitSource;
use crate::game::layouts::RecDMultiCourseSelectSetContentCourseNoBase;
use crate::game::layouts::RecDMultiCourseSelectSetPlayerPosSource;
use crate::game::layouts::RecShiftRankingRecordsUpBase;
use crate::game::layouts::RecShiftRankingRecordsUpDst;
use crate::game::layouts::WmIntCell;
use crate::game::layouts::RecDMultiCourseSelectFinalizeStateDispWaitScreen;
use crate::game::layouts::Rec8062c650Screen;
use crate::game::layouts::FBase;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DInfo, DMultiCourseSelect, Obj80429F50, Obj80429F50Unk4, Obj8042A040, Rec8062b5c0Pane, Rec8062b5c0Screen, Rec8062c270Pane, Rec8062c270Target, Rec8062c4b0Context, RecDMultiCourseSelectExecuteStateDispWaitPane, RecDMultiCourseSelectExecuteStateExitAnimeEndWaitPane, RecDMultiCourseSelectExecuteStateKeyWaitPerPlayer, RecDMultiCourseSelectExecuteStateNextPageBeforeButtonReturnPane, RecDMultiCourseSelectExecuteStateSuccessionKeyWaitPerPlayer, RecDMultiCourseSelectExecuteStateSuccessionWorldSelectPerPlayer, RecDMultiCourseSelectExecuteStateWorldSelectBeforeButtonReturnPane, RecDMultiCourseSelectExecuteStateWorldSelectPerPlayer, RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitArrows, RecDMultiCourseSelectFinalizeStateCrossMarkToReturnArrowArrows, RecDMultiCourseSelectFinalizeStateNextPageScrollEntry, RecDMultiCourseSelectFinalizeStateNextPageScrollFirst, RecDMultiCourseSelectFinalizeStateNextPageScrollPane, RecDMultiCourseSelectFinalizeStateNextPageScrollSecond, RecDMultiCourseSelectFinalizeStateWorldSelectBeforeButtonReturnArrows, RecDMultiCourseSelectGetContentCourseNoRecord, RecDMultiCourseSelectInitializeStateArrowOnStageExitAnimeEndWaitPane, RecDMultiCourseSelectInitializeStateChangeAnimeEndWaitPane, RecDMultiCourseSelectInitializeStateCrossMarkToReturnArrowArrow, RecDMultiCourseSelectInitializeStateCrossMarkToReturnArrowArrows, RecDMultiCourseSelectInitializeStateDispWaitCell, RecDMultiCourseSelectInitializeStateDispWaitRecord, RecDMultiCourseSelectInitializeStateDispWaitSelected, RecDMultiCourseSelectInitializeStateNextPageBeforeButtonReturnPane, RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnArrow, RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnArrows, RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnPane, RecDMultiCourseSelectSetContentCourseNoEntry, RecDMultiCourseSelectSetFavoriteCourseRecord, RecDMultiCourseSelectSetFavoriteCourseSlot, RecDMultiCourseSelectSetPlayerPosPane, RecDMultiCourseSelectSetPlayerPosTarget};
use super::engine::*;

/// Data table at `0x807C_7A00`, indexed by `d_multi_course_select_set_player_pos`.
const TBL_807C7A00: usize = 0x807C_7A00;

/// Data table at `0x807C_7A18`, indexed by `get_tbl_8062ba30`.
const TBL_807C7A18: usize = 0x807C_7A18;

/// Data table at `0x807C_7AE0`, indexed by `d_multi_course_select_finalize_state_disp_wait`.
const TBL_807C7AE0: usize = 0x807C_7AE0;

/// Data table at `0x807C_7AF0`, indexed by `get_tbl_8062ed60`.
const TBL_807C7AF0: usize = 0x807C_7AF0;

/// Data table at `0x807C_7AFC`, indexed by `get_tbl_8062ed70`.
const TBL_807C7AFC: usize = 0x807C_7AFC;

/// Data table at `0x807C_7B58`, indexed by `d_multi_course_select_get_content_course_no`.
const TBL_807C7B58: usize = 0x807C_7B58;

/// Data table at `0x807C_7B59`, indexed by `d_multi_course_select_get_content_course_no`.
const TBL_807C7B59: usize = 0x807C_7B59;

/// Data table at `0x807C_7B6C`, indexed by `d_multi_course_select_get_content_course_no`.
const TBL_807C7B6C: usize = 0x807C_7B6C;

/// Data table at `0x807C_7B6D`, indexed by `d_multi_course_select_get_content_course_no`.
const TBL_807C7B6D: usize = 0x807C_7B6D;

/// `"Layout/MultiCourseSelectContents/MultiCourseSelectContents.arc"`
const STR_LAYOUT_MULTICOURSESELECTCONTENTS_MULTICOURSESELECTCONTENTS_ARC: usize = 0x807D_BDD8;
/// `"MultiCourseSelect/MultiCourseSelect.arc"`
const STR_MULTICOURSESELECT_MULTICOURSESELECT_ARC: usize = 0x807D_C508;
/// `"MultiCourseSelect_32.brlyt"`
const STR_MULTICOURSESELECT_32_BRLYT: usize = 0x807D_C530;
/// `"dMultiCourseSelect_c::StateID_DispWait"`
const STR_DMULTICOURSESELECT_C_STATEID_DISPWAIT: usize = 0x807D_C938;
/// `"dMultiCourseSelect_c::StateID_OpenAnimeEndWait"`
const STR_DMULTICOURSESELECT_C_STATEID_OPENANIMEENDWAIT: usize = 0x807D_C960;
/// `"dMultiCourseSelect_c::StateID_ClearWaKuAnimeEndWait"`
const STR_DMULTICOURSESELECT_C_STATEID_CLEARWAKUANIMEENDWAIT: usize = 0x807D_C990;
/// `"dMultiCourseSelect_c::StateID_ArrowOnStageExitAnimeEndWait"`
const STR_DMULTICOURSESELECT_C_STATEID_ARROWONSTAGEEXITANIMEENDWAIT: usize = 0x807D_C9C4;
/// `"dMultiCourseSelect_c::StateID_ChangeAnimeEndWait"`
const STR_DMULTICOURSESELECT_C_STATEID_CHANGEANIMEENDWAIT: usize = 0x807D_CA00;
/// `"dMultiCourseSelect_c::StateID_keyWait"`
const STR_DMULTICOURSESELECT_C_STATEID_KEYWAIT: usize = 0x807D_CA34;
/// `"dMultiCourseSelect_c::StateID_SuccessionKeyWait"`
const STR_DMULTICOURSESELECT_C_STATEID_SUCCESSIONKEYWAIT: usize = 0x807D_CA60;
/// `"dMultiCourseSelect_c::StateID_WorldSelectBeforeButtonReturn"`
const STR_DMULTICOURSESELECT_C_STATEID_WORLDSELECTBEFOREBUTTONRETURN: usize = 0x807D_CA90;
/// `"dMultiCourseSelect_c::StateID_WorldSelect"`
const STR_DMULTICOURSESELECT_C_STATEID_WORLDSELECT: usize = 0x807D_CACC;
/// `"dMultiCourseSelect_c::StateID_SuccessionWorldSelect"`
const STR_DMULTICOURSESELECT_C_STATEID_SUCCESSIONWORLDSELECT: usize = 0x807D_CAF8;
/// `"dMultiCourseSelect_c::StateID_CrossMarkToReturnArrow"`
const STR_DMULTICOURSESELECT_C_STATEID_CROSSMARKTORETURNARROW: usize = 0x807D_CB2C;
/// `"dMultiCourseSelect_c::StateID_WorldSelectArrowAnimeEndWait"`
const STR_DMULTICOURSESELECT_C_STATEID_WORLDSELECTARROWANIMEENDWAIT: usize = 0x807D_CB64;
/// `"dMultiCourseSelect_c::StateID_NextPageBeforeButtonReturn"`
const STR_DMULTICOURSESELECT_C_STATEID_NEXTPAGEBEFOREBUTTONRETURN: usize = 0x807D_CBA0;
/// `"dMultiCourseSelect_c::StateID_NextPageScroll"`
const STR_DMULTICOURSESELECT_C_STATEID_NEXTPAGESCROLL: usize = 0x807D_CBDC;
/// `"dMultiCourseSelect_c::StateID_HitAnimeEndWait"`
const STR_DMULTICOURSESELECT_C_STATEID_HITANIMEENDWAIT: usize = 0x807D_CC0C;
/// `"dMultiCourseSelect_c::StateID_ExitAnimeEndWait"`
const STR_DMULTICOURSESELECT_C_STATEID_EXITANIMEENDWAIT: usize = 0x807D_CC3C;
/// `"dMultiCourseSelect_c::StateID_NextSceneWait"`
const STR_DMULTICOURSESELECT_C_STATEID_NEXTSCENEWAIT: usize = 0x807D_CC6C;
/// `"dMultiCourseSelect_c::StateID_PauseWait"`
const STR_DMULTICOURSESELECT_C_STATEID_PAUSEWAIT: usize = 0x807D_CC98;
/// `dMultiCourseSelect_c`'s vtable.
const VTABLE: u32 = 0x807D_C550;


/// Constructs a `dModelPlayManager_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DC550` at `+0x60`, builds the NW4R layout at `+0x70`, and builds
/// a helper object at `+0x208` with `0x80006AA0`. The interface group at
/// `+0x32C..+0x340` uses context `0x80825F88` (the first
/// `dMultiCourseSelect_c` descriptor), then `+0x32C` is replaced by the
/// derived interface vtable `0x807DC5A0`. `+0x50C` and `+0x512` are
/// cleared, as are the words `+0x2DC..+0x328`.
///
/// # Original
/// `FUN_8062b2d0`, `0x8062B2D0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/8062b2d0_FUN_8062b2d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950`, `0x80006AA0` and `0x8015FC90`; writes `+0x60`, `+0x208`, `+0x2DC..+0x344`, `+0x50C` and `+0x512`.
///
/// # Safety
/// `actor` must point to at least 0x514 writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dModelPlayManager_c` table and vtable family.
pub unsafe fn d_multi_course_select_ctor(actor: usize) -> usize {
    let select = DMultiCourseSelect::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(D_BASE_CT, actor);
    platform::write_u32(actor + DMultiCourseSelect::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(LYT_BASE_CT, select.layout().addr());
    // unknown: 0x80006AA0 initialises a small helper/array object.
    abi_call1!(RES_ACC_MULT_LOADER_CT, actor + 0x208);
    select.set_unk_32c(crate::platform::rel(0x807D_C5D0));
    select.set_unk_330(crate::platform::rel(0x807D_1018));
    select.set_unk_334(crate::platform::rel(0x807D_C600));
    select.set_unk_338(crate::platform::rel(0x807D_C618));
    select.set_unk_33c(actor as u32);
    select.set_unk_340(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        S_STATE_METHOD_USR_FI_CT,
        actor + 0x344,
        actor + 0x330,
        actor + 0x334,
        crate::platform::rel(0x8082_5F88u32)
    );
    select.set_unk_50c(0);
    select.set_unk_32c(crate::platform::rel(0x807D_C5A0));
    select.set_unk_512(0);
    select.set_unk_2dc(0);
    select.set_unk_2e0(0);
    select.set_unk_2e4(0);
    select.set_unk_2e8(0);
    select.set_unk_2ec(0);
    select.set_unk_2f0(0);
    select.set_unk_2f4(0);
    select.set_unk_2f8(0);
    select.set_unk_2fc(0);
    select.set_unk_300(0);
    select.set_unk_304(0);
    select.set_unk_308(0);
    select.set_unk_30c(0);
    select.set_unk_310(0);
    select.set_unk_314(0);
    select.set_unk_318(0);
    select.set_unk_31c(0);
    select.set_unk_320(0);
    select.set_unk_324(0);
    select.set_unk_328(0);
    actor
}

/// Copies the eleven save-slot availability bytes into the screen and counts
/// them.
///
/// # Original
/// - Ghidra: `FUN_8062c5f0` at `0x8062c5f0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c5f0_FUN_8062c5f0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; the per-course flag bytes are
///   `+0x515..+0x51F`, the counter is `+0x504`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes the counter, then for each of the eleven slots reads the save byte
/// at `save + 0xAE0 + i` (`save` is the object at `0x80429F7C`), stores `1` in
/// `screen + 0x515 + i` when it is set and `0` otherwise, and increments
/// `+0x504` for each set byte.
///
/// # Safety
/// `screen` and the save object must be live.
///
/// # Confidence
/// high - the loop bound, the two stores and the counter are literal.
pub unsafe fn copy_course_slot_availability_8062c5f0(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let save = platform::read_u32(0x8042_9F7C) as usize;
    select.set_unk_504(0);
    for i in 0..11 {
        if WmByteCell::at(save + DInfo::OFFSET_UNK_AE0 + i).value() == 0 {
            WmByteCell::at(screen + DMultiCourseSelect::OFFSET_UNK_515 + i).set_value(0);
        } else {
            WmByteCell::at(screen + DMultiCourseSelect::OFFSET_UNK_515 + i).set_value(1);
            select.set_unk_504(select.unk_504() + 1);
        }
    }
}

/// Reports whether any course slot at or after an index is available.
///
/// # Original
/// - Ghidra: `FUN_8062c650` at `0x8062c650` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c650_FUN_8062c650.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object.
/// * `start` - first slot to test; values `>= 11` return "none".
///
/// # Returns
/// `1` when any `screen + 0x515 + i` byte is non-zero for `i >= start`, else
/// `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the descending counter and the early return are literal.
pub unsafe fn check_course_slot_available_from_8062c650(screen: usize, start: i32) -> u32 {
    let mut index = start;
    let mut left = 11 - start;
    if start < 11 {
        loop {
            if WmByteCell::at(screen + Rec8062c650Screen::OFFSET_UNK_515 + index as usize).value() != 0 {
                return 1;
            }
            index += 1;
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
    0
}

/// Moves the ten ranking records up by one slot to open a gap at `index`.
///
/// # Original
/// - Ghidra: `FUN_8062c690` at `0x8062c690` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c690_FUN_8062c690.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; the ten records start at
///   `+0x440` and are `0x10` bytes apart (`+0x00` word, `+0x04` word, `+0x08`
///   halfword, `+0x0C` word).
/// * `index` - lowest record to move; `> 8` returns immediately.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies records `index..8` to `index+1..9` from the highest address down, so
/// the caller can overwrite record `index`.
///
/// # Safety
/// `screen` must be live and `index` in `0..=8`.
///
/// # Confidence
/// medium - the copy order and the `9 - index` count are literal, but the
/// exported body is a four-record block unroll and the record layout is
/// inferred from `0x8062C770`/`0x8062D8F0`.
pub unsafe fn shift_ranking_records_up_8062c690(screen: usize, index: i32) {
    let mut base = screen + 0x80;
    let mut left = 9 - index;
    if index > 8 {
        return;
    }
    let mut blocks = left >> 2;
    while blocks != 0 {
        // observed: the export unrolls four record copies per block, highest
        // address first.
        for j in 0..4usize {
            let dst = base + 0x450 - j * 0x10;
            let src = base + 0x440 - j * 0x10;
            platform::write_u32(dst, platform::read_u32(src));
            RecShiftRankingRecordsUpDst::at(dst).set_unk_4(crate::game::layouts::RecShiftRankingRecordsUpDst::at(src).unk_4());
            RecShiftRankingRecordsUpDst::at(dst).set_unk_8(crate::game::layouts::RecShiftRankingRecordsUpDst::at(src).unk_8());
            RecShiftRankingRecordsUpDst::at(dst).set_unk_c(crate::game::layouts::RecShiftRankingRecordsUpDst::at(src).unk_c());
        }
        base -= 0x40;
        blocks -= 1;
    }
    left &= 3;
    while left != 0 {
        RecShiftRankingRecordsUpBase::at(base).set_unk_450(RecShiftRankingRecordsUpBase::at(base).unk_440());
        RecShiftRankingRecordsUpBase::at(base).set_unk_454(RecShiftRankingRecordsUpBase::at(base).unk_444());
        RecShiftRankingRecordsUpBase::at(base).set_unk_458(RecShiftRankingRecordsUpBase::at(base).unk_448());
        RecShiftRankingRecordsUpBase::at(base).set_unk_45c(RecShiftRankingRecordsUpBase::at(base).unk_44c());
        base -= 0x10;
        left -= 1;
    }
}

/// Switches the screen to pane variant `1` and restarts animation `0`.
///
/// # Original
/// - Ghidra: `FUN_8062d1c0` at `0x8062d1c0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d1c0_FUN_8062d1c0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; NW4R layout at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8062C4B0(screen, 1)` and then starts layout animation `0` through
/// `0x800C92F0`.
///
/// # Safety
/// `screen` must be a live screen object.
///
/// # Confidence
/// high - both calls and their arguments are literal; the pane helper's role
/// is `// unknown:`.
pub unsafe fn d_multi_course_select_initialize_state_open_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    // unknown: 0x8062C4B0 applies one screen variant to the pane set.
    abi_call2!(crate::platform::rel(0x8062_C4B0), screen, 1);
    // unknown: 0x800C92F0 starts an NW4R layout animation by index.
    abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0, 0);
}

/// Chooses the clear or arrow-exit state from the saved course progress.
///
/// # Original
/// - Ghidra: `FUN_8062d200` at `0x8062d200` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d200_FUN_8062d200.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; page `+0x500`, cursor `+0x4F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs only once the layout is idle. Clears `+0x4F8` to `-1` and `+0x50E`,
/// reads the saved word for slot `page * 10 + cursor` from the save object at
/// `0x80429F7C` (normal block `+0x774`, mirrored block `+0x404`), and
/// dispatches `StateID_ClearWaKuAnimeEndWait` (`0x80826008`) when that word is
/// `1` or `3`, otherwise `StateID_ArrowOnStageExitAnimeEndWait` (`0x80826048`).
///
/// # Safety
/// `screen`, its interface object at `+0x32C` and the save object must be
/// live.
///
/// # Confidence
/// medium - the two state descriptors and the value test are literal; the
/// meaning of the saved word and the `0x40` option bit is inferred.
pub unsafe fn d_multi_course_select_execute_state_open_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0) != 0 {
        return;
    }
    select.set_unk_4f8(-1);
    select.set_unk_50e(0);
    let slot = (select.unk_500() * 10
        + select.unk_4f4()) as usize;
    let save = platform::read_u32(0x8042_9F7C) as usize;
    // observed: option word 0x80429F80 bit 0x40 selects the second save block.
    let progress = if (platform::read_u32(0x8042_9F80) & 0x40) == 0 {
        WmWordCell::at(save + DInfo::OFFSET_UNK_774 + slot * 8).value()
    } else {
        WmWordCell::at(save + DInfo::OFFSET_UNK_404 + slot * 8).value()
    };
    if progress == 1 || progress == 3 {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6008)); // StateID_ClearWaKuAnimeEndWait
    } else {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6048)); // StateID_ArrowOnStageExitAnimeEndWait
    }
}

/// Drives the left and right page arrows from the page position and count.
///
/// # Original
/// - Ghidra: `FUN_8062d370` at `0x8062d370` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d370_FUN_8062d370.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; page `+0x500`, available count
///   `+0x504`, left/right latches `+0x513`/`+0x514`, mirrored flag `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shows the left arrow (clips `0x0F`/`0x17`, or `0x11`/`0x19` when mirrored)
/// while the page is not the first or the count is at least two, and hides it
/// otherwise; the right arrow uses `0x10`/`0x18`, `0x12`/`0x1A`, or
/// `0x04`/`0x06` and the `0x8062C650` forward scan. In mirrored mode the hidden
/// arrow also clears `pane + 0xB8`.
///
/// # Safety
/// `screen`, its layout and the arrow panes at `+0x370`/`+0x374` must be live.
///
/// # Confidence
/// medium - every clip index and latch is literal; the `0x8062C650` role is
/// inferred from its body ("any course from this index on").
pub unsafe fn d_multi_course_select_initialize_state_arrow_on_stage_exit_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let page = select.unk_500();
    let count = select.unk_504();
    let mirrored = select.unk_520() != 0;

    if page == 0 && count < 2 {
        if select.unk_513() != 0 {
            if !mirrored {
                abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0xF);
                abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x17, 0);
            } else {
                abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0x11);
                abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x19, 0);
            }
            select.set_unk_513(0);
        }
    } else if select.unk_513() == 0 {
        if !mirrored {
            abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 3, 0);
        } else {
            abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 5, 0);
            let pane = select.unk_370() as usize;
            RecDMultiCourseSelectInitializeStateArrowOnStageExitAnimeEndWaitPane::at(pane).set_unk_b8(0xFF);
        }
        select.set_unk_513(1);
    }

    let more = abi_call2!(crate::platform::rel(0x8062_C650), screen, (page + 1) as u32);
    if more == 0 && count < 2 {
        if select.unk_514() != 0 {
            if !mirrored {
                abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0x10);
                abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x18, 0);
            } else {
                abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0x12);
                abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x1A, 0);
            }
            select.set_unk_514(0);
        }
    } else if select.unk_514() == 0 {
        if !mirrored {
            abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 4, 0);
        } else {
            abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 6, 0);
            let pane = select.unk_374() as usize;
            RecDMultiCourseSelectInitializeStateArrowOnStageExitAnimeEndWaitPane::at(pane).set_unk_b8(0xFF);
        }
        select.set_unk_514(1);
    }
}

/// Waits for all eight page-change clips to go idle, then dispatches.
///
/// # Original
/// - Ghidra: `FUN_8062d540` at `0x8062d540` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d540_FUN_8062d540.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; mirrored flag at `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When clips `3`, `5`, `0x17`, `0x19`, `4`, `6`, `0x18` and `0x1A` all report
/// idle, switches to `StateID_ChangeAnimeEndWait` (`0x80826088`) or, when
/// mirrored, `StateID_SuccessionWorldSelect` (`0x808261C8`).
///
/// # Safety
/// `screen` and its interface object must be live.
///
/// # Confidence
/// high - the eight clip indices, the short-circuit order and both descriptors
/// are literal.
pub unsafe fn d_multi_course_select_execute_state_arrow_on_stage_exit_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let idle = abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 3) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 5) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x17) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x19) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 4) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 6) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x18) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x1A) == 0;
    if idle {
        if select.unk_520() == 0 {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6088)); // StateID_ChangeAnimeEndWait
        } else {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_61C8)); // StateID_SuccessionWorldSelect
        }
    }
}

/// Hides the previous cursor pane and shows the current one.
///
/// # Original
/// - Ghidra: `FUN_8062d7e0` at `0x8062d7e0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d7e0_FUN_8062d7e0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; previous index `+0x4F8`,
///   current index `+0x4F4`, pane array at `+0x2DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x4F8` is non-negative, writes mode `3` to the previous pane's
/// `+0x28C` and plays sound `0x78`; always writes mode `1` to the current
/// pane's `+0x28C`.
///
/// # Safety
/// Both pane pointers and the sound object at `0x8042A488` must be live.
///
/// # Confidence
/// high - the guard, both modes and the sound id are literal.
pub unsafe fn d_multi_course_select_initialize_state_change_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let previous = select.unk_4f8();
    if previous >= 0 {
        let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + previous as usize * 4).value() as usize;
        RecDMultiCourseSelectInitializeStateChangeAnimeEndWaitPane::at(pane).set_unk_28c(3);
        abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x78, 1);
    }
    let cursor = select.unk_4f4();
    let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + cursor as usize * 4).value() as usize;
    RecDMultiCourseSelectInitializeStateChangeAnimeEndWaitPane::at(pane).set_unk_28c(1);
}

/// Runs the world-select key handler: repeat, page change, hit or pause.
///
/// # Original
/// - Ghidra: `FUN_8062d8f0` at `0x8062d8f0` (544 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d8f0_FUN_8062d8f0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; cursor `+0x4F4`, previous
///   cursor `+0x4F8`, page `+0x500`, repeat delay `+0x4FC`, last pad sample
///   `+0x508`, record table `+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Samples pad buttons `& 0x0F` into `+0x508`. In the first five slots with
/// the right button held it asks `0x8062BCF0` for a page flip and, when one is
/// possible, dispatches `StateID_WorldSelectBeforeButtonReturn`. Otherwise it
/// asks `0x8062BE20` for a new cursor: a move updates the two cursor words and
/// dispatches `StateID_ChangeAnimeEndWait` (same page) or
/// `StateID_NextPageBeforeButtonReturn`; a non-move either plays `0x7B` (last
/// course of the last page), or plays `0x639` and dispatches
/// `StateID_HitAnimeEndWait`, or dispatches `StateID_PauseWait` when
/// `0x800B53A0`/the `0x10` button bit report pause.
///
/// # Safety
/// `screen`, the pad table at `0x80429F50`, the scene object at `0x8042A468`
/// and the sound object must be live.
///
/// # Confidence
/// medium - the stores, descriptors, sound ids and masks are literal; the
/// roles of `0x8062BCF0`, `0x8062BE20`, `0x800B53A0` and the scene query are
/// inferred from their call sites.
pub unsafe fn d_multi_course_select_execute_state_key_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let pad = platform::read_u32(0x8042_9F50) as usize;
    let pad_obj = Obj80429F50::at(pad);
    let page = select.unk_500();
    let pad0 = pad_obj.unk_4() as usize;
    let pad0_obj = Obj80429F50Unk4::at(pad0);
    select.set_unk_508((pad0_obj.unk_1c() & 0xF) as i32);

    let cursor = select.unk_4f4();
    let per_player = || {
        let player = platform::read_u32(0x8042_A464) as usize;
        WmWordCell::at(pad + Obj80429F50::OFFSET_UNK_4 + player * 4).value() as usize
    };
    if cursor >= 0
        && cursor < 5
        && (RecDMultiCourseSelectExecuteStateKeyWaitPerPlayer::at(per_player()).unk_1c() & 2) != 0
    {
        // inferred: 0x8062BCF0 reports whether the cursor may move by -1/+1.
        let back = abi_call2!(crate::platform::rel(0x8062_BCF0), screen, 0xFFFF_FFFF);
        let forward = if back == 0 {
            abi_call2!(crate::platform::rel(0x8062_BCF0), screen, 1)
        } else {
            back
        };
        if back != 0 || forward != 0 {
            select.set_unk_500(page);
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6148)); // StateID_WorldSelectBeforeButtonReturn
            return;
        }
        select.set_unk_500(page);
    }

    // inferred: 0x8062BE20 maps the cursor through the available slots and
    // returns the slot it actually lands on.
    let moved = abi_call3!(crate::platform::rel(0x8062_BE20), screen, cursor as u32, select.unk_508() as u32) as i32;
    if moved == cursor {
        let scene = platform::read_u32(0x8042_A468) as usize;
        let hit = vmethod1(scene, 0x20, 0x900);
        if hit == 0 {
            let paused = abi_call1!(D_GAME_COM_CHK_CANCEL_BUTTON, 0);
            if paused != 0
                || (RecDMultiCourseSelectExecuteStateKeyWaitPerPlayer::at(per_player()).unk_1c()
                    & 0x10)
                    != 0
            {
                vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_63C8));
                // StateID_PauseWait
            }
        } else if select.unk_500() == 10
            && WmIntCell::at(screen + DMultiCourseSelect::OFFSET_UNK_440 + cursor as usize * 0x10).value() == 10
        {
            abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x7B, 1);
        } else {
            abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x639, 1);
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6308)); // StateID_HitAnimeEndWait
        }
    } else {
        select.set_unk_4f8(cursor);
        select.set_unk_4f4(moved);
        if page == select.unk_500() {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6088)); // StateID_ChangeAnimeEndWait
        } else {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6288)); // StateID_NextPageBeforeButtonReturn
        }
    }
}

/// Repeats the last cursor move while the d-pad sample is unchanged.
///
/// # Original
/// - Ghidra: `FUN_8062db40` at `0x8062db40` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062db40_FUN_8062db40.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; last pad sample `+0x508`,
///   repeat delay `+0x4FC`, cursor `+0x4F4`, page `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the newly pressed buttons (`pad + 0x14` of player 0) equal the last
/// sample, a zero delay asks `0x8062BE20` for the next cursor and dispatches
/// `StateID_keyWait` or the page-change pair; a non-zero delay is decremented.
/// Any other input dispatches `StateID_keyWait`, and pause dispatches
/// `StateID_PauseWait`.
///
/// # Safety
/// `screen`, the pad table and the interface object must be live.
///
/// # Confidence
/// medium - all stores and descriptors are literal; the pad fields and
/// `0x8062BE20` are inferred.
pub unsafe fn d_multi_course_select_execute_state_succession_key_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let pad = platform::read_u32(0x8042_9F50) as usize;
    let pad_obj = Obj80429F50::at(pad);
    let paused = abi_call1!(D_GAME_COM_CHK_CANCEL_BUTTON, 0);
    let per_player = || {
        let player = platform::read_u32(0x8042_A464) as usize;
        WmWordCell::at(pad + Obj80429F50::OFFSET_UNK_4 + player * 4).value() as usize
    };
    if paused == 0
        && (RecDMultiCourseSelectExecuteStateSuccessionKeyWaitPerPlayer::at(per_player()).unk_1c()
            & 0x10)
            == 0
    {
        let pad0 = pad_obj.unk_4() as usize;
    let pad0_obj = Obj80429F50Unk4::at(pad0);
        if (pad0_obj.unk_14() & 0xF) == (select.unk_508() as u32) {
            if select.unk_4fc() == 0 {
                let page = select.unk_500();
                let cursor = select.unk_4f4();
                // observed: r5 still holds the `+0x14 & 0xF` direction from the
                // compare, and 0x8062BE20 reads it.
                let moved = abi_call3!(
                    crate::platform::rel(0x8062_BE20),
                    screen,
                    cursor as u32,
                    pad0_obj.unk_14() & 0xF
                ) as i32;
                // observed: +0x4F4 is loaded again after the call (0x8062DC14).
                let cursor = select.unk_4f4();
                if moved == cursor {
                    vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_60C8)); // StateID_keyWait
                } else {
                    select.set_unk_4f8(cursor);
                    select.set_unk_4f4(moved);
                    if page == select.unk_500() {
                        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6088)); // StateID_ChangeAnimeEndWait
                    } else {
                        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6288)); // StateID_NextPageBeforeButtonReturn
                    }
                }
            } else {
                let delay = select.unk_4fc();
                select.set_unk_4fc(delay - 1);
            }
        } else {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_60C8)); // StateID_keyWait
        }
    } else {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_63C8)); // StateID_PauseWait
    }
}

/// Saves the arrow pane offsets and switches to the mirrored pane set.
///
/// # Original
/// - Ghidra: `FUN_8062dcc0` at `0x8062dcc0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062dcc0_FUN_8062dcc0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; mirrored flag `+0x520`, cursor
///   `+0x4F4`, arrow group at `+0x1F4`, saved float `+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x520`, hides the current pane (`mode 3`), stops the four arrow
/// clips (`7`/`9` and `8`/`0xA`) when their latches are set, seeds `+0x4F0`
/// from `0x807C7AD8`, replaces it with the active arrow pane's `+0x8` word
/// when clip `0x0F` or `0x10` is running, then starts clips `0x0F` and `0x10`.
///
/// # Safety
/// `screen`, its layout, the arrow panes and the current pane must be live.
///
/// # Confidence
/// high - every clip index, guard and store is literal.
pub unsafe fn d_multi_course_select_initialize_state_world_select_before_button_return(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    select.set_unk_520(1);
    let cursor = select.unk_4f4() as usize;
    let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + cursor * 4).value() as usize;
    RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnPane::at(pane).set_unk_28c(3);

    if select.unk_513() != 0 {
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 7, 0);
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 9, 0);
    }
    if select.unk_514() != 0 {
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 8, 0);
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0xA, 0);
    }

    select.set_unk_4f0(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_7AD8))));
    let arrows = select.layout().groups() as usize;
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xF) != 0 {
        let arrow = RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnArrows::at(arrows).unk_258() as usize;
        select.set_unk_4f0(f32::from_bits(RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnArrow::at(arrow).unk_8()));
    } else if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x10) != 0 {
        let arrow = RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnArrows::at(arrows).unk_280() as usize;
        select.set_unk_4f0(f32::from_bits(RecDMultiCourseSelectInitializeStateWorldSelectBeforeButtonReturnArrow::at(arrow).unk_8()));
    }
    abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0xF);
    abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0x10);
}

/// Returns to the world-select state once the four arrow clips are idle.
///
/// # Original
/// - Ghidra: `FUN_8062ddd0` at `0x8062ddd0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062ddd0_FUN_8062ddd0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; cursor `+0x4F4`, pane array
///   `+0x2DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the current pane's `+0x293` byte is clear and clips `7`, `9`, `8`,
/// `0xA` are all idle, dispatches `StateID_WorldSelect` (`0x80826188`).
///
/// # Safety
/// `screen`, the current pane and the interface object must be live.
///
/// # Confidence
/// high - the guard, the four clip indices and the descriptor are literal.
pub unsafe fn d_multi_course_select_execute_state_world_select_before_button_return(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let cursor = select.unk_4f4() as usize;
    let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + cursor * 4).value() as usize;
    if RecDMultiCourseSelectExecuteStateWorldSelectBeforeButtonReturnPane::at(pane).unk_293() == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 7) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 9) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 8) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xA) == 0
    {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6188)); // StateID_WorldSelect
    }
}

/// Pushes the saved arrow offset into both active arrow channels.
///
/// # Original
/// - Ghidra: `FUN_8062de90` at `0x8062de90` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062de90_FUN_8062de90.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; saved float `+0x4F0`, arrow
///   group at `+0x1F4`, latches `+0x513`/`+0x514`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x4F8` to `-1` and plays sound `0x78`. For each set latch it starts
/// clip `0x11`/`0x12`, copies `+0x4F0` into the arrow channel at
/// `arrows + 0x2A8`/`+0x2D0` through `0x801637D0`, and commits the channel
/// address through `0x801644D0`.
///
/// # Safety
/// `screen`, the arrow group and the sound object must be live.
///
/// # Confidence
/// medium - the offsets, clips and sound id are literal; the two channel
/// helpers are called by address and their roles are inferred.
pub unsafe fn d_multi_course_select_finalize_state_world_select_before_button_return(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    select.set_unk_4f8(-1);
    abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x78, 1);
    let arrows = select.layout().groups() as usize;
    // unknown: 0x801637D0 writes one float into an arrow animation channel and
    // 0x801644D0 commits the channel that owns it.
    let set_float = crate::platform::guest_fn!(0x8016_37D0usize, fn(f32, u32));
    if select.unk_513() != 0 {
        abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0x11);
        let channel = RecDMultiCourseSelectFinalizeStateWorldSelectBeforeButtonReturnArrows::at(arrows).unk_2a8();
        set_float(select.unk_4f0(), channel);
        abi_call1!(ANM_GROUP_BASE_UPDATE_FRAME, (arrows + 0x2A8) as u32);
    }
    if select.unk_514() != 0 {
        abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0x12);
        let channel = RecDMultiCourseSelectFinalizeStateWorldSelectBeforeButtonReturnArrows::at(arrows).unk_2d0();
        set_float(select.unk_4f0(), channel);
        abi_call1!(ANM_GROUP_BASE_UPDATE_FRAME, (arrows + 0x2D0) as u32);
    }
}

/// Translates the first arrow press into a page or cross-mark action.
///
/// # Original
/// - Ghidra: `FUN_8062df50` at `0x8062df50` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062df50_FUN_8062df50.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; last pad sample `+0x508`,
///   cursor `+0x4F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes `+0x508` from the pad word. Unless paused or the `0x10` bit is
/// held: sample `8` with a possible backward flip dispatches
/// `StateID_WorldSelectArrowAnimeEndWait`, sample `4` with a forward flip does
/// the same, and sample `1` resets the cursor, plays `0x78` and dispatches
/// `StateID_CrossMarkToReturnArrow`. Pause dispatches `StateID_PauseWait`.
///
/// # Safety
/// `screen`, the pad table and the interface object must be live.
///
/// # Confidence
/// medium - the samples, descriptors and sound id are literal; the pad field
/// roles and `0x8062BCF0` are inferred.
pub unsafe fn d_multi_course_select_execute_state_world_select(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let pad = platform::read_u32(0x8042_9F50) as usize;
    let pad_obj = Obj80429F50::at(pad);
    let pad0 = pad_obj.unk_4() as usize;
    let pad0_obj = Obj80429F50Unk4::at(pad0);
    select.set_unk_508((pad0_obj.unk_1c() & 0xF) as i32);
    let paused = abi_call1!(D_GAME_COM_CHK_CANCEL_BUTTON, 0);
    let per_player = || {
        let player = platform::read_u32(0x8042_A464) as usize;
        WmWordCell::at(pad + Obj80429F50::OFFSET_UNK_4 + player * 4).value() as usize
    };
    if paused == 0
        && (RecDMultiCourseSelectExecuteStateWorldSelectPerPlayer::at(per_player()).unk_1c() & 0x10)
            == 0
    {
        // observed: `+0x508` is loaded again before each of the three tests
        // (0x8062E014, 0x8062E050).
        if select.unk_508() == 8 && abi_call2!(crate::platform::rel(0x8062_BCF0), screen, 0xFFFF_FFFF) != 0 {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6248)); // StateID_WorldSelectArrowAnimeEndWait
        } else if select.unk_508() == 4 && abi_call2!(crate::platform::rel(0x8062_BCF0), screen, 1) != 0 {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6248)); // StateID_WorldSelectArrowAnimeEndWait
        } else if select.unk_508() == 1 {
            select.set_unk_4f4(0);
            abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x78, 1);
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6208)); // StateID_CrossMarkToReturnArrow
        }
    } else {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_63C8)); // StateID_PauseWait
    }
}

/// Runs the held-arrow repeat loop with a five-frame delay.
///
/// # Original
/// - Ghidra: `FUN_8062e0e0` at `0x8062e0e0` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e0e0_FUN_8062e0e0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; last sample `+0x508`, repeat
///   delay `+0x4FC`, cursor `+0x4F4`, page `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the held buttons equal `+0x508`: sample `1` resets to the cross-mark
/// state, sample `8`/`4` with a possible flip fires
/// `StateID_WorldSelectArrowAnimeEndWait` and sets the delay to five, any other
/// sample waits or decrements the delay; a changed sample or pause returns to
/// `StateID_WorldSelect`/`StateID_PauseWait`.
///
/// # Safety
/// `screen`, the pad table and the interface object must be live.
///
/// # Confidence
/// medium - the stores, descriptors and delay value are literal; the pad
/// field roles and `0x8062BCF0` are inferred.
pub unsafe fn d_multi_course_select_execute_state_succession_world_select(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let pad = platform::read_u32(0x8042_9F50) as usize;
    let pad_obj = Obj80429F50::at(pad);
    let paused = abi_call1!(D_GAME_COM_CHK_CANCEL_BUTTON, 0);
    let per_player = || {
        let player = platform::read_u32(0x8042_A464) as usize;
        WmWordCell::at(pad + Obj80429F50::OFFSET_UNK_4 + player * 4).value() as usize
    };
    if paused == 0
        && (RecDMultiCourseSelectExecuteStateSuccessionWorldSelectPerPlayer::at(per_player())
            .unk_1c()
            & 0x10)
            == 0
    {
        let pad0 = pad_obj.unk_4() as usize;
    let pad0_obj = Obj80429F50Unk4::at(pad0);
        let sample = pad0_obj.unk_14() & 0xF;
        if sample == (select.unk_508() as u32) {
            if sample == 1 {
                select.set_unk_4f4(0);
                abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x78, 1);
                vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6208)); // StateID_CrossMarkToReturnArrow
            } else if select.unk_4fc() == 0 {
                if sample == 8 && abi_call2!(crate::platform::rel(0x8062_BCF0), screen, 0xFFFF_FFFF) != 0 {
                    select.set_unk_4fc(5);
                    vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6248)); // StateID_WorldSelectArrowAnimeEndWait
                } else if sample == 4 && abi_call2!(crate::platform::rel(0x8062_BCF0), screen, 1) != 0 {
                    select.set_unk_4fc(5);
                    vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6248)); // StateID_WorldSelectArrowAnimeEndWait
                } else {
                    vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6188)); // StateID_WorldSelect
                }
            } else {
                let delay = select.unk_4fc();
                select.set_unk_4fc(delay - 1);
            }
        } else {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6188)); // StateID_WorldSelect
        }
    } else {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_63C8)); // StateID_PauseWait
    }
}

/// Saves the second arrow offset and starts the next-page clips.
///
/// # Original
/// - Ghidra: `FUN_8062e2b0` at `0x8062e2b0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e2b0_FUN_8062e2b0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; saved float `+0x4F0`, arrow
///   group `+0x1F4`, latches `+0x513`/`+0x514`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds `+0x4F0` from `0x807C7AD8`, replaces it with the arrow pane's `+0x8`
/// word when clip `0x11`/`0x12` is running, then for each latch starts clip
/// `0x11`/`0x12` and the two direction clips (`0x0B`/`0x0D` or
/// `0x0C`/`0x0E`).
///
/// # Safety
/// `screen`, its layout and the arrow panes must be live.
///
/// # Confidence
/// high - every clip index, guard and store is literal.
pub unsafe fn d_multi_course_select_initialize_state_cross_mark_to_return_arrow(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    select.set_unk_4f0(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_7AD8))));
    let arrows = select.layout().groups() as usize;
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x11) != 0 {
        let arrow = RecDMultiCourseSelectInitializeStateCrossMarkToReturnArrowArrows::at(arrows).unk_2a8() as usize;
        select.set_unk_4f0(f32::from_bits(RecDMultiCourseSelectInitializeStateCrossMarkToReturnArrowArrow::at(arrow).unk_8()));
    } else if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x12) != 0 {
        let arrow = RecDMultiCourseSelectInitializeStateCrossMarkToReturnArrowArrows::at(arrows).unk_2d0() as usize;
        select.set_unk_4f0(f32::from_bits(RecDMultiCourseSelectInitializeStateCrossMarkToReturnArrowArrow::at(arrow).unk_8()));
    }
    if select.unk_513() != 0 {
        abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0x11);
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0xB, 0);
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0xD, 0);
    }
    if select.unk_514() != 0 {
        abi_call2!(LYT_BASE_ANIME_END_SETUP, select.layout().addr(), 0x12);
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0xC, 0);
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0xE, 0);
    }
}

/// Returns to the change state once the four next-page clips are idle.
///
/// # Original
/// - Ghidra: `FUN_8062e3a0` at `0x8062e3a0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e3a0_FUN_8062e3a0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When clips `0x0B`, `0x0D`, `0x0C` and `0x0E` are idle, dispatches
/// `StateID_ChangeAnimeEndWait` (`0x80826088`).
///
/// # Safety
/// `screen` and its interface object must be live.
///
/// # Confidence
/// high - the four clip indices and the descriptor are literal.
pub unsafe fn d_multi_course_select_execute_state_cross_mark_to_return_arrow(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let idle = abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xB) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xD) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xC) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xE) == 0;
    if idle {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6088)); // StateID_ChangeAnimeEndWait
    }
}

/// Pushes the saved arrow offset into the left/right arrow channels.
///
/// # Original
/// - Ghidra: `FUN_8062e440` at `0x8062e440` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e440_FUN_8062e440.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; saved float `+0x4F0`, arrow
///   group `+0x1F4`, latches `+0x513`/`+0x514`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each set latch, starts clip `0x0F`/`0x10` and writes `+0x4F0` into the
/// channel at `arrows + 0x258`/`+0x280` through `0x801637D0`, then commits the
/// channel address through `0x801644D0`.
///
/// # Safety
/// `screen` and the arrow group must be live.
///
/// # Confidence
/// medium - the offsets and clips are literal; the channel helpers are called
/// by address and their roles are inferred.
pub unsafe fn d_multi_course_select_finalize_state_cross_mark_to_return_arrow(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let arrows = select.layout().groups() as usize;
    let set_float = crate::platform::guest_fn!(0x8016_37D0usize, fn(f32, u32));
    if select.unk_513() != 0 {
        abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0xF);
        let channel = RecDMultiCourseSelectFinalizeStateCrossMarkToReturnArrowArrows::at(arrows).unk_258();
        set_float(select.unk_4f0(), channel);
        abi_call1!(ANM_GROUP_BASE_UPDATE_FRAME, (arrows + 0x258) as u32);
    }
    if select.unk_514() != 0 {
        abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0x10);
        let channel = RecDMultiCourseSelectFinalizeStateCrossMarkToReturnArrowArrows::at(arrows).unk_280();
        set_float(select.unk_4f0(), channel);
        abi_call1!(ANM_GROUP_BASE_UPDATE_FRAME, (arrows + 0x280) as u32);
    }
}

/// Starts the page scroll once the two scroll clips are idle.
///
/// # Original
/// - Ghidra: `FUN_8062e500` at `0x8062e500` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e500_FUN_8062e500.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When clips `0x16` and `0x15` are idle, dispatches `StateID_NextPageScroll`
/// (`0x808262C8`).
///
/// # Safety
/// `screen` and its interface object must be live.
///
/// # Confidence
/// high - both clip indices and the descriptor are literal.
pub unsafe fn d_multi_course_select_execute_state_world_select_arrow_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x16) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x15) == 0
    {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_62C8)); // StateID_NextPageScroll
    }
}

/// Plays the scroll clip for the current direction and dims the leaving pane.
///
/// # Original
/// - Ghidra: `FUN_8062e580` at `0x8062e580` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e580_FUN_8062e580.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; direction `+0x43C` (`1` is the
///   forward page), previous cursor `+0x4F8`, pane array `+0x2DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts clip `0x14` when moving forward or `0x13` otherwise, then sets the
/// previous pane's `+0x28C` mode to `3`.
///
/// # Safety
/// `screen`, its layout and the previous pane must be live.
///
/// # Confidence
/// high - both branches and the mode store are literal.
pub unsafe fn d_multi_course_select_initialize_state_next_page_before_button_return(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    if select.unk_43c() == 1 {
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x14, 0);
    } else {
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x13, 0);
    }
    let previous = select.unk_4f8() as usize;
    let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + previous * 4).value() as usize;
    RecDMultiCourseSelectInitializeStateNextPageBeforeButtonReturnPane::at(pane).set_unk_28c(3);
}

/// Ends the scroll when the target pane is ready and both scroll clips idle.
///
/// # Original
/// - Ghidra: `FUN_8062e5f0` at `0x8062e5f0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e5f0_FUN_8062e5f0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; cursor `+0x4F4`, direction
///   `+0x43C`, pane array `+0x2DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Picks the pane four slots before or after the cursor (direction `1` is
/// forward) and, when its `+0x293` byte is clear and clips `0x14`/`0x13` are
/// idle, dispatches `StateID_NextPageScroll` (`0x808262C8`).
///
/// # Safety
/// `screen`, the target pane and the interface object must be live.
///
/// # Confidence
/// high - the offset arithmetic, the guard and the descriptor are literal.
pub unsafe fn d_multi_course_select_execute_state_next_page_before_button_return(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let cursor = select.unk_4f4();
    let target = if select.unk_43c() == 1 {
        cursor + 4
    } else {
        cursor - 4
    };
    let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + target as usize * 4).value() as usize;
    if RecDMultiCourseSelectExecuteStateNextPageBeforeButtonReturnPane::at(pane).unk_293() == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x14) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x13) == 0
    {
        vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_62C8)); // StateID_NextPageScroll
    }
}

/// Plays the page-turn-away clips and flushes the pane motion queue.
///
/// # Original
/// - Ghidra: `FUN_8062e6a0` at `0x8062e6a0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e6a0_FUN_8062e6a0.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; direction `+0x43C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For direction `1` starts clip `0x1C` and calls `0x8062C4B0(screen, 2)`; for
/// direction `2` starts clip `0x1B` and calls `0x8062C4B0(screen, 0)`. Then
/// runs `0x8062C800(screen, 10, 0x14)` and plays sound `0x7D`.
///
/// # Safety
/// `screen`, its layout and the sound object must be live.
///
/// # Confidence
/// medium - the clips, constants and sound id are literal; the two helper
/// roles are `// unknown:`.
pub unsafe fn d_multi_course_select_initialize_state_next_page_scroll(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    if select.unk_43c() == 1 {
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x1C, 0);
        abi_call2!(crate::platform::rel(0x8062_C4B0), screen, 2);
    }
    if select.unk_43c() == 2 {
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0x1B, 0);
        abi_call2!(crate::platform::rel(0x8062_C4B0), screen, 0);
    }
    // unknown: 0x8062C800 runs a timed pane action (two counts plus a limit).
    crate::platform::in_frame(crate::platform::rel(0x8062_C800u32), || d_multi_course_select_set_content_course_no(screen, 0xA, 0x14));
    abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x7D, 1);
}

/// Chooses the exit-after-page state from the arrow latches and page.
///
/// # Original
/// - Ghidra: `FUN_8062e740` at `0x8062e740` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e740_FUN_8062e740.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; latches `+0x513`/`+0x514`,
///   page `+0x500`, mirrored flag `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When clips `0x1C` and `0x1B` are idle: dispatches
/// `StateID_ArrowOnStageExitAnimeEndWait` (`0x80826048`) if either latch is
/// clear or the page is `0`/`10`, otherwise
/// `StateID_ChangeAnimeEndWait`/`StateID_SuccessionWorldSelect`.
///
/// # Safety
/// `screen` and its interface object must be live.
///
/// # Confidence
/// high - the guard, the page tests and all three descriptors are literal.
pub unsafe fn d_multi_course_select_execute_state_next_page_scroll(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x1C) == 0
        && abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x1B) == 0
    {
        if select.unk_513() == 0
            || select.unk_514() == 0
            || select.unk_500() == 0
            || select.unk_500() == 10
        {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6048)); // StateID_ArrowOnStageExitAnimeEndWait
        } else if select.unk_520() == 0 {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_6088)); // StateID_ChangeAnimeEndWait
        } else {
            vmethod1(screen + 0x32C, 0x18, crate::platform::rel(0x8082_61C8)); // StateID_SuccessionWorldSelect
        }
    }
}

/// Restores the pane set and backs the cursor up to a visible course.
///
/// # Original
/// - Ghidra: `FUN_8062e830` at `0x8062e830` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e830_FUN_8062e830.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; direction `+0x43C`, cursor
///   `+0x4F4`, pane array `+0x2DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the direction clip (`0x1C`/`0x1B`), clears `+0x43C`, calls
/// `0x8062C4B0(screen, 1)` and `0x8062C800(screen, 0, 10)`, then walks the pane
/// array downwards while both sub-panes at `pane + 0x248`/`+0x24C` report their
/// `+0xBB` bit 0 clear, and stores the resulting index in `+0x4F4`.
///
/// # Safety
/// `screen`, its layout, every pane and the two sub-panes must be live; the
/// loop relies on a visible pane existing, exactly like the export.
///
/// # Confidence
/// medium - the walk and the stores are literal; the pane/sub-pane roles and
/// the two helper bodies are inferred.
pub unsafe fn d_multi_course_select_finalize_state_next_page_scroll(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    if select.unk_43c() == 1 {
        abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, select.layout().addr(), 0x1C, 0);
    }
    if select.unk_43c() == 2 {
        abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, select.layout().addr(), 0x1B, 0);
    }
    select.set_unk_43c(0);
    abi_call2!(crate::platform::rel(0x8062_C4B0), screen, 1);
    abi_call3!(crate::platform::rel(0x8062_C800), screen, 0, 0xA);

    let mut index = select.unk_4f4();
    let mut entry = screen + index as usize * 4;
    loop {
        let pane = RecDMultiCourseSelectFinalizeStateNextPageScrollEntry::at(entry).unk_304() as usize;
        let first = RecDMultiCourseSelectFinalizeStateNextPageScrollPane::at(pane).unk_248() as usize;
        let second = RecDMultiCourseSelectFinalizeStateNextPageScrollPane::at(pane).unk_24c() as usize;
        if (RecDMultiCourseSelectFinalizeStateNextPageScrollFirst::at(first).unk_bb() & 1) != 0
            || (RecDMultiCourseSelectFinalizeStateNextPageScrollSecond::at(second).unk_bb() & 1) != 0
        {
            break;
        }
        entry -= 4;
        index -= 1;
    }
    select.set_unk_4f4(index);
}

/// Clears the selection flag on all twenty course panes once idle.
///
/// # Original
/// - Ghidra: `FUN_8062e990` at `0x8062e990` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062e990_FUN_8062e990.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; pane pointers at
///   `+0x2DC..+0x328`, flag byte `+0x50D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When any layout clip query reports idle, clears `+0x50D` and the `+0x291`
/// byte of each of the twenty panes.
///
/// # Safety
/// `screen` and all twenty panes must be live.
///
/// # Confidence
/// high - the twenty-entry array, the guard and the cleared byte are literal.
pub unsafe fn d_multi_course_select_execute_state_exit_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xFFFF_FFFF) != 0 {
        return;
    }
    select.set_unk_50d(0);
    for i in 0..20usize {
        let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + i * 4).value() as usize;
        RecDMultiCourseSelectExecuteStateExitAnimeEndWaitPane::at(pane).set_unk_291(0);
    }
}

/// Returns one byte from the per-page course table.
///
/// # Original
/// - Ghidra: `FUN_8062ed60` at `0x8062ed60` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062ed60_FUN_8062ed60.c`
///
/// # Arguments
/// * `_screen` - unused screen object (the export ignores it).
/// * `index` - table index (`0..10`).
///
/// # Returns
/// The byte at `0x807C7AF0 + index`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `index` must be in range for the table.
///
/// # Confidence
/// high - the body is a single table read.
pub unsafe fn get_tbl_8062ed60(_screen: usize, index: i32) -> u8 {
    platform::read_u8(crate::platform::rel(TBL_807C7AF0) + index as usize)
}

/// Returns one byte from the two-dimensional course table.
///
/// # Original
/// - Ghidra: `FUN_8062ed70` at `0x8062ed70` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062ed70_FUN_8062ed70.c`
///
/// # Arguments
/// * `_screen` - unused screen object (the export ignores it).
/// * `row` - page/row index; the row stride is ten bytes.
/// * `column` - byte inside the row.
///
/// # Returns
/// The byte at `0x807C7AFC + column + row * 10`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The computed index must be in range for the table.
///
/// # Confidence
/// high - the body is a single indexed table read.
pub unsafe fn get_tbl_8062ed70(_screen: usize, row: i32, column: i32) -> u8 {
    platform::read_u8(crate::platform::rel(TBL_807C7AFC) + (column + row * 10) as usize)
}

/// Returns one word of the `0x807C7A18` board-descriptor table.
///
/// # Original
/// - Ghidra: `FUN_8062ba30` at `0x8062BA30` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062ba30_FUN_8062ba30.c`
///
/// # Arguments
/// * `index` - table index (the export's unused `param_1` is `r3`, which the body
///   overwrites with the table base).
///
/// # Returns
/// The `u32` at `0x807C7A18 + 4 * index`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x807C7A18 + 4 * index` must be readable in the REL image.
///
/// # Confidence
/// high - one `lwzx` and a return.
pub unsafe fn get_tbl_8062ba30(index: i32) -> u32 {
    platform::read_u32(crate::platform::rel(TBL_807C7A18) + index as usize * 4)
}

/// Destroys one `0x8062b` screen object.
///
/// # Original
/// - Ghidra: `FUN_8062b420` at `0x8062B420` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062b420_FUN_8062b420.c`
///
/// # Arguments
/// * `this` - object to destroy, or `0`.
/// * `free` - release flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - identical in shape to [`free_object_when_flagged_80624150`]; the class is `// unknown:`.
pub unsafe fn destroy_screen_object_8062b420(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Releases the `+0x18` sub-object and optionally frees the record.
///
/// # Original
/// - Ghidra: `FUN_8062b460` at `0x8062B460` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062b460_FUN_8062b460.c`
/// - Synthetic base: 0x80600000; this is not a runtime address.
///
/// # Arguments
/// - `this`: record base; `this + 0x18` is the owned sub-object.
/// - `free`: when greater than zero, release the record itself.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Frees the `+0x18` sub-object through `0x8015F9F0` and, for `free > 0`,
/// frees the record through `0x802B9280`.
///
/// # Safety
/// `this` must be null or point to a live record with a valid `+0x18` word.
///
/// # Confidence
/// high - identical in shape to [`destroy_member_then_free_when_flagged_806241d0`]; the class is `// unknown:`.
pub unsafe fn release_sub_object_8062b460(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// World select: grid/cell initialiser (0x8062C8E0)
// ---------------------------------------------------------------------------

/// Rebuilds the selected world-map cell bank for one screen object.
///
/// The routine initialises the `+0x70` sub-object, stages the scene through
/// `0x800E0380`/`0x800CDED0`/`0x800E1840`, fills ten slot records at `+0x440`,
/// seeds the selection from the course object, scans the 9 x 38 grid, snapshots
/// the ten live bank cells at `+0x400`/`+0x770`, re-resolves their values from
/// the snapshot, and writes the live bank back at `+0x720`/`+0xA90` before
/// calling the packer `0x8062C800(this, 0, 20)`.
///
/// # Original
/// - Ghidra: `FUN_8062c8e0` at `0x8062C8E0` (1,804 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c8e0_FUN_8062c8e0.c`
///
/// # Arguments
/// - `this`: screen object; `+0x70` owned sub-object, `+0x440` ten slot records
///   of 0x10 bytes, `+0x4F4` column seed, `+0x500` row seed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Constructs the `+0x70` NW4R sub-object (ids 3,4,5,6,1,0,28 then 30), saves
/// and restores the four words at `0x80354E60..0x80354E6C`, writes the ten slot
/// records, mutates the **course** object's cell banks
/// (`*(void**)0x80429F7C + 0x400/0x770/0x720/0xA90`) and calls the packer
/// `0x8062C800`.
///
/// # Safety
/// `this` must be a live screen object, `*(void**)0x8042A040` the scene master
/// and `*(void**)0x80429F7C` the live course object.
///
/// # Confidence
/// medium - every store, stride, loop bound, constant and callee shape comes
/// from the raw body; the four scene callees and the grid queries are
/// main.dol addresses documented only by their argument shapes, and the bank
/// base is the course object rather than `this` (the wave-141 prose had it as
/// `this+0x400`, the raw `add r3,r30,r0` at `0x8062CAFC` proves otherwise).
pub unsafe fn d_multi_course_select_initialize_state_disp_wait(this: usize) {
    let select = DMultiCourseSelect::at(this);
    let master = platform::read_u32(0x8042_A040) as usize;
    let master_obj = Obj8042A040::at(master);
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(course);

    // Step 1: the `+0x70` event/slot sub-object.
    abi_call1!(LYT_BASE_ALL_ANIME_END_SETUP, select.layout().addr());
    for id in [3u32, 4, 5, 6, 1, 0, 0x1C] {
        abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, select.layout().addr(), id, 0);
    }
    abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0x1E);

    // Step 2: scene hand-off; the four staged words are restored afterwards.
    let saved = [
        platform::read_u32(0x8035_4E60),
        platform::read_u32(0x8035_4E64),
        platform::read_u32(0x8035_4E68),
        platform::read_u32(0x8035_4E6C),
    ];
    let mode = master_obj.unk_26() as i8 as i32 as u32;
    let save = abi_call2!(D_SAVE_MNG_GET_SAVE_GAME, master, mode);
    platform::call1(D_MJ2D_GAME_INITIALIZE, save);
    abi_call2!(D_SAVE_MNG_INIT_LOAD_GAME, master, mode);
    platform::write_u32(0x8035_4E60, saved[0]);
    platform::write_u32(0x8035_4E64, saved[1]);
    platform::write_u32(0x8035_4E68, saved[2]);
    platform::write_u32(0x8035_4E6C, saved[3]);

    // Step 3: ten slot records `{ s32 a = 10, s32 b = 42, u16 c = 0 }`.
    for slot in 0..10usize {
        let record = this + 0x440 + slot * 0x10;
        platform::write_i32(record, 10);
        RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).set_unk_4(0x2A);
        RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).set_unk_8(0);
    }

    // Step 4: selection seed from the course object (`+0x3E4` / `+0x3E8`).
    select.set_unk_500(info.unk_3e4());
    select.set_unk_4f4(info.unk_3e8());

    // Step 5: 9 x 38 grid scan, row 8..0 and column 37..0.
    let flags = platform::read_u32(0x8042_9F80);
    let grid = master + 0x20;
    for row in (0..=8u32).rev() {
        for column in (0..=37u32).rev() {
            let hit = if flags & 0x20 != 0 {
                abi_call3!(0x800C_E600, grid, row, column)
            } else {
                abi_call3!(0x800C_E640, grid, row, column)
            };
            let cell = hit & 0xFFFF;
            if cell != 0 {
                abi_call4!(crate::platform::rel(0x8062_C770), this, row, column, cell);
            }
        }
    }

    // Step 6: bank selection. `A` is `+0x400`, `B` is `+0x770`; both live in
    // the course object, indexed by `row * 10 + column`.
    let index = (select.unk_500() * 10 + select.unk_4f4()) as usize;
    let bank_offset = if flags & 0x40 != 0 { 0x400 } else { 0x770 };
    let bank = course + bank_offset;
    let selected = bank + index * 8;
    let selected_x = platform::read_u8(selected);
    let selected_y = RecDMultiCourseSelectInitializeStateDispWaitSelected::at(selected).unk_1();

    // Step 7: snapshot the ten source cells at `+100..+109` and clear them.
    let mut snapshot = [(0u8, 0u8, 0u32); 10];
    for (entry_index, entry) in snapshot.iter_mut().enumerate() {
        let source = bank + (100 + entry_index) * 8;
        *entry = (
            platform::read_u8(source),
            RecDMultiCourseSelectInitializeStateDispWaitSource::at(source).unk_1(),
            RecDMultiCourseSelectInitializeStateDispWaitSource::at(source).unk_4(),
        );
        platform::write_u8(source, 10);
        RecDMultiCourseSelectInitializeStateDispWaitSource::at(source).set_unk_1(0x2A);
        RecDMultiCourseSelectInitializeStateDispWaitSource::at(source).set_unk_4(0);
    }

    // Step 8a: when the row seed is 10, re-resolve the column seed from the
    // slot records whose `(a & 0xFF, b & 0xFF)` match the selected cell.
    if select.unk_500() == 10 {
        for slot in 0..10usize {
            let record = this + 0x440 + slot * 0x10;
            if platform::read_u32(record) & 0xFF == selected_x as u32
                && (RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).unk_4() as u32) & 0xFF == selected_y as u32
            {
                select.set_unk_4f4(slot as i32);
            }
        }
    }

    // Step 8b: each slot record takes the value of the first (last written)
    // matching snapshot entry.
    for slot in 0..10usize {
        let record = this + 0x440 + slot * 0x10;
        let x = platform::read_u32(record) & 0xFF;
        let y = (RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).unk_4() as u32) & 0xFF;
        RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).set_unk_c(0);
        for &(snapshot_x, snapshot_y, value) in snapshot.iter() {
            if x == snapshot_x as u32 && y == snapshot_y as u32 {
                RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).set_unk_c((value) as i32);
            }
        }
    }

    // Step 9: write the live bank back at `course + 0x320 + bank_offset`.
    let destination = course + 0x320 + bank_offset;
    for slot in 0..10usize {
        let record = this + 0x440 + slot * 0x10;
        let cell = destination + slot * 8;
        platform::write_u8(cell, platform::read_u32(record) as u8);
        RecDMultiCourseSelectInitializeStateDispWaitCell::at(cell).set_unk_1((RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).unk_4() as u32) as u8);
        RecDMultiCourseSelectInitializeStateDispWaitCell::at(cell).set_unk_4((RecDMultiCourseSelectInitializeStateDispWaitRecord::at(record).unk_c() as u32));
    }

    // Step 10: packer; only `r3`, `r4` and `r5` are read.
    abi_call3!(crate::platform::rel(0x8062_C800), this, 0, 0x14);
}

/// Binds the twenty-pane `dMultiCourseSelectContents_c` layout once, then shows
/// it with one of two visibility patterns.
///
/// The twenty pane pointers at `+0x2DC..+0x328` must all be live before the
/// layout named `Layout_MultiCourseSelectContents` is resolved through
/// `0x80006BE0`. The bind publishes `screen + 0x208` as every pane's parent,
/// applies the `0x80429F80` bit-5 pattern, copies four pane heights and calls
/// `0x8062C4B0(screen, 1)`.
///
/// # Original
/// - Ghidra: `FUN_8062b5c0` at `0x8062B5C0` (1,136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062b5c0_FUN_8062b5c0.c`
///
/// # Arguments
/// * `screen` - contents screen; panes `+0x2DC`, parent `+0x208`, latches
///   `+0x50C`/`+0x512`.
///
/// # Returns
/// `1` when bound and shown, `0` while a pane or the layout name is missing.
///
/// # Side effects
/// Writes the twenty `+0xF4` parent links, the pane `+0xBB` visibility bits, the
/// four heights `+0x4E0..+0x4EC` and the `+0x7C`/`+0x50C`/`+0x50D`/`+0x510`
/// latches.
///
/// # Safety
/// `screen` must be live and `0x80429F80` must be readable.
///
/// # Confidence
/// medium - all twenty slots, both patterns and the four copies are literal. The
/// layout name is `Layout_MultiCourseSelectContents` and `0x80006BE0` also takes
/// the length `18`, not the `_ef_attack` name of the wave-142 prose; the raw
/// words confirm the export.
pub unsafe fn bind_and_show_layout_panes_8062b5c0(screen: usize) -> u32 {
    let select = DMultiCourseSelect::at(screen);
    for index in 0..20usize {
        if WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + index * 4).value() == 0 {
            return 0;
        }
    }

    if select.unk_512() == 0 {
        // observed: the peeled validation loop leaves `18` in r5, which the
        // layout lookup receives as the third argument.
        let layout = abi_call3!(
            RES_ACC_MULT_LOADER_REQUEST,
            screen + 0x208,
            crate::platform::rel(STR_LAYOUT_MULTICOURSESELECTCONTENTS_MULTICOURSESELECTCONTENTS_ARC),
            18
        ) as usize;
        if layout == 0 {
            return 0;
        }
        let parent = screen + 0x208;
        for index in 0..20usize {
            let pane = WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_2DC + index * 4).value() as usize;
            Rec8062b5c0Pane::at(pane).set_unk_f4(parent as u32);
        }
        select.set_unk_512(1);
    }

    if select.unk_50c() != 0 {
        return 1;
    }
    if abi_call1!(crate::platform::rel(0x8062_BA50), screen) == 0 {
        return 0;
    }

    let selector = platform::read_u32(0x8042_9F80);
    let bit_clear = selector & 0x20 == 0;
    let show = |offset: usize, visible: bool| {
        let pane = WmWordCell::at(screen + FBase::OFFSET_ID + offset).value() as usize;
        let flags = Rec8062b5c0Pane::at(pane).unk_bb();
        Rec8062b5c0Pane::at(pane).set_unk_bb((flags & 0xFE) | visible as u8);
    };

    if bit_clear {
        show(0x3A8, false);
        show(0x3AC, true);
        show(0x378, false);
        show(0x37C, true);
        show(0x42C, false);
        show(0x430, true);
        show(0x434, false);
        show(0x438, true);
    } else {
        show(0x3A8, true);
        show(0x3AC, false);
        show(0x378, true);
        show(0x37C, false);
        show(0x42C, true);
        show(0x430, false);
        show(0x434, true);
        show(0x438, false);
    }
    show(0x380, bit_clear);
    show(0x384, bit_clear);
    show(0x388, bit_clear);
    show(0x38C, bit_clear);
    show(0x368, true);

    Rec8062b5c0Screen::at(screen).set_unk_7c(11);
    select.set_unk_50c(1);
    select.set_unk_50d(0);
    select.set_unk_510(0);
    for (index, offset) in [0x380usize, 0x384, 0x388, 0x38C].iter().enumerate() {
        let pane = WmWordCell::at(screen + FBase::OFFSET_ID + offset).value() as usize;
        WmWordCell::at(screen + DMultiCourseSelect::OFFSET_UNK_4E0 + index * 4).set_value(
            Rec8062b5c0Pane::at(pane).unk_2c(),
        );
    }
    abi_call2!(crate::platform::rel(0x8062_C4B0), screen, 1);
    1
}

/// Steps the cursor of the multi-course-select screen for one D-pad sample.
///
/// The screen is a 2 x 5 grid of course cells (`+0x2DC` holds twenty pointers,
/// entries `0..9` are used) plus the off-grid sentinel `10`. `dir` is the raw
/// Wii-remote D-pad word and only the exact values `1` (left), `2` (right), `4`
/// (down) and `8` (up) move the cursor; any other sample (including a diagonal)
/// returns the cursor unchanged.
///
/// # Original
/// - Ghidra: `FUN_8062be20` at `0x8062BE20` (644 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062be20_FUN_8062be20.c`
///
/// # Arguments
/// * `this` - the `dMultiCourseSelect_c` screen.
/// * `index` - current cursor, `0..10` (the body uses signed compares).
/// * `dir` - D-pad mask; only `1`, `2`, `4` and `8` are handled.
///
/// # Returns
/// The new cursor, `0..10`.
///
/// # Side effects
/// Writes `+0x4F8` (previous cursor) whenever a page crossing keeps the cursor on
/// the grid, and lets `0x8062BCF0` update `+0x500` and `+0x43C`.
///
/// # Safety
/// `this` must be live and every cell pointer in `+0x2DC..+0x300` must reach two
/// readable sub-objects at `+0x248`/`+0x24C`.
///
/// # Confidence
/// high - all four arms, both availability tests and the five early returns are
/// literal in the export and in the raw words.
pub unsafe fn step_cursor_by_dpad_8062be20(this: usize, index: u32, dir: u32) -> u32 {
    let select = DMultiCourseSelect::at(this);
    let mut cursor = index as i32;

    if dir == 2 {
        // Right: page-2 cells step back onto the same column, no flag test.
        if cursor > 4 {
            cursor -= 5;
        }
    } else if dir == 1 {
        // Left: only cross onto page 2 when that cell exists.
        if cursor < 5 {
            let cell = WmWordCell::at(
                this + DMultiCourseSelect::OFFSET_UNK_2DC
                    + cursor.wrapping_add(5).wrapping_mul(4) as u32 as usize,
            )
            .value();
            if course_cell_present(cell) {
                cursor += 5;
            }
        }
    } else if dir == 8 {
        // Up.
        if index < 5 {
            cursor = cursor.wrapping_sub(1);
            if cursor < 0 {
                if abi_call2!(crate::platform::rel(0x8062_BCF0), this, 0xFFFF_FFFF) == 0 {
                    cursor = 0;
                } else {
                    cursor = 4;
                    select.set_unk_4f8((select.unk_4f4() as u32) as i32);
                }
            }
        } else {
            cursor = cursor.wrapping_sub(1);
            if cursor < 5 {
                if abi_call2!(crate::platform::rel(0x8062_BCF0), this, 0xFFFF_FFFF) == 0 {
                    cursor = 5;
                } else {
                    cursor = 9;
                    select.set_unk_4f8((select.unk_4f4() as u32) as i32);
                }
            }
        }
    } else if dir == 4 {
        // Down.
        if index < 5 {
            cursor = cursor.wrapping_add(1);
            if cursor > 4 {
                if abi_call2!(crate::platform::rel(0x8062_BCF0), this, 1) == 0 {
                    cursor = 4;
                } else {
                    cursor = 0;
                    select.set_unk_4f8((select.unk_4f4() as u32) as i32);
                }
            }
        } else {
            cursor = cursor.wrapping_add(1);
            if cursor < 10 {
                let cell = WmWordCell::at(
                    this + DMultiCourseSelect::OFFSET_UNK_2DC
                        + cursor.wrapping_mul(4) as u32 as usize,
                )
                .value();
                if !course_cell_present(cell) {
                    cursor = 10;
                }
            }
            if cursor >= 10 {
                if abi_call2!(crate::platform::rel(0x8062_BCF0), this, 1) == 0 {
                    // observed: these five returns skip the +0x4F8 write by
                    // branching straight to the epilogue at 0x8062C090.
                    if course_cell_present(select.unk_300()) {
                        return 9;
                    }
                    if course_cell_present(select.unk_2fc()) {
                        return 8;
                    }
                    if course_cell_present(select.unk_2f8()) {
                        return 7;
                    }
                    if course_cell_present(select.unk_2f4()) {
                        return 6;
                    }
                    if course_cell_present(select.unk_2f0()) {
                        return 5;
                    }
                }
                cursor = 5;
                select.set_unk_4f8((select.unk_4f4() as u32) as i32);
            }
        }
    }

    cursor as u32
}

/// Initialises the two 12-byte colour tables and pushes one entry to the
/// `+0x40C` renderer.
///
/// # Original
/// - Ghidra: `FUN_8062c360` at `0x8062C360` (328 bytes)
/// - Extent: `0x8062C360..0x8062C4A8` (328 bytes), closing `blr` at `0x8062C4A4`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c360_FUN_8062c360.c`
///
/// # Arguments
/// * `this` - owner of the `+0x40C` renderer slots.
/// * `player` - selects the `+0x40C + player * 4` renderer.
/// * `entry` - row index `0..2` into both colour tables.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Lazily fills the tables at `0x80825F5C` and `0x80825F6C`, then runs two
/// `+0x28` virtual writes with selectors `0` and `2`.
///
/// # Safety
/// `this + 0x40C + player * 4` must hold a live renderer.
///
/// # Confidence
/// high - the two init blocks and both table indices are literal; the byte
/// tables are `.bss`, so their initial contents come from this code.
pub unsafe fn init_colour_tables_and_push_entry_8062c360(this: usize, player: u32, entry: u32) {
    const TABLE_A: usize = 0x8082_5F58;
    const TABLE_B: usize = 0x8082_5F68;
    if platform::read_u8(crate::platform::rel(TABLE_A)) == 0 {
        let values = [0xFFu8, 0xFF, 0xFF, 0xFF, 0xFF, 0x4B, 0x4B, 0xFF, 0x14, 0xCD, 0xD2, 0xFF];
        for (index, value) in values.iter().enumerate() {
            platform::write_u8(crate::platform::rel(TABLE_A) + 4 + index, *value);
        }
        platform::write_u8(crate::platform::rel(TABLE_A), 1);
    }
    if platform::read_u8(crate::platform::rel(TABLE_B)) == 0 {
        let values = [0xFFu8, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0xFF, 0x28, 0xFF];
        for (index, value) in values.iter().enumerate() {
            platform::write_u8(crate::platform::rel(TABLE_B) + 4 + index, *value);
        }
        platform::write_u8(crate::platform::rel(TABLE_B), 1);
    }

    let mut first = crate::platform::GuestLocal::new( platform::read_u32(crate::platform::rel(TABLE_A) + 4 + entry as usize * 4));
    let renderer = WmWordCell::at(this + DMultiCourseSelect::OFFSET_UNK_40C + player as usize * 4).value() as usize;
    vmethod2(renderer, 0x28, 0, (first.as_mut_ptr() as *mut u32) as u32);
    let mut second = crate::platform::GuestLocal::new( platform::read_u32(crate::platform::rel(TABLE_B) + 4 + entry as usize * 4));
    let renderer = WmWordCell::at(this + DMultiCourseSelect::OFFSET_UNK_40C + player as usize * 4).value() as usize;
    vmethod2(renderer, 0x28, 2, (second.as_mut_ptr() as *mut u32) as u32);
}

/// Selects the sound id and colour row for the current player, then calls
/// [`init_colour_tables_and_push_entry_8062c360`].
///
/// # Original
/// - Ghidra: `FUN_8062c4b0` at `0x8062C4B0` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c4b0_FUN_8062c4b0.c`
///
/// # Arguments
/// * `this` - owner of the `+0x404`, `+0xA0`, `+0x40C` and `+0x500` fields.
/// * `player` - `1` selects the first arm, anything else the second.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the `0x80429F7C` context (`+0x3DC`, `+0x3E0`, `+0x3C8`, and maybe
/// `+0x3B4`), calls `0x800C9A60` once and seeds the colour row.
///
/// # Safety
/// The `0x80429F7C` context and the selected renderer must be live.
///
/// # Confidence
/// high - the context stores, the `0x32`/`0x1B`/`0x1C`/`0x1D` ids, the
/// selector inversion and the `0x1`/`0x2`/`0` row arguments are literal.
pub unsafe fn set_player_message_and_colour_8062c4b0(this: usize, player: u32) {
    let select = DMultiCourseSelect::at(this);
    let context = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(context);
    let sound = call0_ret(0x800C_DC60);
    info.set_text_frame(select.unk_404());
    info.set_text_surface((this + 0xA0) as u32);
    let selector = u32::from(player != 1);
    if player == 1 {
        info.set_entry_index(1);
    } else {
        info.set_entry_index(2);
    }
    let mode = select.unk_500() as u32;
    let renderer = WmWordCell::at(this + DMultiCourseSelect::OFFSET_UNK_40C + selector as usize * 4).value();
    match mode {
        10 => {
            abi_call5!(LYT_TEXT_BOX_SET_MESSAGE, renderer, sound, 0x32, 0x1B, 0);
            crate::platform::in_frame(crate::platform::rel(0x8062_C360u32), || init_colour_tables_and_push_entry_8062c360(this, selector, 2));
        }
        0 => {
            abi_call5!(LYT_TEXT_BOX_SET_MESSAGE, renderer, sound, 0x32, 0x1C, 0);
            crate::platform::in_frame(crate::platform::rel(0x8062_C360u32), || init_colour_tables_and_push_entry_8062c360(this, selector, 1));
        }
        other => {
            Rec8062c4b0Context::at(context).set_unk_3b4(other);
            abi_call5!(LYT_TEXT_BOX_SET_MESSAGE, renderer, sound, 0x32, 0x1D, 0);
            crate::platform::in_frame(crate::platform::rel(0x8062_C360u32), || init_colour_tables_and_push_entry_8062c360(this, selector, 0));
        }
    }
}

/// Loads the multi-course-select layout and caches its node handles.
///
/// # Original
/// - Ghidra: `FUN_8062ba50` at `0x8062BA50` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062ba50_FUN_8062ba50.c`
///
/// # Arguments
/// * `this` - layout owner with the `+0x70` archive and `+0x78` vtable.
///
/// # Returns
/// `1` when the archive loaded, otherwise `0`.
///
/// # Side effects
/// Runs the `0x800C8CB0`..`0x800C8DD0` layout calls and stores the
/// `+0x368`/`+0x36C`/`+0x380`/`+0x40C`/`+0x428` handles.
///
/// # Safety
/// The `0x807DC508` archive names and the `+0x70` context must be valid.
///
/// # Confidence
/// high - the archive name, the `0x3D`/`0x3C` sound pair selected by
/// `0x80429F80 & 0x20`, and the handle destinations are literal.
pub unsafe fn d_multi_course_select_create_layout_extra(this: usize) -> u32 {
    let select = DMultiCourseSelect::at(this);
    if abi_call3!(LYT_BASE_READ_RESOURCE, select.layout().addr(), crate::platform::rel(STR_MULTICOURSESELECT_MULTICOURSESELECT_ARC), 0) == 0 {
        return 0;
    }
    let vtable = select.layout().sub_vtable() as usize;
    let function = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(function, select.layout().addr(), crate::platform::rel(STR_MULTICOURSESELECT_32_BRLYT), 0);
    abi_call3!(LYT_BASE_ANIME_RES_REGISTER, select.layout().addr(), crate::platform::rel(0x807D_BFF4u32), 0xD);
    abi_call4!(LYT_BASE_GROUP_REGISTER, select.layout().addr(), crate::platform::rel(0x807D_C084u32), crate::platform::rel(0x807C_7A28u32), 0x1F);
    select.set_unk_368(abi_call1!(MULTI_GET_ROOT_PANE, select.layout().addr()));
    abi_call4!(LYT_BASE_P_PANE_REGISTER, select.layout().addr(), crate::platform::rel(0x807D_C144u32), (this + 0x36C) as u32, 5);
    abi_call4!(LYT_BASE_N_PANE_REGISTER, select.layout().addr(), crate::platform::rel(0x807D_C390u32), (this + 0x380) as u32, 0x23);
    abi_call4!(LYT_BASE_T_PANE_REGISTER, select.layout().addr(), crate::platform::rel(0x807D_C490u32), (this + 0x40C) as u32, 7);
    let sound = call0_ret(0x800C_DC60);
    let row = if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
        0x3D
    } else {
        0x3C
    };
    abi_call5!(
        LYT_TEXT_BOX_SET_MESSAGE,
        select.unk_424(),
        sound,
        0x32,
        row,
        0
    );
    abi_call4!(LYT_BASE_W_PANE_REGISTER, select.layout().addr(), crate::platform::rel(0x807D_C4F0u32), (this + 0x428) as u32, 5);
    1
}

/// Pushes the running arrow clip's stored position into the page-arrow channels.
///
/// Probes clips `0x0F`, `0x10`, `0x11` through `0x800C9610(screen + 0x70, id)`
/// and reads `f32` word `+0x08` of the channel that won the probe
/// (`+0x258`, `+0x280`, `+0x2A8`); when no clip is running it reads `+0x2D0`.
/// While the left latch `+0x513` is set it starts clip `0x0F` (or `0x11` when the
/// mirrored flag `+0x520` is set) and writes the value into the matching channel
/// with `0x801637D0`, committing the channel with `0x801644D0`; the right latch
/// `+0x514` does the same with clip `0x10`/`0x12` and channels
/// `+0x280`/`+0x2D0`.
///
/// # Original
/// - Ghidra: `FUN_8062d660` at `0x8062D660` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d660_FUN_8062d660.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; layout `+0x70`, arrow group
///   `+0x1F4`, left/right latches `+0x513`/`+0x514`, mirrored flag `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts one clip per set latch with `0x800C9380`, writes one channel float and
/// commits it with `0x801644D0`.
///
/// # Safety
/// `screen`, its layout and the arrow group must be live.
///
/// # Confidence
/// high - all four clip ids, the four channel offsets and both latch arms are
/// literal; the layout of `+0x1F4` (channel word at `+offset`, value at `+0x08`)
/// and the mirrored role of `+0x520` match the already-translated
/// [`d_multi_course_select_initialize_state_arrow_on_stage_exit_anime_end_wait`]/[`d_multi_course_select_finalize_state_world_select_before_button_return`] bodies of the same class.
pub unsafe fn d_multi_course_select_finalize_state_arrow_on_stage_exit_anime_end_wait(screen: usize) {
    let select = DMultiCourseSelect::at(screen);
    let arrows = select.layout().groups() as usize;

    let value = if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xF) != 0 {
        RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitRecDMultiCourseSelectFin::at(RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitArrows::at(arrows).unk_258() as usize).unk_8()
    } else if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x10) != 0 {
        RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitRecDMultiCourseSelectFin::at(RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitArrows::at(arrows).unk_280() as usize).unk_8()
    } else if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0x11) != 0 {
        RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitRecDMultiCourseSelectFin::at(RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitArrows::at(arrows).unk_2a8() as usize).unk_8()
    } else {
        RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitRecDMultiCourseSelectFin::at(RecDMultiCourseSelectFinalizeStateArrowOnStageExitAnimeEndWaitArrows::at(arrows).unk_2d0() as usize).unk_8()
    };

    let mirrored = select.unk_520() != 0;

    if select.unk_513() != 0 {
        // unknown: 0x801637D0 writes one float into an arrow animation channel
        // and 0x801644D0 commits the channel that owns it.
        let slot = if mirrored {
            abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0x11);
            arrows + 0x2A8
        } else {
            abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0xF);
            arrows + 0x258
        };
        call_f32_u32(FRAME_CTRL_SET_FRAME, value, platform::read_u32(slot));
        abi_call1!(ANM_GROUP_BASE_UPDATE_FRAME, slot as u32);
    }

    if select.unk_514() != 0 {
        let slot = if mirrored {
            abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0x12);
            arrows + 0x2D0
        } else {
            abi_call2!(LYT_BASE_LOOP_ANIME_START_SETUP, select.layout().addr(), 0x10);
            arrows + 0x280
        };
        call_f32_u32(FRAME_CTRL_SET_FRAME, value, platform::read_u32(slot));
        abi_call1!(ANM_GROUP_BASE_UPDATE_FRAME, slot as u32);
    }
}

/// Arranges the four player panes of the multi-course-select layout.
///
/// # Original
/// - Ghidra: `FUN_8062c0b0` at `0x8062C0B0` (448 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c0b0_FUN_8062c0b0.c`
///
/// # Arguments
/// * `this` - layout owner; pane pointers `+0x380` (35 entries, built by
///   [`d_multi_course_select_create_layout_extra`]), per-player x values `+0x4E0 + i*4`. The pane and class
///   meaning is `// inferred:` from the adjacent layout loader.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets bit 0 of each present player's pane `+0xBB` (and clears it otherwise),
/// counting the present players. With fewer than four it copies the row
/// `0x807C7AA8 + (present - 1) * 16` entry positions into each present pane;
/// with all four it rebuilds each pane from `+0x4E0` and the
/// [`get_tbl_8062ba30`] slot table.
///
/// # Safety
/// `this` must be live and the 35 pane pointers initialised.
///
/// # Confidence
/// high - the two tables, the `0x23` sentinel, the `& 0xFE` bit edit and the
/// `0xFFFFFFF0` row mask are literal.
pub unsafe fn d_multi_course_select_set_player_pos(this: usize) {
    call0_ret(0x800C_DC60);
    let mut present = 0u32;
    for player in 0..4 {
        let slot = platform::read_u32(crate::platform::rel(TBL_807C7A00) + player * 4);
        let number = abi_call1!(DA_PY_MNG_GET_PLAYER_INDEX, slot);
        let entered = platform::call1(D_GAME_COM_PLAYER_ENTER_CHECK, number);
        let pane = ptr_at(this + slot as usize * 4 + 0x380);
        if entered == 0 {
            RecDMultiCourseSelectSetPlayerPosPane::at(pane).set_unk_bb(RecDMultiCourseSelectSetPlayerPosPane::at(pane).unk_bb() & 0xFE);
        } else {
            present += 1;
            RecDMultiCourseSelectSetPlayerPosPane::at(pane).set_unk_bb((RecDMultiCourseSelectSetPlayerPosPane::at(pane).unk_bb() & 0xFE) | 1);
        }
    }

    if present < 4 {
        // observed: the C masks `(present - 1) * 16` with `0xFFFFFFF0`, so a
        // zero count wraps (32-bit) to the 0x807C7A98 row.
        let row = crate::platform::rel(0x807C_7AA8u32)
            .wrapping_add(present.wrapping_sub(1).wrapping_mul(16)) as usize;
        let mut entry = 0usize;
        for player in 0..4 {
            let slot = platform::read_u32(crate::platform::rel(TBL_807C7A00) + player * 4);
            let number = abi_call1!(DA_PY_MNG_GET_PLAYER_INDEX, slot);
            if platform::call1(D_GAME_COM_PLAYER_ENTER_CHECK, number) != 0 {
                let source_index = RecDMultiCourseSelectSetPlayerPosRow::at(row).unk_0(entry) as usize;
                if source_index != 0x23 {
                    let source = ptr_at(this + source_index * 4 + 0x380);
                    let target = ptr_at(this + slot as usize * 4 + 0x380);
                    // All three loads precede the first store, even for overlapping panes.
                    let source = RecDMultiCourseSelectSetPlayerPosSource::at(source);
                    let target = RecDMultiCourseSelectSetPlayerPosTarget::at(target);
                    let y = f32::from_bits(source.unk_30());
                    let z = f32::from_bits(source.unk_34());
                    target.set_unk_2c(f32::from_bits(source.unk_2c()));
                    target.set_unk_30(y);
                    target.set_unk_34(z);
                }
                entry += 1;
            }
        }
    } else {
        for player in 0..4 {
            let pane_index = get_tbl_8062ba30(player as i32) as usize;
            let source = ptr_at(this + pane_index * 4 + 0x380);
            let x = WmFloatCell::at(this + DMultiCourseSelect::OFFSET_UNK_4E0 + player * 4).value();
            let y = WmFloatCell::at(source + 0x30).value();
            let z = WmFloatCell::at(source + 0x34).value();
            let target = RecDMultiCourseSelectSetPlayerPosTarget::at(source);
            target.set_unk_2c(x);
            target.set_unk_30(y);
            target.set_unk_34(z);
        }
    }
}

/// Deleting destructor twin closing the `0x8062B4xx` block.
///
/// Byte-identical to its neighbour [`release_sub_object_8062b460`]; the `+0x70` interface is
/// not touched here, only the `+0x18` sub-object and the optional heap release.
///
/// # Original
/// - Ghidra: `FUN_8062b4c0` at `0x8062B4C0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062b4c0_FUN_8062b4c0.c`
///
/// # Arguments
/// * `this` - object to destroy, or `0`.
/// * `free` - release flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, for a positive `free`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object with a `0x18`-byte sub-object.
///
/// # Confidence
/// high - identical to [`destroy_member_then_free_when_flagged_806269a0`]; the class is `// unknown:`.
pub unsafe fn delete_sub_object_record_8062b4c0(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Inserts one ranking record into the ten-slot table at `+0x440`.
///
/// # Original
/// - Ghidra: `FUN_8062c770` at `0x8062c770` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c770_FUN_8062c770.c`
///
/// # Arguments
/// * `screen` - `dMultiCourseSelect_c` object; records start at `+0x440`.
/// * `record_word` - stored at record `+0x00`.
/// * `record_payload` - stored at record `+0x04`.
/// * `key` - 16-bit sort key stored at record `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks up to ten `0x10`-byte records and takes the first whose current `+0x08`
/// key (zero-extended) is `<= key`. It opens the slot with [`shift_ranking_records_up_8062c690`],
/// then writes the three fields. No record is touched when every key is larger.
///
/// # Safety
/// `screen` must be a live select screen with the ten-slot table, and the
/// shifted index must stay in `0..=8` for [`shift_ranking_records_up_8062c690`].
///
/// # Confidence
/// high - the `0x10` stride, the ten-iteration `mtspr ctr` loop, the unsigned
/// `cmpl` against the `lhz` key, the `0x440`/`0x444`/`0x448` stores and the
/// halfword truncation of `key` are literal; the record layout matches
/// [`shift_ranking_records_up_8062c690`]. The `0x802DCD74`/`0x802DCDC0` prologue/epilogue are the
/// compiler save/restore thunks and are omitted.
pub unsafe fn d_multi_course_select_set_favorite_course(screen: usize, record_word: u32, record_payload: u32, key: u32) {
    let mut record = screen;
    let mut index = 0i32;
    while index < 10 {
        if RecDMultiCourseSelectSetFavoriteCourseRecord::at(record).unk_448() as u32 <= key {
            shift_ranking_records_up_8062c690(screen, index);
            let slot = screen + index as usize * 0x10;
            RecDMultiCourseSelectSetFavoriteCourseSlot::at(slot).set_unk_440(record_word);
            RecDMultiCourseSelectSetFavoriteCourseSlot::at(slot).set_unk_444(record_payload);
            RecDMultiCourseSelectSetFavoriteCourseSlot::at(slot).set_unk_448(key as u16);
            return;
        }
        record += 0x10;
        index += 1;
    }
}

/// Refreshes the four course-select entries from the saved progress words.
///
/// # Original
/// - Ghidra: `FUN_8062d120` at `0x8062d120` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062d120_FUN_8062d120.c`
///
/// # Arguments
/// * `screen` - select-screen object; per-entry fields at `+0x40C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of four entries, reads save word
/// `[0x80429F7C] + selector*4 + 0x3EC` (selectors `0,1,3,2` from
/// `0x807C7A00`) and writes it into the pane field selected by
/// `screen + index*4 + 0x40C` (indices `2,3,4,5` from `0x807C7AE0`) through
/// `0x800B3BE0(ptr, field, 0)`. Then runs the four-entry refresh
/// `0x8062C800(screen, 0, 0x14)`.
///
/// # Safety
/// The save singleton, `screen + 0x40C` and the `+0x2DC` entry objects consumed
/// by `0x8062C800` must be live.
///
/// # Confidence
/// medium - every offset, table address and the `0, 0x14` call arguments are
/// literal, and the two tables were read from the ELF (`[0,1,3,2]` and
/// `[2,3,4,5]`). Ghidra protects this function as `(void)` although `r3` is
/// consumed (`mr r27,r3`), so the single argument is recovered from the raw
/// words rather than from the export prototype.
pub unsafe fn d_multi_course_select_finalize_state_disp_wait(screen: usize) {
    let save = platform::read_u32(0x8042_9F7C) as usize;
    let mut index = 0usize;
    while index < 4 {
        let selector = platform::read_i32(crate::platform::rel(TBL_807C7A00) + index * 4) as usize;
        // observed 0x8062d168: `lwzx r0,r31,r0` indexes the pane table with the
        // selector word, not with the loop counter.
        let pane = platform::read_i32(crate::platform::rel(TBL_807C7AE0) + selector * 4) as usize;
        let mut value = crate::platform::GuestLocal::new( WmWordCell::at(save + DInfo::OFFSET_UNK_3EC + selector * 4).value());
        let field = WmWordCell::at(screen + RecDMultiCourseSelectFinalizeStateDispWaitScreen::OFFSET_UNK_40C + pane * 4).value();
        // unknown: 0x800B3BE0 binds the progress word to the entry field.
        crate::platform::in_frame(0x800B_3BE0, || crate::game::stage::count_decimal_digits_and_dispatch((value.as_mut_ptr() as *mut u32) as usize, field, 0));
        index += 1;
    }
    // unknown: 0x8062C800 re-reads the four entries; it has no Rust body yet.
    abi_call3!(crate::platform::rel(0x8062_C800), screen, 0, 0x14);
}

/// Copies five floats from each active row's pane into its transform slot.
///
/// # Original
/// - Ghidra: `FUN_8062c270` at `0x8062C270` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c270_FUN_8062c270.c`
/// - Raw words: `li r0,20` + `mtspr ctr,r0`; `addi r3,r3,4` at the loop tail;
///   per iteration `lwz r4,0x2dc(r3)`, `lbz r0,0x291(r4)`, `lwz r30,0x3b0(r3)`,
///   `lwz r29,0x244(r4)`; the live `stfs` are `f(src+0x90)->dst+0x2c`,
///   `f(src+0xa0)->dst+0x30`, `f(0x807C7AD8)->dst+0x34`, `f(src+0x84)->dst+0x44`,
///   `f(src+0x98)->dst+0x48` (the other stack spills are dead).
///
/// # Arguments
/// * `this` - select screen; twenty pane pointers at `+0x2DC` (stride `4`),
///   source slot `+0x3B0` per iteration and pane `+0x244` destination.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the twenty entries whose pane `+0x291` byte is set, writes five
/// floats into the pane's `+0x244` object.
///
/// # Safety
/// All twenty entries and the referenced panes must be live.
///
/// # Confidence
/// high - the `0x14` counter, the `+4` stride, the `+0x291` guard and all live
/// `stfs` destinations are literal; `0x807C7AD8` is `0.0f32` in the REL.
pub unsafe fn copy_row_pane_transforms_8062c270(this: usize) {
    let mut base = this;
    for _ in 0..20usize {
        let pane = RecCopyRowPaneTransformsBase::at(base).unk_2dc() as usize;
        if Rec8062c270Pane::at(pane).unk_291() != 0 {
            let source = RecCopyRowPaneTransformsBase::at(base).unk_3b0() as usize;
            let target = Rec8062c270Pane::at(pane).unk_244() as usize;
            Rec8062c270Target::at(target).set_unk_2c(RecCopyRowPaneTransformsSource::at(source).unk_90());
            Rec8062c270Target::at(target).set_unk_30(RecCopyRowPaneTransformsSource::at(source).unk_a0());
            Rec8062c270Target::at(target).set_unk_34(platform::read_f32(crate::platform::rel(0x807C_7AD8)));
            Rec8062c270Target::at(target).set_unk_44(RecCopyRowPaneTransformsSource::at(source).unk_84());
            Rec8062c270Target::at(target).set_unk_48(RecCopyRowPaneTransformsSource::at(source).unk_98());
        }
        base += 4;
    }
}

/// Refreshes the per-row course labels between two row indices.
///
/// # Original
/// - Ghidra: `FUN_8062c800` at `0x8062C800` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062c800_FUN_8062c800.c`
/// - Raw words: `mr r26,r3` / `mr r29,r4` / `mr r27,r5`;
///   `rlwinm r0,r4,2,0,29` + `add r31,r3,r0`; `cmp r29,r27` + `bc 12,0` is the
///   `while position < end` test; `stw r0,0x2a0(r4)` with `lwz r0,0x500(r26)`;
///   `bl 0x8062ED90(this,&b,&c,slot)`; `cmpli r0,0xa` on the first byte;
///   the ten-try loop `bl 0x8062ED70(this,b,j)` compared with `cmpl` against the
///   second byte; `stw r0,0x2ac` / `stw r0,0x2b0`.
///
/// # Arguments
/// * `this` - select screen; per-row `+0x2DC` pointers and the mode word `+0x500`.
/// * `start` - first row index; the pointer array is indexed from it.
/// * `end` - exclusive stop row index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every row in `start..end` it writes the mode word into the row's `+0x2A0`,
/// resolves the pair `(page, column)` through [`d_multi_course_select_get_content_course_no`] and, unless the
/// page is `10`, maps the column through [`get_tbl_8062ed70`]; both bytes are then
/// stored as words at `+0x2AC`/`+0x2B0`.
///
/// # Safety
/// `this`, the `+0x2DC` entries and the `+0x500` mode must be live.
///
/// # Confidence
/// high - the `(row*4)` pointer stride, the signed `blt` loop test, the
/// `10`/`0xA` comparisons and both word stores are literal; the two locals are
/// the `r1+9`/`r1+8` byte outputs of `0x8062ED90`.
pub unsafe fn d_multi_course_select_set_content_course_no(this: usize, start: i32, end: i32) {
    let select = DMultiCourseSelect::at(this);
    let mut base = this.wrapping_add((start as u32).wrapping_mul(4) as usize);
    let mut position = start;
    let mut slot = 0u32;
    while position < end {
        let entry = RecDMultiCourseSelectSetContentCourseNoBase::at(base).unk_2dc() as usize;
        RecDMultiCourseSelectSetContentCourseNoEntry::at(entry).set_unk_2a0(select.unk_500() as u32);

        let mut page = crate::platform::GuestLocal::<u8>::new( 0u8);
        let mut column = crate::platform::GuestLocal::<u8>::new( 0u8);
        crate::platform::in_frame(crate::platform::rel(0x8062_ED90u32), || d_multi_course_select_get_content_course_no(
            this,
            (page.as_mut_ptr() as *mut u8) as usize,
            (column.as_mut_ptr() as *mut u8) as usize,
            slot,
        ));
        if *page != 10 {
            let mut candidate = 0i32;
            while candidate < 10 {
                let value = get_tbl_8062ed70(this, *page as i32, candidate);
                if value as u32 == *column as u32 {
                    *column = candidate as u8;
                    break;
                }
                candidate += 1;
            }
        }

        slot += 1;
        position += 1;
        RecDMultiCourseSelectSetContentCourseNoEntry::at(entry).set_unk_2ac(*page as u32);
        RecDMultiCourseSelectSetContentCourseNoEntry::at(entry).set_unk_2b0(*column as u32);
        base += 4;
    }
}

/// Records the current course page and stores its resolved label bytes.
///
/// # Original
/// - Ghidra: `FUN_8062ea90` at `0x8062EA90` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062ea90_FUN_8062ea90.c`
/// - Raw words: `lwz r5,0xFFFF9F7C(r4)` then `stw r0,0x3e4(r5)` /
///   `stw r0,0x3e8(r5)` from `+0x500`/`+0x4F4`; `cmpi r0,0xa`; the pair
///   `bl 0x8062ED90(r3,r1+9,r1+8,r6)`; `mulli r3,r4,10` + `add` + `rlwinm
///   r3,r0,3,0,28`; `rlwinm. r0,r0,0,25,25` (mask `0x40`) selects `+0x770` vs
///   `+0x400`; `li r0,1` + `stb r0,0x50f(r31)`.
///
/// # Arguments
/// * `this` - select screen; page `+0x500`, row `+0x4F4` and latch `+0x50F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mirrors page/row into the `0x80429F7C` singleton (`+0x3E4`/`+0x3E8`) and,
/// when the page is `10`, stores the resolved pair into the `+0x770`/`+0x400`
/// table of that singleton, selected by bit `0x40` of `0x80429F80`. Finally
/// sets the `+0x50F` latch.
///
/// # Safety
/// `this` and the singleton must be live.
///
/// # Confidence
/// high - the two field loads, the `10` test, the `row*10` index, the `*8` stride
/// and the `0x40` mask are literal.
pub unsafe fn d_multi_course_select_initialize_state_next_scene_wait(this: usize) {
    let select = DMultiCourseSelect::at(this);
    let save = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(save);
    info.set_unk_3e4((select.unk_500() as u32) as i32);
    info.set_unk_3e8((select.unk_4f4() as u32) as i32);

    if select.unk_500() == 10 {
        let mut page = crate::platform::GuestLocal::<u8>::new( 0u8);
        let mut column = crate::platform::GuestLocal::<u8>::new( 0u8);
        crate::platform::in_frame(crate::platform::rel(0x8062_ED90u32), || d_multi_course_select_get_content_course_no(
            this,
            (page.as_mut_ptr() as *mut u8) as usize,
            (column.as_mut_ptr() as *mut u8) as usize,
            select.unk_4f4() as u32,
        ));
        let index = select.unk_4f4() + select.unk_500() * 10;
        let offset = (index as u32).wrapping_mul(8) as usize;
        if platform::read_u32(0x8042_9F80) & 0x40 == 0 {
            WmByteCell::at(save + DInfo::OFFSET_UNK_770 + offset).set_value(*page);
            WmByteCell::at(save + DInfo::OFFSET_UNK_771 + offset).set_value(*column);
        } else {
            WmByteCell::at(save + DInfo::OFFSET_UNK_400 + offset).set_value(*page);
            WmByteCell::at(save + DInfo::OFFSET_UNK_401 + offset).set_value(*column);
        }
    }

    select.set_unk_50f(1);
}

/// Resolves the two label bytes for one course row.
///
/// # Original
/// - Ghidra: `FUN_8062ed90` at `0x8062ED90` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062ed90_FUN_8062ed90.c`
/// - Raw words: `lwz r31,0x500(r3)`; `cmpi r6,10` + `bc 12,0` subtracts `10`
///   from indices `>= 10`; mode `0` doubles the index (`rlwinm r30,r30,1,0,30`)
///   and picks `0x807C7B6C`/`0x807C7B58` on bit `0x20` of `0x80429F80`
///   (`rlwinm. r0,r0,0,26,26`); mode `10` reads `lwz +0x440/+0x444` of
///   `this + index*0x10` and stores the low byte; otherwise
///   `bl 0x8062ED60(this,mode-1)` and `bl 0x8062ED70(this,mode-1,index)`.
///
/// # Arguments
/// * `this` - select screen, mode word at `+0x500`.
/// * `page` - destination address for the first byte.
/// * `column` - destination address for the second byte.
/// * `index` - row/course index, folded back into `0..10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte through each destination pointer; no global is modified.
///
/// # Safety
/// Both destinations must be writable and `this` live.
///
/// # Confidence
/// high - the three mode arms, the `10` fold, the `*2`/`*0x10` strides, the two
/// table bases and the `0x20` bit test are all literal.
pub unsafe fn d_multi_course_select_get_content_course_no(this: usize, page: usize, column: usize, index: u32) {
    let select = DMultiCourseSelect::at(this);
    let mode = select.unk_500();
    let mut index = index;
    if (index as i32) >= 10 {
        index -= 10;
    }
    if mode == 0 {
        let offset = index.wrapping_mul(2) as usize;
        if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
            platform::write_u8(page, platform::read_u8(crate::platform::rel(TBL_807C7B6C) + offset));
            platform::write_u8(column, platform::read_u8(crate::platform::rel(TBL_807C7B6D) + offset));
        } else {
            platform::write_u8(page, platform::read_u8(crate::platform::rel(TBL_807C7B58) + offset));
            platform::write_u8(column, platform::read_u8(crate::platform::rel(TBL_807C7B59) + offset));
        }
    } else if mode == 10 {
        let record = this + index.wrapping_mul(0x10) as usize;
        platform::write_u8(page, RecDMultiCourseSelectGetContentCourseNoRecord::at(record).unk_440() as u8);
        platform::write_u8(column, RecDMultiCourseSelectGetContentCourseNoRecord::at(record).unk_444() as u8);
    } else {
        platform::write_u8(page, get_tbl_8062ed60(this, mode.wrapping_sub(1)));
        platform::write_u8(
            column,
            get_tbl_8062ed70(this, mode.wrapping_sub(1), index as i32),
        );
    }
}

/// Steps the current selection through the eleven coin slots of the save board.
///
/// # Original
/// - Ghidra: `FUN_8062bcf0` at `0x8062BCF0` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8062bcf0_FUN_8062bcf0.c`
/// - Raw words: signed `cmpi ...,4,r4,0` dispatch; the `mtspr ctr` search loops
///   over `this + index + 0x515`; `subfic r0,r5,11` for the forward pass; the
///   two terminal stores `stw ...,0x43C` and `stw ...,0x500`.
///
/// # Arguments
/// * `this` - coin/date owner; selected index at `+0x500`, slot count at
///   `+0x504`, slot-occupied bytes at `+0x516..+0x520`, state word at `+0x43C`.
/// * `direction` - negative scans backwards, non-negative forwards.
///
/// # Returns
/// `1` when the selection moved (or wrapped), `0` when it did not and the
/// direction word was not set.
///
/// # Side effects
/// May write `+0x500` and `+0x43C` (`1` forward, `2` backward).
///
/// # Safety
/// `this + 0x515` must be readable for eleven bytes and the two word fields
/// writable.
///
/// # Confidence
/// high - both search loops, the `10`/`11` sentinels, the `subfic` count and
/// every branch polarity were checked against the raw words (`bc 4,0` is
/// "branch if not less").
pub unsafe fn step_selection_through_coin_slots_8062bcf0(this: usize, direction: i32) -> bool {
    let select = DMultiCourseSelect::at(this);
    let mut index = select.unk_500();
    if direction < 0 {
        let mut remaining = index;
        if index == 0 {
            if select.unk_504() < 2 {
                return false;
            }
            select.set_unk_500(10);
            select.set_unk_43c(2);
            return true;
        }
        loop {
            index -= 1;
            if WmByteCell::at(this + DMultiCourseSelect::OFFSET_UNK_515 + index as usize).value() != 0 {
                break;
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
        if index < 0 {
            if select.unk_504() < 2 {
                return false;
            }
            index = 10;
        }
        select.set_unk_43c(2);
    } else {
        if index == 10 {
            if select.unk_504() < 2 {
                return false;
            }
            select.set_unk_500(0);
            select.set_unk_43c(1);
            return true;
        }
        let mut remaining = 11 - index;
        if index < 11 {
            loop {
                index += 1;
                if WmByteCell::at(this + DMultiCourseSelect::OFFSET_UNK_515 + index as usize).value() != 0 {
                    break;
                }
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        if index > 10 {
            if select.unk_504() < 2 {
                return false;
            }
            index = 0;
        }
        select.set_unk_43c(1);
    }
    select.set_unk_500(index);
    true
}

/// Marks all twenty coin panes hidden and enters the layout's idle state.
///
/// # Original
/// - Ghidra: `FUN_8062cff0` at `0x8062CFF0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8062cff0_FUN_8062cff0.c`
/// - Raw words: `lbz r0,0x50d(r3)` gate; twenty `lwz r5,0x2DC..0x328` +
///   `stb 1,0x291` pairs; `lwz r0,-0x6080(r4)` with `rlwinm rc,0,25,25`
///   (`& 0x40`); `lwz r12,0x32C(r31)` + `lwz r12,0x18(r12)`.
///
/// # Arguments
/// * `this` - owner; active flag `+0x50D`, pane pointer array at
///   `+0x2DC..+0x328`, state flag bytes `+0x50F..+0x511`, interface object at
///   `+0x32C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x291 = 1` on each of the twenty panes, optionally calls
/// `0x8062C0B0`, runs [`copy_course_slot_availability_8062c5f0`], clears the three flag bytes and
/// dispatches `0x80825FC8` through the `+0x32C` vtable slot `+0x18`.
///
/// # Safety
/// Every `+0x2DC..+0x328` word must point at a writable pane and the `+0x32C`
/// object must have a valid vtable.
///
/// # Confidence
/// high - the twenty unrolled pane pointers, the global `0x80429F80` bit `6`
/// test and the slot `+0x18` call target are all literal; `+0x50D` is the only
/// gate.
pub unsafe fn d_multi_course_select_execute_state_disp_wait(this: usize) {
    let select = DMultiCourseSelect::at(this);
    if select.unk_50d() == 0 {
        return;
    }
    for slot in 0..20usize {
        let pane = WmWordCell::at(this + DMultiCourseSelect::OFFSET_UNK_2DC + slot * 4).value() as usize;
        RecDMultiCourseSelectExecuteStateDispWaitPane::at(pane).set_unk_291(1);
    }
    if platform::read_u32(0x8042_9F80) & 0x40 != 0 {
        platform::call1(crate::platform::rel(0x8062_C0B0), this as u32);
    }
    copy_course_slot_availability_8062c5f0(this);
    select.set_unk_50f(0);
    select.set_unk_510(0);
    select.set_unk_511(0);
    let set_state = ptr_at(ptr_at(this + 0x32C) + 0x18);
    abi_call2!(set_state, this + 0x32C, crate::platform::rel(0x8082_5FC8u32));
}


/// Registers the eighteen `dMultiCourseSelect_c` state descriptors.
///
/// The multi-course select screen uses `DispWait`, the open/clear/arrow
/// animations, the world-select hand-off, the page scroll and the pause
/// and exit states (`keyWait` is lower-case in the original string). All
/// use the shared state vtable `0x807DCCC0` and the destructor
/// [`destroy_screen_state_object_8062fdd0`].
///
/// # Original
/// `FUN_8062f050`, `0x8062F050`, 3,456 bytes,
/// `work/ghidra/rel-d_basesNP/export/8062f050_FUN_8062f050.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 18 0x30-byte descriptors from `0x80825F88` through
/// `0x808263C8` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all eighteen state strings, the parameter blocks and the
/// shared vtable are explicit.
pub unsafe fn register_screen_state_descriptors_8062f050() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_5F88),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_DISPWAIT), // dMultiCourseSelect_c::StateID_DispWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C6B0),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_5F78),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5FC8),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_OPENANIMEENDWAIT), // dMultiCourseSelect_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C6D4),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_5FB8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6008),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_CLEARWAKUANIMEENDWAIT), // dMultiCourseSelect_c::StateID_ClearWaKuAnimeEndWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C6F8),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_5FF8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6048),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_ARROWONSTAGEEXITANIMEENDWAIT), // dMultiCourseSelect_c::StateID_ArrowOnStageExitAnimeEndWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C71C),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6038),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6088),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_CHANGEANIMEENDWAIT), // dMultiCourseSelect_c::StateID_ChangeAnimeEndWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C740),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6078),
    );
    register_state_desc(
        crate::platform::rel(0x8082_60C8),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_KEYWAIT), // dMultiCourseSelect_c::StateID_keyWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C764),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_60B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6108),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_SUCCESSIONKEYWAIT), // dMultiCourseSelect_c::StateID_SuccessionKeyWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C788),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_60F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6148),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_WORLDSELECTBEFOREBUTTONRETURN), // dMultiCourseSelect_c::StateID_WorldSelectBeforeButtonReturn
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C7AC),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6138),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6188),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_WORLDSELECT), // dMultiCourseSelect_c::StateID_WorldSelect
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C7D0),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6178),
    );
    register_state_desc(
        crate::platform::rel(0x8082_61C8),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_SUCCESSIONWORLDSELECT), // dMultiCourseSelect_c::StateID_SuccessionWorldSelect
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C7F4),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_61B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6208),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_CROSSMARKTORETURNARROW), // dMultiCourseSelect_c::StateID_CrossMarkToReturnArrow
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C818),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_61F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6248),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_WORLDSELECTARROWANIMEENDWAIT), // dMultiCourseSelect_c::StateID_WorldSelectArrowAnimeEndWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C83C),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6238),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6288),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_NEXTPAGEBEFOREBUTTONRETURN), // dMultiCourseSelect_c::StateID_NextPageBeforeButtonReturn
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C860),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6278),
    );
    register_state_desc(
        crate::platform::rel(0x8082_62C8),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_NEXTPAGESCROLL), // dMultiCourseSelect_c::StateID_NextPageScroll
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C884),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_62B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6308),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_HITANIMEENDWAIT), // dMultiCourseSelect_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C8A8),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_62F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6348),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_EXITANIMEENDWAIT), // dMultiCourseSelect_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C8CC),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6338),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6388),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_NEXTSCENEWAIT), // dMultiCourseSelect_c::StateID_NextSceneWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C8F0),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_6378),
    );
    register_state_desc(
        crate::platform::rel(0x8082_63C8),
        crate::platform::rel(STR_DMULTICOURSESELECT_C_STATEID_PAUSEWAIT), // dMultiCourseSelect_c::StateID_PauseWait
        crate::platform::rel(0x807D_CCC0),
        crate::platform::rel(0x807D_C914),
        crate::platform::rel(0x8062_FDD0),
        crate::platform::rel(0x8082_63B8),
    );
}

/// Destroys one registered `dMultiCourseSelect_c` state object.
///
/// # Original
/// `FUN_8062fdd0`, `0x8062FDD0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8062fdd0_FUN_8062fdd0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_screen_state_object_8062fdd0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(S_STATE_ID_DT, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8062eff0` at `0x8062EFF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062eff0_FUN_8062eff0.c`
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
/// - Ghidra: `FUN_8062eff0` at `0x8062EFF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062eff0_FUN_8062eff0.c`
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
pub unsafe fn call_interface_slot_18_8062eff0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8062f020` at `0x8062F020` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062f020_FUN_8062f020.c`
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
/// - Ghidra: `FUN_8062f020` at `0x8062F020` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062f020_FUN_8062f020.c`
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
pub unsafe fn call_interface_slot_c_8062f020(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
