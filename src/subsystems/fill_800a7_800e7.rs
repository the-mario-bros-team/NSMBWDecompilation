//! Untabled `main.dol` bodies from `0x800A7450` to `0x800E7E40`: the enemy
//! manager, flag control, `dGameCom` window requests, the multiplayer record
//! tables, pause, pole and switch managers, and the save manager.

use crate::engine::globals::SDA_BASE;
use crate::platform::{
    self, call0, call1, call2, call3, call4, call5, read_f32, read_u16, read_u32, read_u8, write_f32,
    write_u16, write_u32, write_u8, GuestLocal,
};

const SDA2_BASE: usize = 0x8043_3080;
const OPERATOR_DELETE: usize = 0x802B_9280;
const DESTROY_ARRAY: usize = 0x802D_CA98;
const EMPTY_DESTRUCTOR: u32 = 0x8001_4200;

/// `base + index * stride + offset` in 32-bit guest arithmetic.
fn element(base: usize, index: u32, stride: u32, offset: u32) -> usize {
    (base as u32).wrapping_add(index.wrapping_mul(stride)).wrapping_add(offset) as usize
}

/// Calls the virtual at `slot` of the vtable whose pointer is at `object + 0`.
unsafe fn call_virtual(object: usize, slot: usize) -> u32 {
    let vtable = read_u32(object) as usize;
    call1(read_u32(vtable + slot) as usize, object as u32)
}

/// Clears the enemy manager's per-course enemy information.
///
/// # Original (untabled)
/// - Address: `0x800A7450`
/// - Signature: `dEnemyMng_c::EnemyInfoAllClear(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn enemy_info_all_clear_800a7450(this: usize) {
    write_u32(this + 0x138, 0);
    write_u32(this + 0x110, 0);
    write_u16(this + 0x13C, 0);
    write_u16(this + 0x148, 0);
    for offset in [0x14C, 0x150, 0x154, 0x158, 0x168] {
        write_u32(this + offset, 0);
    }
    write_u8(this + 0x170, 0);
    write_u32(this + 0x134, 0);
    write_u32(this + 0x164, 0);
    write_u32(this + 0x174, u32::MAX);
    write_u32(this + 0x160, 0);
    for offset in (0x114..=0x130).step_by(4) {
        write_u32(this + offset, 0);
    }
}

/// Drops one Magikiller from both of the manager's tables.
///
/// # Original (untabled)
/// - Address: `0x800A7D80`
/// - Signature: `dEnemyMng_c::search_magkiller_delete(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn search_magkiller_delete_800a7d80(this: usize, index: u32) {
    write_u32(element(this, index, 4, 0x80), 0);
    write_u32(element(this, index, 4, 0), 0);
}

/// Returns the fortress fanfare time, 40 frames.
///
/// # Original (untabled)
/// - Address: `0x800AA5D0`
/// - Signature: `dEnTorideKokoopa_c::getTorideFunfareTime(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_toride_funfare_time_800aa5d0() -> u32 {
    40
}

/// Initialises the flag controller by clearing every flag.
///
/// # Original (untabled)
/// - Address: `0x800B0EA0`
/// - Signature: `dFlagCtrl_c::initial(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn flag_ctrl_initial_800b0ea0(this: usize) {
    clear_all_flag_data_800b0eb0(this);
}

/// Resets the 32 flag records: id `0xFFFF`, three zero halfwords.
///
/// # Original (untabled)
/// - Address: `0x800B0EB0`
/// - Signature: `dFlagCtrl_c::clearAllFlagData(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn clear_all_flag_data_800b0eb0(this: usize) {
    for record in 0..32 {
        let base = this + record * 8;
        write_u16(base + 2, 0);
        write_u16(base + 4, 0);
        write_u16(base + 6, 0);
        write_u16(base, 0xFFFF);
    }
}

/// Draws a random float in `[0, 1)` from the shared generator.
///
/// # Original (untabled)
/// - Address: `0x800B2EF0`
/// - Signature: `dGameCom::getRandomF(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_random_f_800b2ef0() -> f32 {
    const RANDOM: usize = SDA_BASE - 0x573C;
    crate::resource::registry::c_random_get_random_f_by_asm(RANDOM)
}

const SCORE_MANAGER: usize = SDA_BASE - 0x53B0;
/// One word per player: the character index that player uses.
const PLAYER_CHARACTERS: usize = 0x8035_4E60;

/// Shows a blue number for the player's character.
///
/// # Original (untabled)
/// - Address: `0x800B34D0`
/// - Signature: `dGameCom::CreateBlueNumber(const mVec3_c&, int, int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn create_blue_number_800b34d0(position: usize, number: u32, player: u32) {
    if player > 3 {
        return;
    }
    let manager = read_u32(SCORE_MANAGER);
    let character = read_u32(element(PLAYER_CHARACTERS, player, 4, 0));
    call4(0x8010_CEB0, manager, position as u32, number, character);
}

/// Shows a red number for the player's character.
///
/// # Original (untabled)
/// - Address: `0x800B3510`
/// - Signature: `dGameCom::CreateRedNumber(const mVec3_c&, int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn create_red_number_800b3510(position: usize, player: u32) {
    if player > 3 {
        return;
    }
    let manager = read_u32(SCORE_MANAGER);
    let character = read_u32(element(PLAYER_CHARACTERS, player, 4, 0));
    call3(0x8010_CED0, manager, position as u32, character);
}

/// Shows the goal score for the player's character (player 0's when out of range).
///
/// # Original (untabled)
/// - Address: `0x800B35D0`
/// - Signature: `dGameCom::GoalScoreExecute(const mVec3_c&, int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn goal_score_execute_800b35d0(position: usize, player: u32) {
    let manager = read_u32(SCORE_MANAGER);
    let player = if player > 3 { 0 } else { player };
    let character = read_u32(element(PLAYER_CHARACTERS, player, 4, 0));
    call3(0x8010_D050, manager, position as u32, character);
}

/// Returns the language the game runs in.
///
/// # Original (untabled)
/// - Address: `0x800B45F0`
/// - Signature: `dGameCom::GetLanguageX(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_language_x_800b45f0() -> u32 {
    let get = platform::guest_fn!(0x800B_4600, fn() -> u32);
    get()
}

const GAME_INFO: usize = SDA_BASE - 0x54B8;
const CANNON_GAME: usize = 0x11E8;
const WIRE_GAME: usize = 0x11EC;
const MODEL_PLAY: usize = 0x11F0;
const MINI_GAME_MESSAGE: usize = 0x11F4;
const STAFF_CREDIT: usize = 0x11FC;
const THE_END: usize = 0x1200;

/// The layout object the game holds at `part`, when both exist.
unsafe fn game_part(part: usize) -> Option<usize> {
    let info = read_u32(GAME_INFO) as usize;
    if info == 0 {
        return None;
    }
    let object = read_u32(info + part) as usize;
    (object != 0).then_some(object)
}

/// Sets one request byte of the object at `part`.
unsafe fn request(part: usize, offset: usize) {
    if let Some(object) = game_part(part) {
        write_u8(object + offset, 1);
    }
}

/// Asks the cannon mini game to show its opening.
///
/// # Original (untabled)
/// - Address: `0x800B4920`
/// - Signature: `dGameCom::MiniGameCannonStart(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_cannon_start_800b4920() {
    if let Some(cannon) = game_part(CANNON_GAME) {
        write_u8(cannon + 0x2D9, 1);
        write_u8(cannon + 0x2DA, 1);
        write_u32(cannon + 0x2C0, 0);
    }
}

/// Asks the cannon mini game to show its result.
///
/// # Original (untabled)
/// - Address: `0x800B4950`
/// - Signature: `dGameCom::MiniGameCannonResult(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_cannon_result_800b4950() {
    if let Some(cannon) = game_part(CANNON_GAME) {
        write_u8(cannon + 0x2D9, 1);
        write_u8(cannon + 0x2DA, 1);
        write_u32(cannon + 0x2C0, 1);
    }
}

/// Returns the cannon mini game's busy byte, 0 without one.
///
/// # Original (untabled)
/// - Address: `0x800B4980`
/// - Signature: `dGameCom::MiniGameCannonEndCheck(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_cannon_end_check_800b4980() -> u32 {
    game_part(CANNON_GAME).map_or(0, |cannon| u32::from(read_u8(cannon + 0x2D9)))
}

/// Asks to close the cannon mini game's title window.
///
/// # Original (untabled)
/// - Address: `0x800B49B0`
/// - Signature: `dGameCom::MiniGameCannonTitleCloseRequest(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_cannon_title_close_request_800b49b0() {
    request(CANNON_GAME, 0x2E2);
}

/// Asks to close the cannon mini game's controls window.
///
/// # Original (untabled)
/// - Address: `0x800B49E0`
/// - Signature: `dGameCom::MiniGameCannonOperateCloseRequest(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_cannon_operate_close_request_800b49e0() {
    request(CANNON_GAME, 0x2E3);
}

/// Asks to close the cannon mini game's result window.
///
/// # Original (untabled)
/// - Address: `0x800B4A10`
/// - Signature: `dGameCom::MiniGameCannonResultCloseRequest(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_cannon_result_close_request_800b4a10() {
    request(CANNON_GAME, 0x2E4);
}

/// Starts window `kind` of the wire mini game.
unsafe fn open_wire_window(wire: usize, kind: u32) {
    write_u8(wire + 0x379, 1);
    write_u8(wire + 0x37A, 1);
    write_u32(wire + 0x354, kind);
}

/// Asks the wire mini game to show its title.
///
/// # Original (untabled)
/// - Address: `0x800B4A40`
/// - Signature: `dGameCom::MiniGameWireTitle(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_title_800b4a40() {
    if let Some(wire) = game_part(WIRE_GAME) {
        write_u8(wire + 0x379, 1);
        write_u8(wire + 0x37C, 1);
    }
}

/// Asks the wire mini game to show its start window.
///
/// # Original (untabled)
/// - Address: `0x800B4A70`
/// - Signature: `dGameCom::MiniGameWireStart(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_start_800b4a70() {
    if let Some(wire) = game_part(WIRE_GAME) {
        open_wire_window(wire, 0);
    }
}

/// Asks the wire mini game to show Bowser Jr.'s start window.
///
/// # Original (untabled)
/// - Address: `0x800B4AA0`
/// - Signature: `dGameCom::MiniGameWireStartKuupaJr(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_start_kuupa_jr_800b4aa0() {
    if let Some(wire) = game_part(WIRE_GAME) {
        open_wire_window(wire, 1);
    }
}

/// Shows the wire mini game's result with seven result words.
///
/// # Original (untabled)
/// - Address: `0x800B4AD0`
/// - Signature: `dGameCom::MiniGameWireResult(const int*)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_result_800b4ad0(results: usize) {
    if let Some(wire) = game_part(WIRE_GAME) {
        if results == 0 {
            return;
        }
        open_wire_window(wire, 2);
        for index in 0..7 {
            let value = read_u32(results + index * 4);
            write_u32(wire + 0x358 + index * 4, value);
        }
    }
}

/// Returns the wire mini game's busy byte, 0 without one.
///
/// # Original (untabled)
/// - Address: `0x800B4B40`
/// - Signature: `dGameCom::MiniGameWireEndCheck(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_end_check_800b4b40() -> u32 {
    game_part(WIRE_GAME).map_or(0, |wire| u32::from(read_u8(wire + 0x379)))
}

/// Asks to close the wire mini game's title window.
///
/// # Original (untabled)
/// - Address: `0x800B4B70`
/// - Signature: `dGameCom::MiniGameWireTitleCloseRequest(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_title_close_request_800b4b70() {
    request(WIRE_GAME, 0x37F);
}

/// Asks to close the wire mini game's controls window.
///
/// # Original (untabled)
/// - Address: `0x800B4BA0`
/// - Signature: `dGameCom::MiniGameWireOperateCloseRequest(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_operate_close_request_800b4ba0() {
    request(WIRE_GAME, 0x380);
}

/// Asks to close the wire mini game's result window.
///
/// # Original (untabled)
/// - Address: `0x800B4BD0`
/// - Signature: `dGameCom::MiniGameWireResultCloseRequest(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_result_close_request_800b4bd0() {
    request(WIRE_GAME, 0x382);
}

/// Asks to close the wire mini game's turn-over window.
///
/// # Original (untabled)
/// - Address: `0x800B4C00`
/// - Signature: `dGameCom::MiniGameWireTurnOverCloseRequest(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_turn_over_close_request_800b4c00() {
    request(WIRE_GAME, 0x381);
}

/// Opens wire mini game window 4 with one value.
///
/// # Original (untabled)
/// - Address: `0x800B4C30`
/// - Signature: `unnamed (one word argument)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_show_window_4_800b4c30(value: u32) {
    if let Some(wire) = game_part(WIRE_GAME) {
        open_wire_window(wire, 4);
        write_u32(wire + 0x350, value);
    }
}

/// Updates the wire mini game window's value.
///
/// # Original (untabled)
/// - Address: `0x800B4C70`
/// - Signature: `unnamed (one word argument)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_wire_update_value_800b4c70(value: u32) {
    if let Some(wire) = game_part(WIRE_GAME) {
        write_u32(wire + 0x350, value);
        write_u8(wire + 0x37E, 1);
    }
}

/// Shows mini game message 1 to 20.
///
/// # Original (untabled)
/// - Address: `0x800B4D70`
/// - Signature: `dGameCom::MiniGameMessageDisp(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_message_disp_800b4d70(message: u32) {
    if let Some(window) = game_part(MINI_GAME_MESSAGE) {
        if message.wrapping_sub(1) > 0x13 {
            return;
        }
        write_u8(window + 0x255, 1);
        write_u8(window + 0x256, 1);
        write_u32(window + 0x25C, message);
    }
}

/// Asks a shown mini game message to close.
///
/// # Original (untabled)
/// - Address: `0x800B4DB0`
/// - Signature: `dGameCom::MiniGameMessageClose(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn mini_game_message_close_800b4db0() {
    if let Some(window) = game_part(MINI_GAME_MESSAGE) {
        if read_u8(window + 0x255) != 0 {
            write_u8(window + 0x257, 1);
        }
    }
}

/// Looks up the course number of a world's entry, 42 when out of range.
///
/// # Original (untabled)
/// - Address: `0x800B4F40`
/// - Signature: `dGameCom::getCourseNum(int, int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_course_num_800b4f40(world: u32, course: u32) -> u32 {
    /// Nine rows of twelve words.
    const COURSE_NUMBERS: usize = 0x802F_0B30;
    if world > 8 || course > 0xB {
        return 42;
    }
    read_u32(COURSE_NUMBERS + world as usize * 48 + course as usize * 4)
}

/// Asks the model play menu to open.
///
/// # Original (untabled)
/// - Address: `0x800B4F80`
/// - Signature: `dGameCom::ModelPlayMenuStart(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn model_play_menu_start_800b4f80() {
    request(MODEL_PLAY, 0xA7E);
}

/// Asks the staff credit display to start.
///
/// # Original (untabled)
/// - Address: `0x800B5150`
/// - Signature: `dGameCom::StaffCreditStart(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn staff_credit_start_800b5150() {
    request(STAFF_CREDIT, 0x279);
}

/// Adds a staff credit coin to a player, capped at 999.
///
/// # Original (untabled)
/// - Address: `0x800B5180`
/// - Signature: `dGameCom::StaffCreditAddCoin(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn staff_credit_add_coin_800b5180(player: u32) {
    if let Some(credit) = game_part(STAFF_CREDIT) {
        let coins = element(credit, player, 4, 0x288);
        let total = read_u32(coins).wrapping_add(1);
        write_u32(coins, total);
        if total as i32 >= 999 {
            write_u32(coins, 999);
        }
    }
}

/// Asks the staff credits to check the high score.
///
/// # Original (untabled)
/// - Address: `0x800B51C0`
/// - Signature: `dGameCom::StaffCreditHighScoreCheck(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn staff_credit_high_score_check_800b51c0() {
    request(STAFF_CREDIT, 0x27E);
}

/// Asks the staff credits to show the high score.
///
/// # Original (untabled)
/// - Address: `0x800B51F0`
/// - Signature: `dGameCom::StaffCreditHighScore(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn staff_credit_high_score_800b51f0() {
    request(STAFF_CREDIT, 0x27F);
}

/// Raises the staff credits' "KiMe" request.
///
/// # Original (untabled)
/// - Address: `0x800B5220`
/// - Signature: `dGameCom::StaffCreditKiMe(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn staff_credit_ki_me_800b5220() {
    request(STAFF_CREDIT, 0x280);
}

/// Asks the end screen to start.
///
/// # Original (untabled)
/// - Address: `0x800B5250`
/// - Signature: `dGameCom::TheEndStart(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn the_end_start_800b5250() {
    request(THE_END, 0x249);
}

/// The movie scene's message window, when both exist.
unsafe fn movie_message() -> Option<usize> {
    const MOVIE: usize = SDA_BASE - 0x54C8;
    let movie = read_u32(MOVIE) as usize;
    if movie == 0 {
        return None;
    }
    let window = read_u32(movie + 0xC8) as usize;
    (window != 0).then_some(window)
}

/// Shows movie message 1 to 3.
///
/// # Original (untabled)
/// - Address: `0x800B5280`
/// - Signature: `dGameCom::MovieMessageDisp(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn movie_message_disp_800b5280(message: u32) {
    if let Some(window) = movie_message() {
        if message.wrapping_sub(1) > 2 {
            return;
        }
        write_u8(window + 0x259, 1);
        write_u8(window + 0x25A, 1);
        write_u32(window + 0x260, message);
    }
}

/// Asks a shown movie message to close.
///
/// # Original (untabled)
/// - Address: `0x800B52C0`
/// - Signature: `dGameCom::MovieMessageClose(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn movie_message_close_800b52c0() {
    if let Some(window) = movie_message() {
        if read_u8(window + 0x259) != 0 {
            write_u8(window + 0x25B, 1);
        }
    }
}

/// Returns 1 when any player's character has no continue count left.
///
/// # Original (untabled)
/// - Address: `0x800B52F0`
/// - Signature: `dGameCom::chkContinue(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn chk_continue_800b52f0() -> u32 {
    const CONTINUES: usize = 0x8035_4E90;
    for player in 0..4 {
        let first = read_u32(PLAYER_CHARACTERS + player * 4);
        let character = read_u32(element(PLAYER_CHARACTERS, first, 4, 0));
        if read_u32(element(CONTINUES, character, 4, 0)) == 0 {
            return 1;
        }
    }
    0
}

/// Destroys a static 36-byte object at program exit.
///
/// # Original (untabled)
/// - Address: `0x800B58C0`
/// - Signature: `__arraydtor$82054(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn array_destructor_800b58c0() {
    call4(DESTROY_ARRAY, 0x8031_55D8, EMPTY_DESTRUCTOR, 36, 1);
}

/// Builds the Piranha Plant body's matrix from its position and angles and calculates the model.
///
/// # Original (untabled)
/// - Address: `0x800B6530`
/// - Signature: `dHanaBodyBase_c::calcMdl(const mVec3_c&)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn hana_body_calc_mdl_800b6530(this: usize, scale: usize) {
    const MTX_TRANS: usize = 0x801C_0BD0;
    const MTX_CONCAT: usize = 0x801C_0540;
    let z = read_f32(this + 0x88);
    let y = read_f32(this + 0x84);
    let x = read_f32(this + 0x80);
    let position = GuestLocal::at_frame(0x1C, [x, y, z]);
    let angles = GuestLocal::at_frame(0x14, [read_u16(this + 0x8C), read_u16(this + 0x8E), read_u16(this + 0x90)]);
    call3(0x8006_4AF0, position.as_ptr() as u32, angles.as_ptr() as u32, 1);

    let matrix = GuestLocal::at_frame_unwritten(0x88, [0u32; 12]);
    let matrix_addr = matrix.as_ptr() as u32;
    crate::game::bases::call_f32x3_u32(MTX_TRANS, position[0], position[1], position[2], matrix_addr);
    let angle_y = GuestLocal::at_frame(0x10, angles[1]);
    call2(0x8016_EDD0, matrix_addr, angle_y.as_ptr() as u32);
    let angle_x = GuestLocal::at_frame(0x0C, angles[0]);
    call2(0x8016_ECB0, matrix_addr, angle_x.as_ptr() as u32);

    let zero = read_f32(SDA2_BASE - 0x6AB4);
    let first_y = read_f32(SDA2_BASE - 0x6AB0);
    let first = GuestLocal::at_frame_unwritten(0x58, [0u32; 12]);
    crate::game::bases::call_f32x3_u32(MTX_TRANS, zero, first_y, zero, first.as_ptr() as u32);
    call3(MTX_CONCAT, matrix_addr, first.as_ptr() as u32, matrix_addr);
    let angle_z = GuestLocal::at_frame(0x08, angles[2]);
    call2(0x8016_EEF0, matrix_addr, angle_z.as_ptr() as u32);

    let zero = read_f32(SDA2_BASE - 0x6AB4);
    let second_y = read_f32(SDA2_BASE - 0x6AAC);
    let second = GuestLocal::at_frame_unwritten(0x28, [0u32; 12]);
    crate::game::bases::call_f32x3_u32(MTX_TRANS, zero, second_y, zero, second.as_ptr() as u32);
    call3(MTX_CONCAT, matrix_addr, second.as_ptr() as u32, matrix_addr);

    let model = (this + 8) as u32;
    call2(0x8016_A170, model, matrix_addr);
    call2(0x8016_A150, model, scale as u32);
    call2(0x8016_A1A0, model, 0);
    call_virtual(this, 0x48);
}

/// Returns the distance for the Piranha Plant body, proportional to its head's `+0xDC`.
///
/// # Original (untabled)
/// - Address: `0x800B70D0`
/// - Signature: `dHanaBody_c::getDist(void) const`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn hana_body_get_dist_800b70d0(this: usize) -> f32 {
    let owner = read_u32(this + 0x224) as usize;
    read_f32(SDA2_BASE - 0x6A8C) * read_f32(owner + 0xDC)
}

/// Eases the angle at `+0x230` toward a slope angle.
///
/// # Original (untabled)
/// - Address: `0x800B7510`
/// - Signature: `dHanaBigHead_c::calcSakaAngle(short)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn calc_saka_angle_800b7510(this: usize, target: u32) -> u32 {
    call3(0x8015_F4F0, (this + 0x230) as u32, target as u16 as i16 as u32, 0x100)
}

/// Writes the alpha byte of every link of the chain.
///
/// # Original (untabled)
/// - Address: `0x800B95B0`
/// - Signature: `dIggyWanKusari_c::setAlphaForKameckMagic(unsigned char)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_alpha_for_kameck_magic_800b95b0(this: usize, alpha: u8) {
    let mut link = read_u32(this + 0x20) as usize;
    let mut index = 0i32;
    while index < read_u32(this + 0x1C) as i32 {
        write_u8(link + 0x40, alpha);
        index += 1;
        link = read_u32(link + 0x88) as usize;
    }
}

/// Returns the old Piranha Plant word at `index`.
///
/// # Original (untabled)
/// - Address: `0x800BBC80`
/// - Signature: `dInfo_c::GetIbaraOld(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_ibara_old_800bbc80(this: usize, index: u32) -> u32 {
    read_u32(element(this, index, 4, 0x348))
}

/// Destroys a static 36-byte object at program exit.
///
/// # Original (untabled)
/// - Address: `0x800BBD10`
/// - Signature: `__arraydtor$68604(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn array_destructor_800bbd10() {
    call4(DESTROY_ARRAY, 0x8031_5B68, EMPTY_DESTRUCTOR, 36, 1);
}

/// Draws through the embedded model's virtual at `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x800BC010`
/// - Signature: `dKADr_c::draw(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn kadr_draw_800bc010(this: usize) -> u32 {
    call_virtual(this + 0x28, 0x14)
}

/// Removes through the embedded object's virtual at `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x800BCB70`
/// - Signature: `dKinokoliftDr_c::remove(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn kinoko_lift_dr_remove_800bcb70(this: usize) -> u32 {
    call_virtual(this + 4, 0x10)
}

/// Resets the lift's appear bounce.
///
/// # Original (untabled)
/// - Address: `0x800BFE70`
/// - Signature: `dLiftAppear_c::init_boyon(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn lift_appear_init_boyon_800bfe70(this: usize) {
    let scale = read_f32(SDA2_BASE - 0x68B8);
    let speed = read_f32(SDA2_BASE - 0x68B4);
    write_f32(this, scale);
    write_f32(this + 4, speed);
    write_u16(this + 8, 0);
    write_u8(this + 0xA, 0);
}

/// Starts the disappear bounce, or ends at once when already at zero size.
///
/// # Original (untabled)
/// - Address: `0x800BFFC0`
/// - Signature: `dLiftAppear_c::disappear_boyon(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn lift_appear_disappear_boyon_800bffc0(this: usize) {
    let zero = read_f32(SDA2_BASE - 0x68B8);
    let state = if zero != read_f32(this) { 3 } else { 0 };
    write_u8(this + 0xA, state);
}

/// Puts the lift at its normal size.
///
/// # Original (untabled)
/// - Address: `0x800BFFF0`
/// - Signature: `dLiftAppear_c::normal_size_boyon(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn lift_appear_normal_size_boyon_800bfff0(this: usize) {
    write_f32(this, read_f32(SDA2_BASE - 0x68B4));
    write_u8(this + 0xA, 2);
}

/// Advances a position toward the end of a range by an eased step; returns 1 on arrival.
///
/// # Original (untabled)
/// - Address: `0x800C0260`
/// - Signature: `unnamed (float* step, const struct* range, float* position)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn step_toward_range_end_800c0260(step_out: usize, range: usize, position: usize) -> u32 {
    let mirrored = read_u32(range);
    let max_step = read_f32(range + 4);
    let mut current = read_f32(position);
    let mut start = read_f32(range + 8);
    let mut end = read_f32(range + 0xC);
    if mirrored != 0 {
        current = -current;
        start = -start;
        end = -end;
    }
    let factor = read_f32(SDA2_BASE - 0x6890);
    let bias = read_f32(SDA2_BASE - 0x688C);
    let from_start = (current - start) * factor + bias;
    let to_end = (end - current) * factor + bias;
    let mut step = if from_start < to_end { from_start } else { to_end };
    if step > max_step {
        step = max_step;
    }
    current += step;
    let mut arrived = 0;
    if current >= end {
        current = end;
        step = read_f32(SDA2_BASE - 0x6888);
        arrived = 1;
    }
    if mirrored != 0 {
        step = -step;
        current = -current;
    }
    write_f32(position, current);
    write_f32(step_out, step);
    arrived
}

/// Stores a 2D vector at `index` of an array.
///
/// # Original (untabled)
/// - Address: `0x800C1560`
/// - Signature: `unnamed (mVec2_c* array, const mVec2_c& value, int index)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_vec2_element_800c1560(array: usize, value: usize, index: u32) {
    let entry = element(array, index, 8, 0);
    write_f32(entry, read_f32(value));
    write_f32(entry + 4, read_f32(value + 4));
}

/// Constructs an animation group.
///
/// # Original (untabled)
/// - Address: `0x800C91B0`
/// - Signature: `m2d::AnmGroup_c::AnmGroup_c(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn anm_group_construct_800c91b0(this: usize) -> u32 {
    let one = read_f32(SDA2_BASE - 0x6788);
    let zero = read_f32(SDA2_BASE - 0x6784);
    write_u32(this, (this + 0x10) as u32);
    write_u32(this + 4, 0);
    write_u32(this + 8, 0);
    write_u8(this + 0xC, 0);
    write_u32(this + 0x10, 0x8031_745C);
    write_f32(this + 0x14, one);
    write_f32(this + 0x18, one);
    write_f32(this + 0x1C, one);
    write_f32(this + 0x20, zero);
    this as u32
}

/// Draws the cave mask through the shared mask body.
///
/// # Original (untabled)
/// - Address: `0x800CB7F0`
/// - Signature: `texMaskCaveColor_c::drawOpa(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn tex_mask_cave_color_draw_opa_800cb7f0(this: usize) -> u32 {
    call1(0x800C_B810, this as u32)
}

/// Draws the dark mask through the shared mask body.
///
/// # Original (untabled)
/// - Address: `0x800CB800`
/// - Signature: `texMaskDark_c::drawXlu(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn tex_mask_dark_draw_xlu_800cb800(this: usize) -> u32 {
    call1(0x800C_B810, this as u32)
}

/// Constructs a map actor.
///
/// # Original (untabled)
/// - Address: `0x800CD9C0`
/// - Signature: `dMdActor_c::construct(unsigned short, dBase_c*, unsigned long, const mVec3_c*, const mAng3_c*)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn md_actor_construct_800cd9c0(profile: u32, parent: usize, param: u32, position: usize, angle: usize) -> u32 {
    call5(0x8006_CBA0, profile, parent as u32, param, position as u32, angle as u32)
}

/// Destroys a static 36-byte object at program exit.
///
/// # Original (untabled)
/// - Address: `0x800CDA50`
/// - Signature: `__arraydtor$63024(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn array_destructor_800cda50() {
    call4(DESTROY_ARRAY, 0x8031_78F0, EMPTY_DESTRUCTOR, 36, 1);
}

/// Raises the staff credit high score when beaten.
///
/// # Original (untabled)
/// - Address: `0x800CE120`
/// - Signature: `dMj2dGame_c::setStaffCreditHighScore(unsigned short)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_staff_credit_high_score_800ce120(this: usize, score: u32) {
    if u32::from(read_u16(this + 0x66)) < score {
        write_u16(this + 0x66, score as u16);
    }
}

/// Returns the staff credit high score.
///
/// # Original (untabled)
/// - Address: `0x800CE140`
/// - Signature: `dMj2dGame_c::getStaffCreditHighScore(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_staff_credit_high_score_800ce140(this: usize) -> u32 {
    u32::from(read_u16(this + 0x66))
}

/// Marks a how-to-play menu as opened.
///
/// # Original (untabled)
/// - Address: `0x800CE150`
/// - Signature: `dMj2dGame_c::onOtehonMenuOpenFlag(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn on_otehon_menu_open_flag_800ce150(this: usize, menu: u32) {
    write_u8(element(this, menu, 1, 0x6FC), 1);
}

/// Tells whether a how-to-play menu was opened.
///
/// # Original (untabled)
/// - Address: `0x800CE160`
/// - Signature: `dMj2dGame_c::isOtehonMenuOpenFlag(int) const`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn is_otehon_menu_open_flag_800ce160(this: usize, menu: u32) -> u32 {
    u32::from(read_u8(element(this, menu, 1, 0x6FC)) != 0)
}

/// Records collected star coins (three bits) of a course.
///
/// # Original (untabled)
/// - Address: `0x800CE180`
/// - Signature: `dMj2dGame_c::setCollectCoin(int, int, unsigned char)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_collect_coin_800ce180(this: usize, world: u32, course: u32, coins: u32) {
    call4(0x800C_E3F0, this as u32, world, course, coins & 7);
}

/// Stores a course's death count, flagging the file once eight are reached.
///
/// # Original (untabled)
/// - Address: `0x800CE260`
/// - Signature: `dMj2dGame_c::setDeathCount(int, int, bool, unsigned char)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_death_count_800ce260(this: usize, world: u32, course: u32, switch_palace: u32, count: u32) {
    if count >= 8 && (world as i32) < 8 && ((course as i32) <= 23 || course == 37) {
        write_u8(this + 2, read_u8(this + 2) | 0x40);
    }
    if switch_palace != 0 && world == 2 && course == 3 {
        write_u8(this + 0x968, count as u8);
    } else {
        write_u8(element(element(this, world, 42, 0), course, 1, 0x7C4), count as u8);
    }
}

/// Returns a course's death count.
///
/// # Original (untabled)
/// - Address: `0x800CE2C0`
/// - Signature: `dMj2dGame_c::getDeathCount(int, int, bool) const`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_death_count_800ce2c0(this: usize, world: u32, course: u32, switch_palace: u32) -> u32 {
    if switch_palace != 0 && world == 2 && course == 3 {
        u32::from(read_u8(this + 0x968))
    } else {
        u32::from(read_u8(element(element(this, world, 42, 0), course, 1, 0x7C4)))
    }
}

/// Stores a player's continue count.
///
/// # Original (untabled)
/// - Address: `0x800CE310`
/// - Signature: `dMj2dGame_c::setContinue(int, signed char)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_continue_800ce310(this: usize, player: u32, count: u32) {
    write_u8(element(this, player, 1, 0x1A), count as u8);
}

/// Returns a player's continue count.
///
/// # Original (untabled)
/// - Address: `0x800CE320`
/// - Signature: `dMj2dGame_c::getContinue(int) const`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_continue_800ce320(this: usize, player: u32) -> i32 {
    i32::from(read_u8(element(this, player, 1, 0x1A)) as i8)
}

/// Sets flags of a world.
///
/// # Original (untabled)
/// - Address: `0x800CE360`
/// - Signature: `dMj2dGame_c::onWorldDataFlag(int, unsigned char)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn on_world_data_flag_800ce360(this: usize, world: u32, mask: u32) {
    let flags = element(this, world, 1, 0x32);
    write_u8(flags, read_u8(flags) | mask as u8);
}

/// Clears flags of a world.
///
/// # Original (untabled)
/// - Address: `0x800CE380`
/// - Signature: `dMj2dGame_c::offWorldDataFlag(int, unsigned char)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn off_world_data_flag_800ce380(this: usize, world: u32, mask: u32) {
    let flags = element(this, world, 1, 0x32);
    write_u8(flags, read_u8(flags) & !(mask as u8));
}

/// A course's halfword in a table of 42 courses per world.
fn play_count(this: usize, world: u32, course: u32, table: u32) -> usize {
    element(element(this, world, 84, 0), course, 2, table)
}

/// Returns a course's Free Mode play count.
///
/// # Original (untabled)
/// - Address: `0x800CE600`
/// - Signature: `dMj2dHeader_c::getPlayCountFreeMode(int, int) const`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_play_count_free_mode_800ce600(this: usize, world: u32, course: u32) -> u32 {
    u32::from(read_u16(play_count(this, world, course, 8)))
}

/// Stores a course's Free Mode play count.
///
/// # Original (untabled)
/// - Address: `0x800CE620`
/// - Signature: `dMj2dHeader_c::setPlayCountFreeMode(int, int, int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_play_count_free_mode_800ce620(this: usize, world: u32, course: u32, count: u32) {
    write_u16(play_count(this, world, course, 8), count as u16);
}

/// Returns a course's Coin Battle play count.
///
/// # Original (untabled)
/// - Address: `0x800CE640`
/// - Signature: `dMj2dHeader_c::getPlayCountCoinBattle(int, int) const`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_play_count_coin_battle_800ce640(this: usize, world: u32, course: u32) -> u32 {
    u32::from(read_u16(play_count(this, world, course, 0x350)))
}

/// Stores a course's Coin Battle play count.
///
/// # Original (untabled)
/// - Address: `0x800CE660`
/// - Signature: `dMj2dHeader_c::setPlayCountCoinBattle(int, int, int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_play_count_coin_battle_800ce660(this: usize, world: u32, course: u32, count: u32) {
    write_u16(play_count(this, world, course, 0x350), count as u16);
}

/// Tells whether a world is open in multiplayer.
///
/// # Original (untabled)
/// - Address: `0x800CE6A0`
/// - Signature: `dMj2dHeader_c::isMultiWorldOpenFlag(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn is_multi_world_open_flag_800ce6a0(this: usize, world: u32) -> u32 {
    let bit = 1u32.checked_shl(world & 0x3F).unwrap_or(0);
    u32::from(u32::from(read_u16(this + 0x698)) & bit != 0)
}

/// Frees the `dNext_c` instance.
///
/// # Original (untabled)
/// - Address: `0x800CFC60`
/// - Signature: `dNext_c::deleteInstance(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn next_delete_instance_800cfc60() {
    const INSTANCE: usize = SDA_BASE - 0x56C0;
    let instance = read_u32(INSTANCE);
    if instance == 0 {
        return;
    }
    write_u32(INSTANCE, 0);
    call1(OPERATOR_DELETE, instance);
}

/// Resets the next-scene request.
///
/// # Original (untabled)
/// - Address: `0x800CFC80`
/// - Signature: `dNext_c::initialize(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn next_initialize_800cfc80(this: usize) {
    write_u8(this + 0x18, 0);
    write_u8(this + 0x19, 0);
    write_u8(this + 0x1A, 0);
    write_u16(this + 0x1C, 180);
}

/// Counts down a requested scene change and then performs it.
///
/// # Original (untabled)
/// - Address: `0x800D0270`
/// - Signature: `dNext_c::execute(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn next_execute_800d0270(this: usize) {
    const HOLD: usize = SDA_BASE - 0x5463;
    const PLAYERS_WAITING: usize = SDA_BASE - 0x59E0;
    if read_u8(HOLD) != 0 || read_u8(this + 0x18) == 0 || read_u8(this + 0x19) == 0 || read_u8(this + 0x1A) != 0 {
        return;
    }
    if read_u32(PLAYERS_WAITING) as i32 > 1 {
        let timer = read_u16(this + 0x1C);
        if timer != 0 {
            write_u16(this + 0x1C, timer - 1);
            return;
        }
    }
    call1(0x800D_0100, this as u32);
}

const OBJ_BLOCK_MANAGER: usize = SDA_BASE - 0x56B8;
/// List of the object blocks: `{ ?, next, block }` nodes.
const OBJ_BLOCK_LIST: usize = SDA_BASE - 0x56B0;

/// Registers the object block manager instance.
///
/// # Original (untabled)
/// - Address: `0x800D02D0`
/// - Signature: `dObjBlockMng_c::dObjBlockMng_c(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn obj_block_mng_construct_800d02d0(this: usize) -> u32 {
    write_u32(OBJ_BLOCK_MANAGER, this as u32);
    this as u32
}

/// Returns the status of the block with this id at this position, 0 when there is none.
///
/// # Original (untabled)
/// - Address: `0x800D0520`
/// - Signature: `dObjBlockMng_c::create_objblock_check(mVec3_c*, unsigned short)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn create_objblock_check_800d0520(_this: usize, position: usize, id: u32) -> u32 {
    let mut node = read_u32(OBJ_BLOCK_LIST) as usize;
    while node != 0 {
        let block = read_u32(node + 8) as usize;
        node = read_u32(node + 4) as usize;
        if id == u32::from(read_u16(block + 0x20))
            && read_f32(position) == read_f32(block + 0xC)
            && read_f32(position + 4) == read_f32(block + 0x10)
            && read_f32(position + 8) == read_f32(block + 0x14)
        {
            return read_u32(block + 0x18);
        }
    }
    0
}

/// Advances every block's status: 1 and 4 become 2, 3 and 5 become 0.
///
/// # Original (untabled)
/// - Address: `0x800D0590`
/// - Signature: `dObjBlockMng_c::objblock_status_chenge(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn objblock_status_change_800d0590(_this: usize) {
    let mut node = read_u32(OBJ_BLOCK_LIST) as usize;
    while node != 0 {
        let block = read_u32(node + 8) as usize;
        node = read_u32(node + 4) as usize;
        match read_u32(block + 0x18) {
            1 | 4 => write_u32(block + 0x18, 2),
            3 | 5 => write_u32(block + 0x18, 0),
            _ => {}
        }
    }
}

/// Constructs one controller's extension state.
///
/// # Original (untabled)
/// - Address: `0x800D0910`
/// - Signature: `dPad::ex_c::ex_c(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn pad_ex_construct_800d0910(this: usize) -> u32 {
    let zero = read_f32(SDA2_BASE - 0x669C);
    for index in 0..7 {
        write_f32(this + index * 4, zero);
    }
    write_u16(this + 0x1C, 0);
    this as u32
}

/// Destroys the four static controller states at program exit.
///
/// # Original (untabled)
/// - Address: `0x800D0980`
/// - Signature: `__arraydtor$52278(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn array_destructor_800d0980() {
    call4(DESTROY_ARRAY, 0x8037_0D10, 0x800D_0940, 32, 4);
}

const PAUSE_MANAGER: usize = SDA_BASE - 0x56A8;
const PAUSE_ACTIVE: usize = SDA_BASE - 0x56A0;
const PAUSE_ENABLED: usize = SDA_BASE - 0x569F;
const IS_SINGLE: usize = SDA_BASE - 0x569E;
const PLAYER_COUNT: usize = SDA_BASE - 0x547C;

/// Constructs the pause manager.
///
/// # Original (untabled)
/// - Address: `0x800D09A0`
/// - Signature: `PauseManager_c::PauseManager_c(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn pause_manager_construct_800d09a0(this: usize) -> u32 {
    write_u32(this, 0x8031_7A60);
    write_u8(this + 0x18, 0);
    write_u32(PAUSE_MANAGER, this as u32);
    write_u8(PAUSE_ACTIVE, 0);
    write_u8(this + 0x1A, 0);
    this as u32
}

/// Records whether one player is playing as the course opens.
///
/// # Original (untabled)
/// - Address: `0x800D0A20`
/// - Signature: `PauseManager_c::CourseHoinitialize(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn pause_course_initialize_800d0a20(this: usize) {
    let single = read_u32(PLAYER_COUNT) == 1;
    write_u8(IS_SINGLE, u8::from(single));
    write_u8(this + 0x1D, 0);
}

/// Resets the pause state and enables pausing.
///
/// # Original (untabled)
/// - Address: `0x800D0A40`
/// - Signature: `PauseManager_c::initialize(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn pause_initialize_800d0a40(this: usize) {
    write_u8(this + 0x18, 0);
    write_u32(this + 4, 0);
    write_u32(this + 8, 0);
    write_u8(this + 0x19, 0);
    write_u8(PAUSE_ENABLED, 1);
    write_u8(PAUSE_ACTIVE, 0);
    write_u8(this + 0x1B, 0);
    write_u8(this + 0x1C, 0);
}

/// Ends the pause, showing the quit confirmation message when that was chosen.
///
/// # Original (untabled)
/// - Address: `0x800D0F20`
/// - Signature: `PauseManager_c::ProcMainPauseOff(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn proc_main_pause_off_800d0f20(this: usize) {
    const FADER: usize = SDA_BASE - 0x5344;
    const GAME_FLAGS: usize = SDA_BASE - 0x5700;
    const START_GAME_INFO: usize = 0x8031_5B90;
    if read_u8(read_u32(FADER) as usize + 0x291) != 0 {
        return;
    }
    let chosen = read_u8(this + 0x19);
    write_u32(this + 4, 0);
    write_u8(this + 0x1A, 1);
    if chosen != 0 {
        let action = read_u32(this + 8);
        write_u8(this + 0x19, 0);
        if action == 1 {
            let info = read_u32(GAME_INFO) as usize;
            let window = read_u32(info + 0x1204) as usize;
            write_u8(window + 0x295, 1);
            let message = if read_u32(GAME_FLAGS) & 0x10 != 0 {
                13
            } else if read_u8(START_GAME_INFO + 0xD) == 0x28 {
                26
            } else {
                12
            };
            write_u32(window + 0x28C, message);
            write_u32(this + 0x14, 1);
            write_u32(this + 4, 5);
            return;
        }
    }
    write_u8(PAUSE_ACTIVE, 0);
    write_u8(this + 0x18, read_u8(this + 0x18) & 0xFE);
}

/// Asks for the Super Guide offer window.
///
/// # Original (untabled)
/// - Address: `0x800D14B0`
/// - Signature: `PauseManager_c::onDispOtasukeWindow(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn on_disp_otasuke_window_800d14b0(_this: usize) {
    const HELP_WINDOW_OWNER: usize = SDA_BASE - 0x56A4;
    write_u8(read_u32(HELP_WINDOW_OWNER) as usize + 0x269, 1);
    if read_u32(PLAYER_COUNT) != 0 {
        return;
    }
    write_u8(read_u32(HELP_WINDOW_OWNER) as usize + 0x26D, 1);
}

/// Ends of the doubly linked list of pole controllers (`+8` previous, `+0xC` next).
const POLE_LIST_LAST: usize = SDA_BASE - 0x5698;
const POLE_LIST_FIRST: usize = SDA_BASE - 0x5694;

/// Resets a pole controller.
///
/// # Original (untabled)
/// - Address: `0x800D2390`
/// - Signature: `dPole_ctr_c::init(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn pole_ctr_init_800d2390(this: usize) {
    write_u32(this + 8, 0);
    write_u32(this + 0xC, 0);
    write_u32(this + 0x10, 0);
    write_u8(this + 0x21, 0);
    write_u16(this + 0x1E, 0xFFFF);
}

/// Adds a pole controller to the list once.
///
/// # Original (untabled)
/// - Address: `0x800D23B0`
/// - Signature: `dPole_ctr_c::entry(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn pole_ctr_entry_800d23b0(this: usize) {
    if read_u8(this + 0x21) != 0 {
        return;
    }
    let last = read_u32(POLE_LIST_LAST) as usize;
    write_u32(this + 8, last as u32);
    write_u32(POLE_LIST_LAST, this as u32);
    if last == 0 {
        write_u32(this + 0xC, read_u32(POLE_LIST_FIRST));
        write_u32(POLE_LIST_FIRST, this as u32);
    } else {
        write_u32(this + 0xC, read_u32(last + 0xC));
        write_u32(last + 0xC, this as u32);
    }
    write_u8(this + 0x21, 1);
}

/// Removes a pole controller from the list and resets it.
///
/// # Original (untabled)
/// - Address: `0x800D2400`
/// - Signature: `dPole_ctr_c::release(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn pole_ctr_release_800d2400(this: usize) {
    if read_u8(this + 0x21) == 0 {
        return;
    }
    let previous = read_u32(this + 8) as usize;
    if previous != 0 {
        write_u32(previous + 0xC, read_u32(this + 0xC));
    } else {
        write_u32(POLE_LIST_FIRST, read_u32(this + 0xC));
    }
    let next = read_u32(this + 0xC) as usize;
    if next != 0 {
        write_u32(next + 8, read_u32(this + 8));
    } else {
        write_u32(POLE_LIST_LAST, read_u32(this + 8));
    }
    pole_ctr_init_800d2390(this);
}

/// Switches the frame to its waiting state.
///
/// # Original (untabled)
/// - Address: `0x800D7980`
/// - Signature: `dPosGoAndComeExeFrm_c::changeStateToWait(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn change_state_to_wait_800d7980(this: usize) -> u32 {
    const STATE_WAIT: u32 = 0x8037_17E0;
    write_u8(this + 0x74, 1);
    write_u32(this + 0x64, read_u32(this + 0x58));
    let vtable = read_u32(this) as usize;
    call2(read_u32(vtable + 0x18) as usize, this as u32, STATE_WAIT)
}

/// Adds to the shake amount.
///
/// # Original (untabled)
/// - Address: `0x800D81D0`
/// - Signature: `dPosShake_c::startShake(float)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn start_shake_800d81d0(this: usize, amount: f32) {
    write_f32(this + 4, read_f32(this + 4) + amount);
}

/// Turns a P-switch type on and sets its time.
///
/// # Original (untabled)
/// - Address: `0x800D8800`
/// - Signature: `dPSwManager_c::onSwitch(dPSwManager_c::SwType_e, int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn psw_on_switch_800d8800(this: usize, switch_type: u32, time: u32) -> u32 {
    let bit = 1u32.checked_shl(switch_type & 0x3F).unwrap_or(0);
    write_u32(this + 4, read_u32(this + 4) | bit);
    call3(0x800D_8840, this as u32, switch_type, time)
}

/// Sets the roll's left and right line positions.
///
/// # Original (untabled)
/// - Address: `0x800DB2B0`
/// - Signature: `dRideRoll_c::setLineLR(float, float)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_line_lr_800db2b0(this: usize, left: f32, right: f32) {
    write_f32(this + 0x5C, left);
    write_f32(this + 0x58, right);
    write_f32(this + 0x34, right - left);
}

/// Sets the roll's line positions, both scaled.
///
/// # Original (untabled)
/// - Address: `0x800DB2D0`
/// - Signature: `dRideRoll_c::setLineLR(float, float, float)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_line_lr_800db2d0(this: usize, left: f32, right: f32, scale: f32) {
    let left = left * scale;
    let right = right * scale;
    write_f32(this + 0x5C, left);
    write_f32(this + 0x58, right);
    write_f32(this + 0x34, right - left);
}

/// Flags all four remotes for reset.
///
/// # Original (untabled)
/// - Address: `0x800DBEE0`
/// - Signature: `dRemoconMng_c::reset(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn remocon_mng_reset_800dbee0(this: usize) {
    for index in 1..=4 {
        let remote = read_u32(this + index * 4) as usize;
        write_u8(remote + 0x54, 1);
    }
}

/// Controller device event callback.
///
/// # Original (untabled)
/// - Address: `0x800DBF10`
/// - Signature: `ClearDeviceCallback(long)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn clear_device_callback_800dbf10(event: u32) {
    const HOME_BUTTON_OWNER: usize = SDA_BASE - 0x5704;
    if event == 0 {
        call1(0x801D_FAE0, event);
    } else if event == 1 {
        let owner = read_u32(HOME_BUTTON_OWNER) as usize;
        if owner != 0 && read_u8(owner + 0xB5B) != 0 {
            call0(0x800B_45A0);
        }
    }
}

/// Clears the given play bits of the replay.
///
/// # Original (untabled)
/// - Address: `0x800DDF80`
/// - Signature: `dReplayPlay_c::startPlay(unsigned short)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn replay_play_start_play_800ddf80(this: usize, bits: u32) {
    write_u16(this + 0xA8, read_u16(this + 0xA8) & !(bits as u16));
}

/// Constructs an empty resource record.
///
/// # Original (untabled)
/// - Address: `0x800DE940`
/// - Signature: `dRes_c::info_c::info_c(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn res_info_construct_800de940(this: usize) -> u32 {
    write_u16(this + 0x20, 0);
    for offset in [0x24, 0x28, 0x2C, 0x30, 0x38, 0x3C] {
        write_u32(this + offset, 0);
    }
    this as u32
}

const SAVE_SLOT_SIZE: u32 = 0x980;

/// Copies one save slot over another and prepares the copy's quick save.
///
/// # Original (untabled)
/// - Address: `0x800E03E0`
/// - Signature: `dSaveMng_c::saveGameCopy(signed char, signed char)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn save_game_copy_800e03e0(this: usize, to: i8, from: i8) {
    let destination = element(this, to as u32, SAVE_SLOT_SIZE, 0);
    let source = element(this, from as u32, SAVE_SLOT_SIZE, 0);
    for offset in (0..SAVE_SLOT_SIZE as usize).step_by(8) {
        let first = read_u32(source + 0x6C0 + offset);
        let second = read_u32(source + 0x6C4 + offset);
        write_u32(destination + 0x6C0 + offset, first);
        write_u32(destination + 0x6C4 + offset, second);
    }
    call1(0x800C_DED0, (destination as u32).wrapping_add(0x2340));
}

const SAVE_THREAD: usize = SDA_BASE - 0x56C8;

/// Copies `len` bytes of guest memory a word at a time.
unsafe fn copy_words(destination: usize, source: usize, len: usize) {
    for offset in (0..len).step_by(4) {
        write_u32(destination + offset, read_u32(source + offset));
    }
}

/// Builds the save image on the stack (the stored image, with the live header
/// and the current file's `slot`) and hands it to the save thread.
unsafe fn start_quick_nand(this: usize, get_slot: usize) -> u32 {
    let stored = call1(0x800C_FBB0, this as u32);
    // stwux leaves the runtime's fixed-frame base at the incoming r1.
    // The buffer starts at (r1 & !31) - 0x3FE0 + 0x20.
    let buffer = GuestLocal::at_frame_unwritten(0u32.wrapping_sub(0x3FC0 + 31), [0u8; 0x3FA0 + 31]);
    let image = (buffer.as_ptr() as usize + 31) & !31;
    call3(0x8000_4364, image as u32, stored, 0x3FA0);
    copy_words(image, this + 0x20, 0x6A0);
    let file = i32::from(read_u8(image + 6) as i8) as u32;
    let record = call2(get_slot, this as u32, file) as usize;
    let destination = element(image, file, SAVE_SLOT_SIZE, 0x2320);
    copy_words(destination, record, SAVE_SLOT_SIZE as usize);
    let result = call2(0x800C_F080, read_u32(SAVE_THREAD), image as u32);
    write_u8(this, result as u8);
    result & 0xFF
}

/// Writes a quick save of the current file to NAND.
///
/// # Original (untabled)
/// - Address: `0x800E0D20`
/// - Signature: `dSaveMng_c::startQuickNandSave(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn start_quick_nand_save_800e0d20(this: usize) -> u32 {
    start_quick_nand(this, 0x800E_0380)
}

/// Writes NAND with the current file's quick save slot taken from `0x800E03B0`.
///
/// # Original (untabled)
/// - Address: `0x800E11D0`
/// - Signature: `dSaveMng_c::startDeleteQuickNandSave(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn start_delete_quick_nand_save_800e11d0(this: usize) -> u32 {
    start_quick_nand(this, 0x800E_03B0)
}

/// Asks the save thread to load.
///
/// # Original (untabled)
/// - Address: `0x800E1680`
/// - Signature: `dSaveMng_c::startNandLoad(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn start_nand_load_800e1680(_this: usize) -> u32 {
    call1(0x800C_F520, read_u32(SAVE_THREAD))
}

/// Sets both the fade-in and fade-out lengths.
///
/// # Original (untabled)
/// - Address: `0x800E1F70`
/// - Signature: `dScene_c::setFadeInOutFrame(unsigned short)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_fade_in_out_frame_800e1f70(frames: u32) {
    write_u16(SDA_BASE - 0x6F48, frames as u16);
    write_u16(SDA_BASE - 0x6F46, frames as u16);
}

/// Builds a rectangular rail from two opposite corners.
///
/// # Original (untabled)
/// - Address: `0x800E32F0`
/// - Signature: `SquareRail::init(float, float, float, float)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn square_rail_init_800e32f0(this: usize, x1: f32, y1: f32, x2: f32, y2: f32) {
    write_f32(this + 4, if x1 < x2 { x1 } else { x2 });
    write_f32(this + 0xC, if x1 > x2 { x1 } else { x2 });
    let low_y = if y1 < y2 { y1 } else { y2 };
    write_f32(this + 8, low_y);
    let max_y = if y1 > y2 { y1 } else { y2 };

    let max_x = read_f32(this + 0xC);
    let min_x = read_f32(this + 4);
    let zero = read_f32(SDA2_BASE - 0x63B8);
    let width = max_x - min_x;
    let min_y = read_f32(this + 8);
    let two = read_f32(SDA2_BASE - 0x63B4);
    let height = max_y - min_y;
    write_f32(this + 0x10, max_y);
    let second_corner = zero + width;
    let doubled_width = two * width;
    write_f32(this + 0x14, zero);
    let doubled_height = two * height;
    let third_corner = second_corner + height;
    write_f32(this + 0x18, second_corner);
    let length = doubled_width + doubled_height;
    write_f32(this + 0x1C, third_corner);
    let fourth_corner = third_corner + width;
    write_f32(this + 0x24, length);
    write_f32(this + 0x20, fourth_corner);
    write_u8(this + 0x28, 1);
}

/// Wraps a distance along a rail into `[0, length)`.
///
/// # Original (untabled)
/// - Address: `0x800E35C0`
/// - Signature: `unnamed (SquareRail, float)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn square_rail_wrap_distance_800e35c0(this: usize, distance: f32) -> f32 {
    let zero = read_f32(SDA2_BASE - 0x63B8);
    let mut distance = distance;
    while distance < zero {
        distance += read_f32(this + 0x24);
    }
    while distance >= read_f32(this + 0x24) {
        distance -= read_f32(this + 0x24);
    }
    distance
}

/// Requests the next stage and its parameter.
///
/// # Original (untabled)
/// - Address: `0x800E37D0`
/// - Signature: `dStage::setNextStage(unsigned char, unsigned long)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn set_next_stage_800e37d0(stage: u32, param: u32) -> u32 {
    const NEXT_STAGE: usize = SDA_BASE - 0x5617;
    write_u8(NEXT_STAGE, stage as u8);
    call3(0x800E_1E60, 5, param, 0)
}

/// Destroys the stage timer.
///
/// # Original (untabled)
/// - Address: `0x800E38E0`
/// - Signature: `dStageTimer_c::deleteInstance(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn stage_timer_delete_instance_800e38e0() {
    const INSTANCE: usize = SDA_BASE - 0x5610;
    let timer = read_u32(INSTANCE) as usize;
    if timer == 0 {
        return;
    }
    let vtable = read_u32(timer) as usize;
    call2(read_u32(vtable + 8) as usize, timer as u32, 1);
}

/// Clears every switch flag and its timers.
///
/// # Original (untabled)
/// - Address: `0x800E3AE0`
/// - Signature: `dSwitchFlagMng_c::init(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn switch_flag_mng_init_800e3ae0(this: usize) {
    write_u32(this + 4, 0);
    write_u32(this, 0);
    for index in 0..64 {
        write_u32(this + 0x488 + index * 4, 0);
        write_u8(this + 0x588 + index, 0);
    }
    write_u8(this + 0x6C8, 0xFF);
}

/// Returns the number of the lowest set switch bit, 255 for none.
///
/// # Original (untabled)
/// - Address: `0x800E4470`
/// - Signature: `dSwitchFlagMng_c::switchBittoNo(unsigned long long)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn switch_bit_to_no_800e4470(_this: usize, _unused: u32, bits_high: u32, bits_low: u32) -> u32 {
    let bits = (u64::from(bits_high) << 32) | u64::from(bits_low);
    if bits == 0 {
        255
    } else {
        bits.trailing_zeros()
    }
}

/// Registers a water level switch.
///
/// # Original (untabled)
/// - Address: `0x800E4550`
/// - Signature: `dSwitchFlagMng_c::WaterSwichYposEntry(int, float, float, signed char, unsigned long long)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn water_switch_ypos_entry_800e4550(
    this: usize,
    index: u32,
    y_pos: f32,
    y_offset: f32,
    mode: u32,
    _unused: u32,
    bits_high: u32,
    bits_low: u32,
) {
    write_f32(element(this, index, 4, 8), y_pos);
    write_u8(element(this, index, 1, 0x208), mode as u8);
    write_u32(element(this, index, 8, 0x24C), bits_low);
    write_u32(element(this, index, 8, 0x248), bits_high);
    write_f32(element(this, index, 4, 0x108), y_offset);
    write_u8(element(this, index, 1, 0x448), 1);
}

/// Returns a water switch's level.
///
/// # Original (untabled)
/// - Address: `0x800E4590`
/// - Signature: `dSwitchFlagMng_c::getWaterSwichYpos(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_water_switch_ypos_800e4590(this: usize, index: u32) -> f32 {
    read_f32(element(this, index, 4, 8))
}

/// Returns a water switch's level offset.
///
/// # Original (untabled)
/// - Address: `0x800E45A0`
/// - Signature: `dSwitchFlagMng_c::getWaterSwichYposOffset(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_water_switch_ypos_offset_800e45a0(this: usize, index: u32) -> f32 {
    read_f32(element(this, index, 4, 0x108))
}

/// Returns a water switch's mode.
///
/// # Original (untabled)
/// - Address: `0x800E45B0`
/// - Signature: `dSwitchFlagMng_c::getWaterSwichMode(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_water_switch_mode_800e45b0(this: usize, index: u32) -> u32 {
    u32::from(read_u8(element(this, index, 1, 0x208)))
}

/// Returns a water switch's flag bits (`r3:r4`).
///
/// # Original (untabled)
/// - Address: `0x800E45C0`
/// - Signature: `dSwitchFlagMng_c::getWaterSwichFlagBit(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_water_switch_flag_bit_800e45c0(this: usize, index: u32) -> u64 {
    let high = read_u32(element(this, index, 8, 0x248));
    let low = read_u32(element(this, index, 8, 0x24C));
    (u64::from(high) << 32) | u64::from(low)
}

/// Returns a water switch's started byte.
///
/// # Original (untabled)
/// - Address: `0x800E45E0`
/// - Signature: `dSwitchFlagMng_c::getWaterSwichStart(int)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn get_water_switch_start_800e45e0(this: usize, index: u32) -> u32 {
    u32::from(read_u8(element(this, index, 1, 0x448)))
}

/// Registers the ten-coin manager instance.
///
/// # Original (untabled)
/// - Address: `0x800E74C0`
/// - Signature: `dTenCoinMng_c::dTenCoinMng_c(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn ten_coin_mng_construct_800e74c0(this: usize) -> u32 {
    write_u32(SDA_BASE - 0x55B0, this as u32);
    this as u32
}

/// Evaluates a curve between two points; shifts both points' x by `-origin` in place.
///
/// # Original (untabled)
/// - Address: `0x800E7810`
/// - Signature: `Util::curve2(float, float, mVec2_c, mVec2_c)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn util_curve2_800e7810(x: f32, origin: f32, first: usize, second: usize) -> f32 {
    let value = read_f32(first);
    let zero = read_f32(SDA2_BASE - 0x6358);
    write_f32(first, value - origin);
    write_f32(second, read_f32(second) - origin);
    let second_x = read_f32(second);
    let second_squared = second_x * second_x;
    let first_x = read_f32(first);
    let difference = first_x * first_x - second_squared;
    if zero == difference {
        return zero;
    }
    let offset = x - origin;
    let first_y = read_f32(first + 4);
    let second_y = read_f32(second + 4);
    let slope = (first_y - second_y) / difference;
    let base = second_y - slope * second_squared;
    base + offset * (slope * offset)
}

const DISPLAY: usize = SDA_BASE - 0x5880;

/// Returns the display area's width.
///
/// # Original (untabled)
/// - Address: `0x800E7E30`
/// - Signature: `Util::dDisp_c::getSizeX(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn disp_get_size_x_800e7e30() -> f32 {
    read_f32(read_u32(DISPLAY) as usize + 0x40)
}

/// Returns the display area's x position.
///
/// # Original (untabled)
/// - Address: `0x800E7E40`
/// - Signature: `Util::dDisp_c::getPosX(void)`
///
/// # Safety
/// Guest pointers and the globals read must be live.
pub unsafe fn disp_get_pos_x_800e7e40() -> f32 {
    read_f32(read_u32(DISPLAY) as usize + 0x38)
}
