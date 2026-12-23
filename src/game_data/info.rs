//! `dInfo_c`: what is being played, carried from one scene to the next.
//!
//! It holds the grid of world-map enemies, the warp-pipe ("ibara") modes and
//! the parameters of the course about to start. Start here:
//! [`course_manager_set_course`] (`dInfo_c::startGame`).
//!
//! 19 functions: `0x800B2350`..`0x800BBC70`, plus one in `d_basesNP` at
//! `0x80614D40`. Layouts: `layouts/ui/dInfo_c.json`, `dInfo_enemy_s.json`,
//! `dInfo_StartGameInfo_s.json`.

use crate::game::layouts::{CourseOrderBData, CourseStateData, InfoIbaraNowAddrArray, InfoIbaraOldAddrArray, InfoUnkB56AddrArray};
use crate::game::layouts::{DInfo, DInfoEnemyS, DInfoStartGameInfoS};
use crate::game::stage::{
    stage_slot_construct, stage_slot_refresh, stage_slot_reset, COURSE_ID_70, COURSE_ID_80,
    COURSE_ID_90, COURSE_ID_A0, COURSE_INFO_B90, COURSE_LAYER_LOOKUP as GET_START_KINOKO_KIND,
    COURSE_LAYER_MAP, COURSE_MANAGER_VTABLE, COURSE_ORDER_A, COURSE_ORDER_B, COURSE_STATE,
    G_COURSE_FLAG_54FF, G_COURSE_FLAG_5484, G_COURSE_FLAG_5500, G_COURSE_FLAG_5507,
    G_COURSE_FLAG_5508, G_COURSE_MODE, G_COURSE_VALUE_59C0, G_STAGE_SLOT_OWNER,
    G_WORLD_STATE as G_SAVE_MNG, SCENE_REQUEST, STAGE_ACTOR_SETUP,
    W88_SLOT_SET as SET_STOCK_ITEM, WORLD_MAP_OWNER as GET_SAVE_GAME,
};
use crate::platform::{self, read_u32, read_u8, write_u32, write_u8};
use crate::game::layouts::{CourseTileRecord};
use crate::game::layouts::{UirInfoOrderA};
use crate::game::layouts::{UirInfoOrderB};
use crate::game::layouts::{UirInfoSlot};
use crate::game::layouts::{InfoRow4, InfoRow8};

/// The word value `-1`.
const NONE: u32 = 0xFFFF_FFFF;
/// `dSaveMng_c::getSaveGame` slot argument: the slot currently selected.
const CURRENT_SAVE_SLOT: u32 = NONE;
/// Course mode `G_COURSE_MODE` is set to by [`course_manager_reset`].
const INITIAL_COURSE_MODE: u32 = 2;
/// Course mode bit under which `startGame` sets `dInfo_c + 0x380`.
const COURSE_MODE_BIT_10: u32 = 0x10;
/// Course number whose second course is picked from the starting Toad house kind.
const COURSE_NO_START_KINOKO: u8 = 0x26;
/// Course numbers in this range, and `0x28`, leave `dInfo_c + 0xAF4` at -1.
const COURSE_NO_SPECIAL: core::ops::RangeInclusive<u8> = 0x19..=0x1F;
/// See [`COURSE_NO_SPECIAL`].
const COURSE_NO_0X28: u8 = 0x28;
/// Course number for which `dInfo_c + 0x60` survives a course load.
const COURSE_NO_KEEPS_UNK_60: u8 = 0x29;
/// Scene profile `startGame` asks for.
const STAGE_SCENE: u32 = 7;

/// Columns of the world-map enemy grid and entries of the ibara tables.
const ENTRY_COUNT: u32 = 12;
/// Rows of the world-map enemy grid.
const ENEMY_ROWS: u32 = 4;
/// Entry whose ibara modes start non-zero.
const IBARA_START_ENTRY: u32 = 4;

/// Offsets inside the block at `COURSE_STATE`; the per-player tables are
/// indexed by the player id.
const STATE_UNK_380: usize = 0x30;
const STATE_VALUE_59C0: usize = 0x40;
const STATE_ORDER_RANK: usize = 0x44;
const STATE_ID_70: usize = 0x54;
const STATE_ORDER_A_SET: usize = 0x64;
const STATE_ID_A0: usize = 0x68;
const STATE_ID_90: usize = 0x78;
const STATE_ID_80: usize = 0x88;

/// Address of the `dInfo_c::enemy_s` cell at column `x`, row `y`.
#[inline]
fn map_enemy_addr(info: DInfo, x: u32, y: u32) -> usize {
    info.map_enemy_addr() as usize + x as usize * 0x40 + y as usize * 0x10
}

/// Clears the given bits of the global flag word `0x80429F80`.
///
/// # Original
/// - Ghidra: `FUN_80614d40` at `0x80614d40` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614d40_FUN_80614d40.c`
///
/// # Arguments
/// * `mask` - bits to clear.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80429F80 &= !mask`.
///
/// # Safety
/// None; the word is writable BSS.
///
/// # Confidence
/// high - a single masked read-modify-write.
pub unsafe fn info_clear_course_mode_bits(mask: u32) {
    platform::write_u32(G_COURSE_MODE, platform::read_u32(G_COURSE_MODE) & !mask);
}

/// Constructs the course manager in place.
///
/// # Original
/// - Ghidra: `FUN_800bb090` at `0x800BB090` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb090_FUN_800bb090.c`
/// - observed: `*this = &DAT_80315ba0; FUN_8008ed70(this+8);
///   *(r13-0x5704) = this; FUN_800bb130(this); return this;`
///
/// # Arguments
/// - `this`: address of the course-manager block.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs the vtable, constructs the embedded stage slot and registers the
/// object in `*(r13-0x5704)`.
///
/// # Safety
/// `this..this+0xB5C` must be writable.
///
/// # Confidence
/// high - the vtable, the embedded slot and the global store are explicit. The
/// `0xB5C` size is inferred from the highest byte written by
/// [`course_manager_reset`].
pub unsafe fn course_manager_construct(this: usize) -> usize {
    write_u32(this, COURSE_MANAGER_VTABLE as u32);
    stage_slot_construct(DInfo::at(this).slot_addr() as usize);
    write_u32(G_STAGE_SLOT_OWNER, this as u32);
    course_manager_set_defaults(this);
    this
}

/// Sets the default object order and layer words of the course manager.
///
/// # Original
/// - Ghidra: `FUN_800bb130` at `0x800BB130` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb130_FUN_800bb130.c`
/// - observed: writes `0x80354E64=1`, `0x80354E60=0`, `0x80354E68=3`,
///   `0x80354E6C=2` and `this+0x388/+0x38C/+0x390=0`, `this+0x384=3`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Initialises the object-order table used by
/// [`course_manager_load_course`] and four manager words.
///
/// # Safety
/// `this+0x384..this+0x393` must be writable.
///
/// # Confidence
/// high - every store is explicit; the word roles are inferred from the later
/// index loops.
pub unsafe fn course_manager_set_defaults(this: usize) {
    let info = DInfo::at(this);
    CourseOrderBData::at(COURSE_ORDER_B).set_unk_4(1);
    write_u32(COURSE_ORDER_B, 0);
    info.set_unk_388(0);
    CourseOrderBData::at(COURSE_ORDER_B).set_unk_8(3);
    info.set_unk_38c(0);
    CourseOrderBData::at(COURSE_ORDER_B).set_unk_c(2);
    info.set_unk_390(0);
    info.set_unk_384(3);
}

/// Clears the enemy grid, the ibara tables and the per-entry fields
/// (likely `dInfo_c::CourseSelectInit`).
///
/// # Original
/// - Ghidra: `FUN_800bb170` at `0x800BB170` (364 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb170_FUN_800bb170.c`
/// - observed: 20 scalar fields are cleared first; the loop runs six times
///   with `base = this + i*0x80` and writes eight
///   `{0, 0xFFFFFFFF, 2, 0}` groups at `base+0xA0`, then the per-stage words,
///   bytes and `-1` slots.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Overwrites `+0x040..+0x3FC` of the manager.
///
/// # Safety
/// `this..this+0x3FD` must be writable.
///
/// # Confidence
/// high - the loop bounds and every offset are explicit. The original
/// unrolls two columns per step; this is the same writes one column at a time.
pub unsafe fn course_manager_clear_entries(this: usize) {
    let info = DInfo::at(this);
    info.set_unk_40(0);
    info.set_unk_44(0);
    info.set_unk_9c(0);
    info.set_unk_48(NONE);
    info.set_unk_374(0);
    info.set_unk_378(0);
    info.set_unk_37c(0);
    info.set_unk_4c(0);
    info.set_unk_370(0);
    info.set_unk_394(0);
    info.set_unk_380(0);
    info.set_unk_50(0xFF);
    info.set_unk_54(0xFF);
    info.set_unk_58(0xFF);
    info.set_unk_60(0);
    info.set_unk_64(0);
    info.set_unk_68(0);
    write_u8(info.unk_3a9_addr() as usize + 10, 0);
    // First byte of unk_70[10]; the whole word is set to -1 below.
    write_u8(info.unk_70_addr() as usize + 10 * 4, 0);
    info.set_unk_5c(0);
    for x in 0..ENTRY_COUNT {
        for y in 0..ENEMY_ROWS {
            let enemy = DInfoEnemyS::at(map_enemy_addr(info, x, y));
            enemy.set_unk_00(0);
            enemy.set_unk_04(NONE);
            enemy.set_unk_08(2);
            enemy.set_unk_0c(0);
        }
        let entry = x as usize;
        let starts_set = x == IBARA_START_ENTRY;
        write_u32(info.ibara_old_addr() as usize + entry * 4, if starts_set { 1 } else { 0 });
        write_u32(info.ibara_now_addr() as usize + entry * 4, if starts_set { 2 } else { 0 });
        write_u8(info.unk_395_addr() as usize + entry, 0x2A);
        write_u8(info.unk_3a9_addr() as usize + entry, 0);
        write_u32(info.unk_70_addr() as usize + entry * 4, NONE);
    }
}

/// Resets the course manager before a course change.
///
/// # Original
/// - Ghidra: `FUN_800bb400` at `0x800BB400` (352 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb400_FUN_800bb400.c`
/// - observed: sets the mode word to `2`, clears `0x80315B98`, stores `-1` in
///   `+0xAF4`, calls `FUN_800bb170`, resets the embedded stage slot, clears two
///   44-byte blocks (twice), clears `+0xAEC/+0xAF0`, calls `FUN_800bb560` and
///   clears `+0xB5B`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Resets the manager, its stage slot and its tile/object lists.
///
/// # Safety
/// `this..this+0xB5C` must be writable.
///
/// # Confidence
/// high - the two 0x2C-byte blocks are the only compressed part; their literal
/// byte ranges are 0xAFE..0xB29 and 0xB2A..0xB55 plus the two byte pairs.
pub unsafe fn course_manager_reset(this: usize) {
    let info = DInfo::at(this);
    write_u32(G_COURSE_MODE, INITIAL_COURSE_MODE);
    DInfoStartGameInfoS::at(COURSE_INFO_B90).set_unk_08(0);
    info.set_unk_af4(NONE);
    course_manager_clear_entries(this);
    stage_slot_reset(info.slot_addr() as usize);
    info.set_unk_af8(0);
    info.set_unk_afc(0);
    for i in 0..2usize {
        for byte in 0..44usize {
            write_u8(info.unk_afe_addr() as usize + i * 44 + byte, 0);
        }
        InfoUnkB56AddrArray::at(info.unk_b56_addr() as usize).set_unk_0(i as usize, 0);
        InfoUnkB56AddrArray::at(info.unk_b56_addr() as usize).set_unk_1(i as usize, 0);
    }
    info.set_unk_aec(0);
    info.set_unk_af0(0);
    course_manager_clear_tile_lists(this);
    info.set_unk_b5b(0);
}

/// Clears the two per-stage tile/object pointer tables.
///
/// # Original
/// - Ghidra: `FUN_800bb560` at `0x800BB560` (536 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb560_FUN_800bb560.c`
/// - observed: four 0xC0-byte groups clear 24 words at `+0x404+8*j` and 24 at
///   `+0x774+8*j`; four more words follow each table; finally ten
///   8-byte records at `+0x720` and ten at `+0xA90` get `{10, 0x2A, 0}`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Clears `+0x3EC..+0x3F8`, the strided words at `+0x404..+0xADC` and the
/// twenty 8-byte records.
///
/// # Safety
/// `this..this+0xAE0` must be writable.
///
/// # Confidence
/// high - the unrolled clears are reproduced by the same stride/limits; the
/// record meaning is unknown.
pub unsafe fn course_manager_clear_tile_lists(this: usize) {
    let info = DInfo::at(this);
    info.set_unk_3ec(0);
    info.set_unk_3f0(0);
    info.set_unk_3f4(0);
    info.set_unk_3f8(0);
    // The two tables have the same shape and are cleared side by side.
    let first = info.unk_404_addr() as usize;
    let second = info.unk_774_addr() as usize;
    for group in 0..4usize {
        for j in 0..24usize {
            write_u32(first + group * 0xC0 + j * 8, 0);
            write_u32(second + group * 0xC0 + j * 8, 0);
        }
    }
    for j in 0..4usize {
        InfoRow8::at(first + j * 8).set_unk_300(0);
        InfoRow8::at(second + j * 8).set_unk_300(0);
    }
    for i in 0..10usize {
        for table in [first, second] {
            let record = table + 0x31C + i * 8;
            let record_view = CourseTileRecord::at(record);
            record_view.set_unk_0(10);
            record_view.set_unk_1(0x2A);
            record_view.set_unk_4(0);
        }
    }
}

/// Records which course to start, loads its settings and asks for the stage
/// scene (`dInfo_c::startGame`).
///
/// # Original
/// - Ghidra: `FUN_800bb780` at `0x800BB780` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb780_FUN_800bb780.c`
/// - observed: copies `record[0]`, byte `+4..+7`, word `+8` and word `+0xC`
///   into `0x80315B90..0x80315B9F`; for mode `0x26` remaps the low id byte
///   through `0x800CE250`/`0x802F0D28`; then calls
///   `FUN_800bb8f0(this)` and `FUN_800e1e60(7, (byte6 & 0xF) << 8 | byte5, 0)`.
///
/// # Arguments
/// - `this`: course manager.
/// - `record`: 0x10-byte course descriptor.
///
/// # Side effects
/// Rewrites the shared course info bytes and reloads the course tables.
///
/// # Safety
/// `record..record+0x10` must be readable; `*(r13-0x5640)` must be a live
/// world-map object when the mode byte is `0x26`.
///
/// # Confidence
/// medium - the field copies are observed. The mode byte is byte 1 of the
/// `+0xC` word, and the mode-`0x26` branch writes only bytes `+2`/`+3`; this
/// was confirmed against the shipped `stw`/`lbz`/`stb` sequence because
/// Ghidra's overlapping `_DAT_` symbol prints the store as a shifted byte
/// assignment and a `CONCAT`. The meaning of bytes `+2`/`+3` is unknown.
pub unsafe fn course_manager_set_course(this: usize, record: usize) {
    if read_u32(G_COURSE_MODE) & COURSE_MODE_BIT_10 != 0 {
        let owner = read_u32(G_STAGE_SLOT_OWNER) as usize;
        DInfo::at(owner).set_unk_380(1);
    }
    let request = DInfoStartGameInfoS::at(record);
    let current = DInfoStartGameInfoS::at(COURSE_INFO_B90);
    current.set_unk_00(request.unk_00());
    current.set_stage_word(request.stage_word());
    let is_start_kinoko_course = current.course_no() == COURSE_NO_START_KINOKO;
    current.set_unk_04(request.unk_04());
    current.set_unk_05(request.unk_05());
    current.set_unk_06(request.unk_06());
    current.set_unk_07(request.unk_07());
    current.set_unk_08(request.unk_08());
    if is_start_kinoko_course {
        let save = platform::call2(GET_SAVE_GAME, read_u32(G_SAVE_MNG), CURRENT_SAVE_SLOT);
        let world_no = current.world_no();
        let kind = platform::call2(GET_START_KINOKO_KIND, save, world_no as u32);
        // `(kind & 0xFF) - 1` as a word index, with 32-bit wrap.
        let map_offset = (kind & 0xFF).wrapping_sub(1).wrapping_mul(4);
        let course_no =
            read_u32((COURSE_LAYER_MAP as u32).wrapping_add(map_offset) as usize) as u8;
        current.set_unk_0e(world_no);
        current.set_unk_0f(course_no);
    }
    course_manager_load_course(this);
    let scene_arg = ((current.unk_06() & 0xF) as u32) << 8 | current.unk_05() as u32;
    platform::call3(SCENE_REQUEST, STAGE_SCENE, scene_arg, 0);
}

/// Copies the manager fields into the shared course-state block and rebuilds
/// the id-indexed tables.
///
/// # Original
/// - Ghidra: `FUN_800bb8f0` at `0x800BB8F0` (632 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb8f0_FUN_800bb8f0.c`
/// - observed: copies `this+0xC..+0x380` into `0x80358D58..0x80358D88`, runs
///   the two-pair loop over `0x80354E50`/`0x80354E60` filling the four
///   id-indexed tables, calls `FUN_8008ee00(this+8)`, chooses `+0xAF4` from
///   the mode, and calls `FUN_80101fd0` three times with either `4` or
///   `slot+0x20+i*4`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Rewrites the global course state, the embedded stage slot, `+0x60..+0x6C`
/// and `+0xAF4`, then updates three stage actors.
///
/// # Safety
/// The manager, the global tables and the stage slot must be readable/writable.
///
/// # Confidence
/// medium - the table stores are explicit; the per-id meanings are inferred
/// from the field placement. Two bytes (`r13-0x5507`/`-0x54FF`) are copied
/// from their neighbours exactly as printed.
pub unsafe fn course_manager_load_course(this: usize) {
    let info = DInfo::at(this);
    let slot = info.slot_addr() as usize;
    let slot_fields = UirInfoSlot::at(slot);
    // Copy the slot's fields (slot + 4 .. slot + 0x34) into the course state.
    for i in 0..5usize {
        CourseStateData::at(COURSE_STATE).set_unk_0(i as usize, InfoRow4::at(slot + i * 4).unk_4());
    }
    for i in 0..5usize {
        CourseStateData::at(COURSE_STATE).set_unk_14(i as usize, UirInfoSlot::at(slot).unk_18(i as usize));
    }
    for i in 0..5usize {
        CourseStateData::at(COURSE_STATE).set_unk_1c(i as usize, InfoRow4::at(slot + i * 4).unk_20());
    }
    write_u8(COURSE_STATE + STATE_UNK_380, info.unk_380());

    // Per-player tables, two players per step. ORDER_B holds the player ids,
    // ORDER_A a word per position; the read order below is the original's.
    let by_id = |base: usize, id: u32| base + id as usize * 4;
    let mut order_b = COURSE_ORDER_B;
    let mut order_a = COURSE_ORDER_A;
    let mut rank = 0u32;
    for _ in 0..2 {
        let id_a = UirInfoOrderB::at(order_b).unk_0();
        let first = UirInfoOrderA::at(order_a).unk_0();
        write_u32(by_id(COURSE_STATE + STATE_ORDER_RANK, id_a), rank);
        let second = UirInfoOrderA::at(order_a).unk_4();
        write_u8(
            COURSE_STATE + STATE_ORDER_A_SET + id_a as usize,
            if first != 0 { 1 } else { 0 },
        );
        let word_70 = read_u32(by_id(COURSE_ID_70, id_a));
        write_u32(by_id(COURSE_STATE + STATE_ID_70, id_a), word_70);
        let word_90 = read_u32(by_id(COURSE_ID_90, id_a));
        write_u32(by_id(COURSE_STATE + STATE_ID_90, id_a), word_90);
        order_a += 8;
        let id_b = UirInfoOrderB::at(order_b).unk_4();
        order_b += 8;
        let word_a0 = read_u32(by_id(COURSE_ID_A0, id_a));
        let word_80 = read_u32(by_id(COURSE_ID_80, id_a));
        write_u32(by_id(COURSE_STATE + STATE_ID_80, id_a), word_80);
        write_u32(by_id(COURSE_STATE + STATE_ID_A0, id_a), word_a0);
        write_u32(by_id(COURSE_STATE + STATE_ORDER_RANK, id_b), rank + 1);
        rank += 2;
        let word_80 = read_u32(by_id(COURSE_ID_80, id_b));
        write_u8(
            COURSE_STATE + STATE_ORDER_A_SET + id_b as usize,
            if second != 0 { 1 } else { 0 },
        );
        let word_a0 = read_u32(by_id(COURSE_ID_A0, id_b));
        let word_70 = read_u32(by_id(COURSE_ID_70, id_b));
        write_u32(by_id(COURSE_STATE + STATE_ID_70, id_b), word_70);
        let word_90 = read_u32(by_id(COURSE_ID_90, id_b));
        write_u32(by_id(COURSE_STATE + STATE_ID_90, id_b), word_90);
        write_u32(by_id(COURSE_STATE + STATE_ID_80, id_b), word_80);
        write_u32(by_id(COURSE_STATE + STATE_ID_A0, id_b), word_a0);
    }
    write_u32(COURSE_STATE + STATE_VALUE_59C0, read_u32(G_COURSE_VALUE_59C0));

    let current = DInfoStartGameInfoS::at(COURSE_INFO_B90);
    if current.course_no() != COURSE_NO_KEEPS_UNK_60 {
        info.set_unk_60(0);
    }
    info.set_unk_64(0);
    info.set_unk_68(0);
    info.set_unk_6c(0);
    write_u32(G_COURSE_FLAG_5484, 0);
    stage_slot_refresh(slot);
    let course_no = current.course_no();
    if !COURSE_NO_SPECIAL.contains(&course_no) && course_no != COURSE_NO_0X28 {
        info.set_unk_af4(slot_fields.unk_4());
    } else {
        info.set_unk_af4(NONE);
    }
    if (info.unk_af4() as i32) < 0 {
        for i in 0..3u32 {
            platform::call2(STAGE_ACTOR_SETUP, i, 4);
        }
    } else {
        for i in 0..3usize {
            platform::call2(STAGE_ACTOR_SETUP, i as u32, InfoRow4::at(slot + i * 4).unk_20());
        }
    }
    write_u8(G_COURSE_FLAG_5507, read_u8(G_COURSE_FLAG_5508));
    write_u8(G_COURSE_FLAG_54FF, read_u8(G_COURSE_FLAG_5500));
}

/// Sets one cell of the world-map enemy grid (`dInfo_c::SetWorldMapEnemy`).
///
/// # Original
/// - Ghidra: `FUN_800bbb70` at `0x800BBB70` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbb70_FUN_800bbb70.c`
/// - observed: `base = this + x*0x40 + y*0x10`;
///   `base[0xA0..0xA8] = desc[0..2]`, `*(u8*)(base+0xAC) = desc[3]`.
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `descriptor`: 0x10-byte source record.
///
/// # Side effects
/// Writes one grid cell.
///
/// # Safety
/// `this + x*0x40 + y*0x10 + 0xAC` must be writable; no bounds check exists.
///
/// # Confidence
/// high - the address arithmetic and four loads/stores are explicit.
pub unsafe fn course_manager_set_tile_entry(this: usize, x: u32, y: u32, descriptor: usize) {
    let source = DInfoEnemyS::at(descriptor);
    let cell = DInfoEnemyS::at(map_enemy_addr(DInfo::at(this), x, y));
    cell.set_unk_00(source.unk_00());
    cell.set_unk_04(source.unk_04());
    cell.set_unk_08(source.unk_08());
    cell.set_unk_0c(source.unk_0c());
}

/// Returns the world number of the course being played (`dInfo_c::getWorldNo`).
///
/// # Original
/// - Ghidra: `FUN_800b2350` at `0x800B2350` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2350_FUN_800b2350.c`
/// - observed: `return DAT_80315b9c;` (the byte at `STAGE_SLOT_ID`).
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `STAGE_SLOT_ID` (`0x80315B9C`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80315B9C` must be readable.
///
/// # Confidence
/// high - the single byte load is literal; the byte is the existing
/// `STAGE_SLOT_ID` written by [`course_manager_set_course`].
pub unsafe fn info_get_world_no() -> u8 {
    DInfoStartGameInfoS::at(COURSE_INFO_B90).world_no()
}

/// Returns the course number being played (`dInfo_c::getCourseNo`).
///
/// # Original
/// - Ghidra: `FUN_800b2360` at `0x800B2360` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2360_FUN_800b2360.c`
/// - observed: `return DAT_80315b9d;` (the byte at `STAGE_SLOT_MODE`).
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `STAGE_SLOT_MODE` (`0x80315B9D`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80315B9D` must be readable.
///
/// # Confidence
/// high - the single byte load is literal; the byte is the existing
/// `STAGE_SLOT_MODE` written by [`course_manager_set_course`].
pub unsafe fn info_get_course_no() -> u8 {
    DInfoStartGameInfoS::at(COURSE_INFO_B90).course_no()
}

/// Returns the address of one world-map enemy cell (`dInfo_c::GetWorldMapEnemy`).
///
/// # Original
/// - Ghidra: `FUN_800bbbb0` at `0x800BBBB0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbbb0_FUN_800bbbb0.c`
/// - observed: `return this + x * 0x40 + y * 0x10 + 0xA0;` (the same base
///   arithmetic [`course_manager_set_tile_entry`] uses).
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
///
/// # Returns
/// `this + x * 0x40 + y * 0x10 + 0xA0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xAC` must be addressable by the caller.
///
/// # Confidence
/// high - the address arithmetic is explicit and matches
/// [`course_manager_set_tile_entry`].
pub unsafe fn info_get_world_map_enemy(this: usize, x: u32, y: u32) -> usize {
    map_enemy_addr(DInfo::at(this), x, y)
}

/// Sets the first two words of an enemy cell (`dInfo_c::SetMapEnemyInfo`).
///
/// # Original
/// - Ghidra: `FUN_800bbbd0` at `0x800BBBD0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbbd0_FUN_800bbbd0.c`
/// - observed: `base = this + x * 0x40 + y * 0x10`;
///   `base[0xA0] = word_a; base[0xA4] = word_b;`.
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `word_a`, `word_b`: words for `+0xA0` and `+0xA4`.
///
/// # Side effects
/// Writes `+0xA0` and `+0xA4` of the cell.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xA8` must be writable; no bounds check
/// exists.
///
/// # Confidence
/// high - the base arithmetic and two stores are explicit.
pub unsafe fn info_set_map_enemy_info(this: usize, x: u32, y: u32, word_a: u32, word_b: u32) {
    let cell = DInfoEnemyS::at(map_enemy_addr(DInfo::at(this), x, y));
    cell.set_unk_00(word_a);
    cell.set_unk_04(word_b);
}

/// Sets the third word of an enemy cell.
///
/// # Original
/// - Ghidra: `FUN_800bbbf0` at `0x800BBBF0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbbf0_FUN_800bbbf0.c`
/// - observed: `*(this + x * 0x40 + y * 0x10 + 0xA8) = value;`.
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `value`: word for `+0xA8`.
///
/// # Side effects
/// Writes `+0xA8` of the cell.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xAC` must be writable; no bounds check
/// exists.
///
/// # Confidence
/// high - the single store is explicit.
pub unsafe fn info_set_map_enemy_unk_08(this: usize, x: u32, y: u32, value: u32) {
    DInfoEnemyS::at(map_enemy_addr(DInfo::at(this), x, y)).set_unk_08(value);
}

/// Copies one enemy cell out (`dInfo_c::GetMapEnemyInfo`).
///
/// # Original
/// - Ghidra: `FUN_800bbc10` at `0x800BBC10` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc10_FUN_800bbc10.c`
/// - observed: `base = this + x * 0x40 + y * 0x10`; copies three words
///   from `base + 0xA0..0xA8` to `dst[0..2]` and the byte at
///   `base + 0xAC` to `dst + 0xC`.
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `dst`: address of 13 writable bytes.
///
/// # Side effects
/// Writes the three words and the byte at `dst`.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xAD` must be readable; `dst..dst + 13`
/// must be writable.
///
/// # Confidence
/// high - the base arithmetic and four copies are explicit.
pub unsafe fn info_get_map_enemy_info(this: usize, x: u32, y: u32, dst: usize) {
    let cell = DInfoEnemyS::at(map_enemy_addr(DInfo::at(this), x, y));
    let out = DInfoEnemyS::at(dst);
    out.set_unk_00(cell.unk_00());
    out.set_unk_04(cell.unk_04());
    out.set_unk_08(cell.unk_08());
    out.set_unk_0c(cell.unk_0c());
}

/// Sets an entry's current warp-pipe mode (`dInfo_c::SetIbaraNow`).
///
/// # Original
/// - Ghidra: `FUN_800bbc50` at `0x800BBC50` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc50_FUN_800bbc50.c`
/// - observed: `*(this + index * 4 + 800) = value;` (`800` is decimal,
///   i.e. `+0x320`).
///
/// # Arguments
/// - `this`: course manager.
/// - `index`: word index into the table.
/// - `value`: word to store.
///
/// # Side effects
/// Writes `this + index * 4 + 0x320`.
///
/// # Safety
/// `this + index * 4 + 0x324` must be writable; no bounds check exists.
///
/// # Confidence
/// high - the single store is explicit; the table role is inferred from
/// [`course_manager_clear_entries`], which clears the same `+0x320`
/// table as index `2` words.
pub unsafe fn info_set_ibara_now(this: usize, index: u32, value: u32) {
    InfoIbaraNowAddrArray::at(DInfo::at(this).ibara_now_addr() as usize).set_unk_0(index as usize, value);
}

/// Sets an entry's previous warp-pipe mode (`dInfo_c::SetIbaraOld`).
///
/// # Original
/// - Ghidra: `FUN_800bbc60` at `0x800BBC60` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc60_FUN_800bbc60.c`
/// - observed: `*(this + index * 4 + 0x348) = value;`.
///
/// # Arguments
/// - `this`: course manager.
/// - `index`: word index into the table.
/// - `value`: word to store.
///
/// # Side effects
/// Writes `this + index * 4 + 0x348`.
///
/// # Safety
/// `this + index * 4 + 0x34C` must be writable; no bounds check exists.
///
/// # Confidence
/// high - the single store is explicit; the table role is inferred as in
/// [`info_set_ibara_now`].
pub unsafe fn info_set_ibara_old(this: usize, index: u32, value: u32) {
    InfoIbaraOldAddrArray::at(DInfo::at(this).ibara_old_addr() as usize).set_unk_0(index as usize, value);
}

/// Returns an entry's current warp-pipe mode (`dInfo_c::GetIbaraNow`).
///
/// # Original
/// - Ghidra: `FUN_800bbc70` at `0x800BBC70` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc70_FUN_800bbc70.c`
/// - observed: `return *(this + index * 4 + 800);` (`800` is decimal,
///   i.e. `+0x320`; the matching store is [`info_set_ibara_now`]).
///
/// # Arguments
/// - `this`: course manager.
/// - `index`: word index into the table.
///
/// # Returns
/// The word at `this + index * 4 + 0x320`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + index * 4 + 0x324` must be readable.
///
/// # Confidence
/// high - the single load is explicit.
pub unsafe fn info_get_ibara_now(this: usize, index: u32) -> u32 {
    InfoIbaraNowAddrArray::at(DInfo::at(this).ibara_now_addr() as usize).unk_0(index as usize)
}

/// Empties one stock-item count of the current save slot
/// (likely `dInfo_c::clsStockItem`).
///
/// # Original
/// - `FUN_800bb3c0` at `0x800BB3C0` (64 bytes)
///
/// # Arguments
/// - `_slot`: the `this` pointer; not used.
/// - `item`: stock item index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `getSaveGame(-1)`, then `setStockItem(item, 0)` on it.
///
/// # Safety
/// The save manager must be live.
///
/// # Confidence
/// high for the behaviour; the name is inferred from a symbol map match.
pub unsafe fn info_clear_stock_item(_slot: u32, item: u32) {
    let save = platform::call2(GET_SAVE_GAME, read_u32(G_SAVE_MNG), CURRENT_SAVE_SLOT);
    platform::call3(SET_STOCK_ITEM, save, item, 0);
}
