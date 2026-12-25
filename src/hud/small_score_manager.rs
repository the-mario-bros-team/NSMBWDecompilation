//! `dSmallScoreManager_c`: 4 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::{UirSmallScoreManagerRecord};
use crate::game::layouts::{UirSmallScoreManagerCandidate};
use crate::game::layouts::{DSmallScoreManager, SmallScoreGoalRecord};


/// Builds the controller's two record arrays and installs the vtable.
///
/// # Original
/// - Ghidra: `FUN_8010CA00` at `0x8010CA00` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010ca00_FUN_8010ca00.c`
///
/// # Arguments
/// * `this` - freshly allocated `0x4A18`-byte object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor, installs `0x80322830` at `+0x60`, constructs
/// `+0x74`, initialises 30 records of `0x224` bytes at `+0x148` and four at
/// `+0x4180`, then stores `this` at `r13 - 0x53B0`.
///
/// # Safety
/// `this` must be a writable `0x4A18`-byte allocation.
///
/// # Confidence
/// high - all stores and both array initialisers are literal.
pub unsafe fn small_score_manager_ct(this: usize) -> usize {
    platform::call1(FUN_8006C420, this as u32);
    platform::write_u32(this + crate::game::layouts::DSmallScoreManager::OFFSET_VPTR, W92_DATA_80322830 as u32);
    platform::call1(W92_FUN_80006AA0, (this + 0x74) as u32);
    platform::call5(
        FUN_802DC9A0,
        (this + 0x148) as u32,
        W92_FUN_80014F10 as u32,
        W92_FUN_80014F80 as u32,
        0x224,
        0x1E,
    );
    platform::call5(
        FUN_802DC9A0,
        (this + 0x4180) as u32,
        W92_FUN_80014F10 as u32,
        W92_FUN_80014F80 as u32,
        0x224,
        4,
    );
    platform::write_u32(W92_SDA_53B0, this as u32);
    this
}

/// Destroys the controller's two arrays and optionally frees the object.
///
/// # Original
/// - Ghidra: `FUN_8010CA90` at `0x8010CA90` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010ca90_FUN_8010ca90.c`
///
/// # Arguments
/// * `this` - controller object, or `0`.
/// * `free_base` - only a strictly positive value frees `this`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Clears the global `r13 - 0x53B0`, destroys the four-entry array at
/// `+0x4180` and the 30-entry array at `+0x148`, destroys `+0x74`, runs the
/// base destructor, and calls `0x80162920(this)` when `free_base > 0`.
///
/// # Safety
/// When `this != 0`, both array ranges must be live.
///
/// # Confidence
/// high - the destroy order and free condition are literal.
pub unsafe fn small_score_manager_dt(this: usize, free_base: i32) -> usize {
    if this != 0 {
        platform::write_u32(W92_SDA_53B0, 0);
        platform::call4(
            FUN_802DCA98,
            (this + 0x4180) as u32,
            W92_FUN_80014F80 as u32,
            0x224,
            4,
        );
        platform::call4(
            FUN_802DCA98,
            (this + 0x148) as u32,
            W92_FUN_80014F80 as u32,
            0x224,
            0x1E,
        );
        platform::call2(W92_FUN_80006AF0, (this + 0x74) as u32, 0xFFFF_FFFF);
        platform::call2(W92_FUN_8006C490, this as u32, 0);
        if free_base > 0 {
            platform::call1(W92_FUN_80162920, this as u32);
        }
    }
    this
}

/// Advances the 30-entry array's cursor and seeds one record's fade values.
///
/// # Original
/// - Ghidra: `FUN_8010CEF0` at `0x8010CEF0` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010cef0_FUN_8010cef0.c`
///
/// # Arguments
/// * `this` - controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the record at `+0x4A10`, writes `0.8f` when `0x801DD1D0()` is zero
/// and `1.0f` otherwise to `+0x304`/`+0x308` of the same record, advances
/// `+0x4A10`, and wraps it to `0` after index `0x1D`.
///
/// # Safety
/// The `+0x148` array and the cursor must be live.
///
/// # Confidence
/// medium - the stores and the wrap are literal; the two floats are inferred
/// to be fade values.
pub unsafe fn small_score_manager_create_small_score(this: usize, position: u32, score: u32, player: u32) {
    let index = crate::game::layouts::DSmallScoreManager::at(this as usize).unk_4a10() as usize;
    let record = this + index * 0x224;
    let record_fields = UirSmallScoreManagerRecord::at(record);
    // observed: `r4..r6` pass straight through to 0x80015CE0.
    platform::call4(W92_FUN_80015CE0, (record + 0x148) as u32, position, score, player);
    // observed: `rlwinm. r0,r3,0,24,31` tests the low byte only.
    let value = if call0_u32(W92_FUN_801DD1D0) & 0xFF == 0 {
        platform::read_f32(W92_R2_5D40_0_8)
    } else {
        platform::read_f32(W92_R2_5D3C_1_0)
    };
    record_fields.set_unk_304(value);
    record_fields.set_unk_308(value);
    let next = index + 1;
    crate::game::layouts::DSmallScoreManager::at(this as usize).set_unk_4a10(next as u32);
    if next > 0x1D {
        crate::game::layouts::DSmallScoreManager::at(this as usize).set_unk_4a10(0);
    }
}

/// Activates the first free entry of the four-entry array.
///
/// # Original
/// - Ghidra: `FUN_8010CFA0` at `0x8010CFA0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010cfa0_FUN_8010cfa0.c`
///
/// # Arguments
/// * `this` - controller object.
///
/// # Returns
/// Nothing; returns early when all four entries are active.
///
/// # Side effects
/// Scans entries from `+0x4A14`; the first entry whose `+0x439C` byte is clear
/// is reset, marked active, and receives `0.8f` or `1.1f` at
/// `+0x433C`/`+0x4340` depending on `0x801DD1D0()`.
///
/// # Safety
/// The `+0x4180` array and its cursor must be live.
///
/// # Confidence
/// medium - the scan, stores and constants are literal; the fade role is
/// inferred from the neighbouring [`small_score_manager_create_small_score`].
pub unsafe fn small_score_manager_create_goal_score(this: usize, position: u32, score: u32, player: u32) {
    let mut index = crate::game::layouts::DSmallScoreManager::at(this as usize).unk_4a14() as usize;
    let record = loop {
        if index > 3 {
            return;
        }
        let candidate = this + index * 0x224;
        let candidate_fields = UirSmallScoreManagerCandidate::at(candidate);
        if candidate_fields.unk_439c() == 0 {
            break candidate;
        }
        index += 1;
        crate::game::layouts::DSmallScoreManager::at(this as usize).set_unk_4a14(index as u32);
    };
    // observed: `r4..r6` pass straight through to 0x80015CE0.
    platform::call4(W92_FUN_80015CE0, (record + 0x4180) as u32, position, score, player);
    SmallScoreGoalRecord::at(record).set_unk_439c(1);
    // observed: `rlwinm. r0,r3,0,24,31` tests the low byte only.
    let value = if call0_u32(W92_FUN_801DD1D0) & 0xFF == 0 {
        platform::read_f32(W92_R2_5D40_0_8)
    } else {
        platform::read_f32(W92_R2_5D38_1_1)
    };
    SmallScoreGoalRecord::at(record).set_unk_433c(value);
    SmallScoreGoalRecord::at(record).set_unk_4340(value);
}
