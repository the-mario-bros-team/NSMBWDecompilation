//! `dMj2dGame_c`: one save file, `0x980` bytes (36 functions,
//! `0x800CDED0..0x800CE570`).
//!
//! `dSaveMng_c` keeps three of these plus three quick-save copies
//! ([`super::save_mng`]). Almost every function is a one-field getter or
//! setter; start at [`mj2d_game_initialize`] (`initialize`), which shows every table and
//! its default. Layout: `layouts/ui/dMj2dGame_c.json`. Names are the game's
//! own symbols.
//!
//! Every function takes the record's address, which must point to a whole
//! record. Indices (world, course, player, ...) are not range checked.

#![allow(unused_imports)]

use crate::game::layouts::{DefaultPlayerIdsData};
use crate::game::layouts::DMj2dGame;
use crate::game::stage::*;
use crate::game::stage::{
    W85_MESSAGE_RESET as INITIALIZE, W93_PLAYER_DEFAULTS as DEFAULT_PLAYER_IDS,
};

/// `version` of an initialised record.
const SAVE_VERSION: u8 = 0x0E;
/// Worlds with a row in the per-world tables.
const WORLDS: u32 = 10;
/// Worlds with course flags.
const COURSE_WORLDS: u32 = 9;
/// Flag words per world.
const COURSES_PER_WORLD: u32 = 42;
/// Star coins in a course: course flag bits 0..2.
const STAR_COINS: u32 = 3;
/// Players.
const PLAYERS: u32 = 4;
/// Map enemies remembered per world.
const MAP_ENEMIES: u32 = 4;
/// Stock items cap.
const STOCK_ITEM_MAX: i8 = 99;
/// Lives of a new file.
const INITIAL_LIVES: u32 = 5;
/// `kinopio_course_no` when no Toad is waiting.
const NO_KINOPIO_COURSE: u32 = 42;
/// Initial `cs_enemy_pos_index` / `cs_enemy_walk_dir`.
const NO_ENEMY_POS: u32 = 0xFF;
const INITIAL_WALK_DIR: u32 = 2;
/// Initial `ibara_now`.
const INITIAL_IBARA: u32 = 2;
/// unknown: a course slot whose flags `0x30` are set in every world of a new
/// file.
const UNK_COURSE_38: u32 = 38;
const UNK_COURSE_38_FLAGS: u32 = 0x30;

const MEMSET: usize = 0x8000_46B4;
const ON_COURSE_DATA_FLAG: usize = 0x800C_E3F0;
const SET_PLR_ID: usize = 0x800C_E060;
const SET_PLR_MODE: usize = 0x800C_E080;
const SET_REST: usize = 0x800C_E0A0;
const SET_CREATE_ITEM: usize = 0x800C_E0C0;
const SET_KINOPIO_COURSE_NO: usize = 0x800C_E530;
const SET_CS_ENEMY_POS_INDEX: usize = 0x800C_E4B0;
const SET_CS_ENEMY_WALK_DIR: usize = 0x800C_E4F0;
const SET_IBARA_NOW: usize = 0x800C_E550;

impl DMj2dGame {
    /// Address of byte `index` of the byte table at `table`.
    fn byte_at(&self, table: usize, index: usize) -> usize {
        self.addr as usize + index + table
    }

    /// Address of `table[world][slot]`, a byte table with four per world.
    fn world_byte_at(&self, table: usize, world: u32, slot: u32) -> usize {
        self.addr as usize + world as usize * MAP_ENEMIES as usize + slot as usize + table
    }

    /// Address of `course_data_flag[world][course]`.
    fn course_flags_at(&self, world: u32, course: u32) -> usize {
        self.addr as usize
            + world as usize * (COURSES_PER_WORLD as usize * 4)
            + course as usize * 4
            + Self::OFFSET_COURSE_DATA_FLAG
    }
}

/// The save slot view of the record at `record`.
fn save(record: usize) -> DMj2dGame {
    DMj2dGame::at(record)
}

/// Counts the star coins collected in `world`
/// (`dMj2dGame_c::getTotalWorldCollectCoin`).
///
/// # Original
/// - `0x800CE190` (124 bytes).
pub unsafe fn mj2d_game_get_total_world_collect_coin(record: usize, world: u32) -> u32 {
    let mut count = 0u32;
    let mut course = 0u32;
    while course < COURSES_PER_WORLD {
        let mut coin = 0u32;
        while coin < STAR_COINS {
            if mj2d_game_is_collect_coin(record, world, course, coin) != 0 {
                count += 1;
            }
            coin += 1;
        }
        course += 1;
    }
    count
}

/// Is star coin `coin` of the course collected
/// (`dMj2dGame_c::isCollectCoin`)? Returns the flag bit itself.
///
/// # Original
/// - `0x800CE210` (40 bytes).
pub unsafe fn mj2d_game_is_collect_coin(record: usize, world: u32, course: u32, coin: u32) -> u32 {
    let flags = read_u32(save(record).course_flags_at(world, course));
    // `slw` takes a six-bit count: 32..63 shift the bit out (gives 0).
    (((1u64 << (coin & 63)) as u32) & flags) & 0xff
}

/// Sets the number of stock items of kind `item`, at most 99
/// (`dMj2dGame_c::setStockItem`).
///
/// # Original
/// - `0x800CE330` (28 bytes). The comparison is signed (`extsb`).
pub unsafe fn mj2d_game_set_stock_item(record: usize, item: u32, count: u8) {
    let stored = if count as i8 > STOCK_ITEM_MAX { STOCK_ITEM_MAX as u8 } else { count };
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_STOCK_ITEM, item as usize), stored);
}

/// Returns the bits of `mask` set in the world's flags
/// (`dMj2dGame_c::isWorldDataFlag`).
///
/// # Original
/// - `0x800CE350` (16 bytes).
pub unsafe fn mj2d_game_is_world_data_flag(record: usize, world: u32, mask: u8) -> u8 {
    mask & read_u8(save(record).byte_at(DMj2dGame::OFFSET_WORLD_DATA_FLAG, world as usize))
}

/// Returns a course's flags (`dMj2dGame_c::getCourseDataFlag`).
///
/// # Original
/// - `0x800CE3A0` (24 bytes).
pub unsafe fn mj2d_game_get_course_data_flag(record: usize, world: u32, course: u32) -> u32 {
    read_u32(save(record).course_flags_at(world, course))
}

/// Is any flag in `mask` set for the course
/// (`dMj2dGame_c::isCourseDataFlag`)?
///
/// # Original
/// - `0x800CE3C0` (40 bytes).
pub unsafe fn mj2d_game_is_course_data_flag(record: usize, world: u32, course: u32, mask: u32) -> u32 {
    let set = mask & read_u32(save(record).course_flags_at(world, course));
    (set != 0) as u32
}

/// Sets course flags (`dMj2dGame_c::onCourseDataFlag`).
///
/// # Original
/// - `0x800CE3F0` (32 bytes).
pub unsafe fn mj2d_game_on_course_data_flag(record: usize, world: u32, course: u32, mask: u32) {
    let flags = save(record).course_flags_at(world, course);
    write_u32(flags, read_u32(flags) | mask);
}

/// Clears course flags (`dMj2dGame_c::offCourseDataFlag`).
///
/// # Original
/// - `0x800CE410` (32 bytes).
pub unsafe fn mj2d_game_off_course_data_flag(record: usize, world: u32, course: u32, mask: u32) {
    let flags = save(record).course_flags_at(world, course);
    write_u32(flags, read_u32(flags) & !mask);
}

/// `dMj2dGame_c::setCSEnemyRevivalCnt`: map enemy `enemy` of `world`.
///
/// # Original
/// - `0x800CE430` (20 bytes).
pub unsafe fn mj2d_game_set_cs_enemy_revival_cnt(record: usize, world: u32, enemy: u32, value: u8) {
    write_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_REVIVAL_CNT, world, enemy), value);
}

/// `dMj2dGame_c::getCSEnemyRevivalCnt`.
///
/// # Original
/// - `0x800CE450` (20 bytes).
pub unsafe fn mj2d_game_get_cs_enemy_revival_cnt(record: usize, world: u32, enemy: u32) -> u8 {
    read_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_REVIVAL_CNT, world, enemy))
}

/// `dMj2dGame_c::setCSEnemySceneNo`.
///
/// # Original
/// - `0x800CE470` (20 bytes).
pub unsafe fn mj2d_game_set_cs_enemy_scene_no(record: usize, world: u32, enemy: u32, value: u8) {
    write_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_SCENE_NO, world, enemy), value);
}

/// `dMj2dGame_c::getCSEnemySceneNo`.
///
/// # Original
/// - `0x800CE490` (20 bytes).
pub unsafe fn mj2d_game_get_cs_enemy_scene_no(record: usize, world: u32, enemy: u32) -> u8 {
    read_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_SCENE_NO, world, enemy))
}

/// `dMj2dGame_c::setCSEnemyPosIndex`.
///
/// # Original
/// - `0x800CE4B0` (20 bytes).
pub unsafe fn mj2d_game_set_cs_enemy_pos_index(record: usize, world: u32, enemy: u32, value: u8) {
    write_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_POS_INDEX, world, enemy), value);
}

/// `dMj2dGame_c::getCSEnemyPosIndex`.
///
/// # Original
/// - `0x800CE4D0` (20 bytes).
pub unsafe fn mj2d_game_get_cs_enemy_pos_index(record: usize, world: u32, enemy: u32) -> u8 {
    read_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_POS_INDEX, world, enemy))
}

/// `dMj2dGame_c::setCSEnemyWalkDir`.
///
/// # Original
/// - `0x800CE4F0` (20 bytes).
pub unsafe fn mj2d_game_set_cs_enemy_walk_dir(record: usize, world: u32, enemy: u32, value: u8) {
    write_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_WALK_DIR, world, enemy), value);
}

/// `dMj2dGame_c::getCSEnemyWalkDir`.
///
/// # Original
/// - `0x800CE510` (20 bytes).
pub unsafe fn mj2d_game_get_cs_enemy_walk_dir(record: usize, world: u32, enemy: u32) -> u8 {
    read_u8(save(record).world_byte_at(DMj2dGame::OFFSET_CS_ENEMY_WALK_DIR, world, enemy))
}

/// `dMj2dGame_c::setPlrID`: which character the player uses.
///
/// # Original
/// - `0x800CE060` (12 bytes).
pub unsafe fn mj2d_game_set_plr_id(record: usize, player: usize, id: u8) {
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_PLR_ID, player), id);
}

/// `dMj2dGame_c::getPlrID`.
///
/// # Original
/// - `0x800CE070` (12 bytes).
pub unsafe fn mj2d_game_get_plr_id(record: usize, player: usize) -> u8 {
    read_u8(save(record).byte_at(DMj2dGame::OFFSET_PLR_ID, player))
}

/// `dMj2dGame_c::setPlrMode`: the player's power-up.
///
/// # Original
/// - `0x800CE080` (12 bytes).
pub unsafe fn mj2d_game_set_plr_mode(record: usize, player: usize, mode: u8) {
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_PLR_MODE, player), mode);
}

/// `dMj2dGame_c::getPlrMode`.
///
/// # Original
/// - `0x800CE090` (12 bytes).
pub unsafe fn mj2d_game_get_plr_mode(record: usize, player: usize) -> u8 {
    read_u8(save(record).byte_at(DMj2dGame::OFFSET_PLR_MODE, player))
}

/// `dMj2dGame_c::setRest`: the player's lives.
///
/// # Original
/// - `0x800CE0A0` (12 bytes).
pub unsafe fn mj2d_game_set_rest(record: usize, player: usize, lives: u8) {
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_REST, player), lives);
}

/// `dMj2dGame_c::getRest`.
///
/// # Original
/// - `0x800CE0B0` (12 bytes).
pub unsafe fn mj2d_game_get_rest(record: usize, player: usize) -> u8 {
    read_u8(save(record).byte_at(DMj2dGame::OFFSET_REST, player))
}

/// `dMj2dGame_c::setCreateItem`: the player's create-item flag.
///
/// # Original
/// - `0x800CE0C0` (16 bytes).
pub unsafe fn mj2d_game_set_create_item(record: usize, player: usize, flag: u8) {
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_CREATE_ITEM, player), flag & 1);
}

/// `dMj2dGame_c::getCreateItem`.
///
/// # Original
/// - `0x800CE0D0` (16 bytes).
pub unsafe fn mj2d_game_get_create_item(record: usize, player: usize) -> u8 {
    read_u8(save(record).byte_at(DMj2dGame::OFFSET_CREATE_ITEM, player)) & 1
}

/// `dMj2dGame_c::setCoin`: the player's coin count.
///
/// # Original
/// - `0x800CE0E0` (12 bytes).
pub unsafe fn mj2d_game_set_coin(record: usize, player: usize, coins: u8) {
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_COIN, player), coins);
}

/// `dMj2dGame_c::getCoin`, sign-extended.
///
/// # Original
/// - `0x800CE0F0` (16 bytes).
pub unsafe fn mj2d_game_get_coin(record: usize, player: usize) -> i32 {
    read_u8(save(record).byte_at(DMj2dGame::OFFSET_COIN, player)) as i8 as i32
}

/// Initialises a record of another version, then stamps the current one
/// (`dMj2dGame_c::versionUpdate`).
///
/// # Original
/// - `0x800CE020` (64 bytes).
pub unsafe fn mj2d_game_version_update(record: usize) {
    if save(record).version() != SAVE_VERSION {
        platform::call1(INITIALIZE, record as u32);
    }
    save(record).set_version(SAVE_VERSION);
}

/// Resets a record to a new file (`dMj2dGame_c::initialize`): zeroes it, then
/// sets the version, default players and lives, no Toads and no map enemies.
///
/// # Original
/// - `0x800CDED0` (324 bytes).
pub unsafe fn mj2d_game_initialize(this: usize) {
    let record = this as u32;
    platform::call3(MEMSET, record, 0, DMj2dGame::SIZE as u32);
    let file = save(this);
    file.set_version(SAVE_VERSION);
    file.set_unk_01(0);
    file.set_unk_02(file.unk_02() | 1);
    for world in 0..COURSE_WORLDS {
        platform::call4(ON_COURSE_DATA_FLAG, record, world, UNK_COURSE_38, UNK_COURSE_38_FLAGS);
    }
    for player in 0..PLAYERS {
        let id = DefaultPlayerIdsData::at(DEFAULT_PLAYER_IDS).unk_0(player as usize);
        platform::call3(SET_PLR_ID, record, player, id);
        platform::call3(SET_PLR_MODE, record, player, 0);
        platform::call3(SET_REST, record, player, INITIAL_LIVES);
        platform::call3(SET_CREATE_ITEM, record, player, 0);
    }
    for world in 0..WORLDS {
        platform::call3(SET_KINOPIO_COURSE_NO, record, world, NO_KINOPIO_COURSE);
        for enemy in 0..MAP_ENEMIES {
            platform::call4(SET_CS_ENEMY_POS_INDEX, record, world, enemy, NO_ENEMY_POS);
            platform::call4(SET_CS_ENEMY_WALK_DIR, record, world, enemy, INITIAL_WALK_DIR);
        }
    }
    platform::call2(SET_IBARA_NOW, record, INITIAL_IBARA);
}

/// `dMj2dGame_c::setScore`.
///
/// # Original
/// - `0x800CE100` (8 bytes).
pub unsafe fn mj2d_game_set_score(record: usize, score: u32) {
    save(record).set_score(score);
}

/// `dMj2dGame_c::getScore`.
///
/// # Original
/// - `0x800CE110` (8 bytes).
pub unsafe fn mj2d_game_get_score(record: usize) -> u32 {
    save(record).score()
}

/// `dMj2dGame_c::setStartKinokoKind`: the world's start Toad house.
///
/// # Original
/// - `0x800CE240` (12 bytes).
pub unsafe fn mj2d_game_set_start_kinoko_kind(record: usize, world: usize, kind: u8) {
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_START_KINOKO_KIND, world), kind);
}

/// `dMj2dGame_c::getStartKinokoKind`.
///
/// # Original
/// - `0x800CE250` (12 bytes).
pub unsafe fn mj2d_game_get_start_kinoko_kind(record: usize, world: usize) -> u8 {
    read_u8(save(record).byte_at(DMj2dGame::OFFSET_START_KINOKO_KIND, world))
}

/// `dMj2dGame_c::setKinopioCourseNo`: the course the world's Toad waits in.
///
/// # Original
/// - `0x800CE530` (12 bytes).
pub unsafe fn mj2d_game_set_kinopio_course_no(record: usize, world: usize, course: u8) {
    write_u8(save(record).byte_at(DMj2dGame::OFFSET_KINOPIO_COURSE_NO, world), course);
}

/// `dMj2dGame_c::getKinopioCourseNo`.
///
/// # Original
/// - `0x800CE540` (12 bytes).
pub unsafe fn mj2d_game_get_kinopio_course_no(record: usize, world: usize) -> u8 {
    read_u8(save(record).byte_at(DMj2dGame::OFFSET_KINOPIO_COURSE_NO, world))
}

/// `dMj2dGame_c::setIbaraNow`.
///
/// # Original
/// - `0x800CE550` (8 bytes).
pub unsafe fn mj2d_game_set_ibara_now(record: usize, value: u8) {
    save(record).set_ibara_now(value);
}

/// `dMj2dGame_c::getIbaraNow`.
///
/// # Original
/// - `0x800CE560` (8 bytes).
pub unsafe fn mj2d_game_get_ibara_now(record: usize) -> u8 {
    save(record).ibara_now()
}
