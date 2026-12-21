//! `dHbm`: 23 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;


/// Constructs the `HomeButton2` helper object.
///
/// # Original
/// - Ghidra: `FUN_80109350` at `0x80109350` (296 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109350_FUN_80109350.c`
///
/// # Arguments
/// * `object` - object base to initialise.
/// * `arg` - value stored at `+0x00` and forwarded to the `0x802B9270`
///   allocator; the export never names it.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Clears `+0x7C..+0x9C` and `+0x1D0..+0x1F0`, initialises the six embedded
/// resource records at `+0x04..+0x68`, the load record at `+0xA0` (`0x40`
/// bytes), the string block at `+0xE0` (`0x40` bytes) and the scratch block at
/// `+0x120` (`0xB0` bytes), then stores the `0x20`-byte allocation at `+0x84`.
///
/// # Safety
/// `object` must be writable for at least `0x1F4` bytes.
///
/// # Confidence
/// medium - every store and call is literal; the meaning of `arg` and of the
/// six `0x8008F140` records is inferred from the loader in [`fn_80109480`].
pub unsafe fn fn_80109350(object: usize, arg: u32) -> usize {
    platform::write_u32(object, arg);
    for offset in [0x04usize, 0x18, 0x2C, 0x40, 0x54, 0x68] {
        platform::call1(FUN_8008F140, (object + offset) as u32);
    }
    let initial_timer = platform::read_u32(R2_5E00_ZERO);
    for offset in [0x7Cusize, 0x80, 0x84, 0x88, 0x8C, 0x90, 0x94, 0x98, 0x9C] {
        platform::write_u32(object + offset, 0);
    }
    platform::write_u32(object + 0x1D0, 0);
    platform::write_u32(object + 0x1D4, 0);
    platform::write_u32(object + 0x1D8, 8);
    platform::write_u32(object + 0x1DC, 0);
    platform::write_u32(object + 0x1E0, initial_timer);
    platform::write_u32(object + 0x1E4, 0);
    platform::write_u32(object + 0x1E8, 0);
    platform::write_u32(object + 0x1EC, 0);
    platform::write_u32(object + 0x1F0, 0);
    crate::platform::in_frame(0x8010_9950, || fn_80109950(object));
    fn_80109a40(object);
    platform::call3(FUN_800046B4, (object + 0x120) as u32, 0, 0xB0);
    crate::platform::in_frame(0x8010_9A50, || fn_80109a50(object));
    fn_80109ad0(object);
    fn_80109ae0(object);
    fn_80109af0(object);
    fn_80109b00(object);
    fn_80109b10(object);
    let allocation = platform::call3(FUN_802B9270, 0x18700, arg, 0x20);
    platform::write_u32(object + 0x84, allocation);
    object
}

/// Loads the six resources and starts the animation bank once all are present.
///
/// # Original
/// - Ghidra: `FUN_80109480` at `0x80109480` (468 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109480_FUN_80109480.c`
///
/// # Arguments
/// * `object` - helper object; `+0x00` is the arena tag, `+0x88`/`+0x8C`
////   `+0x90`/`+0x94`/`+0x98` are the five name strings.
///
/// # Returns
/// `1` when all six handles are non-zero and the animation bank was started,
/// `0` otherwise.
///
/// # Side effects
/// Up to six `0x8008F1B0` loads, one `0x8023A010` render-object build, then
/// `0x80174E10`, `0x801750E0`, `0x80174FD0`, `0x801750A0`, `0x80175040` and
/// the `+0x1D0` state store.
///
/// # Safety
/// `object` and the name strings it points at must be readable.
///
/// # Confidence
/// medium - the handles and the guard are literal; the `+0x1F` slot is the only
/// one that goes through the render-object builder, so its role is inferred.
pub unsafe fn fn_80109480(object: usize) -> u32 {
    if platform::read_u32(object + 0xA0) == 0 {
        platform::write_u32(
            object + 0xA0,
            platform::call4(
                FUN_8008F1B0,
                (object + 0x04) as u32,
                platform::read_u32(object + 0x88),
                0,
                platform::read_u32(object),
            ),
        );
    }
    if platform::read_u32(object + 0xA4) == 0 {
        platform::write_u32(
            object + 0xA4,
            platform::call4(
                FUN_8008F1B0,
                (object + 0x18) as u32,
                platform::read_u32(object + 0x8C),
                0,
                platform::read_u32(object),
            ),
        );
    }
    if platform::read_u32(object + 0xA8) == 0 {
        platform::write_u32(
            object + 0xA8,
            platform::call4(
                FUN_8008F1B0,
                (object + 0x2C) as u32,
                platform::read_u32(object + 0x90),
                0,
                platform::read_u32(object),
            ),
        );
    }
    if platform::read_u32(object + 0xAC) == 0 {
        platform::write_u32(
            object + 0xAC,
            platform::call4(
                FUN_8008F1B0,
                (object + 0x40) as u32,
                platform::read_u32(object + 0x94),
                0,
                platform::read_u32(object),
            ),
        );
        platform::write_u32(object + 0xC8, platform::read_u32(object + 0x44));
    }
    if platform::read_u32(object + 0x7C) == 0 {
        let loaded = platform::call4(
            FUN_8008F1B0,
            (object + 0x54) as u32,
            platform::read_u32(object + 0x98),
            0,
            platform::read_u32(object),
        );
        if loaded != 0 {
            let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
            record[0] = loaded;
            let handle = platform::call2(FUN_8023A010, record.as_mut_ptr() as u32, 0);
            platform::write_u32(object + 0x7C, handle);
            platform::call1(FUN_8023ECE0, (object + 0x7C) as u32);
        }
    }
    if platform::read_u32(object + 0x80) == 0 {
        platform::write_u32(
            object + 0x80,
            platform::call4(
                FUN_8008F1B0,
                (object + 0x68) as u32,
                platform::read_u32(object + 0x9C),
                0,
                platform::read_u32(object),
            ),
        );
    }
    let mut ready = false;
    if platform::read_u32(object + 0xA0) != 0
        && platform::read_u32(object + 0xA4) != 0
        && platform::read_u32(object + 0xA8) != 0
        && platform::read_u32(object + 0xAC) != 0
        && platform::read_u32(object + 0x7C) != 0
        && platform::read_u32(object + 0x80) != 0
    {
        ready = true;
    }
    if ready {
        platform::call1(FUN_80174E10, (object + 0xA0) as u32);
        platform::call3(
            FUN_801750E0,
            platform::read_u32(object + 0x80),
            platform::read_u32(object + 0x84),
            0x18700,
        );
        platform::call1(FUN_80174FD0, 1);
        platform::call1(FUN_801750A0, 0);
        platform::call3(
            FUN_80175040,
            platform::read_u8(SDA_53D8_MODE_A) as u32,
            platform::read_u8(SDA_53D9_MODE_B) as u32,
            platform::read_u8(SDA_53DA_MODE_C) as u32,
        );
        platform::write_u32(object + 0x1D0, 1);
    }
    if ready {
        1
    } else {
        0
    }
}

/// Advances the three-state load machine and runs the fade timer.
///
/// # Original
/// - Ghidra: `FUN_80109660` at `0x80109660` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109660_FUN_80109660.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D0` is the state, `+0x1D8` the flag word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State `3` runs [`fn_80109c80`]; state `1` runs [`fn_8010a0f0`],
/// [`fn_80109c00`], then [`fn_8010a010`]/[`fn_80109e70`] depending on the
/// `+0x1D8` bits; state `2` waits for `0x80107850` and then runs
/// [`fn_80109b20`] and [`fn_80109d10`]. [`fn_80109ec0`] always runs last.
///
/// # Safety
/// `object` must stay live across the called handlers.
///
/// # Confidence
/// medium - the state ladder is literal; `0x80109C00` is printed `void` while
/// its `r3` is used as a boolean, and `0x80109B20`/`0x80109C80` are printed
/// without the actor argument they still receive in `r3`.
pub unsafe fn fn_80109660(object: usize) {
    if platform::read_i32(object + 0x1D0) == 3 {
        crate::platform::in_frame(0x8010_9C80, || fn_80109c80(object));
    }
    if platform::read_i32(object + 0x1D0) == 1 {
        crate::platform::in_frame(0x8010_A0F0, || fn_8010a0f0(object));
        if crate::platform::in_frame(0x8010_9C00, || fn_80109c00()) != 0 {
            let flags = platform::read_u32(object + 0x1D8);
            if flags == 0 {
                fn_8010a010(object);
                platform::write_u32(object + 0x1D0, 3);
            } else if flags & 0xD == 0 {
                crate::platform::in_frame(0x8010_9E70, || fn_80109e70(object));
            }
        }
    }
    if platform::read_i32(object + 0x1D0) == 2
        && platform::call1(FUN_80107850, platform::read_u32(SDA_53E8_LOAD_STATE)) == 0
    {
        crate::platform::in_frame(0x8010_9B20, || fn_80109b20(object as u32));
        crate::platform::in_frame(0x8010_9D10, || fn_80109d10(object));
    }
    crate::platform::in_frame(0x8010_9EC0, || fn_80109ec0(object));
}

/// Submits one layout command block while the machine waits in state `2`.
///
/// # Original
/// - Ghidra: `FUN_80109730` at `0x80109730` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109730_FUN_80109730.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D0` must be `2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801092E0` with a five-word stack block whose first word is
/// `0xFFFFFFFF`, then `0x80109780` (untranslated, it builds its own stack
/// record) and `0x80174FA0`.
///
/// # Safety
/// `object` must be live while the three callees run.
///
/// # Confidence
/// high - the state guard, the block initialisation and the three calls are
/// literal.
pub unsafe fn fn_80109730(object: usize) {
    if platform::read_i32(object + 0x1D0) == 2 {
        let mut command = crate::platform::GuestLocal::new( [0u32; 5]);
        command[0] = 0xFFFF_FFFF;
        platform::call1(FUN_801092E0, command.as_mut_ptr() as u32);
        platform::call0(FUN_80109780);
        platform::call0(FUN_80174FA0);
    }
}

/// Resets the `+0xA0` load block and seeds the region progress fraction.
///
/// # Original
/// - Ghidra: `FUN_80109950` at `0x80109950` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109950_FUN_80109950.c`
///
/// # Arguments
/// * `object` - helper object; `+0x00` is the arena tag and `+0xD4` receives
///   the region progress fraction.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0xA0..+0xDF`, allocates `0x80000` bytes with tag `*object`, stores
/// the handle at `+0xB0`, the `1.0f` word at `+0xD0`/`+0xD8`, `0x80000` at
/// `+0xCC`, clears the three `+0x1E4..+0x1EC` callbacks, and writes
/// `(current - 2^52) / (total - 2^52)` at `+0xD4`.
///
/// # Safety
/// `object` must be writable through `+0xDF` and the allocator must succeed.
///
/// # Confidence
/// medium - every store is literal; the region table layout (six halfwords per
/// entry at `0x803504E0`, selected by the `r13 - 0x4778` index) is inferred.
pub unsafe fn fn_80109950(object: usize) {
    platform::call3(FUN_800046B4, (object + 0xA0) as u32, 0, 0x40);
    platform::write_u32(object + 0xA0, 0);
    platform::write_u32(object + 0xA4, 0);
    platform::write_u32(object + 0xA8, 0);
    platform::write_u32(object + 0xAC, 0);
    let allocation = platform::call3(FUN_802B9270, 0x80000, platform::read_u32(object), 4);
    let one = platform::read_u32(R2_5DFC_ONE);
    platform::write_u32(object + 0xB0, allocation);
    platform::write_u32(object + 0xCC, 0x80000);
    platform::write_u32(object + 0xDC, 0);
    platform::write_u32(object + 0xB4, 0);
    platform::write_u32(object + 0x1E4, 0);
    platform::write_u32(object + 0x1E8, 0);
    platform::write_u32(object + 0x1EC, 0);
    platform::write_u32(object + 0xB8, 0);
    platform::write_u32(object + 0xBC, 0);
    platform::write_u32(object + 0xC0, 0);
    platform::write_u32(object + 0xC4, 0);
    platform::write_u32(object + 0xC8, 0);
    platform::write_u32(object + 0xD0, one);
    // observed 0x801099F4: `mulli r5,r6,12` + `lhzx r0,r3,r5` - the region
    // index is scaled in 32 bits, so truncate before widening.
    let region = platform::read_i32(SDA_4778_REGION) as u32 as usize;
    let total = platform::read_u16(G_803504E0_REGION_TABLE) as u32;
    let current = platform::read_u16(G_803504E0_REGION_TABLE + region * 12) as u32;
    platform::write_u32(object + 0xD8, one);
    let fraction = (u32_as_double(current, R2_5DF8_TWO52) as f32)
        / (u32_as_double(total, R2_5DF8_TWO52) as f32);
    write_f32(object + 0xD4, fraction);
}

/// Copies one status word to `+0xBC` and posts the message-bank request.
///
/// # Original
/// - Ghidra: `FUN_80109a50` at `0x80109A50` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109a50_FUN_80109a50.c`
///
/// # Arguments
/// * `object` - helper object; the 4-byte bank index is stored at `+0xBC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x800B4610() & 0xFF` at `+0xBC`, calls
/// `0x802E16E8(0x80374950, 0x20, name, 4, 0x802F4AC8 + 5 * index)` and points
/// `+0x88` at the `0x80374950` record.
///
/// # Safety
/// The `0x80374950` record must be writable for `0x20` bytes.
///
/// # Confidence
/// medium - the call and the stores are literal; the `-0x7FD0B538` constant is
/// Ghidra's signed rendering of `0x802F4AC8`, and the five-byte stride is
/// inferred from the `* 4 + index` arithmetic.
pub unsafe fn fn_80109a50(object: usize) {
    let bank = call0_u32(FUN_800B4610) & 0xFF;
    platform::write_u32(object + 0xBC, bank);
    platform::call5(
        FUN_802E16E8,
        G_80374_950 as u32,
        0x20,
        STR_802F4B00_HOME_PATH as u32,
        4,
        bank * 4 + bank + TABLE_802F4AC8 as u32,
    );
    platform::write_u32(object + 0x88, G_80374_950 as u32);
}

/// Clears the `0x40`-byte scratch block at `+0xE0`.
///
/// # Original
/// - Ghidra: `FUN_80109a40` at `0x80109A40` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109a40_FUN_80109a40.c`
///
/// # Arguments
/// * `object` - helper object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x800046B4(object + 0xE0, 0, 0x40)`.
///
/// # Safety
/// `object + 0xE0` must be writable for `0x40` bytes.
///
/// # Confidence
/// high - the memset call is the whole body.
pub unsafe fn fn_80109a40(object: usize) {
    platform::call3(FUN_800046B4, (object + 0xE0) as u32, 0, 0x40);
}

/// Stores the `HomeButton2_SpeakerSe.arc` name pointer at `+0x8C`.
///
/// # Original
/// - Ghidra: `FUN_80109ad0` at `0x80109AD0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109ad0_FUN_80109ad0.c`
///
/// # Arguments
/// * `object` - helper object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One pointer store.
///
/// # Safety
/// `object + 0x8C` must be writable.
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn fn_80109ad0(object: usize) {
    platform::write_u32(object + 0x8C, STR_80322230_SPEAKER_SE as u32);
}

/// Stores the `HomeButton2_home.csv` name pointer at `+0x90`.
///
/// # Original
/// - Ghidra: `FUN_80109ae0` at `0x80109AE0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109ae0_FUN_80109ae0.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn fn_80109ae0(object: usize) {
    platform::write_u32(object + 0x90, STR_8032224C_HOME_CSV as u32);
}

/// Stores the `HomeButton2_config.txt` name pointer at `+0x94`.
///
/// # Original
/// - Ghidra: `FUN_80109af0` at `0x80109AF0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109af0_FUN_80109af0.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn fn_80109af0(object: usize) {
    platform::write_u32(object + 0x94, STR_80322264_CONFIG_TXT as u32);
}

/// Stores the `HomeButton2_HomeBtnIcon.brtex` pointer at `+0x98`.
///
/// # Original
/// - Ghidra: `FUN_80109b00` at `0x80109B00` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109b00_FUN_80109b00.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn fn_80109b00(object: usize) {
    platform::write_u32(object + 0x98, STR_8032227C_BTN_ICON as u32);
}

/// Stores the `HomeButton2_HomeButtonSe.arc` pointer at `+0x9C`.
///
/// # Original
/// - Ghidra: `FUN_80109b10` at `0x80109B10` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109b10_FUN_80109b10.c`
///
/// # Confidence
/// high - the string address is the only statement.
pub unsafe fn fn_80109b10(object: usize) {
    platform::write_u32(object + 0x9C, STR_8032229C_BUTTON_SE as u32);
}

/// Refreshes the four status entries from the `0x80377C88` table.
///
/// # Original
/// - Ghidra: `FUN_80109b20` at `0x80109B20` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109b20_FUN_80109b20.c`
/// - Removed: the modelled `0x802DCD68` base query and the `0x802DCDB4`
///   epilogue call. They are the outlined `_savegpr_24`/`_restgpr_24` pair; the
///   base is the live `r3` parameter.
///
/// # Arguments
/// * `param_1` - the entry base (incoming `r3`); [`fn_80109660`] passes the
///   actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of four entries: queries `0x801E0F40`, writes `+0xEC` (state, `2`
/// folded to `0`) and `+0xE0` (target pointer), and copies `+0x38`/`+0x3C` to
/// `+0xE4`/`+0xE8` when the entry's `+0x76` byte is positive.
///
/// # Safety
/// The `0x80377C88` entries and the `param_1` base must be live.
///
/// # Confidence
/// medium - all offsets and the `-1` test are literal; the record layout is
/// inferred from the field accesses.
pub unsafe fn fn_80109b20(param_1: u32) {
    let base = param_1 as usize;
    for index in 0..4usize {
        let entry = base + index * 0x10;
        let mut state = crate::platform::GuestLocal::new( [0u32; 2]);
        let handle = platform::call2(FUN_801E0F40, index as u32, state.as_mut_ptr() as u32);
        platform::write_u32(entry + 0xEC, if state[0] == 2 { 0 } else { state[0] });
        if handle == 0xFFFF_FFFF {
            platform::write_u32(entry + 0xE0, 0);
        } else {
            let slot = platform::read_u32(
                G_80377C88_SLOT_TABLE + index * 4,
            ) as usize;
            if platform::read_i32(slot + 0xB18) < 1 {
                platform::write_u32(entry + 0xE0, (base + 0x120) as u32);
            } else {
                platform::write_u32(entry + 0xE0, (slot + 0x18) as u32);
                if platform::read_u8(slot + 0x76) as i8 > 0 {
                    platform::write_u32(entry + 0xE4, platform::read_u32(slot + 0x38));
                    platform::write_u32(entry + 0xE8, platform::read_u32(slot + 0x3C));
                }
            }
        }
    }
}

/// Asks each of the four status entries whether it wants `0x8000`.
///
/// # Original
/// - Ghidra: `FUN_80109c00` at `0x80109C00` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109c00_FUN_80109c00.c`
/// - Removed: the modelled `0x802DCD74` prologue call and the `0x802DCDC0`
///   epilogue call. They are the outlined `_savegpr_27`/`_restgpr_27` pair; the
///   accepted flag is returned directly.
///
/// # Arguments
/// * none - the export declares the function `void`, but its `r3` is used as a
///   boolean by [`fn_80109660`], so the value is returned here.
///
/// # Returns
/// `1` when one entry accepted `0x8000`, `0` otherwise.
///
/// # Side effects
/// Runs the `+0x20` virtual slot of up to four `0x80377C88` entries.
///
/// # Safety
/// The table entries must hold valid vtables.
///
/// # Confidence
/// medium - the loop and the slot are literal; the return type is inferred
/// from the caller.
pub unsafe fn fn_80109c00() -> u32 {
    let mut requested = 0;
    for index in 0..4usize {
        let slot = platform::read_u32(G_80377C88_SLOT_TABLE + index * 4) as usize;
        if vcall1(slot, 0x20, 0x8000) != 0 {
            requested = 1;
            break;
        }
    }
    requested
}

/// Shuts the helper down: releases the status entries and restores the pause
/// snapshot.
///
/// # Original
/// - Ghidra: `FUN_80109c80` at `0x80109C80` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109c80_FUN_80109c80.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1E4` holds an optional completion callback.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80174F30`, [`fn_8010a030`], the `+0x1E4` callback, four
/// `0x801EE170(index)`, [`fn_8010a010`], `0x80109260`, the `0x8016F660` 
//// `0x8016F640` snapshot pair, `0x801BE2F0(1)` and the `+0x1D0` state `2`.
///
/// # Safety
/// `object` and its callback must be live.
///
/// # Confidence
/// medium - the callback test is printed as a bare `code **` call; the order
/// and every argument are literal.
pub unsafe fn fn_80109c80(object: usize) {
    platform::call0(FUN_80174F30);
    crate::platform::in_frame(0x8010_A030, || fn_8010a030());
    let callback = platform::read_u32(object + 0x1E4);
    if callback != 0 {
        platform::call0(callback as usize);
    }
    for index in 0..4u32 {
        platform::call1(FUN_801EE170, index);
    }
    fn_8010a010(object);
    platform::call0(FUN_80109260);
    platform::write_u32(object + 0x1F0, call0_u32(FUN_8016F660));
    platform::call1(FUN_8016F640, 0);
    platform::call1(FUN_801BE2F0, 1);
    platform::write_u32(object + 0x1D0, 2);
}

/// Polls the animation bank and raises the load-step completion callbacks.
///
/// # Original
/// - Ghidra: `FUN_80109d10` at `0x80109D10` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109d10_FUN_80109d10.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D4` is a pending-request kind, `+0x1E8`
///   and `+0x1EC` are optional callbacks, `+0x1F0` the saved pause state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Polls `0x80174F60(object + 0xE0)`; on `0` runs the `+0x1E8` callback, on
/// `1`/`2` runs `0x80107F10` plus `0x80108380`/`0x80108390` and the `+0x1EC`
/// callback. Branch `2` also clears `+0x209` of the `0x8042A340` child when
/// the mode halfword is `0`. A pending `+0x1D4` runs `0x801083A0`/`0x801083B0`
/// and resets to `0`. Completion releases four entries, runs `0x801092A0`,
/// restores `0x8016F640(+0x1F0)` and sets state `1`.
///
/// # Safety
/// `object`, the attached records and the callbacks must be live.
///
/// # Confidence
/// medium - every branch and store is literal; the `+0x1D4` branch kinds and
/// the `+0x209` flag are not named by the export.
pub unsafe fn fn_80109d10(object: usize) {
    platform::call0(FUN_80175140);
    let progress = platform::call1(FUN_80174F60, (object + 0xE0) as u32) as i32;
    if progress < 0 {
        return;
    }
    let mut completed = false;
    if platform::read_i32(object + 0x1D4) == 0 {
        if progress == 0 {
            completed = true;
            let callback = platform::read_u32(object + 0x1E8);
            if callback != 0 {
                platform::call0(callback as usize);
            }
        } else if progress == 1 {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_80108380, hbm);
            completed = true;
            let callback = platform::read_u32(object + 0x1EC);
            if callback != 0 {
                platform::call0(callback as usize);
            }
        } else if progress == 2 {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_80108390, hbm);
            completed = true;
            let callback = platform::read_u32(object + 0x1EC);
            if callback != 0 {
                platform::call0(callback as usize);
            }
            if platform::read_u16(SDA_6F4E_MODE) == 0 {
                let owner = platform::read_u32(SDA_5340_OBJECT) as usize;
                let child = platform::read_u32(owner + 0xFC) as usize;
                if child != 0 && platform::read_u8(child + 0x209) != 0 {
                    platform::write_u8(child + 0x209, 0);
                }
            }
        }
    } else {
        if platform::read_i32(object + 0x1D4) == 1 {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_801083A0, hbm);
        } else {
            // observed: the instance 0x80107F10 returns is still in r3 for the setter.
            let hbm = crate::platform::guest_fn!(FUN_80107F10, fn() -> u32)();
            platform::call1(FUN_801083B0, hbm);
        }
        platform::write_u32(object + 0x1D4, 0);
        completed = true;
    }
    if completed {
        for index in 0..4u32 {
            platform::call1(FUN_801EE150, index);
        }
        platform::call0(FUN_801092A0);
        platform::call1(FUN_8016F640, platform::read_u32(object + 0x1F0));
        platform::write_u32(object + 0x1D0, 1);
    }
}

/// Starts the fade timer when it is idle.
///
/// # Original
/// - Ghidra: `FUN_80109e70` at `0x80109E70` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109e70_FUN_80109e70.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1DC` is the start tick, `+0x1E0` the
///   current fade value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x1DC` is `0`, stores `0x801B5FA0()` there and copies the `0.0f`
/// constant at `r2 - 0x5E00` into `+0x1E0`.
///
/// # Safety
/// `object` must be writable.
///
/// # Confidence
/// high - the guard, the timer read and the constant store are literal.
pub unsafe fn fn_80109e70(object: usize) {
    if platform::read_u32(object + 0x1DC) == 0 {
        platform::write_u32(object + 0x1DC, call0_u32(FUN_801B5FA0));
        platform::write_u32(object + 0x1E0, platform::read_u32(R2_5E00_ZERO));
    }
}

/// Advances the fade value from the elapsed tick count.
///
/// # Original
/// - Ghidra: `FUN_80109ec0` at `0x80109EC0` (328 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109ec0_FUN_80109ec0.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1DC` start tick, `+0x1E0` current value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts `(now - start) / (bus_clock / 4000)` to a float, then walks the
/// piecewise curve `250 -> 1250 -> 1500` (see the four `r2` constants):
/// below `250` the value is `0.004 * t`; `1250..1500` clamps to `1.0f`; the
/// middle band interpolates and clamps to `0..=1`. When the curve ends (or the
/// timer is already past the first step) the timer is reset through
/// [`fn_8010a010`].
///
/// # Safety
/// `object` must be live; `0x800000F8` must hold a non-zero bus clock.
///
/// # Confidence
/// medium - the branch ladder and the clamps are literal; the constant roles
/// are read from `main.elf`, and the curve is described rather than named.
pub unsafe fn fn_80109ec0(object: usize) {
    if platform::read_u32(object + 0x1DC) == 0 {
        return;
    }
    let now = call0_u32(FUN_801B5FA0);
    let elapsed = now.wrapping_sub(platform::read_u32(object + 0x1DC));
    let ticks = elapsed / (platform::read_u32(BUS_CLOCK_HZ) / 4000);
    let zero = read_f32(R2_5E00_ZERO);
    let one = read_f32(R2_5DFC_ONE);
    let step_time = u32_as_double(ticks, R2_5DF8_TWO52) as f32;
    let mut finished = false;
    if zero <= step_time {
        if read_f32(R2_5DCC_250) <= step_time {
            if read_f32(R2_5DC4_1250) <= step_time {
                if read_f32(R2_5DC0_1500) <= step_time {
                    finished = true;
                } else {
                    let value = one - read_f32(R2_5DC8_0_004) * (step_time - read_f32(R2_5DC4_1250));
                    write_f32(object + 0x1E0, value);
                    let mut clamped = zero;
                    if zero <= value {
                        clamped = value;
                        if one < value {
                            clamped = one;
                        }
                    }
                    write_f32(object + 0x1E0, clamped);
                }
            } else {
                write_f32(object + 0x1E0, one);
            }
        } else {
            let value = read_f32(R2_5DC8_0_004) * step_time;
            write_f32(object + 0x1E0, value);
            let mut clamped = zero;
            if zero <= value {
                clamped = value;
                if one < value {
                    clamped = one;
                }
            }
            write_f32(object + 0x1E0, clamped);
        }
    } else {
        finished = true;
    }
    if finished {
        fn_8010a010(object);
    }
}

/// Stops the fade timer and restores the `0.0f` start value.
///
/// # Original
/// - Ghidra: `FUN_8010a010` at `0x8010A010` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a010_FUN_8010a010.c`
///
/// # Arguments
/// * `object` - helper object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x1DC` and stores the `0.0f` word at `+0x1E0`.
///
/// # Safety
/// `object` must be writable.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn fn_8010a010(object: usize) {
    platform::write_u32(object + 0x1DC, 0);
    platform::write_u32(object + 0x1E0, platform::read_u32(R2_5E00_ZERO));
}

/// Releases the four status entries.
///
/// # Original
/// - Ghidra: `FUN_8010a030` at `0x8010A030` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a030_FUN_8010a030.c`
///
/// # Arguments
/// * none.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `0x802BC9C0` calls, one per `0x80377C88` entry.
///
/// # Safety
/// The table entries must be valid pointers or `0`.
///
/// # Confidence
/// high - the loop and the call are literal.
pub unsafe fn fn_8010a030() {
    for index in 0..4usize {
        platform::call1(
            FUN_802BC9C0,
            platform::read_u32(G_80377C88_SLOT_TABLE + index * 4),
        );
    }
}

/// Rebuilds the `+0x1D8` flag word from the system state, the load step, the
/// mode halfword and the manager slot.
///
/// # Original
/// - Ghidra: `FUN_8010a0f0` at `0x8010A0F0` (460 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a0f0_FUN_8010a0f0.c`
///
/// # Arguments
/// * `object` - helper object; `+0x1D8` is the flag word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets or clears `+0x1D8` bit `0x1` (system `+0x74 == 0` and `+0x78` in
/// `{1, 5}`), bit `0x2` (`0x80107850` result), bit `0x4` (`0x80107F10`
/// object's `+0xC`/`+0x8` in `{1, 5}`), bit `0x10` (the `0x8042A440` `+0x10`
/// slot returning something other than `1`) and bit `0x80` (mode halfword `6`,
/// or mode `7` with `0x80315B98` set).
///
/// # Safety
/// The `r13` pointers and the manager vtable must be live.
///
/// # Confidence
/// medium - the masks and the `countLeadingZeros` tests are literal; the two
/// system words and the manager slot are unnamed in the export.
pub unsafe fn fn_8010a0f0(object: usize) {
    let system = platform::read_u32(SDA_56C8_SYSTEM) as usize;
    let mut active = false;
    if platform::read_i32(system + 0x74) == 0 {
        let kind = platform::read_i32(system + 0x78);
        if kind == 1 || kind == 5 {
            active = true;
        }
    }
    update_state_bit(object, 0x1D8, 1, active);
    let step = platform::call1(FUN_80107850, platform::read_u32(SDA_53E8_LOAD_STATE));
    update_state_bit(object, 0x1D8, 2, step != 0);
    let display = call0_u32(FUN_80107F10) as usize;
    let first = platform::read_i32(display + 0xC);
    let second = platform::read_i32(display + 0x8);
    let visible = first == 1 || second == 1 || first == 5 || second == 5;
    update_state_bit(object, 0x1D8, 4, visible);
    let manager = platform::read_u32(SDA_5240_MANAGER) as usize;
    let slot_value = vcall0(manager, 0x10);
    update_state_bit(object, 0x1D8, 0x10, slot_value != 1);
    let mode = platform::read_u16(SDA_6F4E_MODE);
    let mode7 = mode == 7 && platform::read_u32(G_80315B98_MODE7) != 0;
    update_state_bit(object, 0x1D8, 0x80, mode == 6 || mode7);
}

/// Fills and submits a scratch render record.
///
/// # Original
/// - Ghidra: `FUN_80109780` at `0x80109780` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80109780_FUN_80109780.c`
///
/// # Arguments
/// None; all state comes from the two SDA words at `r2-0x5DF0`/`r2-0x5DEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802D0CC0` and `0x802D0F40` on a `0x38`-byte stack record and
/// rewrites four of its fields.
///
/// # Safety
/// The scratch record and the two SDA words must be readable; `0x802D0CC0` and
/// `0x802D0F40` must accept one pointer.
///
/// # Confidence
/// medium - the record offsets are literal; the record's field roles are not
/// named by the export.
pub unsafe fn fn_80109780() {
    let mut record = crate::platform::GuestLocal::new( [0u8; 0x38]);
    platform::call1(W103_FUN_802D0CC0, record.as_mut_ptr() as u32);
    if platform::read_u32(record.as_ptr() as usize + 4) != 0 {
        platform::write_u32(record.as_ptr() as usize + 4, 0);
        let flags = platform::read_u16(record.as_ptr() as usize + 0x34);
        platform::write_u16(record.as_ptr() as usize + 0x34, flags | 1);
    }
    platform::write_u32(
        record.as_ptr() as usize + 0x18,
        platform::read_u32(W103_R2_5DF0),
    );
    platform::write_u32(
        record.as_ptr() as usize + 0x1C,
        platform::read_u32(W103_R2_5DEC),
    );
    platform::write_u32(record.as_ptr() as usize, 0);
    platform::call1(W103_FUN_802D0F40, record.as_mut_ptr() as u32);
}

/// Builds the actor's screen-space label quad and submits it.
///
/// In plain English: when the actor's fade value is above the one-pixel inset,
/// the helper builds a white, alpha-scaled rectangle, converts it to a
/// 12-float screen rectangle with `0x802D1850` and submits it through
/// `0x802C2F70`.
///
/// # Original
/// - Ghidra: `FUN_801097f0` at `0x801097F0` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801097f0_FUN_801097f0.c`
///
/// # Arguments
/// - `this`: actor with the fade value at `+0x1E0` and the descriptor word at
///   `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Constructs a `0x38`-byte layout record, rewrites its `+0x00`, `+0x04`,
/// `+0x18`, `+0x1C` and `+0x34` fields, fills a 12-float rectangle and calls
/// four GX/draw entry points.
///
/// # Safety
/// `this` must be live for `0x1E4` bytes, and the GX state must be ready.
///
/// # Confidence
/// medium - every offset, call and arithmetic step is literal; the field roles
/// (`+0x1E0` fade, `+0x7C` descriptor) are inferred from the neighbouring draw
/// code. The export's partial store into the colour word keeps an incoming low
/// byte that the next store overwrites anyway, so the result is the single
/// `0xFFFFFF00 | alpha` value used here.
pub unsafe fn fn_801097f0(this: usize) {
    let inset = read_f32(W103_R2_5E00);
    let fade = read_f32(this + 0x1E0);
    if inset < fade {
        let alpha = w100_call_f64(
            W100_FUN_802DCC4C,
            (read_f32(W111_R2_5DE8) * fade) as f64,
        ) as u8;
        // observed: the export builds 0xFFFFFF00 | byte and then replaces the
        // low byte, i.e. white with the truncated alpha.
        let colour = 0xFFFF_FF00 | alpha as u32;

        let mut descriptor = crate::platform::GuestLocal::new( [0u32; 3]);
        descriptor[2] = colour;

        let mut record = crate::platform::GuestLocal::new( [0u8; 0x38]);
        let rec = record.as_mut_ptr() as usize;
        platform::call1(W103_FUN_802D0CC0, rec as u32);
        if platform::read_u32(rec + 4) != 0 {
            platform::write_u32(rec + 4, 0);
            let flags = platform::read_u16(rec + 0x34);
            platform::write_u16(rec + 0x34, flags | 1);
        }
        platform::write_u32(rec + 0x18, platform::read_u32(W103_R2_5DF0));
        platform::write_u32(rec + 0x1C, platform::read_u32(W103_R2_5DEC));
        platform::write_u32(rec, 0);
        platform::call1(W103_FUN_802D0F40, rec as u32);

        let (inset_x, inset_y) = if platform::read_i32(SDA_4778_REGION) == 1 {
            (read_f32(W111_R2_5DE4), read_f32(W111_R2_5DE0))
        } else {
            (read_f32(W111_R2_5DDC), read_f32(W111_R2_5DD8))
        };
        let rect_x = read_f32(W111_R2_5DD4) * inset_x - read_f32(W111_R2_5DD0);
        let rect_y = read_f32(W111_R2_5DD0) + read_f32(W111_R2_5DD4) * -inset_y;

        platform::call3(W111_FUN_802C17E0, 0, 1, 0);

        descriptor[1] = platform::read_u32(this + 0x7C);
        platform::call2(
            W111_FUN_802C2300,
            descriptor.as_mut_ptr().add(1) as u32,
            0,
        );

        let base = read_f32(W111_R2_5DD0);
        let mut rect = crate::platform::GuestLocal::new( [0u8; 0x30]);
        w103_call_f64x4_u32_u32(
            W111_FUN_802D1850,
            f64::from(rect_x - base),
            f64::from(base + rect_y),
            (((f64::from(base + rect_x) - f64::from(rect_x - base)) as f32) as f64).abs(),
            (((f64::from(rect_y - base) - f64::from(base + rect_y)) as f32) as f64).abs(),
            rec as u32,
            rect.as_mut_ptr() as u32,
        );
        descriptor[0] = descriptor[2];
        platform::call3(
            W111_FUN_802C2F70,
            0x10,
            rect.as_mut_ptr() as u32,
            descriptor.as_mut_ptr() as u32,
        );
    }
}
