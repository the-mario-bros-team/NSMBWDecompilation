//! `dWarningManager_c`: 28 functions.
//!
//! Moved from `src/game/stage.rs`, `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B3B20
// ---------------------------------------------------------------------------

/// Reports whether both `r13-0x53A3` and `r13-0x53A4` are non-zero.
///
/// # Original
/// - Ghidra: `FUN_800b3b20` at `0x800B3B20` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3b20_FUN_800b3b20.c`
/// - observed: the two `*(char *)(unaff_r13 + -0x53a3)` /
///   `*(char *)(unaff_r13 + -0x53a4)` tests and the two `return 0;` arms.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when both bytes are non-zero, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both small-data bytes must be readable.
///
/// # Confidence
/// high - the two byte tests are literal.
pub unsafe fn fn_800b3b20() -> u32 {
    if read_u8(SDA_BASE - 0x53A3) == 0 {
        return 0;
    }
    if read_u8(SDA_BASE - 0x53A4) == 0 {
        return 0;
    }
    1
}
}

pub use from_worldmap::*;

/// The functions that came from `src/game/worldmap.rs`.
mod from_worldmap {
    use crate::game::worldmap::*;


/// Clears the global byte at `r13 - 0x53A4`.
///
/// # Original
/// - Ghidra: `FUN_801087E0` at `0x801087E0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801087e0_FUN_801087e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `0` at `0x8042A2DC`.
///
/// # Safety
/// The global address must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn fn_801087e0() {
    platform::write_u8(SDA_53A4_BYTE, 0);
}

/// Requests the `0x2D0` helper record.
///
/// # Original
/// - Ghidra: `FUN_8010D190` at `0x8010D190` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010d190_FUN_8010d190.c`
///
/// # Arguments
/// * none.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162B20(0x2D0, 0, 0)`.
///
/// # Safety
/// The helper must be callable in the current state.
///
/// # Confidence
/// high - the three arguments are literal.
pub unsafe fn fn_8010d190() {
    platform::call3(W92_FUN_80162B20, 0x2D0, 0, 0);
}

/// Builds the four-subobject player controller and its `+0xB0C` state object.
///
/// # Original
/// - Ghidra: `FUN_8010D1A0` at `0x8010D1A0` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010d1a0_FUN_8010d1a0.c`
///
/// # Arguments
/// * `this` - freshly allocated `0xB94`-byte object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor, installs `0x803228B8` at `+0x60`, constructs the
/// five sub-objects at `+0x74`, `+0x260`, `+0x44C`, `+0x638` and `+0x8DC`,
/// builds the embedded state object at `+0xB0C` (interface at `+0xB10`, owner
/// `+0xB1C`, argument record `0x80374C90`), stores `this` at `r13 - 0x53A8`,
/// clears `+0xB54..+0xB60` and clears the byte at `r13 - 0x53A4`.
///
/// # Safety
/// `this` must be a writable `0xB94`-byte allocation.
///
/// # Confidence
/// high - every store, vtable and sub-object constructor is literal.
pub unsafe fn fn_8010d1a0(this: usize) -> usize {
    platform::call0(FUN_8006C420);
    platform::write_u32(this + crate::game::layouts::DWarningManager::OFFSET_VPTR, W92_DATA_803228B8 as u32);
    platform::call1(W92_FUN_80019990, (this + 0x74) as u32);
    platform::call1(W92_FUN_80018CA0, (this + 0x260) as u32);
    platform::call1(W92_FUN_8001A6B0, (this + 0x44C) as u32);
    platform::call1(W92_FUN_80015D60, (this + 0x638) as u32);
    platform::call1(W92_FUN_80016F70, (this + 0x8DC) as u32);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b0c(W92_DATA_80322938 as u32);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b10(W92_DATA_802FEAE8 as u32);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b14(W92_DATA_80322968 as u32);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b18(W92_DATA_80322980 as u32);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b1c(this as u32);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b20(0);
    platform::call4(
        FUN_8015FC90,
        (this + 0xB24) as u32,
        (this + 0xB10) as u32,
        (this + 0xB14) as u32,
        W92_DATA_80374C90 as u32,
    );
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b0c(W92_DATA_80322908 as u32);
    platform::write_u32(SDA_53A8_OBJECT, this as u32);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b54(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b58(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b5c(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b60(0);
    platform::write_u8(SDA_53A4_BYTE, 0);
    this
}

/// Destroys the four-subobject controller and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8010D2D0` at `0x8010D2D0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010d2d0_FUN_8010d2d0.c`
///
/// # Arguments
/// * `this` - controller object, or `0`.
/// * `free_base` - only a strictly positive value frees `this`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` when both `this != 0` and `free_base > 0`.
///
/// # Safety
/// `this` must be a live allocation for the free path.
///
/// # Confidence
/// high - the two guards and the free call are literal; the export's missing
/// argument is the object itself.
pub unsafe fn fn_8010d2d0(this: usize, free_base: i32) -> usize {
    if this != 0 && free_base > 0 {
        platform::call1(FUN_802B9280, this as u32);
    }
    this
}

/// Reports whether all four per-player sub-objects are ready.
///
/// # Original
/// - Ghidra: `FUN_8010D6D0` at `0x8010D6D0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010d6d0_FUN_8010d6d0.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// `1` when `+0x74`, `+0x260`, `+0x44C` and `+0x638` all report ready,
/// otherwise `0`.
///
/// # Side effects
/// Four readiness calls; no stores.
///
/// # Safety
/// All four sub-objects must be live.
///
/// # Confidence
/// high - the short-circuit chain is literal; the final `(-x | x) >> 31` is the
/// export's canonical non-zero test.
pub unsafe fn fn_8010d6d0(this: usize) -> u32 {
    if platform::call1(W92_FUN_80019E00, (this + 0x74) as u32) == 0 {
        return 0;
    }
    if platform::call1(W92_FUN_80019110, (this + 0x260) as u32) == 0 {
        return 0;
    }
    if platform::call1(W92_FUN_8001AB20, (this + 0x44C) as u32) == 0 {
        return 0;
    }
    let value = platform::call1(W92_FUN_800162E0, (this + 0x638) as u32);
    (value.wrapping_neg() | value) >> 31
}

/// Accepts the first controller whose record id is `0` or `1` and opens the
/// next state.
///
/// # Original
/// - Ghidra: `FUN_8010D760` at `0x8010D760` (316 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010d760_FUN_8010d760.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); the incoming `r3` is the controller object
///   the export printed as that helper's "return", and the trailing `bl` at
///   `+0x128` is the epilogue.
///
/// # Arguments
/// * `object` - controller object, the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `r13 - 0x5240` manager's slot `+0x10` returns `1` and
/// `r13 - 0x53A0` is clear, scans the four player records. A record id below
/// `0` aborts without state changes; ids `0` and `1` set their bit in a mask
/// while other ids count as missing. When at least one player was accepted, the
/// mask is installed through `0x80016870`, the state word moves to `3`, the
/// `+0xB48` value is captured, and event `0x80375008` is posted on `+0xB0C`.
/// Clears `+0xB8D` and calls `0x8016F640(0)`.
///
/// # Safety
/// The global manager, the `r13 - 0x5658` record table and the controller
/// sub-object must be live.
///
/// # Confidence
/// medium - the control flow, mask and stores are literal; the `+0x50` record
/// id and the manager slot role are inferred.
pub unsafe fn fn_8010d760(object: usize) {
    let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
    if vcall0(manager, 0x10) == 1 && platform::read_u32(W92_SDA_53A0) == 0 {
        let mut missing = 0u32;
        let mut mask = 0u32;
        let mut abort = false;
        for slot in 0..4usize {
            if platform::call1(W92_FUN_800B4710, slot as u32) == 0 {
                missing += 1;
                continue;
            }
            let table = platform::read_u32(SDA_5658_ARRAY) as usize;
            let record = platform::read_u32(table + slot * 4 + 4) as usize;
            let id = platform::read_i32(record + 0x50);
            if id < 0 {
                abort = true;
                break;
            }
            if id < 2 {
                mask |= 1u32 << slot;
            } else {
                missing += 1;
            }
        }
        if !abort {
            if missing < 4 {
                platform::call2(W92_FUN_80016870, (object + 0x638) as u32, mask);
                platform::write_u32(object + 0xB6C, platform::read_u32(object + 0xB68));
                platform::write_u32(object + 0xB68, 3);
                platform::write_u8(SDA_53A4_BYTE, 1);
                let value = vcall0(object + 0xB0C, 0x28);
                platform::write_u32(object + 0xB48, value);
                let _ = vcall1(
                    object + 0xB0C,
                    0x18,
                    W92_DATA_80375008 as u32,
                );
            }
            platform::write_u8(object + 0xB8D, 0);
            platform::call1(FUN_8016F640, 0);
        }
    }
}

/// Resets four warning entries and selects one player for the controller warning.
///
/// # Original
/// - Ghidra: `FUN_8010D8C0` at `0x8010D8C0` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010d8c0_FUN_8010d8c0.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3`/`r4` are the controller
///   and player index the export printed as that helper's "return".
///
/// # Arguments
/// * `object` - controller object, the incoming `r3`.
/// * `index` - player index, the incoming `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the four `0x80377C88` entries reached through the `r13 - 0x5658`
/// record table, selects the player entry on `+0x260`, binds the handle at
/// `+0x440` to `0x80354E60[index]`, and posts event `0x80374F48` on `+0xB0C`.
///
/// # Safety
/// The controller object must be live and `index` within `0..4`.
///
/// # Confidence
/// medium - the loop, calls and event are literal; `r3`/`r4` are the
/// `(controller, player index)` pair named by the export.
pub unsafe fn fn_8010d8c0(object: usize, index: u32) {
    let table = platform::read_u32(SDA_5658_ARRAY) as usize;
    for slot in 0..4usize {
        let record = platform::read_u32(table + slot * 4 + 4) as usize;
        let entry = platform::read_i32(record + 4) as usize;
        platform::call1(
            FUN_802BC9C0,
            platform::read_u32(G_80377C88_SLOT_TABLE + entry * 4),
        );
    }
    platform::call2(W92_FUN_80019360, (object + 0x260) as u32, index);
    platform::call2(
        W92_FUN_800B3C50,
        platform::read_u32(object + 0x440),
        platform::read_u32(G_80354E60 + index as usize * 4),
    );
    let _ = vcall1(object + 0xB0C, 0x18, W92_DATA_80374F48 as u32);
}

/// Releases the four status entries and selects one player on `+0x44C`.
///
/// # Original
/// - Ghidra: `FUN_8010D970` at `0x8010D970` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010d970_FUN_8010d970.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3`/`r4` are the controller
///   and player index.
///
/// # Arguments
/// * `object` - controller object, the incoming `r3`.
/// * `index` - player index, the incoming `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same four `0x80377C88` releases as [`fn_8010d8c0`], then selects the player
/// on `+0x44C`, binds `+0x62C` to `0x80354E60[index]`, and posts
/// `0x80374F88`.
///
/// # Safety
/// Same as [`fn_8010d8c0`].
///
/// # Confidence
/// medium - identical structure to `0x8010D8C0`; only the offsets and event
/// differ, and both are literal.
pub unsafe fn fn_8010d970(object: usize, index: u32) {
    let table = platform::read_u32(SDA_5658_ARRAY) as usize;
    for slot in 0..4usize {
        let record = platform::read_u32(table + slot * 4 + 4) as usize;
        let entry = platform::read_i32(record + 4) as usize;
        platform::call1(
            FUN_802BC9C0,
            platform::read_u32(G_80377C88_SLOT_TABLE + entry * 4),
        );
    }
    platform::call2(W92_FUN_8001AD70, (object + 0x44C) as u32, index);
    platform::call2(
        W92_FUN_800B3C50,
        platform::read_u32(object + 0x62C),
        platform::read_u32(G_80354E60 + index as usize * 4),
    );
    let _ = vcall1(object + 0xB0C, 0x18, W92_DATA_80374F88 as u32);
}

/// Releases the four status entries and selects one player on `+0x74`.
///
/// # Original
/// - Ghidra: `FUN_8010DA20` at `0x8010DA20` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010da20_FUN_8010da20.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3`/`r4` are the controller
///   and player index.
///
/// # Arguments
/// * `object` - controller object, the incoming `r3`.
/// * `index` - player index, the incoming `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same four `0x80377C88` releases as [`fn_8010d8c0`], then selects the player
/// on `+0x74`, binds `+0x254` to `0x80354E60[index]`, and posts `0x80374F08`.
///
/// # Safety
/// Same as [`fn_8010d8c0`].
///
/// # Confidence
/// medium - identical structure to `0x8010D8C0`; only the offsets and event
/// differ, and both are literal.
pub unsafe fn fn_8010da20(object: usize, index: u32) {
    let table = platform::read_u32(SDA_5658_ARRAY) as usize;
    for slot in 0..4usize {
        let record = platform::read_u32(table + slot * 4 + 4) as usize;
        let entry = platform::read_i32(record + 4) as usize;
        platform::call1(
            FUN_802BC9C0,
            platform::read_u32(G_80377C88_SLOT_TABLE + entry * 4),
        );
    }
    platform::call2(W92_FUN_8001A080, (object + 0x74) as u32, index);
    platform::call2(
        W92_FUN_800B3C50,
        platform::read_u32(object + 0x254),
        platform::read_u32(G_80354E60 + index as usize * 4),
    );
    let _ = vcall1(object + 0xB0C, 0x18, W92_DATA_80374F08 as u32);
}

/// Reports whether the selected player's record is busy.
///
/// # Original
/// - Ghidra: `FUN_8010DAD0` at `0x8010DAD0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010dad0_FUN_8010dad0.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// `true` when `(record->+0x1C & 0x7F1F) != 0`.
///
/// # Side effects
/// Plays sound `0x81` through `0x80195380(r13 - 0x51F8, 0x81, 1)` when busy.
///
/// # Safety
/// The `r13 - 0x5730` table and its record must be live.
///
/// # Confidence
/// medium - the mask, index and sound call are literal; the record role is
/// inferred from the table walk shared by the state handlers.
pub unsafe fn fn_8010dad0(this: usize) -> bool {
    let table = platform::read_u32(W92_SDA_5730) as usize;
    let record = platform::read_u32(
        table + crate::game::layouts::DWarningManager::at(this as usize).unk_b64() as usize * 4 + 4,
    ) as usize;
    let busy = (platform::read_u32(record + 0x1C) & 0x7F1F) != 0;
    if busy {
        platform::call3(
            W92_FUN_80195380,
            platform::read_u32(W92_SDA_51F8),
            0x81,
            1,
        );
    }
    busy
}

/// Reports the busy flag and releases the controller when it is set.
///
/// # Original
/// - Ghidra: `FUN_8010DB50` at `0x8010DB50` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010db50_FUN_8010db50.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// `true` when `r13 - 0x53A0` is non-zero.
///
/// # Side effects
/// Calls `0x8010E490(this, 1)` when the flag is set.
///
/// # Safety
/// `this` must be live for the release path.
///
/// # Confidence
/// high - the flag read, call and return are literal.
pub unsafe fn fn_8010db50(this: usize) -> bool {
    let busy = platform::read_u32(W92_SDA_53A0) != 0;
    if busy {
        platform::call2(FUN_8010E490, this as u32, 1);
    }
    busy
}

/// Chooses the next mode from `+0xB50` and opens the next state.
///
/// # Original
/// - Ghidra: `FUN_8010DB90` at `0x8010DB90` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010db90_FUN_8010db90.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the manager slot `+0x10` returns `1`, `r13 - 0x53A0` is clear and
/// `+0xB09` is zero, sets `r13 - 0x53A4`, stores state `4` at `+0xB68`, maps
/// `+0xB50` through the export's nine-case table into `+0xAFC`, and posts
/// event `0x80375088` on `+0xB0C`. Values of `+0xB50` above `8` are stored
/// unchanged.
///
/// # Safety
/// The global manager and the `+0xB0C` sub-object must be live.
///
/// # Confidence
/// medium - the switch mapping is literal; the meaning of the mapped word is
/// unknown.
pub unsafe fn fn_8010db90(this: usize) {
    let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
    if vcall0(manager, 0x10) == 1
        && platform::read_u32(W92_SDA_53A0) == 0
        && crate::game::layouts::DWarningManager::at(this as usize).unk_b09() == 0
    {
        platform::write_u8(SDA_53A4_BYTE, 1);
        let mode = crate::game::layouts::DWarningManager::at(this as usize).unk_b50();
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_b68(4);
        let mapped = if mode < 9 {
            match mode {
                0 => 0,
                1 => 4,
                3 | 8 => 2,
                4 => 6,
                5 => 5,
                6 => 3,
                _ => 1,
            }
        } else {
            mode
        };
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_afc(mapped);
        let _ = vcall1(
            this + 0xB0C,
            0x18,
            W92_DATA_80375088 as u32,
        );
    }
}

/// Updates the `+0x74` player sub-object and requests the next state.
///
/// # Original
/// - Ghidra: `FUN_8010DFE0` at `0x8010DFE0` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010dfe0_FUN_8010dfe0.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns when [`fn_8010db50`] reports busy or `+0x25A` is set. Otherwise
/// clears `+0xB8C`, updates `+0x74`, and when the selected player record's
/// `+0x10` word is not `2`, calls the next-state request and clears the
/// per-player word at `this + index * 4 + 0xB54`.
///
/// # Safety
/// The `r13 - 0x5658` record table and the `+0x74` sub-object must be live.
///
/// # Confidence
/// medium - the guards, store and calls are literal; the record word role is
/// inferred.
pub unsafe fn fn_8010dfe0(this: usize) {
    if platform::call1(W92_FUN_8010DB50, this as u32) != 0 {
        return;
    }
    platform::call1(W92_FUN_80019D70, (this + 0x74) as u32);
    if crate::game::layouts::DWarningManager::at(this as usize).unk_25a() != 0 {
        return;
    }
    let table = platform::read_u32(SDA_5658_ARRAY) as usize;
    let record = platform::read_u32(
        table + crate::game::layouts::DWarningManager::at(this as usize).unk_b64() as usize * 4 + 4,
    ) as usize;
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8c(0);
    if platform::read_i32(record + 0x10) == 2 {
        return;
    }
    platform::call1(W92_FUN_8010DB30, this as u32);
    platform::write_u32(
        this + crate::game::layouts::DWarningManager::at(this as usize).unk_b64() as usize * 4 + 0xB54,
        0,
    );
    platform::call1(W92_FUN_8001A0A0, (this + 0x74) as u32);
}

/// Updates the `+0x260` player sub-object and requests the next state.
///
/// # Original
/// - Ghidra: `FUN_8010E0A0` at `0x8010E0A0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e0a0_FUN_8010e0a0.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns when [`fn_8010db50`] reports busy or `+0x446` is set. Otherwise
/// clears `+0xB8C`, updates `+0x260`, and when [`fn_8010dad0`] reports busy,
/// calls the next-state request and clears `+0x260` again.
///
/// # Safety
/// The `+0x260` sub-object and the `r13 - 0x5730` record must be live.
///
/// # Confidence
/// medium - the guards and calls are literal; the sub-object role is inferred
/// from the shared handler shape.
pub unsafe fn fn_8010e0a0(this: usize) {
    if platform::call1(W92_FUN_8010DB50, this as u32) != 0 {
        return;
    }
    platform::call1(W92_FUN_80019080, (this + 0x260) as u32);
    if crate::game::layouts::DWarningManager::at(this as usize).unk_446() != 0 {
        return;
    }
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8c(0);
    if !crate::platform::in_frame(0x8010_DAD0, || fn_8010dad0(this)) {
        return;
    }
    platform::call1(W92_FUN_8010DB30, this as u32);
    platform::call1(W92_FUN_80019380, (this + 0x260) as u32);
}

/// Updates the `+0x44C` player sub-object and requests the next state.
///
/// # Original
/// - Ghidra: `FUN_8010E130` at `0x8010E130` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e130_FUN_8010e130.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns when [`fn_8010db50`] reports busy or `+0x632` is set. Otherwise
/// clears `+0xB8C`, updates `+0x44C`, and when [`fn_8010dad0`] reports busy,
/// calls the next-state request and clears `+0x44C` again.
///
/// # Safety
/// The `+0x44C` sub-object and the `r13 - 0x5730` record must be live.
///
/// # Confidence
/// medium - the guards and calls are literal; the sub-object role is inferred
/// from the shared handler shape.
pub unsafe fn fn_8010e130(this: usize) {
    if platform::call1(W92_FUN_8010DB50, this as u32) != 0 {
        return;
    }
    platform::call1(W92_FUN_8001AA90, (this + 0x44C) as u32);
    if crate::game::layouts::DWarningManager::at(this as usize).unk_632() != 0 {
        return;
    }
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8c(0);
    if !crate::platform::in_frame(0x8010_DAD0, || fn_8010dad0(this)) {
        return;
    }
    platform::call1(W92_FUN_8010DB30, this as u32);
    platform::call1(W92_FUN_8001AD90, (this + 0x44C) as u32);
}

/// Picks the first active player sub-object to update, or opens the next state.
///
/// # Original
/// - Ghidra: `FUN_8010E1C0` at `0x8010E1C0` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e1c0_FUN_8010e1c0.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When not busy, checks `+0x25A`, `+0x446` and `+0x632` in that order and
/// updates only the first matching `+0x74`/`+0x260`/`+0x44C` sub-object. When
/// all three bytes are clear, stores state `5` at `+0xB68` and posts event
/// `0x80374EC8`.
///
/// # Safety
/// The three sub-objects must be live.
///
/// # Confidence
/// medium - the nested dispatch and stores are literal; the sub-object roles
/// are inferred.
pub unsafe fn fn_8010e1c0(this: usize) {
    if platform::call1(W92_FUN_8010DB50, this as u32) != 0 {
        return;
    }
    if crate::game::layouts::DWarningManager::at(this as usize).unk_25a() != 0 {
        platform::call1(W92_FUN_80019D70, (this + 0x74) as u32);
        return;
    }
    if crate::game::layouts::DWarningManager::at(this as usize).unk_446() != 0 {
        platform::call1(W92_FUN_80019080, (this + 0x260) as u32);
        return;
    }
    if crate::game::layouts::DWarningManager::at(this as usize).unk_632() != 0 {
        platform::call1(W92_FUN_8001AA90, (this + 0x44C) as u32);
        return;
    }
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b68(5);
    let _ = vcall1(
        this + 0xB0C,
        0x18,
        W92_DATA_80374EC8 as u32,
    );
}

/// Restores the saved state when the `+0x8BD` flag is clear.
///
/// # Original
/// - Ghidra: `FUN_8010E280` at `0x8010E280` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e280_FUN_8010e280.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates `+0x638`, then when `+0x8BD` is zero copies `+0xB6C` to `+0xB68`,
/// clears `r13 - 0x53A4` and posts `+0xB48` as the event on `+0xB0C`.
///
/// # Safety
/// The `+0x638` sub-object and `+0xB0C` state object must be live.
///
/// # Confidence
/// high - the guard, copy, global clear and event post are literal.
pub unsafe fn fn_8010e280(this: usize) {
    platform::call1(W92_FUN_80016210, (this + 0x638) as u32);
    if crate::game::layouts::DWarningManager::at(this as usize).unk_8bd() == 0 {
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_b68(crate::game::layouts::DWarningManager::at(this as usize).unk_b6c());
        platform::write_u8(SDA_53A4_BYTE, 0);
        let _ = vcall1(
            this + 0xB0C,
            0x18,
            crate::game::layouts::DWarningManager::at(this as usize).unk_b48(),
        );
    }
}

/// Rolls the three state words back and restores the saved event.
///
/// # Original
/// - Ghidra: `FUN_8010E310` at `0x8010E310` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e310_FUN_8010e310.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When not busy and `+0xB09` is clear, updates `+0x8DC`, shifts
/// `+0xB70 -> +0xB6C -> +0xB68`, clears `r13 - 0x53A4`, commits the controller
/// assignment with `0x800B45A0`, posts the saved `+0xB48` event, copies
/// `+0xB4C` into `+0xB48`, and clears `+0xB8E` when all four per-player words
/// `+0xB7C..+0xB88` equal `4`.
///
/// # Safety
/// The `+0x8DC` and `+0xB0C` sub-objects must be live.
///
/// # Confidence
/// medium - every shift and store is literal; the per-player word role is
/// inferred.
pub unsafe fn fn_8010e310(this: usize) {
    if platform::call1(W92_FUN_8010DB50, this as u32) != 0 {
        return;
    }
    platform::call1(W92_FUN_80017340, (this + 0x8DC) as u32);
    if crate::game::layouts::DWarningManager::at(this as usize).unk_b09() != 0 {
        return;
    }
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b68(crate::game::layouts::DWarningManager::at(this as usize).unk_b6c());
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b6c(crate::game::layouts::DWarningManager::at(this as usize).unk_b70());
    platform::write_u8(SDA_53A4_BYTE, 0);
    platform::call0(W92_FUN_800B45A0);
    let _ = vcall1(
        this + 0xB0C,
        0x18,
        crate::game::layouts::DWarningManager::at(this as usize).unk_b48(),
    );
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b48(crate::game::layouts::DWarningManager::at(this as usize).unk_b4c());
    if crate::game::layouts::DWarningManager::at(this as usize).unk_b7c() == 4
        && crate::game::layouts::DWarningManager::at(this as usize).unk_b80() == 4
        && crate::game::layouts::DWarningManager::at(this as usize).unk_b84() == 4
        && crate::game::layouts::DWarningManager::at(this as usize).unk_b88() == 4
    {
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8e(0);
    }
}

/// Clears the active flag and opens state `5` again.
///
/// # Original
/// - Ghidra: `FUN_8010E400` at `0x8010E400` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e400_FUN_8010e400.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When not busy and `+0xB09` is clear, updates `+0x8DC`, clears
/// `r13 - 0x53A4` and `+0xB8F`, stores state `5` and posts `0x80374EC8`.
///
/// # Safety
/// The `+0x8DC` and `+0xB0C` sub-objects must be live.
///
/// # Confidence
/// high - all guards, stores and the event id are literal.
pub unsafe fn fn_8010e400(this: usize) {
    if platform::call1(W92_FUN_8010DB50, this as u32) != 0 {
        return;
    }
    platform::call1(W92_FUN_80017340, (this + 0x8DC) as u32);
    if crate::game::layouts::DWarningManager::at(this as usize).unk_b09() != 0 {
        return;
    }
    platform::write_u8(SDA_53A4_BYTE, 0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8f(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b68(5);
    let _ = vcall1(
        this + 0xB0C,
        0x18,
        W92_DATA_80374EC8 as u32,
    );
}

/// Fully releases the controller's per-player state.
///
/// # Original
/// - Ghidra: `FUN_8010E490` at `0x8010E490` (360 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e490_FUN_8010e490.c`
///
/// # Arguments
/// * `this` - four-subobject controller.
/// * `keep_global` - when `0`, also clears the global busy word
///   `r13 - 0x53A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0xB74`/`+0xB78`, `r13 - 0x53A4` and the flags
/// `+0xB8D`/`+0xB8E`/`+0xB90`/`+0xB8F`; resets the five state words
/// `+0xB68..+0xB70` to `5` and `+0xB7C..+0xB88` to `4`; closes the three
/// optional sub-objects at `+0x210`, `+0x3FC` and `+0x5E8` when their
/// `+0x259`/`+0x445`/`+0x631` bytes are set; clears the two `0x8BD`/`0xB09`
/// flags; clears `+0xB50`; and posts `0x80374EC8` on `+0xB0C`.
///
/// # Safety
/// All sub-objects reached by a set flag must be live.
///
/// # Confidence
/// high - every guard, offset and event id is literal.
pub unsafe fn fn_8010e490(this: usize, keep_global: i32) {
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b74(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b78(0);
    platform::write_u8(SDA_53A4_BYTE, 0);
    if keep_global == 0 {
        platform::write_u32(W92_SDA_53A0, 0);
    }
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8d(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8e(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b90(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b68(5);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b6c(5);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b70(5);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b7c(4);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b80(4);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b84(4);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b88(4);
    if crate::game::layouts::DWarningManager::at(this as usize).unk_259() != 0 {
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_259(0);
        let _ = vcall1(
            this + 0x210,
            0x18,
            W92_DATA_803523F8 as u32,
        );
    }
    if crate::game::layouts::DWarningManager::at(this as usize).unk_445() != 0 {
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_445(0);
        let _ = vcall1(
            this + 0x3FC,
            0x18,
            W92_DATA_803522F8 as u32,
        );
    }
    if crate::game::layouts::DWarningManager::at(this as usize).unk_631() != 0 {
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_631(0);
        let _ = vcall1(
            this + 0x5E8,
            0x18,
            W92_DATA_803524F8 as u32,
        );
    }
    if crate::game::layouts::DWarningManager::at(this as usize).unk_8bd() != 0 {
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_8bd(0);
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_8c2(1);
    }
    if crate::game::layouts::DWarningManager::at(this as usize).unk_b09() != 0 {
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_b09(0);
        crate::game::layouts::DWarningManager::at(this as usize).set_unk_b0a(1);
        platform::call1(W92_FUN_80017340, (this + 0x8DC) as u32);
    }
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8f(0);
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b50(0);
    let _ = vcall1(
        this + 0xB0C,
        0x18,
        W92_DATA_80374EC8 as u32,
    );
}

/// Opens the controller's `+0xB0C` state object.
///
/// # Original
/// - Ghidra: `FUN_8010DB30` at `0x8010DB30` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010db30_FUN_8010db30.c`
///
/// # Arguments
/// * `this` - `0x264`-record controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0xB8C` and posts event `0x80374FC8` on the `+0xB0C` interface.
///
/// # Safety
/// `this + 0xB0C` must hold a live interface vtable.
///
/// # Confidence
/// medium - the store and the virtual call are literal; the export warns
/// about an unrecovered jump table at `0x8010DB4C`, but the indirect slot call
/// is still printed.
pub unsafe fn fn_8010db30(this: usize) {
    crate::game::layouts::DWarningManager::at(this as usize).set_unk_b8c(1);
    let _ = vcall1(this + 0xB0C, 0x18, W97_EVENT_80374FC8 as u32);
}

/// Stores a validated object pointer and returns the following word.
///
/// # Original
/// - Ghidra: `FUN_8010E670` at `0x8010E670` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e670_FUN_8010e670.c`
///
/// # Arguments
/// * `this` - record receiving the pointer at `+0x0C`.
/// * `object` - candidate; its vtable slot `+0x0C` must return `0`.
///
/// # Returns
/// `this + 4` when the object was accepted, `0` otherwise.
///
/// # Side effects
/// One virtual validation call and one pointer store.
///
/// # Safety
/// `object` must point at a live vtable.
///
/// # Confidence
/// high - the branch, store and `+4` result are literal.
pub unsafe fn fn_8010e670(this: usize, object: usize) -> usize {
    if vcall0(object, 0x0C) == 0 {
        platform::write_u32(this + 0x0C, object as u32);
        this + 4
    } else {
        0
    }
}

/// Releases the named state object and optionally frees the wrapper
/// (byte-identical to [`fn_8010bf30`]).
///
/// # Original
/// - Ghidra: `FUN_8010EE80` at `0x8010EE80` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010ee80_FUN_8010ee80.c`
///
/// # Arguments
/// * `this` - object, possibly null.
/// * `free_base` - when positive, the wrapper is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` for every non-null `this`, then `0x802B9280(this)`
/// when `free_base > 0`.
///
/// # Safety
/// A non-null `this` must be a live state/name object.
///
/// # Confidence
/// high - identical instruction sequence to `0x8010BF30`.
pub unsafe fn fn_8010ee80(this: usize, free_base: i32) -> usize {
    if this != 0 {
        platform::call2(FUN_8015F800, this as u32, 0);
        if free_base > 0 {
            platform::call1(FUN_802B9280, this as u32);
        }
    }
    this
}

/// Frees a raw block through a three-argument allocator helper.
///
/// Ghidra prints `FUN_802DCBFC(param_2, param_2, param_1)`: the second argument
/// is the same register as the first. The export does not name either role, so
/// both are preserved.
///
/// # Original
/// - Ghidra: `FUN_8010E7D0` at `0x8010E7D0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e7d0_FUN_8010e7d0.c`
///
/// # Arguments
/// * `a` - third argument (incoming `r5`).
/// * `b` - first and second argument (incoming `r3`/`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One dispatched call with `r3 = b`, `r4 = b`, `r5 = a`.
///
/// # Safety
/// `a + 0x18` must hold a readable three-word descriptor and `b` must be the
/// object that descriptor adjusts.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802DCBFC` are
/// the four literal instructions; the callee's identity is not named.
pub unsafe fn fn_8010e7d0(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x18, b, a);
}

/// Second copy of [`fn_8010e7d0`], with the descriptor at `a + 0x0C`.
///
/// Ghidra keeps them as separate symbols; the bodies differ only in the
/// `addi r12,r5,K` immediate.
///
/// # Original
/// - Ghidra: `FUN_8010E800` at `0x8010E800` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010e800_FUN_8010e800.c`
///
/// # Arguments
/// * `a` - descriptor base (incoming `r3`).
/// * `b` - object passed in `r3`/`r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One dispatched call with `r3 = b`, `r4 = b`, `r5 = a`.
///
/// # Safety
/// `a + 0x0C` must hold a readable three-word descriptor and `b` must be the
/// object that descriptor adjusts.
///
/// # Confidence
/// high - byte-identical to [`fn_8010e7d0`] apart from the `+0x0C` descriptor
/// offset.
pub unsafe fn fn_8010e800(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0xc, b, a);
}

/// Chooses the active player slot from the four-entry selection table.
///
/// The function is entered with the overlay object in `r3`; Ghidra prints the
/// `_savegpr0_25` helper as `FUN_802DCD6C()` and uses its preserved `r3` as the
/// object. The helper call is therefore not reproduced.
///
/// # Original
/// - Ghidra: `FUN_8010DE30` at `0x8010DE30` (400 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010de30_FUN_8010de30.c`
///
/// # Arguments
/// * `object` - overlay with the per-player words at `+0xB54`, the cursor
///   `+0xB78` and the latch `+0xB90`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `r13-0x53A4`, the four `+0xB54` words and the selection handlers.
///
/// # Safety
/// `object` must be live and the SDA tables at `r13-0x5704`/`-0x5658` must be
/// readable.
///
/// # Confidence
/// medium - the loop, the handler ladder and every write are literal; the
/// savegpr artifact is identified from its use as the incoming object.
pub unsafe fn fn_8010de30(object: usize) {
    if read_i16(W103_SDA_6F4E) == 0 {
        return;
    }
    let manager = platform::read_u32(W103_SDA_5240);
    let result = vcall0(manager as usize, 0x10);
    let leading = result.wrapping_sub(1).leading_zeros();
    if (leading >> 5) == 0
        || platform::read_i32(W103_SDA_53A0) != 0
        || crate::game::layouts::DWarningManager::at(object as usize).unk_b90() != 0
    {
        return;
    }
    let counts = platform::read_u32(W103_SDA_5704) as usize;
    let table = platform::read_u32(W103_SDA_5658) as usize;
    let mut handled = false;
    for index in 0..4usize {
        if platform::read_i32(counts + 0x384 + index * 4) <= 0 {
            continue;
        }
        let owner = platform::read_u32(table + index * 4 + 4) as usize;
        let value = platform::read_i32(owner + 0x10);
        let slot = object + index * 4 + 0xB54;
        if platform::read_i32(slot) == 3 {
            platform::write_i32(slot, value);
        } else if (value != platform::read_i32(slot) || value == 2) && value < 3 {
            crate::game::layouts::DWarningManager::at(object as usize).set_unk_b8c(1);
            crate::game::layouts::DWarningManager::at(object as usize).set_unk_b64((index as i32) as u32);
            if platform::read_u8(W103_SDA_53A4) != 0 {
                platform::call3(
                    W103_FUN_80195380,
                    platform::read_u32(W103_SDA_51F8),
                    0x7F,
                    1,
                );
            }
            platform::write_u8(W103_SDA_53A4, 1);
            match value {
                0 => {
                    platform::write_i32(slot, 0);
                    platform::call2(W103_FUN_8010D970, object as u32, index as u32);
                    crate::game::layouts::DWarningManager::at(object as usize).set_unk_b68((2) as u32);
                    handled = true;
                }
                1 => {
                    platform::write_i32(slot, 1);
                    platform::call2(W103_FUN_8010D8C0, object as u32, index as u32);
                    crate::game::layouts::DWarningManager::at(object as usize).set_unk_b68((1) as u32);
                    handled = true;
                }
                2 => {
                    platform::call2(W103_FUN_8010DA20, object as u32, index as u32);
                    crate::game::layouts::DWarningManager::at(object as usize).set_unk_b68((0) as u32);
                    handled = true;
                }
                _ => {}
            }
            if handled {
                break;
            }
        }
    }
    if !handled {
        platform::write_u8(W103_SDA_53A4, 0);
    }
}

/// Advances the four-slot selection queue and commits the chosen handler.
///
/// # Original
/// - Ghidra: `FUN_8010DC80` at `0x8010DC80` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010dc80_FUN_8010dc80.c`
///
/// # Arguments
/// * `object` - overlay with the queue cursor `+0xB78`, the four `+0xB7C`
///   slots, the packet at `+0xB0C` and the commit words at `+0xB48..+0xB88`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rotates the queue, calls one owner vtable, and on success rewrites six
/// state words plus the packet slot.
///
/// # Safety
/// `object` must be live; `r13-0x5240`, `r13-0x5658` and the owner vtables
/// must be readable.
///
/// # Confidence
/// medium - the queue arithmetic and every store are literal; the two indirect
/// calls are resolved with the object pointer as `r3`, which the export does not
/// print.
pub unsafe fn fn_8010dc80(object: usize) {
    if read_i16(W103_SDA_6F4E) == 0 {
        return;
    }
    let manager = platform::read_u32(W103_SDA_5240);
    let result = vcall0(manager as usize, 0x10);
    let leading = result.wrapping_sub(1).leading_zeros();
    if (leading >> 5) == 0
        || platform::read_i32(W103_SDA_53A0) != 0
        || platform::read_u8(object + 0xB09) != 0
    {
        return;
    }
    let cursor = platform::read_i32(object + 0xB78);
    let next = cursor + 1;
    let slot = object + cursor as usize * 4;
    let previous = platform::read_u32(slot + 0xB7C);
    platform::write_u32(slot + 0xB7C, 4);
    platform::write_i32(object + 0xB78, if next > 3 { 0 } else { next });
    if previous < 4 {
        let table = platform::read_u32(W103_SDA_5658) as usize;
        let owner = platform::read_u32(table + previous as usize * 4 + 4) as usize;
        // observed: `lwzu r12,0x5C(r3)` leaves `owner+0x5C` as the call's `r3`.
        let vtable = platform::read_u32(owner + 0x5C) as usize;
        let entry = platform::read_u32(vtable + 0x28) as usize;
        let child = platform::call1(entry, (owner + 0x5C) as u32) as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let check = platform::call2(
            platform::read_u32(child_vtable + 0x10) as usize,
            child as u32,
            0x8037_1870,
        );
        if check == 0 {
            platform::write_u32(object + 0xAF4, previous);
            platform::write_u32(object + 0xAFC, 0);
            platform::write_u8(W103_SDA_53A4, 1);
            platform::write_u32(object + 0xB70, platform::read_u32(object + 0xB6C));
            platform::write_u32(object + 0xB6C, platform::read_u32(object + 0xB68));
            platform::write_u32(object + 0xB68, 4);
            platform::write_u32(object + 0xB4C, platform::read_u32(object + 0xB48));
            let value = vcall0(object + 0xB0C, 0x28);
            platform::write_u32(object + 0xB48, value);
            platform::call0(W103_FUN_800B4540);
            vcall1(object + 0xB0C, 0x18, 0x8037_5048);
            return;
        }
    }
    if platform::read_i32(object + 0xB7C) == 4
        && platform::read_i32(object + 0xB80) == 4
        && platform::read_i32(object + 0xB84) == 4
        && platform::read_i32(object + 0xB88) == 4
    {
        platform::write_u8(object + 0xB8E, 0);
    }
}
}

