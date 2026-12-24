//! Bodies for untabled `main.dol` functions of the Wii SDK and engine
//! libraries between `0x80170000` and `0x802ED000`.

use crate::platform::{
    self, fadds, fmuls, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32,
    write_u8, GuestLocal,
};

// SDK and library functions.
const LIST_GET_NEXT: usize = 0x8022_8FF0;
const MEM_FREE_TO_ALLOCATOR: usize = 0x801D_5550;
const MEM_ALLOC_FROM_UNIT_HEAP: usize = 0x801D_5310;
const MEM_FREE_TO_EXP_HEAP: usize = 0x801D_4710;
const MEM_FREE_BY_STATE_TO_FRM_HEAP: usize = 0x801D_4D60;
const VSNPRINTF: usize = 0x802E_15DC;
const VSWPRINTF: usize = 0x802E_4390;
const SPRINTF: usize = 0x802E_17DC;
const STRLEN: usize = 0x802D_C69C;
const WCSLEN: usize = 0x802E_441C;
const DESTROY_ARR: usize = 0x802D_CA98;
const OS_DISABLE_INTERRUPTS: usize = 0x801B_1140;
const OS_RESTORE_INTERRUPTS: usize = 0x801B_1180;
const OS_SEND_MESSAGE: usize = 0x801B_23F0;
const OS_WAKEUP_THREAD: usize = 0x801B_5D80;
const WPAD_CONTROL_SPEAKER: usize = 0x801E_1E20;
const AXFX_IMPL_ASSIGN_WORK_BUFFER: usize = 0x8026_5270;
const NAND_GET_RELATIVE_NAME: usize = 0x801D_A2D0;
const NAND_IS_PRIVATE_PATH: usize = 0x801D_A4B0;
const NAND_IS_INITIALIZED: usize = 0x801D_A550;
const NAND_CONVERT_ERROR: usize = 0x801D_A570;
const NAND_GENERATE_ABS_PATH: usize = 0x801D_A6E0;
const ISFS_CREATE_DIR: usize = 0x8022_6740;
const ISFS_GET_ATTR: usize = 0x8022_6BF0;
const ISFS_CREATE_FILE: usize = 0x8022_73A0;
const ISFS_OPEN: usize = 0x8022_75A0;
const ISFS_SEEK: usize = 0x8022_7800;
const ISFS_READ: usize = 0x8022_78A0;
const ISFS_WRITE: usize = 0x8022_7970;

// Globals and data.
const HBM_ALLOCATOR: usize = 0x8032_A304;
const HBM_FORMAT_BUFFER_SIZE_C: usize = 0x8032_C938;
const HBM_FORMAT_BUFFER_SIZE_W: usize = 0x8032_C93C;
const HBM_FORMAT_BUFFER_C: usize = 0x8037_8060;
const HBM_FORMAT_BUFFER_W: usize = 0x8037_8068;
const HBM_DEFAULT_TAG_PROCESSOR_C: u32 = 0x8037_8064;
const HBM_DEFAULT_TAG_PROCESSOR_W: u32 = 0x8037_806C;
const CONTROLLER_CONNECTED_FLAGS: usize = 0x8037_7E00;
const HOME_BUTTON_INSTANCE: usize = 0x8037_7FB8;
const TEMP_ROOT_PATH: u32 = 0x8034_3598;
const TEMP_FILE_IN_DIR_FORMAT: u32 = 0x8034_35A4;
const TEMP_DIR_FORMAT: u32 = 0x8042_9678;
const TEMP_FILE_FORMAT: u32 = 0x8042_9680;
const SELECT_BGM_MANAGER: usize = 0x8042_A4B0;
const AX_DSP_THREAD_QUEUE: usize = 0x8042_A590;
const AX_DSP_DONE: usize = 0x8042_A59C;
const AX_DSP_INIT_DONE: usize = 0x8042_A5A0;
const CALLBACK_RESULT: usize = 0x8042_A6A8;
const CALLBACK_DONE: usize = 0x8042_A6B0;
const NAND_TEMP_SEQUENCE: usize = 0x8042_AA38;
const BTA_USB_CLOSE_CALLBACK: usize = 0x8042_AB8C;
const DB_MTR_CALLBACK: usize = 0x8042_ABF8;
const DB_INTERRUPT_CALLBACK: usize = 0x8042_ABFC;
const DB_MTR_PENDING: usize = 0x8042_AC00;
const DBG_PRINT_W_HEAP: usize = 0x8042_AC98;
const DBG_PRINT_W_INSTANCE: usize = 0x8042_AC9C;
const AXFX_HEAP_STATE: usize = 0x8042_ACF8;
const CONTROLLER_ALLOCATOR: usize = 0x8042_AE84;
const GDEV_CC_OPEN_FLAG: usize = 0x8042_B018;
const UNIT_HEAP_ALLOCATOR_FUNCS: u32 = 0x8042_E2D8;
const EF_ZERO: usize = 0x8042_EBA8;
const STRM_DATA_LOAD_TASK_VTABLE: u32 = 0x8034_F1E8;
const BTA_DM_SECURITY_CALLBACK: usize = 0x803D_1864;
const DRIVE_INFO: usize = 0x8038_E540;
const SORT_CAMERA_MATRIX: usize = 0x8041_7028;
const PI_INTERRUPT_CAUSE: usize = 0xCC00_3000;
const DEVICE_CODE: usize = 0x8000_30E6;

/// The empty state of an `nw4r::ut::LinkList`.
unsafe fn init_link_list(list: usize) {
    let sentinel = (list + 4) as u32;
    write_u32(list, 0);
    write_u32(list + 4, sentinel);
    write_u32(list + 8, sentinel);
}

/// Returns the first queued text of the print list.
///
/// # Original (untabled)
/// - Address: `0x801705C0`
/// - `mPrint::MyPrintBase<wchar_t>::GetFirstText()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn my_print_base_get_first_text_801705c0(this: usize) -> u32 {
    platform::call2(LIST_GET_NEXT, (this + 8) as u32, 0)
}

/// Returns the queued text after `text`.
///
/// # Original (untabled)
/// - Address: `0x801705D0`
/// - `mPrint::MyPrintBase<wchar_t>::GetNextText(MyText *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn my_print_base_get_next_text_801705d0(this: usize, text: u32) -> u32 {
    platform::call2(LIST_GET_NEXT, (this + 8) as u32, text)
}

/// Sets the wipe fader status (hidden or opaque only).
///
/// # Original (untabled)
/// - Address: `0x80170D40`
/// - `mWipeFader_c::setStatus(mFaderBase_c::EStatus)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn wipe_fader_set_status_80170d40(this: usize, status: u32) {
    if status == 0 {
        write_u32(this + 4, 0);
        write_u8(this + 0x44, 255);
    } else if status == 1 {
        write_u32(this + 4, 1);
        write_u8(this + 0x44, 0);
    }
}

/// Flags a controller channel as connected when the probe succeeds.
///
/// # Original (untabled)
/// - Address: `0x801739B0`
/// - `homebutton::Controller::ControllerCallback(long, long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn controller_callback_801739b0(channel: i32, result: i32) {
    if result == 0 && channel < 4 {
        write_u8(CONTROLLER_CONNECTED_FLAGS.wrapping_add(channel as usize), 1);
    }
}

/// Frees memory through the HOME menu's allocator.
///
/// # Original (untabled)
/// - Address: `0x80174E00`
/// - `HBMFreeMem(void *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_free_mem_80174e00(block: u32) {
    platform::call2(MEM_FREE_TO_ALLOCATOR, read_u32(HBM_ALLOCATOR), block);
}

/// Notes a finished controller sync and forwards it to the registered callback.
///
/// # Original (untabled)
/// - Address: `0x80178C10`
/// - `homebutton::SimpleSyncCallback(long, long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn simple_sync_callback_80178c10(result: i32, count: i32) {
    if result == 1 {
        write_u8(read_u32(HOME_BUTTON_INSTANCE) as usize + 0x92, 1);
    }
    let callback = read_u32(read_u32(HOME_BUTTON_INSTANCE) as usize + 0x20C);
    if callback != 0 {
        platform::call2(callback as usize, result as u32, count as u32);
    }
}

/// Makes an opaque white colour.
///
/// # Original (untabled)
/// - Address: `0x80180770`
/// - `nw4hbm::ut::Color::Color()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_color_ctor_80180770(this: usize) -> u32 {
    write_u32(this, 0xFFFF_FFFF);
    this as u32
}

/// Decodes the next UTF-8 character and advances the stream.
///
/// # Original (untabled)
/// - Address: `0x801888E0`
/// - `nw4hbm::ut::CharStrmReader::ReadNextCharUTF8()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn read_next_char_utf8_801888e0(this: usize) -> u32 {
    let at = read_u32(this) as usize;
    let lead = u32::from(read_u8(at));
    if lead & 0x80 == 0 {
        write_u32(this, read_u32(this).wrapping_add(1));
        lead
    } else if lead & 0xE0 == 0xC0 {
        let next = u32::from(read_u8(at + 1));
        let old = read_u32(this);
        write_u32(this, old.wrapping_add(2));
        (next & 0x3F) | ((lead << 6) & 0x07C0)
    } else {
        let old = read_u32(this);
        let second = u32::from(read_u8(at + 1));
        let third = u32::from(read_u8(at + 2));
        write_u32(this, old.wrapping_add(3));
        (((lead << 12) & 0x1_F000) | ((second << 6) & 0x0FC0) | (third & 0x3F)) & 0xFFFF
    }
}

/// Decodes the next Shift-JIS character and advances the stream.
///
/// # Original (untabled)
/// - Address: `0x801889A0`
/// - `nw4hbm::ut::CharStrmReader::ReadNextCharSJIS()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn read_next_char_sjis_801889a0(this: usize) -> u32 {
    let at = read_u32(this) as usize;
    let lead = u32::from(read_u8(at));
    if (0x81..0xA0).contains(&lead) || lead >= 0xE0 {
        let trail = u32::from(read_u8(at + 1));
        write_u32(this, read_u32(this).wrapping_add(2));
        (lead << 8) | trail
    } else {
        write_u32(this, read_u32(this).wrapping_add(1));
        lead
    }
}

/// Stores the line spacing.
///
/// # Original (untabled)
/// - Address: `0x8018BD30`
/// - `nw4hbm::ut::TextWriterBase<char>::SetLineSpace(float)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_set_line_space_8018bd30(this: usize, value: f32) {
    write_f32(this + 0x50, value);
}

/// Stores the character spacing.
///
/// # Original (untabled)
/// - Address: `0x8018BD40`
/// - `nw4hbm::ut::TextWriterBase<char>::SetCharSpace(float)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_set_char_space_8018bd40(this: usize, value: f32) {
    write_f32(this + 0x4C, value);
}

/// Returns the line spacing.
///
/// # Original (untabled)
/// - Address: `0x8018BD50`
/// - `nw4hbm::ut::TextWriterBase<char>::GetLineSpace() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_get_line_space_8018bd50(this: usize) -> f32 {
    read_f32(this + 0x50)
}

/// Returns the character spacing.
///
/// # Original (untabled)
/// - Address: `0x8018BD60`
/// - `nw4hbm::ut::TextWriterBase<char>::GetCharSpace() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_get_char_space_8018bd60(this: usize) -> f32 {
    read_f32(this + 0x4C)
}

/// Stores the tab width.
///
/// # Original (untabled)
/// - Address: `0x8018BD70`
/// - `nw4hbm::ut::TextWriterBase<char>::SetTabWidth(int)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_set_tab_width_8018bd70(this: usize, value: u32) {
    write_u32(this + 0x54, value);
}

/// Returns the draw flags.
///
/// # Original (untabled)
/// - Address: `0x8018BDA0`
/// - `nw4hbm::ut::TextWriterBase<char>::GetDrawFlag() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_get_draw_flag_8018bda0(this: usize) -> u32 {
    read_u32(this + 0x58)
}

/// Stores the tag processor.
///
/// # Original (untabled)
/// - Address: `0x8018BDB0`
/// - `nw4hbm::ut::TextWriterBase<char>::SetTagProcessor(TagProcessorBase<char> *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_set_tag_processor_8018bdb0(this: usize, value: u32) {
    write_u32(this + 0x5C, value);
}

/// Restores the default tag processor.
///
/// # Original (untabled)
/// - Address: `0x8018BDC0`
/// - `nw4hbm::ut::TextWriterBase<char>::ResetTagProcessor()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_reset_tag_processor_8018bdc0(this: usize) {
    write_u32(this + 0x5C, HBM_DEFAULT_TAG_PROCESSOR_C);
}

/// Returns the tag processor.
///
/// # Original (untabled)
/// - Address: `0x8018BDD0`
/// - `nw4hbm::ut::TextWriterBase<char>::GetTagProcessor() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_get_tag_processor_8018bdd0(this: usize) -> u32 {
    read_u32(this + 0x5C)
}

/// Installs the shared format buffer and returns the previous one.
///
/// # Original (untabled)
/// - Address: `0x8018D350`
/// - `nw4hbm::ut::TextWriterBase<char>::SetBuffer(char *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_set_buffer_8018d350(buffer: u32, size: u32) -> u32 {
    let old = read_u32(HBM_FORMAT_BUFFER_C);
    write_u32(HBM_FORMAT_BUFFER_SIZE_C, size);
    write_u32(HBM_FORMAT_BUFFER_C, buffer);
    old
}

/// Drops the shared format buffer, sets the size and returns the old buffer.
///
/// # Original (untabled)
/// - Address: `0x8018D370`
/// - `nw4hbm::ut::TextWriterBase<char>::SetBuffer(unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_set_buffer_size_8018d370(size: u32) -> u32 {
    let old = read_u32(HBM_FORMAT_BUFFER_C);
    write_u32(HBM_FORMAT_BUFFER_SIZE_C, size);
    write_u32(HBM_FORMAT_BUFFER_C, 0);
    old
}

/// Returns the shared format buffer size.
///
/// # Original (untabled)
/// - Address: `0x8018D390`
/// - `nw4hbm::ut::TextWriterBase<char>::GetBufferSize()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_get_buffer_size_8018d390() -> u32 {
    read_u32(HBM_FORMAT_BUFFER_SIZE_C)
}

/// Returns the shared format buffer.
///
/// # Original (untabled)
/// - Address: `0x8018D3A0`
/// - `nw4hbm::ut::TextWriterBase<char>::GetBuffer()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_get_buffer_8018d3a0() -> u32 {
    read_u32(HBM_FORMAT_BUFFER_C)
}

/// Formats into a buffer with the C library.
///
/// # Original (untabled)
/// - Address: `0x8018D3B0`
/// - `nw4hbm::ut::TextWriterBase<char>::VSNPrintf(char *, unsigned long, const char *, va_list)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_vsnprintf_8018d3b0(
    buffer: u32,
    size: u32,
    format: u32,
    args: u32,
) -> u32 {
    platform::call4(VSNPRINTF, buffer, size, format, args)
}

/// Measures a string with the C library.
///
/// # Original (untabled)
/// - Address: `0x8018D3C0`
/// - `nw4hbm::ut::TextWriterBase<char>::StrLen(const char *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_str_len_8018d3c0(string: u32) -> u32 {
    platform::call1(STRLEN, string)
}

/// Tells whether the draw flags under `mask` equal `flag`.
///
/// # Original (untabled)
/// - Address: `0x8018E4E0`
/// - `nw4hbm::ut::TextWriterBase<char>::IsDrawFlagSet(unsigned long, unsigned long) const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_c_is_draw_flag_set_8018e4e0(
    this: usize,
    mask: u32,
    flag: u32,
) -> bool {
    read_u32(this + 0x58) & mask == flag
}

/// Returns the line spacing.
///
/// # Original (untabled)
/// - Address: `0x8018E710`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::GetLineSpace() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_get_line_space_8018e710(this: usize) -> f32 {
    read_f32(this + 0x50)
}

/// Stores the tab width.
///
/// # Original (untabled)
/// - Address: `0x8018E730`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::SetTabWidth(int)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_set_tab_width_8018e730(this: usize, value: u32) {
    write_u32(this + 0x54, value);
}

/// Stores the draw flags.
///
/// # Original (untabled)
/// - Address: `0x8018E750`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::SetDrawFlag(unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_set_draw_flag_8018e750(this: usize, value: u32) {
    write_u32(this + 0x58, value);
}

/// Returns the draw flags.
///
/// # Original (untabled)
/// - Address: `0x8018E760`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::GetDrawFlag() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_get_draw_flag_8018e760(this: usize) -> u32 {
    read_u32(this + 0x58)
}

/// Restores the default tag processor.
///
/// # Original (untabled)
/// - Address: `0x8018E780`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::ResetTagProcessor()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_reset_tag_processor_8018e780(this: usize) {
    write_u32(this + 0x5C, HBM_DEFAULT_TAG_PROCESSOR_W);
}

/// Drops the shared format buffer, sets the size and returns the old buffer.
///
/// # Original (untabled)
/// - Address: `0x8018FD30`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::SetBuffer(unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_set_buffer_size_8018fd30(size: u32) -> u32 {
    let old = read_u32(HBM_FORMAT_BUFFER_W);
    write_u32(HBM_FORMAT_BUFFER_SIZE_W, size);
    write_u32(HBM_FORMAT_BUFFER_W, 0);
    old
}

/// Returns the shared format buffer size.
///
/// # Original (untabled)
/// - Address: `0x8018FD50`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::GetBufferSize()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_get_buffer_size_8018fd50() -> u32 {
    read_u32(HBM_FORMAT_BUFFER_SIZE_W)
}

/// Returns the shared format buffer.
///
/// # Original (untabled)
/// - Address: `0x8018FD60`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::GetBuffer()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_get_buffer_8018fd60() -> u32 {
    read_u32(HBM_FORMAT_BUFFER_W)
}

/// Formats into a buffer with the C library.
///
/// # Original (untabled)
/// - Address: `0x8018FD70`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::VSNPrintf(wchar_t *, unsigned long, const wchar_t *, va_list)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_vsnprintf_8018fd70(
    buffer: u32,
    size: u32,
    format: u32,
    args: u32,
) -> u32 {
    platform::call4(VSWPRINTF, buffer, size, format, args)
}

/// Measures a string with the C library.
///
/// # Original (untabled)
/// - Address: `0x8018FD80`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::StrLen(const wchar_t *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_str_len_8018fd80(string: u32) -> u32 {
    platform::call1(WCSLEN, string)
}

/// Tells whether the draw flags under `mask` equal `flag`.
///
/// # Original (untabled)
/// - Address: `0x80190EE0`
/// - `nw4hbm::ut::TextWriterBase<wchar_t>::IsDrawFlagSet(unsigned long, unsigned long) const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn hbm_text_writer_w_is_draw_flag_set_80190ee0(
    this: usize,
    mask: u32,
    flag: u32,
) -> bool {
    read_u32(this + 0x58) & mask == flag
}

/// Sets an entry's flag when its id matches the target object's id.
///
/// # Original (untabled)
/// - Address: `0x801965D0`
/// - `(unnamed)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn flag_entry_with_matching_id_801965d0(target: usize, entry: usize) {
    let object = read_u32(target) as usize;
    let id = read_u32(entry);
    let object_id = if object != 0 {
        read_u32(object + 0x9C)
    } else {
        u32::MAX
    };
    if id == object_id {
        write_u8(entry + 4, 1);
    }
}

/// Marks the BGM selection and notifies the sound manager.
///
/// # Original (untabled)
/// - Address: `0x8019BC20`
/// - `SndSceneMgr::onSelectBgm()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn snd_scene_mgr_on_select_bgm_8019bc20(this: usize) {
    write_u8(this + 0x3F, 1);
    platform::call1(0x8019_E2E0, read_u32(SELECT_BGM_MANAGER));
}

/// Switches the sound scene to the world select.
///
/// # Original (untabled)
/// - Address: `0x8019C9E0`
/// - `SndSceneMgr::openWorldSelect()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn snd_scene_mgr_open_world_select_8019c9e0(this: u32) {
    platform::call2(0x8019_CA00, this, 3);
}

/// Leaves the world select sound scene.
///
/// # Original (untabled)
/// - Address: `0x8019C9F0`
/// - `SndSceneMgr::closeWorldSelect()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn snd_scene_mgr_close_world_select_8019c9f0(this: u32) {
    platform::call1(0x8019_CC70, this);
}

/// Records that the AX DSP task has started.
///
/// # Original (untabled)
/// - Address: `0x801A1C50`
/// - `__AXDSPInitCallback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn ax_dsp_init_callback_801a1c50() {
    write_u32(AX_DSP_INIT_DONE, 1);
}

/// Records that the AX DSP task ended and wakes the waiting threads.
///
/// # Original (untabled)
/// - Address: `0x801A1CC0`
/// - `__AXDSPDoneCallback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn ax_dsp_done_callback_801a1cc0() {
    write_u32(AX_DSP_DONE, 1);
    platform::call1(OS_WAKEUP_THREAD, AX_DSP_THREAD_QUEUE as u32);
}

/// Forwards an aux buffer to the high-quality reverb.
///
/// # Original (untabled)
/// - Address: `0x801A3450`
/// - `AXFXReverbHiCallback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn axfx_reverb_hi_callback_801a3450(buffers: u32, context: u32) {
    platform::call2(0x801A_3880, buffers, context);
}

/// Stores the drive's device code in low memory from the inquiry result.
///
/// # Original (untabled)
/// - Address: `0x801AA510`
/// - `InquiryCallback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn inquiry_callback_801aa510(_result: u32, block: usize) {
    if read_u32(block + 0xC) == 0 {
        let code = read_u16(DRIVE_INFO + 2);
        write_u16(DEVICE_CODE, code | 0x8000);
    } else {
        write_u16(DEVICE_CODE, 1);
    }
}

/// Records that the callback has run.
///
/// # Original (untabled)
/// - Address: `0x801AE090`
/// - `Callback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn note_callback_done_801ae090() {
    write_u32(CALLBACK_DONE, 1);
}

/// Records the callback's result.
///
/// # Original (untabled)
/// - Address: `0x801AE0D0`
/// - `callback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn store_callback_result_801ae0d0(result: u32) {
    write_u32(CALLBACK_RESULT, result);
}

/// Takes one block from the unit heap if the request fits a unit.
///
/// # Original (untabled)
/// - Address: `0x801D5510`
/// - `AllocatorAllocForUnitHeap_`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn allocator_alloc_for_unit_heap_801d5510(allocator: usize, size: u32) -> u32 {
    let heap = read_u32(allocator + 4);
    if size > read_u32(heap as usize + 0x40) {
        0
    } else {
        platform::call1(MEM_ALLOC_FROM_UNIT_HEAP, heap)
    }
}

/// Fills an allocator that serves from a unit heap.
///
/// # Original (untabled)
/// - Address: `0x801D55A0`
/// - `MEMInitAllocatorForUnitHeap`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn mem_init_allocator_for_unit_heap_801d55a0(allocator: usize, heap: u32) {
    write_u32(allocator, UNIT_HEAP_ALLOCATOR_FUNCS);
    write_u32(allocator + 4, heap);
    write_u32(allocator + 8, 0);
    write_u32(allocator + 0xC, 0);
}

/// Opens a NAND file for safe writing: mode 1 reads it in place, modes 2 and 3 work on a copy.
///
/// # Original (untabled)
/// - Address: `0x801D9960`
/// - `nandSafeOpen`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn nand_safe_open_801d9960(
    file_name: u32,
    info: usize,
    mode: u32,
    buffer: u32,
    length: u32,
    private_allowed: u32,
    is_async: u32,
) -> u32 {
    // The original's `r1+8..r1+0x74`: ISFS attributes, a short name and a path.
    let frame = GuestLocal::at_frame_unwritten(8, [0u32; 27]);
    if platform::guest_fn!(NAND_IS_INITIALIZED, fn() -> u32)() == 0 {
        return -128i32 as u32;
    }
    if is_async != 0 && length & 0x3FFF != 0 {
        return -8i32 as u32;
    }
    write_u8(info + 0x88, mode as u8);
    write_u8(info + 0x89, 0);
    let path = (info + 8) as u32;
    platform::call2(NAND_GENERATE_ABS_PATH, path, file_name);
    if private_allowed == 0 && platform::call1(NAND_IS_PRIVATE_PATH, path) != 0 {
        return -1i32 as u32;
    }
    if mode == 1 {
        let fd = platform::call2(ISFS_OPEN, path, 1);
        if (fd as i32) < 0 {
            return platform::call1(NAND_CONVERT_ERROR, fd);
        }
        write_u32(info, fd);
        write_u8(info + 0x89, 2);
        write_u8(info + 0x8A, if is_async == 0 { 3 } else { 5 });
        return 0;
    }
    if mode.wrapping_add(254) & 0xFF > 1 {
        return -8i32 as u32;
    }

    let base = frame.as_ptr() as u32;
    let other_perm = base + 0x04;
    let group_perm = base + 0x08;
    let owner_perm = base + 0x0C;
    let attributes = base + 0x10;
    let owner_id = base + 0x14;
    let group_id = base;
    let short_name = base + 0x18;
    let temp_dir_path = base + 0x28;

    write_u32(short_name as usize, 0);
    write_u32(short_name as usize + 4, 0);
    write_u32(short_name as usize + 8, 0);
    write_u8(short_name as usize + 12, 0);
    let status = platform::call5(ISFS_CREATE_DIR, TEMP_ROOT_PATH, 0, 3, 3, 3);
    if status != 0 && status as i32 != -105 {
        return platform::call1(NAND_CONVERT_ERROR, status);
    }
    write_u8(info + 0x89, 1);
    let status = platform::call7(
        ISFS_GET_ATTR,
        path,
        owner_id,
        group_id,
        attributes,
        owner_perm,
        group_perm,
        other_perm,
    );
    if status != 0 {
        return platform::call1(NAND_CONVERT_ERROR, status);
    }
    let source = platform::call2(ISFS_OPEN, path, 1);
    write_u32(info + 4, source);
    if (source as i32) < 0 {
        return platform::call1(NAND_CONVERT_ERROR, source);
    }
    write_u8(info + 0x89, 2);

    let mut sequence = u32::MAX;
    if is_async == 0 {
        let level = platform::guest_fn!(OS_DISABLE_INTERRUPTS, fn() -> u32)();
        sequence = read_u32(NAND_TEMP_SEQUENCE);
        write_u32(NAND_TEMP_SEQUENCE, sequence.wrapping_add(1));
        platform::call1(OS_RESTORE_INTERRUPTS, level);
        platform::call4(
            SPRINTF,
            temp_dir_path,
            TEMP_DIR_FORMAT,
            TEMP_ROOT_PATH,
            sequence,
        );
        let status = platform::call5(ISFS_CREATE_DIR, temp_dir_path, 0, 3, 0, 0);
        if status != 0 {
            return platform::call1(NAND_CONVERT_ERROR, status);
        }
        write_u8(info + 0x89, 3);
    }
    let temp_path = (info + 0x48) as u32;
    platform::call2(NAND_GET_RELATIVE_NAME, short_name, path);
    if is_async == 0 {
        platform::call5(
            SPRINTF,
            temp_path,
            TEMP_FILE_IN_DIR_FORMAT,
            TEMP_ROOT_PATH,
            sequence,
            short_name,
        );
    } else {
        platform::call4(
            SPRINTF,
            temp_path,
            TEMP_FILE_FORMAT,
            TEMP_ROOT_PATH,
            short_name,
        );
    }
    let status = platform::call5(
        ISFS_CREATE_FILE,
        temp_path,
        read_u32(attributes as usize),
        read_u32(owner_perm as usize),
        read_u32(group_perm as usize),
        read_u32(other_perm as usize),
    );
    if status != 0 {
        return platform::call1(NAND_CONVERT_ERROR, status);
    }
    write_u8(info + 0x89, 4);
    if mode == 2 || mode == 3 {
        let fd = platform::call2(ISFS_OPEN, temp_path, mode);
        write_u32(info, fd);
    }
    let target = read_u32(info);
    if (target as i32) < 0 {
        return platform::call1(NAND_CONVERT_ERROR, target);
    }
    write_u8(info + 0x89, 5);

    // Copy the original into the temporary file.
    let source = read_u32(info + 4);
    let failure = loop {
        let count = platform::call3(ISFS_READ, source, buffer, length);
        if count as i32 <= 0 {
            break count;
        }
        let written = platform::call3(ISFS_WRITE, target, buffer, count);
        if (written as i32) < 0 {
            break written;
        }
    };
    if failure != 0 {
        return platform::call1(NAND_CONVERT_ERROR, failure);
    }
    let status = platform::call3(ISFS_SEEK, read_u32(info), 0, 0);
    if status != 0 {
        return platform::call1(NAND_CONVERT_ERROR, status);
    }
    write_u8(info + 0x8A, if is_async != 0 { 5 } else { 3 });
    platform::call1(NAND_CONVERT_ERROR, 0)
}

/// Starts clearing the paired controllers.
///
/// # Original (untabled)
/// - Address: `0x801DFAE0`
/// - `WPADStartClearDevice`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn wpad_start_clear_device_801dfae0() {
    platform::call0(0x801F_3980);
}

/// Reports the USB transport's close result to the registered callback.
///
/// # Original (untabled)
/// - Address: `0x801F9F30`
/// - `bta_usb_close_evt`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn bta_usb_close_evt_801f9f30(status: u32) {
    let callback = read_u32(BTA_USB_CLOSE_CALLBACK);
    if callback != 0 {
        let failed = u32::from((status as i8) < 0);
        platform::call1(callback as usize, failed);
    }
}

/// Passes the local Bluetooth address to the security callback.
///
/// # Original (untabled)
/// - Address: `0x801FC41C`
/// - `bta_dm_local_addr_cback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn bta_dm_local_addr_cback_801fc41c(address: u32) {
    let callback = read_u32(BTA_DM_SECURITY_CALLBACK);
    if callback != 0 {
        platform::call2(callback as usize, 0, address);
    }
}

/// Reports that disabling finished once the link timer expires.
///
/// # Original (untabled)
/// - Address: `0x801FC864`
/// - `bta_dm_disable_conn_down_timer_cback`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn bta_dm_disable_conn_down_timer_cback_801fc864() {
    platform::call2(read_u32(BTA_DM_SECURITY_CALLBACK) as usize, 1, 0);
}

/// Does nothing when the controller reset completes.
///
/// # Original (untabled)
/// - Address: `0x801FCE1C`
/// - `bta_dm_reset_complete`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn bta_dm_reset_complete_801fce1c() {}

/// Forwards a BTM event to GAP connection slot 0.
///
/// # Original (untabled)
/// - Address: `0x8020C7E8`
/// - `gap_btm_cback0`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn gap_btm_cback0_8020c7e8(event: u32) {
    platform::call2(0x8020_C610, 0, event);
}

/// Forwards a BTM event to GAP connection slot 1.
///
/// # Original (untabled)
/// - Address: `0x8020C7F4`
/// - `gap_btm_cback1`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn gap_btm_cback1_8020c7f4(event: u32) {
    platform::call2(0x8020_C610, 1, event);
}

/// Converts a BTM status into the GAP status code.
///
/// # Original (untabled)
/// - Address: `0x8020CBCC`
/// - `gap_convert_btm_status`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn gap_convert_btm_status_8020cbcc(status: u32) -> u32 {
    match status {
        0 => 0,
        1 => 0x10B,
        2 => 0x103,
        4 | 5 => 0x109,
        6 => 0x10C,
        7 => 0x10D,
        8 => 0x115,
        _ => 0x114,
    }
}

/// Notes the MetroTRK interrupt and calls the registered handler.
///
/// # Original (untabled)
/// - Address: `0x80228310`
/// - `__DBMtrHandler`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn db_mtr_handler_80228310() {
    let callback = read_u32(DB_MTR_CALLBACK);
    write_u8(DB_MTR_PENDING, 1);
    if callback != 0 {
        platform::call1(callback as usize, 0);
    }
}

/// Acknowledges the debug interrupt and calls the registered handler.
///
/// # Original (untabled)
/// - Address: `0x80228334`
/// - `__DBIntrHandler`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn db_intr_handler_80228334(interrupt: u32, context: u32) {
    write_u32(PI_INTERRUPT_CAUSE, 0x1000);
    let callback = read_u32(DB_INTERRUPT_CALLBACK);
    if callback != 0 {
        platform::call2(callback as usize, interrupt, context);
    }
}

/// Ends an asynchronous request and calls the stream's callback.
///
/// # Original (untabled)
/// - Address: `0x80229ED0`
/// - `nw4r::ut::DvdFileStream::DvdAsyncCallback_(long, DVDFileInfo *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dvd_file_stream_dvd_async_callback_80229ed0(result: i32, file_info: usize) {
    let stream = read_u32(file_info + 0x3C);
    let at = stream as usize;
    write_u8(at + 0x6C, 0);
    write_u32(at + 8, result as u32);
    let callback = read_u32(at + 0xC);
    if callback != 0 {
        platform::call3(
            callback as usize,
            result as u32,
            stream,
            read_u32(at + 0x10),
        );
    }
}

/// Ends an asynchronous request and calls the stream's callback.
///
/// # Original (untabled)
/// - Address: `0x80229F00`
/// - `nw4r::ut::DvdFileStream::DvdCBAsyncCallback_(long, DVDCommandBlock *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dvd_file_stream_dvd_cb_async_callback_80229f00(result: i32, block: usize) {
    let stream = read_u32(block + 0x3C);
    let at = stream as usize;
    write_u8(at + 0x24, 0);
    let callback = read_u32(at + 0x1C);
    if callback != 0 {
        platform::call3(
            callback as usize,
            result as u32,
            stream,
            read_u32(at + 0x20),
        );
    }
}

/// Ends an asynchronous request and calls the stream's callback.
///
/// # Original (untabled)
/// - Address: `0x8022A9C0`
/// - `nw4r::ut::NandFileStream::NandAsyncCallback_(long, NANDCommandBlock *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn nand_file_stream_nand_async_callback_8022a9c0(result: i32, block: usize) {
    let stream = read_u32(block + 0x148);
    let at = stream as usize;
    write_u8(at + 0x16A, 0);
    write_u32(at + 8, result as u32);
    let callback = read_u32(at + 0xC);
    if callback != 0 {
        platform::call3(
            callback as usize,
            result as u32,
            stream,
            read_u32(at + 0x10),
        );
    }
}

/// Formats into a buffer with the C library.
///
/// # Original (untabled)
/// - Address: `0x8022F1E0`
/// - `nw4r::ut::TextWriterBase<char>::VSNPrintf(char *, unsigned long, const char *, va_list)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn text_writer_c_vsnprintf_8022f1e0(
    buffer: u32,
    size: u32,
    format: u32,
    args: u32,
) -> u32 {
    platform::call4(VSNPRINTF, buffer, size, format, args)
}

/// Returns the float at `+0x50`.
///
/// # Original (untabled)
/// - Address: `0x8022F950`
/// - `nw4r::ut::TextWriterBase<char>::GetCharSpace() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn text_writer_c_get_char_space_8022f950(this: usize) -> f32 {
    read_f32(this + 0x50)
}

/// Tells whether the draw flags under `mask` equal `flag`.
///
/// # Original (untabled)
/// - Address: `0x80230760`
/// - `nw4r::ut::TextWriterBase<char>::IsDrawFlagSet(unsigned long, unsigned long) const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn text_writer_c_is_draw_flag_set_80230760(this: usize, mask: u32, flag: u32) -> bool {
    read_u32(this + 0x5C) & mask == flag
}

/// Returns the float at `+0x50`.
///
/// # Original (untabled)
/// - Address: `0x802322B0`
/// - `nw4r::ut::TextWriterBase<wchar_t>::GetCharSpace() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn text_writer_w_get_char_space_802322b0(this: usize) -> f32 {
    read_f32(this + 0x50)
}

/// Tells whether the draw flags under `mask` equal `flag`.
///
/// # Original (untabled)
/// - Address: `0x802330F0`
/// - `nw4r::ut::TextWriterBase<wchar_t>::IsDrawFlagSet(unsigned long, unsigned long) const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn text_writer_w_is_draw_flag_set_802330f0(this: usize, mask: u32, flag: u32) -> bool {
    read_u32(this + 0x5C) & mask == flag
}

/// Reads one character byte from memory.
///
/// # Original (untabled)
/// - Address: `0x80235820`
/// - `nw4r::db::GetCharOnMem_(const unsigned char *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn db_get_char_on_mem_80235820(at: usize) -> u32 {
    u32::from(read_u8(at))
}

/// Returns the font.
///
/// # Original (untabled)
/// - Address: `0x80236090`
/// - `nw4r::db::DbgPrintBase<char>::GetFont() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_get_font_80236090(this: usize) -> u32 {
    read_u32(this + 0)
}

/// Copies the text colour byte by byte.
///
/// # Original (untabled)
/// - Address: `0x802360A0`
/// - `nw4r::db::DbgPrintBase<char>::SetTextColor(nw4r::ut::Color)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_set_text_color_802360a0(this: usize, color: usize) {
    for channel in 0..4 {
        write_u8(this + 0x10 + channel, read_u8(color + channel));
    }
}

/// Returns the text colour through the result pointer.
///
/// # Original (untabled)
/// - Address: `0x802360D0`
/// - `nw4r::db::DbgPrintBase<char>::GetTextColor() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_get_text_color_802360d0(result: usize, this: usize) {
    write_u32(result, read_u32(this + 0x10));
}

/// Stores the font size.
///
/// # Original (untabled)
/// - Address: `0x802360E0`
/// - `nw4r::db::DbgPrintBase<char>::SetFontSize(float)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_set_font_size_802360e0(this: usize, value: f32) {
    write_f32(this + 0x14, value);
}

/// Returns the font size.
///
/// # Original (untabled)
/// - Address: `0x802360F0`
/// - `nw4r::db::DbgPrintBase<char>::GetFontSize() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_get_font_size_802360f0(this: usize) -> f32 {
    read_f32(this + 0x14)
}

/// Shows or hides the text.
///
/// # Original (untabled)
/// - Address: `0x80236100`
/// - `nw4r::db::DbgPrintBase<char>::SetVisible(bool)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_set_visible_80236100(this: usize, visible: u32) {
    write_u8(this + 0x18, visible as u8);
}

/// Returns the visibility byte.
///
/// # Original (untabled)
/// - Address: `0x80236110`
/// - `nw4r::db::DbgPrintBase<char>::IsVisible() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_is_visible_80236110(this: usize) -> u8 {
    read_u8(this + 0x18)
}

/// Returns the first queued text of the print list.
///
/// # Original (untabled)
/// - Address: `0x80236B80`
/// - `nw4r::db::DbgPrintBase<char>::GetFirstText()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_get_first_text_80236b80(this: usize) -> u32 {
    platform::call2(LIST_GET_NEXT, (this + 4) as u32, 0)
}

/// Returns the queued text after `text`.
///
/// # Original (untabled)
/// - Address: `0x80236B90`
/// - `nw4r::db::DbgPrintBase<char>::GetNextText(DbgText *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_c_get_next_text_80236b90(this: usize, text: u32) -> u32 {
    platform::call2(LIST_GET_NEXT, (this + 4) as u32, text)
}

/// Returns the wide debug printer.
///
/// # Original (untabled)
/// - Address: `0x80236CD0`
/// - `nw4r::db::DbgPrintBase<wchar_t>::GetInstance()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_get_instance_80236cd0() -> u32 {
    read_u32(DBG_PRINT_W_INSTANCE)
}

/// Returns the font.
///
/// # Original (untabled)
/// - Address: `0x80236E20`
/// - `nw4r::db::DbgPrintBase<wchar_t>::GetFont() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_get_font_80236e20(this: usize) -> u32 {
    read_u32(this + 0)
}

/// Copies the text colour byte by byte.
///
/// # Original (untabled)
/// - Address: `0x80236E30`
/// - `nw4r::db::DbgPrintBase<wchar_t>::SetTextColor(nw4r::ut::Color)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_set_text_color_80236e30(this: usize, color: usize) {
    for channel in 0..4 {
        write_u8(this + 0x10 + channel, read_u8(color + channel));
    }
}

/// Returns the text colour through the result pointer.
///
/// # Original (untabled)
/// - Address: `0x80236E60`
/// - `nw4r::db::DbgPrintBase<wchar_t>::GetTextColor() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_get_text_color_80236e60(result: usize, this: usize) {
    write_u32(result, read_u32(this + 0x10));
}

/// Stores the font size.
///
/// # Original (untabled)
/// - Address: `0x80236E70`
/// - `nw4r::db::DbgPrintBase<wchar_t>::SetFontSize(float)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_set_font_size_80236e70(this: usize, value: f32) {
    write_f32(this + 0x14, value);
}

/// Returns the font size.
///
/// # Original (untabled)
/// - Address: `0x80236E80`
/// - `nw4r::db::DbgPrintBase<wchar_t>::GetFontSize() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_get_font_size_80236e80(this: usize) -> f32 {
    read_f32(this + 0x14)
}

/// Shows or hides the text.
///
/// # Original (untabled)
/// - Address: `0x80236E90`
/// - `nw4r::db::DbgPrintBase<wchar_t>::SetVisible(bool)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_set_visible_80236e90(this: usize, visible: u32) {
    write_u8(this + 0x18, visible as u8);
}

/// Returns the visibility byte.
///
/// # Original (untabled)
/// - Address: `0x80236EA0`
/// - `nw4r::db::DbgPrintBase<wchar_t>::IsVisible() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_is_visible_80236ea0(this: usize) -> u8 {
    read_u8(this + 0x18)
}

/// Returns the first queued text of the print list.
///
/// # Original (untabled)
/// - Address: `0x80237910`
/// - `nw4r::db::DbgPrintBase<wchar_t>::GetFirstText()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_get_first_text_80237910(this: usize) -> u32 {
    platform::call2(LIST_GET_NEXT, (this + 4) as u32, 0)
}

/// Returns the queued text after `text`.
///
/// # Original (untabled)
/// - Address: `0x80237920`
/// - `nw4r::db::DbgPrintBase<wchar_t>::GetNextText(DbgText *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_get_next_text_80237920(this: usize, text: u32) -> u32 {
    platform::call2(LIST_GET_NEXT, (this + 4) as u32, text)
}

/// Frees a text to the printer's expanded heap.
///
/// # Original (untabled)
/// - Address: `0x80237A50`
/// - `nw4r::db::DbgPrintBase<wchar_t>::operator delete(void *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dbg_print_w_delete_80237a50(block: u32) {
    platform::call2(MEM_FREE_TO_EXP_HEAP, read_u32(DBG_PRINT_W_HEAP), block);
}

/// Sets the material's fog index.
///
/// # Original (untabled)
/// - Address: `0x8023D170`
/// - `nw4r::g3d::ResMatMisc::SetFogIdx(int)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn res_mat_misc_set_fog_idx_8023d170(this: usize, index: u32) {
    let data = read_u32(this) as usize;
    if data != 0 {
        write_u8(data + 2, index as u8);
    }
}

/// Stores a channel's ambient colour: RGB, alpha or both, by channel id.
///
/// # Original (untabled)
/// - Address: `0x8023DC10`
/// - `nw4r::g3d::ResMatChan::GXSetChanAmbColor(_GXChannelID, _GXColor)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn res_mat_chan_set_amb_color_8023dc10(this: usize, channel: u32, color: usize) {
    let entry = read_u32(this) as usize + (channel & 1) as usize * 20;
    if channel & 2 == 0 {
        for byte in 0..3 {
            write_u8(entry + 8 + byte, read_u8(color + byte));
        }
        // Only GX_COLOR0A0 and GX_COLOR1A1 carry alpha as well.
        if channel.wrapping_sub(4) <= 1 {
            write_u8(entry + 0xB, read_u8(color + 3));
        }
    } else {
        write_u8(entry + 0xB, read_u8(color + 3));
    }
}

/// Selects the current camera.
///
/// # Original (untabled)
/// - Address: `0x80258C70`
/// - `nw4r::g3d::ScnRoot::SetCurrentCamera(int)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn scn_root_set_current_camera_80258c70(this: usize, camera: u32) {
    write_u8(this + 0xF4, camera as u8);
}

/// Sets a model option, or defers to the parent class's options.
///
/// # Original (untabled)
/// - Address: `0x8025B3A0`
/// - `nw4r::g3d::ScnMdlSimple::SetScnObjOption(unsigned long, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn scn_mdl_simple_set_scn_obj_option_8025b3a0(
    this: usize,
    option: u32,
    value: u32,
) -> u32 {
    if option != 0x2_0001 {
        return platform::call3(0x8025_7870, this as u32, option, value);
    }
    let flags = read_u32(this + 0xCC);
    write_u32(
        this + 0xCC,
        if value != 0 {
            flags | 0x100
        } else {
            flags & !0x100
        },
    );
    1
}

/// Returns the animation object of the given type, or null.
///
/// # Original (untabled)
/// - Address: `0x8025BD70`
/// - `nw4r::g3d::ScnMdlSimple::GetAnmObj(AnmObjType)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn scn_mdl_simple_get_anm_obj_8025bd70(this: usize, kind: u32) -> u32 {
    if kind <= 4 {
        read_u32(this + 0x124 + kind as usize * 4)
    } else {
        0
    }
}

/// Returns the animation object of the given type, or null.
///
/// # Original (untabled)
/// - Address: `0x8025BDD0`
/// - `nw4r::g3d::ScnMdlSimple::GetAnmObj(AnmObjType) const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn scn_mdl_simple_get_anm_obj_const_8025bdd0(this: usize, kind: u32) -> u32 {
    if kind <= 4 {
        read_u32(this + 0x124 + kind as usize * 4)
    } else {
        0
    }
}

/// Makes an empty intrusive list: size 0, both ends at the sentinel node.
///
/// # Original (untabled)
/// - Address: `0x802607E0`
/// - `nw4r::ut::LinkList<nw4r::snd::FxBase, 4>::LinkList()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_base_list_ctor_802607e0(this: usize) -> u32 {
    init_link_list(this);
    this as u32
}

/// Releases one effect buffer and frees the heap's state after the last one.
///
/// # Original (untabled)
/// - Address: `0x80265430`
/// - `nw4r::snd::detail::AxfxImpl::Free(void *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn axfx_impl_free_80265430() {
    let state = read_u32(AXFX_HEAP_STATE) as usize;
    let count = read_u32(state + 4);
    if count != 0 {
        write_u32(state + 4, count.wrapping_sub(1));
    }
    let state = read_u32(AXFX_HEAP_STATE) as usize;
    if read_u32(state + 4) == 0 {
        platform::call2(MEM_FREE_BY_STATE_TO_FRM_HEAP, read_u32(state), 3);
    }
}

/// Makes a player with no sounds and a limit of one.
///
/// # Original (untabled)
/// - Address: `0x80269A30`
/// - `nw4r::snd::detail::ExternalSoundPlayer::ExternalSoundPlayer()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn external_sound_player_ctor_80269a30(this: usize) -> u32 {
    init_link_list(this);
    write_u32(this + 0xC, 1);
    this as u32
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026A730`
/// - `nw4r::snd::FxChorus::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_chorus_assign_work_buffer_8026a730(this: usize, buffer: u32, size: u32) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x10) as u32,
        buffer,
        size,
    )
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026AC00`
/// - `nw4r::snd::FxChorusDpl2::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_chorus_dpl2_assign_work_buffer_8026ac00(
    this: usize,
    buffer: u32,
    size: u32,
) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x14) as u32,
        buffer,
        size,
    )
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026B220`
/// - `nw4r::snd::FxDelay::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_delay_assign_work_buffer_8026b220(this: usize, buffer: u32, size: u32) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x10) as u32,
        buffer,
        size,
    )
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026B730`
/// - `nw4r::snd::FxDelayDpl2::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_delay_dpl2_assign_work_buffer_8026b730(
    this: usize,
    buffer: u32,
    size: u32,
) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x14) as u32,
        buffer,
        size,
    )
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026BDF0`
/// - `nw4r::snd::FxReverbHi::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_reverb_hi_assign_work_buffer_8026bdf0(this: usize, buffer: u32, size: u32) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x10) as u32,
        buffer,
        size,
    )
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026C420`
/// - `nw4r::snd::FxReverbHiDpl2::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_reverb_hi_dpl2_assign_work_buffer_8026c420(
    this: usize,
    buffer: u32,
    size: u32,
) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x14) as u32,
        buffer,
        size,
    )
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026CBE0`
/// - `nw4r::snd::FxReverbStd::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_reverb_std_assign_work_buffer_8026cbe0(
    this: usize,
    buffer: u32,
    size: u32,
) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x10) as u32,
        buffer,
        size,
    )
}

/// Hands the work buffer to the effect's Axfx implementation.
///
/// # Original (untabled)
/// - Address: `0x8026D1E0`
/// - `nw4r::snd::FxReverbStdDpl2::AssignWorkBuffer(void *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn fx_reverb_std_dpl2_assign_work_buffer_8026d1e0(
    this: usize,
    buffer: u32,
    size: u32,
) -> u32 {
    platform::call3(
        AXFX_IMPL_ASSIGN_WORK_BUFFER,
        (this + 0x14) as u32,
        buffer,
        size,
    )
}

/// Updates the sequence player for this sound frame.
///
/// # Original (untabled)
/// - Address: `0x8026E200`
/// - `nw4r::snd::detail::SeqPlayer::OnUpdateFrameSoundThread()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn seq_player_on_update_frame_sound_thread_8026e200(this: u32) {
    platform::call1(0x8027_1D20, this);
}

/// Hands a note-on command to the track.
///
/// # Original (untabled)
/// - Address: `0x8026F2B0`
/// - `nw4r::snd::detail::MmlParser::NoteOnCommandProc(MmlSeqTrack *, int, int, long, bool) const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn mml_parser_note_on_command_proc_8026f2b0(
    _this: u32,
    track: u32,
    key: u32,
    velocity: u32,
    length: u32,
    tie: u32,
) -> u32 {
    platform::call5(0x8027_3DD0, track, key, velocity, length, tie)
}

/// Runs the track's parser for this tick.
///
/// # Original (untabled)
/// - Address: `0x8026F4C0`
/// - `nw4r::snd::detail::MmlSeqTrack::Parse(bool)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn mml_seq_track_parse_8026f4c0(this: usize, do_note_on: u32) -> u32 {
    platform::call3(0x8026_E2B0, read_u32(this + 0xCC), this as u32, do_note_on)
}

/// Counts the free sequence tracks.
///
/// # Original (untabled)
/// - Address: `0x8026F640`
/// - `nw4r::snd::detail::MmlSeqTrackAllocator::GetAllocatableTrackCount() const`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn mml_seq_track_allocator_get_allocatable_track_count_8026f640(this: usize) -> u32 {
    platform::call1(0x8026_DA40, (this + 8) as u32)
}

/// Starts a speaker command: turn on, start play or turn off.
///
/// # Original (untabled)
/// - Address: `0x80270370`
/// - `nw4r::snd::RemoteSpeaker::ExecCommand(SpeakerCommand)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn remote_speaker_exec_command_80270370(this: usize, command: u32) {
    let (state, speaker_control, done) = match command {
        1 => (1, 1, 0x8027_0720),
        2 => (3, 4, 0x8027_0830),
        3 => (5, 0, 0x8027_0920),
        _ => return,
    };
    write_u8(this + 4, 1);
    write_u8(this + 5, 1);
    write_u32(this + 8, state);
    platform::call3(
        WPAD_CONTROL_SPEAKER,
        read_u32(this + 0x34),
        speaker_control,
        done,
    );
}

/// Reports the cancelled load to the task's callback.
///
/// # Original (untabled)
/// - Address: `0x80272B90`
/// - `nw4r::snd::detail::SeqSound::SeqLoadTask::Cancel()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn seq_load_task_cancel_80272b90(this: usize) {
    let callback = read_u32(this + 0x1C);
    if callback != 0 {
        platform::call3(callback as usize, 0, 0, read_u32(this + 0x20));
    }
}

/// Makes an empty intrusive list: size 0, both ends at the sentinel node.
///
/// # Original (untabled)
/// - Address: `0x80277850`
/// - `nw4r::ut::LinkList<nw4r::snd::detail::SeqSound, 240>::LinkList()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn seq_sound_list_ctor_80277850(this: usize) -> u32 {
    init_link_list(this);
    this as u32
}

/// Makes an empty intrusive list: size 0, both ends at the sentinel node.
///
/// # Original (untabled)
/// - Address: `0x802778D0`
/// - `nw4r::ut::LinkList<nw4r::snd::detail::StrmSound, 240>::LinkList()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn strm_sound_list_ctor_802778d0(this: usize) -> u32 {
    init_link_list(this);
    this as u32
}

/// Makes an empty intrusive list: size 0, both ends at the sentinel node.
///
/// # Original (untabled)
/// - Address: `0x80277950`
/// - `nw4r::ut::LinkList<nw4r::snd::detail::WaveSound, 240>::LinkList()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn wave_sound_list_ctor_80277950(this: usize) -> u32 {
    init_link_list(this);
    this as u32
}

/// Sets up a sound with no ambient argument.
///
/// # Original (untabled)
/// - Address: `0x80278AB0`
/// - `nw4r::snd::SoundArchivePlayer::detail_SetupSound(SoundHandle *, unsigned long, bool, const StartInfo *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn sound_archive_player_detail_setup_sound_80278ab0(
    this: u32,
    handle: u32,
    sound_id: u32,
    hold: u32,
    start_info: u32,
) -> u32 {
    platform::call7(0x8027_8AD0, this, handle, sound_id, 0, 0, hold, start_info)
}

/// Adjusts `this` from the `SoundStartable` base.
///
/// # Original (untabled)
/// - Address: `0x8027A140`
/// - `@12@nw4r::snd::SoundArchivePlayer::detail_SetupSound(SoundHandle *, unsigned long, bool, const StartInfo *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn sound_archive_player_detail_setup_sound_thunk_8027a140(
    this: u32,
    handle: u32,
    sound_id: u32,
    hold: u32,
    start_info: u32,
) -> u32 {
    platform::call5(
        0x8027_8AB0,
        this.wrapping_sub(12),
        handle,
        sound_id,
        hold,
        start_info,
    )
}

/// Makes an empty intrusive list: size 0, both ends at the sentinel node.
///
/// # Original (untabled)
/// - Address: `0x8027A5F0`
/// - `nw4r::ut::LinkList<nw4r::snd::detail::BasicSound, 256>::LinkList()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn basic_sound_list_ctor_8027a5f0(this: usize) -> u32 {
    init_link_list(this);
    this as u32
}

/// Destroys a static array of 128 twelve-byte elements.
///
/// # Original (untabled)
/// - Address: `0x8027AB90`
/// - `__arraydtor$4226`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn arraydtor_4226_8027ab90() {
    platform::call4(DESTROY_ARR, 0x803F_CCB0, 0x8027_A610, 12, 128);
}

/// Makes an idle stream-data load task.
///
/// # Original (untabled)
/// - Address: `0x8027F150`
/// - `nw4r::snd::detail::StrmPlayer::StrmDataLoadTask::StrmDataLoadTask()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn strm_data_load_task_ctor_8027f150(this: usize) -> u32 {
    write_u32(this + 4, 0);
    write_u32(this + 8, 0);
    write_u8(this + 0xC, 0);
    write_u32(this, STRM_DATA_LOAD_TASK_VTABLE);
    for offset in [0x10, 0x14, 0x18, 0x1C, 0x20] {
        write_u32(this + offset, 0);
    }
    write_u32(this + 0x24, u32::MAX);
    write_u8(this + 0x28, 0);
    write_u32(this + 0x2C, 0);
    write_u32(this + 0x30, 0);
    this as u32
}

/// Makes an empty intrusive list: size 0, both ends at the sentinel node.
///
/// # Original (untabled)
/// - Address: `0x8027FF40`
/// - `nw4r::ut::LinkList<nw4r::snd::detail::Task, 4>::LinkList()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn task_list_ctor_8027ff40(this: usize) -> u32 {
    init_link_list(this);
    this as u32
}

/// Orders two effects by their depth in the sort camera's view.
///
/// # Original (untabled)
/// - Address: `0x80286F00`
/// - `nw4r::ef::EffectSystem::SortEffectOperatorZ(const Effect *, const Effect *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn effect_system_sort_effect_operator_z_80286f00(a: usize, b: usize) -> u32 {
    let matrix = |offset: usize| f64::from(read_f32(SORT_CAMERA_MATRIX + offset));
    let position = |effect: usize, offset: usize| f64::from(read_f32(effect + offset));
    let (m20, m21, m22, m23) = (matrix(0x20), matrix(0x24), matrix(0x28), matrix(0x2C));
    let depth = |x: f64, y: f64, z: f64| {
        let xy = fadds(f64::from(fmuls(m20, x)), f64::from(fmuls(m21, y)));
        f64::from(fadds(f64::from(fmuls(m22, z)), f64::from(xy)))
    };
    let a_sum = depth(position(a, 0x60), position(a, 0x70), position(a, 0x80));
    let b_sum = depth(position(b, 0x60), position(b, 0x70), position(b, 0x80));
    let a_depth = fadds(m23, a_sum);
    let b_depth = fadds(m23, b_sum);
    if a_depth == b_depth {
        return 0;
    }
    let zero = read_f32(EF_ZERO);
    // Effects on the far side of the camera plane sort the other way round.
    let before = if a_depth < zero {
        if b_depth < zero {
            a_depth < b_depth
        } else {
            true
        }
    } else if b_depth < zero {
        false
    } else {
        a_depth > b_depth
    };
    let zero = read_f32(EF_ZERO);
    let reversed = if zero == read_f32(SORT_CAMERA_MATRIX + 0x38) {
        read_f32(SORT_CAMERA_MATRIX + 0x5C) < zero
    } else {
        read_f32(SORT_CAMERA_MATRIX + 0x58) > zero
    };
    u32::from(before != reversed)
}

/// Returns the oldest living particle, or null.
///
/// # Original (untabled)
/// - Address: `0x8029CEC0`
/// - `nw4r::ef::DrawStrategyImpl::GetFirstDrawParticle_EldersFirst(ParticleManager *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn draw_strategy_get_first_particle_elders_first_8029cec0(manager: usize) -> u32 {
    let mut particle = read_u32(manager + 0x38);
    while particle != 0 && read_u32(particle as usize + 0xC) != 1 {
        let link = usize::from(read_u16(manager + 0x42));
        particle = read_u32(particle as usize + link + 4);
    }
    particle
}

/// Returns the youngest living particle, or null.
///
/// # Original (untabled)
/// - Address: `0x8029CEF0`
/// - `nw4r::ef::DrawStrategyImpl::GetFirstDrawParticle_YoungersFirst(ParticleManager *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn draw_strategy_get_first_particle_youngers_first_8029cef0(manager: usize) -> u32 {
    let mut particle = read_u32(manager + 0x3C);
    if particle != 0 && read_u32(particle as usize + 0xC) != 1 {
        let link = usize::from(read_u16(manager + 0x42));
        loop {
            particle = read_u32(particle as usize + link);
            if particle == 0 || read_u32(particle as usize + 0xC) == 1 {
                break;
            }
        }
    }
    particle
}

/// Returns the next younger living particle, or null.
///
/// # Original (untabled)
/// - Address: `0x8029CF40`
/// - `nw4r::ef::DrawStrategyImpl::GetNextDrawParticle_EldersFirst(ParticleManager *, Particle *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn draw_strategy_get_next_particle_elders_first_8029cf40(
    manager: usize,
    current: usize,
) -> u32 {
    let mut particle = current as u32;
    loop {
        let link = usize::from(read_u16(manager + 0x42));
        particle = read_u32(particle as usize + link + 4);
        if particle == 0 || read_u32(particle as usize + 0xC) == 1 {
            return particle;
        }
    }
}

/// Returns the next older living particle, or null.
///
/// # Original (untabled)
/// - Address: `0x8029CF80`
/// - `nw4r::ef::DrawStrategyImpl::GetNextDrawParticle_YoungersFirst(ParticleManager *, Particle *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn draw_strategy_get_next_particle_youngers_first_8029cf80(
    manager: usize,
    current: usize,
) -> u32 {
    let mut particle = current as u32;
    loop {
        let link = usize::from(read_u16(manager + 0x42));
        particle = read_u32(particle as usize + link);
        if particle == 0 || read_u32(particle as usize + 0xC) == 1 {
            return particle;
        }
    }
}

/// Draws the particles with the routine for the emitter's particle type.
///
/// # Original (untabled)
/// - Address: `0x8029D300`
/// - `nw4r::ef::DrawBillboardStrategy::Draw(const DrawInfo &, ParticleManager *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn draw_billboard_strategy_draw_8029d300(this: u32, draw_info: u32, manager: usize) {
    let resource = read_u32(manager + 0x24) as usize;
    let target = match read_u8(resource + 0x149) {
        0 | 3 => 0x8029_D340,
        1 => 0x8029_DD40,
        2 => 0x8029_E5B0,
        _ => return,
    };
    platform::call3(target, this, draw_info, manager as u32);
}

/// Copies the emitter's design direction.
///
/// # Original (untabled)
/// - Address: `0x8029F060`
/// - `nw4r::ef::DrawStrategyImpl::CalcAhead_EmitterDesign(VEC3 *, AheadContext *, Particle *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn draw_strategy_calc_ahead_emitter_design_8029f060(out: usize, context: usize) {
    for component in [0, 4, 8] {
        write_u32(out + component, read_u32(context + 0x98 + component));
    }
}

/// Makes an opaque white colour.
///
/// # Original (untabled)
/// - Address: `0x802AD910`
/// - `nw4r::ut::Color::Color()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn color_ctor_802ad910(this: usize) -> u32 {
    write_u32(this, 0xFFFF_FFFF);
    this as u32
}

/// Counts one file of an archive directory.
///
/// # Original (untabled)
/// - Address: `0x802B7810`
/// - `EGG::countFileCallbackFunc(void *, void *, unsigned long, const ARCDirEntry *, const char *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn count_file_callback_802b7810(count: usize, file: u32) {
    if file != 0 {
        write_u32(count, read_u32(count).wrapping_add(1));
    }
}

/// Appends one file of an archive directory to the caller's array.
///
/// # Original (untabled)
/// - Address: `0x802B7870`
/// - `EGG::getFileArrayCallbackFunc(void *, void *, unsigned long, const ARCDirEntry *, const char *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn get_file_array_callback_802b7870(list: usize, file: u32) {
    let array = read_u32(list) as usize;
    let count = read_u32(list + 8) as usize;
    if file != 0 {
        let index = read_u32(count) as usize;
        write_u32(array.wrapping_add(index.wrapping_mul(4)), file);
        write_u32(count, read_u32(count).wrapping_add(1));
    }
}

/// Posts a finished read's result to the file's message queue.
///
/// # Original (untabled)
/// - Address: `0x802B7EB0`
/// - `EGG::DvdFile::doneProcess(long, DVDFileInfo *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn dvd_file_done_process_802b7eb0(result: u32, file_info: usize) {
    let file = read_u32(file_info + 0x3C);
    platform::call3(OS_SEND_MESSAGE, file.wrapping_add(0xA0), result, 0);
}

/// Frees one block while walking a heap.
///
/// # Original (untabled)
/// - Address: `0x802B9720`
/// - `EGG::ExpHeap::free_all_visitor(void *, MEMiHeapHead *, unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn exp_heap_free_all_visitor_802b9720(block: u32, heap: u32) {
    platform::call2(MEM_FREE_TO_EXP_HEAP, heap, block);
}

/// Runs the thread object's virtual `run`.
///
/// # Original (untabled)
/// - Address: `0x802BA860`
/// - `EGG::Thread::start(void *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn thread_start_802ba860(thread: usize) -> u32 {
    let vtable = read_u32(thread) as usize;
    platform::call1(read_u32(vtable + 0xC) as usize, thread as u32)
}

/// Allocates from the controller module's allocator.
///
/// # Original (untabled)
/// - Address: `0x802BD400`
/// - `EGG::@unnamed@eggController_cpp@::alloc(unsigned long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn controller_alloc_802bd400(size: u32) -> u32 {
    let allocator = read_u32(CONTROLLER_ALLOCATOR);
    let vtable = read_u32(allocator as usize + 0x10) as usize;
    platform::call2(read_u32(vtable + 0xC) as usize, allocator, size)
}

/// Links `node` between this node and its `+4` neighbour.
///
/// # Original (untabled)
/// - Address: `0x802BE800`
/// - `EGG::ListNode::insertBefore(ListNode *)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn list_node_insert_before_802be800(this: usize, node: usize) {
    let neighbour = read_u32(this + 4);
    write_u32(this + 4, node as u32);
    write_u32(node + 8, this as u32);
    write_u32(node + 4, neighbour);
    write_u32(neighbour as usize + 8, node as u32);
}

/// Sets the corners from a left-upper point and a size.
///
/// # Original (untabled)
/// - Address: `0x802BFFF0`
/// - `EGG::Viewport::setLUAndWH(float, float, float, float)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn viewport_set_lu_and_wh_802bfff0(
    this: usize,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) {
    let right = fadds(f64::from(x), f64::from(width));
    write_f32(this, x);
    let bottom = fadds(f64::from(y), f64::from(height));
    write_f32(this + 4, y);
    write_f32(this + 8, right);
    write_f32(this + 0xC, bottom);
    platform::call1(0x802C_0010, this as u32);
}

/// Sets the screen rectangle and canvas mode and marks the screen dirty.
///
/// # Original (untabled)
/// - Address: `0x802D1210`
/// - `EGG::Screen::Reset(float, float, float, float, EGG::Frustum::CanvasMode)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn screen_reset_802d1210(
    this: usize,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    mode: u32,
) {
    let old_mode = read_u32(this + 4);
    let flags = read_u16(this + 0x34) | 1;
    write_f32(this + 0x40, x);
    write_f32(this + 0x44, y);
    write_f32(this + 8, width);
    write_u16(this + 0x34, flags);
    write_f32(this + 0xC, height);
    if mode != old_mode {
        write_u16(this + 0x34, flags);
        write_u32(this + 4, mode);
    }
}

/// Makes an effect holder with nothing attached.
///
/// # Original (untabled)
/// - Address: `0x802D4BE0`
/// - `EGG::AudioFx::AudioFx()`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn audio_fx_ctor_802d4be0(this: usize) -> u32 {
    write_u32(this + 0xC, 0);
    write_u32(this, 0);
    write_u32(this + 4, 0);
    this as u32
}

/// Retries the speaker shutdown until it succeeds or the controller is gone.
///
/// # Original (untabled)
/// - Address: `0x802D6A40`
/// - `EGG::AudioRmtSpeakerMgr::shutdownCallbackDirect(long, long)`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn audio_rmt_speaker_shutdown_callback_direct_802d6a40(channel: u32, result: i32) {
    if result != -1 && result != 0 {
        platform::call2(0x802D_68E0, channel, 0x802D_6A40);
    }
}

/// Tells whether two pointers to member functions differ.
///
/// # Original (untabled)
/// - Address: `0x802DCBC0`
/// - `__ptmf_cmpr`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn ptmf_cmpr_802dcbc0(a: usize, b: usize) -> u32 {
    let words = |at: usize| (read_u32(at), read_u32(at + 4), read_u32(at + 8));
    u32::from(words(a) != words(b))
}

/// Reads, pushes back or tests the end of `sscanf`'s input string.
///
/// # Original (untabled)
/// - Address: `0x802E18B0`
/// - `__StringRead`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn string_read_802e18b0(state: usize, character: u32, operation: u32) -> u32 {
    match operation {
        0 => {
            let at = read_u32(state);
            let byte = read_u8(at as usize);
            if byte == 0 {
                write_u32(state + 4, 1);
                u32::MAX
            } else {
                write_u32(state, at.wrapping_add(1));
                u32::from(byte)
            }
        }
        1 => {
            if read_u32(state + 4) == 0 {
                write_u32(state, read_u32(state).wrapping_sub(1));
            } else {
                write_u32(state + 4, 0);
            }
            character
        }
        2 => read_u32(state + 4),
        _ => 0,
    }
}

/// Reports success; there is nothing to shut down.
///
/// # Original (untabled)
/// - Address: `0x802E8968`
/// - `gdev_cc_shutdown`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn gdev_cc_shutdown_802e8968() -> u32 {
    0
}

/// Opens the debugger channel once.
///
/// # Original (untabled)
/// - Address: `0x802E8970`
/// - `gdev_cc_open`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn gdev_cc_open_802e8970() -> u32 {
    if read_u32(GDEV_CC_OPEN_FLAG) != 0 {
        -10005i32 as u32
    } else {
        write_u32(GDEV_CC_OPEN_FLAG, 1);
        0
    }
}

/// Reports success; the channel stays open.
///
/// # Original (untabled)
/// - Address: `0x802E8994`
/// - `gdev_cc_close`
///
/// # Safety
/// Guest pointers and guest state must be as the original expects.
pub unsafe fn gdev_cc_close_802e8994() -> u32 {
    0
}
