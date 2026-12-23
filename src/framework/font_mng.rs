//! `dFontMng_c`: 6 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatW50FontIndex, DatW50FontNames, DatW50FontSlots};
use crate::game::layouts::{FontDataSlot};
use crate::game::layouts::DFontMng;
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B11D0
// ---------------------------------------------------------------------------

/// Constructs the font-record owner and clears its four handle words.
///
/// Two four-slot containers are initialised in place: the `0x1C`-byte records at
/// `+0` (vtable-like pair `0x8022C300`/`0x8022C340`) and the `0x14`-byte records
/// at `+0x70` (pair `0x8008F140`/`0x8008F170`). The four handles at
/// `+0xC0..+0xCC` start at zero.
///
/// # Original
/// - Ghidra: `FUN_800b11d0` at `0x800B11D0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b11d0_FUN_800b11d0.c`
/// - observed: the two `FUN_802dc9a0` calls with `0x1c,4` and `0x14,4`, then
///   the four zero stores at `+0xc0`, `+0xc4`, `+200`, `+0xcc`.
///
/// # Arguments
/// - `this`: object to construct.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Initialises both containers and zeroes the four handles.
///
/// # Safety
/// `this` must cover `0xD0` writable bytes.
///
/// # Confidence
/// high - both calls, their four arguments and the four stores are literal.
pub unsafe fn d_font_mng_construct(this: usize) -> usize {
    platform::call5(
        0x802D_C9A0,
        this as u32,
        0x8022_C300,
        0x8022_C340,
        0x1C,
        4,
    );
    platform::call5(
        0x802D_C9A0,
        DFontMng::at(this).loaders_addr(),
        0x8008_F140,
        0x8008_F170,
        0x14,
        4,
    );
    let font_data = DFontMng::at(this).font_data_addr() as usize;
    let font_data_view = FontDataSlot::at(font_data);
    font_data_view.set_unk_0(0);
    font_data_view.set_unk_4(0);
    font_data_view.set_unk_8(0);
    font_data_view.set_unk_c(0);
    this
}

// ---------------------------------------------------------------------------
// 0x800B1250
// ---------------------------------------------------------------------------

/// Destroys the font-record owner and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_800b1250` at `0x800B1250` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1250_FUN_800b1250.c`
/// - observed: `FUN_802dca98(param_1 + 0x70, FUN_8008f170, 0x14, 4)`, then
///   `FUN_802dca98(param_1, FUN_8022c340, 0x1c, 4)`, then the `0 < param_2`
///   guard around `FUN_802b9280(param_1)`.
///
/// # Arguments
/// - `this`: object to destroy.
/// - `release`: positive to free the storage.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases both containers and may free `this`.
///
/// # Safety
/// `this` must be null or a live object built by [`d_font_mng_construct`].
///
/// # Confidence
/// high - both container calls and the release guard are literal.
pub unsafe fn d_font_mng_destroy(this: usize, release: i32) -> usize {
    if this != 0 {
        platform::call4(0x802D_CA98, DFontMng::at(this).loaders_addr(), 0x8008_F170, 0x14, 4);
        platform::call4(0x802D_CA98, this as u32, 0x8022_C340, 0x1C, 4);
        if release > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B12D0
// ---------------------------------------------------------------------------

/// Returns the font slot word for the first free font index.
///
/// # Original
/// - Ghidra: `FUN_800b12d0` at `0x800B12D0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b12d0_FUN_800b12d0.c`
/// - observed: `uVar1 = FUN_800b1410();` then
///   `return (&DAT_80358908)[uVar1 & 0xff];`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The word at `0x80358908 + (index & 0xFF) * 4`.
///
/// # Side effects
/// Runs the font-slot scan.
///
/// # Safety
/// The index table must be readable.
///
/// # Confidence
/// medium - the table index is literal; the export drops the argument passed to
/// `0x800B1410`, which is supplied as `0` here.
pub unsafe fn d_font_mng_get_res_font_data(name: usize) -> u32 {
    // observed: `r3` (the name) passes straight through to 0x800B1410.
    let index = crate::platform::in_frame(0x800B_1410, || d_font_mng_get_res_font_index(name)) & 0xFF;
    DatW50FontIndex::at(W50_FONT_INDEX).unk_0_by_4(index as usize)
}

// ---------------------------------------------------------------------------
// 0x800B1310
// ---------------------------------------------------------------------------

/// Returns the address of one `0x1C`-byte font record.
///
/// # Original
/// - Ghidra: `FUN_800b1310` at `0x800B1310` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1310_FUN_800b1310.c`
/// - observed: `return &DAT_80358848 + param_1 * 0x1c;`.
///
/// # Arguments
/// - `index`: record index.
///
/// # Returns
/// `0x80358848 + index * 0x1C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The caller must not dereference the result past the four-record table.
///
/// # Confidence
/// high - the stride and base are literal.
pub unsafe fn d_font_mng_get_font(index: i32) -> usize {
    W50_FONT_RECORDS + index as usize * 0x1C
}

// ---------------------------------------------------------------------------
// 0x800B1330
// ---------------------------------------------------------------------------

/// Loads the four font resources into their records.
///
/// For each of the four slots, a zero handle at `+0xC0 + slot * 4` triggers a
/// load of `W50_FONT_NAMES[slot]` through `0x800B4650` and `0x8008F1B0`, then
/// publishes it with `0x8022C3A0` on the `0x1C`-byte record. The incoming `r3`
/// is the status value carried to the register epilogue.
///
/// # Original
/// - Ghidra: `FUN_800b1330` at `0x800B1330` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1330_FUN_800b1330.c`
/// - Removed: the modelled `0x802DCD70`/`0x802DCDBC` calls. They are the
///   `_savegpr_26`/`_restgpr_26` compiler helpers (register spill/restore
///   only) at `0x800B1340`/`0x800B13FC`; their `uVar1` is the incoming `r3`.
/// - observed: the four font pointers `PTR_s_Font_*_802f0990..99c` and the
///   `iVar3 < 4` loop with `puVar6 += 0x1c`, `puVar4 += 0x14`, `puVar7 += 4`.
///
/// # Arguments
/// - `param_1`: incoming status word (`r3`), overwritten with `1` on success.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads up to four fonts, writes the handle words at `+0xC0..+0xCC` and the
/// `0x1C`-byte records.
///
/// # Safety
/// The three tables and the `0x88`-byte scratch block must be readable/writable
/// as the callees expect.
///
/// # Confidence
/// high - the loop, strides and table addresses are literal.
pub unsafe fn d_font_mng_create(param_1: u32) -> u32 {
    let ok = param_1;
    let mut scratch = crate::platform::GuestLocal::new( [0u8;
 0x88]);
    let mut slot = 0usize;
    while slot < 4 {
        let record = W50_FONT_RECORDS + slot * 0x1C;
        let handle_slot = W50_FONT_RECORDS + DFontMng::OFFSET_FONT_DATA + slot * 4;
        if read_u32(handle_slot) == 0 {
            let font = DatW50FontNames::at(W50_FONT_NAMES).unk_0_by_4(slot);
            if font != 0 {
                platform::call2(0x800B_4650, font, scratch.as_mut_ptr() as u32);
                let handle = platform::call4(
                    0x8008_F1B0,
                    (W50_FONT_LOADERS + slot * 0x14) as u32,
                    scratch.as_mut_ptr() as u32,
                    0,
                    ok,
                );
                if handle == 0 {
                    // observed: `li r3,0` on this exit; callers read `r3`.
                    return 0;
                }
                write_u32(handle_slot, handle);
                platform::call2(0x8022_C3A0, record as u32, handle);
            }
        }
        slot += 1;
    }
    // observed: `li r3,1` before the shared epilogue.
    1
}

// ---------------------------------------------------------------------------
// 0x800B1410
// ---------------------------------------------------------------------------

/// Returns the first font slot that is not loaded yet.
///
/// The scan tests `W50_FONT_SLOTS[i]`; an empty slot counts as "not loaded", as
/// does a name that `0x802E1AB4` still matches. Indices `0..3` are tried, then
/// `0` is returned as the "none" answer.
///
/// # Original
/// - Ghidra: `FUN_800b1410` at `0x800B1410` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1410_FUN_800b1410.c`
/// - observed: the `while ((table[i] == 0 || FUN_802e1ab4(param_1) != 0))`
///   loop, the `3 < uVar2` bound and the final `return uVar2;`.
///
/// # Arguments
/// - `name`: name matched against the slot entry.
///
/// # Returns
/// Slot index `0..3`, or `0` when the loop reaches the bound.
///
/// # Side effects
/// None.
///
/// # Safety
/// The slot table must hold four readable pointers.
///
/// # Confidence
/// medium - the table, the bound and the loop shape are literal; the export
/// drops the second argument of `0x802E1AB4`, restored here as the slot entry.
pub unsafe fn d_font_mng_get_res_font_index(name: usize) -> u32 {
    let mut index = 0u32;
    loop {
        let entry = DatW50FontSlots::at(W50_FONT_SLOTS).unk_0_by_4((index & 0xFF) as usize);
        if entry != 0 && platform::call2(0x802E_1AB4, name as u32, entry) == 0 {
            return index;
        }
        index += 1;
        if index > 3 {
            return 0;
        }
    }
}
