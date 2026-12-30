//! `daPyMng_c`: 56 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8005ef50NoticeArr, ActUnk8005ef50RecordArr, ActUnk80060ab0ActorArr, ActUnkDaPyMngInitStageInfoArr};
use crate::game::layouts::{ActUnkDaPyMngExecuteLastAllTableArr, ActUnkDaPyMngExecuteLastPlayerTableArr, RecW103Countdown80354eb0, RecW103CountdownFlag80354ec0, RecW109GridX802ef2d8, RecW109GridY802ef2e8, RecW210EffectRows80355cb0B, RecW210SlotIds80354e20B, RecW88Block80354e70, RecW88ByteArray80429cac, RecW88CharCounter80354e90, RecW88CharFlags80354e80, RecW88SlotCharId80354e60, RecW88SlotHandles80354e50, RecW88SlotTableA80354e10, RecW88SlotTableB80354e20};
use crate::game::layouts::{ActUnk8005e9a0VtableView, ActUnk8005fa60VtableView};
use crate::game::layouts::{PlUnk8008e3d0, PlUnk8042a008, PlUnk8042a070};
use crate::game::layouts::{DBgParameter, DInfo, DScStage, PlUnk80429fc0, PlUnkRecord3b0};
use crate::game::layouts::{DAcPy, DActor, DBaseActor, DaPlBase, FBase};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005E9A0 - spawn a type-0xE actor and optionally bind a source
// ---------------------------------------------------------------------------

/// Spawns a type `0xE` actor through `0x80064610` and, when a source object is
/// supplied, binds it with `0x8014EA30` and forwards one byte of the source
/// flags to the new actor's virtual slot `+0x270`.
///
/// The second argument is a mode nibble: without a source it is combined with
/// `0x10000`, with a source with bit `0x01000000` of the source's `+0x04` word.
///
/// # Original
/// - Ghidra: `FUN_8005E9A0` at `0x8005E9A0` (184 bytes)
/// - Symbol: `daPyMng_c::createYoshi(mVec3_c&, int, dAcPy_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8005e9a0_FUN_8005e9a0.c`
///
/// # Arguments
/// - `object`: owner passed as the spawn's third argument.
/// - `mode`: low nibble forwarded as the spawn's second argument.
/// - `source`: optional source object; zero selects the `0x10000` spawn form.
///
/// # Returns
/// The spawned actor word, or the spawn's failure value (`0`).
///
/// # Side effects
/// Calls `0x80064610`, and on the source path `0x8014EA30` plus one virtual
/// call with `(handle, (source[+0x04] >> 16) & 0xFF)`.
///
/// # Safety
/// `object` must be accepted by the spawner; a non-zero `source` must be
/// readable at `+0x04` and accepted by `0x8014EA30`.
///
/// # Confidence
/// medium - the arguments and branch are literal, but the export types
/// `0x80064610` as `void`; the returned word is the `r3` its tail call leaves,
/// which the caller does consume.
pub unsafe fn da_py_mng_create_yoshi(object: usize, mode: u32, source: usize) -> i32 {
    let handle;
    if source == 0 {
        handle = platform::call5(
            SPAWN_80064610,
            0xE,
            (mode & 0xF) | 0x1_0000,
            object as u32,
            0,
            0,
        );
    } else {
        let flags = FBase::at(source).params();
        handle = platform::call5(
            SPAWN_80064610,
            0xE,
            (flags & 0x0100_0000) | (mode & 0xF),
            object as u32,
            0,
            0,
        );
        if handle != 0
            && crate::game::worldmap::wm_attach_complete(handle as usize, source, 1) != 0
        {
            let vtable = platform::read_u32(handle as usize + DActor::OFFSET_VPTR) as usize;
            let method = ActUnk8005e9a0VtableView::at(vtable).unk_270() as usize;
            platform::call2(method, handle, (flags >> 0x10) & 0xFF);
        }
    }
    handle as i32
}

// ---------------------------------------------------------------------------
// 0x8005EA60 - power-on reset of the four-slot tables
// ---------------------------------------------------------------------------

/// Puts every spawn-manager table back to its initial state and marks slot `0`
/// present.
///
/// # Original
/// - Ghidra: `FUN_8005EA60` at `0x8005EA60` (164 bytes)
/// - Symbol: `daPyMng_c::initGame()`
/// - Evidence: `work/ghidra/main-gb/export/8005ea60_FUN_8005ea60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes sixteen table words in the export's order, ORs bit `0` into the
/// presence byte [`SDA_SLOT_MASK_80429CA8`], calls [`da_py_mng_set_default_param`], then clears
/// `0x80429CE8` and `0x80429CEC`.
///
/// # Safety
/// All cited BSS/SDA words must be writable.
///
/// # Confidence
/// high - every store is listed in the export, including the interleaved order
/// between `0x80354E70`/`0x80354E80` and the `{0, 1, 3, 2}` character ids.
pub unsafe fn da_py_mng_init_game() {
    platform::write_u32(W88_BLOCK_80354E70, 0);
    platform::write_u32(W88_CHAR_FLAGS_80354E80, 0);
    RecW88Block80354e70::at(W88_BLOCK_80354E70).set_unk_4(0);
    RecW88CharFlags80354e80::at(W88_CHAR_FLAGS_80354E80).set_unk_4(0);
    RecW88Block80354e70::at(W88_BLOCK_80354E70).set_unk_c(0);
    RecW88CharFlags80354e80::at(W88_CHAR_FLAGS_80354E80).set_unk_c(0);

    platform::write_u32(W88_SLOT_HANDLES_80354E50, 0);
    platform::write_u32(W88_SLOT_CHAR_ID_80354E60, 0);
    RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).set_unk_4(0);
    RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).set_unk_4(1);
    RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).set_unk_8(0);
    RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).set_unk_8(3);
    RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).set_unk_c(0);
    RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).set_unk_c(2);

    RecW88Block80354e70::at(W88_BLOCK_80354E70).set_unk_8(0);
    RecW88CharFlags80354e80::at(W88_CHAR_FLAGS_80354E80).set_unk_8(0);

    platform::write_u8(
        SDA_SLOT_MASK_80429CA8,
        platform::read_u8(SDA_SLOT_MASK_80429CA8) | 1,
    );

    da_py_mng_set_default_param();

    platform::write_u32(W88_WORD_80429CE8, 0);
    platform::write_u32(W88_WORD_80429CEC, 0);
}

// ---------------------------------------------------------------------------
// 0x8005ECE0 - clear the id tables and per-character arrays
// ---------------------------------------------------------------------------

/// Clears both four-entry id tables and the per-character counters/aux words of
/// the four characters named by [`W88_SLOT_CHAR_ID_80354E60`].
///
/// # Original
/// - Ghidra: `FUN_8005ECE0` at `0x8005ECE0` (164 bytes)
/// - Symbol: `daPyMng_c::setDefaultParam()`
/// - Evidence: `work/ghidra/main-gb/export/8005ece0_FUN_8005ece0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `0x80354E90[id] = 5` and `0x80354EA0[id] = 0` for ids `0..2`, clears the
/// eight words of `0x80354E10`/`0x80354E20`, repeats the counter/aux clear for
/// id `3`, and clears `0x80429CC0`. Ids are read before any store, so a table
/// holding duplicate ids is cleared twice, as in the export.
///
/// # Safety
/// All cited BSS/SDA words must be writable.
///
/// # Confidence
/// high - the four ids, the `5` initial value, the eight clears and the final
/// store are literal.
pub unsafe fn da_py_mng_set_default_param() {
    let id0 = platform::read_u32(W88_SLOT_CHAR_ID_80354E60) as usize;
    let id1 = RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).unk_4() as usize;
    let id2 = RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).unk_8() as usize;
    let id3 = RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).unk_c() as usize;

    platform::write_u32(W88_CHAR_COUNTER_80354E90 + id0 * 4, 5);
    platform::write_u32(W88_CHAR_AUX_80354EA0 + id0 * 4, 0);
    platform::write_u32(W88_CHAR_COUNTER_80354E90 + id1 * 4, 5);
    platform::write_u32(W88_CHAR_AUX_80354EA0 + id1 * 4, 0);
    platform::write_u32(W88_CHAR_COUNTER_80354E90 + id2 * 4, 5);
    platform::write_u32(W88_CHAR_AUX_80354EA0 + id2 * 4, 0);

    let mut slot = 0usize;
    while slot < 4 {
        RecW88SlotTableA80354e10::at(W88_SLOT_TABLE_A_80354E10).set_arr_0_x4(slot, 0);
        slot += 1;
    }
    let mut slot = 0usize;
    while slot < 4 {
        RecW88SlotTableB80354e20::at(W88_SLOT_TABLE_B_80354E20).set_arr_0_x4(slot, 0);
        slot += 1;
    }

    platform::write_u32(W88_CHAR_COUNTER_80354E90 + id3 * 4, 5);
    platform::write_u32(W88_CHAR_AUX_80354EA0 + id3 * 4, 0);

    platform::write_u32(W88_WORD_80429CC0, 0);
}

// ---------------------------------------------------------------------------
// 0x8005EEE0 - ask the spawner for a slot
// ---------------------------------------------------------------------------

/// Reports whether slot `index` is occupied and, when it is, asks the actor
/// spawner for id `0xD` with the packed slot argument.
///
/// # Original
/// - Ghidra: `FUN_8005EEE0` at `0x8005EEE0` (100 bytes)
/// - Symbol: `daPyMng_c::create(int, mVec3_c*, int, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8005eee0_FUN_8005eee0.c`
///
/// # Arguments
/// - `index`: slot `0..3`; only its low nibble reaches the spawner.
/// - `arg2`: forwarded unchanged as the spawner's third argument.
/// - `arg3`: low byte packed into bits `16..23`.
/// - `arg4`: low bit packed into bit `24`.
///
/// # Returns
/// `1` when the slot handle was non-zero, `0` otherwise.
///
/// # Side effects
/// Calls `0x80064610(0xD, packed, arg2, 0, 0)` when the slot is occupied.
///
/// # Safety
/// The handle table and the spawner must be valid.
///
/// # Confidence
/// high - the null test, the three shifts and the five spawner arguments are
/// literal.
pub unsafe fn da_py_mng_create(index: u32, arg2: u32, arg3: u32, arg4: u32) -> u32 {
    let handle = RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(index as usize);

    if handle != 0 {
        let packed = ((arg4 & 1) << 0x18) | ((arg3 & 0xFF) << 0x10) | (index & 0xF);
        platform::call5(SPAWN_80064610, 0xD, packed, arg2, 0, 0);
    }

    (handle != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x8005F880 - both presence masks carry this bit?
// ---------------------------------------------------------------------------

/// Returns `1` when bit `bit` is set in both the presence byte and the
/// per-character mask word.
///
/// # Original
/// - Ghidra: `FUN_8005F880` at `0x8005F880` (60 bytes)
/// - Symbol: `daPyMng_c::isPlayerPauseEnable(signed char)`
/// - Evidence: `work/ghidra/main-gb/export/8005f880_FUN_8005f880.c`
///
/// # Arguments
/// - `bit`: bit index, normally `0..3`.
///
/// # Returns
/// `1` when both masks carry the bit, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// [`SDA_SLOT_MASK_80429CA8`] and [`MASK_A_80429CD0`] must be readable.
///
/// # Confidence
/// high - the two masks are literal; the export sign-extends the byte for the
/// second shift, which is reproduced.
pub unsafe fn da_py_mng_is_player_pause_enable(bit: u8) -> u32 {
    let present = u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8))
        & 1u32.wrapping_shl(u32::from(bit) & 0x1F);

    // `1 << (int)(char)bit`: the byte is sign-extended before the shift.
    let mask = 1u32.wrapping_shl((bit as i8 as i32 as u32) & 0x1F);

    if present != 0 && platform::read_u32(MASK_A_80429CD0) & mask != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8005F8C0 - stage one resolver id in table A
// ---------------------------------------------------------------------------

/// Stores the word behind `source`, or `0` when `source` is null, in
/// `0x80354E10[index]`.
///
/// # Original
/// - Ghidra: `FUN_8005F8C0` at `0x8005F8C0` (56 bytes)
/// - Symbol: `daPyMng_c::setPlayer(int, dAcPy_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8005f8c0_FUN_8005f8c0.c`
///
/// # Arguments
/// - `index`: table entry `0..3`.
/// - `source`: pointer to the id word, or `0` to clear the entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `index` must stay inside the four-entry table and `source` must be
/// readable when non-zero.
///
/// # Confidence
/// high - the null test, the load and the store are literal.
pub unsafe fn da_py_mng_set_player(index: usize, source: usize) {
    let value = if source == 0 {
        0
    } else {
        FBase::at(source).id()
    };
    RecW88SlotTableA80354e10::at(W88_SLOT_TABLE_A_80354E10).set_arr_0_x4(index, value);
}

// ---------------------------------------------------------------------------
// 0x8005F900 - resolve table A entry
// ---------------------------------------------------------------------------

/// Resolves `0x80354E10[index]` through the actor-id lookup.
///
/// # Original
/// - Ghidra: `FUN_8005F900` at `0x8005F900` (20 bytes)
/// - Symbol: `daPyMng_c::getPlayer(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005f900_FUN_8005f900.c`
///
/// # Arguments
/// - `index`: table entry `0..3`.
///
/// # Returns
/// The actor, or `0` when the lookup fails.
///
/// # Side effects
/// One lookup call.
///
/// # Safety
/// The table entry and the lookup table at `0x80377A70` must be valid.
///
/// # Confidence
/// medium - the export types this wrapper `void`; the lookup's `r3` survives as
/// the result, which [`da_py_mng_get_act_scroll_info`] reads, so the value is returned here.
pub unsafe fn da_py_mng_get_player(index: usize) -> u32 {
    let id = RecW88SlotTableA80354e10::at(W88_SLOT_TABLE_A_80354E10).arr_0_x4(index);
    platform::call1(W88_RESOLVE_80162D00, id)
}

// ---------------------------------------------------------------------------
// 0x8005F920 - presence byte to slot-mode word
// ---------------------------------------------------------------------------

/// Maps the lowest set bit of the presence byte to the mode word at
/// `0x80429CA0`.
///
/// # Original
/// - Ghidra: `FUN_8005F920` at `0x8005F920` (100 bytes)
/// - Symbol: `daPyMng_c::decideCtrlPlrNo()`
/// - Evidence: `work/ghidra/main-gb/export/8005f920_FUN_8005f920.c`
///
/// # Arguments
/// None; the presence byte is [`SDA_SLOT_MASK_80429CA8`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0`, `1`, `2` or `3` to [`W18_MODE_80429CA0`] for bit `0`, `1`, `2` or
/// `3`; leaves it untouched when none of those bits is set.
///
/// # Safety
/// Both SDA words must be readable/writable.
///
/// # Confidence
/// high - the four early-return branches are literal.
pub unsafe fn da_py_mng_decide_ctrl_plr_no() {
    let flags = platform::read_u8(SDA_SLOT_MASK_80429CA8);

    if flags & 1 != 0 {
        platform::write_u32(0x8042_9CA4, 0);
        return;
    }
    if flags & 2 != 0 {
        platform::write_u32(0x8042_9CA4, 1);
        return;
    }
    if flags & 4 != 0 {
        platform::write_u32(0x8042_9CA4, 2);
        return;
    }
    if flags & 8 == 0 {
        return;
    }
    platform::write_u32(0x8042_9CA4, 3);
}

// ---------------------------------------------------------------------------
// 0x8005F990 - insert an id into table B
// ---------------------------------------------------------------------------

/// Stores the word behind `source` in the first free entry of
/// `0x80354E20`.
///
/// # Original
/// - Ghidra: `FUN_8005F990` at `0x8005F990` (100 bytes)
/// - Symbol: `daPyMng_c::setYoshi(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8005f990_FUN_8005f990.c`
///
/// # Arguments
/// - `source`: pointer to the id word; `0` is rejected.
///
/// # Returns
/// `1` when an entry was claimed, `0` when the table is full or `source` is
/// null.
///
/// # Side effects
/// One store on success.
///
/// # Safety
/// `source` must be readable; the table is four words of BSS.
///
/// # Confidence
/// high - the null guard, the four-step scan and the `1`/`0` results are
/// literal.
pub unsafe fn da_py_mng_set_yoshi(source: usize) -> u32 {
    if source == 0 {
        return 0;
    }

    let mut slot = 0usize;
    while slot < 4 {
        let entry = W88_SLOT_TABLE_B_80354E20 + slot * 4;
        if FBase::at(entry as usize).id() == 0 {
            FBase::at(entry as usize).set_id(FBase::at(source).id());
            return 1;
        }
        slot += 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8005FA00 - remove an id from table B
// ---------------------------------------------------------------------------

/// Clears the first entry of `0x80354E20` that matches the word behind
/// `source`.
///
/// # Original
/// - Ghidra: `FUN_8005FA00` at `0x8005FA00` (88 bytes)
/// - Symbol: `daPyMng_c::releaseYoshi(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8005fa00_FUN_8005fa00.c`
///
/// # Arguments
/// - `source`: pointer to the id word; `0` is ignored.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one store of `0`.
///
/// # Safety
/// `source` must be readable when non-zero.
///
/// # Confidence
/// high - the compare, the clear and the early return are literal.
pub unsafe fn da_py_mng_release_yoshi(source: usize) {
    if source == 0 {
        return;
    }

    let id = FBase::at(source).id();
    let mut slot = 0usize;
    while slot < 4 {
        let entry = W88_SLOT_TABLE_B_80354E20 + slot * 4;
        if FBase::at(entry as usize).id() == id {
            FBase::at(entry as usize).set_id(0);
            return;
        }
        slot += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8005FA60 - find a table B actor by its name byte
// ---------------------------------------------------------------------------

/// Scans table B for an actor whose class-name pointer starts with `id`.
///
/// # Original
/// - Ghidra: `FUN_8005FA60` at `0x8005FA60` (156 bytes)
/// - Symbol: `daPyMng_c::getYoshi(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005fa60_FUN_8005fa60.c`
///
/// # Arguments
/// - `id`: first byte of the actor's name.
///
/// # Returns
/// The matching actor, or `0`.
///
/// # Side effects
/// Up to four lookups and four virtual name calls.
///
/// # Safety
/// Every resolved actor must be valid; the vtable at `actor + 0x60`, slot
/// `+0x6C`, must return a readable name pointer.
///
/// # Confidence
/// medium - the loop, the table and the name compare are literal; the virtual
/// call prints no argument, and the actor is forwarded in `r3` because that is
/// the only live value at the call.
pub unsafe fn da_py_mng_get_yoshi(id: u8) -> usize {
    let mut slot = 0usize;
    while slot < 4 {
        let entry = RecW88SlotTableB80354e20::at(W88_SLOT_TABLE_B_80354E20).arr_0_x4(slot);
        let actor = platform::call1(W88_RESOLVE_80162D00, entry) as usize;

        if actor != 0 {
            let vtable = platform::read_u32(actor + DAcPy::OFFSET_VPTR) as usize;
            let method = ActUnk8005fa60VtableView::at(vtable).unk_6c() as usize;
            let name = platform::call1(method, actor as u32) as usize;
            if platform::read_u8(name) == id {
                return actor;
            }
        }
        slot += 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8005FB00 - count resolvable table B entries
// ---------------------------------------------------------------------------

/// Counts how many of the four table B ids resolve to an actor.
///
/// # Original
/// - Ghidra: `FUN_8005FB00` at `0x8005FB00` (108 bytes)
/// - Symbol: `daPyMng_c::getYoshiNum()`
/// - Evidence: `work/ghidra/main-gb/export/8005fb00_FUN_8005fb00.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0..4`.
///
/// # Side effects
/// Four lookups.
///
/// # Safety
/// The id table and lookup table must be valid.
///
/// # Confidence
/// high - the unrolled count is literal.
pub unsafe fn da_py_mng_get_yoshi_num() -> u32 {
    let mut count = 0u32;
    let mut slot = 0usize;
    while slot < 4 {
        let entry = RecW88SlotTableB80354e20::at(W88_SLOT_TABLE_B_80354E20).arr_0_x4(slot);
        if platform::call1(W88_RESOLVE_80162D00, entry) != 0 {
            count += 1;
        }
        slot += 1;
    }
    count
}

// ---------------------------------------------------------------------------
// 0x8005FB70 - resolve table B entry
// ---------------------------------------------------------------------------

/// Resolves `0x80354E20[index]` through the actor-id lookup.
///
/// # Original
/// - Ghidra: `FUN_8005FB70` at `0x8005FB70` (20 bytes)
/// - Symbol: `daPyMng_c::getYoshiDirectP(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005fb70_FUN_8005fb70.c`
///
/// # Arguments
/// - `index`: table entry `0..3`.
///
/// # Returns
/// The actor, or `0`.
///
/// # Side effects
/// One lookup call.
///
/// # Safety
/// The table entry and the lookup table must be valid.
///
/// # Confidence
/// medium - the export types the wrapper `void`; the lookup's result is
/// returned so callers can use it, as `0x8005C210` already does through
/// [`W74_SLOT_ALT_8005FB70`].
pub unsafe fn da_py_mng_get_yoshi_direct_p(index: usize) -> usize {
    let id = RecW88SlotTableB80354e20::at(W88_SLOT_TABLE_B_80354E20).arr_0_x4(index);
    platform::call1(W88_RESOLVE_80162D00, id) as usize
}

// ---------------------------------------------------------------------------
// 0x8005FB90 - resolve table A entry and follow the linked actor
// ---------------------------------------------------------------------------

/// Resolves `0x80354E10[index]` and returns its event-flag `0x4B` link when
/// that link exists.
///
/// # Original
/// - Ghidra: `FUN_8005FB90` at `0x8005FB90` (80 bytes)
/// - Symbol: `daPyMng_c::getCtrlPlayer(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005fb90_FUN_8005fb90.c`
///
/// # Arguments
/// - `index`: table entry `0..3`, forwarded to [`da_py_mng_get_player`].
///
/// # Returns
/// The linked actor when `0x80139950` reports one, else the resolved actor, or
/// `0` when the resolution failed.
///
/// # Side effects
/// One lookup and one event-flag test.
///
/// # Safety
/// The id table, the lookup table and every resolved actor must be valid.
///
/// # Confidence
/// medium - the flow is literal; the export prints the two callees with no
/// argument and the index/actor are forwarded in `r3`.
pub unsafe fn da_py_mng_get_ctrl_player(index: usize) -> usize {
    let actor = da_py_mng_get_player(index) as usize;
    if actor == 0 {
        return 0;
    }

    let linked = platform::call1(W88_LINKED_80139950, actor as u32) as usize;
    if linked != 0 {
        linked
    } else {
        actor
    }
}

// ---------------------------------------------------------------------------
// 0x8005FBE0 - per-character mode from the slot's character id
// ---------------------------------------------------------------------------

/// Returns `4` when the character's flag word has bit `8`, else the mode word
/// from the character table.
///
/// # Original
/// - Ghidra: `FUN_8005FBE0` at `0x8005FBE0` (64 bytes)
/// - Symbol: `daPyMng_c::getCourseInPlayerModelType(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8005fbe0_FUN_8005fbe0.c`
///
/// # Arguments
/// - `index`: slot index; only the low byte is used to read the character id.
///
/// # Returns
/// `4` or `0x802EF308[character]`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The two BSS tables and the mode table must be readable.
///
/// # Confidence
/// high - the flag test, the `4` and the table expression are literal.
pub unsafe fn da_py_mng_get_course_in_player_model_type(index: u32) -> u32 {
    let id = platform::read_u32(W88_SLOT_CHAR_ID_80354E60 + (index & 0xFF) as usize * 4) as usize;

    if platform::read_u32(W88_CHAR_FLAGS_80354E80 + id * 4) & 8 != 0 {
        return 4;
    }
    platform::read_u32(W88_CHAR_MODE_802EF308 + id * 4)
}

// ---------------------------------------------------------------------------
// 0x8005FC20 - per-index byte + word writer
// ---------------------------------------------------------------------------

/// Stores a byte in the `0x80429CAC` array and a word in the
/// `0x80354E40` table, both indexed by `index`.
///
/// # Original
/// - Ghidra: `FUN_8005FC20` at `0x8005FC20` (28 bytes)
/// - Symbol: `daPyMng_c::setCarryOverYoshiInfo(unsigned char, unsigned char, int)`
/// - Evidence: `work/ghidra/main-gb/export/8005fc20_FUN_8005fc20.c`
///
/// # Arguments
/// - `index`: byte-array index; the word table is indexed by its low byte.
/// - `value`: byte to store.
/// - `word`: word to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two stores.
///
/// # Safety
/// `0x80429CAC + index` and the word table entry must be writable.
///
/// # Confidence
/// high - both stores and the `& 0xFF` on the second index are literal.
pub unsafe fn da_py_mng_set_carry_over_yoshi_info(index: u32, value: u8, word: u32) {
    RecW88ByteArray80429cac::at(W88_BYTE_ARRAY_80429CAC).set_arr_0_x1(index as usize, value);
    platform::write_u32(W88_INDEX_WORDS_80354E40 + (index & 0xFF) as usize * 4, word);
}

// ---------------------------------------------------------------------------
// 0x8005FC40 - per-index byte reader
// ---------------------------------------------------------------------------

/// Reads `0x80429CAC[index]`.
///
/// # Original
/// - Ghidra: `FUN_8005FC40` at `0x8005FC40` (12 bytes)
/// - Symbol: `daPyMng_c::getYoshiColor(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8005fc40_FUN_8005fc40.c`
///
/// # Arguments
/// - `index`: byte-array index, not masked.
///
/// # Returns
/// The stored byte.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80429CAC + index` must be readable.
///
/// # Confidence
/// high - the body is one load.
pub unsafe fn da_py_mng_get_yoshi_color(index: u32) -> u8 {
    RecW88ByteArray80429cac::at(W88_BYTE_ARRAY_80429CAC).arr_0_x1(index as usize)
}

// ---------------------------------------------------------------------------
// 0x8005FC50 - per-index word reader
// ---------------------------------------------------------------------------

/// Reads `0x80354E40[index & 0xFF]`.
///
/// # Original
/// - Ghidra: `FUN_8005FC50` at `0x8005FC50` (20 bytes)
/// - Symbol: `daPyMng_c::getYoshiFruit(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8005fc50_FUN_8005fc50.c`
///
/// # Arguments
/// - `index`: low byte selects the entry.
///
/// # Returns
/// The stored word.
///
/// # Side effects
/// None.
///
/// # Safety
/// The table entry must be readable.
///
/// # Confidence
/// high - the mask and the scaled load are literal.
pub unsafe fn da_py_mng_get_yoshi_fruit(index: u32) -> u32 {
    platform::read_u32(W88_INDEX_WORDS_80354E40 + (index & 0xFF) as usize * 4)
}

// ---------------------------------------------------------------------------
// 0x8005FC70 - mask of slots that are free or not "type 1"
// ---------------------------------------------------------------------------

/// Builds a four-bit mask: bit `i` is set when slot `i` holds a handle and its
/// actor is either missing or not at state `0x153C == 1`.
///
/// # Original
/// - Ghidra: `FUN_8005FC70` at `0x8005FC70` (168 bytes)
/// - Symbol: `daPyMng_c::getActScrollInfo()`
/// - Evidence: `work/ghidra/main-gb/export/8005fc70_FUN_8005fc70.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The mask word `0..0xF`.
///
/// # Side effects
/// Four handle reads, up to four resolutions and four byte reads.
///
/// # Safety
/// Every occupied slot's actor must be valid for the `+0x153C` read.
///
/// # Confidence
/// high - the handle guard, the two set conditions and the shift are literal.
pub unsafe fn da_py_mng_get_act_scroll_info() -> u32 {
    let mut mask = 0u32;
    let mut slot = 0u32;

    while slot < 4 {
        let handle = RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(slot as usize);
        if handle != 0 {
            let actor = da_py_mng_get_player(slot as usize) as usize;
            if actor == 0 {
                mask |= (1u32 << slot) & 0xFF;
            } else if DAcPy::at(actor).unk_153c() != 1 {
                mask |= (1u32 << slot) & 0xFF;
            }
        }
        slot += 1;
    }

    mask
}

// ---------------------------------------------------------------------------
// 0x8005FD20 - count slots that are free or not at state 1
// ---------------------------------------------------------------------------

/// Counts the occupied slots whose actor is missing or whose `+0x153C` byte is
/// not `1`.
///
/// This is the counting twin of [`da_py_mng_get_act_scroll_info`], which builds the same test as
/// a bit mask; neither body filters by the `+0x153C == 1` state beyond that
/// byte.
///
/// # Original
/// - Ghidra: `FUN_8005FD20` at `0x8005FD20` (140 bytes)
/// - Symbol: `daPyMng_c::getScrollNum()`
/// - Evidence: `work/ghidra/main-gb/export/8005fd20_FUN_8005fd20.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The count `0..=4` as an unsigned byte.
///
/// # Side effects
/// Four handle reads, up to four resolutions and up to four byte reads.
///
/// # Safety
/// Every occupied slot's actor must be live for the `+0x153C` read.
///
/// # Confidence
/// high - the loop, the null/`!= 1` test and the count are literal.
pub unsafe fn da_py_mng_get_scroll_num() -> u8 {
    let mut count = 0u8;
    let mut slot = 0u32;
    while slot < 4 {
        let handle = RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(slot as usize);
        if handle != 0 {
            let actor = da_py_mng_get_player(slot as usize) as usize;
            if actor == 0 || DAcPy::at(actor).unk_153c() != 1 {
                count = count.wrapping_add(1);
            }
        }
        slot += 1;
    }
    count
}

// ---------------------------------------------------------------------------
// 0x8005FEB0 - increment the manager counter (capped at four)
// ---------------------------------------------------------------------------

/// Increments the capped counter at `0x80429CA0` while it is below four.
///
/// # Original
/// - Ghidra: `FUN_8005FEB0` at `0x8005FEB0` (24 bytes)
/// - Symbol: `daPyMng_c::addNum()`
/// - Evidence: `work/ghidra/main-gb/export/8005feb0_FUN_8005feb0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes one word.
///
/// # Safety
/// The counter word must be writable.
///
/// # Confidence
/// high - the `> 3` guard and the increment are literal.
pub unsafe fn da_py_mng_add_num_8005feb0() {
    if platform::read_i32(W91_SLOT_COUNT_80429CA0) > 3 {
        return;
    }
    let count = platform::read_i32(W91_SLOT_COUNT_80429CA0);
    platform::write_i32(W91_SLOT_COUNT_80429CA0, count + 1);
}

// ---------------------------------------------------------------------------
// 0x8005FED0 - decrement the manager counter (floor of zero)
// ---------------------------------------------------------------------------

/// Decrements the capped counter at `0x80429CA0` while it is at least one.
///
/// # Original
/// - Ghidra: `FUN_8005FED0` at `0x8005FED0` (24 bytes)
/// - Symbol: `daPyMng_c::decNum()`
/// - Evidence: `work/ghidra/main-gb/export/8005fed0_FUN_8005fed0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes one word.
///
/// # Safety
/// The counter word must be writable.
///
/// # Confidence
/// high - the `< 1` guard and the decrement are literal.
pub unsafe fn da_py_mng_dec_num_8005fed0() {
    if platform::read_i32(W91_SLOT_COUNT_80429CA0) < 1 {
        return;
    }
    let count = platform::read_i32(W91_SLOT_COUNT_80429CA0);
    platform::write_i32(W91_SLOT_COUNT_80429CA0, count - 1);
}

// ---------------------------------------------------------------------------
// 0x8005FEF0 - count occupied slots whose character still has lives
// ---------------------------------------------------------------------------

/// Counts the slots that hold a handle *and* whose character counter at
/// `0x80354E90[id]` is positive.
///
/// The character id is the word at `0x80354E60 + slot * 4`, i.e. the
/// `{0, 1, 3, 2}` map written by [`da_py_mng_init_game`].
///
/// # Original
/// - Ghidra: `FUN_8005FEF0` at `0x8005FEF0` (184 bytes)
/// - Symbol: `daPyMng_c::getNumInGame()`
/// - Evidence: `work/ghidra/main-gb/export/8005fef0_FUN_8005fef0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The count `0..=4`.
///
/// # Side effects
/// Four handle reads and four counter reads.
///
/// # Safety
/// The character id must index inside `0x80354E90`.
///
/// # Confidence
/// high - the four copies of the same test and the `{0,1,3,2}` map are
/// literal.
pub unsafe fn da_py_mng_get_num_in_game() -> i32 {
    let mut count = 0i32;
    let mut slot = 0usize;
    while slot < 4 {
        let handle = RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(slot);
        if handle != 0 {
            let id = RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(slot) as usize;
            if platform::read_i32(W88_CHAR_COUNTER_80354E90 + id * 4) > 0 {
                count += 1;
            }
        }
        slot += 1;
    }
    count
}

// ---------------------------------------------------------------------------
// 0x8005FFB0 - count the occupied slots
// ---------------------------------------------------------------------------

/// Counts the non-zero slot handles.
///
/// # Original
/// - Ghidra: `FUN_8005FFB0` at `0x8005FFB0` (88 bytes)
/// - Symbol: `daPyMng_c::getEntryNum()`
/// - Evidence: `work/ghidra/main-gb/export/8005ffb0_FUN_8005ffb0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The count `0..=4` as an unsigned byte; wave 74's `W74_SLOT_COUNT_8005FFB0`
/// still calls this by address.
///
/// # Side effects
/// Four handle reads.
///
/// # Safety
/// None; the table is a fixed BSS block.
///
/// # Confidence
/// high - four identical `!= 0` increments are literal.
pub unsafe fn da_py_mng_get_entry_num() -> u8 {
    let mut count = 0u8;
    let mut slot = 0usize;
    while slot < 4 {
        if RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(slot) != 0 {
            count = count.wrapping_add(1);
        }
        slot += 1;
    }
    count
}

// ---------------------------------------------------------------------------
// 0x8005ED90 - placement point of one record of a stage area
// ---------------------------------------------------------------------------

/// Resolves the stage-area record for `index`/`slot`, takes its `+0x00`/`+0x02`
/// halfwords as the base X and (negated) Y, then adds the `0xC`-stride nudge
/// selected by the record's `+0x0B` byte.
///
/// A clear bit `0x40` in `+0x10` adds a
/// third X nudge.
///
/// # Original
/// - Ghidra: `FUN_8005ED90` at `0x8005ED90` (220 bytes)
/// - Symbol: `daPyMng_c::getPlayerSetPos(unsigned char, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8005ed90_FUN_8005ed90.c`
///
/// # Arguments
/// - `out`: three-float destination (X, Y, Z).
/// - `index`: area index; the record stride is `0x3B0`.
/// - `slot`: second argument of `0x8008E3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `out` writes, the last one repeated when the flag is clear.
///
/// # Safety
/// The stage table at [`W18_STAGE_TABLE_80429E98`] must hold a live record with
/// a non-zero `+0x2C`, and `out` must be three writable floats.
///
/// # Confidence
/// medium - the halfword conversions (`2^52` magic at `0x8042BA70`), the nudge
/// tables and the order of the writes are literal; the record fields are
/// inferred from this single use.
pub unsafe fn da_py_mng_get_player_set_pos(out: usize, index: u32, slot: u32) {
    let table = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize;
    let entry = table + index as usize * 0x3B0;
    let area = if PlUnkRecord3b0::at(entry as usize).unk_2c() == 0 {
        0
    } else {
        entry
    };
    let record = platform::call2(0x8008_E3D0, area as u32, slot) as usize;

    // observed: `(double)CONCAT44(0x43300000, half) - 2^52` is a plain
    // unsigned-halfword to float conversion.
    let x = u32::from(PlUnk8008e3d0::at(record).unk_0()) as f32;
    let y = -(u32::from(PlUnk8008e3d0::at(record).unk_2()) as f32);

    write_f32(out + 8, W98_PLACEMENT_Z_8042BA68);
    write_f32(out + 4, y);
    write_f32(out, x);

    let flags = PlUnk8008e3d0::at(record).unk_10();
    let nudge = PlUnk8008e3d0::at(record).unk_b() as usize * 0x0C;
    let dx = read_f32(W98_NUDGE_X_802EF188 + nudge);
    let dy = read_f32(W98_NUDGE_Y_802EF18C + nudge);
    let placed_x = x + dx;
    write_f32(out, placed_x);
    write_f32(out + 4, y + dy);
    if flags & 0x40 == 0 {
        write_f32(out, placed_x + read_f32(W98_NUDGE_Z_802EF190 + nudge));
    }
}

// ---------------------------------------------------------------------------
// 0x8005EE90 - type byte of the current area's first record
// ---------------------------------------------------------------------------

/// Resolves the current stage area (its index is the player byte at `+0x120E`),
/// asks `0x8008E3D0` for the record selected by the byte at `+0x1211`, and
/// returns the record's `+0x0B` byte.
///
/// # Original
/// - Ghidra: `FUN_8005EE90` at `0x8005EE90` (80 bytes)
/// - Symbol: `daPyMng_c::getPlayerCreateAction()`
/// - Evidence: `work/ghidra/main-gb/export/8005ee90_FUN_8005ee90.c`
///
/// # Arguments
/// None; the area and selector come from the player array.
///
/// # Returns
/// The record's `+0x0B` byte, or whatever `0x8008E3D0` returns for an empty
/// area (the original does not guard a null record).
///
/// # Side effects
/// Two global reads and one `0x8008E3D0` call.
///
/// # Safety
/// [`PLAYER_ARRAY_8042A1C8`] and [`W18_STAGE_TABLE_80429E98`] must be live and
/// `+0x120E` must index an existing area.
///
/// # Confidence
/// medium - the stride, the `+0x2C` guard and the final byte load are literal;
/// the meaning of the two player bytes is inferred.
pub unsafe fn da_py_mng_get_player_create_action() -> u8 {
    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let table = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize;
    let entry = table + u32::from(DScStage::at(players).unk_120e()) as usize * 0x3B0;
    let area = if PlUnkRecord3b0::at(entry as usize).unk_2c() == 0 {
        0
    } else {
        entry
    };
    let record = platform::call2(
        0x8008_E3D0,
        area as u32,
        u32::from(DScStage::at(players).unk_1211()),
    ) as usize;
    PlUnk8008e3d0::at(record).unk_b()
}

// ---------------------------------------------------------------------------
// 0x8005FDB0 - reserve a slot and start its actor
// ---------------------------------------------------------------------------

/// Reserves `slot` when it is free: sets the presence bit, asks the slot's actor
/// for vtable slot `+0xE0`, and calls [`da_py_mng_add_num_8005feb0`] (the "reserve" counter)
/// when the actor is missing or the predicate returned zero.
///
/// # Original
/// - Ghidra: `FUN_8005FDB0` at `0x8005FDB0` (116 bytes)
/// - Symbol: `daPyMng_c::addNum(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005fdb0_FUN_8005fdb0.c`
///
/// # Arguments
/// - `slot`: `0..=3`. The export drops the argument of the inner `0x8005F900`
///   call; the same slot is passed, as the surrounding mask test requires.
///
/// # Returns
/// `1` when the slot was free and is now reserved, `0` when it was already
/// taken.
///
/// # Side effects
/// One presence-bit write, one slot resolve and at most one counter call.
///
/// # Safety
/// The slot tables must be live, and a present slot must resolve to an actor
/// with a class vtable when the predicate runs.
///
/// # Confidence
/// medium - the mask test, the bit write and the two calls are literal; the
/// dropped argument of `0x8005F900` is supplied as `slot`.
pub unsafe fn da_py_mng_add_num_8005fdb0(slot: u32) -> u32 {
    let bit = 1u32 << (slot & 0xFF);
    if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
        return 0;
    }
    let mask = platform::read_u8(SDA_SLOT_MASK_80429CA8) | bit as u8;
    platform::write_u8(SDA_SLOT_MASK_80429CA8, mask);

    let actor = crate::platform::guest_fn!(0x8005_F900usize, fn(usize) -> u32)(slot as usize);
    let ready = actor != 0 && call_actor_slot1(actor as usize, 0xE0) != 0;
    if !ready {
        crate::platform::guest_fn!(0x8005_FEB0usize, fn())();
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8005FE30 - release a slot and drop its actor
// ---------------------------------------------------------------------------

/// Releases `slot` when it is present: clears the presence bit, asks the actor
/// for vtable slot `+0xE0`, calls [`da_py_mng_dec_num_8005fed0`] (the "release" counter) when
/// the actor is missing or the predicate returned zero, and then runs
/// [`da_py_mng_decide_ctrl_plr_no`].
///
/// # Original
/// - Ghidra: `FUN_8005FE30` at `0x8005FE30` (124 bytes)
/// - Symbol: `daPyMng_c::decNum(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005fe30_FUN_8005fe30.c`
///
/// # Arguments
/// - `slot`: `0..=3`; the inner `0x8005F900` argument is dropped by the export
///   and is supplied as `slot`.
///
/// # Returns
/// `1` when the slot was present, `0` otherwise.
///
/// # Side effects
/// One presence-bit write, one slot resolve, at most one counter call and one
/// [`da_py_mng_decide_ctrl_plr_no`] call.
///
/// # Safety
/// Same requirements as [`da_py_mng_add_num_8005fdb0`].
///
/// # Confidence
/// medium - the polarity, the two calls and the tail call are literal; the
/// dropped argument is supplied as `slot`.
pub unsafe fn da_py_mng_dec_num_8005fe30(slot: u32) -> u32 {
    let bit = 1u32 << (slot & 0xFF);
    if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit == 0 {
        return 0;
    }
    let mask = platform::read_u8(SDA_SLOT_MASK_80429CA8) & !(bit as u8);
    platform::write_u8(SDA_SLOT_MASK_80429CA8, mask);

    let actor = da_py_mng_get_player(slot as usize);
    let ready = actor != 0 && call_actor_slot1(actor as usize, 0xE0) != 0;
    if !ready {
        da_py_mng_dec_num_8005fed0();
    }
    da_py_mng_decide_ctrl_plr_no();
    1
}

// ---------------------------------------------------------------------------
// 0x8005F5C0 - one-frame slot, target and input update
// ---------------------------------------------------------------------------

/// Drives the per-frame spawn-slot bookkeeping.
///
/// Seven independent steps run in order: the frame hook `0x800608E0`, the
/// render target refresh (`0x80101960` plus the four `0x8015xxx` calls fed by
/// the per-character counters), the four `0x80354EB0` countdowns and their
/// flags, the "any player still selectable" test that clears the halfword at
/// `+0x1C` of [`UI_80429FC0`], the button-driven cue `0x8B`/`0x8C` pass over
/// the four slots, the page byte sync from the `0x80429CD8` mask, and the two
/// tail toggles.
///
/// # Original
/// - Ghidra: `FUN_8005F5C0` at `0x8005F5C0` (696 bytes)
/// - Symbol: `daPyMng_c::update()`
/// - Evidence: `work/ghidra/main-gb/export/8005f5c0_FUN_8005f5c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the countdowns, their flags, the page byte `+0xC` of
/// [`PAGE_OBJECT_8042A070`], the `0x1C` halfword of [`UI_80429FC0`] and the
/// latch [`W103_LATCH_80429CE0`]; calls the render-target and toggle helpers
/// listed above and the cue setter [`da_pl_base_on_status`].
///
/// # Safety
/// Every SDA object referenced above must be live: the UI object, the page
/// object, the input object, the task/object words and the four slot actors.
///
/// # Confidence
/// medium - every branch, mask and store is literal; the `0x8015xxx` target
/// calls and the `0x800D0B20`/`0x800D2D80` toggles are invoked by address
/// because the export declares no prototypes, and `0x8005B550`'s argument is
/// the manager pointer from [`MANAGER_80429C94`].
pub unsafe fn da_py_mng_update() {
    platform::call0(W103_FRAME_800608E0);

    let target = call0_u32(W103_TARGET_80101960) as usize;
    if target != 0 {
        let mut header = crate::platform::GuestLocal::new( [
            platform::read_u32(W88_CHAR_COUNTER_80354E90),
            RecW88CharCounter80354e90::at(W88_CHAR_COUNTER_80354E90).unk_4(),
            RecW88CharCounter80354e90::at(W88_CHAR_COUNTER_80354E90).unk_8(),
            RecW88CharCounter80354e90::at(W88_CHAR_COUNTER_80354E90).unk_c(),
        ]);
        platform::call2(
            W103_TARGET_SET_80159880,
            target as u32,
            header.as_mut_ptr() as u32,
        );
        let id = call0_u32(W103_TARGET_ID_80060200);
        platform::call2(W103_TARGET_MODE_80159960, target as u32, id);
        platform::call2(
            W103_TARGET_WORD_80159CB0,
            target as u32,
            platform::read_u32(W88_WORD_80429CC0),
        );
        platform::call1(W103_TARGET_COMMIT_80159AF0, target as u32);
    }

    for index in 0..4usize {
        let counter = RecW103Countdown80354eb0::at(W103_COUNTDOWN_80354EB0).arr_0_x4_i32(index);
        if counter != 0 {
            let next = counter - 1;
            RecW103Countdown80354eb0::at(W103_COUNTDOWN_80354EB0).set_arr_0_x4_i32(index, next);
            if next == 0 {
                RecW103CountdownFlag80354ec0::at(W103_COUNTDOWN_FLAG_80354EC0).set_arr_0_x4(index, 0);
            }
        }
    }

    let ui = platform::read_u32(UI_80429FC0) as usize;
    if PlUnk80429fc0::at(ui).unk_18() != 0 {
        let mut any = false;
        for slot in 0..4u32 {
            if platform::read_u8(SDA_SLOT_MASK_80429CA8) & (1u8 << (slot & 0xFF)) == 0 {
                continue;
            }
            let actor = da_py_mng_get_ctrl_player(slot as usize);
            if actor == 0 {
                continue;
            }
            if da_pl_base_is_status(actor, 0x64) == 0 && call_actor_slot1(actor, 0x370) == 0 {
                any = true;
            }
        }
        if !any {
            PlUnk80429fc0::at(ui).set_unk_1c(0);
        }
    }

    let input = platform::read_u32(W103_INPUT_80429FE8) as usize;
    if PlUnk8042a008::at(input).unk_30() & 0x38 == 0 {
        platform::write_u32(W103_LATCH_80429CE0, 0);
    } else {
        if platform::read_u32(W103_LATCH_80429CE0) == 0 {
            for slot in 0..4usize {
                let actor = da_py_mng_get_ctrl_player(slot);
                if actor == 0 {
                    continue;
                }
                let buttons = PlUnk8042a008::at(input).unk_30();
                if buttons & 0x20 != 0 {
                    da_pl_base_on_status(actor, 0x8B);
                } else if buttons & 8 != 0 {
                    da_pl_base_on_status(actor, 0x8C);
                } else if RecW103CountdownFlag80354ec0::at(W103_COUNTDOWN_FLAG_80354EC0).arr_0_x4(slot) == 0 {
                    da_pl_base_on_status(actor, 0x8C);
                }
            }
        }
        platform::write_u32(W103_LATCH_80429CE0, 1);
    }

    if platform::read_u32(FLAG_80429CD4) == 0 {
        platform::call2(
            W103_TOGGLE_800D0B20,
            platform::read_u32(W103_TASK_80429FB8),
            1,
        );
    } else {
        platform::call2(
            W103_TOGGLE_800D0B20,
            platform::read_u32(W103_TASK_80429FB8),
            0,
        );
    }

    let mask = platform::read_u32(MASK_B_80429CD8);
    if mask != platform::read_u32(W103_CACHED_80429CDC) {
        let page = platform::read_u32(PAGE_OBJECT_8042A070) as usize;
        let value = if mask == 0 { 0u8 } else { 1u8 };
        PlUnk8042a070::at(page).set_unk_c(value);
        platform::write_u32(W103_CACHED_80429CDC, mask);
    }

    da_py_demo_mng_update(platform::read_u32(MANAGER_80429C94) as usize);
    platform::call1(W103_TOGGLE_800D2D80, platform::read_u32(W103_OBJECT_80429FD0));
}

// ---------------------------------------------------------------------------
// 0x8005EF50 - place the four players for a newly entered area
// ---------------------------------------------------------------------------

/// Rebuilds the four player placements for the current stage area.
///
/// For area modes `0`, `1` and `0x17` the manager is reset, the slot mask mode
/// is recomputed, and the base position comes from `0x8005ED90` for the area
/// byte `+0x120E` and selector `+0x1211`. Unless `0x8042A21F` redirects it:
///
/// * mode `2` at `0x8042A204` uses the identity order `0,1,2,3`;
/// * otherwise four `0x800B2F00` random keys pick the order, and the base x is
///   shifted by `12.0` per other live slot;
/// * each candidate is handed to `0x8005EEE0` and, when it is accepted while
///   the slot query is still clear, the base x steps by `24.0`.
///
/// The `0x8042A21F` branch instead lays the four players on the fixed
/// `(-184, 200, -208, 224)` x / `(-48, -48, 0, 0)` y grid around x `504.0`,
/// and every other area mode posts the same record position through
/// `0x8005EEE0` four times.
///
/// # Original
/// - Ghidra: `FUN_8005EF50` at `0x8005EF50` (1408 bytes)
/// - Symbol: `daPyMng_c::createCourseInit()`
/// - Evidence: `work/ghidra/main-gb/export/8005ef50_FUN_8005ef50.c`
/// - observed: the `FUN_802DCD74()` prologue is the `__savegprlr_26` save stub
///   and the `psq_l` pair at the head only writes dead float locals.
///
/// # Arguments
/// None; the player array at `0x8042A1C8` and the manager at `0x80429C94` are
/// BSS globals.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005B4A0`, `0x8005F920`, `0x8005D280`, `0x8005ED90`, `0x8005EE70`,
/// `0x8005EEE0` and up to four random draws; writes the manager and the
/// per-player placement words.
///
/// # Safety
/// The player array, the stage record behind `0x8005EE70` and the notice object
/// at `0x80429F7C` must be live; `0x8005EEE0` must accept the three-float
/// position pointer.
///
/// # Confidence
/// medium - the three branches, the random ordering, the live-slot count and
/// every offset are literal; the meaning of the mode byte and of the
/// `0x8042A21F` switch is inferred.
pub unsafe fn da_py_mng_create_course_init() {
    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let mode = platform::guest_fn!(0x8005_EE90usize, fn() -> u32)() as u8;
    let manager = platform::read_u32(MANAGER_80429C94) as usize;
    if mode == 0 || mode == 1 || mode == 0x17 {
        platform::call1(0x8005_B4A0, manager as u32);
        platform::call0(0x8005_F920);
        let index = DScStage::at(players).unk_120e();
        let selector = DScStage::at(players).unk_1211();

        if platform::read_u8(W22_MODE_8042A21F) == 0 {
            // observed 0x8005F09C: the original's `r1+0x38`.
            let mut base = crate::platform::GuestLocal::at_frame(0x38, [0f32; 3]);
            platform::call3(
                0x8005_ED90,
                base.as_mut_ptr() as u32,
                index as u32,
                selector as u32,
            );
            let record = platform::call1(0x8005_EE70, DScStage::at(players).unk_120e() as u32);
            let mut facing = platform::read_u8(
                ActUnk8005ef50RecordArr::at(record as usize).unk_c() as usize + 0x11,
            );
            if platform::read_u8(W88_BYTE_8042A21C) != 0 {
                let notice = platform::read_u32(W98_NOTICE_80429F7C) as usize;
                if (DInfo::at(notice).unk_af4()) as i32 >= 0 {
                    base[0] = ActUnk8005ef50NoticeArr::at(notice).unk_10();
                    base[1] = ActUnk8005ef50NoticeArr::at(notice).unk_14();
                    base[2] = ActUnk8005ef50NoticeArr::at(notice).unk_18();
                    facing = (ActUnk8005ef50NoticeArr::at(notice).unk_1c() & 1) as u8;
                }
            }

            let order: [i32; 4] = if platform::read_i32(GLOBAL_MODE_8042A204) == 2 {
                [0, 1, 2, 3]
            } else {
                // observed: the keys land in `local_8c[1..5]`; the first slot
                // of the local array is never read.
                let mut keys = [0f32; 5];
                let mut i = 0usize;
                while i < 4 {
                    keys[i + 1] = (W109_KEY_BASE_8042BA7C as f64
                        + w109_call_f32(W109_RANDOM_800B2F00) as f64)
                        as f32;
                    i += 1;
                }
                let mut order = [-1, -1, -1, -1];
                let mut item = 0i32;
                while item < 4 {
                    let key = keys[item as usize + 1];
                    let mut at = 0usize;
                    while at < 4 {
                        if order[at] == -1 {
                            break;
                        }
                        if keys[order[at] as usize + 1] > key {
                            break;
                        }
                        at += 1;
                    }
                    if at < 4 {
                        let mut k = 3usize;
                        while k > at {
                            order[k] = order[k - 1];
                            k -= 1;
                        }
                        order[at] = item;
                    }
                    item += 1;
                }
                order
            };

            let mut live = 0i32;
            let mut i = 0usize;
            while i < 4 {
                if RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(i) != 0
                    && platform::call1(W109_SLOT_QUERY_80061110, i as u32) == 0
                {
                    live += 1;
                }
                i += 1;
            }
            let span = W109_STRIDE_8042BA80 * (live - 1) as f32;
            if facing == 0 {
                base[0] += span;
            } else {
                base[0] -= span;
            }

            let mut i = 0usize;
            while i < 4 {
                let id = order[i];
                if id != -1
                    && platform::call4(
                        0x8005_EEE0,
                        id as u32,
                        base.as_ptr() as u32,
                        mode as u32,
                        facing as u32,
                    ) != 0
                    && platform::call1(W109_SLOT_QUERY_80061110, id as u32) == 0
                {
                    if facing == 0 {
                        base[0] -= W109_STRIDE_STEP_8042BA84;
                    } else {
                        base[0] += W109_STRIDE_STEP_8042BA84;
                    }
                }
                i += 1;
            }
        } else {
            // observed 0x8005F010: the original's `r1+0x50`.
            let mut base = crate::platform::GuestLocal::at_frame(0x50, [0f32; 3]);
            platform::call3(
                0x8005_ED90,
                base.as_mut_ptr() as u32,
                index as u32,
                selector as u32,
            );
            base[0] = W109_GRID_X_8042BA78;
            let mut i = 0usize;
            while i < 4 {
                let x_offset = RecW109GridX802ef2d8::at(W109_GRID_X_802EF2D8).arr_0_x4(i);
                let y_offset = RecW109GridY802ef2e8::at(W109_GRID_Y_802EF2E8).arr_0_x4(i);
                // observed 0x8005F058: the original's `r1+0x44`.
                let point = crate::platform::GuestLocal::at_frame(
                    0x44,
                    [base[0] + x_offset, base[1] + y_offset, base[2]],
                );
                // The LT bit is clear for unordered comparisons too.
                let flag = (!(x_offset < 0.0)) as u32;
                platform::call4(
                    0x8005_EEE0,
                    i as u32,
                    point.as_ptr() as u32,
                    mode as u32,
                    flag,
                );
                i += 1;
            }
        }
    } else {
        platform::call1(0x8005_D280, manager as u32);
        let index = DScStage::at(players).unk_120e();
        let selector = DScStage::at(players).unk_1211();
        // observed 0x8005EFA0: the original's `r1+0x5C`.
        let mut point = crate::platform::GuestLocal::at_frame(0x5C, [0f32; 3]);
        platform::call3(
            0x8005_ED90,
            point.as_mut_ptr() as u32,
            index as u32,
            selector as u32,
        );
        let gate = platform::guest_fn!(0x800B_30C0usize, fn() -> f64)();
        let flag = (!(point[0] as f64 <= gate)) as u32;
        let mut i = 0u32;
        while i < 4 {
            platform::call4(0x8005_EEE0, i, point.as_ptr() as u32, mode as u32, flag);
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80060110 - character id -> slot index
// ---------------------------------------------------------------------------

/// Maps a character id back to the slot that currently holds it.
///
/// # Original
/// - Ghidra: `FUN_80060110` at `0x80060110` (92 bytes)
/// - Symbol: `daPyMng_c::getPlayerIndex(PLAYER_TYPE_e)`
/// - Evidence: `work/ghidra/main-gb/export/80060110_FUN_80060110.c`
///
/// # Arguments
/// - `character`: character id to look up.
///
/// # Returns
/// The slot index `0..=3` whose entry in [`W88_SLOT_CHAR_ID_80354E60`] equals
/// `character`, or `0xFFFFFFFF` when no slot holds it (the original returns the
/// signed `-1`).
///
/// # Side effects
/// None; four word reads from `0x80354E60..0x80354E6C`.
///
/// # Safety
/// None; the table is a fixed BSS block.
///
/// # Confidence
/// high - the export is a four-way compare chain against one contiguous table,
/// and `0x80354E60` is the slot -> character table wave 88 documents. Extent
/// checked against the `blr` at `0x80060168`: 92 bytes, matching
/// `functions.tsv`; the four bytes at `0x8006016C` are alignment padding.
pub unsafe fn da_py_mng_get_player_index(character: u32) -> u32 {
    let mut slot = 0usize;
    while slot < 4 {
        if RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(slot) == character {
            return slot as u32;
        }
        slot += 1;
    }
    0xFFFF_FFFF
}

// ---------------------------------------------------------------------------
// 0x80060170 - validate a slot handle
// ---------------------------------------------------------------------------

/// Resolves a slot handle to a live actor and retires the handle when the
/// actor reports the slot as dead.
///
/// # Original
/// - Ghidra: `FUN_80060170` at `0x80060170` (100 bytes)
/// - Symbol: `daPyMng_c::changeItemKinopioPlrNo(int&)`
/// - Evidence: `work/ghidra/main-gb/export/80060170_FUN_80060170.c`
///
/// # Arguments
/// - `handle`: guest address of the slot handle word (`int&`), read *and*
///   written through guest memory.
///
/// # Returns
/// `1` when the handle resolved to an actor whose vtable entry `0xE0` returned
/// non-zero, `0` otherwise.
///
/// # Side effects
/// Writes `0` through `handle` on success. Every other body in this lane runs
/// it first, which is why they all keep the handle in a stack word.
///
/// # Safety
/// `handle` must be a readable and writable 4-byte guest address; `0x8005F900`
/// must return a live actor (or zero) for the index.
///
/// # Confidence
/// high - the export is literal; only the two early returns needed reading.
/// The vtable call is `(**[actor + 0x60] + 0xE0)(actor)`, the same shape as
/// [`call_actor_slot1`]. Extent checked against the `blr` at `0x800601D0`:
/// 100 bytes, matching `functions.tsv`; the four bytes at `0x800601D4` are
/// padding in front of the untranslated `0x800601E0` getter.
pub unsafe fn da_py_mng_change_item_kinopio_plr_no(handle: usize) -> u32 {
    let actor = da_py_mng_get_player(FBase::at(handle).id() as usize) as usize;
    if actor == 0 {
        return 0;
    }
    if call_actor_slot1(actor, W210_ALIVE_SLOT) == 0 {
        return 0;
    }
    FBase::at(handle).set_id(0);
    1
}

// ---------------------------------------------------------------------------
// 0x80060200 - the roster tally
// ---------------------------------------------------------------------------

/// Sums the four per-character auxiliary counts.
///
/// # Original
/// - Ghidra: `FUN_80060200` at `0x80060200` (80 bytes)
/// - Symbol: `daPyMng_c::getCoinAll()`
/// - Evidence: `work/ghidra/main-gb/export/80060200_FUN_80060200.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `AUX[CHAR[0]] + AUX[CHAR[1]] + AUX[CHAR[2]] + AUX[CHAR[3]]` over
/// [`W88_CHAR_AUX_80354EA0`], with [`W88_SLOT_CHAR_ID_80354E60`] supplying the
/// indices, as a signed `int`.
///
/// # Side effects
/// Four index reads and four count reads.
///
/// # Safety
/// None; all four tables are fixed BSS blocks.
///
/// # Confidence
/// high - the four loads, the `rlwinm`-scaled indices and the three `add`s are
/// literal. Extent checked against the `blr` at `0x8006024C`: 80 bytes,
/// matching `functions.tsv`.
pub unsafe fn da_py_mng_get_coin_all() -> i32 {
    let mut sum = 0i32;
    let mut slot = 0usize;
    while slot < 4 {
        let character =
            RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(slot) as usize;
        sum = sum.wrapping_add(
            platform::read_u32(W88_CHAR_AUX_80354EA0 + character * 4) as i32,
        );
        slot += 1;
    }
    sum
}

// ---------------------------------------------------------------------------
// 0x80060250 - the per-frame roster driver
// ---------------------------------------------------------------------------

/// Collects one coin: there is one coin counter for everybody; while it is under
/// the limit it is raised, otherwise it starts again and every player slot in use
/// is given a life.
///
/// # Original
/// - Ghidra: `FUN_80060250` at `0x80060250` (520 bytes)
/// - Symbol: `daPyMng_c::incCoin(int)`
/// - Evidence: `work/ghidra/main-gb/export/80060250_FUN_80060250.c`
///
/// # Arguments
/// - `slot`: the slot handle to advance (`0..=3`). Ghidra prints the function
///   as `void FUN_80060250(void)` because the only argument is consumed after
///   the `bl 0x802DCD74` register-save stub; `0x8006D170` calls it with the
///   one-byte character index in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * `0x800CE9D0(0x80429FB0, slot)`: bumps the sound manager's per-slot count.
/// * Under the ceiling: `AUX[CHAR[slot]] += 1`.
/// * Otherwise:
///   - when `0x8005FFB0()` reports more than one occupied slot, posts the
///     `0xB3` and `0xB4` effect descriptors at the scene centre offset by half
///     the scene extent, with the OR of the occupied slots' masks;
///   - for every occupied slot, either spends a life through
///     [`da_py_mng_add_rest`] (when the actor is missing or event flag `4` is set) or
///     posts spawn request `8` with the flag;
///   - clears all four `AUX` counts.
///
/// # Safety
/// The SDA pointers `0x80429FB0`, `0x80429D60`, `0x80429E00` and `0x8042A050`
/// must be live; `0x8005F900` must return a live actor (or zero) for each
/// occupied slot; the effect and spawn managers must accept the requests.
///
/// # Confidence
/// medium - every load, store, comparison and call argument is literal, but
/// two idioms were read bit by bit:
/// * the occupancy test at `0x8006029C..0x800602AC` is
///   `((t >> 1) - (t & count))` with `t = count ^ 1`, then `rlwinm 1,31,31`
///   and a record-form branch, i.e. "go to the effect posting only when the
///   count is 2 or more"; the literal bit arithmetic is reproduced below;
/// * the `-iVar3 >> 0x1f` third argument of [`da_py_mng_add_rest`] is the compiler's
///   `neg; or; rlwinm 1,31,31` form, which for the `0`/`1` flag it is fed is
///   just the flag itself; reproduced literally.
/// The extent is 520 bytes: `0x80060250` through the `blr` at `0x80060454`,
/// matching `functions.tsv`; the four bytes at `0x80060458` are alignment
/// padding.
pub unsafe fn da_py_mng_inc_coin(slot: u32) {
    let slot_local = crate::platform::GuestLocal::new(slot);
    let slot_addr = slot_local.as_mut_ptr() as usize;
    da_py_mng_change_item_kinopio_plr_no(slot_addr);
    let handle = platform::read_u32(slot_addr);

    platform::call2(
        W210_SOUND_MANAGER_BUMP_800CE9D0_A,
        platform::read_u32(W18_SOUND_80429FB0),
        handle,
    );

    let total = da_py_mng_get_coin_all();
    if total < platform::read_u32(W210_AUX_CEILING_80427904_A) as i32 {
        let character =
            RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(handle as usize) as usize;
        let cell = W88_CHAR_AUX_80354EA0 + character * 4;
        FBase::at(cell as usize).set_id(FBase::at(cell as usize).id().wrapping_add(1));
        return;
    }

    // observed 0x80060294: `li r28,1`; cleared again when the effect pair is
    // posted, so the flag means "this is a full death, not a partial one".
    let mut flag = 1u32;
    let occupied = u32::from(da_py_mng_get_entry_num());

    // observed 0x8006029C..0x800602AC: branch to the effect posting when
    // `bit30((count ^ 1) >> 1 - ((count ^ 1) & count))` is set. For the
    // `0..=4` range `0x8005FFB0` returns this is "count >= 2".
    let t = occupied ^ 1;
    let half = ((t as i32) >> 1) as u32;
    let overlap = t & occupied;
    let delta = half.wrapping_sub(overlap);
    if (delta.wrapping_shl(1) >> 31) != 0 {
        flag = 0;

        let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
        let scale = W210_HALF_8042BA98_A;
        let mut corner = crate::platform::GuestLocal::new( [0f32; 2]);
        corner[0] =
            DBgParameter::at(scene).x() + DBgParameter::at(scene).width() * scale;
        corner[1] =
            DBgParameter::at(scene).y() - DBgParameter::at(scene).height() * scale;

        let mut mask = 0u32;
        let mut index = 0usize;
        while index < 4 {
            if RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(index) != 0 {
                mask |= platform::call1(W210_SLOT_MASK_80069530_A, index as u32);
            }
            index += 1;
        }

        let owner = platform::read_u32(W97_EFFECT_OWNER_80429D60);
        let mut first = crate::platform::GuestLocal::new( [0f32; 2]);
        platform::call2(
            W210_POSITION_PROJECT_8006A3F0_A,
            first.as_mut_ptr() as u32,
            corner.as_ptr() as u32,
        );
        platform::call4(
            W210_DESCRIPTOR_BIND_80198C30_A,
            owner,
            0xB3,
            first.as_ptr() as u32,
            mask,
        );

        let mut second = crate::platform::GuestLocal::new( [0f32; 2]);
        platform::call2(
            W210_POSITION_PROJECT_8006A3F0_A,
            second.as_mut_ptr() as u32,
            corner.as_ptr() as u32,
        );
        platform::call4(
            W210_DESCRIPTOR_BIND_80198C30_A,
            owner,
            0xB4,
            second.as_ptr() as u32,
            mask,
        );
    }

    // observed 0x80060364: `neg` + `or` + `rlwinm 1,31,31` on the `0`/`1`
    // flag, i.e. the flag itself.
    let death = (0u32.wrapping_sub(flag) | flag).wrapping_shl(1) >> 31;

    let mut index = 0usize;
    while index < 4 {
        if RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(index) != 0 {
            let actor = da_py_mng_get_player(index);
            if actor == 0 || da_pl_base_is_status(actor as usize, 4) != 0 {
                da_py_mng_add_rest(index as u32, 1, death as i32);
            } else {
                platform::call4(
                    W210_SPAWN_800E24B0_A,
                    platform::read_u32(W18_ACTOR_MANAGER_8042A050),
                    8,
                    index as u32,
                    flag,
                );
            }
        }
        index += 1;
    }

    let mut index = 0usize;
    while index < 4 {
        let character =
            RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(index) as usize;
        platform::write_u32(W88_CHAR_AUX_80354EA0 + character * 4, 0);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80060460 - add to a per-character counter
// ---------------------------------------------------------------------------

/// Adds to one slot's per-character counter, clamped to `99`, and optionally
/// posts the `0xB1`/`0xB2` effect pair.
///
/// # Original
/// - Ghidra: `FUN_80060460` at `0x80060460` (296 bytes)
/// - Symbol: `daPyMng_c::addRest(int, int, bool)`
/// - Evidence: `work/ghidra/main-gb/export/80060460_FUN_80060460.c`
///
/// # Arguments
/// - `slot`: slot handle (`0..=3`).
/// - `amount`: value added to `COUNTER[CHAR[slot]]`.
/// - `flag`: when exactly `1`, the two effect descriptors are posted first.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// With `flag == 1`, posts the `0xB1` and `0xB2` descriptors at the scene
/// centre offset by half the scene extent, each with its own
/// `0x80069530(slot)` mask. Then stores `min(amount + COUNTER[CHAR[slot]], 99)`.
///
/// # Safety
/// `0x8005F900` must return a live actor for `slot` (it is called through
/// [`da_py_mng_change_item_kinopio_plr_no`] only to normalise the handle); the scene and descriptor
/// owner pointers must be live.
///
/// # Confidence
/// high - the arithmetic, the `0x63` clamp from `0x80427900` and the two
/// descriptor ids are literal. The real extent is
/// `0x80060460..0x80060588` (296 bytes, matching `functions.tsv`).
pub unsafe fn da_py_mng_add_rest(slot: u32, amount: i32, flag: i32) {
    let slot_local = crate::platform::GuestLocal::new(slot);
    let slot_addr = slot_local.as_mut_ptr() as usize;
    da_py_mng_change_item_kinopio_plr_no(slot_addr);
    let handle = platform::read_u32(slot_addr);

    if flag == 1 {
        let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
        let scale = W210_HALF_8042BA98_A;
        let mut corner = crate::platform::GuestLocal::new( [0f32; 2]);
        corner[0] =
            DBgParameter::at(scene).x() + DBgParameter::at(scene).width() * scale;
        corner[1] =
            DBgParameter::at(scene).y() - DBgParameter::at(scene).height() * scale;

        let mut first = crate::platform::GuestLocal::new( [0f32; 2]);
        let mask = platform::call1(W210_SLOT_MASK_80069530_A, handle);
        platform::call2(
            W210_POSITION_PROJECT_8006A3F0_A,
            first.as_mut_ptr() as u32,
            corner.as_ptr() as u32,
        );
        platform::call4(
            W210_DESCRIPTOR_BIND_80198C30_A,
            platform::read_u32(W97_EFFECT_OWNER_80429D60),
            0xB1,
            first.as_ptr() as u32,
            mask,
        );

        let mut second = crate::platform::GuestLocal::new( [0f32; 2]);
        let mask_b = platform::call1(W210_SLOT_MASK_80069530_A, handle);
        platform::call2(
            W210_POSITION_PROJECT_8006A3F0_A,
            second.as_mut_ptr() as u32,
            corner.as_ptr() as u32,
        );
        platform::call4(
            W210_DESCRIPTOR_BIND_80198C30_A,
            platform::read_u32(W97_EFFECT_OWNER_80429D60),
            0xB2,
            second.as_ptr() as u32,
            mask_b,
        );
    }

    let character =
        RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(handle as usize) as usize;
    let cell = W88_CHAR_COUNTER_80354E90 + character * 4;
    let ceiling = platform::read_u32(W210_COUNTER_CEILING_80427900_A) as i32;
    let mut value = amount.wrapping_add(FBase::at(cell as usize).id() as i32);
    if value >= ceiling {
        value = ceiling;
    }
    FBase::at(cell as usize).set_id(value as u32);
}

// ---------------------------------------------------------------------------
// 0x80060590 - spend a life on every occupied slot
// ---------------------------------------------------------------------------

/// Runs [`da_py_mng_add_rest`] with amount `1` for each occupied slot.
///
/// # Original
/// - Ghidra: `FUN_80060590` at `0x80060590` (112 bytes)
/// - Symbol: `daPyMng_c::incRestAll(bool)`
/// - Evidence: `work/ghidra/main-gb/export/80060590_FUN_80060590.c`
///
/// # Arguments
/// - `flag`: forwarded unchanged as `0x80060460`'s third argument, so `1`
///   posts the effect pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four [`da_py_mng_add_rest`] calls, each of which may post two effects.
///
/// # Safety
/// The four slot handles must be readable and every live one must satisfy
/// [`da_py_mng_add_rest`]'s requirements.
///
/// # Confidence
/// high - a four-iteration loop over `0x80354E50` with a constant amount.
pub unsafe fn da_py_mng_inc_rest_all(flag: u32) {
    let mut slot = 0usize;
    while slot < 4 {
        if RecW88SlotHandles80354e50::at(W88_SLOT_HANDLES_80354E50).arr_0_x4(slot) != 0 {
            crate::platform::call3(0x8006_0460, slot as u32, 1, flag as u32);
        }
        slot += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80060600 - spend one character counter
// ---------------------------------------------------------------------------

/// Decrements one slot's per-character counter and announces it as sound id
/// `0xB5`.
///
/// # Original
/// - Ghidra: `FUN_80060600` at `0x80060600` (144 bytes)
/// - Symbol: `daPyMng_c::decRest(int)`
/// - Evidence: `work/ghidra/main-gb/export/80060600_FUN_80060600.c`
///
/// # Arguments
/// - `slot`: slot handle.
///
/// # Returns
/// The counter value after the decrement, or `0` when it was already
/// non-positive (in which case nothing is stored).
///
/// # Side effects
/// `0x80195380(0x8042A488, 0xB5, 0x80069530(slot))`, then the decrement; when
/// the affected character is character `0` the SDA word `0x80429CE8` is
/// cleared.
///
/// # Safety
/// The SDA pointers `0x8042A488` and `0x80429CE8` must be live and `slot` must
/// index the character table.
///
/// # Confidence
/// high - the `< 1` guard, the store and the `character == 0` side effect are
/// literal.
pub unsafe fn da_py_mng_dec_rest(slot: u32) -> i32 {
    let slot_local = crate::platform::GuestLocal::new(slot);
    let slot_addr = slot_local.as_mut_ptr() as usize;
    da_py_mng_change_item_kinopio_plr_no(slot_addr);
    let handle = platform::read_u32(slot_addr);

    platform::call3(
        W210_SOUND_CALL_80195380_A,
        platform::read_u32(W18_UI_8042A488),
        0xB5,
        platform::call1(W210_SLOT_MASK_80069530_A, handle),
    );

    let character =
        RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(handle as usize) as usize;
    let cell = W88_CHAR_COUNTER_80354E90 + character * 4;
    let current = FBase::at(cell as usize).id() as i32;
    if current < 1 {
        return 0;
    }
    let next = current - 1;
    FBase::at(cell as usize).set_id(next as u32);
    if character == 0 {
        platform::write_u32(W88_WORD_80429CE8, 0);
    }
    next
}

// ---------------------------------------------------------------------------
// 0x80060690 - add to the shared running total
// ---------------------------------------------------------------------------

/// Adds to the SDA running total `0x80429CC0`, clamped to `999999999`, and
/// forwards the same amount to the sound manager.
///
/// # Original
/// - Ghidra: `FUN_80060690` at `0x80060690` (104 bytes)
/// - Symbol: `daPyMng_c::addScore(int, int)`
/// - Evidence: `work/ghidra/main-gb/export/80060690_FUN_80060690.c`
///
/// # Arguments
/// - `amount`: value added to the total and to the sound manager's counter.
/// - `slot`: slot handle; values `4` and above skip the sound-manager call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80429CC0`; for `slot < 4` also calls
/// `0x800CE950(0x80429FB0, amount, slot)`.
///
/// # Safety
/// `0x80429CC0` must be writable and `0x800CE950`'s manager must be live.
///
/// # Confidence
/// high - the `>=` against `0x80427908` and the `< 4` guard are literal. Note
/// that the export's second parameter is the slot even though two of its
/// callers (`0x80087F40`, `0x80088030`) print only one argument.
pub unsafe fn da_py_mng_add_score(amount: i32, slot: u32) {
    let ceiling = platform::read_u32(W210_TOTAL_CEILING_80427908_A) as i32;
    let total = platform::read_u32(W88_WORD_80429CC0) as i32;
    let mut value = amount.wrapping_add(total);
    if value >= ceiling {
        value = ceiling;
    }
    platform::write_u32(W88_WORD_80429CC0, value as u32);

    if slot < 4 {
        let slot_local = crate::platform::GuestLocal::new(slot);
        let slot_addr = slot_local.as_mut_ptr() as usize;
        da_py_mng_change_item_kinopio_plr_no(slot_addr);
        let handle = platform::read_u32(slot_addr);
        platform::call3(
            W210_SOUND_MANAGER_ADD_800CE950_A,
            platform::read_u32(W18_SOUND_80429FB0),
            amount as u32,
            handle,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x80060700 - resume the sound object
// ---------------------------------------------------------------------------

/// Clears the "sound paused" latch and re-arms the sound object, if the latch
/// is set.
///
/// # Original
/// - Ghidra: `FUN_80060700` at `0x80060700` (24 bytes)
/// - Symbol: `daPyMng_c::setCourseInStarBGM()`
/// - Evidence: `work/ghidra/main-gb/export/80060700_FUN_80060700.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When bit `0` of `0x80429CE4` is set: `0x8019BC50(object, 4)`, a tail call in
/// the original. The latch is *not* cleared, so this is the "keep the sound
/// object running while paused is set" half of the pair.
///
/// # Safety
/// `0x8042A4A8` must hold a live sound object.
///
/// # Confidence
/// medium - the bit test, the tail call and its `4` are literal; the mapping
/// from "bit set" to "resume" is inferred from the mirror-image
/// [`da_py_mng_start_star_bgm`].
pub unsafe fn da_py_mng_set_course_in_star_bgm() {
    if platform::read_u32(W210_SOUND_PAUSE_80429CE4_A) & 1 == 0 {
        return;
    }
    platform::call2(
        W210_SOUND_SET_8019BC50_A,
        platform::read_u32(W74_SOUND_8042A4A8),
        4,
    );
}

// ---------------------------------------------------------------------------
// 0x80060720 - pause the sound object
// ---------------------------------------------------------------------------

/// Sets the "sound paused" latch and re-arms the sound object, if the latch was
/// clear.
///
/// # Original
/// - Ghidra: `FUN_80060720` at `0x80060720` (32 bytes)
/// - Symbol: `daPyMng_c::startStarBGM()`
/// - Evidence: `work/ghidra/main-gb/export/80060720_FUN_80060720.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When bit `0` of `0x80429CE4` is clear: ORs `1` into that word and tail-calls
/// `0x8019BC50(object, 4)`.
///
/// # Safety
/// `0x8042A4A8` must hold a live sound object.
///
/// # Confidence
/// medium - the `ori` store and the tail call are literal; "pause" is inferred
/// from the flag polarity and from `0x80145BD0` being its only caller.
pub unsafe fn da_py_mng_start_star_bgm() {
    let word = platform::read_u32(W210_SOUND_PAUSE_80429CE4_A);
    if word & 1 != 0 {
        return;
    }
    platform::write_u32(W210_SOUND_PAUSE_80429CE4_A, word | 1);
    platform::call2(
        W210_SOUND_SET_8019BC50_A,
        platform::read_u32(W74_SOUND_8042A4A8),
        4,
    );
}

// ---------------------------------------------------------------------------
// 0x80060750 - retire the "slot state reached 60" cue
// ---------------------------------------------------------------------------

/// Clears cue bit 0 and stops cue `4` once every live slot has reached state
/// `60`.
///
/// For each of the four slots it resolves the actor through
/// [`da_py_mng_get_player`]; a live actor whose `+0x1070` word is at least `60` aborts
/// the scan (the export prints this as `0x3B < word`, i.e. `word >= 60`). When
/// all four slots pass, bit 0 of
/// [`W210_PRESENCE_80429CE4_B`] is cleared and cue `4` is cleared on the
/// game-sound object.
///
/// # Original
/// - Ghidra: `FUN_80060750` at `0x80060750` (116 bytes)
/// - Symbol: `daPyMng_c::stopStarBGM()`
/// - Evidence: `work/ghidra/main-gb/export/80060750_FUN_80060750.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears a bit in [`W210_PRESENCE_80429CE4_B`] and clears cue `4` through
/// [`crate::audio::ax::clear_scene_state_bit_8019bd20`].
///
/// # Safety
/// The slot table and every resolved actor's `+0x1070` word must be readable;
/// the game-sound object at [`W74_SOUND_8042A4A8`] must be initialised.
///
/// # Confidence
/// high - the bit test, the `59 <` (`>= 60`) comparison, the four-slot loop
/// and the `& ~1` clear are literal in `0x80060750..0x800607C0`.
pub unsafe fn da_py_mng_stop_star_bgm() {
    if platform::read_u32(W210_PRESENCE_80429CE4_B) & 1 == 0 {
        return;
    }
    let mut slot = 0usize;
    while slot < 4 {
        let actor = da_py_mng_get_player(slot) as usize;
        if actor != 0 && (DaPlBase::at(actor).unk_1070()) as i32 >= 60 {
            return;
        }
        slot += 1;
    }
    let flags = platform::read_u32(W210_PRESENCE_80429CE4_B);
    platform::write_u32(W210_PRESENCE_80429CE4_B, flags & !1);
    let sound = platform::read_u32(W74_SOUND_8042A4A8);
    platform::in_frame(0x8019_BD20, || crate::audio::ax::clear_scene_state_bit_8019bd20(sound, 4));
}

// ---------------------------------------------------------------------------
// 0x800607D0 - stop the select cue for one slot
// ---------------------------------------------------------------------------

/// Plays the `0x74E` select cue for slot `index` when the actor is idle.
///
/// The actor comes from [`da_py_mng_get_player`] with the incoming `r3` forwarded
/// unchanged, so the export prints no argument but the register is live: this
/// is a one-argument wrapper. The cue is only played when vtable `+0xE0`
/// returns `0` and `+0x1554` is non-zero.
///
/// # Original
/// - Ghidra: `FUN_800607d0` at `0x800607D0` (96 bytes)
/// - Symbol: `daPyMng_c::startMissBGM(int)`
/// - Evidence: `work/ghidra/main-gb/export/800607d0_FUN_800607d0.c`
///
/// # Arguments
/// - `index`: slot `0..3`, forwarded to [`da_py_mng_get_player`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One vtable call and, on a match, one [`crate::audio::ax::snd_scene_mgr_start_miss`]
/// cue request.
///
/// # Safety
/// `index` must stay inside the four-entry slot table; the resolved actor must
/// be live and `+0x60` must name a valid vtable.
///
/// # Confidence
/// high - `bl 0x8005F900` is entered without writing `r3`, which is exactly
/// the forwarded argument; the `+0xE0` / `+0x1554` gates are literal.
pub unsafe fn da_py_mng_start_miss_bgm(index: usize) {
    let actor = da_py_mng_get_player(index) as usize;
    if actor == 0 {
        return;
    }
    if call_actor_slot1(actor, 0xE0) != 0 {
        return;
    }
    if DAcPy::at(actor).unk_1554() == 0 {
        return;
    }
    crate::audio::ax::snd_scene_mgr_start_miss(platform::read_u32(W74_SOUND_8042A4A8));
}

// ---------------------------------------------------------------------------
// 0x80060830 - raise the "scan the 0x4B flag" cue
// ---------------------------------------------------------------------------

/// Sets bit 1 of the presence word and applies cue `0x200`.
///
/// # Original
/// - Ghidra: `FUN_80060830` at `0x80060830` (32 bytes)
/// - Symbol: `daPyMng_c::startYoshiBGM()`
/// - Evidence: `work/ghidra/main-gb/export/80060830_FUN_80060830.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes [`W210_PRESENCE_80429CE4_B`] and calls
/// [`crate::audio::ax::set_scene_state_bit_8019bc50`] with cue `0x200`.
///
/// # Safety
/// The game-sound object at [`W74_SOUND_8042A4A8`] must be initialised.
///
/// # Confidence
/// high - the `rlwinm` bit test, the `ori 2`, the store and the tail branch to
/// `0x8019BC50` are literal.
pub unsafe fn da_py_mng_start_yoshi_bgm() {
    let flags = platform::read_u32(W210_PRESENCE_80429CE4_B);
    if flags & 2 != 0 {
        return;
    }
    platform::write_u32(W210_PRESENCE_80429CE4_B, flags | 2);
    crate::audio::ax::set_scene_state_bit_8019bc50(platform::read_u32(W74_SOUND_8042A4A8), 0x200);
}

// ---------------------------------------------------------------------------
// 0x80060860 - retire the "scan the 0x4B flag" cue
// ---------------------------------------------------------------------------

/// Clears cue bit 1 and cue `0x200` once no live slot carries event flag
/// `0x4B`.
///
/// # Original
/// - Ghidra: `FUN_80060860` at `0x80060860` (120 bytes)
/// - Symbol: `daPyMng_c::stopYoshiBGM()`
/// - Evidence: `work/ghidra/main-gb/export/80060860_FUN_80060860.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit 1 of [`W210_PRESENCE_80429CE4_B`] and clears cue `0x200`
/// through [`crate::audio::ax::clear_scene_state_bit_8019bd20`].
///
/// # Safety
/// The slot table must resolve; each actor's event-flag array must be valid
/// for flag `0x4B`.
///
/// # Confidence
/// high - the mirrored scan of [`da_py_mng_stop_star_bgm`] with
/// [`da_pl_base_is_status`]`(actor, 0x4B)` and the `& ~2` clear are literal.
pub unsafe fn da_py_mng_stop_yoshi_bgm() {
    if platform::read_u32(W210_PRESENCE_80429CE4_B) & 2 == 0 {
        return;
    }
    let mut slot = 0usize;
    while slot < 4 {
        let actor = da_py_mng_get_player(slot) as usize;
        if actor != 0 && da_pl_base_is_status(actor, 0x4B) != 0 {
            return;
        }
        slot += 1;
    }
    let flags = platform::read_u32(W210_PRESENCE_80429CE4_B);
    platform::write_u32(W210_PRESENCE_80429CE4_B, flags & !2);
    crate::audio::ax::clear_scene_state_bit_8019bd20(platform::read_u32(W74_SOUND_8042A4A8), 0x200);
}

// ---------------------------------------------------------------------------
// 0x800608E0 - the two-or-more-player cue latch
// ---------------------------------------------------------------------------

/// Raises or clears cue bit 2 and cue `0x400` from the signed slot count.
///
/// The export's inverted-count expression
/// `((count ^ 1) >> 1) - ((count ^ 1) & count)` is the compiler's
/// "`count >= 2`" idiom: it is `0` for `0`/`1` and negative for `2..4`, so
/// everything is gated on at least two occupied slots. The direction then
/// depends on [`W18_MODE_80429CA0`]: below `2` the cue is raised, otherwise it
/// is cleared.
///
/// # Original
/// - Ghidra: `FUN_800608e0` at `0x800608E0` (136 bytes)
/// - Symbol: `daPyMng_c::checkLastAlivePlayer()`
/// - Evidence: `work/ghidra/main-gb/export/800608e0_FUN_800608e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May set or clear bit 2 of [`W210_PRESENCE_80429CE4_B`] and issue one of the
/// two `0x400` cue requests.
///
/// # Safety
/// The sound object must be initialised.
///
/// # Confidence
/// high - the sign test of the count idiom, the `mode <= 1` compare, the two
/// `0x400` calls and the bit writes were verified instruction by instruction.
pub unsafe fn da_py_mng_check_last_alive_player() {
    if da_py_mng_get_entry_num() < 2 {
        return;
    }
    if platform::read_i32(W18_MODE_80429CA0) > 1 {
        if platform::read_u32(W210_PRESENCE_80429CE4_B) & 4 != 0 {
            let flags = platform::read_u32(W210_PRESENCE_80429CE4_B);
            platform::write_u32(W210_PRESENCE_80429CE4_B, flags & !4);
            crate::audio::ax::clear_scene_state_bit_8019bd20(platform::read_u32(W74_SOUND_8042A4A8), 0x400);
        }
        return;
    }
    if platform::read_u32(W210_PRESENCE_80429CE4_B) & 4 == 0 {
        let flags = platform::read_u32(W210_PRESENCE_80429CE4_B);
        platform::write_u32(W210_PRESENCE_80429CE4_B, flags | 4);
        crate::audio::ax::set_scene_state_bit_8019bc50(platform::read_u32(W74_SOUND_8042A4A8), 0x400);
    }
}

// ---------------------------------------------------------------------------
// 0x80060AB0 - retire the nearest flagged actor to the search point
// ---------------------------------------------------------------------------

/// When there are too many Yoshis, removes the eligible one that is farthest from
/// the middle of the picture.
///
/// The search point is derived from the scene object at
/// [`W22_SCENE_80429E00`]: `x = +0x38 + +0x40 * 0.5`,
/// `y = +0x3C - +0x44 * 0.5`. For each of the four ids in
/// [`W210_SLOT_IDS_80354E20_B`] the actor must be alive (`+0x0B == 0`), its
/// vtable `+0x6C` slot must return a pointer to a signed byte `-1`, and event
/// flag `0xB9` must be set. The squared distance from the actor position
/// (`+0xAC`/`+0xB0`) is turned into a length by `0x802BE470` and compared as a
/// double against the running best (initial `0.0`). The winner is retired with
/// `0x80162510` and the predicate returns whether one was found.
///
/// # Original
/// - Ghidra: `FUN_80060ab0` at `0x80060AB0` (344 bytes)
/// - Symbol: `daPyMng_c::deleteCullingYoshi()`
/// - Evidence: `work/ghidra/main-gb/export/80060ab0_FUN_80060ab0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `true` when an actor was found and retired.
///
/// # Side effects
/// One vtable call per candidate, one `0x802BE470` call per surviving
/// candidate, and one `0x80162510` retire call on the winner.
///
/// # Safety
/// The scene pointer, the id table, the resolved actors and their vtables must
/// be valid; the flag array must hold flag `0xB9`.
///
/// # Confidence
/// medium - every field, gate and call is literal. The lane summary listed this
/// body as 20 bytes, but `functions.tsv` records 344 and the `blr` at
/// `0x80060C04` confirms `0x158` bytes; the `20` is a prologue artefact. The
/// register-save prologue also explains the export's pseudo-`GQR0` noise.
pub unsafe fn da_py_mng_delete_culling_yoshi() -> bool {
    let scale = read_f32(W210_HALF_EXTENT_8042BA98_B);
    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let target_x = DBgParameter::at(scene).x() + DBgParameter::at(scene).width() * scale;
    let target_y = DBgParameter::at(scene).y() - DBgParameter::at(scene).height() * scale;
    let mut best = read_f32(W210_BEST_START_8042BA68_B) as f64;
    let mut found = 0usize;
    let mut slot = 0usize;
    while slot < 4 {
        let id = RecW210SlotIds80354e20B::at(W210_SLOT_IDS_80354E20_B).arr_0_x4(slot);
        let actor = crate::resource::registry::f_manager_search_base_by_id(id) as usize;
        if actor != 0
            && ActUnk80060ab0ActorArr::at(actor).unk_b() == 0
            && read_i8(call_actor_slot1(actor, 0x6C) as usize) == -1
            && da_pl_base_is_status(actor, 0xB9) != 0
        {
            let dx = target_x - DBaseActor::at(actor).pos().x();
            let dy = target_y - DBaseActor::at(actor).pos().y();
            let distance = crate::resource::archive::egg_math_float_sqrt((dx * dx + dy * dy) as f64);
            if distance > best {
                best = distance;
                found = actor;
            }
        }
        slot += 1;
    }
    if found != 0 {
        platform::call1(FN_80162510_B, found as u32);
    }
    found != 0
}

// ---------------------------------------------------------------------------
// 0x80060C10 - reset one slot's effect countdown and pick a cue
// ---------------------------------------------------------------------------

/// Resets the effect countdown for one slot and selects the follow-up cue.
///
/// `index == -1` does nothing. `mode == 2` sends the `7`-row
/// [`crate::engine::display::d_quake_shock_motor`] request. Otherwise the slot's
/// countdown word is set to `5` and its flag word cleared; while the
/// `0x8042A21F` byte is still zero, every *other* slot that already has a
/// non-zero countdown is also set to `5` and counted. With no other live slot
/// the row is `3`/`0x12` for `mode == 1` and `4` for anything else; with
/// others the three-word row table is seeded once, the row selected by
/// `others - 1` is posted through `0x80195370`, and [`da_py_mng_set_hip_attack_special_effect`] replays the
/// ship-attack pair.
///
/// # Original
/// - Ghidra: `FUN_80060c10` at `0x80060C10` (416 bytes)
/// - Symbol: `daPyMng_c::setHipAttackQuake(int, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80060c10_FUN_80060c10.c`
///
/// # Arguments
/// - `mode`: cue selector; `1` uses [`crate::engine::display::d_quake_start_shock`]
///   with rows `3,3`, `2` uses row `7`, everything else row `4`.
/// - `index`: slot id; only the low byte indexes the countdown/flag words,
///   while `-1` is the "no slot" sentinel.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two table writes, up to four more countdown writes, one or two display
/// record writes, one `0x80195370` request and, when other slots are live,
/// [`da_py_mng_set_hip_attack_special_effect`].
///
/// # Safety
/// The countdown/flag tables, the row table and the effect display object
/// [`OWNER_TABLE_8042A008`] must be valid.
///
/// # Confidence
/// high - the two index forms (`index & 0xFF` for the `stwx` stores, the full
/// word for the `cmp` exclusions), the `others - 1 < 3` guard and every call
/// argument were verified in `0x80060C10..0x80060DAC`.
pub unsafe fn da_py_mng_set_hip_attack_quake(mode: i32, index: u32) {
    let d_quake_shock_motor =
        crate::platform::guest_fn!(0x800D_8BB0usize, fn(usize, u8, i32, u32, u32));
    if index == 0xFFFF_FFFF {
        return;
    }
    let slot = (index & 0xFF) as usize;
    let player = (index as u8) as i8 as i32 as u32;
    if mode == 2 {
        d_quake_shock_motor(
            platform::read_u32(OWNER_TABLE_8042A008) as usize,
            player as u8,
            7,
            0,
            0,
        );
        return;
    }
    let seeded = platform::read_u8(W22_MODE_8042A21F);
    platform::write_u32(W103_COUNTDOWN_80354EB0 + slot * 4, 5);
    platform::write_u32(W103_COUNTDOWN_FLAG_80354EC0 + slot * 4, 0);
    let mut others = 0i32;
    if seeded == 0 {
        let mut other = 0usize;
        while other < 4 {
            if other as u32 != index
                && RecW103Countdown80354eb0::at(W103_COUNTDOWN_80354EB0).arr_0_x4(other) != 0
            {
                RecW103Countdown80354eb0::at(W103_COUNTDOWN_80354EB0).set_arr_0_x4(other, 5);
                others += 1;
            }
            other += 1;
        }
    }
    if others == 0 {
        if mode == 1 {
            crate::platform::guest_fn!(0x800D_8B00usize, fn(usize, u32, i32, u32, u32, u32))(
                platform::read_u32(OWNER_TABLE_8042A008) as usize,
                player,
                3,
                3,
                0,
                0,
            );
        } else {
            d_quake_shock_motor(
                platform::read_u32(OWNER_TABLE_8042A008) as usize,
                player as u8,
                4,
                0,
                0,
            );
        }
        return;
    }
    if platform::read_u8(W210_ROWS_SEEDED_80429CF0_B) == 0 {
        platform::write_u32(W210_EFFECT_ROWS_80355CB0_B, 0x152);
        RecW210EffectRows80355cb0B::at(W210_EFFECT_ROWS_80355CB0_B).set_unk_4(0x151);
        RecW210EffectRows80355cb0B::at(W210_EFFECT_ROWS_80355CB0_B).set_unk_8(0x150);
        platform::write_u8(W210_ROWS_SEEDED_80429CF0_B, 1);
    }
    if (others - 1) < 3 {
        crate::platform::guest_fn!(0x8019_5370usize, fn(u32, u32, u32))(
            platform::read_u32(W18_UI_8042A488),
            platform::read_u32(W210_EFFECT_ROWS_80355CB0_B + (others as usize - 1) * 4),
            1,
        );
    }
    crate::platform::guest_fn!(0x8006_0DB0usize, fn())();
}

// ---------------------------------------------------------------------------
// 0x80060DB0 - replay the ship-attack effect pair for armed slots
// ---------------------------------------------------------------------------

/// Spawns the `Wm_mr_vshipattack` / `Wm_mr_vshipattack_ind` pair for every
/// armed slot.
///
/// A slot fires when its countdown word at [`W103_COUNTDOWN_80354EB0`] is
/// non-zero and its flag at [`W103_COUNTDOWN_FLAG_80354EC0`] is still zero; the
/// flag is set to `1` first so a slot fires once. The actor's event flag
/// `0x4B` upgrades it to the partner object returned by `0x80139950`. The
/// first spawn uses the object position, the second the same position with
/// `z = 3800.0`. Each spawn is followed by the `3,3` band / `0x12` tail
/// [`crate::engine::display::d_quake_start_shock`] request.
///
/// # Original
/// - Ghidra: `FUN_80060db0` at `0x80060DB0` (312 bytes)
/// - Symbol: `daPyMng_c::setHipAttackSpecialEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80060db0_FUN_80060db0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8019C4E0` cue, up to four flag writes, two effect spawns and one
/// display record request per armed slot.
///
/// # Safety
/// The countdown/flag tables and every resolved actor/partner must be live; the
/// effect spawner must accept the four-word position block.
///
/// # Confidence
/// medium - the gates, position offsets, both strings and the `3800.0` store
/// are literal. The lane summary listed this body as 20 bytes, but
/// `functions.tsv` records 312 and the `blr` at `0x80060EE4` confirms `0x138`
/// bytes. The `bl 0x802DCD6C` / `0x802DCDB8` pair at the head and tail are the
/// compiler's `_savegpr_25` / `_restgpr_25` register-save stubs, not calls (the
/// export's `GQR0`/`f31` noise comes from those spill slots).
pub unsafe fn da_py_mng_set_hip_attack_special_effect() {
    crate::audio::ax::snd_scene_mgr_on_power_impact(platform::read_u32(W74_SOUND_8042A4A8));
    let height = read_f32(W210_EFFECT_HEIGHT_8042BA9C_B);
    let mut slot = 0usize;
    while slot < 4 {
        if RecW103Countdown80354eb0::at(W103_COUNTDOWN_80354EB0).arr_0_x4(slot) != 0
            && RecW103CountdownFlag80354ec0::at(W103_COUNTDOWN_FLAG_80354EC0).arr_0_x4(slot) == 0
        {
            RecW103CountdownFlag80354ec0::at(W103_COUNTDOWN_FLAG_80354EC0).set_arr_0_x4(slot, 1);
            let actor = da_py_mng_get_player(slot) as usize;
            if actor != 0 {
                let target = if da_pl_base_is_status(actor, 0x4B) != 0 {
                    platform::call1(FN_80139950_B, actor as u32) as usize
                } else {
                    actor
                };
                if target != 0 {
                    let mut position = crate::platform::GuestLocal::at_frame(8, [
                        DBaseActor::at(target as usize).pos().x(),
                        DBaseActor::at(target as usize).pos().y(),
                        DBaseActor::at(target as usize).pos().z(),
                    ]);
                    let _ = platform::call5(
                        FN_8016C890_B,
                        0x8030_9728 /* "Wm_mr_vshipattack" in main.dol */,
                        0,
                        position.as_ptr() as u32,
                        0,
                        0,
                    );
                    position[2] = height;
                    let _ = platform::call5(
                        FN_8016C890_B,
                        0x8030_973C /* "Wm_mr_vshipattack_ind" in main.dol */,
                        0,
                        position.as_ptr() as u32,
                        0,
                        0,
                    );
                    // observed 0x80060EAC: `li r8,0`.
                    // The next slot's effect reuses the motor's f31 spill
                    // and stack back chain. Enter the quake through its ABI
                    // so both frames are written, not just reserved.
                    platform::with_f31(height, || {
                        platform::guest_fn!(0x800D_8B00usize, fn(usize, u32, i32, u32, u32, u32))(
                            platform::read_u32(OWNER_TABLE_8042A008) as usize,
                            slot as u32,
                            3,
                            3,
                            0x12,
                            0,
                        );
                    });
                }
            }
        }
        slot += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80060EF0 - "all characters unlocked" readiness bit
// ---------------------------------------------------------------------------

/// Sets the readiness word from the first character counter.
///
/// `0x80354E90[0]` (the counter reset to `5` by the wave-88 initialiser) is
/// compared signed against `99`: below it the word
/// [`W88_WORD_80429CE8`] is `0`, at or above it `1`.
///
/// # Original
/// - Ghidra: `FUN_80060ef0` at `0x80060EF0` (36 bytes)
/// - Symbol: `daPyMng_c::checkBonusNoCap()`
/// - Evidence: `work/ghidra/main-gb/export/80060ef0_FUN_80060ef0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` or `1` to [`W88_WORD_80429CE8`].
///
/// # Safety
/// None; both addresses are fixed BSS words.
///
/// # Confidence
/// high - the `cmpi` against `99`, the two stores and the early `bclr` are
/// literal.
pub unsafe fn da_py_mng_check_bonus_no_cap() {
    let count = platform::read_i32(W88_CHAR_COUNTER_80354E90);
    platform::write_u32(W88_WORD_80429CE8, 0);
    if count < 99 {
        return;
    }
    platform::write_u32(W88_WORD_80429CE8, 1);
}

// ---------------------------------------------------------------------------
// 0x80060F20 - assign the lowest unused draw-order byte
// ---------------------------------------------------------------------------

/// Marks every peer's `+0x1036` byte as taken and claims the lowest free one.
///
/// The object's own id (word `0`) is skipped. Every other id in
/// [`W210_SLOT_IDS_80354E20_B`] that resolves through
/// [`crate::resource::registry::f_manager_search_base_by_id`] sets `taken[actor[0x1036]]`.
/// The first of the four taken bytes that is still `0` becomes this object's
/// `+0x1036` value and `0x80060FE0` renumbers the peers; when all four are
/// taken nothing is written.
///
/// # Original
/// - Ghidra: `FUN_80060f20` at `0x80060F20` (184 bytes)
/// - Symbol: `daPyMng_c::initYoshiPriority(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80060f20_FUN_80060f20.c`
///
/// # Arguments
/// - `this`: object whose word `0` is the id and whose `+0x1036` byte is the
///   draw-order slot. The export prints no argument because the value arrives
///   in `r3` through the `_savegpr_27` stub at `0x80060F30`, which leaves `r3`
///   untouched.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80162D00` lookup per other id, one `+0x1036` write, one `0x80060FE0`
/// call and the trailing `_restgpr_27` restore.
///
/// # Safety
/// `this` must be a live object, and every resolving actor's `+0x1036` byte
/// must be a small index. The original writes into a 40-byte stack buffer
/// without a bounds test; the same size is used here.
///
/// # Confidence
/// medium - the id compare, the flag stores, the first-zero scan and the call
/// are literal; the "draw order" role of `+0x1036` is inferred from
/// `0x80060FE0`, which increments the peers below the freed index.
pub unsafe fn da_py_mng_init_yoshi_priority(this: usize) {
    // observed: the "taken" bytes are the original's `r1+8` word (`stw r0,8(r1)`
    // zeroes four bytes), set with `stbx r30,r31,r0` at whatever index the
    // player's `+0x1036` byte holds, so they are written in guest memory.
    let mut taken = crate::platform::GuestLocal::at_frame(8, 0u32);
    let base = taken.as_mut_ptr() as u32;
    let mut slot = 0usize;
    while slot < 4 {
        let id = RecW210SlotIds80354e20B::at(W210_SLOT_IDS_80354E20_B).arr_0_x4(slot);
        if id != FBase::at(this).id() {
            // `bl 0x80162D00` by address, as the listing does.
            let actor = platform::call1(0x8016_2D00, id) as usize;
            if actor != 0 {
                let index = DaPlBase::at(actor).unk_1036() as u32;
                platform::write_u8(base.wrapping_add(index) as usize, 1);
            }
        }
        slot += 1;
    }
    let mut index = 0u32;
    while index < 4 {
        if platform::read_u8(base.wrapping_add(index) as usize) == 0 {
            DaPlBase::at(this).set_unk_1036(index as u8);
            let _ = platform::call1(FN_80060FE0_B, this as u32);
            break;
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80060FE0 - hand the pose counter to the other registered slots
// ---------------------------------------------------------------------------

/// Clears this player's byte at `+0x1036` and bumps the same byte on every other
/// registered slot player whose value is still below the old one.
///
/// The four ids in [`W88_SLOT_TABLE_B_80354E20`] are looked up through
/// `0x80162D00`; the player owning this object is skipped by comparing the id
/// against the word at `+0x00`. `// inferred:` `+0x1036` is a per-player turn or
/// priority counter that is passed on when a player gives up its turn.
///
/// # Original
/// - Ghidra: `FUN_80060FE0` at `0x80060FE0` (152 bytes)
/// - Symbol: `daPyMng_c::setYoshiPriority(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80060fe0_FUN_80060fe0.c`
///
/// # Arguments
/// - `player`: gameplay player object; its id word is at `+0x00` and the counter
///   byte at `+0x1036`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1036` on `player` (always to `0`) and on up to three other
/// players (incremented by one), no other memory.
///
/// # Safety
/// `player` must be live and writable at `+0x1036`; every non-zero id in the
/// slot table must resolve to a live player with a writable `+0x1036`.
///
/// # Confidence
/// high - the loop count (4), the self-id skip, the null check and the
/// `saved > current` gate are all literal (`cmpl` + "branch if GT false").
pub unsafe fn da_py_mng_set_yoshi_priority(player: usize) {
    let saved = DaPlBase::at(player).unk_1036();
    DaPlBase::at(player).set_unk_1036(0);
    let own_id = FBase::at(player).id();

    for slot in 0..4 {
        let id = RecW88SlotTableB80354e20::at(W88_SLOT_TABLE_B_80354E20).arr_0_x4(slot);
        if id == own_id {
            continue;
        }
        let other = platform::call1(W88_RESOLVE_80162D00, id) as usize;
        if other == 0 {
            continue;
        }
        let current = DaPlBase::at(other).unk_1036();
        if current < saved {
            DaPlBase::at(other).set_unk_1036(current.wrapping_add(1));
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80061080 - "slot player is enabled by the SDA filter"
// ---------------------------------------------------------------------------

/// Reports whether the slot player at `index` exists and carries the SDA filter
/// bits.
///
/// The test short-circuits to `0` when the byte at `+0xAFC` of the object
/// published in [`W98_NOTICE_80429F7C`] is non-zero ("mode disabled"), when
/// `0x8005F900(index)` finds no player, or when the filter byte
/// [`SDA_FILTER_80429CFA_C`] shares no bit with the player's `+0x38E` byte.
///
/// # Original
/// - Ghidra: `FUN_80061080` at `0x80061080` (92 bytes)
/// - Symbol: `daPyMng_c::isEffectStop(int)`
/// - Evidence: `work/ghidra/main-gb/export/80061080_FUN_80061080.c`
/// - register note: the export declares no parameters, but `r3` is never
///   written before the `0x8005F900` call, so it is a live-in slot index and is
///   modelled as `index`.
///
/// # Arguments
/// - `index`: slot index forwarded to [`da_py_mng_get_player`] (`0..=3`).
///
/// # Returns
/// `1` when the slot player exists and matches the filter, `0` otherwise.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// [`W98_NOTICE_80429F7C`] must hold a live object and a non-zero
/// [`da_py_mng_get_player`] result must be readable at `+0x38E`.
///
/// # Confidence
/// medium - every test is literal; the meaning of the `+0xAFC` byte and of the
/// filter bits is inferred from the `engine::display` lane, which uses the same
/// SDA byte against the same `+0x38E` actor flag.
pub unsafe fn da_py_mng_is_effect_stop(index: u32) -> u32 {
    let notice = platform::read_u32(W98_NOTICE_80429F7C) as usize;
    if DInfo::at(notice).unk_afc() != 0 {
        return 0;
    }

    let player = da_py_mng_get_player(index as usize) as usize;
    if player == 0 {
        return 0;
    }

    if (platform::read_u8(SDA_FILTER_80429CFA_C) & DActor::at(player).exec_stop_mask()) == 0 {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x800610E0 - test one bit of the SDA slot mask
// ---------------------------------------------------------------------------

/// Tests bit `index` of the presence mask [`SDA_SLOT_MASK_80429CA8`].
///
/// The original shifts `1` by `index & 0xFF` with the PowerPC `slw` semantics
/// (count taken modulo `64`, zero for counts `32..63`), ANDs it with the byte
/// and normalises the result with the `neg`/`or`/`rlwinm` idiom, i.e. it
/// returns `0`/`1`.
///
/// # Original
/// - Ghidra: `FUN_800610E0` at `0x800610E0` (36 bytes)
/// - Symbol: `daPyMng_c::isAcceptQuake(int)`
/// - Evidence: `work/ghidra/main-gb/export/800610e0_FUN_800610e0.c`
///
/// # Arguments
/// - `index`: bit number; only the low byte takes part, as in `slw`.
///
/// # Returns
/// `1` when the bit is set, `0` otherwise.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// No preconditions (the SDA byte is always mapped).
///
/// # Confidence
/// high - the four-instruction body is `slw` + `and` + the boolean
/// normalisation; the `if` below reproduces the modulo-64 shift exactly.
pub unsafe fn da_py_mng_is_accept_quake(index: u32) -> u32 {
    let shift = (index & 0xFF) & 0x3F;
    let bit = if shift < 32 { 1u32 << shift } else { 0 };
    if platform::read_u8(SDA_SLOT_MASK_80429CA8) as u32 & bit != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80061110 - "slot is already committed to a character"
// ---------------------------------------------------------------------------

/// Reports whether the character of slot `index` is unavailable.
///
/// The character id comes from [`W88_SLOT_CHAR_ID_80354E60`]; the slot is free
/// only when the character's flag word at [`W88_CHAR_FLAGS_80354E80`] has bit
/// `4` clear **and** its counter at [`W88_CHAR_COUNTER_80354E90`] is positive.
/// The `engine::game` wave-109 lane calls this the per-slot predicate of the
/// spawn-placement passes, i.e. "this slot is already committed".
///
/// # Original
/// - Ghidra: `FUN_80061110` at `0x80061110` (72 bytes)
/// - Symbol: `daPyMng_c::isCreateBalloon(int)`
/// - Evidence: `work/ghidra/main-gb/export/80061110_FUN_80061110.c`
///
/// # Arguments
/// - `index`: slot `0..=3`; indexes [`W88_SLOT_CHAR_ID_80354E60`].
///
/// # Returns
/// `0` when the character is free, `1` when it is committed.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// The character id stored for `index` must index the two four-entry tables.
///
/// # Confidence
/// high - the bit-`4` test, the `0 < counter` test and the inverted result are
/// literal; only the "committed" reading of the pair is inferred.
pub unsafe fn da_py_mng_is_create_balloon(index: u32) -> u32 {
    let id = RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(index as usize) as usize;
    if platform::read_u32(W88_CHAR_FLAGS_80354E80 + id * 4) & 4 == 0
        && platform::read_i32(W88_CHAR_COUNTER_80354E90 + id * 4) > 0
    {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80061160 - validate and clamp the four character records
// ---------------------------------------------------------------------------

/// Repairs the four per-slot character records once per frame.
///
/// For each of the four slots the character id at
/// [`W88_SLOT_CHAR_ID_80354E60`] is clamped to `0` when it exceeds `3`, then the
/// character's three record words are repaired:
///
/// * [`W88_BLOCK_80354E70`] - cleared when above `6`;
/// * [`W88_CHAR_FLAGS_80354E80`] - reduced to bit `0` of the block word when any
///   of bits `1..=3` is set;
/// * [`W88_CHAR_COUNTER_80354E90`] - reset to `5` when negative or above
///   [`W210_LIMIT_80427900_C`].
///
/// The slot-state word [`W98_HANDLE_WORD_80429CC4`] is cleared when above `6`,
/// the aux total from [`FN_80060200_C`] is compared against
/// [`W210_TOTAL_LIMIT_80427904_C`] (clearing all four aux words when it is
/// larger), and the SDA word [`W88_WORD_80429CC0`] is clamped down to
/// [`W210_FLOOR_80427908_C`].
///
/// # Original
/// - Ghidra: `FUN_80061160` at `0x80061160` (420 bytes)
/// - Symbol: `daPyMng_c::checkCorrectCreateInfo()`
/// - Evidence: `work/ghidra/main-gb/export/80061160_FUN_80061160.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four repaired triples plus the two SDA writes; [`FN_80060200_C`] is
/// called once.
///
/// # Safety
/// The four table bases and the three SDA words must be mapped; every stored
/// character id must be `< 4` after the first clamp (it is re-read before use).
///
/// # Confidence
/// high - every bound, store and reload is literal; the ids are deliberately
/// re-read after the clamp, matching the `lwz` at `0x800611B0` /
/// `0x80061218`. The unsigned `> 6` and signed `0..=limit` comparisons follow
/// the `cmpli` / `cmpi` mix in the image.
pub unsafe fn da_py_mng_check_correct_create_info() {
    let limit = platform::read_i32(W210_LIMIT_80427900_C);

    for slot in 0..4 {
        let id_entry = W88_SLOT_CHAR_ID_80354E60 + slot * 4;
        if FBase::at(id_entry as usize).id() > 3 {
            FBase::at(id_entry as usize).set_id(0);
        }

        let id = FBase::at(id_entry as usize).id() as usize;

        let block = platform::read_u32(W88_BLOCK_80354E70 + id * 4);
        if block > 6 {
            platform::write_u32(W88_BLOCK_80354E70 + id * 4, 0);
        }

        if platform::read_u32(W88_CHAR_FLAGS_80354E80 + id * 4) & 0xE != 0 {
            platform::write_u32(W88_CHAR_FLAGS_80354E80 + id * 4, block & 1);
        }

        let counter = platform::read_i32(W88_CHAR_COUNTER_80354E90 + id * 4);
        if counter < 0 || limit < counter {
            platform::write_u32(W88_CHAR_COUNTER_80354E90 + id * 4, 5);
        }
    }

    if platform::read_u32(W98_HANDLE_WORD_80429CC4) > 6 {
        platform::write_u32(W98_HANDLE_WORD_80429CC4, 0);
    }

    let total = call0_u32(FN_80060200_C) as i32;
    if platform::read_i32(W210_TOTAL_LIMIT_80427904_C) < total {
        for slot in 0..4 {
            let id = RecW88SlotCharId80354e60::at(W88_SLOT_CHAR_ID_80354E60).arr_0_x4(slot) as usize;
            platform::write_u32(W88_CHAR_AUX_80354EA0 + id * 4, 0);
        }
    }

    let floor = platform::read_i32(W210_FLOOR_80427908_C);
    if floor < platform::read_i32(W88_WORD_80429CC0) {
        platform::write_i32(W88_WORD_80429CC0, floor);
    }
}

// ---------------------------------------------------------------------------
// 0x80060010 - count the players whose class slot +0xE0 reports set
// ---------------------------------------------------------------------------

/// Counts, over the four player slots, the ones whose class vtable slot `+0xE0`
/// returns non-zero.
///
/// This is the "how many players are still interactive" query: `0x80060090`
/// (the next entry) is its early-exit twin, returning the *first* such player.
/// Both walk `0x8005F900(index)` and test the same virtual slot.
///
/// # Original
/// - Ghidra: `FUN_80060010` at `0x80060010` (116 bytes)
/// - Symbol: `daPyMng_c::getItemKinopioNum()`
/// - Evidence: `work/ghidra/main-gb/export/80060010_FUN_80060010.c`
/// - observed: `stwu`/`mfspr`/`stw` + two `stw`, the `blr` at `0x80060080`;
///   the 116 bytes are exact.
///
/// # Arguments
/// None.
///
/// # Returns
/// The count in `0..=4`, zero-extended from the `rlwinm r31,r0,0,24,31` that
/// closes the loop.
///
/// # Side effects
/// Up to four indirect class calls (slot `+0xE0`), each with the player as its
/// only meaningful argument.
///
/// # Safety
/// Every non-zero result of [`da_py_mng_get_player`] must carry a live class vtable at
/// `+0x60` with a readable word at `+0xE0`.
///
/// # Confidence
/// high - the loop counter, the two guards and the increment are literal; the
/// callee is the module's own [`da_py_mng_get_player`].
pub unsafe fn da_py_mng_get_item_kinopio_num() -> u8 {
    let mut count: u8 = 0;
    let mut index: u32 = 0;
    while index < 4 {
        #[cfg(feature = "guest-memory")]
        let (player, r4) = {
            let ret = crate::platform::call_registers(0x8005_F900, &[index], &[])
                .expect("player lookup failed");
            (ret.r3 as usize, ret.r4)
        };
        #[cfg(not(feature = "guest-memory"))]
        let (player, r4) = (crate::platform::call1(0x8005_F900, index) as usize, 0);
        if player != 0 && call_actor_slot(player, 0xE0, r4) != 0 {
            count = count.wrapping_add(1);
        }
        index += 1;
    }
    count
}

// ===========================================================================
// daPyMng_c (player manager) -> src/player/py_mng.rs
// ===========================================================================

/// Resets the player manager for a new stage: clears the per-player slots,
/// re-creates the players already entered, starts player 1 when nobody is in
/// a one-player game, and zeroes the stage counters.
///
/// # Original
/// - Address: `0x8005EB10`, 384 B
/// - daPyMng_c::initStage
/// - observed: `bl 0x80061160`; SDA `r13-0x59E0` (`0x80429CA0`),
///   `r13-0x59DC` (`0x80429CA4`), byte `r13-0x59D8` (`0x80429CA8`); the loop
///   `0x8005F8C0(i, 0)` then `sth 0` at `0x80429CB0 + 2i` and
///   `0x80429CB8 + 2i`; the loop over `0x80354E50[i]` calling
///   `0x8005FDB0(i)`; `bl 0x8005EC90`, `r13-0x5704` (`0x80429F7C`) `+0xAF4`
///   signed, `bl 0x8005FFB0 == 1`, `+0x24` byte, the `ctr` loop calling
///   `0x8005F570(0, i)` for the first empty `0x80354E50` slot; the zero
///   stores to `0x80429CC8..0x80429CE0`, `0x80354EB0..EBC`,
///   `0x80354EC0..ECC` and `0x80429CE4`; `bl 0x80060EF0`; `0x80429CEC = 0`;
///   `0x8005B430(*0x80429C94)`; `0x800CE860(*0x80429FB0)`.
///
/// # Confidence
/// high - every store, loop and call is literal; the callees with no
/// argument set their own `r3`/`r4` before reading them.
///
/// Symbol: `daPyMng_c::initStage()`
pub unsafe fn da_py_mng_init_stage() {
    crate::platform::call0(0x8006_1160);
    crate::platform::write_u32(0x8042_9CA0, 0); // r13-0x59E0
    crate::platform::write_u32(0x8042_9CA4, 0); // r13-0x59DC
    crate::platform::write_u8(0x8042_9CA8, 0); // r13-0x59D8
    for i in 0..4u32 {
        crate::platform::call2(0x8005_F8C0, i, 0);
        crate::platform::write_u16(0x8042_9CB0 + i as usize * 2, 0); // r13-0x59D0
        crate::platform::write_u16(0x8042_9CB8 + i as usize * 2, 0); // r13-0x59C8
    }
    for i in 0..4u32 {
        if crate::platform::read_u32(0x8035_4E50 + i as usize * 4) != 0 {
            crate::platform::call1(0x8005_FDB0, i);
        }
    }

    let flag = crate::platform::guest_fn!(0x8005_EC90, fn() -> u32)();
    'start: {
        if flag == 0 {
            break 'start;
        }
        let info = crate::platform::read_u32(0x8042_9F7C) as usize; // r13-0x5704
        if ((DInfo::at(info).unk_af4()) as i32) < 0 {
            break 'start;
        }
        let count = crate::platform::guest_fn!(0x8005_FFB0, fn() -> u32)();
        if count != 1 {
            break 'start;
        }
        let info = crate::platform::read_u32(0x8042_9F7C) as usize;
        if ActUnkDaPyMngInitStageInfoArr::at(info).unk_24() == 0 {
            break 'start;
        }
        for i in 0..4u32 {
            if crate::platform::read_u32(0x8035_4E50 + i as usize * 4) == 0 {
                crate::platform::call2(0x8005_F570, 0, i);
                break;
            }
        }
    }

    crate::platform::write_u32(0x8042_9CC8, 0); // r13-0x59B8
    crate::platform::write_u32(0x8042_9CCC, 0);
    crate::platform::write_u32(0x8042_9CD0, 0);
    crate::platform::write_u32(0x8042_9CD4, 0);
    crate::platform::write_u32(0x8042_9CD8, 0);
    crate::platform::write_u32(0x8042_9CDC, 0);
    crate::platform::write_u32(0x8042_9CE0, 0); // r13-0x59A0
    crate::platform::write_u32(0x8035_4EB0, 0);
    crate::platform::write_u32(0x8035_4EC0, 0);
    crate::platform::write_u32(0x8035_4EB4, 0);
    crate::platform::write_u32(0x8035_4EC4, 0);
    crate::platform::write_u32(0x8035_4EB8, 0);
    crate::platform::write_u32(0x8035_4EC8, 0);
    crate::platform::write_u32(0x8035_4EBC, 0);
    crate::platform::write_u32(0x8035_4ECC, 0);
    crate::platform::write_u32(0x8042_9CE4, 0); // r13-0x599C
    crate::platform::call0(0x8006_0EF0);
    crate::platform::write_u32(0x8042_9CEC, 0); // r13-0x5994
    crate::platform::call1(0x8005_B430, crate::platform::read_u32(0x8042_9C94)); // r13-0x59EC
    crate::platform::call1(0x800C_E860, crate::platform::read_u32(0x8042_9FB0)); // r13-0x56D0
}

/// Does nothing.
///
/// # Original
/// - Address: `0x8005ECA0`, 4 B
/// - daPyMng_c::exitStage
/// - observed: the single word `blr`.
///
/// # Confidence
/// high - one `blr`.
///
/// Symbol: `daPyMng_c::exitStage()`
pub unsafe fn da_py_mng_exit_stage() {}

/// Returns entry `index` of the word table `0x80354E30`.
///
/// # Original
/// - Address: `0x800601E0`, 20 B
/// - daPyMng_c::getCourseInListPlrNo
/// - observed: `rlwinm r0,r3,2,0,29`, `lwzx r3,r4,r0` with
///   `r4 = 0x80354E30`.
///
/// # Confidence
/// high - literal.
///
/// Symbol: `daPyMng_c::getCourseInListPlrNo(int)`
pub unsafe fn da_py_mng_get_course_in_list_plr_no(index: u32) -> u32 {
    crate::platform::read_u32(0x8035_4E30u32.wrapping_add(index << 2) as usize)
}

/// Runs vtable slot `+0xD8` on every player found by the ids at
/// `0x80354E20[0..4]`, then on the four players `0x8005F900(i)` returns.
///
/// # Original
/// - Address: `0x80060970`, 152 B
/// - daPyMng_c::executeLastPlayer
/// - observed: `bl 0x80162D00` with `r3 = 0x80354E20[i]`; `lwz r12,0x60(r3)`,
///   `lwz r12,0xD8(r12)`, `bctrl` with `r3` = the actor; second loop
///   `bl 0x8005F900(i)`, same slot.
///
/// # Confidence
/// high - literal.
///
/// Symbol: `daPyMng_c::executeLastPlayer()`
pub unsafe fn da_py_mng_execute_last_player() {
    for i in 0..4usize {
        let actor = crate::platform::call1(0x8016_2D00, crate::platform::read_u32(0x8035_4E20 + i * 4));
        if actor != 0 {
            let table = crate::platform::read_u32(actor as usize + DAcPy::OFFSET_VPTR) as usize;
            crate::platform::call1(ActUnkDaPyMngExecuteLastPlayerTableArr::at(table).unk_d8() as usize, actor);
        }
    }
    for i in 0..4u32 {
        let actor = crate::platform::call1(0x8005_F900, i);
        if actor != 0 {
            let table = crate::platform::read_u32(actor as usize + DAcPy::OFFSET_VPTR) as usize;
            crate::platform::call1(ActUnkDaPyMngExecuteLastPlayerTableArr::at(table).unk_d8() as usize, actor);
        }
    }
}

/// Runs vtable slot `+0xDC` on every player found by the ids at
/// `0x80354E20[0..4]`, then on the four players `0x8005F900(i)` returns.
///
/// # Original
/// - Address: `0x80060A10`, 152 B
/// - daPyMng_c::executeLastAll
/// - observed: the same two loops as `0x80060970` with `lwz r12,0xDC(r12)`.
///
/// # Confidence
/// high - literal.
///
/// Symbol: `daPyMng_c::executeLastAll()`
pub unsafe fn da_py_mng_execute_last_all() {
    for i in 0..4usize {
        let actor = crate::platform::call1(0x8016_2D00, crate::platform::read_u32(0x8035_4E20 + i * 4));
        if actor != 0 {
            let table = crate::platform::read_u32(actor as usize + DAcPy::OFFSET_VPTR) as usize;
            crate::platform::call1(ActUnkDaPyMngExecuteLastAllTableArr::at(table).unk_dc() as usize, actor);
        }
    }
    for i in 0..4u32 {
        let actor = crate::platform::call1(0x8005_F900, i);
        if actor != 0 {
            let table = crate::platform::read_u32(actor as usize + DAcPy::OFFSET_VPTR) as usize;
            crate::platform::call1(ActUnkDaPyMngExecuteLastAllTableArr::at(table).unk_dc() as usize, actor);
        }
    }
}
