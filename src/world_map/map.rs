//! `daWmMap_c`: 46 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::GlobDefaultVec;
use crate::game::layouts::GlobWmPopTiming;
use crate::game::layouts::RecGetFirstValidLink80775080Links;
use crate::game::layouts::RecSpawnWorldStartNodeActor80774750Record;
use crate::game::layouts::RecDaWmMapCreateEnemyActorsCellPtr;
use crate::game::layouts::RecDaWmMapCreateEnemyActorsFirstAsPtr;
use crate::game::layouts::RecDaWmMapCreateMapActorsName;
use crate::game::layouts::WmPlayerUnk29cUnk4;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::RecDaWmMapCreateMapActorsRecordPtr;
use crate::game::layouts::RecDaWmMapCreateMapActorsOwnerPtr;
use crate::game::layouts::Rec80774a60Record;
use crate::game::layouts::Rec80774880Record;
use crate::game::layouts::Rec80774880Committed;
use crate::game::layouts::{DBaseActor, DCsvData, DInfo, DPnt, DWmMapModel, DaWmMap, DaWmPlayer, Rec80773bb0Player, WmMapModelAnim, WmNameList, WmPlayerUnk29c, WmPointLink, WmSpawnedActor, WmViewClipOwner};
use super::engine::*;

/// Data table at `0x807C_F3C0`, indexed by `spawn_actor_for_node_user_data_80774880`.
const TBL_807CF3C0: usize = 0x807C_F3C0;

/// Data table at `0x807C_F418`, indexed by `spawn_actor_by_name_prefix_80774a60`.
const TBL_807CF418: usize = 0x807C_F418;

/// `"Rstone"`
const STR_RSTONE: usize = 0x8081_7248;
/// Share of the current value and of the target in each blend step of
/// `advance_pop_in_blend_80775d00` (`.rodata` floats 0.9 and 0.1).
const BLEND_KEEP: usize = 0x807C_F464;
const BLEND_TAKE: usize = 0x807C_F460;


/// Bytes per element of `models`, `csv` and `connect` (`__construct_array` calls
/// in the constructor).
const MODEL_SIZE: usize = 0xBF8;
const CSV_SIZE: usize = 0x16518;
const CONNECT_SIZE: usize = 0x3F08;
/// Route and animation names are ten bytes each.
const NAME_SIZE: usize = 10;

/// Offsets in an `nw4r` model resource node (file data, not an object).
const NODE_NAME: usize = 0x8;
const NODE_ID: usize = 0xC;
const NODE_FLAGS: usize = 0x14;
const NODE_USER_DATA: usize = 0x5C;
/// Node flag cleared once the node's actor has been spawned.
const NODE_FLAG_PENDING: u32 = 0x100;

/// The `dInfo_c` instance pointer.
const G_DINFO: usize = 0x8042_9F7C;
/// The `dSaveMng_c` instance pointer.
const G_SAVE_MNG: usize = 0x8042_A040;
/// The `daWmPlayer_c` instance pointer.
const G_WM_PLAYER: usize = 0x8042_A1A0;
/// The `this` of `dWmSeManager_c::playSound`.
const G_WM_SE_MNG: usize = 0x8042_A27C;
/// Owner of the view-clip object.
const G_WM_A284: usize = 0x8042_A284;
/// Current world, zero-based (7 goes with the node name "W8C0").
const G_CURRENT_WORLD: usize = 0x8042_A24D;
/// Byte compared against the manager's `cur_index`.
const G_CURRENT_MAP: usize = 0x8042_A24E;
/// Word OR'd into spawn parameters and compared with course numbers.
const G_UNK_8042CF84: usize = 0x8042_CF84;
/// Fallback position vector in `main.dol` BSS.
const DEFAULT_VEC: usize = 0x8037_7DC8;
/// Per-world, per-slot clip sphere radii (`main.dol` data).
const WM_CLIP_RADII: usize = 0x8031_CA18;

/// Address of the `index`th ten-byte name of list A.
unsafe fn name_addr(map: DaWmMap, index: usize) -> usize {
    map.list_a_names_addr() as usize + index * NAME_SIZE
}

/// Address of the name that list A's cursor points at.
unsafe fn cursor_name(map: DaWmMap) -> usize {
    name_addr(map, map.list_a_cursor() as usize)
}

/// Address of the current map's `dWmMapModel_c`.
unsafe fn cur_model(map: DaWmMap) -> usize {
    map.models_addr() as usize + map.cur_index() as usize * MODEL_SIZE
}

/// Address of the `index`th `dCsvData_c`.
unsafe fn csv_addr(map: DaWmMap, index: usize) -> usize {
    map.csv_addr() as usize + index * CSV_SIZE
}

/// Address of the current map's `dCsvData_c`.
unsafe fn cur_csv(map: DaWmMap) -> usize {
    csv_addr(map, map.cur_index() as usize)
}

/// Address of the current map's `dWmConnect_c`.
unsafe fn cur_connect(map: DaWmMap) -> usize {
    map.connect_addr() as usize + map.cur_index() as usize * CONNECT_SIZE
}

/// Constructs the map manager: demo-actor base, heap allocator and the four-element model, CSV and connect arrays.
///
/// # Original
/// - Ghidra: `FUN_80771540` at `0x80771540` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771540_FUN_80771540.c`
///
/// # Arguments
/// * `this` - storage for the whole object.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, installs vtable `0x808172A8` at
/// `+0x60`, initialises the wrapper at `+0x184`, and builds three inline
/// arrays with `0x802DC9A0`:
/// `+0x1A0` (element ctor `0x807715F0`, dtor `0x800EE2B0`, stride `0xBF8`,
/// 4 entries), `+0x3394` (ctor `0x807717E0`, dtor `0x800F3500`, stride
/// `0x16518`, 4 entries) and `+0x5C7F4` (ctor `0x80771800`, dtor `0x807718B0`,
/// stride `0x3F08`, 4 entries).
///
/// # Safety
/// `this` must point to `0x6C510` writable bytes and the NW4R/allocator
/// helpers must be initialised.
///
/// # Confidence
/// high - the vtable, four pool arguments and every call are literal.
pub unsafe fn da_wm_map_ctor(this: usize) -> usize {
    let map = DaWmMap::at(this);
    // observed: the base constructor takes `this` as its hidden argument.
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmMap::OFFSET_VPTR, crate::platform::rel(0x8081_72A8));
    abi_call1!(D_HEAP_ALLOCATOR_CT, map.heap_allocator_addr());
    // unknown: 0x802DC9A0 builds a fixed-stride inline array from
    // (pool, constructor, destructor, stride, count).
    abi_call5!(
        CONSTRUCT_ARRAY,
        map.models_addr(),
        crate::platform::rel(0x8077_15F0u32),
        0x800E_E2B0,
        MODEL_SIZE,
        4
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        map.csv_addr(),
        crate::platform::rel(0x8077_17E0u32),
        0x800F_3500,
        CSV_SIZE,
        4
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        map.connect_addr(),
        crate::platform::rel(0x8077_1800u32),
        crate::platform::rel(0x8077_18B0u32),
        CONNECT_SIZE,
        4
    );
    this
}

/// Returns a node index on the map's span for the other enemy slot, random or half a span on from the saved one.
///
/// # Original
/// - Ghidra: `FUN_80772ad0` at `0x80772ad0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772ad0_FUN_80772ad0.c`
///
/// # Arguments
/// * `owner` - the map manager.
/// * `slot` - dial index; the other dial is `1 - slot`.
///
/// # Returns
/// The scanned entry, adjusted by half a span and reduced modulo the span.
///
/// # Side effects
/// Queries `0x80100720` for the span and `0x800CE450` for the direction, reads
/// the other dial's entry through `0x800BBC10`, and closes the scan with
/// `0x802DCDB8`'s sibling pair on the caller side.
///
/// # Safety
/// `owner` must be the live manager and the window at `0x8042A040` must be
/// initialised.
///
/// # Confidence
/// medium - the arithmetic, casts and masks are literal; the roles of
/// `0x800CE450` and of the window word are `// inferred:` from the two
/// half-span branches.
pub unsafe fn pick_other_slot_node_index_80772ad0(owner: usize, slot: usize) -> i32 {
    let menu = platform::read_u32(G_DINFO) as usize;
    let window = abi_call2!(D_SAVE_MNG_GET_SAVE_GAME, platform::read_u32(G_SAVE_MNG), 0xFFFF_FFFF);
    let other = 1 - slot as i32;
    let span = abi_call2!(DA_WM_MAP_GET_NODE_COUNT, owner, slot);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);

    // 0x80772B34: only the low byte of the result (a `bool`) is tested.
    if abi_call3!(D_MJ2D_GAME_GET_CS_ENEMY_REVIVAL_CNT, window, 2, other) & 0xFF == 0 {
        abi_call4!(D_INFO_GET_MAP_ENEMY_INFO, menu, 2, other, record.as_mut_ptr() as u32);
        let shifted = record[1] as i32 + span as i32 / 2;
        // `divw` by zero gives -1 for a negative dividend, 0 otherwise (no trap).
        let quotient = shifted
            .checked_div(span as i32)
            .unwrap_or(if shifted < 0 { -1 } else { 0 });
        shifted.wrapping_sub(quotient.wrapping_mul(span as i32))
    } else {
        abi_call4!(D_INFO_GET_MAP_ENEMY_INFO, menu, 2, other, record.as_mut_ptr() as u32);
        // 0x80772b88..0x80772b90: add the sign bit, then `srawi` by 1, which
        // is the signed divide by 2 that truncates toward zero.
        let half = abi_call1!(D_GAME_COM_RND_INT, (span as i32 / 2) as u32) as i32;
        let sum = record[1] as i32 + half;
        // observed: this branch divides the sum unsigned while the first
        // branch divides signed, exactly as the export shows.
        // `divwu` by zero gives 0 (no trap).
        sum.wrapping_sub(((sum as u32).checked_div(span).unwrap_or(0).wrapping_mul(span)) as i32)
    }
}

/// Empties one route-name list (sixteen ten-byte names, the count and the cursor).
///
/// # Original
/// - Ghidra: `FUN_80772d90` at `0x80772d90` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772d90_FUN_80772d90.c`
///
/// # Arguments
/// * `list` - one `0xA8`-byte list: sixteen ten-byte names, then the counts
///   at `+0xA0` and `+0xA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `0xA0` bytes and both counters.
///
/// # Safety
/// `list` must point to a writable `0xA8`-byte region.
///
/// # Confidence
/// high - the loop bounds and the two counters are literal.
pub unsafe fn clear_route_name_list_80772d90(list: usize) {
    let view = WmNameList::at(list);
    let mut record = 0usize;
    while record < 4 {
        let mut offset = 0usize;
        while offset < 0x28 {
            platform::write_u8(view.names_addr() as usize + record * 0x28 + offset, 0);
            offset += 1;
        }
        record += 1;
    }
    view.set_count(0);
    view.set_cursor(0);
}

/// Appends one ten-byte name to a route-name list.
///
/// # Original
/// - Ghidra: `FUN_80772e60` at `0x80772e60` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772e60_FUN_80772e60.c`
///
/// # Arguments
/// * `list` - one `0xA8`-byte list; entry count at `+0xA0`.
/// * `record` - the ten-byte entry to copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies ten bytes with `0x802E19F8` to `list + count * 10` and increments the
/// count. The export does not bounds-check the sixteen-entry capacity.
///
/// # Safety
/// `list` must have room for one more entry; `0x802E19F8` must be the
/// `memcpy`-style helper it is used as.
///
/// # Confidence
/// high - the stride, the length and the counter update are literal.
pub unsafe fn append_route_name_80772e60(list: usize, record: u32) {
    let view = WmNameList::at(list);
    let count = view.count();
    abi_call3!(
        STRNCPY,
        view.names_addr() as usize + count as usize * NAME_SIZE,
        record,
        10
    );
    view.set_count(count + 1);
}

/// Rebuilds the three route-name lists from the current map's open routes.
///
/// # Original
/// - Ghidra: `FUN_80772eb0` at `0x80772eb0` (548 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772eb0_FUN_80772eb0.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `addi r3,r3,0x3180` and `mr r29,r3` both use the incoming `r3`.
///
/// # Arguments
/// * `owner` - the dial-list owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the three lists at `+0x3180`, `+0x3228` and `+0x32D0`, then walks the
/// clip table at `owner + index * 0x16518 + 0x3394` three times (`0x800F5770` /
/// `0x800F5730`, `0x800F5970` / `0x800F59A0`) and appends each surviving id to
/// the matching list, gated by the model table
/// `owner + index * 0xBF8 + 0x1A0` and `0x800F0CC0`/`0x800F0C10`.
///
/// # Safety
/// The owner, its clip table and the menu object at `0x80429F7C` must be live.
///
/// # Confidence
/// medium - the three passes, the strides and the list targets are literal; the
/// roles of `0x800F9370`, `0x801002D0` and the menu mode word are `// inferred:`
/// from the table shapes shared with wave 56.
pub unsafe fn rebuild_route_name_lists_80772eb0(owner: usize) {
    let map = DaWmMap::at(owner);
    let info = DInfo::at(platform::read_u32(G_DINFO) as usize);

    clear_route_name_list_80772d90(map.list_a_names_addr() as usize);
    clear_route_name_list_80772d90(map.list_b_names_addr() as usize);
    clear_route_name_list_80772d90(map.list_c_names_addr() as usize);

    // observed: mode 3 selects table 0, every other mode selects table 1.
    let mut which = 1u32;
    if info.unk_60() as i32 == 3 {
        which = 0;
    }

    let mut window = crate::platform::GuestLocal::new( [0u32; 14]);
    abi_call3!(
        D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO,
        info.unk_50() & 0xFF,
        info.unk_54() & 0xFF,
        window.as_mut_ptr() as u32
    );
    let set = abi_call3!(
        0x8010_02D0,
        owner,
        window.as_ptr() as u32,
        map.cur_index()
    );

    let block = cur_csv(map);
    let count = abi_call3!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, block, which, set);
    let mut i = 0i32;
    while i < count as i32 {
        let id = abi_call4!(D_CSV_DATA_GET_OPEN_ROUTE_NAME, block, which, set, i);
        crate::platform::in_frame(crate::platform::rel(0x8077_2E60u32), || append_route_name_80772e60(map.list_a_names_addr() as usize, id));
        i += 1;
    }

    let block = cur_csv(map);
    let count = abi_call3!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, block, which, set);
    let mut i = 0i32;
    while i < count as i32 {
        let id = abi_call4!(D_CSV_DATA_GET_OPEN_ROUTE_NAME, block, which, set, i);
        let models = cur_model(map);
        if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_CHR_ANIM, models, id) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_2E60u32), || append_route_name_80772e60(map.list_c_names_addr() as usize, id));
        }
        i += 1;
    }

    let block = cur_csv(map);
    let count = abi_call3!(0x800F_5970, block, which, set);
    let mut i = 0i32;
    while i < count as i32 {
        let id = abi_call4!(0x800F_59A0, block, which, set, i);
        let models = cur_model(map);
        if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_COLOR_ANIM, models, id) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_2E60u32), || append_route_name_80772e60(map.list_b_names_addr() as usize, id));
        }
        i += 1;
    }
}

/// Returns 1 when any of the three route-name lists has an entry.
///
/// # Original
/// - Ghidra: `FUN_807730e0` at `0x807730e0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807730e0_FUN_807730e0.c`
///
/// # Arguments
/// * `owner` - the map manager.
///
/// # Returns
/// `0` when all three list counts are zero, otherwise `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `owner` must be the live manager.
///
/// # Confidence
/// high - the three counts and the zero test are literal. The export prints the
/// middle count `+0x32C8` in decimal as `13000`.
pub unsafe fn check_route_lists_nonempty_807730e0(owner: usize) -> u32 {
    let map = DaWmMap::at(owner);
    if map.list_a_count() == 0
        && map.list_c_count() == 0
        && map.list_b_count() == 0
    {
        return 0;
    }
    1
}

/// Sets the character-animation rate to zero for every name in list C.
///
/// # Original
/// - Ghidra: `FUN_80773120` at `0x80773120` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773120_FUN_80773120.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` and `addi r29,r3,0x32D0` use the incoming `r3`.
///
/// # Arguments
/// * `owner` - the dial-list owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F0630` once per entry of the list at `+0x32D0`, passing the
/// constants `0x807CF390`/`0x807CF3B0`, the model table
/// `owner + index * 0xBF8 + 0x1A0` and the ten-byte entry pointer.
///
/// # Safety
/// The owner and its model table must be live.
///
/// # Confidence
/// medium - the loop bound, the stride and both constants are literal; the role
/// of `0x800F0630` is `// unknown:`.
pub unsafe fn zero_list_c_anim_rates_80773120(owner: usize) {
    let map = DaWmMap::at(owner);
    let mut record = map.list_c_names_addr() as usize;
    let count = map.list_c_count();
    let mut i = 0i32;
    while i < count {
        let models = cur_model(map);
        call_f32x2_u32x2(
            D_WM_MAP_MODEL_SET_RATE_CHR_ANM,
            platform::read_f32(crate::platform::rel(0x807C_F390)),
            platform::read_f32(crate::platform::rel(0x807C_F3B0)),
            models as u32,
            record as u32,
        );
        record += 10;
        i += 1;
    }
}

/// Returns 1 when the current map model reports its character animation as not stopped.
///
/// # Original
/// - Ghidra: `FUN_807731a0` at `0x807731a0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807731a0_FUN_807731a0.c`
///
/// # Arguments
/// * `owner` - the map manager.
///
/// # Returns
/// `1` when `0x800F0730` returns zero, else `0` (the export folds this through
/// `countLeadingZeros >> 5`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `owner` must be the live manager and its model table readable.
///
/// # Confidence
/// high - the table address, the single call and the `>> 5` fold are literal.
pub unsafe fn is_map_model_chr_anm_not_stopped_807731a0(owner: usize) -> u32 {
    let map = DaWmMap::at(owner);
    let models = cur_model(map);
    abi_call1!(D_WM_MAP_MODEL_IS_STOP_CHR_ANM, models).leading_zeros() >> 5
}

/// Saves the sequence state as the previous one and resets it to 0.
///
/// # Original
/// - Ghidra: `FUN_807731e0` at `0x807731e0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807731e0_FUN_807731e0.c`
///
/// # Arguments
/// * `owner` - the map manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `owner+0x6C448 = owner+0x6C444`, then `owner+0x6C444 = 0`.
///
/// # Safety
/// `owner` must be the live manager.
///
/// # Confidence
/// high - a literal copy and clear.
pub unsafe fn save_and_clear_unk_6c444_807731e0(owner: usize) {
    let map = DaWmMap::at(owner);
    map.set_unk_6c448(map.unk_6c444());
    map.set_unk_6c444(0);
}

// ---------------------------------------------------------------------------
// Wave 129: planner-bucket bodies (0x80770000, `d_basesNP`)
//
// The `0x8077` block is the map manager's route layer: the four
// `0x800Fxxxx` state queries, their three-word position results, the
// `W`/`S`/`<digit>` message composer and the player-state selector.
// ---------------------------------------------------------------------------

/// Returns which animations the current map model has for a name: 1 for a mask animation, else flags 2 (character), 4 (colour), 8 (texture SRT).
///
/// # Original
/// - Ghidra: `FUN_80773AD0` at `0x80773AD0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773ad0_FUN_80773ad0.c`
///
/// # Arguments
/// * `this` - map manager: slot table at `+0x338C`, per-slot block at `+0x1A0`.
/// * `id` - the id to query.
///
/// # Returns
/// `1` when the slot is already bound to something, otherwise a mask of
/// `2`/`4`/`8` for the three failing queries.
///
/// # Side effects
/// None beyond the four queries.
///
/// # Safety
/// `this` must be a live map manager and the queries must accept the id.
///
/// # Confidence
/// high - the four calls, the `0xBF8` slot stride and the mask are literal.
pub unsafe fn query_name_animation_flags_80773ad0(this: usize, id: u32) -> u32 {
    let map = DaWmMap::at(this);
    let slot = cur_model(map);
    // 0x80773B04: r4 still holds `id` for this call too.
    if abi_call2!(D_WM_MAP_MODEL_CHECK_EXIST_MASK_ANIM, slot, id) != 0 {
        return 1;
    }
    let mut flags = 0u32;
    if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_CHR_ANIM, slot, id) != 0 {
        flags = 2;
    }
    if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_COLOR_ANIM, slot, id) != 0 {
        flags |= 4;
    }
    if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_TEX_SRT_ANIM, slot, id) != 0 {
        flags |= 8;
    }
    flags
}

/// Writes the end position of the route under list A's cursor.
///
/// # Original
/// - Ghidra: `FUN_80773CA0` at `0x80773CA0` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773ca0_FUN_80773ca0.c`
///
/// # Arguments
/// * `out` - three writable words.
/// * `this` - map manager: index at `+0x3224`, per-index record at `+0x3180`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`, from `0x80100270` when the slot is a listener, from
/// `0x80775540` when only a sub-query matches, and from the main.dol defaults
/// `0x80377DC8`/`0x80377DCC`/`0x80377DD0` otherwise.
///
/// # Safety
/// `out` must be a writable three-word block and `this` a live map manager.
///
/// # Confidence
/// high - both query chains and the three stores are literal.
pub unsafe fn write_route_end_position_80773ca0(out: usize, this: usize) {
    let map = DaWmMap::at(this);
    let flags = abi_call1!(crate::platform::rel(0x8077_3A40), this);
    if flags & 1 != 0 {
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            D_WM_LIB_GET_END_POINT_NAME_FROM_ROUTE_NAME,
            cursor_name(map),
            record.as_mut_ptr() as u32
        );
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(
            DA_WM_MAP_GET_POS,
            position.as_mut_ptr() as u32,
            this,
            record.as_ptr() as u32
        );
        platform::write_u32(out, position[0]);
        platform::write_u32(out + 4, position[1]);
        platform::write_u32(out + 8, position[2]);
    } else if flags & 2 == 0 && flags & 4 == 0 && flags & 8 == 0 {
        platform::write_u32(out + 4, GlobDefaultVec::at(DEFAULT_VEC).unk_4());
        platform::write_u32(out, platform::read_u32(DEFAULT_VEC));
        platform::write_u32(out + 8, GlobDefaultVec::at(DEFAULT_VEC).unk_8());
    } else {
        abi_call2!(crate::platform::rel(0x8077_5540), out, this);
    }
}

/// Writes the start position of the route under list A's cursor, falling back to the player's position.
///
/// # Original
/// - Ghidra: `FUN_80773BB0` at `0x80773BB0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773bb0_FUN_80773bb0.c`
///
/// # Arguments
/// * `out` - three writable words.
/// * `this` - map manager: index at `+0x3224`, per-index record at `+0x3180`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`: the listener position through `0x800F9270`/`0x80100270`,
/// the master volume block at `[0x8042A1A0]+0xAC..0xB4`, or the main.dol
/// defaults.
///
/// # Safety
/// `out` must be writable and `this` a live map manager.
///
/// # Confidence
/// high - the only difference from [`write_route_end_position_80773ca0`] is the query callee
/// (`0x800F9270`) and the `[0x8042A1A0]` fallback, both literal.
pub unsafe fn write_route_start_position_80773bb0(out: usize, this: usize) {
    let map = DaWmMap::at(this);
    let flags = abi_call1!(crate::platform::rel(0x8077_3A40), this);
    if flags & 1 != 0 {
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            D_WM_LIB_GET_START_POINT_NAME_FROM_ROUTE_NAME,
            cursor_name(map),
            record.as_mut_ptr() as u32
        );
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(
            DA_WM_MAP_GET_POS,
            position.as_mut_ptr() as u32,
            this,
            record.as_ptr() as u32
        );
        platform::write_u32(out, position[0]);
        platform::write_u32(out + 4, position[1]);
        platform::write_u32(out + 8, position[2]);
    } else if flags & 2 == 0 && flags & 4 == 0 && flags & 8 == 0 {
        platform::write_u32(out + 4, GlobDefaultVec::at(DEFAULT_VEC).unk_4());
        platform::write_u32(out, platform::read_u32(DEFAULT_VEC));
        platform::write_u32(out + 8, GlobDefaultVec::at(DEFAULT_VEC).unk_8());
    } else {
        let player = DBaseActor::at(platform::read_u32(G_WM_PLAYER) as usize).pos().addr as usize;
        platform::write_u32(out, platform::read_u32(player));
        platform::write_u32(out + 4, Rec80773bb0Player::at(player).unk_4());
        platform::write_u32(out + 8, Rec80773bb0Player::at(player).unk_8());
    }
}

// ---------------------------------------------------------------------------
// Course object spawner helpers (0x80773A40..0x807760B0)
// ---------------------------------------------------------------------------

/// Returns the animation flags of the name under list A's cursor.
///
/// The body is a tail call: the second argument is the zone record selected by
/// the current zone index at `+0x3224`, ten bytes per zone.
///
/// # Original
/// - Ghidra: `FUN_80773a40` at `0x80773A40` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773a40_FUN_80773a40.c`
///
/// # Arguments
/// - `this`: course object; zone index `+0x3224`, zone table `+0x3180`.
///
/// # Returns
/// The value returned by `0x80773AD0`.
///
/// # Side effects
/// None beyond whatever `0x80773AD0` does with the zone record.
///
/// # Safety
/// `this` must be a live course object and `this[0x3224]` a valid zone index.
///
/// # Confidence
/// medium - the arithmetic is literal; `0x80773AD0` is an untranslated
/// same-module neighbour named by address only.
pub unsafe fn forward_to_80773ad0_with_list_a_cursor_name_80773a40(this: usize) -> u32 {
    let map = DaWmMap::at(this);
    let zone = map.list_a_cursor() * 10;
    abi_call2!(crate::platform::rel(0x8077_3AD0), this, map.list_a_names_addr() as usize + zone as usize)
}

/// Returns the point index at the end of the cursor's route, or -1 when it has no mask animation.
///
/// Calls [`forward_to_80773ad0_with_list_a_cursor_name_80773a40`]; when its low bit is set, the zone record is unpacked
/// into a stack object through `0x800F92C0` and passed to `0x801002C0`.
///
/// # Original
/// - Ghidra: `FUN_80773a60` at `0x80773A60` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773a60_FUN_80773a60.c`
///
/// # Arguments
/// - `this`: course object.
///
/// # Returns
/// `0xFFFFFFFF` when the step did not advance, otherwise the value from
/// `0x801002C0`.
///
/// # Side effects
/// Fills an eight-byte stack object and calls `0x801002C0`.
///
/// # Safety
/// `this` must be a live course object.
///
/// # Confidence
/// medium - the guard, both calls and the return value are literal; the two
/// callees and the stack object's layout are named by address only.
pub unsafe fn get_route_end_point_index_80773a60(this: usize) -> u32 {
    let map = DaWmMap::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    let step = forward_to_80773ad0_with_list_a_cursor_name_80773a40(this);
    if step & 1 == 0 {
        return 0xFFFF_FFFF;
    }
    let zone = map.list_a_cursor() * 10;
    abi_call2!(
        D_WM_LIB_GET_END_POINT_NAME_FROM_ROUTE_NAME,
        map.list_a_names_addr() as usize + zone as usize,
        record.as_mut_ptr() as u32
    );
    abi_call2!(DA_WM_MAP_GET_INDEX, this, record.as_mut_ptr() as u32)
}

/// Returns 1 when the route's start point has point type 2.
///
/// # Original
/// - Ghidra: `FUN_80774090` at `0x80774090` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774090_FUN_80774090.c`
///
/// # Arguments
/// - `this`: unused; the incoming `r3` is never read.
/// - `record`: source record, unpacked by `0x800F9270` into an eight-byte
///   stack value.
///
/// # Returns
/// `1` when the kind read by `0x800F9970` equals `2`, otherwise `0`.
///
/// # Side effects
/// None beyond the two pure helpers.
///
/// # Safety
/// `record` must be a valid source pointer for `0x800F9270`.
///
/// # Confidence
/// high - the `cntlzw(x - 2) >> 5` idiom is exactly how the compiler emits
/// `x == 2`, and both calls are literal.
pub unsafe fn check_route_start_point_type_80774090(_this: usize, record: usize) -> u32 {
    let mut unpacked = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(D_WM_LIB_GET_START_POINT_NAME_FROM_ROUTE_NAME, record, unpacked.as_mut_ptr() as u32);
    let kind = abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, unpacked.as_mut_ptr() as u32) as i32;
    ((kind - 2) as u32).leading_zeros() >> 5
}

/// Spawns profile 0x279 at the current world's `W<n>S` node and records the node id on the new actor.
///
/// The four-byte name is `{'W', this[0x3388] + '1', 'S', 0}`. The routine looks
/// the name up twice (`0x80100530` for the record, `0x801005C0` for the zone
/// flag), fills a stack position through `0x801006C0`, then spawns profile
/// `0x279` with `(flag != 0) << 8 | strlen(record + record[2]) << 16 | *0x8042CF84`.
/// The spawned object's `+0x184` receives the record's `+0x0C` word and the
/// record's bit 8 is cleared.
///
/// # Original
/// - Ghidra: `FUN_80774750` at `0x80774750` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774750_FUN_80774750.c`
///
/// # Arguments
/// - `this`: course object; area mode `+0x3388`, zone index `+0x338C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one actor through `0x800F29F0`, writes its `+0x184`, and clears
/// `0x100` in the record's `+0x14` flags.
///
/// # Safety
/// `this` must be a live course object; `0x80100530` must return a valid
/// record because `+8` is read unconditionally at `0x807747E4`.
///
/// # Confidence
/// medium - every name byte, mask, shift and call argument is literal; the
/// callees are main.dol addresses named by address only, and the `+8` read has
/// no null guard in the shipped words.
pub unsafe fn spawn_world_start_node_actor_80774750(this: usize) {
    let map = DaWmMap::at(this);
    let mut name = crate::platform::GuestLocal::new( [0u8; 4]);
    // `addi r5,r1,0xC` (filled by 0x801006C0): 0x800F29F0 keeps this slot's
    // address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(0xC, [0u32; 5]);
    name[0] = b'W';
    name[1] = map.world_index() as u8 + b'1';
    name[2] = b'S';
    let record = abi_call3!(0x8010_0530, this, name.as_ptr() as u32, 0) as usize;
    let zone = abi_call4!(
        0x8010_05C0,
        this,
        name.as_ptr() as u32,
        (map.cur_index() as u32),
        0
    );
    let flag = if zone != 0 { 0x100u32 } else { 0 };
    let name_id = if record != 0 {
        RecSpawnWorldStartNodeActor80774750Record::at(record).unk_c()
    } else {
        0
    };
    abi_call3!(DA_WM_MAP_GET_NODE_POS_BY_INDEX, this, name_id, position.as_mut_ptr() as u32);
    // observed: this read has no null guard; the record is assumed valid.
    let offset = RecSpawnWorldStartNodeActor80774750Record::at(record).unk_8();
    let string = if offset != 0 {
        record + offset as usize
    } else {
        0
    };
    let length = abi_call1!(ATOI, string + 3) & 0xFFFF;
    let spawn = abi_call4!(
        0x800F_29F0,
        0x279,
        flag | (length << 16) | platform::read_u32(G_UNK_8042CF84),
        position.as_mut_ptr() as u32,
        0
    ) as usize;
    let owner = if record != 0 {
        RecSpawnWorldStartNodeActor80774750Record::at(record).unk_c()
    } else {
        0
    };
    WmSpawnedActor::at(spawn).set_unk_184(owner);
    if record != 0 {
        RecSpawnWorldStartNodeActor80774750Record::at(record).set_unk_14(RecSpawnWorldStartNodeActor80774750Record::at(record).unk_14() & !NODE_FLAG_PENDING);
    }
}

/// Updates the current world's three enemy slots and spawns their actors.
///
/// The body maps the area index `+0x3388` to one of the five scene messages
/// `0x28F..0x293`, then walks slots 0..3: it copies the global course-manager
/// cell, truncates its entry count when `0x800F7400` reports a pending course,
/// chooses a respawn identifier (by RNG for an empty slot, or by
/// `0x80772AD0`/`0x8078D0E0` for a full `0x292` slot), writes the area's mode
/// word `+0x338C` into the cell and publishes the message. It ends with
/// message `0x271` when the manager reports a pending course and the mode word
/// is zero.
///
/// # Original
/// - Ghidra: `FUN_807727d0` at `0x807727D0` (764 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807727d0_FUN_807727d0.c`
///
/// # Arguments
/// * `this` - the map manager; area index `+0x3388`, area mode
///   `+0x338C`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the global course-manager cells through `0x800BBC10`/`0x800BBBD0`/
/// `0x800BBBF0`/`0x800FC190`, resets the sprite-image record with
/// `0x800E0380` and posts up to four `0x800F2A00` messages.
///
/// # Safety
/// `0x80429F7C` must hold the course manager, `0x8042A040` the sprite owner and
/// `0x8042A1A0` the object whose `+0x22C` word is the pending course; `this`
/// must be the live map manager.
///
/// # Confidence
/// high - the five message ids, the `<< 4 | slot` identifier, both RNG bounds,
/// the `count == 4`/`cell[12] == 0` gate and every call argument are literal;
/// the `divw` at `0x80772944` (outside the wave-147 decoder table) was decoded
/// by hand as `divw r0,r3,r22`.
pub unsafe fn da_wm_map_create_enemy_actors(this: usize) {
    let map = DaWmMap::at(this);
    let body = DBaseActor::at(this);
    let manager = platform::read_u32(G_DINFO) as usize;
    let area = map.world_index() as i32;

    let mut message = 0u32;
    let mut selected = false;
    match area {
        0 => {
            message = 0x28F;
            selected = true;
        }
        3 => {
            message = 0x290;
            selected = true;
        }
        4 => {
            message = 0x291;
            selected = true;
        }
        2 => {
            message = 0x292;
            selected = true;
        }
        6 => {
            message = 0x293;
            selected = true;
        }
        _ => {}
    }

    abi_call2!(
        D_SAVE_MNG_GET_SAVE_GAME,
        platform::read_u32(G_SAVE_MNG),
        0xFFFF_FFFFu32
    );

    let mut publish = 0i32;
    let mut slot = 0usize;
    while slot < 3 {
        let has = abi_call2!(DA_WM_MAP_GET_NODE_COUNT, this, slot as u32) as i32;
        if !selected || has != 0 {
            let mut cell = crate::platform::GuestLocal::new( [0u8; 16]);
            abi_call4!(
                D_INFO_GET_MAP_ENEMY_INFO,
                manager,
                area as u32,
                slot as u32,
                cell.as_mut_ptr()
            );
            let cell_ptr = cell.as_ptr() as usize;
            let id = RecDaWmMapCreateEnemyActorsCellPtr::at(cell_ptr).unk_4();
            let total = abi_call2!(D_WM_LIB_GET_ENEMY_REVIVAL_COUNT, area as u32, slot as u32) as i32;
            let mut live = total;
            if total > 0 && call0_ret(0x800F_7400) != 0 {
                live = total - 1;
                abi_call3!(D_WM_LIB_SET_ENEMY_REVIVAL_COUNT, area as u32, slot as u32, live as u32);
            }

            if selected {
                if live == 0 {
                    if id < 0 {
                        publish = abi_call1!(D_GAME_COM_RND_INT, has as u32) as i32;
                        if message == 0x292 && slot == 1 {
                            let mut first = crate::platform::GuestLocal::new( [0u8; 16]);
                            abi_call4!(
                                D_INFO_GET_MAP_ENEMY_INFO,
                                manager,
                                area as u32,
                                0u32,
                                first.as_mut_ptr()
                            );
                            let first_id = RecDaWmMapCreateEnemyActorsFirstAsPtr::at(first.as_ptr() as usize).unk_4();
                            // observed: `(x + sign(v)) >> 1` / `divw` / `mullw` /
                            // `subf` is the signed `(x + v/2) % v` idiom.
                            publish = (first_id + has / 2) % has;
                        }
                        abi_call4!(D_INFO_FUN_800BBC40, manager, area as u32, slot as u32, 0u32);
                    } else {
                        publish = id;
                        if total != 0 {
                            publish = abi_call1!(D_GAME_COM_RND_INT, has as u32) as i32;
                            if message == 0x292 {
                                let pending = DaWmPlayer::at(platform::read_u32(G_WM_PLAYER) as usize).unk_22c();
                                loop {
                                    publish =
                                        abi_call2!(crate::platform::rel(0x8077_2AD0), this, slot as u32) as i32;
                                    if abi_call2!(crate::platform::rel(0x8078_D0E0), publish as u32, pending) == 0 {
                                        break;
                                    }
                                }
                            }
                            abi_call4!(D_INFO_FUN_800BBC40, manager, area as u32, slot as u32, 0u32);
                        }
                    }
                    abi_call5!(
                        D_INFO_SET_MAP_ENEMY_INFO,
                        manager,
                        area as u32,
                        slot as u32,
                        (map.cur_index() as u32),
                        publish as u32
                    );
                }

                if message == 0x292 {
                    abi_call4!(D_INFO_FUN_800BBC40, manager, area as u32, slot as u32, 0u32);
                }

                let mut fire = false;
                if live > 0 && total == 4 && RecDaWmMapCreateEnemyActorsCellPtr::at(cell_ptr).unk_c() == 0 {
                    fire = true;
                }
                if fire || live == 0 {
                    if fire {
                        publish = id;
                    }
                    abi_call5!(
                        0x800F_2A00,
                        message,
                        this,
                        ((publish as u32) << 4) | slot as u32,
                        body.pos().addr,
                        0u32
                    );
                }
            }
        }
        slot += 1;
    }

    if call0_ret(0x800F_C7F0) != 0 && map.cur_index() == 0 {
        let kind = abi_call1!(
            D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO,
            DInfo::at(platform::read_u32(G_DINFO) as usize).unk_54()
        );
        abi_call5!(
            0x800F_2A00,
            0x271u32,
            this,
            if kind == 5 { 0u32 } else { 1u32 },
            0u32,
            0u32
        );
    }
}

/// Tail-branches to the route sequence, [`run_route_opening_step_80773210`].
///
/// # Original
/// - Ghidra: `FUN_80773200` at `0x80773200` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773200_thunk_FUN_80773210.c`
///
/// # Arguments
/// * `this` - forwarded unchanged in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x80773210`.
///
/// # Confidence
/// high - the body is a single `b 0x80773210`; the callee reads one pointer
/// argument at `param_1`.
pub unsafe fn forward_to_run_route_opening_step_80773200(this: usize) -> u32 {
    abi_call1!(crate::platform::rel(0x8077_3210), this)
}

/// Picks a random point of the current map that passes the course-type and occupancy tests.
///
/// # Original
/// - Ghidra: `FUN_80772bd0` at `0x80772BD0` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772bd0_FUN_80772bd0.c`
///
/// # Arguments
/// * `scene` - scene manager; `+0x338C` selects one of the four inline tables
///   with the `0x16518` stride, `+0x33A0` holding the id count and `+0x3394`
///   the name group.
/// * `flag` - non-zero enables the extra `0x70` probe on every `0x28F` actor
///   and disables the `excluded` comparison.
/// * `excluded` - id to reject while `flag == 0` (`0xFFFFFFFF` in one caller).
///
/// # Returns
/// The random id `r26` that survived every rejection test.
///
/// # Side effects
/// Re-binds the name group on each attempt, runs the `0x800F9970` verdict and
/// the `0x800F9530`/`0x800F9840` kind probe, compares against
/// `*(0x80429F7C) + 0x44`, and walks every `0x28F` actor with `0x80162D50`
/// until one of its `0x70`/`0x74` slots matches the candidate.
///
/// # Safety
/// `scene` must be live and `0x80162D50`/the `0x800F` helpers must be
/// initialised; the loop re-rolls forever while every candidate is rejected.
///
/// # Confidence
/// high - every branch, the `0x6518`-stride recomputation, the `0x28F` actor
/// type and the `r3` pass-through chain `0x800F56B0 -> 0x800F9530 ->
/// 0x800F9840` come from the raw words. The save/restore pair at
/// `0x802DCD68`/`0x802DCDB4` is the compiler helper and is not emitted.
pub unsafe fn pick_random_valid_point_80772bd0(scene: usize, flag: u32, excluded: u32) -> u32 {
    let map = DaWmMap::at(scene);
    // observed: r27; the `+0x44` word is re-read on every attempt.
    let manager = platform::read_u32(G_DINFO) as usize;
    loop {
        let group = csv_addr(map, map.cur_index() as u32 as usize);
        let pick = abi_call1!(D_GAME_COM_RND_INT, DCsvData::at(group).unk_c());

        // observed: 0x80772C14 and 0x80772C44 load the index again.
        let group = csv_addr(map, map.cur_index() as u32 as usize);
        let picked = abi_call2!(D_CSV_DATA_GET_POINT_NAME, group, pick);
        let mut keep = platform::call1(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, picked) != 1;

        let group = csv_addr(map, map.cur_index() as u32 as usize);
        let record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, group, pick);
        let value = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, record);
        let kind = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, value);
        if kind == 2 || kind == 3 || kind == 6 {
            keep = false;
        }
        if pick == DInfo::at(manager).unk_44() {
            keep = false;
        }
        if flag == 0 && pick == excluded {
            keep = false;
        }

        let mut found = 0u32;
        loop {
            found = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x28F, found);
            if found == 0 {
                break;
            }
            if flag != 0 && pick == actor_method0(found as usize, 0x70) {
                keep = false;
                break;
            }
            if pick == actor_method0(found as usize, 0x74) {
                keep = false;
                break;
            }
        }

        if keep {
            return pick;
        }
    }
}

/// Spawns the actor whose name prefixes the resource node's name, from an eight-entry table.
///
/// The record's name is matched against the eight-entry `{char *name; u16 id}`
/// table at `0x807CF418` (`cobKiller`, `cobRotary`, `enemy`, `cobBubble`,
/// `hashira`, `sandpillar`, `DokanRoute`, `Pakkun`). On a match the record's
/// `+0xC` word seeds a position through `0x801006C0`, the name suffix is
/// measured with `0x802E2108`, and `0x800F2A00` spawns the variant:
/// `flags = strlen(name + strlen(table_name)) & 0xFFFF`, with bit `0x10` set for
/// the `cobRotary` entry, plus the `+0x14` bit-8 clear.
///
/// This is the fallback used by `0x807740D0` when no zone record matched.
///
/// # Original
/// - Ghidra: `FUN_80774a60` at `0x80774A60` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774a60_FUN_80774a60.c`
///
/// # Arguments
/// * `owner` - spawn owner; passed to `0x801006C0` and to `0x800F2A00` as its
///   second word.
/// * `record_slot` - pointer to the record pointer; `*record_slot + 8` is the
///   string offset (REL-style, zero means "no string") and
///   `*record_slot + 0xC`/`+0x14` are the id word and the flag word.
///
/// # Returns
/// The `0x800F2A00` spawn handle, or `0` when no table entry matches.
///
/// # Side effects
/// Spawns one actor and clears bit `0x100` in the record's `+0x14` flags.
///
/// # Safety
/// `record_slot` must be readable and `*record_slot` must point at a record
/// whose `+8` offset resolves to a NUL-terminated string; the shipped body has
/// no null guard on `*record_slot + 8`.
///
/// # Confidence
/// high - the eight-entry table and its ids were read from the ELF, and the
/// `strlen`/`strncmp` call triple, the `< length + 3` gate, the `0x10000` bit
/// for entry 1, the `lhz` profile id and the `0xFFFFFEFF` mask are literal.
pub unsafe fn spawn_actor_by_name_prefix_80774a60(owner: usize, record_slot: usize) -> u32 {
    let mut index = 0usize;
    let mut length = 0u32;
    while index < 8 {
        let name = platform::read_u32(crate::platform::rel(TBL_807CF418) + index * 8) as usize;
        length = abi_call1!(STRLEN, name);
        let record = platform::read_u32(record_slot) as usize;
        let offset = WmWordCell::at(record + Rec80774a60Record::OFFSET_UNK_0 + NODE_NAME).value();
        let text = if offset != 0 {
            record + offset as usize
        } else {
            0
        };
        if abi_call3!(STRNCMP, text, name, length) == 0 {
            break;
        }
        index += 1;
    }
    if index == 8 {
        return 0;
    }

    let record = platform::read_u32(record_slot) as usize;
    let id_word = if record != 0 {
        WmWordCell::at(record + Rec80774a60Record::OFFSET_UNK_0 + NODE_ID).value()
    } else {
        0
    };
    // `addi r5,r1,8` (filled by 0x801006C0): 0x800F2A00 keeps this slot's
    // address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    abi_call3!(
        DA_WM_MAP_GET_NODE_POS_BY_INDEX,
        owner,
        id_word,
        position.as_mut_ptr() as u32
    );

    let record = platform::read_u32(record_slot) as usize;
    let mut flags = 0u32;
    let offset = WmWordCell::at(record + Rec80774a60Record::OFFSET_UNK_0 + NODE_NAME).value();
    let text = if offset != 0 {
        record + offset as usize
    } else {
        0
    };
    let text_len = abi_call1!(STRLEN, text);
    if text_len < length.wrapping_add(3) {
        let base = if offset != 0 {
            record + offset as usize
        } else {
            0
        };
        // 0x80774B5C keeps the whole `atoi` result (no mask).
        flags = abi_call1!(ATOI, base + length as usize);
    }
    if index == 1 {
        // observed: `oris r31,r31,0x1`, i.e. bit 16.
        flags |= 0x1_0000;
    }

    let profile = platform::read_u16(crate::platform::rel(TBL_807CF418) + index * 8 + 4) as u32;
    let spawn = abi_call5!(
        0x800F_2A00,
        profile,
        owner,
        flags,
        position.as_mut_ptr() as u32,
        0
    );

    let record = platform::read_u32(record_slot) as usize;
    if record != 0 {
        WmWordCell::at(record + Rec80774a60Record::OFFSET_UNK_0 + NODE_FLAGS).set_value(
            WmWordCell::at(record + Rec80774a60Record::OFFSET_UNK_0 + NODE_FLAGS).value() & !NODE_FLAG_PENDING,
        );
    }
    spawn
}

/// Shows the open routes of every cleared course on every map.
///
/// Both accessors `0x800FB040`/`0x800FAE40` are primed once per call and then
/// re-probed per element. For each of the `0xC0` element slots of every row the
/// record is resolved with `0x800F56B0` and its id with `0x800F9530`; negative
/// ids are skipped. Word `a` (`0x800FAD60`) with per-slot word `c`
/// (`0x800FAE80`) reports "missing left entry" when `a != 0 && c == 0`, word
/// `b` (`0x800FADB0`) with `d` (`0x800FAF70`) the same for the right entry, and
/// `0x800FD310` a third right-entry case. Each case calls the row writer
/// `0x80773EF0(1.0, this, row, slot, side)`.
///
/// # Original
/// - Ghidra: `FUN_80773d70` at `0x80773D70` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773d70_FUN_80773d70.c`
///
/// # Arguments
/// * `this` - area owner: table `+0x3388`, row count `+0x3390`, first row
///   `+0x3394` (stride `0x16518`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Primes the two `0x800F` accessors and rewrites rows through `0x80773EF0`;
/// the `0x800E0380` call supplies the current player object.
///
/// # Safety
/// `this` must be a live area owner with initialised `+0x16518` blocks and
/// `+0x3388` table.
///
/// # Confidence
/// high - the two nested bounds (`+0x3390` rows, `0xC0` slots), the `0x16518`
/// recomputation and all six accessor argument shapes come from the raw words;
/// `0x802DCD60`/`0x802DCDAC` are the `_savegpr`/`_restgpr` helpers and are not
/// emitted. `r3` is the incoming argument that Ghidra lost because of the
/// `_savegpr` call.
pub unsafe fn show_open_routes_of_cleared_courses_80773d70(this: usize) {
    let map = DaWmMap::at(this);
    abi_call2!(D_SAVE_MNG_GET_SAVE_GAME, platform::read_u32(G_SAVE_MNG), 0xFFFF_FFFF);

    let mut row = 0i32;
    let mut block = map.csv_addr() as usize;
    while row < map.unk_3390() {
        let mut slot = 0u32;
        while slot < 0xC0 {
            let table = map.world_index();
            let record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, block as u32, slot);
            let id = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, record);
            if (id as i32) >= 0 {
                let left = abi_call2!(D_WM_LIB_IS_COURSE_OMOTE_CLEAR, table, id);
                let right = abi_call2!(D_WM_LIB_IS_COURSE_URA_CLEAR, table, id);
                let left_slot = abi_call3!(D_WM_LIB_IS_COURSE_FIRST_OMOTE_CLEAR, table, id, slot);
                let right_slot = abi_call3!(D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR, table, id, slot);
                let pass = platform::read_f32(crate::platform::rel(0x807C_F38C)); // 1.0
                if left != 0 && left_slot == 0 {
                    call_f32_u32x4(crate::platform::rel(0x8077_3EF0), pass, this as u32, row as u32, slot, 1);
                }
                if right != 0 && right_slot == 0 {
                    call_f32_u32x4(crate::platform::rel(0x8077_3EF0), pass, this as u32, row as u32, slot, 0);
                }
                if abi_call2!(D_WM_LIB_IS_KOOPA_JR_EVENT, table, id) != 0 {
                    call_f32_u32x4(crate::platform::rel(0x8077_3EF0), pass, this as u32, row as u32, slot, 1);
                }
            }
            slot += 1;
        }
        row += 1;
        block += CSV_SIZE;
    }
}

/// Applies route animations for one point's open routes on one side.
///
/// # Original
/// - Ghidra: `FUN_80773ef0` at `0x80773EF0` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773ef0_FUN_80773ef0.c`
///
/// # Arguments
/// * `speed` - the `f1` pass value supplied by the caller (`1.0` from
///   [`show_open_routes_of_cleared_courses_80773d70`]) and compared against `0x807CF38C` for the "exact" flag.
/// * `this` - area owner: row count at `+0x338C`, first row block at `+0x3394`
///   (stride `0x16518`), currently selected slot block at `+0x1A0` (stride
///   `0xBF8`).
/// * `row` - row index, selects the `0x16518` block.
/// * `slot` - slot index forwarded to `0x800F5730`.
/// * `side` - `0`/`1`; the raw words reduce it to the `cntlzw`/`rlwinm` pair
///   `r29 = (r6 != 0)`, so it is the sub-table selector of `0x800F5770`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F0580` on the selected slot block whenever
/// [`query_name_animation_flags_80773ad0`] reports `1` and [`check_route_start_point_type_80774090`] rejects the record, and then
/// runs the `0x800F02C0`/`0x800F0440`/`0x800F0380` writers selected by the
/// `4`/`2`/`8` bits of that answer while `row == this[+0x338C]`.
///
/// # Safety
/// `this` must be a live area owner with initialised `0x16518` blocks and a
/// valid `+0x3388` table; `slot` must be below the block's slot count.
///
/// # Confidence
/// high - every call target, the `0x16518`/`0xBF8`/`0x1A0` offsets and the
/// `4`/`2`/`8` mask come from the raw words; `0x802DCD64`/`0x802DCDB0` are the
/// `_savegpr`/`_restgpr` helpers and are not emitted. The `speed == 1.0` flag is
/// the `fcmpu` + `mfcr` + `rlwinm r5,r5,3,31,31` sequence, which extracts
/// `CR0[EQ]`, exactly as Ghidra prints it.
pub unsafe fn apply_route_animations_for_point_80773ef0(speed: f32, this: usize, row: u32, slot: u32, side: u32) {
    let map = DaWmMap::at(this);
    let table = csv_addr(map, row as usize);
    let index = (side != 0) as u32;
    let count = abi_call2!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, table as u32, index) as i32;

    let mut i = 0i32;
    while i < count {
        let record = abi_call4!(D_CSV_DATA_GET_OPEN_ROUTE_NAME, table as u32, index, slot, i as u32);
        let state = crate::platform::in_frame(crate::platform::rel(0x8077_3AD0u32), || query_name_animation_flags_80773ad0(this, record));
        // observed: only the `state == 1` arm either binds or falls through to
        // the mask writers; every other answer jumps straight to the loop tail.
        if state != 1 || crate::platform::in_frame(crate::platform::rel(0x8077_4090u32), || check_route_start_point_type_80774090(this, record as usize)) == 0 {
            if state == 1 {
                let bank = cur_model(map);
                call_f32_u32x2(D_WM_MAP_MODEL_SET_ROUTE_MASK_ANIM, speed, bank as u32, record);
            }
            if map.cur_index() == row as i32 {
                // observed: `f31` is loaded with `lfs` from `0x807CF38C`
                // (1.0f) and compared against the incoming `f1` with `fcmpu`.
                let exact = (speed == platform::read_f32(crate::platform::rel(0x807C_F38C))) as u32;
                if state & 4 != 0 {
                    let bank = cur_model(map);
                    abi_call3!(0x800F_02C0, bank as u32, record, exact);
                }
                if state & 2 != 0 {
                    let bank = cur_model(map);
                    abi_call3!(0x800F_0440, bank as u32, record, exact);
                }
                if state & 8 != 0 {
                    let bank = cur_model(map);
                    abi_call3!(0x800F_0380, bank as u32, record, exact);
                }
            }
        }
        i += 1;
    }
}

/// Spawns the actor for a resource node with user data, from an eleven-entry name table.
///
/// This is the matched-record arm of the castle loader; the unmatched fallback
/// is [`spawn_actor_by_name_prefix_80774a60`] over the eight-entry table at `0x807CF418`. The record's
/// name is resolved through its `+8` self-relative offset and compared with
/// each table name by length (`0x802DC69C`) and `0x802E1BD0`. On a match the
/// record's `+0xC` word seeds a five-word position through `0x801006C0`, the
/// committed name at `record + [+0x5C] + 8` is hashed with `0x800F31E0` in the
/// per-world arena `this + [this+0x338C] * 0x3F08 + 0x5C7F4`, and
/// `0x800F2A00` spawns the profile with `flags = (variant & 0xFF) << 8 |
/// (hash & 0xFF)`.
///
/// # Original
/// - Ghidra: `FUN_80774880` at `0x80774880` (468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774880_FUN_80774880.c`
///
/// # Arguments
/// * `this` - spawn owner and arena base; `+0x3388` (link) and `+0x338C`
///   (world index) are read, and the owner is `0x800F2A00`'s second word.
/// * `record_slot` - pointer to the record pointer; `*record_slot + 8` is the
///   REL-style name offset, `+0xC` the id word and `+0x14` the flag word.
/// * `variant` - low byte is folded into the spawn flags at bits 8-15.
///
/// # Returns
/// The `0x800F2A00` spawn handle, or `0` when no table entry matches.
///
/// # Side effects
/// One spawn, `+0x184` of the handle set to the record's id word, bit `0x100`
/// cleared in the record's `+0x14`, and for table indices 0/1/2 one
/// `0x80102700` publish with mask `0x100`/`0x80`/`0x200`.
///
/// # Safety
/// `record_slot` must be readable and `*record_slot` must point at a record
/// whose `+8` offset resolves to a NUL-terminated string; like the shipped
/// body, neither the loop's `*record_slot + 8` read nor the `record + [+0x5C]`
/// dereference is null-guarded, so a record with a zero `+0x5C` offset faults.
///
/// # Confidence
/// high - the eleven names and their profile ids were read from the ELF
/// (`0x807CF3C0`: `cobKinokoRed`, `cobKinoko1up`, `cobKinokoStar`, `cobTower`,
/// `cobToride`, `cobCastle`, `cobGhost`, `cobSunkenShip`, `cobCannon`,
/// `cobKoopaCastle`, `cobPeachCastle`; profiles `0x27B`, `0x27C`, `0x27D`,
/// `0x273`, `0x280`, `0x272`, `0x281`, `0x277`, `0x283`, `0x29E`, `0x274`),
/// and the `strlen`/`strncmp`/`0x801006C0`/`0x800F31E0`/`0x800F2A00` triple,
/// the `rlwimi` flag build and the `0xFFFFFEFF` mask are literal.
pub unsafe fn spawn_actor_for_node_user_data_80774880(this: usize, record_slot: usize, variant: u32) -> u32 {
    let map = DaWmMap::at(this);
    let mut index = 0usize;
    let mut length = 0u32;
    while index < 11 {
        let name = platform::read_u32(crate::platform::rel(TBL_807CF3C0) + index * 8) as usize;
        length = abi_call1!(STRLEN, name);
        let record = platform::read_u32(record_slot) as usize;
        let offset = WmWordCell::at(record + Rec80774880Record::OFFSET_UNK_0 + NODE_NAME).value();
        let text = if offset != 0 {
            record + offset as usize
        } else {
            0
        };
        if abi_call3!(STRNCMP, text, name, length) == 0 {
            break;
        }
        index += 1;
    }
    if index == 11 {
        return 0;
    }

    let record = platform::read_u32(record_slot) as usize;
    let committed_offset = WmWordCell::at(record + Rec80774880Record::OFFSET_UNK_0 + NODE_USER_DATA).value();
    let committed = if committed_offset != 0 {
        (record + committed_offset as usize) & 0xFFFF_FFFF
    } else {
        0
    };
    let id_word = if record != 0 {
        WmWordCell::at(record + Rec80774880Record::OFFSET_UNK_0 + NODE_ID).value()
    } else {
        0
    };
    // observed: the frame reserves 40 bytes, but only the shared five-word
    // position record is read back, exactly as in [`spawn_actor_by_name_prefix_80774a60`].
    // `addi r5,r1,8` (filled by 0x801006C0): 0x800F2A00 keeps this slot's
    // address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    abi_call3!(DA_WM_MAP_GET_NODE_POS_BY_INDEX, this, id_word, position.as_mut_ptr() as u32);

    let committed_name_offset = WmWordCell::at(committed + Rec80774880Committed::OFFSET_UNK_0 + NODE_NAME).value();
    let committed_name = if committed_name_offset != 0 {
        committed + committed_name_offset as usize
    } else {
        0
    };
    let arena = cur_connect(map);
    let resource = abi_call2!(0x800F_31E0, arena, committed_name);
    // observed: `rlwinm r5,r3,0,24,31` then `rlwimi r5,r30,8,16,23`.
    let flags = ((variant & 0xFF) << 8) | (resource & 0xFF);

    let profile = platform::read_u16(crate::platform::rel(TBL_807CF3C0) + index * 8 + 4) as u32;
    let spawn = abi_call5!(
        0x800F_2A00,
        profile,
        this,
        flags,
        position.as_mut_ptr() as u32,
        0
    );

    if spawn != 0 {
        let record = platform::read_u32(record_slot) as usize;
        let id_word = if record != 0 {
            WmWordCell::at(record + Rec80774880Record::OFFSET_UNK_0 + NODE_ID).value()
        } else {
            0
        };
        WmSpawnedActor::at(spawn as usize).set_unk_184(id_word);
    }

    let record = platform::read_u32(record_slot) as usize;
    if record != 0 {
        WmWordCell::at(record + Rec80774880Record::OFFSET_UNK_0 + NODE_FLAGS).set_value(
            WmWordCell::at(record + Rec80774880Record::OFFSET_UNK_0 + NODE_FLAGS).value() & !NODE_FLAG_PENDING,
        );
    }

    let link = map.world_index();
    match index {
        0 => abi_call3!(0x8010_2700, link, resource, 0x100),
        1 => abi_call3!(0x8010_2700, link, resource, 0x80),
        2 => abi_call3!(0x8010_2700, link, resource, 0x200),
        _ => 0,
    };

    spawn
}

/// Returns 0 when the current ibara mode blocks a route, else 1.
///
/// # Original
/// - Ghidra: `FUN_80774d00` at `0x80774D00` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774d00_FUN_80774d00.c`
///
/// # Arguments
/// * `this` - course object; area at `+0x3388`, zone at `+0x338C`.
/// * `arg2` - first key passed to `0x800F5850`.
/// * `arg3` - second key passed to `0x800F5850`.
///
/// # Returns
/// `0` when the matching flag bit is set, otherwise `1` (also `1` when the
/// area query returns `0`).
///
/// # Safety
/// `this` must be a live course object and `[0x80429F7C]` the course manager.
///
/// # Confidence
/// high - the `0x16518`/`0x3394` arithmetic, the `1/2/4` masks and the `1`
/// result on an unmatched area are literal.
pub unsafe fn da_wm_map_is_ibara_route_open(this: usize, arg2: usize, arg3: usize) -> u32 {
    let map = DaWmMap::at(this);
    let manager = platform::read_u32(G_DINFO);
    let mode = abi_call2!(
        D_INFO_GET_IBARA_NOW,
        manager,
        map.world_index()
    );
    if mode == 0 {
        return 1;
    }
    let base = cur_csv(map);
    let handle = abi_call3!(0x800F_5850, base, arg2, arg3);
    let mask = abi_call2!(0x800F_5950, base, handle);
    let blocked = match mode {
        1 => mask & 1 != 0,
        2 => mask & 2 != 0,
        3 => mask & 4 != 0,
        _ => false,
    };
    if blocked { 0 } else { 1 }
}

/// Returns whether a route is open: 1 when no map lists it, else the result of [`check_route_belongs_to_cleared_exit_80774df0`].
///
/// Scans every stage record at `+0x3394` (stride `0x16518`, count `+0x3390`)
/// and every unit `0..0xC0`, comparing both sub-tables' elements with
/// `0x802E1AB4`; the first hit returns `check_route_belongs_to_cleared_exit_80774df0(this, needle) != 0`.
///
/// # Original
/// - Ghidra: `FUN_80774BD0` at `0x8077_4BD0` (296 bytes), declared `void` and
///   taking no arguments.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774bd0_FUN_80774bd0.c`
/// - Raw words: `bl 0x802DCD70` is `_savegpr_26` (it preserves `r3`/`r4`, so
///   `mr r26,r3` / `mr r27,r4` recover the two real arguments that Ghidra
///   printed as the halves of a 64-bit return); `lwz r0,0x3390(r26)` bounds the
///   stage loop; `addis r31,r31,1` + `addi r31,r31,0x6518` is the `0x16518`
///   stride; `li r4,1` then `li r4,0` are the two sub-table selectors.
///
/// # Arguments
/// * `this` - route manager: stage count `+0x3390`, records `+0x3394`.
/// * `needle` - key compared against every element with `0x802E1AB4`.
///
/// # Returns
/// `1` when no element matched (the default arm), otherwise the normalised
/// result of [`check_route_belongs_to_cleared_exit_80774df0`].
///
/// # Side effects
/// Calls `0x800F5770`/`0x800F5730`/`0x802E1AB4`; on a hit runs
/// [`check_route_belongs_to_cleared_exit_80774df0`], which calls `0x800E0380` and the route predicates.
///
/// # Safety
/// `this` must be a live route manager and `needle` a valid key word.
///
/// # Confidence
/// high - the two recovered arguments, the `0x16518` stride, the `0xC0` unit
/// bound and the selector order (`1` then `0`) are all literal.
pub unsafe fn da_wm_map_is_route_open(this: usize, needle: u32) -> u32 {
    let map = DaWmMap::at(this);
    let stages = map.unk_3390();

    let mut stage = 0i32;
    while stage < stages {
        let list = csv_addr(map, stage as usize);

        let mut unit = 0i32;
        while unit < 0xC0 {
            for selector in [1u32, 0u32] {
                let count = abi_call3!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, list as u32, selector, unit as u32) as i32;
                let mut i = 0i32;
                while i < count {
                    let element =
                        abi_call4!(D_CSV_DATA_GET_OPEN_ROUTE_NAME, list as u32, selector, unit as u32, i as u32);
                    if abi_call2!(STRCMP, needle, element) == 0 {
                        return (crate::platform::in_frame(crate::platform::rel(0x8077_4DF0u32), || check_route_belongs_to_cleared_exit_80774df0(this, needle)) != 0) as u32;
                    }
                    i += 1;
                }
            }
            unit += 1;
        }

        stage += 1;
    }

    1
}

/// Spawns the map's actors: one per resource node of the current map model, chosen by the node name.
///
/// The list handle comes from `0x80168400(this + zone * 0xBF8 + 0x1A8)`; the
/// loop walks `0x8023B360(handle)` entries through `0x8023B2A0(handle, index)`.
/// Each record carries a name string (`record + record[8]`) and an optional
/// owner (`record + record[0x5C]`). The first name byte selects the spawn path:
/// `K` only clears the record's `0x100` flag, `F` spawns the `0x282`/`0x2A5`/
/// `0x278` family from the three `0x800F57A0` queries, `W` + second byte from
/// the `0x8081_70E4` jump table (digits, `A`, `C`, `G`, `K`, `T`, `W`, `X`)
/// spawns `0x27E` and then up to two `0x2A7` children, `W` + `S` spawns
/// nothing, and every other name goes through [`spawn_actor_by_name_prefix_80774a60`] or
/// [`spawn_actor_for_node_user_data_80774880`].
///
/// # Original
/// - Ghidra: `FUN_807740d0` at `0x807740D0` (1656 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807740d0_FUN_807740d0.c`
/// - The `0x802DCD58` prologue save helper hides the real first argument; the
///   raw words hold the course object in `r21` (`mr r21,r3` at `0x807740E8`)
///   and the routine returns nothing.
///
/// # Arguments
/// * `this` - course object: area mode `+0x3388`, zone index `+0x338C`, list
///   interface `+0x1A8`, position blocks `+0xAC` and `+0x100` used by the
///   mode-4 branch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `0x100` in the `+0x14` flags of every spawned record, releases the
/// `0x8042_A040` handle (`0x800E0380`, argument `-1`), spawns the course
/// records, then spawns the mode-specific actors (`0x29C`, `0x2A0`x3, `0x2A1`,
/// `0x2A2`x2, `0x2AD`, `0x270`, `0x2A2` with `3`) through `0x800F2A00`, and
/// finally calls `0x80761510(0)`.
///
/// # Safety
/// `this` must be a live course object whose game-file list has been loaded;
/// the record name pointer is dereferenced without a null guard in the shipped
/// words (`0x807741B0`).
///
/// # Confidence
/// medium - the loop, all spawn ids, flag bits, masks and the mode switch are
/// literal. Two spots need care and are translated from the raw words rather
/// than the C: (1) Ghidra inverts the `0x800FCA50` test at `0x807743E8`; the
/// `beq` sends the zero result to the `0x800FC9C0` block. (2) The `0x278`
/// flag word at `0x80774304..0x80774320` is the node flags `| 0xFF`, plus
/// `0x10000` unless `name[3]` is `'0'`.
pub unsafe fn da_wm_map_create_map_actors(this: usize) {
    let map = DaWmMap::at(this);
    let body = DBaseActor::at(this);
    let list = crate::platform::GuestLocal::at_frame(
        0xC,
        abi_call1!(
            BMDL_GET_RES_MDL,
            DWmMapModel::at(cur_model(map)).model_addr() as usize
        ),
    );
    let scan = DInfo::at(platform::read_u32(G_DINFO) as usize);
    abi_call2!(
        D_SAVE_MNG_GET_SAVE_GAME,
        platform::read_u32(G_SAVE_MNG),
        0xFFFF_FFFF
    );
    let marker = if platform::read_u8(G_CURRENT_MAP) as u32 == (map.cur_index() as u32) {
        call0_ret(0x800F_CBB0)
    } else {
        0
    };
    abi_call1!(crate::platform::rel(0x8077_4750), this);
    let mut index: u32 = 0;
    loop {
        if index
            >= abi_call1!(
                RES_MDL_GET_RES_NODE_NUM_ENTRIES,
                (list.as_ptr() as *const u32) as u32
            )
        {
            break;
        }
        let record = crate::platform::GuestLocal::at_frame(
            8,
            abi_call2!(
                RES_MDL_GET_RES_NODE_8023B2A0,
                (list.as_ptr() as *const u32) as u32,
                index
            ),
        );
        let record_addr = record.as_mut_ptr() as usize;
        let record_ptr = *record as usize;
        let owner = WmWordCell::at(
            record_ptr + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0 + NODE_USER_DATA,
        )
        .value();
        let owner_ptr = if owner != 0 {
            record_ptr + owner as usize
        } else {
            0
        };
        let name_offset = WmWordCell::at(
            record_ptr + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0 + NODE_NAME,
        )
        .value();
        let name = if name_offset != 0 {
            record_ptr + name_offset as usize
        } else {
            0
        };
        // observed: the shipped words read name[0..4] without a null guard.
        let first = platform::read_u8(name) as i8;
        let table = cur_csv(map);
        let name_id = abi_call2!(D_CSV_DATA_GET_INDEX_FROM_POINT_NAME, table, name);
        let mut flags = (name_id & 0xFF) << 8;
        let mut spawned: u32 = 0;
        if first == 0x4B {
            if *record != 0 {
                WmWordCell::at(
                    record_ptr + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0 + NODE_FLAGS,
                )
                .set_value(
                    WmWordCell::at(
                        record_ptr + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0 + NODE_FLAGS,
                    )
                    .value()
                        & !NODE_FLAG_PENDING,
                );
            }
        } else if first == 0x46 {
            // `addi r5,r1,0x1C` (filled by 0x801006C0): 0x800F29F0 keeps this
            // slot's address in `0x80429D98`.
            let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x1C, [0u32; 17]);
            abi_call3!(
                DA_WM_MAP_GET_NODE_POS_BY_INDEX,
                this,
                index,
                position.as_mut_ptr() as u32
            );
            if abi_call3!(0x800F_57A0, table, name_id, 2) != 0 {
                flags |= 0xFF;
            }
            if abi_call3!(0x800F_57A0, table, name_id, 0x400) != 0 {
                let letter = RecDaWmMapCreateMapActorsName::at(name).unk_1() as i8 as i32 - 0x61;
                spawned = abi_call4!(
                    0x800F_29F0,
                    0x282,
                    flags | ((letter as u32 & 0xFFFF) << 16) | 0xFF,
                    position.as_ptr() as u32,
                    0
                );
            } else if abi_call3!(0x800F_57A0, table, name_id, 0x100000) != 0 {
                spawned = abi_call4!(
                    0x800F_29F0,
                    0x2A5,
                    RecDaWmMapCreateMapActorsName::at(name)
                        .unk_3()
                        .wrapping_sub(0x31),
                    position.as_ptr() as u32,
                    0
                );
            } else if abi_call3!(0x800F_57A0, table, name_id, 0x800) != 0 {
                let digit = RecDaWmMapCreateMapActorsName::at(name).unk_3() as i8 as i32;
                // 0x80774304..0x80774320: `andc r0,r29,r0` with r29 = 0x10000
                // sets bit 16 for every character except the digit `0`.
                let extra = if digit == 0x30 { 0 } else { 0x1_0000 };
                spawned = abi_call4!(
                    0x800F_29F0,
                    0x278,
                    flags | extra | 0xFF,
                    position.as_ptr() as u32,
                    0
                );
            }
            if *record != 0 {
                WmWordCell::at(
                    record_ptr + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0 + NODE_FLAGS,
                )
                .set_value(
                    WmWordCell::at(
                        record_ptr + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0 + NODE_FLAGS,
                    )
                    .value()
                        & !NODE_FLAG_PENDING,
                );
            }
        } else {
            // `W` + `S` is the one name pair that skips the whole chain
            // (`0x80774358` jumps straight to the loop tail).
            let wide_special =
                first == 0x57 && RecDaWmMapCreateMapActorsName::at(name).unk_2() == 0x53;
            let mut handled = wide_special;
            if first == 0x57 && !wide_special {
                let selector = RecDaWmMapCreateMapActorsName::at(name).unk_2() as i8 as i32;
                let in_table = selector >= 0x30
                    && selector <= 0x58
                    && matches!(
                        selector,
                        0x30..=0x39 | 0x41 | 0x43 | 0x47 | 0x4B | 0x54 | 0x57 | 0x58
                    );
                if in_table {
                    // `addi r5,r1,0x1C` (filled by 0x801006C0): 0x800F29F0 keeps
                    // this slot's address in `0x80429D98`.
                    let mut position =
                        crate::platform::GuestLocal::at_frame_unwritten(0x1C, [0u32; 17]);
                    let object_id = abi_call2!(0x800F_31E0, cur_connect(map), name);
                    abi_call3!(
                        DA_WM_MAP_GET_NODE_POS_BY_INDEX,
                        this,
                        index,
                        position.as_mut_ptr() as u32
                    );
                    flags |= object_id & 0xFF;
                    spawned = abi_call4!(0x800F_29F0, 0x27E, flags, position.as_ptr() as u32, 0);
                    let mode = map.world_index();
                    let class_index = (mode & 0xFF) as usize;
                    if call0_ret(0x800F_CA50) != 0 {
                        if object_id
                            == platform::read_u8(scan.unk_395_addr() as usize + class_index) as u32
                        {
                            let extra = if marker == 0 {
                                (call0_ret(0x800F_CAE0) != 0) as u32
                            } else {
                                1
                            };
                            flags |= extra << 16;
                            let child = abi_call5!(
                                0x800F_2A00,
                                0x2A7,
                                spawned,
                                flags,
                                DBaseActor::at(spawned as usize).pos().addr,
                                0
                            );
                            WmSpawnedActor::at(child as usize).set_unk_184(index);
                        }
                        if marker != 0
                            && object_id
                                == platform::read_u8(
                                    scan.unk_395_addr() as usize + 10 + class_index,
                                ) as u32
                        {
                            let child = abi_call5!(
                                0x800F_2A00,
                                0x2A7,
                                spawned,
                                flags | 0x20000,
                                DBaseActor::at(spawned as usize).pos().addr,
                                0
                            );
                            WmSpawnedActor::at(child as usize).set_unk_184(index);
                        }
                    } else if call0_ret(0x800F_C9C0) != 0
                        && object_id
                            == platform::read_u8(scan.unk_395_addr() as usize + class_index) as u32
                        && platform::call1(0x800F_CA20, map.world_index()) != 0
                    {
                        let gate =
                            abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x279, 0) as usize;
                        if WmSpawnedActor::at(gate).unk_200() != 0 {
                            let child = abi_call5!(
                                0x800F_2A00,
                                0x2A7,
                                spawned,
                                flags | 0x20000,
                                DBaseActor::at(spawned as usize).pos().addr,
                                0
                            );
                            WmSpawnedActor::at(child as usize).set_unk_184(index);
                        }
                    }
                    if *record != 0 {
                        WmWordCell::at(
                            record_ptr
                                + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0
                                + NODE_FLAGS,
                        )
                        .set_value(
                            WmWordCell::at(
                                record_ptr
                                    + RecDaWmMapCreateMapActorsRecordPtr::OFFSET_UNK_0
                                    + NODE_FLAGS,
                            )
                            .value()
                                & !NODE_FLAG_PENDING,
                        );
                    }
                    handled = true;
                }
            }
            if !handled {
                if owner_ptr == 0 {
                    abi_call2!(crate::platform::rel(0x8077_4A60), this, record_addr);
                } else {
                    let sub_offset = WmWordCell::at(
                        owner_ptr + RecDaWmMapCreateMapActorsOwnerPtr::OFFSET_UNK_0 + NODE_NAME,
                    )
                    .value();
                    let sub = if sub_offset != 0 {
                        owner_ptr + sub_offset as usize
                    } else {
                        0
                    };
                    let variant =
                        abi_call2!(D_CSV_DATA_GET_INDEX_FROM_POINT_NAME, table, sub) as i32;
                    if variant < 0 {
                        abi_call2!(crate::platform::rel(0x8077_4A60), this, record_addr);
                    } else {
                        spawned = abi_call3!(
                            crate::platform::rel(0x8077_4880),
                            this,
                            record_addr,
                            variant as u32
                        );
                    }
                }
            }
        }
        if spawned != 0 {
            WmSpawnedActor::at(spawned as usize).set_unk_184(index);
        }
        index = index.wrapping_add(1);
    }
    if abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x2A7, 0) == 0 {
        // `addi r5,r1,0x10`: 0x800F29F0 keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(0x10, [0u32; 3]);
        position[0] = platform::read_u32(DEFAULT_VEC);
        position[1] = GlobDefaultVec::at(DEFAULT_VEC).unk_4();
        position[2] = GlobDefaultVec::at(DEFAULT_VEC).unk_8();
        let spawn = abi_call4!(0x800F_29F0, 0x2A7, 0x30000, position.as_ptr() as u32, 0);
        WmSpawnedActor::at(spawn as usize).set_unk_184(0);
    }
    let mode = map.world_index();
    match mode {
        1 | 3 => {
            abi_call5!(0x800F_2A00, 0x29C, this, 0, 0, 0);
        }
        6 => {
            let mut i = 0u32;
            while i < 3 {
                abi_call5!(0x800F_2A00, 0x2A0, this, i, 0, 0);
                i += 1;
            }
            abi_call5!(0x800F_2A00, 0x2A1, this, 0, 0, 0);
            let mut j = 0u32;
            while j < 2 {
                abi_call5!(0x800F_2A00, 0x2A2, this, j, 0, 0);
                j += 1;
            }
        }
        4 => {
            abi_call5!(0x800F_2A00, 0x2AD, this, 0, 0, 0);
            // observed: `+0x3388` is loaded again for each of the three calls
            // (0x807746BC, 0x807746D0, 0x807746E8).
            if abi_call1!(D_WM_LIB_IS_FINAL_COURSE_FOR_WORLD_CLEARED, map.world_index()) == 0 {
                abi_call5!(
                    0x800F_2A00,
                    0x270,
                    this,
                    0,
                    body.pos().addr,
                    body.angle().addr
                );
            } else {
                abi_call3!(D_INFO_SET_IBARA_NOW, platform::read_u32(G_DINFO), map.world_index(), 0);
                abi_call3!(D_INFO_SET_IBARA_OLD, platform::read_u32(G_DINFO), map.world_index(), 0);
            }
        }
        5 => {
            abi_call5!(0x800F_2A00, 0x2A2, this, 3, 0, 0);
        }
        _ => {}
    }
    abi_call1!(crate::platform::rel(0x8076_1510), 0);
}

/// Runs one step of the route-opening sequence and returns 1 once it has finished.
///
/// The object's `+0x6C444` word is a 16-entry state machine. State `0` walks the
/// zone list until the current zone index reports a pending spawn; states `3`,
/// `4`, `5`, `7`, `8`, `9`, `12` and `13` push the current zone record into the
/// sound engine through the manager at `[0x8042_A1A0]+0x29C`, whose vtable sits
/// at `+4` (slots `+0x10` position pair, `+0x14` position triple, `+0x18`
/// progress ratio, `+0x1C` start, `+0x20` stop). States `8`, `9` and `7` advance
/// `+0x3224` until `0x80775660` accepts the next zone record.
///
/// # Original
/// - Ghidra: `FUN_80773210` at `0x80773210` (2096 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773210_FUN_80773210.c`
/// - Dispatch: jump table `0x8081_70A4[0..16]`; entries `6`, `10` and `14`
///   point at the epilogue (`0x80773A18`), every other entry at the case body
///   listed below. `0x80773200` is the four-byte thunk into this body.
///
/// # Arguments
/// * `this` - course object: zone count `+0x3220`, zone index `+0x3224`, zone
///   record table `+0x3180` (stride 10), sound-slot index `+0x338C`
///   (slot `+0x1A0` with stride `0xBF8`, id table `+0x3394` with stride
///   `0x16518`), state `+0x6C444`, previous state `+0x6C448`, counter `+0x6C44C`.
///
/// # Returns
/// `1` when the script finished (state `15` settles, or state `0` ran out of
/// zones), otherwise `0` for every other step and for unknown states.
///
/// # Side effects
/// Writes the three state words, advances `+0x3224`, fills three-word position
/// buffers on the stack through [`write_route_start_position_80773bb0`]/[`write_route_end_position_80773ca0`]/
/// [`write_cursor_node_position_80775540`]/[`start_route_animations_for_name_80775190`], and dispatches the sound-manager vtable.
/// Calls `0x800F01B0`, `0x800F0800`, `0x800F0AD0` and `0x800EFE20` with the
/// sound slot and the current zone record.
///
/// # Safety
/// `this` must be a live course object with the sound slot and zone tables
/// initialised; `[0x8042_A1A0]` must point at the sound engine.
///
/// # Confidence
/// high - every case body, jump-table target, state constant and store order
/// was read from the raw words. The `lha` pair at `0x8031_C9B4`/`0x8031_C9B6`
/// is signed, the `2^52` magic at `0x807C_F3B8` is the plain
/// `(f32)(u32)` conversion (`0x807C_F3B4` is `1.2f`), and `0x807C_F390` is
/// `0.0f`. Ghidra's `switchD_80773264_caseD_6` epilogue, its `ldexpf` GQR
/// guards and its `(double)` argument lists were re-checked against the raw
/// words; the sound-manager slots are `+0x10/+0x14/+0x18/+0x1C/+0x20` of the
/// vtable at `[manager+4]`, and `0x800EFE20` takes exactly two integer
/// arguments.
pub unsafe fn run_route_opening_step_80773210(this: usize) -> u32 {
    let map = DaWmMap::at(this);
    let manager = DaWmPlayer::at(platform::read_u32(G_WM_PLAYER) as usize).unk_29c() as usize;
    let demo = WmPlayerUnk29c::at(manager);
    let state = map.unk_6c444();
    match state {
        // Walks the zone list until the zone record reports a pending spawn.
        0 => {
            while forward_to_80773ad0_with_list_a_cursor_name_80773a40(this) == 0 {
                if map.list_a_cursor() == map.list_a_count() - 1 {
                    return 1;
                }
                map.set_list_a_cursor(map.list_a_cursor() + 1);
            }
            map.set_unk_6c448(state);
            map.set_unk_6c444(1);
        }
        // Publishes the initial position pair and advances to the wait state.
        1 => {
            let mut first = crate::platform::GuestLocal::new( [0u32; 4]);
            let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
            crate::platform::in_frame(crate::platform::rel(0x8077_3BB0u32), || write_route_start_position_80773bb0(first.as_mut_ptr() as usize, this));
            crate::platform::in_frame(crate::platform::rel(0x8077_3CA0u32), || write_route_end_position_80773ca0(second.as_mut_ptr() as usize, this));
            abi_call3!(
                crate::platform::rel(0x80C5_6AD0),
                manager as u32,
                first.as_ptr() as u32,
                second.as_ptr() as u32
            );
            map.set_unk_6c448(state);
            map.set_unk_6c444(2);
            map.set_unk_6c44c((0) as i32);
        }
        // Waits for the engine's `+0x74` gate for at least 0x1F frames.
        2 => {
            if demo.unk_74() == 0 {
                if map.unk_6c44c() >= 0x1F {
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(3);
                } else {
                    map.set_unk_6c44c(map.unk_6c44c() + 1);
                }
            }
        }
        // Rejects records of kind 2, then emits the position pair and waits.
        3 => {
            let record = cursor_name(map);
            if crate::platform::in_frame(crate::platform::rel(0x8077_4090u32), || check_route_start_point_type_80774090(this, record)) != 0 {
                return 1;
            }
            let flags = forward_to_80773ad0_with_list_a_cursor_name_80773a40(this);
            let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
            let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
            if flags & 1 != 0 {
                crate::platform::in_frame(crate::platform::rel(0x8077_3BB0u32), || write_route_start_position_80773bb0(first.as_mut_ptr() as usize, this));
                crate::platform::in_frame(crate::platform::rel(0x8077_3CA0u32), || write_route_end_position_80773ca0(second.as_mut_ptr() as usize, this));
            } else {
                crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || write_cursor_node_position_80775540(first.as_mut_ptr() as usize, this));
                crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || write_cursor_node_position_80775540(second.as_mut_ptr() as usize, this));
            }
            let slot = WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_10() as usize;
            abi_call4!(
                slot,
                manager as u32,
                1,
                first.as_ptr() as u32,
                second.as_ptr() as u32
            );
            map.set_unk_6c448(state);
            map.set_unk_6c444(5);
        }
        // Second position-pair publication; the `+0x74` gate flips to state 5.
        4 => {
            if demo.unk_74() == 0 {
                let flags = forward_to_80773ad0_with_list_a_cursor_name_80773a40(this);
                let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
                let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
                if flags & 1 != 0 {
                    crate::platform::in_frame(crate::platform::rel(0x8077_3BB0u32), || write_route_start_position_80773bb0(first.as_mut_ptr() as usize, this));
                    crate::platform::in_frame(crate::platform::rel(0x8077_3CA0u32), || write_route_end_position_80773ca0(second.as_mut_ptr() as usize, this));
                } else {
                    crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || write_cursor_node_position_80775540(first.as_mut_ptr() as usize, this));
                    crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || write_cursor_node_position_80775540(second.as_mut_ptr() as usize, this));
                }
                let slot =
                    WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_10() as usize;
                abi_call4!(
                    slot,
                    manager as u32,
                    0,
                    first.as_ptr() as u32,
                    second.as_ptr() as u32
                );
                map.set_unk_6c448(state);
                map.set_unk_6c444(5);
            } else if map.unk_6c448() == 7 {
                // 0x807C_F3B4 = 1.2f; 0x8031_C9B2 is the engine's u8 frame scale.
                let ratio = 1.2f32 / (platform::read_u8(0x8031_C9B2) as f32);
                let slot = WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_18()
                    as usize;
                call_f32_u32(slot, ratio, manager as u32);
            }
        }
        // Starts the sound, then branches on the four low query bits.
        5 => {
            if demo.unk_74() == 0 {
                let flags = forward_to_80773ad0_with_list_a_cursor_name_80773a40(this);
                crate::platform::in_frame(crate::platform::rel(0x8077_5190u32), || start_route_animations_for_name_80775190(this));
                if flags & 1 != 0 {
                    let id = crate::platform::in_frame(crate::platform::rel(0x8077_3A60u32), || get_route_end_point_index_80773a60(this)) as i32;
                    if id >= 0 {
                        let table = cur_csv(map);
                        if abi_call3!(0x800F_57A0, table, id as u32, 0x80000) != 0 {
                            abi_call3!(crate::platform::rel(0x80C5_6270), manager as u32, 8, 1);
                        }
                    }
                    let zeros = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    let slot_base =
                        cur_model(map);
                    let record = cursor_name(map);
                    abi_call2!(0x800E_FE20, slot_base, record);
                    let slot =
                        WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_14()
                            as usize;
                    abi_call2!(slot, manager as u32, zeros.as_ptr() as u32);
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(7);
                } else if flags & 2 != 0 {
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(8);
                } else if flags & 4 != 0 {
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(9);
                } else if flags & 8 != 0 {
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(10);
                }
            }
        }
        // Live progress: publishes the ratio and advances on completion.
        7 => {
            let ratio = 1.2f32 / (platform::read_u8(0x8031_C9B2) as f32);
            let slot_base = cur_model(map);
            let record = cursor_name(map);
            abi_call2!(0x800E_FE20, slot_base, record);
            let slot =
                WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_18() as usize;
            call_f32_u32(slot, ratio, manager as u32);
            if call_f32_u32x2(0x800F_01B0, ratio, slot_base as u32, record as u32) != 0 {
                if map.list_a_cursor() == map.list_a_count() - 1 {
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(0xB);
                } else {
                    loop {
                        map.set_list_a_cursor(map.list_a_cursor() + 1);
                        if crate::platform::in_frame(crate::platform::rel(0x8077_5660u32), || check_cursor_name_has_anim_80775660(this)) != 0 {
                            map.set_unk_6c448(state);
                            map.set_unk_6c444(4);
                            break;
                        }
                        if map.list_a_cursor()
                            == map.list_a_count() - 1
                        {
                            map.set_unk_6c448(state);
                            map.set_unk_6c444(0xB);
                            break;
                        }
                    }
                }
            }
        }
        // Zone-record step through 0x800F0800.
        8 => {
            let slot_base = cur_model(map);
            let record = cursor_name(map);
            if crate::platform::in_frame(0x800F_0800, || crate::engine::dsys::play_anim_se_check_stop_800f0800(slot_base, record)) != 0 {
                if map.list_a_cursor() == map.list_a_count() - 1 {
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(0xB);
                } else {
                    loop {
                        map.set_list_a_cursor(map.list_a_cursor() + 1);
                        if crate::platform::in_frame(crate::platform::rel(0x8077_5660u32), || check_cursor_name_has_anim_80775660(this)) != 0 {
                            map.set_unk_6c448(state);
                            map.set_unk_6c444(4);
                            break;
                        }
                        if map.list_a_cursor()
                            == map.list_a_count() - 1
                        {
                            map.set_unk_6c448(state);
                            map.set_unk_6c444(0xB);
                            break;
                        }
                    }
                }
            }
        }
        // Zone-record step through 0x800F0AD0.
        9 => {
            let slot_base = cur_model(map);
            let record = cursor_name(map);
            if abi_call2!(D_WM_MAP_MODEL_IS_STOP_CLR_ANM, slot_base, record) != 0 {
                if map.list_a_cursor() == map.list_a_count() - 1 {
                    map.set_unk_6c448(state);
                    map.set_unk_6c444(0xB);
                } else {
                    loop {
                        map.set_list_a_cursor(map.list_a_cursor() + 1);
                        if crate::platform::in_frame(crate::platform::rel(0x8077_5660u32), || check_cursor_name_has_anim_80775660(this)) != 0 {
                            map.set_unk_6c448(state);
                            map.set_unk_6c444(4);
                            break;
                        }
                        if map.list_a_cursor()
                            == map.list_a_count() - 1
                        {
                            map.set_unk_6c448(state);
                            map.set_unk_6c444(0xB);
                            break;
                        }
                    }
                }
            }
        }
        // Rewinds the counter and enters the tail wait.
        0xB => {
            map.set_unk_6c44c((0) as i32);
            map.set_unk_6c444(0xC);
        }
        // Tail wait: `0x8031_C9B4` is the frame threshold (signed 16-bit).
        0xC => {
            let threshold = platform::read_u16(0x8031_C9B4) as i16 as i32;
            if threshold < map.unk_6c44c() && crate::platform::in_frame(crate::platform::rel(0x8077_54D0u32), || run_all_course_open_sequences_807754d0()) != 0 {
                map.set_unk_6c44c((0) as i32);
                map.set_unk_6c448(state);
                map.set_unk_6c444(0xD);
            } else if demo.unk_74() == 0 {
                map.set_unk_6c44c(map.unk_6c44c() + 1);
            } else if map.unk_6c448() == 7 {
                let ratio = 1.2f32 / (platform::read_u8(0x8031_C9B2) as f32);
                let slot =
                    WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_18() as usize;
                call_f32_u32(slot, ratio, manager as u32);
            }
        }
        // Stop step: `0x8031_C9B6` is the fade-out threshold (signed 16-bit).
        0xD => {
            let threshold = platform::read_u16(0x8031_C9B6) as i16 as i32;
            if threshold < map.unk_6c44c() {
                let slot = WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_1c()
                    as usize;
                abi_call1!(slot, manager as u32);
                map.set_unk_6c448(state);
                map.set_unk_6c444(0xF);
            }
            map.set_unk_6c44c(map.unk_6c44c() + 1);
        }
        // Final state: report completion once the engine gate is idle.
        0xF => {
            if demo.unk_74() == 0 {
                let slot = WmPlayerUnk29cUnk4::at(demo.unk_4() as usize).unk_20()
                    as usize;
                abi_call1!(slot, manager as u32);
                return 1;
            }
        }
        _ => {}
    }
    0
}


/// Constructs one `dWmMapModel_c` element of the manager's model array.
///
/// # Original
/// - Ghidra: `FUN_807715f0` at `0x807715f0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807715f0_FUN_807715f0.c`
///
/// # Arguments
/// * `this` - one `0xBF8`-byte array element.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Installs vtable `0x8031BBB8`, builds three NW4R sub-objects at `+0x08`,
/// `+0x54`, `+0x7C` and `+0xA8`, rewrites the interface vtables at `+0x48`
/// (`0x807FEF40`), `+0x70` (`0x80329518`) and `+0x9C` (`0x80329578`), and
/// builds a `0x48`-stride, 16-entry callback pool at `+0xC8`. The element
/// pointer table is published at `+0x7DC` (`0x80817330`).
///
/// # Safety
/// `this` must point to a writable `0xBF8`-byte element.
///
/// # Confidence
/// high - every store and every pool argument is literal.
pub unsafe fn construct_map_model_element_807715f0(this: usize) -> usize {
    let model = DWmMapModel::at(this);
    platform::write_u32(this + DWmMapModel::OFFSET_VPTR, 0x8031_BBB8);
    model.set_unk_4(0);
    abi_call1!(MDL_CT, model.model_addr());
    model.set_unk_4c(0);
    model.set_unk_48(0x8032_95D8);
    model.set_unk_50(0);
    abi_call1!(M_ALLOCATOR_CT, model.allocator().addr());
    model.set_unk_70(0x8032_95D8);
    model.set_unk_48(crate::platform::rel(0x807F_EF40));
    model.set_unk_74(0);
    model.set_unk_78(0);
    abi_call1!(M_ALLOCATOR_CT, model.allocator_2().addr());
    model.set_unk_98(0);
    model.set_unk_70(0x8032_9518);
    model.set_unk_9c(0x8032_95D8);
    model.set_unk_a0(0);
    model.set_unk_a4(0);
    abi_call1!(M_ALLOCATOR_CT, model.allocator_3().addr());
    model.set_unk_9c(0x8032_9578);
    model.set_unk_c4(0);
    abi_call5!(
        CONSTRUCT_ARRAY,
        model.anims_addr(),
        crate::platform::rel(0x8077_16F0u32),
        crate::platform::rel(0x8077_1740u32),
        0x48,
        0x10
    );
    model.set_unk_7dc(crate::platform::rel(0x8081_7330));
    this
}

/// Constructs one animation element of a map model.
///
/// # Original
/// - Ghidra: `FUN_807716f0` at `0x807716f0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807716f0_FUN_807716f0.c`
///
/// # Arguments
/// * `this` - one `0x48`-byte slot.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Resets the sub-object at `+0x10` through `0x80168D10` and installs
/// `0x807E3E98` as its vtable.
///
/// # Safety
/// `this` must point to a writable `0x48`-byte slot.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn construct_map_model_anim_807716f0(this: usize) -> usize {
    let fanm = WmMapModelAnim::at(this).fanm_addr();
    abi_call1!(FANM_CT, fanm);
    platform::write_u32(fanm as usize, crate::platform::rel(0x807E_3E98));
    this
}

/// Destroys one animation element of a map model and frees it when asked.
///
/// # Original
/// - Ghidra: `FUN_80771740` at `0x80771740` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771740_FUN_80771740.c`
///
/// # Arguments
/// * `this` - record to tear down.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged (Ghidra returns the pointer for chained teardown).
///
/// # Side effects
/// Calls `0x80168D80(this + 0x10, 0)` when `+0x10` is non-null (the export
/// prints the always-true `this + 0x10 != 0` guard) and frees when `free > 0`.
///
/// # Safety
/// `this` must be null or a live record.
///
/// # Confidence
/// high - both guards, both calls and the return are literal.
pub unsafe fn destroy_map_model_anim_80771740(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: Ghidra prints `this + 0x10 != 0`, which is always true.
        abi_call2!(FANM_DT, WmMapModelAnim::at(this).fanm_addr(), 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Frees an object when asked to.
///
/// # Original
/// - Ghidra: `FUN_807717a0` at `0x807717a0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807717a0_FUN_807717a0.c`
///
/// # Arguments
/// * `this` - slot to release.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Frees `this` when both guards hold.
///
/// # Safety
/// `this` must be null or a live slot.
///
/// # Confidence
/// high - the two guards and the free call are literal.
pub unsafe fn free_object_if_requested_807717a0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Returns 1 when the current map model has any animation for the cursor's name.
///
/// # Original
/// - Ghidra: `FUN_80775660` at `0x80775660` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775660_FUN_80775660.c`
///
/// # Arguments
/// * `this` - map manager: slot index at `+0x338C`, id index at `+0x3224`.
///
/// # Returns
/// `1` when at least one query returns non-zero, else `0`.
///
/// # Side effects
/// None beyond the queries.
///
/// # Safety
/// `this` must be a live map manager.
///
/// # Confidence
/// high - four short-circuited queries and the boolean result are literal.
pub unsafe fn check_cursor_name_has_anim_80775660(this: usize) -> u32 {
    let map = DaWmMap::at(this);
    let slot = cur_model(map);
    let id = cursor_name(map);
    let hit = abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_COLOR_ANIM, slot, id) != 0
        || abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_CHR_ANIM, slot, id) != 0
        || abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_TEX_SRT_ANIM, slot, id) != 0
        || abi_call2!(D_WM_MAP_MODEL_CHECK_EXIST_MASK_ANIM, slot, id) != 0;
    hit as u32
}

/// Writes the node position named by list A's cursor, or the default vector when there is no animation.
///
/// # Original
/// - Ghidra: `FUN_80775540` at `0x80775540` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775540_FUN_80775540.c`
///
/// # Arguments
/// * `out` - three writable words.
/// * `this` - map manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `0x800F0EC0` result when a query matches, otherwise the
/// `0x80377DC8`/`0x80377DCC`/`0x80377DD0` defaults.
///
/// # Safety
/// `out` must be writable and `this` a live map manager.
///
/// # Confidence
/// high - the three queries, the `0x800F0EC0` output block and the three
/// default words are literal.
pub unsafe fn write_cursor_node_position_80775540(out: usize, this: usize) {
    let map = DaWmMap::at(this);
    // 80775588, 807755B4 and 807755E0 load the map index and the cursor again
    // before each call.
    let slot = || cur_model(map);
    let id = || cursor_name(map);
    let matched = abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_COLOR_ANIM, slot(), id()) != 0
        || abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_CHR_ANIM, slot(), id()) != 0
        || abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_TEX_SRT_ANIM, slot(), id()) != 0;
    if !matched {
        platform::write_u32(out + 4, GlobDefaultVec::at(DEFAULT_VEC).unk_4());
        platform::write_u32(out, platform::read_u32(DEFAULT_VEC));
        platform::write_u32(out + 8, GlobDefaultVec::at(DEFAULT_VEC).unk_8());
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(D_WM_MAP_MODEL_GET_NODE_POS, slot(), id(), position.as_mut_ptr() as u32);
        platform::write_u32(out, position[0]);
        platform::write_u32(out + 4, position[1]);
        platform::write_u32(out + 8, position[2]);
    }
}

/// Returns one of the six link slots of a point.
///
/// # Original
/// - Ghidra: `FUN_80775030` at `0x80775030` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775030_FUN_80775030.c`
///
/// # Arguments
/// - `this`: course object; zone index `+0x338C`, zone tables `+0x5C7F4` with
///   stride `0x3F08`.
/// - `_unused`: the incoming `r4`; `0x800F32F0` uses it as the lookup key
///   (`0x800F3304 cmp cr0,r4,r0`), so it must be forwarded.
/// - `index`: record index.
///
/// # Returns
/// The field word; the base object is not null-checked here.
///
/// # Side effects
/// None.
///
/// # Safety
/// `index` must address a valid record of the table returned by `0x800F32F0`.
///
/// # Confidence
/// medium - the address arithmetic and the load are literal; `0x800F32F0` is
/// an untranslated main.dol accessor named by address only.
pub unsafe fn get_point_link_slot_80775030(this: usize, _unused: usize, index: usize) -> u32 {
    let map = DaWmMap::at(this);
    let table = cur_connect(map);
    // observed 0x80775058: `bl 0x800F32F0` with r4 untouched since entry; the
    // callee compares r4 against each entry's `+0x50`.
    let object = abi_call2!(D_WM_CONNECT_GET_POINT_FROM_INDEX, table, _unused);
    platform::read_u32(DPnt::at(object as usize).unk_30_addr() as usize + index * 4)
}

/// Returns the word at point +0x48, or -1 when the point is missing.
///
/// # Original
/// - Ghidra: `FUN_80775100` at `0x80775100` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775100_FUN_80775100.c`
///
/// # Arguments
/// - `this`: course object.
///
/// # Returns
/// `0xFFFFFFFF` when `0x800F32F0` returns zero, otherwise its `+0x48` word.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be a live course object.
///
/// # Confidence
/// medium - the guard and the load are literal; the accessor is named by
/// address only.
pub unsafe fn get_point_field_48_80775100(this: usize, node: u32) -> u32 {
    let map = DaWmMap::at(this);
    let table = cur_connect(map);
    let object = abi_call2!(D_WM_CONNECT_GET_POINT_FROM_INDEX, table, node) as usize;
    if object == 0 {
        0xFFFF_FFFF
    } else {
        DPnt::at(object).unk_48()
    }
}

/// Returns the word at point +0x50.
///
/// # Original
/// - Ghidra: `FUN_80775150` at `0x80775150` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775150_FUN_80775150.c`
///
/// # Arguments
/// - `this`: course object.
///
/// # Returns
/// The `+0x50` word of the object returned by `0x800F32F0`; there is no null
/// check in the shipped body.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x800F32F0` must return a live zone object for `this`.
///
/// # Confidence
/// medium - the load is literal; the accessor is named by address only.
pub unsafe fn get_point_field_50_80775150(this: usize, node: u32) -> u32 {
    let map = DaWmMap::at(this);
    let table = cur_connect(map);
    let object = abi_call2!(D_WM_CONNECT_GET_POINT_FROM_INDEX, table, node) as usize;
    DPnt::at(object).unk_50()
}

/// Starts the route animations for the cursor's name and its numbered successors, and plays the opening sound.
///
/// Reads the 10-byte record name at `+0x3180 + [+0x3224]*10`, scans its trailing
/// decimal digits, appends the matching camera keys to the track at
/// `+0x1A0 + [+0x338C]*0xBF8`, walks forward while the next names share the same
/// alphabetic prefix, decrements the index, and finally submits effect id `30`
/// at the midpoint of the two route vectors when the name is `"Rstone"`.
///
/// # Original
/// - Ghidra: `FUN_80775190` at `0x80775190` (820 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775190_FUN_80775190.c`
///
/// # Arguments
/// * `this` - world-map route player; camera track `+0x1A0`, record names
///   `+0x3180`, capacity `+0x3220`, index `+0x3224`, mode `+0x338C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x3224`, may create camera keys through the five `0x800F0xxx`
/// helpers, and submits one world-map effect through `0x80105240`.
///
/// # Safety
/// `this` must be a live route player; `0x8042A27C` must hold the effect manager
/// and the record table must contain `[+0x3220]` valid 10-byte names.
///
/// # Confidence
/// medium - every store, index step and call shape is literal and the `strncmp`
/// `n+1` behaviour was read from `0x802E1BD0`; the five camera-track helpers are
/// named by address only.
pub unsafe fn start_route_animations_for_name_80775190(this: usize) {
    let map = DaWmMap::at(this);
    let src = cursor_name(map);
    let original_index = map.list_a_cursor();

    // observed: `0x802DC69C` is `strlen`. The scan keeps the index of the last
    // non-digit character; if the name is all digits it stays at the length.
    let length = abi_call1!(STRLEN, src) as i32;
    let mut prefix_end = length;
    let mut k = length - 1;
    while k >= 0 {
        let character = platform::read_u8(src + k as usize);
        if character.wrapping_sub(0x30) > 9 {
            prefix_end = k;
            break;
        }
        k -= 1;
    }

    // observed: `track = this + [+0x338C] * 0xBF8 + 0x1A0`; the raw words reload
    // both fields at every use, but nothing here writes them.
    let mut handled = false;
    let track = cur_model(map);
    if call_u32x2_f32x2(D_WM_MAP_MODEL_PLAY_EX_MASK_ROUTE_ANIM, track as u32, src as u32, 1.0, 0.0) != 0 {
        // observed: the key already exists; skip straight to the "Rstone" tail.
        handled = true;
    }

    if !handled {
        let mut made = 0i32;
        if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_CHR_ANIM, track, src) != 0 {
            call_u32x2_f32x2(D_WM_MAP_MODEL_SET_RATE_CHR_ANM, track as u32, src as u32, 1.0, -1.0);
            made = 1;
        }
        if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_COLOR_ANIM, track, src) != 0 {
            call_u32x2_f32x2(D_WM_MAP_MODEL_SET_RATE_CLR_ANM, track as u32, src as u32, 1.0, 0.0);
            made += 1;
        }

        if made > 0 {
            let mut i = original_index;
            while i < map.list_a_count() {
                let next = map.list_a_cursor() + 1;
                map.set_list_a_cursor(next);
                let destination = name_addr(map, next as usize);
                // observed: `0x802E1BD0` compares `n` bytes, with `n = prefix_end`
                // the last non-digit character is not compared.
                if abi_call3!(
                    STRNCMP,
                    destination,
                    src,
                    prefix_end as u32
                ) != 0
                {
                    break;
                }
                if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_CHR_ANIM, track, destination) != 0 {
                    call_u32x2_f32x2(
                        D_WM_MAP_MODEL_SET_RATE_CHR_ANM,
                        track as u32,
                        destination as u32,
                        1.0,
                        -1.0,
                    );
                }
                if abi_call2!(D_WM_MAP_MODEL_CHECK_ENTRY_COLOR_ANIM, track, destination) != 0 {
                    call_u32x2_f32x2(
                        D_WM_MAP_MODEL_SET_RATE_CLR_ANM,
                        track as u32,
                        destination as u32,
                        1.0,
                        0.0,
                    );
                }
                i += 1;
            }

            // observed: `(u - 1) & (((-u & !u) >> 31) as u32)` is a saturating
            // decrement: `u - 1` when `u > 0`, otherwise `0`.
            let index = map.list_a_cursor();
            map.set_list_a_cursor(if index > 0 { index - 1 } else { 0 });
        }
    }

    let name = cursor_name(map);
    if abi_call3!(STRNCMP, name, crate::platform::rel(STR_RSTONE), 6u32) == 0 {
        return;
    }

    // observed: 0x80775408 - midpoint of the route vector (`0x80773BB0`) and the
    // camera/angle vector (`0x80773CA0`), scaled by `[0x807CF458] = 0.5`.
    let mut route = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut camera = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(crate::platform::rel(0x8077_3BB0), route.as_mut_ptr() as u32, this);
    abi_call2!(crate::platform::rel(0x8077_3CA0), camera.as_mut_ptr() as u32, this);
    let half = platform::read_f32(crate::platform::rel(0x807C_F458));
    let mid = crate::platform::GuestLocal::new( [
        (route[0] + camera[0]) * half,
        (route[1] + camera[1]) * half,
        (route[2] + camera[2]) * half,
    ]);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_SOUND,
        platform::read_u32(G_WM_SE_MNG),
        30u32,
        mid.as_ptr() as u32,
        1u32
    );
}

/// Advances the pop-in blend and returns 1 once it has converged.
///
/// The object tracks a three-float pop vector (`+0x6C4F0..+0x6C4F8`) and a
/// matching delta (`+0x6C4FC..+0x6C504`). State `0` seeds both from `0.01` and
/// arms a 380-frame wait; state `1` spawns actor `670` (the world-map object
/// table's `"cobKoopaCastle"`), submits world-map effect `98` at its position
/// and holds for 20 frames; state `2` ramps the delta by `1.0 / 20` per frame;
/// state `3` decays it by `(1.0 - 1.0) / 20` per frame and moves to state `5`;
/// state `5` reports `1` once the pop vector is within `0.1` of the delta.
/// Every arm then blends the vector toward the delta at `0.9`/`0.1`.
///
/// # Original
/// - Ghidra: `FUN_80775d00` at `0x80775D00` (708 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775d00_FUN_80775d00.c`
///
/// # Arguments
/// * `this` - world-map manager; state word `+0x6C508`, countdown `+0x6C44C`,
///   pop vector `+0x6C4F0`, delta `+0x6C4FC`.
///
/// # Returns
/// `0` while the pop animates and `1` on the frame the settle test passes.
/// Every state other than `5` returns `0`.
///
/// # Side effects
/// Spawns actor `670` through `0x80162D50`, submits effect `98` through the
/// effect manager at `0x8042A27C`, and writes the countdown, state and vector.
///
/// # Safety
/// `this` must be the live world-map manager with the `+0x6C44C..+0x6C508`
/// window mapped; the state-1 arm dereferences the actor pointer returned by
/// `0x80162D50`.
///
/// # Confidence
/// high - the five arms, the six seed stores, both timing-table reads, the two
/// magic-multiply conversions and the final blend are literal in the words at
/// `0x80775D00..0x80775FC0`. Only the `"cobKoopaCastle"` label for id `670`
/// comes from the object table at `0x80817010` rather than the body.
pub unsafe fn advance_pop_in_blend_80775d00(this: usize) -> u32 {
    let map = DaWmMap::at(this);
    let mut result = 0u32;
    let state = map.unk_6c508();
    if state == 0 {
        // observed: one `lfs` result stored to all six words.
        let k = platform::read_f32(crate::platform::rel(0x807C_F45C)); // 0.01
        map.unk_6c4f0().set_x(k);
        map.unk_6c4f0().set_y(k);
        map.unk_6c4f0().set_z(k);
        map.unk_6c4fc().set_x(k);
        map.unk_6c4fc().set_y(k);
        map.unk_6c4fc().set_z(k);
        // `lha` of the timing table's `+0x54` short (380).
        map.set_unk_6c44c(GlobWmPopTiming::at(WM_POP_TIMING).unk_54() as i16 as i32);
        map.set_unk_6c508(1);
    } else if state == 1 {
        let timer = map.unk_6c44c();
        if timer > 0 {
            map.set_unk_6c44c(timer - 1);
        } else {
            // 670 = "cobKoopaCastle" in the world-map object table.
            let actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 670, 0) as usize;
            let pos = DBaseActor::at(actor).pos();
            let p = crate::platform::GuestLocal::new([pos.x(), pos.y(), pos.z()]);
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(G_WM_SE_MNG),
                98,
                (p.as_ptr() as *const [f32; 3]) as usize,
                1
            );
            map.set_unk_6c44c(GlobWmPopTiming::at(WM_POP_TIMING).unk_56() as i16 as i32);
            map.set_unk_6c508(2);
        }
    } else if state == 2 {
        let timer = map.unk_6c44c();
        if timer > 0 {
            map.set_unk_6c44c(timer - 1);
            // 1.0 / (short)20 - the short is converted through the u32->f64
            // magic pair at `0x807CF468`.
            let step = GlobWmPopTiming::at(WM_POP_TIMING).unk_5c()
                / (GlobWmPopTiming::at(WM_POP_TIMING).unk_56() as i16 as f32);
            let v = map.unk_6c4fc().x() + step;
            map.unk_6c4fc().set_x(v);
            map.unk_6c4fc().set_z(v);
            map.unk_6c4fc().set_y(v);
        } else {
            map.set_unk_6c44c(GlobWmPopTiming::at(WM_POP_TIMING).unk_58() as i16 as i32);
            map.set_unk_6c508(3);
        }
    } else if state == 3 {
        let timer = map.unk_6c44c();
        if timer > 0 {
            map.set_unk_6c44c(timer - 1);
            // Both numerators are 1.0, so `d` is 0.0 on the shipped table.
            let d = (GlobWmPopTiming::at(WM_POP_TIMING).unk_5c()
                - GlobWmPopTiming::at(WM_POP_TIMING).unk_60())
                / (GlobWmPopTiming::at(WM_POP_TIMING).unk_58() as i16 as f32);
            let v = map.unk_6c4fc().x() - d;
            map.unk_6c4fc().set_x(v);
            map.unk_6c4fc().set_z(v);
            map.unk_6c4fc().set_y(v);
        } else {
            map.set_unk_6c508(5);
        }
    } else if state == 5 {
        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, map.unk_6c4f0().addr, map.unk_6c4fc().addr);
        let len = f32_of_f32(0x802B_E470, squared);
        if len < platform::read_f32(crate::platform::rel(BLEND_TAKE)) {
            result = 1;
        }
    }

    // Common tail: blend the pop vector toward the delta.
    let kp = platform::read_f32(crate::platform::rel(BLEND_KEEP));
    let kd = platform::read_f32(crate::platform::rel(BLEND_TAKE));
    let px = map.unk_6c4f0().x() * kp + map.unk_6c4fc().x() * kd;
    let py = map.unk_6c4f0().y() * kp + map.unk_6c4fc().y() * kd;
    let pz = map.unk_6c4f0().z() * kp + map.unk_6c4fc().z() * kd;
    // observed: the binary stores y, then x, then z.
    map.unk_6c4f0().set_y(py);
    map.unk_6c4f0().set_x(px);
    map.unk_6c4f0().set_z(pz);
    result
}

/// Shows or hides up to thirty listed model nodes by view clipping.
///
/// # Original
/// - Ghidra: `FUN_80775bb0` at `0x80775BB0` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775bb0_FUN_80775bb0.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: the head `bl` target
///   is `0x802DCD68` (`_savegpr`) and the tail `bl` is `0x802DCDB4`
///   (`_restgpr`); the loop bound is `cmpi cr0,26,r26,30` + `bc 12,0` and the
///   early exit is `cmpi cr0,4,r4,0` + `bc 12,0` (id `< 0`).
///
/// # Arguments
/// * `this` - live actor; clip ids `+0x6C470 + i * 4`, position record
///   `+0x6C460..+0x6C46C`, indices `+0x3388`/`+0x338C`, part block
///   `this + [+0x338C] * 0xBF8 + 0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each slot, reads the position with `0x801006C0`, copies the walk-table
/// float `0x8031CA18 + [+0x3388] * 0xF0 + i * 8` into `+0x6C46C`, resolves the
/// part handle with `0x80168400` and its clip with `0x8023B2A0`, tests the
/// collision sphere set `0x800FE040`, and on a hit starts (`1`) or stops (`0`)
/// the clip through `0x800DFF30` with argument `1`.
///
/// # Safety
/// `this` must be live, `[0x8042A284]` must point at the collision manager and
/// the main.dol table at `0x8031CA18` must be readable.
///
/// # Confidence
/// high - the loop, both break conditions, the `0xBF8`/`0xF0`/`0x68` arithmetic
/// and every call target come from the raw words; only the meaning of
/// `0x800DFF30`'s four arguments is read off the branches.
pub unsafe fn update_node_visibility_by_clip_80775bb0(this: usize) {
    let map = DaWmMap::at(this);
    let collision = WmViewClipOwner::at(platform::read_u32(G_WM_A284) as usize);
    let mut sample = crate::platform::GuestLocal::<[u32; 1]>::new( [0]);
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);

    for slot in 0..30usize {
        let id = platform::read_i32(map.unk_6c470_addr() as usize + slot * 4);
        if id < 0 {
            break;
        }

        abi_call3!(
            DA_WM_MAP_GET_NODE_POS_BY_INDEX,
            this,
            id as u32,
            position.as_mut_ptr() as u32
        );
        map.unk_6c460().set_x(position[0]);
        map.unk_6c460().set_y(position[1]);
        map.unk_6c460().set_z(position[2]);

        // observed: `lfs f0,0x68(r3)` with
        // r3 = 0x8031C9B0 + slot * 8 + [+0x3388] * 0xF0.
        let table = WM_CLIP_RADII
            + map.world_index() as usize * 0xF0
            + slot * 8;
        map.set_unk_6c46c(platform::read_f32(table));

        let part = DWmMapModel::at(cur_model(map)).model_addr() as usize;
        sample[0] = abi_call1!(BMDL_GET_RES_MDL, part);
        let clip = abi_call2!(RES_MDL_GET_RES_NODE_8023B2A0, sample.as_mut_ptr() as u32, id as u32) as usize;
        let overlap = abi_call2!(
            D_WM_VIEW_CLIP_CHECK_CLIP_SPHERE,
            collision.unk_4f8_addr(),
            map.unk_6c460().addr
        ) != 0;

        if clip != 0 {
            // observed: the id word is re-read from the actor after the two
            // calls above; r5 is 0 when the sphere test missed and 1 on a hit.
            abi_call4!(
                DS_CHR_LIB_SET_NODE_VISIBLE,
                part as u32,
                platform::read_u32(map.unk_6c470_addr() as usize + slot * 4),
                overlap as u32,
                1
            );
        }
    }
}

/// Returns 1 when a route named `needle` belongs to a course exit that has been cleared.
///
/// Walks the `+0x3390` scene blocks at `+0x3394` (stride `0x16518`), and for
/// each of the `0xC0` slots scans both sub-tables (`1` then `0`) with
/// `0x800F5770`/`0x800F5730`. When `0x802E1AB4(needle, element)` reports a
/// match, the slot record is resolved through `0x800F56B0` and its id through
/// `0x800F9530`; an id of `-1` or of the `0x8042CF84` kind counts as armed,
/// otherwise `0x800FAD60`/`0x800FADB0` (per sub-table) is asked. The first armed
/// match returns `1`; the scan otherwise returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80774df0` at `0x80774DF0` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80774df0_FUN_80774df0.c`
///
/// # Arguments
/// * `this` - scene manager; block count `+0x3390`, mode word `+0x3388`,
///   first block `+0x3394`.
/// * `needle` - key compared against every element by `0x802E1AB4`.
///
/// # Returns
/// `1` when a matching element is armed, `0` otherwise.
///
/// # Side effects
/// Clears the `0x8042A040` manager state through `0x800E0380` before the scan;
/// no actor writes.
///
/// # Safety
/// `this` must be live and `0x8042A040`/`0x8042CF84` mapped.
///
/// # Confidence
/// medium - every offset, bound, sub-table selector and call target is literal;
/// the roles of `0x802E1AB4` (key compare), `0x800F9530` (id read) and the two
/// `0x800FAD*` predicates are `// inferred:` from their sibling uses in
/// [`update_route_node_flag_8079a930`] and `0x80774BD0`. The `0x800F9530` argument is the return
/// register of the preceding `0x800F56B0`, which Ghidra drops.
pub unsafe fn check_route_belongs_to_cleared_exit_80774df0(this: usize, needle: u32) -> u32 {
    let map = DaWmMap::at(this);
    abi_call2!(D_SAVE_MNG_GET_SAVE_GAME, platform::read_u32(G_SAVE_MNG), 0xFFFF_FFFF);
    // observed: 0x8042CF84 is the per-save "own" kind the id is compared with.
    let own_kind = platform::read_u32(G_UNK_8042CF84);
    let stages = map.unk_3390();

    let mut stage = 0i32;
    while stage < stages {
        let list = csv_addr(map, stage as usize);

        let mut unit = 0i32;
        while unit < 0xC0 {
            // observed: the two passes differ only in the sub-table selector and
            // in the armed predicate (0x800FAD60 / 0x800FADB0).
            let mut i = 0i32;
            let count = abi_call3!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, list as u32, 1u32, unit as u32) as i32;
            while i < count {
                let element = abi_call4!(
                    D_CSV_DATA_GET_OPEN_ROUTE_NAME,
                    list as u32,
                    1u32,
                    unit as u32,
                    i as u32
                );
                if abi_call2!(STRCMP, needle, element) == 0 {
                    let record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, list as u32, unit as u32);
                    let id = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, record);
                    let armed = if id == 0xFFFF_FFFF || id == own_kind {
                        1
                    } else {
                        abi_call2!(D_WM_LIB_IS_COURSE_OMOTE_CLEAR, map.world_index(), id)
                    };
                    if armed != 0 {
                        return 1;
                    }
                }
                i += 1;
            }

            let mut i = 0i32;
            let count = abi_call3!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, list as u32, 0u32, unit as u32) as i32;
            while i < count {
                let element = abi_call4!(
                    D_CSV_DATA_GET_OPEN_ROUTE_NAME,
                    list as u32,
                    0u32,
                    unit as u32,
                    i as u32
                );
                if abi_call2!(STRCMP, needle, element) == 0 {
                    let record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, list as u32, unit as u32);
                    let id = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, record);
                    let armed = if id == 0xFFFF_FFFF || id == own_kind {
                        1
                    } else {
                        abi_call2!(D_WM_LIB_IS_COURSE_URA_CLEAR, map.world_index(), id)
                    };
                    if armed != 0 {
                        return 1;
                    }
                }
                i += 1;
            }

            unit += 1;
        }

        stage += 1;
    }

    0
}

/// Returns the first link slot of a point that is not -1, else -1.
///
/// # Original
/// - Ghidra: `FUN_80775080` at `0x80775080` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775080_FUN_80775080.c`
///
/// # Arguments
/// * `this` - course object; `+0x338C` selects a zone table, stride `0x3F08`,
///   base `+0x5C7F4`.
///
/// # Returns
/// The first of the six words at `+0x30`, `+0x34`, `+0x38`, `+0x3C`, `+0x40`,
/// `+0x44` that is not `-1`. When all six are `-1` the last one is returned.
///
/// # Side effects
/// Calls `0x800F32F0` to resolve the zone record; no writes.
///
/// # Safety
/// `this` must be live, `+0x338C` a valid table index and the result of
/// `0x800F32F0` a readable record.
///
/// # Confidence
/// medium - the address arithmetic, the six loads and the `-1` comparisons are
/// literal; `0x800F32F0` is an untranslated main.dol accessor named by address
/// only, matching the shape of [`get_point_link_slot_80775030`].
pub unsafe fn get_first_valid_link_80775080(this: usize, node: u32) -> i32 {
    let map = DaWmMap::at(this);
    let table = cur_connect(map);
    let object = abi_call2!(D_WM_CONNECT_GET_POINT_FROM_INDEX, table, node) as usize;
    let links = DPnt::at(object).unk_30_addr() as usize;
    let mut value = platform::read_i32(links);
    for slot in 1..6 {
        if value == -1 {
            value = RecGetFirstValidLink80775080Links::at(links).unk_0(slot);
        }
    }
    value
}

/// Returns 1 when every course-point actor passes the test at 0x80761310.
///
/// # Original
/// - Ghidra: `FUN_807754D0` at `0x807754D0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807754d0_FUN_807754d0.c`
///
/// # Arguments
/// None; the scan uses the shared actor registry.
///
/// # Returns
/// `1` when every registry slot of type `0x27E` is empty or yields a nonzero
/// [`run_course_open_sequence_80761310`] result, `0` when any occupied slot yields zero.
///
/// # Side effects
/// Up to 192 `0x800F9BE0` registry probes and up to 192 calls to the door/cue
/// state machine `0x80761310`, which may spawn effects and play a sound cue.
///
/// # Safety
/// The actor registry must be initialised; each returned actor must be live.
///
/// # Confidence
/// high - the loop bound `0xC0`, the type `0x27E`, the parity accumulation
/// (`(-x | x)` reduced to a nonzero test) and the forwarded actor argument to
/// `0x80761310` are all literal. Ghidra drops that argument, but the shipped
/// `bl` still holds the probe result in `r3`.
pub unsafe fn run_all_course_open_sequences_807754d0() -> u32 {
    let mut result = 1u32;
    let mut index = 0u32;
    while index < 0xC0 {
        // observed: 0x800F9BE0(type, index) walks the shared actor registry.
        let object = abi_call2!(0x800F_9BE0, 0x27E, index) as usize;
        if object != 0 {
            let alive = crate::platform::in_frame(crate::platform::rel(0x8076_1310u32), || run_course_open_sequence_80761310(object));
            // observed: shipped `neg`/`or`/`rlwinm` pair is a nonzero test.
            result = ((result & alive) != 0) as u32;
        }
        index += 1;
    }
    result
}

/// Returns 1 when the current world and a point index match the two fixed values.
///
/// # Original
/// - Ghidra: `FUN_80775800` at `0x80775800` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775800_FUN_80775800.c`
///
/// # Arguments
/// * `value` - first argument forwarded to `0x801002C0`.
/// * `expected` - value compared with the helper result.
///
/// # Returns
/// `1` when the word at `0x80817050` (shipped value `6`) equals the byte at
/// `0x8042A24D` and `0x801002C0(value, name)` equals `expected`, else `0`.
///
/// # Side effects
/// Calls `0x801002C0`. The second argument is the pointer stored at
/// `0x80817054`, which resolves to `0x80817040`; the bytes there are the
/// NUL-padded label `"F7C0"`.
///
/// # Safety
/// `value` must be acceptable to `0x801002C0` (in practice a scene/record
/// identifier); the global table must be initialised.
///
/// # Confidence
/// medium - both loads, the pointer chain and both comparisons are literal;
/// `0x801002C0` has no Rust body and its comparison role is inferred from the
/// `"F7C0"` bytes at `0x80817040`.
pub unsafe fn check_world_and_point_index_80775800(value: u32, expected: u32) -> u32 {
    if platform::read_u32(crate::platform::rel(0x8081_7050)) == platform::read_u8(G_CURRENT_WORLD) as u32
        && abi_call2!(
            DA_WM_MAP_GET_INDEX,
            value,
            platform::read_u32(crate::platform::rel(0x8081_7054))
        ) == expected
    {
        1
    } else {
        0
    }
}

/// Writes the position of a route's start point.
///
/// # Original
/// - Ghidra: `FUN_80775860` at `0x80775860` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775860_FUN_80775860.c`
///
/// # Arguments
/// * `out` - writable three-float destination.
/// * `source` - record passed to `0x801002F0`/`0x80100270`.
///
/// # Returns
/// Nothing; the C returns `void`.
///
/// # Side effects
/// Calls `0x801002F0(source)` for the element count, `0x80100270` to decode
/// into a 12-byte stack scratch, then writes the three words to `out`, `out+4`
/// and `out+8`.
///
/// # Safety
/// `out` must be four-byte aligned for three floats and `source` must be a
/// readable record of the kind `0x80100270` expects.
///
/// # Confidence
/// high - the scratch layout (`r1+8`..`r1+0x10`), the three `lfs`/`stfs` pairs
/// and the call order are literal; the two helpers are named by address only.
pub unsafe fn write_route_start_point_position_80775860(out: usize, source: u32) {
    let length = abi_call1!(DA_WM_MAP_GET_START_POINT_NAME, source);
    let mut scratch = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        DA_WM_MAP_GET_POS,
        scratch.as_mut_ptr() as u32,
        source,
        length
    );
    platform::write_f32(out, scratch[0]);
    platform::write_f32(out + 4, scratch[1]);
    platform::write_f32(out + 8, scratch[2]);
}

/// Returns the word at +0x4C of one of a point's links, or -1.
///
/// # Original
/// - Ghidra: `FUN_80774fa0` at `0x80774FA0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80774fa0_FUN_80774fa0.c`
/// - Raw words: `lwz r0,0x338c(r3)`, `addis r3,r3,0x6`, `mulli r0,r0,16136`
///   and `addi r3,r3,-14348` build `this + index * 0x3F08 + 0x5C7F4`;
///   `bl 0x800f32f0` resolves the element, `bl 0x800f33c0` is run twice with
///   the same `r4`, and `lwz r3,0x4c(r3)` reads the result.
///
/// # Arguments
/// * `this` - the map manager; `+0x338C` selects one of its four
///   inline arrays.
/// * `_dropped` - present as `r4` in the C signature, unused by the body.
/// * `key` - forwarded to `0x800F33C0` as `r4`.
///
/// # Returns
/// The record's `+0x4C` word, or `0xFFFFFFFF` when either lookup fails.
///
/// # Side effects
/// Two `0x800F33C0` lookups and one `0x800F32F0` element fetch.
///
/// # Safety
/// `this` must be live and `+0x338C` a valid array index.
///
/// # Confidence
/// high - matches the already-translated [`lookup_record_key_80772280`], which uses the same
/// `+0x3F08`/`+0x5C7F4` arithmetic; both failure paths return `-1`.
pub unsafe fn get_point_link_field_4c_80774fa0(this: usize, node: u32, key: u32) -> u32 {
    let map = DaWmMap::at(this);
    let element = cur_connect(map);
    let object = abi_call2!(D_WM_CONNECT_GET_POINT_FROM_INDEX, element, node);
    if object == 0 {
        return 0xFFFF_FFFF;
    }
    if abi_call2!(D_PNT_GET_LINK, object, key) == 0 {
        return 0xFFFF_FFFF;
    }
    let record = abi_call2!(D_PNT_GET_LINK, object, key);
    WmPointLink::at(record as usize).unk_4c()
}

/// Returns 1 when a point has exactly one link, except for W8C0 in world 8.
///
/// # Original
/// - Ghidra: `FUN_80775730` at `0x80775730` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775730_FUN_80775730.c`
///
/// # Arguments
/// * `this` - course object; zone at `+0x338C`.
/// * `_unused` - the incoming `r4` is overwritten before it is read.
/// * `index` - zone-record index passed to `0x800F32F0`.
///
/// # Returns
/// `1` when exactly one of the six queries is non-zero and the area-specific
/// override does not fire, else `0`.
///
/// # Safety
/// `this` must be a live course object and the `0x800F32F0` table live.
///
/// # Confidence
/// high - the six-iteration loop, the `0x3F08`/`0x5C7F4` arithmetic, the
/// area `7` override and the `count == 1` test are literal.
pub unsafe fn check_point_has_single_link_80775730(this: usize, _unused: usize, index: usize) -> u32 {
    let map = DaWmMap::at(this);
    let base = cur_connect(map);
    let table = abi_call2!(D_WM_CONNECT_GET_POINT_FROM_INDEX, base, index);
    let mut count = 0u32;
    for i in 0..6usize {
        if abi_call2!(D_PNT_GET_LINK, table, i) != 0 {
            count += 1;
        }
    }
    if platform::read_u8(G_CURRENT_WORLD) == 7
        && abi_call2!(DA_WM_MAP_GET_INDEX, this, crate::platform::rel(0x8081_7250u32)) == index as u32
    {
        0
    } else if count == 1 {
        1
    } else {
        0
    }
}
