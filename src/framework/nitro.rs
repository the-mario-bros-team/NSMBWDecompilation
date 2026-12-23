//! `dNitro`: 15 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatTable80374970PaletteA, DatTable80374980PaletteB};
use crate::game::layouts::GXRenderModeObj;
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
pub unsafe fn d_nitro_get_unit_color_c0(out: usize) {
    if platform::read_u8(SDA_53C8_PALETTE_A_READY) == 0 {
        platform::write_u8(TABLE_80374970_PALETTE_A, 0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_1(0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_2(0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_3(0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_4(200);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_5(200);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_6(200);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_7(0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_8(200);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_9(0xE1);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_a(0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_b(0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_c(0xFF);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_d(0xE6);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_e(0xE6);
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).set_unk_f(0xFF);
        platform::write_u8(SDA_53C8_PALETTE_A_READY, 1);
    }
    let index = platform::read_u8(SDA_545B_PALETTE_INDEX) as usize;
    platform::write_u32(
        out,
        DatTable80374970PaletteA::at(TABLE_80374970_PALETTE_A).unk_0_by_4(index),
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
pub unsafe fn d_nitro_get_unit_color_c1(out: usize) {
    if platform::read_u8(SDA_53C7_PALETTE_B_READY) == 0 {
        platform::write_u8(TABLE_80374980_PALETTE_B, 0);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_1(0);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_2(0);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_3(0xFF);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_4(5);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_5(5);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_6(5);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_7(0xFF);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_8(0);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_9(0);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_a(5);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_b(0xFF);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_c(5);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_d(0);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_e(0);
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).set_unk_f(0xFF);
        platform::write_u8(SDA_53C7_PALETTE_B_READY, 1);
    }
    let index = platform::read_u8(SDA_545B_PALETTE_INDEX) as usize;
    platform::write_u32(
        out,
        DatTable80374980PaletteB::at(TABLE_80374980_PALETTE_B).unk_0_by_4(index),
    );
}

/// Emits one `16 x 16` textured quad of a nitro background layer (position as
/// `s16` pairs) to the GX FIFO.
///
/// # Original
/// - Ghidra: `FUN_8010a6c0` at `0x8010A6C0` (236 bytes); `dNitro::drawBg2_sub_ex`
/// - Evidence: the listing (`r3` tile word, `r4`/`r5` cell `x`/`y`).
///
/// # Arguments
/// * `tile` - packed tile word: column `tile & 0x1F` and row `(tile >> 5) & 0x1F`
///   pick the texture cell (`(n * 32 + 4) / 1024`); bit `0x400` mirrors it
///   horizontally and bit `0x800` vertically.
/// * `x`, `y` - cell coordinates; each corner is written as `(n << 4)` and
///   `(n << 4) + 16`, low halfword.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sixteen `0xCC008000` writes: four corners of `sth x, sth y, stfs s, stfs t`.
///
/// # Safety
/// The GX FIFO gate must be writable (it always is in this build).
///
/// # Confidence
/// high - every store and its order is literal in the listing.
pub unsafe fn d_nitro_draw_bg2_sub_ex(tile: u32, x: u32, y: u32) {
    let (s0, s1, t0, t1) = nitro_cell(tile);
    let x0 = ((x << 4) & 0xFFF0) as u16;
    let y0 = ((y << 4) & 0xFFF0) as u16;
    let x1 = (x << 4).wrapping_add(16) as u16;
    let y1 = (y << 4).wrapping_add(16) as u16;
    for (px, py, s, t) in [(x0, y0, s0, t0), (x1, y0, s1, t0), (x1, y1, s1, t1), (x0, y1, s0, t1)] {
        platform::write_u16(GX_FIFO_WRITE, px);
        platform::write_u16(GX_FIFO_WRITE, py);
        write_f32(GX_FIFO_WRITE, s);
        write_f32(GX_FIFO_WRITE, t);
    }
}

/// The texture coordinates of a nitro tile: `(s0, s1, t0, t1)`.
///
/// # Original
/// The shared head of `0x8010A6C0`/`0x8010A7B0`: `fmuls 1/1024` of the
/// unsigned `2^52`-biased cell values, then `fadds 24/1024` for the far edge,
/// swapped by the `0x400`/`0x800` mirror bits.
unsafe fn nitro_cell(tile: u32) -> (f32, f32, f32, f32) {
    let scale = read_f32(R2_5DAC_INV_1024);
    let size = read_f32(R2_5DA8_24_1024);
    let s = scale * (u32_as_double(((tile << 5) & 0x3E0) + 4, R2_5DA0_TWO52) as f32);
    let t = scale * (u32_as_double((tile & 0x3E0) + 4, R2_5DA0_TWO52) as f32);
    let (s0, s1) = if tile & 0x400 != 0 { (size + s, s) } else { (s, size + s) };
    let (t0, t1) = if tile & 0x800 != 0 { (size + t, t) } else { (t, size + t) };
    (s0, s1, t0, t1)
}

/// Emits one textured quad of a nitro panel object at a float position.
///
/// # Original
/// - Ghidra: `FUN_8010a7b0` at `0x8010A7B0` (240 bytes); `dNitro::drawBg2_sub_ex2`
/// - Evidence: the listing (`r3` tile word, `f1`/`f2`/`f3` position).
///
/// # Arguments
/// * `tile` - packed tile word, as in [`d_nitro_draw_bg2_sub_ex`].
/// * `x`, `y`, `z` - the corner position; the far corner adds `r2 - 0x5D98`
///   to `x` and `y`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twenty `0xCC008000` float writes: four corners of `x, y, z, s, t`.
///
/// # Safety
/// The GX FIFO gate must be writable.
///
/// # Confidence
/// high - every store and its order is literal in the listing.
pub unsafe fn d_nitro_draw_bg2_sub_ex2(tile: u32, x: f32, y: f32, z: f32) {
    let (s0, s1, t0, t1) = nitro_cell(tile);
    let size = read_f32(SDA2_BASE - 0x5D98);
    let x1 = size + x;
    let y1 = size + y;
    for (px, py, s, t) in [(x, y, s0, t0), (x1, y, s1, t0), (x1, y1, s1, t1), (x, y1, s0, t1)] {
        write_f32(GX_FIFO_WRITE, px);
        write_f32(GX_FIFO_WRITE, py);
        write_f32(GX_FIFO_WRITE, z);
        write_f32(GX_FIFO_WRITE, s);
        write_f32(GX_FIFO_WRITE, t);
    }
}

/// Emits one half-size textured quad of a nitro panel part at a float position.
///
/// # Original
/// - Ghidra: `FUN_8010a8a0` at `0x8010A8A0` (264 bytes);
///   `dNitro::drawBg2_sub_ex4`
/// - Evidence: the listing (`r3` tile word, `r4` quarter, `f1`/`f2`/`f3`
///   position).
///
/// # Arguments
/// * `tile` - packed tile word: column and row as in [`d_nitro_draw_bg2_sub_ex`] (no
///   mirror bits).
/// * `part` - which quarter: `1` moves right (`x`, `s`), `2` down (`y`, `t`),
///   `3` both; anything else stays at the top left.
/// * `x`, `y`, `z` - the corner position; the quarter is `r2 - 0x5D94` wide in
///   position and `r2 - 0x5D90` in texture space.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twenty `0xCC008000` float writes: four corners of `x, y, z, s, t`.
///
/// # Safety
/// The GX FIFO gate must be writable.
///
/// # Confidence
/// high - every branch, store and its order is literal in the listing.
pub unsafe fn d_nitro_draw_bg2_sub_ex4(tile: u32, part: i32, x: f32, y: f32, z: f32) {
    let scale = read_f32(R2_5DAC_INV_1024);
    let mut s = scale * (u32_as_double(((tile << 5) & 0x3E0) + 4, R2_5DA0_TWO52) as f32);
    let mut t = scale * (u32_as_double((tile & 0x3E0) + 4, R2_5DA0_TWO52) as f32);
    let step = read_f32(SDA2_BASE - 0x5D94);
    let (mut x, mut y) = (x, y);
    if part == 1 {
        x += step;
        s += read_f32(R2_5D90_12_1024);
    } else if part == 2 {
        y += step;
        t += read_f32(R2_5D90_12_1024);
    } else if part == 3 {
        x += step;
        y += step;
        s += read_f32(R2_5D90_12_1024);
        t += read_f32(R2_5D90_12_1024);
    }
    let x1 = x + step;
    let y1 = y + step;
    let s1 = read_f32(R2_5D90_12_1024) + s;
    let t1 = read_f32(R2_5D90_12_1024) + t;
    for (px, py, u, v) in [(x, y, s, t), (x1, y, s1, t), (x1, y1, s1, t1), (x, y1, s, t1)] {
        write_f32(GX_FIFO_WRITE, px);
        write_f32(GX_FIFO_WRITE, py);
        write_f32(GX_FIFO_WRITE, z);
        write_f32(GX_FIFO_WRITE, u);
        write_f32(GX_FIFO_WRITE, v);
    }
}

/// Four-byte thunk to [`d_nitro_draw_bg2_sub_ex`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8010a6c0` at `0x8010AA60` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa60_thunk_FUN_8010a6c0.c`
///
/// # Arguments
/// * `tile`, `x`, `y` - forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_nitro_draw_bg2_sub_ex`].
///
/// # Safety
/// See [`d_nitro_draw_bg2_sub_ex`].
///
/// # Confidence
/// high - the record is a four-byte unconditional branch to `0x8010A6C0`.
pub unsafe fn d_nitro_draw_bg2_draw_panel(tile: u32, x: u32, y: u32) {
    d_nitro_draw_bg2_sub_ex(tile, x, y);
}

/// Four-byte thunk to [`d_nitro_draw_bg2_sub_ex2`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8010a7b0` at `0x8010AA70` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa70_thunk_FUN_8010a7b0.c`
///
/// # Arguments
/// * `tile`, `x`, `y`, `z` - forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_nitro_draw_bg2_sub_ex2`].
///
/// # Safety
/// See [`d_nitro_draw_bg2_sub_ex2`].
///
/// # Confidence
/// high - the record is a four-byte unconditional branch to `0x8010A7B0`.
pub unsafe fn d_nitro_draw_bg2_draw_panel_obj(tile: u32, x: f32, y: f32, z: f32) {
    d_nitro_draw_bg2_sub_ex2(tile, x, y, z);
}

/// Four-byte thunk to [`d_nitro_draw_bg2_sub_ex4`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8010a8a0` at `0x8010AA80` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010aa80_thunk_FUN_8010a8a0.c`
///
/// # Arguments
/// * `tile`, `part`, `x`, `y`, `z` - forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_nitro_draw_bg2_sub_ex4`].
///
/// # Safety
/// See [`d_nitro_draw_bg2_sub_ex4`].
///
/// # Confidence
/// high - the record is a four-byte unconditional branch to `0x8010A8A0`.
pub unsafe fn d_nitro_draw_bg2_draw_panel_obj_parts(tile: u32, part: i32, x: f32, y: f32, z: f32) {
    d_nitro_draw_bg2_sub_ex4(tile, part, x, y, z);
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
/// `0x80014480` teardown in [`d_nitro_draw_bg2_draw_cleanup`].
pub unsafe fn d_nitro_draw_bg2_draw_setup(data: u32, _arg1: u32, _arg2: u32, mode: u8) {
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

/// Releases the nine scene sub-objects registered by [`d_nitro_draw_bg2_draw_setup`].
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
pub unsafe fn d_nitro_draw_bg2_draw_cleanup() {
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
pub unsafe fn d_nitro_draw_bg2_draw_begin(value: u32) {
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
pub unsafe fn d_nitro_draw_bg2_draw_end() {}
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
pub unsafe fn d_nitro_draw_bg2_cleanup_anime_panel() {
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
pub unsafe fn d_nitro_draw_bg2_update_anime_panel(object: usize, tile: u32, x: i32, y: i32) {
    let render = call0_u32(W103_FUN_8024D5D0) as usize;
    let rows = GXRenderModeObj::at(render).efb_height() as u32;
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
    // observed: sixteen `stfs` to 0xCC008000 between `0x801C5570` and
    // `0x801C5960`: four corners of `x, y, s, t` (a 32 x 32 quad at
    // `(0, rows)`, texture 0..1). The 0x43300000 blocks are 0, `rows` and 32.
    let bias = read_f64(W103_R2_5DA0);
    let zero = read_f32(W103_R2_5DB4);
    let one = read_f32(W103_R2_5DB0);
    let x0 = (f64::from_bits(0x4330_0000_0000_0000) - bias) as f32;
    let y0 = (zero_extended_to_double(rows) - bias) as f32;
    let size = (f64::from_bits(0x4330_0000_0000_0020) - bias) as f32;
    let x1 = x0 + size;
    let y1 = y0 + size;
    for value in [x0, y0, zero, zero, x1, y0, one, zero, x1, y1, one, one, x0, y1, zero, one] {
        write_f32(0xCC00_8000, value);
    }
    let left = x0 as i32 as u32;
    let right = y0 as i32 as u32;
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
pub unsafe fn d_nitro_draw_bg2_setup_anime_panel() {
    platform::call2(W103_FUN_80014380, 0x8037_49A0, 0x1FF);
    let render = call0_u32(W103_FUN_8024D5D0) as usize;
    let rows = GXRenderModeObj::at(render).efb_height() as u32;
    crate::platform::in_frame(0x8010_A3E0, || hash_2_f5_f4_d50_88_bc8_fb0(1));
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
