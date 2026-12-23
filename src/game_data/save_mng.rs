//! `dSaveMng_c`: the save file manager (2 functions here,
//! `0x800E1840..0x800E19A4`).
//!
//! It holds the shared header, three save files and three quick-save copies
//! (`layouts/ui/dSaveMng_c.json`). The files are `dMj2dGame_c` records
//! ([`super::mj2d_game`]). Start at [`save_manager_init`], which loads the
//! chosen file into the game's player globals.

#![allow(unused_imports)]

use crate::game::layouts::{GPlayerSlotOfIdData};
use crate::game::layouts::{GCoinData, GCreateItemData, GPlayerModeData, GRestData};
use crate::game::layouts::{DMj2dGame, DSaveMng};
use crate::game::scene::*;
// The player globals `initLoadGame` fills (named for what they receive).
use crate::game::scene::{
    G_SAVE_MANAGER_STATE as G_SCORE, SAVE_TABLE_A as G_PLAYER_MODE,
    SAVE_TABLE_B as G_CREATE_ITEM, SAVE_TABLE_C as G_REST, SAVE_TABLE_D as G_COIN,
    SAVE_TABLE_SLOT_ORDER as G_PLAYER_SLOT_OF_ID,
};

/// Player slots in a save file.
const PLAYERS: u32 = 4;
/// `getSaveGame`/`getTempGame` file number meaning "the selected file".
const SELECTED_FILE: u32 = 0xFFFF_FFFF;

const SET_SELECT_FILE_NO: usize = 0x800C_E5F0;
const GET_SAVE_GAME: usize = 0x800E_0380;
const GET_TEMP_GAME: usize = 0x800E_03B0;
const GET_SCORE: usize = 0x800C_E110;
const GET_PLR_ID: usize = 0x800C_E070;
const GET_PLR_MODE: usize = 0x800C_E090;
const GET_REST: usize = 0x800C_E0B0;
const GET_CREATE_ITEM: usize = 0x800C_E0D0;
const GET_COIN: usize = 0x800C_E0F0;
const MEMCPY: usize = 0x8000_4364;

/// Loads save file `file_no` for play (`dSaveMng_c::initLoadGame`): selects it,
/// copies its score and each player's settings into the player globals, then
/// runs two follow-up hooks.
///
/// `G_PLAYER_SLOT_OF_ID[id]` becomes the slot whose character is `id`; the
/// other tables are per slot.
///
/// # Original
/// - `0x800E1840` (256 bytes).
///
/// # Arguments
/// - `manager`: the save manager.
/// - `file_no`: the file to load; sign-extended from a byte.
///
/// # Safety
/// `manager` must be the live save manager.
///
/// # Confidence
/// medium - the calls are literal; `0x80060EF0` and `0x80102A80` are unknown.
pub unsafe fn save_manager_init(manager: usize, file_no: i32) {
    platform::call2(
        SET_SELECT_FILE_NO,
        (manager + DSaveMng::OFFSET_HEADER) as u32,
        file_no as i8 as i32 as u32,
    );

    let save = platform::call2(GET_SAVE_GAME, manager as u32, SELECTED_FILE);
    let score = platform::call1(GET_SCORE, save);
    platform::write_u32(G_SCORE, score);

    let mut slot: u32 = 0;
    while slot < PLAYERS {
        let id = platform::call2(GET_PLR_ID, save, slot);
        GPlayerSlotOfIdData::at(G_PLAYER_SLOT_OF_ID).set_unk_0(id as usize, slot);

        let mode = platform::call2(GET_PLR_MODE, save, slot);
        GPlayerModeData::at(G_PLAYER_MODE).set_unk_0(slot as usize, mode & 0xFF);

        let lives = platform::call2(GET_REST, save, slot);
        GRestData::at(G_REST).set_unk_0(slot as usize, lives & 0xFF);

        let create_item = platform::call2(GET_CREATE_ITEM, save, slot);
        GCreateItemData::at(G_CREATE_ITEM).set_unk_0(slot as usize, create_item & 0xFF);

        let coins = platform::call2(GET_COIN, save, slot) as i8;
        GCoinData::at(G_COIN).set_unk_0(slot as usize, coins as i32);

        slot += 1;
    }

    platform::call0(0x8006_0EF0);
    platform::call0(0x8010_2A80);
}

/// Restores file `file_no`'s quick save over its save data
/// (`dSaveMng_c::loadQuickSaveData`).
///
/// # Original
/// - `0x800E1940` (100 bytes).
///
/// # Arguments
/// - `manager`: the save manager.
/// - `file_no`: the file to restore; sign-extended from a byte.
///
/// # Safety
/// `manager` must be the live save manager.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn save_record_copy(manager: usize, file_no: i32) {
    platform::call2(
        SET_SELECT_FILE_NO,
        (manager + DSaveMng::OFFSET_HEADER) as u32,
        file_no as i8 as i32 as u32,
    );
    let temp = platform::call2(GET_TEMP_GAME, manager as u32, SELECTED_FILE);
    let save = platform::call2(GET_SAVE_GAME, manager as u32, SELECTED_FILE);
    platform::call3(MEMCPY, save, temp, DMj2dGame::SIZE as u32);
}
