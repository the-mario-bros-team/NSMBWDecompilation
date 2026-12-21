//! `daFarBG_HIO_c`: 2 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;


/// Initialises the `0x80`-byte screen/matrix record.
///
/// Writes the three `1.0` scale words, the two zero translation words, the
/// `0xFFFF` sentinel at `+0x24`, the two packed colour words at `+0x34` and
/// `+0x38`, then fills the `0x40`-byte flag tail with `1`.
///
/// # Original
/// - Ghidra: `FUN_80115A90` at `0x80115A90` (392 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115a90_FUN_80115a90.c`
///
/// # Arguments
/// * `record` - writable `0x80`-byte record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x00..+0x7F` as shown in the export.
///
/// # Safety
/// `record .. record + 0x80` must be writable.
///
/// # Confidence
/// high - every store, the two-entry loop and its `0x20`-byte stride are
/// literal.
pub unsafe fn fn_80115a90(record: usize) {
    platform::write_u32(record, platform::read_u32(W89_R2_5C20_ONE));
    platform::write_u32(record + 4, platform::read_u32(W89_R2_5C20_ONE));
    platform::write_u32(record + 8, platform::read_u32(W89_R2_5C20_ONE));
    platform::write_u32(record + 0xC, platform::read_u32(W89_R2_5C1C_ZERO));
    platform::write_u32(record + 0x10, platform::read_u32(W89_R2_5C1C_ZERO));
    platform::write_u32(record + 0x14, platform::read_u32(W89_R2_5C20_ONE));
    for offset in 0x18..0x24 {
        platform::write_u8(record + offset, 0);
    }
    platform::write_u16(record + 0x24, 0xFFFF);
    platform::write_u8(record + 0x26, 0);
    platform::write_u8(record + 0x27, 0);
    platform::write_u8(record + 0x28, 0);
    platform::write_u8(record + 0x29, 0);
    platform::write_u32(record + 0x2C, 0);
    platform::write_u8(record + 0x30, 0);
    platform::write_u32(record + 0x34, 0xFFC8_9600);
    platform::write_u32(record + 0x38, 0x053C_3200);
    platform::write_u8(record + 0x3C, 0);
    platform::write_u8(record + 0x3D, 0);
    platform::write_u8(record + 0x3E, 0);
    for block in 0..2 {
        for index in 0..0x20 {
            platform::write_u8(record + 0x3F + block * 0x20 + index, 1);
        }
    }
}

/// Releases an object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8011A410` at `0x8011A410` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011a410_FUN_8011a410.c`
///
/// # Arguments
/// * `object` - object to release; `0` is allowed.
/// * `free` - when positive, the allocator free runs (printed with no
///   argument by Ghidra).
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280`.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guard and the free call are literal.
pub unsafe fn fn_8011a410(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        platform::call1(FUN_802B9280, object as u32);
    }
    object
}
