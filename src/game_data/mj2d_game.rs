//! `dMj2dGame_c`: 36 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CE190
// ---------------------------------------------------------------------------

/// Counts how many of the `0x2A × 3` stage-flag bits are set for the current
/// area.
///
/// The function takes the flag object (`r3`) and the current area index (`r4`),
/// index, walks every stage (`0..0x2A`) and slot (`0..3`) through
/// [`fn_800ce210`], and hands the count to the matching `0x802DCDC0` release
/// helper. Every caller of the release helper in this file passes the value it
/// wants carried back, so the count is also returned here.
///
/// # Original
/// - Ghidra: `FUN_800ce190` at `0x800CE190` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce190_FUN_800ce190.c`
/// - observed: `uVar5 = FUN_802dcd74();`, the `0..0x2a` / `0..3` double loop
///   over `FUN_800ce210((int)(uVar5 >> 0x20), (int)uVar5, stage, slot)`, then
///   `FUN_802dcdc0(iVar4);`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the modelled
///   `_restgpr_27` epilogue call (`0x802DCDC0`).
///   `base` is the incoming `r3` and `area` the incoming `r4`.
///
/// # Arguments
/// - `base`: the stage-flag object (`r3`).
/// - `area`: the current area index (`r4`).
///
/// # Returns
/// Number of set flag bits (`0..0x7E`).
///
/// # Side effects
/// Calls the flag reader; no direct writes.
///
/// # Safety
/// `base` must be a valid stage-flag object.
///
/// # Confidence
/// medium - the loop bounds, mask and call order are literal; `base`/`area`
/// are the incoming `r3`/`r4` that the export passes
/// on to `0x800CE210`.
pub unsafe fn fn_800ce190(base: usize, area: u32) -> u32 {
    let mut count = 0u32;
    let mut stage = 0u32;
    while stage < 0x2a {
        let mut slot = 0u32;
        while slot < 3 {
            if fn_800ce210(base, area, stage, slot) != 0 {
                count += 1;
            }
            slot += 1;
        }
        stage += 1;
    }
    count
}

// ---------------------------------------------------------------------------
// 0x800CE210
// ---------------------------------------------------------------------------

/// Tests one stage-flag bit.
///
/// The flag word lives at `base + area * 0xA8 + stage * 4 + 0x6C`; the result
/// keeps only the low byte, exactly as the export's `& 0xff` does.
///
/// # Original
/// - Ghidra: `FUN_800ce210` at `0x800CE210` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce210_FUN_800ce210.c`
/// - observed: `return 1 << param_4 & *(uint *)(param_1 + param_2 * 0xa8 +
///   param_3 * 4 + 0x6c) & 0xff;`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `area`: area record index (stride `0xA8`).
/// - `stage`: stage index inside the area (`0..0x2A`).
/// - `slot`: flag bit (`0..3`).
///
/// # Returns
/// Non-zero when the bit is set.
///
/// # Confidence
/// high - the address arithmetic and mask are literal.
pub unsafe fn fn_800ce210(base: usize, area: u32, stage: u32, slot: u32) -> u32 {
    let word = read_u32(
        base + area as usize * 0xa8 + stage as usize * 4 + 0x6c,
    );
    // `slw` takes a six-bit count: 32..63 shift the bit out (gives 0).
    (((1u64 << (slot & 63)) as u32) & word) & 0xff
}

// ---------------------------------------------------------------------------
// 0x800CE330
// ---------------------------------------------------------------------------

/// Writes one clamped per-slot byte at `+0x09`.
///
/// # Original
/// - Ghidra: `FUN_800ce330` at `0x800CE330` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce330_FUN_800ce330.c`
/// - observed: `if ('c' < param_3) { param_3 = 'c'; }` then
///   `*(char *)(param_1 + param_2 + 9) = param_3;`.
///
/// # Arguments
/// - `base`: flag object.
/// - `slot`: byte slot added directly to the offset.
/// - `value`: byte to store, clamped to `0x63` (`'c'`).
///
/// # Side effects
/// One byte store.
///
/// # Confidence
/// high - the clamp and the store are literal.
pub unsafe fn fn_800ce330(base: usize, slot: u32, value: u8) {
    // `extsb r0,r5; cmpi r0,99; ble`: a signed byte compare.
    let stored = if value as i8 > 0x63 { 0x63 } else { value };
    write_u8(base + slot as usize + 9, stored);
}

// ---------------------------------------------------------------------------
// 0x800CE350
// ---------------------------------------------------------------------------

/// Reads one byte at `+0x32` and masks it with the caller's byte.
///
/// # Original
/// - Ghidra: `FUN_800ce350` at `0x800CE350` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce350_FUN_800ce350.c`
/// - observed: `return param_3 & *(byte *)(param_1 + param_2 + 0x32);`.
///
/// # Arguments
/// - `base`: flag object.
/// - `slot`: byte slot added directly to the offset.
/// - `mask`: bit mask applied to the loaded byte.
///
/// # Returns
/// The masked byte.
///
/// # Confidence
/// high - the load and mask are literal.
pub unsafe fn fn_800ce350(base: usize, slot: u32, mask: u8) -> u8 {
    mask & read_u8(base + slot as usize + 0x32)
}

// ---------------------------------------------------------------------------
// 0x800CE3A0
// ---------------------------------------------------------------------------

/// Returns the raw flag word for one stage.
///
/// # Original
/// - Ghidra: `FUN_800ce3a0` at `0x800CE3A0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce3a0_FUN_800ce3a0.c`
/// - observed: `return *(undefined4 *)(param_1 + param_2 * 0xa8 +
///   param_3 * 4 + 0x6c);`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `area`: area record index (stride `0xA8`).
/// - `stage`: stage index inside the area.
///
/// # Returns
/// The whole 32-bit flag word.
///
/// # Confidence
/// high - the address arithmetic is literal.
pub unsafe fn fn_800ce3a0(base: usize, area: u32, stage: u32) -> u32 {
    read_u32(base + area as usize * 0xa8 + stage as usize * 4 + 0x6c)
}

// ---------------------------------------------------------------------------
// 0x800CE3C0
// ---------------------------------------------------------------------------

/// Tests whether any bit of `mask` is set in one stage flag word.
///
/// The export builds the answer with `(-v | v) >> 31`; this is the equivalent
/// "masked value is non-zero" test.
///
/// # Original
/// - Ghidra: `FUN_800ce3c0` at `0x800CE3C0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce3c0_FUN_800ce3c0.c`
/// - observed: `param_4 = param_4 & *(uint *)(...)` then
///   `return (-param_4 | param_4) >> 0x1f;`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `area`: area record index (stride `0xA8`).
/// - `stage`: stage index inside the area.
/// - `mask`: bits to test.
///
/// # Returns
/// `1` when any masked bit is set, otherwise `0`.
///
/// # Confidence
/// high - the mask, address and sign trick are literal.
pub unsafe fn fn_800ce3c0(base: usize, area: u32, stage: u32, mask: u32) -> u32 {
    let masked = mask & read_u32(base + area as usize * 0xa8 + stage as usize * 4 + 0x6c);
    (masked != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x800CE3F0
// ---------------------------------------------------------------------------

/// Sets bits in one stage flag word.
///
/// # Original
/// - Ghidra: `FUN_800ce3f0` at `0x800CE3F0` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce3f0_FUN_800ce3f0.c`
/// - observed: `*(uint *)(iVar1 + 0x6c) = *(uint *)(iVar1 + 0x6c) | param_4;`
///   with `iVar1 = param_1 + param_2 * 0xa8 + param_3 * 4`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `area`: area record index (stride `0xA8`).
/// - `stage`: stage index inside the area.
/// - `mask`: bits to set.
///
/// # Side effects
/// Read-modify-write of one word.
///
/// # Confidence
/// high - the read-modify-write is literal.
pub unsafe fn fn_800ce3f0(base: usize, area: u32, stage: u32, mask: u32) {
    let word = base + area as usize * 0xa8 + stage as usize * 4 + 0x6c;
    write_u32(word, read_u32(word) | mask);
}

// ---------------------------------------------------------------------------
// 0x800CE410
// ---------------------------------------------------------------------------

/// Clears bits in one stage flag word.
///
/// # Original
/// - Ghidra: `FUN_800ce410` at `0x800CE410` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce410_FUN_800ce410.c`
/// - observed: `*(uint *)(iVar1 + 0x6c) = *(uint *)(iVar1 + 0x6c) & ~param_4;`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `area`: area record index (stride `0xA8`).
/// - `stage`: stage index inside the area.
/// - `mask`: bits to clear.
///
/// # Side effects
/// Read-modify-write of one word.
///
/// # Confidence
/// high - the read-modify-write is literal.
pub unsafe fn fn_800ce410(base: usize, area: u32, stage: u32, mask: u32) {
    let word = base + area as usize * 0xa8 + stage as usize * 4 + 0x6c;
    write_u32(word, read_u32(word) & !mask);
}

// ---------------------------------------------------------------------------
// 0x800CE430
// ---------------------------------------------------------------------------

/// Writes one byte of the first per-stage byte table (`+0x3C`).
///
/// The index is `slot * 4 + entry`, the same shape as the four byte tables at
/// `+0x3C`, `+0x74C`, `+0x774` and `+0x79C`.
///
/// # Original
/// - Ghidra: `FUN_800ce430` at `0x800CE430` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce430_FUN_800ce430.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 * 4 + param_3 + 0x3c) =
///   param_4;`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
/// - `value`: byte to store.
///
/// # Side effects
/// One byte store.
///
/// # Confidence
/// high - the address arithmetic is literal; the table role is inferred from
/// the matching getter and the `0x800CDED0` caller.
pub unsafe fn fn_800ce430(base: usize, slot: u32, entry: u32, value: u8) {
    write_u8(base + slot as usize * 4 + entry as usize + 0x3c, value);
}

// ---------------------------------------------------------------------------
// 0x800CE450
// ---------------------------------------------------------------------------

/// Reads one byte of the first per-stage byte table (`+0x3C`).
///
/// # Original
/// - Ghidra: `FUN_800ce450` at `0x800CE450` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce450_FUN_800ce450.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 * 4 + param_3 +
///   0x3c);`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
///
/// # Returns
/// The stored byte.
///
/// # Confidence
/// high - the load is literal.
pub unsafe fn fn_800ce450(base: usize, slot: u32, entry: u32) -> u8 {
    read_u8(base + slot as usize * 4 + entry as usize + 0x3c)
}

// ---------------------------------------------------------------------------
// 0x800CE470
// ---------------------------------------------------------------------------

/// Writes one byte of the second per-stage byte table (`+0x74C`).
///
/// # Original
/// - Ghidra: `FUN_800ce470` at `0x800CE470` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce470_FUN_800ce470.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 * 4 + param_3 + 0x74c) =
///   param_4;`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
/// - `value`: byte to store.
///
/// # Side effects
/// One byte store.
///
/// # Confidence
/// high - the store is literal.
pub unsafe fn fn_800ce470(base: usize, slot: u32, entry: u32, value: u8) {
    write_u8(base + slot as usize * 4 + entry as usize + 0x74c, value);
}

// ---------------------------------------------------------------------------
// 0x800CE490
// ---------------------------------------------------------------------------

/// Reads one byte of the second per-stage byte table (`+0x74C`).
///
/// # Original
/// - Ghidra: `FUN_800ce490` at `0x800CE490` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce490_FUN_800ce490.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 * 4 + param_3 +
///   0x74c);`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
///
/// # Returns
/// The stored byte.
///
/// # Confidence
/// high - the load is literal.
pub unsafe fn fn_800ce490(base: usize, slot: u32, entry: u32) -> u8 {
    read_u8(base + slot as usize * 4 + entry as usize + 0x74c)
}

// ---------------------------------------------------------------------------
// 0x800CE4B0
// ---------------------------------------------------------------------------

/// Writes one byte of the third per-stage byte table (`+0x774`).
///
/// # Original
/// - Ghidra: `FUN_800ce4b0` at `0x800CE4B0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce4b0_FUN_800ce4b0.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 * 4 + param_3 + 0x774) =
///   param_4;`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
/// - `value`: byte to store.
///
/// # Side effects
/// One byte store.
///
/// # Confidence
/// high - the store is literal.
pub unsafe fn fn_800ce4b0(base: usize, slot: u32, entry: u32, value: u8) {
    write_u8(base + slot as usize * 4 + entry as usize + 0x774, value);
}

// ---------------------------------------------------------------------------
// 0x800CE4D0
// ---------------------------------------------------------------------------

/// Reads one byte of the third per-stage byte table (`+0x774`).
///
/// # Original
/// - Ghidra: `FUN_800ce4d0` at `0x800CE4D0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce4d0_FUN_800ce4d0.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 * 4 + param_3 +
///   0x774);`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
///
/// # Returns
/// The stored byte.
///
/// # Confidence
/// high - the load is literal.
pub unsafe fn fn_800ce4d0(base: usize, slot: u32, entry: u32) -> u8 {
    read_u8(base + slot as usize * 4 + entry as usize + 0x774)
}

// ---------------------------------------------------------------------------
// 0x800CE4F0
// ---------------------------------------------------------------------------

/// Writes one byte of the fourth per-stage byte table (`+0x79C`).
///
/// # Original
/// - Ghidra: `FUN_800ce4f0` at `0x800CE4F0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce4f0_FUN_800ce4f0.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 * 4 + param_3 + 0x79c) =
///   param_4;`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
/// - `value`: byte to store.
///
/// # Side effects
/// One byte store.
///
/// # Confidence
/// high - the store is literal.
pub unsafe fn fn_800ce4f0(base: usize, slot: u32, entry: u32, value: u8) {
    write_u8(base + slot as usize * 4 + entry as usize + 0x79c, value);
}

// ---------------------------------------------------------------------------
// 0x800CE510
// ---------------------------------------------------------------------------

/// Reads one byte of the fourth per-stage byte table (`+0x79C`).
///
/// # Original
/// - Ghidra: `FUN_800ce510` at `0x800CE510` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce510_FUN_800ce510.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 * 4 + param_3 +
///   0x79c);`.
///
/// # Arguments
/// - `base`: stage-flag object.
/// - `slot`: outer index (multiplied by 4).
/// - `entry`: inner byte index.
///
/// # Returns
/// The stored byte.
///
/// # Confidence
/// high - the load is literal.
pub unsafe fn fn_800ce510(base: usize, slot: u32, entry: u32) -> u8 {
    read_u8(base + slot as usize * 4 + entry as usize + 0x79c)
}

// ---------------------------------------------------------------------------
// 0x800CE060
// ---------------------------------------------------------------------------

/// Writes one byte of the per-player array at `+0x2A`.
///
/// # Original
/// - Ghidra: `FUN_800ce060` at `0x800CE060` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce060_FUN_800ce060.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 + 0x2a) = param_3;`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index (the caller uses `0..3`).
/// - `value`: byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `record + index + 0x2A`.
///
/// # Safety
/// The target byte must be writable.
///
/// # Confidence
/// high - one indexed store; the array's role is unknown.
pub unsafe fn fn_800ce060(record: usize, index: usize, value: u8) {
    write_u8(record + index + 0x2a, value);
}

// ---------------------------------------------------------------------------
// 0x800CE070
// ---------------------------------------------------------------------------

/// Reads one byte of the per-player array at `+0x2A`.
///
/// # Original
/// - Ghidra: `FUN_800ce070` at `0x800CE070` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce070_FUN_800ce070.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 + 0x2a);`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
///
/// # Returns
/// The stored byte.
///
/// # Safety
/// The byte must be readable.
///
/// # Confidence
/// high - one indexed load; the array's role is unknown.
pub unsafe fn fn_800ce070(record: usize, index: usize) -> u8 {
    read_u8(record + index + 0x2a)
}

// ---------------------------------------------------------------------------
// 0x800CE080
// ---------------------------------------------------------------------------

/// Writes one byte of the per-player array at `+0x2E`.
///
/// # Original
/// - Ghidra: `FUN_800ce080` at `0x800CE080` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce080_FUN_800ce080.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 + 0x2e) = param_3;`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
/// - `value`: byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `record + index + 0x2E`.
///
/// # Safety
/// The target byte must be writable.
///
/// # Confidence
/// high - one indexed store; the array's role is unknown.
pub unsafe fn fn_800ce080(record: usize, index: usize, value: u8) {
    write_u8(record + index + 0x2e, value);
}

// ---------------------------------------------------------------------------
// 0x800CE090
// ---------------------------------------------------------------------------

/// Reads one byte of the per-player array at `+0x2E`.
///
/// # Original
/// - Ghidra: `FUN_800ce090` at `0x800CE090` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce090_FUN_800ce090.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 + 0x2e);`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
///
/// # Returns
/// The stored byte.
///
/// # Safety
/// The byte must be readable.
///
/// # Confidence
/// high - one indexed load; the array's role is unknown.
pub unsafe fn fn_800ce090(record: usize, index: usize) -> u8 {
    read_u8(record + index + 0x2e)
}

// ---------------------------------------------------------------------------
// 0x800CE0A0
// ---------------------------------------------------------------------------

/// Writes one byte of the per-player array at `+0x22`.
///
/// # Original
/// - Ghidra: `FUN_800ce0a0` at `0x800CE0A0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce0a0_FUN_800ce0a0.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 + 0x22) = param_3;`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
/// - `value`: byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `record + index + 0x22`.
///
/// # Safety
/// The target byte must be writable.
///
/// # Confidence
/// high - one indexed store; the array's role is unknown.
pub unsafe fn fn_800ce0a0(record: usize, index: usize, value: u8) {
    write_u8(record + index + 0x22, value);
}

// ---------------------------------------------------------------------------
// 0x800CE0B0
// ---------------------------------------------------------------------------

/// Reads one byte of the per-player array at `+0x22`.
///
/// # Original
/// - Ghidra: `FUN_800ce0b0` at `0x800CE0B0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce0b0_FUN_800ce0b0.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 + 0x22);`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
///
/// # Returns
/// The stored byte.
///
/// # Safety
/// The byte must be readable.
///
/// # Confidence
/// high - one indexed load; the array's role is unknown.
pub unsafe fn fn_800ce0b0(record: usize, index: usize) -> u8 {
    read_u8(record + index + 0x22)
}

// ---------------------------------------------------------------------------
// 0x800CE0C0
// ---------------------------------------------------------------------------

/// Stores the low bit of `value` in the per-player flag array at `+0x26`.
///
/// # Original
/// - Ghidra: `FUN_800ce0c0` at `0x800CE0C0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce0c0_FUN_800ce0c0.c`
/// - observed: `*(byte *)(param_1 + param_2 + 0x26) = param_3 & 1;`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
/// - `value`: only bit 0 is kept.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `record + index + 0x26`.
///
/// # Safety
/// The target byte must be writable.
///
/// # Confidence
/// high - the mask and the indexed store are literal.
pub unsafe fn fn_800ce0c0(record: usize, index: usize, value: u8) {
    write_u8(record + index + 0x26, value & 1);
}

// ---------------------------------------------------------------------------
// 0x800CE0D0
// ---------------------------------------------------------------------------

/// Reads the per-player flag byte at `+0x26`, keeping bit 0.
///
/// # Original
/// - Ghidra: `FUN_800ce0d0` at `0x800CE0D0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce0d0_FUN_800ce0d0.c`
/// - observed: `return *(byte *)(param_1 + param_2 + 0x26) & 1;`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
///
/// # Returns
/// `0` or `1`.
///
/// # Safety
/// The byte must be readable.
///
/// # Confidence
/// high - the mask and the indexed load are literal.
pub unsafe fn fn_800ce0d0(record: usize, index: usize) -> u8 {
    read_u8(record + index + 0x26) & 1
}

// ---------------------------------------------------------------------------
// 0x800CE0E0
// ---------------------------------------------------------------------------

/// Writes one byte of the per-player array at `+0x1E`.
///
/// # Original
/// - Ghidra: `FUN_800ce0e0` at `0x800CE0E0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce0e0_FUN_800ce0e0.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 + 0x1e) = param_3;`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
/// - `value`: byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `record + index + 0x1E`.
///
/// # Safety
/// The target byte must be writable.
///
/// # Confidence
/// high - one indexed store; the array's role is unknown.
pub unsafe fn fn_800ce0e0(record: usize, index: usize, value: u8) {
    write_u8(record + index + 0x1e, value);
}

// ---------------------------------------------------------------------------
// 0x800CE0F0
// ---------------------------------------------------------------------------

/// Reads the signed per-player byte at `+0x1E`.
///
/// # Original
/// - Ghidra: `FUN_800ce0f0` at `0x800CE0F0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce0f0_FUN_800ce0f0.c`
/// - observed: `return (int)*(char *)(param_1 + param_2 + 0x1e);`.
///
/// # Arguments
/// - `record`: base of the four-entry per-player arrays.
/// - `index`: player index.
///
/// # Returns
/// The sign-extended byte.
///
/// # Safety
/// The byte must be readable.
///
/// # Confidence
/// high - one sign-extending indexed load.
pub unsafe fn fn_800ce0f0(record: usize, index: usize) -> i32 {
    read_u8(record + index + 0x1e) as i8 as i32
}

// ---------------------------------------------------------------------------
// 0x800CE020
// ---------------------------------------------------------------------------

/// Marks one message record as kind `0x0E`.
///
/// The reset helper runs only when the record's first byte is not already
/// `0x0E`; the byte is then written unconditionally.
///
/// # Original
/// - Ghidra: `FUN_800ce020` at `0x800CE020` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce020_FUN_800ce020.c`
/// - observed: `if (*param_1 != '\x0e') { FUN_800cded0(); }` and
///   `*param_1 = '\x0e';`.
///
/// # Arguments
/// - `record`: message record whose first byte is the kind.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One byte store; may reset the record first.
///
/// # Safety
/// `record` must be writable for one byte and live for the reset callee.
///
/// # Confidence
/// medium - the guard and the store are literal; the reset call prints no
/// arguments, so the record is restored from `r3`.
pub unsafe fn fn_800ce020(record: usize) {
    if read_u8(record) != 0x0e {
        platform::call1(W85_MESSAGE_RESET, record as u32);
    }
    write_u8(record, 0x0e);
}

// ---------------------------------------------------------------------------
// 0x800CDED0
// ---------------------------------------------------------------------------

/// Initialises the `0x980`-byte mask-manager record.
///
/// Zeroes the record, sets the kind byte and flags, seeds the nine
/// `0x26`/`0x30` cells, fills the four per-player defaults from
/// `0x802F1150`, and fills the ten mask rows with four `0xFF`/`2` pairs each.
///
/// # Original
/// - Ghidra: `FUN_800cded0` at `0x800CDED0` (324 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cded0_FUN_800cded0.c`
/// - observed: `FUN_800046b4(param_1,0,0x980);`, `*param_1 = 0xe;`,
///   `param_1[2] = param_1[2] | 1;`, the `iVar1 < 9` loop calling
///   `FUN_800ce3f0(param_1,iVar1,0x26,0x30)`, the `puVar2 = &DAT_802f1150`
///   loop with the four `FUN_800ce0xx` calls, the `iVar1 < 10` loop with
///   `FUN_800ce530(param_1,iVar1,0x2a)` and the inner `FUN_800ce4b0(...,0xff)`
///   / `FUN_800ce4f0(...,2)` pair, then `FUN_800ce550(param_1,2);`.
///
/// # Arguments
/// - `this`: mask-manager record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the whole `0x980`-byte record.
///
/// # Safety
/// `this` must be writable for `0x980` bytes.
///
/// # Confidence
/// high - every loop bound, selector and store is literal.
pub unsafe fn fn_800cded0(this: usize) {
    platform::call3(0x8000_46B4, this as u32, 0, 0x980);
    write_u8(this, 0x0e);
    write_u8(this + 1, 0);
    write_u8(this + 2, read_u8(this + 2) | 1);
    for index in 0..9u32 {
        platform::call4(0x800C_E3F0, this as u32, index, 0x26, 0x30);
    }
    for index in 0..4u32 {
        let value = read_u32(W93_PLAYER_DEFAULTS + index as usize * 4);
        platform::call3(0x800C_E060, this as u32, index, value);
        platform::call3(0x800C_E080, this as u32, index, 0);
        platform::call3(0x800C_E0A0, this as u32, index, 5);
        platform::call3(0x800C_E0C0, this as u32, index, 0);
    }
    for row in 0..10u32 {
        platform::call3(0x800C_E530, this as u32, row, 0x2a);
        for column in 0..4u32 {
            platform::call4(0x800C_E4B0, this as u32, row, column, 0xff);
            platform::call4(0x800C_E4F0, this as u32, row, column, 2);
        }
    }
    platform::call2(0x800C_E550, this as u32, 2);
}

// ---------------------------------------------------------------------------
// 0x800CE100
// ---------------------------------------------------------------------------

/// Stores the record's `+0x68` word.
///
/// # Original
/// - Ghidra: `FUN_800ce100` at `0x800CE100` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce100_FUN_800ce100.c`
/// - observed: `*(undefined4 *)(param_1 + 0x68) = param_2;`.
///
/// # Arguments
/// - `record`: per-player record.
/// - `value`: word to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `record+0x68`.
///
/// # Safety
/// `record+0x68..+0x6B` must be writable.
///
/// # Confidence
/// high - one store.
pub unsafe fn fn_800ce100(record: usize, value: u32) {
    write_u32(record + 0x68, value);
}

// ---------------------------------------------------------------------------
// 0x800CE110
// ---------------------------------------------------------------------------

/// Reads the record's `+0x68` word.
///
/// # Original
/// - Ghidra: `FUN_800ce110` at `0x800CE110` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce110_FUN_800ce110.c`
/// - observed: `return *(undefined4 *)(param_1 + 0x68);`.
///
/// # Arguments
/// - `record`: per-player record.
///
/// # Returns
/// The word at `record+0x68`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `record+0x68` must be readable.
///
/// # Confidence
/// high - one load.
pub unsafe fn fn_800ce110(record: usize) -> u32 {
    read_u32(record + 0x68)
}

// ---------------------------------------------------------------------------
// 0x800CE240
// ---------------------------------------------------------------------------

/// Stores one byte of the per-player array at `+0x10`.
///
/// # Original
/// - Ghidra: `FUN_800ce240` at `0x800CE240` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce240_FUN_800ce240.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 + 0x10) = param_3;`.
///
/// # Arguments
/// - `record`: base of the per-player arrays.
/// - `index`: player index.
/// - `value`: byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `record + index + 0x10`.
///
/// # Safety
/// The target byte must be writable.
///
/// # Confidence
/// high - one indexed store; the array's role is unknown.
pub unsafe fn fn_800ce240(record: usize, index: usize, value: u8) {
    write_u8(record + index + 0x10, value);
}

// ---------------------------------------------------------------------------
// 0x800CE250
// ---------------------------------------------------------------------------

/// Reads one byte of the per-player array at `+0x10`.
///
/// # Original
/// - Ghidra: `FUN_800ce250` at `0x800CE250` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce250_FUN_800ce250.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 + 0x10);`.
///
/// # Arguments
/// - `record`: base of the per-player arrays.
/// - `index`: player index.
///
/// # Returns
/// The byte at `record + index + 0x10`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The source byte must be readable.
///
/// # Confidence
/// high - one indexed load; the array's role is unknown.
pub unsafe fn fn_800ce250(record: usize, index: usize) -> u8 {
    read_u8(record + index + 0x10)
}

// ---------------------------------------------------------------------------
// 0x800CE530
// ---------------------------------------------------------------------------

/// Stores one byte of the mask manager's ten-entry array at `+0x742`.
///
/// `0x800CDED0` fills this array with `0x2A` in a ten-iteration loop, so the
/// index is expected to stay below ten.
///
/// # Original
/// - Ghidra: `FUN_800ce530` at `0x800CE530` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce530_FUN_800ce530.c`
/// - observed: `*(undefined1 *)(param_1 + param_2 + 0x742) = param_3;`.
///
/// # Arguments
/// - `mask`: mask-manager object.
/// - `index`: row index (the caller uses `0..9`).
/// - `value`: byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `mask + index + 0x742`.
///
/// # Safety
/// The target byte must be writable.
///
/// # Confidence
/// high - one indexed store, plus the loop in `0x800CDED0` that bounds it.
pub unsafe fn fn_800ce530(mask: usize, index: usize, value: u8) {
    write_u8(mask + index + 0x742, value);
}

// ---------------------------------------------------------------------------
// 0x800CE540
// ---------------------------------------------------------------------------

/// Reads one byte of the mask manager's array at `+0x742`.
///
/// # Original
/// - Ghidra: `FUN_800ce540` at `0x800CE540` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce540_FUN_800ce540.c`
/// - observed: `return *(undefined1 *)(param_1 + param_2 + 0x742);`.
///
/// # Arguments
/// - `mask`: mask-manager object.
/// - `index`: row index.
///
/// # Returns
/// The byte at `mask + index + 0x742`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The source byte must be readable.
///
/// # Confidence
/// high - one indexed load.
pub unsafe fn fn_800ce540(mask: usize, index: usize) -> u8 {
    read_u8(mask + index + 0x742)
}

// ---------------------------------------------------------------------------
// 0x800CE550
// ---------------------------------------------------------------------------

/// Stores the mask manager's `+0x06` mode byte.
///
/// `0x800CDED0` ends with `0x800CE550(this, 2)`, which is what fixes the field
/// as the manager's mode byte.
///
/// # Original
/// - Ghidra: `FUN_800ce550` at `0x800CE550` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce550_FUN_800ce550.c`
/// - observed: `*(undefined1 *)(param_1 + 6) = param_2;`.
///
/// # Arguments
/// - `mask`: mask-manager object.
/// - `value`: mode byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `mask+6`.
///
/// # Safety
/// `mask+6` must be writable.
///
/// # Confidence
/// high - one store, and the caller at `0x800CDED0` passes `2`.
pub unsafe fn fn_800ce550(mask: usize, value: u8) {
    write_u8(mask + 6, value);
}

// ---------------------------------------------------------------------------
// 0x800CE560
// ---------------------------------------------------------------------------

/// Reads the mask manager's `+0x06` mode byte.
///
/// # Original
/// - Ghidra: `FUN_800ce560` at `0x800CE560` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce560_FUN_800ce560.c`
/// - observed: `return *(undefined1 *)(param_1 + 6);`.
///
/// # Arguments
/// - `mask`: mask-manager object.
///
/// # Returns
/// The mode byte at `mask+6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `mask+6` must be readable.
///
/// # Confidence
/// high - one load.
pub unsafe fn fn_800ce560(mask: usize) -> u8 {
    read_u8(mask + 6)
}
