//! `daPyDemoMng_c`: 46 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8005b780ThisArr, ActUnk8005b8a0ManagerArr, ActUnk8005bcf0ThisArr, ActUnk8005c1a0ThisArr, ActUnk8005c2b0PositionAddrArr, ActUnk8005d050ObjectArr, ActUnk8005d100ThisArr, RecW103SlotOrder80354e30};
use crate::game::layouts::{FBase};
use crate::game::layouts::{PlUnk8005c830, PlUnk8042a1f0};
use crate::game::layouts::{DInfo, PlUnk8042a070};
use crate::game::layouts::{DActor, DBaseActor, DaPlBase, DaPyDemoMng};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005D050 - publish a byte into the first empty +0x70 slot
// ---------------------------------------------------------------------------

/// Scans the four words at `+0x70` for the first `0xFFFF_FFFF` and stores
/// `value` into it as a `u32`.
///
/// # Original
/// - Ghidra: `FUN_8005D050` at `0x8005D050` (64 bytes)
/// - Symbol: `daPyDemoMng_c::setCourseOutList(signed char)`
/// - Evidence: `work/ghidra/main-gb/export/8005d050_FUN_8005d050.c`
///
/// # Arguments
/// - `object`: test-publish object with four words at `+0x70`.
/// - `value`: byte value stored as a signed word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the first empty `+0x70` slot word; no write when all four are full.
///
/// # Safety
/// `object` must be writable through `+0x7C`.
///
/// # Confidence
/// high - the four-slot scan and the `0xFFFF_FFFF` sentinel are exact.
pub unsafe fn da_py_demo_mng_set_course_out_list(object: usize, value: u32) {
    let mut slot = 0usize;
    loop {
        if ActUnk8005d050ObjectArr::at(object).arr_70_x4(slot) == 0xFFFF_FFFF {
            ActUnk8005d050ObjectArr::at(object).set_arr_70_x4(slot, value as i8 as i32 as u32);
            return;
        }
        slot += 1;
        if slot == 4 {
            return;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005D090 - value matches the +0x60 word (or the word is empty)
// ---------------------------------------------------------------------------

/// Returns `0` when `+0x60` holds neither `0xFFFF_FFFF` nor `value`, and `1`
/// otherwise.
///
/// # Original
/// - Ghidra: `FUN_8005D090` at `0x8005D090` (40 bytes)
/// - Symbol: `daPyDemoMng_c::checkDemoNo(signed char)`
/// - Evidence: `work/ghidra/main-gb/export/8005d090_FUN_8005d090.c`
///
/// # Arguments
/// - `object`: test-publish object holding the word at `+0x60`.
/// - `value`: word compared against `+0x60`.
///
/// # Returns
/// `1` when `+0x60 == 0xFFFF_FFFF || +0x60 == value`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the double-compare and the sentinel are exact.
pub unsafe fn da_py_demo_mng_check_demo_no(object: usize, value: u32) -> u32 {
    let current = DaPyDemoMng::at(object).unk_60();
    if current != 0xFFFF_FFFF && current != value {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x8005C930 - "no slot is blocked" predicate
// ---------------------------------------------------------------------------

/// Returns `0` when at least one present slot reports a cleared damage state,
/// and `1` when the manager is idle or every present slot is blocked.
///
/// # Original
/// - Ghidra: `FUN_8005C930` at `0x8005C930` (160 bytes)
/// - Symbol: `daPyDemoMng_c::startControlDemoAll()`
/// - Evidence: `work/ghidra/main-gb/export/8005c930_FUN_8005c930.c`
///
/// # Arguments
/// None; the manager word and the slot mask are SDA globals.
///
/// # Returns
/// `1` when the guard word is zero or all present slots are blocked, `0`
/// otherwise (the export computes it as `(u32)(-flag) >> 31`).
///
/// # Side effects
/// Calls `0x8005FB90` and `0x80051E70` once per present slot.
///
/// # Safety
/// The SDA word/mask must be readable and each resolved slot must be a live
/// player object.
///
/// # Confidence
/// medium - the mask, loop and `>> 31` are literal; `0x80051E70` is shown
/// without its slot argument, which is restored here from the loop index.
pub unsafe fn da_py_demo_mng_start_control_demo_all() -> u32 {
    if platform::read_u32(W18_MODE_80429CA0) == 0 {
        return 0;
    }
    let mut blocked = true;
    let mut index = 0u32;
    loop {
        let bit = 1u32.checked_shl(index).unwrap_or(0);
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
            if object != 0 && crate::platform::call1(0x8005_1E70, object as u32) == 0 {
                blocked = false;
            }
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
    ((u32::wrapping_neg(blocked as u32)) >> 31) as u32
}

// ---------------------------------------------------------------------------
// 0x8005CA50 - notify every present slot
// ---------------------------------------------------------------------------

/// Calls `da_pl_base_end_control_demo` on every present slot.
///
/// # Original
/// - Ghidra: `FUN_8005CA50` at `0x8005CA50` (120 bytes)
/// - Symbol: `daPyDemoMng_c::endControlDemoAll(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005ca50_FUN_8005ca50.c`
///
/// # Arguments
/// - `_manager`: unused by the body; the manager pointer is threaded through
///   this family of helpers but read from SDA instead.
/// - `_value`: unused. Ghidra prints it as a second argument of the
///   `0x80051EF0` call, but that callee's own export takes only `r3`, so this
///   is the caller's still-live `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005FB90` and `0x80051EF0` once per present slot.
///
/// # Safety
/// Same requirements as [`da_py_demo_mng_start_control_demo_all`].
///
/// # Confidence
/// medium - the mask and loop are exact; the extra call argument is discarded
/// because the callee does not consume it.
pub unsafe fn da_py_demo_mng_end_control_demo_all(_manager: usize, _value: u32) {
    let mut index = 0u32;
    loop {
        let bit = 1u32.checked_shl(index).unwrap_or(0);
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
            if object != 0 {
                da_pl_base_end_control_demo(object);
            }
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005CAD0 - count slots in damage mode 4
// ---------------------------------------------------------------------------

/// Counts the present slots for which `da_pl_base_is_demo_type(slot, 4)` is non-zero.
///
/// # Original
/// - Ghidra: `FUN_8005CAD0` at `0x8005CAD0` (136 bytes)
/// - Symbol: `daPyDemoMng_c::getControlDemoPlayerNum() const`
/// - Evidence: `work/ghidra/main-gb/export/8005cad0_FUN_8005cad0.c`
///
/// # Arguments
/// None; the mask is an SDA global.
///
/// # Returns
/// Number of present slots in mode `4`, in the range `0..=4`.
///
/// # Side effects
/// Calls `0x8005FB90` and `0x8004DB40` once per present slot.
///
/// # Safety
/// Same requirements as [`da_py_demo_mng_start_control_demo_all`].
///
/// # Confidence
/// high - mask test, loop bound, mode word and increment are literal.
pub unsafe fn da_py_demo_mng_get_control_demo_player_num() -> i32 {
    let mut count = 0i32;
    let mut index = 0u32;
    loop {
        let bit = 1u32.checked_shl(index).unwrap_or(0);
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
            if object != 0 && da_pl_base_is_demo_type(object, 4) != 0 {
                count += 1;
            }
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
    count
}

// ---------------------------------------------------------------------------
// 0x8005CB60 - write both manager limit words
// ---------------------------------------------------------------------------

/// Stores `value` at `+0x80` and `+0x90`, the two manager limit words.
///
/// # Original
/// - Ghidra: `FUN_8005CB60` at `0x8005CB60` (12 bytes)
/// - Symbol: `daPyDemoMng_c::setBossDownPlayerNo(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005cb60_FUN_8005cb60.c`
///
/// # Arguments
/// - `manager`: manager object.
/// - `value`: word stored at both offsets.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two word stores.
///
/// # Safety
/// `manager` must be writable at `+0x80` and `+0x90`.
///
/// # Confidence
/// high - both offsets and the store order are literal.
pub unsafe fn da_py_demo_mng_set_boss_down_player_no(manager: usize, value: u32) {
    DaPyDemoMng::at(manager).set_unk_90(value);
    DaPyDemoMng::at(manager).set_unk_80(value);
}

// ---------------------------------------------------------------------------
// 0x8005CB70 - clear event flag 0x5F on unblocked slots
// ---------------------------------------------------------------------------

/// Clears event flag `0x5F` on every present slot that is *not* in mode `4`.
///
/// # Original
/// - Ghidra: `FUN_8005CB70` at `0x8005CB70` (140 bytes)
/// - Symbol: `daPyDemoMng_c::onLandStopReq()`
/// - Evidence: `work/ghidra/main-gb/export/8005cb70_FUN_8005cb70.c`
///
/// # Arguments
/// None; the mask is an SDA global.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005FB90`, `0x8004DB40` and `0x80056C70` per present slot.
///
/// # Safety
/// Same requirements as [`da_py_demo_mng_start_control_demo_all`].
///
/// # Confidence
/// high - the three-part guard and the flag byte `0x5F` are literal.
pub unsafe fn da_py_demo_mng_on_land_stop_req() {
    let mut index = 0u32;
    loop {
        let bit = 1u32.checked_shl(index).unwrap_or(0);
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
            if object != 0 && crate::platform::call2(0x8004_DB40, object as u32, 4) == 0 {
                crate::platform::call2(0x8005_6C70, object as u32, 0x5F);
            }
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005CC00 - "all slots ready" predicate with damage bookkeeping
// ---------------------------------------------------------------------------

/// Returns `0` when some present slot fails `0x80052470` or is not in mode `4`,
/// and `1` when the guard word is zero or every present slot passes.
///
/// A slot that is *not* in mode `4` additionally has `0x80051E70` called on it,
/// which is where the export's nested branch comes from.
///
/// # Original
/// - Ghidra: `FUN_8005CC00` at `0x8005CC00` (208 bytes)
/// - Symbol: `daPyDemoMng_c::startControlDemoLandPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8005cc00_FUN_8005cc00.c`
///
/// # Arguments
/// None; the guard word and mask are SDA globals.
///
/// # Returns
/// `1` when the guard word is zero or all present slots passed, `0` otherwise.
///
/// # Side effects
/// Calls `0x8005FB90`, `0x80052470`, `0x8004DB40` and `0x80051E70`.
///
/// # Safety
/// Same requirements as [`da_py_demo_mng_start_control_demo_all`].
///
/// # Confidence
/// medium - the branch order is literal; `0x80052470` is shown without its
/// slot argument, restored here from the loop index.
pub unsafe fn da_py_demo_mng_start_control_demo_land_player() -> u32 {
    if platform::read_u32(W18_MODE_80429CA0) == 0 {
        return 0;
    }
    let mut ready = true;
    let mut index = 0u32;
    loop {
        let bit = 1u32.checked_shl(index).unwrap_or(0);
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
            if object != 0 {
                if da_pl_base_is_boss_demo_land(object) == 0 {
                    ready = false;
                } else if da_pl_base_is_demo_type(object, 4) == 0 {
                    da_pl_base_start_control_demo(object);
                    ready = false;
                }
            }
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
    ((u32::wrapping_neg(ready as u32)) >> 31) as u32
}

// ---------------------------------------------------------------------------
// 0x8005CDD0 - "some present slot is still busy" predicate
// ---------------------------------------------------------------------------

/// Returns `0` when a present slot reports `0x80052470(slot) == 0`, and `1`
/// when all four slots were examined without finding one.
///
/// Slots whose presence bit is clear, or that resolve to zero, are skipped.
///
/// # Original
/// - Ghidra: `FUN_8005CDD0` at `0x8005CDD0` (124 bytes)
/// - Symbol: `daPyDemoMng_c::isLandAll()`
/// - Evidence: `work/ghidra/main-gb/export/8005cdd0_FUN_8005cdd0.c`
///
/// # Arguments
/// None; the mask is an SDA global.
///
/// # Returns
/// `0` on the first busy slot, `1` after all four slots are clear.
///
/// # Side effects
/// Calls `0x8005FB90` and `0x80052470` per present slot.
///
/// # Safety
/// Same requirements as [`da_py_demo_mng_start_control_demo_all`].
///
/// # Confidence
/// medium - the inverted `while` guard is literal; `0x80052470` is shown
/// without its slot argument, restored here.
pub unsafe fn da_py_demo_mng_is_land_all() -> u32 {
    let mut index = 0u32;
    loop {
        let bit = 1u32.checked_shl(index).unwrap_or(0);
        let mut proceed = true;
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
            if object != 0 && da_pl_base_is_boss_demo_land(object) == 0 {
                proceed = false;
            }
        }
        if !proceed {
            return 0;
        }
        index += 1;
        if index > 3 {
            return 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005CE50 - send a selector to every present slot
// ---------------------------------------------------------------------------

/// Calls `da_pl_base_set_anime_play_standard_type(slot, selector)` on every present slot.
///
/// # Original
/// - Ghidra: `FUN_8005CE50` at `0x8005CE50` (120 bytes)
/// - Symbol: `daPyDemoMng_c::UNDEF_8005CE50(s32 param)`
/// - Evidence: `work/ghidra/main-gb/export/8005ce50_FUN_8005ce50.c`
///
/// # Arguments
/// - `_manager`: unused by the body (see [`da_py_demo_mng_end_control_demo_all`]).
/// - `selector`: forwarded unchanged to every present slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005FB90` and `0x80052290` per present slot.
///
/// # Safety
/// Same requirements as [`da_py_demo_mng_start_control_demo_all`].
///
/// # Confidence
/// high - the mask test, loop and forwarded selector are literal.
pub unsafe fn da_py_demo_mng_undef_8005_ce50(_manager: usize, selector: u32) {
    let mut index = 0u32;
    loop {
        let bit = 1u32.checked_shl(index).unwrap_or(0);
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
            if object != 0 {
                crate::platform::call2(0x8005_2290, object as u32, selector as u32);
            }
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005CED0 - advance the manager out of state 1
// ---------------------------------------------------------------------------

/// Caches the first busy slot in `+0x8C` and, once every slot is clear, moves
/// the state word from `1` to `2`.
///
/// In state `0` the cache is reset to `-1`. In state `1` the cache is filled
/// once (only while it still holds `-1`), then [`da_py_demo_mng_is_land_all`] is polled; on
/// success [`da_py_demo_mng_undef_8005_ce50`] sends selector `1` and the state becomes `2`.
///
/// # Original
/// - Ghidra: `FUN_8005CED0` at `0x8005CED0` (216 bytes)
/// - Symbol: `daPyDemoMng_c::executeStartToride()`
/// - Evidence: `work/ghidra/main-gb/export/8005ced0_FUN_8005ced0.c`
///
/// # Arguments
/// - `manager`: manager object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8C` and `+0x08`; calls `0x8005FB90`, `0x80052470`,
/// [`da_py_demo_mng_is_land_all`] and [`da_py_demo_mng_undef_8005_ce50`].
///
/// # Safety
/// `manager` must be writable at `+0x08`/`+0x8C`; slot objects must be live.
///
/// # Confidence
/// medium - states, cache word and `-1` sentinel are literal; `0x80052470` is
/// shown without its slot argument, restored here.
pub unsafe fn da_py_demo_mng_execute_start_toride(manager: usize) {
    let state = DaPyDemoMng::at(manager).unk_8();
    if state == 0 {
        DaPyDemoMng::at(manager).set_unk_8c(0xFFFF_FFFF);
    } else if state == 1 {
        if DaPyDemoMng::at(manager).unk_8c() == 0xFFFF_FFFF {
            let mut index = 0u32;
            loop {
                let bit = 1u32.checked_shl(index).unwrap_or(0);
                if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
                    let object = platform::call1(SLOT_LOOKUP_8005FB90, index) as usize;
                    if object != 0 && da_pl_base_is_boss_demo_land(object) != 0 {
                        DaPyDemoMng::at(manager).set_unk_8c(index);
                        break;
                    }
                }
                index += 1;
                if index >= 4 {
                    break;
                }
            }
        }
        if da_py_demo_mng_is_land_all() != 0 {
            da_py_demo_mng_undef_8005_ce50(manager, 1);
            DaPyDemoMng::at(manager).set_unk_8(2);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005CFB0 - per-frame manager tick
// ---------------------------------------------------------------------------

/// Advances the manager one step, depending on its state word.
///
/// * `0` - [`da_py_demo_mng_on_land_stop_req`] then state `1`.
/// * `1` - [`da_py_demo_mng_start_control_demo_land_player`]; on success `0x80102220` runs and the state is `2`.
/// * `3` - selector `2` to the slots, then state `4`.
/// * `5` - selector `3` to the slots, then state `6`.
///
/// States `2`, `4` and `6` are terminal for this body.
///
/// # Original
/// - Ghidra: `FUN_8005CFB0` at `0x8005CFB0` (160 bytes)
/// - Symbol: `daPyDemoMng_c::executeEndToride()`
/// - Evidence: `work/ghidra/main-gb/export/8005cfb0_FUN_8005cfb0.c`
///
/// # Arguments
/// - `manager`: manager object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x08` and calls `0x8005CB70`, `0x8005CC00`, `0x80102220` and
/// [`da_py_demo_mng_undef_8005_ce50`].
///
/// # Safety
/// `manager` must be writable at `+0x08`; the slot objects must be live.
///
/// # Confidence
/// high - the four handled states and their new values are literal.
pub unsafe fn da_py_demo_mng_execute_end_toride(manager: usize) {
    let state = DaPyDemoMng::at(manager).unk_8();
    if state == 0 {
        da_py_demo_mng_on_land_stop_req();
        DaPyDemoMng::at(manager).set_unk_8(1);
    } else if state == 1 {
        if da_py_demo_mng_start_control_demo_land_player() != 0 {
            crate::engine::globals::d_sc_stage_replay_end();
            DaPyDemoMng::at(manager).set_unk_8(2);
        }
    } else if state == 3 {
        da_py_demo_mng_undef_8005_ce50(manager, 2);
        DaPyDemoMng::at(manager).set_unk_8(4);
    } else if state == 5 {
        da_py_demo_mng_undef_8005_ce50(manager, 3);
        DaPyDemoMng::at(manager).set_unk_8(6);
    }
}

// ---------------------------------------------------------------------------
// 0x8005D0C0 - read the manager word at +0x64
// ---------------------------------------------------------------------------

/// Returns the manager word at `+0x64`.
///
/// # Original
/// - Ghidra: `FUN_8005D0C0` at `0x8005D0C0` (8 bytes)
/// - Symbol: `daPyDemoMng_c::getNextDemoNo()`
/// - Evidence: `work/ghidra/main-gb/export/8005d0c0_FUN_8005d0c0.c`
///
/// # Arguments
/// - `manager`: manager object.
///
/// # Returns
/// The word at `+0x64` (`+100` in the export).
///
/// # Side effects
/// None.
///
/// # Safety
/// `manager` must be readable at `+0x64`.
///
/// # Confidence
/// high - single load.
pub unsafe fn da_py_demo_mng_get_next_demo_no(manager: usize) -> u32 {
    DaPyDemoMng::at(manager).unk_64()
}

// ---------------------------------------------------------------------------
// 0x8005D0D0 - shift the three-word history at +0x64/+0x68/+0x6C
// ---------------------------------------------------------------------------

/// Shifts the three-word history at `+0x64`/`+0x68`/`+0x6C` into
/// `+0x60`/`+0x64`/`+0x68` and marks the newest entry empty with `-1`.
///
/// # Original
/// - Ghidra: `FUN_8005D0D0` at `0x8005D0D0` (36 bytes)
/// - Symbol: `daPyDemoMng_c::turnNextDemoNo()`
/// - Evidence: `work/ghidra/main-gb/export/8005d0d0_FUN_8005d0d0.c`
///
/// # Arguments
/// - `manager`: manager object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four word stores, in the export's order: `+0x60`, `+0x64`, `+0x68`, then
/// the `-1` sentinel at `+0x6C`.
///
/// # Safety
/// `manager` must be writable over `+0x60..+0x70`.
///
/// # Confidence
/// high - the four stores and the sentinel are literal.
pub unsafe fn da_py_demo_mng_turn_next_demo_no(manager: usize) {
    DaPyDemoMng::at(manager).set_unk_60(DaPyDemoMng::at(manager).unk_64());
    DaPyDemoMng::at(manager).set_unk_64(DaPyDemoMng::at(manager).unk_68());
    DaPyDemoMng::at(manager).set_unk_68(DaPyDemoMng::at(manager).unk_6c());
    DaPyDemoMng::at(manager).set_unk_6c(0xFFFF_FFFF);
}

// ---------------------------------------------------------------------------
// 0x8005B3A0 - construct the manager and publish it in SDA
// ---------------------------------------------------------------------------

/// Installs the class vtable `DAT_80309718` at `+0x00`, publishes `this` in the
/// SDA pointer `0x80429C94`, and runs the field initialiser.
///
/// # Original
/// - Ghidra: `FUN_8005B3A0` at `0x8005B3A0` (64 bytes)
/// - Symbol: `daPyDemoMng_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005b3a0_FUN_8005b3a0.c`
///
/// # Arguments
/// - `this`: storage for the manager object.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Writes the vtable word and the SDA pointer `0x80429C94`, then clears the
/// whole field block through [`da_py_demo_mng_init`].
///
/// # Safety
/// `this` must be writable for the full `+0x94` layout and the SDA word must be
/// writable.
///
/// # Confidence
/// high - the vtable store, the SDA store and the init call are literal; the
/// export prints the init call without an argument, and `r3` is still `this`.
pub unsafe fn da_py_demo_mng_ctor(this: usize) -> usize {
    FBase::at(this).set_id(W74_MANAGER_VTABLE_80309718 as u32);
    platform::write_u32(MANAGER_80429C94, this as u32);
    da_py_demo_mng_init(this);
    this
}

// ---------------------------------------------------------------------------
// 0x8005B3E0 - clear the SDA pointer and optionally free the manager
// ---------------------------------------------------------------------------

/// Zeroes the SDA pointer `0x80429C94` and frees `this` when `destroy` is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_8005B3E0` at `0x8005B3E0` (72 bytes)
/// - Symbol: `daPyDemoMng_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8005b3e0_FUN_8005b3e0.c`
///
/// # Arguments
/// - `this`: manager to release, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Clears the SDA pointer and may call the deallocator `0x802B9280`. The SDA
/// store happens before the `destroy` test, exactly as in the export.
///
/// # Safety
/// The SDA word must be writable; `this` must be accepted by `0x802B9280`.
///
/// # Confidence
/// high - the comma-expression order and both stores are literal.
pub unsafe fn da_py_demo_mng_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::write_u32(MANAGER_80429C94, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8005B430 - re-initialise the manager and invalidate +0x80
// ---------------------------------------------------------------------------

/// Runs the field initialiser and then stores `-1` in the word at `+0x80`.
///
/// # Original
/// - Ghidra: `FUN_8005B430` at `0x8005B430` (52 bytes)
/// - Symbol: `daPyDemoMng_c::initStage()`
/// - Evidence: `work/ghidra/main-gb/export/8005b430_FUN_8005b430.c`
///
/// # Arguments
/// - `this`: manager to reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the full field block through [`da_py_demo_mng_init`] and writes `+0x80`.
///
/// # Safety
/// `this` must be writable for the full `+0x94` layout.
///
/// # Confidence
/// high - one call plus one store; the call's receiver is the still-live `r3`.
pub unsafe fn da_py_demo_mng_init_stage(this: usize) {
    da_py_demo_mng_init(this);
    DaPyDemoMng::at(this).set_unk_80(0xFFFF_FFFF);
}

// ---------------------------------------------------------------------------
// 0x8005B470 - invalidate the slot ids and two counters
// ---------------------------------------------------------------------------

/// Clears `+0x42`, zeroes `+0x88` and marks all four slot ids at `+0x20` as
/// empty.
///
/// # Original
/// - Ghidra: `FUN_8005B470` at `0x8005B470` (36 bytes)
/// - Symbol: `daPyDemoMng_c::initCourseIn()`
/// - Evidence: `work/ghidra/main-gb/export/8005b470_FUN_8005b470.c`
///
/// # Arguments
/// - `this`: manager to clear.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six stores; the field block at `+0x00..+0x1C` is left untouched.
///
/// # Safety
/// `this` must be writable at `+0x20..+0x2C`, `+0x42` and `+0x88`.
///
/// # Confidence
/// high - every offset and the `-1` sentinel are literal.
pub unsafe fn da_py_demo_mng_init_course_in(this: usize) {
    DaPyDemoMng::at(this).set_unk_42(0);
    DaPyDemoMng::at(this).set_unk_88(0);
    DaPyDemoMng::at(this).set_unk_20(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_24(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_28(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_2c(0xFFFF_FFFF);
}

// ---------------------------------------------------------------------------
// 0x8005B4A0 - initialise every manager field
// ---------------------------------------------------------------------------

/// Clears the manager's counters, marks the four slot ids empty, and seeds the
/// six "no target" words from the SDA default at `0x8042BA18`.
///
/// Stores are kept in the export's order, which is *not* address order: the
/// `+0x80`/`+0x84`/`+0x88` results are written before the `+0x58..+0x7C`
/// block. `-1` means "no result yet".
///
/// # Original
/// - Ghidra: `FUN_8005B4A0` at `0x8005B4A0` (176 bytes)
/// - Symbol: `daPyDemoMng_c::init()`
/// - Evidence: `work/ghidra/main-gb/export/8005b4a0_FUN_8005b4a0.c`
///
/// # Arguments
/// - `this`: manager to initialise.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// 40 stores across `+0x04..+0x94`, plus one read of the SDA word.
///
/// # Safety
/// `this` must be writable for the full `+0x94` layout.
///
/// # Confidence
/// high - every offset, byte store and `-1` is literal. The SDA word at
/// `0x8042BA18` is copied verbatim; its meaning is `// unknown:`.
pub unsafe fn da_py_demo_mng_init(this: usize) {
    let default = platform::read_u32(W74_DEFAULT_8042BA18);
    // observed: seven zeroed words at +0x04..+0x1C.
    DaPyDemoMng::at(this).set_unk_4(0);
    DaPyDemoMng::at(this).set_unk_8(0);
    DaPyDemoMng::at(this).set_unk_c(0);
    DaPyDemoMng::at(this).set_unk_10(0);
    DaPyDemoMng::at(this).set_unk_14(0);
    DaPyDemoMng::at(this).set_unk_18(0);
    DaPyDemoMng::at(this).set_unk_1c(0);
    // observed: the four slot ids start empty.
    DaPyDemoMng::at(this).set_unk_20(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_24(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_28(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_2c(0xFFFF_FFFF);
    // observed: first three-float block, seeded from the SDA default.
    DaPyDemoMng::at(this).set_unk_30(f32::from_bits(default));
    DaPyDemoMng::at(this).set_unk_34(f32::from_bits(default));
    DaPyDemoMng::at(this).set_unk_38(f32::from_bits(default));
    DaPyDemoMng::at(this).set_unk_3c(0);
    // observed: six flag bytes +0x40..+0x45.
    DaPyDemoMng::at(this).set_unk_40(0);
    DaPyDemoMng::at(this).set_unk_41(0);
    DaPyDemoMng::at(this).set_unk_42(0);
    DaPyDemoMng::at(this).set_unk_43(0);
    DaPyDemoMng::at(this).set_unk_44(0);
    DaPyDemoMng::at(this).set_unk_45(0);
    // observed: second three-float block.
    DaPyDemoMng::at(this).set_unk_48(f32::from_bits(default));
    DaPyDemoMng::at(this).set_unk_4c(f32::from_bits(default));
    DaPyDemoMng::at(this).set_unk_50(default);
    DaPyDemoMng::at(this).set_unk_54(0);
    // observed: the export writes +0x84/+0x88 first...
    DaPyDemoMng::at(this).set_unk_84(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_88(0);
    // ...then the +0x58..+0x7C block...
    DaPyDemoMng::at(this).set_unk_58(0);
    DaPyDemoMng::at(this).set_unk_5c(0);
    DaPyDemoMng::at(this).set_unk_60(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_70(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_64(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_74(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_68(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_78(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_6c(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_7c(0xFFFF_FFFF);
    // ...and the trailing results.
    DaPyDemoMng::at(this).set_unk_8c(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_90(0xFFFF_FFFF);
    DaPyDemoMng::at(this).set_unk_94(0);
}

// ---------------------------------------------------------------------------
// 0x8005B550 - per-frame tick of the manager state word
// ---------------------------------------------------------------------------

/// Ages the hold counter and the countdown, then calls the handler selected by
/// the state word at `+0x04`.
///
/// State `1` runs [`da_py_demo_mng_execute_goal_demo`], `2` runs `0x8005C410`, `4` runs
/// [`da_py_demo_mng_execute_start_toride`] and `5` runs [`da_py_demo_mng_execute_end_toride`]; any other value does nothing.
///
/// # Original
/// - Ghidra: `FUN_8005B550` at `0x8005B550` (96 bytes)
/// - Symbol: `daPyDemoMng_c::update()`
/// - Evidence: `work/ghidra/main-gb/export/8005b550_FUN_8005b550.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May increment `+0x54`, may decrement `+0x0C`, and calls one state handler.
///
/// # Safety
/// `this` must be a live manager in SDA `0x80429C94`; the handler reachable for
/// state `2` is not translated here and is called by address.
///
/// # Confidence
/// medium - the four guards, the two counter updates and the dispatch table are
/// literal; `0x8005C410` stays an address call because its 692-byte body is not
/// part of this pass.
pub unsafe fn da_py_demo_mng_update(this: usize) {
    if DaPyDemoMng::at(this).unk_54() != 0 {
        let hold = DaPyDemoMng::at(this).unk_54().wrapping_add(1);
        DaPyDemoMng::at(this).set_unk_54(hold);
    }
    if DaPyDemoMng::at(this).unk_c() != 0 {
        let countdown = DaPyDemoMng::at(this).unk_c().wrapping_sub(1);
        DaPyDemoMng::at(this).set_unk_c(countdown);
    }
    match DaPyDemoMng::at(this).unk_4() {
        1 => da_py_demo_mng_execute_goal_demo(this),
        2 => {
            platform::call1(W74_STATE_2_8005C410, this as u32);
        }
        4 => da_py_demo_mng_execute_start_toride(this),
        5 => da_py_demo_mng_execute_end_toride(this),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x8005B5C0 - write the state pair
// ---------------------------------------------------------------------------

/// Stores the two-word state pair at `+0x04` and `+0x08`.
///
/// # Original
/// - Ghidra: `FUN_8005B5C0` at `0x8005B5C0` (12 bytes)
/// - Symbol: `daPyDemoMng_c::setDemoMode(daPyDemoMng_c::Mode_e, int)`
/// - Evidence: `work/ghidra/main-gb/export/8005b5c0_FUN_8005b5c0.c`
///
/// # Arguments
/// - `this`: manager.
/// - `state`: new value for `+0x04`.
/// - `phase`: new value for `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two word stores.
///
/// # Safety
/// `this` must be writable at `+0x04` and `+0x08`.
///
/// # Confidence
/// high - the body is two stores, no branches.
pub unsafe fn da_py_demo_mng_set_demo_mode(this: usize, state: u32, phase: u32) {
    DaPyDemoMng::at(this).set_unk_4(state);
    DaPyDemoMng::at(this).set_unk_8(phase);
}

// ---------------------------------------------------------------------------
// 0x8005B5D0 - notify every present slot and idle the manager
// ---------------------------------------------------------------------------

/// Calls [`da_py_demo_mng_end_control_demo_all`] on the manager and then clears the state word.
///
/// # Original
/// - Ghidra: `FUN_8005B5D0` at `0x8005B5D0` (52 bytes)
/// - Symbol: `daPyDemoMng_c::releaseDemoMode(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005b5d0_FUN_8005b5d0.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005CA50` and writes `+0x04 = 0`.
///
/// # Safety
/// Same requirements as [`da_py_demo_mng_end_control_demo_all`].
///
/// # Confidence
/// high - the call and the store are literal; [`da_py_demo_mng_end_control_demo_all`] ignores its
/// second argument, which is passed as `0` here.
pub unsafe fn da_py_demo_mng_release_demo_mode(this: usize) {
    da_py_demo_mng_end_control_demo_all(this, 0);
    DaPyDemoMng::at(this).set_unk_4(0);
}

// ---------------------------------------------------------------------------
// 0x8005B610 - is the state word equal to this value?
// ---------------------------------------------------------------------------

/// Returns `1` when `state` equals the word at `+0x04`.
///
/// The export computes it as `countLeadingZeros(diff) >> 5`, which is `1`
/// exactly when the difference is zero.
///
/// # Original
/// - Ghidra: `FUN_8005B610` at `0x8005B610` (20 bytes)
/// - Symbol: `daPyDemoMng_c::isDemoMode(daPyDemoMng_c::Mode_e) const`
/// - Evidence: `work/ghidra/main-gb/export/8005b610_FUN_8005b610.c`
///
/// # Arguments
/// - `this`: manager.
/// - `state`: value to compare with `+0x04`.
///
/// # Returns
/// `1` on equality, `0` otherwise.
///
/// # Side effects
/// None; one read.
///
/// # Safety
/// `this + 0x04` must be readable.
///
/// # Confidence
/// high - the `clz(diff) >> 5` idiom is an equality test and the offset is
/// literal.
pub unsafe fn da_py_demo_mng_is_demo_mode_8005b610(this: usize, state: i32) -> u32 {
    (state == (DaPyDemoMng::at(this).unk_4()) as i32) as u32
}

// ---------------------------------------------------------------------------
// 0x8005B630 - is the manager in exactly this state pair?
// ---------------------------------------------------------------------------

/// Returns `1` when the word at `+0x04` equals `state` and the word at `+0x08`
/// equals `phase`.
///
/// # Original
/// - Ghidra: `FUN_8005B630` at `0x8005B630` (88 bytes)
/// - Symbol: `daPyDemoMng_c::isDemoMode(daPyDemoMng_c::Mode_e, int) const`
/// - Evidence: `work/ghidra/main-gb/export/8005b630_FUN_8005b630.c`
///
/// # Arguments
/// - `this`: manager.
/// - `state`: expected value of `+0x04`.
/// - `phase`: expected value of `+0x08`.
///
/// # Returns
/// `1` when both words match, `0` otherwise.
///
/// # Side effects
/// None; two reads.
///
/// # Safety
/// `this` must be readable at `+0x04` and `+0x08`.
///
/// # Confidence
/// high - the two tests and the short-circuit order are literal; the unprinted
/// arguments of `0x8005B610` are restored from the still-live `r3`/`r4`.
pub unsafe fn da_py_demo_mng_is_demo_mode_8005b630(this: usize, state: i32, phase: i32) -> u32 {
    if da_py_demo_mng_is_demo_mode_8005b610(this, state) == 0 || phase != (DaPyDemoMng::at(this).unk_8()) as i32 {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8005B690 - arm the 0x50-tick timer
// ---------------------------------------------------------------------------

/// Stores `0x50` in the timer word at `+0x3C`.
///
/// # Original
/// - Ghidra: `FUN_8005B690` at `0x8005B690` (12 bytes)
/// - Symbol: `daPyDemoMng_c::deleteNotGoalPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8005b690_FUN_8005b690.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `this + 0x3C` must be writable.
///
/// # Confidence
/// high - literal constant and offset.
pub unsafe fn da_py_demo_mng_delete_not_goal_player(this: usize) {
    DaPyDemoMng::at(this).set_unk_3c(0x50);
}

// ---------------------------------------------------------------------------
// 0x8005B6A0 - age the timer and release every carried actor when it expires
// ---------------------------------------------------------------------------

/// Decrements the timer at `+0x3C`; when it reaches zero, drops the low nibble
/// of the SDA flag byte `0x80429CF8` and asks the actors reached through the
/// two slot tables to release themselves.
///
/// Both loops call the actor's virtual slot `+0x12C`. The second loop only
/// fires for actors whose virtual slot `+0x6C` returns a string whose first
/// byte is `0xFF` (`-1` as a signed char).
///
/// # Original
/// - Ghidra: `FUN_8005B6A0` at `0x8005B6A0` (216 bytes)
/// - Symbol: `daPyDemoMng_c::calcNotGoalPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8005b6a0_FUN_8005b6a0.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x3C`, clears the low nibble of the SDA byte `0x80429CF8`, and
/// calls vtable slot `+0x12C` on up to eight actors.
///
/// # Safety
/// Every resolved actor must be live and hold a vtable at `+0x60`; the SDA byte
/// must be writable.
///
/// # Confidence
/// medium - the timer, the `0xF0` mask and both loops are literal; the two
/// resolver addresses and the meaning of slots `+0x6C`/`+0x12C` are inferred
/// from their use.
pub unsafe fn da_py_demo_mng_calc_not_goal_player(this: usize) {
    if DaPyDemoMng::at(this).unk_3c() == 0 {
        return;
    }
    let timer = DaPyDemoMng::at(this).unk_3c().wrapping_sub(1);
    DaPyDemoMng::at(this).set_unk_3c(timer);
    if timer != 0 {
        return;
    }
    // observed: only the low nibble of the SDA flag byte is cleared.
    let flags = platform::read_u8(BYTE_FLAGS_80429CF8) & 0xF0;
    platform::write_u8(BYTE_FLAGS_80429CF8, flags);
    // observed: first table (`0x80354E10`) through the primary resolver.
    let mut slot = 0u32;
    while slot < 4 {
        let actor = platform::call1(SLOT_LOOKUP_8005FB90, slot) as usize;
        if actor != 0 {
            call_actor_slot1(actor, 0x12C);
        }
        slot += 1;
    }
    // observed: second table (`0x80354E20`) through `0x8005FB70`, filtered by
    // the first byte of the name returned from slot `+0x6C`.
    slot = 0;
    while slot < 4 {
        let actor = platform::call1(W74_SLOT_ALT_8005FB70, slot) as usize;
        if actor != 0 {
            let name = call_actor_slot1(actor, 0x6C) as usize;
            if platform::read_u8(name) == 0xFF {
                call_actor_slot1(actor, 0x12C);
            }
        }
        slot += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8005B780 - reserve the first empty slot id
// ---------------------------------------------------------------------------

/// Stores `id` in the first `-1` entry of the four slot ids at `+0x20..+0x2C`.
///
/// # Original
/// - Ghidra: `FUN_8005B780` at `0x8005B780` (68 bytes)
/// - Symbol: `daPyDemoMng_c::setGoalDemoList(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005b780_FUN_8005b780.c`
///
/// # Arguments
/// - `this`: manager.
/// - `id`: actor slot id to store.
///
/// # Returns
/// The index `0..=3` that was claimed, or `-1` when all four are occupied.
///
/// # Side effects
/// One store on success.
///
/// # Safety
/// `this + 0x20..0x2C` must be readable and writable.
///
/// # Confidence
/// high - the sentinel, the unrolled search and the `-1` result are literal.
pub unsafe fn da_py_demo_mng_set_goal_demo_list(this: usize, id: i32) -> i32 {
    let mut index = 0usize;
    while index < 4 {
        if ActUnk8005b780ThisArr::at(this).arr_20_x4(index) == -1 {
            ActUnk8005b780ThisArr::at(this).set_arr_20_x4(index, id);
            return index as i32;
        }
        index += 1;
    }
    -1
}

// ---------------------------------------------------------------------------
// 0x8005B7D0 - does the occupied count match +0x1C?
// ---------------------------------------------------------------------------

/// Returns `1` when the count from `0x8005FFB0` equals the word at `+0x1C`.
///
/// # Original
/// - Ghidra: `FUN_8005B7D0` at `0x8005B7D0` (60 bytes)
/// - Symbol: `daPyDemoMng_c::isGoalAllEntryPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8005b7d0_FUN_8005b7d0.c`
///
/// # Arguments
/// - `this`: manager; only `+0x1C` is read.
///
/// # Returns
/// `1` when the counts match, `0` otherwise (`clz(diff) >> 5`).
///
/// # Side effects
/// Calls `0x8005FFB0`, which counts occupied slots.
///
/// # Safety
/// `this + 0x1C` must be readable and the slot tables behind `0x8005FFB0` must
/// be valid.
///
/// # Confidence
/// medium - the equality idiom and the offset are literal; `0x8005FFB0` is not
/// translated here and is called with no arguments, as the export shows.
pub unsafe fn da_py_demo_mng_is_goal_all_entry_player(this: usize) -> u32 {
    (call0_u32(W74_SLOT_COUNT_8005FFB0) == DaPyDemoMng::at(this).unk_1c()) as u32
}

// ---------------------------------------------------------------------------
// 0x8005B810 - one-shot sound cue on the start byte
// ---------------------------------------------------------------------------

/// Sets `+0x43` once and, on that first call only, asks the game-sound object
/// for a cue.
///
/// # Original
/// - Ghidra: `FUN_8005B810` at `0x8005B810` (32 bytes)
/// - Symbol: `daPyDemoMng_c::stopBgmGoalDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8005b810_FUN_8005b810.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x43` and calls `0x8019BD20(sound, 1)`.
///
/// # Safety
/// `this + 0x43` must be writable and the SDA sound object at `0x8042A4A8` must
/// be initialised, as required by [`crate::audio::ax::clear_scene_state_bit_8019bd20`].
///
/// # Confidence
/// high - the guard, the byte store, the SDA base and the cue id are literal.
pub unsafe fn da_py_demo_mng_stop_bgm_goal_demo(this: usize) {
    if DaPyDemoMng::at(this).unk_43() != 0 {
        return;
    }
    DaPyDemoMng::at(this).set_unk_43(1);
    let sound = platform::read_u32(W74_SOUND_8042A4A8);
    platform::in_frame(0x8019_BD20, || crate::audio::ax::clear_scene_state_bit_8019bd20(sound, 1));
}

// ---------------------------------------------------------------------------
// 0x8005B840 - previous slot id in the reservation order
// ---------------------------------------------------------------------------

/// Searches the occupied entries of the slot-id array for `id` and returns the
/// entry stored immediately before it.
///
/// # Original
/// - Ghidra: `FUN_8005B840` at `0x8005B840` (84 bytes)
/// - Symbol: `daPyDemoMng_c::getPoleBelowPlayer(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005b840_FUN_8005b840.c`
///
/// # Arguments
/// - `this`: manager; `+0x1C` bounds the search.
/// - `id`: slot id to locate.
///
/// # Returns
/// The preceding slot id, or `-1` when `id` is absent or is the first entry.
///
/// # Side effects
/// None; the loop only reads.
///
/// # Safety
/// `this + 0x1C` and the `+0x20` array up to that count must be readable.
///
/// # Confidence
/// high - the `index != 0` guard and the `index - 1` fetch are literal.
pub unsafe fn da_py_demo_mng_get_pole_below_player(this: usize, id: i32) -> i32 {
    let count = (DaPyDemoMng::at(this).unk_1c()) as i32;
    let mut index = 0i32;
    let mut remaining = count;
    while remaining > 0 {
        if id == platform::read_i32(this + 0x20 + index as usize * 4) && index != 0 {
            return platform::read_i32(this + 0x20 + (index as usize - 1) * 4);
        }
        index += 1;
        remaining -= 1;
    }
    -1
}

// ---------------------------------------------------------------------------
// 0x8005BCF0 - phase 1: raise event flag 0x67 on every reserved slot
// ---------------------------------------------------------------------------

/// Moves the manager to phase `2` and raises event flag `0x67` on every actor
/// whose slot id is reserved.
///
/// # Original
/// - Ghidra: `FUN_8005BCF0` at `0x8005BCF0` (108 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalDemo_PoleDown()`
/// - Evidence: `work/ghidra/main-gb/export/8005bcf0_FUN_8005bcf0.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x08 = 2` and may call `0x80056C70(actor, 0x67)` up to four times.
///
/// # Safety
/// The resolved actors must be live and accepted by [`da_pl_base_on_status`].
///
/// # Confidence
/// high - the phase store, the `-1` test and the flag id are literal; the
/// resolver's argument is the slot id loaded just before the call.
pub unsafe fn da_py_demo_mng_execute_goal_demo_pole_down(this: usize) {
    DaPyDemoMng::at(this).set_unk_8(2);
    let mut index = 0usize;
    while index < 4 {
        let id = ActUnk8005bcf0ThisArr::at(this).arr_20_x4(index);
        if id != -1 {
            let actor = platform::call1(SLOT_LOOKUP_8005FB90, id as u32) as usize;
            if actor != 0 {
                da_pl_base_on_status(actor, 0x67);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8005BD60 - phase 2: wait for the first released slot
// ---------------------------------------------------------------------------

/// When request bit `0x02` of `+0x10` is set, scans the present slots for one
/// that is flagged `0x65` but not `0x68`.
///
/// If no such slot is found, the manager enters phase `3`, resets the hold
/// counter, points the cursor at the last reserved id and reloads the countdown
/// with `10`.
///
/// # Original
/// - Ghidra: `FUN_8005BD60` at `0x8005BD60` (208 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalDemo_JumpCheck()`
/// - Evidence: `work/ghidra/main-gb/export/8005bd60_FUN_8005bd60.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x54`, `+0x08`, `+0x18` and `+0x0C`.
///
/// # Safety
/// The SDA presence mask and every resolved actor must be valid.
///
/// # Confidence
/// high - the flag test, the presence-bit scan, the two event-flag ids and the
/// four stores are literal.
pub unsafe fn da_py_demo_mng_execute_goal_demo_jump_check(this: usize) {
    if DaPyDemoMng::at(this).unk_10() & 2 == 0 {
        return;
    }
    let mut slot = 0u32;
    while slot < 4 {
        let bit = 1u32 << (slot & 0xFF);
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0 {
            let actor = platform::call1(SLOT_LOOKUP_8005FB90, slot) as usize;
            if actor != 0 && da_pl_base_is_status(actor, 0x65) != 0 && da_pl_base_is_status(actor, 0x68) == 0 {
                return;
            }
        }
        slot += 1;
    }
    DaPyDemoMng::at(this).set_unk_54(0);
    DaPyDemoMng::at(this).set_unk_8(3);
    let count = (DaPyDemoMng::at(this).unk_1c()) as i32;
    DaPyDemoMng::at(this).set_unk_18((count - 1) as u32);
    DaPyDemoMng::at(this).set_unk_c(10);
}

// ---------------------------------------------------------------------------
// 0x8005BE30 - phase 3: hand the reserved slots back one at a time
// ---------------------------------------------------------------------------

/// Walks the cursor down the reserved slot ids and releases each actor with
/// event flag `0x69` and its order index at `+0x434`.
///
/// The first time the cursor reaches `0`, the sound cue is updated from the
/// byte at `+0x40`. When the cursor goes negative the manager enters phase `4`.
///
/// # Original
/// - Ghidra: `FUN_8005BE30` at `0x8005BE30` (216 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalDemo_Jump()`
/// - Evidence: `work/ghidra/main-gb/export/8005be30_FUN_8005be30.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8019C1E0(sound, 0|1)`, write the actor's `+0x434`, raise event
/// flag `0x69`, and write `+0x18`, `+0x54`, `+0x0C` or `+0x08`.
///
/// # Safety
/// `this` must be a live manager, the resolved actor must be writable at
/// `+0x434`, and the SDA sound object must be initialised.
///
/// # Confidence
/// high - the cursor arithmetic, the two sound variants and the `10`-tick
/// reload are literal.
pub unsafe fn da_py_demo_mng_execute_goal_demo_jump(this: usize) {
    let cursor = (DaPyDemoMng::at(this).unk_18()) as i32;
    if cursor < 0 {
        DaPyDemoMng::at(this).set_unk_8(4);
        return;
    }
    if cursor == 0 && DaPyDemoMng::at(this).unk_54() == 0 {
        let variant = if DaPyDemoMng::at(this).unk_40() == 0 { 0 } else { 1 };
        crate::audio::ax::snd_scene_mgr_start_goal(platform::read_u32(W74_SOUND_8042A4A8), variant);
        let hold = DaPyDemoMng::at(this).unk_54().wrapping_add(1);
        DaPyDemoMng::at(this).set_unk_54(hold);
    }
    if DaPyDemoMng::at(this).unk_c() == 0 {
        let id = platform::read_i32(this + cursor as usize * 4 + 0x20);
        let actor = platform::call1(SLOT_LOOKUP_8005FB90, id as u32) as usize;
        // observed: the cursor is re-read after the resolver call.
        let previous = (DaPyDemoMng::at(this).unk_18()) as i32;
        DaPyDemoMng::at(this).set_unk_18((previous - 1) as u32);
        if actor != 0 {
            let count = (DaPyDemoMng::at(this).unk_1c()) as i32;
            DaPlBase::at(actor).set_unk_434((count - (previous + 1)) as u32);
            da_pl_base_on_status(actor, 0x69);
            DaPyDemoMng::at(this).set_unk_c(10);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005BF10 - phase 4: wait until every slot reports 0x6A
// ---------------------------------------------------------------------------

/// Scans the present slots; when every one that carries flag `0x65` also
/// carries `0x6A`, the manager enters phase `5` and raises request bit `0x08`.
///
/// # Original
/// - Ghidra: `FUN_8005BF10` at `0x8005BF10` (180 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalDemo_Land()`
/// - Evidence: `work/ghidra/main-gb/export/8005bf10_FUN_8005bf10.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x08 = 5` and OR `0x08` into `+0x10`.
///
/// # Safety
/// The SDA presence mask and every resolved actor must be valid.
///
/// # Confidence
/// high - the presence test, the two event-flag ids and the OR are literal.
pub unsafe fn da_py_demo_mng_execute_goal_demo_land(this: usize) {
    let mut slot = 0u32;
    while slot < 4 {
        let bit = 1u32 << (slot & 0xFF);
        let present = u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0;
        if present {
            let actor = platform::call1(SLOT_LOOKUP_8005FB90, slot) as usize;
            if actor != 0 && da_pl_base_is_status(actor, 0x65) != 0 && da_pl_base_is_status(actor, 0x6A) == 0 {
                return;
            }
        }
        slot += 1;
    }
    DaPyDemoMng::at(this).set_unk_8(5);
    let flags = DaPyDemoMng::at(this).unk_10() | 8;
    DaPyDemoMng::at(this).set_unk_10(flags);
}

// ---------------------------------------------------------------------------
// 0x8005C090 - dispatch the phase handler and run the common tail
// ---------------------------------------------------------------------------

/// Calls the handler for the phase at `+0x08` (`0`..`5`), then ages the timer
/// through [`da_py_demo_mng_calc_not_goal_player`] and runs the `0x8005C6D0` tick.
///
/// # Original
/// - Ghidra: `FUN_8005C090` at `0x8005C090` (156 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8005c090_FUN_8005c090.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One phase handler, then [`da_py_demo_mng_calc_not_goal_player`] and `0x8005C6D0`.
///
/// # Safety
/// `this` must be a live manager; the phase-`0` and phase-`5` handlers are not
/// translated here and are called by address.
///
/// # Confidence
/// medium - the six-way dispatch and the two tail calls are literal; phases `0`
/// and `5` remain address calls because their bodies are not part of this pass.
pub unsafe fn da_py_demo_mng_execute_goal_demo(this: usize) {
    match (DaPyDemoMng::at(this).unk_8()) as i32 {
        0 => {
            platform::call1(W74_PHASE_0_8005B8A0, this as u32);
        }
        1 => da_py_demo_mng_execute_goal_demo_pole_down(this),
        2 => da_py_demo_mng_execute_goal_demo_jump_check(this),
        3 => da_py_demo_mng_execute_goal_demo_jump(this),
        4 => da_py_demo_mng_execute_goal_demo_land(this),
        5 => {
            platform::call1(W74_PHASE_5_8005BFD0, this as u32);
        }
        _ => {}
    }
    da_py_demo_mng_calc_not_goal_player(this);
    platform::call1(W74_TICK_8005C6D0, this as u32);
}

// ---------------------------------------------------------------------------
// 0x8005C1A0 - clear the state and raise flag 0x6D on every reserved slot
// ---------------------------------------------------------------------------

/// Writes the idle state pair and raises event flag `0x6D` on every actor whose
/// slot id is reserved.
///
/// # Original
/// - Ghidra: `FUN_8005C1A0` at `0x8005C1A0` (112 bytes)
/// - Symbol: `daPyDemoMng_c::setGoalDemoRunCastle()`
/// - Evidence: `work/ghidra/main-gb/export/8005c1a0_FUN_8005c1a0.c`
///
/// # Arguments
/// - `this`: manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_py_demo_mng_set_demo_mode`]`(this, 0, 0)` and may call `0x80056C70(actor, 0x6D)`.
///
/// # Safety
/// The resolved actors must be live and accepted by [`da_pl_base_on_status`].
///
/// # Confidence
/// high - the state-pair store, the `-1` test and the flag id are literal.
pub unsafe fn da_py_demo_mng_set_goal_demo_run_castle(this: usize) {
    da_py_demo_mng_set_demo_mode(this, 0, 0);
    let mut index = 0usize;
    while index < 4 {
        let id = ActUnk8005c1a0ThisArr::at(this).arr_20_x4(index);
        if id != -1 {
            let actor = platform::call1(SLOT_LOOKUP_8005FB90, id as u32) as usize;
            if actor != 0 {
                da_pl_base_on_status(actor, 0x6D);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8005C210 - "no slot has finished with flag 0x6E yet"
// ---------------------------------------------------------------------------

/// Returns `0` when a present slot carries flag `0x65` but not `0x6E`, and `1`
/// when all four slots were examined without finding one.
///
/// # Original
/// - Ghidra: `FUN_8005C210` at `0x8005C210` (160 bytes)
/// - Symbol: `daPyDemoMng_c::isAllPlayerGoalIn()`
/// - Evidence: `work/ghidra/main-gb/export/8005c210_FUN_8005c210.c`
///
/// # Arguments
/// None; the presence mask is the SDA byte `0x80429CA8`.
///
/// # Returns
/// `0` when a matching slot exists, `1` otherwise.
///
/// # Side effects
/// Calls the resolver and the event-flag test up to four times; nothing is
/// written.
///
/// # Safety
/// The SDA mask and every resolved actor must be valid.
///
/// # Confidence
/// high - the presence test, the two flag ids and the inverted result are
/// literal.
pub unsafe fn da_py_demo_mng_is_all_player_goal_in() -> u32 {
    let mut slot = 0u32;
    while slot < 4 {
        let bit = 1u32 << (slot & 0xFF);
        let present = u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0;
        if present {
            let actor = platform::call1(SLOT_LOOKUP_8005FB90, slot) as usize;
            if actor != 0 && da_pl_base_is_status(actor, 0x65) != 0 && da_pl_base_is_status(actor, 0x6E) == 0 {
                return 0;
            }
        }
        slot += 1;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8005C9D0 - "every active slot is missing flag 0x72" predicate
// ---------------------------------------------------------------------------

/// Returns `0` when an active spawn slot holds an actor without event flag
/// `0x72`; otherwise `1`.
///
/// # Original
/// - Ghidra: `FUN_8005C9D0` at `0x8005C9D0` (128 bytes)
/// - Symbol: `daPyDemoMng_c::isAllPlayerControlDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8005c9d0_FUN_8005c9d0.c`
///
/// # Arguments
/// None. The active-slot mask is the byte at `0x80429CA8`.
///
/// # Returns
/// `0` or `1` as described above.
///
/// # Side effects
/// Up to four slot resolutions and up to four event-flag reads.
///
/// # Safety
/// Every occupied slot's actor must be live for the `+0x1014` flag word.
///
/// # Confidence
/// high - the mask bit, the resolver, the flag id and the exit condition are
/// literal.
pub unsafe fn da_py_demo_mng_is_all_player_control_demo() -> u32 {
    let mut slot = 0u32;
    while slot < 4 {
        let bit = 1u32 << (slot & 0xFF);
        if (platform::read_u8(W91_ACTIVE_SLOTS_80429CA8) as u32 & bit) != 0 {
            let actor = da_py_mng_get_ctrl_player(slot as usize);
            if actor != 0 && da_pl_base_is_status(actor, 0x72) == 0 {
                return 0;
            }
        }
        slot += 1;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8005C2B0 - spawn one firework of the celebration volley
// ---------------------------------------------------------------------------

/// Spawns the next `Wm_ob_fireworks_*` model at the position formed from the
/// volley origin (`+0x48`, `+0x4C`, `+0x50`) plus the per-ring offset table
/// entry, then posts a sound record for it.
///
/// The first ring (`+0x44 == 0`) uses the single `1up` model and cue `0x251`;
/// the later rings pick one of the four coloured models with a pseudo-random
/// index (`0x800B2EE0(6)`) rotated through the `+0x45` byte and use cue `0x250`.
///
/// # Original
/// - Ghidra: `FUN_8005C2B0` at `0x8005C2B0` (348 bytes)
/// - Symbol: `daPyDemoMng_c::setHanabiEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8005c2b0_FUN_8005c2b0.c`
///
/// # Arguments
/// - `this`: volley state. `+0x40` enables it, `+0x41` is the ring count,
///   `+0x44` the ring index, `+0x45` the rotating model byte, `+0x48`/`+0x4C`
///   the origin X/Y and `+0x50` the Z word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One model spawn (`0x8016C890`), one record build (`0x8006A4B0`), one sound
/// post (`0x80198C30`) and the `+0x45` rotation write.
///
/// # Safety
/// `+0x41` must be in `1..=9` so the ring table index is valid, and the three
/// globals cited above must be readable.
///
/// # Confidence
/// high - every table, index and call is literal; only the semantic naming of
/// the two cues is inferred from the string table.
pub unsafe fn da_py_demo_mng_set_hanabi_effect(this: usize) {
    if DaPyDemoMng::at(this).unk_40() == 0 {
        return;
    }
    let count = u32::from(DaPyDemoMng::at(this).unk_41());
    let index = u32::from(DaPyDemoMng::at(this).unk_44());
    if index >= count {
        return;
    }

    // observed: the ring table is indexed by `count - 1`, each entry holds
    // 0xC-byte X/Y pairs indexed by the ring number.
    let ring_table = platform::read_u32(W98_FIREWORK_POS_8030962C + (count as usize - 1) * 4) as usize;
    let offset = ring_table + index as usize * 0x0C;
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    let position_addr = position.as_mut_ptr() as usize;
    write_f32(position_addr, DaPyDemoMng::at(this).unk_48() + f32::from_bits(FBase::at(offset as usize).id()));
    ActUnk8005c2b0PositionAddrArr::at(position_addr).set_unk_4(DaPyDemoMng::at(this).unk_4c() + f32::from_bits(FBase::at(offset as usize).params()));
    ActUnk8005c2b0PositionAddrArr::at(position_addr).set_unk_8(DaPyDemoMng::at(this).unk_50());

    let (name, cue) = if index == 0 {
        if count < 10 {
            (
                platform::read_u32(W98_FIREWORK_1UP_803096F0 + count as usize * 4),
                0x251u32,
            )
        } else {
            return;
        }
    } else {
        // observed: the four-model rotation is `(byte + random + 1) & 3`.
        let random = platform::call1(0x800B_2EE0, 6);
        let next = (random + u32::from(DaPyDemoMng::at(this).unk_45()) + 1) & 3;
        DaPyDemoMng::at(this).set_unk_45(next as u8);
        (
            platform::read_u32(W98_FIREWORK_NAMES_803096A0 + (next as usize & 3) * 4),
            0x250u32,
        )
    };

    platform::call5(0x8016_C890, name, 0, position_addr as u32, 0, 0);
    // unknown: 0x8006A4B0 turns the three-float point into the two-word record
    // that the sound post takes.
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    let record_addr = record.as_mut_ptr() as usize;
    platform::call2(0x8006_A4B0, record_addr as u32, position_addr as u32);
    platform::call4(
        0x8019_8C30,
        platform::read_u32(W97_EFFECT_OWNER_80429D60),
        cue,
        record_addr as u32,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8005C410 - four-state celebration driver
// ---------------------------------------------------------------------------

/// Advances the end-of-level celebration state machine:
///
/// * state `0` either jumps straight to state `2` when a player slot is free
///   (with a `28`-frame delay), or, once the idle counter `+0x54` passes
///   `0x167` and `+0x40` is set, copies the ring count and arms state `1` with
///   a `10`-frame delay;
/// * state `1` counts the rings down, spawning one firework per `28` frames;
/// * state `2` writes the notice board, computes the bonus-stage match and
///   lands on state `3` when the stage id is rewarded;
/// * state `3` waits for the UI byte `+0xB6` and closes with a cue.
///
/// # Original
/// - Ghidra: `FUN_8005C410` at `0x8005C410` (692 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalCastle()`
/// - Evidence: `work/ghidra/main-gb/export/8005c410_FUN_8005c410.c`
///
/// # Arguments
/// - `this`: celebration object. `+0x04` is cleared at the end of state `2`,
///   `+0x08` the state, `+0x0C` the frame delay, `+0x14` the "second player"
///   word, `+0x40` the volley request, `+0x41` the ring count, `+0x42` a notice
///   option, `+0x44` the ring index and `+0x54` the idle counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the notice board, the bonus sign word, the celebration UI bytes and,
/// through [`da_py_demo_mng_calc_goal_center_pos`] at the tail, the average player position.
///
/// # Safety
/// Every SDA object cited in the body must be live; the string state machine
/// assumes `+0x41 <= 9` when state `1` runs.
///
/// # Confidence
/// medium - the branch tree, both delays and every store are literal; the
/// globals at `0x80429F7C`, `0x8042A040`, `0x8042A1F0` and `0x80315B98` are
/// known only by address, so their roles stay inferred.
pub unsafe fn da_py_demo_mng_execute_goal_castle(this: usize) {
    match (DaPyDemoMng::at(this).unk_8()) as i32 {
        0 => {
            if DaPyDemoMng::at(this).unk_40() == 0 {
                if da_py_demo_mng_is_all_player_goal_in() != 0 {
                    DaPyDemoMng::at(this).set_unk_8(2);
                    DaPyDemoMng::at(this).set_unk_c(0x1C);
                }
            } else if (DaPyDemoMng::at(this).unk_54()) as i32 > 0x167 {
                DaPyDemoMng::at(this).set_unk_44(DaPyDemoMng::at(this).unk_41());
                DaPyDemoMng::at(this).set_unk_c(10);
                DaPyDemoMng::at(this).set_unk_8(1);
            }
        }
        1 => {
            if (DaPyDemoMng::at(this).unk_c()) as i32 == 0 {
                let rings = DaPyDemoMng::at(this).unk_44().wrapping_sub(1);
                DaPyDemoMng::at(this).set_unk_44(rings);
                da_py_demo_mng_set_hanabi_effect(this);
                DaPyDemoMng::at(this).set_unk_c(0x1C);
                if rings == 0 {
                    DaPyDemoMng::at(this).set_unk_8(2);
                    DaPyDemoMng::at(this).set_unk_c(0x3C);
                }
            }
        }
        2 => {
            if (DaPyDemoMng::at(this).unk_c()) as i32 == 0 {
                let notice = platform::read_u32(W98_NOTICE_80429F7C) as usize;
                DInfo::at(notice).set_unk_68(0);
                if DaPyDemoMng::at(this).unk_42() != 0 {
                    DInfo::at(notice).set_unk_68(1);
                }
                DInfo::at(notice).set_unk_64(u32::from(DaPyDemoMng::at(this).unk_41()));

                let mode = platform::read_u32(W98_BONUS_MODE_80315B98);
                // observed 0x8005C53C..0x8005C54C: `neg r3,r5` / `or r3,r3,r5` /
                // `rlwinm r0,r3,1,31,31` - the MWCC `!= 0` idiom, not a sign test.
                let second = DaPyDemoMng::at(this).unk_14();
                platform::write_u32(W98_SIGN_8042A1FC, (second.wrapping_neg() | second) >> 31);

                // observed 0x8005C554: `lbz r30,0xc(r4)`, a byte like the next one.
                let high = u32::from(platform::read_u8(W98_BONUS_HIGH_80315B9C));
                let low = u32::from(platform::read_u8(W98_BONUS_LOW_80315B9D));
                let mut awarded = false;
                if mode == 1 && high < 10 && low < 0x2A {
                    let matched = if low == 3 && high == 2 {
                        let handle = platform::call2(
                            0x800E_0380,
                            platform::read_u32(W98_CUE_OWNER_8042A040),
                            0xFFFF_FFFF,
                        );
                        if DaPyDemoMng::at(this).unk_14() == 0 {
                            platform::call4(0x800C_E3C0, handle, 2, 3, 0x90) == 0
                        } else {
                            platform::call4(0x800C_E3C0, handle, 2, 3, 0x120) == 0
                        }
                    } else {
                        platform::call2(0x800F_AE40, high, low) == 0
                    };
                    if matched {
                        let ui = platform::read_u32(W98_CELEBRATE_8042A1F0) as usize;
                        PlUnk8042a1f0::at(ui).set_unk_b9(0);
                        PlUnk8042a1f0::at(ui).set_unk_b8(1);
                        PlUnk8042a1f0::at(ui).set_unk_b5(1);
                        DaPyDemoMng::at(this).set_unk_8(3);
                        awarded = true;
                    }
                }
                if !awarded {
                    platform::call4(0x8010_2260, 3, 0, 0, 5);
                    DaPyDemoMng::at(this).set_unk_4(0);
                }
            }
        }
        3 => {
            let ui = platform::read_u32(W98_CELEBRATE_8042A1F0) as usize;
            if PlUnk8042a1f0::at(ui).unk_b6() != 0 {
                if PlUnk8042a1f0::at(ui).unk_b7() == 0 {
                    platform::call4(0x8010_2260, 3, 0, 2, 1);
                } else {
                    platform::call4(0x8010_2260, 3, 0, 0, 1);
                }
            }
        }
        _ => {}
    }
    da_py_demo_mng_calc_goal_center_pos(this);
}

// ---------------------------------------------------------------------------
// 0x8005C6D0 - average the position of every `0x65`-flagged player
// ---------------------------------------------------------------------------

/// Counts the present player slots that carry event flag `0x65`, sums their
/// positions and stores `sum_x / count` at `+0x30`.
///
/// Mode `1` (the `+0x04` word)
/// also stores the Y and Z averages; the default branch leaves `+0x34`/`+0x38`
/// at their previous values, exactly as the export does.
///
/// # Original
/// - Ghidra: `FUN_8005C6D0` at `0x8005C6D0` (344 bytes)
/// - Symbol: `daPyDemoMng_c::calcGoalCenterPos()`
/// - Evidence: `work/ghidra/main-gb/export/8005c6d0_FUN_8005c6d0.c`
///
/// # Arguments
/// - `this`: object that receives the average at `+0x30` (X, Y, Z) and whose
///   `+0x04` word selects the scaled mode.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three writes at `+0x30..+0x38`; no other memory is touched.
///
/// # Safety
/// The presence byte [`SDA_SLOT_MASK_80429CA8`] and the four slot lookups of
/// [`da_py_mng_get_ctrl_player`] must be valid.
///
/// # Confidence
/// medium - the accumulation and the divisor are literal; the receiver comes
/// from the outlined-prologue pair and the `+0x04` mode meaning is inferred.
pub unsafe fn da_py_demo_mng_calc_goal_center_pos(this: usize) {
    // observed: the three sums start from the 0.0f word at 0x8042BA18.
    let mut sum = [platform::read_u32(W74_DEFAULT_8042BA18); 3];
    let mut count = 0u32;
    let mut slot = 0u32;
    while slot < 4 {
        let bit = 1u32 << (slot & 0xFF);
        let present = u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & bit != 0;
        if present {
            let player = da_py_mng_get_ctrl_player(slot as usize);
            if player != 0 && da_pl_base_is_status(player, 0x65) != 0 {
                count += 1;
                let mut axis = 0usize;
                while axis < 3 {
                    let current = f32::from_bits(sum[axis]);
                    let value = read_f32(player + DBaseActor::OFFSET_POS + axis * 4);
                    sum[axis] = (current + value).to_bits();
                    axis += 1;
                }
            }
        }
        slot += 1;
    }

    if count == 0 {
        return;
    }
    let x = f32::from_bits(sum[0]);
    let y = f32::from_bits(sum[1]);
    let z = f32::from_bits(sum[2]);
    let divisor = count as f32;
    if (DaPyDemoMng::at(this).unk_4()) as i32 == 1 {
        let scale = 1.0f32 / divisor; // observed: 0x8042BA2C is 1.0f
        DaPyDemoMng::at(this).set_unk_30(x * scale);
        DaPyDemoMng::at(this).set_unk_34(y * scale);
        DaPyDemoMng::at(this).set_unk_38(z * scale);
    } else {
        // observed: the unscaled branch divides X only; Y and Z keep the sums.
        DaPyDemoMng::at(this).set_unk_30(x / divisor);
    }
}

// ---------------------------------------------------------------------------
// 0x8005D100 - remove one slot id from the four-word table and pad with -1
// ---------------------------------------------------------------------------

/// Drops every entry equal to `removed` from the four-word array at `+0x60`,
/// closes the gap in place and fills the tail with `-1`.
///
/// The export's second stage (`if (8 < 4 - kept)`) is unreachable because
/// `kept <= 4`, so the whole effect is the compaction plus the `-1` fill.
///
/// # Original
/// - Ghidra: `FUN_8005D100` at `0x8005D100` (380 bytes)
/// - Symbol: `daPyDemoMng_c::clearDemoNo(signed char)`
/// - Evidence: `work/ghidra/main-gb/export/8005d100_FUN_8005d100.c`
///
/// # Arguments
/// - `this`: object whose `+0x60..+0x6C` words hold four slot ids.
/// - `removed`: the id to drop, compared sign-extended exactly as the export
///   does.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `+0x60..+0x6C` writes.
///
/// # Safety
/// `this + 0x60..0x70` must be four writable words.
///
/// # Confidence
/// high - the compaction, the `-1` sentinel and the `3 < kept` early exit are
/// literal; only the role of the four ids is inferred.
pub unsafe fn da_py_demo_mng_clear_demo_no(this: usize, removed: i8) {
    let key = removed as i32;
    let mut kept = 0usize;
    let mut index = 0usize;
    while index < 4 {
        let word = ActUnk8005d100ThisArr::at(this).arr_60_x4_i32(index);
        if word != -1 && word != key {
            ActUnk8005d100ThisArr::at(this).set_arr_60_x4(kept, word as u32);
            kept += 1;
        }
        index += 1;
    }
    // observed: `if (3 < kept) return` - four survivors skip the fill.
    while kept < 4 {
        ActUnk8005d100ThisArr::at(this).set_arr_60_x4(kept, u32::MAX);
        kept += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8005BFD0 - clear the render bit unless a player is in state 0x65/0x6C
// ---------------------------------------------------------------------------

/// Sets or clears bit `0x10` of the caller's `+0x10` word from a four-slot
/// scan.
///
/// A slot counts when its presence bit is set, [`da_py_mng_get_ctrl_player`] resolves an
/// actor, and both event flags `0x65` and `0x6C` are set. When any slot counts
/// the bit is raised, otherwise it is cleared.
///
/// # Original
/// - Ghidra: `FUN_8005BFD0` at `0x8005BFD0` (192 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalDemo_KimeWait()`
/// - Evidence: `work/ghidra/main-gb/export/8005bfd0_FUN_8005bfd0.c`
///
/// # Arguments
/// - `this`: the object whose `+0x10` word carries the bit. The argument is not
///   printed by the export; it arrives in `r3` and is only visible through the
///   `0x802DCD74` save-register prologue.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `+0x10` word write and up to four slot resolves with two event tests
/// each.
///
/// # Safety
/// `this` must point at a readable/writable `+0x10` word and every present slot
/// must resolve to a live actor.
///
/// # Confidence
/// medium - the loop, the mask and the bit update are literal; the receiver is
/// recovered from the prologue fragment the way wave 98 did for `0x800440C0`.
pub unsafe fn da_py_demo_mng_execute_goal_demo_kime_wait(this: usize) {
    let mut active = false;
    let mut slot = 0u32;
    while slot <= 3 {
        if platform::read_u8(SDA_SLOT_MASK_80429CA8) & (1u8 << (slot & 0xFF)) != 0 {
            let actor = da_py_mng_get_ctrl_player(slot as usize);
            if actor != 0
                && da_pl_base_is_status(actor, 0x65) != 0
                && da_pl_base_is_status(actor, 0x6C) != 0
            {
                active = true;
                break;
            }
        }
        slot += 1;
    }

    let word = DaPyDemoMng::at(this).unk_10();
    if active {
        DaPyDemoMng::at(this).set_unk_10(word | 0x10);
    } else {
        DaPyDemoMng::at(this).set_unk_10(word & !0x10);
    }
}

// ---------------------------------------------------------------------------
// 0x8005C830 - repeated-digit check on the stage timer
// ---------------------------------------------------------------------------

/// Fills the three-byte display record at `+0x40..+0x42` from the stage timer.
///
/// The time is the `+0x4` word of the stage timer at [`PAGE_OBJECT_8042A070`],
/// rounded up by `0xFFF` and shifted down 12 bits; its units and tens digits are
/// compared. When the second flag word at `+0x8000` is not set, a match is
/// reported only for a non-zero repeated digit; when it is set, the digit is
/// latched unconditionally and a zero becomes `1`. The `0x10` bit of
/// [`W18_FLAGS_80429F80`] suppresses the whole test.
///
/// # Original
/// - Ghidra: `FUN_8005C830` at `0x8005C830` (256 bytes)
/// - Symbol: `daPyDemoMng_c::setZoromeGoal()`
/// - Evidence: `work/ghidra/main-gb/export/8005c830_FUN_8005c830.c`
///
/// # Arguments
/// - `record`: three-byte display record; `+0x40` is the "shown" flag, `+0x41`
///   the digit and `+0x42` the "force" byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two initial clears and up to three byte writes.
///
/// # Safety
/// `record + 0x40` must be writable for three bytes and the timer object at
/// [`PAGE_OBJECT_8042A070`] must be live.
///
/// # Confidence
/// medium - the shift, the mask and the digit comparison are literal; the
/// export renders the two digit extractions through Ghidra's signed-division
/// rewrite (`x / 10 + (x >> 31)` and a compensating `* -10`), which is a plain
/// `x % 10` / `(x / 10) % 10` pair for the non-negative time.
pub unsafe fn da_py_demo_mng_set_zorome_goal(record: usize) {
    PlUnk8005c830::at(record).set_unk_40(0);
    PlUnk8005c830::at(record).set_unk_41(0);
    if platform::read_u32(W18_FLAGS_80429F80) & 0x10 != 0 {
        return;
    }

    let object = platform::read_u32(PAGE_OBJECT_8042A070) as usize;
    let raw = PlUnk8042a070::at(object).unk_4();
    // observed: `(raw + 0xFFF) >> 12`, then truncated to a signed halfword.
    let value = (raw.wrapping_add(0xFFF) >> 12) as u16 as i16 as i32;
    let units = value % 10;
    let tens = (value / 10) % 10;

    if da_py_mng_get_entry_num() != 1 {
        if units != 0 && units == tens {
            PlUnk8005c830::at(record).set_unk_40(1);
            PlUnk8005c830::at(record).set_unk_41(units as u8);
        }
    } else if PlUnk8005c830::at(record).unk_42() != 0 {
        PlUnk8005c830::at(record).set_unk_41(units as u8);
        PlUnk8005c830::at(record).set_unk_40(1);
        if units as u8 == 0 {
            PlUnk8005c830::at(record).set_unk_41(1);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8005D280 - shuffle the pending spawn slots into the order table
// ---------------------------------------------------------------------------

/// Publishes the four ordered spawn slots.
///
/// The pending slot ids at `+0x70..+0x7C` are moved into the ordered table at
/// `+0x60..+0x6C`, adding one `1 << slot` bit each. Every remaining index whose
/// presence handle is non-zero and whose character flags lack bit `2` is
/// appended in a pseudo-random position (`0x800B2EE0`, first call seeded with
/// `0x802EEDF4` and later capped at `3`), shifting the tail one entry right.
/// The result is copied to the four-word global at `0x80354E30` and the pending
/// ids are reset to `-1`.
///
/// # Original
/// - Ghidra: `FUN_8005D280` at `0x8005D280` (1064 bytes)
/// - Symbol: `daPyDemoMng_c::genCourseInList()`
/// - Evidence: `work/ghidra/main-gb/export/8005d280_FUN_8005d280.c`
///
/// # Arguments
/// - `manager`: slot manager. The argument is not printed by the export; it
///   arrives in `r3` and is only visible through the `0x802DCD5C` save-register
///   prologue.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x60..+0x7C`, the four words at [`W103_SLOT_ORDER_80354E30`], and
/// calls the pseudo-random generator once per appended slot.
///
/// # Safety
/// `manager` must be live with the pending ids at `+0x70` and the ordered table
/// at `+0x60`; the BSS slot tables must be readable.
///
/// # Confidence
/// medium - the compaction, the random insert and the reset are literal; the
/// giant `if (8 < 3 - position)` blocks in the export are the compiler's
/// eight-word block-move template and are dead for a four-entry array, so they
/// are reduced to the plain shift they perform.
pub unsafe fn da_py_demo_mng_gen_course_in_list(manager: usize) {
    let mut count = 0u32;
    let mut mask = 0u32;
    let mut slot = (DaPyDemoMng::at(manager).unk_70()) as i32;
    if slot != -1 {
        DaPyDemoMng::at(manager).set_unk_60(slot as u32);
        mask = 1u32.checked_shl(slot as u32 & 63).unwrap_or(0);
        count = 1;
        slot = (DaPyDemoMng::at(manager).unk_74()) as i32;
        if slot != -1 {
            DaPyDemoMng::at(manager).set_unk_64(slot as u32);
            mask |= 1u32.checked_shl(slot as u32 & 63).unwrap_or(0);
            count = 2;
            slot = (DaPyDemoMng::at(manager).unk_78()) as i32;
            if slot != -1 {
                DaPyDemoMng::at(manager).set_unk_68(slot as u32);
                mask |= 1u32.checked_shl(slot as u32 & 63).unwrap_or(0);
                count = 3;
                slot = (DaPyDemoMng::at(manager).unk_7c()) as i32;
                if slot != -1 {
                    DaPyDemoMng::at(manager).set_unk_6c(slot as u32);
                    mask |= 1u32.checked_shl(slot as u32 & 63).unwrap_or(0);
                    count = 4;
                }
            }
        }
    }

    // observed: the four-word stack array is initialised from the `-1` words at
    // `0x802EEDF0..0x802EEDFC`, so unfilled entries stay `-1`.
    let mut order = crate::platform::GuestLocal::at_frame(
        8,
        [
            platform::read_i32(0x802E_EDF0),
            platform::read_i32(0x802E_EDF4),
            platform::read_i32(0x802E_EDF8),
            platform::read_i32(0x802E_EDFC),
        ],
    );
    let _ = order.as_ptr();
    let mut filled = 0u32;
    let mut random_limit = order[1];
    for index in 0..4i32 {
        if mask & (1u32 << (index as u32)) != 0 {
            continue;
        }
        if platform::read_u32(W88_SLOT_HANDLES_80354E50 + index as usize * 4) == 0 {
            continue;
        }
        let id = platform::read_u32(W88_SLOT_CHAR_ID_80354E60 + index as usize * 4);
        if platform::read_u32(
            (W88_CHAR_FLAGS_80354E80 as u32).wrapping_add(id.wrapping_mul(4)) as usize,
        ) & 4
            != 0
        {
            continue;
        }

        filled += 1;
        let position = platform::call2(0x800B_2EE0, filled, random_limit as u32) as i32;
        random_limit = position.min(3);
        // The signed comparison at 0x8005D49C shifts all four words for
        // a negative draw. The first then comes from the preceding frame slot.
        if position < 4 {
            for cursor in ((position.max(0) as usize + 1)..4).rev() {
                order[cursor] = order[cursor - 1];
            }
            if position < 0 {
                let previous = platform::GuestLocal::at_frame_unwritten(4, [0i32; 1]);
                order[0] = platform::read_i32(previous.as_ptr() as usize);
                if position == -1 {
                    platform::write_i32(previous.as_mut_ptr() as usize, index);
                }
            } else {
                order[position as usize] = index;
            }
        }
    }

    if count < 4 {
        for word in count..4 {
            let value = order[(word - count) as usize];
            platform::write_i32(manager + 0x60 + word as usize * 4, value);
        }
    }

    platform::write_u32(W103_SLOT_ORDER_80354E30, DaPyDemoMng::at(manager).unk_60());
    RecW103SlotOrder80354e30::at(W103_SLOT_ORDER_80354E30)
        .set_unk_4(DaPyDemoMng::at(manager).unk_64());
    RecW103SlotOrder80354e30::at(W103_SLOT_ORDER_80354E30)
        .set_unk_8(DaPyDemoMng::at(manager).unk_68());
    RecW103SlotOrder80354e30::at(W103_SLOT_ORDER_80354E30)
        .set_unk_c(DaPyDemoMng::at(manager).unk_6c());
    DaPyDemoMng::at(manager).set_unk_70(0xFFFFFFFF);
    DaPyDemoMng::at(manager).set_unk_74(0xFFFFFFFF);
    DaPyDemoMng::at(manager).set_unk_78(0xFFFFFFFF);
    DaPyDemoMng::at(manager).set_unk_7c(0xFFFFFFFF);
}

// ---------------------------------------------------------------------------
// 0x8005B8A0 - order the present players and publish their platform
// ---------------------------------------------------------------------------

/// Orders the four present players by height and stores each one's platform
/// height.
///
/// The presence byte at `0x80429CA8` selects the slots. A slot is accepted when
/// it resolves through `0x8005FB90` and carries event flag `0x66`; the
/// manager's `+0x10` bit `4` adds the extra `0x65` requirement, and a failed
/// requirement aborts the whole function. Each accepted player is filed under
/// its own actor slot byte (`+0x430`), then the four ids are insertion-sorted
/// into `manager + 0x20..0x2C` by descending height.
///
/// The first ordered player's surface height comes from `0x800757B0`, corrected
/// by `6.0` when its `+0x38C` byte is `2` and by `2.0` for any stage other than
/// `3` or `0`. Every placed player receives a running height at `+0x438` that
/// starts `4.0` above its own y and grows by `0.7` of its `+0x1030` body
/// height.
///
/// # Original
/// - Ghidra: `FUN_8005B8A0` at `0x8005B8A0` (1100 bytes)
/// - Symbol: `daPyDemoMng_c::executeGoalDemo_Pole()`
/// - Evidence: `work/ghidra/main-gb/export/8005b8a0_FUN_8005b8a0.c`
/// - observed: the `FUN_802DCD68()` prologue is the `__savegprlr_24` save stub;
///   the manager arrives in `r3`, and the four flag words it stores are the
///   BSS `DAT_802EEBA0..` `-1` defaults.
///
/// # Arguments
/// - `manager`: slot manager. `+0x10` is the mode flags, `+0x1C` the accepted
///   count and `+0x20..+0x2C` the ordered ids.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1C`, `+0x20..+0x2C`, `+0x08`, `+0x0C` and `+0x18` of `manager`,
/// `+0x438` of up to four players, the BSS platform state, and calls
/// `0x800510F0`, `0x800757B0`, `0x80102220`, `0x8005B810`, `0x8005B690` and
/// `0x8005C830`.
///
/// # Safety
/// `manager` must be live; every resolved actor must be readable through
/// `+0x430` and writable through `+0x438`.
///
/// # Confidence
/// medium - the two passes, the height comparison, the insertion and the
/// platform arithmetic are literal; the meaning of the `0x65`/`0x66` flags and
/// of the `+0x438` height is inferred.
pub unsafe fn da_py_demo_mng_execute_goal_demo_pole(manager: usize) {
    // observed: `local_70[4..7]` starts at the four `-1` defaults and is
    // indexed by each player's own slot byte.
    let mut by_actor = [-1i32; 4];
    let mut slot = 0u32;
    while slot < 4 {
        if u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & (1 << slot) != 0 {
            let actor = da_py_mng_get_ctrl_player(slot as usize);
            if actor != 0 {
                if DaPyDemoMng::at(manager).unk_10() & 4 == 0 {
                    if da_pl_base_is_status(actor, 0x66) == 0 {
                        return;
                    }
                } else if da_pl_base_is_status(actor, 0x65) != 0 && da_pl_base_is_status(actor, 0x66) == 0 {
                    return;
                }
                if da_pl_base_is_status(actor, 0x66) != 0 {
                    let index = (DaPlBase::at(actor as usize).unk_430()) as i32;
                    // observed: the export writes past this four-entry array
                    // for any other value; only 0..3 are meaningful.
                    if (0..4).contains(&index) {
                        by_actor[index as usize] = slot as i32;
                    }
                }
            }
        }
        slot += 1;
    }

    let mut order = [-1i32; 4];
    let mut i = 0usize;
    while i < 4 {
        let id = by_actor[i];
        i += 1;
        if id == -1 {
            continue;
        }
        let actor = da_py_mng_get_ctrl_player(id as usize);
        if actor == 0 {
            continue;
        }
        let height = DBaseActor::at(actor as usize).pos().y();
        let mut at = 0usize;
        while at < 4 {
            if order[at] == -1 {
                break;
            }
            let other = da_py_mng_get_ctrl_player(order[at] as usize);
            // observed 0x8005BA24..0x8005BA2C: `fcmpo`, `cror 2,0,2`, `bc 4,2`: only
            // `height <= other` takes this place, a NaN goes on to the next one.
            if height <= DBaseActor::at(other as usize).pos().y() {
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
            order[at] = id;
        }
    }

    DaPyDemoMng::at(manager).set_unk_1c(0);
    let mut baseline = crate::platform::GuestLocal::new( W109_BASELINE_8042BA18);
    if order[0] != -1 {
        let actor = da_py_mng_get_ctrl_player(order[0] as usize);
        if actor != 0 {
            da_pl_base_stop_goal_other();
            platform::call5(
                W109_PROBE_800757B0,
                (actor + ACTOR_POS) as u32,
                (baseline.as_mut_ptr() as *mut f32) as u32,
                DActor::at(actor as usize).layer() as u32,
                1,
                0xFF,
            );
            if (DActor::at(actor as usize).kind()) as i8 == 2 {
                *baseline -= W109_DROP_FACING_8042BA1C;
            } else if (DaPlBase::at(actor as usize).powerup()) as i32 != 3
                && (DaPlBase::at(actor as usize).powerup()) as i32 != 0
            {
                *baseline -= W109_DROP_STAGE_8042BA20;
            }
        }

        let gap = W109_GAP_8042BA24 as f64;
        let growth = W109_GAP_GROWTH_8042BA28 as f64;
        let mut i = 0usize;
        while i < 4 {
            let id = order[i];
            ActUnk8005b8a0ManagerArr::at(manager).set_arr_20_x4(i, id as u32);
            if id != -1 {
                DaPyDemoMng::at(manager).set_unk_1c(DaPyDemoMng::at(manager).unk_1c() + 1);
                let actor = da_py_mng_get_ctrl_player(id as usize);
                if actor != 0 {
                    let height = (gap + DBaseActor::at(actor as usize).pos().y() as f64) as f32;
                    if height < *baseline {
                        *baseline = height;
                    }
                    DaPlBase::at(actor as usize).set_unk_438(*baseline);
                    // observed: the product is rounded to `f32` before the
                    // `f32` addition.
                    *baseline += (growth * DaPlBase::at(actor as usize).unk_1030() as f64) as f32;
                }
            }
            i += 1;
        }
    }

    crate::engine::globals::d_sc_stage_replay_end();
    da_py_demo_mng_stop_bgm_goal_demo(platform::read_u32(MANAGER_80429C94) as usize);
    DaPyDemoMng::at(manager).set_unk_8(1);
    DaPyDemoMng::at(manager).set_unk_c(10);
    DaPyDemoMng::at(manager).set_unk_18(0);
    da_py_demo_mng_delete_not_goal_player(manager);
    da_py_demo_mng_set_zorome_goal(manager);
}
