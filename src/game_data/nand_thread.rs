//! `dNandThread_c`: the thread that writes and reads the save files on the
//! Wii's NAND (15 functions, `0x800CEC10..0x800CFBC0`).
//!
//! The game posts a command (`cmdExistCheck`, `cmdSave`, ...) only while the
//! worker's mutex is free, then signals its condition; the worker runs the step
//! and leaves the result in `nand_error`. Start at [`save_task_create`], then
//! [`save_task_wait_and_start`] and [`save_read`] (`save`).
//!
//! The save file is one `0x3FA0`-byte image: the `dMj2dHeader_c`, three
//! `dMj2dGame_c` saves and three quick saves, each ending in its own CRC.
//! Layout: `layouts/ui/dNandThread_c.json`. Older Rust names in this module
//! are wrong about direction (`save_read` writes, `save_verify` loads); the
//! doc comments give the game's names.

#![allow(unused_imports)]

use crate::game::layouts::{DMj2dGame, DMj2dHeader, DNandThread, DSaveMng};
use crate::game::scene::{
    G_BANNER_HEADER_FLAGS, G_BANNER_ICON, G_BANNER_IMAGE, G_BANNER_NAME_ALT, G_BANNER_WORK,
    G_RESOURCE_MANAGER, G_SAVE_BUFFER, G_SAVE_SOURCE as G_SAVE_MNG, G_SAVE_STAMP, G_SAVE_TASK,
    STR_BANNER_FILE, STR_BANNER_TMP, STR_SAVE_BANNER, STR_SAVE_BANNER_BTI, STR_SAVE_FILE,
};
use crate::platform;

// The save image in `G_SAVE_BUFFER`.
/// Offset of the three save files.
const IMAGE_SAVES: usize = 0x6A0;
/// Offset of the three quick saves.
const IMAGE_TEMPS: usize = 0x2320;
const IMAGE_SIZE: u32 = 0x3FA0;
/// Save files (and quick saves).
const FILES: u32 = 3;
/// Offset of a CRC inside the header and inside a save file.
const HEADER_CRC: usize = 0x69C;
const GAME_CRC: usize = 0x97C;
/// The banner: `0xA0` of header, a `0x6000` image and `0x1200` of icons.
const BANNER_SIZE: u32 = 0x72A0;
const BANNER_IMAGE_SIZE: u32 = 0x6000;
const BANNER_ICON_SIZE: u32 = 0x1200;
/// Scratch buffer `NANDSafeOpen` works in.
const SAFE_WORK: u32 = 0x8035_9CC0;
const SAFE_WORK_SIZE: u32 = 0x4000;
/// Bytes to hold a `NANDFileInfo` on the stack.
const FILE_INFO_SIZE: usize = 0x90;

/// `command`: check that the save files exist.
const CMD_EXIST_CHECK: u32 = 1;
/// `command`: check the free space.
pub(crate) const CMD_SPACE_CHECK: u32 = 2;
/// `command`: delete the save files.
pub(crate) const CMD_DELETE: u32 = 3;
/// `command`: load the save.
pub(crate) const CMD_LOAD: u32 = 5;
/// `command`: write the save.
const CMD_SAVE: u32 = 4;

// `nand_error` values, from [`save_result_to_state`].
pub(crate) const ERROR_NONE: u32 = 0;
pub(crate) const ERROR_CORRUPT: u32 = 1;
const ERROR_MAX_BLOCKS: u32 = 2;
const ERROR_MAX_FILES: u32 = 3;
const ERROR_BUSY: u32 = 4;
pub(crate) const ERROR_FATAL: u32 = 5;
/// The file fails its authentication; the banner and saves are redone.
const ERROR_BROKEN_FILE: u32 = 6;
const ERROR_NO_FREE_BLOCKS: u32 = 7;
const ERROR_NO_FREE_INODES: u32 = 8;

/// `NAND_TYPE_FILE`, from `NANDGetType`.
const NAND_TYPE_FILE: u8 = 1;
/// `NANDCheck` answer bits that mean too few blocks, and too few inodes.
const CHECK_BLOCKS_MASK: u32 = 5;
const CHECK_INODES_MASK: u32 = 10;

// SDK and engine functions.
const MEMCPY: usize = 0x8000_4364;
const THREAD_CONSTRUCT: usize = 0x802B_A3B0;
const THREAD_DESTRUCT: usize = 0x802B_A500;
const OPERATOR_NEW: usize = 0x802B_9210;
const OPERATOR_DELETE: usize = 0x802B_9280;
const BECOME_CURRENT_HEAP: usize = 0x8016_E4F0;
const OS_GET_THREAD_PRIORITY: usize = 0x801B_5F70;
const OS_RESUME_THREAD: usize = 0x801B_5860;
const OS_INIT_MUTEX: usize = 0x801B_2E20;
const OS_TRY_LOCK_MUTEX: usize = 0x801B_3080;
const OS_UNLOCK_MUTEX: usize = 0x801B_2F40;
const OS_INIT_COND: usize = 0x801B_3140;
const OS_SIGNAL_COND: usize = 0x801B_3230;
const NAND_CREATE: usize = 0x801D_84E0;
const NAND_DELETE: usize = 0x801D_87E0;
const NAND_READ: usize = 0x801D_89F0;
const NAND_WRITE: usize = 0x801D_8AE0;
const NAND_MOVE: usize = 0x801D_8FD0;
const NAND_GET_LENGTH: usize = 0x801D_9040;
const NAND_OPEN: usize = 0x801D_95B0;
const NAND_CLOSE: usize = 0x801D_9850;
const NAND_SAFE_OPEN: usize = 0x801D_9950;
const NAND_SAFE_CLOSE: usize = 0x801D_9D10;
/// unknown: takes the file info after a broken-file error.
const NAND_DISCARD: usize = 0x801D_9F60;
const NAND_GET_HOME_DIR: usize = 0x801D_AAF0;
const NAND_GET_TYPE: usize = 0x801D_AE70;
const NAND_INIT_BANNER: usize = 0x801D_AFA0;
const NAND_CHECK: usize = 0x801D_B140;
/// CRC of `(data, length)`.
const CALC_CRC: usize = 0x8015_F130;
const GET_SAVE_GAME: usize = 0x800E_0380;
const GET_TEMP_GAME: usize = 0x800E_03B0;
/// Looks up a message string by its id.
const GET_MESSAGE: usize = 0x800C_DC40;
/// Looks up a texture in a loaded archive: `(archive, dir, name)`.
const GET_ARC_FILE: usize = 0x800D_F180;
/// Message id of the banner's title and comment.
const BANNER_TEXT_MESSAGE: u32 = 0x15F91;

/// Returns the save image buffer (`dNandThread_c::getSaveData`).
///
/// # Original
/// - `0x800CFBB0` (12 bytes).
pub unsafe fn nand_thread_get_save_data() -> usize {
    G_SAVE_BUFFER
}

/// Constructs the thread object, fills the save image from the save manager's
/// header and six records, and publishes the object
/// (`dNandThread_c::dNandThread_c`).
///
/// # Original
/// - `0x800CEC10` (280 bytes).
///
/// # Arguments
/// - `memory`: `0x80` bytes of storage.
/// - `priority`: thread priority.
/// - `arg`: forwarded to the thread constructor.
///
/// # Safety
/// The save manager must be live.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn save_task_construct(memory: usize, priority: u32, arg: u32) -> usize {
    const WORKER_STACK: u32 = 0x4000;
    const VTABLE_NAND_THREAD: u32 = 0x8031_7A30;
    // Vtables of the member at `+0x50`, stored while it is built.
    const VTABLE_MEMBER_BASE: u32 = 0x8031_7A54;
    const VTABLE_MEMBER: u32 = 0x8031_7A48;
    let task = memory;
    platform::call5(THREAD_CONSTRUCT, task as u32, WORKER_STACK, 0, priority, arg);
    let thread = DNandThread::at(task);
    platform::write_u32(task + DNandThread::OFFSET_VPTR, VTABLE_NAND_THREAD);
    thread.set_unk_50(VTABLE_MEMBER_BASE);
    platform::call1(OS_INIT_MUTEX, thread.mutex_addr());
    thread.set_unk_50(VTABLE_MEMBER);
    platform::call1(OS_INIT_COND, thread.cond_addr());
    thread.set_command(0);
    let save_mng = platform::read_u32(G_SAVE_MNG) as usize;
    platform::write_u32(G_SAVE_TASK, task as u32);
    // Built on the stack; the last 0x20 bytes are padding and not copied.
    let mut image = platform::GuestLocal::new([0u8; 0x3FC0]);
    platform::call3(
        MEMCPY,
        image.as_mut_ptr() as u32,
        (save_mng + DSaveMng::OFFSET_HEADER) as u32,
        DMj2dHeader::SIZE as u32,
    );
    for file in 0..FILES {
        let save = platform::call2(GET_SAVE_GAME, save_mng as u32, file);
        platform::call3(
            MEMCPY,
            image.as_mut_ptr().add(IMAGE_SAVES + file as usize * DMj2dGame::SIZE) as u32,
            save,
            DMj2dGame::SIZE as u32,
        );
        let temp = platform::call2(GET_TEMP_GAME, save_mng as u32, file);
        platform::call3(
            MEMCPY,
            image.as_mut_ptr().add(IMAGE_TEMPS + file as usize * DMj2dGame::SIZE) as u32,
            temp,
            DMj2dGame::SIZE as u32,
        );
    }
    platform::call3(MEMCPY, G_SAVE_BUFFER as u32, image.as_ptr() as u32, IMAGE_SIZE);
    task
}

/// Destroys the thread object (`dNandThread_c::~dNandThread_c`), freeing it
/// when `free` is positive.
///
/// # Original
/// - `0x800CEDB0` (100 bytes).
///
/// # Returns
/// `task`.
///
/// # Safety
/// `task` must be null or a live thread object.
pub unsafe fn save_task_destroy(task: usize, free: i32) -> usize {
    if task != 0 {
        platform::write_u32(G_SAVE_TASK, 0);
        platform::call2(THREAD_DESTRUCT, task as u32, 0);
        if free > 0 {
            platform::call1(OPERATOR_DELETE, task as u32);
        }
    }
    task
}

/// Posts an existence check if the worker is idle
/// (`dNandThread_c::cmdExistCheck`).
///
/// # Original
/// - `0x800CEE20` (112 bytes).
///
/// # Returns
/// Whether the command was posted.
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_task_wait_and_start(task: usize) -> bool {
    let thread = DNandThread::at(task);
    let idle = platform::call1(OS_TRY_LOCK_MUTEX, thread.mutex_addr()) != 0;
    if idle {
        thread.set_nand_error(ERROR_NONE);
        thread.set_files_exist(0);
        thread.set_command(CMD_EXIST_CHECK);
        platform::call1(OS_UNLOCK_MUTEX, thread.mutex_addr());
        platform::call1(OS_SIGNAL_COND, thread.cond_addr());
    }
    idle
}

/// Copies `buffer` into the save image and posts a save if the worker is idle
/// (inferred `dNandThread_c::cmdSave`).
///
/// # Original
/// - `0x800CF080` (144 bytes).
///
/// # Returns
/// Whether the command was posted.
///
/// # Safety
/// `buffer` must hold a whole save image.
pub unsafe fn save_task_submit(task: usize, buffer: usize) -> bool {
    let thread = DNandThread::at(task);
    let idle = platform::call1(OS_TRY_LOCK_MUTEX, thread.mutex_addr()) != 0;
    if idle {
        thread.set_nand_error(ERROR_NONE);
        thread.set_command(CMD_SAVE);
        platform::call3(MEMCPY, G_SAVE_BUFFER as u32, buffer as u32, IMAGE_SIZE);
        platform::call1(OS_UNLOCK_MUTEX, thread.mutex_addr());
        platform::call1(OS_SIGNAL_COND, thread.cond_addr());
    }
    idle
}

/// Allocates the thread in `heap` at one priority above the caller's and starts
/// it (`dNandThread_c::create`).
///
/// # Original
/// - `0x800CFAB0` (120 bytes).
///
/// # Safety
/// The allocator and OS must be running.
///
/// # Confidence
/// high - checked against the listing. A failed allocation reads address 8,
/// as the original does.
pub unsafe fn save_task_create(heap: u32) {
    let previous = platform::call1(BECOME_CURRENT_HEAP, heap);
    let memory = platform::call1(OPERATOR_NEW, DNandThread::SIZE as u32);
    let mut task = 0usize;
    if memory != 0 {
        // `OSGetCurrentThread` ignores r3, which still holds `memory`.
        let current = platform::call1(0x801B_4B30, memory);
        let priority = platform::call1(OS_GET_THREAD_PRIORITY, current);
        task = save_task_construct(memory as usize, priority.wrapping_sub(1), 0);
    }
    platform::call1(BECOME_CURRENT_HEAP, previous);
    platform::call1(OS_RESUME_THREAD, DNandThread::at(task).os_thread());
}

/// Records a NAND result as `nand_error` (`dNandThread_c::setNandError`).
///
/// # Original
/// - `0x800CFB30` (128 bytes).
///
/// # Arguments
/// - `result`: an SDK `NAND_RESULT_*` code.
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_result_to_state(task: usize, result: u32) {
    let error: u32 = match result as i32 {
        -15 | -5 => ERROR_BROKEN_FILE, // AUTHENTICATION, ECC_CRIT
        -12 | -6 | 0 => ERROR_NONE,    // NOEXISTS, EXISTS, OK
        -11 => ERROR_MAX_FILES,
        -9 => ERROR_MAX_BLOCKS,
        -4 => ERROR_CORRUPT,
        -3 | -2 => ERROR_BUSY, // BUSY, ALLOC_FAILED
        _ => ERROR_FATAL,
    };
    DNandThread::at(task).set_nand_error(error);
}

/// Checks whether both save files exist and sets `files_exist`
/// (`dNandThread_c::existCheck`).
///
/// # Original
/// - `0x800CEE90` (216 bytes).
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_check_files(task: usize) {
    let thread = DNandThread::at(task);
    let mut kind = platform::GuestLocal::new([0u8; 12]);
    let mut found = 0u32;
    let mut result = platform::call2(NAND_GET_TYPE, STR_SAVE_FILE, kind.as_mut_ptr() as u32);
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        return;
    }
    if result == 0 && kind[0] == NAND_TYPE_FILE {
        found = 1;
    }
    result = platform::call2(NAND_GET_TYPE, STR_BANNER_FILE, kind.as_mut_ptr() as u32);
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        return;
    }
    if result == 0 && kind[0] == NAND_TYPE_FILE {
        found += 1;
    }
    if found == 2 {
        thread.set_files_exist(1);
    }
}

/// Checks there is room for the two files (`dNandThread_c::spaceCheck`).
///
/// # Original
/// - `0x800CEFE0` (148 bytes).
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_check_nand_space(task: usize) {
    const BLOCKS_NEEDED: u32 = 3;
    const INODES_NEEDED: u32 = 2;
    let thread = DNandThread::at(task);
    // The answer word starts as -1.
    let mut answer = platform::GuestLocal::new([0xFFFF_FFFFu32; 4]);
    let result = platform::call3(
        NAND_CHECK,
        BLOCKS_NEEDED,
        INODES_NEEDED,
        answer.as_mut_ptr() as u32,
    );
    save_result_to_state(task, result);
    if thread.nand_error() == ERROR_NONE && result == 0 {
        if (answer[0] & CHECK_BLOCKS_MASK) != 0 {
            thread.set_nand_error(ERROR_NO_FREE_BLOCKS);
        } else if (answer[0] & CHECK_INODES_MASK) != 0 {
            thread.set_nand_error(ERROR_NO_FREE_INODES);
        }
    }
}

/// Writes `banner.bin`: creates it in `/tmp`, fills it, then moves it into the
/// game's home directory (`dNandThread_c::createBanner`).
///
/// # Original
/// - `0x800CF290` (376 bytes).
///
/// # Returns
/// `0` on success, `1` on any error.
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_read_banner(task: usize) -> u32 {
    /// `NAND_PERM_RWALL` for owner, group and others.
    const PERMISSIONS: u32 = 0x3C;
    /// `NAND_ACCESS_WRITE`.
    const ACCESS_WRITE: u32 = 2;
    let thread = DNandThread::at(task);
    let mut info = platform::GuestLocal::new([0u8; FILE_INFO_SIZE]);
    let mut result = platform::call3(NAND_CREATE, STR_BANNER_TMP, PERMISSIONS, 0);
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        return 1;
    }
    result = platform::call3(NAND_OPEN, STR_BANNER_TMP, info.as_mut_ptr() as u32, ACCESS_WRITE);
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        return 1;
    }
    let written = save_build_banner_buffer(task, info.as_mut_ptr() as usize);
    if written != BANNER_SIZE {
        save_result_to_state(task, written);
        return 1;
    }
    // r4 still holds the size just compared.
    result = platform::call2(NAND_CLOSE, info.as_mut_ptr() as u32, BANNER_SIZE);
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        return 1;
    }
    let mut home_dir = platform::GuestLocal::new([0u32; 16]);
    result = platform::call1(NAND_GET_HOME_DIR, home_dir.as_mut_ptr() as u32);
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        return 1;
    }
    result = platform::call2(NAND_MOVE, STR_BANNER_TMP, home_dir.as_mut_ptr() as u32);
    save_result_to_state(task, result);
    (thread.nand_error() != ERROR_NONE) as u32
}

/// Builds the banner (title, image and icon) and writes it to the open file
/// (`dNandThread_c::writeBanner`).
///
/// # Original
/// - `0x800CF410` (264 bytes).
///
/// # Arguments
/// - `info`: the open `NANDFileInfo`.
///
/// # Returns
/// `NANDWrite`'s result: the bytes written, or an error.
///
/// # Safety
/// The message and resource managers must be loaded.
pub unsafe fn save_build_banner_buffer(_task: usize, info: usize) -> u32 {
    /// `data offset` word in a texture file header.
    const TEXTURE_DATA_OFFSET: usize = 0x1C;
    let title = platform::call2(GET_MESSAGE, BANNER_TEXT_MESSAGE, 1);
    let subtitle = platform::call2(GET_MESSAGE, BANNER_TEXT_MESSAGE, 0);
    platform::call4(NAND_INIT_BANNER, G_BANNER_WORK as u32, 0, title, subtitle);
    let resources = platform::read_u32(G_RESOURCE_MANAGER);
    let image = platform::call3(GET_ARC_FILE, resources + 4, STR_SAVE_BANNER, STR_SAVE_BANNER_BTI);
    let image_data = image + platform::read_u32(image as usize + TEXTURE_DATA_OFFSET);
    platform::call3(MEMCPY, G_BANNER_IMAGE as u32, image_data, BANNER_IMAGE_SIZE);
    let icon_name = platform::read_u32(G_BANNER_NAME_ALT);
    let icon = platform::call3(GET_ARC_FILE, resources + 4, STR_SAVE_BANNER, icon_name);
    let icon_data = icon + platform::read_u32(icon as usize + TEXTURE_DATA_OFFSET);
    platform::call3(MEMCPY, G_BANNER_ICON as u32, icon_data, BANNER_ICON_SIZE);
    let flags = platform::read_u16(G_BANNER_HEADER_FLAGS);
    platform::write_u16(G_BANNER_HEADER_FLAGS, (flags & 0xFFF0) | 2);
    platform::call3(NAND_WRITE, info as u32, G_BANNER_WORK as u32, BANNER_SIZE)
}

/// Checks the CRC of the header and of all six records in the save image
/// (`dNandThread_c::checkCRC`).
///
/// # Original
/// - `0x800CF820` (204 bytes).
///
/// # Returns
/// `1` when all match.
///
/// # Safety
/// The save image must be loaded.
pub unsafe fn save_compare_slots() -> u32 {
    let base = G_SAVE_BUFFER;
    // The header's CRC covers everything after its magic.
    let crc = platform::call2(CALC_CRC, (base + 4) as u32, (HEADER_CRC - 4) as u32);
    if crc != platform::read_u32(base + HEADER_CRC) {
        return 0;
    }
    for file in 0..FILES as usize {
        let offset = file * DMj2dGame::SIZE;
        let save = base + IMAGE_SAVES + offset;
        let crc = platform::call2(CALC_CRC, save as u32, GAME_CRC as u32);
        if crc != platform::read_u32(save + GAME_CRC) {
            return 0;
        }
        let temp = base + IMAGE_TEMPS + offset;
        let crc = platform::call2(CALC_CRC, temp as u32, GAME_CRC as u32);
        if crc != platform::read_u32(temp + GAME_CRC) {
            return 0;
        }
    }
    1
}

/// Deletes both save files (`dNandThread_c::deleteFile`).
///
/// # Original
/// - `0x800CF960` (108 bytes).
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_delete_files(task: usize) {
    let mut result = platform::call1(NAND_DELETE, STR_BANNER_FILE);
    save_result_to_state(task, result);
    if DNandThread::at(task).nand_error() == ERROR_NONE {
        result = platform::call1(NAND_DELETE, STR_SAVE_FILE);
        save_result_to_state(task, result);
    }
}

/// Writes the save image to the save file, then the banner
/// (`dNandThread_c::save`).
///
/// # Original
/// - `0x800CF110` (380 bytes).
///
/// # Returns
/// `0` on success, `1` on error, `2` to run the step again after a broken
/// file was discarded.
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_read(task: usize) -> u32 {
    const PERMISSIONS: u32 = 0x3C;
    const ACCESS_WRITE: u32 = 2;
    let thread = DNandThread::at(task);
    let mut info = platform::GuestLocal::new([0u8; FILE_INFO_SIZE]);

    let mut result = platform::call3(NAND_CREATE, STR_SAVE_FILE, PERMISSIONS, 0);
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        return 1;
    }

    result = platform::call5(
        NAND_SAFE_OPEN,
        STR_SAVE_FILE,
        info.as_mut_ptr() as u32,
        ACCESS_WRITE,
        SAFE_WORK,
        SAFE_WORK_SIZE,
    );
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        if thread.nand_error() == ERROR_BROKEN_FILE {
            let discard = platform::call1(NAND_DISCARD, info.as_mut_ptr() as u32);
            save_result_to_state(task, discard);
        }
        return 1;
    }

    let written = platform::call3(
        NAND_WRITE,
        info.as_mut_ptr() as u32,
        G_SAVE_BUFFER as u32,
        IMAGE_SIZE,
    ) as i32;
    if written < 0 {
        save_result_to_state(task, written as u32);
        if thread.nand_error() != ERROR_NONE {
            if thread.nand_error() == ERROR_BROKEN_FILE {
                let discard = platform::call1(NAND_DISCARD, info.as_mut_ptr() as u32);
                save_result_to_state(task, discard);
                if thread.nand_error() == ERROR_NONE {
                    return 2;
                }
            }
            return 1;
        }
    }

    let closed = platform::call1(NAND_SAFE_CLOSE, info.as_mut_ptr() as u32);
    save_result_to_state(task, closed);
    if thread.nand_error() != ERROR_NONE {
        return 1;
    }

    save_read_banner(task)
}

/// Reads the save file into the save image and checks its magic and
/// CRCs (`dNandThread_c::load`).
///
/// # Original
/// - `0x800CF590` (656 bytes).
///
/// # Returns
/// `0` when a good save was read, `1` on error, `2` to run the step again
/// after a broken file was discarded.
///
/// # Safety
/// `task` must be a live thread object.
pub unsafe fn save_verify(task: usize) -> u32 {
    const ACCESS_READ: u32 = 1;
    let thread = DNandThread::at(task);
    let mut info = platform::GuestLocal::new([0u8; FILE_INFO_SIZE]);
    let mut size = platform::GuestLocal::<i32>::new(0);

    let mut result = platform::call5(
        NAND_SAFE_OPEN,
        STR_SAVE_FILE,
        info.as_mut_ptr() as u32,
        ACCESS_READ,
        SAFE_WORK,
        SAFE_WORK_SIZE,
    );
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        if thread.nand_error() == ERROR_BROKEN_FILE {
            let discard = platform::call1(NAND_DISCARD, info.as_mut_ptr() as u32);
            save_result_to_state(task, discard);
        }
        return 1;
    }

    result = platform::call2(
        NAND_GET_LENGTH,
        info.as_mut_ptr() as u32,
        (size.as_mut_ptr() as *mut i32) as u32,
    );
    save_result_to_state(task, result);
    if thread.nand_error() != ERROR_NONE {
        if thread.nand_error() == ERROR_BROKEN_FILE {
            let discard = platform::call1(NAND_DISCARD, info.as_mut_ptr() as u32);
            save_result_to_state(task, discard);
        }
        return 1;
    }

    if *size != IMAGE_SIZE as i32 {
        let closed = platform::call1(NAND_SAFE_CLOSE, info.as_mut_ptr() as u32);
        save_result_to_state(task, closed);
        if thread.nand_error() == ERROR_NONE {
            thread.set_nand_error(ERROR_BROKEN_FILE);
        }
        return 1;
    }

    let read = platform::call3(
        NAND_READ,
        info.as_mut_ptr() as u32,
        G_SAVE_BUFFER as u32,
        IMAGE_SIZE,
    ) as i32;
    if read < 0 {
        save_result_to_state(task, read as u32);
        if thread.nand_error() != ERROR_NONE {
            if thread.nand_error() == ERROR_BROKEN_FILE {
                let discard = platform::call1(NAND_DISCARD, info.as_mut_ptr() as u32);
                save_result_to_state(task, discard);
                if thread.nand_error() == ERROR_NONE {
                    return 2;
                }
            }
            return 1;
        }
    }

    let closed = platform::call1(NAND_SAFE_CLOSE, info.as_mut_ptr() as u32);
    save_result_to_state(task, closed);
    if thread.nand_error() != ERROR_NONE {
        return 1;
    }

    // The image must start with the header's magic.
    let magic = [0, 1, 2, 3].map(|i| platform::read_u8(G_SAVE_STAMP + i));
    let found = [0, 1, 2, 3].map(|i| platform::read_u8(G_SAVE_BUFFER + i));
    if magic != found || save_compare_slots() == 0 {
        thread.set_nand_error(ERROR_BROKEN_FILE);
        return 1;
    }
    0
}
