//! `dNitro`: 15 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;


/// Fills palette A on first use and copies the selected word to the caller.
///
/// # Original
/// - Ghidra: `FUN_8010a2c0` at `0x8010A2C0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a2c0_FUN_8010a2c0.c`
///
/// # Arguments
/// * `out` - destination word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 16 bytes `FF FF FF FF C8 C8 C8 FF C8 E1 FF FF FF E6 E6 FF` to
/// `0x80374970` and sets the one-shot byte `0x8042A2B8`; then writes
/// `0x80374970[4 * index]` to `*out`, where `index` is the palette byte at
/// `0x8042A225`.
///
/// # Safety
/// `out` must be writable for four bytes.
///
/// # Confidence
/// medium - the constant bytes and the index arithmetic are literal; the index
/// is a four-entry palette selector by construction (`* 4`).
pub unsafe fn fn_8010a2c0(out: usize) {
    if platform::read_u8(SDA_53C8_PALETTE_A_READY) == 0 {
        platform::write_u8(TABLE_80374970_PALETTE_A, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 1, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 2, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 3, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 4, 200);
        platform::write_u8(TABLE_80374970_PALETTE_A + 5, 200);
        platform::write_u8(TABLE_80374970_PALETTE_A + 6, 200);
        platform::write_u8(TABLE_80374970_PALETTE_A + 7, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 8, 200);
        platform::write_u8(TABLE_80374970_PALETTE_A + 9, 0xE1);
        platform::write_u8(TABLE_80374970_PALETTE_A + 10, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 11, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 12, 0xFF);
        platform::write_u8(TABLE_80374970_PALETTE_A + 13, 0xE6);
        platform::write_u8(TABLE_80374970_PALETTE_A + 14, 0xE6);
        platform::write_u8(TABLE_80374970_PALETTE_A + 15, 0xFF);
        platform::write_u8(SDA_53C8_PALETTE_A_READY, 1);
    }
    let index = platform::read_u8(SDA_545B_PALETTE_INDEX) as usize;
    platform::write_u32(
        out,
        platform::read_u32(TABLE_80374970_PALETTE_A + index * 4),
    );
}

/// Fills palette B on first use and copies the selected word to the caller.
///
/// # Original
/// - Ghidra: `FUN_8010a350` at `0x8010A350` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a350_FUN_8010a350.c`
///
/// # Arguments
/// * `out` - destination word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 16 bytes `00 00 00 FF 05 05 05 FF 00 00 05 FF 05 00 00 FF` to
/// `0x80374980` and sets the one-shot byte `0x8042A2B9`; then writes
/// `0x80374980[4 * index]` to `*out`.
///
/// # Safety
/// `out` must be writable for four bytes.
///
/// # Confidence
/// medium - the constant bytes and the index arithmetic are literal; the index
/// is a four-entry palette selector by construction (`* 4`).
pub unsafe fn fn_8010a350(out: usize) {
    if platform::read_u8(SDA_53C7_PALETTE_B_READY) == 0 {
        platform::write_u8(TABLE_80374980_PALETTE_B, 0);
        platform::write_u8(TABLE_80374980_PALETTE_B + 1, 0);
        platform::write_u8(TABLE_80374980_PALETTE_B + 2, 0);
        platform::write_u8(TABLE_80374980_PALETTE_B + 3, 0xFF);
        platform::write_u8(TABLE_80374980_PALETTE_B + 4, 5);
        platform::write_u8(TABLE_80374980_PALETTE_B + 5, 5);
        platform::write_u8(TABLE_80374980_PALETTE_B + 6, 5);
        platform::write_u8(TABLE_80374980_PALETTE_B + 7, 0xFF);
        platform::write_u8(TABLE_80374980_PALETTE_B + 8, 0);
        platform::write_u8(TABLE_80374980_PALETTE_B + 9, 0);
        platform::write_u8(TABLE_80374980_PALETTE_B + 10, 5);
        platform::write_u8(TABLE_80374980_PALETTE_B + 11, 0xFF);
        platform::write_u8(TABLE_80374980_PALETTE_B + 12, 5);
        platform::write_u8(TABLE_80374980_PALETTE_B + 13, 0);
        platform::write_u8(TABLE_80374980_PALETTE_B + 14, 0);
        platform::write_u8(TABLE_80374980_PALETTE_B + 15, 0xFF);
        platform::write_u8(SDA_53C7_PALETTE_B_READY, 1);
    }
    let index = platform::read_u8(SDA_545B_PALETTE_INDEX) as usize;
    platform::write_u32(
        out,
        platform::read_u32(TABLE_80374980_PALETTE_B + index * 4),
    );
}

/// Writes one scaled emitter coordinate to the GX FIFO.
///
/// # Original
/// - Ghidra: `FUN_8010a6c0` at `0x8010A6C0` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a6c0_FUN_8010a6c0.c`
///
/// # Arguments
/// * `param` - packed coordinate word; bits `5..9` plus four is the emitter
///   index, bit `0x800` suppresses the extra offset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `0xCC008000` MMIO float writes; the second is the first value plus
/// `24/1024` when bit `0x800` is clear.
///
/// # Safety
/// The GX FIFO gate must be writable (it always is in this build).
///
/// # Confidence
/// high - both MMIO stores and the gate are literal; the `2^52` idiom is the
/// compiler's.
pub unsafe fn fn_8010a6c0(param: u32) {
    let scaled = read_f32(R2_5DAC_INV_1024)
        * (u32_as_double((param & 0x3E0) + 4, R2_5DA0_TWO52) as f32);
    write_f32(GX_FIFO_WRITE, scaled);
    if param & 0x800 == 0 {
        write_f32(GX_FIFO_WRITE, read_f32(R2_5DA8_24_1024) + scaled);
    }
}

/// Second, byte-identical GX FIFO emitter writer.
///
/// # Original
/// - Ghidra: `FUN_8010a7b0` at `0x8010A7B0` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a7b0_FUN_8010a7b0.c`
///
/// # Arguments
/// * `param` - packed coordinate word, same layout as [`fn_8010a6c0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same two `0xCC008000` writes as [`fn_8010a6c0`]; the record only differs in
/// its address (a second emitter bank).
///
/// # Safety
/// The GX FIFO gate must be writable.
///
/// # Confidence
/// high - the export is byte-identical to `FUN_8010a6c0`.
pub unsafe fn fn_8010a7b0(param: u32) {
    let scaled = read_f32(R2_5DAC_INV_1024)
        * (u32_as_double((param & 0x3E0) + 4, R2_5DA0_TWO52) as f32);
    write_f32(GX_FIFO_WRITE, scaled);
    if param & 0x800 == 0 {
        write_f32(GX_FIFO_WRITE, read_f32(R2_5DA8_24_1024) + scaled);
    }
}

/// GX FIFO emitter writer with an explicit offset mode.
///
/// # Original
/// - Ghidra: `FUN_8010a8a0` at `0x8010A8A0` (264 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a8a0_FUN_8010a8a0.c`
///
/// # Arguments
/// * `param` - packed coordinate word, bits `5..9` plus four scaled by
///   `1/1024`.
/// * `mode` - `1` writes no offset, `2`/`3` add `12/1024`, any other value
///   also adds `12/1024` before the final store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0xCC008000` MMIO float write, always with the `12/1024` offset added.
///
/// # Safety
/// The GX FIFO gate must be writable.
///
/// # Confidence
/// medium - the two `mode` branches are printed identically in the export, so
/// the distinction between them cannot be recovered; the final store and the
/// arithmetic are literal.
pub unsafe fn fn_8010a8a0(param: u32, mode: i32) {
    let mut scaled = read_f32(R2_5DAC_INV_1024)
        * (u32_as_double((param & 0x3E0) + 4, R2_5DA0_TWO52) as f32);
    if mode != 1 {
        if mode == 2 {
            scaled += read_f32(R2_5D90_12_1024);
        } else if mode == 3 {
            scaled += read_f32(R2_5D90_12_1024);
        }
    }
    write_f32(GX_FIFO_WRITE, read_f32(R2_5D90_12_1024) + scaled);
}

/// Four-byte thunk to [`fn_8010a6c0`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8010a6c0` at `0x8010AA60` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa60_thunk_FUN_8010a6c0.c`
///
/// # Arguments
/// * `param` - forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_8010a6c0`].
///
/// # Safety
/// See [`fn_8010a6c0`].
///
/// # Confidence
/// high - the record is a four-byte unconditional branch to `0x8010A6C0`.
pub unsafe fn fn_8010aa60(param: u32) {
    fn_8010a6c0(param);
}

/// Four-byte thunk to [`fn_8010a7b0`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8010a7b0` at `0x8010AA70` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa70_thunk_FUN_8010a7b0.c`
///
/// # Arguments
/// * `param` - forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_8010a7b0`].
///
/// # Safety
/// See [`fn_8010a7b0`].
///
/// # Confidence
/// high - the record is a four-byte unconditional branch to `0x8010A7B0`.
pub unsafe fn fn_8010aa70(param: u32) {
    fn_8010a7b0(param);
}

/// Four-byte thunk to [`fn_8010a8a0`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8010a8a0` at `0x8010AA80` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa80_thunk_FUN_8010a8a0.c`
///
/// # Arguments
/// * `param`, `mode` - forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_8010a8a0`].
///
/// # Safety
/// See [`fn_8010a8a0`].
///
/// # Confidence
/// high - the record is a four-byte unconditional branch to `0x8010A8A0`.
pub unsafe fn fn_8010aa80(param: u32, mode: i32) {
    fn_8010a8a0(param, mode);
}

/// Draws the goal-manager screen's animated texture layer.
///
/// Registers all nine scene sub-objects with mask `0x1FF`, runs the
/// stack-record draw routine `0x8010A3E0` for `mode`, builds a `0x400 x 0x400`
/// texture object of format `5` from `data`, and binds it to map slot `0`.
///
/// # Original
/// - Ghidra: `FUN_8010A9B0` at `0x8010A9B0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010a9b0_FUN_8010a9b0.c`
///
/// # Arguments
/// * `data` - texture image data pointer (`r4`).
/// * `_arg1`, `_arg2` - `r5`/`r6`; the export never reads them.
/// * `mode` - byte forwarded to `0x8010A3E0` (`r7`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine scene registrations, one draw call, one texture upload and one map
/// binding.
///
/// # Safety
/// `data` must point at a readable `0x400 x 0x400` image; the scene object at
/// `0x803749A0` must be initialised.
///
/// # Confidence
/// high - the call order, the five texture arguments and both mask constants
/// are literal. The scene role is inferred from the matching
/// `0x80014480` teardown in [`fn_8010aa30`].
pub unsafe fn fn_8010a9b0(data: u32, _arg1: u32, _arg2: u32, mode: u8) {
    let mut tex_obj = crate::platform::GuestLocal::new( [0u32; 8]);
    platform::call2(W97_FUN_80014380, W97_SCENE_803749A0 as u32, 0x1FF);
    platform::call1(W97_FUN_8010A3E0, mode as u32);
    call8(
        W97_FUN_801C6D90,
        tex_obj.as_mut_ptr() as u32,
        data,
        0x400,
        0x400,
        5,
        0,
        0,
        0,
    );
    platform::call2(W97_FUN_801C74C0, tex_obj.as_mut_ptr() as u32, 0);
}

/// Releases the nine scene sub-objects registered by [`fn_8010a9b0`].
///
/// # Original
/// - Ghidra: `FUN_8010AA30` at `0x8010AA30` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa30_FUN_8010aa30.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80014480(0x803749A0)` teardown call.
///
/// # Safety
/// The scene object must have been registered first.
///
/// # Confidence
/// high - single literal call.
pub unsafe fn fn_8010aa30() {
    platform::call1(W97_FUN_80014480, W97_SCENE_803749A0 as u32);
}

/// Writes one GX attribute word derived from a 14-bit value.
///
/// # Original
/// - Ghidra: `FUN_8010AA40` at `0x8010AA40` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa40_FUN_8010aa40.c`
///
/// # Arguments
/// * `value` - 14-bit field; the body keeps bits `0..13` and shifts left by 2.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x801C5570` attribute write with attribute `0x80` and index `0`.
///
/// # Safety
/// None beyond the callee's GX state requirements.
///
/// # Confidence
/// high - the mask, shift and argument order are literal.
pub unsafe fn fn_8010aa40(value: u32) {
    platform::call3(W97_FUN_801C5570, 0x80, 0, (value & 0x3FFF) << 2);
}

/// Empty original body.
///
/// # Original
/// - Ghidra: `FUN_8010AA90` at `0x8010AA90` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa90_FUN_8010aa90.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None - the four-byte record is a bare `blr`.
///
/// # Safety
/// Nothing to uphold.
///
/// # Confidence
/// high - the export body is empty.
pub unsafe fn fn_8010aa90() {}
/// Tears down the display state and flushes the GX command list.
///
/// # Original
/// - Ghidra: `FUN_8010ACC0` at `0x8010ACC0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010acc0_FUN_8010acc0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the scene object, selects texture stage `0` and flushes.
///
/// # Safety
/// The scene and GX state must be live.
///
/// # Confidence
/// high - three literal calls.
pub unsafe fn fn_8010acc0() {
    platform::call1(W97_FUN_80014480, W97_SCENE_803749A0 as u32);
    platform::call1(W97_FUN_801C9A60, 0);
    platform::call0(W97_FUN_801C4F70);
}

/// Rebuilds the GX ortho state and draws one texture tile.
///
/// # Original
/// - Ghidra: `FUN_8010AD00` at `0x8010AD00` (492 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010ad00_FUN_8010ad00.c`
///
/// # Arguments
/// * `object` - destination record.
/// * `tile` - tile id used in the address calculation.
/// * `x`, `y` - tile coordinates; the source address is `x + y * 0x800`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Programs the GX tile, scissor, viewport, depth range and texture, writes the
/// `0xCC008000` FIFO register and uploads the tile at `object`.
///
/// # Safety
/// The GX state must be initialised and `object` must be writable.
///
/// # Confidence
/// medium - every GX call and literal is transcribed; the fixed-point
/// conversions use the compiler's `0x43300000` double idiom.
pub unsafe fn fn_8010ad00(object: usize, tile: u32, x: i32, y: i32) {
    let render = call0_u32(W103_FUN_8024D5D0) as usize;
    let rows = platform::read_u16(render + 6) as u32;
    let mut block = crate::platform::GuestLocal::new( [0u8; 0x20]);
    w103_call_u32x8(
        W103_FUN_801C6D90,
        block.as_mut_ptr() as u32,
        (x + y * 0x800) as u32,
        0x20,
        0x20,
        5,
        0,
        0,
        0,
    );
    let scale = read_f32(W103_R2_5DB4) as f64;
    w103_call_f64x3_u32x6(
        W103_FUN_801C6FF0,
        scale,
        scale,
        scale,
        block.as_ptr() as u32,
        0,
        0,
        0,
        0,
        0,
    );
    platform::call2(W103_FUN_801C74C0, block.as_ptr() as u32, 0);
    platform::call3(W103_FUN_801C5570, 0x80, 0, 4);
    let left = (f64::from_bits(0x4330_0000_0000_0000) - read_f64(W103_R2_5DA0)) as u32;
    platform::write_u32(0xCC00_8000, platform::read_u32(W103_R2_5DB0));
    let right = (zero_extended_to_double(rows) - read_f64(W103_R2_5DA0)) as u32;
    platform::call4(
        W103_FUN_801C5960,
        left & 0xFFFF,
        right & 0xFFFF,
        0x20,
        0x20,
    );
    platform::call4(W103_FUN_801C59D0, 0x400, 0x400, 5, 0);
    platform::call4(W103_FUN_801C5F40, 0, 0, 0, 0);
    let address = object
        + (((tile & 0x1F) + (tile & 0x3E0) * 8) as usize) * 0x100;
    platform::call2(W103_FUN_801C6290, address as u32, 0);
}

/// Rebuilds the GX ortho state for the effect layer.
///
/// # Original
/// - Ghidra: `FUN_8010AAA0` at `0x8010AAA0` (532 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aaa0_FUN_8010aaa0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the GX arena, rebuilds two ortho matrices, sets the scissor/fog/TEV
/// state and appends two display lists.
///
/// # Safety
/// The GX state and the render-mode record returned by `0x8024D5D0` must be
/// readable.
///
/// # Confidence
/// medium - every call and literal is transcribed; the `0x43300000` blocks are
/// the compiler's unsigned-short-to-double idiom and are reproduced as such.
pub unsafe fn fn_8010aaa0() {
    platform::call2(W103_FUN_80014380, 0x8037_49A0, 0x1FF);
    let render = call0_u32(W103_FUN_8024D5D0) as usize;
    let rows = platform::read_u16(render + 6) as u32;
    fn_8010a3e0(1);
    let bias = read_f64(W103_R2_5DA0);
    let scale = read_f32(W103_R2_5DB4) as f64;
    let edge = read_f32(W103_R2_5DB0) as f64;
    let left = (zero_extended_to_double(rows) - bias) as f32 as f64;
    let right = (zero_extended_to_double(rows.wrapping_add(0x20)) - bias) as f32 as f64;
    let top = (f64::from_bits(0x4330_0000_0000_0000) - bias) as f32 as f64;
    let bottom = (f64::from_bits(0x4330_0000_0000_0020) - bias) as f32 as f64;
    let mut first = crate::platform::GuestLocal::new( [0u8; 0x40]);
    w103_call_f64x6_u32(
        W103_FUN_801C1350,
        left,
        right,
        top,
        bottom,
        scale,
        edge,
        first.as_mut_ptr() as u32,
    );
    platform::call2(W103_FUN_801C9840, first.as_ptr() as u32, 1);
    w103_call_f64x6(
        W103_FUN_801C9C10,
        top,
        (zero_extended_to_double(rows) - bias) as f32 as f64,
        bottom,
        (f64::from_bits(0x4330_0000_0000_0020) - bias) as f32 as f64,
        scale,
        edge,
    );
    platform::call4(W103_FUN_801C9C60, 0, rows, 0x20, 0x20);
    platform::call0(W103_FUN_801C4070);
    platform::call2(W103_FUN_801C37C0, 9, 1);
    platform::call2(W103_FUN_801C37C0, 0xD, 1);
    platform::call5(W103_FUN_801C40B0, 0, 9, 0, 4, 0);
    platform::call5(W103_FUN_801C40B0, 0, 0xD, 1, 4, 0);
    platform::call2(W103_FUN_801C8EE0, 1, 0);
    platform::call5(W103_FUN_801C86C0, 7, 0, 0, 7, 0);
    platform::call1(W103_FUN_801C8E10, 1);
    platform::call1(W103_FUN_801C8E40, 1);
    platform::call4(W103_FUN_801C8DC0, 0, 1, 0, 3);
    platform::call3(W103_FUN_801C8E70, 0, 7, 0);
    platform::call1(W103_FUN_801C8F90, 0);
    let mut fog = crate::platform::GuestLocal::new( [platform::read_u32(W103_R2_3490)]);
    w103_call_f64x4_u32_u32(
        W103_FUN_801C8920,
        scale,
        scale,
        scale,
        edge,
        0,
        fog.as_mut_ptr() as u32,
    );
    platform::call2(W103_FUN_801C8FC0, 0, 0);
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 0x30]);
    platform::call1(W103_FUN_801C04D0, matrix.as_mut_ptr() as u32);
    platform::call1(W103_FUN_801C9A60, 0x1B);
    platform::call2(W103_FUN_801C9940, matrix.as_ptr() as u32, 0x1B);
    platform::call2(W103_FUN_801C99C0, matrix.as_ptr() as u32, 0x1B);
}
