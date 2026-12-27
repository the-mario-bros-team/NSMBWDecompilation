//! `dHbm`: 23 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatG803504e0RegionTable, DatG80377c88SlotTable};
use crate::game::layouts::{RecDHbmManageDrawIcon};
use crate::game::layouts::{HbmContData, HbmForbidSystem, HbmMenuChild, HbmMenuOwner};
use crate::game::layouts::{DHbmManage, DResetManage, EGGCoreController};
use crate::game::worldmap::*;


/// Constructs the `HomeButton2` helper object.
///
/// # Original
/// - Ghidra: `FUN_80109350` at `0x80109350` (296 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109350_FUN_80109350.c`
///
/// # Arguments
/// * `object` - object base to initialise.
/// * `arg` - value stored at `+0x00` and forwarded to the `0x802B9270`
///   allocator; the export never names it.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Clears `+0x7C..+0x9C` and `+0x1D0..+0x1F0`, initialises the six embedded
/// resource records at `+0x04..+0x68`, the load record at `+0xA0` (`0x40`
/// bytes), the string block at `+0xE0` (`0x40` bytes) and the scratch block at
/// `+0x120` (`0xB0` bytes), then stores the `0x20`-byte allocation at `+0x84`.
///
/// # Safety
/// `object` must be writable for at least `0x1F4` bytes.
///
/// # Confidence
/// medium - every store and call is literal; the meaning of `arg` and of the
/// six `0x8008F140` records is inferred from the loader in [`d_hbm_manage_load`].
pub unsafe fn d_hbm_manage_construct(object: usize, arg: u32) -> usize {
    let hbm = DHbmManage::at(object);
    hbm.set_heap(arg);
    for offset in [
        DHbmManage::OFFSET_ARC_REQUEST,
        DHbmManage::OFFSET_SPEAKER_REQUEST,
        DHbmManage::OFFSET_MESSAGE_REQUEST,
        DHbmManage::OFFSET_CONFIG_REQUEST,
        DHbmManage::OFFSET_ICON_REQUEST,
        DHbmManage::OFFSET_SOUND_REQUEST,
    ] {
        platform::call1(FUN_8008F140, (object + offset) as u32);
    }
    let initial_timer = platform::read_u32(R2_5E00_ZERO);
    for offset in [
        DHbmManage::OFFSET_ICON_RESOURCE,
        DHbmManage::OFFSET_SOUND_DATA,
        DHbmManage::OFFSET_SOUND_BUFFER,
        DHbmManage::OFFSET_ARC_PATH,
        DHbmManage::OFFSET_SPEAKER_PATH,
        DHbmManage::OFFSET_MESSAGE_PATH,
        DHbmManage::OFFSET_CONFIG_PATH,
        DHbmManage::OFFSET_ICON_PATH,
        DHbmManage::OFFSET_SOUND_PATH,
    ] {
        DHbmManage::at(object).set_unk_0_by_1(offset, 0);
    }
    hbm.set_state(0);
    hbm.set_reset_request(0);
    hbm.set_forbid_flags(8);
    hbm.set_icon_start_tick(0);
    hbm.set_icon_alpha(f32::from_bits(initial_timer));
    hbm.set_open_callback(0);
    hbm.set_return_callback(0);
    hbm.set_reset_callback(0);
    hbm.set_saved_audio_state(0);
    crate::platform::in_frame(0x8010_9950, || d_hbm_manage_init_data_info(object));
    d_hbm_manage_init_controller_data(object);
    platform::call3(FUN_800046B4, hbm.idle_kpad_addr(), 0, 0xB0);
    crate::platform::in_frame(0x8010_9A50, || d_hbm_manage_set_region_layout_name(object));
    d_hbm_manage_set_spk_name_name(object);
    d_hbm_manage_set_msg_name(object);
    d_hbm_manage_set_config_name(object);
    d_hbm_manage_set_icon_name(object);
    d_hbm_manage_set_sound_name(object);
    let allocation = platform::call3(FUN_802B9270, 0x18700, arg, 0x20);
    hbm.set_sound_buffer(allocation);
    object
}

/// Loads the six resources and starts the animation bank once all are present.
///
/// # Original
/// - Ghidra: `FUN_80109480` at `0x80109480` (468 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109480_FUN_80109480.c`
///
/// # Arguments
/// * `object` - helper object; `+0x00` is the arena tag, `+0x88`/`+0x8C`
////   `+0x90`/`+0x94`/`+0x98` are the five name strings.
///
/// # Returns
/// `1` when all six handles are non-zero and the animation bank was started,
/// `0` otherwise.
///
/// # Side effects
/// Up to six `0x8008F1B0` loads, one `0x8023A010` render-object build, then
/// `0x80174E10`, `0x801750E0`, `0x80174FD0`, `0x801750A0`, `0x80175040` and
/// the `+0x1D0` state store.
///
/// # Safety
/// `object` and the name strings it points at must be readable.
///
/// # Confidence
/// medium - the handles and the guard are literal; the `+0x1F` slot is the only
/// one that goes through the render-object builder, so its role is inferred.
pub unsafe fn d_hbm_manage_load(object: usize) -> u32 {
    let hbm = DHbmManage::at(object);
    if hbm.info_arc() == 0 {
        hbm.set_info_arc(
            platform::call4(
                FUN_8008F1B0,
                hbm.arc_request_addr(),
                hbm.arc_path(),
                0,
                hbm.heap(),
            ),
        );
    }
    if hbm.info_speaker_data() == 0 {
        hbm.set_info_speaker_data(
            platform::call4(
                FUN_8008F1B0,
                hbm.speaker_request_addr(),
                hbm.speaker_path(),
                0,
                hbm.heap(),
            ),
        );
    }
    if hbm.info_message_data() == 0 {
        hbm.set_info_message_data(
            platform::call4(
                FUN_8008F1B0,
                hbm.message_request_addr(),
                hbm.message_path(),
                0,
                hbm.heap(),
            ),
        );
    }
    if hbm.info_config_data() == 0 {
        hbm.set_info_config_data(
            platform::call4(
                FUN_8008F1B0,
                (object + DHbmManage::OFFSET_CONFIG_REQUEST) as u32,
                hbm.config_path(),
                0,
                hbm.heap(),
            ),
        );
        hbm.set_info_config_size(hbm.config_file_size());
    }
    if hbm.icon_resource() == 0 {
        let loaded = platform::call4(
            FUN_8008F1B0,
            hbm.icon_request_addr(),
            hbm.icon_path(),
            0,
            hbm.heap(),
        );
        if loaded != 0 {
            let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
            record[0] = loaded;
            let handle = platform::call2(FUN_8023A010, record.as_mut_ptr() as u32, 0);
            hbm.set_icon_resource(handle);
            platform::call1(FUN_8023ECE0, (object + DHbmManage::OFFSET_ICON_RESOURCE) as u32);
        }
    }
    if hbm.sound_data() == 0 {
        hbm.set_sound_data(
            platform::call4(
                FUN_8008F1B0,
                hbm.sound_request_addr(),
                hbm.sound_path(),
                0,
                hbm.heap(),
            ),
        );
    }
    let mut ready = false;
    if hbm.info_arc() != 0
        && hbm.info_speaker_data() != 0
        && hbm.info_message_data() != 0
        && hbm.info_config_data() != 0
        && hbm.icon_resource() != 0
        && hbm.sound_data() != 0
    {
        ready = true;
    }
    if ready {
        platform::call1(FUN_80174E10, (object + DHbmManage::OFFSET_INFO_ARC) as u32);
        platform::call3(
            FUN_801750E0,
            hbm.sound_data(),
            hbm.sound_buffer(),
            0x18700,
        );
        platform::call1(FUN_80174FD0, 1);
        platform::call1(FUN_801750A0, 0);
        platform::call3(
            FUN_80175040,
            platform::read_u8(SDA_53D8_MODE_A) as u32,
            platform::read_u8(SDA_53D7_MODE_B) as u32,
            platform::read_u8(SDA_53D6_MODE_C) as u32,
        );
        hbm.set_state(1);
    }
    if ready {
        1
    } else {
        0
    }
}

/// Advances the three-state load machine and runs the fade timer.
///
/// # Original
/// - Ghidra: `FUN_80109660` at `0x80109660` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109660_FUN_80109660.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D0` is the state, `+0x1D8` the flag word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State `3` runs [`d_hbm_manage_menu_init`]; state `1` runs [`d_hbm_manage_forbid_calc`],
/// [`d_hbm_manage_check_begin`], then [`d_hbm_manage_icon_clear`]/[`d_hbm_manage_icon_init`] depending on the
/// `+0x1D8` bits; state `2` waits for `0x80107850` and then runs
/// [`d_hbm_manage_set_cont_data`] and [`d_hbm_manage_menu_calc`]. [`d_hbm_manage_icon_calc`] always runs last.
///
/// # Safety
/// `object` must stay live across the called handlers.
///
/// # Confidence
/// medium - the state ladder is literal; `0x80109C00` is printed `void` while
/// its `r3` is used as a boolean, and `0x80109B20`/`0x80109C80` are printed
/// without the actor argument they still receive in `r3`.
pub unsafe fn d_hbm_manage_calculate(object: usize) {
    let hbm = DHbmManage::at(object);
    if hbm.state() == 3 {
        crate::platform::in_frame(0x8010_9C80, || d_hbm_manage_menu_init(object));
    }
    if hbm.state() == 1 {
        crate::platform::in_frame(0x8010_A0F0, || d_hbm_manage_forbid_calc(object));
        if crate::platform::in_frame(0x8010_9C00, || d_hbm_manage_check_begin()) != 0 {
            let flags = hbm.forbid_flags();
            if flags == 0 {
                d_hbm_manage_icon_clear(object);
                hbm.set_state(3);
            } else if flags & 0xD == 0 {
                crate::platform::in_frame(0x8010_9E70, || d_hbm_manage_icon_init(object));
            }
        }
    }
    if hbm.state() == 2
        && platform::call1(FUN_80107850, platform::read_u32(SDA_53E8_LOAD_STATE)) == 0
    {
        crate::platform::in_frame(0x8010_9B20, || d_hbm_manage_set_cont_data(object as u32));
        crate::platform::in_frame(0x8010_9D10, || d_hbm_manage_menu_calc(object));
    }
    crate::platform::in_frame(0x8010_9EC0, || d_hbm_manage_icon_calc(object));
}

/// Submits one layout command block while the machine waits in state `2`.
///
/// # Original
/// - Ghidra: `FUN_80109730` at `0x80109730` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109730_FUN_80109730.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D0` must be `2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801092E0` with a five-word stack block whose first word is
/// `0xFFFFFFFF`, then `0x80109780` (untranslated, it builds its own stack
/// record) and `0x80174FA0`.
///
/// # Safety
/// `object` must be live while the three callees run.
///
/// # Confidence
/// high - the state guard, the block initialisation and the three calls are
/// literal.
pub unsafe fn d_hbm_manage_draw_menu(object: usize) {
    let hbm = DHbmManage::at(object);
    if hbm.state() == 2 {
        let mut command = crate::platform::GuestLocal::new( [0u32; 5]);
        command[0] = 0xFFFF_FFFF;
        platform::call1(FUN_801092E0, command.as_mut_ptr() as u32);
        platform::call0(FUN_80109780);
        platform::call0(FUN_80174FA0);
    }
}

/// Resets the `+0xA0` load block and seeds the region progress fraction.
///
/// # Original
/// - Ghidra: `FUN_80109950` at `0x80109950` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109950_FUN_80109950.c`
///
/// # Arguments
/// * `object` - helper object; `+0x00` is the arena tag and `+0xD4` receives
///   the region progress fraction.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0xA0..+0xDF`, allocates `0x80000` bytes with tag `*object`, stores
/// the handle at `+0xB0`, the `1.0f` word at `+0xD0`/`+0xD8`, `0x80000` at
/// `+0xCC`, clears the three `+0x1E4..+0x1EC` callbacks, and writes
/// `(current - 2^52) / (total - 2^52)` at `+0xD4`.
///
/// # Safety
/// `object` must be writable through `+0xDF` and the allocator must succeed.
///
/// # Confidence
/// medium - every store is literal; the region table layout (six halfwords per
/// entry at `0x803504E0`, selected by the `r13 - 0x4778` index) is inferred.
pub unsafe fn d_hbm_manage_init_data_info(object: usize) {
    let hbm = DHbmManage::at(object);
    platform::call3(FUN_800046B4, (object + DHbmManage::OFFSET_INFO_ARC) as u32, 0, 0x40);
    hbm.set_info_arc(0);
    hbm.set_info_speaker_data(0);
    hbm.set_info_message_data(0);
    hbm.set_info_config_data(0);
    let allocation = platform::call3(FUN_802B9270, 0x80000, hbm.heap(), 4);
    let one = platform::read_u32(R2_5DFC_ONE);
    hbm.set_info_work_mem(allocation);
    hbm.set_info_work_mem_size(0x80000);
    hbm.set_info_unk_3c(0);
    hbm.set_info_unk_14(0);
    hbm.set_open_callback(0);
    hbm.set_return_callback(0);
    hbm.set_reset_callback(0);
    hbm.set_info_unk_18(0);
    hbm.set_info_language(0);
    hbm.set_info_unk_20(0);
    hbm.set_info_unk_24(0);
    hbm.set_info_config_size(0);
    hbm.set_info_unk_30(one);
    // observed 0x801099F4: `mulli r5,r6,12` + `lhzx r0,r3,r5` - the region
    // index is scaled in 32 bits, so truncate before widening.
    let region = platform::read_i32(SDA_4778_REGION) as u32 as usize;
    let total = platform::read_u16(G_803504E0_REGION_TABLE) as u32;
    let current = DatG803504e0RegionTable::at(G_803504E0_REGION_TABLE).unk_0_by_c(region) as u32;
    hbm.set_info_unk_38(one);
    let fraction = (u32_as_double(current, R2_5DF8_TWO52) as f32)
        / (u32_as_double(total, R2_5DF8_TWO52) as f32);
    hbm.set_info_unk_34(fraction);
}

/// Copies one status word to `+0xBC` and posts the message-bank request.
///
/// # Original
/// - Ghidra: `FUN_80109a50` at `0x80109A50` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109a50_FUN_80109a50.c`
///
/// # Arguments
/// * `object` - helper object; the 4-byte bank index is stored at `+0xBC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x800B4610() & 0xFF` at `+0xBC`, calls
/// `0x802E16E8(0x80374950, 0x20, name, 4, 0x802F4AC8 + 5 * index)` and points
/// `+0x88` at the `0x80374950` record.
///
/// # Safety
/// The `0x80374950` record must be writable for `0x20` bytes.
///
/// # Confidence
/// medium - the call and the stores are literal; the `-0x7FD0B538` constant is
/// Ghidra's signed rendering of `0x802F4AC8`, and the five-byte stride is
/// inferred from the `* 4 + index` arithmetic.
pub unsafe fn d_hbm_manage_set_region_layout_name(object: usize) {
    let hbm = DHbmManage::at(object);
    let bank = call0_u32(FUN_800B4610) & 0xFF;
    hbm.set_info_language(bank);
    platform::call5(
        FUN_802E16E8,
        G_80374_950 as u32,
        0x20,
        STR_802F4B00_HOME_PATH as u32,
        4,
        bank * 4 + bank + TABLE_802F4AC8 as u32,
    );
    hbm.set_arc_path(G_80374_950 as u32);
}

/// Clears the `0x40`-byte scratch block at `+0xE0`.
///
/// # Original
/// - Ghidra: `FUN_80109a40` at `0x80109A40` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109a40_FUN_80109a40.c`
///
/// # Arguments
/// * `object` - helper object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x800046B4(object + 0xE0, 0, 0x40)`.
///
/// # Safety
/// `object + 0xE0` must be writable for `0x40` bytes.
///
/// # Confidence
/// high - the memset call is the whole body.
pub unsafe fn d_hbm_manage_init_controller_data(object: usize) {
    platform::call3(FUN_800046B4, DHbmManage::at(object).controller_data_addr(), 0, 0x40);
}

/// Stores the `HomeButton2_SpeakerSe.arc` name pointer at `+0x8C`.
///
/// # Original
/// - Ghidra: `FUN_80109ad0` at `0x80109AD0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109ad0_FUN_80109ad0.c`
///
/// # Arguments
/// * `object` - helper object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One pointer store.
///
/// # Safety
/// `object + 0x8C` must be writable.
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn d_hbm_manage_set_spk_name_name(object: usize) {
    DHbmManage::at(object).set_speaker_path(STR_80322230_SPEAKER_SE as u32);
}

/// Stores the `HomeButton2_home.csv` name pointer at `+0x90`.
///
/// # Original
/// - Ghidra: `FUN_80109ae0` at `0x80109AE0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109ae0_FUN_80109ae0.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn d_hbm_manage_set_msg_name(object: usize) {
    DHbmManage::at(object).set_message_path(STR_8032224C_HOME_CSV as u32);
}

/// Stores the `HomeButton2_config.txt` name pointer at `+0x94`.
///
/// # Original
/// - Ghidra: `FUN_80109af0` at `0x80109AF0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109af0_FUN_80109af0.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn d_hbm_manage_set_config_name(object: usize) {
    DHbmManage::at(object).set_config_path(STR_80322264_CONFIG_TXT as u32);
}

/// Stores the `HomeButton2_HomeBtnIcon.brtex` pointer at `+0x98`.
///
/// # Original
/// - Ghidra: `FUN_80109b00` at `0x80109B00` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109b00_FUN_80109b00.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn d_hbm_manage_set_icon_name(object: usize) {
    DHbmManage::at(object).set_icon_path(STR_8032227C_BTN_ICON as u32);
}

/// Stores the `HomeButton2_HomeButtonSe.arc` pointer at `+0x9C`.
///
/// # Original
/// - Ghidra: `FUN_80109b10` at `0x80109B10` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109b10_FUN_80109b10.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn d_hbm_manage_set_sound_name(object: usize) {
    DHbmManage::at(object).set_sound_path(STR_8032229C_BUTTON_SE as u32);
}

/// Refreshes the four status entries from the `0x80377C88` table.
///
/// # Original
/// - Ghidra: `FUN_80109b20` at `0x80109B20` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109b20_FUN_80109b20.c`
/// - Removed: the modelled `0x802DCD68` base query and the `0x802DCDB4`
///   epilogue call. They are the outlined `_savegpr_24`/`_restgpr_24` pair; the
///   base is the live `r3` parameter.
///
/// # Arguments
/// * `param_1` - the entry base (incoming `r3`); [`d_hbm_manage_calculate`] passes the
///   actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of four entries: queries `0x801E0F40`, writes `+0xEC` (state, `2`
/// folded to `0`) and `+0xE0` (target pointer), and copies `+0x38`/`+0x3C` to
/// `+0xE4`/`+0xE8` when the entry's `+0x76` byte is positive.
///
/// # Safety
/// The `0x80377C88` entries and the `param_1` base must be live.
///
/// # Confidence
/// medium - all offsets and the `-1` test are literal; the record layout is
/// inferred from the field accesses.
pub unsafe fn d_hbm_manage_set_cont_data(param_1: u32) {
    let base = param_1 as usize;
    for index in 0..4usize {
        // One `{kpad, x, y, device}` record of the controller data.
        let entry = base + DHbmManage::OFFSET_CONTROLLER_DATA + index * 0x10;
        let entry_view = HbmContData::at(entry);
        let mut state = crate::platform::GuestLocal::new( [0u32; 2]);
        let handle = platform::call2(FUN_801E0F40, index as u32, state.as_mut_ptr() as u32);
        entry_view.set_unk_c(if state[0] == 2 { 0 } else { state[0] });
        if handle == 0xFFFF_FFFF {
            entry_view.set_unk_0(0);
        } else {
            let slot = DatG80377c88SlotTable::at(G_80377C88_SLOT_TABLE).unk_0_by_4(index) as usize;
            if EGGCoreController::at(slot).status_count() < 1 {
                entry_view.set_unk_0(DHbmManage::at(base).idle_kpad_addr());
            } else {
                entry_view.set_unk_0(EGGCoreController::at(slot).status_addr());
                if EGGCoreController::at(slot).status_dpd_valid() as i8 > 0 {
                    entry_view.set_unk_4(EGGCoreController::at(slot).status_pos_x());
                    entry_view.set_unk_8(EGGCoreController::at(slot).status_pos_y());
                }
            }
        }
    }
}

/// Tells whether the HOME button (`0x8000`) is down on any of the four remotes,
/// which is the request to open the HOME Menu.
///
/// # Original
/// - Ghidra: `FUN_80109c00` at `0x80109C00` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109c00_FUN_80109c00.c`
/// - Removed: the modelled `0x802DCD74` prologue call and the `0x802DCDC0`
///   epilogue call. They are the outlined `_savegpr_27`/`_restgpr_27` pair; the
///   accepted flag is returned directly.
///
/// # Arguments
/// * none - the export declares the function `void`, but its `r3` is used as a
///   boolean by [`d_hbm_manage_calculate`], so the value is returned here.
///
/// # Returns
/// `1` when one remote reports the button, `0` otherwise.
///
/// # Side effects
/// Runs the `+0x20` virtual slot of up to four `0x80377C88` entries.
///
/// # Safety
/// The table entries must hold valid vtables.
///
/// # Confidence
/// medium - the loop and the slot are literal; the return type is inferred
/// from the caller.
pub unsafe fn d_hbm_manage_check_begin() -> u32 {
    let mut requested = 0;
    for index in 0..4usize {
        let slot = DatG80377c88SlotTable::at(G_80377C88_SLOT_TABLE).unk_0_by_4(index) as usize;
        if vcall1(slot, 0x20, 0x8000) != 0 {
            requested = 1;
            break;
        }
    }
    requested
}

/// Shuts the helper down: releases the status entries and restores the pause
/// snapshot.
///
/// # Original
/// - Ghidra: `FUN_80109c80` at `0x80109C80` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109c80_FUN_80109c80.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1E4` holds an optional completion callback.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80174F30`, [`d_hbm_manage_stop_motor`], the `+0x1E4` callback, four
/// `0x801EE170(index)`, [`d_hbm_manage_icon_clear`], `0x80109260`, the `0x8016F660` 
//// `0x8016F640` snapshot pair, `0x801BE2F0(1)` and the `+0x1D0` state `2`.
///
/// # Safety
/// `object` and its callback must be live.
///
/// # Confidence
/// medium - the callback test is printed as a bare `code **` call; the order
/// and every argument are literal.
pub unsafe fn d_hbm_manage_menu_init(object: usize) {
    let hbm = DHbmManage::at(object);
    platform::call0(FUN_80174F30);
    let result = crate::platform::in_frame(0x8010_A030, || stop_motors_and_get_result());
    let callback = hbm.open_callback();
    if callback != 0 {
        platform::call1(callback as usize, result);
    }
    for index in 0..4u32 {
        platform::call1(FUN_801EE170, index);
    }
    d_hbm_manage_icon_clear(object);
    platform::call0(FUN_80109260);
    hbm.set_saved_audio_state(call0_u32(FUN_8016F660));
    platform::call1(FUN_8016F640, 0);
    platform::call1(FUN_801BE2F0, 1);
    hbm.set_state(2);
}

/// Runs one frame of the open HOME Menu and acts on its answer once it has one.
///
/// # Original
/// - Ghidra: `FUN_80109d10` at `0x80109D10` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109d10_FUN_80109d10.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D4` is a pending-request kind, `+0x1E8`
///   and `+0x1EC` are optional callbacks, `+0x1F0` the saved pause state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Polls `0x80174F60(object + 0xE0)`; on `0` runs the `+0x1E8` callback, on
/// `1`/`2` runs `0x80107F10` plus `0x80108380`/`0x80108390` and the `+0x1EC`
/// callback. Branch `2` also clears `+0x209` of the `0x8042A340` child when
/// the mode halfword is `0`. A pending `+0x1D4` runs `0x801083A0`/`0x801083B0`
/// and resets to `0`. Completion releases four entries, runs `0x801092A0`,
/// restores `0x8016F640(+0x1F0)` and sets state `1`.
///
/// # Safety
/// `object`, the attached records and the callbacks must be live.
///
/// # Confidence
/// medium - every branch and store is literal; the `+0x1D4` branch kinds and
/// the `+0x209` flag are not named by the export.
pub unsafe fn d_hbm_manage_menu_calc(object: usize) {
    let hbm = DHbmManage::at(object);
    platform::call0(FUN_80175140);
    let progress = platform::call1(FUN_80174F60, hbm.controller_data_addr()) as i32;
    if progress < 0 {
        return;
    }
    let mut completed = false;
    if hbm.reset_request() == 0 {
        if progress == 0 {
            completed = true;
            let callback = hbm.return_callback();
            if callback != 0 {
                platform::call1(callback as usize, 0);
            }
        } else if progress == 1 {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_80108380, hbm);
            completed = true;
            let callback = DHbmManage::at(object).reset_callback();
            if callback != 0 {
                platform::call1(callback as usize, hbm);
            }
        } else if progress == 2 {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_80108390, hbm);
            completed = true;
            let callback = DHbmManage::at(object).reset_callback();
            if callback != 0 {
                platform::call1(callback as usize, hbm);
            }
            if platform::read_u16(SDA_6F4E_MODE) == 0 {
                let owner = platform::read_u32(SDA_5340_OBJECT) as usize;
                let owner_view = HbmMenuOwner::at(owner);
                let child = owner_view.child() as usize;
                let child_view = HbmMenuChild::at(child);
                if child != 0 && child_view.unk_209() != 0 {
                    child_view.set_unk_209(0);
                }
            }
        }
    } else {
        if hbm.reset_request() == 1 {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_801083A0, hbm);
        } else {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_801083B0, hbm);
        }
        hbm.set_reset_request(0);
        completed = true;
    }
    if completed {
        for index in 0..4u32 {
            platform::call1(FUN_801EE150, index);
        }
        platform::call0(FUN_801092A0);
        platform::call1(FUN_8016F640, hbm.saved_audio_state());
        hbm.set_state(1);
    }
}

/// Starts the fade timer when it is idle.
///
/// # Original
/// - Ghidra: `FUN_80109e70` at `0x80109E70` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109e70_FUN_80109e70.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1DC` is the start tick, `+0x1E0` the
///   current fade value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x1DC` is `0`, stores `0x801B5FA0()` there and copies the `0.0f`
/// constant at `r2 - 0x5E00` into `+0x1E0`.
///
/// # Safety
/// `object` must be writable.
///
/// # Confidence
/// high - the guard, the timer read and the constant store are literal.
pub unsafe fn d_hbm_manage_icon_init(object: usize) {
    let hbm = DHbmManage::at(object);
    if hbm.icon_start_tick() == 0 {
        hbm.set_icon_start_tick(call0_u32(FUN_801B5FA0));
        hbm.set_icon_alpha(f32::from_bits(platform::read_u32(R2_5E00_ZERO)));
    }
}

/// Advances the fade value from the elapsed tick count.
///
/// # Original
/// - Ghidra: `FUN_80109ec0` at `0x80109EC0` (328 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109ec0_FUN_80109ec0.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1DC` start tick, `+0x1E0` current value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts `(now - start) / (bus_clock / 4000)` to a float, then walks the
/// piecewise curve `250 -> 1250 -> 1500` (see the four `r2` constants):
/// below `250` the value is `0.004 * t`; `1250..1500` clamps to `1.0f`; the
/// middle band interpolates and clamps to `0..=1`. When the curve ends (or the
/// timer is already past the first step) the timer is reset through
/// [`d_hbm_manage_icon_clear`].
///
/// # Safety
/// `object` must be live; `0x800000F8` must hold a non-zero bus clock.
///
/// # Confidence
/// medium - the branch ladder and the clamps are literal; the constant roles
/// are read from `main.elf`, and the curve is described rather than named.
pub unsafe fn d_hbm_manage_icon_calc(object: usize) {
    let hbm = DHbmManage::at(object);
    if hbm.icon_start_tick() == 0 {
        return;
    }
    let now = call0_u32(FUN_801B5FA0);
    let elapsed = now.wrapping_sub(hbm.icon_start_tick());
    let ticks = elapsed.checked_div(platform::read_u32(BUS_CLOCK_HZ) / 4000).unwrap_or(0);
    let zero = read_f32(R2_5E00_ZERO);
    let one = read_f32(R2_5DFC_ONE);
    let step_time = u32_as_double(ticks, R2_5DF8_TWO52) as f32;
    let mut finished = false;
    if zero <= step_time {
        if read_f32(R2_5DCC_250) <= step_time {
            if read_f32(R2_5DC4_1250) <= step_time {
                if read_f32(R2_5DC0_1500) <= step_time {
                    finished = true;
                } else {
                    let value = one - read_f32(R2_5DC8_0_004) * (step_time - read_f32(R2_5DC4_1250));
                    hbm.set_icon_alpha(value);
                    let mut clamped = zero;
                    if zero <= value {
                        clamped = value;
                        if one < value {
                            clamped = one;
                        }
                    }
                    hbm.set_icon_alpha(clamped);
                }
            } else {
                hbm.set_icon_alpha(one);
            }
        } else {
            let value = read_f32(R2_5DC8_0_004) * step_time;
            hbm.set_icon_alpha(value);
            let mut clamped = zero;
            if zero <= value {
                clamped = value;
                if one < value {
                    clamped = one;
                }
            }
            hbm.set_icon_alpha(clamped);
        }
    } else {
        finished = true;
    }
    if finished {
        d_hbm_manage_icon_clear(object);
    }
}

/// Stops the fade timer and restores the `0.0f` start value.
///
/// # Original
/// - Ghidra: `FUN_8010a010` at `0x8010A010` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a010_FUN_8010a010.c`
///
/// # Arguments
/// * `object` - helper object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x1DC` and stores the `0.0f` word at `+0x1E0`.
///
/// # Safety
/// `object` must be writable.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn d_hbm_manage_icon_clear(object: usize) {
    let hbm = DHbmManage::at(object);
    hbm.set_icon_start_tick(0);
    hbm.set_icon_alpha(f32::from_bits(platform::read_u32(R2_5E00_ZERO)));
}

/// HOME Menu: stops the rumble of all four remotes.
///
/// # Original
/// - Ghidra: `FUN_8010a030` at `0x8010A030` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a030_FUN_8010a030.c`
///
/// # Arguments
/// * none.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `0x802BC9C0` calls, one per `0x80377C88` entry.
///
/// # Safety
/// The table entries must be valid pointers or `0`.
///
/// # Confidence
/// high - the loop and the call are literal.
pub unsafe fn d_hbm_manage_stop_motor() {
    stop_motors_and_get_result();
}

// The menu-open callback receives the last motor call's r3.
unsafe fn stop_motors_and_get_result() -> u32 {
    let mut result = 0;
    for index in 0..4usize {
        result = platform::call1(
            FUN_802BC9C0,
            DatG80377c88SlotTable::at(G_80377C88_SLOT_TABLE).unk_0_by_4(index),
        );
    }
    result
}

/// Rebuilds the `+0x1D8` flag word from the system state, the load step, the
/// mode halfword and the manager slot.
///
/// # Original
/// - Ghidra: `FUN_8010a0f0` at `0x8010A0F0` (460 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a0f0_FUN_8010a0f0.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D8` is the flag word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets or clears `+0x1D8` bit `0x1` (system `+0x74 == 0` and `+0x78` in
/// `{1, 5}`), bit `0x2` (`0x80107850` result), bit `0x4` (`0x80107F10`
/// object's `+0xC`/`+0x8` in `{1, 5}`), bit `0x10` (the `0x8042A440` `+0x10`
/// slot returning something other than `1`) and bit `0x80` (mode halfword `6`,
/// or mode `7` with `0x80315B98` set).
///
/// # Safety
/// The `r13` pointers and the manager vtable must be live.
///
/// # Confidence
/// medium - the masks and the `countLeadingZeros` tests are literal; the two
/// system words and the manager slot are unnamed in the export.
pub unsafe fn d_hbm_manage_forbid_calc(object: usize) {
    let system = platform::read_u32(SDA_56C8_SYSTEM) as usize;
    let system_view = HbmForbidSystem::at(system);
    let mut active = false;
    if system_view.unk_74() == 0 {
        let kind = system_view.unk_78();
        if kind == 1 || kind == 5 {
            active = true;
        }
    }
    update_state_bit(object, DHbmManage::OFFSET_FORBID_FLAGS, 1, active);
    let step = platform::call1(FUN_80107850, platform::read_u32(SDA_53E8_LOAD_STATE));
    update_state_bit(object, DHbmManage::OFFSET_FORBID_FLAGS, 2, step != 0);
    let display = call0_u32(FUN_80107F10) as usize;
    let first = DResetManage::at(display).mode_pending();
    let second = DResetManage::at(display).mode();
    let visible = first == 1 || second == 1 || first == 5 || second == 5;
    update_state_bit(object, DHbmManage::OFFSET_FORBID_FLAGS, 4, visible);
    let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
    let slot_value = vcall0(manager, 0x10);
    update_state_bit(object, DHbmManage::OFFSET_FORBID_FLAGS, 0x10, slot_value != 1);
    let mode = platform::read_u16(SDA_6F4E_MODE);
    let mode7 = mode == 7 && platform::read_u32(G_80315B98_MODE7) != 0;
    update_state_bit(object, DHbmManage::OFFSET_FORBID_FLAGS, 0x80, mode == 6 || mode7);
}

/// Fills and submits a scratch render record.
///
/// # Original
/// - Ghidra: `FUN_80109780` at `0x80109780` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109780_FUN_80109780.c`
///
/// # Arguments
/// None; all state comes from the two SDA words at `r2-0x5DF0`/`r2-0x5DEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802D0CC0` and `0x802D0F40` on a `0x38`-byte stack record and
/// rewrites four of its fields.
///
/// # Safety
/// The scratch record and the two SDA words must be readable; `0x802D0CC0` and
/// `0x802D0F40` must accept one pointer.
///
/// # Confidence
/// medium - the record offsets are literal; the record's field roles are not
/// named by the export.
pub unsafe fn d_hbm_manage_draw_menu_setting() {
    let mut record = crate::platform::GuestLocal::new( [0u8; 0x38]);
    platform::call1(W103_FUN_802D0CC0, record.as_mut_ptr() as u32);
    if platform::read_u32(record.as_ptr() as usize + 4) != 0 {
        platform::write_u32(record.as_ptr() as usize + 4, 0);
        let flags = platform::read_u16(record.as_ptr() as usize + 0x34);
        platform::write_u16(record.as_ptr() as usize + 0x34, flags | 1);
    }
    platform::write_u32(
        record.as_ptr() as usize + 0x18,
        platform::read_u32(W103_R2_5DF0),
    );
    platform::write_u32(
        record.as_ptr() as usize + 0x1C,
        platform::read_u32(W103_R2_5DEC),
    );
    platform::write_u32(record.as_ptr() as usize, 0);
    platform::call1(W103_FUN_802D0F40, record.as_mut_ptr() as u32);
}

/// Builds the actor's screen-space label quad and submits it.
///
/// In plain English: when the actor's fade value is above the one-pixel inset,
/// the helper builds a white, alpha-scaled rectangle, converts it to a
/// 12-float screen rectangle with `0x802D1850` and submits it through
/// `0x802C2F70`.
///
/// # Original
/// - Ghidra: `FUN_801097f0` at `0x801097F0` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801097f0_FUN_801097f0.c`
///
/// # Arguments
/// - `this`: actor with the fade value at `+0x1E0` and the descriptor word at
///   `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Constructs a `0x38`-byte layout record, rewrites its `+0x00`, `+0x04`,
/// `+0x18`, `+0x1C` and `+0x34` fields, fills a 12-float rectangle and calls
/// four GX/draw entry points.
///
/// # Safety
/// `this` must be live for `0x1E4` bytes, and the GX state must be ready.
///
/// # Confidence
/// medium - every offset, call and arithmetic step is literal; the field roles
/// (`+0x1E0` fade, `+0x7C` descriptor) are inferred from the neighbouring draw
/// code. The export's partial store into the colour word keeps an incoming low
/// byte that the next store overwrites anyway, so the result is the single
/// `0xFFFFFF00 | alpha` value used here.
pub unsafe fn d_hbm_manage_draw_icon(this: usize) {
    let inset = read_f32(W103_R2_5E00);
    let fade = DHbmManage::at(this).icon_alpha();
    if inset < fade {
        let alpha = w100_call_f64(
            W100_FUN_802DCC4C,
            (read_f32(W111_R2_5DE8) * fade) as f64,
        ) as u8;
        // observed: the export builds 0xFFFFFF00 | byte and then replaces the
        // low byte, i.e. white with the truncated alpha.
        let colour = 0xFFFF_FF00 | alpha as u32;

        let mut descriptor = crate::platform::GuestLocal::at_frame(8, [0u32, 0, colour]);

        let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x50, [0u8; 0x38]);
        let rec = record.as_mut_ptr() as usize;
        let rec_view = RecDHbmManageDrawIcon::at(rec);
        platform::call1(W103_FUN_802D0CC0, rec as u32);
        if rec_view.unk_4() != 0 {
            rec_view.set_unk_4(0);
            let flags = rec_view.unk_34();
            rec_view.set_unk_34(flags | 1);
        }
        rec_view.set_unk_18(platform::read_u32(W103_R2_5DF0));
        rec_view.set_unk_1c(platform::read_u32(W103_R2_5DEC));
        rec_view.set_unk_0(0);
        platform::call1(W103_FUN_802D0F40, rec as u32);

        let (inset_x, inset_y) = if platform::read_i32(SDA_4778_REGION) == 1 {
            (read_f32(W111_R2_5DE4), read_f32(W111_R2_5DE0))
        } else {
            (read_f32(W111_R2_5DDC), read_f32(W111_R2_5DD8))
        };
        let rect_x = read_f32(W111_R2_5DD4) * inset_x - read_f32(W111_R2_5DD0);
        let rect_y = read_f32(W111_R2_5DD0) + read_f32(W111_R2_5DD4) * -inset_y;

        platform::call3(W111_FUN_802C17E0, 0, 1, 0);

        descriptor[1] = DHbmManage::at(this).icon_resource();
        platform::call2(
            W111_FUN_802C2300,
            descriptor.as_mut_ptr().add(1) as u32,
            0,
        );

        let base = read_f32(W111_R2_5DD0);
        let mut rect = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u8; 0x30]);
        w103_call_f64x4_u32_u32(
            W111_FUN_802D1850,
            f64::from(rect_x - base),
            f64::from(base + rect_y),
            (((f64::from(base + rect_x) - f64::from(rect_x - base)) as f32) as f64).abs(),
            (((f64::from(rect_y - base) - f64::from(base + rect_y)) as f32) as f64).abs(),
            rec as u32,
            rect.as_mut_ptr() as u32,
        );
        descriptor[0] = descriptor[2];
        platform::call3(
            W111_FUN_802C2F70,
            0x10,
            rect.as_mut_ptr() as u32,
            descriptor.as_mut_ptr() as u32,
        );
    }
}
